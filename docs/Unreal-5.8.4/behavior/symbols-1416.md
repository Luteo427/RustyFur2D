# Записи 1415001–1416000

[По модулям](README.md) · [Предыдущий том](symbols-1415.md) · [Следующий том](symbols-1417.md)

<a id="sym-1415001"></a>

## GeometryCollection::Facades::FTetrahedralFacade::Intersection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralFacade.h, строка 67 · prototype

```
bool GeometryCollection::Facades::FTetrahedralFacade::Intersection(const TConstArrayView<Chaos::Softs::FSolverVec3> & SamplePositions,const TConstArrayView<Chaos::Softs::FSolverVec3> & TetarhedronPositions,TArray<TetrahedralParticleEmbedding> & OutIntersections) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399888)

Комментарий исходника

```
Barycentric intersections with Tetarhedron
```

<a id="sym-1415002"></a>

## GeometryCollection::Facades::FTetrahedralMetrics::FTetrahedralMetrics

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralMetricsFacade.h, строка 22 · prototype

```
GeometryCollection::Facades::FTetrahedralMetrics::FTetrahedralMetrics(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399890)

<a id="sym-1415003"></a>

## GeometryCollection::Facades::FTetrahedralMetrics::FTetrahedralMetrics

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralMetricsFacade.h, строка 23 · prototype

```
GeometryCollection::Facades::FTetrahedralMetrics::FTetrahedralMetrics(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399891)

<a id="sym-1415004"></a>

## GeometryCollection::Facades::FTetrahedralMetrics::~FTetrahedralMetrics

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralMetricsFacade.h, строка 24 · prototype

```
GeometryCollection::Facades::FTetrahedralMetrics::~FTetrahedralMetrics()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399892)

<a id="sym-1415005"></a>

## GeometryCollection::Facades::FTetrahedralMetrics::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralMetricsFacade.h, строка 26 · prototype

```
void GeometryCollection::Facades::FTetrahedralMetrics::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399893)

<a id="sym-1415006"></a>

## GeometryCollection::Facades::FTetrahedralMetrics::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralMetricsFacade.h, строка 27 · function

```
bool GeometryCollection::Facades::FTetrahedralMetrics::IsConst() const
```

Возвращает результат SignedVolumeAttribute.IsConst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает SignedVolumeAttribute.IsConst()
```

<a id="sym-1415007"></a>

## GeometryCollection::Facades::FTetrahedralMetrics::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralMetricsFacade.h, строка 28 · prototype

```
bool GeometryCollection::Facades::FTetrahedralMetrics::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399894)

<a id="sym-1415008"></a>

## GeometryCollection::Facades::FTetrahedralMetrics::GetSignedVolumeRO

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralMetricsFacade.h, строка 30 · function

```
const TManagedArrayAccessor<float> & GeometryCollection::Facades::FTetrahedralMetrics::GetSignedVolumeRO() const
```

Границы Ctags · строки 30–30

```
30 Возвращает SignedVolumeAttribute
```

<a id="sym-1415009"></a>

## GeometryCollection::Facades::FTetrahedralMetrics::GetSignedVolume

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralMetricsFacade.h, строка 31 · function

```
TManagedArrayAccessor<float> & GeometryCollection::Facades::FTetrahedralMetrics::GetSignedVolume()
```

Границы Ctags · строки 31–31

```
31 Вызывает check(!IsConst())
31 Возвращает SignedVolumeAttribute
```

<a id="sym-1415010"></a>

## GeometryCollection::Facades::FTetrahedralMetrics::GetAspectRatioRO

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralMetricsFacade.h, строка 33 · function

```
const TManagedArrayAccessor<float> & GeometryCollection::Facades::FTetrahedralMetrics::GetAspectRatioRO() const
```

Границы Ctags · строки 33–33

```
33 Возвращает AspectRatioAttribute
```

<a id="sym-1415011"></a>

## GeometryCollection::Facades::FTetrahedralMetrics::GetAspectRatio

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralMetricsFacade.h, строка 34 · function

```
TManagedArrayAccessor<float> & GeometryCollection::Facades::FTetrahedralMetrics::GetAspectRatio()
```

Границы Ctags · строки 34–34

```
34 Вызывает check(!IsConst())
34 Возвращает AspectRatioAttribute
```

<a id="sym-1415012"></a>

## GeometryCollection::Facades::FTetrahedralSkeletalBindings::FTetrahedralSkeletalBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralSkeletalBindingsFacade.h, строка 37 · prototype

```
GeometryCollection::Facades::FTetrahedralSkeletalBindings::FTetrahedralSkeletalBindings(FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399895)

Комментарий исходника

```
FSelectionFacade Constuctor
@param VertixDependencyGroup : GroupName the index attribute is dependent on.
```

<a id="sym-1415013"></a>

## GeometryCollection::Facades::FTetrahedralSkeletalBindings::FTetrahedralSkeletalBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralSkeletalBindingsFacade.h, строка 38 · prototype

```
GeometryCollection::Facades::FTetrahedralSkeletalBindings::FTetrahedralSkeletalBindings(const FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399896)

<a id="sym-1415014"></a>

## GeometryCollection::Facades::FTetrahedralSkeletalBindings::~FTetrahedralSkeletalBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralSkeletalBindingsFacade.h, строка 39 · prototype

```
GeometryCollection::Facades::FTetrahedralSkeletalBindings::~FTetrahedralSkeletalBindings()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399897)

<a id="sym-1415015"></a>

## GeometryCollection::Facades::FTetrahedralSkeletalBindings::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralSkeletalBindingsFacade.h, строка 44 · prototype

```
void GeometryCollection::Facades::FTetrahedralSkeletalBindings::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399898)

Комментарий исходника

```
Create the facade schema.
```

<a id="sym-1415016"></a>

## GeometryCollection::Facades::FTetrahedralSkeletalBindings::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralSkeletalBindingsFacade.h, строка 47 · function

```
bool GeometryCollection::Facades::FTetrahedralSkeletalBindings::IsConst() const
```

Возвращает результат MeshIdAttribute.IsConst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает MeshIdAttribute.IsConst()
```

<a id="sym-1415017"></a>

## GeometryCollection::Facades::FTetrahedralSkeletalBindings::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralSkeletalBindingsFacade.h, строка 53 · prototype

```
bool GeometryCollection::Facades::FTetrahedralSkeletalBindings::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399899)

Комментарий исходника

```
Returns \c true if the Facade defined on the collection, and is initialized to
a valid bindings group.
```

<a id="sym-1415018"></a>

## GeometryCollection::Facades::FTetrahedralSkeletalBindings::GenerateMeshGroupName

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralSkeletalBindingsFacade.h, строка 58 · prototype

```
FString GeometryCollection::Facades::FTetrahedralSkeletalBindings::GenerateMeshGroupName(const int32 TetMeshIdx,const FName & SkeletalMeshName,const int32 LOD=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399900)

Комментарий исходника

```

API
```

<a id="sym-1415019"></a>

## GeometryCollection::Facades::FTetrahedralSkeletalBindings::SetBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralSkeletalBindingsFacade.h, строка 59 · prototype

```
void GeometryCollection::Facades::FTetrahedralSkeletalBindings::SetBindings(const FString & InMeshGroupIndex,const TArray<int32> & InTetrahedronIndex,const TArray<FVector4f> & WeightsIn,const TArray<int32> & InSkeletalIndex)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399901)

<a id="sym-1415020"></a>

## GeometryCollection::Facades::FTetrahedralSkeletalBindings::CalculateBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralSkeletalBindingsFacade.h, строка 62 · prototype

```
bool GeometryCollection::Facades::FTetrahedralSkeletalBindings::CalculateBindings(const FString & InKey,const TArray<FVector3f> & InVertices,TArray<FVector> & OutPosition,TArray<bool> * OutInfluence=nullptr) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399902)

Комментарий исходника

```
Returns \c false if bindings data was not found, or there was another error; \c true otherwise.
```

<a id="sym-1415021"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::FCollectionTransformFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 17 · prototype

```
GeometryCollection::Facades::FCollectionTransformFacade::FCollectionTransformFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399904)

<a id="sym-1415022"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::FCollectionTransformFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 18 · prototype

```
GeometryCollection::Facades::FCollectionTransformFacade::FCollectionTransformFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399905)

<a id="sym-1415023"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 21 · function

```
void GeometryCollection::Facades::FCollectionTransformFacade::DefineSchema()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1415024"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 24 · prototype

```
bool GeometryCollection::Facades::FCollectionTransformFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399906)

Комментарий исходника

```
Valid if parent and children arrays are available
```

<a id="sym-1415025"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 27 · function

```
bool GeometryCollection::Facades::FCollectionTransformFacade::IsConst() const
```

Возвращает результат ParentAttribute.IsConst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает ParentAttribute.IsConst()
```

<a id="sym-1415026"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::Num

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 30 · prototype

```
int32 GeometryCollection::Facades::FCollectionTransformFacade::Num() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399907)

Комментарий исходника

```
Get the number of transforms
```

<a id="sym-1415027"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::GetRootIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 34 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformFacade::GetRootIndices() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399911)

Комментарий исходника

```
Gets the root index
```

<a id="sym-1415028"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::GetRootTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 37 · prototype

```
FTransform GeometryCollection::Facades::FCollectionTransformFacade::GetRootTransform() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399912)

Комментарий исходника

```
Gets the main root transform
```

<a id="sym-1415029"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::GetParents

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 42 · function

```
const TManagedArray<int32> * GeometryCollection::Facades::FCollectionTransformFacade::GetParents() const
```

Возвращает результат ParentAttribute.Find без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает ParentAttribute.Find()
```

<a id="sym-1415030"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::FindChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 47 · function

```
const TManagedArray<TSet<int32>> * GeometryCollection::Facades::FCollectionTransformFacade::FindChildren() const
```

Возвращает результат ChildrenAttribute.Find без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает ChildrenAttribute.Find()
```

<a id="sym-1415031"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::FindTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 52 · function

```
const TManagedArray<FTransform3f> * GeometryCollection::Facades::FCollectionTransformFacade::FindTransforms() const
```

Возвращает результат TransformAttribute.Find без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает TransformAttribute.Find()
```

<a id="sym-1415032"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::FindBoneNames

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 57 · function

```
const TManagedArray<FString> * GeometryCollection::Facades::FCollectionTransformFacade::FindBoneNames() const
```

Возвращает результат BoneNameAttribute.Find без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает BoneNameAttribute.Find()
```

<a id="sym-1415033"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::ComputeCollectionSpaceTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 63 · prototype

```
TArray<FTransform> GeometryCollection::Facades::FCollectionTransformFacade::ComputeCollectionSpaceTransforms() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399913)

Комментарий исходника

```
Returns array of transforms for transforming from bone space to collection space
Vertex(inCollectionSpace) = TransformComputed.TransformPosition(Vertex(inBoneSpace))
```

<a id="sym-1415034"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::ComputeCollectionSpaceTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 69 · prototype

```
FTransform GeometryCollection::Facades::FCollectionTransformFacade::ComputeCollectionSpaceTransform(int32 BoneIdx) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399914)

Комментарий исходника

```
Returns the transform for transforming from bone space to collection space for specified bone
Vertex(inCollectionSpace) = TransformComputed.TransformPosition(Vertex(inBoneSpace))
```

<a id="sym-1415035"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::SetPivot

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 72 · prototype

```
void GeometryCollection::Facades::FCollectionTransformFacade::SetPivot(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399915)

Комментарий исходника

```
Transforms the pivot of a collection
```

<a id="sym-1415036"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::Transform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 75 · prototype

```
void GeometryCollection::Facades::FCollectionTransformFacade::Transform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399916)

Комментарий исходника

```
Transforms collection
```

<a id="sym-1415037"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::Transform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 78 · prototype

```
void GeometryCollection::Facades::FCollectionTransformFacade::Transform(const FTransform & InTransform,const TArray<int32> & InSelection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399917)

Комментарий исходника

```
Transforms selected bones in the collection
```

<a id="sym-1415038"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::HasBoneNameAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 81 · prototype

```
bool GeometryCollection::Facades::FCollectionTransformFacade::HasBoneNameAttribute() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399908)

Комментарий исходника

```
Check if the facade has the bone name attribute.
```

<a id="sym-1415039"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::BoneName

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 84 · prototype

```
FString GeometryCollection::Facades::FCollectionTransformFacade::BoneName(int32 Index) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399909)

Комментарий исходника

```
Get a bone name from the index if the facade has the attribute defined.
```

<a id="sym-1415040"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::BoneNameIndexMap

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 87 · prototype

```
TMap<FString,int32> GeometryCollection::Facades::FCollectionTransformFacade::BoneNameIndexMap() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399910)

Комментарий исходника

```
Get a TMap from bone name to bone index if the facade has the attribute defined.
```

<a id="sym-1415041"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::BuildMatrix

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 90 · prototype

```
FMatrix GeometryCollection::Facades::FCollectionTransformFacade::BuildMatrix(const FVector & Translate,const uint8 RotationOrder,const FVector & Rotate,const FVector & Scale,const FVector & Shear,const float UniformScale,const FVector & RotatePivot,const FVector & ScalePivot,const bool InvertTransformation)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399919)

Комментарий исходника

```
Builds a FMatrix from all the components
```

<a id="sym-1415042"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::BuildTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 101 · prototype

```
FTransform GeometryCollection::Facades::FCollectionTransformFacade::BuildTransform(const FVector & Translate,const uint8 RotationOrder,const FVector & Rotate,const FVector & Scale,const float UniformScale,const FVector & RotatePivot,const FVector & ScalePivot,const bool InvertTransformation)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399920)

Комментарий исходника

```
Builds a FTransform from all the components
```

<a id="sym-1415043"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::SetBoneTransformToIdentity

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 111 · prototype

```
void GeometryCollection::Facades::FCollectionTransformFacade::SetBoneTransformToIdentity(int32 BoneIdx)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399921)

Комментарий исходника

```
Sets the selected bone's transform to identity
```

<a id="sym-1415044"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::HasCycle

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 114 · prototype

```
bool GeometryCollection::Facades::FCollectionTransformFacade::HasCycle(const TManagedArray<int32> & Parents,int32 Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399922)

Комментарий исходника

```
Does the transform heirarchy have a cycle
```

<a id="sym-1415045"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::HasCycle

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 117 · prototype

```
bool GeometryCollection::Facades::FCollectionTransformFacade::HasCycle(const TManagedArray<int32> & Parents,const TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399923)

Комментарий исходника

```
Does the transform heirarchy have a cycle
```

<a id="sym-1415046"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::ParentTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 120 · prototype

```
void GeometryCollection::Facades::FCollectionTransformFacade::ParentTransform(const int32 TransformIndex,const int32 ChildIndex)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399924)

Комментарий исходника

```
Parent a single transform
```

<a id="sym-1415047"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::ParentTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 123 · prototype

```
void GeometryCollection::Facades::FCollectionTransformFacade::ParentTransforms(const int32 TransformIndex,const TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399925)

Комментарий исходника

```
Parent the list of transforms to the selected index.
```

<a id="sym-1415048"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::UnparentTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 126 · prototype

```
void GeometryCollection::Facades::FCollectionTransformFacade::UnparentTransform(const int32 ChildIndex)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399926)

Комментарий исходника

```
Unparent the child index from its parent
```

<a id="sym-1415049"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::EnforceSingleRoot

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 129 · prototype

```
void GeometryCollection::Facades::FCollectionTransformFacade::EnforceSingleRoot(const FString & RootName)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399927)

Комментарий исходника

```
Adds a Identity transform and nests all roots under the new transform
```

<a id="sym-1415050"></a>

## GeometryCollection::Facades::FCollectionTransformFacade::ComputeLevelsBounds

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformFacade.h, строка 132 · prototype

```
void GeometryCollection::Facades::FCollectionTransformFacade::ComputeLevelsBounds(float & LevelsMin,float & LevelsMax)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399929)

Комментарий исходника

```
Computes the Min/Max values of the Level attribute
```

<a id="sym-1415051"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::FCollectionTransformSelectionFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 32 · prototype

```
GeometryCollection::Facades::FCollectionTransformSelectionFacade::FCollectionTransformSelectionFacade(const FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399930)

Комментарий исходника

```
FCollectionTransformSelectionFacade Constuctor
@param FManagedArrayCollection : Collection input
```

<a id="sym-1415052"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 35 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399931)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1415053"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 38 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::IsConst() const
```

Возвращает результат ParentAttribute.IsConst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает ParentAttribute.IsConst()
```

<a id="sym-1415054"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 41 · prototype

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399932)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1415055"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::IsValidBone

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 44 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::IsValidBone(const int32 Index) const
```

AST · строки 44–44

```
44 Возвращает Index >= 0 && Index < ParentAttribute.Num()
```

<a id="sym-1415056"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::IsARootBone

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 47 · prototype

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::IsARootBone(const int32 Index) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399933)

<a id="sym-1415057"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::HasSelectedAncestor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 50 · prototype

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::HasSelectedAncestor(const TArray<int32> & InSelection,const int32 Index) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399934)

<a id="sym-1415058"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::GetBonesByLevel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 53 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::GetBonesByLevel(const int32 Level,bool bOnlyClusteredOrRigid,bool bSkipFiltered) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399938)

Комментарий исходника

```
Get bones filtered by the level as they would be in the editor; i.e., the bones with level <= the target Level, but with some additional logic for filtering, etc
```

<a id="sym-1415059"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::GetBonesExactlyAtLevel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 56 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::GetBonesExactlyAtLevel(const int32 TargetLevel,bool bOnlyClusteredOrRigid) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399939)

Комментарий исходника

```
Get bones exactly at a target level. A target level of -1 will return all bones.
```

<a id="sym-1415060"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::Sanitize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 59 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::Sanitize(TArray<int32> & InSelection,bool bFavorParents=true) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399940)

<a id="sym-1415061"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::RemoveRootNodes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 62 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::RemoveRootNodes(TArray<int32> & InOutSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399935)

<a id="sym-1415062"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertSelectionToRigidNodes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 65 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertSelectionToRigidNodes(const int32 Index,TArray<int32> & InSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399943)

<a id="sym-1415063"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertSelectionToRigidNodes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 66 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertSelectionToRigidNodes(TArray<int32> & InSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399944)

<a id="sym-1415064"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::FilterSelectionBySimulationType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 69 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::FilterSelectionBySimulationType(TArray<int32> & InOutSelection,FGeometryCollection::ESimulationTypes KeepSimulationType) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399946)

Комментарий исходника

```
Keep only the bones in the selection that match the input SimulationType
```

<a id="sym-1415065"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertSelectionToClusterNodes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 72 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertSelectionToClusterNodes(TArray<int32> & InOutSelection,bool bLeaveRigidRoots=true) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399948)

Комментарий исходника

```
Replace any Embedded or Rigid transforms in InOutSelection with their parent cluster. If there is just a rigid root node selected, optionally keep it if bLeaveRigidRoot is true.
```

<a id="sym-1415066"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertEmbeddedSelectionToParents

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 74 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertEmbeddedSelectionToParents(TArray<int32> & InOutSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399945)

<a id="sym-1415067"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectRootBones

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 77 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectRootBones() const
```

Возвращает результат ParentAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает ParentAttribute.IsValid()
```

<a id="sym-1415068"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectRootBones

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 78 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectRootBones() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399949)

<a id="sym-1415069"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectNone

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 81 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectNone() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399950)

<a id="sym-1415070"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectAll

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 84 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectAll() const
```

Возвращает результат ParentAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает ParentAttribute.IsValid()
```

<a id="sym-1415071"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectAll

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 85 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectAll() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399951)

<a id="sym-1415072"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectInverse

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 88 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectInverse() const
```

Возвращает результат ParentAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает ParentAttribute.IsValid()
```

<a id="sym-1415073"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectInverse

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 89 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectInverse(TArray<int32> & InOutSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399952)

<a id="sym-1415074"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectRandom

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 92 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectRandom() const
```

Возвращает результат ParentAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает ParentAttribute.IsValid()
```

<a id="sym-1415075"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectRandom

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 93 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectRandom(bool bDeterministic,int32 RandomSeed,float RandomThresholdVal) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399953)

<a id="sym-1415076"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectRandom

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 94 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectRandom(const int32 NumElems,const bool bDeterministic,const int32 RandomSeed,const float RandomThresholdVal) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399954)

<a id="sym-1415077"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectLeaf

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 97 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectLeaf() const
```

Возвращает результат SimulationTypeAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает SimulationTypeAttribute.IsValid()
```

<a id="sym-1415078"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectLeaf

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 98 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectLeaf() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399955)

<a id="sym-1415079"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectCluster

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 101 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectCluster() const
```

Возвращает результат SimulationTypeAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает SimulationTypeAttribute.IsValid()
```

<a id="sym-1415080"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectCluster

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 102 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectCluster() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399956)

<a id="sym-1415081"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectContact

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 105 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectContact() const
```

AST · строки 105–105

```
105 Возвращает ParentAttribute.IsValid() && LevelAttribute.IsValid() && SimulationTypeAttribute.IsValid()
```

<a id="sym-1415082"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectContact

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 106 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectContact(TArray<int32> & InOutSelection,bool bIncludeNeighborsInParentLevels=true) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399957)

<a id="sym-1415083"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 109 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectParent() const
```

Возвращает результат ParentAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает ParentAttribute.IsValid()
```

<a id="sym-1415084"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 110 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectParent(TArray<int32> & InOutSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399959)

<a id="sym-1415085"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 113 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectChildren() const
```

Возвращает результат ChildrenAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает ChildrenAttribute.IsValid()
```

<a id="sym-1415086"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 114 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectChildren(TArray<int32> & InOutSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399960)

<a id="sym-1415087"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectSiblings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 117 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectSiblings() const
```

AST · строки 117–117

```
117 Возвращает ParentAttribute.IsValid() && ChildrenAttribute.IsValid()
```

<a id="sym-1415088"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectSiblings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 118 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectSiblings(TArray<int32> & InOutSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399961)

<a id="sym-1415089"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectLevel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 121 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectLevel() const
```

AST · строки 121–121

```
121 Возвращает ParentAttribute.IsValid() && LevelAttribute.IsValid()
```

<a id="sym-1415090"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectLevel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 122 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectLevel(TArray<int32> & InOutSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399962)

<a id="sym-1415091"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectByPercentage

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 125 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectByPercentage(TArray<int32> & InOutSelection,int32 Percentage,bool Deterministic,int32 RandomSeed)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399964)

<a id="sym-1415092"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectBySize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 128 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectBySize(float SizeMin,float SizeMax,bool bInclusive,bool bInsideRange,bool bUseRelativeSize=true) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399965)

Комментарий исходника

```
Select transforms by their Size or Relative Size
```

<a id="sym-1415093"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectByVolume

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 131 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectByVolume(float VolumeMin,float VolumeMax,bool bInclusive,bool bInsideRange) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399966)

<a id="sym-1415094"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::GetClusteredSelections

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 134 · prototype

```
TMap<int32,TArray<int32>> GeometryCollection::Facades::FCollectionTransformSelectionFacade::GetClusteredSelections(const TArray<int32> & InSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399967)

Комментарий исходника

```
Return a map from parent of bone to the selected bones with that parent
```

<a id="sym-1415095"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInTransformedBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 140 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInTransformedBox(const FBox & InBox,const FTransform & InBoxTransform,TArray<bool> & OutVertexSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399968)

Комментарий исходника

```
Fill an array of bool that contains whether or not a vertex is contained in a transformed box
The transformed box must be in collection space
```

<a id="sym-1415096"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInTransformedBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 141 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInTransformedBox(const FBox & InBox,const FTransform & InBoxTransform,TBitArray<> & OutVertexSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399969)

<a id="sym-1415097"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 147 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInSphere(const FSphere & InSphere,TArray<bool> & OutVertexSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399970)

Комментарий исходника

```
Fill an array of bool that contains whether or not a vertex is contained in a sphere
The sphere must be in collection space
```

<a id="sym-1415098"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 148 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInSphere(const FSphere & InSphere,TBitArray<> & OutVertexSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399971)

<a id="sym-1415099"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesOnPlaneSide

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 154 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesOnPlaneSide(const FPlane & InPlane,bool bUsePositiveSide,TArray<bool> & OutVertexSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399972)

Комментарий исходника

```
Fill an array of bool that contains whether or not a vertex is on a specific side of a plane 
The plane must be defined in collection space
```

<a id="sym-1415100"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesOnPlaneSide

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 155 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesOnPlaneSide(const FPlane & InPlane,bool bUsePositiveSide,TBitArray<> & OutVertexSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399973)

<a id="sym-1415101"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectVerticesInBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 160 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectVerticesInBox() const
```

Возвращает результат ParentAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает ParentAttribute.IsValid()
```

<a id="sym-1415102"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 161 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInBox(const FBox & InBox,const FTransform & InBoxTransform,bool bAllVerticesInBox) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399974)

<a id="sym-1415103"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectCentroidInBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 166 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectCentroidInBox() const
```

Возвращает результат ParentAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает ParentAttribute.IsValid()
```

<a id="sym-1415104"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectCentroidInBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 167 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectCentroidInBox(const FBox & InBox,const FTransform & InBoxTransform) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399975)

<a id="sym-1415105"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectBoundingBoxInBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 172 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectBoundingBoxInBox() const
```

Возвращает результат ParentAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает ParentAttribute.IsValid()
```

<a id="sym-1415106"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectBoundingBoxInBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 173 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectBoundingBoxInBox(const FBox & InBox,const FTransform & InBoxTransform) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399976)

<a id="sym-1415107"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectVerticesInSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 178 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectVerticesInSphere() const
```

Возвращает результат ParentAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает ParentAttribute.IsValid()
```

<a id="sym-1415108"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 179 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectVerticesInSphere(const FSphere & InSphere,const FTransform & InSphereTransform,bool bAllVerticesInSphere) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399977)

<a id="sym-1415109"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectBoundingBoxInSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 184 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectBoundingBoxInSphere() const
```

Возвращает результат ParentAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает ParentAttribute.IsValid()
```

<a id="sym-1415110"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectBoundingBoxInSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 185 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectBoundingBoxInSphere(const FSphere & InSphere,const FTransform & InSphereTransform) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399979)

<a id="sym-1415111"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectCentroidInSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 190 · function

```
bool GeometryCollection::Facades::FCollectionTransformSelectionFacade::CanSelectCentroidInSphere() const
```

Возвращает результат ParentAttribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает ParentAttribute.IsValid()
```

<a id="sym-1415112"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectCentroidInSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 191 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectCentroidInSphere(const FSphere & InSphere,const FTransform & InSphereTransform) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399978)

<a id="sym-1415113"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectByFloatAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 201 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectByFloatAttribute(FString GroupName,FString AttrName,float Min,float Max,bool bInclusive,bool bInsideRange) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399980)

Комментарий исходника

```
Select by a float attribute in the collection, it can be any existing float attribute specified by GroupName/AttrName
```

<a id="sym-1415114"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectByIntAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 206 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::SelectByIntAttribute(FString GroupName,FString AttrName,int32 Min,int32 Max,bool bInclusive,bool bInsideRange) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399981)

Комментарий исходника

```
Select by an int attribute in the collection, it can be any existing int attribute specified by GroupName/AttrName
```

<a id="sym-1415115"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertVertexSelectionToTransformSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 211 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertVertexSelectionToTransformSelection(const TArray<int32> & InVertexSelection,bool bAllElementsMustBeSelected) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399982)

Комментарий исходника

```
Convert a VertexSelection to a TransformSelection, if bAllElementsMustBeSelected is true then all vertices of a transform must be selected for the transform to be selected
```

<a id="sym-1415116"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertFaceSelectionToTransformSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 216 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertFaceSelectionToTransformSelection(const TArray<int32> & InFaceSelection,bool bAllElementsMustBeSelected) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399983)

Комментарий исходника

```
Convert a FaceSelection to a TransformSelection, if bAllElementsMustBeSelected is true then all faces of a transform must be selected for the transform to be selected
```

<a id="sym-1415117"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertVertexSelectionToFaceSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 221 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertVertexSelectionToFaceSelection(const TArray<int32> & InVertexSelection,bool bAllElementsMustBeSelected) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399984)

Комментарий исходника

```
Convert a VertexSelection to a FaceSelection, if bAllElementsMustBeSelected is true then all vertices of a face must be selectod for the face to be selected
```

<a id="sym-1415118"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertTransformSelectionToFaceSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 226 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertTransformSelectionToFaceSelection(const TArray<int32> & InTransformSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399986)

Комментарий исходника

```
Convert a TransformSelection to a FaceSelection
```

<a id="sym-1415119"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertFaceSelectionToVertexSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 231 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertFaceSelectionToVertexSelection(const TArray<int32> & InFaceSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399987)

Комментарий исходника

```
Convert a FaceSelection to a VertexSelection
```

<a id="sym-1415120"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertTransformSelectionToVertexSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 236 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertTransformSelectionToVertexSelection(const TArray<int32> & InTransformSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399988)

Комментарий исходника

```
Convert a TransformSelection to a VertexSelection
```

<a id="sym-1415121"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertTransformSelectionToGeometrySelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 241 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertTransformSelectionToGeometrySelection(const TArray<int32> & InTransformSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399989)

Комментарий исходника

```
Convert a TransformSelection to a GeometrySelection
```

<a id="sym-1415122"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertGeometrySelectionToTransformSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 246 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertGeometrySelectionToTransformSelection(const TArray<int32> & InGeometrySelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399990)

Комментарий исходника

```
Convert a GeometrySelection to a TransformSelection
```

<a id="sym-1415123"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertGeometrySelectionToFaceSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 251 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertGeometrySelectionToFaceSelection(const TArray<int32> & InGeometrySelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399991)

Комментарий исходника

```
Convert a GeometrySelection to a FaceSelection
```

<a id="sym-1415124"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertGeometrySelectionToVertexSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 256 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertGeometrySelectionToVertexSelection(const TArray<int32> & InGeometrySelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399992)

Комментарий исходника

```
Convert a GeometrySelection to a VertexSelection
```

<a id="sym-1415125"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertFaceSelectionToGeometrySelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 261 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertFaceSelectionToGeometrySelection(const TArray<int32> & InFaceSelection,bool bAllElementsMustBeSelected) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399993)

Комментарий исходника

```
Convert a FaceSelection to a GeometrySelection
```

<a id="sym-1415126"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertVertexSelectionToGeometrySelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 266 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertVertexSelectionToGeometrySelection(const TArray<int32> & InVertexSelection,bool bAllElementsMustBeSelected) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399994)

Комментарий исходника

```
Convert a VertexSelection to a GeometrySelection
```

<a id="sym-1415127"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertTransformSelectionToCurveSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 271 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertTransformSelectionToCurveSelection(const TArray<int32> & InTransformSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399995)

Комментарий исходника

```
Convert a TransformSelection to a CurveSelection
```

<a id="sym-1415128"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertGeometrySelectionToCurveSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 276 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertGeometrySelectionToCurveSelection(const TArray<int32> & InGeometrySelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399996)

Комментарий исходника

```
Convert a GeometrySelection to a CurveSelection
```

<a id="sym-1415129"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertVertexSelectionToCurveSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 281 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertVertexSelectionToCurveSelection(const TArray<int32> & InVertexSelection,bool bAllElementsMustBeSelected) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399998)

Комментарий исходника

```
Convert a VertexSelection to a CurveSelection
```

<a id="sym-1415130"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertVertexSelectionToCurveSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 282 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertVertexSelectionToCurveSelection(const TBitArray<> & InVertexSelection,bool bAllElementsMustBeSelected,TBitArray<> & OutCurveSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399999)

<a id="sym-1415131"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertFaceSelectionToCurveSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 287 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertFaceSelectionToCurveSelection(const TArray<int32> & InFaceSelection,bool bAllElementsMustBeSelected) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399997)

Комментарий исходника

```
Convert a FaceSelection to a CurveSelection
```

<a id="sym-1415132"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertCurveSelectionToVertexSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 292 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertCurveSelectionToVertexSelection(const TArray<int32> & InCurveSelection) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1400000)

Комментарий исходника

```
Convert a CurveSelection to a VertexSelection
```

<a id="sym-1415133"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertCurveSelectionToFaceSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 297 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertCurveSelectionToFaceSelection(const TArray<int32> & InCurveSelection) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400001)

Комментарий исходника

```
Convert a CurveSelection to a FaceSelection
```

<a id="sym-1415134"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertCurveSelectionToGeometrySelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 302 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertCurveSelectionToGeometrySelection(const TArray<int32> & InCurveSelection,bool bAllElementsMustBeSelected) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400002)

Комментарий исходника

```
Convert a CurveSelection to a GeometrySelection
```

<a id="sym-1415135"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertCurveSelectionToTransformSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 307 · prototype

```
TArray<int32> GeometryCollection::Facades::FCollectionTransformSelectionFacade::ConvertCurveSelectionToTransformSelection(const TArray<int32> & InCurveSelection,bool bAllElementsMustBeSelected) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400003)

Комментарий исходника

```
Convert a CurveSelection to a TransformSelection
```

<a id="sym-1415136"></a>

## GeometryCollection::Facades::FCollectionTransformSelectionFacade::GetVertexToFaceIndicesArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSelectionFacade.h, строка 312 · prototype

```
void GeometryCollection::Facades::FCollectionTransformSelectionFacade::GetVertexToFaceIndicesArray(TArray<TArray<int32>> & VertexToFaceIndices) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399985)

Комментарий исходника

```
Compute and return VertexToFaceIndices array
```

<a id="sym-1415137"></a>

## GeometryCollection::Facades::FTransformSource::FTransformSource

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSourceFacade.h, строка 48 · prototype

```
GeometryCollection::Facades::FTransformSource::FTransformSource(FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400004)

Комментарий исходника

```
FSelectionFacade Constuctor
@param VertixDependencyGroup : GroupName the index attribute is dependent on.
```

<a id="sym-1415138"></a>

## GeometryCollection::Facades::FTransformSource::FTransformSource

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSourceFacade.h, строка 49 · prototype

```
GeometryCollection::Facades::FTransformSource::FTransformSource(const FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400005)

<a id="sym-1415139"></a>

## GeometryCollection::Facades::FTransformSource::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSourceFacade.h, строка 52 · prototype

```
void GeometryCollection::Facades::FTransformSource::DefineSchema()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400006)

Комментарий исходника

```
Create the facade.
```

<a id="sym-1415140"></a>

## GeometryCollection::Facades::FTransformSource::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSourceFacade.h, строка 55 · function

```
bool GeometryCollection::Facades::FTransformSource::IsConst() const
```

Возвращает результат SourceNameAttribute.IsConst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает SourceNameAttribute.IsConst()
```

<a id="sym-1415141"></a>

## GeometryCollection::Facades::FTransformSource::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSourceFacade.h, строка 58 · prototype

```
bool GeometryCollection::Facades::FTransformSource::IsValid() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400007)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1415142"></a>

## GeometryCollection::Facades::FTransformSource::AddTransformSource

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSourceFacade.h, строка 67 · prototype

```
void GeometryCollection::Facades::FTransformSource::AddTransformSource(const FString & Name,const FString & Guid,const TSet<int32> & Roots,const FString & SKMName=FString ())
```

[Разбор связанной реализации](symbols-1401.md#sym-1400008)

Комментарий исходника

```
Add a transform root mapping.
@param Name : Name of the owner of the transform set.
@param Guid : Guid of the owner of the transform set.
@param Roots : Root indices of the transform set.
@param SKMName : Name of the skeletal mesh owner of the transform set.
```

<a id="sym-1415143"></a>

## GeometryCollection::Facades::FTransformSource::GetTransformSource

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTransformSourceFacade.h, строка 74 · prototype

```
TSet<int32> GeometryCollection::Facades::FTransformSource::GetTransformSource(const FString & Name,const FString & Guid,const FString & SKMName=FString ()) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400009)

Комментарий исходника

```
Query for root indices.  
@param Name : Name of the owner of the transform set.  
@param Guid : Guid of the owner of the transform set.
```

<a id="sym-1415144"></a>

## GeometryCollection::UV::HasValidUVs

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 24 · prototype

```
bool GeometryCollection::UV::HasValidUVs(const FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400010)

<a id="sym-1415145"></a>

## GeometryCollection::UV::SetNumUVLayers

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 25 · prototype

```
bool GeometryCollection::UV::SetNumUVLayers(FManagedArrayCollection & Collection,int32 NumUVs)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400012)

<a id="sym-1415146"></a>

## GeometryCollection::UV::GetNumUVLayers

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 26 · prototype

```
int32 GeometryCollection::UV::GetNumUVLayers(const FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400013)

<a id="sym-1415147"></a>

## GeometryCollection::UV::DefineUVSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 28 · prototype

```
void GeometryCollection::UV::DefineUVSchema(FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400011)

<a id="sym-1415148"></a>

## GeometryCollection::UV::FindUVLayer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 30 · function

```
const TManagedArray<FVector2f> * GeometryCollection::UV::FindUVLayer(const FManagedArrayCollection & Collection,int32 UVLayer)
```

AST · строки 30–33

```
32 Возвращает Collection.FindAttributeTyped<FVector2f>(UVLayerNames[UVLayer], VerticesGroupName)
```

<a id="sym-1415149"></a>

## GeometryCollection::UV::FindUVLayer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 34 · function

```
TManagedArray<FVector2f> * GeometryCollection::UV::FindUVLayer(FManagedArrayCollection & Collection,int32 UVLayer)
```

AST · строки 34–37

```
36 Возвращает Collection.FindAttributeTyped<FVector2f>(UVLayerNames[UVLayer], VerticesGroupName)
```

<a id="sym-1415150"></a>

## GeometryCollection::UV::GetUVLayer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 38 · function

```
const TManagedArray<FVector2f> & GeometryCollection::UV::GetUVLayer(const FManagedArrayCollection & Collection,int32 UVLayer)
```

Границы Ctags · строки 38–42

```
40 Вызывает checkSlow(UVLayer >= 0 && UVLayer < GeometryCollectionUV::MAX_NUM_UV_CHANNELS)
41 Возвращает Collection.GetAttribute<FVector2f>(UVLayerNames[UVLayer], VerticesGroupName)
```

<a id="sym-1415151"></a>

## GeometryCollection::UV::ModifyUVLayer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 43 · function

```
TManagedArray<FVector2f> & GeometryCollection::UV::ModifyUVLayer(FManagedArrayCollection & Collection,int32 UVLayer)
```

Границы Ctags · строки 43–47

```
45 Вызывает checkSlow(UVLayer >= 0 && UVLayer < GeometryCollectionUV::MAX_NUM_UV_CHANNELS)
46 Возвращает Collection.ModifyAttribute<FVector2f>(UVLayerNames[UVLayer], VerticesGroupName)
```

<a id="sym-1415152"></a>

## GeometryCollection::UV::TArrayOfAttributesAccessor::operator []

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 54 · function

```
ManagedArrayType & GeometryCollection::UV::TArrayOfAttributesAccessor::operator [](int32 Idx) const
```

Границы Ctags · строки 54–57

```
56 Возвращает *Attributes[Idx]
```

<a id="sym-1415153"></a>

## GeometryCollection::UV::TArrayOfAttributesAccessor::Num

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 59 · function

```
int32 GeometryCollection::UV::TArrayOfAttributesAccessor::Num() const
```

Возвращает результат Attributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Attributes.Num()
```

<a id="sym-1415154"></a>

## GeometryCollection::UV::FindActiveUVLayers

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 72 · function

```
FUVLayers GeometryCollection::UV::FindActiveUVLayers(FManagedArrayCollection & Collection)
```

AST · строки 72–85

```
74 Объявляет — FUVLayers Layers;
75 Цикл — for (int32 LayerIdx = 0; LayerIdx < GeometryCollectionUV::MAX_NUM_UV_CHANNELS; ++LayerIdx)
77   Объявляет — TManagedArray<FVector2f>* Layer = Collection.FindAttributeTyped<FVector2f>(UVLayerNames[LayerIdx], VerticesGroupName);
78   Если (!Layer)
80     Выходит из ближайшего цикла или switch — break;
82   Вызывает Layers.Attributes.Add(Layer)
84 Возвращает Layers
```

<a id="sym-1415155"></a>

## GeometryCollection::UV::FindActiveUVLayers

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 90 · function

```
FConstUVLayers GeometryCollection::UV::FindActiveUVLayers(const FManagedArrayCollection & Collection)
```

AST · строки 90–103

```
92 Объявляет — FConstUVLayers Layers;
93 Цикл — for (int32 LayerIdx = 0; LayerIdx < GeometryCollectionUV::MAX_NUM_UV_CHANNELS; ++LayerIdx)
95   Объявляет — const TManagedArray<FVector2f>* Layer = Collection.FindAttributeTyped<FVector2f>(UVLayerNames[LayerIdx], VerticesGroupName);
96   Если (!Layer)
98     Выходит из ближайшего цикла или switch — break;
100   Вызывает Layers.Attributes.Add(Layer)
102 Возвращает Layers
```

<a id="sym-1415156"></a>

## GeometryCollection::UV::SetUVs

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 106 · function

```
void GeometryCollection::UV::SetUVs(FManagedArrayCollection & Collection,int32 VertexIdx,TArrayView<const FVector2f> UVs)
```

AST · строки 106–117

```
108 Цикл — for (int32 LayerIdx = 0; LayerIdx < UVs.Num(); ++LayerIdx)
110   Объявляет — TManagedArray<FVector2f>* Layer = FindUVLayer(Collection, LayerIdx);
111   Если (!ensure(Layer != nullptr))
113     Выходит из ближайшего цикла или switch — break;
115   Записывает в (*Layer)[VertexIdx] значение UVs[LayerIdx]
```

<a id="sym-1415157"></a>

## GeometryCollection::UV::MatchUVLayerCount

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 119 · function

```
void GeometryCollection::UV::MatchUVLayerCount(FManagedArrayCollection & ToCollection,const FManagedArrayCollection & FromCollection)
```

AST · строки 119–122

```
121 Вызывает SetNumUVLayers(ToCollection, GetNumUVLayers(FromCollection))
```

<a id="sym-1415158"></a>

## GeometryCollection::Facades::FCollectionUVFacade::FCollectionUVFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 130 · function

```
GeometryCollection::Facades::FCollectionUVFacade::FCollectionUVFacade(FManagedArrayCollection & InCollection)
```

AST · строки 130–131

```
130 Инициализирует — : Collection(&InCollection), ConstCollection(&InCollection)
131 Пустое тело функции.
```

<a id="sym-1415159"></a>

## GeometryCollection::Facades::FCollectionUVFacade::FCollectionUVFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 132 · function

```
GeometryCollection::Facades::FCollectionUVFacade::FCollectionUVFacade(const FManagedArrayCollection & InCollection)
```

AST · строки 132–133

```
132 Инициализирует — : Collection(nullptr), ConstCollection(&InCollection)
133 Пустое тело функции.
```

<a id="sym-1415160"></a>

## GeometryCollection::Facades::FCollectionUVFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 139 · function

```
bool GeometryCollection::Facades::FCollectionUVFacade::IsValid() const
```

Возвращает результат GeometryCollection::UV::HasValidUVs с аргументами *ConstCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает GeometryCollection::UV::HasValidUVs(*ConstCollection)
```

<a id="sym-1415161"></a>

## GeometryCollection::Facades::FCollectionUVFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 147 · function

```
void GeometryCollection::Facades::FCollectionUVFacade::DefineSchema()
```

Передаёт управление GeometryCollection::UV::DefineUVSchema с аргументами *Collection. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает GeometryCollection::UV::DefineUVSchema(*Collection)
```

<a id="sym-1415162"></a>

## GeometryCollection::Facades::FCollectionUVFacade::SetNumUVLayers

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 152 · function

```
bool GeometryCollection::Facades::FCollectionUVFacade::SetNumUVLayers(int32 UVLayers)
```

Возвращает результат GeometryCollection::UV::SetNumUVLayers с аргументами *Collection, UVLayers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает GeometryCollection::UV::SetNumUVLayers(*Collection, UVLayers)
```

<a id="sym-1415163"></a>

## GeometryCollection::Facades::FCollectionUVFacade::GetNumUVLayers

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 157 · function

```
int32 GeometryCollection::Facades::FCollectionUVFacade::GetNumUVLayers() const
```

Возвращает результат GeometryCollection::UV::GetNumUVLayers с аргументами *ConstCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает GeometryCollection::UV::GetNumUVLayers(*ConstCollection)
```

<a id="sym-1415164"></a>

## GeometryCollection::Facades::FCollectionUVFacade::GetUVLayer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 162 · function

```
const TManagedArray<FVector2f> & GeometryCollection::Facades::FCollectionUVFacade::GetUVLayer(int32 UVLayer) const
```

Возвращает результат GeometryCollection::UV::GetUVLayer с аргументами *ConstCollection, UVLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 162–165

```
164 Возвращает GeometryCollection::UV::GetUVLayer(*ConstCollection, UVLayer)
```

<a id="sym-1415165"></a>

## GeometryCollection::Facades::FCollectionUVFacade::ModifyUVLayer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 166 · function

```
TManagedArray<FVector2f> & GeometryCollection::Facades::FCollectionUVFacade::ModifyUVLayer(int32 UVLayer)
```

Возвращает результат GeometryCollection::UV::ModifyUVLayer с аргументами *Collection, UVLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 166–169

```
168 Возвращает GeometryCollection::UV::ModifyUVLayer(*Collection, UVLayer)
```

<a id="sym-1415166"></a>

## GeometryCollection::Facades::FCollectionUVFacade::FindUVLayer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 170 · function

```
const TManagedArray<FVector2f> * GeometryCollection::Facades::FCollectionUVFacade::FindUVLayer(int32 UVLayer) const
```

Возвращает результат GeometryCollection::UV::FindUVLayer с аргументами *ConstCollection, UVLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает GeometryCollection::UV::FindUVLayer(*ConstCollection, UVLayer)
```

<a id="sym-1415167"></a>

## GeometryCollection::Facades::FCollectionUVFacade::FindUVLayer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 174 · function

```
TManagedArray<FVector2f> * GeometryCollection::Facades::FCollectionUVFacade::FindUVLayer(int32 UVLayer)
```

Возвращает результат GeometryCollection::UV::FindUVLayer с аргументами *Collection, UVLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает GeometryCollection::UV::FindUVLayer(*Collection, UVLayer)
```

<a id="sym-1415168"></a>

## GeometryCollection::Facades::FCollectionUVFacade::ModifyUV

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 178 · function

```
FVector2f & GeometryCollection::Facades::FCollectionUVFacade::ModifyUV(int32 VertexIdx,int32 LayerIdx)
```

Границы Ctags · строки 178–181

```
180 Возвращает ModifyUVLayer(LayerIdx)[VertexIdx]
```

<a id="sym-1415169"></a>

## GeometryCollection::Facades::FCollectionUVFacade::GetUV

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 182 · function

```
const FVector2f & GeometryCollection::Facades::FCollectionUVFacade::GetUV(int32 VertexIdx,int32 LayerIdx) const
```

Границы Ctags · строки 182–185

```
184 Возвращает GetUVLayer(LayerIdx)[VertexIdx]
```

<a id="sym-1415170"></a>

## GeometryCollection::Facades::FCollectionUVFacade::SetUV

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 186 · function

```
void GeometryCollection::Facades::FCollectionUVFacade::SetUV(int32 VertexIdx,int32 LayerIdx,const FVector2f & UV)
```

AST · строки 186–189

```
188 Записывает в ModifyUVLayer(LayerIdx)[VertexIdx] значение UV
```

<a id="sym-1415171"></a>

## GeometryCollection::Facades::FCollectionUVFacade::FindActiveUVLayers

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 190 · function

```
GeometryCollection::UV::FUVLayers GeometryCollection::Facades::FCollectionUVFacade::FindActiveUVLayers()
```

Возвращает результат GeometryCollection::UV::FindActiveUVLayers с аргументами *Collection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает GeometryCollection::UV::FindActiveUVLayers(*Collection)
```

<a id="sym-1415172"></a>

## GeometryCollection::Facades::FCollectionUVFacade::FindActiveUVLayers

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 194 · function

```
GeometryCollection::UV::FConstUVLayers GeometryCollection::Facades::FCollectionUVFacade::FindActiveUVLayers() const
```

Возвращает результат GeometryCollection::UV::FindActiveUVLayers с аргументами *ConstCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает GeometryCollection::UV::FindActiveUVLayers(*ConstCollection)
```

<a id="sym-1415173"></a>

## GeometryCollection::Facades::FCollectionUVFacade::SetUVs

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionUVFacade.h, строка 200 · function

```
void GeometryCollection::Facades::FCollectionUVFacade::SetUVs(int32 VertexIdx,TArrayView<const FVector2f> UVs)
```

Передаёт управление GeometryCollection::UV::SetUVs с аргументами *Collection, VertexIdx, UVs. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает GeometryCollection::UV::SetUVs(*Collection, VertexIdx, UVs)
```

<a id="sym-1415174"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::FVertexBoneWeightsFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 45 · prototype

```
GeometryCollection::Facades::FVertexBoneWeightsFacade::FVertexBoneWeightsFacade(FManagedArrayCollection & InSelf,const bool bInternalWeights=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400015)

Комментарий исходника

```
FVertexBoneWeightsFacade Constuctor
```

<a id="sym-1415175"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::FVertexBoneWeightsFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 46 · prototype

```
GeometryCollection::Facades::FVertexBoneWeightsFacade::FVertexBoneWeightsFacade(const FManagedArrayCollection & InSelf,const bool bInternalWeights=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400016)

<a id="sym-1415176"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 49 · prototype

```
void GeometryCollection::Facades::FVertexBoneWeightsFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400017)

Комментарий исходника

```
Define the facade
```

<a id="sym-1415177"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 52 · function

```
bool GeometryCollection::Facades::FVertexBoneWeightsFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 52–52

```
52 Возвращает Collection == nullptr
```

<a id="sym-1415178"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 55 · prototype

```
bool GeometryCollection::Facades::FVertexBoneWeightsFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400018)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1415179"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::HasValidBoneIndicesAndWeights

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 58 · prototype

```
bool GeometryCollection::Facades::FVertexBoneWeightsFacade::HasValidBoneIndicesAndWeights() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400019)

Комментарий исходника

```
Does the collection have bone weight and indices defined?
```

<a id="sym-1415180"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::AddBoneWeightsFromKinematicBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 61 · prototype

```
void GeometryCollection::Facades::FVertexBoneWeightsFacade::AddBoneWeightsFromKinematicBindings()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400032)

Комментарий исходника

```
Add bone weight based on the kinematic bindings.
```

<a id="sym-1415181"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::AddBoneWeight

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 64 · prototype

```
void GeometryCollection::Facades::FVertexBoneWeightsFacade::AddBoneWeight(int32 VertexIndex,int32 BoneIndex,float BoneWeight)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400021)

Комментарий исходника

```
Add single bone/weight to vertex
```

<a id="sym-1415182"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::ModifyBoneWeight

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 67 · prototype

```
void GeometryCollection::Facades::FVertexBoneWeightsFacade::ModifyBoneWeight(int32 VertexIndex,const TArray<int32> & VertexBoneIndices,const TArray<float> & VertexBoneWeights)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400023)

Комментарий исходника

```
Modify bone weight based on the kinematic bindings.
```

<a id="sym-1415183"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::ModifyKinematicWeight

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 70 · prototype

```
void GeometryCollection::Facades::FVertexBoneWeightsFacade::ModifyKinematicWeight(int32 VertexIndex,const float KinematicWeight)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400022)

Комментарий исходника

```
Modify kinematic weight based
```

<a id="sym-1415184"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::SetVertexKinematic

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 73 · prototype

```
void GeometryCollection::Facades::FVertexBoneWeightsFacade::SetVertexKinematic(int32 VertexIndex,bool Value=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400024)

Комментарий исходника

```
Set vertex to be kinematic/dynamic
```

<a id="sym-1415185"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::SetVertexArrayKinematic

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 76 · prototype

```
void GeometryCollection::Facades::FVertexBoneWeightsFacade::SetVertexArrayKinematic(const TArray<int32> & VertexIndices,bool Value=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400025)

Комментарий исходника

```
Set vertex to be kinematic/dynamic
```

<a id="sym-1415186"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::IsKinematicVertex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 81 · prototype

```
bool GeometryCollection::Facades::FVertexBoneWeightsFacade::IsKinematicVertex(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400026)

Комментарий исходника

```
Return if the vertex is kinematic
Pre 5.5 we did not have per-vertex kinematic attribute. 
This supports defining kinematics without per-vertex kinematic attribute.
```

<a id="sym-1415187"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::ModifyGeometryBinding

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 84 · prototype

```
void GeometryCollection::Facades::FVertexBoneWeightsFacade::ModifyGeometryBinding(const int32 GeometryIndex,const TObjectPtr<UObject> & SkeletalMesh,const int32 GeometryLOD)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400020)

Комментарий исходника

```
Modify the geometry skelmesh and LOD.
```

<a id="sym-1415188"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::NormalizeBoneWeights

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 87 · prototype

```
void GeometryCollection::Facades::FVertexBoneWeightsFacade::NormalizeBoneWeights()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400031)

Комментарий исходника

```
Normalize bone weights
```

<a id="sym-1415189"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::NumVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 90 · function

```
int32 GeometryCollection::Facades::FVertexBoneWeightsFacade::NumVertices() const
```

Возвращает результат ConstCollection.NumElements с аргументами FGeometryCollection::VerticesGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает ConstCollection.NumElements(FGeometryCollection::VerticesGroup)
```

<a id="sym-1415190"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::NumBones

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 93 · function

```
int32 GeometryCollection::Facades::FVertexBoneWeightsFacade::NumBones() const
```

Возвращает результат ConstCollection.NumElements с аргументами FGeometryCollection::TransformGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает ConstCollection.NumElements(FGeometryCollection::TransformGroup)
```

<a id="sym-1415191"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::NumGeometry

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 96 · function

```
int32 GeometryCollection::Facades::FVertexBoneWeightsFacade::NumGeometry() const
```

Возвращает результат ConstCollection.NumElements с аргументами FGeometryCollection::GeometryGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает ConstCollection.NumElements(FGeometryCollection::GeometryGroup)
```

<a id="sym-1415192"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::FindBoneIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 99 · prototype

```
const TManagedArray<TArray<int32>> * GeometryCollection::Facades::FVertexBoneWeightsFacade::FindBoneIndices() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400027)

Комментарий исходника

```
Return the vertex bone indices from the collection. Null if not initialized.
```

<a id="sym-1415193"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::GetBoneIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 100 · prototype

```
const TManagedArray<TArray<int32>> & GeometryCollection::Facades::FVertexBoneWeightsFacade::GetBoneIndices() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400028)

<a id="sym-1415194"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::FindBoneWeights

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 103 · prototype

```
const TManagedArray<TArray<float>> * GeometryCollection::Facades::FVertexBoneWeightsFacade::FindBoneWeights() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400029)

Комментарий исходника

```
Return the vertex bone weights from the collection. Null if not initialized.
```

<a id="sym-1415195"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::GetBoneWeights

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 104 · prototype

```
const TManagedArray<TArray<float>> & GeometryCollection::Facades::FVertexBoneWeightsFacade::GetBoneWeights() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400030)

<a id="sym-1415196"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::FindKinematicWeights

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 107 · function

```
const TManagedArray<float> * GeometryCollection::Facades::FVertexBoneWeightsFacade::FindKinematicWeights() const
```

Возвращает результат KinematicWeightAttribute.Find без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает KinematicWeightAttribute.Find()
```

<a id="sym-1415197"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::GetKinematicWeights

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 108 · function

```
const TManagedArray<float> & GeometryCollection::Facades::FVertexBoneWeightsFacade::GetKinematicWeights() const
```

Возвращает результат KinematicWeightAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 108–108

```
108 Возвращает KinematicWeightAttribute.Get()
```

<a id="sym-1415198"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::FindSkeletalMeshes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 111 · function

```
const TManagedArray<TObjectPtr<UObject>> * GeometryCollection::Facades::FVertexBoneWeightsFacade::FindSkeletalMeshes() const
```

Возвращает результат SkeletalMeshAttribute.Find без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает SkeletalMeshAttribute.Find()
```

<a id="sym-1415199"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::GetSkeletalMeshes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 112 · function

```
const TManagedArray<TObjectPtr<UObject>> & GeometryCollection::Facades::FVertexBoneWeightsFacade::GetSkeletalMeshes() const
```

Возвращает результат SkeletalMeshAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–112

```
112 Возвращает SkeletalMeshAttribute.Get()
```

<a id="sym-1415200"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::FindGeomketryLODs

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 115 · function

```
const TManagedArray<int32> * GeometryCollection::Facades::FVertexBoneWeightsFacade::FindGeomketryLODs() const
```

Возвращает результат GeometryLODAttribute.Find без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает GeometryLODAttribute.Find()
```

<a id="sym-1415201"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::GetGeometryLODs

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 116 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FVertexBoneWeightsFacade::GetGeometryLODs() const
```

Возвращает результат GeometryLODAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 116–116

```
116 Возвращает GeometryLODAttribute.Get()
```

<a id="sym-1415202"></a>

## GeometryCollection::Facades::FVertexBoneWeightsFacade::GetManagedArrayCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVertexBoneWeightsFacade.h, строка 119 · function

```
const FManagedArrayCollection & GeometryCollection::Facades::FVertexBoneWeightsFacade::GetManagedArrayCollection() const
```

Границы Ctags · строки 119–119

```
119 Возвращает ConstCollection
```

<a id="sym-1415203"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::FVolumeConstraintFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 20 · prototype

```
GeometryCollection::Facades::FVolumeConstraintFacade::FVolumeConstraintFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400033)

<a id="sym-1415204"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::FVolumeConstraintFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 21 · prototype

```
GeometryCollection::Facades::FVolumeConstraintFacade::FVolumeConstraintFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400034)

<a id="sym-1415205"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::FVolumeConstraintFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 23 · prototype

```
GeometryCollection::Facades::FVolumeConstraintFacade::FVolumeConstraintFacade(FVolumeConstraintFacade &&)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415206"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 26 · prototype

```
void GeometryCollection::Facades::FVolumeConstraintFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400036)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1415207"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 29 · function

```
bool GeometryCollection::Facades::FVolumeConstraintFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 29–29

```
29 Возвращает Collection == nullptr
```

<a id="sym-1415208"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 32 · prototype

```
bool GeometryCollection::Facades::FVolumeConstraintFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400035)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1415209"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::AddVolumeConstraint

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 37 · prototype

```
int32 GeometryCollection::Facades::FVolumeConstraintFacade::AddVolumeConstraint(const FIntVector4 & NewVolumeIndex,float NewStiffness)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400037)

Комментарий исходника

```

Accessors of constraints
```

<a id="sym-1415210"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::GetVolumeIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 38 · prototype

```
FIntVector4 GeometryCollection::Facades::FVolumeConstraintFacade::GetVolumeIndex(const int32 AttributeIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400038)

<a id="sym-1415211"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::GetStiffness

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 39 · prototype

```
float GeometryCollection::Facades::FVolumeConstraintFacade::GetStiffness(const int32 AttributeIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400039)

<a id="sym-1415212"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::NumVolumeConstraints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 40 · function

```
int32 GeometryCollection::Facades::FVolumeConstraintFacade::NumVolumeConstraints() const
```

Возвращает результат VolumeIndexAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает VolumeIndexAttribute.Num()
```

<a id="sym-1415213"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::RemoveInvalidVolumeConstraint

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 43 · prototype

```
int32 GeometryCollection::Facades::FVolumeConstraintFacade::RemoveInvalidVolumeConstraint()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400040)

Комментарий исходника

```
Remove volume constraint with invalid indices
```

<a id="sym-1415214"></a>

## GeometryCollection::Facades::FVolumeConstraintFacade::RemoveVolumeConstraintBetween

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionVolumeConstraintFacade.h, строка 45 · prototype

```
int32 GeometryCollection::Facades::FVolumeConstraintFacade::RemoveVolumeConstraintBetween(TFunctionRef<bool (const int32 VertexIdx)> IsVertexGroup1,TFunctionRef<bool (const int32 VertexIdx)> IsVertexGroup2)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400041)

Комментарий исходника

```
Remove volume constraint between two groups of vertices
```

<a id="sym-1415215"></a>

## GeometryCollection::Facades::FPointsCollectionFacade::FPointsCollectionFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsCollectionFacade.h, строка 23 · prototype

```
GeometryCollection::Facades::FPointsCollectionFacade::FPointsCollectionFacade(FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400042)

Комментарий исходника

```
FPointsCollectionFacade Constuctor
```

<a id="sym-1415216"></a>

## GeometryCollection::Facades::FPointsCollectionFacade::FPointsCollectionFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsCollectionFacade.h, строка 24 · prototype

```
GeometryCollection::Facades::FPointsCollectionFacade::FPointsCollectionFacade(const FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400043)

<a id="sym-1415217"></a>

## GeometryCollection::Facades::FPointsCollectionFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsCollectionFacade.h, строка 27 · function

```
bool GeometryCollection::Facades::FPointsCollectionFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 27–27

```
27 Возвращает Collection==nullptr
```

<a id="sym-1415218"></a>

## GeometryCollection::Facades::FPointsCollectionFacade::AddPoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsCollectionFacade.h, строка 32 · prototype

```
void GeometryCollection::Facades::FPointsCollectionFacade::AddPoints(const TArray<FVector> & InPoints)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400044)

Комментарий исходника

```
Add points to the collection
```

<a id="sym-1415219"></a>

## GeometryCollection::Facades::FPointsCollectionFacade::AddPointsWithFloatAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsCollectionFacade.h, строка 33 · prototype

```
void GeometryCollection::Facades::FPointsCollectionFacade::AddPointsWithFloatAttribute(const TArray<FVector> & InPoints,const FName InAttributeName,const TArray<float> & InValues)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400045)

<a id="sym-1415220"></a>

## GeometryCollection::Facades::FPointsCollectionFacade::AddPointsWithIntAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsCollectionFacade.h, строка 34 · prototype

```
void GeometryCollection::Facades::FPointsCollectionFacade::AddPointsWithIntAttribute(const TArray<FVector> & InPoints,const FName InAttributeName,const TArray<int32> & InValues)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400046)

<a id="sym-1415221"></a>

## GeometryCollection::Facades::FPointsCollectionFacade::AddPointsWithVectorAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsCollectionFacade.h, строка 35 · prototype

```
void GeometryCollection::Facades::FPointsCollectionFacade::AddPointsWithVectorAttribute(const TArray<FVector> & InPoints,const FName InAttributeName,const TArray<FVector> & InValues)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400047)

<a id="sym-1415222"></a>

## GeometryCollection::Facades::FPointsCollectionFacade::GetPointsWithFloatAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsCollectionFacade.h, строка 37 · prototype

```
void GeometryCollection::Facades::FPointsCollectionFacade::GetPointsWithFloatAttribute(TArray<FVector> & OutPoints,const FName InAttributeName,TArray<float> & OutValues,const int32 InTransformIndex=0)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400048)

<a id="sym-1415223"></a>

## GeometryCollection::Facades::FPointsFacade::FPointsFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 41 · prototype

```
GeometryCollection::Facades::FPointsFacade::FPointsFacade(FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400049)

Комментарий исходника

```
FPointsFacade Constuctor
```

<a id="sym-1415224"></a>

## GeometryCollection::Facades::FPointsFacade::FPointsFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 42 · prototype

```
GeometryCollection::Facades::FPointsFacade::FPointsFacade(const FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400050)

<a id="sym-1415225"></a>

## GeometryCollection::Facades::FPointsFacade::FPointsFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 44 · prototype

```
GeometryCollection::Facades::FPointsFacade::FPointsFacade(const FPointsFacade &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415226"></a>

## GeometryCollection::Facades::FPointsFacade::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 45 · prototype

```
FPointsFacade & GeometryCollection::Facades::FPointsFacade::operator =(const FPointsFacade &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1415227"></a>

## GeometryCollection::Facades::FPointsFacade::GetConstCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 48 · prototype

```
const FManagedArrayCollection & GeometryCollection::Facades::FPointsFacade::GetConstCollection() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400051)

Комментарий исходника

```
Get Access to the ConstCollection
```

<a id="sym-1415228"></a>

## GeometryCollection::Facades::FPointsFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 51 · function

```
bool GeometryCollection::Facades::FPointsFacade::IsConst() const
```

Результат определяет оператор == для левого операнда MutableCollection и правого операнда nullptr.

AST · строки 51–51

```
51 Возвращает MutableCollection == nullptr
```

<a id="sym-1415229"></a>

## GeometryCollection::Facades::FPointsFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 54 · prototype

```
bool GeometryCollection::Facades::FPointsFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400052)

Комментарий исходника

```
Is the facade defined constant.
```

<a id="sym-1415230"></a>

## GeometryCollection::Facades::FPointsFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 57 · prototype

```
void GeometryCollection::Facades::FPointsFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400053)

Комментарий исходника

```
Adds neccessary group/Attribute
```

<a id="sym-1415231"></a>

## GeometryCollection::Facades::FPointsFacade::GetNumPoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 62 · prototype

```
int32 GeometryCollection::Facades::FPointsFacade::GetNumPoints() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400054)

Комментарий исходника

```
Get number of points in the collection
```

<a id="sym-1415232"></a>

## GeometryCollection::Facades::FPointsFacade::GetNumAttrs

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 67 · prototype

```
int32 GeometryCollection::Facades::FPointsFacade::GetNumAttrs() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400055)

Комментарий исходника

```
Get number of attributes on the points
```

<a id="sym-1415233"></a>

## GeometryCollection::Facades::FPointsFacade::GetAttrs

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 72 · prototype

```
TArray<FName> GeometryCollection::Facades::FPointsFacade::GetAttrs() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400056)

Комментарий исходника

```
Get list of attributes on the points
```

<a id="sym-1415234"></a>

## GeometryCollection::Facades::FPointsFacade::GetAttrsAsString

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 73 · prototype

```
FString GeometryCollection::Facades::FPointsFacade::GetAttrsAsString(bool bAddCommaSeparator=true) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400057)

<a id="sym-1415235"></a>

## GeometryCollection::Facades::FPointsFacade::AddPoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 78 · prototype

```
void GeometryCollection::Facades::FPointsFacade::AddPoints(const TArray<FVector3f> & InPoints)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400058)

Комментарий исходника

```
Add points to the collection
```

<a id="sym-1415236"></a>

## GeometryCollection::Facades::FPointsFacade::AddPoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 79 · prototype

```
void GeometryCollection::Facades::FPointsFacade::AddPoints(const TArray<FVector> & InPoints)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400059)

<a id="sym-1415237"></a>

## GeometryCollection::Facades::FPointsFacade::AddPoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 80 · prototype

```
void GeometryCollection::Facades::FPointsFacade::AddPoints(const FPointsFacade & InPointsFacade)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400060)

<a id="sym-1415238"></a>

## GeometryCollection::Facades::FPointsFacade::AppendPoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 82 · prototype

```
void GeometryCollection::Facades::FPointsFacade::AppendPoints(const TArray<FVector3f> & InPoints)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400061)

<a id="sym-1415239"></a>

## GeometryCollection::Facades::FPointsFacade::AppendPoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 83 · prototype

```
void GeometryCollection::Facades::FPointsFacade::AppendPoints(const TArray<FVector> & InPoints)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400062)

<a id="sym-1415240"></a>

## GeometryCollection::Facades::FPointsFacade::AppendPoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 84 · prototype

```
void GeometryCollection::Facades::FPointsFacade::AppendPoints(const FPointsFacade & InPointsFacade)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400063)

<a id="sym-1415241"></a>

## GeometryCollection::Facades::FPointsFacade::DeletePoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 89 · prototype

```
void GeometryCollection::Facades::FPointsFacade::DeletePoints(const TArray<int32> & InSortedDeletionList)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400064)

Комментарий исходника

```
Delete points from the collection
```

<a id="sym-1415242"></a>

## GeometryCollection::Facades::FPointsFacade::AddFloatAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 94 · prototype

```
bool GeometryCollection::Facades::FPointsFacade::AddFloatAttribute(const FName InAttribute,const TArray<float> & InValues)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400065)

Комментарий исходника

```
Add attribute to the points
```

<a id="sym-1415243"></a>

## GeometryCollection::Facades::FPointsFacade::AddBoolAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 95 · prototype

```
bool GeometryCollection::Facades::FPointsFacade::AddBoolAttribute(const FName InAttribute,const TArray<bool> & InValues)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400066)

<a id="sym-1415244"></a>

## GeometryCollection::Facades::FPointsFacade::AddBoolAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 96 · prototype

```
bool GeometryCollection::Facades::FPointsFacade::AddBoolAttribute(const FName InAttribute,const TBitArray<> & InValues)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400067)

<a id="sym-1415245"></a>

## GeometryCollection::Facades::FPointsFacade::AddIntAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 97 · prototype

```
bool GeometryCollection::Facades::FPointsFacade::AddIntAttribute(const FName InAttribute,const TArray<int32> & InValues)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400068)

<a id="sym-1415246"></a>

## GeometryCollection::Facades::FPointsFacade::AddVector2Attribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 98 · prototype

```
bool GeometryCollection::Facades::FPointsFacade::AddVector2Attribute(const FName InAttribute,const TArray<FVector2f> & InValues)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400069)

<a id="sym-1415247"></a>

## GeometryCollection::Facades::FPointsFacade::AddVector3Attribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 99 · prototype

```
bool GeometryCollection::Facades::FPointsFacade::AddVector3Attribute(const FName InAttribute,const TArray<FVector3f> & InValues)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400070)

<a id="sym-1415248"></a>

## GeometryCollection::Facades::FPointsFacade::HasAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 104 · prototype

```
bool GeometryCollection::Facades::FPointsFacade::HasAttribute(const FName & InAttribute) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400071)

Комментарий исходника

```
Check if attribute exist
```

<a id="sym-1415249"></a>

## GeometryCollection::Facades::FPointsFacade::GetAttributeType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 109 · prototype

```
EManagedArrayType GeometryCollection::Facades::FPointsFacade::GetAttributeType(const FName & InAttribute) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400072)

Комментарий исходника

```
Get attribute type
```

<a id="sym-1415250"></a>

## GeometryCollection::Facades::FPointsFacade::FilterByFloatAttributeToCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 114 · prototype

```
void GeometryCollection::Facades::FPointsFacade::FilterByFloatAttributeToCollection(const FName InAttribute,const EFilterByAttributeOperation InOperation,float InValue,float InValue2,FManagedArrayCollection & OutCollection) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400073)

Комментарий исходника

```
Filter points by a float attribute value
```

<a id="sym-1415251"></a>

## GeometryCollection::Facades::FPointsFacade::FilterByFloatAttributeToArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 115 · prototype

```
void GeometryCollection::Facades::FPointsFacade::FilterByFloatAttributeToArray(const FName InAttribute,const EFilterByAttributeOperation InOperation,float InValue,float InValue2,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400074)

<a id="sym-1415252"></a>

## GeometryCollection::Facades::FPointsFacade::FilterByFloatAttributeToSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 116 · prototype

```
void GeometryCollection::Facades::FPointsFacade::FilterByFloatAttributeToSelection(const FName InAttribute,const EFilterByAttributeOperation InOperation,float InValue,float InValue2,TArray<int32> & OutPointSelection) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400075)

<a id="sym-1415253"></a>

## GeometryCollection::Facades::FPointsFacade::GetPointsAsArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 121 · prototype

```
TArray<FVector> GeometryCollection::Facades::FPointsFacade::GetPointsAsArray() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400076)

Комментарий исходника

```
Get the points as a TArray<FVector> (it returns the point positions, all attributes will be lost)
```

<a id="sym-1415254"></a>

## GeometryCollection::Facades::FPointsFacade::GetPointsAsFloatArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 122 · prototype

```
TArray<FVector3f> GeometryCollection::Facades::FPointsFacade::GetPointsAsFloatArray() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400077)

<a id="sym-1415255"></a>

## GeometryCollection::Facades::FPointsFacade::GetFloatAttributeValues

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 127 · prototype

```
const TArray<float> & GeometryCollection::Facades::FPointsFacade::GetFloatAttributeValues(const FName InAttribute) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400078)

Комментарий исходника

```
Get the values of a specified attribute as an array
```

<a id="sym-1415256"></a>

## GeometryCollection::Facades::FPointsFacade::GetBoolAttributeValues

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 128 · prototype

```
const TBitArray<> & GeometryCollection::Facades::FPointsFacade::GetBoolAttributeValues(const FName InAttribute) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400079)

<a id="sym-1415257"></a>

## GeometryCollection::Facades::FPointsFacade::GetIntAttributeValues

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 129 · prototype

```
const TArray<int32> & GeometryCollection::Facades::FPointsFacade::GetIntAttributeValues(const FName InAttribute) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400080)

<a id="sym-1415258"></a>

## GeometryCollection::Facades::FPointsFacade::GetVector2AttributeValues

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 130 · prototype

```
const TArray<FVector2f> & GeometryCollection::Facades::FPointsFacade::GetVector2AttributeValues(const FName InAttribute) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400081)

<a id="sym-1415259"></a>

## GeometryCollection::Facades::FPointsFacade::GetVector3AttributeValues

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 131 · prototype

```
const TArray<FVector3f> & GeometryCollection::Facades::FPointsFacade::GetVector3AttributeValues(const FName InAttribute) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400082)

<a id="sym-1415260"></a>

## GeometryCollection::Facades::FPointsFacade::GetFloatAttributeValue

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 136 · prototype

```
const float GeometryCollection::Facades::FPointsFacade::GetFloatAttributeValue(const FName InAttribute,const int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400083)

Комментарий исходника

```
Get the element of a specified attribute from the array
```

<a id="sym-1415261"></a>

## GeometryCollection::Facades::FPointsFacade::GetBoolAttributeValue

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 137 · prototype

```
const bool GeometryCollection::Facades::FPointsFacade::GetBoolAttributeValue(const FName InAttribute,const int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400084)

<a id="sym-1415262"></a>

## GeometryCollection::Facades::FPointsFacade::GetIntAttributeValue

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 138 · prototype

```
const int32 GeometryCollection::Facades::FPointsFacade::GetIntAttributeValue(const FName InAttribute,const int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400085)

<a id="sym-1415263"></a>

## GeometryCollection::Facades::FPointsFacade::GetVector2AttributeValue

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 139 · prototype

```
const FVector2f GeometryCollection::Facades::FPointsFacade::GetVector2AttributeValue(const FName InAttribute,const int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400086)

<a id="sym-1415264"></a>

## GeometryCollection::Facades::FPointsFacade::GetVector3AttributeValue

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 140 · prototype

```
const FVector3f GeometryCollection::Facades::FPointsFacade::GetVector3AttributeValue(const FName InAttribute,const int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400087)

<a id="sym-1415265"></a>

## GeometryCollection::Facades::FPointsFacade::TransformPoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 145 · prototype

```
void GeometryCollection::Facades::FPointsFacade::TransformPoints(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400088)

Комментарий исходника

```
Transform points
```

<a id="sym-1415266"></a>

## GeometryCollection::Facades::FPointsFacade::GeneratePointsInBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 150 · prototype

```
bool GeometryCollection::Facades::FPointsFacade::GeneratePointsInBox(const FBox & InBox,float InPointSeparation)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400089)

Комментарий исходника

```
Generate points in an AABB
```

<a id="sym-1415267"></a>

## GeometryCollection::Facades::FPointsFacade::GeneratePointsOnPlane

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 155 · prototype

```
bool GeometryCollection::Facades::FPointsFacade::GeneratePointsOnPlane(const FBox & InBox,const int32 InPlaneOrientation,float InPointSeparation,float InOffset)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400090)

Комментарий исходника

```
Generate points in an AABB on a plane
```

<a id="sym-1415268"></a>

## GeometryCollection::Facades::FPointsFacade::GetBoundingBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 160 · prototype

```
FBox GeometryCollection::Facades::FPointsFacade::GetBoundingBox()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400091)

Комментарий исходника

```
Computes the smallest AABB for the points
```

<a id="sym-1415269"></a>

## GeometryCollection::Facades::FPointsFacade::GetBoundingSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/PointsFacade.h, строка 165 · prototype

```
FSphere GeometryCollection::Facades::FPointsFacade::GetBoundingSphere()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400092)

Комментарий исходника

```
Computes the smallest bounding sphere for the points
```

<a id="sym-1415270"></a>

## FGeometryCollection::FGeometryCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 37 · prototype

```
FGeometryCollection::FGeometryCollection(FGeometryCollectionDefaults InDefaults=FGeometryCollectionDefaults ())
```

[Разбор связанной реализации](symbols-1401.md#sym-1400095)

<a id="sym-1415271"></a>

## FGeometryCollection::~FGeometryCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 38 · prototype

```
FGeometryCollection::~FGeometryCollection()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400096)

<a id="sym-1415272"></a>

## FGeometryCollection::FGeometryCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 39 · prototype

```
FGeometryCollection::FGeometryCollection(FGeometryCollection &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415273"></a>

## FGeometryCollection::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 40 · prototype

```
FGeometryCollection & FGeometryCollection::operator =(const FGeometryCollection &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1415274"></a>

## FGeometryCollection::FGeometryCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 41 · prototype

```
FGeometryCollection::FGeometryCollection(FGeometryCollection &&)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415275"></a>

## FGeometryCollection::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 42 · prototype

```
FGeometryCollection & FGeometryCollection::operator =(FGeometryCollection &&)
```

Явное объявление · строки 42–42

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1415276"></a>

## FGeometryCollection::MANAGED_ARRAY_COLLECTION_INTERNAL

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 43 · prototype

```
FGeometryCollection::MANAGED_ARRAY_COLLECTION_INTERNAL(FGeometryCollection)
```

[Одноимённые определения макроса](macros.md#macro-1537)

<a id="sym-1415277"></a>

## FGeometryCollection::AreCollisionParticlesEnabled

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 151 · prototype

```
bool FGeometryCollection::AreCollisionParticlesEnabled()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400094)

<a id="sym-1415278"></a>

## FGeometryCollection::NewGeometryCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 156 · prototype

```
FGeometryCollection * FGeometryCollection::NewGeometryCollection(const TArray<float> & RawVertexArray,const TArray<int32> & RawIndicesArray,bool ReverseVertexOrder=true,FGeometryCollectionDefaults InDefaults=FGeometryCollectionDefaults ())
```

[Разбор связанной реализации](symbols-1401.md#sym-1400135)

Комментарий исходника

```
Create a GeometryCollection from Vertex and Indices arrays
```

<a id="sym-1415279"></a>

## FGeometryCollection::Init

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 157 · prototype

```
void FGeometryCollection::Init(FGeometryCollection * Collection,const TArray<float> & RawVertexArray,const TArray<int32> & RawIndicesArray,bool ReverseVertexOrder=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400136)

<a id="sym-1415280"></a>

## FGeometryCollection::DefineGeometrySchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 158 · prototype

```
void FGeometryCollection::DefineGeometrySchema(FManagedArrayCollection &)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400097)

<a id="sym-1415281"></a>

## FGeometryCollection::NewGeometryCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 163 · prototype

```
FGeometryCollection * FGeometryCollection::NewGeometryCollection(const TArray<float> & RawVertexArray,const TArray<int32> & RawIndicesArray,const TArray<int32> & RawBoneMapArray,const TArray<FTransform> & RawTransformArray,const TManagedArray<int32> & RawLevelArray,const TManagedArray<int32> & RawParentArray,const TManagedArray<TSet<int32>> & RawChildrenArray,const TManagedArray<int32> & RawSimulationTypeArray,const TManagedArray<int32> & RawStatusFlagsArray,FGeometryCollectionDefaults InDefaults=FGeometryCollectionDefaults ())
```

[Разбор связанной реализации](symbols-1401.md#sym-1400139)

Комментарий исходника

```
Create a GeometryCollection from Vertex, Indices, BoneMap, Transform, BoneHierarchy arrays
```

<a id="sym-1415282"></a>

## FGeometryCollection::AppendCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 177 · prototype

```
void FGeometryCollection::AppendCollection(const FGeometryCollection & InCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400101)

Комментарий исходника

```
Append a FGeometryCollection to a FGeometryCollection
```

<a id="sym-1415283"></a>

## FGeometryCollection::AppendGeometry

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 182 · prototype

```
int32 FGeometryCollection::AppendGeometry(const FGeometryCollection & GeometryCollection,int32 MaterialIDOffset=0,bool ReindexAllMaterials=true,const FTransform & TransformRoot=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400102)

Комментарий исходника

```
Append a single geometric object to a FGeometryCollection
```

<a id="sym-1415284"></a>

## FGeometryCollection::AppendEmbeddedInstance

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 187 · prototype

```
bool FGeometryCollection::AppendEmbeddedInstance(int32 InExemplarIndex,int32 InParentIndex,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400103)

Комментарий исходника

```
Append single embedded geometry. Returns true if the operation succeeds.
```

<a id="sym-1415285"></a>

## FGeometryCollection::ReindexExemplarIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 192 · prototype

```
void FGeometryCollection::ReindexExemplarIndices(TArray<int32> & SortedRemovedIndices)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400104)

Комментарий исходника

```
Reindex exemplar indices to reflect removed exemplars.
```

<a id="sym-1415286"></a>

## FGeometryCollection::RemoveElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 197 · prototype

```
void FGeometryCollection::RemoveElements(const FName & Group,const TArray<int32> & SortedDeletionList,FProcessingParameters Params=FProcessingParameters ())
```

[Разбор связанной реализации](symbols-1401.md#sym-1400108)

Комментарий исходника

```
Remove Geometry and update dependent elements
```

<a id="sym-1415287"></a>

## FGeometryCollection::Empty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 202 · prototype

```
void FGeometryCollection::Empty()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400110)

Комментарий исходника

```
Empty each managed array in each group in order to reset the collection to an initial (empty) state.
```

<a id="sym-1415288"></a>

## FGeometryCollection::Reset

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 207 · prototype

```
void FGeometryCollection::Reset()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400111)

Комментарий исходника

```
reset internal state
```

<a id="sym-1415289"></a>

## FGeometryCollection::ReorderElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 212 · prototype

```
void FGeometryCollection::ReorderElements(FName Group,const TArray<int32> & NewOrder)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400113)

Комментарий исходника

```
Reorders elements in a group. NewOrder must be the same length as the group.
```

<a id="sym-1415290"></a>

## FGeometryCollection::InitializeInterfaces

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 219 · prototype

```
void FGeometryCollection::InitializeInterfaces()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400112)

Комментарий исходника

```
Initialize any interfaces on the geometry collection (i.e., the FGeometryCollectionConvexPropertiesInterface)
```

<a id="sym-1415291"></a>

## FGeometryCollection::UpdateBoundingBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 225 · prototype

```
void FGeometryCollection::UpdateBoundingBox()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400124)

Комментарий исходника

```
Update bounding box entries for the geometry
```

<a id="sym-1415292"></a>

## FGeometryCollection::UpdateBoundingBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 226 · prototype

```
void FGeometryCollection::UpdateBoundingBox(FManagedArrayCollection &,bool bSkipCheck=false)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400125)

<a id="sym-1415293"></a>

## FGeometryCollection::GetBoundingBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 231 · prototype

```
FBoxSphereBounds FGeometryCollection::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400126)

Комментарий исходника

```
GetBoundingBox
```

<a id="sym-1415294"></a>

## FGeometryCollection::UpdateGeometryVisibility

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 236 · prototype

```
void FGeometryCollection::UpdateGeometryVisibility(const TArray<int32> & NodeList,bool VisibilityState)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400122)

Комментарий исходника

```
Update the visibility of specified geometry nodes
```

<a id="sym-1415295"></a>

## FGeometryCollection::ReindexMaterials

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 241 · prototype

```
void FGeometryCollection::ReindexMaterials()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400105)

Комментарий исходника

```
Reindex sections to keep polys with same materials together to reduce the number of draw calls
```

<a id="sym-1415296"></a>

## FGeometryCollection::ReindexMaterials

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 242 · prototype

```
void FGeometryCollection::ReindexMaterials(FManagedArrayCollection &)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400106)

<a id="sym-1415297"></a>

## FGeometryCollection::BuildMeshSections

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 249 · prototype

```
TArray<FGeometryCollectionSection> FGeometryCollection::BuildMeshSections(const TArray<FIntVector> & Indices,const TArray<int32> & BaseMeshOriginalIndicesIndex,TArray<FIntVector> & RetIndices) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400107)

Комментарий исходника

```
Builds mesh sections for a given index buffer that could be a subset.
Currently, this call assumes that the indices are ordered by MaterialID
#todo(dmp): Refactor this and ReindexMaterials to share code
```

<a id="sym-1415298"></a>

## FGeometryCollection::HasVisibleGeometry

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 255 · prototype

```
bool FGeometryCollection::HasVisibleGeometry() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400123)

Комментарий исходника

```
Returns true if there is anything to render
```

<a id="sym-1415299"></a>

## FGeometryCollection::HasContiguousVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 258 · prototype

```
bool FGeometryCollection::HasContiguousVertices() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400129)

Комментарий исходника

```
Returns true if the vertices are contiguous
```

<a id="sym-1415300"></a>

## FGeometryCollection::HasContiguousFaces

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 261 · prototype

```
bool FGeometryCollection::HasContiguousFaces() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400130)

Комментарий исходника

```
Returns true if the faces are contiguous
```

<a id="sym-1415301"></a>

## FGeometryCollection::HasContiguousRenderFaces

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 264 · prototype

```
bool FGeometryCollection::HasContiguousRenderFaces() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400131)

Комментарий исходника

```
Returns true if the render faces are contiguous
```

<a id="sym-1415302"></a>

## FGeometryCollection::NumUVLayers

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 267 · prototype

```
int32 FGeometryCollection::NumUVLayers() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400132)

Комментарий исходника

```
Returns number of UV layers represented by UV array. A Valid Geometry Collection has the same count for every vertex
```

<a id="sym-1415303"></a>

## FGeometryCollection::SetNumUVLayers

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 270 · prototype

```
bool FGeometryCollection::SetNumUVLayers(int32 NumLayers)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400133)

Комментарий исходника

```
Update a geometry collection to have the target number of UV layers (must be in the range [1, MAX_UV_LAYERS))
```

<a id="sym-1415304"></a>

## FGeometryCollection::IsGeometry

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 272 · function

```
bool FGeometryCollection::IsGeometry(int32 Element) const
```

AST · строки 272–272

```
272 Возвращает TransformToGeometryIndex[Element] != INDEX_NONE
```

<a id="sym-1415305"></a>

## FGeometryCollection::IsClustered

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 273 · function

```
bool FGeometryCollection::IsClustered(int32 Element) const
```

AST · строки 273–273

```
273 Объявляет — const TManagedArray<int32>& SimType = SimulationType;
273 Возвращает !!(SimType[Element] == ESimulationTypes::FST_Clustered)
```

<a id="sym-1415306"></a>

## FGeometryCollection::IsRigid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 274 · function

```
bool FGeometryCollection::IsRigid(int32 Element) const
```

AST · строки 274–274

```
274 Объявляет — const TManagedArray<int32>& SimType = SimulationType;
274 Возвращает !!(SimType[Element] == ESimulationTypes::FST_Rigid)
```

<a id="sym-1415307"></a>

## FGeometryCollection::IsTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 275 · function

```
bool FGeometryCollection::IsTransform(int32 Element) const
```

AST · строки 275–275

```
275 Возвращает !IsGeometry(Element)
```

<a id="sym-1415308"></a>

## FGeometryCollection::SetFlags

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 276 · function

```
void FGeometryCollection::SetFlags(int32 Element,int32 InFlags)
```

AST · строки 276–276

```
276 Объявляет — TManagedArray<int32>& Status = StatusFlags;
276 Обновляет Status[Element] операцией |= с InFlags
```

<a id="sym-1415309"></a>

## FGeometryCollection::ClearFlags

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 277 · function

```
void FGeometryCollection::ClearFlags(int32 Element,int32 InFlags)
```

AST · строки 277–277

```
277 Объявляет — TManagedArray<int32>& Status = StatusFlags;
277 Записывает в Status[Element] значение Status[Element] & ~InFlags
```

<a id="sym-1415310"></a>

## FGeometryCollection::HasFlags

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 278 · function

```
bool FGeometryCollection::HasFlags(int32 Element,int32 InFlags) const
```

AST · строки 278–278

```
278 Объявляет — const TManagedArray<int32>& Status = StatusFlags;
278 Возвращает (Status[Element] & InFlags) != 0
```

<a id="sym-1415311"></a>

## FGeometryCollection::IsVisible

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 281 · prototype

```
bool FGeometryCollection::IsVisible(int32 Element) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400134)

Комментарий исходника

```
Return true if the Element contains any visible faces.
```

<a id="sym-1415312"></a>

## FGeometryCollection::ConnectionGraph

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 284 · prototype

```
TArray<TArray<int32>> FGeometryCollection::ConnectionGraph()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400140)

Комментарий исходника

```
Connection of leaf geometry
```

<a id="sym-1415313"></a>

## FGeometryCollection::Serialize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 291 · prototype

```
void FGeometryCollection::Serialize(Chaos::FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400127)

Комментарий исходника

```
Serialize
```

<a id="sym-1415314"></a>

## FGeometryCollection::WriteDataToHeaderFile

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 294 · prototype

```
void FGeometryCollection::WriteDataToHeaderFile(const FString & Name,const FString & Path)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400137)

<a id="sym-1415315"></a>

## FGeometryCollection::WriteDataToOBJFile

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 297 · prototype

```
void FGeometryCollection::WriteDataToOBJFile(const FString & Name,const FString & Path,const bool WriteTopology=true,const bool WriteAuxStructures=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400138)

<a id="sym-1415316"></a>

## FGeometryCollection::SetDefaults

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 303 · prototype

```
void FGeometryCollection::SetDefaults(FName Group,uint32 StartSize,uint32 NumElements)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400099)

<a id="sym-1415317"></a>

## FGeometryCollection::ModifyUV

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 319 · function

```
FVector2f & FGeometryCollection::ModifyUV(int32 VertexIndex,int32 UVLayer)
```

Границы Ctags · строки 319–322

```
321 Возвращает GeometryCollection::UV::ModifyUVLayer(*this, UVLayer)[VertexIndex]
```

<a id="sym-1415318"></a>

## FGeometryCollection::GetUV

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 323 · function

```
const FVector2f & FGeometryCollection::GetUV(int32 VertexIndex,int32 UVLayer) const
```

Границы Ctags · строки 323–326

```
325 Возвращает GeometryCollection::UV::GetUVLayer(*this, UVLayer)[VertexIndex]
```

<a id="sym-1415319"></a>

## FGeometryCollection::FindUVLayer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 327 · function

```
TManagedArray<FVector2f> * FGeometryCollection::FindUVLayer(int32 UVLayer)
```

Возвращает результат GeometryCollection::UV::FindUVLayer с аргументами *this, UVLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает GeometryCollection::UV::FindUVLayer(*this, UVLayer)
```

<a id="sym-1415320"></a>

## FGeometryCollection::FindUVLayer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 331 · function

```
const TManagedArray<FVector2f> * FGeometryCollection::FindUVLayer(int32 UVLayer) const
```

Возвращает результат GeometryCollection::UV::FindUVLayer с аргументами *this, UVLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает GeometryCollection::UV::FindUVLayer(*this, UVLayer)
```

<a id="sym-1415321"></a>

## FGeometryCollection::MatchOptionalDefaultAttributes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 368 · function

```
void FGeometryCollection::MatchOptionalDefaultAttributes(const FManagedArrayCollection & InCollection)
```

Передаёт управление GeometryCollection::UV::MatchUVLayerCount с аргументами *this, InCollection. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает GeometryCollection::UV::MatchUVLayerCount(*this, InCollection)
```

<a id="sym-1415322"></a>

## FGeometryCollection::Construct

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 373 · prototype

```
void FGeometryCollection::Construct()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400098)

<a id="sym-1415323"></a>

## FGeometryCollection::RemoveGeometryElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 378 · prototype

```
void FGeometryCollection::RemoveGeometryElements(const TArray<int32> & SortedGeometryIndicesToDelete)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400109)

Комментарий исходника

```
Remove Geometry elements i.e. verts, faces, etc, leaving the transform nodes intact
```

<a id="sym-1415324"></a>

## FGeometryCollection::BuildFaceToGeometryMapping

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 383 · prototype

```
bool FGeometryCollection::BuildFaceToGeometryMapping(bool InSaved=false)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400120)

Комментарий исходника

```
Update Face Attributes based on changes in the group.
```

<a id="sym-1415325"></a>

## FGeometryCollection::UpdateFaceGroupElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 384 · prototype

```
void FGeometryCollection::UpdateFaceGroupElements()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400121)

<a id="sym-1415326"></a>

## FGeometryCollection::BuildVertexToGeometryMapping

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 389 · prototype

```
bool FGeometryCollection::BuildVertexToGeometryMapping(bool InSaved=false)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400118)

Комментарий исходника

```
Build and Update Vertex Attributes based on changes in the group.
```

<a id="sym-1415327"></a>

## FGeometryCollection::UpdateVerticesGroupElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 390 · prototype

```
void FGeometryCollection::UpdateVerticesGroupElements()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400119)

<a id="sym-1415328"></a>

## FGeometryCollection::ReorderGeometryElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 395 · prototype

```
void FGeometryCollection::ReorderGeometryElements(const TArray<int32> & NewOrder)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400117)

Комментарий исходника

```
Reorder geometry elements. i.e. verts faces etc are reordered so we can get contiguous memory access
```

<a id="sym-1415329"></a>

## FGeometryCollection::ReorderTransformElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 400 · prototype

```
void FGeometryCollection::ReorderTransformElements(const TArray<int32> & NewOrder)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400114)

Комментарий исходника

```
Reorder geometry elements based on the new transform order. i.e. verts faces etc are reordered so we can get contiguous memory access
```

<a id="sym-1415330"></a>

## FGeometryCollection::GetLatestVersionNumber

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 405 · function

```
int32 FGeometryCollection::GetLatestVersionNumber() const
```

AST · строки 405–408

```
407 Возвращает 10
```

<a id="sym-1415331"></a>

## FGeometryCollection::Append

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 410 · prototype

```
void FGeometryCollection::Append(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400100)

<a id="sym-1415332"></a>

## FGeometryCollection::UpdateOldAttributeNames

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 414 · prototype

```
void FGeometryCollection::UpdateOldAttributeNames()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400141)

Комментарий исходника

```
Backwards compatibility
```

<a id="sym-1415333"></a>

## FGeometryCollection::TransformSelectionToGeometryIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 416 · prototype

```
TArray<int32> FGeometryCollection::TransformSelectionToGeometryIndices(const TArray<int32> & Transforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400142)

<a id="sym-1415334"></a>

## operator <<

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollection.h, строка 419 · function

```
Chaos::FChaosArchive & operator <<(Chaos::FChaosArchive & Ar,FGeometryCollection & Value)
```

Границы Ctags · строки 419–423

```
421 Вызывает Value.Serialize(Ar)
422 Возвращает Ar
```

<a id="sym-1415335"></a>

## GeometryCollectionAlgo::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 19 · function

```
uint32 GeometryCollectionAlgo::GetTypeHash(const FFaceEdge & Other)
```

AST · строки 19–22

```
21 Возвращает HashCombine(::GetTypeHash(Other.VertexIdx1), ::GetTypeHash(Other.VertexIdx2))
```

<a id="sym-1415336"></a>

## GeometryCollectionAlgo::operator ==

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 24 · function

```
bool GeometryCollectionAlgo::operator ==(const FFaceEdge & A,const FFaceEdge & B)
```

AST · строки 24–27

```
26 Возвращает A.VertexIdx1 == B.VertexIdx1 && A.VertexIdx2 == B.VertexIdx2
```

<a id="sym-1415337"></a>

## GeometryCollectionAlgo::PrintParentHierarchy

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 35 · prototype

```
void GeometryCollectionAlgo::PrintParentHierarchy(const FGeometryCollection * Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400145)

<a id="sym-1415338"></a>

## GeometryCollectionAlgo::ContiguousArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 42 · prototype

```
void GeometryCollectionAlgo::ContiguousArray(TArray<int32> & Array,int32 Length)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400146)

<a id="sym-1415339"></a>

## GeometryCollectionAlgo::BuildIncrementMask

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 49 · prototype

```
void GeometryCollectionAlgo::BuildIncrementMask(const TArray<int32> & SortedDeletionList,const int32 & Size,TArray<int32> & Mask)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400147)

<a id="sym-1415340"></a>

## GeometryCollectionAlgo::BuildLookupMask

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 56 · prototype

```
void GeometryCollectionAlgo::BuildLookupMask(const TArray<int32> & SortedDeletionList,const int32 & Size,TArray<bool> & Mask)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400148)

<a id="sym-1415341"></a>

## GeometryCollectionAlgo::BuildTransformGroupToGeometryGroupMap

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 64 · prototype

```
void GeometryCollectionAlgo::BuildTransformGroupToGeometryGroupMap(const FGeometryCollection & GeometryCollection,TArray<int32> & TransformToGeometry)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400149)

<a id="sym-1415342"></a>

## GeometryCollectionAlgo::BuildFaceGroupToGeometryGroupMap

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 72 · prototype

```
void GeometryCollectionAlgo::BuildFaceGroupToGeometryGroupMap(const FGeometryCollection & GeometryCollection,const TArray<int32> & TransformToGeometryMap,TArray<int32> & FaceToGeometry)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400150)

<a id="sym-1415343"></a>

## GeometryCollectionAlgo::ValidateSortedList

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 80 · prototype

```
void GeometryCollectionAlgo::ValidateSortedList(const TArray<int32> & SortedDeletionList,const int32 & ListSize)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400151)

<a id="sym-1415344"></a>

## GeometryCollectionAlgo::HasMultipleRoots

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 87 · prototype

```
bool GeometryCollectionAlgo::HasMultipleRoots(FGeometryCollection * Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400153)

<a id="sym-1415345"></a>

## GeometryCollectionAlgo::HasCycle

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 94 · prototype

```
bool GeometryCollectionAlgo::HasCycle(const TManagedArray<int32> & Parents,int32 Node)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400154)

<a id="sym-1415346"></a>

## GeometryCollectionAlgo::HasCycle

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 101 · prototype

```
bool GeometryCollectionAlgo::HasCycle(const TManagedArray<int32> & Parents,const TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400155)

<a id="sym-1415347"></a>

## GeometryCollectionAlgo::ParentTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 108 · prototype

```
void GeometryCollectionAlgo::ParentTransform(FManagedArrayCollection * ManagedArrayCollection,const int32 TransformIndex,const int32 ChildIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400156)

<a id="sym-1415348"></a>

## GeometryCollectionAlgo::ParentTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 115 · prototype

```
void GeometryCollectionAlgo::ParentTransforms(FManagedArrayCollection * ManagedArrayCollection,const int32 TransformIndex,const TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400157)

<a id="sym-1415349"></a>

## GeometryCollectionAlgo::UnparentTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 123 · prototype

```
void GeometryCollectionAlgo::UnparentTransform(FManagedArrayCollection * ManagedArrayCollection,const int32 ChildIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400158)

<a id="sym-1415350"></a>

## GeometryCollectionAlgo::AveragePosition

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 130 · prototype

```
FVector GeometryCollectionAlgo::AveragePosition(FGeometryCollection * Collection,const TArray<int32> & Indices)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400152)

<a id="sym-1415351"></a>

## GeometryCollectionAlgo::GlobalMatrix

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 136 · prototype

```
FTransform GeometryCollectionAlgo::GlobalMatrix(const TManagedArray<FTransform> & RelativeTransforms,const TManagedArray<int32> & Parents,int32 Index)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400169)

Комментарий исходника

```
Global Matrices of the specified index.
```

<a id="sym-1415352"></a>

## GeometryCollectionAlgo::GlobalMatrix

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 137 · prototype

```
FTransform GeometryCollectionAlgo::GlobalMatrix(const TManagedArray<FTransform3f> & RelativeTransforms,const TManagedArray<int32> & Parents,int32 Index)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400171)

<a id="sym-1415353"></a>

## GeometryCollectionAlgo::GlobalMatrix

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 138 · prototype

```
FTransform GeometryCollectionAlgo::GlobalMatrix(TArrayView<const FTransform> RelativeTransforms,TArrayView<const int32> Parents,int32 Index)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400172)

<a id="sym-1415354"></a>

## GeometryCollectionAlgo::GlobalMatrix

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 139 · prototype

```
FTransform GeometryCollectionAlgo::GlobalMatrix(TArrayView<const FTransform3f> RelativeTransforms,TArrayView<const int32> Parents,int32 Index)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400173)

<a id="sym-1415355"></a>

## GeometryCollectionAlgo::GlobalMatrix3f

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 140 · prototype

```
FTransform3f GeometryCollectionAlgo::GlobalMatrix3f(const TManagedArray<FTransform3f> & RelativeTransforms,const TManagedArray<int32> & Parents,int32 Index)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400170)

<a id="sym-1415356"></a>

## GeometryCollectionAlgo::GlobalMatrices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 146 · prototype

```
void GeometryCollectionAlgo::GlobalMatrices(const TManagedArray<FTransform> & RelativeTransforms,const TManagedArray<int32> & Parents,const TArray<int32> & Indices,TArray<FTransform> & Transforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400176)

Комментарий исходника

```
Global Matrices of the collection based on list of indices
```

<a id="sym-1415357"></a>

## GeometryCollectionAlgo::GlobalMatrices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 147 · prototype

```
void GeometryCollectionAlgo::GlobalMatrices(const TManagedArray<FTransform3f> & RelativeTransforms,const TManagedArray<int32> & Parents,const TArray<int32> & Indices,TArray<FTransform3f> & Transforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400177)

<a id="sym-1415358"></a>

## GeometryCollectionAlgo::GlobalMatricesFromRoot

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 152 · prototype

```
void GeometryCollectionAlgo::GlobalMatricesFromRoot(const int32 ParentTransformIndex,const TManagedArray<FTransform> & RelativeTransforms,const TManagedArray<TSet<int32>> & Children,TArray<FMatrix> & Transforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400178)

Комментарий исходника

```
Recursively traverse from a root node down
```

<a id="sym-1415359"></a>

## GeometryCollectionAlgo::GlobalMatrices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 158 · prototype

```
void GeometryCollectionAlgo::GlobalMatrices(const TManagedArray<FTransform> & RelativeTransforms,const TManagedArray<int32> & Parents,const TManagedArray<FTransform> & UniformScale,TArray<MatrixType> & Transforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400179)

Комментарий исходника

```
Global Matrices of the collection, transforms will be resized to fit
```

<a id="sym-1415360"></a>

## GeometryCollectionAlgo::GlobalMatrices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 161 · prototype

```
void GeometryCollectionAlgo::GlobalMatrices(const TManagedArray<TransformType> & RelativeTransforms,const TManagedArray<int32> & Parents,TArray<MatrixType> & Transforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400182)

<a id="sym-1415361"></a>

## GeometryCollectionAlgo::GetOverlappedPairs

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 166 · prototype

```
void GeometryCollectionAlgo::GetOverlappedPairs(FGeometryCollection * Collection,int Level,TSet<TTuple<int32,int32>> & OutOverlappedPairs)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400192)

Комментарий исходника

```
Gets pairs of elements whose bounding boxes overlap.
```

<a id="sym-1415362"></a>

## GeometryCollectionAlgo::PrepareForSimulation

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 173 · prototype

```
void GeometryCollectionAlgo::PrepareForSimulation(FGeometryCollection * GeometryCollection,bool CenterAtOrigin=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400193)

<a id="sym-1415363"></a>

## GeometryCollectionAlgo::ReCenterGeometryAroundCentreOfMass

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 180 · prototype

```
void GeometryCollectionAlgo::ReCenterGeometryAroundCentreOfMass(FGeometryCollection * GeometryCollection,bool CenterAtOrigin=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400194)

<a id="sym-1415364"></a>

## GeometryCollectionAlgo::FindOpenBoundaries

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 184 · prototype

```
void GeometryCollectionAlgo::FindOpenBoundaries(const FGeometryCollection * GeometryCollection,const float CoincidentVertexTolerance,TArray<TArray<TArray<int32>>> & BoundaryVertexIndices)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400195)

<a id="sym-1415365"></a>

## GeometryCollectionAlgo::TriangulateBoundaries

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 188 · prototype

```
void GeometryCollectionAlgo::TriangulateBoundaries(FGeometryCollection * GeometryCollection,const TArray<TArray<TArray<int32>>> & BoundaryVertexIndices,bool bWoundClockwise=true,float MinTriangleAreaSq=1e-4f)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400198)

<a id="sym-1415366"></a>

## GeometryCollectionAlgo::AddFaces

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 192 · prototype

```
void GeometryCollectionAlgo::AddFaces(FGeometryCollection * GeometryCollection,const TArray<TArray<FIntVector>> & Faces)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400204)

<a id="sym-1415367"></a>

## GeometryCollectionAlgo::ResizeGeometries

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 200 · prototype

```
void GeometryCollectionAlgo::ResizeGeometries(FGeometryCollection * GeometryCollection,const TArray<int32> & FaceCounts,const TArray<int32> & VertexCounts,bool bDoValidation=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400205)

<a id="sym-1415368"></a>

## GeometryCollectionAlgo::ComputeCoincidentVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 204 · prototype

```
void GeometryCollectionAlgo::ComputeCoincidentVertices(const FGeometryCollection * GeometryCollection,const float Tolerance,TMap<int32,int32> & CoincidentVerticesMap,TSet<int32> & VertexToDeleteSet)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400210)

<a id="sym-1415369"></a>

## GeometryCollectionAlgo::DeleteCoincidentVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 208 · prototype

```
void GeometryCollectionAlgo::DeleteCoincidentVertices(FGeometryCollection * GeometryCollection,float Tolerance=1e-2f)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400212)

<a id="sym-1415370"></a>

## GeometryCollectionAlgo::ComputeZeroAreaFaces

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 212 · prototype

```
void GeometryCollectionAlgo::ComputeZeroAreaFaces(const FGeometryCollection * GeometryCollection,const float Tolerance,TSet<int32> & FaceToDeleteSet)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400213)

<a id="sym-1415371"></a>

## GeometryCollectionAlgo::DeleteZeroAreaFaces

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 216 · prototype

```
void GeometryCollectionAlgo::DeleteZeroAreaFaces(FGeometryCollection * GeometryCollection,float Tolerance=1e-4f)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400214)

<a id="sym-1415372"></a>

## GeometryCollectionAlgo::ComputeHiddenFaces

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 220 · prototype

```
void GeometryCollectionAlgo::ComputeHiddenFaces(const FGeometryCollection * GeometryCollection,TSet<int32> & FaceToDeleteSet)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400215)

<a id="sym-1415373"></a>

## GeometryCollectionAlgo::DeleteHiddenFaces

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 224 · prototype

```
void GeometryCollectionAlgo::DeleteHiddenFaces(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400216)

<a id="sym-1415374"></a>

## GeometryCollectionAlgo::ComputeStaleVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 228 · prototype

```
void GeometryCollectionAlgo::ComputeStaleVertices(const FGeometryCollection * GeometryCollection,TSet<int32> & VertexToDeleteSet)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400217)

<a id="sym-1415375"></a>

## GeometryCollectionAlgo::DeleteStaleVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 232 · prototype

```
void GeometryCollectionAlgo::DeleteStaleVertices(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400218)

<a id="sym-1415376"></a>

## GeometryCollectionAlgo::ComputeEdgeInFaces

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 236 · prototype

```
void GeometryCollectionAlgo::ComputeEdgeInFaces(const FGeometryCollection * GeometryCollection,TMap<FFaceEdge,int32> & FaceEdgeMap)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400219)

<a id="sym-1415377"></a>

## GeometryCollectionAlgo::PrintStatistics

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 240 · prototype

```
void GeometryCollectionAlgo::PrintStatistics(const FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400220)

<a id="sym-1415378"></a>

## GeometryCollectionAlgo::HasValidFacesFor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 247 · prototype

```
bool GeometryCollectionAlgo::HasValidFacesFor(const FGeometryCollection * GeometryCollection,int32 GeometryIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400221)

<a id="sym-1415379"></a>

## GeometryCollectionAlgo::HasValidIndicesFor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 254 · prototype

```
bool GeometryCollectionAlgo::HasValidIndicesFor(const FGeometryCollection * GeometryCollection,int32 GeometryIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400222)

<a id="sym-1415380"></a>

## GeometryCollectionAlgo::HasInvalidIndicesFor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 261 · prototype

```
bool GeometryCollectionAlgo::HasInvalidIndicesFor(const FGeometryCollection * GeometryCollection,int32 GeometryIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400223)

<a id="sym-1415381"></a>

## GeometryCollectionAlgo::HasResidualFaces

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 268 · prototype

```
bool GeometryCollectionAlgo::HasResidualFaces(const FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400224)

<a id="sym-1415382"></a>

## GeometryCollectionAlgo::HasResidualIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 275 · prototype

```
bool GeometryCollectionAlgo::HasResidualIndices(const FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400225)

<a id="sym-1415383"></a>

## GeometryCollectionAlgo::HasValidGeometryReferences

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 282 · prototype

```
bool GeometryCollectionAlgo::HasValidGeometryReferences(const FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400226)

<a id="sym-1415384"></a>

## GeometryCollectionAlgo::ComputeRecursiveOrder

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 290 · prototype

```
TArray<int32> GeometryCollectionAlgo::ComputeRecursiveOrder(const FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400227)

<a id="sym-1415385"></a>

## GeometryCollectionAlgo::Private::GlobalMatrices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 296 · prototype

```
void GeometryCollectionAlgo::Private::GlobalMatrices(const FGeometryDynamicCollection & DynamicCollection,TArray<FTransform> & Transforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400180)

<a id="sym-1415386"></a>

## GeometryCollectionAlgo::Private::GlobalMatrices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 297 · prototype

```
void GeometryCollectionAlgo::Private::GlobalMatrices(const FGeometryDynamicCollection & DynamicCollection,TArray<FTransform3f> & Transforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400181)

<a id="sym-1415387"></a>

## GeometryCollectionAlgo::Private::GlobalMatrices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 298 · prototype

```
void GeometryCollectionAlgo::Private::GlobalMatrices(const FGeometryDynamicCollection & DynamicCollection,const TArray<int32> & Indices,TArray<FTransform> & OutGlobalTransforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400174)

<a id="sym-1415388"></a>

## GeometryCollectionAlgo::Private::GlobalMatrix

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionAlgo.h, строка 299 · prototype

```
FTransform GeometryCollectionAlgo::Private::GlobalMatrix(const FGeometryDynamicCollection & DynamicCollection,int32 Index)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400166)

<a id="sym-1415389"></a>

## FGeometryCollectionBoneNode::FGeometryCollectionBoneNode

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 24 · function

```
FGeometryCollectionBoneNode::FGeometryCollectionBoneNode(int32 LevelIn,int32 ParentIn,uint32 StatusFlagsIn)
```

AST · строки 24–30

```
26 Записывает в Level значение LevelIn
27 Записывает в Parent значение ParentIn
28 Записывает в StatusFlags значение StatusFlagsIn
29 Вызывает Children.Reset()
```

<a id="sym-1415390"></a>

## FGeometryCollectionBoneNode::FGeometryCollectionBoneNode

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 32 · function

```
FGeometryCollectionBoneNode::FGeometryCollectionBoneNode()
```

AST · строки 32–36

```
33 Инициализирует — : Level(InvalidLevel) , Parent(InvalidBone) , StatusFlags(ENodeFlags::FS_Geometry)
36 Пустое тело функции.
```

<a id="sym-1415391"></a>

## FGeometryCollectionBoneNode::FGeometryCollectionBoneNode

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 38 · function

```
FGeometryCollectionBoneNode::FGeometryCollectionBoneNode(EForceInit)
```

AST · строки 38–41

```
38 Инициализирует — : Level(InvalidLevel), Parent(InvalidBone), StatusFlags(ENodeFlags::FS_Geometry)
40 Вызывает Children.Reset()
```

<a id="sym-1415392"></a>

## FGeometryCollectionBoneNode::FGeometryCollectionBoneNode

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 43 · function

```
FGeometryCollectionBoneNode::FGeometryCollectionBoneNode(const FGeometryCollectionBoneNode & Other)
```

AST · строки 43–49

```
45 Записывает в Level значение Other.Level
46 Записывает в Parent значение Other.Parent
47 Записывает в Children значение Other.Children
48 Записывает в StatusFlags значение Other.StatusFlags
```

<a id="sym-1415393"></a>

## FGeometryCollectionBoneNode::IsGeometry

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 51 · function

```
bool FGeometryCollectionBoneNode::IsGeometry() const
```

AST · строки 51–51

```
51 Возвращает !!(StatusFlags & FS_Geometry)
```

<a id="sym-1415394"></a>

## FGeometryCollectionBoneNode::IsClustered

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 52 · function

```
bool FGeometryCollectionBoneNode::IsClustered() const
```

AST · строки 52–52

```
52 Возвращает !!(StatusFlags & FS_Clustered)
```

<a id="sym-1415395"></a>

## FGeometryCollectionBoneNode::IsTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 53 · function

```
bool FGeometryCollectionBoneNode::IsTransform() const
```

AST · строки 53–53

```
53 Возвращает !IsGeometry()
```

<a id="sym-1415396"></a>

## FGeometryCollectionBoneNode::SetFlags

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 54 · function

```
void FGeometryCollectionBoneNode::SetFlags(uint32 InFlags)
```

AST · строки 54–54

```
54 Обновляет StatusFlags операцией |= с InFlags
```

<a id="sym-1415397"></a>

## FGeometryCollectionBoneNode::ClearFlags

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 55 · function

```
void FGeometryCollectionBoneNode::ClearFlags(uint32 InFlags)
```

AST · строки 55–55

```
55 Записывает в StatusFlags значение StatusFlags & ~InFlags
```

<a id="sym-1415398"></a>

## FGeometryCollectionBoneNode::HasFlags

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 56 · function

```
bool FGeometryCollectionBoneNode::HasFlags(uint32 InFlags) const
```

AST · строки 56–56

```
56 Возвращает (StatusFlags & InFlags) != 0
```

<a id="sym-1415399"></a>

## operator <<

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 59 · function

```
FArchive & operator <<(FArchive & Ar,FGeometryCollectionBoneNode & Node)
```

Границы Ctags · строки 59–62

```
61 Возвращает Ar << Node.Level << Node.Parent << Node.Children << Node.StatusFlags
```

<a id="sym-1415400"></a>

## FGeometryCollectionBoneNode::Serialize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 64 · function

```
bool FGeometryCollectionBoneNode::Serialize(FArchive & Ar)
```

AST · строки 64–68

```
66 Операция — Ar << *this
67 Возвращает true
```

<a id="sym-1415401"></a>

## FGeometryCollectionBoneNode::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 71 · function

```
void FGeometryCollectionBoneNode::operator =(const FGeometryCollectionBoneNode & Other)
```

AST · строки 71–77

```
73 Записывает в this->Level значение Other.Level
74 Записывает в this->Parent значение Other.Parent
75 Записывает в this->Children значение Other.Children
76 Записывает в this->StatusFlags значение Other.StatusFlags
```

<a id="sym-1415402"></a>

## FGeometryCollectionBoneNode::ToString

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionBoneNode.h, строка 79 · function

```
FString FGeometryCollectionBoneNode::ToString() const
```

AST · строки 79–103

```
81 Объявляет — FString Result("{");
83 Обновляет Result операцией += с "Parent : "
84 Если ( Parent==InvalidBone)
85   Обновляет Result операцией += с "Root"
86 Иначе
87   Обновляет Result операцией += с FString::Printf(TEXT("%d"), Parent)
89 Обновляет Result операцией += с ", Level : "
90 Если (Level == InvalidLevel)
91   Обновляет Result операцией += с "None"
92 Иначе
93   Обновляет Result операцией += с FString::Printf(TEXT("%d"), Level)
95 Обновляет Result операцией += с ", Children ["
96 Перебор — for (auto& Elem : Children)
98   Обновляет Result операцией += с FString::Printf(TEXT("%d, "), Elem)
101 Обновляет Result операцией += с "]}"
102 Возвращает Result
```

<a id="sym-1415403"></a>

## FGeometryCollectionClusteringUtility::ClusterBonesUnderNewNode

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 40 · prototype

```
int32 FGeometryCollectionClusteringUtility::ClusterBonesUnderNewNode(FGeometryCollection * GeometryCollection,const int32 InsertAtIndex,const TArray<int32> & SelectedBones,bool CalcNewLocalTransform,bool Validate=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400229)

Комментарий исходника

```
Creates a cluster in the node hierarchy by re-parenting the Selected Bones off a new node in the hierarchy
It makes more sense to think that the Selected Bones are all at the same level in the hierarchy however
it will re-parent multiple levels at the InsertAtIndex location bone

e.g. if you have a flat chunk hierarchy after performing Voronoi fracturing
  L0         Root
              |
         ----------
         |  |  |  |
  L1     A  B  C  D

Cluster A & B at insertion point A, results in
  L0         Root
              |
         ----------
         |     |  |
  L1     E     C  D
         |
        ----
        |  |
  L2    A  B

Node E has no geometry of its own, only a transform by which to control A & B as a single unit

@return Index of the New Node
```

<a id="sym-1415404"></a>

## FGeometryCollectionClusteringUtility::ClusterBonesUnderNewNodeWithParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 43 · prototype

```
int32 FGeometryCollectionClusteringUtility::ClusterBonesUnderNewNodeWithParent(FGeometryCollection * GeometryCollection,const int32 ParentOfNewNode,const TArray<int32> & SelectedBones,bool CalcNewLocalTransform,bool Validate=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400230)

Комментарий исходника

```
Same as ClusterBonesUnderNewNode, but specify the parent of the new node instead of a sibling
```

<a id="sym-1415405"></a>

## FGeometryCollectionClusteringUtility::ClusterAllBonesUnderNewRoot

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 46 · prototype

```
void FGeometryCollectionClusteringUtility::ClusterAllBonesUnderNewRoot(FGeometryCollection * GeometryCollection,FName RootName=NAME_None,bool bUpdateChildBoneNames=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400231)

Комментарий исходника

```
Cluster all existing bones under a new root node, so there is now only one root node and a completely flat hierarchy underneath it
```

<a id="sym-1415406"></a>

## FGeometryCollectionClusteringUtility::ClusterBonesUnderExistingNode

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 49 · prototype

```
void FGeometryCollectionClusteringUtility::ClusterBonesUnderExistingNode(FGeometryCollection * GeometryCollection,const TArray<int32> & SourceElements)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400233)

Комментарий исходника

```
Cluster all source bones under an existing node, algorithm chooses best node to add to 'closest to root'
```

<a id="sym-1415407"></a>

## FGeometryCollectionClusteringUtility::ClusterBonesUnderExistingNode

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 52 · prototype

```
void FGeometryCollectionClusteringUtility::ClusterBonesUnderExistingNode(FGeometryCollection * GeometryCollection,int32 MergeNode,const TArray<int32> & SourceElements)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400234)

Комментарий исходника

```
Cluster all source bones under an existing node, existing node is specifiedas MergeNode
```

<a id="sym-1415408"></a>

## FGeometryCollectionClusteringUtility::ClusterBonesByContext

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 55 · prototype

```
void FGeometryCollectionClusteringUtility::ClusterBonesByContext(FGeometryCollection * GeometryCollection,int32 MergeNode,const TArray<int32> & SourceElementsIn)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400235)

Комментарий исходника

```
Clusters using one of ClusterBonesUnderNewNode or ClusterBonesUnderExistingNode based on the context of what is being clustered
```

<a id="sym-1415409"></a>

## FGeometryCollectionClusteringUtility::ContainsMultipleRootBones

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 58 · prototype

```
bool FGeometryCollectionClusteringUtility::ContainsMultipleRootBones(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400241)

Комментарий исходника

```
Returns true if bone hierarchy contains more than one root node
```

<a id="sym-1415410"></a>

## FGeometryCollectionClusteringUtility::GetRootBones

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 61 · prototype

```
void FGeometryCollectionClusteringUtility::GetRootBones(const FGeometryCollection * GeometryCollection,TArray<int32> & RootBonesOut)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400242)

Комментарий исходника

```
Finds the root bone in the hierarchy, the one with an invalid parent bone index
```

<a id="sym-1415411"></a>

## FGeometryCollectionClusteringUtility::IsARootBone

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 64 · prototype

```
bool FGeometryCollectionClusteringUtility::IsARootBone(const FGeometryCollection * GeometryCollection,int32 InBone)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400243)

Комментарий исходника

```
Return true if the specified bone is a root bone
```

<a id="sym-1415412"></a>

## FGeometryCollectionClusteringUtility::GetClusteredBonesWithCommonParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 67 · prototype

```
void FGeometryCollectionClusteringUtility::GetClusteredBonesWithCommonParent(const FGeometryCollection * GeometryCollection,int32 SourceBone,TArray<int32> & BonesOut)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400244)

Комментарий исходника

```
Finds all Bones in same cluster as the one specified
```

<a id="sym-1415413"></a>

## FGeometryCollectionClusteringUtility::GetBonesToLevel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 70 · prototype

```
void FGeometryCollectionClusteringUtility::GetBonesToLevel(const FGeometryCollection * GeometryCollection,int32 Level,TArray<int32> & BonesOut,bool bOnlyClusteredOrRigid=true,bool bSkipFiltered=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400246)

Комментарий исходника

```
Get list of all bones above the specified hierarchy level
```

<a id="sym-1415414"></a>

## FGeometryCollectionClusteringUtility::GetChildBonesFromLevel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 73 · prototype

```
void FGeometryCollectionClusteringUtility::GetChildBonesFromLevel(const FGeometryCollection * GeometryCollection,int32 SourceBone,int32 Level,TArray<int32> & BonesOut)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400245)

Комментарий исходника

```
Get list of child bones down from the source bone below the specified hierarchy level
```

<a id="sym-1415415"></a>

## FGeometryCollectionClusteringUtility::GetChildBonesAtLevel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 76 · prototype

```
void FGeometryCollectionClusteringUtility::GetChildBonesAtLevel(const FGeometryCollection * GeometryCollection,int32 SourceBone,int32 Level,TArray<int32> & BonesOut)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400247)

Комментарий исходника

```
Get list of child bones down from the source bone at the specified hierarchy level
```

<a id="sym-1415416"></a>

## FGeometryCollectionClusteringUtility::RecursiveAddAllChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 79 · prototype

```
void FGeometryCollectionClusteringUtility::RecursiveAddAllChildren(const TManagedArray<TSet<int32>> & Children,int32 SourceBone,TArray<int32> & BonesOut)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400248)

Комментарий исходника

```
Recursively Add all children to output bone list from source bone down to the leaf nodes
```

<a id="sym-1415417"></a>

## FGeometryCollectionClusteringUtility::GetParentOfBoneAtSpecifiedLevel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 85 · prototype

```
int32 FGeometryCollectionClusteringUtility::GetParentOfBoneAtSpecifiedLevel(const FGeometryCollection * GeometryCollection,int32 SourceBone,int32 Level,bool bSkipFiltered=false)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400249)

Комментарий исходника

```
Search hierarchy for the parent of the specified bone, where the parent exists at the given level in the hierarchy.
If bSkipFiltered, also skip to parents of any rigid/embedded nodes that will be filtered from the outliner.
```

<a id="sym-1415418"></a>

## FGeometryCollectionClusteringUtility::RecursivelyUpdateChildBoneNames

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 94 · prototype

```
void FGeometryCollectionClusteringUtility::RecursivelyUpdateChildBoneNames(int32 BoneIndex,const TManagedArray<TSet<int32>> & Children,TManagedArray<FString> & BoneNames,bool OverrideBoneNames=false)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400250)

Комментарий исходника

```
Maintains the bone naming convention of
 Root "Name"
 Level 1 "Name_001", "Name_0002", ...
 Level 2 children of "Name_0001" are "Name_0001_0001", "Name_0001_0002",.. etc
from the given bone index down through the hierarchy to the leaf nodes
```

<a id="sym-1415419"></a>

## FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 97 · prototype

```
void FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(FGeometryCollection * GeometryCollection,int32 ParentElement)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400251)

Комментарий исходника

```
Recursively update the hierarchy level of all the children below this bone
```

<a id="sym-1415420"></a>

## FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 98 · prototype

```
void FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(FManagedArrayCollection & InCollection,int32 ParentElement)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400252)

<a id="sym-1415421"></a>

## FGeometryCollectionClusteringUtility::CollapseLevelHierarchy

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 101 · prototype

```
void FGeometryCollectionClusteringUtility::CollapseLevelHierarchy(int8 Level,FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400254)

Комментарий исходника

```
Collapse hierarchy at specified level
```

<a id="sym-1415422"></a>

## FGeometryCollectionClusteringUtility::CollapseSelectedHierarchy

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 104 · prototype

```
void FGeometryCollectionClusteringUtility::CollapseSelectedHierarchy(int8 Level,const TArray<int32> & SelectedBones,FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400255)

Комментарий исходника

```
Collapse hierarchy of selected bones at specified level
```

<a id="sym-1415423"></a>

## FGeometryCollectionClusteringUtility::ClusterBonesUnderExistingRoot

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 107 · prototype

```
void FGeometryCollectionClusteringUtility::ClusterBonesUnderExistingRoot(FGeometryCollection * GeometryCollection,const TArray<int32> & SourceElements)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400232)

Комментарий исходника

```
reparent source bones under root bone
```

<a id="sym-1415424"></a>

## FGeometryCollectionClusteringUtility::CollapseHierarchyOneLevel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 110 · prototype

```
void FGeometryCollectionClusteringUtility::CollapseHierarchyOneLevel(FGeometryCollection * GeometryCollection,TArray<int32> & SourceElements)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400236)

Комментарий исходника

```
moved the selected bones closer to the root
```

<a id="sym-1415425"></a>

## FGeometryCollectionClusteringUtility::NodeExistsOnThisBranch

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 113 · prototype

```
bool FGeometryCollectionClusteringUtility::NodeExistsOnThisBranch(const FGeometryCollection * GeometryCollection,int32 TestNode,int32 TreeElement)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400237)

Комментарий исходника

```
return true of Test Node exists on tree branch specified by TreeElement Node
```

<a id="sym-1415426"></a>

## FGeometryCollectionClusteringUtility::RenameBone

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 116 · prototype

```
void FGeometryCollectionClusteringUtility::RenameBone(FGeometryCollection * GeometryCollection,int32 BoneIndex,const FString & NewName,bool UpdateChildren=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400238)

Комментарий исходника

```
Rename a bone node, will automatically update all child node names if requested (current default)
```

<a id="sym-1415427"></a>

## FGeometryCollectionClusteringUtility::GetLeafBones

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 119 · prototype

```
void FGeometryCollectionClusteringUtility::GetLeafBones(const FManagedArrayCollection * GeometryCollection,int BoneIndex,bool bOnlyRigids,TArray<int32> & LeafBonesOut)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400257)

Комментарий исходника

```
return an array of all child leaf nodes below the specified node. If bOnlyRigids is true, the first Rigid node dound is considered a leaf, regardless of an children it might have.
```

<a id="sym-1415428"></a>

## FGeometryCollectionClusteringUtility::MoveUpOneHierarchyLevel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 122 · prototype

```
void FGeometryCollectionClusteringUtility::MoveUpOneHierarchyLevel(FGeometryCollection * GeometryCollection,const TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400258)

Комментарий исходника

```
move the selected node up a level in direction of root
```

<a id="sym-1415429"></a>

## FGeometryCollectionClusteringUtility::FindLowestCommonAncestor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 125 · prototype

```
int32 FGeometryCollectionClusteringUtility::FindLowestCommonAncestor(const FManagedArrayCollection * GeometryCollection,const TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400259)

Комментарий исходника

```
Find the lowest common ancestor index of currently selected nodes. Returns INDEX_NODE if there is no common ancestor.
```

<a id="sym-1415430"></a>

## FGeometryCollectionClusteringUtility::RemoveDanglingClusters

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 128 · prototype

```
bool FGeometryCollectionClusteringUtility::RemoveDanglingClusters(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400262)

Комментарий исходника

```
Delete any cluster nodes discovered to have no children. Returns true if any nodes were removed.
```

<a id="sym-1415431"></a>

## FGeometryCollectionClusteringUtility::RemoveClustersOfOnlyOneChild

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 131 · prototype

```
bool FGeometryCollectionClusteringUtility::RemoveClustersOfOnlyOneChild(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400261)

Комментарий исходника

```
Simplify the geometry collection by removing cluster nodes w/ a parent and only one child, re-parenting the child to its grand-parent. Returns true if any nodes were removed.
```

<a id="sym-1415432"></a>

## FGeometryCollectionClusteringUtility::ValidateResults

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 133 · prototype

```
void FGeometryCollectionClusteringUtility::ValidateResults(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400256)

<a id="sym-1415433"></a>

## FGeometryCollectionClusteringUtility::PickBestNodeToMergeTo

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 135 · prototype

```
int32 FGeometryCollectionClusteringUtility::PickBestNodeToMergeTo(const FManagedArrayCollection * Collection,const TArray<int32> & SourceElements)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400239)

<a id="sym-1415434"></a>

## FGeometryCollectionClusteringUtility::ResetSliderTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 139 · prototype

```
void FGeometryCollectionClusteringUtility::ResetSliderTransforms(TManagedArray<FTransform> & ExplodedTransforms,TManagedArray<FTransform> & Transforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400240)

Комментарий исходника

```
#todo: intend to remove reliance on custom attributes for slider by making use of Rest/Dynamic collections
```

<a id="sym-1415435"></a>

## FGeometryCollectionClusteringUtility::RecursivelyUpdateHierarchyLevelOfChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 141 · prototype

```
void FGeometryCollectionClusteringUtility::RecursivelyUpdateHierarchyLevelOfChildren(TManagedArray<int32> & Levels,const TManagedArray<TSet<int32>> & Children,int32 ParentElement)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400253)

<a id="sym-1415436"></a>

## FGeometryCollectionClusteringUtility::FindLowestCommonAncestor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionClusteringUtility.h, строка 143 · prototype

```
int32 FGeometryCollectionClusteringUtility::FindLowestCommonAncestor(const FManagedArrayCollection * GeometryCollection,int32 N0,int32 N1)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400260)

<a id="sym-1415437"></a>

## FCollisionStructureManager::FCollisionStructureManager

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 28 · prototype

```
FCollisionStructureManager::FCollisionStructureManager()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400264)

<a id="sym-1415438"></a>

## FCollisionStructureManager::~FCollisionStructureManager

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 29 · prototype

```
FCollisionStructureManager::~FCollisionStructureManager()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415439"></a>

## FCollisionStructureManager::NewSimplicial

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 41 · prototype

```
FSimplicial * FCollisionStructureManager::NewSimplicial(const Chaos::FParticles & Vertices,const Chaos::FTriangleMesh & TriMesh,const Chaos::FImplicitObject * Implicit,const int32 CollisionParticlesMaxInput)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400265)

Комментарий исходника

```
Culls particles inside \p Implicit, and coincident particles (defined by 
being within 1/20'th of the size of the domain from one another), truncates
at \p CollisionParticlesMaxInput, and returns a bounding volume hierarchy
of the remainder.
```

<a id="sym-1415440"></a>

## FCollisionStructureManager::NewSimplicial

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 51 · prototype

```
FSimplicial * FCollisionStructureManager::NewSimplicial(const Chaos::FParticles & AllParticles,const TManagedArray<int32> & BoneMap,const ECollisionTypeEnum CollisionType,Chaos::FTriangleMesh & TriMesh,const float CollisionParticlesFraction)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400266)

Комментарий исходника

```
Culls particles by importance (See \c FTriangleMesh::GetVertexImportanceOrdering()),
and returns a bounding volume hierarchy of the remainder.
```

<a id="sym-1415441"></a>

## FCollisionStructureManager::UpdateImplicitFlags

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 62 · prototype

```
void FCollisionStructureManager::UpdateImplicitFlags(FImplicit * Implicit,const ECollisionTypeEnum CollisionType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400267)

Комментарий исходника

```
Calls \c SetDoCollide(false) and \c SetConvex(false) on \p Implicit if 
\p CollisionType is \c ECollisionTypeEnum::Chaos_Surface_Volumetric.
```

<a id="sym-1415442"></a>

## FCollisionStructureManager::NewImplicit

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 81 · prototype

```
Chaos::FImplicitObjectRef FCollisionStructureManager::NewImplicit(Chaos::FErrorReporter ErrorReporter,const Chaos::FParticles & MeshParticles,const Chaos::FTriangleMesh & TriMesh,const FBox & CollisionBounds,const Chaos::FReal Radius,const int32 MinRes,const int32 MaxRes,const float CollisionObjectReduction,const ECollisionTypeEnum CollisionType,const EImplicitTypeEnum ImplicitType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400268)

Комментарий исходника

```
Build a box, sphere, or level set based on \p ImplicitType.

\p ErrorReporter - level set only
\p MeshParticles - level set only
\p TriMesh - level set only
\p CollisionBounds - box and level set
\p Radius - sphere only
\p MinRes - level set only
\p MaxRes - level set only
\p CollisionObjectReduction - shrink percentage; value of 10 reduces by 
   10%, 0 does nothing, 100 shrinks to zero.
\p CollisionType - param forwarded to \c UpdateImplictFlags().
\p ImplicitType - type of implicit shape to build.
```

<a id="sym-1415443"></a>

## FCollisionStructureManager::NewImplicitBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 93 · prototype

```
Chaos::FImplicitObjectRef FCollisionStructureManager::NewImplicitBox(const FBox & CollisionBounds,const float CollisionObjectReduction,const ECollisionTypeEnum CollisionType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400269)

<a id="sym-1415444"></a>

## FCollisionStructureManager::NewImplicitSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 98 · prototype

```
Chaos::FImplicitObjectRef FCollisionStructureManager::NewImplicitSphere(const Chaos::FReal Radius,const float CollisionObjectReduction,const ECollisionTypeEnum CollisionType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400270)

<a id="sym-1415445"></a>

## FCollisionStructureManager::NewImplicitCapsule

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 103 · prototype

```
Chaos::FImplicitObjectRef FCollisionStructureManager::NewImplicitCapsule(const Chaos::FReal Radius,const Chaos::FReal Length,const float CollisionObjectReduction,const ECollisionTypeEnum CollisionType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400272)

<a id="sym-1415446"></a>

## FCollisionStructureManager::NewImplicitCapsule

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 109 · prototype

```
Chaos::FImplicitObjectRef FCollisionStructureManager::NewImplicitCapsule(const FBox & CollisionBounds,const float CollisionObjectReduction,const ECollisionTypeEnum CollisionType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400273)

<a id="sym-1415447"></a>

## FCollisionStructureManager::NewImplicitConvex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 114 · prototype

```
Chaos::FImplicitObjectRef FCollisionStructureManager::NewImplicitConvex(const TArray<int32> & ConvexIndices,const TManagedArray<Chaos::FConvexPtr> * ConvexGeometry,const ECollisionTypeEnum CollisionType,const FTransform & MassTransform,const Chaos::FReal CollisionMarginFraction,const float CollisionObjectReduction)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400271)

<a id="sym-1415448"></a>

## FCollisionStructureManager::NewImplicitLevelset

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 122 · prototype

```
Chaos::FImplicitObjectRef FCollisionStructureManager::NewImplicitLevelset(Chaos::FErrorReporter ErrorReporter,const Chaos::FParticles & MeshParticles,const Chaos::FTriangleMesh & TriMesh,const FBox & CollisionBounds,const int32 MinRes,const int32 MaxRes,const float CollisionObjectReduction,const ECollisionTypeEnum CollisionType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400274)

<a id="sym-1415449"></a>

## FCollisionStructureManager::NewLevelset

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 132 · prototype

```
Chaos::FLevelSetRef FCollisionStructureManager::NewLevelset(Chaos::FErrorReporter ErrorReporter,const Chaos::FParticles & MeshParticles,const Chaos::FTriangleMesh & TriMesh,const FBox & CollisionBounds,const int32 MinRes,const int32 MaxRes,const ECollisionTypeEnum CollisionType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400275)

<a id="sym-1415450"></a>

## FCollisionStructureManager::CalculateUnitMassInertiaTensor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 141 · prototype

```
FVector FCollisionStructureManager::CalculateUnitMassInertiaTensor(const FBox & BoundingBox,const Chaos::FReal Radius,const EImplicitTypeEnum ImplicitType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400276)

<a id="sym-1415451"></a>

## FCollisionStructureManager::CalculateVolume

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionCollisionStructureManager.h, строка 146 · prototype

```
Chaos::FReal FCollisionStructureManager::CalculateVolume(const FBox & BoundingBox,const Chaos::FReal Radius,const EImplicitTypeEnum ImplicitType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400277)

<a id="sym-1415452"></a>

## FGeometryCollectionConnectionGraphGenerator::UpdateConnectivityGraph

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConnectionGraphUtility.h, строка 14 · prototype

```
void FGeometryCollectionConnectionGraphGenerator::UpdateConnectivityGraph(FGeometryCollection & Collection,int32 ClusterTransformIndex,EClusterUnionMethod ConnectionMethod)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400278)

<a id="sym-1415453"></a>

## FGeometryCollectionConnectionGraphGenerator::ComputeConnectivityGraph

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConnectionGraphUtility.h, строка 25 · prototype

```
FConnectionGraph FGeometryCollectionConnectionGraphGenerator::ComputeConnectivityGraph(const FGeometryCollection & Collection,int32 ClusterTransformIndex,EClusterUnionMethod ConnectionMethod)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400279)

<a id="sym-1415454"></a>

## FGeometryCollectionConnectionGraphGenerator::ConnectChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConnectionGraphUtility.h, строка 26 · prototype

```
void FGeometryCollectionConnectionGraphGenerator::ConnectChildren(FConnectionGraph & Graph,const TArray<int32> & Children,int32 ChildIndexA,int32 ChildIndexB)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400280)

<a id="sym-1415455"></a>

## FGeometryCollectionConnectionGraphGenerator::ComputeVoronoiNeighbors

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConnectionGraphUtility.h, строка 27 · prototype

```
FVoronoiNeighbors FGeometryCollectionConnectionGraphGenerator::ComputeVoronoiNeighbors(const FGeometryCollection & Collection,int32 ClusterTransformIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400281)

<a id="sym-1415456"></a>

## FGeometryCollectionConnectionGraphGenerator::ComputeConnectivityGraphUsingDelaunayTriangulation

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConnectionGraphUtility.h, строка 28 · prototype

```
void FGeometryCollectionConnectionGraphGenerator::ComputeConnectivityGraphUsingDelaunayTriangulation(FConnectionGraph & Graph,const FGeometryCollection & Collection,int32 ClusterTransformIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400282)

<a id="sym-1415457"></a>

## FGeometryCollectionConnectionGraphGenerator::FixConnectivityGraphUsingDelaunayTriangulation

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConnectionGraphUtility.h, строка 29 · prototype

```
void FGeometryCollectionConnectionGraphGenerator::FixConnectivityGraphUsingDelaunayTriangulation(FConnectionGraph & Graph,const FGeometryCollection & Collection,int32 ClusterTransformIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400283)

<a id="sym-1415458"></a>

## FGeometryCollectionConnectionGraphGenerator::UpdateConnectivityGraphUsingPointImplicit

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConnectionGraphUtility.h, строка 30 · prototype

```
void FGeometryCollectionConnectionGraphGenerator::UpdateConnectivityGraphUsingPointImplicit(FConnectionGraph & Graph,const FGeometryCollection & Collection,int32 ClusterTransformIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400287)

<a id="sym-1415459"></a>

## FGeometryCollectionConnectionGraphGenerator::CommitToCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConnectionGraphUtility.h, строка 31 · prototype

```
void FGeometryCollectionConnectionGraphGenerator::CommitToCollection(FConnectionGraph & Graph,FGeometryCollection & Collection,int32 ClusterTransformIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400288)

<a id="sym-1415460"></a>

## FGeometryCollectionConvexPropertiesInterface::FGeometryCollectionConvexPropertiesInterface

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexPropertiesInterface.h, строка 44 · prototype

```
FGeometryCollectionConvexPropertiesInterface::FGeometryCollectionConvexPropertiesInterface(FManagedArrayCollection * InGeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400289)

<a id="sym-1415461"></a>

## FGeometryCollectionConvexPropertiesInterface::InitializeInterface

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexPropertiesInterface.h, строка 46 · prototype

```
void FGeometryCollectionConvexPropertiesInterface::InitializeInterface()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400290)

<a id="sym-1415462"></a>

## FGeometryCollectionConvexPropertiesInterface::CleanInterfaceForCook

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexPropertiesInterface.h, строка 48 · prototype

```
void FGeometryCollectionConvexPropertiesInterface::CleanInterfaceForCook()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400293)

<a id="sym-1415463"></a>

## FGeometryCollectionConvexPropertiesInterface::RemoveInterfaceAttributes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexPropertiesInterface.h, строка 50 · prototype

```
void FGeometryCollectionConvexPropertiesInterface::RemoveInterfaceAttributes()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400294)

<a id="sym-1415464"></a>

## FGeometryCollectionConvexPropertiesInterface::GetConvexProperties

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexPropertiesInterface.h, строка 52 · prototype

```
FConvexCreationProperties FGeometryCollectionConvexPropertiesInterface::GetConvexProperties(int TransformGroupIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400295)

<a id="sym-1415465"></a>

## FGeometryCollectionConvexPropertiesInterface::SetConvexProperties

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexPropertiesInterface.h, строка 53 · prototype

```
void FGeometryCollectionConvexPropertiesInterface::SetConvexProperties(const FConvexCreationProperties &,int TransformGroupIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400296)

<a id="sym-1415466"></a>

## FGeometryCollectionConvexPropertiesInterface::SetDefaultProperty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexPropertiesInterface.h, строка 56 · prototype

```
void FGeometryCollectionConvexPropertiesInterface::SetDefaultProperty()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400291)

<a id="sym-1415467"></a>

## FGeometryCollectionConvexPropertiesInterface::GetDefaultProperty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexPropertiesInterface.h, строка 57 · prototype

```
FConvexCreationProperties FGeometryCollectionConvexPropertiesInterface::GetDefaultProperty() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400292)

<a id="sym-1415468"></a>

## UE::GeometryCollectionConvexUtility::HullIntersectionStats

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 80 · prototype

```
void UE::GeometryCollectionConvexUtility::HullIntersectionStats(const::Chaos::FConvex * HullA,const::Chaos::FConvex * HullB,float HullBExpansion,float & OutArea,float & OutMaxArea,float & OutSharpContact,float & OutMaxSharpContact)
```

Комментарий исходника

```
Compute surface area and contact estimates for two convex hulls in the same local space, with the second hull optionally expanded
```

<a id="sym-1415469"></a>

## UE::GeometryCollectionConvexUtility::IntersectConvexHulls

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 84 · prototype

```
void UE::GeometryCollectionConvexUtility::IntersectConvexHulls(::Chaos::FConvex * ResultHull,const::Chaos::FConvex * ClipHull,float ClipHullOffset,const::Chaos::FConvex * UpdateHull,const FTransform * ClipHullTransform=nullptr,const FTransform * UpdateHullTransform=nullptr,const FTransform * UpdateToResultTransform=nullptr,double SimplificationDistanceThreshold=0.0)
```

Комментарий исходника

```
Compute the intersection of ClipHull and UpdateHull, with ClipHull optionally offset, and place the result in ResultHull. Note ResultHull can point to the same FConvex as UpdateHull.
If optional transforms are provided, ClipHull will be transformed into the local space of UpdateHull, and finally transformed by UpdateToResultTransform. Otherwise, all FConvex are assumed to be in the same coordinate space.
```

<a id="sym-1415470"></a>

## UE::GeometryCollectionConvexUtility::GetExistingConvexHullsInSharedSpace

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 89 · prototype

```
bool UE::GeometryCollectionConvexUtility::GetExistingConvexHullsInSharedSpace(const FManagedArrayCollection * Collection,FConvexHulls & OutConvexHulls,bool bLeafOnly=false)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400400)

Комментарий исходника

```
Get the existing convex hulls from the collection, transformed to the global/shared space of the overall collection
@param bLeafOnly		Only include the convex hulls of leaf (rigid) nodes
```

<a id="sym-1415471"></a>

## FGeometryCollectionConvexUtility::GetValidConvexHullData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 104 · prototype

```
FGeometryCollectionConvexData FGeometryCollectionConvexUtility::GetValidConvexHullData(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400299)

Комментарий исходника

```
Ensure that convex hull data exists for the Geometry Collection and construct it if not (or if some data is missing.
```

<a id="sym-1415472"></a>

## FGeometryCollectionConvexUtility::GetConvexHullDataIfPresent

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 107 · prototype

```
TOptional<FGeometryCollectionConvexData> FGeometryCollectionConvexUtility::GetConvexHullDataIfPresent(FManagedArrayCollection * GeometryCollection)
```

Комментарий исходника

```
Get convex hull data for the Geometry Collection if it is present
```

<a id="sym-1415473"></a>

## FGeometryCollectionConvexUtility::HasConvexHullData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 110 · prototype

```
bool FGeometryCollectionConvexUtility::HasConvexHullData(const FManagedArrayCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400298)

Комментарий исходника

```
@return true if convex hull data is present
```

<a id="sym-1415474"></a>

## FGeometryCollectionConvexUtility::CreateNonOverlappingConvexHullData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 123 · prototype

```
FGeometryCollectionConvexData FGeometryCollectionConvexUtility::CreateNonOverlappingConvexHullData(FGeometryCollection * GeometryCollection,double FractionAllowRemove=.3,double SimplificationDistanceThreshold=0.0,double CanExceedFraction=.5,EConvexOverlapRemoval OverlapRemovalMethod=EConvexOverlapRemoval::All,double OverlapRemovalShrinkPercent=0.0,UE::GeometryCollectionConvexUtility::FConvexHulls * ComputedLeafHullsToModify=nullptr)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400342)

Комментарий исходника

```
Create non-overlapping convex hull data for all transforms in the geometry collection (except transforms where it would be better to just use the hulls of the children) 

@param GeometryCollection					The collection to add convex hulls to
@param FractionAllowRemove					The fraction of a convex body we can cut away to remove overlaps with neighbors, before we fall back to using the hulls of the children directly.  (Does not affect leaves of hierarchy)
@param SimplificationDistanceThreshold		Approximate minimum distance between vertices, below which we remove vertices to generate a simpler convex shape.  If 0.0, no simplification will occur.
@param CanExceedFraction					The fraction by which the convex body volume on a cluster can exceed the volume of the geometry under that cluster (a value of 1 == exceed by 100% == convex hull has 2x the volume of the geometry)
@param OverlapRemovalMethod				If bRemoveOverlaps, control which overlaps are removed
@param OverlapRemovalShrinkPercent			Compute overlaps based on objects shrunk by this percentage, so objects that would not overlap with this value set as their 'Collision Object Reduction Percentage' will not be cut
@param ComputedLeafHullsToModify			Optional pre-computed hulls for geometry of rigid leaves, in the top-level coordinate space of the geometry collection. If passed in, the data will be updated and moved.
```

<a id="sym-1415475"></a>

## FGeometryCollectionConvexUtility::FClusterConvexHullSettings::FClusterConvexHullSettings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 128 · prototype

```
FGeometryCollectionConvexUtility::FClusterConvexHullSettings::FClusterConvexHullSettings()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415476"></a>

## FGeometryCollectionConvexUtility::FClusterConvexHullSettings::FClusterConvexHullSettings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 129 · function

```
FGeometryCollectionConvexUtility::FClusterConvexHullSettings::FClusterConvexHullSettings(int32 ConvexCount,double ErrorToleranceInCm,bool bUseExternalCollisionIfAvailable=true)
```

AST · строки 129–131

```
130 Инициализирует — : ConvexCount(ConvexCount), ErrorToleranceInCm(ErrorToleranceInCm), bUseExternalCollisionIfAvailable(bUseExternalCollisionIfAvailable)
131 Пустое тело функции.
```

<a id="sym-1415477"></a>

## FGeometryCollectionConvexUtility::GenerateClusterConvexHullsFromChildrenHulls

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 147 · prototype

```
void FGeometryCollectionConvexUtility::GenerateClusterConvexHullsFromChildrenHulls(FGeometryCollection & Collection,const FClusterConvexHullSettings & Settings,const TArrayView<const int32> TransformSubset)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400350)

<a id="sym-1415478"></a>

## FGeometryCollectionConvexUtility::GenerateClusterConvexHullsFromChildrenHulls

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 148 · prototype

```
void FGeometryCollectionConvexUtility::GenerateClusterConvexHullsFromChildrenHulls(FGeometryCollection & Collection,const FClusterConvexHullSettings & Settings)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400351)

<a id="sym-1415479"></a>

## FGeometryCollectionConvexUtility::GenerateClusterConvexHullsFromLeafHulls

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 149 · prototype

```
void FGeometryCollectionConvexUtility::GenerateClusterConvexHullsFromLeafHulls(FGeometryCollection & Collection,const FClusterConvexHullSettings & Settings,const TArrayView<const int32> OptionalTransformSubset)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400352)

<a id="sym-1415480"></a>

## FGeometryCollectionConvexUtility::GenerateClusterConvexHullsFromLeafHulls

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 150 · prototype

```
void FGeometryCollectionConvexUtility::GenerateClusterConvexHullsFromLeafHulls(FGeometryCollection & Collection,const FClusterConvexHullSettings & Settings)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400353)

<a id="sym-1415481"></a>

## FGeometryCollectionConvexUtility::MergeHullsOnTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 167 · prototype

```
void FGeometryCollectionConvexUtility::MergeHullsOnTransforms(FManagedArrayCollection & Collection,const FGeometryCollectionConvexUtility::FMergeConvexHullSettings & Settings,bool bRestrictToSelection,const TArrayView<const int32> OptionalTransformSelection,UE::Geometry::FSphereCovering * OptionalSphereCoveringOut=nullptr)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400364)

Комментарий исходника

```
Merge convex hulls that are currently on each (selected) transform. If convex hulls are not present, does nothing.
@params OptionalSphereCoveringOut		If non-null, will be filled with spheres from all used sphere covering.
```

<a id="sym-1415482"></a>

## FGeometryCollectionConvexUtility::FIntersectionFilters::FIntersectionFilters

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 173 · function

```
FGeometryCollectionConvexUtility::FIntersectionFilters::FIntersectionFilters()
```

AST · строки 173–174

```
173 Инициализирует — : OnlyIntersectIfComputedIsSmallerFactor(1.0), MinExternalVolumeToIntersect(0.0)
174 Пустое тело функции.
```

<a id="sym-1415483"></a>

## FGeometryCollectionConvexUtility::FConvexDecompositionSettings::FConvexDecompositionSettings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 182 · prototype

```
FGeometryCollectionConvexUtility::FConvexDecompositionSettings::FConvexDecompositionSettings()
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415484"></a>

## FGeometryCollectionConvexUtility::FLeafConvexHullSettings::FLeafConvexHullSettings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 238 · function

```
FGeometryCollectionConvexUtility::FLeafConvexHullSettings::FLeafConvexHullSettings()
```

AST · строки 238–239

```
238 Инициализирует — : SimplificationDistanceThreshold(1.0), GenerateMethod(EGenerateConvexMethod::ExternalCollision)
239 Пустое тело функции.
```

<a id="sym-1415485"></a>

## FGeometryCollectionConvexUtility::FLeafConvexHullSettings::FLeafConvexHullSettings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 241 · function

```
FGeometryCollectionConvexUtility::FLeafConvexHullSettings::FLeafConvexHullSettings(double SimplificationDistanceThreshold,EGenerateConvexMethod GenerateMethod=EGenerateConvexMethod::ExternalCollision)
```

AST · строки 241–244

```
241 Инициализирует — : SimplificationDistanceThreshold(SimplificationDistanceThreshold), GenerateMethod(GenerateMethod)
244 Пустое тело функции.
```

<a id="sym-1415486"></a>

## FGeometryCollectionConvexUtility::GenerateLeafConvexHulls

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 268 · prototype

```
void FGeometryCollectionConvexUtility::GenerateLeafConvexHulls(FGeometryCollection & Collection,bool bRestrictToSelection,const TArrayView<const int32> TransformSubset,const FLeafConvexHullSettings & Settings,TArray<FSphereCoveringInfo> * OutComputedNavigableSpheres=nullptr)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400345)

<a id="sym-1415487"></a>

## FGeometryCollectionConvexUtility::GetConvexHull

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 275 · prototype

```
Chaos::FConvexPtr FGeometryCollectionConvexUtility::GetConvexHull(const FGeometryCollection * GeometryCollection,int32 GeometryIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400370)

Комментарий исходника

```
Returns the convex hull of the vertices contained in the specified geometry.
```

<a id="sym-1415488"></a>

## FGeometryCollectionConvexUtility::FindConvexHull

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 278 · function

```
TUniquePtr<Chaos::FConvex> FGeometryCollectionConvexUtility::FindConvexHull(const FGeometryCollection * GeometryCollection,int32 GeometryIndex)
```

AST · строки 278–282

```
280 Вызывает check(false)
281 Возвращает nullptr
```

<a id="sym-1415489"></a>

## FGeometryCollectionConvexUtility::CopyConvexHulls

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 292 · prototype

```
bool FGeometryCollectionConvexUtility::CopyConvexHulls(FManagedArrayCollection & Collection,const TArray<int32> & TransformIndices,const FManagedArrayCollection & SourceCollection,const TArray<int32> & SourceTransformIndices,bool bSkipIfEmpty=false)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400371)

Комментарий исходника

```
Copy convex hulls on the specified transforms from a source collection to the collection 
@param GeometryCollection The collection to copy convex hulls to
@param TransformIndices The transforms on the GeometryCollection to update w/ copied convex hulls. Must be same length as SourceTransformIndices array.
@param SourceCollection The collection to copy convex hulls from
@param SourceTransformIndices The transforms on the SourceCollection to copy from. Must be same length as TransformIndices array.
@param bSkipIfEmpty Whether to skip copying from transforms that have no convex hulls
```

<a id="sym-1415490"></a>

## FGeometryCollectionConvexUtility::RemoveConvexHulls

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 296 · prototype

```
void FGeometryCollectionConvexUtility::RemoveConvexHulls(FManagedArrayCollection * GeometryCollection,const TArray<int32> & TransformsToClearHullsFrom)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400372)

Комментарий исходника

```
Delete the convex hulls pointed at by the transform indices provided.
```

<a id="sym-1415491"></a>

## FGeometryCollectionConvexUtility::RemoveEmptyConvexHulls

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 299 · prototype

```
void FGeometryCollectionConvexUtility::RemoveEmptyConvexHulls(FManagedArrayCollection & GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400373)

Комментарий исходника

```
Delete the convex hulls that are null
```

<a id="sym-1415492"></a>

## FGeometryCollectionConvexUtility::SetDefaults

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 302 · prototype

```
void FGeometryCollectionConvexUtility::SetDefaults(FGeometryCollection * GeometryCollection,FName Group,uint32 StartSize,uint32 NumElements)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400374)

Комментарий исходника

```
Set default values for convex hull related managed arrays.
```

<a id="sym-1415493"></a>

## FGeometryCollectionConvexUtility::GetCustomConvexFlags

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 305 · prototype

```
TManagedArray<int32> * FGeometryCollectionConvexUtility::GetCustomConvexFlags(FGeometryCollection * GeometryCollection,bool bAddIfMissing=false)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400375)

Комментарий исходника

```
Get the HasCustomConvex flags.  If they're missing, either add them (if bAddIfMissing) or return nullptr
```

<a id="sym-1415494"></a>

## FGeometryCollectionConvexUtility::ValidateConvexData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 308 · prototype

```
bool FGeometryCollectionConvexUtility::ValidateConvexData(const FManagedArrayCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400369)

Комментарий исходника

```
@return true if the GeometryCollection has convex data with no null pointers and no invalid indices
```

<a id="sym-1415495"></a>

## FGeometryCollectionConvexUtility::SetVolumeAttributes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 311 · prototype

```
void FGeometryCollectionConvexUtility::SetVolumeAttributes(FManagedArrayCollection * Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400379)

Комментарий исходника

```
Set Volume and Size attributes on the Collection (will be called by CreateNonOverlappingConvexHullData -- Volumes must be up to date for convex calc)
```

<a id="sym-1415496"></a>

## FGeometryCollectionConvexUtility::CopyChildConvexes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 324 · prototype

```
void FGeometryCollectionConvexUtility::CopyChildConvexes(const FGeometryCollection * FromCollection,const TArrayView<const int32> & FromTransformIdx,FGeometryCollection * ToCollection,const TArrayView<const int32> & ToTransformIdx,bool bLeafOnly)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400376)

Комментарий исходника

```
Copy convex hulls from *below* FromTransformIdx over to all live at ToTransformIdx.
The two geometry collections can be the same but do not need to be.
Note: This will also set HasCustomConvex flags for the ToTransformIdx.

@param FromCollection	The collection to copy from
@param FromTransformIdx	The transform indices whose child nodes should be copied from (or, if it's a leaf, the hull on the leaf will be copied instead)
@param ToCollection		The collection to copy to (can be the same as FromCollection)
@param ToTransformIdx	The transform indices whose convexes will be replaced with *copies* of the child convexes.  Must be same length as FromTransformIdx; can be the same array.
@param bLeafOnly			If true, we will only collect convexes from leaf bones, not from clusters.
```

<a id="sym-1415497"></a>

## FGeometryCollectionConvexUtility::ComputeLeafHulls

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 340 · prototype

```
UE::GeometryCollectionConvexUtility::FConvexHulls FGeometryCollectionConvexUtility::ComputeLeafHulls(FGeometryCollection * GeometryCollection,const TArray<FTransform> & GlobalTransformArray,double SimplificationDistanceThreshold=0.0,double OverlapRemovalShrinkPercent=0.0,TFunction<bool (int32)> SkipBoneFn=nullptr,const FConvexDecompositionSettings * OptionalDecompositionSettings=nullptr,const TArray<FTransformedConvex> * OptionalIntersectConvexHulls=nullptr,const TArray<TSet<int32>> * OptionalTransformToIntersectHulls=nullptr,TArray<FGeometryCollectionConvexUtility::FSphereCoveringInfo> * OutComputedNavigableSpheres=nullptr)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400339)

Комментарий исходника

```
Compute just the hulls of the leaf / rigid nodes that hold geometry directly, with no cluster hulls and no overlap removal by cutting
This is an initial step of several algorithms: The CreateNonOverlappingConvexHullData function as well as convex-based proximity detection (TODO: and the auto-embed algorithm?)
(TODO: Make auto-embed use this instead of the full hulls?)
@param GlobalTransformArray				GeometryCollection's transforms to global space, as computed by GeometryCollectionAlgo::GlobalMatrices
@param SkipBoneFn						Indicator function returns true for transform indices that do not need a convex hull to be computed, if non-null
@param OptionalDecompositionSettings		Optionally generate multiple convex hulls per transform, if these settings are provided
@param OptionalIntersectConvexHulls		Convex hulls to optionally intersect with the computed hulls, so that the resulting hulls will not extend outside of these provided hulls.
@param OptionalTransformToIntersectHulls	Mapping from transforms to the OptionalIntersectConvexHulls
```

<a id="sym-1415498"></a>

## FGeometryCollectionConvexUtility::ConvertImplicitToConvexArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 350 · prototype

```
void FGeometryCollectionConvexUtility::ConvertImplicitToConvexArray(const Chaos::FImplicitObject & InImplicit,const FTransform & Transform,TArray<FTransformedConvex> & InOutConvex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400381)

Комментарий исходника

```
generate a list of convex out of a hierarchy of implciit shapes
suported shapes are scaled / transformed implicits as well as Boxes, convexes, spheres and capsules
levelset, tapered capsule, cylinder, heightfields and trimesh are not supported
array will not be erased and convex will be added if any already exists
```

<a id="sym-1415499"></a>

## FGeometryCollectionConvexUtility::ConvertScaledImplicitToConvexArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 353 · prototype

```
void FGeometryCollectionConvexUtility::ConvertScaledImplicitToConvexArray(const Chaos::FImplicitObject & Implicit,const FTransform & WorldSpaceTransform,bool bInstanced,TArray<FTransformedConvex> & InOutConvex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400382)

<a id="sym-1415500"></a>

## FGeometryCollectionConvexUtility::ConvertInstancedImplicitToConvexArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 358 · prototype

```
void FGeometryCollectionConvexUtility::ConvertInstancedImplicitToConvexArray(const Chaos::FImplicitObject & Implicit,const FTransform & Transform,TArray<FTransformedConvex> & InOutConvex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400383)

<a id="sym-1415501"></a>

## FGeometryCollectionConvexUtility::CreateConvexHullAttributesIfNeeded

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 363 · prototype

```
void FGeometryCollectionConvexUtility::CreateConvexHullAttributesIfNeeded(FManagedArrayCollection & GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400338)

<a id="sym-1415502"></a>

## FGeometryCollectionConvexUtility::GenerateClusterConvexHullsFromLeafOrChildrenHullsInternal

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionConvexUtility.h, строка 366 · prototype

```
void FGeometryCollectionConvexUtility::GenerateClusterConvexHullsFromLeafOrChildrenHullsInternal(FGeometryCollection & Collection,const FClusterConvexHullSettings & Settings,bool bOnlySubset,bool bUseDirectChildren,const TArrayView<const int32> OptionalTransformSubset)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400354)

Комментарий исходника

```
Implementation for GenerateClusterConvexHullsFromLeafHulls, supporting the full-collection and subset cases
```

<a id="sym-1415503"></a>

## FGeometryCollectionProximityPropertiesInterface::FGeometryCollectionProximityPropertiesInterface

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityPropertiesInterface.h, строка 45 · prototype

```
FGeometryCollectionProximityPropertiesInterface::FGeometryCollectionProximityPropertiesInterface(FGeometryCollection * InGeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400402)

<a id="sym-1415504"></a>

## FGeometryCollectionProximityPropertiesInterface::InitializeInterface

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityPropertiesInterface.h, строка 47 · prototype

```
void FGeometryCollectionProximityPropertiesInterface::InitializeInterface()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400403)

<a id="sym-1415505"></a>

## FGeometryCollectionProximityPropertiesInterface::CleanInterfaceForCook

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityPropertiesInterface.h, строка 49 · prototype

```
void FGeometryCollectionProximityPropertiesInterface::CleanInterfaceForCook()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400404)

<a id="sym-1415506"></a>

## FGeometryCollectionProximityPropertiesInterface::RemoveInterfaceAttributes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityPropertiesInterface.h, строка 51 · prototype

```
void FGeometryCollectionProximityPropertiesInterface::RemoveInterfaceAttributes()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400405)

<a id="sym-1415507"></a>

## FGeometryCollectionProximityPropertiesInterface::GetProximityProperties

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityPropertiesInterface.h, строка 53 · prototype

```
FProximityProperties FGeometryCollectionProximityPropertiesInterface::GetProximityProperties() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400406)

<a id="sym-1415508"></a>

## FGeometryCollectionProximityPropertiesInterface::SetProximityProperties

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityPropertiesInterface.h, строка 54 · prototype

```
void FGeometryCollectionProximityPropertiesInterface::SetProximityProperties(const FProximityProperties &)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400407)

<a id="sym-1415509"></a>

## FGeometryCollectionProximityUtility::FGeometryCollectionProximityUtility

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityUtility.h, строка 55 · prototype

```
FGeometryCollectionProximityUtility::FGeometryCollectionProximityUtility(FGeometryCollection * InCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400432)

<a id="sym-1415510"></a>

## FGeometryCollectionProximityUtility::UpdateProximity

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityUtility.h, строка 57 · prototype

```
void FGeometryCollectionProximityUtility::UpdateProximity(UE::GeometryCollectionConvexUtility::FConvexHulls * OptionalComputedHulls=nullptr)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400442)

<a id="sym-1415511"></a>

## FGeometryCollectionProximityUtility::RequireProximity

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityUtility.h, строка 60 · prototype

```
void FGeometryCollectionProximityUtility::RequireProximity(UE::GeometryCollectionConvexUtility::FConvexHulls * OptionalComputedHulls=nullptr)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400433)

Комментарий исходника

```
Update proximity data if it is not already present
```

<a id="sym-1415512"></a>

## FGeometryCollectionProximityUtility::InvalidateProximity

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityUtility.h, строка 62 · prototype

```
void FGeometryCollectionProximityUtility::InvalidateProximity()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400434)

<a id="sym-1415513"></a>

## FGeometryCollectionProximityUtility::EnumerateNeighbors

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityUtility.h, строка 64 · prototype

```
void FGeometryCollectionProximityUtility::EnumerateNeighbors(const Chaos::Facades::FCollectionHierarchyFacade & Hierarchy,int32 BoneIdx,TFunctionRef<void (int32)> NeighborFunc,bool bIncludeNeighborsInParentLevels=true,bool bFilterDuplicates=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400436)

<a id="sym-1415514"></a>

## FGeometryCollectionProximityUtility::ComputePreciseProximity

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityUtility.h, строка 67 · prototype

```
TArray<TSet<int32>> FGeometryCollectionProximityUtility::ComputePreciseProximity(const FGeometryCollection & InCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400441)

Комментарий исходника

```
Method to compute the precise proximity, regardless of the proximity configuration on the collection
```

<a id="sym-1415515"></a>

## FGeometryCollectionProximityUtility::FGeometryContactEdge::FGeometryContactEdge

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityUtility.h, строка 82 · prototype

```
FGeometryCollectionProximityUtility::FGeometryContactEdge::FGeometryContactEdge()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415516"></a>

## FGeometryCollectionProximityUtility::FGeometryContactEdge::FGeometryContactEdge

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityUtility.h, строка 83 · function

```
FGeometryCollectionProximityUtility::FGeometryContactEdge::FGeometryContactEdge(int32 GeoIdxA,int32 GeoIdxB,float ContactArea,float MaxContactArea,float SharpContactWidth,float MaxSharpContact)
```

AST · строки 83–85

```
83 Инициализирует — : GeometryIndices{ GeoIdxA, GeoIdxB }, ContactArea(ContactArea), MaxContactArea(MaxContactArea), SharpContactWidth(SharpContactWidth), MaxSharpContact(MaxSharpContact)
85 Пустое тело функции.
```

<a id="sym-1415517"></a>

## FGeometryCollectionProximityUtility::ComputeConvexGeometryContactFromProximity

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityUtility.h, строка 88 · prototype

```
TArray<FGeometryContactEdge> FGeometryCollectionProximityUtility::ComputeConvexGeometryContactFromProximity(FGeometryCollection * Collection,float DistanceTolerance,UE::GeometryCollectionConvexUtility::FConvexHulls & LocalHulls)
```

Комментарий исходника

```
Note: This computes connections from lower to higher geometry indices, assuming connections are symmetric
```

<a id="sym-1415518"></a>

## FGeometryCollectionProximityUtility::CopyProximityToConnectionGraph

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityUtility.h, строка 91 · prototype

```
void FGeometryCollectionProximityUtility::CopyProximityToConnectionGraph(const TArray<FGeometryContactEdge> * ContactEdges=nullptr)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400439)

Комментарий исходника

```
@param ContactEdges	Optional pre-computed proximity contact edges, to be used for computing contact areas on the connection graph edges
```

<a id="sym-1415519"></a>

## FGeometryCollectionProximityUtility::ClearConnectionGraph

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionProximityUtility.h, строка 92 · prototype

```
void FGeometryCollectionProximityUtility::ClearConnectionGraph()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400435)

<a id="sym-1415520"></a>

## FGeometryCollectionSection::FGeometryCollectionSection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSection.h, строка 15 · function

```
FGeometryCollectionSection::FGeometryCollectionSection()
```

AST · строки 15–22

```
16 Инициализирует — : MaterialID(0) , FirstIndex(0) , NumTriangles(0) , MinVertexIndex(0) , MaxVertexIndex(0) , HitProxy(NULL)
22 Пустое тело функции.
```

<a id="sym-1415521"></a>

## operator <<

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSection.h, строка 25 · function

```
FArchive & operator <<(FArchive & Ar,FGeometryCollectionSection & Section)
```

Границы Ctags · строки 25–28

```
27 Возвращает Ar << Section.MaterialID << Section.FirstIndex << Section.NumTriangles << Section.MinVertexIndex << Section.MaxVertexIndex
```

<a id="sym-1415522"></a>

## FGeometryCollectionSection::Serialize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSection.h, строка 30 · function

```
bool FGeometryCollectionSection::Serialize(FArchive & Ar)
```

AST · строки 30–34

```
32 Операция — Ar << *this
33 Возвращает true
```

<a id="sym-1415523"></a>

## FGeometryCollectionSection::BuildMeshSections

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSection.h, строка 37 · prototype

```
TArray<FGeometryCollectionSection> FGeometryCollectionSection::BuildMeshSections(const FManagedArrayCollection & InCollection,const TArray<FIntVector> & InputIndices,const TArray<int32> & BaseMeshOriginalIndicesIndex,TArray<FIntVector> & RetIndices)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400446)

<a id="sym-1415524"></a>

## FCollectionLevelSetData::FCollectionLevelSetData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 20 · function

```
FCollectionLevelSetData::FCollectionLevelSetData()
```

AST · строки 20–25

```
21 Инициализирует — : MinLevelSetResolution(5) , MaxLevelSetResolution(10) , MinClusterLevelSetResolution(25) , MaxClusterLevelSetResolution(50)
25 Пустое тело функции.
```

<a id="sym-1415525"></a>

## FCollectionCollisionParticleData::FCollectionCollisionParticleData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 35 · function

```
FCollectionCollisionParticleData::FCollectionCollisionParticleData()
```

AST · строки 35–38

```
36 Инициализирует — : CollisionParticlesFraction(1.f) , MaximumCollisionParticles(60)
38 Пустое тело функции.
```

<a id="sym-1415526"></a>

## FCollectionCollisionTypeData::FCollectionCollisionTypeData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 48 · function

```
FCollectionCollisionTypeData::FCollectionCollisionTypeData()
```

AST · строки 48–56

```
49 Инициализирует — : CollisionType(ECollisionTypeEnum::Chaos_Surface_Volumetric) , ImplicitType(EImplicitTypeEnum::Chaos_Implicit_Sphere) , LevelSetData() , CollisionParticleData() , CollisionObjectReductionPercentage(0.f) , CollisionMarginFraction(0.f)
55 Пустое тело функции.
```

<a id="sym-1415527"></a>

## FSharedSimulationSizeSpecificData::FSharedSimulationSizeSpecificData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 68 · function

```
FSharedSimulationSizeSpecificData::FSharedSimulationSizeSpecificData()
```

AST · строки 68–73

```
69 Инициализирует — : MaxSize(0.f) , DamageThreshold(5000.f) , CollisionShapesData({ FCollectionCollisionTypeData() })
72 Пустое тело функции.
```

<a id="sym-1415528"></a>

## FSharedSimulationSizeSpecificData::operator <

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 79 · function

```
bool FSharedSimulationSizeSpecificData::operator <(const FSharedSimulationSizeSpecificData & Rhs) const
```

Результат определяет оператор < для левого операнда MaxSize и правого операнда Rhs.MaxSize.

AST · строки 79–79

```
79 Возвращает MaxSize < Rhs.MaxSize
```

<a id="sym-1415529"></a>

## FSharedSimulationParameters::FSharedSimulationParameters

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 93 · function

```
FSharedSimulationParameters::FSharedSimulationParameters()
```

AST · строки 93–106

```
94 Инициализирует — : MinimumMassClamp(0.1f) // todo : Expose to users with better initial values , MaximumMassClamp(1e5f) // todo : Expose to users with better initial values , MinimumBoundingExtentClamp(0.1f) // todo : Expose to users with better initial values , MaximumBoundingExtentClamp(1e6f) // todo : Expose to users with better initial values , MinimumInertiaTensorDiagonalClamp(UE_SMALL_NUMBER) // todo : Expose to users with better initial values , MaximumInertiaTensorDiagonalClamp(1e20f) // todo : Expose to users with better initial values , MaximumCollisionParticleCount(60) , Mass(1.0f) , bMassAsDensity(true) , bUseImportedCollisionImplicits(false)
105 Вызывает SizeSpecificData.AddDefaulted()
```

<a id="sym-1415530"></a>

## FSharedSimulationParameters::FSharedSimulationParameters

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 108 · function

```
FSharedSimulationParameters::FSharedSimulationParameters(ECollisionTypeEnum InCollisionType,EImplicitTypeEnum InImplicitType,int32 InMinLevelSetResolution,int32 InMaxLevelSetResolution,int32 InMinClusterLevelSetResolution,int32 InMaxClusterLevelSetResolution,bool InMassAsDensity,float InMass,float InMinimumMassClamp,float InMaximumMassClamp,float InMinimumBoundingExtentClamp,float InMaximumBoundingExtentClamp,float InMinimumInertiaTensorDiagonalClamp,float InMaximumInertiaTensorDiagonalClamp,float InCollisionParticlesFraction,int32 InMaximumCollisionParticleCount,float InCollisionMarginFraction,bool InUseImportedCollisionImplicits)
```

AST · строки 108–150

```
126 Инициализирует — : MinimumMassClamp(InMinimumMassClamp) , MaximumMassClamp(InMinimumMassClamp) , MinimumBoundingExtentClamp(InMinimumBoundingExtentClamp) , MaximumBoundingExtentClamp(InMinimumBoundingExtentClamp) , MinimumInertiaTensorDiagonalClamp(InMinimumInertiaTensorDiagonalClamp) , MaximumInertiaTensorDiagonalClamp(InMaximumInertiaTensorDiagonalClamp) , MaximumCollisionParticleCount(InMaximumCollisionParticleCount) , Mass(InMass) , bMassAsDensity(InMassAsDensity) , bUseImportedCollisionImplicits(InUseImportedCollisionImplicits)
137 Вызывает SizeSpecificData.AddDefaulted()
138 Если (ensure(SizeSpecificData.Num() && SizeSpecificData[0].CollisionShapesData.Num()))
140   Записывает в SizeSpecificData[0].CollisionShapesData[0].CollisionType значение InCollisionType
141   Записывает в SizeSpecificData[0].CollisionShapesData[0].ImplicitType значение InImplicitType
142   Записывает в SizeSpecificData[0].CollisionShapesData[0].CollisionMarginFraction значение InCollisionMarginFraction
143   Записывает в SizeSpecificData[0].CollisionShapesData[0].LevelSetData.MinLevelSetResolution значение InMinLevelSetResolution
144   Записывает в SizeSpecificData[0].CollisionShapesData[0].LevelSetData.MaxLevelSetResolution значение InMaxLevelSetResolution
145   Записывает в SizeSpecificData[0].CollisionShapesData[0].LevelSetData.MinClusterLevelSetResolution значение InMinClusterLevelSetResolution
146   Записывает в SizeSpecificData[0].CollisionShapesData[0].LevelSetData.MaxClusterLevelSetResolution значение InMaxClusterLevelSetResolution
147   Записывает в SizeSpecificData[0].CollisionShapesData[0].CollisionParticleData.CollisionParticlesFraction значение InCollisionParticlesFraction
148   Записывает в SizeSpecificData[0].CollisionShapesData[0].CollisionParticleData.MaximumCollisionParticles значение InMaximumCollisionParticleCount
```

<a id="sym-1415531"></a>

## FSharedSimulationParameters::MinimumVolumeClamp

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 164 · function

```
float FSharedSimulationParameters::MinimumVolumeClamp() const
```

AST · строки 164–164

```
164 Возвращает MinimumBoundingExtentClamp * MinimumBoundingExtentClamp * MinimumBoundingExtentClamp
```

<a id="sym-1415532"></a>

## FSharedSimulationParameters::MaximumVolumeClamp

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 165 · function

```
float FSharedSimulationParameters::MaximumVolumeClamp() const
```

AST · строки 165–165

```
165 Возвращает MaximumBoundingExtentClamp * MaximumBoundingExtentClamp * MaximumBoundingExtentClamp
```

<a id="sym-1415533"></a>

## FSimulationParameters::FSimulationParameters

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 172 · function

```
FSimulationParameters::FSimulationParameters()
```

AST · строки 172–252

```
173 Инициализирует — : Name("") PRAGMA_DISABLE_DEPRECATION_WARNINGS , RestCollection(nullptr) PRAGMA_ENABLE_DEPRECATION_WARNINGS , RestCollectionShared(nullptr) , WorldTransform(FTransform::Identity) , DamageThreshold({ 500000.f, 50000.f, 5000.f }) , InitialRootIndex(INDEX_NONE) , ClusterGroupIndex(0) , MaxClusterLevel(100) , MaxSimulatedLevel(100) , ObjectType(EObjectStateTypeEnum::Chaos_NONE) , InitialVelocityType(EInitialVelocityTypeEnum::Chaos_Initial_Velocity_None) , DamageModel(EDamageModelTypeEnum::Chaos_Damage_Model_UserDefined_Damage_Threshold) , DamageEvaluationModel(Chaos::EDamageEvaluationModel::StrainFromDamageThreshold) , ClusterConnectionMethod(Chaos::FClusterCreationParameters::EConnectionMethod::PointImplicit) , ConnectionGraphBoundsFilteringMargin(0) , CollisionGroup(0) , CollisionSampleFraction(1.0) , InitialLinearVelocity(FVector(0)) , InitialAngularVelocity(FVector(0)) , MaterialOverrideMassScaleMultiplier(1.0f) , Simulating(false) , EnableClustering(true) , bUseSizeSpecificDamageThresholds(false) , bUseMaterialDamageModifiers(false) , bUsePerClusterOnlyDamageThreshold(false) , StartAwake(true) , bForceUpdateActiveTransforms(false) , bGenerateBreakingData(false) , bGenerateCollisionData(false) , bGenerateTrailingData(false) , bGenerateCrumblingData(false) , bGenerateCrumblingChildrenData(false) , bGenerateGlobalBreakingData(false) , bGenerateGlobalCollisionData(false) , bGenerateGlobalCrumblingData(false) , bGenerateGlobalCrumblingChildrenData(false) , bGenerateGlobalTrailingData(false) , EnableGravity(true) , UseInertiaConditioning(true) , UseCCD(false) , UseMACD(false) , AllowPartialIslandSleep(true) , bEnableStrainOnCollision(true) , bUseStaticMeshCollisionForTraces(false) , bOptimizeConvexes(true) , bUseSimplicialsWhenAvailable(false) , bUseDamagePropagation(false) , bOptimizeForRuntimeMemory(false) , bGyroscopicTorqueEnabled(false) , PositionSolverIterations(8) , VelocitySolverIterations(1) , ProjectionSolverIterations(1) , BreakDamagePropagationFactor(1.0f) , ShockDamagePropagationFactor(0.0f) , LinearDamping(0.01f) , AngularDamping(0) , InitialOverlapDepenetrationVelocity(-1.0f) , SleepThresholdMultiplier(1.0f) , GravityGroupIndex(0) , OneWayInteractionLevel(INDEX_NONE) PRAGMA_DISABLE_DEPRECATION_WARNINGS , SimulationFilterData() , QueryFilterData() PRAGMA_ENABLE_DEPRECATION_WARNINGS , ShapeFilterData() , ShapeInstanceData() , UserData(nullptr) #if SIMULATIONPARAMETERS_CACHE_PARAMETERS PRAGMA_DISABLE_DEPRECATION_WARNINGS , RecordedTrack(nullptr) , CacheBeginTime(0.0f) , ReverseCacheBeginTime(0.0f) , CacheType(EGeometryCollectionCacheType::None) , bClearCache(false) , bOwnsTrack(false)
252 Пустое тело функции.
```

<a id="sym-1415534"></a>

## FSimulationParameters::FSimulationParameters

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 254 · function

```
FSimulationParameters::FSimulationParameters(const FSimulationParameters & Other)
```

AST · строки 254–339

```
255 Инициализирует — : Name(Other.Name) PRAGMA_DISABLE_DEPRECATION_WARNINGS , RestCollection(Other.RestCollection) PRAGMA_ENABLE_DEPRECATION_WARNINGS , RestCollectionShared(Other.RestCollectionShared) , Shared(Other.Shared) , WorldTransform(Other.WorldTransform) , InitializationCommands(Other.InitializationCommands) , DamageThreshold(Other.DamageThreshold) , InitialRootIndex(Other.InitialRootIndex) , ClusterGroupIndex(Other.ClusterGroupIndex) , MaxClusterLevel(Other.MaxClusterLevel) , MaxSimulatedLevel(Other.MaxSimulatedLevel) , ObjectType(Other.ObjectType) , InitialVelocityType(Other.InitialVelocityType) , DamageModel(Other.DamageModel) , DamageEvaluationModel(Other.DamageEvaluationModel) , ClusterConnectionMethod(Other.ClusterConnectionMethod) , ConnectionGraphBoundsFilteringMargin(Other.ConnectionGraphBoundsFilteringMargin) , CollisionGroup(Other.CollisionGroup) , CollisionSampleFraction(Other.CollisionSampleFraction) , InitialLinearVelocity(Other.InitialLinearVelocity) , InitialAngularVelocity(Other.InitialAngularVelocity) , PhysicalMaterialHandle(Other.PhysicalMaterialHandle) , MaterialOverrideMassScaleMultiplier(Other.MaterialOverrideMassScaleMultiplier) , Simulating(Other.Simulating) , EnableClustering(Other.EnableClustering) , bUseSizeSpecificDamageThresholds(Other.bUseSizeSpecificDamageThresholds) , bUseMaterialDamageModifiers(Other.bUseMaterialDamageModifiers) , bUsePerClusterOnlyDamageThreshold(Other.bUsePerClusterOnlyDamageThreshold) , StartAwake(Other.StartAwake) , bForceUpdateActiveTransforms(Other.bForceUpdateActiveTransforms) , bGenerateBreakingData(Other.bGenerateBreakingData) , bGenerateCollisionData(Other.bGenerateCollisionData) , bGenerateTrailingData(Other.bGenerateTrailingData) , bGenerateCrumblingData(Other.bGenerateCrumblingData) , bGenerateCrumblingChildrenData(Other.bGenerateCrumblingChildrenData) , bGenerateGlobalBreakingData(Other.bGenerateGlobalBreakingData) , bGenerateGlobalCollisionData(Other.bGenerateGlobalCollisionData) , bGenerateGlobalCrumblingData(Other.bGenerateGlobalCrumblingData) , bGenerateGlobalCrumblingChildrenData(Other.bGenerateGlobalCrumblingChildrenData) , bGenerateGlobalTrailingData(Other.bGenerateGlobalTrailingData) , EnableGravity(Other.EnableGravity) , UseInertiaConditioning(Other.UseInertiaConditioning) , UseCCD(Other.UseCCD) , UseMACD(Other.UseMACD) , AllowPartialIslandSleep(Other.AllowPartialIslandSleep) , bEnableStrainOnCollision(Other.bEnableStrainOnCollision) , bUseStaticMeshCollisionForTraces(Other.bUseStaticMeshCollisionForTraces) , bOptimizeConvexes(Other.bOptimizeConvexes) , bUseSimplicialsWhenAvailable(Other.bUseSimplicialsWhenAvailable) , bUseDamagePropagation(Other.bUseDamagePropagation) , bOptimizeForRuntimeMemory(Other.bOptimizeForRuntimeMemory) , bGyroscopicTorqueEnabled(Other.bGyroscopicTorqueEnabled) , PositionSolverIterations(Other.PositionSolverIterations) , VelocitySolverIterations(Other.VelocitySolverIterations) , ProjectionSolverIterations(Other.ProjectionSolverIterations) , BreakDamagePropagationFactor(Other.BreakDamagePropagationFactor) , ShockDamagePropagationFactor(Other.ShockDamagePropagationFactor) , LinearDamping(Other.LinearDamping) , AngularDamping(Other.AngularDamping) , InitialOverlapDepenetrationVelocity(Other.InitialOverlapDepenetrationVelocity) , SleepThresholdMultiplier(Other.SleepThresholdMultiplier) , GravityGroupIndex(Other.GravityGroupIndex) , OneWayInteractionLevel(Other.OneWayInteractionLevel) PRAGMA_DISABLE_DEPRECATION_WARNINGS , SimulationFilterData(Other.SimulationFilterData) , QueryFilterData(Other.QueryFilterData) PRAGMA_ENABLE_DEPRECATION_WARNINGS , ShapeFilterData(Other.ShapeFilterData) , ShapeInstanceData(Other.ShapeInstanceData) , UserData(Other.UserData) #if SIMULATIONPARAMETERS_CACHE_PARAMETERS PRAGMA_DISABLE_DEPRECATION_WARNINGS , RecordedTrack(Other.RecordedTrack) , CacheBeginTime(Other.CacheBeginTime) , ReverseCacheBeginTime(Other.ReverseCacheBeginTime) , CacheType(Other.CacheType) , bClearCache(Other.bClearCache) , bOwnsTrack(false)
338 Пустое тело функции.
```

<a id="sym-1415535"></a>

## FSimulationParameters::~FSimulationParameters

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 341 · function

```
FSimulationParameters::~FSimulationParameters()
```

AST с фрагментами · строки 341–351

```
343 Ветка препроцессора — #if SIMULATIONPARAMETERS_CACHE_PARAMETERS
344   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
349   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1415536"></a>

## FSimulationParameters::IsCacheRecording

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 474 · function

```
bool FSimulationParameters::IsCacheRecording()
```

AST с фрагментами · строки 474–479

```
476 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CacheType == EGeometryCollectionCacheType::Record || CacheType == EGeometryCollectionCacheType::RecordAndPlay;
478 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1415537"></a>

## FSimulationParameters::IsCachePlaying

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationCoreTypes.h, строка 482 · function

```
bool FSimulationParameters::IsCachePlaying()
```

AST с фрагментами · строки 482–487

```
484 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CacheType == EGeometryCollectionCacheType::Play || CacheType == EGeometryCollectionCacheType::RecordAndPlay;
486 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1415538"></a>

## GetGeometryCollectionPhysicsType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationTypes.h, строка 66 · function

```
EFieldPhysicsType GetGeometryCollectionPhysicsType(const EGeometryCollectionPhysicsTypeEnum GeoCollectionType)
```

AST · строки 66–86

```
68 Объявляет — static const TArray<EFieldPhysicsType> PhysicsTypes = { EFieldPhysicsType::Field_AngularVelociy, EFieldPhysicsType::Field_DynamicState, EFieldPhysicsType::Field_LinearVelocity, EFieldPhysicsType::Field_InitialAngularVelocity, EFieldPhysicsType::Field_InitialLinearVelocity, EFieldPhysicsType::Field_CollisionGroup, EFieldPhysicsType::Field_LinearForce, EFieldPhysicsType::Field_AngularTorque, EFieldPhysicsType::Field_DisableThreshold, EFieldPhysicsType::Field_SleepingThreshold, EFieldPhysicsType::Field_ExternalClusterStrain, EFieldPhysicsType::Field_InternalClusterStrain, EFieldPhysicsType::Field_LinearImpulse, EFieldPhysicsType::Field_PhysicsType_Max };
85 Возвращает PhysicsTypes[(uint8)GeoCollectionType]
```

<a id="sym-1415539"></a>

## GetDamageEvaluationModel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSimulationTypes.h, строка 123 · function

```
Chaos::EDamageEvaluationModel GetDamageEvaluationModel(const EDamageModelTypeEnum DamageModel)
```

AST · строки 123–135

```
125 Выбор ветви — switch (DamageModel)
127   Ветка EDamageModelTypeEnum::Chaos_Damage_Model_UserDefined_Damage_Threshold
128     Возвращает Chaos::EDamageEvaluationModel::StrainFromDamageThreshold
129   Ветка EDamageModelTypeEnum::Chaos_Damage_Model_Material_Strength_And_Connectivity_DamageThreshold
130     Возвращает Chaos::EDamageEvaluationModel::StrainFromMaterialStrengthAndConnectivity
131   Ветка default
132     Вызывает ensure(false)
133     Возвращает Chaos::EDamageEvaluationModel::StrainFromDamageThreshold
```

<a id="sym-1415540"></a>

## GeometryCollection::SizeSpecific::FindIndexForVolume

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSizeSpecificUtility.h, строка 17 · prototype

```
int32 GeometryCollection::SizeSpecific::FindIndexForVolume(const TArray<FSharedSimulationSizeSpecificData> & SizeSpecificData,Chaos::FReal Volume)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400448)

Комментарий исходника

```

Given a volume, return the first index of the size specific data that matches this volume.
```

<a id="sym-1415541"></a>

## GeometryCollection::SizeSpecific::FindIndexForVolume

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionSizeSpecificUtility.h, строка 22 · prototype

```
int32 GeometryCollection::SizeSpecific::FindIndexForVolume(const TArray<FSharedSimulationSizeSpecificData> & SizeSpecificData,const FBox & Bounds)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400449)

Комментарий исходника

```

Given a FBox, return the first index of the size specific data that matches this volume.
```

<a id="sym-1415542"></a>

## GeometryCollection::AddGeometryProperties

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 17 · prototype

```
void GeometryCollection::AddGeometryProperties(FManagedArrayCollection * Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400456)

<a id="sym-1415543"></a>

## GeometryCollection::MakeMeshElement

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 24 · function

```
TSharedPtr<FGeometryCollection> GeometryCollection::MakeMeshElement(const TArray<TV3_PTS> & PointsIn,const TArray<TV3_NORM> & NormalsIn,const TArray<TV_INT3> & TrianglesIn,const TArray<TV2> & UVsIn,const FTransform & Xf,const FTransform & GeoXf=FTransform::Identity,const int NumberOfMaterials=2)
```

AST · строки 24–110

```
33 Объявляет — FGeometryCollection* RestCollection = new FGeometryCollection();
34 Вызывает RestCollection->AddElements(PointsIn.Num(), FGeometryCollection::VerticesGroup)
35 Вызывает RestCollection->AddElements(TrianglesIn.Num(), FGeometryCollection::FacesGroup)
36 Вызывает RestCollection->AddElements(1, FGeometryCollection::TransformGroup)
38 Объявляет — TManagedArray<FVector3f>& Vertices = RestCollection->Vertex;
39 Объявляет — TManagedArray<FVector3f>& Normals = RestCollection->Normal;
40 Объявляет — TManagedArray<FVector3f>& TangentU = RestCollection->TangentU;
41 Объявляет — TManagedArray<FVector3f>& TangentV = RestCollection->TangentV;
42 Объявляет — TManagedArray<FVector2f>& UV0 = *RestCollection->FindUVLayer(0);
43 Объявляет — TManagedArray<FLinearColor>& Colors = RestCollection->Color;
44 Объявляет — TManagedArray<FIntVector>& Indices = RestCollection->Indices;
45 Объявляет — TManagedArray<bool>& Visible = RestCollection->Visible;
46 Объявляет — TManagedArray<int32>& MaterialIndex = RestCollection->MaterialIndex;
47 Объявляет — TManagedArray<int32>& MaterialID = RestCollection->MaterialID;
48 Объявляет — TManagedArray<bool>& Internal = RestCollection->Internal;
49 Объявляет — TManagedArray<FTransform3f>& Transform = RestCollection->Transform;
50 Объявляет — TManagedArray<int32>& SimulationType = RestCollection->SimulationType;
51 Объявляет — TManagedArray<int32>& BoneMap = RestCollection->BoneMap;
54 Записывает в Transform[0] значение FTransform3f(Xf)
55 Вызывает Transform[0].NormalizeRotation()
56 Записывает в SimulationType[0] значение FGeometryCollection::ESimulationTypes::FST_Rigid
59 Цикл — for (int32 Idx = 0; Idx < PointsIn.Num(); ++Idx)
61   Записывает в Vertices[Idx] значение (FVector3f)GeoXf.TransformPosition(FVector(PointsIn[Idx][0], PointsIn[Idx][1], PointsIn[Idx][2]))
62   Записывает в Normals[Idx] значение NormalsIn.Num() > Idx ? FVector3f(NormalsIn[Idx][0], NormalsIn[Idx][1], NormalsIn[Idx][2]) : FVector3f(0)
64   Объявляет — FVector2D UV = UVsIn.Num() > Idx ? FVector2D(UVsIn[Idx][0], UVsIn[Idx][1]) : FVector2D(0);
65   Записывает в UV0[Idx] значение FVector2f(UV)
67   Записывает в Colors[Idx] значение FLinearColor::White
68   Записывает в BoneMap[Idx] значение 0
72 Объявляет — const int NumberOfEachMaterial = TrianglesIn.Num() / NumberOfMaterials;
73 Цикл — for (int32 Idx = 0; Idx < TrianglesIn.Num(); ++Idx)
75   Объявляет — const auto& Tri = TrianglesIn[Idx];
76   Записывает в Indices[Idx] значение FIntVector(Tri[0], Tri[1], Tri[2])
78   Записывает в Visible[Idx] значение true
79   Записывает в Internal[Idx] значение false
80   Записывает в MaterialIndex[Idx] значение Idx
81   Записывает в MaterialID[Idx] значение Idx / NumberOfEachMaterial
83   Цикл — for (int32 Axis = 0; Axis < 3; ++Axis)
85     Объявляет — const FVector3f& Normal = Normals[Tri[Axis]];
86     Объявляет — const FVector3f Edge = (Vertices[Tri[(Axis + 1) % 3]] - Vertices[Tri[Axis]]);
87     Записывает в TangentU[Tri[Axis]] значение (Edge ^ Normal).GetSafeNormal()
88     Записывает в TangentV[Tri[Axis]] значение (Normal ^ TangentU[Tri[Axis]]).GetSafeNormal()
93 Вызывает GeometryCollection::AddGeometryProperties(RestCollection)
96 Объявляет — TManagedArray<FGeometryCollectionSection>& Sections = RestCollection->Sections;
99 Объявляет — int FirstElement = RestCollection->AddElements(NumberOfMaterials, FGeometryCollection::MaterialGroup);
100 Цикл — for (int Element = 0; Element < NumberOfMaterials; Element++)
102   Записывает в Sections[Element].MaterialID значение Element
103   Записывает в Sections[Element].FirstIndex значение (Element * NumberOfEachMaterial) * 3
104   Записывает в Sections[Element].NumTriangles значение NumberOfEachMaterial
105   Записывает в Sections[Element].MinVertexIndex значение 0
106   Записывает в Sections[Element].MaxVertexIndex значение Vertices.Num() - 1
109 Возвращает TSharedPtr<FGeometryCollection>(RestCollection)
```

<a id="sym-1415544"></a>

## GeometryCollection::MakeCubeElement

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 118 · prototype

```
TSharedPtr<FGeometryCollection> GeometryCollection::MakeCubeElement(const FTransform & center,FVector Scale=FVector (1.f),int NumberOfMaterials=2)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400451)

<a id="sym-1415545"></a>

## GeometryCollection::SetupCubeGridExample

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 126 · prototype

```
void GeometryCollection::SetupCubeGridExample(TSharedPtr<FGeometryCollection> GeometryCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400452)

<a id="sym-1415546"></a>

## GeometryCollection::SetupNestedBoneCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 134 · prototype

```
void GeometryCollection::SetupNestedBoneCollection(FGeometryCollection * Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400454)

<a id="sym-1415547"></a>

## GeometryCollection::SetupTwoClusteredCubesCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 143 · prototype

```
void GeometryCollection::SetupTwoClusteredCubesCollection(FGeometryCollection * Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400453)

<a id="sym-1415548"></a>

## GeometryCollection::MakeMaterialsContiguous

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 150 · prototype

```
void GeometryCollection::MakeMaterialsContiguous(FGeometryCollection * Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400457)

<a id="sym-1415549"></a>

## GeometryCollection::AttributeTransfer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 160 · prototype

```
void GeometryCollection::AttributeTransfer(const FGeometryCollection * FromCollection,FGeometryCollection * ToCollection,const FName FromAttributeName,const FName ToAttributeName)
```

[Разбор связанной реализации](symbols-1416.md#sym-1415552)

<a id="sym-1415550"></a>

## GeometryCollection::GenerateTemporaryGuids

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 170 · prototype

```
void GeometryCollection::GenerateTemporaryGuids(FManagedArrayCollection * Collection,int32 StartIdx=0,bool bForceInit=false)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400458)

<a id="sym-1415551"></a>

## GeometryCollection::ComputeInnerAndOuterRadiiFromGeometryVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 183 · prototype

```
void GeometryCollection::ComputeInnerAndOuterRadiiFromGeometryVertices(const TManagedArray<FVector3f> & Vertices,const int32 VertexStart,const int32 VertexCount,float & OutInnerRadius,float & OutOuterRadius)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400455)

<a id="sym-1415552"></a>

## GeometryCollection::AttributeTransfer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 189 · function

```
void GeometryCollection::AttributeTransfer(const FGeometryCollection * FromCollection,FGeometryCollection * ToCollection,const FName FromAttributeName,const FName ToAttributeName)
```

AST · строки 189–221

```
192 Объявляет — const TManagedArray<T> &FromAttribute = FromCollection->GetAttribute<T>(FromAttributeName, FGeometryCollection::VerticesGroup);
193 Объявляет — TManagedArray<T> &ToAttribute = ToCollection->ModifyAttribute<T>(ToAttributeName, FGeometryCollection::VerticesGroup);
195 Объявляет — const TManagedArray<FVector3f> &FromVertex = FromCollection->Vertex;
196 Объявляет — TManagedArray<FVector3f> &ToVertex = ToCollection->Vertex;
201 Вызывает ParallelFor(ToCollection->NumElements(FGeometryCollection::VerticesGroup), [&](int32 ToIndex) { int32 ClosestFromIndex = -1; Chaos::FReal ClosestDist = UE_MAX_FLT; for (int32 FromIndex = 0, ni = FromVertex.Num(); FromIndex < ni ; ++FromIndex) { Chaos::FReal CurrDist = FVector3f::DistSquared(FromVertex[FromIndex], ToVertex[ToIndex]); if (CurrDist < ClosestDist) { ClosestDist = CurrDist; ClosestFromIndex = FromIndex; } } // If there is a valid position in FromCollection, transfer attribute if (ClosestFromIndex != -1) { ToAttribute[ToIndex] = FromAttribute[ClosestFromIndex]; } })
```

<a id="sym-1415553"></a>

## GeometryCollection::AttributeTransfer::__anondc745ba90102

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/GeometryCollectionUtility.h, строка 202 · function

```
GeometryCollection::AttributeTransfer::__anondc745ba90102(int32 ToIndex)
```

Лямбда AST · строки 202–220

```
201 Захват лямбды — [&]
203 Объявляет — int32 ClosestFromIndex = -1;
204 Объявляет — Chaos::FReal ClosestDist = UE_MAX_FLT;
205 Цикл — for (int32 FromIndex = 0, ni = FromVertex.Num(); FromIndex < ni ; ++FromIndex)
207   Объявляет — Chaos::FReal CurrDist = FVector3f::DistSquared(FromVertex[FromIndex], ToVertex[ToIndex]);
208   Если (CurrDist < ClosestDist)
210     Записывает в ClosestDist значение CurrDist
211     Записывает в ClosestFromIndex значение FromIndex
216 Если (ClosestFromIndex != -1)
218   Записывает в ToAttribute[ToIndex] значение FromAttribute[ClosestFromIndex]
```

<a id="sym-1415554"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 21 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<T> & Array)
```

AST · строки 21–24

```
23 Операция — Ar << Array
```

<a id="sym-1415555"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 27 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<FVector3f> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415556"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 32 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<FGuid> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415557"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 37 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<FIntVector> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415558"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 42 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<FVector2f> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415559"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 47 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<float> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415560"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 52 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<FQuat4f> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415561"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 57 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<bool> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415562"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 62 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<int32> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415563"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 67 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<uint8> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415564"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 72 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<FUintVector2> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415565"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 77 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<FIntVector2> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415566"></a>

## TryBulkSerializeManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 82 · function

```
void TryBulkSerializeManagedArray(Chaos::FChaosArchive & Ar,TArray<FIntVector4> & Array)
```

Передаёт управление Array.BulkSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает Array.BulkSerialize(Ar)
```

<a id="sym-1415567"></a>

## ManagedArrayTypeSize::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 94 · function

```
SIZE_T ManagedArrayTypeSize::GetAllocatedSize(const T & Value)
```

Возвращает результат sizeof с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает sizeof(T)
```

<a id="sym-1415568"></a>

## ManagedArrayTypeSize::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 100 · function

```
SIZE_T ManagedArrayTypeSize::GetAllocatedSize(const TArray<T> & Array)
```

Возвращает результат Array.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает Array.GetAllocatedSize()
```

<a id="sym-1415569"></a>

## ManagedArrayTypeSize::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 106 · function

```
SIZE_T ManagedArrayTypeSize::GetAllocatedSize(const TBitArray<> & Array)
```

Возвращает результат Array.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает Array.GetAllocatedSize()
```

<a id="sym-1415570"></a>

## ManagedArrayTypeSize::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 112 · function

```
SIZE_T ManagedArrayTypeSize::GetAllocatedSize(const TSet<T> & Set)
```

Возвращает результат Set.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает Set.GetAllocatedSize()
```

<a id="sym-1415571"></a>

## ManagedArrayTypeSize::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 118 · function

```
SIZE_T ManagedArrayTypeSize::GetAllocatedSize(const TUniquePtr<T> & Ptr)
```

AST · строки 118–121

```
120 Возвращает Ptr ? ManagedArrayTypeSize::GetAllocatedSize(*Ptr) : 0
```

<a id="sym-1415572"></a>

## ManagedArrayTypeSize::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 124 · function

```
SIZE_T ManagedArrayTypeSize::GetAllocatedSize(const TRefCountPtr<T> & Ptr)
```

AST · строки 124–127

```
126 Возвращает Ptr ? ManagedArrayTypeSize::GetAllocatedSize(*Ptr) : 0
```

<a id="sym-1415573"></a>

## ManagedArrayTypeSize::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 130 · function

```
SIZE_T ManagedArrayTypeSize::GetAllocatedSize(const TSharedPtr<T,Mode> & Ptr)
```

AST · строки 130–133

```
132 Возвращает Ptr ? ManagedArrayTypeSize::GetAllocatedSize(*Ptr) : 0
```

<a id="sym-1415574"></a>

## ManagedArrayTypeSize::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 135 · function

```
SIZE_T ManagedArrayTypeSize::GetAllocatedSize(const Chaos::FImplicitObject3 * ImplicitObjectPtr)
```

AST · строки 135–138

```
137 Возвращает ImplicitObjectPtr ? sizeof(Chaos::FImplicitObject3) : 0
```

<a id="sym-1415575"></a>

## ManagedArrayTypeSize::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 140 · function

```
SIZE_T ManagedArrayTypeSize::GetAllocatedSize(const Chaos::FBVHParticlesFloat3 & BVHParticles)
```

Возвращает результат BVHParticles.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает BVHParticles.GetAllocatedSize()
```

<a id="sym-1415576"></a>

## FManagedArrayBase::Resize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 162 · function

```
void FManagedArrayBase::Resize(const int32 Num)
```

Границы Ctags · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1415577"></a>

## FManagedArrayBase::Reserve

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 168 · function

```
void FManagedArrayBase::Reserve(const int32 Num)
```

Границы Ctags · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1415578"></a>

## FManagedArrayBase::Reorder

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 174 · prototype

```
void FManagedArrayBase::Reorder(const TArray<int32> & NewOrder)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1415579"></a>

## FManagedArrayBase::ReindexFromLookup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 181 · function

```
void FManagedArrayBase::ReindexFromLookup(const TArray<int32> & InverseNewOrder)
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-1415580"></a>

## FManagedArrayBase::Init

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 186 · function

```
void FManagedArrayBase::Init(const FManagedArrayBase &)
```

Границы Ctags · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-1415581"></a>

## FManagedArrayBase::Convert

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 191 · function

```
void FManagedArrayBase::Convert(const FManagedArrayBase &)
```

AST · строки 191–191

```
191 Вызывает ensureMsgf(false, TEXT("Type change not supported"))
```

<a id="sym-1415582"></a>

## FManagedArrayBase::CopyRange

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 196 · function

```
void FManagedArrayBase::CopyRange(const FManagedArrayBase & ConstArray,int32 Start,int32 Stop,int32 Offset=0)
```

Границы Ctags · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1415583"></a>

## FManagedArrayBase::SetDefaults

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 201 · function

```
void FManagedArrayBase::SetDefaults(uint32 StartSize,uint32 NumElements,bool bHasGroupIndexDependency)
```

Границы Ctags · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1415584"></a>

## FManagedArrayBase::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 206 · function

```
SIZE_T FManagedArrayBase::GetAllocatedSize() const
```

AST · строки 206–206

```
206 Возвращает 0
```

<a id="sym-1415585"></a>

## FManagedArrayBase::FManagedArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 209 · function

```
FManagedArrayBase::FManagedArrayBase()
```

Передаёт управление ClearDirtyFlag без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает ClearDirtyFlag()
```

<a id="sym-1415586"></a>

## FManagedArrayBase::~FManagedArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 214 · prototype

```
FManagedArrayBase::~FManagedArrayBase()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415587"></a>

## FManagedArrayBase::ClearDirtyFlag

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 216 · function

```
void FManagedArrayBase::ClearDirtyFlag()
```

Выполняет присваивание bIsDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в bIsDirty значение false
```

<a id="sym-1415588"></a>

## FManagedArrayBase::MarkDirty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 221 · function

```
void FManagedArrayBase::MarkDirty()
```

Выполняет присваивание bIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в bIsDirty значение true
```

<a id="sym-1415589"></a>

## FManagedArrayBase::IsDirty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 226 · function

```
bool FManagedArrayBase::IsDirty() const
```

AST · строки 226–229

```
228 Возвращает bIsDirty
```

<a id="sym-1415590"></a>

## FManagedArrayBase::ExchangeArrays

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 234 · prototype

```
void FManagedArrayBase::ExchangeArrays(FManagedArrayBase & Src)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1415591"></a>

## FManagedArrayBase::RemoveElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 237 · function

```
void FManagedArrayBase::RemoveElements(const TArray<int32> & SortedDeletionList)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает check(false)
```

<a id="sym-1415592"></a>

## FManagedArrayBase::Num

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 243 · function

```
int32 FManagedArrayBase::Num() const
```

AST · строки 243–246

```
245 Возвращает 0
```

<a id="sym-1415593"></a>

## FManagedArrayBase::Max

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 249 · function

```
int32 FManagedArrayBase::Max() const
```

AST · строки 249–252

```
251 Возвращает 0
```

<a id="sym-1415594"></a>

## FManagedArrayBase::Serialize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 255 · function

```
void FManagedArrayBase::Serialize(Chaos::FChaosArchive & Ar)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает check(false)
```

<a id="sym-1415595"></a>

## FManagedArrayBase::GetTypeSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 261 · function

```
size_t FManagedArrayBase::GetTypeSize() const
```

AST · строки 261–264

```
263 Возвращает 0
```

<a id="sym-1415596"></a>

## FManagedArrayBase::Reindex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 271 · function

```
void FManagedArrayBase::Reindex(const TArray<int32> & Offsets,const int32 & FinalSize,const TArray<int32> & SortedDeletionList,const TSet<int32> & DeletionSet)
```

AST · строки 271–271

```
271 Пустое тело функции.
```

<a id="sym-1415597"></a>

## FManagedArrayBase::Empty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 279 · function

```
void FManagedArrayBase::Empty()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает check(false)
```

<a id="sym-1415598"></a>

## InitHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 291 · prototype

```
void InitHelper(TArray<T> & Array,const TManagedArrayBase<T> & NewTypedArray,int32 Size)
```

[Разбор связанной реализации](symbols-1416.md#sym-1415643)

<a id="sym-1415599"></a>

## InitHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 293 · prototype

```
void InitHelper(TArray<TUniquePtr<T>> & Array,const TManagedArrayBase<TUniquePtr<T>> & NewTypedArray,int32 Size)
```

[Разбор связанной реализации](symbols-1416.md#sym-1415645)

<a id="sym-1415600"></a>

## InitHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 295 · prototype

```
void InitHelper(TArray<TRefCountPtr<T>> & Array,const TManagedArrayBase<TRefCountPtr<T>> & NewTypedArray,int32 Size)
```

[Разбор связанной реализации](symbols-1416.md#sym-1415646)

<a id="sym-1415601"></a>

## CopyRangeHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 297 · prototype

```
void CopyRangeHelper(TArray<T> & Target,const TManagedArrayBase<T> & Source,int32 Start,int32 Stop,int32 Offset)
```

[Разбор связанной реализации](symbols-1416.md#sym-1415647)

<a id="sym-1415602"></a>

## CopyRangeHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 299 · prototype

```
void CopyRangeHelper(TArray<TUniquePtr<T>> & Array,const TManagedArrayBase<TUniquePtr<T>> & ConstArray,int32 Start,int32 Stop,int32 Offset)
```

[Разбор связанной реализации](symbols-1416.md#sym-1415648)

<a id="sym-1415603"></a>

## CopyRangeHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 301 · prototype

```
void CopyRangeHelper(TArray<TRefCountPtr<T>> & Array,const TManagedArrayBase<TRefCountPtr<T>> & ConstArray,int32 Start,int32 Stop,int32 Offset)
```

[Разбор связанной реализации](symbols-1416.md#sym-1415649)

<a id="sym-1415604"></a>

## TManagedArrayBase::TManagedArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 320 · function

```
TManagedArrayBase::TManagedArrayBase()
```

AST · строки 320–321

```
321 Пустое тело функции.
```

<a id="sym-1415605"></a>

## TManagedArrayBase::TManagedArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 327 · function

```
TManagedArrayBase::TManagedArrayBase(const TArray<ElementType> & Other)
```

Границы Ctags · строки 327–329

```
329 Пустое тело функции.
```

<a id="sym-1415606"></a>

## TManagedArrayBase::TManagedArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 334 · prototype

```
TManagedArrayBase::TManagedArrayBase(const TManagedArrayBase<ElementType> & Other)
```

Явное объявление · строки 334–334

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415607"></a>

## TManagedArrayBase::TManagedArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 339 · function

```
TManagedArrayBase::TManagedArrayBase(TManagedArrayBase<ElementType> && Other)
```

Границы Ctags · строки 339–341

```
341 Пустое тело функции.
```

<a id="sym-1415608"></a>

## TManagedArrayBase::TManagedArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 342 · function

```
TManagedArrayBase::TManagedArrayBase(TArray<ElementType> && Other)
```

Границы Ctags · строки 342–344

```
344 Пустое тело функции.
```

<a id="sym-1415609"></a>

## TManagedArrayBase::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 349 · function

```
TManagedArrayBase & TManagedArrayBase::operator =(TManagedArrayBase<ElementType> && Other)
```

Границы Ctags с фрагментами · строки 349–352

```
351 Возвращает this->operator=(MoveTemp(Other.Array))
```

<a id="sym-1415610"></a>

## TManagedArrayBase::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 354 · function

```
TManagedArrayBase & TManagedArrayBase::operator =(TArray<ElementType> && Other)
```

Границы Ctags · строки 354–360

```
357 Вызывает ensureMsgf(Array.Num() == 0 || Array.Num() == Other.Num(), TEXT("TManagedArrayBase<T>::operator=(TArray<T>&&) : Invalid array size."))
358 Записывает в Array значение MoveTemp(Other)
359 Возвращает *this
```

<a id="sym-1415611"></a>

## TManagedArrayBase::~TManagedArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 366 · prototype

```
TManagedArrayBase::~TManagedArrayBase()
```

Явное объявление · строки 366–366

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415612"></a>

## TManagedArrayBase::RemoveElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 369 · function

```
void TManagedArrayBase::RemoveElements(const TArray<int32> & SortedDeletionList)
```

AST · строки 369–392

```
371 Если (SortedDeletionList.Num() == 0)
373   Завершает вызов без значения
376 Объявляет — int32 RangeStart = SortedDeletionList.Last();
377 Цикл — for (int32 ii = SortedDeletionList.Num()-1 ; ii > -1 ; --ii)
379   Если (ii == 0)
381     Вызывает Array.RemoveAt(SortedDeletionList[0], RangeStart - SortedDeletionList[0] + 1, EAllowShrinking::No)
384   Иначе
384     Если (SortedDeletionList[ii] != (SortedDeletionList[ii - 1]+1))
386       Вызывает Array.RemoveAt(SortedDeletionList[ii], RangeStart - SortedDeletionList[ii] + 1, EAllowShrinking::No)
387       Записывает в RangeStart значение SortedDeletionList[ii-1]
391 Вызывает Array.Shrink()
```

<a id="sym-1415613"></a>

## TManagedArrayBase::Init

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 397 · function

```
void TManagedArrayBase::Init(const FManagedArrayBase & NewArray)
```

AST · строки 397–405

```
399 Вызывает ensureMsgf(NewArray.GetTypeSize() == GetTypeSize(),TEXT("TManagedArrayBase<T>::Init : Invalid array types."))
400 Объявляет — const TManagedArrayBase<ElementType> & NewTypedArray = static_cast< const TManagedArrayBase<ElementType>& >(NewArray);
401 Объявляет — int32 Size = NewTypedArray.Num();
403 Вызывает Resize(Size)
404 Вызывает InitHelper(Array, NewTypedArray, Size)
```

<a id="sym-1415614"></a>

## TManagedArrayBase::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 407 · function

```
SIZE_T TManagedArrayBase::GetAllocatedSize() const
```

Возвращает результат ManagedArrayTypeSize::GetAllocatedSize с аргументами Array. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает ManagedArrayTypeSize::GetAllocatedSize(Array)
```

<a id="sym-1415615"></a>

## TManagedArrayBase::CopyRange

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 415 · function

```
void TManagedArrayBase::CopyRange(const FManagedArrayBase & ConstArray,int32 Start,int32 Stop,int32 Offset=0)
```

AST · строки 415–423

```
417 Вызывает ensureMsgf(ConstArray.GetTypeSize() == GetTypeSize(), TEXT("TManagedArrayBase<T>::Init : Invalid array types."))
418 Если (ensureMsgf(Stop + Offset <= Array.Num(), TEXT("Error : Index out of bounds")))
420   Объявляет — const TManagedArrayBase<ElementType>& TypedConstArray = static_cast<const TManagedArrayBase<ElementType>&>(ConstArray);
421   Вызывает CopyRangeHelper(Array, TypedConstArray, Start, Stop, Offset)
```

<a id="sym-1415616"></a>

## TManagedArrayBase::Fill

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 428 · function

```
void TManagedArrayBase::Fill(const ElementType & Value)
```

AST · строки 428–432

```
430 Цикл — for (int32 Idx = 0; Idx < Array.Num(); ++Idx)
431   Записывает в Array[Idx] значение Value
```

<a id="sym-1415617"></a>

## TManagedArrayBase::ExchangeArrays

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 441 · function

```
void TManagedArrayBase::ExchangeArrays(FManagedArrayBase & NewArray)
```

AST · строки 441–448

```
444 Вызывает ensureMsgf(NewArray.GetTypeSize() == GetTypeSize(), TEXT("TManagedArrayBase<T>::Exchange : Invalid array types."))
445 Объявляет — TManagedArrayBase<ElementType>& NewTypedArray = static_cast<TManagedArrayBase<ElementType>& >(NewArray);
447 Вызывает Exchange(*this, NewTypedArray)
```

<a id="sym-1415618"></a>

## TManagedArrayBase::operator []

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 455 · function

```
ElementType & TManagedArrayBase::operator [](int Index)
```

Возвращает результат индексирования Array значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

Границы Ctags · строки 455–463

```
462 Возвращает Array[Index]
```

<a id="sym-1415619"></a>

## TManagedArrayBase::operator []

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 464 · function

```
const ElementType & TManagedArrayBase::operator [](int Index) const
```

Возвращает результат индексирования Array значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

Границы Ctags · строки 464–467

```
466 Возвращает Array[Index]
```

<a id="sym-1415620"></a>

## TManagedArrayBase::GetConstArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 474 · function

```
const TArray<ElementType> & TManagedArrayBase::GetConstArray()
```

Границы Ctags · строки 474–477

```
476 Возвращает Array
```

<a id="sym-1415621"></a>

## TManagedArrayBase::GetConstArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 479 · function

```
const TArray<ElementType> & TManagedArrayBase::GetConstArray() const
```

Границы Ctags · строки 479–482

```
481 Возвращает Array
```

<a id="sym-1415622"></a>

## TManagedArrayBase::GetData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 489 · function

```
ElementType * TManagedArrayBase::GetData()
```

Возвращает результат Array.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 489–492

```
491 Возвращает Array.GetData()
```

<a id="sym-1415623"></a>

## TManagedArrayBase::GetData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 499 · function

```
const ElementType * TManagedArrayBase::GetData() const
```

Возвращает результат Array.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает Array.GetData()
```

<a id="sym-1415624"></a>

## TManagedArrayBase::GetTypeSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 509 · function

```
size_t TManagedArrayBase::GetTypeSize() const
```

Возвращает результат sizeof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает sizeof(ElementType)
```

<a id="sym-1415625"></a>

## TManagedArrayBase::Num

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 519 · function

```
int32 TManagedArrayBase::Num() const
```

Возвращает результат Array.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–522

```
521 Возвращает Array.Num()
```

<a id="sym-1415626"></a>

## TManagedArrayBase::Max

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 524 · function

```
int32 TManagedArrayBase::Max() const
```

Возвращает результат Array.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–527

```
526 Возвращает Array.Max()
```

<a id="sym-1415627"></a>

## TManagedArrayBase::Contains

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 529 · function

```
bool TManagedArrayBase::Contains(const ElementType & Item) const
```

Возвращает результат Array.Contains с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает Array.Contains(Item)
```

<a id="sym-1415628"></a>

## TManagedArrayBase::Find

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 537 · function

```
int32 TManagedArrayBase::Find(const ElementType & Item) const
```

Возвращает результат Array.Find с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает Array.Find(Item)
```

<a id="sym-1415629"></a>

## TManagedArrayBase::Count

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 545 · function

```
int32 TManagedArrayBase::Count(const ElementType & Item) const
```

AST · строки 545–551

```
547 Объявляет — int32 Num = 0;
548 Цикл — for (int32 Idx = 0; Idx < Array.Num(); ++Idx)
549   Обновляет Num операцией += с Array[Idx] == Item ? 1 : 0
550 Возвращает Num
```

<a id="sym-1415630"></a>

## TManagedArrayBase::IsValidIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 558 · function

```
bool TManagedArrayBase::IsValidIndex(int32 Index) const
```

Возвращает результат Array.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает Array.IsValidIndex(Index)
```

<a id="sym-1415631"></a>

## TManagedArrayBase::RangeCheck

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 568 · function

```
void TManagedArrayBase::RangeCheck(int32 Index) const
```

AST · строки 568–571

```
570 Вызывает checkf((Index >= 0) & (Index < Array.Num()), TEXT("Array index out of bounds: %i from an array of size %i"), Index, Array.Num())
```

<a id="sym-1415632"></a>

## TManagedArrayBase::Serialize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 578 · function

```
void TManagedArrayBase::Serialize(Chaos::FChaosArchive & Ar)
```

AST · строки 578–592

```
580 Вызывает Ar.UsingCustomVersion(FDestructionObjectVersion::GUID)
581 Объявляет — int Version = 1;
582 Операция — Ar << Version
584 Если (Ar.CustomVer(FDestructionObjectVersion::GUID) < FDestructionObjectVersion::BulkSerializeArrays)
586   Операция — Ar << Array
588 Иначе
590   Вызывает TryBulkSerializeManagedArray(Ar, Array)
```

<a id="sym-1415633"></a>

## TManagedArrayBase::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 597 · function

```
uint32 TManagedArrayBase::GetTypeHash() const
```

AST · строки 597–600

```
599 Возвращает GetArrayHash(Array.GetData(), Array.Num())
```

<a id="sym-1415634"></a>

## TManagedArrayBase::begin

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 609 · function

```
RangedForIteratorType TManagedArrayBase::begin()
```

Возвращает результат Array.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–609

```
609 Возвращает Array.begin()
```

<a id="sym-1415635"></a>

## TManagedArrayBase::begin

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 610 · function

```
RangedForConstIteratorType TManagedArrayBase::begin() const
```

Возвращает результат Array.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–610

```
610 Возвращает Array.begin()
```

<a id="sym-1415636"></a>

## TManagedArrayBase::end

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 611 · function

```
RangedForIteratorType TManagedArrayBase::end()
```

Возвращает результат Array.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 611–611

```
611 Возвращает Array.end()
```

<a id="sym-1415637"></a>

## TManagedArrayBase::end

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 612 · function

```
RangedForConstIteratorType TManagedArrayBase::end() const
```

Возвращает результат Array.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 612–612

```
612 Возвращает Array.end()
```

<a id="sym-1415638"></a>

## TManagedArrayBase::Resize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 620 · function

```
void TManagedArrayBase::Resize(const int32 Size)
```

Передаёт управление Array.SetNum с аргументами Size,EAllowShrinking::Yes. Сам вызов записан как отдельная инструкция.

AST · строки 620–623

```
622 Вызывает Array.SetNum(Size,EAllowShrinking::Yes)
```

<a id="sym-1415639"></a>

## TManagedArrayBase::Reserve

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 630 · function

```
void TManagedArrayBase::Reserve(const int32 Size)
```

Передаёт управление Array.Reserve с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 630–633

```
632 Вызывает Array.Reserve(Size)
```

<a id="sym-1415640"></a>

## TManagedArrayBase::Empty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 639 · function

```
void TManagedArrayBase::Empty()
```

Передаёт управление Array.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает Array.Empty()
```

<a id="sym-1415641"></a>

## TManagedArrayBase::Reorder

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 644 · function

```
void TManagedArrayBase::Reorder(const TArray<int32> & NewOrder)
```

AST · строки 644–655

```
646 Объявляет — const int32 NumElements = Num();
647 Вызывает check(NewOrder.Num() == NumElements)
648 Объявляет — TArray<InElementType> NewArray;
649 Вызывает NewArray.AddDefaulted(NumElements)
650 Цикл — for (int32 OriginalIdx = 0; OriginalIdx < NumElements; ++OriginalIdx)
652   Записывает в NewArray[OriginalIdx] значение MoveTemp(Array[NewOrder[OriginalIdx]])
654 Вызывает Exchange(Array, NewArray)
```

<a id="sym-1415642"></a>

## GetTypeHash

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 662 · function

```
uint32 GetTypeHash(const TManagedArrayBase<T> & ManagedArray)
```

Возвращает результат ManagedArray.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает ManagedArray.GetTypeHash()
```

<a id="sym-1415643"></a>

## InitHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 668 · function

```
void InitHelper(TArray<T> & Array,const TManagedArrayBase<T> & NewTypedArray,int32 Size)
```

AST · строки 668–672

```
670 Вызывает check(Size <= Array.Num() && Size <= NewTypedArray.Num())
671 Вызывает CopyAssignItems(Array.GetData(), NewTypedArray.GetData(), Size)
```

<a id="sym-1415644"></a>

## InitHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 676 · function

```
void InitHelper(TArray<TDst> & Array,const TManagedArrayBase<TSrc> & NewTypedArray,int32 Size)
```

AST · строки 676–682

```
678 Цикл — for (int32 Index = 0; Index < Size; Index++)
680   Записывает в Array[Index] значение TDst(NewTypedArray[Index])
```

<a id="sym-1415645"></a>

## InitHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 685 · function

```
void InitHelper(TArray<TUniquePtr<T>> & Array,const TManagedArrayBase<TUniquePtr<T>> & NewTypedArray,int32 Size)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 685–688

```
687 Вызывает check(false)
```

<a id="sym-1415646"></a>

## InitHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 691 · function

```
void InitHelper(TArray<TRefCountPtr<T>> & Array,const TManagedArrayBase<TRefCountPtr<T>> & NewTypedArray,int32 Size)
```

AST · строки 691–700

```
693 Цикл — for (int32 Index = 0; Index < Size; Index++)
695   Если (NewTypedArray[Index])
697     Записывает в Array[Index] значение NewTypedArray[Index]
```

<a id="sym-1415647"></a>

## CopyRangeHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 703 · function

```
void CopyRangeHelper(TArray<T> & Target,const TManagedArrayBase<T> & Source,int32 Start,int32 Stop,int32 Offset)
```

AST · строки 703–711

```
705 Объявляет — const int32 NumCopy = FMath::Min(FMath::Min(Source.Num() - Start, Stop - Start), Target.Num() - Start - Offset);
706 Если (NumCopy > 0)
708   Вызывает check(Start >= 0 && Start + Offset >= 0)
709   Вызывает CopyAssignItems(Target.GetData() + Start + Offset, Source.GetData() + Start, NumCopy)
```

<a id="sym-1415648"></a>

## CopyRangeHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 714 · function

```
void CopyRangeHelper(TArray<TUniquePtr<T>> & Target,const TManagedArrayBase<TUniquePtr<T>> & Source,int32 Start,int32 Stop,int32 Offset)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 714–717

```
716 Вызывает check(false)
```

<a id="sym-1415649"></a>

## CopyRangeHelper

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 720 · function

```
void CopyRangeHelper(TArray<TRefCountPtr<T>> & Target,const TManagedArrayBase<TRefCountPtr<T>> & Source,int32 Start,int32 Stop,int32 Offset)
```

AST · строки 720–726

```
722 Цикл — for (int32 Sdx = Start, Tdx = Start+Offset; Sdx<Source.Num() && Tdx<Target.Num() && Sdx<Stop; Sdx++, Tdx++)
724   Записывает в Target[Tdx] значение Source[Sdx]
```

<a id="sym-1415650"></a>

## FManagedBitArrayBase::FManagedBitArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 736 · function

```
FManagedBitArrayBase::FManagedBitArrayBase()
```

AST · строки 736–737

```
737 Пустое тело функции.
```

<a id="sym-1415651"></a>

## FManagedBitArrayBase::FManagedBitArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 739 · prototype

```
FManagedBitArrayBase::FManagedBitArrayBase(const FManagedBitArrayBase & Other)
```

Явное объявление · строки 739–739

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415652"></a>

## FManagedBitArrayBase::FManagedBitArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 741 · function

```
FManagedBitArrayBase::FManagedBitArrayBase(FManagedBitArrayBase && Other)
```

Границы Ctags · строки 741–743

```
743 Пустое тело функции.
```

<a id="sym-1415653"></a>

## FManagedBitArrayBase::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 745 · function

```
FManagedBitArrayBase & FManagedBitArrayBase::operator =(FManagedBitArrayBase && Other)
```

Границы Ctags с фрагментами · строки 745–748

```
747 Возвращает this->operator=(MoveTemp(Other.Array))
```

<a id="sym-1415654"></a>

## FManagedBitArrayBase::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 750 · function

```
FManagedBitArrayBase & FManagedBitArrayBase::operator =(TBitArray<> && Other)
```

Границы Ctags · строки 750–756

```
753 Вызывает ensureMsgf(Array.Num() == 0 || Array.Num() == Other.Num(), TEXT("FManagedBitArrayBase::operator=(TArray<T>&&) : Invalid array size."))
754 Записывает в Array значение MoveTemp(Other)
755 Возвращает *this
```

<a id="sym-1415655"></a>

## FManagedBitArrayBase::~FManagedBitArrayBase

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 758 · prototype

```
FManagedBitArrayBase::~FManagedBitArrayBase()
```

Явное объявление · строки 758–758

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415656"></a>

## FManagedBitArrayBase::RemoveElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 760 · function

```
void FManagedBitArrayBase::RemoveElements(const TArray<int32> & SortedDeletionList)
```

AST · строки 760–782

```
762 Если (SortedDeletionList.Num() == 0)
764   Завершает вызов без значения
768 Объявляет — int32 RangeStart = SortedDeletionList.Last();
769 Цикл — for (int32 ii = SortedDeletionList.Num() - 1; ii > -1; --ii)
771   Объявляет — const int32 NumTopRemove = (RangeStart - SortedDeletionList[ii] + 1);
772   Если (ii == 0)
774     Вызывает Array.RemoveAt(SortedDeletionList[0], NumTopRemove)
776   Иначе
776     Если (SortedDeletionList[ii] != (SortedDeletionList[ii - 1] + 1))
778       Вызывает Array.RemoveAt(SortedDeletionList[ii], NumTopRemove)
779       Записывает в RangeStart значение SortedDeletionList[ii - 1]
```

<a id="sym-1415657"></a>

## FManagedBitArrayBase::Init

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 787 · function

```
void FManagedBitArrayBase::Init(const FManagedArrayBase & NewArray)
```

AST · строки 787–798

```
789 Вызывает ensureMsgf(NewArray.GetTypeSize() == GetTypeSize(), TEXT("FManagedBitArrayBase::Init : Invalid array types."))
790 Объявляет — const FManagedBitArrayBase& TypedConstArray = static_cast<const FManagedBitArrayBase&>(NewArray);
792 Объявляет — const int32 Size = TypedConstArray.Num();
793 Вызывает Resize(Size)
794 Цикл — for (int32 Index = 0; Index < Size; Index++)
796   Записывает в Array[Index] значение TypedConstArray[Index]
```

<a id="sym-1415658"></a>

## FManagedBitArrayBase::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 800 · function

```
SIZE_T FManagedBitArrayBase::GetAllocatedSize() const
```

Возвращает результат Array.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–803

```
802 Возвращает Array.GetAllocatedSize()
```

<a id="sym-1415659"></a>

## FManagedBitArrayBase::CopyRange

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 808 · function

```
void FManagedBitArrayBase::CopyRange(const FManagedArrayBase & ConstArray,int32 Start,int32 Stop,int32 Offset=0)
```

AST · строки 808–819

```
810 Вызывает ensureMsgf(ConstArray.GetTypeSize() == GetTypeSize(), TEXT("TManagedArrayBase<T>::Init : Invalid array types."))
811 Если (ensureMsgf(Stop + Offset <= Array.Num(), TEXT("Error : Index out of bounds")))
813   Объявляет — const FManagedBitArrayBase& TypedConstArray = static_cast<const FManagedBitArrayBase&>(ConstArray);
814   Цикл — for (int32 Sdx = Start, Tdx = Start + Offset; Sdx < ConstArray.Num() && Tdx < Array.Num() && Sdx < Stop; Sdx++, Tdx++)
816     Записывает в Array[Tdx] значение TypedConstArray[Sdx]
```

<a id="sym-1415660"></a>

## FManagedBitArrayBase::Fill

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 824 · function

```
void FManagedBitArrayBase::Fill(const bool Value)
```

AST · строки 824–830

```
826 Цикл — for (int32 Idx = 0; Idx < Array.Num(); ++Idx)
828   Записывает в Array[Idx] значение Value
```

<a id="sym-1415661"></a>

## FManagedBitArrayBase::Fill

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 832 · function

```
void FManagedBitArrayBase::Fill(const TArray<bool> & BoolArray)
```

AST · строки 832–839

```
834 Вызывает check(BoolArray.Num() == Array.Num())
835 Цикл — for (int32 Idx = 0; Idx < Array.Num(); Idx++)
837   Записывает в Array[Idx] значение BoolArray[Idx]
```

<a id="sym-1415662"></a>

## FManagedBitArrayBase::ExchangeArrays

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 841 · function

```
void FManagedBitArrayBase::ExchangeArrays(FManagedArrayBase & NewArray)
```

AST · строки 841–848

```
844 Вызывает ensureMsgf(NewArray.GetTypeSize() == GetTypeSize(), TEXT("FManagedBitArrayBase::Exchange : Invalid array types."))
845 Объявляет — FManagedBitArrayBase& NewTypedArray = static_cast<FManagedBitArrayBase&>(NewArray);
847 Вызывает Exchange(*this, NewTypedArray)
```

<a id="sym-1415663"></a>

## FManagedBitArrayBase::IsValidIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 855 · function

```
bool FManagedBitArrayBase::IsValidIndex(int32 Index) const
```

Возвращает результат Array.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–858

```
857 Возвращает Array.IsValidIndex(Index)
```

<a id="sym-1415664"></a>

## FManagedBitArrayBase::operator []

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 865 · function

```
FBitReference FManagedBitArrayBase::operator [](int Index)
```

Возвращает результат индексирования Array значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

AST · строки 865–873

```
872 Возвращает Array[Index]
```

<a id="sym-1415665"></a>

## FManagedBitArrayBase::operator []

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 874 · function

```
const FConstBitReference FManagedBitArrayBase::operator [](int Index) const
```

Возвращает результат индексирования Array значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

AST · строки 874–877

```
876 Возвращает Array[Index]
```

<a id="sym-1415666"></a>

## FManagedBitArrayBase::GetConstArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 884 · function

```
const TBitArray<> & FManagedBitArrayBase::GetConstArray()
```

Границы Ctags · строки 884–887

```
886 Возвращает Array
```

<a id="sym-1415667"></a>

## FManagedBitArrayBase::GetConstArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 889 · function

```
const TBitArray<> & FManagedBitArrayBase::GetConstArray() const
```

Границы Ctags · строки 889–892

```
891 Возвращает Array
```

<a id="sym-1415668"></a>

## FManagedBitArrayBase::GetAsBoolArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 898 · function

```
TArray<bool> FManagedBitArrayBase::GetAsBoolArray() const
```

AST · строки 898–907

```
900 Объявляет — TArray<bool> BoolArray;
901 Вызывает BoolArray.SetNumUninitialized(Array.Num())
902 Цикл — for (int32 Idx = 0; Idx < Array.Num(); Idx++)
904   Записывает в BoolArray[Idx] значение Array[Idx]
906 Возвращает BoolArray
```

<a id="sym-1415669"></a>

## FManagedBitArrayBase::GetTypeSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 935 · function

```
size_t FManagedBitArrayBase::GetTypeSize() const
```

AST · строки 935–939

```
938 Возвращает 1
```

<a id="sym-1415670"></a>

## FManagedBitArrayBase::Num

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 946 · function

```
int32 FManagedBitArrayBase::Num() const
```

Возвращает результат Array.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 946–949

```
948 Возвращает Array.Num()
```

<a id="sym-1415671"></a>

## FManagedBitArrayBase::Max

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 951 · function

```
int32 FManagedBitArrayBase::Max() const
```

Возвращает результат Array.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–954

```
953 Возвращает Array.Max()
```

<a id="sym-1415672"></a>

## FManagedBitArrayBase::Contains

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 956 · function

```
bool FManagedBitArrayBase::Contains(const bool Item) const
```

Возвращает результат Array.Contains с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 956–959

```
958 Возвращает Array.Contains(Item)
```

<a id="sym-1415673"></a>

## FManagedBitArrayBase::Find

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 964 · function

```
int32 FManagedBitArrayBase::Find(const bool Item) const
```

Возвращает результат Array.Find с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 964–967

```
966 Возвращает Array.Find(Item)
```

<a id="sym-1415674"></a>

## FManagedBitArrayBase::Count

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 972 · function

```
int32 FManagedBitArrayBase::Count(const bool Item) const
```

AST · строки 972–976

```
974 Объявляет — const int32 NumSetBits = Array.CountSetBits();
975 Возвращает (Item) ? NumSetBits : (Array.Num() - NumSetBits)
```

<a id="sym-1415675"></a>

## FManagedBitArrayBase::RangeCheck

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 983 · function

```
void FManagedBitArrayBase::RangeCheck(int32 Index) const
```

AST · строки 983–986

```
985 Вызывает checkf((Index >= 0) & (Index < Array.Num()), TEXT("Array index out of bounds: %i from an array of size %i"), Index, Array.Num())
```

<a id="sym-1415676"></a>

## FManagedBitArrayBase::Serialize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 993 · function

```
void FManagedBitArrayBase::Serialize(Chaos::FChaosArchive & Ar)
```

AST · строки 993–1020

```
996 Вызывает Ar.UsingCustomVersion(FDestructionObjectVersion::GUID)
997 Объявляет — int Version = 1;
998 Операция — Ar << Version
1001 Объявляет — TArray<bool> BoolArray;
1002 Если (Ar.IsSaving())
1004   Записывает в BoolArray значение GetAsBoolArray()
1006 Если (Ar.CustomVer(FDestructionObjectVersion::GUID) < FDestructionObjectVersion::BulkSerializeArrays)
1008   Операция — Ar << BoolArray
1010 Иначе
1012   Вызывает TryBulkSerializeManagedArray(Ar, BoolArray)
1014 Если (Ar.IsLoading())
1016   Вызывает Resize(BoolArray.Num())
1017   Вызывает Fill(BoolArray)
```

<a id="sym-1415677"></a>

## FManagedBitArrayBase::Resize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1027 · function

```
void FManagedBitArrayBase::Resize(const int32 Size)
```

AST · строки 1027–1038

```
1029 Если (Size > Array.Num())
1031   Вызывает Array.Add(false, Size - Array.Num())
1033 Иначе
1033   Если (Size < Array.Num())
1035     Объявляет — const int32 NumToRemove = (Array.Num() - Size);
1036     Вызывает Array.RemoveAt((Array.Num() - NumToRemove), NumToRemove)
```

<a id="sym-1415678"></a>

## FManagedBitArrayBase::Reserve

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1045 · function

```
void FManagedBitArrayBase::Reserve(const int32 Size)
```

Передаёт управление Array.Reserve с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 1045–1048

```
1047 Вызывает Array.Reserve(Size)
```

<a id="sym-1415679"></a>

## FManagedBitArrayBase::Empty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1054 · function

```
void FManagedBitArrayBase::Empty()
```

Передаёт управление Array.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1054–1057

```
1056 Вызывает Array.Empty()
```

<a id="sym-1415680"></a>

## FManagedBitArrayBase::Reorder

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1059 · function

```
void FManagedBitArrayBase::Reorder(const TArray<int32> & NewOrder)
```

AST · строки 1059–1069

```
1061 Объявляет — const int32 NumElements = Num();
1062 Вызывает check(NewOrder.Num() == NumElements)
1063 Объявляет — TBitArray<> NewArray(false, NumElements);
1064 Цикл — for (int32 OriginalIdx = 0; OriginalIdx < NumElements; ++OriginalIdx)
1066   Записывает в NewArray[OriginalIdx] значение Array[NewOrder[OriginalIdx]]
1068 Вызывает Exchange(Array, NewArray)
```

<a id="sym-1415681"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1100 · function

```
TManagedArray::TManagedArray()
```

AST · строки 1100–1101

```
1101 Пустое тело функции.
```

<a id="sym-1415682"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1103 · function

```
TManagedArray::TManagedArray(const TArray<InElementType> & Other)
```

Границы Ctags · строки 1103–1105

```
1105 Пустое тело функции.
```

<a id="sym-1415683"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1107 · function

```
TManagedArray::TManagedArray(TManagedArray<InElementType> && Other)
```

Границы Ctags · строки 1107–1109

```
1109 Пустое тело функции.
```

<a id="sym-1415684"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1111 · function

```
TManagedArray::TManagedArray(TArray<InElementType> && Other)
```

Границы Ctags · строки 1111–1113

```
1113 Пустое тело функции.
```

<a id="sym-1415685"></a>

## TManagedArray::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1115 · function

```
TManagedArray & TManagedArray::operator =(TManagedArray<InElementType> && Other)
```

Границы Ctags · строки 1115–1119

```
1117 Вызывает TManagedArrayBase<InElementType>::operator=(MoveTemp(Other))
1118 Возвращает *this
```

<a id="sym-1415686"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1121 · prototype

```
TManagedArray::TManagedArray(const TManagedArray<InElementType> & Other)
```

Явное объявление · строки 1121–1121

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415687"></a>

## TManagedArray::~TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1123 · prototype

```
TManagedArray::~TManagedArray()
```

Явное объявление · строки 1123–1123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415688"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1132 · function

```
TManagedArray::TManagedArray()
```

AST · строки 1132–1133

```
1133 Пустое тело функции.
```

<a id="sym-1415689"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1135 · function

```
TManagedArray::TManagedArray(const TArray<int32> & Other)
```

Границы Ctags · строки 1135–1137

```
1137 Пустое тело функции.
```

<a id="sym-1415690"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1139 · prototype

```
TManagedArray::TManagedArray(const TManagedArray<int32> & Other)
```

Явное объявление · строки 1139–1139

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415691"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1140 · prototype

```
TManagedArray::TManagedArray(TManagedArray<int32> && Other)
```

Явное объявление · строки 1140–1140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415692"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1141 · function

```
TManagedArray::TManagedArray(TArray<int32> && Other)
```

Границы Ctags · строки 1141–1143

```
1143 Пустое тело функции.
```

<a id="sym-1415693"></a>

## TManagedArray::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1144 · prototype

```
TManagedArray & TManagedArray::operator =(TManagedArray<int32> && Other)
```

Явное объявление · строки 1144–1144

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1415694"></a>

## TManagedArray::~TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1146 · prototype

```
TManagedArray::~TManagedArray()
```

Явное объявление · строки 1146–1146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415695"></a>

## TManagedArray::Reindex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1148 · function

```
void TManagedArray::Reindex(const TArray<int32> & Offsets,const int32 & FinalSize,const TArray<int32> & SortedDeletionList,const TSet<int32> & DeletionSet)
```

AST с фрагментами · строки 1148–1170

```
1150 Вызывает UE_LOGF(LogChaos, VeryVerbose, "TManagedArray<int32>[%p]::Reindex()",this)
1152 Объявляет — int32 ArraySize = Num(), MaskSize = Offsets.Num();
1153 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1155   Объявляет — int32 RemapVal = this->operator[](Index);
1156   Если (0 <= RemapVal)
1158     Вызывает ensure(RemapVal < MaskSize)
1159     Если (DeletionSet.Contains(this->operator[](Index)))
1161       Записывает в this->operator[](Index) значение INDEX_NONE
1163     Иначе
1165       Обновляет this->operator[](Index) операцией -= с Offsets[RemapVal]
1167     Вызывает ensure(-1 <= this->operator[](Index))
```

<a id="sym-1415696"></a>

## TManagedArray::ReindexFromLookup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1172 · function

```
void TManagedArray::ReindexFromLookup(const TArray<int32> & InverseNewOrder)
```

AST с фрагментами · строки 1172–1183

```
1174 Объявляет — const int32 ArraySize = Num();
1175 Цикл — for (int32 Index = 0; Index < ArraySize; ++Index)
1177   Объявляет — int32& Mapping = this->operator[](Index);
1178   Если (Mapping >= 0)
1180     Записывает в Mapping значение InverseNewOrder[Mapping]
```

<a id="sym-1415697"></a>

## TManagedArray::SetDefaults

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1185 · function

```
void TManagedArray::SetDefaults(uint32 StartSize,uint32 NumElements,bool bHasGroupIndexDependency)
```

AST с фрагментами · строки 1185–1194

```
1187 Если (bHasGroupIndexDependency)
1189   Цикл — for (uint32 Index = StartSize; Index < StartSize + NumElements; ++Index)
1191     Записывает в this->operator[](Index) значение INDEX_NONE
```

<a id="sym-1415698"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1202 · function

```
TManagedArray::TManagedArray()
```

AST · строки 1202–1203

```
1203 Пустое тело функции.
```

<a id="sym-1415699"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1205 · function

```
TManagedArray::TManagedArray(const TArray<FTransform3f> & Other)
```

Границы Ctags · строки 1205–1207

```
1207 Пустое тело функции.
```

<a id="sym-1415700"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1209 · prototype

```
TManagedArray::TManagedArray(const TManagedArray<FTransform3f> & Other)
```

Явное объявление · строки 1209–1209

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415701"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1210 · prototype

```
TManagedArray::TManagedArray(TManagedArray<FTransform3f> && Other)
```

Явное объявление · строки 1210–1210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415702"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1211 · function

```
TManagedArray::TManagedArray(TArray<FTransform3f> && Other)
```

Границы Ctags · строки 1211–1213

```
1213 Пустое тело функции.
```

<a id="sym-1415703"></a>

## TManagedArray::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1214 · prototype

```
TManagedArray & TManagedArray::operator =(TManagedArray<FTransform3f> && Other)
```

Явное объявление · строки 1214–1214

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1415704"></a>

## TManagedArray::~TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1216 · prototype

```
TManagedArray::~TManagedArray()
```

Явное объявление · строки 1216–1216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415705"></a>

## TManagedArray::Convert

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1222 · function

```
void TManagedArray::Convert(const FManagedArrayBase & NewArray)
```

AST · строки 1222–1231

```
1224 Вызывает check(NewArray.GetTypeSize() != GetTypeSize())
1225 Вызывает check(NewArray.GetTypeSize() == 2 * GetTypeSize())
1226 Вызывает check(NewArray.GetTypeSize() == sizeof(FTransform))
1227 Объявляет — const TManagedArrayBase<FTransform>& NewTypedArray = static_cast<const TManagedArrayBase<FTransform>&>(NewArray);
1228 Объявляет — const int32 Size = NewTypedArray.Num();
1229 Вызывает Resize(Size)
1230 Вызывает InitHelper(Array, NewTypedArray, Size)
```

<a id="sym-1415706"></a>

## TManagedArray::Convert

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1241 · function

```
void TManagedArray::Convert(const FManagedArrayBase & NewArray)
```

AST · строки 1241–1253

```
1243 Вызывает check(NewArray.GetTypeSize() != GetTypeSize())
1244 Вызывает check(NewArray.GetTypeSize() == sizeof(int32))
1246 Объявляет — const TManagedArrayBase<int32>& NewTypedArray = static_cast<const TManagedArrayBase<int32>&>(NewArray);
1247 Объявляет — const int32 Size = NewTypedArray.Num();
1248 Вызывает Resize(Size)
1249 Цикл — for (int32 Index = 0; Index < Size; Index++)
1251   Записывает в Array[Index] значение NewTypedArray[Index] != INDEX_NONE
```

<a id="sym-1415707"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1262 · function

```
TManagedArray::TManagedArray()
```

AST · строки 1262–1263

```
1263 Пустое тело функции.
```

<a id="sym-1415708"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1265 · function

```
TManagedArray::TManagedArray(const TArray<TSet<int32>> & Other)
```

Границы Ctags · строки 1265–1267

```
1267 Пустое тело функции.
```

<a id="sym-1415709"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1269 · prototype

```
TManagedArray::TManagedArray(const TManagedArray<TSet<int32>> & Other)
```

Явное объявление · строки 1269–1269

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415710"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1270 · prototype

```
TManagedArray::TManagedArray(TManagedArray<TSet<int32>> && Other)
```

Явное объявление · строки 1270–1270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415711"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1271 · function

```
TManagedArray::TManagedArray(TArray<TSet<int32>> && Other)
```

Границы Ctags · строки 1271–1273

```
1273 Пустое тело функции.
```

<a id="sym-1415712"></a>

## TManagedArray::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1274 · prototype

```
TManagedArray & TManagedArray::operator =(TManagedArray<TSet<int32>> && Other)
```

Явное объявление · строки 1274–1274

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1415713"></a>

## TManagedArray::~TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1276 · prototype

```
TManagedArray::~TManagedArray()
```

Явное объявление · строки 1276–1276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415714"></a>

## TManagedArray::Reindex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1278 · function

```
void TManagedArray::Reindex(const TArray<int32> & Offsets,const int32 & FinalSize,const TArray<int32> & SortedDeletionList,const TSet<int32> & DeletionSet)
```

AST с фрагментами · строки 1278–1302

```
1280 Вызывает UE_LOGF(LogChaos, VeryVerbose, "TManagedArray<TArray<int32>>[%p]::Reindex()", this)
1282 Объявляет — int32 ArraySize = Num(), MaskSize = Offsets.Num();
1284 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1286   Объявляет — TSet<int32>& NewSet = this->operator[](Index);
1288   Перебор — for (int32 Del : SortedDeletionList)
1290     Вызывает NewSet.Remove(Del)
1293   Объявляет — TSet<int32> OldSet = this->operator[](Index);
1294   Вызывает NewSet.Reset()
1296   Перебор — for (int32 StaleEntry : OldSet)
1298     Объявляет — const int32 NewEntry = StaleEntry >= 0 ? StaleEntry - Offsets[StaleEntry] : StaleEntry;
1299     Вызывает NewSet.Add(NewEntry)
```

<a id="sym-1415715"></a>

## TManagedArray::ReindexFromLookup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1304 · function

```
void TManagedArray::ReindexFromLookup(const TArray<int32> & InverseNewOrder)
```

AST с фрагментами · строки 1304–1321

```
1307 Объявляет — int32 ArraySize = Num();
1309 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1311   Объявляет — TSet<int32>& NewSet = this->operator[](Index);
1312   Объявляет — TSet<int32> OldSet = this->operator[](Index);
1313   Вызывает NewSet.Reset()
1315   Перебор — for (int32 StaleEntry : OldSet)
1317     Объявляет — const int32 NewEntry = StaleEntry >= 0 ? InverseNewOrder[StaleEntry] : StaleEntry;
1318     Вызывает NewSet.Add(NewEntry)
```

<a id="sym-1415716"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1330 · function

```
TManagedArray::TManagedArray()
```

AST · строки 1330–1331

```
1331 Пустое тело функции.
```

<a id="sym-1415717"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1333 · function

```
TManagedArray::TManagedArray(const TArray<FIntVector> & Other)
```

Границы Ctags · строки 1333–1335

```
1335 Пустое тело функции.
```

<a id="sym-1415718"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1337 · prototype

```
TManagedArray::TManagedArray(const TManagedArray<FIntVector> & Other)
```

Явное объявление · строки 1337–1337

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415719"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1338 · prototype

```
TManagedArray::TManagedArray(TManagedArray<FIntVector> && Other)
```

Явное объявление · строки 1338–1338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415720"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1339 · function

```
TManagedArray::TManagedArray(TArray<FIntVector> && Other)
```

Границы Ctags · строки 1339–1341

```
1341 Пустое тело функции.
```

<a id="sym-1415721"></a>

## TManagedArray::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1342 · prototype

```
TManagedArray & TManagedArray::operator =(TManagedArray<FIntVector> && Other)
```

Явное объявление · строки 1342–1342

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1415722"></a>

## TManagedArray::~TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1344 · prototype

```
TManagedArray::~TManagedArray()
```

Явное объявление · строки 1344–1344

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415723"></a>

## TManagedArray::Reindex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1346 · function

```
void TManagedArray::Reindex(const TArray<int32> & Offsets,const int32 & FinalSize,const TArray<int32> & SortedDeletionList,const TSet<int32> & DeletionSet)
```

AST с фрагментами · строки 1346–1370

```
1348 Вызывает UE_LOGF(LogChaos, VeryVerbose, "TManagedArray<FIntVector>[%p]::Reindex()", this)
1349 Объявляет — int32 ArraySize = Num(), MaskSize = Offsets.Num();
1350 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1352   Объявляет — const FIntVector & RemapVal = this->operator[](Index);
1353   Цикл — for (int i = 0; i < 3; i++)
1355     Если (0 <= RemapVal[i])
1357       Вызывает ensure(RemapVal[i] < MaskSize)
1358       Если (DeletionSet.Contains(this->operator[](Index)[i]))
1360         Записывает в this->operator[](Index)[i] значение INDEX_NONE
1362       Иначе
1364         Обновляет this->operator[](Index)[i] операцией -= с Offsets[RemapVal[i]]
1366       Операция — ensure(-1 <= this->operator[](Index)[i] && this->operator[](Index)[i] <= FinalSize
```

<a id="sym-1415724"></a>

## TManagedArray::ReindexFromLookup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1372 · function

```
void TManagedArray::ReindexFromLookup(const TArray<int32> & InverseNewOrder)
```

AST с фрагментами · строки 1372–1386

```
1374 Объявляет — int32 ArraySize = Num();
1375 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1377   Объявляет — FIntVector& RemapVal = this->operator[](Index);
1378   Цикл — for (int i = 0; i < 3; i++)
1380     Если (RemapVal[i] >= 0)
1382       Записывает в RemapVal[i] значение InverseNewOrder[RemapVal[i]]
```

<a id="sym-1415725"></a>

## TManagedArray::SetDefaults

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1388 · function

```
void TManagedArray::SetDefaults(uint32 StartSize,uint32 NumElements,bool bHasGroupIndexDependency)
```

AST с фрагментами · строки 1388–1397

```
1390 Если (bHasGroupIndexDependency)
1392   Цикл — for (uint32 Index = StartSize; Index < StartSize + NumElements; ++Index)
1394     Записывает в this->operator[](Index) значение FIntVector(INDEX_NONE)
```

<a id="sym-1415726"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1406 · function

```
TManagedArray::TManagedArray()
```

AST · строки 1406–1407

```
1407 Пустое тело функции.
```

<a id="sym-1415727"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1409 · function

```
TManagedArray::TManagedArray(const TArray<FIntVector2> & Other)
```

Границы Ctags · строки 1409–1411

```
1411 Пустое тело функции.
```

<a id="sym-1415728"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1413 · prototype

```
TManagedArray::TManagedArray(const TManagedArray<FIntVector2> & Other)
```

Явное объявление · строки 1413–1413

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415729"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1414 · prototype

```
TManagedArray::TManagedArray(TManagedArray<FIntVector2> && Other)
```

Явное объявление · строки 1414–1414

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415730"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1415 · function

```
TManagedArray::TManagedArray(TArray<FIntVector2> && Other)
```

Границы Ctags · строки 1415–1417

```
1417 Пустое тело функции.
```

<a id="sym-1415731"></a>

## TManagedArray::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1418 · prototype

```
TManagedArray & TManagedArray::operator =(TManagedArray<FIntVector2> && Other)
```

Явное объявление · строки 1418–1418

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1415732"></a>

## TManagedArray::~TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1420 · prototype

```
TManagedArray::~TManagedArray()
```

Явное объявление · строки 1420–1420

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415733"></a>

## TManagedArray::Reindex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1422 · function

```
void TManagedArray::Reindex(const TArray<int32> & Offsets,const int32 & FinalSize,const TArray<int32> & SortedDeletionList,const TSet<int32> & DeletionSet)
```

AST с фрагментами · строки 1422–1446

```
1424 Вызывает UE_LOGF(LogChaos, VeryVerbose, "TManagedArray<FIntVector>[%p]::Reindex()", this)
1425 Объявляет — int32 ArraySize = Num(), MaskSize = Offsets.Num();
1426 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1428   Объявляет — const FIntVector2& RemapVal = this->operator[](Index);
1429   Цикл — for (int i = 0; i < 2; i++)
1431     Если (0 <= RemapVal[i])
1433       Вызывает ensure(RemapVal[i] < MaskSize)
1434       Если (DeletionSet.Contains(this->operator[](Index)[i]))
1436         Записывает в this->operator[](Index)[i] значение INDEX_NONE
1438       Иначе
1440         Обновляет this->operator[](Index)[i] операцией -= с Offsets[RemapVal[i]]
1442       Операция — ensure(-1 <= this->operator[](Index)[i] && this->operator[](Index)[i] <= FinalSize
```

<a id="sym-1415734"></a>

## TManagedArray::ReindexFromLookup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1448 · function

```
void TManagedArray::ReindexFromLookup(const TArray<int32> & InverseNewOrder)
```

AST с фрагментами · строки 1448–1462

```
1450 Объявляет — int32 ArraySize = Num();
1451 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1453   Объявляет — FIntVector2& RemapVal = this->operator[](Index);
1454   Цикл — for (int i = 0; i < 2; i++)
1456     Если (RemapVal[i] >= 0)
1458       Записывает в RemapVal[i] значение InverseNewOrder[RemapVal[i]]
```

<a id="sym-1415735"></a>

## TManagedArray::SetDefaults

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1464 · function

```
void TManagedArray::SetDefaults(uint32 StartSize,uint32 NumElements,bool bHasGroupIndexDependency)
```

AST с фрагментами · строки 1464–1473

```
1466 Если (bHasGroupIndexDependency)
1468   Цикл — for (uint32 Index = StartSize; Index < StartSize + NumElements; ++Index)
1470     Записывает в this->operator[](Index) значение FIntVector2(INDEX_NONE)
```

<a id="sym-1415736"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1482 · function

```
TManagedArray::TManagedArray()
```

AST · строки 1482–1483

```
1483 Пустое тело функции.
```

<a id="sym-1415737"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1485 · function

```
TManagedArray::TManagedArray(const TArray<TArray<FIntVector2>> & Other)
```

Границы Ctags · строки 1485–1487

```
1487 Пустое тело функции.
```

<a id="sym-1415738"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1489 · prototype

```
TManagedArray::TManagedArray(const TManagedArray<TArray<FIntVector2>> & Other)
```

Явное объявление · строки 1489–1489

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415739"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1490 · prototype

```
TManagedArray::TManagedArray(TManagedArray<TArray<FIntVector2>> && Other)
```

Явное объявление · строки 1490–1490

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415740"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1491 · function

```
TManagedArray::TManagedArray(TArray<TArray<FIntVector2>> && Other)
```

Границы Ctags · строки 1491–1493

```
1493 Пустое тело функции.
```

<a id="sym-1415741"></a>

## TManagedArray::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1494 · prototype

```
TManagedArray & TManagedArray::operator =(TManagedArray<TArray<FIntVector2>> && Other)
```

Явное объявление · строки 1494–1494

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1415742"></a>

## TManagedArray::~TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1496 · prototype

```
TManagedArray::~TManagedArray()
```

Явное объявление · строки 1496–1496

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415743"></a>

## TManagedArray::Reindex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1498 · function

```
void TManagedArray::Reindex(const TArray<int32> & Offsets,const int32 & FinalSize,const TArray<int32> & SortedDeletionList,const TSet<int32> & DeletionSet)
```

AST с фрагментами · строки 1498–1526

```
1500 Вызывает UE_LOGF(LogChaos, VeryVerbose, "TManagedArray<FIntVector>[%p]::Reindex()", this)
1501 Объявляет — int32 ArraySize = Num(), MaskSize = Offsets.Num();
1502 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1504   Объявляет — const TArray<FIntVector2>& RemapValArray = this->operator[](Index);
1505   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < RemapValArray.Num(); ArrayIndex++)
1507     Объявляет — const FIntVector2& RemapVal = RemapValArray[ArrayIndex];
1508     Цикл — for (int i = 0; i < 2; i++)
1510       Если (0 <= RemapVal[i])
1512         Вызывает ensure(RemapVal[i] < MaskSize)
1513         Если (DeletionSet.Contains(this->operator[](Index)[ArrayIndex][i]))
1515           Записывает в this->operator[](Index)[ArrayIndex][i] значение INDEX_NONE
1517         Иначе
1519           Обновляет this->operator[](Index)[ArrayIndex][i] операцией -= с Offsets[RemapVal[i]]
1521         Операция — ensure(-1 <= this->operator[](Index)[ArrayIndex][i] && this->operator[](Index)[ArrayIndex][i] <= FinalSize
```

<a id="sym-1415744"></a>

## TManagedArray::ReindexFromLookup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1528 · function

```
void TManagedArray::ReindexFromLookup(const TArray<int32> & InverseNewOrder)
```

AST с фрагментами · строки 1528–1546

```
1530 Объявляет — int32 ArraySize = Num();
1531 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1533   Объявляет — TArray<FIntVector2>& RemapValArray = this->operator[](Index);
1534   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < RemapValArray.Num(); ArrayIndex++)
1536     Объявляет — FIntVector2& RemapVal = RemapValArray[ArrayIndex];
1537     Цикл — for (int i = 0; i < 2; i++)
1539       Если (RemapVal[i] >= 0)
1541         Записывает в RemapVal[i] значение InverseNewOrder[RemapVal[i]]
```

<a id="sym-1415745"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1555 · function

```
TManagedArray::TManagedArray()
```

AST · строки 1555–1556

```
1556 Пустое тело функции.
```

<a id="sym-1415746"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1558 · function

```
TManagedArray::TManagedArray(const TArray<FIntVector4> & Other)
```

Границы Ctags · строки 1558–1560

```
1560 Пустое тело функции.
```

<a id="sym-1415747"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1562 · prototype

```
TManagedArray::TManagedArray(const TManagedArray<FIntVector4> & Other)
```

Явное объявление · строки 1562–1562

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415748"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1563 · prototype

```
TManagedArray::TManagedArray(TManagedArray<FIntVector4> && Other)
```

Явное объявление · строки 1563–1563

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415749"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1564 · function

```
TManagedArray::TManagedArray(TArray<FIntVector4> && Other)
```

Границы Ctags · строки 1564–1566

```
1566 Пустое тело функции.
```

<a id="sym-1415750"></a>

## TManagedArray::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1567 · prototype

```
TManagedArray & TManagedArray::operator =(TManagedArray<FIntVector4> && Other)
```

Явное объявление · строки 1567–1567

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1415751"></a>

## TManagedArray::~TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1569 · prototype

```
TManagedArray::~TManagedArray()
```

Явное объявление · строки 1569–1569

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415752"></a>

## TManagedArray::Reindex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1571 · function

```
void TManagedArray::Reindex(const TArray<int32> & Offsets,const int32 & FinalSize,const TArray<int32> & SortedDeletionList,const TSet<int32> & DeletionSet)
```

AST с фрагментами · строки 1571–1595

```
1573 Вызывает UE_LOGF(LogChaos, VeryVerbose, "TManagedArray<FIntVector>[%p]::Reindex()", this)
1574 Объявляет — int32 ArraySize = Num(), MaskSize = Offsets.Num();
1575 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1577   Объявляет — const FIntVector4& RemapVal = this->operator[](Index);
1578   Цикл — for (int i = 0; i < 4; i++)
1580     Если (0 <= RemapVal[i])
1582       Вызывает ensure(RemapVal[i] < MaskSize)
1583       Если (DeletionSet.Contains(this->operator[](Index)[i]))
1585         Записывает в this->operator[](Index)[i] значение INDEX_NONE
1587       Иначе
1589         Обновляет this->operator[](Index)[i] операцией -= с Offsets[RemapVal[i]]
1591       Операция — ensure(-1 <= this->operator[](Index)[i] && this->operator[](Index)[i] <= FinalSize
```

<a id="sym-1415753"></a>

## TManagedArray::ReindexFromLookup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1597 · function

```
void TManagedArray::ReindexFromLookup(const TArray<int32> & InverseNewOrder)
```

AST с фрагментами · строки 1597–1611

```
1599 Объявляет — int32 ArraySize = Num();
1600 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1602   Объявляет — FIntVector4& RemapVal = this->operator[](Index);
1603   Цикл — for (int i = 0; i < 4; i++)
1605     Если (RemapVal[i] >= 0)
1607       Записывает в RemapVal[i] значение InverseNewOrder[RemapVal[i]]
```

<a id="sym-1415754"></a>

## TManagedArray::SetDefaults

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1613 · function

```
void TManagedArray::SetDefaults(uint32 StartSize,uint32 NumElements,bool bHasGroupIndexDependency)
```

AST с фрагментами · строки 1613–1622

```
1615 Если (bHasGroupIndexDependency)
1617   Цикл — for (uint32 Index = StartSize; Index < StartSize + NumElements; ++Index)
1619     Записывает в this->operator[](Index) значение FIntVector4(INDEX_NONE)
```

<a id="sym-1415755"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1631 · function

```
TManagedArray::TManagedArray()
```

AST · строки 1631–1632

```
1632 Пустое тело функции.
```

<a id="sym-1415756"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1634 · function

```
TManagedArray::TManagedArray(const TArray<TArray<int32>> & Other)
```

Границы Ctags · строки 1634–1636

```
1636 Пустое тело функции.
```

<a id="sym-1415757"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1638 · prototype

```
TManagedArray::TManagedArray(const TManagedArray<TArray<int32>> & Other)
```

Явное объявление · строки 1638–1638

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415758"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1639 · prototype

```
TManagedArray::TManagedArray(TManagedArray<TArray<int32>> && Other)
```

Явное объявление · строки 1639–1639

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415759"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1640 · function

```
TManagedArray::TManagedArray(TArray<TArray<int32>> && Other)
```

Границы Ctags · строки 1640–1642

```
1642 Пустое тело функции.
```

<a id="sym-1415760"></a>

## TManagedArray::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1643 · prototype

```
TManagedArray & TManagedArray::operator =(TManagedArray<TArray<int32>> && Other)
```

Явное объявление · строки 1643–1643

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1415761"></a>

## TManagedArray::~TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1645 · prototype

```
TManagedArray::~TManagedArray()
```

Явное объявление · строки 1645–1645

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415762"></a>

## TManagedArray::Reindex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1647 · function

```
void TManagedArray::Reindex(const TArray<int32> & Offsets,const int32 & FinalSize,const TArray<int32> & SortedDeletionList,const TSet<int32> & DeletionSet)
```

AST с фрагментами · строки 1647–1671

```
1649 Вызывает UE_LOGF(LogChaos, VeryVerbose, "TManagedArray<FIntVector>[%p]::Reindex()", this)
1650 Объявляет — int32 ArraySize = Num(), MaskSize = Offsets.Num();
1651 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1653   Объявляет — const TArray<int32>& RemapValArray = this->operator[](Index);
1654   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < RemapValArray.Num(); ArrayIndex++)
1656     Если (0 <= RemapValArray[ArrayIndex])
1658       Вызывает ensure(RemapValArray[ArrayIndex] < MaskSize)
1659       Если (DeletionSet.Contains(this->operator[](Index)[ArrayIndex]))
1661         Записывает в this->operator[](Index)[ArrayIndex] значение INDEX_NONE
1663       Иначе
1665         Обновляет this->operator[](Index)[ArrayIndex] операцией -= с Offsets[RemapValArray[ArrayIndex]]
1667       Операция — ensure(-1 <= this->operator[](Index)[ArrayIndex] && this->operator[](Index)[ArrayIndex] <= FinalSize
```

<a id="sym-1415763"></a>

## TManagedArray::ReindexFromLookup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1673 · function

```
void TManagedArray::ReindexFromLookup(const TArray<int32> & InverseNewOrder)
```

AST с фрагментами · строки 1673–1687

```
1675 Объявляет — int32 ArraySize = Num();
1676 Цикл — for (int32 Index = 0; Index < ArraySize; Index++)
1678   Объявляет — TArray<int32>& RemapValArray = this->operator[](Index);
1679   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < RemapValArray.Num(); ArrayIndex++)
1681     Если (RemapValArray[ArrayIndex] >= 0)
1683       Записывает в RemapValArray[ArrayIndex] значение InverseNewOrder[RemapValArray[ArrayIndex]]
```

<a id="sym-1415764"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1696 · prototype

```
TManagedArray::TManagedArray()
```

Явное объявление · строки 1696–1696

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415765"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1698 · function

```
TManagedArray::TManagedArray(const TArray<TArray<FIntVector3>> & Other)
```

AST · строки 1698–1700

```
1699 Инициализирует — : TManagedArrayBase<TArray<FIntVector3>>(Other)
1700 Пустое тело функции.
```

<a id="sym-1415766"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1702 · prototype

```
TManagedArray::TManagedArray(const TManagedArray<TArray<FIntVector3>> & Other)
```

Явное объявление · строки 1702–1702

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415767"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1703 · prototype

```
TManagedArray::TManagedArray(TManagedArray<TArray<FIntVector3>> && Other)
```

Явное объявление · строки 1703–1703

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415768"></a>

## TManagedArray::TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1704 · function

```
TManagedArray::TManagedArray(TArray<TArray<FIntVector3>> && Other)
```

AST · строки 1704–1706

```
1705 Инициализирует — : TManagedArrayBase<TArray<FIntVector3>>(MoveTemp(Other))
1706 Пустое тело функции.
```

<a id="sym-1415769"></a>

## TManagedArray::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1708 · prototype

```
TManagedArray & TManagedArray::operator =(TManagedArray<TArray<FIntVector3>> && Other)
```

Явное объявление · строки 1708–1708

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1415770"></a>

## TManagedArray::~TManagedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1710 · prototype

```
TManagedArray::~TManagedArray()
```

Явное объявление · строки 1710–1710

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415771"></a>

## TManagedArray::Reindex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1712 · function

```
void TManagedArray::Reindex(const TArray<int32> & Offsets,const int32 & FinalSize,const TArray<int32> & SortedDeletionList,const TSet<int32> & DeletionSet)
```

AST с фрагментами · строки 1712–1741

```
1714 Вызывает UE_LOGF(LogChaos, VeryVerbose, "TManagedArray<FIntVector>[%p]::Reindex()", this)
1715 Объявляет — const int32 ArraySize = Num();
1716 Объявляет — const int32 MaskSize = Offsets.Num();
1717 Цикл — for (int32 Index = 0; Index < ArraySize; ++Index)
1719   Объявляет — const TArray<FIntVector3>& RemapValArray = this->operator[](Index);
1720   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < RemapValArray.Num(); ++ArrayIndex)
1722     Объявляет — const FIntVector3& RemapVal = RemapValArray[ArrayIndex];
1723     Цикл — for (int32 i = 0; i < FIntVector3::Num(); ++i)
1725       Если (0 <= RemapVal[i])
1727         Вызывает ensure(RemapVal[i] < MaskSize)
1728         Если (DeletionSet.Contains(this->operator[](Index)[ArrayIndex][i]))
1730           Записывает в this->operator[](Index)[ArrayIndex][i] значение INDEX_NONE
1732         Иначе
1734           Обновляет this->operator[](Index)[ArrayIndex][i] операцией -= с Offsets[RemapVal[i]]
1736         Операция — ensure(-1 <= this->operator[](Index)[ArrayIndex][i] && this->operator[](Index)[ArrayIndex][i] <= FinalSize
```

<a id="sym-1415772"></a>

## TManagedArray::ReindexFromLookup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArray.h, строка 1743 · function

```
void TManagedArray::ReindexFromLookup(const TArray<int32> & InverseNewOrder)
```

AST с фрагментами · строки 1743–1761

```
1745 Объявляет — const int32 ArraySize = Num();
1746 Цикл — for (int32 Index = 0; Index < ArraySize; ++Index)
1748   Объявляет — TArray<FIntVector3>& RemapValArray = this->operator[](Index);
1749   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < RemapValArray.Num(); ++ArrayIndex)
1751     Объявляет — FIntVector3& RemapVal = RemapValArray[ArrayIndex];
1752     Цикл — for (int32 i = 0; i < FIntVector3::Num(); ++i)
1754       Если (RemapVal[i] >= 0)
1756         Записывает в RemapVal[i] значение InverseNewOrder[RemapVal[i]]
```

<a id="sym-1415773"></a>

## TManagedArrayAccessor::TManagedArrayAccessor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 22 · function

```
TManagedArrayAccessor::TManagedArrayAccessor(FManagedArrayCollection & InCollection,const FName & InAttributeName,const FName & InAttributeGroup,const FName & InDefaultGroupDependency=NAME_None)
```

AST · строки 22–30

```
23 Инициализирует — : ConstCollection(InCollection) , Collection(&InCollection) , Name(InAttributeName) , Group(InAttributeGroup) , DefaultGroupDependency(InDefaultGroupDependency) , AttributeArray(InCollection.FindAttributeTyped<T>(InAttributeName, InAttributeGroup)) , ConstAttributeArray(AttributeArray)
30 Пустое тело функции.
```

<a id="sym-1415774"></a>

## TManagedArrayAccessor::TManagedArrayAccessor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 32 · function

```
TManagedArrayAccessor::TManagedArrayAccessor(const FManagedArrayCollection & InCollection,const FName & InAttributeName,const FName & InAttributeGroup,const FName & InDefaultGroupDependency=NAME_None)
```

AST · строки 32–40

```
33 Инициализирует — : ConstCollection(InCollection) , Collection(nullptr) , Name(InAttributeName) , Group(InAttributeGroup) , DefaultGroupDependency(InDefaultGroupDependency) , AttributeArray(nullptr) , ConstAttributeArray(InCollection.FindAttributeTyped<T>(InAttributeName, InAttributeGroup))
40 Пустое тело функции.
```

<a id="sym-1415775"></a>

## TManagedArrayAccessor::GetConstCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 42 · function

```
const FManagedArrayCollection & TManagedArrayAccessor::GetConstCollection() const
```

Границы Ctags · строки 42–42

```
42 Возвращает ConstCollection
```

<a id="sym-1415776"></a>

## TManagedArrayAccessor::GetCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 43 · function

```
FManagedArrayCollection * TManagedArrayAccessor::GetCollection()
```

AST · строки 43–43

```
43 Вызывает check(!IsConst())
43 Возвращает Collection
```

<a id="sym-1415777"></a>

## TManagedArrayAccessor::GetName

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 45 · function

```
FName TManagedArrayAccessor::GetName() const
```

AST · строки 45–45

```
45 Возвращает Name
```

<a id="sym-1415778"></a>

## TManagedArrayAccessor::GetGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 47 · function

```
FName TManagedArrayAccessor::GetGroup() const
```

AST · строки 47–47

```
47 Возвращает Group
```

<a id="sym-1415779"></a>

## TManagedArrayAccessor::GetGroupDependency

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 49 · function

```
FName TManagedArrayAccessor::GetGroupDependency() const
```

AST · строки 49–49

```
49 Возвращает IsValid() ? ConstCollection.GetDependency(Name, Group) : DefaultGroupDependency
```

<a id="sym-1415780"></a>

## TManagedArrayAccessor::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 51 · function

```
bool TManagedArrayAccessor::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 51–51

```
51 Возвращает Collection == nullptr
```

<a id="sym-1415781"></a>

## TManagedArrayAccessor::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 53 · function

```
bool TManagedArrayAccessor::IsValid() const
```

Результат определяет оператор != для левого операнда ConstAttributeArray и правого операнда nullptr.

AST · строки 53–53

```
53 Возвращает ConstAttributeArray != nullptr
```

<a id="sym-1415782"></a>

## TManagedArrayAccessor::IsPersistent

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 55 · function

```
bool TManagedArrayAccessor::IsPersistent() const
```

Возвращает результат ConstCollection.IsAttributePersistent с аргументами Name, Group. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает ConstCollection.IsAttributePersistent(Name, Group)
```

<a id="sym-1415783"></a>

## TManagedArrayAccessor::IsValidIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 57 · function

```
bool TManagedArrayAccessor::IsValidIndex(int32 Index) const
```

AST · строки 57–61

```
59 Вызывает check(IsValid())
60 Возвращает (Index >= 0) && (Index < ConstAttributeArray->Num())
```

<a id="sym-1415784"></a>

## TManagedArrayAccessor::AddElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 63 · function

```
int32 TManagedArrayAccessor::AddElements(int32 NumElements) const
```

AST · строки 63–67

```
65 Вызывает check(!IsConst())
66 Возвращает Collection->AddElements(NumElements, Group)
```

<a id="sym-1415785"></a>

## TManagedArrayAccessor::RemoveElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 69 · function

```
void TManagedArrayAccessor::RemoveElements(int32 NumElements,int32 Position)
```

AST · строки 69–73

```
71 Вызывает check(!IsConst())
72 Возвращает Collection->RemoveElements(Group, NumElements, Position)
```

<a id="sym-1415786"></a>

## TManagedArrayAccessor::SetNumElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 75 · function

```
void TManagedArrayAccessor::SetNumElements(int32 InNumElements)
```

AST · строки 75–91

```
77 Вызывает check(!IsConst())
78 Вызывает check(InNumElements >= 0)
79 Объявляет — const int32 NumElements = Num();
80 Если (const int32 Delta = InNumElements - NumElements)
82   Если (Delta > 0)
84     Вызывает Collection->AddElements(Delta, Group)
86   Иначе
88     Вызывает Collection->RemoveElements(Group, -Delta, InNumElements)
```

<a id="sym-1415787"></a>

## TManagedArrayAccessor::operator []

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 94 · function

```
const T & TManagedArrayAccessor::operator [](int32 Index) const
```

Границы Ctags · строки 94–98

```
96 Вызывает check(IsValid())
97 Возвращает (*ConstAttributeArray)[Index]
```

<a id="sym-1415788"></a>

## TManagedArrayAccessor::Get

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 101 · function

```
const TManagedArray<T> & TManagedArrayAccessor::Get() const
```

Границы Ctags · строки 101–105

```
103 Вызывает check(IsValid())
104 Возвращает *ConstAttributeArray
```

<a id="sym-1415789"></a>

## TManagedArrayAccessor::Find

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 108 · function

```
const TManagedArray<T> * TManagedArrayAccessor::Find() const
```

AST · строки 108–111

```
110 Возвращает ConstAttributeArray
```

<a id="sym-1415790"></a>

## TManagedArrayAccessor::Modify

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 114 · function

```
TManagedArray<T> & TManagedArrayAccessor::Modify()
```

Границы Ctags · строки 114–119

```
116 Вызывает check(AttributeArray!=nullptr && !IsConst())
117 Вызывает AttributeArray->MarkDirty()
118 Возвращает *AttributeArray
```

<a id="sym-1415791"></a>

## TManagedArrayAccessor::ModifyAt

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 122 · function

```
void TManagedArrayAccessor::ModifyAt(int32 Index,const T & NewValue)
```

AST · строки 122–127

```
124 Вызывает check(AttributeArray != nullptr && !IsConst())
125 Вызывает AttributeArray->MarkDirty()
126 Записывает в (*AttributeArray)[Index] значение NewValue
```

<a id="sym-1415792"></a>

## TManagedArrayAccessor::Add

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 130 · function

```
TManagedArray<T> & TManagedArrayAccessor::Add(ManageArrayAccessor::EPersistencePolicy PersistencePolicy=ManageArrayAccessor::EPersistencePolicy::MakePersistent,FName InGroupDependency=FName (NAME_None))
```

Границы Ctags · строки 130–154

```
133 Вызывает check(!IsConst())
134 Если (PersistencePolicy == ManageArrayAccessor::EPersistencePolicy::MakePersistent && !IsPersistent())
136   Вызывает Remove()
139 Если (!Collection->HasGroup(Group))
141   Вызывает Collection->AddGroup(Group)
144 Объявляет — FName LocalGroupDependency = DefaultGroupDependency;
145 Если (!InGroupDependency.IsNone())
147   Записывает в LocalGroupDependency значение InGroupDependency
150 Объявляет — bool bSaved = (PersistencePolicy == ManageArrayAccessor::EPersistencePolicy::MakePersistent);
151 Объявляет — FManagedArrayCollection::FConstructionParameters Params(LocalGroupDependency, bSaved);
152 Записывает в ConstAttributeArray значение AttributeArray = &Collection->AddAttribute<T>(Name, Group, Params)
153 Возвращает *AttributeArray
```

<a id="sym-1415793"></a>

## TManagedArrayAccessor::AddAndFill

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 157 · function

```
void TManagedArrayAccessor::AddAndFill(const T & Value,ManageArrayAccessor::EPersistencePolicy PersistencePolicy=ManageArrayAccessor::EPersistencePolicy::MakePersistent,FName InGroupDependency=FName (NAME_None))
```

AST · строки 157–167

```
161 Вызывает check(!IsConst())
162 Если (!Collection->HasAttribute(Name, Group))
164   Вызывает Add(PersistencePolicy, InGroupDependency)
165   Вызывает AttributeArray->Fill(Value)
```

<a id="sym-1415794"></a>

## TManagedArrayAccessor::Fill

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 170 · function

```
void TManagedArrayAccessor::Fill(const T & Value)
```

AST · строки 170–177

```
172 Вызывает check(!IsConst())
173 Если (AttributeArray)
175   Вызывает AttributeArray->Fill(Value)
```

<a id="sym-1415795"></a>

## TManagedArrayAccessor::Copy

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 180 · function

```
void TManagedArrayAccessor::Copy(const TManagedArrayAccessor<T> & FromAttribute)
```

AST · строки 180–187

```
182 Вызывает check(!IsConst())
183 Вызывает Collection->CopyAttribute(FromAttribute.ConstCollection, FromAttribute.Name, Name, Group)
185 Записывает в AttributeArray значение Collection->FindAttributeTyped<T>(Name, Group)
186 Записывает в ConstAttributeArray значение AttributeArray
```

<a id="sym-1415796"></a>

## TManagedArrayAccessor::Remove

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 189 · function

```
void TManagedArrayAccessor::Remove()
```

AST · строки 189–194

```
191 Вызывает check(!IsConst())
192 Вызывает Collection->RemoveAttribute(Name, Group)
193 Записывает в ConstAttributeArray значение AttributeArray = nullptr
```

<a id="sym-1415797"></a>

## TManagedArrayAccessor::Num

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayAccessor.h, строка 196 · function

```
int32 TManagedArrayAccessor::Num() const
```

AST · строки 196–201

```
198 Возвращает ConstAttributeArray ? ConstAttributeArray->Num() : ConstCollection.NumElements(Group)
```

<a id="sym-1415798"></a>

## FAttributeAndGroupId::operator ==

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 26 · function

```
bool FAttributeAndGroupId::operator ==(const FAttributeAndGroupId & Other) const
```

AST · строки 26–29

```
28 Возвращает ((AttributeName == Other.AttributeName) && (GroupName == Other.GroupName))
```

<a id="sym-1415799"></a>

## FManagedArrayCollection::FManagedArrayCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 63 · prototype

```
FManagedArrayCollection::FManagedArrayCollection()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400460)

<a id="sym-1415800"></a>

## FManagedArrayCollection::~FManagedArrayCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 64 · prototype

```
FManagedArrayCollection::~FManagedArrayCollection()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400461)

<a id="sym-1415801"></a>

## FManagedArrayCollection::FManagedArrayCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 66 · prototype

```
FManagedArrayCollection::FManagedArrayCollection(const FManagedArrayCollection & In)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400462)

<a id="sym-1415802"></a>

## FManagedArrayCollection::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 67 · prototype

```
FManagedArrayCollection & FManagedArrayCollection::operator =(const FManagedArrayCollection & In)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400463)

<a id="sym-1415803"></a>

## FManagedArrayCollection::FManagedArrayCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 68 · prototype

```
FManagedArrayCollection::FManagedArrayCollection(FManagedArrayCollection &&)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400464)

<a id="sym-1415804"></a>

## FManagedArrayCollection::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 69 · prototype

```
FManagedArrayCollection & FManagedArrayCollection::operator =(FManagedArrayCollection &&)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400465)

<a id="sym-1415805"></a>

## FManagedArrayCollection::operator ==

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 71 · prototype

```
bool FManagedArrayCollection::operator ==(const FManagedArrayCollection & Other) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400466)

<a id="sym-1415806"></a>

## FManagedArrayCollection::FConstructionParameters::FConstructionParameters

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 80 · function

```
FManagedArrayCollection::FConstructionParameters::FConstructionParameters(FName GroupIndexDependencyIn=NAME_None,bool SavedIn=true,bool bInAllowCircularDependency=false)
```

AST · строки 80–85

```
82 Инициализирует — : GroupIndexDependency(GroupIndexDependencyIn) , Saved(SavedIn) , bAllowCircularDependency(bInAllowCircularDependency)
85 Пустое тело функции.
```

<a id="sym-1415807"></a>

## FManagedArrayCollection::FProcessingParameters::FProcessingParameters

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 94 · function

```
FManagedArrayCollection::FProcessingParameters::FProcessingParameters()
```

AST · строки 94–94

```
94 Инициализирует — : bDoValidation(true), bReindexDependentAttibutes(true)
94 Пустое тело функции.
```

<a id="sym-1415808"></a>

## FManagedArrayCollection::FManagedType::FManagedType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 102 · function

```
FManagedArrayCollection::FManagedType::FManagedType(EManagedArrayType InType,FName InName,FName InGroup)
```

AST · строки 102–103

```
103 Инициализирует — : Type(InType), Name(InName), Group(InGroup)
103 Пустое тело функции.
```

<a id="sym-1415809"></a>

## FManagedArrayCollection::TManagedType::TManagedType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 112 · function

```
FManagedArrayCollection::TManagedType::TManagedType(FName InName,FName InGroup)
```

AST · строки 112–113

```
112 Инициализирует — : FManagedType(ManagedArrayType<T>(), InName, InGroup)
113 Пустое тело функции.
```

<a id="sym-1415810"></a>

## FManagedArrayCollection::StaticType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 119 · function

```
FName FManagedArrayCollection::StaticType()
```

Возвращает результат FName с аргументами "FManagedArrayCollection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает FName("FManagedArrayCollection")
```

<a id="sym-1415811"></a>

## FManagedArrayCollection::IsAType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 121 · function

```
bool FManagedArrayCollection::IsAType(FName InTypeName) const
```

AST · строки 121–121

```
121 Возвращает InTypeName.IsEqual(FManagedArrayCollection::StaticType())
```

<a id="sym-1415812"></a>

## FManagedArrayCollection::IsA

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 124 · function

```
bool FManagedArrayCollection::IsA()
```

AST · строки 124–124

```
124 Возвращает IsAType(T::StaticType())
```

<a id="sym-1415813"></a>

## FManagedArrayCollection::Cast

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 127 · function

```
T * FManagedArrayCollection::Cast()
```

AST · строки 127–127

```
127 Возвращает IsAType(T::StaticType())?static_cast<T*>(this):nullptr
```

<a id="sym-1415814"></a>

## FManagedArrayCollection::Cast

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 130 · function

```
const T * FManagedArrayCollection::Cast() const
```

AST · строки 130–130

```
130 Возвращает IsAType(T::StaticType())? static_cast<const T*>(this) : nullptr
```

<a id="sym-1415815"></a>

## FManagedArrayCollection::AddAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 139 · function

```
TManagedArray<T> & FManagedArrayCollection::AddAttribute(FName Name,FName Group,FConstructionParameters Parameters=FConstructionParameters ())
```

Границы Ctags · строки 139–146

```
141 Если (!HasAttribute(Name, Group))
143   Вызывает AddNewAttributeImpl<T>(Name, Group, Parameters)
145 Возвращает ModifyAttribute<T>(Name, Group)
```

<a id="sym-1415816"></a>

## FManagedArrayCollection::FindOrAddAttributeTyped

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 155 · function

```
TManagedArray<T> * FManagedArrayCollection::FindOrAddAttributeTyped(FName Name,FName Group,FConstructionParameters Parameters=FConstructionParameters ())
```

AST · строки 155–162

```
157 Если (!HasAttribute(Name, Group))
159   Вызывает AddNewAttributeImpl<T>(Name, Group, Parameters)
161 Возвращает ModifyAttributeTyped<T>(Name, Group)
```

<a id="sym-1415817"></a>

## FManagedArrayCollection::NewCopy

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 170 · function

```
T * FManagedArrayCollection::NewCopy() const
```

AST · строки 170–179

```
172 Объявляет — T* Collection = new T();
173 Перебор — for (const FName& GroupName : Collection->GroupNames())
175   Вызывает Collection->EmptyGroup(GroupName)
177 Вызывает CopyTo(Collection)
178 Возвращает Collection
```

<a id="sym-1415818"></a>

## FManagedArrayCollection::AddExternalAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 190 · function

```
void FManagedArrayCollection::AddExternalAttribute(FName Name,FName Group,TManagedArray<T> & ValueIn,FConstructionParameters Parameters=FConstructionParameters ())
```

AST · строки 190–212

```
192 Вызывает check(!HasAttribute(Name, Group))
194 Если (!HasGroup(Group))
196   Вызывает AddGroup(Group)
199 Объявляет — const int32 InitialSize = NumElements(Group);
200 Объявляет — FName GroupIndexDependency;
201 Если (ensure(Parameters.bAllowCircularDependency || !IsConnected(Parameters.GroupIndexDependency, Group)))
203   Записывает в GroupIndexDependency значение Parameters.GroupIndexDependency
205 Иначе
207   Записывает в GroupIndexDependency значение NAME_None
210 Объявляет — FValueType NewAttribute = FValueType::MakeExternal<T>(&ValueIn, NumElements(Group), GroupIndexDependency, Parameters.Saved);
211 Вызывает Map.Add({ Name, Group }, MoveTemp(NewAttribute))
```

<a id="sym-1415819"></a>

## FManagedArrayCollection::AddGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 218 · prototype

```
void FManagedArrayCollection::AddGroup(FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400468)

Комментарий исходника

```
Create a group on the collection. Adding attribute will also create unknown groups.
@param Group - The group name
```

<a id="sym-1415820"></a>

## FManagedArrayCollection::NumAttributes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 223 · prototype

```
int32 FManagedArrayCollection::NumAttributes(FName Group) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400469)

Комментарий исходника

```
Returns the number of attributes in a group.
```

<a id="sym-1415821"></a>

## FManagedArrayCollection::AttributeNames

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 229 · prototype

```
TArray<FName> FManagedArrayCollection::AttributeNames(FName Group) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400479)

Комментарий исходника

```
List all the attributes in a group names.
@return list of group names
```

<a id="sym-1415822"></a>

## FManagedArrayCollection::AddElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 237 · prototype

```
int32 FManagedArrayCollection::AddElements(int32 NumberElements,FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400481)

Комментарий исходника

```
Add elements to a group
@param NumberElements - The number of array entries to add
@param Group - The group to append entries to.
@return starting index of the new ManagedArray<T> entries.
```

<a id="sym-1415823"></a>

## FManagedArrayCollection::InsertElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 246 · prototype

```
int32 FManagedArrayCollection::InsertElements(int32 NumberElements,int32 Position,FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400482)

Комментарий исходника

```
Insert elements to a group
@param NumberElements - The number of array entries to add
@param Position - The position in the managed array where to insert entries.
@param Group - The group to append entries to.
@return starting index of the new ManagedArray<T> entries (same as Position).
```

<a id="sym-1415824"></a>

## FManagedArrayCollection::Append

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 252 · prototype

```
void FManagedArrayCollection::Append(const FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400484)

Комментарий исходника

```
Append Collection and reindex dependencies on this collection. 
@param InCollection : Collection to add.
```

<a id="sym-1415825"></a>

## FManagedArrayCollection::FindAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 261 · function

```
TManagedArray<T> * FManagedArrayCollection::FindAttribute(FName Name,FName Group)
```

AST · строки 261–269

```
263 Объявляет — const FKeyType Key = FManagedArrayCollection::MakeMapKey(Name, Group);
264 Если (FValueType* FoundValue = Map.Find(Key))
266   Возвращает FoundValue->ModifyTypedPtr<T>()
268 Возвращает nullptr
```

<a id="sym-1415826"></a>

## FManagedArrayCollection::FindAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 272 · function

```
const TManagedArray<T> * FManagedArrayCollection::FindAttribute(FName Name,FName Group) const
```

AST · строки 272–279

```
274 Если (const FValueType* FoundValue = Map.Find({ Name, Group }))
276   Возвращает FoundValue->GetTypedPtr<T>()
278 Возвращает nullptr
```

<a id="sym-1415827"></a>

## FManagedArrayCollection::FindAttributeTyped

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 288 · function

```
TManagedArray<T> * FManagedArrayCollection::FindAttributeTyped(FName Name,FName Group)
```

AST · строки 288–298

```
290 Если (FValueType* FoundValue = Map.Find({ Name, Group }))
292   Если (FoundValue->IsSameType<T>())
294     Возвращает FoundValue->ModifyTypedPtr<T>()
297 Возвращает nullptr
```

<a id="sym-1415828"></a>

## FManagedArrayCollection::FindAttributeTyped

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 301 · function

```
const TManagedArray<T> * FManagedArrayCollection::FindAttributeTyped(FName Name,FName Group) const
```

AST · строки 301–311

```
303 Если (const FValueType* FoundValue = Map.Find({ Name, Group }))
305   Если (FoundValue->IsSameType<T>())
307     Возвращает FoundValue->GetTypedPtr<T>()
310 Возвращает nullptr
```

<a id="sym-1415829"></a>

## FManagedArrayCollection::ModifyAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 321 · function

```
TManagedArray<T> & FManagedArrayCollection::ModifyAttribute(FName Name,FName Group)
```

Границы Ctags с фрагментами · строки 321–325

```
323 Объявляет — check(HasAttribute(Name, Group))
324 Возвращает Map[{Name, Group}].ModifyTyped<T>()
```

<a id="sym-1415830"></a>

## FManagedArrayCollection::ModifyAttributeTyped

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 335 · function

```
TManagedArray<T> * FManagedArrayCollection::ModifyAttributeTyped(FName Name,FName Group)
```

AST · строки 335–345

```
337 Если (FValueType* FoundValue = Map.Find({ Name, Group }))
339   Если (FoundValue->IsSameType<T>())
341     Возвращает FoundValue->ModifyTypedPtr<T>()
344 Возвращает nullptr
```

<a id="sym-1415831"></a>

## FManagedArrayCollection::GetAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 354 · function

```
const TManagedArray<T> & FManagedArrayCollection::GetAttribute(FName Name,FName Group) const
```

Границы Ctags · строки 354–358

```
356 Вызывает check(HasAttribute(Name, Group))
357 Возвращает Map[{Name, Group}].GetTyped<T>()
```

<a id="sym-1415832"></a>

## FManagedArrayCollection::Reset

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 363 · function

```
void FManagedArrayCollection::Reset()
```

AST · строки 363–363

```
363 Вызывает Map.Reset()
363 Вызывает GroupInfo.Reset()
363 Вызывает MakeDirty()
```

<a id="sym-1415833"></a>

## FManagedArrayCollection::RemoveElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 369 · prototype

```
void FManagedArrayCollection::RemoveElements(const FName & Group,const TArray<int32> & SortedDeletionList,FProcessingParameters Params=FProcessingParameters ())
```

[Разбор связанной реализации](symbols-1401.md#sym-1400470)

Комментарий исходника

```
Remove the element at index and reindex the dependent arrays
```

<a id="sym-1415834"></a>

## FManagedArrayCollection::MergeElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 375 · prototype

```
void FManagedArrayCollection::MergeElements(const FName & Group,const TArray<int32> & SortedMergeList,const TArray<int32> & MergeRemapIndex,FProcessingParameters Params=FProcessingParameters ())
```

[Разбор связанной реализации](symbols-1401.md#sym-1400471)

Комментарий исходника

```
Merge the element indexed SortedMergeList[Idx] to the element indexed MergeRemapIndex[Idx]
first redirect references of SortedMergeList[Idx] then delete
```

<a id="sym-1415835"></a>

## FManagedArrayCollection::RemoveElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 383 · prototype

```
void FManagedArrayCollection::RemoveElements(const FName & Group,int32 NumberElements,int32 Position)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400472)

Комментарий исходника

```
Remove the elements at Position and reindex the dependent arrays 
@param Group - The group that manages the attributes
@param NumberElements - The number of array entries to remove
@param Position - The position from which to remove entries
```

<a id="sym-1415836"></a>

## FManagedArrayCollection::RemoveAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 391 · prototype

```
void FManagedArrayCollection::RemoveAttribute(FName Name,FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400485)

Комментарий исходника

```
Remove the attribute from the collection, and clear the memory.
@param Name - The name of the attribute
@param Group - The group that manages the attribute
```

<a id="sym-1415837"></a>

## FManagedArrayCollection::RemoveGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 398 · prototype

```
void FManagedArrayCollection::RemoveGroup(FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400486)

Комментарий исходника

```
Remove the group from the collection.
@param Group - The group that manages the attribute
```

<a id="sym-1415838"></a>

## FManagedArrayCollection::GroupNames

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 403 · prototype

```
TArray<FName> FManagedArrayCollection::GroupNames() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400473)

Комментарий исходника

```
List all the group names.
```

<a id="sym-1415839"></a>

## FManagedArrayCollection::IsEmpty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 408 · function

```
bool FManagedArrayCollection::IsEmpty() const
```

AST · строки 408–411

```
410 Возвращает GroupInfo.IsEmpty() && Map.IsEmpty()
```

<a id="sym-1415840"></a>

## FManagedArrayCollection::HasAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 418 · prototype

```
bool FManagedArrayCollection::HasAttribute(FName Name,FName Group) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400474)

Комментарий исходника

```
Check for the existence of a attribute
@param Name - The name of the attribute
@param Group - The group that manages the attribute
```

<a id="sym-1415841"></a>

## FManagedArrayCollection::HasAttributes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 424 · prototype

```
bool FManagedArrayCollection::HasAttributes(const TArray<FManagedType> & Types) const
```

Комментарий исходника

```
Check for the existence of a attribute
@param TArray<ManagedType> - Attributes to search for
```

<a id="sym-1415842"></a>

## FManagedArrayCollection::HasGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 430 · function

```
bool FManagedArrayCollection::HasGroup(FName Group) const
```

Возвращает результат GroupInfo.Contains с аргументами Group. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–430

```
430 Возвращает GroupInfo.Contains(Group)
```

<a id="sym-1415843"></a>

## FManagedArrayCollection::GetAttributeType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 437 · prototype

```
EArrayType FManagedArrayCollection::GetAttributeType(FName Name,FName Group) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400476)

Комментарий исходника

```
Return attribute type
@param Name - The name of the attribute
@param Group - The group that manages the attribute
```

<a id="sym-1415844"></a>

## FManagedArrayCollection::IsAttributeDirty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 444 · prototype

```
bool FManagedArrayCollection::IsAttributeDirty(FName Name,FName Group) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400477)

Комментарий исходника

```
Check if an attribute is dirty
@param Name - The name of the attribute
@param Group - The group that manages the attribute
```

<a id="sym-1415845"></a>

## FManagedArrayCollection::IsAttributePersistent

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 452 · prototype

```
bool FManagedArrayCollection::IsAttributePersistent(FName Name,FName Group) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400478)

Комментарий исходника

```
Check if an attribute is persistent - ie its data will be serialized
If the attribute does not exists this will return false
@param Name - The name of the attribute
@param Group - The group that manages the attribute
```

<a id="sym-1415846"></a>

## FManagedArrayCollection::SetDependency

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 457 · prototype

```
void FManagedArrayCollection::SetDependency(FName Name,FName Group,FName DependencyGroup,bool bAllowCircularDependency=false)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400491)

<a id="sym-1415847"></a>

## FManagedArrayCollection::GetDependency

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 464 · prototype

```
FName FManagedArrayCollection::GetDependency(FName Name,FName Group) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400492)

Комментарий исходника

```
Return the group index dependency for the specified attribute.
@param Name - The name of the attribute
@param Group - The group that manages the attribute
```

<a id="sym-1415848"></a>

## FManagedArrayCollection::RemoveDependencyFor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 469 · prototype

```
void FManagedArrayCollection::RemoveDependencyFor(FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400493)

<a id="sym-1415849"></a>

## FManagedArrayCollection::CopyAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 476 · prototype

```
void FManagedArrayCollection::CopyAttribute(const FManagedArrayCollection & InCollection,FName Name,FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400499)

Комментарий исходника

```
Copy an attribute. Will perform an implicit group sync. Attribute must exist in both InCollection and this collection
@param Name - The name of the attribute
@param Group - The group that manages the attribute
```

<a id="sym-1415850"></a>

## FManagedArrayCollection::CopyAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 484 · prototype

```
void FManagedArrayCollection::CopyAttribute(const FManagedArrayCollection & InCollection,FName SrcName,FName DestName,FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400500)

Комментарий исходника

```
Copy an attribute. Will perform an implicit group sync.
@param SrcName - The name of the attribute being copied from
@param DestName - The name of the attribute being copied to
@param Group - The group that manages the attribute
```

<a id="sym-1415851"></a>

## FManagedArrayCollection::CopyAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 493 · prototype

```
void FManagedArrayCollection::CopyAttribute(const FManagedArrayCollection & InCollection,FName SrcName,FName DestName,FName SrcGroup,FName DstGroup)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400501)

Комментарий исходника

```
Copy an attribute from one group to another group. Will perform an implicit group sync.
@param SrcName - The name of the attribute being copied from
@param DestName - The name of the attribute being copied to
@param SrcGroup - The group that manages the attribute being copied from 
@param DstGroup - The group that manages the attribute being copied to
```

<a id="sym-1415852"></a>

## FManagedArrayCollection::CopyMatchingAttributesFrom

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 500 · prototype

```
void FManagedArrayCollection::CopyMatchingAttributesFrom(const FManagedArrayCollection & InCollection,const TMap<FName,TSet<FName>> * SkipList=nullptr)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400498)

Комментарий исходника

```
Copy attributes that match the input collection. This is a utility to easily sync collections
@param InCollection - All groups from this collection found in the input will be sized accordingly
@param SkipList - Group/Attrs to skip. Keys are group names, values are attributes in those groups.
```

<a id="sym-1415853"></a>

## FManagedArrayCollection::CopyMatchingAttributesFrom

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 511 · prototype

```
void FManagedArrayCollection::CopyMatchingAttributesFrom(const FManagedArrayCollection & FromCollection,const TArrayView<const FAttributeAndGroupId> SkipList)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400497)

Комментарий исходника

```
Copy attributes that match the input collection. This is a utility to easily sync collections
This version is recommend to be used as it is more performant overall
- it only resize the necessary groups
- it takes a array view for the skip list
- it has a more contained logic that reduces the number of lookups for attributes in the maps
@param InCollection - All groups from this collection found in the input will be sized accordingly
@param SkipList - Group/Attrs to skip. Keys are group names, values are attributes in those groups.
```

<a id="sym-1415854"></a>

## FManagedArrayCollection::NumElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 517 · prototype

```
int32 FManagedArrayCollection::NumElements(FName Group) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400480)

Комментарий исходника

```
Number of elements in a group
@return the group size, and Zero(0) if group does not exist.
```

<a id="sym-1415855"></a>

## FManagedArrayCollection::Resize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 524 · prototype

```
void FManagedArrayCollection::Resize(int32 Size,FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400487)

Комментарий исходника

```
Resize a group
@param Size - The size of the group
@param Group - The group to resize
```

<a id="sym-1415856"></a>

## FManagedArrayCollection::Reserve

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 531 · prototype

```
void FManagedArrayCollection::Reserve(int32 Size,FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400488)

Комментарий исходника

```
Reserve a group
@param Size - The size of the group
@param Group - The group to reserve
```

<a id="sym-1415857"></a>

## FManagedArrayCollection::EmptyGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 537 · prototype

```
void FManagedArrayCollection::EmptyGroup(FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400489)

Комментарий исходника

```
Empty the group 
 @param Group - The group to empty
```

<a id="sym-1415858"></a>

## FManagedArrayCollection::ReorderElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 542 · prototype

```
void FManagedArrayCollection::ReorderElements(FName Group,const TArray<int32> & NewOrder)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400490)

Комментарий исходника

```
Reorders elements in a group. NewOrder must be the same length as the group.
```

<a id="sym-1415859"></a>

## FManagedArrayCollection::MakeDirty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 556 · function

```
void FManagedArrayCollection::MakeDirty()
```

Выполняет присваивание bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 556–556

```
556 Записывает в bDirty значение true
```

<a id="sym-1415860"></a>

## FManagedArrayCollection::MakeClean

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 557 · function

```
void FManagedArrayCollection::MakeClean()
```

Выполняет присваивание bDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 557–557

```
557 Записывает в bDirty значение false
```

<a id="sym-1415861"></a>

## FManagedArrayCollection::IsDirty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 558 · function

```
bool FManagedArrayCollection::IsDirty() const
```

AST · строки 558–558

```
558 Возвращает bDirty
```

<a id="sym-1415862"></a>

## FManagedArrayCollection::Serialize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 563 · prototype

```
void FManagedArrayCollection::Serialize(Chaos::FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400511)

Комментарий исходника

```
Serialize
```

<a id="sym-1415863"></a>

## FManagedArrayCollection::Serialize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 565 · prototype

```
bool FManagedArrayCollection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400512)

<a id="sym-1415864"></a>

## FManagedArrayCollection::IsConnected

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 571 · prototype

```
bool FManagedArrayCollection::IsConnected(FName StartingNode,FName TargetNode)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400504)

Комментарий исходника

```
Cycle Checking. 
Search for TargetNode from the StartingNode.
```

<a id="sym-1415865"></a>

## FManagedArrayCollection::ToString

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 577 · prototype

```
FString FManagedArrayCollection::ToString() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400505)

Комментарий исходника

```
Dump the contents to a FString
```

<a id="sym-1415866"></a>

## FManagedArrayCollection::GetAllocatedSize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 582 · prototype

```
SIZE_T FManagedArrayCollection::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400506)

Комментарий исходника

```
Get allocated memory size
```

<a id="sym-1415867"></a>

## FManagedArrayCollection::GetElementSizeInfoForGroups

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 587 · prototype

```
void FManagedArrayCollection::GetElementSizeInfoForGroups(TArray<TPair<FName,SIZE_T>> & OutSizeInfo) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400507)

Комментарий исходника

```
Get information on the total storage required for each element in each group
```

<a id="sym-1415868"></a>

## FManagedArrayCollection::AddNewAttributeImpl

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 592 · function

```
void FManagedArrayCollection::AddNewAttributeImpl(FName Name,FName Group,const FConstructionParameters & Parameters)
```

AST · строки 592–616

```
594 Вызывает checkSlow(!HasAttribute(Name, Group))
595 Если (!HasGroup(Group))
597   Вызывает AddGroup(Group)
600 Объявляет — static const FName EmptyName = NAME_None;
602 Объявляет — const int32 InitialSize = NumElements(Group);
603 Объявляет — FName GroupIndexDependency;
604 Если (ensure(Parameters.bAllowCircularDependency || !IsConnected(Parameters.GroupIndexDependency, Group)))
606   Записывает в GroupIndexDependency значение Parameters.GroupIndexDependency
608 Иначе
610   Записывает в GroupIndexDependency значение EmptyName
613 Объявляет — TUniquePtr<TManagedArray<T>> ArrayPtr(new TManagedArray<T>());
614 Объявляет — FValueType NewAttribute = FValueType::MakeManaged(MoveTemp(ArrayPtr), InitialSize, GroupIndexDependency, Parameters.Saved);
615 Вызывает Map.Add({ Name, Group }, MoveTemp(NewAttribute))
```

<a id="sym-1415869"></a>

## FManagedArrayCollection::InsertElementsNoReorder

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 625 · prototype

```
TArray<int32> FManagedArrayCollection::InsertElementsNoReorder(int32 NumberElements,int32 Position,FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400483)

Комментарий исходника

```
Insert elements to a group without reordering elements
@param NumberElements - The number of array entries to add
@param Position - The position in the managed array where to insert entries.
@param Group - The group to append entries to.
@return new order after insertion.
```

<a id="sym-1415870"></a>

## FManagedArrayCollection::MakeMapKey

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 646 · function

```
FKeyType FManagedArrayCollection::MakeMapKey(FName Name,FName Group)
```

Возвращает результат FKeyType с аргументами Name, Group. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–649

```
648 Возвращает FKeyType(Name, Group)
```

<a id="sym-1415871"></a>

## FManagedArrayCollection::FValueType::FValueType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 669 · function

```
FManagedArrayCollection::FValueType::FValueType(TUniquePtr<TManagedArray<T>> && ArrayPtr,int32 InitialSize,FName InGroupIndexDependency,bool bInPersistent)
```

AST · строки 669–680

```
670 Инициализирует — : ArrayType(ManagedArrayType<T>()) , GroupIndexDependency(InGroupIndexDependency) , bPersistent(bInPersistent) , bExternalValue(false) , SharedManagedArray(ArrayPtr.Release()) , ManagedArray(SharedManagedArray.Get())
677 Вызывает MakeUniqueForWrite()
678 Вызывает ManagedArray->Reserve(InitialSize)
679 Вызывает ManagedArray->Resize(InitialSize)
```

<a id="sym-1415872"></a>

## FManagedArrayCollection::FValueType::FValueType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 687 · function

```
FManagedArrayCollection::FValueType::FValueType(TManagedArray<T> * ExternalArrayPtr,int32 InitialSize,FName InGroupIndexDependency,bool bInPersistent)
```

AST · строки 687–697

```
688 Инициализирует — : ArrayType(ManagedArrayType<T>()) , GroupIndexDependency(InGroupIndexDependency) , bPersistent(bInPersistent) , bExternalValue(true) , SharedManagedArray(nullptr) , ManagedArray(ExternalArrayPtr)
695 Вызывает ManagedArray->Reserve(InitialSize)
696 Вызывает ManagedArray->Resize(InitialSize)
```

<a id="sym-1415873"></a>

## FManagedArrayCollection::FValueType::MakeUniqueForWrite

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 699 · prototype

```
void FManagedArrayCollection::FValueType::MakeUniqueForWrite()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400520)

<a id="sym-1415874"></a>

## FManagedArrayCollection::FValueType::MakeManaged

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 707 · function

```
FValueType FManagedArrayCollection::FValueType::MakeManaged(TUniquePtr<TManagedArray<T>> && ArrayPtr,int32 InitialSize,FName InGroupIndexDependency,bool bInPersistent)
```

AST · строки 707–710

```
709 Возвращает FValueType(MoveTemp(ArrayPtr), InitialSize, InGroupIndexDependency, bInPersistent)
```

<a id="sym-1415875"></a>

## FManagedArrayCollection::FValueType::MakeExternal

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 713 · function

```
FValueType FManagedArrayCollection::FValueType::MakeExternal(TManagedArray<T> * ExternalArrayPtr,int32 InitialSize,FName InGroupIndexDependency,bool bInPersistent)
```

Возвращает результат FValueType с аргументами ExternalArrayPtr, InitialSize, InGroupIndexDependency, bInPersistent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–716

```
715 Возвращает FValueType(ExternalArrayPtr, InitialSize, InGroupIndexDependency, bInPersistent)
```

<a id="sym-1415876"></a>

## FManagedArrayCollection::FValueType::FValueType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 718 · prototype

```
FManagedArrayCollection::FValueType::FValueType()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400516)

<a id="sym-1415877"></a>

## FManagedArrayCollection::FValueType::FValueType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 719 · prototype

```
FManagedArrayCollection::FValueType::FValueType(const FValueType & Other)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400517)

<a id="sym-1415878"></a>

## FManagedArrayCollection::FValueType::FValueType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 720 · prototype

```
FManagedArrayCollection::FValueType::FValueType(FValueType && Other)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400518)

<a id="sym-1415879"></a>

## FManagedArrayCollection::FValueType::~FValueType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 722 · prototype

```
FManagedArrayCollection::FValueType::~FValueType()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400519)

<a id="sym-1415880"></a>

## FManagedArrayCollection::FValueType::GetArrayType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 724 · function

```
EArrayType FManagedArrayCollection::FValueType::GetArrayType() const
```

AST · строки 724–724

```
724 Возвращает ArrayType
```

<a id="sym-1415881"></a>

## FManagedArrayCollection::FValueType::GetGroupIndexDependency

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 725 · function

```
FName FManagedArrayCollection::FValueType::GetGroupIndexDependency() const
```

AST · строки 725–725

```
725 Возвращает GroupIndexDependency
```

<a id="sym-1415882"></a>

## FManagedArrayCollection::FValueType::IsPersistent

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 726 · function

```
bool FManagedArrayCollection::FValueType::IsPersistent() const
```

AST · строки 726–726

```
726 Возвращает bPersistent
```

<a id="sym-1415883"></a>

## FManagedArrayCollection::FValueType::IsExternal

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 727 · function

```
bool FManagedArrayCollection::FValueType::IsExternal() const
```

AST · строки 727–727

```
727 Возвращает bExternalValue
```

<a id="sym-1415884"></a>

## FManagedArrayCollection::FValueType::IsDirty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 728 · function

```
bool FManagedArrayCollection::FValueType::IsDirty() const
```

Возвращает результат ManagedArray->IsDirty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–728

```
728 Возвращает ManagedArray->IsDirty()
```

<a id="sym-1415885"></a>

## FManagedArrayCollection::FValueType::SetGroupIndexDependency

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 730 · function

```
void FManagedArrayCollection::FValueType::SetGroupIndexDependency(FName NewGroupDependency)
```

Выполняет присваивание GroupIndexDependency из NewGroupDependency. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 730–730

```
730 Записывает в GroupIndexDependency значение NewGroupDependency
```

<a id="sym-1415886"></a>

## FManagedArrayCollection::FValueType::IsSameType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 733 · function

```
bool FManagedArrayCollection::FValueType::IsSameType() const
```

AST · строки 733–733

```
733 Возвращает (ArrayType == ManagedArrayType<T>())
```

<a id="sym-1415887"></a>

## FManagedArrayCollection::FValueType::GetTypedPtr

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 736 · function

```
const TManagedArray<T> * FManagedArrayCollection::FValueType::GetTypedPtr() const
```

AST · строки 736–743

```
738 Вызывает check(IsSameType<T>())
740 Объявляет — const TManagedArray<T>* TypedManagedArray = static_cast<const TManagedArray<T>*>(ManagedArray);
741 Вызывает check(TypedManagedArray != nullptr)
742 Возвращает TypedManagedArray
```

<a id="sym-1415888"></a>

## FManagedArrayCollection::FValueType::GetTyped

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 746 · function

```
const TManagedArray<T> & FManagedArrayCollection::FValueType::GetTyped() const
```

Границы Ctags · строки 746–749

```
748 Возвращает *GetTypedPtr<T>()
```

<a id="sym-1415889"></a>

## FManagedArrayCollection::FValueType::Get

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 751 · function

```
const FManagedArrayBase & FManagedArrayCollection::FValueType::Get() const
```

Границы Ctags · строки 751–751

```
751 Возвращает *ManagedArray
```

<a id="sym-1415890"></a>

## FManagedArrayCollection::FValueType::ModifyTypedPtr

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 754 · function

```
TManagedArray<T> * FManagedArrayCollection::FValueType::ModifyTypedPtr()
```

AST · строки 754–764

```
756 Вызывает check(IsSameType<T>())
757 Вызывает MakeUniqueForWrite()
759 Объявляет — TManagedArray<T>* TypedManagedArray = static_cast<TManagedArray<T>*>(ManagedArray);
760 Вызывает check(TypedManagedArray != nullptr)
762 Вызывает TypedManagedArray->MarkDirty()
763 Возвращает TypedManagedArray
```

<a id="sym-1415891"></a>

## FManagedArrayCollection::FValueType::ModifyTyped

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 767 · function

```
TManagedArray<T> & FManagedArrayCollection::FValueType::ModifyTyped()
```

Границы Ctags · строки 767–770

```
769 Возвращает *ModifyTypedPtr<T>()
```

<a id="sym-1415892"></a>

## FManagedArrayCollection::FValueType::Modify

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 772 · prototype

```
FManagedArrayBase & FManagedArrayCollection::FValueType::Modify()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400521)

<a id="sym-1415893"></a>

## FManagedArrayCollection::FValueType::Reserve

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 774 · prototype

```
void FManagedArrayCollection::FValueType::Reserve(int32 ReservedSize)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400522)

<a id="sym-1415894"></a>

## FManagedArrayCollection::FValueType::Resize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 775 · prototype

```
void FManagedArrayCollection::FValueType::Resize(int32 NewSize)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400523)

<a id="sym-1415895"></a>

## FManagedArrayCollection::FValueType::InitFrom

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 776 · prototype

```
void FManagedArrayCollection::FValueType::InitFrom(const FValueType & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1415896"></a>

## FManagedArrayCollection::FValueType::Exchange

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 777 · prototype

```
void FManagedArrayCollection::FValueType::Exchange(FValueType & Other)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400525)

<a id="sym-1415897"></a>

## FManagedArrayCollection::FValueType::Convert

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 778 · prototype

```
void FManagedArrayCollection::FValueType::Convert(FValueType & Other)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400526)

<a id="sym-1415898"></a>

## FManagedArrayCollection::FValueType::CopyFrom

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 779 · prototype

```
void FManagedArrayCollection::FValueType::CopyFrom(const FValueType & Other)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400527)

<a id="sym-1415899"></a>

## FManagedArrayCollection::FValueType::Empty

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 780 · prototype

```
void FManagedArrayCollection::FValueType::Empty()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400528)

<a id="sym-1415900"></a>

## FManagedArrayCollection::FValueType::RemoveGroupIndexDependency

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 781 · prototype

```
void FManagedArrayCollection::FValueType::RemoveGroupIndexDependency(FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400529)

<a id="sym-1415901"></a>

## FManagedArrayCollection::FValueType::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 783 · prototype

```
FValueType & FManagedArrayCollection::FValueType::operator =(const FValueType & Other)
```

Явное объявление · строки 783–783

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1415902"></a>

## FManagedArrayCollection::FValueType::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 784 · prototype

```
FValueType & FManagedArrayCollection::FValueType::operator =(FValueType && Other)
```

Явное объявление · строки 784–784

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1415903"></a>

## FManagedArrayCollection::FValueType::Serialize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 786 · prototype

```
void FManagedArrayCollection::FValueType::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400515)

<a id="sym-1415904"></a>

## FManagedArrayCollection::SetDefaults

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 796 · prototype

```
void FManagedArrayCollection::SetDefaults(FName Group,uint32 StartSize,uint32 NumElements)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400494)

<a id="sym-1415905"></a>

## FManagedArrayCollection::MatchOptionalDefaultAttributes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 802 · function

```
void FManagedArrayCollection::MatchOptionalDefaultAttributes(const FManagedArrayCollection & InCollection)
```

AST · строки 802–803

```
803 Пустое тело функции.
```

<a id="sym-1415906"></a>

## FManagedArrayCollection::SyncGroupSizeFrom

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 810 · prototype

```
void FManagedArrayCollection::SyncGroupSizeFrom(const FManagedArrayCollection & InCollection,FName Group)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400495)

Комментарий исходника

```
Size and order a group so that it matches the group found in the input collection.
@param InCollection - The collection we are ordering our group against. 
@param Group - The group that manages the attribute
```

<a id="sym-1415907"></a>

## FManagedArrayCollection::SyncGroupSizeFrom

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 818 · prototype

```
void FManagedArrayCollection::SyncGroupSizeFrom(const FManagedArrayCollection & InCollection,FName SrcGroup,FName DstGroup)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400496)

Комментарий исходника

```
Size and order a dstgroup so that it matches the srcgroup found in the input collection.
@param InCollection - The collection we are ordering our group against. 
@param SrcGroup - The group that manages the attribute in the input collection
@param DstGroup - The group that manages the attribute in the output collection
```

<a id="sym-1415908"></a>

## FManagedArrayInterface::FManagedArrayInterface

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 853 · function

```
FManagedArrayInterface::FManagedArrayInterface()
```

AST · строки 853–853

```
853 Инициализирует — : ManagedCollection(nullptr)
853 Пустое тело функции.
```

<a id="sym-1415909"></a>

## FManagedArrayInterface::FManagedArrayInterface

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 854 · function

```
FManagedArrayInterface::FManagedArrayInterface(FManagedArrayCollection * InManagedArray)
```

AST · строки 854–855

```
855 Инициализирует — : ManagedCollection(InManagedArray)
855 Пустое тело функции.
```

<a id="sym-1415910"></a>

## FManagedArrayInterface::InitializeInterface

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 857 · prototype

```
void FManagedArrayInterface::InitializeInterface()
```

Явное объявление · строки 857–857

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1415911"></a>

## FManagedArrayInterface::CleanInterfaceForCook

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 858 · prototype

```
void FManagedArrayInterface::CleanInterfaceForCook()
```

Явное объявление · строки 858–858

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1415912"></a>

## FManagedArrayInterface::RemoveInterfaceAttributes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayCollection.h, строка 859 · prototype

```
void FManagedArrayInterface::RemoveInterfaceAttributes()
```

Явное объявление · строки 859–859

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1415913"></a>

## operator <<

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayTypes.h, строка 24 · function

```
FArchive & operator <<(FArchive & Ar,TArray<FVector3f> * & ValueIn)
```

Границы Ctags · строки 24–28

```
26 Вызывает check(false)
27 Возвращает Ar
```

<a id="sym-1415914"></a>

## operator <<

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayTypes.h, строка 30 · function

```
FArchive & operator <<(FArchive & Ar,TUniquePtr<TArray<FVector3f>> & ValueIn)
```

Границы Ctags · строки 30–44

```
32 Объявляет — bool bExists = ValueIn.Get() != nullptr;
33 Операция — Ar << bExists
34 Если (bExists)
36   Если (Ar.IsLoading())
38     Записывает в ValueIn значение MakeUnique<TArray<FVector3f>>()
40   Операция — Ar << *ValueIn
43 Возвращает Ar
```

<a id="sym-1415915"></a>

## operator <<

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayTypes.h, строка 46 · function

```
FArchive & operator <<(FArchive & Ar,Chaos::FImplicitObject * & ValueIn)
```

Границы Ctags · строки 46–50

```
48 Вызывает check(false)
49 Возвращает Ar
```

<a id="sym-1415916"></a>

## operator <<

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayTypes.h, строка 53 · function

```
FArchive & operator <<(FArchive & Ar,Chaos::TPBDRigidParticleHandleImp<T,d,bPersistent> * & Particle)
```

Границы Ctags · строки 53–57

```
55 Вызывает verifyf(false, TEXT("TPBDRigidParticleHandleImp* should never be serialized!  Use unique ptr."))
56 Возвращает Ar
```

<a id="sym-1415917"></a>

## ManagedArrayType

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayTypes.h, строка 78 · prototype

```
EManagedArrayType ManagedArrayType()
```

Комментарий исходника

```
---------------------------------------------------------
ManagedArrayType<T>
Templated function to return a EManagedArrayType.
```

<a id="sym-1415918"></a>

## NewManagedTypedArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/ManagedArrayTypes.h, строка 89 · function

```
FManagedArrayBase * NewManagedTypedArray(EManagedArrayType ArrayType)
```

AST · строки 89–100

```
91 Выбор ветви — switch (ArrayType)
93   Операция — #define MANAGED_ARRAY_TYPE(a,A) case EManagedArrayType::F##A##Type:\ return new TManagedArray<a>();
95   Операция — #include "ManagedArrayTypeValues.inl"
96   Операция — #undef MANAGED_ARRAY_TYPE
98 Вызывает check(false)
99 Возвращает nullptr
```

<a id="sym-1415919"></a>

## FSolverCollisionData::FSolverCollisionData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 18 · function

```
FSolverCollisionData::FSolverCollisionData()
```

AST · строки 18–32

```
19 Инициализирует — : Location(FVector(0.f)) , AccumulatedImpulse(FVector(0.f)) , Normal(FVector(0.f)) , Velocity1(FVector(0.f)) , Velocity2(FVector(0.f)) , AngularVelocity1(FVector(0.f)) , AngularVelocity2(FVector(0.f)) , Mass1(0.f) , Mass2(0.f) , ParticleIndex(INDEX_NONE) , LevelsetIndex(INDEX_NONE) , ParticleIndexMesh(INDEX_NONE) , LevelsetIndexMesh(INDEX_NONE)
32 Пустое тело функции.
```

<a id="sym-1415920"></a>

## FSolverCollisionData::FSolverCollisionData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 34 · function

```
FSolverCollisionData::FSolverCollisionData(FVector InLocation,FVector InAccumulatedImpulse,FVector InNormal,FVector InVelocity1,FVector InVelocity2,FVector InAngularVelocity1,FVector InAngularVelocity2,float InMass1,float InMass2,int32 InParticleIndex,int32 InLevelsetIndex,int32 InParticleIndexMesh,int32 InLevelsetIndexMesh)
```

AST · строки 34–60

```
47 Инициализирует — : Location(InLocation) , AccumulatedImpulse(InAccumulatedImpulse) , Normal(InNormal) , Velocity1(InVelocity1) , Velocity2(InVelocity2) , AngularVelocity1(InAngularVelocity1) , AngularVelocity2(InAngularVelocity2) , Mass1(InMass1) , Mass2(InMass2) , ParticleIndex(InParticleIndex) , LevelsetIndex(InLevelsetIndex) , ParticleIndexMesh(InParticleIndexMesh) , LevelsetIndexMesh(InLevelsetIndexMesh)
60 Пустое тело функции.
```

<a id="sym-1415921"></a>

## FSolverBreakingData::FSolverBreakingData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 107 · function

```
FSolverBreakingData::FSolverBreakingData()
```

AST · строки 107–114

```
108 Инициализирует — : Location(FVector(0.f)) , Velocity(FVector(0.f)) , AngularVelocity(FVector(0.f)) , Mass(0.f) , ParticleIndex(INDEX_NONE) , ParticleIndexMesh(INDEX_NONE)
114 Пустое тело функции.
```

<a id="sym-1415922"></a>

## FSolverTrailingData::FSolverTrailingData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 140 · function

```
FSolverTrailingData::FSolverTrailingData()
```

AST · строки 140–147

```
141 Инициализирует — : Location(FVector(0.f)) , Velocity(FVector(0.f)) , AngularVelocity(FVector(0.f)) , Mass(0.f) , ParticleIndex(INDEX_NONE) , ParticleIndexMesh(INDEX_NONE)
147 Пустое тело функции.
```

<a id="sym-1415923"></a>

## FSolverTrailingData::FSolverTrailingData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 149 · function

```
FSolverTrailingData::FSolverTrailingData(FVector InLocation,FVector InVelocity,FVector InAngularVelocity,float InMass,int32 InParticleIndex,int32 InParticleIndexMesh)
```

AST · строки 149–161

```
155 Инициализирует — : Location(InLocation) , Velocity(InVelocity) , AngularVelocity(InAngularVelocity) , Mass(InMass) , ParticleIndex(InParticleIndex) , ParticleIndexMesh(InParticleIndexMesh)
161 Пустое тело функции.
```

<a id="sym-1415924"></a>

## GetTypeHash

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 181 · function

```
uint32 GetTypeHash(const FSolverTrailingData & Other)
```

AST · строки 181–184

```
183 Возвращает ::GetTypeHash(Other.ParticleIndex)
```

<a id="sym-1415925"></a>

## operator ==

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 186 · function

```
bool operator ==(const FSolverTrailingData & A,const FSolverTrailingData & B)
```

Результат определяет оператор == для левого операнда A.ParticleIndex и правого операнда B.ParticleIndex.

AST · строки 186–189

```
188 Возвращает A.ParticleIndex == B.ParticleIndex
```

<a id="sym-1415926"></a>

## FRecordedFrame::Reset

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 252 · function

```
void FRecordedFrame::Reset(int32 InNum=0)
```

AST · строки 252–268

```
254 Вызывает Transforms.Reset(InNum)
255 Вызывает DisabledFlags.Reset(InNum)
257 Если (InNum > 0)
259   Вызывает Transforms.AddDefaulted(InNum)
260   Вызывает DisabledFlags.AddDefaulted(InNum)
263 Записывает в Timestamp значение -MAX_flt
265 Вызывает Collisions.Reset()
266 Вызывает Breakings.Reset()
267 Вызывает Trailings.Reset()
```

<a id="sym-1415927"></a>

## FRecordedTransformTrack::GetDt

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 279 · function

```
float FRecordedTransformTrack::GetDt() const
```

AST · строки 279–282

```
281 Возвращает Records.Num() > 1 ? Records[1].Timestamp - Records[0].Timestamp : 0
```

<a id="sym-1415928"></a>

## FRecordedTransformTrack::IsTimeValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 287 · function

```
bool FRecordedTransformTrack::IsTimeValid(float InTime) const
```

AST · строки 287–298

```
289 Если (Records.Num() > 1)
291   Объявляет — const FRecordedFrame& First = Records[0];
292   Объявляет — const FRecordedFrame& Last = Records.Last();
294   Возвращает First.Timestamp <= InTime && InTime <= Last.Timestamp
297 Возвращает false
```

<a id="sym-1415929"></a>

## FRecordedTransformTrack::FindLastKeyBefore

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 304 · function

```
int32 FRecordedTransformTrack::FindLastKeyBefore(float InTime) const
```

AST · строки 304–338

```
306 Объявляет — const int32 NumKeys = Records.Num();
307 Если (NumKeys > 0)
309   Объявляет — float FirstKeyTime = Records[0].Timestamp;
310   Объявляет — float LastKeyTime = Records[NumKeys - 1].Timestamp;
312   Если (LastKeyTime <= InTime)
315     Возвращает NumKeys - 1
318   Если (FirstKeyTime >= InTime)
321     Возвращает 0
326   Цикл — for(int32 KeyIndex = 1; KeyIndex < NumKeys; ++KeyIndex)
328     Объявляет — const float CurrTime = Records[KeyIndex].Timestamp;
329     Если (CurrTime > InTime)
332       Возвращает KeyIndex - 1
337 Возвращает INDEX_NONE
```

<a id="sym-1415930"></a>

## FRecordedTransformTrack::FindRecordedFrame

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 343 · function

```
const FRecordedFrame * FRecordedTransformTrack::FindRecordedFrame(float InTime,float InTolerance=UE_SMALL_NUMBER) const
```

AST · строки 343–354

```
345 Перебор — for(const FRecordedFrame& Frame : Records)
347   Если (FMath::IsNearlyEqual(Frame.Timestamp, InTime, InTolerance))
349     Возвращает &Frame
353 Возвращает nullptr
```

<a id="sym-1415931"></a>

## FRecordedTransformTrack::FindRecordedFrame

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 359 · function

```
FRecordedFrame * FRecordedTransformTrack::FindRecordedFrame(float InTime,float InTolerance=UE_SMALL_NUMBER)
```

AST · строки 359–370

```
361 Перебор — for(FRecordedFrame& Frame : Records)
363   Если (FMath::IsNearlyEqual(Frame.Timestamp, InTime, InTolerance))
365     Возвращает &Frame
369 Возвращает nullptr
```

<a id="sym-1415932"></a>

## FRecordedTransformTrack::FindRecordedFrameIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 375 · function

```
int32 FRecordedTransformTrack::FindRecordedFrameIndex(float InTime,float InTolerance=UE_SMALL_NUMBER) const
```

AST · строки 375–388

```
377 Объявляет — const int32 NumFrames = Records.Num();
378 Цикл — for(int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
380   Объявляет — const FRecordedFrame& Frame = Records[FrameIndex];
381   Если (FMath::IsNearlyEqual(Frame.Timestamp, InTime, InTolerance))
383     Возвращает FrameIndex
387 Возвращает INDEX_NONE
```

<a id="sym-1415933"></a>

## FRecordedTransformTrack::GetFramesForTime

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 395 · function

```
void FRecordedTransformTrack::GetFramesForTime(float InTime,const FRecordedFrame * & OutFirst,const FRecordedFrame * & OutSecond) const
```

AST · строки 395–421

```
398 Если (const FRecordedFrame* ExactFrame = FindRecordedFrame(InTime))
400   Записывает в OutFirst значение ExactFrame
401   Записывает в OutSecond значение nullptr
403   Завершает вызов без значения
406 Объявляет — const int32 KeyBeforeIndex = FindLastKeyBefore(InTime);
407 Объявляет — const int32 KeyAfterIndex = KeyBeforeIndex + 1;
410 Если (KeyBeforeIndex == Records.Num() - 1)
412   Записывает в OutFirst значение &Records.Last()
413   Записывает в OutSecond значение nullptr
415   Завершает вызов без значения
419 Записывает в OutFirst значение &Records[KeyBeforeIndex]
420 Записывает в OutSecond значение &Records[KeyAfterIndex]
```

<a id="sym-1415934"></a>

## FRecordedTransformTrack::GetTransformAtTime

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 426 · function

```
FTransform FRecordedTransformTrack::GetTransformAtTime(int32 InIndex,float InTime) const
```

AST · строки 426–454

```
429 Если (const FRecordedFrame* ExactFrame = FindRecordedFrame(InTime))
431   Возвращает ExactFrame->Transforms[InIndex]
435 Объявляет — const int32 KeyBeforeIndex = FindLastKeyBefore(InTime);
436 Объявляет — const int32 KeyAfterIndex = KeyBeforeIndex + 1;
438 Если (KeyBeforeIndex == Records.Num() - 1)
440   Возвращает Records.Last().Transforms[InIndex]
443 Объявляет — const FRecordedFrame& BeforeFrame = Records[KeyBeforeIndex];
444 Объявляет — const FRecordedFrame& AfterFrame = Records[KeyAfterIndex];
446 Объявляет — const float BeforeTime = BeforeFrame.Timestamp;
447 Объявляет — const float AfterTime = AfterFrame.Timestamp;
448 Объявляет — const float Alpha = (InTime - BeforeTime) / (AfterTime - BeforeTime);
450 Объявляет — FTransform Result;
451 Вызывает Result.Blend(BeforeFrame.Transforms[InIndex], AfterFrame.Transforms[InIndex], Alpha)
453 Возвращает Result
```

<a id="sym-1415935"></a>

## FRecordedTransformTrack::GetDisabledAtTime

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 459 · function

```
bool FRecordedTransformTrack::GetDisabledAtTime(int32 InIndex,float InTime) const
```

AST · строки 459–469

```
462 Если (const FRecordedFrame* ExactFrame = FindRecordedFrame(InTime))
464   Возвращает ExactFrame->DisabledFlags[InIndex]
467 Объявляет — const int32 KeyBeforeIndex = FindLastKeyBefore(InTime);
468 Возвращает Records[KeyBeforeIndex].DisabledFlags[InIndex]
```

<a id="sym-1415936"></a>

## FRecordedTransformTrack::GetWasActiveInWindow

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 474 · function

```
bool FRecordedTransformTrack::GetWasActiveInWindow(int32 InIndex,float InBeginTime,float InEndTime) const
```

AST · строки 474–504

```
476 Если (InBeginTime == InEndTime)
478   Возвращает !GetDisabledAtTime(InIndex, InBeginTime)
481 Если (InBeginTime > InEndTime)
483   Вызывает Swap(InBeginTime, InEndTime)
486 Объявляет — const int32 KeyBeforeBeginIndex = FindLastKeyBefore(InBeginTime);
487 Объявляет — const int32 KeyBeforeEndIndex = FindLastKeyBefore(InEndTime);
488 Объявляет — const int32 Offset = KeyBeforeEndIndex - KeyBeforeBeginIndex;
490 Если (Offset < 2)
492   Возвращает !Records[KeyBeforeBeginIndex].DisabledFlags[InIndex]
495 Цикл — for(int32 WindowKeyIndex = 0; WindowKeyIndex < Offset; ++WindowKeyIndex)
497   Если (!Records[KeyBeforeBeginIndex + WindowKeyIndex].DisabledFlags[InIndex])
499     Возвращает true
503 Возвращает false
```

<a id="sym-1415937"></a>

## FRecordedTransformTrack::GetLinearVelocityAtTime

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 509 · function

```
FVector FRecordedTransformTrack::GetLinearVelocityAtTime(int32 InIndex,float InTime,float SampleWidth=1.0f/120.0f) const
```

AST · строки 509–525

```
511 Если (Records.Num() == 0)
513   Возвращает FVector::ZeroVector
516 Если (FMath::Abs(InTime - Records[0].Timestamp) <= (SampleWidth + UE_SMALL_NUMBER))
518   Возвращает FVector::ZeroVector
521 Объявляет — FTransform Prev = GetTransformAtTime(InIndex, InTime - SampleWidth);
522 Объявляет — FTransform Curr = GetTransformAtTime(InIndex, InTime);
524 Возвращает (Curr.GetTranslation() - Prev.GetTranslation()) / SampleWidth
```

<a id="sym-1415938"></a>

## FRecordedTransformTrack::GetAngularVelocityAtTime

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 530 · function

```
FVector FRecordedTransformTrack::GetAngularVelocityAtTime(int32 InIndex,float InTime,float SampleWidth=1.0f/120.0f) const
```

AST · строки 530–551

```
532 Если (Records.Num() == 0)
534   Возвращает FVector::ZeroVector
537 Если (FMath::Abs(InTime - Records[0].Timestamp) <= (SampleWidth + UE_SMALL_NUMBER))
539   Возвращает FVector::ZeroVector
542 Объявляет — FTransform Prev = GetTransformAtTime(InIndex, InTime - SampleWidth);
543 Объявляет — FTransform Curr = GetTransformAtTime(InIndex, InTime);
545 Объявляет — FQuat Delta = Curr.GetRotation() * Prev.GetRotation().Inverse();
546 Объявляет — FVector Axis;
547 Объявляет — FVector::FReal Angle;
548 Вызывает Delta.ToAxisAndAngle(Axis, Angle)
550 Возвращает (Axis * Angle) / SampleWidth
```

<a id="sym-1415939"></a>

## FRecordedTransformTrack::ProcessRawRecordedData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/RecordedTransformTrack.h, строка 553 · prototype

```
FRecordedTransformTrack FRecordedTransformTrack::ProcessRawRecordedData(const FRecordedTransformTrack & InCache)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400531)

<a id="sym-1415940"></a>

## FTransformCollection::FTransformCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 21 · prototype

```
FTransformCollection::FTransformCollection()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400533)

<a id="sym-1415941"></a>

## FTransformCollection::~FTransformCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 22 · prototype

```
FTransformCollection::~FTransformCollection()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400534)

<a id="sym-1415942"></a>

## FTransformCollection::FTransformCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 23 · prototype

```
FTransformCollection::FTransformCollection(FTransformCollection &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415943"></a>

## FTransformCollection::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 24 · prototype

```
FTransformCollection & FTransformCollection::operator =(const FTransformCollection &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1415944"></a>

## FTransformCollection::FTransformCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 25 · prototype

```
FTransformCollection::FTransformCollection(FTransformCollection &&)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1415945"></a>

## FTransformCollection::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 26 · prototype

```
FTransformCollection & FTransformCollection::operator =(FTransformCollection &&)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1415946"></a>

## FTransformCollection::MANAGED_ARRAY_COLLECTION_INTERNAL

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 27 · prototype

```
FTransformCollection::MANAGED_ARRAY_COLLECTION_INTERNAL(FTransformCollection)
```

[Одноимённые определения макроса](macros.md#macro-1537)

<a id="sym-1415947"></a>

## FTransformCollection::DefineTransformSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 63 · prototype

```
void FTransformCollection::DefineTransformSchema(FManagedArrayCollection &)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400535)

Комментарий исходника

```
Schema
```

<a id="sym-1415948"></a>

## FTransformCollection::Serialize

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 67 · prototype

```
void FTransformCollection::Serialize(Chaos::FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400538)

Комментарий исходника

```
Serialize
```

<a id="sym-1415949"></a>

## FTransformCollection::SingleTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 73 · prototype

```
FTransformCollection FTransformCollection::SingleTransform(const FTransform & TransformRoot=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400539)

Комментарий исходника

```
SingleTransform:
  Create a single transform.
```

<a id="sym-1415950"></a>

## FTransformCollection::Append

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 79 · prototype

```
void FTransformCollection::Append(const FManagedArrayCollection & Collection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400540)

Комментарий исходника

```
Append Collection and reindex dependencies on this collection.
@param InCollection : FManagedArrayCollection to add.
```

<a id="sym-1415951"></a>

## FTransformCollection::AppendCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 85 · prototype

```
void FTransformCollection::AppendCollection(const FTransformCollection & Collection)
```

Комментарий исходника

```
Append Collection and reindex dependencies on this collection.
@param InCollection : FTransformCollection to add.
```

<a id="sym-1415952"></a>

## FTransformCollection::AppendTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 92 · prototype

```
int32 FTransformCollection::AppendTransform(const FTransformCollection & GeometryCollection,const FTransform & TransformRoot=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400541)

Комментарий исходника

```
AppendTransform:
  Append a transform at the end of the collection without
  parenting.
```

<a id="sym-1415953"></a>

## FTransformCollection::ParentTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 99 · prototype

```
void FTransformCollection::ParentTransforms(const int32 TransformIndex,const int32 ChildIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400542)

Комментарий исходника

```
ParentTransforms
  Parent Transforms under the specified node using local parent
  hierarchy compensation. .
```

<a id="sym-1415954"></a>

## FTransformCollection::ParentTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 100 · prototype

```
void FTransformCollection::ParentTransforms(const int32 TransformIndex,const TArray<int32> & SelectedBones)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400543)

<a id="sym-1415955"></a>

## FTransformCollection::UnparentTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 101 · prototype

```
void FTransformCollection::UnparentTransform(const int32 ChildIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400544)

<a id="sym-1415956"></a>

## FTransformCollection::RelativeTransformation

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 107 · prototype

```
void FTransformCollection::RelativeTransformation(const int32 & Index,const FTransform & LocalOffset)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400545)

Комментарий исходника

```
RelativeTransformation
  Modify the specified index by the local matrix offset.
```

<a id="sym-1415957"></a>

## FTransformCollection::RemoveElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 115 · prototype

```
void FTransformCollection::RemoveElements(const FName & Group,const TArray<int32> & SortedDeletionList,FProcessingParameters Params=FProcessingParameters ())
```

[Разбор связанной реализации](symbols-1401.md#sym-1400546)

Комментарий исходника

```
RemoveElements
  Remove elements from the transform collection. Transform children are re-parented
  under the deleted elements parent using local parent compensation [relative local matrices].
```

<a id="sym-1415958"></a>

## FTransformCollection::MergeElements

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 122 · prototype

```
void FTransformCollection::MergeElements(const FName & Group,const TArray<int32> & SortedMergeList,const TArray<int32> & MergeRemapIndex,FProcessingParameters Params=FProcessingParameters ())
```

[Разбор связанной реализации](symbols-1401.md#sym-1400547)

Комментарий исходника

```
MergeElements
  Merge elements from the transform collection. Updates parent and children hierachy to the remapped index
Deletes merged elements
```

<a id="sym-1415959"></a>

## FTransformCollection::Reset

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 127 · prototype

```
void FTransformCollection::Reset()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400537)

Комментарий исходника

```
reset internal state
```

<a id="sym-1415960"></a>

## FTransformCollection::Construct

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/TransformCollection.h, строка 140 · prototype

```
void FTransformCollection::Construct()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400536)

Комментарий исходника

```
Construct
```

<a id="sym-1415961"></a>

## FTransformDynamicCollection::FTransformDynamicCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 26 · prototype

```
FTransformDynamicCollection::FTransformDynamicCollection(const FGeometryCollection * InRestCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400548)

<a id="sym-1415962"></a>

## FTransformDynamicCollection::FTransformDynamicCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 27 · prototype

```
FTransformDynamicCollection::FTransformDynamicCollection(TSharedPtr<const FGeometryCollection> InRestCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400549)

<a id="sym-1415963"></a>

## FTransformDynamicCollection::FTransformDynamicCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 28 · prototype

```
FTransformDynamicCollection::FTransformDynamicCollection(FTransformDynamicCollection &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415964"></a>

## FTransformDynamicCollection::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 29 · prototype

```
FTransformDynamicCollection & FTransformDynamicCollection::operator =(const FTransformDynamicCollection &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1415965"></a>

## FTransformDynamicCollection::FTransformDynamicCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 30 · prototype

```
FTransformDynamicCollection::FTransformDynamicCollection(FTransformDynamicCollection &&)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415966"></a>

## FTransformDynamicCollection::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 31 · prototype

```
FTransformDynamicCollection & FTransformDynamicCollection::operator =(FTransformDynamicCollection &&)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1415967"></a>

## FTransformDynamicCollection::GetTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 33 · prototype

```
const FTransform3f & FTransformDynamicCollection::GetTransform(int32 Index) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400552)

<a id="sym-1415968"></a>

## FTransformDynamicCollection::SetTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 34 · prototype

```
void FTransformDynamicCollection::SetTransform(int32 Index,const FTransform3f & Transform)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400553)

<a id="sym-1415969"></a>

## FTransformDynamicCollection::GetNumTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 35 · prototype

```
int32 FTransformDynamicCollection::GetNumTransforms() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400554)

<a id="sym-1415970"></a>

## FTransformDynamicCollection::ResetInitialTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 36 · prototype

```
void FTransformDynamicCollection::ResetInitialTransforms()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400555)

<a id="sym-1415971"></a>

## FTransformDynamicCollection::GetHasParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 38 · prototype

```
const TManagedArray<bool> & FTransformDynamicCollection::GetHasParent() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400556)

<a id="sym-1415972"></a>

## FTransformDynamicCollection::GetHasParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 39 · prototype

```
bool FTransformDynamicCollection::GetHasParent(int32 Index) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400557)

<a id="sym-1415973"></a>

## FTransformDynamicCollection::SetHasParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 40 · prototype

```
void FTransformDynamicCollection::SetHasParent(int32 Index,bool Value)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400558)

<a id="sym-1415974"></a>

## FTransformDynamicCollection::GetParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 41 · prototype

```
int32 FTransformDynamicCollection::GetParent(int32 Index) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400559)

<a id="sym-1415975"></a>

## FTransformDynamicCollection::HasChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 43 · prototype

```
bool FTransformDynamicCollection::HasChildren(int32 Index) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400560)

<a id="sym-1415976"></a>

## FTransformDynamicCollection::IsCluster

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 46 · prototype

```
bool FTransformDynamicCollection::IsCluster(int32 Index) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400561)

Комментарий исходника

```
check if the transform is a cluster - ie has originally children as per rest collection
```

<a id="sym-1415977"></a>

## FTransformDynamicCollection::IterateThroughChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 49 · function

```
void FTransformDynamicCollection::IterateThroughChildren(int32 Index,Lambda && LambdaIt) const
```

AST · строки 49–66

```
51 Если (RestCollectionShared && RestCollectionShared->Children.IsValidIndex(Index))
53   Объявляет — const TSet<int32>& Children = RestCollectionShared->Children[Index];
54   Перебор — for (const int32 Child : Children)
56     Если (GetHasParent(Child))
58       Объявляет — bool bContinue = LambdaIt(Child);
59       Если (!bContinue)
61         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1415978"></a>

## FTransformDynamicCollection::Construct

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 78 · prototype

```
void FTransformDynamicCollection::Construct()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400550)

Комментарий исходника

```
Construct
```

<a id="sym-1415979"></a>

## FTransformDynamicCollection::InitializeTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 79 · prototype

```
void FTransformDynamicCollection::InitializeTransforms()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400551)

<a id="sym-1415980"></a>

## FGeometryDynamicCollection::FGeometryDynamicCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 93 · prototype

```
FGeometryDynamicCollection::FGeometryDynamicCollection(const FGeometryCollection * InRestCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400562)

<a id="sym-1415981"></a>

## FGeometryDynamicCollection::FGeometryDynamicCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 94 · prototype

```
FGeometryDynamicCollection::FGeometryDynamicCollection(TSharedPtr<const FGeometryCollection> InRestCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400563)

<a id="sym-1415982"></a>

## FGeometryDynamicCollection::FGeometryDynamicCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 95 · prototype

```
FGeometryDynamicCollection::FGeometryDynamicCollection(FGeometryDynamicCollection &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415983"></a>

## FGeometryDynamicCollection::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 96 · prototype

```
FGeometryDynamicCollection & FGeometryDynamicCollection::operator =(const FGeometryDynamicCollection &)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1415984"></a>

## FGeometryDynamicCollection::FGeometryDynamicCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 97 · prototype

```
FGeometryDynamicCollection::FGeometryDynamicCollection(FGeometryDynamicCollection &&)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1415985"></a>

## FGeometryDynamicCollection::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 98 · prototype

```
FGeometryDynamicCollection & FGeometryDynamicCollection::operator =(FGeometryDynamicCollection &&)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1415986"></a>

## FGeometryDynamicCollection::GetInitialLevels

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 140 · prototype

```
const TManagedArrayAccessor<int32> FGeometryDynamicCollection::GetInitialLevels() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400564)

<a id="sym-1415987"></a>

## FGeometryDynamicCollection::GetInternalClusterParentTypeAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 142 · function

```
const TManagedArray<uint8> & FGeometryDynamicCollection::GetInternalClusterParentTypeAttribute() const
```

Границы Ctags · строки 142–142

```
142 Возвращает InternalClusterParentType
```

<a id="sym-1415988"></a>

## FGeometryDynamicCollection::GetInternalClusterParentTypeAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 143 · function

```
TManagedArray<uint8> & FGeometryDynamicCollection::GetInternalClusterParentTypeAttribute()
```

Границы Ctags · строки 143–143

```
143 Возвращает InternalClusterParentType
```

<a id="sym-1415989"></a>

## FGeometryDynamicCollection::AddVelocitiesAttributes

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 145 · prototype

```
void FGeometryDynamicCollection::AddVelocitiesAttributes()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400565)

<a id="sym-1415990"></a>

## FGeometryDynamicCollection::GetLinearVelocitiesAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 146 · function

```
const TManagedArray<FVector3f> * FGeometryDynamicCollection::GetLinearVelocitiesAttribute() const
```

AST · строки 146–146

```
146 Возвращает OptionalLinearVelocityAttribute
```

<a id="sym-1415991"></a>

## FGeometryDynamicCollection::GetAngularVelocitiesAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 147 · function

```
const TManagedArray<FVector3f> * FGeometryDynamicCollection::GetAngularVelocitiesAttribute() const
```

AST · строки 147–147

```
147 Возвращает OptionalAngularVelocityAttribute
```

<a id="sym-1415992"></a>

## FGeometryDynamicCollection::GetLinearVelocitiesAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 148 · function

```
TManagedArray<FVector3f> * FGeometryDynamicCollection::GetLinearVelocitiesAttribute()
```

AST · строки 148–148

```
148 Возвращает OptionalLinearVelocityAttribute
```

<a id="sym-1415993"></a>

## FGeometryDynamicCollection::GetAngularVelocitiesAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 149 · function

```
TManagedArray<FVector3f> * FGeometryDynamicCollection::GetAngularVelocitiesAttribute()
```

AST · строки 149–149

```
149 Возвращает OptionalAngularVelocityAttribute
```

<a id="sym-1415994"></a>

## FGeometryDynamicCollection::AddAnimateTransformAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 151 · prototype

```
void FGeometryDynamicCollection::AddAnimateTransformAttribute()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400566)

<a id="sym-1415995"></a>

## FGeometryDynamicCollection::GetAnimateTransformAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 152 · function

```
const TManagedArray<bool> * FGeometryDynamicCollection::GetAnimateTransformAttribute() const
```

AST · строки 152–152

```
152 Возвращает OptionalAnimateTransformAttribute
```

<a id="sym-1415996"></a>

## FGeometryDynamicCollection::GetAnimateTransformAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 153 · function

```
TManagedArray<bool> * FGeometryDynamicCollection::GetAnimateTransformAttribute()
```

AST · строки 153–153

```
153 Возвращает OptionalAnimateTransformAttribute
```

<a id="sym-1415997"></a>

## FGeometryDynamicCollection::FInitialVelocityFacade::FInitialVelocityFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 157 · prototype

```
FGeometryDynamicCollection::FInitialVelocityFacade::FInitialVelocityFacade(FGeometryDynamicCollection & DynamicCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400568)

<a id="sym-1415998"></a>

## FGeometryDynamicCollection::FInitialVelocityFacade::FInitialVelocityFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 158 · prototype

```
FGeometryDynamicCollection::FInitialVelocityFacade::FInitialVelocityFacade(const FGeometryDynamicCollection & DynamicCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400569)

<a id="sym-1415999"></a>

## FGeometryDynamicCollection::FInitialVelocityFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 160 · prototype

```
bool FGeometryDynamicCollection::FInitialVelocityFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400570)

<a id="sym-1416000"></a>

## FGeometryDynamicCollection::FInitialVelocityFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 161 · prototype

```
void FGeometryDynamicCollection::FInitialVelocityFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400571)

