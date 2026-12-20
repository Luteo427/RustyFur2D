# Записи 816001–817000

[По модулям](README.md) · [Предыдущий том](symbols-0816.md) · [Следующий том](symbols-0818.md)

<a id="sym-816001"></a>

## UStaticMeshImportTestFunctions::CheckSectionMaterialIndex

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 71 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckSectionMaterialIndex(UStaticMesh * Mesh,int32 LodIndex,int32 SectionIndex,int32 ExpectedMaterialIndex)
```

[Разбор связанной реализации](symbols-0816.md#sym-815784)

Комментарий исходника

```
Check whether the section index in the built render data for the given LOD is referencing the expected material index
```

<a id="sym-816002"></a>

## UStaticMeshImportTestFunctions::CheckSectionMaterialName

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 75 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckSectionMaterialName(UStaticMesh * Mesh,int32 LodIndex,int32 SectionIndex,const FString & ExpectedMaterialName)
```

[Разбор связанной реализации](symbols-0816.md#sym-815785)

Комментарий исходника

```
Check whether the section index in the built render data for the given LOD is referencing the expected material
```

<a id="sym-816003"></a>

## UStaticMeshImportTestFunctions::CheckSectionImportedMaterialSlotName

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 79 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckSectionImportedMaterialSlotName(UStaticMesh * Mesh,int32 LodIndex,int32 SectionIndex,const FString & ExpectedImportedMaterialSlotName)
```

[Разбор связанной реализации](symbols-0816.md#sym-815786)

Комментарий исходника

```
Check whether the section index in the built render data for the given LOD is referencing the expected imported material slot name
```

<a id="sym-816004"></a>

## UStaticMeshImportTestFunctions::CheckVertexCount

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 83 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckVertexCount(UStaticMesh * Mesh,int32 LodIndex,int32 ExpectedNumberOfVertices)
```

[Разбор связанной реализации](symbols-0816.md#sym-815765)

Комментарий исходника

```
Check whether the mesh description vertex count for the given LOD is as expected
```

<a id="sym-816005"></a>

## UStaticMeshImportTestFunctions::CheckRenderVertexCount

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 87 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckRenderVertexCount(UStaticMesh * Mesh,int32 LodIndex,int32 ExpectedNumberOfRenderVertices)
```

[Разбор связанной реализации](symbols-0816.md#sym-815766)

Комментарий исходника

```
Check whether the render data vertex count for the given LOD is as expected
```

<a id="sym-816006"></a>

## UStaticMeshImportTestFunctions::CheckVertexIndexPosition

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 91 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckVertexIndexPosition(UStaticMesh * Mesh,int32 LodIndex,int32 VertexIndex,const FVector & ExpectedVertexPosition)
```

[Разбор связанной реализации](symbols-0816.md#sym-815787)

Комментарий исходника

```
Check whether the mesh description vertex of the given index is at the expected position
```

<a id="sym-816007"></a>

## UStaticMeshImportTestFunctions::CheckRenderVertexIndexNormal

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 95 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckRenderVertexIndexNormal(UStaticMesh * Mesh,int32 LodIndex,int32 VertexIndex,const FVector4f & ExpectedVertexNormal)
```

[Разбор связанной реализации](symbols-0816.md#sym-815772)

Комментарий исходника

```
Check whether the render data vertex index of the given LOD has the expected vertex normal
```

<a id="sym-816008"></a>

## UStaticMeshImportTestFunctions::CheckRenderVertexIndexColor

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 99 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckRenderVertexIndexColor(UStaticMesh * Mesh,int32 LodIndex,int32 VertexIndex,const FColor & ExpectedVertexColor)
```

[Разбор связанной реализации](symbols-0816.md#sym-815773)

Комментарий исходника

```
Check whether the render data vertex index of the given LOD has the expected vertex color
```

<a id="sym-816009"></a>

## UStaticMeshImportTestFunctions::CheckRenderHasVertexColors

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 103 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckRenderHasVertexColors(UStaticMesh * Mesh,int32 LodIndex,bool bExpectedHasVertexColors)
```

[Разбор связанной реализации](symbols-0816.md#sym-815774)

Комментарий исходника

```
Check whether the render data contains any vertex colors of the given LOD
```

<a id="sym-816010"></a>

## UStaticMeshImportTestFunctions::CheckTriangleCount

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 107 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckTriangleCount(UStaticMesh * Mesh,int32 LodIndex,int32 ExpectedTotalNumberOfTriangles)
```

[Разбор связанной реализации](symbols-0816.md#sym-815775)

Комментарий исходника

```
Check whether the mesh description has the expected number of triangles for the given LOD
```

<a id="sym-816011"></a>

## UStaticMeshImportTestFunctions::CheckRenderTriangleCount

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 111 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckRenderTriangleCount(UStaticMesh * Mesh,int32 LodIndex,int32 ExpectedTotalNumberOfTriangles)
```

[Разбор связанной реализации](symbols-0816.md#sym-815776)

Комментарий исходника

```
Check whether the render data has the expected number of triangles for the given LOD
```

<a id="sym-816012"></a>

## UStaticMeshImportTestFunctions::CheckPolygonCount

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 115 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckPolygonCount(UStaticMesh * Mesh,int32 LodIndex,int32 ExpectedNumberOfPolygons)
```

[Разбор связанной реализации](symbols-0816.md#sym-815777)

Комментарий исходника

```
Check whether the mesh description has the expected number of polygons for the given LOD
```

<a id="sym-816013"></a>

## UStaticMeshImportTestFunctions::CheckThatMeshHasQuadsOrNgons

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 119 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckThatMeshHasQuadsOrNgons(UStaticMesh * Mesh,int32 LodIndex,bool bMeshHasQuadsOrNgons)
```

[Разбор связанной реализации](symbols-0816.md#sym-815778)

Комментарий исходника

```
Check whether the mesh description contains any quads or ngons
```

<a id="sym-816014"></a>

## UStaticMeshImportTestFunctions::CheckTriangleCountInPolygonGroup

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 123 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckTriangleCountInPolygonGroup(UStaticMesh * Mesh,int32 LodIndex,int32 PolygonGroupIndex,int32 ExpectedNumberOfTriangles)
```

[Разбор связанной реализации](symbols-0816.md#sym-815779)

Комментарий исходника

```
Check whether the given mesh description polygon group of the given LOD has the expected number of triangles
```

<a id="sym-816015"></a>

## UStaticMeshImportTestFunctions::CheckPolygonCountInPolygonGroup

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 127 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckPolygonCountInPolygonGroup(UStaticMesh * Mesh,int32 LodIndex,int32 PolygonGroupIndex,int32 ExpectedNumberOfPolygons)
```

[Разбор связанной реализации](symbols-0816.md#sym-815780)

Комментарий исходника

```
Check whether the given mesh description polygon group of the given LOD has the expected number of polygons
```

<a id="sym-816016"></a>

## UStaticMeshImportTestFunctions::CheckUVChannelCount

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 131 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckUVChannelCount(UStaticMesh * Mesh,int32 LodIndex,int32 ExpectedNumberOfUVChannels)
```

[Разбор связанной реализации](symbols-0816.md#sym-815781)

Комментарий исходника

```
Check whether the mesh description has the expected number of UV channels
```

<a id="sym-816017"></a>

## UStaticMeshImportTestFunctions::CheckRenderUVChannelCount

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 135 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckRenderUVChannelCount(UStaticMesh * Mesh,int32 LodIndex,int32 ExpectedNumberOfUVChannels)
```

[Разбор связанной реализации](symbols-0816.md#sym-815782)

Комментарий исходника

```
Check whether the render data has the expected number of UV channels
```

<a id="sym-816018"></a>

## UStaticMeshImportTestFunctions::CheckSimpleCollisionPrimitiveCount

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 139 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckSimpleCollisionPrimitiveCount(UStaticMesh * Mesh,int32 ExpectedSphereElementCount,int32 ExpectedBoxElementCount,int32 ExpectedCapsuleElementCount,int32 ExpectedConvexElementCount,int32 ExpectedTaperedCapsuleElementCount)
```

[Разбор связанной реализации](symbols-0816.md#sym-815788)

Комментарий исходника

```
Check whether the static mesh expected number of simple collision primitives were imported
```

<a id="sym-816019"></a>

## UStaticMeshImportTestFunctions::CheckSocketCount

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 143 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckSocketCount(UStaticMesh * Mesh,int32 ExpectedSocketCount)
```

[Разбор связанной реализации](symbols-0816.md#sym-815789)

Комментарий исходника

```
Check whether the static mesh expected number of sockets were imported
```

<a id="sym-816020"></a>

## UStaticMeshImportTestFunctions::CheckSocketName

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 147 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckSocketName(UStaticMesh * Mesh,int32 SocketIndex,const FString & ExpectedSocketName)
```

[Разбор связанной реализации](symbols-0816.md#sym-815790)

Комментарий исходника

```
Check whether the static mesh given socket index has the expected name
```

<a id="sym-816021"></a>

## UStaticMeshImportTestFunctions::CheckSocketLocation

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 151 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckSocketLocation(UStaticMesh * Mesh,int32 SocketIndex,const FVector & ExpectedSocketLocation)
```

[Разбор связанной реализации](symbols-0816.md#sym-815791)

Комментарий исходника

```
Check whether the static mesh given socket index has the expected location
```

<a id="sym-816022"></a>

## UStaticMeshImportTestFunctions::CheckAgainstGroundTruth

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 155 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckAgainstGroundTruth(UStaticMesh * Mesh,TSoftObjectPtr<UStaticMesh> MeshToCompare,bool bCheckVertexCountEqual=true,bool bCheckTriangleCountEqual=true,bool bCheckUVChannelCountEqual=true,bool bCheckCollisionPrimitiveCountEqual=true,bool bCheckVertexPositionsEqual=true,bool bCheckNormalsEqual=true)
```

[Разбор связанной реализации](symbols-0816.md#sym-815792)

Комментарий исходника

```
Check whether the static mesh is equivalent to a ground truth asset
```

<a id="sym-816023"></a>

## UStaticMeshImportTestFunctions::CheckBuildSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 166 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckBuildSettings(UStaticMesh * Mesh,int32 LodIndex,const FMeshBuildSettings & ExpectedBuildSettings)
```

[Разбор связанной реализации](symbols-0816.md#sym-815793)

Комментарий исходника

```
Check whether the static mesh source model has the expected build settings
```

<a id="sym-816024"></a>

## UStaticMeshImportTestFunctions::CheckNaniteSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 170 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckNaniteSettings(UStaticMesh * Mesh,const FMeshNaniteSettings & ExpectedNaniteSettings)
```

[Разбор связанной реализации](symbols-0816.md#sym-815794)

Комментарий исходника

```
Check whether the static mesh has the expected Nanite settings
```

<a id="sym-816025"></a>

## UStaticMeshImportTestFunctions::CheckBoundingBoxSizeGreaterThan

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 174 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckBoundingBoxSizeGreaterThan(UStaticMesh * Mesh,const FVector & GreaterThanSize)
```

[Разбор связанной реализации](symbols-0816.md#sym-815795)

Комментарий исходника

```
Check whether the bounding box size is greater than given value
```

<a id="sym-816026"></a>

## UStaticMeshImportTestFunctions::CheckBoundingBoxSizeLessThan

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 178 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckBoundingBoxSizeLessThan(UStaticMesh * Mesh,const FVector & LessThanSize)
```

[Разбор связанной реализации](symbols-0816.md#sym-815797)

Комментарий исходника

```
Check whether the bounding box size is less than given value
```

<a id="sym-816027"></a>

## UStaticMeshImportTestFunctions::CheckBoundingBoxSize

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/StaticMeshImportTestFunctions.h, строка 182 · prototype

```
UE_API FInterchangeTestFunctionResult UStaticMeshImportTestFunctions::CheckBoundingBoxSize(UStaticMesh * Mesh,const FVector & ExpectedSize)
```

[Разбор связанной реализации](symbols-0816.md#sym-815799)

Комментарий исходника

```
Check whether the bounding box size is equal to given value
```

<a id="sym-816028"></a>

## UTextureImportTestFunctions::GetAssociatedAssetType

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/TextureImportTestFunctions.h, строка 24 · prototype

```
UE_API UClass * UTextureImportTestFunctions::GetAssociatedAssetType() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815801)

Комментарий исходника

```
UImportTestFunctionsBase interface
```

<a id="sym-816029"></a>

## UTextureImportTestFunctions::CheckTextureType

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/TextureImportTestFunctions.h, строка 28 · prototype

```
UE_API FInterchangeTestFunctionResult UTextureImportTestFunctions::CheckTextureType(const TArray<UTexture * > & Textures,TSubclassOf<UTexture> ExpectedTextureType,int32 ExpectedNumber)
```

[Разбор связанной реализации](symbols-0816.md#sym-815802)

Комментарий исходника

```
Check whether the imported textures are of a specific type
```

<a id="sym-816030"></a>

## UTextureImportTestFunctions::CheckImportedTextureCount

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/TextureImportTestFunctions.h, строка 32 · prototype

```
UE_API FInterchangeTestFunctionResult UTextureImportTestFunctions::CheckImportedTextureCount(const TArray<UTexture * > & Textures,int32 ExpectedNumberOfImportedTextures)
```

[Разбор связанной реализации](symbols-0816.md#sym-815803)

Комментарий исходника

```
Check whether the expected number of textures are imported
```

<a id="sym-816031"></a>

## UTextureImportTestFunctions::CheckTextureFilter

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/TextureImportTestFunctions.h, строка 36 · prototype

```
UE_API FInterchangeTestFunctionResult UTextureImportTestFunctions::CheckTextureFilter(const UTexture * Texture,TextureFilter ExpectedTextureFilter)
```

[Разбор связанной реализации](symbols-0816.md#sym-815804)

Комментарий исходника

```
Check whether the imported texture has the expected filtering mode
```

<a id="sym-816032"></a>

## UTextureImportTestFunctions::CheckTextureAddressX

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/TextureImportTestFunctions.h, строка 40 · prototype

```
UE_API FInterchangeTestFunctionResult UTextureImportTestFunctions::CheckTextureAddressX(const UTexture * Texture,TextureAddress ExpectedTextureAddressX)
```

[Разбор связанной реализации](symbols-0816.md#sym-815805)

Комментарий исходника

```
Check whether the imported texture has the expected addressing mode for X-axis
```

<a id="sym-816033"></a>

## UTextureImportTestFunctions::CheckTextureAddressY

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/TextureImportTestFunctions.h, строка 44 · prototype

```
UE_API FInterchangeTestFunctionResult UTextureImportTestFunctions::CheckTextureAddressY(const UTexture * Texture,TextureAddress ExpectedTextureAddressY)
```

[Разбор связанной реализации](symbols-0816.md#sym-815806)

Комментарий исходника

```
Check whether the imported texture has the expected addressing mode for Y-axis
```

<a id="sym-816034"></a>

## UTextureImportTestFunctions::CheckTextureAddressZ

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/ImportTestFunctions/TextureImportTestFunctions.h, строка 48 · prototype

```
UE_API FInterchangeTestFunctionResult UTextureImportTestFunctions::CheckTextureAddressZ(const UTexture * Texture,TextureAddress ExpectedTextureAddressZ)
```

[Разбор связанной реализации](symbols-0816.md#sym-815807)

Комментарий исходника

```
Check whether the imported texture has the expected addressing mode for Z-axis
```

<a id="sym-816035"></a>

## FInterchangeImportTestData::FInterchangeImportTestData

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestData.h, строка 14 · function

```
FInterchangeImportTestData::FInterchangeImportTestData()
```

AST · строки 14–16

```
15 Инициализирует — : FAssetData()
16 Пустое тело функции.
```

<a id="sym-816036"></a>

## FInterchangeImportTestData::FInterchangeImportTestData

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestData.h, строка 18 · function

```
FInterchangeImportTestData::FInterchangeImportTestData(FName InPackageName,FName InPackagePath,FName InAssetName,FTopLevelAssetPath InAssetClassPathName,FAssetDataTagMap InTags=FAssetDataTagMap (),TArrayView<const int32> InChunkIDs=TArrayView<const int32> (),uint32 InPackageFlags=0)
```

AST · строки 18–20

```
19 Инициализирует — : FAssetData(InPackageName, InPackagePath, InAssetName, InAssetClassPathName, InTags, InChunkIDs, InPackageFlags)
20 Пустое тело функции.
```

<a id="sym-816037"></a>

## FInterchangeImportTestData::FInterchangeImportTestData

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestData.h, строка 22 · function

```
FInterchangeImportTestData::FInterchangeImportTestData(const FString & InLongPackageName,const FString & InObjectPath,FTopLevelAssetPath InAssetClassPathName,FAssetDataTagMap InTags=FAssetDataTagMap (),TArrayView<const int32> InChunkIDs=TArrayView<const int32> (),uint32 InPackageFlags=0)
```

AST · строки 22–24

```
23 Инициализирует — : FAssetData(InLongPackageName, InObjectPath, InAssetClassPathName, InTags, InChunkIDs, InPackageFlags)
24 Пустое тело функции.
```

<a id="sym-816038"></a>

## FInterchangeImportTestData::FInterchangeImportTestData

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestData.h, строка 26 · function

```
FInterchangeImportTestData::FInterchangeImportTestData(const UObject * InAsset,FAssetData::ECreationFlags InCreationFlags=ECreationFlags::None)
```

AST · строки 26–28

```
27 Инициализирует — : FAssetData(InAsset, InCreationFlags)
28 Пустое тело функции.
```

<a id="sym-816039"></a>

## FInterchangeImportTestData::FInterchangeImportTestData

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestData.h, строка 30 · function

```
FInterchangeImportTestData::FInterchangeImportTestData(const UObject * InAsset,FAssetData::ECreationFlags InCreationFlags,EAssetRegistryTagsCaller Caller)
```

AST · строки 30–32

```
31 Инициализирует — : FAssetData(InAsset, InCreationFlags, Caller)
32 Пустое тело функции.
```

<a id="sym-816040"></a>

## FInterchangeImportTestData::FInterchangeImportTestData

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestData.h, строка 34 · function

```
FInterchangeImportTestData::FInterchangeImportTestData(const UObject * InAsset,bool bAllowBlueprintClass)
```

AST · строки 34–37

```
35 Инициализирует — : FInterchangeImportTestData(InAsset, bAllowBlueprintClass ? ECreationFlags::AllowBlueprintClass : ECreationFlags::None)
36 Пустое тело функции.
```

<a id="sym-816041"></a>

## UInterchangeImportTestPlan::ReadFromJson

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 28 · prototype

```
UE_API bool UInterchangeImportTestPlan::ReadFromJson(const FString & Filename)
```

[Разбор связанной реализации](symbols-0816.md#sym-815830)

Комментарий исходника

```
Deserialize a test plan from Json
```

<a id="sym-816042"></a>

## UInterchangeImportTestPlan::WriteToJson

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 31 · prototype

```
UE_API void UInterchangeImportTestPlan::WriteToJson(const FString & Filename)
```

[Разбор связанной реализации](symbols-0816.md#sym-815831)

Комментарий исходника

```
Serialize a test plan to Json
```

<a id="sym-816043"></a>

## UInterchangeImportTestPlan::UInterchangeImportTestPlan

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 34 · prototype

```
UE_API UInterchangeImportTestPlan::UInterchangeImportTestPlan()
```

[Разбор связанной реализации](symbols-0816.md#sym-815829)

<a id="sym-816044"></a>

## UInterchangeImportTestPlan::RunThisTest

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 60 · prototype

```
UE_API void UInterchangeImportTestPlan::RunThisTest()
```

[Разбор связанной реализации](symbols-0816.md#sym-815832)

Комментарий исходника

```
Click here to immediately run this single test through the automation framework
```

<a id="sym-816045"></a>

## UInterchangeImportTestPlan::IsRunningSynchornously

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 61 · prototype

```
UE_API bool UInterchangeImportTestPlan::IsRunningSynchornously() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815833)

<a id="sym-816046"></a>

## UInterchangeImportTestPlan::SetupLevelForImport

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 63 · prototype

```
UE_API void UInterchangeImportTestPlan::SetupLevelForImport()
```

[Разбор связанной реализации](symbols-0816.md#sym-815840)

<a id="sym-816047"></a>

## UInterchangeImportTestPlan::GetCurrentWorld

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 65 · function

```
UWorld * UInterchangeImportTestPlan::GetCurrentWorld() const
```

AST · строки 65–68

```
67 Возвращает TransientWorld.Get() ? TransientWorld.Get() : GWorld->GetWorld()
```

<a id="sym-816048"></a>

## UInterchangeImportTestPlan::GetCurrentLevel

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 70 · function

```
ULevel * UInterchangeImportTestPlan::GetCurrentLevel() const
```

AST · строки 70–73

```
72 Возвращает GetCurrentWorld()->GetCurrentLevel()
```

<a id="sym-816049"></a>

## UInterchangeImportTestPlan::CleanupLevel

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 75 · prototype

```
UE_API void UInterchangeImportTestPlan::CleanupLevel()
```

[Разбор связанной реализации](symbols-0816.md#sym-815841)

<a id="sym-816050"></a>

## UInterchangeImportTestPlan::PostLoad

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 77 · prototype

```
UE_API void UInterchangeImportTestPlan::PostLoad()
```

[Разбор связанной реализации](symbols-0816.md#sym-815834)

<a id="sym-816051"></a>

## UInterchangeImportTestPlan::OnAssetLoaded

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 78 · prototype

```
UE_API void UInterchangeImportTestPlan::OnAssetLoaded(UObject * Asset)
```

[Разбор связанной реализации](symbols-0816.md#sym-815835)

<a id="sym-816052"></a>

## UInterchangeImportTestPlan::GetInterchangeTestPlanWarningDialogMode

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 81 · prototype

```
UE_API FSuppressableWarningDialog::EMode UInterchangeImportTestPlan::GetInterchangeTestPlanWarningDialogMode()
```

[Разбор связанной реализации](symbols-0816.md#sym-815828)

<a id="sym-816053"></a>

## UInterchangeImportTestPlan::PreEditUndo

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 83 · prototype

```
UE_API void UInterchangeImportTestPlan::PreEditUndo()
```

[Разбор связанной реализации](symbols-0816.md#sym-815836)

<a id="sym-816054"></a>

## UInterchangeImportTestPlan::PostEditUndo

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 84 · prototype

```
UE_API void UInterchangeImportTestPlan::PostEditUndo()
```

[Разбор связанной реализации](symbols-0816.md#sym-815837)

<a id="sym-816055"></a>

## UInterchangeImportTestPlan::PreEditChange

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 86 · prototype

```
UE_API void UInterchangeImportTestPlan::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0816.md#sym-815838)

<a id="sym-816056"></a>

## UInterchangeImportTestPlan::PostEditChangeChainProperty

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 87 · prototype

```
UE_API void UInterchangeImportTestPlan::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0816.md#sym-815839)

<a id="sym-816057"></a>

## UE::Interchange::FInterchangeImportTestPlanStaticHelpers::GetTestNameFromObjectPathString

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 104 · prototype

```
UE_API FString UE::Interchange::FInterchangeImportTestPlanStaticHelpers::GetTestNameFromObjectPathString(const FString & InObjectPathString,bool bAddBeautifiedTestNamePrefix=false)
```

[Разбор связанной реализации](symbols-0816.md#sym-815842)

<a id="sym-816058"></a>

## UE::Interchange::FInterchangeImportTestPlanStaticHelpers::GetBeautifiedTestName

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 105 · prototype

```
UE_API FString UE::Interchange::FInterchangeImportTestPlanStaticHelpers::GetBeautifiedTestName()
```

[Разбор связанной реализации](symbols-0816.md#sym-815843)

<a id="sym-816059"></a>

## UE::Interchange::FInterchangeImportTestPlanStaticHelpers::GetInterchangeImportTestRootGameFolder

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestPlan.h, строка 106 · prototype

```
UE_API FString UE::Interchange::FInterchangeImportTestPlanStaticHelpers::GetInterchangeImportTestRootGameFolder()
```

[Разбор связанной реализации](symbols-0816.md#sym-815844)

<a id="sym-816060"></a>

## UInterchangeImportTestStepBase::StartStep

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepBase.h, строка 74 · prototype

```
TTuple<UE::Interchange::FAssetImportResultPtr,UE::Interchange::FSceneImportResultPtr> UInterchangeImportTestStepBase::StartStep(FInterchangeImportTestData & Data)
```

Явное объявление · строки 74–74

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-816061"></a>

## UInterchangeImportTestStepBase::FinishStep

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepBase.h, строка 75 · prototype

```
FTestStepResults UInterchangeImportTestStepBase::FinishStep(FInterchangeImportTestData & Data,FAutomationTestBase * CurrentTest)
```

Явное объявление · строки 75–75

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-816062"></a>

## UInterchangeImportTestStepBase::GetContextString

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepBase.h, строка 76 · prototype

```
FString UInterchangeImportTestStepBase::GetContextString() const
```

Явное объявление · строки 76–76

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-816063"></a>

## UInterchangeImportTestStepBase::HasScreenshotTest

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepBase.h, строка 77 · prototype

```
bool UInterchangeImportTestStepBase::HasScreenshotTest() const
```

Явное объявление · строки 77–77

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-816064"></a>

## UInterchangeImportTestStepBase::GetScreenshotParameters

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepBase.h, строка 78 · prototype

```
FInterchangeTestScreenshotParameters UInterchangeImportTestStepBase::GetScreenshotParameters() const
```

Явное объявление · строки 78–78

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-816065"></a>

## UInterchangeImportTestStepBase::CanEditPipelineSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepBase.h, строка 80 · prototype

```
bool UInterchangeImportTestStepBase::CanEditPipelineSettings() const
```

Явное объявление · строки 80–80

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-816066"></a>

## UInterchangeImportTestStepBase::EditPipelineSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepBase.h, строка 81 · prototype

```
void UInterchangeImportTestStepBase::EditPipelineSettings()
```

Явное объявление · строки 81–81

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-816067"></a>

## UInterchangeImportTestStepBase::ClearPipelineSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepBase.h, строка 82 · prototype

```
void UInterchangeImportTestStepBase::ClearPipelineSettings()
```

Явное объявление · строки 82–82

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-816068"></a>

## UInterchangeImportTestStepBase::IsUsingOverridePipelines

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepBase.h, строка 83 · prototype

```
bool UInterchangeImportTestStepBase::IsUsingOverridePipelines(bool bCheckForValidPipelines) const
```

Явное объявление · строки 83–83

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-816069"></a>

## UInterchangeImportTestStepBase::PerformTests

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepBase.h, строка 85 · prototype

```
UE_API bool UInterchangeImportTestStepBase::PerformTests(FInterchangeImportTestData & Data,FAutomationTestBase * CurrentTest)
```

[Разбор связанной реализации](symbols-0816.md#sym-815845)

<a id="sym-816070"></a>

## UInterchangeImportTestStepBase::SaveReloadAssets

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepBase.h, строка 87 · prototype

```
UE_API void UInterchangeImportTestStepBase::SaveReloadAssets(FInterchangeImportTestData & Data)
```

[Разбор связанной реализации](symbols-0816.md#sym-815846)

<a id="sym-816071"></a>

## UInterchangeImportTestStepImport::UInterchangeImportTestStepImport

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 47 · prototype

```
UE_API UInterchangeImportTestStepImport::UInterchangeImportTestStepImport()
```

[Разбор связанной реализации](symbols-0816.md#sym-815847)

<a id="sym-816072"></a>

## UInterchangeImportTestStepImport::StartStep

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 84 · prototype

```
UE_API TTuple<UE::Interchange::FAssetImportResultPtr,UE::Interchange::FSceneImportResultPtr> UInterchangeImportTestStepImport::StartStep(FInterchangeImportTestData & Data)
```

[Разбор связанной реализации](symbols-0816.md#sym-815848)

<a id="sym-816073"></a>

## UInterchangeImportTestStepImport::FinishStep

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 85 · prototype

```
UE_API FTestStepResults UInterchangeImportTestStepImport::FinishStep(FInterchangeImportTestData & Data,FAutomationTestBase * CurrentTest)
```

[Разбор связанной реализации](symbols-0816.md#sym-815849)

<a id="sym-816074"></a>

## UInterchangeImportTestStepImport::GetContextString

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 86 · prototype

```
UE_API FString UInterchangeImportTestStepImport::GetContextString() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815850)

<a id="sym-816075"></a>

## UInterchangeImportTestStepImport::HasScreenshotTest

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 87 · prototype

```
UE_API bool UInterchangeImportTestStepImport::HasScreenshotTest() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815851)

<a id="sym-816076"></a>

## UInterchangeImportTestStepImport::GetScreenshotParameters

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 88 · prototype

```
UE_API FInterchangeTestScreenshotParameters UInterchangeImportTestStepImport::GetScreenshotParameters() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815852)

<a id="sym-816077"></a>

## UInterchangeImportTestStepImport::CanEditPipelineSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 90 · prototype

```
UE_API bool UInterchangeImportTestStepImport::CanEditPipelineSettings() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815853)

<a id="sym-816078"></a>

## UInterchangeImportTestStepImport::EditPipelineSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 91 · prototype

```
UE_API void UInterchangeImportTestStepImport::EditPipelineSettings()
```

[Разбор связанной реализации](symbols-0816.md#sym-815854)

<a id="sym-816079"></a>

## UInterchangeImportTestStepImport::ClearPipelineSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 92 · prototype

```
UE_API void UInterchangeImportTestStepImport::ClearPipelineSettings()
```

[Разбор связанной реализации](symbols-0816.md#sym-815856)

<a id="sym-816080"></a>

## UInterchangeImportTestStepImport::IsUsingOverridePipelines

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 93 · prototype

```
UE_API bool UInterchangeImportTestStepImport::IsUsingOverridePipelines(bool bCheckForValidPipelines) const
```

[Разбор связанной реализации](symbols-0816.md#sym-815857)

<a id="sym-816081"></a>

## UInterchangeImportTestStepImport::ShouldImportIntoLevelChangeRequireMessageBox

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 95 · prototype

```
UE_API bool UInterchangeImportTestStepImport::ShouldImportIntoLevelChangeRequireMessageBox() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815858)

<a id="sym-816082"></a>

## UInterchangeImportTestStepImport::PostLoad

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 97 · prototype

```
UE_API void UInterchangeImportTestStepImport::PostLoad()
```

[Разбор связанной реализации](symbols-0816.md#sym-815859)

<a id="sym-816083"></a>

## UInterchangeImportTestStepImport::PostEditChangeProperty

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 100 · prototype

```
UE_API void UInterchangeImportTestStepImport::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0816.md#sym-815860)

<a id="sym-816084"></a>

## UInterchangeImportTestStepImport::PostEditChangeChainProperty

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 101 · prototype

```
UE_API void UInterchangeImportTestStepImport::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0816.md#sym-815861)

<a id="sym-816085"></a>

## UInterchangeImportTestStepImport::GetCurrentPipelinesOrDefault

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 104 · prototype

```
UE_API TArray<TObjectPtr<UInterchangePipelineBase>> UInterchangeImportTestStepImport::GetCurrentPipelinesOrDefault() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815862)

<a id="sym-816086"></a>

## UInterchangeImportTestStepImport::BroadcastImportStepChangedEvent

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepImport.h, строка 106 · prototype

```
UE_API void UInterchangeImportTestStepImport::BroadcastImportStepChangedEvent(EImportStepDataChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0816.md#sym-815865)

<a id="sym-816087"></a>

## UInterchangeImportTestStepReimport::UInterchangeImportTestStepReimport

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 25 · prototype

```
UE_API UInterchangeImportTestStepReimport::UInterchangeImportTestStepReimport()
```

[Разбор связанной реализации](symbols-0816.md#sym-815866)

<a id="sym-816088"></a>

## UInterchangeImportTestStepReimport::InitializeReimportStepFromImportStep

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 64 · prototype

```
UE_API void UInterchangeImportTestStepReimport::InitializeReimportStepFromImportStep(UInterchangeImportTestStepImport * ImportTestStep)
```

[Разбор связанной реализации](symbols-0816.md#sym-815867)

<a id="sym-816089"></a>

## UInterchangeImportTestStepReimport::RemoveImportStepPipelineSettingsModifiedDelegate

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 65 · prototype

```
UE_API void UInterchangeImportTestStepReimport::RemoveImportStepPipelineSettingsModifiedDelegate()
```

[Разбор связанной реализации](symbols-0816.md#sym-815868)

<a id="sym-816090"></a>

## UInterchangeImportTestStepReimport::StartStep

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 69 · prototype

```
UE_API TTuple<UE::Interchange::FAssetImportResultPtr,UE::Interchange::FSceneImportResultPtr> UInterchangeImportTestStepReimport::StartStep(FInterchangeImportTestData & Data)
```

[Разбор связанной реализации](symbols-0816.md#sym-815869)

<a id="sym-816091"></a>

## UInterchangeImportTestStepReimport::FinishStep

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 70 · prototype

```
UE_API FTestStepResults UInterchangeImportTestStepReimport::FinishStep(FInterchangeImportTestData & Data,FAutomationTestBase * CurrentTest)
```

[Разбор связанной реализации](symbols-0816.md#sym-815870)

<a id="sym-816092"></a>

## UInterchangeImportTestStepReimport::GetContextString

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 71 · prototype

```
UE_API FString UInterchangeImportTestStepReimport::GetContextString() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815871)

<a id="sym-816093"></a>

## UInterchangeImportTestStepReimport::HasScreenshotTest

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 72 · prototype

```
UE_API bool UInterchangeImportTestStepReimport::HasScreenshotTest() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815872)

<a id="sym-816094"></a>

## UInterchangeImportTestStepReimport::GetScreenshotParameters

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 73 · prototype

```
UE_API FInterchangeTestScreenshotParameters UInterchangeImportTestStepReimport::GetScreenshotParameters() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815873)

<a id="sym-816095"></a>

## UInterchangeImportTestStepReimport::CanEditPipelineSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 75 · prototype

```
UE_API bool UInterchangeImportTestStepReimport::CanEditPipelineSettings() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815874)

<a id="sym-816096"></a>

## UInterchangeImportTestStepReimport::EditPipelineSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 76 · prototype

```
UE_API void UInterchangeImportTestStepReimport::EditPipelineSettings()
```

[Разбор связанной реализации](symbols-0816.md#sym-815875)

<a id="sym-816097"></a>

## UInterchangeImportTestStepReimport::ClearPipelineSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 77 · prototype

```
UE_API void UInterchangeImportTestStepReimport::ClearPipelineSettings()
```

[Разбор связанной реализации](symbols-0816.md#sym-815877)

<a id="sym-816098"></a>

## UInterchangeImportTestStepReimport::IsUsingOverridePipelines

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 78 · prototype

```
UE_API bool UInterchangeImportTestStepReimport::IsUsingOverridePipelines(bool bCheckForValidPipelines) const
```

[Разбор связанной реализации](symbols-0816.md#sym-815878)

<a id="sym-816099"></a>

## UInterchangeImportTestStepReimport::HandleImportPipelineSettingsModified

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 80 · prototype

```
UE_API void UInterchangeImportTestStepReimport::HandleImportPipelineSettingsModified(FImportStepChangedData ChangedData)
```

[Разбор связанной реализации](symbols-0816.md#sym-815879)

<a id="sym-816100"></a>

## UInterchangeImportTestStepReimport::GetReimportStepSourceFilePathString

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 82 · prototype

```
UE_API FString UInterchangeImportTestStepReimport::GetReimportStepSourceFilePathString()
```

[Разбор связанной реализации](symbols-0816.md#sym-815880)

<a id="sym-816101"></a>

## UInterchangeImportTestStepReimport::PostEditChangeProperty

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 85 · prototype

```
UE_API void UInterchangeImportTestStepReimport::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0816.md#sym-815881)

<a id="sym-816102"></a>

## UInterchangeImportTestStepReimport::PostEditChangeChainProperty

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeImportTestStepReimport.h, строка 86 · prototype

```
UE_API void UInterchangeImportTestStepReimport::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0816.md#sym-815882)

<a id="sym-816103"></a>

## FInterchangeTestFunctionResult::AddInfo

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 19 · function

```
void FInterchangeTestFunctionResult::AddInfo(FString Message)
```

AST · строки 19–22

```
21 Вызывает Infos.Add(MoveTemp(Message))
```

<a id="sym-816104"></a>

## FInterchangeTestFunctionResult::AddWarning

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 24 · function

```
void FInterchangeTestFunctionResult::AddWarning(FString Message)
```

AST · строки 24–27

```
26 Вызывает Warnings.Add(MoveTemp(Message))
```

<a id="sym-816105"></a>

## FInterchangeTestFunctionResult::AddError

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 29 · function

```
void FInterchangeTestFunctionResult::AddError(FString Message)
```

AST · строки 29–32

```
31 Вызывает Errors.Add(MoveTemp(Message))
```

<a id="sym-816106"></a>

## FInterchangeTestFunctionResult::IsSuccess

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 34 · function

```
bool FInterchangeTestFunctionResult::IsSuccess() const
```

AST · строки 34–34

```
34 Возвращает Errors.Num() == 0
```

<a id="sym-816107"></a>

## FInterchangeTestFunctionResult::GetInfos

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 36 · function

```
const TArray<FString> & FInterchangeTestFunctionResult::GetInfos() const
```

Границы Ctags · строки 36–36

```
36 Возвращает Infos
```

<a id="sym-816108"></a>

## FInterchangeTestFunctionResult::GetWarnings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 37 · function

```
const TArray<FString> & FInterchangeTestFunctionResult::GetWarnings() const
```

Границы Ctags · строки 37–37

```
37 Возвращает Warnings
```

<a id="sym-816109"></a>

## FInterchangeTestFunctionResult::GetErrors

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 38 · function

```
const TArray<FString> & FInterchangeTestFunctionResult::GetErrors() const
```

Границы Ctags · строки 38–38

```
38 Возвращает Errors
```

<a id="sym-816110"></a>

## FInterchangeTestFunction::ImportParameters

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 77 · prototype

```
UE_API TSharedPtr<FStructOnScope> FInterchangeTestFunction::ImportParameters()
```

[Разбор связанной реализации](symbols-0816.md#sym-815883)

Комментарий исходника

```
Import all parameter data from text to a new binary buffer
```

<a id="sym-816111"></a>

## FInterchangeTestFunction::ImportParameter

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 80 · prototype

```
UE_API void FInterchangeTestFunction::ImportParameter(FStructOnScope & ParamData,FProperty * Property)
```

[Разбор связанной реализации](symbols-0816.md#sym-815884)

Комментарий исходника

```
Import a single parameter from text to an existing binary buffer
```

<a id="sym-816112"></a>

## FInterchangeTestFunction::ExportParameters

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 83 · prototype

```
UE_API void FInterchangeTestFunction::ExportParameters()
```

[Разбор связанной реализации](symbols-0816.md#sym-815885)

Комментарий исходника

```
Export parameter data from binary to text
```

<a id="sym-816113"></a>

## FInterchangeTestFunction::GetAvailableAssetClasses

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 86 · prototype

```
UE_API TArray<UClass * > FInterchangeTestFunction::GetAvailableAssetClasses()
```

[Разбор связанной реализации](symbols-0816.md#sym-815886)

Комментарий исходника

```
Return a list of the supported asset classes
```

<a id="sym-816114"></a>

## FInterchangeTestFunction::GetAvailableFunctions

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 89 · prototype

```
UE_API TArray<UFunction * > FInterchangeTestFunction::GetAvailableFunctions(const UClass * Class)
```

[Разбор связанной реализации](symbols-0816.md#sym-815887)

Комментарий исходника

```
Return a list of available functions which can act upon an asset of the given class
```

<a id="sym-816115"></a>

## FInterchangeTestFunction::IsValid

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 92 · prototype

```
UE_API bool FInterchangeTestFunction::IsValid(UFunction * Function) const
```

[Разбор связанной реализации](symbols-0816.md#sym-815889)

Комментарий исходника

```
Return whether the given function is valid or not
```

<a id="sym-816116"></a>

## FInterchangeTestFunction::RequiresArrayOfAssets

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 95 · prototype

```
UE_API bool FInterchangeTestFunction::RequiresArrayOfAssets() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815890)

Комментарий исходника

```
Return whether the function takes an array of assets
```

<a id="sym-816117"></a>

## FInterchangeTestFunction::GetExpectedClass

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 98 · prototype

```
UE_API UClass * FInterchangeTestFunction::GetExpectedClass() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815891)

Комментарий исходника

```
Return the class type expected as the first parameter to the function
```

<a id="sym-816118"></a>

## FInterchangeTestFunction::GetNumParameters

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 101 · function

```
int32 FInterchangeTestFunction::GetNumParameters() const
```

AST · строки 101–101

```
101 Возвращает CheckFunction->NumParms - 2
```

<a id="sym-816119"></a>

## FInterchangeTestFunction::Invoke

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 104 · prototype

```
UE_API FInterchangeTestFunctionResult FInterchangeTestFunction::Invoke(const TArray<UObject * > & AssetsToTest)
```

[Разбор связанной реализации](symbols-0816.md#sym-815892)

Комментарий исходника

```
Call the test function bound with the held parameter values
```

<a id="sym-816120"></a>

## FInterchangeTestFunction::FParameters::FParameters

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 115 · function

```
FInterchangeTestFunction::FParameters::FParameters(UFunction * InFunction)
```

AST · строки 115–117

```
116 Инициализирует — : Function(InFunction)
117 Пустое тело функции.
```

<a id="sym-816121"></a>

## FInterchangeTestFunction::FParameters::TConstIterator::TConstIterator

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 122 · function

```
FInterchangeTestFunction::FParameters::TConstIterator::TConstIterator(const UFunction * InFunction,bool bIsEnd)
```

AST · строки 122–141

```
124 Если (InFunction)
129   Вызывает check(InFunction->NumParms > 2)
130   Вызывает check(InFunction->ReturnValueOffset != MAX_uint16)
131   Вызывает check(InFunction->ChildProperties)
133   Записывает в Property значение CastField<FProperty>(InFunction->ChildProperties->Next)
134   Записывает в ParamNumber значение bIsEnd ? InFunction->NumParms - 1 : 1
136 Иначе
138   Записывает в Property значение nullptr
139   Записывает в ParamNumber значение 0
```

<a id="sym-816122"></a>

## FInterchangeTestFunction::FParameters::TConstIterator::operator ++

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 143 · function

```
TConstIterator & FInterchangeTestFunction::FParameters::TConstIterator::operator ++()
```

Границы Ctags · строки 143–148

```
145 Записывает в Property значение CastField<FProperty>(Property->Next)
146 Операция — ++ParamNumber
147 Возвращает *this
```

<a id="sym-816123"></a>

## FInterchangeTestFunction::FParameters::TConstIterator::operator *

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 150 · function

```
FProperty * FInterchangeTestFunction::FParameters::TConstIterator::operator *() const
```

AST · строки 150–153

```
152 Возвращает Property
```

<a id="sym-816124"></a>

## FInterchangeTestFunction::FParameters::operator ==

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 155 · function

```
bool FInterchangeTestFunction::FParameters::operator ==(const TConstIterator & A,const TConstIterator & B)
```

Результат определяет оператор == для левого операнда A.ParamNumber и правого операнда B.ParamNumber.

AST · строки 155–155

```
155 Возвращает A.ParamNumber == B.ParamNumber
```

<a id="sym-816125"></a>

## FInterchangeTestFunction::FParameters::operator !=

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 156 · function

```
bool FInterchangeTestFunction::FParameters::operator !=(const TConstIterator & A,const TConstIterator & B)
```

Результат определяет оператор != для левого операнда A.ParamNumber и правого операнда B.ParamNumber.

AST · строки 156–156

```
156 Возвращает A.ParamNumber != B.ParamNumber
```

<a id="sym-816126"></a>

## FInterchangeTestFunction::FParameters::begin

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 163 · function

```
TConstIterator FInterchangeTestFunction::FParameters::begin() const
```

Возвращает результат TConstIterator с аргументами Function, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает TConstIterator(Function, false)
```

<a id="sym-816127"></a>

## FInterchangeTestFunction::FParameters::end

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 164 · function

```
TConstIterator FInterchangeTestFunction::FParameters::end() const
```

Возвращает результат TConstIterator с аргументами Function, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает TConstIterator(Function, true)
```

<a id="sym-816128"></a>

## FInterchangeTestFunction::GetParameters

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestFunction.h, строка 171 · function

```
FParameters FInterchangeTestFunction::GetParameters() const
```

Возвращает результат FParameters с аргументами CheckFunction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает FParameters(CheckFunction)
```

<a id="sym-816129"></a>

## FInterchangeTestPlanPipelineSettings::UpdatePipelines

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestPlanPipelineSettings.h, строка 16 · prototype

```
void FInterchangeTestPlanPipelineSettings::UpdatePipelines(const TArray<UInterchangePipelineBase * > & InPipelines,bool bTransactional=true)
```

[Разбор связанной реализации](symbols-0816.md#sym-815894)

<a id="sym-816130"></a>

## FInterchangeTestPlanPipelineSettings::UpdatePipelines

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestPlanPipelineSettings.h, строка 17 · prototype

```
void FInterchangeTestPlanPipelineSettings::UpdatePipelines(const TArray<TObjectPtr<UInterchangePipelineBase>> & InPipelines,bool bTransactional=true)
```

[Разбор связанной реализации](symbols-0816.md#sym-815895)

<a id="sym-816131"></a>

## FInterchangeTestPlanPipelineSettings::ClearPipelines

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestPlanPipelineSettings.h, строка 19 · prototype

```
void FInterchangeTestPlanPipelineSettings::ClearPipelines(bool bTransactional=true)
```

[Разбор связанной реализации](symbols-0816.md#sym-815896)

<a id="sym-816132"></a>

## FInterchangeTestPlanPipelineSettings::IsUsingOverridePipelineStack

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestPlanPipelineSettings.h, строка 21 · prototype

```
bool FInterchangeTestPlanPipelineSettings::IsUsingOverridePipelineStack() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815897)

<a id="sym-816133"></a>

## FInterchangeTestPlanPipelineSettings::IsUsingModifiedSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestPlanPipelineSettings.h, строка 23 · prototype

```
bool FInterchangeTestPlanPipelineSettings::IsUsingModifiedSettings() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815898)

<a id="sym-816134"></a>

## FInterchangeTestPlanPipelineSettings::CanEditPipelineSettings

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestPlanPipelineSettings.h, строка 25 · prototype

```
bool FInterchangeTestPlanPipelineSettings::CanEditPipelineSettings() const
```

[Разбор связанной реализации](symbols-0816.md#sym-815899)

<a id="sym-816135"></a>

## UInterchangeTestsBlueprintFunctionLibrary::GetPipelinePropertiesAsJSON

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestsBlueprintFunctionLibrary.h, строка 16 · prototype

```
FString UInterchangeTestsBlueprintFunctionLibrary::GetPipelinePropertiesAsJSON(UInterchangePipelineBase * Pipeline)
```

[Разбор связанной реализации](symbols-0816.md#sym-815902)

<a id="sym-816136"></a>

## FInterchangeTestsModule::Get

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestsModule.h, строка 16 · prototype

```
UE_API FInterchangeTestsModule & FInterchangeTestsModule::Get()
```

[Разбор связанной реализации](symbols-0816.md#sym-815907)

<a id="sym-816137"></a>

## FInterchangeTestsModule::IsAvailable

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestsModule.h, строка 17 · prototype

```
UE_API bool FInterchangeTestsModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0816.md#sym-815908)

<a id="sym-816138"></a>

## FInterchangeTestsModule::StartupModule

Plugins/Tests/InterchangeTests/Source/InterchangeTests/Public/InterchangeTestsModule.h, строка 20 · prototype

```
UE_API void FInterchangeTestsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0816.md#sym-815909)

<a id="sym-816139"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(PyAutomationTest,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-816140"></a>

## UPyAutomationTestLibrary::SetIsRunningPyLatentCommand

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 21 · function

```
void UPyAutomationTestLibrary::SetIsRunningPyLatentCommand(bool isRunning)
```

Выполняет присваивание IsRunningPyLatentCommand из isRunning. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в IsRunningPyLatentCommand значение isRunning
```

<a id="sym-816141"></a>

## UPyAutomationTestLibrary::GetIsRunningPyLatentCommand

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 26 · function

```
bool UPyAutomationTestLibrary::GetIsRunningPyLatentCommand()
```

AST · строки 26–29

```
28 Возвращает IsRunningPyLatentCommand
```

<a id="sym-816142"></a>

## UPyAutomationTestLibrary::SetPyLatentCommandTimeout

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 31 · function

```
void UPyAutomationTestLibrary::SetPyLatentCommandTimeout(float Seconds)
```

Выполняет присваивание PyLatentCommandTimeout из Seconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в PyLatentCommandTimeout значение Seconds
```

<a id="sym-816143"></a>

## UPyAutomationTestLibrary::GetPyLatentCommandTimeout

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 36 · function

```
float UPyAutomationTestLibrary::GetPyLatentCommandTimeout()
```

AST · строки 36–39

```
38 Возвращает PyLatentCommandTimeout
```

<a id="sym-816144"></a>

## UPyAutomationTestLibrary::ResetPyLatentCommand

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 41 · function

```
void UPyAutomationTestLibrary::ResetPyLatentCommand()
```

AST · строки 41–45

```
43 Записывает в IsRunningPyLatentCommand значение false
44 Записывает в PyLatentCommandTimeout значение 300.0f
```

<a id="sym-816145"></a>

## CleanUpPythonScheduler

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 48 · function

```
void CleanUpPythonScheduler()
```

AST · строки 48–52

```
51 Вызывает IPythonScriptPlugin::Get()->ExecPythonCommand(TEXT("import unreal;unreal.AutomationScheduler.cleanup()"))
```

<a id="sym-816146"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 54 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FIsRunningPyLatentCommand,float,Timeout)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-816147"></a>

## FIsRunningPyLatentCommand::Update

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 56 · function

```
bool FIsRunningPyLatentCommand::Update()
```

AST · строки 56–72

```
58 Объявляет — float NewTime = FPlatformTime::Seconds();
59 Если (NewTime - StartTime < Timeout)
61   Возвращает !UPyAutomationTestLibrary::GetIsRunningPyLatentCommand()
64 Вызывает UPyAutomationTestLibrary::SetIsRunningPyLatentCommand(false)
65 Объявляет — FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest();
66 Объявляет — const FString ErrMessage = FString::Printf(TEXT("Timeout reached waiting for Python Latent Command after %.2f sec."), Timeout);
67 Вызывает CurrentTest->AddError(ErrMessage)
69 Вызывает CleanUpPythonScheduler()
71 Возвращает true
```

<a id="sym-816148"></a>

## FPythonAutomationTestBase::FPythonAutomationTestBase

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 77 · function

```
FPythonAutomationTestBase::FPythonAutomationTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 77–80

```
78 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
79 Пустое тело функции.
```

<a id="sym-816149"></a>

## FPythonAutomationTestBase::GetTestSourceFileName

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 82 · function

```
FString FPythonAutomationTestBase::GetTestSourceFileName() const
```

AST · строки 82–82

```
82 Возвращает __FILE__
```

<a id="sym-816150"></a>

## FPythonAutomationTestBase::GetTestSourceFileName

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 83 · function

```
FString FPythonAutomationTestBase::GetTestSourceFileName(const FString & InTestName) const
```

AST · строки 83–89

```
87 Объявляет — int Position = InTestName.Find(TEXT(" "));
88 Возвращает InTestName.RightChop(Position+1)
```

<a id="sym-816151"></a>

## FPythonAutomationTestBase::GetTestSourceFileLine

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 91 · function

```
int32 FPythonAutomationTestBase::GetTestSourceFileLine() const
```

AST · строки 91–91

```
91 Возвращает __LINE__
```

<a id="sym-816152"></a>

## FPythonAutomationTestBase::GetTestSourceFileLine

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 92 · function

```
int32 FPythonAutomationTestBase::GetTestSourceFileLine(const FString & InTestName) const
```

AST · строки 92–96

```
95 Возвращает 0
```

<a id="sym-816153"></a>

## FPythonAutomationTestBase::BeautifyPath

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 99 · function

```
FString FPythonAutomationTestBase::BeautifyPath(FString Path)
```

AST · строки 99–105

```
101 Объявляет — int Position = Path.Find(TEXT("/Python/"), ESearchCase::CaseSensitive, ESearchDir::FromEnd);
102 Если (Position > 0)
102   Обновляет Position операцией += с 8
104 Возвращает Path.LeftChop(3).RightChop(Position).Replace(TEXT("/"), TEXT("."), ESearchCase::CaseSensitive)
```

<a id="sym-816154"></a>

## FPythonAutomationTestBase::SetTestContext

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 107 · function

```
void FPythonAutomationTestBase::SetTestContext(FString Context)
```

AST · строки 107–110

```
109 Записывает в TestParameterContext значение BeautifyPath(Context)
```

<a id="sym-816155"></a>

## FPythonAutomationTestBase::SearchForPythonTests

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 117 · function

```
void FPythonAutomationTestBase::SearchForPythonTests(const FString & ModuleName,const FString & ModuleSearchPath,TArray<FString> & OutBeautifiedNames,TArray<FString> & OutFileNames)
```

AST · строки 117–134

```
119 Объявляет — TArray<FString> FilesInDirectory;
121 Вызывает IFileManager::Get().FindFilesRecursive(FilesInDirectory, *ModuleSearchPath, TEXT("test_*.py"), true, false)
124 Перебор — for (const FString& Filename : FilesInDirectory)
127   Если (Filename.Contains(TEXT("/site-packages/")))
129     Переходит к следующей итерации — continue;
131   Вызывает OutBeautifiedNames.Add(ModuleName + TEXT(".") + BeautifyPath(Filename))
132   Вызывает OutFileNames.Add(Filename)
```

<a id="sym-816156"></a>

## FPythonAutomationTest::GetTests

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 146 · function

```
IMPLEMENT_CUSTOM_COMPLEX_AUTOMATION_TEST (FPythonAutomationTest,FPythonAutomationTestBase,"Editor.Python",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FPythonAutomationTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 146–168

```
151 Объявляет — const FString PythonTestsDir = FPaths::Combine( FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()), TEXT("Python"));
155 Вызывает SearchForPythonTests(FApp::GetProjectName(), PythonTestsDir, OutBeautifiedNames, OutTestCommands)
159 Объявляет — TArray<TSharedRef<IPlugin>> EnabledPlugins = IPluginManager::Get().GetEnabledPlugins();
160 Перебор — for (const TSharedRef<IPlugin>& Plugin : EnabledPlugins)
162   Объявляет — const FString PluginContentDir = FPaths::Combine( FPaths::ConvertRelativePathToFull(Plugin->GetContentDir()), TEXT("Python"));
166   Вызывает SearchForPythonTests(Plugin->GetName(), PluginContentDir, OutBeautifiedNames, OutTestCommands)
```

<a id="sym-816157"></a>

## FPythonAutomationTest::RunTest

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTest.cpp, строка 170 · function

```
bool FPythonAutomationTest::RunTest(const FString & Parameters)
```

AST · строки 170–193

```
172 Объявляет — bool Result = false;
174 Если (IPythonScriptPlugin::Get()->IsPythonAvailable())
176   Вызывает UPyAutomationTestLibrary::ResetPyLatentCommand()
177   Вызывает CleanUpPythonScheduler()
179   Объявляет — FPythonCommandEx PythonCommand;
180   Записывает в PythonCommand.Command значение *FString::Printf(TEXT("\"%s\""), *Parameters)
181   Записывает в PythonCommand.ExecutionMode значение EPythonCommandExecutionMode::ExecuteFile
182   Записывает в Result значение IPythonScriptPlugin::Get()->ExecPythonCommandEx(PythonCommand)
184   Объявляет — float Timout = UPyAutomationTestLibrary::GetPyLatentCommandTimeout();
185   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FIsRunningPyLatentCommand(Timout))
187 Иначе
189   Вызывает AddError(TEXT("Python plugin is not available."))
192 Возвращает Result
```

<a id="sym-816158"></a>

## IMPLEMENT_MODULE

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Private/PythonAutomationTestModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FPythonAutomationTestModule,PythonAutomationTest)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-816159"></a>

## UPyAutomationTestLibrary::SetIsRunningPyLatentCommand

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Public/PythonAutomationTest.h, строка 18 · prototype

```
UE_API void UPyAutomationTestLibrary::SetIsRunningPyLatentCommand(bool isRunning)
```

[Разбор связанной реализации](symbols-0817.md#sym-816140)

<a id="sym-816160"></a>

## UPyAutomationTestLibrary::GetIsRunningPyLatentCommand

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Public/PythonAutomationTest.h, строка 21 · prototype

```
UE_API bool UPyAutomationTestLibrary::GetIsRunningPyLatentCommand()
```

[Разбор связанной реализации](symbols-0817.md#sym-816141)

<a id="sym-816161"></a>

## UPyAutomationTestLibrary::SetPyLatentCommandTimeout

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Public/PythonAutomationTest.h, строка 24 · prototype

```
UE_API void UPyAutomationTestLibrary::SetPyLatentCommandTimeout(float Seconds)
```

[Разбор связанной реализации](symbols-0817.md#sym-816142)

<a id="sym-816162"></a>

## UPyAutomationTestLibrary::GetPyLatentCommandTimeout

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Public/PythonAutomationTest.h, строка 27 · prototype

```
UE_API float UPyAutomationTestLibrary::GetPyLatentCommandTimeout()
```

[Разбор связанной реализации](symbols-0817.md#sym-816143)

<a id="sym-816163"></a>

## UPyAutomationTestLibrary::ResetPyLatentCommand

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/Public/PythonAutomationTest.h, строка 30 · prototype

```
UE_API void UPyAutomationTestLibrary::ResetPyLatentCommand()
```

[Разбор связанной реализации](symbols-0817.md#sym-816144)

<a id="sym-816164"></a>

## DESCRIPTOR_RANGE_HEAP_DECL_SRV

Plugins/Tests/RHITests/Shaders/Private/TestDescriptorRange.usf, строка 8 · prototype

```
Texture2D<float4> DESCRIPTOR_RANGE_HEAP_DECL_SRV(Buffer<float4>)
```

[Одноимённые определения макроса](macros.md#macro-464)

<a id="sym-816165"></a>

## TestTextureToAtlasCommon

Plugins/Tests/RHITests/Shaders/Private/TestFillTexture.usf, строка 48 · function

```
float4 TestTextureToAtlasCommon(uint2 PixelPositionInt)
```

AST · строки 48–70

```
50 Объявляет — uint2 TexelCoords = 0;
52 Объявляет — uint MipIndex = firstbithigh(PixelPositionInt.y + (1U << MipBiasMipNumsViewport.x));
53 Объявляет — uint PixelStartMipY = (1U << (MipIndex - MipBiasMipNumsViewport.x)) - 1;
54 Записывает в TexelCoords.y значение PixelPositionInt.y - PixelStartMipY
56 Объявляет — uint MipWidth = 1U << MipIndex;
57 Объявляет — uint SliceIndex = PixelPositionInt.x / MipWidth;
58 Записывает в TexelCoords.x значение (PixelPositionInt.x % MipWidth)
60 Объявляет — uint TextureMipIndex = (MipBiasMipNumsViewport.y > 1) ? MipBiasMipNumsViewport.y - 1 - MipIndex : 0;
62 Объявляет — uint4 LoadCoords = uint4(TexelCoords.xy, SliceIndex, TextureMipIndex);
63 Ветка препроцессора — #if SRC_TYPE == 0
64   Объявляет — float4 TextureResult = SrcResource.Load(LoadCoords.xyw);
65   Ветка препроцессора — #else
66     Объявляет — float4 TextureResult = SrcResource.Load(LoadCoords.xyzw);
69 Возвращает TextureResult
```

<a id="sym-816166"></a>

## MESH_SHADER_WRITE_VERTEX

Plugins/Tests/RHITests/Shaders/Private/TestShaderBundle.usf, строка 52 · prototype

```
MESH_SHADER_WRITE_VERTEX(GroupThreadID,Vert)
```

[Одноимённые определения макроса](macros.md#macro-1542)

<a id="sym-816167"></a>

## FRHIAllocatorTests::Test_LockBuffer16ByteAlignment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIAllocatorTests.cpp, строка 5 · function

```
bool FRHIAllocatorTests::Test_LockBuffer16ByteAlignment(FRHICommandListImmediate & RHICmdList)
```

AST · строки 5–52

```
7 Объявляет — bool bSucceeded = true;
9 Объявляет — const uint32 InAlignment = 0;
10 Объявляет — const uint32 ExpectedOutAlignment = 16;
12 Объявляет — const TArray<EBufferUsageFlags> InUsageFlags = { EBufferUsageFlags::Dynamic, EBufferUsageFlags::Static, EBufferUsageFlags::Volatile };
19 Объявляет — const TArray<const TCHAR*> UsageFlagNames = { TEXT("Dynamic"), TEXT("Static"), TEXT("Volatile") };
26 Объявляет — const int32 NumTests = InUsageFlags.Num();
27 Цикл — for (int32 TestIdx = 0; TestIdx < NumTests; ++TestIdx)
29   Объявляет — EBufferUsageFlags Flags = InUsageFlags[TestIdx];
30   Объявляет — const FRHIBufferCreateDesc TestBufferCreateDesc = FRHIBufferCreateDesc::Create(TEXT("TestLockBuffer16ByteAlignment"), uint32(sizeof(FVector4f) * 5), InAlignment, Flags | EBufferUsageFlags::VertexBuffer) .SetInitialState(ERHIAccess::CopyDest);
34   Объявляет — const FBufferRHIRef TestBuffer = RHICmdList.CreateBuffer(TestBufferCreateDesc);
36   Объявляет — uintptr_t MappedAddr = (uintptr_t)RHICmdList.LockBuffer(TestBuffer, 0, sizeof(FVector4f) * 5, RLM_WriteOnly);
37   Объявляет — bool bResult = (MappedAddr % ExpectedOutAlignment) == 0;
39   Если (!bResult)
41     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Test_LockBuffer16ByteAlignment\" (%ls)", UsageFlagNames[TestIdx])
43   Иначе
45     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"Test_LockBuffer16ByteAlignment\" (%ls)", UsageFlagNames[TestIdx])
48   Вызывает RHICmdList.UnlockBuffer(TestBuffer)
49   Обновляет bSucceeded операцией &= с bResult
51 Возвращает bSucceeded
```

<a id="sym-816168"></a>

## IsDescriptorTypeMaskSupported

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 16 · function

```
bool IsDescriptorTypeMaskSupported(ERHIDescriptorTypeMask TypeMask)
```

AST · строки 16–27

```
18 Перебор — for (ERHIDescriptorTypeMask SupportedGroup : GRHIGlobals.DescriptorTypeGroups)
20   Если (EnumHasAllFlags(SupportedGroup, TypeMask))
22     Возвращает true
26 Возвращает false
```

<a id="sym-816169"></a>

## RHIBindlessTests::Test_ResourceCollection

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 29 · function

```
bool RHIBindlessTests::Test_ResourceCollection(FRHICommandListImmediate & RHICmdList)
```

AST · строки 29–88

```
31 Если (!GRHIGlobals.bSupportsBindless || !IsBindlessEnabledForAnyGraphics(FShaderPlatformConfig::GetBindlessConfiguration(GMaxRHIShaderPlatform)))
33   Возвращает true
36 Объявляет — const uint32 BufferContents[] = { 1, 2, 3, 4 };
37 Объявляет — const uint32 TextureContents[] = { 1 };
39 Объявляет — const FRHIBufferCreateDesc BufferDesc = FRHIBufferCreateDesc::CreateByteAddress(TEXT("ResourceCollection_Buffer"), sizeof(BufferContents), sizeof(BufferContents[0])) .SetInitialState(ERHIAccess::SRVMask) .SetInitActionInitializer();
43 Объявляет — TRHIBufferInitializer<uint32> BufferInitializer = RHICmdList.CreateBufferInitializer(BufferDesc);
45 Вызывает BufferInitializer.WriteArray(MakeConstArrayView(BufferContents))
47 Объявляет — FBufferRHIRef TestBuffer = BufferInitializer.Finalize();
49 Объявляет — FRHIViewDesc::FBufferSRV::FInitializer BufferSRVDesc = FRHIViewDesc::CreateBufferSRV().SetType(FRHIViewDesc::EBufferType::Raw);
50 Объявляет — FShaderResourceViewRHIRef BufferSRV = RHICmdList.CreateShaderResourceView(TestBuffer, BufferSRVDesc);
52 Объявляет — const FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("ResourceCollection_Texture"), 1, 1, PF_R32_UINT) .SetInitialState(ERHIAccess::SRVMask) .SetInitActionInitializer();
56 Объявляет — FRHITextureInitializer TextureInitializer = RHICmdList.CreateTextureInitializer(TextureDesc);
58 Вызывает TextureInitializer.GetTexture2DSubresource(0).WriteData(&TextureContents[0], sizeof(TextureContents))
60 Объявляет — FTextureRHIRef TestTexture = TextureInitializer.Finalize();
64 Объявляет — FRHIResourceCollectionRef EmptyCollection = RHICmdList.CreateResourceCollection({});
69 Объявляет — TArray<FRHIResourceCollectionMember> Members;
70 Вызывает Members.Emplace(BufferSRV.GetReference())
71 Вызывает Members.Emplace(TestTexture.GetReference())
73 Объявляет — FRHIResourceCollectionRef ResourceCollection = RHICmdList.CreateResourceCollection(Members);
78 Объявляет — TArray<FRHIResourceCollectionMember> Members;
79 Вызывает Members.Emplace(BufferSRV.GetReference())
80 Вызывает Members.Emplace(TestTexture.GetReference())
82 Объявляет — FRHIResourceCollectionRef ResourceCollection = RHICmdList.CreateResourceCollection(Members);
84 Вызывает RHICmdList.UpdateResourceCollection(ResourceCollection, 0, Members)
87 Возвращает true
```

<a id="sym-816170"></a>

## FDescriptorRangeTestCS::ShouldCompilePermutation

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 98 · function

```
bool FDescriptorRangeTestCS::ShouldCompilePermutation(const FShaderPermutationParameters & Parameters)
```

AST · строки 98–102

```
100 Возвращает IsBindlessEnabledForAnyGraphics(FShaderPlatformConfig::GetBindlessConfiguration(Parameters.Platform)) && FDataDrivenShaderPlatformInfo::GetSupportsDescriptorRange(Parameters.Platform)
```

<a id="sym-816171"></a>

## FDescriptorRangeTestCS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 104 · function

```
void FDescriptorRangeTestCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 104–110

```
106 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
107 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), ThreadGroupSizeX)
108 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_Y"), ThreadGroupSizeY)
109 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_SupportsMinimalBindless)
```

<a id="sym-816172"></a>

## SupportsDescriptorRangeTests

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 113 · function

```
bool SupportsDescriptorRangeTests()
```

AST · строки 113–118

```
115 Возвращает GRHIGlobals.bSupportsBindless && GRHIGlobals.bSupportsDescriptorRange && IsBindlessEnabledForAnyGraphics(FShaderPlatformConfig::GetBindlessConfiguration(GMaxRHIShaderPlatform))
```

<a id="sym-816173"></a>

## CreateColorTextureAndSRV

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 121 · function

```
void CreateColorTextureAndSRV(FRHICommandListBase & RHICmdList,FColor Color,FTextureRHIRef & OutTexture,FShaderResourceViewRHIRef & OutSRV)
```

AST · строки 121–140

```
123 Объявляет — const FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("Test_DescriptorRange"), 1, 1, PF_R8G8B8A8) .SetInitialState(ERHIAccess::SRVCompute) .SetInitActionInitializer();
128 Объявляет — uint32 PackedColor = Color.ToPackedABGR();
129 Объявляет — FRHITextureInitializer Initializer = RHICmdList.CreateTextureInitializer(TextureDesc);
130 Вызывает Initializer.GetTexture2DSubresource(0).WriteData(&PackedColor, sizeof(PackedColor))
131 Записывает в OutTexture значение Initializer.Finalize()
133 Объявляет — const FRHIViewDesc::FTextureSRV::FInitializer SRVInit = FRHIViewDesc::CreateTextureSRV() .SetDimension(TextureDesc.Dimension) .SetFormat(PF_R8G8B8A8) .SetMipRange(0, 1);
139 Записывает в OutSRV значение RHICmdList.CreateShaderResourceView(OutTexture, SRVInit)
```

<a id="sym-816174"></a>

## CreateColorTextureSRVResources

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 143 · function

```
void CreateColorTextureSRVResources(FRHICommandListBase & RHICmdList,TConstArrayView<FColor> Colors,TArray<FTextureRHIRef> & OutTextures,TArray<FShaderResourceViewRHIRef> & OutSRVs,TArray<FRHIDescriptorResource> & OutResources)
```

AST · строки 143–159

```
150 Цикл — for (int32 Index = 0; Index < Colors.Num(); Index++)
152   Объявляет — FTextureRHIRef Texture;
153   Объявляет — FShaderResourceViewRHIRef SRV;
154   Вызывает CreateColorTextureAndSRV(RHICmdList, Colors[Index], Texture, SRV)
155   Вызывает OutResources.Emplace(SRV.GetReference())
156   Вызывает OutTextures.Emplace(MoveTemp(Texture))
157   Вызывает OutSRVs.Emplace(MoveTemp(SRV))
```

<a id="sym-816175"></a>

## ReadbackAndVerifyColors

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 162 · function

```
bool ReadbackAndVerifyColors(FRHICommandListImmediate & RHICmdList,FRHIBuffer * OutputBuffer,uint32 OutputBufferSize,int32 NumElements,TConstArrayView<FLinearColor> ExpectedColors,const TCHAR * TestName)
```

AST · строки 162–205

```
170 Объявляет — FRHIGPUBufferReadback OutputBufferReadback(TEXT("OutputUAVReadback"));
171 Вызывает OutputBufferReadback.EnqueueCopy(RHICmdList, OutputBuffer, OutputBufferSize)
173 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
175 Объявляет — bool bExpectedResult = true;
178 Объявляет — const FLinearColor* OutputData = reinterpret_cast<const FLinearColor*>(OutputBufferReadback.Lock(OutputBufferSize));
179 Цикл — for (int32 Index = 0; Index < NumElements; Index++)
181   Объявляет — const FLinearColor& ExpectedColor = ExpectedColors[Index];
182   Объявляет — const FLinearColor& ActualColor = OutputData[Index];
184   Если (ExpectedColor != ActualColor)
186     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"%ls\"\n\nIndex: %d;" " Expected Data: (%.2f, %.2f, %.2f, %.2f); Actual Data: (%.2f, %.2f, %.2f, %.2f);", TestName, Index, ExpectedColor.R, ExpectedColor.G, ExpectedColor.B, ExpectedColor.A, ActualColor.R, ActualColor.G, ActualColor.B, ActualColor.A)
192     Записывает в bExpectedResult значение false
193     Выходит из ближайшего цикла или switch — break;
196 Вызывает OutputBufferReadback.Unlock()
198 Если (bExpectedResult)
200   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"%ls\"", TestName)
204 Возвращает bExpectedResult
```

<a id="sym-816176"></a>

## FDescriptorRangeFillFromTexturesCS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 211 · prototype

```
FDescriptorRangeFillFromTexturesCS::DECLARE_GLOBAL_SHADER(FDescriptorRangeFillFromTexturesCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816177"></a>

## FDescriptorRangeFillFromTexturesCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 212 · prototype

```
FDescriptorRangeFillFromTexturesCS::SHADER_USE_PARAMETER_STRUCT(FDescriptorRangeFillFromTexturesCS,FDescriptorRangeTestCS)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-816178"></a>

## DispatchAndVerifyDescriptorRange

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 221 · function

```
bool DispatchAndVerifyDescriptorRange(FRHICommandListImmediate & RHICmdList,FDescriptorRangeRHIRef & DescriptorRange,int32 NumResources,TConstArrayView<FLinearColor> ExpectedColors,const TCHAR * TestName)
```

AST · строки 221–254

```
228 Объявляет — FRHIBufferCreateDesc OutputBufferDesc = FRHIBufferCreateDesc::CreateStructured<FLinearColor>(TEXT("OutputUAV"), NumResources) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute);
232 Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer(OutputBufferDesc);
234 Объявляет — FUnorderedAccessViewRHIRef OutputUAV = RHICmdList.CreateUnorderedAccessView( OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Structured) .SetStride(OutputBufferDesc.Stride).SetNumElements(NumResources) );
242 Объявляет — TShaderMapRef<FDescriptorRangeFillFromTexturesCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
243 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp<uint32>(NumResources, FDescriptorRangeFillFromTexturesCS::ThreadGroupSizeX);
245 Объявляет — FDescriptorRangeFillFromTexturesCS::FParameters Parameters;
246 Записывает в Parameters.OutputUAV значение OutputUAV
247 Записывает в Parameters.DescriptorRange значение DescriptorRange
249 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(NumThreadGroups, 1, 1))
250 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
253 Возвращает ReadbackAndVerifyColors(RHICmdList, OutputBuffer, OutputBufferDesc.Size, NumResources, ExpectedColors, TestName)
```

<a id="sym-816179"></a>

## RHIBindlessTests::Test_DescriptorRange_SRV

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 258 · function

```
bool RHIBindlessTests::Test_DescriptorRange_SRV(FRHICommandListImmediate & RHICmdList)
```

AST · строки 258–292

```
260 Если (!SupportsDescriptorRangeTests())
262   Возвращает true
265 Объявляет — const FColor TextureColors[] = { FColor::White, FColor::Black, FColor::Red, FColor::Green, FColor::Blue, FColor::Yellow };
266 Объявляет — constexpr int32 NumResources = UE_ARRAY_COUNT(TextureColors);
268 Объявляет — TArray<FTextureRHIRef> Textures;
269 Объявляет — TArray<FShaderResourceViewRHIRef> SRVs;
270 Объявляет — TArray<FRHIDescriptorResource> Resources;
272 Вызывает CreateColorTextureSRVResources(RHICmdList, TextureColors, Textures, SRVs, Resources)
274 Объявляет — FRHIDescriptorRangeDesc RangeDesc;
275 Записывает в RangeDesc.Count значение NumResources
276 Записывает в RangeDesc.TypeMask значение ERHIDescriptorTypeMask::SRV
278 Объявляет — FDescriptorRangeRHIRef DescriptorRange = RHICmdList.CreateDescriptorRange(RangeDesc, Resources);
279 Если (!DescriptorRange)
281   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Failed to allocate RHI Descriptor Range.")
282   Возвращает false
285 Объявляет — TArray<FLinearColor> ExpectedColors;
286 Цикл — for (int32 Index = 0; Index < NumResources; Index++)
288   Вызывает ExpectedColors.Emplace(FLinearColor(TextureColors[Index]))
291 Возвращает DispatchAndVerifyDescriptorRange(RHICmdList, DescriptorRange, NumResources, ExpectedColors, TEXT("Descriptor Range SRV"))
```

<a id="sym-816180"></a>

## RHIBindlessTests::Test_DescriptorRange_UpdateWithOffset

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 296 · function

```
bool RHIBindlessTests::Test_DescriptorRange_UpdateWithOffset(FRHICommandListImmediate & RHICmdList)
```

AST · строки 296–356

```
298 Если (!SupportsDescriptorRangeTests())
300   Возвращает true
303 Объявляет — const FColor InitialColor = FColor::White;
304 Объявляет — const FColor UpdatedColors[] = { FColor::Red, FColor::Green, FColor::Blue };
306 Объявляет — constexpr int32 NumSlots = 6;
307 Объявляет — constexpr int32 UpdateStartIndex = 2;
308 Объявляет — constexpr int32 NumUpdated = UE_ARRAY_COUNT(UpdatedColors);
311 Объявляет — TArray<FColor> InitialColors;
312 Вызывает InitialColors.SetNum(NumSlots)
313 Перебор — for (FColor& Color : InitialColors)
313   Записывает в Color значение InitialColor
315 Объявляет — TArray<FTextureRHIRef> Textures;
316 Объявляет — TArray<FShaderResourceViewRHIRef> SRVs;
317 Объявляет — TArray<FRHIDescriptorResource> Resources;
319 Вызывает CreateColorTextureSRVResources(RHICmdList, InitialColors, Textures, SRVs, Resources)
321 Объявляет — FRHIDescriptorRangeDesc RangeDesc;
322 Записывает в RangeDesc.Count значение NumSlots
323 Записывает в RangeDesc.TypeMask значение ERHIDescriptorTypeMask::SRV
325 Объявляет — FDescriptorRangeRHIRef DescriptorRange = RHICmdList.CreateDescriptorRange(RangeDesc, Resources);
326 Если (!DescriptorRange)
328   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Failed to allocate RHI Descriptor Range.")
329   Возвращает false
333 Объявляет — TArray<FTextureRHIRef> UpdatedTextures;
334 Объявляет — TArray<FShaderResourceViewRHIRef> UpdatedSRVs;
335 Объявляет — TArray<FRHIDescriptorResource> UpdatedResources;
337 Вызывает CreateColorTextureSRVResources(RHICmdList, UpdatedColors, UpdatedTextures, UpdatedSRVs, UpdatedResources)
339 Вызывает RHICmdList.UpdateDescriptorRange(DescriptorRange, UpdateStartIndex, UpdatedResources)
342 Объявляет — TArray<FLinearColor> ExpectedColors;
343 Цикл — for (int32 Index = 0; Index < NumSlots; Index++)
345   Если (Index >= UpdateStartIndex && Index < UpdateStartIndex + NumUpdated)
347     Вызывает ExpectedColors.Emplace(FLinearColor(UpdatedColors[Index - UpdateStartIndex]))
349   Иначе
351     Вызывает ExpectedColors.Emplace(FLinearColor(InitialColor))
355 Возвращает DispatchAndVerifyDescriptorRange(RHICmdList, DescriptorRange, NumSlots, ExpectedColors, TEXT("Descriptor Range Update With Offset"))
```

<a id="sym-816181"></a>

## FDescriptorRangeWriteToUAVsCS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 360 · prototype

```
FDescriptorRangeWriteToUAVsCS::DECLARE_GLOBAL_SHADER(FDescriptorRangeWriteToUAVsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816182"></a>

## FDescriptorRangeWriteToUAVsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 361 · prototype

```
FDescriptorRangeWriteToUAVsCS::SHADER_USE_PARAMETER_STRUCT(FDescriptorRangeWriteToUAVsCS,FDescriptorRangeTestCS)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-816183"></a>

## RHIBindlessTests::Test_DescriptorRange_UAV

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 371 · function

```
bool RHIBindlessTests::Test_DescriptorRange_UAV(FRHICommandListImmediate & RHICmdList)
```

AST · строки 371–497

```
373 Если (!SupportsDescriptorRangeTests())
375   Возвращает true
378 Объявляет — constexpr int32 NumResources = 4;
380 Объявляет — const FLinearColor InputValues[NumResources] = { FLinearColor(1.0f, 0.0f, 0.0f, 1.0f), FLinearColor(0.0f, 1.0f, 0.0f, 1.0f), FLinearColor(0.0f, 0.0f, 1.0f, 1.0f), FLinearColor(1.0f, 1.0f, 0.0f, 1.0f), };
389 Объявляет — FRHIBufferCreateDesc InputBufferDesc = FRHIBufferCreateDesc::CreateStructured<FLinearColor>(TEXT("InputSRV"), NumResources) .SetInitialState(ERHIAccess::SRVCompute) .SetInitActionInitializer();
393 Объявляет — TRHIBufferInitializer<FLinearColor> InputInitializer = RHICmdList.CreateBufferInitializer(InputBufferDesc);
395 Вызывает InputInitializer.WriteArray(MakeConstArrayView(InputValues))
397 Объявляет — FBufferRHIRef InputBuffer = InputInitializer.Finalize();
399 Объявляет — FShaderResourceViewRHIRef InputSRV = RHICmdList.CreateShaderResourceView( InputBuffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Structured) .SetStride(sizeof(FLinearColor)).SetNumElements(NumResources) );
407 Объявляет — TArray<FBufferRHIRef> OutputBuffers;
408 Объявляет — TArray<FUnorderedAccessViewRHIRef> OutputUAVs;
409 Объявляет — TArray<FRHIDescriptorResource> Resources;
411 Цикл — for (int32 Index = 0; Index < NumResources; Index++)
413   Объявляет — FRHIBufferCreateDesc OutputBufferDesc = FRHIBufferCreateDesc::CreateStructured<FLinearColor>(TEXT("UAVRangeOutput"), 1) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute);
417   Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer(OutputBufferDesc);
419   Объявляет — FUnorderedAccessViewRHIRef OutputUAV = RHICmdList.CreateUnorderedAccessView( OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Structured) .SetStride(sizeof(FLinearColor)).SetNumElements(1) );
426   Вызывает Resources.Emplace(OutputUAV.GetReference())
427   Вызывает OutputBuffers.Emplace(MoveTemp(OutputBuffer))
428   Вызывает OutputUAVs.Emplace(MoveTemp(OutputUAV))
431 Объявляет — FRHIDescriptorRangeDesc RangeDesc;
432 Записывает в RangeDesc.Count значение NumResources
433 Записывает в RangeDesc.TypeMask значение ERHIDescriptorTypeMask::UAV
435 Объявляет — FDescriptorRangeRHIRef DescriptorRange = RHICmdList.CreateDescriptorRange(RangeDesc, Resources);
436 Если (!DescriptorRange)
438   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Failed to allocate RHI Descriptor Range for UAVs.")
439   Возвращает false
444 Объявляет — TShaderMapRef<FDescriptorRangeWriteToUAVsCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
446 Объявляет — FDescriptorRangeWriteToUAVsCS::FParameters Parameters;
447 Записывает в Parameters.InputSRV значение InputSRV
448 Записывает в Parameters.DescriptorRange значение DescriptorRange
450 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(NumResources, 1, 1))
452 Перебор — for (const FUnorderedAccessViewRHIRef& UAV : OutputUAVs)
454   Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
458 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
461 Объявляет — bool bExpectedResult = true;
463 Цикл — for (int32 Index = 0; Index < NumResources; Index++)
465   Объявляет — FRHIGPUBufferReadback Readback(TEXT("UAVRangeReadback"));
466   Вызывает Readback.EnqueueCopy(RHICmdList, OutputBuffers[Index], sizeof(FLinearColor))
467   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
469   Объявляет — const FLinearColor* OutputData = reinterpret_cast<const FLinearColor*>(Readback.Lock(sizeof(FLinearColor)));
470   Объявляет — const FLinearColor& ExpectedColor = InputValues[Index];
471   Объявляет — const FLinearColor& ActualColor = *OutputData;
473   Если (ExpectedColor != ActualColor)
475     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Descriptor Range UAV\"\n\nIndex: %d;" " Expected Data: (%.2f, %.2f, %.2f, %.2f); Actual Data: (%.2f, %.2f, %.2f, %.2f);", Index, ExpectedColor.R, ExpectedColor.G, ExpectedColor.B, ExpectedColor.A, ActualColor.R, ActualColor.G, ActualColor.B, ActualColor.A)
481     Записывает в bExpectedResult значение false
483   Вызывает Readback.Unlock()
485   Если (!bExpectedResult)
487     Выходит из ближайшего цикла или switch — break;
491 Если (bExpectedResult)
493   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"Descriptor Range UAV\"")
496 Возвращает bExpectedResult
```

<a id="sym-816184"></a>

## FDescriptorRangeReadSRVsWriteUAVCS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 501 · prototype

```
FDescriptorRangeReadSRVsWriteUAVCS::DECLARE_GLOBAL_SHADER(FDescriptorRangeReadSRVsWriteUAVCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816185"></a>

## FDescriptorRangeReadSRVsWriteUAVCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 502 · prototype

```
FDescriptorRangeReadSRVsWriteUAVCS::SHADER_USE_PARAMETER_STRUCT(FDescriptorRangeReadSRVsWriteUAVCS,FDescriptorRangeTestCS)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-816186"></a>

## RHIBindlessTests::Test_DescriptorRange_SRV_And_UAV

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 512 · function

```
bool RHIBindlessTests::Test_DescriptorRange_SRV_And_UAV(FRHICommandListImmediate & RHICmdList)
```

AST · строки 512–584

```
514 Если (!SupportsDescriptorRangeTests())
516   Возвращает true
519 Если (!IsDescriptorTypeMaskSupported(ERHIDescriptorTypeMask::SRV | ERHIDescriptorTypeMask::UAV))
521   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "SRV+UAV Descriptor Range is not supported on this platform. Skipping test.")
522   Возвращает true
527 Объявляет — const FColor TextureColors[] = { FColor::Red, FColor::Green, FColor::Blue, FColor::Yellow };
528 Объявляет — constexpr int32 NumTextures = UE_ARRAY_COUNT(TextureColors);
529 Объявляет — constexpr int32 NumResources = 1 + NumTextures;
532 Объявляет — FRHIBufferCreateDesc OutputBufferDesc = FRHIBufferCreateDesc::CreateStructured<FLinearColor>(TEXT("SRVAndUAVRangeOutput"), NumTextures) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute);
536 Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer(OutputBufferDesc);
538 Объявляет — FUnorderedAccessViewRHIRef OutputUAV = RHICmdList.CreateUnorderedAccessView( OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Structured) .SetStride(sizeof(FLinearColor)).SetNumElements(NumTextures) );
546 Объявляет — TArray<FTextureRHIRef> Textures;
547 Объявляет — TArray<FShaderResourceViewRHIRef> SRVs;
548 Объявляет — TArray<FRHIDescriptorResource> Resources;
550 Вызывает Resources.Emplace(OutputUAV.GetReference())
552 Вызывает CreateColorTextureSRVResources(RHICmdList, TextureColors, Textures, SRVs, Resources)
554 Объявляет — FRHIDescriptorRangeDesc RangeDesc;
555 Записывает в RangeDesc.Count значение NumResources
556 Записывает в RangeDesc.TypeMask значение ERHIDescriptorTypeMask::SRV | ERHIDescriptorTypeMask::UAV
558 Объявляет — FDescriptorRangeRHIRef DescriptorRange = RHICmdList.CreateDescriptorRange(RangeDesc, Resources);
559 Если (!DescriptorRange)
561   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Unable to allocate RHI Descriptor Range for SRV+UAV.")
562   Возвращает false
567 Объявляет — TShaderMapRef<FDescriptorRangeReadSRVsWriteUAVCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
569 Объявляет — FDescriptorRangeReadSRVsWriteUAVCS::FParameters Parameters;
570 Записывает в Parameters.DescriptorRange значение DescriptorRange
572 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(NumTextures, 1, 1))
574 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
577 Объявляет — TArray<FLinearColor> ExpectedColors;
578 Цикл — for (int32 Index = 0; Index < NumTextures; Index++)
580   Вызывает ExpectedColors.Emplace(FLinearColor(TextureColors[Index]))
583 Возвращает ReadbackAndVerifyColors(RHICmdList, OutputBuffer, OutputBufferDesc.Size, NumTextures, ExpectedColors, TEXT("Descriptor Range SRV And UAV"))
```

<a id="sym-816187"></a>

## FDescriptorRangeFillFromMixedResourcesCS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 588 · prototype

```
FDescriptorRangeFillFromMixedResourcesCS::DECLARE_GLOBAL_SHADER(FDescriptorRangeFillFromMixedResourcesCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816188"></a>

## FDescriptorRangeFillFromMixedResourcesCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 589 · prototype

```
FDescriptorRangeFillFromMixedResourcesCS::SHADER_USE_PARAMETER_STRUCT(FDescriptorRangeFillFromMixedResourcesCS,FDescriptorRangeTestCS)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-816189"></a>

## RHIBindlessTests::Test_DescriptorRange_MixedResourceTypes

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 599 · function

```
bool RHIBindlessTests::Test_DescriptorRange_MixedResourceTypes(FRHICommandListImmediate & RHICmdList)
```

AST · строки 599–699

```
601 Если (!SupportsDescriptorRangeTests())
603   Возвращает true
608 Объявляет — const FColor Colors[] = { FColor::Red, FColor::Green, FColor::Blue, FColor::Yellow };
609 Объявляет — constexpr int32 NumPairs = UE_ARRAY_COUNT(Colors);
610 Объявляет — constexpr int32 NumResources = NumPairs * 2;
612 Объявляет — TArray<FTextureRHIRef> Textures;
613 Объявляет — TArray<FShaderResourceViewRHIRef> TextureSRVs;
614 Объявляет — TArray<FBufferRHIRef> Buffers;
615 Объявляет — TArray<FShaderResourceViewRHIRef> BufferSRVs;
616 Объявляет — TArray<FRHIDescriptorResource> Resources;
618 Цикл — for (int32 Index = 0; Index < NumPairs; Index++)
621   Объявляет — FTextureRHIRef Texture;
622   Объявляет — FShaderResourceViewRHIRef TextureSRV;
623   Вызывает CreateColorTextureAndSRV(RHICmdList, Colors[Index], Texture, TextureSRV)
626   Объявляет — FLinearColor BufferColor(Colors[Index]);
627   Объявляет — FRHIBufferCreateDesc BufferDesc = FRHIBufferCreateDesc::Create(TEXT("MixedRangeBuffer"), sizeof(FLinearColor), sizeof(FLinearColor), EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVCompute) .SetInitActionInitializer();
631   Объявляет — TRHIBufferInitializer<FLinearColor> BufferInitializer = RHICmdList.CreateBufferInitializer(BufferDesc);
633   Вызывает BufferInitializer.WriteData(&BufferColor, sizeof(BufferColor))
635   Объявляет — FBufferRHIRef Buffer = BufferInitializer.Finalize();
637   Объявляет — FShaderResourceViewRHIRef BufferSRV = RHICmdList.CreateShaderResourceView( Buffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F) );
644   Вызывает Resources.Emplace(TextureSRV.GetReference())
645   Вызывает Resources.Emplace(BufferSRV.GetReference())
647   Вызывает Textures.Emplace(MoveTemp(Texture))
648   Вызывает TextureSRVs.Emplace(MoveTemp(TextureSRV))
649   Вызывает Buffers.Emplace(MoveTemp(Buffer))
650   Вызывает BufferSRVs.Emplace(MoveTemp(BufferSRV))
653 Объявляет — FRHIDescriptorRangeDesc RangeDesc;
654 Записывает в RangeDesc.Count значение NumResources
655 Записывает в RangeDesc.TypeMask значение ERHIDescriptorTypeMask::SRV
657 Объявляет — FDescriptorRangeRHIRef DescriptorRange = RHICmdList.CreateDescriptorRange(RangeDesc, Resources);
658 Если (!DescriptorRange)
660   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Failed to allocate RHI Descriptor Range.")
661   Возвращает false
665 Объявляет — FRHIBufferCreateDesc OutputBufferDesc = FRHIBufferCreateDesc::CreateStructured<FLinearColor>(TEXT("OutputUAV"), NumResources) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute);
669 Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer(OutputBufferDesc);
671 Объявляет — FUnorderedAccessViewRHIRef OutputUAV = RHICmdList.CreateUnorderedAccessView( OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Structured) .SetStride(OutputBufferDesc.Stride).SetNumElements(NumResources) );
679 Объявляет — TShaderMapRef<FDescriptorRangeFillFromMixedResourcesCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
681 Объявляет — FDescriptorRangeFillFromMixedResourcesCS::FParameters Parameters;
682 Записывает в Parameters.OutputUAV значение OutputUAV
683 Записывает в Parameters.DescriptorRange значение DescriptorRange
685 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(NumPairs, 1, 1))
686 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
690 Объявляет — TArray<FLinearColor> ExpectedColors;
691 Цикл — for (int32 Index = 0; Index < NumPairs; Index++)
693   Объявляет — FLinearColor Color(Colors[Index]);
694   Вызывает ExpectedColors.Emplace(Color)
695   Вызывает ExpectedColors.Emplace(Color)
698 Возвращает ReadbackAndVerifyColors(RHICmdList, OutputBuffer, OutputBufferDesc.Size, NumResources, ExpectedColors, TEXT("Descriptor Range Mixed Resource Types"))
```

<a id="sym-816190"></a>

## SHADER_PARAMETER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 703 · prototype

```
FBindlessAccessibleUniformBufferParameters, SHADER_PARAMETER(FVector4f,Value)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-816191"></a>

## FBindlessUniformBufferTestCS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 712 · prototype

```
FBindlessUniformBufferTestCS::DECLARE_GLOBAL_SHADER(FBindlessUniformBufferTestCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816192"></a>

## FBindlessUniformBufferTestCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 713 · prototype

```
FBindlessUniformBufferTestCS::SHADER_USE_PARAMETER_STRUCT(FBindlessUniformBufferTestCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-816193"></a>

## FBindlessUniformBufferTestCS::SHADER_PARAMETER_STRUCT_REF

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 716 · function

```
FParameters, FBindlessUniformBufferTestCS::SHADER_PARAMETER_STRUCT_REF(FBindlessAccessibleUniformBufferParameters,BindlessUB)
```

Границы Ctags · строки 716–724

```
723 Возвращает GEnableBindlessUniformBufferTest && IsBindlessEnabledForAnyGraphics(FShaderPlatformConfig::GetBindlessConfiguration(Parameters.Platform))
```

<a id="sym-816194"></a>

## FBindlessUniformBufferTestCS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 726 · function

```
void FBindlessUniformBufferTestCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 726–731

```
728 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
729 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_SupportsMinimalBindless)
730 Вызывает OutEnvironment.SetDefine(TEXT("SUPPORTS_BINDLESS_UNIFORM_BUFFER"), 1)
```

<a id="sym-816195"></a>

## RHIBindlessTests::Test_BindlessAccessibleUniformBuffer

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.cpp, строка 737 · function

```
bool RHIBindlessTests::Test_BindlessAccessibleUniformBuffer(FRHICommandListImmediate & RHICmdList)
```

AST · строки 737–795

```
739 Если (!GEnableBindlessUniformBufferTest || !GRHIGlobals.bSupportsBindless || !IsBindlessEnabledForAnyGraphics(FShaderPlatformConfig::GetBindlessConfiguration(GMaxRHIShaderPlatform)))
741   Возвращает true
744 Объявляет — const FVector4f TestValue(1.0f, 2.0f, 3.0f, 4.0f);
746 Объявляет — FBindlessAccessibleUniformBufferParameters UBContents;
747 Записывает в UBContents.Value значение TestValue
749 Объявляет — TUniformBufferRef<FBindlessAccessibleUniformBufferParameters> UniformBuffer = CreateUniformBufferImmediate(UBContents, EUniformBufferUsage::UniformBuffer_SingleFrame);
752 Если (!UniformBuffer)
754   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Bindless Accessible Uniform Buffer\": Failed to create uniform buffer.")
755   Возвращает false
759 Объявляет — const FRHIDescriptorHandle BindlessHandle = UniformBuffer->GetBindlessHandle();
760 Если (!BindlessHandle.IsValid())
762   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Bindless Accessible Uniform Buffer\": Uniform buffer does not have a valid bindless handle.")
763   Возвращает false
767 Объявляет — const FRHIBufferCreateDesc OutputBufferDesc = FRHIBufferCreateDesc::CreateStructured<FLinearColor>(TEXT("BindlessUBTestOutput"), 1) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute);
771 Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer(OutputBufferDesc);
773 Объявляет — FUnorderedAccessViewRHIRef OutputUAV = RHICmdList.CreateUnorderedAccessView( OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Structured) .SetStride(sizeof(FLinearColor)).SetNumElements(1) );
781 Объявляет — TShaderMapRef<FBindlessUniformBufferTestCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
783 Объявляет — FBindlessUniformBufferTestCS::FParameters Parameters;
784 Записывает в Parameters.BindlessUB значение UniformBuffer
785 Записывает в Parameters.BindlessUBIndex значение UniformBuffer->GetBindlessHandle().GetIndex()
786 Записывает в Parameters.OutputUAV значение OutputUAV
788 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(1, 1, 1))
790 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
793 Объявляет — const TArray<FLinearColor> ExpectedColors = { FLinearColor(TestValue.X, TestValue.Y, TestValue.Z, TestValue.W) };
794 Возвращает ReadbackAndVerifyColors(RHICmdList, OutputBuffer, OutputBufferDesc.Size, 1, ExpectedColors, TEXT("Bindless Accessible Uniform Buffer"))
```

<a id="sym-816196"></a>

## RHIBindlessTests::Test_ResourceCollection

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.h, строка 9 · prototype

```
bool RHIBindlessTests::Test_ResourceCollection(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816169)

<a id="sym-816197"></a>

## RHIBindlessTests::Test_DescriptorRange_SRV

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.h, строка 10 · prototype

```
bool RHIBindlessTests::Test_DescriptorRange_SRV(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816179)

<a id="sym-816198"></a>

## RHIBindlessTests::Test_DescriptorRange_UpdateWithOffset

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.h, строка 11 · prototype

```
bool RHIBindlessTests::Test_DescriptorRange_UpdateWithOffset(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816180)

<a id="sym-816199"></a>

## RHIBindlessTests::Test_DescriptorRange_UAV

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.h, строка 12 · prototype

```
bool RHIBindlessTests::Test_DescriptorRange_UAV(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816183)

<a id="sym-816200"></a>

## RHIBindlessTests::Test_DescriptorRange_SRV_And_UAV

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.h, строка 13 · prototype

```
bool RHIBindlessTests::Test_DescriptorRange_SRV_And_UAV(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816186)

<a id="sym-816201"></a>

## RHIBindlessTests::Test_DescriptorRange_MixedResourceTypes

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.h, строка 14 · prototype

```
bool RHIBindlessTests::Test_DescriptorRange_MixedResourceTypes(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816189)

<a id="sym-816202"></a>

## RHIBindlessTests::Test_BindlessAccessibleUniformBuffer

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBindlessTests.h, строка 15 · prototype

```
bool RHIBindlessTests::Test_BindlessAccessibleUniformBuffer(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816195)

<a id="sym-816203"></a>

## FRHIBufferTests::VerifyBufferContents

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBufferTests.cpp, строка 5 · function

```
bool FRHIBufferTests::VerifyBufferContents(const TCHAR * TestName,FRHICommandListImmediate & RHICmdList,TArrayView<FRHIBuffer * > Buffers,TFunctionRef<bool (int32 BufferIndex,void * Ptr,uint32 NumBytes)> VerifyCallback)
```

AST с фрагментами · строки 5–45

```
7 Объявляет — TArray<FStagingBufferRHIRef, TInlineAllocator<1>> StagingBuffers;
9 Перебор — for (FRHIBuffer* Buffer : Buffers)
11   Объявляет — FStagingBufferRHIRef StagingBuffer = RHICreateStagingBuffer();
12   Вызывает RHICmdList.CopyToStagingBuffer(Buffer, StagingBuffer, 0, Buffer->GetSize())
13   Вызывает StagingBuffers.Emplace(StagingBuffer)
17 Объявляет — constexpr bool bFlushResources = true;
18 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources)
20 Операция — ON_SCOPE_EXIT { // Immediate flush to clean up the staging buffer / other resources RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources); }
26 Цикл — for (int32 Index = 0; Index < Buffers.Num(); ++Index)
28   Объявляет — FRHIBuffer* Buffer = Buffers[Index];
29   Объявляет — FRHIStagingBuffer* StagingBuffer = StagingBuffers[Index];
30   Объявляет — uint32 NumBytes = Buffer->GetSize();
32   Объявляет — void* Memory = RHICmdList.LockStagingBuffer(StagingBuffer, 0, NumBytes);
33   Объявляет — bool Result = VerifyCallback(Index, Memory, NumBytes);
34   Вызывает RHICmdList.UnlockStagingBuffer(StagingBuffer)
36   Если (!Result)
38     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed (buffer index %d) \"%ls\"", Index, TestName)
39     Возвращает false
43 Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"%ls\"", TestName)
44 Возвращает true
```

<a id="sym-816204"></a>

## HexDump

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBufferTests.cpp, строка 47 · function

```
FString HexDump(uint8 const * Ptr,uint32 NumBytes)
```

AST с фрагментами · строки 47–65

```
49 Объявляет — FString Result = TEXT("          |  00 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E 0F \n")
51 Вызывает TEXT("   ------ | -------------------------------------------------\n")
53 Цикл — for (uint32 i = 0; i < NumBytes; )
55   Обновляет Result операцией += с FString::Printf(TEXT("   0x%04x | "), i)
57   Цикл — for (uint32 j = 0; j < 16 && i < NumBytes; ++j)
59     Обновляет Result операцией += с FString::Printf(TEXT(" %02x"), Ptr[i++])
62   Обновляет Result операцией += с TEXT("\n")
64 Возвращает Result
```

<a id="sym-816205"></a>

## FRHIBufferTests::VerifyBufferContents

Plugins/Tests/RHITests/Source/RHITests/Private/RHIBufferTests.cpp, строка 68 · function

```
bool FRHIBufferTests::VerifyBufferContents(const TCHAR * TestName,FRHICommandListImmediate & RHICmdList,FRHIBuffer * Buffer,TConstArrayView<uint8> ExpectedData)
```

AST · строки 68–105

```
70 Объявляет — bool Result;
72 Объявляет — uint32 NumBytes = Buffer->GetSize();
74 Объявляет — FStagingBufferRHIRef StagingBuffer = RHICreateStagingBuffer();
75 Вызывает RHICmdList.CopyToStagingBuffer(Buffer, StagingBuffer, 0, NumBytes)
78 Объявляет — constexpr bool bFlushResources = true;
79 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources)
81 Объявляет — void* Memory = RHICmdList.LockStagingBuffer(StagingBuffer, 0, NumBytes);
83 Вызывает check(ExpectedData.Num() == NumBytes)
84 Записывает в Result значение FMemory::Memcmp(ExpectedData.GetData(), Memory, NumBytes) == 0
86 Если (!Result)
88   Объявляет — FString ExpectedStr = HexDump(ExpectedData.GetData(), NumBytes);
89   Объявляет — FString ActualStr = HexDump(static_cast<uint8*>(Memory), NumBytes);
91   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"%ls\"\n\nExpected Data:\n%ls\n\nActual Data:\n%ls\n\n", TestName, *ExpectedStr, *ActualStr)
93 Иначе
95   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"%ls\"", TestName)
98 Вызывает RHICmdList.UnlockStagingBuffer(StagingBuffer)
102 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
104 Возвращает Result
```

<a id="sym-816206"></a>

## Test_ClearTextureBeginCapture

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 46 · function

```
void Test_ClearTextureBeginCapture(FRHICommandListImmediate & RHICmdList)
```

AST · строки 46–61

```
48 Если (GBeginEndCaptureHack)
50   Вызывает RHICmdList.EndDrawingViewport(nullptr, FRHIPresentArgs(/*.FrameCounter*/ GFrameCounterRenderThread, /*.bPresent*/ true, /*.bLockToVsync*/ false))
51   Вызывает GDynamicRHI->RHIWaitForFlip(100000)
52   Вызывает IRenderCaptureProvider::Get().CaptureFrame()
53   Вызывает GDynamicRHI->RHISignalFlipEvent()
54   Вызывает GDynamicRHI->RHIWaitForFlip(100000)
56 Иначе
58   Вызывает IRenderCaptureProvider::Get().BeginCapture(&RHICmdList)
```

<a id="sym-816207"></a>

## Test_ClearTextureEndCapture

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 63 · function

```
void Test_ClearTextureEndCapture(FRHICommandListImmediate & RHICmdList)
```

AST · строки 63–74

```
65 Если (GBeginEndCaptureHack)
67   Вызывает RHICmdList.EndDrawingViewport(nullptr, FRHIPresentArgs(/*.FrameCounter*/ GFrameCounterRenderThread, /*.bPresent*/ true, /*.bLockToVsync*/ false))
68   Вызывает GDynamicRHI->RHIWaitForFlip(100000)
70 Иначе
72   Вызывает IRenderCaptureProvider::Get().EndCapture(&RHICmdList)
```

<a id="sym-816208"></a>

## FMappedPixel::FMappedPixel

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 90 · function

```
FMappedPixel::FMappedPixel(uint8 * Ptr,EPixelFormat PixelFormat,uint32 MappedWidth,uint32 MappedHeight,const FIntVector2 & AtlasViewport)
```

AST · строки 90–98

```
92 Объявляет — const FPixelFormatInfo& PixelFormatInfo = GPixelFormats[PixelFormat];
93 Объявляет — uint32 BytesPerPixel = PixelFormatInfo.BlockBytes;
94 Записывает в NumChannels значение PixelFormatInfo.NumComponents
95 Вызывает check((BytesPerPixel % NumChannels) == 0)
96 Записывает в BytesPerChannel значение BytesPerPixel / NumChannels
97 Записывает в PixelData значение MakeArrayView(Ptr, MappedWidth * BytesPerPixel * AtlasViewport.Y)
```

<a id="sym-816209"></a>

## FMappedPixel::MoveForward

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 100 · function

```
void FMappedPixel::MoveForward(uint32 BytesPerPixel)
```

AST · строки 100–103

```
102 Записывает в PixelData значение PixelData.RightChop(BytesPerPixel)
```

<a id="sym-816210"></a>

## FMappedPixel::GetChannelData

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 105 · function

```
const uint8 * FMappedPixel::GetChannelData(int32 ChannelIndex) const
```

AST · строки 105–108

```
107 Возвращает PixelData.GetData() + ChannelIndex * BytesPerChannel
```

<a id="sym-816211"></a>

## FStagingTexturePool::CreateTexture2DAtlasStagingFromPool

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 124 · prototype

```
FTextureRHIRef FStagingTexturePool::CreateTexture2DAtlasStagingFromPool(FRHICommandListImmediate & RHICmdList,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-0817.md#sym-816222)

<a id="sym-816212"></a>

## FStagingTexturePool::CreateTexture2DAtlasRTFromPool

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 125 · prototype

```
FTextureRHIRef FStagingTexturePool::CreateTexture2DAtlasRTFromPool(FRHICommandListImmediate & RHICmdList,EPixelFormat PixelFormat,FUnorderedAccessViewRHIRef * OutUAV)
```

[Разбор связанной реализации](symbols-0817.md#sym-816223)

<a id="sym-816213"></a>

## FStagingTexturePool::ReturnToPool

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 126 · prototype

```
void FStagingTexturePool::ReturnToPool(const TArray<FTestOperation> & TestOperations)
```

[Разбор связанной реализации](symbols-0817.md#sym-816229)

<a id="sym-816214"></a>

## FStagingTexturePool::FlushStagingTextures

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 127 · prototype

```
void FStagingTexturePool::FlushStagingTextures(FRHICommandListImmediate & RHICmdList,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-0817.md#sym-816225)

<a id="sym-816215"></a>

## FStagingTexturePool::FlushAllStagingTextures

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 128 · prototype

```
void FStagingTexturePool::FlushAllStagingTextures(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816224)

<a id="sym-816216"></a>

## FStagingTexturePool::PreallocateStagingTexture

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 129 · prototype

```
void FStagingTexturePool::PreallocateStagingTexture(FRHICommandListBase & RHICmdList,EPixelFormat PixelFormat,uint32 NumTextures)
```

[Разбор связанной реализации](symbols-0817.md#sym-816221)

<a id="sym-816217"></a>

## FStagingTexturePool::Recycle

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 132 · prototype

```
void FStagingTexturePool::Recycle(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816228)

<a id="sym-816218"></a>

## CreateTexture2DAtlasDesc

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 143 · function

```
FRHITextureCreateDesc CreateTexture2DAtlasDesc(EPixelFormat PixelFormat,ERHIAccess InitialState,ETextureCreateFlags InFlags,const TCHAR * DebugName)
```

AST · строки 143–152

```
145 Объявляет — FRHITextureCreateDesc RHITextureCreateDescAtlas = FRHITextureCreateDesc::Create2D(DebugName, 576, 256, PixelFormat) .SetFlags(InFlags | TexCreate_NoFastClear | TexCreate_DisableDCC) .SetInitialState(InitialState) .SetClearValue(EClearBinding::ENoneBound) ;
151 Возвращает RHITextureCreateDescAtlas
```

<a id="sym-816219"></a>

## CreateTexture2DAtlasRT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 154 · function

```
FTextureRHIRef CreateTexture2DAtlasRT(FRHICommandListBase & RHICmdList,EPixelFormat PixelFormat,FUnorderedAccessViewRHIRef * OutUAV)
```

AST · строки 154–161

```
156 Объявляет — FTextureRHIRef Texture2DAtlasRT = RHICmdList.CreateTexture(CreateTexture2DAtlasDesc(PixelFormat, ERHIAccess::UAVCompute, TexCreate_UAV | TexCreate_ShaderResource, TEXT("Texture2DAtlasRT")));
157 Записывает в *OutUAV значение RHICmdList.CreateUnorderedAccessView(Texture2DAtlasRT, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(Texture2DAtlasRT))
158 Вызывает (*OutUAV)->SetOwnerName(TEXT("Texture2DAtlasRT"))
160 Возвращает Texture2DAtlasRT
```

<a id="sym-816220"></a>

## CreateTexture2DAtlasStaging

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 163 · function

```
FTextureRHIRef CreateTexture2DAtlasStaging(FRHICommandListBase & RHICmdList,EPixelFormat PixelFormat)
```

AST · строки 163–166

```
165 Возвращает RHICmdList.CreateTexture(CreateTexture2DAtlasDesc(PixelFormat, ERHIAccess::CPURead, TexCreate_CPUReadback, TEXT("Texture2DAtlasStaging")))
```

<a id="sym-816221"></a>

## FStagingTexturePool::PreallocateStagingTexture

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 168 · function

```
void FStagingTexturePool::PreallocateStagingTexture(FRHICommandListBase & RHICmdList,EPixelFormat PixelFormat,uint32 NumTextures)
```

AST · строки 168–179

```
170 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_F(TEXT("AllocateStaging: %d in flight"), FColor::Magenta, CurrentStagingTextures[PixelFormat].Num())
171 Вызывает CurrentStagingTextures[PixelFormat].Reserve(NumTextures)
172 Вызывает AvailableStagingTextures[PixelFormat].Reserve(NumTextures)
173 Цикл — for (uint32 TextureIndex=0; TextureIndex < NumTextures; ++TextureIndex)
175   Объявляет — FTextureRHIRef Texture = CreateTexture2DAtlasStaging(RHICmdList, PixelFormat);
176   Вызывает CurrentStagingTextures[PixelFormat].Add(Texture)
177   Вызывает AvailableStagingTextures[PixelFormat].Add(Texture)
```

<a id="sym-816222"></a>

## FStagingTexturePool::CreateTexture2DAtlasStagingFromPool

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 182 · function

```
FTextureRHIRef FStagingTexturePool::CreateTexture2DAtlasStagingFromPool(FRHICommandListImmediate & RHICmdList,EPixelFormat PixelFormat)
```

AST · строки 182–215

```
184 Вызывает check(WaitForTextureEvent == nullptr)
186 Объявляет — FGraphEventRef WaitForTextureEventLocal;
188 Объявляет — FRWScopeLock WriteLock(TexturesToReturnToPoolRWLock, SLT_Write);
189 Вызывает Recycle(RHICmdList)
190 Если (AvailableStagingTextures[PixelFormat].Num() == 0)
192   Вызывает check(WaitForTextureEvent == nullptr)
193   Записывает в WaitForTextureEventLocal значение FGraphEvent::CreateGraphEvent()
195   Записывает в WaitForTextureEvent значение WaitForTextureEventLocal
199 Если (WaitForTextureEventLocal)
201   Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT("WaitForTexture", FColor::Magenta)
202   Вызывает WaitForTextureEventLocal->Wait()
204   Объявляет — FRWScopeLock WriteLock(TexturesToReturnToPoolRWLock, SLT_Write);
205   Вызывает Recycle(RHICmdList)
206   Вызывает check(WaitForTextureEvent == nullptr)
210 Вызывает check(AvailableStagingTextures[PixelFormat].Num() > 0)
212 Объявляет — FTextureRHIRef NewTexture = AvailableStagingTextures[PixelFormat].Pop();
213 Вызывает RHICmdList.Transition(FRHITransitionInfo(NewTexture, ERHIAccess::CPURead, ERHIAccess::CopyDest))
214 Возвращает NewTexture
```

<a id="sym-816223"></a>

## FStagingTexturePool::CreateTexture2DAtlasRTFromPool

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 217 · function

```
FTextureRHIRef FStagingTexturePool::CreateTexture2DAtlasRTFromPool(FRHICommandListImmediate & RHICmdList,EPixelFormat PixelFormat,FUnorderedAccessViewRHIRef * OutUAV)
```

AST · строки 217–226

```
219 Если (StagingTexturePoolCache[PixelFormat] == nullptr)
221   Записывает в StagingTexturePoolCache[PixelFormat] значение CreateTexture2DAtlasRT(RHICmdList, PixelFormat, &StagingTexturePoolCacheUAV[PixelFormat])
224 Записывает в *OutUAV значение StagingTexturePoolCacheUAV[PixelFormat]
225 Возвращает StagingTexturePoolCache[PixelFormat]
```

<a id="sym-816224"></a>

## FStagingTexturePool::FlushAllStagingTextures

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 228 · function

```
void FStagingTexturePool::FlushAllStagingTextures(FRHICommandListImmediate & RHICmdList)
```

AST · строки 228–234

```
230 Цикл — for (uint32 PixelFormat = 0; PixelFormat < PF_MAX; ++PixelFormat)
232   Вызывает FlushStagingTextures(RHICmdList, (EPixelFormat)PixelFormat)
```

<a id="sym-816225"></a>

## FStagingTexturePool::FlushStagingTextures

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 237 · function

```
void FStagingTexturePool::FlushStagingTextures(FRHICommandListImmediate & RHICmdList,EPixelFormat PixelFormat)
```

AST · строки 237–243

```
239 Объявляет — FRWScopeLock WriteLock(TexturesToReturnToPoolRWLock, SLT_Write);
240 Вызывает Recycle(RHICmdList)
241 Вызывает CurrentStagingTextures[PixelFormat].Empty()
242 Вызывает AvailableStagingTextures[PixelFormat].Empty()
```

<a id="sym-816226"></a>

## MapStagingSurfaces

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 245 · function

```
void MapStagingSurfaces(FRHICommandListImmediate & RHICmdList,FStagingData & StagingData)
```

AST · строки 245–251

```
247 Если (StagingData.StagingTexture)
249   Вызывает RHICmdList.MapStagingSurface(StagingData.StagingTexture, nullptr /*Fence*/, StagingData.MappedPtr, StagingData.MappedWidth, StagingData.MappedHeight)
```

<a id="sym-816227"></a>

## UnmapStagingSurfaces

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 253 · function

```
void UnmapStagingSurfaces(FRHICommandListImmediate & RHICmdList,FStagingData & StagingData)
```

AST · строки 253–260

```
255 Если (StagingData.StagingTexture)
257   Вызывает RHICmdList.UnmapStagingSurface(StagingData.StagingTexture)
258   Записывает в StagingData.StagingTexture значение nullptr
```

<a id="sym-816228"></a>

## FStagingTexturePool::Recycle

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 262 · function

```
void FStagingTexturePool::Recycle(FRHICommandListImmediate & RHICmdList)
```

AST · строки 262–272

```
264 Перебор — for (FStagingData& TextureToReturnToPool : TexturesToReturnToPool)
266   Объявляет — FTextureRHIRef StagingTexture = TextureToReturnToPool.StagingTexture;
267   Объявляет — EPixelFormat PixelFormat = StagingTexture->GetDesc().Format;
268   Вызывает UnmapStagingSurfaces(RHICmdList, TextureToReturnToPool)
269   Вызывает AvailableStagingTextures[PixelFormat].Add(StagingTexture)
271 Вызывает TexturesToReturnToPool.Empty()
```

<a id="sym-816229"></a>

## FStagingTexturePool::ReturnToPool

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 274 · function

```
void FStagingTexturePool::ReturnToPool(const TArray<FTestOperation> & TestOperations)
```

AST · строки 274–297

```
276 Объявляет — FRWScopeLock WriteLock(TexturesToReturnToPoolRWLock, SLT_Write);
277 Перебор — for (const FTestOperation& TestOperation : TestOperations)
279   Если (TestOperation.DrawResult.StagingTexture)
281     Вызывает TexturesToReturnToPool.Add(TestOperation.DrawResult)
284   Если (TestOperation.ClearResult.StagingTexture)
286     Вызывает TexturesToReturnToPool.Add(TestOperation.ClearResult)
290 Если (WaitForTextureEvent)
292   Вызывает WaitForTextureEvent->DispatchSubsequents()
294   Записывает в WaitForTextureEvent значение nullptr
```

<a id="sym-816230"></a>

## GetTextureName

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 299 · function

```
FString GetTextureName(const FRHITextureDesc & Desc)
```

AST · строки 299–306

```
301 Объявляет — FString TextureSuffix = Desc.IsTexture3D() ? FString::Printf(TEXT("x%d"), Desc.Depth) : Desc.IsTextureArray() ? FString::Printf(TEXT("x%d"), Desc.ArraySize) : TEXT("");
302 Объявляет — bool bIndependentRTVPerSlice = EnumHasAnyFlags(Desc.Flags, TexCreate_TargetArraySlicesIndependently);
303 Объявляет — FString SliceDesc = bIndependentRTVPerSlice ? TEXT("1 / Slice") : TEXT("All Slices");
304 Возвращает FString::Printf(TEXT("(%s %dx%d%s %d mips, 0x%llX) %s %s, %s"), GetTextureDimensionString(Desc.Dimension), Desc.Extent.X, Desc.Extent.Y, *TextureSuffix, Desc.NumMips, EnumToUnderlyingType(Desc.Flags), GPixelFormats[Desc.Format].Name, *Desc.ClearValue.GetClearColor().ToString(), *SliceDesc)
```

<a id="sym-816231"></a>

## FTestContext::FTestContext

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 334 · function

```
FTestContext::FTestContext(FVertexDeclarationRHIRef InVertexDeclarationRHI,const TArray<FRHITextureCreateDesc> & InRHITextureCreateDescs,const FVector4f & InSentinelColor)
```

AST · строки 334–347

```
336 Записывает в VertexDeclarationRHI значение InVertexDeclarationRHI
337 Записывает в RHITextureCreateDescs значение InRHITextureCreateDescs
338 Записывает в SentinelColor значение InSentinelColor
339 Вызывает TextureNumsClearsSuccess.SetNum(RHITextureCreateDescs.Num())
340 Вызывает TextureNumClears.SetNum(RHITextureCreateDescs.Num())
341 Вызывает TestStageFailures.SetNum(RHITextureCreateDescs.Num())
342 Цикл — for (int32 TextureIndex = 0; TextureIndex < RHITextureCreateDescs.Num(); ++TextureIndex)
344   Записывает в TextureNumsClearsSuccess[TextureIndex] значение 0
345   Записывает в TextureNumClears[TextureIndex] значение 0
```

<a id="sym-816232"></a>

## FTestContext::SetExpectedNumClears

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 349 · function

```
void FTestContext::SetExpectedNumClears(uint32 TextureIndex,uint32 ExpectedNumClears)
```

AST · строки 349–352

```
351 Записывает в TextureNumClears[TextureIndex + BatchStartTextureIndex] значение ExpectedNumClears
```

<a id="sym-816233"></a>

## FTestContext::SetClearTestResult

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 354 · function

```
void FTestContext::SetClearTestResult(uint32 GlobalTextureIndex,int32 NumClearSuccess,const FTestStageFailure & TestStageFailure)
```

AST · строки 354–371

```
356 Если (TestStageFailures[GlobalTextureIndex].TestStage == ETestStage_Unknown && TestStageFailure.TestStage != ETestStage_Unknown)
358   Записывает в TestStageFailures[GlobalTextureIndex] значение TestStageFailure
361 Если (NumClearSuccess > 0)
363   Объявляет — int32 CurrentTaskClearSuccess = NumClearSuccess + FPlatformAtomics::InterlockedAdd(&TextureNumsClearsSuccess[GlobalTextureIndex], NumClearSuccess);
364   Вызывает check(CurrentTaskClearSuccess <= TextureNumClears[GlobalTextureIndex])
365   Если (CurrentTaskClearSuccess == TextureNumClears[GlobalTextureIndex] && GLogTestPassed)
367     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. Test_ClearTexture \"%ls (%d clears)\"", *GetTextureName(RHITextureCreateDescs[GlobalTextureIndex]), TextureNumClears[GlobalTextureIndex])
```

<a id="sym-816234"></a>

## ComputeNumSlices

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 374 · function

```
int32 ComputeNumSlices(const FRHITextureDesc & Desc,uint32 MipIndex)
```

AST · строки 374–383

```
376 Объявляет — uint32 MipDepth = FMath::Max(Desc.Depth >> MipIndex, 1);
377 Объявляет — int32 NumSlices = (Desc.Dimension != ETextureDimension::Texture3D) ? Desc.ArraySize : MipDepth;
378 Если (Desc.IsTextureCube())
380   Обновляет NumSlices операцией *= с 6
382 Возвращает NumSlices
```

<a id="sym-816235"></a>

## GetAtlasViewport

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 385 · function

```
FIntVector2 GetAtlasViewport(const FRHITextureDesc & Desc)
```

AST · строки 385–397

```
387 Объявляет — uint32 NumSlices = ComputeNumSlices(Desc, 0);
388 Объявляет — FIntVector2 AtlasViewport;
389 Записывает в AtlasViewport.X значение Desc.Extent.X * NumSlices
390 Записывает в AtlasViewport.Y значение Desc.Extent.Y
391 Если (Desc.NumMips > 1)
393   Обновляет AtlasViewport.Y операцией *= с 2
396 Возвращает AtlasViewport
```

<a id="sym-816236"></a>

## VerifyTextureData

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 401 · function

```
bool VerifyTextureData(FStagingData & StagingData,const FRHITexture * SourceTexture,FVerifyDataCallback VerifyCallback)
```

AST · строки 401–443

```
403 Объявляет — const FRHITextureDesc& SourceDesc = SourceTexture->GetDesc();
404 Объявляет — const FRHITextureDesc& StagingDesc = StagingData.StagingTexture->GetDesc();
406 Объявляет — FRHICopyTextureInfo CopyInfo;
407 Объявляет — FIntVector Size = SourceTexture->GetSizeXYZ();
409 Объявляет — bool bResult = true;
410 Объявляет — uint32 BytesPerPixel = GPixelFormats[StagingDesc.Format].BlockBytes;
412 Объявляет — FMappedPixel MappedRow((uint8*)StagingData.MappedPtr, StagingDesc.Format, StagingData.MappedWidth, StagingData.MappedHeight, GetAtlasViewport(SourceDesc));
414 Цикл — for (int32 MipIndex = SourceDesc.NumMips - 1; MipIndex >= 0 ; --MipIndex)
416   Объявляет — uint32 MipWidth = FMath::Max(Size.X >> MipIndex, 1);
417   Объявляет — uint32 MipHeight = FMath::Max(Size.Y >> MipIndex, 1);
418   Объявляет — uint32 MipDepth = FMath::Max(Size.Z >> MipIndex, 1);
420   Записывает в CopyInfo.DestPosition.X значение 0
422   Объявляет — int32 NumSlices = ComputeNumSlices(SourceDesc, MipIndex);
424   Объявляет — FMappedPixel MappedPixel = MappedRow;
425   Цикл — for (int32 SliceIndex = 0; SliceIndex < NumSlices; ++SliceIndex)
427     Если (!VerifyCallback(MappedPixel, MipWidth, MipHeight, StagingData.MappedWidth, MipIndex, SliceIndex, SourceDesc.Format))
429       Если (GBreakOnVerifyFailed)
431         Вызывает UE_DEBUG_BREAK()
434       Записывает в bResult значение false
436     Вызывает MappedPixel.MoveForward(MipWidth * BytesPerPixel)
439   Вызывает MappedRow.MoveForward(MipHeight * StagingData.MappedWidth * BytesPerPixel)
442 Возвращает bResult
```

<a id="sym-816237"></a>

## FSimpleDrawVS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 447 · prototype

```
FSimpleDrawVS::DECLARE_GLOBAL_SHADER(FSimpleDrawVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816238"></a>

## FSimpleDrawVS::FSimpleDrawVS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 448 · prototype

```
FSimpleDrawVS::FSimpleDrawVS()
```

Явное объявление · строки 448–448

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816239"></a>

## FSimpleDrawVS::FSimpleDrawVS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 449 · function

```
FSimpleDrawVS::FSimpleDrawVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 449–452

```
450 Инициализирует — : FGlobalShader(Initializer)
451 Пустое тело функции.
```

<a id="sym-816240"></a>

## FSimpleDrawVS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 453 · function

```
void FSimpleDrawVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 453–455

```
454 Пустое тело функции.
```

<a id="sym-816241"></a>

## FSimpleDrawPSBase::DECLARE_TYPE_LAYOUT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 461 · prototype

```
FSimpleDrawPSBase::DECLARE_TYPE_LAYOUT(FSimpleDrawPSBase,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-816242"></a>

## FSimpleDrawPSBase::FSimpleDrawPSBase

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 463 · prototype

```
FSimpleDrawPSBase::FSimpleDrawPSBase()
```

Явное объявление · строки 463–463

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816243"></a>

## FSimpleDrawPSBase::FSimpleDrawPSBase

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 464 · function

```
FSimpleDrawPSBase::FSimpleDrawPSBase(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 464–467

```
464 Инициализирует — : FGlobalShader(Initializer)
466 Вызывает TestFillTextureConstant.Bind(Initializer.ParameterMap, TEXT("TestFillTextureConstant"), SPF_Mandatory)
```

<a id="sym-816244"></a>

## FSimpleDrawPSBase::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 468 · function

```
void FSimpleDrawPSBase::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-816245"></a>

## FSimpleDrawPSBase::SelectShader

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 473 · prototype

```
TShaderRef<FSimpleDrawPSBase> FSimpleDrawPSBase::SelectShader(FGlobalShaderMap * GlobalShaderMap,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-0817.md#sym-816259)

<a id="sym-816246"></a>

## FSimpleDrawPSBase::GetSourceFilename

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 475 · function

```
const TCHAR * FSimpleDrawPSBase::GetSourceFilename()
```

Возвращает результат TEXT с аргументами "/Plugin/RHITests/Private/TestFillTexture.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–475

```
475 Возвращает TEXT("/Plugin/RHITests/Private/TestFillTexture.usf")
```

<a id="sym-816247"></a>

## FSimpleDrawPSBase::GetFunctionName

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 476 · function

```
const TCHAR * FSimpleDrawPSBase::GetFunctionName()
```

Возвращает результат TEXT с аргументами "TestFillTexturePS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–476

```
476 Возвращает TEXT("TestFillTexturePS")
```

<a id="sym-816248"></a>

## FSimpleDrawPSBase::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 478 · prototype

```
FSimpleDrawPSBase::LAYOUT_FIELD(FShaderParameter,TestFillTextureConstant)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816249"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 481 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FSimpleDrawPSBase)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-816250"></a>

## TSimpleDrawPS::DECLARE_SHADER_TYPE

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 486 · prototype

```
TSimpleDrawPS::DECLARE_SHADER_TYPE(TSimpleDrawPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-816251"></a>

## TSimpleDrawPS::TSimpleDrawPS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 488 · prototype

```
TSimpleDrawPS::TSimpleDrawPS()
```

Явное объявление · строки 488–488

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816252"></a>

## TSimpleDrawPS::TSimpleDrawPS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 489 · function

```
TSimpleDrawPS::TSimpleDrawPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 489–489

```
489 Инициализирует — : FSimpleDrawPSBase(Initializer)
489 Пустое тело функции.
```

<a id="sym-816253"></a>

## TSimpleDrawPS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 491 · function

```
void TSimpleDrawPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 491–495

```
493 Вызывает FSimpleDrawPSBase::ModifyCompilationEnvironment(Parameters, OutEnvironment)
494 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PixelFormatType)
```

<a id="sym-816254"></a>

## IMPLEMENT_SHADER_TYPE

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 497 · prototype

```
IMPLEMENT_SHADER_TYPE(template<>,TSimpleDrawPS<PF_R8G8B8A8>,FSimpleDrawPSBase::GetSourceFilename (),FSimpleDrawPSBase::GetFunctionName (),SF_Pixel)
```

[Одноимённые определения макроса](macros.md#macro-670)

<a id="sym-816255"></a>

## IMPLEMENT_SHADER_TYPE

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 498 · prototype

```
IMPLEMENT_SHADER_TYPE(template<>,TSimpleDrawPS<PF_FloatRGBA>,FSimpleDrawPSBase::GetSourceFilename (),FSimpleDrawPSBase::GetFunctionName (),SF_Pixel)
```

[Одноимённые определения макроса](macros.md#macro-670)

<a id="sym-816256"></a>

## IMPLEMENT_SHADER_TYPE

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 499 · prototype

```
IMPLEMENT_SHADER_TYPE(template<>,TSimpleDrawPS<PF_A32B32G32R32F>,FSimpleDrawPSBase::GetSourceFilename (),FSimpleDrawPSBase::GetFunctionName (),SF_Pixel)
```

[Одноимённые определения макроса](macros.md#macro-670)

<a id="sym-816257"></a>

## IMPLEMENT_SHADER_TYPE

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 500 · prototype

```
IMPLEMENT_SHADER_TYPE(template<>,TSimpleDrawPS<PF_A16B16G16R16>,FSimpleDrawPSBase::GetSourceFilename (),FSimpleDrawPSBase::GetFunctionName (),SF_Pixel)
```

[Одноимённые определения макроса](macros.md#macro-670)

<a id="sym-816258"></a>

## IMPLEMENT_SHADER_TYPE

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 501 · prototype

```
IMPLEMENT_SHADER_TYPE(template<>,TSimpleDrawPS<PF_R16G16B16A16_UNORM>,FSimpleDrawPSBase::GetSourceFilename (),FSimpleDrawPSBase::GetFunctionName (),SF_Pixel)
```

[Одноимённые определения макроса](macros.md#macro-670)

<a id="sym-816259"></a>

## FSimpleDrawPSBase::SelectShader

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 504 · function

```
TShaderRef<FSimpleDrawPSBase> FSimpleDrawPSBase::SelectShader(FGlobalShaderMap * GlobalShaderMap,EPixelFormat PixelFormat)
```

AST · строки 504–515

```
506 Выбор ветви — switch (PixelFormat)
508   Ветка default
508     Вызывает checkNoEntry()
509   Ветка PF_R8G8B8A8
509     Возвращает TShaderMapRef<TSimpleDrawPS<PF_R8G8B8A8> >(GlobalShaderMap)
510   Ветка PF_FloatRGBA
510     Возвращает TShaderMapRef<TSimpleDrawPS<PF_FloatRGBA> >(GlobalShaderMap)
511   Ветка PF_A32B32G32R32F
511     Возвращает TShaderMapRef<TSimpleDrawPS<PF_A32B32G32R32F> >(GlobalShaderMap)
512   Ветка PF_A16B16G16R16
512     Возвращает TShaderMapRef<TSimpleDrawPS<PF_A16B16G16R16> >(GlobalShaderMap)
513   Ветка PF_R16G16B16A16_UNORM
513     Возвращает TShaderMapRef<TSimpleDrawPS<PF_R16G16B16A16_UNORM> >(GlobalShaderMap)
```

<a id="sym-816260"></a>

## FTestTextureToAtlasBase::DECLARE_TYPE_LAYOUT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 521 · prototype

```
FTestTextureToAtlasBase::DECLARE_TYPE_LAYOUT(FTestTextureToAtlasBase,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-816261"></a>

## FTestTextureToAtlasBase::ShouldCompilePermutation

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 524 · function

```
bool FTestTextureToAtlasBase::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 524–527

```
526 Возвращает true
```

<a id="sym-816262"></a>

## FTestTextureToAtlasBase::FTestTextureToAtlasBase

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 529 · function

```
FTestTextureToAtlasBase::FTestTextureToAtlasBase(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 529–534

```
529 Инициализирует — : FGlobalShader(Initializer)
531 Вызывает MipBiasMipNumsViewport.Bind(Initializer.ParameterMap, TEXT("MipBiasMipNumsViewport"))
532 Вызывает SrcResourceParam.Bind(Initializer.ParameterMap, TEXT("SrcResource"))
533 Вызывает RWAtlas2D.Bind(Initializer.ParameterMap, TEXT("RWAtlas2D"))
```

<a id="sym-816263"></a>

## FTestTextureToAtlasBase::FTestTextureToAtlasBase

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 535 · prototype

```
FTestTextureToAtlasBase::FTestTextureToAtlasBase()
```

Явное объявление · строки 535–535

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816264"></a>

## FTestTextureToAtlasBase::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 537 · function

```
void FTestTextureToAtlasBase::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 537–541

```
539 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
540 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_TO_ATLAS"), 1)
```

<a id="sym-816265"></a>

## FTestTextureToAtlasBase::SelectShader

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 543 · prototype

```
TShaderRef<FTestTextureToAtlasBase> FTestTextureToAtlasBase::SelectShader(FGlobalShaderMap * GlobalShaderMap,ETextureDimension TextureDimension,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-0817.md#sym-816279)

<a id="sym-816266"></a>

## FTestTextureToAtlasBase::GetSourceFilename

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 545 · function

```
const TCHAR * FTestTextureToAtlasBase::GetSourceFilename()
```

Возвращает результат TEXT с аргументами "/Plugin/RHITests/Private/TestFillTexture.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–545

```
545 Возвращает TEXT("/Plugin/RHITests/Private/TestFillTexture.usf")
```

<a id="sym-816267"></a>

## FTestTextureToAtlasBase::GetFunctionName

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 546 · function

```
const TCHAR * FTestTextureToAtlasBase::GetFunctionName()
```

Возвращает результат TEXT с аргументами "TestTextureToAtlasCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–546

```
546 Возвращает TEXT("TestTextureToAtlasCS")
```

<a id="sym-816268"></a>

## FTestTextureToAtlasBase::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 548 · prototype

```
FTestTextureToAtlasBase::LAYOUT_FIELD(FShaderParameter,MipBiasMipNumsViewport)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816269"></a>

## FTestTextureToAtlasBase::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 549 · prototype

```
FTestTextureToAtlasBase::LAYOUT_FIELD(FShaderResourceParameter,SrcResourceParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816270"></a>

## FTestTextureToAtlasBase::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 550 · prototype

```
FTestTextureToAtlasBase::LAYOUT_FIELD(FShaderResourceParameter,RWAtlas2D)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816271"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 553 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FTestTextureToAtlasBase)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-816272"></a>

## TTestTextureToAtlasCS::DECLARE_SHADER_TYPE

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 558 · prototype

```
TTestTextureToAtlasCS::DECLARE_SHADER_TYPE(TTestTextureToAtlasCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-816273"></a>

## TTestTextureToAtlasCS::TTestTextureToAtlasCS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 560 · prototype

```
TTestTextureToAtlasCS::TTestTextureToAtlasCS()
```

Явное объявление · строки 560–560

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816274"></a>

## TTestTextureToAtlasCS::TTestTextureToAtlasCS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 561 · function

```
TTestTextureToAtlasCS::TTestTextureToAtlasCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 561–561

```
561 Инициализирует — : FTestTextureToAtlasBase(Initializer)
561 Пустое тело функции.
```

<a id="sym-816275"></a>

## TTestTextureToAtlasCS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 563 · function

```
void TTestTextureToAtlasCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 563–568

```
565 Вызывает FTestTextureToAtlasBase::ModifyCompilationEnvironment(Parameters, OutEnvironment)
566 Вызывает OutEnvironment.SetDefine(TEXT("SRC_TYPE"), uint32(SrcType))
```

<a id="sym-816276"></a>

## IMPLEMENT_SHADER_TYPE

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 573 · prototype

```
IMPLEMENT_SHADER_TYPE(template<>,FTestTextureToAtlasCS_2D,FTestTextureToAtlasBase::GetSourceFilename (),FTestTextureToAtlasBase::GetFunctionName (),SF_Compute)
```

[Одноимённые определения макроса](macros.md#macro-670)

<a id="sym-816277"></a>

## IMPLEMENT_SHADER_TYPE

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 576 · prototype

```
IMPLEMENT_SHADER_TYPE(template<>,FTestTextureToAtlasCS_2DArray,FTestTextureToAtlasBase::GetSourceFilename (),FTestTextureToAtlasBase::GetFunctionName (),SF_Compute)
```

[Одноимённые определения макроса](macros.md#macro-670)

<a id="sym-816278"></a>

## IMPLEMENT_SHADER_TYPE

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 579 · prototype

```
IMPLEMENT_SHADER_TYPE(template<>,FTestTextureToAtlasCS_3D,FTestTextureToAtlasBase::GetSourceFilename (),FTestTextureToAtlasBase::GetFunctionName (),SF_Compute)
```

[Одноимённые определения макроса](macros.md#macro-670)

<a id="sym-816279"></a>

## FTestTextureToAtlasBase::SelectShader

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 581 · function

```
TShaderRef<FTestTextureToAtlasBase> FTestTextureToAtlasBase::SelectShader(FGlobalShaderMap * GlobalShaderMap,ETextureDimension TextureDimension,EPixelFormat PixelFormat)
```

AST · строки 581–592

```
583 Выбор ветви — switch (TextureDimension)
585   Ветка default
585     Вызывает checkNoEntry()
586   Ветка ETextureDimension::Texture2D
586     Возвращает TShaderMapRef<FTestTextureToAtlasCS_2D>(GlobalShaderMap)
587   Ветка ETextureDimension::TextureCube
588   Ветка ETextureDimension::TextureCubeArray
589   Ветка ETextureDimension::Texture2DArray
589     Возвращает TShaderMapRef<FTestTextureToAtlasCS_2DArray>(GlobalShaderMap)
590   Ветка ETextureDimension::Texture3D
590     Возвращает TShaderMapRef<FTestTextureToAtlasCS_3D>(GlobalShaderMap)
```

<a id="sym-816280"></a>

## DrawTextureTo2DAtlas

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 594 · function

```
void DrawTextureTo2DAtlas(FRHICommandListImmediate & RHICmdList,FRHITexture * SourceTexture,FRHIShaderResourceView * SourceSRV,FRHITexture * DestTexture,FRHIUnorderedAccessView * DestTextureUAV,FRHIVertexDeclaration * VertexDeclarationRHI)
```

AST · строки 594–622

```
596 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT("Test_ClearTexture_DrawTextureTo2DAtlas", FColor::Magenta)
597 Объявляет — TShaderRef<FTestTextureToAtlasBase> ComputeShader = FTestTextureToAtlasBase::SelectShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), SourceTexture->GetDesc().Dimension, SourceTexture->GetDesc().Format);
599 Объявляет — uint32 SourceNumMips = SourceTexture->GetDesc().NumMips;
600 Объявляет — uint32 SourceMipBias = SourceNumMips > 1 ? 0 : FMath::FloorLog2(SourceTexture->GetDesc().Extent.X);
602 Объявляет — FIntVector2 AtlasViewport = GetAtlasViewport(SourceTexture->GetDesc());
603 Объявляет — FUintVector4 MipBiasMipNumsViewport(SourceMipBias, SourceNumMips, AtlasViewport.X, AtlasViewport.Y);
605 Вызывает check(DestTexture->GetDesc().Extent.X >= AtlasViewport.X)
606 Вызывает check(DestTexture->GetDesc().Extent.Y >= AtlasViewport.Y)
608 Вызывает SetComputePipelineState(RHICmdList, ComputeShader.GetComputeShader())
609 Объявляет — FRHIBatchedShaderParameters& ShaderParameters = RHICmdList.GetScratchShaderParameters();
610 Вызывает SetShaderValue(ShaderParameters, ComputeShader->MipBiasMipNumsViewport, MipBiasMipNumsViewport)
611 Если (GUseCustomSRV)
613   Вызывает SetSRVParameter(ShaderParameters, ComputeShader->SrcResourceParam, SourceSRV)
615 Иначе
617   Вызывает SetTextureParameter(ShaderParameters, ComputeShader->SrcResourceParam, SourceTexture)
619 Вызывает SetUAVParameter(ShaderParameters, ComputeShader->RWAtlas2D, DestTextureUAV)
620 Вызывает RHICmdList.SetBatchedShaderParameters(ComputeShader.GetComputeShader(), ShaderParameters)
621 Вызывает RHICmdList.DispatchComputeShader((AtlasViewport.X + 7) / 8, (AtlasViewport.Y + 7) / 8, 1)
```

<a id="sym-816281"></a>

## CopyTextureToUnpackedStaging

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 625 · function

```
void CopyTextureToUnpackedStaging(FRHICommandListImmediate & RHICmdList,FRHITexture * SourceTexture,FRHIShaderResourceView * SourceSRV,FRHITexture * IntermediateTexture,FRHIUnorderedAccessView * IntermediateUAV,FRHITexture * DestTexture,FRHIVertexDeclaration * VertexDeclarationRHI)
```

AST · строки 625–641

```
627 Вызывает CLEAR_TEST_SCOPED_DRAW_EVENT(RHICmdList, CopyTextureToUnpackedStaging)
629 Вызывает DrawTextureTo2DAtlas(RHICmdList, SourceTexture, SourceSRV, IntermediateTexture, IntermediateUAV, VertexDeclarationRHI)
630 Вызывает RHICmdList.Transition(FRHITransitionInfo(IntermediateTexture, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
632 Объявляет — FRHICopyTextureInfo RHICopyTextureInfo;
633 Объявляет — FIntVector2 AtlasViewport = GetAtlasViewport(SourceTexture->GetDesc());
638 Вызывает RHICmdList.CopyTexture(IntermediateTexture, DestTexture, RHICopyTextureInfo)
639 Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopyDest, ERHIAccess::CPURead))
640 Вызывает RHICmdList.Transition(FRHITransitionInfo(IntermediateTexture, ERHIAccess::CopySrc, ERHIAccess::UAVCompute))
```

<a id="sym-816282"></a>

## ConvertColorToUNORM16

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 643 · function

```
void ConvertColorToUNORM16(uint8 OutTextureColor[16],const FLinearColor & LinearColor)
```

AST · строки 643–654

```
645 Объявляет — uint16 ColorUNorm16[] = { (uint16)(0.5f + FLinearColor::Clamp01NansTo0(LinearColor.R) * 65535.f), (uint16)(0.5f + FLinearColor::Clamp01NansTo0(LinearColor.G) * 65535.f), (uint16)(0.5f + FLinearColor::Clamp01NansTo0(LinearColor.B) * 65535.f), (uint16)(0.5f + FLinearColor::Clamp01NansTo0(LinearColor.A) * 65535.f) };
653 Вызывает FMemory::Memcpy(OutTextureColor, ColorUNorm16, sizeof(ColorUNorm16))
```

<a id="sym-816283"></a>

## ConvertLinearColorToTextureColor

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 656 · function

```
void ConvertLinearColorToTextureColor(uint8 OutTextureColor[16],EPixelFormat PixelFormat,const FLinearColor & LinearColor)
```

AST · строки 656–684

```
658 Объявляет — const FPixelFormatInfo& PixelFormatInfo = GPixelFormats[PixelFormat];
659 Выбор ветви — switch (PixelFormat)
661   Ветка PF_A32B32G32R32F
662     Вызывает FMemory::Memcpy(OutTextureColor, &LinearColor, sizeof(LinearColor))
663     Выходит из ближайшего цикла или switch — break;
665   Ветка PF_A16B16G16R16
666   Ветка PF_R16G16B16A16_UNORM
667     Вызывает ConvertColorToUNORM16(OutTextureColor, LinearColor)
668     Выходит из ближайшего цикла или switch — break;
669   Ветка PF_FloatRGBA
671     Объявляет — FFloat16Color Float16Color(LinearColor);
672     Вызывает FMemory::Memcpy(OutTextureColor, &Float16Color, sizeof(Float16Color))
674     Выходит из ближайшего цикла или switch — break;
675   Ветка PF_R8G8B8A8
677     Объявляет — uint32 U32Color = LinearColor.QuantizeRound().ToPackedABGR();
678     Вызывает FMemory::Memcpy(OutTextureColor, &U32Color, sizeof(U32Color))
680     Выходит из ближайшего цикла или switch — break;
681   Ветка default
682     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-816284"></a>

## ComparePixels

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 687 · function

```
bool ComparePixels(uint8 * ReferenceValue,const FMappedPixel & Pixel,int64 Tolerance,uint32 NumChannels)
```

AST · строки 687–701

```
689 Объявляет — TArrayView<TBinaryValue> TestPixelA((TBinaryValue*)ReferenceValue, NumChannels);
691 Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
693   Объявляет — TBinaryValue TestPixelB = *((TBinaryValue*)Pixel.GetChannelData(ChannelIndex));
694   Объявляет — int64 Difference = (int64)TestPixelA[ChannelIndex] - (int64)TestPixelB;
695   Если (FMath::Abs(Difference) > Tolerance)
697     Возвращает false
700 Возвращает true
```

<a id="sym-816285"></a>

## ComparePixelValues

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 703 · function

```
bool ComparePixelValues(uint8 * ReferenceValue,const FMappedPixel & Pixel,EPixelFormat PixelFormat)
```

AST · строки 703–716

```
705 Выбор ветви — switch (PixelFormat)
707   Ветка PF_A32B32G32R32F
707     Возвращает ComparePixels<uint32>(ReferenceValue, Pixel, 0, 4)
708   Ветка PF_A16B16G16R16
708     Возвращает ComparePixels<uint16>(ReferenceValue, Pixel, 1, 4)
709   Ветка PF_R16G16B16A16_UNORM
709     Возвращает ComparePixels<uint16>(ReferenceValue, Pixel, 1, 4)
710   Ветка PF_FloatRGBA
710     Возвращает ComparePixels<uint16>(ReferenceValue, Pixel, 1, 4)
711   Ветка PF_R8G8B8A8
711     Возвращает ComparePixels<uint8>(ReferenceValue, Pixel, 1, 4)
712   Ветка default
713     Вызывает checkNoEntry()
714     Возвращает false
```

<a id="sym-816286"></a>

## AreTextureColorsEqual

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 719 · function

```
bool AreTextureColorsEqual(const FLinearColor & ClearColorLinear,EPixelFormat PixelFormat,const FMappedPixel & Ptr,uint32 MipWidth,uint32 MipHeight,uint32 Width,uint32 CurrentMipIndex,uint32 CurrentSliceIndex,int64 Tolerance)
```

AST · строки 719–746

```
721 Объявляет — uint32 NumChannels = GPixelFormats[PixelFormat].NumComponents;
722 Объявляет — uint8 TextureColor[16];
723 Вызывает ConvertLinearColorToTextureColor(TextureColor, PixelFormat, ClearColorLinear)
725 Объявляет — FMappedPixel Row = Ptr;
727 Объявляет — EPixelFormat AtlasPixelFormat = PixelFormat;
728 Объявляет — uint32 MappedBytesPerPixel = GPixelFormats[AtlasPixelFormat].BlockBytes;
730 Цикл — for (uint32 Y = 0; Y < MipHeight; ++Y)
732   Объявляет — FMappedPixel Pixel = Row;
734   Цикл — for (uint32 X = 0; X < MipWidth; ++X)
736     Если (!ComparePixels<TBinaryValue>(TextureColor, Pixel, Tolerance, NumChannels))
738       Возвращает false
741     Вызывает Pixel.MoveForward(MappedBytesPerPixel)
743   Вызывает Row.MoveForward(Width * MappedBytesPerPixel)
745 Возвращает true
```

<a id="sym-816287"></a>

## AreTextureColorsEqual

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 748 · function

```
bool AreTextureColorsEqual(const FLinearColor & LinearColor,EPixelFormat PixelFormat,const FMappedPixel & Ptr,uint32 MipWidth,uint32 MipHeight,uint32 Width,uint32 CurrentMipIndex,uint32 CurrentSliceIndex)
```

AST · строки 748–761

```
750 Выбор ветви — switch (PixelFormat)
752   Ветка PF_A32B32G32R32F
752     Возвращает AreTextureColorsEqual<uint32>(LinearColor, PixelFormat, Ptr, MipWidth, MipHeight, Width, CurrentMipIndex, CurrentSliceIndex, 0)
753   Ветка PF_R16G16B16A16_UNORM
753     Возвращает AreTextureColorsEqual<uint16>(LinearColor, PixelFormat, Ptr, MipWidth, MipHeight, Width, CurrentMipIndex, CurrentSliceIndex, 1)
754   Ветка PF_A16B16G16R16
754     Возвращает AreTextureColorsEqual<uint16>(LinearColor, PixelFormat, Ptr, MipWidth, MipHeight, Width, CurrentMipIndex, CurrentSliceIndex, 1)
755   Ветка PF_FloatRGBA
755     Возвращает AreTextureColorsEqual<uint16>(LinearColor, PixelFormat, Ptr, MipWidth, MipHeight, Width, CurrentMipIndex, CurrentSliceIndex, 1)
756   Ветка PF_R8G8B8A8
756     Возвращает AreTextureColorsEqual<uint8>(LinearColor, PixelFormat, Ptr, MipWidth, MipHeight, Width, CurrentMipIndex, CurrentSliceIndex, 1)
757   Ветка default
758     Вызывает checkNoEntry()
759     Возвращает false
```

<a id="sym-816288"></a>

## AllSlicesInRTV

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 763 · function

```
bool AllSlicesInRTV(const FRHITextureDesc & Desc)
```

AST · строки 763–768

```
765 Возвращает (Desc.Dimension == ETextureDimension::Texture3D) || (Desc.Dimension == ETextureDimension::Texture2DArray && !EnumHasAnyFlags(Desc.Flags, TexCreate_TargetArraySlicesIndependently)) || (Desc.Dimension == ETextureDimension::TextureCube && !EnumHasAnyFlags(Desc.Flags, TexCreate_TargetArraySlicesIndependently))
```

<a id="sym-816289"></a>

## DrawColoredQuad

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 770 · function

```
void DrawColoredQuad(FRHICommandListImmediate & RHICmdList,FRHIVertexDeclaration * VertexDeclarationRHI,FRHITexture * RenderTarget,const FVector4f & ConstColor,uint32 TestMipIndex=-1,uint32 TestArrayIndex=-1)
```

AST · строки 770–853

```
772 Объявляет — const FRHITextureDesc& Desc = RenderTarget->GetDesc();
773 Объявляет — bool bAllSlicesInRTV = AllSlicesInRTV(Desc);
774 Если (TestArrayIndex != -1)
776   Вызывает check(!bAllSlicesInRTV)
779 Объявляет — int32 NumMips = (TestMipIndex != -1) ? 1 : Desc.NumMips;
781 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_F(TEXT("DrawColoredQuad - %s"), FColor::Magenta, *GetTextureName(Desc))
783 Объявляет — TShaderRef<FSimpleDrawPSBase> PixelShader = FSimpleDrawPSBase::SelectShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), Desc.Format);
785 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
786 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
787 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
788 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
789 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
790 Записывает в GraphicsPSOInit.PrimitiveType значение EPrimitiveType::PT_TriangleStrip
793 Вызывает check((Desc.Depth == 1) || (Desc.ArraySize == 1))
795 Объявляет — TOptionalShaderMapRef<FWriteToSliceVS> VertexShaderVolume(GetGlobalShaderMap(GMaxRHIFeatureLevel));
796 Объявляет — TShaderMapRef<FSimpleDrawVS> VertexShaderSimple(GetGlobalShaderMap(GMaxRHIFeatureLevel));
798 Если (bAllSlicesInRTV)
800   Объявляет — TOptionalShaderMapRef<FWriteToSliceGS> GeometryShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
801   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
802   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GScreenVertexDeclaration.VertexDeclarationRHI
803   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShaderVolume.GetVertexShader()
804   Вызывает GraphicsPSOInit.BoundShaderState.SetGeometryShader(GeometryShader.GetGeometryShader())
806 Иначе
808   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
809   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение VertexDeclarationRHI
810   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShaderSimple.GetVertexShader()
811   Вызывает GraphicsPSOInit.BoundShaderState.SetGeometryShader(nullptr)
814 Объявляет — int32 StartMipIndex = (TestMipIndex != -1) ? TestMipIndex : 0;
815 Объявляет — int32 EndMipIndex = StartMipIndex + NumMips;
817 Цикл — for (int32 MipIndex = StartMipIndex; MipIndex < EndMipIndex; ++MipIndex)
819   Объявляет — int32 StartSliceIndex = (TestArrayIndex != -1) ? TestArrayIndex : 0;
820   Объявляет — int32 NumSlices = (bAllSlicesInRTV || (TestArrayIndex != -1)) ? 1 : ComputeNumSlices(Desc, MipIndex);
821   Объявляет — int32 EndSliceIndex = StartSliceIndex + NumSlices;
823   Цикл — for (int32 SliceIndex = StartSliceIndex; SliceIndex < EndSliceIndex; ++SliceIndex)
825     Объявляет — uint32 MipWidth = FMath::Max(Desc.Extent.X >> MipIndex, 1);
826     Объявляет — uint32 MipHeight = FMath::Max(Desc.Extent.Y >> MipIndex, 1);
828     Объявляет — FRHIRenderPassInfo RenderPassInfo(RenderTarget, ERenderTargetActions::DontLoad_Store, nullptr, MipIndex, bAllSlicesInRTV ? -1 : SliceIndex);
830     Вызывает RHICmdList.BeginRenderPass(RenderPassInfo, TEXT("Test_Clear_DrawColoredQuad"))
831     Вызывает RHICmdList.SetViewport(0, 0, 0, float(MipWidth), float(MipHeight), 1)
832     Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
833     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
835     Объявляет — FRHIBatchedShaderParameters& ShaderParameters = RHICmdList.GetScratchShaderParameters();
836     Вызывает SetShaderValue(ShaderParameters, PixelShader->TestFillTextureConstant, ConstColor)
837     Вызывает RHICmdList.SetBatchedShaderParameters(PixelShader.GetPixelShader(), ShaderParameters)
839     Если (bAllSlicesInRTV)
841       Объявляет — FVolumeBounds VolumeBounds(MipWidth);
842       Записывает в VolumeBounds.MaxZ значение (Desc.Dimension == ETextureDimension::Texture3D) ? FMath::Max(Desc.Depth >> MipIndex, 1) : Desc.ArraySize
843       Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShaderVolume, VolumeBounds, FIntVector(VolumeBounds.MaxX - VolumeBounds.MinX))
844       Вызывает RasterizeToVolumeTexture(RHICmdList, VolumeBounds)
846     Иначе
848       Вызывает RHICmdList.DrawPrimitive(0, 1, 1)
850     Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-816290"></a>

## FTestBatchRequestIteration::CollectTextureOperations

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 858 · function

```
uint32 FTestBatchRequestIteration::CollectTextureOperations(FTextureRHIRef Texture)
```

AST · строки 858–897

```
860 Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
861 Объявляет — bool bIndependentRTVPerSlice = Desc.Dimension == ETextureDimension::Texture2D || EnumHasAnyFlags(Desc.Flags, TexCreate_TargetArraySlicesIndependently);
863 Вызывает check(Desc.Depth == 1 || Desc.ArraySize == 1)
864 Объявляет — uint32 ReadbackWidth = Desc.Extent.X * Desc.Depth * Desc.ArraySize;
865 Объявляет — uint32 ReadbackHeight = Desc.Extent.Y * (Desc.NumMips > 1 ? 2 : 1);
867 Объявляет — uint32 NumTestOperations = 0;
868 Если (bIndependentRTVPerSlice)
871   Цикл — for (int32 TestMipIndex = 0; TestMipIndex < Desc.NumMips; ++TestMipIndex)
873     Объявляет — int32 NumSlices = ComputeNumSlices(Desc, TestMipIndex);
874     Цикл — for (int32 TestArrayIndex = 0; TestArrayIndex < NumSlices; ++TestArrayIndex)
876       Вызывает TestOperations.Add(FTestOperation{ Texture , FStagingData(), FStagingData(), TestMipIndex , TestArrayIndex })
877       Операция — ++NumTestOperations
881 Иначе
883   Если (Desc.IsTexture3D())
885     Вызывает TestOperations.Add(FTestOperation{ Texture , FStagingData(), FStagingData(), 0 , -1 })
886     Операция — ++NumTestOperations
888   Иначе
888     Если (Desc.IsTextureArray())
891       Вызывает TestOperations.Add(FTestOperation{ Texture , FStagingData(), FStagingData(), 0 , -1 })
892       Операция — ++NumTestOperations
896 Возвращает NumTestOperations
```

<a id="sym-816291"></a>

## FTextureTestTasks::SetTestStageFailure

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 911 · function

```
void FTextureTestTasks::SetTestStageFailure(ETestStage TestStage,int32 MipIndex,int32 SliceIndex)
```

AST · строки 911–919

```
913 Если (TestStageFailure.TestStage == ETestStage_Unknown)
915   Записывает в TestStageFailure.MipIndex значение MipIndex
916   Записывает в TestStageFailure.SliceIndex значение SliceIndex
917   Записывает в TestStageFailure.TestStage значение TestStage
```

<a id="sym-816292"></a>

## FTextureTestTasks::GetSubsequentsMode

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 921 · function

```
ESubsequentsMode::Type FTextureTestTasks::GetSubsequentsMode()
```

AST · строки 921–921

```
921 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-816293"></a>

## FTextureTestTasks::GetStatId

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 922 · function

```
TStatId FTextureTestTasks::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTextureTestTasks, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 922–922

```
922 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTextureTestTasks, STATGROUP_TaskGraphTasks)
```

<a id="sym-816294"></a>

## FTextureTestTasks::GetDesiredThread

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 923 · function

```
ENamedThreads::Type FTextureTestTasks::GetDesiredThread()
```

AST · строки 923–923

```
923 Возвращает ENamedThreads::AnyHiPriThreadHiPriTask
```

<a id="sym-816295"></a>

## FTextureTestTasks::FTextureTestTasks

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 925 · function

```
FTextureTestTasks::FTextureTestTasks(const TArrayView<FTestOperation> & InTestOperations,FTestContext & TestContext,const FRHITextureDesc & InDesc,bool bInReportResultsOnEnd)
```

AST · строки 925–931

```
926 Инициализирует — : TestOperations(InTestOperations) , TaskTestContext(&TestContext) , Desc(InDesc) , bReportResultsOnEnd(bInReportResultsOnEnd) , TaskTextureIndex(TestContext.BatchStartTextureIndex)
931 Пустое тело функции.
```

<a id="sym-816296"></a>

## FTextureTestTasks::ProcessDrawResults

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 933 · function

```
bool FTextureTestTasks::ProcessDrawResults()
```

AST · строки 933–961

```
935 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT("VerifyTextureData_Draw", FColor::Magenta)
936 Объявляет — bool bProcessDrawResults = true;
937 Перебор — for (FTestOperation& TestOperation : TestOperations)
939   Если (TestOperation.DrawResult.StagingTexture == nullptr)
940     Переходит к следующей итерации — continue;
942   Объявляет — bool bTestSuccess = VerifyTextureData(TestOperation.DrawResult, TestOperation.SourceTexture, [&](const FMappedPixel& Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 CurrentMipIndex, uint32 CurrentSliceIndex, EPixelFormat PixelFormat) { if (!AreTextureColorsEqual(TaskTestContext->SentinelColor, TestOperation.SourceTexture->GetDesc().Format, Ptr, MipWidth, MipHeight, Width, CurrentMipIndex, CurrentSliceIndex)) { SetTestStageFailure(ETestStage_Draw, CurrentMipIndex, CurrentSliceIndex); return false; } return true; });
953   Если (!bTestSuccess)
955     Записывает в bProcessDrawResults значение false
956     Выходит из ближайшего цикла или switch — break;
960 Возвращает bProcessDrawResults
```

<a id="sym-816297"></a>

## FTextureTestTasks::ProcessDrawResults::__anon48ac80eb0102

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 944 · function

```
FTextureTestTasks::ProcessDrawResults::__anon48ac80eb0102(const FMappedPixel& Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 CurrentMipIndex, uint32 CurrentSliceIndex, EPixelFormat PixelFormat)
```

Лямбда AST · строки 944–951

```
943 Захват лямбды — [&]
945 Если (!AreTextureColorsEqual(TaskTestContext->SentinelColor, TestOperation.SourceTexture->GetDesc().Format, Ptr, MipWidth, MipHeight, Width, CurrentMipIndex, CurrentSliceIndex))
947   Вызывает SetTestStageFailure(ETestStage_Draw, CurrentMipIndex, CurrentSliceIndex)
948   Возвращает false
950 Возвращает true
```

<a id="sym-816298"></a>

## FTextureTestTasks::ProcessClearResults

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 963 · function

```
uint32 FTextureTestTasks::ProcessClearResults()
```

AST · строки 963–999

```
965 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT("VerifyTextureData_Clear", FColor::Magenta)
966 Объявляет — uint32 NumClearSuccess = 0;
967 Перебор — for (FTestOperation& TestOperation : TestOperations)
969   Если (TestOperation.ClearResult.StagingTexture == nullptr)
970     Переходит к следующей итерации — continue;
972   Объявляет — bool bTestSuccess = VerifyTextureData(TestOperation.ClearResult, TestOperation.SourceTexture, [&](const FMappedPixel& Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 CurrentMipIndex, uint32 CurrentSliceIndex, EPixelFormat PixelFormat) { FVector4f SelectedColor = TaskTestContext->SentinelColor; // make sure that clear only wrote where it's supposed to be and have the sentinel value from the draw still here
					// In case we provided -1 as a slice index, ignore the current slice since we're supposed to have clear all of them if (CurrentMipIndex == TestOperation.TestMipIndex && (CurrentSliceIndex == TestOperation.TestArrayIndex || TestOperation.TestArrayIndex == -1)) { SelectedColor = TestOperation.SourceTexture->GetClearColor(); } if (!AreTextureColorsEqual(SelectedColor, TestOperation.SourceTexture->GetDesc().Format, Ptr, MipWidth, MipHeight, Width, CurrentMipIndex, CurrentSliceIndex)) { SetTestStageFailure(ETestStage_Clear, CurrentMipIndex, CurrentSliceIndex); return false; } return true; } );
992   Если (bTestSuccess)
994     Операция — ++NumClearSuccess
998 Возвращает NumClearSuccess
```

<a id="sym-816299"></a>

## FTextureTestTasks::ProcessClearResults::__anon48ac80eb0202

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 974 · function

```
FTextureTestTasks::ProcessClearResults::__anon48ac80eb0202(const FMappedPixel& Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 CurrentMipIndex, uint32 CurrentSliceIndex, EPixelFormat PixelFormat)
```

Лямбда AST · строки 974–989

```
973 Захват лямбды — [&]
975 Объявляет — FVector4f SelectedColor = TaskTestContext->SentinelColor;
978 Если (CurrentMipIndex == TestOperation.TestMipIndex && (CurrentSliceIndex == TestOperation.TestArrayIndex || TestOperation.TestArrayIndex == -1))
980   Записывает в SelectedColor значение TestOperation.SourceTexture->GetClearColor()
983 Если (!AreTextureColorsEqual(SelectedColor, TestOperation.SourceTexture->GetDesc().Format, Ptr, MipWidth, MipHeight, Width, CurrentMipIndex, CurrentSliceIndex))
985   Вызывает SetTestStageFailure(ETestStage_Clear, CurrentMipIndex, CurrentSliceIndex)
986   Возвращает false
988 Возвращает true
```

<a id="sym-816300"></a>

## FTextureTestTasks::DoWork

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1001 · function

```
void FTextureTestTasks::DoWork()
```

AST · строки 1001–1016

```
1003 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_F(TEXT("TextureTestTask %s"), FColor::Magenta, *GetTextureName(Desc))
1004 Объявляет — uint32 NumClearSuccess =0;
1005 Если (ProcessDrawResults())
1007   Записывает в NumClearSuccess значение ProcessClearResults()
1010 Если (bReportResultsOnEnd)
1012   Вызывает TaskTestContext->SetClearTestResult(TaskTextureIndex, NumClearSuccess, TestStageFailure)
1015 Вызывает OnWorkDone()
```

<a id="sym-816301"></a>

## FTextureTestTasks::DoTask

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1018 · function

```
void FTextureTestTasks::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление DoWork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1018–1021

```
1020 Вызывает DoWork()
```

<a id="sym-816302"></a>

## FTextureTestTasks::OnWorkDone

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1023 · function

```
void FTextureTestTasks::OnWorkDone()
```

Передаёт управление TaskTestContext->StagingTexturePool.ReturnToPool с аргументами TestOperations. Сам вызов записан как отдельная инструкция.

AST · строки 1023–1026

```
1025 Вызывает TaskTestContext->StagingTexturePool.ReturnToPool(TestOperations)
```

<a id="sym-816303"></a>

## CreateTextureTestTasks

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1030 · function

```
FGraphEventRef CreateTextureTestTasks(const TArrayView<FTestOperation> & TestOperations,FTestContext & TestContext,const FRHITextureDesc & Desc,bool bInReportResultsOnEnd)
```

AST · строки 1030–1044

```
1032 Если (GSerialTextureTestTask)
1034   Объявляет — FTextureTestTasks TextureTestTasks(TestOperations, TestContext, Desc, bInReportResultsOnEnd);
1035   Вызывает TextureTestTasks.DoWork()
1036   Объявляет — FGraphEventRef GraphEventRef = FGraphEvent::CreateGraphEvent();
1037   Вызывает GraphEventRef->DispatchSubsequents()
1038   Возвращает GraphEventRef
1040 Иначе
1042   Возвращает TGraphTask<FTextureTestTasks>::CreateTask().ConstructAndDispatchWhenReady(TestOperations, TestContext, Desc, bInReportResultsOnEnd)
```

<a id="sym-816304"></a>

## DispatchTestValidation

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1046 · function

```
TArray<FGraphEventRef> DispatchTestValidation(const TArrayView<FTestOperation> & TestOperations,FTestContext & TestContext,const FRHITextureDesc & Desc,bool bInReportResultsOnEnd)
```

AST · строки 1046–1064

```
1048 Объявляет — TArray<FGraphEventRef> AllGraphEvents;
1049 Если (Desc.ArraySize * Desc.Depth > 1)
1051   Объявляет — TArrayView<FTestOperation> TestOperationsCopy = TestOperations;
1052   Цикл с условием — while (!TestOperationsCopy.IsEmpty())
1054     Вызывает AllGraphEvents.Add(CreateTextureTestTasks(TestOperationsCopy.Left(1), TestContext, Desc, bInReportResultsOnEnd))
1055     Записывает в TestOperationsCopy значение TestOperationsCopy.RightChop(1)
1059 Иначе
1061   Вызывает AllGraphEvents.Add(CreateTextureTestTasks(TestOperations, TestContext, Desc, bInReportResultsOnEnd))
1063 Возвращает AllGraphEvents
```

<a id="sym-816305"></a>

## WaitOnDispatchTestValidation

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1066 · function

```
void WaitOnDispatchTestValidation(FRHICommandListImmediate & RHICmdList,TArray<FGraphEventRef> & AllGraphEvents,int32 MaxTasksToWait=INT32_MAX)
```

AST · строки 1066–1093

```
1068 Объявляет — int32 NumGraphEventsToWait = FMath::Min(MaxTasksToWait, AllGraphEvents.Num());
1069 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_F(TEXT("WaitForTaskToFinish %d / %d"), FColor::Magenta, NumGraphEventsToWait, AllGraphEvents.Num())
1071 Объявляет — int32 GraphEventIndex = 0;
1072 Цикл — for (; GraphEventIndex < NumGraphEventsToWait; ++GraphEventIndex)
1074   Объявляет — FGraphEventRef& GraphEvent = AllGraphEvents[GraphEventIndex];
1075   Вызывает GraphEvent->Wait()
1078 Если (NumGraphEventsToWait < AllGraphEvents.Num())
1080   Объявляет — TArray<FGraphEventRef> NewGraphArray;
1081   Вызывает NewGraphArray.Reserve(AllGraphEvents.Num() - NumGraphEventsToWait)
1082   Цикл — for (; GraphEventIndex < AllGraphEvents.Num(); ++GraphEventIndex)
1084     Вызывает NewGraphArray.Add(AllGraphEvents[GraphEventIndex])
1087   Записывает в AllGraphEvents значение NewGraphArray
1089 Иначе
1091   Вызывает AllGraphEvents.Empty()
```

<a id="sym-816306"></a>

## BlockGPUAndLaunchTestTasks

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1095 · function

```
void BlockGPUAndLaunchTestTasks(FRHICommandListImmediate & RHICmdList,const TArrayView<FTestOperation> & TestOperationGroup,FTestContext & TestContext,FRHITexture * SourceTexture)
```

AST · строки 1095–1111

```
1099 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT("Test_ClearTexture_BlockUntilGPUIdle", FColor::Magenta)
1100 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1103 Перебор — for (FTestOperation& TestOperation : TestOperationGroup)
1105   Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT("Test_ClearTexture_MapStagingSurfaces", FColor::Magenta)
1106   Вызывает MapStagingSurfaces(RHICmdList, TestOperation.DrawResult)
1107   Вызывает MapStagingSurfaces(RHICmdList, TestOperation.ClearResult)
1110 Вызывает TestContext.AllEvents.Append(DispatchTestValidation(TestOperationGroup, TestContext, SourceTexture->GetDesc(), true))
```

<a id="sym-816307"></a>

## ProcessTestOperations

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1113 · function

```
void ProcessTestOperations(FRHICommandListImmediate & RHICmdList,FTestBatchRequestIteration & TestBatchRequestIteration,FRHITexture * SourceTexture,FRHIShaderResourceView * SourceSRV,FTestContext & TestContext)
```

AST · строки 1113–1186

```
1115 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT(TEXT("ProcessTestOperations"), FColor::Magenta)
1119 Объявляет — FStagingTexturePool& StagingTexturePool = TestContext.StagingTexturePool;
1120 Объявляет — const FVertexDeclarationRHIRef& VertexDeclarationRHI = TestContext.VertexDeclarationRHI;
1121 Объявляет — const FVector4f& SentinelColor = TestContext.SentinelColor;
1124 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_F(TEXT("%d Clears"), FColor::Magenta, TestBatchRequestIteration.TestOperations.Num())
1125 Объявляет — int32 TestOperationGroupStart = 0;
1126 Объявляет — int32 TestOperationGroupEnd = 0;
1127 Объявляет — int32 TextureAllocated = 0;
1129 Перебор — for (FTestOperation& TestOperation : TestBatchRequestIteration.TestOperations)
1131   Вызывает CLEAR_TEST_SCOPED_DRAW_EVENTF(RHICmdList, ClearTextureTest, TEXT("Test mip %d slice %d"), TestOperation.TestMipIndex, TestOperation.TestArrayIndex)
1133   Объявляет — FUnorderedAccessViewRHIRef TmpTexture2DAtlasUAV;
1134   Объявляет — FTextureRHIRef TmpTexture2DAtlas = StagingTexturePool.CreateTexture2DAtlasRTFromPool(RHICmdList, TestOperation.SourceTexture->GetDesc().Format, &TmpTexture2DAtlasUAV);
1136   Объявляет — FTextureRHIRef Texture = TestOperation.SourceTexture;
1137   Объявляет — int32 TestArrayIndex = TestOperation.TestArrayIndex;
1138   Объявляет — int32 TestMipIndex = TestOperation.TestMipIndex;
1139   Вызывает check(SourceTexture == Texture)
1142   Вызывает CLEAR_TEST_SCOPED_DRAW_EVENT(RHICmdList, Verify_sentinel)
1143   Записывает в TestOperation.DrawResult.StagingTexture значение StagingTexturePool.CreateTexture2DAtlasStagingFromPool(RHICmdList, TestOperation.SourceTexture->GetDesc().Format)
1144   Операция — ++TextureAllocated
1145   Вызывает CopyTextureToUnpackedStaging(RHICmdList, SourceTexture, SourceSRV, TmpTexture2DAtlas, TmpTexture2DAtlasUAV, TestOperation.DrawResult.StagingTexture, VertexDeclarationRHI)
1146   Вызывает RHICmdList.Transition(FRHITransitionInfo(Texture, ERHIAccess::SRVCompute, ERHIAccess::RTV))
1149   Вызывает CLEAR_TEST_SCOPED_DRAW_EVENT(RHICmdList, Clear_and_Verify_pattern)
1150   Записывает в TestOperation.ClearResult.StagingTexture значение StagingTexturePool.CreateTexture2DAtlasStagingFromPool(RHICmdList, TestOperation.SourceTexture->GetDesc().Format)
1151   Операция — ++TextureAllocated
1152   Объявляет — FRHIRenderPassInfo RenderPassInfo(Texture.GetReference(), ERenderTargetActions::Clear_Store, nullptr, TestMipIndex, TestArrayIndex);
1153   Вызывает RHICmdList.BeginRenderPass(RenderPassInfo, TEXT("Test_Clear_DrawColoredQuad"))
1154   Вызывает RHICmdList.EndRenderPass()
1156   Вызывает RHICmdList.Transition(FRHITransitionInfo(Texture, ERHIAccess::RTV, ERHIAccess::SRVCompute))
1158   Вызывает CopyTextureToUnpackedStaging(RHICmdList, SourceTexture, SourceSRV, TmpTexture2DAtlas, TmpTexture2DAtlasUAV, TestOperation.ClearResult.StagingTexture, VertexDeclarationRHI)
1161   Вызывает CLEAR_TEST_SCOPED_DRAW_EVENT(RHICmdList, Draw_mip_to_sentinel)
1162   Вызывает RHICmdList.Transition(FRHITransitionInfo(Texture, ERHIAccess::SRVCompute, ERHIAccess::RTV))
1163   Вызывает DrawColoredQuad(RHICmdList, VertexDeclarationRHI, Texture, SentinelColor, TestMipIndex, TestArrayIndex)
1164   Вызывает RHICmdList.Transition(FRHITransitionInfo(Texture, ERHIAccess::RTV, ERHIAccess::SRVCompute))
1167   Операция — ++TestOperationGroupEnd
1170   Если (TextureAllocated + 2 > GMaxStagingTexturesToAllocate)
1172     Объявляет — TArrayView<FTestOperation> TestOperationGroup = MakeArrayView(&TestBatchRequestIteration.TestOperations[TestOperationGroupStart], TestOperationGroupEnd - TestOperationGroupStart);
1173     Вызывает BlockGPUAndLaunchTestTasks(RHICmdList, TestOperationGroup, TestContext, SourceTexture)
1174     Записывает в TestOperationGroupStart значение TestOperationGroupEnd
1175     Записывает в TextureAllocated значение 0
1179 Если (TestOperationGroupEnd > TestOperationGroupStart)
1181   Объявляет — TArrayView<FTestOperation> TestOperationGroup = MakeArrayView(&TestBatchRequestIteration.TestOperations[TestOperationGroupStart], TestOperationGroupEnd - TestOperationGroupStart);
1182   Вызывает BlockGPUAndLaunchTestTasks(RHICmdList, TestOperationGroup, TestContext, SourceTexture)
```

<a id="sym-816308"></a>

## FillClearAndTest

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1188 · function

```
void FillClearAndTest(FRHICommandListImmediate & RHICmdList,FRHITexture * SourceTexture,FRHIShaderResourceView * SourceSRV,FTestContext & TestContext)
```

AST · строки 1188–1229

```
1192 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT(TEXT("Fill_Validate"), FColor::Magenta)
1194 Объявляет — FTestOperation TestOperation = FTestOperation{ SourceTexture, FStagingData(), FStagingData(), -1, -1 };
1196 Объявляет — FUnorderedAccessViewRHIRef TmpTexture2DAtlasUAV;
1197 Объявляет — FTextureRHIRef TmpTexture2DAtlas = TestContext.StagingTexturePool.CreateTexture2DAtlasRTFromPool(RHICmdList, SourceTexture->GetDesc().Format, &TmpTexture2DAtlasUAV);
1198 Записывает в TestOperation.DrawResult.StagingTexture значение TestContext.StagingTexturePool.CreateTexture2DAtlasStagingFromPool(RHICmdList, TestOperation.SourceTexture->GetDesc().Format)
1201 Вызывает CLEAR_TEST_SCOPED_DRAW_EVENT(RHICmdList, Fill_whole_texture_to_sentinel)
1202 Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::SRVCompute, ERHIAccess::RTV))
1203 Вызывает DrawColoredQuad(RHICmdList, TestContext.VertexDeclarationRHI, SourceTexture, TestContext.SentinelColor)
1207 Вызывает CLEAR_TEST_SCOPED_DRAW_EVENT(RHICmdList, Verify_sentinel)
1208 Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::RTV, ERHIAccess::SRVCompute))
1209 Вызывает CopyTextureToUnpackedStaging(RHICmdList, SourceTexture, SourceSRV, TmpTexture2DAtlas, TmpTexture2DAtlasUAV, TestOperation.DrawResult.StagingTexture, TestContext.VertexDeclarationRHI)
1213 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1215 Вызывает MapStagingSurfaces(RHICmdList, TestOperation.DrawResult)
1217 Объявляет — TArray<FTestOperation> TestOperations;
1218 Вызывает TestOperations.Add(TestOperation)
1219 Объявляет — TArray<FGraphEventRef> AllEvents = DispatchTestValidation(TestOperations, TestContext, SourceTexture->GetDesc(), false);
1220 Вызывает WaitOnDispatchTestValidation(RHICmdList, AllEvents)
1223 Объявляет — FTestBatchRequestIteration TestBatchRequestIteration = {};
1224 Объявляет — uint32 ExpectedNumClears = TestBatchRequestIteration.CollectTextureOperations(SourceTexture);
1225 Вызывает TestContext.SetExpectedNumClears(0, ExpectedNumClears)
1227 Вызывает ProcessTestOperations(RHICmdList, TestBatchRequestIteration, SourceTexture, SourceSRV, TestContext)
```

<a id="sym-816309"></a>

## WriteTestData

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1231 · function

```
void WriteTestData(void * Ptr,int32 Width,int32 Height,int32 Stride,uint32 MipIndex,uint32 SliceIndex,EPixelFormat PixelFormat)
```

AST · строки 1231–1251

```
1233 Объявляет — const float ColorMultiplier = (PixelFormat == PF_R8G8B8A8) ? 1.0f / 255.0f : 1.0f;
1234 Объявляет — const uint32 BytesPerPixel = GPixelFormats[PixelFormat].BlockBytes;
1234 Операция — ;
1236 Объявляет — uint8* Row = (uint8*)Ptr;
1237 Цикл — for (int32 Y = 0; Y < Height; ++Y)
1239   Объявляет — uint8* Pixel = Row;
1240   Цикл — for (int32 X = 0; X < Width; ++X)
1242     Объявляет — uint8 TextureColor[16];
1243     Объявляет — FLinearColor LinearColor(X * ColorMultiplier, Y * ColorMultiplier, MipIndex * ColorMultiplier, SliceIndex * ColorMultiplier);
1244     Вызывает ConvertLinearColorToTextureColor(TextureColor, PixelFormat, LinearColor)
1245     Вызывает FMemory::Memcpy(Pixel, TextureColor, BytesPerPixel)
1246     Обновляет Pixel операцией += с BytesPerPixel
1249   Обновляет Row операцией += с Stride
```

<a id="sym-816310"></a>

## CheckTestData

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1253 · function

```
bool CheckTestData(const FMappedPixel & Ptr,uint32 MipWidth,uint32 MipHeight,uint32 Width,uint32 MipIndex,uint32 SliceIndex,EPixelFormat PixelFormat)
```

AST · строки 1253–1278

```
1255 Объявляет — const float ColorMultiplier = (PixelFormat == PF_R8G8B8A8) ? 1.0f / 255.0f : 1.0f;
1256 Объявляет — FMappedPixel Row = Ptr;
1258 Объявляет — EPixelFormat AtlasPixelFormat = PixelFormat;
1259 Объявляет — uint32 MappedBytesPerPixel = GPixelFormats[AtlasPixelFormat].BlockBytes;
1261 Цикл — for (uint32 Y = 0; Y < MipHeight; ++Y)
1263   Объявляет — FMappedPixel Pixel = Row;
1264   Цикл — for (uint32 X = 0; X < MipWidth; ++X)
1266     Объявляет — uint8 TextureColor[16];
1267     Объявляет — FLinearColor LinearColor(X * ColorMultiplier, Y * ColorMultiplier, MipIndex * ColorMultiplier, SliceIndex * ColorMultiplier);
1268     Вызывает ConvertLinearColorToTextureColor(TextureColor, PixelFormat, LinearColor)
1269     Если (!ComparePixelValues(TextureColor, Pixel, PixelFormat))
1271       Возвращает false
1273     Вызывает Pixel.MoveForward(MappedBytesPerPixel)
1275   Вызывает Row.MoveForward(Width * MappedBytesPerPixel)
1277 Возвращает true
```

<a id="sym-816311"></a>

## CreateClearTextureSRV

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1280 · function

```
FShaderResourceViewRHIRef CreateClearTextureSRV(FRHICommandListImmediate & RHICmdList,FRHITexture * Texture)
```

AST · строки 1280–1298

```
1282 Если (!GUseCustomSRV)
1284   Возвращает nullptr
1286 Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
1287 Объявляет — int32 NumSlices = ComputeNumSlices(Desc, 0);
1288 Объявляет — ETextureDimension SRVDimension = Desc.IsTextureCube() ? ETextureDimension::Texture2DArray : Desc.Dimension;
1289 Объявляет — FRHIViewDesc::FTextureSRV::FInitializer CreateDesc = FRHIViewDesc::CreateTextureSRV().SetDimension(SRVDimension) .SetFormat(Desc.Format) .SetMipRange(0, Desc.NumMips) .SetArrayRange(0, Desc.IsTexture3D() ? 1 : NumSlices) .SetPlane(ERHITexturePlane::Primary) ;
1296 Возвращает RHICmdList.CreateShaderResourceView(Texture, CreateDesc)
```

<a id="sym-816312"></a>

## TestDrawAtlasing

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1301 · function

```
bool TestDrawAtlasing(FRHICommandListImmediate & RHICmdList,FVertexDeclarationRHIRef VertexDeclarationRHI,const FRHITextureCreateDesc & RHITextureCreateDesc)
```

AST · строки 1301–1369

```
1303 Объявляет — FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(RHITextureCreateDesc);
1306 Цикл — for (uint32 MipIndex=0; MipIndex < RHITextureCreateDesc.NumMips; ++MipIndex)
1308   Объявляет — int32 NumSlices = ComputeNumSlices(RHITextureCreateDesc, MipIndex);
1309   Цикл — for (int32 SliceIndex=0; SliceIndex < NumSlices; ++SliceIndex)
1311     Объявляет — void* Data;
1312     Объявляет — uint32 Stride;
1313     Объявляет — uint32 MipWidth = FMath::Max(RHITextureCreateDesc.Extent.X >> MipIndex, 1);
1314     Объявляет — uint32 MipHeight = FMath::Max(RHITextureCreateDesc.Extent.Y >> MipIndex, 1);
1316     Выбор ветви — switch (RHITextureCreateDesc.Dimension)
1318       Ветка ETextureDimension::Texture2D
1319         Записывает в Data значение RHICmdList.LockTexture2D(SourceTexture, MipIndex, RLM_WriteOnly, Stride, false)
1320         Вызывает WriteTestData(Data, MipWidth, MipHeight, Stride, MipIndex, SliceIndex, RHITextureCreateDesc.Format)
1321         Вызывает RHICmdList.UnlockTexture2D(SourceTexture, MipIndex, false)
1322         Выходит из ближайшего цикла или switch — break;
1323       Ветка ETextureDimension::TextureCubeArray
1324         Записывает в Data значение RHICmdList.LockTextureCubeFace(SourceTexture, SliceIndex%6, SliceIndex/6, MipIndex, RLM_WriteOnly, Stride, false)
1325         Вызывает WriteTestData(Data, MipWidth, MipHeight, Stride, MipIndex, SliceIndex, RHITextureCreateDesc.Format)
1326         Вызывает RHICmdList.UnlockTextureCubeFace(SourceTexture, SliceIndex % 6, SliceIndex / 6, MipIndex, false)
1327         Выходит из ближайшего цикла или switch — break;
1328       Ветка ETextureDimension::TextureCube
1329         Записывает в Data значение RHICmdList.LockTextureCubeFace(SourceTexture, SliceIndex, 0, MipIndex, RLM_WriteOnly, Stride, false)
1330         Вызывает WriteTestData(Data, MipWidth, MipHeight, Stride, MipIndex, SliceIndex, RHITextureCreateDesc.Format)
1331         Вызывает RHICmdList.UnlockTextureCubeFace(SourceTexture, SliceIndex, 0, MipIndex, false)
1332         Выходит из ближайшего цикла или switch — break;
1333       Ветка ETextureDimension::Texture2DArray
1334         Записывает в Data значение RHICmdList.LockTexture2DArray(SourceTexture, SliceIndex, MipIndex, RLM_WriteOnly, Stride, false)
1335         Вызывает WriteTestData(Data, MipWidth, MipHeight, Stride, MipIndex, SliceIndex, RHITextureCreateDesc.Format)
1336         Вызывает RHICmdList.UnlockTexture2DArray(SourceTexture, SliceIndex, MipIndex, false)
1337         Выходит из ближайшего цикла или switch — break;
1338       Ветка ETextureDimension::Texture3D
1340         Объявляет — FUpdateTextureRegion3D UpdateTextureRegion3D(FIntVector(0, 0, SliceIndex), FIntVector::ZeroValue, FIntVector(MipWidth, MipHeight, 1));
1341         Объявляет — FUpdateTexture3DData UpdateTexture3DData = RHICmdList.BeginUpdateTexture3D(SourceTexture, MipIndex, UpdateTextureRegion3D);
1342         Вызывает WriteTestData(UpdateTexture3DData.Data, MipWidth, MipHeight, UpdateTexture3DData.RowPitch, MipIndex, SliceIndex, RHITextureCreateDesc.Format)
1343         Вызывает RHICmdList.EndUpdateTexture3D(UpdateTexture3DData)
1345         Выходит из ближайшего цикла или switch — break;
1346       Ветка default
1347         Вызывает checkNoEntry()
1348         Выходит из ближайшего цикла или switch — break;
1353 Объявляет — FShaderResourceViewRHIRef SourceTextureSRV = CreateClearTextureSRV(RHICmdList, SourceTexture);
1355 Объявляет — FUnorderedAccessViewRHIRef TmpTexture2DAtlasUAV;
1356 Объявляет — FTextureRHIRef TmpTexture2DAtlas = CreateTexture2DAtlasRT(RHICmdList, SourceTexture->GetDesc().Format, &TmpTexture2DAtlasUAV);
1357 Объявляет — FTextureRHIRef DestTextureStaging = CreateTexture2DAtlasStaging(RHICmdList, SourceTexture->GetDesc().Format);
1359 Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTextureStaging, ERHIAccess::CPURead, ERHIAccess::CopyDest))
1360 Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTexture, ERHIAccess::CopySrc, ERHIAccess::SRVCompute))
1361 Вызывает CopyTextureToUnpackedStaging(RHICmdList, SourceTexture, SourceTextureSRV, TmpTexture2DAtlas, TmpTexture2DAtlasUAV, DestTextureStaging, VertexDeclarationRHI)
1363 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1364 Объявляет — FStagingData DrawResult{ DestTextureStaging };
1365 Вызывает MapStagingSurfaces(RHICmdList, DrawResult)
1366 Объявляет — bool bTestSuccess = VerifyTextureData(DrawResult, SourceTexture, CheckTestData);
1367 Вызывает UnmapStagingSurfaces(RHICmdList, DrawResult)
1368 Возвращает bTestSuccess
```

<a id="sym-816313"></a>

## FRHIClearTextureTests::Test_ClearTexture

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1371 · function

```
bool FRHIClearTextureTests::Test_ClearTexture(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1371–1627

```
1373 Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT("Test_ClearTexture", FColor::Magenta)
1375 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
1377 Объявляет — FVertexDeclarationElementList VertexDeclarationElements;
1378 Объявляет — FVertexDeclarationRHIRef VertexDeclarationRHI = PipelineStateCache::GetOrCreateVertexDeclaration(VertexDeclarationElements);
1380 Объявляет — const TArray<EPixelFormat> PixelFormatsArray = { PF_R8G8B8A8, PF_FloatRGBA, PF_A32B32G32R32F };
1381 Объявляет — const TArray<uint32> NumMipsArray = { 1, 0 };
1382 Объявляет — const TArray<ETextureDimension> TextureDimensionArray = { ETextureDimension::Texture2D, ETextureDimension::Texture2DArray, ETextureDimension::Texture3D, ETextureDimension::TextureCube, ETextureDimension::TextureCubeArray };
1383 Объявляет — const TArray<ETextureCreateFlags> TextureCreateFlagsArray = { TexCreate_None, TexCreate_DisableDCC, TexCreate_NoFastClear };
1384 Объявляет — const TArray<int32> ExtentsArray = { 16, 128 };
1385 Объявляет — const TArray<int32> DepthOrArraySizeArray = { 1, 0 };
1386 Объявляет — TArray<FVector4f> ClearColorLinearArray = { FVector4f(0.0f, 0.0f, 0.0f, 0.0f) , FVector4f(0.0f, 0.0f, 0.0f, 1.0f) , FVector4f(1.0f, 1.0f, 1.0f, 0.0f) , FVector4f(1.0f, 1.0f, 1.0f, 1.0f) , FVector4f(0.2345f, 0.8499f, 0.00145f, 0.417f) };
1401 Объявляет — bool bTestDrawAtlasing = true;
1403 Если (GValidateDrawAtlasing)
1406   Перебор — for (EPixelFormat PixelFormat : PixelFormatsArray)
1408     Обновляет bTestDrawAtlasing операцией &= с TestDrawAtlasing(RHICmdList, VertexDeclarationRHI, FRHITextureCreateDesc::Create2D(TEXT("SourceTexture"), 128, 128, PixelFormat).SetNumMips(8).SetInitialState(ERHIAccess::CopySrc))
1411     Обновляет bTestDrawAtlasing операцией &= с TestDrawAtlasing(RHICmdList, VertexDeclarationRHI, FRHITextureCreateDesc::CreateCube(TEXT("SourceTexture"), 32, PixelFormat).SetNumMips(6).SetInitialState(ERHIAccess::CopySrc))
1414     Обновляет bTestDrawAtlasing операцией &= с TestDrawAtlasing(RHICmdList, VertexDeclarationRHI, FRHITextureCreateDesc::CreateCubeArray(TEXT("SourceTexture"), 32, 3, PixelFormat).SetNumMips(6).SetInitialState(ERHIAccess::CopySrc))
1417     Обновляет bTestDrawAtlasing операцией &= с TestDrawAtlasing(RHICmdList, VertexDeclarationRHI, FRHITextureCreateDesc::Create2DArray(TEXT("SourceTexture"), 32, 32, 5, PixelFormat).SetNumMips(6).SetInitialState(ERHIAccess::CopySrc))
1420     Обновляет bTestDrawAtlasing операцией &= с TestDrawAtlasing(RHICmdList, VertexDeclarationRHI, FRHITextureCreateDesc::Create3D(TEXT("SourceTexture"), 32, 32, 5, PixelFormat).SetNumMips(1).SetInitialState(ERHIAccess::CopySrc))
1423     Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
1428 Если (!bTestDrawAtlasing)
1430   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Test_ClearTexture\" 2D atlasing failed, aborting")
1431   Возвращает false
1434 Объявляет — bool bSupportsSM5 = IsFeatureLevelSupported(GMaxRHIShaderPlatform, ERHIFeatureLevel::SM5);
1437 Объявляет — auto AddValidTextureDescIfValid = [bSupportsSM5](const FRHITextureCreateDesc& InRHITextureCreateDesc, TArray<FRHITextureCreateDesc>& OutRHITextureCreateDescs) { FRHITextureCreateDesc RHITextureCreateDesc = InRHITextureCreateDesc; if (RHITextureCreateDesc.Dimension == ETextureDimension::Texture2D) { } if (RHITextureCreateDesc.Dimension == ETextureDimension::Texture3D) { if (!bSupportsSM5) return; // non sm5 platforms do not support write to multiple slices and TexCreate_TargetArraySlicesIndependently is not supported for volume textures if (RHITextureCreateDesc.Extent.X > 16) return; if (RHITextureCreateDesc.NumMips > 1) return; RHITextureCreateDesc.Depth = 3; } if (RHITextureCreateDesc.Dimension == ETextureDimension::TextureCube) { if (RHITextureCreateDesc.Extent.X > 16) return; if (RHITextureCreateDesc.Depth > 1) return; // only support write to individual slices RHITextureCreateDesc.Flags |= TexCreate_TargetArraySlicesIndependently; } if (RHITextureCreateDesc.Dimension == ETextureDimension::TextureCubeArray) { if (RHITextureCreateDesc.Extent.X > 16) return; if (RHITextureCreateDesc.Depth > 1) return; RHITextureCreateDesc.ArraySize = 3; // only support write to individual slices RHITextureCreateDesc.Flags |= TexCreate_TargetArraySlicesIndependently; } if (RHITextureCreateDesc.Dimension == ETextureDimension::Texture2DArray) { if (RHITextureCreateDesc.Extent.X > 16) return; if (RHITextureCreateDesc.Depth > 1) return; RHITextureCreateDesc.ArraySize = 4; // ignore SM5 support here since we can clear to individual slices { FRHITextureCreateDesc RHITextureCreateDescCopy = RHITextureCreateDesc; RHITextureCreateDescCopy.Flags |= TexCreate_TargetArraySlicesIndependently; OutRHITextureCreateDescs.Add(RHITextureCreateDescCopy); } if (!bSupportsSM5) return; // non sm5 platforms do not support write to multiple slices } check(RHITextureCreateDesc.Depth == 1 || RHITextureCreateDesc.ArraySize == 1); check(RHITextureCreateDesc.Depth > 0 && RHITextureCreateDesc.ArraySize > 0); OutRHITextureCreateDescs.Add(RHITextureCreateDesc); };
1495 Объявляет — FVector4f SentinelColor = FVector4f(0.1234f, 0.5678f, 0.9012f, 0.3456f);
1497 Объявляет — TArray<FRHITextureCreateDesc> RHITextureCreateDescs;
1498 Вызывает RHITextureCreateDescs.Reserve(1000)
1500 Перебор — for (EPixelFormat PixelFormat : PixelFormatsArray)
1501   Перебор — for (ETextureCreateFlags InTextureCreateFlags : TextureCreateFlagsArray)
1502     Перебор — for (FVector4f ClearColorLinear : ClearColorLinearArray)
1503       Перебор — for (uint32 DepthOrArraySize : DepthOrArraySizeArray)
1504         Перебор — for (uint32 InNumMips : NumMipsArray)
1505           Перебор — for (int32 Extent : ExtentsArray)
1506             Перебор — for (ETextureDimension TextureDimension : TextureDimensionArray)
1508               Объявляет — ETextureCreateFlags TextureCreateFlags = TexCreate_ShaderResource | TexCreate_RenderTargetable | InTextureCreateFlags;
1509               Объявляет — uint32 NumMips = (InNumMips == 0) ? 1 + FMath::FloorLog2(Extent) : InNumMips;
1510               Объявляет — int32 ArraySize = (TextureDimension == ETextureDimension::Texture3D) ? 1 : DepthOrArraySize;
1511               Объявляет — int32 DepthExtent = (TextureDimension == ETextureDimension::Texture3D) ? DepthOrArraySize : 1;
1512               Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc(TEXT("TestClearTexture"), TextureDimension) .SetFormat(PixelFormat) .SetExtent(Extent, Extent) .SetDepth(DepthExtent) .SetNumMips(NumMips) .SetArraySize(ArraySize) .SetFlags(TextureCreateFlags) .SetClearValue(FClearValueBinding(ClearColorLinear)) .SetInitialState(ERHIAccess::SRVCompute);
1522               Объявляет — bool bIsForArray = (DepthOrArraySize == 0);
1523               Объявляет — bool bIsArray = Desc.IsTextureArray() || Desc.IsTexture3D();
1525               Если (bIsForArray != bIsArray)
1527                 Переходит к следующей итерации — continue;
1530               Вызывает AddValidTextureDescIfValid(Desc, RHITextureCreateDescs)
1533 Объявляет — bool bResult = true;
1535 Объявляет — FTestContext TestContext(VertexDeclarationRHI, RHITextureCreateDescs, SentinelColor);
1536 Объявляет — EPixelFormat CurrentPixelFormat = PF_Unknown;
1538 Объявляет — bool bGGPUCaptureTest = GGPUCaptureTest;
1539 Объявляет — bool bGPUCapture = bGGPUCaptureTest && IRenderCaptureProvider::IsAvailable();
1540 Если (bGPUCapture)
1542   Вызывает Test_ClearTextureBeginCapture(RHICmdList)
1545 Цикл — for (int32 TextureIndex = 0; TextureIndex < RHITextureCreateDescs.Num(); ++TextureIndex)
1547   Объявляет — bool bFormatChanged = CurrentPixelFormat != RHITextureCreateDescs[TextureIndex].Format;
1550   Если (bFormatChanged)
1552     Записывает в CurrentPixelFormat значение RHITextureCreateDescs[TextureIndex].Format
1554     Вызывает WaitOnDispatchTestValidation(RHICmdList, TestContext.AllEvents)
1556     Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT(TEXT("FlushStagingTextures"), FColor::Magenta)
1557     Вызывает TestContext.StagingTexturePool.FlushStagingTextures(RHICmdList, CurrentPixelFormat)
1558     Вызывает TestContext.StagingTexturePool.PreallocateStagingTexture(RHICmdList, CurrentPixelFormat, GMaxStagingTexturesToAllocate)
1563   Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT(TEXT("FlushResources"), FColor::Magenta)
1564   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
1567   Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_F(TEXT("Test_ClearTexture %s"), FColor::Magenta, *GetTextureName(RHITextureCreateDescs[TextureIndex]))
1568   Вызывает CLEAR_TEST_SCOPED_DRAW_EVENTF(RHICmdList, ClearTextureTest, TEXT("Test_ClearTexture %s"), GetTextureName(RHITextureCreateDescs[TextureIndex]))
1570   Объявляет — FTextureRHIRef Texture;
1571   Объявляет — FShaderResourceViewRHIRef TextureSRV;
1573   Вызывает CLEAR_TEST_SCOPED_NAMED_EVENT_TEXT(TEXT("CreateTexture"), FColor::Magenta)
1574   Записывает в Texture значение RHICmdList.CreateTexture(RHITextureCreateDescs[TextureIndex])
1575   Записывает в TextureSRV значение CreateClearTextureSRV(RHICmdList, Texture)
1577   Записывает в TestContext.BatchStartTextureIndex значение TextureIndex
1578   Вызывает FillClearAndTest(RHICmdList, Texture, TextureSRV, TestContext)
1581 Вызывает WaitOnDispatchTestValidation(RHICmdList, TestContext.AllEvents)
1582 Вызывает TestContext.StagingTexturePool.FlushAllStagingTextures(RHICmdList)
1584 Если (bGPUCapture)
1586   Вызывает Test_ClearTextureEndCapture(RHICmdList)
1589 Объявляет — uint32 NumClearsSuccess = 0;
1590 Объявляет — uint32 NumClearsDone = 0;
1591 Цикл — for (int32 TextureIndex = 0; TextureIndex < TestContext.RHITextureCreateDescs.Num(); ++TextureIndex)
1593   Объявляет — uint32 TextureNumClears = TestContext.TextureNumClears[TextureIndex];
1594   Объявляет — uint32 TextureNumSuccess = TestContext.TextureNumsClearsSuccess[TextureIndex];
1595   Обновляет NumClearsDone операцией += с TextureNumClears
1596   Обновляет NumClearsSuccess операцией += с TextureNumSuccess
1597   Если (TextureNumClears != TextureNumSuccess)
1599     Объявляет — const FTestStageFailure& TestStageFailure = TestContext.TestStageFailures[TextureIndex];
1600     Объявляет — const FString FailReason = FString::Printf(TEXT("Stage %d, Mip %d, Slice %d"), TestStageFailure.TestStage, TestStageFailure.MipIndex, TestStageFailure.SliceIndex);
1601     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Test_ClearTexture for %ls. %ls (%d/%d clear tests)\"", *GetTextureName(TestContext.RHITextureCreateDescs[TextureIndex]), *FailReason, TextureNumSuccess, TextureNumClears)
1605 Записывает в bResult значение NumClearsSuccess == NumClearsDone
1607 Если (bResult)
1609   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"Test_ClearTexture (%d/%d clear tests)\"", NumClearsSuccess, NumClearsDone)
1611 Иначе
1613   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Test_ClearTexture (%d/%d clear tests)\"", NumClearsSuccess, NumClearsDone)
1616 Если (GBreakOnTestEnd)
1618   Вызывает GLog->Flush()
1619   Вызывает UE_DEBUG_BREAK()
1624 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
1626 Возвращает bResult
```

<a id="sym-816314"></a>

## FRHIClearTextureTests::Test_ClearTexture::__anon48ac80eb0302

Plugins/Tests/RHITests/Source/RHITests/Private/RHIClearTextureTests.cpp, строка 1438 · function

```
FRHIClearTextureTests::Test_ClearTexture::__anon48ac80eb0302(const FRHITextureCreateDesc& InRHITextureCreateDesc, TArray<FRHITextureCreateDesc>& OutRHITextureCreateDescs)
```

Лямбда AST · строки 1438–1493

```
1437 Захват лямбды — [bSupportsSM5]
1439 Объявляет — FRHITextureCreateDesc RHITextureCreateDesc = InRHITextureCreateDesc;
1440 Если (RHITextureCreateDesc.Dimension == ETextureDimension::Texture2D)
1444 Если (RHITextureCreateDesc.Dimension == ETextureDimension::Texture3D)
1446   Если (!bSupportsSM5)
1446     Завершает вызов без значения
1447   Если (RHITextureCreateDesc.Extent.X > 16)
1447     Завершает вызов без значения
1448   Если (RHITextureCreateDesc.NumMips > 1)
1448     Завершает вызов без значения
1449   Записывает в RHITextureCreateDesc.Depth значение 3
1452 Если (RHITextureCreateDesc.Dimension == ETextureDimension::TextureCube)
1454   Если (RHITextureCreateDesc.Extent.X > 16)
1454     Завершает вызов без значения
1455   Если (RHITextureCreateDesc.Depth > 1)
1455     Завершает вызов без значения
1458   Обновляет RHITextureCreateDesc.Flags операцией |= с TexCreate_TargetArraySlicesIndependently
1461 Если (RHITextureCreateDesc.Dimension == ETextureDimension::TextureCubeArray)
1463   Если (RHITextureCreateDesc.Extent.X > 16)
1463     Завершает вызов без значения
1464   Если (RHITextureCreateDesc.Depth > 1)
1464     Завершает вызов без значения
1466   Записывает в RHITextureCreateDesc.ArraySize значение 3
1468   Обновляет RHITextureCreateDesc.Flags операцией |= с TexCreate_TargetArraySlicesIndependently
1472 Если (RHITextureCreateDesc.Dimension == ETextureDimension::Texture2DArray)
1474   Если (RHITextureCreateDesc.Extent.X > 16)
1474     Завершает вызов без значения
1475   Если (RHITextureCreateDesc.Depth > 1)
1475     Завершает вызов без значения
1477   Записывает в RHITextureCreateDesc.ArraySize значение 4
1480   Объявляет — FRHITextureCreateDesc RHITextureCreateDescCopy = RHITextureCreateDesc;
1481   Обновляет RHITextureCreateDescCopy.Flags операцией |= с TexCreate_TargetArraySlicesIndependently
1482   Вызывает OutRHITextureCreateDescs.Add(RHITextureCreateDescCopy)
1485   Если (!bSupportsSM5)
1485     Завершает вызов без значения
1488 Вызывает check(RHITextureCreateDesc.Depth == 1 || RHITextureCreateDesc.ArraySize == 1)
1489 Вызывает check(RHITextureCreateDesc.Depth > 0 && RHITextureCreateDesc.ArraySize > 0)
1491 Вызывает OutRHITextureCreateDescs.Add(RHITextureCreateDesc)
```

<a id="sym-816315"></a>

## FTestDrawInstancedVS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 12 · prototype

```
FTestDrawInstancedVS::DECLARE_GLOBAL_SHADER(FTestDrawInstancedVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816316"></a>

## FTestDrawInstancedVS::FTestDrawInstancedVS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 13 · prototype

```
FTestDrawInstancedVS::FTestDrawInstancedVS()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816317"></a>

## FTestDrawInstancedVS::FTestDrawInstancedVS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 14 · function

```
FTestDrawInstancedVS::FTestDrawInstancedVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 14–17

```
15 Инициализирует — : FGlobalShader(Initializer)
16 Пустое тело функции.
```

<a id="sym-816318"></a>

## FTestDrawInstancedVS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 18 · function

```
void FTestDrawInstancedVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_IndirectDraw. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_IndirectDraw)
```

<a id="sym-816319"></a>

## FTestDrawInstancedPS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 27 · prototype

```
FTestDrawInstancedPS::DECLARE_GLOBAL_SHADER(FTestDrawInstancedPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816320"></a>

## FTestDrawInstancedPS::FTestDrawInstancedPS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 28 · prototype

```
FTestDrawInstancedPS::FTestDrawInstancedPS()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816321"></a>

## FTestDrawInstancedPS::FTestDrawInstancedPS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 29 · function

```
FTestDrawInstancedPS::FTestDrawInstancedPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 29–33

```
30 Инициализирует — : FGlobalShader(Initializer)
32 Вызывает OutDrawnInstances.Bind(Initializer.ParameterMap, TEXT("OutDrawnInstances"), SPF_Mandatory)
```

<a id="sym-816322"></a>

## FTestDrawInstancedPS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 34 · function

```
void FTestDrawInstancedPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-816323"></a>

## FTestDrawInstancedPS::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 37 · prototype

```
FTestDrawInstancedPS::LAYOUT_FIELD(FShaderResourceParameter,OutDrawnInstances)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816324"></a>

## __anon473622e10111::FDrawTestResources::FDrawTestResources

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 47 · function

```
__anon473622e10111::FDrawTestResources::FDrawTestResources(FRHICommandListImmediate & RHICmdList)
```

AST · строки 47–120

```
48 Инициализирует — : VertexShader(GetGlobalShaderMap(GMaxRHIFeatureLevel)) , PixelShader(GetGlobalShaderMap(GMaxRHIFeatureLevel))
51 Объявляет — FRHITextureDesc RenderTargetTextureDesc(ETextureDimension::Texture2D, ETextureCreateFlags::RenderTargetable, PF_B8G8R8A8, FClearValueBinding(), RenderTargetSize, 1, 1, 1, 1, 0);
52 Объявляет — FRHITextureCreateDesc RenderTargetCreateDesc(RenderTargetTextureDesc, ERHIAccess::RTV, TEXT("DrawTest_RenderTarget"));
53 Записывает в RenderTarget значение RHICmdList.CreateTexture(RenderTargetCreateDesc)
55 Объявляет — FVertexDeclarationElementList VertexDeclarationElements;
57 Вызывает VertexDeclarationElements.Add(FVertexElement(0, 0, VET_Float4, 0, 16, false /*per instance frequency*/))
59 Вызывает VertexDeclarationElements.Add(FVertexElement(1, 0, VET_UInt, 1, 4, true /*per instance frequency*/))
61 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(VertexDeclarationElements)
63 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
64 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение VertexDeclarationRHI
65 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
66 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
67 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
68 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
69 Записывает в GraphicsPSOInit.PrimitiveType значение EPrimitiveType::PT_TriangleList
72 Объявляет — uint32 InstanceIDs[MaxInstances];
73 Цикл — for (uint32 i = 0; i < MaxInstances; ++i)
75   Записывает в InstanceIDs[i] значение i
77 Записывает в InstanceIDBuffer значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("DrawTest_InstanceID"), MakeConstArrayView(InstanceIDs))
80 Объявляет — const uint16 Indices[NumTotalVertices] = { 0, 1, 2, // valid 3, 4, 5, // valid 6, 7, 8, // valid 9, 10, 11 // degenerate };
88 Записывает в IndexBuffer значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("DrawTest_IndexBuffer"), MakeConstArrayView(Indices))
90 Объявляет — TArray<FVector4f> Vertices;
91 Вызывает Vertices.Reserve(NumTotalVertices)
92 Цикл — for (uint32 i = 0; i < NumValidVertices; ++i)
94   Выбор ветви — switch (i % 3)
96     Ветка 0
96       Вызывает Vertices.Add(FVector4f(-1.0f, -1.0f, 0.0f, 1.0f))
96       Выходит из ближайшего цикла или switch — break;
97     Ветка 1
97       Вызывает Vertices.Add(FVector4f(-1.0f, +3.0f, 0.0f, 1.0f))
97       Выходит из ближайшего цикла или switch — break;
98     Ветка 2
98       Вызывает Vertices.Add(FVector4f(+3.0f, -1.0f, 0.0f, 1.0f))
98       Выходит из ближайшего цикла или switch — break;
101 Цикл — for (uint32 i = NumValidVertices; i < NumTotalVertices; ++i)
103   Вызывает Vertices.Add(FVector4f(0.0f, 0.0f, 0.0f, 1.0f))
105 Записывает в VertexBuffer значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("DrawTest_VertexBuffer"), MakeConstArrayView(Vertices))
107 Объявляет — static constexpr uint32 OutputBufferStride = sizeof(uint32);
108 Объявляет — static constexpr uint32 OutputBufferSize = OutputBufferStride * MaxInstances;
109 Объявляет — constexpr EBufferUsageFlags OutputBufferUsage = EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy;
111 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("DrawTest_OutputBuffer"), OutputBufferSize, OutputBufferStride, OutputBufferUsage) .SetInitialState(ERHIAccess::UAVCompute);
114 Записывает в OutputBuffer значение RHICmdList.CreateBuffer(CreateDesc)
116 Записывает в OutputBufferUAV значение RHICmdList.CreateUnorderedAccessView(OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
```

<a id="sym-816325"></a>

## FRHIDrawTests::InternalDrawBaseVertexAndInstance

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 147 · function

```
bool FRHIDrawTests::InternalDrawBaseVertexAndInstance(FRHICommandListImmediate & RHICmdList,EDrawKind DrawKind,const TCHAR * TestName)
```

AST · строки 147–231

```
149 Объявляет — FDrawTestResources Resources(RHICmdList);
151 Вызывает RHICmdList.ClearUAVUint(Resources.OutputBufferUAV, FUintVector4(0))
153 Объявляет — FRHITexture* ColorRTs[1] = { Resources.RenderTarget.GetReference() };
154 Объявляет — FRHIRenderPassInfo RenderPassInfo(1, ColorRTs, ERenderTargetActions::DontLoad_DontStore);
156 Объявляет — const uint32 FirstInvalidVertex = Resources.NumValidVertices;
158 Объявляет — const FRHIDrawIndexedIndirectParameters DrawArgs[6] = { // IndexCountPerInstance, InstanceCount, StartIndexLocation, BaseVertexLocation, StartInstanceLocation {3, 1, 0, 0, 0}, // InstanceID = 0, expected to be drawn. No vertex of instance offset {3, 1, 0, 0, 1}, // InstanceID = 1, expected to be drawn {3, 1, 0, FirstInvalidVertex, 2}, // InstanceID = 2, expected to be culled by rendering a degenerate triangle (see vertex buffer initialization) {3, 1, 3, 0, 3}, // InstanceID = 3, expected to be drawn (vertices 3,4,5 via index buffer offset) {3, 1, 0, 3, 4}, // InstanceID = 4, expected to be drawn (vertices 3,4,5 via base vertex) {3, 1, 3, 3, 5}, // InstanceID = 5, expected to be drawn (vertices 6,7,8 via base vertex and index buffer offset) };
169 Объявляет — const uint32 ExpectedDrawnInstances[Resources.MaxInstances] = { 1, 1, 0, 1, 1, 1, 0, 0 };
171 Объявляет — FBufferRHIRef DrawArgBuffer;
172 Если (DrawKind == EDrawKind::Indirect)
174   Записывает в DrawArgBuffer значение UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("InternalDrawBaseVertexAndInstance_DrawArgs"), EBufferUsageFlags::DrawIndirect | EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::VertexBuffer, ERHIAccess::IndirectArgs, MakeConstArrayView(DrawArgs) )
183 Вызывает RHICmdList.Transition(FRHITransitionInfo(Resources.OutputBufferUAV, ERHIAccess::UAVCompute, ERHIAccess::UAVGraphics, EResourceTransitionFlags::None))
184 Вызывает RHICmdList.BeginUAVOverlap()
186 Вызывает RHICmdList.BeginRenderPass(RenderPassInfo, TestName)
187 Вызывает RHICmdList.SetViewport(0, 0, 0, float(Resources.RenderTargetSize.X), float(Resources.RenderTargetSize.Y), 1)
189 Вызывает RHICmdList.ApplyCachedRenderTargets(Resources.GraphicsPSOInit)
190 Вызывает SetGraphicsPipelineState(RHICmdList, Resources.GraphicsPSOInit, 0)
192 Вызывает RHICmdList.SetStreamSource(0, Resources.VertexBuffer, 0)
193 Вызывает RHICmdList.SetStreamSource(1, Resources.InstanceIDBuffer, 0)
195 Объявляет — FRHIBatchedShaderParameters& ShaderParameters = RHICmdList.GetScratchShaderParameters();
196 Вызывает SetUAVParameter(ShaderParameters, Resources.PixelShader->OutDrawnInstances, Resources.OutputBufferUAV)
197 Вызывает RHICmdList.SetBatchedShaderParameters(Resources.PixelShader.GetPixelShader(), ShaderParameters)
199 Если (DrawKind == EDrawKind::Direct)
201   Перебор — for (const FRHIDrawIndexedIndirectParameters& Draw : DrawArgs)
203     Вызывает RHICmdList.DrawIndexedPrimitive(Resources.IndexBuffer, Draw.BaseVertexLocation, Draw.StartInstanceLocation, Draw.IndexCountPerInstance, Draw.StartIndexLocation, Draw.IndexCountPerInstance / 3 /*NumPrimitives*/, Draw.InstanceCount)
212 Иначе
214   Перебор — for (const FRHIDrawIndexedIndirectParameters& Draw : DrawArgs)
216     Объявляет — const uint32 ArgumentOffset = uint32(uint64(&Draw) - uint64(DrawArgs));
217     Вызывает RHICmdList.DrawIndexedPrimitiveIndirect(Resources.IndexBuffer, DrawArgBuffer, ArgumentOffset)
221 Вызывает RHICmdList.EndRenderPass()
223 Вызывает RHICmdList.EndUAVOverlap()
225 Вызывает RHICmdList.Transition(FRHITransitionInfo(Resources.OutputBufferUAV, ERHIAccess::UAVGraphics, ERHIAccess::CopySrc, EResourceTransitionFlags::None))
227 Объявляет — TConstArrayView<uint8> ExpectedOutputView = MakeArrayView(reinterpret_cast<const uint8*>(ExpectedDrawnInstances), sizeof(ExpectedDrawnInstances));
228 Объявляет — bool bSucceeded = FRHIBufferTests::VerifyBufferContents(TestName, RHICmdList, Resources.OutputBuffer, ExpectedOutputView);
230 Возвращает bSucceeded
```

<a id="sym-816326"></a>

## FRHIDrawTests::Test_DrawBaseVertexAndInstanceDirect

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 233 · function

```
bool FRHIDrawTests::Test_DrawBaseVertexAndInstanceDirect(FRHICommandListImmediate & RHICmdList)
```

AST · строки 233–241

```
235 Если (!GRHIGlobals.SupportsBaseVertexIndex || !GRHIGlobals.SupportsFirstInstance)
237   Возвращает true
240 Возвращает InternalDrawBaseVertexAndInstance(RHICmdList, EDrawKind::Direct, TEXT("Test_DrawBaseVertexAndInstanceDirect"))
```

<a id="sym-816327"></a>

## FRHIDrawTests::Test_DrawBaseVertexAndInstanceIndirect

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 243 · function

```
bool FRHIDrawTests::Test_DrawBaseVertexAndInstanceIndirect(FRHICommandListImmediate & RHICmdList)
```

AST · строки 243–251

```
245 Если (!GRHIGlobals.SupportsBaseVertexIndex || !GRHIGlobals.SupportsFirstInstance)
247   Возвращает true
250 Возвращает InternalDrawBaseVertexAndInstance(RHICmdList, EDrawKind::Indirect, TEXT("Test_DrawBaseVertexAndInstanceIndirect"))
```

<a id="sym-816328"></a>

## FRHIDrawTests::Test_MultiDrawIndirect

Plugins/Tests/RHITests/Source/RHITests/Private/RHIDrawTests.cpp, строка 254 · function

```
bool FRHIDrawTests::Test_MultiDrawIndirect(FRHICommandListImmediate & RHICmdList)
```

AST · строки 254–361

```
256 Если (!GRHIGlobals.SupportsMultiDrawIndirect)
258   Возвращает true
264 Объявляет — FDrawTestResources Resources(RHICmdList);
266 Объявляет — const uint32 CountValues[4] = { 1, 1, 16, 0 };
267 Объявляет — FBufferRHIRef CountBuffer = UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("Test_MultiDrawIndirect_Count"), EBufferUsageFlags::DrawIndirect | EBufferUsageFlags::UnorderedAccess, ERHIAccess::IndirectArgs, MakeConstArrayView(CountValues) );
275 Объявляет — const FRHIDrawIndexedIndirectParameters DrawArgs[] = { // IndexCountPerInstance, InstanceCount, StartIndexLocation, BaseVertexLocation, StartInstanceLocation {3, 1, 0, 0, 0}, // fill slot 0 // gap in slot 1 {3, 2, 0, 0, 2}, // fill slots 2, 3 using 1 sub-draw // gap in slot 4 {3, 1, 0, 0, 5}, // fill slots 5, 6 using 2 sub-draws {3, 1, 0, 0, 6}, {3, 1, 0, 0, 7}, // this draw is expected to never execute };
287 Объявляет — const uint32 ExpectedDrawnInstances[Resources.MaxInstances] = { 1, 0, 1, 1, 0, 1, 1, 0 };
289 Объявляет — FBufferRHIRef DrawArgBuffer = UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("Test_MultiDrawIndirect_DrawArgs"), EBufferUsageFlags::DrawIndirect | EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::VertexBuffer, ERHIAccess::IndirectArgs, MakeConstArrayView(DrawArgs) );
297 Вызывает RHICmdList.ClearUAVUint(Resources.OutputBufferUAV, FUintVector4(0))
299 Объявляет — FRHITexture* ColorRTs[1] = { Resources.RenderTarget.GetReference() };
300 Объявляет — FRHIRenderPassInfo RenderPassInfo(1, ColorRTs, ERenderTargetActions::DontLoad_DontStore);
302 Вызывает RHICmdList.Transition(FRHITransitionInfo(Resources.OutputBufferUAV, ERHIAccess::UAVCompute, ERHIAccess::UAVGraphics, EResourceTransitionFlags::None))
303 Вызывает RHICmdList.BeginUAVOverlap()
305 Вызывает RHICmdList.BeginRenderPass(RenderPassInfo, TEXT("Test_MultiDrawIndirect"))
306 Вызывает RHICmdList.SetViewport(0, 0, 0, float(Resources.RenderTargetSize.X), float(Resources.RenderTargetSize.Y), 1)
308 Вызывает RHICmdList.ApplyCachedRenderTargets(Resources.GraphicsPSOInit)
309 Вызывает SetGraphicsPipelineState(RHICmdList, Resources.GraphicsPSOInit, 0)
311 Вызывает RHICmdList.SetStreamSource(0, Resources.VertexBuffer, 0)
312 Вызывает RHICmdList.SetStreamSource(1, Resources.InstanceIDBuffer, 0)
314 Объявляет — FRHIBatchedShaderParameters& ShaderParameters = RHICmdList.GetScratchShaderParameters();
315 Вызывает SetUAVParameter(ShaderParameters, Resources.PixelShader->OutDrawnInstances, Resources.OutputBufferUAV)
316 Вызывает RHICmdList.SetBatchedShaderParameters(Resources.PixelShader.GetPixelShader(), ShaderParameters)
318 Объявляет — const uint32 DrawArgsStride = sizeof(DrawArgs[0]);
319 Объявляет — const uint32 CountStride = sizeof(CountValues[0]);
321 Вызывает RHICmdList.MultiDrawIndexedPrimitiveIndirect(Resources.IndexBuffer, DrawArgBuffer, DrawArgsStride*0, // 1 sub-draw with instance index 0 CountBuffer, CountStride*0, // count buffer contains 1 in this slot 5 // expect to draw only 1 instance due to GPU-side upper bound )
327 Вызывает RHICmdList.MultiDrawIndexedPrimitiveIndirect(Resources.IndexBuffer, DrawArgBuffer, DrawArgsStride*1, // 1 sub-draw with 2 instances at base index 2 CountBuffer, CountStride*1, // count buffer contains 1 in this slot 4 // expect to draw only 1 instance due to GPU-side upper bound )
333 Вызывает RHICmdList.MultiDrawIndexedPrimitiveIndirect(Resources.IndexBuffer, DrawArgBuffer, DrawArgsStride*2, // 2 sub-draws with 1 instance each starting at base index 5 CountBuffer, CountStride*2, // count buffer contains 16 in this slot 2 // expect to draw only 2 instances due to CPU-side upper bound )
339 Вызывает RHICmdList.MultiDrawIndexedPrimitiveIndirect(Resources.IndexBuffer, DrawArgBuffer, DrawArgsStride*4, // 1 sub-draw with 1 instance each starting at base index 7 CountBuffer, CountStride*3, // count buffer contains 0 in this slot 1 // expect to skip the draw due to GPU-side count of 0 )
345 Вызывает RHICmdList.MultiDrawIndexedPrimitiveIndirect(Resources.IndexBuffer, DrawArgBuffer, DrawArgsStride*4, // 1 sub-draw with 1 instance each starting at base index 7 CountBuffer, CountStride*0, // count buffer contains 1 in this slot 0 // expect to skip the draw due to CPU-side count of 0 )
351 Вызывает RHICmdList.EndRenderPass()
353 Вызывает RHICmdList.EndUAVOverlap()
355 Вызывает RHICmdList.Transition(FRHITransitionInfo(Resources.OutputBufferUAV, ERHIAccess::UAVGraphics, ERHIAccess::CopySrc, EResourceTransitionFlags::None))
357 Объявляет — TConstArrayView<uint8> ExpectedOutputView = MakeArrayView(reinterpret_cast<const uint8*>(ExpectedDrawnInstances), sizeof(ExpectedDrawnInstances));
358 Объявляет — bool bSucceeded = FRHIBufferTests::VerifyBufferContents(TEXT("Test_MultiDrawIndirect"), RHICmdList, Resources.OutputBuffer, ExpectedOutputView);
360 Возвращает bSucceeded
```

<a id="sym-816329"></a>

## FTestGraphicsUAVTrivialVS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 12 · prototype

```
FTestGraphicsUAVTrivialVS::DECLARE_GLOBAL_SHADER(FTestGraphicsUAVTrivialVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816330"></a>

## FTestGraphicsUAVTrivialVS::FTestGraphicsUAVTrivialVS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 13 · prototype

```
FTestGraphicsUAVTrivialVS::FTestGraphicsUAVTrivialVS()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816331"></a>

## FTestGraphicsUAVTrivialVS::FTestGraphicsUAVTrivialVS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 14 · function

```
FTestGraphicsUAVTrivialVS::FTestGraphicsUAVTrivialVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 14–17

```
15 Инициализирует — : FGlobalShader(Initializer)
16 Пустое тело функции.
```

<a id="sym-816332"></a>

## FTestGraphicsUAVTrivialVS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 18 · function

```
void FTestGraphicsUAVTrivialVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-816333"></a>

## FTestGraphicsUAVWriteVS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 26 · prototype

```
FTestGraphicsUAVWriteVS::DECLARE_GLOBAL_SHADER(FTestGraphicsUAVWriteVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816334"></a>

## FTestGraphicsUAVWriteVS::FTestGraphicsUAVWriteVS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 27 · prototype

```
FTestGraphicsUAVWriteVS::FTestGraphicsUAVWriteVS()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816335"></a>

## FTestGraphicsUAVWriteVS::FTestGraphicsUAVWriteVS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 28 · function

```
FTestGraphicsUAVWriteVS::FTestGraphicsUAVWriteVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 28–32

```
29 Инициализирует — : FGlobalShader(Initializer)
31 Вызывает RWVertexShaderOutput.Bind(Initializer.ParameterMap, TEXT("RWVertexShaderOutput"), SPF_Mandatory)
```

<a id="sym-816336"></a>

## FTestGraphicsUAVWriteVS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 33 · function

```
void FTestGraphicsUAVWriteVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-816337"></a>

## FTestGraphicsUAVWriteVS::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 36 · prototype

```
FTestGraphicsUAVWriteVS::LAYOUT_FIELD(FShaderResourceParameter,RWVertexShaderOutput)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816338"></a>

## FTestGraphicsUAVWritePS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 42 · prototype

```
FTestGraphicsUAVWritePS::DECLARE_GLOBAL_SHADER(FTestGraphicsUAVWritePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816339"></a>

## FTestGraphicsUAVWritePS::FTestGraphicsUAVWritePS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 43 · prototype

```
FTestGraphicsUAVWritePS::FTestGraphicsUAVWritePS()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816340"></a>

## FTestGraphicsUAVWritePS::FTestGraphicsUAVWritePS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 44 · function

```
FTestGraphicsUAVWritePS::FTestGraphicsUAVWritePS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 44–48

```
45 Инициализирует — : FGlobalShader(Initializer)
47 Вызывает RWPixelShaderOutput.Bind(Initializer.ParameterMap, TEXT("RWPixelShaderOutput"), SPF_Mandatory)
```

<a id="sym-816341"></a>

## FTestGraphicsUAVWritePS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 49 · function

```
void FTestGraphicsUAVWritePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-816342"></a>

## FTestGraphicsUAVWritePS::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 52 · prototype

```
FTestGraphicsUAVWritePS::LAYOUT_FIELD(FShaderResourceParameter,RWPixelShaderOutput)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816343"></a>

## Test_GraphicsUAV_Common

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 56 · function

```
void Test_GraphicsUAV_Common(FRHICommandListImmediate & RHICmdList,FRHIVertexShader * VertexShaderRHI,FRHIPixelShader * PixelShaderRHI,TFunctionRef<void (FRHICommandListImmediate & RHICmdList)> RenderCallback)
```

AST · строки 56–108

```
60 Объявляет — FIntPoint RenderTargetSize = FIntPoint(4, 4);
61 Объявляет — FTextureRHIRef RenderTarget;
63 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
65 Объявляет — FRHITextureDesc RenderTargetTextureDesc(ETextureDimension::Texture2D, ETextureCreateFlags::RenderTargetable, PF_B8G8R8A8, FClearValueBinding(), RenderTargetSize, 1, 1, 1, 1, 0);
69 Объявляет — FRHITextureCreateDesc RenderTargetCreateDesc(RenderTargetTextureDesc, ERHIAccess::RTV, TEXT("GraphicsUAVTests_RenderTarget"));
71 Записывает в RenderTarget значение RHICmdList.CreateTexture(RenderTargetCreateDesc)
73 Объявляет — FVertexDeclarationElementList VertexDeclarationElements;
74 Вызывает VertexDeclarationElements.Add(FVertexElement(0, 0, VET_Float4, 0, 16))
76 Объявляет — FVertexDeclarationRHIRef VertexDeclarationRHI = PipelineStateCache::GetOrCreateVertexDeclaration(VertexDeclarationElements);
78 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShaderRHI
79 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение VertexDeclarationRHI
80 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShaderRHI
81 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
82 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
83 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
84 Записывает в GraphicsPSOInit.PrimitiveType значение EPrimitiveType::PT_TriangleList
86 Объявляет — TArray<FVector4f> Vertices;
87 Вызывает Vertices.Reserve(3)
88 Вызывает Vertices.Add(FVector4f(-1.0f, -1.0f, 0.0f, 1.0f))
89 Вызывает Vertices.Add(FVector4f(-1.0f, +3.0f, 0.0f, 1.0f))
90 Вызывает Vertices.Add(FVector4f(+3.0f, -1.0f, 0.0f, 1.0f))
92 Объявляет — FBufferRHIRef VertexBuffer = UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("GraphicsUAVTests_VertexBuffer"), MakeConstArrayView(Vertices));
94 Объявляет — FRHITexture* ColorRTs[1] = { RenderTarget.GetReference() };
95 Объявляет — FRHIRenderPassInfo RenderPassInfo(1, ColorRTs, ERenderTargetActions::DontLoad_DontStore);
97 Вызывает RHICmdList.BeginRenderPass(RenderPassInfo, TEXT("GraphicsUAVTest"))
98 Вызывает RHICmdList.SetViewport(0, 0, 0, float(RenderTargetSize.X), float(RenderTargetSize.Y), 1)
100 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
101 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
103 Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
105 Вызывает RenderCallback(RHICmdList)
107 Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-816344"></a>

## FRHIGraphicsUAVTests::Test_GraphicsUAV_PixelShader

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 110 · function

```
bool FRHIGraphicsUAVTests::Test_GraphicsUAV_PixelShader(FRHICommandListImmediate & RHICmdList)
```

AST · строки 110–160

```
112 Если (!GRHIGlobals.SupportsPixelShaderUAVs)
114   Возвращает true
117 Объявляет — TShaderMapRef<FTestGraphicsUAVTrivialVS> VertexShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
118 Объявляет — TShaderMapRef<FTestGraphicsUAVWritePS> PixelShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
120 Объявляет — static constexpr uint32 MaxInstances = 8;
121 Объявляет — static constexpr uint32 OutputBufferStride = sizeof(uint32);
122 Объявляет — static constexpr uint32 OutputBufferSize = OutputBufferStride * MaxInstances;
123 Объявляет — constexpr EBufferUsageFlags OutputBufferUsage = EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy | EBufferUsageFlags::StructuredBuffer;
126 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("GraphicsUAVTests_PixelShaderOutput"), OutputBufferSize, OutputBufferStride, OutputBufferUsage) .SetInitialState(ERHIAccess::UAVCompute);
129 Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer(CreateDesc);
131 Объявляет — FUnorderedAccessViewRHIRef OutputBufferUAV = RHICmdList.CreateUnorderedAccessView(OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Structured) .SetStride(4));
136 Вызывает RHICmdList.ClearUAVUint(OutputBufferUAV, FUintVector4(~0u))
138 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputBufferUAV, ERHIAccess::UAVCompute, ERHIAccess::UAVGraphics, EResourceTransitionFlags::None))
140 Вызывает Test_GraphicsUAV_Common(RHICmdList, VertexShader.GetVertexShader(), PixelShader.GetPixelShader(), [&PixelShader, &OutputBufferUAV](FRHICommandListImmediate& RHICmdList) { FRHIBatchedShaderParameters& ShaderParameters = RHICmdList.GetScratchShaderParameters(); SetUAVParameter(ShaderParameters, PixelShader->RWPixelShaderOutput, OutputBufferUAV); RHICmdList.SetBatchedShaderParameters(PixelShader.GetPixelShader(), ShaderParameters); RHICmdList.DrawPrimitive(0, 1, MaxInstances); })
151 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputBufferUAV, ERHIAccess::UAVGraphics, ERHIAccess::CopySrc, EResourceTransitionFlags::None))
155 Объявляет — const uint32 ExpectedOutput[MaxInstances] = { 0, 1, 2, 3, 4, 5, 6, 7 };
156 Объявляет — TConstArrayView<uint8> ExpectedOutputView = MakeArrayView(reinterpret_cast<const uint8*>(ExpectedOutput), sizeof(ExpectedOutput));
157 Объявляет — const bool bSucceeded = FRHIBufferTests::VerifyBufferContents(TEXT("GraphicsUAV_PixelShader"), RHICmdList, OutputBuffer, ExpectedOutputView);
159 Возвращает bSucceeded
```

<a id="sym-816345"></a>

## FRHIGraphicsUAVTests::Test_GraphicsUAV_PixelShader::__anon4c98a6f00102

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 144 · function

```
FRHIGraphicsUAVTests::Test_GraphicsUAV_PixelShader::__anon4c98a6f00102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 144–149

```
143 Захват лямбды — [&PixelShader, &OutputBufferUAV]
145 Объявляет — FRHIBatchedShaderParameters& ShaderParameters = RHICmdList.GetScratchShaderParameters();
146 Вызывает SetUAVParameter(ShaderParameters, PixelShader->RWPixelShaderOutput, OutputBufferUAV)
147 Вызывает RHICmdList.SetBatchedShaderParameters(PixelShader.GetPixelShader(), ShaderParameters)
148 Вызывает RHICmdList.DrawPrimitive(0, 1, MaxInstances)
```

<a id="sym-816346"></a>

## FRHIGraphicsUAVTests::Test_GraphicsUAV_VertexShader

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 162 · function

```
bool FRHIGraphicsUAVTests::Test_GraphicsUAV_VertexShader(FRHICommandListImmediate & RHICmdList)
```

AST · строки 162–212

```
164 Если (!GRHIGlobals.SupportsVertexShaderUAVs)
166   Возвращает true
169 Объявляет — TShaderMapRef<FTestGraphicsUAVWriteVS> VertexShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
171 Объявляет — static const uint32 MaxVertices = 3;
172 Объявляет — static constexpr uint32 OutputBufferStride = sizeof(uint32);
173 Объявляет — static constexpr uint32 OutputBufferSize = OutputBufferStride * MaxVertices;
174 Объявляет — constexpr EBufferUsageFlags OutputBufferUsage = EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy | EBufferUsageFlags::StructuredBuffer;
177 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("GraphicsUAVTests_VertexShaderOutput"), OutputBufferSize, OutputBufferStride, OutputBufferUsage) .SetInitialState(ERHIAccess::UAVCompute);
181 Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer(CreateDesc);
183 Объявляет — FUnorderedAccessViewRHIRef OutputBufferUAV = RHICmdList.CreateUnorderedAccessView(OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Structured) .SetStride(4));
188 Вызывает RHICmdList.ClearUAVUint(OutputBufferUAV, FUintVector4(~0u))
190 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputBufferUAV, ERHIAccess::UAVCompute, ERHIAccess::UAVGraphics, EResourceTransitionFlags::None))
192 Вызывает Test_GraphicsUAV_Common(RHICmdList, VertexShader.GetVertexShader(), nullptr, // vertex-only rendering [&VertexShader, &OutputBufferUAV](FRHICommandListImmediate& RHICmdList) { FRHIBatchedShaderParameters& ShaderParameters = RHICmdList.GetScratchShaderParameters(); SetUAVParameter(ShaderParameters, VertexShader->RWVertexShaderOutput, OutputBufferUAV); RHICmdList.SetBatchedShaderParameters(VertexShader.GetVertexShader(), ShaderParameters); RHICmdList.DrawPrimitive(0, 1, 1); })
203 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputBufferUAV, ERHIAccess::UAVGraphics, ERHIAccess::CopySrc, EResourceTransitionFlags::None))
207 Объявляет — const uint32 ExpectedOutput[MaxVertices] = { 0, 1, 2 };
208 Объявляет — TConstArrayView<uint8> ExpectedOutputView = MakeArrayView(reinterpret_cast<const uint8*>(ExpectedOutput), sizeof(ExpectedOutput));
209 Объявляет — const bool bSucceeded = FRHIBufferTests::VerifyBufferContents(TEXT("GraphicsUAV_VertexShader"), RHICmdList, OutputBuffer, ExpectedOutputView);
211 Возвращает bSucceeded
```

<a id="sym-816347"></a>

## FRHIGraphicsUAVTests::Test_GraphicsUAV_VertexShader::__anon4c98a6f00202

Plugins/Tests/RHITests/Source/RHITests/Private/RHIGraphicsUAVTests.cpp, строка 196 · function

```
FRHIGraphicsUAVTests::Test_GraphicsUAV_VertexShader::__anon4c98a6f00202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 196–201

```
195 Захват лямбды — [&VertexShader, &OutputBufferUAV]
197 Объявляет — FRHIBatchedShaderParameters& ShaderParameters = RHICmdList.GetScratchShaderParameters();
198 Вызывает SetUAVParameter(ShaderParameters, VertexShader->RWVertexShaderOutput, OutputBufferUAV)
199 Вызывает RHICmdList.SetBatchedShaderParameters(VertexShader.GetVertexShader(), ShaderParameters)
200 Вызывает RHICmdList.DrawPrimitive(0, 1, 1)
```

<a id="sym-816348"></a>

## FFillBufferCS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReadbackTests.cpp, строка 18 · prototype

```
FFillBufferCS::DECLARE_GLOBAL_SHADER(FFillBufferCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816349"></a>

## FFillBufferCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReadbackTests.cpp, строка 19 · prototype

```
FFillBufferCS::SHADER_USE_PARAMETER_STRUCT(FFillBufferCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-816350"></a>

## FFillBufferCS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReadbackTests.cpp, строка 24 · function

```
void FFillBufferCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 24–29

```
26 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
27 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), ThreadGroupSizeX)
28 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_Y"), ThreadGroupSizeY)
```

<a id="sym-816351"></a>

## FFillTexturesCS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReadbackTests.cpp, строка 43 · prototype

```
FFillTexturesCS::DECLARE_GLOBAL_SHADER(FFillTexturesCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816352"></a>

## FFillTexturesCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReadbackTests.cpp, строка 44 · prototype

```
FFillTexturesCS::SHADER_USE_PARAMETER_STRUCT(FFillTexturesCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-816353"></a>

## FFillTexturesCS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReadbackTests.cpp, строка 49 · function

```
void FFillTexturesCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 49–54

```
51 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
52 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), ThreadGroupSizeX)
53 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_Y"), ThreadGroupSizeY)
```

<a id="sym-816354"></a>

## FRHIReadbackTests::Test_BufferReadback

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReadbackTests.cpp, строка 66 · function

```
bool FRHIReadbackTests::Test_BufferReadback(FRHICommandListImmediate & RHICmdList)
```

AST · строки 66–230

```
68 Объявляет — const uint32 NumElements = 40;
69 Объявляет — const uint32 TypedBufferSize = NumElements * sizeof(uint32);
70 Объявляет — const uint32 ByteAddressBufferSize = NumElements * sizeof(uint32);
71 Объявляет — const uint32 StructuredBufferSize = NumElements * sizeof(FStructuredBufferElem);
73 Объявляет — FBufferRHIRef TypedBuffer, ByteAddressBuffer, StructuredBuffer;
74 Объявляет — FUnorderedAccessViewRHIRef TypedBufferUAV, ByteAddressBufferUAV, StructuredBufferUAV;
80 Объявляет — const EBufferUsageFlags TypedBufferUsage = EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy;
81 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("TypedBuffer"), TypedBufferSize, 0, TypedBufferUsage) .SetInitialState(ERHIAccess::UAVCompute);
84 Записывает в TypedBuffer значение RHICmdList.CreateBuffer(CreateDesc)
86 Объявляет — auto TypedBufferUAVCreateDesc = FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT) .SetNumElements(NumElements);
90 Записывает в TypedBufferUAV значение RHICmdList.CreateUnorderedAccessView(TypedBuffer, TypedBufferUAVCreateDesc)
94 Объявляет — const EBufferUsageFlags ByteAddressBufferUsage = EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy | EBufferUsageFlags::ByteAddressBuffer | EBufferUsageFlags::StructuredBuffer;
95 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("ByteAddressBuffer"), ByteAddressBufferSize, sizeof(uint32), ByteAddressBufferUsage) .SetInitialState(ERHIAccess::UAVCompute);
98 Записывает в ByteAddressBuffer значение RHICmdList.CreateBuffer(CreateDesc)
100 Объявляет — auto ByteAddressBufferUAVCreateDesc = FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Raw);
102 Записывает в ByteAddressBufferUAV значение RHICmdList.CreateUnorderedAccessView(ByteAddressBuffer, ByteAddressBufferUAVCreateDesc)
106 Объявляет — const EBufferUsageFlags StructuredBufferUsage = EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy | EBufferUsageFlags::StructuredBuffer;
107 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("StructuredBuffer"), StructuredBufferSize, sizeof(FStructuredBufferElem), StructuredBufferUsage) .SetInitialState(ERHIAccess::UAVCompute);
110 Записывает в StructuredBuffer значение RHICmdList.CreateBuffer(CreateDesc)
112 Объявляет — auto StructuredBufferUAVCreateDesc = FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Structured) .SetStride(sizeof(FStructuredBufferElem)) .SetNumElements(NumElements);
116 Записывает в StructuredBufferUAV значение RHICmdList.CreateUnorderedAccessView(StructuredBuffer, StructuredBufferUAVCreateDesc)
123 Объявляет — TShaderMapRef<FFillBufferCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
124 Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp(NumElements, FFillBufferCS::ThreadGroupSizeX);
126 Объявляет — FFillBufferCS::FParameters Parameters;
127 Записывает в Parameters.TypedBufferUAV значение TypedBufferUAV
128 Записывает в Parameters.ByteAddressBufferUAV значение ByteAddressBufferUAV
129 Записывает в Parameters.StructuredBufferUAV значение StructuredBufferUAV
130 Записывает в Parameters.NumElements значение NumElements
132 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(NumThreadGroups, 1, 1))
134 Вызывает RHICmdList.Transition({ FRHITransitionInfo(TypedBufferUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc), FRHITransitionInfo(ByteAddressBufferUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc), FRHITransitionInfo(StructuredBufferUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc) })
142 Объявляет — FRHIGPUBufferReadback TypedBufferReadback(TEXT("TypedBufferReadback"));
143 Вызывает TypedBufferReadback.EnqueueCopy(RHICmdList, TypedBuffer, TypedBufferSize)
145 Объявляет — FRHIGPUBufferReadback ByteAddressBufferReadback(TEXT("ByteAddressBufferReadback"));
146 Вызывает ByteAddressBufferReadback.EnqueueCopy(RHICmdList, ByteAddressBuffer, ByteAddressBufferSize)
148 Объявляет — FRHIGPUBufferReadback StructuredBufferReadback(TEXT("StructuredBufferReadback"));
149 Вызывает StructuredBufferReadback.EnqueueCopy(RHICmdList, StructuredBuffer, StructuredBufferSize)
152 Объявляет — constexpr bool bFlushResources = true;
153 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources)
156 Объявляет — bool bTypedBufferResult = true;
159 Объявляет — const uint32* TypedBufferData = (const uint32*)TypedBufferReadback.Lock(TypedBufferSize);
160 Цикл — for (uint32 Index = 0; Index < NumElements; ++Index)
162   Объявляет — const uint32 ExpectedVal = Index;
163   Если (TypedBufferData[Index] != ExpectedVal)
165     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Typed Buffer Readback\"\n\nIndex: %u; Expected Data: %u; Actual Data: %u\n\n", Index, ExpectedVal, TypedBufferData[Index])
166     Записывает в bTypedBufferResult значение false
167     Выходит из ближайшего цикла или switch — break;
171 Если (bTypedBufferResult)
173   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"Typed Buffer Readback\"")
176 Вызывает TypedBufferReadback.Unlock()
180 Объявляет — bool bByteAddressBufferResult = true;
183 Объявляет — const uint32* ByteAddressBufferData = (const uint32*)ByteAddressBufferReadback.Lock(ByteAddressBufferSize);
184 Цикл — for (uint32 Index = 0; Index < NumElements; ++Index)
186   Объявляет — const uint32 ExpectedVal = Index + 1024;
187   Если (ByteAddressBufferData[Index] != ExpectedVal)
189     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Byte Address Buffer Readback\"\n\nIndex: %u; Expected Data: %u; Actual Data: %u\n\n", Index, ExpectedVal, ByteAddressBufferData[Index])
190     Записывает в bByteAddressBufferResult значение false
191     Выходит из ближайшего цикла или switch — break;
195 Если (bByteAddressBufferResult)
197   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"Byte Address Buffer Readback\"")
200 Вызывает ByteAddressBufferReadback.Unlock()
204 Объявляет — bool bStructuredBufferResult = true;
207 Объявляет — const FStructuredBufferElem* StructuredBufferData = (const FStructuredBufferElem*)StructuredBufferReadback.Lock(StructuredBufferSize);
208 Цикл — for (uint32 Index = 0; Index < NumElements; ++Index)
210   Объявляет — const uint32 ExpectedIntVal = Index + 2048;
211   Объявляет — const float ExpectedFloatVal = Index + 4096;
212   Если (StructuredBufferData[Index].IntVal != ExpectedIntVal || StructuredBufferData[Index].FloatVal != ExpectedFloatVal)
214     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Structured Buffer Readback\"\n\nIndex: %u; Expected Int Data: %u; Actual Int Data: %u; Expected Float Data: %.2f; Actual Float Data: %.2f\n\n", Index, ExpectedIntVal, StructuredBufferData[Index].IntVal, ExpectedFloatVal, StructuredBufferData[Index].FloatVal)
216     Записывает в bStructuredBufferResult значение false
217     Выходит из ближайшего цикла или switch — break;
221 Если (bStructuredBufferResult)
223   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"Structured Buffer Readback\"")
226 Вызывает StructuredBufferReadback.Unlock()
229 Возвращает bTypedBufferResult && bByteAddressBufferResult && bStructuredBufferResult
```

<a id="sym-816355"></a>

## FRHIReadbackTests::Test_TextureReadback

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReadbackTests.cpp, строка 232 · function

```
bool FRHIReadbackTests::Test_TextureReadback(FRHICommandListImmediate & RHICmdList)
```

AST · строки 232–442

```
234 Объявляет — const FUintVector3 TextureSize(521, 491, 5);
236 Объявляет — FTextureRHIRef Texture2D, Texture3D, TextureArray;
237 Объявляет — FUnorderedAccessViewRHIRef Texture2DUAV, Texture3DUAV, TextureArrayUAV;
243 Объявляет — const FRHITextureCreateDesc Texture2DDesc = FRHITextureCreateDesc::Create2D(TEXT("Texture2D")) .SetFlags(ETextureCreateFlags::UAV) .SetExtent(TextureSize.X, TextureSize.Y) .SetNumMips(1) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::UAVCompute);
251 Записывает в Texture2D значение RHICmdList.CreateTexture(Texture2DDesc)
252 Объявляет — auto Texture2DUAVDesc = FRHIViewDesc::CreateTextureUAV() .SetDimensionFromTexture(Texture2D) .SetFormat(PF_R32_UINT);
256 Записывает в Texture2DUAV значение RHICmdList.CreateUnorderedAccessView(Texture2D, Texture2DUAVDesc)
260 Объявляет — const FRHITextureCreateDesc Texture3DDesc = FRHITextureCreateDesc::Create3D(TEXT("Texture3D")) .SetFlags(ETextureCreateFlags::UAV) .SetExtent(TextureSize.X, TextureSize.Y) .SetDepth(TextureSize.Z) .SetNumMips(1) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::UAVCompute);
269 Записывает в Texture3D значение RHICmdList.CreateTexture(Texture3DDesc)
270 Объявляет — auto Texture3DUAVDesc = FRHIViewDesc::CreateTextureUAV() .SetDimensionFromTexture(Texture3D) .SetFormat(PF_R32_UINT);
274 Записывает в Texture3DUAV значение RHICmdList.CreateUnorderedAccessView(Texture3D, Texture3DUAVDesc)
278 Объявляет — const FRHITextureCreateDesc TextureArrayDesc = FRHITextureCreateDesc::Create2DArray(TEXT("TextureArray")) .SetFlags(ETextureCreateFlags::UAV) .SetExtent(TextureSize.X, TextureSize.Y) .SetArraySize(TextureSize.Z) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::UAVCompute);
286 Записывает в TextureArray значение RHICmdList.CreateTexture(TextureArrayDesc)
287 Объявляет — auto TextureArrayUAVDesc = FRHIViewDesc::CreateTextureUAV() .SetDimensionFromTexture(TextureArray) .SetFormat(PF_R32_UINT);
291 Записывает в TextureArrayUAV значение RHICmdList.CreateUnorderedAccessView(TextureArray, TextureArrayUAVDesc)
298 Объявляет — TShaderMapRef<FFillTexturesCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
299 Объявляет — const uint32 NumThreadGroupsX = FMath::DivideAndRoundUp(TextureSize.X, FFillTexturesCS::ThreadGroupSizeX);
300 Объявляет — const uint32 NumThreadGroupsY = FMath::DivideAndRoundUp(TextureSize.Y, FFillTexturesCS::ThreadGroupSizeY);
302 Объявляет — FFillTexturesCS::FParameters Parameters;
303 Записывает в Parameters.Texture2DUAV значение Texture2DUAV
304 Записывает в Parameters.Texture3DUAV значение Texture3DUAV
305 Записывает в Parameters.TextureArrayUAV значение TextureArrayUAV
306 Записывает в Parameters.TextureSize значение TextureSize
308 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(NumThreadGroupsX, NumThreadGroupsY, 1))
310 Вызывает RHICmdList.Transition({ FRHITransitionInfo(Texture2DUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc), FRHITransitionInfo(Texture3DUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc), FRHITransitionInfo(TextureArrayUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc) })
318 Объявляет — FIntVector ReadbackOffset2D(17, 23, 0), ReadbackOffset3D(17, 23, 1), ReadbackOffsetArray(17, 23, 0);
319 Объявляет — FIntVector ReadbackSize2D(293, 173, 1), ReadbackSize3D(293, 173, 3), ReadbackSizeArray(293, 173, 1);
320 Объявляет — const uint32 ReadbackArraySlice = 2;
322 Объявляет — FRHIGPUTextureReadback Texture2DReadback(TEXT("Texture2DReadback"));
323 Вызывает Texture2DReadback.EnqueueCopy(RHICmdList, Texture2D, ReadbackOffset2D, 0, ReadbackSize2D)
326 Если (GRHIGlobals.SupportLinearTextureVolumeFormat == false)
328   Записывает в ReadbackOffset3D.Z значение 0
329   Записывает в ReadbackSize3D.Z значение 1
332 Объявляет — FRHIGPUTextureReadback Texture3DReadback(TEXT("Texture3DReadback"));
333 Вызывает Texture3DReadback.EnqueueCopy(RHICmdList, Texture3D, ReadbackOffset3D, 0, ReadbackSize3D)
335 Объявляет — FRHIGPUTextureReadback TextureArrayReadback(TEXT("TextureArrayReadback"));
336 Вызывает TextureArrayReadback.EnqueueCopy(RHICmdList, TextureArray, ReadbackOffsetArray, ReadbackArraySlice, ReadbackSizeArray)
339 Объявляет — constexpr bool bFlushResources = true;
340 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources)
343 Объявляет — bool bTexture2DResult = true;
346 Объявляет — int32 RowPitchInPixels;
347 Объявляет — const uint32* Texture2DData = (const uint32*)Texture2DReadback.Lock(RowPitchInPixels);
348 Объявляет — const uint32* RowStart = Texture2DData;
349 Цикл — for (int32 Y = 0; Y < ReadbackSize2D.Y && bTexture2DResult; ++Y)
351   Цикл — for (int32 X = 0; X < ReadbackSize2D.X; ++X)
353     Объявляет — const uint32 ExpectedVal = (Y + ReadbackOffset2D.Y) * TextureSize.X + (X + ReadbackOffset2D.X);
354     Если (RowStart[X] != ExpectedVal)
356       Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Texture 2D Readback\"\n\nCoords: (%u, %u); Expected Data: %u; Actual Data: %u\n\n", X, Y, ExpectedVal, RowStart[X])
357       Записывает в bTexture2DResult значение false
358       Выходит из ближайшего цикла или switch — break;
362   Обновляет RowStart операцией += с RowPitchInPixels
365 Если (bTexture2DResult)
367   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"Texture 2D Readback\"")
370 Вызывает Texture2DReadback.Unlock()
374 Объявляет — bool bTexture3DResult = true;
377 Объявляет — int32 RowPitchInPixels, BufferHeight;
378 Объявляет — const uint32* Texture3DData = (const uint32*)Texture3DReadback.Lock(RowPitchInPixels, &BufferHeight);
379 Объявляет — const uint32* SliceStart = Texture3DData;
380 Цикл — for (int32 Z = 0; Z < ReadbackSize3D.Z && bTexture3DResult; ++Z)
382   Объявляет — const uint32* RowStart = SliceStart;
383   Цикл — for (int32 Y = 0; Y < ReadbackSize3D.Y && bTexture3DResult; ++Y)
385     Цикл — for (int32 X = 0; X < ReadbackSize3D.X; ++X)
387       Объявляет — const uint32 ExpectedVal = (Y + ReadbackOffset3D.Y) * TextureSize.X + (X + ReadbackOffset3D.X) + (Z + ReadbackOffset3D.Z + 10) * 1024;
388       Если (RowStart[X] != ExpectedVal)
390         Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Texture 3D Readback\"\n\nCoords: (%u, %u, %u); Expected Data: %u; Actual Data: %u\n\n", X, Y, Z, ExpectedVal, RowStart[X])
391         Записывает в bTexture3DResult значение false
392         Выходит из ближайшего цикла или switch — break;
396     Обновляет RowStart операцией += с RowPitchInPixels
399   Обновляет SliceStart операцией += с BufferHeight * RowPitchInPixels
402 Если (bTexture3DResult)
404   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"Texture 3D Readback\"")
407 Вызывает Texture3DReadback.Unlock()
411 Объявляет — bool bTextureArrayResult = true;
414 Объявляет — int32 RowPitchInPixels;
415 Объявляет — const uint32* TextureArrayData = (const uint32*)TextureArrayReadback.Lock(RowPitchInPixels);
416 Объявляет — const uint32* RowStart = TextureArrayData;
417 Цикл — for (int32 Y = 0; Y < ReadbackSizeArray.Y && bTextureArrayResult; ++Y)
419   Цикл — for (int32 X = 0; X < ReadbackSizeArray.X; ++X)
421     Объявляет — const uint32 ExpectedVal = (Y + ReadbackOffsetArray.Y) * TextureSize.X + (X + ReadbackOffsetArray.X) + (ReadbackArraySlice + 10 + TextureSize.Z) * 1024;
422     Если (RowStart[X] != ExpectedVal)
424       Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"Texture Array Readback\"\n\nCoords: (%u, %u); Slice: %u; Expected Data: %u; Actual Data: %u\n\n", X, Y, ReadbackArraySlice, ExpectedVal, RowStart[X])
425       Записывает в bTextureArrayResult значение false
426       Выходит из ближайшего цикла или switch — break;
430   Обновляет RowStart операцией += с RowPitchInPixels
433 Если (bTextureArrayResult)
435   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"Texture Array Readback\"")
438 Вызывает TextureArrayReadback.Unlock()
441 Возвращает bTexture2DResult && bTexture3DResult && bTextureArrayResult
```

<a id="sym-816356"></a>

## FRHIReservedResourceTests::Test_ReservedResource_CreateVolumeTexture

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReservedResourceTests.cpp, строка 9 · function

```
bool FRHIReservedResourceTests::Test_ReservedResource_CreateVolumeTexture(FRHICommandListImmediate & RHICmdList)
```

AST · строки 9–76

```
11 Если (!GRHIGlobals.ReservedResources.SupportsVolumeTextures)
13   Возвращает true
20 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create3D(TEXT("TestTinyReservedTexture3D"));
21 Вызывает Desc.SetFlags(TexCreate_ShaderResource | TexCreate_ReservedResource | TexCreate_ImmediateCommit) .SetExtent(FIntPoint(8, 8)) .SetDepth(8) .SetNumMips(1) .SetFormat(PF_A32B32G32R32F) .SetInitialState(ERHIAccess::SRVCompute)
28 Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
34 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create3D(TEXT("TestSmallReservedTexture3D"));
35 Вызывает Desc.SetFlags(TexCreate_ShaderResource | TexCreate_ReservedResource | TexCreate_ImmediateCommit) .SetExtent(FIntPoint(128, 128)) .SetDepth(64) .SetNumMips(1) .SetFormat(PF_A32B32G32R32F) .SetInitialState(ERHIAccess::SRVCompute)
42 Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
49 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create3D(TEXT("TestMediumReservedTexture3D"));
50 Вызывает Desc.SetFlags(TexCreate_ShaderResource | TexCreate_ReservedResource | TexCreate_ImmediateCommit) .SetExtent(FIntPoint(1024, 1024)) .SetDepth(8) .SetNumMips(1) .SetFormat(PF_A32B32G32R32F) .SetInitialState(ERHIAccess::SRVCompute)
57 Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
64 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create3D(TEXT("TestHugeReservedTexture3D"));
65 Вызывает Desc.SetFlags(TexCreate_ShaderResource | TexCreate_ReservedResource) .SetExtent(FIntPoint(2048, 2048)) .SetDepth(2048) .SetNumMips(1) .SetFormat(PF_A32B32G32R32F) .SetInitialState(ERHIAccess::SRVCompute)
72 Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
75 Возвращает true
```

<a id="sym-816357"></a>

## FRHIReservedResourceTests::Test_ReservedResource_CreateTexture

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReservedResourceTests.cpp, строка 78 · function

```
bool FRHIReservedResourceTests::Test_ReservedResource_CreateTexture(FRHICommandListImmediate & RHICmdList)
```

AST с фрагментами · строки 78–169

```
80 Если (!GRHIGlobals.ReservedResources.Supported)
82   Возвращает true
85 Объявляет — const ETextureCreateFlags CreateFlags = TexCreate_ShaderResource | TexCreate_ReservedResource | TexCreate_ImmediateCommit;
90 Объявляет — const EPixelFormat TestFormats[] = { PF_DXT1, PF_R8, PF_R32_UINT, };
97 Операция — struct FTestTextureConfig { FIntPoint Extent = FIntPoint(1,1); int32 NumMips = 1; int32 ArraySize = 1; }
104 Объявляет — const int32 TileSize = GRHIGlobals.ReservedResources.TextureArrayMinimumMipDimension;
106 Объявляет — FTestTextureConfig TestConfigs[] = { // Texture arrays FTestTextureConfig{.Extent = FIntPoint(TileSize * 8, TileSize), .NumMips = 1, .ArraySize = 2}, FTestTextureConfig{.Extent = FIntPoint(TileSize * 2, TileSize), .NumMips = 1, .ArraySize = 3}, // Regular textures FTestTextureConfig{.Extent = FIntPoint(4096, 128), .NumMips = 1, .ArraySize = 1}, FTestTextureConfig{.Extent = FIntPoint(128, 128), .NumMips = 1, .ArraySize = 1}, FTestTextureConfig{.Extent = FIntPoint(512, 128), .NumMips = 1, .ArraySize = 1}, FTestTextureConfig{.Extent = FIntPoint(512, 128), .NumMips = 1, .ArraySize = 1}, FTestTextureConfig{.Extent = FIntPoint(4, 4), .NumMips = 1, .ArraySize = 1}, #if 0 // TODO: as of 2023-10-18, reserved textures with mips are not supported FTestTextureConfig{.Extent = FIntPoint(128, 128), .NumMips = 2, .ArraySize = 2}, FTestTextureConfig{.Extent = FIntPoint(512, 128), .NumMips = 2, .ArraySize = 2}, FTestTextureConfig{.Extent = FIntPoint(512, 128), .NumMips = 5, .ArraySize = 2}, FTestTextureConfig{.Extent = FIntPoint(4, 4), .NumMips = 2, .ArraySize = 2}, #endif };
129 Перебор — for (FTestTextureConfig Config : TestConfigs)
131   Перебор — for (EPixelFormat Format : TestFormats)
133     Объявляет — FRHITextureCreateDesc Desc;
135     Если (Config.ArraySize > 1)
137       Записывает в Desc значение FRHITextureCreateDesc::Create2DArray(TEXT("TestReservedTexture2DArray"))
138       Вызывает Desc.SetArraySize(Config.ArraySize)
140     Иначе
142       Записывает в Desc значение FRHITextureCreateDesc::Create2D(TEXT("TestReservedTexture2D"))
145     Вызывает Desc.SetFlags(CreateFlags) .SetExtent(Config.Extent) .SetNumMips(Config.NumMips) .SetFormat(Format) .SetInitialState(ERHIAccess::SRVCompute)
151     Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
158 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("TestHugeReservedTexture2D"));
159 Вызывает Desc.SetFlags(TexCreate_ShaderResource | TexCreate_ReservedResource) .SetExtent(FIntPoint(16384, 16384)) .SetNumMips(1) .SetFormat(PF_A32B32G32R32F) .SetInitialState(ERHIAccess::SRVCompute)
165 Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
168 Возвращает true
```

<a id="sym-816358"></a>

## FRHIReservedResourceTests::Test_ReservedResource_CreateTextureWithMips

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReservedResourceTests.cpp, строка 171 · function

```
bool FRHIReservedResourceTests::Test_ReservedResource_CreateTextureWithMips(FRHICommandListImmediate & RHICmdList)
```

AST · строки 171–206

```
173 Если (!GRHIGlobals.ReservedResources.Supported)
175   Возвращает true
181 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2DArray(TEXT("TestReservedTextureArray2DWithMips"));
182 Вызывает Desc.SetFlags(TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_ReservedResource | TexCreate_ImmediateCommit) .SetExtent(FIntPoint(1024, 1024)) .SetArraySize(2) .SetNumMips(3) .SetFormat(PF_R8) .SetInitialState(ERHIAccess::SRVCompute)
189 Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
195 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("TestReservedTexture2DWithMips"));
196 Вызывает Desc.SetFlags(TexCreate_ShaderResource | TexCreate_ReservedResource | TexCreate_ImmediateCommit) .SetExtent(FIntPoint(128, 128)) .SetNumMips(8) // full mip chain down to 1x1 .SetFormat(PF_A32B32G32R32F) .SetInitialState(ERHIAccess::SRVCompute)
202 Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
205 Возвращает true
```

<a id="sym-816359"></a>

## FRHIReservedResourceTests::Test_ReservedResource_CreateBuffer

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReservedResourceTests.cpp, строка 208 · function

```
bool FRHIReservedResourceTests::Test_ReservedResource_CreateBuffer(FRHICommandListImmediate & RHICmdList)
```

AST · строки 208–260

```
210 Если (!GRHIGlobals.ReservedResources.Supported)
212   Возвращает true
218 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("TestSmallReservedVertexBuffer"), 32768) .AddUsage(EBufferUsageFlags::ReservedResource) .SetInitialState(ERHIAccess::CopyDest);
222 Объявляет — FBufferRHIRef Buffer = RHICmdList.CreateBuffer(CreateDesc);
226 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("TestSmallReservedUAV"), 32768, 4, EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource) .AddUsage(EBufferUsageFlags::ReservedResource) .SetInitialState(ERHIAccess::UAVGraphics);
230 Объявляет — FBufferRHIRef Buffer = RHICmdList.CreateBuffer(CreateDesc);
234 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("TestReservedVertexBuffer"), 32 * 1024 * 1024) .AddUsage(EBufferUsageFlags::ReservedResource) .SetInitialState(ERHIAccess::CopyDest);
238 Объявляет — FBufferRHIRef Buffer = RHICmdList.CreateBuffer(CreateDesc);
241 Если (GRHIGlobals.RayTracing.Supported)
243   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("TestReservedAccelerationStructureBuffer"), 32 * 1024 * 1024, 4, EBufferUsageFlags::AccelerationStructure) .AddUsage(EBufferUsageFlags::ReservedResource) .SetInitialState(ERHIAccess::BVHWrite);
247   Объявляет — FBufferRHIRef Buffer = RHICmdList.CreateBuffer(CreateDesc);
250 Если (GRHIGlobals.RayTracing.Supported)
252   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("TestReservedRayTracingScratchBuffer"), 32 * 1024 * 1024, 4, EBufferUsageFlags::RayTracingScratch) .AddUsage(EBufferUsageFlags::ReservedResource) .SetInitialState(ERHIAccess::UAVCompute);
256   Объявляет — FBufferRHIRef Buffer = RHICmdList.CreateBuffer(CreateDesc);
259 Возвращает true
```

<a id="sym-816360"></a>

## CommitBuffer

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReservedResourceTests.cpp, строка 262 · function

```
void CommitBuffer(FRHICommandListImmediate & RHICmdList,FRHIBuffer * Buffer,uint64 CommitSize,ERHIAccess StateBefore,ERHIAccess StateAfter)
```

AST · строки 262–276

```
264 Объявляет — FRHITransitionInfo TransitionInfo(Buffer, StateBefore, StateAfter, FRHICommitResourceInfo(CommitSize));
266 Объявляет — TArrayView<const FRHITransitionInfo> TransitionInfos = MakeArrayView(&TransitionInfo, 1);
268 Объявляет — FRHITransitionCreateInfo CreateInfo( ERHIPipeline::Graphics, ERHIPipeline::Graphics, ERHITransitionCreateFlags::None, TransitionInfos);
272 Объявляет — const FRHITransition* Transition = RHICreateTransition(CreateInfo);
274 Вызывает RHICmdList.BeginTransition(Transition)
275 Вызывает RHICmdList.EndTransition(Transition)
```

<a id="sym-816361"></a>

## VerifyBufferRanges

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReservedResourceTests.cpp, строка 287 · function

```
bool VerifyBufferRanges(const TCHAR * TestName,FRHICommandListImmediate & RHICmdList,FRHIBuffer * Buffer,TConstArrayView<FBufferVerificationRange> Ranges)
```

AST · строки 287–320

```
289 Возвращает FRHIBufferTests::VerifyBufferContents(TestName, RHICmdList, MakeArrayView(&Buffer, 1), [Ranges](int32 /*BufferIndex*/, void* Ptr, uint32 NumBytes) { const uint32 Stride = sizeof(FBufferVerificationRange::ExpectedValue); const uint32 BufferNumElements = NumBytes / Stride; const uint32* BufferData = reinterpret_cast<const uint32*>(Ptr); for (const FBufferVerificationRange& Range : Ranges) { check(Range.BeginByteOffset % Stride == 0); check(Range.EndByteOffset % Stride == 0); const uint32 ElemBegin = Range.BeginByteOffset / Stride; const uint32 ElemEnd = Range.EndByteOffset / Stride; if (ElemBegin >= BufferNumElements || ElemEnd > BufferNumElements) { return false; } for (uint32 i = ElemBegin; i < ElemEnd; ++i) { if (BufferData[i] != Range.ExpectedValue) { return false; } } } return true; })
```

<a id="sym-816362"></a>

## VerifyBufferRanges::__anondec313db0102

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReservedResourceTests.cpp, строка 291 · function

```
VerifyBufferRanges::__anondec313db0102(int32 , void* Ptr, uint32 NumBytes)
```

Лямбда AST · строки 291–319

```
290 Захват лямбды — [Ranges]
292 Объявляет — const uint32 Stride = sizeof(FBufferVerificationRange::ExpectedValue);
293 Объявляет — const uint32 BufferNumElements = NumBytes / Stride;
294 Объявляет — const uint32* BufferData = reinterpret_cast<const uint32*>(Ptr);
296 Перебор — for (const FBufferVerificationRange& Range : Ranges)
298   Вызывает check(Range.BeginByteOffset % Stride == 0)
299   Вызывает check(Range.EndByteOffset % Stride == 0)
301   Объявляет — const uint32 ElemBegin = Range.BeginByteOffset / Stride;
302   Объявляет — const uint32 ElemEnd = Range.EndByteOffset / Stride;
304   Если (ElemBegin >= BufferNumElements || ElemEnd > BufferNumElements)
306     Возвращает false
309   Цикл — for (uint32 i = ElemBegin; i < ElemEnd; ++i)
311     Если (BufferData[i] != Range.ExpectedValue)
313       Возвращает false
318 Возвращает true
```

<a id="sym-816363"></a>

## FRHIReservedResourceTests::Test_ReservedResource_CommitBuffer

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReservedResourceTests.cpp, строка 323 · function

```
bool FRHIReservedResourceTests::Test_ReservedResource_CommitBuffer(FRHICommandListImmediate & RHICmdList)
```

AST · строки 323–364

```
325 Если (!GRHIGlobals.ReservedResources.Supported)
327   Возвращает true
330 Объявляет — const int32 TileSizeInBytes = GRHIGlobals.ReservedResources.TileSizeInBytes;
331 Объявляет — const int32 BufferSizeInBytes = TileSizeInBytes * 128;
333 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("TestReservedBufferExplicitCommit"), BufferSizeInBytes, 4, EBufferUsageFlags::ReservedResource | EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute);
337 Объявляет — FBufferRHIRef Buffer = RHICmdList.CreateBuffer(CreateDesc);
339 Объявляет — FUnorderedAccessViewRHIRef BufferUAV = RHICmdList.CreateUnorderedAccessView(Buffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT));
349 Объявляет — const int32 CommitSizeInBytes = BufferSizeInBytes / 2;
350 Вызывает CommitBuffer(RHICmdList, Buffer, CommitSizeInBytes, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute)
352 Объявляет — const uint32 ClearValue = ~0u;
353 Вызывает RHICmdList.ClearUAVUint(BufferUAV, FUintVector4(ClearValue))
355 Вызывает RHICmdList.Transition(FRHITransitionInfo(Buffer, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
357 Объявляет — bool bSucceeded = VerifyBufferRanges(TEXT("Test_ReservedResource_CommitBuffer"), RHICmdList, Buffer, { {0, CommitSizeInBytes, ClearValue}, // First range is committed and expected to contain the value written by ClearUAVUint {CommitSizeInBytes, BufferSizeInBytes, 0u} // We follow the D3D convention for unmapped page access: writes are no-op, reads return 0 });
363 Возвращает bSucceeded
```

<a id="sym-816364"></a>

## FRHIReservedResourceTests::Test_ReservedResource_DecommitBuffer

Plugins/Tests/RHITests/Source/RHITests/Private/RHIReservedResourceTests.cpp, строка 366 · function

```
bool FRHIReservedResourceTests::Test_ReservedResource_DecommitBuffer(FRHICommandListImmediate & RHICmdList)
```

AST · строки 366–449

```
368 Если (!GRHIGlobals.ReservedResources.Supported)
370   Возвращает true
373 Объявляет — const int32 TileSizeInBytes = GRHIGlobals.ReservedResources.TileSizeInBytes;
374 Объявляет — const int32 BufferSizeInBytes = TileSizeInBytes * 128;
376 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("TestReservedBufferExplicitCommit"), BufferSizeInBytes, 4, EBufferUsageFlags::ReservedResource | EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute);
380 Объявляет — FBufferRHIRef Buffer = RHICmdList.CreateBuffer(CreateDesc);
382 Объявляет — FUnorderedAccessViewRHIRef BufferUAV = RHICmdList.CreateUnorderedAccessView(Buffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT));
389 Вызывает CommitBuffer(RHICmdList, Buffer, BufferSizeInBytes / 4, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute)
390 Вызывает CommitBuffer(RHICmdList, Buffer, BufferSizeInBytes / 2, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute)
391 Вызывает CommitBuffer(RHICmdList, Buffer, BufferSizeInBytes, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute)
393 Объявляет — const uint32 ClearValue = ~0u;
394 Вызывает RHICmdList.ClearUAVUint(BufferUAV, FUintVector4(ClearValue))
395 Вызывает RHICmdList.Transition(FRHITransitionInfo(Buffer, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
397 Объявляет — FRHIBuffer* Buffers[] = { Buffer.GetReference() };
401 Объявляет — bool bSucceeded = false;
403 Записывает в bSucceeded значение VerifyBufferRanges(TEXT("Test_ReservedResource_DecommitBuffer_Init"), RHICmdList, Buffer, { {0, BufferSizeInBytes, ClearValue} })
408 Если (!bSucceeded)
410   Возвращает false
414 Вызывает CommitBuffer(RHICmdList, Buffer, BufferSizeInBytes - TileSizeInBytes, ERHIAccess::CopySrc, ERHIAccess::UAVCompute)
415 Вызывает CommitBuffer(RHICmdList, Buffer, TileSizeInBytes * 2, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute)
416 Вызывает CommitBuffer(RHICmdList, Buffer, TileSizeInBytes * 3, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute)
417 Вызывает CommitBuffer(RHICmdList, Buffer, TileSizeInBytes, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute)
419 Вызывает RHICmdList.ClearUAVUint(BufferUAV, FUintVector4(ClearValue))
420 Вызывает RHICmdList.Transition(FRHITransitionInfo(Buffer, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
422 Записывает в bSucceeded значение VerifyBufferRanges(TEXT("Test_ReservedResource_DecommitBuffer_Partial"), RHICmdList, Buffer, { {0, TileSizeInBytes, ClearValue}, // First tile expected to retain value {TileSizeInBytes, BufferSizeInBytes, 0u} // The rest of the buffer is expected to read 0s })
428 Если (!bSucceeded)
430   Возвращает false
435 Вызывает CommitBuffer(RHICmdList, Buffer, BufferSizeInBytes / 2, ERHIAccess::CopySrc, ERHIAccess::UAVCompute)
436 Вызывает CommitBuffer(RHICmdList, Buffer, BufferSizeInBytes, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute)
438 Объявляет — const uint32 ClearValue2 = 0x11223344;
440 Вызывает RHICmdList.ClearUAVUint(BufferUAV, FUintVector4(ClearValue2))
441 Вызывает RHICmdList.Transition(FRHITransitionInfo(Buffer, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
443 Записывает в bSucceeded значение VerifyBufferRanges(TEXT("Test_ReservedResource_DecommitBuffer_Init"), RHICmdList, Buffer, { {0, BufferSizeInBytes, ClearValue2} })
448 Возвращает bSucceeded
```

<a id="sym-816365"></a>

## FRootConstantsTestShaderBase::FRootConstantsTestShaderBase

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 23 · prototype

```
FRootConstantsTestShaderBase::FRootConstantsTestShaderBase()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816366"></a>

## FRootConstantsTestShaderBase::FRootConstantsTestShaderBase

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 24 · function

```
FRootConstantsTestShaderBase::FRootConstantsTestShaderBase(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 24–27

```
25 Инициализирует — : FGlobalShader(Initializer)
26 Пустое тело функции.
```

<a id="sym-816367"></a>

## FRootConstantsTestShaderBase::ShouldCompilePermutation

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 29 · function

```
bool FRootConstantsTestShaderBase::ShouldCompilePermutation(const FShaderPermutationParameters & Parameters)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsShaderRootConstants с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsShaderRootConstants(Parameters.Platform)
```

<a id="sym-816368"></a>

## FRootConstantsTestShaderBase::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 34 · function

```
void FRootConstantsTestShaderBase::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 34–38

```
36 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
37 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_RootConstants)
```

<a id="sym-816369"></a>

## FRootConstantsTestVS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 44 · prototype

```
FRootConstantsTestVS::DECLARE_GLOBAL_SHADER(FRootConstantsTestVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816370"></a>

## FRootConstantsTestVS::SHADER_USE_PARAMETER_STRUCT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 45 · prototype

```
FRootConstantsTestVS::SHADER_USE_PARAMETER_STRUCT(FRootConstantsTestVS,FRootConstantsTestShaderBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-816371"></a>

## FRootConstantsTestPS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 55 · prototype

```
FRootConstantsTestPS::DECLARE_GLOBAL_SHADER(FRootConstantsTestPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816372"></a>

## FRootConstantsTestPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 56 · prototype

```
FRootConstantsTestPS::SHADER_USE_PARAMETER_STRUCT(FRootConstantsTestPS,FRootConstantsTestShaderBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-816373"></a>

## FRootConstantsTestCS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 67 · prototype

```
FRootConstantsTestCS::DECLARE_GLOBAL_SHADER(FRootConstantsTestCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816374"></a>

## FRootConstantsTestCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 68 · prototype

```
FRootConstantsTestCS::SHADER_USE_PARAMETER_STRUCT(FRootConstantsTestCS,FRootConstantsTestShaderBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-816375"></a>

## ReadbackAndVerifyRootConstants

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 78 · function

```
bool ReadbackAndVerifyRootConstants(FRHICommandListImmediate & RHICmdList,FBufferRHIRef OutputBuffer,uint32 BufferSize,const FUint32Vector4 & ExpectedValue,const TCHAR * TestName)
```

AST · строки 78–112

```
85 Объявляет — FRHIGPUBufferReadback Readback(TestName);
86 Вызывает Readback.EnqueueCopy(RHICmdList, OutputBuffer, BufferSize)
88 Объявляет — constexpr bool bFlushResources = true;
89 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources)
91 Объявляет — const FUint32Vector4* OutputData = reinterpret_cast<const FUint32Vector4*>(Readback.Lock(BufferSize));
93 Объявляет — bool bResult = true;
94 Если (*OutputData != ExpectedValue)
96   Вызывает UE_LOG(LogRHIUnitTestCommandlet, Error, TEXT("Test failed. \"%s\"\n\nExpected: (%u, %u, %u, %u); Actual: (%u, %u, %u, %u)"), TestName, ExpectedValue.X, ExpectedValue.Y, ExpectedValue.Z, ExpectedValue.W, OutputData->X, OutputData->Y, OutputData->Z, OutputData->W)
101   Записывает в bResult значение false
104 Вызывает Readback.Unlock()
106 Если (bResult)
108   Вызывает UE_LOG(LogRHIUnitTestCommandlet, Display, TEXT("Test passed. \"%s\""), TestName)
111 Возвращает bResult
```

<a id="sym-816376"></a>

## RHIRootConstantsTests::Test_GraphicsShaderRootConstants

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 118 · function

```
bool RHIRootConstantsTests::Test_GraphicsShaderRootConstants(FRHICommandListImmediate & RHICmdList)
```

AST · строки 118–186

```
120 Если (!GRHISupportsShaderRootConstants || !GRHIGlobals.SupportsPixelShaderUAVs)
122   Возвращает true
125 Объявляет — const FUint32Vector4 GraphicsValue(1u, 2u, 3u, 4u);
128 Объявляет — const FRHIBufferCreateDesc OutputBufferDesc = FRHIBufferCreateDesc::CreateStructured<FUint32Vector4>(TEXT("GraphicsRootConstantsOutput"), 1) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute);
132 Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer(OutputBufferDesc);
134 Объявляет — FUnorderedAccessViewRHIRef OutputUAV = RHICmdList.CreateUnorderedAccessView( OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Structured) .SetStride(sizeof(FUint32Vector4)).SetNumElements(1) );
142 Объявляет — const FRHITextureCreateDesc RTDesc = FRHITextureCreateDesc::Create2D(TEXT("RootConstantsTest_RT"), 1, 1, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::RenderTargetable) .SetInitialState(ERHIAccess::RTV);
146 Объявляет — FTextureRHIRef RenderTarget = RHICmdList.CreateTexture(RTDesc);
148 Объявляет — TShaderMapRef<FRootConstantsTestVS> VertexShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
149 Объявляет — TShaderMapRef<FRootConstantsTestPS> PixelShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
151 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
152 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
153 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
154 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GEmptyVertexDeclaration.VertexDeclarationRHI
155 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
156 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
157 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
158 Записывает в GraphicsPSOInit.PrimitiveType значение EPrimitiveType::PT_TriangleList
160 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVCompute, ERHIAccess::UAVGraphics))
162 Объявляет — FRHITexture* ColorRTs[1] = { RenderTarget.GetReference() };
163 Объявляет — FRHIRenderPassInfo RenderPassInfo(1, ColorRTs, ERenderTargetActions::DontLoad_DontStore);
164 Вызывает RHICmdList.BeginRenderPass(RenderPassInfo, TEXT("RootConstantsGraphicsTest"))
166 Вызывает RHICmdList.SetViewport(0, 0, 0, 1, 1, 1)
167 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
168 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
170 Вызывает RHICmdList.SetShaderRootConstants(GraphicsValue)
172 Объявляет — FRootConstantsTestPS::FParameters PSParams;
173 Записывает в PSParams.GraphicsOutputUAV значение OutputUAV
175 Объявляет — FRHIBatchedShaderParameters& ShaderParams = RHICmdList.GetScratchShaderParameters();
176 Вызывает SetShaderParameters(ShaderParams, PixelShader, PSParams)
177 Вызывает RHICmdList.SetBatchedShaderParameters(PixelShader.GetPixelShader(), ShaderParams)
179 Вызывает RHICmdList.DrawPrimitive(0, 1, 1)
181 Вызывает RHICmdList.EndRenderPass()
183 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVGraphics, ERHIAccess::CopySrc))
185 Возвращает ReadbackAndVerifyRootConstants(RHICmdList, OutputBuffer, OutputBufferDesc.Size, GraphicsValue, TEXT("Graphics Shader Root Constants"))
```

<a id="sym-816377"></a>

## RHIRootConstantsTests::Test_ComputeShaderRootConstants

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.cpp, строка 189 · function

```
bool RHIRootConstantsTests::Test_ComputeShaderRootConstants(FRHICommandListImmediate & RHICmdList)
```

AST · строки 189–225

```
191 Если (!GRHISupportsShaderRootConstants)
193   Возвращает true
196 Объявляет — const FUint32Vector4 ComputeValue(11u, 22u, 33u, 44u);
198 Объявляет — const FRHIBufferCreateDesc OutputBufferDesc = FRHIBufferCreateDesc::CreateStructured<FUint32Vector4>(TEXT("ComputeRootConstantsOutput"), 1) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute);
202 Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer(OutputBufferDesc);
204 Объявляет — FUnorderedAccessViewRHIRef OutputUAV = RHICmdList.CreateUnorderedAccessView( OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Structured) .SetStride(sizeof(FUint32Vector4)).SetNumElements(1) );
212 Объявляет — TShaderMapRef<FRootConstantsTestCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
214 Вызывает RHICmdList.SetComputeShaderRootConstants(ComputeValue)
216 Объявляет — FRootConstantsTestCS::FParameters Parameters;
217 Записывает в Parameters.OutputUAV значение OutputUAV
219 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(1, 1, 1))
221 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
224 Возвращает ReadbackAndVerifyRootConstants(RHICmdList, OutputBuffer, OutputBufferDesc.Size, ComputeValue, TEXT("Compute Shader Root Constants"))
```

<a id="sym-816378"></a>

## RHIRootConstantsTests::Test_GraphicsShaderRootConstants

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.h, строка 9 · prototype

```
bool RHIRootConstantsTests::Test_GraphicsShaderRootConstants(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816376)

<a id="sym-816379"></a>

## RHIRootConstantsTests::Test_ComputeShaderRootConstants

Plugins/Tests/RHITests/Source/RHITests/Private/RHIRootConstantsTests.h, строка 10 · prototype

```
bool RHIRootConstantsTests::Test_ComputeShaderRootConstants(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816377)

<a id="sym-816380"></a>

## SHADER_PARAMETER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 15 · prototype

```
FBundleTestParameters, SHADER_PARAMETER(uint32,RecordSlot)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-816381"></a>

## FBundleTestCS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 48 · prototype

```
FBundleTestCS::DECLARE_GLOBAL_SHADER(FBundleTestCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816382"></a>

## FBundleTestCS::FBundleTestCS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 49 · prototype

```
FBundleTestCS::FBundleTestCS()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816383"></a>

## FBundleTestCS::FBundleTestCS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 50 · function

```
FBundleTestCS::FBundleTestCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 50–55

```
51 Инициализирует — : FGlobalShader(Initializer)
53 Вызывает OutBuffer.Bind(Initializer.ParameterMap, TEXT("OutBuffer"), SPF_Mandatory)
54 Вызывает BundleTest.Bind(Initializer.ParameterMap, TEXT("BundleTest"))
```

<a id="sym-816384"></a>

## FBundleTestCS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 57 · function

```
void FBundleTestCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 57–71

```
59 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ShaderBundle)
60 Если (RHISupportsShaderRootConstants(Parameters.Platform))
62   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_RootConstants)
64 Ветка препроцессора — #if WITH_EDITOR
69   Вызывает FShaderUniformBufferParameter::ModifyCompilationEnvironment(TEXT("BundleTest"), *FBundleTestParameters::FTypeInfo::GetStructMetadata(), Parameters.Platform, OutEnvironment)
```

<a id="sym-816385"></a>

## FBundleTestCS::ShouldCompilePermutation

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 73 · function

```
bool FBundleTestCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат RHISupportsShaderBundleDispatch с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает RHISupportsShaderBundleDispatch(Parameters.Platform)
```

<a id="sym-816386"></a>

## FBundleTestCS::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 78 · prototype

```
FBundleTestCS::LAYOUT_FIELD(FShaderResourceParameter,OutBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816387"></a>

## FBundleTestCS::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 79 · prototype

```
FBundleTestCS::LAYOUT_FIELD(TShaderUniformBufferParameter<FBundleTestParameters>,BundleTest)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816388"></a>

## FBundleTestMS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 85 · prototype

```
FBundleTestMS::DECLARE_GLOBAL_SHADER(FBundleTestMS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816389"></a>

## FBundleTestMS::FBundleTestMS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 86 · prototype

```
FBundleTestMS::FBundleTestMS()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816390"></a>

## FBundleTestMS::FBundleTestMS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 87 · function

```
FBundleTestMS::FBundleTestMS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 87–91

```
88 Инициализирует — : FGlobalShader(Initializer)
90 Вызывает BundleTest.Bind(Initializer.ParameterMap, TEXT("BundleTest"))
```

<a id="sym-816391"></a>

## FBundleTestMS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 93 · function

```
void FBundleTestMS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 93–104

```
95 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ShaderBundle)
96 Если (RHISupportsShaderRootConstants(Parameters.Platform))
98   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_RootConstants)
100 Вызывает OutEnvironment.SetDefine(TEXT("SHADER_BUNDLE_TEST_MS"), 1)
101 Ветка препроцессора — #if WITH_EDITOR
102   Вызывает FShaderUniformBufferParameter::ModifyCompilationEnvironment(TEXT("BundleTest"), *FBundleTestParameters::FTypeInfo::GetStructMetadata(), Parameters.Platform, OutEnvironment)
```

<a id="sym-816392"></a>

## FBundleTestMS::ShouldCompilePermutation

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 106 · function

```
bool FBundleTestMS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 106–109

```
108 Возвращает RHISupportsShaderBundleDispatch(Parameters.Platform) && RHISupportsMeshShadersTier0(Parameters.Platform)
```

<a id="sym-816393"></a>

## FBundleTestMS::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 111 · prototype

```
FBundleTestMS::LAYOUT_FIELD(TShaderUniformBufferParameter<FBundleTestParameters>,BundleTest)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816394"></a>

## FBundleTestPS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 117 · prototype

```
FBundleTestPS::DECLARE_GLOBAL_SHADER(FBundleTestPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816395"></a>

## FBundleTestPS::FBundleTestPS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 118 · prototype

```
FBundleTestPS::FBundleTestPS()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816396"></a>

## FBundleTestPS::FBundleTestPS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 119 · function

```
FBundleTestPS::FBundleTestPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 119–123

```
120 Инициализирует — : FGlobalShader(Initializer)
122 Вызывает OutBuffer.Bind(Initializer.ParameterMap, TEXT("OutBuffer"), SPF_Mandatory)
```

<a id="sym-816397"></a>

## FBundleTestPS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 125 · function

```
void FBundleTestPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 125–136

```
127 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ShaderBundle)
128 Если (RHISupportsShaderRootConstants(Parameters.Platform))
130   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_RootConstants)
132 Вызывает OutEnvironment.SetDefine(TEXT("SHADER_BUNDLE_TEST_PS"), 1)
133 Ветка препроцессора — #if WITH_EDITOR
134   Вызывает FShaderUniformBufferParameter::ModifyCompilationEnvironment(TEXT("BundleTest"), *FBundleTestParameters::FTypeInfo::GetStructMetadata(), Parameters.Platform, OutEnvironment)
```

<a id="sym-816398"></a>

## FBundleTestPS::ShouldCompilePermutation

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 138 · function

```
bool FBundleTestPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 138–141

```
140 Возвращает RHISupportsShaderBundleDispatch(Parameters.Platform) && RHISupportsMeshShadersTier0(Parameters.Platform)
```

<a id="sym-816399"></a>

## FBundleTestPS::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 143 · prototype

```
FBundleTestPS::LAYOUT_FIELD(FShaderResourceParameter,OutBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816400"></a>

## FBundleTestVS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 149 · prototype

```
FBundleTestVS::DECLARE_GLOBAL_SHADER(FBundleTestVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816401"></a>

## FBundleTestVS::FBundleTestVS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 150 · prototype

```
FBundleTestVS::FBundleTestVS()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816402"></a>

## FBundleTestVS::FBundleTestVS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 151 · function

```
FBundleTestVS::FBundleTestVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 151–154

```
152 Инициализирует — : FGlobalShader(Initializer)
153 Пустое тело функции.
```

<a id="sym-816403"></a>

## FBundleTestVS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 156 · function

```
void FBundleTestVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 156–167

```
158 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ShaderBundle)
159 Если (RHISupportsShaderRootConstants(Parameters.Platform))
161   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_RootConstants)
163 Вызывает OutEnvironment.SetDefine(TEXT("SHADER_BUNDLE_TEST_VS"), 1)
164 Ветка препроцессора — #if WITH_EDITOR
165   Вызывает FShaderUniformBufferParameter::ModifyCompilationEnvironment(TEXT("BundleTest"), *FBundleTestParameters::FTypeInfo::GetStructMetadata(), Parameters.Platform, OutEnvironment)
```

<a id="sym-816404"></a>

## FBundleTestVS::ShouldCompilePermutation

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 169 · function

```
bool FBundleTestVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат RHISupportsShaderBundleDispatch с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает RHISupportsShaderBundleDispatch(Parameters.Platform)
```

<a id="sym-816405"></a>

## FBundleTestVSPS_PS::DECLARE_GLOBAL_SHADER

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 178 · prototype

```
FBundleTestVSPS_PS::DECLARE_GLOBAL_SHADER(FBundleTestVSPS_PS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-816406"></a>

## FBundleTestVSPS_PS::FBundleTestVSPS_PS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 179 · prototype

```
FBundleTestVSPS_PS::FBundleTestVSPS_PS()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816407"></a>

## FBundleTestVSPS_PS::FBundleTestVSPS_PS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 180 · function

```
FBundleTestVSPS_PS::FBundleTestVSPS_PS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 180–185

```
181 Инициализирует — : FGlobalShader(Initializer)
183 Вызывает OutBuffer.Bind(Initializer.ParameterMap, TEXT("OutBuffer"), SPF_Mandatory)
184 Вызывает BundleTest.Bind(Initializer.ParameterMap, TEXT("BundleTest"))
```

<a id="sym-816408"></a>

## FBundleTestVSPS_PS::ModifyCompilationEnvironment

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 187 · function

```
void FBundleTestVSPS_PS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 187–198

```
189 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ShaderBundle)
190 Если (RHISupportsShaderRootConstants(Parameters.Platform))
192   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_RootConstants)
194 Вызывает OutEnvironment.SetDefine(TEXT("SHADER_BUNDLE_TEST_VSPS_PS"), 1)
195 Ветка препроцессора — #if WITH_EDITOR
196   Вызывает FShaderUniformBufferParameter::ModifyCompilationEnvironment(TEXT("BundleTest"), *FBundleTestParameters::FTypeInfo::GetStructMetadata(), Parameters.Platform, OutEnvironment)
```

<a id="sym-816409"></a>

## FBundleTestVSPS_PS::ShouldCompilePermutation

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 200 · function

```
bool FBundleTestVSPS_PS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат RHISupportsShaderBundleDispatch с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает RHISupportsShaderBundleDispatch(Parameters.Platform)
```

<a id="sym-816410"></a>

## FBundleTestVSPS_PS::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 205 · prototype

```
FBundleTestVSPS_PS::LAYOUT_FIELD(FShaderResourceParameter,OutBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816411"></a>

## FBundleTestVSPS_PS::LAYOUT_FIELD

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 206 · prototype

```
FBundleTestVSPS_PS::LAYOUT_FIELD(TShaderUniformBufferParameter<FBundleTestParameters>,BundleTest)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-816412"></a>

## CreateBundleTest

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 210 · function

```
FUniformBufferRHIRef CreateBundleTest(uint32 RecordSlot)
```

AST · строки 210–215

```
212 Объявляет — FBundleTestParameters Parameters;
213 Записывает в Parameters.RecordSlot значение RecordSlot
214 Возвращает RHICreateUniformBuffer(&Parameters, &FBundleTestParameters::FTypeInfo::GetStructMetadata()->GetLayout(), UniformBuffer_MultiFrame)
```

<a id="sym-816413"></a>

## FRHIShaderBundleTests::Test_ComputeShaderBundle

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 221 · function

```
bool FRHIShaderBundleTests::Test_ComputeShaderBundle(FRHICommandListImmediate & RHICmdList)
```

AST · строки 221–323

```
223 Если (!RHISupportsShaderBundleDispatch(GMaxRHIShaderPlatform))
225   Возвращает true
228 Объявляет — static constexpr uint32 NumRecords = 4;
229 Объявляет — static constexpr uint32 OutputBufferStride = sizeof(uint32);
230 Объявляет — static constexpr uint32 OutputBufferSize = OutputBufferStride * NumRecords;
233 Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer( FRHIBufferCreateDesc::Create(TEXT("BundleCS_Output"), OutputBufferSize, OutputBufferStride, EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute));
238 Объявляет — FUnorderedAccessViewRHIRef OutputUAV = RHICmdList.CreateUnorderedAccessView(OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT));
244 Вызывает RHICmdList.ClearUAVUint(OutputUAV, FUintVector4(0))
248 Объявляет — static constexpr uint32 ArgStride = 3 * sizeof(uint32);
249 Объявляет — uint32 IndirectArgs[NumRecords * 3];
250 Цикл — for (uint32 i = 0; i < NumRecords; ++i)
252   Записывает в IndirectArgs[i * 3 + 0] значение 1
253   Записывает в IndirectArgs[i * 3 + 1] значение 1
254   Записывает в IndirectArgs[i * 3 + 2] значение 1
257 Объявляет — FBufferRHIRef ArgBuffer = UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("BundleCS_IndirectArgs"), EBufferUsageFlags::DrawIndirect | EBufferUsageFlags::UnorderedAccess, ERHIAccess::IndirectArgs, MakeConstArrayView(IndirectArgs));
265 Объявляет — FShaderBundleCreateInfo CreateInfo;
266 Записывает в CreateInfo.NumRecords значение NumRecords
267 Записывает в CreateInfo.ArgOffset значение 0
268 Записывает в CreateInfo.ArgStride значение ArgStride
269 Записывает в CreateInfo.Mode значение ERHIShaderBundleMode::CS
270 Объявляет — FShaderBundleRHIRef ShaderBundle = RHICreateShaderBundle(CreateInfo);
273 Объявляет — TShaderMapRef<FBundleTestCS> ComputeShader(GetGlobalShaderMap(GMaxRHIShaderPlatform));
276 Объявляет — FRHIBatchedShaderParametersAllocator& BundleAllocator = RHICmdList.GetScratchShaderParameters().Allocator;
277 Объявляет — TArray<FRHIShaderBundleComputeDispatch> Dispatches;
278 Вызывает Dispatches.SetNum(NumRecords)
280 Объявляет — TArray<FUniformBufferRHIRef> UniformBuffers;
281 Вызывает UniformBuffers.SetNum(NumRecords)
283 Цикл — for (uint32 i = 0; i < NumRecords; ++i)
285   Объявляет — FRHIShaderBundleComputeDispatch& Dispatch = Dispatches[i];
286   Записывает в Dispatch.RecordIndex значение i
287   Записывает в Dispatch.Shader значение ComputeShader.GetComputeShader()
288   Ветка препроцессора — #if !PLATFORM_USE_FALLBACK_PSO
290     Записывает в Dispatch.RHIPipeline значение RHICreateComputePipelineState(FComputePipelineStateInitializer(ComputeShader.GetComputeShader()))
293   Записывает в UniformBuffers[i] значение CreateBundleTest(i)
295   Объявляет — FRHIBatchedShaderParameters& Params = Dispatch.Parameters.Emplace(BundleAllocator);
296   Вызывает SetUAVParameter(Params, ComputeShader->OutBuffer, OutputUAV)
297   Вызывает SetUniformBufferParameter(Params, ComputeShader->BundleTest, UniformBuffers[i])
298   Вызывает Params.Finish()
301 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVCompute, ERHIAccess::UAVCompute, EResourceTransitionFlags::None))
303 Вызывает RHICmdList.DispatchComputeShaderBundle( ShaderBundle, ArgBuffer, TConstArrayView<FRHIShaderParameterResource>(), Dispatches, ERHIShaderBundleMethod::Native)
310 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc, EResourceTransitionFlags::None))
313 Объявляет — uint32 Expected[NumRecords];
314 Цикл — for (uint32 i = 0; i < NumRecords; ++i)
316   Записывает в Expected[i] значение i + 1
319 Объявляет — TConstArrayView<uint8> ExpectedView = MakeArrayView(reinterpret_cast<const uint8*>(Expected), sizeof(Expected));
320 Объявляет — bool bSucceeded = FRHIBufferTests::VerifyBufferContents(TEXT("Test_ComputeShaderBundle"), RHICmdList, OutputBuffer, ExpectedView);
322 Возвращает bSucceeded
```

<a id="sym-816414"></a>

## FRHIShaderBundleTests::Test_GraphicsShaderBundle_MSPS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 329 · function

```
bool FRHIShaderBundleTests::Test_GraphicsShaderBundle_MSPS(FRHICommandListImmediate & RHICmdList)
```

AST · строки 329–476

```
331 Если (!RHISupportsShaderBundleDispatch(GMaxRHIShaderPlatform) || !GRHIGlobals.SupportsMeshShadersTier0)
333   Возвращает true
336 Объявляет — static constexpr uint32 NumRecords = 4;
337 Объявляет — static constexpr uint32 OutputBufferStride = sizeof(uint32);
338 Объявляет — static constexpr uint32 OutputBufferSize = OutputBufferStride * NumRecords;
339 Объявляет — static constexpr int32 RTWidth = 4;
340 Объявляет — static constexpr int32 RTHeight = 4;
343 Объявляет — FTextureRHIRef RenderTarget = RHICmdList.CreateTexture( FRHITextureCreateDesc( FRHITextureDesc(ETextureDimension::Texture2D, ETextureCreateFlags::RenderTargetable, PF_B8G8R8A8, FClearValueBinding(), FIntPoint(RTWidth, RTHeight), 1, 1, 1, 1, 0), ERHIAccess::RTV, TEXT("BundleMSPS_RT")));
349 Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer( FRHIBufferCreateDesc::Create(TEXT("BundleMSPS_Output"), OutputBufferSize, OutputBufferStride, EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute));
354 Объявляет — FUnorderedAccessViewRHIRef OutputUAV = RHICmdList.CreateUnorderedAccessView(OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT));
359 Вызывает RHICmdList.ClearUAVUint(OutputUAV, FUintVector4(0))
362 Объявляет — static constexpr uint32 ArgStride = 3 * sizeof(uint32);
363 Объявляет — uint32 IndirectArgs[NumRecords * 3];
364 Цикл — for (uint32 i = 0; i < NumRecords; ++i)
366   Записывает в IndirectArgs[i * 3 + 0] значение 1
367   Записывает в IndirectArgs[i * 3 + 1] значение 1
368   Записывает в IndirectArgs[i * 3 + 2] значение 1
371 Объявляет — FBufferRHIRef ArgBuffer = UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("BundleMSPS_IndirectArgs"), EBufferUsageFlags::DrawIndirect | EBufferUsageFlags::UnorderedAccess, ERHIAccess::IndirectArgs, MakeConstArrayView(IndirectArgs));
379 Объявляет — FShaderBundleCreateInfo CreateInfo;
380 Записывает в CreateInfo.NumRecords значение NumRecords
381 Записывает в CreateInfo.ArgOffset значение 0
382 Записывает в CreateInfo.ArgStride значение ArgStride
383 Записывает в CreateInfo.Mode значение ERHIShaderBundleMode::MSPS
384 Объявляет — FShaderBundleRHIRef ShaderBundle = RHICreateShaderBundle(CreateInfo);
387 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIShaderPlatform);
388 Объявляет — TShaderMapRef<FBundleTestMS> MeshShader(ShaderMap);
389 Объявляет — TShaderMapRef<FBundleTestPS> PixelShader(ShaderMap);
392 Объявляет — FGraphicsPipelineStateInitializer PSOInit;
393 Вызывает PSOInit.BoundShaderState.SetMeshShader(MeshShader.GetMeshShader())
394 Записывает в PSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
395 Записывает в PSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
396 Записывает в PSOInit.BlendState значение TStaticBlendState<>::GetRHI()
397 Записывает в PSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
398 Записывает в PSOInit.PrimitiveType значение EPrimitiveType::PT_TriangleList
399 Записывает в PSOInit.RenderTargetsEnabled значение 1
400 Записывает в PSOInit.RenderTargetFormats[0] значение UE_PIXELFORMAT_TO_UINT8(PF_B8G8R8A8)
403 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVCompute, ERHIAccess::UAVGraphics, EResourceTransitionFlags::None))
408 Объявляет — FRHITexture* ColorRTs[1] = { RenderTarget.GetReference() };
409 Объявляет — FRHIRenderPassInfo RenderPassInfo(1, ColorRTs, ERenderTargetActions::DontLoad_DontStore);
410 Вызывает RHICmdList.BeginRenderPass(RenderPassInfo, TEXT("Test_GraphicsShaderBundle_MSPS"))
411 Вызывает RHICmdList.SetViewport(0, 0, 0, float(RTWidth), float(RTHeight), 1)
414 Объявляет — FRHIBatchedShaderParametersAllocator& BundleAllocator = RHICmdList.GetScratchShaderParameters().Allocator;
415 Объявляет — TArray<FRHIShaderBundleGraphicsDispatch> Dispatches;
416 Вызывает Dispatches.SetNum(NumRecords)
418 Объявляет — TArray<FUniformBufferRHIRef> UniformBuffers;
419 Вызывает UniformBuffers.SetNum(NumRecords)
421 Цикл — for (uint32 i = 0; i < NumRecords; ++i)
423   Объявляет — FRHIShaderBundleGraphicsDispatch& Dispatch = Dispatches[i];
424   Записывает в Dispatch.RecordIndex значение i
425   Записывает в Dispatch.PipelineInitializer значение PSOInit
426   Ветка препроцессора — #if !PLATFORM_USE_FALLBACK_PSO
427     Записывает в Dispatch.PipelineState значение GetGraphicsPipelineState(RHICmdList, PSOInit)
430   Записывает в UniformBuffers[i] значение CreateBundleTest(i)
433   Объявляет — FRHIBatchedShaderParameters& MSParams = Dispatch.Parameters_MSVS.Emplace(BundleAllocator);
434   Вызывает SetUniformBufferParameter(MSParams, MeshShader->BundleTest, UniformBuffers[i])
435   Вызывает MSParams.Finish()
438   Объявляет — FRHIBatchedShaderParameters& PSParams = Dispatch.Parameters_PS.Emplace(BundleAllocator);
439   Вызывает SetUAVParameter(PSParams, PixelShader->OutBuffer, OutputUAV)
440   Вызывает PSParams.Finish()
444 Объявляет — FRHIShaderBundleGraphicsState BundleState;
445 Записывает в BundleState.ViewRect значение FIntRect(0, 0, RTWidth, RTHeight)
446 Записывает в BundleState.DepthMin значение 0.0f
447 Записывает в BundleState.DepthMax значение 1.0f
448 Записывает в BundleState.StencilRef значение 0
450 Вызывает RHICmdList.BeginUAVOverlap()
452 Вызывает RHICmdList.DispatchGraphicsShaderBundle( ShaderBundle, ArgBuffer, BundleState, TConstArrayView<FRHIShaderParameterResource>(), Dispatches, ERHIShaderBundleMethod::Native)
460 Вызывает RHICmdList.EndUAVOverlap()
461 Вызывает RHICmdList.EndRenderPass()
464 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVGraphics, ERHIAccess::CopySrc, EResourceTransitionFlags::None))
466 Объявляет — uint32 Expected[NumRecords];
467 Цикл — for (uint32 i = 0; i < NumRecords; ++i)
469   Записывает в Expected[i] значение i + 1
472 Объявляет — TConstArrayView<uint8> ExpectedView = MakeArrayView(reinterpret_cast<const uint8*>(Expected), sizeof(Expected));
473 Объявляет — bool bSucceeded = FRHIBufferTests::VerifyBufferContents(TEXT("Test_GraphicsShaderBundle_MSPS"), RHICmdList, OutputBuffer, ExpectedView);
475 Возвращает bSucceeded
```

<a id="sym-816415"></a>

## FRHIShaderBundleTests::Test_GraphicsShaderBundle_VSPS

Plugins/Tests/RHITests/Source/RHITests/Private/RHIShaderBundleTests.cpp, строка 482 · function

```
bool FRHIShaderBundleTests::Test_GraphicsShaderBundle_VSPS(FRHICommandListImmediate & RHICmdList)
```

AST · строки 482–631

```
484 Если (!RHISupportsShaderBundleDispatch(GMaxRHIShaderPlatform))
486   Возвращает true
489 Объявляет — static constexpr uint32 NumRecords = 4;
490 Объявляет — static constexpr uint32 OutputBufferStride = sizeof(uint32);
491 Объявляет — static constexpr uint32 OutputBufferSize = OutputBufferStride * NumRecords;
492 Объявляет — static constexpr int32 RTWidth = 4;
493 Объявляет — static constexpr int32 RTHeight = 4;
496 Объявляет — FTextureRHIRef RenderTarget = RHICmdList.CreateTexture( FRHITextureCreateDesc( FRHITextureDesc(ETextureDimension::Texture2D, ETextureCreateFlags::RenderTargetable, PF_B8G8R8A8, FClearValueBinding(), FIntPoint(RTWidth, RTHeight), 1, 1, 1, 1, 0), ERHIAccess::RTV, TEXT("BundleVSPS_RT")));
502 Объявляет — FBufferRHIRef OutputBuffer = RHICmdList.CreateBuffer( FRHIBufferCreateDesc::Create(TEXT("BundleVSPS_Output"), OutputBufferSize, OutputBufferStride, EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::UAVCompute));
507 Объявляет — FUnorderedAccessViewRHIRef OutputUAV = RHICmdList.CreateUnorderedAccessView(OutputBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT));
512 Вызывает RHICmdList.ClearUAVUint(OutputUAV, FUintVector4(0))
516 Объявляет — static constexpr uint32 ArgStride = 4 * sizeof(uint32);
517 Объявляет — uint32 IndirectArgs[NumRecords * 4];
518 Цикл — for (uint32 i = 0; i < NumRecords; ++i)
520   Записывает в IndirectArgs[i * 4 + 0] значение 3
521   Записывает в IndirectArgs[i * 4 + 1] значение 1
522   Записывает в IndirectArgs[i * 4 + 2] значение 0
523   Записывает в IndirectArgs[i * 4 + 3] значение 0
526 Объявляет — FBufferRHIRef ArgBuffer = UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("BundleVSPS_IndirectArgs"), EBufferUsageFlags::DrawIndirect | EBufferUsageFlags::UnorderedAccess, ERHIAccess::IndirectArgs, MakeConstArrayView(IndirectArgs));
534 Объявляет — FShaderBundleCreateInfo CreateInfo;
535 Записывает в CreateInfo.NumRecords значение NumRecords
536 Записывает в CreateInfo.ArgOffset значение 0
537 Записывает в CreateInfo.ArgStride значение ArgStride
538 Записывает в CreateInfo.Mode значение ERHIShaderBundleMode::VSPS
539 Объявляет — FShaderBundleRHIRef ShaderBundle = RHICreateShaderBundle(CreateInfo);
542 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIShaderPlatform);
543 Объявляет — TShaderMapRef<FBundleTestVS> VertexShader(ShaderMap);
544 Объявляет — TShaderMapRef<FBundleTestVSPS_PS> PixelShader(ShaderMap);
547 Объявляет — FGraphicsPipelineStateInitializer PSOInit;
548 Записывает в PSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
549 Записывает в PSOInit.BoundShaderState.VertexDeclarationRHI значение GEmptyVertexDeclaration.VertexDeclarationRHI
550 Записывает в PSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
551 Записывает в PSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
552 Записывает в PSOInit.BlendState значение TStaticBlendState<>::GetRHI()
553 Записывает в PSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
554 Записывает в PSOInit.PrimitiveType значение EPrimitiveType::PT_TriangleList
555 Записывает в PSOInit.RenderTargetsEnabled значение 1
556 Записывает в PSOInit.RenderTargetFormats[0] значение UE_PIXELFORMAT_TO_UINT8(PF_B8G8R8A8)
559 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVCompute, ERHIAccess::UAVGraphics, EResourceTransitionFlags::None))
562 Объявляет — FRHITexture* ColorRTs[1] = { RenderTarget.GetReference() };
563 Объявляет — FRHIRenderPassInfo RenderPassInfo(1, ColorRTs, ERenderTargetActions::DontLoad_DontStore);
564 Вызывает RHICmdList.BeginRenderPass(RenderPassInfo, TEXT("Test_GraphicsShaderBundle_VSPS"))
565 Вызывает RHICmdList.SetViewport(0, 0, 0, float(RTWidth), float(RTHeight), 1)
568 Объявляет — FRHIBatchedShaderParametersAllocator& BundleAllocator = RHICmdList.GetScratchShaderParameters().Allocator;
569 Объявляет — TArray<FRHIShaderBundleGraphicsDispatch> Dispatches;
570 Вызывает Dispatches.SetNum(NumRecords)
572 Объявляет — TArray<FUniformBufferRHIRef> UniformBuffers;
573 Вызывает UniformBuffers.SetNum(NumRecords)
575 Цикл — for (uint32 i = 0; i < NumRecords; ++i)
577   Объявляет — FRHIShaderBundleGraphicsDispatch& Dispatch = Dispatches[i];
578   Записывает в Dispatch.RecordIndex значение i
579   Записывает в Dispatch.PipelineInitializer значение PSOInit
580   Ветка препроцессора — #if !PLATFORM_USE_FALLBACK_PSO
581     Записывает в Dispatch.PipelineState значение GetGraphicsPipelineState(RHICmdList, PSOInit)
584   Записывает в UniformBuffers[i] значение CreateBundleTest(i)
589   Вызывает Dispatch.Parameters_MSVS.Emplace(BundleAllocator).Finish()
592   Объявляет — FRHIBatchedShaderParameters& PSParams = Dispatch.Parameters_PS.Emplace(BundleAllocator);
593   Вызывает SetUAVParameter(PSParams, PixelShader->OutBuffer, OutputUAV)
594   Вызывает SetUniformBufferParameter(PSParams, PixelShader->BundleTest, UniformBuffers[i])
595   Вызывает PSParams.Finish()
599 Объявляет — FRHIShaderBundleGraphicsState BundleState;
600 Записывает в BundleState.ViewRect значение FIntRect(0, 0, RTWidth, RTHeight)
601 Записывает в BundleState.DepthMin значение 0.0f
602 Записывает в BundleState.DepthMax значение 1.0f
603 Записывает в BundleState.StencilRef значение 0
605 Вызывает RHICmdList.BeginUAVOverlap()
607 Вызывает RHICmdList.DispatchGraphicsShaderBundle( ShaderBundle, ArgBuffer, BundleState, TConstArrayView<FRHIShaderParameterResource>(), Dispatches, ERHIShaderBundleMethod::Native)
615 Вызывает RHICmdList.EndUAVOverlap()
616 Вызывает RHICmdList.EndRenderPass()
619 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputUAV, ERHIAccess::UAVGraphics, ERHIAccess::CopySrc, EResourceTransitionFlags::None))
621 Объявляет — uint32 Expected[NumRecords];
622 Цикл — for (uint32 i = 0; i < NumRecords; ++i)
624   Записывает в Expected[i] значение i + 1
627 Объявляет — TConstArrayView<uint8> ExpectedView = MakeArrayView(reinterpret_cast<const uint8*>(Expected), sizeof(Expected));
628 Объявляет — bool bSucceeded = FRHIBufferTests::VerifyBufferContents(TEXT("Test_GraphicsShaderBundle_VSPS"), RHICmdList, OutputBuffer, ExpectedView);
630 Возвращает bSucceeded
```

<a id="sym-816416"></a>

## END_DEFINE_SPEC

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 19 · function

```
FAutomationRHITest,"Rendering.RHI",EAutomationTestFlags::EngineFilter|EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::NonNullRHI END_DEFINE_SPEC(FAutomationRHITest)
```

Границы Ctags · строки 19–270

```
22 Вызывает Describe("Test RHI Clear", [this]() { It("RHI Clear UINT VertexBuffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVUint_VertexBuffer); TestEqual("Clear UINT VertexBuffer failed", bResult, 1); }); It("RHI Clear Float VertexBuffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVFloat_VertexBuffer); TestEqual("Clear Float VertexBuffer failed", bResult, 1); }); It("RHI Clear UINT StructuredBuffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVUint_StructuredBuffer); TestEqual("Clear UINT StructuredBuffer failed", bResult, 1); }); It("RHI Clear Float StructuredBuffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVFloat_StructuredBuffer); TestEqual("Clear Float StructuredBuffer failed", bResult, 1); }); It("RHI Clear Texture2D", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHIClearUAV_Texture2D); TestEqual("Clear Texture2D failed", bResult, 1); }); It("RHI Clear Texture3D", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHIClearUAV_Texture3D); TestEqual("Clear Texture3D failed", bResult, 1); }); It("RHI Clear Render Targets", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIClearTextureTests::Test_ClearTexture); TestEqual("Clear Render Targets failed", bResult, 1); }); })
67 Вызывает Describe("Test RHI Pixel Format", [this]() { It("RHI Target Formats", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHIFormats); TestEqual("RHI Target Formats failed", bResult, 1); }); })
76 Вызывает Describe("Test RHI Resource Update", [this]() { It("RHI Update Texture2D", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_UpdateTexture); TestEqual("RHI Update Texture failed", bResult, 1); }); It("RHI Multiple Lock Texture2D", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_MultipleLockTexture2D); TestEqual("RHI Multiple Lock Texture2D failed", bResult, 1); }); })
91 Вызывает Describe("Test RHI Copy", [this] { It("RHICopyTexture", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHICopyTexture); TestEqual("RHICopyTexture", bResult, 1); }); })
100 Вызывает Describe("Test RHI Readback", [this] { It("Buffer Readback", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReadbackTests::Test_BufferReadback); TestEqual("BufferReadback", bResult, 1); }); It("Texture Readback", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReadbackTests::Test_TextureReadback); TestEqual("TextureReadback", bResult, 1); }); })
115 Вызывает Describe("Test RHI Create Buffer", [this] { It("RHICreateBuffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHICreateBuffer); TestEqual("Test_RHICreateBuffer", bResult, 1); }); })
124 Вызывает Describe("Test RHI Create Buffer Parallel", [this] { It("RHICreateBuffer_Parallel", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHICreateBuffer_Parallel); TestEqual("RHICreateBuffer_Parallel", bResult, 1); }); })
133 Вызывает Describe("Test RHI Draw", [this]() { It("RHI DrawBaseVertexAndInstanceDirect", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIDrawTests::Test_DrawBaseVertexAndInstanceDirect); TestEqual("RHI DrawBaseVertexAndInstanceDirect", bResult, 1); }); It("RHI DrawBaseVertexAndInstanceIndirect", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIDrawTests::Test_DrawBaseVertexAndInstanceIndirect); TestEqual("RHI DrawBaseVertexAndInstanceIndirect", bResult, 1); }); It("RHI MultiDrawIndirect", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIDrawTests::Test_MultiDrawIndirect); TestEqual("RHI MultiDrawIndirect", bResult, 1); }); })
152 Вызывает Describe("Test RHI Reserved Resource", [this]() { It("Create Reserved Volume Texture", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateVolumeTexture); TestEqual("Create Reserved Volume Texture failed", bResult, 1); }); It("Create Reserved Texture", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateTexture); TestEqual("Create Reserved Texture failed", bResult, 1); }); It("Create Reserved Texture With Mips", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateTextureWithMips); TestEqual("Create Reserved Texture With Mips failed", bResult, 1); }); It("Create Reserved Buffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateBuffer); TestEqual("Create Reserved Buffer failed", bResult, 1); }); It("Commit Reserved Buffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CommitBuffer); TestEqual("Commit Reserved Buffer failed", bResult, 1); }); It("Decommit Reserved Buffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_DecommitBuffer); TestEqual("Decommit Reserved Buffer failed", bResult, 1); }); })
192 Вызывает Describe("Test RHI Graphics UAV Binding", [this]() { It("Pixel shader UAV", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIGraphicsUAVTests::Test_GraphicsUAV_PixelShader); TestEqual("Pixel shader UAV failed", bResult, 1); }); It("Vertex shader UAV", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIGraphicsUAVTests::Test_GraphicsUAV_VertexShader); TestEqual("Vertex shader UAV failed", bResult, 1); }); })
207 Вызывает Describe("Test RHI Allocators", [this]() { It("LockBuffer 16 Byte Alignment", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIAllocatorTests::Test_LockBuffer16ByteAlignment); TestEqual("LockBuffer 16 Byte Alignment Failed", bResult, 1); }); })
216 Вызывает Describe("Test RHI Bindless", [this]() { It("RHI Resource Collection", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_ResourceCollection); TestEqual("Resource Collection failed", bResult, 1); }); It("RHI Descriptor Range SRV", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_SRV); TestEqual("Descriptor Range SRV failed", bResult, 1); }); It("RHI Descriptor Range Update With Offset", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_UpdateWithOffset); TestEqual("Descriptor Range Update With Offset failed", bResult, 1); }); It("RHI Descriptor Range UAV", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_UAV); TestEqual("Descriptor Range UAV failed", bResult, 1); }); It("RHI Descriptor Range SRV And UAV", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_SRV_And_UAV); TestEqual("Descriptor Range SRV And UAV failed", bResult, 1); }); It("RHI Descriptor Range Mixed Resource Types", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_MixedResourceTypes); TestEqual("Descriptor Range Mixed Resource Types failed", bResult, 1); }); It("RHI Bindless Accessible Uniform Buffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_BindlessAccessibleUniformBuffer); TestEqual("Bindless Accessible Uniform Buffer failed", bResult, 1); }); })
256 Вызывает Describe("Root Constants", [this] { It("RHI Graphics Shader Root Constants", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIRootConstantsTests::Test_GraphicsShaderRootConstants); TestEqual("Graphics Shader Root Constants failed", bResult, 1); }); It("RHI Compute Shader Root Constants", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIRootConstantsTests::Test_ComputeShaderRootConstants); TestEqual("Compute Shader Root Constants failed", bResult, 1); }); })
```

<a id="sym-816417"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0102

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 23 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0102()
```

Лямбда AST · строки 23–65

```
22 Захват лямбды — [this]
24 Вызывает It("RHI Clear UINT VertexBuffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVUint_VertexBuffer); TestEqual("Clear UINT VertexBuffer failed", bResult, 1); })
30 Вызывает It("RHI Clear Float VertexBuffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVFloat_VertexBuffer); TestEqual("Clear Float VertexBuffer failed", bResult, 1); })
36 Вызывает It("RHI Clear UINT StructuredBuffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVUint_StructuredBuffer); TestEqual("Clear UINT StructuredBuffer failed", bResult, 1); })
42 Вызывает It("RHI Clear Float StructuredBuffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVFloat_StructuredBuffer); TestEqual("Clear Float StructuredBuffer failed", bResult, 1); })
48 Вызывает It("RHI Clear Texture2D", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHIClearUAV_Texture2D); TestEqual("Clear Texture2D failed", bResult, 1); })
54 Вызывает It("RHI Clear Texture3D", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHIClearUAV_Texture3D); TestEqual("Clear Texture3D failed", bResult, 1); })
60 Вызывает It("RHI Clear Render Targets", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIClearTextureTests::Test_ClearTexture); TestEqual("Clear Render Targets failed", bResult, 1); })
```

<a id="sym-816418"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0202

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 25 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0202()
```

Лямбда AST · строки 25–28

```
24 Захват лямбды — [this]
26 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVUint_VertexBuffer);
27 Вызывает TestEqual("Clear UINT VertexBuffer failed", bResult, 1)
```

<a id="sym-816419"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0302

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 31 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0302()
```

Лямбда AST · строки 31–34

```
30 Захват лямбды — [this]
32 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVFloat_VertexBuffer);
33 Вызывает TestEqual("Clear Float VertexBuffer failed", bResult, 1)
```

<a id="sym-816420"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0402

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 37 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0402()
```

Лямбда AST · строки 37–40

```
36 Захват лямбды — [this]
38 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVUint_StructuredBuffer);
39 Вызывает TestEqual("Clear UINT StructuredBuffer failed", bResult, 1)
```

<a id="sym-816421"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0502

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 43 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0502()
```

Лямбда AST · строки 43–46

```
42 Захват лямбды — [this]
44 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHIClearUAVFloat_StructuredBuffer);
45 Вызывает TestEqual("Clear Float StructuredBuffer failed", bResult, 1)
```

<a id="sym-816422"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0602

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 49 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0602()
```

Лямбда AST · строки 49–52

```
48 Захват лямбды — [this]
50 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHIClearUAV_Texture2D);
51 Вызывает TestEqual("Clear Texture2D failed", bResult, 1)
```

<a id="sym-816423"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0702

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 55 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0702()
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — [this]
56 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHIClearUAV_Texture3D);
57 Вызывает TestEqual("Clear Texture3D failed", bResult, 1)
```

<a id="sym-816424"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0802

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 61 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0102::__anone0ccfa4c0802()
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [this]
62 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIClearTextureTests::Test_ClearTexture);
63 Вызывает TestEqual("Clear Render Targets failed", bResult, 1)
```

<a id="sym-816425"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0902

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 68 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0902()
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [this]
69 Вызывает It("RHI Target Formats", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHIFormats); TestEqual("RHI Target Formats failed", bResult, 1); })
```

<a id="sym-816426"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0902::__anone0ccfa4c0a02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 70 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0902::__anone0ccfa4c0a02()
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [this]
71 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHIFormats);
72 Вызывает TestEqual("RHI Target Formats failed", bResult, 1)
```

<a id="sym-816427"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0b02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 77 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0b02()
```

Лямбда AST · строки 77–89

```
76 Захват лямбды — [this]
78 Вызывает It("RHI Update Texture2D", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_UpdateTexture); TestEqual("RHI Update Texture failed", bResult, 1); })
84 Вызывает It("RHI Multiple Lock Texture2D", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_MultipleLockTexture2D); TestEqual("RHI Multiple Lock Texture2D failed", bResult, 1); })
```

<a id="sym-816428"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0b02::__anone0ccfa4c0c02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 79 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0b02::__anone0ccfa4c0c02()
```

Лямбда AST · строки 79–82

```
78 Захват лямбды — [this]
80 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_UpdateTexture);
81 Вызывает TestEqual("RHI Update Texture failed", bResult, 1)
```

<a id="sym-816429"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0b02::__anone0ccfa4c0d02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 85 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0b02::__anone0ccfa4c0d02()
```

Лямбда AST · строки 85–88

```
84 Захват лямбды — [this]
86 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_MultipleLockTexture2D);
87 Вызывает TestEqual("RHI Multiple Lock Texture2D failed", bResult, 1)
```

<a id="sym-816430"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0e02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0e02
```

Лямбда AST · строки 92–98

```
91 Захват лямбды — [this]
93 Вызывает It("RHICopyTexture", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHICopyTexture); TestEqual("RHICopyTexture", bResult, 1); })
```

<a id="sym-816431"></a>

## END_DEFINE_SPEC::__anone0ccfa4c0e02::__anone0ccfa4c0f02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 94 · function

```
END_DEFINE_SPEC::__anone0ccfa4c0e02::__anone0ccfa4c0f02()
```

Лямбда AST · строки 94–97

```
93 Захват лямбды — [this]
95 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHITextureTests::Test_RHICopyTexture);
96 Вызывает TestEqual("RHICopyTexture", bResult, 1)
```

<a id="sym-816432"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1002

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 101 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1002
```

Лямбда AST · строки 101–113

```
100 Захват лямбды — [this]
102 Вызывает It("Buffer Readback", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReadbackTests::Test_BufferReadback); TestEqual("BufferReadback", bResult, 1); })
108 Вызывает It("Texture Readback", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReadbackTests::Test_TextureReadback); TestEqual("TextureReadback", bResult, 1); })
```

<a id="sym-816433"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1002::__anone0ccfa4c1102

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 103 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1002::__anone0ccfa4c1102()
```

Лямбда AST · строки 103–106

```
102 Захват лямбды — [this]
104 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIReadbackTests::Test_BufferReadback);
105 Вызывает TestEqual("BufferReadback", bResult, 1)
```

<a id="sym-816434"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1002::__anone0ccfa4c1202

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 109 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1002::__anone0ccfa4c1202()
```

Лямбда AST · строки 109–112

```
108 Захват лямбды — [this]
110 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIReadbackTests::Test_TextureReadback);
111 Вызывает TestEqual("TextureReadback", bResult, 1)
```

<a id="sym-816435"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1302

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 116 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1302
```

Лямбда AST · строки 116–122

```
115 Захват лямбды — [this]
117 Вызывает It("RHICreateBuffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHICreateBuffer); TestEqual("Test_RHICreateBuffer", bResult, 1); })
```

<a id="sym-816436"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1302::__anone0ccfa4c1402

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 118 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1302::__anone0ccfa4c1402()
```

Лямбда AST · строки 118–121

```
117 Захват лямбды — [this]
119 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHICreateBuffer);
120 Вызывает TestEqual("Test_RHICreateBuffer", bResult, 1)
```

<a id="sym-816437"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1502

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 125 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1502
```

Лямбда AST · строки 125–131

```
124 Захват лямбды — [this]
126 Вызывает It("RHICreateBuffer_Parallel", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHICreateBuffer_Parallel); TestEqual("RHICreateBuffer_Parallel", bResult, 1); })
```

<a id="sym-816438"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1502::__anone0ccfa4c1602

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 127 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1502::__anone0ccfa4c1602()
```

Лямбда AST · строки 127–130

```
126 Захват лямбды — [this]
128 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIBufferTests::Test_RHICreateBuffer_Parallel);
129 Вызывает TestEqual("RHICreateBuffer_Parallel", bResult, 1)
```

<a id="sym-816439"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1702

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 134 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1702()
```

Лямбда AST · строки 134–150

```
133 Захват лямбды — [this]
135 Вызывает It("RHI DrawBaseVertexAndInstanceDirect", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIDrawTests::Test_DrawBaseVertexAndInstanceDirect); TestEqual("RHI DrawBaseVertexAndInstanceDirect", bResult, 1); })
140 Вызывает It("RHI DrawBaseVertexAndInstanceIndirect", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIDrawTests::Test_DrawBaseVertexAndInstanceIndirect); TestEqual("RHI DrawBaseVertexAndInstanceIndirect", bResult, 1); })
145 Вызывает It("RHI MultiDrawIndirect", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIDrawTests::Test_MultiDrawIndirect); TestEqual("RHI MultiDrawIndirect", bResult, 1); })
```

<a id="sym-816440"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1702::__anone0ccfa4c1802

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 136 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1702::__anone0ccfa4c1802()
```

Лямбда AST · строки 136–139

```
135 Захват лямбды — [this]
137 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIDrawTests::Test_DrawBaseVertexAndInstanceDirect);
138 Вызывает TestEqual("RHI DrawBaseVertexAndInstanceDirect", bResult, 1)
```

<a id="sym-816441"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1702::__anone0ccfa4c1902

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 141 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1702::__anone0ccfa4c1902()
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — [this]
142 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIDrawTests::Test_DrawBaseVertexAndInstanceIndirect);
143 Вызывает TestEqual("RHI DrawBaseVertexAndInstanceIndirect", bResult, 1)
```

<a id="sym-816442"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1702::__anone0ccfa4c1a02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 146 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1702::__anone0ccfa4c1a02()
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — [this]
147 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIDrawTests::Test_MultiDrawIndirect);
148 Вызывает TestEqual("RHI MultiDrawIndirect", bResult, 1)
```

<a id="sym-816443"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1b02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 153 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1b02()
```

Лямбда AST · строки 153–189

```
152 Захват лямбды — [this]
154 Вызывает It("Create Reserved Volume Texture", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateVolumeTexture); TestEqual("Create Reserved Volume Texture failed", bResult, 1); })
160 Вызывает It("Create Reserved Texture", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateTexture); TestEqual("Create Reserved Texture failed", bResult, 1); })
166 Вызывает It("Create Reserved Texture With Mips", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateTextureWithMips); TestEqual("Create Reserved Texture With Mips failed", bResult, 1); })
172 Вызывает It("Create Reserved Buffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateBuffer); TestEqual("Create Reserved Buffer failed", bResult, 1); })
178 Вызывает It("Commit Reserved Buffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CommitBuffer); TestEqual("Commit Reserved Buffer failed", bResult, 1); })
184 Вызывает It("Decommit Reserved Buffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_DecommitBuffer); TestEqual("Decommit Reserved Buffer failed", bResult, 1); })
```

<a id="sym-816444"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c1c02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 155 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c1c02()
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — [this]
156 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateVolumeTexture);
157 Вызывает TestEqual("Create Reserved Volume Texture failed", bResult, 1)
```

<a id="sym-816445"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c1d02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 161 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c1d02()
```

Лямбда AST · строки 161–164

```
160 Захват лямбды — [this]
162 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateTexture);
163 Вызывает TestEqual("Create Reserved Texture failed", bResult, 1)
```

<a id="sym-816446"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c1e02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 167 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c1e02()
```

Лямбда AST · строки 167–170

```
166 Захват лямбды — [this]
168 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateTextureWithMips);
169 Вызывает TestEqual("Create Reserved Texture With Mips failed", bResult, 1)
```

<a id="sym-816447"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c1f02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 173 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c1f02()
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [this]
174 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CreateBuffer);
175 Вызывает TestEqual("Create Reserved Buffer failed", bResult, 1)
```

<a id="sym-816448"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c2002

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 179 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c2002()
```

Лямбда AST · строки 179–182

```
178 Захват лямбды — [this]
180 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_CommitBuffer);
181 Вызывает TestEqual("Commit Reserved Buffer failed", bResult, 1)
```

<a id="sym-816449"></a>

## END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c2102

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 185 · function

```
END_DEFINE_SPEC::__anone0ccfa4c1b02::__anone0ccfa4c2102()
```

Лямбда AST · строки 185–188

```
184 Захват лямбды — [this]
186 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIReservedResourceTests::Test_ReservedResource_DecommitBuffer);
187 Вызывает TestEqual("Decommit Reserved Buffer failed", bResult, 1)
```

<a id="sym-816450"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2202

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 193 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2202()
```

Лямбда AST · строки 193–205

```
192 Захват лямбды — [this]
194 Вызывает It("Pixel shader UAV", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIGraphicsUAVTests::Test_GraphicsUAV_PixelShader); TestEqual("Pixel shader UAV failed", bResult, 1); })
200 Вызывает It("Vertex shader UAV", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIGraphicsUAVTests::Test_GraphicsUAV_VertexShader); TestEqual("Vertex shader UAV failed", bResult, 1); })
```

<a id="sym-816451"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2202::__anone0ccfa4c2302

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 195 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2202::__anone0ccfa4c2302()
```

Лямбда AST · строки 195–198

```
194 Захват лямбды — [this]
196 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIGraphicsUAVTests::Test_GraphicsUAV_PixelShader);
197 Вызывает TestEqual("Pixel shader UAV failed", bResult, 1)
```

<a id="sym-816452"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2202::__anone0ccfa4c2402

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 201 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2202::__anone0ccfa4c2402()
```

Лямбда AST · строки 201–204

```
200 Захват лямбды — [this]
202 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIGraphicsUAVTests::Test_GraphicsUAV_VertexShader);
203 Вызывает TestEqual("Vertex shader UAV failed", bResult, 1)
```

<a id="sym-816453"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2502

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 208 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2502()
```

Лямбда AST · строки 208–214

```
207 Захват лямбды — [this]
209 Вызывает It("LockBuffer 16 Byte Alignment", [this]() { bool bResult = RunOnRenderThreadSynchronous(FRHIAllocatorTests::Test_LockBuffer16ByteAlignment); TestEqual("LockBuffer 16 Byte Alignment Failed", bResult, 1); })
```

<a id="sym-816454"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2502::__anone0ccfa4c2602

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 210 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2502::__anone0ccfa4c2602()
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — [this]
211 Объявляет — bool bResult = RunOnRenderThreadSynchronous(FRHIAllocatorTests::Test_LockBuffer16ByteAlignment);
212 Вызывает TestEqual("LockBuffer 16 Byte Alignment Failed", bResult, 1)
```

<a id="sym-816455"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2702

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 217 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2702()
```

Лямбда AST · строки 217–254

```
216 Захват лямбды — [this]
218 Вызывает It("RHI Resource Collection", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_ResourceCollection); TestEqual("Resource Collection failed", bResult, 1); })
223 Вызывает It("RHI Descriptor Range SRV", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_SRV); TestEqual("Descriptor Range SRV failed", bResult, 1); })
228 Вызывает It("RHI Descriptor Range Update With Offset", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_UpdateWithOffset); TestEqual("Descriptor Range Update With Offset failed", bResult, 1); })
233 Вызывает It("RHI Descriptor Range UAV", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_UAV); TestEqual("Descriptor Range UAV failed", bResult, 1); })
238 Вызывает It("RHI Descriptor Range SRV And UAV", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_SRV_And_UAV); TestEqual("Descriptor Range SRV And UAV failed", bResult, 1); })
243 Вызывает It("RHI Descriptor Range Mixed Resource Types", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_MixedResourceTypes); TestEqual("Descriptor Range Mixed Resource Types failed", bResult, 1); })
248 Вызывает It("RHI Bindless Accessible Uniform Buffer", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_BindlessAccessibleUniformBuffer); TestEqual("Bindless Accessible Uniform Buffer failed", bResult, 1); })
```

<a id="sym-816456"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2802

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 219 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2802()
```

Лямбда AST · строки 219–222

```
218 Захват лямбды — [this]
220 Объявляет — bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_ResourceCollection);
221 Вызывает TestEqual("Resource Collection failed", bResult, 1)
```

<a id="sym-816457"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2902

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 224 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2902()
```

Лямбда AST · строки 224–227

```
223 Захват лямбды — [this]
225 Объявляет — bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_SRV);
226 Вызывает TestEqual("Descriptor Range SRV failed", bResult, 1)
```

<a id="sym-816458"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2a02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 229 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2a02()
```

Лямбда AST · строки 229–232

```
228 Захват лямбды — [this]
230 Объявляет — bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_UpdateWithOffset);
231 Вызывает TestEqual("Descriptor Range Update With Offset failed", bResult, 1)
```

<a id="sym-816459"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2b02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 234 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2b02()
```

Лямбда AST · строки 234–237

```
233 Захват лямбды — [this]
235 Объявляет — bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_UAV);
236 Вызывает TestEqual("Descriptor Range UAV failed", bResult, 1)
```

<a id="sym-816460"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2c02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 239 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2c02()
```

Лямбда AST · строки 239–242

```
238 Захват лямбды — [this]
240 Объявляет — bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_SRV_And_UAV);
241 Вызывает TestEqual("Descriptor Range SRV And UAV failed", bResult, 1)
```

<a id="sym-816461"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2d02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 244 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2d02()
```

Лямбда AST · строки 244–247

```
243 Захват лямбды — [this]
245 Объявляет — bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_DescriptorRange_MixedResourceTypes);
246 Вызывает TestEqual("Descriptor Range Mixed Resource Types failed", bResult, 1)
```

<a id="sym-816462"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2e02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 249 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2702::__anone0ccfa4c2e02()
```

Лямбда AST · строки 249–252

```
248 Захват лямбды — [this]
250 Объявляет — bool bResult = RunOnRenderThreadSynchronous(RHIBindlessTests::Test_BindlessAccessibleUniformBuffer);
251 Вызывает TestEqual("Bindless Accessible Uniform Buffer failed", bResult, 1)
```

<a id="sym-816463"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2f02

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 257 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2f02
```

Лямбда AST · строки 257–269

```
256 Захват лямбды — [this]
258 Вызывает It("RHI Graphics Shader Root Constants", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIRootConstantsTests::Test_GraphicsShaderRootConstants); TestEqual("Graphics Shader Root Constants failed", bResult, 1); })
264 Вызывает It("RHI Compute Shader Root Constants", [this]() { bool bResult = RunOnRenderThreadSynchronous(RHIRootConstantsTests::Test_ComputeShaderRootConstants); TestEqual("Compute Shader Root Constants failed", bResult, 1); })
```

<a id="sym-816464"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2f02::__anone0ccfa4c3002

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 259 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2f02::__anone0ccfa4c3002()
```

Лямбда AST · строки 259–262

```
258 Захват лямбды — [this]
260 Объявляет — bool bResult = RunOnRenderThreadSynchronous(RHIRootConstantsTests::Test_GraphicsShaderRootConstants);
261 Вызывает TestEqual("Graphics Shader Root Constants failed", bResult, 1)
```

<a id="sym-816465"></a>

## END_DEFINE_SPEC::__anone0ccfa4c2f02::__anone0ccfa4c3102

Plugins/Tests/RHITests/Source/RHITests/Private/RHITests.spec.cpp, строка 265 · function

```
END_DEFINE_SPEC::__anone0ccfa4c2f02::__anone0ccfa4c3102()
```

Лямбда AST · строки 265–268

```
264 Захват лямбды — [this]
266 Объявляет — bool bResult = RunOnRenderThreadSynchronous(RHIRootConstantsTests::Test_ComputeShaderRootConstants);
267 Вызывает TestEqual("Compute Shader Root Constants failed", bResult, 1)
```

<a id="sym-816466"></a>

## DEFINE_LOG_CATEGORY

Plugins/Tests/RHITests/Source/RHITests/Private/RHITestsCommon.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogRHIUnitTestCommandlet)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-816467"></a>

## IsZeroMem

Plugins/Tests/RHITests/Source/RHITests/Private/RHITestsCommon.cpp, строка 7 · function

```
bool IsZeroMem(const void * Ptr,uint32 Size)
```

AST · строки 7–18

```
9 Объявляет — uint8* Start = (uint8*)Ptr;
10 Объявляет — uint8* End = Start + Size;
11 Цикл с условием — while (Start < End)
13   Если ((*Start++) != 0)
14     Возвращает false
17 Возвращает true
```

<a id="sym-816468"></a>

## RunOnRenderThreadSynchronous

Plugins/Tests/RHITests/Source/RHITests/Private/RHITestsCommon.cpp, строка 20 · function

```
bool RunOnRenderThreadSynchronous(TFunctionRef<bool (FRHICommandListImmediate &)> TestFunc)
```

AST · строки 20–34

```
22 Объявляет — bool bResult = false;
25 Вызывает ENQUEUE_RENDER_COMMAND(RunRHIUnitTestsCommand)([&bResult, TestFunc](FRHICommandListImmediate& RHICmdList) { bResult = TestFunc(RHICmdList); })
31 Вызывает FlushRenderingCommands()
33 Возвращает bResult
```

<a id="sym-816469"></a>

## RunOnRenderThreadSynchronous::__anon40cb8fbc0102

Plugins/Tests/RHITests/Source/RHITests/Private/RHITestsCommon.cpp, строка 26 · function

```
RunOnRenderThreadSynchronous::__anon40cb8fbc0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [&bResult, TestFunc]
27 Записывает в bResult значение TestFunc(RHICmdList)
```

<a id="sym-816470"></a>

## ShouldRunRHITest

Plugins/Tests/RHITests/Source/RHITests/Private/RHITestsModule.cpp, строка 24 · function

```
bool ShouldRunRHITest(const TCHAR * Name)
```

AST · строки 24–27

```
26 Возвращает GRHITestFilter.IsEmpty() || FCString::Stristr(Name, *GRHITestFilter)
```

<a id="sym-816471"></a>

## RunTests_RenderThread

Plugins/Tests/RHITests/Source/RHITests/Private/RHITestsModule.cpp, строка 29 · function

```
bool RunTests_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 29–157

```
31 Объявляет — bool bResult = true;
38 Вызывает RUN_TEST(FRHIReservedResourceTests::Test_ReservedResource_CommitBuffer(RHICmdList))
39 Вызывает RUN_TEST(FRHIReservedResourceTests::Test_ReservedResource_DecommitBuffer(RHICmdList))
40 Вызывает RUN_TEST(FRHIReservedResourceTests::Test_ReservedResource_CreateBuffer(RHICmdList))
41 Вызывает RUN_TEST(FRHIReservedResourceTests::Test_ReservedResource_CreateTexture(RHICmdList))
42 Вызывает RUN_TEST(FRHIReservedResourceTests::Test_ReservedResource_CreateTextureWithMips(RHICmdList))
43 Вызывает RUN_TEST(FRHIReservedResourceTests::Test_ReservedResource_CreateVolumeTexture(RHICmdList))
50 Вызывает RUN_TEST(FRHIDrawTests::Test_DrawBaseVertexAndInstanceDirect(RHICmdList))
51 Вызывает RUN_TEST(FRHIDrawTests::Test_DrawBaseVertexAndInstanceIndirect(RHICmdList))
52 Вызывает RUN_TEST(FRHIDrawTests::Test_MultiDrawIndirect(RHICmdList))
59 Вызывает RUN_TEST(FRHITextureTests::Test_RHIFormats(RHICmdList))
67 Вызывает RUN_TEST(FRHIBufferTests::Test_RHIClearUAVUint_VertexBuffer(RHICmdList))
68 Вызывает RUN_TEST(FRHIBufferTests::Test_RHIClearUAVFloat_VertexBuffer(RHICmdList))
70 Вызывает RUN_TEST(FRHIBufferTests::Test_RHIClearUAVUint_StructuredBuffer(RHICmdList))
71 Вызывает RUN_TEST(FRHIBufferTests::Test_RHIClearUAVFloat_StructuredBuffer(RHICmdList))
74 Вызывает RUN_TEST(FRHITextureTests::Test_RHIClearUAV_Texture2D(RHICmdList))
75 Вызывает RUN_TEST(FRHITextureTests::Test_RHIClearUAV_Texture3D(RHICmdList))
82 Вызывает RUN_TEST(FRHITextureTests::Test_RHICopyTexture(RHICmdList))
83 Вызывает RUN_TEST(FRHITextureTests::Test_UpdateTexture(RHICmdList))
84 Вызывает RUN_TEST(FRHITextureTests::Test_MultipleLockTexture2D(RHICmdList))
91 Вызывает RUN_TEST(FRHIReadbackTests::Test_BufferReadback(RHICmdList))
92 Вызывает RUN_TEST(FRHIReadbackTests::Test_TextureReadback(RHICmdList))
99 Вызывает RUN_TEST(FRHIBufferTests::Test_RHICreateBuffer(RHICmdList))
100 Вызывает RUN_TEST(FRHIBufferTests::Test_RHICreateBuffer_Parallel(RHICmdList))
107 Вызывает RUN_TEST(FRHIClearTextureTests::Test_ClearTexture(RHICmdList))
114 Вызывает RUN_TEST(FRHIGraphicsUAVTests::Test_GraphicsUAV_PixelShader(RHICmdList))
115 Вызывает RUN_TEST(FRHIGraphicsUAVTests::Test_GraphicsUAV_VertexShader(RHICmdList))
122 Вызывает RUN_TEST(FRHIAllocatorTests::Test_LockBuffer16ByteAlignment(RHICmdList))
129 Вызывает RUN_TEST(RHIBindlessTests::Test_ResourceCollection(RHICmdList))
130 Вызывает RUN_TEST(RHIBindlessTests::Test_DescriptorRange_SRV(RHICmdList))
131 Вызывает RUN_TEST(RHIBindlessTests::Test_DescriptorRange_UpdateWithOffset(RHICmdList))
132 Вызывает RUN_TEST(RHIBindlessTests::Test_DescriptorRange_UAV(RHICmdList))
133 Вызывает RUN_TEST(RHIBindlessTests::Test_DescriptorRange_SRV_And_UAV(RHICmdList))
134 Вызывает RUN_TEST(RHIBindlessTests::Test_DescriptorRange_MixedResourceTypes(RHICmdList))
135 Вызывает RUN_TEST(RHIBindlessTests::Test_BindlessAccessibleUniformBuffer(RHICmdList))
142 Вызывает RUN_TEST(RHIRootConstantsTests::Test_GraphicsShaderRootConstants(RHICmdList))
143 Вызывает RUN_TEST(RHIRootConstantsTests::Test_ComputeShaderRootConstants(RHICmdList))
150 Вызывает RUN_TEST(FRHIShaderBundleTests::Test_ComputeShaderBundle(RHICmdList))
151 Вызывает RUN_TEST(FRHIShaderBundleTests::Test_GraphicsShaderBundle_MSPS(RHICmdList))
152 Вызывает RUN_TEST(FRHIShaderBundleTests::Test_GraphicsShaderBundle_VSPS(RHICmdList))
156 Возвращает bResult
```

<a id="sym-816472"></a>

## FRHITestsModule::StartupModule

Plugins/Tests/RHITests/Source/RHITests/Private/RHITestsModule.cpp, строка 159 · function

```
void FRHITestsModule::StartupModule()
```

AST · строки 159–163

```
161 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("RHITests"))->GetBaseDir(), TEXT("Shaders"));
162 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/RHITests"), PluginShaderDir)
```

<a id="sym-816473"></a>

## FRHITestsModule::RunAllTests

Plugins/Tests/RHITests/Source/RHITests/Private/RHITestsModule.cpp, строка 165 · function

```
void FRHITestsModule::RunAllTests()
```

AST · строки 165–185

```
168 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
169 Вызывает GRHITestFilter.Empty()
170 Если (FParse::Param(CommandLine, TEXT("rhiunittest")) || FParse::Value(CommandLine, TEXT("rhiunittest="), GRHITestFilter))
172   Если (!GRHITestFilter.IsEmpty())
174     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "RHI test filter: '%ls'", *GRHITestFilter)
176   Если (RunOnRenderThreadSynchronous(RunTests_RenderThread))
178     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "RHI unit tests completed. All tests passed.")
180   Иначе
182     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "RHI unit tests completed. At least one test failed.")
```

<a id="sym-816474"></a>

## FRHITestsModule::ShutdownModule

Plugins/Tests/RHITests/Source/RHITests/Private/RHITestsModule.cpp, строка 187 · function

```
void FRHITestsModule::ShutdownModule()
```

AST · строки 187–190

```
188 Пустое тело функции.
```

<a id="sym-816475"></a>

## FRHITextureTests::VerifyTextureContents

Plugins/Tests/RHITests/Source/RHITests/Private/RHITextureTests.cpp, строка 5 · function

```
bool FRHITextureTests::VerifyTextureContents(const TCHAR * TestName,FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,TFunctionRef<bool (void * Ptr,uint32 MipWidth,uint32 MipHeight,uint32 Width,uint32 Height,uint32 MipIndex,uint32 SliceIndex)> VerifyCallback)
```

AST · строки 5–78

```
7 Объявляет — bool bResult = true;
8 Вызывает check(Texture->GetNumSamples() == 1)
10 Объявляет — FIntVector Size = Texture->GetSizeXYZ();
12 Цикл — for (uint32 MipIndex = 0; MipIndex < Texture->GetNumMips(); ++MipIndex)
14   Объявляет — uint32 MipWidth = FMath::Max(Size.X >> MipIndex, 1);
15   Объявляет — uint32 MipHeight = FMath::Max(Size.Y >> MipIndex, 1);
16   Объявляет — uint32 MipDepth = FMath::Max(Size.Z >> MipIndex, 1);
18   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FRHITextureTests_StagingTexture"), MipWidth, MipHeight, Texture->GetFormat()) .SetFlags(ETextureCreateFlags::CPUReadback) .SetInitialState(ERHIAccess::CopyDest);
23   Цикл — for (uint32 Z = 0; Z < MipDepth; ++Z)
26     Объявляет — FTextureRHIRef StagingTexture = RHICmdList.CreateTexture(Desc);
28     Объявляет — FRHICopyTextureInfo CopyInfo = {};
29     Записывает в CopyInfo.Size значение FIntVector(MipWidth, MipHeight, 1)
30     Записывает в CopyInfo.SourceMipIndex значение MipIndex
31     Если (Texture->GetTexture3D())
33       Записывает в CopyInfo.SourceSliceIndex значение 0
34       Записывает в CopyInfo.SourcePosition.Z значение Z
36     Иначе
38       Записывает в CopyInfo.SourceSliceIndex значение Z
40     Записывает в CopyInfo.NumSlices значение 1
41     Записывает в CopyInfo.NumMips значение 1
43     Вызывает RHICmdList.CopyTexture(Texture, StagingTexture, CopyInfo)
45     Вызывает RHICmdList.Transition(FRHITransitionInfo(StagingTexture, ERHIAccess::CopyDest, ERHIAccess::CPURead))
47     Объявляет — FGPUFenceRHIRef GPUFence = RHICreateGPUFence(TEXT("ReadbackFence"));
48     Вызывает RHICmdList.WriteGPUFence(GPUFence)
51     Объявляет — constexpr bool bFlushResources = true;
52     Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources)
54     Объявляет — int32 Width, Height;
55     Объявляет — void* Ptr;
56     Вызывает RHICmdList.MapStagingSurface(StagingTexture, GPUFence, Ptr, Width, Height)
58     Если (!VerifyCallback(Ptr, MipWidth, MipHeight, Width, Height, MipIndex, Z))
60       Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"%ls\" - Mip %d, Slice %d", TestName, MipIndex, Z)
61       Записывает в bResult значение false
64     Вызывает RHICmdList.UnmapStagingSurface(StagingTexture)
66     Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
70 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
72 Если (bResult)
74   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"%ls\"", TestName)
77 Возвращает bResult
```

<a id="sym-816476"></a>

## FRHIAllocatorTests::Test_LockBuffer16ByteAlignment

Plugins/Tests/RHITests/Source/RHITests/Public/RHIAllocatorTests.h, строка 12 · prototype

```
bool FRHIAllocatorTests::Test_LockBuffer16ByteAlignment(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816167)

<a id="sym-816477"></a>

## FRHIBufferTests::VerifyBufferContents

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 14 · prototype

```
bool FRHIBufferTests::VerifyBufferContents(const TCHAR * TestName,FRHICommandListImmediate & RHICmdList,TArrayView<FRHIBuffer * > Buffers,TFunctionRef<bool (int32 BufferIndex,void * Ptr,uint32 NumBytes)> VerifyCallback)
```

[Разбор связанной реализации](symbols-0817.md#sym-816203)

Комментарий исходника

```
Copies data in the specified vertex buffer back to the CPU, and passes a pointer to that data to the provided verification lambda.
```

<a id="sym-816478"></a>

## FRHIBufferTests::VerifyBufferContents

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 15 · prototype

```
bool FRHIBufferTests::VerifyBufferContents(const TCHAR * TestName,FRHICommandListImmediate & RHICmdList,FRHIBuffer * Buffer,TConstArrayView<uint8> ExpectedData)
```

[Разбор связанной реализации](symbols-0817.md#sym-816205)

<a id="sym-816479"></a>

## FRHIBufferTests::ParallelDispatchCommands

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 20 · function

```
void FRHIBufferTests::ParallelDispatchCommands(FRHICommandListImmediate & RHICmdList,int32 NumTests,TestLambdaType TestLambda)
```

AST · строки 20–64

```
22 Объявляет — const int32 NumTasks = 32;
24 Объявляет — int32 NumTestsPerTask = FMath::Max(NumTests / NumTasks, 1);
25 Объявляет — int32 NumTestsLaunched = 0;
27 Объявляет — TArray<FRHICommandListImmediate::FQueuedCommandList> CommandLists;
29 Цикл с условием — while (NumTestsLaunched < NumTests)
31   Объявляет — FRHICommandList* RHICmdListUpload = new FRHICommandList();
33   Объявляет — const int32 NumTestsInTask = FMath::Min(NumTestsPerTask, NumTests - NumTestsLaunched);
35   Ветка препроцессора — #if 1
36     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [TestLambda, RHICmdListUpload, NumTestsLaunched, NumTestsInTask](ENamedThreads::Type, const FGraphEventRef&) { FTaskTagScope Scope(ETaskTag::EParallelRenderingThread); for (int32 Index = 0; Index < NumTestsInTask; ++Index) { TestLambda(*RHICmdListUpload, Index + NumTestsLaunched, NumTestsLaunched); } RHICmdListUpload->FinishRecording(); }, TStatId(), nullptr, ENamedThreads::AnyHiPriThreadHiPriTask)
50     Вызывает CommandLists.Emplace(RHICmdListUpload)
51     Ветка препроцессора — #else
52       Цикл — for (int32 Index = 0; Index < NumTestsInTask; ++Index)
54         Вызывает TestLambda(*RHICmdListUpload, Index + NumTestsLaunched, NumTestsLaunched)
56       Операция — delete RHICmdListUpload
59   Обновляет NumTestsLaunched операцией += с NumTestsInTask
62 Вызывает RHICmdList.QueueAsyncCommandListSubmit(CommandLists)
63 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::WaitForOutstandingTasksOnly)
```

<a id="sym-816480"></a>

## FRHIBufferTests::ParallelDispatchCommands::__anon5f8cf3360102

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 38 · function

```
FRHIBufferTests::ParallelDispatchCommands::__anon5f8cf3360102(ENamedThreads::Type, const FGraphEventRef&)
```

Лямбда AST · строки 38–48

```
37 Захват лямбды — [TestLambda, RHICmdListUpload, NumTestsLaunched, NumTestsInTask]
39 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelRenderingThread);
41 Цикл — for (int32 Index = 0; Index < NumTestsInTask; ++Index)
43   Вызывает TestLambda(*RHICmdListUpload, Index + NumTestsLaunched, NumTestsLaunched)
46 Вызывает RHICmdListUpload->FinishRecording()
```

<a id="sym-816481"></a>

## FRHIBufferTests::RunTest_UAVClear_Buffer

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 67 · function

```
bool FRHIBufferTests::RunTest_UAVClear_Buffer(FRHICommandListImmediate & RHICmdList,const FString & TestName,BufferType * BufferRHI,FRHIUnorderedAccessView * WholeResourceUAV,FRHIUnorderedAccessView * OffsetUAV,const ValueType & ClearValue,void (FRHIComputeCommandList::* ClearPtr)(FRHIUnorderedAccessView *,ValueType const &),const uint8 (& TestValue)[NumTestBytes])
```

AST · строки 67–137

```
78 Объявляет — auto const InfoWhole = WholeResourceUAV->GetDesc().Buffer.UAV.GetViewInfo(BufferRHI);
79 Объявляет — auto const InfoOffset = OffsetUAV->GetDesc().Buffer.UAV.GetViewInfo(BufferRHI);
81 Объявляет — uint32 BufferSize = BufferRHI->GetDesc().Size;
83 Вызывает checkf(BufferSize % NumTestBytes == 0, TEXT("BufferSize must be a multiple of NumTestBytes."))
86 Объявляет — TArray<uint8> Expected_Zero;
87 Объявляет — TArray<uint8> Expected_Cleared;
88 Объявляет — TArray<uint8> Expected_Offset;
90 Вызывает Expected_Zero.SetNumZeroed(BufferSize)
91 Вызывает Expected_Cleared.SetNumUninitialized(BufferSize)
92 Цикл — for (uint32 Index = 0; Index < BufferSize; Index += NumTestBytes)
94   Вызывает FMemory::Memcpy(&Expected_Cleared[Index], TestValue, NumTestBytes)
97 Записывает в Expected_Offset значение Expected_Cleared
98 Цикл — for (uint32 Element = 0; Element < InfoOffset.NumElements; Element++)
100   Вызывает FMemory::Memzero(&Expected_Offset[(Element * InfoOffset.StrideInBytes) + InfoOffset.OffsetInBytes], InfoOffset.StrideInBytes)
105 Вызывает RHICmdList.Transition(FRHITransitionInfo(WholeResourceUAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
107 Объявляет — ValueType ZerosValue;
108 Вызывает FMemory::Memset(&ZerosValue, 0, sizeof(ZerosValue))
109 Вызывает (RHICmdList.*ClearPtr)(WholeResourceUAV, ZerosValue)
111 Вызывает RHICmdList.Transition(FRHITransitionInfo(WholeResourceUAV, ERHIAccess::Unknown, ERHIAccess::CopySrc))
112 Объявляет — bool bResult0 = VerifyBufferContents(*FString::Printf(TEXT("%s - clear whole resource to zero"), *TestName), RHICmdList, BufferRHI, Expected_Zero);
114 Объявляет — FString ClearValueStr;
115 Если (std::is_same_v<ValueType, FVector4f>)
117   Записывает в ClearValueStr значение FString::Printf(TEXT("%f %f %f %f"), ClearValue.X, ClearValue.Y, ClearValue.Z, ClearValue.W)
119 Иначе
121   Записывает в ClearValueStr значение FString::Printf(TEXT("0x%08x 0x%08x 0x%08x 0x%08x"), ClearValue.X, ClearValue.Y, ClearValue.Z, ClearValue.W)
125 Вызывает RHICmdList.Transition(FRHITransitionInfo(WholeResourceUAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
126 Вызывает (RHICmdList.*ClearPtr)(WholeResourceUAV, ClearValue)
127 Вызывает RHICmdList.Transition(FRHITransitionInfo(WholeResourceUAV, ERHIAccess::Unknown, ERHIAccess::CopySrc))
128 Объявляет — bool bResult1 = VerifyBufferContents(*FString::Printf(TEXT("%s - clear to (%s)"), *TestName, *ClearValueStr), RHICmdList, BufferRHI, Expected_Cleared);
131 Вызывает RHICmdList.Transition(FRHITransitionInfo(OffsetUAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
132 Вызывает (RHICmdList.*ClearPtr)(OffsetUAV, ZerosValue)
133 Вызывает RHICmdList.Transition(FRHITransitionInfo(OffsetUAV, ERHIAccess::Unknown, ERHIAccess::CopySrc))
134 Объявляет — bool bResult2 = VerifyBufferContents(*FString::Printf(TEXT("%s - clear offset UAV to zero"), *TestName), RHICmdList, BufferRHI, Expected_Offset);
136 Возвращает bResult0 && bResult1 && bResult2
```

<a id="sym-816482"></a>

## FRHIBufferTests::RunTest_UAVClear_Buffer

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 140 · function

```
bool FRHIBufferTests::RunTest_UAVClear_Buffer(FRHICommandListImmediate & RHICmdList,EBufferUsageFlags BufferFlags,uint32 BufferSize,EPixelFormat Format,uint32 Stride,bool bRawView,const ValueType & ClearValue,void (FRHIComputeCommandList::* ClearPtr)(FRHIUnorderedAccessView *,ValueType const &),const uint8 (& TestValue)[NumTestBytes])
```

AST · строки 140–233

```
152 Вызывает checkf((Format == PF_Unknown) ^ (Stride == 0), TEXT("Either format or stride should be provided, not both."))
154 Объявляет — bool bStructured = Format == PF_Unknown;
155 Объявляет — bool bRaw = EnumHasAnyFlags(BufferFlags, BUF_ByteAddressBuffer);
157 Объявляет — FString TestName = bStructured ? FString::Printf(TEXT("RunTest_UAVClear_Buffer (Structured) - Stride: %d"), Stride) : FString::Printf(TEXT("RunTest_UAVClear_Buffer (%s) - Format: %s, Raw View: %s") , bRaw ? TEXT("Raw") : TEXT("Typed") , GPixelFormats[Format].Name , bRawView ? TEXT("True") : TEXT("False") );
165 Если (!bStructured && !GPixelFormats[Format].Supported)
167   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test skipped. \"%ls\". Unsupported format.", *TestName)
168   Возвращает true
171 Объявляет — const FRHIBufferCreateDesc Desc = FRHIBufferCreateDesc::Create(*TestName, BufferSize, Stride, BufferFlags | BUF_ShaderResource | BUF_UnorderedAccess | BUF_SourceCopy) .SetInitialState(ERHIAccess::UAVMask);
175 Объявляет — FBufferRHIRef Buffer = RHICmdList.CreateBuffer(Desc);
177 Объявляет — auto UAVCreateDesc = FRHIViewDesc::CreateBufferUAV();
178 Объявляет — auto SRVCreateDesc = FRHIViewDesc::CreateBufferSRV();
180 Если (bRawView)
182   Вызывает UAVCreateDesc.SetType(FRHIViewDesc::EBufferType::Raw)
183   Вызывает SRVCreateDesc.SetType(FRHIViewDesc::EBufferType::Raw)
185 Иначе
187   Вызывает UAVCreateDesc .SetType(bStructured ? FRHIViewDesc::EBufferType::Structured : FRHIViewDesc::EBufferType::Typed) .SetFormat(Format) .SetStride(Stride)
192   Вызывает SRVCreateDesc .SetType(bStructured ? FRHIViewDesc::EBufferType::Structured : FRHIViewDesc::EBufferType::Typed) .SetFormat(Format) .SetStride(Stride)
198 Объявляет — FUnorderedAccessViewRHIRef WholeResourceUAV = RHICmdList.CreateUnorderedAccessView(Buffer, UAVCreateDesc);
199 Объявляет — auto const ViewInfo = WholeResourceUAV->GetDesc().Buffer.UAV.GetViewInfo(Buffer);
202 Объявляет — uint32 TestOffset = ViewInfo.StrideInBytes;
203 Если (bRawView)
205   Записывает в TestOffset значение FMath::Max(TestOffset, 16u)
207 Если (!bStructured)
209   Вызывает checkf(uint32(RHIGetMinimumAlignmentForBufferBackedSRV(Format)) < BufferSize, TEXT("Minimum aligned buffer size is %lld, buffer size is %d, PixelFormat: %d"), RHIGetMinimumAlignmentForBufferBackedSRV(Format), BufferSize, (uint32_t)Format)
211   Записывает в TestOffset значение FMath::Max(TestOffset, uint32(RHIGetMinimumAlignmentForBufferBackedSRV(Format)))
215 Объявляет — uint32 NumElements = FMath::DivideAndRoundDown(ViewInfo.SizeInBytes - TestOffset, ViewInfo.StrideInBytes);
216 Записывает в NumElements значение FMath::Max(1, int32(NumElements) - 5)
219 Вызывает UAVCreateDesc .SetOffsetInBytes(TestOffset) .SetNumElements(NumElements)
223 Объявляет — FUnorderedAccessViewRHIRef OffsetUAV = RHICmdList.CreateUnorderedAccessView(Buffer, UAVCreateDesc);
226 Объявляет — FShaderResourceViewRHIRef SRV = RHICmdList.CreateShaderResourceView(Buffer, SRVCreateDesc);
228 Объявляет — bool bResult = RunTest_UAVClear_Buffer(RHICmdList, TestName, Buffer.GetReference(), WholeResourceUAV, OffsetUAV, ClearValue, ClearPtr, TestValue);
230 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
232 Возвращает bResult
```

<a id="sym-816483"></a>

## FRHIBufferTests::Test_RHIClearUAVUint_VertexBuffer

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 236 · function

```
bool FRHIBufferTests::Test_RHIClearUAVUint_VertexBuffer(FRHICommandListImmediate & RHICmdList)
```

AST · строки 236–308

```
238 Объявляет — bool bResult = true;
242 Объявляет — const FUintVector4 ClearValueUint8(0x01, 0x23, 0x45, 0x67);
243 Объявляет — const FUintVector4 ClearValueUint16(0x0123, 0x4567, 0x89ab, 0xcdef);
244 Объявляет — const FUintVector4 ClearValueUint32(0x01234567, 0x89abcdef, 0x8899aabb, 0xccddeeff);
246 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R8_UINT , 0, false, ClearValueUint8 , &FRHICommandListImmediate::ClearUAVUint, { 0x01 }))
247 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R8G8B8A8_UINT , 0, false, ClearValueUint8 , &FRHICommandListImmediate::ClearUAVUint, { 0x01, 0x23, 0x45, 0x67 }))
248 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16_UINT , 0, false, ClearValueUint16, &FRHICommandListImmediate::ClearUAVUint, { 0x23, 0x01 }))
249 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16G16_UINT , 0, false, ClearValueUint16, &FRHICommandListImmediate::ClearUAVUint, { 0x23, 0x01, 0x67, 0x45 }))
250 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16G16B16A16_UINT, 0, false, ClearValueUint16, &FRHICommandListImmediate::ClearUAVUint, { 0x23, 0x01, 0x67, 0x45, 0xab, 0x89, 0xef, 0xcd }))
251 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R32_UINT , 0, false, ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01 }))
252 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R32G32_UINT , 0, false, ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01, 0xef, 0xcd, 0xab, 0x89 }))
253 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R32G32B32A32_UINT, 0, false, ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01, 0xef, 0xcd, 0xab, 0x89, 0xbb, 0xaa, 0x99, 0x88, 0xff, 0xee, 0xdd, 0xcc }))
256 Объявляет — const FUintVector4 ClearValueInt16_Positive(0x1122, 0x3344, 0x5566, 0x7788);
257 Объявляет — const FUintVector4 ClearValueInt32_Positive(0x10112233, 0x44556677, 0x0899aabb, 0x4cddeeff);
258 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16_SINT , 0, false, ClearValueInt16_Positive, &FRHICommandListImmediate::ClearUAVUint, { 0x22, 0x11 }))
259 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16G16B16A16_SINT, 0, false, ClearValueInt16_Positive, &FRHICommandListImmediate::ClearUAVUint, { 0x22, 0x11, 0x44, 0x33, 0x66, 0x55, 0x88, 0x77 }))
260 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R32_SINT , 0, false, ClearValueInt32_Positive, &FRHICommandListImmediate::ClearUAVUint, { 0x33, 0x22, 0x11, 0x10 }))
262 Объявляет — const FUintVector4 ClearValueInt16_Negative(0xffff9122, 0xffffb344, 0xffffd566, 0xfffff788);
263 Объявляет — const FUintVector4 ClearValueInt32_Negative(0x80112233, 0xc4556677, 0x8899aabb, 0xccddeeff);
264 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16_SINT , 0, false, ClearValueInt16_Negative, &FRHICommandListImmediate::ClearUAVUint, { 0x22, 0x91 }))
265 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16G16B16A16_SINT, 0, false, ClearValueInt16_Negative, &FRHICommandListImmediate::ClearUAVUint, { 0x22, 0x91, 0x44, 0xb3, 0x66, 0xd5, 0x88, 0xf7 }))
266 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R32_SINT , 0, false, ClearValueInt32_Negative, &FRHICommandListImmediate::ClearUAVUint, { 0x33, 0x22, 0x11, 0x80 }))
269 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R8G8B8A8_UINT, 0, false, ClearValueUint8 , &FRHICommandListImmediate::ClearUAVUint, { 0x01, 0x23, 0x45, 0x67 }))
270 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R8G8B8A8_UINT, 0, true , ClearValueUint8 , &FRHICommandListImmediate::ClearUAVUint, { 0x01, 0x00, 0x00, 0x00 }))
271 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R16G16_UINT , 0, false, ClearValueUint16, &FRHICommandListImmediate::ClearUAVUint, { 0x23, 0x01, 0x67, 0x45 }))
272 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R16G16_UINT , 0, true , ClearValueUint16, &FRHICommandListImmediate::ClearUAVUint, { 0x23, 0x01, 0x00, 0x00 }))
273 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R32_UINT , 0, false, ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01 }))
274 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R32_UINT , 0, true , ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01 }))
279 Объявляет — const FUintVector4 ClearValueUint(0xeeffccdd, 0xaabb8899, 0x66774455, 0x22330011);
280 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R8_UINT , 0, false, ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xff }))
281 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16_UINT , 0, false, ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xff, 0xff }))
282 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16G16_UINT , 0, false, ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xff, 0xff, 0xff, 0xff }))
283 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16G16B16A16_UINT, 0, false, ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff }))
284 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R8G8B8A8_UINT , 0, false, ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xff, 0xff, 0xff, 0xff }))
285 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R32_UINT , 0, false, ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xdd, 0xcc, 0xff, 0xee }))
286 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R32G32_UINT , 0, false, ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xdd, 0xcc, 0xff, 0xee, 0x99, 0x88, 0xbb, 0xaa }))
287 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R32G32B32A32_UINT, 0, false, ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xdd, 0xcc, 0xff, 0xee, 0x99, 0x88, 0xbb, 0xaa, 0x55, 0x44, 0x77, 0x66, 0x11, 0x00, 0x33, 0x22 }))
290 Объявляет — const FUintVector4 ClearValueInt16_ClampToMaxInt16(0x8001, 0x8233, 0x8455, 0x8677);
291 Объявляет — const FUintVector4 ClearValueInt16_ClampToMinInt16(0xfabc7123, 0x80123456, 0x80203040, 0x8a0b0c0d);
292 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16_SINT , 0, false, ClearValueInt16_ClampToMaxInt16, &FRHICommandListImmediate::ClearUAVUint, { 0xff, 0x7f }))
293 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16_SINT , 0, false, ClearValueInt16_ClampToMinInt16, &FRHICommandListImmediate::ClearUAVUint, { 0x00, 0x80 }))
294 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16G16B16A16_SINT, 0, false, ClearValueInt16_ClampToMaxInt16, &FRHICommandListImmediate::ClearUAVUint, { 0xff, 0x7f, 0xff, 0x7f, 0xff, 0x7f, 0xff, 0x7f }))
295 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16G16B16A16_SINT, 0, false, ClearValueInt16_ClampToMinInt16, &FRHICommandListImmediate::ClearUAVUint, { 0x00, 0x80, 0x00, 0x80, 0x00, 0x80, 0x00, 0x80 }))
296 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R32_SINT , 0, false, ClearValueUint , &FRHICommandListImmediate::ClearUAVUint, { 0xdd, 0xcc, 0xff, 0xee }))
299 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R16G16_UINT , 0, false, ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xff, 0xff, 0xff, 0xff }))
300 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R16G16_UINT , 0, true , ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xdd, 0xcc, 0xff, 0xee }))
301 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R8G8B8A8_UINT, 0, false, ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xff, 0xff, 0xff, 0xff }))
302 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R8G8B8A8_UINT, 0, true , ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xdd, 0xcc, 0xff, 0xee }))
303 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R32_UINT , 0, false, ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xdd, 0xcc, 0xff, 0xee }))
304 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R32_UINT , 0, true , ClearValueUint, &FRHICommandListImmediate::ClearUAVUint, { 0xdd, 0xcc, 0xff, 0xee }))
307 Возвращает bResult
```

<a id="sym-816484"></a>

## FRHIBufferTests::Test_RHIClearUAVFloat_VertexBuffer

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 310 · function

```
bool FRHIBufferTests::Test_RHIClearUAVFloat_VertexBuffer(FRHICommandListImmediate & RHICmdList)
```

AST · строки 310–344

```
312 Объявляет — bool bResult = true;
320 Объявляет — const FVector4f ClearValueFloat(0.2345f, 0.8499f, 0.417f, 0.00145f);
323 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16F , 0, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0x81, 0x33 }))
324 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R16F_FILTER , 0, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0x81, 0x33 }))
325 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_G16R16F , 0, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0x81, 0x33, 0xcc, 0x3a }))
326 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_G16R16F_FILTER, 0, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0x81, 0x33, 0xcc, 0x3a }))
329 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_R32_FLOAT , 0, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0xc5, 0x20, 0x70, 0x3e }))
330 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_G32R32F , 0, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0xc5, 0x20, 0x70, 0x3e, 0x0c, 0x93, 0x59, 0x3f }))
331 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer, 2048, PF_A32B32G32R32F, 0, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0xc5, 0x20, 0x70, 0x3e, 0x0c, 0x93, 0x59, 0x3f, 0x06, 0x81, 0xd5, 0x3e, 0xed, 0x0d, 0xbe, 0x3a }))
335 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_G16R16F , 0, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0x81, 0x33, 0xcc, 0x3a }))
336 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_G16R16F , 0, true , ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0xc5, 0x20, 0x70, 0x3e }))
337 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_G16R16F_FILTER, 0, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0x81, 0x33, 0xcc, 0x3a }))
338 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_G16R16F_FILTER, 0, true , ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0xc5, 0x20, 0x70, 0x3e }))
339 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R32_FLOAT , 0, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0xc5, 0x20, 0x70, 0x3e }))
340 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_VertexBuffer | BUF_ByteAddressBuffer, 2048, PF_R32_FLOAT , 0, true , ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0xc5, 0x20, 0x70, 0x3e }))
343 Возвращает bResult
```

<a id="sym-816485"></a>

## FRHIBufferTests::Test_RHIClearUAVUint_StructuredBuffer

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 346 · function

```
bool FRHIBufferTests::Test_RHIClearUAVUint_StructuredBuffer(FRHICommandListImmediate & RHICmdList)
```

AST · строки 346–385

```
348 Объявляет — bool bResult = true;
351 Объявляет — const FUintVector4 ClearValueUint8(0x01, 0x23, 0x45, 0x67);
352 Объявляет — const FUintVector4 ClearValueUint16(0x0123, 0x4567, 0x89ab, 0xcdef);
353 Объявляет — const FUintVector4 ClearValueUint32(0x01234567, 0x89abcdef, 0x8899aabb, 0xccddeeff);
355 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 4, false, ClearValueUint8 , &FRHICommandListImmediate::ClearUAVUint, { 0x01, 0x00, 0x00, 0x00 }))
356 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 8, false, ClearValueUint8 , &FRHICommandListImmediate::ClearUAVUint, { 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00 }))
357 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 264, PF_Unknown, 12, false, ClearValueUint8 , &FRHICommandListImmediate::ClearUAVUint, { 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00 }))
358 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 16, false, ClearValueUint8 , &FRHICommandListImmediate::ClearUAVUint, { 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00 }))
360 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 4, false, ClearValueUint16, &FRHICommandListImmediate::ClearUAVUint, { 0x23, 0x01, 0x00, 0x00 }))
361 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 8, false, ClearValueUint16, &FRHICommandListImmediate::ClearUAVUint, { 0x23, 0x01, 0x00, 0x00, 0x23, 0x01, 0x00, 0x00 }))
362 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 264, PF_Unknown, 12, false, ClearValueUint16, &FRHICommandListImmediate::ClearUAVUint, { 0x23, 0x01, 0x00, 0x00, 0x23, 0x01, 0x00, 0x00, 0x23, 0x01, 0x00, 0x00 }))
363 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 16, false, ClearValueUint16, &FRHICommandListImmediate::ClearUAVUint, { 0x23, 0x01, 0x00, 0x00, 0x23, 0x01, 0x00, 0x00, 0x23, 0x01, 0x00, 0x00, 0x23, 0x01, 0x00, 0x00 }))
365 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 4, false, ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01 }))
366 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 8, false, ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01 }))
367 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 264, PF_Unknown, 12, false, ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01 }))
368 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 16, false, ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01 }))
371 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 32, false, ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01, 0x67, 0x45, 0x23, 0x01 }))
378 Объявляет — const FUintVector4 ClearValueInt32_Negative(0x80112233, 0xc4556677, 0x8899aabb, 0xccddeeff);
379 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 4, false, ClearValueInt32_Negative, &FRHICommandListImmediate::ClearUAVUint, { 0x33, 0x22, 0x11, 0x80 }))
380 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 8, false, ClearValueInt32_Negative, &FRHICommandListImmediate::ClearUAVUint, { 0x33, 0x22, 0x11, 0x80, 0x33, 0x22, 0x11, 0x80 }))
381 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 264, PF_Unknown, 12, false, ClearValueInt32_Negative, &FRHICommandListImmediate::ClearUAVUint, { 0x33, 0x22, 0x11, 0x80, 0x33, 0x22, 0x11, 0x80, 0x33, 0x22, 0x11, 0x80 }))
382 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 16, false, ClearValueInt32_Negative, &FRHICommandListImmediate::ClearUAVUint, { 0x33, 0x22, 0x11, 0x80, 0x33, 0x22, 0x11, 0x80, 0x33, 0x22, 0x11, 0x80, 0x33, 0x22, 0x11, 0x80 }))
384 Возвращает bResult
```

<a id="sym-816486"></a>

## FRHIBufferTests::Test_RHIClearUAVFloat_StructuredBuffer

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 387 · function

```
bool FRHIBufferTests::Test_RHIClearUAVFloat_StructuredBuffer(FRHICommandListImmediate & RHICmdList)
```

AST · строки 387–407

```
389 Объявляет — bool bResult = true;
397 Объявляет — const FVector4f ClearValueFloat(0.2345f, 0.8499f, 0.417f, 0.00145f);
400 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 4, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0xc5, 0x20, 0x70, 0x3e }))
401 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 8, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0xc5, 0x20, 0x70, 0x3e, 0xc5, 0x20, 0x70, 0x3e }))
402 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 264, PF_Unknown, 12, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0xc5, 0x20, 0x70, 0x3e, 0xc5, 0x20, 0x70, 0x3e, 0xc5, 0x20, 0x70, 0x3e }))
403 Вызывает RUN_TEST(RunTest_UAVClear_Buffer(RHICmdList, BUF_StructuredBuffer, 256, PF_Unknown, 16, false, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0xc5, 0x20, 0x70, 0x3e, 0xc5, 0x20, 0x70, 0x3e, 0xc5, 0x20, 0x70, 0x3e, 0xc5, 0x20, 0x70, 0x3e }))
406 Возвращает bResult
```

<a id="sym-816487"></a>

## FRHIBufferTests::Test_RHICreateBuffer_Buffer

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 409 · function

```
bool FRHIBufferTests::Test_RHICreateBuffer_Buffer(FRHICommandListImmediate & RHICmdList,uint32 BufferSize)
```

AST · строки 409–490

```
411 Вызывает SCOPED_NAMED_EVENT_TEXT("Test_RHICreateBuffer", FColor::Magenta)
413 Объявляет — FString TestName = FString::Printf(TEXT("Test_RHICreateBuffer Size: %d"), BufferSize);
415 Если (BufferSize == 0)
417   Объявляет — FBufferRHIRef BufferRHI = RHICmdList.CreateBuffer(FRHIBufferCreateDesc::CreateNull(*TestName).SetInitialState(ERHIAccess::VertexOrIndexBuffer));
418   Возвращает BufferRHI != nullptr
422 Объявляет — TArray<uint8> Expected_Zero;
423 Объявляет — TArray<uint8> Expected_Offsets;
425 Вызывает Expected_Zero.SetNumZeroed(BufferSize)
426 Вызывает Expected_Offsets.SetNumUninitialized(BufferSize)
427 Цикл — for (uint32 Index = 0; Index < BufferSize; Index++)
430   Записывает в Expected_Offsets[Index] значение static_cast<uint8>(Index)
434 Объявляет — const FRHIBufferCreateDesc CommonCreateDesc = FRHIBufferCreateDesc::Create(*TestName, BufferSize, 0, EBufferUsageFlags::VertexBuffer) // Required for verifying buffer contents .AddUsage(EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::CopySrc);
440 Если (false)
442   Объявляет — FRHIBufferInitializer Initializer = RHICmdList.CreateBufferInitializer(CommonCreateDesc);
443   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
445   Объявляет — FBufferRHIRef BufferRHI = Initializer.Finalize();
448 Объявляет — bool bResult = true;
452 Объявляет — FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc(CommonCreateDesc) .SetInitActionZeroData();
456 Объявляет — FBufferRHIRef BufferRHI = RHICmdList.CreateBuffer(CreateDesc);
458 Объявляет — const bool bDataMatches = VerifyBufferContents(*FString::Printf(TEXT("%s - ZeroData"), *TestName), RHICmdList, BufferRHI, Expected_Zero);
459 Записывает в bResult значение bDataMatches ? bResult : false
464 Объявляет — FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc(CommonCreateDesc) .SetInitActionInitializer();
468 Объявляет — TRHIBufferInitializer<uint8> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
469 Вызывает Initializer.WriteArray(Expected_Offsets)
470 Объявляет — FBufferRHIRef BufferRHI = Initializer.Finalize();
472 Объявляет — const bool bDataMatches = VerifyBufferContents(*FString::Printf(TEXT("%s - Initializer"), *TestName), RHICmdList, BufferRHI, Expected_Offsets);
473 Записывает в bResult значение bDataMatches ? bResult : false
478 Объявляет — FResourceArrayUploadArrayView UploadView(Expected_Offsets);
479 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc(CommonCreateDesc) .SetInitActionResourceArray(&UploadView);
483 Объявляет — FBufferRHIRef BufferRHI = RHICmdList.CreateBuffer(CreateDesc);
485 Объявляет — const bool bDataMatches = VerifyBufferContents(*FString::Printf(TEXT("%s - ResourceArray"), *TestName), RHICmdList, BufferRHI, Expected_Offsets);
486 Записывает в bResult значение bDataMatches ? bResult : false
489 Возвращает bResult
```

<a id="sym-816488"></a>

## FRHIBufferTests::Test_RHICreateBuffer

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 492 · function

```
bool FRHIBufferTests::Test_RHICreateBuffer(FRHICommandListImmediate & RHICmdList)
```

AST · строки 492–502

```
494 Объявляет — bool bResult = true;
496 Вызывает RUN_TEST(Test_RHICreateBuffer_Buffer(RHICmdList, 0))
497 Вызывает RUN_TEST(Test_RHICreateBuffer_Buffer(RHICmdList, 1))
498 Вызывает RUN_TEST(Test_RHICreateBuffer_Buffer(RHICmdList, 4))
499 Вызывает RUN_TEST(Test_RHICreateBuffer_Buffer(RHICmdList, 2048))
501 Возвращает bResult
```

<a id="sym-816489"></a>

## FRHIBufferTests::Test_RHICreateBuffer_Parallel

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 504 · function

```
bool FRHIBufferTests::Test_RHICreateBuffer_Parallel(FRHICommandListImmediate & RHICmdList)
```

AST · строки 504–589

```
506 Если (!GRHISupportsMultithreadedResources)
508   Возвращает true
511 Вызывает SCOPED_NAMED_EVENT_TEXT("Test_RHICreateBuffer_Parallel", FColor::Magenta)
513 Объявляет — const int32 NumBuffersToCreate = 256;
515 Объявляет — FRandomStream Rng(0x5bf8a575);
517 Объявляет — TArray<TRefCountPtr<FRHIBuffer>> Buffers;
518 Вызывает Buffers.SetNum(NumBuffersToCreate)
520 Объявляет — TArray<int32> RandomNumberPerBuffer;
521 Вызывает RandomNumberPerBuffer.SetNum(NumBuffersToCreate)
523 Цикл — for (int32 Index = 0; Index < NumBuffersToCreate; ++Index)
525   Записывает в RandomNumberPerBuffer[Index] значение Rng.RandRange(1, 65536)
528 Вызывает ParallelDispatchCommands(RHICmdList, NumBuffersToCreate, [&](FRHICommandList& InRHICmdList, int32 Index, int32 Num) { SCOPED_NAMED_EVENT_TEXT("TestCreateBuffer", FColor::Magenta); const int32 Random = RandomNumberPerBuffer[Index]; const int32 BufferSize = Align(Random, 16); const int32 BufferStride = 4; FRHIBufferCreateDesc Desc = FRHIBufferCreateDesc::Create(TEXT("Buffer"), BufferSize, 0, EBufferUsageFlags::VertexBuffer | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::CopySrc) .SetInitActionInitializer(); switch (Random % 3) { case 0: Desc.AddUsage(EBufferUsageFlags::Static); break; case 1: Desc.AddUsage(EBufferUsageFlags::Dynamic); break; case 2: Desc.AddUsage(EBufferUsageFlags::Volatile); break; } TRHIBufferInitializer<uint32> Initializer = InRHICmdList.CreateBufferInitializer(Desc); uint32 NumDWORDs = BufferSize >> 2; for (uint32 DataIndex = 0; DataIndex < NumDWORDs; ++DataIndex) { Initializer[DataIndex] = DataIndex; } Buffers[Index] = Initializer.Finalize(); })
566 Объявляет — TArray<FRHIBuffer*> BufferPtrs;
567 Вызывает BufferPtrs.Reserve(Buffers.Num())
569 Цикл — for (int32 Index = 0; Index < NumBuffersToCreate; ++Index)
571   Вызывает BufferPtrs.Emplace(Buffers[Index])
574 Возвращает VerifyBufferContents(TEXT("Test_RHICreateBuffer_Parallel"), RHICmdList, BufferPtrs, [&](int32, void* Ptr, uint32 NumBytes) { uint32* Data = (uint32*)Ptr; uint32 NumDWORDs = NumBytes >> 2; for (uint32 Index = 0; Index < NumDWORDs; Index++) { if (Data[Index] != Index) { return false; } } return true; })
```

<a id="sym-816490"></a>

## FRHIBufferTests::Test_RHICreateBuffer_Parallel::__anon5f8cf3360202

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 529 · function

```
FRHIBufferTests::Test_RHICreateBuffer_Parallel::__anon5f8cf3360202(FRHICommandList& InRHICmdList, int32 Index, int32 Num)
```

Лямбда AST · строки 529–564

```
528 Захват лямбды — [&]
530 Вызывает SCOPED_NAMED_EVENT_TEXT("TestCreateBuffer", FColor::Magenta)
532 Объявляет — const int32 Random = RandomNumberPerBuffer[Index];
533 Объявляет — const int32 BufferSize = Align(Random, 16);
534 Объявляет — const int32 BufferStride = 4;
536 Объявляет — FRHIBufferCreateDesc Desc = FRHIBufferCreateDesc::Create(TEXT("Buffer"), BufferSize, 0, EBufferUsageFlags::VertexBuffer | EBufferUsageFlags::SourceCopy) .SetInitialState(ERHIAccess::CopySrc) .SetInitActionInitializer();
541 Выбор ветви — switch (Random % 3)
543   Ветка 0
544     Вызывает Desc.AddUsage(EBufferUsageFlags::Static)
545     Выходит из ближайшего цикла или switch — break;
546   Ветка 1
547     Вызывает Desc.AddUsage(EBufferUsageFlags::Dynamic)
548     Выходит из ближайшего цикла или switch — break;
549   Ветка 2
550     Вызывает Desc.AddUsage(EBufferUsageFlags::Volatile)
551     Выходит из ближайшего цикла или switch — break;
554 Объявляет — TRHIBufferInitializer<uint32> Initializer = InRHICmdList.CreateBufferInitializer(Desc);
556 Объявляет — uint32 NumDWORDs = BufferSize >> 2;
558 Цикл — for (uint32 DataIndex = 0; DataIndex < NumDWORDs; ++DataIndex)
560   Записывает в Initializer[DataIndex] значение DataIndex
563 Записывает в Buffers[Index] значение Initializer.Finalize()
```

<a id="sym-816491"></a>

## FRHIBufferTests::Test_RHICreateBuffer_Parallel::__anon5f8cf3360302

Plugins/Tests/RHITests/Source/RHITests/Public/RHIBufferTests.h, строка 575 · function

```
FRHIBufferTests::Test_RHICreateBuffer_Parallel::__anon5f8cf3360302(int32, void* Ptr, uint32 NumBytes)
```

Лямбда AST · строки 575–588

```
574 Захват лямбды — [&]
576 Объявляет — uint32* Data = (uint32*)Ptr;
577 Объявляет — uint32 NumDWORDs = NumBytes >> 2;
579 Цикл — for (uint32 Index = 0; Index < NumDWORDs; Index++)
581   Если (Data[Index] != Index)
583     Возвращает false
587 Возвращает true
```

<a id="sym-816492"></a>

## FRHIClearTextureTests::Test_ClearTexture

Plugins/Tests/RHITests/Source/RHITests/Public/RHIClearTextureTests.h, строка 10 · prototype

```
bool FRHIClearTextureTests::Test_ClearTexture(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816313)

<a id="sym-816493"></a>

## FRHIDrawTests::Test_DrawBaseVertexAndInstanceDirect

Plugins/Tests/RHITests/Source/RHITests/Public/RHIDrawTests.h, строка 11 · prototype

```
bool FRHIDrawTests::Test_DrawBaseVertexAndInstanceDirect(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816326)

<a id="sym-816494"></a>

## FRHIDrawTests::Test_DrawBaseVertexAndInstanceIndirect

Plugins/Tests/RHITests/Source/RHITests/Public/RHIDrawTests.h, строка 12 · prototype

```
bool FRHIDrawTests::Test_DrawBaseVertexAndInstanceIndirect(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816327)

<a id="sym-816495"></a>

## FRHIDrawTests::Test_MultiDrawIndirect

Plugins/Tests/RHITests/Source/RHITests/Public/RHIDrawTests.h, строка 13 · prototype

```
bool FRHIDrawTests::Test_MultiDrawIndirect(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816328)

<a id="sym-816496"></a>

## FRHIDrawTests::InternalDrawBaseVertexAndInstance

Plugins/Tests/RHITests/Source/RHITests/Public/RHIDrawTests.h, строка 23 · prototype

```
bool FRHIDrawTests::InternalDrawBaseVertexAndInstance(FRHICommandListImmediate & RHICmdList,EDrawKind DrawKind,const TCHAR * TestName)
```

[Разбор связанной реализации](symbols-0817.md#sym-816325)

<a id="sym-816497"></a>

## FRHIGraphicsUAVTests::Test_GraphicsUAV_PixelShader

Plugins/Tests/RHITests/Source/RHITests/Public/RHIGraphicsUAVTests.h, строка 15 · prototype

```
bool FRHIGraphicsUAVTests::Test_GraphicsUAV_PixelShader(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816344)

<a id="sym-816498"></a>

## FRHIGraphicsUAVTests::Test_GraphicsUAV_VertexShader

Plugins/Tests/RHITests/Source/RHITests/Public/RHIGraphicsUAVTests.h, строка 16 · prototype

```
bool FRHIGraphicsUAVTests::Test_GraphicsUAV_VertexShader(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816346)

<a id="sym-816499"></a>

## FRHIReadbackTests::Test_BufferReadback

Plugins/Tests/RHITests/Source/RHITests/Public/RHIReadbackTests.h, строка 10 · prototype

```
bool FRHIReadbackTests::Test_BufferReadback(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816354)

<a id="sym-816500"></a>

## FRHIReadbackTests::Test_TextureReadback

Plugins/Tests/RHITests/Source/RHITests/Public/RHIReadbackTests.h, строка 11 · prototype

```
bool FRHIReadbackTests::Test_TextureReadback(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816355)

<a id="sym-816501"></a>

## FRHIReservedResourceTests::Test_ReservedResource_CreateTexture

Plugins/Tests/RHITests/Source/RHITests/Public/RHIReservedResourceTests.h, строка 11 · prototype

```
bool FRHIReservedResourceTests::Test_ReservedResource_CreateTexture(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816357)

<a id="sym-816502"></a>

## FRHIReservedResourceTests::Test_ReservedResource_CreateTextureWithMips

Plugins/Tests/RHITests/Source/RHITests/Public/RHIReservedResourceTests.h, строка 12 · prototype

```
bool FRHIReservedResourceTests::Test_ReservedResource_CreateTextureWithMips(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816358)

<a id="sym-816503"></a>

## FRHIReservedResourceTests::Test_ReservedResource_CreateVolumeTexture

Plugins/Tests/RHITests/Source/RHITests/Public/RHIReservedResourceTests.h, строка 13 · prototype

```
bool FRHIReservedResourceTests::Test_ReservedResource_CreateVolumeTexture(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816356)

<a id="sym-816504"></a>

## FRHIReservedResourceTests::Test_ReservedResource_CreateBuffer

Plugins/Tests/RHITests/Source/RHITests/Public/RHIReservedResourceTests.h, строка 14 · prototype

```
bool FRHIReservedResourceTests::Test_ReservedResource_CreateBuffer(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816359)

<a id="sym-816505"></a>

## FRHIReservedResourceTests::Test_ReservedResource_CommitBuffer

Plugins/Tests/RHITests/Source/RHITests/Public/RHIReservedResourceTests.h, строка 15 · prototype

```
bool FRHIReservedResourceTests::Test_ReservedResource_CommitBuffer(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816363)

<a id="sym-816506"></a>

## FRHIReservedResourceTests::Test_ReservedResource_DecommitBuffer

Plugins/Tests/RHITests/Source/RHITests/Public/RHIReservedResourceTests.h, строка 16 · prototype

```
bool FRHIReservedResourceTests::Test_ReservedResource_DecommitBuffer(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816364)

<a id="sym-816507"></a>

## FRHIShaderBundleTests::Test_ComputeShaderBundle

Plugins/Tests/RHITests/Source/RHITests/Public/RHIShaderBundleTests.h, строка 10 · prototype

```
bool FRHIShaderBundleTests::Test_ComputeShaderBundle(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816413)

<a id="sym-816508"></a>

## FRHIShaderBundleTests::Test_GraphicsShaderBundle_MSPS

Plugins/Tests/RHITests/Source/RHITests/Public/RHIShaderBundleTests.h, строка 11 · prototype

```
bool FRHIShaderBundleTests::Test_GraphicsShaderBundle_MSPS(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816414)

<a id="sym-816509"></a>

## FRHIShaderBundleTests::Test_GraphicsShaderBundle_VSPS

Plugins/Tests/RHITests/Source/RHITests/Public/RHIShaderBundleTests.h, строка 12 · prototype

```
bool FRHIShaderBundleTests::Test_GraphicsShaderBundle_VSPS(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0817.md#sym-816415)

<a id="sym-816510"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Tests/RHITests/Source/RHITests/Public/RHITestsCommon.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRHIUnitTestCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-816511"></a>

## ShouldRunRHITest

Plugins/Tests/RHITests/Source/RHITests/Public/RHITestsCommon.h, строка 12 · prototype

```
bool ShouldRunRHITest(const TCHAR * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-816512"></a>

## IsZeroMem

Plugins/Tests/RHITests/Source/RHITests/Public/RHITestsCommon.h, строка 15 · prototype

```
bool IsZeroMem(const void * Ptr,uint32 Size)
```

[Разбор связанной реализации](symbols-0817.md#sym-816467)

<a id="sym-816513"></a>

## RunOnRenderThreadSynchronous

Plugins/Tests/RHITests/Source/RHITests/Public/RHITestsCommon.h, строка 17 · prototype

```
bool RunOnRenderThreadSynchronous(TFunctionRef<bool (FRHICommandListImmediate &)> TestFunc)
```

[Разбор связанной реализации](symbols-0817.md#sym-816468)

<a id="sym-816514"></a>

## ClearValueToString

Plugins/Tests/RHITests/Source/RHITests/Public/RHITestsCommon.h, строка 20 · function

```
FString ClearValueToString(const ValueType & ClearValue)
```

AST · строки 20–30

```
22 Если (std::is_floating_point_v<decltype(ClearValue.X)>)
24   Возвращает FString::Printf(TEXT("%f %f %f %f"), ClearValue.X, ClearValue.Y, ClearValue.Z, ClearValue.W)
26 Иначе
28   Возвращает FString::Printf(TEXT("0x%08x 0x%08x 0x%08x 0x%08x"), ClearValue.X, ClearValue.Y, ClearValue.Z, ClearValue.W)
```

<a id="sym-816515"></a>

## FRHITestsModule::StartupModule

Plugins/Tests/RHITests/Source/RHITests/Public/RHITestsModule.h, строка 12 · prototype

```
void FRHITestsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0817.md#sym-816472)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-816516"></a>

## FRHITestsModule::ShutdownModule

Plugins/Tests/RHITests/Source/RHITests/Public/RHITestsModule.h, строка 13 · prototype

```
void FRHITestsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0817.md#sym-816474)

<a id="sym-816517"></a>

## FRHITestsModule::RunAllTests

Plugins/Tests/RHITests/Source/RHITests/Public/RHITestsModule.h, строка 14 · prototype

```
void FRHITestsModule::RunAllTests()
```

[Разбор связанной реализации](symbols-0817.md#sym-816473)

<a id="sym-816518"></a>

## FRHITextureTests::VerifyTextureContents

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 17 · prototype

```
bool FRHITextureTests::VerifyTextureContents(const TCHAR * TestName,FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,TFunctionRef<bool (void * Ptr,uint32 MipWidth,uint32 MipHeight,uint32 Width,uint32 Height,uint32 MipIndex,uint32 SliceIndex)> VerifyCallback)
```

[Разбор связанной реализации](symbols-0817.md#sym-816475)

Комментарий исходника

```
This expects Texture to be in the CopySrc state.
```

<a id="sym-816519"></a>

## FRHITextureTests::RunTest_UAVClear_Texture

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 21 · function

```
bool FRHITextureTests::RunTest_UAVClear_Texture(FRHICommandListImmediate & RHICmdList,const FString & TestName,FRHITexture * TextureRHI,uint32 MipIndex,const ValueType & ClearValue,void (FRHIComputeCommandList::* ClearPtr)(FRHIUnorderedAccessView *,ValueType const &),const uint8 (& TestValue)[NumTestBytes])
```

AST · строки 21–104

```
23 Объявляет — bool bResult0, bResult1;
25 Вызывает RHICmdList.Transition(FRHITransitionInfo(TextureRHI, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
28 Цикл — for (uint32 Mip = 0; Mip < TextureRHI->GetNumMips(); ++Mip)
30   Объявляет — FUnorderedAccessViewRHIRef MipUAV = RHICmdList.CreateUnorderedAccessView( TextureRHI, FRHIViewDesc::CreateTextureUAV() .SetDimensionFromTexture(TextureRHI) .SetMipLevel(Mip));
36   Объявляет — ValueType ZerosValue;
37   Вызывает FMemory::Memset(&ZerosValue, 0, sizeof(ZerosValue))
38   Вызывает (RHICmdList.*ClearPtr)(MipUAV, ZerosValue)
41 Объявляет — auto VerifyMip = [&](void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex, bool bShouldBeZero) { uint32 BytesPerPixel = GPixelFormats[TextureRHI->GetFormat()].BlockBytes; uint32 NumBytes = Width * Height * BytesPerPixel; check(NumBytes % NumTestBytes == 0); // This is the specific mip we're targeting. // Verify the mip entirely matches the clear value. for (uint32 Y = 0; Y < MipHeight; ++Y) { uint8* Row = ((uint8*)Ptr) + (Y * Width * BytesPerPixel); // Verify row within mip stride bounds matches the expected clear value for (uint32 X = 0; X < MipWidth; ++X) { uint8* Pixel = Row + X * BytesPerPixel; if (bShouldBeZero) { if (!IsZeroMem(Pixel, NumTestBytes)) return false; } else { if (FMemory::Memcmp(Pixel, TestValue, NumTestBytes) != 0) return false; } } } return true; };
75 Объявляет — auto VerifyMipIsZero = [&](void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex) { return VerifyMip(Ptr, MipWidth, MipHeight, Width, Height, CurrentMipIndex, CurrentSliceIndex, true); };
80 Вызывает RHICmdList.Transition(FRHITransitionInfo(TextureRHI, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
81 Записывает в bResult0 значение VerifyTextureContents(*FString::Printf(TEXT("%s - clear whole resource to zero"), *TestName), RHICmdList, TextureRHI, VerifyMipIsZero)
85 Вызывает RHICmdList.Transition(FRHITransitionInfo(TextureRHI, ERHIAccess::CopySrc, ERHIAccess::UAVCompute))
86 Объявляет — FUnorderedAccessViewRHIRef SpecificMipUAV = RHICmdList.CreateUnorderedAccessView( TextureRHI, FRHIViewDesc::CreateTextureUAV() .SetDimensionFromTexture(TextureRHI) .SetMipLevel(MipIndex));
91 Вызывает (RHICmdList.*ClearPtr)(SpecificMipUAV, ClearValue)
93 Вызывает RHICmdList.Transition(FRHITransitionInfo(TextureRHI, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
94 Записывает в bResult1 значение VerifyTextureContents(*FString::Printf(TEXT("%s - clear mip %d to (%s)"), *TestName, MipIndex, *ClearValueToString(ClearValue)), RHICmdList, TextureRHI, [&](void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex) { return VerifyMip(Ptr, MipWidth, MipHeight, Width, Height, CurrentMipIndex, CurrentSliceIndex, CurrentMipIndex != MipIndex); })
101 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
103 Возвращает bResult0 && bResult1
```

<a id="sym-816520"></a>

## FRHITextureTests::RunTest_UAVClear_Texture::__anonf59ecf4d0102

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 42 · function

```
FRHITextureTests::RunTest_UAVClear_Texture::__anonf59ecf4d0102(void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex, bool bShouldBeZero)
```

Лямбда AST · строки 42–73

```
41 Захват лямбды — [&]
43 Объявляет — uint32 BytesPerPixel = GPixelFormats[TextureRHI->GetFormat()].BlockBytes;
44 Объявляет — uint32 NumBytes = Width * Height * BytesPerPixel;
45 Вызывает check(NumBytes % NumTestBytes == 0)
50 Цикл — for (uint32 Y = 0; Y < MipHeight; ++Y)
52   Объявляет — uint8* Row = ((uint8*)Ptr) + (Y * Width * BytesPerPixel);
55   Цикл — for (uint32 X = 0; X < MipWidth; ++X)
57     Объявляет — uint8* Pixel = Row + X * BytesPerPixel;
59     Если (bShouldBeZero)
61       Если (!IsZeroMem(Pixel, NumTestBytes))
62         Возвращает false
64     Иначе
66       Если (FMemory::Memcmp(Pixel, TestValue, NumTestBytes) != 0)
67         Возвращает false
72 Возвращает true
```

<a id="sym-816521"></a>

## FRHITextureTests::RunTest_UAVClear_Texture::__anonf59ecf4d0202

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 76 · function

```
FRHITextureTests::RunTest_UAVClear_Texture::__anonf59ecf4d0202(void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [&]
77 Возвращает VerifyMip(Ptr, MipWidth, MipHeight, Width, Height, CurrentMipIndex, CurrentSliceIndex, true)
```

<a id="sym-816522"></a>

## FRHITextureTests::RunTest_UAVClear_Texture::__anonf59ecf4d0302

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 96 · function

```
FRHITextureTests::RunTest_UAVClear_Texture::__anonf59ecf4d0302(void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&]
97 Возвращает VerifyMip(Ptr, MipWidth, MipHeight, Width, Height, CurrentMipIndex, CurrentSliceIndex, CurrentMipIndex != MipIndex)
```

<a id="sym-816523"></a>

## FRHITextureTests::Test_RHIClearUAV_Texture2D_WithParams

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 107 · function

```
bool FRHITextureTests::Test_RHIClearUAV_Texture2D_WithParams(FRHICommandListImmediate & RHICmdList,uint32 NumMips,uint32 NumSlices,uint32 Width,uint32 Height,EPixelFormat Format,const ValueType & ClearValue,void (FRHIComputeCommandList::* ClearPtr)(FRHIUnorderedAccessView *,ValueType const &),const uint8 (& TestValue)[NumTestBytes])
```

AST · строки 107–131

```
109 Объявляет — bool bResult = true;
110 Объявляет — FString TestName = FString::Printf(TEXT("Test_RHIClearUAV_Texture2D (%dx%d, %d Slice(s), %d Mip(s)) - %s"), Width, Height, NumMips, NumSlices, *ClearValueToString(ClearValue));
113 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc(*TestName, (NumSlices == 1) ? ETextureDimension::Texture2D : ETextureDimension::Texture2DArray) .SetFormat(Format) .SetExtent(Width, Height) .SetArraySize(NumSlices) .SetNumMips(NumMips) .SetFlags(ETextureCreateFlags::UAV | ETextureCreateFlags::ShaderResource);
121 Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
123 Цикл — for (uint32 Mip = 0; Mip < NumMips; ++Mip)
125   Вызывает RUN_TEST(RunTest_UAVClear_Texture(RHICmdList, *TestName, Texture.GetReference(), Mip, ClearValue, ClearPtr, TestValue))
128 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
130 Возвращает bResult
```

<a id="sym-816524"></a>

## FRHITextureTests::Test_RHIClearUAV_Texture2D_Impl

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 134 · function

```
bool FRHITextureTests::Test_RHIClearUAV_Texture2D_Impl(FRHICommandListImmediate & RHICmdList,EPixelFormat Format,const ValueType & ClearValue,void (FRHIComputeCommandList::* ClearPtr)(FRHIUnorderedAccessView *,ValueType const &),const uint8 (& TestValue)[NumTestBytes])
```

AST · строки 134–165

```
136 Объявляет — bool bResult = true;
139 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 1, 1, 32, 32, Format, ClearValue, ClearPtr, TestValue))
140 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 1, 4, 32, 32, Format, ClearValue, ClearPtr, TestValue))
143 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 4, 1, 32, 32, Format, ClearValue, ClearPtr, TestValue))
144 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 4, 4, 32, 32, Format, ClearValue, ClearPtr, TestValue))
147 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 1, 1, 16, 32, Format, ClearValue, ClearPtr, TestValue))
148 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 1, 1, 32, 16, Format, ClearValue, ClearPtr, TestValue))
149 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 1, 4, 16, 32, Format, ClearValue, ClearPtr, TestValue))
150 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 1, 4, 32, 16, Format, ClearValue, ClearPtr, TestValue))
153 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 4, 1, 16, 32, Format, ClearValue, ClearPtr, TestValue))
154 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 4, 1, 32, 16, Format, ClearValue, ClearPtr, TestValue))
155 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 4, 4, 16, 32, Format, ClearValue, ClearPtr, TestValue))
156 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 4, 4, 32, 16, Format, ClearValue, ClearPtr, TestValue))
159 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 4, 1, 17, 23, Format, ClearValue, ClearPtr, TestValue))
160 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 4, 1, 23, 17, Format, ClearValue, ClearPtr, TestValue))
161 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 4, 4, 17, 23, Format, ClearValue, ClearPtr, TestValue))
162 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_WithParams(RHICmdList, 4, 4, 23, 17, Format, ClearValue, ClearPtr, TestValue))
164 Возвращает bResult
```

<a id="sym-816525"></a>

## FRHITextureTests::Test_RHIClearUAV_Texture2D

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 167 · function

```
bool FRHITextureTests::Test_RHIClearUAV_Texture2D(FRHICommandListImmediate & RHICmdList)
```

AST · строки 167–183

```
169 Объявляет — bool bResult = true;
176 Объявляет — const FVector4f ClearValueFloat(0.2345f, 0.8499f, 0.417f, 0.00145f);
177 Объявляет — const FUintVector4 ClearValueUint32(0x01234567, 0x89abcdef, 0x8899aabb, 0xccddeeff);
179 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_Impl(RHICmdList, PF_FloatRGBA, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0x81, 0x33, 0xcc, 0x3a, 0xac, 0x36, 0xf0, 0x15 }))
180 Вызывает RUN_TEST(Test_RHIClearUAV_Texture2D_Impl(RHICmdList, PF_R32_UINT, ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01 }))
182 Возвращает bResult
```

<a id="sym-816526"></a>

## FRHITextureTests::Test_RHIClearUAV_Texture3D_WithParams

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 186 · function

```
bool FRHITextureTests::Test_RHIClearUAV_Texture3D_WithParams(FRHICommandListImmediate & RHICmdList,uint32 NumMips,uint32 Width,uint32 Height,uint32 Depth,EPixelFormat Format,const ValueType & ClearValue,void (FRHIComputeCommandList::* ClearPtr)(FRHIUnorderedAccessView *,ValueType const &),const uint8 (& TestValue)[NumTestBytes])
```

AST · строки 186–208

```
188 Объявляет — FString TestName = FString::Printf(TEXT("Test_RHIClearUAVUint_Texture3D (%dx%dx%d, %d Mip(s))"), Width, Height, Depth, NumMips);
190 Объявляет — bool bResult = true;
193 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create3D(*TestName, Width, Height, Depth, Format) .SetNumMips(NumMips) .SetFlags(ETextureCreateFlags::UAV | ETextureCreateFlags::ShaderResource);
198 Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
200 Цикл — for (uint32 Mip = 0; Mip < NumMips; ++Mip)
202   Вызывает RUN_TEST(RunTest_UAVClear_Texture(RHICmdList, *TestName, Texture.GetReference(), Mip, ClearValue, ClearPtr, TestValue))
205 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
207 Возвращает bResult
```

<a id="sym-816527"></a>

## FRHITextureTests::Test_RHIClearUAV_Texture3D_Impl

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 211 · function

```
bool FRHITextureTests::Test_RHIClearUAV_Texture3D_Impl(FRHICommandListImmediate & RHICmdList,EPixelFormat Format,const ValueType & ClearValue,void (FRHIComputeCommandList::* ClearPtr)(FRHIUnorderedAccessView *,ValueType const &),const uint8 (& TestValue)[NumTestBytes])
```

AST · строки 211–237

```
213 Объявляет — bool bResult = true;
216 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_WithParams(RHICmdList, 1, 32, 32, 32, Format, ClearValue, ClearPtr, TestValue))
219 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_WithParams(RHICmdList, 4, 32, 32, 32, Format, ClearValue, ClearPtr, TestValue))
222 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_WithParams(RHICmdList, 1, 16, 16, 32, Format, ClearValue, ClearPtr, TestValue))
223 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_WithParams(RHICmdList, 1, 16, 32, 16, Format, ClearValue, ClearPtr, TestValue))
224 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_WithParams(RHICmdList, 1, 32, 16, 16, Format, ClearValue, ClearPtr, TestValue))
227 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_WithParams(RHICmdList, 4, 16, 16, 32, Format, ClearValue, ClearPtr, TestValue))
228 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_WithParams(RHICmdList, 4, 16, 32, 16, Format, ClearValue, ClearPtr, TestValue))
229 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_WithParams(RHICmdList, 4, 32, 16, 16, Format, ClearValue, ClearPtr, TestValue))
232 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_WithParams(RHICmdList, 4, 17, 23, 29, Format, ClearValue, ClearPtr, TestValue))
233 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_WithParams(RHICmdList, 4, 29, 17, 23, Format, ClearValue, ClearPtr, TestValue))
234 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_WithParams(RHICmdList, 4, 23, 29, 17, Format, ClearValue, ClearPtr, TestValue))
236 Возвращает bResult
```

<a id="sym-816528"></a>

## FRHITextureTests::Test_RHIClearUAV_Texture3D

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 239 · function

```
bool FRHITextureTests::Test_RHIClearUAV_Texture3D(FRHICommandListImmediate & RHICmdList)
```

AST · строки 239–255

```
241 Объявляет — bool bResult = true;
248 Объявляет — const FVector4f ClearValueFloat(0.2345f, 0.8499f, 0.417f, 0.00145f);
249 Объявляет — const FUintVector4 ClearValueUint32(0x01234567, 0x89abcdef, 0x8899aabb, 0xccddeeff);
251 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_Impl(RHICmdList, PF_FloatRGBA, ClearValueFloat, &FRHICommandListImmediate::ClearUAVFloat, { 0x81, 0x33, 0xcc, 0x3a, 0xac, 0x36, 0xf0, 0x15 }))
252 Вызывает RUN_TEST(Test_RHIClearUAV_Texture3D_Impl(RHICmdList, PF_R32_UINT, ClearValueUint32, &FRHICommandListImmediate::ClearUAVUint, { 0x67, 0x45, 0x23, 0x01 }))
254 Возвращает bResult
```

<a id="sym-816529"></a>

## FRHITextureTests::Test_RHIFormat_WithParams

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 257 · function

```
bool FRHITextureTests::Test_RHIFormat_WithParams(FRHICommandListImmediate & RHICmdList,EPixelFormat ResourceFormat,EPixelFormat SRVFormat,EPixelFormat UAVFormat,ETextureCreateFlags Flags)
```

AST · строки 257–302

```
259 Объявляет — const uint32 Width = 32;
260 Объявляет — const uint32 Height = 32;
262 Объявляет — bool bResult = true;
263 Объявляет — FString TestName = FString::Printf(TEXT("Test_RHIFormat (%s, %s, %s, %lld)"), GPixelFormats[ResourceFormat].Name, GPixelFormats[SRVFormat].Name, GPixelFormats[UAVFormat].Name, EnumToUnderlyingType(Flags));
265 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(*TestName, Width, Height, ResourceFormat) .SetFlags(Flags);
269 Если (ResourceFormat != SRVFormat && SRVFormat != PF_Unknown)
271   Вызывает Desc.AddAliasbleFormat(SRVFormat)
274 Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
275 Записывает в bResult значение (Texture != nullptr)
277 Если (Texture && SRVFormat != PF_Unknown)
279   Объявляет — FShaderResourceViewRHIRef SRV = RHICmdList.CreateShaderResourceView( Texture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(Texture) .SetFormat(SRVFormat) .SetMipRange(0, 1));
285   Записывает в bResult значение (SRV != nullptr)
289 Если (Texture && UAVFormat != PF_Unknown)
294 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
296 Если (bResult)
298   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"%ls\"", *TestName)
301 Возвращает bResult
```

<a id="sym-816530"></a>

## FRHITextureTests::Test_RHIFormat_RenderTargetFormat

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 304 · function

```
bool FRHITextureTests::Test_RHIFormat_RenderTargetFormat(FRHICommandListImmediate & RHICmdList,EPixelFormat Format,bool bAllowUAV)
```

AST · строки 304–322

```
306 Объявляет — bool bResult = true;
307 Если (EnumHasAnyFlags(GPixelFormats[Format].Capabilities, EPixelFormatCapabilities::RenderTarget))
309   Вызывает RUN_TEST(Test_RHIFormat_WithParams(RHICmdList, Format, PF_Unknown, PF_Unknown, TexCreate_RenderTargetable))
310   Вызывает RUN_TEST(Test_RHIFormat_WithParams(RHICmdList, Format, Format, PF_Unknown, TexCreate_RenderTargetable | TexCreate_ShaderResource))
311   Если (bAllowUAV)
313     Вызывает RUN_TEST(Test_RHIFormat_WithParams(RHICmdList, Format, PF_Unknown, Format, TexCreate_RenderTargetable | TexCreate_UAV))
314     Вызывает RUN_TEST(Test_RHIFormat_WithParams(RHICmdList, Format, Format, Format, TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_UAV))
317 Иначе
319   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Skipping test for lack of format support. \"Test_RHIFormat_RenderTargetFormat (%ls)\"", GPixelFormats[Format].Name)
321 Возвращает bResult
```

<a id="sym-816531"></a>

## FRHITextureTests::Test_RHIFormat_DepthFormat

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 324 · function

```
bool FRHITextureTests::Test_RHIFormat_DepthFormat(FRHICommandListImmediate & RHICmdList,EPixelFormat ResourceFormat)
```

AST · строки 324–342

```
326 Объявляет — bool bResult = true;
327 Если (EnumHasAnyFlags(GPixelFormats[ResourceFormat].Capabilities, EPixelFormatCapabilities::DepthStencil))
329   Вызывает RUN_TEST(Test_RHIFormat_WithParams(RHICmdList, ResourceFormat, PF_Unknown, PF_Unknown, TexCreate_DepthStencilTargetable))
330   Вызывает RUN_TEST(Test_RHIFormat_WithParams(RHICmdList, ResourceFormat, ResourceFormat, PF_Unknown, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource))
332   Если (ResourceFormat == PF_DepthStencil)
334     Вызывает RUN_TEST(Test_RHIFormat_WithParams(RHICmdList, ResourceFormat, PF_X24_G8, PF_Unknown, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource))
337 Иначе
339   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Skipping test for lack of format support. \"Test_RHIFormat_DepthFormat (%ls)\"", GPixelFormats[ResourceFormat].Name)
341 Возвращает bResult
```

<a id="sym-816532"></a>

## FRHITextureTests::Test_RHIFormats

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 344 · function

```
bool FRHITextureTests::Test_RHIFormats(FRHICommandListImmediate & RHICmdList)
```

AST · строки 344–355

```
346 Объявляет — bool bResult = true;
347 Вызывает RUN_TEST(Test_RHIFormat_RenderTargetFormat(RHICmdList, PF_R32_FLOAT, true))
349 Вызывает RUN_TEST(Test_RHIFormat_DepthFormat(RHICmdList, PF_DepthStencil))
350 Вызывает RUN_TEST(Test_RHIFormat_DepthFormat(RHICmdList, PF_ShadowDepth))
351 Вызывает RUN_TEST(Test_RHIFormat_DepthFormat(RHICmdList, PF_R32_FLOAT))
352 Вызывает RUN_TEST(Test_RHIFormat_DepthFormat(RHICmdList, PF_D24))
354 Возвращает bResult
```

<a id="sym-816533"></a>

## FRHITextureTests::FillValues

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 358 · function

```
void FRHITextureTests::FillValues(uint32 NumComponents,uint32 Width,uint32 Height,T * Values)
```

AST · строки 358–372

```
360 Объявляет — uint32 index = 0;
361 Цикл — for (uint32 Y = 0; Y < Height; Y++)
363   Цикл — for (uint32 X = 0; X < Width; X++)
365     Цикл — for (uint32 Component = 0; Component < NumComponents; Component++)
367       Записывает в Values[index] значение float(index) / (float)(NumComponents * Width * Height)
368       Операция — index++
```

<a id="sym-816534"></a>

## FRHITextureTests::FillValues

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 375 · function

```
void FRHITextureTests::FillValues(uint32 NumComponents,uint32 Width,uint32 Height,T * Values)
```

AST · строки 375–397

```
377 Операция — static_assert(std::is_integral<T>::value, "Integral required.");
378 Объявляет — uint64 index = 0;
379 Объявляет — uint64 Value = 0;
380 Объявляет — const T MinInt = T(1) << (sizeof(T) * 8 - 1);
381 Цикл — for (uint32 Y = 0; Y < Height; Y++)
383   Цикл — for (uint32 X = 0; X < Width; X++)
385     Цикл — for (uint32 Component = 0; Component < NumComponents; Component++)
389       Если (T(Value) == MinInt)
391         Операция — Value++
393       Записывает в Values[index++] значение T(Value++)
```

<a id="sym-816535"></a>

## FRHITextureTests::FillValues

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 400 · function

```
void FRHITextureTests::FillValues(uint32 NumComponents,uint32 Width,uint32 Height,T * Values)
```

AST · строки 400–417

```
402 Объявляет — uint32 ValueIndex = 0;
403 Объявляет — uint32 ComponentIndex = 0;
404 Цикл — for (uint32 Y = 0; Y < Height; Y++)
406   Цикл — for (uint32 X = 0; X < Width; X++)
408     Объявляет — FLinearColor Color;
409     Записывает в Color.R значение float(ComponentIndex++ % (1 << 11)) / (float)(1 << 11)
410     Записывает в Color.G значение float(ComponentIndex++ % (1 << 11)) / (float)(1 << 11)
411     Записывает в Color.B значение float(ComponentIndex++ % (1 << 11)) / (float)(1 << 11)
412     Записывает в Color.A значение 0.0f
413     Записывает в Values[ValueIndex] значение T(Color)
414     Операция — ValueIndex++
```

<a id="sym-816536"></a>

## FRHITextureTests::FDataSource::FillSourceData

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 425 · function

```
void FRHITextureTests::FDataSource::FillSourceData(uint32 Width,uint32 Height,uint8 * OutSourceData)
```

AST · строки 425–428

```
427 Вызывает FillValues(NumComponents, Width, Height, (T*)OutSourceData)
```

<a id="sym-816537"></a>

## FRHITextureTests::GetName

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 468 · function

```
const TCHAR * FRHITextureTests::GetName(ETextureUpdateType UpdateType)
```

AST · строки 468–480

```
470 Выбор ветви — switch (UpdateType)
472   Ветка ETextureUpdateType::Texture2D
473     Возвращает TEXT("Texture2D")
474   Ветка ETextureUpdateType::TextureFromBuffer
475     Возвращает TEXT("TextureFromBuffer")
476   Ветка ETextureUpdateType::Texture3D
477     Возвращает TEXT("Texture3D")
479 Возвращает TEXT("")
```

<a id="sym-816538"></a>

## FRHITextureTests::Test_UpdateTexture_Impl

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 483 · function

```
bool FRHITextureTests::Test_UpdateTexture_Impl(FRHICommandListImmediate & RHICmdList,FString TestName,FRHITexture * Texture,const FUpdateTextureRegion2D & Region,uint32 SourceSize,uint32 SourcePitch,const uint8 * SourceData,const uint8 * ZeroData,ETextureUpdateType UpdateType)
```

AST · строки 483–586

```
485 Объявляет — bool bResult = true;
487 Объявляет — auto VerifyMip = [&](void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex, bool bAlwaysZero) { uint32 BytesPerPixel = GPixelFormats[Texture->GetFormat()].BlockBytes; check(CurrentMipIndex == 0); check(BytesPerPixel == SourceType::ElementSize); for (uint32 Y = 0; Y < MipHeight; ++Y) { uint8* Row = ((uint8*)Ptr) + (Y * Width * BytesPerPixel); // Verify row within mip stride bounds matches the expected value for (uint32 X = 0; X < MipWidth; ++X) { uint8* Pixel = Row + X * BytesPerPixel; bool bShouldBeZero = bAlwaysZero || X < Region.DestX || Y < Region.DestY || X >= (Region.DestX + Region.Width) || Y >= (Region.DestY + Region.Height); if (bShouldBeZero) { if (!IsZeroMem(Pixel, BytesPerPixel)) return false; } else { const uint8* TestPixel = SourceData + (Region.SrcX + X - Region.DestX) * BytesPerPixel + (Region.SrcY + Y - Region.DestY) * SourcePitch; if (FMemory::Memcmp(Pixel, TestPixel, BytesPerPixel) != 0) return false; } } } return true; };
520 Вызывает RHICmdList.Transition(FRHITransitionInfo(Texture, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
523 Если (UpdateType == ETextureUpdateType::Texture3D)
525   Цикл — for (uint32 DepthSlice = 0; DepthSlice < Texture->GetSizeZ(); ++DepthSlice)
527     Объявляет — FUpdateTextureRegion3D ZeroRegion = { 0, 0, DepthSlice, 0, 0, 0, Texture->GetSizeX(), Texture->GetSizeY(), 1 };
528     Вызывает RHICmdList.UpdateTexture3D(Texture, 0, ZeroRegion, SourcePitch, SourcePitch * ZeroRegion.Height, ZeroData)
531 Иначе
533   Объявляет — FUpdateTextureRegion2D ZeroRegion = { 0, 0, 0, 0, Texture->GetSizeX(), Texture->GetSizeY() };
534   Вызывает RHICmdList.UpdateTexture2D(Texture, 0, ZeroRegion, SourcePitch, ZeroData)
537 Вызывает RHICmdList.Transition(FRHITransitionInfo(Texture, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
539 Обновляет bResult операцией &= с VerifyTextureContents(*FString::Printf(TEXT("%s - clear whole resource to zero"), *TestName), RHICmdList, Texture, [&](void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex) { return VerifyMip(Ptr, MipWidth, MipHeight, Width, Height, CurrentMipIndex, CurrentSliceIndex, true); })
545 Если (UpdateType == ETextureUpdateType::Texture2D)
547   Вызывает RHICmdList.UpdateTexture2D(Texture, 0, Region, SourcePitch, SourceData)
549 Иначе
549   Если (UpdateType == ETextureUpdateType::TextureFromBuffer)
551     Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("SourceUpdateBuffer"), SourceSize, SourceType::ElementSize, EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Static | EBufferUsageFlags::KeepCPUAccessible) .SetInitialState(ERHIAccess::SRVCompute) .SetInitActionInitializer();
556     Объявляет — FRHIBufferInitializer Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
557     Вызывает Initializer.WriteData(SourceData, SourceSize)
558     Объявляет — FBufferRHIRef Buffer = Initializer.Finalize();
560     Вызывает RHICmdList.UpdateFromBufferTexture2D(Texture, 0, Region, SourcePitch, Buffer, 0)
562   Иначе
564     Вызывает check(UpdateType == ETextureUpdateType::Texture3D)
566     Цикл — for (uint32 DepthSlice = 0; DepthSlice < Texture->GetSizeZ(); ++DepthSlice)
568       Объявляет — FUpdateTextureRegion3D Region3D = { Region.DestX, Region.DestY, DepthSlice, Region.SrcX, Region.SrcY, 0, Region.Width, Region.Height, 1 };
569       Вызывает RHICmdList.UpdateTexture3D(Texture, 0, Region3D, SourcePitch, SourcePitch * Texture->GetSizeY(), SourceData)
575 Вызывает RHICmdList.Transition(FRHITransitionInfo(Texture, ERHIAccess::Unknown, ERHIAccess::CopySrc))
577 Обновляет bResult операцией &= с VerifyTextureContents(*FString::Printf(TEXT("%s - update (%d,%d -> %d,%d)"), *TestName, Region.SrcX, Region.SrcY, Region.DestX, Region.DestY), RHICmdList, Texture, [&](void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex) { return VerifyMip(Ptr, MipWidth, MipHeight, Width, Height, CurrentMipIndex, CurrentSliceIndex, false); })
583 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
585 Возвращает bResult
```

<a id="sym-816539"></a>

## FRHITextureTests::Test_UpdateTexture_Impl::__anonf59ecf4d0402

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 488 · function

```
FRHITextureTests::Test_UpdateTexture_Impl::__anonf59ecf4d0402(void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex, bool bAlwaysZero)
```

Лямбда AST · строки 488–518

```
487 Захват лямбды — [&]
489 Объявляет — uint32 BytesPerPixel = GPixelFormats[Texture->GetFormat()].BlockBytes;
490 Вызывает check(CurrentMipIndex == 0)
491 Вызывает check(BytesPerPixel == SourceType::ElementSize)
493 Цикл — for (uint32 Y = 0; Y < MipHeight; ++Y)
495   Объявляет — uint8* Row = ((uint8*)Ptr) + (Y * Width * BytesPerPixel);
498   Цикл — for (uint32 X = 0; X < MipWidth; ++X)
500     Объявляет — uint8* Pixel = Row + X * BytesPerPixel;
502     Объявляет — bool bShouldBeZero = bAlwaysZero || X < Region.DestX || Y < Region.DestY || X >= (Region.DestX + Region.Width) || Y >= (Region.DestY + Region.Height);
503     Если (bShouldBeZero)
505       Если (!IsZeroMem(Pixel, BytesPerPixel))
506         Возвращает false
508     Иначе
510       Объявляет — const uint8* TestPixel = SourceData + (Region.SrcX + X - Region.DestX) * BytesPerPixel + (Region.SrcY + Y - Region.DestY) * SourcePitch;
511       Если (FMemory::Memcmp(Pixel, TestPixel, BytesPerPixel) != 0)
512         Возвращает false
517 Возвращает true
```

<a id="sym-816540"></a>

## FRHITextureTests::Test_UpdateTexture_Impl::__anonf59ecf4d0502

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 541 · function

```
FRHITextureTests::Test_UpdateTexture_Impl::__anonf59ecf4d0502(void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex)
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — [&]
542 Возвращает VerifyMip(Ptr, MipWidth, MipHeight, Width, Height, CurrentMipIndex, CurrentSliceIndex, true)
```

<a id="sym-816541"></a>

## FRHITextureTests::Test_UpdateTexture_Impl::__anonf59ecf4d0602

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 579 · function

```
FRHITextureTests::Test_UpdateTexture_Impl::__anonf59ecf4d0602(void* Ptr, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 CurrentMipIndex, uint32 CurrentSliceIndex)
```

Лямбда AST · строки 579–581

```
578 Захват лямбды — [&]
580 Возвращает VerifyMip(Ptr, MipWidth, MipHeight, Width, Height, CurrentMipIndex, CurrentSliceIndex, false)
```

<a id="sym-816542"></a>

## FRHITextureTests::Test_UpdateTexture_Impl

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 589 · function

```
bool FRHITextureTests::Test_UpdateTexture_Impl(FRHICommandListImmediate & RHICmdList,EPixelFormat Format,ETextureUpdateType UpdateType)
```

AST · строки 589–692

```
591 Объявляет — const uint32 TextureWidth = 128;
592 Объявляет — const uint32 TextureHeight = 128;
593 Объявляет — const uint32 SrcDataWidth = 128;
594 Объявляет — const uint32 SrcDataHeight = 128;
595 Объявляет — const uint32 UpdateWidth = 64;
596 Объявляет — const uint32 UpdateHeight = 64;
597 Объявляет — const uint32 UpdateDataPitch = SrcDataWidth * SourceType::ElementSize;
598 Объявляет — const uint32 SrcDataSize = SrcDataWidth * SrcDataHeight * SourceType::ElementSize;
599 Объявляет — uint8* UpdateData;
600 Объявляет — uint8* ZeroData;
602 Объявляет — FConcurrentLinearBulkObjectAllocator Allocator;
603 Записывает в UpdateData значение Allocator.MallocArray<uint8>(SrcDataSize)
604 Записывает в ZeroData значение Allocator.MallocArray<uint8>(SrcDataSize)
605 Вызывает SourceType::FillSourceData(SrcDataWidth, SrcDataHeight, UpdateData)
606 Вызывает FMemory::Memset(ZeroData, 0, SrcDataSize)
608 Объявляет — bool bResult = true;
609 Объявляет — FString TestName = FString::Printf(TEXT("Test_UpdateTexture (%s) (%s)"), GPixelFormats[Format].Name, GetName(UpdateType));
611 Если (!GPixelFormats[Format].Supported)
613   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test skipped (format not supported). \"%ls\"", *TestName)
614   Возвращает true
616 Объявляет — FRHITextureCreateDesc Desc;
618 Если (UpdateType == ETextureUpdateType::Texture3D)
620   Объявляет — const int32 TextureDepth = 4;
622   Если (!UE::PixelFormat::HasCapabilities(Format, EPixelFormatCapabilities::Texture3D))
624     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test skipped (format not supported as Texture3D). \"%ls\"", *TestName)
625     Возвращает true
628   Записывает в Desc значение FRHITextureCreateDesc::Create3D(*TestName, FIntVector(TextureWidth, TextureHeight, TextureDepth), Format)
630 Иначе
632   Если (!UE::PixelFormat::HasCapabilities(Format, EPixelFormatCapabilities::Texture2D))
634     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test skipped (format not supported as Texture2D). \"%ls\"", *TestName)
635     Возвращает true
638   Записывает в Desc значение FRHITextureCreateDesc::Create2D(*TestName, TextureWidth, TextureHeight, Format)
641 Вызывает Desc.SetFlags(ETextureCreateFlags::ShaderResource)
643 Объявляет — FTextureRHIRef Texture = RHICmdList.CreateTexture(Desc);
644 Если (Texture == nullptr)
646   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test failed (couldn't create texture). \"%ls\"", *TestName)
647   Возвращает false
650 Объявляет — auto AxisSlotToCoord = [](uint32 Slot, uint32 TextureSize, uint32 UpdateSize) -> uint32 { switch (Slot) { default: checkNoEntry(); case 0: return 0; case 1: return (TextureSize / 2) - (UpdateSize / 2); case 2: return TextureSize - UpdateSize; } };
661 Объявляет — FUpdateTextureRegion2D Region(0, 0, 0, 0, UpdateWidth, UpdateHeight);
663 Цикл — for (uint32 DestRow = 0; DestRow < 3; DestRow++)
665   Записывает в Region.DestY значение AxisSlotToCoord(DestRow, TextureHeight, UpdateHeight)
666   Цикл — for (uint32 DestColumn = 0; DestColumn < 3; DestColumn++)
668     Записывает в Region.DestX значение AxisSlotToCoord(DestColumn, TextureWidth, UpdateWidth)
669     Обновляет bResult операцией &= с Test_UpdateTexture_Impl<SourceType>(RHICmdList, TestName, Texture, Region, SrcDataSize, UpdateDataPitch, UpdateData, ZeroData, UpdateType)
674 Если (UpdateType == ETextureUpdateType::Texture2D)
676   Записывает в Region значение FUpdateTextureRegion2D(0, 0, 0, 0, UpdateWidth, UpdateHeight)
679   Цикл — for (uint32 SrcRow = 0; SrcRow < 3; SrcRow++)
681     Записывает в Region.SrcY значение AxisSlotToCoord(SrcRow, SrcDataHeight, UpdateHeight)
682     Цикл — for (uint32 SrcColumn = 0; SrcColumn < 3; SrcColumn++)
684       Записывает в Region.SrcX значение AxisSlotToCoord(SrcColumn, SrcDataWidth, UpdateWidth)
685       Обновляет bResult операцией &= с Test_UpdateTexture_Impl<SourceType>(RHICmdList, TestName, Texture, Region, SrcDataSize, UpdateDataPitch, UpdateData, ZeroData, UpdateType)
691 Возвращает bResult
```

<a id="sym-816543"></a>

## FRHITextureTests::Test_UpdateTexture_Impl::__anonf59ecf4d0702

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 651 · function

```
uint32 FRHITextureTests::Test_UpdateTexture_Impl::__anonf59ecf4d0702(uint32 Slot, uint32 TextureSize, uint32 UpdateSize)
```

Лямбда AST · строки 651–659

```
650 Захват лямбды — []
652 Выбор ветви — switch (Slot)
654   Ветка default
654     Вызывает checkNoEntry()
655   Ветка 0
655     Возвращает 0
656   Ветка 1
656     Возвращает (TextureSize / 2) - (UpdateSize / 2)
657   Ветка 2
657     Возвращает TextureSize - UpdateSize
```

<a id="sym-816544"></a>

## FRHITextureTests::Test_UpdateTexture_Impl

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 694 · function

```
bool FRHITextureTests::Test_UpdateTexture_Impl(FRHICommandListImmediate & RHICmdList,ETextureUpdateType UpdateType)
```

AST · строки 694–856

```
696 Объявляет — bool bResult = true;
697 Объявляет — auto RunTestOnFormat = [&](EPixelFormat Format) { switch (Format) { default: checkNoEntry(); case PF_Unknown: case PF_DXT1: case PF_DXT3: case PF_DXT5: case PF_UYVY: case PF_DepthStencil: case PF_ShadowDepth: case PF_D24: case PF_BC5: case PF_A1: case PF_PVRTC2: case PF_PVRTC4: case PF_BC4: case PF_ATC_RGB: case PF_ATC_RGBA_E: case PF_ATC_RGBA_I: case PF_X24_G8: case PF_ETC1: case PF_ETC2_RGB: case PF_ETC2_RGBA: case PF_ASTC_4x4: case PF_ASTC_6x6: case PF_ASTC_8x8: case PF_ASTC_10x10: case PF_ASTC_12x12: case PF_BC6H: case PF_BC7: case PF_XGXR8: case PF_PLATFORM_HDR_0: case PF_PLATFORM_HDR_1: case PF_PLATFORM_HDR_2: case PF_NV12: case PF_ETC2_R11_EAC: case PF_ETC2_RG11_EAC: case PF_ASTC_4x4_HDR: case PF_ASTC_6x6_HDR: case PF_ASTC_8x8_HDR: case PF_ASTC_10x10_HDR: case PF_ASTC_12x12_HDR: case PF_R32G32B32F: case PF_R32G32B32_UINT: case PF_R32G32B32_SINT: case PF_R9G9B9EXP5: case PF_ASTC_4x4_NORM_RG: case PF_ASTC_6x6_NORM_RG: case PF_ASTC_8x8_NORM_RG: case PF_ASTC_10x10_NORM_RG: case PF_ASTC_12x12_NORM_RG: case PF_P010: break; case PF_G8: case PF_A8: case PF_L8: case PF_R8: RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x1>(RHICmdList, Format, UpdateType)); break; case PF_R8_UINT: case PF_R8_SINT: RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x1UInt>(RHICmdList, Format, UpdateType)); break; case PF_V8U8: case PF_R8G8: RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x2>(RHICmdList, Format, UpdateType)); break; case PF_R8G8_UINT: RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x2UInt>(RHICmdList, Format, UpdateType)); break; case PF_R8G8B8: RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x3>(RHICmdList, Format, UpdateType)); break; case PF_B8G8R8A8: case PF_R8G8B8A8: case PF_A8R8G8B8: case PF_R8G8B8A8_SNORM: RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x4>(RHICmdList, Format, UpdateType)); break; case PF_R8G8B8A8_UINT: RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x4UInt>(RHICmdList, Format, UpdateType)); break; case PF_G16: case PF_R5G6B5_UNORM: // only for the 16-bit pixel data case PF_B5G5R5A1_UNORM: // only for the 16-bit pixel data RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x1>(RHICmdList, Format, UpdateType)); break; case PF_R16_UINT: case PF_R16_SINT: RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x1UInt>(RHICmdList, Format, UpdateType)); break; case PF_R16F: case PF_R16F_FILTER: RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x1F>(RHICmdList, Format, UpdateType)); break; case PF_G16R16: case PF_G16R16_SNORM: RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x2>(RHICmdList, Format, UpdateType)); break; case PF_R16G16_UINT: case PF_R16G16_SINT: RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x2UInt>(RHICmdList, Format, UpdateType)); break; case PF_G16R16F: case PF_G16R16F_FILTER: RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x2F>(RHICmdList, Format, UpdateType)); break; case PF_A16B16G16R16: case PF_R16G16B16A16_UNORM: case PF_R16G16B16A16_SNORM: RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x4>(RHICmdList, Format, UpdateType)); break; case PF_R16G16B16A16_SINT: case PF_R16G16B16A16_UINT: RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x4UInt>(RHICmdList, Format, UpdateType)); break; case PF_R32_SINT: case PF_R32_UINT: RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x1UInt>(RHICmdList, Format, UpdateType)); break; case PF_R32_FLOAT: RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x1F>(RHICmdList, Format, UpdateType)); break; case PF_G32R32F: RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x2F>(RHICmdList, Format, UpdateType)); break; case PF_R32G32_UINT: RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x2UInt>(RHICmdList, Format, UpdateType)); break; case PF_A32B32G32R32F: RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x4F>(RHICmdList, Format, UpdateType)); break; case PF_R32G32B32A32_UINT: RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x4UInt>(RHICmdList, Format, UpdateType)); break; case PF_R64_UINT: RUN_TEST(Test_UpdateTexture_Impl<FDataSource64x1UInt>(RHICmdList, Format, UpdateType)); break; case PF_FloatRGB: case PF_FloatR11G11B10: RUN_TEST(Test_UpdateTexture_Impl<FDataSource11_11_10F>(RHICmdList, Format, UpdateType)); break; case PF_A2B10G10R10: RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x4>(RHICmdList, Format, UpdateType)); break; case PF_FloatRGBA: RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x4F>(RHICmdList, Format, UpdateType)); break; } };
851 Операция — #define RUN_TEST_ON_FORMAT(Format) RunTestOnFormat(Format);
852 Вызывает FOREACH_ENUM_EPIXELFORMAT_CORE(RUN_TEST_ON_FORMAT)
853 Операция — #undef RUN_TEST_ON_FORMAT
855 Возвращает bResult
```

<a id="sym-816545"></a>

## FRHITextureTests::Test_UpdateTexture_Impl::__anonf59ecf4d0802

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 698 · function

```
FRHITextureTests::Test_UpdateTexture_Impl::__anonf59ecf4d0802(EPixelFormat Format)
```

Лямбда AST · строки 698–850

```
697 Захват лямбды — [&]
699 Выбор ветви — switch (Format)
701   Ветка default
702     Вызывает checkNoEntry()
703   Ветка PF_Unknown
704   Ветка PF_DXT1
705   Ветка PF_DXT3
706   Ветка PF_DXT5
707   Ветка PF_UYVY
708   Ветка PF_DepthStencil
709   Ветка PF_ShadowDepth
710   Ветка PF_D24
711   Ветка PF_BC5
712   Ветка PF_A1
713   Ветка PF_PVRTC2
714   Ветка PF_PVRTC4
715   Ветка PF_BC4
716   Ветка PF_ATC_RGB
717   Ветка PF_ATC_RGBA_E
718   Ветка PF_ATC_RGBA_I
719   Ветка PF_X24_G8
720   Ветка PF_ETC1
721   Ветка PF_ETC2_RGB
722   Ветка PF_ETC2_RGBA
723   Ветка PF_ASTC_4x4
724   Ветка PF_ASTC_6x6
725   Ветка PF_ASTC_8x8
726   Ветка PF_ASTC_10x10
727   Ветка PF_ASTC_12x12
728   Ветка PF_BC6H
729   Ветка PF_BC7
730   Ветка PF_XGXR8
731   Ветка PF_PLATFORM_HDR_0
732   Ветка PF_PLATFORM_HDR_1
733   Ветка PF_PLATFORM_HDR_2
734   Ветка PF_NV12
735   Ветка PF_ETC2_R11_EAC
736   Ветка PF_ETC2_RG11_EAC
737   Ветка PF_ASTC_4x4_HDR
738   Ветка PF_ASTC_6x6_HDR
739   Ветка PF_ASTC_8x8_HDR
740   Ветка PF_ASTC_10x10_HDR
741   Ветка PF_ASTC_12x12_HDR
742   Ветка PF_R32G32B32F
743   Ветка PF_R32G32B32_UINT
744   Ветка PF_R32G32B32_SINT
745   Ветка PF_R9G9B9EXP5
746   Ветка PF_ASTC_4x4_NORM_RG
747   Ветка PF_ASTC_6x6_NORM_RG
748   Ветка PF_ASTC_8x8_NORM_RG
749   Ветка PF_ASTC_10x10_NORM_RG
750   Ветка PF_ASTC_12x12_NORM_RG
751   Ветка PF_P010
752     Выходит из ближайшего цикла или switch — break;
754   Ветка PF_G8
755   Ветка PF_A8
756   Ветка PF_L8
757   Ветка PF_R8
758     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x1>(RHICmdList, Format, UpdateType))
759     Выходит из ближайшего цикла или switch — break;
760   Ветка PF_R8_UINT
761   Ветка PF_R8_SINT
762     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x1UInt>(RHICmdList, Format, UpdateType))
763     Выходит из ближайшего цикла или switch — break;
764   Ветка PF_V8U8
765   Ветка PF_R8G8
766     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x2>(RHICmdList, Format, UpdateType))
767     Выходит из ближайшего цикла или switch — break;
768   Ветка PF_R8G8_UINT
769     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x2UInt>(RHICmdList, Format, UpdateType))
770     Выходит из ближайшего цикла или switch — break;
771   Ветка PF_R8G8B8
772     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x3>(RHICmdList, Format, UpdateType))
773     Выходит из ближайшего цикла или switch — break;
774   Ветка PF_B8G8R8A8
775   Ветка PF_R8G8B8A8
776   Ветка PF_A8R8G8B8
777   Ветка PF_R8G8B8A8_SNORM
778     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x4>(RHICmdList, Format, UpdateType))
779     Выходит из ближайшего цикла или switch — break;
780   Ветка PF_R8G8B8A8_UINT
781     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x4UInt>(RHICmdList, Format, UpdateType))
782     Выходит из ближайшего цикла или switch — break;
783   Ветка PF_G16
784   Ветка PF_R5G6B5_UNORM
785   Ветка PF_B5G5R5A1_UNORM
786     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x1>(RHICmdList, Format, UpdateType))
787     Выходит из ближайшего цикла или switch — break;
788   Ветка PF_R16_UINT
789   Ветка PF_R16_SINT
790     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x1UInt>(RHICmdList, Format, UpdateType))
791     Выходит из ближайшего цикла или switch — break;
792   Ветка PF_R16F
793   Ветка PF_R16F_FILTER
794     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x1F>(RHICmdList, Format, UpdateType))
795     Выходит из ближайшего цикла или switch — break;
796   Ветка PF_G16R16
797   Ветка PF_G16R16_SNORM
798     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x2>(RHICmdList, Format, UpdateType))
799     Выходит из ближайшего цикла или switch — break;
800   Ветка PF_R16G16_UINT
801   Ветка PF_R16G16_SINT
802     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x2UInt>(RHICmdList, Format, UpdateType))
803     Выходит из ближайшего цикла или switch — break;
804   Ветка PF_G16R16F
805   Ветка PF_G16R16F_FILTER
806     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x2F>(RHICmdList, Format, UpdateType))
807     Выходит из ближайшего цикла или switch — break;
808   Ветка PF_A16B16G16R16
809   Ветка PF_R16G16B16A16_UNORM
810   Ветка PF_R16G16B16A16_SNORM
811     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x4>(RHICmdList, Format, UpdateType))
812     Выходит из ближайшего цикла или switch — break;
813   Ветка PF_R16G16B16A16_SINT
814   Ветка PF_R16G16B16A16_UINT
815     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x4UInt>(RHICmdList, Format, UpdateType))
816     Выходит из ближайшего цикла или switch — break;
817   Ветка PF_R32_SINT
818   Ветка PF_R32_UINT
819     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x1UInt>(RHICmdList, Format, UpdateType))
820     Выходит из ближайшего цикла или switch — break;
821   Ветка PF_R32_FLOAT
822     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x1F>(RHICmdList, Format, UpdateType))
823     Выходит из ближайшего цикла или switch — break;
824   Ветка PF_G32R32F
825     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x2F>(RHICmdList, Format, UpdateType))
826     Выходит из ближайшего цикла или switch — break;
827   Ветка PF_R32G32_UINT
828     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x2UInt>(RHICmdList, Format, UpdateType))
829     Выходит из ближайшего цикла или switch — break;
830   Ветка PF_A32B32G32R32F
831     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x4F>(RHICmdList, Format, UpdateType))
832     Выходит из ближайшего цикла или switch — break;
833   Ветка PF_R32G32B32A32_UINT
834     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource32x4UInt>(RHICmdList, Format, UpdateType))
835     Выходит из ближайшего цикла или switch — break;
836   Ветка PF_R64_UINT
837     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource64x1UInt>(RHICmdList, Format, UpdateType))
838     Выходит из ближайшего цикла или switch — break;
839   Ветка PF_FloatRGB
840   Ветка PF_FloatR11G11B10
841     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource11_11_10F>(RHICmdList, Format, UpdateType))
842     Выходит из ближайшего цикла или switch — break;
843   Ветка PF_A2B10G10R10
844     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource8x4>(RHICmdList, Format, UpdateType))
845     Выходит из ближайшего цикла или switch — break;
846   Ветка PF_FloatRGBA
847     Вызывает RUN_TEST(Test_UpdateTexture_Impl<FDataSource16x4F>(RHICmdList, Format, UpdateType))
848     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-816546"></a>

## FRHITextureTests::Test_UpdateTexture

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 858 · function

```
bool FRHITextureTests::Test_UpdateTexture(FRHICommandListImmediate & RHICmdList)
```

AST · строки 858–872

```
860 Объявляет — bool bResult = true;
862 Обновляет bResult операцией &= с Test_UpdateTexture_Impl(RHICmdList, ETextureUpdateType::Texture2D)
864 Если (GRHISupportsUpdateFromBufferTexture)
866   Обновляет bResult операцией &= с Test_UpdateTexture_Impl(RHICmdList, ETextureUpdateType::TextureFromBuffer)
869 Обновляет bResult операцией &= с Test_UpdateTexture_Impl(RHICmdList, ETextureUpdateType::Texture3D)
871 Возвращает bResult
```

<a id="sym-816547"></a>

## FRHITextureTests::Test_RHICopyTexture

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 876 · function

```
bool FRHITextureTests::Test_RHICopyTexture(FRHICommandListImmediate & RHICmdList)
```

AST · строки 876–1499

```
878 Объявляет — bool bResult = true;
880 Объявляет — const auto WriteTestData = [](void* Ptr, int32 Stride, FIntPoint Size, FIntPoint Offset, int32 ImageIndex) { int32 Index = ImageIndex + Offset.Y * Size.X + Offset.X; uint8* Bytes = (uint8*)Ptr; for (int32 Y = Offset.Y; Y < Offset.Y + Size.Y; Y++) { uint32* Row = (uint32*)(Bytes + Y * Stride); for (int32 X = Offset.X; X < Offset.X + Size.X; X++) { Row[X] = Index; Index++; } } };
898 Объявляет — const auto DumpTestData = [](const void* Ptr, int32 Stride, FIntPoint Size, FIntPoint Offset = UE::Math::TIntPoint<int32>::ZeroValue) { FString DataString; uint8* Bytes = (uint8*)Ptr; for (int32 Y = Offset.Y; Y < Offset.Y + Size.Y; Y++) { const uint32* Row = (const uint32*)(Bytes + Y * Stride); for (int32 X = Offset.X; X < Offset.X + Size.X; X++) { DataString += FString::Printf(TEXT(" %4d"), Row[X]); } DataString += TEXT("\n"); } return DataString; };
918 Объявляет — const auto CheckTestData = [&](const void* Ptr, int32 Stride, FIntPoint CheckSize, FIntPoint DataOffset, FIntPoint SrcSize, FIntPoint SrcOffset, int32 ImageIndex) -> bool { const uint8* Bytes = (uint8*)Ptr; int32 Index = ImageIndex + SrcOffset.Y * SrcSize.X + SrcOffset.X; for (int32 Y = DataOffset.Y; Y < DataOffset.Y + CheckSize.Y; Y++) { const uint32* Row = (const uint32*)(Bytes + Y * Stride); for (int32 X = DataOffset.X; X < DataOffset.X + CheckSize.X; X++, Index++) { if (Row[X] != Index) { UE_LOGF(LogRHIUnitTestCommandlet, Error, "Dumping Test Data:\n" "\tCoordinates: [%d, %d]\n" "\tExpected Value: %d\n" "\tActual Value: %d\n" "%ls", X, Y, Index, Row[X], *DumpTestData(Ptr, Stride, CheckSize, DataOffset)); return false; } } Index += SrcSize.X - CheckSize.X; } return true; };
948 Объявляет — const TCHAR* TestName = TEXT("Copy Texture Whole");
949 Объявляет — const FIntPoint Extent(16, 16);
950 Объявляет — const int32 ImageIndex = 1;
952 Объявляет — const FRHITextureCreateDesc SourceDesc = FRHITextureCreateDesc::Create2D(TestName) .SetExtent(Extent.X, Extent.Y) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopySrc);
958 Объявляет — FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(SourceDesc);
960 Объявляет — uint32 Stride = 0;
961 Объявляет — void* Data = RHICmdList.LockTexture2D(SourceTexture, 0, RLM_WriteOnly, Stride, false);
962 Вызывает WriteTestData(Data, Stride, Extent, FIntPoint::ZeroValue, ImageIndex)
963 Вызывает RHICmdList.UnlockTexture2D(SourceTexture, 0, false)
965 Объявляет — const FRHITextureCreateDesc DestDesc = FRHITextureCreateDesc::Create2D(TestName) .SetExtent(Extent.X, Extent.Y) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopyDest);
971 Объявляет — FTextureRHIRef DestTexture = RHICmdList.CreateTexture(DestDesc);
972 Вызывает RHICmdList.CopyTexture(SourceTexture, DestTexture, {})
973 Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopyDest, ERHIAccess::CopySrc))
975 Вызывает RUN_TEST(VerifyTextureContents(TestName, RHICmdList, DestTexture, [&](void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 SliceIndex) { return CheckTestData(Data, Width * sizeof(uint32), Extent, FIntPoint::ZeroValue, Extent, FIntPoint::ZeroValue, ImageIndex); }))
982 Объявляет — const auto CopyTextureSrgbLambda = [&](const TCHAR* TestName, bool bSourceSrgb, bool bDestSrgb) { const FIntPoint Extent(16, 16); const int32 ImageIndex = 1; const FRHITextureCreateDesc SourceDesc = FRHITextureCreateDesc::Create2D(TestName) .SetExtent(Extent.X, Extent.Y) .SetFormat(PF_B8G8R8A8) .SetFlags(bSourceSrgb ? ETextureCreateFlags::SRGB : ETextureCreateFlags::None) .SetInitialState(ERHIAccess::CopySrc); FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(SourceDesc); uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(SourceTexture, 0, RLM_WriteOnly, Stride, false); WriteTestData(Data, Stride, Extent, FIntPoint::ZeroValue, ImageIndex); RHICmdList.UnlockTexture2D(SourceTexture, 0, false); const FRHITextureCreateDesc DestDesc = FRHITextureCreateDesc::Create2D(TestName) .SetExtent(Extent.X, Extent.Y) .SetFormat(PF_B8G8R8A8) .SetFlags(bDestSrgb ? ETextureCreateFlags::SRGB : ETextureCreateFlags::None) .SetInitialState(ERHIAccess::CopyDest); FTextureRHIRef DestTexture = RHICmdList.CreateTexture(DestDesc); RHICmdList.CopyTexture(SourceTexture, DestTexture, {}); RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopyDest, ERHIAccess::CopySrc)); RUN_TEST(VerifyTextureContents(TestName, RHICmdList, DestTexture, [&](void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 SliceIndex) { return CheckTestData(Data, Width * sizeof(uint32), Extent, FIntPoint::ZeroValue, Extent, FIntPoint::ZeroValue, ImageIndex); })); };
1018 Вызывает CopyTextureSrgbLambda(TEXT("Copy Texture UNorm to UNorm"), false, false)
1019 Вызывает CopyTextureSrgbLambda(TEXT("Copy Texture UNorm to sRGB"), false, true)
1020 Вызывает CopyTextureSrgbLambda(TEXT("Copy Texture sRGB to UNorm"), true, false)
1021 Вызывает CopyTextureSrgbLambda(TEXT("Copy Texture sRGB to sRGB"), true, true)
1024 Объявляет — const auto CopyTextureMipsLambda = [&](bool bUseExplicitSize) { const FIntPoint Extent(32, 32); const int32 NumMips = 3; const FRHITextureCreateDesc SourceDesc = FRHITextureCreateDesc::Create2D(TEXT("Copy Texture Mips")) .SetExtent(Extent.X, Extent.Y) .SetNumMips(NumMips) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopySrc); FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(SourceDesc); for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex) { uint32 Stride = 0; void* Data = RHICmdList.LockTexture2D(SourceTexture, MipIndex, RLM_WriteOnly, Stride, false); WriteTestData(Data, Stride, FIntPoint(Extent.X >> MipIndex, Extent.Y >> MipIndex), FIntPoint::ZeroValue, MipIndex); RHICmdList.UnlockTexture2D(SourceTexture, MipIndex, false); } for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex) { const FString TestName = FString::Printf(TEXT("Copy Texture Mips [Mip %d, Size Explicit: %s]"), MipIndex, bUseExplicitSize ? TEXT("Yes") : TEXT("No")); const FRHITextureCreateDesc DestDesc = FRHITextureCreateDesc::Create2D(*TestName) .SetExtent(Extent.X >> MipIndex, Extent.Y >> MipIndex) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopySrc); FTextureRHIRef DestTexture = RHICmdList.CreateTexture(DestDesc); FRHICopyTextureInfo CopyInfo; CopyInfo.Size = bUseExplicitSize ? FIntVector(DestDesc.Extent.X, DestDesc.Extent.Y, 1) : FIntVector::ZeroValue; CopyInfo.SourceMipIndex = MipIndex; RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopySrc, ERHIAccess::CopyDest)); RHICmdList.CopyTexture(SourceTexture, DestTexture, CopyInfo); RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopyDest, ERHIAccess::CopySrc)); RUN_TEST(VerifyTextureContents(*TestName, RHICmdList, DestTexture, [&](void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32, uint32 SliceIndex) { return CheckTestData(Data, Width * sizeof(uint32), DestDesc.Extent, FIntPoint::ZeroValue, DestDesc.Extent, FIntPoint::ZeroValue, MipIndex); })); } };
1073 Вызывает CopyTextureMipsLambda(true)
1074 Вызывает CopyTextureMipsLambda(false)
1078 Объявляет — const TCHAR* TestName = TEXT("Copy Texture Region");
1079 Объявляет — const FIntPoint Extent(64, 64);
1080 Объявляет — const FIntPoint PatternOffsetSource(8, 4);
1081 Объявляет — const FIntPoint PatternOffsetDest(16, 20);
1082 Объявляет — const FIntPoint PatternSize(16, 24);
1083 Объявляет — const int32 ImageIndex = 1;
1085 Объявляет — const FRHITextureCreateDesc SourceDesc = FRHITextureCreateDesc::Create2D(TestName) .SetExtent(Extent.X, Extent.Y) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopySrc);
1091 Объявляет — FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(SourceDesc);
1093 Объявляет — uint32 Stride = 0;
1094 Объявляет — void* Data = RHICmdList.LockTexture2D(SourceTexture, 0, RLM_WriteOnly, Stride, false);
1095 Вызывает WriteTestData(Data, Stride, Extent, FIntPoint::ZeroValue, ImageIndex)
1096 Вызывает RHICmdList.UnlockTexture2D(SourceTexture, 0, false)
1098 Объявляет — const FRHITextureCreateDesc DestDesc = FRHITextureCreateDesc::Create2D(TestName) .SetExtent(Extent.X, Extent.Y) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopyDest);
1104 Объявляет — FRHICopyTextureInfo CopyInfo;
1105 Записывает в CopyInfo.Size значение FIntVector(PatternSize.X, PatternSize.Y, 1)
1106 Записывает в CopyInfo.SourcePosition значение FIntVector(PatternOffsetSource.X, PatternOffsetSource.Y, 0)
1107 Записывает в CopyInfo.DestPosition значение FIntVector(PatternOffsetDest.X, PatternOffsetDest.Y, 0)
1109 Объявляет — FTextureRHIRef DestTexture = RHICmdList.CreateTexture(DestDesc);
1110 Вызывает RHICmdList.CopyTexture(SourceTexture, DestTexture, CopyInfo)
1111 Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopyDest, ERHIAccess::CopySrc))
1113 Вызывает RUN_TEST(VerifyTextureContents(TestName, RHICmdList, DestTexture, [&](void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 SliceIndex) { return CheckTestData(Data, Width * sizeof(uint32), PatternSize, PatternOffsetDest, Extent, PatternOffsetSource, ImageIndex); }))
1121 Объявляет — const TCHAR* TestName = TEXT("Readback Texture Region");
1122 Объявляет — const FIntPoint Extent(32, 32);
1123 Объявляет — const FIntPoint PatternOffset(8, 4);
1124 Объявляет — const FIntPoint PatternSize(16, 24);
1125 Объявляет — const int32 ImageIndex = 1;
1127 Объявляет — const FRHITextureCreateDesc SourceDesc = FRHITextureCreateDesc::Create2D(TestName) .SetExtent(Extent.X, Extent.Y) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopySrc);
1133 Объявляет — FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(SourceDesc);
1135 Объявляет — uint32 Stride = 0;
1136 Объявляет — void* Data = RHICmdList.LockTexture2D(SourceTexture, 0, RLM_WriteOnly, Stride, false);
1137 Вызывает WriteTestData(Data, Stride, Extent, FIntPoint::ZeroValue, ImageIndex)
1138 Вызывает RHICmdList.UnlockTexture2D(SourceTexture, 0, false)
1140 Объявляет — FRHIGPUTextureReadback Readback(TEXT("DestReadbackBuffer"));
1141 Объявляет — FResolveRect SourceRect = FResolveRect(PatternOffset.X, PatternOffset.Y, PatternOffset.X + PatternSize.X, PatternOffset.Y + PatternSize.Y);
1143 Вызывает Readback.EnqueueCopy(RHICmdList, SourceTexture, SourceRect)
1144 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1146 Объявляет — int32 Pitch;
1147 Объявляет — void* ReadbackData = Readback.Lock(Pitch);
1148 Объявляет — bool bReadbackOK = CheckTestData(ReadbackData, Pitch * sizeof(uint32), PatternSize, FIntPoint::ZeroValue, Extent, PatternOffset, ImageIndex);
1149 Если (bReadbackOK)
1151   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"%ls\"", TestName)
1153 Иначе
1155   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Test failed. \"%ls\"", TestName)
1157 Вызывает Readback.Unlock()
1159 Записывает в bResult значение bResult && bReadbackOK
1164 Объявляет — const TCHAR* TestName = TEXT("Copy Texture Subresources - Mips");
1165 Объявляет — const FIntPoint Extent(128, 128);
1166 Объявляет — const int32 NumMips = 4;
1167 Объявляет — const int32 NumArraySlices = 4;
1168 Объявляет — const FIntPoint PatternOffsetMip0(8, 16);
1169 Объявляет — const FIntPoint PatternSizeMip0(64, 96);
1171 Объявляет — const FRHITextureCreateDesc SourceDesc = FRHITextureCreateDesc::Create2DArray(TestName) .SetExtent(Extent.X, Extent.Y) .SetNumMips(NumMips) // 128, 64, 32, 16 .SetArraySize(NumArraySlices) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopySrc);
1179 Объявляет — FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(SourceDesc);
1181 Объявляет — int32 ImageIndex = 1;
1190 Объявляет — uint32 Strides[NumMips] = {};
1192 Цикл — for (int32 ArraySlice = 0; ArraySlice < NumArraySlices; ++ArraySlice)
1194   Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
1196     Объявляет — const FIntPoint PatternSize(PatternSizeMip0.X >> MipIndex, PatternSizeMip0.Y >> MipIndex);
1197     Объявляет — const FIntPoint PatternOffset(PatternOffsetMip0.X >> MipIndex, PatternOffsetMip0.Y >> MipIndex);
1199     Объявляет — void* Data = RHICmdList.LockTexture2DArray(SourceTexture, ArraySlice, MipIndex, RLM_WriteOnly, Strides[MipIndex], false);
1200     Вызывает WriteTestData(Data, Strides[MipIndex], PatternSize, PatternOffset, ImageIndex)
1201     Вызывает RHICmdList.UnlockTexture2DArray(SourceTexture, ArraySlice, MipIndex, false)
1203     Операция — ImageIndex++
1207 Объявляет — const FRHITextureCreateDesc DestDesc = FRHITextureCreateDesc::Create2DArray(TestName) .SetExtent(Extent.X, Extent.Y) .SetNumMips(NumMips) .SetArraySize(NumArraySlices) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopyDest);
1215 Объявляет — FTextureRHIRef DestTexture = RHICmdList.CreateTexture(DestDesc);
1223 Цикл — for (int32 SourceSliceIndex = 0; SourceSliceIndex < NumArraySlices; ++SourceSliceIndex)
1225   Объявляет — int32 DestSliceIndex = NumArraySlices - SourceSliceIndex - 1;
1227   Объявляет — FRHICopyTextureInfo CopyInfo;
1228   Записывает в CopyInfo.SourcePosition значение FIntVector(PatternOffsetMip0.X, PatternOffsetMip0.Y, 0)
1229   Записывает в CopyInfo.DestPosition значение FIntVector(PatternOffsetMip0.X, PatternOffsetMip0.Y, 0)
1230   Записывает в CopyInfo.Size значение FIntVector(PatternSizeMip0.X, PatternSizeMip0.Y, 1)
1231   Записывает в CopyInfo.NumMips значение NumMips
1232   Записывает в CopyInfo.SourceSliceIndex значение SourceSliceIndex
1233   Записывает в CopyInfo.DestSliceIndex значение DestSliceIndex
1235   Вызывает RHICmdList.CopyTexture(SourceTexture, DestTexture, CopyInfo)
1238 Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopyDest, ERHIAccess::CopySrc))
1240 Вызывает RUN_TEST(VerifyTextureContents(TestName, RHICmdList, DestTexture, [&](void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 SliceIndex) { int32 ImageIndex = (NumArraySlices - SliceIndex - 1) * NumMips + MipIndex + 1; const FIntPoint PatternSize(PatternSizeMip0.X >> MipIndex, PatternSizeMip0.Y >> MipIndex); const FIntPoint PatternOffset(PatternOffsetMip0.X >> MipIndex, PatternOffsetMip0.Y >> MipIndex); return CheckTestData(Data, Width * sizeof(uint32), PatternSize, PatternOffset, PatternSize, PatternOffset, ImageIndex); }))
1253 Объявляет — const TCHAR* TestName = TEXT("Copy Texture Subresources - Slices");
1254 Объявляет — const FIntPoint Extent(128, 128);
1255 Объявляет — const int32 NumMips = 4;
1256 Объявляет — const int32 NumArraySlices = 4;
1257 Объявляет — const FIntPoint PatternOffsetMip0(8, 16);
1258 Объявляет — const FIntPoint PatternSizeMip0(64, 96);
1260 Объявляет — const FRHITextureCreateDesc SourceDesc = FRHITextureCreateDesc::Create2DArray(TestName) .SetExtent(Extent.X, Extent.Y) .SetNumMips(NumMips) // 128, 64, 32, 16 .SetArraySize(NumArraySlices) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopySrc);
1268 Объявляет — FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(SourceDesc);
1270 Объявляет — int32 ImageIndex = 1;
1272 Объявляет — uint32 Strides[NumMips] = {};
1274 Цикл — for (int32 ArraySlice = 0; ArraySlice < NumArraySlices; ++ArraySlice)
1276   Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
1278     Объявляет — const FIntPoint PatternSize(PatternSizeMip0.X >> MipIndex, PatternSizeMip0.Y >> MipIndex);
1279     Объявляет — const FIntPoint PatternOffset(PatternOffsetMip0.X >> MipIndex, PatternOffsetMip0.Y >> MipIndex);
1281     Объявляет — void* Data = RHICmdList.LockTexture2DArray(SourceTexture, ArraySlice, MipIndex, RLM_WriteOnly, Strides[MipIndex], false);
1282     Вызывает WriteTestData(Data, Strides[MipIndex], PatternSize, PatternOffset, ImageIndex)
1283     Вызывает RHICmdList.UnlockTexture2DArray(SourceTexture, ArraySlice, MipIndex, false)
1285     Операция — ImageIndex++
1289 Объявляет — const FRHITextureCreateDesc DestDesc = FRHITextureCreateDesc::Create2DArray(TestName) .SetExtent(Extent.X, Extent.Y) .SetNumMips(NumMips) .SetArraySize(NumArraySlices) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopyDest);
1297 Объявляет — FTextureRHIRef DestTexture = RHICmdList.CreateTexture(DestDesc);
1299 Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
1301   Объявляет — FRHICopyTextureInfo CopyInfo;
1302   Записывает в CopyInfo.SourcePosition значение FIntVector(PatternOffsetMip0.X >> MipIndex, PatternOffsetMip0.Y >> MipIndex, 0)
1303   Записывает в CopyInfo.DestPosition значение FIntVector(PatternOffsetMip0.X >> MipIndex, PatternOffsetMip0.Y >> MipIndex, 0)
1304   Записывает в CopyInfo.Size значение FIntVector(PatternSizeMip0.X >> MipIndex, PatternSizeMip0.Y >> MipIndex, 1)
1305   Записывает в CopyInfo.NumMips значение 1
1306   Записывает в CopyInfo.NumSlices значение NumArraySlices
1307   Записывает в CopyInfo.SourceMipIndex значение MipIndex
1308   Записывает в CopyInfo.DestMipIndex значение MipIndex
1310   Вызывает RHICmdList.CopyTexture(SourceTexture, DestTexture, CopyInfo)
1313 Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopyDest, ERHIAccess::CopySrc))
1315 Вызывает RUN_TEST(VerifyTextureContents(TestName, RHICmdList, DestTexture, [&](void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 SliceIndex) { int32 ImageIndex = SliceIndex * NumMips + MipIndex + 1; const FIntPoint PatternSize(PatternSizeMip0.X >> MipIndex, PatternSizeMip0.Y >> MipIndex); const FIntPoint PatternOffset(PatternOffsetMip0.X >> MipIndex, PatternOffsetMip0.Y >> MipIndex); return CheckTestData(Data, Width * sizeof(uint32), PatternSize, PatternOffset, PatternSize, PatternOffset, ImageIndex); }))
1328 Объявляет — const TCHAR* TestName = TEXT("Copy 3D Texture");
1330 Объявляет — const FRHITextureCreateDesc SourceDesc = FRHITextureCreateDesc::Create3D(TestName) .SetExtent(64, 64) .SetDepth(64) .SetNumMips(6) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopySrc);
1338 Объявляет — const FRHITextureCreateDesc DestDesc = FRHITextureCreateDesc(SourceDesc) .SetInitialState(ERHIAccess::CopyDest);
1341 Объявляет — FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(SourceDesc);
1342 Объявляет — FTextureRHIRef DestTexture = RHICmdList.CreateTexture(DestDesc);
1345 Цикл — for (int32 Mip = 0, ImageIndex = 1; Mip < SourceDesc.NumMips; ++Mip, ImageIndex += SourceDesc.Depth)
1347   Объявляет — FUpdateTextureRegion3D Region(FIntVector::ZeroValue, FIntVector::ZeroValue, FIntVector( FMath::Max(SourceDesc.Extent.X >> Mip, 1), FMath::Max(SourceDesc.Extent.Y >> Mip, 1), FMath::Max(SourceDesc.Depth >> Mip, 1) ));
1353   Объявляет — FUpdateTexture3DData Data = RHICmdList.BeginUpdateTexture3D(SourceTexture, Mip, Region);
1355   Объявляет — const FIntPoint PatternSize(Region.Width, Region.Height);
1357   Цикл — for (uint32 Z = 0; Z < Region.Depth; ++Z)
1359     Вызывает WriteTestData(Data.Data + Data.DepthPitch * Z, Data.RowPitch, PatternSize, FIntPoint::ZeroValue, ImageIndex + Z)
1362   Вызывает RHICmdList.EndUpdateTexture3D(Data)
1365 Объявляет — FRHICopyTextureInfo CopyInfo;
1366 Записывает в CopyInfo.NumMips значение SourceDesc.NumMips
1367 Записывает в CopyInfo.NumSlices значение SourceDesc.ArraySize
1369 Вызывает RHICmdList.CopyTexture(SourceTexture, DestTexture, CopyInfo)
1370 Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopyDest, ERHIAccess::CopySrc))
1372 Вызывает RUN_TEST(VerifyTextureContents(TestName, RHICmdList, DestTexture, [&](void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 Depth) { int32 ImageIndex = SourceDesc.Depth * MipIndex + Depth + 1; const FIntPoint PatternSize(MipWidth, MipHeight); return CheckTestData(Data, Width * sizeof(uint32), PatternSize, FIntPoint::ZeroValue, PatternSize, FIntPoint::ZeroValue, ImageIndex); }))
1384 Операция — #define TO_FRHIR10G10B10A2(r, g, b, a) {(uint32)((r * 1023.0f) + 0.5f), (uint32)((g * 1023.0f) + 0.5f), (uint32)((b * 1023.0f) + 0.5f), (uint32)((a * 3.0f) + 0.5f)}
1385 Объявляет — const TCHAR* TestName = TEXT("Read Surface Data");
1386 Объявляет — const FIntPoint Extent(16, 16);
1387 Объявляет — const FIntRect ReadRegion(5, 3, 13, 11);
1388 Объявляет — const int32 PaletteSize = 30;
1389 Объявляет — const FRHIR10G10B10A2 Palette[PaletteSize] = { TO_FRHIR10G10B10A2(0.2f, 0.4f, 0.6f, 1.0f), TO_FRHIR10G10B10A2(0.6f, 0.8f, 1.0f, 1.0f), TO_FRHIR10G10B10A2(0.6f, 0.6f, 0.2f, 1.0f), TO_FRHIR10G10B10A2(0.4f, 0.4f, 0.6f, 1.0f), TO_FRHIR10G10B10A2(0.8f, 0.6f, 0.2f, 1.0f), TO_FRHIR10G10B10A2(0.0f, 0.4f, 0.4f, 1.0f), TO_FRHIR10G10B10A2(0.2f, 0.6f, 1.0f, 1.0f), TO_FRHIR10G10B10A2(0.6f, 0.2f, 0.0f, 1.0f), TO_FRHIR10G10B10A2(0.8f, 0.8f, 0.6f, 1.0f), TO_FRHIR10G10B10A2(0.4f, 0.4f, 0.4f, 1.0f), TO_FRHIR10G10B10A2(1.0f, 0.8f, 0.4f, 1.0f), TO_FRHIR10G10B10A2(0.4f, 0.6f, 0.8f, 1.0f), TO_FRHIR10G10B10A2(0.4f, 0.2f, 0.4f, 1.0f), TO_FRHIR10G10B10A2(0.6f, 0.6f, 0.8f, 1.0f), TO_FRHIR10G10B10A2(0.8f, 0.8f, 0.8f, 1.0f), TO_FRHIR10G10B10A2(0.4f, 0.6f, 0.6f, 1.0f), TO_FRHIR10G10B10A2(0.8f, 0.8f, 0.4f, 1.0f), TO_FRHIR10G10B10A2(0.8f, 0.4f, 0.0f, 1.0f), TO_FRHIR10G10B10A2(0.6f, 0.6f, 1.0f, 1.0f), TO_FRHIR10G10B10A2(0.0f, 0.4f, 0.8f, 1.0f), TO_FRHIR10G10B10A2(0.6f, 0.8f, 0.8f, 1.0f), TO_FRHIR10G10B10A2(0.6f, 0.6f, 0.6f, 1.0f), TO_FRHIR10G10B10A2(1.0f, 0.8f, 0.0f, 1.0f), TO_FRHIR10G10B10A2(0.0f, 0.6f, 0.6f, 1.0f), TO_FRHIR10G10B10A2(0.6f, 0.8f, 0.2f, 1.0f), TO_FRHIR10G10B10A2(1.0f, 0.6f, 0.0f, 1.0f), TO_FRHIR10G10B10A2(0.6f, 0.6f, 0.4f, 1.0f), TO_FRHIR10G10B10A2(0.4f, 0.8f, 0.8f, 1.0f), TO_FRHIR10G10B10A2(0.2f, 0.6f, 0.4f, 1.0f), TO_FRHIR10G10B10A2(0.8f, 0.8f, 0.2f, 1.0f), };
1422 Объявляет — const FRHITextureCreateDesc SourceDesc = FRHITextureCreateDesc::Create2D(TestName, Extent, PF_A2B10G10R10) // Force as non-static .AddFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::NoFastClear);
1427 Объявляет — FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(SourceDesc);
1429 Объявляет — uint32 Stride = 0;
1430 Объявляет — void* Data = RHICmdList.LockTexture2D(SourceTexture, 0, RLM_WriteOnly, Stride, false);
1431 Цикл — for (int32 Y = 0; Y < Extent.Y; Y++)
1433   Объявляет — FRHIR10G10B10A2* Ptr = (FRHIR10G10B10A2*)((uint8*)Data + (Y * Stride));
1434   Цикл — for (int32 X = 0; X < Extent.X; X++)
1436     Объявляет — const int32 SurfaceIndex = (Y * Extent.X) + X;
1437     Объявляет — const int32 PaletteIndex = SurfaceIndex % PaletteSize;
1438     Записывает в *Ptr++ значение Palette[PaletteIndex]
1441 Вызывает RHICmdList.UnlockTexture2D(SourceTexture, 0, false)
1443 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1445 Объявляет — TArray<FColor> OutData;
1446 Объявляет — FReadSurfaceDataFlags Flags;
1447 Вызывает Flags.SetLinearToGamma(false)
1448 Вызывает GDynamicRHI->RHIReadSurfaceData(SourceTexture, ReadRegion, OutData, Flags)
1450 Объявляет — const auto ValidateRHIReadSurfaceData = [&]() { FString SampleStr; TArray<TTuple<int, int, FRHIR10G10B10A2, FRHIR10G10B10A2>> InvalidSamples; for (int32 Y = ReadRegion.Min.Y; Y < ReadRegion.Max.Y; Y++) { for (int32 X = ReadRegion.Min.X; X < ReadRegion.Max.X; X++) { const int32 SurfaceIndex = (Y * Extent.X) + X; const int32 PaletteIndex = SurfaceIndex % PaletteSize; const int32 ReadIndex = ((Y - ReadRegion.Min.Y) * ReadRegion.Width()) + (X - ReadRegion.Min.X); const FRHIR10G10B10A2 Expected = Palette[PaletteIndex]; const FRHIR10G10B10A2 Sample = TO_FRHIR10G10B10A2(((float)OutData[ReadIndex].R / 255.0f), ((float)OutData[ReadIndex].G / 255.0f), ((float)OutData[ReadIndex].B / 255.0f), ((float)OutData[ReadIndex].A / 255.0f)); if (Sample.R != Expected.R || Sample.G != Expected.G || Sample.B != Expected.B || Sample.A != Expected.A) { SampleStr.Append(TEXT("X")); InvalidSamples.Add(MakeTuple(X, Y, Sample, Expected)); } else { SampleStr.Append(TEXT(".")); } } SampleStr.Append(TEXT("\n")); } if (InvalidSamples.Num()) { UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test failed. \"%ls\"", TestName); UE_LOGF(LogRHIUnitTestCommandlet, Display, "%ls results:\n%ls", TestName, *SampleStr); for (const auto& InvalidSample : InvalidSamples) { UE_LOGF(LogRHIUnitTestCommandlet, Display, "[%2d, %2d]: [%d, %d, %d, %d] != [%d, %d, %d, %d]", InvalidSample.Get<0>(), InvalidSample.Get<1>(), InvalidSample.Get<2>().R, InvalidSample.Get<2>().G, InvalidSample.Get<2>().B, InvalidSample.Get<2>().A, InvalidSample.Get<3>().R, InvalidSample.Get<3>().G, InvalidSample.Get<3>().B, InvalidSample.Get<3>().A); } return false; } UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"%ls\"", TestName); return true; };
1493 Вызывает RUN_TEST(ValidateRHIReadSurfaceData())
1497 Возвращает bResult
1498 Операция — #undef TO_FRHIR10G10B10A2
```

<a id="sym-816548"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0902

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 881 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0902(void* Ptr, int32 Stride, FIntPoint Size, FIntPoint Offset, int32 ImageIndex)
```

Лямбда AST · строки 881–895

```
880 Захват лямбды — []
882 Объявляет — int32 Index = ImageIndex + Offset.Y * Size.X + Offset.X;
883 Объявляет — uint8* Bytes = (uint8*)Ptr;
885 Цикл — for (int32 Y = Offset.Y; Y < Offset.Y + Size.Y; Y++)
887   Объявляет — uint32* Row = (uint32*)(Bytes + Y * Stride);
889   Цикл — for (int32 X = Offset.X; X < Offset.X + Size.X; X++)
891     Записывает в Row[X] значение Index
892     Операция — Index++
```

<a id="sym-816549"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0a02

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 899 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0a02(const void* Ptr, int32 Stride, FIntPoint Size, FIntPoint Offset = UE::Math::TIntPoint<int32>::ZeroValue)
```

Лямбда AST · строки 899–916

```
898 Захват лямбды — []
900 Объявляет — FString DataString;
901 Объявляет — uint8* Bytes = (uint8*)Ptr;
903 Цикл — for (int32 Y = Offset.Y; Y < Offset.Y + Size.Y; Y++)
905   Объявляет — const uint32* Row = (const uint32*)(Bytes + Y * Stride);
907   Цикл — for (int32 X = Offset.X; X < Offset.X + Size.X; X++)
909     Обновляет DataString операцией += с FString::Printf(TEXT(" %4d"), Row[X])
912   Обновляет DataString операцией += с TEXT("\n")
915 Возвращает DataString
```

<a id="sym-816550"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0b02

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 919 · function

```
bool FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0b02(const void* Ptr, int32 Stride, FIntPoint CheckSize, FIntPoint DataOffset, FIntPoint SrcSize, FIntPoint SrcOffset, int32 ImageIndex)
```

Лямбда AST · строки 919–943

```
918 Захват лямбды — [&]
920 Объявляет — const uint8* Bytes = (uint8*)Ptr;
921 Объявляет — int32 Index = ImageIndex + SrcOffset.Y * SrcSize.X + SrcOffset.X;
923 Цикл — for (int32 Y = DataOffset.Y; Y < DataOffset.Y + CheckSize.Y; Y++)
925   Объявляет — const uint32* Row = (const uint32*)(Bytes + Y * Stride);
927   Цикл — for (int32 X = DataOffset.X; X < DataOffset.X + CheckSize.X; X++, Index++)
929     Если (Row[X] != Index)
931       Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Error, "Dumping Test Data:\n" "\tCoordinates: [%d, %d]\n" "\tExpected Value: %d\n" "\tActual Value: %d\n" "%ls", X, Y, Index, Row[X], *DumpTestData(Ptr, Stride, CheckSize, DataOffset))
935       Возвращает false
939   Обновляет Index операцией += с SrcSize.X - CheckSize.X
942 Возвращает true
```

<a id="sym-816551"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0c02

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 976 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0c02(void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 SliceIndex)
```

Лямбда AST · строки 976–978

```
975 Захват лямбды — [&]
977 Возвращает CheckTestData(Data, Width * sizeof(uint32), Extent, FIntPoint::ZeroValue, Extent, FIntPoint::ZeroValue, ImageIndex)
```

<a id="sym-816552"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0d02

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 983 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0d02(const TCHAR* TestName, bool bSourceSrgb, bool bDestSrgb)
```

Лямбда AST · строки 983–1016

```
982 Захват лямбды — [&]
984 Объявляет — const FIntPoint Extent(16, 16);
985 Объявляет — const int32 ImageIndex = 1;
987 Объявляет — const FRHITextureCreateDesc SourceDesc = FRHITextureCreateDesc::Create2D(TestName) .SetExtent(Extent.X, Extent.Y) .SetFormat(PF_B8G8R8A8) .SetFlags(bSourceSrgb ? ETextureCreateFlags::SRGB : ETextureCreateFlags::None) .SetInitialState(ERHIAccess::CopySrc);
994 Объявляет — FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(SourceDesc);
996 Объявляет — uint32 Stride = 0;
997 Объявляет — void* Data = RHICmdList.LockTexture2D(SourceTexture, 0, RLM_WriteOnly, Stride, false);
998 Вызывает WriteTestData(Data, Stride, Extent, FIntPoint::ZeroValue, ImageIndex)
999 Вызывает RHICmdList.UnlockTexture2D(SourceTexture, 0, false)
1001 Объявляет — const FRHITextureCreateDesc DestDesc = FRHITextureCreateDesc::Create2D(TestName) .SetExtent(Extent.X, Extent.Y) .SetFormat(PF_B8G8R8A8) .SetFlags(bDestSrgb ? ETextureCreateFlags::SRGB : ETextureCreateFlags::None) .SetInitialState(ERHIAccess::CopyDest);
1008 Объявляет — FTextureRHIRef DestTexture = RHICmdList.CreateTexture(DestDesc);
1009 Вызывает RHICmdList.CopyTexture(SourceTexture, DestTexture, {})
1010 Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopyDest, ERHIAccess::CopySrc))
1012 Вызывает RUN_TEST(VerifyTextureContents(TestName, RHICmdList, DestTexture, [&](void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 SliceIndex) { return CheckTestData(Data, Width * sizeof(uint32), Extent, FIntPoint::ZeroValue, Extent, FIntPoint::ZeroValue, ImageIndex); }))
```

<a id="sym-816553"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0d02::__anonf59ecf4d0e02

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 1013 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0d02::__anonf59ecf4d0e02(void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 SliceIndex)
```

Лямбда AST · строки 1013–1015

```
1012 Захват лямбды — [&]
1014 Возвращает CheckTestData(Data, Width * sizeof(uint32), Extent, FIntPoint::ZeroValue, Extent, FIntPoint::ZeroValue, ImageIndex)
```

<a id="sym-816554"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0f02

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 1025 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0f02(bool bUseExplicitSize)
```

Лямбда AST · строки 1025–1071

```
1024 Захват лямбды — [&]
1026 Объявляет — const FIntPoint Extent(32, 32);
1027 Объявляет — const int32 NumMips = 3;
1029 Объявляет — const FRHITextureCreateDesc SourceDesc = FRHITextureCreateDesc::Create2D(TEXT("Copy Texture Mips")) .SetExtent(Extent.X, Extent.Y) .SetNumMips(NumMips) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopySrc);
1036 Объявляет — FTextureRHIRef SourceTexture = RHICmdList.CreateTexture(SourceDesc);
1038 Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
1040   Объявляет — uint32 Stride = 0;
1041   Объявляет — void* Data = RHICmdList.LockTexture2D(SourceTexture, MipIndex, RLM_WriteOnly, Stride, false);
1042   Вызывает WriteTestData(Data, Stride, FIntPoint(Extent.X >> MipIndex, Extent.Y >> MipIndex), FIntPoint::ZeroValue, MipIndex)
1043   Вызывает RHICmdList.UnlockTexture2D(SourceTexture, MipIndex, false)
1046 Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
1048   Объявляет — const FString TestName = FString::Printf(TEXT("Copy Texture Mips [Mip %d, Size Explicit: %s]"), MipIndex, bUseExplicitSize ? TEXT("Yes") : TEXT("No"));
1050   Объявляет — const FRHITextureCreateDesc DestDesc = FRHITextureCreateDesc::Create2D(*TestName) .SetExtent(Extent.X >> MipIndex, Extent.Y >> MipIndex) .SetFormat(PF_R32_UINT) .SetInitialState(ERHIAccess::CopySrc);
1056   Объявляет — FTextureRHIRef DestTexture = RHICmdList.CreateTexture(DestDesc);
1058   Объявляет — FRHICopyTextureInfo CopyInfo;
1059   Записывает в CopyInfo.Size значение bUseExplicitSize ? FIntVector(DestDesc.Extent.X, DestDesc.Extent.Y, 1) : FIntVector::ZeroValue
1060   Записывает в CopyInfo.SourceMipIndex значение MipIndex
1062   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopySrc, ERHIAccess::CopyDest))
1063   Вызывает RHICmdList.CopyTexture(SourceTexture, DestTexture, CopyInfo)
1064   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestTexture, ERHIAccess::CopyDest, ERHIAccess::CopySrc))
1066   Вызывает RUN_TEST(VerifyTextureContents(*TestName, RHICmdList, DestTexture, [&](void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32, uint32 SliceIndex) { return CheckTestData(Data, Width * sizeof(uint32), DestDesc.Extent, FIntPoint::ZeroValue, DestDesc.Extent, FIntPoint::ZeroValue, MipIndex); }))
```

<a id="sym-816555"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0f02::__anonf59ecf4d1002

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 1067 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d0f02::__anonf59ecf4d1002(void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32, uint32 SliceIndex)
```

Лямбда AST · строки 1067–1069

```
1066 Захват лямбды — [&]
1068 Возвращает CheckTestData(Data, Width * sizeof(uint32), DestDesc.Extent, FIntPoint::ZeroValue, DestDesc.Extent, FIntPoint::ZeroValue, MipIndex)
```

<a id="sym-816556"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d1102

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 1114 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d1102(void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 SliceIndex)
```

Лямбда AST · строки 1114–1116

```
1113 Захват лямбды — [&]
1115 Возвращает CheckTestData(Data, Width * sizeof(uint32), PatternSize, PatternOffsetDest, Extent, PatternOffsetSource, ImageIndex)
```

<a id="sym-816557"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d1202

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 1241 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d1202(void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 SliceIndex)
```

Лямбда AST · строки 1241–1248

```
1240 Захват лямбды — [&]
1242 Объявляет — int32 ImageIndex = (NumArraySlices - SliceIndex - 1) * NumMips + MipIndex + 1;
1244 Объявляет — const FIntPoint PatternSize(PatternSizeMip0.X >> MipIndex, PatternSizeMip0.Y >> MipIndex);
1245 Объявляет — const FIntPoint PatternOffset(PatternOffsetMip0.X >> MipIndex, PatternOffsetMip0.Y >> MipIndex);
1247 Возвращает CheckTestData(Data, Width * sizeof(uint32), PatternSize, PatternOffset, PatternSize, PatternOffset, ImageIndex)
```

<a id="sym-816558"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d1302

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 1316 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d1302(void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 SliceIndex)
```

Лямбда AST · строки 1316–1323

```
1315 Захват лямбды — [&]
1317 Объявляет — int32 ImageIndex = SliceIndex * NumMips + MipIndex + 1;
1319 Объявляет — const FIntPoint PatternSize(PatternSizeMip0.X >> MipIndex, PatternSizeMip0.Y >> MipIndex);
1320 Объявляет — const FIntPoint PatternOffset(PatternOffsetMip0.X >> MipIndex, PatternOffsetMip0.Y >> MipIndex);
1322 Возвращает CheckTestData(Data, Width * sizeof(uint32), PatternSize, PatternOffset, PatternSize, PatternOffset, ImageIndex)
```

<a id="sym-816559"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d1402

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 1373 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d1402(void* Data, uint32 MipWidth, uint32 MipHeight, uint32 Width, uint32 Height, uint32 MipIndex, uint32 Depth)
```

Лямбда AST · строки 1373–1379

```
1372 Захват лямбды — [&]
1374 Объявляет — int32 ImageIndex = SourceDesc.Depth * MipIndex + Depth + 1;
1376 Объявляет — const FIntPoint PatternSize(MipWidth, MipHeight);
1378 Возвращает CheckTestData(Data, Width * sizeof(uint32), PatternSize, FIntPoint::ZeroValue, PatternSize, FIntPoint::ZeroValue, ImageIndex)
```

<a id="sym-816560"></a>

## FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d1502

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 1451 · function

```
FRHITextureTests::Test_RHICopyTexture::__anonf59ecf4d1502()
```

Лямбда AST · строки 1451–1491

```
1450 Захват лямбды — [&]
1452 Объявляет — FString SampleStr;
1453 Объявляет — TArray<TTuple<int, int, FRHIR10G10B10A2, FRHIR10G10B10A2>> InvalidSamples;
1454 Цикл — for (int32 Y = ReadRegion.Min.Y; Y < ReadRegion.Max.Y; Y++)
1456   Цикл — for (int32 X = ReadRegion.Min.X; X < ReadRegion.Max.X; X++)
1458     Объявляет — const int32 SurfaceIndex = (Y * Extent.X) + X;
1459     Объявляет — const int32 PaletteIndex = SurfaceIndex % PaletteSize;
1460     Объявляет — const int32 ReadIndex = ((Y - ReadRegion.Min.Y) * ReadRegion.Width()) + (X - ReadRegion.Min.X);
1461     Объявляет — const FRHIR10G10B10A2 Expected = Palette[PaletteIndex];
1462     Объявляет — const FRHIR10G10B10A2 Sample = TO_FRHIR10G10B10A2(((float)OutData[ReadIndex].R / 255.0f), ((float)OutData[ReadIndex].G / 255.0f), ((float)OutData[ReadIndex].B / 255.0f), ((float)OutData[ReadIndex].A / 255.0f));
1463     Если (Sample.R != Expected.R || Sample.G != Expected.G || Sample.B != Expected.B || Sample.A != Expected.A)
1465       Вызывает SampleStr.Append(TEXT("X"))
1466       Вызывает InvalidSamples.Add(MakeTuple(X, Y, Sample, Expected))
1468     Иначе
1470       Вызывает SampleStr.Append(TEXT("."))
1473   Вызывает SampleStr.Append(TEXT("\n"))
1476 Если (InvalidSamples.Num())
1478   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test failed. \"%ls\"", TestName)
1479   Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "%ls results:\n%ls", TestName, *SampleStr)
1480   Перебор — for (const auto& InvalidSample : InvalidSamples)
1482     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "[%2d, %2d]: [%d, %d, %d, %d] != [%d, %d, %d, %d]", InvalidSample.Get<0>(), InvalidSample.Get<1>(), InvalidSample.Get<2>().R, InvalidSample.Get<2>().G, InvalidSample.Get<2>().B, InvalidSample.Get<2>().A, InvalidSample.Get<3>().R, InvalidSample.Get<3>().G, InvalidSample.Get<3>().B, InvalidSample.Get<3>().A)
1487   Возвращает false
1489 Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"%ls\"", TestName)
1490 Возвращает true
```

<a id="sym-816561"></a>

## FRHITextureTests::Test_MultipleLockTexture2D

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 1501 · function

```
bool FRHITextureTests::Test_MultipleLockTexture2D(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1501–1662

```
1503 Объявляет — FString TestName = TEXT("Test_MultipleLockTexture2D");
1506 Объявляет — const uint32 ArrayLength = 4;
1507 Объявляет — const uint32 Size = 8;
1508 Объявляет — const FIntPoint SliceDim = FIntPoint(Size, Size);
1509 Объявляет — const EPixelFormat Format = PF_R8G8B8A8;
1510 Объявляет — FRHITextureCreateDesc DescArray = FRHITextureCreateDesc::Create2DArray(TEXT("Multiple Texture Slice Lock"), SliceDim, ArrayLength, Format).DetermineInititialState();
1512 Объявляет — FTextureRHIRef Texture_SingleLock = RHICmdList.CreateTexture(DescArray);
1513 Объявляет — FTextureRHIRef Texture_MultipleLock = RHICmdList.CreateTexture(DescArray);
1516 Объявляет — const auto WriteSliceTestData = [=](uint8* pDestData, uint32 DestStride, uint32 SliceIdx) { const uint32 c = 0xffffffff; uint32 const Data[] = { 0, 0, 0, c, c, 0, 0, 0, 0, 0, 0, c, c, 0, 0, 0, 0, 0, 0, c, c, 0, 0, 0, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, 0, 0, 0, c, c, 0, 0, 0, 0, 0, 0, c, c, 0, 0, 0, 0, 0, 0, c, c, 0, 0, 0, }; uint32 const TintMask[] = {0xff0000ff, 0xff00ff00, 0xffff0000, 0xffffffff}; const uint32 SrcStride = sizeof(uint32) * Size; uint8* pSrcData = (uint8*)Data; for (int32 Y = 0; Y < SliceDim.Y; ++Y) { uint32* pDestRowData = (uint32*)(pDestData + (Y * DestStride)); uint32* pSrcRowData = (uint32*)(pSrcData + (Y * SrcStride)); for (int32 X = 0; X < SliceDim.X;++X) { pDestRowData[X] = pSrcRowData[X] & TintMask[SliceIdx]; } } };
1550 Цикл — for (uint32 SliceIdx = 0; SliceIdx < ArrayLength;++SliceIdx)
1552   Объявляет — uint32 DestStride = 0;
1553   Объявляет — uint8* pDestData = (uint8*)RHICmdList.LockTexture2DArray(Texture_SingleLock, SliceIdx, 0, RLM_WriteOnly, DestStride, false);
1554   Вызывает WriteSliceTestData(pDestData, DestStride, SliceIdx)
1555   Вызывает RHICmdList.UnlockTexture2DArray(Texture_SingleLock, SliceIdx, 0, false)
1561 Объявляет — uint8* DataPtrs[ArrayLength] = {};
1562 Объявляет — uint32 SliceStrides[ArrayLength] = {};
1564 Цикл — for (uint32 SliceIdx = 0; SliceIdx < ArrayLength;++SliceIdx)
1566   Записывает в DataPtrs[SliceIdx] значение (uint8*)RHICmdList.LockTexture2DArray(Texture_MultipleLock, SliceIdx, 0, RLM_WriteOnly, SliceStrides[SliceIdx], false)
1569 Цикл — for(uint32 SliceIdx = 0;SliceIdx < ArrayLength;++SliceIdx)
1571   Вызывает WriteSliceTestData(DataPtrs[SliceIdx], SliceStrides[SliceIdx], SliceIdx)
1574 Цикл — for (uint32 SliceIdx = 0; SliceIdx < ArrayLength;++SliceIdx)
1576   Вызывает RHICmdList.UnlockTexture2DArray(Texture_MultipleLock, SliceIdx, 0, false)
1580 Вызывает RHICmdList.Transition({ FRHITransitionInfo(Texture_SingleLock, DescArray.InitialState, ERHIAccess::CopySrc), FRHITransitionInfo(Texture_MultipleLock, DescArray.InitialState, ERHIAccess::CopySrc), })
1585 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
1587 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FRHITextureTests_StagingTexture"), SliceDim.X, SliceDim.Y, Format) .SetFlags(ETextureCreateFlags::CPUReadback) .SetInitialState(ERHIAccess::CopyDest);
1592 Объявляет — FTextureRHIRef SingleLockStagingTexture = RHICmdList.CreateTexture(Desc);
1593 Объявляет — FTextureRHIRef MultiLockStagingTexture = RHICmdList.CreateTexture(Desc);
1595 Объявляет — FRHICopyTextureInfo CopyInfo = {};
1596 Записывает в CopyInfo.Size значение FIntVector(SliceDim.X, SliceDim.Y, 1)
1597 Записывает в CopyInfo.SourceMipIndex значение 0
1598 Записывает в CopyInfo.NumSlices значение 1
1599 Записывает в CopyInfo.NumMips значение 1
1602 Цикл — for (uint32 SliceIdx = 0; SliceIdx < ArrayLength;++SliceIdx)
1604   Записывает в CopyInfo.SourceSliceIndex значение SliceIdx
1605   Вызывает RHICmdList.CopyTexture(Texture_SingleLock, SingleLockStagingTexture, CopyInfo)
1606   Вызывает RHICmdList.CopyTexture(Texture_MultipleLock, MultiLockStagingTexture, CopyInfo)
1608   Вызывает RHICmdList.Transition({ FRHITransitionInfo(SingleLockStagingTexture, ERHIAccess::CopyDest, ERHIAccess::CPURead), FRHITransitionInfo(MultiLockStagingTexture, ERHIAccess::CopyDest, ERHIAccess::CPURead) })
1613   Объявляет — FGPUFenceRHIRef GPUFence = RHICreateGPUFence(TEXT("ReadbackFence"));
1614   Вызывает RHICmdList.WriteGPUFence(GPUFence)
1616   Объявляет — constexpr bool bFlushResources = true;
1617   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources)
1619   Объявляет — int32 SingleLockStagingSurfaceWidth, SingleLockStagingSurfaceHeight;
1620   Объявляет — void* SingleLockData;
1621   Вызывает RHICmdList.MapStagingSurface(SingleLockStagingTexture, GPUFence, SingleLockData, SingleLockStagingSurfaceWidth, SingleLockStagingSurfaceHeight)
1622   Вызывает check(SingleLockStagingSurfaceWidth >= SliceDim.X && SingleLockStagingSurfaceHeight >= SliceDim.Y)
1624   Объявляет — int32 MultiLockStagingSurfaceWidth, MultiLockStagingSurfaceHeight;
1625   Объявляет — void* MultiLockData;
1626   Вызывает RHICmdList.MapStagingSurface(MultiLockStagingTexture, GPUFence, MultiLockData, MultiLockStagingSurfaceWidth, MultiLockStagingSurfaceHeight)
1627   Вызывает check(MultiLockStagingSurfaceWidth >= SliceDim.X && MultiLockStagingSurfaceHeight >= SliceDim.Y)
1629   Объявляет — bool bDataMatches = true;
1630   Объявляет — const uint8* SingleLockCursor = (const uint8*)SingleLockData;
1631   Объявляет — const uint8* MultiLockCursor = (const uint8*)MultiLockData;
1632   Цикл — for (int32 Y = 0; Y < SliceDim.Y; ++Y)
1634     Если (FMemory::Memcmp(SingleLockCursor, MultiLockCursor, SliceDim.X * sizeof(uint32)) != 0)
1636       Записывает в bDataMatches значение false
1637       Выходит из ближайшего цикла или switch — break;
1639     Обновляет SingleLockCursor операцией += с SingleLockStagingSurfaceWidth * sizeof(uint32)
1640     Обновляет MultiLockCursor операцией += с MultiLockStagingSurfaceWidth * sizeof(uint32)
1643   Вызывает RHICmdList.UnmapStagingSurface(SingleLockStagingTexture)
1644   Вызывает RHICmdList.UnmapStagingSurface(MultiLockStagingTexture)
1646   Если (!bDataMatches)
1648     Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test failed. \"%ls\"", *TestName)
1649     Возвращает false
1653   Вызывает RHICmdList.Transition({ FRHITransitionInfo(SingleLockStagingTexture, ERHIAccess::CPURead, ERHIAccess::CopyDest), FRHITransitionInfo(MultiLockStagingTexture, ERHIAccess::CPURead, ERHIAccess::CopyDest) })
1660 Вызывает UE_LOGF(LogRHIUnitTestCommandlet, Display, "Test passed. \"%ls\"", *TestName)
1661 Возвращает true
```

<a id="sym-816562"></a>

## FRHITextureTests::Test_MultipleLockTexture2D::__anonf59ecf4d1602

Plugins/Tests/RHITests/Source/RHITests/Public/RHITextureTests.h, строка 1517 · function

```
FRHITextureTests::Test_MultipleLockTexture2D::__anonf59ecf4d1602(uint8* pDestData, uint32 DestStride, uint32 SliceIdx)
```

Лямбда AST · строки 1517–1546

```
1516 Захват лямбды — [=]
1518 Объявляет — const uint32 c = 0xffffffff;
1519 Объявляет — uint32 const Data[] = { 0, 0, 0, c, c, 0, 0, 0, 0, 0, 0, c, c, 0, 0, 0, 0, 0, 0, c, c, 0, 0, 0, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, 0, 0, 0, c, c, 0, 0, 0, 0, 0, 0, c, c, 0, 0, 0, 0, 0, 0, c, c, 0, 0, 0, };
1531 Объявляет — uint32 const TintMask[] = {0xff0000ff, 0xff00ff00, 0xffff0000, 0xffffffff};
1533 Объявляет — const uint32 SrcStride = sizeof(uint32) * Size;
1534 Объявляет — uint8* pSrcData = (uint8*)Data;
1536 Цикл — for (int32 Y = 0; Y < SliceDim.Y; ++Y)
1538   Объявляет — uint32* pDestRowData = (uint32*)(pDestData + (Y * DestStride));
1539   Объявляет — uint32* pSrcRowData = (uint32*)(pSrcData + (Y * SrcStride));
1541   Цикл — for (int32 X = 0; X < SliceDim.X;++X)
1543     Записывает в pDestRowData[X] значение pSrcRowData[X] & TintMask[SliceIdx]
```

<a id="sym-816563"></a>

## AEngineTestTickActor::AEngineTestTickActor

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 35 · function

```
AEngineTestTickActor::AEngineTestTickActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–49

```
36 Инициализирует — : Super(ObjectInitializer)
38 Записывает в SpriteComponent значение CreateDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
39 Если (SpriteComponent)
41   Записывает в SpriteComponent->bHiddenInGame значение true
42   Записывает в RootComponent значение SpriteComponent
45 Записывает в PrimaryActorTick.TickGroup значение TG_PrePhysics
46 Записывает в PrimaryActorTick.bCanEverTick значение true
48 Вызывает ResetState()
```

<a id="sym-816564"></a>

## AEngineTestTickActor::ResetState

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 51 · function

```
void AEngineTestTickActor::ResetState()
```

AST · строки 51–60

```
53 Записывает в TickCount значение 0
54 Записывает в TickOrder значение 0
55 Записывает в bShouldIncrementTickCount значение true
56 Записывает в bShouldDoMath значение true
57 Записывает в MathCounter значение 0.0f
58 Записывает в MathIncrement значение 0.01f
59 Записывает в MathLimit значение 1.0f
```

<a id="sym-816565"></a>

## AEngineTestTickActor::DoTick

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 62 · function

```
void AEngineTestTickActor::DoTick()
```

AST · строки 62–79

```
64 Если (bShouldIncrementTickCount)
66   Операция — TickCount++
69 Если (bShouldDoMath && MathIncrement > 0.0f && MathLimit > 0.0f)
71   Записывает в MathCounter значение 0.0f
72   Цикл с условием — while (MathCounter < MathLimit)
74     Обновляет MathCounter операцией += с MathIncrement
78 Записывает в TickOrder значение CurrentTickOrder++
```

<a id="sym-816566"></a>

## AEngineTestTickActor::VirtualTick

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 81 · function

```
void AEngineTestTickActor::VirtualTick()
```

Передаёт управление DoTick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает DoTick()
```

<a id="sym-816567"></a>

## AEngineTestTickActor::Tick

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 86 · function

```
void AEngineTestTickActor::Tick(float DeltaSeconds)
```

AST · строки 86–91

```
88 Вызывает Super::Tick(DeltaSeconds)
90 Вызывает DoTick()
```

<a id="sym-816568"></a>

## UEngineTickTestProcessor::UEngineTickTestProcessor

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 94 · function

```
UEngineTickTestProcessor::UEngineTickTestProcessor()
```

AST · строки 94–105

```
95 Инициализирует — : EntityQuery(*this)
97 Ветка препроцессора — #if WITH_EDITORONLY_DATA
98   Записывает в bCanShowUpInSettings значение false
100 Записывает в bAutoRegisterWithProcessingPhases значение false
101 Записывает в bRequiresGameThreadExecution значение false
102 Записывает в ExecutionFlags значение int32(EProcessorExecutionFlags::All)
104 Записывает в ForEachEntityChunkExecutionFunction значение [](FMassExecutionContext& Context) {}
```

<a id="sym-816569"></a>

## UEngineTickTestProcessor::UEngineTickTestProcessor::__anonfaa71dac0102

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 104 · function

```
UEngineTickTestProcessor::UEngineTickTestProcessor::__anonfaa71dac0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — []
104 Пустое тело функции.
```

<a id="sym-816570"></a>

## UEngineTickTestProcessor::Execute

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 107 · function

```
void UEngineTickTestProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

Передаёт управление EntityQuery.ForEachEntityChunk с аргументами Context, ForEachEntityChunkExecutionFunction. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает EntityQuery.ForEachEntityChunk(Context, ForEachEntityChunkExecutionFunction)
```

<a id="sym-816571"></a>

## UEngineTickTestProcessor::DispatchProcessorTasks

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 112 · function

```
FGraphEventRef UEngineTickTestProcessor::DispatchProcessorTasks(const TSharedPtr<FMassEntityManager> & EntityManager,FMassExecutionContext & ExecutionContext,const FGraphEventArray & Prerequisites)
```

AST · строки 112–127

```
114 Объявляет — FGraphEventRef ReturnRef = Super::DispatchProcessorTasks(EntityManager, ExecutionContext, Prerequisites);
116 Если (!SyncPointName.IsNone())
118   Объявляет — UE::Tick::FTaskSyncManager* TaskManager = UE::Tick::FTaskSyncManager::Get();
119   Если (TaskManager)
121     Объявляет — UE::Tick::FSyncPointId SyncPoint = TaskManager->FindSyncPoint(EntityManager->GetWorld(), SyncPointName);
122     Вызывает TaskManager->TriggerSyncPointAfterEvent(SyncPoint, ReturnRef)
126 Возвращает ReturnRef
```

<a id="sym-816572"></a>

## FEngineTickTestBase::FEngineTickTestBase

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 131 · function

```
FEngineTickTestBase::FEngineTickTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 131–134

```
132 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
133 Пустое тело функции.
```

<a id="sym-816573"></a>

## FEngineTickTestBase::~FEngineTickTestBase

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 136 · function

```
FEngineTickTestBase::~FEngineTickTestBase()
```

AST · строки 136–139

```
137 Пустое тело функции.
```

<a id="sym-816574"></a>

## FEngineTickTestBase::GetTestWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 141 · function

```
UWorld * FEngineTickTestBase::GetTestWorld() const
```

AST · строки 141–148

```
143 Если (WorldWrapper.IsValid())
145   Возвращает WorldWrapper->GetTestWorld()
147 Возвращает nullptr
```

<a id="sym-816575"></a>

## FEngineTickTestBase::CreateTestWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 150 · function

```
bool FEngineTickTestBase::CreateTestWorld()
```

AST · строки 150–163

```
152 Если (!TestTrue(TEXT("TestWorld already exists in CreateTestWorld!"), GetTestWorld() == nullptr))
154   Возвращает false
157 Если (!WorldWrapper.IsValid())
159   Записывает в WorldWrapper значение TUniquePtr<FTestWorldWrapper>(new FTestWorldWrapper())
162 Возвращает WorldWrapper->CreateTestWorld(EWorldType::Game)
```

<a id="sym-816576"></a>

## FEngineTickTestBase::CreateTestActors

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 165 · function

```
bool FEngineTickTestBase::CreateTestActors(int32 ActorCount,TSubclassOf<AEngineTestTickActor> ActorClass)
```

AST · строки 165–185

```
167 Объявляет — UWorld* TestWorld = GetTestWorld();
168 Если (!TestNotNull(TEXT("TestWorld does not exist in CreateTestActors!"), TestWorld))
170   Возвращает false
173 Цикл — for (int32 i = 0; i < ActorCount; i++)
175   Объявляет — AEngineTestTickActor* TickActor = Cast<AEngineTestTickActor>(TestWorld->SpawnActor(ActorClass.Get()));
176   Если (!TestNotNull(TEXT("CreateTestActors failed to spawn actor!"), TickActor))
178     Возвращает false
180   Вызывает TickActor->ResetState()
181   Вызывает TestActors.Add(TickActor)
184 Возвращает true
```

<a id="sym-816577"></a>

## FEngineTickTestBase::BeginPlayInTestWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 187 · function

```
bool FEngineTickTestBase::BeginPlayInTestWorld()
```

AST · строки 187–196

```
189 Объявляет — UWorld* TestWorld = GetTestWorld();
190 Если (!TestNotNull(TEXT("TestWorld does not exist in BeginPlayInTestWorld!"), TestWorld))
192   Возвращает false
195 Возвращает WorldWrapper->BeginPlayInTestWorld()
```

<a id="sym-816578"></a>

## FEngineTickTestBase::TickTestWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 198 · function

```
bool FEngineTickTestBase::TickTestWorld(float DeltaTime)
```

AST · строки 198–208

```
200 Объявляет — UWorld* TestWorld = GetTestWorld();
201 Если (!TestNotNull(TEXT("TestWorld does not exist in TickTestWorld!"), TestWorld))
203   Возвращает false
206 Записывает в AEngineTestTickActor::CurrentTickOrder значение 1
207 Возвращает WorldWrapper->TickTestWorld(DeltaTime)
```

<a id="sym-816579"></a>

## FEngineTickTestBase::ResetTestActors

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 210 · function

```
bool FEngineTickTestBase::ResetTestActors()
```

AST · строки 210–217

```
212 Перебор — for (AEngineTestTickActor* TestActor : TestActors)
214   Вызывает TestActor->ResetState()
216 Возвращает true
```

<a id="sym-816580"></a>

## FEngineTickTestBase::CheckTickCount

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 219 · function

```
bool FEngineTickTestBase::CheckTickCount(const TCHAR * TickTestName,int32 TickCount)
```

AST · строки 219–229

```
221 Перебор — for (AEngineTestTickActor* TestActor : TestActors)
223   Если (!TestEqual(TickTestName, TestActor->TickCount, TickCount))
225     Возвращает false
228 Возвращает true
```

<a id="sym-816581"></a>

## FEngineTickTestBase::DestroyAllTestActors

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 231 · function

```
bool FEngineTickTestBase::DestroyAllTestActors()
```

AST · строки 231–247

```
233 Объявляет — UWorld* TestWorld = GetTestWorld();
234 Если (!TestNotNull(TEXT("TestWorld does not exist in CreateTestActors!"), TestWorld))
236   Возвращает false
239 Перебор — for (AEngineTestTickActor* TestActor : TestActors)
241   Вызывает TestActor->Destroy()
244 Вызывает TestActors.Empty()
246 Возвращает true
```

<a id="sym-816582"></a>

## FEngineTickTestBase::DestroyTestWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 249 · function

```
bool FEngineTickTestBase::DestroyTestWorld()
```

AST · строки 249–257

```
251 Если (WorldWrapper.IsValid())
253   Вызывает DestroyAllTestActors()
254   Возвращает WorldWrapper->DestroyTestWorld(true)
256 Возвращает false
```

<a id="sym-816583"></a>

## FEngineTickTestBase::ReportAnyErrors

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 259 · function

```
bool FEngineTickTestBase::ReportAnyErrors()
```

AST · строки 259–266

```
261 Если (WorldWrapper.IsValid())
263   Вызывает WorldWrapper->ForwardErrorMessages(this)
265 Возвращает HasAnyErrors()
```

<a id="sym-816584"></a>

## FEngineTestTickActorTickableFast::FEngineTestTickActorTickableFast

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 276 · function

```
FEngineTestTickActorTickableFast::FEngineTestTickActorTickableFast(AEngineTestTickActor * InTickActor)
```

AST · строки 276–280

```
277 Инициализирует — : TickActor(InTickActor)
279 Записывает в CachedWorld значение InTickActor->GetWorld()
```

<a id="sym-816585"></a>

## FEngineTestTickActorTickableFast::Tick

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 282 · function

```
void FEngineTestTickActorTickableFast::Tick(float DeltaTime)
```

Передаёт управление TickActor->DoTick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 282–282

```
282 Вызывает TickActor->DoTick()
```

<a id="sym-816586"></a>

## FEngineTestTickActorTickableFast::GetTickableGameObjectWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 283 · function

```
UWorld * FEngineTestTickActorTickableFast::GetTickableGameObjectWorld() const
```

AST · строки 283–283

```
283 Возвращает CachedWorld
```

<a id="sym-816587"></a>

## FEngineTestTickActorTickableFast::IsTickableWhenPaused

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 284 · function

```
bool FEngineTestTickActorTickableFast::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 284–284

```
284 Возвращает false
```

<a id="sym-816588"></a>

## FEngineTestTickActorTickableFast::IsTickableInEditor

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 285 · function

```
bool FEngineTestTickActorTickableFast::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 285–285

```
285 Возвращает false
```

<a id="sym-816589"></a>

## FEngineTestTickActorTickableFast::GetTickableTickType

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 286 · function

```
ETickableTickType FEngineTestTickActorTickableFast::GetTickableTickType() const
```

AST · строки 286–286

```
286 Возвращает ETickableTickType::Always
```

<a id="sym-816590"></a>

## FEngineTestTickActorTickableFast::GetStatId

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 287 · function

```
TStatId FEngineTestTickActorTickableFast::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает TStatId()
```

<a id="sym-816591"></a>

## FEngineTestTickActorTickableSlow::FEngineTestTickActorTickableSlow

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 296 · function

```
FEngineTestTickActorTickableSlow::FEngineTestTickActorTickableSlow(AEngineTestTickActor * InTickActor)
```

AST · строки 296–299

```
297 Инициализирует — : TickActor(InTickActor)
298 Пустое тело функции.
```

<a id="sym-816592"></a>

## FEngineTestTickActorTickableSlow::Tick

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 301 · function

```
void FEngineTestTickActorTickableSlow::Tick(float DeltaTime)
```

Передаёт управление TickActor->VirtualTick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 301–301

```
301 Вызывает TickActor->VirtualTick()
```

<a id="sym-816593"></a>

## FEngineTestTickActorTickableSlow::GetTickableGameObjectWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 302 · function

```
UWorld * FEngineTestTickActorTickableSlow::GetTickableGameObjectWorld() const
```

Возвращает результат TickActor->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает TickActor->GetWorld()
```

<a id="sym-816594"></a>

## FEngineTestTickActorTickableSlow::IsTickableWhenPaused

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 303 · function

```
bool FEngineTestTickActorTickableSlow::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 303–303

```
303 Возвращает false
```

<a id="sym-816595"></a>

## FEngineTestTickActorTickableSlow::IsTickableInEditor

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 304 · function

```
bool FEngineTestTickActorTickableSlow::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 304–304

```
304 Возвращает false
```

<a id="sym-816596"></a>

## FEngineTestTickActorTickableSlow::IsAllowedToTick

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 305 · function

```
bool FEngineTestTickActorTickableSlow::IsAllowedToTick() const
```

AST · строки 305–305

```
305 Возвращает IsValid(TickActor) && IsValid(TickActor->GetOuter())
```

<a id="sym-816597"></a>

## FEngineTestTickActorTickableSlow::IsTickable

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 306 · function

```
bool FEngineTestTickActorTickableSlow::IsTickable() const
```

AST · строки 306–306

```
306 Возвращает TickActor->bShouldIncrementTickCount
```

<a id="sym-816598"></a>

## FEngineTestTickActorTickableSlow::GetTickableTickType

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 307 · function

```
ETickableTickType FEngineTestTickActorTickableSlow::GetTickableTickType() const
```

AST · строки 307–307

```
307 Возвращает ETickableTickType::Conditional
```

<a id="sym-816599"></a>

## FEngineTestTickActorTickableSlow::GetStatId

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 308 · function

```
TStatId FEngineTestTickActorTickableSlow::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FEngineTestTickActorTickableSlow, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 308–308

```
308 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FEngineTestTickActorTickableSlow, STATGROUP_Tickables)
```

<a id="sym-816600"></a>

## FBasicTickTest::RunTest

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 318 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FBasicTickTest,FEngineTickTestBase,"System.Engine.Tick.BasicTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::EngineFilter)bool FBasicTickTest::RunTest(const FString & Parameters)
```

AST · строки 318–348

```
320 Объявляет — int32 ActorCount = 10;
321 Объявляет — int32 TickCount = 10;
322 Объявляет — float DeltaTime = 0.01f;
324 Если (!CreateTestWorld())
326   Возвращает false
329 Объявляет — bool bSuccess = true;
331 Обновляет bSuccess операцией &= с CreateTestActors(ActorCount, AEngineTestTickActor::StaticClass())
332 Обновляет bSuccess операцией &= с BeginPlayInTestWorld()
334 Если (bSuccess)
336   Цикл — for (int32 i = 0; i < TickCount; i++)
338     Вызывает TickTestWorld(DeltaTime)
341   Вызывает CheckTickCount(TEXT("TickCount"), TickCount)
345 Обновляет bSuccess операцией &= с DestroyTestWorld()
347 Возвращает bSuccess && !ReportAnyErrors()
```

<a id="sym-816601"></a>

## FOrderTickTest::RunTest

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 352 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FOrderTickTest,FEngineTickTestBase,"System.Engine.Tick.OrderTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::EngineFilter)bool FOrderTickTest::RunTest(const FString & Parameters)
```

AST · строки 352–437

```
354 Объявляет — float DeltaTime = 0.01f;
355 Объявляет — int32 ActorCount = 1000;
357 Если (!CreateTestWorld())
359   Возвращает false
362 Объявляет — bool bSuccess = true;
364 Обновляет bSuccess операцией &= с CreateTestActors(ActorCount, AEngineTestTickActor::StaticClass())
365 Обновляет bSuccess операцией &= с BeginPlayInTestWorld()
367 Если (bSuccess)
369   Вызывает check(TestActors.Num() == ActorCount)
372   Объявляет — AEngineTestTickActor* HighPriority = TestActors[12];
373   Объявляет — AEngineTestTickActor* HighPrereq = TestActors[18];
374   Объявляет — AEngineTestTickActor* PostPhysics = TestActors[2];
375   Объявляет — AEngineTestTickActor* PostPhysicsDep = TestActors[75];
376   Объявляет — AEngineTestTickActor* PosyPhysicsDep2 = TestActors[45];
377   Объявляет — AEngineTestTickActor* TickInterval = TestActors[32];
378   Объявляет — AEngineTestTickActor* TickIntervalDep = TestActors[23];
380   Вызывает HighPriority->PrimaryActorTick.SetPriorityIncludingPrerequisites(true)
381   Записывает в PostPhysics->PrimaryActorTick.TickGroup значение TG_PostPhysics
383   Вызывает ResetTestActors()
384   Вызывает TickTestWorld(DeltaTime)
386   Вызывает TestEqual(TEXT("HighPriority tickorder"), HighPriority->TickOrder, 1)
387   Вызывает TestEqual(TEXT("PostPhysics tickorder"), PostPhysics->TickOrder, ActorCount)
389   Вызывает HighPriority->AddTickPrerequisiteActor(HighPrereq)
392   Вызывает HighPriority->PrimaryActorTick.SetPriorityIncludingPrerequisites(false)
393   Вызывает HighPriority->PrimaryActorTick.SetPriorityIncludingPrerequisites(true)
396   Вызывает PostPhysicsDep->AddTickPrerequisiteActor(PostPhysics)
398   Вызывает ResetTestActors()
399   Вызывает TickTestWorld(DeltaTime)
401   Вызывает TestEqual(TEXT("HighPrereq tickorder"), HighPrereq->TickOrder, 1)
402   Вызывает TestEqual(TEXT("HighPriority tickorder"), HighPriority->TickOrder, 2)
403   Вызывает TestEqual(TEXT("PostPhysicsDep tickorder"), PostPhysicsDep->TickOrder, ActorCount)
408   Вызывает PosyPhysicsDep2->AddTickPrerequisiteActor(PostPhysicsDep)
411   Вызывает TickInterval->SetActorTickInterval(0.5f)
412   Записывает в TickInterval->PrimaryActorTick.TickGroup значение TG_PostUpdateWork
415   Вызывает TickIntervalDep->AddTickPrerequisiteActor(TickInterval)
417   Вызывает ResetTestActors()
418   Вызывает TickTestWorld(DeltaTime)
420   Вызывает TestEqual(TEXT("TickInterval count"), TickInterval->TickCount, 1)
421   Вызывает TestEqual(TEXT("TickIntervalDep tickorder"), TickIntervalDep->TickOrder, ActorCount)
423   Вызывает TickTestWorld(DeltaTime)
425   Вызывает TestEqual(TEXT("TickInterval count"), TickInterval->TickCount, 1)
426   Вызывает TestEqual(TEXT("TickIntervalDep count"), TickIntervalDep->TickCount, 2)
427   Вызывает TestEqual(TEXT("PosyPhysicsDep2 tickorder"), PosyPhysicsDep2->TickOrder, ActorCount - 1)
429   Вызывает TestEqual(TEXT("HighPrereq tickorder"), HighPrereq->TickOrder, 1)
430   Вызывает TestEqual(TEXT("HighPriority tickorder"), HighPriority->TickOrder, 2)
434 Обновляет bSuccess операцией &= с DestroyTestWorld()
436 Возвращает bSuccess && !ReportAnyErrors()
```

<a id="sym-816602"></a>

## FTestMessageSystem::Startup_Impl

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 445 · function

```
void FTestMessageSystem::Startup_Impl()
```

AST · строки 445–445

```
445 Пустое тело функции.
```

<a id="sym-816603"></a>

## FTestMessageSystem::Shutdown_Impl

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 446 · function

```
void FTestMessageSystem::Shutdown_Impl()
```

AST · строки 446–446

```
446 Пустое тело функции.
```

<a id="sym-816604"></a>

## FTestMessageSystem::PostQueueMessage

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 447 · function

```
void FTestMessageSystem::PostQueueMessage(const FAsyncMessageId MessageId,const TArray<FAsyncMessageBindingOptions> & OptionsBoundTo)
```

AST · строки 447–447

```
447 Пустое тело функции.
```

<a id="sym-816605"></a>

## InitializeMassProcessing

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 450 · function

```
TSharedRef<FMassProcessingPhaseManager> InitializeMassProcessing(FMassEntityManager * EntityManager,UMassProcessor * Processor)
```

AST · строки 450–462

```
452 Объявляет — TSharedRef<FMassProcessingPhaseManager> PhaseManager = MakeShared<FMassProcessingPhaseManager>();
454 Объявляет — FMassProcessingPhaseConfig PhasesConfig[int(EMassProcessingPhase::MAX)];
455 Вызывает PhaseManager->Initialize(*EntityManager->GetWorld(), PhasesConfig)
457 Вызывает PhaseManager->RegisterDynamicProcessor(*Processor)
459 Вызывает PhaseManager->Start(EntityManager->AsShared())
461 Возвращает PhaseManager
```

<a id="sym-816606"></a>

## FTaskSyncTest::RunTest

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 466 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FTaskSyncTest,FEngineTickTestBase,"System.Engine.Tick.TaskSyncTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::EngineFilter)bool FTaskSyncTest::RunTest(const FString & Parameters)
```

AST · строки 466–638

```
468 Объявляет — UE::Tick::FTaskSyncManager* SyncManager = UE::Tick::FTaskSyncManager::Get();
469 Если (!SyncManager)
472   Возвращает true
475 Если (!CreateTestWorld())
477   Возвращает false
480 Объявляет — float DeltaTime = 0.01f;
481 Объявляет — int32 ActorCount = 1000;
482 Объявляет — bool bSuccess = true;
484 Обновляет bSuccess операцией &= с CreateTestActors(ActorCount, AEngineTestTickActor::StaticClass())
485 Обновляет bSuccess операцией &= с BeginPlayInTestWorld()
487 Если (bSuccess)
489   Вызывает check(TestActors.Num() == ActorCount)
492   Объявляет — FName TestSourceName("EngineTestSource");
494   Объявляет — FName TestTaskName("EngineTestTask");
495   Объявляет — UE::Tick::FSyncPointDescription TestTaskDescription;
496   Записывает в TestTaskDescription.RegisteredName значение TestTaskName
497   Записывает в TestTaskDescription.SourceName значение TestSourceName
498   Записывает в TestTaskDescription.EventType значение UE::Tick::ESyncPointEventType::GameThreadTask_HighPriority
499   Записывает в TestTaskDescription.ActivationRules значение UE::Tick::ESyncPointActivationRules::WaitForAllWork
500   Записывает в TestTaskDescription.FirstPossibleTickGroup значение TG_PrePhysics
501   Записывает в TestTaskDescription.LastPossibleTickGroup значение TG_PostPhysics
502   Вызывает ensure(SyncManager->RegisterNewSyncPoint(TestTaskDescription))
504   Объявляет — FName TestEventName("EngineTestEvent");
505   Объявляет — UE::Tick::FSyncPointDescription TestEventDescription;
506   Записывает в TestEventDescription.RegisteredName значение TestEventName
507   Записывает в TestEventDescription.SourceName значение TestSourceName
508   Записывает в TestEventDescription.EventType значение UE::Tick::ESyncPointEventType::SimpleEvent
509   Записывает в TestEventDescription.ActivationRules значение UE::Tick::ESyncPointActivationRules::WaitForTrigger
510   Записывает в TestEventDescription.FirstPossibleTickGroup значение TG_PrePhysics
511   Записывает в TestEventDescription.LastPossibleTickGroup значение TG_LastDemotable
512   Вызывает ensure(SyncManager->RegisterNewSyncPoint(TestEventDescription))
514   Вызывает TickTestWorld()
518   Объявляет — UE::Tick::FSyncPointId TestTaskSyncPoint = SyncManager->FindSyncPoint(GetTestWorld(), TestTaskName);
520   Объявляет — TArray<UE::Tick::FActiveSyncWorkHandle> WorkHandles;
522   Перебор — for (AEngineTestTickActor* TestActor : TestActors)
524     Объявляет — UE::Tick::FActiveSyncWorkHandle WorkHandle;
525     Вызывает SyncManager->RegisterWorkHandle(TestTaskSyncPoint, WorkHandle)
528     Вызывает TestActor->RegisterAllActorTickFunctions(false, false)
530     Вызывает ensure(WorkHandle.IsValid())
532     Вызывает WorkHandle.ReserveFutureWork(UE::Tick::ESyncWorkRepetition::Once)
534     Вызывает ensure(WorkHandle.RequestWork(&TestActor->PrimaryActorTick, UE::Tick::ESyncWorkRepetition::EveryFrame))
535     Вызывает WorkHandles.Add(MoveTemp(WorkHandle))
538   Вызывает ResetTestActors()
539   Вызывает TickTestWorld()
541   Вызывает TickTestWorld()
543   Вызывает CheckTickCount(TEXT("RequestedWork"), 2)
545   Перебор — for (AEngineTestTickActor* TestActor : TestActors)
547     Вызывает TestActor->RegisterAllActorTickFunctions(true, true)
551   Объявляет — UE::Tick::FSyncPointId TestEventSyncPoint = SyncManager->FindSyncPoint(GetTestWorld(), TestEventName);
552   Объявляет — FTickFunction* EventTickFunction = SyncManager->GetTickFunctionForSyncPoint(TestEventSyncPoint);
553   Вызывает check(EventTickFunction)
555   Перебор — for (AEngineTestTickActor* TestActor : TestActors)
558     Вызывает TestActor->PrimaryActorTick.AddPrerequisite(TestActor, *EventTickFunction)
563   Объявляет — auto PayloadTickFunction = [&](const FAsyncMessage& Message) { const FEngineTestTickPayload* Data = Message.GetPayloadData<const FEngineTestTickPayload>(); if (Data) { FGraphEventRef FoundEvent; FGraphEventRef WaitEvent = FGraphEvent::CreateGraphEvent(); UE::Tick::FTaskSyncResult Result = SyncManager->GetTaskGraphEvent(TestEventSyncPoint, FoundEvent); ensure(Result); ensure(FoundEvent.IsValid()); Result = SyncManager->TriggerSyncPointAfterEvent(TestEventSyncPoint, WaitEvent); ensure(Result && Result.WasActivatedForFrame()); WaitEvent->DispatchSubsequents(ENamedThreads::GameThread); Result = SyncManager->TriggerSyncPoint(TestEventSyncPoint); ensure(!Result && Result.WasActivatedForFrame()); } };
588   Объявляет — const FAsyncMessageId TickTestMessageId = { TickTestMessageTag };
589   Объявляет — TSharedPtr<FAsyncMessageSystemBase> TestSystem = UAsyncMessageWorldSubsystem::GetSharedMessageSystem<FAsyncGameplayMessageSystem>(GetTestWorld());
590   Объявляет — const FAsyncMessageHandle ListenerHandle = TestSystem->BindListener(TickTestMessageId, PayloadTickFunction);
592   Объявляет — FEngineTestTickPayload PayloadData;
593   Объявляет — FConstStructView PayloadView = FConstStructView::Make<FEngineTestTickPayload>(PayloadData);
595   Вызывает TestSystem->QueueMessageForBroadcast(TickTestMessageId, PayloadView)
597   Вызывает ResetTestActors()
598   Вызывает TickTestWorld()
599   Вызывает CheckTickCount(TEXT("MessageSync"), 1)
601   Вызывает TestSystem->UnbindListener(ListenerHandle)
606   Объявляет — FMassEntityManager* EntityManager = UE::Mass::Utils::GetEntityManager(GetTestWorld());
608   Объявляет — TArray<const UScriptStruct*> Fragments = { FEngineTestTickPayload::StaticStruct() };
609   Объявляет — FMassArchetypeHandle TickArchetype = EntityManager->CreateArchetype(Fragments);
611   Объявляет — UEngineTickTestProcessor* Processor = NewObject<UEngineTickTestProcessor>();
612   Вызывает Processor->CallInitialize(GetTransientPackage(), EntityManager->AsShared())
613   Вызывает Processor->EntityQuery.AddRequirement<FEngineTestTickPayload>(EMassFragmentAccess::ReadOnly)
614   Записывает в Processor->SyncPointName значение TestEventName
617   Объявляет — TArray<FMassEntityHandle> TickEntities;
618   Вызывает EntityManager->BatchCreateEntities(TickArchetype, TestActors.Num(), TickEntities)
619   Объявляет — TSharedRef<FMassProcessingPhaseManager> PhaseManager = InitializeMassProcessing(EntityManager, Processor);
621   Вызывает ResetTestActors()
622   Вызывает TickTestWorld()
623   Вызывает CheckTickCount(TEXT("MassSync"), 1)
625   Вызывает EntityManager->BatchDestroyEntities(TickEntities)
627   Вызывает PhaseManager->Deinitialize()
630   Вызывает ensure(SyncManager->UnregisterSyncPoint(TestTaskDescription.RegisteredName, TestTaskDescription.SourceName))
631   Вызывает ensure(SyncManager->UnregisterSyncPoint(TestEventDescription.RegisteredName, TestEventDescription.SourceName))
632   Вызывает SyncManager->ReloadRegisteredData()
635 Обновляет bSuccess операцией &= с DestroyTestWorld()
637 Возвращает bSuccess && !ReportAnyErrors()
```

<a id="sym-816607"></a>

## FTaskSyncTest::RunTest::__anonfaa71dac0202

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 564 · function

```
FTaskSyncTest::RunTest::__anonfaa71dac0202(const FAsyncMessage& Message)
```

Лямбда AST · строки 564–585

```
563 Захват лямбды — [&]
565 Объявляет — const FEngineTestTickPayload* Data = Message.GetPayloadData<const FEngineTestTickPayload>();
566 Если (Data)
569   Объявляет — FGraphEventRef FoundEvent;
571   Объявляет — FGraphEventRef WaitEvent = FGraphEvent::CreateGraphEvent();
573   Объявляет — UE::Tick::FTaskSyncResult Result = SyncManager->GetTaskGraphEvent(TestEventSyncPoint, FoundEvent);
574   Вызывает ensure(Result)
575   Вызывает ensure(FoundEvent.IsValid())
577   Записывает в Result значение SyncManager->TriggerSyncPointAfterEvent(TestEventSyncPoint, WaitEvent)
578   Вызывает ensure(Result && Result.WasActivatedForFrame())
580   Вызывает WaitEvent->DispatchSubsequents(ENamedThreads::GameThread)
582   Записывает в Result значение SyncManager->TriggerSyncPoint(TestEventSyncPoint)
583   Вызывает ensure(!Result && Result.WasActivatedForFrame())
```

<a id="sym-816608"></a>

## FEngineTestTickSimpleTask::FEngineTestTickSimpleTask

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 675 · function

```
FEngineTestTickSimpleTask::FEngineTestTickSimpleTask(AEngineTestTickActor * InActor,ENamedThreads::Type InDesiredThread)
```

Границы Ctags · строки 675–679

```
678 Пустое тело функции.
```

<a id="sym-816609"></a>

## FEngineTestTickSimpleTask::GetStatId

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 682 · function

```
TStatId FEngineTestTickSimpleTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FEngineTestTickSimpleTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 682–685

```
684 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FEngineTestTickSimpleTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-816610"></a>

## FEngineTestTickSimpleTask::GetDesiredThread

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 686 · function

```
ENamedThreads::Type FEngineTestTickSimpleTask::GetDesiredThread()
```

Границы Ctags · строки 686–689

```
688 Возвращает DesiredThread
```

<a id="sym-816611"></a>

## FEngineTestTickSimpleTask::GetSubsequentsMode

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 690 · function

```
ESubsequentsMode::Type FEngineTestTickSimpleTask::GetSubsequentsMode()
```

Границы Ctags · строки 690–693

```
692 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-816612"></a>

## FEngineTestTickSimpleTask::DoTask

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 694 · function

```
void FEngineTestTickSimpleTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление Actor->VirtualTick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 694–697

```
696 Вызывает Actor->VirtualTick()
```

<a id="sym-816613"></a>

## FPerfTickTest::RunTest

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 702 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FPerfTickTest,FEngineTickTestBase,"System.Engine.Tick.PerfTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::PerfFilter)bool FPerfTickTest::RunTest(const FString & Parameters)
```

AST · строки 702–1256

```
704 Объявляет — const int32 ActorCount = CVarEngineTickPerfActorCount->GetInt();
705 Объявляет — const int32 TickCount = CVarEngineTickPerfTickCount->GetInt();
706 Объявляет — float DeltaTime = 0.01f;
707 Объявляет — TArray<FString> TestsToRun;
708 Вызывает CVarEngineTickPerfRunTests->GetString().ParseIntoArray(TestsToRun, TEXT(" "))
710 Объявляет — auto IsTestEnabled = [TestsToRun](FString InString, bool bEnableByDefault = true) { if (TestsToRun.Contains(InString) || (bEnableByDefault && TestsToRun.Num() == 0)) { return true; } return false; };
719 Если (!CreateTestWorld())
721   Вызывает ReportAnyErrors()
722   Возвращает false
725 Если (BeginPlayInTestWorld())
727   Вызывает UE_LOGF(LogStats, Log, "Running FPerfTickTest for %d actors over %d tick frames:", ActorCount, TickCount)
731   Вызывает LOG_SCOPE_TIME(WorldBaseline)
732   Цикл — for (int32 i = 0; i < TickCount; i++)
734     Вызывает TickTestWorld()
738   Если (!CreateTestActors(ActorCount, AEngineTestTickActor::StaticClass()))
740     Возвращает false
743   Объявляет — const int32 TestOptions = CVarEngineTickPerfOptions->GetInt();
744   Объявляет — const int32 RandomSeed = 0xABCD1234;
745   Объявляет — FRandomStream RandomSource(RandomSeed);
748   Цикл — for (int32 i = 0; i < ActorCount; i++)
750     Если ((TestOptions & 0x00000001) != 0 && i != (ActorCount-1))
753       Вызывает TestActors[i]->AddTickPrerequisiteActor(TestActors[RandomSource.RandRange(i+1, ActorCount-1)])
757     Если ((TestOptions & 0x00000002) != 0)
760       Вызывает TestActors[i]->SetActorTickInterval(DeltaTime / 2 + RandomSource.FRandRange(-DeltaTime/10, DeltaTime/10))
764   Если (IsTestEnabled(TEXT("WorldActorTick"), true))
766     Вызывает ResetTestActors()
769     Вызывает LOG_SCOPE_TIME(WorldActorTick)
770     Цикл — for (int32 i = 0; i < TickCount; i++)
772       Вызывает TickTestWorld()
775     Вызывает CheckTickCount(TEXT("WorldActorTick"), TickCount)
778   Объявляет — FSimpleMulticastDelegate LambdaDelegate, VirtualLambdaDelegate;
779   Объявляет — FSimpleMulticastDelegate UObjectDelegate, VirtualUObjectDelegate;
780   Объявляет — FSimpleMulticastDelegate WeakLambdaDelegate, VirtualWeakLambdaDelegate;
782   Перебор — for (AEngineTestTickActor* TestActor : TestActors)
785     Вызывает TestActor->RegisterAllActorTickFunctions(false, false)
788     Вызывает LambdaDelegate.AddLambda([TestActor]() {TestActor->DoTick(); })
789     Вызывает VirtualLambdaDelegate.AddLambda([TestActor]() {TestActor->VirtualTick(); })
790     Вызывает UObjectDelegate.AddUObject(TestActor, &AEngineTestTickActor::DoTick)
791     Вызывает VirtualUObjectDelegate.AddUObject(TestActor, &AEngineTestTickActor::VirtualTick)
792     Вызывает WeakLambdaDelegate.AddWeakLambda(TestActor, [TestActor]() {TestActor->DoTick(); })
793     Вызывает VirtualWeakLambdaDelegate.AddWeakLambda(TestActor, [TestActor]() {TestActor->VirtualTick(); })
796   Если (IsTestEnabled(TEXT("TaskGraph"), false))
799     Объявляет — FGraphEventArray GraphEvents;
800     Вызывает GraphEvents.Reserve(TestActors.Num())
802     Вызывает ResetTestActors()
804     Вызывает LOG_SCOPE_TIME(TaskGraphConstructAndWait)
805     Цикл — for (int32 i = 0; i < TickCount; i++)
807       Перебор — for (AEngineTestTickActor* TestActor : TestActors)
809         Объявляет — TGraphTask<FEngineTestTickSimpleTask>* TaskPtr = TGraphTask<FEngineTestTickSimpleTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndHold(TestActor, ENamedThreads::GameThread);
810         Вызывает GraphEvents.Emplace(TaskPtr->GetCompletionEvent())
814       Перебор — for (FGraphEventRef& GraphEventRef : GraphEvents)
816         Вызывает GraphEventRef->Unlock()
819       Вызывает FTaskGraphInterface::Get().ProcessUntilTasksComplete(GraphEvents, ENamedThreads::GameThread)
820       Вызывает GraphEvents.Reset()
823       Вызывает TickTestWorld()
826     Вызывает CheckTickCount(TEXT("TaskGraph"), TickCount)
829   Если (IsTestEnabled(TEXT("BaseTask"), false))
832     Объявляет — TArray<UE::Tasks::FTask> TaskArray;
833     Вызывает TaskArray.Reserve(TestActors.Num())
835     Вызывает ResetTestActors()
837     Вызывает LOG_SCOPE_TIME(BaseTask)
838     Цикл — for (int32 i = 0; i < TickCount; i++)
840       Перебор — for (AEngineTestTickActor* TestActor : TestActors)
842         Вызывает TaskArray.Add(UE::Tasks::Launch(UE_SOURCE_LOCATION, [TestActor] { TestActor->VirtualTick(); }, UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadNormalPri ))
851       Объявляет — UE::Tasks::FTask ReturnTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [] {}, TaskArray, UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadNormalPri);
857       Вызывает ReturnTask.Wait()
858       Вызывает TaskArray.Reset()
861       Вызывает TickTestWorld()
864     Вызывает CheckTickCount(TEXT("BaseTask"), TickCount)
867   Если (IsTestEnabled(TEXT("WorldTSTicker"), true))
869     Объявляет — FTSTicker TSTicker;
870     Перебор — for (AEngineTestTickActor* TestActor : TestActors)
872       Вызывает TSTicker.AddTicker(FTickerDelegate::CreateWeakLambda(TestActor, [TestActor](float) {TestActor->VirtualTick(); return true; }), 0.0f)
875     Вызывает ResetTestActors()
877     Вызывает LOG_SCOPE_TIME(WorldTSTicker)
878     Цикл — for (int32 i = 0; i < TickCount; i++)
880       Вызывает TickTestWorld()
881       Вызывает TSTicker.Tick(DeltaTime)
884     Вызывает CheckTickCount(TEXT("WorldTSTicker"), TickCount)
885     Вызывает TSTicker.Reset()
888   Если (IsTestEnabled(TEXT("GameplayMessageSystem"), false))
890     Объявляет — const FAsyncMessageId TickTestMessageId = { TickTestMessageTag };
891     Объявляет — auto PayloadTickFunction = [](const FAsyncMessage& Message) { const FEngineTestTickPayload* Data = Message.GetPayloadData<const FEngineTestTickPayload>(); if (Data) { AEngineTestTickActor* TargetActor = Data->TargetActor.Get(); if (ensure(TargetActor)) { TargetActor->VirtualTick(); } } };
904     Объявляет — TSharedPtr<FAsyncGameplayMessageSystem> GameplaySystem = UAsyncMessageWorldSubsystem::GetSharedMessageSystem<FAsyncGameplayMessageSystem>(GetTestWorld());
905     Если (ensure(GameplaySystem))
907       Объявляет — const FAsyncMessageHandle ListenerHandle = GameplaySystem->BindListener(TickTestMessageId, PayloadTickFunction);
909       Объявляет — FEngineTestTickPayload PayloadData;
910       Объявляет — FConstStructView PayloadView = FConstStructView::Make<FEngineTestTickPayload>(PayloadData);
912       Вызывает ResetTestActors()
914       Вызывает LOG_SCOPE_TIME(GameplayMessageSystem)
915       Цикл — for (int32 i = 0; i < TickCount; i++)
917         Перебор — for (AEngineTestTickActor* TestActor : TestActors)
919           Записывает в PayloadData.TargetActor значение TestActor
920           Вызывает GameplaySystem->QueueMessageForBroadcast(TickTestMessageId, PayloadView)
924         Вызывает TickTestWorld()
927       Вызывает CheckTickCount(TEXT("GameplayMessageSystem"), TickCount)
929       Вызывает GameplaySystem->UnbindListener(ListenerHandle)
933   Если (IsTestEnabled(TEXT("MassProcessor"), false))
935     Объявляет — FMassEntityManager* EntityManager = UE::Mass::Utils::GetEntityManager(GetTestWorld());
937     Объявляет — TArray<const UScriptStruct*> Fragments = { FEngineTestTickPayload::StaticStruct() };
938     Объявляет — FMassArchetypeHandle TickArchetype = EntityManager->CreateArchetype(Fragments);
940     Объявляет — UEngineTickTestProcessor* Processor = NewObject<UEngineTickTestProcessor>();
941     Вызывает Processor->CallInitialize(GetTransientPackage(), EntityManager->AsShared())
942     Вызывает Processor->EntityQuery.AddRequirement<FEngineTestTickPayload>(EMassFragmentAccess::ReadOnly)
943     Записывает в Processor->ForEachEntityChunkExecutionFunction значение [](FMassExecutionContext& Context) { const TConstArrayView<FEngineTestTickPayload> TickPayloads = Context.GetFragmentView<FEngineTestTickPayload>(); for (const FEngineTestTickPayload& Payload : TickPayloads) { AEngineTestTickActor* TargetActor = Payload.TargetActor.Get(); if (ensure(TargetActor)) { TargetActor->VirtualTick(); } } }
956     Объявляет — TArray<FMassEntityHandle> TickEntities;
957     Вызывает EntityManager->BatchCreateEntities(TickArchetype, TestActors.Num(), TickEntities)
959     Цикл — for (int32 i = 0; i < TestActors.Num(); i++)
961       Вызывает check(TickEntities.IsValidIndex(i))
964       Объявляет — FEngineTestTickPayload& Payload = EntityManager->GetFragmentDataChecked<FEngineTestTickPayload>(TickEntities[i]);
965       Записывает в Payload.TargetActor значение TestActors[i]
968     Объявляет — TSharedRef<FMassProcessingPhaseManager> PhaseManager = InitializeMassProcessing(EntityManager, Processor);
970     Вызывает ResetTestActors()
972     Вызывает LOG_SCOPE_TIME(MassProcessor)
973     Цикл — for (int32 i = 0; i < TickCount; i++)
976       Вызывает TickTestWorld()
979     Вызывает CheckTickCount(TEXT("MassProcessor"), TickCount)
981     Вызывает EntityManager->BatchDestroyEntities(TickEntities)
983     Вызывает PhaseManager->Deinitialize()
986   Объявляет — UE::Tick::FTaskSyncManager* SyncManager = UE::Tick::FTaskSyncManager::Get();
987   Если (IsTestEnabled(TEXT("TaskSyncManager"), true) && SyncManager)
989     Объявляет — FName TestSourceName("EngineTestSource");
991     Объявляет — FName TestTaskName("EngineTestTask");
992     Объявляет — UE::Tick::FSyncPointDescription TestTaskDescription;
993     Записывает в TestTaskDescription.RegisteredName значение TestTaskName
994     Записывает в TestTaskDescription.SourceName значение TestSourceName
995     Записывает в TestTaskDescription.EventType значение UE::Tick::ESyncPointEventType::GameThreadTask
996     Записывает в TestTaskDescription.ActivationRules значение UE::Tick::ESyncPointActivationRules::AlwaysActivate
997     Записывает в TestTaskDescription.FirstPossibleTickGroup значение TG_PrePhysics
998     Записывает в TestTaskDescription.LastPossibleTickGroup значение TG_PrePhysics
999     Вызывает ensure(SyncManager->RegisterNewSyncPoint(TestTaskDescription))
1002     Вызывает TickTestWorld()
1004     Объявляет — UE::Tick::FSyncPointId TestTaskSyncPoint = SyncManager->FindSyncPoint(GetTestWorld(), TestTaskName);
1006     Объявляет — TArray<UE::Tick::FActiveSyncWorkHandle> WorkHandles;
1008     Перебор — for (AEngineTestTickActor* TestActor : TestActors)
1010       Объявляет — UE::Tick::FActiveSyncWorkHandle WorkHandle;
1011       Вызывает SyncManager->RegisterWorkHandle(TestTaskSyncPoint, WorkHandle)
1013       Вызывает ensure(WorkHandle.RequestWork(&TestActor->PrimaryActorTick, UE::Tick::ESyncWorkRepetition::EveryFrame))
1014       Вызывает WorkHandles.Add(MoveTemp(WorkHandle))
1017     Вызывает ResetTestActors()
1019     Вызывает LOG_SCOPE_TIME(TaskSyncManager)
1020     Цикл — for (int32 i = 0; i < TickCount; i++)
1022       Вызывает TickTestWorld()
1025     Вызывает CheckTickCount(TEXT("TaskSyncManager"), TickCount)
1027     Вызывает WorkHandles.Reset()
1028     Вызывает ensure(SyncManager->UnregisterSyncPoint(TestTaskDescription.RegisteredName, TestTaskDescription.SourceName))
1029     Вызывает SyncManager->ReloadRegisteredData()
1032   Если (IsTestEnabled(TEXT("WorldTimerManager"), true))
1034     Объявляет — FTimerManager& TimerManager = GetTestWorld()->GetTimerManager();
1035     Объявляет — TArray<FTimerHandle> TimerHandles;
1036     Вызывает TimerHandles.Reserve(TestActors.Num())
1037     Перебор — for (AEngineTestTickActor* TestActor : TestActors)
1039       Объявляет — FTimerHandle& TimerHandle = TimerHandles.AddDefaulted_GetRef();
1040       Вызывает TimerManager.SetTimer(TimerHandle, FTimerDelegate::CreateWeakLambda(TestActor, [TestActor]() {TestActor->VirtualTick(); }), 0.001f, FTimerManagerTimerParameters{ .bLoop = true, .bMaxOncePerFrame = true, .FirstDelay = 0.0f })
1045     Вызывает TickTestWorld()
1047     Вызывает ResetTestActors()
1049     Вызывает LOG_SCOPE_TIME(WorldTimerManager)
1050     Цикл — for (int32 i = 0; i < TickCount; i++)
1052       Вызывает TickTestWorld()
1055     Вызывает CheckTickCount(TEXT("WorldTimerManager"), TickCount)
1056     Перебор — for (FTimerHandle& TimerHandle : TimerHandles)
1058       Вызывает TimerManager.ClearTimer(TimerHandle)
1059       Вызывает ensure(!TimerHandle.IsValid())
1061     Вызывает TimerHandles.Empty()
1064   Если (IsTestEnabled(TEXT("WorldTickableFast"), true))
1067     Объявляет — TArray<FEngineTestTickActorTickableFast> FastTickables;
1068     Вызывает FastTickables.Reserve(TestActors.Num())
1069     Перебор — for (AEngineTestTickActor* TestActor : TestActors)
1071       Вызывает FastTickables.Emplace(TestActor)
1074     Вызывает ResetTestActors()
1076     Вызывает LOG_SCOPE_TIME(WorldTickableFast)
1077     Цикл — for (int32 i = 0; i < TickCount; i++)
1079       Вызывает TickTestWorld()
1082     Вызывает CheckTickCount(TEXT("WorldTickableFast"), TickCount)
1083     Вызывает FastTickables.Empty()
1086   Если (IsTestEnabled(TEXT("WorldTickableSlow"), false))
1089     Объявляет — TArray<FEngineTestTickActorTickableSlow> SlowTickables;
1090     Вызывает SlowTickables.Reserve(TestActors.Num())
1091     Перебор — for (AEngineTestTickActor* TestActor : TestActors)
1093       Вызывает SlowTickables.Emplace(TestActor)
1096     Вызывает ResetTestActors()
1098     Вызывает LOG_SCOPE_TIME(WorldTickableSlow)
1099     Цикл — for (int32 i = 0; i < TickCount; i++)
1101       Вызывает TickTestWorld()
1104     Вызывает CheckTickCount(TEXT("WorldTickableSlow"), TickCount)
1105     Вызывает SlowTickables.Empty()
1110   Если (IsTestEnabled(TEXT("LoopDoTick"), true))
1113     Вызывает ResetTestActors()
1115     Вызывает LOG_SCOPE_TIME(LoopDoTick)
1116     Цикл — for (int32 i = 0; i < TickCount; i++)
1118       Вызывает TickTestWorld()
1119       Перебор — for (AEngineTestTickActor* TestActor : TestActors)
1121         Вызывает TestActor->DoTick()
1125     Вызывает CheckTickCount(TEXT("LoopDoTick"), TickCount)
1128   Если (IsTestEnabled(TEXT("LoopVirtualTick"), false))
1130     Вызывает ResetTestActors()
1132     Вызывает LOG_SCOPE_TIME(LoopVirtualTick)
1133     Цикл — for (int32 i = 0; i < TickCount; i++)
1135       Вызывает TickTestWorld()
1136       Перебор — for (AEngineTestTickActor* TestActor : TestActors)
1138         Вызывает TestActor->VirtualTick()
1142     Вызывает CheckTickCount(TEXT("LoopVirtualTick"), TickCount)
1145   Если (IsTestEnabled(TEXT("LoopExecuteTick"), true))
1147     Вызывает ResetTestActors()
1149     Объявляет — FGraphEventRef FakeEvent;
1150     Вызывает LOG_SCOPE_TIME(LoopExecuteTick)
1151     Цикл — for (int32 i = 0; i < TickCount; i++)
1153       Вызывает TickTestWorld()
1154       Перебор — for (AEngineTestTickActor* TestActor : TestActors)
1157         Вызывает TestActor->PrimaryActorTick.ExecuteTick(DeltaTime, LEVELTICK_All, ENamedThreads::GameThread, FakeEvent)
1162     Вызывает CheckTickCount(TEXT("LoopExecuteTick"), TickCount)
1165   Если (IsTestEnabled(TEXT("LambdaDelegate"), true))
1167     Вызывает ResetTestActors()
1169     Вызывает LOG_SCOPE_TIME(LambdaDelegate)
1170     Цикл — for (int32 i = 0; i < TickCount; i++)
1172       Вызывает TickTestWorld()
1173       Вызывает LambdaDelegate.Broadcast()
1176     Вызывает CheckTickCount(TEXT("LambdaDelegate"), TickCount)
1177     Вызывает LambdaDelegate.Clear()
1180   Если (IsTestEnabled(TEXT("VirtualLambdaDelegate"), false))
1182     Вызывает ResetTestActors()
1184     Вызывает LOG_SCOPE_TIME(VirtualLambdaDelegate)
1185     Цикл — for (int32 i = 0; i < TickCount; i++)
1187       Вызывает TickTestWorld()
1188       Вызывает VirtualLambdaDelegate.Broadcast()
1191     Вызывает CheckTickCount(TEXT("VirtualLambdaDelegate"), TickCount)
1192     Вызывает VirtualLambdaDelegate.Clear()
1195   Если (IsTestEnabled(TEXT("UObjectDelegate"), false))
1197     Вызывает ResetTestActors()
1199     Вызывает LOG_SCOPE_TIME(UObjectDelegate)
1200     Цикл — for (int32 i = 0; i < TickCount; i++)
1202       Вызывает TickTestWorld()
1203       Вызывает UObjectDelegate.Broadcast()
1206     Вызывает CheckTickCount(TEXT("UObjectDelegate"), TickCount)
1207     Вызывает UObjectDelegate.Clear()
1210   Если (IsTestEnabled(TEXT("VirtualUObjectDelegate"), false))
1212     Вызывает ResetTestActors()
1214     Вызывает LOG_SCOPE_TIME(VirtualUObjectDelegate)
1215     Цикл — for (int32 i = 0; i < TickCount; i++)
1217       Вызывает TickTestWorld()
1218       Вызывает VirtualUObjectDelegate.Broadcast()
1221     Вызывает CheckTickCount(TEXT("VirtualUObjectDelegate"), TickCount)
1222     Вызывает VirtualUObjectDelegate.Clear()
1225   Если (IsTestEnabled(TEXT("WeakLambdaDelegate"), false))
1227     Вызывает ResetTestActors()
1229     Вызывает LOG_SCOPE_TIME(WeakLambdaDelegate)
1230     Цикл — for (int32 i = 0; i < TickCount; i++)
1232       Вызывает TickTestWorld()
1233       Вызывает WeakLambdaDelegate.Broadcast()
1236     Вызывает CheckTickCount(TEXT("WeakLambdaDelegate"), TickCount)
1237     Вызывает WeakLambdaDelegate.Clear()
1240   Если (IsTestEnabled(TEXT("VirtualWeakLambdaDelegate"), true))
1242     Вызывает ResetTestActors()
1244     Вызывает LOG_SCOPE_TIME(VirtualWeakLambdaDelegate)
1245     Цикл — for (int32 i = 0; i < TickCount; i++)
1247       Вызывает TickTestWorld()
1248       Вызывает VirtualWeakLambdaDelegate.Broadcast()
1251     Вызывает CheckTickCount(TEXT("VirtualWeakLambdaDelegate"), TickCount)
1252     Вызывает VirtualWeakLambdaDelegate.Clear()
1255 Возвращает DestroyTestWorld() && !ReportAnyErrors()
```

<a id="sym-816614"></a>

## FPerfTickTest::RunTest::__anonfaa71dac0302

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 711 · function

```
FPerfTickTest::RunTest::__anonfaa71dac0302(FString InString, bool bEnableByDefault = true)
```

Лямбда AST · строки 711–717

```
710 Захват лямбды — [TestsToRun]
712 Если (TestsToRun.Contains(InString) || (bEnableByDefault && TestsToRun.Num() == 0))
714   Возвращает true
716 Возвращает false
```

<a id="sym-816615"></a>

## FPerfTickTest::RunTest::__anonfaa71dac0402

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 788 · function

```
FPerfTickTest::RunTest::__anonfaa71dac0402()
```

Лямбда AST · строки 788–788

```
788 Захват лямбды — [TestActor]
788 Вызывает TestActor->DoTick()
```

<a id="sym-816616"></a>

## FPerfTickTest::RunTest::__anonfaa71dac0502

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 789 · function

```
FPerfTickTest::RunTest::__anonfaa71dac0502()
```

Лямбда AST · строки 789–789

```
789 Захват лямбды — [TestActor]
789 Вызывает TestActor->VirtualTick()
```

<a id="sym-816617"></a>

## FPerfTickTest::RunTest::__anonfaa71dac0602

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 792 · function

```
FPerfTickTest::RunTest::__anonfaa71dac0602()
```

Лямбда AST · строки 792–792

```
792 Захват лямбды — [TestActor]
792 Вызывает TestActor->DoTick()
```

<a id="sym-816618"></a>

## FPerfTickTest::RunTest::__anonfaa71dac0702

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 793 · function

```
FPerfTickTest::RunTest::__anonfaa71dac0702()
```

Лямбда AST · строки 793–793

```
793 Захват лямбды — [TestActor]
793 Вызывает TestActor->VirtualTick()
```

<a id="sym-816619"></a>

## FPerfTickTest::RunTest::__anonfaa71dac0802

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 843 · function

```
FPerfTickTest::RunTest::__anonfaa71dac0802
```

Лямбда AST · строки 843–845

```
843 Захват лямбды — [TestActor]
844 Вызывает TestActor->VirtualTick()
```

<a id="sym-816620"></a>

## FPerfTickTest::RunTest::__anonfaa71dac0902

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 852 · function

```
FPerfTickTest::RunTest::__anonfaa71dac0902
```

Лямбда AST · строки 852–852

```
852 Захват лямбды — []
852 Пустое тело функции.
```

<a id="sym-816621"></a>

## FPerfTickTest::RunTest::__anonfaa71dac0a02

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 872 · function

```
FPerfTickTest::RunTest::__anonfaa71dac0a02(float)
```

Лямбда AST · строки 872–872

```
872 Захват лямбды — [TestActor]
872 Вызывает TestActor->VirtualTick()
872 Возвращает true
```

<a id="sym-816622"></a>

## FPerfTickTest::RunTest::__anonfaa71dac0b02

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 892 · function

```
FPerfTickTest::RunTest::__anonfaa71dac0b02(const FAsyncMessage& Message)
```

Лямбда AST · строки 892–902

```
891 Захват лямбды — []
893 Объявляет — const FEngineTestTickPayload* Data = Message.GetPayloadData<const FEngineTestTickPayload>();
894 Если (Data)
896   Объявляет — AEngineTestTickActor* TargetActor = Data->TargetActor.Get();
897   Если (ensure(TargetActor))
899     Вызывает TargetActor->VirtualTick()
```

<a id="sym-816623"></a>

## FPerfTickTest::RunTest::__anonfaa71dac0c02

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 944 · function

```
FPerfTickTest::RunTest::__anonfaa71dac0c02(FMassExecutionContext& Context)
```

Лямбда AST · строки 944–954

```
943 Захват лямбды — []
945 Объявляет — const TConstArrayView<FEngineTestTickPayload> TickPayloads = Context.GetFragmentView<FEngineTestTickPayload>();
946 Перебор — for (const FEngineTestTickPayload& Payload : TickPayloads)
948   Объявляет — AEngineTestTickActor* TargetActor = Payload.TargetActor.Get();
949   Если (ensure(TargetActor))
951     Вызывает TargetActor->VirtualTick()
```

<a id="sym-816624"></a>

## FPerfTickTest::RunTest::__anonfaa71dac0d02

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/EngineRuntimeTests.cpp, строка 1040 · function

```
FPerfTickTest::RunTest::__anonfaa71dac0d02()
```

Лямбда AST · строки 1040–1040

```
1040 Захват лямбды — [TestActor]
1040 Вызывает TestActor->VirtualTick()
```

<a id="sym-816625"></a>

## FRuntimeTestsModule::StartupModule

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/RuntimeTests.cpp, строка 9 · function

```
void FRuntimeTestsModule::StartupModule()
```

AST · строки 9–14

```
12 Записывает в FCompareBasepassShadersAutomationTestInstance значение new FCompareBasepassShaders( TEXT("FCompareBasepassShaders") )
13 Вызывает check(FCompareBasepassShadersAutomationTestInstance != nullptr)
```

<a id="sym-816626"></a>

## FRuntimeTestsModule::ShutdownModule

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/RuntimeTests.cpp, строка 16 · function

```
void FRuntimeTestsModule::ShutdownModule()
```

AST · строки 16–21

```
20 Операция — delete FCompareBasepassShadersAutomationTestInstance
```

<a id="sym-816627"></a>

## CreateFuzzingHostObject

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Scripting/ScriptFuzzingTests.cpp, строка 10 · function

```
UObject * CreateFuzzingHostObject(UWorld * World,UClass * DesiredClass,TArray<UObject * > & CreatedHosts)
```

AST · строки 10–70

```
12 Объявляет — UObject* Result = nullptr;
13 Если (!DesiredClass->HasAnyClassFlags(CLASS_Abstract))
15   Если (DesiredClass->IsChildOf(AActor::StaticClass()))
17     Если (DesiredClass->HasAnyClassFlags(CLASS_NotPlaceable))
19       Вызывает UE_LOGF(LogTemp, Warning, "Cannot fuzz non-static methods in %ls%ls as it is marked NotPlaceable", DesiredClass->GetPrefixCPP(), *DesiredClass->GetName())
21     Иначе
23       Объявляет — FActorSpawnParameters SpawnParams;
24       Записывает в SpawnParams.bNoFail значение true
25       Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
26       Записывает в Result значение World->SpawnActor<AActor>(DesiredClass, FTransform::Identity, SpawnParams)
29   Иначе
31     Объявляет — UObject* Outer = GetTransientPackage();
32     Объявляет — UClass* DesiredWithin = DesiredClass->ClassWithin;
33     Если (DesiredWithin == UObject::StaticClass())
35       Записывает в DesiredWithin значение nullptr
38     Если ((DesiredWithin == nullptr) && DesiredClass->IsChildOf(UActorComponent::StaticClass()))
40       Записывает в DesiredWithin значение AActor::StaticClass()
43     Если ((DesiredWithin != nullptr) && !Outer->GetClass()->IsChildOf(DesiredWithin))
45       Вызывает UE_LOGF(LogTemp, Log, "%ls%ls has a desired class within of %ls", DesiredClass->GetPrefixCPP(), *DesiredClass->GetName(), *DesiredWithin->GetName())
46       Записывает в Outer значение CreateFuzzingHostObject(World, DesiredWithin, /*inout*/ CreatedHosts)
49     Если (Outer != nullptr)
51       Записывает в Result значение NewObject<UObject>(Outer, DesiredClass)
53     Иначе
55       Вызывает UE_LOGF(LogTemp, Warning, "Cannot fuzz non-static methods in %ls%ls, was unable to create an appropriate outer to satisify a ClassWithin constraint", DesiredClass->GetPrefixCPP(), *DesiredClass->GetName())
59 Иначе
61   Вызывает UE_LOGF(LogTemp, Warning, "Cannot fuzz non-static methods in %ls%ls as it is marked Abstract; we might be able to in derived classes", DesiredClass->GetPrefixCPP(), *DesiredClass->GetName())
64 Если (Result != nullptr)
66   Вызывает CreatedHosts.Add(Result)
69 Возвращает Result
```

<a id="sym-816628"></a>

## __anon0b6342760102

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Scripting/ScriptFuzzingTests.cpp, строка 78 · function

```
__anon0b6342760102(const TArray<FString>& Params, UWorld* World)
```

Лямбда AST · строки 78–189

```
77 Захват лямбды — []
79 Объявляет — FEditorScriptExecutionGuard AllowScriptExec;
86 Объявляет — TArray<FString> BannedPackageNames;
88 Вызывает BannedPackageNames.Add(TEXT("UnrealEd"))
90 Вызывает BannedPackageNames.Add(TEXT("UMG"))
92 Вызывает BannedPackageNames.Add(TEXT("OculusHMD"))
95 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
97   Объявляет — UClass* TestClass = *ClassIt;
98   Если (TestClass->HasAnyClassFlags(CLASS_Native))
101     Объявляет — const FString OutermostPackageName = TestClass->GetOutermost()->GetName();
102     Объявляет — bool bBanned = false;
103     Перебор — for (const FString& BannedPackageName : BannedPackageNames)
105       Если (OutermostPackageName.Contains(BannedPackageName))
107         Записывает в bBanned значение true
108         Выходит из ближайшего цикла или switch — break;
111     Если (bBanned)
113       Переходит к следующей итерации — continue;
117     Объявляет — bool bHasFunctions = false;
118     Объявляет — bool bHasNonStaticFunctions = false;
119     Цикл — for (TFieldIterator<UFunction> FuncIt(TestClass); FuncIt; ++FuncIt)
121       Объявляет — UFunction* Function = *FuncIt;
122       Если (Function->HasAnyFunctionFlags(FUNC_BlueprintCallable | FUNC_BlueprintPure))
124         Записывает в bHasFunctions значение true
125         Если (!Function->HasAnyFunctionFlags(FUNC_Static))
127           Записывает в bHasNonStaticFunctions значение true
132     Если (bHasFunctions)
135       Объявляет — TArray<UObject*> CreatedHosts;
136       Объявляет — UObject* CreatedInstance = nullptr;
137       Если (bHasNonStaticFunctions)
139         Записывает в CreatedInstance значение CreateFuzzingHostObject(World, TestClass, /*out*/ CreatedHosts)
142       Объявляет — int32 NumFunctionsWeFailedToFuzzDueToNoObject = 0;
145       Цикл — for (TFieldIterator<UFunction> FuncIt(TestClass); FuncIt; ++FuncIt)
147         Объявляет — UFunction* Function = *FuncIt;
148         Если (Function->HasAnyFunctionFlags(FUNC_BlueprintCallable | FUNC_BlueprintPure))
150           Объявляет — UObject* TestInstance = Function->HasAnyFunctionFlags(FUNC_Static) ? TestClass->GetDefaultObject() : CreatedInstance;
152           Если (TestInstance != nullptr)
154             Вызывает UE_LOGF(LogTemp, Log, "Fuzzing %ls%ls::%ls() on %ls", TestClass->GetPrefixCPP(), *TestClass->GetName(), *Function->GetName(), *TestInstance->GetName())
159             Объявляет — FString CallStr = FString::Printf(TEXT("%s"), *Function->GetName());
161             Вызывает TestInstance->CallFunctionByNameWithArguments(*CallStr, *GLog, nullptr, /*bForceCallWithNonExec=*/ true)
163           Иначе
165             Если (!TestClass->HasAnyClassFlags(CLASS_Abstract))
167               Операция — ++NumFunctionsWeFailedToFuzzDueToNoObject
173       Если (NumFunctionsWeFailedToFuzzDueToNoObject > 0)
175         Вызывает UE_LOGF(LogTemp, Warning, "Failed to fuzz %d non-static functions on %ls%ls because we could not make an object to test it on", NumFunctionsWeFailedToFuzzDueToNoObject, TestClass->GetPrefixCPP(), *TestClass->GetName())
179       Перебор — for (UObject* CreatedHost : CreatedHosts)
181         Если (CreatedHost->IsA(AActor::StaticClass()))
183           Вызывает World->DestroyActor(CastChecked<AActor>(CreatedHost))
```

<a id="sym-816629"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(ShaderComparisonTests,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-816630"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 35 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FViewportScreenshotCommand,FString,ScreenshotFileName)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
Latent command to take a screenshot of the viewport
```

<a id="sym-816631"></a>

## FViewportScreenshotCommand::Update

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 37 · function

```
bool FViewportScreenshotCommand::Update()
```

AST · строки 37–44

```
39 Объявляет — const bool bShowUI = false;
40 Объявляет — const bool bAddFilenameSuffix = false;
41 Вызывает FScreenshotRequest::RequestScreenshot( ScreenshotFileName, bShowUI, bAddFilenameSuffix )
42 Вызывает UE_LOGF(ShaderComparisonTests, Log, "Taking Screenshot %ls.", *ScreenshotFileName)
43 Возвращает true
```

<a id="sym-816632"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 49 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FGetAverageUnitTimes,std::shared_ptr<TArray<float>>,AverageTimes)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
Latent command to get performance numbers
```

<a id="sym-816633"></a>

## FGetAverageUnitTimes::Update

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 51 · function

```
bool FGetAverageUnitTimes::Update()
```

AST · строки 51–55

```
53 Вызывает GEngine->GetAverageUnitTimes(*AverageTimes)
54 Возвращает true
```

<a id="sym-816634"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 60 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FSetCamera,FTransform,Transform)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
Latent command to set the camera
```

<a id="sym-816635"></a>

## FSetCamera::Update

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 62 · function

```
bool FSetCamera::Update()
```

AST · строки 62–80

```
64 Вызывает check(GEngine->GetWorldContexts().Num() == 1)
65 Объявляет — const auto& WorldContext = GEngine->GetWorldContexts()[0];
66 Вызывает check(WorldContext.WorldType == EWorldType::Game)
68 Объявляет — auto Camera = WorldContext.World()->SpawnActor<ACameraActor>();
69 Вызывает Camera->SetActorTransform(Transform)
70 Вызывает Camera->GetCameraComponent()->Activate()
71 Объявляет — APlayerController* PlayerController = UGameplayStatics::GetPlayerController(WorldContext.World(), 0);
72 Если (!PlayerController)
74   Вызывает UE_LOGF(ShaderComparisonTests, Error, "Unable to get PlayerController")
75   Возвращает true
77 Вызывает PlayerController->SetViewTarget(Camera, FViewTargetTransitionParams())
78 Вызывает UE_LOGF(ShaderComparisonTests, Log, "Modifying camera.")
79 Возвращает true
```

<a id="sym-816636"></a>

## FCompareBasepassShaders::GetTests

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 85 · function

```
void FCompareBasepassShaders::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 85–89

```
87 Вызывает OutBeautifiedNames.Add("FP16")
88 Вызывает OutTestCommands.Add("EXPERIMENTAL_FP16")
```

<a id="sym-816637"></a>

## FCompareBasepassShaders::RunTest

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 97 · function

```
bool FCompareBasepassShaders::RunTest(const FString & Parameters)
```

AST · строки 97–271

```
100 Ветка препроцессора — #if defined(__APPLE__)// && TARGET_OS_IPHONE
101   Операция — #define NUM_CAMERAS 11
102   Объявляет — static FVector Translation[NUM_CAMERAS] = { FVector(5000.0f, 0.0f, 250.0f), FVector(4000.0f, 0.0f, 250.0f), FVector(3300.0f, 0.0f, 250.0f), FVector(3100.0f, 0.0f, 250.0f), FVector(1800.0f, 0.0f, 250.0f), FVector(1200.0f, 0.0f, 250.0f), FVector(500.0f, 0.0f, 250.0f), FVector(0.0f, 0.0f, 250.0f), FVector(-700.0f, -100.0f, 400.0f), FVector(-1600.0f, -100.0f, 400.0f), FVector(-4000.0f, 0.0f, 250.0f) };
108   Объявляет — static FVector Rotation[NUM_CAMERAS] = { FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 150.0f) };
114   Ветка препроцессора — #else
115     Операция — #define NUM_CAMERAS 15
116     Объявляет — static FVector Translation[NUM_CAMERAS] = { FVector(5000.0f, 0.0f, 250.0f), FVector(4000.0f, 0.0f, 250.0f), FVector(3300.0f, 0.0f, 250.0f), FVector(3100.0f, 0.0f, 250.0f), FVector(1800.0f, 0.0f, 250.0f), FVector(1200.0f, 0.0f, 250.0f), FVector(500.0f, 0.0f, 250.0f), FVector(0.0f, 0.0f, 250.0f), FVector(-700.0f, -100.0f, 400.0f), FVector(-1600.0f, -100.0f, 400.0f), FVector(-2400.0f, -100.0f, 400.0f), FVector(-4000.0f, 0.0f, 250.0f), FVector(150.0f, -650.0f, 250.0f), FVector(1000.0f, -650.0f, 250.0f), FVector(1900.0f, -650.0f, 250.0f) };
123     Объявляет — static FVector Rotation[NUM_CAMERAS] = { FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 90.0f), FVector(0.0f, 0.0f, 150.0f), FVector(0.0f, 0.0f, 270.0f), FVector(0.0f, 0.0f, 270.0f), FVector(0.0f, 0.0f, 270.0f) };
132 Вызывает check(Parameters.Equals("EXPERIMENTAL_FP16"))
133 Если (!GEngine)
135   Возвращает false
137 Объявляет — auto AverageTimes = std::make_shared<TArray<float>>();
138 Объявляет — auto FP16AverageTimes = std::make_shared<TArray<float>>();
139 Вызывает AverageTimes->SetNum(4)
140 Вызывает FP16AverageTimes->SetNum(4)
143 Объявляет — TArray<FString> ShaderNames = { FPaths::EngineDir() + "Shaders/Public/FP16Math.ush" };
144 Объявляет — auto FileStrings = std::make_shared<TArray<FString>>();
145 Вызывает FileStrings->SetNum(ShaderNames.Num())
146 Объявляет — FString MapName = "TM-ShaderModels";
147 Объявляет — TArray<FString> ScreenshotFileName, FP16ScreenshotFileName;
148 Объявляет — TArray<FString> RealScreenshotFileName, RealFP16ScreenshotFileName;
149 Вызывает ScreenshotFileName.SetNum(NUM_CAMERAS)
150 Вызывает RealScreenshotFileName.SetNum(NUM_CAMERAS)
151 Вызывает FP16ScreenshotFileName.SetNum(NUM_CAMERAS)
152 Вызывает RealFP16ScreenshotFileName.SetNum(NUM_CAMERAS)
153 Цикл — for (int i = 0; i < NUM_CAMERAS; ++i)
155   Объявляет — FString CompareBasepassShadersTestName = FString::Printf(TEXT("CompareBasepassShaders_Game/%s/%d"), *FPaths::GetBaseFilename(MapName), i);
156   Записывает в ScreenshotFileName[i] значение AutomationCommon::GetScreenshotPath(CompareBasepassShadersTestName)
157   Записывает в CompareBasepassShadersTestName значение FString::Printf(TEXT("Incoming/CompareBasepassShaders_Game/%s/%d"), *FPaths::GetBaseFilename(MapName), i)
158   Записывает в RealScreenshotFileName[i] значение AutomationCommon::GetScreenshotPath(CompareBasepassShadersTestName)
159   Записывает в RealScreenshotFileName[i] значение "../../../" + RealScreenshotFileName[i]
160   Записывает в CompareBasepassShadersTestName значение FString::Printf(TEXT("CompareBasepassShaders_Game/%s_fp16/%d"), *FPaths::GetBaseFilename(MapName), i)
161   Записывает в FP16ScreenshotFileName[i] значение AutomationCommon::GetScreenshotPath(CompareBasepassShadersTestName)
162   Записывает в CompareBasepassShadersTestName значение FString::Printf(TEXT("Incoming/CompareBasepassShaders_Game/%s_fp16/%d"), *FPaths::GetBaseFilename(MapName), i)
163   Записывает в RealFP16ScreenshotFileName[i] значение AutomationCommon::GetScreenshotPath(CompareBasepassShadersTestName)
164   Записывает в RealFP16ScreenshotFileName[i] значение "../../../" + RealFP16ScreenshotFileName[i]
168 Вызывает AddCommand(new FLoadGameMapCommand(MapName))
169 Вызывает AddCommand(new FWaitForSpecifiedMapToLoadCommand(MapName))
170 Вызывает AddCommand(new FExecStringLatentCommand("recompileshaders changed"))
171 Вызывает AddCommand(new FWaitForShadersToFinishCompilingInGame())
175 Объявляет — FTransform Transform(FQuat::MakeFromEuler(Rotation[NUM_CAMERAS - 1]), Translation[NUM_CAMERAS - 1]);
176 Вызывает AddCommand(new FSetCamera(Transform))
177 Вызывает AddCommand(new FEngineWaitLatentCommand(1.0f))
178 Вызывает AddCommand(new FExecStringLatentCommand("stat unit"))
179 Вызывает AddCommand(new FEngineWaitLatentCommand(5.0f))
180 Вызывает AddCommand(new FGetAverageUnitTimes(AverageTimes))
181 Вызывает AddCommand(new FEngineWaitLatentCommand(5.0f))
182 Вызывает AddCommand(new FGetAverageUnitTimes(AverageTimes))
183 Вызывает AddCommand(new FExecStringLatentCommand("stat unit"))
185 Цикл — for (int i = 0; i < NUM_CAMERAS; ++i)
187   Объявляет — FTransform Transform(FQuat::MakeFromEuler(Rotation[i]), Translation[i]);
188   Вызывает AddCommand(new FSetCamera(Transform))
189   Вызывает AddCommand(new FEngineWaitLatentCommand(1.0f))
190   Вызывает AddCommand(new FViewportScreenshotCommand(ScreenshotFileName[i]))
191   Вызывает AddCommand(new FEngineWaitLatentCommand(1.5f))
194 Вызывает AddCommand(new FDelayedFunctionLatentCommand([=] { FString str; FString DefineStr = FString("#define ") + Parameters + " 1\n"; for (int i = 0; i < ShaderNames.Num(); ++i) { FFileHelper::LoadFileToString((*FileStrings)[i], *ShaderNames[i]); str = DefineStr + (*FileStrings)[i]; FFileHelper::SaveStringToFile(str, *ShaderNames[i]); UE_LOGF(ShaderComparisonTests, Log, "Modifying shader %ls.", *ShaderNames[i]); } }))
206 Вызывает AddCommand(new FExecStringLatentCommand("recompileshaders changed"))
207 Вызывает AddCommand(new FWaitForShadersToFinishCompilingInGame())
211 Объявляет — FTransform Transform(FQuat::MakeFromEuler(Rotation[NUM_CAMERAS - 1]), Translation[NUM_CAMERAS - 1]);
212 Вызывает AddCommand(new FSetCamera(Transform))
213 Вызывает AddCommand(new FEngineWaitLatentCommand(1.0f))
214 Вызывает AddCommand(new FExecStringLatentCommand("stat unit"))
215 Вызывает AddCommand(new FEngineWaitLatentCommand(5.0f))
216 Вызывает AddCommand(new FGetAverageUnitTimes(FP16AverageTimes))
217 Вызывает AddCommand(new FEngineWaitLatentCommand(5.0f))
218 Вызывает AddCommand(new FGetAverageUnitTimes(FP16AverageTimes))
219 Вызывает AddCommand(new FExecStringLatentCommand("stat unit"))
221 Цикл — for (int i = 0; i < NUM_CAMERAS; ++i)
223   Объявляет — FTransform Transform(FQuat::MakeFromEuler(Rotation[i]), Translation[i]);
224   Вызывает AddCommand(new FSetCamera(Transform))
225   Вызывает AddCommand(new FEngineWaitLatentCommand(1.0f))
226   Вызывает AddCommand(new FViewportScreenshotCommand(FP16ScreenshotFileName[i]))
227   Вызывает AddCommand(new FEngineWaitLatentCommand(1.5f))
230 Вызывает AddCommand(new FDelayedFunctionLatentCommand([=] { for (int i = 0; i < ShaderNames.Num(); ++i) { FFileHelper::SaveStringToFile((*FileStrings)[i], *ShaderNames[i]); } }))
237 Вызывает AddCommand(new FDelayedFunctionLatentCommand([=] { float similarity = FLT_MAX; for (int i = 0; i < NUM_CAMERAS; ++i) { FString PathName = FPaths::AutomationDir() + FString::Printf(TEXT("Incoming/CompareBasepassShaders_Game/%s_delta/%d"), *FPaths::GetBaseFilename(MapName), i) / FPlatformProperties::PlatformName(); PathName = PathName + TEXT("_") + AutomationCommon::GetRenderDetailsString(); FPaths::MakePathRelativeTo(PathName, *FPaths::RootDir()); PathName = "../../../" + PathName; UE_LOGF(ShaderComparisonTests, Log, "Screenshots are at %ls and %ls.", *RealScreenshotFileName[i], *RealFP16ScreenshotFileName[i]); UE_LOGF(ShaderComparisonTests, Log, "Difference is stored in %ls", *PathName); #if WITH_EDITOR auto single_similarity = FImageComparer().CompareStructuralSimilarity(RealScreenshotFileName[i], RealFP16ScreenshotFileName[i], FImageComparer::EStructuralSimilarityComponent::Luminance, ""); similarity = single_similarity < similarity ? single_similarity : similarity; UE_LOGF(ShaderComparisonTests, Log, "Similarity is %f after %d.", similarity, i); #endif } UE_LOGF(ShaderComparisonTests, Log, "FP16 ran in %f, with FP32 in %f.", (*FP16AverageTimes)[2], (*AverageTimes)[2]); if ((*FP16AverageTimes)[2] > (*AverageTimes)[2] + 0.2) { UE_LOGF(ShaderComparisonTests, Error, "FP16 is slower than FP32!"); } float PerfDelta = ((*AverageTimes)[2] - (*FP16AverageTimes)[2])/10 + 1; float ImageDelta = (1 - similarity) / 2.f; UE_LOGF(ShaderComparisonTests, Log, "Perf delta is %f and Image delta is %f.", PerfDelta, ImageDelta); if (ImageDelta / PerfDelta > 0.04) { UE_LOGF(ShaderComparisonTests, Error, "The quality detriment doesn't outweigh the performance."); } }))
270 Возвращает true
```

<a id="sym-816638"></a>

## FCompareBasepassShaders::RunTest::__anon1416533d0102

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 194 · function

```
FCompareBasepassShaders::RunTest::__anon1416533d0102
```

Лямбда AST · строки 194–203

```
194 Захват лямбды — [=]
195 Объявляет — FString str;
196 Объявляет — FString DefineStr = FString("#define ") + Parameters + " 1\n";
197 Цикл — for (int i = 0; i < ShaderNames.Num(); ++i)
198   Вызывает FFileHelper::LoadFileToString((*FileStrings)[i], *ShaderNames[i])
199   Записывает в str значение DefineStr + (*FileStrings)[i]
200   Вызывает FFileHelper::SaveStringToFile(str, *ShaderNames[i])
201   Вызывает UE_LOGF(ShaderComparisonTests, Log, "Modifying shader %ls.", *ShaderNames[i])
```

<a id="sym-816639"></a>

## FCompareBasepassShaders::RunTest::__anon1416533d0202

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 230 · function

```
FCompareBasepassShaders::RunTest::__anon1416533d0202
```

Лямбда AST · строки 230–234

```
230 Захват лямбды — [=]
231 Цикл — for (int i = 0; i < ShaderNames.Num(); ++i)
232   Вызывает FFileHelper::SaveStringToFile((*FileStrings)[i], *ShaderNames[i])
```

<a id="sym-816640"></a>

## FCompareBasepassShaders::RunTest::__anon1416533d0302

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Shaders/ShaderComparisonTests.cpp, строка 237 · function

```
FCompareBasepassShaders::RunTest::__anon1416533d0302
```

Лямбда AST · строки 237–267

```
237 Захват лямбды — [=]
239 Объявляет — float similarity = FLT_MAX;
240 Цикл — for (int i = 0; i < NUM_CAMERAS; ++i)
242   Объявляет — FString PathName = FPaths::AutomationDir() + FString::Printf(TEXT("Incoming/CompareBasepassShaders_Game/%s_delta/%d"), *FPaths::GetBaseFilename(MapName), i) / FPlatformProperties::PlatformName();
243   Записывает в PathName значение PathName + TEXT("_") + AutomationCommon::GetRenderDetailsString()
244   Вызывает FPaths::MakePathRelativeTo(PathName, *FPaths::RootDir())
245   Записывает в PathName значение "../../../" + PathName
246   Вызывает UE_LOGF(ShaderComparisonTests, Log, "Screenshots are at %ls and %ls.", *RealScreenshotFileName[i], *RealFP16ScreenshotFileName[i])
247   Вызывает UE_LOGF(ShaderComparisonTests, Log, "Difference is stored in %ls", *PathName)
248   Ветка препроцессора — #if WITH_EDITOR
249     Объявляет — auto single_similarity = FImageComparer().CompareStructuralSimilarity(RealScreenshotFileName[i], RealFP16ScreenshotFileName[i], FImageComparer::EStructuralSimilarityComponent::Luminance, "");
250     Записывает в similarity значение single_similarity < similarity ? single_similarity : similarity
251     Вызывает UE_LOGF(ShaderComparisonTests, Log, "Similarity is %f after %d.", similarity, i)
255 Вызывает UE_LOGF(ShaderComparisonTests, Log, "FP16 ran in %f, with FP32 in %f.", (*FP16AverageTimes)[2], (*AverageTimes)[2])
256 Если ((*FP16AverageTimes)[2] > (*AverageTimes)[2] + 0.2)
258   Вызывает UE_LOGF(ShaderComparisonTests, Error, "FP16 is slower than FP32!")
260 Объявляет — float PerfDelta = ((*AverageTimes)[2] - (*FP16AverageTimes)[2])/10 + 1;
261 Объявляет — float ImageDelta = (1 - similarity) / 2.f;
262 Вызывает UE_LOGF(ShaderComparisonTests, Log, "Perf delta is %f and Image delta is %f.", PerfDelta, ImageDelta)
263 Если (ImageDelta / PerfDelta > 0.04)
265   Вызывает UE_LOGF(ShaderComparisonTests, Error, "The quality detriment doesn't outweigh the performance.")
```

<a id="sym-816641"></a>

## __anon66f55dff0111::CompareTextRange

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Slate/RichTextMarkupProcessingTest.cpp, строка 14 · function

```
bool __anon66f55dff0111::CompareTextRange(const FTextRange & ExpectedRange,const FTextRange & ActualRange)
```

AST · строки 14–17

```
16 Возвращает ExpectedRange.BeginIndex == ActualRange.BeginIndex && ExpectedRange.EndIndex == ActualRange.EndIndex
```

<a id="sym-816642"></a>

## __anon66f55dff0111::CompareMetaData

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Slate/RichTextMarkupProcessingTest.cpp, строка 19 · function

```
bool __anon66f55dff0111::CompareMetaData(const TMap<FString,FTextRange> & ExpectedMetaData,const TMap<FString,FTextRange> & ActualMetaData)
```

AST · строки 19–38

```
21 Если (ExpectedMetaData.Num() != ActualMetaData.Num())
23   Возвращает false
26 Объявляет — const int32 MetaDataCount = ExpectedMetaData.Num();
27 Объявляет — TMap<FString, FTextRange>::TConstIterator ExpectedIterator = ExpectedMetaData.CreateConstIterator();
28 Объявляет — TMap<FString, FTextRange>::TConstIterator ActualIterator = ActualMetaData.CreateConstIterator();
29 Цикл — for(int32 i = 0; i < MetaDataCount; ++i, ++ExpectedIterator, ++ActualIterator)
31   Если ( ExpectedIterator.Key() != ActualIterator.Key() || !( CompareTextRange( ExpectedIterator.Value(), ActualIterator.Value() ) ) )
33     Возвращает false
37 Возвращает true
```

<a id="sym-816643"></a>

## __anon66f55dff0111::CompareRunResults

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Slate/RichTextMarkupProcessingTest.cpp, строка 40 · function

```
bool __anon66f55dff0111::CompareRunResults(const FTextRunParseResults & ExpectedResults,const FTextRunParseResults & ActualResults)
```

AST · строки 40–47

```
42 Возвращает ExpectedResults.Name == ActualResults.Name && CompareTextRange(ExpectedResults.OriginalRange, ActualResults.OriginalRange) && CompareTextRange(ExpectedResults.ContentRange, ActualResults.ContentRange) && CompareMetaData(ExpectedResults.MetaData, ActualResults.MetaData)
```

<a id="sym-816644"></a>

## __anon66f55dff0111::CompareRunResultsArray

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Slate/RichTextMarkupProcessingTest.cpp, строка 49 · function

```
bool __anon66f55dff0111::CompareRunResultsArray(const TArray<FTextRunParseResults> & ExpectedResultsArray,const TArray<FTextRunParseResults> & ActualResultsArray)
```

AST · строки 49–66

```
51 Если ( ExpectedResultsArray.Num() != ActualResultsArray.Num() )
53   Возвращает false
56 Объявляет — const int32 ResultCount = ExpectedResultsArray.Num();
57 Цикл — for(int32 i = 0; i < ResultCount; ++i)
59   Если ( !( CompareRunResults(ExpectedResultsArray[i], ActualResultsArray[i]) ) )
61     Возвращает false
65 Возвращает true
```

<a id="sym-816645"></a>

## __anon66f55dff0111::CompareLineResults

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Slate/RichTextMarkupProcessingTest.cpp, строка 68 · function

```
bool __anon66f55dff0111::CompareLineResults(const FTextLineParseResults & ExpectedResults,const FTextLineParseResults & ActualResults)
```

AST · строки 68–73

```
70 Возвращает CompareTextRange(ExpectedResults.Range, ActualResults.Range) && CompareRunResultsArray(ExpectedResults.Runs, ActualResults.Runs)
```

<a id="sym-816646"></a>

## __anon66f55dff0111::CompareLineResultsArray

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Slate/RichTextMarkupProcessingTest.cpp, строка 75 · function

```
bool __anon66f55dff0111::CompareLineResultsArray(const TArray<FTextLineParseResults> & ExpectedResultsArray,const TArray<FTextLineParseResults> & ActualResultsArray)
```

AST · строки 75–92

```
77 Если ( ExpectedResultsArray.Num() != ActualResultsArray.Num() )
79   Возвращает false
82 Объявляет — const int32 ResultCount = ExpectedResultsArray.Num();
83 Цикл — for(int32 i = 0; i < ResultCount; ++i)
85   Если ( !( CompareLineResults(ExpectedResultsArray[i], ActualResultsArray[i]) ) )
87     Возвращает false
91 Возвращает true
```

<a id="sym-816647"></a>

## FRTFProcessingTest::RunTest

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Private/Slate/RichTextMarkupProcessingTest.cpp, строка 95 · function

```
bool FRTFProcessingTest::RunTest(const FString & Parameters)
```

AST · строки 95–376

```
97 Ветка препроцессора — #if UE_ENABLE_ICU
98   Объявляет — TSharedRef< FDefaultRichTextMarkupParser > RichTextMarkupProcessing = FDefaultRichTextMarkupParser::GetStaticInstance();
102   Объявляет — FString Input = TEXT("Plain text");
103   Объявляет — TArray<FTextLineParseResults> ExpectedResultsArray;
105   Объявляет — FTextLineParseResults ExpectedLineParseResults(FTextRange(0, 10));
107   Объявляет — FTextRunParseResults ExpectedRunParseResults(TEXT(""), FTextRange(0, 10));
108   Вызывает ExpectedLineParseResults.Runs.Add(ExpectedRunParseResults)
110   Вызывает ExpectedResultsArray.Add(ExpectedLineParseResults)
112   Объявляет — FString ExpectedOutput = TEXT("Plain text");
114   Объявляет — TArray<FTextLineParseResults> ActualResultsArray;
115   Объявляет — FString ActualOutput;
116   Вызывает RichTextMarkupProcessing->Process(ActualResultsArray, Input, ActualOutput)
118   Если ( ActualOutput != ExpectedOutput || !(CompareLineResultsArray(ExpectedResultsArray, ActualResultsArray)) )
120     Вызывает AddError(TEXT("Output and/or results for RTF processing do not match expectations."))
126   Объявляет — FString Input = TEXT("&quot;&gt;&lt;&amp;");
127   Объявляет — TArray<FTextLineParseResults> ExpectedResultsArray;
129   Объявляет — FTextLineParseResults ExpectedLineParseResults(FTextRange(0, 4));
131   Объявляет — FTextRunParseResults ExpectedRunParseResults(TEXT(""), FTextRange(0, 4));
132   Вызывает ExpectedLineParseResults.Runs.Add(ExpectedRunParseResults)
134   Вызывает ExpectedResultsArray.Add(ExpectedLineParseResults)
136   Объявляет — FString ExpectedOutput = TEXT("\"><&");
138   Объявляет — TArray<FTextLineParseResults> ActualResultsArray;
139   Объявляет — FString ActualOutput;
140   Вызывает RichTextMarkupProcessing->Process(ActualResultsArray, Input, ActualOutput)
142   Если ( ActualOutput != ExpectedOutput || !(CompareLineResultsArray(ExpectedResultsArray, ActualResultsArray)) )
144     Вызывает AddError(TEXT("Output and/or results for RTF processing do not match expectations."))
150   Объявляет — FString Input = TEXT("<Name/>");
151   Объявляет — TArray<FTextLineParseResults> ExpectedResultsArray;
153   Объявляет — FTextLineParseResults ExpectedLineParseResults(FTextRange(0, 7));
155   Объявляет — FTextRunParseResults ExpectedRunParseResults(TEXT("Name"), FTextRange(0, 7));
156   Вызывает ExpectedLineParseResults.Runs.Add(ExpectedRunParseResults)
158   Вызывает ExpectedResultsArray.Add(ExpectedLineParseResults)
160   Объявляет — FString ExpectedOutput = TEXT("<Name/>");
162   Объявляет — TArray<FTextLineParseResults> ActualResultsArray;
163   Объявляет — FString ActualOutput;
164   Вызывает RichTextMarkupProcessing->Process(ActualResultsArray, Input, ActualOutput)
166   Если ( ActualOutput != ExpectedOutput || !(CompareLineResultsArray(ExpectedResultsArray, ActualResultsArray)) )
168     Вызывает AddError(TEXT("Output and/or results for RTF processing do not match expectations."))
174   Объявляет — FString Input = TEXT("<Name>Content</>");
175   Объявляет — TArray<FTextLineParseResults> ExpectedResultsArray;
177   Объявляет — FTextLineParseResults ExpectedLineParseResults(FTextRange(0, 16));
179   Объявляет — FTextRunParseResults ExpectedRunParseResults(TEXT("Name"), FTextRange(0, 16), FTextRange(6, 13));
180   Вызывает ExpectedLineParseResults.Runs.Add(ExpectedRunParseResults)
182   Вызывает ExpectedResultsArray.Add(ExpectedLineParseResults)
184   Объявляет — FString ExpectedOutput = TEXT("<Name>Content</>");
186   Объявляет — TArray<FTextLineParseResults> ActualResultsArray;
187   Объявляет — FString ActualOutput;
188   Вызывает RichTextMarkupProcessing->Process(ActualResultsArray, Input, ActualOutput)
190   Если ( ActualOutput != ExpectedOutput || !(CompareLineResultsArray(ExpectedResultsArray, ActualResultsArray)) )
192     Вызывает AddError(TEXT("Output and/or results for RTF processing do not match expectations."))
198   Объявляет — FString Input = TEXT("<Name>&lt;Content&gt;</>");
199   Объявляет — TArray<FTextLineParseResults> ExpectedResultsArray;
201   Объявляет — FTextLineParseResults ExpectedLineParseResults(FTextRange(0, 18));
203   Объявляет — FTextRunParseResults ExpectedRunParseResults(TEXT("Name"), FTextRange(0, 18), FTextRange(6, 15));
204   Вызывает ExpectedLineParseResults.Runs.Add(ExpectedRunParseResults)
206   Вызывает ExpectedResultsArray.Add(ExpectedLineParseResults)
208   Объявляет — FString ExpectedOutput = TEXT("<Name><Content></>");
210   Объявляет — TArray<FTextLineParseResults> ActualResultsArray;
211   Объявляет — FString ActualOutput;
212   Вызывает RichTextMarkupProcessing->Process(ActualResultsArray, Input, ActualOutput)
214   Если ( ActualOutput != ExpectedOutput || !(CompareLineResultsArray(ExpectedResultsArray, ActualResultsArray)) )
216     Вызывает AddError(TEXT("Output and/or results for RTF processing do not match expectations."))
222   Объявляет — FString Input = TEXT("<Name AttKey=\"AttValue\"/>");
223   Объявляет — TArray<FTextLineParseResults> ExpectedResultsArray;
225   Объявляет — FTextLineParseResults ExpectedLineParseResults(FTextRange(0, 25));
227   Объявляет — FTextRunParseResults ExpectedRunParseResults(TEXT("Name"), FTextRange(0, 25));
228   Вызывает ExpectedRunParseResults.MetaData.Add(TEXT("AttKey"), FTextRange(14, 22))
229   Вызывает ExpectedLineParseResults.Runs.Add(ExpectedRunParseResults)
231   Вызывает ExpectedResultsArray.Add(ExpectedLineParseResults)
233   Объявляет — FString ExpectedOutput = TEXT("<Name AttKey=\"AttValue\"/>");
235   Объявляет — TArray<FTextLineParseResults> ActualResultsArray;
236   Объявляет — FString ActualOutput;
237   Вызывает RichTextMarkupProcessing->Process(ActualResultsArray, Input, ActualOutput)
239   Если ( ActualOutput != ExpectedOutput || !(CompareLineResultsArray(ExpectedResultsArray, ActualResultsArray)) )
241     Вызывает AddError(TEXT("Output and/or results for RTF processing do not match expectations."))
247   Объявляет — FString Input = TEXT("<Name AttKey=\"&quot;AttValue&quot;\"/>");
248   Объявляет — TArray<FTextLineParseResults> ExpectedResultsArray;
250   Объявляет — FTextLineParseResults ExpectedLineParseResults(FTextRange(0, 27));
252   Объявляет — FTextRunParseResults ExpectedRunParseResults(TEXT("Name"), FTextRange(0, 27));
253   Вызывает ExpectedRunParseResults.MetaData.Add(TEXT("AttKey"), FTextRange(14, 24))
254   Вызывает ExpectedLineParseResults.Runs.Add(ExpectedRunParseResults)
256   Вызывает ExpectedResultsArray.Add(ExpectedLineParseResults)
258   Объявляет — FString ExpectedOutput = TEXT("<Name AttKey=\"\"AttValue\"\"/>");
260   Объявляет — TArray<FTextLineParseResults> ActualResultsArray;
261   Объявляет — FString ActualOutput;
262   Вызывает RichTextMarkupProcessing->Process(ActualResultsArray, Input, ActualOutput)
264   Если ( ActualOutput != ExpectedOutput || !(CompareLineResultsArray(ExpectedResultsArray, ActualResultsArray)) )
266     Вызывает AddError(TEXT("Output and/or results for RTF processing do not match expectations."))
272   Объявляет — FString Input = TEXT("<Name AttKey=\"AttValue\">Content</>");
273   Объявляет — TArray<FTextLineParseResults> ExpectedResultsArray;
275   Объявляет — FTextLineParseResults ExpectedLineParseResults(FTextRange(0, 34));
277   Объявляет — FTextRunParseResults ExpectedRunParseResults(TEXT("Name"), FTextRange(0, 34), FTextRange(24, 31));
278   Вызывает ExpectedRunParseResults.MetaData.Add(TEXT("AttKey"), FTextRange(14, 22))
279   Вызывает ExpectedLineParseResults.Runs.Add(ExpectedRunParseResults)
281   Вызывает ExpectedResultsArray.Add(ExpectedLineParseResults)
283   Объявляет — FString ExpectedOutput = TEXT("<Name AttKey=\"AttValue\">Content</>");
285   Объявляет — TArray<FTextLineParseResults> ActualResultsArray;
286   Объявляет — FString ActualOutput;
287   Вызывает RichTextMarkupProcessing->Process(ActualResultsArray, Input, ActualOutput)
289   Если ( ActualOutput != ExpectedOutput || !(CompareLineResultsArray(ExpectedResultsArray, ActualResultsArray)) )
291     Вызывает AddError(TEXT("Output and/or results for RTF processing do not match expectations."))
297   Объявляет — FString Input = TEXT("<Name AttKey0=\"AttValue0\" AttKey1=\"AttValue1\"/>");
298   Объявляет — TArray<FTextLineParseResults> ExpectedResultsArray;
300   Объявляет — FTextLineParseResults ExpectedLineParseResults(FTextRange(0, 47));
302   Объявляет — FTextRunParseResults ExpectedRunParseResults(TEXT("Name"), FTextRange(0, 47));
303   Вызывает ExpectedRunParseResults.MetaData.Add(TEXT("AttKey0"), FTextRange(15, 24))
304   Вызывает ExpectedRunParseResults.MetaData.Add(TEXT("AttKey1"), FTextRange(35, 44))
305   Вызывает ExpectedLineParseResults.Runs.Add(ExpectedRunParseResults)
307   Вызывает ExpectedResultsArray.Add(ExpectedLineParseResults)
309   Объявляет — FString ExpectedOutput = TEXT("<Name AttKey0=\"AttValue0\" AttKey1=\"AttValue1\"/>");
311   Объявляет — TArray<FTextLineParseResults> ActualResultsArray;
312   Объявляет — FString ActualOutput;
313   Вызывает RichTextMarkupProcessing->Process(ActualResultsArray, Input, ActualOutput)
315   Если ( ActualOutput != ExpectedOutput || !(CompareLineResultsArray(ExpectedResultsArray, ActualResultsArray)) )
317     Вызывает AddError(TEXT("Output and/or results for RTF processing do not match expectations."))
323   Объявляет — FString Input = TEXT("<Name AttKey0=\"AttValue0\" AttKey1=\"AttValue1\">Content</>");
324   Объявляет — TArray<FTextLineParseResults> ExpectedResultsArray;
326   Объявляет — FTextLineParseResults ExpectedLineParseResults(FTextRange(0, 56));
328   Объявляет — FTextRunParseResults ExpectedRunParseResults(TEXT("Name"), FTextRange(0, 56), FTextRange(46, 53));
329   Вызывает ExpectedRunParseResults.MetaData.Add(TEXT("AttKey0"), FTextRange(15, 24))
330   Вызывает ExpectedRunParseResults.MetaData.Add(TEXT("AttKey1"), FTextRange(35, 44))
331   Вызывает ExpectedLineParseResults.Runs.Add(ExpectedRunParseResults)
333   Вызывает ExpectedResultsArray.Add(ExpectedLineParseResults)
335   Объявляет — FString ExpectedOutput = TEXT("<Name AttKey0=\"AttValue0\" AttKey1=\"AttValue1\">Content</>");
337   Объявляет — TArray<FTextLineParseResults> ActualResultsArray;
338   Объявляет — FString ActualOutput;
339   Вызывает RichTextMarkupProcessing->Process(ActualResultsArray, Input, ActualOutput)
341   Если ( ActualOutput != ExpectedOutput || !(CompareLineResultsArray(ExpectedResultsArray, ActualResultsArray)) )
343     Вызывает AddError(TEXT("Output and/or results for RTF processing do not match expectations."))
349   Объявляет — FString Input = TEXT("<Name AttKey0=\"&quot;AttValue0&quot;\" AttKey1=\"&quot;AttValue1&quot;\">&lt;Content&gt;</>");
350   Объявляет — TArray<FTextLineParseResults> ExpectedResultsArray;
352   Объявляет — FTextLineParseResults ExpectedLineParseResults(FTextRange(0, 62));
354   Объявляет — FTextRunParseResults ExpectedRunParseResults(TEXT("Name"), FTextRange(0, 62), FTextRange(50, 59));
355   Вызывает ExpectedRunParseResults.MetaData.Add(TEXT("AttKey0"), FTextRange(15, 26))
356   Вызывает ExpectedRunParseResults.MetaData.Add(TEXT("AttKey1"), FTextRange(37, 48))
357   Вызывает ExpectedLineParseResults.Runs.Add(ExpectedRunParseResults)
359   Вызывает ExpectedResultsArray.Add(ExpectedLineParseResults)
361   Объявляет — FString ExpectedOutput = TEXT("<Name AttKey0=\"\"AttValue0\"\" AttKey1=\"\"AttValue1\"\"><Content></>");
363   Объявляет — TArray<FTextLineParseResults> ActualResultsArray;
364   Объявляет — FString ActualOutput;
365   Вызывает RichTextMarkupProcessing->Process(ActualResultsArray, Input, ActualOutput)
367   Если ( ActualOutput != ExpectedOutput || !(CompareLineResultsArray(ExpectedResultsArray, ActualResultsArray)) )
369     Вызывает AddError(TEXT("Output and/or results for RTF processing do not match expectations."))
372   Ветка препроцессора — #else
373     Вызывает AddWarning(TEXT("Rich text format markup parsing requires regular expression support - regular expression support is not available without ICU - test disabled."))
375 Возвращает true
```

<a id="sym-816648"></a>

## AEngineTestTickActor::AEngineTestTickActor

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 23 · prototype

```
UE_API AEngineTestTickActor::AEngineTestTickActor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0817.md#sym-816563)

<a id="sym-816649"></a>

## AEngineTestTickActor::ResetState

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 57 · prototype

```
UE_API void AEngineTestTickActor::ResetState()
```

[Разбор связанной реализации](symbols-0817.md#sym-816564)

Комментарий исходника

```
Reset state before next test, call this after unregistering tick
```

<a id="sym-816650"></a>

## AEngineTestTickActor::DoTick

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 60 · prototype

```
UE_API void AEngineTestTickActor::DoTick()
```

[Разбор связанной реализации](symbols-0817.md#sym-816565)

Комментарий исходника

```
Do the actual work
```

<a id="sym-816651"></a>

## AEngineTestTickActor::VirtualTick

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 63 · prototype

```
UE_API void AEngineTestTickActor::VirtualTick()
```

[Разбор связанной реализации](symbols-0817.md#sym-816566)

Комментарий исходника

```
Virtual function wrapper
```

<a id="sym-816652"></a>

## AEngineTestTickActor::Tick

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 66 · prototype

```
UE_API void AEngineTestTickActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0817.md#sym-816567)

Комментарий исходника

```
AActor version
```

<a id="sym-816653"></a>

## UEngineTickTestProcessor::UEngineTickTestProcessor

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 87 · prototype

```
UE_API UEngineTickTestProcessor::UEngineTickTestProcessor()
```

[Разбор связанной реализации](symbols-0817.md#sym-816568)

<a id="sym-816654"></a>

## UEngineTickTestProcessor::GetMutableExecutionOrder

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 88 · function

```
FMassProcessorExecutionOrder & UEngineTickTestProcessor::GetMutableExecutionOrder()
```

Границы Ctags · строки 88–88

```
88 Возвращает ExecutionOrder
```

<a id="sym-816655"></a>

## UEngineTickTestProcessor::Execute

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 89 · prototype

```
UE_API void UEngineTickTestProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0817.md#sym-816570)

<a id="sym-816656"></a>

## UEngineTickTestProcessor::DispatchProcessorTasks

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 90 · prototype

```
UE_API FGraphEventRef UEngineTickTestProcessor::DispatchProcessorTasks(const TSharedPtr<FMassEntityManager> & EntityManager,FMassExecutionContext & ExecutionContext,const FGraphEventArray & Prerequisites=FGraphEventArray ())
```

[Разбор связанной реализации](symbols-0817.md#sym-816571)

<a id="sym-816657"></a>

## UEngineTickTestProcessor::ShouldAllowQueryBasedPruning

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 92 · function

```
bool UEngineTickTestProcessor::ShouldAllowQueryBasedPruning(const bool bRuntimeMode=true) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-816658"></a>

## UEngineTickTestProcessor::ConfigureQueries

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 93 · function

```
void UEngineTickTestProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-816659"></a>

## FEngineTickTestBase::FEngineTickTestBase

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 118 · prototype

```
UE_API FEngineTickTestBase::FEngineTickTestBase(const FString & InName,const bool bInComplexTask)
```

[Разбор связанной реализации](symbols-0817.md#sym-816572)

<a id="sym-816660"></a>

## FEngineTickTestBase::~FEngineTickTestBase

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 120 · prototype

```
UE_API FEngineTickTestBase::~FEngineTickTestBase()
```

[Разбор связанной реализации](symbols-0817.md#sym-816573)

<a id="sym-816661"></a>

## FEngineTickTestBase::GetTestWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 123 · prototype

```
UE_API UWorld * FEngineTickTestBase::GetTestWorld() const
```

[Разбор связанной реализации](symbols-0817.md#sym-816574)

Комментарий исходника

```
Gets the world being tested
```

<a id="sym-816662"></a>

## FEngineTickTestBase::CreateTestWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 126 · prototype

```
UE_API bool FEngineTickTestBase::CreateTestWorld()
```

[Разбор связанной реализации](symbols-0817.md#sym-816575)

Комментарий исходника

```
Creates a world where actors can be spawned
```

<a id="sym-816663"></a>

## FEngineTickTestBase::CreateTestActors

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 129 · prototype

```
UE_API bool FEngineTickTestBase::CreateTestActors(int32 ActorCount,TSubclassOf<AEngineTestTickActor> ActorClass)
```

[Разбор связанной реализации](symbols-0817.md#sym-816576)

Комментарий исходника

```
Spawn actors of subclass
```

<a id="sym-816664"></a>

## FEngineTickTestBase::BeginPlayInTestWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 132 · prototype

```
UE_API bool FEngineTickTestBase::BeginPlayInTestWorld()
```

[Разбор связанной реализации](symbols-0817.md#sym-816577)

Комментарий исходника

```
Start play in world, prepare for ticking
```

<a id="sym-816665"></a>

## FEngineTickTestBase::TickTestWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 135 · prototype

```
UE_API bool FEngineTickTestBase::TickTestWorld(float DeltaTime=0.01f)
```

[Разбор связанной реализации](symbols-0817.md#sym-816578)

Комментарий исходника

```
Tick one frame in test world
```

<a id="sym-816666"></a>

## FEngineTickTestBase::ResetTestActors

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 138 · prototype

```
UE_API bool FEngineTickTestBase::ResetTestActors()
```

[Разбор связанной реализации](symbols-0817.md#sym-816579)

Комментарий исходника

```
Reset the test
```

<a id="sym-816667"></a>

## FEngineTickTestBase::CheckTickCount

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 141 · prototype

```
UE_API bool FEngineTickTestBase::CheckTickCount(const TCHAR * TickTestName,int32 TickCount)
```

[Разбор связанной реализации](symbols-0817.md#sym-816580)

Комментарий исходника

```
Checks TickCount on every actor
```

<a id="sym-816668"></a>

## FEngineTickTestBase::DestroyAllTestActors

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 144 · prototype

```
UE_API bool FEngineTickTestBase::DestroyAllTestActors()
```

[Разбор связанной реализации](symbols-0817.md#sym-816581)

Комментарий исходника

```
Destroys the test actors
```

<a id="sym-816669"></a>

## FEngineTickTestBase::DestroyTestWorld

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 147 · prototype

```
UE_API bool FEngineTickTestBase::DestroyTestWorld()
```

[Разбор связанной реализации](symbols-0817.md#sym-816582)

Комментарий исходника

```
Destroys the test world
```

<a id="sym-816670"></a>

## FEngineTickTestBase::ReportAnyErrors

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/EngineRuntimeTests.h, строка 150 · prototype

```
UE_API bool FEngineTickTestBase::ReportAnyErrors()
```

[Разбор связанной реализации](symbols-0817.md#sym-816583)

Комментарий исходника

```
Reports errors to automation system, returns true if there were errors
```

<a id="sym-816671"></a>

## FRuntimeTestsModule::StartupModule

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/RuntimeTests.h, строка 16 · prototype

```
void FRuntimeTestsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0817.md#sym-816625)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-816672"></a>

## FRuntimeTestsModule::ShutdownModule

Plugins/Tests/RuntimeTests/Source/RuntimeTests/Public/RuntimeTests.h, строка 17 · prototype

```
void FRuntimeTestsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0817.md#sym-816626)

<a id="sym-816673"></a>

## END_DEFINE_SPEC

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 6 · function

```
FAutomationExpectedErrorTest,"TestFramework.ExpectedError",EAutomationTestFlags::EngineFilter|EAutomationTestFlags_ApplicationContextMask END_DEFINE_SPEC(FAutomationExpectedErrorTest)
```

Границы Ctags · строки 6–156

```
9 Вызывает Describe("A defined expected error in a test", [this]() { It("will not add an error with a number of occurrences less than zero", [this]() { // Suppress error logged when adding entry with invalid occurrence count AddExpectedError(TEXT("number of expected occurrences must be >= 0"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("The two values are not equal"), EAutomationExpectedErrorFlags::Contains, -1); TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, ELogVerbosity::Warning); // Only the first expected error should exist in the list. TestEqual("Expected Errors Count", Errors.Num(), 1); // Add the expected errors to ensure all test conditions pass AddError(TEXT("number of expected occurrences must be >= 0")); AddError(TEXT("The two values are not equal")); }); It("can fetch an error with a number of occurrences less than zero", [this]() { AddExpectedError(TEXT("number of expected occurrences must be >= 0"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("The two values are not equal"), EAutomationExpectedErrorFlags::Contains, -1); const bool bIncludeSuppressed = true; TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, bIncludeSuppressed, ELogVerbosity::Warning); // The suppressed error should show up in the list. TestEqual("Expected Errors Count", Errors.Num(), 2); // Add the expected errors to ensure all test conditions pass AddError(TEXT("number of expected occurrences must be >= 0")); AddError(TEXT("The two values are not equal")); }); It("will add an error with a number of occurrences equal to zero", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 0); TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, ELogVerbosity::Warning); TestEqual("Expected Errors Count", Errors.Num(), 1); // Add the expected error to ensure all test conditions pass AddError(TEXT("Expected Error")); }); It("will not duplicate an existing expected error using the same matcher", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1); TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, ELogVerbosity::Warning); TestEqual("Expected Errors Count", Errors.Num(), 1); // Add the expected error to ensure all test conditions pass AddError(TEXT("Expected Error")); }); It("will not duplicate an expected error using a different matcher", [this]() { AddExpectedError(TEXT("Expected Exact Error"), EAutomationExpectedErrorFlags::Exact, 1); AddExpectedError(TEXT("Expected Exact Error"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("Expected Contains Error"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("Expected Contains Error"), EAutomationExpectedErrorFlags::Exact, 1); TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, ELogVerbosity::Warning); TestEqual("Expected Errors Count", Errors.Num(), 2); // Add the expected errors to ensure all test conditions pass AddError(TEXT("Expected Exact Error")); AddError(TEXT("Expected Contains Error")); }); // Disabled until fix for UE-44340 (crash creating invalid regex) is merged xIt("will not add an error with an invalid regex pattern", [this]() { AddExpectedError(TEXT("invalid regex }])([{"), EAutomationExpectedErrorFlags::Contains, 0); TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, ELogVerbosity::Warning); TestEqual("Expected Errors Count", Errors.Num(), 0); }); It("will match both Error and Warning messages", [this]() { AddExpectedError(TEXT("Expected Message"), EAutomationExpectedErrorFlags::Contains, 0); AddError(TEXT("Expected Message")); AddWarning(TEXT("Expected Message")); }); It("will not fail or warn if encountered", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("Expected Warning"), EAutomationExpectedErrorFlags::Contains, 1); AddError(TEXT("Expected Error")); AddWarning(TEXT("Expected Warning")); }); It("will not match multiple occurrences in the same message when using Contains matcher", [this]() { AddExpectedError(TEXT("Expected"), EAutomationExpectedErrorFlags::Contains, 1); AddError(TEXT("ExpectedExpectedExpected ExpectedExpectedExpected")); }); It("will match different messages that fit the regex pattern", [this]() { AddExpectedError(TEXT("Response \\(-?\\d+\\)"), EAutomationExpectedErrorFlags::Contains, 4); AddError(TEXT("Response (0)")); AddError(TEXT("Response (1)")); AddError(FString::Printf(TEXT("Response (%lld)"), MIN_int64)); AddError(FString::Printf(TEXT("Response (%lld)"), MAX_uint64)); }); It("will match a regex pattern as case insensitive", [this]() { AddExpectedError(TEXT("Expecte. Error"), EAutomationExpectedErrorFlags::Contains, 0); AddError(TEXT("EXPECTED ERROR")); }); It("will match a message that contains the plain string pattern", [this]() { AddExpectedErrorPlain(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1); AddError(TEXT("Some Expected Error not catched")); }); It("will match a message as case insensitive", [this]() { AddExpectedErrorPlain(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1); AddError(TEXT("Some EXPECTED ERROR not catched")); }); It("will match a message that is the exact match of the plain string pattern", [this]() { AddExpectedErrorPlain(TEXT("Expected Error not catched"), EAutomationExpectedErrorFlags::Exact, 1); AddError(TEXT("Expected Error not catched")); }); })
```

<a id="sym-816674"></a>

## END_DEFINE_SPEC::__anone980cf3e0102

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 10 · function

```
END_DEFINE_SPEC::__anone980cf3e0102()
```

Лямбда AST · строки 10–154

```
9 Захват лямбды — [this]
12 Вызывает It("will not add an error with a number of occurrences less than zero", [this]() { // Suppress error logged when adding entry with invalid occurrence count AddExpectedError(TEXT("number of expected occurrences must be >= 0"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("The two values are not equal"), EAutomationExpectedErrorFlags::Contains, -1); TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, ELogVerbosity::Warning); // Only the first expected error should exist in the list. TestEqual("Expected Errors Count", Errors.Num(), 1); // Add the expected errors to ensure all test conditions pass AddError(TEXT("number of expected occurrences must be >= 0")); AddError(TEXT("The two values are not equal")); })
30 Вызывает It("can fetch an error with a number of occurrences less than zero", [this]() { AddExpectedError(TEXT("number of expected occurrences must be >= 0"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("The two values are not equal"), EAutomationExpectedErrorFlags::Contains, -1); const bool bIncludeSuppressed = true; TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, bIncludeSuppressed, ELogVerbosity::Warning); // The suppressed error should show up in the list. TestEqual("Expected Errors Count", Errors.Num(), 2); // Add the expected errors to ensure all test conditions pass AddError(TEXT("number of expected occurrences must be >= 0")); AddError(TEXT("The two values are not equal")); })
48 Вызывает It("will add an error with a number of occurrences equal to zero", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 0); TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, ELogVerbosity::Warning); TestEqual("Expected Errors Count", Errors.Num(), 1); // Add the expected error to ensure all test conditions pass AddError(TEXT("Expected Error")); })
60 Вызывает It("will not duplicate an existing expected error using the same matcher", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1); TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, ELogVerbosity::Warning); TestEqual("Expected Errors Count", Errors.Num(), 1); // Add the expected error to ensure all test conditions pass AddError(TEXT("Expected Error")); })
73 Вызывает It("will not duplicate an expected error using a different matcher", [this]() { AddExpectedError(TEXT("Expected Exact Error"), EAutomationExpectedErrorFlags::Exact, 1); AddExpectedError(TEXT("Expected Exact Error"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("Expected Contains Error"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("Expected Contains Error"), EAutomationExpectedErrorFlags::Exact, 1); TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, ELogVerbosity::Warning); TestEqual("Expected Errors Count", Errors.Num(), 2); // Add the expected errors to ensure all test conditions pass AddError(TEXT("Expected Exact Error")); AddError(TEXT("Expected Contains Error")); })
91 Вызывает xIt("will not add an error with an invalid regex pattern", [this]() { AddExpectedError(TEXT("invalid regex }])([{"), EAutomationExpectedErrorFlags::Contains, 0); TArray<FAutomationExpectedMessage> Errors; GetExpectedMessages(Errors, ELogVerbosity::Warning); TestEqual("Expected Errors Count", Errors.Num(), 0); })
101 Вызывает It("will match both Error and Warning messages", [this]() { AddExpectedError(TEXT("Expected Message"), EAutomationExpectedErrorFlags::Contains, 0); AddError(TEXT("Expected Message")); AddWarning(TEXT("Expected Message")); })
108 Вызывает It("will not fail or warn if encountered", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1); AddExpectedError(TEXT("Expected Warning"), EAutomationExpectedErrorFlags::Contains, 1); AddError(TEXT("Expected Error")); AddWarning(TEXT("Expected Warning")); })
116 Вызывает It("will not match multiple occurrences in the same message when using Contains matcher", [this]() { AddExpectedError(TEXT("Expected"), EAutomationExpectedErrorFlags::Contains, 1); AddError(TEXT("ExpectedExpectedExpected ExpectedExpectedExpected")); })
122 Вызывает It("will match different messages that fit the regex pattern", [this]() { AddExpectedError(TEXT("Response \\(-?\\d+\\)"), EAutomationExpectedErrorFlags::Contains, 4); AddError(TEXT("Response (0)")); AddError(TEXT("Response (1)")); AddError(FString::Printf(TEXT("Response (%lld)"), MIN_int64)); AddError(FString::Printf(TEXT("Response (%lld)"), MAX_uint64)); })
131 Вызывает It("will match a regex pattern as case insensitive", [this]() { AddExpectedError(TEXT("Expecte. Error"), EAutomationExpectedErrorFlags::Contains, 0); AddError(TEXT("EXPECTED ERROR")); })
137 Вызывает It("will match a message that contains the plain string pattern", [this]() { AddExpectedErrorPlain(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1); AddError(TEXT("Some Expected Error not catched")); })
143 Вызывает It("will match a message as case insensitive", [this]() { AddExpectedErrorPlain(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1); AddError(TEXT("Some EXPECTED ERROR not catched")); })
149 Вызывает It("will match a message that is the exact match of the plain string pattern", [this]() { AddExpectedErrorPlain(TEXT("Expected Error not catched"), EAutomationExpectedErrorFlags::Exact, 1); AddError(TEXT("Expected Error not catched")); })
```

<a id="sym-816675"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0202

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 13 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0202()
```

Лямбда AST · строки 13–28

```
12 Захват лямбды — [this]
15 Вызывает AddExpectedError(TEXT("number of expected occurrences must be >= 0"), EAutomationExpectedErrorFlags::Contains, 1)
17 Вызывает AddExpectedError(TEXT("The two values are not equal"), EAutomationExpectedErrorFlags::Contains, -1)
19 Объявляет — TArray<FAutomationExpectedMessage> Errors;
20 Вызывает GetExpectedMessages(Errors, ELogVerbosity::Warning)
23 Вызывает TestEqual("Expected Errors Count", Errors.Num(), 1)
26 Вызывает AddError(TEXT("number of expected occurrences must be >= 0"))
27 Вызывает AddError(TEXT("The two values are not equal"))
```

<a id="sym-816676"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0302

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 31 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0302()
```

Лямбда AST · строки 31–46

```
30 Захват лямбды — [this]
32 Вызывает AddExpectedError(TEXT("number of expected occurrences must be >= 0"), EAutomationExpectedErrorFlags::Contains, 1)
34 Вызывает AddExpectedError(TEXT("The two values are not equal"), EAutomationExpectedErrorFlags::Contains, -1)
36 Объявляет — const bool bIncludeSuppressed = true;
37 Объявляет — TArray<FAutomationExpectedMessage> Errors;
38 Вызывает GetExpectedMessages(Errors, bIncludeSuppressed, ELogVerbosity::Warning)
41 Вызывает TestEqual("Expected Errors Count", Errors.Num(), 2)
44 Вызывает AddError(TEXT("number of expected occurrences must be >= 0"))
45 Вызывает AddError(TEXT("The two values are not equal"))
```

<a id="sym-816677"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0402

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 49 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0402()
```

Лямбда AST · строки 49–58

```
48 Захват лямбды — [this]
50 Вызывает AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 0)
52 Объявляет — TArray<FAutomationExpectedMessage> Errors;
53 Вызывает GetExpectedMessages(Errors, ELogVerbosity::Warning)
54 Вызывает TestEqual("Expected Errors Count", Errors.Num(), 1)
57 Вызывает AddError(TEXT("Expected Error"))
```

<a id="sym-816678"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0502

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 61 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0502()
```

Лямбда AST · строки 61–71

```
60 Захват лямбды — [this]
62 Вызывает AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1)
63 Вызывает AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1)
65 Объявляет — TArray<FAutomationExpectedMessage> Errors;
66 Вызывает GetExpectedMessages(Errors, ELogVerbosity::Warning)
67 Вызывает TestEqual("Expected Errors Count", Errors.Num(), 1)
70 Вызывает AddError(TEXT("Expected Error"))
```

<a id="sym-816679"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0602

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 74 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0602()
```

Лямбда AST · строки 74–88

```
73 Захват лямбды — [this]
75 Вызывает AddExpectedError(TEXT("Expected Exact Error"), EAutomationExpectedErrorFlags::Exact, 1)
76 Вызывает AddExpectedError(TEXT("Expected Exact Error"), EAutomationExpectedErrorFlags::Contains, 1)
78 Вызывает AddExpectedError(TEXT("Expected Contains Error"), EAutomationExpectedErrorFlags::Contains, 1)
79 Вызывает AddExpectedError(TEXT("Expected Contains Error"), EAutomationExpectedErrorFlags::Exact, 1)
81 Объявляет — TArray<FAutomationExpectedMessage> Errors;
82 Вызывает GetExpectedMessages(Errors, ELogVerbosity::Warning)
83 Вызывает TestEqual("Expected Errors Count", Errors.Num(), 2)
86 Вызывает AddError(TEXT("Expected Exact Error"))
87 Вызывает AddError(TEXT("Expected Contains Error"))
```

<a id="sym-816680"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0702

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0702()
```

Лямбда AST · строки 92–99

```
91 Захват лямбды — [this]
93 Вызывает AddExpectedError(TEXT("invalid regex }])([{"), EAutomationExpectedErrorFlags::Contains, 0)
95 Объявляет — TArray<FAutomationExpectedMessage> Errors;
96 Вызывает GetExpectedMessages(Errors, ELogVerbosity::Warning)
98 Вызывает TestEqual("Expected Errors Count", Errors.Num(), 0)
```

<a id="sym-816681"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0802

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 102 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0802()
```

Лямбда AST · строки 102–106

```
101 Захват лямбды — [this]
103 Вызывает AddExpectedError(TEXT("Expected Message"), EAutomationExpectedErrorFlags::Contains, 0)
104 Вызывает AddError(TEXT("Expected Message"))
105 Вызывает AddWarning(TEXT("Expected Message"))
```

<a id="sym-816682"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0902

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 109 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0902()
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — [this]
110 Вызывает AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1)
111 Вызывает AddExpectedError(TEXT("Expected Warning"), EAutomationExpectedErrorFlags::Contains, 1)
112 Вызывает AddError(TEXT("Expected Error"))
113 Вызывает AddWarning(TEXT("Expected Warning"))
```

<a id="sym-816683"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0a02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 117 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0a02()
```

Лямбда AST · строки 117–120

```
116 Захват лямбды — [this]
118 Вызывает AddExpectedError(TEXT("Expected"), EAutomationExpectedErrorFlags::Contains, 1)
119 Вызывает AddError(TEXT("ExpectedExpectedExpected ExpectedExpectedExpected"))
```

<a id="sym-816684"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0b02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 123 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0b02()
```

Лямбда AST · строки 123–129

```
122 Захват лямбды — [this]
124 Вызывает AddExpectedError(TEXT("Response \\(-?\\d+\\)"), EAutomationExpectedErrorFlags::Contains, 4)
125 Вызывает AddError(TEXT("Response (0)"))
126 Вызывает AddError(TEXT("Response (1)"))
127 Вызывает AddError(FString::Printf(TEXT("Response (%lld)"), MIN_int64))
128 Вызывает AddError(FString::Printf(TEXT("Response (%lld)"), MAX_uint64))
```

<a id="sym-816685"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0c02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 132 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0c02()
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — [this]
133 Вызывает AddExpectedError(TEXT("Expecte. Error"), EAutomationExpectedErrorFlags::Contains, 0)
134 Вызывает AddError(TEXT("EXPECTED ERROR"))
```

<a id="sym-816686"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0d02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 138 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0d02()
```

Лямбда AST · строки 138–141

```
137 Захват лямбды — [this]
139 Вызывает AddExpectedErrorPlain(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1)
140 Вызывает AddError(TEXT("Some Expected Error not catched"))
```

<a id="sym-816687"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0e02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 144 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0e02()
```

Лямбда AST · строки 144–147

```
143 Захват лямбды — [this]
145 Вызывает AddExpectedErrorPlain(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Contains, 1)
146 Вызывает AddError(TEXT("Some EXPECTED ERROR not catched"))
```

<a id="sym-816688"></a>

## END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0f02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 150 · function

```
END_DEFINE_SPEC::__anone980cf3e0102::__anone980cf3e0f02()
```

Лямбда AST · строки 150–153

```
149 Захват лямбды — [this]
151 Вызывает AddExpectedErrorPlain(TEXT("Expected Error not catched"), EAutomationExpectedErrorFlags::Exact, 1)
152 Вызывает AddError(TEXT("Expected Error not catched"))
```

<a id="sym-816689"></a>

## END_DEFINE_SPEC

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 163 · function

```
FAutomationExpectedErrorFailureTest,"TestFramework.ExpectedError",EAutomationTestFlags::NegativeFilter|EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::RequiresUser END_DEFINE_SPEC(FAutomationExpectedErrorFailureTest)
```

Границы Ctags · строки 163–222

```
166 Вызывает Describe("An expected error failure", [this]() { It("will occur if expected a specific number of times and NOT encountered.", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 1); }); It("will occur if expected a specific number of times and is encountered too few times.", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 2); AddError(TEXT("Expected Error")); }); It("will occur if expected a specific number of times and is encountered too many times.", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 1); AddError(TEXT("Expected Error")); AddError(TEXT("Expected Error")); }); It("will occur if expected any number of times and is not encountered.", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 0); }); It("will occur if multiple expected errors are NOT encountered.", [this]() { AddExpectedError(TEXT("Expected Error 1"), EAutomationExpectedErrorFlags::Exact, 1); AddExpectedError(TEXT("Expected Error 2"), EAutomationExpectedErrorFlags::Contains, 1); }); It("will occur if not all expected errors are encountered.", [this]() { AddExpectedError(TEXT("Expected error 1"), EAutomationExpectedErrorFlags::Exact, 1); AddExpectedError(TEXT("Expected error 2"), EAutomationExpectedErrorFlags::Contains, 1); AddError(TEXT("Expected error 1")); }); It("will occur if only partial matches are encountered when using Exact matcher", [this]() { AddExpectedError(TEXT("Expected"), EAutomationExpectedErrorFlags::Exact, 1); AddError(TEXT("Expected error")); }); It("will occur if a message that is not the exact match of the plain string pattern is encountered", [this]() { AddExpectedErrorPlain(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 0); AddError(TEXT("Some Expected Error not catched")); }); It("will occur if a message that is a regex match pattern is encountered", [this]() { AddExpectedErrorPlain(TEXT("Expecte. Error"), EAutomationExpectedErrorFlags::Contains, 0); AddError(TEXT("Some Expected Error not catched")); }); })
```

<a id="sym-816690"></a>

## END_DEFINE_SPEC::__anone980cf3e1002

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 167 · function

```
END_DEFINE_SPEC::__anone980cf3e1002()
```

Лямбда AST · строки 167–221

```
166 Захват лямбды — [this]
168 Вызывает It("will occur if expected a specific number of times and NOT encountered.", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 1); })
173 Вызывает It("will occur if expected a specific number of times and is encountered too few times.", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 2); AddError(TEXT("Expected Error")); })
179 Вызывает It("will occur if expected a specific number of times and is encountered too many times.", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 1); AddError(TEXT("Expected Error")); AddError(TEXT("Expected Error")); })
186 Вызывает It("will occur if expected any number of times and is not encountered.", [this]() { AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 0); })
191 Вызывает It("will occur if multiple expected errors are NOT encountered.", [this]() { AddExpectedError(TEXT("Expected Error 1"), EAutomationExpectedErrorFlags::Exact, 1); AddExpectedError(TEXT("Expected Error 2"), EAutomationExpectedErrorFlags::Contains, 1); })
197 Вызывает It("will occur if not all expected errors are encountered.", [this]() { AddExpectedError(TEXT("Expected error 1"), EAutomationExpectedErrorFlags::Exact, 1); AddExpectedError(TEXT("Expected error 2"), EAutomationExpectedErrorFlags::Contains, 1); AddError(TEXT("Expected error 1")); })
204 Вызывает It("will occur if only partial matches are encountered when using Exact matcher", [this]() { AddExpectedError(TEXT("Expected"), EAutomationExpectedErrorFlags::Exact, 1); AddError(TEXT("Expected error")); })
210 Вызывает It("will occur if a message that is not the exact match of the plain string pattern is encountered", [this]() { AddExpectedErrorPlain(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 0); AddError(TEXT("Some Expected Error not catched")); })
216 Вызывает It("will occur if a message that is a regex match pattern is encountered", [this]() { AddExpectedErrorPlain(TEXT("Expecte. Error"), EAutomationExpectedErrorFlags::Contains, 0); AddError(TEXT("Some Expected Error not catched")); })
```

<a id="sym-816691"></a>

## END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1102

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 169 · function

```
END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1102()
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [this]
170 Вызывает AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 1)
```

<a id="sym-816692"></a>

## END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1202

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 174 · function

```
END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1202()
```

Лямбда AST · строки 174–177

```
173 Захват лямбды — [this]
175 Вызывает AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 2)
176 Вызывает AddError(TEXT("Expected Error"))
```

<a id="sym-816693"></a>

## END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1302

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 180 · function

```
END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1302()
```

Лямбда AST · строки 180–184

```
179 Захват лямбды — [this]
181 Вызывает AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 1)
182 Вызывает AddError(TEXT("Expected Error"))
183 Вызывает AddError(TEXT("Expected Error"))
```

<a id="sym-816694"></a>

## END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1402

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 187 · function

```
END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1402()
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [this]
188 Вызывает AddExpectedError(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 0)
```

<a id="sym-816695"></a>

## END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1502

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 192 · function

```
END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1502()
```

Лямбда AST · строки 192–195

```
191 Захват лямбды — [this]
193 Вызывает AddExpectedError(TEXT("Expected Error 1"), EAutomationExpectedErrorFlags::Exact, 1)
194 Вызывает AddExpectedError(TEXT("Expected Error 2"), EAutomationExpectedErrorFlags::Contains, 1)
```

<a id="sym-816696"></a>

## END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1602

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 198 · function

```
END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1602()
```

Лямбда AST · строки 198–202

```
197 Захват лямбды — [this]
199 Вызывает AddExpectedError(TEXT("Expected error 1"), EAutomationExpectedErrorFlags::Exact, 1)
200 Вызывает AddExpectedError(TEXT("Expected error 2"), EAutomationExpectedErrorFlags::Contains, 1)
201 Вызывает AddError(TEXT("Expected error 1"))
```

<a id="sym-816697"></a>

## END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1702

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 205 · function

```
END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1702()
```

Лямбда AST · строки 205–208

```
204 Захват лямбды — [this]
206 Вызывает AddExpectedError(TEXT("Expected"), EAutomationExpectedErrorFlags::Exact, 1)
207 Вызывает AddError(TEXT("Expected error"))
```

<a id="sym-816698"></a>

## END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1802

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 211 · function

```
END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1802()
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — [this]
212 Вызывает AddExpectedErrorPlain(TEXT("Expected Error"), EAutomationExpectedErrorFlags::Exact, 0)
213 Вызывает AddError(TEXT("Some Expected Error not catched"))
```

<a id="sym-816699"></a>

## END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1902

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 217 · function

```
END_DEFINE_SPEC::__anone980cf3e1002::__anone980cf3e1902()
```

Лямбда AST · строки 217–220

```
216 Захват лямбды — [this]
218 Вызывает AddExpectedErrorPlain(TEXT("Expecte. Error"), EAutomationExpectedErrorFlags::Contains, 0)
219 Вызывает AddError(TEXT("Some Expected Error not catched"))
```

<a id="sym-816700"></a>

## END_DEFINE_SPEC

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 225 · function

```
FAutomationExpectedMessageTest,"TestFramework.ExpectedMessage",EAutomationTestFlags::EngineFilter|EAutomationTestFlags_ApplicationContextMask END_DEFINE_SPEC(FAutomationExpectedMessageTest)
```

Границы Ctags · строки 225–265

```
228 Вызывает Describe("A defined expected message with a specified verbosity ", [this]() { It("will include error and fatal categories when checking for warning messages", [this]() { AddExpectedMessage(TEXT("suppress this error message"), ELogVerbosity::Error, EAutomationExpectedMessageFlags::Contains, 1); AddExpectedMessage(TEXT("suppress this fatal message"), ELogVerbosity::Fatal, EAutomationExpectedMessageFlags::Contains, 1); TArray<FAutomationExpectedMessage> Messages; GetExpectedMessages(Messages, ELogVerbosity::Warning); TestEqual(TEXT("Both the error and fatal messages are returned when Warning is specified as the maximum verbosity"), Messages.Num(), 2); TestTrue(TEXT("An Error message also counts as an error"), LogCategoryMatchesSeverityInclusive(Messages[0].Verbosity, ELogVerbosity::Warning)); TestTrue(TEXT("A Fatal message also counts as an error"), LogCategoryMatchesSeverityInclusive(Messages[1].Verbosity, ELogVerbosity::Warning)); AddError(TEXT("suppress this error message please")); AddError(TEXT("also suppress this fatal message")); }); // An expected message with a verbosity of "all" behaves as "any" It("will be included when the message is \"all\" but the queried verbosity is NOT \"all\"", [this]() { AddExpectedMessage(TEXT("suppress this message"), ELogVerbosity::All, EAutomationExpectedMessageFlags::Contains, 1); // Message with verbosity "all" should always be returned regardless of requested verbosity here TArray<FAutomationExpectedMessage> Messages; GetExpectedMessages(Messages, ELogVerbosity::Warning); TestEqual(TEXT("The message with the intention of being any category is returned when something other than \"all\" is specified as the maximum verbosity to query"), Messages.Num(), 1); AddInfo(TEXT("suppress this message please")); }); })
```

<a id="sym-816701"></a>

## END_DEFINE_SPEC::__anone980cf3e1a02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 229 · function

```
END_DEFINE_SPEC::__anone980cf3e1a02()
```

Лямбда AST · строки 229–263

```
228 Захват лямбды — [this]
231 Вызывает It("will include error and fatal categories when checking for warning messages", [this]() { AddExpectedMessage(TEXT("suppress this error message"), ELogVerbosity::Error, EAutomationExpectedMessageFlags::Contains, 1); AddExpectedMessage(TEXT("suppress this fatal message"), ELogVerbosity::Fatal, EAutomationExpectedMessageFlags::Contains, 1); TArray<FAutomationExpectedMessage> Messages; GetExpectedMessages(Messages, ELogVerbosity::Warning); TestEqual(TEXT("Both the error and fatal messages are returned when Warning is specified as the maximum verbosity"), Messages.Num(), 2); TestTrue(TEXT("An Error message also counts as an error"), LogCategoryMatchesSeverityInclusive(Messages[0].Verbosity, ELogVerbosity::Warning)); TestTrue(TEXT("A Fatal message also counts as an error"), LogCategoryMatchesSeverityInclusive(Messages[1].Verbosity, ELogVerbosity::Warning)); AddError(TEXT("suppress this error message please")); AddError(TEXT("also suppress this fatal message")); })
250 Вызывает It("will be included when the message is \"all\" but the queried verbosity is NOT \"all\"", [this]() { AddExpectedMessage(TEXT("suppress this message"), ELogVerbosity::All, EAutomationExpectedMessageFlags::Contains, 1); // Message with verbosity "all" should always be returned regardless of requested verbosity here TArray<FAutomationExpectedMessage> Messages; GetExpectedMessages(Messages, ELogVerbosity::Warning); TestEqual(TEXT("The message with the intention of being any category is returned when something other than \"all\" is specified as the maximum verbosity to query"), Messages.Num(), 1); AddInfo(TEXT("suppress this message please")); })
```

<a id="sym-816702"></a>

## END_DEFINE_SPEC::__anone980cf3e1a02::__anone980cf3e1b02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 232 · function

```
END_DEFINE_SPEC::__anone980cf3e1a02::__anone980cf3e1b02()
```

Лямбда AST · строки 232–246

```
231 Захват лямбды — [this]
233 Вызывает AddExpectedMessage(TEXT("suppress this error message"), ELogVerbosity::Error, EAutomationExpectedMessageFlags::Contains, 1)
234 Вызывает AddExpectedMessage(TEXT("suppress this fatal message"), ELogVerbosity::Fatal, EAutomationExpectedMessageFlags::Contains, 1)
236 Объявляет — TArray<FAutomationExpectedMessage> Messages;
237 Вызывает GetExpectedMessages(Messages, ELogVerbosity::Warning)
239 Вызывает TestEqual(TEXT("Both the error and fatal messages are returned when Warning is specified as the maximum verbosity"), Messages.Num(), 2)
241 Вызывает TestTrue(TEXT("An Error message also counts as an error"), LogCategoryMatchesSeverityInclusive(Messages[0].Verbosity, ELogVerbosity::Warning))
242 Вызывает TestTrue(TEXT("A Fatal message also counts as an error"), LogCategoryMatchesSeverityInclusive(Messages[1].Verbosity, ELogVerbosity::Warning))
244 Вызывает AddError(TEXT("suppress this error message please"))
245 Вызывает AddError(TEXT("also suppress this fatal message"))
```

<a id="sym-816703"></a>

## END_DEFINE_SPEC::__anone980cf3e1a02::__anone980cf3e1c02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationExpectedMessage.spec.cpp, строка 251 · function

```
END_DEFINE_SPEC::__anone980cf3e1a02::__anone980cf3e1c02()
```

Лямбда AST · строки 251–261

```
250 Захват лямбды — [this]
252 Вызывает AddExpectedMessage(TEXT("suppress this message"), ELogVerbosity::All, EAutomationExpectedMessageFlags::Contains, 1)
255 Объявляет — TArray<FAutomationExpectedMessage> Messages;
256 Вызывает GetExpectedMessages(Messages, ELogVerbosity::Warning)
258 Вызывает TestEqual(TEXT("The message with the intention of being any category is returned when something other than \"all\" is specified as the maximum verbosity to query"), Messages.Num(), 1)
260 Вызывает AddInfo(TEXT("suppress this message please"))
```

<a id="sym-816704"></a>

## END_DEFINE_SPEC

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 8 · function

```
END_DEFINE_SPEC(AutomationSpec)
```

Границы Ctags · строки 8–252

```
11 Вызывает Describe("A Describe 1", [this]() { It("contains a spec with an expectation", [this]() { Foo = true; TestEqual("Foo", Foo, true); }); })
20 Вызывает Describe("A Describe 2", [this]() { BeforeEach([&]() { Foo = false; }); xIt("will not run disabled specs", [this]() { TestEqual("Foo", Foo, true); }); xDescribe("with disabled nested Describes", [this]() { It("will not run specs within those Describes", [this]() { TestEqual("Foo", Foo, true); }); }); })
41 Вызывает Describe("A spec using BeforeEach and AfterEach", [this]() { BeforeEach([this]() { RunOrder = TEXT("A"); }); It("will run code before each spec in the Describe and after each spec in the Describe", [this]() { TestEqual("RunOrder", RunOrder, TEXT("A")); }); AfterEach([this]() { RunOrder += TEXT("Z"); TestEqual("RunOrder", RunOrder, TEXT("AZ")); }); })
60 Вызывает Describe("A spec using BeforeEach and AfterEach", [this]() { AfterEach([this]() { RunOrder += TEXT("Z"); TestEqual("RunOrder", RunOrder, TEXT("ABYZ")); }); Describe("while nested inside another Describe", [this]() { It("will run all BeforeEach blocks and all AfterEach blocks", [this]() { TestEqual("RunOrder", RunOrder, TEXT("AB")); }); AfterEach([this]() { RunOrder += TEXT("Y"); }); BeforeEach([this]() { RunOrder += TEXT("B"); }); }); BeforeEach([this]() { RunOrder = TEXT("A"); }); })
92 Вызывает Describe("A spec using BeforeEach and AfterEach", [this]() { BeforeEach([this]() { RunOrder = TEXT("A"); }); AfterEach([this]() { RunOrder += TEXT("Z"); TestEqual("RunOrder", RunOrder, TEXT("ABCDXYZ")); }); BeforeEach([this]() { RunOrder += TEXT("B"); }); Describe("while nested inside another Describe", [this]() { AfterEach([this]() { RunOrder += TEXT("Y"); }); BeforeEach([this]() { RunOrder += TEXT("C"); }); Describe("while nested inside yet another Describe", [this]() { It("will run all BeforeEach blocks and all AfterEach blocks", [this]() { TestEqual("RunOrder", RunOrder, TEXT("ABCD")); }); AfterEach([this]() { RunOrder += TEXT("X"); }); BeforeEach([this]() { RunOrder += TEXT("D"); }); }); }); })
142 Вызывает Describe("A spec async", [this]() { Describe("will run BeforeEach and AfterEach blocks", [this]() { BeforeEach([this]() { RunOrder = TEXT("A"); }); It("", EAsyncExecution::ThreadPool, [this]() { RunOrder += TEXT("B"); }); AfterEach([this]() { RunOrder += TEXT("C"); TestEqual("RunOrder", RunOrder, TEXT("ABC")); }); }); })
164 Вызывает Describe("LatentIt", [this]() { Describe("is called only once", [this]() { BeforeEach([this]() { RunOrder = TEXT(""); }); LatentIt("", [this](const FDoneDelegate Done) { RunOrder += TEXT("X"); if (RunOrder == TEXT("X")) { Async(EAsyncExecution::ThreadPool, [this, Done]() { FPlatformProcess::Sleep(0.3f); Done.Execute(); }); } }); AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); }); }); Describe("can early exit", [this]() { BeforeEach([this]() { RunOrder = TEXT(""); }); LatentIt("", [this](const FDoneDelegate Done) { RunOrder += TEXT("X"); if (RunOrder == TEXT("X")) { Done.Execute(); } }); AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); }); }); Describe("can be run async", [this]() { BeforeEach([this]() { RunOrder = TEXT(""); }); LatentIt("", EAsyncExecution::ThreadPool, [this](const FDoneDelegate Done) { FPlatformProcess::Sleep(0.1f); RunOrder += TEXT("X"); Done.Execute(); }); AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); }); }); Describe("can exit early async", [this]() { BeforeEach([this]() { RunOrder = TEXT(""); }); LatentIt("", EAsyncExecution::ThreadPool, [this](const FDoneDelegate Done) { RunOrder += TEXT("X"); Done.Execute(); }); AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); }); }); })
```

<a id="sym-816705"></a>

## END_DEFINE_SPEC::__anon026039320102

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 12 · function

```
END_DEFINE_SPEC::__anon026039320102()
```

Лямбда AST · строки 12–18

```
11 Захват лямбды — [this]
13 Вызывает It("contains a spec with an expectation", [this]() { Foo = true; TestEqual("Foo", Foo, true); })
```

<a id="sym-816706"></a>

## END_DEFINE_SPEC::__anon026039320102::__anon026039320202

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 14 · function

```
END_DEFINE_SPEC::__anon026039320102::__anon026039320202()
```

Лямбда AST · строки 14–17

```
13 Захват лямбды — [this]
15 Записывает в Foo значение true
16 Вызывает TestEqual("Foo", Foo, true)
```

<a id="sym-816707"></a>

## END_DEFINE_SPEC::__anon026039320302

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 21 · function

```
END_DEFINE_SPEC::__anon026039320302()
```

Лямбда AST · строки 21–39

```
20 Захват лямбды — [this]
22 Вызывает BeforeEach([&]() { Foo = false; })
27 Вызывает xIt("will not run disabled specs", [this]() { TestEqual("Foo", Foo, true); })
32 Вызывает xDescribe("with disabled nested Describes", [this]() { It("will not run specs within those Describes", [this]() { TestEqual("Foo", Foo, true); }); })
```

<a id="sym-816708"></a>

## END_DEFINE_SPEC::__anon026039320302::__anon026039320402

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 23 · function

```
END_DEFINE_SPEC::__anon026039320302::__anon026039320402()
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [&]
24 Записывает в Foo значение false
```

<a id="sym-816709"></a>

## END_DEFINE_SPEC::__anon026039320302::__anon026039320502

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 28 · function

```
END_DEFINE_SPEC::__anon026039320302::__anon026039320502()
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [this]
29 Вызывает TestEqual("Foo", Foo, true)
```

<a id="sym-816710"></a>

## END_DEFINE_SPEC::__anon026039320302::__anon026039320602

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 33 · function

```
END_DEFINE_SPEC::__anon026039320302::__anon026039320602()
```

Лямбда AST · строки 33–38

```
32 Захват лямбды — [this]
34 Вызывает It("will not run specs within those Describes", [this]() { TestEqual("Foo", Foo, true); })
```

<a id="sym-816711"></a>

## END_DEFINE_SPEC::__anon026039320302::__anon026039320602::__anon026039320702

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 35 · function

```
END_DEFINE_SPEC::__anon026039320302::__anon026039320602::__anon026039320702()
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [this]
36 Вызывает TestEqual("Foo", Foo, true)
```

<a id="sym-816712"></a>

## END_DEFINE_SPEC::__anon026039320802

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 42 · function

```
END_DEFINE_SPEC::__anon026039320802()
```

Лямбда AST · строки 42–58

```
41 Захват лямбды — [this]
43 Вызывает BeforeEach([this]() { RunOrder = TEXT("A"); })
48 Вызывает It("will run code before each spec in the Describe and after each spec in the Describe", [this]() { TestEqual("RunOrder", RunOrder, TEXT("A")); })
53 Вызывает AfterEach([this]() { RunOrder += TEXT("Z"); TestEqual("RunOrder", RunOrder, TEXT("AZ")); })
```

<a id="sym-816713"></a>

## END_DEFINE_SPEC::__anon026039320802::__anon026039320902

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 44 · function

```
END_DEFINE_SPEC::__anon026039320802::__anon026039320902()
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [this]
45 Записывает в RunOrder значение TEXT("A")
```

<a id="sym-816714"></a>

## END_DEFINE_SPEC::__anon026039320802::__anon026039320a02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 49 · function

```
END_DEFINE_SPEC::__anon026039320802::__anon026039320a02()
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Вызывает TestEqual("RunOrder", RunOrder, TEXT("A"))
```

<a id="sym-816715"></a>

## END_DEFINE_SPEC::__anon026039320802::__anon026039320b02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 54 · function

```
END_DEFINE_SPEC::__anon026039320802::__anon026039320b02()
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [this]
55 Обновляет RunOrder операцией += с TEXT("Z")
56 Вызывает TestEqual("RunOrder", RunOrder, TEXT("AZ"))
```

<a id="sym-816716"></a>

## END_DEFINE_SPEC::__anon026039320c02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 61 · function

```
END_DEFINE_SPEC::__anon026039320c02()
```

Лямбда AST · строки 61–90

```
60 Захват лямбды — [this]
62 Вызывает AfterEach([this]() { RunOrder += TEXT("Z"); TestEqual("RunOrder", RunOrder, TEXT("ABYZ")); })
68 Вызывает Describe("while nested inside another Describe", [this]() { It("will run all BeforeEach blocks and all AfterEach blocks", [this]() { TestEqual("RunOrder", RunOrder, TEXT("AB")); }); AfterEach([this]() { RunOrder += TEXT("Y"); }); BeforeEach([this]() { RunOrder += TEXT("B"); }); })
86 Вызывает BeforeEach([this]() { RunOrder = TEXT("A"); })
```

<a id="sym-816717"></a>

## END_DEFINE_SPEC::__anon026039320c02::__anon026039320d02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 63 · function

```
END_DEFINE_SPEC::__anon026039320c02::__anon026039320d02()
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [this]
64 Обновляет RunOrder операцией += с TEXT("Z")
65 Вызывает TestEqual("RunOrder", RunOrder, TEXT("ABYZ"))
```

<a id="sym-816718"></a>

## END_DEFINE_SPEC::__anon026039320c02::__anon026039320e02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 69 · function

```
END_DEFINE_SPEC::__anon026039320c02::__anon026039320e02()
```

Лямбда AST · строки 69–84

```
68 Захват лямбды — [this]
70 Вызывает It("will run all BeforeEach blocks and all AfterEach blocks", [this]() { TestEqual("RunOrder", RunOrder, TEXT("AB")); })
75 Вызывает AfterEach([this]() { RunOrder += TEXT("Y"); })
80 Вызывает BeforeEach([this]() { RunOrder += TEXT("B"); })
```

<a id="sym-816719"></a>

## END_DEFINE_SPEC::__anon026039320c02::__anon026039320e02::__anon026039320f02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 71 · function

```
END_DEFINE_SPEC::__anon026039320c02::__anon026039320e02::__anon026039320f02()
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [this]
72 Вызывает TestEqual("RunOrder", RunOrder, TEXT("AB"))
```

<a id="sym-816720"></a>

## END_DEFINE_SPEC::__anon026039320c02::__anon026039320e02::__anon026039321002

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 76 · function

```
END_DEFINE_SPEC::__anon026039320c02::__anon026039320e02::__anon026039321002()
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [this]
77 Обновляет RunOrder операцией += с TEXT("Y")
```

<a id="sym-816721"></a>

## END_DEFINE_SPEC::__anon026039320c02::__anon026039320e02::__anon026039321102

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 81 · function

```
END_DEFINE_SPEC::__anon026039320c02::__anon026039320e02::__anon026039321102()
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this]
82 Обновляет RunOrder операцией += с TEXT("B")
```

<a id="sym-816722"></a>

## END_DEFINE_SPEC::__anon026039320c02::__anon026039321202

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 87 · function

```
END_DEFINE_SPEC::__anon026039320c02::__anon026039321202()
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [this]
88 Записывает в RunOrder значение TEXT("A")
```

<a id="sym-816723"></a>

## END_DEFINE_SPEC::__anon026039321302

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 93 · function

```
END_DEFINE_SPEC::__anon026039321302()
```

Лямбда AST · строки 93–140

```
92 Захват лямбды — [this]
94 Вызывает BeforeEach([this]() { RunOrder = TEXT("A"); })
99 Вызывает AfterEach([this]() { RunOrder += TEXT("Z"); TestEqual("RunOrder", RunOrder, TEXT("ABCDXYZ")); })
105 Вызывает BeforeEach([this]() { RunOrder += TEXT("B"); })
110 Вызывает Describe("while nested inside another Describe", [this]() { AfterEach([this]() { RunOrder += TEXT("Y"); }); BeforeEach([this]() { RunOrder += TEXT("C"); }); Describe("while nested inside yet another Describe", [this]() { It("will run all BeforeEach blocks and all AfterEach blocks", [this]() { TestEqual("RunOrder", RunOrder, TEXT("ABCD")); }); AfterEach([this]() { RunOrder += TEXT("X"); }); BeforeEach([this]() { RunOrder += TEXT("D"); }); }); })
```

<a id="sym-816724"></a>

## END_DEFINE_SPEC::__anon026039321302::__anon026039321402

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 95 · function

```
END_DEFINE_SPEC::__anon026039321302::__anon026039321402()
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [this]
96 Записывает в RunOrder значение TEXT("A")
```

<a id="sym-816725"></a>

## END_DEFINE_SPEC::__anon026039321302::__anon026039321502

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 100 · function

```
END_DEFINE_SPEC::__anon026039321302::__anon026039321502()
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — [this]
101 Обновляет RunOrder операцией += с TEXT("Z")
102 Вызывает TestEqual("RunOrder", RunOrder, TEXT("ABCDXYZ"))
```

<a id="sym-816726"></a>

## END_DEFINE_SPEC::__anon026039321302::__anon026039321602

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 106 · function

```
END_DEFINE_SPEC::__anon026039321302::__anon026039321602()
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [this]
107 Обновляет RunOrder операцией += с TEXT("B")
```

<a id="sym-816727"></a>

## END_DEFINE_SPEC::__anon026039321302::__anon026039321702

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 111 · function

```
END_DEFINE_SPEC::__anon026039321302::__anon026039321702()
```

Лямбда AST · строки 111–139

```
110 Захват лямбды — [this]
112 Вызывает AfterEach([this]() { RunOrder += TEXT("Y"); })
117 Вызывает BeforeEach([this]() { RunOrder += TEXT("C"); })
122 Вызывает Describe("while nested inside yet another Describe", [this]() { It("will run all BeforeEach blocks and all AfterEach blocks", [this]() { TestEqual("RunOrder", RunOrder, TEXT("ABCD")); }); AfterEach([this]() { RunOrder += TEXT("X"); }); BeforeEach([this]() { RunOrder += TEXT("D"); }); })
```

<a id="sym-816728"></a>

## END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321802

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 113 · function

```
END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321802()
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this]
114 Обновляет RunOrder операцией += с TEXT("Y")
```

<a id="sym-816729"></a>

## END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321902

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 118 · function

```
END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321902()
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [this]
119 Обновляет RunOrder операцией += с TEXT("C")
```

<a id="sym-816730"></a>

## END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321a02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 123 · function

```
END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321a02()
```

Лямбда AST · строки 123–138

```
122 Захват лямбды — [this]
124 Вызывает It("will run all BeforeEach blocks and all AfterEach blocks", [this]() { TestEqual("RunOrder", RunOrder, TEXT("ABCD")); })
129 Вызывает AfterEach([this]() { RunOrder += TEXT("X"); })
134 Вызывает BeforeEach([this]() { RunOrder += TEXT("D"); })
```

<a id="sym-816731"></a>

## END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321a02::__anon026039321b02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 125 · function

```
END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321a02::__anon026039321b02()
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [this]
126 Вызывает TestEqual("RunOrder", RunOrder, TEXT("ABCD"))
```

<a id="sym-816732"></a>

## END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321a02::__anon026039321c02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 130 · function

```
END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321a02::__anon026039321c02()
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [this]
131 Обновляет RunOrder операцией += с TEXT("X")
```

<a id="sym-816733"></a>

## END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321a02::__anon026039321d02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 135 · function

```
END_DEFINE_SPEC::__anon026039321302::__anon026039321702::__anon026039321a02::__anon026039321d02()
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [this]
136 Обновляет RunOrder операцией += с TEXT("D")
```

<a id="sym-816734"></a>

## END_DEFINE_SPEC::__anon026039321e02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 143 · function

```
END_DEFINE_SPEC::__anon026039321e02()
```

Лямбда AST · строки 143–162

```
142 Захват лямбды — [this]
144 Вызывает Describe("will run BeforeEach and AfterEach blocks", [this]() { BeforeEach([this]() { RunOrder = TEXT("A"); }); It("", EAsyncExecution::ThreadPool, [this]() { RunOrder += TEXT("B"); }); AfterEach([this]() { RunOrder += TEXT("C"); TestEqual("RunOrder", RunOrder, TEXT("ABC")); }); })
```

<a id="sym-816735"></a>

## END_DEFINE_SPEC::__anon026039321e02::__anon026039321f02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 145 · function

```
END_DEFINE_SPEC::__anon026039321e02::__anon026039321f02()
```

Лямбда AST · строки 145–161

```
144 Захват лямбды — [this]
146 Вызывает BeforeEach([this]() { RunOrder = TEXT("A"); })
151 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { RunOrder += TEXT("B"); })
156 Вызывает AfterEach([this]() { RunOrder += TEXT("C"); TestEqual("RunOrder", RunOrder, TEXT("ABC")); })
```

<a id="sym-816736"></a>

## END_DEFINE_SPEC::__anon026039321e02::__anon026039321f02::__anon026039322002

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 147 · function

```
END_DEFINE_SPEC::__anon026039321e02::__anon026039321f02::__anon026039322002()
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [this]
148 Записывает в RunOrder значение TEXT("A")
```

<a id="sym-816737"></a>

## END_DEFINE_SPEC::__anon026039321e02::__anon026039321f02::__anon026039322102

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 152 · function

```
END_DEFINE_SPEC::__anon026039321e02::__anon026039321f02::__anon026039322102()
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [this]
153 Обновляет RunOrder операцией += с TEXT("B")
```

<a id="sym-816738"></a>

## END_DEFINE_SPEC::__anon026039321e02::__anon026039321f02::__anon026039322202

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 157 · function

```
END_DEFINE_SPEC::__anon026039321e02::__anon026039321f02::__anon026039322202()
```

Лямбда AST · строки 157–160

```
156 Захват лямбды — [this]
158 Обновляет RunOrder операцией += с TEXT("C")
159 Вызывает TestEqual("RunOrder", RunOrder, TEXT("ABC"))
```

<a id="sym-816739"></a>

## END_DEFINE_SPEC::__anon026039322302

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 165 · function

```
END_DEFINE_SPEC::__anon026039322302()
```

Лямбда AST · строки 165–251

```
164 Захват лямбды — [this]
166 Вызывает Describe("is called only once", [this]() { BeforeEach([this]() { RunOrder = TEXT(""); }); LatentIt("", [this](const FDoneDelegate Done) { RunOrder += TEXT("X"); if (RunOrder == TEXT("X")) { Async(EAsyncExecution::ThreadPool, [this, Done]() { FPlatformProcess::Sleep(0.3f); Done.Execute(); }); } }); AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); }); })
191 Вызывает Describe("can early exit", [this]() { BeforeEach([this]() { RunOrder = TEXT(""); }); LatentIt("", [this](const FDoneDelegate Done) { RunOrder += TEXT("X"); if (RunOrder == TEXT("X")) { Done.Execute(); } }); AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); }); })
213 Вызывает Describe("can be run async", [this]() { BeforeEach([this]() { RunOrder = TEXT(""); }); LatentIt("", EAsyncExecution::ThreadPool, [this](const FDoneDelegate Done) { FPlatformProcess::Sleep(0.1f); RunOrder += TEXT("X"); Done.Execute(); }); AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); }); })
233 Вызывает Describe("can exit early async", [this]() { BeforeEach([this]() { RunOrder = TEXT(""); }); LatentIt("", EAsyncExecution::ThreadPool, [this](const FDoneDelegate Done) { RunOrder += TEXT("X"); Done.Execute(); }); AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); }); })
```

<a id="sym-816740"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322402

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 167 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322402()
```

Лямбда AST · строки 167–189

```
166 Захват лямбды — [this]
168 Вызывает BeforeEach([this]() { RunOrder = TEXT(""); })
173 Вызывает LatentIt("", [this](const FDoneDelegate Done) { RunOrder += TEXT("X"); if (RunOrder == TEXT("X")) { Async(EAsyncExecution::ThreadPool, [this, Done]() { FPlatformProcess::Sleep(0.3f); Done.Execute(); }); } })
185 Вызывает AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); })
```

<a id="sym-816741"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322402::__anon026039322502

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 169 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322402::__anon026039322502()
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [this]
170 Записывает в RunOrder значение TEXT("")
```

<a id="sym-816742"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322402::__anon026039322602

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 174 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322402::__anon026039322602(const FDoneDelegate Done)
```

Лямбда AST · строки 174–183

```
173 Захват лямбды — [this]
175 Обновляет RunOrder операцией += с TEXT("X")
176 Если (RunOrder == TEXT("X"))
178   Вызывает Async(EAsyncExecution::ThreadPool, [this, Done]() { FPlatformProcess::Sleep(0.3f); Done.Execute(); })
```

<a id="sym-816743"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322402::__anon026039322602::__anon026039322702

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 178 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322402::__anon026039322602::__anon026039322702()
```

Лямбда AST · строки 178–181

```
178 Захват лямбды — [this, Done]
179 Вызывает FPlatformProcess::Sleep(0.3f)
180 Вызывает Done.Execute()
```

<a id="sym-816744"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322402::__anon026039322802

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 186 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322402::__anon026039322802()
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [this]
187 Вызывает TestEqual("RunOrder", RunOrder, TEXT("X"))
```

<a id="sym-816745"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322902

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 192 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322902()
```

Лямбда AST · строки 192–211

```
191 Захват лямбды — [this]
193 Вызывает BeforeEach([this]() { RunOrder = TEXT(""); })
198 Вызывает LatentIt("", [this](const FDoneDelegate Done) { RunOrder += TEXT("X"); if (RunOrder == TEXT("X")) { Done.Execute(); } })
207 Вызывает AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); })
```

<a id="sym-816746"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322902::__anon026039322a02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 194 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322902::__anon026039322a02()
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [this]
195 Записывает в RunOrder значение TEXT("")
```

<a id="sym-816747"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322902::__anon026039322b02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 199 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322902::__anon026039322b02(const FDoneDelegate Done)
```

Лямбда AST · строки 199–205

```
198 Захват лямбды — [this]
200 Обновляет RunOrder операцией += с TEXT("X")
201 Если (RunOrder == TEXT("X"))
203   Вызывает Done.Execute()
```

<a id="sym-816748"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322902::__anon026039322c02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 208 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322902::__anon026039322c02()
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [this]
209 Вызывает TestEqual("RunOrder", RunOrder, TEXT("X"))
```

<a id="sym-816749"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322d02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 214 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322d02()
```

Лямбда AST · строки 214–231

```
213 Захват лямбды — [this]
215 Вызывает BeforeEach([this]() { RunOrder = TEXT(""); })
220 Вызывает LatentIt("", EAsyncExecution::ThreadPool, [this](const FDoneDelegate Done) { FPlatformProcess::Sleep(0.1f); RunOrder += TEXT("X"); Done.Execute(); })
227 Вызывает AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); })
```

<a id="sym-816750"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322d02::__anon026039322e02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 216 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322d02::__anon026039322e02()
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [this]
217 Записывает в RunOrder значение TEXT("")
```

<a id="sym-816751"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322d02::__anon026039322f02

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 221 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322d02::__anon026039322f02(const FDoneDelegate Done)
```

Лямбда AST · строки 221–225

```
220 Захват лямбды — [this]
222 Вызывает FPlatformProcess::Sleep(0.1f)
223 Обновляет RunOrder операцией += с TEXT("X")
224 Вызывает Done.Execute()
```

<a id="sym-816752"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039322d02::__anon026039323002

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 228 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039322d02::__anon026039323002()
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [this]
229 Вызывает TestEqual("RunOrder", RunOrder, TEXT("X"))
```

<a id="sym-816753"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039323102

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 234 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039323102()
```

Лямбда AST · строки 234–250

```
233 Захват лямбды — [this]
235 Вызывает BeforeEach([this]() { RunOrder = TEXT(""); })
240 Вызывает LatentIt("", EAsyncExecution::ThreadPool, [this](const FDoneDelegate Done) { RunOrder += TEXT("X"); Done.Execute(); })
246 Вызывает AfterEach([this]() { TestEqual("RunOrder", RunOrder, TEXT("X")); })
```

<a id="sym-816754"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039323102::__anon026039323202

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 236 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039323102::__anon026039323202()
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [this]
237 Записывает в RunOrder значение TEXT("")
```

<a id="sym-816755"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039323102::__anon026039323302

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 241 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039323102::__anon026039323302(const FDoneDelegate Done)
```

Лямбда AST · строки 241–244

```
240 Захват лямбды — [this]
242 Обновляет RunOrder операцией += с TEXT("X")
243 Вызывает Done.Execute()
```

<a id="sym-816756"></a>

## END_DEFINE_SPEC::__anon026039322302::__anon026039323102::__anon026039323402

Plugins/Tests/TestFramework/Source/TestFramework/Private/AutomationSpec.spec.cpp, строка 247 · function

```
END_DEFINE_SPEC::__anon026039322302::__anon026039323102::__anon026039323402()
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [this]
248 Вызывает TestEqual("RunOrder", RunOrder, TEXT("X"))
```

<a id="sym-816757"></a>

## FTestFrameworkModule::StartupModule

Plugins/Tests/TestFramework/Source/TestFramework/Private/TestFramework.cpp, строка 7 · function

```
void FTestFrameworkModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-816758"></a>

## FTestFrameworkModule::ShutdownModule

Plugins/Tests/TestFramework/Source/TestFramework/Private/TestFramework.cpp, строка 12 · function

```
void FTestFrameworkModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-816759"></a>

## FTestFrameworkModule::StartupModule

Plugins/Tests/TestFramework/Source/TestFramework/Public/TestFramework.h, строка 14 · prototype

```
void FTestFrameworkModule::StartupModule()
```

[Разбор связанной реализации](symbols-0817.md#sym-816757)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-816760"></a>

## FTestFrameworkModule::ShutdownModule

Plugins/Tests/TestFramework/Source/TestFramework/Public/TestFramework.h, строка 15 · prototype

```
void FTestFrameworkModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0817.md#sym-816758)

<a id="sym-816761"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Tests/TestSamples/Source/TestSamples/Private/TestSamples.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTestSamples,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-816762"></a>

## FTestSamplesModule::StartupModule

Plugins/Tests/TestSamples/Source/TestSamples/Private/TestSamples.cpp, строка 11 · function

```
void FTestSamplesModule::StartupModule()
```

AST · строки 11–24

```
14 Вызывает FAutomationTestFramework::Get().OnBeforeAllTestsEvent.AddRaw(this, &FTestSamplesModule::OnBeforeAllTests)
15 Вызывает FAutomationTestFramework::Get().OnAfterAllTestsEvent.AddRaw(this, &FTestSamplesModule::OnAfterAllTests)
18 Вызывает FAutomationTestFramework::Get().OnTestStartEvent.AddRaw(this, &FTestSamplesModule::OnTestStart)
19 Вызывает FAutomationTestFramework::Get().OnTestEndEvent.AddRaw(this, &FTestSamplesModule::OnTestEnd)
22 Вызывает FAutomationTestFramework::Get().GetOnEnteringTestSection(TEXT("TestFramework")).AddRaw(this, &FTestSamplesModule::OnEnteringTestSection)
23 Вызывает FAutomationTestFramework::Get().GetOnLeavingTestSection(TEXT("TestFramework")).AddRaw(this, &FTestSamplesModule::OnLeavingTestSection)
```

<a id="sym-816763"></a>

## FTestSamplesModule::ShutdownModule

Plugins/Tests/TestSamples/Source/TestSamples/Private/TestSamples.cpp, строка 26 · function

```
void FTestSamplesModule::ShutdownModule()
```

AST · строки 26–37

```
29 Вызывает FAutomationTestFramework::Get().OnTestStartEvent.RemoveAll(this)
30 Вызывает FAutomationTestFramework::Get().OnTestEndEvent.RemoveAll(this)
32 Вызывает FAutomationTestFramework::Get().OnBeforeAllTestsEvent.RemoveAll(this)
33 Вызывает FAutomationTestFramework::Get().OnAfterAllTestsEvent.RemoveAll(this)
35 Вызывает FAutomationTestFramework::Get().GetOnEnteringTestSection(TEXT("TestFramework")).RemoveAll(this)
36 Вызывает FAutomationTestFramework::Get().GetOnLeavingTestSection(TEXT("TestFramework")).RemoveAll(this)
```

<a id="sym-816764"></a>

## FTestSamplesModule::OnTestStart

Plugins/Tests/TestSamples/Source/TestSamples/Private/TestSamples.cpp, строка 39 · function

```
void FTestSamplesModule::OnTestStart(FAutomationTestBase * Test)
```

AST с фрагментами · строки 39–45

```
41 Если (Test != nullptr)
43   Вызывает UE_LOGF(LogTestSamples, Verbose, "Starting test: %ls", *Test->GetTestFullName())
```

<a id="sym-816765"></a>

## FTestSamplesModule::OnTestEnd

Plugins/Tests/TestSamples/Source/TestSamples/Private/TestSamples.cpp, строка 46 · function

```
void FTestSamplesModule::OnTestEnd(FAutomationTestBase * Test)
```

AST с фрагментами · строки 46–53

```
48 Если (Test != nullptr)
50   Вызывает UE_LOGF(LogTestSamples, Verbose, "Ending test: %ls", *Test->GetTestFullName())
```

<a id="sym-816766"></a>

## FTestSamplesModule::OnBeforeAllTests

Plugins/Tests/TestSamples/Source/TestSamples/Private/TestSamples.cpp, строка 55 · function

```
void FTestSamplesModule::OnBeforeAllTests()
```

Передаёт управление UE_LOGF с аргументами LogTestSamples, Verbose, "Start running tests". Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает UE_LOGF(LogTestSamples, Verbose, "Start running tests")
```

<a id="sym-816767"></a>

## FTestSamplesModule::OnAfterAllTests

Plugins/Tests/TestSamples/Source/TestSamples/Private/TestSamples.cpp, строка 60 · function

```
void FTestSamplesModule::OnAfterAllTests()
```

Передаёт управление UE_LOGF с аргументами LogTestSamples, Verbose, "Running tests completed". Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает UE_LOGF(LogTestSamples, Verbose, "Running tests completed")
```

<a id="sym-816768"></a>

## FTestSamplesModule::OnEnteringTestSection

Plugins/Tests/TestSamples/Source/TestSamples/Private/TestSamples.cpp, строка 65 · function

```
void FTestSamplesModule::OnEnteringTestSection(const FString & Section)
```

Передаёт управление UE_LOGF с аргументами LogTestSamples, Verbose, "Entering section %ls", *Section. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает UE_LOGF(LogTestSamples, Verbose, "Entering section %ls", *Section)
```

<a id="sym-816769"></a>

## FTestSamplesModule::OnLeavingTestSection

Plugins/Tests/TestSamples/Source/TestSamples/Private/TestSamples.cpp, строка 70 · function

```
void FTestSamplesModule::OnLeavingTestSection(const FString & Section)
```

Передаёт управление UE_LOGF с аргументами LogTestSamples, Verbose, "Leaving section %ls", *Section. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает UE_LOGF(LogTestSamples, Verbose, "Leaving section %ls", *Section)
```

<a id="sym-816770"></a>

## FTestSamplesModule::StartupModule

Plugins/Tests/TestSamples/Source/TestSamples/Public/TestSamples.h, строка 14 · prototype

```
void FTestSamplesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0817.md#sym-816762)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-816771"></a>

## FTestSamplesModule::ShutdownModule

Plugins/Tests/TestSamples/Source/TestSamples/Public/TestSamples.h, строка 15 · prototype

```
void FTestSamplesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0817.md#sym-816763)

<a id="sym-816772"></a>

## FTestSamplesModule::OnBeforeAllTests

Plugins/Tests/TestSamples/Source/TestSamples/Public/TestSamples.h, строка 18 · prototype

```
void FTestSamplesModule::OnBeforeAllTests()
```

[Разбор связанной реализации](symbols-0817.md#sym-816766)

<a id="sym-816773"></a>

## FTestSamplesModule::OnAfterAllTests

Plugins/Tests/TestSamples/Source/TestSamples/Public/TestSamples.h, строка 19 · prototype

```
void FTestSamplesModule::OnAfterAllTests()
```

[Разбор связанной реализации](symbols-0817.md#sym-816767)

<a id="sym-816774"></a>

## FTestSamplesModule::OnTestStart

Plugins/Tests/TestSamples/Source/TestSamples/Public/TestSamples.h, строка 21 · prototype

```
void FTestSamplesModule::OnTestStart(FAutomationTestBase * Test)
```

[Разбор связанной реализации](symbols-0817.md#sym-816764)

<a id="sym-816775"></a>

## FTestSamplesModule::OnTestEnd

Plugins/Tests/TestSamples/Source/TestSamples/Public/TestSamples.h, строка 22 · prototype

```
void FTestSamplesModule::OnTestEnd(FAutomationTestBase * Test)
```

[Разбор связанной реализации](symbols-0817.md#sym-816765)

<a id="sym-816776"></a>

## FTestSamplesModule::OnEnteringTestSection

Plugins/Tests/TestSamples/Source/TestSamples/Public/TestSamples.h, строка 24 · prototype

```
void FTestSamplesModule::OnEnteringTestSection(const FString & Section)
```

[Разбор связанной реализации](symbols-0817.md#sym-816768)

<a id="sym-816777"></a>

## FTestSamplesModule::OnLeavingTestSection

Plugins/Tests/TestSamples/Source/TestSamples/Public/TestSamples.h, строка 25 · prototype

```
void FTestSamplesModule::OnLeavingTestSection(const FString & Section)
```

[Разбор связанной реализации](symbols-0817.md#sym-816769)

<a id="sym-816778"></a>

## UE::SlateWidgetAutomationTest::FSlateTestFocus::Setup

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/FocusTest.cpp, строка 27 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestFocus::Setup(FAutomationTestBase * TestObj)
```

AST · строки 27–46

```
31 Записывает в PanelWidget значение SNew(SWidgetMock<SVerticalBox>)
32 Записывает в SiblingWidget значение CreateWidget()
34 Операция — PanelWidget->AddSlot()[GetSubjectWidget()]
35 Операция — PanelWidget->AddSlot()[SiblingWidget.ToSharedRef()]
37 Вызывает GetMainWindow()->SetContent(PanelWidget.ToSharedRef())
40 Вызывает FSlateApplication::Get().SetUserFocus(0, SiblingWidget)
43 Вызывает GetSubjectWidget()->ClearFunctionRecords()
44 Вызывает SiblingWidget->ClearFunctionRecords()
```

<a id="sym-816779"></a>

## UE::SlateWidgetAutomationTest::FSlateTestFocus::Run

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/FocusTest.cpp, строка 48 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestFocus::Run(FAutomationTestBase * TestObj)
```

AST · строки 48–52

```
51 Вызывает FSlateApplication::Get().SetUserFocus(0, GetSubjectWidget())
```

<a id="sym-816780"></a>

## UE::SlateWidgetAutomationTest::FSlateTestFocus::Validate

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/FocusTest.cpp, строка 54 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestFocus::Validate(FAutomationTestBase * TestObj)
```

AST · строки 54–69

```
57 Вызывает TestObj->AddErrorIfFalse(GetSubjectWidget()->GetValueInFunctionCalls(FTestFunctionNames::NAME_OnFocusReceived) == 1, FString::Printf(TEXT("In %s: OnFocusReceived callback was not called on the widget receiving focus."), GetGeneratedTypeName<T>()))
58 Вызывает TestObj->AddErrorIfFalse(GetSubjectWidget()->GetValueInFunctionCalls(FTestFunctionNames::NAME_OnFocusChanging) == 1, FString::Printf(TEXT("In %s: OnFocusChanging callback was not called on the widget receiving focus."), GetGeneratedTypeName<T>()))
59 Вызывает TestObj->AddErrorIfFalse(SiblingWidget->GetValueInFunctionCalls(FTestFunctionNames::NAME_OnFocusLost) == 1, FString::Printf(TEXT("In %s: OnFocusLost callback was not called on the widget initally having focus."), GetGeneratedTypeName<T>()))
60 Вызывает TestObj->AddErrorIfFalse(SiblingWidget->GetValueInFunctionCalls(FTestFunctionNames::NAME_OnFocusChanging) == 1, FString::Printf(TEXT("In %s: OnFocusChanging callback was not called on the widget initally having focus."), GetGeneratedTypeName<T>()))
63 Вызывает TestObj->AddErrorIfFalse(GetSubjectWidget()->GetValueInFunctionCalls(FTestFunctionNames::NAME_OnFocusLost) == 0, FString::Printf(TEXT("In %s: OnFocusLost callback was called the widget receiving focus."), GetGeneratedTypeName<T>()))
64 Вызывает TestObj->AddErrorIfFalse(SiblingWidget->GetValueInFunctionCalls(FTestFunctionNames::NAME_OnFocusReceived) == 0, FString::Printf(TEXT("In %s: OnFocusReceived callback was called on the widget initally having focus."), GetGeneratedTypeName<T>()))
66 Вызывает TestObj->AddErrorIfFalse(GetSubjectWidget()->HasAnyUserFocus().IsSet(), FString::Printf(TEXT("In %s: No user is focusing on the widget receiving focus."), GetGeneratedTypeName<T>()))
67 Вызывает TestObj->AddErrorIfFalse(GetMainWindow()->HasFocusedDescendants(), FString::Printf(TEXT("In %s: The parent window does not detect that its descendant has focus because it detects no user that is focusing on it."), GetGeneratedTypeName<T>()))
68 Вызывает TestObj->AddErrorIfFalse(PanelWidget->HasFocusedDescendants(), FString::Printf(TEXT("In %s: The immediate parent of the widget does not detect that its descendant has focus because it detects no user that is focusing on it."), GetGeneratedTypeName<T>()))
```

<a id="sym-816781"></a>

## UE::SlateWidgetAutomationTest::FSlateTestFocus::TearDown

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/FocusTest.cpp, строка 71 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestFocus::TearDown(FAutomationTestBase * TestObj)
```

AST · строки 71–74

```
73 Вызывает FSlateApplication::Get().RequestDestroyWindow(GetMainWindow())
```

<a id="sym-816782"></a>

## UE::SlateWidgetAutomationTest::FFocusTest::RunTest

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/FocusTest.cpp, строка 81 · function

```
bool UE::SlateWidgetAutomationTest::FFocusTest::RunTest(const FString & Parameters)
```

AST · строки 81–90

```
83 Объявляет — FSlateTestFocus<SButton> MyTest = FSlateTestFocus<SButton>();
85 Вызывает MyTest.Setup(this)
86 Вызывает MyTest.Run(this)
87 Вызывает MyTest.Validate(this)
88 Вызывает MyTest.TearDown(this)
89 Возвращает true
```

<a id="sym-816783"></a>

## UE::SlateWidgetAutomationTest::FSlateTestTextBlock::FSlateTestTextBlock

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/STextBlockTest.cpp, строка 26 · function

```
UE::SlateWidgetAutomationTest::FSlateTestTextBlock::FSlateTestTextBlock(FString InTestName)
```

AST · строки 26–26

```
26 Инициализирует — : FSlateTestBase<STextBlock>(MoveTemp(InTestName))
26 Пустое тело функции.
```

<a id="sym-816784"></a>

## UE::SlateWidgetAutomationTest::FSlateTestTextBlock::Setup

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/STextBlockTest.cpp, строка 28 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestTextBlock::Setup(FAutomationTestBase * TestObj)
```

AST · строки 28–52

```
31 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
32 Операция — VerticalBox->AddSlot()[GetSubjectWidget()]
33 Вызывает GetMainWindow()->SetContent(VerticalBox)
36 Объявляет — FString TestText = "ExampleText";
37 Вызывает GetSubjectWidget()->SetText(FText::FromString(TestText))
40 Вызывает GetMainWindow()->SetAllowFastUpdate(true)
44 Вызывает TestObj->AddCommand(new FDelayedFunctionLatentCommand([this, TestObj]() { GetSubjectWidget()->ClearFunctionRecords(); // 5. Load the JSON object for this test. The data will be used as the ground truth of the test. // It is important to call this function after ClearFunctionRecords(), otherwise we may end up clearing the errors we faced during file I/O. GetSubjectWidget()->FindOrCreateTestJSONFile(GetTestName()); }, 0.1f))
```

<a id="sym-816785"></a>

## UE::SlateWidgetAutomationTest::FSlateTestTextBlock::Setup::__anon2db58d640102

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/STextBlockTest.cpp, строка 45 · function

```
UE::SlateWidgetAutomationTest::FSlateTestTextBlock::Setup::__anon2db58d640102()
```

Лямбда AST · строки 45–51

```
44 Захват лямбды — [this, TestObj]
46 Вызывает GetSubjectWidget()->ClearFunctionRecords()
50 Вызывает GetSubjectWidget()->FindOrCreateTestJSONFile(GetTestName())
```

<a id="sym-816786"></a>

## UE::SlateWidgetAutomationTest::FSlateTestTextBlock::Run

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/STextBlockTest.cpp, строка 54 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestTextBlock::Run(FAutomationTestBase * TestObj)
```

AST · строки 54–57

```
56 Вызывает GetSubjectWidget()->SetColorAndOpacity(FSlateColor(FLinearColor(0.5f,0.4f,0.3f,0.9f)))
```

<a id="sym-816787"></a>

## UE::SlateWidgetAutomationTest::FSlateTestTextBlock::Validate

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/STextBlockTest.cpp, строка 59 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestTextBlock::Validate(FAutomationTestBase * TestObj)
```

AST · строки 59–85

```
63 Если (!JSONValidation(TestObj, "ColorAndOpacity"))
65   Завершает вызов без значения
69 Вызывает ValidatePropertyChange<FSlateColor>(TestObj, &STextBlock::GetColorAndOpacity, "ColorAndOpacity", FSlateColor(FLinearColor(0.5f, 0.4f, 0.3f, 0.9f)), EInvalidateWidgetReason::Layout|EInvalidateWidgetReason::Paint)
73 Вызывает TestObj->AddCommand(new FDelayedFunctionLatentCommand([this, TestObj]() { if (!GetMainWindow()->Advanced_IsInvalidationRoot()) { // Confirm that the payload tint calculated in OnPaint matches the color we set in the test. if (TSharedPtr<FJsonObject> JsonObject = GetSubjectWidget()->GetTestJSONObject()) { FString PayloadTint = JsonObject->GetObjectField(TEXT("ShapedTextPayload"))->GetStringField(TEXT("Tint")); TestObj->AddErrorIfFalse(PayloadTint == FLinearColor(0.5f, 0.4f, 0.3f, 0.9f).ToString(), FString::Printf(TEXT("In %s: The tint of the payload does not match the passed color. Expected: %s, Actual: %s"), GetGeneratedTypeName<STextBlock>(), *FLinearColor(0.5f, 0.4f, 0.3f, 0.9f).ToString(), *PayloadTint)); } } }, 0.1f))
```

<a id="sym-816788"></a>

## UE::SlateWidgetAutomationTest::FSlateTestTextBlock::Validate::__anon2db58d640202

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/STextBlockTest.cpp, строка 74 · function

```
UE::SlateWidgetAutomationTest::FSlateTestTextBlock::Validate::__anon2db58d640202()
```

Лямбда AST · строки 74–84

```
73 Захват лямбды — [this, TestObj]
75 Если (!GetMainWindow()->Advanced_IsInvalidationRoot())
78   Если (TSharedPtr<FJsonObject> JsonObject = GetSubjectWidget()->GetTestJSONObject())
80     Объявляет — FString PayloadTint = JsonObject->GetObjectField(TEXT("ShapedTextPayload"))->GetStringField(TEXT("Tint"));
81     Вызывает TestObj->AddErrorIfFalse(PayloadTint == FLinearColor(0.5f, 0.4f, 0.3f, 0.9f).ToString(), FString::Printf(TEXT("In %s: The tint of the payload does not match the passed color. Expected: %s, Actual: %s"), GetGeneratedTypeName<STextBlock>(), *FLinearColor(0.5f, 0.4f, 0.3f, 0.9f).ToString(), *PayloadTint))
```

<a id="sym-816789"></a>

## UE::SlateWidgetAutomationTest::FSlateTestTextBlock::TearDown

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/STextBlockTest.cpp, строка 87 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestTextBlock::TearDown(FAutomationTestBase * TestObj)
```

AST · строки 87–94

```
89 Если (GetSubjectWidget()->GetTestJSONObjectToWrite().IsValid() && !FSlateTestHelper::WriteJSONToTxt(GetSubjectWidget()->GetTestJSONObjectToWrite().ToSharedRef(), GetTestName()))
91   Вызывает TestObj->AddError(FString::Printf(TEXT("Failed to write the ground truth JSON file for the test %s."), *GetTestName()))
93 Вызывает FSlateApplication::Get().RequestDestroyWindow(GetMainWindow())
```

<a id="sym-816790"></a>

## UE::SlateWidgetAutomationTest::FTextBlockTest::RunTest

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/STextBlockTest.cpp, строка 97 · function

```
bool UE::SlateWidgetAutomationTest::FTextBlockTest::RunTest(const FString & Parameters)
```

AST · строки 97–120

```
99 Объявляет — TSharedPtr<FSlateTestTextBlock> MyTest = MakeShared<FSlateTestTextBlock>(TEXT("SlateTestTextBlock_ColorAndOpacity"));
101 Вызывает MyTest->Setup(this)
106 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, MyTest]() { MyTest->Run(this); MyTest->Validate(this); // Wait for ValidateTest to finish. this->AddCommand(new FDelayedFunctionLatentCommand([this, MyTest]() { MyTest->TearDown(this); }, 0.1f)); }, 0.1f))
119 Возвращает true
```

<a id="sym-816791"></a>

## UE::SlateWidgetAutomationTest::FTextBlockTest::RunTest::__anon2db58d640302

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/STextBlockTest.cpp, строка 107 · function

```
UE::SlateWidgetAutomationTest::FTextBlockTest::RunTest::__anon2db58d640302()
```

Лямбда AST · строки 107–117

```
106 Захват лямбды — [this, MyTest]
108 Вызывает MyTest->Run(this)
109 Вызывает MyTest->Validate(this)
112 Вызывает this->AddCommand(new FDelayedFunctionLatentCommand([this, MyTest]() { MyTest->TearDown(this); }, 0.1f))
```

<a id="sym-816792"></a>

## UE::SlateWidgetAutomationTest::FTextBlockTest::RunTest::__anon2db58d640302::__anon2db58d640402

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/STextBlockTest.cpp, строка 113 · function

```
UE::SlateWidgetAutomationTest::FTextBlockTest::RunTest::__anon2db58d640302::__anon2db58d640402()
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this, MyTest]
114 Вызывает MyTest->TearDown(this)
```

<a id="sym-816793"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::WriteJSONToTxt

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/SlateTestHelper.cpp, строка 15 · function

```
bool UE::SlateWidgetAutomationTest::FSlateTestHelper::WriteJSONToTxt(TSharedRef<FJsonObject> ObjToWrite,const FString & TestName)
```

AST · строки 15–25

```
17 Объявляет — FString JsonString;
18 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&JsonString);
19 Если (FJsonSerializer::Serialize(ObjToWrite, JsonWriter, true))
21   Возвращает FFileHelper::SaveStringToFile(JsonString, *FSlateTestHelper::GetFullPath(TestName))
24 Возвращает false
```

<a id="sym-816794"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::LoadJSONFromTxt

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/SlateTestHelper.cpp, строка 27 · function

```
TSharedPtr<FJsonObject> UE::SlateWidgetAutomationTest::FSlateTestHelper::LoadJSONFromTxt(const FString & TestName)
```

AST · строки 27–40

```
29 Объявляет — FString JsonString;
30 Объявляет — TSharedPtr<FJsonObject> OutJsonObject;
33 Если (FFileHelper::LoadFileToString(JsonString, *FSlateTestHelper::GetFullPath(TestName)))
35   Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString);
36   Вызывает FJsonSerializer::Deserialize(JsonReader, OutJsonObject)
39 Возвращает OutJsonObject
```

<a id="sym-816795"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::GetFullPath

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/SlateTestHelper.cpp, строка 42 · function

```
FString UE::SlateWidgetAutomationTest::FSlateTestHelper::GetFullPath(FStringView TestName)
```

AST · строки 42–47

```
44 Объявляет — FString FileLocation = FPaths::ConvertRelativePathToFull(FPaths::EnginePluginsDir()) + TEXT("Tests/WidgetAutomationTests/Resources/TestBaselineFiles/");
45 Объявляет — FString FullPath = FString::Printf(TEXT("%sUIAutomation_%s.json"), *FileLocation, TestName.GetData());
46 Возвращает FullPath
```

<a id="sym-816796"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/SlateTestHelper.cpp, строка 49 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson(const FGeometry & MyGeometry,TSharedPtr<FJsonObject> MyJsonObject)
```

AST · строки 49–52

```
51 Вызывает MyJsonObject->SetStringField(TEXT("AllottedGeometry"), MyGeometry.ToString())
```

<a id="sym-816797"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/SlateTestHelper.cpp, строка 54 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson(const FWidgetStyle & InWidgetStyle,TSharedPtr<FJsonObject> MyJsonObject)
```

AST · строки 54–61

```
56 Объявляет — TSharedPtr<FJsonObject> InnerJsonObject = MakeShared<FJsonObject>();
57 Вызывает InnerJsonObject->SetStringField(TEXT("ColorAndOpacityTint"), InWidgetStyle.GetColorAndOpacityTint().ToString())
58 Вызывает InnerJsonObject->SetStringField(TEXT("ForegroundColor"), InWidgetStyle.GetForegroundColor().ToString())
59 Вызывает InnerJsonObject->SetStringField(TEXT("SubduedForeground"), InWidgetStyle.GetSubduedForegroundColor().ToString())
60 Вызывает MyJsonObject->SetObjectField(TEXT("WidgetStyle"), InnerJsonObject)
```

<a id="sym-816798"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/SlateTestHelper.cpp, строка 63 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson(const FSlateShapedTextElement & ShapedTextElement,TSharedPtr<FJsonObject> MyJsonObject)
```

AST · строки 63–69

```
65 Объявляет — TSharedPtr<FJsonObject> InnerJsonObject = MakeShared<FJsonObject>();
66 Вызывает InnerJsonObject->SetStringField(TEXT("Tint"), ShapedTextElement.GetTint().ToString())
67 Вызывает InnerJsonObject->SetStringField(TEXT("OutlineTint"), ShapedTextElement.GetOutlineTint().ToString())
68 Вызывает MyJsonObject->SetObjectField(TEXT("ShapedTextElement"), InnerJsonObject)
```

<a id="sym-816799"></a>

## FWidgetAutomationTests::StartupModule

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetAutomationTestsModule.cpp, строка 8 · prototype

```
void FWidgetAutomationTests::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-816800"></a>

## FWidgetAutomationTests::ShutdownModule

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetAutomationTestsModule.cpp, строка 9 · prototype

```
void FWidgetAutomationTests::ShutdownModule()
```

[Разбор связанной реализации](symbols-0817.md#sym-816802)

<a id="sym-816801"></a>

## IMPLEMENT_MODULE

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetAutomationTestsModule.cpp, строка 12 · function

```
IMPLEMENT_MODULE(IWidgetAutomationTests,WidgetAutomationTests)
```

Границы Ctags · строки 12–17

```
15 Пустое тело функции.
```

<a id="sym-816802"></a>

## FWidgetAutomationTests::ShutdownModule

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetAutomationTestsModule.cpp, строка 19 · function

```
void FWidgetAutomationTests::ShutdownModule()
```

AST · строки 19–23

```
20 Пустое тело функции.
```

<a id="sym-816803"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::ClearFunctionRecords

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 20 · function

```
void UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::ClearFunctionRecords()
```

AST · строки 20–24

```
22 Вызывает FunctionCalls.Empty()
23 Вызывает DataValidations.Empty()
```

<a id="sym-816804"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestName

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 26 · function

```
const FString & UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestName() const
```

Границы Ctags · строки 26–29

```
28 Возвращает TestName
```

<a id="sym-816805"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestJSONObject

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 31 · function

```
TSharedPtr<FJsonObject> UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestJSONObject() const
```

AST · строки 31–34

```
33 Возвращает TestJsonObject
```

<a id="sym-816806"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestJSONObjectToWrite

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 36 · function

```
TSharedPtr<FJsonObject> UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestJSONObjectToWrite() const
```

AST · строки 36–39

```
38 Возвращает WriteJsonObject
```

<a id="sym-816807"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::FindOrCreateTestJSONFile

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 41 · function

```
void UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::FindOrCreateTestJSONFile(const FString & InTestName)
```

AST · строки 41–62

```
46 Записывает в TestName значение InTestName
47 Если (FPaths::FileExists(FSlateTestHelper::GetFullPath(TestName)))
49   Записывает в TestJsonObject значение FSlateTestHelper::LoadJSONFromTxt(TestName)
50   Записывает в WriteJsonObject значение nullptr
51   Если (!TestJsonObject.IsValid())
53     Вызывает DataValidations.Add(FTestIONames::NAME_FailedToLoadJSON, true)
56 Иначе
58   Вызывает DataValidations.Add(FTestIONames::NAME_TestFileNotFound, true)
59   Записывает в TestJsonObject значение nullptr
60   Записывает в WriteJsonObject значение MakeShared<FJsonObject>()
```

<a id="sym-816808"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IsKeyInFunctionCalls

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 64 · function

```
bool UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IsKeyInFunctionCalls(const FName & FuncName) const
```

Возвращает результат FunctionCalls.Contains с аргументами FuncName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FunctionCalls.Contains(FuncName)
```

<a id="sym-816809"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetValueInFunctionCalls

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 69 · function

```
int32 UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetValueInFunctionCalls(const FName & FuncName) const
```

AST · строки 69–72

```
71 Возвращает FunctionCalls.Contains(FuncName) ? FunctionCalls[FuncName] : 0
```

<a id="sym-816810"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IsKeyInDataValidations

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 74 · function

```
bool UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IsKeyInDataValidations(const FName & FuncName) const
```

Возвращает результат DataValidations.Contains с аргументами FuncName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает DataValidations.Contains(FuncName)
```

<a id="sym-816811"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetValueInDataValidations

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 79 · function

```
bool UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetValueInDataValidations(const FName & FuncName) const
```

Возвращает результат индексирования DataValidations значением FuncName. Проверка допустимости индекса внутри оператора [] зависит от типа DataValidations.

AST · строки 79–82

```
81 Возвращает DataValidations[FuncName]
```

<a id="sym-816812"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IncrementCall

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 84 · function

```
void UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IncrementCall(const FName & FuncName) const
```

AST · строки 84–88

```
86 Объявляет — int32& FunctionCallNum = FunctionCalls.FindOrAdd(FuncName);
87 Обновляет FunctionCallNum операцией += с 1
```

<a id="sym-816813"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::OnPaintDataValidation

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 90 · function

```
void UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::OnPaintDataValidation(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 90–151

```
93 Если (TestJsonObject.IsValid())
96   Если (TestJsonObject->GetStringField(TEXT("AllottedGeometry")) == AllottedGeometry.ToString() && TestJsonObject->GetObjectField(TEXT("WidgetStyle"))->GetStringField(TEXT("ColorAndOpacityTint")) == InWidgetStyle.GetColorAndOpacityTint().ToString() && TestJsonObject->GetObjectField(TEXT("WidgetStyle"))->GetStringField(TEXT("ForegroundColor")) == InWidgetStyle.GetForegroundColor().ToString() && TestJsonObject->GetObjectField(TEXT("WidgetStyle"))->GetStringField(TEXT("SubduedForeground")) == InWidgetStyle.GetSubduedForegroundColor().ToString())
102     Перебор — for (FSlateCachedElementList* CachedElementList : OutDrawElements.GetCurrentCachedElementWithNewData())
104       Если (CachedElementList != nullptr)
107         Перебор — for (const FSlateShapedTextElement& DrawElements : CachedElementList->DrawElements.Get<(uint8)EElementType::ET_ShapedText>())
109           Если (TestJsonObject->GetObjectField(TEXT("ShapedTextElement"))->GetStringField(TEXT("Tint")) == DrawElements.GetTint().ToString() && TestJsonObject->GetObjectField(TEXT("ShapedTextElement"))->GetStringField(TEXT("OutlineTint")) == DrawElements.GetOutlineTint().ToString())
112             Если (!DataValidations.Contains(FTestFunctionNames::NAME_OnPaint))
114               Вызывает DataValidations.Add(FTestFunctionNames::NAME_OnPaint, true)
117           Иначе
119             Вызывает DataValidations.Add(FTestFunctionNames::NAME_OnPaint, false)
126   Иначе
128     Вызывает DataValidations.Add(FTestFunctionNames::NAME_OnPaint, false)
131 Иначе
131   Если (WriteJsonObject.IsValid())
133     Вызывает FSlateTestHelper::ToJson(AllottedGeometry, WriteJsonObject)
134     Вызывает FSlateTestHelper::ToJson(InWidgetStyle, WriteJsonObject)
135     Перебор — for (FSlateCachedElementList* CachedElementList : OutDrawElements.GetCurrentCachedElementWithNewData())
137       Если (CachedElementList != nullptr)
140         Перебор — for (const FSlateShapedTextElement& DrawElements : CachedElementList->DrawElements.Get<(uint8)EElementType::ET_ShapedText>())
142           Вызывает FSlateTestHelper::ToJson(DrawElements, WriteJsonObject)
147   Иначе
149     Вызывает DataValidations.Add(FTestIONames::NAME_BadTestFile, true)
```

<a id="sym-816814"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::ComputeDesiredSizeDataValidation

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.cpp, строка 153 · function

```
void UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::ComputeDesiredSizeDataValidation(float LayoutScaleMultiplier,FVector2D RealComputedSize) const
```

AST · строки 153–179

```
156 Если (TestJsonObject.IsValid())
159   Если (TestJsonObject->GetNumberField(TEXT("ComputeDesiredSizeX")) == RealComputedSize.X && TestJsonObject->GetNumberField(TEXT("ComputeDesiredSizeY")) == RealComputedSize.Y)
161     Вызывает DataValidations.Add(FTestFunctionNames::NAME_ComputeDesiredSize, true)
164   Иначе
166     Вызывает DataValidations.Add(FTestFunctionNames::NAME_ComputeDesiredSize, false)
169 Иначе
169   Если (WriteJsonObject.IsValid())
171     Вызывает WriteJsonObject->SetNumberField(TEXT("ComputeDesiredSizeX"), RealComputedSize.X)
172     Вызывает WriteJsonObject->SetNumberField(TEXT("ComputeDesiredSizeY"), RealComputedSize.Y)
175   Иначе
177     Вызывает DataValidations.Add(FTestIONames::NAME_BadTestFile, true)
```

<a id="sym-816815"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::ClearFunctionRecords

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 20 · prototype

```
void UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::ClearFunctionRecords()
```

[Разбор связанной реализации](symbols-0817.md#sym-816803)

<a id="sym-816816"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestName

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 22 · prototype

```
const FString & UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestName() const
```

[Разбор связанной реализации](symbols-0817.md#sym-816804)

<a id="sym-816817"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestJSONObject

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 23 · prototype

```
TSharedPtr<FJsonObject> UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestJSONObject() const
```

[Разбор связанной реализации](symbols-0817.md#sym-816805)

<a id="sym-816818"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestJSONObjectToWrite

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 24 · prototype

```
TSharedPtr<FJsonObject> UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetTestJSONObjectToWrite() const
```

[Разбор связанной реализации](symbols-0817.md#sym-816806)

<a id="sym-816819"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::FindOrCreateTestJSONFile

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 25 · prototype

```
void UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::FindOrCreateTestJSONFile(const FString & InTestName)
```

[Разбор связанной реализации](symbols-0817.md#sym-816807)

<a id="sym-816820"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IsKeyInFunctionCalls

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 27 · prototype

```
bool UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IsKeyInFunctionCalls(const FName & FuncName) const
```

[Разбор связанной реализации](symbols-0817.md#sym-816808)

<a id="sym-816821"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetValueInFunctionCalls

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 30 · prototype

```
int32 UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetValueInFunctionCalls(const FName & FuncName) const
```

[Разбор связанной реализации](symbols-0817.md#sym-816809)

Комментарий исходника

```
Return the number of times we called the function with the name FuncName.
```

<a id="sym-816822"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IsKeyInDataValidations

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 32 · prototype

```
bool UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IsKeyInDataValidations(const FName & FuncName) const
```

[Разбор связанной реализации](symbols-0817.md#sym-816810)

<a id="sym-816823"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetValueInDataValidations

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 33 · prototype

```
bool UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::GetValueInDataValidations(const FName & FuncName) const
```

[Разбор связанной реализации](symbols-0817.md#sym-816811)

<a id="sym-816824"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IncrementCall

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 36 · prototype

```
void UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::IncrementCall(const FName & FuncName) const
```

[Разбор связанной реализации](symbols-0817.md#sym-816812)

Комментарий исходника

```
Increase (by 1) the number of times we called the function with the name FuncName.
```

<a id="sym-816825"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::OnPaintDataValidation

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 38 · prototype

```
void UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::OnPaintDataValidation(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0817.md#sym-816813)

<a id="sym-816826"></a>

## UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::ComputeDesiredSizeDataValidation

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Private/WidgetMockNonTemplate.h, строка 40 · prototype

```
void UE::SlateWidgetAutomationTest::FWidgetMockNonTemplate::ComputeDesiredSizeDataValidation(float LayoutScaleMultiplier,FVector2D RealComputedSize) const
```

[Разбор связанной реализации](symbols-0817.md#sym-816814)

<a id="sym-816827"></a>

## IWidgetAutomationTests::Get

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/IWidgetAutomationTestsModule.h, строка 25 · function

```
IWidgetAutomationTests & IWidgetAutomationTests::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IWidgetAutomationTests>("WidgetAutomationTests")
```

<a id="sym-816828"></a>

## IWidgetAutomationTests::IsAvailable

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/IWidgetAutomationTestsModule.h, строка 35 · function

```
bool IWidgetAutomationTests::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded("WidgetAutomationTests")
```

<a id="sym-816829"></a>

## UE::SlateWidgetAutomationTest::SWidgetMock::OnFocusReceived

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SWidgetMock.h, строка 20 · function

```
FReply UE::SlateWidgetAutomationTest::SWidgetMock::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 20–25

```
22 Вызывает T::OnFocusReceived(MyGeometry, InFocusEvent)
23 Вызывает IncrementCall(FTestFunctionNames::NAME_OnFocusReceived)
24 Возвращает FReply::Unhandled()
```

<a id="sym-816830"></a>

## UE::SlateWidgetAutomationTest::SWidgetMock::OnFocusLost

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SWidgetMock.h, строка 27 · function

```
void UE::SlateWidgetAutomationTest::SWidgetMock::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 27–31

```
29 Вызывает T::OnFocusLost(InFocusEvent)
30 Вызывает IncrementCall(FTestFunctionNames::NAME_OnFocusLost)
```

<a id="sym-816831"></a>

## UE::SlateWidgetAutomationTest::SWidgetMock::OnFocusChanging

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SWidgetMock.h, строка 33 · function

```
void UE::SlateWidgetAutomationTest::SWidgetMock::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 33–37

```
35 Вызывает T::OnFocusChanging(PreviousFocusPath, NewWidgetPath, InFocusEvent)
36 Вызывает IncrementCall(FTestFunctionNames::NAME_OnFocusChanging)
```

<a id="sym-816832"></a>

## UE::SlateWidgetAutomationTest::SWidgetMock::ComputeDesiredSize

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SWidgetMock.h, строка 40 · function

```
FVector2D UE::SlateWidgetAutomationTest::SWidgetMock::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 40–47

```
42 Вызывает IncrementCall(FTestFunctionNames::NAME_ComputeDesiredSize)
43 Объявляет — FVector2D RealComputedSize = T::ComputeDesiredSize(LayoutScaleMultiplier);
45 Вызывает ComputeDesiredSizeDataValidation(LayoutScaleMultiplier, RealComputedSize)
46 Возвращает RealComputedSize
```

<a id="sym-816833"></a>

## UE::SlateWidgetAutomationTest::SWidgetMock::OnPaint

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SWidgetMock.h, строка 50 · function

```
int32 UE::SlateWidgetAutomationTest::SWidgetMock::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 50–57

```
52 Вызывает IncrementCall(FTestFunctionNames::NAME_OnPaint)
53 Объявляет — int32 RealLayer = T::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
55 Вызывает this->OnPaintDataValidation(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
56 Возвращает RealLayer
```

<a id="sym-816834"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::FSlateTestBase

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 30 · function

```
UE::SlateWidgetAutomationTest::FSlateTestBase::FSlateTestBase()
```

AST · строки 30–31

```
30 Инициализирует — : FSlateTestBase(TEXT(""))
31 Пустое тело функции.
```

<a id="sym-816835"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::FSlateTestBase

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 33 · function

```
UE::SlateWidgetAutomationTest::FSlateTestBase::FSlateTestBase(FString InTestName)
```

AST · строки 33–41

```
33 Инициализирует — : MainWindow(SNew(SWindow) .ClientSize(FVector2D(1000.f, 700.f)) .SupportsMinimize(false)), SubjectWidget(CreateWidget()), TestName(MoveTemp(InTestName))
40 Вызывает FSlateApplication::Get().AddWindow(MainWindow)
```

<a id="sym-816836"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::Setup

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 43 · prototype

```
void UE::SlateWidgetAutomationTest::FSlateTestBase::Setup(FAutomationTestBase * TestObj)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-816837"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::Run

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 45 · prototype

```
void UE::SlateWidgetAutomationTest::FSlateTestBase::Run(FAutomationTestBase * TestObj)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-816838"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::Validate

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 47 · prototype

```
void UE::SlateWidgetAutomationTest::FSlateTestBase::Validate(FAutomationTestBase * TestObj)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-816839"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::TearDown

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 49 · prototype

```
void UE::SlateWidgetAutomationTest::FSlateTestBase::TearDown(FAutomationTestBase * TestObj)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-816840"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::GetMainWindow

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 51 · function

```
TSharedRef<SWindow> UE::SlateWidgetAutomationTest::FSlateTestBase::GetMainWindow() const
```

AST · строки 51–54

```
53 Возвращает MainWindow
```

<a id="sym-816841"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::GetSubjectWidget

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 56 · function

```
TSharedRef<SWidgetMock<T>> UE::SlateWidgetAutomationTest::FSlateTestBase::GetSubjectWidget() const
```

AST · строки 56–59

```
58 Возвращает SubjectWidget
```

<a id="sym-816842"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::CreateWidget

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 61 · function

```
TSharedRef<SWidgetMock<T>> UE::SlateWidgetAutomationTest::FSlateTestBase::CreateWidget() const
```

Возвращает результат SNew с аргументами SWidgetMock<T>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает SNew(SWidgetMock<T>)
```

<a id="sym-816843"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::GetTestName

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 66 · function

```
const FString & UE::SlateWidgetAutomationTest::FSlateTestBase::GetTestName() const
```

Границы Ctags · строки 66–69

```
68 Возвращает TestName
```

<a id="sym-816844"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::ValidatePropertyChange

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 73 · function

```
void UE::SlateWidgetAutomationTest::FSlateTestBase::ValidatePropertyChange(FAutomationTestBase * TestObj,typename TMemFunPtrType<true,T,PropertyType ()>::Type Getter,const FString & PropertyName,PropertyType TestValue,EInvalidateWidgetReason InvalidateReason)
```

AST · строки 73–117

```
76 Вызывает TestObj->AddErrorIfFalse((SubjectWidget.Get().*Getter)() == TestValue, FString::Printf(TEXT("In %s: The property %s was not set."), GetGeneratedTypeName<T>(), *PropertyName))
79 Если (!MainWindow->Advanced_IsInvalidationRoot())
81   Вызывает TestObj->AddError(FString::Printf(TEXT("In %s: Slate.EnableGlobalInvalidation is disabled. Please enable it and run the test again."), GetGeneratedTypeName<T>()))
83 Иначе
85   Вызывает TestObj->AddErrorIfFalse(SubjectWidget->GetProxyHandle().IsValid(SubjectWidget.Get()), FString::Printf(TEXT("In %s: The widget doesn't have a valid Invalidation Root. Make sure the widget is added to a window in the previous frame, and the window has fast update enabled."), GetGeneratedTypeName<T>()))
92   Вызывает TestObj->AddCommand(new FDelayedFunctionLatentCommand([this, WidgetRef = GetSubjectWidget(), TestObj, InvalidateReason, PropertyName, MyWindow = MainWindow]() { // We have to do this JSON check here because we attempt to read/write the JSON file in this frame for the first time. if (WidgetRef->IsKeyInDataValidations(FTestIONames::NAME_BadTestFile)) { FString FileLocation = FSlateTestHelper::GetFullPath(TestName); TestObj->AddError(FString::Printf(TEXT("In property %s in %s. The ground truth JSON file '%s' for this test was not found and could not be created. Did you forget to call FindOrCreateTestJSONFile in the setup of your test?"), *PropertyName, GetGeneratedTypeName<T>(), *FileLocation)); } else { if (EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::Layout)) { TestObj->AddErrorIfFalse(WidgetRef->GetValueInFunctionCalls(FTestFunctionNames::NAME_ComputeDesiredSize) == 1, FString::Printf(TEXT("In %s: ComputeDesiredSize was not called after the property %s changed."), GetGeneratedTypeName<T>(), *PropertyName)); TestObj->AddErrorIfFalse(WidgetRef->IsKeyInDataValidations(FTestFunctionNames::NAME_ComputeDesiredSize) && WidgetRef->GetValueInDataValidations(FTestFunctionNames::NAME_ComputeDesiredSize), FString::Printf(TEXT("In %s: The computed desired size is wrong or does not exist after property %s changed."), GetGeneratedTypeName<T>(), *PropertyName)); } if (EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::Paint)) { TestObj->AddErrorIfFalse(WidgetRef->GetValueInFunctionCalls(FTestFunctionNames::NAME_OnPaint) == 1, FString::Printf(TEXT("In %s: OnPaint was not called after the property %s changed in widget. Make sure the widget is being invalidated."), GetGeneratedTypeName<T>(), *PropertyName)); TestObj->AddErrorIfFalse(WidgetRef->IsKeyInDataValidations(FTestFunctionNames::NAME_OnPaint) && WidgetRef->GetValueInDataValidations(FTestFunctionNames::NAME_OnPaint), FString::Printf(TEXT("In %s: The list of elements to draw is wrong or does not exist."), GetGeneratedTypeName<T>())); } } }, 0.1f))
```

<a id="sym-816845"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::ValidatePropertyChange::__anon4433027e0102

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 93 · function

```
UE::SlateWidgetAutomationTest::FSlateTestBase::ValidatePropertyChange::__anon4433027e0102()
```

Лямбда AST · строки 93–115

```
92 Захват лямбды — [this, WidgetRef = GetSubjectWidget(), TestObj, InvalidateReason, PropertyName, MyWindow = MainWindow]
95 Если (WidgetRef->IsKeyInDataValidations(FTestIONames::NAME_BadTestFile))
97   Объявляет — FString FileLocation = FSlateTestHelper::GetFullPath(TestName);
98   Вызывает TestObj->AddError(FString::Printf(TEXT("In property %s in %s. The ground truth JSON file '%s' for this test was not found and could not be created. Did you forget to call FindOrCreateTestJSONFile in the setup of your test?"), *PropertyName, GetGeneratedTypeName<T>(), *FileLocation))
100 Иначе
102   Если (EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::Layout))
104     Вызывает TestObj->AddErrorIfFalse(WidgetRef->GetValueInFunctionCalls(FTestFunctionNames::NAME_ComputeDesiredSize) == 1, FString::Printf(TEXT("In %s: ComputeDesiredSize was not called after the property %s changed."), GetGeneratedTypeName<T>(), *PropertyName))
105     Вызывает TestObj->AddErrorIfFalse(WidgetRef->IsKeyInDataValidations(FTestFunctionNames::NAME_ComputeDesiredSize) && WidgetRef->GetValueInDataValidations(FTestFunctionNames::NAME_ComputeDesiredSize), FString::Printf(TEXT("In %s: The computed desired size is wrong or does not exist after property %s changed."), GetGeneratedTypeName<T>(), *PropertyName))
108   Если (EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::Paint))
110     Вызывает TestObj->AddErrorIfFalse(WidgetRef->GetValueInFunctionCalls(FTestFunctionNames::NAME_OnPaint) == 1, FString::Printf(TEXT("In %s: OnPaint was not called after the property %s changed in widget. Make sure the widget is being invalidated."), GetGeneratedTypeName<T>(), *PropertyName))
111     Вызывает TestObj->AddErrorIfFalse(WidgetRef->IsKeyInDataValidations(FTestFunctionNames::NAME_OnPaint) && WidgetRef->GetValueInDataValidations(FTestFunctionNames::NAME_OnPaint), FString::Printf(TEXT("In %s: The list of elements to draw is wrong or does not exist."), GetGeneratedTypeName<T>()))
```

<a id="sym-816846"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::~FSlateTestBase

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 119 · prototype

```
UE::SlateWidgetAutomationTest::FSlateTestBase::~FSlateTestBase()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-816847"></a>

## UE::SlateWidgetAutomationTest::FSlateTestBase::JSONValidation

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestBase.h, строка 121 · function

```
bool UE::SlateWidgetAutomationTest::FSlateTestBase::JSONValidation(FAutomationTestBase * TestObj,const FString & PropertyName)
```

AST · строки 121–135

```
123 Если (SubjectWidget->IsKeyInDataValidations(FTestIONames::NAME_TestFileNotFound))
125   Объявляет — FString FileLocation = FSlateTestHelper::GetFullPath(TestName);
126   Вызывает TestObj->AddError(FString::Printf(TEXT("Skipping the test for the property %s in %s. The ground truth JSON file for this test was not found looking under path: %s.\n This is expected only if this test is being run for the first time after creation or modification. If this is the case, please run the test again."), *PropertyName, GetGeneratedTypeName<T>(), *FileLocation))
127   Возвращает false
129 Если (SubjectWidget->IsKeyInDataValidations(FTestIONames::NAME_FailedToLoadJSON))
131   Вызывает TestObj->AddError(FString::Printf(TEXT("Skipping the test for the property %s in %s. The ground truth JSON file for this test was found but could not be loaded."), *PropertyName, GetGeneratedTypeName<T>()))
132   Возвращает false
134 Возвращает true
```

<a id="sym-816848"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::WriteJSONToTxt

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestHelper.h, строка 21 · prototype

```
bool UE::SlateWidgetAutomationTest::FSlateTestHelper::WriteJSONToTxt(TSharedRef<FJsonObject> ObjToWrite,const FString & TestName)
```

[Разбор связанной реализации](symbols-0817.md#sym-816793)

Комментарий исходника

```
Write ObjToWrite to the JSON file with name TestName.
```

<a id="sym-816849"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::LoadJSONFromTxt

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestHelper.h, строка 24 · prototype

```
TSharedPtr<FJsonObject> UE::SlateWidgetAutomationTest::FSlateTestHelper::LoadJSONFromTxt(const FString & TestName)
```

[Разбор связанной реализации](symbols-0817.md#sym-816794)

Комментарий исходника

```
Load and return the JSON object in JSON file TestName.
```

<a id="sym-816850"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::GetFullPath

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestHelper.h, строка 26 · prototype

```
FString UE::SlateWidgetAutomationTest::FSlateTestHelper::GetFullPath(FStringView TestName)
```

[Разбор связанной реализации](symbols-0817.md#sym-816795)

<a id="sym-816851"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestHelper.h, строка 29 · prototype

```
void UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson(const FGeometry & MyGeometry,TSharedPtr<FJsonObject> MyJsonObject)
```

[Разбор связанной реализации](symbols-0817.md#sym-816796)

Комментарий исходника

```
JSON conversion functions.
```

<a id="sym-816852"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestHelper.h, строка 30 · prototype

```
void UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson(const FWidgetStyle & InWidgetStyle,TSharedPtr<FJsonObject> MyJsonObject)
```

[Разбор связанной реализации](symbols-0817.md#sym-816797)

<a id="sym-816853"></a>

## UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/Public/SlateTestHelper.h, строка 31 · prototype

```
void UE::SlateWidgetAutomationTest::FSlateTestHelper::ToJson(const FSlateShapedTextElement & ShapedTextElement,TSharedPtr<FJsonObject> MyJsonObject)
```

[Разбор связанной реализации](symbols-0817.md#sym-816798)

<a id="sym-816854"></a>

## GetMask

Plugins/TextureGraph/Shaders/Expressions/Expression_Blend.usf, строка 10 · function

```
float GetMask(Texture2D MaskTexture,float2 uv,float Opacity)
```

AST · строки 10–19

```
12 Объявляет — float4 Mask = MaskTexture.Sample(SamplerStates_Linear_Clamp, uv);
16 Объявляет — float MaskingValue = saturate(Mask.r) * Opacity;
18 Возвращает MaskingValue
```

<a id="sym-816855"></a>

## OverlayBlend

Plugins/TextureGraph/Shaders/Expressions/Expression_Blend.usf, строка 217 · function

```
float3 OverlayBlend(float3 base,float3 overlay)
```

AST · строки 217–220

```
219 Возвращает lerp(2 * base * overlay, 1 - 2 * (1 - base) * (1 - overlay), 1 - step(base, 0.5))
```

<a id="sym-816856"></a>

## GetTexelSize

Plugins/TextureGraph/Shaders/Expressions/Expression_DirectionalBlur.usf, строка 13 · function

```
float2 GetTexelSize(Texture2D Tex)
```

AST · строки 13–23

```
16 Объявляет — int Width, Height;
17 Вызывает Tex.GetDimensions(Width, Height)
20 Объявляет — float2 TexelSize = 1.0 / float2(Width, Height);
22 Возвращает TexelSize
```

<a id="sym-816857"></a>

## Intensity

Plugins/TextureGraph/Shaders/Expressions/Expression_EdgeDetect.usf, строка 9 · function

```
float Intensity(float4 Color)
```

AST · строки 9–12

```
11 Возвращает sqrt((Color.x * Color.x) + (Color.y * Color.y) + (Color.z * Color.z))
```

<a id="sym-816858"></a>

## Sobel

Plugins/TextureGraph/Shaders/Expressions/Expression_EdgeDetect.usf, строка 14 · function

```
float3 Sobel(float StepX,float StepY,float2 Center)
```

AST · строки 14–40

```
17 Объявляет — float TopLeft = Intensity(SourceTexture.Sample(SamplerStates_Linear_Clamp, Center + float2(-StepX, StepY)));
18 Объявляет — float Left = Intensity(SourceTexture.Sample(SamplerStates_Linear_Clamp, Center + float2(-StepX, 0)));
19 Объявляет — float BottomLeft = Intensity(SourceTexture.Sample(SamplerStates_Linear_Clamp, Center + float2(-StepX, -StepY)));
20 Объявляет — float Top = Intensity(SourceTexture.Sample(SamplerStates_Linear_Clamp, Center + float2(0, StepY)));
21 Объявляет — float Bottom = Intensity(SourceTexture.Sample(SamplerStates_Linear_Clamp, Center + float2(0, -StepY)));
22 Объявляет — float TopRight = Intensity(SourceTexture.Sample(SamplerStates_Linear_Clamp, Center + float2(StepX, StepY)));
23 Объявляет — float Right = Intensity(SourceTexture.Sample(SamplerStates_Linear_Clamp, Center + float2(StepX, 0)));
24 Объявляет — float BottomRight = Intensity(SourceTexture.Sample(SamplerStates_Linear_Clamp, Center + float2(StepX, -StepY)));
36 Объявляет — float X = TopLeft + 2.0 * Left + BottomLeft - TopRight - 2.0 * Right - BottomRight;
37 Объявляет — float Y = -TopLeft - 2.0 * Top - TopRight + BottomLeft + 2.0 * Bottom + BottomRight;
38 Объявляет — float Color = sqrt((X * X) + (Y * Y));
39 Возвращает float3(Color, Color, Color)
```

<a id="sym-816859"></a>

## NormalDistribution

Plugins/TextureGraph/Shaders/Expressions/Expression_GaussianBlur.usf, строка 11 · function

```
float NormalDistribution(float x,float y)
```

AST · строки 11–24

```
13 Объявляет — const float sigma = 30;
15 Объявляет — float sigmaSquare = pow(sigma, 2);
17 Объявляет — const float expConstant = 2.71828;
18 Объявляет — const float PI = 3.141592653;
20 Объявляет — float exponent = (-(pow(x, 2) + pow(y, 2))) / (2 * sigmaSquare);
22 Объявляет — float gau = pow(expConstant, exponent) / (2 * PI * sigmaSquare);
23 Возвращает gau
```

<a id="sym-816860"></a>

## NormalDistribution1D

Plugins/TextureGraph/Shaders/Expressions/Expression_GaussianBlur.usf, строка 26 · function

```
float NormalDistribution1D(float x)
```

AST · строки 26–29

```
28 Возвращает exp(-0.5 * pow(3.141 * (x), 2))
```

<a id="sym-816861"></a>

## GaussianBlur

Plugins/TextureGraph/Shaders/Expressions/Expression_GaussianBlur.usf, строка 32 · function

```
float4 GaussianBlur(float2 texelUV,float2 texelPos,int radius)
```

AST · строки 32–74

```
34 Объявляет — float output = 0;
35 Объявляет — int diameter = radius * 2;
36 Объявляет — float4 pixelSum = float4(0, 0, 0, 0);
37 Объявляет — float weightSum = 0;
39 Объявляет — int width = TileInfo_TileCountX * TileInfo_TileWidth;
40 Объявляет — int height = TileInfo_TileCountY * TileInfo_TileHeight;
41 Объявляет — float widthInv = rcp(float(width));
42 Объявляет — float heightInv = rcp(float(height));
44 Объявляет — float2 centerSourceUV = texelUV;
57 Цикл — for (int px = -radius; px <= radius; px++)
59   Цикл — for (int py = -radius; py <= radius; py++)
61     Объявляет — int2 neighborTexel = int2(px + texelPos.x, py + texelPos.y);
63     Объявляет — float2 uv = centerSourceUV + float2(px * widthInv, py * heightInv);
65     Объявляет — float4 pixelValue = SourceTexture.Sample(SamplerStates_Linear_Clamp, uv);
67     Объявляет — float weight = NormalDistribution(px, py);
68     Обновляет pixelSum операцией += с pixelValue * weight
69     Обновляет weightSum операцией += с weight
73 Возвращает pixelSum / weightSum
```

<a id="sym-816862"></a>

## CalcExp

Plugins/TextureGraph/Shaders/Expressions/Expression_Gradient.usf, строка 29 · function

```
float CalcExp(float Input)
```

AST · строки 29–35

```
31 Объявляет — const float eMax = exp(1);
32 Объявляет — const float eMaxInverse = 1.0 / (eMax - 1.0);
34 Возвращает (exp(Input) - 1) * eMaxInverse
```

<a id="sym-816863"></a>

## LevelsControlInputCurve

Plugins/TextureGraph/Shaders/Expressions/Expression_Levels.usf, строка 30 · function

```
float LevelsControlInputCurve(float Value,float LowInput,float HighInput,float MidInput)
```

AST · строки 30–43

```
33 Объявляет — float ValueRanged = saturate((Value - LowInput) / (HighInput - LowInput));
36 Объявляет — float MidRanged = clamp((MidInput - LowInput) / (HighInput - LowInput), 0.001, 0.9999);
40 Объявляет — float MidExponent = log(0.5) / log(MidRanged);
42 Возвращает pow(ValueRanged, MidExponent)
```

<a id="sym-816864"></a>

## SampleMaterialIDTex

Plugins/TextureGraph/Shaders/Expressions/Expression_MaterialID.usf, строка 13 · function

```
float3 SampleMaterialIDTex(float2 UV)
```

AST · строки 13–19

```
15 Объявляет — float3 RGB = MaterialIDTexture.Sample(SamplerStates_Clamp, UV).rgb;
16 Записывает в RGB значение LinearToSrgb(RGB)
18 Возвращает RGB
```

<a id="sym-816865"></a>

## Rgb2Hsv

Plugins/TextureGraph/Shaders/Expressions/Expression_MaterialID.usf, строка 20 · function

```
float3 Rgb2Hsv(float3 RgbColor)
```

AST · строки 20–29

```
22 Объявляет — float4 K = float4(0.0, -1.0 / 3.0, 2.0 / 3.0, -1.0);
23 Объявляет — float4 P = lerp(float4(RgbColor.bg, K.wz), float4(RgbColor.gb, K.xy), step(RgbColor.b, RgbColor.g));
24 Объявляет — float4 Q = lerp(float4(P.xyw, RgbColor.r), float4(RgbColor.r, P.yzx), step(P.x, RgbColor.r));
26 Объявляет — float D = Q.x - min(Q.w, Q.y);
27 Объявляет — float E = 1.0e-10;
28 Возвращает float3(abs(Q.z + (Q.w - Q.y) / (6.0 * D + E)), D / (Q.x + E), Q.x)
```

<a id="sym-816866"></a>

## Hsv2Rgb

Plugins/TextureGraph/Shaders/Expressions/Expression_MaterialID.usf, строка 31 · function

```
float3 Hsv2Rgb(float3 HsvColor)
```

AST · строки 31–37

```
33 Записывает в HsvColor значение float3(HsvColor.x, clamp(HsvColor.yz, 0.0, 1.0))
34 Объявляет — float4 K = float4(1.0, 2.0 / 3.0, 1.0 / 3.0, 3.0);
35 Объявляет — float3 P = abs(frac(HsvColor.xxx + K.xyz) * 6.0 - K.www);
36 Возвращает HsvColor.z * lerp(K.xxx, clamp(P - K.xxx, 0.0, 1.0), HsvColor.y)
```

<a id="sym-816867"></a>

## GetBucket

Plugins/TextureGraph/Shaders/Expressions/Expression_MaterialID.usf, строка 39 · function

```
float3 GetBucket(float3 HSV,float3 Offset)
```

AST · строки 39–45

```
41 Объявляет — const float3 Div = float3(24.0, 20.0, 20.0);
42 Объявляет — const float3 Mul = float3(359.0, 99.0, 99.0);
44 Возвращает clamp(HSV * (Mul + Offset), float3(0, 0, 0), Mul) / Div
```

<a id="sym-816868"></a>

## GetBucketId

Plugins/TextureGraph/Shaders/Expressions/Expression_MaterialID.usf, строка 47 · function

```
int GetBucketId(float3 HSV,float3 Offset)
```

AST · строки 47–53

```
49 Объявляет — float3 Bucket = GetBucket(HSV, Offset);
50 Объявляет — int BucketId = int(Bucket.x) + int(Bucket.y) * 15 + int(Bucket.z) * 15 * 5;
52 Возвращает BucketId
```

<a id="sym-816869"></a>

## GetMaskAtOffset

Plugins/TextureGraph/Shaders/Expressions/Expression_MaterialID.usf, строка 55 · function

```
float GetMaskAtOffset(float3 HSV,float3 Offset)
```

AST · строки 55–60

```
57 Объявляет — int bucketId = GetBucketId(HSV, Offset);
59 Возвращает Buckets[bucketId].r
```

<a id="sym-816870"></a>

## GetMaskAtPoint

Plugins/TextureGraph/Shaders/Expressions/Expression_MaterialID.usf, строка 62 · function

```
float GetMaskAtPoint(float2 UV,float Off)
```

AST · строки 62–82

```
65 Объявляет — float3 RGB = SampleMaterialIDTex(UV);
67 Объявляет — float3 HSV = Rgb2Hsv(RGB);
72 Объявляет — float Mask = GetMaskAtOffset(HSV, float3(0, 0, 0)) + GetMaskAtOffset(HSV, float3(1, 0, 0)) + GetMaskAtOffset(HSV, float3(-1, 0, 0)) + GetMaskAtOffset(HSV, float3(1, Off, Off)) + GetMaskAtOffset(HSV, float3(-1, -Off, -Off)) + GetMaskAtOffset(HSV, float3(0, Off, Off)) + GetMaskAtOffset(HSV, float3(0, -Off, -Off));
81 Возвращает min(Mask, 1)
```

<a id="sym-816871"></a>

## MatchAtPoint

Plugins/TextureGraph/Shaders/Expressions/Expression_MaterialID.usf, строка 84 · function

```
float MatchAtPoint(float2 UV,out float3 RGB)
```

AST · строки 84–141

```
88 Записывает в RGB значение SampleMaterialIDTex(UV)
91 Цикл — for (int i = 0; i < min(128, ActiveColorsCount); i++)
100   Объявляет — float3 ActiveColor = ActiveColors[i].rgb;
103   Объявляет — float3 CurrentColourHSV = Rgb2Hsv(RGB);
104   Объявляет — float3 UniqueColorHSV = Rgb2Hsv(ActiveColor);
105   Объявляет — float3 CurrentBucketHSV = floor(GetBucket(CurrentColourHSV, 0));
106   Объявляет — float3 UniqueBucketHSV = floor(GetBucket(UniqueColorHSV, 0));
108   Если (CurrentBucketHSV.x == UniqueBucketHSV.x && abs(CurrentColourHSV.y - UniqueColorHSV.y) < 0.05 && abs(CurrentColourHSV.z - UniqueColorHSV.z) < 0.05)
112     Возвращает 1
116   Если (CurrentColourHSV.z > 0.89 && CurrentColourHSV.y < 0.10)
118     Если (UniqueColorHSV.z > 0.89 && UniqueColorHSV.y < 0.10)
121       Возвращает 1
126   Если (CurrentColourHSV.z < 0.05)
128     Если (UniqueColorHSV.z < 0.05)
131       Возвращает 1
139 Возвращает GetMaskAtPoint(UV, 1)
```

<a id="sym-816872"></a>

## MaskBox

Plugins/TextureGraph/Shaders/Expressions/Expression_Transform.usf, строка 45 · function

```
float MaskBox(in float2 uv,in float2 minValue,in float2 maxValue)
```

AST · строки 45–49

```
47 Объявляет — float2 masked = step(minValue, uv) * step(uv, maxValue);
48 Возвращает min(masked.x, masked.y)
```

<a id="sym-816873"></a>

## MaskBox

Plugins/TextureGraph/Shaders/Expressions/Expression_Transform.usf, строка 50 · function

```
float MaskBox(in float2 uv,in float minValue,in float maxValue)
```

AST · строки 50–53

```
52 Возвращает MaskBox(uv, float2(minValue, minValue), float2(maxValue, maxValue))
```

<a id="sym-816874"></a>

## SineWave

Plugins/TextureGraph/Shaders/Expressions/Expression_Warp.usf, строка 16 · function

```
float2 SineWave(float2 p,float tx,float ty)
```

AST · строки 16–24

```
21 Объявляет — float x = sin(25.0 * p.y + 30.0 * p.x + 6.28 * tx) * 0.05;
22 Объявляет — float y = sin(25.0 * p.y + 30.0 * p.x + 6.28 * ty) * 0.05;
23 Возвращает float2(p.x + x, p.y + y)
```

<a id="sym-816875"></a>

## Declare_Tiles_And_FetchTiled

Plugins/TextureGraph/Shaders/Layer/AdjustFrequency.usf, строка 13 · prototype

```
Declare_Tiles_And_FetchTiled(BlurredTex)
```

[Одноимённые определения макроса](macros.md#macro-490)

<a id="sym-816876"></a>

## Declare_Tiles_And_FetchTiled

Plugins/TextureGraph/Shaders/Layer/AdjustFrequencyNormals.usf, строка 13 · prototype

```
Declare_Tiles_And_FetchTiled(BlurredTex)
```

[Одноимённые определения макроса](macros.md#macro-490)

<a id="sym-816877"></a>

## PartialDerivatesBlend

Plugins/TextureGraph/Shaders/Layer/AdjustFrequencyNormals.usf, строка 19 · function

```
float3 PartialDerivatesBlend(float3 n1,float3 n2)
```

AST · строки 19–22

```
21 Возвращает normalize(float3(n1.xy * n2.z + n2.xy * n1.z, n1.z * n2.z))
```

<a id="sym-816878"></a>

## BlendNormals

Plugins/TextureGraph/Shaders/Layer/AdjustFrequencyNormals.usf, строка 24 · function

```
float3 BlendNormals(float3 n1,float3 n2)
```

Возвращает результат PartialDerivatesBlend с аргументами n1, n2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает PartialDerivatesBlend(n1, n2)
```

<a id="sym-816879"></a>

## ReconstructNormalZ

Plugins/TextureGraph/Shaders/Layer/AdjustFrequencyNormals.usf, строка 29 · function

```
float3 ReconstructNormalZ(float2 rg)
```

AST · строки 29–33

```
31 Объявляет — float b = sqrt(1 - dot(rg, rg));
32 Возвращает float3(rg, b)
```

<a id="sym-816880"></a>

## ReconstructNormalZ

Plugins/TextureGraph/Shaders/Layer/AdjustFrequencyNormals.usf, строка 35 · function

```
float3 ReconstructNormalZ(float3 rgb)
```

Возвращает результат ReconstructNormalZ с аргументами rgb.xy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает ReconstructNormalZ(rgb.xy)
```

<a id="sym-816881"></a>

## ConformNormals

Plugins/TextureGraph/Shaders/Layer/AdjustFrequencyNormals.usf, строка 41 · function

```
float3 ConformNormals(float3 inputNormals)
```

AST · строки 41–47

```
45 Объявляет — float2 clampedNormalized = normalize(saturate(inputNormals) * 2 - 1).xy;
46 Возвращает ReconstructNormalZ(clampedNormalized)
```

<a id="sym-816882"></a>

## ConformBlurry

Plugins/TextureGraph/Shaders/Layer/AdjustFrequencyNormals.usf, строка 49 · function

```
float3 ConformBlurry(float3 A)
```

AST · строки 49–56

```
51 Ветка препроцессора — #if RENORMALIZE
52   Возвращает ConformNormals(A)
53   Ветка препроцессора — #else
54     Возвращает A * 2 - 1
```

<a id="sym-816883"></a>

## ConformCrisp

Plugins/TextureGraph/Shaders/Layer/AdjustFrequencyNormals.usf, строка 58 · function

```
float3 ConformCrisp(float3 A)
```

AST · строки 58–65

```
60 Ветка препроцессора — #if RENORMALIZE
61   Возвращает ConformNormals(A)
62   Ветка препроцессора — #else
63     Возвращает A * 2 - 1
```

<a id="sym-816884"></a>

## AdjustDisplacement

Plugins/TextureGraph/Shaders/Layer/AdjustUVCommon.ush, строка 37 · function

```
float4 AdjustDisplacement(float4 FinalDisplacement,float HeightMidPoint,float HeightMultiplier,float IsGreyscale)
```

AST · строки 37–50

```
40 Объявляет — float displacement = (((FinalDisplacement.r - HeightMidPoint) * HeightMultiplier) + HeightMidPoint);
43 Записывает в FinalDisplacement значение float4(displacement, lerp(displacement, FinalDisplacement.g, IsGreyscale), lerp(displacement, FinalDisplacement.b, IsGreyscale), lerp(1, FinalDisplacement.a, IsGreyscale) )
49 Возвращает FinalDisplacement
```

<a id="sym-816885"></a>

## AdjustGeneric

Plugins/TextureGraph/Shaders/Layer/AdjustUVCommon.ush, строка 52 · function

```
float3 AdjustGeneric(float4 blob,float2 uv,float ClampMaskX,float ClampMaskY,float scaleX,float scaleY)
```

AST · строки 52–57

```
54 Объявляет — float2 uvFrac = frac(uv);
55 Объявляет — float3 emissive = ((lerp(1.0, (1.0 - saturate(distance(uvFrac.r, scaleX))), ClampMaskX) * lerp(1.0, (1.0 - saturate(distance(uvFrac.g, scaleY))), ClampMaskY)) * blob.rgb);
56 Возвращает emissive
```

<a id="sym-816886"></a>

## LowFrequencyBlend

Plugins/TextureGraph/Shaders/Layer/Layer_Displacement.usf, строка 19 · function

```
float LowFrequencyBlend(float mask,float map1,float map2,float radius,float flip)
```

AST · строки 19–37

```
23 Объявляет — float radius2 = radius / 2;
24 Объявляет — float dist = distance(mask, (1.00 - mask));
25 Объявляет — float softStripe = 1 - dist * dist;
26 Объявляет — float halfMix = (map1+map2) / 2 + radius2 * flip;
27 Объявляет — float bowl = lerp(map1, map2, mask);
28 Объявляет — float lerpedMap1 = lerp(map1, halfMix, mask);
29 Объявляет — float lerpedMap2 = lerp(map2, halfMix, 1 - mask);
30 Объявляет — float blend1 = lerp(lerpedMap1, lerpedMap2, mask);
31 Объявляет — float blend2 = lerp(blend1, bowl, softStripe * radius2);
33 Возвращает blend2
```

<a id="sym-816887"></a>

## heightBlend

Plugins/TextureGraph/Shaders/Layer/Layer_Displacement.usf, строка 39 · function

```
float4 heightBlend(float4 input1,float4 height1,float4 input2,float4 height2)
```

AST · строки 39–45

```
41 Объявляет — float4 topPoint = max(height1,height2) - 0.05;
42 Объявляет — float4 level1 = max(height1 - topPoint,0);
43 Объявляет — float4 level2 = max(height2 - topPoint,0);
44 Возвращает ((input1 * level1) + (input2 * level2))/ (level1 + level2)
```

<a id="sym-816888"></a>

## heightlerp

Plugins/TextureGraph/Shaders/Layer/Layer_Displacement.usf, строка 47 · function

```
float4 heightlerp(float4 input1,float4 height1,float4 input2,float4 height2,float t)
```

AST · строки 47–51

```
49 Записывает в t значение clamp(t, 0, 1)
50 Возвращает heightBlend(input1, height1 * (1 - t), input2, height2 * t)
```

<a id="sym-816889"></a>

## MakeSoftMask

Plugins/TextureGraph/Shaders/Layer/Layer_Displacement.usf, строка 53 · function

```
float MakeSoftMask(float newHeight,float oldHeight,float radius)
```

AST · строки 53–64

```
55 Объявляет — float mask = saturate(((newHeight - (oldHeight - radius)) / ((oldHeight + radius) - (oldHeight - radius))));
57 Если (FromAbove>1)
63 Возвращает mask
```

<a id="sym-816890"></a>

## PartialDerivatesBlend

Plugins/TextureGraph/Shaders/Layer/Layer_Normal.usf, строка 19 · function

```
float3 PartialDerivatesBlend(float3 n1,float3 n2)
```

AST · строки 19–22

```
21 Возвращает normalize(float3(n1.xy * n2.z + n2.xy * n1.z, n1.z * n2.z))
```

<a id="sym-816891"></a>

## PartialDerivatesTransition

Plugins/TextureGraph/Shaders/Layer/Layer_Normal.usf, строка 24 · function

```
float3 PartialDerivatesTransition(float3 a,float3 b,float t)
```

AST · строки 24–29

```
26 Объявляет — float3 n1 = a * float3(1 - t, 1 - t, 1);
27 Объявляет — float3 n2 = b * float3(t, t, 1);
28 Возвращает normalize(float3(n1.xy * n2.z + n2.xy * n1.z, n1.z * n2.z))
```

<a id="sym-816892"></a>

## ReconstructNormalZ

Plugins/TextureGraph/Shaders/Layer/Layer_Normal.usf, строка 31 · function

```
float3 ReconstructNormalZ(float2 rg)
```

AST · строки 31–35

```
33 Объявляет — float b = sqrt(1 - dot(rg, rg));
34 Возвращает float3(rg, b)
```

<a id="sym-816893"></a>

## ReconstructNormalZ

Plugins/TextureGraph/Shaders/Layer/Layer_Normal.usf, строка 37 · function

```
float3 ReconstructNormalZ(float3 rgb)
```

Возвращает результат ReconstructNormalZ с аргументами rgb.xy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает ReconstructNormalZ(rgb.xy)
```

<a id="sym-816894"></a>

## ConformNormals

Plugins/TextureGraph/Shaders/Layer/Layer_Normal.usf, строка 43 · function

```
float3 ConformNormals(float3 inputNormals)
```

AST · строки 43–49

```
47 Объявляет — float2 clampedNormalized = normalize(saturate(inputNormals) * 2 - 1).xy;
48 Возвращает ReconstructNormalZ(clampedNormalized)
```

<a id="sym-816895"></a>

## FillBlackPixels01Range

Plugins/TextureGraph/Shaders/Layer/Layer_Normal.usf, строка 52 · function

```
float3 FillBlackPixels01Range(float3 nm)
```

AST · строки 52–59

```
54 Объявляет — const float3 flat = float3(.5, .5, 1);
55 Записывает в nm значение saturate(nm)
56 Объявляет — float2 c = ceil(nm.rg);
57 Объявляет — float mask = max(c.x, c.y);
58 Возвращает lerp(flat, nm, mask)
```

<a id="sym-816896"></a>

## MakeSoftMask

Plugins/TextureGraph/Shaders/Mask/LayerMask.usf, строка 32 · function

```
float MakeSoftMask(float newHeight,float oldHeight,float radius)
```

AST · строки 32–41

```
34 Объявляет — float mask = saturate(((newHeight - (oldHeight - radius)) / ((oldHeight + radius) - (oldHeight - radius))));
36 Ветка препроцессора — #if FROMABOVE
37   Записывает в mask значение 1 - mask
40 Возвращает mask
```

<a id="sym-816897"></a>

## MakeDetailMask

Plugins/TextureGraph/Shaders/Mask/LayerMask.usf, строка 43 · function

```
float MakeDetailMask(float softMask,float layerAO,float oldAO,float detailAmount)
```

AST · строки 43–49

```
45 Объявляет — float aoMask = saturate(((layerAO - 0.5) + (1.0 - oldAO)));
46 Объявляет — float blended = saturate((softMask > 0.5 ? (aoMask / ((1.0 - softMask) * 2.0)) : (1.0 - (((1.0 - aoMask) * 0.5) / softMask))));
47 Объявляет — float detailMask = saturate((floor(softMask) + saturate(lerp(softMask, blended, detailAmount))));
48 Возвращает detailMask
```

<a id="sym-816898"></a>

## SimpleCurve

Plugins/TextureGraph/Shaders/Mask/MaskModifier.usf, строка 54 · function

```
float SimpleCurve(float input,float curve)
```

AST · строки 54–60

```
56 Объявляет — float absCurve = abs(curve);
57 Объявляет — float stepCurve = step(0.0, curve);
58 Объявляет — float combine = ((input*(1.0 - absCurve)) + (saturate(sin(acos((1.0 - input))))*absCurve*stepCurve) + (saturate((1.0 - sin(acos(input))))*absCurve*(1.0 - stepCurve)));
59 Возвращает combine
```

<a id="sym-816899"></a>

## MakeSoftMask

Plugins/TextureGraph/Shaders/Mask/MaskUtil.usf, строка 2 · function

```
float MakeSoftMask(float newHeight,float oldHeight,float radius)
```

AST · строки 2–11

```
4 Объявляет — float mask = saturate(((newHeight - (oldHeight - radius)) / ((oldHeight + radius) - (oldHeight - radius))));
6 Ветка препроцессора — #ifdef FROMABOVE
7   Записывает в mask значение 1 - mask
10 Возвращает mask
```

<a id="sym-816900"></a>

## MakeDetailMask

Plugins/TextureGraph/Shaders/Mask/MaskUtil.usf, строка 13 · function

```
float MakeDetailMask(float softMask,float layerAO,float oldAO,float detailAmount)
```

AST · строки 13–19

```
15 Объявляет — float aoMask = saturate(((layerAO - 0.5) + (1.0 - oldAO)));
16 Объявляет — float blended = saturate((softMask > 0.5 ? (aoMask / ((1.0 - softMask) * 2.0)) : (1.0 - (((1.0 - aoMask) * 0.5) / softMask))));
17 Объявляет — float detailMask = saturate((floor(softMask) + saturate(lerp(softMask, blended, detailAmount))));
18 Возвращает detailMask
```

<a id="sym-816901"></a>

## GetAddedOffset

Plugins/TextureGraph/Shaders/Mask/PatternMask.usf, строка 53 · function

```
float2 GetAddedOffset(float2 uv,float2 tiles,float2 offsets)
```

AST · строки 53–58

```
55 Объявляет — float u = Posterize(uv.x, tiles.x) * (tiles.x - 1) * offsets.y;
56 Объявляет — float v = Posterize(uv.y, tiles.y) * (tiles.y - 1) * offsets.x;
57 Возвращает float2(v, u)
```

<a id="sym-816902"></a>

## ApplyBevel

Plugins/TextureGraph/Shaders/Mask/PatternMask.usf, строка 61 · function

```
float ApplyBevel(float value,float bevel,float curve)
```

AST · строки 61–66

```
63 Объявляет — float bevelled = saturate(Remap(value, 0, bevel, 0, 1));
64 Записывает в bevelled значение saturate(SimpleCurve(bevelled, curve))
65 Возвращает bevelled
```

<a id="sym-816903"></a>

## GetSizeJitter

Plugins/TextureGraph/Shaders/Mask/PatternMask.usf, строка 68 · function

```
float GetSizeJitter(float2 jitterUVs)
```

AST · строки 68–76

```
70 Объявляет — float sizeJitter = SFNoise(jitterUVs, JS_Seed);
71 Записывает в sizeJitter значение Remap(sizeJitter, 0, 1, JS_Amount, 0)
72 Объявляет — float jsThreshold = 1 - SFNoise(jitterUVs, JS_Seed + 0.1);
73 Объявляет — float sizeJitterThreshold = step(jsThreshold, JS_Threshold);
74 Записывает в sizeJitter значение 1 - (sizeJitter * sizeJitterThreshold)
75 Возвращает sizeJitter
```

<a id="sym-816904"></a>

## GetBrightnessJitter

Plugins/TextureGraph/Shaders/Mask/PatternMask.usf, строка 78 · function

```
float GetBrightnessJitter(float2 jitterUVs)
```

AST · строки 78–85

```
80 Объявляет — float jbValue = 1 - SFNoise(jitterUVs, JB_Seed);
81 Объявляет — float jbThreshold = 1 - SFNoise(jitterUVs, JB_Seed + JB_Seed + 10);
82 Записывает в jbThreshold значение step(jbThreshold, JB_Threshold)
83 Записывает в jbValue значение Remap(jbValue, 0, 1, 0, JB_Amount) * jbThreshold
84 Возвращает jbValue
```

<a id="sym-816905"></a>

## GetAngleTiltJitter

Plugins/TextureGraph/Shaders/Mask/PatternMask.usf, строка 87 · function

```
float GetAngleTiltJitter(float2 jitterUVs,float2 pattern_cell_uv)
```

AST · строки 87–105

```
89 Объявляет — float jaVariance = SFNoise(jitterUVs, JA_Seed + 0.2);
90 Записывает в jaVariance значение (lerp(JA_Amount.x, JA_Amount.y, jaVariance) - 0.5f) * 2 * PI
93 Объявляет — float angle = atan2(pattern_cell_uv.x, pattern_cell_uv.y) + jaVariance;
94 Объявляет — float distance = length(pattern_cell_uv) / (abs(cos(jaVariance)) + abs(sin(jaVariance)));
95 Объявляет — float2 angledUV = float2(cos(angle) * distance, sin(angle) * distance);
96 Записывает в angledUV значение (angledUV + 1.0) / 2.0
99 Объявляет — float jtValue = SFNoise(jitterUVs, JA_Seed);
100 Объявляет — float jtThreshold = 1 - SFNoise(jitterUVs, JA_Seed + 0.1);
101 Записывает в jtThreshold значение step(jtThreshold, JT_Threshold)
102 Записывает в jtValue значение Remap(jtValue, 0, 1, JT_Amount.x, JT_Amount.y) * jtThreshold * angledUV.x
104 Возвращает jtValue
```

<a id="sym-816906"></a>

## StretchCompensation

Plugins/TextureGraph/Shaders/Mask/PatternMask.usf, строка 106 · function

```
float2 StretchCompensation(float tx,float ty,float sx,float sy,float2 spacingApplied)
```

AST · строки 106–119

```
108 Объявляет — float xR = tx / (1.0 - (tx * sx));
109 Объявляет — float yR = ty / (1.0 - (ty * sy));
111 Объявляет — float x = xR / yR;
112 Объявляет — float y = yR / xR;
114 Объявляет — float2 xy = max(1 - float2(x, y), 0);
116 Записывает в xy значение saturate(Remap(spacingApplied, xy, 1, 0, 1))
118 Возвращает xy
```

<a id="sym-816907"></a>

## VSH_MeshUV

Plugins/TextureGraph/Shaders/Mesh/MeshVertexShader.ush, строка 27 · function

```
CoreMeshOutput VSH_MeshUV(CoreMeshInput v)
```

AST · строки 27–38

```
29 Объявляет — CoreMeshOutput o;
30 Записывает в o.uv значение float2(v.uv.x, 1 - v.uv.y)
32 Записывает в o.pos значение float4(((o.uv * 2.0 + -1.0) * float2(1.0, 1.0)), 0.0, v.pos.w)
33 Записывает в o.normal значение v.normal
34 Записывает в o.tangent значение v.tangent
35 Записывает в o.color значение v.color
37 Возвращает o
```

<a id="sym-816908"></a>

## DilateFunction

Plugins/TextureGraph/Shaders/Mesh/Mesh_Dilate.usf, строка 13 · function

```
float4 DilateFunction(Texture2D sourceTex,float2 uv,float maxSteps)
```

AST · строки 13–62

```
15 Объявляет — float2 texelSize = float2(InvSourceWidth, InvSourceHeight);
16 Объявляет — float minDist = 10000000;
17 Объявляет — float2 offsets[8] = { float2(-1, 0), float2(1, 0), float2(0, 1), float2(0, -1), float2(-1, 1), float2(1, 1), float2(1, -1), float2(-1, -1) };
19 Объявляет — float4 sample = sourceTex.SampleLevel(SamplerStates_NoBorder, uv, 0);
20 Объявляет — float4 curminsample = sample;
22 Если (sample.r == -2)
24   Объявляет — int i = 0;
25   Цикл с условием — while (i < maxSteps)
27     Операция — i++
28     Объявляет — int j = 0;
29     Цикл с условием — while (j < 8)
31       Объявляет — float2 curUV = uv + offsets[j] * texelSize * i;
32       Объявляет — float4 offsetsample = sourceTex.SampleLevel(SamplerStates_NoBorder, curUV, 0);
34       Если (offsetsample.r >= -1)
36         Объявляет — float curdist = length(uv - curUV);
38         Если (curdist < minDist)
40           Записывает в minDist значение curdist
41           Объявляет — float2 projectUV = curUV + offsets[j] * texelSize * i;
42           Объявляет — float4 direction = sourceTex.SampleLevel(SamplerStates_NoBorder, projectUV, 0);
44           Если (direction.r >= -1)
46             Объявляет — float4 delta = offsetsample - direction;
47             Записывает в curminsample значение offsetsample + delta
50           Иначе
52             Записывает в curminsample значение offsetsample
56       Операция — j++
61 Возвращает curminsample
```

<a id="sym-816909"></a>

## VSH_MeshTexture

Plugins/TextureGraph/Shaders/Mesh/Mesh_TextureVSH.usf, строка 6 · function

```
CoreMeshOutput VSH_MeshTexture(CoreMeshInput input)
```

AST · строки 6–10

```
8 Объявляет — CoreMeshOutput output = VSH_MeshUV(input);
9 Возвращает output
```

<a id="sym-816910"></a>

## VSH_MeshTexture_WorldPos

Plugins/TextureGraph/Shaders/Mesh/Mesh_TextureVSH.usf, строка 17 · function

```
CoreMeshOutput VSH_MeshTexture_WorldPos(CoreMeshInput input)
```

AST · строки 17–26

```
19 Объявляет — CoreMeshOutput output = VSH_MeshUV(input);
24 Записывает в output.color значение float4((input.pos.xyz - BoundsMin.xyz) * InvBoundsDiameter.xyz, 1.0)
25 Возвращает output
```

<a id="sym-816911"></a>

## Make4DNoiseCoord

Plugins/TextureGraph/Shaders/Noise/Noise_Common.ush, строка 9 · function

```
float4 Make4DNoiseCoord(float2 uv)
```

AST · строки 9–17

```
11 Возвращает float4( cos(uv.x * TWO_PI) * TWO_PI_INV, cos(uv.y * TWO_PI) * TWO_PI_INV, sin(uv.x * TWO_PI) * TWO_PI_INV, sin(uv.y * TWO_PI) * TWO_PI_INV )
```

<a id="sym-816912"></a>

## permF

Plugins/TextureGraph/Shaders/Noise/Noise_Perlin.ush, строка 20 · function

```
uint permF(uint x)
```

AST · строки 20–26

```
22 Объявляет — int index = x & 255;
23 Объявляет — int base4 = index / 4;
24 Объявляет — int mod4 = index % 4;
25 Возвращает (PermutationTable[base4] >> (mod4 * 8)) & 0xFF
```

<a id="sym-816913"></a>

## grad4

Plugins/TextureGraph/Shaders/Noise/Noise_Perlin.ush, строка 28 · function

```
float grad4(int hash,float x,float y,float z,float t)
```

AST · строки 28–34

```
29 Объявляет — int h = hash & 31;
30 Объявляет — float u = h < 24 ? x : y;
31 Объявляет — float v = h < 16 ? y : z;
32 Объявляет — float w = h < 8 ? z : t;
33 Возвращает ((h & 1) ? -u : u) + ((h & 2) ? -v : v) + ((h & 4) ? -w : w)
```

<a id="sym-816914"></a>

## Perlin4D

Plugins/TextureGraph/Shaders/Noise/Noise_Perlin.ush, строка 36 · function

```
float Perlin4D(float4 coord)
```

AST · строки 36–119

```
38 Объявляет — float x = coord.x;
39 Объявляет — float y = coord.y;
40 Объявляет — float z = coord.z;
41 Объявляет — float w = coord.w;
43 Объявляет — int ix0, iy0, iz0, iw0, ix1, iy1, iz1, iw1;
44 Объявляет — float fx0, fy0, fz0, fw0, fx1, fy1, fz1, fw1;
45 Объявляет — float s, t, r, q;
46 Объявляет — float nxyz0, nxyz1, nxy0, nxy1, nx0, nx1, n0, n1;
48 Записывает в ix0 значение FASTFLOOR(x)
49 Записывает в iy0 значение FASTFLOOR(y)
50 Записывает в iz0 значение FASTFLOOR(z)
51 Записывает в iw0 значение FASTFLOOR(w)
52 Записывает в fx0 значение x - ix0
53 Записывает в fy0 значение y - iy0
54 Записывает в fz0 значение z - iz0
55 Записывает в fw0 значение w - iw0
56 Записывает в fx1 значение fx0 - 1.0f
57 Записывает в fy1 значение fy0 - 1.0f
58 Записывает в fz1 значение fz0 - 1.0f
59 Записывает в fw1 значение fw0 - 1.0f
60 Записывает в ix1 значение (ix0 + 1) & 0xff
61 Записывает в iy1 значение (iy0 + 1) & 0xff
62 Записывает в iz1 значение (iz0 + 1) & 0xff
63 Записывает в iw1 значение (iw0 + 1) & 0xff
64 Записывает в ix0 значение ix0 & 0xff
65 Записывает в iy0 значение iy0 & 0xff
66 Записывает в iz0 значение iz0 & 0xff
67 Записывает в iw0 значение iw0 & 0xff
69 Записывает в q значение FADE(fw0)
70 Записывает в r значение FADE(fz0)
71 Записывает в t значение FADE(fy0)
72 Записывает в s значение FADE(fx0)
74 Записывает в nxyz0 значение grad4(permF(ix0 + permF(iy0 + permF(iz0 + permF(iw0)))), fx0, fy0, fz0, fw0)
75 Записывает в nxyz1 значение grad4(permF(ix0 + permF(iy0 + permF(iz0 + permF(iw1)))), fx0, fy0, fz0, fw1)
76 Записывает в nxy0 значение LERP(q, nxyz0, nxyz1)
78 Записывает в nxyz0 значение grad4(permF(ix0 + permF(iy0 + permF(iz1 + permF(iw0)))), fx0, fy0, fz1, fw0)
79 Записывает в nxyz1 значение grad4(permF(ix0 + permF(iy0 + permF(iz1 + permF(iw1)))), fx0, fy0, fz1, fw1)
80 Записывает в nxy1 значение LERP(q, nxyz0, nxyz1)
82 Записывает в nx0 значение LERP(r, nxy0, nxy1)
84 Записывает в nxyz0 значение grad4(permF(ix0 + permF(iy1 + permF(iz0 + permF(iw0)))), fx0, fy1, fz0, fw0)
85 Записывает в nxyz1 значение grad4(permF(ix0 + permF(iy1 + permF(iz0 + permF(iw1)))), fx0, fy1, fz0, fw1)
86 Записывает в nxy0 значение LERP(q, nxyz0, nxyz1)
88 Записывает в nxyz0 значение grad4(permF(ix0 + permF(iy1 + permF(iz1 + permF(iw0)))), fx0, fy1, fz1, fw0)
89 Записывает в nxyz1 значение grad4(permF(ix0 + permF(iy1 + permF(iz1 + permF(iw1)))), fx0, fy1, fz1, fw1)
90 Записывает в nxy1 значение LERP(q, nxyz0, nxyz1)
92 Записывает в nx1 значение LERP(r, nxy0, nxy1)
94 Записывает в n0 значение LERP(t, nx0, nx1)
96 Записывает в nxyz0 значение grad4(permF(ix1 + permF(iy0 + permF(iz0 + permF(iw0)))), fx1, fy0, fz0, fw0)
97 Записывает в nxyz1 значение grad4(permF(ix1 + permF(iy0 + permF(iz0 + permF(iw1)))), fx1, fy0, fz0, fw1)
98 Записывает в nxy0 значение LERP(q, nxyz0, nxyz1)
100 Записывает в nxyz0 значение grad4(permF(ix1 + permF(iy0 + permF(iz1 + permF(iw0)))), fx1, fy0, fz1, fw0)
101 Записывает в nxyz1 значение grad4(permF(ix1 + permF(iy0 + permF(iz1 + permF(iw1)))), fx1, fy0, fz1, fw1)
102 Записывает в nxy1 значение LERP(q, nxyz0, nxyz1)
104 Записывает в nx0 значение LERP(r, nxy0, nxy1)
106 Записывает в nxyz0 значение grad4(permF(ix1 + permF(iy1 + permF(iz0 + permF(iw0)))), fx1, fy1, fz0, fw0)
107 Записывает в nxyz1 значение grad4(permF(ix1 + permF(iy1 + permF(iz0 + permF(iw1)))), fx1, fy1, fz0, fw1)
108 Записывает в nxy0 значение LERP(q, nxyz0, nxyz1)
110 Записывает в nxyz0 значение grad4(permF(ix1 + permF(iy1 + permF(iz1 + permF(iw0)))), fx1, fy1, fz1, fw0)
111 Записывает в nxyz1 значение grad4(permF(ix1 + permF(iy1 + permF(iz1 + permF(iw1)))), fx1, fy1, fz1, fw1)
112 Записывает в nxy1 значение LERP(q, nxyz0, nxyz1)
114 Записывает в nx1 значение LERP(r, nxy0, nxy1)
116 Записывает в n1 значение LERP(t, nx0, nx1)
118 Возвращает (LERP(s, n0, n1))
```

<a id="sym-816915"></a>

## FBM_Perlin4D

Plugins/TextureGraph/Shaders/Noise/Noise_Perlin.ush, строка 122 · function

```
float FBM_Perlin4D(float2 uv,FBMDesc fbm)
```

AST · строки 122–144

```
124 Объявляет — float4 pos = Make4DNoiseCoord(uv);
126 Объявляет — int octaves = fbm.Octaves;
127 Объявляет — float frequency = fbm.Frequency * 2;
128 Объявляет — float amplitude = fbm.Amplitude / 2;
130 Объявляет — float noise = 0.0;
131 Цикл — for (int i = 0; i < octaves; ++i)
133   Объявляет — float4 coordOffset = fbm.Seed + i;
134   Объявляет — float4 coord = coordOffset + pos * frequency;
137   Обновляет noise операцией += с Perlin4D(coord) * amplitude
139   Обновляет frequency операцией *= с fbm.Lacunarity
140   Обновляет amplitude операцией *= с fbm.Persistance
143 Возвращает noise
```

<a id="sym-816916"></a>

## permF

Plugins/TextureGraph/Shaders/Noise/Noise_Simplex.ush, строка 53 · function

```
uint permF(uint x)
```

AST · строки 53–59

```
55 Объявляет — int index = x & 255;
56 Объявляет — int base4 = index / 4;
57 Объявляет — int mod4 = index % 4;
58 Возвращает (PermutationTable[base4] >> (mod4 * 8)) & 0xFF
```

<a id="sym-816917"></a>

## dot

Plugins/TextureGraph/Shaders/Noise/Noise_Simplex.ush, строка 62 · function

```
float dot(int g[4],float x,float y,float z,float w)
```

AST · строки 62–65

```
64 Возвращает g[0] * x + g[1] * y + g[2] * z + g[3] * w
```

<a id="sym-816918"></a>

## dotF

Plugins/TextureGraph/Shaders/Noise/Noise_Simplex.ush, строка 67 · function

```
float dotF(float4 g,float x,float y,float z,float w)
```

AST · строки 67–70

```
69 Возвращает g.x * x + g.y * y + g.z * z + g.w * w
```

<a id="sym-816919"></a>

## grad4F

Plugins/TextureGraph/Shaders/Noise/Noise_Simplex.ush, строка 108 · function

```
float4 grad4F(int index)
```

Возвращает результат индексирования grad4F2 значением index. Проверка допустимости индекса внутри оператора [] зависит от типа grad4F2.

AST · строки 108–111

```
110 Возвращает grad4F2[index]
```

<a id="sym-816920"></a>

## Simplex4D

Plugins/TextureGraph/Shaders/Noise/Noise_Simplex.ush, строка 117 · function

```
float Simplex4D(float4 coord)
```

AST · строки 117–282

```
119 Объявляет — float x = coord.x;
120 Объявляет — float y = coord.y;
121 Объявляет — float z = coord.z;
122 Объявляет — float w = coord.w;
125 Объявляет — float F4 = (sqrt(5.0f) - 1.0f) / 4.0f;
126 Объявляет — float G4 = (5.0f - sqrt(5.0f)) / 20.0f;
127 Объявляет — float n0, n1, n2, n3, n4;
129 Объявляет — float s = (x + y + z + w) * F4;
130 Объявляет — int i = floor(x + s);
131 Объявляет — int j = floor(y + s);
132 Объявляет — int k = floor(z + s);
133 Объявляет — int l = floor(w + s);
134 Объявляет — float t = (i + j + k + l) * G4;
135 Объявляет — float X0 = i - t;
136 Объявляет — float Y0 = j - t;
137 Объявляет — float Z0 = k - t;
138 Объявляет — float W0 = l - t;
139 Объявляет — float x0 = x - X0;
140 Объявляет — float y0 = y - Y0;
141 Объявляет — float z0 = z - Z0;
142 Объявляет — float w0 = w - W0;
148 Объявляет — int rankx = 0;
149 Объявляет — int ranky = 0;
150 Объявляет — int rankz = 0;
151 Объявляет — int rankw = 0;
152 Если (x0 > y0)
153   Операция — rankx++
154 Иначе
155   Операция — ranky++
156 Если (x0 > z0)
157   Операция — rankx++
158 Иначе
159   Операция — rankz++
160 Если (x0 > w0)
161   Операция — rankx++
162 Иначе
163   Операция — rankw++
164 Если (y0 > z0)
165   Операция — ranky++
166 Иначе
167   Операция — rankz++
168 Если (y0 > w0)
169   Операция — ranky++
170 Иначе
171   Операция — rankw++
172 Если (z0 > w0)
173   Операция — rankz++
174 Иначе
175   Операция — rankw++
176 Объявляет — int i1, j1, k1, l1;
177 Объявляет — int i2, j2, k2, l2;
178 Объявляет — int i3, j3, k3, l3;
182 Записывает в i1 значение rankx >= 3 ? 1 : 0
183 Записывает в j1 значение ranky >= 3 ? 1 : 0
184 Записывает в k1 значение rankz >= 3 ? 1 : 0
185 Записывает в l1 значение rankw >= 3 ? 1 : 0
187 Записывает в i2 значение rankx >= 2 ? 1 : 0
188 Записывает в j2 значение ranky >= 2 ? 1 : 0
189 Записывает в k2 значение rankz >= 2 ? 1 : 0
190 Записывает в l2 значение rankw >= 2 ? 1 : 0
192 Записывает в i3 значение rankx >= 1 ? 1 : 0
193 Записывает в j3 значение ranky >= 1 ? 1 : 0
194 Записывает в k3 значение rankz >= 1 ? 1 : 0
195 Записывает в l3 значение rankw >= 1 ? 1 : 0
197 Объявляет — float x1 = x0 - i1 + G4;
198 Объявляет — float y1 = y0 - j1 + G4;
199 Объявляет — float z1 = z0 - k1 + G4;
200 Объявляет — float w1 = w0 - l1 + G4;
201 Объявляет — float x2 = x0 - i2 + 2.0 * G4;
202 Объявляет — float y2 = y0 - j2 + 2.0 * G4;
203 Объявляет — float z2 = z0 - k2 + 2.0 * G4;
204 Объявляет — float w2 = w0 - l2 + 2.0 * G4;
205 Объявляет — float x3 = x0 - i3 + 3.0 * G4;
206 Объявляет — float y3 = y0 - j3 + 3.0 * G4;
207 Объявляет — float z3 = z0 - k3 + 3.0 * G4;
208 Объявляет — float w3 = w0 - l3 + 3.0 * G4;
209 Объявляет — float x4 = x0 - 1.0 + 4.0 * G4;
210 Объявляет — float y4 = y0 - 1.0 + 4.0 * G4;
211 Объявляет — float z4 = z0 - 1.0 + 4.0 * G4;
212 Объявляет — float w4 = w0 - 1.0 + 4.0 * G4;
214 Объявляет — int ii = i & 255;
215 Объявляет — int jj = j & 255;
216 Объявляет — int kk = k & 255;
217 Объявляет — int ll = l & 255;
227 Объявляет — int gi0 = permF(ii + permF(jj + permF(kk + permF(ll)))) % 32;
228 Объявляет — int gi1 = permF(ii + i1 + permF(jj + j1 + permF(kk + k1 + permF(ll + l1)))) % 32;
229 Объявляет — int gi2 = permF(ii + i2 + permF(jj + j2 + permF(kk + k2 + permF(ll + l2)))) % 32;
230 Объявляет — int gi3 = permF(ii + i3 + permF(jj + j3 + permF(kk + k3 + permF(ll + l3)))) % 32;
231 Объявляет — int gi4 = permF(ii + 1 + permF(jj + 1 + permF(kk + 1 + permF(ll + 1)))) % 32;
233 Объявляет — float t0 = 0.5 - x0 * x0 - y0 * y0 - z0 * z0 - w0 * w0;
234 Если (t0 < 0)
235   Записывает в n0 значение 0.0
236 Иначе
238   Обновляет t0 операцией *= с t0
239   Записывает в n0 значение t0 * t0 * dotF(grad4F(gi0), x0, y0, z0, w0)
242 Объявляет — float t1 = 0.5 - x1 * x1 - y1 * y1 - z1 * z1 - w1 * w1;
243 Если (t1 < 0)
244   Записывает в n1 значение 0.0
245 Иначе
247   Обновляет t1 операцией *= с t1
248   Записывает в n1 значение t1 * t1 * dotF(grad4F(gi1), x1, y1, z1, w1)
251 Объявляет — float t2 = 0.5 - x2 * x2 - y2 * y2 - z2 * z2 - w2 * w2;
252 Если (t2 < 0)
253   Записывает в n2 значение 0.0
254 Иначе
256   Обновляет t2 операцией *= с t2
257   Записывает в n2 значение t2 * t2 * dotF(grad4F(gi2), x2, y2, z2, w2)
260 Объявляет — float t3 = 0.5 - x3 * x3 - y3 * y3 - z3 * z3 - w3 * w3;
261 Если (t3 < 0)
262   Записывает в n3 значение 0.0
263 Иначе
265   Обновляет t3 операцией *= с t3
266   Записывает в n3 значение t3 * t3 * dotF(grad4F(gi3), x3, y3, z3, w3)
269 Объявляет — float t4 = 0.5 - x4 * x4 - y4 * y4 - z4 * z4 - w4 * w4;
270 Если (t4 < 0)
271   Записывает в n4 значение 0.0
272 Иначе
274   Обновляет t4 операцией *= с t4
275   Записывает в n4 значение t4 * t4 * dotF(grad4F(gi4), x4, y4, z4, w4)
279 Возвращает 27.0 * (n0 + n1 + n2 + n3 + n4)
```

<a id="sym-816921"></a>

## FBM_Simplex4D

Plugins/TextureGraph/Shaders/Noise/Noise_Simplex.ush, строка 285 · function

```
float FBM_Simplex4D(float2 uv,FBMDesc fbm)
```

AST · строки 285–307

```
288 Объявляет — float4 pos = Make4DNoiseCoord(uv.yx);
290 Объявляет — int octaves = fbm.Octaves;
291 Объявляет — float frequency = fbm.Frequency;
292 Объявляет — float amplitude = fbm.Amplitude;
294 Объявляет — float noise = 0.0;
295 Цикл — for (int i = 0; i < octaves; ++i)
297   Объявляет — float4 coordOffset = fbm.Seed + i;
298   Объявляет — float4 coord = coordOffset + pos * frequency;
300   Обновляет noise операцией += с Simplex4D(coord) * amplitude
302   Обновляет frequency операцией *= с fbm.Lacunarity
303   Обновляет amplitude операцией *= с fbm.Persistance
306 Возвращает noise
```

<a id="sym-816922"></a>

## mod

Plugins/TextureGraph/Shaders/Noise/Noise_Voronoise.ush, строка 10 · function

```
float4 mod(float4 x,float y)
```

AST · строки 10–10

```
10 Объявляет — float4 _y = y;
10 Возвращает x - y * floor(x/_y)
```

<a id="sym-816923"></a>

## mod

Plugins/TextureGraph/Shaders/Noise/Noise_Voronoise.ush, строка 11 · function

```
float3 mod(float3 x,float y)
```

AST · строки 11–11

```
11 Объявляет — float3 _y = y;
11 Возвращает x - y * floor(x/_y)
```

<a id="sym-816924"></a>

## Permutation

Plugins/TextureGraph/Shaders/Noise/Noise_Voronoise.ush, строка 14 · function

```
float3 Permutation(float3 x)
```

AST · строки 14–17

```
16 Возвращает mod((34.0 * x + float3(1.0, 1, 1)) * x, 289.0)
```

<a id="sym-816925"></a>

## Voronoise4D

Plugins/TextureGraph/Shaders/Noise/Noise_Voronoise.ush, строка 20 · function

```
float2 Voronoise4D(float4 P,float jitter)
```

AST · строки 20–74

```
22 Объявляет — float4 Pi = mod(floor(P), 289.0);
23 Объявляет — float4 Pf = frac(P);
24 Объявляет — float3 oi = float3(-1.0, 0.0, 1.0);
25 Объявляет — float3 of = float3(-0.5, 0.5, 1.5);
26 Объявляет — float3 px = Permutation(Pi.xxx + oi);
27 Объявляет — float3 py = Permutation(Pi.yyy + oi);
28 Объявляет — float3 pz = Permutation(Pi.zzz + oi);
30 Объявляет — float3 p, ox, oy, oz, ow, dx, dy, dz, dw, d;
31 Объявляет — float2 F = 1e6;
32 Объявляет — int i, j, k, n;
34 Цикл — for(i = 0; i < 3; i++)
36   Цикл — for(j = 0; j < 3; j++)
38     Цикл — for(k = 0; k < 3; k++)
40       Записывает в p значение Permutation(px[i] + py[j] + pz[k] + Pi.w + oi)
42       Записывает в ox значение frac(p*K) - Ko
43       Записывает в oy значение mod(floor(p*K),7.0 )*K - Ko
45       Записывает в p значение Permutation(p)
47       Записывает в oz значение frac(p*K) - Ko
48       Записывает в ow значение mod(floor(p*K),7.0)*K - Ko
50       Записывает в dx значение Pf.x - of[i] + jitter*ox
51       Записывает в dy значение Pf.y - of[j] + jitter*oy
52       Записывает в dz значение Pf.z - of[k] + jitter*oz
53       Записывает в dw значение Pf.w - of + jitter*ow
55       Записывает в d значение dx * dx + dy * dy + dz * dz + dw * dw
57       Цикл — for(n = 0; n < 3; n++)
59         Если (d[n] < F[0])
61           Записывает в F[1] значение F[0]
62           Записывает в F[0] значение d[n]
64         Иначе
64           Если (d[n] < F[1])
66             Записывает в F[1] значение d[n]
73 Возвращает F
```

<a id="sym-816926"></a>

## FrequencyRemap

Plugins/TextureGraph/Shaders/Noise/Noise_Voronoise.ush, строка 76 · function

```
float FrequencyRemap(float freq)
```

AST · строки 76–82

```
78 Объявляет — float _Frequency = freq;
79 Объявляет — float _TextureArea = 1.0;
80 Объявляет — float freqRemap = lerp(1, 6.5 * (_TextureArea / 2), (_Frequency / (20 * _TextureArea)));
81 Возвращает freq / freqRemap
```

<a id="sym-816927"></a>

## FBM_Voronoise4D_F0_Squared

Plugins/TextureGraph/Shaders/Noise/Noise_Voronoise.ush, строка 84 · function

```
float FBM_Voronoise4D_F0_Squared(float2 uv,FBMDesc fbm)
```

AST · строки 84–114

```
86 Объявляет — float4 pos = Make4DNoiseCoord(uv);
88 Объявляет — int octaves = fbm.Octaves;
89 Объявляет — float frequency = FrequencyRemap(fbm.Frequency);
90 Объявляет — float amplitude = 1.0;
92 Объявляет — float noise = 0.0;
93 Цикл — for (int i = 0; i < octaves; ++i)
95   Объявляет — float4 coordOffset = fbm.Seed + i;
96   Объявляет — float4 coord = coordOffset + pos * frequency;
97   Обновляет coord операцией *= с frequency
99   Объявляет — float2 F = Voronoise4D(coord, 1.0);
101   Объявляет — float n = F.x;
102   Обновляет n операцией -= с 0.37
103   Обновляет n операцией *= с amplitude
104   Обновляет noise операцией += с n
106   Обновляет frequency операцией *= с fbm.Lacunarity * 0.7
107   Обновляет amplitude операцией *= с fbm.Persistance
110 Обновляет noise операцией *= с 0.85
111 Обновляет noise операцией *= с fbm.Amplitude
113 Возвращает noise
```

<a id="sym-816928"></a>

## FBM_Voronoise4D_F1_Squared

Plugins/TextureGraph/Shaders/Noise/Noise_Voronoise.ush, строка 116 · function

```
float FBM_Voronoise4D_F1_Squared(float2 uv,FBMDesc fbm)
```

AST · строки 116–145

```
118 Объявляет — float4 pos = Make4DNoiseCoord(uv);
120 Объявляет — int octaves = fbm.Octaves;
121 Объявляет — float frequency = FrequencyRemap(fbm.Frequency);
122 Объявляет — float amplitude = 1.0;
124 Объявляет — float noise = 0.0;
125 Цикл — for (int i = 0; i < octaves; ++i)
127   Объявляет — float4 coordOffset = fbm.Seed + i;
128   Объявляет — float4 coord = coordOffset + pos * frequency;
129   Обновляет coord операцией *= с frequency
131   Объявляет — float2 F = Voronoise4D(coord, 1.0);
132   Объявляет — float n = F.y;
133   Обновляет n операцией -= с 0.58
134   Обновляет n операцией *= с amplitude
135   Обновляет noise операцией += с n
137   Обновляет frequency операцией *= с fbm.Lacunarity * 0.7
138   Обновляет amplitude операцией *= с fbm.Persistance
141 Обновляет noise операцией *= с 0.75
142 Обновляет noise операцией *= с fbm.Amplitude
144 Возвращает noise
```

<a id="sym-816929"></a>

## FBM_Voronoise4D_F1_F0_Squared

Plugins/TextureGraph/Shaders/Noise/Noise_Voronoise.ush, строка 147 · function

```
float FBM_Voronoise4D_F1_F0_Squared(float2 uv,FBMDesc fbm)
```

AST · строки 147–177

```
149 Объявляет — float4 pos = Make4DNoiseCoord(uv);
151 Объявляет — int octaves = fbm.Octaves;
152 Объявляет — float frequency = FrequencyRemap(fbm.Frequency);
153 Объявляет — float amplitude = 1.0;
155 Объявляет — float noise = 0.0;
156 Цикл — for (int i = 0; i < octaves; ++i)
158   Объявляет — float4 coordOffset = fbm.Seed + i;
159   Объявляет — float4 coord = coordOffset + pos * frequency;
160   Обновляет coord операцией *= с frequency
162   Объявляет — float2 F = Voronoise4D(coord, 1.0);
164   Объявляет — float n = F.y - F.x;
165   Обновляет n операцией -= с 0.2
166   Обновляет n операцией *= с amplitude
167   Обновляет noise операцией += с n
169   Обновляет frequency операцией *= с fbm.Lacunarity * 0.7
170   Обновляет amplitude операцией *= с fbm.Persistance
173 Обновляет noise операцией *= с 0.85
174 Обновляет noise операцией *= с fbm.Amplitude
176 Возвращает noise
```

<a id="sym-816930"></a>

## PartialDerivatesBlend

Plugins/TextureGraph/Shaders/NormalsCommon.ush, строка 13 · function

```
float3 PartialDerivatesBlend(float3 n1,float3 n2)
```

AST · строки 13–16

```
15 Возвращает normalize(float3(n1.xy*n2.z + n2.xy*n1.z, n1.z*n2.z))
```

<a id="sym-816931"></a>

## PartialDerivatesTransition

Plugins/TextureGraph/Shaders/NormalsCommon.ush, строка 18 · function

```
float3 PartialDerivatesTransition(float3 a,float3 b,float t)
```

AST · строки 18–23

```
20 Объявляет — float3 n1 = a*float3(1 - t, 1 - t, 1);
21 Объявляет — float3 n2 = b*float3(t, t, 1);
22 Возвращает normalize(float3(n1.xy*n2.z + n2.xy*n1.z, n1.z*n2.z))
```

<a id="sym-816932"></a>

## ReconstructNormalZ

Plugins/TextureGraph/Shaders/NormalsCommon.ush, строка 25 · function

```
float3 ReconstructNormalZ(float2 rg)
```

AST · строки 25–29

```
27 Объявляет — float b = sqrt(1-dot(rg, rg));
28 Возвращает float3 (rg, b)
```

<a id="sym-816933"></a>

## ReconstructNormalZ

Plugins/TextureGraph/Shaders/NormalsCommon.ush, строка 31 · function

```
float3 ReconstructNormalZ(float3 rgb)
```

Возвращает результат ReconstructNormalZ с аргументами rgb.xy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает ReconstructNormalZ(rgb.xy)
```

<a id="sym-816934"></a>

## ConformNormals

Plugins/TextureGraph/Shaders/NormalsCommon.ush, строка 37 · function

```
float3 ConformNormals(float3 inputNormals)
```

AST · строки 37–43

```
41 Объявляет — float2 clampedNormalized = normalize(saturate(inputNormals)*2-1).xy;
42 Возвращает ReconstructNormalZ(clampedNormalized)
```

<a id="sym-816935"></a>

## Conform

Plugins/TextureGraph/Shaders/NormalsCommon.ush, строка 45 · function

```
float3 Conform(float3 A,float Renormalize)
```

AST · строки 45–48

```
47 Возвращает lerp(A * 2 - 1, ConformNormals(A), Renormalize)
```

<a id="sym-816936"></a>

## FillBlackPixels01Range

Plugins/TextureGraph/Shaders/NormalsCommon.ush, строка 51 · function

```
float3 FillBlackPixels01Range(float3 nm)
```

AST · строки 51–58

```
53 Объявляет — const float3 flat = float3(.5, .5, 1);
54 Записывает в nm значение saturate(nm)
55 Объявляет — float2 c = ceil(nm.rg);
56 Объявляет — float mask = max(c.x, c.y);
57 Возвращает lerp (flat, nm, mask)
```

<a id="sym-816937"></a>

## ddLength

Plugins/TextureGraph/Shaders/Paint.ush, строка 13 · function

```
float ddLength(float a)
```

AST · строки 13–17

```
16 Возвращает fwidth(a) * 0.5
```

<a id="sym-816938"></a>

## Paint_EdgeUnder

Plugins/TextureGraph/Shaders/Paint.ush, строка 20 · function

```
float Paint_EdgeUnder(float Coord,float Edge)
```

AST · строки 20–26

```
22 Объявляет — float width = ddLength(Coord);
23 Объявляет — float low = Coord - width;
24 Объявляет — float high = Coord + width;
25 Возвращает saturate((Edge - Coord) / (high - low))
```

<a id="sym-816939"></a>

## Paint_EdgeAbove

Plugins/TextureGraph/Shaders/Paint.ush, строка 28 · function

```
float Paint_EdgeAbove(float Coord,float Edge)
```

AST · строки 28–31

```
30 Возвращает 1.0 - Paint_EdgeUnder(Coord, Edge)
```

<a id="sym-816940"></a>

## Paint_Interval

Plugins/TextureGraph/Shaders/Paint.ush, строка 34 · function

```
float Paint_Interval(float Coord,float LeftEdge,float RightEdge)
```

AST · строки 34–41

```
36 Объявляет — float width = ddLength(Coord);
37 Объявляет — float low = Coord - width;
38 Объявляет — float high = Coord + width;
39 Объявляет — float invWidth = rcp(high - low);
40 Возвращает saturate((Coord - LeftEdge) * invWidth) * saturate((RightEdge - Coord) * invWidth)
```

<a id="sym-816941"></a>

## Paint_Box

Plugins/TextureGraph/Shaders/Paint.ush, строка 44 · function

```
float Paint_Box(float2 Coord,float Left,float Bottom,float Right,float Top)
```

AST · строки 44–49

```
46 Объявляет — float maskX = Paint_Interval(Coord.x, Left, Right);
47 Объявляет — float maskY = Paint_Interval(Coord.y, Bottom, Top);
48 Возвращает min(maskX, maskY)
```

<a id="sym-816942"></a>

## Paint_Box

Plugins/TextureGraph/Shaders/Paint.ush, строка 50 · function

```
float Paint_Box(float2 Coord,float2 LeftBottom,float2 RightTop)
```

Возвращает результат Paint_Box с аргументами Coord, LeftBottom.x, LeftBottom.y, RightTop.x, RightTop.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает Paint_Box(Coord, LeftBottom.x, LeftBottom.y, RightTop.x, RightTop.y)
```

<a id="sym-816943"></a>

## Paint_Box

Plugins/TextureGraph/Shaders/Paint.ush, строка 51 · function

```
float Paint_Box(float2 Coord,float4 LeftBottomRightTop)
```

Возвращает результат Paint_Box с аргументами Coord, LeftBottomRightTop.x, LeftBottomRightTop.y, LeftBottomRightTop.z, LeftBottomRightTop.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает Paint_Box(Coord, LeftBottomRightTop.x, LeftBottomRightTop.y, LeftBottomRightTop.z, LeftBottomRightTop.w)
```

<a id="sym-816944"></a>

## Paint_BoxEdge

Plugins/TextureGraph/Shaders/Paint.ush, строка 55 · function

```
float Paint_BoxEdge(float2 Coord,float2 LeftBottom,float2 RightTop,float2 OutEdge,float2 InEdge)
```

AST · строки 55–58

```
57 Возвращает (Paint_Box(Coord, LeftBottom - OutEdge, RightTop + OutEdge) * (1.0 - Paint_Box(Coord, LeftBottom + InEdge, RightTop - InEdge)))
```

<a id="sym-816945"></a>

## Paint_Stripe

Plugins/TextureGraph/Shaders/Paint.ush, строка 60 · function

```
float Paint_Stripe(float value,float period,float stripe)
```

AST · строки 60–75

```
62 Объявляет — float normalizedWidth = fwidth(value);
63 Обновляет normalizedWidth операцией /= с (period)
64 Объявляет — float half_stripe_width = 0.5 * stripe;
65 Объявляет — float offset = half_stripe_width;
66 Объявляет — float stripe_over_period = stripe / period;
67 Объявляет — float edge = stripe_over_period;
68 Объявляет — float x0 = (value - offset) / (period) - normalizedWidth * 0.5;
69 Объявляет — float x1 = x0 + normalizedWidth;
70 Объявляет — float balance = 1.0 - edge;
71 Объявляет — float i0 = edge * floor(x0) + max(0, frac(x0) - balance);
72 Объявляет — float i1 = edge * floor(x1) + max(0, frac(x1) - balance);
73 Объявляет — float strip = (i1 - i0) / normalizedWidth;
74 Возвращает clamp(strip, 0.0, 1.0)
```

<a id="sym-816946"></a>

## Paint_Grid

Plugins/TextureGraph/Shaders/Paint.ush, строка 77 · function

```
float Paint_Grid(float2 Coord,float period,float stripe)
```

AST · строки 77–92

```
79 Объявляет — float2 normalizedWidth = fwidth(Coord);
80 Обновляет normalizedWidth операцией /= с (period)
81 Объявляет — float half_stripe_width = 0.5 * stripe;
82 Объявляет — float2 offset = half_stripe_width;
83 Объявляет — float stripe_over_period = stripe / period;
84 Объявляет — float2 edge = stripe_over_period;
85 Объявляет — float2 x0 = (Coord - offset) / (period) - normalizedWidth * 0.5;
86 Объявляет — float2 x1 = x0 + normalizedWidth;
87 Объявляет — float2 balance = float2(1.0, 1.0) - edge;
88 Объявляет — float2 i0 = edge * floor(x0) + max(float2(0.0, 0.0), frac(x0) - balance);
89 Объявляет — float2 i1 = edge * floor(x1) + max(float2(0.0, 0.0), frac(x1) - balance);
90 Объявляет — float2 strip =clamp( (i1 - i0) / normalizedWidth, 0.0, 1.0);
91 Возвращает length(strip)
```

<a id="sym-816947"></a>

## Fetch_MeshSurface

Plugins/TextureGraph/Shaders/Placement_Projection.ush, строка 21 · function

```
float2x3 Fetch_MeshSurface(float2 layer_uv)
```

AST · строки 21–36

```
23 Объявляет — float4 mesh_pos = MeshmapPos.SampleLevel(SamplerStates_NoBorder, layer_uv, 0);
24 Объявляет — float4 mesh_nor = MeshmapNor.SampleLevel(SamplerStates_NoBorder, layer_uv, 0);
30 Записывает в mesh_pos.xyz значение ((mesh_pos.xyz - 0.5) * MeshBoxSize) * MeshViewScale * 0.01
33 Записывает в mesh_nor.xyz значение (mesh_nor.xyz * 2.0 - 1.0)
35 Возвращает float2x3( mesh_pos.xyz, mesh_nor.xyz )
```

<a id="sym-816948"></a>

## Transform_Pos_RotateAroundZX

Plugins/TextureGraph/Shaders/Placement_Projection.ush, строка 38 · function

```
float3 Transform_Pos_RotateAroundZX(float2 Zcs,float2 Xcs,float3 pos)
```

AST · строки 38–47

```
40 Объявляет — float3x3 rot = float3x3( float3(Zcs.x, Zcs.y, 0), float3(Xcs.x * -Zcs.y, Xcs.x * Zcs.x, Xcs.y), float3(-Xcs.y * -Zcs.y, -Xcs.y * Zcs.x, Xcs.x) );
46 Возвращает mul(pos, rot)
```

<a id="sym-816949"></a>

## Transform_Dir_RotateAroundZX

Plugins/TextureGraph/Shaders/Placement_Projection.ush, строка 48 · function

```
float3 Transform_Dir_RotateAroundZX(float2 Zcs,float2 Xcs,float3 dir)
```

AST · строки 48–57

```
50 Объявляет — float3x3 rot = float3x3( float3(Zcs.x, Zcs.y, 0), float3(Xcs.x * -Zcs.y, Xcs.x * Zcs.x, Xcs.y), float3(-Xcs.y * -Zcs.y, -Xcs.y * Zcs.x, Xcs.x) );
56 Возвращает mul(dir, rot)
```

<a id="sym-816950"></a>

## EvalTriplanar_uvs

Plugins/TextureGraph/Shaders/Placement_Projection.ush, строка 59 · function

```
float3x2 EvalTriplanar_uvs(float3 mesh_pos,float3 mesh_nor,float2 uv_scaling)
```

AST · строки 59–74

```
62 Объявляет — float2 offsetPivot = float2(0.5, 0.5);
64 Объявляет — float3 nsign = sign(mesh_nor.xyz);
69 Объявляет — float2 xuv = (uv_scaling * mesh_pos.yz + offsetPivot) * float2(-nsign.x, 1.0);
70 Объявляет — float2 yuv = (uv_scaling * mesh_pos.xz + offsetPivot) * float2(nsign.y, 1.0);
71 Объявляет — float2 zuv = (uv_scaling * mesh_pos.xy + offsetPivot) * float2(nsign.z, -1.0);
73 Возвращает float3x2(xuv, yuv, zuv)
```

<a id="sym-816951"></a>

## Fetch_Source_Triplanar

Plugins/TextureGraph/Shaders/Placement_Projection.ush, строка 76 · function

```
float3x4 Fetch_Source_Triplanar(Texture2DArray source,float3 mesh_pos,float3 mesh_nor,float2 uv_scaling)
```

AST · строки 76–85

```
78 Объявляет — float3x2 triplanar_uvs = EvalTriplanar_uvs(mesh_pos, mesh_nor, uv_scaling);
80 Объявляет — float4 sample_x = SampleLayerRaster(source, triplanar_uvs[0]);
81 Объявляет — float4 sample_y = SampleLayerRaster(source, triplanar_uvs[1]);
82 Объявляет — float4 sample_z = SampleLayerRaster(source, triplanar_uvs[2]);
84 Возвращает float3x4(sample_x, sample_y, sample_z)
```

<a id="sym-816952"></a>

## Fetch_Source_Triplanar

Plugins/TextureGraph/Shaders/Placement_Projection.ush, строка 87 · function

```
float3x4 Fetch_Source_Triplanar(Texture2DArray source,float3x2 triplanar_uvs)
```

AST · строки 87–94

```
89 Возвращает float3x4( SampleLayerRaster(source, triplanar_uvs[0]), SampleLayerRaster(source, triplanar_uvs[1]), SampleLayerRaster(source, triplanar_uvs[2]) )
```

<a id="sym-816953"></a>

## HeightMask

Plugins/TextureGraph/Shaders/Placement_Projection.ush, строка 97 · function

```
float3 HeightMask(float3 triplanarHeightSamples,float midpoint,float strength)
```

AST · строки 97–100

```
99 Возвращает saturate((triplanarHeightSamples - midpoint) * strength)
```

<a id="sym-816954"></a>

## HeightMaskFromDisplacement

Plugins/TextureGraph/Shaders/Placement_Projection.ush, строка 103 · function

```
float3 HeightMaskFromDisplacement(Texture2DArray displacement,float3x2 triplanar_uvs,float midpoint,float strength)
```

AST · строки 103–114

```
105 Если (strength < 0)
106   Возвращает float3(0, 0 , 0)
108 Объявляет — float3 triplanar_height;
109 Записывает в triplanar_height.x значение SampleLayerRaster(displacement, triplanar_uvs[0]).x
110 Записывает в triplanar_height.y значение SampleLayerRaster(displacement, triplanar_uvs[1]).x
111 Записывает в triplanar_height.z значение SampleLayerRaster(displacement, triplanar_uvs[2]).x
113 Возвращает HeightMask(triplanar_height, midpoint, strength)
```

<a id="sym-816955"></a>

## EaseIn

Plugins/TextureGraph/Shaders/Placement_Projection.ush, строка 116 · function

```
float EaseIn(float t)
```

AST · строки 116–119

```
118 Возвращает t == 0.0 ? t : pow(2.0, 10.0 * (t - 1.0))
```

<a id="sym-816956"></a>

## ProjectionNormals

Plugins/TextureGraph/Shaders/Placement_Projection.ush, строка 121 · function

```
float3 ProjectionNormals(float3 normals,float sharpenEdges,float3 heightMask)
```

AST · строки 121–136

```
124 Объявляет — float eased = EaseIn(sharpenEdges);
127 Объявляет — float remappedSharpen = 1.0 + eased * 9;
128 Объявляет — float3 maskedAbsNormals = max(0, (abs(normals) + heightMask));
130 Объявляет — float3 pow1 = normalize(pow(maskedAbsNormals, remappedSharpen));
131 Объявляет — float3 pow2 = normalize(pow(pow1, remappedSharpen));
132 Объявляет — float3 pow3 = normalize(pow(pow2, remappedSharpen));
133 Обновляет pow3 операцией /= с (pow3.x + pow3.y + pow3.z)
135 Возвращает saturate(pow3)
```

<a id="sym-816957"></a>

## SimpleCurve

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 6 · function

```
float SimpleCurve(float input,float curve)
```

AST · строки 6–12

```
8 Объявляет — float absCurve = abs(curve);
9 Объявляет — float stepCurve = step(0.0, curve);
10 Объявляет — float combine = ((input * (1.0 - absCurve)) + (saturate(sin(acos((1.0 - input)))) * absCurve * stepCurve) + (saturate((1.0 - sin(acos(input)))) * absCurve * (1.0 - stepCurve)));
11 Возвращает combine
```

<a id="sym-816958"></a>

## Remap

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 14 · function

```
float Remap(float value,float from1,float to1,float from2,float to2)
```

AST · строки 14–17

```
16 Возвращает (value - from1) / (to1 - from1) * (to2 - from2) + from2
```

<a id="sym-816959"></a>

## Remap

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 18 · function

```
float2 Remap(float2 value,float2 iMin,float2 iMax,float2 oMin,float2 oMax)
```

AST · строки 18–21

```
20 Возвращает (oMin + ((value - iMin) * (oMax - oMin)) / (iMax - iMin))
```

<a id="sym-816960"></a>

## Posterize

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 22 · function

```
float Posterize(float value,float steps)
```

AST · строки 22–26

```
24 Возвращает floor(value * steps) / (steps - 1)
```

<a id="sym-816961"></a>

## SFNoise

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 27 · function

```
float SFNoise(float2 uv,float seed)
```

AST · строки 27–33

```
29 Записывает в uv значение uv + seed
30 Объявляет — float2 skew = uv + 0.2127 + uv.x * 0.3713 * uv.y;
31 Объявляет — float2 rnd = 4.789 * sin(489.123 * (skew));
32 Возвращает frac(rnd.x * rnd.y * (1 + skew.x))
```

<a id="sym-816962"></a>

## GetTransform_TS_to_WS

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 35 · function

```
float3x3 GetTransform_TS_to_WS(float3x3 _ObjectToWorld,float3 worldNormal,float4 worldTangent)
```

AST · строки 35–46

```
38 Объявляет — float3 normal = mul(_ObjectToWorld, worldNormal);
39 Объявляет — float3 tangent = mul(_ObjectToWorld, worldTangent.xyz);
40 Объявляет — float3 bitangent = normalize(cross(normal, tangent) * worldTangent.w);
43 Объявляет — float3x3 tangentToWorld = transpose(float3x3(tangent, normal, bitangent));
45 Возвращает tangentToWorld
```

<a id="sym-816963"></a>

## AdjustBrightnessAndContrast

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 48 · function

```
float4 AdjustBrightnessAndContrast(float4 Color,float Brightness,float Contrast)
```

AST · строки 48–54

```
50 Объявляет — float MidPoint = 0.5 + Brightness;
53 Возвращает saturate(lerp(MidPoint, Color + float4(Brightness, Brightness, Brightness, Brightness), float4(Contrast, Contrast, Contrast, Contrast)))
```

<a id="sym-816964"></a>

## AdjustBrightnessAndContrast_NoAlpha

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 56 · function

```
float4 AdjustBrightnessAndContrast_NoAlpha(float4 Color,float Brightness,float Contrast)
```

AST · строки 56–60

```
58 Объявляет — float4 Result = AdjustBrightnessAndContrast(Color, Brightness, Contrast);
59 Возвращает float4(Result.rgb, Color.a)
```

<a id="sym-816965"></a>

## LumaFromRGB

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 62 · function

```
float LumaFromRGB(float3 Color)
```

AST · строки 62–68

```
65 Объявляет — const float3 BrightnessFactor = float3(0.2126, 0.7152, 0.0722);
66 Возвращает dot(Color, BrightnessFactor)
```

<a id="sym-816966"></a>

## Grayscale

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 71 · function

```
float Grayscale(float3 Color)
```

Возвращает результат LumaFromRGB с аргументами Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–75

```
74 Возвращает LumaFromRGB(Color)
```

<a id="sym-816967"></a>

## RGBToHSV

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 77 · function

```
float3 RGBToHSV(float3 c)
```

AST · строки 77–85

```
79 Объявляет — float4 K = float4(0.0, -1.0 / 3.0, 2.0 / 3.0, -1.0);
80 Объявляет — float4 p = lerp( float4( c.bg, K.wz ), float4( c.gb, K.xy ), step( c.b, c.g ) );
81 Объявляет — float4 q = lerp( float4( p.xyw, c.r ), float4( c.r, p.yzx ), step( p.x, c.r ) );
82 Объявляет — float d = q.x - min( q.w, q.y );
83 Объявляет — float e = 1.0e-10;
84 Возвращает float3( abs(q.z + (q.w - q.y) / (6.0 * d + e)), d / (q.x + e), q.x)
```

<a id="sym-816968"></a>

## HSVToRGB

Plugins/TextureGraph/Shaders/ShaderUtil.ush, строка 87 · function

```
float3 HSVToRGB(float3 c)
```

AST · строки 87–92

```
89 Объявляет — float4 K = float4( 1.0, 2.0 / 3.0, 1.0 / 3.0, 3.0 );
90 Объявляет — float3 p = abs( frac( c.xxx + K.xyz ) * 6.0 - K.www );
91 Возвращает c.z * lerp( K.xxx, saturate( p - K.xxx ), c.y )
```

<a id="sym-816969"></a>

## RemapDistanceBevelled

Plugins/TextureGraph/Shaders/ShapeMask.ush, строка 15 · function

```
float RemapDistanceBevelled(float InDistance,float InBevelWidth)
```

AST · строки 15–18

```
17 Возвращает saturate(Remap(InDistance, 0, InBevelWidth, 0, 1))
```

<a id="sym-816970"></a>

## EvalBevelCurve

Plugins/TextureGraph/Shaders/ShapeMask.ush, строка 22 · function

```
float EvalBevelCurve(float input,float curve)
```

AST · строки 22–27

```
24 Объявляет — float absCurve = abs(curve);
25 Объявляет — float stepCurve = step(0.0, curve);
26 Возвращает (input * (1.0 - absCurve)) + absCurve * (stepCurve ? sqrt(input*(2-input)) : (1.0 - sqrt(1-input*input)))
```

<a id="sym-816971"></a>

## EvalMaskFromSDF

Plugins/TextureGraph/Shaders/ShapeMask.ush, строка 29 · function

```
float EvalMaskFromSDF(float SDF,float BevelWidth,float BevelCurve)
```

AST · строки 29–33

```
31 Объявляет — float Mask = RemapDistanceBevelled(SDF, BevelWidth);
32 Возвращает EvalBevelCurve(Mask, BevelCurve)
```

<a id="sym-816972"></a>

## ShapeMask_Circle

Plugins/TextureGraph/Shaders/ShapeMask.ush, строка 57 · function

```
float4 ShapeMask_Circle(float2 Pos,float Radius,float Rounding=0,float2 Bevel=0)
```

AST · строки 57–67

```
60 Объявляет — float RoundingWidth = Radius;
61 Объявляет — float BevelWidth = Bevel.x * Radius;
64 Объявляет — float sdf = - SDF_Circle(Pos, Radius);
66 Возвращает float4(EvalMaskFromSDF(sdf, BevelWidth, Bevel.y), sdf, RoundingWidth, BevelWidth)
```

<a id="sym-816973"></a>

## ShapeMask_Ellipse

Plugins/TextureGraph/Shaders/ShapeMask.ush, строка 71 · function

```
float4 ShapeMask_Ellipse(float2 Pos,float2 Size,float Rounding=0,float2 Bevel=0)
```

AST · строки 71–81

```
74 Объявляет — float RoundingWidth = Rounding * min(Size.x, Size.y);
75 Объявляет — float BevelWidth = Bevel.x * max(Size.x, Size.y);
78 Объявляет — float sdf = - SDF_Ellipse(Pos, Size.x - RoundingWidth, Size.y - RoundingWidth);
80 Возвращает float4(EvalMaskFromSDF(sdf, BevelWidth, Bevel.y), sdf, RoundingWidth, BevelWidth)
```

<a id="sym-816974"></a>

## ShapeMask_Rect

Plugins/TextureGraph/Shaders/ShapeMask.ush, строка 84 · function

```
float4 ShapeMask_Rect(float2 Pos,float2 Size,float Rounding=0,float2 Bevel=0)
```

AST · строки 84–94

```
87 Объявляет — float RoundingWidth = Rounding * min(Size.x, Size.y);
88 Объявляет — float BevelWidth = Bevel.x * max(Size.x, Size.y);
91 Объявляет — float sdf = RoundingWidth - SDF_Rect(Pos, Size.x - RoundingWidth, Size.y - RoundingWidth);
93 Возвращает float4(EvalMaskFromSDF(sdf, BevelWidth, Bevel.y), sdf, RoundingWidth, BevelWidth)
```

<a id="sym-816975"></a>

## ShapeMask_Segment

Plugins/TextureGraph/Shaders/ShapeMask.ush, строка 96 · function

```
float4 ShapeMask_Segment(float2 Pos,float SizeX,float Rounding=0,float2 Bevel=0)
```

AST · строки 96–106

```
99 Объявляет — float RoundingWidth = Rounding;
100 Объявляет — float BevelWidth = Bevel.x * RoundingWidth;
103 Объявляет — float sdf = RoundingWidth - SDF_Segment(Pos, SizeX);
105 Возвращает float4(EvalMaskFromSDF(sdf, BevelWidth, Bevel.y), sdf, RoundingWidth, BevelWidth)
```

<a id="sym-816976"></a>

## ShapeMask_Triangle

Plugins/TextureGraph/Shaders/ShapeMask.ush, строка 108 · function

```
float4 ShapeMask_Triangle(float2 Pos,float Radius,float Rounding=0,float2 Bevel=0)
```

AST · строки 108–119

```
111 Объявляет — const float Cos60 = 0.5;
112 Объявляет — float RoundingWidth = Rounding * Radius * Cos60;
113 Объявляет — float BevelWidth = Bevel.x * Radius * Cos60;
116 Объявляет — float sdf = RoundingWidth - SDF_EquilateralTriangle(Pos, Radius * (1 - Rounding));
118 Возвращает float4(EvalMaskFromSDF(sdf, BevelWidth, Bevel.y), sdf, RoundingWidth, BevelWidth)
```

<a id="sym-816977"></a>

## ShapeMask_Pentagon

Plugins/TextureGraph/Shaders/ShapeMask.ush, строка 121 · function

```
float4 ShapeMask_Pentagon(float2 Pos,float Radius,float Rounding=0,float2 Bevel=0)
```

AST · строки 121–132

```
124 Объявляет — const float Cos36 = 0.809016994;
125 Объявляет — float RoundingWidth = Rounding * Radius * Cos36;
126 Объявляет — float BevelWidth = Bevel.x * Radius * Cos36;
129 Объявляет — float sdf = RoundingWidth - SDF_Pentagon(Pos, Radius * (1 - Rounding));
131 Возвращает float4(EvalMaskFromSDF(sdf, BevelWidth, Bevel.y), sdf, RoundingWidth, BevelWidth)
```

<a id="sym-816978"></a>

## ShapeMask_Hexagon

Plugins/TextureGraph/Shaders/ShapeMask.ush, строка 134 · function

```
float4 ShapeMask_Hexagon(float2 Pos,float Radius,float Rounding=0,float2 Bevel=0)
```

AST · строки 134–145

```
137 Объявляет — const float Cos30 = 0.5 * sqrt(3.0);
138 Объявляет — float RoundingWidth = Rounding * Radius * Cos30;
139 Объявляет — float BevelWidth = Bevel.x * Radius * Cos30;
142 Объявляет — float sdf = RoundingWidth - SDF_Hexagon(Pos, Radius * (1 - Rounding));
144 Возвращает float4(EvalMaskFromSDF(sdf, BevelWidth, Bevel.y), sdf, RoundingWidth, BevelWidth)
```

<a id="sym-816979"></a>

## ShapeMask_Polygon

Plugins/TextureGraph/Shaders/ShapeMask.ush, строка 147 · function

```
float4 ShapeMask_Polygon(float2 Pos,float Radius,const int NumSides,float Rounding=0,float2 Bevel=0)
```

AST · строки 147–158

```
150 Объявляет — const float CosN = cos(acos(-1.0) / float(NumSides));
151 Объявляет — float RoundingWidth = Rounding * Radius * CosN;
152 Объявляет — float BevelWidth = Bevel.x * Radius * CosN;
155 Объявляет — float sdf = RoundingWidth - SDF_Polygon(Pos, Radius * (1 - Rounding), NumSides);
157 Возвращает float4(EvalMaskFromSDF(sdf, BevelWidth, Bevel.y), sdf, RoundingWidth, BevelWidth)
```

<a id="sym-816980"></a>

## SDF_Circle

Plugins/TextureGraph/Shaders/SignedDistanceFunction.ush, строка 29 · function

```
float SDF_Circle(float2 P,float Radius)
```

AST · строки 29–32

```
31 Возвращает length(P) - Radius
```

<a id="sym-816981"></a>

## SDF_Ellipse

Plugins/TextureGraph/Shaders/SignedDistanceFunction.ush, строка 37 · function

```
float SDF_Ellipse(float2 P,float RadiusX,float RadiusY)
```

AST · строки 37–65

```
39 Объявляет — float2 AB = float2(RadiusX, RadiusY);
42 Записывает в P значение abs( P )
45 Объявляет — float2 q = AB*(P-AB);
46 Объявляет — float2 cs = normalize( (q.x<q.y) ? float2(0.01,1) : float2(1,0.01) );
49 Цикл — for( int i=0; i<8; i++ )
51   Объявляет — float2 u = AB*float2( cs.x,cs.y);
52   Объявляет — float2 v = AB*float2(-cs.y,cs.x);
53   Объявляет — float a = dot(P-u,v);
54   Объявляет — float c = dot(P-u,u) + dot(v,v);
55   Объявляет — float b = sqrt(c*c-a*a);
56   Записывает в cs значение float2( cs.x*b-cs.y*a, cs.y*b+cs.x*a )/c
60 Объявляет — float d = length(P-AB*cs);
63 Возвращает (dot(P/AB,P/AB)>1.0) ? d : -d
```

<a id="sym-816982"></a>

## SDF_Rect

Plugins/TextureGraph/Shaders/SignedDistanceFunction.ush, строка 68 · function

```
float SDF_Rect(float2 P,float HalfSizeX,float HalfSizeY)
```

AST · строки 68–73

```
70 Записывает в P значение abs(P)
71 Объявляет — float2 D = P - float2(HalfSizeX, HalfSizeY);
72 Возвращает length(max(D, 0.0)) + min(max(D.x, D.y), 0.0)
```

<a id="sym-816983"></a>

## SDF_Segment

Plugins/TextureGraph/Shaders/SignedDistanceFunction.ush, строка 77 · function

```
float SDF_Segment(float2 P,float HalfSize)
```

AST · строки 77–81

```
79 Объявляет — float X = abs(P.x) - HalfSize;
80 Возвращает length(float2((X < 0 ? 0 : X), P.y))
```

<a id="sym-816984"></a>

## SDF_Segment

Plugins/TextureGraph/Shaders/SignedDistanceFunction.ush, строка 84 · function

```
float SDF_Segment(float2 P,float2 A,float2 B)
```

AST · строки 84–89

```
86 Объявляет — float2 AP = P - A, Tangent = B - A;
87 Объявляет — float PTanProj = saturate(dot(AP, Tangent) / dot(Tangent, Tangent));
88 Возвращает length(AP - Tangent * PTanProj)
```

<a id="sym-816985"></a>

## SDF_OrientedSegment_SquareRegion

Plugins/TextureGraph/Shaders/SignedDistanceFunction.ush, строка 104 · function

```
float2 SDF_OrientedSegment_SquareRegion(float2 P,float2 A,float2 B)
```

AST · строки 104–114

```
106 Объявляет — float2 AP = P - A, Tangent = B - A;
107 Объявляет — float2 Normal = float2(-Tangent.y, Tangent.x);
108 Объявляет — float PTanProj = (dot(AP, Tangent) / dot(Tangent, Tangent));
109 Объявляет — float2 PNormalProj = AP - Tangent * saturate(PTanProj);
111 Объявляет — float Region = ((dot(PNormalProj, Normal) >= 0) * 2 - 1.0) * (abs(PTanProj - 0.5) <= 0.5);
113 Возвращает float2(dot(PNormalProj, PNormalProj), Region)
```

<a id="sym-816986"></a>

## SDF_Triangle

Plugins/TextureGraph/Shaders/SignedDistanceFunction.ush, строка 117 · function

```
float SDF_Triangle(float2 P,float2 V0,float2 V1,float2 V2)
```

AST · строки 117–139

```
119 Объявляет — float2 SD0 = SDF_OrientedSegment_SquareRegion(P, V1, V2);
120 Объявляет — float closestSqDistance = SD0.x;
121 Объявляет — float closestSign = SD0.y;
123 Объявляет — float2 SD1 = SDF_OrientedSegment_SquareRegion(P, V2, V0);
124 Если (SD1.x <= closestSqDistance)
126   Записывает в closestSqDistance значение SD1.x
127   Обновляет closestSign операцией *= с SD1.y
130 Объявляет — float2 SD2 = SDF_OrientedSegment_SquareRegion(P, V0, V1);
131 Если (SD2.x <= closestSqDistance)
133   Записывает в closestSqDistance значение SD2.x
134   Обновляет closestSign операцией *= с SD2.y
137 Объявляет — float signedDistance = -sqrt(closestSqDistance) * (closestSign ? closestSign : -1.0);
138 Возвращает signedDistance
```

<a id="sym-816987"></a>

## SDF_EquilateralTriangle

Plugins/TextureGraph/Shaders/SignedDistanceFunction.ush, строка 144 · function

```
float SDF_EquilateralTriangle(float2 P,float Radius)
```

AST · строки 144–162

```
147 Объявляет — const float Cos60 = 0.5;
148 Объявляет — const float Sin60 = 0.5 * sqrt(3.0);
151 Записывает в P.x значение abs(P.x)
154 Обновляет P операцией -= с 2.0*min(dot(float2(-Cos60, Sin60), P), 0.0)*float2(-Cos60, Sin60)
159 Обновляет P операцией -= с float2(clamp( P.x, -Radius*Sin60, Radius*Sin60), Radius*Cos60)
161 Возвращает length(P) * sign(P.y)
```

<a id="sym-816988"></a>

## SDF_Pentagon

Plugins/TextureGraph/Shaders/SignedDistanceFunction.ush, строка 170 · function

```
float SDF_Pentagon(float2 P,float Radius)
```

AST · строки 170–191

```
173 Объявляет — const float Cos36 = 0.809016994;
174 Объявляет — const float Sin36 = 0.587785252;
177 Записывает в P.x значение abs(P.x)
180 Обновляет P операцией -= с 2.0*min(dot(float2(-Cos36,Sin36), P), 0.0)*float2(-Cos36, Sin36)
183 Обновляет P операцией -= с 2.0*min(dot(float2( Cos36,Sin36), P), 0.0)*float2( Cos36, Sin36)
188 Обновляет P операцией -= с float2(clamp(P.x, -Radius*Sin36, Radius*Sin36), Radius*Cos36)
190 Возвращает length(P)*sign(P.y)
```

<a id="sym-816989"></a>

## SDF_Hexagon

Plugins/TextureGraph/Shaders/SignedDistanceFunction.ush, строка 199 · function

```
float SDF_Hexagon(float2 P,float Radius)
```

AST · строки 199–217

```
202 Объявляет — const float Cos30 = 0.5 * sqrt(3.0);
203 Объявляет — const float Sin30 = 0.5;
206 Записывает в P значение abs(P)
209 Обновляет P операцией -= с 2.0*min(dot(float2(-Cos30, Sin30), P), 0.0)*float2(-Cos30, Sin30)
214 Обновляет P операцией -= с float2(clamp(P.x, -Radius*Sin30, Radius*Sin30), Radius*Cos30)
216 Возвращает length(P)*sign(P.y)
```

<a id="sym-816990"></a>

## SDF_Polygon

Plugins/TextureGraph/Shaders/SignedDistanceFunction.ush, строка 227 · function

```
float SDF_Polygon(float2 P,float Radius,const int NumSides)
```

AST · строки 227–260

```
230 Объявляет — const float CosSectorHalf = cos(acos(-1.0) / float(NumSides));
231 Объявляет — const float SinSectorHalf = sin(acos(-1.0) / float(NumSides));
232 Объявляет — const bool IsNumSidesOdd = bool(NumSides % 2);
233 Объявляет — const int NumFolds = ((NumSides - 1) >> 1);
235 Если (IsNumSidesOdd)
238   Записывает в P.x значение abs(P.x)
240 Иначе
243   Записывает в P значение abs(P)
246 Цикл — for ( int i = 0; i < NumFolds; ++i)
250   Объявляет — float2 CV_N = float2((2 * (i%2) - 1) * CosSectorHalf, SinSectorHalf);
251   Обновляет P операцией -= с 2.0*min(dot(CV_N, P), 0.0)*CV_N
257 Обновляет P операцией -= с float2(clamp(P.x, -Radius*SinSectorHalf, Radius*SinSectorHalf), Radius*CosSectorHalf)
259 Возвращает length(P)*sign(P.y)
```

<a id="sym-816991"></a>

## CalcMaterialParametersPost

Plugins/TextureGraph/Shaders/TextureGraphMaterialShader.usf, строка 65 · prototype

```
CalcMaterialParametersPost(MaterialParameters,PixelMaterialInputs,SvPosition,ViewportUV,true)
```

Вхождение вызова · строки 65–65

```
65 В теле другой функции вызывается CalcMaterialParametersPost(MaterialParameters, PixelMaterialInputs, SvPosition, ViewportUV, true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-816992"></a>

## TileInfo_tileGridDim

Plugins/TextureGraph/Shaders/TileInfo.ush, строка 83 · function

```
float2 TileInfo_tileGridDim()
```

Возвращает результат float2 с аргументами TileInfo_TileCountX, TileInfo_TileCountY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает float2(TileInfo_TileCountX, TileInfo_TileCountY)
```

<a id="sym-816993"></a>

## TileInfo_layerResolution

Plugins/TextureGraph/Shaders/TileInfo.ush, строка 88 · function

```
float2 TileInfo_layerResolution()
```

Возвращает результат float2 с аргументами TileInfo_TileCountX * TileInfo_TileWidth, TileInfo_TileCountY * TileInfo_TileHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает float2(TileInfo_TileCountX * TileInfo_TileWidth, TileInfo_TileCountY * TileInfo_TileHeight)
```

<a id="sym-816994"></a>

## TileInfo_tilePos

Plugins/TextureGraph/Shaders/TileInfo.ush, строка 94 · function

```
float2 TileInfo_tilePos()
```

Возвращает результат float2 с аргументами TileInfo_TileX, TileInfo_TileY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает float2(TileInfo_TileX, TileInfo_TileY)
```

<a id="sym-816995"></a>

## TileInfo_fromCurrentTileToLayer

Plugins/TextureGraph/Shaders/TileInfo.ush, строка 100 · function

```
float2 TileInfo_fromCurrentTileToLayer(float2 tileCoord)
```

AST · строки 100–105

```
102 Объявляет — float2 tileRatio = float2(1.0 / TileInfo_TileCountX, 1.0 / TileInfo_TileCountY);
103 Объявляет — float2 tileOffset = float2(TileInfo_TileX, TileInfo_TileY) * tileRatio;
104 Возвращает tileOffset + tileCoord * tileRatio
```

<a id="sym-816996"></a>

## TileInfo_fromLayerToTile

Plugins/TextureGraph/Shaders/TileInfo.ush, строка 108 · function

```
int2 TileInfo_fromLayerToTile(int2 texelCoord)
```

AST · строки 108–112

```
110 Объявляет — int2 limit = int2(TileInfo_TileWidth, TileInfo_TileHeight);
111 Возвращает (texelCoord % limit + limit) % limit
```

<a id="sym-816997"></a>

## TileInfo_fromLayerToTile

Plugins/TextureGraph/Shaders/TileInfo.ush, строка 116 · function

```
float4 TileInfo_fromLayerToTile(float2 layerCoord)
```

AST · строки 116–125

```
118 Объявляет — float2 tileRatio = 1.0 / TileInfo_tileGridDim();
119 Объявляет — float2 tileRatioInv = TileInfo_tileGridDim();
120 Объявляет — float4 tileCoord = float4(layerCoord * tileRatioInv, 0, 0);
121 Записывает в tileCoord.zw значение floor(tileCoord.xy)
122 Обновляет tileCoord.xy операцией -= с tileCoord.zw
124 Возвращает tileCoord
```

<a id="sym-816998"></a>

## TileInfo_tileIndexFromLayerTexel

Plugins/TextureGraph/Shaders/TileInfo.ush, строка 128 · function

```
int TileInfo_tileIndexFromLayerTexel(int2 texel)
```

AST · строки 128–138

```
130 Объявляет — int texelX = texel.x + (TileInfo_TileX * TileInfo_TileWidth);
131 Объявляет — int texelY = texel.y + (TileInfo_TileY * TileInfo_TileHeight);
133 Объявляет — int indexX = texelX / TileInfo_TileWidth;
134 Объявляет — int indexY = texelY / TileInfo_TileHeight;
136 Объявляет — int index = (indexX * TileInfo_TileCountX) + indexY;
137 Возвращает index
```

<a id="sym-816999"></a>

## EvalTileQuadAt

Plugins/TextureGraph/Shaders/TiledFetch.ush, строка 229 · function

```
float EvalTileQuadAt(float2 texcoord,float2 invTileSize,in out float2 tileQuad)
```

AST · строки 229–256

```
231 Объявляет — float tileQuadCase = 1;
232 Записывает в tileQuad значение 0
233 Объявляет — float2 halfTexelUV = 0.5 * invTileSize;
236 Если (texcoord.x < halfTexelUV.x)
237   Записывает в tileQuad.x значение -1
238 Иначе
238   Если (texcoord.x > (1.0 - halfTexelUV.x))
239     Записывает в tileQuad.x значение +1
240   Иначе
241     Записывает в tileQuadCase значение 0
244 Если (texcoord.y < halfTexelUV.y)
246   Записывает в tileQuad.y значение -1
247   Обновляет tileQuadCase операцией += с 2
249 Иначе
249   Если (texcoord.y > (1.0 - halfTexelUV.y))
251     Записывает в tileQuad.y значение +1
252     Обновляет tileQuadCase операцией += с 2
255 Возвращает tileQuadCase
```

<a id="sym-817000"></a>

## ToPivotInBlob

Plugins/TextureGraph/Shaders/TiledFetch_Combined.ush, строка 13 · function

```
void ToPivotInBlob(inout float2 pivot)
```

AST · строки 13–26

```
15 Объявляет — float tileWidth = TileInfo_TileWidth;
16 Объявляет — float tileHeight = TileInfo_TileHeight;
17 Объявляет — float startTileX = TileInfo_TileX * tileWidth;
18 Объявляет — float startTileY = TileInfo_TileY * tileHeight;
19 Объявляет — float middleX = (TileInfo_TileCountX * tileWidth) * pivot.x;
20 Объявляет — float middleY = (TileInfo_TileCountY * tileHeight) * pivot.y;
21 Объявляет — float pivotx = ((middleX - startTileX) / tileWidth);
22 Объявляет — float pivoty = ((middleY - startTileY) / tileHeight);
23 Объявляет — float2 scaleFactor = float2(1.0f / TileInfo_TileCountX, 1.0f /TileInfo_TileCountY);
25 Записывает в pivot значение float2(pivotx, pivoty)
```

