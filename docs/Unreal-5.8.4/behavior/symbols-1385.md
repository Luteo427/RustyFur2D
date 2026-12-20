# Записи 1384001–1385000

[По модулям](README.md) · [Предыдущий том](symbols-1384.md) · [Следующий том](symbols-1386.md)

<a id="sym-1384001"></a>

## FWedgePosition::FindMatchingPositionWegdeIndexes

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 753 · prototype

```
void FWedgePosition::FindMatchingPositionWegdeIndexes(const FVector3f & Position,float ComparisonThreshold,TArray<int32> & OutResults)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348257)

Комментарий исходника

```
Find all wedges index that match exactly the vertex position. OutResult will be empty if there is no match

Position: The reference vertex position use to search the wedges
RefPoints: The array of position that was use when calling FillWedgePosition
RefWedges: The array of wedges that was use when calling FillWedgePosition
OutResults: The wedge indexes that fit the Position parameter
ComparisonThreshold: The threshold use to exactly match the Position. Not use when bExactMatch is false
```

<a id="sym-1384002"></a>

## FWedgePosition::FillWedgePosition

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 759 · prototype

```
void FWedgePosition::FillWedgePosition(FWedgePosition & OutOverlappingPosition,const TArray<FVector3f> & Positions,const TArray<SkeletalMeshImportData::FVertex> Wedges,const TArray<FVector3f> & TargetPositions,float ComparisonThreshold)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348260)

Комментарий исходника

```
Fill the data:
Create the SortedPosition use to find exact match (position)
Create the wedge position octree to find the closest position, we use this when there is no exact match
The targetPositions is use to to max out the octree bounding box to both the source and target geometry
```

<a id="sym-1384003"></a>

## FSkelMeshSection::FSkelMeshSection

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 122 · function

```
FSkelMeshSection::FSkelMeshSection()
```

AST · строки 122–142

```
123 Инициализирует — : MaterialIndex(0) , BaseIndex(0) , NumTriangles(0) , bSelected(false) , bRecomputeTangent(false) , RecomputeTangentsVertexMaskChannel(ESkinVertexColorChannel::None) , bCastShadow(true) , bVisibleInRayTracing(true) , bLegacyClothingSection_DEPRECATED(false) , CorrespondClothSectionIndex_DEPRECATED(-1) , BaseVertexIndex(0) , NumVertices(0) , MaxBoneInfluences(4) , bUse16BitBoneIndex(false) , CorrespondClothAssetIndex(INDEX_NONE) , bDisabled(false) , GenerateUpToLodIndex(INDEX_NONE) , OriginalDataSectionIndex(INDEX_NONE) , ChunkedParentSectionIndex(INDEX_NONE)
142 Пустое тело функции.
```

<a id="sym-1384004"></a>

## FSkelMeshSection::GetNumVertices

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 148 · function

```
int32 FSkelMeshSection::GetNumVertices() const
```

AST · строки 148–153

```
151 Вызывает check(SoftVertices.Num() == 0 || SoftVertices.Num() == NumVertices)
152 Возвращает NumVertices
```

<a id="sym-1384005"></a>

## FSkelMeshSection::GetVertexBufferIndex

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 158 · function

```
int32 FSkelMeshSection::GetVertexBufferIndex() const
```

AST · строки 158–161

```
160 Возвращает BaseVertexIndex
```

<a id="sym-1384006"></a>

## FSkelMeshSection::HasClothingData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 166 · function

```
bool FSkelMeshSection::HasClothingData() const
```

AST · строки 166–170

```
168 Объявляет — constexpr int32 ClothLODBias = 0;
169 Возвращает ClothMappingDataLODs.Num() && ClothMappingDataLODs[ClothLODBias].Num()
```

<a id="sym-1384007"></a>

## FSkelMeshSection::CalcMaxBoneInfluences

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 175 · prototype

```
void FSkelMeshSection::CalcMaxBoneInfluences()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351148)

Комментарий исходника

```
Calculate max # of bone influences used by this skel mesh section
```

<a id="sym-1384008"></a>

## FSkelMeshSection::GetMaxBoneInfluences

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 177 · function

```
int32 FSkelMeshSection::GetMaxBoneInfluences() const
```

AST · строки 177–180

```
179 Возвращает MaxBoneInfluences
```

<a id="sym-1384009"></a>

## FSkelMeshSection::CalcUse16BitBoneIndex

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 185 · prototype

```
void FSkelMeshSection::CalcUse16BitBoneIndex()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351149)

Комментарий исходника

```
Calculate if this skel mesh section needs 16-bit bone indices
```

<a id="sym-1384010"></a>

## FSkelMeshSection::Use16BitBoneIndex

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 187 · function

```
bool FSkelMeshSection::Use16BitBoneIndex() const
```

AST · строки 187–190

```
189 Возвращает bUse16BitBoneIndex
```

<a id="sym-1384011"></a>

## FSkelMeshSection::DeclareCustomVersions

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 194 · prototype

```
void FSkelMeshSection::DeclareCustomVersions(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351151)

<a id="sym-1384012"></a>

## FSkelMeshSourceSectionUserData::FSkelMeshSourceSectionUserData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 248 · function

```
FSkelMeshSourceSectionUserData::FSkelMeshSourceSectionUserData()
```

AST · строки 248–256

```
249 Инициализирует — : bRecomputeTangent(false) , RecomputeTangentsVertexMaskChannel(ESkinVertexColorChannel::None) , bCastShadow(true) , bVisibleInRayTracing(true) , CorrespondClothAssetIndex(INDEX_NONE) , bDisabled(false) , GenerateUpToLodIndex(INDEX_NONE)
256 Пустое тело функции.
```

<a id="sym-1384013"></a>

## FSkelMeshSourceSectionUserData::HasClothingData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 261 · function

```
bool FSkelMeshSourceSectionUserData::HasClothingData() const
```

AST · строки 261–264

```
263 Возвращает (ClothingData.AssetGuid.IsValid())
```

<a id="sym-1384014"></a>

## FSkelMeshSourceSectionUserData::GetSourceSectionUserData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 266 · function

```
FSkelMeshSourceSectionUserData & FSkelMeshSourceSectionUserData::GetSourceSectionUserData(TMap<int32,FSkelMeshSourceSectionUserData> & UserSectionsData,const FSkelMeshSection & Section)
```

Границы Ctags · строки 266–285

```
268 Объявляет — FSkelMeshSourceSectionUserData* UserSectionData = UserSectionsData.Find(Section.OriginalDataSectionIndex);
269 Если (!UserSectionData)
272   Записывает в UserSectionData значение &UserSectionsData.Add(Section.OriginalDataSectionIndex)
273   Записывает в UserSectionData->bCastShadow значение Section.bCastShadow
274   Записывает в UserSectionData->bVisibleInRayTracing значение Section.bVisibleInRayTracing
275   Записывает в UserSectionData->bDisabled значение Section.bDisabled
276   Записывает в UserSectionData->bRecomputeTangent значение Section.bRecomputeTangent
277   Записывает в UserSectionData->RecomputeTangentsVertexMaskChannel значение Section.RecomputeTangentsVertexMaskChannel
278   Записывает в UserSectionData->GenerateUpToLodIndex значение Section.GenerateUpToLodIndex
279   Записывает в UserSectionData->CorrespondClothAssetIndex значение Section.CorrespondClothAssetIndex
280   Записывает в UserSectionData->ClothingData.AssetGuid значение Section.ClothingData.AssetGuid
281   Записывает в UserSectionData->ClothingData.AssetLodIndex значение Section.ClothingData.AssetLodIndex
283 Вызывает check(UserSectionData)
284 Возвращает *UserSectionData
```

<a id="sym-1384015"></a>

## FSkeletalMeshLODModel::GetRawPointIndices

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 342 · function

```
const TArray<uint32> & FSkeletalMeshLODModel::GetRawPointIndices() const
```

Границы Ctags · строки 342–345

```
344 Возвращает RawPointIndices2
```

<a id="sym-1384016"></a>

## FSkeletalMeshLODModel::GetRawPointIndices

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 348 · function

```
TArray<uint32> & FSkeletalMeshLODModel::GetRawPointIndices()
```

Границы Ctags · строки 348–351

```
350 Возвращает RawPointIndices2
```

<a id="sym-1384017"></a>

## FSkeletalMeshLODModel::GetRawSkeletalMeshBulkData_DEPRECATED

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 354 · function

```
FRawSkeletalMeshBulkData & FSkeletalMeshLODModel::GetRawSkeletalMeshBulkData_DEPRECATED()
```

Границы Ctags · строки 354–357

```
356 Возвращает RawSkeletalMeshBulkData_DEPRECATED
```

<a id="sym-1384018"></a>

## FSkeletalMeshLODModel::FSkeletalMeshLODModel

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 365 · function

```
FSkeletalMeshLODModel::FSkeletalMeshLODModel()
```

AST · строки 365–378

```
366 Инициализирует — : NumVertices(0) , NumTexCoords(0) , MaxImportVertex(-1) , RawSkeletalMeshBulkDataID(TEXT("")) , bIsBuildDataAvailable(false) , bIsRawSkeletalMeshBulkDataEmpty(true) , BuildStringID(TEXT(""))
375 Записывает в RawSkeletalMeshBulkDataID значение FGuid().ToString()
377 Записывает в BulkDataReadMutex значение new FCriticalSection()
```

<a id="sym-1384019"></a>

## FSkeletalMeshLODModel::~FSkeletalMeshLODModel

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 380 · function

```
FSkeletalMeshLODModel::~FSkeletalMeshLODModel()
```

AST · строки 380–388

```
383 Если (BulkDataReadMutex != nullptr)
385   Операция — delete BulkDataReadMutex
386   Записывает в BulkDataReadMutex значение nullptr
```

<a id="sym-1384020"></a>

## FSkeletalMeshLODModel::FSkeletalMeshLODModel

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 390 · function

```
FSkeletalMeshLODModel::FSkeletalMeshLODModel(FSkeletalMeshLODModel && InOther)
```

AST · строки 390–411

```
392 Записывает в Sections значение MoveTemp(InOther.Sections)
393 Записывает в UserSectionsData значение MoveTemp(InOther.UserSectionsData)
394 Записывает в NumVertices значение InOther.NumVertices
395 Записывает в NumTexCoords значение InOther.NumTexCoords
396 Записывает в IndexBuffer значение MoveTemp(InOther.IndexBuffer)
397 Записывает в ActiveBoneIndices значение MoveTemp(InOther.ActiveBoneIndices)
398 Записывает в RequiredBones значение MoveTemp(InOther.RequiredBones)
399 Записывает в SkinWeightProfiles значение MoveTemp(InOther.SkinWeightProfiles)
400 Записывает в VertexAttributes значение MoveTemp(InOther.VertexAttributes)
401 Записывает в MeshToImportVertexMap значение MoveTemp(InOther.MeshToImportVertexMap)
402 Записывает в MaxImportVertex значение InOther.MaxImportVertex
403 Записывает в RawSkeletalMeshBulkDataID значение MoveTemp(InOther.RawSkeletalMeshBulkDataID)
404 Записывает в bIsBuildDataAvailable значение InOther.bIsBuildDataAvailable
405 Записывает в bIsRawSkeletalMeshBulkDataEmpty значение InOther.bIsRawSkeletalMeshBulkDataEmpty
406 Записывает в ImportedMeshInfos значение MoveTemp(InOther.ImportedMeshInfos)
407 Записывает в RawPointIndices2 значение MoveTemp(InOther.RawPointIndices2)
408 Записывает в BulkDataReadMutex значение InOther.BulkDataReadMutex
409 Записывает в InOther.BulkDataReadMutex значение nullptr
410 Записывает в BuildStringID значение InOther.BuildStringID
```

<a id="sym-1384021"></a>

## FSkeletalMeshLODModel::Empty

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 414 · function

```
void FSkeletalMeshLODModel::Empty()
```

AST · строки 414–419

```
416 Объявляет — FCriticalSection* BackupBulkDataReadMutex = BulkDataReadMutex;
417 Записывает в *this значение FSkeletalMeshLODModel()
418 Записывает в BulkDataReadMutex значение BackupBulkDataReadMutex
```

<a id="sym-1384022"></a>

## FSkeletalMeshLODModel::FSkelMeshImportedMeshInfo::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 430 · function

```
void FSkeletalMeshLODModel::FSkelMeshImportedMeshInfo::Serialize(FArchive & Ar)
```

AST · строки 430–435

```
432 Операция — Ar << Name
433 Операция — Ar << NumVertices
434 Операция — Ar << StartImportedVertex
```

<a id="sym-1384023"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 437 · function

```
FArchive & operator <<(FArchive & Ar,FSkelMeshImportedMeshInfo & Info)
```

Границы Ctags · строки 437–441

```
439 Вызывает Info.Serialize(Ar)
440 Возвращает Ar
```

<a id="sym-1384024"></a>

## FSkeletalMeshLODModel::operator =

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 462 · prototype

```
FSkeletalMeshLODModel & FSkeletalMeshLODModel::operator =(const FSkeletalMeshLODModel & Other)
```

Явное объявление · строки 462–462

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1384025"></a>

## FSkeletalMeshLODModel::FSkeletalMeshLODModel

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 466 · prototype

```
FSkeletalMeshLODModel::FSkeletalMeshLODModel(const FSkeletalMeshLODModel & Other)
```

Явное объявление · строки 466–466

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384026"></a>

## FSkeletalMeshLODModel::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 477 · prototype

```
void FSkeletalMeshLODModel::Serialize(FArchive & Ar,UObject * Owner,int32 Idx)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351156)

Комментарий исходника

```
Special serialize function passing the owning UObject along as required by FUnytpedBulkData
serialization.

@param	Ar		Archive to serialize with
@param	Owner	UObject this structure is serialized within
@param	Idx		Index of current array entry being serialized
```

<a id="sym-1384027"></a>

## FSkeletalMeshLODModel::DeclareCustomVersions

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 478 · prototype

```
void FSkeletalMeshLODModel::DeclareCustomVersions(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351157)

<a id="sym-1384028"></a>

## FSkeletalMeshLODModel::GetVertices

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 485 · prototype

```
void FSkeletalMeshLODModel::GetVertices(TArray<FSoftSkinVertex> & Vertices,const FSkeletalMeshUnifiedBoneIndices * UnifiedBoneIndices=nullptr) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351159)

Комментарий исходника

```
Fill array with vertex position and tangent data from skel mesh chunks.

@param Vertices Array to fill.
```

<a id="sym-1384029"></a>

## FSkeletalMeshLODModel::GetClothMappingData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 492 · prototype

```
void FSkeletalMeshLODModel::GetClothMappingData(TArray<FMeshToMeshVertData> & MappingData,TArray<FClothBufferIndexMapping> & OutClothIndexMapping) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351160)

Комментарий исходника

```
Fill array with APEX cloth mapping data.

@param MappingData Array to fill.
```

<a id="sym-1384030"></a>

## FSkeletalMeshLODModel::GetSectionFromVertexIndex

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 497 · prototype

```
void FSkeletalMeshLODModel::GetSectionFromVertexIndex(int32 InVertIndex,int32 & OutSectionIndex,int32 & OutVertIndex) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351158)

Комментарий исходника

```
Utility for finding the section that a particular vertex is in.
```

<a id="sym-1384031"></a>

## FSkeletalMeshLODModel::HasClothData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 502 · prototype

```
bool FSkeletalMeshLODModel::HasClothData() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351162)

Комментарий исходника

```
@return true if any chunks have cloth data.
```

<a id="sym-1384032"></a>

## FSkeletalMeshLODModel::NumNonClothingSections

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 504 · prototype

```
int32 FSkeletalMeshLODModel::NumNonClothingSections() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351163)

<a id="sym-1384033"></a>

## FSkeletalMeshLODModel::GetNumNonClothingVertices

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 506 · prototype

```
int32 FSkeletalMeshLODModel::GetNumNonClothingVertices() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351164)

<a id="sym-1384034"></a>

## FSkeletalMeshLODModel::GetNonClothVertices

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 514 · prototype

```
void FSkeletalMeshLODModel::GetNonClothVertices(TArray<FSoftSkinVertex> & OutVertices,const FSkeletalMeshUnifiedBoneIndices * UnifiedBoneIndices=nullptr) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351165)

Комментарий исходника

```
Similar to GetVertices but ignores vertices from clothing sections
to avoid getting duplicate vertices from clothing sections if not needed

@param OutVertices Array to fill
```

<a id="sym-1384035"></a>

## FSkeletalMeshLODModel::GetMaxBoneInfluences

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 516 · prototype

```
int32 FSkeletalMeshLODModel::GetMaxBoneInfluences() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351166)

<a id="sym-1384036"></a>

## FSkeletalMeshLODModel::DoSectionsUse16BitBoneIndex

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 517 · prototype

```
bool FSkeletalMeshLODModel::DoSectionsUse16BitBoneIndex() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351167)

<a id="sym-1384037"></a>

## FSkeletalMeshLODModel::GetResourceSizeEx

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 519 · prototype

```
void FSkeletalMeshLODModel::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351161)

<a id="sym-1384038"></a>

## FSkeletalMeshLODModel::SyncronizeUserSectionsDataArray

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 524 · prototype

```
void FSkeletalMeshLODModel::SyncronizeUserSectionsDataArray(bool bResetNonUsedSection=false)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351168)

Комментарий исходника

```
Make sure user section data is present for every original sections
```

<a id="sym-1384039"></a>

## FSkeletalMeshLODModel::FThreadSafeBuildStringID::FThreadSafeBuildStringID

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 533 · prototype

```
FSkeletalMeshLODModel::FThreadSafeBuildStringID::FThreadSafeBuildStringID()
```

Явное объявление · строки 533–533

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1384040"></a>

## FSkeletalMeshLODModel::FThreadSafeBuildStringID::FThreadSafeBuildStringID

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 534 · function

```
FSkeletalMeshLODModel::FThreadSafeBuildStringID::FThreadSafeBuildStringID(const TCHAR * InText)
```

AST · строки 534–537

```
535 Инициализирует — : BuildStringID(InText)
536 Пустое тело функции.
```

<a id="sym-1384041"></a>

## FSkeletalMeshLODModel::FThreadSafeBuildStringID::FThreadSafeBuildStringID

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 539 · function

```
FSkeletalMeshLODModel::FThreadSafeBuildStringID::FThreadSafeBuildStringID(const FThreadSafeBuildStringID & Other)
```

AST · строки 539–544

```
541 Объявляет — UE::TUniqueLock OtherLock(Other.Mutex);
542 Объявляет — UE::TUniqueLock Lock(Mutex);
543 Записывает в BuildStringID значение Other.BuildStringID
```

<a id="sym-1384042"></a>

## FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator =

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 546 · function

```
FThreadSafeBuildStringID & FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator =(const FThreadSafeBuildStringID & Other)
```

Границы Ctags · строки 546–555

```
548 Если (&Other != this)
550   Объявляет — UE::TUniqueLock OtherLock(Other.Mutex);
551   Объявляет — UE::TUniqueLock Lock(Mutex);
552   Записывает в BuildStringID значение Other.BuildStringID
554 Возвращает *this
```

<a id="sym-1384043"></a>

## FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator ==

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 557 · function

```
bool FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator ==(const FString & Other) const
```

AST · строки 557–561

```
559 Объявляет — UE::TUniqueLock Lock(Mutex);
560 Возвращает BuildStringID == Other
```

<a id="sym-1384044"></a>

## FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator ==

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 563 · function

```
bool FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator ==(const FThreadSafeBuildStringID & Other) const
```

AST · строки 563–573

```
565 Если (&Other == this)
567   Возвращает true
570 Объявляет — UE::TUniqueLock OtherLock(Other.Mutex);
571 Объявляет — UE::TUniqueLock Lock(Mutex);
572 Возвращает BuildStringID == Other.BuildStringID
```

<a id="sym-1384045"></a>

## FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator =

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 575 · function

```
void FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator =(const FString & Other)
```

AST · строки 575–579

```
577 Объявляет — UE::TUniqueLock Lock(Mutex);
578 Записывает в BuildStringID значение Other
```

<a id="sym-1384046"></a>

## FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator FString

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 581 · function

```
FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator FString() const
```

Границы Ctags · строки 581–585

```
583 Объявляет — UE::TUniqueLock Lock(Mutex);
584 Возвращает BuildStringID
```

<a id="sym-1384047"></a>

## FSkeletalMeshLODModel::FThreadSafeBuildStringID::FThreadSafeBuildStringID

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 587 · prototype

```
FSkeletalMeshLODModel::FThreadSafeBuildStringID::FThreadSafeBuildStringID(FThreadSafeBuildStringID &&)
```

Явное объявление · строки 587–587

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384048"></a>

## FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator =

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 588 · prototype

```
FThreadSafeBuildStringID & FSkeletalMeshLODModel::FThreadSafeBuildStringID::operator =(FThreadSafeBuildStringID &&)
```

Явное объявление · строки 588–588

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1384049"></a>

## FSkeletalMeshLODModel::GetLODModelDeriveDataKey

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 599 · prototype

```
FString FSkeletalMeshLODModel::GetLODModelDeriveDataKey() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351169)

Комментарий исходника

```
Build a derive data key with the user section data (UserSectionsData) and the original bulk data
```

<a id="sym-1384050"></a>

## FSkeletalMeshLODModel::UpdateChunkedSectionInfo

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 605 · prototype

```
void FSkeletalMeshLODModel::UpdateChunkedSectionInfo(const FString & SkeletalMeshName)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351170)

Комментарий исходника

```
This function will update the chunked information for each section. Only old data before the 
skeletal mesh build refactor should need to call this function.
```

<a id="sym-1384051"></a>

## FSkeletalMeshLODModel::CopyStructure

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 612 · prototype

```
void FSkeletalMeshLODModel::CopyStructure(FSkeletalMeshLODModel * Destination,const FSkeletalMeshLODModel * Source)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351171)

Комментарий исходника

```
Copy one structure to the other, make sure all bulk data is unlock and the data can be read before copying.

It also use a private mutex to make sure it's thread safe to copy the same source multiple time in multiple thread.
```

<a id="sym-1384052"></a>

## FSkeletalMeshLODModel::CreateCopy

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 618 · function

```
FSkeletalMeshLODModel * FSkeletalMeshLODModel::CreateCopy(const FSkeletalMeshLODModel * Other)
```

AST · строки 618–623

```
620 Объявляет — FSkeletalMeshLODModel* Destination = new FSkeletalMeshLODModel();
621 Вызывает FSkeletalMeshLODModel::CopyStructure(Destination, Other)
622 Возвращает Destination
```

<a id="sym-1384053"></a>

## FSkeletalMeshLODModel::GetMeshDescription

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODModel.h, строка 629 · prototype

```
void FSkeletalMeshLODModel::GetMeshDescription(const USkeletalMesh * InSkeletalMesh,const int32 InLODIndex,FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351172)

Комментарий исходника

```
Fills in a representation of this model into the given mesh description object. Existing
mesh description data is emptied.
```

<a id="sym-1384054"></a>

## FSkelMeshRenderSection::FSkelMeshRenderSection

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 91 · function

```
FSkelMeshRenderSection::FSkelMeshRenderSection()
```

AST · строки 91–105

```
92 Инициализирует — : MaterialIndex(0) , BaseIndex(0) , NumTriangles(0) , bRecomputeTangent(false) , bCastShadow(true) , bVisibleInRayTracing(true) , bUnifiedBoneMap(false) , RecomputeTangentsVertexMaskChannel(ESkinVertexColorChannel::None) , BaseVertexIndex(0) , NumVertices(0) , MaxBoneInfluences(4) , CorrespondClothAssetIndex(-1) , bDisabled(false)
105 Пустое тело функции.
```

<a id="sym-1384055"></a>

## FSkelMeshRenderSection::HasUnifiedBoneMap

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 107 · function

```
bool FSkelMeshRenderSection::HasUnifiedBoneMap() const
```

AST · строки 107–110

```
109 Возвращает bUnifiedBoneMap
```

<a id="sym-1384056"></a>

## FSkelMeshRenderSection::HasClothingData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 112 · function

```
bool FSkelMeshRenderSection::HasClothingData() const
```

AST · строки 112–116

```
114 Объявляет — constexpr int32 ClothLODBias = 0;
115 Возвращает ClothMappingDataLODs.Num() && ClothMappingDataLODs[ClothLODBias].Num()
```

<a id="sym-1384057"></a>

## FSkelMeshRenderSection::GetVertexBufferIndex

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 118 · function

```
int32 FSkelMeshRenderSection::GetVertexBufferIndex() const
```

AST · строки 118–121

```
120 Возвращает BaseVertexIndex
```

<a id="sym-1384058"></a>

## FSkelMeshRenderSection::GetNumVertices

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 123 · function

```
int32 FSkelMeshRenderSection::GetNumVertices() const
```

AST · строки 123–126

```
125 Возвращает NumVertices
```

<a id="sym-1384059"></a>

## FSkelMeshRenderSection::IsValid

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 128 · function

```
bool FSkelMeshRenderSection::IsValid() const
```

AST · строки 128–131

```
130 Возвращает NumTriangles > 0 && !bDisabled
```

<a id="sym-1384060"></a>

## FSkeletalMeshLODRenderData::InitResources

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 201 · prototype

```
void FSkeletalMeshLODRenderData::InitResources(bool bNeedsVertexColors,int32 LODIndex,USkinnedAsset * Owner)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351179)

Комментарий исходника

```
Initialize the LOD's render resources.

@param Parent Parent mesh
```

<a id="sym-1384061"></a>

## FSkeletalMeshLODRenderData::InitMorphResources

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 203 · prototype

```
void FSkeletalMeshLODRenderData::InitMorphResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351178)

<a id="sym-1384062"></a>

## FSkeletalMeshLODRenderData::ReleaseResources

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 208 · prototype

```
void FSkeletalMeshLODRenderData::ReleaseResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351180)

Комментарий исходника

```
Releases the LOD's render resources.
```

<a id="sym-1384063"></a>

## FSkeletalMeshLODRenderData::ReleaseCPUResources

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 213 · prototype

```
void FSkeletalMeshLODRenderData::ReleaseCPUResources(bool bForStreaming=false)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351184)

Комментарий исходника

```
Releases the LOD's CPU render resources.
```

<a id="sym-1384064"></a>

## FSkeletalMeshLODRenderData::FSkeletalMeshLODRenderData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 216 · function

```
FSkeletalMeshLODRenderData::FSkeletalMeshLODRenderData(bool bAddRef=true)
```

AST · строки 216–226

```
217 Инициализирует — : BuffersSize(0) , bStreamedDataInlined(true) , bIsLODOptional(false) , bIsDataReady(false)
222 Если (bAddRef)
224   Вызывает AddRef()
```

<a id="sym-1384065"></a>

## FSkeletalMeshLODRenderData::~FSkeletalMeshLODRenderData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 229 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSkeletalMeshLODRenderData::~FSkeletalMeshLODRenderData()
```

AST · строки 229–232

```
231 Вызывает check(GetRefCount() == 0)
```

<a id="sym-1384066"></a>

## FSkeletalMeshLODRenderData::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 244 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FSkeletalMeshLODRenderData::Serialize(FArchive & Ar,UObject * Owner,int32 Idx)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351198)

Комментарий исходника

```
Special serialize function passing the owning UObject along as required by FUnytpedBulkData
serialization.

@param	Ar		Archive to serialize with
@param	Owner	UObject this structure is serialized within
@param	Idx		Index of current array entry being serialized
```

<a id="sym-1384067"></a>

## FSkeletalMeshLODRenderData::SerializeStreamedData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 252 · prototype

```
void FSkeletalMeshLODRenderData::SerializeStreamedData(FArchive & Ar,USkinnedAsset * Owner,int32 LODIdx,uint8 ClassStripFlags,bool bNeedsCPUAccess,bool bForceKeepCPUResources)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351196)

Комментарий исходника

```
Serialize the portion of data that might be streamed
@param bNeedsCPUAcces - Whether something requires keeping CPU copy of resources (see ShouldKeepCPUResources)
@param bForceKeepCPUResources - Whether we want to force keeping CPU resources
@return Size of streamed LOD data in bytes
```

<a id="sym-1384068"></a>

## FSkeletalMeshLODRenderData::SerializeAvailabilityInfo

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 254 · prototype

```
void FSkeletalMeshLODRenderData::SerializeAvailabilityInfo(FArchive & Ar,int32 LODIdx,bool bHasAdjacencyData,bool bNeedsCPUAccess)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351197)

<a id="sym-1384069"></a>

## FSkeletalMeshLODRenderData::FBuildSettings::FBuildSettings

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 260 · function

```
FSkeletalMeshLODRenderData::FBuildSettings::FBuildSettings()
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-1384070"></a>

## FSkeletalMeshLODRenderData::BuildFromLODModel

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 273 · prototype

```
void FSkeletalMeshLODRenderData::BuildFromLODModel(const FSkeletalMeshLODModel * InLODModel,TConstArrayView<FSkeletalMeshVertexAttributeInfo> InVertexAttributeInfos={},const FBuildSettings & InBuildSettings=FBuildSettings{} )
```

[Разбор связанной реализации](symbols-1352.md#sym-1351183)

Комментарий исходника

```
Initialize render data (e.g. vertex buffers) from model info
@param InLODModel The model to build the render data from.
@param InVertexAttributeInfos The vertex attributes to possibly include and their stored data type.
@param InBuildSettings Forwards relevant settings from LodInfo, See ESkeletalMeshVertexFlags.
```

<a id="sym-1384071"></a>

## FSkeletalMeshLODRenderData::HasUnifiedBoneMap

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 280 · function

```
bool FSkeletalMeshLODRenderData::HasUnifiedBoneMap() const
```

AST · строки 280–283

```
282 Возвращает !UnifiedBoneMap.IsEmpty()
```

<a id="sym-1384072"></a>

## FSkeletalMeshLODRenderData::GetUnifiedBoneMap

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 285 · function

```
TConstArrayView<FBoneIndexType> FSkeletalMeshLODRenderData::GetUnifiedBoneMap() const
```

AST · строки 285–288

```
287 Возвращает UnifiedBoneMap
```

<a id="sym-1384073"></a>

## FSkeletalMeshLODRenderData::GetNumVertices

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 290 · function

```
uint32 FSkeletalMeshLODRenderData::GetNumVertices() const
```

AST с фрагментами · строки 290–297

```
292 Фрагмент с неоднозначным синтаксисом — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::TScopeLock Lock(RenderDataMutex); PRAGMA_ENABLE_DEPRECATION_WARNINGS return StaticVertexBuffers.PositionVertexBuffer.GetNumVertices()
296 Операция — ;
```

<a id="sym-1384074"></a>

## FSkeletalMeshLODRenderData::GetVertexBufferMaxBoneInfluences

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 299 · function

```
uint32 FSkeletalMeshLODRenderData::GetVertexBufferMaxBoneInfluences() const
```

Возвращает результат SkinWeightVertexBuffer.GetMaxBoneInfluences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает SkinWeightVertexBuffer.GetMaxBoneInfluences()
```

<a id="sym-1384075"></a>

## FSkeletalMeshLODRenderData::DoesVertexBufferUse16BitBoneIndex

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 304 · function

```
bool FSkeletalMeshLODRenderData::DoesVertexBufferUse16BitBoneIndex() const
```

Возвращает результат SkinWeightVertexBuffer.Use16BitBoneIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает SkinWeightVertexBuffer.Use16BitBoneIndex()
```

<a id="sym-1384076"></a>

## FSkeletalMeshLODRenderData::GetNumTexCoords

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 309 · function

```
uint32 FSkeletalMeshLODRenderData::GetNumTexCoords() const
```

Возвращает результат StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords()
```

<a id="sym-1384077"></a>

## FSkeletalMeshLODRenderData::GetSkinWeightVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 315 · function

```
FSkinWeightVertexBuffer * FSkeletalMeshLODRenderData::GetSkinWeightVertexBuffer()
```

AST · строки 315–319

```
317 Объявляет — FSkinWeightVertexBuffer* OverrideBuffer = SkinWeightProfilesData.GetDefaultOverrideBuffer();
318 Возвращает OverrideBuffer != nullptr ? OverrideBuffer : &SkinWeightVertexBuffer
```

<a id="sym-1384078"></a>

## FSkeletalMeshLODRenderData::GetSkinWeightVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 322 · function

```
const FSkinWeightVertexBuffer * FSkeletalMeshLODRenderData::GetSkinWeightVertexBuffer() const
```

AST · строки 322–326

```
324 Объявляет — FSkinWeightVertexBuffer* OverrideBuffer = SkinWeightProfilesData.GetDefaultOverrideBuffer();
325 Возвращает OverrideBuffer != nullptr ? OverrideBuffer : &SkinWeightVertexBuffer
```

<a id="sym-1384079"></a>

## FSkeletalMeshLODRenderData::GetSkinWeightProfileVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 328 · prototype

```
FSkinWeightVertexBuffer * FSkeletalMeshLODRenderData::GetSkinWeightProfileVertexBuffer(const FSkinWeightProfileStack & InProfileStack)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351201)

<a id="sym-1384080"></a>

## FSkeletalMeshLODRenderData::GetTotalFaces

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 331 · prototype

```
int32 FSkeletalMeshLODRenderData::GetTotalFaces() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351202)

Комментарий исходника

```
Utility function for returning total number of faces in this LOD.
```

<a id="sym-1384081"></a>

## FSkeletalMeshLODRenderData::HasClothData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 336 · prototype

```
bool FSkeletalMeshLODRenderData::HasClothData() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351203)

Комментарий исходника

```
@return true if any chunks have cloth data.
```

<a id="sym-1384082"></a>

## FSkeletalMeshLODRenderData::GetSectionFromVertexIndex

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 339 · prototype

```
void FSkeletalMeshLODRenderData::GetSectionFromVertexIndex(int32 InVertIndex,int32 & OutSectionIndex,int32 & OutVertIndex) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351204)

Комментарий исходника

```
Utility for finding the section that a particular vertex is in.
```

<a id="sym-1384083"></a>

## FSkeletalMeshLODRenderData::GetResourceSizeEx

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 344 · prototype

```
void FSkeletalMeshLODRenderData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351185)

Комментарий исходника

```
Get Resource Size
```

<a id="sym-1384084"></a>

## FSkeletalMeshLODRenderData::GetCPUAccessMemoryOverhead

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 347 · prototype

```
SIZE_T FSkeletalMeshLODRenderData::GetCPUAccessMemoryOverhead() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351186)

Комментарий исходника

```
Get the estimated memory overhead of buffers marked as NeedsCPUAccess.
```

<a id="sym-1384085"></a>

## FSkeletalMeshLODRenderData::FindSectionIndex

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 351 · prototype

```
uint32 FSkeletalMeshLODRenderData::FindSectionIndex(const FSkelMeshRenderSection & Section) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351200)

Комментарий исходника

```
O(1)
@return -1 if not found
```

<a id="sym-1384086"></a>

## FSkeletalMeshLODRenderData::NumNonClothingSections

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 353 · prototype

```
int32 FSkeletalMeshLODRenderData::NumNonClothingSections() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351199)

<a id="sym-1384087"></a>

## FSkeletalMeshLODRenderData::IncrementMemoryStats

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 355 · prototype

```
void FSkeletalMeshLODRenderData::IncrementMemoryStats(bool bNeedsVertexColors)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351181)

<a id="sym-1384088"></a>

## FSkeletalMeshLODRenderData::DecrementMemoryStats

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 356 · prototype

```
void FSkeletalMeshLODRenderData::DecrementMemoryStats()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351182)

<a id="sym-1384089"></a>

## FSkeletalMeshLODRenderData::ShouldForceKeepCPUResources

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 358 · prototype

```
bool FSkeletalMeshLODRenderData::ShouldForceKeepCPUResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351191)

<a id="sym-1384090"></a>

## FSkeletalMeshLODRenderData::ShouldKeepCPUResources

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 359 · prototype

```
bool FSkeletalMeshLODRenderData::ShouldKeepCPUResources(const USkinnedAsset * SkinnedAsset,int32 LODIdx,bool bForceKeep)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351192)

<a id="sym-1384091"></a>

## FSkeletalMeshLODRenderData::IsDataReady

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 366 · function

```
bool FSkeletalMeshLODRenderData::IsDataReady() const
```

Возвращает результат bIsDataReady.Load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает bIsDataReady.Load()
```

<a id="sym-1384092"></a>

## FSkeletalMeshLODRenderData::GenerateClassStripFlags

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 375 · prototype

```
uint8 FSkeletalMeshLODRenderData::GenerateClassStripFlags(FArchive & Ar,const USkinnedAsset * OwnerMesh,int32 LODIdx)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351187)

<a id="sym-1384093"></a>

## FSkeletalMeshLODRenderData::IsLODCookedOut

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 377 · prototype

```
bool FSkeletalMeshLODRenderData::IsLODCookedOut(const ITargetPlatform * TargetPlatform,const USkinnedAsset * SkinnedAsset,bool bIsBelowMinLOD)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351188)

<a id="sym-1384094"></a>

## FSkeletalMeshLODRenderData::IsLODInlined

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 379 · prototype

```
bool FSkeletalMeshLODRenderData::IsLODInlined(const ITargetPlatform * TargetPlatform,const USkinnedAsset * SkinnedAsset,int32 LODIdx,bool bIsBelowMinLOD)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351189)

<a id="sym-1384095"></a>

## FSkeletalMeshLODRenderData::GetNumOptionalLODsAllowed

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 381 · prototype

```
int32 FSkeletalMeshLODRenderData::GetNumOptionalLODsAllowed(const ITargetPlatform * TargetPlatform,const USkinnedAsset * SkinnedAsset)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351190)

<a id="sym-1384096"></a>

## FSkeletalMeshLODRenderData::SetIsDataReady

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODRenderData.h, строка 383 · function

```
void FSkeletalMeshLODRenderData::SetIsDataReady(bool bReady)
```

Передаёт управление bIsDataReady.Store с аргументами bReady. Сам вызов записан как отдельная инструкция.

AST · строки 383–383

```
383 Вызывает bIsDataReady.Store(bReady)
```

<a id="sym-1384097"></a>

## FSkeletalMeshModel::FSkeletalMeshModel

Source/Runtime/Engine/Public/Rendering/SkeletalMeshModel.h, строка 31 · prototype

```
FSkeletalMeshModel::FSkeletalMeshModel()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351239)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1384098"></a>

## FSkeletalMeshModel::GenerateNewGUID

Source/Runtime/Engine/Public/Rendering/SkeletalMeshModel.h, строка 35 · prototype

```
void FSkeletalMeshModel::GenerateNewGUID()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351241)

Комментарий исходника

```
Creates a new GUID for this Model
```

<a id="sym-1384099"></a>

## FSkeletalMeshModel::GenerateGUIDFromHash

Source/Runtime/Engine/Public/Rendering/SkeletalMeshModel.h, строка 41 · prototype

```
void FSkeletalMeshModel::GenerateGUIDFromHash(USkinnedAsset * Owner)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351242)

Комментарий исходника

```
Util to regenerate a GUID for this Model based on hashing its data 
Used by old content, rather than a random new GUID.
```

<a id="sym-1384100"></a>

## FSkeletalMeshModel::GetIdString

Source/Runtime/Engine/Public/Rendering/SkeletalMeshModel.h, строка 44 · prototype

```
FString FSkeletalMeshModel::GetIdString() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351243)

Комментарий исходника

```
Get current GUID Id as a string, for DDC key
```

<a id="sym-1384101"></a>

## FSkeletalMeshModel::SyncronizeLODUserSectionsData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshModel.h, строка 46 · prototype

```
void FSkeletalMeshModel::SyncronizeLODUserSectionsData()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351244)

<a id="sym-1384102"></a>

## FSkeletalMeshModel::GetLODModelIdString

Source/Runtime/Engine/Public/Rendering/SkeletalMeshModel.h, строка 48 · prototype

```
FString FSkeletalMeshModel::GetLODModelIdString() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351245)

<a id="sym-1384103"></a>

## FSkeletalMeshModel::EmptyOriginalReductionSourceMeshData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshModel.h, строка 50 · prototype

```
void FSkeletalMeshModel::EmptyOriginalReductionSourceMeshData()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351247)

<a id="sym-1384104"></a>

## FSkeletalMeshModel::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshModel.h, строка 62 · prototype

```
void FSkeletalMeshModel::Serialize(FArchive & Ar,USkinnedAsset * Owner)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351240)

Комментарий исходника

```
Serialize to/from the specified archive..
```

<a id="sym-1384105"></a>

## FSkeletalMeshModel::GetResourceSizeEx

Source/Runtime/Engine/Public/Rendering/SkeletalMeshModel.h, строка 64 · prototype

```
void FSkeletalMeshModel::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351246)

<a id="sym-1384106"></a>

## FSkeletalMeshRenderData::FSkeletalMeshRenderData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 64 · prototype

```
FSkeletalMeshRenderData::FSkeletalMeshRenderData()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351260)

<a id="sym-1384107"></a>

## FSkeletalMeshRenderData::~FSkeletalMeshRenderData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 65 · prototype

```
FSkeletalMeshRenderData::~FSkeletalMeshRenderData()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351261)

<a id="sym-1384108"></a>

## FSkeletalMeshRenderData::Cache

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 68 · prototype

```
void FSkeletalMeshRenderData::Cache(const ITargetPlatform * TargetPlatform,USkinnedAsset * Owner,class FSkinnedAssetCompilationContext * ContextPtr)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351256)

<a id="sym-1384109"></a>

## FSkeletalMeshRenderData::GetDerivedDataKey

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 69 · prototype

```
FString FSkeletalMeshRenderData::GetDerivedDataKey(const ITargetPlatform * TargetPlatform,USkinnedAsset * Owner)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351255)

<a id="sym-1384110"></a>

## FSkeletalMeshRenderData::SyncUVChannelData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 71 · prototype

```
void FSkeletalMeshRenderData::SyncUVChannelData(const TArray<FSkeletalMaterial> & ObjectData)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351258)

<a id="sym-1384111"></a>

## FSkeletalMeshRenderData::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 75 · prototype

```
void FSkeletalMeshRenderData::Serialize(FArchive & Ar,USkinnedAsset * Owner)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351264)

Комментарий исходника

```
Serialize to/from the specified archive..
```

<a id="sym-1384112"></a>

## FSkeletalMeshRenderData::InitResources

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 78 · prototype

```
void FSkeletalMeshRenderData::InitResources(bool bNeedsVertexColors,USkinnedAsset * Owner)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351265)

Комментарий исходника

```
Initializes rendering resources.
```

<a id="sym-1384113"></a>

## FSkeletalMeshRenderData::ReleaseResources

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 81 · prototype

```
void FSkeletalMeshRenderData::ReleaseResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351268)

Комментарий исходника

```
Releases rendering resources.
```

<a id="sym-1384114"></a>

## FSkeletalMeshRenderData::GetResourceSizeEx

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 84 · prototype

```
void FSkeletalMeshRenderData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351278)

Комментарий исходника

```
Return the resource size
```

<a id="sym-1384115"></a>

## FSkeletalMeshRenderData::InitStaticRayTracingGeometry

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 87 · prototype

```
void FSkeletalMeshRenderData::InitStaticRayTracingGeometry(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351270)

Комментарий исходника

```
Initializes the static ray tracing geometry for the specified LOD (if necessary).
```

<a id="sym-1384116"></a>

## FSkeletalMeshRenderData::ReleaseStaticRayTracingGeometry

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 90 · prototype

```
void FSkeletalMeshRenderData::ReleaseStaticRayTracingGeometry(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351272)

Комментарий исходника

```
Releases the static ray tracing geometry for the specified LOD (if it's the last reference).
```

<a id="sym-1384117"></a>

## FSkeletalMeshRenderData::GetCPUAccessMemoryOverhead

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 93 · prototype

```
SIZE_T FSkeletalMeshRenderData::GetCPUAccessMemoryOverhead() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351279)

Комментарий исходника

```
Get the estimated memory overhead of buffers marked as NeedsCPUAccess.
```

<a id="sym-1384118"></a>

## FSkeletalMeshRenderData::RequiresCPUSkinning

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 96 · prototype

```
bool FSkeletalMeshRenderData::RequiresCPUSkinning(ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351277)

<a id="sym-1384119"></a>

## FSkeletalMeshRenderData::RequiresCPUSkinning

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 99 · prototype

```
bool FSkeletalMeshRenderData::RequiresCPUSkinning(ERHIFeatureLevel::Type FeatureLevel,int32 MinLODIdx) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351276)

<a id="sym-1384120"></a>

## FSkeletalMeshRenderData::GetNumBoneInfluences

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 102 · prototype

```
uint32 FSkeletalMeshRenderData::GetNumBoneInfluences() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351275)

Комментарий исходника

```
Returns the number of bone influences per vertex.
```

<a id="sym-1384121"></a>

## FSkeletalMeshRenderData::GetNumBoneInfluences

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 105 · prototype

```
uint32 FSkeletalMeshRenderData::GetNumBoneInfluences(int32 MinLODIdx) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351274)

Комментарий исходника

```
Returns the number of bone influences per vertex starting at MinLODIdx.
```

<a id="sym-1384122"></a>

## FSkeletalMeshRenderData::GetMaxBonesPerSection

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 108 · prototype

```
int32 FSkeletalMeshRenderData::GetMaxBonesPerSection() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351282)

<a id="sym-1384123"></a>

## FSkeletalMeshRenderData::GetMaxBonesPerSection

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 111 · prototype

```
int32 FSkeletalMeshRenderData::GetMaxBonesPerSection(int32 MinLODIdx) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351280)

<a id="sym-1384124"></a>

## FSkeletalMeshRenderData::GetFirstValidLODIdx

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 114 · prototype

```
int32 FSkeletalMeshRenderData::GetFirstValidLODIdx(int32 MinLODIdx) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351283)

Комментарий исходника

```
Return first valid LOD index starting at MinLODIdx.
```

<a id="sym-1384125"></a>

## FSkeletalMeshRenderData::GetPendingFirstLODIdx

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 117 · function

```
int32 FSkeletalMeshRenderData::GetPendingFirstLODIdx(int32 MinLODIdx) const
```

AST · строки 117–120

```
119 Возвращает GetFirstValidLODIdx(FMath::Max<int32>(PendingFirstLODIdx, MinLODIdx))
```

<a id="sym-1384126"></a>

## FSkeletalMeshRenderData::AnyRenderSectionCastsShadows

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 123 · prototype

```
bool FSkeletalMeshRenderData::AnyRenderSectionCastsShadows(int32 MinLODIdx) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351281)

Комментарий исходника

```
Check if any render section casts shadows
```

<a id="sym-1384127"></a>

## FSkeletalMeshRenderData::GetPendingFirstLOD

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 130 · function

```
const FSkeletalMeshLODRenderData * FSkeletalMeshRenderData::GetPendingFirstLOD(int32 MinLODIdx) const
```

AST · строки 130–134

```
132 Объявляет — const int32 PendingFirstIdx = GetPendingFirstLODIdx(MinLODIdx);
133 Возвращает PendingFirstIdx == INDEX_NONE ? nullptr : &LODRenderData[PendingFirstIdx]
```

<a id="sym-1384128"></a>

## FSkeletalMeshRenderData::IsInitialized

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 136 · function

```
bool FSkeletalMeshRenderData::IsInitialized() const
```

AST · строки 136–139

```
138 Возвращает bInitialized
```

<a id="sym-1384129"></a>

## FSkeletalMeshRenderData::HasUnifiedBoneMap

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 141 · function

```
bool FSkeletalMeshRenderData::HasUnifiedBoneMap() const
```

AST · строки 141–144

```
143 Возвращает !UnifiedBoneMap.IsEmpty()
```

<a id="sym-1384130"></a>

## FSkeletalMeshRenderData::GetUnifiedBoneMap

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 146 · function

```
TConstArrayView<FBoneIndexType> FSkeletalMeshRenderData::GetUnifiedBoneMap() const
```

AST · строки 146–149

```
148 Возвращает UnifiedBoneMap
```

<a id="sym-1384131"></a>

## FSkeletalMeshRenderData::InitUnifiedBoneMapFromLODs

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 152 · function

```
void FSkeletalMeshRenderData::InitUnifiedBoneMapFromLODs()
```

AST · строки 152–155

```
154 Записывает в UnifiedBoneMap значение !LODRenderData.IsEmpty() ? LODRenderData.Last().GetUnifiedBoneMap() : TConstArrayView<FBoneIndexType>{}
```

<a id="sym-1384132"></a>

## FSkeletalMeshRenderData::HasValidNaniteData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 157 · prototype

```
bool FSkeletalMeshRenderData::HasValidNaniteData() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351284)

<a id="sym-1384133"></a>

## FSkeletalMeshRenderData::IsLODDataReady

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 159 · prototype

```
bool FSkeletalMeshRenderData::IsLODDataReady() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351285)

<a id="sym-1384134"></a>

## FSkeletalMeshRenderData::GetNumNonStreamingLODs

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 166 · prototype

```
int32 FSkeletalMeshRenderData::GetNumNonStreamingLODs() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351262)

Комментарий исходника

```
Count the number of LODs that are inlined and not streamable. Starting from the last LOD and stopping at the first non inlined LOD.
```

<a id="sym-1384135"></a>

## FSkeletalMeshRenderData::GetNumNonOptionalLODs

Source/Runtime/Engine/Public/Rendering/SkeletalMeshRenderData.h, строка 168 · prototype

```
int32 FSkeletalMeshRenderData::GetNumNonOptionalLODs() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351263)

Комментарий исходника

```
Count the number of LODs that not optional and guarantied to be installed. Starting from the last LOD and stopping at the first optional LOD.
```

<a id="sym-1384136"></a>

## TGPUSkinVertexBase::GetTangentY

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 25 · function

```
FVector3f TGPUSkinVertexBase::GetTangentY() const
```

AST · строки 25–28

```
27 Возвращает FVector3f(GenerateYAxis(TangentX, TangentZ))
```

<a id="sym-1384137"></a>

## TGPUSkinVertexBase::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 31 · prototype

```
void TGPUSkinVertexBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350603)

Комментарий исходника

```
Serializer
```

<a id="sym-1384138"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 56 · function

```
FArchive & operator <<(FArchive & Ar,TGPUSkinVertexFloat16Uvs & V)
```

Границы Ctags · строки 56–66

```
58 Вызывает V.Serialize(Ar)
59 Операция — Ar << V.Position
61 Цикл — for (uint32 UVIndex = 0; UVIndex < NumTexCoords; UVIndex++)
63   Операция — Ar << V.UVs[UVIndex]
65 Возвращает Ar
```

<a id="sym-1384139"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 91 · function

```
FArchive & operator <<(FArchive & Ar,TGPUSkinVertexFloat32Uvs & V)
```

Границы Ctags · строки 91–101

```
93 Вызывает V.Serialize(Ar)
94 Операция — Ar << V.Position
96 Цикл — for (uint32 UVIndex = 0; UVIndex < NumTexCoords; UVIndex++)
98   Операция — Ar << V.UVs[UVIndex]
100 Возвращает Ar
```

<a id="sym-1384140"></a>

## FSkeletalMeshVertexDataInterface::~FSkeletalMeshVertexDataInterface

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 110 · prototype

```
FSkeletalMeshVertexDataInterface::~FSkeletalMeshVertexDataInterface()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1384141"></a>

## FSkeletalMeshVertexDataInterface::ResizeBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 116 · prototype

```
void FSkeletalMeshVertexDataInterface::ResizeBuffer(uint32 NumVertices)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384142"></a>

## FSkeletalMeshVertexDataInterface::GetStride

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 119 · prototype

```
uint32 FSkeletalMeshVertexDataInterface::GetStride() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384143"></a>

## FSkeletalMeshVertexDataInterface::GetDataPointer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 122 · prototype

```
uint8 * FSkeletalMeshVertexDataInterface::GetDataPointer()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384144"></a>

## FSkeletalMeshVertexDataInterface::GetNumVertices

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 125 · prototype

```
uint32 FSkeletalMeshVertexDataInterface::GetNumVertices()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384145"></a>

## FSkeletalMeshVertexDataInterface::GetResourceArray

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 128 · prototype

```
FResourceArrayInterface * FSkeletalMeshVertexDataInterface::GetResourceArray()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384146"></a>

## FSkeletalMeshVertexDataInterface::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 131 · prototype

```
void FSkeletalMeshVertexDataInterface::Serialize(FArchive & Ar)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384147"></a>

## TSkeletalMeshVertexData::TSkeletalMeshVertexData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 148 · function

```
TSkeletalMeshVertexData::TSkeletalMeshVertexData(bool InNeedsCPUAccess=false)
```

AST · строки 148–151

```
149 Инициализирует — : TResourceArray<VertexDataType, VERTEXBUFFER_ALIGNMENT>(InNeedsCPUAccess)
150 Пустое тело функции.
```

<a id="sym-1384148"></a>

## TSkeletalMeshVertexData::ResizeBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 158 · function

```
void TSkeletalMeshVertexData::ResizeBuffer(uint32 NumVertices)
```

AST · строки 158–171

```
160 Если ((uint32)ArrayType::Num() < NumVertices)
163   Вызывает ArrayType::Reserve(NumVertices)
164   Вызывает ArrayType::AddUninitialized(NumVertices - ArrayType::Num())
166 Иначе
166   Если ((uint32)ArrayType::Num() > NumVertices)
169     Вызывает ArrayType::RemoveAt(NumVertices, ArrayType::Num() - NumVertices)
```

<a id="sym-1384149"></a>

## TSkeletalMeshVertexData::GetStride

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 175 · function

```
uint32 TSkeletalMeshVertexData::GetStride() const
```

Возвращает результат sizeof с аргументами VertexDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает sizeof(VertexDataType)
```

<a id="sym-1384150"></a>

## TSkeletalMeshVertexData::GetDataPointer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 182 · function

```
uint8 * TSkeletalMeshVertexData::GetDataPointer()
```

AST · строки 182–185

```
184 Возвращает (uint8*)&(*this)[0]
```

<a id="sym-1384151"></a>

## TSkeletalMeshVertexData::GetNumVertices

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 189 · function

```
uint32 TSkeletalMeshVertexData::GetNumVertices()
```

Возвращает результат ArrayType::Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает ArrayType::Num()
```

<a id="sym-1384152"></a>

## TSkeletalMeshVertexData::GetResourceArray

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 196 · function

```
FResourceArrayInterface * TSkeletalMeshVertexData::GetResourceArray()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 196–199

```
198 Возвращает this
```

<a id="sym-1384153"></a>

## TSkeletalMeshVertexData::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 206 · function

```
void TSkeletalMeshVertexData::Serialize(FArchive & Ar)
```

Передаёт управление ArrayType::BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает ArrayType::BulkSerialize(Ar)
```

<a id="sym-1384154"></a>

## TSkeletalMeshVertexData::operator =

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 214 · function

```
TSkeletalMeshVertexData<VertexDataType> & TSkeletalMeshVertexData::operator =(const TArray<VertexDataType> & Other)
```

Границы Ctags · строки 214–218

```
216 Вызывает ArrayType::operator=(TArray<VertexDataType, TAlignedHeapAllocator<VERTEXBUFFER_ALIGNMENT> >(Other))
217 Возвращает *this
```

<a id="sym-1384155"></a>

## FDummySkeletalMeshVertexBuffer::~FDummySkeletalMeshVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 228 · prototype

```
FDummySkeletalMeshVertexBuffer::~FDummySkeletalMeshVertexBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348288)

<a id="sym-1384156"></a>

## FDummySkeletalMeshVertexBuffer::AllocateData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 260 · prototype

```
void FDummySkeletalMeshVertexBuffer::AllocateData()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348291)

Комментарий исходника

```
Allocates the vertex data storage type. Based on UV precision needed
```

<a id="sym-1384157"></a>

## FDummySkeletalMeshVertexBuffer::CleanUp

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexBuffer.h, строка 262 · prototype

```
void FDummySkeletalMeshVertexBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348289)

<a id="sym-1384158"></a>

## FSkeletalMeshVertexClothBuffer::FSkeletalMeshVertexClothBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 20 · prototype

```
FSkeletalMeshVertexClothBuffer::FSkeletalMeshVertexClothBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348292)

Комментарий исходника

```
Constructor
```

<a id="sym-1384159"></a>

## FSkeletalMeshVertexClothBuffer::~FSkeletalMeshVertexClothBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 25 · prototype

```
FSkeletalMeshVertexClothBuffer::~FSkeletalMeshVertexClothBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348293)

Комментарий исходника

```
Destructor
```

<a id="sym-1384160"></a>

## FSkeletalMeshVertexClothBuffer::operator =

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 30 · prototype

```
FSkeletalMeshVertexClothBuffer & FSkeletalMeshVertexClothBuffer::operator =(const FSkeletalMeshVertexClothBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348294)

Комментарий исходника

```
Assignment. Assumes that vertex buffer will be rebuilt
```

<a id="sym-1384161"></a>

## FSkeletalMeshVertexClothBuffer::FSkeletalMeshVertexClothBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 35 · prototype

```
FSkeletalMeshVertexClothBuffer::FSkeletalMeshVertexClothBuffer(const FSkeletalMeshVertexClothBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348295)

Комментарий исходника

```
Constructor (copy)
```

<a id="sym-1384162"></a>

## FSkeletalMeshVertexClothBuffer::CleanUp

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 40 · prototype

```
void FSkeletalMeshVertexClothBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348297)

Комментарий исходника

```
Delete existing resources
```

<a id="sym-1384163"></a>

## FSkeletalMeshVertexClothBuffer::ClearMetaData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 42 · prototype

```
void FSkeletalMeshVertexClothBuffer::ClearMetaData()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348298)

<a id="sym-1384164"></a>

## FSkeletalMeshVertexClothBuffer::Init

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 49 · prototype

```
void FSkeletalMeshVertexClothBuffer::Init(const TArrayView<const FMeshToMeshVertData> & InMappingData,const TArrayView<const FClothBufferIndexMapping> & InClothIndexMapping)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348307)

Комментарий исходника

```
Initializes the buffer with the given vertices.
@param InVertices - The vertices to initialize the buffer with.
@param InClothIndexMapping - The cloth deformer mapping data offset for a specific section/LODBias.
```

<a id="sym-1384165"></a>

## FSkeletalMeshVertexClothBuffer::SerializeMetaData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 59 · prototype

```
void FSkeletalMeshVertexClothBuffer::SerializeMetaData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348306)

<a id="sym-1384166"></a>

## FSkeletalMeshVertexClothBuffer::InitRHI

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 66 · prototype

```
void FSkeletalMeshVertexClothBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348303)

Комментарий исходника

```
Initialize the RHI resource for this vertex buffer
```

<a id="sym-1384167"></a>

## FSkeletalMeshVertexClothBuffer::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 71 · prototype

```
void FSkeletalMeshVertexClothBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348304)

Комментарий исходника

```
Release the RHI resource for this vertex buffer
```

<a id="sym-1384168"></a>

## FSkeletalMeshVertexClothBuffer::GetFriendlyName

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 76 · prototype

```
FString FSkeletalMeshVertexClothBuffer::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348296)

Комментарий исходника

```
@return text description for the resource type
```

<a id="sym-1384169"></a>

## FSkeletalMeshVertexClothBuffer::MappingData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 82 · function

```
FMeshToMeshVertData & FSkeletalMeshVertexClothBuffer::MappingData(uint32 VertexIndex)
```

Границы Ctags · строки 82–86

```
84 Вызывает checkSlow(VertexIndex < GetNumVertices())
85 Возвращает *((FMeshToMeshVertData*)(Data + VertexIndex * Stride))
```

<a id="sym-1384170"></a>

## FSkeletalMeshVertexClothBuffer::MappingData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 87 · function

```
const FMeshToMeshVertData & FSkeletalMeshVertexClothBuffer::MappingData(uint32 VertexIndex) const
```

Границы Ctags · строки 87–91

```
89 Вызывает checkSlow(VertexIndex < GetNumVertices())
90 Возвращает *((FMeshToMeshVertData*)(Data + VertexIndex * Stride))
```

<a id="sym-1384171"></a>

## FSkeletalMeshVertexClothBuffer::GetNumVertices

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 96 · function

```
uint32 FSkeletalMeshVertexClothBuffer::GetNumVertices() const
```

AST · строки 96–99

```
98 Возвращает NumVertices
```

<a id="sym-1384172"></a>

## FSkeletalMeshVertexClothBuffer::GetStride

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 104 · function

```
uint32 FSkeletalMeshVertexClothBuffer::GetStride() const
```

AST · строки 104–107

```
106 Возвращает Stride
```

<a id="sym-1384173"></a>

## FSkeletalMeshVertexClothBuffer::GetVertexDataSize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 111 · function

```
uint32 FSkeletalMeshVertexClothBuffer::GetVertexDataSize() const
```

AST · строки 111–114

```
113 Возвращает NumVertices * Stride
```

<a id="sym-1384174"></a>

## FSkeletalMeshVertexClothBuffer::GetSRV

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 116 · function

```
FShaderResourceViewRHIRef FSkeletalMeshVertexClothBuffer::GetSRV() const
```

AST · строки 116–119

```
118 Возвращает VertexBufferSRV
```

<a id="sym-1384175"></a>

## FSkeletalMeshVertexClothBuffer::GetClothIndexMapping

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 121 · function

```
const TArray<FClothBufferIndexMapping> & FSkeletalMeshVertexClothBuffer::GetClothIndexMapping() const
```

Границы Ctags · строки 121–124

```
123 Возвращает ClothIndexMapping
```

<a id="sym-1384176"></a>

## FSkeletalMeshVertexClothBuffer::CreateRHIBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 127 · prototype

```
FBufferRHIRef FSkeletalMeshVertexClothBuffer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348299)

Комментарий исходника

```
Create an RHI vertex buffer with CPU data. CPU data may be discarded after creation (see TResourceArray::Discard)
```

<a id="sym-1384177"></a>

## FSkeletalMeshVertexClothBuffer::InitRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 130 · prototype

```
void FSkeletalMeshVertexClothBuffer::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348300)

Комментарий исходника

```
Similar to Init/ReleaseRHI but only update existing SRV so references to the SRV stays valid
```

<a id="sym-1384178"></a>

## FSkeletalMeshVertexClothBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 131 · prototype

```
void FSkeletalMeshVertexClothBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348301)

<a id="sym-1384179"></a>

## FSkeletalMeshVertexClothBuffer::SetMetadata

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 133 · prototype

```
void FSkeletalMeshVertexClothBuffer::SetMetadata(const TArray<FClothBufferIndexMapping> & ClothIndexMapping,uint32 Stride,uint32 NumVertices)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348302)

<a id="sym-1384180"></a>

## FSkeletalMeshVertexClothBuffer::AllocateData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshVertexClothBuffer.h, строка 153 · prototype

```
void FSkeletalMeshVertexClothBuffer::AllocateData()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348308)

Комментарий исходника

```
Allocates the vertex data storage type
```

<a id="sym-1384181"></a>

## FRuntimeSkinWeightProfileData::ApplyOverrides

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 99 · prototype

```
void FRuntimeSkinWeightProfileData::ApplyOverrides(FSkinWeightVertexBuffer * OverrideBuffer) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348366)

<a id="sym-1384182"></a>

## FRuntimeSkinWeightProfileData::ApplyDefaultOverride

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 100 · prototype

```
void FRuntimeSkinWeightProfileData::ApplyDefaultOverride(FSkinWeightVertexBuffer * Buffer) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348367)

<a id="sym-1384183"></a>

## FSkinWeightProfileStack::FSkinWeightProfileStack

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 145 · function

```
FSkinWeightProfileStack::FSkinWeightProfileStack()
```

AST · строки 145–147

```
145 Инициализирует — : Layers{InPlace, NAME_None}
147 Пустое тело функции.
```

<a id="sym-1384184"></a>

## FSkinWeightProfileStack::GetEmpty

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 149 · function

```
const FSkinWeightProfileStack & FSkinWeightProfileStack::GetEmpty()
```

Границы Ctags · строки 149–153

```
151 Объявляет — static const FSkinWeightProfileStack EmptyStack{};
152 Возвращает EmptyStack
```

<a id="sym-1384185"></a>

## FSkinWeightProfileStack::FSkinWeightProfileStack

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 160 · function

```
FSkinWeightProfileStack::FSkinWeightProfileStack(ArgTypes &&...Args)
```

AST · строки 160–168

```
161 Инициализирует — : Layers{Forward<ArgTypes>(Args)...}
164 Цикл — for (int32 LayerIndex = sizeof...(ArgTypes); LayerIndex < MaxLayerCount; ++LayerIndex)
166   Записывает в Layers[LayerIndex] значение NAME_None
```

<a id="sym-1384186"></a>

## FSkinWeightProfileStack::FSkinWeightProfileStack

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 170 · function

```
FSkinWeightProfileStack::FSkinWeightProfileStack(const FName InProfileNames[MaxLayerCount])
```

AST · строки 170–176

```
172 Цикл — for (int32 LayerIndex = 0; LayerIndex < MaxLayerCount; ++LayerIndex)
174   Записывает в Layers[LayerIndex] значение InProfileNames[LayerIndex]
```

<a id="sym-1384187"></a>

## FSkinWeightProfileStack::operator ==

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 178 · function

```
bool FSkinWeightProfileStack::operator ==(const FSkinWeightProfileStack & InProfileStack) const
```

Результат определяет оператор == для левого операнда Layers и правого операнда InProfileStack.Layers.

AST · строки 178–181

```
180 Возвращает Layers == InProfileStack.Layers
```

<a id="sym-1384188"></a>

## FSkinWeightProfileStack::operator !=

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 183 · function

```
bool FSkinWeightProfileStack::operator !=(const FSkinWeightProfileStack & InProfileStack) const
```

Результат определяет оператор != для левого операнда Layers и правого операнда InProfileStack.Layers.

AST · строки 183–186

```
185 Возвращает Layers != InProfileStack.Layers
```

<a id="sym-1384189"></a>

## FSkinWeightProfileStack::operator []

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 188 · function

```
FName FSkinWeightProfileStack::operator [](int32 InLayerIndex) const
```

Возвращает результат индексирования Layers значением InLayerIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Layers.

AST · строки 188–191

```
190 Возвращает Layers[InLayerIndex]
```

<a id="sym-1384190"></a>

## FSkinWeightProfileStack::operator []

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 193 · function

```
FName & FSkinWeightProfileStack::operator [](int32 InLayerIndex)
```

Возвращает результат индексирования Layers значением InLayerIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Layers.

Границы Ctags · строки 193–196

```
195 Возвращает Layers[InLayerIndex]
```

<a id="sym-1384191"></a>

## FSkinWeightProfileStack::IsEmpty

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 198 · function

```
bool FSkinWeightProfileStack::IsEmpty() const
```

AST · строки 198–208

```
200 Цикл — for (int32 LayerIndex = 0; LayerIndex < MaxLayerCount; ++LayerIndex)
202   Если (!Layers[LayerIndex].IsNone())
204     Возвращает false
207 Возвращает true
```

<a id="sym-1384192"></a>

## FSkinWeightProfileStack::CopyIntoArray

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 210 · function

```
void FSkinWeightProfileStack::CopyIntoArray(FName OutProfileNames[MaxLayerCount]) const
```

AST · строки 210–216

```
212 Цикл — for (int32 LayerIndex = 0; LayerIndex < MaxLayerCount; ++LayerIndex)
214   Записывает в OutProfileNames[LayerIndex] значение Layers[LayerIndex]
```

<a id="sym-1384193"></a>

## FSkinWeightProfileStack::Normalized

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 219 · function

```
FSkinWeightProfileStack FSkinWeightProfileStack::Normalized() const
```

AST · строки 219–231

```
221 Объявляет — FSkinWeightProfileStack NormalizedLayers;
223 Цикл — for (int32 ReadLayer = 0, WriteLayer = 0; ReadLayer < MaxLayerCount; ++ReadLayer)
225   Если (!Layers[ReadLayer].IsNone())
227     Записывает в NormalizedLayers.Layers[WriteLayer++] значение Layers[ReadLayer]
230 Возвращает NormalizedLayers
```

<a id="sym-1384194"></a>

## FSkinWeightProfileStack::GetUniqueId

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 233 · function

```
FString FSkinWeightProfileStack::GetUniqueId() const
```

AST · строки 233–237

```
235 Объявляет — TStringBuilder<256> IdString(InPlace, UE::String::JoinBy(Layers, [](FName InLayerName) { return InLayerName.ToString(); }, TEXT("-")));
236 Возвращает IdString.ToString()
```

<a id="sym-1384195"></a>

## FSkinWeightProfileStack::GetUniqueId::__anon1fa1c77c0102

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 235 · function

```
FSkinWeightProfileStack::GetUniqueId::__anon1fa1c77c0102(FName InLayerName)
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — []
235 Возвращает InLayerName.ToString()
```

<a id="sym-1384196"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 239 · function

```
uint32 GetTypeHash(const FSkinWeightProfileStack & InProfileStack)
```

AST · строки 239–247

```
241 Объявляет — uint32 Hash = 0;
242 Цикл — for (int32 LayerIndex = 0; LayerIndex < MaxLayerCount; ++LayerIndex)
244   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InProfileStack[LayerIndex]))
246 Возвращает Hash
```

<a id="sym-1384197"></a>

## FSkinWeightProfilesData::Init

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 254 · prototype

```
void FSkinWeightProfilesData::Init(FSkinWeightVertexBuffer * InBaseBuffer)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348319)

<a id="sym-1384198"></a>

## FSkinWeightProfilesData::~FSkinWeightProfilesData

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 256 · prototype

```
FSkinWeightProfilesData::~FSkinWeightProfilesData()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348320)

<a id="sym-1384199"></a>

## FSkinWeightProfilesData::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 258 · prototype

```
FSkinWeightProfilesData::DECLARE_DELEGATE_RetVal_ThreeParams(int32,FOnPickOverrideSkinWeightProfile,const USkeletalMesh *,const TArrayView<const FSkinWeightProfileInfo>,int32)
```

Явное объявление · строки 258–258

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnPickOverrideSkinWeightProfile,const USkeletalMesh *,const TArrayView<const FSkinWeightProfileInfo>,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1384200"></a>

## FSkinWeightProfilesData::OverrideBaseBufferSkinWeightData

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 263 · prototype

```
void FSkinWeightProfilesData::OverrideBaseBufferSkinWeightData(USkeletalMesh * Mesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348321)

Комментарий исходника

```
Mark this as non-editor only to prevent mishaps from users
```

<a id="sym-1384201"></a>

## FSkinWeightProfilesData::SetDynamicDefaultSkinWeightProfile

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 265 · prototype

```
void FSkinWeightProfilesData::SetDynamicDefaultSkinWeightProfile(USkeletalMesh * Mesh,int32 LODIndex,bool bSerialization=false)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348323)

<a id="sym-1384202"></a>

## FSkinWeightProfilesData::ClearDynamicDefaultSkinWeightProfile

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 266 · prototype

```
void FSkinWeightProfilesData::ClearDynamicDefaultSkinWeightProfile(USkeletalMesh * Mesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348326)

<a id="sym-1384203"></a>

## FSkinWeightProfilesData::SetupDynamicDefaultSkinWeightProfile

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 267 · prototype

```
void FSkinWeightProfilesData::SetupDynamicDefaultSkinWeightProfile()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348327)

<a id="sym-1384204"></a>

## FSkinWeightProfilesData::GetDefaultOverrideBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 268 · function

```
FSkinWeightVertexBuffer * FSkinWeightProfilesData::GetDefaultOverrideBuffer() const
```

AST · строки 268–268

```
268 Возвращает DefaultOverrideSkinWeightBuffer
```

<a id="sym-1384205"></a>

## FSkinWeightProfilesData::GetOverrideBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 271 · prototype

```
FSkinWeightVertexBuffer * FSkinWeightProfilesData::GetOverrideBuffer(const FSkinWeightProfileStack & InProfileStack) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348329)

Комментарий исходника

```
Buffer lookup for layered profiles.
```

<a id="sym-1384206"></a>

## FSkinWeightProfilesData::ContainsOverrideBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 272 · prototype

```
bool FSkinWeightProfilesData::ContainsOverrideBuffer(const FSkinWeightProfileStack & InProfileStack) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348330)

<a id="sym-1384207"></a>

## FSkinWeightProfilesData::ContainsProfile

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 275 · prototype

```
bool FSkinWeightProfilesData::ContainsProfile(const FName & ProfileName) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348328)

Комментарий исходника

```
Lookups for individual profiles.
```

<a id="sym-1384208"></a>

## FSkinWeightProfilesData::GetOverrideData

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 276 · prototype

```
const FRuntimeSkinWeightProfileData * FSkinWeightProfilesData::GetOverrideData(const FName & ProfileName) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348331)

<a id="sym-1384209"></a>

## FSkinWeightProfilesData::AddOverrideData

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 277 · prototype

```
FRuntimeSkinWeightProfileData & FSkinWeightProfilesData::AddOverrideData(const FName & ProfileName)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348332)

<a id="sym-1384210"></a>

## FSkinWeightProfilesData::ReleaseResources

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 279 · prototype

```
void FSkinWeightProfilesData::ReleaseResources()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348337)

<a id="sym-1384211"></a>

## FSkinWeightProfilesData::GetResourcesSize

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 281 · prototype

```
SIZE_T FSkinWeightProfilesData::GetResourcesSize() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348341)

<a id="sym-1384212"></a>

## FSkinWeightProfilesData::GetCPUAccessMemoryOverhead

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 282 · prototype

```
SIZE_T FSkinWeightProfilesData::GetCPUAccessMemoryOverhead() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348342)

<a id="sym-1384213"></a>

## FSkinWeightProfilesData::SerializeMetaData

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 286 · prototype

```
void FSkinWeightProfilesData::SerializeMetaData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348343)

<a id="sym-1384214"></a>

## FSkinWeightProfilesData::ReleaseCPUResources

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 288 · prototype

```
void FSkinWeightProfilesData::ReleaseCPUResources()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348344)

<a id="sym-1384215"></a>

## FSkinWeightProfilesData::CreateRHIBuffers

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 290 · prototype

```
void FSkinWeightProfilesData::CreateRHIBuffers(FRHICommandListBase & RHICmdList,TArray<TPair<FSkinWeightProfileStack,FSkinWeightRHIInfo>> & OutBuffers)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348345)

<a id="sym-1384216"></a>

## FSkinWeightProfilesData::InitRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 292 · prototype

```
void FSkinWeightProfilesData::InitRHIForStreaming(const TArray<TPair<FSkinWeightProfileStack,FSkinWeightRHIInfo>> & IntermediateBuffers,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348364)

<a id="sym-1384217"></a>

## FSkinWeightProfilesData::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 293 · prototype

```
void FSkinWeightProfilesData::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348365)

<a id="sym-1384218"></a>

## FSkinWeightProfilesData::IsDefaultOverridden

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 295 · function

```
bool FSkinWeightProfilesData::IsDefaultOverridden() const
```

AST · строки 295–295

```
295 Возвращает bDefaultOverridden
```

<a id="sym-1384219"></a>

## FSkinWeightProfilesData::IsStaticOverridden

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 296 · function

```
bool FSkinWeightProfilesData::IsStaticOverridden() const
```

AST · строки 296–296

```
296 Возвращает bStaticOverridden
```

<a id="sym-1384220"></a>

## FSkinWeightProfilesData::GetDefaultProfileStack

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 297 · function

```
FSkinWeightProfileStack FSkinWeightProfilesData::GetDefaultProfileStack() const
```

AST · строки 297–297

```
297 Возвращает DefaultProfileStack
```

<a id="sym-1384221"></a>

## FSkinWeightProfilesData::GetReadbackStatus

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 309 · function

```
EReadbackStatus FSkinWeightProfilesData::GetReadbackStatus() const
```

AST · строки 309–309

```
309 Возвращает (EReadbackStatus)ReadbackStatus.Load()
```

<a id="sym-1384222"></a>

## FSkinWeightProfilesData::GetPendingProfileStack

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 310 · function

```
const FSkinWeightProfileStack & FSkinWeightProfilesData::GetPendingProfileStack() const
```

Границы Ctags · строки 310–310

```
310 Возвращает PendingProfileStack
```

<a id="sym-1384223"></a>

## FSkinWeightProfilesData::SetPendingProfileStack

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 311 · function

```
void FSkinWeightProfilesData::SetPendingProfileStack(FSkinWeightProfileStack InProfileStack)
```

Выполняет присваивание PendingProfileStack из InProfileStack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–311

```
311 Записывает в PendingProfileStack значение InProfileStack
```

<a id="sym-1384224"></a>

## FSkinWeightProfilesData::PumpGPUReadback

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 313 · prototype

```
void FSkinWeightProfilesData::PumpGPUReadback()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348357)

<a id="sym-1384225"></a>

## FSkinWeightProfilesData::ShouldEnqueueGPUReadback

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 321 · prototype

```
bool FSkinWeightProfilesData::ShouldEnqueueGPUReadback() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348347)

Комментарий исходника

```
@returns	True if a call to EnqueueGPUReadback would actually issue an RT command that
		produces a GPU readback (i.e. base buffer / weight data is available, and CPU
		data is not already a usable substitute). Use this to decide whether it is
		worth registering stream-out protection or otherwise paying the readback cost.
```

<a id="sym-1384226"></a>

## FSkinWeightProfilesData::DoReadbackIfNeeded

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 329 · prototype

```
bool FSkinWeightProfilesData::DoReadbackIfNeeded(const FSkinWeightProfileStack & InProfileStack)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348358)

Комментарий исходника

```
@returns	Returns true if GPU Readback data is ready and buffer has been initialized. Otherwise,
		returns false and ticks the GPU Readback pump. If true, it is safe to update the skin
		weight override buffer for given Skeletal Mesh LOD this Skin Weight Data is associated
		with.
```

<a id="sym-1384227"></a>

## FSkinWeightProfilesData::AllowCPU

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 331 · prototype

```
bool FSkinWeightProfilesData::AllowCPU()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348360)

<a id="sym-1384228"></a>

## FSkinWeightProfilesData::HandleDelayedLoads

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 332 · prototype

```
bool FSkinWeightProfilesData::HandleDelayedLoads()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348359)

<a id="sym-1384229"></a>

## FSkinWeightProfilesData::SetReadbackStatus

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 339 · function

```
void FSkinWeightProfilesData::SetReadbackStatus(EReadbackStatus InStatus)
```

AST · строки 339–339

```
339 Вызывает ReadbackStatus.Store((uint32)InStatus)
```

<a id="sym-1384230"></a>

## FSkinWeightProfilesData::HasProfileStack

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 340 · prototype

```
bool FSkinWeightProfilesData::HasProfileStack(const FSkinWeightProfileStack & InProfileStack) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348361)

<a id="sym-1384231"></a>

## FSkinWeightProfilesData::InitialiseProfileBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 341 · prototype

```
void FSkinWeightProfilesData::InitialiseProfileBuffer(const FSkinWeightProfileStack & InProfileStack)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348362)

<a id="sym-1384232"></a>

## FSkinWeightProfilesData::ReleaseBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 342 · prototype

```
void FSkinWeightProfilesData::ReleaseBuffer(const FSkinWeightProfileStack & InProfileStack,bool bForceRelease=false)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348333)

<a id="sym-1384233"></a>

## FSkinWeightProfilesData::ApplyOverrideProfileStack

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 344 · prototype

```
void FSkinWeightProfilesData::ApplyOverrideProfileStack(const FSkinWeightProfileStack & InProfileStack,FSkinWeightVertexBuffer * OverrideBuffer,const uint8 * BaseBufferData=nullptr)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348363)

<a id="sym-1384234"></a>

## FSkinWeightProfilesData::IsPendingReadback

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 345 · prototype

```
bool FSkinWeightProfilesData::IsPendingReadback() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348346)

<a id="sym-1384235"></a>

## FSkinWeightProfilesData::EnqueueGPUReadback

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 346 · prototype

```
void FSkinWeightProfilesData::EnqueueGPUReadback()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348348)

<a id="sym-1384236"></a>

## FSkinWeightProfilesData::IsGPUReadbackFinished

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 347 · prototype

```
bool FSkinWeightProfilesData::IsGPUReadbackFinished() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348351)

<a id="sym-1384237"></a>

## FSkinWeightProfilesData::EnqueueDataReadback

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 348 · prototype

```
void FSkinWeightProfilesData::EnqueueDataReadback()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348352)

<a id="sym-1384238"></a>

## FSkinWeightProfilesData::IsDataReadbackPending

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 349 · prototype

```
bool FSkinWeightProfilesData::IsDataReadbackPending() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348354)

<a id="sym-1384239"></a>

## FSkinWeightProfilesData::IsDataReadbackFinished

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 350 · prototype

```
bool FSkinWeightProfilesData::IsDataReadbackFinished() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348355)

<a id="sym-1384240"></a>

## FSkinWeightProfilesData::ResetGPUReadback

Source/Runtime/Engine/Public/Rendering/SkinWeightProfile.h, строка 351 · prototype

```
void FSkinWeightProfilesData::ResetGPUReadback()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348356)

<a id="sym-1384241"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 29 · function

```
FArchive & operator <<(FArchive & Ar,TLegacySkinWeightInfo & I)
```

Границы Ctags · строки 29–55

```
31 Вызывает Ar.UsingCustomVersion(FAnimObjectVersion::GUID)
34 Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; InfluenceIndex++)
36   Если (Ar.IsLoading() && Ar.CustomVer(FAnimObjectVersion::GUID) < FAnimObjectVersion::IncreaseBoneIndexLimitPerChunk)
39     Объявляет — uint8 BoneIndex = 0;
40     Операция — Ar << BoneIndex
41     Записывает в I.InfluenceBones[InfluenceIndex] значение BoneIndex
43   Иначе
45     Операция — Ar << I.InfluenceBones[InfluenceIndex]
49 Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; InfluenceIndex++)
51   Операция — Ar << I.InfluenceWeights[InfluenceIndex]
54 Возвращает Ar
```

<a id="sym-1384242"></a>

## FSkinWeightLookupVertexBuffer::FSkinWeightLookupVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 76 · prototype

```
FSkinWeightLookupVertexBuffer::FSkinWeightLookupVertexBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348368)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1384243"></a>

## FSkinWeightLookupVertexBuffer::FSkinWeightLookupVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 79 · prototype

```
FSkinWeightLookupVertexBuffer::FSkinWeightLookupVertexBuffer(const FSkinWeightLookupVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348369)

Комментарий исходника

```
Constructor (copy)
```

<a id="sym-1384244"></a>

## FSkinWeightLookupVertexBuffer::~FSkinWeightLookupVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 82 · prototype

```
FSkinWeightLookupVertexBuffer::~FSkinWeightLookupVertexBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348370)

Комментарий исходника

```
Destructor.
```

<a id="sym-1384245"></a>

## FSkinWeightLookupVertexBuffer::operator =

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 85 · prototype

```
FSkinWeightLookupVertexBuffer & FSkinWeightLookupVertexBuffer::operator =(const FSkinWeightLookupVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348371)

Комментарий исходника

```
Assignment. Assumes that vertex buffer will be rebuilt
```

<a id="sym-1384246"></a>

## FSkinWeightLookupVertexBuffer::CleanUp

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 88 · prototype

```
void FSkinWeightLookupVertexBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348372)

Комментарий исходника

```
Delete existing resources
```

<a id="sym-1384247"></a>

## FSkinWeightLookupVertexBuffer::IsLookupDataValid

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 91 · prototype

```
bool FSkinWeightLookupVertexBuffer::IsLookupDataValid() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348373)

Комментарий исходника

```
@return true is LookupData is valid
```

<a id="sym-1384248"></a>

## FSkinWeightLookupVertexBuffer::GetLookupData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 93 · function

```
const uint8 * FSkinWeightLookupVertexBuffer::GetLookupData() const
```

AST · строки 93–96

```
95 Возвращает Data
```

<a id="sym-1384249"></a>

## FSkinWeightLookupVertexBuffer::GetLookupData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 98 · function

```
uint8 * FSkinWeightLookupVertexBuffer::GetLookupData()
```

AST · строки 98–101

```
100 Возвращает Data
```

<a id="sym-1384250"></a>

## FSkinWeightLookupVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 103 · prototype

```
void FSkinWeightLookupVertexBuffer::Init(uint32 InNumVertices)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348374)

<a id="sym-1384251"></a>

## FSkinWeightLookupVertexBuffer::SerializeMetaData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 107 · prototype

```
void FSkinWeightLookupVertexBuffer::SerializeMetaData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348377)

<a id="sym-1384252"></a>

## FSkinWeightLookupVertexBuffer::SetMetaData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 108 · prototype

```
void FSkinWeightLookupVertexBuffer::SetMetaData(uint32 InNumVertices)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348378)

<a id="sym-1384253"></a>

## FSkinWeightLookupVertexBuffer::CopyMetaData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 109 · prototype

```
void FSkinWeightLookupVertexBuffer::CopyMetaData(const FSkinWeightLookupVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348379)

<a id="sym-1384254"></a>

## FSkinWeightLookupVertexBuffer::InitRHI

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 112 · prototype

```
void FSkinWeightLookupVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348381)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1384255"></a>

## FSkinWeightLookupVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 113 · prototype

```
void FSkinWeightLookupVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348382)

<a id="sym-1384256"></a>

## FSkinWeightLookupVertexBuffer::GetFriendlyName

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 115 · function

```
FString FSkinWeightLookupVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "SkeletalMesh Vertex Weights Lookup". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–116

```
116 Возвращает TEXT("SkeletalMesh Vertex Weights Lookup")
```

<a id="sym-1384257"></a>

## FSkinWeightLookupVertexBuffer::GetNumVertices

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 119 · function

```
uint32 FSkinWeightLookupVertexBuffer::GetNumVertices() const
```

AST · строки 119–120

```
120 Возвращает NumVertices
```

<a id="sym-1384258"></a>

## FSkinWeightLookupVertexBuffer::GetStride

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 123 · function

```
uint32 FSkinWeightLookupVertexBuffer::GetStride() const
```

Возвращает результат sizeof с аргументами uint32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–124

```
124 Возвращает sizeof(uint32)
```

<a id="sym-1384259"></a>

## FSkinWeightLookupVertexBuffer::GetVertexDataSize

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 127 · function

```
uint32 FSkinWeightLookupVertexBuffer::GetVertexDataSize() const
```

AST · строки 127–128

```
128 Возвращает NumVertices * GetStride()
```

<a id="sym-1384260"></a>

## FSkinWeightLookupVertexBuffer::GetSRV

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 131 · function

```
FRHIShaderResourceView * FSkinWeightLookupVertexBuffer::GetSRV() const
```

AST · строки 131–132

```
132 Возвращает SRVValue
```

<a id="sym-1384261"></a>

## FSkinWeightLookupVertexBuffer::SetNeedsCPUAccess

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 135 · function

```
void FSkinWeightLookupVertexBuffer::SetNeedsCPUAccess(bool bInNeedsCPUAccess)
```

Выполняет присваивание bNeedsCPUAccess из bInNeedsCPUAccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–136

```
136 Записывает в bNeedsCPUAccess значение bInNeedsCPUAccess
```

<a id="sym-1384262"></a>

## FSkinWeightLookupVertexBuffer::GetNeedsCPUAccess

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 138 · function

```
bool FSkinWeightLookupVertexBuffer::GetNeedsCPUAccess() const
```

AST · строки 138–139

```
139 Возвращает bNeedsCPUAccess
```

<a id="sym-1384263"></a>

## FSkinWeightLookupVertexBuffer::CreateRHIBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 142 · prototype

```
FBufferRHIRef FSkinWeightLookupVertexBuffer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348387)

Комментарий исходника

```
Create an RHI vertex buffer with CPU data. CPU data may be discarded after creation (see TResourceArray::Discard)
```

<a id="sym-1384264"></a>

## FSkinWeightLookupVertexBuffer::InitRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 145 · prototype

```
void FSkinWeightLookupVertexBuffer::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348383)

Комментарий исходника

```
Similar to Init/ReleaseRHI but only update existing SRV so references to the SRV stays valid
```

<a id="sym-1384265"></a>

## FSkinWeightLookupVertexBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 146 · prototype

```
void FSkinWeightLookupVertexBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348384)

<a id="sym-1384266"></a>

## FSkinWeightLookupVertexBuffer::GetWeightOffsetAndInfluenceCount

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 148 · prototype

```
void FSkinWeightLookupVertexBuffer::GetWeightOffsetAndInfluenceCount(uint32 VertexIndex,uint32 & OutWeightOffset,uint32 & OutInfluenceCount) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348385)

<a id="sym-1384267"></a>

## FSkinWeightLookupVertexBuffer::SetWeightOffsetAndInfluenceCount

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 149 · prototype

```
void FSkinWeightLookupVertexBuffer::SetWeightOffsetAndInfluenceCount(uint32 VertexIndex,uint32 WeightOffset,uint32 InfluenceCount)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348386)

<a id="sym-1384268"></a>

## FSkinWeightLookupVertexBuffer::ResizeBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 156 · prototype

```
void FSkinWeightLookupVertexBuffer::ResizeBuffer(uint32 InNumVertices)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348375)

<a id="sym-1384269"></a>

## FSkinWeightLookupVertexBuffer::AllocateData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 159 · prototype

```
void FSkinWeightLookupVertexBuffer::AllocateData()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348380)

Комментарий исходника

```
Allocates the vertex data storage type.
```

<a id="sym-1384270"></a>

## FSkinWeightVertexData::FSkinWeightVertexData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 182 · function

```
FSkinWeightVertexData::FSkinWeightVertexData(bool InNeedsCPUAccess=false)
```

AST · строки 182–185

```
183 Инициализирует — : TStaticMeshVertexData<VertexDataType>(InNeedsCPUAccess)
184 Пустое тело функции.
```

<a id="sym-1384271"></a>

## FSkinWeightDataVertexBuffer::FSkinWeightDataVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 193 · prototype

```
FSkinWeightDataVertexBuffer::FSkinWeightDataVertexBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348388)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1384272"></a>

## FSkinWeightDataVertexBuffer::FSkinWeightDataVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 196 · prototype

```
FSkinWeightDataVertexBuffer::FSkinWeightDataVertexBuffer(const FSkinWeightDataVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348389)

Комментарий исходника

```
Constructor (copy)
```

<a id="sym-1384273"></a>

## FSkinWeightDataVertexBuffer::~FSkinWeightDataVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 199 · prototype

```
FSkinWeightDataVertexBuffer::~FSkinWeightDataVertexBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348390)

Комментарий исходника

```
Destructor.
```

<a id="sym-1384274"></a>

## FSkinWeightDataVertexBuffer::operator =

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 202 · prototype

```
FSkinWeightDataVertexBuffer & FSkinWeightDataVertexBuffer::operator =(const FSkinWeightDataVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348391)

Комментарий исходника

```
Assignment. Assumes that vertex buffer will be rebuilt
```

<a id="sym-1384275"></a>

## FSkinWeightDataVertexBuffer::CleanUp

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 205 · prototype

```
void FSkinWeightDataVertexBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348392)

Комментарий исходника

```
Delete existing resources
```

<a id="sym-1384276"></a>

## FSkinWeightDataVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 207 · prototype

```
void FSkinWeightDataVertexBuffer::Init(uint32 InNumWeights,uint32 InNumVertices)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348393)

<a id="sym-1384277"></a>

## FSkinWeightDataVertexBuffer::SerializeMetaData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 211 · prototype

```
void FSkinWeightDataVertexBuffer::SerializeMetaData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348396)

<a id="sym-1384278"></a>

## FSkinWeightDataVertexBuffer::SetMetaData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 212 · prototype

```
void FSkinWeightDataVertexBuffer::SetMetaData(uint32 InNumVertices,uint32 InMaxBoneInfluences,bool bInUse16BitBoneIndex,bool bInUse16BitBoneWeight)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348397)

<a id="sym-1384279"></a>

## FSkinWeightDataVertexBuffer::CopyMetaData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 213 · prototype

```
void FSkinWeightDataVertexBuffer::CopyMetaData(const FSkinWeightDataVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348398)

<a id="sym-1384280"></a>

## FSkinWeightDataVertexBuffer::InitRHI

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 216 · prototype

```
void FSkinWeightDataVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348403)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1384281"></a>

## FSkinWeightDataVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 217 · prototype

```
void FSkinWeightDataVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348404)

<a id="sym-1384282"></a>

## FSkinWeightDataVertexBuffer::GetFriendlyName

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 219 · function

```
FString FSkinWeightDataVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "SkeletalMesh Vertex Weights Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–220

```
220 Возвращает TEXT("SkeletalMesh Vertex Weights Data")
```

<a id="sym-1384283"></a>

## FSkinWeightDataVertexBuffer::GetNumVertices

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 223 · function

```
uint32 FSkinWeightDataVertexBuffer::GetNumVertices() const
```

AST · строки 223–224

```
224 Возвращает NumVertices
```

<a id="sym-1384284"></a>

## FSkinWeightDataVertexBuffer::GetNumBoneWeights

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 227 · function

```
uint32 FSkinWeightDataVertexBuffer::GetNumBoneWeights() const
```

AST · строки 227–228

```
228 Возвращает NumBoneWeights
```

<a id="sym-1384285"></a>

## FSkinWeightDataVertexBuffer::GetBoneIndexByteSize

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 231 · function

```
uint32 FSkinWeightDataVertexBuffer::GetBoneIndexByteSize() const
```

AST · строки 231–232

```
232 Возвращает (Use16BitBoneIndex() ? sizeof(FBoneIndex16) : sizeof(FBoneIndex8))
```

<a id="sym-1384286"></a>

## FSkinWeightDataVertexBuffer::GetBoneWeightByteSize

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 234 · function

```
uint32 FSkinWeightDataVertexBuffer::GetBoneWeightByteSize() const
```

AST · строки 234–237

```
236 Возвращает Use16BitBoneWeight() ? sizeof(uint16) : sizeof(uint8)
```

<a id="sym-1384287"></a>

## FSkinWeightDataVertexBuffer::GetBoneIndexAndWeightByteSize

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 239 · function

```
uint32 FSkinWeightDataVertexBuffer::GetBoneIndexAndWeightByteSize() const
```

AST · строки 239–242

```
241 Возвращает GetBoneIndexByteSize() + GetBoneWeightByteSize()
```

<a id="sym-1384288"></a>

## FSkinWeightDataVertexBuffer::GetConstantInfluencesVertexStride

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 245 · function

```
uint32 FSkinWeightDataVertexBuffer::GetConstantInfluencesVertexStride() const
```

AST · строки 245–246

```
246 Возвращает GetBoneIndexAndWeightByteSize() * MaxBoneInfluences
```

<a id="sym-1384289"></a>

## FSkinWeightDataVertexBuffer::GetConstantInfluencesBoneWeightsOffset

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 249 · function

```
uint32 FSkinWeightDataVertexBuffer::GetConstantInfluencesBoneWeightsOffset() const
```

AST · строки 249–250

```
250 Возвращает GetBoneIndexByteSize() * MaxBoneInfluences
```

<a id="sym-1384290"></a>

## FSkinWeightDataVertexBuffer::GetVertexDataSize

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 253 · function

```
uint32 FSkinWeightDataVertexBuffer::GetVertexDataSize() const
```

AST · строки 253–254

```
254 Возвращает NumBoneWeights * GetBoneIndexAndWeightByteSize()
```

<a id="sym-1384291"></a>

## FSkinWeightDataVertexBuffer::GetSRV

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 257 · function

```
FRHIShaderResourceView * FSkinWeightDataVertexBuffer::GetSRV() const
```

AST · строки 257–258

```
258 Возвращает SRVValue
```

<a id="sym-1384292"></a>

## FSkinWeightDataVertexBuffer::SetNeedsCPUAccess

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 261 · function

```
void FSkinWeightDataVertexBuffer::SetNeedsCPUAccess(bool bInNeedsCPUAccess)
```

Выполняет присваивание bNeedsCPUAccess из bInNeedsCPUAccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–262

```
262 Записывает в bNeedsCPUAccess значение bInNeedsCPUAccess
```

<a id="sym-1384293"></a>

## FSkinWeightDataVertexBuffer::GetNeedsCPUAccess

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 264 · function

```
bool FSkinWeightDataVertexBuffer::GetNeedsCPUAccess() const
```

AST · строки 264–265

```
265 Возвращает bNeedsCPUAccess
```

<a id="sym-1384294"></a>

## FSkinWeightDataVertexBuffer::GetVariableBonesPerVertex

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 267 · function

```
bool FSkinWeightDataVertexBuffer::GetVariableBonesPerVertex() const
```

AST · строки 267–268

```
268 Возвращает bVariableBonesPerVertex
```

<a id="sym-1384295"></a>

## FSkinWeightDataVertexBuffer::SetMaxBoneInfluences

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 271 · prototype

```
void FSkinWeightDataVertexBuffer::SetMaxBoneInfluences(uint32 InMaxBoneInfluences)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348406)

Комментарий исходника

```
Set if this will have extra streams for bone indices & weights.
```

<a id="sym-1384296"></a>

## FSkinWeightDataVertexBuffer::GetMaxBoneInfluences

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 273 · function

```
uint32 FSkinWeightDataVertexBuffer::GetMaxBoneInfluences() const
```

AST · строки 273–274

```
274 Возвращает MaxBoneInfluences
```

<a id="sym-1384297"></a>

## FSkinWeightDataVertexBuffer::SetUse16BitBoneIndex

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 276 · function

```
void FSkinWeightDataVertexBuffer::SetUse16BitBoneIndex(bool bInUse16BitBoneIndex)
```

Выполняет присваивание bUse16BitBoneIndex из bInUse16BitBoneIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–277

```
277 Записывает в bUse16BitBoneIndex значение bInUse16BitBoneIndex
```

<a id="sym-1384298"></a>

## FSkinWeightDataVertexBuffer::Use16BitBoneIndex

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 279 · function

```
bool FSkinWeightDataVertexBuffer::Use16BitBoneIndex() const
```

AST · строки 279–280

```
280 Возвращает bUse16BitBoneIndex
```

<a id="sym-1384299"></a>

## FSkinWeightDataVertexBuffer::SetUse16BitBoneWeight

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 282 · function

```
void FSkinWeightDataVertexBuffer::SetUse16BitBoneWeight(bool bInUse16BitBoneWeight)
```

Выполняет присваивание bUse16BitBoneWeight из bInUse16BitBoneWeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–283

```
283 Записывает в bUse16BitBoneWeight значение bInUse16BitBoneWeight
```

<a id="sym-1384300"></a>

## FSkinWeightDataVertexBuffer::Use16BitBoneWeight

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 285 · function

```
bool FSkinWeightDataVertexBuffer::Use16BitBoneWeight() const
```

AST · строки 285–286

```
286 Возвращает bUse16BitBoneWeight
```

<a id="sym-1384301"></a>

## FSkinWeightDataVertexBuffer::GetBoneInfluenceType

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 290 · prototype

```
GPUSkinBoneInfluenceType FSkinWeightDataVertexBuffer::GetBoneInfluenceType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1384302"></a>

## FSkinWeightDataVertexBuffer::GetRigidWeightBone

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 291 · prototype

```
bool FSkinWeightDataVertexBuffer::GetRigidWeightBone(uint32 VertexWeightOffset,uint32 VertexInfluenceCount,int32 & OutBoneIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348407)

<a id="sym-1384303"></a>

## FSkinWeightDataVertexBuffer::GetBoneIndex

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 292 · prototype

```
uint32 FSkinWeightDataVertexBuffer::GetBoneIndex(uint32 VertexWeightOffset,uint32 VertexInfluenceCount,uint32 InfluenceIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348408)

<a id="sym-1384304"></a>

## FSkinWeightDataVertexBuffer::SetBoneIndex

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 293 · prototype

```
void FSkinWeightDataVertexBuffer::SetBoneIndex(uint32 VertexWeightOffset,uint32 VertexInfluenceCount,uint32 InfluenceIndex,uint32 BoneIndex)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348409)

<a id="sym-1384305"></a>

## FSkinWeightDataVertexBuffer::GetBoneWeight

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 294 · prototype

```
uint16 FSkinWeightDataVertexBuffer::GetBoneWeight(uint32 VertexWeightOffset,uint32 VertexInfluenceCount,uint32 InfluenceIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348410)

<a id="sym-1384306"></a>

## FSkinWeightDataVertexBuffer::SetBoneWeight

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 295 · prototype

```
void FSkinWeightDataVertexBuffer::SetBoneWeight(uint32 VertexWeightOffset,uint32 VertexInfluenceCount,uint32 InfluenceIndex,uint16 BoneWeight)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348411)

<a id="sym-1384307"></a>

## FSkinWeightDataVertexBuffer::ResetVertexBoneWeights

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 296 · prototype

```
void FSkinWeightDataVertexBuffer::ResetVertexBoneWeights(uint32 VertexWeightOffset,uint32 VertexInfluenceCount)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348412)

<a id="sym-1384308"></a>

## FSkinWeightDataVertexBuffer::CopyDataFromBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 298 · prototype

```
void FSkinWeightDataVertexBuffer::CopyDataFromBuffer(const uint8 * InSkinWeightData,uint32 InNumVertices)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348413)

<a id="sym-1384309"></a>

## FSkinWeightDataVertexBuffer::CreateRHIBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 301 · prototype

```
FBufferRHIRef FSkinWeightDataVertexBuffer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348399)

Комментарий исходника

```
Create an RHI vertex buffer with CPU data. CPU data may be discarded after creation (see TResourceArray::Discard)
```

<a id="sym-1384310"></a>

## FSkinWeightDataVertexBuffer::InitRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 304 · prototype

```
void FSkinWeightDataVertexBuffer::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348400)

Комментарий исходника

```
Similar to Init/ReleaseRHI but only update existing SRV so references to the SRV stays valid
```

<a id="sym-1384311"></a>

## FSkinWeightDataVertexBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 305 · prototype

```
void FSkinWeightDataVertexBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348401)

<a id="sym-1384312"></a>

## FSkinWeightDataVertexBuffer::IsWeightDataValid

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 307 · prototype

```
bool FSkinWeightDataVertexBuffer::IsWeightDataValid() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348402)

<a id="sym-1384313"></a>

## FSkinWeightDataVertexBuffer::GetWeightData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 309 · function

```
const uint8 * FSkinWeightDataVertexBuffer::GetWeightData() const
```

AST · строки 309–312

```
311 Возвращает Data
```

<a id="sym-1384314"></a>

## FSkinWeightDataVertexBuffer::GetWeightData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 314 · function

```
uint8 * FSkinWeightDataVertexBuffer::GetWeightData()
```

AST · строки 314–317

```
316 Возвращает Data
```

<a id="sym-1384315"></a>

## FSkinWeightDataVertexBuffer::ResizeBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 324 · prototype

```
void FSkinWeightDataVertexBuffer::ResizeBuffer(uint32 InNumWeights,uint32 InNumVertices)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348394)

<a id="sym-1384316"></a>

## FSkinWeightDataVertexBuffer::GetPixelFormat

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 326 · function

```
EPixelFormat FSkinWeightDataVertexBuffer::GetPixelFormat() const
```

Выбирает возвращаемое выражение по условию bVariableBonesPerVertex. При истинном условии вычисляется PF_R8_UINT, при ложном — PF_R32_UINT.

AST · строки 326–327

```
327 Возвращает bVariableBonesPerVertex ? PF_R8_UINT : PF_R32_UINT
```

<a id="sym-1384317"></a>

## FSkinWeightDataVertexBuffer::GetPixelFormatStride

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 329 · function

```
uint32 FSkinWeightDataVertexBuffer::GetPixelFormatStride() const
```

Выбирает возвращаемое выражение по условию bVariableBonesPerVertex. При истинном условии вычисляется 1, при ложном — 4.

AST · строки 329–330

```
330 Возвращает bVariableBonesPerVertex ? 1 : 4
```

<a id="sym-1384318"></a>

## FSkinWeightDataVertexBuffer::AllocateData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 359 · prototype

```
void FSkinWeightDataVertexBuffer::AllocateData()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348405)

Комментарий исходника

```
Allocates the vertex data storage type.
```

<a id="sym-1384319"></a>

## FSkinWeightVertexBuffer::FSkinWeightVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 367 · prototype

```
FSkinWeightVertexBuffer::FSkinWeightVertexBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348414)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1384320"></a>

## FSkinWeightVertexBuffer::FSkinWeightVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 370 · prototype

```
FSkinWeightVertexBuffer::FSkinWeightVertexBuffer(const FSkinWeightVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348415)

Комментарий исходника

```
Constructor (copy)
```

<a id="sym-1384321"></a>

## FSkinWeightVertexBuffer::~FSkinWeightVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 373 · prototype

```
FSkinWeightVertexBuffer::~FSkinWeightVertexBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348416)

Комментарий исходника

```
Destructor.
```

<a id="sym-1384322"></a>

## FSkinWeightVertexBuffer::operator =

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 376 · prototype

```
FSkinWeightVertexBuffer & FSkinWeightVertexBuffer::operator =(const FSkinWeightVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348417)

Комментарий исходника

```
Assignment. Assumes that vertex buffer will be rebuilt
```

<a id="sym-1384323"></a>

## FSkinWeightVertexBuffer::CleanUp

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 379 · prototype

```
void FSkinWeightVertexBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348418)

Комментарий исходника

```
Delete existing resources
```

<a id="sym-1384324"></a>

## FSkinWeightVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 383 · prototype

```
void FSkinWeightVertexBuffer::Init(const TArray<FSoftSkinVertex> & InVertices)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348436)

Комментарий исходника

```
Init from another skin weight buffer
```

<a id="sym-1384325"></a>

## FSkinWeightVertexBuffer::operator =

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 387 · prototype

```
FSkinWeightVertexBuffer & FSkinWeightVertexBuffer::operator =(const TArray<FSkinWeightInfo> & InWeights)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348437)

Комментарий исходника

```
Assignment operator for assigning array of weights to this buffer
```

<a id="sym-1384326"></a>

## FSkinWeightVertexBuffer::GetSkinWeights

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 388 · prototype

```
void FSkinWeightVertexBuffer::GetSkinWeights(TArray<FSkinWeightInfo> & OutVertices) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348438)

<a id="sym-1384327"></a>

## FSkinWeightVertexBuffer::GetVertexSkinWeights

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 389 · prototype

```
FSkinWeightInfo FSkinWeightVertexBuffer::GetVertexSkinWeights(uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348439)

<a id="sym-1384328"></a>

## FSkinWeightVertexBuffer::CopySkinWeightRawDataFromBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 391 · prototype

```
void FSkinWeightVertexBuffer::CopySkinWeightRawDataFromBuffer(const uint8 * InSkinWeightData,uint32 InNumVertices)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348440)

<a id="sym-1384329"></a>

## FSkinWeightVertexBuffer::SerializeMetaData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 395 · prototype

```
void FSkinWeightVertexBuffer::SerializeMetaData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348421)

<a id="sym-1384330"></a>

## FSkinWeightVertexBuffer::CopyMetaData

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 396 · prototype

```
void FSkinWeightVertexBuffer::CopyMetaData(const FSkinWeightVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348422)

<a id="sym-1384331"></a>

## FSkinWeightVertexBuffer::GetNumVertices

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 399 · function

```
uint32 FSkinWeightVertexBuffer::GetNumVertices() const
```

Возвращает результат DataVertexBuffer.GetNumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–400

```
400 Возвращает DataVertexBuffer.GetNumVertices()
```

<a id="sym-1384332"></a>

## FSkinWeightVertexBuffer::GetVertexDataSize

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 403 · function

```
uint32 FSkinWeightVertexBuffer::GetVertexDataSize() const
```

AST · строки 403–404

```
404 Возвращает LookupVertexBuffer.GetVertexDataSize() + DataVertexBuffer.GetVertexDataSize()
```

<a id="sym-1384333"></a>

## FSkinWeightVertexBuffer::SetNeedsCPUAccess

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 406 · function

```
void FSkinWeightVertexBuffer::SetNeedsCPUAccess(bool bInNeedsCPUAccess)
```

AST · строки 406–410

```
408 Вызывает DataVertexBuffer.SetNeedsCPUAccess(bInNeedsCPUAccess)
409 Вызывает LookupVertexBuffer.SetNeedsCPUAccess(bInNeedsCPUAccess)
```

<a id="sym-1384334"></a>

## FSkinWeightVertexBuffer::GetNeedsCPUAccess

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 412 · function

```
bool FSkinWeightVertexBuffer::GetNeedsCPUAccess() const
```

Возвращает результат DataVertexBuffer.GetNeedsCPUAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–413

```
413 Возвращает DataVertexBuffer.GetNeedsCPUAccess()
```

<a id="sym-1384335"></a>

## FSkinWeightVertexBuffer::SetMaxBoneInfluences

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 415 · function

```
void FSkinWeightVertexBuffer::SetMaxBoneInfluences(uint32 InMaxBoneInfluences)
```

Передаёт управление DataVertexBuffer.SetMaxBoneInfluences с аргументами InMaxBoneInfluences. Сам вызов записан как отдельная инструкция.

AST · строки 415–416

```
416 Вызывает DataVertexBuffer.SetMaxBoneInfluences(InMaxBoneInfluences)
```

<a id="sym-1384336"></a>

## FSkinWeightVertexBuffer::GetMaxBoneInfluences

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 418 · function

```
uint32 FSkinWeightVertexBuffer::GetMaxBoneInfluences() const
```

Возвращает результат DataVertexBuffer.GetMaxBoneInfluences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–419

```
419 Возвращает DataVertexBuffer.GetMaxBoneInfluences()
```

<a id="sym-1384337"></a>

## FSkinWeightVertexBuffer::SetUse16BitBoneIndex

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 421 · function

```
void FSkinWeightVertexBuffer::SetUse16BitBoneIndex(bool bInUse16BitBoneIndex)
```

Передаёт управление DataVertexBuffer.SetUse16BitBoneIndex с аргументами bInUse16BitBoneIndex. Сам вызов записан как отдельная инструкция.

AST · строки 421–422

```
422 Вызывает DataVertexBuffer.SetUse16BitBoneIndex(bInUse16BitBoneIndex)
```

<a id="sym-1384338"></a>

## FSkinWeightVertexBuffer::Use16BitBoneIndex

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 424 · function

```
bool FSkinWeightVertexBuffer::Use16BitBoneIndex() const
```

Возвращает результат DataVertexBuffer.Use16BitBoneIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–425

```
425 Возвращает DataVertexBuffer.Use16BitBoneIndex()
```

<a id="sym-1384339"></a>

## FSkinWeightVertexBuffer::SetUse16BitBoneWeight

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 427 · function

```
void FSkinWeightVertexBuffer::SetUse16BitBoneWeight(bool bInUse16BitBoneWeight)
```

Передаёт управление DataVertexBuffer.SetUse16BitBoneWeight с аргументами bInUse16BitBoneWeight. Сам вызов записан как отдельная инструкция.

AST · строки 427–428

```
428 Вызывает DataVertexBuffer.SetUse16BitBoneWeight(bInUse16BitBoneWeight)
```

<a id="sym-1384340"></a>

## FSkinWeightVertexBuffer::Use16BitBoneWeight

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 430 · function

```
bool FSkinWeightVertexBuffer::Use16BitBoneWeight() const
```

Возвращает результат DataVertexBuffer.Use16BitBoneWeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–431

```
431 Возвращает DataVertexBuffer.Use16BitBoneWeight()
```

<a id="sym-1384341"></a>

## FSkinWeightVertexBuffer::GetBoneIndexByteSize

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 433 · function

```
uint32 FSkinWeightVertexBuffer::GetBoneIndexByteSize() const
```

Возвращает результат DataVertexBuffer.GetBoneIndexByteSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–434

```
434 Возвращает DataVertexBuffer.GetBoneIndexByteSize()
```

<a id="sym-1384342"></a>

## FSkinWeightVertexBuffer::GetBoneWeightByteSize

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 436 · function

```
uint32 FSkinWeightVertexBuffer::GetBoneWeightByteSize() const
```

Возвращает результат DataVertexBuffer.GetBoneWeightByteSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–437

```
437 Возвращает DataVertexBuffer.GetBoneWeightByteSize()
```

<a id="sym-1384343"></a>

## FSkinWeightVertexBuffer::GetBoneIndexAndWeightByteSize

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 439 · function

```
uint32 FSkinWeightVertexBuffer::GetBoneIndexAndWeightByteSize() const
```

Возвращает результат DataVertexBuffer.GetBoneIndexAndWeightByteSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–440

```
440 Возвращает DataVertexBuffer.GetBoneIndexAndWeightByteSize()
```

<a id="sym-1384344"></a>

## FSkinWeightVertexBuffer::GetVariableBonesPerVertex

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 442 · function

```
bool FSkinWeightVertexBuffer::GetVariableBonesPerVertex() const
```

Возвращает результат DataVertexBuffer.GetVariableBonesPerVertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–443

```
443 Возвращает DataVertexBuffer.GetVariableBonesPerVertex()
```

<a id="sym-1384345"></a>

## FSkinWeightVertexBuffer::GetConstantInfluencesVertexStride

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 445 · function

```
uint32 FSkinWeightVertexBuffer::GetConstantInfluencesVertexStride() const
```

Возвращает результат DataVertexBuffer.GetConstantInfluencesVertexStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–446

```
446 Возвращает DataVertexBuffer.GetConstantInfluencesVertexStride()
```

<a id="sym-1384346"></a>

## FSkinWeightVertexBuffer::GetConstantInfluencesBoneWeightsOffset

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 448 · function

```
uint32 FSkinWeightVertexBuffer::GetConstantInfluencesBoneWeightsOffset() const
```

Возвращает результат DataVertexBuffer.GetConstantInfluencesBoneWeightsOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–449

```
449 Возвращает DataVertexBuffer.GetConstantInfluencesBoneWeightsOffset()
```

<a id="sym-1384347"></a>

## FSkinWeightVertexBuffer::GetDataVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 451 · function

```
FSkinWeightDataVertexBuffer * FSkinWeightVertexBuffer::GetDataVertexBuffer()
```

Применяет унарный оператор & к DataVertexBuffer и возвращает результат.

AST · строки 451–452

```
452 Возвращает &DataVertexBuffer
```

<a id="sym-1384348"></a>

## FSkinWeightVertexBuffer::GetDataVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 454 · function

```
const FSkinWeightDataVertexBuffer * FSkinWeightVertexBuffer::GetDataVertexBuffer() const
```

Применяет унарный оператор & к DataVertexBuffer и возвращает результат.

AST · строки 454–455

```
455 Возвращает &DataVertexBuffer
```

<a id="sym-1384349"></a>

## FSkinWeightVertexBuffer::GetLookupVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 457 · function

```
const FSkinWeightLookupVertexBuffer * FSkinWeightVertexBuffer::GetLookupVertexBuffer() const
```

Применяет унарный оператор & к LookupVertexBuffer и возвращает результат.

AST · строки 457–458

```
458 Возвращает &LookupVertexBuffer
```

<a id="sym-1384350"></a>

## FSkinWeightVertexBuffer::CreateRHIBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 460 · prototype

```
FSkinWeightRHIInfo FSkinWeightVertexBuffer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348423)

<a id="sym-1384351"></a>

## FSkinWeightVertexBuffer::GetBoneInfluenceType

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 462 · prototype

```
GPUSkinBoneInfluenceType FSkinWeightVertexBuffer::GetBoneInfluenceType() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348424)

<a id="sym-1384352"></a>

## FSkinWeightVertexBuffer::GetVertexInfluenceOffsetCount

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 463 · prototype

```
void FSkinWeightVertexBuffer::GetVertexInfluenceOffsetCount(uint32 VertexIndex,uint32 & VertexWeightOffset,uint32 & VertexInfluenceCount) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348425)

<a id="sym-1384353"></a>

## FSkinWeightVertexBuffer::GetRigidWeightBone

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 464 · prototype

```
bool FSkinWeightVertexBuffer::GetRigidWeightBone(uint32 VertexIndex,int32 & OutBoneIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348426)

<a id="sym-1384354"></a>

## FSkinWeightVertexBuffer::GetBoneIndex

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 465 · prototype

```
uint32 FSkinWeightVertexBuffer::GetBoneIndex(uint32 VertexIndex,uint32 InfluenceIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348427)

<a id="sym-1384355"></a>

## FSkinWeightVertexBuffer::SetBoneIndex

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 466 · prototype

```
void FSkinWeightVertexBuffer::SetBoneIndex(uint32 VertexIndex,uint32 InfluenceIndex,uint32 BoneIndex)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348428)

<a id="sym-1384356"></a>

## FSkinWeightVertexBuffer::GetBoneWeight

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 467 · prototype

```
uint16 FSkinWeightVertexBuffer::GetBoneWeight(uint32 VertexIndex,uint32 InfluenceIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348429)

<a id="sym-1384357"></a>

## FSkinWeightVertexBuffer::SetBoneWeight

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 468 · prototype

```
void FSkinWeightVertexBuffer::SetBoneWeight(uint32 VertexIndex,uint32 InfluenceIndex,uint16 BoneWeight)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348430)

<a id="sym-1384358"></a>

## FSkinWeightVertexBuffer::ResetVertexBoneWeights

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 469 · prototype

```
void FSkinWeightVertexBuffer::ResetVertexBoneWeights(uint32 VertexIndex)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348431)

<a id="sym-1384359"></a>

## FSkinWeightVertexBuffer::RebuildLookupVertexBuffer

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 473 · prototype

```
void FSkinWeightVertexBuffer::RebuildLookupVertexBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348419)

Комментарий исходника

```
Should only be called for legacy meshes or meshes that don't really have a LookupVertexBuffer, for example created in realtime.
All variable influence meshes imported after the FAnimObjectVersion::UnlimitedBoneInfluences version already have a LookupVertexBuffer
```

<a id="sym-1384360"></a>

## FSkinWeightVertexBuffer::SetOwnerName

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 476 · prototype

```
void FSkinWeightVertexBuffer::SetOwnerName(const FName & OwnerName)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348432)

Комментарий исходника

```
SetOwnerName should be called before BeginInitResources for the owner name to be successfully tracked.
```

<a id="sym-1384361"></a>

## FSkinWeightVertexBuffer::BeginInitResources

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 477 · prototype

```
void FSkinWeightVertexBuffer::BeginInitResources()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348433)

<a id="sym-1384362"></a>

## FSkinWeightVertexBuffer::BeginReleaseResources

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 478 · prototype

```
void FSkinWeightVertexBuffer::BeginReleaseResources()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348434)

<a id="sym-1384363"></a>

## FSkinWeightVertexBuffer::ReleaseResources

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 479 · prototype

```
void FSkinWeightVertexBuffer::ReleaseResources()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348435)

<a id="sym-1384364"></a>

## FSkinWeightVertexBuffer::InitRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 482 · function

```
void FSkinWeightVertexBuffer::InitRHIForStreaming(const FSkinWeightRHIInfo & RHIInfo,FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 482–486

```
484 Вызывает DataVertexBuffer.InitRHIForStreaming(RHIInfo.DataVertexBufferRHI, Batcher)
485 Вызывает LookupVertexBuffer.InitRHIForStreaming(RHIInfo.LookupVertexBufferRHI, Batcher)
```

<a id="sym-1384365"></a>

## FSkinWeightVertexBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkinWeightVertexBuffer.h, строка 488 · function

```
void FSkinWeightVertexBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 488–492

```
490 Вызывает DataVertexBuffer.ReleaseRHIForStreaming(Batcher)
491 Вызывает LookupVertexBuffer.ReleaseRHIForStreaming(Batcher)
```

<a id="sym-1384366"></a>

## GetTentDistribution

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 18 · function

```
FTentDistribution GetTentDistribution(const USkyAtmosphereComponent & SkyAtmosphereComponent)
```

AST · строки 18–18

```
18 Возвращает SkyAtmosphereComponent.OtherTentDistribution
```

<a id="sym-1384367"></a>

## GetTentDistribution

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 19 · function

```
FTentDistribution GetTentDistribution(const FSkyAtmosphereDynamicState & Ds)
```

AST · строки 19–26

```
21 Объявляет — FTentDistribution D;
22 Записывает в D.TipAltitude значение Ds.OtherTentDistributionTipAltitude
23 Записывает в D.TipValue значение Ds.OtherTentDistributionTipValue
24 Записывает в D.Width значение Ds.OtherTentDistributionWidth
25 Возвращает D
```

<a id="sym-1384368"></a>

## FAtmosphereSetup::ComputeAtmosphereVersion

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 29 · function

```
void FAtmosphereSetup::ComputeAtmosphereVersion()
```

AST · строки 29–50

```
31 Объявляет — uint32 Crc = 0;
32 Записывает в Crc значение FCrc::MemCrc32((void*)&BottomRadiusKm, sizeof(float), Crc)
33 Записывает в Crc значение FCrc::MemCrc32((void*)&TopRadiusKm, sizeof(float), Crc)
34 Записывает в Crc значение FCrc::MemCrc32((void*)&MultiScatteringFactor, sizeof(float), Crc)
35 Записывает в Crc значение FCrc::MemCrc32((void*)&RayleighScattering.R, 4 * sizeof(float), Crc)
36 Записывает в Crc значение FCrc::MemCrc32((void*)&RayleighDensityExpScale, sizeof(float), Crc)
37 Записывает в Crc значение FCrc::MemCrc32((void*)&MieScattering.R, 4 * sizeof(float), Crc)
38 Записывает в Crc значение FCrc::MemCrc32((void*)&MieExtinction.R, 4 * sizeof(float), Crc)
39 Записывает в Crc значение FCrc::MemCrc32((void*)&MieAbsorption.R, 4 * sizeof(float), Crc)
40 Записывает в Crc значение FCrc::MemCrc32((void*)&MieDensityExpScale, sizeof(float), Crc)
41 Записывает в Crc значение FCrc::MemCrc32((void*)&MiePhaseG, sizeof(float), Crc)
42 Записывает в Crc значение FCrc::MemCrc32((void*)&AbsorptionExtinction.R, 4 * sizeof(float), Crc)
43 Записывает в Crc значение FCrc::MemCrc32((void*)&AbsorptionDensity0LayerWidth, sizeof(float), Crc)
44 Записывает в Crc значение FCrc::MemCrc32((void*)&AbsorptionDensity0ConstantTerm, sizeof(float), Crc)
45 Записывает в Crc значение FCrc::MemCrc32((void*)&AbsorptionDensity0LinearTerm, sizeof(float), Crc)
46 Записывает в Crc значение FCrc::MemCrc32((void*)&AbsorptionDensity1ConstantTerm, sizeof(float), Crc)
47 Записывает в Crc значение FCrc::MemCrc32((void*)&AbsorptionDensity1LinearTerm, sizeof(float), Crc)
48 Записывает в Crc значение FCrc::MemCrc32((void*)&GroundAlbedo.R, 4 * sizeof(float), Crc)
49 Записывает в TransmittanceAndMultiScatteringLUTsVersion значение Crc
```

<a id="sym-1384369"></a>

## FAtmosphereSetup::InternalInit

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 52 · function

```
void FAtmosphereSetup::InternalInit(const T & SkyAtmosphereComponent)
```

AST · строки 52–146

```
55 Объявляет — auto TentToCoefficients = [](const FTentDistribution& Tent, float& LayerWidth, float& LinTerm0, float& LinTerm1, float& ConstTerm0, float& ConstTerm1) { if (Tent.Width > 0.0f && Tent.TipValue > 0.0f) { const float px = Tent.TipAltitude; const float py = Tent.TipValue; const float slope = Tent.TipValue / Tent.Width; LayerWidth = px; LinTerm0 = slope; LinTerm1 = -slope; ConstTerm0 = py - px * LinTerm0; ConstTerm1 = py - px * LinTerm1; } else { LayerWidth = 0.0f; LinTerm0 = 0.0f; LinTerm1 = 0.0f; ConstTerm0 = 0.0f; ConstTerm1 = 0.0f; } };
78 Записывает в BottomRadiusKm значение SkyAtmosphereComponent.BottomRadius
79 Записывает в TopRadiusKm значение SkyAtmosphereComponent.BottomRadius + FMath::Max(0.1f, SkyAtmosphereComponent.AtmosphereHeight)
80 Записывает в GroundAlbedo значение FLinearColor(SkyAtmosphereComponent.GroundAlbedo)
81 Записывает в MultiScatteringFactor значение FMath::Clamp(SkyAtmosphereComponent.MultiScatteringFactor, 0.0f, 100.0f)
83 Объявляет — auto ConvertCoefficientsFromSRGBToWorkingColorSpace = [](FLinearColor CoeffSRGB) { using namespace UE::Color; const FColorSpace& WorkingColorSpace = FColorSpace::GetWorking(); if (WorkingColorSpace.IsSRGB()) { return CoeffSRGB; } else { // Compute the transmittance color from the coefficients. FLinearColor Transmittance = FLinearColor( FMath::Exp(-CoeffSRGB.R), FMath::Exp(-CoeffSRGB.G), FMath::Exp(-CoeffSRGB.B)); // Convert transmittance color from sRGB to working color space. Transmittance = FColorSpaceTransform::GetSRGBToWorkingColorSpace().Apply(Transmittance); // New we have a transmittance in working color space, convert it back to coefficients for this working color space. return FLinearColor( -FMath::Loge(FMath::Max(0.00001, Transmittance.R)), -FMath::Loge(FMath::Max(0.00001, Transmittance.G)), -FMath::Loge(FMath::Max(0.00001, Transmittance.B))); } };
113 Записывает в RayleighScattering значение (SkyAtmosphereComponent.RayleighScattering * SkyAtmosphereComponent.RayleighScatteringScale).GetClamped(0.0f, 1e38f)
114 Записывает в RayleighScattering значение ConvertCoefficientsFromSRGBToWorkingColorSpace(RayleighScattering)
116 Записывает в RayleighDensityExpScale значение -1.0f / SkyAtmosphereComponent.RayleighExponentialDistribution
122 Записывает в MieScattering значение (SkyAtmosphereComponent.MieScattering * SkyAtmosphereComponent.MieScatteringScale).GetClamped(0.0f, 1e38f)
123 Записывает в MieScattering значение ConvertCoefficientsFromSRGBToWorkingColorSpace(MieScattering)
125 Записывает в MieAbsorption значение (SkyAtmosphereComponent.MieAbsorption * SkyAtmosphereComponent.MieAbsorptionScale).GetClamped(0.0f, 1e38f)
126 Записывает в MieAbsorption значение ConvertCoefficientsFromSRGBToWorkingColorSpace(MieAbsorption)
128 Записывает в MieExtinction значение MieScattering + MieAbsorption
129 Записывает в MiePhaseG значение SkyAtmosphereComponent.MieAnisotropy
130 Записывает в MieDensityExpScale значение -1.0f / SkyAtmosphereComponent.MieExponentialDistribution
135 Записывает в AbsorptionExtinction значение (SkyAtmosphereComponent.OtherAbsorption * SkyAtmosphereComponent.OtherAbsorptionScale).GetClamped(0.0f, 1e38f)
136 Записывает в AbsorptionExtinction значение ConvertCoefficientsFromSRGBToWorkingColorSpace(AbsorptionExtinction)
138 Вызывает TentToCoefficients(GetTentDistribution(SkyAtmosphereComponent), AbsorptionDensity0LayerWidth, AbsorptionDensity0LinearTerm, AbsorptionDensity1LinearTerm, AbsorptionDensity0ConstantTerm, AbsorptionDensity1ConstantTerm)
141 Записывает в TransmittanceMinLightElevationAngle значение SkyAtmosphereComponent.TransmittanceMinLightElevationAngle
143 Вызывает UpdateTransform(SkyAtmosphereComponent.GetComponentTransform(), uint8(SkyAtmosphereComponent.TransformMode))
145 Вызывает ComputeAtmosphereVersion()
```

<a id="sym-1384370"></a>

## FAtmosphereSetup::InternalInit::__anon6172127b0102

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 56 · function

```
FAtmosphereSetup::InternalInit::__anon6172127b0102(const FTentDistribution& Tent, float& LayerWidth, float& LinTerm0, float& LinTerm1, float& ConstTerm0, float& ConstTerm1)
```

Лямбда AST · строки 56–76

```
55 Захват лямбды — []
57 Если (Tent.Width > 0.0f && Tent.TipValue > 0.0f)
59   Объявляет — const float px = Tent.TipAltitude;
60   Объявляет — const float py = Tent.TipValue;
61   Объявляет — const float slope = Tent.TipValue / Tent.Width;
62   Записывает в LayerWidth значение px
63   Записывает в LinTerm0 значение slope
64   Записывает в LinTerm1 значение -slope
65   Записывает в ConstTerm0 значение py - px * LinTerm0
66   Записывает в ConstTerm1 значение py - px * LinTerm1
68 Иначе
70   Записывает в LayerWidth значение 0.0f
71   Записывает в LinTerm0 значение 0.0f
72   Записывает в LinTerm1 значение 0.0f
73   Записывает в ConstTerm0 значение 0.0f
74   Записывает в ConstTerm1 значение 0.0f
```

<a id="sym-1384371"></a>

## FAtmosphereSetup::InternalInit::__anon6172127b0202

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 84 · function

```
FAtmosphereSetup::InternalInit::__anon6172127b0202(FLinearColor CoeffSRGB)
```

Лямбда AST · строки 84–109

```
83 Захват лямбды — []
85 Объявляет — using namespace UE::Color;
87 Объявляет — const FColorSpace& WorkingColorSpace = FColorSpace::GetWorking();
88 Если (WorkingColorSpace.IsSRGB())
90   Возвращает CoeffSRGB
92 Иначе
95   Объявляет — FLinearColor Transmittance = FLinearColor( FMath::Exp(-CoeffSRGB.R), FMath::Exp(-CoeffSRGB.G), FMath::Exp(-CoeffSRGB.B));
101   Записывает в Transmittance значение FColorSpaceTransform::GetSRGBToWorkingColorSpace().Apply(Transmittance)
104   Возвращает FLinearColor( -FMath::Loge(FMath::Max(0.00001, Transmittance.R)), -FMath::Loge(FMath::Max(0.00001, Transmittance.G)), -FMath::Loge(FMath::Max(0.00001, Transmittance.B)))
```

<a id="sym-1384372"></a>

## FAtmosphereSetup::FAtmosphereSetup

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 149 · function

```
FAtmosphereSetup::FAtmosphereSetup(const USkyAtmosphereComponent & SkyAtmosphereComponent)
```

Передаёт управление InternalInit с аргументами SkyAtmosphereComponent. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает InternalInit(SkyAtmosphereComponent)
```

<a id="sym-1384373"></a>

## FAtmosphereSetup::FAtmosphereSetup

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 154 · function

```
FAtmosphereSetup::FAtmosphereSetup(const FSkyAtmosphereDynamicState & Ds)
```

Передаёт управление InternalInit с аргументами Ds. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает InternalInit(Ds)
```

<a id="sym-1384374"></a>

## FAtmosphereSetup::ApplyWorldOffset

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 159 · function

```
void FAtmosphereSetup::ApplyWorldOffset(const FVector & InOffset)
```

AST · строки 159–162

```
161 Обновляет PlanetCenterKm операцией += с InOffset * double(FAtmosphereSetup::CmToSkyUnit)
```

<a id="sym-1384375"></a>

## FAtmosphereSetup::UpdateTransform

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 164 · function

```
void FAtmosphereSetup::UpdateTransform(const FTransform & ComponentTransform,uint8 TranformMode)
```

AST · строки 164–180

```
166 Выбор ветви — switch (ESkyAtmosphereTransformMode(TranformMode))
168   Ветка ESkyAtmosphereTransformMode::PlanetTopAtAbsoluteWorldOrigin
169     Записывает в PlanetCenterKm значение FVector(0.0f, 0.0f, -BottomRadiusKm)
170     Выходит из ближайшего цикла или switch — break;
171   Ветка ESkyAtmosphereTransformMode::PlanetTopAtComponentTransform
172     Записывает в PlanetCenterKm значение FVector(0.0f, 0.0f, -BottomRadiusKm) + ComponentTransform.GetTranslation() * double(FAtmosphereSetup::CmToSkyUnit)
173     Выходит из ближайшего цикла или switch — break;
174   Ветка ESkyAtmosphereTransformMode::PlanetCenterAtComponentTransform
175     Записывает в PlanetCenterKm значение ComponentTransform.GetTranslation() * double(FAtmosphereSetup::CmToSkyUnit)
176     Выходит из ближайшего цикла или switch — break;
177   Ветка default
178     Вызывает check(false)
```

<a id="sym-1384376"></a>

## FAtmosphereSetup::GetTransmittanceAtGroundLevel

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 182 · function

```
FLinearColor FAtmosphereSetup::GetTransmittanceAtGroundLevel(const FVector & SunDirection) const
```

AST · строки 182–269

```
187 Объявляет — auto RayIntersectSphere = [&](FVector3f RayOrigin, FVector3f RayDirection, FVector3f SphereOrigin, float SphereRadius) { FVector3f LocalPosition = RayOrigin - SphereOrigin; float LocalPositionSqr = FVector3f::DotProduct(LocalPosition, LocalPosition); FVector3f QuadraticCoef; QuadraticCoef.X = FVector3f::DotProduct(RayDirection, RayDirection); QuadraticCoef.Y = 2.0f * FVector3f::DotProduct(RayDirection, LocalPosition); QuadraticCoef.Z = LocalPositionSqr - SphereRadius * SphereRadius; float Discriminant = QuadraticCoef.Y * QuadraticCoef.Y - 4.0f * QuadraticCoef.X * QuadraticCoef.Z; // Only continue if the ray intersects the sphere FVector2D Intersections = { -1.0f, -1.0f }; if (Discriminant >= 0) { float SqrtDiscriminant = sqrt(Discriminant); Intersections.X = (-QuadraticCoef.Y - 1.0f * SqrtDiscriminant) / (2 * QuadraticCoef.X); Intersections.Y = (-QuadraticCoef.Y + 1.0f * SqrtDiscriminant) / (2 * QuadraticCoef.X); } return Intersections; };
211 Объявляет — auto raySphereIntersectNearest = [&](FVector3f RayOrigin, FVector3f RayDirection, FVector3f SphereOrigin, float SphereRadius) { FVector2D sol = RayIntersectSphere(RayOrigin, RayDirection, SphereOrigin, SphereRadius); const float sol0 = sol.X; const float sol1 = sol.Y; if (sol0 < 0.0f && sol1 < 0.0f) { return -1.0f; } if (sol0 < 0.0f) { return FMath::Max(0.0f, sol1); } else if (sol1 < 0.0f) { return FMath::Max(0.0f, sol0); } return FMath::Max(0.0f, FMath::Min(sol0, sol1)); };
231 Объявляет — auto OpticalDepth = [&](FVector3f RayOrigin, FVector3f RayDirection) { float TMax = raySphereIntersectNearest(RayOrigin, RayDirection, FVector3f(0.0f, 0.0f, 0.0f), TopRadiusKm); FLinearColor OpticalDepthRGB = FLinearColor(ForceInitToZero); FVector3f VectorZero = FVector3f(ForceInitToZero); if (TMax > 0.0f) { const float SampleCount = 15.0f; const float SampleStep = 1.0f / SampleCount; const float SampleLength = SampleStep * TMax; for (float SampleT = 0.0f; SampleT < 1.0f; SampleT += SampleStep) { FVector3f Pos = RayOrigin + RayDirection * (TMax * SampleT); const float viewHeight = (FVector3f::Distance(Pos, VectorZero) - BottomRadiusKm); const float densityMie = FMath::Max(0.0f, FMath::Exp(MieDensityExpScale * viewHeight)); const float densityRay = FMath::Max(0.0f, FMath::Exp(RayleighDensityExpScale * viewHeight)); const float densityOzo = FMath::Clamp(viewHeight < AbsorptionDensity0LayerWidth ? AbsorptionDensity0LinearTerm * viewHeight + AbsorptionDensity0ConstantTerm : AbsorptionDensity1LinearTerm * viewHeight + AbsorptionDensity1ConstantTerm, 0.0f, 1.0f); FLinearColor SampleExtinction = densityMie * MieExtinction + densityRay * RayleighScattering + densityOzo * AbsorptionExtinction; OpticalDepthRGB += SampleLength * SampleExtinction; } } return OpticalDepthRGB; };
263 Объявляет — const FVector3f WorldPos = FVector3f(0.0f, 0.0f, BottomRadiusKm + 0.5);
264 Объявляет — FVector2D AzimuthElevation = FMath::GetAzimuthAndElevation(SunDirection, FVector::ForwardVector, FVector::LeftVector, FVector::UpVector);
265 Записывает в AzimuthElevation.Y значение FMath::Max(FMath::DegreesToRadians(TransmittanceMinLightElevationAngle), AzimuthElevation.Y)
266 Объявляет — const FVector3f WorldDir = FVector3f(FMath::Cos(AzimuthElevation.Y), 0.0f, FMath::Sin(AzimuthElevation.Y));
267 Объявляет — FLinearColor OpticalDepthRGB = OpticalDepth(WorldPos, WorldDir);
268 Возвращает FLinearColor(FMath::Exp(-OpticalDepthRGB.R), FMath::Exp(-OpticalDepthRGB.G), FMath::Exp(-OpticalDepthRGB.B))
```

<a id="sym-1384377"></a>

## FAtmosphereSetup::GetTransmittanceAtGroundLevel::__anon6172127b0302

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 188 · function

```
FAtmosphereSetup::GetTransmittanceAtGroundLevel::__anon6172127b0302(FVector3f RayOrigin, FVector3f RayDirection, FVector3f SphereOrigin, float SphereRadius)
```

Лямбда AST · строки 188–208

```
187 Захват лямбды — [&]
189 Объявляет — FVector3f LocalPosition = RayOrigin - SphereOrigin;
190 Объявляет — float LocalPositionSqr = FVector3f::DotProduct(LocalPosition, LocalPosition);
192 Объявляет — FVector3f QuadraticCoef;
193 Записывает в QuadraticCoef.X значение FVector3f::DotProduct(RayDirection, RayDirection)
194 Записывает в QuadraticCoef.Y значение 2.0f * FVector3f::DotProduct(RayDirection, LocalPosition)
195 Записывает в QuadraticCoef.Z значение LocalPositionSqr - SphereRadius * SphereRadius
197 Объявляет — float Discriminant = QuadraticCoef.Y * QuadraticCoef.Y - 4.0f * QuadraticCoef.X * QuadraticCoef.Z;
200 Объявляет — FVector2D Intersections = { -1.0f, -1.0f };
201 Если (Discriminant >= 0)
203   Объявляет — float SqrtDiscriminant = sqrt(Discriminant);
204   Записывает в Intersections.X значение (-QuadraticCoef.Y - 1.0f * SqrtDiscriminant) / (2 * QuadraticCoef.X)
205   Записывает в Intersections.Y значение (-QuadraticCoef.Y + 1.0f * SqrtDiscriminant) / (2 * QuadraticCoef.X)
207 Возвращает Intersections
```

<a id="sym-1384378"></a>

## FAtmosphereSetup::GetTransmittanceAtGroundLevel::__anon6172127b0402

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 212 · function

```
FAtmosphereSetup::GetTransmittanceAtGroundLevel::__anon6172127b0402(FVector3f RayOrigin, FVector3f RayDirection, FVector3f SphereOrigin, float SphereRadius)
```

Лямбда AST · строки 212–229

```
211 Захват лямбды — [&]
213 Объявляет — FVector2D sol = RayIntersectSphere(RayOrigin, RayDirection, SphereOrigin, SphereRadius);
214 Объявляет — const float sol0 = sol.X;
215 Объявляет — const float sol1 = sol.Y;
216 Если (sol0 < 0.0f && sol1 < 0.0f)
218   Возвращает -1.0f
220 Если (sol0 < 0.0f)
222   Возвращает FMath::Max(0.0f, sol1)
224 Иначе
224   Если (sol1 < 0.0f)
226     Возвращает FMath::Max(0.0f, sol0)
228 Возвращает FMath::Max(0.0f, FMath::Min(sol0, sol1))
```

<a id="sym-1384379"></a>

## FAtmosphereSetup::GetTransmittanceAtGroundLevel::__anon6172127b0502

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 232 · function

```
FAtmosphereSetup::GetTransmittanceAtGroundLevel::__anon6172127b0502(FVector3f RayOrigin, FVector3f RayDirection)
```

Лямбда AST · строки 232–260

```
231 Захват лямбды — [&]
233 Объявляет — float TMax = raySphereIntersectNearest(RayOrigin, RayDirection, FVector3f(0.0f, 0.0f, 0.0f), TopRadiusKm);
235 Объявляет — FLinearColor OpticalDepthRGB = FLinearColor(ForceInitToZero);
236 Объявляет — FVector3f VectorZero = FVector3f(ForceInitToZero);
237 Если (TMax > 0.0f)
239   Объявляет — const float SampleCount = 15.0f;
240   Объявляет — const float SampleStep = 1.0f / SampleCount;
241   Объявляет — const float SampleLength = SampleStep * TMax;
242   Цикл — for (float SampleT = 0.0f; SampleT < 1.0f; SampleT += SampleStep)
244     Объявляет — FVector3f Pos = RayOrigin + RayDirection * (TMax * SampleT);
245     Объявляет — const float viewHeight = (FVector3f::Distance(Pos, VectorZero) - BottomRadiusKm);
247     Объявляет — const float densityMie = FMath::Max(0.0f, FMath::Exp(MieDensityExpScale * viewHeight));
248     Объявляет — const float densityRay = FMath::Max(0.0f, FMath::Exp(RayleighDensityExpScale * viewHeight));
249     Объявляет — const float densityOzo = FMath::Clamp(viewHeight < AbsorptionDensity0LayerWidth ? AbsorptionDensity0LinearTerm * viewHeight + AbsorptionDensity0ConstantTerm : AbsorptionDensity1LinearTerm * viewHeight + AbsorptionDensity1ConstantTerm, 0.0f, 1.0f);
254     Объявляет — FLinearColor SampleExtinction = densityMie * MieExtinction + densityRay * RayleighScattering + densityOzo * AbsorptionExtinction;
255     Обновляет OpticalDepthRGB операцией += с SampleLength * SampleExtinction
259 Возвращает OpticalDepthRGB
```

<a id="sym-1384380"></a>

## FAtmosphereSetup::ComputeViewData

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.cpp, строка 271 · function

```
void FAtmosphereSetup::ComputeViewData(const FVector & WorldCameraOrigin,const FVector & PreViewTranslation,const FVector3f & ViewForward,const FVector3f & ViewRight,FVector3f & SkyCameraTranslatedWorldOriginTranslatedWorld,FVector4f & SkyPlanetTranslatedWorldCenterAndViewHeight,FMatrix44f & SkyViewLutReferential) const
```

AST · строки 271–330

```
277 Объявляет — const float PlanetRadiusOffset = 0.005f;
279 Объявляет — const float Offset = PlanetRadiusOffset * SkyUnitToCm;
280 Объявляет — const float BottomRadiusWorld = BottomRadiusKm * SkyUnitToCm;
281 Объявляет — const FVector PlanetCenterWorld = PlanetCenterKm * SkyUnitToCm;
282 Объявляет — const FVector PlanetCenterTranslatedWorld = PlanetCenterWorld + PreViewTranslation;
283 Объявляет — const FVector WorldCameraOriginTranslatedWorld = WorldCameraOrigin + PreViewTranslation;
284 Объявляет — const FVector PlanetCenterToCameraTranslatedWorld = WorldCameraOriginTranslatedWorld - PlanetCenterTranslatedWorld;
285 Объявляет — const float DistanceToPlanetCenterTranslatedWorld = PlanetCenterToCameraTranslatedWorld.Size();
289 Записывает в SkyCameraTranslatedWorldOriginTranslatedWorld значение FVector3f( DistanceToPlanetCenterTranslatedWorld < (BottomRadiusWorld + Offset) ? PlanetCenterTranslatedWorld + (BottomRadiusWorld + Offset) * (PlanetCenterToCameraTranslatedWorld / DistanceToPlanetCenterTranslatedWorld) : WorldCameraOriginTranslatedWorld)
293 Записывает в SkyPlanetTranslatedWorldCenterAndViewHeight значение FVector4f((FVector3f)PlanetCenterTranslatedWorld, ((FVector)SkyCameraTranslatedWorldOriginTranslatedWorld - PlanetCenterTranslatedWorld).Size())
296 Объявляет — FVector PlanetCenterToWorldCameraPos = ((FVector)SkyCameraTranslatedWorldOriginTranslatedWorld - PlanetCenterTranslatedWorld) * CmToSkyUnit;
297 Объявляет — FVector3f Up = (FVector3f)PlanetCenterToWorldCameraPos;
298 Вызывает Up.Normalize()
299 Объявляет — FVector3f Forward = ViewForward;
301 Объявляет — FVector3f Left;
302 Записывает в Left значение FVector3f::CrossProduct(Forward, Up)
303 Вызывает Left.Normalize()
304 Объявляет — const float DotMainDir = FMath::Abs(FVector3f::DotProduct(Up, Forward));
305 Если (DotMainDir > 0.999f)
309   Объявляет — const float Sign = Up.Z >= 0.0f ? 1.0f : -1.0f;
310   Объявляет — const float a = -1.0f / (Sign + Up.Z);
311   Объявляет — const float b = Up.X * Up.Y * a;
312   Записывает в Forward значение FVector3f( 1 + Sign * a * FMath::Pow(Up.X, 2.0f), Sign * b, -Sign * Up.X )
313   Записывает в Left значение FVector3f(b, Sign + a * FMath::Pow(Up.Y, 2.0f), -Up.Y )
315   Вызывает SkyViewLutReferential.SetColumn(0, Forward)
316   Вызывает SkyViewLutReferential.SetColumn(1, Left)
317   Вызывает SkyViewLutReferential.SetColumn(2, Up)
318   Записывает в SkyViewLutReferential значение SkyViewLutReferential.GetTransposed()
320 Иначе
323   Записывает в Forward значение FVector3f::CrossProduct(Up, Left)
324   Вызывает Forward.Normalize()
325   Вызывает SkyViewLutReferential.SetColumn(0, Forward)
326   Вызывает SkyViewLutReferential.SetColumn(1, Left)
327   Вызывает SkyViewLutReferential.SetColumn(2, Up)
328   Записывает в SkyViewLutReferential значение SkyViewLutReferential.GetTransposed()
```

<a id="sym-1384381"></a>

## FAtmosphereSetup::FAtmosphereSetup

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.h, строка 48 · prototype

```
FAtmosphereSetup::FAtmosphereSetup(const USkyAtmosphereComponent & SkyAtmosphereComponent)
```

[Разбор связанной реализации](symbols-1385.md#sym-1384372)

<a id="sym-1384382"></a>

## FAtmosphereSetup::FAtmosphereSetup

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.h, строка 49 · prototype

```
FAtmosphereSetup::FAtmosphereSetup(const FSkyAtmosphereDynamicState & Ds)
```

[Разбор связанной реализации](symbols-1385.md#sym-1384373)

<a id="sym-1384383"></a>

## FAtmosphereSetup::InternalInit

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.h, строка 51 · prototype

```
void FAtmosphereSetup::InternalInit(const T & SkyAtmosphereComponent)
```

[Разбор связанной реализации](symbols-1385.md#sym-1384369)

<a id="sym-1384384"></a>

## FAtmosphereSetup::GetTransmittanceAtGroundLevel

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.h, строка 53 · prototype

```
FLinearColor FAtmosphereSetup::GetTransmittanceAtGroundLevel(const FVector & SunDirection) const
```

[Разбор связанной реализации](symbols-1385.md#sym-1384376)

<a id="sym-1384385"></a>

## FAtmosphereSetup::UpdateTransform

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.h, строка 55 · prototype

```
void FAtmosphereSetup::UpdateTransform(const FTransform & ComponentTransform,uint8 TranformMode)
```

[Разбор связанной реализации](symbols-1385.md#sym-1384375)

<a id="sym-1384386"></a>

## FAtmosphereSetup::ApplyWorldOffset

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.h, строка 56 · prototype

```
void FAtmosphereSetup::ApplyWorldOffset(const FVector & InOffset)
```

[Разбор связанной реализации](symbols-1385.md#sym-1384374)

<a id="sym-1384387"></a>

## FAtmosphereSetup::ComputeViewData

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.h, строка 58 · prototype

```
void FAtmosphereSetup::ComputeViewData(const FVector & WorldCameraOrigin,const FVector & PreViewTranslation,const FVector3f & ViewForward,const FVector3f & ViewRight,FVector3f & SkyCameraTranslatedWorldOrigin,FVector4f & SkyPlanetTranslatedWorldCenterAndViewHeight,FMatrix44f & SkyViewLutReferential) const
```

[Разбор связанной реализации](symbols-1385.md#sym-1384380)

<a id="sym-1384388"></a>

## FAtmosphereSetup::GetTransmittanceAndMultiScatteringLUTsVersion

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.h, строка 62 · function

```
uint32 FAtmosphereSetup::GetTransmittanceAndMultiScatteringLUTsVersion() const
```

AST · строки 62–65

```
64 Возвращает TransmittanceAndMultiScatteringLUTsVersion
```

<a id="sym-1384389"></a>

## FAtmosphereSetup::ComputeAtmosphereVersion

Source/Runtime/Engine/Public/Rendering/SkyAtmosphereCommonData.h, строка 70 · prototype

```
void FAtmosphereSetup::ComputeAtmosphereVersion()
```

[Разбор связанной реализации](symbols-1385.md#sym-1384368)

<a id="sym-1384390"></a>

## IStaticLightingSystem::GetPrimitiveMeshMapBuildData

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 13 · function

```
const class FMeshMapBuildData * IStaticLightingSystem::GetPrimitiveMeshMapBuildData(const UPrimitiveComponent * Component,int32 LODIndex)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 13–13

```
13 Возвращает nullptr
```

<a id="sym-1384391"></a>

## IStaticLightingSystem::GetLightComponentMapBuildData

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 14 · function

```
const class FLightComponentMapBuildData * IStaticLightingSystem::GetLightComponentMapBuildData(const ULightComponent * Component)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 14–14

```
14 Возвращает nullptr
```

<a id="sym-1384392"></a>

## IStaticLightingSystem::GetPrecomputedVolumetricLightmap

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 15 · function

```
const class FPrecomputedVolumetricLightmap * IStaticLightingSystem::GetPrecomputedVolumetricLightmap()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 15–15

```
15 Возвращает nullptr
```

<a id="sym-1384393"></a>

## IStaticLightingSystem::~IStaticLightingSystem

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 16 · prototype

```
IStaticLightingSystem::~IStaticLightingSystem()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1384394"></a>

## IStaticLightingSystemImpl::GetStaticLightingSystemForWorld

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 22 · function

```
IStaticLightingSystem * IStaticLightingSystemImpl::GetStaticLightingSystemForWorld(UWorld * InWorld)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-1384395"></a>

## IStaticLightingSystemImpl::EditorTick

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 24 · function

```
void IStaticLightingSystemImpl::EditorTick()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1384396"></a>

## IStaticLightingSystemImpl::IsStaticLightingSystemRunning

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 25 · function

```
bool IStaticLightingSystemImpl::IsStaticLightingSystemRunning()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1384397"></a>

## FStaticLightingSystemInterface::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 31 · prototype

```
FStaticLightingSystemInterface::DECLARE_MULTICAST_DELEGATE_OneParam(FPrimitiveComponentBasedSignature,UPrimitiveComponent *)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FPrimitiveComponentBasedSignature,UPrimitiveComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1384398"></a>

## FStaticLightingSystemInterface::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 32 · prototype

```
FStaticLightingSystemInterface::DECLARE_MULTICAST_DELEGATE_OneParam(FLightComponentBasedSignature,ULightComponentBase *)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FLightComponentBasedSignature,ULightComponentBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1384399"></a>

## FStaticLightingSystemInterface::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 33 · prototype

```
FStaticLightingSystemInterface::DECLARE_MULTICAST_DELEGATE_TwoParams(FStationaryLightChannelReassignmentSignature,ULightComponentBase *,int32)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FStationaryLightChannelReassignmentSignature,ULightComponentBase *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1384400"></a>

## FStaticLightingSystemInterface::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 34 · prototype

```
FStaticLightingSystemInterface::DECLARE_MULTICAST_DELEGATE(FLightmassImportanceVolumeModifiedSignature)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FLightmassImportanceVolumeModifiedSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1384401"></a>

## FStaticLightingSystemInterface::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 35 · prototype

```
FStaticLightingSystemInterface::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FMaterialInvalidationSignature,FMaterialRenderProxy *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1384402"></a>

## FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 46 · prototype

```
const class FMeshMapBuildData * FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData(const UPrimitiveComponent * Component,int32 LODIndex=0)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348496)

<a id="sym-1384403"></a>

## FStaticLightingSystemInterface::GetLightComponentMapBuildData

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 47 · prototype

```
const class FLightComponentMapBuildData * FStaticLightingSystemInterface::GetLightComponentMapBuildData(const ULightComponent * Component)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348497)

<a id="sym-1384404"></a>

## FStaticLightingSystemInterface::GetPrecomputedVolumetricLightmap

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 48 · prototype

```
const class FPrecomputedVolumetricLightmap * FStaticLightingSystemInterface::GetPrecomputedVolumetricLightmap(UWorld * World)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348498)

<a id="sym-1384405"></a>

## FStaticLightingSystemInterface::EditorTick

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 50 · prototype

```
void FStaticLightingSystemInterface::EditorTick()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348499)

<a id="sym-1384406"></a>

## FStaticLightingSystemInterface::GameTick

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 51 · prototype

```
void FStaticLightingSystemInterface::GameTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348500)

<a id="sym-1384407"></a>

## FStaticLightingSystemInterface::IsStaticLightingSystemRunning

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 52 · prototype

```
bool FStaticLightingSystemInterface::IsStaticLightingSystemRunning()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348501)

<a id="sym-1384408"></a>

## FStaticLightingSystemInterface::Get

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 54 · prototype

```
FStaticLightingSystemInterface * FStaticLightingSystemInterface::Get()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348495)

<a id="sym-1384409"></a>

## FStaticLightingSystemInterface::RegisterImplementation

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 56 · prototype

```
void FStaticLightingSystemInterface::RegisterImplementation(FName Name,IStaticLightingSystemImpl * Impl)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348502)

<a id="sym-1384410"></a>

## FStaticLightingSystemInterface::UnregisterImplementation

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 57 · prototype

```
void FStaticLightingSystemInterface::UnregisterImplementation(FName Name)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348503)

<a id="sym-1384411"></a>

## FStaticLightingSystemInterface::GetPreferredImplementation

Source/Runtime/Engine/Public/Rendering/StaticLightingSystemInterface.h, строка 58 · prototype

```
IStaticLightingSystemImpl * FStaticLightingSystemInterface::GetPreferredImplementation()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348504)

<a id="sym-1384412"></a>

## TStaticMeshVertexTangentDatum::GetTangentX

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 24 · function

```
FVector3f TStaticMeshVertexTangentDatum::GetTangentX() const
```

AST · строки 24–27

```
26 Возвращает FVector3f(TangentX.ToFVector())
```

<a id="sym-1384413"></a>

## TStaticMeshVertexTangentDatum::GetTangentZ

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 29 · function

```
FVector4f TStaticMeshVertexTangentDatum::GetTangentZ() const
```

Возвращает результат TangentZ.ToFVector4f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TangentZ.ToFVector4f()
```

<a id="sym-1384414"></a>

## TStaticMeshVertexTangentDatum::GetTangentY

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 34 · function

```
FVector3f TStaticMeshVertexTangentDatum::GetTangentY() const
```

AST · строки 34–37

```
36 Возвращает FVector3f(GenerateYAxis(TangentX, TangentZ))
```

<a id="sym-1384415"></a>

## TStaticMeshVertexTangentDatum::SetTangents

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 39 · function

```
void TStaticMeshVertexTangentDatum::SetTangents(FVector3f X,FVector3f Y,FVector3f Z)
```

AST · строки 39–43

```
41 Записывает в TangentX значение X
42 Записывает в TangentZ значение FVector4f(Z.X, Z.Y, Z.Z, GetBasisDeterminantSign(FVector3d(X), FVector3d(Y), FVector3d(Z)))
```

<a id="sym-1384416"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 52 · function

```
FArchive & operator <<(FArchive & Ar,TStaticMeshVertexTangentDatum & Vertex)
```

Границы Ctags · строки 52–57

```
54 Операция — Ar << Vertex.TangentX
55 Операция — Ar << Vertex.TangentZ
56 Возвращает Ar
```

<a id="sym-1384417"></a>

## TStaticMeshVertexUVsDatum::GetUV

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 65 · function

```
FVector2f TStaticMeshVertexUVsDatum::GetUV() const
```

AST · строки 65–68

```
67 Возвращает UVs
```

<a id="sym-1384418"></a>

## TStaticMeshVertexUVsDatum::SetUV

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 70 · function

```
void TStaticMeshVertexUVsDatum::SetUV(FVector2f UV)
```

Выполняет присваивание UVs из UV. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в UVs значение UV
```

<a id="sym-1384419"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 82 · function

```
FArchive & operator <<(FArchive & Ar,TStaticMeshVertexUVsDatum & Vertex)
```

Границы Ctags · строки 82–86

```
84 Операция — Ar << Vertex.UVs
85 Возвращает Ar
```

<a id="sym-1384420"></a>

## FStaticMeshVertexBuffer::FStaticMeshVertexBuffer

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 156 · prototype

```
FStaticMeshVertexBuffer::FStaticMeshVertexBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348509)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1384421"></a>

## FStaticMeshVertexBuffer::~FStaticMeshVertexBuffer

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 159 · prototype

```
FStaticMeshVertexBuffer::~FStaticMeshVertexBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348510)

Комментарий исходника

```
Destructor.
```

<a id="sym-1384422"></a>

## FStaticMeshVertexBuffer::CleanUp

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 162 · prototype

```
void FStaticMeshVertexBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348511)

Комментарий исходника

```
Delete existing resources
```

<a id="sym-1384423"></a>

## FStaticMeshVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 164 · prototype

```
void FStaticMeshVertexBuffer::Init(uint32 InNumVertices,uint32 InNumTexCoords,bool bNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348512)

<a id="sym-1384424"></a>

## FStaticMeshVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 172 · prototype

```
void FStaticMeshVertexBuffer::Init(const TArray<FStaticMeshBuildVertex> & InVertices,uint32 InNumTexCoords,const FStaticMeshVertexBufferFlags & InInitFlags)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348513)

Комментарий исходника

```
Initializes the buffer with the given vertices.
@param InVertices - The vertices to initialize the buffer with.
@param InNumTexCoords - The number of texture coordinate to store in the buffer.
@param Flags - Options for Init ; FStaticMeshVertexBufferFlags can be default constructed for default options
```

<a id="sym-1384425"></a>

## FStaticMeshVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 173 · prototype

```
void FStaticMeshVertexBuffer::Init(const FConstMeshBuildVertexView & InVertices,const FStaticMeshVertexBufferFlags & InInitFlags)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348514)

<a id="sym-1384426"></a>

## FStaticMeshVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 181 · function

```
void FStaticMeshVertexBuffer::Init(const FConstMeshBuildVertexView & InVertices,bool bNeedsCPUAccess=true)
```

AST · строки 181–186

```
183 Объявляет — FStaticMeshVertexBufferFlags Flags;
184 Записывает в Flags.bNeedsCPUAccess значение bNeedsCPUAccess
185 Вызывает Init(InVertices, Flags)
```

<a id="sym-1384427"></a>

## FStaticMeshVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 188 · function

```
void FStaticMeshVertexBuffer::Init(const TArray<FStaticMeshBuildVertex> & InVertices,uint32 InNumTexCoords,bool bNeedsCPUAccess=true)
```

AST · строки 188–194

```
190 Объявляет — FConstMeshBuildVertexView VertexView = MakeConstMeshBuildVertexView(InVertices);
191 Объявляет — FStaticMeshVertexBufferFlags Flags;
192 Записывает в Flags.bNeedsCPUAccess значение bNeedsCPUAccess
193 Вызывает Init(VertexView, Flags)
```

<a id="sym-1384428"></a>

## FStaticMeshVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 201 · prototype

```
void FStaticMeshVertexBuffer::Init(const FStaticMeshVertexBuffer & InVertexBuffer,bool bNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348515)

Комментарий исходника

```
Initializes this vertex buffer with the contents of the given vertex buffer.
@param InVertexBuffer - The vertex buffer to initialize from.
@param bNeedsCPUAccess - Whether the vertex data needs to be accessed by the CPU after creation (default true)
```

<a id="sym-1384429"></a>

## FStaticMeshVertexBuffer::AppendVertices

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 210 · prototype

```
void FStaticMeshVertexBuffer::AppendVertices(const FStaticMeshBuildVertex * Vertices,const uint32 NumVerticesToAppend,bool bUseBackwardsCompatibleF16TruncUVs=false)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348516)

Комментарий исходника

```
Appends the specified vertices to the end of the buffer

@param	Vertices	The vertex data to be appended.  Must not be nullptr.
@param	NumVerticesToAppend		How many vertices should be added
@param bUseBackwardsCompatibleF16TruncUVs - Whether backwards compatible legacy truncation mode should be used for F16 UVs (default false)
```

<a id="sym-1384430"></a>

## FStaticMeshVertexBuffer::Serialize

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 218 · prototype

```
void FStaticMeshVertexBuffer::Serialize(FArchive & Ar,bool bNeedsCPUAccess)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348517)

Комментарий исходника

```
Serializer

@param	Ar				Archive to serialize with
@param	bNeedsCPUAccess	Whether the elements need to be accessed by the CPU
```

<a id="sym-1384431"></a>

## FStaticMeshVertexBuffer::SerializeMetaData

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 220 · prototype

```
void FStaticMeshVertexBuffer::SerializeMetaData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348518)

<a id="sym-1384432"></a>

## FStaticMeshVertexBuffer::SetMetaData

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 222 · prototype

```
void FStaticMeshVertexBuffer::SetMetaData(uint32 NumTexCoords,uint32 NumVertices,bool bUseFullPrecisionUVs,bool bUseHighPrecisionTangentBasis)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348519)

<a id="sym-1384433"></a>

## FStaticMeshVertexBuffer::ClearMetaData

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 224 · prototype

```
void FStaticMeshVertexBuffer::ClearMetaData()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348520)

<a id="sym-1384434"></a>

## FStaticMeshVertexBuffer::operator =

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 229 · prototype

```
void FStaticMeshVertexBuffer::operator =(const FStaticMeshVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348521)

Комментарий исходника

```
Specialized assignment operator, only used when importing LOD's.
```

<a id="sym-1384435"></a>

## FStaticMeshVertexBuffer::VertexTangentX_Typed

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 232 · function

```
FVector4f FStaticMeshVertexBuffer::VertexTangentX_Typed(uint32 VertexIndex) const
```

AST · строки 232–239

```
234 Операция — typedef TStaticMeshVertexTangentDatum<typename TStaticMeshVertexTangentTypeSelector<TangentBasisTypeT>::TangentTypeT> TangentType;
235 Объявляет — TangentType* ElementData = reinterpret_cast<TangentType*>(TangentsDataPtr);
236 Вызывает check((void*)((&ElementData[VertexIndex]) + 1) <= (void*)(TangentsDataPtr + TangentsData->GetResourceSize()))
237 Вызывает check((void*)((&ElementData[VertexIndex]) + 0) >= (void*)(TangentsDataPtr))
238 Возвращает FVector4f(ElementData[VertexIndex].GetTangentX())
```

<a id="sym-1384436"></a>

## FStaticMeshVertexBuffer::VertexTangentX

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 241 · function

```
FVector4f FStaticMeshVertexBuffer::VertexTangentX(uint32 VertexIndex) const
```

AST · строки 241–253

```
243 Вызывает checkSlow(VertexIndex < GetNumVertices())
245 Если (GetUseHighPrecisionTangentBasis())
247   Возвращает VertexTangentX_Typed<EStaticMeshVertexTangentBasisType::HighPrecision>(VertexIndex)
249 Иначе
251   Возвращает VertexTangentX_Typed<EStaticMeshVertexTangentBasisType::Default>(VertexIndex)
```

<a id="sym-1384437"></a>

## FStaticMeshVertexBuffer::VertexTangentZ_Typed

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 256 · function

```
FVector4f FStaticMeshVertexBuffer::VertexTangentZ_Typed(uint32 VertexIndex) const
```

AST · строки 256–263

```
258 Операция — typedef TStaticMeshVertexTangentDatum<typename TStaticMeshVertexTangentTypeSelector<TangentBasisTypeT>::TangentTypeT> TangentType;
259 Объявляет — TangentType* ElementData = reinterpret_cast<TangentType*>(TangentsDataPtr);
260 Вызывает check((void*)((&ElementData[VertexIndex]) + 1) <= (void*)(TangentsDataPtr + TangentsData->GetResourceSize()))
261 Вызывает check((void*)((&ElementData[VertexIndex]) + 0) >= (void*)(TangentsDataPtr))
262 Возвращает FVector4f(ElementData[VertexIndex].GetTangentZ())
```

<a id="sym-1384438"></a>

## FStaticMeshVertexBuffer::VertexTangentZ

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 265 · function

```
FVector4f FStaticMeshVertexBuffer::VertexTangentZ(uint32 VertexIndex) const
```

AST · строки 265–277

```
267 Вызывает checkSlow(VertexIndex < GetNumVertices())
269 Если (GetUseHighPrecisionTangentBasis())
271   Возвращает VertexTangentZ_Typed<EStaticMeshVertexTangentBasisType::HighPrecision>(VertexIndex)
273 Иначе
275   Возвращает VertexTangentZ_Typed<EStaticMeshVertexTangentBasisType::Default>(VertexIndex)
```

<a id="sym-1384439"></a>

## FStaticMeshVertexBuffer::VertexTangentY_Typed

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 280 · function

```
FVector4f FStaticMeshVertexBuffer::VertexTangentY_Typed(uint32 VertexIndex) const
```

AST · строки 280–287

```
282 Операция — typedef TStaticMeshVertexTangentDatum<typename TStaticMeshVertexTangentTypeSelector<TangentBasisTypeT>::TangentTypeT> TangentType;
283 Объявляет — TangentType* ElementData = reinterpret_cast<TangentType*>(TangentsDataPtr);
284 Вызывает check((void*)((&ElementData[VertexIndex]) + 1) <= (void*)(TangentsDataPtr + TangentsData->GetResourceSize()))
285 Вызывает check((void*)((&ElementData[VertexIndex]) + 0) >= (void*)(TangentsDataPtr))
286 Возвращает FVector4f(ElementData[VertexIndex].GetTangentY())
```

<a id="sym-1384440"></a>

## FStaticMeshVertexBuffer::VertexTangentY

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 295 · function

```
FVector3f FStaticMeshVertexBuffer::VertexTangentY(uint32 VertexIndex) const
```

AST · строки 295–307

```
297 Вызывает checkSlow(VertexIndex < GetNumVertices())
299 Если (GetUseHighPrecisionTangentBasis())
301   Возвращает VertexTangentY_Typed<EStaticMeshVertexTangentBasisType::HighPrecision>(VertexIndex)
303 Иначе
305   Возвращает VertexTangentY_Typed<EStaticMeshVertexTangentBasisType::Default>(VertexIndex)
```

<a id="sym-1384441"></a>

## FStaticMeshVertexBuffer::SetVertexTangents

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 309 · function

```
void FStaticMeshVertexBuffer::SetVertexTangents(uint32 VertexIndex,FVector3f X,FVector3f Y,FVector3f Z)
```

AST · строки 309–329

```
311 Вызывает checkSlow(VertexIndex < GetNumVertices())
313 Если (GetUseHighPrecisionTangentBasis())
315   Операция — typedef TStaticMeshVertexTangentDatum<typename TStaticMeshVertexTangentTypeSelector<EStaticMeshVertexTangentBasisType::HighPrecision>::TangentTypeT> TangentType;
316   Объявляет — TangentType* ElementData = reinterpret_cast<TangentType*>(TangentsDataPtr);
317   Вызывает check((void*)((&ElementData[VertexIndex]) + 1) <= (void*)(TangentsDataPtr + TangentsData->GetResourceSize()))
318   Вызывает check((void*)((&ElementData[VertexIndex]) + 0) >= (void*)(TangentsDataPtr))
319   Вызывает ElementData[VertexIndex].SetTangents(X, Y, Z)
321 Иначе
323   Операция — typedef TStaticMeshVertexTangentDatum<typename TStaticMeshVertexTangentTypeSelector<EStaticMeshVertexTangentBasisType::Default>::TangentTypeT> TangentType;
324   Объявляет — TangentType* ElementData = reinterpret_cast<TangentType*>(TangentsDataPtr);
325   Вызывает check((void*)((&ElementData[VertexIndex]) + 1) <= (void*)(TangentsDataPtr + TangentsData->GetResourceSize()))
326   Вызывает check((void*)((&ElementData[VertexIndex]) + 0) >= (void*)(TangentsDataPtr))
327   Вызывает ElementData[VertexIndex].SetTangents(X, Y, Z)
```

<a id="sym-1384442"></a>

## FStaticMeshVertexBuffer::SetVertexUV

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 339 · function

```
void FStaticMeshVertexBuffer::SetVertexUV(uint32 VertexIndex,uint32 UVIndex,const FVector2f & Vec2D,bool bUseBackwardsCompatibleF16TruncUVs=false)
```

AST · строки 339–370

```
341 Вызывает checkSlow(VertexIndex < GetNumVertices())
342 Вызывает checkSlow(UVIndex < GetNumTexCoords())
344 Если (GetUseFullPrecisionUVs())
346   Объявляет — size_t UvStride = sizeof(FVector2f) * GetNumTexCoords();
348   Объявляет — FVector2f* ElementData = reinterpret_cast<FVector2f*>(TexcoordDataPtr + (VertexIndex * UvStride));
349   Вызывает check((void*)((&ElementData[UVIndex]) + 1) <= (void*)(TexcoordDataPtr + TexcoordData->GetResourceSize()))
350   Вызывает check((void*)((&ElementData[UVIndex]) + 0) >= (void*)(TexcoordDataPtr))
351   Записывает в ElementData[UVIndex] значение Vec2D
353 Иначе
355   Объявляет — size_t UvStride = sizeof(FVector2DHalf) * GetNumTexCoords();
357   Объявляет — FVector2DHalf* ElementData = reinterpret_cast<FVector2DHalf*>(TexcoordDataPtr + (VertexIndex * UvStride));
358   Вызывает check((void*)((&ElementData[UVIndex]) + 1) <= (void*)(TexcoordDataPtr + TexcoordData->GetResourceSize()))
359   Вызывает check((void*)((&ElementData[UVIndex]) + 0) >= (void*)(TexcoordDataPtr))
361   Если ( bUseBackwardsCompatibleF16TruncUVs )
363     Вызывает ElementData[UVIndex].SetTruncate( Vec2D )
365   Иначе
367     Записывает в ElementData[UVIndex] значение Vec2D
```

<a id="sym-1384443"></a>

## FStaticMeshVertexBuffer::GetVertexUV_Typed

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 373 · function

```
FVector2f FStaticMeshVertexBuffer::GetVertexUV_Typed(uint32 VertexIndex,uint32 UVIndex) const
```

AST · строки 373–382

```
375 Операция — typedef TStaticMeshVertexUVsDatum<typename TStaticMeshVertexUVsTypeSelector<UVTypeT>::UVsTypeT> UVType;
376 Объявляет — size_t UvStride = sizeof(UVType) * GetNumTexCoords();
378 Объявляет — UVType* ElementData = reinterpret_cast<UVType*>(TexcoordDataPtr + (VertexIndex * UvStride));
379 Вызывает check((void*)((&ElementData[UVIndex]) + 1) <= (void*)(TexcoordDataPtr + TexcoordData->GetResourceSize()))
380 Вызывает check((void*)((&ElementData[UVIndex]) + 0) >= (void*)(TexcoordDataPtr))
381 Возвращает ElementData[UVIndex].GetUV()
```

<a id="sym-1384444"></a>

## FStaticMeshVertexBuffer::GetVertexUV

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 391 · function

```
FVector2f FStaticMeshVertexBuffer::GetVertexUV(uint32 VertexIndex,uint32 UVIndex) const
```

AST · строки 391–404

```
393 Вызывает checkSlow(VertexIndex < GetNumVertices())
394 Вызывает checkSlow(UVIndex < GetNumTexCoords())
396 Если (GetUseFullPrecisionUVs())
398   Возвращает GetVertexUV_Typed<EStaticMeshVertexUVType::HighPrecision>(VertexIndex, UVIndex)
400 Иначе
402   Возвращает GetVertexUV_Typed<EStaticMeshVertexUVType::Default>(VertexIndex, UVIndex)
```

<a id="sym-1384445"></a>

## FStaticMeshVertexBuffer::GetNumVertices

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 406 · function

```
uint32 FStaticMeshVertexBuffer::GetNumVertices() const
```

AST · строки 406–409

```
408 Возвращает NumVertices
```

<a id="sym-1384446"></a>

## FStaticMeshVertexBuffer::GetNumTexCoords

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 411 · function

```
uint32 FStaticMeshVertexBuffer::GetNumTexCoords() const
```

AST · строки 411–414

```
413 Возвращает NumTexCoords
```

<a id="sym-1384447"></a>

## FStaticMeshVertexBuffer::GetUseFullPrecisionUVs

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 416 · function

```
bool FStaticMeshVertexBuffer::GetUseFullPrecisionUVs() const
```

AST · строки 416–419

```
418 Возвращает bUseFullPrecisionUVs
```

<a id="sym-1384448"></a>

## FStaticMeshVertexBuffer::SetUseFullPrecisionUVs

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 421 · function

```
void FStaticMeshVertexBuffer::SetUseFullPrecisionUVs(bool UseFull)
```

Выполняет присваивание bUseFullPrecisionUVs из UseFull. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 421–424

```
423 Записывает в bUseFullPrecisionUVs значение UseFull
```

<a id="sym-1384449"></a>

## FStaticMeshVertexBuffer::GetUseHighPrecisionTangentBasis

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 426 · function

```
bool FStaticMeshVertexBuffer::GetUseHighPrecisionTangentBasis() const
```

AST · строки 426–429

```
428 Возвращает bUseHighPrecisionTangentBasis
```

<a id="sym-1384450"></a>

## FStaticMeshVertexBuffer::SetUseHighPrecisionTangentBasis

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 431 · function

```
void FStaticMeshVertexBuffer::SetUseHighPrecisionTangentBasis(bool bUseHighPrecision)
```

Выполняет присваивание bUseHighPrecisionTangentBasis из bUseHighPrecision. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 431–434

```
433 Записывает в bUseHighPrecisionTangentBasis значение bUseHighPrecision
```

<a id="sym-1384451"></a>

## FStaticMeshVertexBuffer::GetResourceSize

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 436 · function

```
uint32 FStaticMeshVertexBuffer::GetResourceSize() const
```

AST · строки 436–439

```
438 Возвращает (TangentsStride + (TexcoordStride * GetNumTexCoords())) * NumVertices
```

<a id="sym-1384452"></a>

## FStaticMeshVertexBuffer::CreateTangentsRHIBuffer

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 442 · prototype

```
FBufferRHIRef FStaticMeshVertexBuffer::CreateTangentsRHIBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348522)

Комментарий исходника

```
Create an RHI vertex buffer with CPU data. CPU data may be discarded after creation (see TResourceArray::Discard)
```

<a id="sym-1384453"></a>

## FStaticMeshVertexBuffer::CreateTexCoordRHIBuffer

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 443 · prototype

```
FBufferRHIRef FStaticMeshVertexBuffer::CreateTexCoordRHIBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348523)

<a id="sym-1384454"></a>

## FStaticMeshVertexBuffer::InitRHIForStreaming

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 446 · prototype

```
void FStaticMeshVertexBuffer::InitRHIForStreaming(FRHIBuffer * IntermediateTangentsBuffer,FRHIBuffer * IntermediateTexCoordBuffer,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348524)

Комментарий исходника

```
Similar to Init/ReleaseRHI but only update existing SRV so references to the SRV stays valid
```

<a id="sym-1384455"></a>

## FStaticMeshVertexBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 447 · prototype

```
void FStaticMeshVertexBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348525)

<a id="sym-1384456"></a>

## FStaticMeshVertexBuffer::InitRHI

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 450 · prototype

```
void FStaticMeshVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348526)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1384457"></a>

## FStaticMeshVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 451 · prototype

```
void FStaticMeshVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348527)

<a id="sym-1384458"></a>

## FStaticMeshVertexBuffer::InitResource

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 452 · prototype

```
void FStaticMeshVertexBuffer::InitResource(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348528)

<a id="sym-1384459"></a>

## FStaticMeshVertexBuffer::ReleaseResource

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 453 · prototype

```
void FStaticMeshVertexBuffer::ReleaseResource()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348529)

<a id="sym-1384460"></a>

## FStaticMeshVertexBuffer::GetFriendlyName

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 454 · function

```
FString FStaticMeshVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "Static-mesh vertices". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–454

```
454 Возвращает TEXT("Static-mesh vertices")
```

<a id="sym-1384461"></a>

## FStaticMeshVertexBuffer::BindTangentVertexBuffer

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 456 · prototype

```
void FStaticMeshVertexBuffer::BindTangentVertexBuffer(const FVertexFactory * VertexFactory,struct FStaticMeshDataType & Data) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348536)

<a id="sym-1384462"></a>

## FStaticMeshVertexBuffer::BindTexCoordVertexBuffer

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 457 · prototype

```
void FStaticMeshVertexBuffer::BindTexCoordVertexBuffer(const FVertexFactory * VertexFactory,struct FStaticMeshDataType & Data,int ClampedNumTexCoords=-1) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348538)

<a id="sym-1384463"></a>

## FStaticMeshVertexBuffer::BindPackedTexCoordVertexBuffer

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 458 · prototype

```
void FStaticMeshVertexBuffer::BindPackedTexCoordVertexBuffer(const FVertexFactory * VertexFactory,struct FStaticMeshDataType & Data,int32 MaxNumTexCoords=-1) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348537)

<a id="sym-1384464"></a>

## FStaticMeshVertexBuffer::BindLightMapVertexBuffer

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 459 · prototype

```
void FStaticMeshVertexBuffer::BindLightMapVertexBuffer(const FVertexFactory * VertexFactory,struct FStaticMeshDataType & Data,int LightMapCoordinateIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348539)

<a id="sym-1384465"></a>

## FStaticMeshVertexBuffer::GetTangentData

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 461 · function

```
void * FStaticMeshVertexBuffer::GetTangentData()
```

AST · строки 461–461

```
461 Возвращает TangentsDataPtr
```

<a id="sym-1384466"></a>

## FStaticMeshVertexBuffer::GetTangentData

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 462 · function

```
const void * FStaticMeshVertexBuffer::GetTangentData() const
```

AST · строки 462–462

```
462 Возвращает TangentsDataPtr
```

<a id="sym-1384467"></a>

## FStaticMeshVertexBuffer::GetTexCoordData

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 464 · function

```
void * FStaticMeshVertexBuffer::GetTexCoordData()
```

AST · строки 464–464

```
464 Возвращает TexcoordDataPtr
```

<a id="sym-1384468"></a>

## FStaticMeshVertexBuffer::GetTexCoordData

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 465 · function

```
const void * FStaticMeshVertexBuffer::GetTexCoordData() const
```

AST · строки 465–465

```
465 Возвращает TexcoordDataPtr
```

<a id="sym-1384469"></a>

## FStaticMeshVertexBuffer::GetTangentSize

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 467 · prototype

```
int FStaticMeshVertexBuffer::GetTangentSize() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348531)

<a id="sym-1384470"></a>

## FStaticMeshVertexBuffer::GetTexCoordSize

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 469 · prototype

```
int FStaticMeshVertexBuffer::GetTexCoordSize() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348532)

<a id="sym-1384471"></a>

## FStaticMeshVertexBuffer::GetAllowCPUAccess

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 471 · function

```
bool FStaticMeshVertexBuffer::GetAllowCPUAccess() const
```

AST · строки 471–477

```
473 Если (!TangentsData || !TexcoordData)
474   Возвращает false
476 Возвращает TangentsData->GetAllowCPUAccess() && TexcoordData->GetAllowCPUAccess()
```

<a id="sym-1384472"></a>

## FStaticMeshVertexBuffer::FTangentsVertexBuffer::GetFriendlyName

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 481 · function

```
FString FStaticMeshVertexBuffer::FTangentsVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FTangentsVertexBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–481

```
481 Возвращает TEXT("FTangentsVertexBuffer")
```

<a id="sym-1384473"></a>

## FStaticMeshVertexBuffer::FTexcoordVertexBuffer::GetFriendlyName

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 486 · function

```
FString FStaticMeshVertexBuffer::FTexcoordVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FTexcoordVertexBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–486

```
486 Возвращает TEXT("FTexcoordVertexBuffer")
```

<a id="sym-1384474"></a>

## FStaticMeshVertexBuffer::IsValid

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 489 · function

```
bool FStaticMeshVertexBuffer::IsValid()
```

AST · строки 489–492

```
491 Возвращает IsValidRef(TangentsVertexBuffer.VertexBufferRHI) && IsValidRef(TexCoordVertexBuffer.VertexBufferRHI)
```

<a id="sym-1384475"></a>

## FStaticMeshVertexBuffer::GetTangentsSRV

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 494 · function

```
FRHIShaderResourceView * FStaticMeshVertexBuffer::GetTangentsSRV() const
```

AST · строки 494–494

```
494 Возвращает TangentsSRV
```

<a id="sym-1384476"></a>

## FStaticMeshVertexBuffer::GetTexCoordsSRV

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 495 · function

```
FRHIShaderResourceView * FStaticMeshVertexBuffer::GetTexCoordsSRV() const
```

AST · строки 495–495

```
495 Возвращает TextureCoordinatesSRV
```

<a id="sym-1384477"></a>

## FStaticMeshVertexBuffer::GetOrCreateTangentsSRV

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 499 · prototype

```
FShaderResourceViewRHIRef FStaticMeshVertexBuffer::GetOrCreateTangentsSRV(FRHICommandListBase & RHICmdList) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348533)

Комментарий исходника

```
Allows for creating SRV on demand
Note: consider cache the SRV locally if multiple compute tasks all need access to one in a single frame
```

<a id="sym-1384478"></a>

## FStaticMeshVertexBuffer::GetOrCreateTexCoordsSRV

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 500 · prototype

```
FShaderResourceViewRHIRef FStaticMeshVertexBuffer::GetOrCreateTexCoordsSRV(FRHICommandListBase & RHICmdList) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348534)

<a id="sym-1384479"></a>

## FStaticMeshVertexBuffer::AllocateData

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 536 · prototype

```
void FStaticMeshVertexBuffer::AllocateData(bool bNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348530)

Комментарий исходника

```
Allocates the vertex data storage type.
```

<a id="sym-1384480"></a>

## FStaticMeshVertexBuffer::InitTangentAndTexCoordStrides

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexBuffer.h, строка 538 · prototype

```
void FStaticMeshVertexBuffer::InitTangentAndTexCoordStrides()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348535)

<a id="sym-1384481"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 17 · prototype

```
ENUM_CLASS_FLAGS(EResizeBufferFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1384482"></a>

## FStaticMeshVertexDataInterface::~FStaticMeshVertexDataInterface

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 26 · prototype

```
FStaticMeshVertexDataInterface::~FStaticMeshVertexDataInterface()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1384483"></a>

## FStaticMeshVertexDataInterface::ResizeBuffer

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 33 · prototype

```
void FStaticMeshVertexDataInterface::ResizeBuffer(uint32 NumVertices,EResizeBufferFlags BufferFlags=EResizeBufferFlags::None)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384484"></a>

## FStaticMeshVertexDataInterface::Empty

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 36 · prototype

```
void FStaticMeshVertexDataInterface::Empty(uint32 NumVertices)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384485"></a>

## FStaticMeshVertexDataInterface::IsValidIndex

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 38 · prototype

```
bool FStaticMeshVertexDataInterface::IsValidIndex(uint32 Index)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384486"></a>

## FStaticMeshVertexDataInterface::GetStride

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 41 · prototype

```
uint32 FStaticMeshVertexDataInterface::GetStride() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384487"></a>

## FStaticMeshVertexDataInterface::Num

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 44 · prototype

```
int32 FStaticMeshVertexDataInterface::Num() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384488"></a>

## FStaticMeshVertexDataInterface::GetDataPointer

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 47 · prototype

```
uint8 * FStaticMeshVertexDataInterface::GetDataPointer()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384489"></a>

## FStaticMeshVertexDataInterface::GetResourceArray

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 50 · prototype

```
FResourceArrayInterface * FStaticMeshVertexDataInterface::GetResourceArray()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384490"></a>

## FStaticMeshVertexDataInterface::Serialize

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 53 · prototype

```
void FStaticMeshVertexDataInterface::Serialize(FArchive & Ar,bool bForcePerElementSerialization=false)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384491"></a>

## FStaticMeshVertexDataInterface::OverrideFreezeSizeAndAlignment

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 55 · prototype

```
void FStaticMeshVertexDataInterface::OverrideFreezeSizeAndAlignment(int64 & Size,int32 & Alignment) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384492"></a>

## FStaticMeshVertexDataInterface::GetResourceSize

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 57 · prototype

```
SIZE_T FStaticMeshVertexDataInterface::GetResourceSize() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384493"></a>

## FStaticMeshVertexDataInterface::GetAllowCPUAccess

Source/Runtime/Engine/Public/Rendering/StaticMeshVertexDataInterface.h, строка 59 · prototype

```
bool FStaticMeshVertexDataInterface::GetAllowCPUAccess() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384494"></a>

## CanCreateWithPartiallyResidentMips

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 14 · prototype

```
bool CanCreateWithPartiallyResidentMips(ETextureCreateFlags TexCreateFlags)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348540)

<a id="sym-1384495"></a>

## FStreamableTextureResource::FStreamableTextureResource

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 23 · prototype

```
FStreamableTextureResource::FStreamableTextureResource(UTexture * InOwner,const FTexturePlatformData * InPlatformData,const FStreamableRenderResourceState & InPostInitState,bool bAllowPartiallyResidentMips)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348546)

<a id="sym-1384496"></a>

## FStreamableTextureResource::GetStreamableTextureResource

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 26 · function

```
FStreamableTextureResource * FStreamableTextureResource::GetStreamableTextureResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 26–26

```
26 Возвращает this
```

<a id="sym-1384497"></a>

## FStreamableTextureResource::GetStreamableTextureResource

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 28 · function

```
const FStreamableTextureResource * FStreamableTextureResource::GetStreamableTextureResource() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 28–28

```
28 Возвращает this
```

<a id="sym-1384498"></a>

## FStreamableTextureResource::GetSizeX

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 30 · function

```
uint32 FStreamableTextureResource::GetSizeX() const
```

AST · строки 30–30

```
30 Возвращает SizeX
```

<a id="sym-1384499"></a>

## FStreamableTextureResource::GetSizeY

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 31 · function

```
uint32 FStreamableTextureResource::GetSizeY() const
```

AST · строки 31–31

```
31 Возвращает SizeY
```

<a id="sym-1384500"></a>

## FStreamableTextureResource::GetSizeZ

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 33 · function

```
uint32 FStreamableTextureResource::GetSizeZ() const
```

AST · строки 33–33

```
33 Возвращает SizeZ
```

<a id="sym-1384501"></a>

## FStreamableTextureResource::InitRHI

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 34 · prototype

```
void FStreamableTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348550)

<a id="sym-1384502"></a>

## FStreamableTextureResource::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 35 · prototype

```
void FStreamableTextureResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348551)

<a id="sym-1384503"></a>

## FStreamableTextureResource::GetState

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 38 · function

```
FStreamableRenderResourceState FStreamableTextureResource::GetState() const
```

AST с фрагментами · строки 38–42

```
40 Объявляет — checkSlow(IsInRenderingThread())
41 Возвращает IsInitialized() ? State : FStreamableRenderResourceState()
```

<a id="sym-1384504"></a>

## FStreamableTextureResource::GetPostInitState

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 45 · function

```
FStreamableRenderResourceState FStreamableTextureResource::GetPostInitState() const
```

AST · строки 45–49

```
47 Вызывает checkSlow(IsInGameThread() && !IsInitialized())
48 Возвращает State
```

<a id="sym-1384505"></a>

## FStreamableTextureResource::FinalizeStreaming

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 51 · prototype

```
void FStreamableTextureResource::FinalizeStreaming(FRHICommandListBase & RHICmdList,FRHITexture * InTextureRHI)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348552)

<a id="sym-1384506"></a>

## FStreamableTextureResource::FinalizeStreaming

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 53 · prototype

```
void FStreamableTextureResource::FinalizeStreaming(FRHITexture * InTextureRHI)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348553)

<a id="sym-1384507"></a>

## FStreamableTextureResource::GetPlatformMipsView

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 56 · prototype

```
TArrayView<const FTexture2DMipMap * > FStreamableTextureResource::GetPlatformMipsView() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348555)

Комментарий исходника

```
Return the platform data mips, zero based on the resource mip count and not to the asset mip count.
```

<a id="sym-1384508"></a>

## FStreamableTextureResource::GetPlatformMip

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 57 · prototype

```
const FTexture2DMipMap * FStreamableTextureResource::GetPlatformMip(int32 MipIdx) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348556)

<a id="sym-1384509"></a>

## FStreamableTextureResource::GetPixelFormat

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 59 · function

```
EPixelFormat FStreamableTextureResource::GetPixelFormat() const
```

AST · строки 59–59

```
59 Возвращает PixelFormat
```

<a id="sym-1384510"></a>

## FStreamableTextureResource::GetCreationFlags

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 62 · function

```
ETextureCreateFlags FStreamableTextureResource::GetCreationFlags() const
```

AST · строки 62–62

```
62 Возвращает CreationFlags
```

<a id="sym-1384511"></a>

## FStreamableTextureResource::GetTextureName

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 64 · function

```
const FName & FStreamableTextureResource::GetTextureName() const
```

Границы Ctags · строки 64–64

```
64 Возвращает TextureName
```

<a id="sym-1384512"></a>

## FStreamableTextureResource::GetLODGroup

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 66 · function

```
TextureGroup FStreamableTextureResource::GetLODGroup() const
```

AST · строки 66–66

```
66 Возвращает LODGroup
```

<a id="sym-1384513"></a>

## FStreamableTextureResource::RefreshSamplerStates

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 69 · prototype

```
void FStreamableTextureResource::RefreshSamplerStates()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348554)

Комментарий исходника

```
Returns the default mip map bias for this texture.
```

<a id="sym-1384514"></a>

## FStreamableTextureResource::GetCurrentFirstMip

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 72 · function

```
int32 FStreamableTextureResource::GetCurrentFirstMip() const
```

AST · строки 72–75

```
74 Возвращает State.IsValid() ? State.ResidentFirstLODIdx() : 0
```

<a id="sym-1384515"></a>

## FStreamableTextureResource::GetExtData

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 77 · function

```
uint32 FStreamableTextureResource::GetExtData() const
```

Возвращает результат PlatformData->GetExtData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает PlatformData->GetExtData()
```

<a id="sym-1384516"></a>

## FStreamableTextureResource::GetPlatformMipsSize

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 80 · prototype

```
uint64 FStreamableTextureResource::GetPlatformMipsSize(uint32 NumMips) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384517"></a>

## FStreamableTextureResource::CreateTexture

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 84 · prototype

```
void FStreamableTextureResource::CreateTexture(FRHICommandListBase & RHICmdList)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384518"></a>

## FStreamableTextureResource::CreatePartiallyResidentTexture

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 85 · prototype

```
void FStreamableTextureResource::CreatePartiallyResidentTexture(FRHICommandListBase & RHICmdList)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384519"></a>

## FStreamableTextureResource::CalcRequestedMipsSize

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 123 · prototype

```
void FStreamableTextureResource::CalcRequestedMipsSize()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348547)

<a id="sym-1384520"></a>

## FStreamableTextureResource::IncrementTextureStats

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 124 · prototype

```
void FStreamableTextureResource::IncrementTextureStats() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348548)

<a id="sym-1384521"></a>

## FStreamableTextureResource::DecrementTextureStats

Source/Runtime/Engine/Public/Rendering/StreamableTextureResource.h, строка 125 · prototype

```
void FStreamableTextureResource::DecrementTextureStats() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348549)

<a id="sym-1384522"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.cpp, строка 8 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FSubstrateMaterialCompilationOutput)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1384523"></a>

## FSubstrateMaterialCompilationOutput::FSubstrateMaterialCompilationOutput

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.cpp, строка 10 · function

```
FSubstrateMaterialCompilationOutput::FSubstrateMaterialCompilationOutput()
```

AST · строки 10–35

```
11 Инициализирует — : SubstrateMaterialType(0) , SubstrateClosureCount(0) , SubstrateUintPerPixel(0) , SubstrateMaterialBsdfFeatures(ESubstrateBsdfFeature::None) #if WITH_EDITOR , SubstrateMaterialDescription() , SharedLocalBasesCount(0) , RequestedBytePerPixel(0) , PlatformBytePerPixel(0) , RequestedClosurePerPixel(0) , PlatformClosurePixel(0) , bIsThin(0) , MaterialType(0) , bMaterialOutOfBudgetHasBeenSimplified(0) , bMaterialUsesLegacyGBufferDataPassThrough(0) , RootOperatorIndex(0)
29 Ветка препроцессора — #if WITH_EDITOR
30   Цикл — for (uint32 i = 0; i < SUBSTRATE_COMPILATION_OUTPUT_MAX_OPERATOR; ++i)
32     Записывает в Operators[i] значение FSubstrateOperator()
```

<a id="sym-1384524"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.cpp, строка 38 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FSubstrateOperator)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1384525"></a>

## FSubstrateOperator::FSubstrateOperator

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.cpp, строка 40 · function

```
FSubstrateOperator::FSubstrateOperator()
```

AST · строки 40–69

```
42 Ветка препроцессора — #if WITH_EDITOR
43   Записывает в OperatorType значение INDEX_NONE
44   Записывает в bNodeRequestParameterBlending значение false
45   Записывает в Index значение INDEX_NONE
46   Записывает в ParentIndex значение INDEX_NONE
47   Записывает в LeftIndex значение INDEX_NONE
48   Записывает в RightIndex значение INDEX_NONE
49   Записывает в ThicknessIndex значение INDEX_NONE
51   Записывает в BSDFIndex значение INDEX_NONE
52   Записывает в BSDFType значение 0
53   Записывает в BSDFRegisteredSharedLocalBasis значение FSubstrateRegisteredSharedLocalBasis()
54   Записывает в BSDFFeatures значение ESubstrateBsdfFeature::None
55   Записывает в SubUsage значение SUBSTRATE_OPERATOR_SUBUSAGE_NONE
56   Записывает в SubSurfaceType значение uint8(EMaterialSubSurfaceType::MSS_None)
58   Записывает в bBSDFWritesEmissive значение false
59   Записывает в bBSDFWritesAmbientOcclusion значение false
61   Записывает в MaxDistanceFromLeaves значение 0
62   Записывает в LayerDepth значение 0
63   Записывает в bIsTop значение false
64   Записывает в bIsBottom значение false
65   Записывает в bUseParameterBlending значение false
66   Записывает в bRootOfParameterBlendingSubTree значение false
67   Записывает в MaterialExpressionGuid значение FGuid()
```

<a id="sym-1384526"></a>

## FSubstrateOperator::CombineFlagsForParameterBlending

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.cpp, строка 71 · function

```
void FSubstrateOperator::CombineFlagsForParameterBlending(FSubstrateOperator & A,FSubstrateOperator & B)
```

AST · строки 71–77

```
73 Ветка препроцессора — #if WITH_EDITOR
74   Записывает в BSDFFeatures значение A.BSDFFeatures | B.BSDFFeatures
75   Записывает в SubSurfaceType значение uint32(SubstrateMergeSubSurfaceType(EMaterialSubSurfaceType(A.SubSurfaceType), EMaterialSubSurfaceType(B.SubSurfaceType)))
```

<a id="sym-1384527"></a>

## FSubstrateOperator::CopyFlagsForParameterBlending

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.cpp, строка 79 · function

```
void FSubstrateOperator::CopyFlagsForParameterBlending(FSubstrateOperator & A)
```

AST · строки 79–85

```
81 Ветка препроцессора — #if WITH_EDITOR
82   Записывает в BSDFFeatures значение A.BSDFFeatures
83   Записывает в SubSurfaceType значение A.SubSurfaceType
```

<a id="sym-1384528"></a>

## FSubstrateOperator::IsDiscarded

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.cpp, строка 87 · function

```
bool FSubstrateOperator::IsDiscarded() const
```

AST · строки 87–94

```
89 Ветка препроцессора — #if WITH_EDITOR
90   Возвращает bUseParameterBlending && !bRootOfParameterBlendingSubTree
91   Ветка препроцессора — #else
92     Возвращает true
```

<a id="sym-1384529"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.cpp, строка 96 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FSubstrateRegisteredSharedLocalBasis)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1384530"></a>

## FSubstrateRegisteredSharedLocalBasis::FSubstrateRegisteredSharedLocalBasis

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.cpp, строка 98 · function

```
FSubstrateRegisteredSharedLocalBasis::FSubstrateRegisteredSharedLocalBasis()
```

AST · строки 98–107

```
100 Ветка препроцессора — #if WITH_EDITOR
101   Записывает в NormalCodeChunk значение INDEX_NONE
102   Записывает в TangentCodeChunk значение INDEX_NONE
103   Записывает в NormalCodeChunkHash значение 0
104   Записывает в TangentCodeChunkHash значение 0
105   Записывает в GraphSharedLocalBasisIndex значение 0
```

<a id="sym-1384531"></a>

## ToString

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.cpp, строка 109 · function

```
const TCHAR * ToString(ESubstrateTileType Type)
```

AST · строки 109–125

```
111 Выбор ветви — switch (Type)
113   Ветка ESubstrateTileType::ESimple
113     Возвращает TEXT("Simple")
114   Ветка ESubstrateTileType::ESingle
114     Возвращает TEXT("Single")
115   Ветка ESubstrateTileType::EComplex
115     Возвращает TEXT("Complex")
116   Ветка ESubstrateTileType::EComplexSpecial
116     Возвращает TEXT("ComplexSpecial")
117   Ветка ESubstrateTileType::EOpaqueRoughRefraction
117     Возвращает TEXT("Opaque/RoughRefraction")
118   Ветка ESubstrateTileType::EOpaqueRoughRefractionSSSWithout
118     Возвращает TEXT("Opaque/RoughRefraction/SSSWithout")
119   Ветка ESubstrateTileType::EDecalSimple
119     Возвращает TEXT("Decal/Simple")
120   Ветка ESubstrateTileType::EDecalSingle
120     Возвращает TEXT("Decal/Single")
121   Ветка ESubstrateTileType::EDecalComplex
121     Возвращает TEXT("Decal/Complex")
124 Возвращает TEXT("Unknown")
```

<a id="sym-1384532"></a>

## FSubstrateRegisteredSharedLocalBasis::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 17 · prototype

```
FSubstrateRegisteredSharedLocalBasis::DECLARE_TYPE_LAYOUT(FSubstrateRegisteredSharedLocalBasis,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1384533"></a>

## FSubstrateRegisteredSharedLocalBasis::FSubstrateRegisteredSharedLocalBasis

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 19 · prototype

```
FSubstrateRegisteredSharedLocalBasis::FSubstrateRegisteredSharedLocalBasis()
```

[Разбор связанной реализации](symbols-1385.md#sym-1384530)

<a id="sym-1384534"></a>

## FSubstrateRegisteredSharedLocalBasis::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 21 · prototype

```
FSubstrateRegisteredSharedLocalBasis::LAYOUT_FIELD_EDITORONLY(int32,NormalCodeChunk)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384535"></a>

## FSubstrateRegisteredSharedLocalBasis::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 22 · prototype

```
FSubstrateRegisteredSharedLocalBasis::LAYOUT_FIELD_EDITORONLY(int32,TangentCodeChunk)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384536"></a>

## FSubstrateRegisteredSharedLocalBasis::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 23 · prototype

```
FSubstrateRegisteredSharedLocalBasis::LAYOUT_FIELD_EDITORONLY(uint64,NormalCodeChunkHash)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384537"></a>

## FSubstrateRegisteredSharedLocalBasis::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 24 · prototype

```
FSubstrateRegisteredSharedLocalBasis::LAYOUT_FIELD_EDITORONLY(uint64,TangentCodeChunkHash)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384538"></a>

## FSubstrateRegisteredSharedLocalBasis::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 25 · prototype

```
FSubstrateRegisteredSharedLocalBasis::LAYOUT_FIELD_EDITORONLY(uint8,GraphSharedLocalBasisIndex)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384539"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 65 · prototype

```
ESubstrateBsdfFeature DECLARE_INTRINSIC_TYPE_LAYOUT(ESubstrateBsdfFeature)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1384540"></a>

## ToString

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 83 · prototype

```
const TCHAR * ToString(ESubstrateTileType Type)
```

[Разбор связанной реализации](symbols-1385.md#sym-1384531)

<a id="sym-1384541"></a>

## GetSubstrateTileTypeFromMaterialType

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 85 · function

```
ESubstrateTileType GetSubstrateTileTypeFromMaterialType(uint32 InMaterialType)
```

AST · строки 85–94

```
92 Вызывает checkSlow(InMaterialType < SUBSTRATE_MATERIAL_TYPE_COUNT)
93 Возвращает ESubstrateTileType(InMaterialType)
```

<a id="sym-1384542"></a>

## GetSubstrateTileTypeAsUint8

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 96 · function

```
uint32 GetSubstrateTileTypeAsUint8(ESubstrateTileType In)
```

AST · строки 96–99

```
98 Возвращает 1u << uint32(In)
```

<a id="sym-1384543"></a>

## UsesSubstrateTileType

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 101 · function

```
bool UsesSubstrateTileType(uint8 InTypes,ESubstrateTileType In)
```

AST · строки 101–104

```
103 Возвращает uint32(InTypes) & (1u << uint32(In))
```

<a id="sym-1384544"></a>

## FSubstrateOperator::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 108 · prototype

```
FSubstrateOperator::DECLARE_TYPE_LAYOUT(FSubstrateOperator,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1384545"></a>

## FSubstrateOperator::FSubstrateOperator

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 110 · prototype

```
FSubstrateOperator::FSubstrateOperator()
```

[Разбор связанной реализации](symbols-1385.md#sym-1384525)

<a id="sym-1384546"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 117 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(int32,OperatorType)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384547"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 118 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(uint8,bNodeRequestParameterBlending)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384548"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 120 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(int32,Index)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384549"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 121 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(int32,ParentIndex)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384550"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 122 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(int32,LeftIndex)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384551"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 123 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(int32,RightIndex)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384552"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 124 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(int32,ThicknessIndex)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384553"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 127 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(int32,BSDFIndex)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Data used for BSDF type nodes only
```

<a id="sym-1384554"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 128 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(int32,BSDFType)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384555"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 129 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(FSubstrateRegisteredSharedLocalBasis,BSDFRegisteredSharedLocalBasis)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384556"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 130 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(ESubstrateBsdfFeature,BSDFFeatures)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384557"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 131 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(uint8,SubUsage)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384558"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 132 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(uint8,SubSurfaceType)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384559"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 134 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(uint8,bBSDFWritesEmissive)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384560"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 135 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(uint8,bBSDFWritesAmbientOcclusion)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384561"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 138 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(int32,MaxDistanceFromLeaves)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Data derived after the tree has been built.
```

<a id="sym-1384562"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 139 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(int32,LayerDepth)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384563"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 140 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(uint8,bIsTop)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384564"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 141 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(uint8,bIsBottom)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384565"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 143 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(uint8,bUseParameterBlending)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384566"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 144 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(uint8,bRootOfParameterBlendingSubTree)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384567"></a>

## FSubstrateOperator::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 145 · prototype

```
FSubstrateOperator::LAYOUT_FIELD_EDITORONLY(FGuid,MaterialExpressionGuid)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384568"></a>

## FSubstrateOperator::CombineFlagsForParameterBlending

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 147 · prototype

```
void FSubstrateOperator::CombineFlagsForParameterBlending(FSubstrateOperator & A,FSubstrateOperator & B)
```

[Разбор связанной реализации](symbols-1385.md#sym-1384526)

<a id="sym-1384569"></a>

## FSubstrateOperator::CopyFlagsForParameterBlending

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 149 · prototype

```
void FSubstrateOperator::CopyFlagsForParameterBlending(FSubstrateOperator & A)
```

[Разбор связанной реализации](symbols-1385.md#sym-1384527)

<a id="sym-1384570"></a>

## FSubstrateOperator::IsDiscarded

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 151 · prototype

```
bool FSubstrateOperator::IsDiscarded() const
```

[Разбор связанной реализации](symbols-1385.md#sym-1384528)

<a id="sym-1384571"></a>

## FSubstrateOperator::Has

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 153 · function

```
bool FSubstrateOperator::Has(ESubstrateBsdfFeature In) const
```

AST · строки 153–160

```
155 Ветка препроцессора — #if WITH_EDITOR
156   Возвращает EnumHasAnyFlags(BSDFFeatures, In)
157   Ветка препроцессора — #else
158     Возвращает false
```

<a id="sym-1384572"></a>

## FSubstrateMaterialCompilationOutput::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 182 · prototype

```
FSubstrateMaterialCompilationOutput::DECLARE_TYPE_LAYOUT(FSubstrateMaterialCompilationOutput,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1384573"></a>

## FSubstrateMaterialCompilationOutput::FSubstrateMaterialCompilationOutput

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 185 · prototype

```
FSubstrateMaterialCompilationOutput::FSubstrateMaterialCompilationOutput()
```

[Разбор связанной реализации](symbols-1385.md#sym-1384523)

<a id="sym-1384574"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 192 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD(uint8,SubstrateMaterialType)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Substrate material type, at compile time (Possible values from SUBSTRATE_MATERIAL_TYPE_XXX: simple/single/complex/complex special)
```

<a id="sym-1384575"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 195 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD(uint8,SubstrateClosureCount)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Substrate closure count, at compile time (0-7)
```

<a id="sym-1384576"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 198 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD(uint8,SubstrateUintPerPixel)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Substrate uint per pixel, at compile time (0-255)
```

<a id="sym-1384577"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 201 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD(ESubstrateBsdfFeature,SubstrateMaterialBsdfFeatures)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Substrate feature used across the material (Aniso, SSS, Fuzz, ...)
```

<a id="sym-1384578"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 211 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(FMemoryImageString,SubstrateMaterialDescription)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
The Substrate verbose description
```

<a id="sym-1384579"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 214 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint8,SharedLocalBasesCount)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
The number of local normal/tangent bases
```

<a id="sym-1384580"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 216 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint8,RequestedBytePerPixel)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Material requested byte count per pixel
```

<a id="sym-1384581"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 218 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint8,PlatformBytePerPixel)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
The byte count per pixel supported by the platform the material has been compiled against
```

<a id="sym-1384582"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 221 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint8,RequestedClosurePerPixel)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Material requested closure count per pixel
```

<a id="sym-1384583"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 223 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint8,PlatformClosurePixel)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
The closure count per pixel supported by the platform the material has been compiled against
```

<a id="sym-1384584"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 226 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint8,bIsThin)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Indicate that the material is considered a thin surface instead of a volume filled up with matter
```

<a id="sym-1384585"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 228 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint8,MaterialType)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Indicate the final material type
```

<a id="sym-1384586"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 235 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(int8,RootOperatorIndex)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1384587"></a>

## FSubstrateMaterialCompilationOutput::LAYOUT_ARRAY_EDITORONLY

Source/Runtime/Engine/Public/Rendering/SubstrateMaterialShared.h, строка 236 · prototype

```
FSubstrateMaterialCompilationOutput::LAYOUT_ARRAY_EDITORONLY(FSubstrateOperator,Operators,SUBSTRATE_COMPILATION_OUTPUT_MAX_OPERATOR)
```

[Одноимённые определения макроса](macros.md#macro-1507)

<a id="sym-1384588"></a>

## FTexture2DResource::FTexture2DResource

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 24 · prototype

```
FTexture2DResource::FTexture2DResource(UTexture2D * InOwner,const FStreamableRenderResourceState & InPostInitState)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348633)

Комментарий исходника

```
Minimal initialization constructor.

@param InOwner			UTexture2D which this FTexture2DResource represents.
@param InPostInitState	The renderthread coherent state the resource will have once InitRHI() will be called.
```

<a id="sym-1384589"></a>

## FTexture2DResource::~FTexture2DResource

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 30 · prototype

```
FTexture2DResource::~FTexture2DResource()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348635)

Комментарий исходника

```
Destructor, freeing MipData in the case of resource being destroyed without ever 
having been initialized by the rendering thread via InitRHI.
```

<a id="sym-1384590"></a>

## FTexture2DResource::GetTexture2DResource

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 33 · function

```
FTexture2DResource * FTexture2DResource::GetTexture2DResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 33–33

```
33 Возвращает this
```

<a id="sym-1384591"></a>

## FTexture2DResource::GetTexture2DResource

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 35 · function

```
const FTexture2DResource * FTexture2DResource::GetTexture2DResource() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 35–35

```
35 Возвращает this
```

<a id="sym-1384592"></a>

## FTexture2DResource::CacheSamplerStateInitializer

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 38 · prototype

```
void FTexture2DResource::CacheSamplerStateInitializer(const UTexture2D * InOwner)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348637)

Комментарий исходника

```
Set the value of Filter, AddressU, AddressV, AddressW and MipBias from FStreamableTextureResource on the gamethread.
```

<a id="sym-1384593"></a>

## FTexture2DResource::GetPlatformMipsSize

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 41 · prototype

```
uint64 FTexture2DResource::GetPlatformMipsSize(uint32 NumMips) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348641)

Комментарий исходника

```
Returns the platform mip size for the given mip count.
```

<a id="sym-1384594"></a>

## FTexture2DResource::InitRHI

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 43 · prototype

```
void FTexture2DResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348638)

<a id="sym-1384595"></a>

## FTexture2DResource::IsProxy

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 44 · function

```
bool FTexture2DResource::IsProxy() const
```

Результат определяет оператор != для левого операнда ProxiedResource и правого операнда nullptr.

AST · строки 44–44

```
44 Возвращает ProxiedResource != nullptr
```

<a id="sym-1384596"></a>

## FTexture2DResource::CalculateTightPackedMipSize

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 47 · prototype

```
uint32 FTexture2DResource::CalculateTightPackedMipSize(int32 SizeX,int32 SizeY,EPixelFormat PixelFormat,uint32 & OutPitch)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348642)

Комментарий исходника

```
returns mip size in bytes; fills OutPitch
```

<a id="sym-1384597"></a>

## FTexture2DResource::WarnRequiresTightPackedMip

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 50 · prototype

```
void FTexture2DResource::WarnRequiresTightPackedMip(int32 SizeX,int32 SizeY,EPixelFormat PixelFormat,uint32 Pitch)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348643)

Комментарий исходника

```
warn if "Pitch" is not compatible with tight-packed requirement
```

<a id="sym-1384598"></a>

## FTexture2DResource::FTexture2DResource

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 59 · prototype

```
FTexture2DResource::FTexture2DResource(UTexture2D * InOwner,const FTexture2DResource * InProxiedResource)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348634)

Комментарий исходника

```
Make this Texture2DResource Proxy another one.

@param InOwner             UTexture2D which this FTexture2DResource represents.
@param InProxiedResource   The resource to proxy.
```

<a id="sym-1384599"></a>

## FTexture2DResource::CreateTexture

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 61 · prototype

```
void FTexture2DResource::CreateTexture(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348639)

<a id="sym-1384600"></a>

## FTexture2DResource::CreatePartiallyResidentTexture

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 62 · prototype

```
void FTexture2DResource::CreatePartiallyResidentTexture(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348640)

<a id="sym-1384601"></a>

## FTexture2DResource::GetData

Source/Runtime/Engine/Public/Rendering/Texture2DResource.h, строка 85 · prototype

```
void FTexture2DResource::GetData(uint32 MipIndex,void * Dest,uint32 DestPitch,uint64 DestSize)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348644)

Комментарий исходника

```
Writes the data for a single mip-level into a destination buffer.
@param MipIndex	The index of the mip-level to read.
@param Dest		The address of the destination buffer to receive the mip-level's data.
@param DestPitch	Number of bytes per row
```

<a id="sym-1384602"></a>

## FReplayResultHandler::InitResultHandler

Source/Runtime/Engine/Public/ReplayHelper.h, строка 24 · prototype

```
void FReplayResultHandler::InitResultHandler(FReplayHelper * InReplayHelper)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349030)

<a id="sym-1384603"></a>

## FReplayResultHandler::HandleNetResult

Source/Runtime/Engine/Public/ReplayHelper.h, строка 26 · prototype

```
UE::Net::EHandleNetResult FReplayResultHandler::HandleNetResult(UE::Net::FNetResult && InResult)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349031)

<a id="sym-1384604"></a>

## FReplayHelper::FReplayHelper

Source/Runtime/Engine/Public/ReplayHelper.h, строка 40 · prototype

```
FReplayHelper::FReplayHelper()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348973)

<a id="sym-1384605"></a>

## FReplayHelper::~FReplayHelper

Source/Runtime/Engine/Public/ReplayHelper.h, строка 41 · prototype

```
FReplayHelper::~FReplayHelper()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348974)

<a id="sym-1384606"></a>

## FReplayHelper::FReplayHelper

Source/Runtime/Engine/Public/ReplayHelper.h, строка 44 · prototype

```
FReplayHelper::FReplayHelper(FReplayHelper &&)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384607"></a>

## FReplayHelper::FReplayHelper

Source/Runtime/Engine/Public/ReplayHelper.h, строка 45 · prototype

```
FReplayHelper::FReplayHelper(const FReplayHelper &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384608"></a>

## FReplayHelper::operator =

Source/Runtime/Engine/Public/ReplayHelper.h, строка 46 · prototype

```
FReplayHelper & FReplayHelper::operator =(const FReplayHelper &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1384609"></a>

## FReplayHelper::operator =

Source/Runtime/Engine/Public/ReplayHelper.h, строка 47 · prototype

```
FReplayHelper & FReplayHelper::operator =(FReplayHelper &&)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1384610"></a>

## FReplayHelper::Serialize

Source/Runtime/Engine/Public/ReplayHelper.h, строка 50 · prototype

```
void FReplayHelper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349012)

Комментарий исходника

```
For collection of GC references
```

<a id="sym-1384611"></a>

## FReplayHelper::Init

Source/Runtime/Engine/Public/ReplayHelper.h, строка 54 · prototype

```
TSharedPtr<INetworkReplayStreamer> FReplayHelper::Init(const FURL & URL)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348975)

<a id="sym-1384612"></a>

## FReplayHelper::SetPlaybackNetworkVersions

Source/Runtime/Engine/Public/ReplayHelper.h, строка 56 · prototype

```
void FReplayHelper::SetPlaybackNetworkVersions(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348976)

<a id="sym-1384613"></a>

## FReplayHelper::SetPlaybackNetworkVersions

Source/Runtime/Engine/Public/ReplayHelper.h, строка 57 · prototype

```
void FReplayHelper::SetPlaybackNetworkVersions(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348977)

<a id="sym-1384614"></a>

## FReplayHelper::GetPlaybackReplayVersion

Source/Runtime/Engine/Public/ReplayHelper.h, строка 59 · prototype

```
FReplayCustomVersion::Type FReplayHelper::GetPlaybackReplayVersion() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348978)

<a id="sym-1384615"></a>

## FReplayHelper::StartRecording

Source/Runtime/Engine/Public/ReplayHelper.h, строка 61 · prototype

```
void FReplayHelper::StartRecording(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348980)

<a id="sym-1384616"></a>

## FReplayHelper::StopReplay

Source/Runtime/Engine/Public/ReplayHelper.h, строка 62 · prototype

```
void FReplayHelper::StopReplay()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348981)

<a id="sym-1384617"></a>

## FReplayHelper::OnStartRecordingComplete

Source/Runtime/Engine/Public/ReplayHelper.h, строка 64 · prototype

```
void FReplayHelper::OnStartRecordingComplete(const FStartStreamingResult & Result)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348979)

<a id="sym-1384618"></a>

## FReplayHelper::WriteNetworkDemoHeader

Source/Runtime/Engine/Public/ReplayHelper.h, строка 66 · prototype

```
void FReplayHelper::WriteNetworkDemoHeader(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348982)

<a id="sym-1384619"></a>

## FReplayHelper::ReadPlaybackDemoHeader

Source/Runtime/Engine/Public/ReplayHelper.h, строка 67 · prototype

```
bool FReplayHelper::ReadPlaybackDemoHeader(FString & Error)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348986)

<a id="sym-1384620"></a>

## FReplayHelper::FlushNetChecked

Source/Runtime/Engine/Public/ReplayHelper.h, строка 69 · prototype

```
void FReplayHelper::FlushNetChecked(UNetConnection & NetConnection)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348988)

<a id="sym-1384621"></a>

## FReplayHelper::WritePacket

Source/Runtime/Engine/Public/ReplayHelper.h, строка 70 · prototype

```
void FReplayHelper::WritePacket(FArchive & Ar,uint8 * Data,int32 Count)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349003)

<a id="sym-1384622"></a>

## FReplayHelper::OnSeamlessTravelStart

Source/Runtime/Engine/Public/ReplayHelper.h, строка 72 · prototype

```
void FReplayHelper::OnSeamlessTravelStart(UWorld * InWorld,const FString & LevelName,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348983)

<a id="sym-1384623"></a>

## FReplayHelper::CreateSpectatorController

Source/Runtime/Engine/Public/ReplayHelper.h, строка 74 · prototype

```
APlayerController * FReplayHelper::CreateSpectatorController(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348984)

<a id="sym-1384624"></a>

## FReplayHelper::HasLevelStreamingFixes

Source/Runtime/Engine/Public/ReplayHelper.h, строка 76 · function

```
bool FReplayHelper::HasLevelStreamingFixes() const
```

AST · строки 76–79

```
78 Возвращает bHasLevelStreamingFixes
```

<a id="sym-1384625"></a>

## FReplayHelper::HasDeltaCheckpoints

Source/Runtime/Engine/Public/ReplayHelper.h, строка 81 · function

```
bool FReplayHelper::HasDeltaCheckpoints() const
```

AST · строки 81–84

```
83 Возвращает bHasDeltaCheckpoints
```

<a id="sym-1384626"></a>

## FReplayHelper::HasGameSpecificFrameData

Source/Runtime/Engine/Public/ReplayHelper.h, строка 86 · function

```
bool FReplayHelper::HasGameSpecificFrameData() const
```

AST · строки 86–89

```
88 Возвращает bHasGameSpecificFrameData
```

<a id="sym-1384627"></a>

## FReplayHelper::GetPlaybackGuid

Source/Runtime/Engine/Public/ReplayHelper.h, строка 91 · function

```
FGuid FReplayHelper::GetPlaybackGuid() const
```

AST · строки 91–94

```
93 Возвращает PlaybackDemoHeader.Guid
```

<a id="sym-1384628"></a>

## FReplayHelper::AddNewLevel

Source/Runtime/Engine/Public/ReplayHelper.h, строка 96 · prototype

```
void FReplayHelper::AddNewLevel(const FString & NewLevelName)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348985)

<a id="sym-1384629"></a>

## FReplayHelper::TickRecording

Source/Runtime/Engine/Public/ReplayHelper.h, строка 98 · prototype

```
void FReplayHelper::TickRecording(float DeltaSeconds,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348987)

<a id="sym-1384630"></a>

## FReplayHelper::SaveCheckpoint

Source/Runtime/Engine/Public/ReplayHelper.h, строка 100 · prototype

```
void FReplayHelper::SaveCheckpoint(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348990)

<a id="sym-1384631"></a>

## FReplayHelper::TickCheckpoint

Source/Runtime/Engine/Public/ReplayHelper.h, строка 101 · prototype

```
void FReplayHelper::TickCheckpoint(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348994)

<a id="sym-1384632"></a>

## FReplayHelper::ShouldSaveCheckpoint

Source/Runtime/Engine/Public/ReplayHelper.h, строка 102 · prototype

```
bool FReplayHelper::ShouldSaveCheckpoint() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349016)

<a id="sym-1384633"></a>

## FReplayHelper::GetCheckpointSaveMaxMSPerFrame

Source/Runtime/Engine/Public/ReplayHelper.h, строка 105 · prototype

```
float FReplayHelper::GetCheckpointSaveMaxMSPerFrame() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349017)

Комментарий исходника

```
Returns either CheckpointSaveMaxMSPerFrame or the value of demo.CheckpointSaveMaxMSPerFrameOverride if it's >= 0.
```

<a id="sym-1384634"></a>

## FReplayHelper::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Public/ReplayHelper.h, строка 107 · prototype

```
FReplayHelper::DECLARE_DELEGATE_OneParam(FOnReplayRecordError,const UE::Net::TNetResult<EReplayResult> &)
```

Явное объявление · строки 107–107

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReplayRecordError,const UE::Net::TNetResult<EReplayResult> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1384635"></a>

## FReplayHelper::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Public/ReplayHelper.h, строка 110 · prototype

```
FReplayHelper::DECLARE_DELEGATE_OneParam(FOnReplayPlaybackError,const UE::Net::TNetResult<EReplayResult> &)
```

Явное объявление · строки 110–110

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReplayPlaybackError,const UE::Net::TNetResult<EReplayResult> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1384636"></a>

## FReplayHelper::GetClampedDeltaSeconds

Source/Runtime/Engine/Public/ReplayHelper.h, строка 113 · prototype

```
float FReplayHelper::GetClampedDeltaSeconds(UWorld * World,const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349006)

<a id="sym-1384637"></a>

## FReplayHelper::GetDemoCurrentTimeInMS

Source/Runtime/Engine/Public/ReplayHelper.h, строка 115 · function

```
uint32 FReplayHelper::GetDemoCurrentTimeInMS() const
```

AST · строки 115–115

```
115 Возвращает (uint32)((double)DemoCurrentTime * 1000)
```

<a id="sym-1384638"></a>

## FReplayHelper::GetLastCheckpointTimeInMS

Source/Runtime/Engine/Public/ReplayHelper.h, строка 116 · function

```
uint32 FReplayHelper::GetLastCheckpointTimeInMS() const
```

AST · строки 116–116

```
116 Возвращает (uint32)((double)LastCheckpointTime * 1000)
```

<a id="sym-1384639"></a>

## FReplayHelper::ResetState

Source/Runtime/Engine/Public/ReplayHelper.h, строка 118 · prototype

```
void FReplayHelper::ResetState()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349018)

<a id="sym-1384640"></a>

## FReplayHelper::AddOrUpdateEvent

Source/Runtime/Engine/Public/ReplayHelper.h, строка 120 · prototype

```
void FReplayHelper::AddOrUpdateEvent(const FString & Name,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349021)

<a id="sym-1384641"></a>

## FReplayHelper::SetAnalyticsProvider

Source/Runtime/Engine/Public/ReplayHelper.h, строка 122 · prototype

```
void FReplayHelper::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InProvider)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349023)

<a id="sym-1384642"></a>

## FReplayHelper::RequestCheckpoint

Source/Runtime/Engine/Public/ReplayHelper.h, строка 124 · prototype

```
void FReplayHelper::RequestCheckpoint()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349025)

<a id="sym-1384643"></a>

## FReplayHelper::RemoveActorFromCheckpoint

Source/Runtime/Engine/Public/ReplayHelper.h, строка 126 · prototype

```
void FReplayHelper::RemoveActorFromCheckpoint(UNetConnection * Connection,AActor * Actor)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349026)

<a id="sym-1384644"></a>

## FReplayHelper::NotifyActorDestroyed

Source/Runtime/Engine/Public/ReplayHelper.h, строка 128 · prototype

```
void FReplayHelper::NotifyActorDestroyed(UNetConnection * Connection,AActor * Actor)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349027)

<a id="sym-1384645"></a>

## FReplayHelper::OnLevelAddedToWorld

Source/Runtime/Engine/Public/ReplayHelper.h, строка 132 · prototype

```
void FReplayHelper::OnLevelAddedToWorld(ULevel * Level,UWorld * World)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349019)

Комментарий исходника

```
Hooks used to determine when levels are streamed in, streamed out, or if there's a map change.
```

<a id="sym-1384646"></a>

## FReplayHelper::OnLevelRemovedFromWorld

Source/Runtime/Engine/Public/ReplayHelper.h, строка 133 · prototype

```
void FReplayHelper::OnLevelRemovedFromWorld(ULevel * Level,UWorld * World)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349020)

<a id="sym-1384647"></a>

## FReplayHelper::RecordFrame

Source/Runtime/Engine/Public/ReplayHelper.h, строка 135 · prototype

```
void FReplayHelper::RecordFrame(float DeltaSeconds,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348989)

<a id="sym-1384648"></a>

## FReplayHelper::WriteDemoFrame

Source/Runtime/Engine/Public/ReplayHelper.h, строка 137 · prototype

```
void FReplayHelper::WriteDemoFrame(UNetConnection * Connection,FArchive & Ar,TArray<FQueuedDemoPacket> & QueuedPackets,float FrameTime,EWriteDemoFrameFlags Flags)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349002)

<a id="sym-1384649"></a>

## FReplayHelper::ReadDemoFrame

Source/Runtime/Engine/Public/ReplayHelper.h, строка 138 · prototype

```
bool FReplayHelper::ReadDemoFrame(UNetConnection * Connection,FArchive & Ar,TArray<FPlaybackPacket> & InPlaybackPackets,const bool bForLevelFastForward,const FArchivePos MaxArchiveReadPos,float * OutTime)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349014)

<a id="sym-1384650"></a>

## FReplayHelper::ReadPacket

Source/Runtime/Engine/Public/ReplayHelper.h, строка 165 · prototype

```
const EReadPacketState FReplayHelper::ReadPacket(FArchive & Archive,TArray<uint8> & OutBuffer,const EReadPacketMode Mode)
```

Комментарий исходника

```
Reads a formatted Demo Packet from the given archive (which is expected to be in Demo Frame format).

@param Archive			The archive from which to read.
@param OutBuffer			Data used to store the read packet data.
						Note, this will stomp on existing memory instead of appending.
@param MaxBufferSize		Largest expected packet buffer size. Used to detect corruption.
@param Mode				How to handle packet data

@return EReadPacketState
```

<a id="sym-1384651"></a>

## FReplayHelper::CacheNetGuids

Source/Runtime/Engine/Public/ReplayHelper.h, строка 167 · prototype

```
void FReplayHelper::CacheNetGuids(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349007)

<a id="sym-1384652"></a>

## FReplayHelper::SerializeGuidCache

Source/Runtime/Engine/Public/ReplayHelper.h, строка 169 · prototype

```
bool FReplayHelper::SerializeGuidCache(UNetConnection * Connection,const FRepActorsCheckpointParams & Params,FArchive * CheckpointArchive)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348995)

<a id="sym-1384653"></a>

## FReplayHelper::SerializeDeletedStartupActors

Source/Runtime/Engine/Public/ReplayHelper.h, строка 170 · prototype

```
bool FReplayHelper::SerializeDeletedStartupActors(UNetConnection * Connection,const FRepActorsCheckpointParams & Params,FArchive * CheckpointArchive)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348996)

<a id="sym-1384654"></a>

## FReplayHelper::SerializeDeltaDynamicDestroyed

Source/Runtime/Engine/Public/ReplayHelper.h, строка 171 · prototype

```
bool FReplayHelper::SerializeDeltaDynamicDestroyed(UNetConnection * Connection,const FRepActorsCheckpointParams & Params,FArchive * CheckpointArchive)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348997)

<a id="sym-1384655"></a>

## FReplayHelper::SerializeDeltaClosedChannels

Source/Runtime/Engine/Public/ReplayHelper.h, строка 172 · prototype

```
bool FReplayHelper::SerializeDeltaClosedChannels(UNetConnection * Connection,const FRepActorsCheckpointParams & Params,FArchive * CheckpointArchive)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348998)

<a id="sym-1384656"></a>

## FReplayHelper::ReplicateCheckpointActor

Source/Runtime/Engine/Public/ReplayHelper.h, строка 184 · prototype

```
bool FReplayHelper::ReplicateCheckpointActor(AActor * ToReplicate,UNetConnection * Connection,class FRepActorsCheckpointParams & Params)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349008)

Комментарий исходника

```
Replicates the given prioritized actors, so their packets can be captured for recording.
This should be used for normal frame recording.
@see ReplicateCheckpointActor for recording during checkpoints.

@param ToReplicate	The actors to replicate.
@param RepStartTime	The start time for replication.

@return True if there is time remaining to replicate more Actors, False otherwise.
```

<a id="sym-1384657"></a>

## FReplayHelper::ReplicateActor

Source/Runtime/Engine/Public/ReplayHelper.h, строка 186 · prototype

```
bool FReplayHelper::ReplicateActor(AActor * Actor,UNetConnection * Connection,bool bMustReplicate)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349013)

<a id="sym-1384658"></a>

## FReplayHelper::SaveExternalData

Source/Runtime/Engine/Public/ReplayHelper.h, строка 199 · prototype

```
void FReplayHelper::SaveExternalData(UNetConnection * Connection,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349004)

<a id="sym-1384659"></a>

## FReplayHelper::LoadExternalData

Source/Runtime/Engine/Public/ReplayHelper.h, строка 200 · prototype

```
void FReplayHelper::LoadExternalData(FArchive & Ar,const float TimeSeconds)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349009)

<a id="sym-1384660"></a>

## FReplayHelper::SetExternalDataForObject

Source/Runtime/Engine/Public/ReplayHelper.h, строка 202 · prototype

```
bool FReplayHelper::SetExternalDataForObject(UNetConnection * Connection,UObject * OwningObject,const uint8 * Src,const int32 NumBits)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349010)

<a id="sym-1384661"></a>

## FReplayHelper::ResetDeltaCheckpointTracking

Source/Runtime/Engine/Public/ReplayHelper.h, строка 204 · prototype

```
void FReplayHelper::ResetDeltaCheckpointTracking(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349029)

<a id="sym-1384662"></a>

## FReplayHelper::FCheckpointStepHelper::FCheckpointStepHelper

Source/Runtime/Engine/Public/ReplayHelper.h, строка 275 · prototype

```
FReplayHelper::FCheckpointStepHelper::FCheckpointStepHelper()
```

Явное объявление · строки 275–275

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384663"></a>

## FReplayHelper::FCheckpointStepHelper::FCheckpointStepHelper

Source/Runtime/Engine/Public/ReplayHelper.h, строка 276 · function

```
FReplayHelper::FCheckpointStepHelper::FCheckpointStepHelper(ECheckpointSaveState InCheckpointState,const double InCheckpointStartTime,int32 * InCurrentIndex,int32 InTotalCount)
```

AST · строки 276–284

```
277 Инициализирует — : CheckpointState(InCheckpointState) , CheckpointStartTime(InCheckpointStartTime) , CurrentIndex(InCurrentIndex) , TotalCount(InTotalCount)
282 Вызывает check(InCurrentIndex)
283 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-1384664"></a>

## FReplayHelper::FCheckpointStepHelper::~FCheckpointStepHelper

Source/Runtime/Engine/Public/ReplayHelper.h, строка 286 · function

```
FReplayHelper::FCheckpointStepHelper::~FCheckpointStepHelper()
```

AST · строки 286–317

```
288 Объявляет — const double EndTime = FPlatformTime::Seconds();
289 Объявляет — const double TotalTimeInMS = (EndTime - CheckpointStartTime) * 1000.0;
290 Объявляет — const double StepTimeInMS = (EndTime - StartTime) * 1000.0;
292 Объявляет — const TCHAR* StateStr = TEXT("Unknown");
294 Выбор ветви — switch (CheckpointState)
296   Ветка ECheckpointSaveState::ProcessCheckpointActors
297     Записывает в StateStr значение TEXT("ProcessCheckpointActors")
298     Выходит из ближайшего цикла или switch — break;
299   Ветка ECheckpointSaveState::SerializeDeletedStartupActors
300     Записывает в StateStr значение TEXT("SerializeDeletedStartupActors")
301     Выходит из ближайшего цикла или switch — break;
302   Ветка ECheckpointSaveState::SerializeDeltaDynamicDestroyed
303     Записывает в StateStr значение TEXT("SerializeDeltaDynamicDestroyed")
304     Выходит из ближайшего цикла или switch — break;
305   Ветка ECheckpointSaveState::SerializeDeltaClosedChannels
306     Записывает в StateStr значение TEXT("SerializeDeltaClosedChannels")
307     Выходит из ближайшего цикла или switch — break;
308   Ветка ECheckpointSaveState::SerializeGuidCache
309     Записывает в StateStr значение TEXT("SerializeGuidCache")
310     Выходит из ближайшего цикла или switch — break;
311   Ветка default
312     Вызывает ensureMsgf(false, TEXT("FCheckpointStepHelper: Unsupported checkpoint state: %d"), EnumToUnderlyingType(CheckpointState))
313     Выходит из ближайшего цикла или switch — break;
316 Вызывает UE_LOGF(LogDemo, Verbose, "Checkpoint. %ls: %i/%i, took %.2fms (Total this frame: %.2fms)", StateStr, *CurrentIndex, TotalCount, StepTimeInMS, TotalTimeInMS)
```

<a id="sym-1384665"></a>

## FReplayHelper::FCheckpointSaveStateContext::FCheckpointSaveStateContext

Source/Runtime/Engine/Public/ReplayHelper.h, строка 343 · function

```
FReplayHelper::FCheckpointSaveStateContext::FCheckpointSaveStateContext()
```

AST · строки 343–355

```
344 Инициализирует — : CheckpointSaveState(ECheckpointSaveState::Idle) , TotalCheckpointSaveTimeSeconds(0.0) , TotalCheckpointReplicationTimeSeconds(0.0) , bWriteCheckpointOffset(false) , TotalCheckpointSaveFrames(0) , TotalCheckpointActors(0) , CheckpointOffset(0) , GuidCacheSize(0) , NextAmortizedItem(0) , NumNetGuidsForRecording(0) , NetGuidsCountPos(0)
355 Пустое тело функции.
```

<a id="sym-1384666"></a>

## FReplayHelper::FCheckpointSaveStateContext::CountBytes

Source/Runtime/Engine/Public/ReplayHelper.h, строка 381 · prototype

```
void FReplayHelper::FCheckpointSaveStateContext::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349011)

<a id="sym-1384667"></a>

## FReplayHelper::FLevelStatus::FLevelStatus

Source/Runtime/Engine/Public/ReplayHelper.h, строка 418 · function

```
FReplayHelper::FLevelStatus::FLevelStatus(const FString & LevelPackageName)
```

AST · строки 418–424

```
418 Инициализирует — : LevelName(LevelPackageName), LevelIndex(INDEX_NONE), bIsReady(false), bHasBeenSeen(false)
423 Пустое тело функции.
```

<a id="sym-1384668"></a>

## FReplayHelper::FLevelStatus::CountBytes

Source/Runtime/Engine/Public/ReplayHelper.h, строка 438 · function

```
void FReplayHelper::FLevelStatus::CountBytes(FArchive & Ar) const
```

Передаёт управление LevelName.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает LevelName.CountBytes(Ar)
```

<a id="sym-1384669"></a>

## FReplayHelper::ResetLevelMap

Source/Runtime/Engine/Public/ReplayHelper.h, строка 465 · prototype

```
void FReplayHelper::ResetLevelMap()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349001)

<a id="sym-1384670"></a>

## FReplayHelper::ClearLevelMap

Source/Runtime/Engine/Public/ReplayHelper.h, строка 466 · prototype

```
void FReplayHelper::ClearLevelMap()
```

[Разбор связанной реализации](symbols-1349.md#sym-1349000)

<a id="sym-1384671"></a>

## FReplayHelper::GetLevelPackageName

Source/Runtime/Engine/Public/ReplayHelper.h, строка 482 · prototype

```
FString FReplayHelper::GetLevelPackageName(const ULevel & InLevel)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349005)

<a id="sym-1384672"></a>

## FReplayHelper::ResetLevelStatuses

Source/Runtime/Engine/Public/ReplayHelper.h, строка 484 · prototype

```
void FReplayHelper::ResetLevelStatuses()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348999)

<a id="sym-1384673"></a>

## FReplayHelper::ClearLevelStreamingState

Source/Runtime/Engine/Public/ReplayHelper.h, строка 485 · function

```
void FReplayHelper::ClearLevelStreamingState()
```

AST · строки 485–493

```
487 Вызывает AllLevelStatuses.Empty()
488 Вызывает LevelStatusesByName.Empty()
489 Вызывает SeenLevelStatuses.Empty()
490 Вызывает LevelsPendingFastForward.Empty()
491 Записывает в NumLevelsAddedThisFrame значение 0
492 Вызывает LevelStatusIndexByLevel.Reset()
```

<a id="sym-1384674"></a>

## FReplayHelper::FindOrAddLevelStatus

Source/Runtime/Engine/Public/ReplayHelper.h, строка 495 · function

```
FLevelStatus & FReplayHelper::FindOrAddLevelStatus(const ULevel & Level)
```

Границы Ctags · строки 495–509

```
498 Объявляет — int32* LevelStatusIndex = LevelStatusIndexByLevel.Find(&Level);
500 Если (LevelStatusIndex)
502   Возвращает AllLevelStatuses[*LevelStatusIndex]
505 Объявляет — FLevelStatus& LevelStatus = FindOrAddLevelStatus(GetLevelPackageName(Level));
506 Вызывает LevelStatusIndexByLevel.Add(&Level, LevelStatus.LevelIndex)
508 Возвращает LevelStatus
```

<a id="sym-1384675"></a>

## FReplayHelper::FindOrAddLevelStatus

Source/Runtime/Engine/Public/ReplayHelper.h, строка 511 · function

```
FLevelStatus & FReplayHelper::FindOrAddLevelStatus(const FString & LevelPackageName)
```

Границы Ctags · строки 511–514

```
513 Возвращает FindOrAddLevelStatus(FString(LevelPackageName))
```

<a id="sym-1384676"></a>

## FReplayHelper::FindOrAddLevelStatus

Source/Runtime/Engine/Public/ReplayHelper.h, строка 516 · function

```
FLevelStatus & FReplayHelper::FindOrAddLevelStatus(FString && LevelPackageName)
```

Границы Ctags · строки 516–530

```
518 Если (int32* LevelStatusIndex = LevelStatusesByName.Find(LevelPackageName))
520   Возвращает AllLevelStatuses[*LevelStatusIndex]
523 Объявляет — const int32 Index = AllLevelStatuses.Emplace(LevelPackageName);
524 Записывает в AllLevelStatuses[Index].LevelIndex значение Index
526 Вызывает LevelStatusesByName.Add(MoveTemp(LevelPackageName), Index)
527 Операция — NumLevelsAddedThisFrame++
529 Возвращает AllLevelStatuses[Index]
```

<a id="sym-1384677"></a>

## FReplayHelper::GetLevelStatus

Source/Runtime/Engine/Public/ReplayHelper.h, строка 532 · function

```
FLevelStatus & FReplayHelper::GetLevelStatus(const int32 SeenLevelIndex)
```

Границы Ctags · строки 532–535

```
534 Возвращает AllLevelStatuses[SeenLevelStatuses[SeenLevelIndex - 1]]
```

<a id="sym-1384678"></a>

## FReplayHelper::GetLevelStatus

Source/Runtime/Engine/Public/ReplayHelper.h, строка 537 · function

```
FLevelStatus & FReplayHelper::GetLevelStatus(const FString & LevelPackageName)
```

Границы Ctags · строки 537–540

```
539 Возвращает AllLevelStatuses[LevelStatusesByName[LevelPackageName]]
```

<a id="sym-1384679"></a>

## FReplayHelper::ReadDeletedStartupActors

Source/Runtime/Engine/Public/ReplayHelper.h, строка 556 · prototype

```
void FReplayHelper::ReadDeletedStartupActors(UNetConnection * Connection,FArchive & Ar,TSet<FString> & DeletedStartupActors)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349022)

<a id="sym-1384680"></a>

## FReplayHelper::GetCheckpointSaveState

Source/Runtime/Engine/Public/ReplayHelper.h, строка 558 · function

```
ECheckpointSaveState FReplayHelper::GetCheckpointSaveState() const
```

AST · строки 558–558

```
558 Возвращает CheckpointSaveContext.CheckpointSaveState
```

<a id="sym-1384681"></a>

## FReplayHelper::ProcessCheckpointActors

Source/Runtime/Engine/Public/ReplayHelper.h, строка 560 · prototype

```
void FReplayHelper::ProcessCheckpointActors(UNetConnection * Connection,TArrayView<FPendingCheckPointActor> PendingActors,int32 & NextIndex,FRepActorsCheckpointParams & Params)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348993)

<a id="sym-1384682"></a>

## FReplayHelper::NotifyReplayError

Source/Runtime/Engine/Public/ReplayHelper.h, строка 562 · prototype

```
void FReplayHelper::NotifyReplayError(UE::Net::TNetResult<EReplayResult> && Result)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349028)

<a id="sym-1384683"></a>

## UReplayNetConnection::UReplayNetConnection

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 17 · prototype

```
UReplayNetConnection::UReplayNetConnection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349032)

<a id="sym-1384684"></a>

## UReplayNetConnection::Tick

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 19 · prototype

```
void UReplayNetConnection::Tick(float DeltaSEconds)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349036)

<a id="sym-1384685"></a>

## UReplayNetConnection::InitConnection

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 22 · prototype

```
void UReplayNetConnection::InitConnection(UNetDriver * InDriver,EConnectionState InState,const FURL & InURL,int32 InConnectionSpeed=0,int32 InMaxPacket=0)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349033)

Комментарий исходника

```
UNetConnection interface.
```

<a id="sym-1384686"></a>

## UReplayNetConnection::LowLevelGetRemoteAddress

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 23 · prototype

```
FString UReplayNetConnection::LowLevelGetRemoteAddress(bool bAppendPort=false)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349038)

<a id="sym-1384687"></a>

## UReplayNetConnection::LowLevelDescribe

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 24 · prototype

```
FString UReplayNetConnection::LowLevelDescribe()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349041)

<a id="sym-1384688"></a>

## UReplayNetConnection::LowLevelSend

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 25 · prototype

```
void UReplayNetConnection::LowLevelSend(void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349039)

<a id="sym-1384689"></a>

## UReplayNetConnection::IsNetReady

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 28 · prototype

```
int32 UReplayNetConnection::IsNetReady(bool bSaturate)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349042)

<a id="sym-1384690"></a>

## UReplayNetConnection::IsNetReady

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 30 · function

```
bool UReplayNetConnection::IsNetReady() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-1384691"></a>

## UReplayNetConnection::HandleClientPlayer

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 35 · prototype

```
void UReplayNetConnection::HandleClientPlayer(APlayerController * PC,UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349045)

<a id="sym-1384692"></a>

## UReplayNetConnection::GetRemoteAddr

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 36 · prototype

```
TSharedPtr<const FInternetAddr> UReplayNetConnection::GetRemoteAddr()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349048)

<a id="sym-1384693"></a>

## UReplayNetConnection::ClientHasInitializedLevel

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 37 · prototype

```
bool UReplayNetConnection::ClientHasInitializedLevel(const ULevel * TestLevel) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349049)

<a id="sym-1384694"></a>

## UReplayNetConnection::RemoteAddressToString

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 38 · function

```
FString UReplayNetConnection::RemoteAddressToString()
```

Возвращает результат TEXT с аргументами "Replay". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TEXT("Replay")
```

<a id="sym-1384695"></a>

## UReplayNetConnection::CleanUp

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 39 · prototype

```
void UReplayNetConnection::CleanUp()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349034)

<a id="sym-1384696"></a>

## UReplayNetConnection::Serialize

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 40 · prototype

```
void UReplayNetConnection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349037)

<a id="sym-1384697"></a>

## UReplayNetConnection::NotifyActorDestroyed

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 41 · prototype

```
void UReplayNetConnection::NotifyActorDestroyed(AActor * Actor,bool IsSeamlessTravel=false)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349055)

<a id="sym-1384698"></a>

## UReplayNetConnection::IsReplayReady

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 42 · prototype

```
bool UReplayNetConnection::IsReplayReady() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349043)

<a id="sym-1384699"></a>

## UReplayNetConnection::NotifyActorChannelCleanedUp

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 44 · prototype

```
void UReplayNetConnection::NotifyActorChannelCleanedUp(UActorChannel * Channel,EChannelCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349058)

<a id="sym-1384700"></a>

## UReplayNetConnection::InitRemoteConnection

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 46 · function

```
void UReplayNetConnection::InitRemoteConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,const class FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1384701"></a>

## UReplayNetConnection::InitLocalConnection

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 47 · function

```
void UReplayNetConnection::InitLocalConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1384702"></a>

## UReplayNetConnection::StartRecording

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 49 · prototype

```
void UReplayNetConnection::StartRecording()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349035)

<a id="sym-1384703"></a>

## UReplayNetConnection::AddEvent

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 51 · prototype

```
void UReplayNetConnection::AddEvent(const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349050)

<a id="sym-1384704"></a>

## UReplayNetConnection::AddOrUpdateEvent

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 52 · prototype

```
void UReplayNetConnection::AddOrUpdateEvent(const FString & EventName,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349051)

<a id="sym-1384705"></a>

## UReplayNetConnection::AddUserToReplay

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 54 · prototype

```
void UReplayNetConnection::AddUserToReplay(const FString & UserString)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349053)

<a id="sym-1384706"></a>

## UReplayNetConnection::GetActiveReplayName

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 56 · function

```
FString UReplayNetConnection::GetActiveReplayName() const
```

AST · строки 56–56

```
56 Возвращает ReplayHelper.ActiveReplayName
```

<a id="sym-1384707"></a>

## UReplayNetConnection::GetReplayCurrentTime

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 57 · function

```
float UReplayNetConnection::GetReplayCurrentTime() const
```

AST · строки 57–57

```
57 Возвращает ReplayHelper.DemoCurrentTime
```

<a id="sym-1384708"></a>

## UReplayNetConnection::GetReplayTotalTime

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 58 · function

```
float UReplayNetConnection::GetReplayTotalTime() const
```

AST · строки 58–58

```
58 Возвращает ReplayHelper.DemoTotalTime
```

<a id="sym-1384709"></a>

## UReplayNetConnection::IsSavingCheckpoint

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 60 · prototype

```
bool UReplayNetConnection::IsSavingCheckpoint() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349052)

<a id="sym-1384710"></a>

## UReplayNetConnection::OnSeamlessTravelStart

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 62 · prototype

```
void UReplayNetConnection::OnSeamlessTravelStart(UWorld * CurrentWorld,const FString & LevelName)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349054)

<a id="sym-1384711"></a>

## UReplayNetConnection::SetAnalyticsProvider

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 64 · prototype

```
void UReplayNetConnection::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InProvider)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349056)

<a id="sym-1384712"></a>

## UReplayNetConnection::SetCheckpointSaveMaxMSPerFrame

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 66 · prototype

```
void UReplayNetConnection::SetCheckpointSaveMaxMSPerFrame(const float InCheckpointSaveMaxMSPerFrame)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349057)

<a id="sym-1384713"></a>

## UReplayNetConnection::RequestCheckpoint

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 68 · prototype

```
void UReplayNetConnection::RequestCheckpoint()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349059)

<a id="sym-1384714"></a>

## UReplayNetConnection::SetExternalDataForObject

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 70 · prototype

```
bool UReplayNetConnection::SetExternalDataForObject(UObject * OwningObject,const uint8 * Src,const int32 NumBits)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349060)

<a id="sym-1384715"></a>

## UReplayNetConnection::TrackSendForProfiler

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 73 · prototype

```
void UReplayNetConnection::TrackSendForProfiler(const void * Data,int32 NumBytes)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349040)

<a id="sym-1384716"></a>

## UReplayNetConnection::OnLevelRemovedFromWorld

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 82 · prototype

```
void UReplayNetConnection::OnLevelRemovedFromWorld(class ULevel * Level,class UWorld * World)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349046)

<a id="sym-1384717"></a>

## UReplayNetConnection::OnLevelAddedToWorld

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 83 · prototype

```
void UReplayNetConnection::OnLevelAddedToWorld(class ULevel * Level,class UWorld * World)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349047)

<a id="sym-1384718"></a>

## UReplayNetConnection::NetworkRemapPath

Source/Runtime/Engine/Public/ReplayNetConnection.h, строка 85 · prototype

```
FName UReplayNetConnection::NetworkRemapPath(FName InPackageName,bool bReading)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349044)

<a id="sym-1384719"></a>

## UE::ReplaySubsystem::ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 19 · prototype

```
UE::ReplaySubsystem::ENUM_CLASS_FLAGS(EStopReplayFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1384720"></a>

## UReplaySubsystem::Initialize

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 29 · prototype

```
void UReplaySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349061)

Комментарий исходника

```
UGameInstanceSubsystem
```

<a id="sym-1384721"></a>

## UReplaySubsystem::Deinitialize

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 30 · prototype

```
void UReplaySubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349062)

<a id="sym-1384722"></a>

## UReplaySubsystem::RecordReplay

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 40 · prototype

```
void UReplaySubsystem::RecordReplay(const FString & Name,const FString & FriendlyName,const TArray<FString> & AdditionalOptions,TSharedPtr<IAnalyticsProvider> AnalyticsProvider)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349066)

Комментарий исходника

```
Begin replay recording

@param Name Replay name (session name, file name, etc)
@param FriendlyName Description of replay, preferably human readable 
@param AdditionalOptions Additional options values, if any, such as a replay streamer override
@param AnalyticsProvider Any analytics provider interface in case the replay subsystem/streamer has events to report
```

<a id="sym-1384723"></a>

## UReplaySubsystem::PlayReplay

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 49 · prototype

```
bool UReplaySubsystem::PlayReplay(const FString & Name,UWorld * WorldOverride,const TArray<FString> & AdditionalOptions)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349067)

Комментарий исходника

```
Begin replay playback

@param Name Replay name (session name, file name, etc)
@param WorldOverride world overridef for playing back on specific UWorld
@param AdditionalOptions addition options values, if any, such as a replay streamer override
```

<a id="sym-1384724"></a>

## UReplaySubsystem::StopReplay

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 54 · prototype

```
void UReplaySubsystem::StopReplay()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349068)

Комментарий исходника

```
Stop replay recording/playback
```

<a id="sym-1384725"></a>

## UReplaySubsystem::GetActiveReplayName

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 62 · prototype

```
FString UReplaySubsystem::GetActiveReplayName() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349070)

Комментарий исходника

```
Get current recording/playing replay name

@return FString Name of relpay (session id, file name, etc)
```

<a id="sym-1384726"></a>

## UReplaySubsystem::GetReplayTotalTime

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 70 · prototype

```
float UReplaySubsystem::GetReplayTotalTime() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349071)

Комментарий исходника

```
Get current recording/playing total replay time

@return float total recording/playing time in seconds
```

<a id="sym-1384727"></a>

## UReplaySubsystem::GetReplayCurrentTime

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 78 · prototype

```
float UReplaySubsystem::GetReplayCurrentTime() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349072)

Комментарий исходника

```
Get current recording/playing replay time

@return float Current recording/playback time in seconds
```

<a id="sym-1384728"></a>

## UReplaySubsystem::AddUserToReplay

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 85 · prototype

```
void UReplaySubsystem::AddUserToReplay(const FString & UserString)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349073)

Комментарий исходника

```
Add a user to be associated with the replay (legacy)

@param UserString String representing user (platform specific id, user name, etc)
```

<a id="sym-1384729"></a>

## UReplaySubsystem::IsRecording

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 88 · prototype

```
bool UReplaySubsystem::IsRecording() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349074)

<a id="sym-1384730"></a>

## UReplaySubsystem::IsPlaying

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 91 · prototype

```
bool UReplaySubsystem::IsPlaying() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349075)

<a id="sym-1384731"></a>

## UReplaySubsystem::IsSavingCheckpoint

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 93 · prototype

```
bool UReplaySubsystem::IsSavingCheckpoint() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349078)

<a id="sym-1384732"></a>

## UReplaySubsystem::IsReplayDeferred

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 101 · prototype

```
bool UReplaySubsystem::IsReplayDeferred(const FString & ReplayName) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349079)

Комментарий исходника

```
If given replay playback was deferred and has not started playback yet, this will return true.

@param ReplayName Name of the replay file.
@return True if replay playback was deferred
```

<a id="sym-1384733"></a>

## UReplaySubsystem::AddEvent

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 110 · prototype

```
void UReplaySubsystem::AddEvent(const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349076)

Комментарий исходника

```
Add an event to the currently recording replay, associated with the current time

@param Group Event group identifier
@param Meta Metadata associated with the event
@param Data Buffer of bytes representing the event payload
```

<a id="sym-1384734"></a>

## UReplaySubsystem::AddOrUpdateEvent

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 120 · prototype

```
void UReplaySubsystem::AddOrUpdateEvent(const FString & EventName,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349077)

Комментарий исходника

```
Add or update an existing event in the recording replay, see AddEvent as well

@param EventName Unique event name identifier
@param Group Event group identifier
@param Meta Metadata associated with the event
@param Data Buffer of bytes representing the event payload
```

<a id="sym-1384735"></a>

## UReplaySubsystem::SetCheckpointSaveMaxMSPerFrame

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 127 · prototype

```
void UReplaySubsystem::SetCheckpointSaveMaxMSPerFrame(const float InCheckpointSaveMaxMSPerFrame)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349080)

Комментарий исходника

```
Set per frame limit spent recording checkpoint data

@param InCheckpointSaveMaxMSPerFrame Time in milliseconds
```

<a id="sym-1384736"></a>

## UReplaySubsystem::RequestCheckpoint

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 134 · prototype

```
void UReplaySubsystem::RequestCheckpoint()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349081)

Комментарий исходника

```
Request a checkpoint write, if currently recording.
```

<a id="sym-1384737"></a>

## UReplaySubsystem::SetExternalDataForObject

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 143 · prototype

```
void UReplaySubsystem::SetExternalDataForObject(UObject * OwningObject,const uint8 * Src,const int32 NumBits)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349082)

Комментарий исходника

```
Add external data associated with an object to the recording replay

@param OwningObject Recorded UObject to associate the data with
@param Src Pointer to the external data buffer
@param NumBits Number of bits to store from Src
```

<a id="sym-1384738"></a>

## UReplaySubsystem::StopExistingReplays

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 152 · prototype

```
void UReplaySubsystem::StopExistingReplays(UWorld * InWorld,UE::ReplaySubsystem::EStopReplayFlags Flags=UE::ReplaySubsystem::EStopReplayFlags::None)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349069)

<a id="sym-1384739"></a>

## UReplaySubsystem::OnSeamlessTravelStart

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 154 · prototype

```
void UReplaySubsystem::OnSeamlessTravelStart(UWorld * CurrentWorld,const FString & LevelName)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349064)

<a id="sym-1384740"></a>

## UReplaySubsystem::OnSeamlessLevelTransition

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 155 · prototype

```
void UReplaySubsystem::OnSeamlessLevelTransition(UWorld * CurrentWorld)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349065)

<a id="sym-1384741"></a>

## UReplaySubsystem::OnCopyWorldData

Source/Runtime/Engine/Public/ReplaySubsystem.h, строка 156 · prototype

```
void UReplaySubsystem::OnCopyWorldData(UWorld * CurrentWorld,UWorld * LoadedWorld)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349063)

<a id="sym-1384742"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/ReplayTypes.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDemo,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1384743"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/ReplayTypes.h, строка 38 · prototype

```
ENUM_CLASS_FLAGS(EReplayHeaderFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1384744"></a>

## LexToString

Source/Runtime/Engine/Public/ReplayTypes.h, строка 40 · prototype

```
const TCHAR * LexToString(EReplayHeaderFlags Flag)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 237](symbols-1318.md#sym-1317345)

<a id="sym-1384745"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/ReplayTypes.h, строка 48 · prototype

```
ENUM_CLASS_FLAGS(EWriteDemoFrameFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1384746"></a>

## FPlaybackPacket::CountBytes

Source/Runtime/Engine/Public/ReplayTypes.h, строка 57 · function

```
void FPlaybackPacket::CountBytes(FArchive & Ar) const
```

Передаёт управление Data.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Data.CountBytes(Ar)
```

<a id="sym-1384747"></a>

## FLevelNameAndTime::FLevelNameAndTime

Source/Runtime/Engine/Public/ReplayTypes.h, строка 68 · function

```
FLevelNameAndTime::FLevelNameAndTime()
```

AST · строки 68–70

```
69 Инициализирует — : LevelChangeTimeInMS(0)
70 Пустое тело функции.
```

<a id="sym-1384748"></a>

## FLevelNameAndTime::FLevelNameAndTime

Source/Runtime/Engine/Public/ReplayTypes.h, строка 72 · function

```
FLevelNameAndTime::FLevelNameAndTime(const FString & InLevelName,uint32 InLevelChangeTimeInMS)
```

AST · строки 72–75

```
73 Инициализирует — : LevelName(InLevelName) , LevelChangeTimeInMS(InLevelChangeTimeInMS)
75 Пустое тело функции.
```

<a id="sym-1384749"></a>

## operator <<

Source/Runtime/Engine/Public/ReplayTypes.h, строка 83 · function

```
FArchive & operator <<(FArchive & Ar,FLevelNameAndTime & LevelNameAndTime)
```

Границы Ctags · строки 83–88

```
85 Операция — Ar << LevelNameAndTime.LevelName
86 Операция — Ar << LevelNameAndTime.LevelChangeTimeInMS
87 Возвращает Ar
```

<a id="sym-1384750"></a>

## FLevelNameAndTime::CountBytes

Source/Runtime/Engine/Public/ReplayTypes.h, строка 90 · function

```
void FLevelNameAndTime::CountBytes(FArchive & Ar) const
```

Передаёт управление LevelName.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает LevelName.CountBytes(Ar)
```

<a id="sym-1384751"></a>

## FReplayCustomVersion::FReplayCustomVersion

Source/Runtime/Engine/Public/ReplayTypes.h, строка 161 · prototype

```
FReplayCustomVersion::FReplayCustomVersion()
```

Явное объявление · строки 161–161

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384752"></a>

## FNetworkDemoHeader::FNetworkDemoHeader

Source/Runtime/Engine/Public/ReplayTypes.h, строка 213 · prototype

```
FNetworkDemoHeader::FNetworkDemoHeader()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349084)

<a id="sym-1384753"></a>

## FNetworkDemoHeader::SetDefaultNetworkVersions

Source/Runtime/Engine/Public/ReplayTypes.h, строка 215 · prototype

```
void FNetworkDemoHeader::SetDefaultNetworkVersions()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349085)

<a id="sym-1384754"></a>

## FNetworkDemoHeader::FNetworkDemoHeader

Source/Runtime/Engine/Public/ReplayTypes.h, строка 218 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FNetworkDemoHeader::FNetworkDemoHeader(const FNetworkDemoHeader &)
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1384755"></a>

## FNetworkDemoHeader::operator =

Source/Runtime/Engine/Public/ReplayTypes.h, строка 219 · prototype

```
FNetworkDemoHeader & FNetworkDemoHeader::operator =(const FNetworkDemoHeader &)
```

Явное объявление · строки 219–219

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1384756"></a>

## FNetworkDemoHeader::FNetworkDemoHeader

Source/Runtime/Engine/Public/ReplayTypes.h, строка 220 · prototype

```
FNetworkDemoHeader::FNetworkDemoHeader(FNetworkDemoHeader &&)
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1384757"></a>

## FNetworkDemoHeader::operator =

Source/Runtime/Engine/Public/ReplayTypes.h, строка 221 · prototype

```
FNetworkDemoHeader & FNetworkDemoHeader::operator =(FNetworkDemoHeader &&)
```

Явное объявление · строки 221–221

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1384758"></a>

## FNetworkDemoHeader::CountBytes

Source/Runtime/Engine/Public/ReplayTypes.h, строка 226 · prototype

```
void FNetworkDemoHeader::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349087)

<a id="sym-1384759"></a>

## FNetworkDemoHeader::GetCustomVersion

Source/Runtime/Engine/Public/ReplayTypes.h, строка 228 · prototype

```
uint32 FNetworkDemoHeader::GetCustomVersion(const FGuid & VersionGuid) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349086)

<a id="sym-1384760"></a>

## FDeltaCheckpointData::CountBytes

Source/Runtime/Engine/Public/ReplayTypes.h, строка 246 · prototype

```
void FDeltaCheckpointData::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349083)

<a id="sym-1384761"></a>

## FQueuedDemoPacket::FQueuedDemoPacket

Source/Runtime/Engine/Public/ReplayTypes.h, строка 271 · function

```
FQueuedDemoPacket::FQueuedDemoPacket(uint8 * InData,int32 InSizeBytes,int32 InSizeBits)
```

AST · строки 271–279

```
272 Инициализирует — : Data() , SizeBits(InSizeBits) , Traits() , SeenLevelIndex(0)
277 Вызывает Data.AddUninitialized(InSizeBytes)
278 Вызывает FMemory::Memcpy(Data.GetData(), InData, InSizeBytes)
```

<a id="sym-1384762"></a>

## FQueuedDemoPacket::FQueuedDemoPacket

Source/Runtime/Engine/Public/ReplayTypes.h, строка 281 · function

```
FQueuedDemoPacket::FQueuedDemoPacket(uint8 * InData,int32 InSizeBits,FOutPacketTraits & InTraits)
```

AST · строки 281–291

```
282 Инициализирует — : Data() , SizeBits(InSizeBits) , Traits(InTraits) , SeenLevelIndex(0)
287 Объявляет — int32 SizeBytes = FMath::DivideAndRoundUp(InSizeBits, 8);
289 Вызывает Data.AddUninitialized(SizeBytes)
290 Вызывает FMemory::Memcpy(Data.GetData(), InData, SizeBytes)
```

<a id="sym-1384763"></a>

## FQueuedDemoPacket::CountBytes

Source/Runtime/Engine/Public/ReplayTypes.h, строка 293 · function

```
void FQueuedDemoPacket::CountBytes(FArchive & Ar) const
```

Передаёт управление Data.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает Data.CountBytes(Ar)
```

<a id="sym-1384764"></a>

## FInternetAddrDemo::FInternetAddrDemo

Source/Runtime/Engine/Public/ReplayTypes.h, строка 306 · function

```
FInternetAddrDemo::FInternetAddrDemo()
```

AST · строки 306–308

```
307 Пустое тело функции.
```

<a id="sym-1384765"></a>

## FInternetAddrDemo::GetRawIp

Source/Runtime/Engine/Public/ReplayTypes.h, строка 310 · function

```
TArray<uint8> FInternetAddrDemo::GetRawIp() const
```

AST · строки 310–313

```
312 Возвращает TArray<uint8>()
```

<a id="sym-1384766"></a>

## FInternetAddrDemo::SetRawIp

Source/Runtime/Engine/Public/ReplayTypes.h, строка 315 · function

```
void FInternetAddrDemo::SetRawIp(const TArray<uint8> & RawAddr)
```

AST · строки 315–317

```
316 Пустое тело функции.
```

<a id="sym-1384767"></a>

## FInternetAddrDemo::SetIp

Source/Runtime/Engine/Public/ReplayTypes.h, строка 319 · function

```
void FInternetAddrDemo::SetIp(uint32 InAddr)
```

AST · строки 319–321

```
320 Пустое тело функции.
```

<a id="sym-1384768"></a>

## FInternetAddrDemo::SetIp

Source/Runtime/Engine/Public/ReplayTypes.h, строка 324 · function

```
void FInternetAddrDemo::SetIp(const TCHAR * InAddr,bool & bIsValid)
```

AST · строки 324–326

```
325 Пустое тело функции.
```

<a id="sym-1384769"></a>

## FInternetAddrDemo::GetIp

Source/Runtime/Engine/Public/ReplayTypes.h, строка 328 · function

```
void FInternetAddrDemo::GetIp(uint32 & OutAddr) const
```

Выполняет присваивание OutAddr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 328–331

```
330 Записывает в OutAddr значение 0
```

<a id="sym-1384770"></a>

## FInternetAddrDemo::SetPort

Source/Runtime/Engine/Public/ReplayTypes.h, строка 333 · function

```
void FInternetAddrDemo::SetPort(int32 InPort)
```

AST · строки 333–335

```
334 Пустое тело функции.
```

<a id="sym-1384771"></a>

## FInternetAddrDemo::GetPort

Source/Runtime/Engine/Public/ReplayTypes.h, строка 338 · function

```
void FInternetAddrDemo::GetPort(int32 & OutPort) const
```

Выполняет присваивание OutPort из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 338–341

```
340 Записывает в OutPort значение 0
```

<a id="sym-1384772"></a>

## FInternetAddrDemo::GetPort

Source/Runtime/Engine/Public/ReplayTypes.h, строка 344 · function

```
int32 FInternetAddrDemo::GetPort() const
```

AST · строки 344–347

```
346 Возвращает 0
```

<a id="sym-1384773"></a>

## FInternetAddrDemo::SetAnyAddress

Source/Runtime/Engine/Public/ReplayTypes.h, строка 349 · function

```
void FInternetAddrDemo::SetAnyAddress()
```

AST · строки 349–351

```
350 Пустое тело функции.
```

<a id="sym-1384774"></a>

## FInternetAddrDemo::SetBroadcastAddress

Source/Runtime/Engine/Public/ReplayTypes.h, строка 353 · function

```
void FInternetAddrDemo::SetBroadcastAddress()
```

AST · строки 353–355

```
354 Пустое тело функции.
```

<a id="sym-1384775"></a>

## FInternetAddrDemo::SetLoopbackAddress

Source/Runtime/Engine/Public/ReplayTypes.h, строка 357 · function

```
void FInternetAddrDemo::SetLoopbackAddress()
```

AST · строки 357–359

```
358 Пустое тело функции.
```

<a id="sym-1384776"></a>

## FInternetAddrDemo::ToString

Source/Runtime/Engine/Public/ReplayTypes.h, строка 361 · function

```
FString FInternetAddrDemo::ToString(bool bAppendPort) const
```

Возвращает результат FString с аргументами "Demo Internet Address". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает FString("Demo Internet Address")
```

<a id="sym-1384777"></a>

## FInternetAddrDemo::operator ==

Source/Runtime/Engine/Public/ReplayTypes.h, строка 366 · function

```
bool FInternetAddrDemo::operator ==(const FInternetAddr & Other) const
```

AST · строки 366–369

```
368 Возвращает Other.ToString(true) == ToString(true)
```

<a id="sym-1384778"></a>

## FInternetAddrDemo::operator !=

Source/Runtime/Engine/Public/ReplayTypes.h, строка 371 · function

```
bool FInternetAddrDemo::operator !=(const FInternetAddrDemo & Other) const
```

AST · строки 371–374

```
373 Возвращает !(FInternetAddrDemo::operator==(Other))
```

<a id="sym-1384779"></a>

## FInternetAddrDemo::GetTypeHash

Source/Runtime/Engine/Public/ReplayTypes.h, строка 376 · function

```
uint32 FInternetAddrDemo::GetTypeHash() const
```

Возвращает результат GetConstTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает GetConstTypeHash()
```

<a id="sym-1384780"></a>

## FInternetAddrDemo::GetConstTypeHash

Source/Runtime/Engine/Public/ReplayTypes.h, строка 381 · function

```
uint32 FInternetAddrDemo::GetConstTypeHash() const
```

AST · строки 381–384

```
383 Возвращает GetTypeHashHelper(ToString(true))
```

<a id="sym-1384781"></a>

## GetTypeHash

Source/Runtime/Engine/Public/ReplayTypes.h, строка 386 · function

```
uint32 GetTypeHash(const FInternetAddrDemo & A)
```

Возвращает результат A.GetConstTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает A.GetConstTypeHash()
```

<a id="sym-1384782"></a>

## FInternetAddrDemo::IsValid

Source/Runtime/Engine/Public/ReplayTypes.h, строка 391 · function

```
bool FInternetAddrDemo::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 391–394

```
393 Возвращает true
```

<a id="sym-1384783"></a>

## FInternetAddrDemo::Clone

Source/Runtime/Engine/Public/ReplayTypes.h, строка 396 · function

```
TSharedRef<FInternetAddr> FInternetAddrDemo::Clone() const
```

Возвращает результат DemoInternetAddr.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает DemoInternetAddr.ToSharedRef()
```

<a id="sym-1384784"></a>

## FScopedForceUnicodeInArchive::FScopedForceUnicodeInArchive

Source/Runtime/Engine/Public/ReplayTypes.h, строка 407 · prototype

```
FScopedForceUnicodeInArchive::FScopedForceUnicodeInArchive()
```

Явное объявление · строки 407–407

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384785"></a>

## FScopedForceUnicodeInArchive::FScopedForceUnicodeInArchive

Source/Runtime/Engine/Public/ReplayTypes.h, строка 408 · prototype

```
FScopedForceUnicodeInArchive::FScopedForceUnicodeInArchive(FScopedForceUnicodeInArchive &&)
```

Явное объявление · строки 408–408

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384786"></a>

## FScopedForceUnicodeInArchive::FScopedForceUnicodeInArchive

Source/Runtime/Engine/Public/ReplayTypes.h, строка 409 · prototype

```
FScopedForceUnicodeInArchive::FScopedForceUnicodeInArchive(const FScopedForceUnicodeInArchive &)
```

Явное объявление · строки 409–409

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384787"></a>

## FScopedForceUnicodeInArchive::operator =

Source/Runtime/Engine/Public/ReplayTypes.h, строка 410 · prototype

```
FScopedForceUnicodeInArchive & FScopedForceUnicodeInArchive::operator =(const FScopedForceUnicodeInArchive &)
```

Явное объявление · строки 410–410

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1384788"></a>

## FScopedForceUnicodeInArchive::operator =

Source/Runtime/Engine/Public/ReplayTypes.h, строка 411 · prototype

```
FScopedForceUnicodeInArchive & FScopedForceUnicodeInArchive::operator =(FScopedForceUnicodeInArchive &&)
```

Явное объявление · строки 411–411

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1384789"></a>

## FScopedForceUnicodeInArchive::FScopedForceUnicodeInArchive

Source/Runtime/Engine/Public/ReplayTypes.h, строка 413 · function

```
FScopedForceUnicodeInArchive::FScopedForceUnicodeInArchive(FArchive & InArchive)
```

AST · строки 413–418

```
414 Инициализирует — : Archive(InArchive) , bWasUnicode(InArchive.IsForcingUnicode())
417 Вызывает EnableFastStringSerialization()
```

<a id="sym-1384790"></a>

## FScopedForceUnicodeInArchive::~FScopedForceUnicodeInArchive

Source/Runtime/Engine/Public/ReplayTypes.h, строка 420 · function

```
FScopedForceUnicodeInArchive::~FScopedForceUnicodeInArchive()
```

Передаёт управление RestoreStringSerialization без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает RestoreStringSerialization()
```

<a id="sym-1384791"></a>

## FScopedForceUnicodeInArchive::EnableFastStringSerialization

Source/Runtime/Engine/Public/ReplayTypes.h, строка 426 · function

```
void FScopedForceUnicodeInArchive::EnableFastStringSerialization()
```

AST · строки 426–432

```
428 Если (TIsCharEncodingCompatibleWith<WIDECHAR, TCHAR>::Value)
430   Вызывает Archive.SetForceUnicode(true)
```

<a id="sym-1384792"></a>

## FScopedForceUnicodeInArchive::RestoreStringSerialization

Source/Runtime/Engine/Public/ReplayTypes.h, строка 434 · function

```
void FScopedForceUnicodeInArchive::RestoreStringSerialization()
```

AST · строки 434–440

```
436 Если (TIsCharEncodingCompatibleWith<WIDECHAR, TCHAR>::Value)
438   Вызывает Archive.SetForceUnicode(bWasUnicode)
```

<a id="sym-1384793"></a>

## FScopedStoreArchiveOffset::FScopedStoreArchiveOffset

Source/Runtime/Engine/Public/ReplayTypes.h, строка 454 · prototype

```
FScopedStoreArchiveOffset::FScopedStoreArchiveOffset()
```

Явное объявление · строки 454–454

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384794"></a>

## FScopedStoreArchiveOffset::FScopedStoreArchiveOffset

Source/Runtime/Engine/Public/ReplayTypes.h, строка 455 · prototype

```
FScopedStoreArchiveOffset::FScopedStoreArchiveOffset(FScopedStoreArchiveOffset &&)
```

Явное объявление · строки 455–455

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384795"></a>

## FScopedStoreArchiveOffset::FScopedStoreArchiveOffset

Source/Runtime/Engine/Public/ReplayTypes.h, строка 456 · prototype

```
FScopedStoreArchiveOffset::FScopedStoreArchiveOffset(const FScopedStoreArchiveOffset &)
```

Явное объявление · строки 456–456

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1384796"></a>

## FScopedStoreArchiveOffset::operator =

Source/Runtime/Engine/Public/ReplayTypes.h, строка 457 · prototype

```
FScopedStoreArchiveOffset & FScopedStoreArchiveOffset::operator =(const FScopedStoreArchiveOffset &)
```

Явное объявление · строки 457–457

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1384797"></a>

## FScopedStoreArchiveOffset::operator =

Source/Runtime/Engine/Public/ReplayTypes.h, строка 458 · prototype

```
FScopedStoreArchiveOffset & FScopedStoreArchiveOffset::operator =(FScopedStoreArchiveOffset &&)
```

Явное объявление · строки 458–458

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1384798"></a>

## FScopedStoreArchiveOffset::FScopedStoreArchiveOffset

Source/Runtime/Engine/Public/ReplayTypes.h, строка 460 · function

```
FScopedStoreArchiveOffset::FScopedStoreArchiveOffset(FArchive & InAr)
```

AST · строки 460–467

```
460 Инициализирует — : Ar(InAr), StartPosition(Ar.Tell())
465 Объявляет — FArchivePos TempOffset = 0;
466 Операция — Ar << TempOffset
```

<a id="sym-1384799"></a>

## FScopedStoreArchiveOffset::~FScopedStoreArchiveOffset

Source/Runtime/Engine/Public/ReplayTypes.h, строка 469 · function

```
FScopedStoreArchiveOffset::~FScopedStoreArchiveOffset()
```

AST · строки 469–476

```
471 Объявляет — const FArchivePos CurrentPosition = Ar.Tell();
472 Объявляет — FArchivePos Offset = CurrentPosition - (StartPosition + sizeof(FArchivePos));
473 Вызывает Ar.Seek(StartPosition)
474 Операция — Ar << Offset
475 Вызывает Ar.Seek(CurrentPosition)
```

<a id="sym-1384800"></a>

## FReplayExternalData::FReplayExternalData

Source/Runtime/Engine/Public/ReplayTypes.h, строка 487 · function

```
FReplayExternalData::FReplayExternalData()
```

AST · строки 487–489

```
487 Инициализирует — : TimeSeconds(0.0f)
488 Пустое тело функции.
```

<a id="sym-1384801"></a>

## FReplayExternalData::FReplayExternalData

Source/Runtime/Engine/Public/ReplayTypes.h, строка 491 · function

```
FReplayExternalData::FReplayExternalData(FBitReader && InReader,const float InTimeSeconds)
```

AST · строки 491–495

```
492 Инициализирует — : Reader(MoveTemp(InReader)) , TimeSeconds(InTimeSeconds)
494 Пустое тело функции.
```

<a id="sym-1384802"></a>

## FReplayExternalData::CountBytes

Source/Runtime/Engine/Public/ReplayTypes.h, строка 500 · function

```
void FReplayExternalData::CountBytes(FArchive & Ar) const
```

Передаёт управление Reader.CountMemory с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает Reader.CountMemory(Ar)
```

<a id="sym-1384803"></a>

## FOverridableReplayVersionData::FOverridableReplayVersionData

Source/Runtime/Engine/Public/ReplayTypes.h, строка 526 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOverridableReplayVersionData::FOverridableReplayVersionData(FOverridableReplayVersionData &&)
```

Явное объявление · строки 526–526

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1384804"></a>

## FOverridableReplayVersionData::FOverridableReplayVersionData

Source/Runtime/Engine/Public/ReplayTypes.h, строка 527 · prototype

```
FOverridableReplayVersionData::FOverridableReplayVersionData(const FOverridableReplayVersionData &)
```

Явное объявление · строки 527–527

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1384805"></a>

## FOverridableReplayVersionData::operator =

Source/Runtime/Engine/Public/ReplayTypes.h, строка 528 · prototype

```
FOverridableReplayVersionData & FOverridableReplayVersionData::operator =(FOverridableReplayVersionData &&)
```

Явное объявление · строки 528–528

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1384806"></a>

## FOverridableReplayVersionData::operator =

Source/Runtime/Engine/Public/ReplayTypes.h, строка 529 · prototype

```
FOverridableReplayVersionData & FOverridableReplayVersionData::operator =(const FOverridableReplayVersionData &)
```

Явное объявление · строки 529–529

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1384807"></a>

## FOverridableReplayVersionData::FOverridableReplayVersionData

Source/Runtime/Engine/Public/ReplayTypes.h, строка 532 · function

```
FOverridableReplayVersionData::FOverridableReplayVersionData(const FNetworkDemoHeader & DemoHeader)
```

AST · строки 532–541

```
533 Инициализирует — : Version (DemoHeader.Version) , EngineNetworkProtocolVersion(DemoHeader.EngineNetworkProtocolVersion) , GameNetworkProtocolVersion (DemoHeader.GameNetworkProtocolVersion) , CustomVersions (DemoHeader.CustomVersions) , EngineVersion (DemoHeader.EngineVersion) , PackageVersionUE (DemoHeader.PackageVersionUE) , PackageVersionLicenseeUE (DemoHeader.PackageVersionLicenseeUE)
540 Пустое тело функции.
```

<a id="sym-1384808"></a>

## FOverridableReplayVersionData::ApplyVersionDataToDemoHeader

Source/Runtime/Engine/Public/ReplayTypes.h, строка 544 · function

```
void FOverridableReplayVersionData::ApplyVersionDataToDemoHeader(FNetworkDemoHeader & DemoHeader)
```

AST · строки 544–553

```
546 Записывает в DemoHeader.Version значение Version
547 Записывает в DemoHeader.EngineNetworkProtocolVersion значение EngineNetworkProtocolVersion
548 Записывает в DemoHeader.GameNetworkProtocolVersion значение GameNetworkProtocolVersion
549 Записывает в DemoHeader.CustomVersions значение CustomVersions
550 Записывает в DemoHeader.EngineVersion значение EngineVersion
551 Записывает в DemoHeader.PackageVersionUE значение PackageVersionUE
552 Записывает в DemoHeader.PackageVersionLicenseeUE значение PackageVersionLicenseeUE
```

<a id="sym-1384809"></a>

## FOverridableReplayVersionData::GetCustomVersion

Source/Runtime/Engine/Public/ReplayTypes.h, строка 556 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS uint32 FOverridableReplayVersionData::GetCustomVersion(const FGuid & VersionGuid) const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349089)

<a id="sym-1384810"></a>

## TResourcePool::TResourcePool

Source/Runtime/Engine/Public/ResourcePool.h, строка 20 · prototype

```
TResourcePool::TResourcePool()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1384811"></a>

## TResourcePool::TResourcePool

Source/Runtime/Engine/Public/ResourcePool.h, строка 25 · function

```
TResourcePool::TResourcePool(ResourcePoolPolicy InPolicy)
```

AST · строки 25–27

```
26 Инициализирует — : Policy(InPolicy)
27 Пустое тело функции.
```

<a id="sym-1384812"></a>

## TResourcePool::~TResourcePool

Source/Runtime/Engine/Public/ResourcePool.h, строка 30 · function

```
TResourcePool::~TResourcePool()
```

Передаёт управление DrainPool с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает DrainPool(true)
```

<a id="sym-1384813"></a>

## TResourcePool::PooledSizeForCreationArguments

Source/Runtime/Engine/Public/ResourcePool.h, строка 39 · function

```
uint32 TResourcePool::PooledSizeForCreationArguments(ResourceCreationArguments Args)
```

AST · строки 39–43

```
41 Объявляет — const uint32 BucketIndex = Policy.GetPoolBucketIndex(Args);
42 Возвращает Policy.GetPoolBucketSize(BucketIndex)
```

<a id="sym-1384814"></a>

## TResourcePool::CreatePooledResource

Source/Runtime/Engine/Public/ResourcePool.h, строка 49 · function

```
ResourceType TResourcePool::CreatePooledResource(FRHICommandListBase & RHICmdList,ResourceCreationArguments Args)
```

AST · строки 49–67

```
52 Объявляет — const uint32 BucketIndex = Policy.GetPoolBucketIndex(Args);
53 Объявляет — TArray<FPooledResource>& PoolBucket = ResourceBuckets[BucketIndex];
56 Объявляет — UE::TConditionalScopeLock Lock(CS, !bLocked);
58 Если (PoolBucket.Num() > 0)
61   Возвращает PoolBucket.Pop(EAllowShrinking::No).Resource
66 Возвращает Policy.CreateResource(RHICmdList, Args)
```

<a id="sym-1384815"></a>

## TResourcePool::ReleasePooledResource

Source/Runtime/Engine/Public/ResourcePool.h, строка 72 · function

```
void TResourcePool::ReleasePooledResource(ResourceType && Resource)
```

AST · строки 72–85

```
74 Объявляет — FPooledResource NewEntry;
75 Записывает в NewEntry.CreationArguments значение Policy.GetCreationArguments(Resource)
76 Записывает в NewEntry.Resource значение Forward<ResourceType&&>(Resource)
77 Записывает в NewEntry.FrameFreed значение GFrameNumberRenderThread
78 Записывает в NewEntry.BucketIndex значение Policy.GetPoolBucketIndex(NewEntry.CreationArguments)
81 Объявляет — const int32 SafeFrameIndex = GFrameNumberRenderThread % ResourcePoolPolicy::NumSafeFrames;
83 Объявляет — UE::TConditionalScopeLock Lock(CS, !bLocked);
84 Вызывает SafeResourceBuckets[SafeFrameIndex].Emplace(MoveTemp(NewEntry))
```

<a id="sym-1384816"></a>

## TResourcePool::DrainPool

Source/Runtime/Engine/Public/ResourcePool.h, строка 90 · function

```
void TResourcePool::DrainPool(bool bForceDrainAll)
```

AST · строки 90–166

```
92 Объявляет — uint32 NumToCleanThisFrame = ResourcePoolPolicy::NumToDrainPerFrame;
93 Объявляет — uint32 CullAfterFramesNum = ResourcePoolPolicy::CullAfterFramesNum;
95 Вызывает check(!bLocked)
96 Объявляет — UE::TScopeLock Lock(CS);
98 Если (!bForceDrainAll)
104   Объявляет — uint32 SafeFrameNumber = GFrameNumberRenderThread + 1;
106   Если (LastSafeFrameNumber == INDEX_NONE)
108     Записывает в LastSafeFrameNumber значение SafeFrameNumber
111   Объявляет — uint32 NumSafeFramesToDrain = FMath::Clamp<uint32>(SafeFrameNumber - LastSafeFrameNumber, 1, ResourcePoolPolicy::NumSafeFrames);
113   Цикл — for (uint32 Index = 0; Index < NumSafeFramesToDrain; ++Index)
116     Объявляет — const int32 SafeFrameIndex = (LastSafeFrameNumber + Index) % ResourcePoolPolicy::NumSafeFrames;
118     Перебор — for (FPooledResource& PoolEntry : SafeResourceBuckets[SafeFrameIndex])
120       Вызывает ResourceBuckets[PoolEntry.BucketIndex].Emplace(MoveTemp(PoolEntry))
122     Вызывает SafeResourceBuckets[SafeFrameIndex].Reset()
125   Записывает в LastSafeFrameNumber значение SafeFrameNumber
127 Иначе
129   Цикл — for (int32 FrameIndex = 0; FrameIndex < ResourcePoolPolicy::NumSafeFrames; FrameIndex++)
131     Перебор — for (FPooledResource& PoolEntry : SafeResourceBuckets[FrameIndex])
133       Вызывает ResourceBuckets[PoolEntry.BucketIndex].Emplace(MoveTemp(PoolEntry))
135     Вызывает SafeResourceBuckets[FrameIndex].Reset()
140 Цикл — for (int32 BucketIndex = 0; BucketIndex < ResourcePoolPolicy::NumPoolBuckets; BucketIndex++)
142   Цикл — for (int32 EntryIndex = ResourceBuckets[BucketIndex].Num() - 1; EntryIndex >= 0; EntryIndex--)
144     Объявляет — FPooledResource& PoolEntry = ResourceBuckets[BucketIndex][EntryIndex];
147     Если ((GFrameNumberRenderThread - PoolEntry.FrameFreed) > CullAfterFramesNum || bForceDrainAll)
149       Вызывает Policy.FreeResource(ResourceBuckets[BucketIndex][EntryIndex].Resource)
151       Вызывает ResourceBuckets[BucketIndex].RemoveAtSwap(EntryIndex, EAllowShrinking::No)
153       Операция — --NumToCleanThisFrame
154       Если (!bForceDrainAll && NumToCleanThisFrame == 0)
156         Выходит из ближайшего цикла или switch — break;
161   Если (!bForceDrainAll && NumToCleanThisFrame == 0)
163     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1384817"></a>

## TResourcePool::FLockScope::FLockScope

Source/Runtime/Engine/Public/ResourcePool.h, строка 172 · function

```
TResourcePool::FLockScope::FLockScope(TResourcePool & InPool)
```

AST · строки 172–178

```
173 Инициализирует — : Pool(InPool) , Lock(Pool.CS)
176 Вызывает check(!Pool.bLocked)
177 Записывает в Pool.bLocked значение true
```

<a id="sym-1384818"></a>

## TResourcePool::FLockScope::~FLockScope

Source/Runtime/Engine/Public/ResourcePool.h, строка 180 · function

```
TResourcePool::FLockScope::~FLockScope()
```

Выполняет присваивание Pool.bLocked из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в Pool.bLocked значение false
```

<a id="sym-1384819"></a>

## TRenderResourcePool::TRenderResourcePool

Source/Runtime/Engine/Public/ResourcePool.h, строка 223 · function

```
TRenderResourcePool::TRenderResourcePool()
```

AST · строки 223–226

```
223 Инициализирует — : FTickableObjectRenderThread(false)
225 Пустое тело функции.
```

<a id="sym-1384820"></a>

## TRenderResourcePool::TRenderResourcePool

Source/Runtime/Engine/Public/ResourcePool.h, строка 231 · function

```
TRenderResourcePool::TRenderResourcePool(ResourcePoolPolicy InPolicy)
```

AST · строки 231–235

```
231 Инициализирует — : TResourcePool<ResourceType, ResourcePoolPolicy, ResourceCreationArguments>(InPolicy), FTickableObjectRenderThread(false)
234 Пустое тело функции.
```

<a id="sym-1384821"></a>

## TRenderResourcePool::~TRenderResourcePool

Source/Runtime/Engine/Public/ResourcePool.h, строка 238 · prototype

```
TRenderResourcePool::~TRenderResourcePool()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1384822"></a>

## TRenderResourcePool::CreatePooledResource

Source/Runtime/Engine/Public/ResourcePool.h, строка 244 · function

```
ResourceType TRenderResourcePool::CreatePooledResource(FRHICommandListBase & RHICmdList,ResourceCreationArguments Args)
```

AST · строки 244–254

```
246 Если (IsInitialized())
248   Возвращает TResourcePool<ResourceType, ResourcePoolPolicy, ResourceCreationArguments>::CreatePooledResource(RHICmdList, Args)
250 Иначе
252   Возвращает ResourceType()
```

<a id="sym-1384823"></a>

## TRenderResourcePool::CreatePooledResource

Source/Runtime/Engine/Public/ResourcePool.h, строка 257 · function

```
ResourceType TRenderResourcePool::CreatePooledResource(ResourceCreationArguments Args)
```

AST · строки 257–267

```
259 Если (IsInitialized())
261   Возвращает TResourcePool<ResourceType, ResourcePoolPolicy, ResourceCreationArguments>::CreatePooledResource(FRHICommandListImmediate::Get(), Args)
263 Иначе
265   Возвращает ResourceType()
```

<a id="sym-1384824"></a>

## TRenderResourcePool::ReleasePooledResource

Source/Runtime/Engine/Public/ResourcePool.h, строка 272 · function

```
void TRenderResourcePool::ReleasePooledResource(ResourceType && Resource)
```

AST · строки 272–278

```
274 Если (IsInitialized())
276   Вызывает TResourcePool<ResourceType, ResourcePoolPolicy, ResourceCreationArguments>::ReleasePooledResource(Forward<ResourceType&&>(Resource))
```

<a id="sym-1384825"></a>

## TRenderResourcePool::Tick

Source/Runtime/Engine/Public/ResourcePool.h, строка 281 · function

```
void TRenderResourcePool::Tick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

AST · строки 281–286

```
283 Вызывает ensure(IsInRenderingThread())
285 Вызывает TResourcePool<ResourceType, ResourcePoolPolicy, ResourceCreationArguments>::DrainPool(false)
```

<a id="sym-1384826"></a>

## TRenderResourcePool::IsTickable

Source/Runtime/Engine/Public/ResourcePool.h, строка 288 · function

```
bool TRenderResourcePool::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 288–291

```
290 Возвращает true
```

<a id="sym-1384827"></a>

## TRenderResourcePool::NeedsRenderingResumedForRenderingThreadTick

Source/Runtime/Engine/Public/ResourcePool.h, строка 293 · function

```
bool TRenderResourcePool::NeedsRenderingResumedForRenderingThreadTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 293–296

```
295 Возвращает true
```

<a id="sym-1384828"></a>

## TRenderResourcePool::InitRHI

Source/Runtime/Engine/Public/ResourcePool.h, строка 299 · function

```
void TRenderResourcePool::InitRHI(FRHICommandListBase & RHICmdList)
```

Передаёт управление FTickableObjectRenderThread::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает FTickableObjectRenderThread::Register()
```

<a id="sym-1384829"></a>

## TRenderResourcePool::ReleaseRHI

Source/Runtime/Engine/Public/ResourcePool.h, строка 304 · function

```
void TRenderResourcePool::ReleaseRHI()
```

AST · строки 304–308

```
306 Вызывает FTickableObjectRenderThread::Unregister()
307 Вызывает TResourcePool<ResourceType, ResourcePoolPolicy, ResourceCreationArguments>::DrainPool(true)
```

<a id="sym-1384830"></a>

## ISaveGameSystem::PlatformHasNativeUI

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 34 · prototype

```
bool ISaveGameSystem::PlatformHasNativeUI()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384831"></a>

## ISaveGameSystem::DoesSaveSystemSupportMultipleUsers

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 37 · prototype

```
bool ISaveGameSystem::DoesSaveSystemSupportMultipleUsers()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384832"></a>

## ISaveGameSystem::DoesSaveGameExist

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 40 · prototype

```
bool ISaveGameSystem::DoesSaveGameExist(const TCHAR * Name,const int32 UserIndex)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384833"></a>

## ISaveGameSystem::DoesSaveGameExistWithResult

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 43 · prototype

```
ESaveExistsResult ISaveGameSystem::DoesSaveGameExistWithResult(const TCHAR * Name,const int32 UserIndex)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384834"></a>

## ISaveGameSystem::GetSaveGameNames

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 46 · function

```
bool ISaveGameSystem::GetSaveGameNames(TArray<FString> & FoundSaves,const int32 UserIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-1384835"></a>

## ISaveGameSystem::SaveGame

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 52 · prototype

```
bool ISaveGameSystem::SaveGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,const TArray<uint8> & Data)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384836"></a>

## ISaveGameSystem::LoadGame

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 55 · prototype

```
bool ISaveGameSystem::LoadGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,TArray<uint8> & Data)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384837"></a>

## ISaveGameSystem::DeleteGame

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 58 · prototype

```
bool ISaveGameSystem::DeleteGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384838"></a>

## ISaveGameSystem::DoesSaveGameExistAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 78 · prototype

```
void ISaveGameSystem::DoesSaveGameExistAsync(const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncExistsCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349168)

Комментарий исходника

```
Asyncronously checks if the named savegame exists. Default implementation runs blocking version on a background thread
```

<a id="sym-1384839"></a>

## ISaveGameSystem::SaveGameAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 81 · prototype

```
void ISaveGameSystem::SaveGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,TSharedRef<const TArray<uint8>> Data,FSaveGameAsyncOpCompleteCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349171)

Комментарий исходника

```
Saves the named savegame asyncronously. Default implementation runs blocking version on a background thread
```

<a id="sym-1384840"></a>

## ISaveGameSystem::LoadGameAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 84 · prototype

```
void ISaveGameSystem::LoadGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncLoadCompleteCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349174)

Комментарий исходника

```
Load the named savegame asyncronously. Default implementation runs blocking version on a background thread
```

<a id="sym-1384841"></a>

## ISaveGameSystem::LoadGameIfExistsAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 87 · prototype

```
void ISaveGameSystem::LoadGameIfExistsAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncLoadCompleteCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349177)

Комментарий исходника

```
Combines DoesSaveGameExistAsync and LoadGameAsync into one operation for simpler usage, treats all errors as the save game not existing
```

<a id="sym-1384842"></a>

## ISaveGameSystem::DeleteGameAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 90 · prototype

```
void ISaveGameSystem::DeleteGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncOpCompleteCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349180)

Комментарий исходника

```
Delete the named savegame asyncronously. Default implementation runs blocking version on a background thread
```

<a id="sym-1384843"></a>

## ISaveGameSystem::GetSaveGameNamesAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 93 · prototype

```
void ISaveGameSystem::GetSaveGameNamesAsync(FPlatformUserId PlatformUserId,FSaveGameAsyncGetNamesCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349183)

Комментарий исходника

```
Gets a list of all known saves if the platform supports it. Default implementatino runs blocking version on a background thread
```

<a id="sym-1384844"></a>

## ISaveGameSystem::InitAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 97 · prototype

```
void ISaveGameSystem::InitAsync(bool bAttemptToUseUI,FPlatformUserId PlatformUserId,FSaveGameAsyncInitCompleteCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349186)

Комментарий исходника

```
(Optional) initialise the save system for the given user. Useful if the platform may display UI on first use - this can be called as part of the user login flow, for example. 
If this is not used, any UI may be displayed on the first use of the other save api functions
```

<a id="sym-1384845"></a>

## ISaveGameSystem::OnAsyncComplete

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 105 · prototype

```
void ISaveGameSystem::OnAsyncComplete(TFunction<void ()> Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349188)

Комментарий исходника

```
helper function for calling back to the game thread when an async save operation has completed
```

<a id="sym-1384846"></a>

## FGenericSaveGameSystem::PlatformHasNativeUI

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 113 · function

```
bool FGenericSaveGameSystem::PlatformHasNativeUI()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–116

```
115 Возвращает false
```

<a id="sym-1384847"></a>

## FGenericSaveGameSystem::DoesSaveSystemSupportMultipleUsers

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 118 · function

```
bool FGenericSaveGameSystem::DoesSaveSystemSupportMultipleUsers()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–121

```
120 Возвращает false
```

<a id="sym-1384848"></a>

## FGenericSaveGameSystem::DoesSaveGameExistWithResult

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 123 · function

```
ESaveExistsResult FGenericSaveGameSystem::DoesSaveGameExistWithResult(const TCHAR * Name,const int32 UserIndex)
```

AST · строки 123–130

```
125 Если (IFileManager::Get().FileSize(*GetSaveGamePath(Name)) >= 0)
127   Возвращает ESaveExistsResult::OK
129 Возвращает ESaveExistsResult::DoesNotExist
```

<a id="sym-1384849"></a>

## FGenericSaveGameSystem::DoesSaveGameExist

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 132 · function

```
bool FGenericSaveGameSystem::DoesSaveGameExist(const TCHAR * Name,const int32 UserIndex)
```

AST · строки 132–135

```
134 Возвращает ESaveExistsResult::OK == DoesSaveGameExistWithResult(Name, UserIndex)
```

<a id="sym-1384850"></a>

## FGenericSaveGameSystem::GetSaveGameNames

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 137 · function

```
bool FGenericSaveGameSystem::GetSaveGameNames(TArray<FString> & FoundSaves,const int32 UserIndex)
```

AST · строки 137–149

```
139 Объявляет — TArray<FString> FoundFiles;
140 Объявляет — const FString SaveGameDirectory = FPaths::ProjectSavedDir() / TEXT("SaveGames/");
141 Вызывает IFileManager::Get().FindFiles(FoundFiles, *SaveGameDirectory, TEXT("*.sav"))
143 Перебор — for (FString& File : FoundFiles)
145   Вызывает FoundSaves.Add(FPaths::GetBaseFilename(File))
148 Возвращает true
```

<a id="sym-1384851"></a>

## FGenericSaveGameSystem::SaveGame

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 151 · function

```
bool FGenericSaveGameSystem::SaveGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,const TArray<uint8> & Data)
```

AST · строки 151–154

```
153 Возвращает FFileHelper::SaveArrayToFile(Data, *GetSaveGamePath(Name))
```

<a id="sym-1384852"></a>

## FGenericSaveGameSystem::LoadGame

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 156 · function

```
bool FGenericSaveGameSystem::LoadGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,TArray<uint8> & Data)
```

AST · строки 156–159

```
158 Возвращает FFileHelper::LoadFileToArray(Data, *GetSaveGamePath(Name))
```

<a id="sym-1384853"></a>

## FGenericSaveGameSystem::DeleteGame

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 161 · function

```
bool FGenericSaveGameSystem::DeleteGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex)
```

AST · строки 161–164

```
163 Возвращает IFileManager::Get().Delete(*GetSaveGamePath(Name), true, false, !bAttemptToUseUI)
```

<a id="sym-1384854"></a>

## FGenericSaveGameSystem::GetSaveGamePath

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 169 · function

```
FString FGenericSaveGameSystem::GetSaveGamePath(const TCHAR * Name)
```

AST · строки 169–172

```
171 Возвращает FString::Printf(TEXT("%sSaveGames/%s.sav"), *FPaths::ProjectSavedDir(), Name)
```

<a id="sym-1384855"></a>

## FBaseAsyncSaveGameSystem::DoesSaveGameExist

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 182 · function

```
bool FBaseAsyncSaveGameSystem::DoesSaveGameExist(const TCHAR * Name,const int32 UserIndex)
```

AST · строки 182–185

```
184 Возвращает ESaveExistsResult::OK == DoesSaveGameExistWithResult(Name, UserIndex)
```

<a id="sym-1384856"></a>

## FBaseAsyncSaveGameSystem::DoesSaveGameExistWithResult

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 188 · prototype

```
ESaveExistsResult FBaseAsyncSaveGameSystem::DoesSaveGameExistWithResult(const TCHAR * Name,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349190)

Комментарий исходника

```
syncronous save functions
```

<a id="sym-1384857"></a>

## FBaseAsyncSaveGameSystem::GetSaveGameNames

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 189 · prototype

```
bool FBaseAsyncSaveGameSystem::GetSaveGameNames(TArray<FString> & FoundSaves,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349194)

<a id="sym-1384858"></a>

## FBaseAsyncSaveGameSystem::SaveGame

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 190 · prototype

```
bool FBaseAsyncSaveGameSystem::SaveGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349191)

<a id="sym-1384859"></a>

## FBaseAsyncSaveGameSystem::LoadGame

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 191 · prototype

```
bool FBaseAsyncSaveGameSystem::LoadGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349192)

<a id="sym-1384860"></a>

## FBaseAsyncSaveGameSystem::DeleteGame

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 192 · prototype

```
bool FBaseAsyncSaveGameSystem::DeleteGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349193)

<a id="sym-1384861"></a>

## FBaseAsyncSaveGameSystem::DoesSaveGameExistAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 195 · prototype

```
void FBaseAsyncSaveGameSystem::DoesSaveGameExistAsync(const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncExistsCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349195)

Комментарий исходника

```
asyncronous save functions
```

<a id="sym-1384862"></a>

## FBaseAsyncSaveGameSystem::SaveGameAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 196 · prototype

```
void FBaseAsyncSaveGameSystem::SaveGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,TSharedRef<const TArray<uint8>> Data,FSaveGameAsyncOpCompleteCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349196)

<a id="sym-1384863"></a>

## FBaseAsyncSaveGameSystem::LoadGameAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 197 · prototype

```
void FBaseAsyncSaveGameSystem::LoadGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncLoadCompleteCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349197)

<a id="sym-1384864"></a>

## FBaseAsyncSaveGameSystem::LoadGameIfExistsAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 198 · prototype

```
void FBaseAsyncSaveGameSystem::LoadGameIfExistsAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncLoadCompleteCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349198)

<a id="sym-1384865"></a>

## FBaseAsyncSaveGameSystem::DeleteGameAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 199 · prototype

```
void FBaseAsyncSaveGameSystem::DeleteGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncOpCompleteCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349199)

<a id="sym-1384866"></a>

## FBaseAsyncSaveGameSystem::GetSaveGameNamesAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 200 · prototype

```
void FBaseAsyncSaveGameSystem::GetSaveGameNamesAsync(FPlatformUserId PlatformUserId,FSaveGameAsyncGetNamesCallback Callback)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349200)

<a id="sym-1384867"></a>

## FBaseAsyncSaveGameSystem::InternalDoesSaveGameExistAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 204 · prototype

```
UE::Tasks::FTask FBaseAsyncSaveGameSystem::InternalDoesSaveGameExistAsync(const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncExistsCallback Callback,TSharedPtr<ESaveExistsResult> OutResult=nullptr)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384868"></a>

## FBaseAsyncSaveGameSystem::InternalSaveGameAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 205 · prototype

```
UE::Tasks::FTask FBaseAsyncSaveGameSystem::InternalSaveGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,TSharedRef<const TArray<uint8>> Data,FSaveGameAsyncOpCompleteCallback Callback,TSharedPtr<bool> OutResult=nullptr)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384869"></a>

## FBaseAsyncSaveGameSystem::InternalLoadGameAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 206 · prototype

```
UE::Tasks::FTask FBaseAsyncSaveGameSystem::InternalLoadGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,TSharedRef<TArray<uint8>> Data,FSaveGameAsyncLoadCompleteCallback Callback,TSharedPtr<bool> OutResult=nullptr)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384870"></a>

## FBaseAsyncSaveGameSystem::InternalDeleteGameAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 207 · prototype

```
UE::Tasks::FTask FBaseAsyncSaveGameSystem::InternalDeleteGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncOpCompleteCallback Callback,TSharedPtr<bool> OutResult=nullptr)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384871"></a>

## FBaseAsyncSaveGameSystem::InternalGetSaveGameNamesAsync

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 208 · prototype

```
UE::Tasks::FTask FBaseAsyncSaveGameSystem::InternalGetSaveGameNamesAsync(FPlatformUserId PlatformUserId,TSharedRef<TArray<FString>> FoundSaves,FSaveGameAsyncGetNamesCallback Callback,TSharedPtr<bool> OutResult=nullptr)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384872"></a>

## FBaseAsyncSaveGameSystem::WaitForAsyncTask

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 211 · prototype

```
void FBaseAsyncSaveGameSystem::WaitForAsyncTask(UE::Tasks::FTask AsyncSaveTask)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349201)

Комментарий исходника

```
specializations can override this
```

<a id="sym-1384873"></a>

## ISaveGameSystemModule::GetSaveGameSystem

Source/Runtime/Engine/Public/SaveGameSystem.h, строка 222 · prototype

```
ISaveGameSystem * ISaveGameSystemModule::GetSaveGameSystem()
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384874"></a>

## Scalability::FQualityLevels::FQualityLevels

Source/Runtime/Engine/Public/Scalability.h, строка 48 · function

```
Scalability::FQualityLevels::FQualityLevels(bool bSetDefaults=true)
```

AST · строки 48–56

```
49 Инициализирует — : CPUBenchmarkResults(-1.0f) , GPUBenchmarkResults(-1.0f)
52 Если (bSetDefaults)
54   Вызывает SetDefaults()
```

<a id="sym-1384875"></a>

## Scalability::FQualityLevels::operator ==

Source/Runtime/Engine/Public/Scalability.h, строка 58 · function

```
bool Scalability::FQualityLevels::operator ==(const FQualityLevels & Other) const
```

AST · строки 58–72

```
60 Возвращает ResolutionQuality == Other.ResolutionQuality && ViewDistanceQuality == Other.ViewDistanceQuality && AntiAliasingQuality == Other.AntiAliasingQuality && ShadowQuality == Other.ShadowQuality && GlobalIlluminationQuality == Other.GlobalIlluminationQuality && ReflectionQuality == Other.ReflectionQuality && PostProcessQuality == Other.PostProcessQuality && TextureQuality == Other.TextureQuality && EffectsQuality == Other.EffectsQuality && FoliageQuality == Other.FoliageQuality && ShadingQuality == Other.ShadingQuality && LandscapeQuality == Other.LandscapeQuality
```

<a id="sym-1384876"></a>

## Scalability::FQualityLevels::operator !=

Source/Runtime/Engine/Public/Scalability.h, строка 74 · function

```
bool Scalability::FQualityLevels::operator !=(const FQualityLevels & Other) const
```

AST · строки 74–77

```
76 Возвращает !(*this == Other)
```

<a id="sym-1384877"></a>

## Scalability::FQualityLevels::GetHash

Source/Runtime/Engine/Public/Scalability.h, строка 80 · function

```
uint32 Scalability::FQualityLevels::GetHash() const
```

AST · строки 80–94

```
82 Возвращает FCrc::TypeCrc32<float>(ResolutionQuality) ^ FCrc::TypeCrc32<int32>(ViewDistanceQuality) ^ FCrc::TypeCrc32<int32>(AntiAliasingQuality) ^ FCrc::TypeCrc32<int32>(ShadowQuality) ^ FCrc::TypeCrc32<int32>(GlobalIlluminationQuality) ^ FCrc::TypeCrc32<int32>(ReflectionQuality) ^ FCrc::TypeCrc32<int32>(PostProcessQuality) ^ FCrc::TypeCrc32<int32>(TextureQuality) ^ FCrc::TypeCrc32<int32>(EffectsQuality) ^ FCrc::TypeCrc32<int32>(FoliageQuality) ^ FCrc::TypeCrc32<int32>(ShadingQuality) ^ FCrc::TypeCrc32<int32>(LandscapeQuality)
```

<a id="sym-1384878"></a>

## Scalability::FQualityLevels::SetFromSingleQualityLevel

Source/Runtime/Engine/Public/Scalability.h, строка 98 · prototype

```
void Scalability::FQualityLevels::SetFromSingleQualityLevel(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349247)

Комментарий исходника

```
Sets all other settings based on an overall value
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384879"></a>

## Scalability::FQualityLevels::SetFromSingleQualityLevelRelativeToMax

Source/Runtime/Engine/Public/Scalability.h, строка 102 · prototype

```
void Scalability::FQualityLevels::SetFromSingleQualityLevelRelativeToMax(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349248)

Комментарий исходника

```
Sets all other settings based on an overall value, but relative to the maximum.
@param Value 0: maximum level, 1: maximumlevel -1, etc
```

<a id="sym-1384880"></a>

## Scalability::FQualityLevels::GetSingleQualityLevel

Source/Runtime/Engine/Public/Scalability.h, строка 106 · prototype

```
int32 Scalability::FQualityLevels::GetSingleQualityLevel() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349249)

Комментарий исходника

```
Returns the overall value if all settings are set to the same thing
@param Value -1:custom, 0:low, 1:medium, 2:high, 3:epic, 4:cinematic
```

<a id="sym-1384881"></a>

## Scalability::FQualityLevels::GetMinQualityLevel

Source/Runtime/Engine/Public/Scalability.h, строка 110 · prototype

```
int32 Scalability::FQualityLevels::GetMinQualityLevel() const
```

[Разбор связанной реализации](symbols-1350.md#sym-1349250)

Комментарий исходника

```
Returns the minimum set quality level from all settings
@param Value -1:custom, 0:low, 1:medium, 2:high, 3:epic, 4:cinematic
```

<a id="sym-1384882"></a>

## Scalability::FQualityLevels::SetViewDistanceQuality

Source/Runtime/Engine/Public/Scalability.h, строка 114 · prototype

```
void Scalability::FQualityLevels::SetViewDistanceQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349251)

Комментарий исходника

```
Sets view distance quality
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384883"></a>

## Scalability::FQualityLevels::SetAntiAliasingQuality

Source/Runtime/Engine/Public/Scalability.h, строка 118 · prototype

```
void Scalability::FQualityLevels::SetAntiAliasingQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349252)

Комментарий исходника

```
Sets anti-aliasing quality
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384884"></a>

## Scalability::FQualityLevels::SetShadowQuality

Source/Runtime/Engine/Public/Scalability.h, строка 122 · prototype

```
void Scalability::FQualityLevels::SetShadowQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349253)

Комментарий исходника

```
Sets shadow quality
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384885"></a>

## Scalability::FQualityLevels::SetGlobalIlluminationQuality

Source/Runtime/Engine/Public/Scalability.h, строка 126 · prototype

```
void Scalability::FQualityLevels::SetGlobalIlluminationQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349254)

Комментарий исходника

```
Sets shadow quality
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384886"></a>

## Scalability::FQualityLevels::SetReflectionQuality

Source/Runtime/Engine/Public/Scalability.h, строка 130 · prototype

```
void Scalability::FQualityLevels::SetReflectionQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349255)

Комментарий исходника

```
Sets shadow quality
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384887"></a>

## Scalability::FQualityLevels::SetPostProcessQuality

Source/Runtime/Engine/Public/Scalability.h, строка 134 · prototype

```
void Scalability::FQualityLevels::SetPostProcessQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349256)

Комментарий исходника

```
Sets the post-processing quality
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384888"></a>

## Scalability::FQualityLevels::SetTextureQuality

Source/Runtime/Engine/Public/Scalability.h, строка 138 · prototype

```
void Scalability::FQualityLevels::SetTextureQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349257)

Комментарий исходника

```
Sets the texture quality
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384889"></a>

## Scalability::FQualityLevels::SetEffectsQuality

Source/Runtime/Engine/Public/Scalability.h, строка 142 · prototype

```
void Scalability::FQualityLevels::SetEffectsQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349258)

Комментарий исходника

```
Sets the visual effects quality
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384890"></a>

## Scalability::FQualityLevels::SetFoliageQuality

Source/Runtime/Engine/Public/Scalability.h, строка 146 · prototype

```
void Scalability::FQualityLevels::SetFoliageQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349259)

Комментарий исходника

```
Sets the foliage quality
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384891"></a>

## Scalability::FQualityLevels::SetShadingQuality

Source/Runtime/Engine/Public/Scalability.h, строка 150 · prototype

```
void Scalability::FQualityLevels::SetShadingQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349260)

Комментарий исходника

```
Sets the shading quality
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384892"></a>

## Scalability::FQualityLevels::SetLandscapeQuality

Source/Runtime/Engine/Public/Scalability.h, строка 154 · prototype

```
void Scalability::FQualityLevels::SetLandscapeQuality(int32 Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349261)

Комментарий исходника

```
Sets the landscape quality
@param Value 0:low, 1:medium, 2:high, 3:epic, 4:cinematic (gets clamped if needed)
```

<a id="sym-1384893"></a>

## Scalability::FQualityLevels::SetBenchmarkFallback

Source/Runtime/Engine/Public/Scalability.h, строка 156 · prototype

```
void Scalability::FQualityLevels::SetBenchmarkFallback()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349245)

<a id="sym-1384894"></a>

## Scalability::FQualityLevels::SetDefaults

Source/Runtime/Engine/Public/Scalability.h, строка 158 · prototype

```
void Scalability::FQualityLevels::SetDefaults()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349246)

<a id="sym-1384895"></a>

## Scalability::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Scalability.h, строка 161 · prototype

```
Scalability::DECLARE_MULTICAST_DELEGATE_OneParam(FOnScalabilitySettingsChanged,const Scalability::FQualityLevels &)
```

Явное объявление · строки 161–161

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScalabilitySettingsChanged,const Scalability::FQualityLevels &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1384896"></a>

## Scalability::GetResolutionPresets

Source/Runtime/Engine/Public/Scalability.h, строка 172 · prototype

```
TArray<FResolutionPreset> Scalability::GetResolutionPresets()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349233)

<a id="sym-1384897"></a>

## Scalability::SetQualityLevels

Source/Runtime/Engine/Public/Scalability.h, строка 175 · prototype

```
void Scalability::SetQualityLevels(const FQualityLevels & QualityLevels,bool bForce=false)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349240)

Комментарий исходника

```
This is the only suggested way to set the current state - don't set CVars directly *
```

<a id="sym-1384898"></a>

## Scalability::ApplyCachedQualityLevels

Source/Runtime/Engine/Public/Scalability.h, строка 178 · prototype

```
void Scalability::ApplyCachedQualityLevels()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349213)

<a id="sym-1384899"></a>

## Scalability::GetDefaultQualityLevels

Source/Runtime/Engine/Public/Scalability.h, строка 180 · prototype

```
FQualityLevels Scalability::GetDefaultQualityLevels()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349214)

Комментарий исходника

```
Gets the default quality level from the Device Profile or system defaults
```

<a id="sym-1384900"></a>

## Scalability::ResetQualityLevelsToDefault

Source/Runtime/Engine/Public/Scalability.h, строка 182 · prototype

```
void Scalability::ResetQualityLevelsToDefault()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349215)

Комментарий исходника

```
Resets the Quality Levels to the Device Profile or system defaults
```

<a id="sym-1384901"></a>

## Scalability::GetQualityLevels

Source/Runtime/Engine/Public/Scalability.h, строка 186 · prototype

```
FQualityLevels Scalability::GetQualityLevels()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349241)

Комментарий исходника

```
This is the only suggested way to get the current state - don't get CVars directly
```

<a id="sym-1384902"></a>

## Scalability::ToggleTemporaryQualityLevels

Source/Runtime/Engine/Public/Scalability.h, строка 190 · prototype

```
void Scalability::ToggleTemporaryQualityLevels(bool bEnable,const FQualityLevels & QualityLevelsOverride=FQualityLevels ())
```

[Разбор связанной реализации](symbols-1350.md#sym-1349242)

Комментарий исходника

```
Applies quality levels for temporary status which will NOT be saved to user settings e.g. mobile device low-power mode.
Originally active settings are backed-up or restored on toggle.
```

<a id="sym-1384903"></a>

## Scalability::IsTemporaryQualityLevelActive

Source/Runtime/Engine/Public/Scalability.h, строка 193 · prototype

```
bool Scalability::IsTemporaryQualityLevelActive()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349243)

Комментарий исходника

```
Are active scalability settings a temporary override.
```

<a id="sym-1384904"></a>

## Scalability::GetEffectsQualityDirect

Source/Runtime/Engine/Public/Scalability.h, строка 199 · prototype

```
int32 Scalability::GetEffectsQualityDirect(bool bGameThread)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349244)

Комментарий исходника

```
Gets the effects quality directly for the passed thread.

@param bGameThread	If true, the game thread value for the CVar is returned, otherwise the render thread value is returned. Useful when accessing the CVar from a game task.
```

<a id="sym-1384905"></a>

## Scalability::InitScalabilitySystem

Source/Runtime/Engine/Public/Scalability.h, строка 202 · prototype

```
void Scalability::InitScalabilitySystem()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349231)

<a id="sym-1384906"></a>

## Scalability::LoadState

Source/Runtime/Engine/Public/Scalability.h, строка 205 · prototype

```
void Scalability::LoadState(const FString & IniName)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349262)

Комментарий исходника

```
@param IniName e.g. GEditorPerProjectIni or GGameUserSettingsIni
```

<a id="sym-1384907"></a>

## Scalability::LoadState

Source/Runtime/Engine/Public/Scalability.h, строка 211 · prototype

```
void Scalability::LoadState(const FString & IniName,const TCHAR * Section)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349263)

Комментарий исходника

```
@param IniName e.g. GEditorPerProjectIni or GGameUserSettingsIni
@param Section the section to load from
```

<a id="sym-1384908"></a>

## Scalability::SaveState

Source/Runtime/Engine/Public/Scalability.h, строка 214 · prototype

```
void Scalability::SaveState(const FString & IniName)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349264)

Комментарий исходника

```
@param IniName e.g. GEditorPerProjectIni or GGameUserSettingsIni
```

<a id="sym-1384909"></a>

## Scalability::SaveState

Source/Runtime/Engine/Public/Scalability.h, строка 220 · prototype

```
void Scalability::SaveState(const FString & IniName,const TCHAR * Section)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349265)

Комментарий исходника

```
@param IniName e.g. GEditorPerProjectIni or GGameUserSettingsIni 
@param Section the section to save into
```

<a id="sym-1384910"></a>

## Scalability::RecordQualityLevelsAnalytics

Source/Runtime/Engine/Public/Scalability.h, строка 227 · prototype

```
void Scalability::RecordQualityLevelsAnalytics(bool bAutoApplied)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349266)

Комментарий исходника

```
Sends an analytic event with all quality level data

@param bAutoApplied	Whether or not the quality levels were auto-applied (true) or applied by the user (false).
```

<a id="sym-1384911"></a>

## Scalability::ComputeQualityLevelsFromPerfIndex

Source/Runtime/Engine/Public/Scalability.h, строка 230 · prototype

```
FQualityLevels Scalability::ComputeQualityLevelsFromPerfIndex(float CPUPerfIndex,float GPUPerfIndex)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349235)

Комментарий исходника

```
Compute scalability quality levels from existing CPU and GPU perf indices *
```

<a id="sym-1384912"></a>

## Scalability::BenchmarkQualityLevels

Source/Runtime/Engine/Public/Scalability.h, строка 233 · prototype

```
FQualityLevels Scalability::BenchmarkQualityLevels(uint32 WorkScale=10,float CPUMultiplier=1.0f,float GPUMultiplier=1.0f)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349236)

Комментарий исходника

```
Run synthbenchmark and configure scalability based on results *
```

<a id="sym-1384913"></a>

## Scalability::ProcessCommand

Source/Runtime/Engine/Public/Scalability.h, строка 236 · prototype

```
void Scalability::ProcessCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349238)

Комментарий исходника

```
Process a console command line *
```

<a id="sym-1384914"></a>

## Scalability::GetQualityLevelCounts

Source/Runtime/Engine/Public/Scalability.h, строка 239 · prototype

```
FQualityLevels Scalability::GetQualityLevelCounts()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349267)

Комментарий исходника

```
Returns the number of steps for each quality level
```

<a id="sym-1384915"></a>

## Scalability::GetResolutionScreenPercentage

Source/Runtime/Engine/Public/Scalability.h, строка 248 · prototype

```
float Scalability::GetResolutionScreenPercentage()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349216)

<a id="sym-1384916"></a>

## Scalability::GetScalabilityNameFromQualityLevel

Source/Runtime/Engine/Public/Scalability.h, строка 251 · prototype

```
FText Scalability::GetScalabilityNameFromQualityLevel(int32 QualityLevel)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349217)

Комментарий исходника

```
Returns a human readable name for a scalability quality level
```

<a id="sym-1384917"></a>

## Scalability::ChangeScalabilityPreviewPlatform

Source/Runtime/Engine/Public/Scalability.h, строка 255 · prototype

```
void Scalability::ChangeScalabilityPreviewPlatform(FName NewPlatformScalabilityName,const EShaderPlatform & ShaderPlatform)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349211)

Комментарий исходника

```
Set an Editor preview scalability platform
```

<a id="sym-1384918"></a>

## Scalability::GetQualityLevelText

Source/Runtime/Engine/Public/Scalability.h, строка 258 · prototype

```
FText Scalability::GetQualityLevelText(int32 Value,int32 NumLevels)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349269)

<a id="sym-1384919"></a>

## Scalability::GetScalabilitySectionString

Source/Runtime/Engine/Public/Scalability.h, строка 260 · prototype

```
FString Scalability::GetScalabilitySectionString(const TCHAR * InGroupName,int32 InQualityLevel,int32 InNumLevels)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349207)

<a id="sym-1384920"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/SceneInterface.h, строка 101 · prototype

```
ENUM_CLASS_FLAGS(EUpdateAllPrimitiveSceneInfosAsyncOps)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1384921"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/SceneInterface.h, строка 113 · prototype

```
ENUM_CLASS_FLAGS(EPrimitiveDirtyRayTracingState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1384922"></a>

## FSceneInterface::FSceneInterface

Source/Runtime/Engine/Public/SceneInterface.h, строка 122 · prototype

```
FSceneInterface::FSceneInterface(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349291)

<a id="sym-1384923"></a>

## FSceneInterface::AddPrimitive

Source/Runtime/Engine/Public/SceneInterface.h, строка 131 · prototype

```
void FSceneInterface::AddPrimitive(UPrimitiveComponent * Primitive)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384924"></a>

## FSceneInterface::RemovePrimitive

Source/Runtime/Engine/Public/SceneInterface.h, строка 137 · prototype

```
void FSceneInterface::RemovePrimitive(UPrimitiveComponent * Primitive)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384925"></a>

## FSceneInterface::ReleasePrimitive

Source/Runtime/Engine/Public/SceneInterface.h, строка 139 · prototype

```
void FSceneInterface::ReleasePrimitive(UPrimitiveComponent * Primitive)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384926"></a>

## FSceneInterface::BatchAddPrimitives

Source/Runtime/Engine/Public/SceneInterface.h, строка 142 · prototype

```
void FSceneInterface::BatchAddPrimitives(TArrayView<UPrimitiveComponent * > InPrimitives)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384927"></a>

## FSceneInterface::BatchRemovePrimitives

Source/Runtime/Engine/Public/SceneInterface.h, строка 143 · prototype

```
void FSceneInterface::BatchRemovePrimitives(TArrayView<UPrimitiveComponent * > InPrimitives)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384928"></a>

## FSceneInterface::BatchReleasePrimitives

Source/Runtime/Engine/Public/SceneInterface.h, строка 144 · prototype

```
void FSceneInterface::BatchReleasePrimitives(TArrayView<UPrimitiveComponent * > InPrimitives)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384929"></a>

## FSceneInterface::UpdateAllPrimitiveSceneInfos

Source/Runtime/Engine/Public/SceneInterface.h, строка 149 · prototype

```
void FSceneInterface::UpdateAllPrimitiveSceneInfos(FRDGBuilder & GraphBuilder,EUpdateAllPrimitiveSceneInfosAsyncOps AsyncOps=EUpdateAllPrimitiveSceneInfosAsyncOps::None)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384930"></a>

## FSceneInterface::UpdateAllPrimitiveSceneInfos

Source/Runtime/Engine/Public/SceneInterface.h, строка 150 · prototype

```
void FSceneInterface::UpdateAllPrimitiveSceneInfos(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349292)

<a id="sym-1384931"></a>

## FSceneInterface::UpdatePrimitiveTransform

Source/Runtime/Engine/Public/SceneInterface.h, строка 157 · prototype

```
void FSceneInterface::UpdatePrimitiveTransform(UPrimitiveComponent * Primitive)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384932"></a>

## FSceneInterface::UpdatePrimitiveOcclusionBoundsSlack

Source/Runtime/Engine/Public/SceneInterface.h, строка 158 · prototype

```
void FSceneInterface::UpdatePrimitiveOcclusionBoundsSlack(UPrimitiveComponent * Primitive,float NewSlack)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384933"></a>

## FSceneInterface::UpdatePrimitiveDrawDistance

Source/Runtime/Engine/Public/SceneInterface.h, строка 159 · prototype

```
void FSceneInterface::UpdatePrimitiveDrawDistance(UPrimitiveComponent * Primitive,float MinDrawDistance,float MaxDrawDistance,float VirtualTextureMaxDrawDistance)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384934"></a>

## FSceneInterface::UpdateInstanceCullDistance

Source/Runtime/Engine/Public/SceneInterface.h, строка 160 · prototype

```
void FSceneInterface::UpdateInstanceCullDistance(UPrimitiveComponent * Primitive,float StartCullDistance,float EndCullDistance)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384935"></a>

## FSceneInterface::UpdatePrimitiveAttachment

Source/Runtime/Engine/Public/SceneInterface.h, строка 162 · prototype

```
void FSceneInterface::UpdatePrimitiveAttachment(UPrimitiveComponent * Primitive)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384936"></a>

## FSceneInterface::UpdatePrimitiveInstances

Source/Runtime/Engine/Public/SceneInterface.h, строка 169 · prototype

```
void FSceneInterface::UpdatePrimitiveInstances(UPrimitiveComponent * Primitive)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384937"></a>

## FSceneInterface::UpdateCustomPrimitiveData

Source/Runtime/Engine/Public/SceneInterface.h, строка 176 · prototype

```
void FSceneInterface::UpdateCustomPrimitiveData(UPrimitiveComponent * Primitive)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384938"></a>

## FSceneInterface::UpdatePrimitiveDistanceFieldSceneData_GameThread

Source/Runtime/Engine/Public/SceneInterface.h, строка 180 · function

```
void FSceneInterface::UpdatePrimitiveDistanceFieldSceneData_GameThread(UPrimitiveComponent * Primitive)
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1384939"></a>

## FSceneInterface::GetPrimitiveSceneInfo

Source/Runtime/Engine/Public/SceneInterface.h, строка 183 · prototype

```
FPrimitiveSceneInfo * FSceneInterface::GetPrimitiveSceneInfo(int32 PrimitiveIndex) const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384940"></a>

## FSceneInterface::GetPrimitiveSceneInfo

Source/Runtime/Engine/Public/SceneInterface.h, строка 186 · prototype

```
FPrimitiveSceneInfo * FSceneInterface::GetPrimitiveSceneInfo(FPrimitiveComponentId PrimitiveId) const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384941"></a>

## FSceneInterface::GetPrimitiveSceneInfo

Source/Runtime/Engine/Public/SceneInterface.h, строка 187 · prototype

```
FPrimitiveSceneInfo * FSceneInterface::GetPrimitiveSceneInfo(const FPersistentPrimitiveIndex & PersistentPrimitiveIndex) const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384942"></a>

## FSceneInterface::GetPreviousLocalToWorld

Source/Runtime/Engine/Public/SceneInterface.h, строка 190 · function

```
bool FSceneInterface::GetPreviousLocalToWorld(const FPrimitiveSceneInfo * PrimitiveSceneInfo,FMatrix & OutPreviousLocalToWorld) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 190–190

```
190 Возвращает false
```

<a id="sym-1384943"></a>

## FSceneInterface::AddLight

Source/Runtime/Engine/Public/SceneInterface.h, строка 196 · prototype

```
void FSceneInterface::AddLight(ULightComponent * Light)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384944"></a>

## FSceneInterface::RemoveLight

Source/Runtime/Engine/Public/SceneInterface.h, строка 203 · prototype

```
void FSceneInterface::RemoveLight(ULightComponent * Light)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384945"></a>

## FSceneInterface::AddInvisibleLight

Source/Runtime/Engine/Public/SceneInterface.h, строка 210 · prototype

```
void FSceneInterface::AddInvisibleLight(ULightComponent * Light)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384946"></a>

## FSceneInterface::BatchAddLights

Source/Runtime/Engine/Public/SceneInterface.h, строка 217 · prototype

```
void FSceneInterface::BatchAddLights(TArrayView<FLightSceneDesc> InLights)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384947"></a>

## FSceneInterface::BatchRemoveLights

Source/Runtime/Engine/Public/SceneInterface.h, строка 224 · prototype

```
void FSceneInterface::BatchRemoveLights(TArrayView<FLightSceneDesc> InLights)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384948"></a>

## FSceneInterface::BatchAddInvisibleLights

Source/Runtime/Engine/Public/SceneInterface.h, строка 231 · prototype

```
void FSceneInterface::BatchAddInvisibleLights(TArrayView<FLightSceneDesc> InLights)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384949"></a>

## FSceneInterface::SetSkyLight

Source/Runtime/Engine/Public/SceneInterface.h, строка 233 · prototype

```
void FSceneInterface::SetSkyLight(FSkyLightSceneProxy * Light)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384950"></a>

## FSceneInterface::DisableSkyLight

Source/Runtime/Engine/Public/SceneInterface.h, строка 234 · prototype

```
void FSceneInterface::DisableSkyLight(FSkyLightSceneProxy * Light)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384951"></a>

## FSceneInterface::HasSkyLightRequiringLightingBuild

Source/Runtime/Engine/Public/SceneInterface.h, строка 236 · prototype

```
bool FSceneInterface::HasSkyLightRequiringLightingBuild() const
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384952"></a>

## FSceneInterface::HasAtmosphereLightRequiringLightingBuild

Source/Runtime/Engine/Public/SceneInterface.h, строка 237 · prototype

```
bool FSceneInterface::HasAtmosphereLightRequiringLightingBuild() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384953"></a>

## FSceneInterface::AddDecal

Source/Runtime/Engine/Public/SceneInterface.h, строка 244 · prototype

```
void FSceneInterface::AddDecal(UDecalComponent * Component)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384954"></a>

## FSceneInterface::RemoveDecal

Source/Runtime/Engine/Public/SceneInterface.h, строка 250 · prototype

```
void FSceneInterface::RemoveDecal(UDecalComponent * Component)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384955"></a>

## FSceneInterface::UpdateDecalTransform

Source/Runtime/Engine/Public/SceneInterface.h, строка 256 · prototype

```
void FSceneInterface::UpdateDecalTransform(UDecalComponent * Component)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384956"></a>

## FSceneInterface::UpdateDecalFadeOutTime

Source/Runtime/Engine/Public/SceneInterface.h, строка 257 · prototype

```
void FSceneInterface::UpdateDecalFadeOutTime(UDecalComponent * Component)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384957"></a>

## FSceneInterface::UpdateDecalFadeInTime

Source/Runtime/Engine/Public/SceneInterface.h, строка 258 · prototype

```
void FSceneInterface::UpdateDecalFadeInTime(UDecalComponent * Component)
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384958"></a>

## FSceneInterface::BatchUpdateDecals

Source/Runtime/Engine/Public/SceneInterface.h, строка 259 · prototype

```
void FSceneInterface::BatchUpdateDecals(TArray<FDeferredDecalUpdateParams> && UpdateParams)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384959"></a>

## FSceneInterface::AddReflectionCapture

Source/Runtime/Engine/Public/SceneInterface.h, строка 262 · function

```
void FSceneInterface::AddReflectionCapture(class UReflectionCaptureComponent * Component)
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-1384960"></a>

## FSceneInterface::RemoveReflectionCapture

Source/Runtime/Engine/Public/SceneInterface.h, строка 265 · function

```
void FSceneInterface::RemoveReflectionCapture(class UReflectionCaptureComponent * Component)
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-1384961"></a>

## FSceneInterface::GetReflectionCaptureData

Source/Runtime/Engine/Public/SceneInterface.h, строка 268 · function

```
void FSceneInterface::GetReflectionCaptureData(UReflectionCaptureComponent * Component,class FReflectionCaptureData & OutCaptureData)
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1384962"></a>

## FSceneInterface::UpdateReflectionCaptureTransform

Source/Runtime/Engine/Public/SceneInterface.h, строка 271 · function

```
void FSceneInterface::UpdateReflectionCaptureTransform(class UReflectionCaptureComponent * Component)
```

AST · строки 271–271

```
271 Пустое тело функции.
```

<a id="sym-1384963"></a>

## FSceneInterface::AllocateReflectionCaptures

Source/Runtime/Engine/Public/SceneInterface.h, строка 277 · function

```
void FSceneInterface::AllocateReflectionCaptures(const TArray<UReflectionCaptureComponent * > & NewCaptures,const TCHAR * CaptureReason,bool bVerifyOnlyCapturing,bool bCapturingForMobile,bool bInsideTick)
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-1384964"></a>

## FSceneInterface::ReleaseReflectionCubemap

Source/Runtime/Engine/Public/SceneInterface.h, строка 278 · function

```
void FSceneInterface::ReleaseReflectionCubemap(UReflectionCaptureComponent * CaptureComponent)
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-1384965"></a>

## FSceneInterface::ResetReflectionCaptures

Source/Runtime/Engine/Public/SceneInterface.h, строка 287 · function

```
void FSceneInterface::ResetReflectionCaptures(bool bOnlyIfOOM)
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1384966"></a>

## FSceneInterface::UpdateSkyCaptureContents

Source/Runtime/Engine/Public/SceneInterface.h, строка 293 · function

```
void FSceneInterface::UpdateSkyCaptureContents(const USkyLightComponent * CaptureComponent,bool bCaptureEmissiveOnly,UTextureCube * SourceCubemap,FTexture * OutProcessedTexture,float & OutAverageBrightness,FSHVectorRGB3 & OutIrradianceEnvironmentMap,TArray<FFloat16Color> * OutRadianceMap,FLinearColor * SpecifiedCubemapColorScale)
```

AST · строки 293–293

```
293 Пустое тело функции.
```

<a id="sym-1384967"></a>

## FSceneInterface::AllocateAndCaptureFrameSkyEnvMap

Source/Runtime/Engine/Public/SceneInterface.h, строка 295 · function

```
void FSceneInterface::AllocateAndCaptureFrameSkyEnvMap(FRDGBuilder & GraphBuilder,FSceneRenderer & SceneRenderer,FViewInfo & MainView,bool bShouldRenderSkyAtmosphere,bool bShouldRenderVolumetricCloud,FInstanceCullingManager & InstanceCullingManager,FRDGExternalAccessQueue & ExternalAccessQueue)
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1384968"></a>

## FSceneInterface::ValidateSkyLightRealTimeCapture

Source/Runtime/Engine/Public/SceneInterface.h, строка 296 · function

```
void FSceneInterface::ValidateSkyLightRealTimeCapture(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureRef SceneColorTexture)
```

AST · строки 296–296

```
296 Пустое тело функции.
```

<a id="sym-1384969"></a>

## FSceneInterface::AddPlanarReflection

Source/Runtime/Engine/Public/SceneInterface.h, строка 298 · function

```
void FSceneInterface::AddPlanarReflection(class UPlanarReflectionComponent * Component)
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-1384970"></a>

## FSceneInterface::RemovePlanarReflection

Source/Runtime/Engine/Public/SceneInterface.h, строка 299 · function

```
void FSceneInterface::RemovePlanarReflection(class UPlanarReflectionComponent * Component)
```

AST · строки 299–299

```
299 Пустое тело функции.
```

<a id="sym-1384971"></a>

## FSceneInterface::UpdatePlanarReflectionTransform

Source/Runtime/Engine/Public/SceneInterface.h, строка 300 · function

```
void FSceneInterface::UpdatePlanarReflectionTransform(UPlanarReflectionComponent * Component)
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-1384972"></a>

## FSceneInterface::UpdateSceneCaptureContents

Source/Runtime/Engine/Public/SceneInterface.h, строка 306 · function

```
void FSceneInterface::UpdateSceneCaptureContents(class USceneCaptureComponent2D * CaptureComponent,class ISceneRenderBuilder & SceneRenderBuilder)
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-1384973"></a>

## FSceneInterface::UpdateSceneCaptureContents

Source/Runtime/Engine/Public/SceneInterface.h, строка 307 · function

```
void FSceneInterface::UpdateSceneCaptureContents(class USceneCaptureComponentCube * CaptureComponent,class ISceneRenderBuilder & SceneRenderBuilder)
```

AST · строки 307–307

```
307 Пустое тело функции.
```

<a id="sym-1384974"></a>

## FSceneInterface::UpdatePlanarReflectionContents

Source/Runtime/Engine/Public/SceneInterface.h, строка 308 · function

```
void FSceneInterface::UpdatePlanarReflectionContents(class UPlanarReflectionComponent * CaptureComponent,class FSceneRenderer & MainSceneRenderer,class ISceneRenderBuilder & SceneRenderBuilder)
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-1384975"></a>

## FSceneInterface::AddPrecomputedLightVolume

Source/Runtime/Engine/Public/SceneInterface.h, строка 310 · function

```
void FSceneInterface::AddPrecomputedLightVolume(const class FPrecomputedLightVolume * Volume)
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-1384976"></a>

## FSceneInterface::RemovePrecomputedLightVolume

Source/Runtime/Engine/Public/SceneInterface.h, строка 311 · function

```
void FSceneInterface::RemovePrecomputedLightVolume(const class FPrecomputedLightVolume * Volume)
```

AST · строки 311–311

```
311 Пустое тело функции.
```

<a id="sym-1384977"></a>

## FSceneInterface::HasPrecomputedVolumetricLightmap_RenderThread

Source/Runtime/Engine/Public/SceneInterface.h, строка 313 · function

```
bool FSceneInterface::HasPrecomputedVolumetricLightmap_RenderThread() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 313–313

```
313 Возвращает false
```

<a id="sym-1384978"></a>

## FSceneInterface::AddPrecomputedVolumetricLightmap

Source/Runtime/Engine/Public/SceneInterface.h, строка 314 · function

```
void FSceneInterface::AddPrecomputedVolumetricLightmap(const class FPrecomputedVolumetricLightmap * Volume,bool bIsPersistentLevel)
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-1384979"></a>

## FSceneInterface::RemovePrecomputedVolumetricLightmap

Source/Runtime/Engine/Public/SceneInterface.h, строка 315 · function

```
void FSceneInterface::RemovePrecomputedVolumetricLightmap(const class FPrecomputedVolumetricLightmap * Volume)
```

AST · строки 315–315

```
315 Пустое тело функции.
```

<a id="sym-1384980"></a>

## FSceneInterface::AddRuntimeVirtualTexture

Source/Runtime/Engine/Public/SceneInterface.h, строка 318 · function

```
void FSceneInterface::AddRuntimeVirtualTexture(URuntimeVirtualTextureComponent * Component)
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-1384981"></a>

## FSceneInterface::RemoveRuntimeVirtualTexture

Source/Runtime/Engine/Public/SceneInterface.h, строка 320 · function

```
void FSceneInterface::RemoveRuntimeVirtualTexture(URuntimeVirtualTextureComponent * Component)
```

AST · строки 320–320

```
320 Пустое тело функции.
```

<a id="sym-1384982"></a>

## FSceneInterface::GetRuntimeVirtualTextureHidePrimitiveMask

Source/Runtime/Engine/Public/SceneInterface.h, строка 322 · function

```
void FSceneInterface::GetRuntimeVirtualTextureHidePrimitiveMask(uint8 & bHideMaskEditor,uint8 & bHideMaskGame) const
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-1384983"></a>

## FSceneInterface::InvalidateRuntimeVirtualTexture

Source/Runtime/Engine/Public/SceneInterface.h, строка 331 · function

```
void FSceneInterface::InvalidateRuntimeVirtualTexture(URuntimeVirtualTextureComponent * Component,FBoxSphereBounds const & WorldBounds,EVTInvalidatePriority InvalidatePriority)
```

AST · строки 331–331

```
331 Пустое тело функции.
```

<a id="sym-1384984"></a>

## FSceneInterface::RequestPreloadRuntimeVirtualTexture

Source/Runtime/Engine/Public/SceneInterface.h, строка 334 · function

```
void FSceneInterface::RequestPreloadRuntimeVirtualTexture(class URuntimeVirtualTextureComponent * Component,FBoxSphereBounds const & WorldBounds,int32 Level)
```

AST · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-1384985"></a>

## FSceneInterface::InvalidatePathTracedOutput

Source/Runtime/Engine/Public/SceneInterface.h, строка 337 · function

```
void FSceneInterface::InvalidatePathTracedOutput(PathTracing::EInvalidateReason InvalidateReason=PathTracing::EInvalidateReason::Uncategorized)
```

AST · строки 337–337

```
337 Пустое тело функции.
```

<a id="sym-1384986"></a>

## FSceneInterface::InvalidateLumenSurfaceCache_GameThread

Source/Runtime/Engine/Public/SceneInterface.h, строка 340 · function

```
void FSceneInterface::InvalidateLumenSurfaceCache_GameThread(UPrimitiveComponent * Component)
```

AST · строки 340–340

```
340 Пустое тело функции.
```

<a id="sym-1384987"></a>

## FSceneInterface::GetPrimitiveUniformShaderParameters_RenderThread

Source/Runtime/Engine/Public/SceneInterface.h, строка 346 · prototype

```
void FSceneInterface::GetPrimitiveUniformShaderParameters_RenderThread(const FPrimitiveSceneInfo * PrimitiveSceneInfo,bool & bHasPrecomputedVolumetricLightmap,FMatrix & PreviousLocalToWorld,int32 & SingleCaptureIndex,bool & OutputVelocity) const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384988"></a>

## FSceneInterface::BuildPrimitiveUniformShaderParameters_RenderThread

Source/Runtime/Engine/Public/SceneInterface.h, строка 351 · prototype

```
void FSceneInterface::BuildPrimitiveUniformShaderParameters_RenderThread(const FPrimitiveSceneInfo * PrimitiveSceneInfo,FPrimitiveUniformShaderParametersBuilder & Builder) const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384989"></a>

## FSceneInterface::UpdateLightTransform

Source/Runtime/Engine/Public/SceneInterface.h, строка 358 · prototype

```
void FSceneInterface::UpdateLightTransform(ULightComponent * Light)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384990"></a>

## FSceneInterface::UpdateLightColorAndBrightness

Source/Runtime/Engine/Public/SceneInterface.h, строка 364 · prototype

```
void FSceneInterface::UpdateLightColorAndBrightness(ULightComponent * Light)
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384991"></a>

## FSceneInterface::UpdateLightProxy

Source/Runtime/Engine/Public/SceneInterface.h, строка 366 · prototype

```
void FSceneInterface::UpdateLightProxy(ULightComponent * Light,TFunction<void (FLightSceneProxy *)> && Func)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384992"></a>

## FSceneInterface::SetPrecomputedVisibility

Source/Runtime/Engine/Public/SceneInterface.h, строка 369 · function

```
void FSceneInterface::SetPrecomputedVisibility(const class FPrecomputedVisibilityHandler * PrecomputedVisibilityHandler)
```

AST · строки 369–369

```
369 Пустое тело функции.
```

<a id="sym-1384993"></a>

## FSceneInterface::SetPrecomputedVolumeDistanceField

Source/Runtime/Engine/Public/SceneInterface.h, строка 372 · function

```
void FSceneInterface::SetPrecomputedVolumeDistanceField(const class FPrecomputedVolumeDistanceField * PrecomputedVolumeDistanceField)
```

AST · строки 372–372

```
372 Пустое тело функции.
```

<a id="sym-1384994"></a>

## FSceneInterface::UpdateStaticDrawLists

Source/Runtime/Engine/Public/SceneInterface.h, строка 375 · function

```
void FSceneInterface::UpdateStaticDrawLists()
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-1384995"></a>

## FSceneInterface::UpdateCachedRenderStates

Source/Runtime/Engine/Public/SceneInterface.h, строка 378 · function

```
void FSceneInterface::UpdateCachedRenderStates(class FPrimitiveSceneProxy * SceneProxy)
```

AST · строки 378–378

```
378 Пустое тело функции.
```

<a id="sym-1384996"></a>

## FSceneInterface::UpdatePrimitiveSelectedState_RenderThread

Source/Runtime/Engine/Public/SceneInterface.h, строка 381 · function

```
void FSceneInterface::UpdatePrimitiveSelectedState_RenderThread(const FPrimitiveSceneInfo * PrimitiveSceneInfo,bool bIsSelected)
```

AST · строки 381–381

```
381 Пустое тело функции.
```

<a id="sym-1384997"></a>

## FSceneInterface::UpdatePrimitiveVelocityState_RenderThread

Source/Runtime/Engine/Public/SceneInterface.h, строка 384 · function

```
void FSceneInterface::UpdatePrimitiveVelocityState_RenderThread(FPrimitiveSceneInfo * PrimitiveSceneInfo,bool bIsBeingMoved)
```

AST · строки 384–384

```
384 Пустое тело функции.
```

<a id="sym-1384998"></a>

## FSceneInterface::AddExponentialHeightFog

Source/Runtime/Engine/Public/SceneInterface.h, строка 391 · prototype

```
void FSceneInterface::AddExponentialHeightFog(uint64 Id,const FExponentialHeightFogDynamicState & State)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1384999"></a>

## FSceneInterface::RemoveExponentialHeightFog

Source/Runtime/Engine/Public/SceneInterface.h, строка 397 · prototype

```
void FSceneInterface::RemoveExponentialHeightFog(uint64 Id)
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1385000"></a>

## FSceneInterface::HasAnyExponentialHeightFog

Source/Runtime/Engine/Public/SceneInterface.h, строка 401 · prototype

```
bool FSceneInterface::HasAnyExponentialHeightFog() const
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

