# Записи 1354001–1355000

[По модулям](README.md) · [Предыдущий том](symbols-1354.md) · [Следующий том](symbols-1356.md)

<a id="sym-1354001"></a>

## UStaticMesh::GetNumSectionsWithCollision

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6192 · function

```
int32 UStaticMesh::GetNumSectionsWithCollision() const
```

AST · строки 6192–6215

```
6194 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6195   Объявляет — int32 NumSectionsWithCollision = 0;
6197   Если (GetRenderData() && GetRenderData()->LODResources.Num() > 0)
6200     Объявляет — const int32 UseLODIndex = FMath::Clamp(LODForCollision, 0, GetRenderData()->LODResources.Num() - 1);
6201     Объявляет — const FStaticMeshLODResources& CollisionLOD = GetRenderData()->LODResources[UseLODIndex];
6202     Цикл — for (int32 SectionIndex = 0; SectionIndex < CollisionLOD.Sections.Num(); ++SectionIndex)
6204       Если (GetSectionInfoMap().Get(UseLODIndex, SectionIndex).bEnableCollision)
6206         Операция — NumSectionsWithCollision++
6211   Возвращает NumSectionsWithCollision
6212   Ветка препроцессора — #else
6213     Возвращает 0
```

<a id="sym-1354002"></a>

## UStaticMesh::GetAssetRegistryTags

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6217 · function

```
void UStaticMesh::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 6217–6222

```
6219 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
6220 Вызывает Super::GetAssetRegistryTags(OutTags)
6221 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1354003"></a>

## UStaticMesh::GetAssetRegistryTags

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6224 · function

```
void UStaticMesh::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST с фрагментами · строки 6224–6345

```
6226 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6227   Вызывает Context.AddTag(FAssetRegistryTag("NaniteEnabled", IsNaniteEnabled() ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
6228   Вызывает Context.AddTag(FAssetRegistryTag("NaniteFallbackPercent", FString::Printf(TEXT("%.1f"), GetNaniteSettings().FallbackPercentTriangles * 100.0f), FAssetRegistryTag::TT_Numerical))
6230   Если (GetAssetImportData())
6232     Вызывает Context.AddTag(FAssetRegistryTag(SourceFileTagName(), GetAssetImportData()->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden))
6237 Если (IsCompiling())
6239   Завершает вызов без значения
6242 Объявляет — int32 NumTriangles = 0;
6243 Объявляет — int32 NumVertices = 0;
6244 Объявляет — int32 NumUVChannels = 0;
6245 Объявляет — int32 NumLODs = 0;
6246 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6247   Объявляет — uint64 PhysicsSize = 0;
6250 Если (GetRenderData() && GetRenderData()->LODResources.Num() > 0)
6252   Объявляет — const FStaticMeshLODResources& LOD = GetRenderData()->LODResources[0];
6253   Записывает в NumTriangles значение LOD.IndexBuffer.GetNumIndices() / 3
6254   Записывает в NumVertices значение LOD.VertexBuffers.StaticMeshVertexBuffer.GetNumVertices()
6255   Записывает в NumUVChannels значение LOD.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords()
6256   Записывает в NumLODs значение GetRenderData()->LODResources.Num()
6259 Объявляет — int32 NumSectionsWithCollision = GetNumSectionsWithCollision();
6261 Объявляет — int32 NumCollisionPrims = 0;
6262 Если (GetBodySetup() != nullptr)
6264   Записывает в NumCollisionPrims значение GetBodySetup()->AggGeom.GetElementCount()
6266   Ветка препроцессора — #if WITH_EDITORONLY_DATA
6267     Объявляет — FResourceSizeEx EstimatedSize(EResourceSizeMode::EstimatedTotal);
6268     Вызывает GetBodySetup()->GetResourceSizeEx(EstimatedSize)
6269     Записывает в PhysicsSize значение EstimatedSize.GetTotalMemoryBytes()
6273 Объявляет — FBoxSphereBounds Bounds(ForceInit);
6274 Если (GetRenderData())
6276   Записывает в Bounds значение GetRenderData()->Bounds
6278 Объявляет — const FString ApproxSizeStr = FString::Printf(TEXT("%" INT64_FMT "x%" INT64_FMT "x%" INT64_FMT), FMath::RoundToInt(Bounds.BoxExtent.X * 2.0f), FMath::RoundToInt(Bounds.BoxExtent.Y * 2.0f), FMath::RoundToInt(Bounds.BoxExtent.Z * 2.0f));
6281 Объявляет — FName DefaultCollisionName = NAME_None;
6282 Если (GetBodySetup() != nullptr)
6284   Записывает в DefaultCollisionName значение GetBodySetup()->DefaultInstance.GetCollisionProfileName()
6287 Объявляет — FString ComplexityString;
6288 Если (GetBodySetup() != nullptr)
6290   Записывает в ComplexityString значение LexToString((ECollisionTraceFlag)GetBodySetup()->GetCollisionTraceFlag())
6293 Объявляет — int32 NumNaniteTriangles = GetNumNaniteTriangles();
6294 Объявляет — int32 NumNaniteVertices = GetNumNaniteVertices();
6296 Объявляет — int32 DistanceFieldSize = 0;
6298 Если (GetRenderData() && GetRenderData()->LODResources.Num() > 0 && GetRenderData()->LODResources[0].DistanceFieldData != nullptr)
6300   Объявляет — const FDistanceFieldVolumeData& VolumeData = *(GetRenderData()->LODResources[0].DistanceFieldData);
6302   Обновляет DistanceFieldSize операцией += с VolumeData.GetResourceSizeBytes()
6303   Обновляет DistanceFieldSize операцией += с VolumeData.StreamableMips.GetBulkDataSize()
6306 Объявляет — uint64 EstimatedCompressedSize = 0;
6307 Объявляет — uint64 EstimatedNaniteCompressedSize = 0;
6308 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6309   Если (GetRenderData())
6311     Записывает в EstimatedCompressedSize значение (int32)GetRenderData()->EstimatedCompressedSize
6312     Записывает в EstimatedNaniteCompressedSize значение (int32)GetRenderData()->EstimatedNaniteTotalCompressedSize
6316 Вызывает Context.AddTag(FAssetRegistryTag("NaniteTriangles", FString::FromInt(NumNaniteTriangles), FAssetRegistryTag::TT_Numerical))
6317 Вызывает Context.AddTag(FAssetRegistryTag("NaniteVertices", FString::FromInt(NumNaniteVertices), FAssetRegistryTag::TT_Numerical))
6318 Вызывает Context.AddTag(FAssetRegistryTag("Triangles", FString::FromInt(NumTriangles), FAssetRegistryTag::TT_Numerical) )
6319 Вызывает Context.AddTag(FAssetRegistryTag("Vertices", FString::FromInt(NumVertices), FAssetRegistryTag::TT_Numerical) )
6320 Вызывает Context.AddTag(FAssetRegistryTag("UVChannels", FString::FromInt(NumUVChannels), FAssetRegistryTag::TT_Numerical) )
6321 Вызывает Context.AddTag(FAssetRegistryTag("Materials", FString::FromInt(GetStaticMaterials().Num()), FAssetRegistryTag::TT_Numerical) )
6322 Вызывает Context.AddTag(FAssetRegistryTag(GetStaticMaterialsName(), ExportStaticMaterialsInfo(), FAssetRegistryTag::TT_Numerical))
6323 Вызывает Context.AddTag(FAssetRegistryTag("ApproxSize", ApproxSizeStr, FAssetRegistryTag::TT_Dimensional) )
6324 Вызывает Context.AddTag(FAssetRegistryTag("CollisionPrims", FString::FromInt(NumCollisionPrims), FAssetRegistryTag::TT_Numerical))
6325 Вызывает Context.AddTag(FAssetRegistryTag("LODs", FString::FromInt(NumLODs), FAssetRegistryTag::TT_Numerical))
6326 Вызывает Context.AddTag(FAssetRegistryTag("MinLOD", GetMinLOD().ToString(), FAssetRegistryTag::TT_Alphabetical))
6327 Вызывает Context.AddTag(FAssetRegistryTag("QualityLevelMinLOD", GetQualityLevelMinLOD().ToString(), FAssetRegistryTag::TT_Alphabetical))
6328 Вызывает Context.AddTag(FAssetRegistryTag("SectionsWithCollision", FString::FromInt(NumSectionsWithCollision), FAssetRegistryTag::TT_Numerical))
6329 Вызывает Context.AddTag(FAssetRegistryTag("DefaultCollision", DefaultCollisionName.ToString(), FAssetRegistryTag::TT_Alphabetical))
6330 Вызывает Context.AddTag(FAssetRegistryTag("CollisionComplexity", ComplexityString, FAssetRegistryTag::TT_Alphabetical))
6331 Вызывает Context.AddTag(FAssetRegistryTag("DistanceFieldSize", FString::FromInt(DistanceFieldSize), FAssetRegistryTag::TT_Numerical, FAssetRegistryTag::TD_Memory))
6332 Вызывает Context.AddTag(FAssetRegistryTag("EstTotalCompressedSize", FString::Printf(TEXT("%llu"), EstimatedCompressedSize), FAssetRegistryTag::TT_Numerical, FAssetRegistryTag::TD_Memory))
6333 Вызывает Context.AddTag(FAssetRegistryTag("EstNaniteCompressedSize", FString::Printf(TEXT("%llu"), EstimatedNaniteCompressedSize), FAssetRegistryTag::TT_Numerical, FAssetRegistryTag::TD_Memory))
6335 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6336   Вызывает Context.AddTag(FAssetRegistryTag("HasHiResMesh", IsHiResMeshDescriptionValid() ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
6337   Вызывает Context.AddTag(FAssetRegistryTag("PhysicsSize", FString::Printf(TEXT("%llu"), PhysicsSize), FAssetRegistryTag::TT_Numerical, FAssetRegistryTag::TD_Memory))
6340 Ветка препроцессора — #if WITH_EDITOR
6341   Вызывает Context.AddTag(FAssetRegistryTag("BuildRequiredMemoryEstimate", FString::Printf(TEXT("%llu"), GetBuildRequiredMemoryEstimate()), FAssetRegistryTag::TT_Numerical, FAssetRegistryTag::TD_Memory))
6344 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1354004"></a>

## UStaticMesh::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6348 · function

```
void UStaticMesh::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 6348–6463

```
6350 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
6352 Вызывает OutMetadata.Add("NaniteEnabled", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "NaniteEnabled_Label", "Nanite Enabled")) )
6357 Вызывает OutMetadata.Add("NaniteFallbackPercent", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "NaniteFallbackPercent_Label", "Nanite Fallback Percent")) )
6362 Вызывает OutMetadata.Add("NaniteTriangles", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "NaniteTriangles_Label", "Nanite Triangles")) )
6367 Вызывает OutMetadata.Add("NaniteVertices", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "NaniteVertices_Label", "Nanite Vertices")) )
6372 Вызывает OutMetadata.Add("Triangles", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "Triangles_Label", "Triangles")) )
6377 Вызывает OutMetadata.Add("Vertices", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "Vertices_Label", "Vertices")) )
6382 Вызывает OutMetadata.Add("UVChannels", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "UVChannels_Label", "UV Channels")) )
6387 Вызывает OutMetadata.Add("Materials", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "Materials_Label", "Materials")) )
6392 Вызывает OutMetadata.Add(GetStaticMaterialsName(), FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "StaticMaterials_Label", "Static Materials")) )
6397 Вызывает OutMetadata.Add("ApproxSize", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "ApproxSize_Label", "Approximate Size")) )
6402 Вызывает OutMetadata.Add("CollisionPrims", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "CollisionPrims_Label", "Collision Primitives")) .SetTooltip(NSLOCTEXT("UStaticMesh", "CollisionPrims_Tooltip", "The number of collision primitives in the static mesh")) .SetImportantValue(TEXT("0")) )
6409 Вызывает OutMetadata.Add("LODs", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "LODs_Label", "LODs")) )
6414 Вызывает OutMetadata.Add("MinLOD", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "MinLOD_Label", "Min LOD")) )
6419 Вызывает OutMetadata.Add("QualityLevelMinLOD", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "QualityLevelMinLOD_Label", "Quality Level Min LOD")) )
6424 Вызывает OutMetadata.Add("SectionsWithCollision", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "SectionsWithCollision_Label", "Sections With Collision")) )
6429 Вызывает OutMetadata.Add("DefaultCollision", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "DefaultCollision_Label", "Default Collision")) )
6434 Вызывает OutMetadata.Add("CollisionComplexity", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "CollisionComplexity_Label", "Collision Complexity")) )
6439 Вызывает OutMetadata.Add("DistanceFieldSize", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "DistanceFieldSize_Label", "Distance Field Size")) )
6444 Вызывает OutMetadata.Add("EstTotalCompressedSize", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "EstTotalCompressedSize_Label", "Estimated Total Compressed Size")) )
6449 Вызывает OutMetadata.Add("EstNaniteCompressedSize", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "EstNaniteCompressedSize_Label", "Estimated Nanite Compressed Size")) )
6454 Вызывает OutMetadata.Add("HasHiResMesh", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "HasHiResMesh_Label", "Has HiRes Mesh")) )
6459 Вызывает OutMetadata.Add("PhysicsSize", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UStaticMesh", "PhysicsSize_Label", "Physics Size")) )
```

<a id="sym-1354005"></a>

## operator ==

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6478 · function

```
bool operator ==(const FMeshSectionInfo & A,const FMeshSectionInfo & B)
```

AST · строки 6478–6483

```
6480 Возвращает A.MaterialIndex == B.MaterialIndex && A.bCastShadow == B.bCastShadow && A.bEnableCollision == B.bEnableCollision
```

<a id="sym-1354006"></a>

## operator !=

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6485 · function

```
bool operator !=(const FMeshSectionInfo & A,const FMeshSectionInfo & B)
```

AST · строки 6485–6488

```
6487 Возвращает !(A == B)
```

<a id="sym-1354007"></a>

## GetMeshMaterialKey

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6490 · function

```
uint32 GetMeshMaterialKey(int32 LODIndex,int32 SectionIndex)
```

AST · строки 6490–6493

```
6492 Возвращает ((LODIndex & 0xffff) << 16) | (SectionIndex & 0xffff)
```

<a id="sym-1354008"></a>

## FMeshSectionInfoMap::Clear

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6495 · function

```
void FMeshSectionInfoMap::Clear()
```

Передаёт управление Map.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6495–6498

```
6497 Вызывает Map.Empty()
```

<a id="sym-1354009"></a>

## FMeshSectionInfoMap::GetSectionNumber

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6500 · function

```
int32 FMeshSectionInfoMap::GetSectionNumber(int32 LODIndex) const
```

AST · строки 6500–6511

```
6502 Объявляет — int32 SectionCount = 0;
6503 Перебор — for (auto kvp : Map)
6505   Если (((kvp.Key & 0xffff0000) >> 16) == LODIndex)
6507     Операция — SectionCount++
6510 Возвращает SectionCount
```

<a id="sym-1354010"></a>

## FMeshSectionInfoMap::IsValidSection

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6513 · function

```
bool FMeshSectionInfoMap::IsValidSection(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 6513–6517

```
6515 Объявляет — uint32 Key = GetMeshMaterialKey(LODIndex, SectionIndex);
6516 Возвращает (Map.Find(Key) != nullptr)
```

<a id="sym-1354011"></a>

## FMeshSectionInfoMap::Get

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6519 · function

```
FMeshSectionInfo FMeshSectionInfoMap::Get(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 6519–6533

```
6521 Объявляет — uint32 Key = GetMeshMaterialKey(LODIndex, SectionIndex);
6522 Объявляет — const FMeshSectionInfo* InfoPtr = Map.Find(Key);
6523 Если (InfoPtr == NULL)
6525   Записывает в Key значение GetMeshMaterialKey(0, SectionIndex)
6526   Записывает в InfoPtr значение Map.Find(Key)
6528 Если (InfoPtr != NULL)
6530   Возвращает *InfoPtr
6532 Возвращает FMeshSectionInfo(SectionIndex)
```

<a id="sym-1354012"></a>

## FMeshSectionInfoMap::Set

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6535 · function

```
void FMeshSectionInfoMap::Set(int32 LODIndex,int32 SectionIndex,FMeshSectionInfo Info)
```

AST · строки 6535–6539

```
6537 Объявляет — uint32 Key = GetMeshMaterialKey(LODIndex, SectionIndex);
6538 Вызывает Map.Add(Key, Info)
```

<a id="sym-1354013"></a>

## FMeshSectionInfoMap::Remove

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6541 · function

```
void FMeshSectionInfoMap::Remove(int32 LODIndex,int32 SectionIndex)
```

AST · строки 6541–6545

```
6543 Объявляет — uint32 Key = GetMeshMaterialKey(LODIndex, SectionIndex);
6544 Вызывает Map.Remove(Key)
```

<a id="sym-1354014"></a>

## FMeshSectionInfoMap::CopyFrom

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6547 · function

```
void FMeshSectionInfoMap::CopyFrom(const FMeshSectionInfoMap & Other)
```

AST · строки 6547–6553

```
6549 Цикл — for (TMap<uint32,FMeshSectionInfo>::TConstIterator It(Other.Map); It; ++It)
6551   Вызывает Map.Add(It.Key(), It.Value())
```

<a id="sym-1354015"></a>

## FMeshSectionInfoMap::AnySectionHasCollision

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6555 · function

```
bool FMeshSectionInfoMap::AnySectionHasCollision(int32 LodIndex) const
```

AST · строки 6555–6567

```
6557 Цикл — for (TMap<uint32,FMeshSectionInfo>::TConstIterator It(Map); It; ++It)
6559   Объявляет — uint32 Key = It.Key();
6560   Объявляет — int32 KeyLODIndex = (int32)(Key >> 16);
6561   Если (KeyLODIndex == LodIndex && It.Value().bEnableCollision)
6563     Возвращает true
6566 Возвращает false
```

<a id="sym-1354016"></a>

## operator <<

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6569 · function

```
FArchive & operator <<(FArchive & Ar,FMeshSectionInfo & Info)
```

Границы Ctags · строки 6569–6575

```
6571 Операция — Ar << Info.MaterialIndex
6572 Операция — Ar << Info.bEnableCollision
6573 Операция — Ar << Info.bCastShadow
6574 Возвращает Ar
```

<a id="sym-1354017"></a>

## FMeshSectionInfoMap::Serialize

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6577 · function

```
void FMeshSectionInfoMap::Serialize(FArchive & Ar)
```

AST · строки 6577–6587

```
6579 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
6580 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
6582 Если ( Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::UPropertryForMeshSectionSerialize // Release-4.15 change && Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::UPropertryForMeshSectionSerialize)
6585   Операция — Ar << Map
```

<a id="sym-1354018"></a>

## UStaticMesh::RegisterMeshAttributes

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6594 · function

```
void UStaticMesh::RegisterMeshAttributes(FMeshDescription & MeshDescription)
```

AST · строки 6594–6598

```
6596 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
6597 Вызывает Attributes.Register()
```

<a id="sym-1354019"></a>

## UStaticMesh::GetPlatformStaticMeshRenderData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6602 · function

```
FStaticMeshRenderData & UStaticMesh::GetPlatformStaticMeshRenderData(UStaticMesh * Mesh,const ITargetPlatform * Platform)
```

Границы Ctags · строки 6602–6658

```
6604 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::GetPlatformStaticMeshRenderData)
6606 Вызывает check(Mesh && Mesh->GetRenderData())
6607 Объявляет — const FStaticMeshLODSettings& PlatformLODSettings = Platform->GetStaticMeshLODSettings();
6608 Объявляет — FString PlatformDerivedDataKey = BuildStaticMeshDerivedDataKey( BuildStaticMeshDerivedDataKeySuffix(Platform, Mesh, PlatformLODSettings.GetLODGroup(Mesh->GetLODGroup())));
6610 Объявляет — FStaticMeshRenderData* PlatformRenderData = Mesh->GetRenderData();
6612 Если (Mesh->GetOutermost()->bIsCookedForEditor)
6614   Вызывает check(PlatformRenderData)
6615   Возвращает *PlatformRenderData
6618 Цикл с условием — while (PlatformRenderData)
6620   Если (PlatformRenderData->DerivedDataKey == PlatformDerivedDataKey)
6622     Вызывает PlatformRenderData->SupportedPlatforms.Add(Platform)
6623     Выходит из ближайшего цикла или switch — break;
6626   Если (PlatformRenderData->SupportedPlatforms.Contains(Platform) && IsRunningCookCommandlet())
6628     Вызывает UE_LOGF(LogStaticMesh, Error, "Indeterminism in GetPlatformStaticMeshRenderData call to BuildStaticMeshDerivedDataKey. Using the previously computed RenderData even though the key is now different." "\n\tStaticMesh=%ls, Platform=%ls" "\n\tPreviousKey=%ls" "\n\tCurrentKey =%ls", *Mesh->GetPathName(), *Platform->PlatformName(), *PlatformRenderData->DerivedDataKey, *PlatformDerivedDataKey)
6632     Выходит из ближайшего цикла или switch — break;
6635   Записывает в PlatformRenderData значение PlatformRenderData->NextCachedRenderData.Get()
6638 Если (PlatformRenderData == NULL)
6640   Объявляет — const bool bIsInGameThread = IsInGameThread();
6642   Если (!Mesh->HasCachedNaniteAssemblyReferences() && ensureMsgf(bIsInGameThread, TEXT("Nanite Assembly references were not pre-cached on the game thread. Build will likely fail")))
6645     Вызывает Mesh->RecacheNaniteAssemblyReferences()
6649   Записывает в PlatformRenderData значение new FStaticMeshRenderData()
6650   Вызывает PlatformRenderData->Cache(Platform, Mesh, PlatformLODSettings)
6651   Вызывает check(PlatformRenderData->DerivedDataKey == PlatformDerivedDataKey)
6652   Вызывает PlatformRenderData->SupportedPlatforms.Add(Platform)
6653   Вызывает Swap(PlatformRenderData->NextCachedRenderData, Mesh->GetRenderData()->NextCachedRenderData)
6654   Записывает в Mesh->GetRenderData()->NextCachedRenderData значение TUniquePtr<FStaticMeshRenderData>(PlatformRenderData)
6656 Вызывает check(PlatformRenderData)
6657 Возвращает *PlatformRenderData
```

<a id="sym-1354020"></a>

## UStaticMesh::WillNeverCacheCookedPlatformDataAgain

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6660 · function

```
void UStaticMesh::WillNeverCacheCookedPlatformDataAgain()
```

AST · строки 6660–6662

```
6661 Пустое тело функции.
```

<a id="sym-1354021"></a>

## UStaticMesh::ClearCachedCookedPlatformData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6664 · function

```
void UStaticMesh::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 6664–6674

```
6666 Если (!IsRunningCookCommandlet())
6671   Объявляет — FStaticMeshRenderData& PlatformRenderData = GetPlatformStaticMeshRenderData(this, TargetPlatform);
6672   Вызывает PlatformRenderData.NaniteResourcesPtr->DropBulkData()
```

<a id="sym-1354022"></a>

## UStaticMesh::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6676 · function

```
void UStaticMesh::ClearAllCachedCookedPlatformData()
```

AST · строки 6676–6681

```
6678 Вызывает GetRenderData()->NextCachedRenderData.Reset()
6679 Вызывает GetRenderData()->NaniteResourcesPtr->DropBulkData()
6680 Записывает в GetRenderData()->NumCacheAttempts значение 0
```

<a id="sym-1354023"></a>

## UStaticMesh::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6683 · function

```
void UStaticMesh::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 6683–6685

```
6684 Пустое тело функции.
```

<a id="sym-1354024"></a>

## UStaticMesh::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6687 · function

```
bool UStaticMesh::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 6687–6738

```
6689 Если (IsCompiling())
6691   Возвращает false
6694 Если ((GDistanceFieldAsyncQueue != nullptr && GDistanceFieldAsyncQueue->GetNumOutstandingTasks(this) > 0) || (GCardRepresentationAsyncQueue != nullptr && GCardRepresentationAsyncQueue->GetNumOutstandingTasks(this) > 0))
6697   Возвращает false
6700 Объявляет — FStaticMeshRenderData& PlatformRenderData = GetPlatformStaticMeshRenderData(this, TargetPlatform);
6702 Объявляет — bool bFailed = false;
6703 Если (!PlatformRenderData.NaniteResourcesPtr->RebuildBulkDataFromCacheAsync(this, bFailed))
6705   Возвращает false
6708 Если (bFailed)
6710   Если (PlatformRenderData.NumCacheAttempts >= 2)
6712     Вызывает UE_LOGF(LogStaticMesh, Error, "Failed to recover Nanite streaming from DDC for '%ls', even after multiple attempts. " "Abandoning the attempt to build the static mesh renderdata; the mesh will be broken at runtime.", *GetPathName())
6714     Возвращает true
6716   Вызывает UE_LOGF(LogStaticMesh, Log, "Failed to recover Nanite streaming from DDC for '%ls'. Rebuilding and retrying.", *GetPathName())
6722   Объявляет — FStaticMeshRenderData CopyData;
6723   Вызывает CopyData.CopyCacheRetryData(PlatformRenderData)
6725   Вызывает PlatformRenderData.~FStaticMeshRenderData()
6726   Операция — new (&PlatformRenderData) FStaticMeshRenderData()
6728   Вызывает PlatformRenderData.CopyCacheRetryData(CopyData)
6729   Если (PlatformRenderData.NaniteResourcesPtr.IsValid())
6731     Вызывает PlatformRenderData.NaniteResourcesPtr->SetHasBuildFromDDCError(true)
6733   Вызывает PlatformRenderData.Cache(TargetPlatform, this, TargetPlatform->GetStaticMeshLODSettings())
6734   Возвращает false
6737 Возвращает true
```

<a id="sym-1354025"></a>

## FStaticMeshRenderData::CopyCacheRetryData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6741 · function

```
void FStaticMeshRenderData::CopyCacheRetryData(FStaticMeshRenderData & Other)
```

AST · строки 6741–6746

```
6743 Записывает в SupportedPlatforms значение Other.SupportedPlatforms
6744 Записывает в DerivedDataKey значение Other.DerivedDataKey
6745 Записывает в NumCacheAttempts значение Other.NumCacheAttempts
```

<a id="sym-1354026"></a>

## UStaticMesh::LoadMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6751 · function

```
bool UStaticMesh::LoadMeshDescription(int32 LodIndex,FMeshDescription & OutMeshDescription) const
```

AST · строки 6751–6760

```
6753 Если (!IsSourceModelValid(LodIndex))
6755   Возвращает false
6758 Объявляет — const FStaticMeshSourceModel& SourceModel = GetSourceModel(LodIndex);
6759 Возвращает SourceModel.LoadMeshDescription(OutMeshDescription)
```

<a id="sym-1354027"></a>

## UStaticMesh::CloneMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6763 · function

```
bool UStaticMesh::CloneMeshDescription(int32 LodIndex,FMeshDescription & OutMeshDescription) const
```

AST · строки 6763–6772

```
6765 Если (!IsSourceModelValid(LodIndex))
6767   Возвращает false
6770 Объявляет — const FStaticMeshSourceModel& SourceModel = GetSourceModel(LodIndex);
6771 Возвращает SourceModel.CloneMeshDescription(OutMeshDescription)
```

<a id="sym-1354028"></a>

## UStaticMesh::GetMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6775 · function

```
FMeshDescription * UStaticMesh::GetMeshDescription(int32 LodIndex) const
```

AST · строки 6775–6788

```
6777 Если (!IsSourceModelValid(LodIndex))
6779   Возвращает nullptr
6784 Объявляет — UStaticMesh* MutableThis = const_cast<UStaticMesh*>(this);
6785 Объявляет — FStaticMeshSourceModel& SourceModel = MutableThis->GetSourceModel(LodIndex);
6787 Возвращает SourceModel.GetOrCacheMeshDescription()
```

<a id="sym-1354029"></a>

## UStaticMesh::IsMeshDescriptionValid

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6791 · function

```
bool UStaticMesh::IsMeshDescriptionValid(int32 LodIndex) const
```

AST · строки 6791–6800

```
6793 Если (!IsSourceModelValid(LodIndex))
6795   Возвращает false
6798 Объявляет — const FStaticMeshSourceModel& SourceModel = GetSourceModel(LodIndex);
6799 Возвращает SourceModel.IsMeshDescriptionValid()
```

<a id="sym-1354030"></a>

## UStaticMesh::CreateMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6803 · function

```
FMeshDescription * UStaticMesh::CreateMeshDescription(int32 LodIndex)
```

AST · строки 6803–6812

```
6805 Если (IsSourceModelValid(LodIndex))
6807   Объявляет — FStaticMeshSourceModel& SourceModel = GetSourceModel(LodIndex);
6808   Возвращает SourceModel.CreateMeshDescription()
6811 Возвращает nullptr
```

<a id="sym-1354031"></a>

## UStaticMesh::CreateMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6814 · function

```
FMeshDescription * UStaticMesh::CreateMeshDescription(int32 LodIndex,FMeshDescription InMeshDescription)
```

AST · строки 6814–6823

```
6816 Объявляет — FMeshDescription* NewMeshDescription = CreateMeshDescription(LodIndex);
6817 Если (NewMeshDescription != nullptr)
6819   Записывает в *NewMeshDescription значение MoveTemp(InMeshDescription)
6822 Возвращает NewMeshDescription
```

<a id="sym-1354032"></a>

## UStaticMesh::CommitMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6826 · function

```
void UStaticMesh::CommitMeshDescription(int32 LodIndex,const FCommitMeshDescriptionParams & Params)
```

AST · строки 6826–6852

```
6829 Вызывает check(IsSourceModelValid(LodIndex))
6831 Объявляет — FStaticMeshSourceModel& SourceModel = GetSourceModel(LodIndex);
6832 Вызывает SourceModel.CommitMeshDescription(Params.bUseHashAsGuid)
6834 Если (LodIndex == 0)
6837   Если (IsNaniteAssembly())
6839     Вызывает CachedMeshDescriptionBounds.Reset()
6841   Иначе
6841     Если (SourceModel.GetCachedMeshDescription())
6843       Записывает в CachedMeshDescriptionBounds значение SourceModel.GetCachedMeshDescription()->GetBounds()
6848 Если (Params.bMarkPackageDirty)
6850   Вызывает MarkPackageDirty()
```

<a id="sym-1354033"></a>

## UStaticMesh::ClearMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6854 · function

```
void UStaticMesh::ClearMeshDescription(int32 LodIndex)
```

AST · строки 6854–6863

```
6856 Если (IsSourceModelValid(LodIndex))
6858   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::ClearMeshDescription)
6860   Объявляет — FStaticMeshSourceModel& SourceModel = GetSourceModel(LodIndex);
6861   Вызывает SourceModel.ClearMeshDescription()
```

<a id="sym-1354034"></a>

## UStaticMesh::ClearMeshDescriptions

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6866 · function

```
void UStaticMesh::ClearMeshDescriptions()
```

AST · строки 6866–6872

```
6868 Цикл — for (int LODIndex = 0; LODIndex < GetNumSourceModels(); LODIndex++)
6870   Вызывает ClearMeshDescription(LODIndex)
```

<a id="sym-1354035"></a>

## UStaticMesh::LoadHiResMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6875 · function

```
bool UStaticMesh::LoadHiResMeshDescription(FMeshDescription & OutMeshDescription) const
```

AST · строки 6875–6879

```
6877 Объявляет — const FStaticMeshSourceModel& SourceModel = GetHiResSourceModel();
6878 Возвращает SourceModel.LoadMeshDescription(OutMeshDescription)
```

<a id="sym-1354036"></a>

## UStaticMesh::CloneHiResMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6882 · function

```
bool UStaticMesh::CloneHiResMeshDescription(FMeshDescription & OutMeshDescription) const
```

AST · строки 6882–6886

```
6884 Объявляет — const FStaticMeshSourceModel& SourceModel = GetHiResSourceModel();
6885 Возвращает SourceModel.CloneMeshDescription(OutMeshDescription)
```

<a id="sym-1354037"></a>

## UStaticMesh::GetHiResMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6889 · function

```
FMeshDescription * UStaticMesh::GetHiResMeshDescription() const
```

AST · строки 6889–6897

```
6893 Объявляет — UStaticMesh* MutableThis = const_cast<UStaticMesh*>(this);
6894 Объявляет — FStaticMeshSourceModel& SourceModel = MutableThis->GetHiResSourceModel();
6896 Возвращает SourceModel.GetOrCacheMeshDescription()
```

<a id="sym-1354038"></a>

## UStaticMesh::IsHiResMeshDescriptionValid

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6900 · function

```
bool UStaticMesh::IsHiResMeshDescriptionValid() const
```

AST · строки 6900–6904

```
6902 Объявляет — const FStaticMeshSourceModel& SourceModel = GetHiResSourceModel();
6903 Возвращает SourceModel.IsMeshDescriptionValid()
```

<a id="sym-1354039"></a>

## UStaticMesh::CreateHiResMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6907 · function

```
FMeshDescription * UStaticMesh::CreateHiResMeshDescription()
```

AST · строки 6907–6911

```
6909 Объявляет — FStaticMeshSourceModel& SourceModel = GetHiResSourceModel();
6910 Возвращает SourceModel.CreateMeshDescription()
```

<a id="sym-1354040"></a>

## UStaticMesh::CreateHiResMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6914 · function

```
FMeshDescription * UStaticMesh::CreateHiResMeshDescription(FMeshDescription InMeshDescription)
```

AST · строки 6914–6923

```
6916 Объявляет — FMeshDescription* NewMeshDescription = CreateHiResMeshDescription();
6917 Если (NewMeshDescription != nullptr)
6919   Записывает в *NewMeshDescription значение MoveTemp(InMeshDescription)
6922 Возвращает NewMeshDescription
```

<a id="sym-1354041"></a>

## UStaticMesh::CommitHiResMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6926 · function

```
void UStaticMesh::CommitHiResMeshDescription(const FCommitMeshDescriptionParams & Params)
```

AST · строки 6926–6936

```
6928 Объявляет — FStaticMeshSourceModel& SourceModel = GetHiResSourceModel();
6929 Вызывает SourceModel.CommitMeshDescription(Params.bUseHashAsGuid)
6932 Если (Params.bMarkPackageDirty)
6934   Вызывает MarkPackageDirty()
```

<a id="sym-1354042"></a>

## UStaticMesh::ClearHiResMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6939 · function

```
void UStaticMesh::ClearHiResMeshDescription()
```

AST · строки 6939–6943

```
6941 Объявляет — FStaticMeshSourceModel& SourceModel = GetHiResSourceModel();
6942 Вызывает SourceModel.ClearMeshDescription()
```

<a id="sym-1354043"></a>

## UStaticMesh::ModifyMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6946 · function

```
bool UStaticMesh::ModifyMeshDescription(int32 LodIndex,bool bAlwaysMarkDirty)
```

AST · строки 6946–6951

```
6948 Объявляет — FStaticMeshSourceModel& SourceModel = GetSourceModel(LodIndex);
6949 Вызывает check(SourceModel.StaticMeshDescriptionBulkData != nullptr)
6950 Возвращает SourceModel.StaticMeshDescriptionBulkData->Modify(bAlwaysMarkDirty)
```

<a id="sym-1354044"></a>

## UStaticMesh::ModifyAllMeshDescriptions

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6954 · function

```
bool UStaticMesh::ModifyAllMeshDescriptions(bool bAlwaysMarkDirty)
```

AST · строки 6954–6966

```
6956 Объявляет — bool bResult = true;
6957 Цикл — for (int LODIndex = 0; LODIndex < GetNumSourceModels(); LODIndex++)
6959   Если (!ModifyMeshDescription(LODIndex))
6961     Записывает в bResult значение false
6965 Возвращает bResult
```

<a id="sym-1354045"></a>

## UStaticMesh::ModifyHiResMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6969 · function

```
bool UStaticMesh::ModifyHiResMeshDescription(bool bAlwaysMarkDirty)
```

AST · строки 6969–6974

```
6971 Объявляет — FStaticMeshSourceModel& SourceModel = GetHiResSourceModel();
6972 Вызывает check(SourceModel.StaticMeshDescriptionBulkData != nullptr)
6973 Возвращает SourceModel.StaticMeshDescriptionBulkData->Modify(bAlwaysMarkDirty)
```

<a id="sym-1354046"></a>

## UStaticMesh::ConvertLegacySourceData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6977 · function

```
void UStaticMesh::ConvertLegacySourceData()
```

AST · строки 6977–6990

```
6979 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::CacheMeshData)
6982 Цикл — for (int32 LodIndex = 0; LodIndex < GetNumSourceModels(); ++LodIndex)
6984   Объявляет — FStaticMeshSourceModel& SourceModel = GetSourceModel(LodIndex);
6988   Вызывает SourceModel.ConvertRawMesh(LodIndex)
```

<a id="sym-1354047"></a>

## UStaticMesh::AddUVChannel

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 6992 · function

```
bool UStaticMesh::AddUVChannel(int32 LODIndex)
```

AST · строки 6992–7008

```
6994 Объявляет — FMeshDescription* MeshDescription = GetMeshDescription(LODIndex);
6995 Если (MeshDescription)
6997   Вызывает Modify()
6999   Если (FStaticMeshOperations::AddUVChannel(*MeshDescription))
7001     Вызывает CommitMeshDescription(LODIndex)
7002     Вызывает PostEditChange()
7004     Возвращает true
7007 Возвращает false
```

<a id="sym-1354048"></a>

## UStaticMesh::InsertUVChannel

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7010 · function

```
bool UStaticMesh::InsertUVChannel(int32 LODIndex,int32 UVChannelIndex)
```

AST · строки 7010–7043

```
7012 Объявляет — FMeshDescription* MeshDescription = GetMeshDescription(LODIndex);
7013 Если (MeshDescription)
7015   Вызывает Modify()
7017   Если (FStaticMeshOperations::InsertUVChannel(*MeshDescription, UVChannelIndex))
7020     Объявляет — FMeshBuildSettings& LODBuildSettings = GetSourceModel(LODIndex).BuildSettings;
7021     Если (UVChannelIndex <= LODBuildSettings.SrcLightmapIndex)
7023       Операция — ++LODBuildSettings.SrcLightmapIndex
7026     Если (UVChannelIndex <= LODBuildSettings.DstLightmapIndex)
7028       Операция — ++LODBuildSettings.DstLightmapIndex
7031     Если (UVChannelIndex <= GetLightMapCoordinateIndex())
7033       Вызывает SetLightMapCoordinateIndex(GetLightMapCoordinateIndex() + 1)
7036     Вызывает CommitMeshDescription(LODIndex)
7037     Вызывает PostEditChange()
7039     Возвращает true
7042 Возвращает false
```

<a id="sym-1354049"></a>

## UStaticMesh::RemoveUVChannel

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7045 · function

```
bool UStaticMesh::RemoveUVChannel(int32 LODIndex,int32 UVChannelIndex)
```

AST · строки 7045–7094

```
7047 Объявляет — FMeshDescription* MeshDescription = GetMeshDescription(LODIndex);
7048 Если (MeshDescription)
7050   Объявляет — FMeshBuildSettings& LODBuildSettings = GetSourceModel(LODIndex).BuildSettings;
7052   Если (LODBuildSettings.bGenerateLightmapUVs)
7054     Если (UVChannelIndex == LODBuildSettings.SrcLightmapIndex)
7056       Вызывает UE_LOGF(LogStaticMesh, Error, "RemoveUVChannel: To remove the lightmap source UV channel, disable \"Generate Lightmap UVs\" in the Build Settings.")
7057       Возвращает false
7060     Если (UVChannelIndex == LODBuildSettings.DstLightmapIndex)
7062       Вызывает UE_LOGF(LogStaticMesh, Error, "RemoveUVChannel: To remove the lightmap destination UV channel, disable \"Generate Lightmap UVs\" in the Build Settings.")
7063       Возвращает false
7067   Вызывает Modify()
7069   Если (FStaticMeshOperations::RemoveUVChannel(*MeshDescription, UVChannelIndex))
7072     Если (UVChannelIndex < LODBuildSettings.SrcLightmapIndex)
7074       Операция — --LODBuildSettings.SrcLightmapIndex
7077     Если (UVChannelIndex < LODBuildSettings.DstLightmapIndex)
7079       Операция — --LODBuildSettings.DstLightmapIndex
7082     Если (UVChannelIndex < GetLightMapCoordinateIndex())
7084       Вызывает SetLightMapCoordinateIndex(GetLightMapCoordinateIndex() - 1)
7087     Вызывает CommitMeshDescription(LODIndex)
7088     Вызывает PostEditChange()
7090     Возвращает true
7093 Возвращает false
```

<a id="sym-1354050"></a>

## UStaticMesh::SetUVChannel

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7096 · function

```
bool UStaticMesh::SetUVChannel(int32 LODIndex,int32 UVChannelIndex,const TMap<FVertexInstanceID,FVector2D> & TexCoords)
```

AST · строки 7096–7130

```
7098 Объявляет — FMeshDescription* MeshDescription = GetMeshDescription(LODIndex);
7099 Если (!MeshDescription)
7101   Возвращает false
7104 Если (TexCoords.Num() < MeshDescription->VertexInstances().Num())
7106   Возвращает false
7109 Вызывает Modify()
7111 Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
7113 Объявляет — TMeshAttributesRef<FVertexInstanceID, FVector2f> UVs = Attributes.GetVertexInstanceUVs();
7114 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription->VertexInstances().GetElementIDs())
7116   Если (const FVector2D* UVCoord = TexCoords.Find(VertexInstanceID))
7118     Вызывает UVs.Set(VertexInstanceID, UVChannelIndex, (FVector2f)*UVCoord)
7120   Иначе
7122     Вызывает ensureMsgf(false, TEXT("Tried to apply UV data that did not match the StaticMesh MeshDescription."))
7126 Вызывает CommitMeshDescription(LODIndex)
7127 Вызывает PostEditChange()
7129 Возвращает true
```

<a id="sym-1354051"></a>

## UStaticMesh::SetUVChannel

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7132 · function

```
bool UStaticMesh::SetUVChannel(int32 LODIndex,int32 UVChannelIndex,const TMap<FVertexInstanceID,FVector2f> & TexCoords)
```

AST · строки 7132–7166

```
7134 Объявляет — FMeshDescription* MeshDescription = GetMeshDescription(LODIndex);
7135 Если (!MeshDescription)
7137   Возвращает false
7140 Если (TexCoords.Num() < MeshDescription->VertexInstances().Num())
7142   Возвращает false
7145 Вызывает Modify()
7147 Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
7149 Объявляет — TMeshAttributesRef<FVertexInstanceID, FVector2f> UVs = Attributes.GetVertexInstanceUVs();
7150 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription->VertexInstances().GetElementIDs())
7152   Если (const FVector2f* UVCoord = TexCoords.Find(VertexInstanceID))
7154     Вызывает UVs.Set(VertexInstanceID, UVChannelIndex, *UVCoord)
7156   Иначе
7158     Вызывает ensureMsgf(false, TEXT("Tried to apply UV data that did not match the StaticMesh MeshDescription."))
7162 Вызывает CommitMeshDescription(LODIndex)
7163 Вызывает PostEditChange()
7165 Возвращает true
```

<a id="sym-1354052"></a>

## UStaticMesh::GetNumUVChannels

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7170 · function

```
int32 UStaticMesh::GetNumUVChannels(int32 LODIndex) const
```

AST · строки 7170–7182

```
7172 Объявляет — int32 NumUVChannels = 0;
7173 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7174   Объявляет — FMeshDescription* MeshDescription = GetMeshDescription(LODIndex);
7175   Если (MeshDescription && !MeshDescription->IsEmpty())
7177     Объявляет — FStaticMeshConstAttributes Attributes(*MeshDescription);
7178     Записывает в NumUVChannels значение Attributes.GetVertexInstanceUVs().GetNumChannels()
7181 Возвращает NumUVChannels
```

<a id="sym-1354053"></a>

## UStaticMesh::CacheDerivedData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7184 · function

```
void UStaticMesh::CacheDerivedData()
```

AST с фрагментами · строки 7184–7262

```
7186 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::CacheDerivedData)
7187 Вызывает LLM_SCOPE_BYNAME(TEXT("AssetCompilation/StaticMesh"))
7189 Объявляет — const bool bIsInGameThread = IsInGameThread();
7191 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7192   Вызывает ConvertLegacySourceData()
7194   Если (!HasCachedNaniteAssemblyReferences() && ensureMsgf(bIsInGameThread, TEXT("Nanite Assembly references were not pre-cached on the game thread. Build will likely fail")))
7197     Вызывает RecacheNaniteAssemblyReferences()
7201 Объявляет — ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
7202 Объявляет — ITargetPlatform* RunningPlatform = TargetPlatformManager.GetRunningTargetPlatform();
7203 Вызывает check(RunningPlatform)
7204 Объявляет — const FStaticMeshLODSettings& LODSettings = RunningPlatform->GetStaticMeshLODSettings();
7206 Объявляет — TUniquePtr<class FStaticMeshRenderData> OldMeshRenderData;
7207 Если (GetRenderData())
7211   Если (bIsInGameThread)
7215     Если (GDistanceFieldAsyncQueue)
7217       Вызывает GDistanceFieldAsyncQueue->CancelBuild(this)
7220     Если (GCardRepresentationAsyncQueue)
7222       Вызывает GCardRepresentationAsyncQueue->CancelBuild(this)
7226   Если (AreRenderingResourcesInitialized())
7228     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OldMeshRenderData = MoveTemp(RenderData);
7230     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
7234 Вызывает SetRenderData(MakeUnique<FStaticMeshRenderData>())
7235 Вызывает GetRenderData()->Cache(RunningPlatform, this, LODSettings)
7238 Если (OldMeshRenderData)
7242   Вызывает OldMeshRenderData->ReleaseResources()
7244   Если (IsInGameThread())
7246     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OldMeshRenderDataFence)
7249     Вызывает ReleaseResourcesFence.BeginFence()
7250     Вызывает ReleaseResourcesFence.Wait()
7252   Иначе
7256     Вызывает ENQUEUE_RENDER_COMMAND(DestroyOldMeshRenderData)( [OldMeshRenderData = MoveTemp(OldMeshRenderData)](FRHICommandListBase&) mutable { })
```

<a id="sym-1354054"></a>

## UStaticMesh::CacheDerivedData::__anon2175820d1802

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7258 · function

```
UStaticMesh::CacheDerivedData::__anon2175820d1802(FRHICommandListBase&)
```

Лямбда AST · строки 7258–7259

```
7257 Захват лямбды — [OldMeshRenderData = MoveTemp(OldMeshRenderData)]
7258 Пустое тело функции.
```

<a id="sym-1354055"></a>

## UStaticMesh::PrepareDerivedDataForActiveTargetPlatforms

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7264 · function

```
void UStaticMesh::PrepareDerivedDataForActiveTargetPlatforms()
```

AST · строки 7264–7283

```
7266 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::PrepareDerivedDataForActiveTargetPlatforms)
7268 Объявляет — ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
7269 Объявляет — ITargetPlatform* RunningPlatform = TargetPlatformManager.GetRunningTargetPlatform();
7270 Объявляет — const TArray<ITargetPlatform*>& TargetPlatforms = TargetPlatformManager.GetActiveTargetPlatforms();
7271 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < TargetPlatforms.Num(); ++PlatformIndex)
7273   Объявляет — ITargetPlatform* Platform = TargetPlatforms[PlatformIndex];
7274   Если (Platform != RunningPlatform)
7276     Вызывает GetPlatformStaticMeshRenderData(this, Platform)
7282 Вызывает ClearAllCachedCookedPlatformData()
```

<a id="sym-1354056"></a>

## UStaticMesh::CalculateExtendedBounds

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7287 · function

```
void UStaticMesh::CalculateExtendedBounds()
```

AST с фрагментами · строки 7287–7320

```
7289 Объявляет — FBoxSphereBounds Bounds(ForceInit);
7290 Ветка препроцессора — #if WITH_EDITOR
7291   Если (CachedMeshDescriptionBounds.IsSet())
7293     Записывает в Bounds значение CachedMeshDescriptionBounds.GetValue()
7295   Фрагмент с неоднозначным синтаксисом — else
7298 Если (GetRenderData())
7300   Записывает в Bounds значение GetRenderData()->Bounds
7305 Если (!GetNegativeBoundsExtension().IsZero() || !GetPositiveBoundsExtension().IsZero())
7308   Объявляет — FVector Min = Bounds.Origin - Bounds.BoxExtent;
7309   Объявляет — FVector Max = Bounds.Origin + Bounds.BoxExtent;
7311   Обновляет Min операцией -= с GetNegativeBoundsExtension()
7312   Обновляет Max операцией += с GetPositiveBoundsExtension()
7314   Записывает в Bounds.Origin значение (Min + Max) / 2
7315   Записывает в Bounds.BoxExtent значение (Max - Min) / 2
7316   Записывает в Bounds.SphereRadius значение Bounds.BoxExtent.Size()
7319 Вызывает SetExtendedBounds(Bounds)
```

<a id="sym-1354057"></a>

## UStaticMesh::GetLODPathName

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7322 · function

```
FName UStaticMesh::GetLODPathName(const UStaticMesh * Mesh,int32 LODIndex)
```

AST · строки 7322–7329

```
7324 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
7325   Возвращает FName(FString::Printf(TEXT("%s [LOD%d]"), Mesh ? *Mesh->GetPathName() : TEXT("UnknownStaticMesh"), LODIndex))
7326   Ветка препроцессора — #else
7327     Возвращает NAME_None
```

<a id="sym-1354058"></a>

## LLM_DEFINE_TAG

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7335 · prototype

```
LLM_DEFINE_TAG(StaticMesh_Serialize)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1354059"></a>

## UStaticMesh::Serialize

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7340 · function

```
void UStaticMesh::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 7340–7674

```
7342 Вызывает LLM_SCOPE_BYNAME(TEXT("StaticMesh/Serialize"))
7344 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT("UStaticMesh::Serialize"), STAT_StaticMesh_Serialize, STATGROUP_LoadTime )
7346 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::Serialize)
7348 Вызывает SCOPE_MS_ACCUMULATOR(STAT_StaticMesh_SerializeFull)
7351 Если (IsCompiling() && Ar.ShouldSkipCompilingAssets())
7353   Завершает вызов без значения
7356 Ветка препроцессора — #if WITH_EDITOR
7358   Если (!IsInAsyncLoadingThread() && !IsInParallelLoadingThread())
7364     Объявляет — FStaticMeshCompilingManager::FFinishCompilationOptions FinishCompilationOptions;
7365     Записывает в FinishCompilationOptions.bIncludeDependentMeshes значение Ar.IsLoading()
7366     Вызывает FStaticMeshCompilingManager::Get().FinishCompilation({this}, FinishCompilationOptions)
7371 Вызывает SCOPE_MS_ACCUMULATOR(STAT_StaticMesh_SerializeParent)
7372 Вызывает Super::Serialize(Ar)
7375 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
7376 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
7377 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
7378 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
7379 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
7380 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
7381 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
7383 Объявляет — FStripDataFlags StripFlags( Ar );
7385 Объявляет — bool bCooked = Ar.IsCooking();
7386 Операция — Ar << bCooked
7388 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7389   Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_REMOVE_ZERO_TRIANGLE_SECTIONS)
7391     Вызывает GStaticMeshesThatNeedMaterialFixup.Set(this)
7395 Объявляет — UBodySetup* LocalBodySetup = GetBodySetup();
7396 Операция — Ar << LocalBodySetup
7397 Вызывает SetBodySetup(LocalBodySetup)
7399 Если (Ar.UEVer() >= VER_UE4_STATIC_MESH_STORE_NAV_COLLISION)
7401   Объявляет — UNavCollisionBase* LocalNavCollision = GetNavCollision();
7402   Операция — Ar << LocalNavCollision
7403   Вызывает SetNavCollision(LocalNavCollision)
7405   Ветка препроцессора — #if WITH_EDITOR
7406     Если ((GetBodySetup() != nullptr) && bHasNavigationData && (GetNavCollision() == nullptr))
7410       Если (Ar.IsPersistent() && Ar.IsLoading() && (Ar.GetDebugSerializationFlags() & DSF_EnableCookerWarnings))
7412         Вызывает UE_LOGF(LogStaticMesh, Warning, "Serialized NavCollision but it was null (%ls) NavCollision will be created dynamicaly at cook time.  Please resave package %ls.", *GetName(), *GetOutermost()->GetPathName())
7417 Ветка препроцессора — #if WITH_EDITOR
7418   Объявляет — else if (bHasNavigationData && GetBodySetup() && (Ar.GetDebugSerializationFlags() & DSF_EnableCookerWarnings))
7420   Вызывает UE_LOGF(LogStaticMesh, Warning, "This StaticMeshes (%ls) NavCollision will be created dynamicaly at cook time.  Please resave %ls.", *GetName(), *GetOutermost()->GetPathName())
7424 Если (Ar.IsLoading() && Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::UseBodySetupCollisionProfile && GetBodySetup())
7426   Вызывает GetBodySetup()->DefaultInstance.SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
7429 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7430   Если ( !StripFlags.IsEditorDataStripped() && Ar.IsLoading() )
7432     Если ( Ar.UEVer() < VER_UE4_DEPRECATED_STATIC_MESH_THUMBNAIL_PROPERTIES_REMOVED )
7434       Объявляет — FRotator DummyThumbnailAngle;
7435       Объявляет — float DummyThumbnailDistance;
7436       Операция — Ar << DummyThumbnailAngle
7437       Операция — Ar << DummyThumbnailDistance
7440     Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::DeprecatedHighResSourceMesh)
7442       Объявляет — FString Deprecated_HighResSourceMeshName;
7443       Объявляет — uint32 Deprecated_HighResSourceMeshCRC;
7445       Операция — Ar << Deprecated_HighResSourceMeshName
7446       Операция — Ar << Deprecated_HighResSourceMeshCRC
7451 Если ( Ar.IsCountingMemory() )
7454   Если (GetBodySetup())
7456     Вызывает GetBodySetup()->Serialize( Ar )
7459   Если ( GetNavCollision() )
7461     Вызывает GetNavCollision()->Serialize( Ar )
7468 Объявляет — FGuid LocalLightingGuid = GetLightingGuid();
7469 Операция — Ar << LocalLightingGuid
7470 Вызывает SetLightingGuid(LocalLightingGuid)
7471 Операция — Ar << Sockets
7473 Ветка препроцессора — #if WITH_EDITOR
7474   Если (!StripFlags.IsEditorDataStripped())
7476     Цикл — for (int32 i = 0; i < GetNumSourceModels(); ++i)
7478       Объявляет — FStaticMeshSourceModel& SrcModel = GetSourceModel(i);
7479       Вызывает SrcModel.SerializeBulkData(Ar, this)
7483       Если ( Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::DirLightsAreAtmosphereLightsByDefault)
7485         Записывает в SrcModel.BuildSettings.bUseBackwardsCompatibleF16TruncUVs значение true
7489     Если (Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::UPropertryForMeshSection)
7491       Вызывает GetSectionInfoMap().Serialize(Ar)
7496     Вызывает SetRequiresLODDistanceConversion(Ar.UEVer() < VER_UE4_STATIC_MESH_SCREEN_SIZE_LODS)
7497     Вызывает SetRequiresLODScreenSizeConversion(Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::LODsUseResolutionIndependentScreenSize)
7503 Если (bCooked && !IsTemplate() && !Ar.IsCountingMemory())
7505   Если (Ar.IsLoading())
7507     Вызывает SCOPE_MS_ACCUMULATOR(STAT_StaticMesh_RenderData)
7508     Объявляет — TUniquePtr<class FStaticMeshRenderData> LocalRenderData = MakeUnique<FStaticMeshRenderData>();
7509     Вызывает LocalRenderData->Serialize(Ar, this, bCooked)
7510     Если (FApp::CanEverRender() || !FPlatformProperties::RequiresCookedData())
7512       Вызывает SetRenderData(MoveTemp(LocalRenderData))
7515   Ветка препроцессора — #if WITH_EDITOR
7516     Объявляет — else if (Ar.IsSaving())
7518     Объявляет — FStaticMeshRenderData& PlatformRenderData = GetPlatformStaticMeshRenderData(this, Ar.CookingTarget());
7519     Вызывает PlatformRenderData.Serialize(Ar, this, bCooked)
7524 Если (Ar.UEVer() >= VER_UE4_SPEEDTREE_STATICMESH)
7526   Объявляет — bool bHasSpeedTreeWind = SpeedTreeWind.IsValid();
7527   Операция — Ar << bHasSpeedTreeWind
7529   Если (bHasSpeedTreeWind)
7531     Если (!SpeedTreeWind.IsValid())
7533       Записывает в SpeedTreeWind значение TSharedPtr<FSpeedTreeWind>(new FSpeedTreeWind)
7536     Операция — Ar << *SpeedTreeWind
7540 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7541   Если ( Ar.IsLoading() && Ar.UEVer() < VER_UE4_ASSET_IMPORT_DATA_AS_JSON && !GetAssetImportData())
7544     Вызывает SetAssetImportData(NewObject<UAssetImportData>(this, TEXT("AssetImportData")))
7548   Если ( Ar.IsLoading() && Ar.UEVer() < VER_UE4_ADDED_FBX_ASSET_IMPORT_DATA && GetAssetImportData() )
7551     Объявляет — FAssetImportInfo Info;
7552     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Info.Insert(FAssetImportInfo::FSourceFile(SourceFilePath_DEPRECATED));
7554     Записывает в GetAssetImportData()->SourceData значение MoveTemp(Info)
7556     Записывает в SourceFilePath_DEPRECATED значение TEXT("")
7557     Записывает в SourceFileTimestamp_DEPRECATED значение TEXT("")
7558     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
7561   Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::DistanceFieldSelfShadowBias)
7563     Записывает в DistanceFieldSelfShadowBias значение GetSourceModel(0).BuildSettings.DistanceFieldBias_DEPRECATED * 10.0f
7566   Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::NaniteFallbackTarget)
7568     Если ( GetNaniteSettings().FallbackRelativeError != 1.0f )
7570       Записывает в GetNaniteSettings().FallbackTarget значение ENaniteFallbackTarget::RelativeError
7572     Иначе
7572       Если ( GetNaniteSettings().FallbackPercentTriangles != 1.0f )
7574         Записывает в GetNaniteSettings().FallbackTarget значение ENaniteFallbackTarget::PercentTriangles
7578   Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::RefactorMeshEditorMaterials)
7581     Объявляет — TArray<FStaticMaterial>& StaticMaterialsArray = GetStaticMaterials();
7582     Операция — Ar << StaticMaterialsArray
7583     Вызывает UpdateStaticMaterialsInfoCache(StaticMaterialsArray)
7585   Ветка препроцессора — #if WITH_EDITORONLY_DATA
7586     Объявляет — else if (Ar.IsLoading())
7588     Объявляет — TArray<UMaterialInterface*> Unique_Materials_DEPRECATED;
7589     Объявляет — TArray<FName> MaterialSlotNames;
7590     Объявляет — TArray<FStaticMaterial>& StaticMaterialsArray = GetStaticMaterials();
7591     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (UMaterialInterface *MaterialInterface : Materials_DEPRECATED)
7594     Объявляет — FName MaterialSlotName = MaterialInterface != nullptr ? MaterialInterface->GetFName() : NAME_None;
7595     Объявляет — int32 NameCounter = 1;
7596     Если (MaterialInterface)
7598       Цикл с условием — while (MaterialSlotName != NAME_None && MaterialSlotNames.Find(MaterialSlotName) != INDEX_NONE)
7600         Объявляет — FString MaterialSlotNameStr = MaterialInterface->GetName() + TEXT("_") + FString::FromInt(NameCounter);
7601         Записывает в MaterialSlotName значение FName(*MaterialSlotNameStr)
7602         Операция — NameCounter++
7605     Вызывает MaterialSlotNames.Add(MaterialSlotName)
7606     Вызывает StaticMaterialsArray.Add(FStaticMaterial(MaterialInterface, MaterialSlotName))
7607     Объявляет — int32 UniqueIndex = Unique_Materials_DEPRECATED.AddUnique(MaterialInterface);
7608     Ветка препроцессора — #if WITH_EDITOR
7610       Записывает в bCleanUpRedundantMaterialPostLoad значение GetStaticMaterials().Num() > 1
7613     Вызывает UpdateStaticMaterialsInfoCache(StaticMaterialsArray)
7614     Вызывает Materials_DEPRECATED.Empty()
7615     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
7621   Ветка препроцессора — #if WITH_EDITOR
7622     Объявляет — bool bHasSpeedTreeWind = SpeedTreeWind.IsValid();
7623     Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::SpeedTreeBillboardSectionInfoFixup && bHasSpeedTreeWind)
7626       Если (GetNumSourceModels() > 1)
7629         Объявляет — const int32 LODIndex = GetNumSourceModels() - 1;
7630         Объявляет — FStaticMeshSourceModel& SourceModel = GetSourceModel(LODIndex);
7635         Вызывает ensure(!SourceModel.RawMeshBulkData->IsEmpty())
7636         Объявляет — FRawMesh RawMesh;
7637         Вызывает SourceModel.RawMeshBulkData->LoadRawMesh(RawMesh)
7640         Объявляет — bool bQuadVertices = ((RawMesh.VertexPositions.Num() % 4) == 0);
7643         Объявляет — uint32 Key = GetMeshMaterialKey(LODIndex, 0);
7644         Объявляет — bool bSectionInfoExists = GetSectionInfoMap().Map.Contains(Key);
7645         Если (!bSectionInfoExists && bQuadVertices)
7647           Объявляет — FMeshSectionInfo Info;
7649           Записывает в Info.MaterialIndex значение GetStaticMaterials().Num() - 1
7650           Вызывает GetSectionInfoMap().Set(LODIndex, 0, Info)
7651           Вызывает GetOriginalSectionInfoMap().Set(LODIndex, 0, Info)
7657   Ветка препроцессора — #if WITH_EDITORONLY_DATA
7658     Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FixedTangentTransformForNonuniformBuildScale)
7660       Объявляет — bool bHasNonUniformSourceModel = false;
7661       Объявляет — int32 NumSourceModels = GetNumSourceModels();
7662       Цикл — for (int32 LODIndex = 0; LODIndex < NumSourceModels; ++LODIndex)
7664         Объявляет — const FStaticMeshSourceModel& SourceModel = GetSourceModel(LODIndex);
7665         Если (!SourceModel.BuildSettings.BuildScale3D.AllComponentsEqual())
7667           Записывает в bHasNonUniformSourceModel значение true
7671       Вызывает SetLegacyTangentScaling(bHasNonUniformSourceModel)
```

<a id="sym-1354060"></a>

## UStaticMesh::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7676 · function

```
bool UStaticMesh::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7676–7679

```
7678 Возвращает false
```

<a id="sym-1354061"></a>

## UStaticMesh::IsAsyncTaskComplete

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7683 · function

```
bool UStaticMesh::IsAsyncTaskComplete() const
```

AST · строки 7683–7686

```
7685 Возвращает AsyncTask == nullptr || AsyncTask->IsWorkDone()
```

<a id="sym-1354062"></a>

## UStaticMesh::AcquireAsyncProperty

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7688 · function

```
void UStaticMesh::AcquireAsyncProperty(EStaticMeshAsyncProperties AsyncProperties)
```

AST · строки 7688–7691

```
7690 Обновляет LockedProperties операцией |= с (uint32)AsyncProperties
```

<a id="sym-1354063"></a>

## UStaticMesh::ReleaseAsyncProperty

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7693 · function

```
void UStaticMesh::ReleaseAsyncProperty(EStaticMeshAsyncProperties AsyncProperties)
```

AST · строки 7693–7696

```
7695 Обновляет LockedProperties операцией &= с ~(uint32)AsyncProperties
```

<a id="sym-1354064"></a>

## UStaticMesh::GetBuildRequiredMemoryEstimate

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7698 · function

```
int64 UStaticMesh::GetBuildRequiredMemoryEstimate() const
```

AST · строки 7698–7733

```
7701 Объявляет — int64 BiggestBulkDataSize = -1;
7702 Если (GetHiResSourceModel().GetMeshDescriptionBulkData())
7704   Записывает в BiggestBulkDataSize значение FMath::Max(BiggestBulkDataSize, GetHiResSourceModel().GetMeshDescriptionBulkData()->GetBulkDataSize())
7707 Перебор — for (const FStaticMeshSourceModel& Model : GetSourceModels())
7709   Если (Model.GetMeshDescriptionBulkData())
7711     Записывает в BiggestBulkDataSize значение FMath::Max(BiggestBulkDataSize, Model.GetMeshDescriptionBulkData()->GetBulkDataSize())
7714   Если (Model.RawMeshBulkData)
7716     Записывает в BiggestBulkDataSize значение FMath::Max(BiggestBulkDataSize, Model.RawMeshBulkData->GetBulkData().GetBulkDataSize())
7720 Если (BiggestBulkDataSize == 0)
7725   Возвращает 1024 * 1024 * 4
7732 Возвращает BiggestBulkDataSize * 7
```

<a id="sym-1354065"></a>

## UStaticMesh::PostLoad

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7740 · function

```
void UStaticMesh::PostLoad()
```

AST с фрагментами · строки 7740–7857

```
7742 Вызывает LLM_SCOPE(ELLMTag::StaticMesh)
7743 Вызывает Super::PostLoad()
7745 Ветка препроцессора — #if WITH_EDITOR
7746   Объявляет — FStaticMeshAsyncBuildScope AsyncBuildScope(this);
7751 Объявляет — TUniquePtr<FStaticMeshPostLoadContext> Context = MakeUnique<FStaticMeshPostLoadContext>();
7752 Вызывает BeginPostLoadInternal(*Context)
7754 Ветка препроцессора — #if WITH_EDITOR
7755   Если (FStaticMeshCompilingManager::Get().IsAsyncCompilationAllowed(this))
7757     Вызывает FModuleManager::Get().LoadModuleChecked<IMeshUtilities>(TEXT("MeshUtilities"))
7760     Объявляет — ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
7761     Объявляет — ITargetPlatform* RunningPlatform = TargetPlatformManager.GetRunningTargetPlatform();
7762     Вызывает check(RunningPlatform)
7763     Вызывает IMeshBuilderModule::GetForPlatform(RunningPlatform)
7766     Объявляет — const TArray<ITargetPlatform*>& TargetPlatforms = TargetPlatformManager.GetActiveTargetPlatforms();
7767     Перебор — for (ITargetPlatform* Platform : TargetPlatforms)
7769       Если (Platform != RunningPlatform)
7771         Вызывает IMeshBuilderModule::GetForPlatform(Platform)
7775     Объявляет — FQueuedThreadPool* StaticMeshThreadPool = FStaticMeshCompilingManager::Get().GetThreadPool();
7776     Объявляет — EQueuedWorkPriority BasePriority = FStaticMeshCompilingManager::Get().GetBasePriority(this);
7781     Если (ComplexCollisionMesh && ComplexCollisionMesh->IsCompiling())
7783       Вызывает FStaticMeshCompilingManager::Get().FinishCompilation({ ComplexCollisionMesh })
7786     Записывает в AsyncTask значение MakeUnique<FStaticMeshAsyncBuildTask>(this, MoveTemp(Context))
7787     Если (!HasAnyDependenciesCompiling())
7789       Вызывает AsyncTask->StartBackgroundTask(StaticMeshThreadPool, BasePriority, EQueuedWorkFlags::DoNotRunInsideBusyWait, GetBuildRequiredMemoryEstimate(), TEXT("StaticMesh"))
7792     Если (IsNaniteAssembly())
7794       Вызывает FStaticMeshCompilingManager::Get().AddStaticMeshesWithDependencies({this})
7796     Иначе
7798       Вызывает FStaticMeshCompilingManager::Get().AddStaticMeshes({this})
7801   Фрагмент с неоднозначным синтаксисом — else
7804 Вызывает ExecutePostLoadInternal(*Context)
7805 Вызывает FinishPostLoadInternal(*Context)
7809 Если (IsResourcePSOPrecachingEnabled() && GetRenderData() != nullptr)
7812   Объявляет — ERHIFeatureLevel::Type FeatureLevel = GetWorld() ? GetWorld()->GetFeatureLevel() : GMaxRHIFeatureLevel;
7813   Объявляет — EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(FeatureLevel);
7814   Объявляет — bool bUseNanite = UseNanite(ShaderPlatform) && HasValidNaniteData();
7816   Объявляет — bool bAnySectionCastsShadows = false;
7817   Объявляет — TArray<int16, TInlineAllocator<2>> UsedMaterialIndices;
7818   Перебор — for (FStaticMeshLODResources& LODRenderData : GetRenderData()->LODResources)
7820     Перебор — for (FStaticMeshSection& RenderSection : LODRenderData.Sections)
7822       Вызывает UsedMaterialIndices.AddUnique(RenderSection.MaterialIndex)
7823       Обновляет bAnySectionCastsShadows операцией |= с RenderSection.bCastShadow
7828   Объявляет — FPSOPrecacheParams PrecachePSOParams;
7829   Записывает в PrecachePSOParams.bCastShadow значение bAnySectionCastsShadows
7830   Вызывает PrecachePSOParams.SetMobility(EComponentMobility::Movable)
7832   Объявляет — TArray<const FVertexFactoryType*, TInlineAllocator<2>> CachingFactories;
7833   Если (bUseNanite)
7835     Вызывает CachingFactories.Add(&FNaniteVertexFactory::StaticType)
7837   Иначе
7839     Вызывает CachingFactories.Add(&FLocalVertexFactory::StaticType)
7842   Перебор — for (uint16 MaterialIndex : UsedMaterialIndices)
7844     Объявляет — UMaterialInterface* MaterialInterface = GetMaterial(MaterialIndex);
7845     Если (MaterialInterface)
7847       Перебор — for (const FVertexFactoryType* VFType : CachingFactories)
7849         Если (IsComponentPSOPrecachingEnabled())
7851           Вызывает MaterialInterface->PrecachePSOs(VFType, PrecachePSOParams)
```

<a id="sym-1354066"></a>

## UStaticMesh::DeclareConstructClasses

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7860 · function

```
void UStaticMesh::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 7860–7865

```
7862 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
7863 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UStaticMeshDescriptionBulkData::StaticClass()))
7864 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(TEXT("/Script/NavigationSystem.NavCollision")))
```

<a id="sym-1354067"></a>

## UStaticMesh::AppendToClassSchema

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7866 · function

```
void UStaticMesh::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

AST · строки 7866–7871

```
7868 Вызывает Super::AppendToClassSchema(Context)
7869 Вызывает AppendMeshCardConstantsToClassSchema(Context)
7870 Вызывает AppendDistanceFieldConstantsToClassSchema(Context)
```

<a id="sym-1354068"></a>

## UStaticMesh::BeginPostLoadInternal

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 7874 · function

```
void UStaticMesh::BeginPostLoadInternal(FStaticMeshPostLoadContext & Context)
```

AST · строки 7874–8023

```
7876 Ветка препроцессора — #if WITH_EDITOR
7877   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::BeginPostLoadInternal)
7881   Вызывает GetStaticMeshDerivedDataVersion()
7883   Вызывает CheckForMissingShaderModels()
7886   Вызывает AcquireAsyncProperty()
7889   Объявляет — FStaticMeshAsyncBuildScope AsyncBuildScope(this);
7891   Вызывает FMeshBudgetProjectSettingsUtils::SetLodGroupForStaticMesh(this)
7893   Если (GetNumSourceModels() > 0)
7895     Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GenerateMeshDistanceFields"));
7897     Если (CVar->GetValueOnAnyThread(true) != 0 || bGenerateMeshDistanceField)
7899       Цикл — for (int32 MaterialIndex = 0; MaterialIndex < GetStaticMaterials().Num(); MaterialIndex++)
7901         Объявляет — UMaterialInterface* MaterialInterface = GetStaticMaterials()[MaterialIndex].MaterialInterface;
7902         Если (MaterialInterface)
7905           Вызывает MaterialInterface->ConditionalPostLoad()
7909       Объявляет — UStaticMesh* DistanceFieldReplacementMesh = GetSourceModel(0).BuildSettings.DistanceFieldReplacementMesh;
7911       Если (DistanceFieldReplacementMesh)
7913         Вызывает DistanceFieldReplacementMesh->ConditionalPostLoad()
7918   Записывает в Context.bIsCookedForEditor значение GetOutermost()->bIsCookedForEditor
7919   Если (!Context.bIsCookedForEditor)
7922     Если (GetLinkerUEVersion() < VER_UE4_BUILD_SCALE_VECTOR)
7924       Объявляет — int32 NumLODs = GetNumSourceModels();
7925       Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
7927         Объявляет — FStaticMeshSourceModel& SrcModel = GetSourceModel(LODIndex);
7928         Записывает в SrcModel.BuildSettings.BuildScale3D значение FVector(SrcModel.BuildSettings.BuildScale_DEPRECATED)
7932     Если (GetLinkerUEVersion() < VER_UE4_LIGHTMAP_MESH_BUILD_SETTINGS)
7934       Цикл — for (int32 i = 0; i < GetNumSourceModels(); i++)
7936         Записывает в GetSourceModel(i).BuildSettings.bGenerateLightmapUVs значение false
7940     Если (GetLinkerUEVersion() < VER_UE4_MIKKTSPACE_IS_DEFAULT)
7942       Цикл — for (int32 i = 0; i < GetNumSourceModels(); ++i)
7944         Записывает в GetSourceModel(i).BuildSettings.bUseMikkTSpace значение true
7948     Если (GetLinkerUEVersion() < VER_UE4_BUILD_MESH_ADJ_BUFFER_FLAG_EXPOSED)
7950       Объявляет — FRawMesh TempRawMesh;
7951       Объявляет — uint32 TotalIndexCount = 0;
7953       Цикл — for (int32 i = 0; i < GetNumSourceModels(); ++i)
7960         Если (!GetSourceModel(i).RawMeshBulkData->IsEmpty())
7962           Вызывает GetSourceModel(i).RawMeshBulkData->LoadRawMesh(TempRawMesh)
7963           Обновляет TotalIndexCount операцией += с TempRawMesh.WedgeIndices.Num()
7969     Если (GUpdateMeshLODGroupSettingsAtLoad && GetLODGroup() != NAME_None)
7971       Вызывает SetLODGroup(GetLODGroup())
7974     Вызывает FModuleManager::Get().LoadModule("NaniteBuilder")
7975     Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
7976     Вызывает MeshUtilities.FixupMaterialSlotNames(this)
7978     Объявляет — const int32 CustomVersion = GetLinkerCustomVersion(FReleaseObjectVersion::GUID);
7979     Если (GetLinkerUEVersion() < VER_UE4_STATIC_MESH_EXTENDED_BOUNDS || CustomVersion < FReleaseObjectVersion::StaticMeshExtendedBoundsFix)
7982       Записывает в Context.bShouldComputeExtendedBounds значение true
7983       Вызывает UE_LOGF(LogStaticMesh, Log, "%ls should be resaved to improve async compilation performance.", *GetFullName())
7985     Иначе
7988       Вызывает ReleaseAsyncProperty(EStaticMeshAsyncProperties::ExtendedBounds)
7992   Записывает в Context.bIsCookedForEditor значение GetOutermost()->bIsCookedForEditor
7993   Записывает в Context.bNeedsMaterialFixup значение GStaticMeshesThatNeedMaterialFixup.Get(this)
7996 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7997   Записывает в Context.bNeedsMeshUVDensityFix значение GetLinkerCustomVersion(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::FixedMeshUVDensity
8000   Если (ComplexCollisionMesh && ComplexCollisionMesh != this)
8002     Вызывает ComplexCollisionMesh->ConditionalPostLoad()
8006   Вызывает RecacheNaniteAssemblyReferences(false)
8010 Если (GetBodySetup() == nullptr)
8012   Вызывает CreateBodySetup()
8016 Если (bHasNavigationData && GetBodySetup() != nullptr)
8018   Если (GetNavCollision() == nullptr)
8020     Вызывает SetNavCollision(UNavCollisionBase::ConstructNew(*this))
```

<a id="sym-1354069"></a>

## UStaticMesh::ExecutePostLoadInternal

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8025 · function

```
void UStaticMesh::ExecutePostLoadInternal(FStaticMeshPostLoadContext & Context)
```

AST с фрагментами · строки 8025–8371

```
8027 Ветка препроцессора — #if WITH_EDITOR
8028   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::ExecutePostLoadInternal)
8030   Если (!Context.bIsCookedForEditor)
8033     Вызывает CacheDerivedData()
8034     Если (IsNaniteAssembly())
8036       Вызывает CalculateExtendedBounds()
8040   Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
8042     Завершает вызов без значения
8045   Вызывает GetBodySetup()->CreatePhysicsMeshes()
8047   Если (!Context.bIsCookedForEditor)
8051     Если (GetRenderData() && bCleanUpRedundantMaterialPostLoad)
8053       Объявляет — bool bMaterialChange = false;
8054       Объявляет — TArray<FStaticMaterial> CompactedMaterial;
8055       Цикл — for (int32 LODIndex = 0; LODIndex < GetRenderData()->LODResources.Num(); ++LODIndex)
8057         Если (GetRenderData()->LODResources.IsValidIndex(LODIndex))
8059           Объявляет — FStaticMeshLODResources& LOD = GetRenderData()->LODResources[LODIndex];
8060           Объявляет — const int32 NumSections = LOD.Sections.Num();
8061           Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
8063             Объявляет — const int32 MaterialIndex = LOD.Sections[SectionIndex].MaterialIndex;
8064             Если (GetStaticMaterials().IsValidIndex(MaterialIndex))
8066               Если (LODIndex == 0)
8069                 Вызывает CompactedMaterial.Add(GetStaticMaterials()[MaterialIndex])
8071               Иначе
8073                 Объявляет — FMeshSectionInfo MeshSectionInfo = GetSectionInfoMap().Get(LODIndex, SectionIndex);
8074                 Объявляет — int32 CompactedIndex = INDEX_NONE;
8075                 Если (GetStaticMaterials().IsValidIndex(MeshSectionInfo.MaterialIndex))
8077                   Цикл — for (int32 CompactedMaterialIndex = 0; CompactedMaterialIndex < CompactedMaterial.Num(); ++CompactedMaterialIndex)
8079                     Объявляет — const FStaticMaterial& StaticMaterial = CompactedMaterial[CompactedMaterialIndex];
8080                     Если (GetStaticMaterials()[MeshSectionInfo.MaterialIndex].MaterialInterface == StaticMaterial.MaterialInterface)
8082                       Записывает в CompactedIndex значение CompactedMaterialIndex
8083                       Выходит из ближайшего цикла или switch — break;
8088                 Если (CompactedIndex == INDEX_NONE)
8090                   Записывает в CompactedIndex значение CompactedMaterial.Add(GetStaticMaterials()[MaterialIndex])
8092                 Если (MeshSectionInfo.MaterialIndex != CompactedIndex)
8094                   Записывает в MeshSectionInfo.MaterialIndex значение CompactedIndex
8095                   Вызывает GetSectionInfoMap().Set(LODIndex, SectionIndex, MeshSectionInfo)
8096                   Записывает в bMaterialChange значение true
8104       Если (bMaterialChange || CompactedMaterial.Num() < GetStaticMaterials().Num())
8106         Вызывает GetStaticMaterials().Empty(CompactedMaterial.Num())
8107         Перебор — for (const FStaticMaterial& Material : CompactedMaterial)
8109           Вызывает GetStaticMaterials().Add(Material)
8112         Если (GetBodySetup())
8114           Вызывает GetBodySetup()->InvalidatePhysicsData()
8115           Вызывает UE_LOGF(LogStaticMesh, Warning, "Mesh %ls is recomputing physics on load. It must be resaved before it will cook deterministically. Please resave %ls.", *GetName(), *GetPathName())
8118       Записывает в bCleanUpRedundantMaterialPostLoad значение false
8121     Если (GetRenderData() && Context.bNeedsMaterialFixup)
8123       Вызывает FixupZeroTriangleSections()
8127   Если (GetRenderData())
8129     Ветка препроцессора — #if WITH_EDITORONLY_DATA
8130       Объявляет — FPerPlatformInt PerPlatformData = GetMinLOD();
8131       Объявляет — FPerQualityLevelInt PerQualityLevelData = GetQualityLevelMinLOD();
8135       Объявляет — bool bConvertMinLODData = (PerQualityLevelData.PerQuality.Num() == 0 && PerQualityLevelData.Default == 0) && (PerPlatformData.PerPlatform.Num() != 0 || PerPlatformData.Default != 0);
8137       Если (GEngine && GEngine->UseStaticMeshMinLODPerQualityLevels && bConvertMinLODData)
8140         Объявляет — const TArray<FName>& PlatformGroupNameArray = PlatformInfo::GetAllPlatformGroupNames();
8143         Объявляет — bool bAllPlatformsKnown = true;
8144         Перебор — for (const TPair<FName, int32>& Pair : PerPlatformData.PerPlatform)
8146           Объявляет — const bool bIsPlatformGroup = PlatformGroupNameArray.Contains(Pair.Key);
8147           Объявляет — const bool bIsKnownPlatform = (FDataDrivenPlatformInfoRegistry::GetPlatformInfo(Pair.Key).IniPlatformName.IsNone() == false);
8148           Если (!bIsPlatformGroup && !bIsKnownPlatform)
8150             Записывает в bAllPlatformsKnown значение false
8151             Выходит из ближайшего цикла или switch — break;
8155         Если (bAllPlatformsKnown)
8158           Записывает в PerQualityLevelData.Default значение PerPlatformData.Default
8161           Если (PerQualityLevelData.PerQuality.Num() == 0)
8163             Объявляет — TMap<FName, int32> SortedPerPlatforms = PerPlatformData.PerPlatform;
8164             Вызывает SortedPerPlatforms.KeySort([&](const FName& A, const FName& B) { return (PlatformGroupNameArray.Contains(A) > PlatformGroupNameArray.Contains(B)); })
8166             Перебор — for (const TPair<FName, int32>& Pair : SortedPerPlatforms)
8168               Объявляет — FSupportedQualityLevelArray QualityLevels;
8169               Объявляет — FString PlatformEntry = Pair.Key.ToString();
8171               Записывает в QualityLevels значение QualityLevelProperty::PerPlatformOverrideMapping(PlatformEntry, this)
8178               Перебор — for (int32& QLKey : QualityLevels)
8180                 Объявляет — int32* Value = PerQualityLevelData.PerQuality.Find(QLKey);
8181                 Если (Value != nullptr)
8183                   Записывает в *Value значение FMath::Min(Pair.Value, *Value)
8185                 Иначе
8187                   Вызывает PerQualityLevelData.PerQuality.Add(QLKey, Pair.Value)
8192           Вызывает SetQualityLevelMinLOD(PerQualityLevelData)
8199   Объявляет — FPerQualityLevelInt QualityLocalMinLOD;
8200   Объявляет — FPerPlatformInt LocalMinLOD;
8201   Объявляет — int32 MinAvailableLOD = INDEX_NONE;
8202   Объявляет — TArray<TPair<int32, FName>> InvalidMinLODs;
8203   Вызывает CheckForValidMinLODs(QualityLocalMinLOD, LocalMinLOD, MinAvailableLOD, InvalidMinLODs)
8204   Если (InvalidMinLODs.Num())
8206     Если (IsMinLodQualityLevelEnable())
8208       Вызывает SetQualityLevelMinLOD(QualityLocalMinLOD)
8210     Иначе
8212       Вызывает SetMinLOD(LocalMinLOD)
8215     Объявляет — TArray<FText> MinLODErrors;
8216     Перебор — for (const TPair<int32, FName>& InvalidMinLOD : InvalidMinLODs)
8218       Объявляет — const int32 LODIdx = InvalidMinLOD.Key;
8219       Объявляет — const FName OverrideName = InvalidMinLOD.Value;
8221       Объявляет — FFormatNamedArguments Arguments;
8222       Вызывает Arguments.Add(TEXT("MinLOD"), FText::AsNumber(LODIdx))
8223       Вызывает Arguments.Add(TEXT("MinAvailLOD"), FText::AsNumber(MinAvailableLOD))
8224       Вызывает Arguments.Add(TEXT("OverrideName"), FText::FromName(OverrideName))
8225       Если (OverrideName.IsNone())
8227         Вызывает MinLODErrors.Add(FText::Format(LOCTEXT("LoadError_BadMinLOD_Fixed", "Min LOD value of {MinLOD} is out of range 0..{MinAvailLOD} and has been adjusted to {MinAvailLOD}. Please verify and resave the asset."), Arguments))
8229       Иначе
8231         Вызывает MinLODErrors.Add(FText::Format(LOCTEXT("LoadError_BadMinLODWithOverride_Fixed", "Min LOD override of {MinLOD} for {OverrideName} is out of range 0..{MinAvailLOD} and has been adjusted to {MinAvailLOD}. Please verify and resave the asset."), Arguments))
8235     Если (IsRunningCommandlet())
8237       Перебор — for (const FText& MinLODError : MinLODErrors)
8239         Вызывает UE_ASSET_LOG(LogStaticMesh, Warning, this, TEXT("%s"), *MinLODError.ToString())
8242     Иначе
8244       Объявляет — TSharedRef<FUObjectToken> TokenRef = FUObjectToken::Create(this);
8245       Вызывает Async( EAsyncExecution::TaskGraphMainThread, // No choice to MoveTemp here, the SharedRef is not thread safe so it cannot // be copied to another thread, only moved. [Token = MoveTemp(TokenRef), MinAvailableLOD, MinLODErrors]() { for (const FText& MinLODError : MinLODErrors) { FMessageLog("LoadErrors").Warning() ->AddToken(Token) ->AddToken(FTextToken::Create(MinLODError)); } FMessageLog("LoadErrors").Open(); } )
8266 Ветка препроцессора — #if WITH_EDITORONLY_DATA
8267   Если (Context.bNeedsMeshUVDensityFix)
8269     Вызывает UpdateUVChannelData(true)
8273 Вызывает EnforceLightmapRestrictions()
8275 Ветка препроцессора — #if WITH_EDITOR
8276   Если (Context.bShouldComputeExtendedBounds)
8278     Вызывает CalculateExtendedBounds()
8279     Вызывает ReleaseAsyncProperty(EStaticMeshAsyncProperties::ExtendedBounds)
8287   Если (GetRequiresLODDistanceConversion())
8290     Вызывает ConvertLegacyLODDistance()
8293   Если (GetRequiresLODScreenSizeConversion())
8296     Вызывает ConvertLegacyLODScreenArea()
8301   Объявляет — FMeshSectionInfoMap TempOldSectionInfoMap = GetSectionInfoMap();
8302   Вызывает GetSectionInfoMap().Clear()
8303   Если (GetRenderData())
8305     Цикл — for (int32 LODResourceIndex = 0; LODResourceIndex < GetRenderData()->LODResources.Num(); ++LODResourceIndex)
8307       Объявляет — FStaticMeshLODResources& LOD = GetRenderData()->LODResources[LODResourceIndex];
8308       Цикл — for (int32 SectionIndex = 0; SectionIndex < LOD.Sections.Num(); ++SectionIndex)
8310         Если (TempOldSectionInfoMap.IsValidSection(LODResourceIndex, SectionIndex))
8312           Объявляет — FMeshSectionInfo Info = TempOldSectionInfoMap.Get(LODResourceIndex, SectionIndex);
8313           Если (GetStaticMaterials().IsValidIndex(Info.MaterialIndex))
8316             Вызывает GetSectionInfoMap().Set(LODResourceIndex, SectionIndex, Info)
8318           Иначе
8321             Объявляет — const int32 MaterialIndex = LOD.Sections[SectionIndex].MaterialIndex;
8322             Если (GetStaticMaterials().IsValidIndex(MaterialIndex))
8324               Записывает в Info.MaterialIndex значение MaterialIndex
8325               Вызывает GetSectionInfoMap().Set(LODResourceIndex, SectionIndex, Info)
8329         Иначе
8332           Объявляет — const int32 MaterialIndex = LOD.Sections[SectionIndex].MaterialIndex;
8333           Если (GetStaticMaterials().IsValidIndex(MaterialIndex))
8335             Вызывает GetSectionInfoMap().Set(LODResourceIndex, SectionIndex, FMeshSectionInfo(MaterialIndex))
8339         Если (!GetOriginalSectionInfoMap().IsValidSection(LODResourceIndex, SectionIndex))
8341           Вызывает GetOriginalSectionInfoMap().Set(LODResourceIndex, SectionIndex, GetSectionInfoMap().Get(LODResourceIndex, SectionIndex))
8350   Если (!Context.bIsCookedForEditor)
8352     Вызывает PrepareDerivedDataForActiveTargetPlatforms()
8355   Вызывает ReleaseAsyncProperty(EStaticMeshAsyncProperties::SectionInfoMap)
8356   Вызывает ReleaseAsyncProperty(EStaticMeshAsyncProperties::OriginalSectionInfoMap)
8359   Вызывает ClearMeshDescriptions()
8361   Если (GetNavCollision())
8364     Вызывает GetBodySetup()->CreatePhysicsMeshes()
8365     Вызывает GetNavCollision()->Setup(GetBodySetup())
8368   Вызывает ReleaseAsyncProperty(EStaticMeshAsyncProperties::SourceModels)
8369   Вызывает ReleaseAsyncProperty(EStaticMeshAsyncProperties::HiResSourceModel)
```

<a id="sym-1354070"></a>

## UStaticMesh::ExecutePostLoadInternal::__anon2175820d1902

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8164 · function

```
UStaticMesh::ExecutePostLoadInternal::__anon2175820d1902(const FName& A, const FName& B)
```

Лямбда AST · строки 8164–8164

```
8164 Захват лямбды — [&]
8164 Возвращает (PlatformGroupNameArray.Contains(A) > PlatformGroupNameArray.Contains(B))
```

<a id="sym-1354071"></a>

## UStaticMesh::ExecutePostLoadInternal::__anon2175820d1a02

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8250 · function

```
UStaticMesh::ExecutePostLoadInternal::__anon2175820d1a02()
```

Лямбда AST · строки 8250–8259

```
8249 Захват лямбды — [Token = MoveTemp(TokenRef), MinAvailableLOD, MinLODErrors]
8251 Перебор — for (const FText& MinLODError : MinLODErrors)
8253   Вызывает FMessageLog("LoadErrors").Warning() ->AddToken(Token) ->AddToken(FTextToken::Create(MinLODError))
8258 Вызывает FMessageLog("LoadErrors").Open()
```

<a id="sym-1354072"></a>

## UStaticMesh::CheckForValidMinLODs

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8374 · function

```
void UStaticMesh::CheckForValidMinLODs(FPerQualityLevelInt & QualityLocalMinLOD,FPerPlatformInt & LocalMinLOD,int32 & OutMinAvailableLOD,TArray<TPair<int32,FName>> & OutInvalidMinLODs) const
```

AST · строки 8374–8413

```
8376 Объявляет — const FStaticMeshRenderData* LocalRenderData = GetRenderData();
8377 Если (!LocalRenderData)
8379   Завершает вызов без значения
8382 Записывает в OutMinAvailableLOD значение FMath::Max<int32>(LocalRenderData->LODResources.Num() - 1, 0)
8384 Объявляет — auto CheckValidMinLOD = [LocalRenderData, OutMinAvailableLOD, &OutInvalidMinLODs](int32& LODIdx, FName OverrideName) { if (!LocalRenderData->LODResources.IsValidIndex(LODIdx)) { OutInvalidMinLODs.Emplace(LODIdx, OverrideName); LODIdx = OutMinAvailableLOD; } };
8393 Если (IsMinLodQualityLevelEnable())
8395   Записывает в QualityLocalMinLOD значение GetQualityLevelMinLOD()
8396   Вызывает CheckValidMinLOD(QualityLocalMinLOD.Default, NAME_None)
8398   Цикл — for (TMap<int32, int32>::TIterator It(QualityLocalMinLOD.PerQuality); It; ++It)
8400     Вызывает CheckValidMinLOD(It.Value(), QualityLevelProperty::QualityLevelToFName(It.Key()))
8403 Иначе
8405   Записывает в LocalMinLOD значение GetMinLOD()
8406   Вызывает CheckValidMinLOD(LocalMinLOD.Default, NAME_None)
8408   Цикл — for (TMap<FName, int32>::TIterator It(LocalMinLOD.PerPlatform); It; ++It)
8410     Вызывает CheckValidMinLOD(It.Value(), It.Key())
```

<a id="sym-1354073"></a>

## UStaticMesh::CheckForValidMinLODs::__anon2175820d1b02

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8385 · function

```
UStaticMesh::CheckForValidMinLODs::__anon2175820d1b02(int32& LODIdx, FName OverrideName)
```

Лямбда AST · строки 8385–8391

```
8384 Захват лямбды — [LocalRenderData, OutMinAvailableLOD, &OutInvalidMinLODs]
8386 Если (!LocalRenderData->LODResources.IsValidIndex(LODIdx))
8388   Вызывает OutInvalidMinLODs.Emplace(LODIdx, OverrideName)
8389   Записывает в LODIdx значение OutMinAvailableLOD
```

<a id="sym-1354074"></a>

## UStaticMesh::CheckForMissingShaderModels

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8415 · function

```
void UStaticMesh::CheckForMissingShaderModels()
```

AST · строки 8415–8527

```
8417 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
8418   Объявляет — static bool bWarnedAboutMissingShaderModel = false;
8419   Если (GIsEditor && IsNaniteEnabled() && !bWarnedAboutMissingShaderModel)
8421     Объявляет — auto CopySM6Format = [](const TCHAR* ShaderFormatName, const TArray<FString>& SrcArray, TArray<FString>& DstArray) { if (SrcArray.Contains(ShaderFormatName)) { DstArray.AddUnique(ShaderFormatName); } };
8429     Объявляет — TArray<FString> D3D11TargetedShaderFormats;
8430     Объявляет — TArray<FString> D3D12TargetedShaderFormats;
8431     Объявляет — TArray<FString> WindowsVulkanTargetedShaderFormats;
8432     Объявляет — TArray<FString> WindowsTargetedRHIs;
8433     Объявляет — TArray<FString> LinuxVulkanTargetedShaderFormats;
8434     Объявляет — TArray<FString> LinuxTargetedRHIs;
8436     Ветка препроцессора — #if PLATFORM_WINDOWS
8439       Вызывает GConfig->GetArray(TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("TargetedRHIs"), WindowsTargetedRHIs, GEngineIni)
8442       Если (IsVulkanPlatform(GMaxRHIShaderPlatform))
8444         Вызывает GConfig->GetArray(TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("VulkanTargetedShaderFormats"), WindowsVulkanTargetedShaderFormats, GEngineIni)
8445         Вызывает CopySM6Format(TEXT("SF_VULKAN_SM6"), WindowsTargetedRHIs, WindowsVulkanTargetedShaderFormats)
8447       Иначе
8449         Вызывает GConfig->GetArray(TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("D3D11TargetedShaderFormats"), D3D11TargetedShaderFormats, GEngineIni)
8450         Вызывает GConfig->GetArray(TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("D3D12TargetedShaderFormats"), D3D12TargetedShaderFormats, GEngineIni)
8451         Вызывает CopySM6Format(TEXT("PCD3D_SM6"), WindowsTargetedRHIs, D3D12TargetedShaderFormats)
8454       Ветка препроцессора — #elif PLATFORM_LINUX
8456         Вызывает GConfig->GetArray(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), TEXT("VulkanTargetedShaderFormats"), LinuxVulkanTargetedShaderFormats, GEngineIni)
8457         Вызывает GConfig->GetArray(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), TEXT("TargetedRHIs"), LinuxTargetedRHIs, GEngineIni)
8458         Вызывает CopySM6Format(TEXT("SF_VULKAN_SM6"), LinuxTargetedRHIs, LinuxVulkanTargetedShaderFormats)
8459         Ветка препроцессора — #elif PLATFORM_MAC
8463     Объявляет — const bool bProjectUsesD3D = (D3D11TargetedShaderFormats.Num() + D3D12TargetedShaderFormats.Num()) > 0;
8464     Объявляет — const bool bProjectMissingD3DSM6 = (bProjectUsesD3D && !D3D12TargetedShaderFormats.Contains(TEXT("PCD3D_SM6")));
8466     Объявляет — const bool bProjectUsesWindowsVulkan = (WindowsVulkanTargetedShaderFormats.Num() > 0);
8467     Объявляет — const bool bProjectMissingWindowsVulkanSM6 = (bProjectUsesWindowsVulkan && !WindowsVulkanTargetedShaderFormats.Contains(TEXT("SF_VULKAN_SM6")));
8469     Объявляет — const bool bProjectUsesLinuxVulkan = (LinuxTargetedRHIs.Num() > 0) || (LinuxVulkanTargetedShaderFormats.Num() > 0);
8470     Объявляет — const bool bProjectMissingLinuxVulkanSM6 = (bProjectUsesLinuxVulkan && !LinuxVulkanTargetedShaderFormats.Contains(TEXT("SF_VULKAN_SM6")));
8472     Если (bProjectMissingD3DSM6 || bProjectMissingWindowsVulkanSM6 || bProjectMissingLinuxVulkanSM6)
8474       Записывает в bWarnedAboutMissingShaderModel значение true
8476       Объявляет — auto DismissNotification = [This = TStrongObjectPtr(this)] { if (UStaticMesh* Mesh = This.Get()) { if (TSharedPtr<SNotificationItem> NotificationPin = Mesh->ShaderModelNotificationPtr.Pin()) { NotificationPin->SetCompletionState(SNotificationItem::CS_None); NotificationPin->ExpireAndFadeout(); Mesh->ShaderModelNotificationPtr.Reset(); } } };
8489       Объявляет — auto OpenProjectSettings = []() { FGlobalTabmanager::Get()->TryInvokeTab(FName("ProjectSettings")); };
8494       Объявляет — FNotificationInfo Info(LOCTEXT("NeedProjectSettings", "Missing Project Settings!"));
8495       Записывает в Info.bFireAndForget значение false
8496       Записывает в Info.FadeOutDuration значение 0.0f
8497       Записывает в Info.ExpireDuration значение 0.0f
8498       Записывает в Info.WidthOverride значение FOptionalSize()
8500       Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("GuidelineDismiss", "Dismiss"), LOCTEXT("GuidelineDismissTT", "Dismiss this notification."), FSimpleDelegate::CreateLambda(DismissNotification), SNotificationItem::CS_None))
8506       Записывает в Info.Text значение LOCTEXT("NeedProjectSettings", "Missing Project Settings!")
8507       Записывает в Info.HyperlinkText значение LOCTEXT("ProjectSettingsHyperlinkText", "Open Project Settings")
8508       Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda(OpenProjectSettings)
8510       Если (bProjectMissingD3DSM6)
8512         Записывает в Info.SubText значение LOCTEXT("NaniteNeedsSM6Setting", "Shader Model 6 (SM6) is required to use Nanite assets. Please enable this in:\n  Project Settings -> Platforms -> Windows -> D3D12 Targeted Shader Formats\nNanite assets will not display properly until this is enabled.")
8514       Иначе
8514         Если (bProjectMissingWindowsVulkanSM6)
8516           Записывает в Info.SubText значение LOCTEXT("NaniteNeedsSM6VulkanSM6WindowsSetting", "Shader Model 6 (SM6) is required to use Nanite assets. Please enable this in:\n  Project Settings -> Platforms -> Windows -> Vulkan Targeted Shader Formats\nNanite assets will not display properly in Vulkan on Windows until this is enabled.")
8518         Иначе
8518           Если (bProjectMissingLinuxVulkanSM6)
8520             Записывает в Info.SubText значение LOCTEXT("NaniteNeedsSM6VulkanSM6LinuxSetting", "Shader Model 6 (SM6) is required to use Nanite assets. Please enable this in:\n  Project Settings -> Platforms -> Linux -> Targeted RHIs\nNanite assets will not display properly in Vulkan on Linux until this is enabled.")
8523       Записывает в ShaderModelNotificationPtr значение FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1354075"></a>

## UStaticMesh::CheckForMissingShaderModels::__anon2175820d1c02

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8422 · function

```
UStaticMesh::CheckForMissingShaderModels::__anon2175820d1c02(const TCHAR* ShaderFormatName, const TArray<FString>& SrcArray, TArray<FString>& DstArray)
```

Лямбда AST · строки 8422–8427

```
8421 Захват лямбды — []
8423 Если (SrcArray.Contains(ShaderFormatName))
8425   Вызывает DstArray.AddUnique(ShaderFormatName)
```

<a id="sym-1354076"></a>

## UStaticMesh::CheckForMissingShaderModels::__anon2175820d1d02

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8477 · function

```
UStaticMesh::CheckForMissingShaderModels::__anon2175820d1d02
```

Лямбда AST · строки 8477–8487

```
8476 Захват лямбды — [This = TStrongObjectPtr(this)]
8478 Если (UStaticMesh* Mesh = This.Get())
8480   Если (TSharedPtr<SNotificationItem> NotificationPin = Mesh->ShaderModelNotificationPtr.Pin())
8482     Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_None)
8483     Вызывает NotificationPin->ExpireAndFadeout()
8484     Вызывает Mesh->ShaderModelNotificationPtr.Reset()
```

<a id="sym-1354077"></a>

## UStaticMesh::CheckForMissingShaderModels::__anon2175820d1e02

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8490 · function

```
UStaticMesh::CheckForMissingShaderModels::__anon2175820d1e02()
```

Лямбда AST · строки 8490–8492

```
8489 Захват лямбды — []
8491 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("ProjectSettings"))
```

<a id="sym-1354078"></a>

## UStaticMesh::FinishPostLoadInternal

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8530 · function

```
void UStaticMesh::FinishPostLoadInternal(FStaticMeshPostLoadContext & Context)
```

AST · строки 8530–8556

```
8532 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::FinishPostLoad)
8534 Если ( FApp::CanEverRender() && !HasAnyFlags(RF_ClassDefaultObject) )
8539   Вызывает ReleaseAsyncProperty(EStaticMeshAsyncProperties::RenderData)
8540   Вызывает InitResources()
8542 Иначе
8545   Вызывает UpdateUVChannelData(false)
8546   Ветка препроцессора — #if WITH_EDITOR
8547     Если (GetRenderData())
8549       Вызывает GetRenderData()->ResolveSectionInfo(this)
8552   Вызывает ReleaseAsyncProperty(EStaticMeshAsyncProperties::RenderData)
8555 Вызывает ReleaseAsyncProperty()
```

<a id="sym-1354079"></a>

## UStaticMesh::BuildFromMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8558 · function

```
void UStaticMesh::BuildFromMeshDescription(const FMeshDescription & MeshDescription,FStaticMeshLODResources & LODResources)
```

AST · строки 8558–8748

```
8560 Объявляет — FStaticMeshConstAttributes MeshDescriptionAttributes(MeshDescription);
8564 Объявляет — int32 NumVertexInstances = MeshDescription.VertexInstances().GetArraySize();
8565 Объявляет — int32 NumTriangles = MeshDescription.Triangles().Num();
8567 Если (NumVertexInstances == 0 || NumTriangles == 0)
8569   Завершает вызов без значения
8572 Объявляет — TArray<FStaticMeshBuildVertex> StaticMeshBuildVertices;
8573 Вызывает StaticMeshBuildVertices.SetNum(NumVertexInstances)
8575 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshDescriptionAttributes.GetVertexPositions();
8576 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceNormals = MeshDescriptionAttributes.GetVertexInstanceNormals();
8577 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceTangents = MeshDescriptionAttributes.GetVertexInstanceTangents();
8578 Объявляет — TVertexInstanceAttributesConstRef<float> VertexInstanceBinormalSigns = MeshDescriptionAttributes.GetVertexInstanceBinormalSigns();
8579 Объявляет — TVertexInstanceAttributesConstRef<FVector4f> VertexInstanceColors = MeshDescriptionAttributes.GetVertexInstanceColors();
8580 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = MeshDescriptionAttributes.GetVertexInstanceUVs();
8582 Перебор — for (FVertexInstanceID VertexInstanceID : MeshDescription.VertexInstances().GetElementIDs())
8584   Объявляет — FStaticMeshBuildVertex& StaticMeshVertex = StaticMeshBuildVertices[VertexInstanceID.GetValue()];
8586   Записывает в StaticMeshVertex.Position значение VertexPositions[MeshDescription.GetVertexInstanceVertex(VertexInstanceID)]
8587   Записывает в StaticMeshVertex.TangentX значение VertexInstanceTangents[VertexInstanceID]
8588   Записывает в StaticMeshVertex.TangentY значение FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceID], VertexInstanceTangents[VertexInstanceID]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceID]
8589   Записывает в StaticMeshVertex.TangentZ значение VertexInstanceNormals[VertexInstanceID]
8591   Цикл — for (int32 UVIndex = 0; UVIndex < VertexInstanceUVs.GetNumChannels(); ++UVIndex)
8593     Записывает в StaticMeshVertex.UVs[UVIndex] значение VertexInstanceUVs.Get(VertexInstanceID, UVIndex)
8597 Объявляет — bool bHasVertexColors = false;
8598 Если (VertexInstanceColors.IsValid())
8600   Перебор — for (FVertexInstanceID VertexInstanceID : MeshDescription.VertexInstances().GetElementIDs())
8602     Объявляет — FStaticMeshBuildVertex& StaticMeshVertex = StaticMeshBuildVertices[VertexInstanceID.GetValue()];
8604     Объявляет — FLinearColor Color(VertexInstanceColors[VertexInstanceID]);
8605     Если (Color != FLinearColor::White)
8607       Записывает в bHasVertexColors значение true
8608       Записывает в StaticMeshVertex.Color значение Color.ToFColor(true)
8610     Иначе
8612       Записывает в StaticMeshVertex.Color значение FColor::White
8617 Вызывает LODResources.VertexBuffers.PositionVertexBuffer.Init(StaticMeshBuildVertices)
8619 Объявляет — FStaticMeshVertexBufferFlags StaticMeshVertexBufferFlags;
8620 Записывает в StaticMeshVertexBufferFlags.bNeedsCPUAccess значение true
8621 Записывает в StaticMeshVertexBufferFlags.bUseBackwardsCompatibleF16TruncUVs значение false
8622 Вызывает LODResources.VertexBuffers.StaticMeshVertexBuffer.Init(StaticMeshBuildVertices, VertexInstanceUVs.GetNumChannels(), StaticMeshVertexBufferFlags)
8624 Записывает в LODResources.bHasColorVertexData значение bHasVertexColors
8625 Объявляет — FColorVertexBuffer& ColorVertexBuffer = LODResources.VertexBuffers.ColorVertexBuffer;
8626 Если (bHasVertexColors)
8628   Вызывает ColorVertexBuffer.Init(StaticMeshBuildVertices)
8630 Иначе
8632   Вызывает ColorVertexBuffer.InitFromSingleColor(FColor::White, NumVertexInstances)
8637 Объявляет — int32 NumPolygonGroups = MeshDescription.PolygonGroups().Num();
8639 Объявляет — TPolygonGroupAttributesConstRef<FName> MaterialSlotNames = MeshDescriptionAttributes.GetPolygonGroupMaterialSlotNames();
8641 Объявляет — TArray<uint32> IndexBuffer;
8642 Вызывает IndexBuffer.SetNumZeroed(NumTriangles * 3)
8644 Объявляет — FStaticMeshSectionArray& Sections = LODResources.Sections;
8646 Объявляет — int32 SectionIndex = 0;
8647 Объявляет — int32 IndexBufferIndex = 0;
8648 Объявляет — EIndexBufferStride::Type IndexBufferStride = EIndexBufferStride::Force16Bit;
8650 Перебор — for (FPolygonGroupID PolygonGroupID : MeshDescription.PolygonGroups().GetElementIDs())
8653   Если (MeshDescription.GetNumPolygonGroupPolygons(PolygonGroupID) == 0)
8655     Переходит к следующей итерации — continue;
8658   Объявляет — FStaticMeshSection& Section = Sections.AddDefaulted_GetRef();
8659   Записывает в Section.FirstIndex значение IndexBufferIndex
8661   Объявляет — int32 TriangleCount = 0;
8662   Объявляет — uint32 MinVertexIndex = TNumericLimits<uint32>::Max();
8663   Объявляет — uint32 MaxVertexIndex = TNumericLimits<uint32>::Min();
8665   Перебор — for (FTriangleID TriangleID : MeshDescription.GetPolygonGroupTriangles(PolygonGroupID))
8667     Перебор — for (FVertexInstanceID TriangleVertexInstanceIDs : MeshDescription.GetTriangleVertexInstances(TriangleID))
8669       Объявляет — uint32 VertexIndex = static_cast<uint32>(TriangleVertexInstanceIDs.GetValue());
8670       Записывает в MinVertexIndex значение FMath::Min(MinVertexIndex, VertexIndex)
8671       Записывает в MaxVertexIndex значение FMath::Max(MaxVertexIndex, VertexIndex)
8672       Записывает в IndexBuffer[IndexBufferIndex] значение VertexIndex
8673       Операция — IndexBufferIndex++
8676     Операция — TriangleCount++
8679   Записывает в Section.NumTriangles значение TriangleCount
8680   Записывает в Section.MinVertexIndex значение MinVertexIndex
8681   Записывает в Section.MaxVertexIndex значение MaxVertexIndex
8683   Объявляет — const int32 MaterialIndex = GetStaticMaterials().IndexOfByPredicate( [&MaterialSlotName = MaterialSlotNames[PolygonGroupID]](const FStaticMaterial& StaticMaterial) { return StaticMaterial.MaterialSlotName == MaterialSlotName; } );
8687   Записывает в Section.MaterialIndex значение MaterialIndex
8688   Записывает в Section.bEnableCollision значение true
8689   Записывает в Section.bCastShadow значение true
8691   Если (MaxVertexIndex > TNumericLimits<uint16>::Max())
8693     Записывает в IndexBufferStride значение EIndexBufferStride::Force32Bit
8696   Операция — SectionIndex++
8698 Вызывает check(IndexBufferIndex == NumTriangles * 3)
8700 Вызывает LODResources.IndexBuffer.SetIndices(IndexBuffer, IndexBufferStride)
8701 Записывает в LODResources.bHasColorVertexData значение true
8703 Объявляет — const bool bDepthOnlyIndexBuffers = !!CVarSupportDepthOnlyIndexBuffers.GetValueOnAnyThread();
8704 Объявляет — const bool bReversedIndexBuffers = !!CVarSupportReversedIndexBuffers.GetValueOnAnyThread();
8708 Объявляет — TArray<uint32> DepthOnlyIndexBuffer(IndexBuffer);
8709 Если (bDepthOnlyIndexBuffers)
8711   Перебор — for (uint32& Index : DepthOnlyIndexBuffer)
8714     Записывает в Index значение MeshDescription.GetVertexVertexInstanceIDs(MeshDescription.GetVertexInstanceVertex(FVertexInstanceID(Index)))[0].GetValue()
8717   Записывает в LODResources.bHasDepthOnlyIndices значение true
8718   Вызывает LODResources.DepthOnlyIndexBuffer.SetIndices(DepthOnlyIndexBuffer, IndexBufferStride)
8719   Записывает в LODResources.DepthOnlyNumTriangles значение DepthOnlyIndexBuffer.Num() / 3
8723 Если (bReversedIndexBuffers)
8725   Объявляет — TArray<uint32> ReversedIndexBuffer(IndexBuffer);
8726   Цикл — for (int32 ReversedIndexBufferIndex = 0; ReversedIndexBufferIndex < IndexBuffer.Num(); ReversedIndexBufferIndex += 3)
8728     Вызывает Swap(ReversedIndexBuffer[ReversedIndexBufferIndex + 0], ReversedIndexBuffer[ReversedIndexBufferIndex + 2])
8731   Записывает в LODResources.AdditionalIndexBuffers значение new FAdditionalStaticMeshIndexBuffers()
8732   Записывает в LODResources.bHasReversedIndices значение true
8733   Вызывает LODResources.AdditionalIndexBuffers->ReversedIndexBuffer.SetIndices(ReversedIndexBuffer, IndexBufferStride)
8735   Если (bDepthOnlyIndexBuffers)
8738     Объявляет — TArray<uint32> ReversedDepthOnlyIndexBuffer(DepthOnlyIndexBuffer);
8739     Цикл — for (int32 ReversedIndexBufferIndex = 0; ReversedIndexBufferIndex < IndexBuffer.Num(); ReversedIndexBufferIndex += 3)
8741       Вызывает Swap(ReversedDepthOnlyIndexBuffer[ReversedIndexBufferIndex + 0], ReversedDepthOnlyIndexBuffer[ReversedIndexBufferIndex + 2])
8744     Записывает в LODResources.bHasReversedDepthOnlyIndices значение true
8745     Вызывает LODResources.AdditionalIndexBuffers->ReversedDepthOnlyIndexBuffer.SetIndices(ReversedDepthOnlyIndexBuffer, IndexBufferStride)
```

<a id="sym-1354080"></a>

## UStaticMesh::BuildFromMeshDescription::__anon2175820d1f02

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8684 · function

```
UStaticMesh::BuildFromMeshDescription::__anon2175820d1f02(const FStaticMaterial& StaticMaterial)
```

Лямбда AST · строки 8684–8684

```
8684 Захват лямбды — [&MaterialSlotName = MaterialSlotNames[PolygonGroupID]]
8684 Возвращает StaticMaterial.MaterialSlotName == MaterialSlotName
```

<a id="sym-1354081"></a>

## UStaticMesh::ExportStaticMeshLOD

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8750 · function

```
void UStaticMesh::ExportStaticMeshLOD(const FStaticMeshLODResources & InLODResources,FMeshDescription & OutMeshDescription) const
```

AST · строки 8750–8871

```
8752 Объявляет — const int32 NumWedges = InLODResources.IndexBuffer.GetNumIndices();
8753 Объявляет — const int32 NumVertexPositions = InLODResources.VertexBuffers.PositionVertexBuffer.GetNumVertices();
8754 Объявляет — const int32 NumFaces = NumWedges / 3;
8756 Вызывает OutMeshDescription.Empty()
8758 Если (NumVertexPositions <= 0 || InLODResources.VertexBuffers.StaticMeshVertexBuffer.GetNumVertices() <= 0)
8760   Завершает вызов без значения
8763 Объявляет — FStaticMeshAttributes Attributes(OutMeshDescription);
8764 Вызывает Attributes.Register()
8766 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
8767 Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
8768 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
8769 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
8770 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
8771 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
8772 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
8773 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
8775 Вызывает OutMeshDescription.ReserveNewVertices(NumVertexPositions)
8776 Вызывает OutMeshDescription.ReserveNewVertexInstances(NumWedges)
8777 Вызывает OutMeshDescription.ReserveNewPolygons(NumFaces)
8778 Вызывает OutMeshDescription.ReserveNewEdges(NumWedges)
8780 Объявляет — const int32 NumTexCoords = InLODResources.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords();
8781 Вызывает VertexInstanceUVs.SetNumChannels(NumTexCoords)
8783 Объявляет — TMap<int32, FPolygonGroupID> SectionToPolygonGroupMap;
8785 Цикл — for (int32 SectionIndex = 0; SectionIndex < InLODResources.Sections.Num(); ++SectionIndex)
8787   Объявляет — const FStaticMeshSection& Section = InLODResources.Sections[SectionIndex];
8790   Если (Section.NumTriangles == 0)
8792     Переходит к следующей итерации — continue;
8795   Объявляет — FPolygonGroupID CurrentPolygonGroupID = OutMeshDescription.CreatePolygonGroup();
8796   Вызывает SectionToPolygonGroupMap.Emplace(SectionIndex, CurrentPolygonGroupID)
8798   Если (GetStaticMaterials().IsValidIndex(Section.MaterialIndex))
8800     Записывает в PolygonGroupImportedMaterialSlotNames[CurrentPolygonGroupID] значение GetStaticMaterials()[Section.MaterialIndex].ImportedMaterialSlotName
8802   Иначе
8804     Записывает в PolygonGroupImportedMaterialSlotNames[CurrentPolygonGroupID] значение FName(*(TEXT("MeshMergeMaterial_") + FString::FromInt(SectionIndex)))
8809 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertexPositions; ++VertexIndex)
8811   Объявляет — FVertexID VertexID = OutMeshDescription.CreateVertex();
8812   Записывает в VertexPositions[VertexID] значение InLODResources.VertexBuffers.PositionVertexBuffer.VertexPosition(VertexIndex)
8816 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumFaces; ++TriangleIndex)
8818   Объявляет — FPolygonGroupID CurrentPolygonGroupID = INDEX_NONE;
8819   Цикл — for (int32 SectionIndex = 0; SectionIndex < InLODResources.Sections.Num(); ++SectionIndex)
8821     Объявляет — const FStaticMeshSection& Section = InLODResources.Sections[SectionIndex];
8822     Объявляет — uint32 BeginTriangle = Section.FirstIndex / 3;
8823     Объявляет — uint32 EndTriangle = BeginTriangle + Section.NumTriangles;
8824     Если ((uint32)TriangleIndex >= BeginTriangle && (uint32)TriangleIndex < EndTriangle)
8826       Записывает в CurrentPolygonGroupID значение SectionToPolygonGroupMap[SectionIndex]
8827       Выходит из ближайшего цикла или switch — break;
8830   Вызывает check(CurrentPolygonGroupID != INDEX_NONE)
8832   Объявляет — FVertexID VertexIDs[3];
8833   Объявляет — TArray<FVertexInstanceID> VertexInstanceIDs;
8834   Вызывает VertexInstanceIDs.SetNum(3)
8836   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
8838     Объявляет — int32 WedgeIndex = InLODResources.IndexBuffer.GetIndex(TriangleIndex * 3 + Corner);
8839     Объявляет — FVertexID VertexID(WedgeIndex);
8840     Объявляет — FVertexInstanceID VertexInstanceID = OutMeshDescription.CreateVertexInstance(VertexID);
8841     Записывает в VertexIDs[Corner] значение VertexID
8842     Записывает в VertexInstanceIDs[Corner] значение VertexInstanceID
8845     Объявляет — FVector TangentX = FVector4(InLODResources.VertexBuffers.StaticMeshVertexBuffer.VertexTangentX(WedgeIndex));
8846     Объявляет — FVector TangentY = FVector(InLODResources.VertexBuffers.StaticMeshVertexBuffer.VertexTangentY(WedgeIndex));
8847     Объявляет — FVector TangentZ = FVector4(InLODResources.VertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(WedgeIndex));
8848     Записывает в VertexInstanceTangents[VertexInstanceID] значение (FVector3f)TangentX
8849     Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение GetBasisDeterminantSign(TangentX, TangentY, TangentZ)
8850     Записывает в VertexInstanceNormals[VertexInstanceID] значение (FVector3f)TangentZ
8853     Если (InLODResources.VertexBuffers.ColorVertexBuffer.GetNumVertices() > 0)
8855       Записывает в VertexInstanceColors[VertexInstanceID] значение FLinearColor(InLODResources.VertexBuffers.ColorVertexBuffer.VertexColor(WedgeIndex))
8857     Иначе
8859       Записывает в VertexInstanceColors[VertexInstanceID] значение FLinearColor::White
8863     Цикл — for (int32 TexCoodIdx = 0; TexCoodIdx < NumTexCoords; ++TexCoodIdx)
8865       Вызывает VertexInstanceUVs.Set(VertexInstanceID, TexCoodIdx, InLODResources.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(WedgeIndex, TexCoodIdx))
8869   Объявляет — const FPolygonID NewPolygonID = OutMeshDescription.CreatePolygon(CurrentPolygonGroupID, VertexInstanceIDs);
```

<a id="sym-1354082"></a>

## UStaticMesh::CreateStaticMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8874 · function

```
UStaticMeshDescription * UStaticMesh::CreateStaticMeshDescription(UObject * Outer)
```

AST · строки 8874–8884

```
8876 Если (Outer == nullptr)
8878   Записывает в Outer значение GetTransientPackage()
8881 Объявляет — UStaticMeshDescription* StaticMeshDescription = NewObject<UStaticMeshDescription>(Outer, NAME_None, RF_Transient);
8882 Вызывает StaticMeshDescription->RegisterAttributes()
8883 Возвращает StaticMeshDescription
```

<a id="sym-1354083"></a>

## UStaticMesh::GetStaticMeshDescription

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8887 · function

```
UStaticMeshDescription * UStaticMesh::GetStaticMeshDescription(int32 LODIndex)
```

AST · строки 8887–8897

```
8889 Ветка препроцессора — #if WITH_EDITOR
8890   Если (LODIndex < GetNumSourceModels())
8892     Вызывает GetSourceModel(LODIndex).GetOrCacheMeshDescription()
8893     Возвращает GetSourceModel(LODIndex).GetCachedStaticMeshDescription()
8896 Возвращает nullptr
```

<a id="sym-1354084"></a>

## UStaticMesh::BuildFromStaticMeshDescriptions

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8900 · function

```
void UStaticMesh::BuildFromStaticMeshDescriptions(const TArray<UStaticMeshDescription * > & StaticMeshDescriptions,bool bBuildSimpleCollision,bool bFastBuild)
```

AST · строки 8900–8914

```
8902 Объявляет — TArray<const FMeshDescription*> MeshDescriptions;
8903 Вызывает MeshDescriptions.Reserve(StaticMeshDescriptions.Num())
8905 Перебор — for (UStaticMeshDescription* StaticMeshDescription : StaticMeshDescriptions)
8907   Вызывает MeshDescriptions.Emplace(&StaticMeshDescription->GetMeshDescription())
8910 Объявляет — FBuildMeshDescriptionsParams Params;
8911 Записывает в Params.bBuildSimpleCollision значение bBuildSimpleCollision
8912 Записывает в Params.bFastBuild значение bFastBuild
8913 Вызывает BuildFromMeshDescriptions(MeshDescriptions, Params)
```

<a id="sym-1354085"></a>

## UStaticMesh::BuildFromMeshDescriptions

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 8917 · function

```
bool UStaticMesh::BuildFromMeshDescriptions(const TArray<const FMeshDescription * > & MeshDescriptions,const FBuildMeshDescriptionsParams & Params)
```

AST с фрагментами · строки 8917–9104

```
8919 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::BuildFromMeshDescriptions)
8921 Объявляет — const int32 NewNumLODs = FMath::Min(MeshDescriptions.Num(), MAX_STATIC_MESH_LODS);
8924 Записывает в NeverStream значение true
8926 Ветка препроцессора — #if !WITH_EDITOR
8928   Вызывает check(Params.bFastBuild)
8930 Если (Params.bFastBuild)
8932   Записывает в bDoFastBuild значение true
8935 Вызывает check(Params.bCommitMeshDescription || Params.bFastBuild)
8937 Объявляет — TOptional<FStaticMeshComponentRecreateRenderStateContext> RecreateRenderStateContext;
8939 Объявляет — bool bNewMesh = true;
8940 Если (AreRenderingResourcesInitialized())
8942   Записывает в bNewMesh значение false
8943   Объявляет — const bool bInvalidateLighting = true;
8944   Объявляет — const bool bRefreshBounds = true;
8945   Записывает в RecreateRenderStateContext значение FStaticMeshComponentRecreateRenderStateContext(this, bInvalidateLighting, bRefreshBounds)
8946   Вызывает ReleaseResources()
8947   Вызывает ReleaseResourcesFence.Wait()
8950 Ветка препроцессора — #if WITH_EDITOR
8951   Если (Params.bCommitMeshDescription)
8953     Объявляет — FCommitMeshDescriptionParams CommitParams;
8954     Записывает в CommitParams.bMarkPackageDirty значение Params.bMarkPackageDirty
8955     Записывает в CommitParams.bUseHashAsGuid значение Params.bUseHashAsGuid
8957     Вызывает SetNumSourceModels(NewNumLODs)
8958     Цикл — for (int32 LODIndex = 0; LODIndex < NewNumLODs; LODIndex++)
8960       Объявляет — FMeshBuildSettings& LODBuildSettings = GetSourceModel(LODIndex).BuildSettings;
8961       Если (Params.PerLODOverrides.IsValidIndex(LODIndex))
8963         Объявляет — const FBuildMeshDescriptionsLODParams& LODParams = Params.PerLODOverrides[LODIndex];
8964         Записывает в LODBuildSettings.bUseHighPrecisionTangentBasis значение LODParams.bUseHighPrecisionTangentBasis
8965         Записывает в LODBuildSettings.bUseFullPrecisionUVs значение LODParams.bUseFullPrecisionUVs
8967       Вызывает CreateMeshDescription(LODIndex, *MeshDescriptions[LODIndex])
8968       Вызывает CommitMeshDescription(LODIndex, CommitParams)
8973 Вызывает SetRenderData(MakeUnique<FStaticMeshRenderData>())
8974 Вызывает GetRenderData()->AllocateLODResources(NewNumLODs)
8976 Объявляет — FStaticMeshLODResourcesArray& LODResourcesArray = GetRenderData()->LODResources;
8977 Цикл — for (int32 LODIndex = 0; LODIndex < LODResourcesArray.Num(); ++LODIndex)
8979   Вызывает LODResourcesArray[LODIndex].IndexBuffer.TrySetAllowCPUAccess(bAllowCPUAccess || Params.bAllowCpuAccess)
8980   Если (Params.PerLODOverrides.IsValidIndex(LODIndex))
8982     Объявляет — const FBuildMeshDescriptionsLODParams& LODParams = Params.PerLODOverrides[LODIndex];
8983     Вызывает LODResourcesArray[LODIndex].VertexBuffers.StaticMeshVertexBuffer.SetUseHighPrecisionTangentBasis(LODParams.bUseHighPrecisionTangentBasis)
8984     Вызывает LODResourcesArray[LODIndex].VertexBuffers.StaticMeshVertexBuffer.SetUseFullPrecisionUVs(LODParams.bUseFullPrecisionUVs)
8990 Ветка препроцессора — #if WITH_EDITOR
8991   Если (Params.bFastBuild)
8994     Цикл — for (int32 LODIndex = 0; LODIndex < NewNumLODs; LODIndex++)
8996       Вызывает check(MeshDescriptions[LODIndex] != nullptr)
8997       Объявляет — FStaticMeshLODResources& LODResources = GetRenderData()->LODResources[LODIndex];
8999       Вызывает BuildFromMeshDescription(*MeshDescriptions[LODIndex], LODResources)
9002     Объявляет — bool bInitializeRayTracingRepresentation = bSupportRayTracing;
9004     Ветка препроцессора — #if !WITH_EDITOR
9007       Если (!IsRayTracingAllowed())
9009         Записывает в bInitializeRayTracingRepresentation значение false
9013     Если (bInitializeRayTracingRepresentation)
9015       Вызывает GetRenderData()->InitializeRayTracingRepresentationFromRenderingLODs()
9018     Вызывает InitResources()
9021     Записывает в GetRenderData()->Bounds значение MeshDescriptions[0]->GetBounds()
9022     Вызывает CalculateExtendedBounds()
9024     Цикл — for (int32 LOD = 0; LOD < NewNumLODs; ++LOD)
9027       Ветка препроцессора — #if 1
9029         Объявляет — const float LODPowerBase = 0.75f;
9030         Записывает в GetRenderData()->ScreenSize[LOD].Default значение FMath::Pow(LODPowerBase, LOD)
9032         Ветка препроцессора — #else
9035           Объявляет — const float MaxDeviation = 100.0f;
9036           Объявляет — const float PixelError = UE_SMALL_NUMBER;
9037           Объявляет — const float ViewDistance = (MaxDeviation * 960.0f) / PixelError;
9040           Объявляет — const float HalfFOV = UE_PI * 0.25f;
9041           Объявляет — const float ScreenWidth = 1920.0f;
9042           Объявляет — const float ScreenHeight = 1080.0f;
9043           Объявляет — const FPerspectiveMatrix ProjMatrix(HalfFOV, ScreenWidth, ScreenHeight, 1.0f);
9045           Записывает в GetRenderData()->ScreenSize[LOD].Default значение ComputeBoundsScreenSize(FVector::ZeroVector, GetRenderData()->Bounds.SphereRadius, FVector(0.0f, 0.0f, ViewDistance + GetRenderData()->Bounds.SphereRadius), ProjMatrix)
9051     Вызывает CreateBodySetup()
9052     Вызывает check(GetBodySetup())
9053     Вызывает GetBodySetup()->InvalidatePhysicsData()
9055     Если (Params.bBuildSimpleCollision)
9057       Объявляет — FKBoxElem BoxElem;
9058       Записывает в BoxElem.Center значение GetRenderData()->Bounds.Origin
9059       Записывает в BoxElem.X значение GetRenderData()->Bounds.BoxExtent.X * 2.0f
9060       Записывает в BoxElem.Y значение GetRenderData()->Bounds.BoxExtent.Y * 2.0f
9061       Записывает в BoxElem.Z значение GetRenderData()->Bounds.BoxExtent.Z * 2.0f
9062       Вызывает GetBodySetup()->AggGeom.BoxElems.Add(BoxElem)
9063       Вызывает GetBodySetup()->CreatePhysicsMeshes()
9066   Ветка препроцессора — #if WITH_EDITOR
9067     Операция — else { Build(true); }
9072     Цикл — for (int32 LODIndex = 0; LODIndex < NewNumLODs; LODIndex++)
9074       Объявляет — FStaticMeshLODResources& LODResources = GetRenderData()->LODResources[LODIndex];
9075       Цикл — for (int32 SectionIndex = 0; SectionIndex < LODResources.Sections.Num(); SectionIndex++)
9077         Объявляет — const FStaticMeshSection& StaticMeshSection = LODResources.Sections[SectionIndex];
9078         Объявляет — FMeshSectionInfo SectionInfo;
9079         Записывает в SectionInfo.MaterialIndex значение StaticMeshSection.MaterialIndex
9080         Записывает в SectionInfo.bEnableCollision значение StaticMeshSection.bEnableCollision
9081         Записывает в SectionInfo.bCastShadow значение StaticMeshSection.bCastShadow
9082         Вызывает GetSectionInfoMap().Set(LODIndex, SectionIndex, SectionInfo)
9087   Если (!bNewMesh)
9089     Цикл — for (FThreadSafeObjectIterator Iter(UStaticMeshComponent::StaticClass()); Iter; ++Iter)
9091       Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(*Iter);
9092       Если (StaticMeshComponent->GetStaticMesh() == this)
9095         Если (StaticMeshComponent->IsPhysicsStateCreated())
9097           Вызывает StaticMeshComponent->RecreatePhysicsState()
9103   Возвращает true
```

<a id="sym-1354086"></a>

## UStaticMesh::CanBeClusterRoot

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9106 · function

```
bool UStaticMesh::CanBeClusterRoot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9106–9109

```
9108 Возвращает false
```

<a id="sym-1354087"></a>

## UStaticMesh::CalcCumulativeLODSize

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9111 · function

```
int32 UStaticMesh::CalcCumulativeLODSize(int32 NumLODs) const
```

AST · строки 9111–9121

```
9113 Объявляет — uint32 Accum = 0;
9114 Объявляет — const int32 LODCount = GetNumLODs();
9115 Объявляет — const int32 LastLODIdx = LODCount - NumLODs;
9116 Цикл — for (int32 Idx = LODCount - 1; Idx >= LastLODIdx; --Idx)
9118   Обновляет Accum операцией += с GetRenderData()->LODResources[Idx].BuffersSize
9120 Возвращает Accum
```

<a id="sym-1354088"></a>

## UStaticMesh::GetMipIoFilenameHash

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9123 · function

```
FIoFilenameHash UStaticMesh::GetMipIoFilenameHash(const int32 MipIndex) const
```

AST · строки 9123–9133

```
9125 Если (GetRenderData() && GetRenderData()->LODResources.IsValidIndex(MipIndex))
9127   Возвращает GetRenderData()->LODResources[MipIndex].StreamingBulkData.GetIoFilenameHash()
9129 Иначе
9131   Возвращает INVALID_IO_FILENAME_HASH
```

<a id="sym-1354089"></a>

## UStaticMesh::DoesMipDataExist

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9135 · function

```
bool UStaticMesh::DoesMipDataExist(const int32 MipIndex) const
```

AST · строки 9135–9138

```
9137 Возвращает GetRenderData() && GetRenderData()->LODResources.IsValidIndex(MipIndex) && GetRenderData()->LODResources[MipIndex].StreamingBulkData.DoesExist()
```

<a id="sym-1354090"></a>

## UStaticMesh::HasPendingRenderResourceInitialization

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9140 · function

```
bool UStaticMesh::HasPendingRenderResourceInitialization() const
```

AST · строки 9140–9150

```
9149 Возвращает !IsCompiling() && GetRenderData() && GetRenderData()->IsInitialized() && !GetRenderData()->bReadyForStreaming
```

<a id="sym-1354091"></a>

## UStaticMesh::StreamOut

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9152 · function

```
bool UStaticMesh::StreamOut(int32 NewMipCount)
```

AST · строки 9152–9162

```
9154 Вызывает check(IsInGameThread())
9155 Если (!HasPendingInitOrStreaming() && CachedSRRState.StreamOut(NewMipCount))
9158   Записывает в PendingUpdate значение new FStaticMeshStreamOut(this, bAllowCPUAccess && !FPlatformProperties::HasEditorOnlyData())
9159   Возвращает !PendingUpdate->IsCancelled()
9161 Возвращает false
```

<a id="sym-1354092"></a>

## UStaticMesh::StreamIn

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9164 · function

```
bool UStaticMesh::StreamIn(int32 NewMipCount,bool bHighPrio)
```

AST с фрагментами · строки 9164–9186

```
9166 Вызывает check(IsInGameThread())
9167 Если (!HasPendingInitOrStreaming() && CachedSRRState.StreamIn(NewMipCount))
9169   Объявляет — FRenderAssetUpdate::EThreadType CreateResourcesThread = GRHISupportsAsyncTextureCreation ? FRenderAssetUpdate::TT_Async : FRenderAssetUpdate::TT_Render;
9173   Ветка препроцессора — #if WITH_EDITOR
9174     Если (FPlatformProperties::HasEditorOnlyData())
9176       Записывает в PendingUpdate значение new FStaticMeshStreamIn_DDC(this, CreateResourcesThread)
9178     Фрагмент с неоднозначным синтаксисом — else
9181   Записывает в PendingUpdate значение new FStaticMeshStreamIn_IO(this, bHighPrio, CreateResourcesThread)
9183   Возвращает !PendingUpdate->IsCancelled()
9185 Возвращает false
```

<a id="sym-1354093"></a>

## UStaticMesh::GetRenderAssetType

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9188 · function

```
EStreamableRenderAssetType UStaticMesh::GetRenderAssetType() const
```

AST · строки 9188–9191

```
9190 Возвращает EStreamableRenderAssetType::StaticMesh
```

<a id="sym-1354094"></a>

## UStaticMesh::CancelAllPendingStreamingActions

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9193 · function

```
void UStaticMesh::CancelAllPendingStreamingActions()
```

AST · строки 9193–9204

```
9195 Вызывает FlushRenderingCommands()
9197 Цикл — for (TObjectIterator<UStaticMesh> It; It; ++It)
9199   Объявляет — UStaticMesh* StaticMesh = *It;
9200   Вызывает StaticMesh->CancelPendingStreamingRequest()
9203 Вызывает FlushRenderingCommands()
```

<a id="sym-1354095"></a>

## UStaticMesh::GetDesc

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9213 · function

```
FString UStaticMesh::GetDesc()
```

AST · строки 9213–9229

```
9215 Объявляет — int32 NumTris = 0;
9216 Объявляет — int32 NumVerts = 0;
9217 Объявляет — int32 NumLODs = GetRenderData() ? GetRenderData()->LODResources.Num() : 0;
9218 Если (NumLODs > 0)
9220   Записывает в NumTris значение GetRenderData()->LODResources[0].GetNumTriangles()
9221   Записывает в NumVerts значение GetRenderData()->LODResources[0].GetNumVertices()
9223 Возвращает FString::Printf( TEXT("%d LODs, %d Tris, %d Verts"), NumLODs, NumTris, NumVerts )
```

<a id="sym-1354096"></a>

## GetCollisionVertIndexForMeshVertIndex

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9232 · function

```
int32 GetCollisionVertIndexForMeshVertIndex(int32 MeshVertIndex,TMap<int32,int32> & MeshToCollisionVertMap,TArray<FVector3f> & OutPositions,TArray<TArray<FVector2D>> & OutUVs,FPositionVertexBuffer & InPosVertBuffer,FStaticMeshVertexBuffer & InVertBuffer)
```

AST · строки 9232–9256

```
9234 Объявляет — int32* CollisionIndexPtr = MeshToCollisionVertMap.Find(MeshVertIndex);
9235 Если (CollisionIndexPtr != nullptr)
9237   Возвращает *CollisionIndexPtr
9239 Иначе
9242   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < OutUVs.Num(); ChannelIdx++)
9244     Вызывает check(OutPositions.Num() == OutUVs[ChannelIdx].Num())
9245     Вызывает OutUVs[ChannelIdx].Add(FVector2D(InVertBuffer.GetVertexUV(MeshVertIndex, ChannelIdx)))
9249   Объявляет — int32 CollisionVertIndex = OutPositions.Add(InPosVertBuffer.VertexPosition(MeshVertIndex));
9252   Вызывает MeshToCollisionVertMap.Add(MeshVertIndex, CollisionVertIndex)
9254   Возвращает CollisionVertIndex
```

<a id="sym-1354097"></a>

## UStaticMesh::GetPhysicsTriMeshData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9258 · function

```
bool UStaticMesh::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool bInUseAllTriData)
```

AST · строки 9258–9262

```
9260 Объявляет — bool bInCheckComplexCollisionMesh = true;
9261 Возвращает GetPhysicsTriMeshDataCheckComplex(CollisionData, bInUseAllTriData, bInCheckComplexCollisionMesh)
```

<a id="sym-1354098"></a>

## UStaticMesh::GetPhysicsTriMeshDataCheckComplex

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9264 · function

```
bool UStaticMesh::GetPhysicsTriMeshDataCheckComplex(struct FTriMeshCollisionData * CollisionData,bool bInUseAllTriData,bool bInCheckComplexCollisionMesh)
```

AST с фрагментами · строки 9264–9351

```
9266 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9267   Если (ComplexCollisionMesh && ComplexCollisionMesh != this && bInCheckComplexCollisionMesh)
9269     Возвращает ComplexCollisionMesh->GetPhysicsTriMeshDataCheckComplex(CollisionData, bInUseAllTriData, false)
9271   Ветка препроцессора — #else // #if WITH_EDITORONLY_DATA
9274     Если (!bAllowCPUAccess)
9276       Вызывает UE_LOGF(LogStaticMesh, Warning, "UStaticMesh::GetPhysicsTriMeshData: Triangle data from '%ls' cannot be accessed at runtime on a mesh that isn't flagged as Allow CPU Access. This asset needs to be flagged as such (in the Advanced section).", *GetFullName())
9277       Возвращает false
9281 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9283   Если (UNLIKELY(GetRenderData() && GetRenderData()->CollisionDataForCookedCooker))
9285     Записывает в *CollisionData значение *GetRenderData()->CollisionDataForCookedCooker
9287   Иначе
9289     Операция — #endif // #if !WITH_EDITORONLY_DATA
9291     Вызывает check(HasValidRenderData())
9295     Объявляет — const int32 UseLODIndex = bInUseAllTriData ? 0 : FMath::Clamp(LODForCollision, 0, GetRenderData()->LODResources.Num()-1);
9297     Объявляет — FStaticMeshLODResources& LOD = GetRenderData()->LODResources[UseLODIndex];
9300     Если (!LOD.IndexBuffer.GetAllowCPUAccess())
9302       Вызывает UE_LOGF(LogStaticMesh, Warning, "UStaticMesh::GetPhysicsTriMeshData: CPU data not available on selected LOD (UseLODIndex=%d, LODForCollision=%d) on '%ls'.", UseLODIndex, LODForCollision, *GetFullName())
9303       Возвращает false
9306     Объявляет — FIndexArrayView Indices = LOD.IndexBuffer.GetArrayView();
9308     Объявляет — TMap<int32, int32> MeshToCollisionVertMap;
9310     Объявляет — bool bCopyUVs = bSupportPhysicalMaterialMasks || UPhysicsSettings::Get()->bSupportUVFromHitResults;
9313     Если (bCopyUVs)
9315       Вызывает CollisionData->UVs.AddZeroed(LOD.GetNumTexCoords())
9318     Цикл — for(int32 SectionIndex = 0; SectionIndex < LOD.Sections.Num(); ++SectionIndex)
9320       Объявляет — const FStaticMeshSection& Section = LOD.Sections[SectionIndex];
9322       Если (bInUseAllTriData || SectionHasCollisionEnabled(Section, UseLODIndex, SectionIndex))
9324         Объявляет — const uint32 OnePastLastIndex = Section.FirstIndex + Section.NumTriangles*3;
9326         Цикл — for (uint32 TriIdx = Section.FirstIndex; TriIdx < OnePastLastIndex; TriIdx += 3)
9328           Если ((TriIdx + 2) >= static_cast<uint32>(Indices.Num()))
9330             Вызывает UE_LOGF(LogStaticMesh, Error, "UStaticMesh::GetPhysicsTriMeshData: Triangle data from '%ls' is unexpectedly missing.", *GetFullName())
9331             Возвращает false
9333           Объявляет — FTriIndices TriIndex;
9334           Записывает в TriIndex.v0 значение GetCollisionVertIndexForMeshVertIndex(Indices[TriIdx +0], MeshToCollisionVertMap, CollisionData->Vertices, CollisionData->UVs, LOD.VertexBuffers.PositionVertexBuffer, LOD.VertexBuffers.StaticMeshVertexBuffer)
9335           Записывает в TriIndex.v1 значение GetCollisionVertIndexForMeshVertIndex(Indices[TriIdx +1], MeshToCollisionVertMap, CollisionData->Vertices, CollisionData->UVs, LOD.VertexBuffers.PositionVertexBuffer, LOD.VertexBuffers.StaticMeshVertexBuffer)
9336           Записывает в TriIndex.v2 значение GetCollisionVertIndexForMeshVertIndex(Indices[TriIdx +2], MeshToCollisionVertMap, CollisionData->Vertices, CollisionData->UVs, LOD.VertexBuffers.PositionVertexBuffer, LOD.VertexBuffers.StaticMeshVertexBuffer)
9338           Вызывает CollisionData->Indices.Add(TriIndex)
9339           Вызывает CollisionData->MaterialIndices.Add(Section.MaterialIndex)
9343     Записывает в CollisionData->bFlipNormals значение true
9345     Ветка препроцессора — #if WITH_EDITORONLY_DATA
9350 Возвращает CollisionData->Vertices.Num() > 0 && CollisionData->Indices.Num() > 0
```

<a id="sym-1354099"></a>

## UStaticMesh::PollAsyncPhysicsTriMeshDataCheckComplex

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9353 · function

```
bool UStaticMesh::PollAsyncPhysicsTriMeshDataCheckComplex(bool InUseAllTriData,bool bInCheckComplexCollisionMesh) const
```

AST · строки 9353–9363

```
9355 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9356   Если (ComplexCollisionMesh && ComplexCollisionMesh != this && bInCheckComplexCollisionMesh)
9359     Возвращает ComplexCollisionMesh->PollAsyncPhysicsTriMeshDataCheckComplex(InUseAllTriData, false)
9362 Возвращает !IsCompiling()
```

<a id="sym-1354100"></a>

## UStaticMesh::ContainsPhysicsTriMeshData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9365 · function

```
bool UStaticMesh::ContainsPhysicsTriMeshData(bool bInUseAllTriData) const
```

AST · строки 9365–9369

```
9367 Объявляет — bool bInCheckComplexCollisionMesh = true;
9368 Возвращает ContainsPhysicsTriMeshDataCheckComplex(bInUseAllTriData, bInCheckComplexCollisionMesh)
```

<a id="sym-1354101"></a>

## UStaticMesh::GetTriMeshSizeEstimates

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9371 · function

```
bool UStaticMesh::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

AST · строки 9371–9405

```
9373 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9374   Если (ComplexCollisionMesh && ComplexCollisionMesh != this)
9376     Вызывает ComplexCollisionMesh->ConditionalPostLoad()
9377     Возвращает ComplexCollisionMesh->GetTriMeshSizeEstimates(OutTriMeshEstimates, bInUseAllTriData)
9381 Если (GetRenderData() == nullptr || GetRenderData()->LODResources.Num() == 0)
9383   Возвращает false
9388 Объявляет — const int32 UseLODIndex = bInUseAllTriData ? 0 : FMath::Clamp(LODForCollision, 0, GetRenderData()->LODResources.Num() - 1);
9390 Объявляет — const FStaticMeshLODResources& LOD = GetRenderData()->LODResources[UseLODIndex];
9392 Записывает в OutTriMeshEstimates.VerticeCount значение 0
9394 Цикл — for (int32 SectionIndex = 0; SectionIndex < LOD.Sections.Num(); ++SectionIndex)
9396   Объявляет — const FStaticMeshSection& Section = LOD.Sections[SectionIndex];
9398   Если (bInUseAllTriData || SectionHasCollisionEnabled(Section, UseLODIndex, SectionIndex))
9400     Обновляет OutTriMeshEstimates.VerticeCount операцией += с Section.NumTriangles * 3
9404 Возвращает true
```

<a id="sym-1354102"></a>

## UStaticMesh::ContainsPhysicsTriMeshDataCheckComplex

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9407 · function

```
bool UStaticMesh::ContainsPhysicsTriMeshDataCheckComplex(bool bInUseAllTriData,bool bInCheckComplexCollisionMesh) const
```

AST · строки 9407–9452

```
9409 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9410   Если (ComplexCollisionMesh && ComplexCollisionMesh != this && bInCheckComplexCollisionMesh)
9412     Вызывает ComplexCollisionMesh->ConditionalPostLoad()
9413     Возвращает ComplexCollisionMesh->ContainsPhysicsTriMeshDataCheckComplex(bInUseAllTriData, false)
9417 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9419   Если (UNLIKELY(GetRenderData() && GetRenderData()->CollisionDataForCookedCooker))
9421     Возвращает !GetRenderData()->CollisionDataForCookedCooker->Vertices.IsEmpty()
9425 Если (GetRenderData() == nullptr || GetRenderData()->LODResources.Num() == 0)
9427   Возвращает false
9432 Объявляет — const int32 UseLODIndex = bInUseAllTriData ? 0 : FMath::Clamp(LODForCollision, 0, GetRenderData()->LODResources.Num() - 1);
9434 Объявляет — const FStaticMeshLODResources& LOD = GetRenderData()->LODResources[UseLODIndex];
9435 Если (LOD.VertexBuffers.PositionVertexBuffer.GetNumVertices() > 0)
9437   Цикл — for (int32 SectionIndex = 0; SectionIndex < LOD.Sections.Num(); ++SectionIndex)
9439     Объявляет — const FStaticMeshSection& Section = LOD.Sections[SectionIndex];
9440     Если (Section.NumTriangles == 0)
9442       Переходит к следующей итерации — continue;
9445     Если (bInUseAllTriData || SectionHasCollisionEnabled(Section, UseLODIndex, SectionIndex))
9447       Возвращает true
9451 Возвращает false
```

<a id="sym-1354103"></a>

## UStaticMesh::SectionHasCollisionEnabled

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9454 · function

```
bool UStaticMesh::SectionHasCollisionEnabled(const FStaticMeshSection & Section,int32 LODIndex,int32 SectionIndex) const
```

AST · строки 9454–9462

```
9456 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9458   Возвращает GetSectionInfoMap().Get(LODIndex, SectionIndex).bEnableCollision
9459   Ветка препроцессора — #else // #if WITH_EDITORONLY_DATA
9460     Возвращает Section.bEnableCollision
```

<a id="sym-1354104"></a>

## UStaticMesh::PollAsyncPhysicsTriMeshData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9464 · function

```
bool UStaticMesh::PollAsyncPhysicsTriMeshData(bool InUseAllTriData) const
```

AST · строки 9464–9468

```
9466 Объявляет — bool bInCheckComplexCollisionMesh = true;
9467 Возвращает PollAsyncPhysicsTriMeshDataCheckComplex(InUseAllTriData, bInCheckComplexCollisionMesh)
```

<a id="sym-1354105"></a>

## UStaticMesh::GetMeshId

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9470 · function

```
void UStaticMesh::GetMeshId(FString & OutMeshId)
```

AST · строки 9470–9483

```
9472 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9473   Вызывает OutMeshId.Reset()
9474   Если (ComplexCollisionMesh && ComplexCollisionMesh->GetRenderData())
9476     Записывает в OutMeshId значение ComplexCollisionMesh->GetRenderData()->DerivedDataKey
9478   Если (GetRenderData())
9480     Вызывает OutMeshId.Append(GetRenderData()->DerivedDataKey)
```

<a id="sym-1354106"></a>

## UStaticMesh::AddAssetUserData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9485 · function

```
void UStaticMesh::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 9485–9496

```
9487 Если (InUserData != NULL)
9489   Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass(InUserData->GetClass());
9490   Если (ExistingData != NULL)
9492     Вызывает AssetUserData.Remove(ExistingData)
9494   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-1354107"></a>

## UStaticMesh::GetAssetUserDataOfClass

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9498 · function

```
UAssetUserData * UStaticMesh::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 9498–9509

```
9500 Цикл — for(int32 DataIdx=0; DataIdx<AssetUserData.Num(); DataIdx++)
9502   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
9503   Если (Datum != NULL && Datum->IsA(InUserDataClass))
9505     Возвращает Datum
9508 Возвращает NULL
```

<a id="sym-1354108"></a>

## UStaticMesh::RemoveUserDataOfClass

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9511 · function

```
void UStaticMesh::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 9511–9522

```
9513 Цикл — for(int32 DataIdx=0; DataIdx<AssetUserData.Num(); DataIdx++)
9515   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
9516   Если (Datum != NULL && Datum->IsA(InUserDataClass))
9518     Вызывает AssetUserData.RemoveAt(DataIdx)
9519     Завершает вызов без значения
```

<a id="sym-1354109"></a>

## UStaticMesh::GetAssetUserDataArray

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9524 · function

```
const TArray<UAssetUserData * > * UStaticMesh::GetAssetUserDataArray() const
```

AST · строки 9524–9527

```
9526 Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-1354110"></a>

## UStaticMesh::CreateBodySetup

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9532 · function

```
void UStaticMesh::CreateBodySetup()
```

AST · строки 9532–9545

```
9534 Если (GetBodySetup() == nullptr)
9536   Объявляет — UBodySetup* NewBodySetup = nullptr;
9538   Объявляет — FGCScopeGuard Scope;
9539   Записывает в NewBodySetup значение NewObject<UBodySetup>(this)
9541   Вызывает NewBodySetup->DefaultInstance.SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
9542   Записывает в NewBodySetup->bSupportUVsAndFaceRemap значение bSupportPhysicalMaterialMasks
9543   Вызывает SetBodySetup(NewBodySetup)
```

<a id="sym-1354111"></a>

## UStaticMesh::CreateNavCollision

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9547 · function

```
void UStaticMesh::CreateNavCollision(const bool bIsUpdate)
```

AST · строки 9547–9579

```
9549 Если (bHasNavigationData && GetBodySetup() != nullptr)
9551   Если (GetNavCollision() == nullptr)
9553     Объявляет — UNavCollisionBase* NewNavCollisionBase = nullptr;
9555     Объявляет — FGCScopeGuard Scope;
9556     Записывает в NewNavCollisionBase значение UNavCollisionBase::ConstructNew(*this)
9558     Вызывает SetNavCollision(NewNavCollisionBase)
9561   Если (GetNavCollision())
9563     Ветка препроцессора — #if WITH_EDITOR
9564       Если (bIsUpdate)
9566         Вызывает GetNavCollision()->InvalidateCollision()
9571     Вызывает GetBodySetup()->CreatePhysicsMeshes()
9572     Вызывает GetNavCollision()->Setup(GetBodySetup())
9575 Иначе
9577   Вызывает SetNavCollision(nullptr)
```

<a id="sym-1354112"></a>

## UStaticMesh::RecreateNavCollision

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9581 · function

```
void UStaticMesh::RecreateNavCollision()
```

AST · строки 9581–9585

```
9583 Вызывает SetNavCollision(nullptr)
9584 Вызывает CreateNavCollision()
```

<a id="sym-1354113"></a>

## UStaticMesh::SetNavCollision

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9587 · function

```
void UStaticMesh::SetNavCollision(UNavCollisionBase * InNavCollision)
```

AST с фрагментами · строки 9587–9593

```
9589 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::NavCollision)
9590 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NavCollision = InNavCollision;
9592 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1354114"></a>

## UStaticMesh::GetNavCollision

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9595 · function

```
UNavCollisionBase * UStaticMesh::GetNavCollision() const
```

AST с фрагментами · строки 9595–9601

```
9597 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::NavCollision)
9598 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return NavCollision;
9600 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1354115"></a>

## UStaticMesh::GetNavigationBounds

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9603 · function

```
FBox UStaticMesh::GetNavigationBounds(const FTransform & LocalToWorld) const
```

AST · строки 9603–9615

```
9605 Объявляет — FBox NavBounds = GetBounds().GetBox();
9606 Если (const UNavCollisionBase* NavCol = GetNavCollision())
9608   Объявляет — const FBox NavCollisionBounds = NavCol->GetBounds();
9609   Если (NavCollisionBounds.IsValid)
9611     Записывает в NavBounds значение NavCollisionBounds
9614 Возвращает NavBounds.TransformBy(LocalToWorld)
```

<a id="sym-1354116"></a>

## UStaticMesh::MarkAsNotHavingNavigationData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9617 · function

```
void UStaticMesh::MarkAsNotHavingNavigationData()
```

AST · строки 9617–9621

```
9619 Записывает в bHasNavigationData значение false
9620 Вызывает SetNavCollision(nullptr)
```

<a id="sym-1354117"></a>

## UStaticMesh::GetVertexColorData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9629 · function

```
void UStaticMesh::GetVertexColorData(TMap<FVector3f,FColor> & VertexColorData)
```

AST · строки 9629–9658

```
9631 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::GetVertexColorData)
9632 Вызывает VertexColorData.Empty()
9633 Ветка препроцессора — #if WITH_EDITOR
9636   Объявляет — const uint32 PaintingMeshLODIndex = 0;
9637   Если (IsSourceModelValid(PaintingMeshLODIndex))
9639     Если (!GetSourceModel(PaintingMeshLODIndex).IsRawMeshEmpty())
9641       Объявляет — FMeshDescription* MeshDescription = GetMeshDescription(PaintingMeshLODIndex);
9642       Вызывает VertexColorData.Reserve(MeshDescription->Vertices().Num())
9643       Объявляет — TVertexAttributesConstRef<FVector3f> Positions = FStaticMeshConstAttributes(*MeshDescription).GetVertexPositions();
9644       Объявляет — TVertexInstanceAttributesConstRef<FVector4f> Colors = FStaticMeshConstAttributes(*MeshDescription).GetVertexInstanceColors();
9645       Перебор — for(FVertexInstanceID VertexInstanceID : MeshDescription->VertexInstances().GetElementIDs())
9647         Объявляет — FVertexID VertexID = MeshDescription->GetVertexInstanceVertex(VertexInstanceID);
9648         Объявляет — FColor Color = FLinearColor(Colors[VertexInstanceID]).ToFColorSRGB();
9649         Объявляет — const FVector3f& Position = Positions[VertexID];
9650         Если (!VertexColorData.Contains(Position))
9652           Вызывает VertexColorData.Add(Position, Color)
```

<a id="sym-1354118"></a>

## UStaticMesh::SetVertexColorData

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9667 · function

```
void UStaticMesh::SetVertexColorData(const TMap<FVector3f,FColor> & VertexColorData)
```

AST · строки 9667–9699

```
9669 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::SetVertexColorData)
9670 Ветка препроцессора — #if WITH_EDITOR
9673   Объявляет — const uint32 PaintingMeshLODIndex = 0;
9674   Если (IsSourceModelValid(PaintingMeshLODIndex))
9676     Если (GetSourceModel(PaintingMeshLODIndex).IsRawMeshEmpty() == false)
9678       Объявляет — FMeshDescription* MeshDescription = GetMeshDescription(PaintingMeshLODIndex);
9679       Объявляет — TVertexAttributesRef<FVector3f> Positions = FStaticMeshAttributes(*MeshDescription).GetVertexPositions();
9680       Объявляет — TVertexInstanceAttributesRef<FVector4f> Colors = FStaticMeshAttributes(*MeshDescription).GetVertexInstanceColors();
9681       Перебор — for (FVertexInstanceID VertexInstanceID : MeshDescription->VertexInstances().GetElementIDs())
9683         Объявляет — FVertexID VertexID = MeshDescription->GetVertexInstanceVertex(VertexInstanceID);
9684         Объявляет — const FVector3f& Position = Positions[VertexID];
9685         Если (const FColor* Color = VertexColorData.Find(Position))
9687           Записывает в Colors[VertexInstanceID] значение FVector4f(FLinearColor::FromSRGBColor(*Color))
9689         Иначе
9691           Записывает в Colors[VertexInstanceID] значение FVector4f(FLinearColor::White)
9694       Вызывает CommitMeshDescription(PaintingMeshLODIndex)
```

<a id="sym-1354119"></a>

## UStaticMesh::RemoveVertexColors

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9701 · function

```
void UStaticMesh::RemoveVertexColors()
```

AST · строки 9701–9729

```
9703 Ветка препроцессора — #if WITH_EDITOR
9704   Объявляет — bool bRemovedVertexColors = false;
9706   Цикл — for (int32 LodIndex = 0; LodIndex < GetNumSourceModels(); LodIndex++)
9708     Объявляет — FStaticMeshSourceModel& SourceModel = GetSourceModel(LodIndex);
9709     Если (!SourceModel.IsRawMeshEmpty())
9711       Объявляет — FMeshDescription* MeshDescription = GetMeshDescription(LodIndex);
9712       Объявляет — TVertexInstanceAttributesRef<FVector4f> Colors = FStaticMeshAttributes(*MeshDescription).GetVertexInstanceColors();
9713       Перебор — for (FVertexInstanceID VertexInstanceID : MeshDescription->VertexInstances().GetElementIDs())
9715         Записывает в Colors[VertexInstanceID] значение FVector4f(FLinearColor::White)
9717       Вызывает CommitMeshDescription(LodIndex)
9718       Записывает в bRemovedVertexColors значение true
9722   Если (bRemovedVertexColors)
9724     Вызывает Build()
9725     Вызывает MarkPackageDirty()
9726     Вызывает OnMeshChanged.Broadcast()
```

<a id="sym-1354120"></a>

## UStaticMesh::EnforceLightmapRestrictions

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9731 · function

```
void UStaticMesh::EnforceLightmapRestrictions(bool bUseRenderData)
```

AST с фрагментами · строки 9731–9815

```
9734 Вызывает SetLightMapResolution(FMath::Max(GetLightMapResolution(), 4))
9737 Объявляет — int32 NumUVs = 4;
9739 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
9740   Если (!bUseRenderData)
9743     Вызывает UE_ASSET_LOG(LogStaticMesh, Warning, this, TEXT("Trying to enforce lightmap restrictions using the static mesh SourceModels outside of the Editor."))
9744     Записывает в bUseRenderData значение true
9748 Если (bUseRenderData)
9750   Если (GetRenderData())
9752     Цикл — for (int32 LODIndex = 0; LODIndex < GetRenderData()->LODResources.Num(); ++LODIndex)
9754       Объявляет — const FStaticMeshLODResources& LODResource = GetRenderData()->LODResources[LODIndex];
9755       Если (LODResource.GetNumVertices() > 0)
9757         Записывает в NumUVs значение FMath::Min(LODResource.GetNumTexCoords(), NumUVs)
9761   Иначе
9763     Записывает в NumUVs значение 1
9766 Ветка препроцессора — #if WITH_EDITORONLY_DATA
9767   Операция — else { for (int32 LODIndex = 0; LODIndex < GetNumSourceModels(); ++LODIndex) { //If the LOD is generated we validate the BaseLODModel instead as the generated LOD is not available before the build and has the same UV properties as its base LOD. const bool bIsGeneratedLOD = !IsMeshDescriptionValid(LODIndex) || IsReductionActive(LODIndex); const int32 SourceLOD = bIsGeneratedLOD ? GetSourceModel(LODIndex).ReductionSettings.BaseLODModel : LODIndex; if (!bIsGeneratedLOD || LODIndex == SourceLOD) { if (const FMeshDescription* MeshDescription = GetMeshDescription(SourceLOD)) { TVertexInstanceAttributesConstRef<FVector2f> UVChannels = FStaticMeshConstAttributes(*MeshDescription).GetVertexInstanceUVs(); // skip empty/stripped LODs if (UVChannels.GetNumElements() > 0) { int NumChannelsInLOD = UVChannels.GetNumChannels(); const FStaticMeshSourceModel& SourceModel = GetSourceModel(SourceLOD); if (SourceModel.BuildSettings.bGenerateLightmapUVs) { NumChannelsInLOD = FMath::Max(NumChannelsInLOD, SourceModel.BuildSettings.DstLightmapIndex + 1); } NumUVs = FMath::Min(NumChannelsInLOD, NumUVs); } } else { NumUVs = 1; break; } } } if (GetNumSourceModels() == 0) { NumUVs = 1; } } #endif //WITH_EDITORONLY_DATA // do not allow LightMapCoordinateIndex go negative check(NumUVs > 0)
9814   Вызывает SetLightMapCoordinateIndex(FMath::Clamp(GetLightMapCoordinateIndex(), 0, NumUVs - 1))
```

<a id="sym-1354121"></a>

## UStaticMesh::CheckLightMapUVs

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9826 · function

```
void UStaticMesh::CheckLightMapUVs(UStaticMesh * InStaticMesh,TArray<FString> & InOutAssetsWithMissingUVSets,TArray<FString> & InOutAssetsWithBadUVSets,TArray<FString> & InOutAssetsWithValidUVSets,bool bInVerbose)
```

AST · строки 9826–10069

```
9828 Если (!IsStaticLightingAllowed())
9831   Завершает вызов без значения
9834 Объявляет — struct FLocal { /** * Checks to see if a point overlaps a triangle * * @param P Point * @param A First triangle vertex * @param B Second triangle vertex * @param C Third triangle vertex * * @return true if the point overlaps the triangle */ bool IsPointInTriangle( const FVector& P, const FVector& A, const FVector& B, const FVector& C, const float Epsilon ) { struct { bool SameSide( const FVector& P1, const FVector& P2, const FVector& InA, const FVector& InB, const float InEpsilon ) { const FVector Cross1((InB - InA) ^ (P1 - InA)); const FVector Cross2((InB - InA) ^ (P2 - InA)); return (Cross1 | Cross2) >= -InEpsilon; } } Local; return ( Local.SameSide( P, A, B, C, Epsilon ) && Local.SameSide( P, B, A, C, Epsilon ) && Local.SameSide( P, C, A, B, Epsilon ) ); } /** * Checks to see if a point overlaps a triangle * * @param P Point * @param Triangle triangle vertices * * @return true if the point overlaps the triangle */ bool IsPointInTriangle(const FVector2D & P, const FVector2D (&Triangle)[3]) { // Bias toward non-overlapping so sliver triangles won't overlap their adjoined neighbors const float TestEpsilon = -0.001f; // Test for overlap if( IsPointInTriangle( FVector( P, 0.0f ), FVector( Triangle[0], 0.0f ), FVector( Triangle[1], 0.0f ), FVector( Triangle[2], 0.0f ), TestEpsilon ) ) { return true; } return false; } /** * Checks for UVs outside of a 0.0 to 1.0 range. * * @param TriangleUVs a referenced array of 3 UV coordinates. * * @return true if UVs are <0.0 or >1.0 */ bool AreUVsOutOfRange(const FVector2D (&TriangleUVs)[3]) { // Test for UVs outside of the 0.0 to 1.0 range (wrapped/clamped) for(int32 UVIndex = 0; UVIndex < 3; UVIndex++) { const FVector2D& CurVertUV = TriangleUVs[UVIndex]; const float TestEpsilon = 0.001f; for( int32 CurDimIndex = 0; CurDimIndex < 2; ++CurDimIndex ) { if( CurVertUV[ CurDimIndex ] < ( 0.0f - TestEpsilon ) || CurVertUV[ CurDimIndex ] > ( 1.0f + TestEpsilon ) ) { return true; } } } return false; } /** * Fills an array with 3 UV coordinates for a specified triangle from a FStaticMeshLODResources object. * * @param MeshLOD Source mesh. * @param TriangleIndex triangle to get UV data from * @param UVChannel UV channel to extract * @param TriangleUVsOUT an array which is filled with the UV data */ void GetTriangleUVs( const FStaticMeshLODResources& MeshLOD, const int32 TriangleIndex, const int32 UVChannel, FVector2D (&TriangleUVsOUT)[3]) { check( TriangleIndex < MeshLOD.GetNumTriangles()); FIndexArrayView Indices = MeshLOD.IndexBuffer.GetArrayView(); const int32 StartIndex = TriangleIndex*3; const uint32 VertexIndices[] = {Indices[StartIndex + 0], Indices[StartIndex + 1], Indices[StartIndex + 2]}; for(int i = 0; i<3;i++) { TriangleUVsOUT[i] = FVector2D(MeshLOD.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndices[i], UVChannel)); } } enum UVCheckResult { UVCheck_Missing, UVCheck_Bad, UVCheck_OK, UVCheck_NoTriangles}; /** * Performs a UV check on a specific LOD from a UStaticMesh. * * @param MeshLOD a referenced array of 3 UV coordinates. * @param LightMapCoordinateIndex The UV channel containing the light map UVs. * @param OverlappingLightMapUVTriangleCountOUT Filled with the number of triangles that overlap one another. * @param OutOfBoundsTriangleCountOUT Filled with the number of triangles whose UVs are out of 0..1 range. * @return UVCheckResult UVCheck_Missing: light map UV channel does not exist in the data. UVCheck_Bad: one or more triangles break UV mapping rules. UVCheck_NoTriangle: The specified mesh has no triangles. UVCheck_OK: no problems were found. */ UVCheckResult CheckLODLightMapUVs( const FStaticMeshLODResources& MeshLOD, const int32 InLightMapCoordinateIndex, int32& OverlappingLightMapUVTriangleCountOUT, int32& OutOfBoundsTriangleCountOUT) { const int32 TriangleCount = MeshLOD.GetNumTriangles(); if(TriangleCount==0) { return UVCheck_NoTriangles; } OverlappingLightMapUVTriangleCountOUT = 0; OutOfBoundsTriangleCountOUT = 0; TArray< int32 > TriangleOverlapCounts; TriangleOverlapCounts.AddZeroed( TriangleCount ); if (InLightMapCoordinateIndex >= MeshLOD.GetNumTexCoords()) { return UVCheck_Missing; } for(int32 CurTri = 0; CurTri<TriangleCount;CurTri++) { FVector2D CurTriangleUVs[3]; GetTriangleUVs(MeshLOD, CurTri, InLightMapCoordinateIndex, CurTriangleUVs); FVector2D CurTriangleUVCentroid = ( CurTriangleUVs[0] + CurTriangleUVs[1] + CurTriangleUVs[2] ) / 3.0f; if( AreUVsOutOfRange(CurTriangleUVs) ) { ++OutOfBoundsTriangleCountOUT; } if(TriangleOverlapCounts[CurTri] != 0) { continue; } for(int32 OtherTri = CurTri+1; OtherTri<TriangleCount;OtherTri++) { if(TriangleOverlapCounts[OtherTri] != 0) { continue; } FVector2D OtherTriangleUVs[3]; GetTriangleUVs(MeshLOD, OtherTri, InLightMapCoordinateIndex, OtherTriangleUVs); FVector2D OtherTriangleUVCentroid = ( OtherTriangleUVs[0] + OtherTriangleUVs[1] + OtherTriangleUVs[2] ) / 3.0f; bool result1 = IsPointInTriangle(CurTriangleUVCentroid, OtherTriangleUVs ); bool result2 = IsPointInTriangle(OtherTriangleUVCentroid, CurTriangleUVs ); if( result1 || result2) { ++OverlappingLightMapUVTriangleCountOUT; ++TriangleOverlapCounts[ CurTri ]; ++OverlappingLightMapUVTriangleCountOUT; ++TriangleOverlapCounts[ OtherTri ]; } } } return (OutOfBoundsTriangleCountOUT != 0 || OverlappingLightMapUVTriangleCountOUT !=0 ) ? UVCheck_Bad : UVCheck_OK; } } Local;
10005 Вызывает check( InStaticMesh != NULL )
10007 Объявляет — TArray< int32 > TriangleOverlapCounts;
10009 Объявляет — const int32 NumLods = InStaticMesh->GetNumLODs();
10010 Цикл — for( int32 CurLODModelIndex = 0; CurLODModelIndex < NumLods; ++CurLODModelIndex )
10012   Объявляет — const FStaticMeshLODResources& RenderData = InStaticMesh->GetRenderData()->LODResources[CurLODModelIndex];
10013   Объявляет — int32 LightMapTextureCoordinateIndex = InStaticMesh->GetLightMapCoordinateIndex();
10017   Если ( LightMapTextureCoordinateIndex <= 0 && RenderData.GetNumTexCoords() > 1 )
10019     Записывает в LightMapTextureCoordinateIndex значение 1
10022   Объявляет — int32 OverlappingLightMapUVTriangleCount = 0;
10023   Объявляет — int32 OutOfBoundsTriangleCount = 0;
10025   Объявляет — const FLocal::UVCheckResult result = Local.CheckLODLightMapUVs( RenderData, LightMapTextureCoordinateIndex, OverlappingLightMapUVTriangleCount, OutOfBoundsTriangleCount);
10026   Выбор ветви — switch(result)
10028     Ветка FLocal::UVCheck_OK
10029       Вызывает InOutAssetsWithValidUVSets.Add( InStaticMesh->GetFullName() )
10030       Выходит из ближайшего цикла или switch — break;
10031     Ветка FLocal::UVCheck_Bad
10032       Вызывает InOutAssetsWithBadUVSets.Add( InStaticMesh->GetFullName() )
10033       Выходит из ближайшего цикла или switch — break;
10034     Ветка FLocal::UVCheck_Missing
10035       Вызывает InOutAssetsWithMissingUVSets.Add( InStaticMesh->GetFullName() )
10036       Выходит из ближайшего цикла или switch — break;
10037     Ветка default
10038       Выходит из ближайшего цикла или switch — break;
10041   Если (bInVerbose == true)
10043     Выбор ветви — switch(result)
10045       Ветка FLocal::UVCheck_OK
10046         Вызывает UE_LOGF(LogStaticMesh, Log, "[%ls, LOD %i] light map UVs OK", *InStaticMesh->GetName(), CurLODModelIndex )
10047         Выходит из ближайшего цикла или switch — break;
10048       Ветка FLocal::UVCheck_Bad
10049         Если ( OverlappingLightMapUVTriangleCount > 0 )
10051           Вызывает UE_LOGF(LogStaticMesh, Warning, "[%ls, LOD %i] %i triangles with overlapping UVs (of %i) (UV set %i)", *InStaticMesh->GetName(), CurLODModelIndex, OverlappingLightMapUVTriangleCount, RenderData.GetNumTriangles(), LightMapTextureCoordinateIndex )
10053         Если ( OutOfBoundsTriangleCount > 0 )
10055           Вызывает UE_LOGF(LogStaticMesh, Warning, "[%ls, LOD %i] %i triangles with out-of-bound UVs (of %i) (UV set %i)", *InStaticMesh->GetName(), CurLODModelIndex, OutOfBoundsTriangleCount, RenderData.GetNumTriangles(), LightMapTextureCoordinateIndex )
10057         Выходит из ближайшего цикла или switch — break;
10058       Ветка FLocal::UVCheck_Missing
10059         Вызывает UE_LOGF(LogStaticMesh, Warning, "[%ls, LOD %i] missing light map UVs (Res %i, CoordIndex %i)", *InStaticMesh->GetName(), CurLODModelIndex, InStaticMesh->GetLightMapResolution(), InStaticMesh->GetLightMapCoordinateIndex() )
10060         Выходит из ближайшего цикла или switch — break;
10061       Ветка FLocal::UVCheck_NoTriangles
10062         Вызывает UE_LOGF(LogStaticMesh, Warning, "[%ls, LOD %i] doesn't have any triangles", *InStaticMesh->GetName(), CurLODModelIndex )
10063         Выходит из ближайшего цикла или switch — break;
10064       Ветка default
10065         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1354122"></a>

## UStaticMesh::CheckLightMapUVs::FLocal::IsPointInTriangle

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9846 · function

```
bool UStaticMesh::CheckLightMapUVs::FLocal::IsPointInTriangle(const FVector & P,const FVector & A,const FVector & B,const FVector & C,const float Epsilon)
```

AST · строки 9846–9861

```
9848 Объявляет — struct { bool SameSide( const FVector& P1, const FVector& P2, const FVector& InA, const FVector& InB, const float InEpsilon ) { const FVector Cross1((InB - InA) ^ (P1 - InA)); const FVector Cross2((InB - InA) ^ (P2 - InA)); return (Cross1 | Cross2) >= -InEpsilon; } } Local;
9858 Возвращает ( Local.SameSide( P, A, B, C, Epsilon ) && Local.SameSide( P, B, A, C, Epsilon ) && Local.SameSide( P, C, A, B, Epsilon ) )
```

<a id="sym-1354123"></a>

## UStaticMesh::CheckLightMapUVs::FLocal::IsPointInTriangle::__anon2175820d2008::SameSide

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9850 · function

```
bool UStaticMesh::CheckLightMapUVs::FLocal::IsPointInTriangle::__anon2175820d2008::SameSide(const FVector & P1,const FVector & P2,const FVector & InA,const FVector & InB,const float InEpsilon)
```

AST · строки 9850–9855

```
9852 Объявляет — const FVector Cross1((InB - InA) ^ (P1 - InA));
9853 Объявляет — const FVector Cross2((InB - InA) ^ (P2 - InA));
9854 Возвращает (Cross1 | Cross2) >= -InEpsilon
```

<a id="sym-1354124"></a>

## UStaticMesh::CheckLightMapUVs::FLocal::IsPointInTriangle

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9871 · function

```
bool UStaticMesh::CheckLightMapUVs::FLocal::IsPointInTriangle(const FVector2D & P,const FVector2D (& Triangle)[3])
```

AST · строки 9871–9886

```
9874 Объявляет — const float TestEpsilon = -0.001f;
9876 Если ( IsPointInTriangle( FVector( P, 0.0f ), FVector( Triangle[0], 0.0f ), FVector( Triangle[1], 0.0f ), FVector( Triangle[2], 0.0f ), TestEpsilon ) )
9883   Возвращает true
9885 Возвращает false
```

<a id="sym-1354125"></a>

## UStaticMesh::CheckLightMapUVs::FLocal::AreUVsOutOfRange

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9895 · function

```
bool UStaticMesh::CheckLightMapUVs::FLocal::AreUVsOutOfRange(const FVector2D (& TriangleUVs)[3])
```

AST · строки 9895–9911

```
9898 Цикл — for(int32 UVIndex = 0; UVIndex < 3; UVIndex++)
9900   Объявляет — const FVector2D& CurVertUV = TriangleUVs[UVIndex];
9901   Объявляет — const float TestEpsilon = 0.001f;
9902   Цикл — for( int32 CurDimIndex = 0; CurDimIndex < 2; ++CurDimIndex )
9904     Если ( CurVertUV[ CurDimIndex ] < ( 0.0f - TestEpsilon ) || CurVertUV[ CurDimIndex ] > ( 1.0f + TestEpsilon ) )
9906       Возвращает true
9910 Возвращает false
```

<a id="sym-1354126"></a>

## UStaticMesh::CheckLightMapUVs::FLocal::GetTriangleUVs

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9921 · function

```
void UStaticMesh::CheckLightMapUVs::FLocal::GetTriangleUVs(const FStaticMeshLODResources & MeshLOD,const int32 TriangleIndex,const int32 UVChannel,FVector2D (& TriangleUVsOUT)[3])
```

AST · строки 9921–9932

```
9923 Вызывает check( TriangleIndex < MeshLOD.GetNumTriangles())
9925 Объявляет — FIndexArrayView Indices = MeshLOD.IndexBuffer.GetArrayView();
9926 Объявляет — const int32 StartIndex = TriangleIndex*3;
9927 Объявляет — const uint32 VertexIndices[] = {Indices[StartIndex + 0], Indices[StartIndex + 1], Indices[StartIndex + 2]};
9928 Цикл — for(int i = 0; i<3;i++)
9930   Записывает в TriangleUVsOUT[i] значение FVector2D(MeshLOD.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndices[i], UVChannel))
```

<a id="sym-1354127"></a>

## UStaticMesh::CheckLightMapUVs::FLocal::CheckLODLightMapUVs

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 9944 · function

```
UVCheckResult UStaticMesh::CheckLightMapUVs::FLocal::CheckLODLightMapUVs(const FStaticMeshLODResources & MeshLOD,const int32 InLightMapCoordinateIndex,int32 & OverlappingLightMapUVTriangleCountOUT,int32 & OutOfBoundsTriangleCountOUT)
```

AST · строки 9944–10002

```
9946 Объявляет — const int32 TriangleCount = MeshLOD.GetNumTriangles();
9947 Если (TriangleCount==0)
9949   Возвращает UVCheck_NoTriangles
9951 Записывает в OverlappingLightMapUVTriangleCountOUT значение 0
9952 Записывает в OutOfBoundsTriangleCountOUT значение 0
9954 Объявляет — TArray< int32 > TriangleOverlapCounts;
9955 Вызывает TriangleOverlapCounts.AddZeroed( TriangleCount )
9957 Если (InLightMapCoordinateIndex >= MeshLOD.GetNumTexCoords())
9959   Возвращает UVCheck_Missing
9962 Цикл — for(int32 CurTri = 0; CurTri<TriangleCount;CurTri++)
9964   Объявляет — FVector2D CurTriangleUVs[3];
9965   Вызывает GetTriangleUVs(MeshLOD, CurTri, InLightMapCoordinateIndex, CurTriangleUVs)
9966   Объявляет — FVector2D CurTriangleUVCentroid = ( CurTriangleUVs[0] + CurTriangleUVs[1] + CurTriangleUVs[2] ) / 3.0f;
9968   Если ( AreUVsOutOfRange(CurTriangleUVs) )
9970     Операция — ++OutOfBoundsTriangleCountOUT
9973   Если (TriangleOverlapCounts[CurTri] != 0)
9975     Переходит к следующей итерации — continue;
9977   Цикл — for(int32 OtherTri = CurTri+1; OtherTri<TriangleCount;OtherTri++)
9979     Если (TriangleOverlapCounts[OtherTri] != 0)
9981       Переходит к следующей итерации — continue;
9984     Объявляет — FVector2D OtherTriangleUVs[3];
9985     Вызывает GetTriangleUVs(MeshLOD, OtherTri, InLightMapCoordinateIndex, OtherTriangleUVs)
9986     Объявляет — FVector2D OtherTriangleUVCentroid = ( OtherTriangleUVs[0] + OtherTriangleUVs[1] + OtherTriangleUVs[2] ) / 3.0f;
9988     Объявляет — bool result1 = IsPointInTriangle(CurTriangleUVCentroid, OtherTriangleUVs );
9989     Объявляет — bool result2 = IsPointInTriangle(OtherTriangleUVCentroid, CurTriangleUVs );
9991     Если ( result1 || result2)
9993       Операция — ++OverlappingLightMapUVTriangleCountOUT
9994       Операция — ++TriangleOverlapCounts[ CurTri ]
9995       Операция — ++OverlappingLightMapUVTriangleCountOUT
9996       Операция — ++TriangleOverlapCounts[ OtherTri ]
10001 Возвращает (OutOfBoundsTriangleCountOUT != 0 || OverlappingLightMapUVTriangleCountOUT !=0 ) ? UVCheck_Bad : UVCheck_OK
```

<a id="sym-1354128"></a>

## UStaticMesh::GetMaterial

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10071 · function

```
UMaterialInterface * UStaticMesh::GetMaterial(int32 MaterialIndex) const
```

AST · строки 10071–10079

```
10073 Если (GetStaticMaterials().IsValidIndex(MaterialIndex))
10075   Возвращает GetStaticMaterials()[MaterialIndex].MaterialInterface
10078 Возвращает nullptr
```

<a id="sym-1354129"></a>

## UStaticMesh::GetUsedMaterials

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10081 · function

```
void UStaticMesh::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,TFunctionRef<UMaterialInterface * (int32)> OverrideMaterial) const
```

AST · строки 10081–10123

```
10083 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::GetUsedMaterials)
10085 Если (const FStaticMeshRenderData* ThisRenderData = GetRenderData())
10087   Объявляет — int32 LastIndex = 0;
10088   Объявляет — TSet<int32> UniqueIndex;
10089   Цикл — for (int32 LODIndex = 0, Num = GetRenderData()->LODResources.Num(); LODIndex < Num; LODIndex++)
10091     Объявляет — const FStaticMeshLODResources& LODResources = ThisRenderData->LODResources[LODIndex];
10092     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODResources.Sections.Num(); SectionIndex++)
10095       Объявляет — const int32 MaterialIndex = LODResources.Sections[SectionIndex].MaterialIndex;
10096       Вызывает UniqueIndex.Add(MaterialIndex)
10097       Записывает в LastIndex значение (MaterialIndex < LastIndex) ? -1 : MaterialIndex
10101   Вызывает OutMaterials.Reserve(UniqueIndex.Num())
10103   Если (LastIndex == -1)
10107     Объявляет — TArray<int32> SortedUniqueIndex = UniqueIndex.Array();
10108     Вызывает SortedUniqueIndex.Sort(TLess<int32>())
10110     Перебор — for (int32 MaterialIndex : SortedUniqueIndex)
10112       Вызывает OutMaterials.Add(OverrideMaterial(MaterialIndex))
10115   Иначе
10117     Перебор — for (int32 MaterialIndex : UniqueIndex)
10119       Вызывает OutMaterials.Add(OverrideMaterial(MaterialIndex))
```

<a id="sym-1354130"></a>

## UStaticMesh::AddMaterial

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10126 · function

```
FName UStaticMesh::AddMaterial(UMaterialInterface * Material)
```

AST · строки 10126–10153

```
10128 Если (Material == nullptr)
10130   Возвращает NAME_None
10134 Объявляет — FName MaterialName = Material->GetFName();
10135 Перебор — for (const FStaticMaterial& StaticMaterial : GetStaticMaterials())
10137   Объявляет — const FName ExistingName = StaticMaterial.MaterialSlotName;
10138   Если (ExistingName.GetComparisonIndex() == MaterialName.GetComparisonIndex())
10140     Записывает в MaterialName значение FName(MaterialName, FMath::Max(MaterialName.GetNumber(), ExistingName.GetNumber() + 1))
10144 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10145   Объявляет — FStaticMaterial& StaticMaterial = GetStaticMaterials().Emplace_GetRef(Material, MaterialName, MaterialName);
10146   Ветка препроцессора — #else
10147     Объявляет — FStaticMaterial& StaticMaterial = GetStaticMaterials().Emplace_GetRef(Material, MaterialName);
10150 Записывает в StaticMaterial.UVChannelData значение FMeshUVChannelInfo(1.0f)
10152 Возвращает MaterialName
```

<a id="sym-1354131"></a>

## UStaticMesh::GetMaterialIndex

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10156 · function

```
int32 UStaticMesh::GetMaterialIndex(FName MaterialSlotName) const
```

AST · строки 10156–10167

```
10158 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < GetStaticMaterials().Num(); ++MaterialIndex)
10160   Объявляет — const FStaticMaterial &StaticMaterial = GetStaticMaterials()[MaterialIndex];
10161   Если (StaticMaterial.MaterialSlotName == MaterialSlotName)
10163     Возвращает MaterialIndex
10166 Возвращает INDEX_NONE
```

<a id="sym-1354132"></a>

## UStaticMesh::SetMaterial

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10170 · function

```
void UStaticMesh::SetMaterial(int32 MaterialIndex,UMaterialInterface * NewMaterial)
```

AST · строки 10170–10248

```
10172 Если (GetStaticMaterials().IsValidIndex(MaterialIndex))
10175   Цикл — for (int32 LODIndex = 0; LODIndex < GetNumSourceModels(); ++LODIndex)
10177     Вызывает GetMeshDescription(LODIndex)
10180   Объявляет — FScopedTransaction ScopeTransaction(LOCTEXT("StaticMeshMaterialChanged", "StaticMesh: Material changed"));
10183   Объявляет — FProperty* ChangedProperty = FindFProperty<FProperty>(UStaticMesh::StaticClass(), UStaticMesh::GetStaticMaterialsName());
10184   Вызывает check(ChangedProperty)
10185   Вызывает PreEditChange(ChangedProperty)
10186   Объявляет — UMaterialInterface* CancelOldMaterial = GetStaticMaterials()[MaterialIndex].MaterialInterface;
10187   Записывает в GetStaticMaterials()[MaterialIndex].MaterialInterface значение NewMaterial
10188   Если (NewMaterial != nullptr)
10191     Если (GetStaticMaterials()[MaterialIndex].MaterialSlotName == NAME_None)
10193       Записывает в GetStaticMaterials()[MaterialIndex].MaterialSlotName значение NewMaterial->GetFName()
10197     Если (GetStaticMaterials()[MaterialIndex].ImportedMaterialSlotName == NAME_None)
10199       Объявляет — auto IsMaterialNameUnique = [this, MaterialIndex](const FName TestName) { for (int32 MatIndex = 0; MatIndex < GetStaticMaterials().Num(); ++MatIndex) { if (MatIndex == MaterialIndex) { continue; } if (GetStaticMaterials()[MatIndex].ImportedMaterialSlotName == TestName) { return false; } } return true; };
10215       Объявляет — int32 MatchNameCounter = 0;
10217       Объявляет — bool bUniqueName = false;
10218       Объявляет — FString MaterialSlotName = NewMaterial->GetName();
10219       Цикл с условием — while (!bUniqueName)
10221         Записывает в bUniqueName значение true
10222         Если (!IsMaterialNameUnique(FName(*MaterialSlotName)))
10224           Записывает в bUniqueName значение false
10225           Операция — MatchNameCounter++
10226           Записывает в MaterialSlotName значение NewMaterial->GetName() + TEXT("_") + FString::FromInt(MatchNameCounter)
10229       Записывает в GetStaticMaterials()[MaterialIndex].ImportedMaterialSlotName значение FName(*MaterialSlotName)
10233   Если (ChangedProperty)
10235     Объявляет — FPropertyChangedEvent PropertyUpdateStruct(ChangedProperty);
10236     Вызывает PostEditChangeProperty(PropertyUpdateStruct)
10238   Иначе
10240     Вызывает Modify()
10241     Вызывает PostEditChange()
10243   Если (GetBodySetup())
10245     Вызывает GetBodySetup()->CreatePhysicsMeshes()
```

<a id="sym-1354133"></a>

## UStaticMesh::SetMaterial::__anon2175820d2102

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10200 · function

```
UStaticMesh::SetMaterial::__anon2175820d2102(const FName TestName)
```

Лямбда AST · строки 10200–10213

```
10199 Захват лямбды — [this, MaterialIndex]
10201 Цикл — for (int32 MatIndex = 0; MatIndex < GetStaticMaterials().Num(); ++MatIndex)
10203   Если (MatIndex == MaterialIndex)
10205     Переходит к следующей итерации — continue;
10207   Если (GetStaticMaterials()[MatIndex].ImportedMaterialSlotName == TestName)
10209     Возвращает false
10212 Возвращает true
```

<a id="sym-1354134"></a>

## UStaticMesh::GetMaterialIndexFromImportedMaterialSlotName

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10251 · function

```
int32 UStaticMesh::GetMaterialIndexFromImportedMaterialSlotName(FName ImportedMaterialSlotName) const
```

AST · строки 10251–10262

```
10253 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < GetStaticMaterials().Num(); ++MaterialIndex)
10255   Объявляет — const FStaticMaterial &StaticMaterial = GetStaticMaterials()[MaterialIndex];
10256   Если (StaticMaterial.ImportedMaterialSlotName == ImportedMaterialSlotName)
10258     Возвращает MaterialIndex
10261 Возвращает INDEX_NONE
```

<a id="sym-1354135"></a>

## UStaticMesh::GetLODForExport

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10268 · function

```
const FStaticMeshLODResources & UStaticMesh::GetLODForExport(int32 LODIndex) const
```

Границы Ctags · строки 10268–10274

```
10270 Вызывает check(GetRenderData())
10271 Записывает в LODIndex значение FMath::Clamp<int32>( LODIndex, 0, GetRenderData()->LODResources.Num()-1 )
10273 Возвращает GetRenderData()->LODResources[LODIndex]
```

<a id="sym-1354136"></a>

## UStaticMesh::CanLODsShareStaticLighting

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10277 · function

```
bool UStaticMesh::CanLODsShareStaticLighting() const
```

AST · строки 10277–10292

```
10279 Объявляет — bool bCanShareData = true;
10280 Цикл — for (int32 LODIndex = 1; bCanShareData && LODIndex < GetNumSourceModels(); ++LODIndex)
10282   Записывает в bCanShareData значение bCanShareData && !IsMeshDescriptionValid(LODIndex)
10285 Если (SpeedTreeWind.IsValid())
10288   Записывает в bCanShareData значение true
10291 Возвращает bCanShareData
```

<a id="sym-1354137"></a>

## UStaticMesh::ConvertLegacyLODDistance

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10294 · function

```
void UStaticMesh::ConvertLegacyLODDistance()
```

AST · строки 10294–10338

```
10296 Объявляет — const int32 NumSourceModels = GetNumSourceModels();
10297 Вызывает check(NumSourceModels > 0)
10298 Вызывает check(NumSourceModels <= MAX_STATIC_MESH_LODS)
10300 Если (NumSourceModels == 1)
10303   Записывает в GetSourceModel(0).ScreenSize.Default значение 1.0f
10305 Иначе
10309   Объявляет — const float HalfFOV = UE_PI / 4.0f;
10310   Объявляет — const float ScreenWidth = 1920.0f;
10311   Объявляет — const float ScreenHeight = 1080.0f;
10313   Цикл — for(int32 ModelIndex = 0 ; ModelIndex < NumSourceModels ; ++ModelIndex)
10315     Объявляет — FStaticMeshSourceModel& SrcModel = GetSourceModel(ModelIndex);
10317     Если (SrcModel.LODDistance_DEPRECATED == 0.0f)
10319       Записывает в SrcModel.ScreenSize.Default значение 1.0f
10320       Записывает в GetRenderData()->ScreenSize[ModelIndex] значение SrcModel.ScreenSize.Default
10322     Иначе
10325       Объявляет — const FVector4 PointToTest(0.0f, 0.0f, SrcModel.LODDistance_DEPRECATED, 1.0f);
10326       Объявляет — FPerspectiveMatrix ProjMatrix(HalfFOV, ScreenWidth, ScreenHeight, 1.0f);
10327       Объявляет — FVector4 ScreenPosition = ProjMatrix.TransformFVector4(PointToTest);
10329       Объявляет — const float ScreenMultiple = ScreenWidth / 2.0f * ProjMatrix.M[0][0];
10330       Объявляет — const float ScreenRadius = ScreenMultiple * GetBounds().SphereRadius / FMath::Max(float(ScreenPosition.W), 1.0f);
10331       Объявляет — const float ScreenArea = ScreenWidth * ScreenHeight;
10332       Объявляет — const float BoundsArea = UE_PI * ScreenRadius * ScreenRadius;
10333       Записывает в SrcModel.ScreenSize.Default значение FMath::Clamp(BoundsArea / ScreenArea, 0.0f, 1.0f)
10334       Записывает в GetRenderData()->ScreenSize[ModelIndex] значение SrcModel.ScreenSize.Default
```

<a id="sym-1354138"></a>

## UStaticMesh::ConvertLegacyLODScreenArea

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10340 · function

```
void UStaticMesh::ConvertLegacyLODScreenArea()
```

AST · строки 10340–10383

```
10342 Объявляет — const int32 NumSourceModels = GetNumSourceModels();
10343 Вызывает check(NumSourceModels > 0)
10344 Вызывает check(NumSourceModels <= MAX_STATIC_MESH_LODS)
10346 Если (NumSourceModels == 1)
10349   Записывает в GetSourceModel(0).ScreenSize.Default значение 1.0f
10351 Иначе
10354   Объявляет — const float HalfFOV = UE_PI * 0.25f;
10355   Объявляет — const float ScreenWidth = 1920.0f;
10356   Объявляет — const float ScreenHeight = 1080.0f;
10357   Объявляет — const FPerspectiveMatrix ProjMatrix(HalfFOV, ScreenWidth, ScreenHeight, 1.0f);
10358   Объявляет — FBoxSphereBounds Bounds = GetBounds();
10361   Цикл — for (int32 ModelIndex = 0; ModelIndex < NumSourceModels; ++ModelIndex)
10363     Объявляет — FStaticMeshSourceModel& SrcModel = GetSourceModel(ModelIndex);
10365     Если (SrcModel.ScreenSize.Default == 0.0f)
10367       Записывает в SrcModel.ScreenSize.Default значение 1.0f
10368       Записывает в GetRenderData()->ScreenSize[ModelIndex] значение SrcModel.ScreenSize.Default
10370     Иначе
10373       Объявляет — const float ScreenArea = SrcModel.ScreenSize.Default * (ScreenWidth * ScreenHeight);
10374       Объявляет — const float ScreenRadius = FMath::Sqrt(ScreenArea / UE_PI);
10375       Объявляет — const float ScreenDistance = FMath::Max(ScreenWidth / 2.0f * ProjMatrix.M[0][0], ScreenHeight / 2.0f * ProjMatrix.M[1][1]) * Bounds.SphereRadius / ScreenRadius;
10378       Записывает в SrcModel.ScreenSize.Default значение ComputeBoundsScreenSize(FVector::ZeroVector, Bounds.SphereRadius, FVector(0.0f, 0.0f, ScreenDistance), ProjMatrix)
10379       Записывает в GetRenderData()->ScreenSize[ModelIndex] значение SrcModel.ScreenSize.Default
```

<a id="sym-1354139"></a>

## UStaticMesh::GenerateLodsInPackage

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10385 · function

```
void UStaticMesh::GenerateLodsInPackage()
```

AST · строки 10385–10414

```
10387 Объявляет — FFormatNamedArguments Args;
10388 Вызывает Args.Add(TEXT("StaticMeshName"), FText::FromString(GetName()))
10389 Объявляет — FStaticMeshStatusMessageContext StatusContext(FText::Format(NSLOCTEXT("Engine", "SavingStaticMeshLODsStatus", "Saving generated LODs for static mesh {StaticMeshName}..."), Args));
10392 Объявляет — ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
10393 Объявляет — ITargetPlatform* RunningPlatform = TargetPlatformManager.GetRunningTargetPlatform();
10394 Вызывает check(RunningPlatform)
10395 Объявляет — const FStaticMeshLODSettings& LODSettings = RunningPlatform->GetStaticMeshLODSettings();
10398 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>(TEXT("MeshUtilities"));
10399 Если (MeshUtilities.GenerateStaticMeshLODs(this, LODSettings.GetLODGroup(GetLODGroup())))
10402   Вызывает SetLODGroup(NAME_None, false, false)
10403   Объявляет — const auto& NewGroup = LODSettings.GetLODGroup(GetLODGroup());
10404   Цикл — for (int32 Index = 0; Index < GetNumSourceModels(); ++Index)
10406     Записывает в GetSourceModel(Index).ReductionSettings значение NewGroup.GetDefaultSettings(0)
10409   Вызывает Build(true)
10412   Вызывает MarkPackageDirty()
```

<a id="sym-1354140"></a>

## UStaticMesh::AddSocket

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10418 · function

```
void UStaticMesh::AddSocket(UStaticMeshSocket * Socket)
```

Передаёт управление Sockets.AddUnique с аргументами Socket. Сам вызов записан как отдельная инструкция.

AST · строки 10418–10421

```
10420 Вызывает Sockets.AddUnique(Socket)
```

<a id="sym-1354141"></a>

## UStaticMesh::FindSocket

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10423 · function

```
UStaticMeshSocket * UStaticMesh::FindSocket(FName InSocketName) const
```

AST · строки 10423–10439

```
10425 Если (InSocketName == NAME_None)
10427   Возвращает NULL
10430 Цикл — for(int32 i=0; i<Sockets.Num(); i++)
10432   Объявляет — UStaticMeshSocket* Socket = Sockets[i];
10433   Если (Socket && Socket->SocketName == InSocketName)
10435     Возвращает Socket
10438 Возвращает NULL
```

<a id="sym-1354142"></a>

## UStaticMesh::RemoveSocket

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10441 · function

```
void UStaticMesh::RemoveSocket(UStaticMeshSocket * Socket)
```

Передаёт управление Sockets.Remove с аргументами Socket. Сам вызов записан как отдельная инструкция.

AST · строки 10441–10444

```
10443 Вызывает Sockets.Remove(Socket)
```

<a id="sym-1354143"></a>

## UStaticMesh::GetSocketsByTag

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10446 · function

```
TArray<UStaticMeshSocket * > UStaticMesh::GetSocketsByTag(const FString & InSocketTag) const
```

AST · строки 10446–10460

```
10448 Объявляет — TArray<UStaticMeshSocket*> FoundSockets;
10450 Цикл — for (int32 i = 0; i < Sockets.Num(); ++i)
10452   Объявляет — UStaticMeshSocket* Socket = Sockets[i];
10453   Если (Socket && Socket->Tag == InSocketTag)
10455     Вызывает FoundSockets.Add(Socket)
10459 Возвращает FoundSockets
```

<a id="sym-1354144"></a>

## UStaticMesh::GetDefaultMinLOD

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10462 · function

```
int32 UStaticMesh::GetDefaultMinLOD() const
```

AST · строки 10462–10472

```
10464 Если (IsMinLodQualityLevelEnable())
10466   Возвращает GetQualityLevelMinLOD().GetDefault()
10468 Иначе
10470   Возвращает GetMinLOD().GetDefault()
```

<a id="sym-1354145"></a>

## UStaticMesh::GetMinLODIdx

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10474 · function

```
int32 UStaticMesh::GetMinLODIdx(bool bForceLowestLODIdx) const
```

AST с фрагментами · строки 10474–10492

```
10476 Если (IsMinLodQualityLevelEnable())
10478   Объявляет — int32 CurrentMinLodQualityLevel = GMinLodQualityLevel;
10479   Ветка препроцессора — #if PLATFORM_DESKTOP
10480     Объявляет — extern ENGINE_API int32 GUseMobileLODBiasOnDesktopES31;
10481     Если (GUseMobileLODBiasOnDesktopES31 != 0 && GMaxRHIFeatureLevel == ERHIFeatureLevel::ES3_1)
10483       Записывает в CurrentMinLodQualityLevel значение (int32)EPerQualityLevels::Low
10486   Возвращает bForceLowestLODIdx ? GetQualityLevelMinLOD().GetLowestValue() : GetQualityLevelMinLOD().GetValue(CurrentMinLodQualityLevel)
10488 Иначе
10490   Возвращает GetMinLOD().GetValue()
```

<a id="sym-1354146"></a>

## UStaticMesh::SetMinLODIdx

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10494 · function

```
void UStaticMesh::SetMinLODIdx(int32 InMinLOD)
```

AST · строки 10494–10504

```
10496 Если (IsMinLodQualityLevelEnable())
10498   Вызывает SetQualityLevelMinLOD(InMinLOD)
10500 Иначе
10502   Вызывает SetMinLOD(InMinLOD)
```

<a id="sym-1354147"></a>

## UStaticMesh::IsMinLodQualityLevelEnable

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10507 · function

```
bool UStaticMesh::IsMinLodQualityLevelEnable() const
```

AST · строки 10507–10510

```
10509 Возвращает (GEngine && GEngine->UseStaticMeshMinLODPerQualityLevels)
```

<a id="sym-1354148"></a>

## UStaticMesh::OnLodStrippingQualityLevelChanged

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10512 · function

```
void UStaticMesh::OnLodStrippingQualityLevelChanged(IConsoleVariable * Variable)
```

AST · строки 10512–10532

```
10513 Ветка препроцессора — #if WITH_EDITOR || PLATFORM_DESKTOP
10514   Если (GEngine && GEngine->UseStaticMeshMinLODPerQualityLevels)
10516     Объявляет — TArray<UStaticMesh*> StaticMeshes;
10517     Цикл — for (TObjectIterator<UStaticMesh> It; It; ++It)
10519       Объявляет — UStaticMesh* StaticMesh = *It;
10520       Если (StaticMesh && StaticMesh->GetQualityLevelMinLOD().PerQuality.Num() > 0)
10522         Вызывает StaticMeshes.Add(StaticMesh)
10526     Если (StaticMeshes.Num() > 0)
10528       Объявляет — FStaticMeshComponentRecreateRenderStateContext Context(StaticMeshes, false);
```

<a id="sym-1354149"></a>

## UStaticMesh::IsNaniteEnabled

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10536 · function

```
bool UStaticMesh::IsNaniteEnabled() const
```

AST · строки 10536–10539

```
10538 Возвращает GetNaniteSettings().bEnabled || IsNaniteForceEnabled()
```

<a id="sym-1354150"></a>

## UStaticMesh::IsNaniteForceEnabled

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10541 · function

```
bool UStaticMesh::IsNaniteForceEnabled() const
```

AST · строки 10541–10545

```
10543 Объявляет — static const bool bForceEnabled = !!CVarForceEnableNaniteMeshes.GetValueOnAnyThread();
10544 Возвращает bForceEnabled
```

<a id="sym-1354151"></a>

## UStaticMesh::IsNaniteAssembly

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10547 · function

```
bool UStaticMesh::IsNaniteAssembly() const
```

AST · строки 10547–10550

```
10549 Возвращает IsNaniteEnabled() && GetNaniteSettings().NaniteAssemblyData.IsValid()
```

<a id="sym-1354152"></a>

## UStaticMesh::RecacheNaniteAssemblyReferences

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10552 · function

```
void UStaticMesh::RecacheNaniteAssemblyReferences(bool bWaitForAsyncCompile)
```

AST · строки 10552–10599

```
10554 Если (AssemblyReferenceCache.Num() > 0)
10556   Вызывает ClearCachedNaniteAssemblyReferences()
10559 Если (!IsNaniteAssembly())
10561   Завершает вызов без значения
10564 Вызывает check(IsInGameThread())
10570 Вызывает AssemblyReferenceCache.Reserve(GetNaniteSettings().NaniteAssemblyData.Parts.Num())
10571 Перебор — for (const FNaniteAssemblyPart& PartData : GetNaniteSettings().NaniteAssemblyData.Parts)
10573   Объявляет — FCookLoadScope Scope(ECookLoadType::EditorOnly);
10574   Объявляет — UStaticMesh* Ref = (UStaticMesh*)StaticLoadAsset(UStaticMesh::StaticClass(), PartData.MeshObjectPath.GetAssetPath());
10575   Если (Ref == nullptr)
10577     Вызывает UE_LOGF( LogStaticMesh, Warning, "Failed to load static mesh %ls when precaching Nanite Assembly references for %ls.", *PartData.MeshObjectPath.GetAssetPathString(), *GetPathName() )
10583   Вызывает AssemblyReferenceCache.Add(Ref)
10586 Перебор — for (UStaticMesh* Ref : AssemblyReferenceCache)
10588   Если (Ref)
10590     Если (bWaitForAsyncCompile)
10592       Вызывает Ref->WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::All)
10594     Ветка препроцессора — #if WITH_EDITOR
10595       Вызывает Ref->OnPostMeshBuild().AddUObject(this, &UStaticMesh::OnNaniteAssemblyReferenceBuilt)
```

<a id="sym-1354153"></a>

## UStaticMesh::HasCachedNaniteAssemblyReferences

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10601 · function

```
bool UStaticMesh::HasCachedNaniteAssemblyReferences() const
```

AST · строки 10601–10604

```
10603 Возвращает !IsNaniteAssembly() || AssemblyReferenceCache.Num() == GetNaniteSettings().NaniteAssemblyData.Parts.Num()
```

<a id="sym-1354154"></a>

## UStaticMesh::GetCachedNaniteAssemblyReferences

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10606 · function

```
const TArray<TObjectPtr<UStaticMesh>> & UStaticMesh::GetCachedNaniteAssemblyReferences() const
```

Границы Ctags · строки 10606–10609

```
10608 Возвращает AssemblyReferenceCache
```

<a id="sym-1354155"></a>

## UStaticMesh::ClearCachedNaniteAssemblyReferences

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10611 · function

```
void UStaticMesh::ClearCachedNaniteAssemblyReferences()
```

AST · строки 10611–10625

```
10613 Вызывает check(IsInGameThread())
10615 Ветка препроцессора — #if WITH_EDITOR
10616   Перебор — for (UStaticMesh* Ref : AssemblyReferenceCache)
10618     Если (Ref)
10620       Вызывает Ref->OnPostMeshBuild().RemoveAll(this)
10624 Вызывает AssemblyReferenceCache.Empty()
```

<a id="sym-1354156"></a>

## UStaticMesh::OnNaniteAssemblyReferenceBuilt

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10631 · function

```
void UStaticMesh::OnNaniteAssemblyReferenceBuilt(UStaticMesh * Reference)
```

AST · строки 10631–10650

```
10633 Если (!IsCompiling())
10636   Объявляет — const ITargetPlatform* TargetPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
10637   Объявляет — const FStaticMeshLODGroup& PlatformLODGroup = TargetPlatform->GetStaticMeshLODSettings().GetLODGroup(GetLODGroup());
10638   Объявляет — FString CurrentDDCKey = UE::Private::StaticMesh::BuildStaticMeshDerivedDataKey(TargetPlatform, this, PlatformLODGroup);
10639   Объявляет — FStaticMeshRenderData* PlatformRenderData = GetRenderData();
10640   Цикл с условием — while (PlatformRenderData && PlatformRenderData->DerivedDataKey != CurrentDDCKey)
10642     Записывает в PlatformRenderData значение PlatformRenderData->NextCachedRenderData.Get()
10645   Если (PlatformRenderData == nullptr)
10647     Вызывает Build()
```

<a id="sym-1354157"></a>

## UStaticMesh::UpdateStaticMaterialsInfoCache

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10654 · function

```
void UStaticMesh::UpdateStaticMaterialsInfoCache(const TArray<FStaticMaterial> & InMaterials)
```

AST · строки 10654–10664

```
10656 Объявляет — FScopeLock Lock(&MaterialsInfoCriticalSection);
10657 Вызывает StaticMaterialsInfoCache.Reset()
10658 Цикл — for (int32 Index = 0; Index < InMaterials.Num(); Index++)
10660   Объявляет — FName MaterialSlotName = InMaterials[Index].MaterialSlotName;
10661   Объявляет — FString MaterialObjectPath = InMaterials[Index].MaterialInterface ? InMaterials[Index].MaterialInterface->GetPathName() : FString();
10662   Вызывает StaticMaterialsInfoCache.Add(FStaticMaterialMinimalInfo(MaterialSlotName, MaterialObjectPath))
```

<a id="sym-1354158"></a>

## UStaticMesh::ExportStaticMaterialsInfo

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10668 · function

```
const FString UStaticMesh::ExportStaticMaterialsInfo() const
```

AST · строки 10668–10680

```
10670 Объявляет — FScopeLock Lock(&MaterialsInfoCriticalSection);
10671 Объявляет — FString OutText;
10672 Перебор — for (const FStaticMaterialMinimalInfo& Slot : StaticMaterialsInfoCache)
10674   Обновляет OutText операцией += с Slot.MaterialSlotName.ToString()
10675   Обновляет OutText операцией += с MATERIAL_SLOT_PAIR_DELIMITER
10676   Обновляет OutText операцией += с FString::Printf(TEXT("\'%s\'"), *Slot.MaterialObjectPath)
10677   Обновляет OutText операцией += с MATERIAL_SLOT_DELIMITER
10679 Возвращает OutText
```

<a id="sym-1354159"></a>

## UStaticMesh::ImportStaticMaterialsInfo

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10682 · function

```
const TArray<FStaticMaterialMinimalInfo> UStaticMesh::ImportStaticMaterialsInfo(const FString & InData)
```

AST · строки 10682–10704

```
10684 Объявляет — TArray<FStaticMaterialMinimalInfo> OutArray;
10685 Если (!InData.IsEmpty())
10687   Объявляет — TArray<FString> Slot;
10688   Объявляет — const int32 NumPairs = InData.ParseIntoArray(Slot, MATERIAL_SLOT_DELIMITER, true);
10689   Цикл — for (int32 Index = 0; Index < NumPairs; Index++)
10691     Объявляет — TArray<FString> Pair;
10692     Объявляет — int32 NumEntries = Slot[Index].ParseIntoArray(Pair, MATERIAL_SLOT_PAIR_DELIMITER, true);
10693     Если (NumEntries == 2)
10696       Вызывает Pair[1].RemoveFromStart(TEXT("\'"))
10697       Вызывает Pair[1].RemoveFromEnd(TEXT("\'"))
10699       Вызывает OutArray.Add(FStaticMaterialMinimalInfo(FName(Pair[0]), Pair[1]))
10703 Возвращает OutArray
```

<a id="sym-1354160"></a>

## UStaticMesh::CanMeshPaintTextureColors

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10706 · function

```
bool UStaticMesh::CanMeshPaintTextureColors() const
```

AST · строки 10706–10713

```
10708 Если (StaticMeshPaintSupport == EStaticMeshPaintSupport::Default)
10710   Возвращает CVarStaticMeshDefaultMeshPaintTextureSupport.GetValueOnGameThread()
10712 Возвращает StaticMeshPaintSupport != EStaticMeshPaintSupport::Disabled
```

<a id="sym-1354161"></a>

## UStaticMeshSocket::UStaticMeshSocket

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10719 · function

```
UStaticMeshSocket::UStaticMeshSocket(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10719–10726

```
10720 Инициализирует — : Super(ObjectInitializer)
10722 Записывает в RelativeScale значение FVector(1.0f, 1.0f, 1.0f)
10723 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10724   Записывает в bSocketCreatedAtImport значение false
```

<a id="sym-1354162"></a>

## UStaticMeshSocket::GetSocketMatrix

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10729 · function

```
bool UStaticMeshSocket::GetSocketMatrix(FMatrix & OutMatrix,UStaticMeshComponent const * MeshComp) const
```

AST · строки 10729–10734

```
10731 Вызывает check( MeshComp )
10732 Записывает в OutMatrix значение FScaleRotationTranslationMatrix( RelativeScale, RelativeRotation, RelativeLocation ) * MeshComp->GetComponentTransform().ToMatrixWithScale()
10733 Возвращает true
```

<a id="sym-1354163"></a>

## UStaticMeshSocket::GetSocketTransform

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10736 · function

```
bool UStaticMeshSocket::GetSocketTransform(FTransform & OutTransform,class UStaticMeshComponent const * MeshComp) const
```

AST · строки 10736–10741

```
10738 Вызывает check( MeshComp )
10739 Записывает в OutTransform значение FTransform(RelativeRotation, RelativeLocation, RelativeScale) * MeshComp->GetComponentTransform()
10740 Возвращает true
```

<a id="sym-1354164"></a>

## UStaticMeshSocket::AttachActor

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10743 · function

```
bool UStaticMeshSocket::AttachActor(AActor * Actor,UStaticMeshComponent * MeshComp) const
```

AST · строки 10743–10771

```
10745 Объявляет — bool bAttached = false;
10748 Если (Actor != MeshComp->GetOwner() && Actor->GetRootComponent())
10750   Объявляет — FMatrix SocketTM;
10751   Если ( GetSocketMatrix( SocketTM, MeshComp ) )
10753     Вызывает Actor->Modify()
10755     Вызывает Actor->SetActorLocation(SocketTM.GetOrigin(), false)
10756     Вызывает Actor->SetActorRotation(SocketTM.Rotator())
10757     Вызывает Actor->GetRootComponent()->AttachToComponent(MeshComp, FAttachmentTransformRules::SnapToTargetNotIncludingScale, SocketName)
10759     Ветка препроцессора — #if WITH_EDITOR
10760       Если (GIsEditor)
10762         Вызывает Actor->PreEditChange(NULL)
10763         Вызывает Actor->PostEditChange()
10767     Записывает в bAttached значение true
10770 Возвращает bAttached
```

<a id="sym-1354165"></a>

## UStaticMeshSocket::PostEditChangeProperty

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10774 · function

```
void UStaticMeshSocket::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 10774–10782

```
10776 Вызывает Super::PostEditChangeProperty( PropertyChangedEvent )
10778 Если ( PropertyChangedEvent.Property )
10780   Вызывает ChangedEvent.Broadcast( this, PropertyChangedEvent.MemberProperty )
```

<a id="sym-1354166"></a>

## UStaticMeshSocket::Serialize

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10785 · function

```
void UStaticMeshSocket::Serialize(FArchive & Ar)
```

AST · строки 10785–10797

```
10787 Вызывает Super::Serialize(Ar)
10789 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
10791 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::MeshSocketScaleUtilization)
10795   Записывает в RelativeScale значение FVector(1.0f, 1.0f, 1.0f)
```

<a id="sym-1354167"></a>

## FStaticMeshCompilationContext::FStaticMeshCompilationContext

Source/Runtime/Engine/Private/StaticMesh.cpp, строка 10799 · function

```
FStaticMeshCompilationContext::FStaticMeshCompilationContext()
```

AST · строки 10799–10804

```
10803 Записывает в bIsEditorLoadingPackage значение UE::GetIsEditorLoadingPackage()
```

<a id="sym-1354168"></a>

## AStaticMeshActor::AStaticMeshActor

Source/Runtime/Engine/Private/StaticMeshActor.cpp, строка 27 · function

```
AStaticMeshActor::AStaticMeshActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–42

```
28 Инициализирует — : Super(ObjectInitializer)
30 Вызывает SetCanBeDamaged(false)
32 Записывает в StaticMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(StaticMeshComponentName)
33 Вызывает StaticMeshComponent->SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
34 Записывает в StaticMeshComponent->Mobility значение EComponentMobility::Static
35 Вызывает StaticMeshComponent->SetGenerateOverlapEvents(false)
36 Записывает в StaticMeshComponent->bUseDefaultCollision значение true
38 Записывает в RootComponent значение StaticMeshComponent
41 Записывает в bCanBeInCluster значение (GetClass() == AStaticMeshActor::StaticClass())
```

<a id="sym-1354169"></a>

## AStaticMeshActor::PostInitializeComponents

Source/Runtime/Engine/Private/StaticMeshActor.cpp, строка 44 · function

```
void AStaticMeshActor::PostInitializeComponents()
```

AST · строки 44–61

```
46 Вызывает Super::PostInitializeComponents()
53 Если (GetLocalRole() == ROLE_Authority && bStaticMeshReplicateMovement)
55   Записывает в bReplicates значение false
56   Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
57   Вызывает SetReplicates(true)
60 Вызывает SetPhysicsReplicationMode(StaticMeshPhysicsReplicationMode)
```

<a id="sym-1354170"></a>

## AStaticMeshActor::GetDetailedInfoInternal

Source/Runtime/Engine/Private/StaticMeshActor.cpp, строка 63 · function

```
FString AStaticMeshActor::GetDetailedInfoInternal() const
```

AST · строки 63–66

```
65 Возвращает StaticMeshComponent ? StaticMeshComponent->GetDetailedInfoInternal() : TEXT("No_StaticMeshComponent")
```

<a id="sym-1354171"></a>

## AStaticMeshActor::SetMobility

Source/Runtime/Engine/Private/StaticMeshActor.cpp, строка 68 · function

```
void AStaticMeshActor::SetMobility(EComponentMobility::Type InMobility)
```

AST · строки 68–74

```
70 Если (StaticMeshComponent)
72   Вызывает StaticMeshComponent->SetMobility(InMobility)
```

<a id="sym-1354172"></a>

## AStaticMeshActor::Serialize

Source/Runtime/Engine/Private/StaticMeshActor.cpp, строка 76 · function

```
void AStaticMeshActor::Serialize(FArchive & Ar)
```

AST · строки 76–82

```
78 Вызывает Super::Serialize(Ar)
79 Ветка препроцессора — #if WITH_EDITOR
80   Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
```

<a id="sym-1354173"></a>

## AStaticMeshActor::LoadedFromAnotherClass

Source/Runtime/Engine/Private/StaticMeshActor.cpp, строка 86 · function

```
void AStaticMeshActor::LoadedFromAnotherClass(const FName & OldClassName)
```

AST · строки 86–112

```
88 Вызывает Super::LoadedFromAnotherClass(OldClassName)
90 Если (GetLinkerUEVersion() < VER_UE4_REMOVE_STATICMESH_MOBILITY_CLASSES)
92   Объявляет — static FName InterpActor_NAME("InterpActor");
93   Объявляет — static FName PhysicsActor_NAME("PhysicsActor");
95   Если (OldClassName == InterpActor_NAME)
97     Записывает в StaticMeshComponent->Mobility значение EComponentMobility::Movable
98     Вызывает StaticMeshComponent->SetCollisionProfileName(UCollisionProfile::BlockAllDynamic_ProfileName)
100   Иначе
100     Если (OldClassName == PhysicsActor_NAME)
102       Записывает в StaticMeshComponent->Mobility значение EComponentMobility::Movable
103       Вызывает StaticMeshComponent->SetCollisionProfileName(UCollisionProfile::PhysicsActor_ProfileName)
104       Записывает в StaticMeshComponent->BodyInstance.bSimulatePhysics значение true
106       Вызывает SetCanBeDamaged(true)
107       Вызывает SetReplicatingMovement(true)
108       Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
109       Записывает в bReplicates значение true
```

<a id="sym-1354174"></a>

## AStaticMeshActor::PostEditChangeChainProperty

Source/Runtime/Engine/Private/StaticMeshActor.cpp, строка 115 · function

```
void AStaticMeshActor::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 115–136

```
117 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
119 Если (PropertyChangedEvent.Property != nullptr)
122   Если (PropertyChangedEvent.Property->GetFName() == FName("bStaticMeshReplicateMovement"))
124     Вызывает SetReplicatingMovement(bStaticMeshReplicateMovement)
125     Вызывает SetReplicates(IsReplicatingMovement())
130 Объявляет — const FName TailPropName = PropertyChangedEvent.PropertyChain.GetTail()->GetValue()->GetFName();
131 Объявляет — static FName SimulatePhysics_NAME("bSimulatePhysics");
132 Если (TailPropName == SimulatePhysics_NAME)
134   Вызывает SetCanBeDamaged(StaticMeshComponent->BodyInstance.bSimulatePhysics)
```

<a id="sym-1354175"></a>

## AStaticMeshActor::GetReferencedContentObjects

Source/Runtime/Engine/Private/StaticMeshActor.cpp, строка 139 · function

```
bool AStaticMeshActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 139–148

```
141 Вызывает Super::GetReferencedContentObjects(Objects)
143 Если (StaticMeshComponent && StaticMeshComponent->GetStaticMesh())
145   Вызывает Objects.Add(StaticMeshComponent->GetStaticMesh())
147 Возвращает true
```

<a id="sym-1354176"></a>

## AStaticMeshActor::PostLoad

Source/Runtime/Engine/Private/StaticMeshActor.cpp, строка 150 · function

```
void AStaticMeshActor::PostLoad()
```

AST · строки 150–166

```
152 Вызывает Super::PostLoad()
154 Если (StaticMeshComponent && GetLinkerCustomVersion(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::UseBodySetupCollisionProfile)
157   Если (UBodySetup* BodySetup = StaticMeshComponent->GetBodySetup())
159     Если (BodySetup->DefaultInstance.GetCollisionProfileName() != StaticMeshComponent->GetCollisionProfileName())
161       Записывает в StaticMeshComponent->bUseDefaultCollision значение false
```

<a id="sym-1354177"></a>

## AStaticMeshActor::CheckForErrors

Source/Runtime/Engine/Private/StaticMeshActor.cpp, строка 168 · function

```
void AStaticMeshActor::CheckForErrors()
```

AST · строки 168–245

```
170 Вызывает Super::CheckForErrors()
172 Объявляет — FMessageLog MapCheck("MapCheck");
174 Если ( !StaticMeshComponent )
176   Объявляет — FFormatNamedArguments Arguments;
177   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
178   Вызывает MapCheck.Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_StaticMeshComponent", "Static mesh actor {ActorName} has NULL StaticMeshComponent property - please delete" ), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::StaticMeshComponent))
183 Иначе
183   Если ( StaticMeshComponent->GetStaticMesh() != nullptr )
185     Объявляет — FCollisionQueryParams SphereParams(SCENE_QUERY_STAT(CheckForErrors), false, this);
187     Объявляет — TArray<FOverlapResult> Overlaps;
188     Вызывает GetWorld()->OverlapMultiByChannel(Overlaps, GetActorLocation(), FQuat::Identity, ECC_Pawn, FCollisionShape::MakeSphere(1.f), SphereParams)
190     Перебор — for ( const FOverlapResult& Overlap : Overlaps )
192       Если (Overlap.OverlapObjectHandle.IsValid() && Overlap.OverlapObjectHandle != this && Overlap.OverlapObjectHandle.DoesRepresentClass(AStaticMeshActor::StaticClass()) && (Overlap.OverlapObjectHandle.GetLocation() - GetActorLocation()).IsNearlyZero() && (Overlap.OverlapObjectHandle.GetRotation() == GetActorRotation()))
196         Объявляет — AStaticMeshActor* A = Overlap.OverlapObjectHandle.FetchActor<AStaticMeshActor>();
197         Вызывает check(A)
199         Если (A->StaticMeshComponent && (A->StaticMeshComponent->GetStaticMesh() == StaticMeshComponent->GetStaticMesh()) && (A->StaticMeshComponent->GetRelativeScale3D() == StaticMeshComponent->GetRelativeScale3D()))
201           Объявляет — FFormatNamedArguments Arguments;
202           Вызывает Arguments.Add(TEXT("ActorName0"), FText::FromString(GetName()))
203           Вызывает Arguments.Add(TEXT("ActorName1"), FText::FromString(A->GetName()))
204           Вызывает MapCheck.Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_SameLocation", "{ActorName0} is in the same location as {ActorName1}"), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::SameLocation))
214     Объявляет — int32 NumLODs = StaticMeshComponent->GetStaticMesh()->GetNumLODs();
215     Цикл — for( int32 CurLODIndex = 0; CurLODIndex < NumLODs; ++CurLODIndex )
218       Объявляет — const FStaticMeshLODResources& LODRenderData = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[ CurLODIndex ];
222       Если ( StaticMeshComponent->LODData.Num() > CurLODIndex )
224         Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = StaticMeshComponent->LODData[ CurLODIndex ];
226         Если ( ComponentLODInfo.OverrideVertexColors && ComponentLODInfo.OverrideVertexColors->GetNumVertices() != LODRenderData.GetNumVertices() )
229           Объявляет — FFormatNamedArguments Arguments;
230           Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
231           Вызывает Arguments.Add(TEXT("LODIndex"), CurLODIndex)
232           Вызывает Arguments.Add(TEXT("StaticMeshName"), FText::FromString(StaticMeshComponent->GetStaticMesh()->GetName()))
236           Вызывает MapCheck.Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format( LOCTEXT("MapCheck_Message_VertexColorsNotMatchOriginalMesh", "{ActorName} (LOD {LODIndex}) has hand-painted vertex colors that no longer match the original StaticMesh ({StaticMeshName})" ), Arguments ) )) ->AddToken(FMapErrorToken::Create(FMapErrors::VertexColorsNotMatchOriginalMesh))
```

<a id="sym-1354178"></a>

## HasBadNTB

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 40 · function

```
bool HasBadNTB(UStaticMesh * Mesh,bool & bZeroNormals,bool & bZeroTangents,bool & bZeroBinormals)
```

AST · строки 40–79

```
42 Записывает в bZeroTangents значение false
43 Записывает в bZeroNormals значение false
44 Записывает в bZeroBinormals значение false
45 Объявляет — bool bBadTangents = false;
46 Если (Mesh && Mesh->GetRenderData())
48   Объявляет — int32 NumLODs = Mesh->GetNumLODs();
49   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
51     Объявляет — FStaticMeshLODResources& LOD = Mesh->GetRenderData()->LODResources[LODIndex];
52     Объявляет — int32 NumVerts = LOD.VertexBuffers.PositionVertexBuffer.GetNumVertices();
53     Цикл — for (int32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
55       Объявляет — const FVector3f TangentX = LOD.VertexBuffers.StaticMeshVertexBuffer.VertexTangentX(VertIndex);
56       Объявляет — const FVector3f TangentY = LOD.VertexBuffers.StaticMeshVertexBuffer.VertexTangentY(VertIndex);
57       Объявляет — const FVector3f TangentZ = LOD.VertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(VertIndex);
59       Если (TangentX.IsNearlyZero(UE_KINDA_SMALL_NUMBER))
61         Записывает в bZeroTangents значение true
63       Если (TangentY.IsNearlyZero(UE_KINDA_SMALL_NUMBER))
65         Записывает в bZeroBinormals значение true
67       Если (TangentZ.IsNearlyZero(UE_KINDA_SMALL_NUMBER))
69         Записывает в bZeroNormals значение true
71       Если ((TangentX - TangentZ).IsNearlyZero(1.0f / 255.0f))
73         Записывает в bBadTangents значение true
78 Возвращает bBadTangents
```

<a id="sym-1354179"></a>

## UStaticMesh::CanBuild

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 81 · function

```
bool UStaticMesh::CanBuild() const
```

AST · строки 81–110

```
83 Если (IsTemplate())
85   Возвращает false
88 Если (GetNumSourceModels() <= 0)
90   Вызывает UE_LOGF(LogStaticMesh, Warning, "Static mesh has no source models: %ls", *GetPathName())
91   Возвращает false
94 Если (GetNumSourceModels() > MAX_STATIC_MESH_LODS)
96   Вызывает UE_LOGF(LogStaticMesh, Warning, "Cannot build LOD %d.  The maximum allowed is %d.  Skipping.", GetNumSourceModels(), MAX_STATIC_MESH_LODS)
97   Возвращает false
101 Если (FApp::IsGame())
103   Если (!IsMeshDescriptionValid(0))
105     Возвращает false
109 Возвращает true
```

<a id="sym-1354180"></a>

## UStaticMesh::Build

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 120 · function

```
void UStaticMesh::Build(const FBuildParameters & BuildParameters)
```

AST · строки 120–135

```
122 Ветка препроцессора — #if WITH_EDITOR
123   Объявляет — FFormatNamedArguments Args;
124   Вызывает Args.Add(TEXT("Path"), FText::FromString(GetPathName()))
125   Объявляет — const FText StatusUpdate = FText::Format(LOCTEXT("BeginStaticMeshBuildingTask", "({Path}) Building"), Args);
126   Объявляет — FScopedSlowTask StaticMeshBuildingSlowTask(1, StatusUpdate);
127   Если (!BuildParameters.bInSilent)
129     Вызывает StaticMeshBuildingSlowTask.MakeDialogDelayed(1.0f)
131   Вызывает StaticMeshBuildingSlowTask.EnterProgressFrame(1)
134 Вызывает BatchBuild({ this }, BuildParameters, nullptr)
```

<a id="sym-1354181"></a>

## UStaticMesh::BatchBuild

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 137 · function

```
void UStaticMesh::BatchBuild(const TArray<UStaticMesh * > & InStaticMeshes,const FBuildParameters & BuildParameters,TFunction<bool (UStaticMesh *)> InProgressCallback)
```

AST · строки 137–383

```
139 Ветка препроцессора — #if WITH_EDITOR
140   Вызывает check(IsInGameThread())
141   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::BatchBuild)
143   Объявляет — FObjectCacheContextScope ObjectCacheScope;
145   Объявляет — TSet<UStaticMesh*> StaticMeshesToProcess;
146   Вызывает StaticMeshesToProcess.Reserve(InStaticMeshes.Num())
148   Объявляет — bool bIsFinishCompilationRequired = false;
149   Перебор — for (UStaticMesh* StaticMesh : InStaticMeshes)
151     Если (StaticMesh && StaticMesh->CanBuild())
153       Обновляет bIsFinishCompilationRequired операцией |= с StaticMesh->IsCompiling()
154       Вызывает StaticMeshesToProcess.Add(StaticMesh)
158   Если (StaticMeshesToProcess.Num())
160     Если (bIsFinishCompilationRequired)
162       Вызывает FStaticMeshCompilingManager::Get().FinishCompilation(StaticMeshesToProcess.Array())
166     Объявляет — ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
167     Объявляет — ITargetPlatform* RunningPlatform = TargetPlatformManager.GetRunningTargetPlatform();
168     Вызывает check(RunningPlatform)
171     Вызывает FModuleManager::Get().LoadModuleChecked<IMeshUtilities>(TEXT("MeshUtilities"))
172     Вызывает FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>(TEXT("MeshReductionInterface"))
173     Вызывает IMeshBuilderModule::GetForRunningPlatform()
174     Перебор — for (const ITargetPlatform* TargetPlatform : TargetPlatformManager.GetActiveTargetPlatforms())
176       Вызывает IMeshBuilderModule::GetForPlatform(TargetPlatform)
179     Если (GDistanceFieldAsyncQueue)
181       Вызывает GDistanceFieldAsyncQueue->CancelBuilds(StaticMeshesToProcess)
184     Если (GCardRepresentationAsyncQueue)
186       Вызывает GCardRepresentationAsyncQueue->CancelBuilds(StaticMeshesToProcess)
189     Объявляет — TMap<UStaticMesh*, TArray<IStaticMeshComponent*>> StaticMeshComponents;
190     Вызывает StaticMeshComponents.Reserve(InStaticMeshes.Num())
192     Объявляет — TSet<FSceneInterface*> Scenes;
194     Перебор — for (UStaticMesh* StaticMesh : InStaticMeshes)
196       Если (StaticMesh)
198         Вызывает StaticMeshComponents.Add(StaticMesh)
200         Перебор — for (IStaticMeshComponent* Component : ObjectCacheScope.GetContext().GetStaticMeshComponents(StaticMesh))
202           Вызывает Component->PreStaticMeshCompilation()
204           Объявляет — IPrimitiveComponent* PrimitiveComponent = Component->GetPrimitiveComponentInterface();
207           Если (PrimitiveComponent->IsRenderStateCreated())
209             Вызывает PrimitiveComponent->DestroyRenderState()
210             Вызывает Scenes.Add(PrimitiveComponent->GetScene())
213           Если (PrimitiveComponent->IsRegistered())
215             Вызывает StaticMeshComponents[StaticMesh].Add(Component)
222     Если (Scenes.Num())
224       Вызывает UpdateAllPrimitiveSceneInfosForScenes(MoveTemp(Scenes))
228       Вызывает FlushRenderingCommands()
231     Объявляет — auto FinalizeStaticMesh = [&Scenes, &StaticMeshComponents](UStaticMesh* StaticMesh) { if (TArray<IStaticMeshComponent*>* MeshComponents = StaticMeshComponents.Find(StaticMesh)) { for (IStaticMeshComponent* Component : *MeshComponents) { IPrimitiveComponent* PrimitiveComponent = Component->GetPrimitiveComponentInterface(); if (PrimitiveComponent->IsRegistered() && !PrimitiveComponent->IsRenderStateCreated() && PrimitiveComponent->ShouldCreateRenderState()) { PrimitiveComponent->CreateRenderState(nullptr); Scenes.Add(PrimitiveComponent->GetScene()); } } } };
249     Объявляет — auto LaunchAsyncBuild = [BuildParameters](UStaticMesh* StaticMesh) { // Only launch async compile if errors are not required if (BuildParameters.OutErrors == nullptr && FStaticMeshCompilingManager::Get().IsAsyncCompilationAllowed(StaticMesh)) { const int64 BuildRequiredMemory = StaticMesh->GetBuildRequiredMemoryEstimate(); TUniquePtr<FStaticMeshBuildContext> Context = MakeUnique<FStaticMeshBuildContext>(BuildParameters); StaticMesh->BeginBuildInternal(Context.Get()); FQueuedThreadPool* StaticMeshThreadPool = FStaticMeshCompilingManager::Get().GetThreadPool(); EQueuedWorkPriority BasePriority = FStaticMeshCompilingManager::Get().GetBasePriority(StaticMesh); check(StaticMesh->AsyncTask == nullptr); StaticMesh->AsyncTask = MakeUnique<FStaticMeshAsyncBuildTask>(StaticMesh, MoveTemp(Context)); if (!StaticMesh->HasAnyDependenciesCompiling()) { StaticMesh->AsyncTask->StartBackgroundTask(StaticMeshThreadPool, BasePriority, EQueuedWorkFlags::DoNotRunInsideBusyWait, BuildRequiredMemory, TEXT("StaticMesh")); } if (StaticMesh->IsNaniteAssembly()) { // This static mesh has other static mesh dependencies that the compiler must keep track of FStaticMeshCompilingManager::Get().AddStaticMeshesWithDependencies({ StaticMesh }); } else { FStaticMeshCompilingManager::Get().AddStaticMeshes({ StaticMesh }); } return true; } return false; };
283     Если (StaticMeshesToProcess.Num() > 1 && CVarStaticMeshDisableThreadedBuild.GetValueOnAnyThread() == 0)
285       Объявляет — FCriticalSection OutErrorsLock;
287       Операция — struct FStaticMeshTask { UStaticMesh* StaticMesh; TFuture<bool> Future; FStaticMeshTask(UStaticMesh* InStaticMesh, TFuture<bool>&& InFuture) : StaticMesh(InStaticMesh) , Future(MoveTemp(InFuture)) { } }
300       Объявляет — TArray<FStaticMeshTask> AsyncTasks;
301       Вызывает AsyncTasks.Reserve(StaticMeshesToProcess.Num())
302       Объявляет — std::atomic<bool> bCancelled(false);
304       Перебор — for (UStaticMesh* StaticMesh : StaticMeshesToProcess)
307         Объявляет — const bool bAsyncBuildSucceeded = LaunchAsyncBuild(StaticMesh);
308         Если (!bAsyncBuildSucceeded)
310           Вызывает StaticMesh->BeginBuildInternal()
312           Вызывает AsyncTasks.Emplace( StaticMesh, Async( EAsyncExecution::LargeThreadPool, [StaticMesh, BuildParameters, &OutErrorsLock, &bCancelled]() { if (bCancelled.load(std::memory_order_relaxed)) { return false; } TArray<FText> Errors; const bool bHasRenderDataChanged = StaticMesh->ExecuteBuildInternal(BuildParameters); if (BuildParameters.OutErrors) { FScopeLock ScopeLock(&OutErrorsLock); BuildParameters.OutErrors->Append(Errors); } return bHasRenderDataChanged; } ) )
338       Перебор — for (FStaticMeshTask& Task : AsyncTasks)
340         Если (InProgressCallback && !InProgressCallback(Task.StaticMesh))
342           Записывает в bCancelled значение true
346         Объявляет — const bool bHasRenderDataChanged = Task.Future.Get();
348         Вызывает Task.StaticMesh->FinishBuildInternal(StaticMeshComponents.FindChecked(Task.StaticMesh), bHasRenderDataChanged)
349         Вызывает FinalizeStaticMesh(Task.StaticMesh)
352     Иначе
354       Перебор — for (UStaticMesh* StaticMesh : StaticMeshesToProcess)
357         Объявляет — const bool bAsyncBuildSucceeded = LaunchAsyncBuild(StaticMesh);
358         Если (!bAsyncBuildSucceeded)
360           Если (InProgressCallback && !InProgressCallback(StaticMesh))
362             Выходит из ближайшего цикла или switch — break;
365           Вызывает StaticMesh->BeginBuildInternal()
367           Объявляет — const bool bHasRenderDataChanged = StaticMesh->ExecuteBuildInternal(BuildParameters);
369           Вызывает StaticMesh->FinishBuildInternal(StaticMeshComponents.FindChecked(StaticMesh), bHasRenderDataChanged)
370           Вызывает FinalizeStaticMesh(StaticMesh)
375     Если (Scenes.Num())
377       Вызывает UpdateAllPrimitiveSceneInfosForScenes(MoveTemp(Scenes))
380   Ветка препроцессора — #else
381     Вызывает UE_LOGF(LogStaticMesh, Fatal, "UStaticMesh::Build should not be called on non-editor builds.")
```

<a id="sym-1354182"></a>

## UStaticMesh::BatchBuild::__anon48e3d21d0102

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 233 · function

```
UStaticMesh::BatchBuild::__anon48e3d21d0102(UStaticMesh* StaticMesh)
```

Лямбда AST · строки 233–247

```
232 Захват лямбды — [&Scenes, &StaticMeshComponents]
234 Если (TArray<IStaticMeshComponent*>* MeshComponents = StaticMeshComponents.Find(StaticMesh))
236   Перебор — for (IStaticMeshComponent* Component : *MeshComponents)
238     Объявляет — IPrimitiveComponent* PrimitiveComponent = Component->GetPrimitiveComponentInterface();
240     Если (PrimitiveComponent->IsRegistered() && !PrimitiveComponent->IsRenderStateCreated() && PrimitiveComponent->ShouldCreateRenderState())
242       Вызывает PrimitiveComponent->CreateRenderState(nullptr)
243       Вызывает Scenes.Add(PrimitiveComponent->GetScene())
```

<a id="sym-1354183"></a>

## UStaticMesh::BatchBuild::__anon48e3d21d0202

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 251 · function

```
UStaticMesh::BatchBuild::__anon48e3d21d0202(UStaticMesh* StaticMesh)
```

Лямбда AST · строки 251–281

```
250 Захват лямбды — [BuildParameters]
253 Если (BuildParameters.OutErrors == nullptr && FStaticMeshCompilingManager::Get().IsAsyncCompilationAllowed(StaticMesh))
255   Объявляет — const int64 BuildRequiredMemory = StaticMesh->GetBuildRequiredMemoryEstimate();
256   Объявляет — TUniquePtr<FStaticMeshBuildContext> Context = MakeUnique<FStaticMeshBuildContext>(BuildParameters);
257   Вызывает StaticMesh->BeginBuildInternal(Context.Get())
259   Объявляет — FQueuedThreadPool* StaticMeshThreadPool = FStaticMeshCompilingManager::Get().GetThreadPool();
260   Объявляет — EQueuedWorkPriority BasePriority = FStaticMeshCompilingManager::Get().GetBasePriority(StaticMesh);
261   Вызывает check(StaticMesh->AsyncTask == nullptr)
262   Записывает в StaticMesh->AsyncTask значение MakeUnique<FStaticMeshAsyncBuildTask>(StaticMesh, MoveTemp(Context))
263   Если (!StaticMesh->HasAnyDependenciesCompiling())
265     Вызывает StaticMesh->AsyncTask->StartBackgroundTask(StaticMeshThreadPool, BasePriority, EQueuedWorkFlags::DoNotRunInsideBusyWait, BuildRequiredMemory, TEXT("StaticMesh"))
268   Если (StaticMesh->IsNaniteAssembly())
271     Вызывает FStaticMeshCompilingManager::Get().AddStaticMeshesWithDependencies({ StaticMesh })
273   Иначе
275     Вызывает FStaticMeshCompilingManager::Get().AddStaticMeshes({ StaticMesh })
277   Возвращает true
280 Возвращает false
```

<a id="sym-1354184"></a>

## UStaticMesh::BatchBuild::FStaticMeshTask::FStaticMeshTask

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 292 · function

```
UStaticMesh::BatchBuild::FStaticMeshTask::FStaticMeshTask(UStaticMesh * InStaticMesh,TFuture<bool> && InFuture)
```

AST · строки 292–296

```
293 Инициализирует — : StaticMesh(InStaticMesh) , Future(MoveTemp(InFuture))
295 Пустое тело функции.
```

<a id="sym-1354185"></a>

## UStaticMesh::BatchBuild::__anon48e3d21d0302

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 317 · function

```
UStaticMesh::BatchBuild::__anon48e3d21d0302()
```

Лямбда AST · строки 317–332

```
316 Захват лямбды — [StaticMesh, BuildParameters, &OutErrorsLock, &bCancelled]
318 Если (bCancelled.load(std::memory_order_relaxed))
320   Возвращает false
323 Объявляет — TArray<FText> Errors;
324 Объявляет — const bool bHasRenderDataChanged = StaticMesh->ExecuteBuildInternal(BuildParameters);
325 Если (BuildParameters.OutErrors)
327   Объявляет — FScopeLock ScopeLock(&OutErrorsLock);
328   Вызывает BuildParameters.OutErrors->Append(Errors)
331 Возвращает bHasRenderDataChanged
```

<a id="sym-1354186"></a>

## UStaticMesh::Build

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 385 · function

```
void UStaticMesh::Build(bool bInSilent,TArray<FText> * OutErrors)
```

AST · строки 385–391

```
387 Объявляет — FBuildParameters BuildParameters;
388 Записывает в BuildParameters.bInSilent значение bInSilent
389 Записывает в BuildParameters.OutErrors значение OutErrors
390 Вызывает Build(BuildParameters)
```

<a id="sym-1354187"></a>

## UStaticMesh::BatchBuild

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 393 · function

```
void UStaticMesh::BatchBuild(const TArray<UStaticMesh * > & InStaticMeshes,bool bInSilent,TFunction<bool (UStaticMesh *)> InProgressCallback,TArray<FText> * OutErrors)
```

AST · строки 393–399

```
395 Объявляет — FBuildParameters BuildParameters;
396 Записывает в BuildParameters.bInSilent значение bInSilent
397 Записывает в BuildParameters.OutErrors значение OutErrors
398 Вызывает BatchBuild(InStaticMeshes, BuildParameters, InProgressCallback)
```

<a id="sym-1354188"></a>

## GetStaticMeshDerivedDataVersion

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 403 · prototype

```
const FString & GetStaticMeshDerivedDataVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1354189"></a>

## UStaticMesh::BeginBuildInternal

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 404 · function

```
void UStaticMesh::BeginBuildInternal(FStaticMeshBuildContext * Context)
```

AST · строки 404–476

```
406 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::PreBuildInternal)
407 Вызывает check(AsyncTask == nullptr)
411 Вызывает GetStaticMeshDerivedDataVersion()
413 Вызывает PreMeshBuild.Broadcast(this)
415 Если (!HasCachedNaniteAssemblyReferences())
417   Вызывает RecacheNaniteAssemblyReferences(false)
421 Вызывает CreateBodySetup()
422 Вызывает check(GetBodySetup() != nullptr)
425 Если (bHasNavigationData && GetBodySetup() != nullptr)
427   Если (GetNavCollision() == nullptr)
429     Вызывает SetNavCollision(UNavCollisionBase::ConstructNew(*this))
434 Вызывает ReleaseResources()
438 Вызывает ReleaseResourcesFence.Wait()
441 Если (Context)
444   Вызывает AcquireAsyncProperty()
447   Объявляет — FStaticMeshAsyncBuildScope AsyncBuildScope(this);
452   Если (IsNaniteAssembly())
454     Вызывает CachedMeshDescriptionBounds.Reset()
456   Иначе
456     Если (IsSourceModelValid(0) && GetSourceModel(0).GetCachedMeshDescription() != nullptr)
458       Записывает в CachedMeshDescriptionBounds значение GetSourceModel(0).GetCachedMeshDescription()->GetBounds()
463   Если (CachedMeshDescriptionBounds.IsSet())
465     Вызывает CalculateExtendedBounds()
466     Записывает в Context->bShouldComputeExtendedBounds значение false
469     Вызывает ReleaseAsyncProperty(EStaticMeshAsyncProperties::ExtendedBounds)
471   Иначе
473     Записывает в Context->bShouldComputeExtendedBounds значение true
```

<a id="sym-1354190"></a>

## UStaticMesh::ExecuteBuildInternal

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 478 · function

```
bool UStaticMesh::ExecuteBuildInternal(const FBuildParameters & BuildParameters)
```

AST · строки 478–651

```
480 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::ExecuteBuildInternal)
482 Ветка препроцессора — #if WITH_EDITORONLY_DATA
483   Вызывает check(EditableMesh_DEPRECATED == nullptr)
486 Объявляет — FFormatNamedArguments Args;
487 Вызывает Args.Add( TEXT("Path"), FText::FromString( GetPathName() ) )
488 Объявляет — const FText StatusUpdate = FText::Format( LOCTEXT("BeginStaticMeshBuildingTask", "({Path}) Building"), Args );
489 Объявляет — FScopedSlowTask StaticMeshBuildingSlowTask(1, StatusUpdate);
490 Вызывает StaticMeshBuildingSlowTask.EnterProgressFrame(1)
493 Объявляет — FString ExistingDerivedDataKey = GetRenderData() ? GetRenderData()->DerivedDataKey : TEXT("");
496 Вызывает SetLightmapUVVersion((int32)ELightmapUVVersion::Latest)
499 Вызывает CacheDerivedData()
501 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
503   Возвращает false
506 Вызывает PrepareDerivedDataForActiveTargetPlatforms()
508 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
510   Возвращает false
513 Если (BuildParameters.bInEnforceLightmapRestrictions)
515   Вызывает EnforceLightmapRestrictions()
518 Если (BuildParameters.bInRebuildUVChannelData)
520   Вызывает UpdateUVChannelData(true)
526 Вызывает ReleaseAsyncProperty(EStaticMeshAsyncProperties::RenderData)
528 Если ( GetNumSourceModels() )
531   Вызывает GetBodySetup()->RescaleSimpleCollision( GetSourceModel(0).BuildSettings.BuildScale3D )
536 Вызывает GetBodySetup()->InvalidatePhysicsData()
537 Вызывает GetBodySetup()->CreatePhysicsMeshes()
540 Вызывает CreateNavCollision(/*bIsUpdate=*/true)
543 Вызывает check(GetRenderData())
544 Объявляет — bool bHasRenderDataChanged = GetRenderData()->DerivedDataKey != ExistingDerivedDataKey;
546 Если (bHasRenderDataChanged)
549   Объявляет — bool bZeroNormals, bZeroTangents, bZeroBinormals;
550   Если (HasBadNTB(this, bZeroNormals, bZeroTangents, bZeroBinormals))
553     Если (bZeroTangents || bZeroBinormals)
555       Объявляет — const FStaticMeshSourceModel& SourceModelLOD0 = GetSourceModel(0);
556       Объявляет — bool bIsUsingMikktSpace = SourceModelLOD0.BuildSettings.bUseMikkTSpace && (SourceModelLOD0.BuildSettings.bRecomputeTangents || SourceModelLOD0.BuildSettings.bRecomputeNormals);
558       Объявляет — FFormatNamedArguments Arguments;
559       Вызывает Arguments.Add(TEXT("Meshname"), FText::FromString(GetName()))
560       Вызывает Arguments.Add(TEXT("Options"), SourceModelLOD0.BuildSettings.bRecomputeTangents ? FText::GetEmpty() : LOCTEXT("MeshRecomputeTangents", "Consider enabling Recompute Tangents in the mesh's Build Settings."))
561       Вызывает Arguments.Add(TEXT("MikkTSpace"), bIsUsingMikktSpace ? LOCTEXT("MeshUseMikkTSpace", "MikkTSpace relies on tangent bases and may result in mesh corruption, consider disabling this option.") : FText::GetEmpty())
562       Объявляет — const FText WarningMsg = FText::Format(LOCTEXT("MeshHasDegenerateTangents", "{Meshname} has degenerate tangent bases which will result in incorrect shading. {Options} {MikkTSpace}"), Arguments);
564       Если (FApp::IsUnattended())
566         Вызывает UE_LOGF(LogStaticMesh, Display, "%ls", *WarningMsg.ToString())
568       Иначе
570         Вызывает UE_LOGF(LogStaticMesh, Warning, "%ls", *WarningMsg.ToString())
573       Если (!BuildParameters.bInSilent && BuildParameters.OutErrors)
575         Вызывает BuildParameters.OutErrors->Add(WarningMsg)
580   Объявляет — FText ToleranceArgument = FText::FromString(TEXT("1E-4"));
581   Если (bZeroNormals)
583     Объявляет — FFormatNamedArguments Arguments;
584     Вызывает Arguments.Add(TEXT("Meshname"), FText::FromString(GetName()))
585     Вызывает Arguments.Add(TEXT("Tolerance"), ToleranceArgument)
586     Объявляет — const FText WarningMsg = FText::Format(LOCTEXT("MeshHasSomeZeroNormals", "{Meshname} has some nearly zero normals which can create some issues. (Tolerance of {Tolerance})"), Arguments);
588     Если (FApp::IsUnattended())
590       Вызывает UE_LOGF(LogStaticMesh, Display, "%ls", *WarningMsg.ToString())
592     Иначе
594       Вызывает UE_LOGF(LogStaticMesh, Warning, "%ls", *WarningMsg.ToString())
596     Если (!BuildParameters.bInSilent && BuildParameters.OutErrors)
598       Вызывает BuildParameters.OutErrors->Add(WarningMsg)
602   Если (bZeroTangents)
604     Объявляет — FFormatNamedArguments Arguments;
605     Вызывает Arguments.Add(TEXT("Meshname"), FText::FromString(GetName()))
606     Вызывает Arguments.Add(TEXT("Tolerance"), ToleranceArgument)
607     Объявляет — const FText WarningMsg = FText::Format(LOCTEXT("MeshHasSomeZeroTangents", "{Meshname} has some nearly zero tangents which can create some issues. (Tolerance of {Tolerance})"), Arguments);
609     Если (FApp::IsUnattended())
611       Вызывает UE_LOGF(LogStaticMesh, Display, "%ls", *WarningMsg.ToString())
613     Иначе
615       Вызывает UE_LOGF(LogStaticMesh, Warning, "%ls", *WarningMsg.ToString())
618     Если (!BuildParameters.bInSilent && BuildParameters.OutErrors)
620       Вызывает BuildParameters.OutErrors->Add(WarningMsg)
624   Если (bZeroBinormals)
626     Объявляет — FFormatNamedArguments Arguments;
627     Вызывает Arguments.Add(TEXT("Meshname"), FText::FromString(GetName()))
628     Вызывает Arguments.Add(TEXT("Tolerance"), ToleranceArgument)
629     Объявляет — const FText WarningMsg = FText::Format(LOCTEXT("MeshHasSomeZeroBiNormals", "{Meshname} has some nearly zero bi-normals which can create some issues. (Tolerance of {Tolerance})"), Arguments);
631     Если (FApp::IsUnattended())
633       Вызывает UE_LOGF(LogStaticMesh, Display, "%ls", *WarningMsg.ToString())
635     Иначе
637       Вызывает UE_LOGF(LogStaticMesh, Warning, "%ls", *WarningMsg.ToString())
640     Если (!BuildParameters.bInSilent && BuildParameters.OutErrors)
642       Вызывает BuildParameters.OutErrors->Add(WarningMsg)
647   Вызывает SetLightingGuid()
650 Возвращает bHasRenderDataChanged
```

<a id="sym-1354191"></a>

## UStaticMesh::FinishBuildInternal

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 653 · function

```
void UStaticMesh::FinishBuildInternal(const TArray<IStaticMeshComponent * > & InAffectedComponents,bool bHasRenderDataChanged,bool bShouldComputeExtendedBounds)
```

AST · строки 653–682

```
655 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::PostBuildInternal)
659 Если (FApp::CanEverRender())
662   Вызывает InitResources()
665 Перебор — for (IStaticMeshComponent* Component : InAffectedComponents)
667   Вызывает Component->OnMeshRebuild(bHasRenderDataChanged)
672 Если (bShouldComputeExtendedBounds)
675   Вызывает CalculateExtendedBounds()
679 Вызывает ReleaseAsyncProperty()
681 Вызывает PostMeshBuild.Broadcast(this)
```

<a id="sym-1354192"></a>

## FStaticMeshComponentVertPosOctreeSemantics::GetBoundingBox

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 708 · function

```
FBoxCenterAndExtent FStaticMeshComponentVertPosOctreeSemantics::GetBoundingBox(const FPaintedVertex & Element)
```

Возвращает результат FBoxCenterAndExtent с аргументами  Element.Position, FVector::ZeroVector . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–711

```
710 Возвращает FBoxCenterAndExtent( Element.Position, FVector::ZeroVector )
```

<a id="sym-1354193"></a>

## FStaticMeshComponentVertPosOctreeSemantics::AreElementsEqual

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 721 · function

```
bool FStaticMeshComponentVertPosOctreeSemantics::AreElementsEqual(const FPaintedVertex & A,const FPaintedVertex & B)
```

AST · строки 721–724

```
723 Возвращает ( A.Position == B.Position && A.Normal == B.Normal && A.Color == B.Color )
```

<a id="sym-1354194"></a>

## FStaticMeshComponentVertPosOctreeSemantics::SetElementId

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 727 · function

```
void FStaticMeshComponentVertPosOctreeSemantics::SetElementId(const FPaintedVertex & Element,FOctreeElementId2 Id)
```

AST · строки 727–729

```
728 Пустое тело функции.
```

<a id="sym-1354195"></a>

## RemapPaintedVertexColors

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 733 · function

```
void RemapPaintedVertexColors(const TArray<FPaintedVertex> & InPaintedVertices,const FColorVertexBuffer * InOverrideColors,const FPositionVertexBuffer & OldPositions,const FStaticMeshVertexBuffer & OldVertexBuffer,const FPositionVertexBuffer & NewPositions,const FStaticMeshVertexBuffer * OptionalVertexBuffer,TArray<FColor> & OutOverrideColors)
```

AST · строки 733–847

```
742 Объявляет — FVector MinExtents(ForceInitToZero);
743 Объявляет — FVector MaxExtents(ForceInitToZero);
745 Объявляет — TArray<FPaintedVertex> PaintedVertices;
746 Объявляет — FBox Bounds(ForceInitToZero);
749 Если (InPaintedVertices.Num() > 0)
752   Вызывает PaintedVertices.Append(InPaintedVertices)
754   Перебор — for (const FPaintedVertex& Vertex : InPaintedVertices)
756     Обновляет Bounds операцией += с Vertex.Position
759 Иначе
759   Если ( InOverrideColors )
762     Объявляет — TArray<FColor> Colors;
763     Вызывает InOverrideColors->GetVertexColors(Colors)
765     Вызывает PaintedVertices.Reset(Colors.Num())
766     Объявляет — FPaintedVertex PaintedVertex;
767     Цикл — for (int32 Index = 0; Index < Colors.Num(); ++Index)
769       Записывает в PaintedVertex.Color значение Colors[Index]
770       Записывает в PaintedVertex.Normal значение (FVector4)OldVertexBuffer.VertexTangentZ(Index)
771       Записывает в PaintedVertex.Position значение (FVector)OldPositions.VertexPosition(Index)
772       Обновляет Bounds операцией += с PaintedVertex.Position
774       Вызывает PaintedVertices.Add(PaintedVertex)
780 Цикл — for (int32 VertIndex = 0; VertIndex < (int32)NewPositions.GetNumVertices(); ++VertIndex)
782   Обновляет Bounds операцией += с (FVector)NewPositions.VertexPosition(VertIndex)
785 Объявляет — TSMCVertPosOctree VertPosOctree( Bounds.GetCenter(), Bounds.GetExtent().GetMax() );
788 Цикл — for ( int32 PaintedVertexIndex = 0; PaintedVertexIndex < PaintedVertices.Num(); ++PaintedVertexIndex )
790   Вызывает VertPosOctree.AddElement( PaintedVertices[ PaintedVertexIndex ] )
795 Вызывает OutOverrideColors.Empty(NewPositions.GetNumVertices())
796 Объявляет — TArray<FPaintedVertex> PointsToConsider;
797 Объявляет — const float DistanceOverNormalThreshold = OptionalVertexBuffer ? UE_KINDA_SMALL_NUMBER : 0.0f;
798 Цикл — for ( uint32 NewVertIndex = 0; NewVertIndex < NewPositions.GetNumVertices(); ++NewVertIndex )
800   Вызывает PointsToConsider.Reset()
801   Объявляет — const FVector3f& CurPosition = NewPositions.VertexPosition( NewVertIndex );
802   Объявляет — FVector CurNormal = FVector::ZeroVector;
803   Если (OptionalVertexBuffer)
805     Записывает в CurNormal значение FVector4(OptionalVertexBuffer->VertexTangentZ( NewVertIndex ))
809   Вызывает VertPosOctree.FindNearbyElements((FVector)CurPosition, [&PointsToConsider](const FPaintedVertex& Vertex) { PointsToConsider.Add(Vertex); })
815   Если ( PointsToConsider.Num() > 0 )
817     Объявляет — FPaintedVertex BestVertex = PointsToConsider[0];
818     Объявляет — FVector BestVertexNormal = BestVertex.Normal;
820     Объявляет — float BestDistanceSquared = ( BestVertex.Position - (FVector)CurPosition ).SizeSquared();
821     Объявляет — float BestNormalDot = BestVertexNormal | CurNormal;
823     Цикл — for ( int32 ConsiderationIndex = 1; ConsiderationIndex < PointsToConsider.Num(); ++ConsiderationIndex )
825       Объявляет — FPaintedVertex& Vertex = PointsToConsider[ ConsiderationIndex ];
826       Объявляет — FVector VertexNormal = Vertex.Normal;
828       Объявляет — const float DistSqrd = ( Vertex.Position - (FVector)CurPosition ).SizeSquared();
829       Объявляет — const float NormalDot = VertexNormal | CurNormal;
830       Если ( DistSqrd < BestDistanceSquared - DistanceOverNormalThreshold )
832         Записывает в BestVertex значение Vertex
833         Записывает в BestDistanceSquared значение DistSqrd
834         Записывает в BestNormalDot значение NormalDot
836       Иначе
836         Если ( OptionalVertexBuffer && DistSqrd < BestDistanceSquared + DistanceOverNormalThreshold && NormalDot > BestNormalDot )
838           Записывает в BestVertex значение Vertex
839           Записывает в BestDistanceSquared значение DistSqrd
840           Записывает в BestNormalDot значение NormalDot
844     Вызывает OutOverrideColors.Add(BestVertex.Color)
```

<a id="sym-1354196"></a>

## RemapPaintedVertexColors::__anon48e3d21d0702

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 810 · function

```
RemapPaintedVertexColors::__anon48e3d21d0702(const FPaintedVertex& Vertex)
```

Лямбда AST · строки 810–812

```
809 Захват лямбды — [&PointsToConsider]
811 Вызывает PointsToConsider.Add(Vertex)
```

<a id="sym-1354197"></a>

## UStaticMesh::FixupZeroTriangleSections

Source/Runtime/Engine/Private/StaticMeshBuild.cpp, строка 874 · function

```
void UStaticMesh::FixupZeroTriangleSections()
```

AST · строки 874–1025

```
876 Если (GetRenderData()->MaterialIndexToImportIndex.Num() > 0 && GetRenderData()->LODResources.Num())
878   Объявляет — TArray<int32> MaterialMap;
879   Объявляет — FMeshSectionInfoMap NewSectionInfoMap;
882   Цикл — for (int32 LODIndex = 0; LODIndex < GetRenderData()->LODResources.Num(); ++ LODIndex)
884     Объявляет — FStaticMeshLODResources& LOD = GetRenderData()->LODResources[LODIndex];
885     Объявляет — int32 NumSections = LOD.Sections.Num();
887     Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
889       Объявляет — FMeshSectionInfo DefaultSectionInfo(SectionIndex);
890       Если (GetRenderData()->MaterialIndexToImportIndex.IsValidIndex(SectionIndex))
892         Объявляет — int32 ImportIndex = GetRenderData()->MaterialIndexToImportIndex[SectionIndex];
893         Объявляет — FMeshSectionInfo SectionInfo = GetSectionInfoMap().Get(LODIndex, ImportIndex);
894         Объявляет — int32 OriginalMaterialIndex = SectionInfo.MaterialIndex;
897         Если (SectionInfo.MaterialIndex == ImportIndex)
899           Записывает в SectionInfo.MaterialIndex значение SectionIndex
903         Цикл с условием — while (SectionInfo.MaterialIndex >= MaterialMap.Num())
905           Вызывает MaterialMap.Add(INDEX_NONE)
907         Если (SectionInfo.MaterialIndex >= 0)
909           Записывает в MaterialMap[SectionInfo.MaterialIndex] значение OriginalMaterialIndex
913         Если (SectionInfo != DefaultSectionInfo)
915           Вызывает NewSectionInfoMap.Set(LODIndex, SectionIndex, SectionInfo)
922   Цикл — for (int32 i = GetRenderData()->LODResources[0].Sections.Num(); i < MaterialMap.Num(); ++i)
924     Если (MaterialMap[i] == INDEX_NONE)
926       Объявляет — int32 NextValidIndex = i+1;
927       Цикл — for (; NextValidIndex < MaterialMap.Num(); ++NextValidIndex)
929         Если (MaterialMap[NextValidIndex] != INDEX_NONE)
931           Выходит из ближайшего цикла или switch — break;
934       Если (MaterialMap.IsValidIndex(NextValidIndex))
936         Записывает в MaterialMap[i] значение MaterialMap[NextValidIndex]
937         Цикл — for (TMap<uint32,FMeshSectionInfo>::TIterator It(NewSectionInfoMap.Map); It; ++It)
939           Объявляет — FMeshSectionInfo& SectionInfo = It.Value();
940           Если (SectionInfo.MaterialIndex == NextValidIndex)
942             Записывает в SectionInfo.MaterialIndex значение i
946       Вызывает MaterialMap.RemoveAt(i, NextValidIndex - i)
950   Вызывает GetSectionInfoMap().Clear()
951   Вызывает GetSectionInfoMap().CopyFrom(NewSectionInfoMap)
954   Объявляет — bool bRemapMaterials = false;
955   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialMap.Num(); ++MaterialIndex)
957     Если (MaterialMap[MaterialIndex] != MaterialIndex)
959       Записывает в bRemapMaterials значение true
960       Выходит из ближайшего цикла или switch — break;
965   Если (bRemapMaterials)
967     Объявляет — TArray<FStaticMaterial> OldMaterials;
968     Вызывает Exchange(GetStaticMaterials(),OldMaterials)
969     Вызывает GetStaticMaterials().Empty(MaterialMap.Num())
970     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialMap.Num(); ++MaterialIndex)
972       Объявляет — FStaticMaterial StaticMaterial;
973       Объявляет — int32 OldMaterialIndex = MaterialMap[MaterialIndex];
974       Если (OldMaterials.IsValidIndex(OldMaterialIndex))
976         Записывает в StaticMaterial значение OldMaterials[OldMaterialIndex]
978       Вызывает GetStaticMaterials().Add(StaticMaterial)
982 Иначе
984   Объявляет — int32 FoundMaxMaterialIndex = -1;
985   Объявляет — TSet<int32> DiscoveredMaterialIndices;
989   Цикл — for(int32 LODIndex = 0; LODIndex < GetRenderData()->LODResources.Num(); ++LODIndex)
991     Если (GetRenderData()->LODResources.IsValidIndex(LODIndex))
993       Объявляет — FStaticMeshLODResources& LOD = GetRenderData()->LODResources[LODIndex];
994       Объявляет — int32 NumSections = LOD.Sections.Num();
995       Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
997         Объявляет — FMeshSectionInfo Info = GetSectionInfoMap().Get(LODIndex, SectionIndex);
998         Если (Info.MaterialIndex > FoundMaxMaterialIndex)
1000           Записывает в FoundMaxMaterialIndex значение Info.MaterialIndex
1003         Вызывает DiscoveredMaterialIndices.Add(Info.MaterialIndex)
1010   Цикл — for ( int32 MaterialIdx = 0; MaterialIdx < GetStaticMaterials().Num(); ++MaterialIdx )
1012     Если ( !DiscoveredMaterialIndices.Contains(MaterialIdx) )
1015       Записывает в GetStaticMaterials()[MaterialIdx].MaterialInterface значение nullptr
1020   Если (GetStaticMaterials().Num() > (FoundMaxMaterialIndex + 1))
1022     Вызывает GetStaticMaterials().RemoveAt(FoundMaxMaterialIndex+1, GetStaticMaterials().Num() - FoundMaxMaterialIndex - 1)
```

<a id="sym-1354198"></a>

## __anon6ead83c80102

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 34 · function

```
__anon6ead83c80102()
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — []
35 Вызывает FStaticMeshCompilingManager::Get().FinishAllCompilation()
```

<a id="sym-1354199"></a>

## StaticMeshCompilingManagerImpl::EnsureInitializedCVars

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 73 · function

```
void StaticMeshCompilingManagerImpl::EnsureInitializedCVars()
```

AST · строки 73–87

```
75 Объявляет — static bool bIsInitialized = false;
77 Если (!bIsInitialized)
79   Записывает в bIsInitialized значение true
81   Вызывает AsyncCompilationHelpers::EnsureInitializedCVars( TEXT("staticmesh"), CVarAsyncStaticMeshStandard.AsyncCompilation, CVarAsyncStaticMeshStandard.AsyncCompilationMaxConcurrency, GET_MEMBER_NAME_CHECKED(UEditorExperimentalSettings, bEnableAsyncStaticMeshCompilation))
```

<a id="sym-1354200"></a>

## FStaticMeshCompilingManager::FStaticMeshCompilingManager

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 90 · function

```
FStaticMeshCompilingManager::FStaticMeshCompilingManager()
```

AST · строки 90–96

```
91 Инициализирует — : Notification(MakeUnique<FAsyncCompilationNotification>(GetAssetNameFormat()))
93 Вызывает StaticMeshCompilingManagerImpl::EnsureInitializedCVars()
95 Записывает в PostReachabilityAnalysisHandle значение FCoreUObjectDelegates::PostReachabilityAnalysis.AddRaw(this, &FStaticMeshCompilingManager::OnPostReachabilityAnalysis)
```

<a id="sym-1354201"></a>

## FStaticMeshCompilingManager::IsAsyncCompilationCancelable

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 98 · function

```
bool FStaticMeshCompilingManager::IsAsyncCompilationCancelable() const
```

AST · строки 98–101

```
100 Возвращает GAsyncStaticMeshCompilationCancelable
```

<a id="sym-1354202"></a>

## FStaticMeshCompilingManager::MarkCompilationAsCanceled

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 103 · function

```
void FStaticMeshCompilingManager::MarkCompilationAsCanceled(TArrayView<UObject * const> InObjects)
```

AST · строки 103–143

```
105 Если (GetNumRemainingMeshes() && InObjects.Num())
107   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshCompilingManager::MarkCompilationAsCanceled)
109   Объявляет — TSet<UStaticMesh*> StaticMeshes;
110   Перебор — for (UObject* Object : InObjects)
112     Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
114       Вызывает StaticMeshes.Add(StaticMesh)
118   Если (StaticMeshes.Num())
120     Объявляет — auto CancelOrMarkCanceled = [&StaticMeshes](TSet<TWeakObjectPtr<UStaticMesh>>& Set) { for (auto Iterator = Set.CreateIterator(); Iterator; ++Iterator) { UStaticMesh* StaticMesh = Iterator->GetEvenIfUnreachable(); if (StaticMesh && StaticMeshes.Contains(StaticMesh)) { UE_LOGF(LogStaticMesh, Verbose, "Canceling static mesh %ls async compilation as requested", *StaticMesh->GetName()); // On success, we can remove them from the list right away. // Otherwise, they are marked as canceled and will finish ASAP if the tasks support early cancellation. if (StaticMesh->TryCancelAsyncTasks()) { Iterator.RemoveCurrent(); } } } };
139     Вызывает CancelOrMarkCanceled(RegisteredStaticMesh)
140     Вызывает CancelOrMarkCanceled(StaticMeshesWithPendingDependencies)
```

<a id="sym-1354203"></a>

## FStaticMeshCompilingManager::MarkCompilationAsCanceled::__anon6ead83c80202

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 121 · function

```
FStaticMeshCompilingManager::MarkCompilationAsCanceled::__anon6ead83c80202(TSet<TWeakObjectPtr<UStaticMesh>>& Set)
```

Лямбда AST · строки 121–137

```
120 Захват лямбды — [&StaticMeshes]
122 Цикл — for (auto Iterator = Set.CreateIterator(); Iterator; ++Iterator)
124   Объявляет — UStaticMesh* StaticMesh = Iterator->GetEvenIfUnreachable();
125   Если (StaticMesh && StaticMeshes.Contains(StaticMesh))
127     Вызывает UE_LOGF(LogStaticMesh, Verbose, "Canceling static mesh %ls async compilation as requested", *StaticMesh->GetName())
131     Если (StaticMesh->TryCancelAsyncTasks())
133       Вызывает Iterator.RemoveCurrent()
```

<a id="sym-1354204"></a>

## FStaticMeshCompilingManager::OnPostReachabilityAnalysis

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 145 · function

```
void FStaticMeshCompilingManager::OnPostReachabilityAnalysis()
```

AST · строки 145–183

```
147 Если (GetNumRemainingMeshes())
149   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshCompilingManager::CancelUnreachableMeshes)
151   Объявляет — TArray<UStaticMesh*> PendingStaticMeshes;
152   Вызывает PendingStaticMeshes.Reserve(GetNumRemainingMeshes())
154   Объявляет — auto CancelOrCollectUnreachable = [&PendingStaticMeshes](TSet<TWeakObjectPtr<UStaticMesh>>& Set) { for (auto Iterator = Set.CreateIterator(); Iterator; ++Iterator) { UStaticMesh* StaticMesh = Iterator->GetEvenIfUnreachable(); if (StaticMesh && StaticMesh->IsUnreachable()) { UE_LOGF(LogStaticMesh, Verbose, "Cancelling static mesh %ls async compilation because it's being garbage collected", *StaticMesh->GetName()); if (StaticMesh->TryCancelAsyncTasks()) { Iterator.RemoveCurrent(); } else { PendingStaticMeshes.Add(StaticMesh); } } } };
175   Вызывает CancelOrCollectUnreachable(RegisteredStaticMesh)
176   Вызывает CancelOrCollectUnreachable(StaticMeshesWithPendingDependencies)
178   Если (!PendingStaticMeshes.IsEmpty())
180     Вызывает FinishCompilation(PendingStaticMeshes)
```

<a id="sym-1354205"></a>

## FStaticMeshCompilingManager::OnPostReachabilityAnalysis::__anon6ead83c80302

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 155 · function

```
FStaticMeshCompilingManager::OnPostReachabilityAnalysis::__anon6ead83c80302(TSet<TWeakObjectPtr<UStaticMesh>>& Set)
```

Лямбда AST · строки 155–173

```
154 Захват лямбды — [&PendingStaticMeshes]
156 Цикл — for (auto Iterator = Set.CreateIterator(); Iterator; ++Iterator)
158   Объявляет — UStaticMesh* StaticMesh = Iterator->GetEvenIfUnreachable();
159   Если (StaticMesh && StaticMesh->IsUnreachable())
161     Вызывает UE_LOGF(LogStaticMesh, Verbose, "Cancelling static mesh %ls async compilation because it's being garbage collected", *StaticMesh->GetName())
163     Если (StaticMesh->TryCancelAsyncTasks())
165       Вызывает Iterator.RemoveCurrent()
167     Иначе
169       Вызывает PendingStaticMeshes.Add(StaticMesh)
```

<a id="sym-1354206"></a>

## FStaticMeshCompilingManager::GetStaticAssetTypeName

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 185 · function

```
FName FStaticMeshCompilingManager::GetStaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "UE-StaticMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает TEXT("UE-StaticMesh")
```

<a id="sym-1354207"></a>

## FStaticMeshCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 190 · function

```
FName FStaticMeshCompilingManager::GetAssetTypeName() const
```

Возвращает результат GetStaticAssetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает GetStaticAssetTypeName()
```

<a id="sym-1354208"></a>

## FStaticMeshCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 195 · function

```
FTextFormat FStaticMeshCompilingManager::GetAssetNameFormat() const
```

AST · строки 195–198

```
197 Возвращает LOCTEXT("StaticMeshNameFormat", "{0}|plural(one=Static Mesh,other=Static Meshes)")
```

<a id="sym-1354209"></a>

## FStaticMeshCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 200 · function

```
TArrayView<FName> FStaticMeshCompilingManager::GetDependentTypeNames() const
```

AST · строки 200–210

```
204 Объявляет — static FName DependentTypeNames[] = { FTextureCompilingManager::GetStaticAssetTypeName(), FShaderCompilingManager::GetStaticAssetTypeName() };
209 Возвращает TArrayView<FName>(DependentTypeNames)
```

<a id="sym-1354210"></a>

## FStaticMeshCompilingManager::GetBasePriority

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 212 · function

```
EQueuedWorkPriority FStaticMeshCompilingManager::GetBasePriority(UStaticMesh * InStaticMesh) const
```

AST · строки 212–215

```
214 Возвращает EQueuedWorkPriority::Low
```

<a id="sym-1354211"></a>

## FStaticMeshCompilingManager::GetThreadPool

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 217 · function

```
FQueuedThreadPool * FStaticMeshCompilingManager::GetThreadPool() const
```

AST · строки 217–234

```
219 Объявляет — static FQueuedThreadPoolDynamicWrapper* GStaticMeshThreadPool = nullptr;
220 Если (GStaticMeshThreadPool == nullptr && FAssetCompilingManager::Get().GetThreadPool() != nullptr)
223   Записывает в GStaticMeshThreadPool значение new FQueuedThreadPoolDynamicWrapper(FAssetCompilingManager::Get().GetThreadPool(), -1, [](EQueuedWorkPriority) { return EQueuedWorkPriority::Low; })
225   Вызывает AsyncCompilationHelpers::BindThreadPoolToCVar( GStaticMeshThreadPool, CVarAsyncStaticMeshStandard.AsyncCompilation, CVarAsyncStaticMeshStandard.AsyncCompilationResume, CVarAsyncStaticMeshStandard.AsyncCompilationMaxConcurrency )
233 Возвращает GStaticMeshThreadPool
```

<a id="sym-1354212"></a>

## FStaticMeshCompilingManager::GetThreadPool::__anon6ead83c80402

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 223 · function

```
FStaticMeshCompilingManager::GetThreadPool::__anon6ead83c80402(EQueuedWorkPriority)
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — []
223 Возвращает EQueuedWorkPriority::Low
```

<a id="sym-1354213"></a>

## FStaticMeshCompilingManager::Shutdown

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 236 · function

```
void FStaticMeshCompilingManager::Shutdown()
```

AST с фрагментами · строки 236–272

```
238 Записывает в bHasShutdown значение true
239 Если (GetNumRemainingMeshes())
241   Вызывает check(IsInGameThread())
242   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshCompilingManager::Shutdown)
244   Объявляет — TArray<UStaticMesh*> PendingStaticMeshes;
245   Вызывает PendingStaticMeshes.Reserve(GetNumRemainingMeshes())
247   Объявляет — auto CancelOrCollect = [&PendingStaticMeshes] (TSet<TWeakObjectPtr<UStaticMesh>>& Set) { for (TWeakObjectPtr<UStaticMesh>& WeakStaticMesh : Set) { if (WeakStaticMesh.IsValid()) { UStaticMesh* StaticMesh = WeakStaticMesh.Get(); if (!StaticMesh->TryCancelAsyncTasks()) { PendingStaticMeshes.Add(StaticMesh); } } } };
262   Вызывает CancelOrCollect(RegisteredStaticMesh)
263   Вызывает CancelOrCollect(StaticMeshesWithPendingDependencies)
265   Если (!PendingStaticMeshes.IsEmpty())
267     Вызывает FinishCompilation(PendingStaticMeshes)
271 Вызывает FCoreUObjectDelegates::PostReachabilityAnalysis.Remove(PostReachabilityAnalysisHandle)
```

<a id="sym-1354214"></a>

## FStaticMeshCompilingManager::Shutdown::__anon6ead83c80502

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 248 · function

```
FStaticMeshCompilingManager::Shutdown::__anon6ead83c80502(TSet<TWeakObjectPtr<UStaticMesh>>& Set)
```

Лямбда AST · строки 248–260

```
247 Захват лямбды — [&PendingStaticMeshes]
249 Перебор — for (TWeakObjectPtr<UStaticMesh>& WeakStaticMesh : Set)
251   Если (WeakStaticMesh.IsValid())
253     Объявляет — UStaticMesh* StaticMesh = WeakStaticMesh.Get();
254     Если (!StaticMesh->TryCancelAsyncTasks())
256       Вызывает PendingStaticMeshes.Add(StaticMesh)
```

<a id="sym-1354215"></a>

## FStaticMeshCompilingManager::IsAsyncStaticMeshCompilationEnabled

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 274 · function

```
bool FStaticMeshCompilingManager::IsAsyncStaticMeshCompilationEnabled() const
```

AST · строки 274–282

```
276 Если (bHasShutdown || !FPlatformProcess::SupportsMultithreading())
278   Возвращает false
281 Возвращает CVarAsyncStaticMeshStandard.AsyncCompilation.GetValueOnAnyThread() != 0
```

<a id="sym-1354216"></a>

## FStaticMeshCompilingManager::UpdateCompilationNotification

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 285 · function

```
void FStaticMeshCompilingManager::UpdateCompilationNotification()
```

AST · строки 285–289

```
287 Вызывает TRACE_COUNTER_SET(QueuedStaticMeshCompilation, GetNumRemainingMeshes())
288 Вызывает Notification->Update(GetNumRemainingMeshes())
```

<a id="sym-1354217"></a>

## FStaticMeshCompilingManager::PostCompilation

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 291 · function

```
void FStaticMeshCompilingManager::PostCompilation(TArrayView<UStaticMesh * const> InStaticMeshes)
```

AST · строки 291–317

```
293 Если (InStaticMeshes.Num())
295   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OnAssetPostCompileEvent)
297   Объявляет — TArray<FAssetCompileData> AssetsData;
298   Вызывает AssetsData.Reserve(InStaticMeshes.Num())
300   Перебор — for (UStaticMesh* StaticMesh : InStaticMeshes)
303     Если (!StaticMesh->IsUnreachable())
305       Вызывает AssetsData.Emplace(StaticMesh)
309   Если (AssetsData.Num())
311     Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().Broadcast(AssetsData)
315   Вызывает SchedulePendingCompilations()
```

<a id="sym-1354218"></a>

## FStaticMeshCompilingManager::PostCompilation

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 319 · function

```
void FStaticMeshCompilingManager::PostCompilation(UStaticMesh * StaticMesh)
```

AST · строки 319–432

```
321 Объявляет — using namespace StaticMeshCompilingManagerImpl;
323 Вызывает UE_LOG_CONTEXT("StaticMesh", FSoftObjectPath(StaticMesh))
326 Если (StaticMesh->AsyncTask && !IsEngineExitRequested())
328   Вызывает check(IsInGameThread())
329   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PostCompilation)
331   Объявляет — FObjectCacheContextScope ObjectCacheScope;
335   Объявляет — TUniquePtr<TGuardValueAccessors<bool>> IsEditorLoadingPackageGuard;
340   Объявляет — TUniquePtr<FStaticMeshAsyncBuildTask> LocalAsyncTask = MoveTemp(StaticMesh->AsyncTask);
341   Вызывает LocalAsyncTask->EnsureCompletion()
343   Объявляет — const bool bWasCanceled = LocalAsyncTask->GetTask().BuildContext.IsValid() ? LocalAsyncTask->GetTask().BuildContext->CancellationToken.IsCanceled() : false || LocalAsyncTask->GetTask().PostLoadContext.IsValid() ? LocalAsyncTask->GetTask().PostLoadContext->CancellationToken.IsCanceled() : false;
348   Перебор — for (UStaticMesh* Dependency : StaticMesh->GetCachedNaniteAssemblyReferences())
350     Если (Dependency)
352       Если (TSet<TWeakObjectPtr<UStaticMesh>>* ReverseDeps = ReverseDependencyLookup.Find(Dependency))
354         Вызывает ReverseDeps->Remove(StaticMesh)
355         Если (ReverseDeps->IsEmpty())
357           Вызывает ReverseDependencyLookup.Remove(Dependency)
364   Если (bWasCanceled || StaticMesh->IsUnreachable())
367     Объявляет — FStaticMeshAsyncBuildScope AsyncBuildScope(StaticMesh);
370     Вызывает StaticMesh->SetRenderData(nullptr)
371     Вызывает StaticMesh->ReleaseAsyncProperty()
377     Вызывает FAssetCompilingManager::Get().MarkCompilationAsCanceled({ StaticMesh })
379     Завершает вызов без значения
382   Вызывает UE_LOGF(LogStaticMesh, Verbose, "Refreshing static mesh %ls because it is ready", *StaticMesh->GetName())
384   Объявляет — FStaticMeshAsyncBuildScope AsyncBuildScope(StaticMesh);
386   Если (LocalAsyncTask->GetTask().PostLoadContext.IsValid())
388     Вызывает IsEditorLoadingPackageGuard.Reset(new TGuardValueAccessors<bool>(UE::GetIsEditorLoadingPackage, UE::SetIsEditorLoadingPackage, LocalAsyncTask->GetTask().PostLoadContext->bIsEditorLoadingPackage))
390     Вызывает StaticMesh->FinishPostLoadInternal(*LocalAsyncTask->GetTask().PostLoadContext)
392     Вызывает LocalAsyncTask->GetTask().PostLoadContext.Reset()
395   Если (LocalAsyncTask->GetTask().BuildContext.IsValid())
397     Вызывает IsEditorLoadingPackageGuard.Reset(new TGuardValueAccessors<bool>(UE::GetIsEditorLoadingPackage, UE::SetIsEditorLoadingPackage, LocalAsyncTask->GetTask().BuildContext->bIsEditorLoadingPackage))
399     Объявляет — TArray<IStaticMeshComponent*> ComponentsToUpdate;
400     Перебор — for (IStaticMeshComponent* Component : ObjectCacheScope.GetContext().GetStaticMeshComponents(StaticMesh))
402       Вызывает ComponentsToUpdate.Add(Component)
405     Вызывает StaticMesh->FinishBuildInternal( ComponentsToUpdate, LocalAsyncTask->GetTask().BuildContext->bHasRenderDataChanged, LocalAsyncTask->GetTask().BuildContext->bShouldComputeExtendedBounds )
411     Вызывает LocalAsyncTask->GetTask().BuildContext.Reset()
415   Перебор — for (IStaticMeshComponent* Component : ObjectCacheScope.GetContext().GetStaticMeshComponents(StaticMesh))
417     Вызывает Component->PostStaticMeshCompilation()
424   Если (!GExitPurge && !IsGarbageCollecting())
428     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
429     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(StaticMesh, EmptyPropertyChangedEvent)
```

<a id="sym-1354219"></a>

## FStaticMeshCompilingManager::SchedulePendingCompilations

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 434 · function

```
void FStaticMeshCompilingManager::SchedulePendingCompilations()
```

AST · строки 434–477

```
436 Объявляет — TArray<UStaticMesh*> ReadyToSchedule;
437 Цикл — for (auto It = StaticMeshesWithPendingDependencies.CreateIterator(); It; ++It)
439   Если (UStaticMesh* StaticMesh = It->Get())
441     Если (StaticMesh->HasAnyDependenciesCompiling())
443       Переходит к следующей итерации — continue;
445     Вызывает ReadyToSchedule.Emplace(StaticMesh)
447   Вызывает It.RemoveCurrent()
450 Если (ReadyToSchedule.Num() == 0)
452   Завершает вызов без значения
455 Перебор — for (UStaticMesh* StaticMesh : ReadyToSchedule)
458   Вызывает check(StaticMesh->AsyncTask != nullptr && StaticMesh->AsyncTask->IsIdle())
459   Объявляет — int64 BuildRequiredMemory = 0;
463   Объявляет — FStaticMeshAsyncBuildScope AsyncBuildScope(StaticMesh);
464   Записывает в BuildRequiredMemory значение StaticMesh->GetBuildRequiredMemoryEstimate()
466   Вызывает StaticMesh->AsyncTask->StartBackgroundTask( GetThreadPool(), GetBasePriority(StaticMesh), EQueuedWorkFlags::DoNotRunInsideBusyWait, BuildRequiredMemory, TEXT("StaticMesh") )
476 Вызывает AddStaticMeshes(ReadyToSchedule)
```

<a id="sym-1354220"></a>

## FStaticMeshCompilingManager::IsAsyncCompilationAllowed

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 479 · function

```
bool FStaticMeshCompilingManager::IsAsyncCompilationAllowed(UStaticMesh * StaticMesh) const
```

Возвращает результат IsAsyncStaticMeshCompilationEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–482

```
481 Возвращает IsAsyncStaticMeshCompilationEnabled()
```

<a id="sym-1354221"></a>

## FStaticMeshCompilingManager::Get

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 484 · function

```
FStaticMeshCompilingManager & FStaticMeshCompilingManager::Get()
```

Границы Ctags · строки 484–488

```
486 Объявляет — static FStaticMeshCompilingManager Singleton;
487 Возвращает Singleton
```

<a id="sym-1354222"></a>

## FStaticMeshCompilingManager::GetNumRemainingMeshes

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 490 · function

```
int32 FStaticMeshCompilingManager::GetNumRemainingMeshes() const
```

AST · строки 490–493

```
492 Возвращает RegisteredStaticMesh.Num() + StaticMeshesWithPendingDependencies.Num()
```

<a id="sym-1354223"></a>

## FStaticMeshCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 495 · function

```
int32 FStaticMeshCompilingManager::GetNumRemainingAssets() const
```

Возвращает результат GetNumRemainingMeshes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает GetNumRemainingMeshes()
```

<a id="sym-1354224"></a>

## FStaticMeshCompilingManager::AddStaticMeshes

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 500 · function

```
void FStaticMeshCompilingManager::AddStaticMeshes(TArrayView<UStaticMesh * const> InStaticMeshes)
```

AST с фрагментами · строки 500–516

```
502 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshCompilingManager::AddStaticMeshes)
503 Вызывает check(IsInGameThread())
509 Перебор — for (UStaticMesh* StaticMesh : InStaticMeshes)
511   Вызывает check(StaticMesh->AsyncTask != nullptr)
512   Вызывает RegisteredStaticMesh.Emplace(StaticMesh)
515 Вызывает TRACE_COUNTER_SET(QueuedStaticMeshCompilation, GetNumRemainingMeshes())
```

<a id="sym-1354225"></a>

## FStaticMeshCompilingManager::AddStaticMeshesWithDependencies

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 518 · function

```
void FStaticMeshCompilingManager::AddStaticMeshesWithDependencies(TArrayView<UStaticMesh * const> InStaticMeshes)
```

AST с фрагментами · строки 518–547

```
520 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshCompilingManager::AddStaticMeshes)
521 Вызывает check(IsInGameThread())
523 Перебор — for (UStaticMesh* StaticMesh : InStaticMeshes)
525   Перебор — for (UStaticMesh* Dependency : StaticMesh->GetCachedNaniteAssemblyReferences())
527     Если (Dependency)
529       Объявляет — TSet<TWeakObjectPtr<UStaticMesh>>& ReverseLookupSet = ReverseDependencyLookup.FindOrAdd(Dependency);
530       Вызывает ReverseLookupSet.Add(StaticMesh)
534   Вызывает check(StaticMesh->AsyncTask != nullptr)
535   Если (StaticMesh->AsyncTask->IsIdle())
538     Вызывает StaticMeshesWithPendingDependencies.Emplace(StaticMesh)
540   Иначе
542     Вызывает RegisteredStaticMesh.Emplace(StaticMesh)
546 Вызывает TRACE_COUNTER_SET(QueuedStaticMeshCompilation, GetNumRemainingMeshes())
```

<a id="sym-1354226"></a>

## FStaticMeshCompilingManager::FinishCompilation

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 549 · function

```
void FStaticMeshCompilingManager::FinishCompilation(TArrayView<UStaticMesh * const> InStaticMeshes,const FFinishCompilationOptions & Options)
```

AST · строки 549–666

```
551 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshCompilingManager::FinishCompilation)
554 Если (!Options.bIncludeDependentMeshes && Algo::NoneOf(InStaticMeshes, &UStaticMesh::IsCompiling))
556   Завершает вызов без значения
559 Вызывает check(IsInGameThread())
561 Объявляет — TArray<UStaticMesh*> PendingStaticMeshes, NextPendingStaticMeshes;
562 Вызывает PendingStaticMeshes.Reserve(InStaticMeshes.Num())
564 Объявляет — auto FilterIntoPendingLists = [this, &PendingStaticMeshes, &NextPendingStaticMeshes, &Options] (TArrayView<UStaticMesh* const> Meshes) { PendingStaticMeshes.SetNum(0, EAllowShrinking::No); NextPendingStaticMeshes.SetNum(0, EAllowShrinking::No); int32 StaticMeshIndex = 0; for (UStaticMesh* StaticMesh : Meshes) { if (RegisteredStaticMesh.Contains(StaticMesh)) { PendingStaticMeshes.AddUnique(StaticMesh); } else if (StaticMeshesWithPendingDependencies.Contains(StaticMesh)) { // Add it to the next wave of meshes to finish NextPendingStaticMeshes.AddUnique(StaticMesh); } if (Options.bIncludeDependentMeshes) { // If we're stalling on the mesh compilation because we're about to edit the mesh, we have to stall on any // compiling mesh that depends on us as well, to make sure we don't write to the mesh while it's being read if (TSet<TWeakObjectPtr<UStaticMesh>>* ReverseLookup = ReverseDependencyLookup.Find(StaticMesh)) { for (TWeakObjectPtr<UStaticMesh>& ReverseDependency : *ReverseLookup) { if (ReverseDependency.IsValid()) { NextPendingStaticMeshes.AddUnique(ReverseDependency.Get()); } } } } } // Recursively filter in all dependencies for (int32 NextPendingIndex = 0; NextPendingIndex < NextPendingStaticMeshes.Num(); ++NextPendingIndex) { UStaticMesh* StaticMesh = NextPendingStaticMeshes[NextPendingIndex]; for (UStaticMesh* Dependency : StaticMesh->GetCachedNaniteAssemblyReferences()) { if (RegisteredStaticMesh.Contains(Dependency)) { PendingStaticMeshes.AddUnique(Dependency); } else if (StaticMeshesWithPendingDependencies.Contains(Dependency)) { NextPendingStaticMeshes.AddUnique(Dependency); } } } if (PendingStaticMeshes.Num() == 0 && NextPendingStaticMeshes.Num() > 0) { PendingStaticMeshes = MoveTemp(NextPendingStaticMeshes); } };
623 Вызывает FilterIntoPendingLists(InStaticMeshes)
624 Цикл с условием — while (PendingStaticMeshes.Num())
626   Операция — class FCompilableStaticMesh : public AsyncCompilationHelpers::TCompilableAsyncTask<FStaticMeshAsyncBuildTask> { public: FCompilableStaticMesh(UStaticMesh* InStaticMesh) : StaticMesh(InStaticMesh) { } FStaticMeshAsyncBuildTask* GetAsyncTask() override { return StaticMesh->AsyncTask.Get(); } UStaticMesh* StaticMesh; FName GetName() override { return StaticMesh->GetOutermost()->GetFName(); } }
643   Объявляет — TArray<FCompilableStaticMesh> CompilableStaticMeshes(PendingStaticMeshes);
644   Объявляет — FObjectCacheContextScope ObjectCacheScope;
645   Вызывает AsyncCompilationHelpers::FinishCompilation( [&CompilableStaticMeshes](int32 Index) -> AsyncCompilationHelpers::ICompilable& { return CompilableStaticMeshes[Index]; }, CompilableStaticMeshes.Num(), LOCTEXT("StaticMeshes", "Static Meshes"), LogStaticMesh, [this](AsyncCompilationHelpers::ICompilable* Object) { UStaticMesh* StaticMesh = static_cast<FCompilableStaticMesh*>(Object)->StaticMesh; PostCompilation(StaticMesh); RegisteredStaticMesh.Remove(StaticMesh); } )
658   Вызывает PostCompilation(PendingStaticMeshes)
660   Объявляет — TArray<UStaticMesh*> Temp = MoveTemp(NextPendingStaticMeshes);
661   Вызывает FilterIntoPendingLists(Temp)
665 Вызывает check(NextPendingStaticMeshes.Num() == 0)
```

<a id="sym-1354227"></a>

## FStaticMeshCompilingManager::FinishCompilation::__anon6ead83c80602

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 566 · function

```
FStaticMeshCompilingManager::FinishCompilation::__anon6ead83c80602(TArrayView<UStaticMesh* const> Meshes)
```

Лямбда AST · строки 566–621

```
565 Захват лямбды — [this, &PendingStaticMeshes, &NextPendingStaticMeshes, &Options]
567 Вызывает PendingStaticMeshes.SetNum(0, EAllowShrinking::No)
568 Вызывает NextPendingStaticMeshes.SetNum(0, EAllowShrinking::No)
570 Объявляет — int32 StaticMeshIndex = 0;
571 Перебор — for (UStaticMesh* StaticMesh : Meshes)
573   Если (RegisteredStaticMesh.Contains(StaticMesh))
575     Вызывает PendingStaticMeshes.AddUnique(StaticMesh)
577   Иначе
577     Если (StaticMeshesWithPendingDependencies.Contains(StaticMesh))
580       Вызывает NextPendingStaticMeshes.AddUnique(StaticMesh)
583   Если (Options.bIncludeDependentMeshes)
587     Если (TSet<TWeakObjectPtr<UStaticMesh>>* ReverseLookup = ReverseDependencyLookup.Find(StaticMesh))
589       Перебор — for (TWeakObjectPtr<UStaticMesh>& ReverseDependency : *ReverseLookup)
591         Если (ReverseDependency.IsValid())
593           Вызывает NextPendingStaticMeshes.AddUnique(ReverseDependency.Get())
601 Цикл — for (int32 NextPendingIndex = 0; NextPendingIndex < NextPendingStaticMeshes.Num(); ++NextPendingIndex)
603   Объявляет — UStaticMesh* StaticMesh = NextPendingStaticMeshes[NextPendingIndex];
604   Перебор — for (UStaticMesh* Dependency : StaticMesh->GetCachedNaniteAssemblyReferences())
606     Если (RegisteredStaticMesh.Contains(Dependency))
608       Вызывает PendingStaticMeshes.AddUnique(Dependency)
610     Иначе
610       Если (StaticMeshesWithPendingDependencies.Contains(Dependency))
612         Вызывает NextPendingStaticMeshes.AddUnique(Dependency)
617 Если (PendingStaticMeshes.Num() == 0 && NextPendingStaticMeshes.Num() > 0)
619   Записывает в PendingStaticMeshes значение MoveTemp(NextPendingStaticMeshes)
```

<a id="sym-1354228"></a>

## FStaticMeshCompilingManager::FinishCompilation::FCompilableStaticMesh::FCompilableStaticMesh

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 629 · function

```
FStaticMeshCompilingManager::FinishCompilation::FCompilableStaticMesh::FCompilableStaticMesh(UStaticMesh * InStaticMesh)
```

AST · строки 629–632

```
630 Инициализирует — : StaticMesh(InStaticMesh)
631 Пустое тело функции.
```

<a id="sym-1354229"></a>

## FStaticMeshCompilingManager::FinishCompilation::FCompilableStaticMesh::GetAsyncTask

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 634 · function

```
FStaticMeshAsyncBuildTask * FStaticMeshCompilingManager::FinishCompilation::FCompilableStaticMesh::GetAsyncTask()
```

Возвращает результат StaticMesh->AsyncTask.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает StaticMesh->AsyncTask.Get()
```

<a id="sym-1354230"></a>

## FStaticMeshCompilingManager::FinishCompilation::FCompilableStaticMesh::GetName

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 640 · function

```
FName FStaticMeshCompilingManager::FinishCompilation::FCompilableStaticMesh::GetName()
```

AST · строки 640–640

```
640 Возвращает StaticMesh->GetOutermost()->GetFName()
```

<a id="sym-1354231"></a>

## FStaticMeshCompilingManager::FinishCompilation::__anon6ead83c80702

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 646 · function

```
AsyncCompilationHelpers::ICompilable & FStaticMeshCompilingManager::FinishCompilation::__anon6ead83c80702(int32 Index)
```

Лямбда AST · строки 646–646

```
646 Захват лямбды — [&CompilableStaticMeshes]
646 Возвращает CompilableStaticMeshes[Index]
```

<a id="sym-1354232"></a>

## FStaticMeshCompilingManager::FinishCompilation::__anon6ead83c80802

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 651 · function

```
FStaticMeshCompilingManager::FinishCompilation::__anon6ead83c80802(AsyncCompilationHelpers::ICompilable* Object)
```

Лямбда AST · строки 651–655

```
650 Захват лямбды — [this]
652 Объявляет — UStaticMesh* StaticMesh = static_cast<FCompilableStaticMesh*>(Object)->StaticMesh;
653 Вызывает PostCompilation(StaticMesh)
654 Вызывает RegisteredStaticMesh.Remove(StaticMesh)
```

<a id="sym-1354233"></a>

## FStaticMeshCompilingManager::FinishCompilationsForGame

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 668 · function

```
void FStaticMeshCompilingManager::FinishCompilationsForGame()
```

AST · строки 668–814

```
670 Если (GetNumRemainingMeshes())
672   Объявляет — FObjectCacheContextScope ObjectCacheScope;
674   Объявляет — const bool bIsPlaying = (GWorld && !GWorld->IsEditorWorld()) || (GEditor && GEditor->PlayWorld && !GEditor->IsSimulateInEditorInProgress());
678   Если (bIsPlaying)
680     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshCompilingManager::FinishCompilationsForGame)
682     Объявляет — const int32 PlayInEditorMode = CVarAsyncStaticMeshPlayInEditorMode.GetValueOnGameThread();
684     Объявляет — const bool bShowDebugDraw = CVarAsyncStaticMeshDebugDraw.GetValueOnGameThread();
686     Объявляет — TSet<const UWorld*> PIEWorlds;
687     Объявляет — TMultiMap<const UWorld*, FBoxSphereBounds> WorldActors;
689     Объявляет — float RadiusScale = CVarAsyncStaticMeshPlayInEditorDistance.GetValueOnGameThread();
690     Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
692       Если (WorldContext.WorldType == EWorldType::PIE || WorldContext.WorldType == EWorldType::Game)
694         Объявляет — UWorld* World = WorldContext.World();
695         Вызывает PIEWorlds.Add(World)
698         Если (PlayInEditorMode == 2)
700           Цикл — for (TActorIterator<APawn> It(World); It; ++It)
702             Объявляет — const APawn* Pawn = *It;
703             Если (Pawn)
705               Объявляет — FBoxSphereBounds ActorBounds;
706               Вызывает Pawn->GetActorBounds(true, ActorBounds.Origin, ActorBounds.BoxExtent)
707               Записывает в ActorBounds.SphereRadius значение ActorBounds.BoxExtent.GetMax() * RadiusScale
708               Вызывает WorldActors.Emplace(World, ActorBounds)
710               Если (bShowDebugDraw)
712                 Вызывает DrawDebugSphere(World, ActorBounds.Origin, ActorBounds.SphereRadius, 10, FColor::White)
720     Объявляет — TSet<UStaticMesh*> StaticMeshToCompile;
721     Объявляет — TArray<FBoxSphereBounds, TInlineAllocator<16>> ActorsBounds;
722     Перебор — for (TWeakObjectPtr<UStaticMesh>& StaticMeshPtr : RegisteredStaticMesh)
724       Если (UStaticMesh* StaticMesh = StaticMeshPtr.Get())
726         Перебор — for (const IStaticMeshComponent* ComponentInterface : ObjectCacheScope.GetContext().GetStaticMeshComponents(StaticMesh))
728           Объявляет — const IPrimitiveComponent* PrimComponentInterface = ComponentInterface->GetPrimitiveComponentInterface();
729           Объявляет — const UPrimitiveComponent* PrimComponent = PrimComponentInterface->GetUObject<UPrimitiveComponent>();
730           Объявляет — bool bHasRelevantCollision = !PrimComponent || (PrimComponent->GetCollisionEnabled() != ECollisionEnabled::NoCollision || PrimComponent->IsNavigationRelevant() || PrimComponent->bAlwaysCreatePhysicsState || PrimComponent->CanCharacterStepUpOn != ECB_No);
732           Если (PIEWorlds.Contains(PrimComponentInterface->GetWorld()) && (PlayInEditorMode == 0 || bHasRelevantCollision))
735             Если (PlayInEditorMode == 2)
737               Объявляет — const FBoxSphereBounds ComponentBounds = PrimComponentInterface->GetBounds().GetBox();
738               Объявляет — const UWorld* ComponentWorld = PrimComponentInterface->GetWorld();
740               Вызывает ActorsBounds.Reset()
741               Вызывает WorldActors.MultiFind(ComponentWorld, ActorsBounds)
743               Объявляет — bool bStaticMeshComponentCollided = false;
744               Если (ActorsBounds.Num())
746                 Перебор — for (const FBoxSphereBounds& ActorBounds : ActorsBounds)
748                   Если (FMath::SphereAABBIntersection(ActorBounds.Origin, ActorBounds.SphereRadius * ActorBounds.SphereRadius, ComponentBounds.GetBox()))
750                     Если (bShowDebugDraw)
752                       Вызывает DrawDebugBox(ComponentWorld, ComponentBounds.Origin, ComponentBounds.BoxExtent, FColor::Red, false, 10.0f)
755                     Объявляет — bool bIsAlreadyInSet = false;
756                     Вызывает StaticMeshToCompile.Add(ComponentInterface->GetStaticMesh(), &bIsAlreadyInSet)
757                     Если (!bIsAlreadyInSet)
759                       Вызывает UE_LOGF( LogStaticMesh, Display, "Waiting on static mesh %ls being ready because it affects collision/navigation and is near a player/bot", *ComponentInterface->GetStaticMesh()->GetFullName() )
766                     Записывает в bStaticMeshComponentCollided значение true
767                     Выходит из ближайшего цикла или switch — break;
772               Если (bShowDebugDraw && !bStaticMeshComponentCollided)
774                 Вызывает DrawDebugBox(ComponentWorld, ComponentBounds.Origin, ComponentBounds.BoxExtent, FColor::Green)
779               Если (!bShowDebugDraw)
781                 Выходит из ближайшего цикла или switch — break;
784             Иначе
786               Объявляет — bool bIsAlreadyInSet = false;
787               Вызывает StaticMeshToCompile.Add(StaticMesh, &bIsAlreadyInSet)
788               Если (!bIsAlreadyInSet)
790                 Если (PlayInEditorMode == 0)
792                   Вызывает UE_LOGF(LogStaticMesh, Display, "Waiting on static mesh %ls being ready before playing", *StaticMesh->GetFullName())
794                 Иначе
796                   Вызывает UE_LOGF(LogStaticMesh, Display, "Waiting on static mesh %ls being ready because it affects collision/navigation", *StaticMesh->GetFullName())
801               Выходит из ближайшего цикла или switch — break;
808     Если (StaticMeshToCompile.Num())
810       Вызывает FinishCompilation(StaticMeshToCompile.Array())
```

<a id="sym-1354234"></a>

## FStaticMeshCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 816 · function

```
void FStaticMeshCompilingManager::FinishAllCompilation()
```

AST с фрагментами · строки 816–846

```
818 Вызывает check(IsInGameThread())
819 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshCompilingManager::FinishAllCompilation)
821 Объявляет — int32 NumRemainingMeshes = GetNumRemainingMeshes();
822 Если (NumRemainingMeshes)
824   Объявляет — TArray<UStaticMesh*> PendingStaticMeshes;
825   Вызывает PendingStaticMeshes.Reserve(NumRemainingMeshes)
827   Объявляет — auto CollectAllValid = [&PendingStaticMeshes](TSet<TWeakObjectPtr<UStaticMesh>>& Set) { for (TWeakObjectPtr<UStaticMesh>& StaticMesh : Set) { if (StaticMesh.IsValid()) { PendingStaticMeshes.Add(StaticMesh.Get()); } } };
838   Вызывает CollectAllValid(RegisteredStaticMesh)
839   Вызывает CollectAllValid(StaticMeshesWithPendingDependencies)
841   Если (!PendingStaticMeshes.IsEmpty())
843     Вызывает FinishCompilation(PendingStaticMeshes)
```

<a id="sym-1354235"></a>

## FStaticMeshCompilingManager::FinishAllCompilation::__anon6ead83c80902

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 828 · function

```
FStaticMeshCompilingManager::FinishAllCompilation::__anon6ead83c80902(TSet<TWeakObjectPtr<UStaticMesh>>& Set)
```

Лямбда AST · строки 828–836

```
827 Захват лямбды — [&PendingStaticMeshes]
829 Перебор — for (TWeakObjectPtr<UStaticMesh>& StaticMesh : Set)
831   Если (StaticMesh.IsValid())
833     Вызывает PendingStaticMeshes.Add(StaticMesh.Get())
```

<a id="sym-1354236"></a>

## FStaticMeshCompilingManager::FinishCompilationForObjects

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 848 · function

```
void FStaticMeshCompilingManager::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

AST · строки 848–874

```
850 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshCompilingManager::FinishCompilationForObjects)
852 Объявляет — TSet<UStaticMesh*> StaticMeshes;
853 Перебор — for (UObject* Object : InObjects)
855   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
857     Вызывает StaticMeshes.Add(StaticMesh)
859   Иначе
859     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Object))
861       Если (StaticMeshComponent->GetStaticMesh())
863         Вызывает StaticMeshes.Add(StaticMeshComponent->GetStaticMesh())
868 Если (StaticMeshes.Num())
870   Объявляет — FFinishCompilationOptions Options;
871   Записывает в Options.bIncludeDependentMeshes значение true
872   Вызывает FinishCompilation(StaticMeshes.Array(), Options)
```

<a id="sym-1354237"></a>

## FStaticMeshCompilingManager::Reschedule

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 876 · function

```
void FStaticMeshCompilingManager::Reschedule()
```

AST · строки 876–957

```
878 Если (RegisteredStaticMesh.Num() > 1)
880   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshCompilingManager::Reschedule)
882   Объявляет — FObjectCacheContextScope ObjectCacheScope;
883   Объявляет — TSet<UStaticMesh*> StaticMeshesToProcess;
884   Перебор — for (TWeakObjectPtr<UStaticMesh>& StaticMesh : RegisteredStaticMesh)
886     Если (StaticMesh.IsValid())
888       Вызывает StaticMeshesToProcess.Add(StaticMesh.Get())
892   Объявляет — TMap<UStaticMesh*, float> DistanceToEditingViewport;
894   Если (StaticMeshesToProcess.Num() > 1)
896     Объявляет — const int32 NumViews = IStreamingManager::Get().GetNumViews();
898     Объявляет — const FStreamingViewInfo* BestViewInfo = nullptr;
899     Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViews; ++ViewIndex)
901       Объявляет — const FStreamingViewInfo& ViewInfo = IStreamingManager::Get().GetViewInformation(ViewIndex);
902       Если (BestViewInfo == nullptr || ViewInfo.BoostFactor > BestViewInfo->BoostFactor)
904         Записывает в BestViewInfo значение &ViewInfo
908     Объявляет — const FVector Location = BestViewInfo ? BestViewInfo->ViewOrigin : FVector(0.0f, 0.0f, 0.0f);
910     Перебор — for (UStaticMesh* StaticMesh : StaticMeshesToProcess)
912       Объявляет — float NearestStaticMeshDistance = FLT_MAX;
913       Перебор — for (const IStaticMeshComponent* StaticMeshComponent : ObjectCacheScope.GetContext().GetStaticMeshComponents(StaticMesh))
915         Объявляет — const IPrimitiveComponent* PrimitiveComponent = StaticMeshComponent->GetPrimitiveComponentInterface();
916         Если (PrimitiveComponent->IsRegistered())
918           Объявляет — FVector ComponentLocation = PrimitiveComponent->GetTransform().GetLocation();
919           Объявляет — float ComponentDistance = Location.Dist(ComponentLocation, Location);
920           Если (ComponentDistance < NearestStaticMeshDistance)
922             Записывает в NearestStaticMeshDistance значение ComponentDistance
927       Если (NearestStaticMeshDistance != FLT_MAX)
929         Вызывает DistanceToEditingViewport.Add(StaticMesh, NearestStaticMeshDistance)
935   Если (DistanceToEditingViewport.Num())
937     Если (FQueuedThreadPoolDynamicWrapper* QueuedThreadPool = (FQueuedThreadPoolDynamicWrapper*)GetThreadPool())
939       Вызывает QueuedThreadPool->Sort( [&DistanceToEditingViewport](const IQueuedWork* Lhs, const IQueuedWork* Rhs) { const FStaticMeshAsyncBuildTask* TaskA = (const FStaticMeshAsyncBuildTask*)Lhs; const FStaticMeshAsyncBuildTask* TaskB = (const FStaticMeshAsyncBuildTask*)Rhs; const float* ResultA = DistanceToEditingViewport.Find(TaskA->StaticMesh); const float* ResultB = DistanceToEditingViewport.Find(TaskB->StaticMesh); const float FinalResultA = ResultA ? *ResultA : FLT_MAX; const float FinalResultB = ResultB ? *ResultB : FLT_MAX; return FinalResultA < FinalResultB; } )
```

<a id="sym-1354238"></a>

## FStaticMeshCompilingManager::Reschedule::__anon6ead83c80a02

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 941 · function

```
FStaticMeshCompilingManager::Reschedule::__anon6ead83c80a02(const IQueuedWork* Lhs, const IQueuedWork* Rhs)
```

Лямбда AST · строки 941–951

```
940 Захват лямбды — [&DistanceToEditingViewport]
942 Объявляет — const FStaticMeshAsyncBuildTask* TaskA = (const FStaticMeshAsyncBuildTask*)Lhs;
943 Объявляет — const FStaticMeshAsyncBuildTask* TaskB = (const FStaticMeshAsyncBuildTask*)Rhs;
945 Объявляет — const float* ResultA = DistanceToEditingViewport.Find(TaskA->StaticMesh);
946 Объявляет — const float* ResultB = DistanceToEditingViewport.Find(TaskB->StaticMesh);
948 Объявляет — const float FinalResultA = ResultA ? *ResultA : FLT_MAX;
949 Объявляет — const float FinalResultB = ResultB ? *ResultB : FLT_MAX;
950 Возвращает FinalResultA < FinalResultB
```

<a id="sym-1354239"></a>

## FStaticMeshCompilingManager::ProcessStaticMeshes

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 959 · function

```
void FStaticMeshCompilingManager::ProcessStaticMeshes(bool bLimitExecutionTime,int32 MinBatchSize)
```

AST · строки 959–1012

```
961 Объявляет — using namespace StaticMeshCompilingManagerImpl;
962 Вызывает LLM_SCOPE(ELLMTag::StaticMesh)
963 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshCompilingManager::ProcessStaticMeshes)
964 Объявляет — const int32 NumRemainingMeshes = GetNumRemainingMeshes();
966 Объявляет — const int32 MaxMeshUpdatesPerFrame = bLimitExecutionTime ? FMath::Max(64, NumRemainingMeshes / 10) : INT32_MAX;
968 Объявляет — FObjectCacheContextScope ObjectCacheScope;
969 Если (NumRemainingMeshes && NumRemainingMeshes >= MinBatchSize)
971   Объявляет — TSet<UStaticMesh*> StaticMeshesToProcess;
972   Перебор — for (TWeakObjectPtr<UStaticMesh>& StaticMesh : RegisteredStaticMesh)
974     Если (StaticMesh.IsValid())
976       Вызывает StaticMeshesToProcess.Add(StaticMesh.Get())
981   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessFinishedStaticMeshes)
983   Объявляет — const double TickStartTime = FPlatformTime::Seconds();
985   Объявляет — TSet<TWeakObjectPtr<UStaticMesh>> StaticMeshesToPostpone;
986   Объявляет — TArray<UStaticMesh*> ProcessedStaticMeshes;
987   Если (StaticMeshesToProcess.Num())
989     Перебор — for (UStaticMesh* StaticMesh : StaticMeshesToProcess)
991       Объявляет — const bool bHasMeshUpdateLeft = ProcessedStaticMeshes.Num() <= MaxMeshUpdatesPerFrame;
992       Если (bHasMeshUpdateLeft && StaticMesh->IsAsyncTaskComplete())
994         Вызывает PostCompilation(StaticMesh)
995         Вызывает ProcessedStaticMeshes.Add(StaticMesh)
997       Иначе
999         Вызывает StaticMeshesToPostpone.Emplace(StaticMesh)
1004   Записывает в RegisteredStaticMesh значение MoveTemp(StaticMeshesToPostpone)
1006   Если (ProcessedStaticMeshes.Num())
1008     Вызывает PostCompilation(ProcessedStaticMeshes)
```

<a id="sym-1354240"></a>

## FStaticMeshCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/StaticMeshCompiler.cpp, строка 1014 · function

```
void FStaticMeshCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime)
```

AST · строки 1014–1024

```
1016 Объявляет — FObjectCacheContextScope ObjectCacheScope;
1017 Вызывает FinishCompilationsForGame()
1019 Вызывает Reschedule()
1021 Вызывает ProcessStaticMeshes(bLimitExecutionTime)
1023 Вызывает UpdateCompilationNotification()
```

<a id="sym-1354241"></a>

## GetStaticLightingVertex

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 29 · function

```
void GetStaticLightingVertex(const FPositionVertexBuffer & PositionVertexBuffer,const FStaticMeshVertexBuffer & VertexBuffer,uint32 VertexIndex,const FMatrix & LocalToWorld,const FMatrix & LocalToWorldInverseTranspose,FStaticLightingVertex & OutVertex)
```

AST · строки 29–48

```
38 Записывает в OutVertex.WorldPosition значение LocalToWorld.TransformPosition((FVector)PositionVertexBuffer.VertexPosition(VertexIndex))
39 Записывает в OutVertex.WorldTangentX значение LocalToWorld.TransformVector((FVector4)VertexBuffer.VertexTangentX(VertexIndex)).GetSafeNormal()
40 Записывает в OutVertex.WorldTangentY значение LocalToWorld.TransformVector((FVector)VertexBuffer.VertexTangentY(VertexIndex)).GetSafeNormal()
41 Записывает в OutVertex.WorldTangentZ значение LocalToWorldInverseTranspose.TransformVector((FVector4)VertexBuffer.VertexTangentZ(VertexIndex)).GetSafeNormal()
43 Вызывает checkSlow(VertexBuffer.GetNumTexCoords() <= UE_ARRAY_COUNT(OutVertex.TextureCoordinates))
44 Цикл — for(uint32 LightmapTextureCoordinateIndex = 0;LightmapTextureCoordinateIndex < VertexBuffer.GetNumTexCoords();LightmapTextureCoordinateIndex++)
46   Записывает в OutVertex.TextureCoordinates[LightmapTextureCoordinateIndex] значение FVector2D(VertexBuffer.GetVertexUV(VertexIndex,LightmapTextureCoordinateIndex))
```

<a id="sym-1354242"></a>

## FStaticMeshStaticLightingMesh::FStaticMeshStaticLightingMesh

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 52 · function

```
FStaticMeshStaticLightingMesh::FStaticMeshStaticLightingMesh(const UStaticMeshComponent * InPrimitive,int32 InLODIndex,const TArray<ULightComponent * > & InRelevantLights)
```

AST · строки 52–77

```
52 Инициализирует — : FStaticLightingMesh( InPrimitive->GetStaticMesh()->GetRenderData()->LODResources[InLODIndex].GetNumTriangles(), InPrimitive->GetStaticMesh()->GetRenderData()->LODResources[InLODIndex].GetNumTriangles(), InPrimitive->GetStaticMesh()->GetRenderData()->LODResources[InLODIndex].GetNumVertices(), InPrimitive->GetStaticMesh()->GetRenderData()->LODResources[InLODIndex].GetNumVertices(), 0, !!(InPrimitive->CastShadow | InPrimitive->bCastHiddenShadow), false, InRelevantLights, InPrimitive, InPrimitive->Bounds.GetBox(), InPrimitive->GetStaticMesh()->GetLightingGuid(), InPrimitive->LODData[InLODIndex].MapBuildDataId ), LODIndex(InLODIndex), StaticMesh(InPrimitive->GetStaticMesh()), Primitive(InPrimitive), LODRenderData(&InPrimitive->GetStaticMesh()->GetRenderData()->LODResources[InLODIndex]), bReverseWinding(InPrimitive->GetComponentTransform().GetDeterminant() < 0.0f)
73 Записывает в LODIndexBuffer значение LODRenderData->IndexBuffer.GetArrayView()
76 Вызывает SetLocalToWorld(InPrimitive->GetRenderMatrix())
```

<a id="sym-1354243"></a>

## FStaticMeshStaticLightingMesh::FStaticMeshStaticLightingMesh

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 79 · function

```
FStaticMeshStaticLightingMesh::FStaticMeshStaticLightingMesh()
```

AST · строки 79–86

```
80 Инициализирует — : LODIndex(0) , StaticMesh(nullptr) , Primitive(nullptr) , LODRenderData(nullptr) , bReverseWinding(0)
85 Пустое тело функции.
```

<a id="sym-1354244"></a>

## FStaticMeshStaticLightingMesh::SetLocalToWorld

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 93 · function

```
void FStaticMeshStaticLightingMesh::SetLocalToWorld(const FMatrix & InLocalToWorld)
```

AST · строки 93–98

```
95 Записывает в LocalToWorld значение InLocalToWorld
96 Записывает в LocalToWorldInverseTranspose значение LocalToWorld.InverseFast().GetTransposed()
97 Записывает в LocalToWorldDeterminant значение LocalToWorld.Determinant()
```

<a id="sym-1354245"></a>

## FStaticMeshStaticLightingMesh::GetTriangle

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 104 · function

```
void FStaticMeshStaticLightingMesh::GetTriangle(int32 TriangleIndex,FStaticLightingVertex & OutV0,FStaticLightingVertex & OutV1,FStaticLightingVertex & OutV2) const
```

AST · строки 104–116

```
107 Объявляет — const uint32 I0 = LODIndexBuffer[TriangleIndex * 3 + 0];
108 Объявляет — const uint32 I1 = LODIndexBuffer[TriangleIndex * 3 + (bReverseWinding ? 2 : 1)];
109 Объявляет — const uint32 I2 = LODIndexBuffer[TriangleIndex * 3 + (bReverseWinding ? 1 : 2)];
112 Вызывает check(LODRenderData)
113 Вызывает GetStaticLightingVertex(LODRenderData->VertexBuffers.PositionVertexBuffer,LODRenderData->VertexBuffers.StaticMeshVertexBuffer,I0,LocalToWorld,LocalToWorldInverseTranspose,OutV0)
114 Вызывает GetStaticLightingVertex(LODRenderData->VertexBuffers.PositionVertexBuffer,LODRenderData->VertexBuffers.StaticMeshVertexBuffer,I1,LocalToWorld,LocalToWorldInverseTranspose,OutV1)
115 Вызывает GetStaticLightingVertex(LODRenderData->VertexBuffers.PositionVertexBuffer,LODRenderData->VertexBuffers.StaticMeshVertexBuffer,I2,LocalToWorld,LocalToWorldInverseTranspose,OutV2)
```

<a id="sym-1354246"></a>

## FStaticMeshStaticLightingMesh::GetTriangleIndices

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 118 · function

```
void FStaticMeshStaticLightingMesh::GetTriangleIndices(int32 TriangleIndex,int32 & OutI0,int32 & OutI1,int32 & OutI2) const
```

AST · строки 118–124

```
121 Записывает в OutI0 значение LODIndexBuffer[TriangleIndex * 3 + 0]
122 Записывает в OutI1 значение LODIndexBuffer[TriangleIndex * 3 + (bReverseWinding ? 2 : 1)]
123 Записывает в OutI2 значение LODIndexBuffer[TriangleIndex * 3 + (bReverseWinding ? 1 : 2)]
```

<a id="sym-1354247"></a>

## FStaticMeshStaticLightingMesh::ShouldCastShadow

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 126 · function

```
bool FStaticMeshStaticLightingMesh::ShouldCastShadow(ULightComponent * Light,const FStaticLightingMapping * Receiver) const
```

AST · строки 126–137

```
129 Если (OtherLODs.Contains(Receiver->Mesh))
131   Возвращает false
133 Иначе
135   Возвращает FStaticLightingMesh::ShouldCastShadow(Light,Receiver)
```

<a id="sym-1354248"></a>

## FStaticMeshStaticLightingMesh::IsTriangleCastingShadow

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 140 · function

```
bool FStaticMeshStaticLightingMesh::IsTriangleCastingShadow(uint32 TriangleIndex) const
```

AST · строки 140–155

```
142 Вызывает check(LODRenderData)
145 Цикл — for ( int32 SectionIndex = 0 ; SectionIndex < LODRenderData->Sections.Num() ; ++SectionIndex )
147   Объявляет — const FStaticMeshSection& Section = LODRenderData->Sections[ SectionIndex ];
148   Если ( ( TriangleIndex >= Section.FirstIndex / 3 ) && ( TriangleIndex < Section.FirstIndex / 3 + Section.NumTriangles ) )
150     Возвращает Section.bCastShadow
154 Возвращает true
```

<a id="sym-1354249"></a>

## FStaticMeshStaticLightingMesh::IsControllingShadowPerElement

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 158 · function

```
bool FStaticMeshStaticLightingMesh::IsControllingShadowPerElement() const
```

AST · строки 158–170

```
160 Вызывает check(LODRenderData)
162 Цикл — for ( int32 SectionIndex = 0 ; SectionIndex < LODRenderData->Sections.Num() ; ++SectionIndex )
164   Если ( !LODRenderData->Sections[ SectionIndex ].bCastShadow )
166     Возвращает true
169 Возвращает false
```

<a id="sym-1354250"></a>

## FStaticMeshStaticLightingMesh::IsUniformShadowCaster

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 172 · function

```
bool FStaticMeshStaticLightingMesh::IsUniformShadowCaster() const
```

AST · строки 172–176

```
175 Возвращает OtherLODs.Num() == 0 && FStaticLightingMesh::IsUniformShadowCaster()
```

<a id="sym-1354251"></a>

## FStaticMeshStaticLightingMesh::IntersectLightRay

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 180 · function

```
FLightRayIntersection FStaticMeshStaticLightingMesh::IntersectLightRay(const FVector & Start,const FVector & End,bool bFindNearestIntersection) const
```

AST · строки 180–204

```
183 Объявляет — FHitResult Result(1.0f);
186 Объявляет — FHitResult NewHitInfo;
187 Объявляет — FCollisionQueryParams NewTraceParams( SCENE_QUERY_STAT(FStaticMeshStaticLightingMesh_IntersectLightRay), true );
188 Объявляет — UStaticMeshComponent* StaticMeshComp = const_cast<UStaticMeshComponent*>(Primitive);
189 Объявляет — const bool bIntersects = StaticMeshComp->LineTraceComponent( Result, Start, End, NewTraceParams );
192 Объявляет — FStaticLightingVertex IntersectionVertex;
193 Если (bIntersects)
195   Записывает в IntersectionVertex.WorldPosition значение Result.Location
196   Записывает в IntersectionVertex.WorldTangentZ значение Result.Normal
198 Иначе
200   Записывает в IntersectionVertex.WorldPosition значение FVector(0,0,0)
201   Записывает в IntersectionVertex.WorldTangentZ значение FVector(0,0,1)
203 Возвращает FLightRayIntersection(bIntersects,IntersectionVertex)
```

<a id="sym-1354252"></a>

## FStaticMeshStaticLightingTextureMapping::FStaticMeshStaticLightingTextureMapping

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 207 · function

```
FStaticMeshStaticLightingTextureMapping::FStaticMeshStaticLightingTextureMapping(UStaticMeshComponent * InPrimitive,int32 InLODIndex,FStaticLightingMesh * InMesh,int32 InSizeX,int32 InSizeY,int32 InLightmapTextureCoordinateIndex,bool bPerformFullQualityRebuild)
```

AST · строки 207–225

```
215 Инициализирует — : FStaticLightingTextureMapping( InMesh, InPrimitive, InSizeX, InSizeY, InLightmapTextureCoordinateIndex ), Primitive(InPrimitive), LODIndex(InLODIndex)
225 Пустое тело функции.
```

<a id="sym-1354253"></a>

## FStaticMeshStaticLightingTextureMapping::Serialize

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 228 · function

```
void FStaticMeshStaticLightingTextureMapping::Serialize(FArchive & Ar)
```

AST · строки 228–237

```
230 Вызывает FStaticLightingTextureMapping::Serialize(Ar)
232 Объявляет — FSoftObjectPath PrimitivePath(Primitive.Get());
233 Операция — Ar << PrimitivePath
234 Записывает в Primitive значение TWeakObjectPtr<UStaticMeshComponent>(Cast<UStaticMeshComponent>(PrimitivePath.ResolveObject()))
236 Операция — Ar << LODIndex
```

<a id="sym-1354254"></a>

## FStaticMeshStaticLightingTextureMapping::Apply

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 240 · function

```
void FStaticMeshStaticLightingTextureMapping::Apply(FQuantizedLightmapData * QuantizedData,const TMap<ULightComponent *,FShadowMapData2D * > & ShadowMapData,const FStaticLightingBuildContext * LightingContext)
```

AST · строки 240–333

```
242 Объявляет — const bool bUseVirtualTextures = UseVirtualTextureLightmap(GMaxRHIShaderPlatform);
244 Объявляет — UStaticMeshComponent* StaticMeshComponent = Primitive.Get();
246 Если (StaticMeshComponent && StaticMeshComponent->GetOwner() && StaticMeshComponent->GetOwner()->GetLevel())
249   Вызывает check(!StaticMeshComponent->IsRenderStateCreated())
253   Вызывает check(StaticMeshComponent->GetSceneData().AttachmentCounter.GetValue() == 0)
256   Объявляет — const bool bLODDataCountChanged = StaticMeshComponent->SetLODDataCount(LODIndex + 1, StaticMeshComponent->GetStaticMesh()->GetNumLODs());
257   Если (bLODDataCountChanged)
259     Вызывает StaticMeshComponent->MarkPackageDirty()
262   Объявляет — FStaticMeshComponentLODInfo& ComponentLODInfo = StaticMeshComponent->LODData[LODIndex];
265   Если (ComponentLODInfo.CreateMapBuildDataId(LODIndex))
267     Вызывает StaticMeshComponent->MarkPackageDirty()
270   Объявляет — ELightMapPaddingType PaddingType = GAllowLightmapPadding ? LMPT_NormalPadding : LMPT_NoPadding;
271   Объявляет — const bool bHasNonZeroData = (QuantizedData != NULL && QuantizedData->HasNonZeroData());
273   Объявляет — UMapBuildDataRegistry* Registry = LightingContext->GetOrCreateRegistryForActor(StaticMeshComponent->GetOwner());
274   Объявляет — FMeshMapBuildData& MeshBuildData = Registry->AllocateMeshBuildData(ComponentLODInfo.MapBuildDataId, true);
279   Объявляет — const bool bNeedsLightMap = bHasNonZeroData || ShadowMapData.Num() > 0 || Mesh->RelevantLightsGuid.Num() > 0 || (QuantizedData != NULL && QuantizedData->bHasSkyShadowing);
280   Если (bNeedsLightMap)
283     Объявляет — TMap<ULightComponent*, FShadowMapData2D*> EmptyShadowMapData;
284     Записывает в MeshBuildData.LightMap значение FLightMap2D::AllocateLightMap( Registry, QuantizedData, bUseVirtualTextures ? ShadowMapData : EmptyShadowMapData, StaticMeshComponent->Bounds, PaddingType, LMF_Streamed )
293   Иначе
295     Записывает в MeshBuildData.LightMap значение NULL
298   Если (ShadowMapData.Num() > 0 && !bUseVirtualTextures)
300     Записывает в MeshBuildData.ShadowMap значение FShadowMap2D::AllocateShadowMap( Registry, ShadowMapData, StaticMeshComponent->Bounds, PaddingType, SMF_Streamed )
308   Иначе
310     Записывает в MeshBuildData.ShadowMap значение NULL
316   Цикл — for(int32 LightIndex = 0;LightIndex < Mesh->RelevantLightsGuid.Num();LightIndex++)
318     Объявляет — FGuid LightGuid = Mesh->RelevantLightsGuid[LightIndex];
321     Объявляет — const bool bIsInLightMap = MeshBuildData.LightMap && MeshBuildData.LightMap->LightGuids.Contains(LightGuid);
324     Объявляет — const bool bIsInShadowMap = MeshBuildData.ShadowMap && MeshBuildData.ShadowMap->LightGuids.Contains(LightGuid);
327     Если (!bIsInLightMap && !bIsInShadowMap)
329       Вызывает MeshBuildData.IrrelevantLights.AddUnique(LightGuid)
```

<a id="sym-1354255"></a>

## UStaticMeshComponent::GetStaticLightingInfo

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 335 · function

```
void UStaticMeshComponent::GetStaticLightingInfo(FStaticLightingPrimitiveInfo & OutPrimitiveInfo,const TArray<ULightComponent * > & InRelevantLights,const FLightingBuildOptions & Options)
```

AST · строки 335–403

```
337 Если ( HasValidSettingsForStaticLighting(false) )
339   Объявляет — int32 BaseLightMapWidth = 0;
340   Объявляет — int32 BaseLightMapHeight = 0;
341   Вызывает GetLightMapResolution( BaseLightMapWidth, BaseLightMapHeight )
343   Объявляет — TArray<FStaticMeshStaticLightingMesh*> StaticLightingMeshes;
344   Объявляет — bool bCanLODsShareStaticLighting = GetStaticMesh()->CanLODsShareStaticLighting();
345   Объявляет — int32 NumLODs = bCanLODsShareStaticLighting ? 1 : GetStaticMesh()->GetRenderData()->LODResources.Num();
346   Цикл — for(int32 LODIndex = 0;LODIndex < NumLODs;LODIndex++)
348     Объявляет — const FStaticMeshLODResources& LODRenderData = GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
350     Объявляет — bool bValidTextureMap;
351     Если ( (BaseLightMapWidth > 0) && (BaseLightMapHeight > 0) && GetStaticMesh()->GetLightMapCoordinateIndex() >= 0 && (uint32)GetStaticMesh()->GetLightMapCoordinateIndex() < LODRenderData.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords())
355       Записывает в bValidTextureMap значение true
357     Иначе
359       Записывает в bValidTextureMap значение false
362     Если (bValidTextureMap)
365       Вызывает UpdateStaticLightingData()
366       Вызывает UpdateMapBuildDataId()
369       Объявляет — FStaticMeshStaticLightingMesh* StaticLightingMesh = AllocateStaticLightingMesh(LODIndex,InRelevantLights);
370       Вызывает OutPrimitiveInfo.Meshes.Add(StaticLightingMesh)
371       Вызывает StaticLightingMeshes.Add(StaticLightingMesh)
374       Объявляет — const int32 LightMapWidth = LODIndex > 0 ? FMath::Max(BaseLightMapWidth / (2 << (LODIndex - 1)), 32) : BaseLightMapWidth;
375       Объявляет — const int32 LightMapHeight = LODIndex > 0 ? FMath::Max(BaseLightMapHeight / (2 << (LODIndex - 1)), 32) : BaseLightMapHeight;
377       Если (GetLightmapType() == ELightmapType::ForceVolumetric)
379         Вызывает OutPrimitiveInfo.Mappings.Add(new FStaticLightingGlobalVolumeMapping( StaticLightingMesh,this,LightMapWidth,LightMapHeight, GetStaticMesh()->GetLightMapCoordinateIndex()))
382       Иначе
385         Вызывает OutPrimitiveInfo.Mappings.Add(new FStaticMeshStaticLightingTextureMapping( this,LODIndex,StaticLightingMesh,LightMapWidth,LightMapHeight, GetStaticMesh()->GetLightMapCoordinateIndex(),true))
392   Цикл — for(int32 MeshIndex = 0;MeshIndex < StaticLightingMeshes.Num();MeshIndex++)
394     Цикл — for(int32 OtherMeshIndex = 0;OtherMeshIndex < StaticLightingMeshes.Num();OtherMeshIndex++)
396       Если (MeshIndex != OtherMeshIndex)
398         Вызывает StaticLightingMeshes[MeshIndex]->OtherLODs.Add(StaticLightingMeshes[OtherMeshIndex])
```

<a id="sym-1354256"></a>

## UStaticMeshComponent::AddMapBuildDataGUIDs

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 405 · function

```
void UStaticMeshComponent::AddMapBuildDataGUIDs(TSet<FGuid> & InGUIDs) const
```

AST · строки 405–411

```
407 Перебор — for (const FStaticMeshComponentLODInfo& ComponentLODInfo : LODData)
409   Вызывает InGUIDs.Add(ComponentLODInfo.MapBuildDataId)
```

<a id="sym-1354257"></a>

## UStaticMeshComponent::GetStaticLightingType

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 415 · function

```
ELightMapInteractionType UStaticMeshComponent::GetStaticLightingType() const
```

AST · строки 415–451

```
417 Объявляет — ELightMapInteractionType InteractionType = LMIT_None;
419 Объявляет — bool bUseTextureMap = false;
420 Если ( HasValidSettingsForStaticLighting(false) )
422   Если (GetLightmapType() == ELightmapType::ForceVolumetric)
424     Записывает в InteractionType значение LMIT_GlobalVolume
426   Иначе
429     Цикл — for(int32 LODIndex = 0;LODIndex < GetStaticMesh()->GetRenderData()->LODResources.Num();LODIndex++)
431       Объявляет — const FStaticMeshLODResources& LODRenderData = GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
434       Объявляет — int32 LightMapWidth = 0;
435       Объявляет — int32 LightMapHeight = 0;
436       Вызывает GetLightMapResolution( LightMapWidth, LightMapHeight )
438       Если ((LightMapWidth > 0) && (LightMapHeight > 0) && (GetStaticMesh()->GetLightMapCoordinateIndex() >= 0) && ((uint32)GetStaticMesh()->GetLightMapCoordinateIndex() < LODRenderData.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords()) )
443         Записывает в InteractionType значение LMIT_Texture
444         Выходит из ближайшего цикла или switch — break;
450 Возвращает InteractionType
```

<a id="sym-1354258"></a>

## UStaticMeshComponent::IsPrecomputedLightingValid

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 453 · function

```
bool UStaticMeshComponent::IsPrecomputedLightingValid() const
```

AST · строки 453–471

```
455 Если (GetLightmapType() == ELightmapType::ForceVolumetric)
458   Возвращает true
461 Если (LODData.Num() > 0)
463   Возвращает GetMeshMapBuildData(LODData[0]) != NULL
466 Ветка препроцессора — #if WITH_EDITOR
467   Возвращает FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData(this, MinLOD) != nullptr
468   Ветка препроцессора — #else
469     Возвращает false
```

<a id="sym-1354259"></a>

## UStaticMeshComponent::GetEmissiveBoost

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 473 · function

```
float UStaticMeshComponent::GetEmissiveBoost(int32 ElementIndex) const
```

AST · строки 473–476

```
475 Возвращает LightmassSettings.EmissiveBoost
```

<a id="sym-1354260"></a>

## UStaticMeshComponent::GetDiffuseBoost

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 478 · function

```
float UStaticMeshComponent::GetDiffuseBoost(int32 ElementIndex) const
```

AST · строки 478–481

```
480 Возвращает LightmassSettings.DiffuseBoost
```

<a id="sym-1354261"></a>

## UStaticMeshComponent::AllocateStaticLightingMesh

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 483 · function

```
FStaticMeshStaticLightingMesh * UStaticMeshComponent::AllocateStaticLightingMesh(int32 LODIndex,const TArray<ULightComponent * > & InRelevantLights)
```

AST · строки 483–486

```
485 Возвращает new FStaticMeshStaticLightingMesh(this,LODIndex,InRelevantLights)
```

<a id="sym-1354262"></a>

## UStaticMeshComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 488 · function

```
void UStaticMeshComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

AST · строки 488–519

```
490 Ветка препроцессора — #if WITH_EDITOR
492   Если (!IsCompiling() && HasStaticLighting() && HasValidSettingsForStaticLighting(false))
494     Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentUnregistered.Broadcast(this)
499 Вызывает Modify(true)
501 Вызывает Super::InvalidateLightingCacheDetailed(bInvalidateBuildEnqueuedLighting, bTranslationOnly)
503 Цикл — for(int32 i = 0; i < LODData.Num(); i++)
505   Объявляет — FStaticMeshComponentLODInfo& LODDataElement = LODData[i];
506   Вызывает LODDataElement.OriginalMapBuildDataId.Invalidate()
507   Вызывает LODDataElement.MapBuildDataId.Invalidate()
510 Ветка препроцессора — #if WITH_EDITOR
512   Если (!IsCompiling() && HasStaticLighting() && HasValidSettingsForStaticLighting(false))
514     Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentRegistered.Broadcast(this)
518 Вызывает MarkRenderStateDirty()
```

<a id="sym-1354263"></a>

## UStaticMeshComponent::AdditionalStatObject

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 521 · function

```
UObject const * UStaticMeshComponent::AdditionalStatObject() const
```

Возвращает результат GetStaticMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает GetStaticMesh()
```

<a id="sym-1354264"></a>

## UStaticMeshComponent::SetStaticLightingMapping

Source/Runtime/Engine/Private/StaticMeshLight.cpp, строка 526 · function

```
bool UStaticMeshComponent::SetStaticLightingMapping(bool bTextureMapping,int32 ResolutionToUse)
```

AST · строки 526–649

```
528 Объявляет — bool bSuccessful = false;
529 Если (GetStaticMesh())
531   Если (bTextureMapping == true)
534     Если (ResolutionToUse == 0)
536       Если (bOverrideLightMapRes == true)
540         Если (OverriddenLightMapRes == 0)
543           Если (GetStaticMesh()->GetLightMapResolution() != 0)
546             Записывает в bOverrideLightMapRes значение false
547             Записывает в bSuccessful значение true
549           Иначе
552             Объявляет — int32 TempInt = 0;
553             Вызывает verify(GConfig->GetInt(TEXT("DevOptions.StaticLighting"), TEXT("DefaultStaticMeshLightingRes"), TempInt, GLightmassIni))
554             Записывает в OverriddenLightMapRes значение TempInt
555             Записывает в bSuccessful значение true
558         Иначе
563       Иначе
566         Если (GetStaticMesh()->GetLightMapResolution() == 0)
569           Если (OverriddenLightMapRes != 0)
572             Записывает в bOverrideLightMapRes значение true
573             Записывает в bSuccessful значение true
575           Иначе
578             Объявляет — int32 TempInt = 0;
579             Вызывает verify(GConfig->GetInt(TEXT("DevOptions.StaticLighting"), TEXT("DefaultStaticMeshLightingRes"), TempInt, GLightmassIni))
580             Записывает в OverriddenLightMapRes значение TempInt
581             Записывает в bOverrideLightMapRes значение true
582             Записывает в bSuccessful значение true
585         Иначе
591     Иначе
594       Записывает в OverriddenLightMapRes значение ResolutionToUse
595       Записывает в bOverrideLightMapRes значение true
596       Записывает в bSuccessful значение true
599   Иначе
602     Если (bOverrideLightMapRes == true)
604       Если (OverriddenLightMapRes != 0)
607         Если (GetStaticMesh()->GetLightMapResolution() == 0)
610           Записывает в bOverrideLightMapRes значение false
611           Записывает в bSuccessful значение true
613         Иначе
616           Записывает в OverriddenLightMapRes значение 0
617           Записывает в bSuccessful значение true
620       Иначе
625     Иначе
628       Если (GetStaticMesh()->GetLightMapResolution() != 0)
631         Записывает в OverriddenLightMapRes значение 0
632         Записывает в bOverrideLightMapRes значение true
633         Записывает в bSuccessful значение true
635       Иначе
643 Если (bSuccessful == true)
645   Вызывает MarkPackageDirty()
648 Возвращает bSuccessful
```

<a id="sym-1354265"></a>

## FStaticMeshComponentRecreateRenderStateContext::FStaticMeshComponentRecreateRenderStateContext

Source/Runtime/Engine/Private/StaticMeshResources.cpp, строка 15 · function

```
FStaticMeshComponentRecreateRenderStateContext::FStaticMeshComponentRecreateRenderStateContext(UStaticMesh * InStaticMesh,bool InUnbuildLighting,bool InRefreshBounds)
```

AST · строки 15–18

```
16 Инициализирует — : FStaticMeshComponentRecreateRenderStateContext(TArray<UStaticMesh*>{ InStaticMesh }, InUnbuildLighting, InRefreshBounds)
17 Пустое тело функции.
```

<a id="sym-1354266"></a>

## FStaticMeshComponentRecreateRenderStateContext::FStaticMeshComponentRecreateRenderStateContext

Source/Runtime/Engine/Private/StaticMeshResources.cpp, строка 20 · function

```
FStaticMeshComponentRecreateRenderStateContext::FStaticMeshComponentRecreateRenderStateContext(const TArray<UStaticMesh * > & InStaticMeshes,bool InUnbuildLighting,bool InRefreshBounds)
```

AST · строки 20–68

```
21 Инициализирует — : bUnbuildLighting(InUnbuildLighting) , bRefreshBounds(InRefreshBounds)
24 Вызывает StaticMeshComponents.Reserve(InStaticMeshes.Num())
25 Перебор — for (UStaticMesh* StaticMesh : InStaticMeshes)
27   Если (StaticMesh)
29     Вызывает StaticMeshComponents.Add(StaticMesh)
33 Если (StaticMeshComponents.Num())
35   Объявляет — TSet<FSceneInterface*> Scenes;
37   Объявляет — FObjectCacheContextScope ObjectCacheScope;
38   Цикл — for (auto It = StaticMeshComponents.CreateIterator(); It; ++It)
40     Перебор — for (IStaticMeshComponent* Component : ObjectCacheScope.GetContext().GetStaticMeshComponents((UStaticMesh*)It.Key()))
42       Объявляет — IPrimitiveComponent* PrimitiveComponent = Component->GetPrimitiveComponentInterface();
44       Если (PrimitiveComponent->IsRenderStateCreated())
46         Вызывает check(PrimitiveComponent->IsRegistered())
47         Вызывает PrimitiveComponent->DestroyRenderState()
49         Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitiveComponent->GetUObject()))
51           Вызывает It.Value().UStaticMeshComponents.Add(StaticMeshComponent)
53         Вызывает It.Value().IStaticMeshComponents.Add(Component)
54         Вызывает Scenes.Add(PrimitiveComponent->GetScene())
59   Если (Scenes.Num())
61     Вызывает UpdateAllPrimitiveSceneInfosForScenes(MoveTemp(Scenes))
65     Вызывает FlushRenderingCommands()
```

<a id="sym-1354267"></a>

## FStaticMeshComponentRecreateRenderStateContext::GetComponentsUsingMesh

Source/Runtime/Engine/Private/StaticMeshResources.cpp, строка 70 · function

```
const TArray<UStaticMeshComponent * > & FStaticMeshComponentRecreateRenderStateContext::GetComponentsUsingMesh(UStaticMesh * StaticMesh) const
```

Границы Ctags · строки 70–73

```
72 Возвращает StaticMeshComponents.FindChecked(StaticMesh).UStaticMeshComponents
```

<a id="sym-1354268"></a>

## FStaticMeshComponentRecreateRenderStateContext::~FStaticMeshComponentRecreateRenderStateContext

Source/Runtime/Engine/Private/StaticMeshResources.cpp, строка 75 · function

```
FStaticMeshComponentRecreateRenderStateContext::~FStaticMeshComponentRecreateRenderStateContext()
```

AST · строки 75–113

```
77 Если (StaticMeshComponents.Num())
79   Объявляет — TSet<FSceneInterface*> Scenes;
81   Перебор — for (const auto& MeshComponents : StaticMeshComponents)
83     Перебор — for (UStaticMeshComponent* Component : MeshComponents.Value.UStaticMeshComponents)
85       Если (bUnbuildLighting)
89         Вызывает Component->InvalidateLightingCache()
92       Если (bRefreshBounds)
94         Вызывает Component->UpdateBounds()
99     Перебор — for (IStaticMeshComponent* Component : MeshComponents.Value.IStaticMeshComponents)
101       Объявляет — IPrimitiveComponent* PrimitiveComponent = Component->GetPrimitiveComponentInterface();
103       Если (PrimitiveComponent->IsRegistered() && !PrimitiveComponent->IsRenderStateCreated())
105         Вызывает PrimitiveComponent->CreateRenderState(nullptr)
106         Вызывает Scenes.Add(PrimitiveComponent->GetScene())
111   Вызывает UpdateAllPrimitiveSceneInfosForScenes(MoveTemp(Scenes))
```

<a id="sym-1354269"></a>

## FStaticMeshComponentBulkReregisterContext::FStaticMeshComponentBulkReregisterContext

Source/Runtime/Engine/Private/StaticMeshResources.cpp, строка 115 · function

```
FStaticMeshComponentBulkReregisterContext::FStaticMeshComponentBulkReregisterContext(FSceneInterface * InScene,TArrayView<UActorComponent * > InComponents,EBulkReregister ReregisterType)
```

AST · строки 115–188

```
118 Записывает в Scene значение InScene
119 Вызывает StaticMeshComponents.Reserve(InComponents.Num())
121 Объявляет — TArray<UPrimitiveComponent*> ComponentsWithRenderState;
122 Вызывает ComponentsWithRenderState.Reserve(InComponents.Num())
127 Объявляет — TSet<UActorComponent*> DuplicateTracker;
129 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < InComponents.Num(); ++ComponentIndex)
131   Объявляет — UActorComponent* Component = InComponents[ComponentIndex];
132   Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component);
135   Если (StaticMeshComponent && StaticMeshComponent->SceneProxy && (ReregisterType == EBulkReregister::Component || (StaticMeshComponent->IsRenderStateDirty() && StaticMeshComponent->ShouldComponentAddToScene())))
139     Если (StaticMeshComponent->bBulkReregister)
142       Если (DuplicateTracker.IsEmpty())
144         Вызывает DuplicateTracker.Reserve(InComponents.Num())
145         Цикл — for (int32 PreviousIndex = 0; PreviousIndex < ComponentIndex; ++PreviousIndex)
147           Вызывает DuplicateTracker.Add(InComponents[PreviousIndex])
153     Если (!DuplicateTracker.IsEmpty())
155       Если (DuplicateTracker.Find(Component))
157         Переходит к следующей итерации — continue;
159       Вызывает DuplicateTracker.Add(Component)
162     Вызывает StaticMeshComponents.Add(StaticMeshComponent)
165     Вызывает check(StaticMeshComponent->bBulkReregister == false)
166     Записывает в StaticMeshComponent->bBulkReregister значение true
168     Если (StaticMeshComponent->IsRenderStateCreated())
170       Вызывает ComponentsWithRenderState.Add(StaticMeshComponent)
175 Если (ComponentsWithRenderState.Num())
179   Вызывает Scene->BatchRemovePrimitives(ComponentsWithRenderState)
183   Если (ReregisterType == EBulkReregister::Component)
185     Вызывает Scene->BatchReleasePrimitives(ComponentsWithRenderState)
```

<a id="sym-1354270"></a>

## FStaticMeshComponentBulkReregisterContext::~FStaticMeshComponentBulkReregisterContext

Source/Runtime/Engine/Private/StaticMeshResources.cpp, строка 190 · function

```
FStaticMeshComponentBulkReregisterContext::~FStaticMeshComponentBulkReregisterContext()
```

AST · строки 190–213

```
193 Вызывает StaticMeshComponents.RemoveAllSwap([](const UActorComponent* Component) { return !IsValidChecked(Component); }, EAllowShrinking::No)
195 Если (StaticMeshComponents.Num())
197   Вызывает Scene->BatchAddPrimitives(StaticMeshComponents)
198   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
199     Вызывает UPrimitiveComponent::BatchSendRenderDebugPhysics(StaticMeshComponents)
203 Перебор — for (UPrimitiveComponent* StaticMeshComponent : StaticMeshComponents)
205   Вызывает check(StaticMeshComponent->bBulkReregister == true)
206   Записывает в StaticMeshComponent->bBulkReregister значение false
209 Перебор — for (USimpleConstructionScript* SCS : SCSs)
211   Записывает в SCS->ReregisterContext значение nullptr
```

<a id="sym-1354271"></a>

## FStaticMeshComponentBulkReregisterContext::~FStaticMeshComponentBulkReregisterContext::__anon696ba7680102

Source/Runtime/Engine/Private/StaticMeshResources.cpp, строка 193 · function

```
FStaticMeshComponentBulkReregisterContext::~FStaticMeshComponentBulkReregisterContext::__anon696ba7680102(const UActorComponent* Component)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — []
193 Возвращает !IsValidChecked(Component)
```

<a id="sym-1354272"></a>

## FStaticMeshComponentBulkReregisterContext::AddSimpleConstructionScript

Source/Runtime/Engine/Private/StaticMeshResources.cpp, строка 215 · function

```
void FStaticMeshComponentBulkReregisterContext::AddSimpleConstructionScript(USimpleConstructionScript * SCS)
```

AST · строки 215–226

```
217 Вызывает check(SCS)
220 Если (SCS->ReregisterContext != this)
222   Вызывает check(SCS->ReregisterContext == nullptr)
223   Записывает в SCS->ReregisterContext значение this
224   Вызывает SCSs.Add(SCS)
```

<a id="sym-1354273"></a>

## FStaticMeshComponentBulkReregisterContext::SanitizeMeshComponents

Source/Runtime/Engine/Private/StaticMeshResources.cpp, строка 228 · function

```
void FStaticMeshComponentBulkReregisterContext::SanitizeMeshComponents()
```

AST · строки 228–247

```
234 Вызывает StaticMeshComponents.RemoveAllSwap([](UPrimitiveComponent* Component) { if (!IsValidChecked(Component) || !Component->IsRegistered() || Component->SceneProxy != nullptr) { // Only touch the flag on objects that are still valid; pending-kill objects are being torn down anyway. if (IsValid(Component)) { Component->bBulkReregister = false; } return true; } return false; }, EAllowShrinking::No)
```

<a id="sym-1354274"></a>

## FStaticMeshComponentBulkReregisterContext::SanitizeMeshComponents::__anon696ba7680202

Source/Runtime/Engine/Private/StaticMeshResources.cpp, строка 235 · function

```
FStaticMeshComponentBulkReregisterContext::SanitizeMeshComponents::__anon696ba7680202(UPrimitiveComponent* Component)
```

Лямбда AST · строки 235–246

```
234 Захват лямбды — []
236 Если (!IsValidChecked(Component) || !Component->IsRegistered() || Component->SceneProxy != nullptr)
239   Если (IsValid(Component))
241     Записывает в Component->bBulkReregister значение false
243   Возвращает true
245 Возвращает false
```

<a id="sym-1354275"></a>

## FStaticMeshComponentBulkReregisterContext::AddConstructedComponent

Source/Runtime/Engine/Private/StaticMeshResources.cpp, строка 249 · function

```
void FStaticMeshComponentBulkReregisterContext::AddConstructedComponent(USceneComponent * SceneComp)
```

AST · строки 249–259

```
251 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(SceneComp);
252 Если (StaticMeshComponent)
254   Вызывает check(StaticMeshComponent->bBulkReregister == false)
255   Записывает в StaticMeshComponent->bBulkReregister значение true
257   Вызывает StaticMeshComponents.Add(StaticMeshComponent)
```

<a id="sym-1354276"></a>

## ToggleShadowIndexBuffers

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 65 · function

```
void ToggleShadowIndexBuffers()
```

AST · строки 65–71

```
67 Вызывает FlushRenderingCommands()
68 Записывает в GUseShadowIndexBuffer значение !GUseShadowIndexBuffer
69 Вызывает UE_LOGF(LogStaticMesh,Log,"Optimized shadow index buffers %ls",GUseShadowIndexBuffer ? TEXT("ENABLED") : TEXT("DISABLED"))
70 Объявляет — FGlobalComponentReregisterContext ReregisterContext;
```

<a id="sym-1354277"></a>

## ToggleReversedIndexBuffers

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 73 · function

```
void ToggleReversedIndexBuffers()
```

AST · строки 73–79

```
75 Вызывает FlushRenderingCommands()
76 Записывает в GUseReversedIndexBuffer значение !GUseReversedIndexBuffer
77 Вызывает UE_LOGF(LogStaticMesh,Log,"Reversed index buffers %ls",GUseReversedIndexBuffer ? TEXT("ENABLED") : TEXT("DISABLED"))
78 Объявляет — FGlobalComponentReregisterContext ReregisterContext;
```

<a id="sym-1354278"></a>

## GetStaticMeshComponentBoostPSOPrecachePriority

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 97 · function

```
EPSOPrecachePriority GetStaticMeshComponentBoostPSOPrecachePriority()
```

Выбирает возвращаемое выражение по условию GStaticMeshComponentBoostPSOPrecachePri. При истинном условии вычисляется EPSOPrecachePriority::Highest, при ложном — EPSOPrecachePriority::High.

AST · строки 97–100

```
99 Возвращает GStaticMeshComponentBoostPSOPrecachePri ? EPSOPrecachePriority::Highest : EPSOPrecachePriority::High
```

<a id="sym-1354279"></a>

## __anon320260fd0102

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 114 · function

```
__anon320260fd0102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — []
115 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1354280"></a>

## Nanite::__anon320260fd0202

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 129 · function

```
Nanite::__anon320260fd0202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — []
130 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1354281"></a>

## ToggleForceDefaultMaterial

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 138 · function

```
void ToggleForceDefaultMaterial()
```

AST · строки 138–144

```
140 Вызывает FlushRenderingCommands()
141 Записывает в GForceDefaultMaterial значение !GForceDefaultMaterial
142 Вызывает UE_LOGF(LogStaticMesh,Log,"Force default material %ls",GForceDefaultMaterial ? TEXT("ENABLED") : TEXT("DISABLED"))
143 Объявляет — FGlobalComponentReregisterContext ReregisterContext;
```

<a id="sym-1354282"></a>

## __anon320260fd0302

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 170 · function

```
__anon320260fd0302()
```

Лямбда AST · строки 170–189

```
169 Захват лямбды — []
171 Объявляет — static int32 CachedRayTracingStaticMeshesWPO = CVarRayTracingStaticMeshesWPO.GetValueOnGameThread();
173 Объявляет — int32 RayTracingStaticMeshesWPO = CVarRayTracingStaticMeshesWPO.GetValueOnGameThread();
175 Если (CachedRayTracingStaticMeshesWPO != RayTracingStaticMeshesWPO)
177   Записывает в CachedRayTracingStaticMeshesWPO значение RayTracingStaticMeshesWPO
181   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([]() { // Easiest way to update all static scene proxies is to recreate them FlushRenderingCommands(); FGlobalComponentReregisterContext ReregisterContext; }, TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-1354283"></a>

## __anon320260fd0302::__anon320260fd0402

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 182 · function

```
__anon320260fd0302::__anon320260fd0402()
```

Лямбда AST · строки 182–187

```
181 Захват лямбды — []
184 Вызывает FlushRenderingCommands()
185 Объявляет — FGlobalComponentReregisterContext ReregisterContext;
```

<a id="sym-1354284"></a>

## GetStaticMeshRayTracingWPOConfig

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 202 · function

```
void GetStaticMeshRayTracingWPOConfig(bool & bOutHasRayTracingRepresentation,bool & bOutDynamicRayTracingGeometry)
```

AST · строки 202–206

```
204 Записывает в bOutHasRayTracingRepresentation значение CVarRayTracingStaticMeshesWPO.GetValueOnAnyThread() != 0
205 Записывает в bOutDynamicRayTracingGeometry значение CVarRayTracingStaticMeshesWPO.GetValueOnAnyThread() == 1
```

<a id="sym-1354285"></a>

## ShouldStaticMeshEvaluateWPOInRayTracing

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 208 · function

```
bool ShouldStaticMeshEvaluateWPOInRayTracing(FVector ViewCenter,const FBoxSphereBounds & Bounds)
```

AST · строки 208–221

```
210 Если (CVarRayTracingStaticMeshesWPOCulling.GetValueOnRenderThread() > 0)
212   Объявляет — const float CullingRadius = CVarRayTracingStaticMeshesWPOCullingRadius.GetValueOnRenderThread();
214   Если (FVector(ViewCenter - Bounds.Origin).Size() > (CullingRadius + Bounds.SphereRadius))
216     Возвращает false
220 Возвращает true
```

<a id="sym-1354286"></a>

## FStaticMeshSceneProxy::FStaticMeshSceneProxy

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 224 · function

```
FStaticMeshSceneProxy::FStaticMeshSceneProxy(UStaticMeshComponent * InComponent,bool bForceLODsShareStaticLighting)
```

AST · строки 224–227

```
225 Инициализирует — : FStaticMeshSceneProxy(FStaticMeshSceneProxyDesc(InComponent), bForceLODsShareStaticLighting)
226 Пустое тело функции.
```

<a id="sym-1354287"></a>

## FStaticMeshSceneProxy::FStaticMeshSceneProxy

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 230 · function

```
FStaticMeshSceneProxy::FStaticMeshSceneProxy(const FStaticMeshSceneProxyDesc & InProxyDesc,bool bForceLODsShareStaticLighting)
```

AST с фрагментами · строки 230–505

```
231 Инициализирует — : FPrimitiveSceneProxy(InProxyDesc, InProxyDesc.GetStaticMesh()->GetFName()) , RenderData(InProxyDesc.GetStaticMesh()->GetRenderData()) , OverlayMaterial(InProxyDesc.GetOverlayMaterial()) , OverlayMaterialMaxDrawDistance(InProxyDesc.GetOverlayMaterialMaxDrawDistance()) , ForcedLodModel(InProxyDesc.ForcedLodModel) , bCastShadow(InProxyDesc.CastShadow) , bReverseCulling(InProxyDesc.bReverseCulling) , MaterialRelevance(InProxyDesc.GetMaterialRelevance(GetScene().GetShaderPlatform())) , WPODisableDistance(InProxyDesc.WorldPositionOffsetDisableDistance) #if WITH_EDITORONLY_DATA , StreamingDistanceMultiplier(FMath::Max(0.0f, InProxyDesc.StreamingDistanceMultiplier)) , StreamingTransformScale(InProxyDesc.TextureStreamingTransformScale) , MaterialStreamingRelativeBoxes(InProxyDesc.MaterialStreamingRelativeBoxes) , SectionIndexPreview(InProxyDesc.SectionIndexPreview) , MaterialIndexPreview(InProxyDesc.MaterialIndexPreview) , bPerSectionSelection(InProxyDesc.SelectedEditorSection != INDEX_NONE || InProxyDesc.SelectedEditorMaterial != INDEX_NONE) #endif , StaticMesh(InProxyDesc.GetStaticMesh()) #if STATICMESH_ENABLE_DEBUG_RENDERING , Owner(InProxyDesc.GetOwner()) , LightMapResolution(InProxyDesc.GetStaticLightMapResolution()) , BodySetup(InProxyDesc.GetBodySetup()) , CollisionTraceFlag(ECollisionTraceFlag::CTF_UseSimpleAndComplex) , CollisionResponse(InProxyDesc.GetCollisionResponseToChannels()) , LODForCollision(InProxyDesc.GetStaticMesh()->LODForCollision) , bDrawMeshCollisionIfComplex(InProxyDesc.bDrawMeshCollisionIfComplex) , bDrawMeshCollisionIfSimple(InProxyDesc.bDrawMeshCollisionIfSimple)
260 Вызывает check(RenderData)
261 Вызывает checkf(RenderData->IsInitialized(), TEXT("Uninitialized Renderdata for Mesh: %s, Mesh NeedsLoad: %i, Mesh NeedsPostLoad: %i, Mesh Loaded: %i, Mesh NeedInit: %i, Mesh IsDefault: %i") , *StaticMesh->GetFName().ToString() , StaticMesh->HasAnyFlags(RF_NeedLoad) , StaticMesh->HasAnyFlags(RF_NeedPostLoad) , StaticMesh->HasAnyFlags(RF_LoadCompleted) , StaticMesh->HasAnyFlags(RF_NeedInitialization) , StaticMesh->HasAnyFlags(RF_ClassDefaultObject) )
270 Записывает в bIsStaticMesh значение true
273 Записывает в bHasDeformableMesh значение false
276 Записывает в bSupportsRuntimeVirtualTexture значение true
279 Записывает в bImplementsStreamableAssetGathering значение true
281 Записывает в bEvaluateWorldPositionOffset значение InProxyDesc.bEvaluateWorldPositionOffset
283 Объявляет — const auto FeatureLevel = GetScene().GetFeatureLevel();
284 Объявляет — const EShaderPlatform ShaderPlatform = GetScene().GetShaderPlatform();
286 Объявляет — const int32 SMCurrentMinLOD = InProxyDesc.GetStaticMesh()->GetMinLODIdx();
287 Объявляет — int32 EffectiveMinLOD = InProxyDesc.bOverrideMinLOD ? InProxyDesc.MinLOD : SMCurrentMinLOD;
289 Вызывает InProxyDesc.GetMaterialSlotsOverlayMaterial(MaterialSlotsOverlayMaterial)
291 Ветка препроцессора — #if WITH_EDITOR
293   Объявляет — static const auto* CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.StaticMesh.StripMinLodDataDuringCooking"));
294   Вызывает check(CVar)
295   Если (CVar->GetValueOnAnyThread())
297     Записывает в EffectiveMinLOD значение FMath::Max<int32>(EffectiveMinLOD, SMCurrentMinLOD)
301 Ветка препроцессора — #if PLATFORM_DESKTOP
302   Объявляет — extern ENGINE_API int32 GUseMobileLODBiasOnDesktopES31;
303   Если (GUseMobileLODBiasOnDesktopES31 != 0 && FeatureLevel == ERHIFeatureLevel::ES3_1)
305     Обновляет EffectiveMinLOD операцией += с InProxyDesc.GetStaticMesh()->GetRenderData()->LODBiasModifier
309 Объявляет — bool bUsePSOPrecacheFallbackMaterial = InProxyDesc.UsePSOPrecacheFallbackMaterial();
312 Объявляет — int FirstAvailableLOD = 0;
313 Цикл — for (; FirstAvailableLOD < RenderData->LODResources.Num()-1; FirstAvailableLOD++)
315   Если (RenderData->LODResources[FirstAvailableLOD].GetNumVertices() > 0)
317     Выходит из ближайшего цикла или switch — break;
321 Если (GForceDefaultMaterial)
323   Обновляет MaterialRelevance операцией |= с UMaterial::GetDefaultMaterial(MD_Surface)->GetRelevance(ShaderPlatform)
325 Иначе
325   Если (bUsePSOPrecacheFallbackMaterial)
327     Обновляет MaterialRelevance операцией |= с UPSOPrecacheSettingsManager::GetFallbackMaterial() ? UPSOPrecacheSettingsManager::GetFallbackMaterial()->GetRelevance(ShaderPlatform) : FMaterialRelevance()
330 Вызывает check(FirstAvailableLOD < RenderData->LODResources.Num())
332 Записывает в ClampedMinLOD значение FMath::Clamp(EffectiveMinLOD, FirstAvailableLOD, RenderData->LODResources.Num() - 1)
334 Вызывает SetWireframeColor(InProxyDesc.GetWireframeColor())
337 Записывает в DistanceFieldData значение RenderData->LODResources[0].DistanceFieldData
338 Записывает в CardRepresentationData значение RenderData->LODResources[0].CardRepresentationData
340 Записывает в bSupportsDistanceFieldRepresentation значение MaterialRelevance.bOpaque && !MaterialRelevance.bUsesSkyMaterial && !MaterialRelevance.bUsesSingleLayerWaterMaterial && DistanceFieldData && DistanceFieldData->IsValid()
341 Записывает в bCastsDynamicIndirectShadow значение InProxyDesc.bCastDynamicShadow && InProxyDesc.CastShadow && InProxyDesc.bCastDistanceFieldIndirectShadow && InProxyDesc.Mobility != EComponentMobility::Static && !InProxyDesc.bIsFirstPerson
342 Записывает в DynamicIndirectShadowMinVisibility значение FMath::Clamp(InProxyDesc.DistanceFieldIndirectShadowMinVisibility, 0.0f, 1.0f)
343 Записывает в DistanceFieldSelfShadowBias значение FMath::Max(InProxyDesc.bOverrideDistanceFieldSelfShadowBias ? InProxyDesc.DistanceFieldSelfShadowBias : InProxyDesc.GetStaticMesh()->DistanceFieldSelfShadowBias, 0.0f)
346 Объявляет — bool bAnySectionCastsShadows = false;
347 Вызывает LODs.Empty(RenderData->LODResources.Num())
348 Объявляет — const bool bLODsShareStaticLighting = RenderData->bLODsShareStaticLighting || bForceLODsShareStaticLighting;
350 Цикл — for (int32 LODIndex = 0; LODIndex < RenderData->LODResources.Num(); LODIndex++)
352   Объявляет — FLODInfo* NewLODInfo = new (LODs) FLODInfo(InProxyDesc, RenderData->LODVertexFactories, LODIndex, ClampedMinLOD, bLODsShareStaticLighting);
356   Объявляет — const int32 NumSections = NewLODInfo->Sections.Num();
357   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
359     Объявляет — const FLODInfo::FSectionInfo& SectionInfo = NewLODInfo->Sections[SectionIndex];
360     Обновляет bAnySectionCastsShadows операцией |= с RenderData->LODResources[LODIndex].Sections[SectionIndex].bCastShadow
361     Если (SectionInfo.Material == UMaterial::GetDefaultMaterial(MD_Surface))
363       Обновляет MaterialRelevance операцией |= с UMaterial::GetDefaultMaterial(MD_Surface)->GetRelevance(ShaderPlatform)
366     Записывает в MaxWPOExtent значение FMath::Max(MaxWPOExtent, SectionInfo.Material->GetMaxWorldPositionOffsetDisplacement())
370 Если (bUsePSOPrecacheFallbackMaterial)
372   Записывает в OverlayMaterial значение nullptr
375   Вызывает FMaterialOverlayHelper::ForceMaterial(MaterialSlotsOverlayMaterial, nullptr)
378 Ветка препроцессора — #if RHI_RAYTRACING
379   Записывает в bSupportRayTracing значение IsRayTracingAllowed() && InProxyDesc.GetStaticMesh()->bSupportRayTracing
380   Записывает в bHasRayTracingRepresentation значение false
381   Записывает в bDynamicRayTracingInstances значение false
382   Записывает в bDynamicRayTracingGeometry значение false
383   Записывает в bCreateDynamicRayTracingGeometries значение true
385   Если (bSupportRayTracing && !ensureMsgf(RenderData->RayTracingProxy, TEXT("StaticMesh [%s] missing RayTracingProxy."), StaticMesh ? *StaticMesh->GetName() : TEXT("None")))
387     Записывает в bSupportRayTracing значение false
390   Если (bSupportRayTracing)
392     Объявляет — const bool bWantsRayTracingWPO = bEvaluateWorldPositionOffset && MaterialRelevance.bUsesWorldPositionOffset && InProxyDesc.bEvaluateWorldPositionOffsetInRayTracing;
394     Если (bWantsRayTracingWPO)
397       Объявляет — bool bHasRayTracingRepresentationTmp;
398       Объявляет — bool bDynamicRayTracingGeometryTmp;
399       Вызывает GetRayTracingWPOConfig(bHasRayTracingRepresentationTmp, bDynamicRayTracingGeometryTmp)
401       Записывает в bHasRayTracingRepresentation значение bHasRayTracingRepresentationTmp
402       Записывает в bDynamicRayTracingGeometry значение bDynamicRayTracingGeometryTmp
404     Иначе
406       Записывает в bHasRayTracingRepresentation значение true
411     Если (!RenderData->RayTracingProxy->bUsingRenderingLODs)
413       Вызывает RayTracingLODInfos.Empty(RenderData->RayTracingProxy->LODs.Num())
414       Цикл — for (int32 LODIndex = 0; LODIndex < RenderData->RayTracingProxy->LODs.Num(); LODIndex++)
416         Операция — new (RayTracingLODInfos) FRayTracingLODInfo(InProxyDesc, LODIndex)
424 Записывает в bGoodCandidateForCachedShadowmap значение CacheShadowDepthsFromPrimitivesUsingWPO() || (!MaterialRelevance.bUsesWorldPositionOffset && !MaterialRelevance.bUsesDisplacement)
427 Записывает в bCastShadow значение bCastShadow && bAnySectionCastsShadows
428 Записывает в bCastDynamicShadow значение bCastDynamicShadow && bCastShadow
430 Записывает в bStaticElementsAlwaysUseProxyPrimitiveUniformBuffer значение true
432 Вызывает EnableGPUSceneSupportFlags()
434 Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
436   Операция — enum HLODColors { HLODNone = 0, // Not part of a HLOD cluster (draw as white when visualizing) HLODChild = 1, // Part of a HLOD cluster but still a plain mesh HLOD0 = 2 // Colors for HLOD levels start at index 2 }
443   Если (ALODActor* LODActorOwner = Cast<ALODActor>(Owner))
445     Записывает в HierarchicalLODIndex значение HLODColors::HLOD0 + LODActorOwner->LODLevel - 1
447   Иначе
447     Если (AWorldPartitionHLOD* WorldPartitionHLODOwner = Cast<AWorldPartitionHLOD>(Owner))
449       Записывает в HierarchicalLODIndex значение HLODColors::HLOD0 + WorldPartitionHLODOwner->GetLODLevel()
451     Иначе
451       Если (InProxyDesc.GetLODParentPrimitive())
453         Записывает в HierarchicalLODIndex значение HLODColors::HLODChild
455       Иначе
457         Записывает в HierarchicalLODIndex значение HLODColors::HLODNone
460   Если (BodySetup)
462     Записывает в CollisionTraceFlag значение BodySetup->GetCollisionTraceFlag()
466 Вызывает AddSpeedTreeWind()
469 Записывает в bSupportsSortedTriangles значение InProxyDesc.bSortTriangles
471 Если (IsAllowingApproximateOcclusionQueries())
473   Записывает в bAllowApproximateOcclusion значение true
476 Записывает в bOpaqueOrMasked значение MaterialRelevance.bOpaque
477 Записывает в bSupportsMaterialCache значение MaterialRelevance.bSamplesMaterialCache
479 Если (!MaterialRelevance.bUsesSingleLayerWaterMaterial)
481   Вызывает UpdateVisibleInLumenScene()
484 Записывает в MeshPaintTextureResource значение InProxyDesc.GetMeshPaintTextureResource()
485 Записывает в MeshPaintTextureCoordinateIndex значение InProxyDesc.MeshPaintTextureCoordinateIndex
487 Если (InProxyDesc.ShouldCreateMaterialCacheProxy())
489   Перебор — for (UMaterialCacheVirtualTexture* MaterialCacheTexture : InProxyDesc.MaterialCacheTextures)
491     Если (FMaterialCacheVirtualTextureRenderProxy* RenderProxy = MaterialCacheTexture->CreateRenderProxy( InProxyDesc.MaterialCacheUVRegion, InProxyDesc.MaterialCacheTextureCoordinateIndex ))
496       Вызывает MaterialCacheRenderProxies.Emplace(RenderProxy)
500   Записывает в MaterialCacheDescriptor значение PackMaterialCacheDescriptor( UINT16_MAX, InProxyDesc.MaterialCacheTextureCoordinateIndex )
```

<a id="sym-1354288"></a>

## FStaticMeshSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 507 · function

```
void FStaticMeshSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing(FRHICommandListBase & RHICmdList,bool bEvaluate)
```

AST · строки 507–547

```
509 Ветка препроцессора — #if RHI_RAYTRACING
510   Если (!bSupportRayTracing)
512     Завершает вызов без значения
515   Объявляет — const bool bWantsRayTracingWPO = bEvaluateWorldPositionOffset && MaterialRelevance.bUsesWorldPositionOffset && bEvaluate;
517   Объявляет — bool bNewDynamicRayTracingGeometry;
518   Если (bWantsRayTracingWPO)
521     Объявляет — bool bHasRayTracingRepresentationTmp;
522     Объявляет — bool bDynamicRayTracingGeometryTmp;
523     Вызывает GetRayTracingWPOConfig(bHasRayTracingRepresentationTmp, bDynamicRayTracingGeometryTmp)
525     Записывает в bHasRayTracingRepresentation значение bHasRayTracingRepresentationTmp
526     Записывает в bNewDynamicRayTracingGeometry значение bDynamicRayTracingGeometryTmp
528   Иначе
530     Записывает в bHasRayTracingRepresentation значение true
531     Записывает в bNewDynamicRayTracingGeometry значение false
534   Если (!bDynamicRayTracingGeometry && bNewDynamicRayTracingGeometry)
536     Записывает в bDynamicRayTracingGeometry значение bNewDynamicRayTracingGeometry
537     Вызывает CreateDynamicRayTracingGeometries(RHICmdList)
539   Иначе
539     Если (bDynamicRayTracingGeometry && !bNewDynamicRayTracingGeometry)
541       Вызывает ReleaseDynamicRayTracingGeometries()
542       Записывает в bDynamicRayTracingGeometry значение bNewDynamicRayTracingGeometry
545   Вызывает GetScene().UpdateCachedRayTracingState(this)
```

<a id="sym-1354289"></a>

## FStaticMeshSceneProxy::GetLightMapCoordinateIndex

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 549 · function

```
int32 FStaticMeshSceneProxy::GetLightMapCoordinateIndex() const
```

AST · строки 549–553

```
551 Объявляет — const int32 LightMapCoordinateIndex = StaticMesh != nullptr ? StaticMesh->GetLightMapCoordinateIndex() : INDEX_NONE;
552 Возвращает LightMapCoordinateIndex
```

<a id="sym-1354290"></a>

## FStaticMeshSceneProxy::GetInstanceWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 555 · function

```
bool FStaticMeshSceneProxy::GetInstanceWorldPositionOffsetDisableDistance(float & OutWPODisableDistance) const
```

AST · строки 555–559

```
557 Записывает в OutWPODisableDistance значение WPODisableDistance
558 Возвращает WPODisableDistance > 0.0f
```

<a id="sym-1354291"></a>

## FStaticMeshSceneProxy::GetStreamableRenderAssetInfo

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 561 · function

```
void FStaticMeshSceneProxy::GetStreamableRenderAssetInfo(const FBoxSphereBounds & InPrimitiveBounds,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamableRenderAssets) const
```

AST · строки 561–625

```
563 Объявляет — constexpr float ComponentScaling = 1.0f;
564 Объявляет — const EMaterialQualityLevel::Type QualityLevel = GetCurrentMaterialQualityLevelChecked();
565 Перебор — for (const FLODInfo& LOD : LODs)
567   Перебор — for (const FLODInfo::FSectionInfo Section : LOD.Sections)
569     Если (const UMaterialInterface* ShadingMaterial = Section.Material)
571       Объявляет — const static FMeshUVChannelInfo Fallback(1.0f);
573       Объявляет — const FMeshUVChannelInfo* UVChannelData = StaticMesh->GetUVChannelData(Section.MaterialIndex);
575       Объявляет — const FMeshUVChannelInfo* UsedUvChannelData = UVChannelData ? UVChannelData : &Fallback;
577       Если (TSharedPtr<const FMaterialCachedTexturesSamplingInfo> CachedSamplingInfo = ShadingMaterial->GetCachedTexturesSamplingInfo())
579         Вызывает CachedSamplingInfo->GetStreamingRenderAssetPrimitiveInfo(InPrimitiveBounds, ComponentScaling, *UsedUvChannelData, QualityLevel, OutStreamableRenderAssets)
581       Иначе
585         Вызывает ensureMsgf(IsRunningCookCommandlet(), TEXT("No cached texture sampling info for material %s; skipping its textures in the streaming report."), *ShadingMaterial->GetName())
590   Если (const FLightMap* LightMap = LOD.GetLightMap())
592     Если (const FLightMap2D* LightMap2D = LightMap->GetLightMap2D())
594       Объявляет — uint32 LightMapIndex = AllowHighQualityLightmaps(GetScene().GetFeatureLevel()) ? 0 : 1;
595       Объявляет — const FVector2D& Scale = LightMap2D->GetCoordinateScale();
596       Если (LightMap2D->IsValid(LightMapIndex) && Scale.X > UE_SMALL_NUMBER && Scale.Y > UE_SMALL_NUMBER)
598         Объявляет — const float TexelFactor = StaticMesh->GetLightmapUVDensity() / FMath::Min(Scale.X, Scale.Y);
599         Вызывает OutStreamableRenderAssets.Add(FStreamingRenderAssetPrimitiveInfo{const_cast<UTexture2D*>(LightMap2D->GetTexture(LightMapIndex)), InPrimitiveBounds, TexelFactor, PackedRelativeBox_Identity})
600         Вызывает OutStreamableRenderAssets.Add(FStreamingRenderAssetPrimitiveInfo{LightMap2D->GetAOMaterialMaskTexture(), InPrimitiveBounds, TexelFactor, PackedRelativeBox_Identity})
601         Вызывает OutStreamableRenderAssets.Add(FStreamingRenderAssetPrimitiveInfo{LightMap2D->GetSkyOcclusionTexture(), InPrimitiveBounds, TexelFactor, PackedRelativeBox_Identity})
606   Если (const FShadowMap* ShadowMap = LOD.GetShadowMap())
608     Если (const FShadowMap2D* ShadowMap2D = ShadowMap->GetShadowMap2D())
610       Объявляет — const FVector2D& Scale = ShadowMap2D->GetCoordinateScale();
611       Объявляет — const float TexelFactor = StaticMesh->GetLightmapUVDensity() / FMath::Min(Scale.X, Scale.Y);
612       Если (Scale.X > UE_SMALL_NUMBER && Scale.Y > UE_SMALL_NUMBER)
614         Вызывает OutStreamableRenderAssets.Add(FStreamingRenderAssetPrimitiveInfo{const_cast<UTexture2D*>(ShadowMap2D->GetTexture()), InPrimitiveBounds, TexelFactor, PackedRelativeBox_Identity})
620 Если (StaticMesh->RenderResourceSupportsStreaming() && (StaticMesh->GetRenderAssetType() == EStreamableRenderAssetType::StaticMesh))
622   Объявляет — const float TexelFactor = ForcedLodModel > 0 ? - (StaticMesh->GetRenderData()->LODResources.Num() - ForcedLodModel + 1) : InPrimitiveBounds.SphereRadius * 2.0f;
623   Вызывает OutStreamableRenderAssets.Add(FStreamingRenderAssetPrimitiveInfo(const_cast<UStaticMesh*>(StaticMesh), InPrimitiveBounds, TexelFactor, PackedRelativeBox_Identity, true, false))
```

<a id="sym-1354292"></a>

## FStaticMeshSceneProxy::~FStaticMeshSceneProxy

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 627 · function

```
FStaticMeshSceneProxy::~FStaticMeshSceneProxy()
```

AST · строки 627–629

```
628 Пустое тело функции.
```

<a id="sym-1354293"></a>

## FStaticMeshSceneProxy::AddSpeedTreeWind

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 631 · function

```
void FStaticMeshSceneProxy::AddSpeedTreeWind()
```

AST · строки 631–641

```
633 Если (StaticMesh && RenderData && StaticMesh->SpeedTreeWind.IsValid())
635   Цикл — for (int32 LODIndex = 0; LODIndex < RenderData->LODVertexFactories.Num(); ++LODIndex)
637     Вызывает GetScene().AddSpeedTreeWind(&RenderData->LODVertexFactories[LODIndex].VertexFactory, StaticMesh)
638     Вызывает GetScene().AddSpeedTreeWind(&RenderData->LODVertexFactories[LODIndex].VertexFactoryOverrideColorVertexBuffer, StaticMesh)
```

<a id="sym-1354294"></a>

## FStaticMeshSceneProxy::RemoveSpeedTreeWind

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 643 · function

```
void FStaticMeshSceneProxy::RemoveSpeedTreeWind()
```

AST · строки 643–653

```
645 Если (StaticMesh && RenderData && StaticMesh->SpeedTreeWind.IsValid())
647   Цикл — for (int32 LODIndex = 0; LODIndex < RenderData->LODVertexFactories.Num(); ++LODIndex)
649     Вызывает GetScene().RemoveSpeedTreeWind_RenderThread(&RenderData->LODVertexFactories[LODIndex].VertexFactoryOverrideColorVertexBuffer, StaticMesh)
650     Вызывает GetScene().RemoveSpeedTreeWind_RenderThread(&RenderData->LODVertexFactories[LODIndex].VertexFactory, StaticMesh)
```

<a id="sym-1354295"></a>

## UStaticMeshComponent::SetLODDataCount

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 655 · function

```
bool UStaticMeshComponent::SetLODDataCount(const uint32 MinSize,const uint32 MaxSize)
```

AST · строки 655–688

```
657 Вызывает check(MaxSize <= MAX_STATIC_MESH_LODS)
659 Если (MaxSize < (uint32)LODData.Num())
662   Цикл — for (int32 Index = MaxSize; Index < LODData.Num(); Index++)
664     Вызывает LODData[Index].ReleaseOverrideVertexColorsAndBlock()
668   Вызывает LODData.RemoveAt(MaxSize, LODData.Num() - MaxSize)
669   Возвращает true
672 Если (MinSize > (uint32)LODData.Num())
675   Вызывает LODData.Reserve(MinSize)
678   Объявляет — uint32 ItemCountToAdd = MinSize - LODData.Num();
679   Цикл — for(uint32 i = 0; i < ItemCountToAdd; ++i)
682     Операция — new (LODData)FStaticMeshComponentLODInfo(this)
684   Возвращает true
687 Возвращает false
```

<a id="sym-1354296"></a>

## FStaticMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 690 · function

```
SIZE_T FStaticMeshSceneProxy::GetTypeHash() const
```

AST · строки 690–694

```
692 Объявляет — static size_t UniquePointer;
693 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1354297"></a>

## FStaticMeshSceneProxy::GetShadowMeshElement

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 696 · function

```
bool FStaticMeshSceneProxy::GetShadowMeshElement(int32 LODIndex,int32 BatchIndex,uint8 InDepthPriorityGroup,FMeshBatch & OutMeshBatch,bool bDitheredLODTransition) const
```

AST · строки 696–750

```
698 Объявляет — const FStaticMeshLODResources& LOD = RenderData->LODResources[LODIndex];
699 Объявляет — const FStaticMeshVertexFactories& VFs = RenderData->LODVertexFactories[LODIndex];
700 Объявляет — const FLODInfo& ProxyLODInfo = LODs[LODIndex];
702 Объявляет — const bool bUseReversedIndices = GUseReversedIndexBuffer && ShouldRenderBackFaces() && LOD.bHasReversedDepthOnlyIndices;
705 Объявляет — const bool bNoIndexBufferAvailable = !bUseReversedIndices && !LOD.bHasDepthOnlyIndices;
707 Если (bNoIndexBufferAvailable)
709   Возвращает false
712 Объявляет — FMeshBatchElement& OutMeshBatchElement = OutMeshBatch.Elements[0];
714 Если (ProxyLODInfo.OverrideColorVertexBuffer)
716   Записывает в OutMeshBatch.VertexFactory значение &VFs.VertexFactoryOverrideColorVertexBuffer
717   Записывает в OutMeshBatchElement.VertexFactoryUserData значение ProxyLODInfo.OverrideColorVFUniformBuffer.GetReference()
719 Иначе
721   Записывает в OutMeshBatch.VertexFactory значение &VFs.VertexFactory
722   Записывает в OutMeshBatchElement.VertexFactoryUserData значение VFs.VertexFactory.GetUniformBuffer()
725 Записывает в OutMeshBatchElement.IndexBuffer значение LOD.AdditionalIndexBuffers && bUseReversedIndices ? &LOD.AdditionalIndexBuffers->ReversedDepthOnlyIndexBuffer : &LOD.DepthOnlyIndexBuffer
726 Записывает в OutMeshBatchElement.FirstIndex значение 0
727 Записывает в OutMeshBatchElement.NumPrimitives значение LOD.DepthOnlyNumTriangles
728 Записывает в OutMeshBatchElement.MinVertexIndex значение 0
729 Записывает в OutMeshBatchElement.MaxVertexIndex значение LOD.VertexBuffers.PositionVertexBuffer.GetNumVertices() - 1
731 Записывает в OutMeshBatch.LODIndex значение LODIndex
732 Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
733   Записывает в OutMeshBatch.VisualizeLODIndex значение LODIndex
734   Записывает в OutMeshBatch.VisualizeHLODIndex значение HierarchicalLODIndex
736 Записывает в OutMeshBatch.ReverseCulling значение IsReversedCullingNeeded(bUseReversedIndices)
737 Записывает в OutMeshBatch.Type значение PT_TriangleList
738 Записывает в OutMeshBatch.DepthPriorityGroup значение InDepthPriorityGroup
739 Записывает в OutMeshBatch.LCI значение &ProxyLODInfo
740 Записывает в OutMeshBatch.MaterialRenderProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
743 Записывает в OutMeshBatch.bUseForMaterial значение false
744 Записывает в OutMeshBatch.bUseForDepthPass значение false
745 Записывает в OutMeshBatch.bUseAsOccluder значение false
747 Вызывает SetMeshElementScreenSize(LODIndex, bDitheredLODTransition, OutMeshBatch)
749 Возвращает true
```

<a id="sym-1354298"></a>

## FStaticMeshSceneProxy::GetMeshElement

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 753 · function

```
bool FStaticMeshSceneProxy::GetMeshElement(int32 LODIndex,int32 BatchIndex,int32 SectionIndex,uint8 InDepthPriorityGroup,bool bUseSelectionOutline,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

AST с фрагментами · строки 753–864

```
762 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GetScene().GetFeatureLevel();
763 Объявляет — const FStaticMeshLODResources& LOD = RenderData->LODResources[LODIndex];
764 Объявляет — const FStaticMeshVertexFactories& VFs = RenderData->LODVertexFactories[LODIndex];
765 Объявляет — const FStaticMeshSection& Section = LOD.Sections[SectionIndex];
767 Если (Section.NumTriangles == 0)
769   Возвращает false
772 Объявляет — const FLODInfo& ProxyLODInfo = LODs[LODIndex];
774 Объявляет — UMaterialInterface* MaterialInterface = ProxyLODInfo.Sections[SectionIndex].Material;
775 Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MaterialInterface->GetRenderProxy();
776 Объявляет — const FMaterial& Material = MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel);
778 Объявляет — const FVertexFactory* VertexFactory = nullptr;
780 Объявляет — FMeshBatchElement& OutMeshBatchElement = OutMeshBatch.Elements[0];
782 Ветка препроцессора — #if WITH_EDITORONLY_DATA
784   Если ((MaterialIndexPreview >= 0) && (MaterialIndexPreview != Section.MaterialIndex))
786     Возвращает false
789   Если ((SectionIndexPreview >= 0) && (SectionIndexPreview != SectionIndex))
791     Возвращает false
794   Записывает в OutMeshBatch.bUseSelectionOutline значение bPerSectionSelection ? bUseSelectionOutline : true
798 Если (ProxyLODInfo.OverrideColorVertexBuffer)
801   Вызывает check(Section.MaxVertexIndex < ProxyLODInfo.OverrideColorVertexBuffer->GetNumVertices())
804   Записывает в VertexFactory значение &VFs.VertexFactoryOverrideColorVertexBuffer
806   Записывает в OutMeshBatchElement.VertexFactoryUserData значение ProxyLODInfo.OverrideColorVFUniformBuffer.GetReference()
807   Записывает в OutMeshBatchElement.UserData значение ProxyLODInfo.OverrideColorVertexBuffer
808   Записывает в OutMeshBatchElement.bUserDataIsColorVertexBuffer значение true
810 Иначе
812   Записывает в VertexFactory значение &VFs.VertexFactory
814   Записывает в OutMeshBatchElement.VertexFactoryUserData значение VFs.VertexFactory.GetUniformBuffer()
817 Объявляет — const bool bWireframe = false;
821 Объявляет — const bool bUseReversedIndices = GUseReversedIndexBuffer && ShouldRenderBackFaces() && (LOD.bHasReversedIndices != 0) && !Material.IsTwoSided();
827 Объявляет — const bool bDitheredLODTransition = !IsMovable() && Material.IsDitheredLODTransition();
829 Объявляет — const uint32 NumPrimitives = SetMeshElementGeometrySource(Section, LOD.IndexBuffer, LOD.AdditionalIndexBuffers, VertexFactory, bWireframe, bUseReversedIndices, OutMeshBatch);
831 Если (NumPrimitives > 0)
833   Записывает в OutMeshBatch.SegmentIndex значение SectionIndex
834   Записывает в OutMeshBatch.MeshIdInPrimitive значение SectionIndex
836   Записывает в OutMeshBatch.LODIndex значение LODIndex
837   Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
838     Записывает в OutMeshBatch.VisualizeLODIndex значение LODIndex
839     Записывает в OutMeshBatch.VisualizeHLODIndex значение HierarchicalLODIndex
841   Записывает в OutMeshBatch.ReverseCulling значение IsReversedCullingNeeded(bUseReversedIndices)
842   Записывает в OutMeshBatch.CastShadow значение bCastShadow && Section.bCastShadow
843   Ветка препроцессора — #if RHI_RAYTRACING
844     Записывает в OutMeshBatch.CastRayTracedShadow значение OutMeshBatch.CastShadow && bCastDynamicShadow
846   Записывает в OutMeshBatch.DepthPriorityGroup значение (ESceneDepthPriorityGroup)InDepthPriorityGroup
847   Записывает в OutMeshBatch.LCI значение &ProxyLODInfo
848   Записывает в OutMeshBatch.MaterialRenderProxy значение MaterialRenderProxy
850   Записывает в OutMeshBatchElement.MinVertexIndex значение Section.MinVertexIndex
851   Записывает в OutMeshBatchElement.MaxVertexIndex значение Section.MaxVertexIndex
852   Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
853     Записывает в OutMeshBatchElement.VisualizeElementIndex значение SectionIndex
856   Вызывает SetMeshElementScreenSize(LODIndex, bDitheredLODTransition, OutMeshBatch)
858   Возвращает true
860 Иначе
862   Возвращает false
```

<a id="sym-1354299"></a>

## FStaticMeshSceneProxy::GetRayTracingMeshElement

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 866 · function

```
bool FStaticMeshSceneProxy::GetRayTracingMeshElement(int32 LODIndex,int32 BatchIndex,int32 SectionIndex,uint8 InDepthPriorityGroup,FMeshBatch & OutMeshBatch) const
```

AST · строки 866–923

```
868 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GetScene().GetFeatureLevel();
869 Объявляет — const FStaticMeshRayTracingProxyLOD& LOD = RenderData->RayTracingProxy->LODs[LODIndex];
870 Объявляет — const FStaticMeshVertexFactories& VFs = (*RenderData->RayTracingProxy->LODVertexFactories)[LODIndex];
871 Объявляет — const FStaticMeshSection& Section = (*LOD.Sections)[SectionIndex];
873 Если (Section.NumTriangles == 0)
875   Возвращает false
878 Объявляет — const FRayTracingLODInfo& LODInfo = RayTracingLODInfos[LODIndex];
880 Объявляет — UMaterialInterface* MaterialInterface = LODInfo.Sections[SectionIndex].Material;
881 Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MaterialInterface->GetRenderProxy();
882 Объявляет — const FMaterial& Material = MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel);
884 Объявляет — const FVertexFactory* VertexFactory = &VFs.VertexFactory;
886 Объявляет — FMeshBatchElement& OutMeshBatchElement = OutMeshBatch.Elements[0];
887 Записывает в OutMeshBatchElement.VertexFactoryUserData значение VFs.VertexFactory.GetUniformBuffer()
889 Объявляет — const bool bWireframe = false;
890 Объявляет — const bool bUseReversedIndices = false;
893 Объявляет — const bool bDitheredLODTransition = !IsMovable() && Material.IsDitheredLODTransition();
895 Объявляет — const uint32 NumPrimitives = SetMeshElementGeometrySource(Section, *LOD.IndexBuffer, nullptr, VertexFactory, bWireframe, bUseReversedIndices, OutMeshBatch);
897 Если (NumPrimitives > 0)
899   Записывает в OutMeshBatch.SegmentIndex значение SectionIndex
900   Записывает в OutMeshBatch.MeshIdInPrimitive значение SectionIndex
902   Записывает в OutMeshBatch.LODIndex значение LODIndex
903   Записывает в OutMeshBatch.ReverseCulling значение IsReversedCullingNeeded(bUseReversedIndices)
904   Записывает в OutMeshBatch.CastShadow значение bCastShadow && Section.bCastShadow
905   Ветка препроцессора — #if RHI_RAYTRACING
906     Записывает в OutMeshBatch.CastRayTracedShadow значение OutMeshBatch.CastShadow && bCastDynamicShadow
908   Записывает в OutMeshBatch.DepthPriorityGroup значение (ESceneDepthPriorityGroup)InDepthPriorityGroup
909   Записывает в OutMeshBatch.LCI значение nullptr
910   Записывает в OutMeshBatch.MaterialRenderProxy значение MaterialRenderProxy
912   Записывает в OutMeshBatchElement.MinVertexIndex значение Section.MinVertexIndex
913   Записывает в OutMeshBatchElement.MaxVertexIndex значение Section.MaxVertexIndex
915   Вызывает SetMeshElementScreenSize(LODIndex, bDitheredLODTransition, OutMeshBatch)
917   Возвращает true
919 Иначе
921   Возвращает false
```

<a id="sym-1354300"></a>

## FStaticMeshSceneProxy::GetRayTracingWPOConfig

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 927 · function

```
void FStaticMeshSceneProxy::GetRayTracingWPOConfig(bool & bOutHasRayTracingRepresentation,bool & bOutDynamicRayTracingGeometry) const
```

Передаёт управление GetStaticMeshRayTracingWPOConfig с аргументами bOutHasRayTracingRepresentation, bOutDynamicRayTracingGeometry. Сам вызов записан как отдельная инструкция.

AST · строки 927–930

```
929 Вызывает GetStaticMeshRayTracingWPOConfig(bOutHasRayTracingRepresentation, bOutDynamicRayTracingGeometry)
```

<a id="sym-1354301"></a>

## FStaticMeshSceneProxy::ShouldEvaluateWPOInRayTracing

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 932 · function

```
bool FStaticMeshSceneProxy::ShouldEvaluateWPOInRayTracing(FVector ViewCenter) const
```

AST · строки 932–935

```
934 Возвращает ShouldStaticMeshEvaluateWPOInRayTracing(ViewCenter, GetBounds())
```

<a id="sym-1354302"></a>

## FStaticMeshSceneProxy::CreateDynamicRayTracingGeometries

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 937 · function

```
void FStaticMeshSceneProxy::CreateDynamicRayTracingGeometries(FRHICommandListBase & RHICmdList)
```

AST · строки 937–965

```
939 Если (!bCreateDynamicRayTracingGeometries)
941   Завершает вызов без значения
944 Вызывает check(bDynamicRayTracingGeometry)
945 Вызывает check(DynamicRayTracingGeometries.IsEmpty())
947 Объявляет — FStaticMeshRayTracingProxyLODArray& RayTracingLODs = RenderData->RayTracingProxy->LODs;
949 Вызывает DynamicRayTracingGeometries.AddDefaulted(RayTracingLODs.Num())
951 Цикл — for (int32 LODIndex = 0; LODIndex < RayTracingLODs.Num(); LODIndex++)
953   Объявляет — FRayTracingGeometryInitializer Initializer = RayTracingLODs[LODIndex].RayTracingGeometry->GetInitializer();
954   Перебор — for (FRayTracingGeometrySegment& Segment : Initializer.Segments)
956     Записывает в Segment.VertexBuffer значение nullptr
958   Записывает в Initializer.bAllowUpdate значение true
959   Записывает в Initializer.bFastBuild значение true
960   Записывает в Initializer.Type значение ERayTracingGeometryInitializerType::Rendering
962   Вызывает DynamicRayTracingGeometries[LODIndex].SetInitializer(MoveTemp(Initializer))
963   Вызывает DynamicRayTracingGeometries[LODIndex].InitResource(RHICmdList)
```

<a id="sym-1354303"></a>

## FStaticMeshSceneProxy::ReleaseDynamicRayTracingGeometries

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 967 · function

```
void FStaticMeshSceneProxy::ReleaseDynamicRayTracingGeometries()
```

AST · строки 967–982

```
969 Если (!bCreateDynamicRayTracingGeometries)
971   Завершает вызов без значения
974 Вызывает checkf(DynamicRayTracingGeometries.IsEmpty() || bDynamicRayTracingGeometry, TEXT("Proxy shouldn't have DynamicRayTracingGeometries since bDynamicRayTracingGeometry is false."))
976 Перебор — for (auto& Geometry : DynamicRayTracingGeometries)
978   Вызывает Geometry.ReleaseResource()
981 Вызывает DynamicRayTracingGeometries.Empty()
```

<a id="sym-1354304"></a>

## FStaticMeshSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 986 · function

```
void FStaticMeshSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 986–1006

```
988 Ветка препроцессора — #if RHI_RAYTRACING
989   Если (IsRayTracingAllowed())
992     Записывает в RayTracingGeometryGroupHandle значение RenderData->RayTracingGeometryGroupHandle
995   Если (IsRayTracingEnabled() && bDynamicRayTracingGeometry)
997     Вызывает CreateDynamicRayTracingGeometries(RHICmdList)
999   Иначе
1001     Вызывает checkf(DynamicRayTracingGeometries.IsEmpty(), TEXT("Proxy shouldn't have entries in DynamicRayTracingGeometries."))
1005 Записывает в MeshPaintTextureDescriptor значение MeshPaintVirtualTexture::GetTextureDescriptor(MeshPaintTextureResource, MeshPaintTextureCoordinateIndex)
```

<a id="sym-1354305"></a>

## FStaticMeshSceneProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1008 · function

```
void FStaticMeshSceneProxy::DestroyRenderThreadResources()
```

AST · строки 1008–1019

```
1010 Вызывает FPrimitiveSceneProxy::DestroyRenderThreadResources()
1012 Ветка препроцессора — #if RHI_RAYTRACING
1013   Вызывает ReleaseDynamicRayTracingGeometries()
1017 Вызывает RemoveSpeedTreeWind()
1018 Записывает в StaticMesh значение nullptr
```

<a id="sym-1354306"></a>

## FStaticMeshSceneProxy::GetWireframeMeshElement

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1022 · function

```
bool FStaticMeshSceneProxy::GetWireframeMeshElement(int32 LODIndex,int32 BatchIndex,const FMaterialRenderProxy * WireframeRenderProxy,uint8 InDepthPriorityGroup,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

AST · строки 1022–1060

```
1024 Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
1025 Объявляет — const FStaticMeshVertexFactories& VFs = RenderData->LODVertexFactories[LODIndex];
1026 Объявляет — const FLODInfo& ProxyLODInfo = LODs[LODIndex];
1027 Объявляет — const FVertexFactory* VertexFactory = nullptr;
1029 Объявляет — FMeshBatchElement& OutBatchElement = OutMeshBatch.Elements[0];
1031 Если (ProxyLODInfo.OverrideColorVertexBuffer)
1033   Записывает в VertexFactory значение &VFs.VertexFactoryOverrideColorVertexBuffer
1035   Записывает в OutBatchElement.VertexFactoryUserData значение ProxyLODInfo.OverrideColorVFUniformBuffer.GetReference()
1037 Иначе
1039   Записывает в VertexFactory значение &VFs.VertexFactory
1041   Записывает в OutBatchElement.VertexFactoryUserData значение VFs.VertexFactory.GetUniformBuffer()
1044 Объявляет — const bool bWireframe = true;
1045 Объявляет — const bool bUseReversedIndices = false;
1046 Объявляет — const bool bDitheredLODTransition = false;
1048 Записывает в OutMeshBatch.ReverseCulling значение IsReversedCullingNeeded(bUseReversedIndices)
1049 Записывает в OutMeshBatch.CastShadow значение bCastShadow
1050 Записывает в OutMeshBatch.DepthPriorityGroup значение (ESceneDepthPriorityGroup)InDepthPriorityGroup
1051 Записывает в OutMeshBatch.MaterialRenderProxy значение WireframeRenderProxy
1053 Записывает в OutBatchElement.MinVertexIndex значение 0
1054 Записывает в OutBatchElement.MaxVertexIndex значение LODModel.GetNumVertices() - 1
1056 Объявляет — const uint32_t NumPrimitives = SetMeshElementGeometrySource(LODModel.Sections[0], LODModel.IndexBuffer, LODModel.AdditionalIndexBuffers, VertexFactory, bWireframe, bUseReversedIndices, OutMeshBatch);
1057 Вызывает SetMeshElementScreenSize(LODIndex, bDitheredLODTransition, OutMeshBatch)
1059 Возвращает NumPrimitives > 0
```

<a id="sym-1354307"></a>

## FStaticMeshSceneProxy::GetCollisionMeshElement

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1062 · function

```
bool FStaticMeshSceneProxy::GetCollisionMeshElement(int32 LODIndex,int32 BatchIndex,int32 SectionIndex,uint8 InDepthPriorityGroup,const FMaterialRenderProxy * RenderProxy,FMeshBatch & OutMeshBatch) const
```

AST · строки 1062–1133

```
1070 Объявляет — const FStaticMeshLODResources& LOD = RenderData->LODResources[LODIndex];
1071 Объявляет — const FStaticMeshVertexFactories& VFs = RenderData->LODVertexFactories[LODIndex];
1072 Объявляет — const FStaticMeshSection& Section = LOD.Sections[SectionIndex];
1074 Если (Section.NumTriangles == 0)
1076   Возвращает false
1079 Объявляет — const FVertexFactory* VertexFactory = nullptr;
1081 Объявляет — const FLODInfo& ProxyLODInfo = LODs[LODIndex];
1083 Объявляет — const bool bWireframe = false;
1084 Объявляет — const bool bUseReversedIndices = false;
1085 Объявляет — const bool bAllowPreCulledIndices = true;
1086 Объявляет — const bool bDitheredLODTransition = false;
1088 Вызывает SetMeshElementGeometrySource(Section, LOD.IndexBuffer, LOD.AdditionalIndexBuffers, VertexFactory, bWireframe, bUseReversedIndices, OutMeshBatch)
1090 Объявляет — FMeshBatchElement& OutMeshBatchElement = OutMeshBatch.Elements[0];
1092 Если (ProxyLODInfo.OverrideColorVertexBuffer)
1094   Записывает в VertexFactory значение &VFs.VertexFactoryOverrideColorVertexBuffer
1096   Записывает в OutMeshBatchElement.VertexFactoryUserData значение ProxyLODInfo.OverrideColorVFUniformBuffer.GetReference()
1098 Иначе
1100   Записывает в VertexFactory значение &VFs.VertexFactory
1102   Записывает в OutMeshBatchElement.VertexFactoryUserData значение VFs.VertexFactory.GetUniformBuffer()
1105 Если (OutMeshBatchElement.NumPrimitives > 0)
1107   Записывает в OutMeshBatch.LODIndex значение LODIndex
1108   Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
1109     Записывает в OutMeshBatch.VisualizeLODIndex значение LODIndex
1110     Записывает в OutMeshBatch.VisualizeHLODIndex значение HierarchicalLODIndex
1112   Записывает в OutMeshBatch.ReverseCulling значение IsReversedCullingNeeded(bUseReversedIndices)
1113   Записывает в OutMeshBatch.CastShadow значение false
1114   Записывает в OutMeshBatch.DepthPriorityGroup значение (ESceneDepthPriorityGroup)InDepthPriorityGroup
1115   Записывает в OutMeshBatch.LCI значение &ProxyLODInfo
1116   Записывает в OutMeshBatch.VertexFactory значение VertexFactory
1117   Записывает в OutMeshBatch.MaterialRenderProxy значение RenderProxy
1119   Записывает в OutMeshBatchElement.MinVertexIndex значение Section.MinVertexIndex
1120   Записывает в OutMeshBatchElement.MaxVertexIndex значение Section.MaxVertexIndex
1121   Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
1122     Записывает в OutMeshBatchElement.VisualizeElementIndex значение SectionIndex
1125   Вызывает SetMeshElementScreenSize(LODIndex, bDitheredLODTransition, OutMeshBatch)
1127   Возвращает true
1129 Иначе
1131   Возвращает false
```

<a id="sym-1354308"></a>

## FStaticMeshSceneProxy::GetPrimitiveDistance

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1137 · function

```
bool FStaticMeshSceneProxy::GetPrimitiveDistance(int32 LODIndex,int32 SectionIndex,const FVector & ViewOrigin,float & PrimitiveDistance) const
```

AST · строки 1137–1167

```
1139 Объявляет — const bool bUseNewMetrics = CVarStreamingUseNewMetrics.GetValueOnRenderThread() != 0;
1140 Объявляет — const float OneOverDistanceMultiplier = 1.f / FMath::Max<float>(UE_SMALL_NUMBER, StreamingDistanceMultiplier);
1142 Если (bUseNewMetrics && LODs.IsValidIndex(LODIndex) && LODs[LODIndex].Sections.IsValidIndex(SectionIndex))
1145   Объявляет — const int32 MaterialIndex = LODs[LODIndex].Sections[SectionIndex].MaterialIndex;
1147   Если (MaterialStreamingRelativeBoxes.IsValidIndex(MaterialIndex))
1149     Объявляет — FBoxSphereBounds MaterialBounds;
1150     Вызывает UnpackRelativeBox(GetBounds(), MaterialStreamingRelativeBoxes[MaterialIndex], MaterialBounds)
1152     Объявляет — FVector ViewToObject = (MaterialBounds.Origin - ViewOrigin).GetAbs();
1153     Объявляет — FVector BoxViewToObject = ViewToObject.ComponentMin(MaterialBounds.BoxExtent);
1154     Объявляет — float DistSq = FVector::DistSquared(BoxViewToObject, ViewToObject);
1156     Записывает в PrimitiveDistance значение FMath::Sqrt(FMath::Max<float>(1.f, DistSq)) * OneOverDistanceMultiplier
1157     Возвращает true
1161 Если (FPrimitiveSceneProxy::GetPrimitiveDistance(LODIndex, SectionIndex, ViewOrigin, PrimitiveDistance))
1163   Обновляет PrimitiveDistance операцией *= с OneOverDistanceMultiplier
1164   Возвращает true
1166 Возвращает false
```

<a id="sym-1354309"></a>

## FStaticMeshSceneProxy::GetMeshUVDensities

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1169 · function

```
bool FStaticMeshSceneProxy::GetMeshUVDensities(int32 LODIndex,int32 SectionIndex,FVector4 & WorldUVDensities) const
```

AST · строки 1169–1190

```
1171 Если (LODs.IsValidIndex(LODIndex) && LODs[LODIndex].Sections.IsValidIndex(SectionIndex))
1174   Объявляет — const int32 MaterialIndex = LODs[LODIndex].Sections[SectionIndex].MaterialIndex;
1176   Если (RenderData->UVChannelDataPerMaterial.IsValidIndex(MaterialIndex))
1178     Объявляет — const FMeshUVChannelInfo& UVChannelData = RenderData->UVChannelDataPerMaterial[MaterialIndex];
1180     Вызывает WorldUVDensities.Set( UVChannelData.LocalUVDensities[0] * StreamingTransformScale, UVChannelData.LocalUVDensities[1] * StreamingTransformScale, UVChannelData.LocalUVDensities[2] * StreamingTransformScale, UVChannelData.LocalUVDensities[3] * StreamingTransformScale)
1186     Возвращает true
1189 Возвращает FPrimitiveSceneProxy::GetMeshUVDensities(LODIndex, SectionIndex, WorldUVDensities)
```

<a id="sym-1354310"></a>

## FStaticMeshSceneProxy::GetMaterialTextureScales

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1192 · function

```
bool FStaticMeshSceneProxy::GetMaterialTextureScales(int32 LODIndex,int32 SectionIndex,const FMaterialRenderProxy * MaterialRenderProxy,FVector4f * OneOverScales,FIntVector4 * UVChannelIndices) const
```

AST · строки 1192–1222

```
1194 Если (LODs.IsValidIndex(LODIndex) && LODs[LODIndex].Sections.IsValidIndex(SectionIndex))
1196   Объявляет — const UMaterialInterface* Material = LODs[LODIndex].Sections[SectionIndex].Material;
1197   Если (Material)
1200     Перебор — for (const FMaterialTextureInfo& TextureData : Material->GetTextureStreamingData())
1202       Объявляет — const int32 TextureIndex = TextureData.TextureIndex;
1203       Если (TextureData.IsValid(true))
1205         Записывает в OneOverScales[TextureIndex / 4][TextureIndex % 4] значение 1.f / TextureData.SamplingScale
1206         Записывает в UVChannelIndices[TextureIndex / 4][TextureIndex % 4] значение TextureData.UVChannelIndex
1209     Перебор — for (const FMaterialTextureInfo& TextureData : Material->TextureStreamingDataMissingEntries)
1211       Объявляет — const int32 TextureIndex = TextureData.TextureIndex;
1212       Если (TextureIndex >= 0 && TextureIndex < TEXSTREAM_MAX_NUM_TEXTURES_PER_MATERIAL)
1214         Записывает в OneOverScales[TextureIndex / 4][TextureIndex % 4] значение 1.f
1215         Записывает в UVChannelIndices[TextureIndex / 4][TextureIndex % 4] значение 0
1218     Возвращает true
1221 Возвращает false
```

<a id="sym-1354311"></a>

## FStaticMeshSceneProxy::SetMeshElementGeometrySource

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1225 · function

```
uint32 FStaticMeshSceneProxy::SetMeshElementGeometrySource(const FStaticMeshSection & Section,const FRawStaticIndexBuffer & IndexBuffer,const FAdditionalStaticMeshIndexBuffers * AdditionalIndexBuffers,const FVertexFactory * VertexFactory,bool bWireframe,bool bUseReversedIndices,FMeshBatch & OutMeshBatch) const
```

AST · строки 1225–1276

```
1234 Если (Section.NumTriangles == 0)
1236   Возвращает 0
1239 Объявляет — FMeshBatchElement& OutMeshBatchElement = OutMeshBatch.Elements[0];
1240 Объявляет — uint32 NumPrimitives = 0;
1242 Если (bWireframe)
1244   Если (AdditionalIndexBuffers && AdditionalIndexBuffers->WireframeIndexBuffer.IsInitialized())
1246     Записывает в OutMeshBatch.Type значение PT_LineList
1247     Записывает в OutMeshBatchElement.FirstIndex значение 0
1248     Записывает в OutMeshBatchElement.IndexBuffer значение &AdditionalIndexBuffers->WireframeIndexBuffer
1249     Записывает в NumPrimitives значение AdditionalIndexBuffers->WireframeIndexBuffer.GetNumIndices() / 2
1251   Иначе
1253     Записывает в OutMeshBatch.Type значение PT_TriangleList
1255     Записывает в OutMeshBatchElement.FirstIndex значение 0
1256     Записывает в OutMeshBatchElement.IndexBuffer значение &IndexBuffer
1257     Записывает в NumPrimitives значение IndexBuffer.GetNumIndices() / 3
1259     Записывает в OutMeshBatch.bWireframe значение true
1260     Записывает в OutMeshBatch.bDisableBackfaceCulling значение true
1263 Иначе
1265   Записывает в OutMeshBatch.Type значение PT_TriangleList
1267   Записывает в OutMeshBatchElement.IndexBuffer значение bUseReversedIndices ? &AdditionalIndexBuffers->ReversedIndexBuffer : &IndexBuffer
1268   Записывает в OutMeshBatchElement.FirstIndex значение Section.FirstIndex
1269   Записывает в NumPrimitives значение Section.NumTriangles
1272 Записывает в OutMeshBatchElement.NumPrimitives значение NumPrimitives
1273 Записывает в OutMeshBatch.VertexFactory значение VertexFactory
1275 Возвращает NumPrimitives
```

<a id="sym-1354312"></a>

## FStaticMeshSceneProxy::SetMeshElementGeometrySource

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1278 · function

```
uint32 FStaticMeshSceneProxy::SetMeshElementGeometrySource(int32 LODIndex,int32 SectionIndex,bool bWireframe,bool bUseReversedIndices,bool bAllowPreCulledIndices,const FVertexFactory * VertexFactory,FMeshBatch & OutMeshBatch) const
```

AST · строки 1278–1292

```
1287 Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
1289 Объявляет — const FStaticMeshSection& Section = LODModel.Sections[SectionIndex];
1291 Возвращает SetMeshElementGeometrySource(Section, LODModel.IndexBuffer, LODModel.AdditionalIndexBuffers, VertexFactory, bWireframe, bUseReversedIndices, OutMeshBatch)
```

<a id="sym-1354313"></a>

## FStaticMeshSceneProxy::SetMeshElementScreenSize

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1294 · function

```
void FStaticMeshSceneProxy::SetMeshElementScreenSize(int32 LODIndex,bool bDitheredLODTransition,FMeshBatch & OutMeshBatch) const
```

AST · строки 1294–1316

```
1296 Объявляет — FMeshBatchElement& OutBatchElement = OutMeshBatch.Elements[0];
1298 Если (ForcedLodModel > 0)
1300   Записывает в OutMeshBatch.bDitheredLODTransition значение false
1302   Записывает в OutBatchElement.MaxScreenSize значение 0.0f
1303   Записывает в OutBatchElement.MinScreenSize значение -1.0f
1305 Иначе
1307   Записывает в OutMeshBatch.bDitheredLODTransition значение bDitheredLODTransition
1309   Записывает в OutBatchElement.MaxScreenSize значение GetScreenSize(LODIndex)
1310   Записывает в OutBatchElement.MinScreenSize значение 0.0f
1311   Если (LODIndex < MAX_STATIC_MESH_LODS - 1)
1313     Записывает в OutBatchElement.MinScreenSize значение GetScreenSize(LODIndex + 1)
```

<a id="sym-1354314"></a>

## FStaticMeshSceneProxy::ShouldRenderBackFaces

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1318 · function

```
bool FStaticMeshSceneProxy::ShouldRenderBackFaces() const
```

AST · строки 1318–1322

```
1321 Возвращает bReverseCulling != IsLocalToWorldDeterminantNegative()
```

<a id="sym-1354315"></a>

## FStaticMeshSceneProxy::IsReversedCullingNeeded

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1324 · function

```
bool FStaticMeshSceneProxy::IsReversedCullingNeeded(bool bUseReversedIndices) const
```

AST · строки 1324–1327

```
1326 Возвращает ShouldRenderBackFaces() && !bUseReversedIndices
```

<a id="sym-1354316"></a>

## UStaticMeshComponent::CreateMeshHitProxy

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1332 · function

```
HHitProxy * UStaticMeshComponent::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex) const
```

AST · строки 1332–1342

```
1334 Объявляет — HActor* ActorHitProxy = nullptr;
1336 Если (GetOwner())
1338   Записывает в ActorHitProxy значение new HActor(GetOwner(), this, HitProxyPriority, SectionIndex, MaterialIndex)
1341 Возвращает ActorHitProxy
```

<a id="sym-1354317"></a>

## FStaticMeshSceneProxy::CreateHitProxies

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1344 · function

```
HHitProxy * FStaticMeshSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 1344–1348

```
1347 Возвращает FStaticMeshSceneProxy::CreateHitProxies(Component->GetPrimitiveComponentInterface(), OutHitProxies)
```

<a id="sym-1354318"></a>

## FStaticMeshSceneProxy::CreateHitProxies

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1350 · function

```
HHitProxy * FStaticMeshSceneProxy::CreateHitProxies(IPrimitiveComponent * ComponentInterface,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 1350–1389

```
1354 Объявляет — HHitProxy* DefaultHitProxy = FPrimitiveSceneProxy::CreateHitProxies(ComponentInterface, OutHitProxies);
1357 Вызывает check (! (ComponentInterface->GetUObject<UBrushComponent>()))
1361 Цикл — for ( int32 LODIndex = 0; LODIndex < RenderData->LODResources.Num(); LODIndex++ )
1363   Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
1365   Вызывает check(LODs[LODIndex].Sections.Num() == LODModel.Sections.Num())
1367   Цикл — for ( int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++ )
1369     Объявляет — HHitProxy* HitProxy;
1371     Объявляет — int32 MaterialIndex = LODModel.Sections[SectionIndex].MaterialIndex;
1373     Записывает в HitProxy значение ComponentInterface->CreateMeshHitProxy(SectionIndex, MaterialIndex)
1375     Если (HitProxy)
1377       Объявляет — FLODInfo::FSectionInfo& Section = LODs[LODIndex].Sections[SectionIndex];
1380       Вызывает check(Section.HitProxy == NULL)
1381       Записывает в Section.HitProxy значение HitProxy
1383       Вызывает OutHitProxies.Add(HitProxy)
1388 Возвращает DefaultHitProxy
```

<a id="sym-1354319"></a>

## SetupMeshBatchForRuntimeVirtualTexture

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1392 · function

```
void SetupMeshBatchForRuntimeVirtualTexture(FMeshBatch & MeshBatch)
```

AST · строки 1392–1400

```
1394 Записывает в MeshBatch.CastShadow значение 0
1395 Записывает в MeshBatch.bUseAsOccluder значение 0
1396 Записывает в MeshBatch.bUseForDepthPass значение 0
1397 Записывает в MeshBatch.bUseForMaterial значение 0
1398 Записывает в MeshBatch.bDitheredLODTransition значение 0
1399 Записывает в MeshBatch.bRenderToVirtualTexture значение 1
```

<a id="sym-1354320"></a>

## FStaticMeshSceneProxy::DrawStaticElements

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1402 · function

```
void FStaticMeshSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

AST · строки 1402–1627

```
1404 Вызывает checkSlow(IsInParallelRenderingThread())
1405 Если (!HasViewDependentDPG())
1408   Объявляет — ESceneDepthPriorityGroup PrimitiveDPG = GetStaticDepthPriorityGroup();
1409   Объявляет — int32 NumLODs = RenderData->LODResources.Num();
1411   Объявляет — bool bIsMeshElementSelected = false;
1412   Объявляет — const auto FeatureLevel = GetScene().GetFeatureLevel();
1413   Объявляет — const bool IsMobile = IsMobilePlatform(GetScene().GetShaderPlatform());
1414   Объявляет — const int32 NumRuntimeVirtualTextureTypes = RuntimeVirtualTextureMaterialTypes.Num();
1417   Если (ForcedLodModel > 0)
1419     Объявляет — int32 LODIndex = FMath::Clamp(ForcedLodModel, ClampedMinLOD + 1, NumLODs) - 1;
1421     Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
1424     Цикл — for(int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
1426       Объявляет — const FLODInfo::FSectionInfo& Section = LODs[LODIndex].Sections[SectionIndex];
1427       Ветка препроцессора — #if WITH_EDITOR
1428         Если (GIsEditor)
1430           Записывает в bIsMeshElementSelected значение Section.bSelected
1431           Вызывает PDI->SetHitProxy(Section.HitProxy)
1435       Объявляет — UMaterialInterface* SpecifiedOverlayMaterial = OverlayMaterial;
1436       Если (UMaterialInterface* SectionOverlayMaterial = Section.OverlayMaterial)
1438         Записывает в SpecifiedOverlayMaterial значение SectionOverlayMaterial
1441       Объявляет — const int32 NumBatches = GetNumMeshBatches();
1442       Вызывает PDI->ReserveMemoryForMeshes(NumBatches * (1 + NumRuntimeVirtualTextureTypes))
1444       Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
1446         Объявляет — FMeshBatch BaseMeshBatch;
1448         Если (GetMeshElement(LODIndex, BatchIndex, SectionIndex, PrimitiveDPG, bIsMeshElementSelected, true, BaseMeshBatch))
1450           Если (NumRuntimeVirtualTextureTypes > 0)
1453             Объявляет — FMeshBatch MeshBatch(BaseMeshBatch);
1454             Вызывает SetupMeshBatchForRuntimeVirtualTexture(MeshBatch)
1455             Перебор — for (ERuntimeVirtualTextureMaterialType MaterialType : RuntimeVirtualTextureMaterialTypes)
1457               Записывает в MeshBatch.RuntimeVirtualTextureMaterialType значение (uint32)MaterialType
1458               Вызывает PDI->DrawMesh(MeshBatch, FLT_MAX)
1463           Вызывает PDI->DrawMesh(BaseMeshBatch, FLT_MAX)
1466           Если (SpecifiedOverlayMaterial != nullptr)
1468             Объявляет — FMeshBatch OverlayMeshBatch(BaseMeshBatch);
1469             Записывает в OverlayMeshBatch.bOverlayMaterial значение true
1470             Записывает в OverlayMeshBatch.CastShadow значение false
1471             Записывает в OverlayMeshBatch.bSelectable значение false
1472             Записывает в OverlayMeshBatch.MaterialRenderProxy значение SpecifiedOverlayMaterial->GetRenderProxy()
1474             Обновляет OverlayMeshBatch.MeshIdInPrimitive операцией += с LODModel.Sections.Num()
1475             Вызывает PDI->DrawMesh(OverlayMeshBatch, FLT_MAX)
1481   Иначе
1483     Цикл — for (int32 LODIndex = ClampedMinLOD; LODIndex < NumLODs; ++LODIndex)
1485       Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
1486       Объявляет — float ScreenSize = GetScreenSize(LODIndex);
1488       Объявляет — bool bUseUnifiedMeshForShadow = false;
1489       Объявляет — bool bUseUnifiedMeshForDepth = false;
1491       Если (GUseShadowIndexBuffer && LODModel.bHasDepthOnlyIndices)
1493         Объявляет — const FLODInfo& ProxyLODInfo = LODs[LODIndex];
1496         Объявляет — bool bSafeToUseUnifiedMesh = true;
1498         Объявляет — bool bAnySectionUsesDitheredLODTransition = false;
1499         Объявляет — bool bAllSectionsUseDitheredLODTransition = true;
1500         Объявляет — bool bIsMovable = IsMovable();
1501         Объявляет — bool bAllSectionsCastShadow = bCastShadow;
1503         Цикл — for (int32 SectionIndex = 0; bSafeToUseUnifiedMesh && SectionIndex < LODModel.Sections.Num(); SectionIndex++)
1505           Объявляет — const FMaterial& Material = ProxyLODInfo.Sections[SectionIndex].Material->GetRenderProxy()->GetIncompleteMaterialWithFallback(FeatureLevel);
1507           Записывает в bAnySectionUsesDitheredLODTransition значение bAnySectionUsesDitheredLODTransition || (!bIsMovable && Material.IsDitheredLODTransition())
1508           Записывает в bAllSectionsUseDitheredLODTransition значение bAllSectionsUseDitheredLODTransition && (!bIsMovable && Material.IsDitheredLODTransition())
1509           Объявляет — const FStaticMeshSection& Section = LODModel.Sections[SectionIndex];
1511           Записывает в bSafeToUseUnifiedMesh значение !(bAnySectionUsesDitheredLODTransition && !bAllSectionsUseDitheredLODTransition) // can't use a single section if they are not homogeneous && Material.WritesEveryPixel() && !Material.IsTwoSided() && !Material.IsThinSurface() && !IsTranslucentBlendMode(Material) && !Material.MaterialModifiesMeshPosition_RenderThread() && Material.GetMaterialDomain() == MD_Surface && !Material.IsSky() && !Material.GetShadingModels().HasShadingModel(MSM_SingleLayerWater)
1522           Обновляет bAllSectionsCastShadow операцией &= с Section.bCastShadow
1525         Если (bSafeToUseUnifiedMesh)
1527           Записывает в bUseUnifiedMeshForShadow значение bAllSectionsCastShadow
1530           Записывает в bUseUnifiedMeshForDepth значение ShouldUseAsOccluder() && GetScene().GetShadingPath() == EShadingPath::Deferred && !IsMovable()
1532           Если (bUseUnifiedMeshForShadow || bUseUnifiedMeshForDepth)
1534             Объявляет — const int32 NumBatches = GetNumMeshBatches();
1536             Вызывает PDI->ReserveMemoryForMeshes(NumBatches)
1538             Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
1540               Объявляет — FMeshBatch MeshBatch;
1542               Если (GetShadowMeshElement(LODIndex, BatchIndex, PrimitiveDPG, MeshBatch, bAllSectionsUseDitheredLODTransition))
1544                 Записывает в bUseUnifiedMeshForShadow значение bAllSectionsCastShadow
1546                 Записывает в MeshBatch.CastShadow значение bUseUnifiedMeshForShadow
1547                 Записывает в MeshBatch.bUseForDepthPass значение bUseUnifiedMeshForDepth
1548                 Записывает в MeshBatch.bUseAsOccluder значение bUseUnifiedMeshForDepth
1549                 Записывает в MeshBatch.bUseForMaterial значение false
1551                 Вызывает PDI->DrawMesh(MeshBatch, ScreenSize)
1559       Цикл — for(int32 SectionIndex = 0;SectionIndex < LODModel.Sections.Num();SectionIndex++)
1561         Объявляет — const FLODInfo::FSectionInfo& Section = LODs[LODIndex].Sections[SectionIndex];
1562         Ветка препроцессора — #if WITH_EDITOR
1563           Если ( GIsEditor )
1565             Записывает в bIsMeshElementSelected значение Section.bSelected
1566             Вызывает PDI->SetHitProxy(Section.HitProxy)
1570         Объявляет — UMaterialInterface* SpecifiedOverlayMaterial = OverlayMaterial;
1571         Если (UMaterialInterface* SectionOverlayMaterial = Section.OverlayMaterial)
1573           Записывает в SpecifiedOverlayMaterial значение SectionOverlayMaterial
1576         Объявляет — const int32 NumBatches = GetNumMeshBatches();
1577         Вызывает PDI->ReserveMemoryForMeshes(NumBatches * (1 + NumRuntimeVirtualTextureTypes))
1579         Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
1581           Объявляет — FMeshBatch BaseMeshBatch;
1582           Если (GetMeshElement(LODIndex, BatchIndex, SectionIndex, PrimitiveDPG, bIsMeshElementSelected, true, BaseMeshBatch))
1584             Если (NumRuntimeVirtualTextureTypes > 0)
1587               Объявляет — FMeshBatch MeshBatch(BaseMeshBatch);
1588               Вызывает SetupMeshBatchForRuntimeVirtualTexture(MeshBatch)
1590               Перебор — for (ERuntimeVirtualTextureMaterialType MaterialType : RuntimeVirtualTextureMaterialTypes)
1592                 Записывает в MeshBatch.RuntimeVirtualTextureMaterialType значение (uint32)MaterialType
1593                 Вызывает PDI->DrawMesh(MeshBatch, ScreenSize)
1600             Объявляет — FMeshBatch MeshBatch(BaseMeshBatch);
1601             Обновляет MeshBatch.CastShadow операцией &= с !bUseUnifiedMeshForShadow
1602             Обновляет MeshBatch.bUseAsOccluder операцией &= с !bUseUnifiedMeshForDepth
1603             Обновляет MeshBatch.bUseForDepthPass операцией &= с !bUseUnifiedMeshForDepth
1604             Вызывает PDI->DrawMesh(MeshBatch, ScreenSize)
1608             Если (SpecifiedOverlayMaterial != nullptr && OverlayMaterialMaxDrawDistance >= 0.f)
1610               Объявляет — FMeshBatch OverlayMeshBatch(BaseMeshBatch);
1611               Записывает в OverlayMeshBatch.bOverlayMaterial значение true
1612               Записывает в OverlayMeshBatch.CastShadow значение false
1613               Записывает в OverlayMeshBatch.bSelectable значение false
1614               Записывает в OverlayMeshBatch.MaterialRenderProxy значение SpecifiedOverlayMaterial->GetRenderProxy()
1616               Обновляет OverlayMeshBatch.MeshIdInPrimitive операцией += с LODModel.Sections.Num()
1618               Объявляет — float OverlayMeshScreenSize = OverlayMaterialMaxDrawDistance;
1619               Вызывает PDI->DrawMesh(OverlayMeshBatch, OverlayMeshScreenSize)
```

<a id="sym-1354321"></a>

## FStaticMeshSceneProxy::IsCollisionView

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1629 · function

```
bool FStaticMeshSceneProxy::IsCollisionView(const FEngineShowFlags & EngineShowFlags,bool & bDrawSimpleCollision,bool & bDrawComplexCollision) const
```

AST · строки 1629–1652

```
1631 Записывает в bDrawSimpleCollision значение bDrawComplexCollision = false
1633 Объявляет — const bool bInCollisionView = EngineShowFlags.CollisionVisibility || EngineShowFlags.CollisionPawn;
1635 Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
1637   Если (bInCollisionView && IsCollisionEnabled())
1640     Объявляет — bool bHasResponse = EngineShowFlags.CollisionPawn && CollisionResponse.GetResponse(ECC_Pawn) != ECR_Ignore;
1641     Обновляет bHasResponse операцией |= с EngineShowFlags.CollisionVisibility && CollisionResponse.GetResponse(ECC_Visibility) != ECR_Ignore
1643     Если (bHasResponse)
1646       Записывает в bDrawComplexCollision значение (EngineShowFlags.CollisionVisibility && CollisionTraceFlag != ECollisionTraceFlag::CTF_UseSimpleAsComplex) || (EngineShowFlags.CollisionPawn && CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple)
1647       Записывает в bDrawSimpleCollision значение (EngineShowFlags.CollisionPawn && CollisionTraceFlag != ECollisionTraceFlag::CTF_UseComplexAsSimple) || (EngineShowFlags.CollisionVisibility && CollisionTraceFlag == ECollisionTraceFlag::CTF_UseSimpleAsComplex)
1651 Возвращает bInCollisionView
```

<a id="sym-1354322"></a>

## FStaticMeshSceneProxy::GetCurrentFirstLODIdx_Internal

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1654 · function

```
uint8 FStaticMeshSceneProxy::GetCurrentFirstLODIdx_Internal() const
```

AST · строки 1654–1657

```
1656 Возвращает RenderData->CurrentFirstLODIdx
```

<a id="sym-1354323"></a>

## FStaticMeshSceneProxy::GetStreamingLODWantedDeficit

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1660 · function

```
uint8 FStaticMeshSceneProxy::GetStreamingLODWantedDeficit() const
```

AST · строки 1660–1672

```
1662 Если (StaticMesh)
1664   Объявляет — const FStreamableRenderResourceState State = StaticMesh->GetStreamableResourceState();
1665   Объявляет — const uint8 WantedLODs = StaticMesh->GetCachedNumWantedLODs();
1666   Если (WantedLODs > 0 && State.NumResidentLODs > 0)
1668     Возвращает static_cast<uint8>(FMath::Max(0, (int32)WantedLODs - (int32)State.NumResidentLODs))
1671 Возвращает 0
```

<a id="sym-1354324"></a>

## FStaticMeshSceneProxy::OnEvaluateWorldPositionOffsetChanged_RenderThread

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1675 · function

```
void FStaticMeshSceneProxy::OnEvaluateWorldPositionOffsetChanged_RenderThread()
```

AST · строки 1675–1682

```
1677 Если (ShouldOptimizedWPOAffectNonNaniteShaderSelection())
1680   Вызывает GetRendererModule().RequestStaticMeshUpdate(GetPrimitiveSceneInfo())
```

<a id="sym-1354325"></a>

## FStaticMeshSceneProxy::GetMeshDescription

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1684 · function

```
void FStaticMeshSceneProxy::GetMeshDescription(int32 LODIndex,TArray<FMeshBatch> & OutMeshElements) const
```

AST · строки 1684–1703

```
1686 Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
1687 Объявляет — const FLODInfo& ProxyLODInfo = LODs[LODIndex];
1689 Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
1691   Объявляет — const int32 NumBatches = GetNumMeshBatches();
1693   Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
1695     Объявляет — FMeshBatch MeshElement;
1697     Если (GetMeshElement(LODIndex, BatchIndex, SectionIndex, SDPG_World, false, false, MeshElement))
1699       Вызывает OutMeshElements.Add(MeshElement)
```

<a id="sym-1354326"></a>

## FStaticMeshSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 1705 · function

```
void FStaticMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST с фрагментами · строки 1705–2054

```
1707 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_StaticMeshSceneProxy_GetMeshElements)
1709 Объявляет — const bool bIsLightmapSettingError = HasStaticLighting() && !HasValidSettingsForStaticLighting();
1710 Объявляет — const bool bProxyIsSelected = IsSelected();
1711 Объявляет — const FEngineShowFlags& EngineShowFlags = ViewFamily.EngineShowFlags;
1713 Объявляет — bool bDrawSimpleCollision = false, bDrawComplexCollision = false;
1714 Объявляет — const bool bInCollisionView = IsCollisionView(EngineShowFlags, bDrawSimpleCollision, bDrawComplexCollision);
1717 Объявляет — const bool bDrawMesh = !bInCollisionView && ( IsRichView(ViewFamily) || HasViewDependentDPG() || EngineShowFlags.Collision #if STATICMESH_ENABLE_DEBUG_RENDERING || bDrawMeshCollisionIfComplex || bDrawMeshCollisionIfSimple #endif || EngineShowFlags.Bounds || EngineShowFlags.VisualizeInstanceUpdates || bProxyIsSelected || IsHovered() || bIsLightmapSettingError);
1731 Если (EngineShowFlags.StaticMeshes && bDrawMesh)
1734   Объявляет — const bool bIsWireframeView = EngineShowFlags.Wireframe;
1735   Объявляет — const bool bActorColorationEnabled = EngineShowFlags.ActorColoration;
1736   Объявляет — const ERHIFeatureLevel::Type FeatureLevel = ViewFamily.GetFeatureLevel();
1738   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1740     Объявляет — const FSceneView* View = Views[ViewIndex];
1741     Объявляет — const bool bLODColoration = View->Family->EngineShowFlags.LODColoration;
1743     Если (IsShown(View) && (VisibilityMap & (1 << ViewIndex)))
1745       Объявляет — FLODMask LODMask = GetLODMask(View);
1747       Цикл — for (int32 LODIndex = 0; LODIndex < RenderData->LODResources.Num(); LODIndex++)
1749         Если (LODMask.ContainsLOD(LODIndex) && LODIndex >= ClampedMinLOD)
1751           Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
1752           Объявляет — const FLODInfo& ProxyLODInfo = LODs[LODIndex];
1754           Если (AllowDebugViewmodes() && bIsWireframeView && !EngineShowFlags.Materials // If any of the materials are mesh-modifying, we can't use the single merged mesh element of GetWireframeMeshElement() && !ProxyLODInfo.UsesMeshModifyingMaterials())
1758             Объявляет — const FLinearColor ViewWireframeColor( bActorColorationEnabled ? GetPrimitiveColor() : GetWireframeColor() );
1760             Объявляет — auto WireframeMaterialInstance = new FColoredMaterialRenderProxy( GEngine->WireframeMaterial->GetRenderProxy(), GetSelectionColor(ViewWireframeColor,!(GIsEditor && EngineShowFlags.Selection) || bProxyIsSelected, IsHovered(), false) );
1765             Вызывает Collector.RegisterOneFrameMaterialProxy(WireframeMaterialInstance)
1767             Объявляет — const int32 NumBatches = GetNumMeshBatches();
1769             Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
1773               Если (LODModel.Sections.Num() > 0)
1775                 Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
1777                 Если (GetWireframeMeshElement(LODIndex, BatchIndex, WireframeMaterialInstance, SDPG_World, true, Mesh))
1780                   Записывает в Mesh.bCanApplyViewModeOverrides значение false
1781                   Вызывает Collector.AddMesh(ViewIndex, Mesh)
1782                   Вызывает INC_DWORD_STAT_BY(STAT_StaticMeshTriangles, Mesh.GetNumPrimitives())
1787           Иначе
1789             Объявляет — const FLinearColor UtilColor( GetPrimitiveColor() );
1792             Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
1794               Объявляет — const int32 NumBatches = GetNumMeshBatches();
1796               Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
1798                 Объявляет — bool bSectionIsSelected = false;
1799                 Объявляет — FMeshBatch& MeshElement = Collector.AllocateMesh();
1801                 Ветка препроцессора — #if WITH_EDITOR
1802                   Если (GIsEditor)
1804                     Если (EngineShowFlags.FrontBackFace)
1806                       Записывает в MeshElement.bDisableBackfaceCulling значение true
1809                     Объявляет — const FLODInfo::FSectionInfo& Section = LODs[LODIndex].Sections[SectionIndex];
1811                     Записывает в bSectionIsSelected значение Section.bSelected || (bIsWireframeView && bProxyIsSelected)
1812                     Записывает в MeshElement.BatchHitProxyId значение Section.HitProxy ? Section.HitProxy->Id : FHitProxyId()
1816                 Если (GetMeshElement(LODIndex, BatchIndex, SectionIndex, SDPG_World, bSectionIsSelected, true, MeshElement))
1818                   Объявляет — bool bDebugMaterialRenderProxySet = false;
1819                   Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
1821                     Ветка препроцессора — #if WITH_EDITOR
1822                       Если (bProxyIsSelected && EngineShowFlags.PhysicalMaterialMasks && AllowDebugViewmodes())
1825                         Объявляет — UMaterial* PhysMatMaskVisualizationMaterial = GEngine->PhysicalMaterialMaskMaterial;
1826                         Вызывает check(PhysMatMaskVisualizationMaterial)
1828                         Объявляет — FMaterialRenderProxy* PhysMatMaskVisualizationMaterialInstance = nullptr;
1830                         Объявляет — const FLODInfo::FSectionInfo& Section = LODs[LODIndex].Sections[SectionIndex];
1832                         Если (UMaterialInterface* SectionMaterial = Section.Material)
1834                           Если (UPhysicalMaterialMask* PhysicalMaterialMask = SectionMaterial->GetPhysicalMaterialMask())
1836                             Если (PhysicalMaterialMask->MaskTexture)
1838                               Записывает в PhysMatMaskVisualizationMaterialInstance значение new FColoredTexturedMaterialRenderProxy( PhysMatMaskVisualizationMaterial->GetRenderProxy(), FLinearColor::White, NAME_Color, PhysicalMaterialMask->MaskTexture, NAME_LinearColor)
1842                               Вызывает Collector.RegisterOneFrameMaterialProxy(PhysMatMaskVisualizationMaterialInstance)
1843                               Записывает в MeshElement.MaterialRenderProxy значение PhysMatMaskVisualizationMaterialInstance
1845                               Записывает в bDebugMaterialRenderProxySet значение true
1852                       Если (bProxyIsSelected && DrawInRuntimeVirtualTextureOnly(ViewFamily.EngineShowFlags.Editor))
1854                         Если (FColoredMaterialRenderProxy* DebugMaterialProxy = new FColoredMaterialRenderProxy(GEngine->EmissiveMeshMaterial->GetRenderProxy(), FColor::Transparent))
1856                           Вызывает Collector.RegisterOneFrameMaterialProxy(DebugMaterialProxy)
1857                           Записывает в MeshElement.MaterialRenderProxy значение DebugMaterialProxy
1858                           Записывает в bDebugMaterialRenderProxySet значение true
1863                     Если (!bDebugMaterialRenderProxySet && bProxyIsSelected && EngineShowFlags.VertexColors && AllowDebugViewmodes())
1865                       Если (FMaterialRenderProxy* VertexColorVisualizationMaterialInstance = MeshPaintVisualize::GetMaterialRenderProxy(bSectionIsSelected, IsHovered()))
1867                         Вызывает Collector.RegisterOneFrameMaterialProxy(VertexColorVisualizationMaterialInstance)
1868                         Записывает в MeshElement.MaterialRenderProxy значение VertexColorVisualizationMaterialInstance
1869                         Записывает в bDebugMaterialRenderProxySet значение true
1874                   Ветка препроцессора — #if WITH_EDITOR
1875                     Если (!bDebugMaterialRenderProxySet && bSectionIsSelected)
1878                       Записывает в MeshElement.MaterialRenderProxy значение new FOverrideSelectionColorMaterialRenderProxy( GEngine->ShadedLevelColorationUnlitMaterial->GetRenderProxy(), GetSelectionColor(GEngine->GetSelectedMaterialColor(), bSectionIsSelected, IsHovered()) )
1884                   Если (MeshElement.bDitheredLODTransition && LODMask.IsDithered())
1886                     Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
1887                       Если (bLODColoration)
1889                         Если (LODIndex == LODMask.LODIndex0)
1891                           Записывает в MeshElement.CachedLODDither значение FMeshBatch::EDitherState::FadeOut
1893                         Иначе
1893                           Если (LODIndex == LODMask.LODIndex1)
1895                             Записывает в MeshElement.CachedLODDither значение FMeshBatch::EDitherState::FadeIn
1900                   Иначе
1902                     Записывает в MeshElement.bDitheredLODTransition значение false
1905                   Записывает в MeshElement.bCanApplyViewModeOverrides значение true
1906                   Записывает в MeshElement.bUseWireframeSelectionColoring значение bSectionIsSelected
1908                   Вызывает Collector.AddMesh(ViewIndex, MeshElement)
1909                   Вызывает INC_DWORD_STAT_BY(STAT_StaticMeshTriangles,MeshElement.GetNumPrimitives())
1920 Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
1922   Объявляет — FColor SimpleCollisionColor = FColor(157, 149, 223, 255);
1923   Объявляет — FColor ComplexCollisionColor = FColor(0, 255, 255, 255);
1925   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1927     Если (VisibilityMap & (1 << ViewIndex))
1929       Если (AllowDebugViewmodes())
1932         Объявляет — bool bDrawComplexWireframeCollision = (EngineShowFlags.Collision && IsCollisionEnabled() && CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple);
1934         Обновляет bDrawComplexWireframeCollision операцией |= с (bDrawMeshCollisionIfComplex && CollisionTraceFlag != ECollisionTraceFlag::CTF_UseSimpleAsComplex)
1936         Обновляет bDrawComplexWireframeCollision операцией |= с (bDrawMeshCollisionIfSimple && CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple)
1939         Если (bDrawComplexWireframeCollision || (bInCollisionView && bDrawComplexCollision))
1942           Если (RenderData->LODResources.Num() > 0)
1945             Объявляет — int32 DrawLOD = FMath::Clamp(LODForCollision, 0, RenderData->LODResources.Num() - 1);
1946             Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[DrawLOD];
1948             Объявляет — UMaterial* MaterialToUse = UMaterial::GetDefaultMaterial(MD_Surface);
1949             Объявляет — FLinearColor DrawCollisionColor = GetWireframeColor();
1951             Если (bInCollisionView)
1953               Записывает в MaterialToUse значение GEngine->ShadedLevelColorationUnlitMaterial
1956             Иначе
1958               Записывает в MaterialToUse значение GEngine->WireframeMaterial
1959               Записывает в DrawCollisionColor значение (CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple) ? SimpleCollisionColor : ComplexCollisionColor
1963             Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
1966               Если (LODModel.Sections[SectionIndex].bEnableCollision)
1968                 Ветка препроцессора — #if WITH_EDITOR
1970                   Объявляет — const bool bSectionIsSelected = LODs[DrawLOD].Sections[SectionIndex].bSelected;
1971                   Ветка препроцессора — #else
1972                     Объявляет — const bool bSectionIsSelected = false;
1976                 Объявляет — FColoredMaterialRenderProxy* CollisionMaterialInstance = new FColoredMaterialRenderProxy(MaterialToUse->GetRenderProxy(), DrawCollisionColor);
1977                 Вызывает Collector.RegisterOneFrameMaterialProxy(CollisionMaterialInstance)
1980                 Цикл — for (int32 BatchIndex = 0; BatchIndex < GetNumMeshBatches(); BatchIndex++)
1982                   Объявляет — FMeshBatch& CollisionElement = Collector.AllocateMesh();
1983                   Если (GetCollisionMeshElement(DrawLOD, BatchIndex, SectionIndex, SDPG_World, CollisionMaterialInstance, CollisionElement))
1985                     Вызывает Collector.AddMesh(ViewIndex, CollisionElement)
1986                     Вызывает INC_DWORD_STAT_BY(STAT_StaticMeshTriangles, CollisionElement.GetNumPrimitives())
1996       Объявляет — const bool bDrawSimpleWireframeCollision = (EngineShowFlags.Collision && IsCollisionEnabled() && CollisionTraceFlag != ECollisionTraceFlag::CTF_UseComplexAsSimple);
1998       Если ((bDrawSimpleCollision || bDrawSimpleWireframeCollision) && BodySetup)
2000         Если (FMath::Abs(GetLocalToWorld().Determinant()) < UE_SMALL_NUMBER)
2006         Иначе
2008           Объявляет — const bool bDrawSolid = !bDrawSimpleWireframeCollision;
2010           Если (AllowDebugViewmodes() && bDrawSolid)
2013             Объявляет — auto SolidMaterialInstance = new FColoredMaterialRenderProxy( GEngine->ShadedLevelColorationUnlitMaterial->GetRenderProxy(), GetWireframeColor() );
2018             Вызывает Collector.RegisterOneFrameMaterialProxy(SolidMaterialInstance)
2020             Объявляет — FTransform GeomTransform(GetLocalToWorld());
2021             Вызывает BodySetup->AggGeom.GetAggGeom(GeomTransform, GetWireframeColor().ToFColor(true), SolidMaterialInstance, false, true, AlwaysHasVelocity(), ViewIndex, Collector)
2024           Иначе
2026             Объявляет — FTransform GeomTransform(GetLocalToWorld());
2027             Вызывает BodySetup->AggGeom.GetAggGeom(GeomTransform, GetSelectionColor(SimpleCollisionColor, bProxyIsSelected, IsHovered()).ToFColor(true), NULL, ( Owner == NULL ), false, AlwaysHasVelocity(), ViewIndex, Collector)
2032           Если (StaticMesh->GetNavCollision() && StaticMesh->GetNavCollision()->IsDynamicObstacle())
2035             Объявляет — FTransform GeomTransform(GetLocalToWorld());
2036             Объявляет — FColor NavCollisionColor = FColor(118,84,255,255);
2037             Вызывает StaticMesh->GetNavCollision()->DrawSimpleGeom(Collector.GetPDI(ViewIndex), GeomTransform, GetSelectionColor(NavCollisionColor, bProxyIsSelected, IsHovered()).ToFColor(true))
2042       Если (EngineShowFlags.MassProperties && DebugMassData.Num() > 0)
2044         Вызывает DebugMassData[0].DrawDebugMass(Collector.GetPDI(ViewIndex), FTransform(GetLocalToWorld()))
2047       Если (EngineShowFlags.StaticMeshes)
2049         Вызывает RenderBounds(Collector.GetPDI(ViewIndex), EngineShowFlags, GetBounds(), !Owner || IsSelected())
```

<a id="sym-1354327"></a>

## FStaticMeshSceneProxy::GetMeshCardRepresentation

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2057 · function

```
const FCardRepresentationData * FStaticMeshSceneProxy::GetMeshCardRepresentation() const
```

AST · строки 2057–2060

```
2059 Возвращает CardRepresentationData
```

<a id="sym-1354328"></a>

## FStaticMeshSceneProxy::HasRayTracingRepresentation

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2064 · function

```
bool FStaticMeshSceneProxy::HasRayTracingRepresentation() const
```

AST · строки 2064–2067

```
2066 Возвращает bHasRayTracingRepresentation
```

<a id="sym-1354329"></a>

## FStaticMeshSceneProxy::GetStaticRayTracingGeometries

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2069 · function

```
TArray<FRayTracingGeometry * > FStaticMeshSceneProxy::GetStaticRayTracingGeometries() const
```

AST · строки 2069–2086

```
2071 Если (bSupportRayTracing)
2073   Объявляет — FStaticMeshRayTracingProxyLODArray& RayTracingLODs = RenderData->RayTracingProxy->LODs;
2075   Объявляет — TArray<FRayTracingGeometry*> RayTracingGeometries;
2076   Вызывает RayTracingGeometries.AddDefaulted(RayTracingLODs.Num())
2077   Цикл — for (int32 LODIndex = 0; LODIndex < RayTracingLODs.Num(); LODIndex++)
2079     Записывает в RayTracingGeometries[LODIndex] значение RayTracingLODs[LODIndex].RayTracingGeometry
2082   Возвращает MoveTemp(RayTracingGeometries)
2085 Возвращает {}
```

<a id="sym-1354330"></a>

## FStaticMeshSceneProxy::GetStaticRayTracingInstances

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2088 · function

```
void FStaticMeshSceneProxy::GetStaticRayTracingInstances(FStaticRayTracingInstances & OutRayTracingInstances)
```

AST · строки 2088–2143

```
2090 Объявляет — const int32 NumBatches = GetNumMeshBatches();
2091 Объявляет — const ESceneDepthPriorityGroup PrimitiveDPG = GetStaticDepthPriorityGroup();
2093 Объявляет — const FStaticMeshRayTracingProxyLODArray& RayTracingLODs = RenderData->RayTracingProxy->LODs;
2094 Объявляет — const int32 NumLODs = RayTracingLODs.Num();
2095 Объявляет — const int32 RayTracingMinLOD = RenderData->RayTracingProxy->bUsingRenderingLODs ? ClampedMinLOD : 0;
2097 Вызывает OutRayTracingInstances.LODs.SetNum(NumLODs)
2099 Цикл — for (int32 LODIndex = RayTracingMinLOD; LODIndex < NumLODs; ++LODIndex)
2101   Объявляет — const FStaticMeshRayTracingProxyLOD& RayTracingLOD = RayTracingLODs[LODIndex];
2103   Объявляет — TArray<FMeshBatch> RayTracingMaterials;
2105   Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
2107     Цикл — for (int32 SectionIndex = 0; SectionIndex < RayTracingLOD.Sections->Num(); SectionIndex++)
2109       Объявляет — FMeshBatch MeshBatch;
2111       Объявляет — bool bResult;
2112       Если (RenderData->RayTracingProxy->bUsingRenderingLODs)
2115         Записывает в bResult значение GetMeshElement(LODIndex, BatchIndex, SectionIndex, PrimitiveDPG, false, false, MeshBatch)
2117       Иначе
2120         Записывает в bResult значение GetRayTracingMeshElement(LODIndex, BatchIndex, SectionIndex, PrimitiveDPG, MeshBatch)
2123       Если (bResult)
2125         Записывает в MeshBatch.ReverseCulling значение bReverseCulling
2126         Записывает в MeshBatch.SegmentIndex значение SectionIndex
2127         Записывает в MeshBatch.MeshIdInPrimitive значение SectionIndex
2129         Вызывает RayTracingMaterials.Add(MeshBatch)
2134   Если (RayTracingMaterials.IsEmpty())
2136     Переходит к следующей итерации — continue;
2139   Объявляет — FRayTracingInstance& OutRayTracingInstance = OutRayTracingInstances.LODs[LODIndex].Instances.AddDefaulted_GetRef();
2140   Записывает в OutRayTracingInstance.Geometry значение RayTracingLOD.RayTracingGeometry
2141   Записывает в OutRayTracingInstance.Materials значение MoveTemp(RayTracingMaterials)
```

<a id="sym-1354331"></a>

## FStaticMeshSceneProxy::GetRayTracingGeometryGroupHandle

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2145 · function

```
RayTracing::FGeometryGroupHandle FStaticMeshSceneProxy::GetRayTracingGeometryGroupHandle() const
```

AST · строки 2145–2149

```
2147 Вызывает check(IsInRenderingThread() || IsInParallelRenderingThread())
2148 Возвращает RayTracingGeometryGroupHandle
```

<a id="sym-1354332"></a>

## FStaticMeshSceneProxy::GetRaytracingVFAttributeData

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2151 · function

```
FRaytracingVFAttributeData FStaticMeshSceneProxy::GetRaytracingVFAttributeData(const FSceneView * View)
```

AST · строки 2151–2178

```
2153 Объявляет — FRaytracingVFAttributeData Out;
2155 Если (!bSupportRayTracing || !bHasRayTracingRepresentation || !IsRayTracingRelevant())
2157   Возвращает Out
2160 Если (!RenderData || !RenderData->RayTracingProxy || !RenderData->RayTracingProxy->LODVertexFactories)
2162   Возвращает Out
2165 Объявляет — const int32 LODIndex = (View && RenderData->RayTracingProxy->bUsingRenderingLODs) ? FMath::Max(GetLOD(View), (int32)GetCurrentFirstLODIdx_RenderThread()) : 0;
2167 Если (!RenderData->RayTracingProxy->LODVertexFactories->IsValidIndex(LODIndex))
2169   Возвращает Out
2172 Объявляет — const FStaticMeshVertexFactories& VertexFactories = (*RenderData->RayTracingProxy->LODVertexFactories)[LODIndex];
2173 Объявляет — FRaytracingVFSectionData& Section = Out.Sections.Emplace_GetRef();
2174 Записывает в Section.UV.BufferSRV значение VertexFactories.VertexFactory.GetTextureCoordinatesSRV()
2175 Записывает в Section.UV.NumCoordinates значение VertexFactories.VertexFactory.GetNumTexcoords()
2177 Возвращает Out
```

<a id="sym-1354333"></a>

## FStaticMeshSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2180 · function

```
void FStaticMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST с фрагментами · строки 2180–2417

```
2182 Ветка препроцессора — #if DO_CHECK
2184   Если (!ensureMsgf(IsRayTracingRelevant() && bSupportRayTracing && bHasRayTracingRepresentation, TEXT("FStaticMeshSceneProxy::GetDynamicRayTracingInstances(...) should only be called for proxies using dynamic raytracing geometry. ") TEXT("Ray tracing primitive gathering code may be wrong.")))
2188     Завершает вызов без значения
2195 Если (!bDynamicRayTracingGeometry)
2197   Завершает вызов без значения
2200 Если (CVarRayTracingStaticMeshes.GetValueOnRenderThread() == 0)
2203   Завершает вызов без значения
2206 Вызывает checkf(!DynamicRayTracingGeometries.IsEmpty(), TEXT("Proxy should have entries in DynamicRayTracingGeometries when using the GetDynamicRayTracingInstances() code path."))
2208 Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
2209 Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
2213 Объявляет — const int32 FirstActiveViewIndex = FMath::CountTrailingZeros(VisibilityMap);
2214 Вызывает checkf(Views.IsValidIndex(FirstActiveViewIndex), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
2216 Объявляет — const ESceneDepthPriorityGroup PrimitiveDPG = GetStaticDepthPriorityGroup();
2218 Объявляет — FStaticMeshRayTracingProxyLODArray& RayTracingLODs = RenderData->RayTracingProxy->LODs;
2219 Объявляет — const int32 NumLODs = RayTracingLODs.Num();
2221 Объявляет — bool bEvaluateWPO = false;
2223 Объявляет — int32 RayTracingMinLOD = RenderData->RayTracingProxy->bUsingRenderingLODs ? NumLODs - 1 : 0;
2225 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
2227   Если ((VisibilityMap & (1 << ViewIndex)) == 0)
2229     Переходит к следующей итерации — continue;
2232   Объявляет — const FSceneView* View = Views[ViewIndex];
2234   Объявляет — const FVector ViewCenter = View->ViewMatrices.GetViewOrigin();
2235   Обновляет bEvaluateWPO операцией |= с ShouldEvaluateWPOInRayTracing(ViewCenter)
2237   Если (RenderData->RayTracingProxy->bUsingRenderingLODs)
2240     Записывает в RayTracingMinLOD значение FMath::Min(RayTracingMinLOD, GetLOD(View))
2244 Если (RenderData->RayTracingProxy->bUsingRenderingLODs)
2247   Записывает в RayTracingMinLOD значение FMath::Max(RayTracingMinLOD, (int32)GetCurrentFirstLODIdx_RenderThread())
2250 Объявляет — int32 LODIndex = RayTracingMinLOD;
2252 Если (bEvaluateWPO && !RenderData->RayTracingProxy->bUsingRenderingLODs)
2256   Вызывает Collector.AddReferencedGeometryGroupForDynamicUpdate(RenderData->RayTracingGeometryGroupHandle)
2259   Цикл — for (; LODIndex < NumLODs; LODIndex++)
2261     Объявляет — const FStaticMeshRayTracingProxyLOD& CurrentRayTracingLOD = RayTracingLODs[LODIndex];
2263     Если (CurrentRayTracingLOD.bBuffersInlined || CurrentRayTracingLOD.AreBuffersStreamedIn())
2265       Выходит из ближайшего цикла или switch — break;
2269   Если (LODIndex == INDEX_NONE || LODIndex >= NumLODs)
2272     Записывает в bEvaluateWPO значение false
2274     Записывает в LODIndex значение RayTracingMinLOD
2278 Если (!bEvaluateWPO)
2283   Вызывает Collector.AddReferencedGeometryGroup(RenderData->RayTracingGeometryGroupHandle)
2286   Цикл — for (; LODIndex < NumLODs; LODIndex++)
2288     Объявляет — FStaticMeshRayTracingProxyLOD& CurrentRayTracingLOD = RayTracingLODs[LODIndex];
2290     Если (CurrentRayTracingLOD.RayTracingGeometry->HasPendingBuildRequest())
2292       Вызывает CurrentRayTracingLOD.RayTracingGeometry->BoostBuildPriority()
2294     Иначе
2294       Если (CurrentRayTracingLOD.RayTracingGeometry->IsValid() && !CurrentRayTracingLOD.RayTracingGeometry->IsEvicted())
2296         Выходит из ближайшего цикла или switch — break;
2301 Если (LODIndex == INDEX_NONE || LODIndex >= NumLODs)
2303   Завершает вызов без значения
2306 Объявляет — const FStaticMeshRayTracingProxyLOD& RayTracingLOD = RayTracingLODs[LODIndex];
2308 Если (RayTracingLOD.VertexBuffers->StaticMeshVertexBuffer.GetNumVertices() <= 0)
2310   Завершает вызов без значения
2314 Объявляет — FRayTracingGeometry& Geometry = bEvaluateWPO ? DynamicRayTracingGeometries[LODIndex] : *RayTracingLOD.RayTracingGeometry;
2316 Если (bEvaluateWPO)
2318   Если (Geometry.HasPendingBuildRequest())
2322     Завершает вызов без значения
2325 Иначе
2327   Вызывает check(Geometry.IsValid() && !Geometry.IsEvicted() && !Geometry.HasPendingBuildRequest())
2331 Объявляет — FRayTracingInstance RayTracingInstance;
2333 Объявляет — const int32 NumBatches = GetNumMeshBatches();
2334 Объявляет — const int32 NumRayTracingMaterialEntries = RayTracingLOD.Sections->Num() * NumBatches;
2336 Если (NumRayTracingMaterialEntries != CachedRayTracingMaterials.Num() || CachedRayTracingMaterialsLODIndex != LODIndex)
2338   Вызывает CachedRayTracingMaterials.Reset()
2339   Вызывает CachedRayTracingMaterials.Reserve(NumRayTracingMaterialEntries)
2341   Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
2343     Цикл — for (int32 SectionIndex = 0; SectionIndex < RayTracingLOD.Sections->Num(); SectionIndex++)
2345       Объявляет — FMeshBatch MeshBatch;
2347       Объявляет — bool bResult;
2348       Если (RenderData->RayTracingProxy->bUsingRenderingLODs)
2351         Записывает в bResult значение GetMeshElement(LODIndex, BatchIndex, SectionIndex, PrimitiveDPG, false, false, MeshBatch)
2353       Иначе
2356         Записывает в bResult значение GetRayTracingMeshElement(LODIndex, BatchIndex, SectionIndex, PrimitiveDPG, MeshBatch)
2359       Если (bResult)
2361         Записывает в MeshBatch.ReverseCulling значение bReverseCulling
2362         Записывает в MeshBatch.SegmentIndex значение SectionIndex
2363         Записывает в MeshBatch.MeshIdInPrimitive значение SectionIndex
2365         Вызывает CachedRayTracingMaterials.Add(MoveTemp(MeshBatch))
2370   Записывает в RayTracingInstance.MaterialsView значение MakeArrayView(CachedRayTracingMaterials)
2371   Записывает в CachedRayTracingMaterialsLODIndex значение LODIndex
2373 Иначе
2375   Записывает в RayTracingInstance.MaterialsView значение MakeArrayView(CachedRayTracingMaterials)
2378   Записывает в RayTracingInstance.bInstanceMaskAndFlagsDirty значение false
2381 Записывает в RayTracingInstance.Geometry значение &Geometry
2384 Объявляет — const FMatrix& ThisLocalToWorld = GetLocalToWorld();
2385 Записывает в RayTracingInstance.InstanceTransformsView значение MakeArrayView(&ThisLocalToWorld, 1)
2387 Если (bEvaluateWPO && (*RenderData->RayTracingProxy->LODVertexFactories)[LODIndex].VertexFactory.GetType()->SupportsRayTracingDynamicGeometry())
2389   Объявляет — const uint32 NumVertices = RayTracingLOD.VertexBuffers->PositionVertexBuffer.GetNumVertices();
2391   Объявляет — FRayTracingDynamicGeometryUpdateParams UpdateParams;
2392   Записывает в UpdateParams.MeshBatchesView значение CachedRayTracingMaterials
2393   Записывает в UpdateParams.NumVertices значение NumVertices
2394   Записывает в UpdateParams.VertexBufferSize значение uint32((size_t)NumVertices * sizeof(FVector3f))
2395   Записывает в UpdateParams.NumTriangles значение Geometry.GetInitializer().TotalPrimitiveCount
2396   Записывает в UpdateParams.Geometry значение &Geometry
2397   Записывает в UpdateParams.Buffer значение nullptr
2398   Вызывает Collector.AddRayTracingGeometryUpdate(FirstActiveViewIndex, MoveTemp(UpdateParams))
2401 Вызывает check(CachedRayTracingMaterials.Num() == RayTracingInstance.GetMaterials().Num())
2402 Вызывает checkf(RayTracingInstance.Geometry->GetInitializer().Segments.Num() >= CachedRayTracingMaterials.Num(), TEXT("Segments/Materials mismatch. Number of segments: %d. Number of Materials: %d. LOD Index: %d"), RayTracingInstance.Geometry->GetInitializer().Segments.Num(), CachedRayTracingMaterials.Num(), LODIndex)
2407 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
2409   Если ((VisibilityMap & (1 << ViewIndex)) == 0)
2411     Переходит к следующей итерации — continue;
2414   Вызывает Collector.AddRayTracingInstance(ViewIndex, RayTracingInstance)
```

<a id="sym-1354334"></a>

## FStaticMeshSceneProxy::GetLCIs

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2420 · function

```
void FStaticMeshSceneProxy::GetLCIs(FLCIArray & LCIs)
```

AST · строки 2420–2427

```
2422 Цикл — for (int32 LODIndex = 0; LODIndex < LODs.Num(); ++LODIndex)
2424   Объявляет — FLightCacheInterface* LCI = &LODs[LODIndex];
2425   Вызывает LCIs.Push(LCI)
```

<a id="sym-1354335"></a>

## FStaticMeshSceneProxy::CanBeOccluded

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2429 · function

```
bool FStaticMeshSceneProxy::CanBeOccluded() const
```

AST · строки 2429–2432

```
2431 Возвращает !MaterialRelevance.bDisableDepthTest && !MaterialRelevance.bPostMotionBlurTranslucency && !ShouldRenderCustomDepth() && !IsRuntimeVirtualTextureOnly()
```

<a id="sym-1354336"></a>

## FStaticMeshSceneProxy::IsUsingDistanceCullFade

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2434 · function

```
bool FStaticMeshSceneProxy::IsUsingDistanceCullFade() const
```

AST · строки 2434–2437

```
2436 Возвращает MaterialRelevance.bUsesDistanceCullFade
```

<a id="sym-1354337"></a>

## FStaticMeshSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2440 · function

```
FPrimitiveViewRelevance FStaticMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST с фрагментами · строки 2440–2519

```
2442 Вызывает checkSlow(IsInParallelRenderingThread())
2444 Объявляет — FPrimitiveViewRelevance Result;
2445 Записывает в Result.bDrawRelevance значение IsShown(View) && View->Family->EngineShowFlags.StaticMeshes
2446 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
2447 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
2448 Записывает в Result.bRenderInDepthPass значение ShouldRenderInDepthPass()
2449 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
2450 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
2452 Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
2453   Объявляет — bool bDrawSimpleCollision = false, bDrawComplexCollision = false;
2454   Объявляет — const bool bInCollisionView = IsCollisionView(View->Family->EngineShowFlags, bDrawSimpleCollision, bDrawComplexCollision);
2455   Ветка препроцессора — #else
2456     Объявляет — bool bInCollisionView = false;
2458 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
2460 Фрагмент с неоднозначным синтаксисом — if(
2461 Ветка препроцессора — #if !(UE_BUILD_SHIPPING) || WITH_EDITOR
2462   Записывает в IsRichView(*View->Family) || View->Family->EngineShowFlags.Collision || bInCollisionView || View->Family->EngineShowFlags.Bounds || View->Family->EngineShowFlags.VisualizeInstanceUpdates || #endif #if WITH_EDITOR (IsSelected() && View->Family->EngineShowFlags.VertexColors) || (IsSelected() && View->Family->EngineShowFlags.PhysicalMaterialMasks) || (IsSelected() && DrawInRuntimeVirtualTextureOnly(View->Family->EngineShowFlags.Editor)) || #endif #if STATICMESH_ENABLE_DEBUG_RENDERING bDrawMeshCollisionIfComplex || bDrawMeshCollisionIfSimple || #endif // Force down dynamic rendering path if invalid lightmap settings, so we can apply an error material in DrawRichMesh (bAllowStaticLighting && HasStaticLighting() && !HasValidSettingsForStaticLighting()) || HasViewDependentDPG() ) { Result.bDynamicRelevance значение true
2484   Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
2486     Если (View->Family->EngineShowFlags.Collision || bInCollisionView)
2488       Записывает в Result.bDrawRelevance значение true
```

<a id="sym-1354338"></a>

## FStaticMeshSceneProxy::GetLightRelevance

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2521 · function

```
void FStaticMeshSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

AST · строки 2521–2564

```
2524 Записывает в bDynamic значение true
2525 Записывает в bRelevant значение false
2526 Записывает в bLightMapped значение true
2527 Записывает в bShadowMapped значение true
2529 Если (LODs.Num() > 0)
2531   Цикл — for (int32 LODIndex = 0; LODIndex < LODs.Num(); LODIndex++)
2533     Объявляет — const FLODInfo& LCI = LODs[LODIndex];
2535     Объявляет — ELightInteractionType InteractionType = LCI.GetInteraction(LightSceneProxy).GetType();
2537     Если (InteractionType != LIT_CachedIrrelevant)
2539       Записывает в bRelevant значение true
2542     Если (InteractionType != LIT_CachedLightMap && InteractionType != LIT_CachedIrrelevant)
2544       Записывает в bLightMapped значение false
2547     Если (InteractionType != LIT_Dynamic)
2549       Записывает в bDynamic значение false
2552     Если (InteractionType != LIT_CachedSignedDistanceFieldShadowMap2D)
2554       Записывает в bShadowMapped значение false
2558 Иначе
2560   Записывает в bRelevant значение true
2561   Записывает в bLightMapped значение false
2562   Записывает в bShadowMapped значение false
```

<a id="sym-1354339"></a>

## FStaticMeshSceneProxy::GetDistanceFieldAtlasData

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2566 · function

```
void FStaticMeshSceneProxy::GetDistanceFieldAtlasData(const FDistanceFieldVolumeData * & OutDistanceFieldData,float & SelfShadowBias) const
```

AST · строки 2566–2570

```
2568 Записывает в OutDistanceFieldData значение DistanceFieldData
2569 Записывает в SelfShadowBias значение DistanceFieldSelfShadowBias
```

<a id="sym-1354340"></a>

## FStaticMeshSceneProxy::HasDistanceFieldRepresentation

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2572 · function

```
bool FStaticMeshSceneProxy::HasDistanceFieldRepresentation() const
```

AST · строки 2572–2575

```
2574 Возвращает CastsDynamicShadow() && AffectsDistanceFieldLighting() && DistanceFieldData
```

<a id="sym-1354341"></a>

## FStaticMeshSceneProxy::StaticMeshHasPendingStreaming

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2577 · function

```
bool FStaticMeshSceneProxy::StaticMeshHasPendingStreaming() const
```

AST · строки 2577–2580

```
2579 Возвращает StaticMesh && StaticMesh->bHasStreamingUpdatePending
```

<a id="sym-1354342"></a>

## FStaticMeshSceneProxy::HasDynamicIndirectShadowCasterRepresentation

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2582 · function

```
bool FStaticMeshSceneProxy::HasDynamicIndirectShadowCasterRepresentation() const
```

AST · строки 2582–2585

```
2584 Возвращает bCastsDynamicIndirectShadow && FStaticMeshSceneProxy::HasDistanceFieldRepresentation()
```

<a id="sym-1354343"></a>

## FStaticMeshSceneProxy::FLODInfo::FLODInfo

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2588 · function

```
FStaticMeshSceneProxy::FLODInfo::FLODInfo(const FStaticMeshSceneProxyDesc & InProxyDesc,const FStaticMeshVertexFactoriesArray & InLODVertexFactories,int32 LODIndex,int32 InClampedMinLOD,bool bLODsShareStaticLighting)
```

Границы Ctags · строки 2588–2793

```
2593 Объявляет — const auto FeatureLevel = InProxyDesc.Scene->GetFeatureLevel();
2594 Объявляет — const EShaderPlatform ShaderPlatform = InProxyDesc.Scene->GetShaderPlatform();
2596 Объявляет — FStaticMeshRenderData* MeshRenderData = InProxyDesc.GetStaticMesh()->GetRenderData();
2597 Объявляет — FStaticMeshLODResources& LODModel = MeshRenderData->LODResources[LODIndex];
2598 Объявляет — const FStaticMeshVertexFactories& VFs = InLODVertexFactories[LODIndex];
2600 Если (InProxyDesc.LightmapType == ELightmapType::ForceVolumetric)
2602   Вызывает SetGlobalVolumeLightmap(true)
2605 Объявляет — bool bUsePSOPrecacheFallbackMaterial = InProxyDesc.UsePSOPrecacheFallbackMaterial();
2607 Объявляет — bool bMeshMapBuildDataOverriddenByLightmapPreview = false;
2609 Объявляет — const UStaticMeshComponent* Component = InProxyDesc.GetUStaticMeshComponent();
2611 Ветка препроцессора — #if WITH_EDITOR
2613   Если (Component && FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData(Component, LODIndex))
2615     Объявляет — const FMeshMapBuildData* MeshMapBuildData = FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData(Component, LODIndex);
2616     Если (MeshMapBuildData)
2618       Записывает в bMeshMapBuildDataOverriddenByLightmapPreview значение true
2620       Вызывает SetLightMap(MeshMapBuildData->LightMap)
2621       Вызывает SetShadowMap(MeshMapBuildData->ShadowMap)
2622       Вызывает SetResourceCluster(MeshMapBuildData->ResourceCluster)
2623       Записывает в bCanUsePrecomputedLightingParametersFromGPUScene значение true
2624       Записывает в IrrelevantLights значение MeshMapBuildData->IrrelevantLights
2629 Если (LODIndex < InProxyDesc.LODData.Num() && LODIndex >= InClampedMinLOD)
2631   Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = InProxyDesc.LODData[LODIndex];
2633   Если (!bMeshMapBuildDataOverriddenByLightmapPreview)
2635     Если (InProxyDesc.LightmapType != ELightmapType::ForceVolumetric && Component)
2637       Объявляет — const FMeshMapBuildData* MeshMapBuildData = Component->GetMeshMapBuildData(ComponentLODInfo);
2638       Если (MeshMapBuildData)
2640         Вызывает SetLightMap(MeshMapBuildData->LightMap)
2641         Вызывает SetShadowMap(MeshMapBuildData->ShadowMap)
2642         Вызывает SetResourceCluster(MeshMapBuildData->ResourceCluster)
2643         Записывает в bCanUsePrecomputedLightingParametersFromGPUScene значение true
2644         Записывает в IrrelevantLights значение MeshMapBuildData->IrrelevantLights
2650   Если ( ComponentLODInfo.OverrideVertexColors )
2652     Объявляет — bool bBroken = false;
2653     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
2655       Объявляет — const FStaticMeshSection& Section = LODModel.Sections[SectionIndex];
2656       Если (Section.MaxVertexIndex >= ComponentLODInfo.OverrideVertexColors->GetNumVertices())
2658         Записывает в bBroken значение true
2659         Выходит из ближайшего цикла или switch — break;
2662     Если (!bBroken)
2665       Записывает в OverrideColorVertexBuffer значение ComponentLODInfo.OverrideVertexColors
2666       Вызывает check(OverrideColorVertexBuffer->GetStride() == sizeof(FColor))
2668       Объявляет — TUniformBufferRef<FLocalVertexFactoryUniformShaderParameters>* UniformBufferPtr = &OverrideColorVFUniformBuffer;
2669       Объявляет — const FLocalVertexFactory* LocalVF = &VFs.VertexFactoryOverrideColorVertexBuffer;
2670       Объявляет — FColorVertexBuffer* VertexBuffer = OverrideColorVertexBuffer;
2673       Объявляет — FString ComponentPathName = InProxyDesc.GetPathName();
2674       Вызывает checkf(LODModel.VertexBuffers.PositionVertexBuffer.GetNumVertices() > 0, TEXT("LOD: %i of PathName: %s has an empty position stream."), LODIndex, *ComponentPathName)
2676       Вызывает ENQUEUE_RENDER_COMMAND(FLocalVertexFactoryCopyData)( [UniformBufferPtr, LocalVF, LODIndex, VertexBuffer, ComponentPathName](FRHICommandListImmediate& RHICmdList) { if (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform)) { checkf(LocalVF->GetTangentsSRV(), TEXT("LOD: %i of PathName: %s has a null tangents srv."), LODIndex, *ComponentPathName); checkf(LocalVF->GetTextureCoordinatesSRV(), TEXT("LOD: %i of PathName: %s has a null texcoord srv."), LODIndex, *ComponentPathName); } *UniformBufferPtr = CreateLocalVFUniformBuffer(LocalVF, LODIndex, VertexBuffer, 0, 0); })
2691 Если (!bMeshMapBuildDataOverriddenByLightmapPreview)
2693   Если (LODIndex > 0 && bLODsShareStaticLighting && InProxyDesc.LODData.IsValidIndex(0) && InProxyDesc.LightmapType != ELightmapType::ForceVolumetric && LODIndex >= InClampedMinLOD)
2699     Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = InProxyDesc.LODData[0];
2700     Объявляет — const FMeshMapBuildData* MeshMapBuildData = Component ? Component->GetMeshMapBuildData(ComponentLODInfo) : nullptr;
2702     Если (MeshMapBuildData)
2704       Вызывает SetLightMap(MeshMapBuildData->LightMap)
2705       Вызывает SetShadowMap(MeshMapBuildData->ShadowMap)
2706       Вызывает SetResourceCluster(MeshMapBuildData->ResourceCluster)
2707       Записывает в bCanUsePrecomputedLightingParametersFromGPUScene значение true
2708       Записывает в IrrelevantLights значение MeshMapBuildData->IrrelevantLights
2713 Объявляет — const bool bHasSurfaceStaticLighting = GetLightMap() != NULL || GetShadowMap() != NULL;
2716 Вызывает Sections.Empty(MeshRenderData->LODResources[LODIndex].Sections.Num())
2718 Объявляет — TArray<TObjectPtr<UMaterialInterface>> ProxyMaterialSlotsOverlayMaterial;
2719 Вызывает InProxyDesc.GetMaterialSlotsOverlayMaterial(ProxyMaterialSlotsOverlayMaterial)
2721 Цикл — for(int32 SectionIndex = 0;SectionIndex < LODModel.Sections.Num();SectionIndex++)
2723   Объявляет — const FStaticMeshSection& Section = LODModel.Sections[SectionIndex];
2724   Объявляет — FSectionInfo SectionInfo;
2727   Записывает в SectionInfo.Material значение InProxyDesc.GetMaterial(Section.MaterialIndex)
2728   Записывает в SectionInfo.OverlayMaterial значение FMaterialOverlayHelper::GetOverlayMaterial(ProxyMaterialSlotsOverlayMaterial, Section.MaterialIndex)
2729   Записывает в SectionInfo.MaterialIndex значение Section.MaterialIndex
2731   Объявляет — bool bUseDefaultMaterial = (GForceDefaultMaterial && SectionInfo.Material && !IsTranslucentBlendMode(*SectionInfo.Material));
2732   Если (bUsePSOPrecacheFallbackMaterial || bUseDefaultMaterial)
2734     Объявляет — UMaterial* FallbackMaterial = (bUseDefaultMaterial || UPSOPrecacheSettingsManager::GetFallbackMaterial() == nullptr) ? UMaterial::GetDefaultMaterial(MD_Surface) : UPSOPrecacheSettingsManager::GetFallbackMaterial();
2735     Записывает в SectionInfo.Material значение FallbackMaterial
2736     Если (SectionInfo.OverlayMaterial)
2738       Записывает в SectionInfo.OverlayMaterial значение FallbackMaterial
2743   Если (!SectionInfo.Material || !SectionInfo.Material->CheckMaterialUsage_Concurrent(MATUSAGE_StaticMesh) || (bHasSurfaceStaticLighting && !SectionInfo.Material->CheckMaterialUsage_Concurrent(MATUSAGE_StaticLighting)))
2747     Записывает в SectionInfo.Material значение UMaterial::GetDefaultMaterial(MD_Surface)
2748     Если (SectionInfo.OverlayMaterial)
2750       Записывает в SectionInfo.OverlayMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
2755   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2756     Если (GIsEditor)
2758       Если (InProxyDesc.SelectedEditorMaterial >= 0)
2760         Записывает в SectionInfo.bSelected значение (InProxyDesc.SelectedEditorMaterial == Section.MaterialIndex)
2762       Иначе
2764         Записывает в SectionInfo.bSelected значение (InProxyDesc.SelectedEditorSection == SectionIndex)
2770   Вызывает Sections.Add(SectionInfo)
2773   Объявляет — FMaterialResource const* MaterialResource = const_cast<UMaterialInterface const*>(SectionInfo.Material)->GetMaterial_Concurrent()->GetMaterialResource(ShaderPlatform);
2774   Если (MaterialResource)
2776     Если (IsInAnyRenderingThread())
2778       Если (MaterialResource->MaterialModifiesMeshPosition_RenderThread())
2780         Записывает в bUsesMeshModifyingMaterials значение true
2783     Иначе
2785       Если (MaterialResource->MaterialModifiesMeshPosition_GameThread())
2787         Записывает в bUsesMeshModifyingMaterials значение true
```

<a id="sym-1354344"></a>

## FStaticMeshSceneProxy::FLODInfo::FLODInfo::__anon320260fd0502

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2678 · function

```
FStaticMeshSceneProxy::FLODInfo::FLODInfo::__anon320260fd0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2678–2685

```
2677 Захват лямбды — [UniformBufferPtr, LocalVF, LODIndex, VertexBuffer, ComponentPathName]
2679 Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
2681   Вызывает checkf(LocalVF->GetTangentsSRV(), TEXT("LOD: %i of PathName: %s has a null tangents srv."), LODIndex, *ComponentPathName)
2682   Вызывает checkf(LocalVF->GetTextureCoordinatesSRV(), TEXT("LOD: %i of PathName: %s has a null texcoord srv."), LODIndex, *ComponentPathName)
2684 Записывает в *UniformBufferPtr значение CreateLocalVFUniformBuffer(LocalVF, LODIndex, VertexBuffer, 0, 0)
```

<a id="sym-1354345"></a>

## FStaticMeshSceneProxy::FLODInfo::GetInteraction

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2796 · function

```
FLightInteraction FStaticMeshSceneProxy::FLODInfo::GetInteraction(const FLightSceneProxy * LightSceneProxy) const
```

Границы Ctags · строки 2796–2808

```
2799 Объявляет — ELightInteractionType LightInteraction = GetStaticInteraction(LightSceneProxy, IrrelevantLights);
2801 Если (LightInteraction != LIT_MAX)
2803   Возвращает FLightInteraction(LightInteraction)
2807 Возвращает FLightInteraction::Dynamic()
```

<a id="sym-1354346"></a>

## FStaticMeshSceneProxy::FRayTracingLODInfo::FRayTracingLODInfo

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2810 · function

```
FStaticMeshSceneProxy::FRayTracingLODInfo::FRayTracingLODInfo(const FStaticMeshSceneProxyDesc & InProxyDesc,int32 LODIndex)
```

Границы Ctags · строки 2810–2844

```
2812 Объявляет — const auto FeatureLevel = InProxyDesc.GetWorld()->GetFeatureLevel();
2814 Объявляет — FStaticMeshRenderData* MeshRenderData = InProxyDesc.GetStaticMesh()->GetRenderData();
2815 Объявляет — FStaticMeshRayTracingProxyLOD& LOD = MeshRenderData->RayTracingProxy->LODs[LODIndex];
2817 Объявляет — bool bUsePSOPrecacheFallbackMaterial = InProxyDesc.UsePSOPrecacheFallbackMaterial();
2820 Вызывает Sections.Empty(LOD.Sections->Num())
2821 Цикл — for(int32 SectionIndex = 0;SectionIndex < LOD.Sections->Num();SectionIndex++)
2823   Объявляет — const FStaticMeshSection& Section = (*LOD.Sections)[SectionIndex];
2824   Объявляет — FSectionInfo SectionInfo;
2827   Записывает в SectionInfo.Material значение InProxyDesc.GetMaterial(Section.MaterialIndex)
2829   Объявляет — bool bUseDefaultMaterial = (GForceDefaultMaterial && SectionInfo.Material && !IsTranslucentBlendMode(*SectionInfo.Material));
2830   Если (bUsePSOPrecacheFallbackMaterial || bUseDefaultMaterial)
2832     Записывает в SectionInfo.Material значение (bUseDefaultMaterial || UPSOPrecacheSettingsManager::GetFallbackMaterial() == nullptr) ? UMaterial::GetDefaultMaterial(MD_Surface) : UPSOPrecacheSettingsManager::GetFallbackMaterial()
2836   Если (!SectionInfo.Material)
2838     Записывает в SectionInfo.Material значение UMaterial::GetDefaultMaterial(MD_Surface)
2842   Вызывает Sections.Add(SectionInfo)
```

<a id="sym-1354347"></a>

## FStaticMeshSceneProxy::GetScreenSize

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2846 · function

```
float FStaticMeshSceneProxy::GetScreenSize(int32 LODIndex) const
```

AST · строки 2846–2849

```
2848 Возвращает RenderData->ScreenSize[LODIndex].GetValue() * GetLodScreenSizeScale()
```

<a id="sym-1354348"></a>

## FStaticMeshSceneProxy::GetLOD

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2856 · function

```
int32 FStaticMeshSceneProxy::GetLOD(const FSceneView * View) const
```

AST · строки 2856–2885

```
2858 Если (ensureMsgf(RenderData, TEXT("StaticMesh [%s] missing RenderData."), (STATICMESH_ENABLE_DEBUG_RENDERING && StaticMesh) ? *StaticMesh->GetName() : TEXT("None")))
2861   Объявляет — int32 CVarForcedLODLevel = GetCVarForceLOD_AnyThread();
2864   Если (CVarForcedLODLevel >= 0)
2866     Возвращает FMath::Clamp<int32>(CVarForcedLODLevel, 0, RenderData->LODResources.Num() - 1)
2869   Если (ForcedLodModel > 0)
2871     Возвращает FMath::Clamp(ForcedLodModel, ClampedMinLOD + 1, RenderData->LODResources.Num()) - 1
2875 Ветка препроцессора — #if WITH_EDITOR
2876   Если (View->Family && View->Family->EngineShowFlags.LOD == 0)
2878     Возвращает 0
2882 Объявляет — const FBoxSphereBounds& ProxyBounds = GetBounds();
2883 Объявляет — const float LODScale = GetCachedScalabilityCVars().StaticMeshLODDistanceScale * GetLodScreenSizeScale();
2884 Возвращает ComputeStaticMeshLOD(RenderData, ProxyBounds.Origin, ProxyBounds.SphereRadius, *View, ClampedMinLOD, LODScale)
```

<a id="sym-1354349"></a>

## FStaticMeshSceneProxy::GetLODMask

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2887 · function

```
FLODMask FStaticMeshSceneProxy::GetLODMask(const FSceneView * View) const
```

AST с фрагментами · строки 2887–2966

```
2889 Объявляет — FLODMask Result;
2891 Если (!ensureMsgf(RenderData, TEXT("StaticMesh [%s] missing RenderData."), (STATICMESH_ENABLE_DEBUG_RENDERING && StaticMesh) ? *StaticMesh->GetName() : TEXT("None")))
2894   Вызывает Result.SetLOD(0)
2896 Иначе
2898   Объявляет — int32 CVarForcedLODLevel = GetCVarForceLOD();
2901   Если (CVarForcedLODLevel >= 0)
2903     Вызывает Result.SetLOD(FMath::Clamp<int32>(CVarForcedLODLevel, ClampedMinLOD, RenderData->LODResources.Num() - 1))
2905   Иначе
2905     Если (View->DrawDynamicFlags & EDrawDynamicFlags::ForceLowestLOD)
2907       Вызывает Result.SetLOD(RenderData->LODResources.Num() - 1)
2909     Иначе
2909       Если (ForcedLodModel > 0)
2911         Вызывает Result.SetLOD(FMath::Clamp(ForcedLodModel, ClampedMinLOD + 1, RenderData->LODResources.Num()) - 1)
2913   Ветка препроцессора — #if WITH_EDITOR
2914     Объявляет — else if (View->Family && View->Family->EngineShowFlags.LOD == 0)
2916     Вызывает Result.SetLOD(0)
2919   Операция — else { const FBoxSphereBounds& ProxyBounds = GetBounds()
2922   Объявляет — bool bUseDithered = false;
2923   Если (LODs.Num())
2925     Вызывает checkSlow(RenderData)
2928     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GetScene().GetFeatureLevel();
2929     Объявляет — const FLODInfo& ProxyLODInfo = LODs[0];
2930     Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[0];
2932     Цикл — for(int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
2934       Объявляет — const FMaterial& Material = ProxyLODInfo.Sections[SectionIndex].Material->GetRenderProxy()->GetIncompleteMaterialWithFallback(FeatureLevel);
2935       Если (Material.IsDitheredLODTransition())
2937         Записывает в bUseDithered значение true
2938         Выходит из ближайшего цикла или switch — break;
2944   Объявляет — FCachedSystemScalabilityCVars CachedSystemScalabilityCVars = GetCachedScalabilityCVars();
2945   Объявляет — const float LODScale = CachedSystemScalabilityCVars.StaticMeshLODDistanceScale * GetLodScreenSizeScale();
2947   Если (bUseDithered)
2949     Цикл — for (int32 Sample = 0; Sample < 2; Sample++)
2951       Вызывает Result.SetLODSample(ComputeTemporalStaticMeshLOD(RenderData, ProxyBounds.Origin, ProxyBounds.SphereRadius, *View, ClampedMinLOD, LODScale, Sample), Sample)
2954   Иначе
2956     Вызывает Result.SetLOD(ComputeStaticMeshLOD(RenderData, ProxyBounds.Origin, ProxyBounds.SphereRadius, *View, ClampedMinLOD, LODScale))
```

<a id="sym-1354350"></a>

## UStaticMeshComponent::ShouldCreateNaniteProxy

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2968 · function

```
bool UStaticMeshComponent::ShouldCreateNaniteProxy(Nanite::FMaterialAudit * OutNaniteMaterials) const
```

Возвращает результат Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy с аргументами *this, OutNaniteMaterials. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2968–2971

```
2970 Возвращает Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy(*this, OutNaniteMaterials)
```

<a id="sym-1354351"></a>

## UStaticMeshComponent::CreateStaticMeshSceneProxy

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2973 · function

```
FPrimitiveSceneProxy * UStaticMeshComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 2973–2990

```
2977 Вызывает LLM_SCOPE(ELLMTag::StaticMesh)
2979 Если (bCreateNanite)
2981   Возвращает ::new Nanite::FSceneProxy(NaniteMaterials, this)
2984 Объявляет — auto* Proxy = ::new FStaticMeshSceneProxy(this, false);
2985 Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
2986   Вызывает SendRenderDebugPhysics(Proxy)
2989 Возвращает Proxy
```

<a id="sym-1354352"></a>

## UStaticMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2992 · function

```
FPrimitiveSceneProxy * UStaticMeshComponent::CreateSceneProxy()
```

Возвращает результат FStaticMeshComponentHelper::CreateSceneProxy с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2992–2995

```
2994 Возвращает FStaticMeshComponentHelper::CreateSceneProxy(*this)
```

<a id="sym-1354353"></a>

## UStaticMeshComponent::ShouldRecreateProxyOnUpdateTransform

Source/Runtime/Engine/Private/StaticMeshSceneProxy.cpp, строка 2997 · function

```
bool UStaticMeshComponent::ShouldRecreateProxyOnUpdateTransform() const
```

AST · строки 2997–3000

```
2999 Возвращает (Mobility != EComponentMobility::Movable)
```

<a id="sym-1354354"></a>

## FStaticMeshSceneProxyDesc::FStaticMeshSceneProxyDesc

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 10 · function

```
FStaticMeshSceneProxyDesc::FStaticMeshSceneProxyDesc()
```

AST · строки 10–35

```
12 Записывает в CastShadow значение true
13 Записывает в bUseAsOccluder значение true
16 Записывает в bReverseCulling значение false
17 Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
18   Записывает в bDrawMeshCollisionIfComplex значение false
19   Записывает в bDrawMeshCollisionIfSimple значение false
21 Записывает в bEvaluateWorldPositionOffset значение true
22 Записывает в bOverrideMinLOD значение false
24 Записывает в bCastDistanceFieldIndirectShadow значение false
25 Записывает в bOverrideDistanceFieldSelfShadowBias значение false
26 Записывает в bEvaluateWorldPositionOffsetInRayTracing значение false
27 Записывает в bSortTriangles значение false
29 Записывает в bDisplayNaniteFallbackMesh значение false
30 Записывает в bDisallowNanite значение false
31 Записывает в bForceDisableNanite значение false
32 Записывает в bForceNaniteForMasked значение false
34 Записывает в bUseProvidedMaterialRelevance значение false
```

<a id="sym-1354355"></a>

## FStaticMeshSceneProxyDesc::FStaticMeshSceneProxyDesc

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 37 · function

```
FStaticMeshSceneProxyDesc::FStaticMeshSceneProxyDesc(const UStaticMeshComponent * InComponent)
```

AST · строки 37–41

```
38 Инициализирует — : FStaticMeshSceneProxyDesc()
40 Вызывает InitializeFromStaticMeshComponent(InComponent)
```

<a id="sym-1354356"></a>

## FStaticMeshSceneProxyDesc::~FStaticMeshSceneProxyDesc

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 43 · prototype

```
FStaticMeshSceneProxyDesc::~FStaticMeshSceneProxyDesc()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1354357"></a>

## FStaticMeshSceneProxyDesc::InitializeFromStaticMeshComponent

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 45 · function

```
void FStaticMeshSceneProxyDesc::InitializeFromStaticMeshComponent(const UStaticMeshComponent * InComponent)
```

AST · строки 45–114

```
47 Вызывает InitializeFromPrimitiveComponent(InComponent)
49 Записывает в StaticMesh значение InComponent->GetStaticMesh()
50 Записывает в OverrideMaterials значение const_cast<UStaticMeshComponent*>(InComponent)->OverrideMaterials
51 Записывает в OverlayMaterial значение InComponent->GetOverlayMaterial()
52 Записывает в OverlayMaterialMaxDrawDistance значение InComponent->GetOverlayMaterialMaxDrawDistance()
53 Вызывает InComponent->GetMaterialSlotsOverlayMaterial(MaterialSlotsOverlayMaterial)
55 Записывает в ForcedLodModel значение InComponent->ForcedLodModel
56 Записывает в MinLOD значение InComponent->MinLOD
57 Записывает в WorldPositionOffsetDisableDistance значение InComponent->WorldPositionOffsetDisableDistance
58 Записывает в NanitePixelProgrammableDistance значение InComponent->NanitePixelProgrammableDistance
59 Записывает в bReverseCulling значение InComponent->bReverseCulling
60 Записывает в bEvaluateWorldPositionOffset значение InComponent->bEvaluateWorldPositionOffset
61 Записывает в bOverrideMinLOD значение InComponent->bOverrideMinLOD
62 Записывает в bCastDistanceFieldIndirectShadow значение InComponent->bCastDistanceFieldIndirectShadow
63 Записывает в bOverrideDistanceFieldSelfShadowBias значение InComponent->bOverrideDistanceFieldSelfShadowBias
64 Записывает в bEvaluateWorldPositionOffsetInRayTracing значение InComponent->bEvaluateWorldPositionOffsetInRayTracing
65 Записывает в bSortTriangles значение InComponent->bSortTriangles
66 Ветка препроцессора — #if WITH_EDITOR
67   Записывает в bDisplayNaniteFallbackMesh значение InComponent->bDisplayNaniteFallbackMesh
69 Записывает в bDisallowNanite значение InComponent->bDisallowNanite
70 Записывает в bForceDisableNanite значение InComponent->bForceDisableNanite
71 Записывает в bForceNaniteForMasked значение InComponent->bForceNaniteForMasked
72 Записывает в DistanceFieldSelfShadowBias значение InComponent->DistanceFieldSelfShadowBias
73 Записывает в DistanceFieldIndirectShadowMinVisibility значение InComponent->DistanceFieldIndirectShadowMinVisibility
74 Записывает в StaticLightMapResolution значение InComponent->GetStaticLightMapResolution()
75 Записывает в LightmapType значение InComponent->GetLightmapType()
77 Ветка препроцессора — #if WITH_EDITORONLY_DATA
78   Записывает в StreamingDistanceMultiplier значение InComponent->StreamingDistanceMultiplier
79   Записывает в MaterialStreamingRelativeBoxes значение const_cast<UStaticMeshComponent*>(InComponent)->MaterialStreamingRelativeBoxes
80   Записывает в SectionIndexPreview значение InComponent->SectionIndexPreview
81   Записывает в MaterialIndexPreview значение InComponent->MaterialIndexPreview
82   Записывает в SelectedEditorMaterial значение InComponent->SelectedEditorMaterial
83   Записывает в SelectedEditorSection значение InComponent->SelectedEditorSection
85   Записывает в TextureStreamingTransformScale значение InComponent->GetTextureStreamingTransformScale()
88 Записывает в NaniteResources значение InComponent->GetNaniteResources()
89 Записывает в BodySetup значение const_cast<UStaticMeshComponent*>(InComponent)->GetBodySetup()
91 Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
92   Объявляет — const bool bHasCollisionState = BodySetup && !BodySetup->bNeverNeedsCookedCollisionData;
93   Записывает в bDrawMeshCollisionIfComplex значение InComponent->bDrawMeshCollisionIfComplex && bHasCollisionState
94   Записывает в bDrawMeshCollisionIfSimple значение InComponent->bDrawMeshCollisionIfSimple && bHasCollisionState
97 Записывает в LODData значение const_cast<UStaticMeshComponent*>(InComponent)->LODData
99 Записывает в WireframeColor значение InComponent->GetWireframeColor()
100 Записывает в LODParentPrimitive значение InComponent->GetLODParentPrimitive()
102 Если (GetScene())
104   Вызывает SetMaterialRelevance(InComponent->GetMaterialRelevance(GetScene()->GetShaderPlatform()))
106 Вызывает SetCollisionResponseToChannels(InComponent->GetCollisionResponseToChannels())
108 Записывает в MeshPaintTexture значение InComponent->MeshPaintTextureOverride ? InComponent->MeshPaintTextureOverride.Get() : InComponent->GetMeshPaintTexture()
109 Записывает в MeshPaintTextureCoordinateIndex значение InComponent->GetMeshPaintTextureCoordinateIndex()
111 Записывает в MaterialCacheTextures значение InComponent->MaterialCacheTextures
112 Записывает в MaterialCacheUVRegion значение InComponent->MaterialCacheUVRegion
113 Записывает в MaterialCacheTextureCoordinateIndex значение InComponent->MaterialCacheUVCoordinateIndex
```

<a id="sym-1354358"></a>

## FStaticMeshSceneProxyDesc::GetUsedMaterials

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 116 · function

```
void FStaticMeshSceneProxyDesc::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

Передаёт управление FStaticMeshComponentHelper::GetUsedMaterials с аргументами *this, OutMaterials, bGetDebugMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает FStaticMeshComponentHelper::GetUsedMaterials(*this, OutMaterials, bGetDebugMaterials)
```

<a id="sym-1354359"></a>

## FStaticMeshSceneProxyDesc::GetMaterial

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 121 · function

```
UMaterialInterface * FStaticMeshSceneProxyDesc::GetMaterial(int32 MaterialIndex,bool bDoingNaniteMaterialAudit,bool bIgnoreNaniteOverrideMaterials) const
```

Возвращает результат FStaticMeshComponentHelper::GetMaterial с аргументами *this, MaterialIndex, bDoingNaniteMaterialAudit, bIgnoreNaniteOverrideMaterials. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FStaticMeshComponentHelper::GetMaterial(*this, MaterialIndex, bDoingNaniteMaterialAudit, bIgnoreNaniteOverrideMaterials)
```

<a id="sym-1354360"></a>

## FStaticMeshSceneProxyDesc::GetNumMaterials

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 126 · function

```
int32 FStaticMeshSceneProxyDesc::GetNumMaterials() const
```

AST · строки 126–129

```
128 Возвращает GetStaticMesh() ? GetStaticMesh()->GetStaticMaterials().Num() : 0
```

<a id="sym-1354361"></a>

## FStaticMeshSceneProxyDesc::ShouldCreateMaterialCacheProxy

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 131 · function

```
bool FStaticMeshSceneProxyDesc::ShouldCreateMaterialCacheProxy() const
```

AST · строки 131–134

```
133 Возвращает !MaterialCacheTextures.IsEmpty()
```

<a id="sym-1354362"></a>

## FStaticMeshSceneProxyDesc::GetUStaticMeshComponent

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 136 · function

```
const UStaticMeshComponent * FStaticMeshSceneProxyDesc::GetUStaticMeshComponent() const
```

AST · строки 136–139

```
138 Возвращает Cast<UStaticMeshComponent>(Component)
```

<a id="sym-1354363"></a>

## FStaticMeshSceneProxyDesc::GetMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 141 · function

```
void FStaticMeshSceneProxyDesc::GetMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotsOverlayMaterial) const
```

Выполняет присваивание OutMaterialSlotsOverlayMaterial из MaterialSlotsOverlayMaterial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в OutMaterialSlotsOverlayMaterial значение MaterialSlotsOverlayMaterial
```

<a id="sym-1354364"></a>

## FStaticMeshSceneProxyDesc::SetMaterialRelevance

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 146 · function

```
void FStaticMeshSceneProxyDesc::SetMaterialRelevance(const FMaterialRelevance & InRelevance)
```

AST · строки 146–150

```
148 Записывает в MaterialRelevance значение InRelevance
149 Записывает в bUseProvidedMaterialRelevance значение true
```

<a id="sym-1354365"></a>

## FStaticMeshSceneProxyDesc::GetMaterialRelevance

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 152 · function

```
FMaterialRelevance FStaticMeshSceneProxyDesc::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

AST · строки 152–160

```
154 Если (bUseProvidedMaterialRelevance)
156   Возвращает MaterialRelevance
159 Возвращает FMeshComponentHelper::GetMaterialRelevance(*this, InShaderPlatform)
```

<a id="sym-1354366"></a>

## FStaticMeshSceneProxyDesc::GetMaterialRelevance

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 163 · function

```
FMaterialRelevance FStaticMeshSceneProxyDesc::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 163–166

```
165 Возвращает GetMaterialRelevance(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1354367"></a>

## FStaticMeshSceneProxyDesc::GetMeshPaintTextureResource

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 168 · function

```
FTextureResource * FStaticMeshSceneProxyDesc::GetMeshPaintTextureResource() const
```

AST · строки 168–182

```
173 Если (CachedMeshPaintTextureResource)
175   Возвращает CachedMeshPaintTextureResource
177 Если (MeshPaintTexture && MeshPaintTexture->IsCurrentlyVirtualTextured())
179   Возвращает MeshPaintTexture->GetResource()
181 Возвращает nullptr
```

<a id="sym-1354368"></a>

## FStaticMeshSceneProxyDesc::GetBodySetup

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 184 · function

```
UBodySetup * FStaticMeshSceneProxyDesc::GetBodySetup() const
```

AST · строки 184–197

```
186 Если (BodySetup)
188   Возвращает BodySetup
191 Если (GetStaticMesh())
193   Возвращает GetStaticMesh()->GetBodySetup()
196 Возвращает nullptr
```

<a id="sym-1354369"></a>

## FStaticMeshSceneProxyDesc::HasValidNaniteData

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 199 · function

```
bool FStaticMeshSceneProxyDesc::HasValidNaniteData() const
```

Возвращает результат Nanite::FNaniteResourcesHelper::HasValidNaniteData с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает Nanite::FNaniteResourcesHelper::HasValidNaniteData(*this)
```

<a id="sym-1354370"></a>

## FStaticMeshSceneProxyDesc::ShouldCreateNaniteProxy

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 204 · function

```
bool FStaticMeshSceneProxyDesc::ShouldCreateNaniteProxy(Nanite::FMaterialAudit * OutNaniteMaterials) const
```

Возвращает результат Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy с аргументами *this, OutNaniteMaterials. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy(*this, OutNaniteMaterials)
```

<a id="sym-1354371"></a>

## FStaticMeshSceneProxyDesc::UseNaniteOverrideMaterials

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 209 · function

```
bool FStaticMeshSceneProxyDesc::UseNaniteOverrideMaterials(bool bDoingMaterialAudit) const
```

Возвращает результат Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials с аргументами *this, bDoingMaterialAudit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials(*this, bDoingMaterialAudit)
```

<a id="sym-1354372"></a>

## FStaticMeshSceneProxyDesc::GetNaniteAuditMaterial

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 214 · function

```
UMaterialInterface * FStaticMeshSceneProxyDesc::GetNaniteAuditMaterial(int32 MaterialIndex) const
```

Возвращает результат GetMaterial с аргументами MaterialIndex, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает GetMaterial(MaterialIndex, true)
```

<a id="sym-1354373"></a>

## FStaticMeshSceneProxyDesc::SetCollisionResponseToChannels

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 219 · function

```
void FStaticMeshSceneProxyDesc::SetCollisionResponseToChannels(const FCollisionResponseContainer & InContainer)
```

AST · строки 219–225

```
221 Если (&InContainer != &FCollisionResponseContainer::GetDefaultResponseContainer())
223   Записывает в CollisionResponseContainer значение InContainer
```

<a id="sym-1354374"></a>

## FStaticMeshSceneProxyDesc::GetCollisionResponseToChannels

Source/Runtime/Engine/Private/StaticMeshSceneProxyDesc.cpp, строка 227 · function

```
const FCollisionResponseContainer & FStaticMeshSceneProxyDesc::GetCollisionResponseToChannels() const
```

Границы Ctags · строки 227–235

```
229 Если (CollisionResponseContainer.IsSet())
231   Возвращает *CollisionResponseContainer
234 Возвращает FCollisionResponseContainer::GetDefaultResponseContainer()
```

<a id="sym-1354375"></a>

## UStaticMeshDescriptionBulkData::UStaticMeshDescriptionBulkData

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 20 · function

```
UStaticMeshDescriptionBulkData::UStaticMeshDescriptionBulkData()
```

AST · строки 20–26

```
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Объявляет — const bool bTransient = true;
24   Записывает в PreallocatedMeshDescription значение CreateDefaultSubobject<UStaticMeshDescription>(TEXT("MeshDescription"), bTransient)
```

<a id="sym-1354376"></a>

## FStaticMeshSourceModel::FStaticMeshSourceModel

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 29 · function

```
FStaticMeshSourceModel::FStaticMeshSourceModel()
```

AST · строки 29–43

```
31 Ветка препроцессора — #if WITH_EDITOR
32   Записывает в RawMeshBulkData значение new FRawMeshBulkData()
34 Записывает в LODDistance_DEPRECATED значение 0.0f
35 Записывает в ScreenSize.Default значение 0.0f
36 Ветка препроцессора — #if WITH_EDITORONLY_DATA
37   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS StaticMeshOwner = nullptr;
39   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bImportWithBaseMesh = false;
41   Записывает в StaticMeshDescriptionBulkData значение nullptr
```

<a id="sym-1354377"></a>

## FStaticMeshSourceModel::~FStaticMeshSourceModel

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 45 · function

```
FStaticMeshSourceModel::~FStaticMeshSourceModel()
```

AST · строки 45–53

```
47 Ветка препроцессора — #if WITH_EDITOR
48   Если (RawMeshBulkData)
50     Операция — delete RawMeshBulkData
```

<a id="sym-1354378"></a>

## FStaticMeshSourceModel::FStaticMeshSourceModel

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 55 · function

```
FStaticMeshSourceModel::FStaticMeshSourceModel(FStaticMeshSourceModel && Other)
```

AST · строки 55–58

```
57 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1354379"></a>

## FStaticMeshSourceModel::operator =

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 60 · function

```
FStaticMeshSourceModel & FStaticMeshSourceModel::operator =(FStaticMeshSourceModel && Other)
```

Границы Ctags · строки 60–105

```
62 Если (this == &Other)
64   Возвращает *this
67 Ветка препроцессора — #if WITH_EDITOR
68   Записывает в RawMeshBulkData значение Other.RawMeshBulkData
69   Записывает в Other.RawMeshBulkData значение nullptr
72 Ветка препроцессора — #if WITH_EDITORONLY_DATA
74   Объявляет — FCriticalSection* First;
75   Объявляет — FCriticalSection* Second;
77   Если (this < &Other)
79     Записывает в First значение &StaticMeshDescriptionBulkDataCS
80     Записывает в Second значение &Other.StaticMeshDescriptionBulkDataCS
82   Иначе
84     Записывает в First значение &Other.StaticMeshDescriptionBulkDataCS
85     Записывает в Second значение &StaticMeshDescriptionBulkDataCS
88   Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(First);
89   Объявляет — FScopeLock OtherStaticMeshDescriptionBulkDataLock(Second);
91   Записывает в StaticMeshDescriptionBulkData значение Other.StaticMeshDescriptionBulkData
92   Записывает в Other.StaticMeshDescriptionBulkData значение nullptr
95   Записывает в bImportWithBaseMesh значение Other.bImportWithBaseMesh
98 Записывает в BuildSettings значение MoveTemp(Other.BuildSettings)
99 Записывает в ReductionSettings значение MoveTemp(Other.ReductionSettings)
100 Записывает в LODDistance_DEPRECATED значение Other.LODDistance_DEPRECATED
101 Записывает в ScreenSize значение MoveTemp(Other.ScreenSize)
102 Записывает в SourceImportFilename значение MoveTemp(Other.SourceImportFilename)
104 Возвращает *this
```

<a id="sym-1354380"></a>

## FStaticMeshSourceModel::CreateSubObjects

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 108 · function

```
void FStaticMeshSourceModel::CreateSubObjects(UStaticMesh * InOwner)
```

AST · строки 108–126

```
110 Ветка препроцессора — #if WITH_EDITORONLY_DATA
111   Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
113   Если (StaticMeshDescriptionBulkData == nullptr)
117     Объявляет — FGCScopeGuard Guard;
118     Записывает в StaticMeshDescriptionBulkData значение NewObject<UStaticMeshDescriptionBulkData>(InOwner, NAME_None, RF_Transactional)
121     Вызывает StaticMeshDescriptionBulkData->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
124   Вызывает check(StaticMeshDescriptionBulkData->GetMeshDescription() == nullptr)
```

<a id="sym-1354381"></a>

## FStaticMeshSourceModel::IsRawMeshEmpty

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 130 · function

```
bool FStaticMeshSourceModel::IsRawMeshEmpty() const
```

AST · строки 130–140

```
132 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
136 Вызывает check(RawMeshBulkData->IsEmpty())
137 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
139 Возвращает !StaticMeshDescriptionBulkData->IsBulkDataValid() && !StaticMeshDescriptionBulkData->HasCachedMeshDescription()
```

<a id="sym-1354382"></a>

## FStaticMeshSourceModel::LoadRawMesh

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 142 · function

```
void FStaticMeshSourceModel::LoadRawMesh(FRawMesh & OutRawMesh) const
```

AST · строки 142–161

```
144 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
146 Вызывает check(RawMeshBulkData->IsEmpty())
147 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
149 Объявляет — FStaticMeshSourceModel* MutableThis = const_cast<FStaticMeshSourceModel*>(this);
150 Если (FMeshDescription* CachedMeshDescription = MutableThis->GetOrCacheMeshDescription())
152   Объявляет — TMap<FName, int32> MaterialMap;
153   Объявляет — UStaticMesh* StaticMesh = GetStaticMeshOwner();
154   Вызывает check(StaticMesh != nullptr)
155   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < StaticMesh->GetStaticMaterials().Num(); ++MaterialIndex)
157     Вызывает MaterialMap.Add(StaticMesh->GetStaticMaterials()[MaterialIndex].ImportedMaterialSlotName, MaterialIndex)
159   Вызывает FStaticMeshOperations::ConvertToRawMesh(*CachedMeshDescription, OutRawMesh, MaterialMap)
```

<a id="sym-1354383"></a>

## FStaticMeshSourceModel::SaveRawMesh

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 163 · function

```
void FStaticMeshSourceModel::SaveRawMesh(FRawMesh & InRawMesh,bool)
```

AST · строки 163–186

```
165 Если (!InRawMesh.IsValid())
167   Завершает вызов без значения
170 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshSourceModel::SaveRawMesh)
172 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
174 Вызывает check(RawMeshBulkData->IsEmpty())
175 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
177 Объявляет — UMeshDescriptionBase* MeshDescriptionBase = StaticMeshDescriptionBulkData->CreateMeshDescription();
179 Объявляет — TMap<int32, FName> MaterialMap;
180 Вызывает FillMaterialName(MaterialMap)
181 Вызывает FStaticMeshOperations::ConvertFromRawMesh(InRawMesh, MeshDescriptionBase->GetMeshDescription(), MaterialMap)
184 Объявляет — const bool bUseHashAsGuid = false;
185 Вызывает StaticMeshDescriptionBulkData->CommitMeshDescription(bUseHashAsGuid)
```

<a id="sym-1354384"></a>

## FStaticMeshSourceModel::GetStaticMeshOwner

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 189 · function

```
UStaticMesh * FStaticMeshSourceModel::GetStaticMeshOwner() const
```

AST · строки 189–193

```
191 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
192 Возвращает Cast<UStaticMesh>(StaticMeshDescriptionBulkData->GetOuter())
```

<a id="sym-1354385"></a>

## FStaticMeshSourceModel::IsSourceModelInitialized

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 195 · function

```
bool FStaticMeshSourceModel::IsSourceModelInitialized() const
```

AST · строки 195–209

```
197 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
199 Если (StaticMeshDescriptionBulkData == nullptr)
201   Возвращает false
203 Если (StaticMeshDescriptionBulkData->IsBulkDataValid() == false)
205   Возвращает false
208 Возвращает true
```

<a id="sym-1354386"></a>

## FStaticMeshSourceModel::LoadMeshDescription

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 212 · function

```
bool FStaticMeshSourceModel::LoadMeshDescription(FMeshDescription & OutMeshDescription) const
```

AST · строки 212–236

```
214 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshSourceModel::LoadMeshDescription)
216 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
218 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
221 Записывает в OutMeshDescription значение FMeshDescription()
224 Если (StaticMeshDescriptionBulkData->IsBulkDataValid())
227   Вызывает StaticMeshDescriptionBulkData->GetBulkData().LoadMeshDescription(OutMeshDescription)
228   Возвращает !OutMeshDescription.IsEmpty()
232 Вызывает check(RawMeshBulkData->IsEmpty())
235 Возвращает false
```

<a id="sym-1354387"></a>

## FStaticMeshSourceModel::CloneMeshDescription

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 239 · function

```
bool FStaticMeshSourceModel::CloneMeshDescription(FMeshDescription & OutMeshDescription) const
```

AST · строки 239–253

```
241 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshSourceModel::CloneMeshDescription)
243 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
245 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
246 Если (StaticMeshDescriptionBulkData->HasCachedMeshDescription())
248   Записывает в OutMeshDescription значение StaticMeshDescriptionBulkData->GetMeshDescription()->GetMeshDescription()
249   Возвращает true
252 Возвращает LoadMeshDescription(OutMeshDescription)
```

<a id="sym-1354388"></a>

## FStaticMeshSourceModel::GetOrCacheMeshDescription

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 256 · function

```
FMeshDescription * FStaticMeshSourceModel::GetOrCacheMeshDescription()
```

AST · строки 256–282

```
258 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshSourceModel::GetMeshDescription)
260 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
262 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
264 Если (!StaticMeshDescriptionBulkData->HasCachedMeshDescription())
266   Объявляет — FMeshDescription MeshDescription;
267   Если (LoadMeshDescription(MeshDescription))
269     Объявляет — UMeshDescriptionBase* MeshDescriptionBase = StaticMeshDescriptionBulkData->CreateMeshDescription();
270     Вызывает MeshDescriptionBase->SetMeshDescription(MoveTemp(MeshDescription))
274 Если (StaticMeshDescriptionBulkData->HasCachedMeshDescription())
276   Возвращает &StaticMeshDescriptionBulkData->GetMeshDescription()->GetMeshDescription()
278 Иначе
280   Возвращает nullptr
```

<a id="sym-1354389"></a>

## FStaticMeshSourceModel::GetCachedMeshDescription

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 285 · function

```
FMeshDescription * FStaticMeshSourceModel::GetCachedMeshDescription() const
```

AST · строки 285–296

```
287 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
289 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
290 Если (StaticMeshDescriptionBulkData->HasCachedMeshDescription())
292   Возвращает &StaticMeshDescriptionBulkData->GetMeshDescription()->GetMeshDescription()
295 Возвращает nullptr
```

<a id="sym-1354390"></a>

## FStaticMeshSourceModel::GetCachedStaticMeshDescription

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 299 · function

```
UStaticMeshDescription * FStaticMeshSourceModel::GetCachedStaticMeshDescription() const
```

AST · строки 299–305

```
301 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
303 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
304 Возвращает Cast<UStaticMeshDescription>(StaticMeshDescriptionBulkData->GetMeshDescription())
```

<a id="sym-1354391"></a>

## FStaticMeshSourceModel::GetMeshDescriptionBulkData

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 308 · function

```
FMeshDescriptionBulkData * FStaticMeshSourceModel::GetMeshDescriptionBulkData() const
```

AST · строки 308–317

```
310 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
311 Если (!StaticMeshDescriptionBulkData)
313   Возвращает nullptr
316 Возвращает &StaticMeshDescriptionBulkData->GetBulkData()
```

<a id="sym-1354392"></a>

## FStaticMeshSourceModel::IsMeshDescriptionValid

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 320 · function

```
bool FStaticMeshSourceModel::IsMeshDescriptionValid() const
```

AST · строки 320–329

```
322 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
326 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
327 Вызывает check(RawMeshBulkData->IsEmpty())
328 Возвращает StaticMeshDescriptionBulkData->HasCachedMeshDescription() || StaticMeshDescriptionBulkData->IsBulkDataValid()
```

<a id="sym-1354393"></a>

## FStaticMeshSourceModel::CreateMeshDescription

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 332 · function

```
FMeshDescription * FStaticMeshSourceModel::CreateMeshDescription()
```

AST · строки 332–337

```
334 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
335 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
336 Возвращает &StaticMeshDescriptionBulkData->CreateMeshDescription()->GetMeshDescription()
```

<a id="sym-1354394"></a>

## FStaticMeshSourceModel::CommitMeshDescription

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 340 · function

```
void FStaticMeshSourceModel::CommitMeshDescription(bool bUseHashAsGuid)
```

AST · строки 340–371

```
342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshSourceModel::CommitMeshDescription)
344 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
346 Вызывает check(RawMeshBulkData->IsEmpty())
351 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
354 Записывает в CacheMeshDescriptionTrianglesCount значение MAX_uint32
355 Записывает в CacheMeshDescriptionVerticesCount значение MAX_uint32
356 Если (StaticMeshDescriptionBulkData->HasCachedMeshDescription())
359   Вызывает StaticMeshDescriptionBulkData->CommitMeshDescription(bUseHashAsGuid)
361   Если (FMeshDescription* MeshDescription = GetCachedMeshDescription())
363     Записывает в CacheMeshDescriptionTrianglesCount значение static_cast<uint32>(MeshDescription->Triangles().Num())
364     Записывает в CacheMeshDescriptionVerticesCount значение static_cast<uint32>(FStaticMeshOperations::GetUniqueVertexCount(*MeshDescription))
367 Иначе
369   Вызывает StaticMeshDescriptionBulkData->Empty()
```

<a id="sym-1354395"></a>

## FStaticMeshSourceModel::ClearMeshDescription

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 373 · function

```
void FStaticMeshSourceModel::ClearMeshDescription()
```

AST · строки 373–381

```
375 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMesh::ClearMeshDescription)
377 Объявляет — FScopeLock StaticMeshDescriptionBulkDataLock(&StaticMeshDescriptionBulkDataCS);
379 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
380 Вызывает StaticMeshDescriptionBulkData->RemoveMeshDescription()
```

<a id="sym-1354396"></a>

## FStaticMeshSourceModel::ResetReductionSetting

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 383 · function

```
void FStaticMeshSourceModel::ResetReductionSetting()
```

AST · строки 383–390

```
385 Записывает в ReductionSettings.MaxDeviation значение 0.0f
386 Записывает в ReductionSettings.PercentTriangles значение 1.f
387 Записывает в ReductionSettings.MaxNumOfTriangles значение MAX_uint32
388 Записывает в ReductionSettings.PercentVertices значение 1.f
389 Записывает в ReductionSettings.MaxNumOfVerts значение MAX_uint32
```

<a id="sym-1354397"></a>

## FStaticMeshSourceModel::SerializeBulkData

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 392 · function

```
void FStaticMeshSourceModel::SerializeBulkData(FArchive & Ar,UObject * Owner)
```

AST · строки 392–431

```
395 Если (Ar.IsLoading())
398   Если (StaticMeshDescriptionBulkData == nullptr)
401     Вызывает ensure(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
402     Записывает в StaticMeshDescriptionBulkData значение NewObject<UStaticMeshDescriptionBulkData>(Owner, NAME_None, RF_Transactional)
406 Если (Ar.IsLoading() && Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::StaticMeshDeprecatedRawMesh)
410   Вызывает check(RawMeshBulkData != NULL)
411   Вызывает RawMeshBulkData->Serialize(Ar, Owner)
413 Иначе
415   Если (Ar.IsLoading())
417     Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::SerializeMeshDescriptionBase)
420       Объявляет — bool bIsValid;
421       Операция — Ar << bIsValid
423       Если (bIsValid)
425         Вызывает StaticMeshDescriptionBulkData->GetBulkData().Serialize(Ar, Owner)
```

<a id="sym-1354398"></a>

## FStaticMeshSourceModel::FillMaterialName

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 434 · function

```
void FStaticMeshSourceModel::FillMaterialName(TMap<int32,FName> & OutMaterialMap) const
```

AST · строки 434–454

```
436 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
438 Объявляет — UStaticMesh* StaticMesh = GetStaticMeshOwner();
439 Вызывает check(StaticMesh != nullptr)
441 Объявляет — const TArray<FStaticMaterial>& StaticMaterials = StaticMesh->GetStaticMaterials();
443 Вызывает OutMaterialMap.Empty(StaticMaterials.Num())
445 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < StaticMaterials.Num(); ++MaterialIndex)
447   Объявляет — FName MaterialName = StaticMaterials[MaterialIndex].ImportedMaterialSlotName;
448   Если (MaterialName == NAME_None)
450     Записывает в MaterialName значение *(TEXT("MaterialSlot_") + FString::FromInt(MaterialIndex))
452   Вызывает OutMaterialMap.Add(MaterialIndex, MaterialName)
```

<a id="sym-1354399"></a>

## GetMeshDataKey

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 462 · function

```
bool GetMeshDataKey(FString & OutKey,const FRawMeshBulkData * RawMeshBulkData,int LodIndex)
```

AST · строки 462–488

```
464 Вызывает OutKey.Empty()
466 Объявляет — FSHA1 Sha;
468 Вызывает check(!RawMeshBulkData->IsEmpty())
469 Объявляет — FString LodIndexString = FString::Printf(TEXT("%d_"), LodIndex);
470 Обновляет LodIndexString операцией += с RawMeshBulkData->GetIdString()
472 Объявляет — const TArray<TCHAR, FString::AllocatorType>& LodIndexArray = LodIndexString.GetCharArray();
473 Вызывает Sha.Update((uint8*)LodIndexArray.GetData(), LodIndexArray.Num() * LodIndexArray.GetTypeSize())
474 Вызывает Sha.Final()
477 Объявляет — uint32 Hash[5];
478 Вызывает Sha.GetHash((uint8*)Hash)
479 Объявляет — FGuid Guid = FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3]);
480 Объявляет — FString MeshLodData = Guid.ToString(EGuidFormats::Digits);
482 Записывает в OutKey значение FDerivedDataCacheInterface::BuildCacheKey( TEXT("MESHDATAKEY_STATICMESH"), MESHDATAKEY_STATICMESH_DERIVEDDATA_VER, *MeshLodData )
487 Возвращает true
```

<a id="sym-1354400"></a>

## StaticMeshConvertStats::__anone0b51f580102

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 496 · function

```
StaticMeshConvertStats::__anone0b51f580102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 496–498

```
495 Захват лямбды — []
497 Вызывает UsageStats.LogStats(AddStat, TEXT("StaticMeshConvert.Usage"), TEXT(""))
```

<a id="sym-1354401"></a>

## FStaticMeshSourceModel::ConvertRawMesh

Source/Runtime/Engine/Private/StaticMeshSourceData.cpp, строка 503 · function

```
void FStaticMeshSourceModel::ConvertRawMesh(int32 LodIndex)
```

AST с фрагментами · строки 503–559

```
505 Вызывает check(StaticMeshDescriptionBulkData != nullptr)
506 Объявляет — UStaticMesh* StaticMesh = GetStaticMeshOwner();
507 Вызывает check(StaticMesh != nullptr)
509 Если (!RawMeshBulkData->IsEmpty() && !StaticMeshDescriptionBulkData->IsBulkDataValid())
511   Объявляет — FString MeshDataKey;
512   Если (GetMeshDataKey(MeshDataKey, RawMeshBulkData, LodIndex))
514     Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = StaticMeshConvertStats::UsageStats.TimeSyncWork())
514     Операция — ;
516     Объявляет — TArray<uint8> DerivedData;
518     Если (GetDerivedDataCacheRef().GetSynchronous(*MeshDataKey, DerivedData, StaticMesh->GetPathName()))
520       Вызывает COOK_STAT(Timer.AddHit(DerivedData.Num()))
523       Объявляет — const bool bIsPersistent = true;
524       Объявляет — FMemoryReader Ar(DerivedData, bIsPersistent);
525       Вызывает StaticMeshDescriptionBulkData->GetBulkData().Serialize(Ar, StaticMesh)
527       Вызывает check(GetCachedMeshDescription() == nullptr)
529     Иначе
533       Объявляет — FRawMesh TempRawMesh;
534       Вызывает RawMeshBulkData->LoadRawMesh(TempRawMesh)
537       Объявляет — FMeshDescription* MeshDescription = CreateMeshDescription();
540       Объявляет — TMap<int32, FName> MaterialMap;
541       Вызывает FillMaterialName(MaterialMap)
542       Вызывает FStaticMeshOperations::ConvertFromRawMesh(TempRawMesh, *MeshDescription, MaterialMap)
545       Вызывает StaticMeshDescriptionBulkData->GetBulkData().SaveMeshDescription(*MeshDescription)
548       Объявляет — const bool bIsPersistent = true;
549       Объявляет — FMemoryWriter Ar(DerivedData, bIsPersistent);
550       Вызывает StaticMeshDescriptionBulkData->GetBulkData().Serialize(Ar, StaticMesh)
551       Вызывает GetDerivedDataCacheRef().Put(*MeshDataKey, DerivedData, StaticMesh->GetPathName())
552       Вызывает COOK_STAT(Timer.AddMiss(DerivedData.Num()))
557   Вызывает RawMeshBulkData->Empty()
```

<a id="sym-1354402"></a>

## FStatFont::FStatFont

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 50 · function

```
FStatFont::FStatFont(const int32 InMaxDisplayedChars,const int32 InFontHeight,const int32 InFontHeightOffsets)
```

AST · строки 50–54

```
50 Инициализирует — : MaxDisplayedChars( InMaxDisplayedChars ), FontHeight( InFontHeight ), FontHeightOffset( InFontHeightOffsets )
54 Пустое тело функции.
```

<a id="sym-1354403"></a>

## LexFromString

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 74 · function

```
void LexFromString(EStatFontTypes & OutValue,const TCHAR * Buffer)
```

AST · строки 74–82

```
76 Записывает в OutValue значение EStatFontTypes::Small
78 Если ( FCString::Stricmp( Buffer, TEXT( "Tiny" ) ) == 0 )
80   Записывает в OutValue значение EStatFontTypes::Tiny
```

<a id="sym-1354404"></a>

## FStatRenderGlobals::FStatRenderGlobals

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 135 · function

```
FStatRenderGlobals::FStatRenderGlobals()
```

AST · строки 135–140

```
137 Записывает в BackgroundColors[0] значение FLinearColor(0.05f, 0.05f, 0.05f, 0.92f)
138 Записывает в BackgroundColors[1] значение FLinearColor(0.02f, 0.02f, 0.02f, 0.88f)
139 Вызывает SetNewFont(EStatFontTypes::Small)
```

<a id="sym-1354405"></a>

## FStatRenderGlobals::Initialize

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 145 · function

```
void FStatRenderGlobals::Initialize(const int32 InSizeX,const int32 InSizeY,const int32 InSafeSizeX,const bool bInIsStereo)
```

AST · строки 145–213

```
147 Объявляет — FIntPoint NewSizeXY( InSizeX, InSizeY );
148 Если (NewSizeXY != SizeXY)
150   Записывает в SizeXY значение NewSizeXY
151   Записывает в bNeedRefresh значение true
154 Если ( SizeXY.X < 1280 )
156   Вызывает SetNewFont( EStatFontTypes::Tiny )
158 Иначе
160   Вызывает SetNewFont(EStatFontTypes::Small)
163 Записывает в SafeSizeX значение InSafeSizeX
164 Записывает в bIsStereo значение bInIsStereo
166 Если (bIsStereo)
168   Вызывает SetNewFont( EStatFontTypes::Tiny )
171 Объявляет — const int32 LegacyFontSize = StatFont->LegacyFontSize;
172 Если (LegacyFontSize != CachedLegacyFontSize)
174   Записывает в CachedLegacyFontSize значение LegacyFontSize
176   Если (LegacyFontSize != Cast<UFont>(StatFont->GetClass()->GetDefaultObject())->LegacyFontSize)
178     Записывает в StatFontHeight значение StatFont->GetMaxCharHeight()
180   Иначе
182     Записывает в StatFontHeight значение GStatFonts[(int32)StatFontType].FontHeight
185   Записывает в bNeedRefresh значение true
188 Если ( bNeedRefresh )
191   Объявляет — const FString STATNAME_COLUMN_WIDTH = FString::ChrN( GetNumCharsForStatName(), 'S' );
192   Объявляет — const FString STATNAME_COLUMN_WIDTH_NARROW = FString::ChrN(GetNumCharsForStatName() / 2, 'S');
195   Объявляет — const FString STATDATA_COLUMN_WIDTH = FString::ChrN( StatFontType == EStatFontTypes::Small ? 8 : 7, 'W' );
196   Объявляет — const FString STATDATA_COLUMN_WIDTH_NARROW = FString::ChrN(StatFontType == EStatFontTypes::Small ? 5 : 4, 'W');
199   Объявляет — int32 StatColumnSpaceSizeY = 0;
200   Объявляет — int32 TimeColumnSpaceSizeY = 0;
204   Вызывает StringSize(StatFont, AfterNameColumnOffset, StatColumnSpaceSizeY, *STATNAME_COLUMN_WIDTH)
205   Вызывает StringSize(StatFont, AfterNameColumnOffsetNarrow, StatColumnSpaceSizeY, *STATNAME_COLUMN_WIDTH_NARROW)
208   Вызывает StringSize(StatFont, InterColumnOffset, TimeColumnSpaceSizeY, *STATDATA_COLUMN_WIDTH)
209   Вызывает StringSize(StatFont, InterColumnOffsetNarrow, TimeColumnSpaceSizeY, *STATDATA_COLUMN_WIDTH_NARROW)
211   Записывает в bNeedRefresh значение false
```

<a id="sym-1354406"></a>

## FStatRenderGlobals::GetNumCharsForStatName

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 218 · function

```
int32 FStatRenderGlobals::GetNumCharsForStatName() const
```

AST · строки 218–222

```
220 Объявляет — const int32 MaxDisplayedChars = GStatFonts[(int32)StatFontType].MaxDisplayedChars;
221 Возвращает !bIsStereo ? MaxDisplayedChars : MaxDisplayedChars / 2
```

<a id="sym-1354407"></a>

## FStatRenderGlobals::GetFontHeight

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 227 · function

```
int32 FStatRenderGlobals::GetFontHeight() const
```

AST · строки 227–230

```
229 Возвращает StatFontHeight
```

<a id="sym-1354408"></a>

## FStatRenderGlobals::GetYOffset

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 235 · function

```
int32 FStatRenderGlobals::GetYOffset() const
```

AST · строки 235–238

```
237 Возвращает GStatFonts[(int32)StatFontType].FontHeightOffset
```

<a id="sym-1354409"></a>

## FStatRenderGlobals::SetNewFont

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 241 · function

```
void FStatRenderGlobals::SetNewFont(EStatFontTypes NewFontType)
```

AST · строки 241–256

```
243 Если ( StatFontType != NewFontType )
245   Записывает в StatFontType значение NewFontType
246   Если ( StatFontType == EStatFontTypes::Tiny )
248     Записывает в StatFont значение GEngine->GetTinyFont()
250   Иначе
250     Если ( StatFontType == EStatFontTypes::Small )
252       Записывает в StatFont значение GEngine->GetSmallFont()
254   Записывает в bNeedRefresh значение true
```

<a id="sym-1354410"></a>

## FStatRenderGlobals::GetBackgroundTexture

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 259 · function

```
FTexture * FStatRenderGlobals::GetBackgroundTexture() const
```

AST · строки 259–270

```
261 Если (bUseFlatBackgroundForStats)
263   Возвращает GWhiteTexture
265 Иначе
267   Объявляет — UTexture2D* BackgroundTexture = UCanvas::StaticClass()->GetDefaultObject<UCanvas>()->GradientTexture0;
268   Возвращает (BackgroundTexture != nullptr) ? BackgroundTexture->GetResource() : nullptr
```

<a id="sym-1354411"></a>

## GetStatRenderGlobals

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 273 · function

```
FStatRenderGlobals & GetStatRenderGlobals()
```

Границы Ctags · строки 273–280

```
276 Вызывает check( IsInGameThread() )
277 Вызывает check( GEngine )
278 Объявляет — static FStatRenderGlobals Singleton;
279 Возвращает Singleton
```

<a id="sym-1354412"></a>

## ShortenName

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 283 · function

```
FString ShortenName(TCHAR const * LongName)
```

AST · строки 283–292

```
285 Объявляет — FString Result( LongName );
286 Объявляет — const int32 Limit = GetStatRenderGlobals().GetNumCharsForStatName();
287 Если ( Result.Len() > Limit )
289   Записывает в Result значение FString( "..." ) + Result.Right( Limit )
291 Возвращает Result
```

<a id="sym-1354413"></a>

## FStatCmdEngine::Exec_Runtime

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 299 · function

```
bool FStatCmdEngine::Exec_Runtime(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 299–311

```
301 Если ( FParse::Command( &Cmd, TEXT( "stat" ) ) )
303   Если ( FParse::Command( &Cmd, TEXT( "display" ) ) )
305     Объявляет — TParsedValueWithDefault<EStatFontTypes> Font( Cmd, TEXT( "font=" ), EStatFontTypes::Small );
306     Вызывает GetStatRenderGlobals().SetNewFont( Font.Get() )
307     Возвращает true
310 Возвращает false
```

<a id="sym-1354414"></a>

## RightJustify

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 315 · function

```
void RightJustify(FCanvas * Canvas,const int32 X,const int32 Y,TCHAR const * Text,FLinearColor const & Color)
```

AST · строки 315–322

```
317 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
319 Объявляет — int32 StatColumnSpaceSizeX, StatColumnSpaceSizeY;
320 Вызывает StringSize(Globals.StatFont, StatColumnSpaceSizeX, StatColumnSpaceSizeY, Text)
321 Вызывает Canvas->DrawShadowedString(X + Globals.InterColumnOffset - StatColumnSpaceSizeX, Y, Text, Globals.StatFont, Color)
```

<a id="sym-1354415"></a>

## RenderCycle

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 334 · function

```
int32 RenderCycle(const FComplexStatMessage & Item,class FCanvas * Canvas,const int32 X,const int32 Y,const int32 Indent,const bool bStackStat,const float Budget,const bool bIsBudgetIgnored)
```

AST · строки 334–422

```
336 Объявляет — const bool bBudget = Budget >= 0.f;
337 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
338 Объявляет — FColor Color = Globals.StatColor.ToFColor(true);
340 Вызывает check(Item.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
342 Объявляет — const bool bIsInitialized = Item.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64;
344 Объявляет — const int32 IndentWidth = (Indent + (bIsBudgetIgnored ? 1 : 0))*8;
346 Если ( bIsInitialized )
348   Объявляет — const float InMs = FPlatformTime::ToMilliseconds(Item.GetValue_Duration(EComplexStatField::IncAve));
352   Объявляет — FString CounterName = Item.GetShortName().ToString();
353   Вызывает CounterName.RemoveFromStart(TEXT("STAT_"), ESearchCase::CaseSensitive)
354   Вызывает GEngine->GetStatValueColoration(CounterName, InMs, Color)
357   Объявляет — const float MaxMeter = bBudget ? Budget : FEnginePerformanceTargets::GetTargetFrameTimeThresholdMS();
359   Объявляет — const int32 MeterWidth = Globals.AfterNameColumnOffset;
361   Объявляет — int32 BarWidth = int32((InMs / MaxMeter) * MeterWidth);
362   Если (BarWidth > 2)
364     Если (BarWidth > MeterWidth )
366       Записывает в BarWidth значение MeterWidth
369     Объявляет — FCanvasBoxItem BoxItem(FVector2D(X + MeterWidth - BarWidth, Y + .4f * Globals.GetFontHeight()), FVector2D(BarWidth, 0.2f * Globals.GetFontHeight()));
370     Вызывает BoxItem.SetColor( FLinearColor::Red )
371     Вызывает BoxItem.Draw( Canvas )
376 Объявляет — const FString StatDesc = Item.GetDescription();
377 Объявляет — const FString StatDisplay = StatDesc.Len() == 0 ? Item.GetShortName().GetPlainNameString() : StatDesc;
379 Вызывает Canvas->DrawShadowedString(X + IndentWidth, Y, *ShortenName(*StatDisplay), Globals.StatFont, Color)
381 Объявляет — int32 CurrX = X + Globals.AfterNameColumnOffset;
383 Если ( bStackStat )
385   Если (Item.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration) && bIsInitialized)
387     Вызывает RightJustify(Canvas,CurrX,Y,*FString::Printf(TEXT("%u"), Item.GetValue_CallCount(EComplexStatField::IncAve)),Color)
389   Обновляет CurrX операцией += с Globals.InterColumnOffset
393 Если ( bIsInitialized )
395   Вызывает RightJustify(Canvas,CurrX,Y,*FString::Printf(TEXT("%1.2f ms"),FPlatformTime::ToMilliseconds(Item.GetValue_Duration(EComplexStatField::IncAve))),Color)
397 Обновляет CurrX операцией += с Globals.InterColumnOffset
399 Если ( bIsInitialized )
401   Вызывает RightJustify(Canvas,CurrX,Y,*FString::Printf(TEXT("%1.2f ms"),FPlatformTime::ToMilliseconds(Item.GetValue_Duration(EComplexStatField::IncMax))),Color)
404 Обновляет CurrX операцией += с Globals.InterColumnOffset
406 Если ( bStackStat && !bBudget)
409   Если ( bIsInitialized )
411     Вызывает RightJustify(Canvas,CurrX,Y,*FString::Printf(TEXT("%1.2f ms"),FPlatformTime::ToMilliseconds(Item.GetValue_Duration(EComplexStatField::ExcAve))),Color)
413   Обновляет CurrX операцией += с Globals.InterColumnOffset
415   Если ( bIsInitialized )
417     Вызывает RightJustify(Canvas,CurrX,Y,*FString::Printf(TEXT("%1.2f ms"),FPlatformTime::ToMilliseconds(Item.GetValue_Duration(EComplexStatField::ExcMax))),Color)
419   Обновляет CurrX операцией += с Globals.InterColumnOffset
421 Возвращает Globals.GetFontHeight()
```

<a id="sym-1354416"></a>

## FormatStatValueFloat

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 425 · function

```
FString FormatStatValueFloat(const float Value)
```

AST · строки 425–435

```
427 Объявляет — const float QuantizedValue = FMath::RoundToFloat(Value * 100.0f) / 100.0f;
428 Объявляет — const float Frac = FMath::Frac(QuantizedValue);
430 Объявляет — const int32 Integer = FMath::FloorToInt(QuantizedValue);
431 Объявляет — const FString IntString = FString::FormatAsNumber(Integer);
432 Объявляет — const FString FracString = FString::Printf(TEXT("%0.2f"), Frac);
433 Объявляет — const FString Result = FString::Printf(TEXT("%s.%s"), *IntString, *FracString.Mid(2));
434 Возвращает Result
```

<a id="sym-1354417"></a>

## FormatStatValueInt64

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 437 · function

```
FString FormatStatValueInt64(const int64 Value)
```

AST · строки 437–441

```
439 Объявляет — const FString IntString = FString::FormatAsNumber((int32)Value);
440 Возвращает IntString
```

<a id="sym-1354418"></a>

## RenderGroupedHeadings

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 453 · function

```
int32 RenderGroupedHeadings(class FCanvas * Canvas,const int X,const int32 Y,const bool bIsHierarchy,const bool bBudget)
```

AST · строки 453–487

```
459 Объявляет — static const TCHAR* CaptionFlat = TEXT("Cycle counters (flat)");
460 Объявляет — static const TCHAR* CaptionHier = TEXT("Cycle counters (hierarchy)");
461 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
463 Если (!bBudget)
465   Вызывает Canvas->DrawShadowedString(X, Y, bIsHierarchy ? CaptionHier : CaptionFlat, Globals.StatFont, Globals.HeadingColor)
468 Объявляет — int32 CurrX = X + Globals.AfterNameColumnOffset;
469 Вызывает RightJustify(Canvas, CurrX, Y, TEXT("CallCount"), Globals.HeadingColor)
470 Обновляет CurrX операцией += с Globals.InterColumnOffset
472 Вызывает RightJustify(Canvas, CurrX, Y, TEXT("InclusiveAvg"), Globals.HeadingColor)
473 Обновляет CurrX операцией += с Globals.InterColumnOffset
474 Вызывает RightJustify(Canvas, CurrX, Y, TEXT("InclusiveMax"), Globals.HeadingColor)
475 Обновляет CurrX операцией += с Globals.InterColumnOffset
477 Если (!bBudget)
479   Вызывает RightJustify(Canvas, CurrX, Y, TEXT("ExclusiveAvg"), Globals.HeadingColor)
480   Обновляет CurrX операцией += с Globals.InterColumnOffset
481   Вызывает RightJustify(Canvas, CurrX, Y, TEXT("ExclusiveMax"), Globals.HeadingColor)
482   Обновляет CurrX операцией += с Globals.InterColumnOffset
486 Возвращает Globals.GetFontHeight() + (Globals.GetFontHeight() / 3)
```

<a id="sym-1354419"></a>

## RenderCounterHeadings

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 498 · function

```
int32 RenderCounterHeadings(class FCanvas * Canvas,const int32 X,const int32 Y)
```

AST · строки 498–521

```
502 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
504 Вызывает Canvas->DrawShadowedString(X, Y, TEXT("Counters"), Globals.StatFont, Globals.HeadingColor)
507 Объявляет — int32 CurrX = X + Globals.AfterNameColumnOffset;
510 Вызывает RightJustify(Canvas, CurrX, Y, TEXT("Average"), Globals.HeadingColor)
511 Обновляет CurrX операцией += с Globals.InterColumnOffset
514 Вызывает RightJustify(Canvas, CurrX, Y, TEXT("Max"), Globals.HeadingColor)
515 Обновляет CurrX операцией += с Globals.InterColumnOffset
518 Вызывает RightJustify(Canvas, CurrX, Y, TEXT("Min"), Globals.HeadingColor)
520 Возвращает Globals.GetFontHeight() + (Globals.GetFontHeight() / 3)
```

<a id="sym-1354420"></a>

## RenderMemoryHeadings

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 532 · function

```
int32 RenderMemoryHeadings(class FCanvas * Canvas,const int32 X,const int32 Y)
```

AST · строки 532–554

```
536 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
538 Вызывает Canvas->DrawShadowedString(X, Y, TEXT("Memory Counters"), Globals.StatFont, Globals.HeadingColor)
541 Объявляет — int32 CurrX = X + Globals.AfterNameColumnOffset;
542 Вызывает RightJustify(Canvas, CurrX, Y, TEXT("UsedMax"), Globals.HeadingColor)
544 Обновляет CurrX операцией += с Globals.InterColumnOffset
545 Вызывает RightJustify(Canvas, CurrX, Y, TEXT("Mem%"), Globals.HeadingColor)
547 Обновляет CurrX операцией += с Globals.InterColumnOffset
548 Вызывает RightJustify(Canvas, CurrX, Y, TEXT("MemPool"), Globals.HeadingColor)
550 Обновляет CurrX операцией += с Globals.InterColumnOffset
551 Вызывает RightJustify(Canvas, CurrX, Y, TEXT("Pool Capacity"), Globals.HeadingColor)
553 Возвращает Globals.GetFontHeight() + (Globals.GetFontHeight() / 3)
```

<a id="sym-1354421"></a>

## RenderMemoryCounter

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 556 · function

```
int32 RenderMemoryCounter(const FGameThreadStatsData & ViewData,const FComplexStatMessage & All,class FCanvas * Canvas,const int32 X,const int32 Y,const float Budget,const bool bIsBudgetIgnored)
```

AST · строки 556–591

```
558 Объявляет — FPlatformMemory::EMemoryCounterRegion Region = FPlatformMemory::EMemoryCounterRegion(All.NameAndInfo.GetField<EMemoryRegion>());
561 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
562 Объявляет — const float MaxMemUsed = All.GetValue_double(EComplexStatField::IncMax);
565 Вызывает Canvas->DrawShadowedString(X, Y, *ShortenName(*All.GetDescription()), Globals.StatFont, Globals.StatColor)
566 Объявляет — int32 CurrX = X + Globals.AfterNameColumnOffset;
569 Объявляет — const bool bAutoType = false;
572 Вызывает RightJustify(Canvas, CurrX, Y, *GetMemoryString(MaxMemUsed, bAutoType), Globals.StatColor)
573 Обновляет CurrX операцией += с Globals.InterColumnOffset
574 Если (ViewData.PoolCapacity.Contains(Region))
576   Вызывает RightJustify(Canvas, CurrX, Y, *FString::Printf(TEXT("%.0f%%"), float(100.0 * MaxMemUsed / double(ViewData.PoolCapacity[Region]))), Globals.StatColor)
578 Обновляет CurrX операцией += с Globals.InterColumnOffset
579 Если (ViewData.PoolAbbreviation.Contains(Region))
581   Вызывает RightJustify(Canvas, CurrX, Y, *ViewData.PoolAbbreviation[Region], Globals.StatColor)
583 Обновляет CurrX операцией += с Globals.InterColumnOffset
584 Если (ViewData.PoolCapacity.Contains(Region))
586   Вызывает RightJustify(Canvas, CurrX, Y, *GetMemoryString(double(ViewData.PoolCapacity[Region]), bAutoType), Globals.StatColor)
588 Обновляет CurrX операцией += с Globals.InterColumnOffset
590 Возвращает Globals.GetFontHeight()
```

<a id="sym-1354422"></a>

## RenderCounterLabel

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 593 · function

```
void RenderCounterLabel(const FComplexStatMessage & All,class FCanvas * Canvas,const int32 X,const int32 Y)
```

AST · строки 593–600

```
595 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
597 Объявляет — const FString StatDesc = All.GetDescription();
598 Объявляет — const FString StatDisplay = StatDesc.Len() == 0 ? All.GetShortName().GetPlainNameString() : StatDesc;
599 Вызывает Canvas->DrawShadowedString(X, Y, *ShortenName(*StatDisplay), Globals.StatFont, Globals.StatColor)
```

<a id="sym-1354423"></a>

## RenderCounterValues

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 602 · function

```
void RenderCounterValues(const FComplexStatMessage & All,class FCanvas * Canvas,int32 & X,const int32 Y,int32 Spacing,float ZeroStatAlphaMult=1.0f)
```

AST · строки 602–649

```
604 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
606 Объявляет — auto RenderValue = [&](EComplexStatField::Type Field) { if (All.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_double) { const FString ValueFormatted = FormatStatValueFloat(All.GetValue_double(Field)); FLinearColor Color = Globals.StatColor; if (ValueFormatted == TEXT("0.00")) { Color.A *= ZeroStatAlphaMult; } RightJustify(Canvas, X, Y, *ValueFormatted, Color); } else if (All.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64) { int64 Value = All.GetValue_int64(Field); const FString ValueFormatted = FormatStatValueInt64(Value); FLinearColor Color = Globals.StatColor; if (Value == 0) { Color.A *= ZeroStatAlphaMult; } RightJustify(Canvas, X, Y, *ValueFormatted, Color); } };
635 Если (All.NameAndInfo.GetFlag(EStatMetaFlags::ShouldClearEveryFrame))
638   Вызывает RenderValue(EComplexStatField::IncAve)
640 Обновляет X операцией += с Spacing
643 Вызывает RenderValue(EComplexStatField::IncMax)
644 Обновляет X операцией += с Spacing
647 Вызывает RenderValue(EComplexStatField::IncMin)
648 Обновляет X операцией += с Spacing
```

<a id="sym-1354424"></a>

## RenderCounterValues::__anonb8cefb190102

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 607 · function

```
RenderCounterValues::__anonb8cefb190102(EComplexStatField::Type Field)
```

Лямбда AST · строки 607–633

```
606 Захват лямбды — [&]
608 Если (All.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_double)
610   Объявляет — const FString ValueFormatted = FormatStatValueFloat(All.GetValue_double(Field));
612   Объявляет — FLinearColor Color = Globals.StatColor;
613   Если (ValueFormatted == TEXT("0.00"))
615     Обновляет Color.A операцией *= с ZeroStatAlphaMult
618   Вызывает RightJustify(Canvas, X, Y, *ValueFormatted, Color)
620 Иначе
620   Если (All.NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
622     Объявляет — int64 Value = All.GetValue_int64(Field);
623     Объявляет — const FString ValueFormatted = FormatStatValueInt64(Value);
625     Объявляет — FLinearColor Color = Globals.StatColor;
626     Если (Value == 0)
628       Обновляет Color.A операцией *= с ZeroStatAlphaMult
631     Вызывает RightJustify(Canvas, X, Y, *ValueFormatted, Color)
```

<a id="sym-1354425"></a>

## RenderCounter

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 651 · function

```
int32 RenderCounter(const FGameThreadStatsData & ViewData,const FComplexStatMessage & All,class FCanvas * Canvas,const int32 X,const int32 Y,const float Budget,const bool bIsBudgetIgnored)
```

AST · строки 651–669

```
653 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
656 Объявляет — const bool bIsCycle = All.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle);
657 Если ( bIsCycle )
659   Возвращает RenderCycle( All, Canvas, X, Y, 0, false, Budget, bIsBudgetIgnored )
663 Объявляет — int32 CurrX = X;
664 Вызывает RenderCounterLabel(All, Canvas, CurrX, Y)
665 Обновляет CurrX операцией += с Globals.AfterNameColumnOffset
666 Вызывает RenderCounterValues(All, Canvas, CurrX, Y, Globals.InterColumnOffset)
668 Возвращает Globals.GetFontHeight()
```

<a id="sym-1354426"></a>

## RenderHierCycles

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 671 · function

```
void RenderHierCycles(FCanvas * Canvas,const int32 X,int32 & Y,const FActiveStatGroupInfo & HudGroup)
```

AST · строки 671–691

```
673 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
674 Объявляет — const FTexture* BackgroundTexture = Globals.GetBackgroundTexture();
677 Цикл — for( int32 RowIndex = 0; RowIndex < HudGroup.HierAggregate.Num(); ++RowIndex )
679   Объявляет — const FComplexStatMessage& ComplexStat = HudGroup.HierAggregate[RowIndex];
680   Объявляет — const int32 Indent = HudGroup.Indentation[RowIndex];
682   Если (BackgroundTexture != nullptr)
684     Вызывает Canvas->DrawTile(X, Y + Globals.GetYOffset(), Globals.AfterNameColumnOffset + Globals.InterColumnOffset * (int32)EStatRenderConsts::NUM_COLUMNS, Globals.GetFontHeight(), 0, 0, 1, 1, Globals.BackgroundColors[RowIndex & 1], BackgroundTexture, true)
689   Обновляет Y операцией += с RenderCycle( ComplexStat, Canvas, X, Y, Indent, true, -1.f, false )
```

<a id="sym-1354427"></a>

## RenderGroupBudget

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 694 · function

```
int32 RenderGroupBudget(FCanvas * Canvas,const int32 X,const int32 Y,const uint64 AvgTotalTime,const uint64 MaxTotalTime,const float GroupBudget)
```

AST · строки 694–716

```
698 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
700 Объявляет — const float AvgTotalMs = FPlatformTime::ToMilliseconds(AvgTotalTime);
701 Объявляет — const float MaxTotalMs = FPlatformTime::ToMilliseconds(MaxTotalTime);
703 Объявляет — FString BudgetString = FString::Printf(TEXT("Total (of %1.2f ms)"), GroupBudget);
705 Вызывает Canvas->DrawShadowedString(X, Y, *BudgetString, Globals.StatFont, FLinearColor::Green)
707 Объявляет — int32 CurrX = X + Globals.AfterNameColumnOffset;
708 Обновляет CurrX операцией += с Globals.InterColumnOffset
710 Вызывает RightJustify(Canvas, CurrX, Y, *FString::Printf(TEXT("%1.2f ms"), AvgTotalMs) , AvgTotalMs > GroupBudget ? FLinearColor::Red : FLinearColor::Green)
712 Обновляет CurrX операцией += с Globals.InterColumnOffset
713 Вызывает RightJustify(Canvas, CurrX, Y, *FString::Printf(TEXT("%1.2f ms"), MaxTotalMs) , MaxTotalMs > GroupBudget ? FLinearColor::Red : FLinearColor::Green)
715 Возвращает Globals.GetFontHeight()
```

<a id="sym-1354428"></a>

## RenderMoreStatsLine

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 718 · function

```
int32 RenderMoreStatsLine(FCanvas * Canvas,const int32 X,const int32 Y,const int32 NumMoreStats)
```

AST · строки 718–726

```
720 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
722 Объявляет — FString MoreString = FString::Printf(TEXT("[%d more stats. Use the stats.MaxPerGroup CVar to increase the limit]"), NumMoreStats);
723 Вызывает Canvas->DrawShadowedString(X, Y, *MoreString, Globals.StatFont, FLinearColor::Yellow)
725 Возвращает Globals.GetFontHeight()
```

<a id="sym-1354429"></a>

## RenderArrayOfStats

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 729 · function

```
void RenderArrayOfStats(FCanvas * Canvas,const int32 X,int32 & Y,const TArray<FComplexStatMessage> & Aggregates,const FGameThreadStatsData & ViewData,const TSet<FName> & IgnoreBudgetStats,const float TotalGroupBudget,const T & FunctionToCall)
```

AST · строки 729–783

```
731 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
732 Объявляет — const FTexture* BackgroundTexture = Globals.GetBackgroundTexture();
734 Объявляет — const bool bBudget = TotalGroupBudget >= 0.f;
735 Объявляет — const int32 NumColumns = (int32)EStatRenderConsts::NUM_COLUMNS - (bBudget ? 2 : 0);
736 Объявляет — uint64 AvgTotalTime = 0;
737 Объявляет — uint64 MaxTotalTime = 0;
740 Объявляет — int32 MaxStatsPerGroup = CVarNumStatsPerGroup.GetValueOnGameThread();
741 Объявляет — int32 RowIndex;
742 Цикл — for( RowIndex = 0; RowIndex < Aggregates.Num() && RowIndex < MaxStatsPerGroup; ++RowIndex )
744   Объявляет — const FComplexStatMessage& ComplexStat = Aggregates[RowIndex];
745   Объявляет — const bool bIsBudgetIgnored = IgnoreBudgetStats.Contains(ComplexStat.NameAndInfo.GetShortName());
746   Если (bBudget && !bIsBudgetIgnored && ComplexStat.NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
748     Обновляет AvgTotalTime операцией += с ComplexStat.GetValue_Duration(EComplexStatField::IncAve)
749     Обновляет MaxTotalTime операцией += с ComplexStat.GetValue_Duration(EComplexStatField::IncMax)
752   Если (BackgroundTexture != nullptr)
754     Вызывает Canvas->DrawTile(X, Y + Globals.GetYOffset(), Globals.AfterNameColumnOffset + (Globals.InterColumnOffset) * NumColumns, Globals.GetFontHeight(), 0, 0, 1, 1, Globals.BackgroundColors[RowIndex & 1], BackgroundTexture, true)
759   Обновляет Y операцией += с FunctionToCall( ViewData, ComplexStat, Canvas, X, Y, TotalGroupBudget, bIsBudgetIgnored )
762   Если (!bBudget && Y > (Globals.SizeXY.Y + Globals.GetFontHeight()))
764     Выходит из ближайшего цикла или switch — break;
768 Если (MaxStatsPerGroup < Aggregates.Num())
770   Вызывает Canvas->DrawTile(X, Y + Globals.GetYOffset(), Globals.AfterNameColumnOffset + Globals.InterColumnOffset * NumColumns, Globals.GetFontHeight(), 0, 0, 1, 1, Globals.BackgroundColors[(RowIndex++) & 1], BackgroundTexture, true)
773   Обновляет Y операцией += с RenderMoreStatsLine(Canvas, X, Y, Aggregates.Num() - MaxStatsPerGroup)
776 Если (bBudget)
778   Вызывает Canvas->DrawTile(X, Y + Globals.GetYOffset(), Globals.AfterNameColumnOffset + Globals.InterColumnOffset * NumColumns, Globals.GetFontHeight(), 0, 0, 1, 1, Globals.BackgroundColors[RowIndex & 1], BackgroundTexture, true)
781   Обновляет Y операцией += с RenderGroupBudget(Canvas, X, Y, AvgTotalTime, MaxTotalTime, TotalGroupBudget)
```

<a id="sym-1354430"></a>

## RenderGpuStatHeadings

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 792 · function

```
int32 RenderGpuStatHeadings(class FCanvas * Canvas,const int32 X,const int32 Y)
```

AST · строки 792–833

```
794 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
796 Вызывает Canvas->DrawShadowedString(X, Y, TEXT("Counters"), Globals.StatFont, Globals.HeadingColor)
798 Объявляет — TCHAR const* Types[] = { TEXT("Busy"), TEXT("Wait"), TEXT("Idle") };
806 Объявляет — int32 CurrX = X + Globals.AfterNameColumnOffsetNarrow + Globals.InterColumnOffsetNarrow;
807 Перебор — for (TCHAR const* Type : Types)
809   Вызывает RightJustify(Canvas, CurrX, Y - Globals.GetFontHeight(), Type, Globals.HeadingColor)
810   Обновляет CurrX операцией += с Globals.InterColumnOffsetNarrow * 2 + Globals.InterColumnOffset
814 Записывает в CurrX значение X + Globals.AfterNameColumnOffsetNarrow
815 Перебор — for (TCHAR const* Type : Types)
818   Вызывает RightJustify(Canvas, CurrX, Y, TEXT("Avg"), Globals.HeadingColor)
819   Обновляет CurrX операцией += с Globals.InterColumnOffsetNarrow
822   Вызывает RightJustify(Canvas, CurrX, Y, TEXT("Max"), Globals.HeadingColor)
823   Обновляет CurrX операцией += с Globals.InterColumnOffsetNarrow
826   Вызывает RightJustify(Canvas, CurrX, Y, TEXT("Min"), Globals.HeadingColor)
829   Обновляет CurrX операцией += с Globals.InterColumnOffset
832 Возвращает Globals.GetFontHeight() + (Globals.GetFontHeight() / 3)
```

<a id="sym-1354431"></a>

## RenderArrayOfGpuStats

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 835 · function

```
void RenderArrayOfGpuStats(FCanvas * Canvas,const int32 X,int32 & Y,const TMap<FName,FGpuStatMessage> & Aggregates,const FGameThreadStatsData & ViewData)
```

AST · строки 835–918

```
837 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
838 Объявляет — const FTexture* BackgroundTexture = Globals.GetBackgroundTexture();
840 Объявляет — int32 RowIndex = 0;
841 Объявляет — auto DrawRowBackground = [&]() { if (BackgroundTexture != nullptr) { Canvas->DrawTile( X, Y + Globals.GetYOffset(), Globals.AfterNameColumnOffsetNarrow + Globals.InterColumnOffsetNarrow * 6 + Globals.InterColumnOffset * 3, Globals.GetFontHeight(), 0, 0, 1, 1, Globals.BackgroundColors[RowIndex & 1], BackgroundTexture, true ); } };
859 Объявляет — int32 MaxStatsPerGroup = CVarNumStatsPerGroup.GetValueOnGameThread();
860 Перебор — for (auto const& [Name, Stat] : Aggregates)
862   Если (RowIndex >= MaxStatsPerGroup)
864     Выходит из ближайшего цикла или switch — break;
867   Вызывает DrawRowBackground()
869   Объявляет — int32 CurrX = X;
870   Объявляет — const FComplexStatMessage* StatForLabel = Stat.Busy ? Stat.Busy : Stat.Wait ? Stat.Wait : Stat.Idle ? Stat.Idle : nullptr;
875   Если (StatForLabel)
877     Вызывает RenderCounterLabel(*StatForLabel, Canvas, CurrX, Y)
878     Обновляет CurrX операцией += с Globals.AfterNameColumnOffsetNarrow
881     Объявляет — auto RenderCol = [&](const FComplexStatMessage* Message) { if (Message) { RenderCounterValues(*Message, Canvas, CurrX, Y, Globals.InterColumnOffsetNarrow, 0.4f); } else { CurrX += Globals.InterColumnOffsetNarrow * 3; } // Adjust for a wider space between stat types CurrX -= Globals.InterColumnOffsetNarrow; CurrX += Globals.InterColumnOffset; };
897     Вызывает RenderCol(Stat.Busy)
898     Вызывает RenderCol(Stat.Wait)
899     Вызывает RenderCol(Stat.Idle)
901     Обновляет Y операцией += с Globals.GetFontHeight()
905   Если (Y > (Globals.SizeXY.Y + Globals.GetFontHeight()))
907     Выходит из ближайшего цикла или switch — break;
910   Операция — RowIndex++
913 Если (MaxStatsPerGroup < Aggregates.Num())
915   Вызывает DrawRowBackground()
916   Обновляет Y операцией += с RenderMoreStatsLine(Canvas, X, Y, Aggregates.Num() - MaxStatsPerGroup)
```

<a id="sym-1354432"></a>

## RenderArrayOfGpuStats::__anonb8cefb190202

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 842 · function

```
RenderArrayOfGpuStats::__anonb8cefb190202()
```

Лямбда AST · строки 842–856

```
841 Захват лямбды — [&]
843 Если (BackgroundTexture != nullptr)
845   Вызывает Canvas->DrawTile( X, Y + Globals.GetYOffset(), Globals.AfterNameColumnOffsetNarrow + Globals.InterColumnOffsetNarrow * 6 + Globals.InterColumnOffset * 3, Globals.GetFontHeight(), 0, 0, 1, 1, Globals.BackgroundColors[RowIndex & 1], BackgroundTexture, true )
```

<a id="sym-1354433"></a>

## RenderArrayOfGpuStats::__anonb8cefb190302

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 882 · function

```
RenderArrayOfGpuStats::__anonb8cefb190302(const FComplexStatMessage* Message)
```

Лямбда AST · строки 882–895

```
881 Захват лямбды — [&]
883 Если (Message)
885   Вызывает RenderCounterValues(*Message, Canvas, CurrX, Y, Globals.InterColumnOffsetNarrow, 0.4f)
887 Иначе
889   Обновляет CurrX операцией += с Globals.InterColumnOffsetNarrow * 3
893 Обновляет CurrX операцией -= с Globals.InterColumnOffsetNarrow
894 Обновляет CurrX операцией += с Globals.InterColumnOffset
```

<a id="sym-1354434"></a>

## RenderFlatCycle

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 920 · function

```
int32 RenderFlatCycle(const FGameThreadStatsData & ViewData,const FComplexStatMessage & Item,class FCanvas * Canvas,const int32 X,const int32 Y,const float Budget,const bool bIsBudgetIgnored)
```

Возвращает результат RenderCycle с аргументами  Item, Canvas, X, Y, 0, true, Budget, bIsBudgetIgnored. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 920–923

```
922 Возвращает RenderCycle( Item, Canvas, X, Y, 0, true, Budget, bIsBudgetIgnored)
```

<a id="sym-1354435"></a>

## RenderGroupedWithHierarchy

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 933 · function

```
void RenderGroupedWithHierarchy(const FGameThreadStatsData & ViewData,FViewport * Viewport,class FCanvas * Canvas,const int32 X,int32 & Y)
```

AST · строки 933–1053

```
936 Объявляет — UTexture2D* BackgroundTexture = UCanvas::StaticClass()->GetDefaultObject<UCanvas>()->DefaultTexture;
938 Объявляет — const FStatRenderGlobals& Globals = GetStatRenderGlobals();
941 Цикл — for( int32 GroupIndex = 0; GroupIndex < ViewData.ActiveStatGroups.Num(); ++GroupIndex )
943   Объявляет — const FActiveStatGroupInfo& StatGroup = ViewData.ActiveStatGroups[GroupIndex];
946   Объявляет — FString StatGroupName = ViewData.GroupNames[GroupIndex].ToString();
947   Вызывает StatGroupName.RemoveFromStart(TEXT("STATGROUP_"), ESearchCase::CaseSensitive)
948   Если (!Viewport->GetClient() || !Viewport->GetClient()->IsStatEnabled(StatGroupName))
950     Переходит к следующей итерации — continue;
953   Объявляет — const bool bBudget = StatGroup.ThreadBudgetMap.Num() > 0;
954   Объявляет — const int32 NumThreadsBreakdown = bBudget ? StatGroup.FlatAggregateThreadBreakdown.Num() : 1;
955   Объявляет — TArray<FName> ThreadNames;
956   Вызывает StatGroup.FlatAggregateThreadBreakdown.GetKeys(ThreadNames)
958   Цикл — for(int32 ThreadBreakdownIdx = 0; ThreadBreakdownIdx < NumThreadsBreakdown; ++ThreadBreakdownIdx)
961     Объявляет — const FName& GroupName = ViewData.GroupNames[GroupIndex];
962     Объявляет — const FString& GroupDesc = ViewData.GroupDescriptions[GroupIndex];
963     Объявляет — FString GroupLongName = FString::Printf(TEXT("%s [%s]"), *GroupDesc, *GroupName.GetPlainNameString());
965     Объявляет — FName ThreadName;
966     Объявляет — FName ShortThreadName;
967     Если (bBudget)
969       Записывает в ThreadName значение ThreadNames[ThreadBreakdownIdx]
970       Записывает в ShortThreadName значение FStatNameAndInfo::GetShortNameFrom(ThreadName)
971       Обновляет GroupLongName операцией += с FString::Printf(TEXT(" - %s"), *ShortThreadName.ToString())
974     Если (!ViewData.RootFilter.IsEmpty())
976       Обновляет GroupLongName операцией += с FString::Printf(TEXT(" ROOT=%s"), *ViewData.RootFilter)
978     Вызывает Canvas->DrawShadowedString(X, Y, *GroupLongName, Globals.StatFont, Globals.GroupColor)
979     Обновляет Y операцией += с Globals.GetFontHeight()
982     Объявляет — const bool bHasHierarchy = !!StatGroup.HierAggregate.Num();
983     Объявляет — const bool bHasFlat = !!StatGroup.FlatAggregate.Num();
985     Если (bHasHierarchy || bHasFlat)
988       Обновляет Y операцией += с RenderGroupedHeadings(Canvas, X, Y, bHasHierarchy, bBudget)
992     Если (bHasHierarchy)
994       Вызывает RenderHierCycles(Canvas, X, Y, StatGroup)
995       Обновляет Y операцией += с Globals.GetFontHeight()
998     Объявляет — const float* BudgetPtr = ShortThreadName != NAME_None ? StatGroup.ThreadBudgetMap.Find(ShortThreadName) : nullptr;
999     Объявляет — const float Budget = BudgetPtr ? *BudgetPtr : -1.f;
1001     Если (bHasFlat)
1003       Вызывает RenderArrayOfStats(Canvas, X, Y, bBudget ? StatGroup.FlatAggregateThreadBreakdown[ThreadName] : StatGroup.FlatAggregate, ViewData, StatGroup.BudgetIgnoreStats, Budget, RenderFlatCycle)
1004       Обновляет Y операцией += с Globals.GetFontHeight()
1010   Если (StatGroup.MemoryAggregate.Num())
1012     Обновляет Y операцией += с RenderMemoryHeadings(Canvas, X, Y)
1013     Вызывает RenderArrayOfStats(Canvas, X, Y, StatGroup.MemoryAggregate, ViewData, StatGroup.BudgetIgnoreStats, -1.f, RenderMemoryCounter)
1014     Обновляет Y операцией += с Globals.GetFontHeight()
1018   Если (StatGroup.CountersAggregate.Num())
1020     Обновляет Y операцией += с RenderCounterHeadings(Canvas, X, Y)
1021     Вызывает RenderArrayOfStats(Canvas, X, Y, StatGroup.CountersAggregate, ViewData, StatGroup.BudgetIgnoreStats, -1.f, RenderCounter)
1022     Обновляет Y операцией += с Globals.GetFontHeight()
1026   Если (StatGroup.GpuStatsAggregate.Num())
1029     Объявляет — TMap<FName, FGpuStatMessage> GroupedStats;
1030     Перебор — for (const FComplexStatMessage& Message : StatGroup.GpuStatsAggregate)
1032       Объявляет — FName ShortName = Message.GetShortName();
1033       Объявляет — int32 Number = ShortName.GetNumber();
1034       Вызывает ShortName.SetNumber(0)
1036       Операция — using EType = UE::RHI::GPUProfiler::FGPUStat::EType;
1038       Объявляет — FGpuStatMessage& Stat = GroupedStats.FindOrAdd(ShortName);
1039       Выбор ветви — switch (EType(Number))
1041         Ветка default
1041           Вызывает checkNoEntry()
1041           Операция — [[fallthrough]];
1042         Ветка EType::Busy
1042           Записывает в Stat.Busy значение &Message
1042           Выходит из ближайшего цикла или switch — break;
1043         Ветка EType::Wait
1043           Записывает в Stat.Wait значение &Message
1043           Выходит из ближайшего цикла или switch — break;
1044         Ветка EType::Idle
1044           Записывает в Stat.Idle значение &Message
1044           Выходит из ближайшего цикла или switch — break;
1048     Обновляет Y операцией += с RenderGpuStatHeadings(Canvas, X, Y)
1049     Вызывает RenderArrayOfGpuStats(Canvas, X, Y, GroupedStats, ViewData)
1050     Обновляет Y операцией += с Globals.GetFontHeight()
```

<a id="sym-1354436"></a>

## RenderStats

Source/Runtime/Engine/Private/StatsRender2.cpp, строка 1064 · function

```
void RenderStats(FViewport * Viewport,class FCanvas * Canvas,int32 X,int32 Y,int32 SafeSizeX)
```

AST · строки 1064–1092

```
1066 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT( "RenderStats" ), STAT_RenderStats, STATGROUP_StatSystem )
1068 Объявляет — FGameThreadStatsData* ViewData = FLatestGameThreadStatsData::Get().Latest;
1069 Если (!ViewData || !ViewData->bRenderStats)
1071   Завершает вызов без значения
1074 Объявляет — FStatRenderGlobals& Globals = GetStatRenderGlobals();
1076 Объявляет — const bool bIsStereo = Canvas->IsStereoRendering();
1077 Вызывает Globals.Initialize( Viewport->GetSizeXY().X/Canvas->GetDPIScale(), Viewport->GetSizeXY().Y/Canvas->GetDPIScale(), SafeSizeX, bIsStereo )
1079 Если ( !ViewData->bDrawOnlyRawStats )
1081   Вызывает RenderGroupedWithHierarchy(*ViewData, Viewport, Canvas, X, Y)
1083 Иначе
1086   Цикл — for( int32 RowIndex = 0; RowIndex < ViewData->GroupDescriptions.Num(); ++RowIndex )
1088     Вызывает Canvas->DrawShadowedString(X, Y, *ViewData->GroupDescriptions[RowIndex], Globals.StatFont, Globals.StatColor)
1089     Обновляет Y операцией += с Globals.GetFontHeight()
```

<a id="sym-1354437"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/StereoLayerAdditionalFlagsManager.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogStereoLayerFlags)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1354438"></a>

## FStereoLayerAdditionalFlagsManager::Get

Source/Runtime/Engine/Private/StereoLayerAdditionalFlagsManager.cpp, строка 13 · function

```
TSharedPtr<FStereoLayerAdditionalFlagsManager> FStereoLayerAdditionalFlagsManager::Get()
```

AST · строки 13–23

```
15 Если (!Instance.IsValid())
17   Записывает в Instance значение MakeShared<FStereoLayerAdditionalFlagsManager>()
18   Вызывает Instance->CollectFlags()
19   Вызывает Instance->CreateRuntimeFlagsMap()
22 Возвращает Instance
```

<a id="sym-1354439"></a>

## FStereoLayerAdditionalFlagsManager::Destroy

Source/Runtime/Engine/Private/StereoLayerAdditionalFlagsManager.cpp, строка 25 · function

```
void FStereoLayerAdditionalFlagsManager::Destroy()
```

AST · строки 25–31

```
27 Если (Instance.IsValid())
29   Вызывает Instance.Reset()
```

<a id="sym-1354440"></a>

## FStereoLayerAdditionalFlagsManager::CollectFlags

Source/Runtime/Engine/Private/StereoLayerAdditionalFlagsManager.cpp, строка 33 · function

```
void FStereoLayerAdditionalFlagsManager::CollectFlags(TSet<FName> & OutFlags)
```

AST · строки 33–43

```
35 Объявляет — TArray<IStereoLayersFlagsSupplier*> FlagsSuppliers = IModularFeatures::Get().GetModularFeatureImplementations<IStereoLayersFlagsSupplier>(IStereoLayersFlagsSupplier::GetModularFeatureName());
36 Перебор — for (IStereoLayersFlagsSupplier* FlagSupplier : FlagsSuppliers)
38   Если (FlagSupplier)
40     Вызывает FlagSupplier->EnumerateFlags(OutFlags)
```

<a id="sym-1354441"></a>

## FStereoLayerAdditionalFlagsManager::CollectFlags

Source/Runtime/Engine/Private/StereoLayerAdditionalFlagsManager.cpp, строка 45 · function

```
void FStereoLayerAdditionalFlagsManager::CollectFlags()
```

Передаёт управление CollectFlags с аргументами UniqueFlags. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает CollectFlags(UniqueFlags)
```

<a id="sym-1354442"></a>

## FStereoLayerAdditionalFlagsManager::CreateRuntimeFlagsMap

Source/Runtime/Engine/Private/StereoLayerAdditionalFlagsManager.cpp, строка 50 · function

```
void FStereoLayerAdditionalFlagsManager::CreateRuntimeFlagsMap()
```

AST · строки 50–59

```
52 Вызывает RuntimeFlags.Empty()
53 Объявляет — uint32 Value = IStereoLayers::ELayerFlags::LAYER_FLAG_MAX_VALUE << 1;
54 Перебор — for (FName& Flag : UniqueFlags)
56   Вызывает RuntimeFlags.Add(Flag, Value)
57   Записывает в Value значение Value << 1
```

<a id="sym-1354443"></a>

## FStereoLayerAdditionalFlagsManager::GetFlagValue

Source/Runtime/Engine/Private/StereoLayerAdditionalFlagsManager.cpp, строка 61 · function

```
uint32 FStereoLayerAdditionalFlagsManager::GetFlagValue(const FName Flag) const
```

AST · строки 61–70

```
63 Объявляет — const uint32* Value = RuntimeFlags.Find(Flag);
64 Если (Value)
66   Возвращает *Value
68 Вызывает UE_LOGF(LogStereoLayerFlags, Log, "Flag %ls was not found.", *(Flag.ToString()))
69 Возвращает 0
```

<a id="sym-1354444"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/StereoLayerRendering.cpp, строка 10 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FStereoLayerPS_Base)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1354445"></a>

## IStereoRendering::IsStereoEyeView

Source/Runtime/Engine/Private/StereoRendering.cpp, строка 17 · function

```
bool IStereoRendering::IsStereoEyeView(const FSceneView & View)
```

Возвращает результат IsStereoEyePass с аргументами View.StereoPass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает IsStereoEyePass(View.StereoPass)
```

<a id="sym-1354446"></a>

## IStereoRendering::IsAPrimaryView

Source/Runtime/Engine/Private/StereoRendering.cpp, строка 22 · function

```
bool IStereoRendering::IsAPrimaryView(const FSceneView & View)
```

Возвращает результат IsAPrimaryPass с аргументами View.StereoPass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает IsAPrimaryPass(View.StereoPass)
```

<a id="sym-1354447"></a>

## IStereoRendering::IsASecondaryView

Source/Runtime/Engine/Private/StereoRendering.cpp, строка 27 · function

```
bool IStereoRendering::IsASecondaryView(const FSceneView & View)
```

Возвращает результат IsASecondaryPass с аргументами View.StereoPass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает IsASecondaryPass(View.StereoPass)
```

<a id="sym-1354448"></a>

## RDG_TEXTURE_ACCESS

Source/Runtime/Engine/Private/StereoRendering.cpp, строка 33 · function

```
FRenderTextureDeprecationPass, RDG_TEXTURE_ACCESS(SrcTexture,ERHIAccess::SRVGraphics)
```

Границы Ctags с фрагментами · строки 33–53

```
41 Объявляет — FRenderTextureDeprecationPass* Pass = GraphBuilder.AllocParameters<FRenderTextureDeprecationPass>();
42 Записывает в Pass->SrcTexture значение SrcTexture
43 Записывает в Pass->RenderTargets[0] значение FRenderTargetBinding(BackBuffer, ERenderTargetLoadAction::ELoad)
44 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("IStereoRendering_RenderTexture_DeprecationStub"), Pass, ERDGPassFlags::Raster, [this, Pass, WindowSize](FRHICommandListImmediate& RHICmdList) { PRAGMA_DISABLE_DEPRECATION_WARNINGS RenderTexture_RenderThread(RHICmdList, Pass->RenderTargets[0].GetTexture() ? Pass->RenderTargets[0].GetTexture()->GetRHI() : nullptr, Pass->SrcTexture.GetTexture() ? Pass->SrcTexture.GetTexture()->GetRHI() : nullptr, FVector2D(WindowSize)); PRAGMA_ENABLE_DEPRECATION_WARNINGS })
```

<a id="sym-1354449"></a>

## RDG_TEXTURE_ACCESS::__anonc4c5fae80102

Source/Runtime/Engine/Private/StereoRendering.cpp, строка 45 · function

```
RDG_TEXTURE_ACCESS::__anonc4c5fae80102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST с фрагментами · строки 45–52

```
44 Захват лямбды — [this, Pass, WindowSize]
46 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RenderTexture_RenderThread(RHICmdList, Pass->RenderTargets[0].GetTexture() ? Pass->RenderTargets[0].GetTexture()->GetRHI() : nullptr, Pass->SrcTexture.GetTexture() ? Pass->SrcTexture.GetTexture()->GetRHI() : nullptr, FVector2D(WindowSize));
51 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1354450"></a>

## IStereoRendering::IsStartInVR

Source/Runtime/Engine/Private/StereoRendering.cpp, строка 55 · function

```
bool IStereoRendering::IsStartInVR()
```

AST · строки 55–73

```
57 Объявляет — bool bStartInVR = false;
59 Если (CVarForceStartInVR.GetValueOnAnyThread() > 0)
61   Записывает в bStartInVR значение true
63 Иначе
63   Если (IsClassLoaded<UGeneralProjectSettings>())
65     Записывает в bStartInVR значение GetDefault<UGeneralProjectSettings>()->bStartInVR
67   Иначе
69     Вызывает GConfig->GetBool(TEXT("/Script/EngineSettings.GeneralProjectSettings"), TEXT("bStartInVR"), bStartInVR, GGameIni)
72 Возвращает FParse::Param(FCommandLine::Get(), TEXT("vr")) || bStartInVR
```

<a id="sym-1354451"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStreamableAsyncLoading,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1354452"></a>

## FStreamableAsyncLoader::AddAsyncLoadRequest

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 20 · function

```
void FStreamableAsyncLoader::AddAsyncLoadRequest(const FPackagePath & InPackagePath,FStreamableAsyncLoaderRequestQueuedDelegate && InRequestQueuedDelegate,FLoadPackageAsyncDelegate && InCompletionDelegate,TAsyncLoadPriority InPriority)
```

AST · строки 20–30

```
22 Объявляет — int32 RequestID = LoadPackageAsync(InPackagePath, NAME_None /* PackageNameToCreate */, MoveTemp(InCompletionDelegate) /* InCompletionDelegate */, PKG_None /* InPackageFlags */, INDEX_NONE /* InPIEInstanceID */, InPriority /* InPackagePriority */);
28 Вызывает InRequestQueuedDelegate.ExecuteIfBound(RequestID)
29 Вызывает UE_LOGF(LogStreamableAsyncLoading, Verbose, "FStreamableAsyncLoader queued async load request [Package:%ls] [Priority: %d] [RequestID]:%d", *InPackagePath.GetDebugName(), InPriority, RequestID)
```

<a id="sym-1354453"></a>

## FStreamableAsyncLoader::StartAsyncLoadRequests

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 32 · function

```
void FStreamableAsyncLoader::StartAsyncLoadRequests()
```

AST · строки 32–35

```
33 Пустое тело функции.
```

<a id="sym-1354454"></a>

## FStreamableJustInTimeAsyncLoader::FStreamableJustInTimeAsyncLoader

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 37 · function

```
FStreamableJustInTimeAsyncLoader::FStreamableJustInTimeAsyncLoader(TWeakPtr<FStreamableHandle> InHandle)
```

AST · строки 37–46

```
38 Инициализирует — : OwningHandle(InHandle)
41 Вызывает check(IsInGameThread())
43 Ветка препроцессора — #if UE_STREAMABLE_MANAGER_PROFILING_ENABLED
44   Вызывает FStreamableManagerProfiling::OnJITLoaderCreated()
```

<a id="sym-1354455"></a>

## FStreamableJustInTimeAsyncLoader::~FStreamableJustInTimeAsyncLoader

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 48 · function

```
FStreamableJustInTimeAsyncLoader::~FStreamableJustInTimeAsyncLoader()
```

AST · строки 48–57

```
52 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
54 Ветка препроцессора — #if UE_STREAMABLE_MANAGER_PROFILING_ENABLED
55   Вызывает FStreamableManagerProfiling::OnJITLoaderDestroyed()
```

<a id="sym-1354456"></a>

## FStreamableJustInTimeAsyncLoader::AddAsyncLoadRequest

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 59 · function

```
void FStreamableJustInTimeAsyncLoader::AddAsyncLoadRequest(const FPackagePath & InPackagePath,FStreamableAsyncLoaderRequestQueuedDelegate && InRequestQueuedDelegate,FLoadPackageAsyncDelegate && InCompletionDelegate,TAsyncLoadPriority InPriority)
```

AST · строки 59–67

```
62 Вызывает check(IsInGameThread())
65 Вызывает AsyncLoadRequests.Enqueue(InPackagePath, MoveTemp(InRequestQueuedDelegate), MoveTemp(InCompletionDelegate))
66 Вызывает TotalRemainingRequests.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1354457"></a>

## FStreamableJustInTimeAsyncLoader::StartAsyncLoadRequests

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 69 · function

```
void FStreamableJustInTimeAsyncLoader::StartAsyncLoadRequests()
```

AST · строки 69–120

```
71 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamableJustInTimeAsyncLoader::StartAsyncLoadRequests)
74 Вызывает check(IsInGameThread())
76 Если (AsyncLoadRequests.IsEmpty())
78   Завершает вызов без значения
81 Вызывает UE_CLOGF(OwningHandle.IsValid(), LogStreamableAsyncLoading, Verbose, "FStreamableJustInTimeAsyncLoader [%ls] started processing async load requests", *OwningHandle.Pin()->GetDebugName())
83 Вызывает check(!ProgressDelegate.IsValid())
84 Если (!ProgressDelegate.IsValid())
87   Объявляет — TSharedRef<IStreamableAsyncLoader> SharedThisRef = AsShared();
88   Записывает в ProgressDelegate значение MakeShared<FLoadPackageAsyncProgressDelegate>(FLoadPackageAsyncProgressDelegate::DelegateType::CreateLambda([SharedThisRef](FLoadPackageAsyncProgressParams& InParams) { // Can be called on game thread (for EAsyncLoadingProgress::FullyLoaded) or async loading thread (for EAsyncLoadingProgress::Serialized && EAsyncLoadingProgress::Failed). static_cast<FStreamableJustInTimeAsyncLoader&>(SharedThisRef.Get()).MakeProgress(InParams); }), // Only listen to Serialized, Fully Loaded, or Failed progress to chain requests. FLoadPackageAsyncProgressDelegate::BuildMask(EAsyncLoadingProgress::Serialized, EAsyncLoadingProgress::FullyLoaded, EAsyncLoadingProgress::Failed))
97 Вызывает UpdateHandleState()
99 Объявляет — const float ToBatch = GStreamableJITAsyncLoadingInitialBatchingFactor * AsyncLoadRequests.Num();
100 Объявляет — int32 InitialBatchSize = FMath::Max(FMath::CeilToInt(ToBatch), 1);
103 Объявляет — TArray<FStreamableJITAsyncLoadRequest> InitialBatchRequests;
104 Вызывает InitialBatchRequests.Reserve(InitialBatchSize)
105 Цикл с условием — while(InitialBatchSize > 0)
107   Объявляет — FStreamableJITAsyncLoadRequest AsyncLoadRequest;
108   Если (!AsyncLoadRequests.Dequeue(AsyncLoadRequest))
110     Выходит из ближайшего цикла или switch — break;
112   Вызывает InitialBatchRequests.Emplace(MoveTemp(AsyncLoadRequest))
113   Операция — --InitialBatchSize
116 Перебор — for (const FStreamableJITAsyncLoadRequest& Request : InitialBatchRequests)
118   Вызывает KickLoadingRequest(Request)
```

<a id="sym-1354458"></a>

## FStreamableJustInTimeAsyncLoader::StartAsyncLoadRequests::__anon3013e8ad0102

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 89 · function

```
FStreamableJustInTimeAsyncLoader::StartAsyncLoadRequests::__anon3013e8ad0102(FLoadPackageAsyncProgressParams& InParams)
```

Лямбда AST · строки 89–92

```
88 Захват лямбды — [SharedThisRef]
91 Вызывает static_cast<FStreamableJustInTimeAsyncLoader&>(SharedThisRef.Get()).MakeProgress(InParams)
```

<a id="sym-1354459"></a>

## FStreamableJustInTimeAsyncLoader::MakeProgress

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 122 · function

```
void FStreamableJustInTimeAsyncLoader::MakeProgress(const FLoadPackageAsyncProgressParams & InParams)
```

AST · строки 122–162

```
124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamableJustInTimeAsyncLoader::MakeProgress)
126 Выбор ветви — switch (InParams.ProgressType)
128   Ветка EAsyncLoadingProgress::Serialized
129   Ветка EAsyncLoadingProgress::Failed
132     Вызывает check(IsInAsyncLoadingThread())
133     Если (!bIsCancelled.load(std::memory_order_relaxed))
136       Если (!KickNextLoadingRequest())
138         Вызывает Cleanup()
141     Иначе
143       Вызывает Cleanup()
145     Выходит из ближайшего цикла или switch — break;
147   Ветка EAsyncLoadingProgress::FullyLoaded
150     Вызывает check(IsInGameThread())
153     Вызывает UpdateHandleState()
154     Выходит из ближайшего цикла или switch — break;
156   Ветка default
158     Вызывает checkf(0, TEXT("Unexpected async loading progress type '%d'"), EnumToUnderlyingType(InParams.ProgressType))
159     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1354460"></a>

## FStreamableJustInTimeAsyncLoader::KickNextLoadingRequest

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 164 · function

```
bool FStreamableJustInTimeAsyncLoader::KickNextLoadingRequest()
```

AST · строки 164–176

```
166 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamableJustInTimeAsyncLoader::KickNextLoadingRequest)
168 Объявляет — FStreamableJITAsyncLoadRequest AsyncLoadRequest;
169 Если (AsyncLoadRequests.Dequeue(AsyncLoadRequest))
171   Вызывает KickLoadingRequest(AsyncLoadRequest)
172   Возвращает true
175 Возвращает false
```

<a id="sym-1354461"></a>

## FStreamableJustInTimeAsyncLoader::KickLoadingRequest

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 178 · function

```
void FStreamableJustInTimeAsyncLoader::KickLoadingRequest(const FStreamableJITAsyncLoadRequest & AsyncLoadRequest)
```

AST · строки 178–191

```
180 Объявляет — const int32 LoadPriority = Priority.load(std::memory_order_relaxed);
181 Объявляет — FLoadPackageAsyncOptionalParams LoadPackageAsyncOptionalParams = { .CompletionDelegate = MakeUnique<FLoadPackageAsyncDelegate>(AsyncLoadRequest.CompletionDelegate), .ProgressDelegate = ProgressDelegate, .PackagePriority = LoadPriority // Queue using updated priorities. };
187 Объявляет — int32 RequestID = LoadPackageAsync(AsyncLoadRequest.PackagePath, MoveTemp(LoadPackageAsyncOptionalParams));
188 Вызывает AsyncLoadRequest.RequestQueuedDelegate.ExecuteIfBound(RequestID)
189 Вызывает UE_LOGF(LogStreamableAsyncLoading, Verbose, "FStreamableJustInTimeAsyncLoader queued async load request [Package:%ls] [Priority: %d] [RequestID]:%d", *AsyncLoadRequest.PackagePath.GetDebugName(), LoadPriority, RequestID)
190 Вызывает TotalRemainingRequests.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1354462"></a>

## FStreamableJustInTimeAsyncLoader::UpdateHandleState

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 193 · function

```
void FStreamableJustInTimeAsyncLoader::UpdateHandleState()
```

AST · строки 193–214

```
196 Вызывает check(IsInGameThread())
198 Если (TSharedPtr<FStreamableHandle> Handle = OwningHandle.Pin())
200   Если (Handle->IsUsingJustInTimeAsyncLoader())
203     Записывает в Priority значение Handle->GetPriority()
205   Иначе
207     Вызывает Cancel()
210 Иначе
212   Вызывает Cancel()
```

<a id="sym-1354463"></a>

## FStreamableJustInTimeAsyncLoader::Cancel

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 216 · function

```
void FStreamableJustInTimeAsyncLoader::Cancel()
```

AST · строки 216–230

```
219 Вызывает check(IsInGameThread())
221 Вызывает UE_CLOGF(OwningHandle.IsValid(), LogStreamableAsyncLoading, Verbose, "FStreamableJustInTimeAsyncLoader [%ls] flagging for cancel [Remaining:%d]", *OwningHandle.Pin()->GetDebugName(), TotalRemainingRequests.load(std::memory_order_relaxed))
225 Ветка препроцессора — #if UE_STREAMABLE_MANAGER_PROFILING_ENABLED
226   Вызывает FStreamableManagerProfiling::OnStreamablesCancelled(TotalRemainingRequests.load(std::memory_order_relaxed))
229 Вызывает bIsCancelled.store(true, std::memory_order_relaxed)
```

<a id="sym-1354464"></a>

## FStreamableJustInTimeAsyncLoader::Cleanup

Source/Runtime/Engine/Private/StreamableAsyncLoader.cpp, строка 232 · function

```
void FStreamableJustInTimeAsyncLoader::Cleanup()
```

AST · строки 232–240

```
235 Вызывает check(IsInAsyncLoadingThread())
237 Вызывает UE_CLOGF(!AsyncLoadRequests.IsEmpty(), LogStreamableAsyncLoading, Verbose, "FStreamableJustInTimeAsyncLoader cancelled %d requests", TotalRemainingRequests.load(std::memory_order_relaxed))
239 Записывает в ProgressDelegate значение nullptr
```

<a id="sym-1354465"></a>

## IStreamableAsyncLoader::~IStreamableAsyncLoader

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 21 · prototype

```
IStreamableAsyncLoader::~IStreamableAsyncLoader()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1354466"></a>

## IStreamableAsyncLoader::AddAsyncLoadRequest

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 30 · prototype

```
void IStreamableAsyncLoader::AddAsyncLoadRequest(const FPackagePath & InPackagePath,FStreamableAsyncLoaderRequestQueuedDelegate && InRequestQueuedDelegate,FLoadPackageAsyncDelegate && InCompletionDelegate,TAsyncLoadPriority InPriority)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1354467"></a>

## IStreamableAsyncLoader::StartAsyncLoadRequests

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 35 · prototype

```
void IStreamableAsyncLoader::StartAsyncLoadRequests()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1354468"></a>

## FStreamableAsyncLoader::AddAsyncLoadRequest

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 45 · prototype

```
void FStreamableAsyncLoader::AddAsyncLoadRequest(const FPackagePath & InPackagePath,FStreamableAsyncLoaderRequestQueuedDelegate && InRequestQueuedDelegate,FLoadPackageAsyncDelegate && InCompletionDelegate,TAsyncLoadPriority InPriority)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354452)

Комментарий исходника

```
Begin IStreamableAsyncLoader interface.
```

<a id="sym-1354469"></a>

## FStreamableAsyncLoader::StartAsyncLoadRequests

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 46 · prototype

```
void FStreamableAsyncLoader::StartAsyncLoadRequests()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354453)

<a id="sym-1354470"></a>

## FStreamableJustInTimeAsyncLoader::FStreamableJustInTimeAsyncLoader

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 57 · prototype

```
FStreamableJustInTimeAsyncLoader::FStreamableJustInTimeAsyncLoader(TWeakPtr<FStreamableHandle> Handle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354454)

<a id="sym-1354471"></a>

## FStreamableJustInTimeAsyncLoader::AddAsyncLoadRequest

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 61 · prototype

```
void FStreamableJustInTimeAsyncLoader::AddAsyncLoadRequest(const FPackagePath & InPackagePath,FStreamableAsyncLoaderRequestQueuedDelegate && InRequestQueuedDelegate,FLoadPackageAsyncDelegate && InCompletionDelegate,TAsyncLoadPriority InPriority)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354456)

Комментарий исходника

```
Begin IStreamableAsyncLoader interface.
```

<a id="sym-1354472"></a>

## FStreamableJustInTimeAsyncLoader::StartAsyncLoadRequests

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 62 · prototype

```
void FStreamableJustInTimeAsyncLoader::StartAsyncLoadRequests()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354457)

<a id="sym-1354473"></a>

## FStreamableJustInTimeAsyncLoader::MakeProgress

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 75 · prototype

```
void FStreamableJustInTimeAsyncLoader::MakeProgress(const FLoadPackageAsyncProgressParams & InParams)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354459)

Комментарий исходника

```
Can be called on game thread or async loading thread.
```

<a id="sym-1354474"></a>

## FStreamableJustInTimeAsyncLoader::KickNextLoadingRequest

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 78 · prototype

```
bool FStreamableJustInTimeAsyncLoader::KickNextLoadingRequest()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354460)

Комментарий исходника

```
Can be called on game thread (for initial batch) followed by subsequent calls being made on the async loading thread.
```

<a id="sym-1354475"></a>

## FStreamableJustInTimeAsyncLoader::KickLoadingRequest

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 79 · prototype

```
void FStreamableJustInTimeAsyncLoader::KickLoadingRequest(const FStreamableJITAsyncLoadRequest & AsyncLoadRequest)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354461)

<a id="sym-1354476"></a>

## FStreamableJustInTimeAsyncLoader::UpdateHandleState

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 81 · prototype

```
void FStreamableJustInTimeAsyncLoader::UpdateHandleState()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354462)

<a id="sym-1354477"></a>

## FStreamableJustInTimeAsyncLoader::Cancel

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 83 · prototype

```
void FStreamableJustInTimeAsyncLoader::Cancel()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354463)

<a id="sym-1354478"></a>

## FStreamableJustInTimeAsyncLoader::Cleanup

Source/Runtime/Engine/Private/StreamableAsyncLoader.h, строка 84 · prototype

```
void FStreamableJustInTimeAsyncLoader::Cleanup()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354464)

<a id="sym-1354479"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStreamableManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1354480"></a>

## FStreamableDownloadCachePin::FStreamableDownloadCachePin

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 113 · prototype

```
FStreamableDownloadCachePin::FStreamableDownloadCachePin()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1354481"></a>

## FStreamableDownloadCachePin::~FStreamableDownloadCachePin

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 114 · prototype

```
FStreamableDownloadCachePin::~FStreamableDownloadCachePin()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1354482"></a>

## FStreamableDownloadCachePin::GetDebugName

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 115 · function

```
FString FStreamableDownloadCachePin::GetDebugName() const
```

Возвращает результат LexToString с аргументами ContentHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает LexToString(ContentHandle)
```

<a id="sym-1354483"></a>

## FStreamableDownloadCachePin::Release

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 116 · function

```
void FStreamableDownloadCachePin::Release()
```

Передаёт управление ContentHandle.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает ContentHandle.Reset()
```

<a id="sym-1354484"></a>

## FStreamableDownloadCachePin::IsValid

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 117 · function

```
bool FStreamableDownloadCachePin::IsValid() const
```

Возвращает результат ContentHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает ContentHandle.IsValid()
```

<a id="sym-1354485"></a>

## FStreamableDownloadCachePin::operator ==

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 118 · function

```
bool FStreamableDownloadCachePin::operator ==(FStreamableDownloadCachePin & Other) const
```

Результат определяет оператор == для левого операнда ContentHandle и правого операнда Other.ContentHandle.

AST · строки 118–121

```
120 Возвращает ContentHandle == Other.ContentHandle
```

<a id="sym-1354486"></a>

## FStreamableDelegateDelayHelper::AddDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 135 · function

```
void FStreamableDelegateDelayHelper::AddDelegate(InStreamableDelegate && Delegate,InStreamableDelegate && CancelDelegate,TSharedPtr<FStreamableHandle> AssociatedHandle)
```

AST · строки 135–145

```
137 Объявляет — FPendingDelegate* PendingDelegate = new FPendingDelegate(Forward<InStreamableDelegate>(Delegate), Forward<InStreamableDelegate>(CancelDelegate), AssociatedHandle);
140 Объявляет — UE::TScopeLock Lock(DataLock);
142 Объявляет — FPendingDelegateList& DelegatesForHandle = PendingDelegatesByHandle.FindOrAdd(AssociatedHandle);
143 Вызывает FPendingDelegateList::AddTail(PendingDelegate, PendingDelegates, DelegatesForHandle)
```

<a id="sym-1354487"></a>

## FStreamableDelegateDelayHelper::CancelDelegatesForHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 148 · function

```
void FStreamableDelegateDelayHelper::CancelDelegatesForHandle(TSharedPtr<FStreamableHandle> AssociatedHandle)
```

AST · строки 148–201

```
150 Объявляет — FPendingDelegateList PendingDelegatesToDelete;
153 Объявляет — UE::TScopeLock _(DataLock);
155 Объявляет — FPendingDelegateList* DelegatesForHandle = PendingDelegatesByHandle.Find(AssociatedHandle);
156 Если (!DelegatesForHandle)
158   Завершает вызов без значения
161 Объявляет — FPendingDelegate* CurrentNode = DelegatesForHandle->Head;
162 Цикл с условием — while (CurrentNode)
164   Объявляет — FPendingDelegate* NextNode = CurrentNode->NextByHandle;
165   Если (CurrentNode->CancelDelegate.IsBound())
168     Записывает в CurrentNode->Delegate значение CurrentNode->CancelDelegate
169     Вызывает CurrentNode->CancelDelegate.Unbind()
171   Иначе
174     Вызывает FPendingDelegateList::Unlink(CurrentNode, PendingDelegates, *DelegatesForHandle)
175     Если (PendingDelegatesToDelete.Tail)
177       Записывает в PendingDelegatesToDelete.Tail->Next значение CurrentNode
178       Записывает в PendingDelegatesToDelete.Tail значение CurrentNode
180     Иначе
182       Записывает в PendingDelegatesToDelete.Head значение PendingDelegatesToDelete.Tail = CurrentNode
184     Записывает в CurrentNode->Next значение nullptr
186   Записывает в CurrentNode значение NextNode
188 Если (!DelegatesForHandle->Head)
190   Вызывает RemovePendingDelegateInternal(AssociatedHandle)
194 Объявляет — FPendingDelegate* NodeToDelete = PendingDelegatesToDelete.Head;
195 Цикл с условием — while (NodeToDelete)
197   Объявляет — FPendingDelegate* NextNodeToDelete = NodeToDelete->Next;
198   Операция — delete NodeToDelete
199   Записывает в NodeToDelete значение NextNodeToDelete
```

<a id="sym-1354488"></a>

## FStreamableDelegateDelayHelper::FlushDelegates

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 204 · function

```
void FStreamableDelegateDelayHelper::FlushDelegates()
```

AST · строки 204–227

```
206 Если (!PendingDelegates.Head)
208   Завершает вызов без значения
211 Если (AutoRTFM::IsTransactional())
213   Вызывает ensureMsgf(false, TEXT("%hs was not expected to be called inside a transaction (it won't complete until the tx ends, so no side effects will be visible during the tx)"), __func__)
215   Вызывает AutoRTFM::OnCommit([this]() { FlushDelegates(); })
220   Завершает вызов без значения
223 Цикл с условием — while (PendingDelegates.Head)
225   Вызывает Tick(0.0f)
```

<a id="sym-1354489"></a>

## FStreamableDelegateDelayHelper::FlushDelegates::__anon02e297930102

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 216 · function

```
FStreamableDelegateDelayHelper::FlushDelegates::__anon02e297930102()
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [this]
217 Вызывает FlushDelegates()
```

<a id="sym-1354490"></a>

## FStreamableDelegateDelayHelper::Tick

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 231 · function

```
void FStreamableDelegateDelayHelper::Tick(float DeltaTime)
```

AST · строки 231–289

```
233 Если (!PendingDelegates.Head)
235   Завершает вызов без значения
238 Если (AutoRTFM::IsTransactional())
241   Вызывает AutoRTFM::OnCommit([this, DeltaTime]() { Tick(DeltaTime); })
246   Завершает вызов без значения
249 Объявляет — FPendingDelegateList DelegatesToCall;
251 Объявляет — UE::TScopeLock Lock(DataLock);
253 Объявляет — FPendingDelegate* CurrentNode = PendingDelegates.Head;
254 Цикл с условием — while (CurrentNode)
256   Объявляет — FPendingDelegate* NextNode = CurrentNode->Next;
257   Если (--CurrentNode->DelayFrames <= 0)
260     Объявляет — FPendingDelegateList* DelegatesForHandle = PendingDelegatesByHandle.Find(CurrentNode->RelatedHandle);
261     Вызывает check(DelegatesForHandle)
262     Вызывает FPendingDelegateList::Unlink(CurrentNode, PendingDelegates, *DelegatesForHandle)
263     Если (DelegatesToCall.Tail)
265       Записывает в DelegatesToCall.Tail->Next значение CurrentNode
266       Записывает в DelegatesToCall.Tail значение CurrentNode
268     Иначе
270       Записывает в DelegatesToCall.Head значение DelegatesToCall.Tail = CurrentNode
272     Если (!DelegatesForHandle->Head)
274       Вызывает RemovePendingDelegateInternal(CurrentNode->RelatedHandle)
277   Записывает в CurrentNode значение NextNode
281 Объявляет — FPendingDelegate* DelegateToCall = DelegatesToCall.Head;
282 Цикл с условием — while (DelegateToCall)
284   Объявляет — FPendingDelegate* NextDelegateToCall = DelegateToCall->Next;
285   Вызывает DelegateToCall->Delegate.ExecuteIfBound(DelegateToCall->RelatedHandle)
286   Операция — delete DelegateToCall
287   Записывает в DelegateToCall значение NextDelegateToCall
```

<a id="sym-1354491"></a>

## FStreamableDelegateDelayHelper::Tick::__anon02e297930202

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 242 · function

```
FStreamableDelegateDelayHelper::Tick::__anon02e297930202()
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — [this, DeltaTime]
243 Вызывает Tick(DeltaTime)
```

<a id="sym-1354492"></a>

## FStreamableDelegateDelayHelper::GetTickableTickType

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 291 · function

```
ETickableTickType FStreamableDelegateDelayHelper::GetTickableTickType() const
```

AST · строки 291–294

```
293 Возвращает ETickableTickType::Always
```

<a id="sym-1354493"></a>

## FStreamableDelegateDelayHelper::IsTickableWhenPaused

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 296 · function

```
bool FStreamableDelegateDelayHelper::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 296–299

```
298 Возвращает true
```

<a id="sym-1354494"></a>

## FStreamableDelegateDelayHelper::IsTickableInEditor

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 301 · function

```
bool FStreamableDelegateDelayHelper::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 301–304

```
303 Возвращает true
```

<a id="sym-1354495"></a>

## FStreamableDelegateDelayHelper::GetStatId

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 306 · function

```
TStatId FStreamableDelegateDelayHelper::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FStreamableDelegateDelayHelper, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 306–309

```
308 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FStreamableDelegateDelayHelper, STATGROUP_Tickables)
```

<a id="sym-1354496"></a>

## FStreamableDelegateDelayHelper::FPendingDelegate::FPendingDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 334 · function

```
FStreamableDelegateDelayHelper::FPendingDelegate::FPendingDelegate(InStreamableDelegate && InDelegate,InStreamableDelegate && InCancelDelegate,TSharedPtr<FStreamableHandle> InHandle)
```

AST · строки 334–339

```
335 Инициализирует — : Delegate(Forward<InStreamableDelegate>(InDelegate)) , CancelDelegate(Forward<InStreamableDelegate>(InCancelDelegate)) , RelatedHandle(MoveTemp(InHandle)) , DelayFrames(GStreamableDelegateDelayFrames)
339 Пустое тело функции.
```

<a id="sym-1354497"></a>

## FStreamableDelegateDelayHelper::FPendingDelegateList::Unlink

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 347 · function

```
void FStreamableDelegateDelayHelper::FPendingDelegateList::Unlink(FPendingDelegate * PendingDelegate,FPendingDelegateList & PendingDelegates,FPendingDelegateList & PendingDelegatesByHandle)
```

AST · строки 347–389

```
349 Если (PendingDelegate->Prev)
351   Записывает в PendingDelegate->Prev->Next значение PendingDelegate->Next
353 Иначе
355   Вызывает check(PendingDelegate == PendingDelegates.Head)
356   Записывает в PendingDelegates.Head значение PendingDelegate->Next
358 Если (PendingDelegate->Next)
360   Записывает в PendingDelegate->Next->Prev значение PendingDelegate->Prev
362 Иначе
364   Вызывает check(PendingDelegate == PendingDelegates.Tail)
365   Записывает в PendingDelegates.Tail значение PendingDelegate->Prev
367 Записывает в PendingDelegate->Next значение PendingDelegate->Prev = nullptr
369 Если (PendingDelegate->PrevByHandle)
371   Записывает в PendingDelegate->PrevByHandle->NextByHandle значение PendingDelegate->NextByHandle
373 Иначе
375   Вызывает check(PendingDelegate == PendingDelegatesByHandle.Head)
376   Записывает в PendingDelegatesByHandle.Head значение PendingDelegate->NextByHandle
378 Если (PendingDelegate->NextByHandle)
380   Записывает в PendingDelegate->NextByHandle->PrevByHandle значение PendingDelegate->PrevByHandle
382 Иначе
384   Вызывает check(PendingDelegate == PendingDelegatesByHandle.Tail)
385   Записывает в PendingDelegatesByHandle.Tail значение PendingDelegate->PrevByHandle
387 Записывает в PendingDelegate->NextByHandle значение PendingDelegate->PrevByHandle = nullptr
```

<a id="sym-1354498"></a>

## FStreamableDelegateDelayHelper::FPendingDelegateList::AddTail

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 391 · function

```
void FStreamableDelegateDelayHelper::FPendingDelegateList::AddTail(FPendingDelegate * PendingDelegate,FPendingDelegateList & PendingDelegates,FPendingDelegateList & PendingDelegatesByHandle)
```

AST · строки 391–420

```
393 Если (PendingDelegates.Tail)
395   Записывает в PendingDelegates.Tail->Next значение PendingDelegate
396   Записывает в PendingDelegate->Prev значение PendingDelegates.Tail
397   Записывает в PendingDelegate->Next значение nullptr
398   Записывает в PendingDelegates.Tail значение PendingDelegate
400 Иначе
402   Вызывает check(!PendingDelegates.Head)
403   Записывает в PendingDelegates.Head значение PendingDelegates.Tail = PendingDelegate
404   Записывает в PendingDelegate->Next значение PendingDelegate->Prev = nullptr
407 Если (PendingDelegatesByHandle.Tail)
409   Записывает в PendingDelegatesByHandle.Tail->NextByHandle значение PendingDelegate
410   Записывает в PendingDelegate->PrevByHandle значение PendingDelegatesByHandle.Tail
411   Записывает в PendingDelegate->NextByHandle значение nullptr
412   Записывает в PendingDelegatesByHandle.Tail значение PendingDelegate
414 Иначе
416   Вызывает check(!PendingDelegatesByHandle.Head)
417   Записывает в PendingDelegatesByHandle.Head значение PendingDelegatesByHandle.Tail = PendingDelegate
418   Записывает в PendingDelegate->NextByHandle значение PendingDelegate->PrevByHandle = nullptr
```

<a id="sym-1354499"></a>

## FStreamableDelegateDelayHelper::RemovePendingDelegateInternal

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 423 · function

```
void FStreamableDelegateDelayHelper::RemovePendingDelegateInternal(TSharedPtr<FStreamableHandle> Handle)
```

AST · строки 423–432

```
426 Вызывает PendingDelegatesByHandle.Remove(Handle)
427 Если (PendingDelegatesByHandle.IsEmpty())
430   Вызывает PendingDelegatesByHandle.Empty(128)
```

<a id="sym-1354500"></a>

## FStreamableHandleContextDataBase::AllocateClassTypeId

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 443 · function

```
TStreamableHandleContextDataTypeID FStreamableHandleContextDataBase::AllocateClassTypeId()
```

AST · строки 443–450

```
445 Объявляет — static std::atomic<TStreamableHandleContextDataTypeID> TypeNum{0};
446 Объявляет — TStreamableHandleContextDataTypeID Result = TypeNum++;
448 Вызывает checkf(Result != TStreamableHandleContextDataTypeIDInvalid, TEXT("Overflow in TypeNum: too many TStreamableHandleContextData subclasses. Change the TStreamableHandleContextDataTypeID typedef if more subclasses are needed."))
449 Возвращает Result
```

<a id="sym-1354501"></a>

## UE::StreamableManager::Private::FDownloadContext::IsStarted

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 464 · function

```
bool UE::StreamableManager::Private::FDownloadContext::IsStarted() const
```

AST · строки 464–467

```
466 Возвращает !InstallRequest.IsNone()
```

<a id="sym-1354502"></a>

## UE::StreamableManager::Private::FDownloadContext::~FDownloadContext

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 469 · function

```
UE::StreamableManager::Private::FDownloadContext::~FDownloadContext()
```

Передаёт управление InstallRequest.Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 469–472

```
471 Вызывает InstallRequest.Cancel()
```

<a id="sym-1354503"></a>

## UE::StreamableManager::Private::FDownloadContext::Cancel

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 474 · function

```
void UE::StreamableManager::Private::FDownloadContext::Cancel(const TSharedRef<FStreamableHandle> & OwningHandle)
```

AST · строки 474–486

```
476 Если (IsStarted())
479   Вызывает InstallRequest.Cancel()
481 Иначе
484   Записывает в OwningHandle->DownloadContext значение nullptr
```

<a id="sym-1354504"></a>

## UE::StreamableManager::Private::FDownloadContext::CompleteLoad

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 488 · function

```
void UE::StreamableManager::Private::FDownloadContext::CompleteLoad(const TSharedRef<FStreamableHandle> & OwningHandle)
```

AST · строки 488–495

```
490 Вызывает OwningHandle->CompleteLoad()
491 Если (OwningHandle->bReleaseWhenLoaded)
493   Вызывает OwningHandle->ReleaseHandle()
```

<a id="sym-1354505"></a>

## UE::StreamableManager::Private::FDownloadContext::CompleteLoad

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 497 · function

```
void UE::StreamableManager::Private::FDownloadContext::CompleteLoad(const TSharedRef<FStreamableHandle> & OwningHandle,UE::UnifiedError::FError && Error)
```

AST · строки 497–501

```
499 Вызывает OwningHandle->SetError(MoveTemp(Error))
500 Вызывает CompleteLoad(OwningHandle)
```

<a id="sym-1354506"></a>

## UE::StreamableManager::Private::FDownloadContext::Start

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 503 · function

```
void UE::StreamableManager::Private::FDownloadContext::Start(const TSharedRef<FStreamableHandle> & OwningHandle)
```

AST · строки 503–564

```
505 Если (!InstallRequest.IsNone())
507   Вызывает checkf(false, TEXT("IAD install already started"))
508   Завершает вызов без значения
511 Объявляет — UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore();
512 Если (!IoStore)
514   Вызывает CompleteLoad(OwningHandle, ::StreamableManager::IoStoreNotFound())
515   Записывает в OwningHandle->DownloadContext значение nullptr
516   Завершает вызов без значения
519 Объявляет — UE::IoStore::FOnDemandInstallArgs InstallArgs;
520 Вызывает InstallArgs.PackageIds.Reserve(OwningHandle->RequestedAssets.Num())
521 Вызывает Algo::Transform(OwningHandle->RequestedAssets, InstallArgs.PackageIds, [](const FSoftObjectPath& AssetPath) { return FPackageId::FromName(AssetPath.GetLongPackageFName()); })
526 Вызывает check(OwningHandle->DownloadCachePin)
527 Записывает в InstallArgs.ContentHandle значение OwningHandle->DownloadCachePin.ContentHandle
529 Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::CallbackOnGameThread
530 Если (bInstallSoftReferences)
532   Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::InstallSoftReferences
534 Если (bAllowMissingDependencies)
536   Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::AllowMissingDependencies
539 Записывает в InstallArgs.Priority значение Priority
542 Записывает в InstallRequest значение IoStore->Install(MoveTemp(InstallArgs), [WeakOwningHandle = OwningHandle.ToWeakPtr(), DebugString = OwningHandle->GetDebugName()](UE::IoStore::FOnDemandInstallResult&& OnDemandInstallResult) { TSharedPtr<FStreamableHandle> OwningHandle = WeakOwningHandle.Pin(); if (OwningHandle && OwningHandle->DownloadContext) { OwningHandle->DownloadContext->OnInstallComplete(OwningHandle.ToSharedRef(), MoveTemp(OnDemandInstallResult)); } else { UE_LOGF(LogStreamableManager, Warning, "Owning handle was cleaned up before completion event was run. Owning handle name %ls", *DebugString); } }, [WeakOwningHandle = OwningHandle.ToWeakPtr()](const UE::IoStore::FOnDemandInstallProgress& InProgress) { TSharedPtr<FStreamableHandle> OwningHandle = WeakOwningHandle.Pin(); if (OwningHandle && OwningHandle->DownloadContext) { OwningHandle->DownloadContext->OnInstallProgress(OwningHandle.ToSharedRef(), InProgress); } } )
```

<a id="sym-1354507"></a>

## UE::StreamableManager::Private::FDownloadContext::Start::__anon02e297930302

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 522 · function

```
UE::StreamableManager::Private::FDownloadContext::Start::__anon02e297930302(const FSoftObjectPath& AssetPath)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — []
523 Возвращает FPackageId::FromName(AssetPath.GetLongPackageFName())
```

<a id="sym-1354508"></a>

## UE::StreamableManager::Private::FDownloadContext::Start::__anon02e297930402

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 544 · function

```
UE::StreamableManager::Private::FDownloadContext::Start::__anon02e297930402(UE::IoStore::FOnDemandInstallResult&& OnDemandInstallResult)
```

Лямбда AST · строки 544–554

```
543 Захват лямбды — [WeakOwningHandle = OwningHandle.ToWeakPtr(), DebugString = OwningHandle->GetDebugName()]
545 Объявляет — TSharedPtr<FStreamableHandle> OwningHandle = WeakOwningHandle.Pin();
546 Если (OwningHandle && OwningHandle->DownloadContext)
548   Вызывает OwningHandle->DownloadContext->OnInstallComplete(OwningHandle.ToSharedRef(), MoveTemp(OnDemandInstallResult))
550 Иначе
552   Вызывает UE_LOGF(LogStreamableManager, Warning, "Owning handle was cleaned up before completion event was run. Owning handle name %ls", *DebugString)
```

<a id="sym-1354509"></a>

## UE::StreamableManager::Private::FDownloadContext::Start::__anon02e297930502

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 556 · function

```
UE::StreamableManager::Private::FDownloadContext::Start::__anon02e297930502(const UE::IoStore::FOnDemandInstallProgress& InProgress)
```

Лямбда AST · строки 556–562

```
555 Захват лямбды — [WeakOwningHandle = OwningHandle.ToWeakPtr()]
557 Объявляет — TSharedPtr<FStreamableHandle> OwningHandle = WeakOwningHandle.Pin();
558 Если (OwningHandle && OwningHandle->DownloadContext)
560   Вызывает OwningHandle->DownloadContext->OnInstallProgress(OwningHandle.ToSharedRef(), InProgress)
```

<a id="sym-1354510"></a>

## UE::StreamableManager::Private::FDownloadContext::OnInstallComplete

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 566 · function

```
void UE::StreamableManager::Private::FDownloadContext::OnInstallComplete(const TSharedRef<FStreamableHandle> & OwningHandle,UE::IoStore::FOnDemandInstallResult && OnDemandInstallResult)
```

AST · строки 566–597

```
569 Объявляет — TUniquePtr<FDownloadContext> Self = MoveTemp(OwningHandle->DownloadContext);
570 Записывает в OwningHandle->DownloadContext значение nullptr
572 Если (!OnDemandInstallResult.IsOk())
574   Если (OwningHandle->WasCanceled() && UE::Core::IsCancellationError(OnDemandInstallResult.Error.GetValue()))
576     Вызывает CompleteLoad(OwningHandle)
578   Иначе
580     Вызывает CompleteLoad(OwningHandle, MoveTemp(OnDemandInstallResult.Error.GetValue()))
583   Завершает вызов без значения
586 Если (bDownloadOnly)
588   Вызывает CompleteLoad(OwningHandle)
589   Завершает вызов без значения
592 Если (OwningHandle->OwningManager)
595   Вызывает OwningHandle->OwningManager->StartHandleRequests(OwningHandle->AsShared())
```

<a id="sym-1354511"></a>

## UE::StreamableManager::Private::FDownloadContext::OnInstallProgress

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 599 · function

```
void UE::StreamableManager::Private::FDownloadContext::OnInstallProgress(const TSharedRef<FStreamableHandle> & OwningHandle,const UE::IoStore::FOnDemandInstallProgress & InProgress)
```

AST · строки 599–607

```
601 Записывает в InstallProgress значение InProgress
603 Если (OwningHandle->OwningManager)
605   Вызывает OwningHandle->CallUpdateDelegate()
```

<a id="sym-1354512"></a>

## FStreamableHandle::FStreamableHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 611 · function

```
FStreamableHandle::FStreamableHandle(FPrivateToken,UE::FSourceLocation && InLocation)
```

AST · строки 611–627

```
612 Инициализирует — : Location(MoveTemp(InLocation)) , Priority(0) , StreamablesLoading(0) , OwningManager(nullptr) #if WITH_EDITOR , CookLoadType(ECookLoadType::Unspecified) #endif , bLoadStarted(false) , bLoadCompleted(false) , bReleased(false) , bCanceled(false) , bStalled(false) , bReleaseWhenLoaded(false) , bIsCombinedHandle(false)
626 Пустое тело функции.
```

<a id="sym-1354513"></a>

## FStreamableHandle::BindCompleteDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 629 · function

```
bool FStreamableHandle::BindCompleteDelegate(FStreamableDelegateWithHandle NewDelegate)
```

AST · строки 629–639

```
631 Если (!IsLoadingInProgress())
634   Возвращает false
637 Записывает в CompleteDelegate значение MoveTemp(NewDelegate)
638 Возвращает true
```

<a id="sym-1354514"></a>

## FStreamableHandle::BindCompleteDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 641 · function

```
bool FStreamableHandle::BindCompleteDelegate(FStreamableDelegate NewDelegate)
```

AST · строки 641–651

```
643 Если (!IsLoadingInProgress())
646   Возвращает false
649 Возвращает BindCompleteDelegate( UE::StreamableManager::Private::WrapDelegate(MoveTemp(NewDelegate)))
```

<a id="sym-1354515"></a>

## FStreamableHandle::BindCancelDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 653 · function

```
bool FStreamableHandle::BindCancelDelegate(FStreamableDelegateWithHandle NewDelegate)
```

AST · строки 653–663

```
655 Если (!IsLoadingInProgress())
658   Возвращает false
661 Записывает в CancelDelegate значение MoveTemp(NewDelegate)
662 Возвращает true
```

<a id="sym-1354516"></a>

## FStreamableHandle::BindCancelDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 665 · function

```
bool FStreamableHandle::BindCancelDelegate(FStreamableDelegate NewDelegate)
```

AST · строки 665–675

```
667 Если (!IsLoadingInProgress())
670   Возвращает false
673 Возвращает BindCancelDelegate( UE::StreamableManager::Private::WrapDelegate(MoveTemp(NewDelegate)))
```

<a id="sym-1354517"></a>

## FStreamableHandle::BindUpdateDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 677 · function

```
bool FStreamableHandle::BindUpdateDelegate(FStreamableUpdateDelegate NewDelegate)
```

AST · строки 677–687

```
679 Если (!IsLoadingInProgress())
682   Возвращает false
685 Записывает в UpdateDelegate значение MoveTemp(NewDelegate)
686 Возвращает true
```

<a id="sym-1354518"></a>

## FStreamableHandle::WaitUntilComplete

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 689 · function

```
EAsyncPackageState::Type FStreamableHandle::WaitUntilComplete(float Timeout,bool bStartStalledHandles)
```

AST · строки 689–753

```
691 Если (HasLoadCompleted())
693   Возвращает EAsyncPackageState::Complete
697 Если (bStartStalledHandles)
699   Объявляет — TArray<TSharedRef<FStreamableHandle>> HandlesToStart;
701   Вызывает HandlesToStart.Add(AsShared())
703   Цикл — for (int32 i = 0; i < HandlesToStart.Num(); i++)
705     Объявляет — TSharedRef<FStreamableHandle> Handle = HandlesToStart[i];
707     Если (Handle->IsStalled())
710       Вызывает UE_LOGF(LogStreamableManager, Warning, "FStreamableHandle::WaitUntilComplete called on stalled handle %ls, forcing load even though resources may not have been acquired yet", *Handle->GetDebugName())
711       Вызывает Handle->StartStalledHandle()
714     Перебор — for (const TSharedPtr<FStreamableHandle>& ChildHandle : Handle->ChildHandles)
716       Если (ChildHandle.IsValid())
718         Вызывает HandlesToStart.Add(ChildHandle.ToSharedRef())
725 Если (Timeout == 0.0f && !GStreamableFlushAllAsyncLoadRequestsOnWait)
727   Ветка препроцессора — #if UE_ENABLE_STREAMABLE_JIT_ASYNC_LOADING
730     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamableManager::CancelJITLoadsRecursively)
733     Вызывает OwningManager->CancelJITLoadsRecursively(AsShared())
736   Объявляет — TArray<int32> RequestIds = OwningManager->GetAsyncLoadRequestIds(AsShared());
737   Вызывает FlushAsyncLoading(RequestIds)
738   Если (ensureMsgf(HasLoadCompletedOrStalled(), TEXT("Flushing async loading by request id did not complete loading for streamable handle %s"), *GetDebugName()))
740     Возвращает EAsyncPackageState::Complete
746 Объявляет — EAsyncPackageState::Type State = ProcessAsyncLoadingUntilComplete([this]() { return HasLoadCompletedOrStalled(); }, Timeout);
748 Если (State == EAsyncPackageState::Complete)
750   Вызывает ensureMsgf(HasLoadCompletedOrStalled() || WasCanceled(), TEXT("WaitUntilComplete failed for streamable handle %s, async loading is done but handle is not complete"), *GetDebugName())
752 Возвращает State
```

<a id="sym-1354519"></a>

## FStreamableHandle::WaitUntilComplete::__anon02e297930602

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 746 · function

```
FStreamableHandle::WaitUntilComplete::__anon02e297930602()
```

Лямбда AST · строки 746–746

```
746 Захват лямбды — [this]
746 Возвращает HasLoadCompletedOrStalled()
```

<a id="sym-1354520"></a>

## FStreamableHandle::GetDownloadCachePins

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 755 · function

```
TArray<FStreamableDownloadCachePin> FStreamableHandle::GetDownloadCachePins() const
```

AST · строки 755–777

```
757 Объявляет — TArray<FStreamableDownloadCachePin> Pins;
759 Объявляет — TArray<const FStreamableHandle*, TInlineAllocator<32>> Stack;
760 Вызывает Stack.Push(this)
762 Тело цикла — do
764   Объявляет — const FStreamableHandle* Current = Stack.Pop(EAllowShrinking::No);
765   Если (Current->DownloadCachePin.IsValid())
767     Вызывает Pins.AddUnique(Current->DownloadCachePin)
770   Перебор — for (const TSharedPtr<FStreamableHandle>& ChildHandle : Current->ChildHandles)
772     Вызывает Stack.Push(ChildHandle.Get())
762 Условие продолжения — (!Stack.IsEmpty())
776 Возвращает Pins
```

<a id="sym-1354521"></a>

## FStreamableHandle::HasLoadCompletedOrStalled

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 779 · function

```
bool FStreamableHandle::HasLoadCompletedOrStalled() const
```

AST · строки 779–797

```
782 Если (!IsCombinedHandle() && !HasLoadCompleted() && !IsStalled())
784   Возвращает false
788 Перебор — for (const TSharedPtr<FStreamableHandle>& ChildHandle : ChildHandles)
790   Если (ChildHandle.IsValid() && !ChildHandle->HasLoadCompletedOrStalled())
792     Возвращает false
796 Возвращает true
```

<a id="sym-1354522"></a>

## FStreamableHandle::IsHandleNameEmptyOrDefault

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 799 · function

```
bool FStreamableHandle::IsHandleNameEmptyOrDefault() const
```

AST · строки 799–819

```
802 Если (DebugName.IsEmpty() || DebugName.Equals(FName(NAME_None).ToString()))
804   Возвращает true
808 Если (DebugName == HandleDebugName_AssetList || DebugName == HandleDebugName_CombinedHandle)
810   Возвращает true
813 Иначе
813   Если (DebugName.StartsWith(HandleDebugName_Preloading))
815     Возвращает true
818 Возвращает false
```

<a id="sym-1354523"></a>

## FStreamableHandle::SetDebugNameIfEmptyOrDefault

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 821 · function

```
void FStreamableHandle::SetDebugNameIfEmptyOrDefault(const FString & NewName)
```

AST · строки 821–827

```
823 Если (IsHandleNameEmptyOrDefault())
825   Записывает в DebugName значение NewName
```

<a id="sym-1354524"></a>

## FStreamableHandle::SetPriority

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 829 · function

```
void FStreamableHandle::SetPriority(TAsyncLoadPriority InPriority)
```

Выполняет присваивание Priority из InPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 829–832

```
831 Записывает в Priority значение InPriority
```

<a id="sym-1354525"></a>

## FStreamableHandle::GetDownloadPriority

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 834 · function

```
TOptional<FStreamableDownloadPriority> FStreamableHandle::GetDownloadPriority() const
```

AST · строки 834–842

```
836 Если (IsActive() && DownloadContext)
838   Возвращает DownloadContext->Priority
841 Возвращает {}
```

<a id="sym-1354526"></a>

## FStreamableHandle::SetDownloadPriority

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 844 · function

```
bool FStreamableHandle::SetDownloadPriority(FStreamableDownloadPriority InPriority)
```

AST · строки 844–854

```
846 Если (IsActive() && DownloadContext)
848   Записывает в DownloadContext->Priority значение InPriority
849   Вызывает DownloadContext->InstallRequest.UpdatePriority(DownloadContext->Priority)
850   Возвращает true
853 Возвращает false
```

<a id="sym-1354527"></a>

## FStreamableHandle::GetRequestedAssets

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 856 · function

```
void FStreamableHandle::GetRequestedAssets(TArray<FSoftObjectPath> & AssetList,bool bIncludeChildren) const
```

AST · строки 856–876

```
858 Записывает в AssetList значение RequestedAssets
862 Если (bIncludeChildren)
864   Перебор — for (const TSharedPtr<FStreamableHandle>& ChildHandle : ChildHandles)
866     Объявляет — TArray<FSoftObjectPath> ChildAssetList;
868     Вызывает ChildHandle->GetRequestedAssets(ChildAssetList)
870     Перебор — for (const FSoftObjectPath& ChildRef : ChildAssetList)
872       Вызывает AssetList.AddUnique(ChildRef)
```

<a id="sym-1354528"></a>

## FStreamableHandle::GetLoadedAsset

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 878 · function

```
UObject * FStreamableHandle::GetLoadedAsset() const
```

AST · строки 878–890

```
880 Объявляет — TArray<UObject *> LoadedAssets;
882 Вызывает GetLoadedAssets(LoadedAssets)
884 Если (LoadedAssets.Num() > 0)
886   Возвращает LoadedAssets[0]
889 Возвращает nullptr
```

<a id="sym-1354529"></a>

## FStreamableHandle::GetLoadedAssets

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 892 · function

```
void FStreamableHandle::GetLoadedAssets(TArray<UObject * > & LoadedAssets) const
```

AST · строки 892–898

```
894 Вызывает ForEachLoadedAsset([&LoadedAssets](UObject* LoadedAsset) { LoadedAssets.Add(LoadedAsset); })
```

<a id="sym-1354530"></a>

## FStreamableHandle::GetLoadedAssets::__anon02e297930702

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 895 · function

```
FStreamableHandle::GetLoadedAssets::__anon02e297930702(UObject* LoadedAsset)
```

Лямбда AST · строки 895–897

```
894 Захват лямбды — [&LoadedAssets]
896 Вызывает LoadedAssets.Add(LoadedAsset)
```

<a id="sym-1354531"></a>

## FStreamableHandle::GetLoadedCount

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 900 · function

```
void FStreamableHandle::GetLoadedCount(int32 & LoadedCount,int32 & RequestedCount) const
```

AST · строки 900–916

```
902 Записывает в RequestedCount значение RequestedAssets.Num()
903 Записывает в LoadedCount значение RequestedCount - StreamablesLoading
906 Перебор — for (const TSharedPtr<FStreamableHandle>& ChildHandle : ChildHandles)
908   Объявляет — int32 ChildRequestedCount = 0;
909   Объявляет — int32 ChildLoadedCount = 0;
911   Вызывает ChildHandle->GetLoadedCount(ChildLoadedCount, ChildRequestedCount)
913   Обновляет LoadedCount операцией += с ChildLoadedCount
914   Обновляет RequestedCount операцией += с ChildRequestedCount
```

<a id="sym-1354532"></a>

## FStreamableHandle::GetProgress

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 918 · function

```
float FStreamableHandle::GetProgress(EStreamableProgressType Type) const
```

AST · строки 918–968

```
920 Если (Type == EStreamableProgressType::Load)
922   Если (HasLoadCompleted())
924     Возвращает 1.0f
927   Объявляет — int32 Loaded, Total;
929   Вызывает GetLoadedCount(Loaded, Total)
931   Возвращает (float)Loaded / Total
934 Объявляет — int32 DownloadCount = 0;
935 Объявляет — float TotalProgress = 0.0f;
937 Объявляет — TArray<const FStreamableHandle*, TInlineAllocator<32>> Stack;
938 Вызывает Stack.Push(this)
940 Тело цикла — do
942   Объявляет — const FStreamableHandle* Current = Stack.Pop(EAllowShrinking::No);
943   Если (Current->DownloadContext)
945     Операция — ++DownloadCount
946     Если (Type == EStreamableProgressType::DownloadRelative)
948       Обновляет TotalProgress операцией += с Current->DownloadContext->InstallProgress.GetRelativeProgress()
950     Иначе
952       Обновляет TotalProgress операцией += с Current->DownloadContext->InstallProgress.GetAbsoluteProgress()
956   Перебор — for (const TSharedPtr<FStreamableHandle>& ChildHandle : Current->ChildHandles)
958     Вызывает Stack.Push(ChildHandle.Get())
940 Условие продолжения — (!Stack.IsEmpty())
962 Если (DownloadCount > 0)
964   Возвращает TotalProgress / DownloadCount
967 Возвращает 1.0f
```

<a id="sym-1354533"></a>

## FStreamableHandle::GetOwningManager

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 970 · function

```
FStreamableManager * FStreamableHandle::GetOwningManager() const
```

AST · строки 970–979

```
972 Вызывает check(IsInGameThread())
974 Если (IsActive())
976   Возвращает OwningManager
978 Возвращает nullptr
```

<a id="sym-1354534"></a>

## FStreamableHandle::CancelHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 981 · function

```
void FStreamableHandle::CancelHandle()
```

AST · строки 981–1063

```
983 Вызывает check(IsInGameThread())
985 Если (bCanceled || !OwningManager)
988   Завершает вызов без значения
991 Объявляет — TSharedRef<FStreamableHandle> SharedThis = AsShared();
992 Если (bLoadCompleted || bReleased)
995   Если (StreamableDelegateDelayHelper)
997     Вызывает StreamableDelegateDelayHelper->CancelDelegatesForHandle(SharedThis)
1000   Если (!bReleased)
1002     Вызывает ReleaseHandle()
1005   Записывает в bCanceled значение true
1006   Вызывает NotifyParentsOfCancellation()
1007   Завершает вызов без значения
1010 Записывает в bCanceled значение true
1011 Вызывает NotifyParentsOfCancellation()
1013 Вызывает ExecuteDelegate(MoveTemp(CancelDelegate), SharedThis)
1014 Вызывает UnbindDelegates()
1018 Если (bLoadStarted)
1020   Перебор — for (const FSoftObjectPath& AssetRef : RequestedAssets)
1022     Вызывает OwningManager->RemoveReferencedAsset(AssetRef, SharedThis)
1026 Записывает в bUseJustInTimeAsyncLoader значение false
1028 Если (DownloadContext)
1031   Вызывает DownloadContext->Cancel(AsShared())
1035 Вызывает OwningManager->ManagedActiveHandles.Remove(SharedThis)
1038 Перебор — for (TSharedPtr<FStreamableHandle>& ChildHandle : ChildHandles)
1040   Вызывает ChildHandle->ParentHandles.Remove(SharedThis)
1043 Вызывает ChildHandles.Empty()
1044 Записывает в CompletedChildCount значение 0
1045 Записывает в CanceledChildCount значение 0
1047 Записывает в OwningManager значение nullptr
1049 Если (ParentHandles.Num() > 0)
1052   Объявляет — TArray<TWeakPtr<FStreamableHandle>> ParentHandlesCopy = ParentHandles;
1053   Перебор — for (TWeakPtr<FStreamableHandle>& WeakHandle : ParentHandlesCopy)
1055     Объявляет — TSharedPtr<FStreamableHandle> Handle = WeakHandle.Pin();
1057     Если (Handle.IsValid())
1059       Вызывает Handle->UpdateCombinedHandle()
```

<a id="sym-1354535"></a>

## FStreamableHandle::ReleaseHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1065 · function

```
void FStreamableHandle::ReleaseHandle()
```

AST · строки 1065–1114

```
1067 Вызывает check(IsInGameThread())
1069 Если (bReleased || bCanceled)
1072   Завершает вызов без значения
1075 Вызывает check(OwningManager)
1077 Если (bLoadCompleted)
1079   Записывает в bReleased значение true
1081   Объявляет — TSharedRef<FStreamableHandle> SharedThis = AsShared();
1083   Если (bLoadStarted)
1086     Перебор — for (const FSoftObjectPath& AssetRef : RequestedAssets)
1088       Вызывает OwningManager->RemoveReferencedAsset(AssetRef, SharedThis)
1093   Вызывает OwningManager->ManagedActiveHandles.Remove(SharedThis)
1096   Перебор — for (TSharedPtr<FStreamableHandle> ChildHandle : ChildHandles)
1098     Вызывает ChildHandle->ParentHandles.Remove(SharedThis)
1101   Вызывает ChildHandles.Empty()
1102   Записывает в CompletedChildCount значение 0
1103   Записывает в CanceledChildCount значение 0
1105   Записывает в OwningManager значение nullptr
1106   Записывает в bUseJustInTimeAsyncLoader значение false
1108 Иначе
1111   Записывает в bReleaseWhenLoaded значение true
1112   Записывает в bUseJustInTimeAsyncLoader значение false
```

<a id="sym-1354536"></a>

## FStreamableHandle::StartStalledHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1116 · function

```
void FStreamableHandle::StartStalledHandle()
```

AST · строки 1116–1128

```
1118 Если (!bStalled || !IsActive())
1121   Завершает вызов без значения
1124 Вызывает check(OwningManager)
1126 Записывает в bStalled значение false
1127 Вызывает OwningManager->StartHandleRequests(AsShared())
```

<a id="sym-1354537"></a>

## FStreamableHandle::HasCompleteDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1130 · function

```
bool FStreamableHandle::HasCompleteDelegate() const
```

Возвращает результат CompleteDelegate.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1130–1133

```
1132 Возвращает CompleteDelegate.IsBound()
```

<a id="sym-1354538"></a>

## FStreamableHandle::HasCancelDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1135 · function

```
bool FStreamableHandle::HasCancelDelegate() const
```

Возвращает результат CancelDelegate.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1135–1138

```
1137 Возвращает CancelDelegate.IsBound()
```

<a id="sym-1354539"></a>

## FStreamableHandle::HasUpdateDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1140 · function

```
bool FStreamableHandle::HasUpdateDelegate() const
```

Возвращает результат UpdateDelegate.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1140–1143

```
1142 Возвращает UpdateDelegate.IsBound()
```

<a id="sym-1354540"></a>

## RemoveActiveHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1145 · prototype

```
void RemoveActiveHandle(FStreamable & Streamable,FStreamableHandle & Handle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354561)

<a id="sym-1354541"></a>

## FStreamableHandle::~FStreamableHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1147 · function

```
FStreamableHandle::~FStreamableHandle()
```

AST · строки 1147–1166

```
1149 Вызывает checkf(IsInGameThread(), TEXT("Streamable handles aren't thread-safe and must be destroyed on the game thread"))
1151 Если (IsActive() && bLoadStarted)
1153   Перебор — for (const FSoftObjectPath& RequestedAsset : RequestedAssets)
1155     Если (FStreamable* Streamable = OwningManager->FindStreamable(RequestedAsset))
1157       Вызывает RemoveActiveHandle(*Streamable, *this)
1161   Записывает в bReleased значение true
1162   Записывает в OwningManager значение nullptr
```

<a id="sym-1354542"></a>

## FStreamableHandle::CompleteLoad

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1168 · function

```
void FStreamableHandle::CompleteLoad()
```

AST · строки 1168–1208

```
1170 Если (Error.IsSet())
1172   Если (GStreamableLogStreamableFailuresAsErrors)
1174     Вызывает UE_LOGF(LogStreamableManager, Error, "Encountered error: %ls", *Error->GetErrorMessage(true).ToString())
1176   Иначе
1178     Вызывает UE_LOGF(LogStreamableManager, Verbose, "Encountered error: %ls", *Error->GetErrorMessage(true).ToString())
1182 Если (IsActive())
1184   Записывает в bLoadCompleted значение true
1186   Записывает в bUseJustInTimeAsyncLoader значение false
1188   Вызывает ExecuteDelegate(MoveTemp(CompleteDelegate), AsShared(), MoveTemp(CancelDelegate))
1189   Вызывает UnbindDelegates()
1191   Вызывает NotifyParentsOfCompletion()
1193   Если (ParentHandles.Num() > 0)
1196     Объявляет — TArray<TWeakPtr<FStreamableHandle>> ParentHandlesCopy = ParentHandles;
1197     Перебор — for (TWeakPtr<FStreamableHandle>& WeakHandle : ParentHandlesCopy)
1199       Объявляет — TSharedPtr<FStreamableHandle> Handle = WeakHandle.Pin();
1201       Если (Handle.IsValid())
1203         Вызывает Handle->UpdateCombinedHandle()
```

<a id="sym-1354543"></a>

## FStreamableHandle::NotifyParentsOfCompletion

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1210 · function

```
void FStreamableHandle::NotifyParentsOfCompletion()
```

AST · строки 1210–1222

```
1213 Перебор — for (TWeakPtr<FStreamableHandle>& WeakHandle : ParentHandles)
1215   Объявляет — TSharedPtr<FStreamableHandle> Handle = WeakHandle.Pin();
1217   Если (Handle.IsValid())
1219     Операция — ++Handle->CompletedChildCount
```

<a id="sym-1354544"></a>

## FStreamableHandle::NotifyParentsOfCancellation

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1224 · function

```
void FStreamableHandle::NotifyParentsOfCancellation()
```

AST · строки 1224–1236

```
1227 Перебор — for (TWeakPtr<FStreamableHandle>& WeakHandle : ParentHandles)
1229   Объявляет — TSharedPtr<FStreamableHandle> Handle = WeakHandle.Pin();
1231   Если (Handle.IsValid())
1233     Операция — ++Handle->CanceledChildCount
```

<a id="sym-1354545"></a>

## FStreamableHandle::UpdateCombinedHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1238 · function

```
void FStreamableHandle::UpdateCombinedHandle()
```

AST · строки 1238–1293

```
1240 Если (!IsActive())
1242   Завершает вызов без значения
1245 Если (!ensure(IsCombinedHandle()))
1247   Завершает вызов без значения
1250 Если (CompletedChildCount + CanceledChildCount < ChildHandles.Num())
1252   Завершает вызов без значения
1256 Объявляет — bool bAllCompleted = true;
1257 Объявляет — bool bAllCanceled = true;
1258 Перебор — for (const TSharedPtr<FStreamableHandle>& ChildHandle : ChildHandles)
1260   Записывает в bAllCompleted значение bAllCompleted && !ChildHandle->IsLoadingInProgress()
1261   Записывает в bAllCanceled значение bAllCanceled && ChildHandle->WasCanceled()
1263   Если (!bAllCompleted && !bAllCanceled)
1265     Завершает вызов без значения
1270 Если (bAllCanceled)
1272   Если (OwningManager)
1274     Вызывает OwningManager->PendingCombinedHandles.Remove(AsShared())
1277   Вызывает CancelHandle()
1279 Иначе
1279   Если (bAllCompleted)
1281     Если (OwningManager)
1283       Вызывает OwningManager->PendingCombinedHandles.Remove(AsShared())
1286     Вызывает CompleteLoad()
1288     Если (bReleaseWhenLoaded)
1290       Вызывает ReleaseHandle()
```

<a id="sym-1354546"></a>

## FStreamableHandle::CallUpdateDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1295 · function

```
void FStreamableHandle::CallUpdateDelegate()
```

AST · строки 1295–1309

```
1297 Вызывает UpdateDelegate.ExecuteIfBound(AsShared())
1300 Перебор — for (TWeakPtr<FStreamableHandle>& WeakHandle : ParentHandles)
1302   Объявляет — TSharedPtr<FStreamableHandle> Handle = WeakHandle.Pin();
1304   Если (Handle.IsValid())
1306     Вызывает Handle->CallUpdateDelegate()
```

<a id="sym-1354547"></a>

## FStreamableHandle::UnbindDelegates

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1311 · function

```
void FStreamableHandle::UnbindDelegates()
```

AST · строки 1311–1316

```
1313 Вызывает CancelDelegate.Unbind()
1314 Вызывает UpdateDelegate.Unbind()
1315 Вызывает CompleteDelegate.Unbind()
```

<a id="sym-1354548"></a>

## FStreamableHandle::SetError

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1318 · function

```
void FStreamableHandle::SetError(const UE::UnifiedError::FError & InError)
```

AST · строки 1318–1329

```
1320 Если (!Error)
1322   Записывает в Error значение InError
1324   Объявляет — ::StreamableManager::FRequestContext RequestContext = { DebugName, RequestedAssets, DownloadCachePin.IsValid() };
1325   Вызывает Error->PushErrorContext(MoveTemp(RequestContext), UE::UnifiedError::EDetailFilter::Default)
1327   Вызывает SetErrorOnParents(Error.GetValue())
```

<a id="sym-1354549"></a>

## FStreamableHandle::SetErrorOnParents

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1331 · function

```
void FStreamableHandle::SetErrorOnParents(const UE::UnifiedError::FError & InError)
```

AST · строки 1331–1343

```
1334 Перебор — for (TWeakPtr<FStreamableHandle>& WeakHandle : ParentHandles)
1336   Объявляет — TSharedPtr<FStreamableHandle> Handle = WeakHandle.Pin();
1338   Если (Handle.IsValid())
1340     Вызывает Handle->SetError(InError)
```

<a id="sym-1354550"></a>

## FStreamableHandle::AsyncLoadCallbackWrapper

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1345 · function

```
void FStreamableHandle::AsyncLoadCallbackWrapper(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result,FSoftObjectPath TargetName)
```

AST · строки 1345–1374

```
1347 Вызывает check(IsInGameThread())
1350 Если (OwningManager)
1352   Объявляет — TOptional<UE::UnifiedError::FError> MaybeError;
1354   Если (Result != EAsyncLoadingResult::Succeeded)
1356     Записывает в MaybeError значение ::StreamableManager::GetStreamableError(Result)
1357     Объявляет — ::StreamableManager::FAdditionalContext MoreContext = {PackageName.ToString(), TargetName.ToString()};
1358     Вызывает MaybeError->PushErrorContext(MoveTemp(MoreContext), UE::UnifiedError::EDetailFilter::Default)
1360     Вызывает SetError(*MaybeError)
1363   Вызывает OwningManager->AsyncLoadCallback(MoveTemp(TargetName), Package, MaybeError)
1365   Если (!HasLoadCompleted())
1367     Вызывает CallUpdateDelegate()
1370 Иначе
1370   Если (!bCanceled)
1372     Вызывает UE_LOGF(LogStreamableManager, Verbose, "FStreamableHandle::AsyncLoadCallbackWrapper called on request %ls with result %d with no active manager!", *DebugName, (int32)Result)
```

<a id="sym-1354551"></a>

## UE::StreamableManager::Private::ExecuteDelegateInternal

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1380 · function

```
void UE::StreamableManager::Private::ExecuteDelegateInternal(InStreamableDelegate && Delegate,TSharedPtr<FStreamableHandle> AssociatedHandle,InStreamableDelegate && CancelDelegate)
```

AST · строки 1380–1403

```
1382 Операция — using UnRefCvStreamableDelegate = std::remove_cv_t<std::remove_reference_t<InStreamableDelegate>>;
1383 Операция — static_assert(std::is_same_v<UnRefCvStreamableDelegate, FStreamableDelegateWithHandle>, "ExecuteDelegateInternal is only valid to be called with FStreamableDelegateWithHandle.");
1385 Если (Delegate.IsBound())
1387   Если (GStreamableDelegateDelayFrames == 0)
1390     Вызывает Delegate.Execute(AssociatedHandle)
1392   Иначе
1395     Если (!StreamableDelegateDelayHelper)
1397       Записывает в StreamableDelegateDelayHelper значение new FStreamableDelegateDelayHelper
1400     Вызывает StreamableDelegateDelayHelper->AddDelegate(Forward<InStreamableDelegate>(Delegate), Forward<InStreamableDelegate>(CancelDelegate), MoveTemp(AssociatedHandle))
```

<a id="sym-1354552"></a>

## FStreamableHandle::ExecuteDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1406 · function

```
void FStreamableHandle::ExecuteDelegate(const FStreamableDelegateWithHandle & Delegate,TSharedPtr<FStreamableHandle> AssociatedHandle,const FStreamableDelegateWithHandle & CancelDelegate)
```

AST · строки 1406–1409

```
1408 Вызывает UE::StreamableManager::Private::ExecuteDelegateInternal(Delegate, MoveTemp(AssociatedHandle), CancelDelegate)
```

<a id="sym-1354553"></a>

## FStreamableHandle::ExecuteDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1411 · function

```
void FStreamableHandle::ExecuteDelegate(FStreamableDelegateWithHandle && Delegate,TSharedPtr<FStreamableHandle> AssociatedHandle,FStreamableDelegateWithHandle && CancelDelegate)
```

AST · строки 1411–1414

```
1413 Вызывает UE::StreamableManager::Private::ExecuteDelegateInternal(MoveTemp(Delegate), MoveTemp(AssociatedHandle), MoveTemp(CancelDelegate))
```

<a id="sym-1354554"></a>

## FStreamableHandle::ExecuteDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1416 · function

```
void FStreamableHandle::ExecuteDelegate(const FStreamableDelegate & Delegate,TSharedPtr<FStreamableHandle> AssociatedHandle,const FStreamableDelegate & CancelDelegate)
```

AST · строки 1416–1420

```
1418 Объявляет — using namespace UE::StreamableManager::Private;
1419 Вызывает ExecuteDelegateInternal(WrapDelegate(Delegate), MoveTemp(AssociatedHandle), WrapDelegate(CancelDelegate))
```

<a id="sym-1354555"></a>

## FStreamableHandle::ExecuteDelegate

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1422 · function

```
void FStreamableHandle::ExecuteDelegate(FStreamableDelegate && Delegate,TSharedPtr<FStreamableHandle> AssociatedHandle,FStreamableDelegate && CancelDelegate)
```

AST · строки 1422–1426

```
1424 Объявляет — using namespace UE::StreamableManager::Private;
1425 Вызывает ExecuteDelegateInternal(WrapDelegate(MoveTemp(Delegate)), MoveTemp(AssociatedHandle), WrapDelegate(MoveTemp(CancelDelegate)))
```

<a id="sym-1354556"></a>

## FStreamableHandle::FindMatchingHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1428 · function

```
TSharedPtr<FStreamableHandle> FStreamableHandle::FindMatchingHandle(TFunction<bool (const FStreamableHandle &)> Predicate) const
```

AST · строки 1428–1444

```
1430 Если (Predicate(*this))
1432   Возвращает ConstCastSharedPtr<FStreamableHandle, const FStreamableHandle, ESPMode::ThreadSafe>(AsShared())
1435 Перебор — for (const TSharedPtr<FStreamableHandle>& ChildHandle : ChildHandles)
1437   Если (TSharedPtr<FStreamableHandle> MatchingHandleFromChildren = ChildHandle ? ChildHandle->FindMatchingHandle(Predicate) : nullptr)
1439     Возвращает MatchingHandleFromChildren
1443 Возвращает nullptr
```

<a id="sym-1354557"></a>

## FStreamableHandle::CreateCombinedHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1446 · function

```
TSharedPtr<FStreamableHandle> FStreamableHandle::CreateCombinedHandle(const TConstArrayView<TSharedPtr<FStreamableHandle>> & OtherHandles)
```

AST · строки 1446–1462

```
1448 Объявляет — static const EStreamableManagerCombinedHandleOptions MergeOptions = EStreamableManagerCombinedHandleOptions::MergeDebugNames | EStreamableManagerCombinedHandleOptions::SkipNulls | EStreamableManagerCombinedHandleOptions::RedirectParents;
1451 Объявляет — TSharedPtr<FStreamableHandle> ThisAsShared{AsShared()};
1453 Если (FStreamableManager* Manager = GetOwningManager())
1455   Объявляет — TArray<TSharedPtr<FStreamableHandle>> HandlesToUse{OtherHandles};
1456   Вызывает HandlesToUse.AddUnique(ThisAsShared)
1458   Возвращает Manager->CreateCombinedHandle(HandlesToUse, HandleDebugName_CombinedHandle, MergeOptions)
1461 Возвращает nullptr
```

<a id="sym-1354558"></a>

## FStreamableHandle::GetOutermostHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1464 · function

```
TSharedPtr<FStreamableHandle> FStreamableHandle::GetOutermostHandle()
```

AST · строки 1464–1510

```
1466 Если (ParentHandles.Num())
1470   Если (ParentHandles.Num() == 1)
1473     Возвращает ParentHandles[0].Pin()->GetOutermostHandle()
1476   Объявляет — TArray<TWeakPtr<FStreamableHandle>> IterationArray;
1477   Записывает в IterationArray значение ParentHandles
1478   Объявляет — TArray<TWeakPtr<FStreamableHandle>> NextItrArray;
1479   Объявляет — bool bFoundParents = true;
1481   Цикл с условием — while (bFoundParents)
1483     Перебор — for (const TWeakPtr<FStreamableHandle>& WeakHandle : IterationArray)
1485       Объявляет — TSharedPtr<FStreamableHandle> Handle = WeakHandle.Pin();
1486       Если (Handle.IsValid())
1489         Вызывает NextItrArray.Append(Handle->ParentHandles)
1494     Записывает в bFoundParents значение NextItrArray.Num() > 0
1496     Если (!bFoundParents)
1500       Возвращает IterationArray[0].Pin()
1503     Записывает в IterationArray значение NextItrArray
1504     Вызывает NextItrArray.Reset()
1509 Возвращает AsShared()
```

<a id="sym-1354559"></a>

## FStreamable::FreeHandles

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1539 · function

```
void FStreamable::FreeHandles()
```

AST · строки 1539–1574

```
1542 Перебор — for (TSharedRef<FStreamableHandle>& LoadingHandle : LoadingHandles)
1544   Операция — LoadingHandle->StreamablesLoading--
1546 Вызывает LoadingHandles.Empty()
1549 Цикл с условием — while (ActiveHandles.Num() > 0)
1551   Объявляет — FStreamableHandle* ActiveHandle = ActiveHandles.Pop(EAllowShrinking::No);
1552   Если (!ActiveHandle->bCanceled)
1556     Записывает в ActiveHandle->bCanceled значение true
1557     Записывает в ActiveHandle->OwningManager значение nullptr
1559     Если (ActiveHandle->bReleased)
1561       Вызывает ActiveHandle->NotifyParentsOfCancellation()
1563     Иначе
1566       Объявляет — TSharedPtr<FStreamableHandle> SharedHandle = ActiveHandle->AsShared();
1568       Вызывает FStreamableHandle::ExecuteDelegate(MoveTemp(ActiveHandle->CancelDelegate), SharedHandle)
1569       Вызывает ActiveHandle->UnbindDelegates()
1570       Вызывает ActiveHandle->NotifyParentsOfCancellation()
```

<a id="sym-1354560"></a>

## FStreamable::AddLoadingRequest

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1576 · function

```
void FStreamable::AddLoadingRequest(TSharedRef<FStreamableHandle> & NewRequest)
```

AST · строки 1576–1583

```
1579 Вызывает ActiveHandles.Add(&NewRequest.Get())
1581 Вызывает LoadingHandles.Add(NewRequest)
1582 Операция — NewRequest->StreamablesLoading++
```

<a id="sym-1354561"></a>

## RemoveActiveHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1586 · function

```
void RemoveActiveHandle(FStreamable & Streamable,FStreamableHandle & Handle)
```

AST · строки 1586–1596

```
1588 Объявляет — TArray<FStreamableHandle*>& ActiveHandles = Streamable.ActiveHandles;
1589 Цикл — for (int32 Idx = Streamable.ActiveHandles.Num() - 1; Idx >= 0; --Idx)
1591   Если (ActiveHandles[Idx] == &Handle)
1593     Вызывает ActiveHandles.RemoveAtSwap(Idx, EAllowShrinking::No)
```

<a id="sym-1354562"></a>

## FStreamableManager::FStreamableManager

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1599 · function

```
FStreamableManager::FStreamableManager()
```

AST · строки 1599–1612

```
1600 Инициализирует — : FGCObject(EFlags::AddStableNativeReferencesOnly | EFlags::RegisterLater)
1602 Ветка препроцессора — #if UE_STREAMABLE_MANAGER_PROFILING_ENABLED
1603   Вызывает FStreamableManagerProfiling::TryInitialize()
1605 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddRaw(this, &FStreamableManager::OnPreGarbageCollect)
1606 Записывает в bForceSynchronousLoads значение false
1607 Записывает в ManagerName значение TEXT("StreamableManager")
1611 Вызывает RegisterGCObject()
```

<a id="sym-1354563"></a>

## FStreamableManager::~FStreamableManager

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1614 · function

```
FStreamableManager::~FStreamableManager()
```

AST · строки 1614–1633

```
1618 Вызывает UnregisterGCObject()
1620 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().RemoveAll(this)
1622 Перебор — for (const TPair<FSoftObjectPath, FStreamable*>& Pair : StreamableItems)
1624   Вызывает Pair.Value->FreeHandles()
1627 Объявляет — TStreamableMap TempStreamables;
1628 Вызывает Swap(TempStreamables, StreamableItems)
1629 Перебор — for (const TPair<FSoftObjectPath, FStreamable*>& TempPair : TempStreamables)
1631   Операция — delete TempPair.Value
```

<a id="sym-1354564"></a>

## FStreamableManager::OnPreGarbageCollect

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1635 · function

```
void FStreamableManager::OnPreGarbageCollect()
```

AST · строки 1635–1671

```
1637 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamableManager::OnPreGarbageCollect)
1639 Объявляет — TSet<FSoftObjectPath, DefaultKeyFuncs<FSoftObjectPath>, TInlineSetAllocator<256>> RedirectsToRemove;
1641 Объявляет — const bool bRemoveRedirects = !StreamableRedirects.IsEmpty();
1644 Цикл — for (TStreamableMap::TIterator It(StreamableItems); It; ++It)
1646   Объявляет — FStreamable* Value = It.Value();
1647   Если (Value->ActiveHandles.IsEmpty())
1649     Если (bRemoveRedirects)
1651       Вызывает RedirectsToRemove.Add(It.Key())
1654     Вызывает Value->FreeHandles()
1655     Операция — delete Value
1656     Вызывает It.RemoveCurrent()
1661 Если (!RedirectsToRemove.IsEmpty())
1663   Цикл — for (TStreamableRedirects::TIterator It(StreamableRedirects); It; ++It)
1665     Если (RedirectsToRemove.Contains(It.Value().NewPath))
1667       Вызывает It.RemoveCurrent()
```

<a id="sym-1354565"></a>

## FStreamableManager::AddReferencedObjects

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1673 · function

```
void FStreamableManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1673–1685

```
1676 Перебор — for (auto& Pair : StreamableItems)
1678   Вызывает Collector.AddStableReference(&Pair.Value->Target)
1681 Перебор — for (TPair<FSoftObjectPath, FRedirectedPath>& Pair : StreamableRedirects)
1683   Вызывает Collector.AddStableReference(&Pair.Value.LoadedRedirector)
```

<a id="sym-1354566"></a>

## FStreamableManager::GetManagerName

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1687 · function

```
const FString & FStreamableManager::GetManagerName() const
```

Границы Ctags · строки 1687–1690

```
1689 Возвращает ManagerName
```

<a id="sym-1354567"></a>

## FStreamableManager::SetManagerName

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1692 · function

```
void FStreamableManager::SetManagerName(FString InName)
```

AST · строки 1692–1695

```
1694 Записывает в ManagerName значение MoveTemp(InName)
```

<a id="sym-1354568"></a>

## FStreamableManager::GetReferencerPropertyName

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1697 · function

```
bool FStreamableManager::GetReferencerPropertyName(UObject * Object,FString & OutPropertyName) const
```

AST · строки 1697–1739

```
1699 Если (ShouldStripDebugName())
1701   Возвращает false
1703 Если (Object)
1706   Цикл — for (TStreamableMap::TConstIterator It(StreamableItems); It; ++It)
1708     Объявляет — const FStreamable* Existing = It.Value();
1709     Вызывает check(Existing)
1710     Если (Existing->Target == Object)
1712       Объявляет — TStringBuilder<1024> PropName;
1714       Если (Existing->ActiveHandles.Num() > 0)
1716         Вызывает PropName.Appendf(TEXT("Active[1/%d]:"), Existing->ActiveHandles.Num())
1717         Операция — PropName << Existing->ActiveHandles[0]->GetDebugName()
1718         Операция — PropName << TEXT(" @ ")
1719         Операция — PropName << UE::SourceLocation::FileAndLine(Existing->ActiveHandles[0]->Location)
1721       Иначе
1721         Если (Existing->LoadingHandles.Num() > 0)
1723           Вызывает PropName.Appendf(TEXT("Loading[1/%d]:"), Existing->LoadingHandles.Num())
1724           Операция — PropName << Existing->LoadingHandles[0]->GetDebugName()
1725           Операция — PropName << TEXT(" @ ")
1726           Операция — PropName << UE::SourceLocation::FileAndLine(Existing->LoadingHandles[0]->Location)
1729       Если (PropName.Len() > 0)
1731         Записывает в OutPropertyName значение PropName
1732         Возвращает true
1738 Возвращает false
```

<a id="sym-1354569"></a>

## FStreamableManager::FindStreamable

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1741 · function

```
FStreamable * FStreamableManager::FindStreamable(const FSoftObjectPath & Target) const
```

AST · строки 1741–1751

```
1743 Объявляет — FStreamable* Existing = StreamableItems.FindRef(Target);
1745 Если (!Existing)
1747   Возвращает StreamableItems.FindRef(ResolveRedirects(Target))
1750 Возвращает Existing
```

<a id="sym-1354570"></a>

## FStreamableManager::StreamInternal

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1753 · function

```
FStreamable * FStreamableManager::StreamInternal(const FSoftObjectPath & InTargetName,TAsyncLoadPriority Priority,TSharedRef<FStreamableHandle> Handle,TSharedRef<IStreamableAsyncLoader> AsyncLoader)
```

AST · строки 1753–1921

```
1755 Вызывает check(IsInGameThread())
1756 Вызывает UE_LOGF(LogStreamableManager, Verbose, "Asynchronous load %ls", *InTargetName.ToString())
1758 Объявляет — FSoftObjectPath TargetName = ResolveRedirects(InTargetName);
1759 Объявляет — FStreamable* Existing = StreamableItems.FindRef(TargetName);
1760 Если (Existing)
1762   Если (Existing->bAsyncLoadRequestOutstanding)
1764     Вызывает UE_LOGF(LogStreamableManager, Verbose, "     Already in progress %ls", *TargetName.ToString())
1765     Вызывает check(!Existing->Target)
1766     Вызывает check(Existing->RequestId != INDEX_NONE || Existing->ActiveHandles.ContainsByPredicate([](const FStreamableHandle* Handle) { return Handle->bUseJustInTimeAsyncLoader; }))
1770     Вызывает ensure(IsAsyncLoading())
1774   Если (Existing->Target)
1776     Вызывает UE_LOGF(LogStreamableManager, Verbose, "     Already Loaded %ls", *TargetName.ToString())
1777     Возвращает Existing
1780 Иначе
1782   Записывает в Existing значение StreamableItems.Add(TargetName, new FStreamable())
1785 Если (!Existing->bAsyncLoadRequestOutstanding)
1787   Вызывает FindInMemory(TargetName, Existing)
1791 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1793   Если (!GStreamableErrorOnRequest.IsEmpty())
1795     Если (FCString::Strstr(*Handle->DebugName, *GStreamableErrorOnRequest) != nullptr)
1797       Объявляет — TOptional<UE::UnifiedError::FError> Error;
1798       Выбор ветви — switch(FMath::Rand() / (RAND_MAX / 4))
1800         Ветка 0
1801           Записывает в Error значение ::StreamableManager::PackageLoadFailed()
1802           Выходит из ближайшего цикла или switch — break;
1803         Ветка 1
1804           Записывает в Error значение ::StreamableManager::PackageLoadCanceled()
1805           Выходит из ближайшего цикла или switch — break;
1806         Ветка 2
1807           Записывает в Error значение ::StreamableManager::DownloadError()
1808           Выходит из ближайшего цикла или switch — break;
1809         Ветка default
1810           Записывает в Error значение ::StreamableManager::PackageNameInvalid()
1811           Выходит из ближайшего цикла или switch — break;
1814       Вызывает Handle->SetError(Error.GetValue())
1815       Записывает в Existing->bAsyncLoadRequestOutstanding значение false
1816       Записывает в Existing->bLoadFailed значение true
1817       Возвращает Existing
1822 Если (!Existing->Target)
1825   Записывает в Existing->bLoadFailed значение false
1827   Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
1830   Если (GIsInitialLoad || ThreadContext.IsInConstructor > 0 || bForceSynchronousLoads)
1832     Вызывает UE_LOGF(LogStreamableManager, Verbose, "     Static loading %ls", *TargetName.ToString())
1833     Записывает в Existing->Target значение StaticLoadObject(UObject::StaticClass(), nullptr, *TargetName.ToString())
1836     Объявляет — UObjectRedirector* Redir = Cast<UObjectRedirector>(Existing->Target);
1837     Если (Redir)
1839       Записывает в TargetName значение HandleLoadedRedirector(Redir, TargetName, Existing)
1842     Если (Existing->Target)
1844       Вызывает UE_LOGF(LogStreamableManager, Verbose, "     Static loaded %ls", *Existing->Target->GetFullName())
1846     Иначе
1848       Записывает в Existing->bLoadFailed значение true
1849       Вызывает UE_LOGF(LogStreamableManager, Log, "Failed attempt to load %ls", *TargetName.ToString())
1851       Вызывает Handle->SetError(::StreamableManager::PackageLoadFailed(*TargetName.ToString()))
1853     Записывает в Existing->bAsyncLoadRequestOutstanding значение false
1855   Иначе
1858     Объявляет — FString Package = TargetName.ToString();
1859     Объявляет — int32 FirstDot = Package.Find(TEXT("."), ESearchCase::CaseSensitive);
1860     Если (FirstDot != INDEX_NONE)
1862       Вызывает Package.LeftInline(FirstDot,EAllowShrinking::No)
1865     Объявляет — FPackagePath PackagePath;
1866     Если (!FPackagePath::TryFromPackageName(Package, PackagePath))
1868       Вызывает UE_LOGF(LogStreamableManager, Error, "Failed attempt to load %ls; it is not a valid LongPackageName", *Package)
1869       Записывает в Existing->bLoadFailed значение true
1870       Записывает в Existing->bAsyncLoadRequestOutstanding значение false
1872       Вызывает Handle->SetError(::StreamableManager::PackageNameInvalid(Package))
1874     Иначе
1876       Записывает в Existing->bLoadFailed значение false
1877       Записывает в Existing->bAsyncLoadRequestOutstanding значение true
1878       Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
1879         Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(Handle->GetReferencerPackage(), Handle->GetRefencerPackageOp())
1881       Ветка препроцессора — #if WITH_EDITOR
1882         Объявляет — FCookLoadScope CookLoadScope(Handle->GetCookLoadType());
1884       Объявляет — uint32 RequestStartTime = FPlatformTime::Cycles();
1885       Объявляет — TWeakPtr<FStreamableHandle> WeakHandle = Handle;
1886       Объявляет — FLoadPackageAsyncDelegate LoadPackageAsyncDelegate = FLoadPackageAsyncDelegate::CreateLambda( [WeakHandle, TargetName, RequestStartTime](const FName& LoadedPackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result) { #if UE_STREAMABLE_MANAGER_PROFILING_ENABLED double SecondsPassed = double(FPlatformTime::Cycles() - RequestStartTime) * FPlatformTime::GetSecondsPerCycle(); FStreamableManagerProfiling::OnStreamableCompleted(SecondsPassed); #endif // UE_STREAMABLE_MANAGER_PROFILING_ENABLED if (TSharedPtr<FStreamableHandle> Handle = WeakHandle.Pin()) { Handle->AsyncLoadCallbackWrapper(LoadedPackageName, LoadedPackage, Result, TargetName); } });
1899       Объявляет — FStreamableAsyncLoaderRequestQueuedDelegate RequestQueuedDelegate = FStreamableAsyncLoaderRequestQueuedDelegate::CreateLambda( [WeakHandle, Existing](int32 InRequestID) { #if UE_STREAMABLE_MANAGER_PROFILING_ENABLED FStreamableManagerProfiling::OnStreamableQueuedForAsyncLoad(); #endif // UE_STREAMABLE_MANAGER_PROFILING_ENABLED if (WeakHandle.IsValid()) { Existing->RequestId = InRequestID; } });
1911       Вызывает AsyncLoader->AddAsyncLoadRequest( PackagePath, MoveTemp(RequestQueuedDelegate), MoveTemp(LoadPackageAsyncDelegate), Handle->GetPriority() )
1920 Возвращает Existing
```

<a id="sym-1354571"></a>

## FStreamableManager::StreamInternal::__anon02e297930802

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1767 · function

```
FStreamableManager::StreamInternal::__anon02e297930802(const FStreamableHandle* Handle)
```

Лямбда AST · строки 1767–1769

```
1766 Захват лямбды — []
1768 Возвращает Handle->bUseJustInTimeAsyncLoader
```

<a id="sym-1354572"></a>

## FStreamableManager::StreamInternal::__anon02e297930902

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1888 · function

```
FStreamableManager::StreamInternal::__anon02e297930902(const FName& LoadedPackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 1888–1897

```
1887 Захват лямбды — [WeakHandle, TargetName, RequestStartTime]
1889 Ветка препроцессора — #if UE_STREAMABLE_MANAGER_PROFILING_ENABLED
1890   Объявляет — double SecondsPassed = double(FPlatformTime::Cycles() - RequestStartTime) * FPlatformTime::GetSecondsPerCycle();
1891   Вызывает FStreamableManagerProfiling::OnStreamableCompleted(SecondsPassed)
1893 Если (TSharedPtr<FStreamableHandle> Handle = WeakHandle.Pin())
1895   Вызывает Handle->AsyncLoadCallbackWrapper(LoadedPackageName, LoadedPackage, Result, TargetName)
```

<a id="sym-1354573"></a>

## FStreamableManager::StreamInternal::__anon02e297930a02

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1901 · function

```
FStreamableManager::StreamInternal::__anon02e297930a02(int32 InRequestID)
```

Лямбда AST · строки 1901–1909

```
1900 Захват лямбды — [WeakHandle, Existing]
1902 Ветка препроцессора — #if UE_STREAMABLE_MANAGER_PROFILING_ENABLED
1903   Вызывает FStreamableManagerProfiling::OnStreamableQueuedForAsyncLoad()
1905 Если (WeakHandle.IsValid())
1907   Записывает в Existing->RequestId значение InRequestID
```

<a id="sym-1354574"></a>

## FStreamableManager::CancelJITLoadsRecursively

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1923 · function

```
void FStreamableManager::CancelJITLoadsRecursively(TSharedRef<FStreamableHandle> Handle)
```

AST · строки 1923–1955

```
1925 Если (Handle->bUseJustInTimeAsyncLoader)
1930   Записывает в Handle->bUseJustInTimeAsyncLoader значение false
1931   Цикл — for (int32 i = 0; i < Handle->RequestedAssets.Num(); i++)
1934     Объявляет — FSoftObjectPath TargetName = ResolveRedirects(Handle->RequestedAssets[i]);
1935     Объявляет — FStreamable* Existing = StreamableItems.FindRef(TargetName);
1936     Если (!Existing)
1938       Переходит к следующей итерации — continue;
1940     Если (Existing->RequestId != INDEX_NONE)
1942       Переходит к следующей итерации — continue;
1945     Записывает в Existing->bAsyncLoadRequestOutstanding значение false
1946     Объявляет — TSharedRef<FStreamableAsyncLoader> AsyncLoader = MakeShared<FStreamableAsyncLoader>();
1947     Вызывает StreamInternal(Handle->RequestedAssets[i], Handle->Priority, Handle, AsyncLoader)
1951 Перебор — for (TSharedPtr<FStreamableHandle>& ChildHandle : Handle->ChildHandles)
1953   Вызывает CancelJITLoadsRecursively(ChildHandle.ToSharedRef())
```

<a id="sym-1354575"></a>

## FStreamableManager::ShouldStripDebugName

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1957 · function

```
bool FStreamableManager::ShouldStripDebugName()
```

AST · строки 1957–1964

```
1959 Объявляет — bool bShouldStripDebugName = GStreamableStripDebugName;
1960 Ветка препроцессора — #if UE_BUILD_SHIPPING
1961   Записывает в bShouldStripDebugName значение bShouldStripDebugName || GStreamableStripDebugNameInShipping
1963 Возвращает bShouldStripDebugName
```

<a id="sym-1354576"></a>

## FStreamableManager::RequestAsyncLoad

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 1966 · function

```
TSharedPtr<FStreamableHandle> FStreamableManager::RequestAsyncLoad(FStreamableAsyncLoadParams && Params,FString DebugName,UE::FSourceLocation Location)
```

AST · строки 1966–2117

```
1968 Вызывает LLM_SCOPE(ELLMTag::StreamingManager)
1971 Объявляет — TSharedRef<FStreamableHandle> NewRequest = MakeShared<FStreamableHandle>(FStreamableHandle::FPrivateToken(), MoveTemp(Location));
1972 Записывает в NewRequest->CompleteDelegate значение MoveTemp(Params.OnComplete)
1973 Записывает в NewRequest->CancelDelegate значение MoveTemp(Params.OnCancel)
1974 Записывает в NewRequest->UpdateDelegate значение MoveTemp(Params.OnUpdate)
1975 Записывает в NewRequest->OwningManager значение this
1976 Записывает в NewRequest->RequestedAssets значение MoveTemp(Params.TargetsToStream)
1977 Ветка препроцессора — #if UE_ENABLE_STREAMABLE_JIT_ASYNC_LOADING
1978   Записывает в NewRequest->bUseJustInTimeAsyncLoader значение (GStreamableEnableJITAsyncLoading && Params.bUseJustInTimeAsyncLoader) || GStreamableEnableJITAsyncLoadingGlobally
1980 Если (!ShouldStripDebugName())
1982   Записывает в NewRequest->DebugName значение MoveTemp(DebugName)
1985 Записывает в NewRequest->Priority значение Params.Priority
1986 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
1987   Объявляет — PackageAccessTracking_Private::FTrackedData* AccumulatedScopeData = PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData();
1988   Если (AccumulatedScopeData)
1990     Записывает в NewRequest->ReferencerPackage значение AccumulatedScopeData->PackageName
1991     Записывает в NewRequest->ReferencerPackageOp значение AccumulatedScopeData->OpName
1994 Ветка препроцессора — #if WITH_EDITOR
1995   Записывает в NewRequest->CookLoadType значение FCookLoadScope::GetCurrentValue()
1998 Объявляет — int32 NumValidRequests = NewRequest->RequestedAssets.Num();
2000 Объявляет — TSet<FSoftObjectPath> TargetSet;
2001 Вызывает TargetSet.Reserve(NumValidRequests)
2003 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2004   Если (!GStreamableDebugOnRequest.IsEmpty())
2007     Перебор — for (const FSoftObjectPath& RequestedAsset : NewRequest->RequestedAssets)
2009       Если (RequestedAsset.ToString().Contains(GStreamableDebugOnRequest))
2011         Вызывает UE_LOGF(LogStreamableManager, Warning, "Debug on request hit on asset:%ls, debug request:%ls, place breakpoint here to debug", *RequestedAsset.ToString(), *GStreamableDebugOnRequest)
2017 Перебор — for (const FSoftObjectPath& TargetName : NewRequest->RequestedAssets)
2019   Если (TargetName.IsNull())
2021     Операция — --NumValidRequests
2022     Переходит к следующей итерации — continue;
2024   Иначе
2024     Если (FPackageName::IsShortPackageName(TargetName.GetLongPackageFName()))
2026       Вызывает UE_LOGF(LogStreamableManager, Error, "RequestAsyncLoad(%ls) called with invalid package name %ls", *NewRequest->DebugName, *TargetName.ToString())
2027       Вызывает NewRequest->CancelDelegate.Unbind()
2028       Вызывает NewRequest->CancelHandle()
2029       Возвращает nullptr
2031   Вызывает TargetSet.Add(TargetName)
2034 Если (NumValidRequests == 0)
2037   Вызывает UE_LOGF(LogStreamableManager, Display, "RequestAsyncLoad(%ls) called with empty or only null assets!", *NewRequest->DebugName)
2038   Вызывает NewRequest->CancelDelegate.Unbind()
2039   Вызывает NewRequest->CancelHandle()
2040   Возвращает nullptr
2042 Иначе
2042   Если (NewRequest->RequestedAssets.Num() != NumValidRequests)
2044     Объявляет — FString RequestedSet;
2046     Цикл — for (auto It = NewRequest->RequestedAssets.CreateIterator(); It; ++It)
2048       Объявляет — FSoftObjectPath& Asset = *It;
2049       Если (!RequestedSet.IsEmpty())
2051         Обновляет RequestedSet операцией += с TEXT(", ")
2053       Обновляет RequestedSet операцией += с Asset.ToString()
2056       Если (Asset.IsNull())
2058         Вызывает It.RemoveCurrent()
2063     Вызывает UE_LOGF(LogStreamableManager, Display, "RequestAsyncLoad(%ls) called with both valid and null assets, null assets removed from %ls!", *NewRequest->DebugName, *RequestedSet)
2066 Если (TargetSet.Num() != NewRequest->RequestedAssets.Num())
2068   Ветка препроцессора — #if UE_BUILD_DEBUG
2069     Объявляет — FString RequestedSet;
2071     Перебор — for (const FSoftObjectPath& Asset : NewRequest->RequestedAssets)
2073       Если (!RequestedSet.IsEmpty())
2075         Обновляет RequestedSet операцией += с TEXT(", ")
2077       Обновляет RequestedSet операцией += с Asset.ToString()
2080     Вызывает UE_LOGF(LogStreamableManager, Verbose, "RequestAsyncLoad(%ls) called with duplicate assets, duplicates removed from %ls!", *NewRequest->DebugName, *RequestedSet)
2083   Записывает в NewRequest->RequestedAssets значение TargetSet.Array()
2086 Если (Params.bManageActiveHandle)
2089   Вызывает ManagedActiveHandles.Add(NewRequest)
2092 Если (Params.DownloadParams)
2094   Записывает в NewRequest->DownloadCachePin значение Params.DownloadParams->CachePin
2095   Если (!NewRequest->DownloadCachePin)
2097     Записывает в NewRequest->DownloadCachePin значение FStreamableDownloadCachePin::Create(NewRequest->DebugName)
2100   Записывает в NewRequest->DownloadContext значение MakeUnique<UE::StreamableManager::Private::FDownloadContext>()
2101   Записывает в NewRequest->DownloadContext->Priority значение Params.DownloadParams->Priority
2102   Записывает в NewRequest->DownloadContext->bInstallSoftReferences значение Params.DownloadParams->bInstallSoftReferences
2103   Записывает в NewRequest->DownloadContext->bAllowMissingDependencies значение Params.DownloadParams->bAllowMissingDependencies
2104   Записывает в NewRequest->DownloadContext->bDownloadOnly значение Params.DownloadParams->bDownloadOnly
2107 Если (Params.bStartStalled)
2109   Записывает в NewRequest->bStalled значение true
2111 Иначе
2113   Вызывает StartHandleRequests(NewRequest)
2116 Возвращает NewRequest
```

<a id="sym-1354577"></a>

## FStreamableManager::RequestSyncLoadInternal

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2119 · function

```
TSharedPtr<FStreamableHandle> FStreamableManager::RequestSyncLoadInternal(TArray<FSoftObjectPath> && TargetsToStream,bool bManageActiveHandle,FString && DebugName,UE::FSourceLocation && Location)
```

AST · строки 2119–2148

```
2121 Объявляет — FStreamableAsyncLoadParams AsyncParams;
2122 Записывает в AsyncParams.TargetsToStream значение MoveTemp(TargetsToStream)
2123 Записывает в AsyncParams.Priority значение AsyncLoadHighPriority
2124 Записывает в AsyncParams.bManageActiveHandle значение bManageActiveHandle
2127 Объявляет — TSharedPtr<FStreamableHandle> Request = RequestAsyncLoad(MoveTemp(AsyncParams), MoveTemp(DebugName), MoveTemp(Location));
2129 Если (Request.IsValid())
2131   Объявляет — EAsyncPackageState::Type Result = Request->WaitUntilComplete();
2133   Объявляет — const bool bBadPackageState = !ensureMsgf( Result == EAsyncPackageState::Complete, TEXT("RequestSyncLoad of %s resulted in bad async load result %d"), *Request->DebugName, Result);
2137   Объявляет — const bool bLoadNotComplete = !ensureMsgf( Request->HasLoadCompleted(), TEXT("RequestSyncLoad of %s completed early, not actually completed!"), *Request->DebugName);
2141   Если (bBadPackageState || bLoadNotComplete)
2143     Вызывает Request->SetError(::StreamableManager::SyncLoadIncomplete(Request->DebugName))
2147 Возвращает Request
```

<a id="sym-1354578"></a>

## FStreamableManager::StartHandleRequests

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2150 · function

```
void FStreamableManager::StartHandleRequests(TSharedRef<FStreamableHandle> Handle)
```

AST · строки 2150–2199

```
2152 Если (Handle->DownloadContext)
2154   Вызывает Handle->DownloadContext->Start(Handle)
2156   Завершает вызов без значения
2159 Записывает в Handle->bLoadStarted значение true
2161 Вызывает TRACE_LOADTIME_REQUEST_GROUP_SCOPE(TEXT("StreamableManager - %s"), *Handle->GetDebugName())
2163 Объявляет — TArray<FStreamable *> ExistingStreamables;
2164 Вызывает ExistingStreamables.Reserve(Handle->RequestedAssets.Num())
2166 Объявляет — TSharedPtr<IStreamableAsyncLoader> AsyncLoader;
2167 Если (Handle->bUseJustInTimeAsyncLoader)
2169   Записывает в AsyncLoader значение MakeShared<FStreamableJustInTimeAsyncLoader>(Handle)
2171 Иначе
2173   Записывает в AsyncLoader значение MakeShared<FStreamableAsyncLoader>()
2176 Цикл — for (int32 i = 0; i < Handle->RequestedAssets.Num(); i++)
2178   Объявляет — FStreamable* Existing = StreamInternal(Handle->RequestedAssets[i], Handle->Priority, Handle, AsyncLoader.ToSharedRef());
2179   Вызывает check(Existing)
2181   Вызывает ExistingStreamables.Add(Existing)
2182   Вызывает Existing->AddLoadingRequest(Handle)
2185 Вызывает AsyncLoader->StartAsyncLoadRequests()
2188 Цикл — for (int32 i = 0; i < Handle->RequestedAssets.Num(); i++)
2190   Объявляет — FStreamable* Existing = ExistingStreamables[i];
2192   Если (Existing && (Existing->Target || Existing->bLoadFailed))
2194     Записывает в Existing->bAsyncLoadRequestOutstanding значение false
2196     Вызывает CheckCompletedRequests(Handle->RequestedAssets[i], Existing)
```

<a id="sym-1354579"></a>

## FStreamableManager::GetAsyncLoadRequestIds

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2201 · function

```
TArray<int32> FStreamableManager::GetAsyncLoadRequestIds(TSharedRef<FStreamableHandle> InitialHandle)
```

AST · строки 2201–2228

```
2203 Объявляет — TArray<TSharedPtr<FStreamableHandle>> Queue;
2204 Вызывает Queue.Reserve(1 + InitialHandle->ChildHandles.Num())
2205 Вызывает Queue.Add(InitialHandle.ToSharedPtr())
2207 Объявляет — TArray<int32> RequestIds;
2208 Цикл — for (int32 i=0; i < Queue.Num(); ++i)
2210   Объявляет — TSharedPtr<FStreamableHandle> Handle = Queue[i];
2211   Если (!Handle.IsValid())
2213     Переходит к следующей итерации — continue;
2216   Вызывает Queue.Append(Handle->ChildHandles)
2218   Перебор — for (const FSoftObjectPath& Path : Handle->RequestedAssets)
2220     Объявляет — FStreamable* Streamable = StreamableItems.FindRef(Path);
2221     Если (Streamable && Streamable->RequestId != INDEX_NONE)
2223       Вызывает RequestIds.Add(Streamable->RequestId)
2227 Возвращает RequestIds
```

<a id="sym-1354580"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2230 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,StreamableManager_LoadSynchronous,NoSync)
```

Границы Ctags · строки 2230–2264

```
2236 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
2237   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, StreamableManager_LoadSynchronous, CpuChannel) << StreamableManager_LoadSynchronous.AssetPath(*WriteToWideString<FName::StringBufferSize>(Target))
2240 Объявляет — TSharedPtr<FStreamableHandle> Request = RequestSyncLoadInternal( TArray<FSoftObjectPath>{Target}, bManageActiveHandle, FString("LoadSynchronous"), MoveTemp(Location));
2246 Если (RequestHandlePointer)
2248   Записывает в (*RequestHandlePointer) значение Request
2251 Если (Request.IsValid())
2253   Объявляет — UObject* Result = Request->GetLoadedAsset();
2255   Если (!Result)
2257     Вызывает UE_LOGF(LogStreamableManager, Verbose, "LoadSynchronous failed for load of %ls! File is missing or there is a loading system problem", *Target.ToString())
2260   Возвращает Result
2263 Возвращает nullptr
```

<a id="sym-1354581"></a>

## FStreamableManager::FindInMemory

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2266 · function

```
void FStreamableManager::FindInMemory(FSoftObjectPath & InOutTargetName,struct FStreamable * Existing,UPackage * Package)
```

AST · строки 2266–2325

```
2268 Вызывает check(Existing)
2269 Вызывает check(!Existing->bAsyncLoadRequestOutstanding)
2270 Вызывает UE_LOGF(LogStreamableManager, Verbose, "     Searching in memory for %ls", *InOutTargetName.ToString())
2271 Записывает в Existing->Target значение nullptr
2273 Объявляет — UObject* Asset = nullptr;
2274 Если (InOutTargetName.GetAssetFName().IsNone())
2276   Если (Package && Package->GetFName() == InOutTargetName.GetLongPackageFName())
2278     Записывает в Asset значение Package
2280   Иначе
2282     Записывает в Asset значение StaticFindObjectFast(UObject::StaticClass(), nullptr, InOutTargetName.GetLongPackageFName())
2285 Иначе
2285   Если (Package)
2287     Записывает в Asset значение StaticFindObjectFast(UObject::StaticClass(), Package, InOutTargetName.GetAssetFName())
2289   Иначе
2291     Записывает в Asset значение StaticFindObject(UObject::StaticClass(), InOutTargetName.GetAssetPath(), EFindObjectFlags::None)
2294 Если (Asset)
2296   Если (InOutTargetName.IsAsset())
2298     Записывает в Existing->Target значение Asset
2300   Иначе
2300     Если (InOutTargetName.IsSubobject())
2302       Записывает в Existing->Target значение StaticFindObject(UObject::StaticClass(), Asset, *InOutTargetName.GetSubPathString())
2305 Вызывает checkSlow(Existing->Target == StaticFindObject(UObject::StaticClass(), nullptr, *InOutTargetName.ToString()))
2307 Если (Existing->Target && Existing->Target->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
2310   Записывает в Existing->Target значение nullptr
2313 Объявляет — UObjectRedirector* Redir = Cast<UObjectRedirector>(Existing->Target);
2315 Если (Redir)
2317   Записывает в InOutTargetName значение HandleLoadedRedirector(Redir, InOutTargetName, Existing)
2320 Если (Existing->Target)
2322   Вызывает UE_LOGF(LogStreamableManager, Verbose, "     Found in memory %ls", *Existing->Target->GetFullName())
2323   Записывает в Existing->bLoadFailed значение false
```

<a id="sym-1354582"></a>

## FStreamableManager::AsyncLoadCallback

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2327 · function

```
void FStreamableManager::AsyncLoadCallback(FSoftObjectPath TargetName,UPackage * Package,const TOptional<UE::UnifiedError::FError> AsyncLoadError)
```

AST · строки 2327–2405

```
2329 Вызывает check(IsInGameThread())
2331 Объявляет — FStreamable* Existing = FindStreamable(TargetName);
2333 Вызывает UE_LOGF(LogStreamableManager, Verbose, "Stream Complete callback %ls", *TargetName.ToString())
2334 Если (Existing)
2336   Объявляет — const bool bCompleteRequests = Existing->bAsyncLoadRequestOutstanding;
2338   Если (Existing->bAsyncLoadRequestOutstanding)
2340     Записывает в Existing->bAsyncLoadRequestOutstanding значение false
2341     Если (!Existing->Target)
2343       Вызывает FindInMemory(TargetName, Existing, Package)
2346   Иначе
2348     Вызывает UE_LOGF(LogStreamableManager, Verbose, "AsyncLoadCallback called for %ls when not waiting on a load request, was loaded early by sync load", *TargetName.ToString())
2351   Если (Existing->Target)
2353     Вызывает UE_LOGF(LogStreamableManager, Verbose, "    Found target %ls", *Existing->Target->GetFullName())
2355   Иначе
2358     Записывает в Existing->bLoadFailed значение true
2359     Объявляет — constexpr static const TCHAR LogFmt[] = TEXT("    Failed async load for %s");
2360     Если (GStreamableLogAsyncLoadErrorsAsErrors)
2362       Вызывает UE_LOG(LogStreamableManager, Error, LogFmt, *TargetName.ToString())
2364     Иначе
2366       Вызывает UE_LOG(LogStreamableManager, Verbose, LogFmt, *TargetName.ToString())
2370   Если (AsyncLoadError)
2372     Объявляет — constexpr static const TCHAR LogFmt[] = TEXT("    Encountered error while async loading %s: %s");
2373     Если (GStreamableLogAsyncLoadErrorsAsErrors)
2375       Вызывает UE_LOG(LogStreamableManager, Error, LogFmt, *TargetName.ToString(), *AsyncLoadError->GetErrorMessage(true).ToString())
2377     Иначе
2379       Вызывает UE_LOG(LogStreamableManager, Verbose, LogFmt, *TargetName.ToString(), *AsyncLoadError->GetErrorMessage(true).ToString())
2382     Перебор — for (const TSharedRef<FStreamableHandle>& Handle : Existing->LoadingHandles)
2384       Вызывает Handle->SetError(*AsyncLoadError)
2387   Иначе
2387     Если (!Existing->Target)
2389       Перебор — for (const TSharedRef<FStreamableHandle>& Handle : Existing->LoadingHandles)
2391         Вызывает Handle->SetError(::StreamableManager::PackageLoadFailed(TargetName.ToString()))
2395   Если (bCompleteRequests)
2397     Вызывает CheckCompletedRequests(TargetName, Existing)
2400 Иначе
2403   Вызывает UE_LOGF(LogStreamableManager, Error, "Can't find streamable for %ls in AsyncLoadCallback!", *TargetName.ToString())
```

<a id="sym-1354583"></a>

## FStreamableManager::CheckCompletedRequests

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2407 · function

```
void FStreamableManager::CheckCompletedRequests(const FSoftObjectPath & Target,struct FStreamable * Existing)
```

AST · строки 2407–2450

```
2409 Объявляет — static int32 RecursiveCount = 0;
2411 Вызывает ensure(RecursiveCount == 0)
2413 Операция — RecursiveCount++
2416 Объявляет — TArray<TSharedRef<FStreamableHandle>> HandlesToComplete;
2417 Объявляет — TArray<TSharedRef<FStreamableHandle>> HandlesToRelease;
2419 Перебор — for (TSharedRef<FStreamableHandle>& Handle : Existing->LoadingHandles)
2421   Вызывает ensure(Handle->WasCanceled() || Handle->OwningManager == this)
2424   Операция — Handle->StreamablesLoading--
2425   Если (Handle->StreamablesLoading == 0)
2427     Если (Handle->bReleaseWhenLoaded)
2429       Вызывает HandlesToRelease.Add(Handle)
2432     Вызывает HandlesToComplete.Add(Handle)
2435 Вызывает Existing->LoadingHandles.Empty()
2437 Перебор — for (TSharedRef<FStreamableHandle>& Handle : HandlesToComplete)
2439   Вызывает Handle->CompleteLoad()
2442 Перебор — for (TSharedRef<FStreamableHandle>& Handle : HandlesToRelease)
2444   Вызывает Handle->ReleaseHandle()
2449 Операция — RecursiveCount--
```

<a id="sym-1354584"></a>

## FStreamableManager::RemoveReferencedAsset

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2452 · function

```
void FStreamableManager::RemoveReferencedAsset(const FSoftObjectPath & Target,TSharedRef<FStreamableHandle> Handle)
```

AST · строки 2452–2482

```
2454 Если (Target.IsNull())
2456   Завершает вызов без значения
2459 Вызывает ensureMsgf(Handle->OwningManager == this, TEXT("RemoveReferencedAsset called on wrong streamable manager for target %s"), *Target.ToString())
2461 Объявляет — FStreamable* Existing = FindStreamable(Target);
2464 Если (ensureMsgf(Existing, TEXT("Failed to find existing streamable for %s"), *Target.ToString()))
2466   Вызывает ensureMsgf(Existing->ActiveHandles.RemoveSwap(&Handle.Get(), EAllowShrinking::No) > 0, TEXT("Failed to remove active handle for %s"), *Target.ToString())
2470   Объявляет — int32 LoadingRemoved = Existing->LoadingHandles.RemoveSwap(Handle);
2471   Если (LoadingRemoved > 0)
2473     Обновляет Handle->StreamablesLoading операцией -= с LoadingRemoved
2475     Если (Existing->LoadingHandles.Num() == 0)
2478       Записывает в Existing->bAsyncLoadRequestOutstanding значение false
```

<a id="sym-1354585"></a>

## FStreamableManager::AreAllAsyncLoadsComplete

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2484 · function

```
bool FStreamableManager::AreAllAsyncLoadsComplete() const
```

AST · строки 2484–2496

```
2486 Вызывает check(IsInGameThread())
2487 Перебор — for (const TPair<FSoftObjectPath, FStreamable*>& Item : StreamableItems)
2489   Объявляет — const FStreamable* Streamable = Item.Value;
2490   Если (Streamable && Streamable->bAsyncLoadRequestOutstanding)
2492     Возвращает false
2495 Возвращает true
```

<a id="sym-1354586"></a>

## FStreamableManager::IsAsyncLoadComplete

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2498 · function

```
bool FStreamableManager::IsAsyncLoadComplete(const FSoftObjectPath & Target) const
```

AST · строки 2498–2504

```
2501 Вызывает check(IsInGameThread())
2502 Объявляет — FStreamable* Existing = FindStreamable(Target);
2503 Возвращает !Existing || !Existing->bAsyncLoadRequestOutstanding
```

<a id="sym-1354587"></a>

## FStreamableManager::GetStreamed

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2506 · function

```
UObject * FStreamableManager::GetStreamed(const FSoftObjectPath & Target) const
```

AST · строки 2506–2515

```
2508 Вызывает check(IsInGameThread())
2509 Объявляет — FStreamable* Existing = FindStreamable(Target);
2510 Если (Existing && Existing->Target)
2512   Возвращает Existing->Target
2514 Возвращает nullptr
```

<a id="sym-1354588"></a>

## FStreamableManager::Unload

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2517 · function

```
void FStreamableManager::Unload(const FSoftObjectPath & Target)
```

AST · строки 2517–2534

```
2519 Вызывает check(IsInGameThread())
2521 Объявляет — TArray<TSharedRef<FStreamableHandle>> HandleList;
2523 Если (GetActiveHandles(Target, HandleList, true))
2525   Перебор — for (TSharedRef<FStreamableHandle> Handle : HandleList)
2527     Вызывает Handle->ReleaseHandle()
2530 Иначе
2532   Вызывает UE_LOGF(LogStreamableManager, Verbose, "Attempt to unload %ls, but it isn't loaded", *Target.ToString())
```

<a id="sym-1354589"></a>

## FStreamableManager::CreateCombinedHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2536 · function

```
TSharedPtr<FStreamableHandle> FStreamableManager::CreateCombinedHandle(TConstArrayView<TSharedPtr<FStreamableHandle>> ChildHandles,FString DebugName,EStreamableManagerCombinedHandleOptions Options,FStreamableAsyncLoadParams && Params,UE::FSourceLocation Location)
```

AST · строки 2536–2673

```
2543 Если (ChildHandles.IsEmpty())
2545   Вызывает FStreamableHandle::ExecuteDelegate(MoveTemp(Params.OnComplete))
2546   Возвращает nullptr
2549 Объявляет — TSharedRef<FStreamableHandle> NewRequest = MakeShared<FStreamableHandle>(FStreamableHandle::FPrivateToken(), MoveTemp(Location));
2550 Записывает в NewRequest->OwningManager значение this
2551 Записывает в NewRequest->bIsCombinedHandle значение true
2552 Записывает в NewRequest->CompleteDelegate значение MoveTemp(Params.OnComplete)
2553 Записывает в NewRequest->CancelDelegate значение MoveTemp(Params.OnCancel)
2554 Записывает в NewRequest->UpdateDelegate значение MoveTemp(Params.OnUpdate)
2555 Если (!ShouldStripDebugName())
2557   Записывает в NewRequest->DebugName значение MoveTemp(DebugName)
2560 Объявляет — static const auto RemapHandleParentRelationship = [](TSharedPtr<FStreamableHandle>& IndividualHandle, TSharedRef<FStreamableHandle>& MergedHandle) { // break backlinking, inject new forelinking (such that our old parent handles now reference the new MergedHandle - our old parent's ChildHandles array will contain MergedHandle, and MergedHandle is our new Parent)...
		for (int32 Index = 0, Num = IndividualHandle->ParentHandles.Num(); Index < Num; ++Index)
		{
			TSharedPtr<FStreamableHandle> Parent = IndividualHandle->ParentHandles[Index].Pin();

			// even though we should run this check (via invoking this lambda) prior to adding MergedHandle to our ParentHandles, it is still possible if the array is not unique
			if (Parent == MergedHandle)
			{
				continue;
			}

			if (Parent.IsValid())
			{
				const int32 FoundIndex = Parent->ChildHandles.Find(IndividualHandle);
				if (ensure(Parent->ChildHandles.IsValidIndex(FoundIndex)))
				{
					// stomp the old link with the new merged handle
					Parent->ChildHandles[FoundIndex] = MergedHandle;
				}
				else
				{
					// should be impossible, but at least we can add the merged handle for tracking purposes...
					Parent->ChildHandles.Add(MergedHandle);
				}
				
				MergedHandle->ParentHandles.Add(Parent);
			}

			// no longer need the parent handle reference in this handle's parents. The merged handle is within our parent handles, and has us in its ChildHandles. IndividualHandle->ParentHandles.RemoveAtSwap(Index); Index--; Num--; } };
2597 Объявляет — TStringBuilder<256> DebugNameBuilder;
2599 Если (EnumHasAllFlags(Options, EStreamableManagerCombinedHandleOptions::MergeDebugNames))
2601   Вызывает DebugNameBuilder.Appendf(TEXT("%s: Merged("), *DebugName)
2604 Объявляет — bool bFormattingFirstPass = true;
2605 Перебор — for (TSharedPtr<FStreamableHandle> ChildHandle : ChildHandles)
2607   Если (!ChildHandle.IsValid())
2609     Если (EnumHasAllFlags(Options, EStreamableManagerCombinedHandleOptions::SkipNulls))
2611       Переходит к следующей итерации — continue;
2613     Иначе
2615       Вызывает ensureMsgf(ChildHandle.IsValid(), TEXT("A child handle is not valid and SkipNulls flag was not used, returning nullptr"))
2616       Возвращает nullptr
2620   Вызывает ensure(ChildHandle->OwningManager == this)
2622   Если (EnumHasAllFlags(Options, EStreamableManagerCombinedHandleOptions::MergeDebugNames))
2624     Если (bFormattingFirstPass)
2626       Вызывает DebugNameBuilder.Appendf(TEXT("%s"), *ChildHandle->DebugName)
2627       Записывает в bFormattingFirstPass значение false
2629     Иначе
2631       Вызывает DebugNameBuilder.Appendf(TEXT(", %s"), *ChildHandle->DebugName)
2635   Если (EnumHasAllFlags(Options, EStreamableManagerCombinedHandleOptions::RedirectParents))
2637     Вызывает RemapHandleParentRelationship(ChildHandle, NewRequest)
2640   Вызывает ChildHandle->ParentHandles.Add(NewRequest)
2641   Вызывает NewRequest->ChildHandles.Add(ChildHandle)
2643   Если (ChildHandle->bLoadCompleted)
2645     Операция — ++NewRequest->CompletedChildCount
2647   Если (ChildHandle->bCanceled)
2649     Операция — ++NewRequest->CanceledChildCount
2653   Если (ChildHandle->Error)
2655     Вызывает ChildHandle->SetErrorOnParents(*ChildHandle->Error)
2659 Если (EnumHasAllFlags(Options, EStreamableManagerCombinedHandleOptions::MergeDebugNames))
2661   Обновляет DebugNameBuilder операцией += с TEXT(")")
2663   Записывает в NewRequest->DebugName значение *DebugNameBuilder
2667 Вызывает PendingCombinedHandles.Add(NewRequest)
2670 Вызывает NewRequest->UpdateCombinedHandle()
2672 Возвращает NewRequest
```

<a id="sym-1354590"></a>

## FStreamableManager::CreateCombinedHandle::__anon02e297930b02

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2561 · function

```
FStreamableManager::CreateCombinedHandle::__anon02e297930b02(TSharedPtr<FStreamableHandle>& IndividualHandle, TSharedRef<FStreamableHandle>& MergedHandle)
```

Лямбда AST · строки 2561–2595

```
2560 Захват лямбды — []
2563 Цикл — for (int32 Index = 0, Num = IndividualHandle->ParentHandles.Num(); Index < Num; ++Index)
2565   Объявляет — TSharedPtr<FStreamableHandle> Parent = IndividualHandle->ParentHandles[Index].Pin();
2568   Если (Parent == MergedHandle)
2570     Переходит к следующей итерации — continue;
2573   Если (Parent.IsValid())
2575     Объявляет — const int32 FoundIndex = Parent->ChildHandles.Find(IndividualHandle);
2576     Если (ensure(Parent->ChildHandles.IsValidIndex(FoundIndex)))
2579       Записывает в Parent->ChildHandles[FoundIndex] значение MergedHandle
2581     Иначе
2584       Вызывает Parent->ChildHandles.Add(MergedHandle)
2587     Вызывает MergedHandle->ParentHandles.Add(Parent)
2591   Вызывает IndividualHandle->ParentHandles.RemoveAtSwap(Index)
2592   Операция — Index--
2593   Операция — Num--
```

<a id="sym-1354591"></a>

## FStreamableManager::CreateErrorHandle

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2675 · function

```
TSharedPtr<FStreamableHandle> FStreamableManager::CreateErrorHandle(UE::UnifiedError::FError && Error,FStreamableAsyncLoadParams && Params,FString DebugName,UE::FSourceLocation Location)
```

AST · строки 2675–2700

```
2677 Объявляет — TSharedRef<FStreamableHandle> NewRequest = MakeShared<FStreamableHandle>(FStreamableHandle::FPrivateToken(), MoveTemp(Location));
2678 Записывает в NewRequest->OwningManager значение this
2679 Записывает в NewRequest->RequestedAssets значение MoveTemp(Params.TargetsToStream)
2680 Записывает в NewRequest->Priority значение Params.Priority
2681 Если (!ShouldStripDebugName())
2683   Записывает в NewRequest->DebugName значение MoveTemp(DebugName)
2686 Если (Params.DownloadParams)
2688   Если (!Params.DownloadParams->CachePin)
2690     Записывает в Params.DownloadParams->CachePin значение FStreamableDownloadCachePin::Create(DebugName)
2693   Записывает в NewRequest->DownloadCachePin значение Params.DownloadParams->CachePin
2696 Вызывает NewRequest->CancelHandle()
2697 Вызывает NewRequest->SetError(MoveTemp(Error))
2699 Возвращает NewRequest
```

<a id="sym-1354592"></a>

## FStreamableManager::GetActiveHandles

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2702 · function

```
bool FStreamableManager::GetActiveHandles(const FSoftObjectPath & Target,TArray<TSharedRef<FStreamableHandle>> & HandleList,bool bOnlyManagedHandles) const
```

AST · строки 2702–2724

```
2704 Вызывает check(IsInGameThread())
2705 Объявляет — FStreamable* Existing = FindStreamable(Target);
2706 Если (Existing && Existing->ActiveHandles.Num() > 0)
2708   Перебор — for (FStreamableHandle* ActiveHandle : Existing->ActiveHandles)
2710     Вызывает ensure(ActiveHandle->OwningManager == this)
2712     Объявляет — TSharedRef<FStreamableHandle> HandleRef = ActiveHandle->AsShared();
2713     Если (!bOnlyManagedHandles || ManagedActiveHandles.Contains(HandleRef))
2716       Вызывает HandleList.AddUnique(MoveTemp(HandleRef))
2720   Возвращает HandleList.Num() > 0
2723 Возвращает false
```

<a id="sym-1354593"></a>

## FStreamableManager::ResolveRedirects

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2726 · function

```
FSoftObjectPath FStreamableManager::ResolveRedirects(const FSoftObjectPath & Target) const
```

AST · строки 2726–2741

```
2728 Объявляет — FRedirectedPath const* Redir = StreamableRedirects.Find(Target);
2729 Если (Redir)
2731   Вызывает check(Target != Redir->NewPath)
2732   Вызывает UE_LOGF(LogStreamableManager, Verbose, "Redirected %ls -> %ls", *Target.ToString(), *Redir->NewPath.ToString())
2733   Возвращает Redir->NewPath
2737 Объявляет — FSoftObjectPath ReturnPath = Target;
2738 Вызывает ReturnPath.FixupCoreRedirects()
2740 Возвращает ReturnPath
```

<a id="sym-1354594"></a>

## FStreamableManager::HandleLoadedRedirector

Source/Runtime/Engine/Private/StreamableManager.cpp, строка 2743 · function

```
FSoftObjectPath FStreamableManager::HandleLoadedRedirector(UObjectRedirector * LoadedRedirector,FSoftObjectPath RequestedPath,FStreamable * RequestedStreamable)
```

AST · строки 2743–2787

```
2745 Вызывает UE_LOGF(LogStreamableManager, Verbose, "     Found redirect %ls", *LoadedRedirector->GetPathName())
2748 Цикл с условием — while (UObjectRedirector* Redirector = Cast<UObjectRedirector>(RequestedStreamable->Target))
2750   Записывает в RequestedStreamable->Target значение Redirector->DestinationObject
2752   Если (!RequestedStreamable->Target)
2754     Записывает в RequestedStreamable->bLoadFailed значение true
2755     Вызывает UE_LOGF(LogStreamableManager, Warning, "Destination of redirector was not found %ls -> %ls.", *RequestedPath.ToString(), *Redirector->GetPathName())
2757     Возвращает RequestedPath
2761 Объявляет — FSoftObjectPath NewPath(RequestedStreamable->Target->GetPathName());
2762 Вызывает UE_LOGF(LogStreamableManager, Verbose, "     Which redirected to %ls", *NewPath.ToString())
2765 Вызывает StreamableRedirects.Add(RequestedPath, FRedirectedPath(NewPath, LoadedRedirector))
2768 Вызывает StreamableItems.Remove(RequestedPath)
2770 Если (FStreamable** FoundStreamable = StreamableItems.Find(NewPath))
2776   Вызывает RequestedStreamable->LoadingHandles.Append(MoveTemp((*FoundStreamable)->LoadingHandles))
2777   Вызывает RequestedStreamable->ActiveHandles.Append(MoveTemp((*FoundStreamable)->ActiveHandles))
2780   Операция — delete *FoundStreamable
2784 Вызывает StreamableItems.Add(NewPath, RequestedStreamable)
2786 Возвращает NewPath
```

<a id="sym-1354595"></a>

## TrackRenderAssetEvent

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 33 · prototype

```
bool TrackRenderAssetEvent(struct FStreamingRenderAsset * StreamingRenderAsset,UStreamableRenderAsset * RenderAsset,bool bForceMipLevelsToBeResident,const FRenderAssetStreamingManager * Manager)
```

Реализация для этой записи пока не установлена.

<a id="sym-1354596"></a>

## UStreamableRenderAsset::UStreamableRenderAsset

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 35 · function

```
UStreamableRenderAsset::UStreamableRenderAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–49

```
36 Инициализирует — : Super(ObjectInitializer)
38 Вызывает check(sizeof(FStreamableRenderResourceState) == sizeof(uint64))
40 Если (FSimpleStreamableAssetManager::IsEnabled())
44   Записывает в SSAMAssetHandle значение FSimpleStreamableAssetManager::AllocateAssetHandle()
47 Вызывает SetNoRefStreamingLODBias(-1)
48 Вызывает NoRefStreamingLODBias.SetQualityLevelCVarForCooking(GNoRefBiasQualityLevelCVarName, GNoRefBiasQualityLevelScalabilitySection)
```

<a id="sym-1354597"></a>

## UStreamableRenderAsset::~UStreamableRenderAsset

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 51 · prototype

```
UStreamableRenderAsset::~UStreamableRenderAsset()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1354598"></a>

## UStreamableRenderAsset::RegisterMipLevelChangeCallback

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 53 · function

```
void UStreamableRenderAsset::RegisterMipLevelChangeCallback(IPrimitiveComponent * Component,int32 LODIndex,float TimeoutSecs,bool bOnStreamIn,FLODStreamingCallback && Callback)
```

AST · строки 53–72

```
55 Вызывает check(IsInGameThread())
57 Если (StreamingIndex != INDEX_NONE)
59   Объявляет — const int32 ExpectedResidentMips = CachedSRRState.MaxNumLODs - (LODIndex - CachedSRRState.AssetLODBias);
60   Если (bOnStreamIn == (CachedSRRState.NumResidentLODs >= ExpectedResidentMips))
62     Вызывает Callback(Component, this, ELODStreamingCallbackResult::Success)
63     Завершает вызов без значения
66   Операция — new (MipChangeCallbacks) FLODStreamingCallbackPayload(Component, FApp::GetCurrentTime() + TimeoutSecs, ExpectedResidentMips, bOnStreamIn, MoveTemp(Callback))
68 Иначе
70   Вызывает Callback(Component, this, ELODStreamingCallbackResult::StreamingDisabled)
```

<a id="sym-1354599"></a>

## UStreamableRenderAsset::RegisterMipLevelChangeCallback

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 74 · function

```
void UStreamableRenderAsset::RegisterMipLevelChangeCallback(IPrimitiveComponent * Component,float TimeoutStartSecs,FLODStreamingCallback && CallbackStreamingStart,float TimeoutDoneSecs,FLODStreamingCallback && CallbackStreamingDone)
```

AST · строки 74–92

```
76 Вызывает check(IsInGameThread())
78 Если (StreamingIndex != INDEX_NONE)
80   Если (CachedSRRState.NumRequestedLODs > CachedSRRState.NumNonStreamingLODs && CachedSRRState.NumResidentLODs >= CachedSRRState.NumRequestedLODs)
82     Вызывает CallbackStreamingDone(Component, this, ELODStreamingCallbackResult::Success)
83     Завершает вызов без значения
86   Операция — new (MipChangeCallbacks) FLODStreamingCallbackPayload(Component, FApp::GetCurrentTime() + TimeoutStartSecs, MoveTemp(CallbackStreamingStart), FApp::GetCurrentTime() + TimeoutDoneSecs, MoveTemp(CallbackStreamingDone))
88 Иначе
90   Вызывает CallbackStreamingDone(Component, this, ELODStreamingCallbackResult::StreamingDisabled)
```

<a id="sym-1354600"></a>

## UStreamableRenderAsset::RemoveMipLevelChangeCallback

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 94 · function

```
void UStreamableRenderAsset::RemoveMipLevelChangeCallback(IPrimitiveComponent * Component)
```

AST · строки 94–106

```
96 Вызывает check(IsInGameThread())
98 Цикл — for (int32 Idx = 0; Idx < MipChangeCallbacks.Num(); ++Idx)
100   Если (MipChangeCallbacks[Idx].Component == Component)
102     Вызывает MipChangeCallbacks[Idx].CallbackDone(Component, this, ELODStreamingCallbackResult::ComponentRemoved)
103     Вызывает MipChangeCallbacks.RemoveAtSwap(Idx--)
```

<a id="sym-1354601"></a>

## UStreamableRenderAsset::RemoveMipLevelChangeCallback

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 108 · function

```
void UStreamableRenderAsset::RemoveMipLevelChangeCallback(UPrimitiveComponent * Component)
```

AST · строки 108–114

```
110 Если (Component)
112   Вызывает RemoveMipLevelChangeCallback(Component->GetPrimitiveComponentInterface())
```

<a id="sym-1354602"></a>

## UStreamableRenderAsset::RemoveAllMipLevelChangeCallbacks

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 116 · function

```
void UStreamableRenderAsset::RemoveAllMipLevelChangeCallbacks()
```

AST · строки 116–124

```
118 Цикл — for (int32 Idx = 0; Idx < MipChangeCallbacks.Num(); ++Idx)
120   Объявляет — const FLODStreamingCallbackPayload& Payload = MipChangeCallbacks[Idx];
121   Вызывает Payload.CallbackDone(Payload.Component, this, ELODStreamingCallbackResult::AssetRemoved)
123 Вызывает MipChangeCallbacks.Empty()
```

<a id="sym-1354603"></a>

## UStreamableRenderAsset::TickMipLevelChangeCallbacks

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 126 · function

```
void UStreamableRenderAsset::TickMipLevelChangeCallbacks(TArray<UStreamableRenderAsset * > * DeferredTickCBAssets)
```

AST · строки 126–182

```
128 Если (MipChangeCallbacks.Num() > 0)
130   Если (DeferredTickCBAssets)
132     Вызывает DeferredTickCBAssets->Add(this)
133     Завершает вызов без значения
136   Объявляет — const double Now = FApp::GetCurrentTime();
137   Объявляет — const int32 ResidentMips = CachedSRRState.NumResidentLODs;
139   Цикл — for (int32 Idx = 0; Idx < MipChangeCallbacks.Num(); ++Idx)
141     Объявляет — FLODStreamingCallbackPayload& Payload = MipChangeCallbacks[Idx];
142     Если (PendingUpdate && Payload.CallbackStart)
144       Вызывает Payload.CallbackStart(Payload.Component, this, ELODStreamingCallbackResult::Success)
145       Вызывает Payload.CallbackStart.Reset()
147     Если (Payload.bIsExpectedResidentMipPayload)
149       Если (Payload.bOnStreamIn == (ResidentMips >= Payload.ExpectedResidentMips))
151         Вызывает Payload.CallbackDone(Payload.Component, this, ELODStreamingCallbackResult::Success)
152         Вызывает MipChangeCallbacks.RemoveAt(Idx--)
153         Переходит к следующей итерации — continue;
156     Иначе
156       Если (CachedSRRState.NumRequestedLODs != CachedSRRState.NumNonStreamingLODs && ResidentMips >= CachedSRRState.NumRequestedLODs)
159         Если (Payload.CallbackStart)
161           Вызывает Payload.CallbackStart(Payload.Component, this, ELODStreamingCallbackResult::Success)
163         Вызывает Payload.CallbackDone(Payload.Component, this, ELODStreamingCallbackResult::Success)
164         Вызывает MipChangeCallbacks.RemoveAt(Idx--)
165         Переходит к следующей итерации — continue;
168     Если (Now > Payload.DeadlineStart && Payload.CallbackStart)
170       Вызывает Payload.CallbackStart(Payload.Component, this, ELODStreamingCallbackResult::TimedOut)
171       Вызывает MipChangeCallbacks.RemoveAt(Idx--)
172       Переходит к следующей итерации — continue;
175     Если (Now > Payload.DeadlineDone)
177       Вызывает Payload.CallbackDone(Payload.Component, this, ELODStreamingCallbackResult::TimedOut)
178       Вызывает MipChangeCallbacks.RemoveAt(Idx--)
```

<a id="sym-1354604"></a>

## FResourceSizeNeedsUpdating::Get

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 187 · function

```
FResourceSizeNeedsUpdating & FResourceSizeNeedsUpdating::Get()
```

Границы Ctags · строки 187–191

```
189 Объявляет — static FResourceSizeNeedsUpdating Singleton;
190 Возвращает Singleton
```

<a id="sym-1354605"></a>

## FResourceSizeNeedsUpdating::Add

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 193 · function

```
void FResourceSizeNeedsUpdating::Add(UObject * InObject)
```

AST · строки 193–209

```
195 Объявляет — TWeakObjectPtr<UObject> NewValue(InObject);
196 Объявляет — const uint32 NewHash = GetTypeHash(NewValue);
198 Объявляет — FScopeLock ScopeLock(&Lock);
199 Объявляет — const int32 OriginalNum = Pending.Num();
200 Вызывает Pending.AddByHash(NewHash, MoveTemp(NewValue))
205 Если (OriginalNum == 0)
207   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FResourceSizeNeedsUpdating::BroadcastOnObjectPropertyChanged))
```

<a id="sym-1354606"></a>

## FResourceSizeNeedsUpdating::BroadcastOnObjectPropertyChanged

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 213 · function

```
bool FResourceSizeNeedsUpdating::BroadcastOnObjectPropertyChanged(float DeltaTime)
```

AST · строки 213–237

```
215 Вызывает check(IsInGameThread())
216 Если (IsInGameThread())
218   Объявляет — FScopeLock ScopeLock(&Lock);
219   Если (Pending.Num() > 0)
221     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FResourceSizeNeedsUpdating::BroadcastOnObjectPropertyChanged)
222     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
223     Перебор — for (const TWeakObjectPtr<UObject>& WeakObjectPtr : Pending)
225       Если (UObject* Obj = WeakObjectPtr.Get())
228         Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(Obj, EmptyPropertyChangedEvent)
231     Вызывает Pending.Empty()
236 Возвращает false
```

<a id="sym-1354607"></a>

## UStreamableRenderAsset::TickStreaming

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 244 · function

```
void UStreamableRenderAsset::TickStreaming(ETickStreamingFlags Flags,TArray<UStreamableRenderAsset * > * DeferredTickCBAssets)
```

AST · строки 244–281

```
247 Если (PendingUpdate)
250   Вызывает PendingUpdate->Tick(GIsThreadedRendering ? FRenderAssetUpdate::TT_None : FRenderAssetUpdate::TT_Render)
252   Если (PendingUpdate->IsCompleted())
254     Если (PendingUpdate->IsSuccessfullyFinished())
256       Записывает в CachedSRRState.NumResidentLODs значение CachedSRRState.NumRequestedLODs
258     Иначе
260       Вызывает checkf(PendingUpdate->IsCancelled(), TEXT("Invalid completion of streaming request for asset %s of type %s."), *GetName(), *GetClass()->GetName())
261       Записывает в CachedSRRState.NumRequestedLODs значение CachedSRRState.NumResidentLODs
264     Вызывает PendingUpdate.SafeRelease()
266     Ветка препроцессора — #if WITH_EDITOR
267       Если (StreamableRenderAsset::bAllowUpdateResourceSize && GIsEditor && EnumHasAnyFlags(Flags, ETickStreamingFlags::SendCompletionEvents))
271         Вызывает FResourceSizeNeedsUpdating::Get().Add(this)
277 Если (EnumHasAnyFlags(Flags, ETickStreamingFlags::SendCompletionEvents))
279   Вызывает TickMipLevelChangeCallbacks(DeferredTickCBAssets)
```

<a id="sym-1354608"></a>

## UStreamableRenderAsset::SetForceMipLevelsToBeResident

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 283 · function

```
void UStreamableRenderAsset::SetForceMipLevelsToBeResident(float Seconds,int32 CinematicLODGroupMask)
```

AST · строки 283–297

```
285 Объявляет — const int32 LODGroup = GetLODGroupForStreaming();
286 Если (CinematicLODGroupMask && LODGroup >= 0 && LODGroup < UE_ARRAY_COUNT(FMath::BitFlag))
288   Объявляет — const uint32 TextureGroupBitfield = (uint32)CinematicLODGroupMask;
289   Записывает в bUseCinematicMipLevels значение !!(TextureGroupBitfield & FMath::BitFlag[LODGroup])
291 Иначе
293   Записывает в bUseCinematicMipLevels значение false
296 Записывает в ForceMipLevelsToBeResidentTimestamp значение FApp::GetCurrentTime() + Seconds
```

<a id="sym-1354609"></a>

## UStreamableRenderAsset::CancelPendingStreamingRequest

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 299 · function

```
void UStreamableRenderAsset::CancelPendingStreamingRequest()
```

AST · строки 299–305

```
301 Если (PendingUpdate && !PendingUpdate->IsCancelled())
303   Вызывает PendingUpdate->Abort()
```

<a id="sym-1354610"></a>

## UStreamableRenderAsset::HasPendingInitOrStreaming

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 307 · function

```
bool UStreamableRenderAsset::HasPendingInitOrStreaming() const
```

AST · строки 307–333

```
309 Если (!!PendingUpdate)
311   Возвращает true
314 Если (CachedSRRState.IsValid())
317   Если (CachedSRRState.bHasPendingInitHint)
319     Если (HasPendingRenderResourceInitialization())
321       Возвращает true
323     Иначе
323       Если (IsInGameThread())
325         Записывает в CachedSRRState.bHasPendingInitHint значение false
329   Возвращает false
332 Возвращает HasPendingRenderResourceInitialization()
```

<a id="sym-1354611"></a>

## UStreamableRenderAsset::IsPendingStreamingRequestLocked

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 336 · function

```
bool UStreamableRenderAsset::IsPendingStreamingRequestLocked() const
```

AST · строки 336–339

```
338 Возвращает PendingUpdate && PendingUpdate->IsLocked()
```

<a id="sym-1354612"></a>

## UStreamableRenderAsset::LinkStreaming

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 341 · function

```
void UStreamableRenderAsset::LinkStreaming()
```

AST · строки 341–356

```
344 Объявляет — EStreamableRenderAssetType RenderAssetType = GetRenderAssetType();
345 Если (!IsTemplate() && RenderResourceSupportsStreaming() && IStreamingManager::Get().IsRenderAssetStreamingEnabled(RenderAssetType))
347   Если (StreamingIndex == INDEX_NONE)
349     Вызывает IStreamingManager::Get().GetRenderAssetStreamingManager().AddStreamingRenderAsset(this)
352 Иначе
354   Вызывает UnlinkStreaming()
```

<a id="sym-1354613"></a>

## UStreamableRenderAsset::UnlinkStreaming

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 358 · function

```
void UStreamableRenderAsset::UnlinkStreaming()
```

AST · строки 358–369

```
360 Если (StreamingIndex != INDEX_NONE)
362   Вызывает IStreamingManager::Get().GetRenderAssetStreamingManager().RemoveStreamingRenderAsset(this)
365   Записывает в ForceMipLevelsToBeResidentTimestamp значение 0
367   Вызывает RemoveAllMipLevelChangeCallbacks()
```

<a id="sym-1354614"></a>

## UStreamableRenderAsset::IsFullyStreamedIn

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 371 · function

```
bool UStreamableRenderAsset::IsFullyStreamedIn()
```

AST · строки 371–403

```
377 Объявляет — int32 FullyStreamedNumLODs = CachedSRRState.MaxNumLODs - NumCinematicMipLevels;
380 Если (!CachedSRRState.IsValid() || !CachedSRRState.bSupportsStreaming || CachedSRRState.NumResidentLODs >= FullyStreamedNumLODs)
384   Возвращает true
387 Ветка препроцессора — #if WITH_EDITOR
388   Объявляет — UPackage* Package = GetOutermost();
389   Если (Package && Package->bIsCookedForEditor && CachedSRRState.NumNonOptionalLODs < CachedSRRState.MaxNumLODs && IStreamingManager::Get().IsRenderAssetStreamingEnabled(EStreamableRenderAssetType::None))
394     Возвращает IStreamingManager::Get().GetRenderAssetStreamingManager().IsFullyStreamedIn(this)
400 Вызывает ensureMsgf(CachedSRRState.NumResidentLODs != CachedSRRState.NumNonOptionalLODs, TEXT("IsFullyStreamedIn() is being called on (%s) which might not have optional LODs mounted."), *GetFName().ToString())
402 Возвращает false
```

<a id="sym-1354615"></a>

## UStreamableRenderAsset::WaitForPendingInitOrStreaming

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 405 · function

```
void UStreamableRenderAsset::WaitForPendingInitOrStreaming(ETickStreamingFlags Flags)
```

AST · строки 405–432

```
407 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStreamableRenderAsset::WaitForPendingInitOrStreaming)
415 Цикл с условием — while (HasPendingInitOrStreaming())
418   Вызывает TickStreaming(Flags)
420   Вызывает FlushRenderingCommands()
423   Если (HasPendingInitOrStreaming())
426     Вызывает ensure(!IsAssetStreamingSuspended())
429     Вызывает FPlatformProcess::Sleep(RENDER_ASSET_STREAMING_SLEEP_DT)
```

<a id="sym-1354616"></a>

## UStreamableRenderAsset::WaitForStreaming

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 434 · function

```
void UStreamableRenderAsset::WaitForStreaming(ETickStreamingFlags Flags)
```

AST · строки 434–446

```
437 Вызывает WaitForPendingInitOrStreaming(Flags)
439 Если (IsStreamable())
442   Вызывает IStreamingManager::Get().GetRenderAssetStreamingManager().UpdateIndividualRenderAsset(this)
444   Вызывает WaitForPendingInitOrStreaming(Flags)
```

<a id="sym-1354617"></a>

## UStreamableRenderAsset::BeginDestroy

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 448 · function

```
void UStreamableRenderAsset::BeginDestroy()
```

AST · строки 448–486

```
450 Вызывает Super::BeginDestroy()
453 Вызывает CancelPendingStreamingRequest()
456 Вызывает UnlinkStreaming()
459 Вызывает TrackRenderAssetEvent(nullptr, this, false, nullptr)
461 Если (FSimpleStreamableAssetManager::IsEnabled())
476   Объявляет — const FSSAMAssetHandle Captured = AutoRTFM::Open([&] { return SSAMAssetHandle.Exchange(FSSAMAssetHandle{}); });
481   Вызывает AutoRTFM::OnCommit([Captured] { FSimpleStreamableAssetManager::QueueRegisteredAssetHandleRelease(Captured); })
```

<a id="sym-1354618"></a>

## UStreamableRenderAsset::BeginDestroy::__anon4d155cb80102

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 477 · function

```
UStreamableRenderAsset::BeginDestroy::__anon4d155cb80102
```

Лямбда AST · строки 477–479

```
476 Захват лямбды — [&]
478 Возвращает SSAMAssetHandle.Exchange(FSSAMAssetHandle{})
```

<a id="sym-1354619"></a>

## UStreamableRenderAsset::BeginDestroy::__anon4d155cb80202

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 482 · function

```
UStreamableRenderAsset::BeginDestroy::__anon4d155cb80202
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — [Captured]
483 Вызывает FSimpleStreamableAssetManager::QueueRegisteredAssetHandleRelease(Captured)
```

<a id="sym-1354620"></a>

## UStreamableRenderAsset::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 488 · function

```
bool UStreamableRenderAsset::IsReadyForFinishDestroy()
```

AST · строки 488–515

```
490 Если (!Super::IsReadyForFinishDestroy())
492   Возвращает false
495 Если (PendingUpdate)
497   Объявляет — bool bCanBeReleased = false;
498   Если (GEnableAssetUpdateAbandons && PendingUpdate->CanAbandon())
500     Вызывает IStreamingManager::Get().GetRenderAssetStreamingManager().OnRenderAssetUpdateAbandoned(this, PendingUpdate)
501     Записывает в bCanBeReleased значение true
503   Иначе
503     Если (FRenderAssetUpdateHelper::TickRenderAssetUpdateForGarbageCollection(PendingUpdate))
505       Записывает в bCanBeReleased значение true
508   Если (bCanBeReleased)
510     Вызывает PendingUpdate.SafeRelease()
514 Возвращает !PendingUpdate.IsValid()
```

<a id="sym-1354621"></a>

## UStreamableRenderAsset::GetCurrentNoRefStreamingLODBias

Source/Runtime/Engine/Private/StreamableRenderAsset.cpp, строка 517 · function

```
int32 UStreamableRenderAsset::GetCurrentNoRefStreamingLODBias() const
```

AST · строки 517–520

```
519 Возвращает GetNoRefStreamingLODBias().GetValue(GNoRefBiasQualityLevel)
```

<a id="sym-1354622"></a>

## StreamedAudioChunkSeekTable_Private::DeltaEncode

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 12 · function

```
void StreamedAudioChunkSeekTable_Private::DeltaEncode(const TArray<uint32> & InValues,TArray<uint16> & OutDeltas)
```

AST · строки 12–23

```
14 Если (InValues.Num() > 0)
16   Вызывает OutDeltas.SetNum(InValues.Num())
17   Цикл — for (int32 i = 1; i < InValues.Num(); ++i)
19     Объявляет — int32 Delta = InValues[i] - InValues[i - 1];
20     Записывает в OutDeltas[i] значение IntCastChecked<uint16>(Delta)
```

<a id="sym-1354623"></a>

## StreamedAudioChunkSeekTable_Private::DeltaDecode

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 24 · function

```
void StreamedAudioChunkSeekTable_Private::DeltaDecode(const TArray<uint16> & InDeltas,TArray<uint32> & OutValues,uint32 StartingValue=0)
```

AST · строки 24–33

```
26 Вызывает OutValues.SetNum(InDeltas.Num())
27 Объявляет — uint32 Sum = StartingValue;
28 Цикл — for (int32 i = 0; i < InDeltas.Num(); ++i)
30   Обновляет Sum операцией += с InDeltas[i]
31   Записывает в OutValues[i] значение Sum
```

<a id="sym-1354624"></a>

## FStreamedAudioChunkSeekTable::GetVersion

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 36 · function

```
int16 FStreamedAudioChunkSeekTable::GetVersion()
```

AST · строки 36–40

```
38 Объявляет — static constexpr int16 Version = 0;
39 Возвращает Version
```

<a id="sym-1354625"></a>

## FStreamedAudioChunkSeekTable::SetMode

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 42 · function

```
void FStreamedAudioChunkSeekTable::SetMode(EChunkSeekTableMode InMode)
```

AST · строки 42–46

```
44 Записывает в Mode значение InMode
45 Записывает в Impl значение CreateImpl(InMode)
```

<a id="sym-1354626"></a>

## FStreamedAudioChunkSeekTable::Reset

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 48 · function

```
void FStreamedAudioChunkSeekTable::Reset()
```

Передаёт управление SetMode с аргументами Mode. Сам вызов записан как отдельная инструкция.

AST · строки 48–52

```
51 Вызывает SetMode(Mode)
```

<a id="sym-1354627"></a>

## FStreamedAudioChunkSeekTable::FStreamedAudioChunkSeekTable

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 54 · function

```
FStreamedAudioChunkSeekTable::FStreamedAudioChunkSeekTable(EChunkSeekTableMode InMode)
```

Передаёт управление SetMode с аргументами InMode. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает SetMode(InMode)
```

<a id="sym-1354628"></a>

## FStreamedAudioChunkSeekTable::Parse

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 59 · function

```
bool FStreamedAudioChunkSeekTable::Parse(const uint8 * InMemory,uint32 InSize,uint32 & OutOffset,FStreamedAudioChunkSeekTable & OutTable)
```

AST · строки 59–71

```
61 Объявляет — FMemoryReaderView Reader(MakeArrayView(InMemory, InSize));
62 Вызывает OutTable.Reset()
63 Если (OutTable.Serialize(Reader))
65   Объявляет — int32 Size = Reader.Tell();
66   Обновляет OutOffset операцией += с Size
67   Вызывает UE_LOGF(LogAudio, VeryVerbose, "Successfully parsed seektable: Entries=%d, Size=%d", OutTable.Num(), Size)
68   Возвращает true
70 Возвращает false
```

<a id="sym-1354629"></a>

## FStreamedAudioChunkSeekTable::GetMagic

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 73 · function

```
uint32 FStreamedAudioChunkSeekTable::GetMagic()
```

AST · строки 73–77

```
76 Возвращает (uint32)'KEES'
```

<a id="sym-1354630"></a>

## FStreamedAudioChunkSeekTable::Serialize

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 79 · function

```
bool FStreamedAudioChunkSeekTable::Serialize(FArchive & Ar)
```

AST · строки 79–113

```
83 Вызывает check(Impl.IsValid())
84 Если (Ar.IsSaving() && Impl->Num() == 0)
86   Возвращает true
91 Объявляет — uint32 Magic = GetMagic();
92 Операция — Ar << Magic
93 Если (Magic != GetMagic())
95   Возвращает false
99 Объявляет — uint8 ModeAsByte = static_cast<uint8>(Mode);
100 Операция — Ar << ModeAsByte
102 Если (Ar.IsLoading())
104   Объявляет — EChunkSeekTableMode NewMode = static_cast<EChunkSeekTableMode>(ModeAsByte);
105   Если (NewMode!=Mode)
107     Вызывает SetMode(NewMode)
111 Вызывает check(Impl.IsValid())
112 Возвращает Impl->Serialize(Ar)
```

<a id="sym-1354631"></a>

## FConstantRateSeekTable::CalcSize

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 121 · function

```
int32 FConstantRateSeekTable::CalcSize(int32 NumEntries)
```

AST · строки 121–129

```
124 Объявляет — static const int32 SizeOfHeader = sizeof(StartTimeOffset) + sizeof(AudioFramesPerEntry);
125 Объявляет — static const int32 SizePerEntry = sizeof(uint16);
128 Возвращает SizeOfHeader + (SizePerEntry * NumEntries) + sizeof(int32)
```

<a id="sym-1354632"></a>

## FConstantRateSeekTable::Num

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 131 · function

```
int32 FConstantRateSeekTable::Num() const
```

Возвращает результат Table.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Table.Num()
```

<a id="sym-1354633"></a>

## FConstantRateSeekTable::Add

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 135 · function

```
void FConstantRateSeekTable::Add(uint32 InTimeInAudioFrames,uint32 InOffset)
```

AST · строки 135–149

```
137 Если (Table.IsEmpty())
139   Записывает в StartTimeOffset значение InTimeInAudioFrames
141 Иначе
141   Если (Table.Num() == 1)
144     Вызывает check(InTimeInAudioFrames > StartTimeOffset)
145     Объявляет — int32 DeltaFrames = InTimeInAudioFrames - StartTimeOffset;
146     Записывает в AudioFramesPerEntry значение IntCastChecked<uint16>(DeltaFrames)
148 Вызывает Table.Add(InOffset)
```

<a id="sym-1354634"></a>

## FConstantRateSeekTable::FindOffset

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 151 · function

```
uint32 FConstantRateSeekTable::FindOffset(uint32 InTimeInAudioFrames) const
```

AST · строки 151–162

```
153 Если (!Table.IsEmpty() && AudioFramesPerEntry > 0)
155   Объявляет — int32 Index = (InTimeInAudioFrames - StartTimeOffset) / AudioFramesPerEntry;
156   Если (Table.IsValidIndex(Index))
158     Возвращает Table[Index]
161 Возвращает INDEX_NONE
```

<a id="sym-1354635"></a>

## FConstantRateSeekTable::FindTime

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 164 · function

```
uint32 FConstantRateSeekTable::FindTime(uint32 InOffset) const
```

AST · строки 164–183

```
166 Если (!Table.IsEmpty() && AudioFramesPerEntry > 0 && StartTimeOffset >= 0)
168   Если (InOffset == 0)
170     Возвращает StartTimeOffset
172   Иначе
174     Объявляет — int32 Index = Table.Find(InOffset);
175     Если (INDEX_NONE != Index)
177       Объявляет — uint32 TimeInSamples = StartTimeOffset + (Index * AudioFramesPerEntry);
178       Возвращает TimeInSamples
182 Возвращает INDEX_NONE
```

<a id="sym-1354636"></a>

## FConstantRateSeekTable::Serialize

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 185 · function

```
bool FConstantRateSeekTable::Serialize(FArchive & Ar)
```

AST · строки 185–202

```
187 Операция — Ar << AudioFramesPerEntry
188 Операция — Ar << StartTimeOffset
190 Если (Ar.IsSaving())
192   Вызывает Encode(Ar)
194 Иначе
194   Если (Ar.IsLoading())
196     Если (!Decode(Ar))
198       Возвращает false
201 Возвращает true
```

<a id="sym-1354637"></a>

## FConstantRateSeekTable::Encode

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 203 · function

```
void FConstantRateSeekTable::Encode(FArchive & Ar) const
```

AST · строки 203–210

```
205 Объявляет — TArray<uint16> Deltas;
206 Вызывает StreamedAudioChunkSeekTable_Private::DeltaEncode(Table,Deltas)
209 Операция — Ar << Deltas
```

<a id="sym-1354638"></a>

## FConstantRateSeekTable::Decode

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 211 · function

```
bool FConstantRateSeekTable::Decode(FArchive & Ar)
```

AST · строки 211–219

```
213 Объявляет — TArray<uint16> Deltas;
214 Операция — Ar << Deltas
216 Вызывает StreamedAudioChunkSeekTable_Private::DeltaDecode(Deltas,Table)
217 Объявляет — TArray<uint8> Bytes;
218 Возвращает true
```

<a id="sym-1354639"></a>

## FConstantRateSeekTable::GetAt

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 221 · function

```
bool FConstantRateSeekTable::GetAt(const uint32 InIndex,uint32 & OutOffset,uint32 & OutTime) const
```

AST · строки 221–230

```
223 Если (Table.IsValidIndex(InIndex))
225   Записывает в OutTime значение AudioFramesPerEntry * InIndex
226   Записывает в OutOffset значение Table[InIndex]
227   Возвращает true
229 Возвращает false
```

<a id="sym-1354640"></a>

## FVariableRateSeekTable::CalcSize

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 238 · function

```
int32 FVariableRateSeekTable::CalcSize(int32 NumEntries)
```

AST · строки 238–246

```
241 Объявляет — static const int32 SizeOfHeader = sizeof(uint32);
242 Объявляет — static const int32 SizePerEntry = sizeof(uint16) + sizeof(uint16);
245 Возвращает SizeOfHeader + (SizePerEntry * NumEntries) + sizeof(int32) + sizeof(int32)
```

<a id="sym-1354641"></a>

## FVariableRateSeekTable::Add

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 248 · function

```
void FVariableRateSeekTable::Add(uint32 InTimeInAudioFrames,uint32 InOffset)
```

AST · строки 248–252

```
250 Вызывает Offsets.Add(InOffset)
251 Вызывает Times.Add(InTimeInAudioFrames)
```

<a id="sym-1354642"></a>

## FVariableRateSeekTable::Num

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 253 · function

```
int32 FVariableRateSeekTable::Num() const
```

AST · строки 253–257

```
255 Вызывает check(Offsets.Num() == Times.Num())
256 Возвращает Times.Num()
```

<a id="sym-1354643"></a>

## FVariableRateSeekTable::FindOffset

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 258 · function

```
uint32 FVariableRateSeekTable::FindOffset(uint32 InTimeInAudioFrames) const
```

AST · строки 258–271

```
260 Вызывает check(Offsets.Num() == Times.Num())
261 Объявляет — const int32 Index = Algo::UpperBound(Times, InTimeInAudioFrames) - 1;
262 Если (Offsets.IsValidIndex(Index))
264   Если (Index > 0)
266     Возвращает Offsets[Index]
268   Возвращает Offsets[0]
270 Возвращает INDEX_NONE
```

<a id="sym-1354644"></a>

## FVariableRateSeekTable::FindTime

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 273 · function

```
uint32 FVariableRateSeekTable::FindTime(uint32 InOffset) const
```

AST · строки 273–282

```
275 Вызывает check(Offsets.Num() == Times.Num())
276 Объявляет — const int32 Index = Algo::LowerBound(Offsets, InOffset);
277 Если (Offsets.IsValidIndex(Index))
279   Возвращает Times[Index]
281 Возвращает INDEX_NONE
```

<a id="sym-1354645"></a>

## FVariableRateSeekTable::Serialize

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 284 · function

```
bool FVariableRateSeekTable::Serialize(FArchive & Ar)
```

AST · строки 284–298

```
286 Если (Ar.IsSaving())
288   Вызывает Encode(Ar)
290 Иначе
290   Если (Ar.IsLoading())
292     Если (!Decode(Ar))
294       Возвращает false
297 Возвращает true
```

<a id="sym-1354646"></a>

## FVariableRateSeekTable::Encode

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 300 · function

```
void FVariableRateSeekTable::Encode(FArchive & Ar) const
```

AST · строки 300–312

```
302 Объявляет — TArray<uint16> DeltaOffsets;
303 Вызывает StreamedAudioChunkSeekTable_Private::DeltaEncode(Offsets,DeltaOffsets)
304 Операция — Ar << DeltaOffsets
306 Объявляет — uint32 FirstTimeItem = Times.Num() > 0 ? Times[0] : 0;
307 Операция — Ar << FirstTimeItem
309 Объявляет — TArray<uint16> DeltaTimes;
310 Вызывает StreamedAudioChunkSeekTable_Private::DeltaEncode(Times, DeltaTimes)
311 Операция — Ar << DeltaTimes
```

<a id="sym-1354647"></a>

## FVariableRateSeekTable::Decode

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 314 · function

```
bool FVariableRateSeekTable::Decode(FArchive & Ar)
```

AST · строки 314–327

```
316 Объявляет — TArray<uint16> DeltaOffsets;
317 Операция — Ar << DeltaOffsets
318 Вызывает StreamedAudioChunkSeekTable_Private::DeltaDecode(DeltaOffsets, Offsets)
320 Объявляет — uint32 FirstTimeItem = 0;
321 Операция — Ar << FirstTimeItem
323 Объявляет — TArray<uint16> DeltaTimes;
324 Операция — Ar << DeltaTimes
325 Вызывает StreamedAudioChunkSeekTable_Private::DeltaDecode(DeltaTimes, Times, FirstTimeItem)
326 Возвращает true
```

<a id="sym-1354648"></a>

## FVariableRateSeekTable::GetAt

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 329 · function

```
bool FVariableRateSeekTable::GetAt(const uint32 InIndex,uint32 & OutOffset,uint32 & OutTime) const
```

AST · строки 329–338

```
331 Если (Offsets.IsValidIndex(InIndex) && Times.IsValidIndex(InIndex))
333   Записывает в OutTime значение Times[InIndex]
334   Записывает в OutOffset значение Offsets[InIndex]
335   Возвращает true
337 Возвращает false
```

<a id="sym-1354649"></a>

## FStreamedAudioChunkSeekTable::CreateImpl

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 341 · function

```
TUniquePtr<FStreamedAudioChunkSeekTable::ISeekTableImpl> FStreamedAudioChunkSeekTable::CreateImpl(EChunkSeekTableMode InMode)
```

AST · строки 341–354

```
343 Выбор ветви — switch(InMode)
345   Ветка EChunkSeekTableMode::ConstantSamplesPerEntry
346     Возвращает MakeUnique<FConstantRateSeekTable>()
347   Ветка EChunkSeekTableMode::VariableSamplesPerEntry
348     Возвращает MakeUnique<FVariableRateSeekTable>()
349   Ветка default
350     Выходит из ближайшего цикла или switch — break;
352 Вызывает checkNoEntry()
353 Возвращает {}
```

<a id="sym-1354650"></a>

## FStreamedAudioChunkSeekTable::CalcSize

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 356 · function

```
int32 FStreamedAudioChunkSeekTable::CalcSize(int32 InNumEntries,EChunkSeekTableMode InMode)
```

AST · строки 356–380

```
361 Если (InNumEntries == 0)
363   Возвращает 0
367 Объявляет — static const int32 HeaderSize = sizeof(uint32) + sizeof(uint8);
369 Выбор ветви — switch (InMode)
371   Ветка EChunkSeekTableMode::ConstantSamplesPerEntry
372     Возвращает HeaderSize + FConstantRateSeekTable::CalcSize(InNumEntries)
373   Ветка EChunkSeekTableMode::VariableSamplesPerEntry
374     Возвращает HeaderSize + FVariableRateSeekTable::CalcSize(InNumEntries)
375   Ветка default
376     Выходит из ближайшего цикла или switch — break;
378 Вызывает checkNoEntry()
379 Возвращает 0
```

<a id="sym-1354651"></a>

## FStreamedAudioChunkSeekTable::CalcSize

Source/Runtime/Engine/Private/StreamedAudioChunkSeekTable.cpp, строка 382 · function

```
int32 FStreamedAudioChunkSeekTable::CalcSize() const
```

AST · строки 382–385

```
384 Возвращает CalcSize(Num(), Mode)
```

<a id="sym-1354652"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Engine/Private/Streaming/AbandonedRenderAssetUpdateManager.cpp, строка 11 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(TextureStreaming)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1354653"></a>

## FAbandonedRenderAssetUpdateManager::FAbandonedRenderAssetUpdateManager

Source/Runtime/Engine/Private/Streaming/AbandonedRenderAssetUpdateManager.cpp, строка 21 · function

```
FAbandonedRenderAssetUpdateManager::FAbandonedRenderAssetUpdateManager()
```

AST · строки 21–24

```
23 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FAbandonedRenderAssetUpdateManager::OnPostGarbageCollect)
```

<a id="sym-1354654"></a>

## FAbandonedRenderAssetUpdateManager::~FAbandonedRenderAssetUpdateManager

Source/Runtime/Engine/Private/Streaming/AbandonedRenderAssetUpdateManager.cpp, строка 26 · function

```
FAbandonedRenderAssetUpdateManager::~FAbandonedRenderAssetUpdateManager()
```

AST · строки 26–33

```
28 Вызывает UE_CLOGF(!AbandonedRenderAssetUpdates.IsEmpty(), LogContentStreaming, Warning, "FAbandonedRenderAssetUpdateManager shutdown before processing %d render asset updates", AbandonedRenderAssetUpdates.Num())
32 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().RemoveAll(this)
```

<a id="sym-1354655"></a>

## FAbandonedRenderAssetUpdateManager::OnAbandoned

Source/Runtime/Engine/Private/Streaming/AbandonedRenderAssetUpdateManager.cpp, строка 35 · function

```
void FAbandonedRenderAssetUpdateManager::OnAbandoned(UStreamableRenderAsset * OwningRenderAsset,TRefCountPtr<class FRenderAssetUpdate> RenderAssetUpdate)
```

AST · строки 35–41

```
37 Вызывает UE_CLOGF(!IsInGameThread(), LogContentStreaming, Fatal, "FAbandonedRenderAssetUpdateManager::OnAbandoned is expected to only be called on the game thread")
38 Вызывает RenderAssetUpdate->OnAbandoned()
39 Вызывает AbandonedRenderAssetUpdates.Add(RenderAssetUpdate)
40 Вызывает UE_LOGF(LogContentStreaming, Log, "FAbandonedRenderAssetUpdateManager Abandoned pending render asset update [Name:%ls]", *OwningRenderAsset->GetName())
```

<a id="sym-1354656"></a>

## FAbandonedRenderAssetUpdateManager::OnPostGarbageCollect

Source/Runtime/Engine/Private/Streaming/AbandonedRenderAssetUpdateManager.cpp, строка 43 · function

```
void FAbandonedRenderAssetUpdateManager::OnPostGarbageCollect()
```

AST · строки 43–53

```
45 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAbandonedRenderAssetUpdateManager::OnPostGarbageCollect)
47 Если (GTickAbandonedRenderAssetUpdatesOnStreamingUpdate)
49   Завершает вызов без значения
52 Вызывает TickAbandoned()
```

<a id="sym-1354657"></a>

## FAbandonedRenderAssetUpdateManager::TickAbandoned

Source/Runtime/Engine/Private/Streaming/AbandonedRenderAssetUpdateManager.cpp, строка 55 · function

```
void FAbandonedRenderAssetUpdateManager::TickAbandoned()
```

AST · строки 55–70

```
57 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAbandonedRenderAssetUpdateManager::TickAbandoned)
58 Вызывает UE_CLOGF(!IsInGameThread(), LogContentStreaming, Fatal, "FAbandonedRenderAssetUpdateManager::TickAbandoned is expected to only tick on the game thread")
59 Объявляет — const int32 OutTotal = AbandonedRenderAssetUpdates.Num();
60 Цикл — for (auto It = AbandonedRenderAssetUpdates.CreateIterator(); It; ++It)
62   Если (FRenderAssetUpdateHelper::TickRenderAssetUpdateForGarbageCollection(*It))
64     Вызывает It.RemoveCurrentSwap()
67 Объявляет — const int32 OutCompleted = OutTotal - AbandonedRenderAssetUpdates.Num();
68 Вызывает CSV_CUSTOM_STAT(TextureStreaming, NumAbandonedRenderAssetUpdatesTotal, OutTotal, ECsvCustomStatOp::Set)
69 Вызывает CSV_CUSTOM_STAT(TextureStreaming, NumAbandonedRenderAssetUpdatesCompleted, OutCompleted, ECsvCustomStatOp::Set)
```

<a id="sym-1354658"></a>

## FAbandonedRenderAssetUpdateManager::FAbandonedRenderAssetUpdateManager

Source/Runtime/Engine/Private/Streaming/AbandonedRenderAssetUpdateManager.h, строка 20 · prototype

```
FAbandonedRenderAssetUpdateManager::FAbandonedRenderAssetUpdateManager()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354653)

<a id="sym-1354659"></a>

## FAbandonedRenderAssetUpdateManager::~FAbandonedRenderAssetUpdateManager

Source/Runtime/Engine/Private/Streaming/AbandonedRenderAssetUpdateManager.h, строка 21 · prototype

```
FAbandonedRenderAssetUpdateManager::~FAbandonedRenderAssetUpdateManager()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354654)

<a id="sym-1354660"></a>

## FAbandonedRenderAssetUpdateManager::OnAbandoned

Source/Runtime/Engine/Private/Streaming/AbandonedRenderAssetUpdateManager.h, строка 24 · prototype

```
void FAbandonedRenderAssetUpdateManager::OnAbandoned(UStreamableRenderAsset * OwningRenderAsset,TRefCountPtr<FRenderAssetUpdate> RenderAssetUpdate)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354655)

Комментарий исходника

```
Adds a render asset update to the abandoned list to be processed and deallocated independent of the streamable render asset
```

<a id="sym-1354661"></a>

## FAbandonedRenderAssetUpdateManager::TickAbandoned

Source/Runtime/Engine/Private/Streaming/AbandonedRenderAssetUpdateManager.h, строка 27 · prototype

```
void FAbandonedRenderAssetUpdateManager::TickAbandoned()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354657)

Комментарий исходника

```
Tick abandoned render asset updates, called post GC or on each streaming update (see GTickAbandonedRenderAssetUpdatesOnStreamingUpdate)
```

<a id="sym-1354662"></a>

## FAbandonedRenderAssetUpdateManager::OnPostGarbageCollect

Source/Runtime/Engine/Private/Streaming/AbandonedRenderAssetUpdateManager.h, строка 31 · prototype

```
void FAbandonedRenderAssetUpdateManager::OnPostGarbageCollect()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354656)

Комментарий исходника

```
Internal post garbage collection callbacks to trigger processing of abandoned render asset updates
```

<a id="sym-1354663"></a>

## UActorTextureStreamingBuildDataComponent::InitializeTextureStreamingContainer

Source/Runtime/Engine/Private/Streaming/ActorTextureStreamingBuildDataComponent.cpp, строка 15 · function

```
void UActorTextureStreamingBuildDataComponent::InitializeTextureStreamingContainer(uint32 InPackedTextureStreamingQualityLevelFeatureLevel)
```

AST · строки 15–19

```
17 Записывает в PackedTextureStreamingQualityLevelFeatureLevel значение InPackedTextureStreamingQualityLevelFeatureLevel
18 Вызывает StreamableTextures.Empty()
```

<a id="sym-1354664"></a>

## UActorTextureStreamingBuildDataComponent::RegisterStreamableTexture

Source/Runtime/Engine/Private/Streaming/ActorTextureStreamingBuildDataComponent.cpp, строка 21 · function

```
uint16 UActorTextureStreamingBuildDataComponent::RegisterStreamableTexture(UTexture * InTexture)
```

AST · строки 21–39

```
23 Объявляет — const FString& TextureName = InTexture->GetPathName();
24 Объявляет — const FGuid& TextureGuid = InTexture->GetLightingGuid();
26 Объявляет — uint16 Index = 0;
27 Перебор — for (const FStreamableTexture& StreamableTexture : StreamableTextures)
29   Если (StreamableTexture.Name == TextureName)
31     Вызывает check(StreamableTexture.Guid == TextureGuid)
32     Возвращает Index
34   Операция — ++Index
37 Вызывает StreamableTextures.Emplace(TextureName, TextureGuid)
38 Возвращает Index
```

<a id="sym-1354665"></a>

## UActorTextureStreamingBuildDataComponent::GetStreamableTexture

Source/Runtime/Engine/Private/Streaming/ActorTextureStreamingBuildDataComponent.cpp, строка 41 · function

```
bool UActorTextureStreamingBuildDataComponent::GetStreamableTexture(uint16 InTextureIndex,FString & OutTextureName,FGuid & OutTextureGuid) const
```

AST · строки 41–50

```
43 Если (StreamableTextures.IsValidIndex(InTextureIndex))
45   Записывает в OutTextureName значение StreamableTextures[InTextureIndex].Name
46   Записывает в OutTextureGuid значение StreamableTextures[InTextureIndex].Guid
47   Возвращает true
49 Возвращает false
```

<a id="sym-1354666"></a>

## UActorTextureStreamingBuildDataComponent::ComputeHash

Source/Runtime/Engine/Private/Streaming/ActorTextureStreamingBuildDataComponent.cpp, строка 52 · function

```
uint32 UActorTextureStreamingBuildDataComponent::ComputeHash() const
```

AST · строки 52–60

```
54 Объявляет — uint32 Hash = PackedTextureStreamingQualityLevelFeatureLevel;
55 Перебор — for (const FStreamableTexture& StreamableTexture : StreamableTextures)
57   Записывает в Hash значение FCrc::TypeCrc32(StreamableTexture.ComputeHash(), Hash)
59 Возвращает Hash
```

<a id="sym-1354667"></a>

## FStreamableTexture::ComputeHash

Source/Runtime/Engine/Private/Streaming/ActorTextureStreamingBuildDataComponent.cpp, строка 62 · function

```
uint32 FStreamableTexture::ComputeHash() const
```

AST · строки 62–65

```
64 Возвращает FCrc::TypeCrc32(GetTypeHash(Name), GetTypeHash(Guid))
```

<a id="sym-1354668"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 22 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(TextureStreaming)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1354669"></a>

## FAsyncRenderAssetStreamingData::Init

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 26 · function

```
void FAsyncRenderAssetStreamingData::Init(TArray<FStreamingViewInfo> InViewInfos,float InLastUpdateTime,TArray<FLevelRenderAssetManager * > & LevelStaticInstanceManagers,FDynamicRenderAssetInstanceManager & DynamicComponentManager)
```

AST · строки 26–62

```
32 Записывает в ViewInfos значение InViewInfos
33 Записывает в LastUpdateTime значение InLastUpdateTime
35 Записывает в DynamicInstancesView значение DynamicComponentManager.GetAsyncView(true)
37 Вызывает StaticInstancesViews.Reset()
38 Вызывает StaticInstancesViewIndices.Reset()
39 Вызывает CulledStaticInstancesViewIndices.Reset()
40 Вызывает StaticInstancesViewLevelIndices.Reset()
42 Цикл — for (int32 LevelIndex = 0; LevelIndex<LevelStaticInstanceManagers.Num(); ++LevelIndex)
44   Если (LevelStaticInstanceManagers[LevelIndex] == nullptr)
46     Вызывает StaticInstancesViewLevelIndices.Add(INDEX_NONE)
47     Переходит к следующей итерации — continue;
50   Объявляет — const FLevelRenderAssetManager& LevelManager = *LevelStaticInstanceManagers[LevelIndex];
52   Если (LevelManager.IsInitialized() && LevelManager.GetLevel()->bIsVisible && LevelManager.HasRenderAssetReferences())
54     Вызывает StaticInstancesViewLevelIndices.Add(StaticInstancesViews.Num())
55     Вызывает StaticInstancesViews.Add(LevelStaticInstanceManagers[LevelIndex]->GetAsyncView())
57   Иначе
59     Вызывает StaticInstancesViewLevelIndices.Add(INDEX_NONE)
```

<a id="sym-1354670"></a>

## FAsyncRenderAssetStreamingData::Init

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 64 · function

```
void FAsyncRenderAssetStreamingData::Init(TArray<FStreamingViewInfo> InViewInfos,float InLastUpdateTime)
```

AST · строки 64–75

```
68 Записывает в ViewInfos значение InViewInfos
69 Записывает в LastUpdateTime значение InLastUpdateTime
71 Вызывает StaticInstancesViews.Reset()
72 Вызывает StaticInstancesViewIndices.Reset()
73 Вызывает CulledStaticInstancesViewIndices.Reset()
74 Вызывает StaticInstancesViewLevelIndices.Reset()
```

<a id="sym-1354671"></a>

## FAsyncRenderAssetStreamingData::ComputeViewInfoExtras

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 77 · function

```
void FAsyncRenderAssetStreamingData::ComputeViewInfoExtras(const FRenderAssetStreamingSettings & Settings)
```

AST · строки 77–105

```
79 Объявляет — const float OneOverMaxHiddenPrimitiveViewBoost = 1.f / Settings.MaxHiddenPrimitiveViewBoost;
80 Объявляет — const int32 NumViews = ViewInfos.Num();
81 Вызывает ViewInfoExtras.Empty(NumViews)
82 Вызывает ViewInfoExtras.AddUninitialized(NumViews)
83 Записывает в MaxScreenSizeOverAllViews значение 0.f
85 Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViews; ++ViewIndex)
87   Объявляет — const FStreamingViewInfo& ViewInfo = ViewInfos[ViewIndex];
88   Объявляет — FStreamingViewInfoExtra& ViewInfoExtra = ViewInfoExtras[ViewIndex];
90   Объявляет — const float EffectiveScreenSize = (Settings.MaxEffectiveScreenSize > 0.0f) ? FMath::Min(Settings.MaxEffectiveScreenSize, ViewInfo.ScreenSize) : ViewInfo.ScreenSize;
91   Записывает в MaxScreenSizeOverAllViews значение FMath::Max(MaxScreenSizeOverAllViews, EffectiveScreenSize)
92   Записывает в ViewInfoExtra.ScreenSizeFloat значение EffectiveScreenSize * .5f
93   Записывает в ViewInfoExtra.ExtraBoostForVisiblePrimitiveFloat значение 1.f
95   Если (ViewInfo.BoostFactor > Settings.MaxHiddenPrimitiveViewBoost)
97     Обновляет ViewInfoExtra.ScreenSizeFloat операцией *= с Settings.MaxHiddenPrimitiveViewBoost
98     Записывает в ViewInfoExtra.ExtraBoostForVisiblePrimitiveFloat значение ViewInfo.BoostFactor * OneOverMaxHiddenPrimitiveViewBoost
100   Иначе
102     Обновляет ViewInfoExtra.ScreenSizeFloat операцией *= с ViewInfo.BoostFactor
```

<a id="sym-1354672"></a>

## FAsyncRenderAssetStreamingData::UpdateBoundSizes_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 107 · function

```
void FAsyncRenderAssetStreamingData::UpdateBoundSizes_Async(const FRenderAssetStreamingSettings & Settings)
```

AST · строки 107–137

```
109 Цикл — for (int32 StaticViewIndex = 0; StaticViewIndex < StaticInstancesViews.Num(); ++StaticViewIndex)
111   Объявляет — FRenderAssetInstanceAsyncView& StaticInstancesView = StaticInstancesViews[StaticViewIndex];
112   Вызывает StaticInstancesView.UpdateBoundSizes_Async(ViewInfos, ViewInfoExtras, LastUpdateTime, Settings)
115   Если (StaticInstancesView.GetMaxLevelRenderAssetScreenSize() > Settings.MinLevelRenderAssetScreenSize || StaticInstancesView.HasAnyComponentWithForcedLOD())
118     Вызывает StaticInstancesViewIndices.Add(StaticViewIndex)
120   Иначе
122     Вызывает CulledStaticInstancesViewIndices.Add(StaticViewIndex)
125 Если (FSimpleStreamableAssetManager::IsEnabled())
127   Вызывает FSimpleStreamableAssetManager::UpdateBoundSizes(ViewInfos, ViewInfoExtras, LastUpdateTime, Settings)
131 Если (Settings.MinLevelRenderAssetScreenSize > 0)
133   Вызывает StaticInstancesViewIndices.Sort([&](int32 LHS, int32 RHS) { return StaticInstancesViews[LHS].GetMaxLevelRenderAssetScreenSize() > StaticInstancesViews[RHS].GetMaxLevelRenderAssetScreenSize(); })
136 Вызывает DynamicInstancesView.UpdateBoundSizes_Async(ViewInfos, ViewInfoExtras, LastUpdateTime, Settings)
```

<a id="sym-1354673"></a>

## FAsyncRenderAssetStreamingData::UpdateBoundSizes_Async::__anon94350a4a0102

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 133 · function

```
FAsyncRenderAssetStreamingData::UpdateBoundSizes_Async::__anon94350a4a0102(int32 LHS, int32 RHS)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [&]
133 Возвращает StaticInstancesViews[LHS].GetMaxLevelRenderAssetScreenSize() > StaticInstancesViews[RHS].GetMaxLevelRenderAssetScreenSize()
```

<a id="sym-1354674"></a>

## FAsyncRenderAssetStreamingData::UpdatePerfectWantedMips_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 139 · function

```
void FAsyncRenderAssetStreamingData::UpdatePerfectWantedMips_Async(FStreamingRenderAsset & StreamingRenderAsset,const FRenderAssetStreamingSettings & Settings,bool bOutputToLog) const
```

AST с фрагментами · строки 139–382

```
141 Ветка препроцессора — #if UE_BUILD_SHIPPING
142   Записывает в bOutputToLog значение false
146 Объявляет — const UStreamableRenderAsset* RenderAsset = StreamingRenderAsset.RenderAsset;
147 Если (!RenderAsset)
147   Завершает вызов без значения
149 Объявляет — float MaxSize = 0;
150 Объявляет — float MaxSize_VisibleOnly = 0;
151 Объявляет — int32 MaxNumForcedLODs = 0;
152 Объявляет — bool bLooksLowRes = false;
154 Объявляет — const float MaxAllowedSize = StreamingRenderAsset.GetMaxAllowedSize(MaxScreenSizeOverAllViews);
155 Объявляет — const float MaxAssetSize = StreamingRenderAsset.IsMesh() ? MAX_TEXTURE_SIZE : MaxAllowedSize;
157 Ветка препроцессора — #if !UE_BUILD_SHIPPING
158   Если (Settings.bStressTest)
161     Объявляет — const int32 NumMips = FMath::RandRange(StreamingRenderAsset.MinAllowedMips, StreamingRenderAsset.MaxAllowedMips);
162     Записывает в MaxSize_VisibleOnly значение MaxSize = StreamingRenderAsset.GetLODScreenSize(NumMips, MaxScreenSizeOverAllViews)
164   Фрагмент с неоднозначным синтаксисом — else
166 Если (Settings.bFullyLoadMeshes && StreamingRenderAsset.IsMesh())
168   Записывает в MaxSize_VisibleOnly значение MaxSize = FLT_MAX
170 Иначе
170   Если (Settings.bFullyLoadUsedTextures)
172     Если (StreamingRenderAsset.LastRenderTime < 300 || StreamingRenderAsset.GetFlag(FStreamingRenderAssetFlags::ForceFullyLoad))
174       Записывает в MaxSize_VisibleOnly значение FLT_MAX
177   Иначе
177     Если (StreamingRenderAsset.MinAllowedMips == StreamingRenderAsset.MaxAllowedMips)
179       Записывает в MaxSize_VisibleOnly значение MaxSize = MaxAllowedSize
181     Иначе
183       Объявляет — const EStreamableRenderAssetType AssetType = StreamingRenderAsset.RenderAssetType;
184       Вызывает DynamicInstancesView.GetRenderAssetScreenSize(AssetType, RenderAsset, MaxSize, MaxSize_VisibleOnly, MaxNumForcedLODs, MaxAssetSize, bOutputToLog ? TEXT("Dynamic") : nullptr)
186       Если (FSimpleStreamableAssetManager::IsAssetRegistered(StreamingRenderAsset.SSAMAssetHandle))
189         Объявляет — const bool bAlreadyAtMaximumResolution = MaxSize_VisibleOnly >= MaxAssetSize || MaxNumForcedLODs >= StreamingRenderAsset.MaxAllowedMips;
190         Если (!bAlreadyAtMaximumResolution)
192           Объявляет — float TmpMaxSize = MaxSize;
193           Объявляет — float TmpMaxVisibleOnly = MaxSize_VisibleOnly;
194           Объявляет — int32 TmpMaxNumForcedLODs = MaxNumForcedLODs;
196           Вызывает FSimpleStreamableAssetManager::GetRenderAssetScreenSize(AssetType, StreamingRenderAsset.SSAMAssetHandle, TmpMaxSize, TmpMaxVisibleOnly, TmpMaxNumForcedLODs, MaxAssetSize, StreamingRenderAsset.MaxAllowedMips, bOutputToLog ? TEXT("Static") : nullptr)
198           Записывает в MaxSize значение FMath::Max(TmpMaxSize, MaxSize)
199           Записывает в MaxSize_VisibleOnly значение FMath::Max(TmpMaxVisibleOnly, MaxSize_VisibleOnly)
200           Записывает в MaxNumForcedLODs значение FMath::Max(TmpMaxNumForcedLODs, MaxNumForcedLODs)
204       Объявляет — const bool bAlreadyAtMaximumResolution = MaxSize_VisibleOnly >= MaxAssetSize || MaxNumForcedLODs >= StreamingRenderAsset.MaxAllowedMips;
206       Объявляет — bool bCulled = false;
207       Если (!bAlreadyAtMaximumResolution)
209         Если (Settings.bMipCalculationEnablePerLevelList)
211           Объявляет — int32 LevelToIterateCount = FMath::Min(StreamingRenderAsset.LevelIndexUsage.Num(), StaticInstancesViewLevelIndices.Num());
213           Цикл — for (TConstSetBitIterator<> LevelUsageIterator(StreamingRenderAsset.LevelIndexUsage); LevelUsageIterator.GetIndex() < LevelToIterateCount; ++LevelUsageIterator)
215             Объявляет — int32 ViewIndex = StaticInstancesViewLevelIndices[LevelUsageIterator.GetIndex()];
217             Если (ViewIndex==INDEX_NONE)
219               Переходит к следующей итерации — continue;
222             Объявляет — const FRenderAssetInstanceAsyncView& StaticInstancesView = StaticInstancesViews[ViewIndex];
224             Если (!StaticInstancesView.HasRenderAssetReferences(RenderAsset))
228               Записывает в StreamingRenderAsset.LevelIndexUsage[LevelUsageIterator.GetIndex()] значение false
229               Переходит к следующей итерации — continue;
232             Если (StaticInstancesView.GetMaxLevelRenderAssetScreenSize() < Settings.MinLevelRenderAssetScreenSize && !StaticInstancesView.HasComponentWithForcedLOD(RenderAsset))
235               Записывает в bCulled значение true
236               Переходит к следующей итерации — continue;
240             Если (MaxSize_VisibleOnly >= MaxAssetSize || MaxNumForcedLODs >= StreamingRenderAsset.MaxAllowedMips)
242               Выходит из ближайшего цикла или switch — break;
245             Объявляет — float TmpMaxSize = MaxSize;
246             Объявляет — float TmpMaxVisibleOnly = MaxSize_VisibleOnly;
247             Объявляет — int32 TmpMaxNumForcedLODs = MaxNumForcedLODs;
249             Вызывает StaticInstancesView.GetRenderAssetScreenSize(AssetType, RenderAsset, TmpMaxSize, TmpMaxVisibleOnly, TmpMaxNumForcedLODs, MaxAssetSize, bOutputToLog ? TEXT("Static") : nullptr)
251             Записывает в MaxSize значение FMath::Max(TmpMaxSize, MaxSize)
252             Записывает в MaxSize_VisibleOnly значение FMath::Max(TmpMaxVisibleOnly, MaxSize_VisibleOnly)
253             Записывает в MaxNumForcedLODs значение FMath::Max(TmpMaxNumForcedLODs, MaxNumForcedLODs)
256         Иначе
258           Перебор — for (int32 StaticViewIndex : StaticInstancesViewIndices)
260             Объявляет — const FRenderAssetInstanceAsyncView& StaticInstancesView = StaticInstancesViews[StaticViewIndex];
263             Если ((MaxNumForcedLODs >= StreamingRenderAsset.MaxAllowedMips || MaxSize_VisibleOnly >= MAX_TEXTURE_SIZE || (MaxSize_VisibleOnly > StaticInstancesView.GetMaxLevelRenderAssetScreenSize() && Settings.MinLevelRenderAssetScreenSize > 0)) && !bOutputToLog)
268               Выходит из ближайшего цикла или switch — break;
271             Вызывает StaticInstancesView.GetRenderAssetScreenSize(AssetType, RenderAsset, MaxSize, MaxSize_VisibleOnly, MaxNumForcedLODs, MaxAssetSize, bOutputToLog ? TEXT("Static") : nullptr)
277       Если (MaxNumForcedLODs < StreamingRenderAsset.MaxAllowedMips && (MaxSize > 0 || MaxSize_VisibleOnly > 0) && MaxSize != FLT_MAX && MaxSize_VisibleOnly != FLT_MAX)
282         Объявляет — const float FinalBoostFactor = StreamingRenderAsset.BoostFactor * StreamingRenderAsset.DynamicBoostFactor;
285         Записывает в bLooksLowRes значение FMath::Max3(MaxSize_VisibleOnly, MaxSize, MaxAllowedSize) / MaxAllowedSize >= FinalBoostFactor * 2.f
287         Обновляет MaxSize операцией *= с FinalBoostFactor
288         Обновляет MaxSize_VisibleOnly операцией *= с FinalBoostFactor
305       Объявляет — const bool bIsSSAMRegistered = FSimpleStreamableAssetManager::IsAssetRegistered(StreamingRenderAsset.SSAMAssetHandle);
306       Если (StreamingRenderAsset.GetFlag(FStreamingRenderAssetFlags::WasSSAMRegistered) && !bIsSSAMRegistered)
308         Записывает в StreamingRenderAsset.InstanceRemovedTimestamp значение FApp::GetCurrentTime()
310       Вызывает StreamingRenderAsset.SetFlag(FStreamingRenderAssetFlags::WasSSAMRegistered, bIsSSAMRegistered)
313       Объявляет — const float TimeSinceRemoved = (float)(FApp::GetCurrentTime() - StreamingRenderAsset.InstanceRemovedTimestamp);
314       Объявляет — bool bUseUnkownRefHeuristic = MaxSize == 0 && MaxSize_VisibleOnly == 0 && !MaxNumForcedLODs && StreamingRenderAsset.LastRenderTime < TimeSinceRemoved - 5.f;
315       Если (bUseUnkownRefHeuristic)
317         Если (Settings.bMipCalculationEnablePerLevelList)
319           Записывает в bUseUnkownRefHeuristic значение !bCulled
321         Иначе
324           Перебор — for (int32 StaticViewIndex : CulledStaticInstancesViewIndices)
326             Объявляет — const FRenderAssetInstanceAsyncView& StaticInstancesView = StaticInstancesViews[StaticViewIndex];
327             Если (StaticInstancesView.HasRenderAssetReferences(RenderAsset))
329               Записывает в bUseUnkownRefHeuristic значение false
330               Выходит из ближайшего цикла или switch — break;
337         Если (bUseUnkownRefHeuristic && StreamingRenderAsset.LastRenderTime < 90.0f && ((Settings.DropMips != 3 && Settings.DropMips != 4) || AssetType == EStreamableRenderAssetType::Texture))
339           Если (bOutputToLog)
339             Вызывает UE_LOGF(LogContentStreaming, Log, "  UnkownRef")
340           Записывает в MaxSize значение FMath::Max(MaxSize, MaxAllowedSize)
341           Если (StreamingRenderAsset.LastRenderTime < 5.0f)
343             Записывает в MaxSize_VisibleOnly значение FMath::Max<int32>(MaxSize_VisibleOnly, MaxAllowedSize)
347       Вызывает StreamingRenderAsset.SetFlag(FStreamingRenderAssetFlags::UseUnkownRefHeuristic, bUseUnkownRefHeuristic)
350       Если (StreamingRenderAsset.GetFlag(FStreamingRenderAssetFlags::ForceFullyLoad) || (AssetType == EStreamableRenderAssetType::Texture && StreamingRenderAsset.LODGroup == TEXTUREGROUP_HierarchicalLOD && Settings.HLODStrategy == 2))
355         Если (bOutputToLog)
355           Вызывает UE_LOGF(LogContentStreaming, Log, "  Forced FullyLoad")
356         Записывает в MaxSize значение FLT_MAX
358       Иначе
358         Если (AssetType == EStreamableRenderAssetType::Texture && StreamingRenderAsset.LODGroup == TEXTUREGROUP_HierarchicalLOD && Settings.HLODStrategy == 1)
362           Если (bOutputToLog)
362             Вызывает UE_LOGF(LogContentStreaming, Log, "  HLOD Strategy")
364           Если (Settings.bUseNewMetrics)
366             Записывает в MaxSize значение FMath::Max(MaxSize, MaxAllowedSize)
368           Иначе
370             Записывает в MaxSize значение FMath::Max(MaxSize, MaxAllowedSize * .5f)
376 Если (!Settings.bUseNewMetrics)
378   Записывает в MaxSize_VisibleOnly значение MaxSize = FMath::Max<float>(MaxSize_VisibleOnly, MaxSize)
381 Вызывает StreamingRenderAsset.SetPerfectWantedMips_Async(MaxSize, MaxSize_VisibleOnly, MaxScreenSizeOverAllViews, MaxNumForcedLODs, bLooksLowRes, Settings)
```

<a id="sym-1354675"></a>

## FRenderAssetStreamingMipCalcTask::AllowPerRenderAssetMipBiasChanges

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 384 · function

```
bool FRenderAssetStreamingMipCalcTask::AllowPerRenderAssetMipBiasChanges() const
```

AST · строки 384–396

```
386 Объявляет — const TArray<FStreamingViewInfo>& ViewInfos = StreamingData.GetViewInfos();
387 Цикл — for (int32 ViewIndex = 0; ViewIndex < ViewInfos.Num(); ++ViewIndex)
389   Объявляет — const FStreamingViewInfo& ViewInfo = ViewInfos[ViewIndex];
390   Если (ViewInfo.BoostFactor > StreamingManager.Settings.PerTextureBiasViewBoostThreshold)
392     Возвращает false
395 Возвращает true
```

<a id="sym-1354676"></a>

## FRenderAssetStreamingMipCalcTask::ApplyPakStateChanges_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 398 · function

```
void FRenderAssetStreamingMipCalcTask::ApplyPakStateChanges_Async()
```

AST · строки 398–429

```
400 Операция — using EOptionalMipsState = FStreamingRenderAsset::EOptionalMipsState;
401 Операция — using FIoFilenameHashSet = FRenderAssetStreamingManager::FIoFilenameHashSet;
403 Объявляет — bool bRecacheAllFiles = false;
404 Объявляет — FIoFilenameHashSet MountedStateDirtyFiles;
408 Объявляет — FScopeLock Lock(&StreamingManager.MountedStateDirtyFilesCS);
409 Вызывает Swap(MountedStateDirtyFiles, StreamingManager.MountedStateDirtyFiles)
410 Вызывает Swap(bRecacheAllFiles, StreamingManager.bRecacheAllFiles)
413 Если (bRecacheAllFiles || MountedStateDirtyFiles.Num())
415   Перебор — for (FStreamingRenderAsset& StreamingRenderAsset : StreamingManager.AsyncUnsafeStreamingRenderAssets)
417     Если (IsAborted())
417       Выходит из ближайшего цикла или switch — break;
419     Если (StreamingRenderAsset.OptionalFileHash != INVALID_IO_FILENAME_HASH)
422       Если (bRecacheAllFiles || MountedStateDirtyFiles.Contains(StreamingRenderAsset.OptionalFileHash))
424         Записывает в StreamingRenderAsset.OptionalMipsState значение EOptionalMipsState::OMS_NotCached
```

<a id="sym-1354677"></a>

## FRenderAssetStreamingMipCalcTask::TryDropMaxResolutions

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 431 · function

```
void FRenderAssetStreamingMipCalcTask::TryDropMaxResolutions(TArray<int32> & PrioritizedRenderAssets,int64 & MemoryBudgeted,const int64 InMemoryBudget)
```

AST · строки 431–489

```
433 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = StreamingManager.AsyncUnsafeStreamingRenderAssets;
434 Объявляет — const FRenderAssetStreamingSettings& Settings = StreamingManager.Settings;
437 Цикл — for (int32 NumDroppedMips = 0; NumDroppedMips < Settings.GlobalMipBias && MemoryBudgeted > InMemoryBudget && !IsAborted(); ++NumDroppedMips)
439   Объявляет — const int64 PreviousMemoryBudgeted = MemoryBudgeted;
443   Объявляет — int64 MinTextureMemDelta = MAX_int64;
445   Цикл — for (int32 PriorityIndex = PrioritizedRenderAssets.Num() - 1; PriorityIndex >= 0 && MemoryBudgeted > InMemoryBudget && !IsAborted(); --PriorityIndex)
447     Объявляет — int32 AssetIndex = PrioritizedRenderAssets[PriorityIndex];
448     Если (AssetIndex == INDEX_NONE)
448       Переходит к следующей итерации — continue;
450     Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[AssetIndex];
451     Объявляет — const int32 MinAllowedMips = FMath::Max(StreamingRenderAsset.MinAllowedMips, StreamingRenderAsset.NumForcedMips);
452     Если (StreamingRenderAsset.BudgetedMips <= MinAllowedMips)
455       Записывает в PrioritizedRenderAssets[PriorityIndex] значение INDEX_NONE
456       Переходит к следующей итерации — continue;
462     Если (StreamingRenderAsset.MaxAllowedMips + StreamingRenderAsset.BudgetMipBias - NumDroppedMips <= StreamingRenderAsset.BudgetedMips)
464       Объявляет — const int32 NumMipsToDrop = NumDroppedMips + 1 - StreamingRenderAsset.BudgetMipBias;
466       Если (Settings.bPrioritizeMeshLODRetention)
468         Объявляет — const bool bIsTexture = StreamingRenderAsset.IsTexture();
469         Объявляет — const int64 MemDeltaFromMaxResDrop = StreamingRenderAsset.GetDropMaxResMemDelta(NumMipsToDrop);
471         Если (!MemDeltaFromMaxResDrop || (!bIsTexture && MemDeltaFromMaxResDrop < MinTextureMemDelta && MinTextureMemDelta != MAX_int64))
473           Переходит к следующей итерации — continue;
476         Записывает в MinTextureMemDelta значение bIsTexture ? FMath::Min(MinTextureMemDelta, MemDeltaFromMaxResDrop) : MinTextureMemDelta
479       Обновляет MemoryBudgeted операцией -= с StreamingRenderAsset.DropMaxResolution_Async(NumMipsToDrop)
484   Если (PreviousMemoryBudgeted == MemoryBudgeted)
486     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1354678"></a>

## FRenderAssetStreamingMipCalcTask::TryDropMips

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 491 · function

```
void FRenderAssetStreamingMipCalcTask::TryDropMips(TArray<int32> & PrioritizedRenderAssets,int64 & MemoryBudgeted,const int64 InMemoryBudget)
```

AST · строки 491–550

```
493 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = StreamingManager.AsyncUnsafeStreamingRenderAssets;
494 Объявляет — const FRenderAssetStreamingSettings& Settings = StreamingManager.Settings;
496 Цикл с условием — while (MemoryBudgeted > InMemoryBudget && !IsAborted())
498   Объявляет — const int64 PreviousMemoryBudgeted = MemoryBudgeted;
501   Объявляет — int64 MinTextureMemDelta = MAX_int64;
504   Цикл — for (int32 PriorityIndex = PrioritizedRenderAssets.Num() - 1; PriorityIndex >= 0 && MemoryBudgeted > InMemoryBudget && !IsAborted(); --PriorityIndex)
506     Объявляет — int32 AssetIndex = PrioritizedRenderAssets[PriorityIndex];
507     Если (AssetIndex == INDEX_NONE)
507       Переходит к следующей итерации — continue;
509     Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[AssetIndex];
510     Объявляет — const int32 MinAllowedMips = FMath::Max(StreamingRenderAsset.MinAllowedMips, StreamingRenderAsset.NumForcedMips);
511     Если (StreamingRenderAsset.BudgetedMips <= MinAllowedMips)
514       Записывает в PrioritizedRenderAssets[PriorityIndex] значение INDEX_NONE
515       Переходит к следующей итерации — continue;
518     Объявляет — const bool bIsTexture = StreamingRenderAsset.IsTexture();
519     Объявляет — const bool bIsMesh = !bIsTexture;
520     Если (Settings.bPrioritizeMeshLODRetention && bIsMesh)
522       Объявляет — const int64 PredictedMemDelta = StreamingRenderAsset.GetDropOneMipMemDelta();
523       Если (PredictedMemDelta < MinTextureMemDelta && MinTextureMemDelta != MAX_int64)
525         Переходит к следующей итерации — continue;
530     Если (StreamingRenderAsset.NumMissingMips > 0)
532       Операция — --StreamingRenderAsset.NumMissingMips
533       Переходит к следующей итерации — continue;
536     Объявляет — const int64 MemDelta = StreamingRenderAsset.DropOneMip_Async();
537     Обновляет MemoryBudgeted операцией -= с MemDelta
538     Если (Settings.bPrioritizeMeshLODRetention && bIsTexture && MemDelta > 0)
540       Записывает в MinTextureMemDelta значение FMath::Min(MinTextureMemDelta, MemDelta)
545   Если (PreviousMemoryBudgeted == MemoryBudgeted)
547     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1354679"></a>

## FRenderAssetStreamingMipCalcTask::TryKeepMips

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 552 · function

```
void FRenderAssetStreamingMipCalcTask::TryKeepMips(TArray<int32> & PrioritizedRenderAssets,int64 & MemoryBudgeted,const int64 InMemoryBudget)
```

AST · строки 552–589

```
554 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = StreamingManager.AsyncUnsafeStreamingRenderAssets;
555 Объявляет — bool bBudgetIsChanging = true;
557 Цикл с условием — while (MemoryBudgeted < InMemoryBudget && bBudgetIsChanging && !IsAborted())
559   Записывает в bBudgetIsChanging значение false
562   Цикл — for (int32 PriorityIndex = 0; PriorityIndex < PrioritizedRenderAssets.Num() && MemoryBudgeted < InMemoryBudget && !IsAborted(); ++PriorityIndex)
564     Объявляет — int32 AssetIndex = PrioritizedRenderAssets[PriorityIndex];
565     Если (AssetIndex == INDEX_NONE)
565       Переходит к следующей итерации — continue;
567     Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[AssetIndex];
568     Объявляет — int64 TakenMemory = StreamingRenderAsset.KeepOneMip_Async();
570     Если (TakenMemory > 0)
572       Если (MemoryBudgeted + TakenMemory <= InMemoryBudget)
574         Обновляет MemoryBudgeted операцией += с TakenMemory
575         Записывает в bBudgetIsChanging значение true
577       Иначе
579         Вызывает StreamingRenderAsset.DropOneMip_Async()
580         Записывает в PrioritizedRenderAssets[PriorityIndex] значение INDEX_NONE
583     Иначе
585       Записывает в PrioritizedRenderAssets[PriorityIndex] значение INDEX_NONE
```

<a id="sym-1354680"></a>

## FRenderAssetStreamingMipCalcTask::UpdateBudgetedMips_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 591 · function

```
void FRenderAssetStreamingMipCalcTask::UpdateBudgetedMips_Async()
```

AST · строки 591–883

```
597 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = StreamingManager.AsyncUnsafeStreamingRenderAssets;
598 Объявляет — const FRenderAssetStreamingSettings& Settings = StreamingManager.Settings;
600 Объявляет — TArray<int32> PrioritizedRenderAssets;
601 Объявляет — TArray<int32> PrioritizedMeshes;
603 Объявляет — int32 NumAssets = 0;
604 Объявляет — int32 NumMeshes = 0;
606 Объявляет — int64 MemoryBudgeted = 0;
607 Объявляет — int64 MeshMemoryBudgeted = 0;
608 Объявляет — int64 MemoryUsedByNonTextures = 0;
609 Объявляет — int64 MemoryUsed = 0;
611 Перебор — for (FStreamingRenderAsset& StreamingRenderAsset : StreamingRenderAssets)
613   Если (IsAborted())
613     Выходит из ближайшего цикла или switch — break;
615   Если (StreamingRenderAsset.IsVirtualTexture())
617     Переходит к следующей итерации — continue;
620   Объявляет — const int64 AssetMemBudgeted = StreamingRenderAsset.UpdateRetentionPriority_Async(Settings.bPrioritizeMeshLODRetention);
621   Объявляет — const int32 AssetMemUsed = StreamingRenderAsset.GetSize(StreamingRenderAsset.ResidentMips);
622   Обновляет MemoryUsed операцией += с AssetMemUsed
624   Если (StreamingRenderAsset.IsTexture())
626     Обновляет MemoryBudgeted операцией += с AssetMemBudgeted
627     Операция — ++NumAssets
629   Иначе
631     Обновляет MeshMemoryBudgeted операцией += с AssetMemBudgeted
632     Обновляет MemoryUsedByNonTextures операцией += с AssetMemUsed
633     Операция — ++NumMeshes
641 Объявляет — bool bResetMipBias = false;
643 Если (PerfectWantedMipsBudgetResetThresold - MemoryBudgeted - MeshMemoryBudgeted > TempMemoryBudget + MemoryMargin)
646   Записывает в PerfectWantedMipsBudgetResetThresold значение MemoryBudgeted
647   Записывает в bResetMipBias значение true
649 Иначе
649   Если (MemoryBudgeted + MeshMemoryBudgeted > PerfectWantedMipsBudgetResetThresold)
652     Записывает в PerfectWantedMipsBudgetResetThresold значение MemoryBudgeted + MeshMemoryBudgeted
656 Объявляет — const int64 NonStreamingRenderAssetMemory = AllocatedMemory - MemoryUsed + MemoryUsedByNonTextures;
657 Объявляет — int64 AvailableMemoryForStreaming = PoolSize - NonStreamingRenderAssetMemory - MemoryMargin;
662 Если (GPoolSizeVRAMPercentage > 0 && TotalGraphicsMemory > 0)
664   Объявляет — const int64 UsableVRAM = FMath::Max<int64>(TotalGraphicsMemory * GPoolSizeVRAMPercentage / 100, TotalGraphicsMemory - Settings.VRAMPercentageClamp * 1024ll * 1024ll);
665   Объявляет — const int64 UsedVRAM = (int64)GRHIGlobals.NonStreamingTextureMemorySizeInKB * 1024ll + NonStreamingRenderAssetMemory;
666   Объявляет — const int64 AvailableVRAMForStreaming = FMath::Min<int64>(UsableVRAM - UsedVRAM - MemoryMargin, PoolSize);
667   Если (Settings.bLimitPoolSizeToVRAM || AvailableVRAMForStreaming > AvailableMemoryForStreaming)
669     Записывает в AvailableMemoryForStreaming значение AvailableVRAMForStreaming
676 Если (AvailableMemoryForStreaming < MemoryBudget)
679   Записывает в MemoryBudget значение FMath::Max<int64>(AvailableMemoryForStreaming, 0)
681 Иначе
681   Если (AvailableMemoryForStreaming - MemoryBudget > TempMemoryBudget + MemoryMargin)
685     Записывает в MemoryBudget значение AvailableMemoryForStreaming
686     Записывает в bResetMipBias значение true
689 Объявляет — const int64 PrevMeshMemoryBudget = MeshMemoryBudget;
690 Записывает в MeshMemoryBudget значение Settings.MeshPoolSize * 1024 * 1024
691 Объявляет — const bool bUseSeparatePoolForMeshes = MeshMemoryBudget >= 0;
693 Если (!bUseSeparatePoolForMeshes)
695   Обновляет NumAssets операцией += с NumMeshes
696   Записывает в NumMeshes значение 0
697   Обновляет MemoryBudgeted операцией += с MeshMemoryBudgeted
698   Записывает в MeshMemoryBudgeted значение 0
700 Иначе
700   Если (PrevMeshMemoryBudget < MeshMemoryBudget)
702     Записывает в bResetMipBias значение true
711 Если (Settings.bUsePerTextureBias)
713   Перебор — for (FStreamingRenderAsset& StreamingRenderAsset : StreamingRenderAssets)
715     Если (IsAborted())
715       Выходит из ближайшего цикла или switch — break;
717     Если (StreamingRenderAsset.IsVirtualTexture())
719       Переходит к следующей итерации — continue;
722     Если (StreamingRenderAsset.BudgetMipBias > 0 && (bResetMipBias || (Settings.bFullyLoadMeshes && StreamingRenderAsset.IsMesh()) || FMath::Max<int32>( StreamingRenderAsset.VisibleWantedMips, StreamingRenderAsset.HiddenWantedMips + StreamingRenderAsset.NumMissingMips) < StreamingRenderAsset.MaxAllowedMips))
729       Записывает в StreamingRenderAsset.BudgetMipBias значение 0
739 Если ((MemoryBudgeted > MemoryBudget || (bUseSeparatePoolForMeshes && MeshMemoryBudgeted > MeshMemoryBudget)) && !IsAborted())
745   Вызывает PrioritizedRenderAssets.Empty(NumAssets)
746   Вызывает PrioritizedMeshes.Empty(NumMeshes)
748   Цикл — for (int32 AssetIndex = 0; AssetIndex < StreamingRenderAssets.Num() && !IsAborted(); ++AssetIndex)
750     Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[AssetIndex];
752     Если (!StreamingRenderAsset.RenderAsset)
754       Переходит к следующей итерации — continue;
756     Если (StreamingRenderAsset.IsVirtualTexture())
758       Переходит к следующей итерации — continue;
761     Если (!StreamingRenderAsset.IsMaxResolutionAffectedByGlobalBias() || (Settings.bFullyLoadMeshes && StreamingRenderAsset.IsMesh()))
763       Переходит к следующей итерации — continue;
767     Объявляет — const int32 MinAllowedMips = FMath::Max(StreamingRenderAsset.MinAllowedMips, StreamingRenderAsset.NumForcedMips);
768     Если (StreamingRenderAsset.BudgetedMips > MinAllowedMips)
770       Если (bUseSeparatePoolForMeshes && StreamingRenderAsset.IsMesh())
772         Вызывает PrioritizedMeshes.Add(AssetIndex)
774       Иначе
776         Вызывает PrioritizedRenderAssets.Add(AssetIndex)
782   Вызывает PrioritizedRenderAssets.Sort(FCompareRenderAssetByRetentionPriority(StreamingRenderAssets))
783   Вызывает PrioritizedMeshes.Sort(FCompareRenderAssetByRetentionPriority(StreamingRenderAssets))
786   Если (Settings.bUsePerTextureBias && AllowPerRenderAssetMipBiasChanges())
792     Вызывает TryDropMaxResolutions(PrioritizedRenderAssets, MemoryBudgeted, MemoryBudget)
793     Если (bUseSeparatePoolForMeshes)
795       Вызывает TryDropMaxResolutions(PrioritizedMeshes, MeshMemoryBudgeted, MeshMemoryBudget)
803   Вызывает TryDropMips(PrioritizedRenderAssets, MemoryBudgeted, MemoryBudget)
804   Если (bUseSeparatePoolForMeshes)
806     Вызывает TryDropMips(PrioritizedMeshes, MeshMemoryBudgeted, MeshMemoryBudget)
816 Если ((MemoryBudgeted < MemoryBudget || (bUseSeparatePoolForMeshes && MeshMemoryBudgeted < MeshMemoryBudget)) && !IsAborted())
818   Вызывает PrioritizedRenderAssets.Empty(NumAssets)
819   Вызывает PrioritizedMeshes.Empty(NumMeshes)
821   Объявляет — const int64 MaxAllowedDelta = MemoryBudget - MemoryBudgeted;
822   Объявляет — const int64 MaxAllowedMeshDelta = MeshMemoryBudget - MeshMemoryBudgeted;
824   Цикл — for (int32 AssetIndex = 0; AssetIndex < StreamingRenderAssets.Num() && !IsAborted(); ++AssetIndex)
826     Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[AssetIndex];
828     Если (!StreamingRenderAsset.RenderAsset)
830       Переходит к следующей итерации — continue;
832     Если (StreamingRenderAsset.IsVirtualTexture())
834       Переходит к следующей итерации — continue;
837     Если (StreamingRenderAsset.BudgetedMips < StreamingRenderAsset.ResidentMips)
839       Объявляет — const int32 Delta = StreamingRenderAsset.GetSize(StreamingRenderAsset.BudgetedMips + 1) - StreamingRenderAsset.GetSize(StreamingRenderAsset.BudgetedMips);
840       Объявляет — const bool bUseMeshVariant = bUseSeparatePoolForMeshes && StreamingRenderAsset.IsMesh();
841       Объявляет — const int64 MaxDelta = bUseMeshVariant ? MaxAllowedMeshDelta : MaxAllowedDelta;
842       Объявляет — TArray<int32>& AssetIndcies = bUseMeshVariant ? PrioritizedMeshes : PrioritizedRenderAssets;
844       Если (Delta <= MaxDelta)
846         Вызывает AssetIndcies.Add(AssetIndex)
852   Вызывает PrioritizedRenderAssets.Sort(FCompareRenderAssetByRetentionPriority(StreamingRenderAssets))
853   Вызывает PrioritizedMeshes.Sort(FCompareRenderAssetByRetentionPriority(StreamingRenderAssets))
855   Вызывает TryKeepMips(PrioritizedRenderAssets, MemoryBudgeted, MemoryBudget)
856   Если (bUseSeparatePoolForMeshes)
858     Вызывает TryKeepMips(PrioritizedMeshes, MeshMemoryBudgeted, MeshMemoryBudget)
865 Ветка препроцессора — #if !UE_BUILD_SHIPPING
866   Если (Settings.DropMips > 0 && Settings.DropMips != 4)
868     Перебор — for (FStreamingRenderAsset& StreamingRenderAsset : StreamingRenderAssets)
870       Если (IsAborted())
870         Выходит из ближайшего цикла или switch — break;
872       Если (Settings.DropMips == 1)
874         Записывает в StreamingRenderAsset.BudgetedMips значение FMath::Min<int32>(StreamingRenderAsset.BudgetedMips, StreamingRenderAsset.GetPerfectWantedMips())
876       Иначе
878         Записывает в StreamingRenderAsset.BudgetedMips значение FMath::Min<int32>(StreamingRenderAsset.BudgetedMips, StreamingRenderAsset.VisibleWantedMips)
```

<a id="sym-1354681"></a>

## FRenderAssetStreamingMipCalcTask::UpdateBudgetedVirtualTextureMips_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 885 · function

```
void FRenderAssetStreamingMipCalcTask::UpdateBudgetedVirtualTextureMips_Async()
```

AST · строки 885–928

```
887 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = StreamingManager.AsyncUnsafeStreamingRenderAssets;
888 Объявляет — const FRenderAssetStreamingSettings& Settings = StreamingManager.Settings;
889 Объявляет — int64 TargetMemoryBudget = FMath::Max(Settings.VirtualTexturePoolSize * 1024 * 1024, 0);
890 Объявляет — const bool bDisableStreaming = TargetMemoryBudget == 0;
892 Объявляет — int64 MemoryBudgeted = 0;
893 Объявляет — TArray<int32> AssetIndices;
896 Цикл — for (int32 AssetIndex = 0; AssetIndex < StreamingRenderAssets.Num() && !IsAborted(); ++AssetIndex)
898   Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[AssetIndex];
899   Если (StreamingRenderAsset.RenderAsset && StreamingRenderAsset.IsVirtualTexture())
901     Если (bDisableStreaming)
903       Записывает в StreamingRenderAsset.BudgetedMips значение StreamingRenderAsset.MinAllowedMips
905     Иначе
907       Обновляет MemoryBudgeted операцией += с StreamingRenderAsset.UpdateRetentionPriority_Async(Settings.bPrioritizeMeshLODRetention)
909       Обновляет MemoryBudgeted операцией -= с StreamingRenderAsset.GetSize(StreamingRenderAsset.MinAllowedMips)
911       Объявляет — const int32 MinAllowedMips = FMath::Max(StreamingRenderAsset.MinAllowedMips, StreamingRenderAsset.NumForcedMips);
912       Если (StreamingRenderAsset.BudgetedMips > MinAllowedMips)
914         Вызывает AssetIndices.Add(AssetIndex)
921 Если (MemoryBudgeted > TargetMemoryBudget && !IsAborted())
924   Вызывает AssetIndices.Sort(FCompareRenderAssetByRetentionPriority(StreamingRenderAssets))
926   Вызывает TryDropMips(AssetIndices, MemoryBudgeted, TargetMemoryBudget)
```

<a id="sym-1354682"></a>

## FRenderAssetStreamingMipCalcTask::UpdateLoadAndCancelationRequests_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 930 · function

```
void FRenderAssetStreamingMipCalcTask::UpdateLoadAndCancelationRequests_Async()
```

AST · строки 930–1026

```
932 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = StreamingManager.AsyncUnsafeStreamingRenderAssets;
933 Объявляет — const FRenderAssetStreamingSettings& Settings = StreamingManager.Settings;
935 Вызывает CancelationRequests.Empty()
937 Объявляет — int64 StreamOutMemoryBudget = TempMemoryBudget;
938 Объявляет — int64 StreamInMemoryBudget = TempMemoryBudget;
940 Объявляет — TArray<int32> PrioritizedRenderAssets;
941 Если (!IsAborted())
943   Вызывает PrioritizedRenderAssets.Empty(StreamingRenderAssets.Num())
945 Цикл — for (int32 AssetIndex = 0; AssetIndex < StreamingRenderAssets.Num() && !IsAborted(); ++AssetIndex)
947   Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[AssetIndex];
948   Объявляет — const bool bWasMissingTooManyMips = StreamingRenderAsset.IsMissingTooManyMips();
951   Если (StreamingRenderAsset.UpdateLoadOrderPriority_Async(Settings))
954     Если (StreamingRenderAsset.RequestedMips == StreamingRenderAsset.ResidentMips)
956       Вызывает PrioritizedRenderAssets.Add(AssetIndex)
959     Иначе
959       Если ( // If marked as missing too many MIPs, a high priority request was created so be more aggressive on canceling it. StreamingRenderAsset.RequestedMips > FMath::Max<int32>(StreamingRenderAsset.ResidentMips, StreamingRenderAsset.WantedMips + (bWasMissingTooManyMips ? 0 : 1)) || // If too many missing MIPs, cancel existing request if it is not loading enough so a high priority one can be created. // Otherwise, only cancel if it is trying to unload resident MIPs. StreamingRenderAsset.RequestedMips < (StreamingRenderAsset.IsMissingTooManyMips() ? StreamingRenderAsset.WantedMips : FMath::Min<int32>(StreamingRenderAsset.ResidentMips, StreamingRenderAsset.WantedMips)))
966         Вызывает CancelationRequests.Add(AssetIndex)
971   Объявляет — const int64 TempMemoryUsed = StreamingRenderAsset.GetSize(StreamingRenderAsset.RequestedMips);
972   Если (StreamingRenderAsset.RequestedMips < StreamingRenderAsset.ResidentMips)
975     Обновляет StreamOutMemoryBudget операцией -= с TempMemoryUsed
977   Иначе
977     Если (StreamingRenderAsset.RequestedMips > StreamingRenderAsset.ResidentMips)
981       Обновляет StreamInMemoryBudget операцией -= с TempMemoryUsed
982       Обновляет StreamOutMemoryBudget операцией -= с TempMemoryUsed
986 Вызывает PrioritizedRenderAssets.Sort(FCompareRenderAssetByLoadOrderPriority(StreamingRenderAssets))
990 Объявляет — TArray<int32> StreamOutRequests;
991 Объявляет — TArray<int32> StreamInRequests;
993 Если (!IsAborted())
995   Вызывает StreamOutRequests.Reserve(PrioritizedRenderAssets.Num())
996   Вызывает StreamInRequests.Reserve(PrioritizedRenderAssets.Num())
1000 Цикл — for (int32 PriorityIndex = 0; PriorityIndex < PrioritizedRenderAssets.Num() && !IsAborted(); ++PriorityIndex)
1002   Объявляет — int32 AssetIndex = PrioritizedRenderAssets[PriorityIndex];
1003   Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[AssetIndex];
1007   Объявляет — const int64 TempMemoryRequired = StreamingRenderAsset.GetSize(StreamingRenderAsset.WantedMips);
1010   Если (StreamingRenderAsset.WantedMips < StreamingRenderAsset.ResidentMips && (TempMemoryRequired <= StreamOutMemoryBudget || !StreamOutRequests.Num()))
1012     Вызывает StreamOutRequests.Add(AssetIndex)
1013     Обновляет StreamOutMemoryBudget операцией -= с TempMemoryRequired
1015   Иначе
1015     Если (StreamingRenderAsset.WantedMips > StreamingRenderAsset.ResidentMips && (TempMemoryRequired <= StreamInMemoryBudget || !StreamInRequests.Num()))
1017       Вызывает StreamInRequests.Add(AssetIndex)
1018       Обновляет StreamInMemoryBudget операцией -= с TempMemoryRequired
1022 Вызывает LoadRequests.Reset(StreamOutRequests.Num() + StreamInRequests.Num())
1024 Вызывает LoadRequests.Append(StreamOutRequests)
1025 Вызывает LoadRequests.Append(StreamInRequests)
```

<a id="sym-1354683"></a>

## FRenderAssetStreamingMipCalcTask::UpdatePendingStreamingStatus_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 1028 · function

```
void FRenderAssetStreamingMipCalcTask::UpdatePendingStreamingStatus_Async()
```

AST · строки 1028–1044

```
1030 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = StreamingManager.AsyncUnsafeStreamingRenderAssets;
1031 Объявляет — const bool bIsStreamingPaused = StreamingManager.bPauseRenderAssetStreaming;
1033 Вызывает PendingUpdateDirties.Empty()
1035 Цикл — for (int32 AssetIndex = 0; AssetIndex < StreamingRenderAssets.Num() && !IsAborted(); ++AssetIndex)
1037   Объявляет — const FStreamingRenderAsset& StreamingTexture = StreamingRenderAssets[AssetIndex];
1038   Если (StreamingTexture.GetFlag(FStreamingRenderAssetFlags::HasUpdatePending) != StreamingTexture.HasUpdatePending(bIsStreamingPaused, HasAnyView()))
1041     Вызывает PendingUpdateDirties.Add(AssetIndex)
```

<a id="sym-1354684"></a>

## FRenderAssetStreamingMipCalcTask::DoWork

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 1046 · function

```
void FRenderAssetStreamingMipCalcTask::DoWork()
```

AST · строки 1046–1105

```
1048 Вызывает SCOPED_NAMED_EVENT(FRenderAssetStreamingMipCalcTask_DoWork, FColor::Turquoise)
1049 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FRenderAssetStreamingMipCalcTask::DoWork"), STAT_FRenderAssetStreamingMipCalcTask_DoWork, STATGROUP_StreamingDetails)
1054 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = StreamingManager.AsyncUnsafeStreamingRenderAssets;
1055 Объявляет — const FRenderAssetStreamingSettings& Settings = StreamingManager.Settings;
1057 Вызывает StreamingData.ComputeViewInfoExtras(Settings)
1059 Объявляет — FSimpleStreamableAssetManager::FScopedLock ScopedLock(FSimpleStreamableAssetManager::GetCriticalSection(), FSimpleStreamableAssetManager::IsEnabled());
1062 Вызывает StreamingData.UpdateBoundSizes_Async(Settings)
1064 Вызывает ApplyPakStateChanges_Async()
1067 Вызывает TRACE_COUNTER_SET(StreamableAssets, StreamingRenderAssets.Num())
1069 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
1071 Перебор — for (FStreamingRenderAsset& StreamingRenderAsset : StreamingRenderAssets)
1073   Если (IsAborted())
1073     Выходит из ближайшего цикла или switch — break;
1075   Вызывает StreamingRenderAsset.UpdateOptionalMipsState_Async()
1077   Вызывает StreamingData.UpdatePerfectWantedMips_Async(StreamingRenderAsset, Settings)
1078   Записывает в StreamingRenderAsset.DynamicBoostFactor значение 1.f
1081 Объявляет — uint64 LengthCycles64 = (FPlatformTime::Cycles64() - StartTime);
1082 Объявляет — double ElapsedMSTime = FPlatformTime::ToMilliseconds64(LengthCycles64);
1085 Вызывает CSV_CUSTOM_STAT(TextureStreaming, RenderAssetStreamingUpdate, float(ElapsedMSTime), ECsvCustomStatOp::Set)
1089 Вызывает UpdateBudgetedMips_Async()
1090 Вызывает UpdateBudgetedVirtualTextureMips_Async()
1093 Вызывает UpdateLoadAndCancelationRequests_Async()
1096 Вызывает UpdatePendingStreamingStatus_Async()
1098 Вызывает StreamingData.OnTaskDone_Async()
1100 Ветка препроцессора — #if STATS
1101   Вызывает UpdateStats_Async()
1102   Ветка препроцессора — #elif UE_WITH_RENDER_ASSET_STREAMING_CSV_STATS
1103     Вызывает UpdateCSVOnlyStats_Async()
```

<a id="sym-1354685"></a>

## FRenderAssetStreamingMipCalcTask::UpdateStats_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 1107 · function

```
void FRenderAssetStreamingMipCalcTask::UpdateStats_Async()
```

AST · строки 1107–1293

```
1109 Ветка препроцессора — #if STATS
1110   Объявляет — FRenderAssetStreamingStats& Stats = StreamingManager.GatheredStats;
1111   Объявляет — FRenderAssetStreamingSettings& Settings = StreamingManager.Settings;
1112   Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = StreamingManager.AsyncUnsafeStreamingRenderAssets;
1114   Записывает в Stats.RenderAssetPool значение PoolSize
1116   Записывает в Stats.UsedStreamingPool значение 0
1118   Записывает в Stats.SafetyPool значение MemoryMargin
1119   Записывает в Stats.TemporaryPool значение TempMemoryBudget
1121   Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG && WITH_EDITOR
1122     Объявляет — UDeviceProfileManager& DeviceProfileManager = UDeviceProfileManager::Get();
1123     Объявляет — UDeviceProfile* PreviewDeviceProfile = DeviceProfileManager.GetPreviewDeviceProfile();
1124     Если (PreviewDeviceProfile)
1126       Объявляет — const FString* PoolSizeString = PreviewDeviceProfile->GetAllExpandedCVars().Find(TEXT("r.Streaming.PoolSize"));
1127       Если (PoolSizeString != nullptr)
1129         Объявляет — int64 PoolSizePreview = FCString::Atoi(**PoolSizeString);
1130         Записывает в MemoryBudget значение PoolSizePreview * 1024 * 1024
1134   Записывает в Stats.StreamingPool значение MemoryBudget
1136   Записывает в Stats.NonStreamingMips значение AllocatedMemory
1138   Записывает в Stats.RequiredPool значение 0
1139   Ветка препроцессора — #if WITH_EDITOR
1140     Записывает в Stats.RequiredPool_Editor значение 0
1142   Записывает в Stats.VisibleMips значение 0
1143   Записывает в Stats.HiddenMips значение 0
1145   Записывает в Stats.ForcedMips значение 0
1146   Записывает в Stats.UnkownRefMips значение 0
1148   Записывает в Stats.CachedMips значение 0
1150   Записывает в Stats.WantedMips значение 0
1151   Записывает в Stats.PendingRequests значение 0
1153   Записывает в Stats.OverBudget значение 0
1155   Записывает в Stats.NumStreamedMeshes значение 0
1156   Записывает в Stats.AvgNumStreamedLODs значение 0.f
1157   Записывает в Stats.AvgNumResidentLODs значение 0.f
1158   Записывает в Stats.AvgNumEvictedLODs значение 0.f
1159   Записывает в Stats.StreamedMeshMem значение 0
1160   Записывает в Stats.ResidentMeshMem значение 0
1161   Записывает в Stats.EvictedMeshMem значение 0
1162   Объявляет — int32 TotalNumStreamedLODs = 0;
1163   Объявляет — int32 TotalNumResidentLODs = 0;
1164   Объявляет — int32 TotalNumEvictedLODs = 0;
1166   Записывает в Stats.VirtualTexturePool значение Settings.VirtualTexturePoolSize * 1024 * 1024
1167   Записывает в Stats.NumVirtualTextures значение 0
1168   Записывает в Stats.RequiredVirtualTexturePool значение 0
1169   Записывает в Stats.UsedVirtualTexturePool значение 0
1171   Перебор — for (const FStreamingRenderAsset& StreamingRenderAsset : StreamingRenderAssets)
1173     Если (IsAborted())
1173       Выходит из ближайшего цикла или switch — break;
1174     Если (!StreamingRenderAsset.RenderAsset)
1174       Переходит к следующей итерации — continue;
1176     Объявляет — const int64 ResidentSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.ResidentMips);
1177     Объявляет — const int64 RequiredSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.GetPerfectWantedMips());
1178     Объявляет — const int64 BudgetedSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.BudgetedMips);
1179     Объявляет — const int64 MaxSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.MaxAllowedMips);
1180     Объявляет — const int64 VisibleWantedSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.VisibleWantedMips);
1182     Если (StreamingRenderAsset.IsVirtualTexture())
1184       Операция — ++Stats.NumVirtualTextures
1185       Обновляет Stats.RequiredVirtualTexturePool операцией += с RequiredSize
1186       Обновляет Stats.UsedVirtualTexturePool операцией += с ResidentSize
1190       Объявляет — const int64 RootPageSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.MinAllowedMips);
1191       Обновляет Stats.RequiredVirtualTexturePool операцией -= с RootPageSize
1192       Обновляет Stats.UsedVirtualTexturePool операцией -= с RootPageSize
1193       Переходит к следующей итерации — continue;
1196     Ветка препроцессора — #if WITH_EDITOR
1197       Если (StreamingRenderAsset.IsTexture() && StreamingRenderAsset.RenderAsset->bMarkAsEditorStreamingPool)
1200         Обновляет Stats.NonStreamingMips операцией -= с RequiredSize
1203         Обновляет Stats.RequiredPool_Editor операцией += с RequiredSize
1204         Переходит к следующей итерации — continue;
1209     Обновляет Stats.RequiredPool операцией += с RequiredSize
1212     Обновляет Stats.UsedStreamingPool операцией += с FMath::Min<int64>(RequiredSize, BudgetedSize)
1215     Обновляет Stats.NonStreamingMips операцией -= с ResidentSize * StreamingRenderAsset.IsTexture()
1218     Объявляет — const int32 OverBudgetBias = FMath::Max<int32>(0, StreamingRenderAsset.BudgetMipBias - Settings.GlobalMipBias);
1219     Обновляет Stats.OverBudget операцией += с StreamingRenderAsset.GetSize(StreamingRenderAsset.MaxAllowedMips + OverBudgetBias) - MaxSize
1221     Объявляет — const int64 UsedSize = FMath::Min3<int64>(RequiredSize, BudgetedSize, ResidentSize);
1223     Обновляет Stats.WantedMips операцией += с UsedSize
1224     Обновляет Stats.CachedMips операцией += с FMath::Max<int64>(ResidentSize - UsedSize, 0)
1226     Если (GIsEditor && StreamingRenderAsset.GetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic))
1228       Обновляет Stats.ForcedMips операцией += с UsedSize
1230     Иначе
1230       Если (StreamingRenderAsset.GetFlag(FStreamingRenderAssetFlags::UseUnkownRefHeuristic))
1232         Обновляет Stats.UnkownRefMips операцией += с UsedSize
1234       Иначе
1236         Если (VisibleWantedSize >= UsedSize)
1238           Обновляет Stats.VisibleMips операцией += с UsedSize
1240         Иначе
1242           Обновляет Stats.VisibleMips операцией += с VisibleWantedSize
1245           Если (StreamingRenderAsset.GetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic) || (StreamingRenderAsset.IsTexture() && StreamingRenderAsset.LODGroup == TEXTUREGROUP_HierarchicalLOD && Settings.HLODStrategy > 0))
1250             Обновляет Stats.ForcedMips операцией += с UsedSize - VisibleWantedSize
1252           Иначе
1254             Обновляет Stats.HiddenMips операцией += с UsedSize - VisibleWantedSize
1259     Если (StreamingRenderAsset.RequestedMips > StreamingRenderAsset.ResidentMips)
1261       Обновляет Stats.PendingRequests операцией += с StreamingRenderAsset.GetSize(StreamingRenderAsset.RequestedMips) - ResidentSize
1264     Если (StreamingRenderAsset.IsMesh())
1266       Объявляет — const int32 NumStreamedLODs = StreamingRenderAsset.MaxAllowedMips - StreamingRenderAsset.MinAllowedMips;
1267       Объявляет — const int32 NumResidentLODs = StreamingRenderAsset.ResidentMips;
1268       Объявляет — const int32 NumEvictedLODs = StreamingRenderAsset.MaxAllowedMips - NumResidentLODs;
1269       Объявляет — const int64 TotalSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.MaxAllowedMips);
1270       Объявляет — const int64 StreamedSize = TotalSize - StreamingRenderAsset.GetSize(StreamingRenderAsset.MinAllowedMips);
1271       Объявляет — const int64 EvictedSize = TotalSize - ResidentSize;
1273       Операция — ++Stats.NumStreamedMeshes
1274       Обновляет TotalNumStreamedLODs операцией += с NumStreamedLODs
1275       Обновляет TotalNumResidentLODs операцией += с NumResidentLODs
1276       Обновляет TotalNumEvictedLODs операцией += с NumEvictedLODs
1277       Обновляет Stats.StreamedMeshMem операцией += с StreamedSize
1278       Обновляет Stats.ResidentMeshMem операцией += с ResidentSize
1279       Обновляет Stats.EvictedMeshMem операцией += с EvictedSize
1283   Если (Stats.NumStreamedMeshes > 0)
1285     Записывает в Stats.AvgNumStreamedLODs значение (float)TotalNumStreamedLODs / Stats.NumStreamedMeshes
1286     Записывает в Stats.AvgNumResidentLODs значение (float)TotalNumResidentLODs / Stats.NumStreamedMeshes
1287     Записывает в Stats.AvgNumEvictedLODs значение (float)TotalNumEvictedLODs / Stats.NumStreamedMeshes
1290   Обновляет Stats.OverBudget операцией += с FMath::Max<int64>(Stats.RequiredPool - Stats.StreamingPool, 0)
1291   Записывает в Stats.Timestamp значение FPlatformTime::Seconds()
```

<a id="sym-1354686"></a>

## FRenderAssetStreamingMipCalcTask::UpdateCSVOnlyStats_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.cpp, строка 1295 · function

```
void FRenderAssetStreamingMipCalcTask::UpdateCSVOnlyStats_Async()
```

AST · строки 1295–1375

```
1297 Объявляет — const TArray<FStreamingRenderAsset>& StreamingRenderAssets = StreamingManager.AsyncUnsafeStreamingRenderAssets;
1299 Объявляет — FRenderAssetStreamingStats& Stats = StreamingManager.GatheredStats;
1301 Записывает в Stats.RenderAssetPool значение PoolSize
1303 Записывает в Stats.SafetyPool значение MemoryMargin
1304 Записывает в Stats.TemporaryPool значение TempMemoryBudget
1305 Записывает в Stats.StreamingPool значение MemoryBudget
1306 Записывает в Stats.NonStreamingMips значение AllocatedMemory
1308 Записывает в Stats.RequiredPool значение 0
1309 Записывает в Stats.CachedMips значение 0
1310 Записывает в Stats.WantedMips значение 0
1311 Записывает в Stats.PendingRequests значение 0
1313 Записывает в Stats.NumStreamedMeshes значение 0
1314 Записывает в Stats.AvgNumStreamedLODs значение 0.f
1315 Записывает в Stats.AvgNumResidentLODs значение 0.f
1316 Записывает в Stats.AvgNumEvictedLODs значение 0.f
1317 Записывает в Stats.StreamedMeshMem значение 0
1318 Записывает в Stats.ResidentMeshMem значение 0
1319 Записывает в Stats.EvictedMeshMem значение 0
1320 Объявляет — int32 TotalNumStreamedLODs = 0;
1321 Объявляет — int32 TotalNumResidentLODs = 0;
1322 Объявляет — int32 TotalNumEvictedLODs = 0;
1324 Перебор — for (const FStreamingRenderAsset& StreamingRenderAsset : StreamingRenderAssets)
1326   Если (IsAborted())
1326     Выходит из ближайшего цикла или switch — break;
1327   Если (!StreamingRenderAsset.RenderAsset)
1327     Переходит к следующей итерации — continue;
1328   Если (StreamingRenderAsset.IsVirtualTexture())
1328     Переходит к следующей итерации — continue;
1330   Объявляет — const int64 ResidentSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.ResidentMips);
1331   Объявляет — const int64 RequiredSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.GetPerfectWantedMips());
1332   Объявляет — const int64 BudgetedSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.BudgetedMips);
1335   Обновляет Stats.RequiredPool операцией += с RequiredSize
1338   Обновляет Stats.NonStreamingMips операцией -= с ResidentSize * StreamingRenderAsset.IsTexture()
1340   Объявляет — const int64 UsedSize = FMath::Min3<int64>(RequiredSize, BudgetedSize, ResidentSize);
1342   Обновляет Stats.WantedMips операцией += с UsedSize
1343   Обновляет Stats.CachedMips операцией += с FMath::Max<int64>(ResidentSize - UsedSize, 0)
1345   Если (StreamingRenderAsset.RequestedMips > StreamingRenderAsset.ResidentMips)
1347     Обновляет Stats.PendingRequests операцией += с StreamingRenderAsset.GetSize(StreamingRenderAsset.RequestedMips) - ResidentSize
1350   Если (StreamingRenderAsset.IsMesh())
1352     Объявляет — const int32 NumStreamedLODs = StreamingRenderAsset.MaxAllowedMips - StreamingRenderAsset.MinAllowedMips;
1353     Объявляет — const int32 NumResidentLODs = StreamingRenderAsset.ResidentMips;
1354     Объявляет — const int32 NumEvictedLODs = StreamingRenderAsset.MaxAllowedMips - NumResidentLODs;
1355     Объявляет — const int64 TotalSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.MaxAllowedMips);
1356     Объявляет — const int64 StreamedSize = TotalSize - StreamingRenderAsset.GetSize(StreamingRenderAsset.MinAllowedMips);
1357     Объявляет — const int64 EvictedSize = TotalSize - ResidentSize;
1359     Операция — ++Stats.NumStreamedMeshes
1360     Обновляет TotalNumStreamedLODs операцией += с NumStreamedLODs
1361     Обновляет TotalNumResidentLODs операцией += с NumResidentLODs
1362     Обновляет TotalNumEvictedLODs операцией += с NumEvictedLODs
1363     Обновляет Stats.StreamedMeshMem операцией += с StreamedSize
1364     Обновляет Stats.ResidentMeshMem операцией += с ResidentSize
1365     Обновляет Stats.EvictedMeshMem операцией += с EvictedSize
1369 Если (Stats.NumStreamedMeshes > 0)
1371   Записывает в Stats.AvgNumStreamedLODs значение (float)TotalNumStreamedLODs / Stats.NumStreamedMeshes
1372   Записывает в Stats.AvgNumResidentLODs значение (float)TotalNumResidentLODs / Stats.NumStreamedMeshes
1373   Записывает в Stats.AvgNumEvictedLODs значение (float)TotalNumEvictedLODs / Stats.NumStreamedMeshes
```

<a id="sym-1354687"></a>

## FAsyncRenderAssetStreamingData::Init

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 26 · prototype

```
void FAsyncRenderAssetStreamingData::Init(TArray<FStreamingViewInfo> InViewInfos,float InWorldTime,TArray<FLevelRenderAssetManager * > & LevelStaticInstanceManagers,FDynamicRenderAssetInstanceManager & DynamicComponentManager)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354669)

Комментарий исходника

```
Set the data but do as little as possible, called from the game thread.
```

<a id="sym-1354688"></a>

## FAsyncRenderAssetStreamingData::Init

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 32 · prototype

```
void FAsyncRenderAssetStreamingData::Init(TArray<FStreamingViewInfo> InViewInfos,float InLastUpdateTime)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354670)

<a id="sym-1354689"></a>

## FAsyncRenderAssetStreamingData::ComputeViewInfoExtras

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 36 · prototype

```
void FAsyncRenderAssetStreamingData::ComputeViewInfoExtras(const FRenderAssetStreamingSettings & Settings)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354671)

<a id="sym-1354690"></a>

## FAsyncRenderAssetStreamingData::UpdateBoundSizes_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 39 · prototype

```
void FAsyncRenderAssetStreamingData::UpdateBoundSizes_Async(const FRenderAssetStreamingSettings & Settings)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354672)

Комментарий исходника

```
Update everything internally so to allow calls to CalcWantedMips
```

<a id="sym-1354691"></a>

## FAsyncRenderAssetStreamingData::UpdatePerfectWantedMips_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 41 · prototype

```
void FAsyncRenderAssetStreamingData::UpdatePerfectWantedMips_Async(FStreamingRenderAsset & StreamingRenderAsset,const FRenderAssetStreamingSettings & Settings,bool bOutputToLog=false) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354674)

<a id="sym-1354692"></a>

## FAsyncRenderAssetStreamingData::GetAllocatedSize

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 43 · function

```
uint32 FAsyncRenderAssetStreamingData::GetAllocatedSize() const
```

AST · строки 43–43

```
43 Возвращает ViewInfos.GetAllocatedSize() + StaticInstancesViews.GetAllocatedSize()
```

<a id="sym-1354693"></a>

## FAsyncRenderAssetStreamingData::GetDynamicInstancesView

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 45 · function

```
const FRenderAssetInstanceAsyncView & FAsyncRenderAssetStreamingData::GetDynamicInstancesView() const
```

Границы Ctags · строки 45–45

```
45 Возвращает DynamicInstancesView
```

<a id="sym-1354694"></a>

## FAsyncRenderAssetStreamingData::GetStaticInstancesViews

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 46 · function

```
const TArray<FRenderAssetInstanceAsyncView> & FAsyncRenderAssetStreamingData::GetStaticInstancesViews() const
```

Границы Ctags · строки 46–46

```
46 Возвращает StaticInstancesViews
```

<a id="sym-1354695"></a>

## FAsyncRenderAssetStreamingData::GetViewInfos

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 47 · function

```
const TArray<FStreamingViewInfo> & FAsyncRenderAssetStreamingData::GetViewInfos() const
```

Границы Ctags · строки 47–47

```
47 Возвращает ViewInfos
```

<a id="sym-1354696"></a>

## FAsyncRenderAssetStreamingData::HasAnyView

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 49 · function

```
bool FAsyncRenderAssetStreamingData::HasAnyView() const
```

AST · строки 49–49

```
49 Возвращает ViewInfos.Num() > 0
```

<a id="sym-1354697"></a>

## FAsyncRenderAssetStreamingData::ReleaseViews

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 53 · function

```
void FAsyncRenderAssetStreamingData::ReleaseViews()
```

AST · строки 53–57

```
55 Записывает в DynamicInstancesView значение FRenderAssetInstanceAsyncView()
56 Вызывает StaticInstancesViews.Reset()
```

<a id="sym-1354698"></a>

## FAsyncRenderAssetStreamingData::OnTaskDone_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 59 · function

```
void FAsyncRenderAssetStreamingData::OnTaskDone_Async()
```

AST · строки 59–66

```
61 Вызывает DynamicInstancesView.OnTaskDone()
62 Перебор — for (FRenderAssetInstanceAsyncView& StaticView : StaticInstancesViews)
64   Вызывает StaticView.OnTaskDone()
```

<a id="sym-1354699"></a>

## FCompareRenderAssetByRetentionPriority::FCompareRenderAssetByRetentionPriority

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 98 · function

```
FCompareRenderAssetByRetentionPriority::FCompareRenderAssetByRetentionPriority(const TArray<FStreamingRenderAsset> & InStreamingRenderAssets)
```

AST · строки 98–98

```
98 Инициализирует — : StreamingRenderAssets(InStreamingRenderAssets)
98 Пустое тело функции.
```

<a id="sym-1354700"></a>

## FCompareRenderAssetByRetentionPriority::operator ()

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 101 · function

```
bool FCompareRenderAssetByRetentionPriority::operator ()(int32 IndexA,int32 IndexB) const
```

AST · строки 101–114

```
103 Объявляет — const int32 PrioA = StreamingRenderAssets[IndexA].RetentionPriority;
104 Объявляет — const int32 PrioB = StreamingRenderAssets[IndexB].RetentionPriority;
105 Если (PrioA > PrioB)
105   Возвращает true
106 Если (PrioA == PrioB)
108   Объявляет — const float SSA = StreamingRenderAssets[IndexA].NormalizedScreenSize;
109   Объявляет — const float SSB = StreamingRenderAssets[IndexB].NormalizedScreenSize;
110   Если (SSA > SSB)
110     Возвращает true
111   Если (SSA == SSB)
111     Возвращает IndexA > IndexB
113 Возвращает false
```

<a id="sym-1354701"></a>

## FCompareRenderAssetByLoadOrderPriority::FCompareRenderAssetByLoadOrderPriority

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 119 · function

```
FCompareRenderAssetByLoadOrderPriority::FCompareRenderAssetByLoadOrderPriority(const TArray<FStreamingRenderAsset> & InStreamingRenderAssets)
```

AST · строки 119–119

```
119 Инициализирует — : StreamingRenderAssets(InStreamingRenderAssets)
119 Пустое тело функции.
```

<a id="sym-1354702"></a>

## FCompareRenderAssetByLoadOrderPriority::operator ()

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 122 · function

```
bool FCompareRenderAssetByLoadOrderPriority::operator ()(int32 IndexA,int32 IndexB) const
```

AST · строки 122–129

```
124 Объявляет — const int32 PrioA = StreamingRenderAssets[IndexA].LoadOrderPriority;
125 Объявляет — const int32 PrioB = StreamingRenderAssets[IndexB].LoadOrderPriority;
126 Если ( PrioA > PrioB )
126   Возвращает true
127 Если ( PrioA == PrioB )
127   Возвращает IndexA > IndexB
128 Возвращает false
```

<a id="sym-1354703"></a>

## FRenderAssetStreamingMipCalcTask::FRenderAssetStreamingMipCalcTask

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 138 · function

```
FRenderAssetStreamingMipCalcTask::FRenderAssetStreamingMipCalcTask(FRenderAssetStreamingManager * InStreamingManager)
```

AST · строки 138–146

```
139 Инициализирует — : StreamingManager( *InStreamingManager ) , bAbort( false )
142 Вызывает Reset(0, 0, 0, 0, 0)
143 Записывает в MemoryBudget значение 0
144 Записывает в MeshMemoryBudget значение 0
145 Записывает в PerfectWantedMipsBudgetResetThresold значение 0
```

<a id="sym-1354704"></a>

## FRenderAssetStreamingMipCalcTask::Reset

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 149 · function

```
void FRenderAssetStreamingMipCalcTask::Reset(int64 InTotalGraphicsMemory,int64 InAllocatedMemory,int64 InPoolSize,int64 InTempMemoryBudget,int64 InMemoryMargin)
```

AST · строки 149–158

```
151 Записывает в TotalGraphicsMemory значение InTotalGraphicsMemory
152 Записывает в AllocatedMemory значение InAllocatedMemory
153 Записывает в PoolSize значение InPoolSize
154 Записывает в TempMemoryBudget значение InTempMemoryBudget
155 Записывает в MemoryMargin значение InMemoryMargin
157 Записывает в bAbort значение false
```

<a id="sym-1354705"></a>

## FRenderAssetStreamingMipCalcTask::Abort

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 161 · function

```
void FRenderAssetStreamingMipCalcTask::Abort()
```

Выполняет присваивание bAbort из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в bAbort значение true
```

<a id="sym-1354706"></a>

## FRenderAssetStreamingMipCalcTask::IsAborted

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 164 · function

```
bool FRenderAssetStreamingMipCalcTask::IsAborted() const
```

AST · строки 164–164

```
164 Возвращает bAbort
```

<a id="sym-1354707"></a>

## FRenderAssetStreamingMipCalcTask::GetLoadRequests

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 167 · function

```
const TArray<int32> & FRenderAssetStreamingMipCalcTask::GetLoadRequests() const
```

Границы Ctags · строки 167–167

```
167 Возвращает LoadRequests
```

<a id="sym-1354708"></a>

## FRenderAssetStreamingMipCalcTask::GetCancelationRequests

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 168 · function

```
const TArray<int32> & FRenderAssetStreamingMipCalcTask::GetCancelationRequests() const
```

Границы Ctags · строки 168–168

```
168 Возвращает CancelationRequests
```

<a id="sym-1354709"></a>

## FRenderAssetStreamingMipCalcTask::GetPendingUpdateDirties

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 169 · function

```
const TArray<int32> & FRenderAssetStreamingMipCalcTask::GetPendingUpdateDirties() const
```

Границы Ctags · строки 169–169

```
169 Возвращает PendingUpdateDirties
```

<a id="sym-1354710"></a>

## FRenderAssetStreamingMipCalcTask::DoWork

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 174 · prototype

```
void FRenderAssetStreamingMipCalcTask::DoWork()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354684)

Комментарий исходника

```
Performs the async work.
```

<a id="sym-1354711"></a>

## FRenderAssetStreamingMipCalcTask::HasAnyView

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 176 · function

```
bool FRenderAssetStreamingMipCalcTask::HasAnyView() const
```

Возвращает результат StreamingData.HasAnyView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает StreamingData.HasAnyView()
```

<a id="sym-1354712"></a>

## FRenderAssetStreamingMipCalcTask::ReleaseAsyncViews

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 178 · function

```
void FRenderAssetStreamingMipCalcTask::ReleaseAsyncViews()
```

Передаёт управление StreamingData.ReleaseViews без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает StreamingData.ReleaseViews()
```

<a id="sym-1354713"></a>

## FRenderAssetStreamingMipCalcTask::AllowPerRenderAssetMipBiasChanges

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 186 · prototype

```
bool FRenderAssetStreamingMipCalcTask::AllowPerRenderAssetMipBiasChanges() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354675)

Комментарий исходника

```
Ensures that no temporary streaming boost are active which could interfere with render asset streaming bias in undesirable ways.
```

<a id="sym-1354714"></a>

## FRenderAssetStreamingMipCalcTask::ApplyPakStateChanges_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 192 · prototype

```
void FRenderAssetStreamingMipCalcTask::ApplyPakStateChanges_Async()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354676)

<a id="sym-1354715"></a>

## FRenderAssetStreamingMipCalcTask::TryDropMaxResolutions

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 194 · prototype

```
void FRenderAssetStreamingMipCalcTask::TryDropMaxResolutions(TArray<int32> & PrioritizedRenderAssets,int64 & MemoryBudgeted,const int64 InMemoryBudget)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354677)

<a id="sym-1354716"></a>

## FRenderAssetStreamingMipCalcTask::TryDropMips

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 196 · prototype

```
void FRenderAssetStreamingMipCalcTask::TryDropMips(TArray<int32> & PrioritizedRenderAssets,int64 & MemoryBudgeted,const int64 InMemoryBudget)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354678)

<a id="sym-1354717"></a>

## FRenderAssetStreamingMipCalcTask::TryKeepMips

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 198 · prototype

```
void FRenderAssetStreamingMipCalcTask::TryKeepMips(TArray<int32> & PrioritizedRenderAssets,int64 & MemoryBudgeted,const int64 InMemoryBudget)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354679)

<a id="sym-1354718"></a>

## FRenderAssetStreamingMipCalcTask::UpdateBudgetedMips_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 200 · prototype

```
void FRenderAssetStreamingMipCalcTask::UpdateBudgetedMips_Async()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354680)

<a id="sym-1354719"></a>

## FRenderAssetStreamingMipCalcTask::UpdateBudgetedVirtualTextureMips_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 202 · prototype

```
void FRenderAssetStreamingMipCalcTask::UpdateBudgetedVirtualTextureMips_Async()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354681)

<a id="sym-1354720"></a>

## FRenderAssetStreamingMipCalcTask::UpdateLoadAndCancelationRequests_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 204 · prototype

```
void FRenderAssetStreamingMipCalcTask::UpdateLoadAndCancelationRequests_Async()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354682)

<a id="sym-1354721"></a>

## FRenderAssetStreamingMipCalcTask::UpdatePendingStreamingStatus_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 206 · prototype

```
void FRenderAssetStreamingMipCalcTask::UpdatePendingStreamingStatus_Async()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354683)

<a id="sym-1354722"></a>

## FRenderAssetStreamingMipCalcTask::UpdateStats_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 208 · prototype

```
void FRenderAssetStreamingMipCalcTask::UpdateStats_Async()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354685)

<a id="sym-1354723"></a>

## FRenderAssetStreamingMipCalcTask::UpdateCSVOnlyStats_Async

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 210 · prototype

```
void FRenderAssetStreamingMipCalcTask::UpdateCSVOnlyStats_Async()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354686)

<a id="sym-1354724"></a>

## FRenderAssetStreamingMipCalcTask::GetStatId

Source/Runtime/Engine/Private/Streaming/AsyncTextureStreaming.h, строка 212 · function

```
TStatId FRenderAssetStreamingMipCalcTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRenderAssetStreamingMipCalcTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRenderAssetStreamingMipCalcTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1354725"></a>

## FDynamicRenderAssetInstanceManager::FTasks::SyncResults

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 21 · function

```
void FDynamicRenderAssetInstanceManager::FTasks::SyncResults()
```

Границы Ctags · строки 21–29

```
24 Вызывает RefreshFullTask->TryWork(false)
25 Вызывает CreateViewTask->TryWork(false)
27 Вызывает RefreshFullTask->TrySync()
28 Вызывает CreateViewTask->TrySync()
```

<a id="sym-1354726"></a>

## FDynamicRenderAssetInstanceManager::FTasks::SyncRefreshFullTask

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 31 · function

```
void FDynamicRenderAssetInstanceManager::FTasks::SyncRefreshFullTask()
```

Границы Ctags · строки 31–35

```
33 Вызывает RefreshFullTask->TryWork(false)
34 Вызывает RefreshFullTask->TrySync()
```

<a id="sym-1354727"></a>

## FDynamicRenderAssetInstanceManager::FDynamicRenderAssetInstanceManager

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 37 · function

```
FDynamicRenderAssetInstanceManager::FDynamicRenderAssetInstanceManager(FOnSyncDoneDelegate && InOnSyncDoneDelegate)
```

AST · строки 37–46

```
38 Инициализирует — : StateSync(FRenderAssetDynamicInstanceStateTaskSync<FTasks>::FOnSyncDone::CreateLambda(MoveTemp(InOnSyncDoneDelegate))) , DirtyIndex(0) , PendingDefragSrcBoundIndex(INDEX_NONE) , PendingDefragDstBoundIndex(INDEX_NONE)
43 Объявляет — FTasks& Tasks = StateSync.GetTasks();
44 Записывает в Tasks.RefreshFullTask значение new FRefreshFullTask(RenderAssetInstanceTask::FRefreshFull::FOnWorkDone::CreateLambda([this](int32 InBeginIndex, int32 InEndIndex, const TArray<int32>& SkippedIndices, int32 FirstFreeBound, int32 LastUsedBound){ this->OnRefreshVisibilityDone(InBeginIndex, InEndIndex, SkippedIndices, FirstFreeBound, LastUsedBound); }))
45 Записывает в Tasks.CreateViewTask значение new FCreateViewTask(RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::FOnWorkDone::CreateLambda([this](FRenderAssetInstanceView* InView){ this->OnCreateViewDone(InView); }))
```

<a id="sym-1354728"></a>

## FDynamicRenderAssetInstanceManager::FDynamicRenderAssetInstanceManager::__anon6c072d970102

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 44 · function

```
FDynamicRenderAssetInstanceManager::FDynamicRenderAssetInstanceManager::__anon6c072d970102(int32 InBeginIndex, int32 InEndIndex, const TArray<int32>& SkippedIndices, int32 FirstFreeBound, int32 LastUsedBound)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [this]
44 Вызывает this->OnRefreshVisibilityDone(InBeginIndex, InEndIndex, SkippedIndices, FirstFreeBound, LastUsedBound)
```

<a id="sym-1354729"></a>

## FDynamicRenderAssetInstanceManager::FDynamicRenderAssetInstanceManager::__anon6c072d970202

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 45 · function

```
FDynamicRenderAssetInstanceManager::FDynamicRenderAssetInstanceManager::__anon6c072d970202(FRenderAssetInstanceView* InView)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [this]
45 Вызывает this->OnCreateViewDone(InView)
```

<a id="sym-1354730"></a>

## FDynamicRenderAssetInstanceManager::~FDynamicRenderAssetInstanceManager

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 48 · function

```
FDynamicRenderAssetInstanceManager::~FDynamicRenderAssetInstanceManager()
```

Передаёт управление StateSync.Sync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает StateSync.Sync()
```

<a id="sym-1354731"></a>

## FDynamicRenderAssetInstanceManager::IsReferenced

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 53 · function

```
bool FDynamicRenderAssetInstanceManager::IsReferenced(const IPrimitiveComponent * Component) const
```

AST · строки 53–56

```
55 Возвращает Component && Component->GetStreamingState().IsAttachedToStreamingManagerAsDynamic() && (StateSync.GetState()->HasComponentReferences(Component) || PendingComponents.Contains(Component))
```

<a id="sym-1354732"></a>

## FDynamicRenderAssetInstanceManager::RegisterTasks

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 58 · function

```
void FDynamicRenderAssetInstanceManager::RegisterTasks(RenderAssetInstanceTask::FDoWorkTask & AsyncTask)
```

AST · строки 58–63

```
60 Объявляет — FTasks& Tasks = StateSync.GetTasks();
61 Вызывает AsyncTask.Add(Tasks.RefreshFullTask.GetReference())
62 Вызывает AsyncTask.Add(Tasks.CreateViewTask.GetReference())
```

<a id="sym-1354733"></a>

## FDynamicRenderAssetInstanceManager::IncrementalUpdate

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 65 · function

```
void FDynamicRenderAssetInstanceManager::IncrementalUpdate(FRemovedRenderAssetArray & RemovedRenderAssets,float Percentage)
```

AST · строки 65–150

```
67 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicRenderAssetInstanceManager::IncrementalUpdate)
68 Объявляет — FRenderAssetInstanceState* State = StateSync.SyncAndGetState();
71 Если (PendingDefragSrcBoundIndex != INDEX_NONE && PendingDefragDstBoundIndex != INDEX_NONE)
73   Если (State->MoveBound(PendingDefragSrcBoundIndex, PendingDefragDstBoundIndex))
75     Вызывает State->TrimBounds()
77   Записывает в PendingDefragSrcBoundIndex значение INDEX_NONE
78   Записывает в PendingDefragDstBoundIndex значение INDEX_NONE
82 Перебор — for (const IPrimitiveComponent* Component : PendingComponents)
84   Вызывает check(Component)
86   Вызывает State->RemoveComponent(Component, &RemovedRenderAssets)
87   Вызывает Component->GetStreamingState().SetAttachedToStreamingManagerAsDynamic(false)
89   Вызывает Component->GetStreamingState().SetIgnoreStreamingManagerUpdate(false)
93 Если (PendingComponents.Num())
95   Объявляет — const int32 ToProcessComponentCount = PendingComponents.Num();
96   Объявляет — int32 MinBatchSize = 1;
97   Если (FRenderAssetStreamingManager::IsParallelForAllowedDuringIncrementalUpdate(ToProcessComponentCount, MinBatchSize))
99     Объявляет — TArray<FRenderAssetInstanceState::FPreAddComponentIgnoreBoundsPayload> Payloads;
100     Вызывает Payloads.SetNum(ToProcessComponentCount)
101     Вызывает ParallelFor(TEXT("PreAddComponentsIgnoreBounds"), ToProcessComponentCount, MinBatchSize, [&](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); const IPrimitiveComponent* Component = PendingComponents[Index]; check(Component); if (!Component->GetStreamingState().IsAttachedToStreamingManagerAsDynamic() && CanManage(Component) && Component->IsRegistered() && (!Component->IsRenderStateCreated() || Component->GetSceneProxy())) { FStreamingTextureLevelContext LevelContext(GetCurrentMaterialQualityLevelChecked(), Component); // Because LevelContext is not thread-safe when ComponentBuildData is valid, we force not to use built data LevelContext.SetForceNoUseBuiltData(true); FRenderAssetInstanceState::PreAddComponentIgnoreBounds(Component, LevelContext, Payloads[Index]); } else { Payloads[Index].Result = EAddComponentResult::Fail; } })
119     Перебор — for (FRenderAssetInstanceState::FPreAddComponentIgnoreBoundsPayload& Payload : Payloads)
121       Если (State->AddComponentIgnoreBounds(Payload) == EAddComponentResult::Success)
123         Вызывает Payload.Component->GetStreamingState().SetAttachedToStreamingManagerAsDynamic(true)
128   Иначе
130     Перебор — for (const IPrimitiveComponent* Component : PendingComponents)
132       Вызывает check(Component)
135       Если (!Component->GetStreamingState().IsAttachedToStreamingManagerAsDynamic() && CanManage(Component) && Component->IsRegistered() && (!Component->IsRenderStateCreated() || Component->GetSceneProxy()))
137         Объявляет — FStreamingTextureLevelContext LevelContext(GetCurrentMaterialQualityLevelChecked(), Component);
138         Если (State->AddComponentIgnoreBounds(Component, LevelContext) == EAddComponentResult::Success)
140           Вызывает Component->GetStreamingState().SetAttachedToStreamingManagerAsDynamic(true)
145   Вызывает PendingComponents.Reset()
149 Вызывает Refresh(Percentage)
```

<a id="sym-1354734"></a>

## FDynamicRenderAssetInstanceManager::IncrementalUpdate::__anon6c072d970302

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 102 · function

```
FDynamicRenderAssetInstanceManager::IncrementalUpdate::__anon6c072d970302(int32 Index)
```

Лямбда AST · строки 102–117

```
101 Захват лямбды — [&]
103 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
104 Объявляет — const IPrimitiveComponent* Component = PendingComponents[Index];
105 Вызывает check(Component)
106 Если (!Component->GetStreamingState().IsAttachedToStreamingManagerAsDynamic() && CanManage(Component) && Component->IsRegistered() && (!Component->IsRenderStateCreated() || Component->GetSceneProxy()))
108   Объявляет — FStreamingTextureLevelContext LevelContext(GetCurrentMaterialQualityLevelChecked(), Component);
110   Вызывает LevelContext.SetForceNoUseBuiltData(true)
111   Вызывает FRenderAssetInstanceState::PreAddComponentIgnoreBounds(Component, LevelContext, Payloads[Index])
113 Иначе
115   Записывает в Payloads[Index].Result значение EAddComponentResult::Fail
```

<a id="sym-1354735"></a>

## FDynamicRenderAssetInstanceManager::OnCreateViewDone

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 152 · function

```
void FDynamicRenderAssetInstanceManager::OnCreateViewDone(FRenderAssetInstanceView * InView)
```

AST · строки 152–166

```
155 Объявляет — FRenderAssetInstanceState* State = StateSync.GetStateUnsafe();
156 Вызывает check(DirtyIndex >= State->NumBounds())
160 Вызывает FRenderAssetInstanceView::SwapData(InView, State)
163 Записывает в DirtyIndex значение 0
165 Записывает в AsyncView значение TRefCountPtr<const FRenderAssetInstanceView>(InView)
```

<a id="sym-1354736"></a>

## FDynamicRenderAssetInstanceManager::OnRefreshVisibilityDone

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 168 · function

```
void FDynamicRenderAssetInstanceManager::OnRefreshVisibilityDone(int32 BeginIndex,int32 EndIndex,const TArray<int32> & SkippedIndices,int32 FirstFreeBound,int32 LastUsedBound)
```

AST · строки 168–189

```
171 Объявляет — FRenderAssetInstanceState* State = StateSync.GetStateUnsafe();
172 Вызывает check(DirtyIndex == BeginIndex)
174 Перебор — for (int32 SkippedIndex : SkippedIndices)
176   Вызывает State->UpdateBounds(SkippedIndex)
178 Записывает в DirtyIndex значение EndIndex
181 Если (CVarStreamingDefragDynamicBounds.GetValueOnGameThread() > 0)
183   Если (FirstFreeBound < LastUsedBound)
185     Записывает в PendingDefragDstBoundIndex значение FirstFreeBound
186     Записывает в PendingDefragSrcBoundIndex значение LastUsedBound
```

<a id="sym-1354737"></a>

## FDynamicRenderAssetInstanceManager::OnPreGarbageCollect

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 191 · function

```
void FDynamicRenderAssetInstanceManager::OnPreGarbageCollect(FRemovedRenderAssetArray & RemovedRenderAssets)
```

AST · строки 191–224

```
193 Цикл — for (int32 Index = 0; Index < PendingComponents.Num(); ++Index)
195   Объявляет — const IPrimitiveComponent* Primitive = PendingComponents[Index];
196   Вызывает check(Primitive)
201   Если (!Primitive->IsRegistered() || !CanManage(Primitive))
203     Вызывает PendingComponents.RemoveAtSwap(Index)
204     Вызывает Primitive->GetStreamingState().SetIgnoreStreamingManagerUpdate(false)
205     Операция — --Index
207     Если (StateSync.GetState()->HasComponentReferences(Primitive))
209       Если (GStreamingDeferredRemoveDyanmicInstances != 0)
212         Вызывает StateSync.GetTasks().SyncRefreshFullTask()
214         Вызывает StateSync.GetStateUnsafe()->RemoveComponentReferences(Primitive)
216       Иначе
218         Вызывает StateSync.SyncAndGetState()->RemoveComponent(Primitive, &RemovedRenderAssets)
221     Вызывает Primitive->GetStreamingState().SetAttachedToStreamingManagerAsDynamic(false)
```

<a id="sym-1354738"></a>

## FDynamicRenderAssetInstanceManager::CanManage

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 226 · function

```
bool FDynamicRenderAssetInstanceManager::CanManage(const IPrimitiveComponent * Component) const
```

AST · строки 226–234

```
228 Если (!Component)
230   Возвращает false
232 Объявляет — const UObject* ComponentObject = Component->GetUObject();
233 Возвращает IsValid(ComponentObject) && !ComponentObject->HasAnyFlags(RF_BeginDestroyed|RF_FinishDestroyed)
```

<a id="sym-1354739"></a>

## FDynamicRenderAssetInstanceManager::Refresh

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 236 · function

```
void FDynamicRenderAssetInstanceManager::Refresh(float Percentage)
```

AST · строки 236–250

```
238 Объявляет — static bool bUseBackgroupTask = true;
240 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FDynamicRenderAssetInstanceManager_Refresh)
243 Объявляет — FRenderAssetInstanceState* State = StateSync.SyncAndGetState();
245 Если (DirtyIndex < State->NumBounds())
247   Объявляет — const int32 EndIndex = FMath::Min(State->NumBounds(), DirtyIndex + FMath::CeilToInt((float)State->NumBounds() * Percentage));
248   Вызывает StateSync.GetTasks().RefreshFullTask->Init(State, DirtyIndex, EndIndex)
```

<a id="sym-1354740"></a>

## FDynamicRenderAssetInstanceManager::Add

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 252 · function

```
EAddComponentResult FDynamicRenderAssetInstanceManager::Add(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,float MaxAllowedUIDensity)
```

AST · строки 252–280

```
255 Если (CanManage(Component))
257   Объявляет — FRenderAssetOwnerStreamingState& StreamingState = Component->GetStreamingState();
261   Вызывает StreamingState.SetHandledByStreamingManagerAsDynamic(true)
264   Если (!StreamingState.IsIgnoreStreamingManagerUpdate())
267     Вызывает StreamingState.SetIgnoreStreamingManagerUpdate(true)
270     Вызывает PendingComponents.Add(Component)
273     Вызывает StreamingState.SetAttachedToStreamingManagerAsDynamic(true)
276   Возвращает EAddComponentResult::Success
279 Возвращает EAddComponentResult::Fail
```

<a id="sym-1354741"></a>

## FDynamicRenderAssetInstanceManager::Remove

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 282 · function

```
void FDynamicRenderAssetInstanceManager::Remove(const IPrimitiveComponent * Component,FRemovedRenderAssetArray * RemovedRenderAssets)
```

AST · строки 282–305

```
284 Вызывает check(!Component || !Component->GetUObject() || Component->GetUObject()->IsValidLowLevelFast())
285 Если (Component && Component->GetStreamingState().IsAttachedToStreamingManagerAsDynamic())
287   Вызывает PendingComponents.RemoveSwap(Component)
288   Вызывает Component->GetStreamingState().SetIgnoreStreamingManagerUpdate(false)
291   Если (StateSync.GetState()->HasComponentReferences(Component))
293     Если (GStreamingDeferredRemoveDyanmicInstances != 0)
296       Вызывает StateSync.GetStateUnsafe()->RemoveComponentReferences(Component)
298     Иначе
300       Вызывает StateSync.SyncAndGetState()->RemoveComponent(Component, RemovedRenderAssets)
303   Вызывает Component->GetStreamingState().SetAttachedToStreamingManagerAsDynamic(false)
```

<a id="sym-1354742"></a>

## FDynamicRenderAssetInstanceManager::PrepareAsyncView

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 307 · function

```
void FDynamicRenderAssetInstanceManager::PrepareAsyncView()
```

AST · строки 307–321

```
310 Объявляет — const FRenderAssetInstanceState* State = StateSync.SyncAndGetState();
314 Вызывает Refresh(1.f)
317 Вызывает StateSync.GetTasks().CreateViewTask->Init(State, AsyncView.GetRefCount() == 1 ? AsyncView.GetReference() : nullptr)
320 Вызывает AsyncView.SafeRelease()
```

<a id="sym-1354743"></a>

## FDynamicRenderAssetInstanceManager::GetAsyncView

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 323 · function

```
const FRenderAssetInstanceView * FDynamicRenderAssetInstanceManager::GetAsyncView(bool bCreateIfNull)
```

AST · строки 323–332

```
325 Объявляет — FRenderAssetInstanceState* State = StateSync.SyncAndGetState();
326 Если (!AsyncView && bCreateIfNull)
328   Записывает в AsyncView значение FRenderAssetInstanceView::CreateView(State)
330 Записывает в DirtyIndex значение 0
331 Возвращает AsyncView.GetReference()
```

<a id="sym-1354744"></a>

## FDynamicRenderAssetInstanceManager::GetAllocatedSize

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 334 · function

```
uint32 FDynamicRenderAssetInstanceManager::GetAllocatedSize() const
```

AST · строки 334–338

```
336 Объявляет — const FRenderAssetInstanceState* State = StateSync.GetState();
337 Возвращает State ? (sizeof(FRenderAssetInstanceState) + State->GetAllocatedSize()) : 0
```

<a id="sym-1354745"></a>

## FDynamicRenderAssetInstanceManager::GetGameThreadView

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.cpp, строка 340 · function

```
const FRenderAssetInstanceView * FDynamicRenderAssetInstanceManager::GetGameThreadView()
```

AST · строки 340–344

```
342 Вызывает check(IsInGameThread())
343 Возвращает StateSync.GetState()
```

<a id="sym-1354746"></a>

## FDynamicRenderAssetInstanceManager::FDynamicRenderAssetInstanceManager

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 18 · prototype

```
FDynamicRenderAssetInstanceManager::FDynamicRenderAssetInstanceManager(FOnSyncDoneDelegate && InOnSyncDoneDelegate)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354727)

Комментарий исходника

```
Constructor.
```

<a id="sym-1354747"></a>

## FDynamicRenderAssetInstanceManager::~FDynamicRenderAssetInstanceManager

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 19 · prototype

```
FDynamicRenderAssetInstanceManager::~FDynamicRenderAssetInstanceManager()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354730)

<a id="sym-1354748"></a>

## FDynamicRenderAssetInstanceManager::RegisterTasks

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 21 · prototype

```
void FDynamicRenderAssetInstanceManager::RegisterTasks(RenderAssetInstanceTask::FDoWorkTask & AsyncTask)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354732)

<a id="sym-1354749"></a>

## FDynamicRenderAssetInstanceManager::IncrementalUpdate

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 23 · prototype

```
void FDynamicRenderAssetInstanceManager::IncrementalUpdate(FRemovedRenderAssetArray & RemovedRenderAssets,float Percentage)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354733)

<a id="sym-1354750"></a>

## FDynamicRenderAssetInstanceManager::ForEachReferencedComponent

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 27 · function

```
void FDynamicRenderAssetInstanceManager::ForEachReferencedComponent(CallableT && Callable)
```

AST · строки 27–30

```
29 Вызывает StateSync.SyncAndGetState()->ForEachReferencedComponent(Forward<CallableT>(Callable))
```

<a id="sym-1354751"></a>

## FDynamicRenderAssetInstanceManager::OnPreGarbageCollect

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 33 · prototype

```
void FDynamicRenderAssetInstanceManager::OnPreGarbageCollect(FRemovedRenderAssetArray & RemovedRenderAssets)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354737)

Комментарий исходника

```
Remove all pending components that are marked for delete. This prevents searching in the pending list for each entry.
```

<a id="sym-1354752"></a>

## FDynamicRenderAssetInstanceManager::IsReferenced

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 36 · prototype

```
bool FDynamicRenderAssetInstanceManager::IsReferenced(const IPrimitiveComponent * Component) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354731)

Комментарий исходника

```
Return whether this component can be managed by this manager.
```

<a id="sym-1354753"></a>

## FDynamicRenderAssetInstanceManager::CanManage

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 39 · prototype

```
bool FDynamicRenderAssetInstanceManager::CanManage(const IPrimitiveComponent * Component) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354738)

Комментарий исходника

```
Return whether this component is be managed by this manager.
```

<a id="sym-1354754"></a>

## FDynamicRenderAssetInstanceManager::Add

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 42 · prototype

```
EAddComponentResult FDynamicRenderAssetInstanceManager::Add(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,float MaxAllowedUIDensity=0)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354740)

Комментарий исходника

```
Add a component streaming data, the LevelContext gives support for precompiled data.
```

<a id="sym-1354755"></a>

## FDynamicRenderAssetInstanceManager::Remove

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 45 · prototype

```
void FDynamicRenderAssetInstanceManager::Remove(const IPrimitiveComponent * Component,FRemovedRenderAssetArray * RemovedRenderAssets)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354741)

Комментарий исходника

```
Remove a component, the RemovedRenderAssets is the list of textures or meshes not referred anymore.
```

<a id="sym-1354756"></a>

## FDynamicRenderAssetInstanceManager::PrepareAsyncView

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 48 · prototype

```
void FDynamicRenderAssetInstanceManager::PrepareAsyncView()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354742)

Комментарий исходника

```
Notify the manager that an async view will be requested on the next frame.
```

<a id="sym-1354757"></a>

## FDynamicRenderAssetInstanceManager::GetAsyncView

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 51 · prototype

```
const FRenderAssetInstanceView * FDynamicRenderAssetInstanceManager::GetAsyncView(bool bCreateIfNull)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354743)

Комментарий исходника

```
Return a view of the data that has to be 100% thread safe. The content is allowed to be updated, but not memory must be reallocated.
```

<a id="sym-1354758"></a>

## FDynamicRenderAssetInstanceManager::GetAllocatedSize

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 54 · prototype

```
uint32 FDynamicRenderAssetInstanceManager::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354744)

Комментарий исходника

```
Return the size taken for sub-allocation.
```

<a id="sym-1354759"></a>

## FDynamicRenderAssetInstanceManager::GetGameThreadView

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 56 · prototype

```
const FRenderAssetInstanceView * FDynamicRenderAssetInstanceManager::GetGameThreadView()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354745)

<a id="sym-1354760"></a>

## FDynamicRenderAssetInstanceManager::Refresh

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 61 · prototype

```
void FDynamicRenderAssetInstanceManager::Refresh(float Percentage)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354739)

Комментарий исходника

```
Refresh component data (bounds, last render time, min and max view distance) - see TextureInstanceView.
```

<a id="sym-1354761"></a>

## FDynamicRenderAssetInstanceManager::OnCreateViewDone

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 63 · prototype

```
void FDynamicRenderAssetInstanceManager::OnCreateViewDone(FRenderAssetInstanceView * InView)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354735)

<a id="sym-1354762"></a>

## FDynamicRenderAssetInstanceManager::OnRefreshVisibilityDone

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 64 · prototype

```
void FDynamicRenderAssetInstanceManager::OnRefreshVisibilityDone(int32 BeginIndex,int32 EndIndex,const TArray<int32> & SkippedIndices,int32 FirstFreeBound,int32 LastUsedBound)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354736)

<a id="sym-1354763"></a>

## FDynamicRenderAssetInstanceManager::FTasks::~FTasks

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 73 · function

```
FDynamicRenderAssetInstanceManager::FTasks::~FTasks()
```

Передаёт управление SyncResults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает SyncResults()
```

<a id="sym-1354764"></a>

## FDynamicRenderAssetInstanceManager::FTasks::SyncResults

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 78 · prototype

```
void FDynamicRenderAssetInstanceManager::FTasks::SyncResults()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354725)

<a id="sym-1354765"></a>

## FDynamicRenderAssetInstanceManager::FTasks::SyncRefreshFullTask

Source/Runtime/Engine/Private/Streaming/DynamicTextureInstanceManager.h, строка 80 · prototype

```
void FDynamicRenderAssetInstanceManager::FTasks::SyncRefreshFullTask()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354726)

<a id="sym-1354766"></a>

## FLevelRenderAssetManager::FLevelRenderAssetManager

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 19 · function

```
FLevelRenderAssetManager::FLevelRenderAssetManager(ULevel * InLevel,RenderAssetInstanceTask::FDoWorkTask & AsyncTask)
```

AST · строки 19–30

```
20 Инициализирует — : Level(InLevel) , bIsInitialized(false) , bHasBeenReferencedToStreamedTextures(false) , StaticInstances(AsyncTask) , BuildStep(EStaticBuildStep::BuildTextureLookUpMap)
26 Если (Level)
28   Записывает в Level->bStaticComponentsRegisteredInStreamingManager значение false
```

<a id="sym-1354767"></a>

## FLevelRenderAssetManager::Remove

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 33 · function

```
void FLevelRenderAssetManager::Remove(FRemovedRenderAssetArray * RemovedRenderAssets)
```

AST · строки 33–73

```
35 Объявляет — auto DetachComponent = [](const IPrimitiveComponent* PrimitiveComponent) { if (PrimitiveComponent) { // Check that this component was not already destroyed. check(!PrimitiveComponent->GetUObject() || PrimitiveComponent->GetUObject()->IsValidLowLevelFast()); // Don't check as there can be duplicates in PendingComponents //check(PrimitiveComponent->IsAttachedToStreamingManagerAsStatic()); // A component can only be referenced in one level, so if it was here, we can clear the flag PrimitiveComponent->GetStreamingState().SetAttachedToStreamingManagerAsStatic(false); } };
50 Вызывает StaticInstances.ForEachReferencedComponent(DetachComponent)
51 Вызывает Algo::ForEach(UnprocessedComponents, DetachComponent)
52 Вызывает Algo::ForEach(PendingComponents, DetachComponent)
55 Если (RemovedRenderAssets)
57   Цикл — for (auto It = StaticInstances.GetRenderAssetIterator(); It; ++It)
59     Вызывает RemovedRenderAssets->Push(*It)
63 Записывает в BuildStep значение EStaticBuildStep::BuildTextureLookUpMap
64 Вызывает UnprocessedComponents.Empty()
65 Вызывает PendingComponents.Empty()
66 Вызывает TextureGuidToLevelIndex.Empty()
67 Записывает в bIsInitialized значение false
69 Если (Level)
71   Записывает в Level->bStaticComponentsRegisteredInStreamingManager значение false
```

<a id="sym-1354768"></a>

## FLevelRenderAssetManager::Remove::__anon5cd8a4950102

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 36 · function

```
FLevelRenderAssetManager::Remove::__anon5cd8a4950102(const IPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 36–48

```
35 Захват лямбды — []
37 Если (PrimitiveComponent)
40   Вызывает check(!PrimitiveComponent->GetUObject() || PrimitiveComponent->GetUObject()->IsValidLowLevelFast())
46   Вызывает PrimitiveComponent->GetStreamingState().SetAttachedToStreamingManagerAsStatic(false)
```

<a id="sym-1354769"></a>

## FLevelRenderAssetManager::GetWorldTime

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 75 · function

```
float FLevelRenderAssetManager::GetWorldTime() const
```

AST · строки 75–78

```
77 Возвращает Level ? FRenderAssetStreamingManagerHelper::GetWorldTime(Level->GetWorld()) : 0.f
```

<a id="sym-1354770"></a>

## FLevelRenderAssetManager::SetAsStatic

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 80 · function

```
void FLevelRenderAssetManager::SetAsStatic(FDynamicRenderAssetInstanceManager & DynamicComponentManager,const IPrimitiveComponent * Primitive,bool bIsConcurrent)
```

AST · строки 80–100

```
82 Вызывает check(Primitive)
83 Объявляет — FRenderAssetOwnerStreamingState& StreamingState = Primitive->GetStreamingState();
85 Вызывает StreamingState.SetAttachedToStreamingManagerAsStatic(true)
86 Если (StreamingState.IsHandledByStreamingManagerAsDynamic())
88   Если (bIsConcurrent)
90     Вызывает SetAsLock.Lock()
91     Вызывает DynamicComponentManager.Remove(Primitive, nullptr)
92     Вызывает SetAsLock.Unlock()
94   Иначе
96     Вызывает DynamicComponentManager.Remove(Primitive, nullptr)
98   Вызывает StreamingState.SetHandledByStreamingManagerAsDynamic(false)
```

<a id="sym-1354771"></a>

## FLevelRenderAssetManager::SetAsDynamic

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 103 · function

```
void FLevelRenderAssetManager::SetAsDynamic(FDynamicRenderAssetInstanceManager & DynamicComponentManager,FStreamingTextureLevelContext & LevelContext,const IPrimitiveComponent * Primitive,bool bIsConcurrent)
```

AST · строки 103–122

```
105 Вызывает check(Primitive)
106 Объявляет — FRenderAssetOwnerStreamingState& StreamingState = Primitive->GetStreamingState();
108 Вызывает StreamingState.SetAttachedToStreamingManagerAsStatic(false)
109 Если (!StreamingState.IsHandledByStreamingManagerAsDynamic())
111   Если (bIsConcurrent)
113     Вызывает SetAsLock.Lock()
114     Вызывает DynamicComponentManager.Add(Primitive, LevelContext)
115     Вызывает SetAsLock.Unlock()
117   Иначе
119     Вызывает DynamicComponentManager.Add(Primitive, LevelContext)
```

<a id="sym-1354772"></a>

## FLevelRenderAssetManager::IncrementalBuild

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 124 · function

```
void FLevelRenderAssetManager::IncrementalBuild(FDynamicRenderAssetInstanceManager & DynamicComponentManager,FStreamingTextureLevelContext & LevelContext,bool bForceCompletion,int64 & NumStepsLeft)
```

AST · строки 124–350

```
126 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FLevelRenderAssetManager_IncrementalBuild)
127 Вызывает check(Level)
129 Объявляет — const float MaxTextureUVDensity = CVarStreamingMaxTextureUVDensity.GetValueOnAnyThread();
131 Выбор ветви — switch (BuildStep)
133   Ветка EStaticBuildStep::BuildTextureLookUpMap
135     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLevelRenderAssetManager::IncrementalBuild_BuildTextureLookUpMap)
137     Вызывает TextureGuidToLevelIndex.Reserve(Level->StreamingTextureGuids.Num())
138     Цикл — for (int32 TextureIndex = 0; TextureIndex < Level->StreamingTextureGuids.Num(); ++TextureIndex)
140       Вызывает TextureGuidToLevelIndex.Add(Level->StreamingTextureGuids[TextureIndex], TextureIndex)
142     Обновляет NumStepsLeft операцией -= с Level->StreamingTextureGuids.Num()
143     Записывает в BuildStep значение EStaticBuildStep::ProcessActors
146     Вызывает LevelContext.UpdateContext(GetCurrentMaterialQualityLevelChecked(), Level, &TextureGuidToLevelIndex)
147     Выходит из ближайшего цикла или switch — break;
149   Ветка EStaticBuildStep::ProcessActors
151     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLevelRenderAssetManager::IncrementalBuild_ProcessActors)
156     Операция — struct FProcessActorContext { TArray<const IPrimitiveComponent*> UnprocessedComponents{}; int32 NumSteps = 0; }
162     Объявляет — int32 MinBatchSize = 1;
163     Объявляет — bool bIsParallelForAllowed = FRenderAssetStreamingManager::IsParallelForAllowedDuringIncrementalUpdate(Level->Actors.Num(), MinBatchSize);
164     Объявляет — TArray<FProcessActorContext> Contexts;
165     Вызывает ParallelForWithTaskContext(TEXT("ProcessActors"), Contexts, Level->Actors.Num(), MinBatchSize, [this, &DynamicComponentManager, &LevelContext, bIsParallelForAllowed](FProcessActorContext& Context, int32 Index) { if (const AActor* Actor = Level->Actors[Index]) { int32 NumSteps = 0; const bool bIsStaticActor = Actor->IsRootComponentStatic(); Actor->ForEachComponent<UPrimitiveComponent>(false, [this, &DynamicComponentManager, &Context, &LevelContext, &NumSteps, &bIsStaticActor, bIsParallelForAllowed] (UPrimitiveComponent* Primitive) { if (bIsStaticActor && Primitive->Mobility == EComponentMobility::Static) { SetAsStatic(DynamicComponentManager, Primitive->GetPrimitiveComponentInterface(), bIsParallelForAllowed); Context.UnprocessedComponents.Push(Primitive->GetPrimitiveComponentInterface()); } else { SetAsDynamic(DynamicComponentManager, LevelContext, Primitive->GetPrimitiveComponentInterface(), bIsParallelForAllowed); } ++NumSteps; }); Context.NumSteps += FMath::Max<int32>(NumSteps, 1); } }, bIsParallelForAllowed ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
189     Перебор — for (FProcessActorContext& Context : Contexts)
191       Вызывает UnprocessedComponents.Append(Context.UnprocessedComponents)
192       Обновляет NumStepsLeft операцией -= с Context.NumSteps
195     Обновляет NumStepsLeft операцией -= с (int64)FMath::Max<int32>(Level->Actors.Num(), 1)
198     Записывает в Level->bStaticComponentsRegisteredInStreamingManager значение true
200     Записывает в BuildStep значение EStaticBuildStep::ProcessComponents
201     Выходит из ближайшего цикла или switch — break;
203   Ветка EStaticBuildStep::ProcessComponents
205     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLevelRenderAssetManager::IncrementalBuild_ProcessComponents)
206     Объявляет — const bool bLevelIsVisible = Level->bIsVisible;
208     Объявляет — const int32 UnprocessedComponentCount = UnprocessedComponents.Num();
209     Объявляет — const int32 ToProcessComponentCount = bForceCompletion ? UnprocessedComponentCount : FMath::Min<int32>(NumStepsLeft, UnprocessedComponentCount);
210     Объявляет — int32 MinBatchSize = 1;
211     Если (FRenderAssetStreamingManager::IsParallelForAllowedDuringIncrementalUpdate(ToProcessComponentCount, MinBatchSize) && StaticInstances.CanAddComponent())
213       Объявляет — TArray<FRenderAssetInstanceState::FPreAddComponentPayload> Payloads;
214       Вызывает Payloads.SetNum(ToProcessComponentCount)
217       Вызывает LevelContext.SetForceNoUseBuiltData(true)
218       Вызывает ParallelFor(TEXT("PreAddComponents"), ToProcessComponentCount, MinBatchSize, [&](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); const IPrimitiveComponent* Primitive = UnprocessedComponents[UnprocessedComponentCount - Index - 1]; FRenderAssetInstanceState::PreAddComponent(Primitive, LevelContext, MaxTextureUVDensity, Payloads[Index]); })
224       Вызывает LevelContext.SetForceNoUseBuiltData(false)
227       Вызывает StaticInstances.Add(Payloads, [this, &DynamicComponentManager, &LevelContext, bLevelIsVisible](const FRenderAssetInstanceState::FPreAddComponentPayload& Payload, EAddComponentResult AddResult) { check(AddResult != EAddComponentResult::Success); if (AddResult == EAddComponentResult::Fail && !bLevelIsVisible) { // Retry once the level becomes visible. PendingComponents.Add(Payload.Component); } else { // Here we also handle the case for Fail_UIDensityConstraint. SetAsDynamic(DynamicComponentManager, LevelContext, Payload.Component); } })
242       Обновляет NumStepsLeft операцией -= с ToProcessComponentCount
243       Вызывает UnprocessedComponents.SetNum(UnprocessedComponentCount - ToProcessComponentCount, EAllowShrinking::No)
245     Иначе
247       Цикл с условием — while ((bForceCompletion || NumStepsLeft > 0) && UnprocessedComponents.Num())
249         Объявляет — const IPrimitiveComponent* Primitive = UnprocessedComponents.Pop(EAllowShrinking::No);
251         Объявляет — const EAddComponentResult AddResult = StaticInstances.Add(Primitive, LevelContext, MaxTextureUVDensity);
252         Если (AddResult == EAddComponentResult::Fail && !bLevelIsVisible)
255           Вызывает PendingComponents.Add(Primitive)
257         Иначе
257           Если (AddResult != EAddComponentResult::Success)
260             Вызывает SetAsDynamic(DynamicComponentManager, LevelContext, Primitive)
263         Операция — --NumStepsLeft
267     Если (!UnprocessedComponents.Num())
269       Вызывает UnprocessedComponents.Empty()
270       Записывает в BuildStep значение EStaticBuildStep::NormalizeLightmapTexelFactors
272     Выходит из ближайшего цикла или switch — break;
274   Ветка EStaticBuildStep::NormalizeLightmapTexelFactors
276     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLevelRenderAssetManager::IncrementalBuild_NormalizeLightmapTexelFactors)
278     Вызывает StaticInstances.NormalizeLightmapTexelFactor()
279     Записывает в BuildStep значение EStaticBuildStep::CompileElements
280     Выходит из ближайшего цикла или switch — break;
282   Ветка EStaticBuildStep::CompileElements
284     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLevelRenderAssetManager::IncrementalBuild_CompileElements)
287     Обновляет NumStepsLeft операцией -= с (int64)StaticInstances.CompileElements()
288     Записывает в BuildStep значение EStaticBuildStep::WaitForRegistration
289     Выходит из ближайшего цикла или switch — break;
291   Ветка EStaticBuildStep::WaitForRegistration
292     Если (Level->bIsVisible)
294       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLevelRenderAssetManager::IncrementalBuild_WaitForRegistration)
296       Объявляет — TArray<const IPrimitiveComponent*> RemovedPrimitives;
297       Обновляет NumStepsLeft операцией -= с (int64)StaticInstances.CheckRegistrationAndUnpackBounds(RemovedPrimitives)
298       Перебор — for (const IPrimitiveComponent* Primitive : RemovedPrimitives)
300         Вызывает SetAsDynamic(DynamicComponentManager, LevelContext, Primitive)
303       Обновляет NumStepsLeft операцией -= с (int64)PendingComponents.Num()
306       Объявляет — const int32 ToProcessComponentCount = PendingComponents.Num();
307       Объявляет — int32 MinBatchSize = 1;
308       Если (FRenderAssetStreamingManager::IsParallelForAllowedDuringIncrementalUpdate(ToProcessComponentCount, MinBatchSize) && StaticInstances.CanAddComponent())
310         Объявляет — TArray<FRenderAssetInstanceState::FPreAddComponentPayload> Payloads;
311         Вызывает Payloads.SetNum(ToProcessComponentCount)
314         Вызывает LevelContext.SetForceNoUseBuiltData(true)
315         Вызывает ParallelFor(TEXT("PreAddComponents"), ToProcessComponentCount, MinBatchSize, [&](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); FRenderAssetInstanceState::PreAddComponent(PendingComponents[Index], LevelContext, MaxTextureUVDensity, Payloads[Index]); })
320         Вызывает LevelContext.SetForceNoUseBuiltData(false)
323         Вызывает StaticInstances.Add(Payloads, [this, &DynamicComponentManager, &LevelContext](const FRenderAssetInstanceState::FPreAddComponentPayload& Payload, EAddComponentResult AddResult) { check(AddResult != EAddComponentResult::Success); SetAsDynamic(DynamicComponentManager, LevelContext, Payload.Component); })
329       Иначе
331         Цикл с условием — while (PendingComponents.Num())
333           Объявляет — const IPrimitiveComponent* Primitive = PendingComponents.Pop(EAllowShrinking::No);
335           Если (StaticInstances.Add(Primitive, LevelContext, MaxTextureUVDensity) != EAddComponentResult::Success)
337             Вызывает SetAsDynamic(DynamicComponentManager, LevelContext, Primitive)
342       Вызывает PendingComponents.Empty()
343       Вызывает TextureGuidToLevelIndex.Empty()
344       Записывает в BuildStep значение EStaticBuildStep::Done
346     Выходит из ближайшего цикла или switch — break;
347   Ветка default
348     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1354773"></a>

## FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950202

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 166 · function

```
FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950202(FProcessActorContext& Context, int32 Index)
```

Лямбда AST · строки 166–187

```
165 Захват лямбды — [this, &DynamicComponentManager, &LevelContext, bIsParallelForAllowed]
167 Если (const AActor* Actor = Level->Actors[Index])
169   Объявляет — int32 NumSteps = 0;
170   Объявляет — const bool bIsStaticActor = Actor->IsRootComponentStatic();
171   Вызывает Actor->ForEachComponent<UPrimitiveComponent>(false, [this, &DynamicComponentManager, &Context, &LevelContext, &NumSteps, &bIsStaticActor, bIsParallelForAllowed] (UPrimitiveComponent* Primitive) { if (bIsStaticActor && Primitive->Mobility == EComponentMobility::Static) { SetAsStatic(DynamicComponentManager, Primitive->GetPrimitiveComponentInterface(), bIsParallelForAllowed); Context.UnprocessedComponents.Push(Primitive->GetPrimitiveComponentInterface()); } else { SetAsDynamic(DynamicComponentManager, LevelContext, Primitive->GetPrimitiveComponentInterface(), bIsParallelForAllowed); } ++NumSteps; })
185   Обновляет Context.NumSteps операцией += с FMath::Max<int32>(NumSteps, 1)
```

<a id="sym-1354774"></a>

## FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950202::__anon5cd8a4950302

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 173 · function

```
FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950202::__anon5cd8a4950302(UPrimitiveComponent* Primitive)
```

Лямбда AST · строки 173–184

```
171 Захват лямбды — [this, &DynamicComponentManager, &Context, &LevelContext, &NumSteps, &bIsStaticActor, bIsParallelForAllowed]
174 Если (bIsStaticActor && Primitive->Mobility == EComponentMobility::Static)
176   Вызывает SetAsStatic(DynamicComponentManager, Primitive->GetPrimitiveComponentInterface(), bIsParallelForAllowed)
177   Вызывает Context.UnprocessedComponents.Push(Primitive->GetPrimitiveComponentInterface())
179 Иначе
181   Вызывает SetAsDynamic(DynamicComponentManager, LevelContext, Primitive->GetPrimitiveComponentInterface(), bIsParallelForAllowed)
183 Операция — ++NumSteps
```

<a id="sym-1354775"></a>

## FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950402

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 219 · function

```
FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950402(int32 Index)
```

Лямбда AST · строки 219–223

```
218 Захват лямбды — [&]
220 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
221 Объявляет — const IPrimitiveComponent* Primitive = UnprocessedComponents[UnprocessedComponentCount - Index - 1];
222 Вызывает FRenderAssetInstanceState::PreAddComponent(Primitive, LevelContext, MaxTextureUVDensity, Payloads[Index])
```

<a id="sym-1354776"></a>

## FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950502

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 228 · function

```
FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950502(const FRenderAssetInstanceState::FPreAddComponentPayload& Payload, EAddComponentResult AddResult)
```

Лямбда AST · строки 228–240

```
227 Захват лямбды — [this, &DynamicComponentManager, &LevelContext, bLevelIsVisible]
229 Вызывает check(AddResult != EAddComponentResult::Success)
230 Если (AddResult == EAddComponentResult::Fail && !bLevelIsVisible)
233   Вызывает PendingComponents.Add(Payload.Component)
235 Иначе
238   Вызывает SetAsDynamic(DynamicComponentManager, LevelContext, Payload.Component)
```

<a id="sym-1354777"></a>

## FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950602

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 316 · function

```
FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950602(int32 Index)
```

Лямбда AST · строки 316–319

```
315 Захват лямбды — [&]
317 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
318 Вызывает FRenderAssetInstanceState::PreAddComponent(PendingComponents[Index], LevelContext, MaxTextureUVDensity, Payloads[Index])
```

<a id="sym-1354778"></a>

## FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950702

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 324 · function

```
FLevelRenderAssetManager::IncrementalBuild::__anon5cd8a4950702(const FRenderAssetInstanceState::FPreAddComponentPayload& Payload, EAddComponentResult AddResult)
```

Лямбда AST · строки 324–327

```
323 Захват лямбды — [this, &DynamicComponentManager, &LevelContext]
325 Вызывает check(AddResult != EAddComponentResult::Success)
326 Вызывает SetAsDynamic(DynamicComponentManager, LevelContext, Payload.Component)
```

<a id="sym-1354779"></a>

## FLevelRenderAssetManager::NeedsIncrementalBuild

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 352 · function

```
bool FLevelRenderAssetManager::NeedsIncrementalBuild(int32 NumStepsLeftForIncrementalBuild) const
```

AST · строки 352–368

```
354 Вызывает check(Level)
356 Если (BuildStep == EStaticBuildStep::Done)
358   Возвращает false
360 Иначе
360   Если (Level->bIsVisible)
362     Возвращает true
364   Иначе
366     Возвращает BuildStep != EStaticBuildStep::WaitForRegistration && NumStepsLeftForIncrementalBuild > 0
```

<a id="sym-1354780"></a>

## FLevelRenderAssetManager::IncrementalUpdate

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 370 · function

```
void FLevelRenderAssetManager::IncrementalUpdate(FDynamicRenderAssetInstanceManager & DynamicComponentManager,FRemovedRenderAssetArray & RemovedRenderAssets,int64 & NumStepsLeftForIncrementalBuild,float Percentage,bool bUseDynamicStreaming)
```

AST · строки 370–407

```
377 Вызывает check(Level)
379 Если (NeedsIncrementalBuild(NumStepsLeftForIncrementalBuild))
381   Объявляет — FStreamingTextureLevelContext LevelContext(GetCurrentMaterialQualityLevelChecked(), Level, &TextureGuidToLevelIndex);
382   Тело цикла — do
384     Вызывает IncrementalBuild(DynamicComponentManager, LevelContext, Level->bIsVisible, NumStepsLeftForIncrementalBuild)
382   Условие продолжения — (NeedsIncrementalBuild(NumStepsLeftForIncrementalBuild))
389 Если (BuildStep == EStaticBuildStep::Done)
391   Если (Level->bIsVisible)
393     Записывает в bIsInitialized значение true
395     Вызывает StaticInstances.Refresh(Percentage)
397   Иначе
397     Если (bIsInitialized)
400       Цикл — for (auto It = StaticInstances.GetRenderAssetIterator(); It; ++It)
402         Вызывает RemovedRenderAssets.Push(*It)
404       Записывает в bIsInitialized значение false
```

<a id="sym-1354781"></a>

## FLevelRenderAssetManager::NotifyLevelOffset

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 409 · function

```
void FLevelRenderAssetManager::NotifyLevelOffset(const FVector & Offset)
```

AST · строки 409–416

```
411 Если (BuildStep == EStaticBuildStep::Done)
414   Вызывает StaticInstances.OffsetBounds(Offset)
```

<a id="sym-1354782"></a>

## FLevelRenderAssetManager::GetAllocatedSize

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.cpp, строка 418 · function

```
uint32 FLevelRenderAssetManager::GetAllocatedSize() const
```

AST · строки 418–423

```
420 Возвращает StaticInstances.GetAllocatedSize() + UnprocessedComponents.GetAllocatedSize() + PendingComponents.GetAllocatedSize()
```

<a id="sym-1354783"></a>

## FLevelRenderAssetManager::FLevelRenderAssetManager

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 24 · prototype

```
FLevelRenderAssetManager::FLevelRenderAssetManager(ULevel * InLevel,RenderAssetInstanceTask::FDoWorkTask & AsyncTask)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354766)

<a id="sym-1354784"></a>

## FLevelRenderAssetManager::GetLevel

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 26 · function

```
ULevel * FLevelRenderAssetManager::GetLevel() const
```

AST · строки 26–26

```
26 Возвращает Level
```

<a id="sym-1354785"></a>

## FLevelRenderAssetManager::HasRenderAssetReferences

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 28 · function

```
bool FLevelRenderAssetManager::HasRenderAssetReferences() const
```

Возвращает результат StaticInstances.HasRenderAssetReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает StaticInstances.HasRenderAssetReferences()
```

<a id="sym-1354786"></a>

## FLevelRenderAssetManager::Remove

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 31 · prototype

```
void FLevelRenderAssetManager::Remove(FRemovedRenderAssetArray * RemovedRenderAssets)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354767)

Комментарий исходника

```
Remove the whole level. Optional list of textures or meshes referenced
```

<a id="sym-1354787"></a>

## FLevelRenderAssetManager::RemoveActorReferences

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 35 · function

```
void FLevelRenderAssetManager::RemoveActorReferences(const AActor * Actor)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1354788"></a>

## FLevelRenderAssetManager::RemoveComponentReferences

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 37 · function

```
void FLevelRenderAssetManager::RemoveComponentReferences(const IPrimitiveComponent * Component,FRemovedRenderAssetArray & RemovedRenderAssets)
```

AST · строки 37–43

```
40 Вызывает StaticInstances.Remove(Component, &RemovedRenderAssets)
41 Вызывает UnprocessedComponents.RemoveSingleSwap(Component)
42 Вызывает PendingComponents.RemoveSingleSwap(Component)
```

<a id="sym-1354789"></a>

## FLevelRenderAssetManager::GetStaticInstances

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 45 · function

```
const FStaticRenderAssetInstanceManager & FLevelRenderAssetManager::GetStaticInstances() const
```

Границы Ctags · строки 45–45

```
45 Возвращает StaticInstances
```

<a id="sym-1354790"></a>

## FLevelRenderAssetManager::GetWorldTime

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 47 · prototype

```
float FLevelRenderAssetManager::GetWorldTime() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354769)

<a id="sym-1354791"></a>

## FLevelRenderAssetManager::GetAsyncView

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 49 · function

```
FRenderAssetInstanceAsyncView FLevelRenderAssetManager::GetAsyncView()
```

AST · строки 49–49

```
49 Возвращает FRenderAssetInstanceAsyncView(StaticInstances.GetAsyncView(true))
```

<a id="sym-1354792"></a>

## FLevelRenderAssetManager::GetRawAsyncView

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 50 · function

```
const FRenderAssetInstanceView * FLevelRenderAssetManager::GetRawAsyncView()
```

Возвращает результат StaticInstances.GetAsyncView с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 50–50

```
50 Возвращает StaticInstances.GetAsyncView(false)
```

<a id="sym-1354793"></a>

## FLevelRenderAssetManager::IncrementalUpdate

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 52 · prototype

```
void FLevelRenderAssetManager::IncrementalUpdate(FDynamicRenderAssetInstanceManager & DynamicManager,FRemovedRenderAssetArray & RemovedRenderAssets,int64 & NumStepsLeftForIncrementalBuild,float Percentage,bool bUseDynamicStreaming)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354780)

<a id="sym-1354794"></a>

## FLevelRenderAssetManager::GetAllocatedSize

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 54 · prototype

```
uint32 FLevelRenderAssetManager::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354782)

<a id="sym-1354795"></a>

## FLevelRenderAssetManager::IsInitialized

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 56 · function

```
bool FLevelRenderAssetManager::IsInitialized() const
```

AST · строки 56–56

```
56 Возвращает bIsInitialized
```

<a id="sym-1354796"></a>

## FLevelRenderAssetManager::HasBeenReferencedToStreamedTextures

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 57 · function

```
bool FLevelRenderAssetManager::HasBeenReferencedToStreamedTextures() const
```

AST · строки 57–57

```
57 Возвращает bHasBeenReferencedToStreamedTextures
```

<a id="sym-1354797"></a>

## FLevelRenderAssetManager::SetReferencedToStreamedTextures

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 58 · function

```
void FLevelRenderAssetManager::SetReferencedToStreamedTextures()
```

Выполняет присваивание bHasBeenReferencedToStreamedTextures из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в bHasBeenReferencedToStreamedTextures значение true
```

<a id="sym-1354798"></a>

## FLevelRenderAssetManager::NotifyLevelOffset

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 60 · prototype

```
void FLevelRenderAssetManager::NotifyLevelOffset(const FVector & Offset)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354781)

<a id="sym-1354799"></a>

## FLevelRenderAssetManager::NeedsIncrementalBuild

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 95 · prototype

```
bool FLevelRenderAssetManager::NeedsIncrementalBuild(int32 NumStepsLeftForIncrementalBuild) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354779)

<a id="sym-1354800"></a>

## FLevelRenderAssetManager::IncrementalBuild

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 96 · prototype

```
void FLevelRenderAssetManager::IncrementalBuild(FDynamicRenderAssetInstanceManager & DynamicComponentManager,FStreamingTextureLevelContext & LevelContext,bool bForceCompletion,int64 & NumStepsLeft)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354772)

<a id="sym-1354801"></a>

## FLevelRenderAssetManager::SetAsStatic

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 98 · prototype

```
void FLevelRenderAssetManager::SetAsStatic(FDynamicRenderAssetInstanceManager & DynamicComponentManager,const IPrimitiveComponent * Primitive,bool bIsConcurrent=false)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354770)

<a id="sym-1354802"></a>

## FLevelRenderAssetManager::SetAsDynamic

Source/Runtime/Engine/Private/Streaming/LevelTextureManager.h, строка 99 · prototype

```
void FLevelRenderAssetManager::SetAsDynamic(FDynamicRenderAssetInstanceManager & DynamicComponentManager,FStreamingTextureLevelContext & LevelContext,const IPrimitiveComponent * Primitive,bool bIsConcurrent=false)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354771)

<a id="sym-1354803"></a>

## IsAssetStreamingSuspended

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 40 · function

```
bool IsAssetStreamingSuspended()
```

AST · строки 40–43

```
42 Возвращает GRenderAssetStreamingSuspension.load(std::memory_order_relaxed) > 0
```

<a id="sym-1354804"></a>

## SuspendRenderAssetStreaming

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 45 · function

```
void SuspendRenderAssetStreaming()
```

AST · строки 45–129

```
47 Вызывает ensure(IsInGameThread())
49 Если (GRenderAssetStreamingSuspension.fetch_add(1, std::memory_order_relaxed) == 0)
51   Объявляет — bool bHasPendingStreamingRequest = false;
54   Объявляет — TArray<UStreamableRenderAsset*> LockedAssets;
55   Цикл — for (TObjectIterator<UStreamableRenderAsset> It; It; ++It)
57     Объявляет — UStreamableRenderAsset* CurrentAsset = *It;
58     Если (CurrentAsset && CurrentAsset->IsStreamable() && CurrentAsset->HasPendingInitOrStreaming())
60       Записывает в bHasPendingStreamingRequest значение true
61       Если (CurrentAsset->IsPendingStreamingRequestLocked())
63         Вызывает LockedAssets.Add(CurrentAsset)
71   Объявляет — float TimeLimit = GStreamingFlushTimeOut;
73   Цикл с условием — while (LockedAssets.Num() && (TimeLimit > 0 || GStreamingFlushTimeOut <= 0))
75     Вызывает FPlatformProcess::Sleep(RENDER_ASSET_STREAMING_SLEEP_DT)
76     Вызывает ENQUEUE_RENDER_COMMAND(FlushCommand)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); })
81     Вызывает FlushRenderingCommands()
83     Обновляет TimeLimit операцией -= с RENDER_ASSET_STREAMING_SLEEP_DT
85     Цикл — for (int32 LockedIndex = 0; LockedIndex < LockedAssets.Num(); ++LockedIndex)
87       Объявляет — UStreamableRenderAsset* CurrentAsset = LockedAssets[LockedIndex];
88       Если (!CurrentAsset || !CurrentAsset->IsPendingStreamingRequestLocked())
90         Вызывает LockedAssets.RemoveAtSwap(LockedIndex)
91         Операция — --LockedIndex
96   Если (TimeLimit <= 0 && GStreamingFlushTimeOut > 0)
98     Вызывает UE_LOGF(LogContentStreaming, Error, "SuspendRenderAssetStreaming timed out while waiting for asset:")
99     Цикл — for (int32 LockedIndex = 0; LockedIndex < LockedAssets.Num(); ++LockedIndex)
101       Объявляет — UStreamableRenderAsset* CurrentAsset = LockedAssets[LockedIndex];
102       Если (CurrentAsset)
104         Если (!IsValid(CurrentAsset) || CurrentAsset->HasAnyFlags(RF_BeginDestroyed|RF_FinishDestroyed))
106           Вызывает UE_LOGF(LogContentStreaming, Error, "	%ls", *CurrentAsset->GetFullName())
108         Иначе
110           Вызывает UE_LOGF(LogContentStreaming, Error, "	%ls (PendingKill)", *CurrentAsset->GetFullName())
118   Если (bHasPendingStreamingRequest)
121     Вызывает ENQUEUE_RENDER_COMMAND(FlushCommand)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); })
126     Вызывает FlushRenderingCommands()
```

<a id="sym-1354805"></a>

## SuspendRenderAssetStreaming::__anon4cd9aa140102

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 78 · function

```
SuspendRenderAssetStreaming::__anon4cd9aa140102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — []
79 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-1354806"></a>

## SuspendRenderAssetStreaming::__anon4cd9aa140202

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 123 · function

```
SuspendRenderAssetStreaming::__anon4cd9aa140202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — []
124 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-1354807"></a>

## ResumeRenderAssetStreaming

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 131 · function

```
void ResumeRenderAssetStreaming()
```

Передаёт управление GRenderAssetStreamingSuspension.fetch_sub с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает GRenderAssetStreamingSuspension.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1354808"></a>

## FRenderAssetUpdateHelper::TickRenderAssetUpdateForGarbageCollection

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 138 · function

```
bool FRenderAssetUpdateHelper::TickRenderAssetUpdateForGarbageCollection(TRefCountPtr<FRenderAssetUpdate> RenderAssetUpdate)
```

AST · строки 138–151

```
142 Если (RenderAssetUpdate->GetRelevantThread() == FRenderAssetUpdate::TT_Async)
144   Вызывает RenderAssetUpdate->Tick(FRenderAssetUpdate::TT_GameRunningAsync)
146 Иначе
148   Вызывает RenderAssetUpdate->Tick(GIsThreadedRendering ? FRenderAssetUpdate::TT_None : FRenderAssetUpdate::TT_Render)
150 Возвращает RenderAssetUpdate->IsCompleted()
```

<a id="sym-1354809"></a>

## FRenderAssetUpdate::FRenderAssetUpdate

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 154 · function

```
FRenderAssetUpdate::FRenderAssetUpdate(const UStreamableRenderAsset * InAsset)
```

AST · строки 154–172

```
155 Инициализирует — : ResourceState(InAsset->GetStreamableResourceState()) , CurrentFirstLODIdx(InAsset->GetStreamableResourceState().ResidentFirstLODIdx()) , PendingFirstLODIdx(InAsset->GetStreamableResourceState().RequestedFirstLODIdx()) , ScheduledGTTasks(0) , ScheduledRenderTasks(0) , ScheduledAsyncTasks(0) , StreamableAsset(InAsset) , bIsCancelled(false) , bDeferExecution(false) , bSuccess(false) , TaskState(TS_Init)
167 Вызывает check(InAsset)
168 Если (!ensure(ResourceState.IsValidForStreamingRequest()))
170   Записывает в bIsCancelled значение true
```

<a id="sym-1354810"></a>

## FRenderAssetUpdate::~FRenderAssetUpdate

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 174 · function

```
FRenderAssetUpdate::~FRenderAssetUpdate()
```

AST · строки 174–178

```
177 Вызывает check(TaskSynchronization.GetValue() == 0 && TaskState == TS_Done)
```

<a id="sym-1354811"></a>

## FRenderAssetUpdate::Release

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 180 · function

```
FReturnedRefCountValue FRenderAssetUpdate::Release() const
```

AST · строки 180–196

```
182 Объявляет — uint32 NewValue = (uint32)NumRefs.Decrement();
183 Если (NewValue == 0)
185   Если (ensure(TaskState == TS_Done) && !TaskSynchronization.GetValue())
187     Операция — delete this
189   Иначе
192     Вызывает UE_LOGF(LogContentStreaming, Error, "RenderAssetUpdate is leaking (State=%d)", (int32)TaskState)
195 Возвращает FReturnedRefCountValue{NewValue}
```

<a id="sym-1354812"></a>

## FRenderAssetUpdate::Tick

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 198 · function

```
void FRenderAssetUpdate::Tick(EThreadType InCurrentThread)
```

AST · строки 198–242

```
200 Если (TaskState != TS_Done)
202   Объявляет — bool bIsLocked = true;
206   Если (InCurrentThread == TT_None || (InCurrentThread == TT_Render && !GIsThreadedRendering))
208     Записывает в bIsLocked значение CS.TryLock()
210   Иначе
210     Если (InCurrentThread == TT_GameRunningAsync)
213       Записывает в bIsLocked значение CS.TryLock()
214       Записывает в InCurrentThread значение TT_Async
216     Иначе
218       Вызывает CS.Lock()
221   Если (bIsLocked)
224     Объявляет — const bool bWasAlreadyLocked = (TaskState == TS_Locked);
225     Записывает в TaskState значение TS_Locked
227     Объявляет — ETaskState TickResult;
228     Ветка препроцессора — #if !UE_BUILD_SHIPPING
229       Записывает в TickResult значение IterateInternalTickWithProfiling(InCurrentThread, bWasAlreadyLocked)
230       Ветка препроцессора — #else
231         Записывает в TickResult значение IterateInternalTick(InCurrentThread, bWasAlreadyLocked)
235     Если (!bWasAlreadyLocked)
237       Записывает в TaskState значение TickResult
239     Вызывает CS.Unlock()
```

<a id="sym-1354813"></a>

## FRenderAssetUpdate::IterateInternalTick

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 244 · function

```
ETaskState FRenderAssetUpdate::IterateInternalTick(EThreadType InCurrentThread,bool bWasAlreadyLocked)
```

AST · строки 244–255

```
246 Объявляет — ETaskState TickResult;
247 Тело цикла — do // Iterate as long as there is progress
251   Записывает в TickResult значение TickInternal(InCurrentThread, !bWasAlreadyLocked && !bIsCancelled)
247 Условие продолжения — (TickResult == TS_Locked)
254 Возвращает TickResult
```

<a id="sym-1354814"></a>

## FRenderAssetUpdate::IterateInternalTickWithProfiling

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 258 · function

```
ETaskState FRenderAssetUpdate::IterateInternalTickWithProfiling(EThreadType InCurrentThread,bool bWasAlreadyLocked)
```

AST · строки 258–275

```
260 Объявляет — ETaskState TickResult;
261 Если (StreamableAsset)
263   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(StreamableAsset, ELLMTagSet::Assets)
264   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(StreamableAsset->GetClass(), ELLMTagSet::AssetClasses)
265   Вызывает UE_TRACE_METADATA_SCOPE_ASSET(StreamableAsset, StreamableAsset->GetClass())
267   Записывает в TickResult значение IterateInternalTick(InCurrentThread, bWasAlreadyLocked)
269 Иначе
271   Записывает в TickResult значение IterateInternalTick(InCurrentThread, bWasAlreadyLocked)
274 Возвращает TickResult
```

<a id="sym-1354815"></a>

## FRenderAssetUpdateTickGTTask::FRenderAssetUpdateTickGTTask

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 281 · function

```
FRenderAssetUpdateTickGTTask::FRenderAssetUpdateTickGTTask(FRenderAssetUpdate * InUpdate)
```

Границы Ctags · строки 281–283

```
283 Пустое тело функции.
```

<a id="sym-1354816"></a>

## FRenderAssetUpdateTickGTTask::GetStatId

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 285 · function

```
TStatId FRenderAssetUpdateTickGTTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRenderAssetUpdateTickGTTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRenderAssetUpdateTickGTTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1354817"></a>

## FRenderAssetUpdateTickGTTask::GetDesiredThread

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 290 · function

```
ENamedThreads::Type FRenderAssetUpdateTickGTTask::GetDesiredThread()
```

Границы Ctags · строки 290–293

```
292 Возвращает ENamedThreads::GameThread
```

<a id="sym-1354818"></a>

## FRenderAssetUpdateTickGTTask::GetSubsequentsMode

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 295 · function

```
ESubsequentsMode::Type FRenderAssetUpdateTickGTTask::GetSubsequentsMode()
```

Границы Ctags · строки 295–298

```
297 Возвращает ESubsequentsMode::FireAndForget
```

<a id="sym-1354819"></a>

## FRenderAssetUpdateTickGTTask::DoTask

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 300 · function

```
void FRenderAssetUpdateTickGTTask::DoTask(ENamedThreads::Type CurThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 300–305

```
302 Вызывает check(PendingUpdate)
303 Вызывает PendingUpdate->Tick(FRenderAssetUpdate::TT_GameThread)
304 Операция — --PendingUpdate->ScheduledGTTasks
```

<a id="sym-1354820"></a>

## FRenderAssetUpdate::ScheduleGTTask

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 311 · function

```
void FRenderAssetUpdate::ScheduleGTTask()
```

AST · строки 311–326

```
313 Вызывает check(TaskState == TS_Locked)
315 Если (IsInGameThread())
317   Вызывает Tick(TT_GameThread)
319 Иначе
322   Операция — ++ScheduledGTTasks
324   Вызывает TGraphTask<FRenderAssetUpdateTickGTTask>::CreateTask().ConstructAndDispatchWhenReady(this)
```

<a id="sym-1354821"></a>

## FRenderAssetUpdate::ScheduleRenderTask

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 328 · function

```
void FRenderAssetUpdate::ScheduleRenderTask()
```

AST · строки 328–348

```
330 Вызывает check(TaskState == TS_Locked)
333 Операция — ++ScheduledRenderTasks
335 Вызывает AddRef()
337 Вызывает ENQUEUE_RENDER_COMMAND(RenderAssetUpdateCommand)( [&](FRHICommandListImmediate&) { // Recompute the context has things might have changed! Tick(TT_Render); --ScheduledRenderTasks; // Decrement refcount because we don't use a TRefCountPtr with ENQUEUE_RENDER_COMMAND. Release(); })
```

<a id="sym-1354822"></a>

## FRenderAssetUpdate::ScheduleRenderTask::__anon4cd9aa140302

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 339 · function

```
FRenderAssetUpdate::ScheduleRenderTask::__anon4cd9aa140302(FRHICommandListImmediate&)
```

Лямбда AST · строки 339–347

```
338 Захват лямбды — [&]
341 Вызывает Tick(TT_Render)
343 Операция — --ScheduledRenderTasks
346 Вызывает Release()
```

<a id="sym-1354823"></a>

## FRenderAssetUpdate::ScheduleAsyncTask

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 350 · function

```
void FRenderAssetUpdate::ScheduleAsyncTask()
```

AST · строки 350–357

```
352 Вызывает check(TaskState == TS_Locked)
355 Операция — ++ScheduledAsyncTasks
356 Вызывает (new FAsyncMipUpdateTask(this))->StartBackgroundTask()
```

<a id="sym-1354824"></a>

## FRenderAssetUpdate::FMipUpdateTask::DoWork

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 359 · function

```
void FRenderAssetUpdate::FMipUpdateTask::DoWork()
```

Границы Ctags · строки 359–377

```
361 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
362 Вызывает check(PendingUpdate.IsValid())
364 Ветка препроцессора — #if !UE_BUILD_SHIPPING
365   Объявляет — const int32 ExtraSyncLatency = CVarStreamingStressTestExtraAsyncLatency.GetValueOnAnyThread();
366   Если (ExtraSyncLatency > 0)
369     Вызывает FPlatformProcess::Sleep(ExtraSyncLatency * .001f)
374 Вызывает PendingUpdate->Tick(FRenderAssetUpdate::TT_Async)
376 Операция — --PendingUpdate->ScheduledAsyncTasks
```

<a id="sym-1354825"></a>

## FRenderAssetUpdate::DoLock

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 379 · function

```
FRenderAssetUpdate::ETaskState FRenderAssetUpdate::DoLock()
```

AST · строки 379–385

```
381 Вызывает CS.Lock()
382 Объявляет — ETaskState PreviousTaskState = TaskState;
383 Записывает в TaskState значение TS_Locked
384 Возвращает PreviousTaskState
```

<a id="sym-1354826"></a>

## FRenderAssetUpdate::DoUnlock

Source/Runtime/Engine/Private/Streaming/RenderAssetUpdate.cpp, строка 387 · function

```
void FRenderAssetUpdate::DoUnlock(ETaskState PreviousTaskState)
```

AST · строки 387–391

```
389 Записывает в TaskState значение PreviousTaskState
390 Вызывает CS.Unlock()
```

<a id="sym-1354827"></a>

## AServerStreamingLevelsVisibility::AServerStreamingLevelsVisibility

Source/Runtime/Engine/Private/Streaming/ServerStreamingLevelsVisibility.cpp, строка 11 · function

```
AServerStreamingLevelsVisibility::AServerStreamingLevelsVisibility(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–18

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bReplicates значение false
15 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16   Записывает в bListedInSceneOutliner значение false
```

<a id="sym-1354828"></a>

## AServerStreamingLevelsVisibility::SpawnServerActor

Source/Runtime/Engine/Private/Streaming/ServerStreamingLevelsVisibility.cpp, строка 20 · function

```
AServerStreamingLevelsVisibility * AServerStreamingLevelsVisibility::SpawnServerActor(UWorld * InWorld)
```

AST · строки 20–41

```
22 Объявляет — const ENetMode NetMode = InWorld->GetNetMode();
23 Если (InWorld->IsGameWorld() && (NetMode == NM_DedicatedServer || NetMode == NM_ListenServer))
25   Объявляет — FActorSpawnParameters SpawnParams;
26   Записывает в SpawnParams.Name значение AServerStreamingLevelsVisibility::StaticClass()->GetFName()
27   Записывает в SpawnParams.OverrideLevel значение InWorld->PersistentLevel
28   Если (AServerStreamingLevelsVisibility* ServerStreamingLevelVisibility = InWorld->SpawnActor<AServerStreamingLevelsVisibility>(AServerStreamingLevelsVisibility::StaticClass(), SpawnParams))
30     Перебор — for (ULevelStreaming* StreamingLevel : InWorld->GetStreamingLevels())
32       Если (StreamingLevel && StreamingLevel->IsLevelVisible())
34         Вызывает ServerStreamingLevelVisibility->SetIsVisible(StreamingLevel, true)
37     Возвращает ServerStreamingLevelVisibility
40 Возвращает nullptr
```

<a id="sym-1354829"></a>

## AServerStreamingLevelsVisibility::Contains

Source/Runtime/Engine/Private/Streaming/ServerStreamingLevelsVisibility.cpp, строка 43 · function

```
bool AServerStreamingLevelsVisibility::Contains(const FName & InLevelPackageName) const
```

Возвращает результат ServerVisibleStreamingLevels.Contains с аргументами InLevelPackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает ServerVisibleStreamingLevels.Contains(InLevelPackageName)
```

<a id="sym-1354830"></a>

## AServerStreamingLevelsVisibility::GetVisibleStreamingLevel

Source/Runtime/Engine/Private/Streaming/ServerStreamingLevelsVisibility.cpp, строка 48 · function

```
ULevelStreaming * AServerStreamingLevelsVisibility::GetVisibleStreamingLevel(const FName & InPackageName) const
```

AST · строки 48–52

```
50 Объявляет — const TWeakObjectPtr<ULevelStreaming>* StreamingLevel = ServerVisibleStreamingLevels.Find(InPackageName);
51 Возвращает StreamingLevel ? StreamingLevel->Get() : nullptr
```

<a id="sym-1354831"></a>

## AServerStreamingLevelsVisibility::SetIsVisible

Source/Runtime/Engine/Private/Streaming/ServerStreamingLevelsVisibility.cpp, строка 54 · function

```
void AServerStreamingLevelsVisibility::SetIsVisible(ULevelStreaming * InStreamingLevel,bool bInIsVisible)
```

AST · строки 54–71

```
56 Если (ensure(GetLocalRole() == ROLE_Authority))
58   Если (InStreamingLevel)
60     Объявляет — const FName PackageName = InStreamingLevel->GetWorldAssetPackageFName();
61     Если (bInIsVisible)
63       Вызывает ServerVisibleStreamingLevels.Add(PackageName, InStreamingLevel)
65     Иначе
67       Вызывает ServerVisibleStreamingLevels.Remove(PackageName)
```

<a id="sym-1354832"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogSimpleStreamableAssetManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1354833"></a>

## FSimpleStreamableAssetManager::Init

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 79 · function

```
void FSimpleStreamableAssetManager::Init()
```

AST · строки 79–90

```
81 Вызывает check(Instance == nullptr)
82 Записывает в Instance значение new FSimpleStreamableAssetManager()
88 Вызывает check(!PostGCDelegateHandle.IsValid())
89 Записывает в PostGCDelegateHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddStatic(&FSimpleStreamableAssetManager::Process)
```

<a id="sym-1354834"></a>

## FSimpleStreamableAssetManager::Shutdown

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 92 · function

```
void FSimpleStreamableAssetManager::Shutdown()
```

AST · строки 92–104

```
94 Вызывает check(Instance != nullptr)
96 Если (PostGCDelegateHandle.IsValid())
98   Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(PostGCDelegateHandle)
99   Вызывает PostGCDelegateHandle.Reset()
102 Операция — delete Instance
103 Записывает в Instance значение nullptr
```

<a id="sym-1354835"></a>

## FSimpleStreamableAssetManager::AllocateAssetHandle

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 106 · function

```
FSSAMAssetHandle FSimpleStreamableAssetManager::AllocateAssetHandle()
```

AST · строки 106–110

```
108 Вызывает check(IsEnabled())
109 Возвращает AssetHandleTable.Allocate()
```

<a id="sym-1354836"></a>

## FSimpleStreamableAssetManager::GetAssetRegistrationIndex

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 112 · function

```
int32 FSimpleStreamableAssetManager::GetAssetRegistrationIndex(FSSAMAssetHandle Handle)
```

Возвращает результат AssetHandleTable.GetIndex с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает AssetHandleTable.GetIndex(Handle)
```

<a id="sym-1354837"></a>

## FSimpleStreamableAssetManager::SetAssetRegistrationIndex

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 117 · function

```
void FSimpleStreamableAssetManager::SetAssetRegistrationIndex(FSSAMAssetHandle Handle,int32 NewIndex)
```

AST · строки 117–121

```
119 Вызывает check(IsEnabled())
120 Вызывает AssetHandleTable.SetIndex(Handle, NewIndex)
```

<a id="sym-1354838"></a>

## FSimpleStreamableAssetManager::ReleaseAssetHandle

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 123 · function

```
int32 FSimpleStreamableAssetManager::ReleaseAssetHandle(FSSAMAssetHandle Handle)
```

Возвращает результат AssetHandleTable.Release с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает AssetHandleTable.Release(Handle)
```

<a id="sym-1354839"></a>

## FSimpleStreamableAssetManager::IsAssetRegistered

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 128 · function

```
bool FSimpleStreamableAssetManager::IsAssetRegistered(FSSAMAssetHandle Handle)
```

AST · строки 128–135

```
130 Если (!IsEnabled())
132   Возвращает false
134 Возвращает AssetHandleTable.GetIndex(Handle) != INDEX_NONE
```

<a id="sym-1354840"></a>

## FSimpleStreamableAssetManager::Process

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 137 · function

```
void FSimpleStreamableAssetManager::Process()
```

AST · строки 137–145

```
139 Если (IsEnabled())
141   Вызывает check(Instance != nullptr)
142   Объявляет — FScopedLock ScopedLock(GetCriticalSection(), IsEnabled());
143   Вызывает Instance->UpdateTask_Async()
```

<a id="sym-1354841"></a>

## FSimpleStreamableAssetManager::ProcessFallbackRegistrations_GameThread

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 147 · function

```
void FSimpleStreamableAssetManager::ProcessFallbackRegistrations_GameThread()
```

AST · строки 147–201

```
149 Если (IsEnabled())
151   Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_ProcessFallbackRegistrations, FColor::Silver)
160   Вызывает check(IsInGameThread())
161   Вызывает check(Instance != nullptr)
167   Объявляет — TArray<FFallbackEntry> FallbackEntries;
168   Вызывает Instance->FallbackComponentRegistration.ExtractAll(FallbackEntries)
170   Объявляет — FStreamingTextureLevelContext LevelContext(GetCurrentMaterialQualityLevelChecked());
171   Вызывает LevelContext.SetForceNoUseBuiltData(true)
173   Перебор — for (const FFallbackEntry& Entry : FallbackEntries)
175     Объявляет — UPrimitiveComponent* Component = Entry.Component.Get();
176     Если (!Component)
179       Переходит к следующей итерации — continue;
186     Если (Component->GetSSAMPrimitiveHandle() != Entry.Handle)
188       Переходит к следующей итерации — continue;
190     Объявляет — TArray<FStreamingRenderAssetPrimitiveInfo> Assets = LevelContext.GetStreamingRenderAssetInfoWithNULLRemoval(Component->GetPrimitiveComponentInterface());
191     Если (Assets.IsEmpty())
196       Переходит к следующей итерации — continue;
198     Вызывает PushRegisterRecord(FRegister(Component, Assets))
```

<a id="sym-1354842"></a>

## FSimpleStreamableAssetManager::EnqueueOrReleaseCapturedHandle

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 203 · function

```
void FSimpleStreamableAssetManager::EnqueueOrReleaseCapturedHandle(FSSAMAssetHandle CapturedHandle,UStreamableRenderAsset * DebugAsset)
```

AST с фрагментами · строки 203–224

```
205 Если (!CapturedHandle.IsValid())
207   Завершает вызов без значения
210 Если (Instance == nullptr)
214   Вызывает ReleaseAssetHandle(CapturedHandle)
215   Завершает вызов без значения
218 Вызывает Instance->RemovedAssetsRecords.Push(FRemovedAssetRecord{ .AssetHandle = CapturedHandle #if SIMPLE_STREAMABLE_ASSET_MANAGER_ALLOW_DEBUG_POINTER , .DebugStreamableRenderAsset = reinterpret_cast<UPTRINT>(DebugAsset) #endif })
```

<a id="sym-1354843"></a>

## FSimpleStreamableAssetManager::UnregisterAsset

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 226 · function

```
void FSimpleStreamableAssetManager::UnregisterAsset(UStreamableRenderAsset * InAsset)
```

AST · строки 226–262

```
228 Если (!IsEnabled())
230   Завершает вызов без значения
233 Вызывает check(IsInGameThread())
235 Если (Instance == nullptr)
241   Объявляет — const FSSAMAssetHandle Captured = InAsset->SSAMAssetHandle.Exchange(FSSAMAssetHandle{});
242   Вызывает ReleaseAssetHandle(Captured)
243   Завершает вызов без значения
251 Объявляет — const FSSAMAssetHandle NewHandle = AllocateAssetHandle();
252 Объявляет — const FSSAMAssetHandle CapturedHandle = InAsset->SSAMAssetHandle.Exchange(NewHandle);
254 Если (!CapturedHandle.IsValid())
257   Вызывает ReleaseAssetHandle(NewHandle)
258   Завершает вызов без значения
261 Вызывает EnqueueOrReleaseCapturedHandle(CapturedHandle, InAsset)
```

<a id="sym-1354844"></a>

## FSimpleStreamableAssetManager::QueueRegisteredAssetHandleRelease

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 264 · function

```
void FSimpleStreamableAssetManager::QueueRegisteredAssetHandleRelease(FSSAMAssetHandle Handle)
```

AST · строки 264–276

```
266 Если (!IsEnabled())
268   Завершает вызов без значения
271 Вызывает check(IsInGameThread())
275 Вызывает EnqueueOrReleaseCapturedHandle(Handle, nullptr)
```

<a id="sym-1354845"></a>

## FSimpleStreamableAssetManager::GetAllocatedSize

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 278 · function

```
uint32 FSimpleStreamableAssetManager::GetAllocatedSize()
```

AST · строки 278–288

```
280 Объявляет — constexpr uint32 StaticSize = sizeof(Instance) + sizeof(GUseSimpleStreamableAssetManager) + sizeof(CVarUseSimpleStreamableAssetManager);
281 Если (IsEnabled())
283   Вызывает check(Instance != nullptr)
284   Объявляет — FScopedLock SimpleScopedLock(GetCriticalSection(), IsEnabled());
285   Возвращает StaticSize + Instance->GetAllocatedSize_Impl()
287 Возвращает StaticSize
```

<a id="sym-1354846"></a>

## FSimpleStreamableAssetManager::GetAssetReferenceBounds

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 290 · function

```
void FSimpleStreamableAssetManager::GetAssetReferenceBounds(const UStreamableRenderAsset * Asset,TArray<FBox> & AssetBoxes)
```

AST · строки 290–295

```
292 Вызывает check(Instance != nullptr)
293 Объявляет — FScopedLock SimpleScopedLock(GetCriticalSection(), IsEnabled());
294 Вызывает Instance->GetAssetReferenceBounds_Impl(Asset, AssetBoxes)
```

<a id="sym-1354847"></a>

## FSimpleStreamableAssetManager::GetStreamingScaleFactor

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 297 · function

```
float FSimpleStreamableAssetManager::GetStreamingScaleFactor(const FPrimitiveSceneProxy * InPrimitiveSceneProxy,const FMatrix & LocalToWorld)
```

AST · строки 297–300

```
299 Возвращает InPrimitiveSceneProxy->CanApplyStreamableRenderAssetScaleFactor() ? LocalToWorld.GetMaximumAxisScale() : 1.f
```

<a id="sym-1354848"></a>

## FSimpleStreamableAssetManager::UpdateBoundSizes

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 302 · function

```
void FSimpleStreamableAssetManager::UpdateBoundSizes(const TArray<FStreamingViewInfo> & ViewInfos,const TArray<FStreamingViewInfoExtra,TInlineAllocator<4>> & ViewInfoExtras,float LastUpdateTime,const FRenderAssetStreamingSettings & Settings)
```

AST · строки 302–310

```
308 Вызывает check(Instance != nullptr)
309 Вызывает Instance->UpdateBoundSizes_Impl(ViewInfos, ViewInfoExtras, LastUpdateTime, Settings)
```

<a id="sym-1354849"></a>

## FSimpleStreamableAssetManager::GetRenderAssetScreenSize

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 312 · function

```
void FSimpleStreamableAssetManager::GetRenderAssetScreenSize(EStreamableRenderAssetType AssetType,FSSAMAssetHandle Handle,float & MaxSize,float & MaxSize_VisibleOnly,int32 & MaxNumForcedLODs,const float MaxAssetSize,const int32 MaxAllowedMip,const TCHAR * LogPrefix)
```

AST · строки 312–329

```
322 Вызывает check(Instance != nullptr)
323 Объявляет — const int32 AssetIndex = GetAssetRegistrationIndex(Handle);
324 Если (AssetIndex == INDEX_NONE)
326   Завершает вызов без значения
328 Вызывает Instance->GetRenderAssetScreenSize_Impl(AssetType, AssetIndex, MaxSize, MaxSize_VisibleOnly, MaxNumForcedLODs, MaxAssetSize, MaxAllowedMip, LogPrefix)
```

<a id="sym-1354850"></a>

## FSimpleStreamableAssetManager::GetDistanceAndRange

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 331 · function

```
void FSimpleStreamableAssetManager::GetDistanceAndRange(const FUpdate & Record,float & MinDistanceSq,float & MinRangeSq,float & MaxRangeSq)
```

AST · строки 331–340

```
334 Записывает в MinDistanceSq значение FMath::Max<float>(0.0f, Record.MinDistance - Record.ObjectBounds.SphereRadius)
335 Обновляет MinDistanceSq операцией *= с MinDistanceSq
336 Записывает в MinRangeSq значение FMath::Max<float>(0, Record.MinDistance)
337 Обновляет MinRangeSq операцией *= с MinRangeSq
338 Записывает в MaxRangeSq значение FMath::Max<float>(0, Record.MaxDistance)
339 Обновляет MaxRangeSq операцией *= с MaxRangeSq
```

<a id="sym-1354851"></a>

## FSimpleStreamableAssetManager::FRegister::FRegister

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 356 · function

```
FSimpleStreamableAssetManager::FRegister::FRegister(const FPrimitiveSceneProxy * InPrimitive,const FMatrix & InRenderMatrix,const FBoxSphereBounds & InBounds)
```

Границы Ctags · строки 356–394

```
366 Объявляет — TArray<FStreamingRenderAssetPrimitiveInfo> Assets;
368 Вызывает InPrimitive->GetStreamableRenderAssetInfo(InBounds, Assets)
370 Если (Assets.Num() > 0)
373   Вызывает RegisteredAssets.Reserve(Assets.Num())
374   Перебор — for (FStreamingRenderAssetPrimitiveInfo& Info : Assets)
376     Если (Info.RenderAsset && Info.RenderAsset->IsStreamable())
378       Ветка препроцессора — #if DO_CHECK
379         Вызывает ensure(Info.TexelFactor >= 0.f || Info.RenderAsset->IsA<UStaticMesh>() || Info.RenderAsset->IsA<USkeletalMesh>() || (Info.RenderAsset->IsA<UTexture>() && Info.RenderAsset->GetLODGroupForStreaming() == TEXTUREGROUP_Terrain_Heightmap))
385       Если (bForceMipStreaming || Info.CanBeStreamedByDistance(true) || Info.TexelFactor < 0.f)
387         Вызывает RegisteredAssets.Add(FRegisteredAsset{ .AssetHandle = Info.RenderAsset->GetSSAMAssetHandle(), .AssetPrimitiveInfo = MoveTemp(Info)})
```

<a id="sym-1354852"></a>

## FSimpleStreamableAssetManager::FRegister::FRegister

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 396 · function

```
FSimpleStreamableAssetManager::FRegister::FRegister(const UPrimitiveComponent * InPrimitive,const TArray<FStreamingRenderAssetPrimitiveInfo> & Assets)
```

Границы Ctags · строки 396–430

```
406 Если (Assets.Num() > 0)
409   Вызывает RegisteredAssets.Reserve(Assets.Num())
410   Перебор — for (const FStreamingRenderAssetPrimitiveInfo& Info : Assets)
412     Если (Info.RenderAsset && Info.RenderAsset->IsStreamable())
414       Ветка препроцессора — #if DO_CHECK
415         Вызывает ensure(Info.TexelFactor >= 0.f || Info.RenderAsset->IsA<UStaticMesh>() || Info.RenderAsset->IsA<USkeletalMesh>() || (Info.RenderAsset->IsA<UTexture>() && Info.RenderAsset->GetLODGroupForStreaming() == TEXTUREGROUP_Terrain_Heightmap))
421       Если (bForceMipStreaming || Info.CanBeStreamedByDistance(true) || Info.TexelFactor < 0.f)
423         Вызывает RegisteredAssets.Add(FRegisteredAsset{ .AssetHandle = Info.RenderAsset->GetSSAMAssetHandle(), .AssetPrimitiveInfo = Info})
```

<a id="sym-1354853"></a>

## FSimpleStreamableAssetManager::Register

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 432 · function

```
void FSimpleStreamableAssetManager::Register(IPrimitiveComponent * ComponentInterface,FPrimitiveSceneProxy * SceneProxy,const FMatrix & RenderMatrix,const FBoxSphereBounds & WorldBounds)
```

AST · строки 432–487

```
434 Если (!IsEnabled())
436   Завершает вызов без значения
439 Вызывает check(SceneProxy)
440 Объявляет — UPrimitiveComponent* PrimitiveComponent = ComponentInterface ? ComponentInterface->GetUObject<UPrimitiveComponent>() : nullptr;
448 Вызывает check(!PrimitiveComponent || IsInGameThread() || IsInParallelGameThread())
449 Объявляет — const bool bGatheringSupported = SceneProxy->IsSupportingStreamableRenderAssetsGathering();
457 Если (!bGatheringSupported && !PrimitiveComponent)
459   Объявляет — static bool bLoggedOnce = false;
460   Вызывает UE_CLOGF(!bLoggedOnce, LogSimpleStreamableAssetManager, Warning, "proxy %ls (resource %ls) (interface %ls) is not registerable (no UPrimitiveComponent and does not implement GetStreamableRenderAssetInfo). Asset streaming for this proxy type will not be driven by FSimpleStreamableAssetManager or legacy streaming. Further warnings suppressed.", *SceneProxy->GetOwnerName().ToString(), *SceneProxy->GetResourceName().ToString(), ComponentInterface ? *ComponentInterface->GetFullName() : TEXT("nullptr"))
461   Записывает в bLoggedOnce значение true
462   Завершает вызов без значения
465 Объявляет — const FSSAMPrimitiveHandle NewPrimitiveHandle = Instance->AllocatePrimitiveHandle();
466 Вызывает AssignPrimitiveHandle(SceneProxy, PrimitiveComponent, NewPrimitiveHandle)
468 Если (bGatheringSupported)
477   Объявляет — FGCScopeGuard GCLock;
478   Вызывает PushRegisterRecord(FRegister(SceneProxy, RenderMatrix, WorldBounds))
480 Иначе
484   Вызывает check(PrimitiveComponent)
485   Вызывает Instance->FallbackComponentRegistration.Push(FFallbackEntry{TWeakObjectPtr<UPrimitiveComponent>{PrimitiveComponent}, NewPrimitiveHandle })
```

<a id="sym-1354854"></a>

## FSimpleStreamableAssetManager::Unregister

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 489 · function

```
void FSimpleStreamableAssetManager::Unregister(IPrimitiveComponent * ComponentInterface,FPrimitiveSceneProxy * SceneProxy)
```

AST · строки 489–516

```
491 Если (!IsEnabled())
493   Завершает вызов без значения
497 Если (!Instance)
499   Завершает вызов без значения
501 Вызывает check(SceneProxy)
503 Объявляет — UPrimitiveComponent* PrimitiveComponent = ComponentInterface ? ComponentInterface->GetUObject<UPrimitiveComponent>() : nullptr;
505 Вызывает check(!PrimitiveComponent || IsInGameThread() || IsInParallelGameThread())
508 Если (!SceneProxy->GetSSAMPrimitiveHandle().IsValid())
510   Завершает вызов без значения
515 Вызывает PushUnregisterRecord(FUnregister{ ClearPrimitiveHandle(SceneProxy, PrimitiveComponent), SceneProxy })
```

<a id="sym-1354855"></a>

## FSimpleStreamableAssetManager::RecoverMissedUnregister

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 518 · function

```
void FSimpleStreamableAssetManager::RecoverMissedUnregister(FSSAMPrimitiveHandle Handle)
```

AST · строки 518–534

```
520 Если (!IsEnabled() || !Handle.IsValid())
522   Завершает вызов без значения
527 Если (!Instance || !Instance->IsPrimitiveHandleLive(Handle))
529   Завершает вызов без значения
533 Вызывает PushUnregisterRecord(FUnregister{ Handle, nullptr })
```

<a id="sym-1354856"></a>

## FSimpleStreamableAssetManager::AssignPrimitiveHandle

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 536 · function

```
void FSimpleStreamableAssetManager::AssignPrimitiveHandle(FPrimitiveSceneProxy * Proxy,UPrimitiveComponent * Component,FSSAMPrimitiveHandle PrimitiveHandle)
```

AST · строки 536–568

```
548 Объявляет — const FSSAMPrimitiveHandle PriorProxyHandle = Proxy->SSAMPrimitiveHandle.Exchange(PrimitiveHandle);
549 Если (Component)
551   Объявляет — const FSSAMPrimitiveHandle PriorComponentHandle = Component->SSAMPrimitiveHandle.Exchange(PrimitiveHandle);
554   Вызывает check(!PriorComponentHandle.IsValid() || PriorComponentHandle == PriorProxyHandle)
562 Если (PriorProxyHandle.IsValid() && !PriorProxyHandle.IsStale())
564   Вызывает TRACE_COUNTER_INCREMENT(SelfHealedRegistrations)
565   Вызывает UE_LOGF(LogSimpleStreamableAssetManager, Error, "FSimpleStreamableAssetManager::AssignPrimitiveHandle: proxy '%ls' already has a live SSAMPrimitiveHandle. A Register was issued without a prior Unregister -- self-healing the previous registration.", *Proxy->GetOwnerName().ToString())
566   Вызывает PushUnregisterRecord(FUnregister{ PriorProxyHandle, Proxy })
```

<a id="sym-1354857"></a>

## FSimpleStreamableAssetManager::ClearPrimitiveHandle

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 570 · function

```
FSSAMPrimitiveHandle FSimpleStreamableAssetManager::ClearPrimitiveHandle(FPrimitiveSceneProxy * Proxy,UPrimitiveComponent * Component)
```

AST · строки 570–583

```
574 Объявляет — const FSSAMPrimitiveHandle OldProxyHandle = Proxy->SSAMPrimitiveHandle.Exchange(FSSAMPrimitiveHandle{});
575 Если (Component)
577   Объявляет — const FSSAMPrimitiveHandle OldComponentHandle = Component->SSAMPrimitiveHandle.Exchange(FSSAMPrimitiveHandle{});
580   Вызывает check(!OldComponentHandle.IsValid() || OldComponentHandle == OldProxyHandle)
582 Возвращает OldProxyHandle
```

<a id="sym-1354858"></a>

## FSimpleStreamableAssetManager::PushRegisterRecord

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 585 · function

```
void FSimpleStreamableAssetManager::PushRegisterRecord(FRegister && Record)
```

AST · строки 585–589

```
587 Вызывает check(Instance != nullptr)
588 Вызывает Instance->RegisterRecords.Push(MoveTemp(Record))
```

<a id="sym-1354859"></a>

## FSimpleStreamableAssetManager::PushUnregisterRecord

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 591 · function

```
void FSimpleStreamableAssetManager::PushUnregisterRecord(FUnregister && Record)
```

AST · строки 591–595

```
593 Вызывает check(Instance != nullptr)
594 Вызывает Instance->UnregisterRecords.Push(MoveTemp(Record))
```

<a id="sym-1354860"></a>

## FSimpleStreamableAssetManager::PushUpdateRecord

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 597 · function

```
void FSimpleStreamableAssetManager::PushUpdateRecord(FUpdate && Record)
```

AST · строки 597–601

```
599 Вызывает check(Instance != nullptr)
600 Вызывает Instance->UpdateRecords.Push(MoveTemp(Record))
```

<a id="sym-1354861"></a>

## FSimpleStreamableAssetManager::PushUpdateLastRenderTimeRecord

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 603 · function

```
void FSimpleStreamableAssetManager::PushUpdateLastRenderTimeRecord(FUpdateLastRenderTime && Record)
```

AST · строки 603–607

```
605 Вызывает check(Instance != nullptr)
606 Вызывает Instance->UpdateLastRenderTimeRecords.Push(MoveTemp(Record))
```

<a id="sym-1354862"></a>

## FSimpleStreamableAssetManager::UpdateStreamingState

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 609 · function

```
void FSimpleStreamableAssetManager::UpdateStreamingState(const FPrimitiveSceneProxy * Proxy,const FMatrix & LocalToWorld,const FBoxSphereBounds & WorldBounds)
```

AST · строки 609–624

```
611 Если (!IsEnabled() || !Proxy->GetSSAMPrimitiveHandle().IsValid())
613   Завершает вызов без значения
615 Вызывает PushUpdateRecord(FUpdate{ Proxy, WorldBounds, GetStreamingScaleFactor(Proxy, LocalToWorld), Proxy->GetMinDrawDistance(), Proxy->GetMaxDrawDistance(), Proxy->GetPrimitiveSceneInfo()->GetSceneData()->GetLastRenderTimeOnScreen(), Proxy->IsForceMipStreaming() })
```

<a id="sym-1354863"></a>

## FSimpleStreamableAssetManager::UpdateLastRenderTime

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 626 · function

```
void FSimpleStreamableAssetManager::UpdateLastRenderTime(const FPrimitiveSceneProxy * Proxy,float CurrentWorldTime)
```

AST · строки 626–633

```
628 Если (!IsEnabled() || !ShouldConsiderVisibility() || !Proxy->GetSSAMPrimitiveHandle().IsValid())
630   Завершает вызов без значения
632 Вызывает PushUpdateLastRenderTimeRecord(FUpdateLastRenderTime{ Proxy, CurrentWorldTime })
```

<a id="sym-1354864"></a>

## FSimpleStreamableAssetManager::GetAssetReferenceBounds_Impl

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 635 · function

```
void FSimpleStreamableAssetManager::GetAssetReferenceBounds_Impl(const UStreamableRenderAsset * Asset,TArray<FBox> & AssetBoxes) const
```

AST · строки 635–660

```
637 Объявляет — const FSSAMAssetHandle AssetHandle = Asset->GetSSAMAssetHandle();
638 Если (!AssetHandle.IsValid())
640   Завершает вызов без значения
642 Объявляет — const int32 AssetIndex = GetAssetRegistrationIndex(AssetHandle);
644 Если (AssetIndex != INDEX_NONE)
646   Объявляет — const TSimpleSparseArray<FAssetBoundElement>& AssetElements = AssetIndexToBounds4Index[AssetIndex];
648   Вызывает AssetBoxes.Reserve(AssetElements.Num())
650   Перебор — for (const FAssetBoundElement& Element : AssetElements.GetSparseView())
652     Объявляет — const int32 ObjectRegistrationIndex = Element.ObjectRegistrationIndex;
653     Если (ObjectRegistrationIndex != INDEX_NONE)
655       Объявляет — const FBoxSphereBounds Bounds = GetBounds(ObjectRegistrationIndex);
656       Вызывает AssetBoxes.Add(Bounds.GetBox())
```

<a id="sym-1354865"></a>

## FSimpleStreamableAssetManager::GetAllocatedSize_Impl

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 662 · function

```
uint32 FSimpleStreamableAssetManager::GetAllocatedSize_Impl() const
```

AST · строки 662–703

```
664 Объявляет — uint32 AllocatedSize = sizeof(FSimpleStreamableAssetManager);
666 Обновляет AllocatedSize операцией += с ObjectUsedIndices.GetAllocatedSize()
667 Перебор — for (const TArray<FAssetRecord>& Assets : ObjectRegistrationIndexToAssetProperty)
669   Обновляет AllocatedSize операцией += с Assets.GetAllocatedSize()
672 Обновляет AllocatedSize операцией += с ObjectBounds4.GetAllocatedSize()
674 Обновляет AllocatedSize операцией += с AssetUsedIndices.GetAllocatedSize()
676 Перебор — for (const TSimpleSparseArray<FAssetBoundElement>& AssetBoundElements : AssetIndexToBounds4Index)
678   Обновляет AllocatedSize операцией += с AssetBoundElements.GetAllocatedSize()
680 Обновляет AllocatedSize операцией += с AssetIndexToHandle.GetAllocatedSize()
682 Обновляет AllocatedSize операцией += с BoundsViewInfos.GetAllocatedSize()
685 Обновляет AllocatedSize операцией += с Pending_UpdateRecords.GetAllocatedSize()
686 Обновляет AllocatedSize операцией += с Pending_UpdateLastRenderTimeRecords.GetAllocatedSize()
687 Обновляет AllocatedSize операцией += с Pending_RegisterRecords.GetAllocatedSize()
688 Обновляет AllocatedSize операцией += с Pending_UnregisterRecords.GetAllocatedSize()
689 Обновляет AllocatedSize операцией += с Pending_RemovedAssetRecords.GetAllocatedSize()
692 Обновляет AllocatedSize операцией += с FallbackComponentRegistration.GetAllocatedSize()
693 Обновляет AllocatedSize операцией += с RemovedAssetsRecords.GetAllocatedSize()
694 Обновляет AllocatedSize операцией += с RegisterRecords.GetAllocatedSize()
695 Обновляет AllocatedSize операцией += с UnregisterRecords.GetAllocatedSize()
696 Обновляет AllocatedSize операцией += с UpdateRecords.GetAllocatedSize()
697 Обновляет AllocatedSize операцией += с UpdateLastRenderTimeRecords.GetAllocatedSize()
699 Обновляет AllocatedSize операцией += с AssetHandleTable.GetAllocatedSize()
700 Обновляет AllocatedSize операцией += с PrimitiveHandleTable.GetAllocatedSize()
702 Возвращает AllocatedSize
```

<a id="sym-1354866"></a>

## FSimpleStreamableAssetManager::UpdateTask_Async

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 705 · function

```
void FSimpleStreamableAssetManager::UpdateTask_Async()
```

AST · строки 705–857

```
707 Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_UpdateTask_Async, FColor::Silver)
709 Объявляет — const int32 LastRegisteredObjectCount = RegisteredObjectCount;
710 Объявляет — const int32 LastRegisteredAssetsCount = UsedAssetIndices;
712 Вызывает check(Pending_UpdateRecords.IsEmpty())
713 Вызывает check(Pending_UpdateLastRenderTimeRecords.IsEmpty())
714 Вызывает check(Pending_RegisterRecords.IsEmpty())
715 Вызывает check(Pending_UnregisterRecords.IsEmpty())
716 Вызывает check(Pending_RemovedAssetRecords.IsEmpty())
721 Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_MoveData, FColor::Silver)
722 Вызывает UpdateRecords.ExtractAll(Pending_UpdateRecords)
723 Вызывает UpdateLastRenderTimeRecords.ExtractAll(Pending_UpdateLastRenderTimeRecords)
724 Вызывает RegisterRecords.ExtractAll(Pending_RegisterRecords)
725 Вызывает UnregisterRecords.ExtractAll(Pending_UnregisterRecords)
726 Вызывает RemovedAssetsRecords.ExtractAll(Pending_RemovedAssetRecords)
731 Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_AssignObjectIndex, FColor::Silver)
735 Цикл — for (int32 RecordIndex = Pending_RegisterRecords.Num() - 1; RecordIndex >= 0; --RecordIndex)
737   Объявляет — const FRegister& Record = Pending_RegisterRecords[RecordIndex];
738   Объявляет — const int32 CurrentIndex = GetPrimitiveRegistrationIndex(Record.PrimitiveHandle);
741   Объявляет — const bool bLive = IsPrimitiveHandleLive(Record.PrimitiveHandle);
742   Если (Record.RegisteredAssets.Num() == 0 || !bLive || CurrentIndex != INDEX_NONE)
744     Вызывает Pending_RegisterRecords.RemoveAtSwap(RecordIndex, EAllowShrinking::No)
748 Объявляет — const int32 NeedToReserve = RegisteredObjectCount + Pending_RegisterRecords.Num() - MaxObjects;
749 Если (NeedToReserve > 0)
751   Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_Resize, FColor::Silver)
752   Вызывает ObjectUsedIndices.Add(false, NeedToReserve)
753   Вызывает ObjectRegistrationIndexToAssetProperty.AddZeroed(NeedToReserve)
754   Обновляет MaxObjects операцией += с NeedToReserve
757   Объявляет — const int32 MaxObject4BoundsNeeded = MaxObjects / 4 + int32(MaxObjects % 4 != 0);
758   Объявляет — const int32 Object4BoundsNeedToReserve = MaxObject4BoundsNeeded - ObjectBounds4.Num();
759   Если (Object4BoundsNeedToReserve > 0)
761     Вызывает ObjectBounds4.AddDefaulted(Object4BoundsNeedToReserve)
765 Перебор — for (const FRegister& Record : Pending_RegisterRecords)
768   Объявляет — const int32 ObjectIndex = ObjectUsedIndices.FindAndSetFirstZeroBit(FreeObjectIndexHint);
769   Вызывает check(ObjectIndex != INDEX_NONE)
770   Записывает в FreeObjectIndexHint значение ObjectIndex + 1
771   Операция — ++RegisteredObjectCount
772   Вызывает SetPrimitiveRegistrationIndex(Record.PrimitiveHandle, ObjectIndex)
777 Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_Process, FColor::Silver)
780 Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_Unregister, FColor::Silver)
781 Перебор — for (FUnregister& Record : Pending_UnregisterRecords)
783   Вызывает UnregisterRecord(Record)
788 Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_Register, FColor::Silver)
789 Перебор — for (FRegister& Record : Pending_RegisterRecords)
791   Вызывает RegisterRecord(Record)
796 Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_Update, FColor::Silver)
797 Перебор — for (FUpdate& Record : Pending_UpdateRecords)
799   Вызывает UpdateRecord(Record)
804 Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_UpdateLastRenderTime, FColor::Silver)
805 Перебор — for (FUpdateLastRenderTime& Record : Pending_UpdateLastRenderTimeRecords)
807   Вызывает UpdateRecord(Record)
812 Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_RemoveAssets, FColor::Silver)
813 Перебор — for (FRemovedAssetRecord& Record : Pending_RemovedAssetRecords)
818   Объявляет — const int32 AssetIndex = ReleaseAssetHandle(Record.AssetHandle);
819   Если (AssetIndex != INDEX_NONE)
821     Записывает в AssetUsedIndices[AssetIndex] значение false
822     Операция — --UsedAssetIndices
823     Записывает в FreeAssetIndexHint значение FMath::Min(FreeAssetIndexHint, AssetIndex)
824     Вызывает AssetIndexToBounds4Index[AssetIndex].Empty()
825     Вызывает AssetIndexToHandle[AssetIndex].Reset()
831 Если (LastRegisteredObjectCount != RegisteredObjectCount)
833   Вызывает TRACE_COUNTER_SET(RegisteredObjects, RegisteredObjectCount)
836 Если (LastRegisteredAssetsCount != UsedAssetIndices)
838   Вызывает TRACE_COUNTER_SET(RegisteredAssets, UsedAssetIndices)
841 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
842   Объявляет — const int32 Removed = Pending_UnregisterRecords.Num();
843   Вызывает TRACE_COUNTER_SET(RemovedObjects, Removed)
845   Объявляет — const int32 Added = Pending_RegisterRecords.Num();
846   Вызывает TRACE_COUNTER_SET(AddedObjects, Added)
848   Объявляет — const int32 Updates = Pending_UpdateRecords.Num();
849   Вызывает TRACE_COUNTER_SET(UpdatedObjects, Updates)
852 Вызывает Pending_UpdateRecords.Reset()
853 Вызывает Pending_UpdateLastRenderTimeRecords.Reset()
854 Вызывает Pending_RegisterRecords.Reset()
855 Вызывает Pending_UnregisterRecords.Reset()
856 Вызывает Pending_RemovedAssetRecords.Reset()
```

<a id="sym-1354867"></a>

## FSimpleStreamableAssetManager::RegisterRecord

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 859 · function

```
void FSimpleStreamableAssetManager::RegisterRecord(FRegister & Record)
```

AST · строки 859–925

```
861 Объявляет — const int32 ObjectIndex = GetPrimitiveRegistrationIndex(Record.PrimitiveHandle);
864 Если (ObjectIndex == INDEX_NONE)
866   Завершает вызов без значения
869 Объявляет — TArray<FRegisteredAsset>& RegisteredAssets = Record.RegisteredAssets;
870 Объявляет — int32 AssetCount = RegisteredAssets.Num();
872 Если (GSimpleStreamableAssetManagerEnsureAssetUniqueOnRegistration && AssetCount > 0)
876   Вызывает RegisteredAssets.Sort([](const FRegisteredAsset& Lhs, const FRegisteredAsset& Rhs) { const FStreamingRenderAssetPrimitiveInfo& LhsInfo = Lhs.AssetPrimitiveInfo; const FStreamingRenderAssetPrimitiveInfo& RhsInfo = Rhs.AssetPrimitiveInfo; if (LhsInfo.RenderAsset == RhsInfo.RenderAsset) { return LhsInfo.TexelFactor > RhsInfo.TexelFactor; } return LhsInfo.RenderAsset < RhsInfo.RenderAsset; })
888   Объявляет — int32 ProcessedIndex = 0;
889   Объявляет — int32 EmplaceIndex = 1;
891   Цикл — for (int32 Index = 1; Index < RegisteredAssets.Num(); Index++)
893     Объявляет — const FStreamingRenderAssetPrimitiveInfo& CurInfo = RegisteredAssets[Index].AssetPrimitiveInfo;
894     Объявляет — FStreamingRenderAssetPrimitiveInfo& ProcessedInfo = RegisteredAssets[ProcessedIndex].AssetPrimitiveInfo;
897     Если (ProcessedInfo.RenderAsset != CurInfo.RenderAsset)
899       Если (EmplaceIndex != Index)
901         Записывает в RegisteredAssets[EmplaceIndex] значение MoveTemp(RegisteredAssets[Index])
903       Операция — ++ProcessedIndex
904       Операция — ++EmplaceIndex
907     Иначе
907       Если (ProcessedInfo.TexelFactor < 0 && ProcessedInfo.RenderAsset == CurInfo.RenderAsset)
909         Записывает в ProcessedInfo.TexelFactor значение FMath::Min(ProcessedInfo.TexelFactor, CurInfo.TexelFactor)
913   Записывает в AssetCount значение EmplaceIndex
916 Если (AssetCount > 0)
918   Объявляет — float MinDistanceSq = 0, MinRangeSq = 0, MaxRangeSq = FLT_MAX;
919   Вызывает GetDistanceAndRange(Record, MinDistanceSq, MinRangeSq, MaxRangeSq)
920   Вызывает SetBounds(ObjectIndex, Record.ObjectBounds, PackedRelativeBox_Identity, Record.StreamingScaleFactor, Record.LastRenderedTime, Record.ObjectBounds.Origin, MinDistanceSq, MinRangeSq, MaxRangeSq)
922   Объявляет — const bool bForceLOD = Record.bForceMipStreaming;
923   Вызывает AddRenderAssetElements(TArrayView<FRegisteredAsset>(RegisteredAssets.GetData(), AssetCount), ObjectIndex, bForceLOD)
```

<a id="sym-1354868"></a>

## FSimpleStreamableAssetManager::RegisterRecord::__anon090246360102

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 877 · function

```
FSimpleStreamableAssetManager::RegisterRecord::__anon090246360102(const FRegisteredAsset& Lhs, const FRegisteredAsset& Rhs)
```

Лямбда AST · строки 877–886

```
876 Захват лямбды — []
878 Объявляет — const FStreamingRenderAssetPrimitiveInfo& LhsInfo = Lhs.AssetPrimitiveInfo;
879 Объявляет — const FStreamingRenderAssetPrimitiveInfo& RhsInfo = Rhs.AssetPrimitiveInfo;
881 Если (LhsInfo.RenderAsset == RhsInfo.RenderAsset)
883   Возвращает LhsInfo.TexelFactor > RhsInfo.TexelFactor
885 Возвращает LhsInfo.RenderAsset < RhsInfo.RenderAsset
```

<a id="sym-1354869"></a>

## FSimpleStreamableAssetManager::UpdateRecord

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 927 · function

```
void FSimpleStreamableAssetManager::UpdateRecord(FUpdate & Record)
```

AST · строки 927–936

```
929 Объявляет — const int32 ObjectIndex = GetPrimitiveRegistrationIndex(Record.PrimitiveHandle);
930 Если (ObjectIndex != INDEX_NONE)
932   Объявляет — float MinDistanceSq = 0, MinRangeSq = 0, MaxRangeSq = FLT_MAX;
933   Вызывает GetDistanceAndRange(Record, MinDistanceSq, MinRangeSq, MaxRangeSq)
934   Вызывает SetBounds(ObjectIndex, Record.ObjectBounds, PackedRelativeBox_Identity, Record.StreamingScaleFactor, Record.LastRenderedTime, Record.ObjectBounds.Origin, MinDistanceSq, MinRangeSq, MaxRangeSq)
```

<a id="sym-1354870"></a>

## FSimpleStreamableAssetManager::UpdateRecord

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 938 · function

```
void FSimpleStreamableAssetManager::UpdateRecord(FUpdateLastRenderTime & Record)
```

AST · строки 938–945

```
940 Объявляет — const int32 ObjectIndex = GetPrimitiveRegistrationIndex(Record.PrimitiveHandle);
941 Если (ObjectIndex != INDEX_NONE)
943   Вызывает TrySetLastRenderTime(ObjectIndex, Record.LastRenderedTime)
```

<a id="sym-1354871"></a>

## FSimpleStreamableAssetManager::UnregisterRecord

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 947 · function

```
void FSimpleStreamableAssetManager::UnregisterRecord(FUnregister & Record)
```

AST · строки 947–956

```
951 Объявляет — const int32 ObjectIndex = ReleasePrimitiveHandle(Record.PrimitiveHandle);
952 Если (ObjectIndex != INDEX_NONE)
954   Вызывает RemoveRenderAssetElements(ObjectIndex)
```

<a id="sym-1354872"></a>

## FSimpleStreamableAssetManager::TrySetLastRenderTime

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 958 · function

```
void FSimpleStreamableAssetManager::TrySetLastRenderTime(int32 BoundsIndex,float LastRenderedTime)
```

AST · строки 958–965

```
960 Объявляет — const int32 ObjectBounds4Index = BoundsIndex / 4;
961 Если (ObjectBounds4.IsValidIndex(ObjectBounds4Index))
963   Вызывает ObjectBounds4[ObjectBounds4Index].UpdateLastRenderTime(BoundsIndex % 4, LastRenderedTime)
```

<a id="sym-1354873"></a>

## FSimpleStreamableAssetManager::SetBounds

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 967 · function

```
void FSimpleStreamableAssetManager::SetBounds(int32 BoundsIndex,const FBoxSphereBounds & Bounds,uint32 PackedRelativeBox,float StreamingScaleFactor,float LastRenderTime,const FVector4 & RangeOrigin,float MinDistanceSq,float MinRangeSq,float MaxRangeSq)
```

AST · строки 967–978

```
969 Объявляет — const int32 ObjectBounds4Index = BoundsIndex / 4;
971 Если (ObjectBounds4Index >= ObjectBounds4.Num())
973   Вызывает check(ObjectBounds4Index == ObjectBounds4.Num())
974   Вызывает ObjectBounds4.Add(FBounds4{})
977 Вызывает ObjectBounds4[ObjectBounds4Index].Set(BoundsIndex % 4, Bounds, PackedRelativeBox, StreamingScaleFactor, LastRenderTime, RangeOrigin, MinDistanceSq, MinRangeSq, MaxRangeSq)
```

<a id="sym-1354874"></a>

## FSimpleStreamableAssetManager::GetBounds

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 980 · function

```
FBoxSphereBounds FSimpleStreamableAssetManager::GetBounds(int32 BoundsIndex) const
```

AST · строки 980–1001

```
982 Объявляет — FBoxSphereBounds Bounds(ForceInitToZero);
983 Объявляет — const int32 ObjectBounds4Index = BoundsIndex / 4;
984 Объявляет — const int32 ObjectBounds4Offset = BoundsIndex % 4;
986 Вызывает check(BoundsIndex >= 0 && ObjectBounds4Index < ObjectBounds4.Num())
988 Объявляет — const FBounds4& TheBounds4 = ObjectBounds4[ObjectBounds4Index];
990 Записывает в Bounds.Origin.X значение TheBounds4.OriginX[ObjectBounds4Offset]
991 Записывает в Bounds.Origin.Y значение TheBounds4.OriginY[ObjectBounds4Offset]
992 Записывает в Bounds.Origin.Z значение TheBounds4.OriginZ[ObjectBounds4Offset]
994 Записывает в Bounds.BoxExtent.X значение TheBounds4.ExtentX[ObjectBounds4Offset]
995 Записывает в Bounds.BoxExtent.Y значение TheBounds4.ExtentY[ObjectBounds4Offset]
996 Записывает в Bounds.BoxExtent.Z значение TheBounds4.ExtentZ[ObjectBounds4Offset]
998 Записывает в Bounds.SphereRadius значение Bounds.BoxExtent.Length()
1000 Возвращает Bounds
```

<a id="sym-1354875"></a>

## FSimpleStreamableAssetManager::AddRenderAssetElements

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 1003 · function

```
void FSimpleStreamableAssetManager::AddRenderAssetElements(const TArrayView<FRegisteredAsset> & RegisteredAssets,int32 ObjectRegistrationIndex,bool bForceMipStreaming)
```

AST с фрагментами · строки 1003–1065

```
1005 Объявляет — TSet<FAssetRecord> ObjectAssets;
1006 Вызывает ObjectAssets.Reserve(RegisteredAssets.Num())
1007 Перебор — for (const FRegisteredAsset& RegisteredAsset : RegisteredAssets)
1009   Объявляет — UStreamableRenderAsset* RenderAsset = RegisteredAsset.AssetPrimitiveInfo.RenderAsset;
1010   Если (RenderAsset == nullptr)
1012     Переходит к следующей итерации — continue;
1015   Объявляет — const int32 AssetIndex = [&] { const int32 CurrentIndex = GetAssetRegistrationIndex(RegisteredAsset.AssetHandle); if (CurrentIndex != INDEX_NONE) { return CurrentIndex; } if (UsedAssetIndices == AssetUsedIndices.Num()) { AssetUsedIndices.Add(false, 32); } const int32 NewAssetIndex = AssetUsedIndices.FindAndSetFirstZeroBit(FreeAssetIndexHint); check(NewAssetIndex != INDEX_NONE); FreeAssetIndexHint = NewAssetIndex + 1; ++UsedAssetIndices; SetAssetRegistrationIndex(RegisteredAsset.AssetHandle, NewAssetIndex); return NewAssetIndex; }();
1037   Вызывает check(AssetIndex != INDEX_NONE)
1039   Если (AssetIndex >= AssetIndexToBounds4Index.Num())
1041     Вызывает check(AssetIndex == AssetIndexToBounds4Index.Num())
1042     Вызывает AssetIndexToBounds4Index.Add({})
1043     Вызывает AssetIndexToHandle.Add(RegisteredAsset.AssetHandle)
1045   Иначе
1045     Если (!AssetIndexToHandle[AssetIndex].IsValid())
1048       Записывает в AssetIndexToHandle[AssetIndex] значение RegisteredAsset.AssetHandle
1051   Объявляет — const int32 AssetElementIndex = AssetIndexToBounds4Index[AssetIndex].Add(FAssetBoundElement{ .ObjectRegistrationIndex = ObjectRegistrationIndex, .TexelFactor = RegisteredAsset.AssetPrimitiveInfo.TexelFactor, .bForceLOD = bForceMipStreaming, .bAffectedByComponentScale = RegisteredAsset.AssetPrimitiveInfo.bAffectedByComponentScale });
1057   Вызывает ObjectAssets.Add(FAssetRecord{ .AssetHandle = RegisteredAsset.AssetHandle, .AssetElementIndex = AssetElementIndex #if SIMPLE_STREAMABLE_ASSET_MANAGER_ALLOW_DEBUG_POINTER , .DebugStreamableRenderAsset = reinterpret_cast<UPTRINT>(RenderAsset) #endif })
1064 Записывает в ObjectRegistrationIndexToAssetProperty[ObjectRegistrationIndex] значение ObjectAssets.Array()
```

<a id="sym-1354876"></a>

## FSimpleStreamableAssetManager::AddRenderAssetElements::__anon090246360202

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 1016 · function

```
FSimpleStreamableAssetManager::AddRenderAssetElements::__anon090246360202
```

Лямбда AST · строки 1016–1035

```
1015 Захват лямбды — [&]
1017 Объявляет — const int32 CurrentIndex = GetAssetRegistrationIndex(RegisteredAsset.AssetHandle);
1018 Если (CurrentIndex != INDEX_NONE)
1020   Возвращает CurrentIndex
1023 Если (UsedAssetIndices == AssetUsedIndices.Num())
1025   Вызывает AssetUsedIndices.Add(false, 32)
1028 Объявляет — const int32 NewAssetIndex = AssetUsedIndices.FindAndSetFirstZeroBit(FreeAssetIndexHint);
1029 Вызывает check(NewAssetIndex != INDEX_NONE)
1030 Записывает в FreeAssetIndexHint значение NewAssetIndex + 1
1031 Операция — ++UsedAssetIndices
1032 Вызывает SetAssetRegistrationIndex(RegisteredAsset.AssetHandle, NewAssetIndex)
1034 Возвращает NewAssetIndex
```

<a id="sym-1354877"></a>

## FSimpleStreamableAssetManager::RemoveRenderAssetElements

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 1067 · function

```
void FSimpleStreamableAssetManager::RemoveRenderAssetElements(int32 ObjectRegistrationIndex)
```

AST с фрагментами · строки 1067–1119

```
1069 Операция — check(ObjectRegistrationIndex != INDEX_NONE) --
1070 Операция — RegisteredObjectCount
1071 Записывает в ObjectUsedIndices[ObjectRegistrationIndex] значение false
1072 Записывает в FreeObjectIndexHint значение FMath::Min(FreeObjectIndexHint, ObjectRegistrationIndex)
1074 Объявляет — TArray<FAssetRecord>& ObjectAssets = ObjectRegistrationIndexToAssetProperty[ObjectRegistrationIndex];
1076 Перебор — for (const FAssetRecord& Asset : ObjectAssets)
1083   Объявляет — const int32 AssetIndex = GetAssetRegistrationIndex(Asset.AssetHandle);
1084   Если (AssetIndex == INDEX_NONE)
1086     Переходит к следующей итерации — continue;
1088   Объявляет — const int32 AssetElementIndex = Asset.AssetElementIndex;
1089   Вызывает check(AssetElementIndex != INDEX_NONE)
1091   Вызывает AssetIndexToBounds4Index[AssetIndex].Reset(AssetElementIndex)
1098   Если (AssetIndexToBounds4Index[AssetIndex].Num() == 0 && AssetUsedIndices[AssetIndex])
1100     Вызывает AssetIndexToBounds4Index[AssetIndex].Empty()
1101     Записывает в AssetUsedIndices[AssetIndex] значение false
1102     Операция — --UsedAssetIndices
1103     Записывает в FreeAssetIndexHint значение FMath::Min(FreeAssetIndexHint, AssetIndex)
1104     Если (AssetIndexToHandle[AssetIndex].IsValid())
1108       Вызывает SetAssetRegistrationIndex(AssetIndexToHandle[AssetIndex], INDEX_NONE)
1109       Вызывает AssetIndexToHandle[AssetIndex].Reset()
1113 Вызывает ObjectAssets.Reset()
1114 Ветка препроцессора — #if DO_CHECK
1117   Вызывает ObjectBounds4[ObjectRegistrationIndex / 4].Clear(ObjectRegistrationIndex % 4)
```

<a id="sym-1354878"></a>

## FSimpleStreamableAssetManager::GetRenderAssetScreenSize_Impl

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 1121 · function

```
void FSimpleStreamableAssetManager::GetRenderAssetScreenSize_Impl(EStreamableRenderAssetType AssetType,const int32 InAssetIndex,float & MaxSize,float & MaxSize_VisibleOnly,int32 & MaxNumForcedLODs,const float MaxAssetSize,const int32 MaxAllowedMip,const TCHAR * LogPrefix) const
```

AST · строки 1121–1164

```
1131 Если (AssetType != EStreamableRenderAssetType::Texture || MaxSize_VisibleOnly < MaxAssetSize || LogPrefix)
1134   Если (InAssetIndex != INDEX_NONE)
1136     Объявляет — const TSimpleSparseArray<FAssetBoundElement>& AssetBoundElements = AssetIndexToBounds4Index[InAssetIndex];
1138     Перебор — for (const FAssetBoundElement& AssetBoundElement : AssetBoundElements.GetSparseView())
1140       Объявляет — const int32 ObjectRegistrationIndex = AssetBoundElement.ObjectRegistrationIndex;
1142       Если (ObjectRegistrationIndex != INDEX_NONE)
1144         Объявляет — const FBoundsViewInfo& BoundsViewInfo = BoundsViewInfos[ObjectRegistrationIndex];
1146         Объявляет — const bool bApplyComponentScale = (AssetType == EStreamableRenderAssetType::Texture) && AssetBoundElement.bAffectedByComponentScale;
1147         Объявляет — const float TexelFactor = bApplyComponentScale ? AssetBoundElement.TexelFactor * BoundsViewInfo.ComponentScale : AssetBoundElement.TexelFactor;
1148         Объявляет — const bool bForcedLODs = AssetBoundElement.bForceLOD;
1149         Вызывает FRenderAssetInstanceAsyncView::ProcessElement(AssetType, BoundsViewInfo, TexelFactor, bForcedLODs, MaxSize, MaxSize_VisibleOnly, MaxNumForcedLODs)
1151         Если (LogPrefix)
1153           Объявляет — FBoxSphereBounds Bounds = GetBounds(ObjectRegistrationIndex);
1154           Вызывает FRenderAssetInstanceView::OutputToLog(Bounds, ObjectRegistrationIndex, ObjectBounds4, TexelFactor, bForcedLODs, BoundsViewInfo.MaxNormalizedSize, BoundsViewInfo.MaxNormalizedSize_VisibleOnly, LogPrefix)
1156         Иначе
1156           Если (MaxSize_VisibleOnly >= MaxAssetSize || MaxNumForcedLODs >= MaxAllowedMip)
1158             Завершает вызов без значения
```

<a id="sym-1354879"></a>

## FSimpleStreamableAssetManager::UpdateBoundSizes_Impl

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManager.cpp, строка 1166 · function

```
void FSimpleStreamableAssetManager::UpdateBoundSizes_Impl(const TArray<FStreamingViewInfo> & ViewInfos,const TArray<FStreamingViewInfoExtra,TInlineAllocator<4>> & ViewInfoExtras,float LastUpdateTime,const FRenderAssetStreamingSettings & Settings)
```

AST · строки 1166–1186

```
1172 Вызывает SCOPED_NAMED_EVENT(FSimpleStreamableAssetManager_UpdateBounds, FColor::Silver)
1174 Объявляет — constexpr float MaxTexelFactor = 1.0f;
1175 Объявляет — float MaxLevelRenderAssetScreenSize = 0.0f;
1176 Вызывает FRenderAssetInstanceAsyncView::UpdateBoundSizes( ViewInfos, ViewInfoExtras, LastUpdateTime, MaxTexelFactor, Settings, ObjectBounds4, BoundsViewInfos, MaxLevelRenderAssetScreenSize )
```

<a id="sym-1354880"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Private/Streaming/SimpleStreamableAssetManagerLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSimpleStreamableAssetManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Dedicated log category for FSimpleStreamableAssetManager.
```

<a id="sym-1354881"></a>

## FStaticMeshUpdateContext::FStaticMeshUpdateContext

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 33 · function

```
FStaticMeshUpdateContext::FStaticMeshUpdateContext(const UStaticMesh * InMesh,EThreadType InCurrentThread)
```

AST · строки 33–45

```
34 Инициализирует — : Mesh(InMesh) , CurrentThread(InCurrentThread)
37 Вызывает check(InMesh)
38 Вызывает checkSlow(InCurrentThread != FStaticMeshUpdate::TT_Render || IsInRenderingThread())
40 Записывает в RenderData значение const_cast<UStaticMesh*>(InMesh)->GetRenderData()
41 Если (RenderData)
43   Записывает в LODResourcesView значение TArrayView<FStaticMeshLODResources*>(RenderData->LODResources.GetData() + InMesh->GetStreamableResourceState().AssetLODBias, InMesh->GetStreamableResourceState().MaxNumLODs)
```

<a id="sym-1354882"></a>

## FStaticMeshUpdateContext::FStaticMeshUpdateContext

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 47 · function

```
FStaticMeshUpdateContext::FStaticMeshUpdateContext(const UStreamableRenderAsset * InMesh,EThreadType InCurrentThread)
```

Границы Ctags · строки 47–53

```
53 Пустое тело функции.
```

<a id="sym-1354883"></a>

## FStaticMeshUpdate::FStaticMeshUpdate

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 55 · function

```
FStaticMeshUpdate::FStaticMeshUpdate(const UStaticMesh * InMesh)
```

AST · строки 55–58

```
56 Инициализирует — : TRenderAssetUpdate<FStaticMeshUpdateContext>(InMesh)
57 Пустое тело функции.
```

<a id="sym-1354884"></a>

## FStaticMeshStreamIn::FIntermediateBuffers::CreateFromCPUData

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 60 · function

```
void FStaticMeshStreamIn::FIntermediateBuffers::CreateFromCPUData(FRHICommandListBase & RHICmdList,FStaticMeshLODResources & LODResource)
```

Границы Ctags · строки 60–76

```
62 Объявляет — FStaticMeshVertexBuffers& VBs = LODResource.VertexBuffers;
63 Записывает в TangentsVertexBuffer значение VBs.StaticMeshVertexBuffer.CreateTangentsRHIBuffer(RHICmdList)
64 Записывает в TexCoordVertexBuffer значение VBs.StaticMeshVertexBuffer.CreateTexCoordRHIBuffer(RHICmdList)
65 Записывает в PositionVertexBuffer значение VBs.PositionVertexBuffer.CreateRHIBuffer(RHICmdList)
66 Записывает в ColorVertexBuffer значение VBs.ColorVertexBuffer.CreateRHIBuffer(RHICmdList)
67 Записывает в IndexBuffer значение LODResource.IndexBuffer.CreateRHIBuffer(RHICmdList)
68 Записывает в DepthOnlyIndexBuffer значение LODResource.DepthOnlyIndexBuffer.CreateRHIBuffer(RHICmdList)
70 Если (LODResource.AdditionalIndexBuffers)
72   Записывает в ReversedIndexBuffer значение LODResource.AdditionalIndexBuffers->ReversedIndexBuffer.CreateRHIBuffer(RHICmdList)
73   Записывает в ReversedDepthOnlyIndexBuffer значение LODResource.AdditionalIndexBuffers->ReversedDepthOnlyIndexBuffer.CreateRHIBuffer(RHICmdList)
74   Записывает в WireframeIndexBuffer значение LODResource.AdditionalIndexBuffers->WireframeIndexBuffer.CreateRHIBuffer(RHICmdList)
```

<a id="sym-1354885"></a>

## FStaticMeshStreamIn::FIntermediateBuffers::TransferBuffers

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 78 · function

```
void FStaticMeshStreamIn::FIntermediateBuffers::TransferBuffers(FStaticMeshLODResources & LODResource,FRHIResourceReplaceBatcher & Batcher)
```

Границы Ctags · строки 78–93

```
80 Объявляет — FStaticMeshVertexBuffers& VBs = LODResource.VertexBuffers;
81 Вызывает VBs.StaticMeshVertexBuffer.InitRHIForStreaming(TangentsVertexBuffer, TexCoordVertexBuffer, Batcher)
82 Вызывает VBs.PositionVertexBuffer.InitRHIForStreaming(PositionVertexBuffer, Batcher)
83 Вызывает VBs.ColorVertexBuffer.InitRHIForStreaming(ColorVertexBuffer, Batcher)
84 Вызывает LODResource.IndexBuffer.InitRHIForStreaming(IndexBuffer, Batcher)
85 Вызывает LODResource.DepthOnlyIndexBuffer.InitRHIForStreaming(DepthOnlyIndexBuffer, Batcher)
87 Если (LODResource.AdditionalIndexBuffers)
89   Вызывает LODResource.AdditionalIndexBuffers->ReversedIndexBuffer.InitRHIForStreaming(ReversedIndexBuffer, Batcher)
90   Вызывает LODResource.AdditionalIndexBuffers->ReversedDepthOnlyIndexBuffer.InitRHIForStreaming(ReversedDepthOnlyIndexBuffer, Batcher)
91   Вызывает LODResource.AdditionalIndexBuffers->WireframeIndexBuffer.InitRHIForStreaming(WireframeIndexBuffer, Batcher)
```

<a id="sym-1354886"></a>

## FStaticMeshStreamIn::FIntermediateRayTracingGeometry::CreateFromCPUData

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 97 · function

```
void FStaticMeshStreamIn::FIntermediateRayTracingGeometry::CreateFromCPUData(FRHICommandListBase & RHICmdList,FRayTracingGeometry & RayTracingGeometry)
```

Границы Ctags · строки 97–111

```
99 Записывает в Initializer значение RayTracingGeometry.GetInitializer()
100 Записывает в Initializer.Type значение ERayTracingGeometryInitializerType::StreamingSource
102 Если (RayTracingGeometry.RawData.Num())
104   Вызывает check(!RayTracing::ShouldForceRuntimeBLAS())
105   Вызывает check(Initializer.OfflineData == nullptr)
106   Записывает в Initializer.OfflineData значение &RayTracingGeometry.RawData
109 Записывает в RayTracingGeometryRHI значение RHICmdList.CreateRayTracingGeometry(Initializer)
110 Записывает в bRequiresBuild значение Initializer.OfflineData == nullptr || RayTracingGeometryRHI->IsCompressed()
```

<a id="sym-1354887"></a>

## FStaticMeshStreamIn::FIntermediateRayTracingGeometry::SafeRelease

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 113 · function

```
void FStaticMeshStreamIn::FIntermediateRayTracingGeometry::SafeRelease()
```

Границы Ctags · строки 113–117

```
115 Записывает в Initializer значение {}
116 Вызывает RayTracingGeometryRHI.SafeRelease()
```

<a id="sym-1354888"></a>

## FStaticMeshStreamIn::FIntermediateRayTracingGeometry::TransferRayTracingGeometry

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 119 · function

```
void FStaticMeshStreamIn::FIntermediateRayTracingGeometry::TransferRayTracingGeometry(FRayTracingGeometry & RayTracingGeometry,FRHIResourceReplaceBatcher & Batcher)
```

Границы Ctags · строки 119–127

```
121 Если (ensureMsgf(RayTracingGeometryRHI.IsValid(), TEXT("FIntermediateRayTracingGeometry should have a valid RHI object. Was r.RayTracing.Enable toggled between FStaticMeshStreamIn::CreateBuffers(...) and FStaticMeshStreamIn::DoFinishUpdate(...)?")))
124   Вызывает RayTracingGeometry.InitRHIForStreaming(RayTracingGeometryRHI, Batcher)
125   Вызывает RayTracingGeometry.SetRequiresBuild(bRequiresBuild)
```

<a id="sym-1354889"></a>

## CheckRayTracingGeometryInitializer

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 130 · function

```
void CheckRayTracingGeometryInitializer(const FStaticMeshLODResources & LODResource,ERayTracingGeometryInitializerType ExpectedInitializerType,const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 130–142

```
135 Объявляет — FRayTracingGeometryInitializer TmpInitializer;
136 Вызывает LODResource.SetupRayTracingGeometryInitializer(TmpInitializer, Initializer.DebugName, Initializer.OwnerName)
139 Записывает в TmpInitializer.Type значение ExpectedInitializerType
141 Вызывает check(TmpInitializer == Initializer)
```

<a id="sym-1354890"></a>

## FStaticMeshStreamIn::FStaticMeshStreamIn

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 147 · function

```
FStaticMeshStreamIn::FStaticMeshStreamIn(const UStaticMesh * InMesh,EThreadType CreateResourcesThread)
```

AST · строки 147–150

```
148 Инициализирует — : FStaticMeshUpdate(InMesh) , CreateResourcesThread(CreateResourcesThread)
150 Пустое тело функции.
```

<a id="sym-1354891"></a>

## FStaticMeshStreamIn::~FStaticMeshStreamIn

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 152 · function

```
FStaticMeshStreamIn::~FStaticMeshStreamIn()
```

Передаёт управление check с аргументами !StreamingRHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает check(!StreamingRHICmdList)
```

<a id="sym-1354892"></a>

## FStaticMeshStreamIn::CreateBuffers

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 157 · function

```
void FStaticMeshStreamIn::CreateBuffers(const FContext & Context)
```

AST · строки 157–199

```
159 Вызывает LLM_SCOPE(ELLMTag::StaticMesh)
161 Вызывает check(Context.Mesh && Context.RenderData)
163 Записывает в StreamingRHICmdList значение new FRHICommandList()
164 Вызывает StreamingRHICmdList->SwitchPipeline(ERHIPipeline::Graphics)
166 Вызывает SCOPED_DRAW_EVENTF(*StreamingRHICmdList, StaticMesh_StreamIn, TEXT("StaticMesh - StreamIn: %s"), Context.Mesh->GetFName())
168 Цикл — for (int32 LODIdx = PendingFirstLODIdx; LODIdx < CurrentFirstLODIdx; ++LODIdx)
170   Объявляет — FStaticMeshLODResources& LODResource = *Context.LODResourcesView[LODIdx];
172   Вызывает IntermediateBuffersArray[LODIdx].CreateFromCPUData(*StreamingRHICmdList, LODResource)
174   Ветка препроцессора — #if RHI_RAYTRACING
175     Если (IsRayTracingEnabled() && LODResource.RayTracingGeometry != nullptr && LODResource.GetNumVertices() > 0)
177       Ветка препроцессора — #if DO_CHECK
178         Вызывает CheckRayTracingGeometryInitializer(LODResource, ERayTracingGeometryInitializerType::StreamingDestination, LODResource.RayTracingGeometry->GetInitializer())
181       Вызывает IntermediateRayTracingGeometry[LODIdx].CreateFromCPUData(*StreamingRHICmdList, *LODResource.RayTracingGeometry)
188 Объявляет — FRHIResourceReplaceBatcher Batcher(*StreamingRHICmdList, GStaticMeshMaxNumResourceUpdatesPerBatch);
189 Цикл — for (int32 LODIdx = PendingFirstLODIdx; LODIdx < CurrentFirstLODIdx; ++LODIdx)
191   Объявляет — FStaticMeshLODResources& LODResource = *Context.LODResourcesView[LODIdx];
192   Вызывает LODResource.IncrementMemoryStats()
193   Вызывает IntermediateBuffersArray[LODIdx].TransferBuffers(LODResource, Batcher)
198 Вызывает StreamingRHICmdList->FinishRecording()
```

<a id="sym-1354893"></a>

## FStaticMeshStreamIn::DiscardNewLODs

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 201 · function

```
void FStaticMeshStreamIn::DiscardNewLODs(const FContext & Context)
```

AST · строки 201–211

```
203 Если (Context.RenderData)
205   Цикл — for (int32 LODIdx = PendingFirstLODIdx; LODIdx < CurrentFirstLODIdx; ++LODIdx)
207     Объявляет — FStaticMeshLODResources& LODResource = *Context.LODResourcesView[LODIdx];
208     Вызывает LODResource.DiscardCPUData()
```

<a id="sym-1354894"></a>

## FStaticMeshStreamIn::DoFinishUpdate

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 213 · function

```
void FStaticMeshStreamIn::DoFinishUpdate(const FContext & Context)
```

AST · строки 213–272

```
215 Вызывает check(Context.CurrentThread == TT_Render)
216 Вызывает check(IsInRenderingThread())
218 Если (StreamingRHICmdList)
220   Вызывает FRHICommandListImmediate::Get().QueueAsyncCommandListSubmit(StreamingRHICmdList)
221   Записывает в StreamingRHICmdList значение nullptr
224 Ветка препроцессора — #if RHI_RAYTRACING
225   Если (IsRayTracingAllowed() && Context.Mesh->bSupportRayTracing)
229     Объявляет — FRHIResourceReplaceBatcher Batcher(FRHICommandListImmediate::Get(), GStaticMeshMaxNumResourceUpdatesPerBatch);
230     Цикл — for (int32 LODIdx = PendingFirstLODIdx; LODIdx < CurrentFirstLODIdx; ++LODIdx)
232       Объявляет — FStaticMeshLODResources& LODResource = *Context.LODResourcesView[LODIdx];
233       Если (IsRayTracingEnabled() && LODResource.GetNumVertices() > 0 && LODResource.RayTracingGeometry != nullptr && !LODResource.RayTracingGeometry->IsEvicted())
235         Вызывает IntermediateRayTracingGeometry[LODIdx].TransferRayTracingGeometry(*LODResource.RayTracingGeometry, Batcher)
238       Вызывает IntermediateRayTracingGeometry[LODIdx].SafeRelease()
243     Цикл — for (int32 LODIndex = PendingFirstLODIdx; LODIndex < CurrentFirstLODIdx; ++LODIndex)
245       Объявляет — FStaticMeshLODResources& LODResource = *Context.LODResourcesView[LODIndex];
248       Если (LODResource.GetNumVertices() > 0 && LODResource.RayTracingGeometry != nullptr && !LODResource.RayTracingGeometry->IsEvicted())
250         Ветка препроцессора — #if DO_CHECK
253           Вызывает CheckRayTracingGeometryInitializer(LODResource, ERayTracingGeometryInitializerType::Rendering, LODResource.RayTracingGeometry->GetInitializer())
255           Вызывает check(EnumHasAllFlags(LODResource.RayTracingGeometry->GetGeometryState(), FRayTracingGeometry::EGeometryStateFlags::StreamedIn))
259         Если (IsRayTracingEnabled() && ensure(LODResource.RayTracingGeometry->IsValid()))
261           Вызывает LODResource.RayTracingGeometry->RequestBuildIfNeeded(FRHICommandListImmediate::Get(), ERTAccelerationStructureBuildPriority::Normal)
269 Записывает в Context.RenderData->CurrentFirstLODIdx значение ResourceState.LODCountToAssetFirstLODIdx(ResourceState.NumRequestedLODs)
270 Вызывает Context.Mesh->RequestUpdateCachedRenderState()
271 Вызывает MarkAsSuccessfullyFinished()
```

<a id="sym-1354895"></a>

## FStaticMeshStreamIn::DoCancel

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 274 · function

```
void FStaticMeshStreamIn::DoCancel(const FContext & Context)
```

AST · строки 274–283

```
277 Если (!FPlatformProperties::HasEditorOnlyData())
279   Вызывает DiscardNewLODs(Context)
282 Вызывает check(!StreamingRHICmdList)
```

<a id="sym-1354896"></a>

## FStaticMeshStreamOut::FStaticMeshStreamOut

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 285 · function

```
FStaticMeshStreamOut::FStaticMeshStreamOut(const UStaticMesh * InMesh,bool InDiscardCPUData)
```

AST · строки 285–307

```
286 Инициализирует — : FStaticMeshUpdate(InMesh) , bDiscardCPUData(InDiscardCPUData)
289 Вызывает check(InMesh)
293 Объявляет — FStaticMeshRenderData* RenderData = const_cast<UStaticMesh*>(InMesh)->GetRenderData();
294 Если (RenderData)
296   Записывает в RenderData->CurrentFirstLODIdx значение ResourceState.LODCountToAssetFirstLODIdx(ResourceState.NumRequestedLODs)
299 Если (InDiscardCPUData)
301   Вызывает PushTask(FContext(InMesh, TT_None), TT_Async, SRA_UPDATE_CALLBACK(CheckReferencesAndDiscardCPUData), TT_Async, SRA_UPDATE_CALLBACK(Cancel))
303 Иначе
305   Вызывает PushTask(FContext(InMesh, TT_None), TT_Render, SRA_UPDATE_CALLBACK(ReleaseRHIBuffers), TT_Async, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1354897"></a>

## FStaticMeshStreamOut::CheckReferencesAndDiscardCPUData

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 309 · function

```
void FStaticMeshStreamOut::CheckReferencesAndDiscardCPUData(const FContext & Context)
```

AST · строки 309–357

```
311 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FStaticMeshStreamOut::CheckReferencesAndDiscardCPUData"), STAT_StaticMeshStreamOut_CheckReferencesAndDiscardCPUData, STATGROUP_StreamingDetails)
312 Вызывает check(Context.CurrentThread == TT_Async)
314 Объявляет — const UStaticMesh* Mesh = Context.Mesh;
315 Объявляет — FStaticMeshRenderData* RenderData = Context.RenderData;
316 Объявляет — uint32 NumExternalReferences = 0;
318 Если (Mesh && RenderData)
320   Цикл — for (int32 LODIdx = CurrentFirstLODIdx; LODIdx < PendingFirstLODIdx; ++LODIdx)
323     Обновляет NumExternalReferences операцией += с Context.LODResourcesView[LODIdx]->GetRefCount() - 1
326   Если (NumExternalReferences > PreviousNumberOfExternalReferences && NumReferenceChecks > 0)
328     Записывает в PreviousNumberOfExternalReferences значение NumExternalReferences
329     Вызывает UE_LOGF(LogContentStreaming, Warning, "[%ls] Streamed out LODResources got referenced while in pending stream out.", *Mesh->GetName())
333 Если (!NumExternalReferences || NumReferenceChecks >= GStreamingMaxReferenceChecks)
335   Если (RenderData)
337     Цикл — for (int32 LODIdx = CurrentFirstLODIdx; LODIdx < PendingFirstLODIdx; ++LODIdx)
339       Вызывает Context.LODResourcesView[LODIdx]->DiscardCPUData()
344   Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(ReleaseRHIBuffers), TT_Render, SRA_UPDATE_CALLBACK(ReleaseRHIBuffers))
346 Иначе
348   Операция — ++NumReferenceChecks
349   Если (NumReferenceChecks >= GStreamingMaxReferenceChecks)
351     Вызывает UE_LOGF(LogContentStreaming, Warning, "[%ls] Streamed out LODResources references are not getting released.", *Mesh->GetName())
354   Записывает в bDeferExecution значение true
355   Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(CheckReferencesAndDiscardCPUData), TT_Async, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1354898"></a>

## FStaticMeshStreamOut::ReleaseRHIBuffers

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 359 · function

```
void FStaticMeshStreamOut::ReleaseRHIBuffers(const FContext & Context)
```

AST · строки 359–385

```
361 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FStaticMeshStreamOut::ReleaseRHIBuffers"), STAT_StaticMeshStreamOut_ReleaseRHIBuffers, STATGROUP_StreamingDetails)
362 Вызывает check(Context.CurrentThread == TT_Render)
364 Если (Context.RenderData)
366   Объявляет — FRHIResourceReplaceBatcher Batcher(FRHICommandListImmediate::Get(), GStaticMeshMaxNumResourceUpdatesPerBatch);
367   Цикл — for (int32 LODIdx = CurrentFirstLODIdx; LODIdx < PendingFirstLODIdx; ++LODIdx)
369     Объявляет — FStaticMeshLODResources& LODResource = *Context.LODResourcesView[LODIdx];
370     Вызывает LODResource.DecrementMemoryStats()
371     Вызывает LODResource.ReleaseRHIForStreaming(Batcher)
373     Ветка препроцессора — #if RHI_RAYTRACING
374       Если (LODResource.RayTracingGeometry != nullptr && !LODResource.RayTracingGeometry->IsEvicted())
376         Вызывает check(IsRayTracingAllowed())
377         Вызывает LODResource.RayTracingGeometry->ReleaseRHIForStreaming(Batcher)
382   Вызывает Context.Mesh->RequestUpdateCachedRenderState()
384 Вызывает MarkAsSuccessfullyFinished()
```

<a id="sym-1354899"></a>

## FStaticMeshStreamOut::Cancel

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 387 · function

```
void FStaticMeshStreamOut::Cancel(const FContext & Context)
```

AST · строки 387–396

```
389 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FStaticMeshStreamOut::Cancel"), STAT_StaticMeshStreamOut_Cancel, STATGROUP_StreamingDetails)
390 Вызывает check(Context.CurrentThread == TT_Async)
392 Если (Context.RenderData)
394   Записывает в Context.RenderData->CurrentFirstLODIdx значение ResourceState.LODCountToAssetFirstLODIdx(ResourceState.NumResidentLODs)
```

<a id="sym-1354900"></a>

## FStaticMeshStreamIn_IO::FCancelIORequestsTask::DoWork

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 398 · function

```
void FStaticMeshStreamIn_IO::FCancelIORequestsTask::DoWork()
```

Границы Ctags · строки 398–406

```
400 Вызывает check(PendingUpdate)
403 Объявляет — const ETaskState PreviousTaskState = PendingUpdate->DoLock();
404 Вызывает PendingUpdate->CancelIORequest()
405 Вызывает PendingUpdate->DoUnlock(PreviousTaskState)
```

<a id="sym-1354901"></a>

## FStaticMeshStreamIn_IO::Abort

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 408 · function

```
void FStaticMeshStreamIn_IO::Abort()
```

AST · строки 408–421

```
410 Если (!IsCancelled() && !IsCompleted())
412   Вызывает FStaticMeshStreamIn::Abort()
414   Если (BulkDataRequest.IsPending())
418     Вызывает (new FAsyncCancelIORequestsTask(this))->StartBackgroundTask()
```

<a id="sym-1354902"></a>

## FStaticMeshStreamIn_IO::SetIORequest

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 423 · function

```
void FStaticMeshStreamIn_IO::SetIORequest(const FContext & Context)
```

AST · строки 423–496

```
425 Если (IsCancelled())
427   Завершает вызов без значения
430 Вызывает check(BulkDataRequest.IsNone() && PendingFirstLODIdx < CurrentFirstLODIdx)
432 Если (Context.Mesh && Context.RenderData)
434   Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG(*Context.Mesh->GetName())
436   Объявляет — const int32 BatchCount = CurrentFirstLODIdx - PendingFirstLODIdx;
437   Объявляет — FBulkDataBatchRequest::FScatterGatherBuilder Batch = FBulkDataBatchRequest::ScatterGather(BatchCount);
438   Цикл — for (int32 Index = PendingFirstLODIdx; Index < CurrentFirstLODIdx; ++Index)
440     Вызывает Batch.Read(Context.LODResourcesView[Index]->StreamingBulkData)
445   Вызывает TaskSynchronization.Increment()
447   Объявляет — EAsyncIOPriorityAndFlags Priority = AIOP_Low;
448   Если (bHighPrioIORequest)
450     Объявляет — static IConsoleVariable* CVarAsyncLoadingPrecachePriority = IConsoleManager::Get().FindConsoleVariable(TEXT("s.AsyncLoadingPrecachePriority"));
451     Объявляет — const bool bLoadBeforeAsyncPrecache = CVarStreamingLowResHandlingMode.GetValueOnAnyThread() == (int32)FRenderAssetStreamingSettings::LRHM_LoadBeforeAsyncPrecache;
453     Если (CVarAsyncLoadingPrecachePriority && bLoadBeforeAsyncPrecache)
455       Объявляет — const int32 AsyncIOPriority = CVarAsyncLoadingPrecachePriority->GetInt();
457       Записывает в Priority значение (EAsyncIOPriorityAndFlags)FMath::Clamp<int32>(AsyncIOPriority + 1, AIOP_BelowNormal, AIOP_MAX)
459     Иначе
461       Записывает в Priority значение AIOP_BelowNormal
465   Вызывает Batch.Issue(BulkData, Priority, [this](FBulkDataRequest::EStatus Status) { TaskSynchronization.Decrement(); if (FBulkDataRequest::EStatus::Ok != Status) { // If IO requests was cancelled but the streaming request wasn't, this is an IO error. if (!bIsCancelled) { bFailedOnIOError = true; } MarkAsCancelled(); } #if !UE_BUILD_SHIPPING // On some platforms the IO is too fast to test cancelation requests timing issues. if (FRenderAssetStreamingSettings::ExtraIOLatency > 0 && TaskSynchronization.GetValue() == 0) { FPlatformProcess::Sleep(FRenderAssetStreamingSettings::ExtraIOLatency * .001f); // Slow down the streaming. } #endif // The tick here is intended to schedule the success or cancel callback. // Using TT_None ensure gets which could create a dead lock. Tick(FStaticMeshUpdate::TT_None); }, BulkDataRequest)
492 Иначе
494   Вызывает MarkAsCancelled()
```

<a id="sym-1354903"></a>

## FStaticMeshStreamIn_IO::SetIORequest::__anon71af03290102

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 466 · function

```
FStaticMeshStreamIn_IO::SetIORequest::__anon71af03290102(FBulkDataRequest::EStatus Status)
```

Лямбда AST · строки 466–489

```
465 Захват лямбды — [this]
467 Вызывает TaskSynchronization.Decrement()
469 Если (FBulkDataRequest::EStatus::Ok != Status)
472   Если (!bIsCancelled)
474     Записывает в bFailedOnIOError значение true
476   Вызывает MarkAsCancelled()
479 Ветка препроцессора — #if !UE_BUILD_SHIPPING
481   Если (FRenderAssetStreamingSettings::ExtraIOLatency > 0 && TaskSynchronization.GetValue() == 0)
483     Вызывает FPlatformProcess::Sleep(FRenderAssetStreamingSettings::ExtraIOLatency * .001f)
488 Вызывает Tick(FStaticMeshUpdate::TT_None)
```

<a id="sym-1354904"></a>

## FStaticMeshStreamIn_IO::ClearIORequest

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 498 · function

```
void FStaticMeshStreamIn_IO::ClearIORequest(const FContext & Context)
```

AST · строки 498–508

```
500 Если (BulkDataRequest.IsPending())
502   Вызывает BulkDataRequest.Cancel()
503   Вызывает BulkDataRequest.Wait()
506 Записывает в BulkDataRequest значение FBulkDataBatchRequest()
507 Записывает в BulkData значение FIoBuffer()
```

<a id="sym-1354905"></a>

## FStaticMeshStreamIn_IO::ReportIOError

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 510 · function

```
void FStaticMeshStreamIn_IO::ReportIOError(const FContext & Context)
```

AST · строки 510–523

```
513 Если (bFailedOnIOError && Context.Mesh)
515   Объявляет — IRenderAssetStreamingManager& StreamingManager = IStreamingManager::Get().GetTextureStreamingManager();
516   Цикл — for (int32 MipIndex = 0; MipIndex < CurrentFirstLODIdx; ++MipIndex)
518     Вызывает StreamingManager.MarkMountedStateDirty(Context.Mesh->GetMipIoFilenameHash(MipIndex))
521   Вызывает UE_LOGF(LogContentStreaming, Warning, "[%ls] StaticMesh stream in request failed due to IO error (LOD %d-%d).", *Context.Mesh->GetName(), PendingFirstLODIdx, CurrentFirstLODIdx - 1)
```

<a id="sym-1354906"></a>

## FStaticMeshStreamIn_IO::SerializeLODData

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 525 · function

```
void FStaticMeshStreamIn_IO::SerializeLODData(const FContext & Context)
```

AST · строки 525–572

```
527 Вызывает LLM_SCOPE(ELLMTag::StaticMesh)
529 Вызывает check(!TaskSynchronization.GetValue())
530 Объявляет — const UStaticMesh* Mesh = Context.Mesh;
531 Объявляет — FStaticMeshRenderData* RenderData = Context.RenderData;
532 Если (!IsCancelled() && Mesh && RenderData)
534   Вызывает check(BulkData.GetSize() >= 0 && BulkData.GetSize() <= TNumericLimits<uint32>::Max())
536   Объявляет — FMemoryReaderView Ar(BulkData.GetView(), true);
537   Цикл — for (int32 LODIdx = PendingFirstLODIdx; LODIdx < CurrentFirstLODIdx; ++LODIdx)
539     Объявляет — FStaticMeshLODResources& LODResource = *Context.LODResourcesView[LODIdx];
540     Объявляет — constexpr uint8 DummyStripFlags = 0;
541     Объявляет — typename FStaticMeshLODResources::FStaticMeshBuffersSize DummyBuffersSize;
542     Вызывает LODResource.SerializeBuffers(Ar, const_cast<UStaticMesh*>(Mesh), DummyStripFlags, DummyBuffersSize)
545     Если (Ar.IsError())
547       Вызывает UE_LOGF(LogContentStreaming, Error, "[%ls] StaticMesh stream in failed due to possibly corrupted data. LOD %d %d-%d. BulkData %#x offset %lld size %lld flags %#x.", *Mesh->GetPathName(), LODIdx, PendingFirstLODIdx, CurrentFirstLODIdx - 1, LODResource.StreamingBulkData.GetIoFilenameHash(), LODResource.StreamingBulkData.GetBulkDataOffsetInFile(), LODResource.StreamingBulkData.GetBulkDataSize(), LODResource.StreamingBulkData.GetBulkDataFlags())
558       Ветка препроцессора — #if STREAMING_RETRY_ON_DESERIALIZATION_ERROR
559         Записывает в bFailedOnIOError значение true
560         Вызывает MarkAsCancelled()
561         Выходит из ближайшего цикла или switch — break;
562         Ветка препроцессора — #else
563           Вызывает GLog->FlushThreadedLogs()
564           Вызывает GLog->Flush()
565           Вызывает UE_LOGF(LogContentStreaming, Fatal, "Possibly corrupted static mesh LOD data detected.")
570   Записывает в BulkData значение FIoBuffer()
```

<a id="sym-1354907"></a>

## FStaticMeshStreamIn_IO::Cancel

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 574 · function

```
void FStaticMeshStreamIn_IO::Cancel(const FContext & Context)
```

AST · строки 574–578

```
576 Вызывает DoCancel(Context)
577 Вызывает ReportIOError(Context)
```

<a id="sym-1354908"></a>

## FStaticMeshStreamIn_IO::CancelIORequest

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 580 · function

```
void FStaticMeshStreamIn_IO::CancelIORequest()
```

AST · строки 580–586

```
582 Если (BulkDataRequest.IsPending())
584   Вызывает BulkDataRequest.Cancel()
```

<a id="sym-1354909"></a>

## FStaticMeshStreamIn_IO::FStaticMeshStreamIn_IO

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 588 · function

```
FStaticMeshStreamIn_IO::FStaticMeshStreamIn_IO(const UStaticMesh * InMesh,bool bHighPrio,EThreadType CreateResourcesThread)
```

AST · строки 588–593

```
589 Инициализирует — : FStaticMeshStreamIn(InMesh, CreateResourcesThread) , bHighPrioIORequest(bHighPrio)
592 Вызывает PushTask(FContext(InMesh, TT_None), TT_Async, SRA_UPDATE_CALLBACK(DoInitiateIO), TT_None, nullptr)
```

<a id="sym-1354910"></a>

## FStaticMeshStreamIn_IO::DoInitiateIO

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 595 · function

```
void FStaticMeshStreamIn_IO::DoInitiateIO(const FContext & Context)
```

AST · строки 595–603

```
597 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FStaticMeshStreamIn_IO::DoInitiateIO"), STAT_StaticMeshStreamInIO_DoInitiateIO, STATGROUP_StreamingDetails)
598 Вызывает check(Context.CurrentThread == TT_Async)
600 Вызывает SetIORequest(Context)
602 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(DoSerializeLODData), TT_Async, SRA_UPDATE_CALLBACK(DoCancelIO))
```

<a id="sym-1354911"></a>

## FStaticMeshStreamIn_IO::DoSerializeLODData

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 605 · function

```
void FStaticMeshStreamIn_IO::DoSerializeLODData(const FContext & Context)
```

AST · строки 605–616

```
607 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FStaticMeshStreamIn_IO::DoSerializeLODData"), STAT_StaticMeshStreamInIO_DoSerializeLODData, STATGROUP_StreamingDetails)
608 Вызывает check(Context.CurrentThread == TT_Async)
610 Вызывает SerializeLODData(Context)
611 Вызывает ClearIORequest(Context)
613 Вызывает PushTask(Context , CreateResourcesThread, SRA_UPDATE_CALLBACK(DoCreateBuffers) , (EThreadType)Context.CurrentThread, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1354912"></a>

## FStaticMeshStreamIn_IO::DoCreateBuffers

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 618 · function

```
void FStaticMeshStreamIn_IO::DoCreateBuffers(const FContext & Context)
```

AST · строки 618–631

```
620 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FStaticMeshStreamIn_IO::DoCreateBuffers"), STAT_StaticMeshStreamInIO_DoCreateBuffers, STATGROUP_StreamingDetails)
621 Вызывает CreateBuffers(Context)
623 Вызывает check(!TaskSynchronization.GetValue())
627 Вызывает PushTask(Context , TT_Render, SRA_UPDATE_CALLBACK(DoFinishUpdate) , TT_Render, SRA_UPDATE_CALLBACK(DoFinishUpdate) )
```

<a id="sym-1354913"></a>

## FStaticMeshStreamIn_IO::DoCancelIO

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 633 · function

```
void FStaticMeshStreamIn_IO::DoCancelIO(const FContext & Context)
```

AST · строки 633–639

```
635 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FStaticMeshStreamIn_IO::DoCancelIO"), STAT_StaticMeshStreamInIO_DoCancelIO, STATGROUP_StreamingDetails)
636 Вызывает ClearIORequest(Context)
638 Вызывает PushTask(Context, TT_None, nullptr, (EThreadType)Context.CurrentThread, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1354914"></a>

## FStaticMeshStreamIn_DDC::FStaticMeshStreamIn_DDC

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 642 · function

```
FStaticMeshStreamIn_DDC::FStaticMeshStreamIn_DDC(const UStaticMesh * InMesh,EThreadType CreateResourcesThread)
```

AST · строки 642–646

```
643 Инициализирует — : FStaticMeshStreamIn(InMesh, CreateResourcesThread)
645 Вызывает PushTask(FContext(InMesh, TT_None), TT_Async, SRA_UPDATE_CALLBACK(DoLoadNewLODsFromDDC), TT_None, nullptr)
```

<a id="sym-1354915"></a>

## FStaticMeshStreamIn_DDC::LoadNewLODsFromDDC

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 648 · function

```
void FStaticMeshStreamIn_DDC::LoadNewLODsFromDDC(const FContext & Context)
```

Передаёт управление check с аргументами Context.CurrentThread == TT_Async. Сам вызов записан как отдельная инструкция.

AST · строки 648–652

```
650 Вызывает check(Context.CurrentThread == TT_Async)
```

<a id="sym-1354916"></a>

## FStaticMeshStreamIn_DDC::DoLoadNewLODsFromDDC

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 654 · function

```
void FStaticMeshStreamIn_DDC::DoLoadNewLODsFromDDC(const FContext & Context)
```

AST · строки 654–663

```
656 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FStaticMeshStreamIn_DDC::DoLoadNewLODsFromDDC"), STAT_StaticMeshStreamInDDC_DoLoadNewLODsFromDDC, STATGROUP_StreamingDetails)
657 Вызывает LoadNewLODsFromDDC(Context)
658 Вызывает check(!TaskSynchronization.GetValue())
660 Вызывает PushTask(Context , CreateResourcesThread, SRA_UPDATE_CALLBACK(DoCreateBuffers) , (EThreadType)Context.CurrentThread, SRA_UPDATE_CALLBACK(DoCancel))
```

<a id="sym-1354917"></a>

## FStaticMeshStreamIn_DDC::DoCreateBuffers

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.cpp, строка 665 · function

```
void FStaticMeshStreamIn_DDC::DoCreateBuffers(const FContext & Context)
```

AST · строки 665–672

```
667 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FStaticMeshStreamIn_DDC::DoCreateBuffers"), STAT_StaticMeshStreamInDDC_DoCreateBuffers, STATGROUP_StreamingDetails)
668 Вызывает CreateBuffers(Context)
670 Вызывает check(!TaskSynchronization.GetValue())
671 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(DoFinishUpdate), TT_None, nullptr)
```

<a id="sym-1354918"></a>

## FStaticMeshUpdateContext::FStaticMeshUpdateContext

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 25 · prototype

```
FStaticMeshUpdateContext::FStaticMeshUpdateContext(const UStaticMesh * InMesh,EThreadType InCurrentThread)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354881)

<a id="sym-1354919"></a>

## FStaticMeshUpdateContext::FStaticMeshUpdateContext

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 27 · prototype

```
FStaticMeshUpdateContext::FStaticMeshUpdateContext(const UStreamableRenderAsset * InMesh,EThreadType InCurrentThread)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354882)

<a id="sym-1354920"></a>

## FStaticMeshUpdateContext::GetCurrentThread

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 29 · function

```
EThreadType FStaticMeshUpdateContext::GetCurrentThread() const
```

AST · строки 29–32

```
31 Возвращает CurrentThread
```

<a id="sym-1354921"></a>

## FStaticMeshUpdate::FStaticMeshUpdate

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 56 · prototype

```
FStaticMeshUpdate::FStaticMeshUpdate(const UStaticMesh * InMesh)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354883)

<a id="sym-1354922"></a>

## FStaticMeshUpdate::Abort

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 58 · function

```
void FStaticMeshUpdate::Abort()
```

AST · строки 58–61

```
60 Вызывает TRenderAssetUpdate<FStaticMeshUpdateContext>::Abort()
```

<a id="sym-1354923"></a>

## FStaticMeshUpdate::~FStaticMeshUpdate

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 65 · prototype

```
FStaticMeshUpdate::~FStaticMeshUpdate()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1354924"></a>

## FStaticMeshStreamIn::FStaticMeshStreamIn

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 71 · prototype

```
FStaticMeshStreamIn::FStaticMeshStreamIn(const UStaticMesh * InMesh,EThreadType CreateResourcesThread)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354890)

<a id="sym-1354925"></a>

## FStaticMeshStreamIn::~FStaticMeshStreamIn

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 73 · prototype

```
FStaticMeshStreamIn::~FStaticMeshStreamIn()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354891)

<a id="sym-1354926"></a>

## FStaticMeshStreamIn::FIntermediateBuffers::CreateFromCPUData

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 89 · prototype

```
void FStaticMeshStreamIn::FIntermediateBuffers::CreateFromCPUData(FRHICommandListBase & RHICmdList,FStaticMeshLODResources & LODResource)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354884)

<a id="sym-1354927"></a>

## FStaticMeshStreamIn::FIntermediateBuffers::TransferBuffers

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 92 · prototype

```
void FStaticMeshStreamIn::FIntermediateBuffers::TransferBuffers(FStaticMeshLODResources & LODResource,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354885)

Комментарий исходника

```
Transfer ownership of buffers to a LOD resource
```

<a id="sym-1354928"></a>

## FStaticMeshStreamIn::FIntermediateRayTracingGeometry::CreateFromCPUData

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 104 · prototype

```
void FStaticMeshStreamIn::FIntermediateRayTracingGeometry::CreateFromCPUData(FRHICommandListBase & RHICmdList,FRayTracingGeometry & RayTracingGeometry)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354886)

<a id="sym-1354929"></a>

## FStaticMeshStreamIn::FIntermediateRayTracingGeometry::SafeRelease

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 106 · prototype

```
void FStaticMeshStreamIn::FIntermediateRayTracingGeometry::SafeRelease()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354887)

<a id="sym-1354930"></a>

## FStaticMeshStreamIn::FIntermediateRayTracingGeometry::TransferRayTracingGeometry

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 108 · prototype

```
void FStaticMeshStreamIn::FIntermediateRayTracingGeometry::TransferRayTracingGeometry(FRayTracingGeometry & RayTracingGeometry,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354888)

<a id="sym-1354931"></a>

## FStaticMeshStreamIn::CreateBuffers

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 113 · prototype

```
void FStaticMeshStreamIn::CreateBuffers(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354892)

Комментарий исходника

```
Create buffers with new LOD data
```

<a id="sym-1354932"></a>

## FStaticMeshStreamIn::DiscardNewLODs

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 116 · prototype

```
void FStaticMeshStreamIn::DiscardNewLODs(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354893)

Комментарий исходника

```
Discard newly streamed-in CPU data
```

<a id="sym-1354933"></a>

## FStaticMeshStreamIn::DoFinishUpdate

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 119 · prototype

```
void FStaticMeshStreamIn::DoFinishUpdate(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354894)

Комментарий исходника

```
Apply the new buffers (if not cancelled) and finish the update process. When cancelled, the intermediate buffers simply gets discarded.
```

<a id="sym-1354934"></a>

## FStaticMeshStreamIn::DoCancel

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 122 · prototype

```
void FStaticMeshStreamIn::DoCancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354895)

Комментарий исходника

```
Discard streamed-in CPU data and intermediate RHI buffers
```

<a id="sym-1354935"></a>

## FStaticMeshStreamOut::FStaticMeshStreamOut

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 142 · prototype

```
FStaticMeshStreamOut::FStaticMeshStreamOut(const UStaticMesh * InMesh,bool InDiscardCPUData)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354896)

<a id="sym-1354936"></a>

## FStaticMeshStreamOut::CheckReferencesAndDiscardCPUData

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 146 · prototype

```
void FStaticMeshStreamOut::CheckReferencesAndDiscardCPUData(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354897)

<a id="sym-1354937"></a>

## FStaticMeshStreamOut::ReleaseRHIBuffers

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 147 · prototype

```
void FStaticMeshStreamOut::ReleaseRHIBuffers(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354898)

<a id="sym-1354938"></a>

## FStaticMeshStreamOut::Cancel

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 149 · prototype

```
void FStaticMeshStreamOut::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354899)

Комментарий исходника

```
Restore
```

<a id="sym-1354939"></a>

## FStaticMeshStreamIn_IO::FStaticMeshStreamIn_IO

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 159 · prototype

```
FStaticMeshStreamIn_IO::FStaticMeshStreamIn_IO(const UStaticMesh * InMesh,bool bHighPrio,EThreadType CreateResourcesThread)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354909)

<a id="sym-1354940"></a>

## FStaticMeshStreamIn_IO::~FStaticMeshStreamIn_IO

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 161 · prototype

```
FStaticMeshStreamIn_IO::~FStaticMeshStreamIn_IO()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1354941"></a>

## FStaticMeshStreamIn_IO::Abort

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 163 · prototype

```
void FStaticMeshStreamIn_IO::Abort()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354901)

<a id="sym-1354942"></a>

## FStaticMeshStreamIn_IO::FCancelIORequestsTask::FCancelIORequestsTask

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 169 · function

```
FStaticMeshStreamIn_IO::FCancelIORequestsTask::FCancelIORequestsTask(FStaticMeshStreamIn_IO * InPendingUpdate)
```

AST · строки 169–171

```
170 Инициализирует — : PendingUpdate(InPendingUpdate)
171 Пустое тело функции.
```

<a id="sym-1354943"></a>

## FStaticMeshStreamIn_IO::FCancelIORequestsTask::DoWork

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 173 · prototype

```
void FStaticMeshStreamIn_IO::FCancelIORequestsTask::DoWork()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354900)

<a id="sym-1354944"></a>

## FStaticMeshStreamIn_IO::FCancelIORequestsTask::GetStatId

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 175 · function

```
TStatId FStaticMeshStreamIn_IO::FCancelIORequestsTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCancelIORequestsTask_StaticMesh, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCancelIORequestsTask_StaticMesh, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1354945"></a>

## FStaticMeshStreamIn_IO::SetIORequest

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 188 · prototype

```
void FStaticMeshStreamIn_IO::SetIORequest(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354902)

Комментарий исходника

```
Create a new async IO request to read in LOD data
```

<a id="sym-1354946"></a>

## FStaticMeshStreamIn_IO::ClearIORequest

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 191 · prototype

```
void FStaticMeshStreamIn_IO::ClearIORequest(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354904)

Комментарий исходника

```
Release IORequest and IOFileHandle. IORequest will be cancelled if still inflight
```

<a id="sym-1354947"></a>

## FStaticMeshStreamIn_IO::ReportIOError

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 194 · prototype

```
void FStaticMeshStreamIn_IO::ReportIOError(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354905)

Комментарий исходника

```
Report IO errors if any.
```

<a id="sym-1354948"></a>

## FStaticMeshStreamIn_IO::SerializeLODData

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 197 · prototype

```
void FStaticMeshStreamIn_IO::SerializeLODData(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354906)

Комментарий исходника

```
Serialize data of new LODs to corresponding FStaticMeshLODResources
```

<a id="sym-1354949"></a>

## FStaticMeshStreamIn_IO::Cancel

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 200 · prototype

```
void FStaticMeshStreamIn_IO::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354907)

Комментарий исходника

```
Cancel and report IO error
```

<a id="sym-1354950"></a>

## FStaticMeshStreamIn_IO::CancelIORequest

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 203 · prototype

```
void FStaticMeshStreamIn_IO::CancelIORequest()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354908)

Комментарий исходника

```
Called by FAsyncCancelIORequestsTask to cancel inflight IO request if any
```

<a id="sym-1354951"></a>

## FStaticMeshStreamIn_IO::DoInitiateIO

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 216 · prototype

```
void FStaticMeshStreamIn_IO::DoInitiateIO(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354910)

<a id="sym-1354952"></a>

## FStaticMeshStreamIn_IO::DoSerializeLODData

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 218 · prototype

```
void FStaticMeshStreamIn_IO::DoSerializeLODData(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354911)

<a id="sym-1354953"></a>

## FStaticMeshStreamIn_IO::DoCreateBuffers

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 220 · prototype

```
void FStaticMeshStreamIn_IO::DoCreateBuffers(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354912)

<a id="sym-1354954"></a>

## FStaticMeshStreamIn_IO::DoCancelIO

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 222 · prototype

```
void FStaticMeshStreamIn_IO::DoCancelIO(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354913)

<a id="sym-1354955"></a>

## FStaticMeshStreamIn_DDC::FStaticMeshStreamIn_DDC

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 229 · prototype

```
FStaticMeshStreamIn_DDC::FStaticMeshStreamIn_DDC(const UStaticMesh * InMesh,EThreadType CreateResourcesThread)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354914)

<a id="sym-1354956"></a>

## FStaticMeshStreamIn_DDC::~FStaticMeshStreamIn_DDC

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 231 · prototype

```
FStaticMeshStreamIn_DDC::~FStaticMeshStreamIn_DDC()
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1354957"></a>

## FStaticMeshStreamIn_DDC::LoadNewLODsFromDDC

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 234 · prototype

```
void FStaticMeshStreamIn_DDC::LoadNewLODsFromDDC(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354915)

<a id="sym-1354958"></a>

## FStaticMeshStreamIn_DDC::DoLoadNewLODsFromDDC

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 238 · prototype

```
void FStaticMeshStreamIn_DDC::DoLoadNewLODsFromDDC(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354916)

Комментарий исходника

```
Load new LOD buffers from DDC and queue a task to create RHI buffers on RT
```

<a id="sym-1354959"></a>

## FStaticMeshStreamIn_DDC::DoCreateBuffers

Source/Runtime/Engine/Private/Streaming/StaticMeshUpdate.h, строка 241 · prototype

```
void FStaticMeshStreamIn_DDC::DoCreateBuffers(const FContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354917)

Комментарий исходника

```
Create RHI buffers for newly streamed-in LODs and queue a task to rename references on RT
```

<a id="sym-1354960"></a>

## FStaticRenderAssetInstanceManager::FTasks::SyncResults

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 10 · function

```
void FStaticRenderAssetInstanceManager::FTasks::SyncResults()
```

Границы Ctags · строки 10–18

```
12 Вызывает RefreshVisibilityTask->TryWork(false)
13 Вызывает NormalizeLightmapTexelFactorTask->TryWork(false)
15 Вызывает RefreshVisibilityTask->TrySync()
16 Вызывает NormalizeLightmapTexelFactorTask->TrySync()
```

<a id="sym-1354961"></a>

## FStaticRenderAssetInstanceManager::FStaticRenderAssetInstanceManager

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 20 · function

```
FStaticRenderAssetInstanceManager::FStaticRenderAssetInstanceManager(RenderAssetInstanceTask::FDoWorkTask & AsyncTask)
```

AST · строки 20–31

```
21 Инициализирует — : DirtyIndex(0)
23 Объявляет — FTasks& Tasks = StateSync.GetTasks();
25 Записывает в Tasks.RefreshVisibilityTask значение new FRefreshVisibilityTask(RenderAssetInstanceTask::FRefreshVisibility::FOnWorkDone::CreateLambda([this](int32 InBeginIndex, int32 InEndIndex){ this->OnRefreshVisibilityDone(InBeginIndex, InEndIndex); }))
26 Вызывает AsyncTask.Add(Tasks.RefreshVisibilityTask.GetReference())
28 Записывает в Tasks.NormalizeLightmapTexelFactorTask значение new FNormalizeLightmapTexelFactorTask()
29 Вызывает AsyncTask.Add(Tasks.NormalizeLightmapTexelFactorTask.GetReference())
```

<a id="sym-1354962"></a>

## FStaticRenderAssetInstanceManager::FStaticRenderAssetInstanceManager::__anona2a894fa0102

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 25 · function

```
FStaticRenderAssetInstanceManager::FStaticRenderAssetInstanceManager::__anona2a894fa0102(int32 InBeginIndex, int32 InEndIndex)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — [this]
25 Вызывает this->OnRefreshVisibilityDone(InBeginIndex, InEndIndex)
```

<a id="sym-1354963"></a>

## FStaticRenderAssetInstanceManager::NormalizeLightmapTexelFactor

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 33 · function

```
void FStaticRenderAssetInstanceManager::NormalizeLightmapTexelFactor()
```

AST · строки 33–43

```
35 Если (!AsyncView)
37   Объявляет — FRenderAssetInstanceState* State = StateSync.SyncAndGetState();
38   Если (State->NumBounds() > 0)
40     Вызывает StateSync.GetTasks().NormalizeLightmapTexelFactorTask->Init(State)
```

<a id="sym-1354964"></a>

## FStaticRenderAssetInstanceManager::OnRefreshVisibilityDone

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 45 · function

```
void FStaticRenderAssetInstanceManager::OnRefreshVisibilityDone(int32 InBeginIndex,int32 InEndIndex)
```

AST · строки 45–52

```
48 Если (InBeginIndex <= DirtyIndex)
50   Записывает в DirtyIndex значение FMath::Max<int32>(InEndIndex, DirtyIndex)
```

<a id="sym-1354965"></a>

## FStaticRenderAssetInstanceManager::Refresh

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 54 · function

```
void FStaticRenderAssetInstanceManager::Refresh(float Percentage)
```

AST · строки 54–64

```
58 Объявляет — FRenderAssetInstanceState* State = StateSync.SyncAndGetState();
59 Если (DirtyIndex < State->NumBounds())
61   Объявляет — const int32 EndIndex = FMath::Min(State->NumBounds(), DirtyIndex + FMath::CeilToInt((float)State->NumBounds() * Percentage));
62   Вызывает StateSync.GetTasks().RefreshVisibilityTask->Init(State, DirtyIndex, EndIndex)
```

<a id="sym-1354966"></a>

## FStaticRenderAssetInstanceManager::CanAddComponent

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 66 · function

```
bool FStaticRenderAssetInstanceManager::CanAddComponent() const
```

Возвращает результат применения оператора ! к AsyncView.

AST · строки 66–69

```
68 Возвращает !AsyncView
```

<a id="sym-1354967"></a>

## FStaticRenderAssetInstanceManager::Add

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 71 · function

```
EAddComponentResult FStaticRenderAssetInstanceManager::Add(const TArray<FRenderAssetInstanceState::FPreAddComponentPayload> & Payloads,TFunctionRef<void (const FRenderAssetInstanceState::FPreAddComponentPayload &,EAddComponentResult)> OnAddFailedFunc)
```

AST · строки 71–79

```
73 Если (!AsyncView)
75   Объявляет — FRenderAssetInstanceState* State = StateSync.SyncAndGetState();
76   Возвращает State->AddComponents(Payloads, OnAddFailedFunc)
78 Возвращает EAddComponentResult::Fail
```

<a id="sym-1354968"></a>

## FStaticRenderAssetInstanceManager::Add

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 81 · function

```
EAddComponentResult FStaticRenderAssetInstanceManager::Add(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,float MaxAllowedUIDensity)
```

AST · строки 81–89

```
83 Если (!AsyncView)
85   Объявляет — FRenderAssetInstanceState* State = StateSync.SyncAndGetState();
86   Возвращает State->AddComponent(Component, LevelContext, MaxAllowedUIDensity)
88 Возвращает EAddComponentResult::Fail
```

<a id="sym-1354969"></a>

## FStaticRenderAssetInstanceManager::Remove

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 91 · function

```
void FStaticRenderAssetInstanceManager::Remove(const IPrimitiveComponent * Component,FRemovedRenderAssetArray * RemovedRenderAssets)
```

AST · строки 91–103

```
93 Объявляет — FRenderAssetInstanceState* State = StateSync.SyncAndGetState();
95 Если (AsyncView)
97   Вызывает State->RemoveComponentReferences(Component)
99 Иначе
101   Вызывает State->RemoveComponent(Component, RemovedRenderAssets)
```

<a id="sym-1354970"></a>

## FStaticRenderAssetInstanceManager::GetAsyncView

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 105 · function

```
const FRenderAssetInstanceView * FStaticRenderAssetInstanceManager::GetAsyncView(bool bCreateIfNull)
```

AST · строки 105–114

```
107 Объявляет — FRenderAssetInstanceState* State = StateSync.SyncAndGetState();
108 Если (!AsyncView && bCreateIfNull)
110   Записывает в AsyncView значение State
112 Записывает в DirtyIndex значение 0
113 Возвращает AsyncView.GetReference()
```

<a id="sym-1354971"></a>

## FStaticRenderAssetInstanceManager::GetAllocatedSize

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 116 · function

```
uint32 FStaticRenderAssetInstanceManager::GetAllocatedSize() const
```

AST · строки 116–120

```
118 Объявляет — const FRenderAssetInstanceState* State = StateSync.GetState();
119 Возвращает State ? (sizeof(FRenderAssetInstanceState) + State->GetAllocatedSize()) : 0
```

<a id="sym-1354972"></a>

## FStaticRenderAssetInstanceManager::OffsetBounds

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.cpp, строка 123 · function

```
void FStaticRenderAssetInstanceManager::OffsetBounds(const FVector & Offset)
```

AST · строки 123–130

```
125 Объявляет — FRenderAssetInstanceState* State = StateSync.SyncAndGetState();
126 Если (State)
128   Вызывает State->OffsetBounds(Offset)
```

<a id="sym-1354973"></a>

## FStaticRenderAssetInstanceManager::FStaticRenderAssetInstanceManager

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 17 · prototype

```
FStaticRenderAssetInstanceManager::FStaticRenderAssetInstanceManager(RenderAssetInstanceTask::FDoWorkTask & AsyncTask)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354961)

Комментарий исходника

```
Contructor.
```

<a id="sym-1354974"></a>

## FStaticRenderAssetInstanceManager::~FStaticRenderAssetInstanceManager

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 18 · function

```
FStaticRenderAssetInstanceManager::~FStaticRenderAssetInstanceManager()
```

Передаёт управление StateSync.Sync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–18

```
18 Вызывает StateSync.Sync()
```

<a id="sym-1354975"></a>

## FStaticRenderAssetInstanceManager::NormalizeLightmapTexelFactor

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 21 · prototype

```
void FStaticRenderAssetInstanceManager::NormalizeLightmapTexelFactor()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354963)

Комментарий исходника

```
Normalize lightmap texel factors, this is ran on an async tasks.
```

<a id="sym-1354976"></a>

## FStaticRenderAssetInstanceManager::CompileElements

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 23 · function

```
int32 FStaticRenderAssetInstanceManager::CompileElements()
```

AST · строки 23–23

```
23 Возвращает StateSync.SyncAndGetState()->CompileElements()
```

<a id="sym-1354977"></a>

## FStaticRenderAssetInstanceManager::CheckRegistrationAndUnpackBounds

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 24 · function

```
int32 FStaticRenderAssetInstanceManager::CheckRegistrationAndUnpackBounds(TArray<const IPrimitiveComponent * > & RemovedComponents)
```

AST · строки 24–24

```
24 Возвращает StateSync.SyncAndGetState()->CheckRegistrationAndUnpackBounds(RemovedComponents)
```

<a id="sym-1354978"></a>

## FStaticRenderAssetInstanceManager::GetRenderAssetIterator

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 25 · function

```
FRenderAssetInstanceState::FRenderAssetIterator FStaticRenderAssetInstanceManager::GetRenderAssetIterator()
```

Границы Ctags · строки 25–25

```
25 Возвращает StateSync.SyncAndGetState()->GetRenderAssetIterator()
```

<a id="sym-1354979"></a>

## FStaticRenderAssetInstanceManager::HasRenderAssetReferences

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 27 · function

```
bool FStaticRenderAssetInstanceManager::HasRenderAssetReferences() const
```

AST · строки 27–27

```
27 Возвращает StateSync.GetState()->NumBounds() > 0
```

<a id="sym-1354980"></a>

## FStaticRenderAssetInstanceManager::IsReferenced

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 30 · function

```
bool FStaticRenderAssetInstanceManager::IsReferenced(const IPrimitiveComponent * Component) const
```

AST · строки 30–30

```
30 Возвращает StateSync.GetState()->HasComponentReferences(Component)
```

<a id="sym-1354981"></a>

## FStaticRenderAssetInstanceManager::ForEachReferencedComponent

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 34 · function

```
void FStaticRenderAssetInstanceManager::ForEachReferencedComponent(CallableT && Callable)
```

AST · строки 34–37

```
36 Вызывает StateSync.GetState()->ForEachReferencedComponent(Forward<CallableT>(Callable))
```

<a id="sym-1354982"></a>

## FStaticRenderAssetInstanceManager::Refresh

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 40 · prototype

```
void FStaticRenderAssetInstanceManager::Refresh(float Percentage)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354965)

Комментарий исходника

```
Refresh component data (bounds, last render time, min and max view distance) - see RenderAssetInstanceView.
```

<a id="sym-1354983"></a>

## FStaticRenderAssetInstanceManager::Add

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 43 · prototype

```
EAddComponentResult FStaticRenderAssetInstanceManager::Add(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,float MaxAllowedUIDensity)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354968)

Комментарий исходника

```
Add a component streaming data, the LevelContext gives support for precompiled data.
```

<a id="sym-1354984"></a>

## FStaticRenderAssetInstanceManager::Add

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 46 · prototype

```
EAddComponentResult FStaticRenderAssetInstanceManager::Add(const TArray<FRenderAssetInstanceState::FPreAddComponentPayload> & Payloads,TFunctionRef<void (const FRenderAssetInstanceState::FPreAddComponentPayload &,EAddComponentResult)> OnAddFailedFunc)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354967)

Комментарий исходника

```
Add a batch of components streaming data.
```

<a id="sym-1354985"></a>

## FStaticRenderAssetInstanceManager::Remove

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 49 · prototype

```
void FStaticRenderAssetInstanceManager::Remove(const IPrimitiveComponent * Component,FRemovedRenderAssetArray * RemovedRenderAssets)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354969)

Комментарий исходника

```
Remove a component, the RemovedRenderAssets is the list of assets not referred anymore.
```

<a id="sym-1354986"></a>

## FStaticRenderAssetInstanceManager::GetAsyncView

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 52 · prototype

```
const FRenderAssetInstanceView * FStaticRenderAssetInstanceManager::GetAsyncView(bool bCreateIfNull)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354970)

Комментарий исходника

```
Return a view of the data that has to be 100% thread safe. The content is allowed to be updated, but not memory must be reallocated.
```

<a id="sym-1354987"></a>

## FStaticRenderAssetInstanceManager::CanAddComponent

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 55 · prototype

```
bool FStaticRenderAssetInstanceManager::CanAddComponent() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354966)

Комментарий исходника

```
Returns whether we can add components to the manager.
```

<a id="sym-1354988"></a>

## FStaticRenderAssetInstanceManager::GetAllocatedSize

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 58 · prototype

```
uint32 FStaticRenderAssetInstanceManager::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354971)

Комментарий исходника

```
Return the size taken for sub-allocation.
```

<a id="sym-1354989"></a>

## FStaticRenderAssetInstanceManager::OffsetBounds

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 61 · prototype

```
void FStaticRenderAssetInstanceManager::OffsetBounds(const FVector & Offset)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354972)

Комментарий исходника

```
Apply specified offset to all cached primitives bounds
```

<a id="sym-1354990"></a>

## FStaticRenderAssetInstanceManager::OnRefreshVisibilityDone

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 65 · prototype

```
void FStaticRenderAssetInstanceManager::OnRefreshVisibilityDone(int32 InBeginIndex,int32 InEndIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354964)

<a id="sym-1354991"></a>

## FStaticRenderAssetInstanceManager::FTasks::~FTasks

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 74 · function

```
FStaticRenderAssetInstanceManager::FTasks::~FTasks()
```

Передаёт управление SyncResults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает SyncResults()
```

<a id="sym-1354992"></a>

## FStaticRenderAssetInstanceManager::FTasks::SyncResults

Source/Runtime/Engine/Private/Streaming/StaticTextureInstanceManager.h, строка 75 · prototype

```
void FStaticRenderAssetInstanceManager::FTasks::SyncResults()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354960)

<a id="sym-1354993"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 39 · prototype

```
CSV_DEFINE_CATEGORY(TextureStreaming,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1354994"></a>

## TrackRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 129 · prototype

```
bool TrackRenderAsset(const FString & AssetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1354995"></a>

## UntrackRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 130 · prototype

```
bool UntrackRenderAsset(const FString & AssetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1354996"></a>

## ListTrackedRenderAssets

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 131 · prototype

```
void ListTrackedRenderAssets(FOutputDevice & Ar,int32 NumTextures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1354997"></a>

## ClampMeshToCameraDistanceSquared

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 136 · function

```
float ClampMeshToCameraDistanceSquared(float MeshToCameraDistanceSquared)
```

AST · строки 136–140

```
139 Возвращает FMath::Max<float>(MeshToCameraDistanceSquared, 0.0f)
```

<a id="sym-1354998"></a>

## __anon1f9cc4070102

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 150 · function

```
__anon1f9cc4070102(const FRemovedRenderAssetArray& RemovedRenderAssets)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [this]
150 Вызывает SetRenderAssetsRemovedTimestamp(RemovedRenderAssets)
```

<a id="sym-1354999"></a>

## FRenderAssetStreamingManager::FRenderAssetStreamingManager

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 147 · function

```
FRenderAssetStreamingManager::FRenderAssetStreamingManager()
```

AST · строки 147–238

```
148 Инициализирует — : CurrentUpdateStreamingRenderAssetIndex(0) , AsyncWork( nullptr ) , DynamicComponentManager([this](const FRemovedRenderAssetArray& RemovedRenderAssets) { SetRenderAssetsRemovedTimestamp(RemovedRenderAssets); }) , CurrentPendingMipCopyRequestIdx(0) , LevelRenderAssetManagersLock(nullptr) , ProcessingStage( 0 ) , NumRenderAssetProcessingStages(5) , bUseDynamicStreaming( false ) , BoostPlayerTextures( 3.0f ) , MemoryMargin(0) , EffectiveStreamingPoolSize(0) , MemoryOverBudget(0) , MaxEverRequired(0) , bPauseRenderAssetStreaming(false) , LastWorldUpdateTime(GIsEditor ? -FLT_MAX : 0) // In editor, visibility is not taken into consideration. , LastWorldUpdateTime_MipCalcTask(LastWorldUpdateTime)
166 Объявляет — int32 TempInt;
167 Вызывает verify( GConfig->GetInt( TEXT("TextureStreaming"), TEXT("MemoryMargin"), TempInt, GEngineIni ) )
168 Записывает в MemoryMargin значение TempInt
170 Вызывает verify( GConfig->GetFloat( TEXT("TextureStreaming"), TEXT("LightmapStreamingFactor"), GLightmapStreamingFactor, GEngineIni ) )
171 Вызывает verify( GConfig->GetFloat( TEXT("TextureStreaming"), TEXT("ShadowmapStreamingFactor"), GShadowmapStreamingFactor, GEngineIni ) )
173 Объявляет — int32 PoolSizeIniSetting = 0;
174 Вызывает GConfig->GetInt(TEXT("TextureStreaming"), TEXT("PoolSize"), PoolSizeIniSetting, GEngineIni)
175 Вызывает GConfig->GetBool(TEXT("TextureStreaming"), TEXT("UseDynamicStreaming"), bUseDynamicStreaming, GEngineIni)
176 Вызывает GConfig->GetFloat( TEXT("TextureStreaming"), TEXT("BoostPlayerTextures"), BoostPlayerTextures, GEngineIni )
177 Вызывает GConfig->GetBool(TEXT("TextureStreaming"), TEXT("NeverStreamOutRenderAssets"), GNeverStreamOutRenderAssets, GEngineIni)
180 Если (FParse::Param(FCommandLine::Get(), TEXT("NeverStreamOutRenderAssets")))
182   Записывает в GNeverStreamOutRenderAssets значение true
184 Если (GIsEditor)
187   Записывает в GNeverStreamOutRenderAssets значение false
189 Если (GNeverStreamOutRenderAssets)
191   Вызывает UE_LOGF(LogContentStreaming, Log, "Textures will NEVER stream out!")
195 Обновляет MemoryMargin операцией *= с 1024 * 1024
197 Цикл — for ( int32 LODGroup=0; LODGroup < TEXTUREGROUP_MAX; ++LODGroup )
199   Объявляет — const TextureGroup TextureLODGroup = (TextureGroup)LODGroup;
200   Объявляет — const FTextureLODGroup& TexGroup = UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings()->GetTextureLODGroup(TextureLODGroup);
201   Записывает в NumStreamedMips_Texture[LODGroup] значение TexGroup.NumStreamedMips
203   Записывает в Settings.HighPriorityLoad_Texture[LODGroup] значение TexGroup.HighPriorityLoad || TextureLODGroup == TEXTUREGROUP_Character || TextureLODGroup == TEXTUREGROUP_CharacterSpecular || TextureLODGroup == TEXTUREGROUP_CharacterNormalMap
207 Вызывает NumStreamedMips_StaticMesh.Empty(1)
208 Вызывает NumStreamedMips_StaticMesh.Add(INT32_MAX)
209 Вызывает NumStreamedMips_SkeletalMesh.Empty(1)
210 Вызывает NumStreamedMips_SkeletalMesh.Add(INT32_MAX)
213 Записывает в GFlushStreamingFunc значение &FlushResourceStreaming
215 Записывает в ProcessingStage значение 0
216 Записывает в AsyncWork значение new FAsyncTask<FRenderAssetStreamingMipCalcTask>(this)
218 Записывает в RenderAssetInstanceAsyncWork значение new RenderAssetInstanceTask::FDoWorkAsyncTask()
220 Если (!FSimpleStreamableAssetManager::IsEnabled())
222   Вызывает DynamicComponentManager.RegisterTasks(RenderAssetInstanceAsyncWork->GetTask())
225 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddRaw(this, &FRenderAssetStreamingManager::OnPreGarbageCollect)
227 Записывает в OnPakFileMounted2Handle значение FCoreDelegates::GetOnPakFileMounted2().AddLambda([this](const IPakFile& PakFile) { InvalidateFileCache(); })
232 Записывает в NewFileAddedDelegateHandle значение FCoreDelegates::NewFileAddedDelegate.AddLambda([this](const FString& FileName) { MarkMountedStateDirty(MakeIoFilenameHash(FileName)); })
237 Вызывает AsyncUnsafeStreamingRenderAssets.Reserve(UE_STREAMINGRENDERASSETS_ARRAY_DEFAULT_RESERVED_SIZE)
```

<a id="sym-1355000"></a>

## FRenderAssetStreamingManager::FRenderAssetStreamingManager::__anon1f9cc4070202

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 228 · function

```
FRenderAssetStreamingManager::FRenderAssetStreamingManager::__anon1f9cc4070202(const IPakFile& PakFile)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [this]
229 Вызывает InvalidateFileCache()
```

