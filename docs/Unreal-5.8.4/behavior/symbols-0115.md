# Записи 114001–115000

[По модулям](README.md) · [Предыдущий том](symbols-0114.md) · [Следующий том](symbols-0116.md)

<a id="sym-114001"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::SetSimAccessoryMeshName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 107 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::SetSimAccessoryMeshName(const FName & MeshName)
```

AST · строки 107–110

```
109 Записывает в (*GetClothCollection()->GetSimAccessoryMeshName())[GetElementIndex()] значение MeshName
```

<a id="sym-114002"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 112 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshPosition3D()
```

AST · строки 112–116

```
114 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimAccessoryMeshPosition3D(GetSimAccessoryMeshPosition3DAttribute()))
```

<a id="sym-114003"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 118 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshNormal()
```

AST · строки 118–122

```
120 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimAccessoryMeshNormal(GetSimAccessoryMeshNormalAttribute()))
```

<a id="sym-114004"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 124 · function

```
TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshBoneIndices()
```

AST · строки 124–128

```
126 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimAccessoryMeshBoneIndices(GetSimAccessoryMeshBoneIndicesAttribute()))
```

<a id="sym-114005"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 130 · function

```
TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshBoneWeights()
```

AST · строки 130–134

```
132 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimAccessoryMeshBoneWeights(GetSimAccessoryMeshBoneWeightsAttribute()))
```

<a id="sym-114006"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::FCollectionClothSimAccessoryMeshFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 136 · function

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::FCollectionClothSimAccessoryMeshFacade(const TSharedRef<FClothCollection> & ClothCollection,int32 InMeshIndex)
```

AST · строки 136–139

```
137 Инициализирует — : FCollectionClothSimAccessoryMeshConstFacade(ClothCollection, InMeshIndex)
138 Пустое тело функции.
```

<a id="sym-114007"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::ClearDynamicAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 141 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::ClearDynamicAttributes()
```

AST · строки 141–152

```
144 Вызывает GetClothCollection()->RemoveSimAccessoryMeshPosition3D(GetSimAccessoryMeshPosition3DAttribute())
145 Вызывает GetClothCollection()->RemoveSimAccessoryMeshNormal(GetSimAccessoryMeshNormalAttribute())
146 Вызывает GetClothCollection()->RemoveSimAccessoryMeshBoneIndices(GetSimAccessoryMeshBoneIndicesAttribute())
147 Вызывает GetClothCollection()->RemoveSimAccessoryMeshBoneWeights(GetSimAccessoryMeshBoneWeightsAttribute())
148 Записывает в (*GetClothCollection()->GetSimAccessoryMeshPosition3DAttribute())[GetElementIndex()] значение NAME_None
149 Записывает в (*GetClothCollection()->GetSimAccessoryMeshNormalAttribute())[GetElementIndex()] значение NAME_None
150 Записывает в (*GetClothCollection()->GetSimAccessoryMeshBoneIndicesAttribute())[GetElementIndex()] значение NAME_None
151 Записывает в (*GetClothCollection()->GetSimAccessoryMeshBoneWeightsAttribute())[GetElementIndex()] значение NAME_None
```

<a id="sym-114008"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GenerateDynamicAttributesIfNecessary

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 154 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GenerateDynamicAttributesIfNecessary()
```

AST · строки 154–173

```
157 Если (ClothCollection->GetSimAccessoryMeshPosition3D(GetSimAccessoryMeshPosition3DAttribute()) == nullptr)
159   Записывает в (*GetClothCollection()->GetSimAccessoryMeshPosition3DAttribute())[GetElementIndex()] значение GetClothCollection()->AddSimAccessoryMeshPosition3D()
161 Если (ClothCollection->GetSimAccessoryMeshNormal(GetSimAccessoryMeshNormalAttribute()) == nullptr)
163   Записывает в (*GetClothCollection()->GetSimAccessoryMeshNormalAttribute())[GetElementIndex()] значение GetClothCollection()->AddSimAccessoryMeshNormal()
165 Если (ClothCollection->GetSimAccessoryMeshBoneIndices(GetSimAccessoryMeshBoneIndicesAttribute()) == nullptr)
167   Записывает в (*GetClothCollection()->GetSimAccessoryMeshBoneIndicesAttribute())[GetElementIndex()] значение GetClothCollection()->AddSimAccessoryMeshBoneIndices()
169 Если (ClothCollection->GetSimAccessoryMeshBoneWeights(GetSimAccessoryMeshBoneWeightsAttribute()) == nullptr)
171   Записывает в (*GetClothCollection()->GetSimAccessoryMeshBoneWeightsAttribute())[GetElementIndex()] значение GetClothCollection()->AddSimAccessoryMeshBoneWeights()
```

<a id="sym-114009"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 175 · function

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetClothCollection()
```

AST · строки 175–178

```
177 Возвращает StaticCastSharedRef<class FClothCollection>(ConstCastSharedRef<class FConstClothCollection>(ClothCollection))
```

<a id="sym-114010"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 9 · function

```
const FString & UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetName() const
```

Границы Ctags · строки 9–14

```
11 Объявляет — static const FString EmptyString;
12 Возвращает ClothCollection->GetSimMorphTargetName() && ClothCollection->GetNumElements(ClothCollectionGroup::SimMorphTargets) > GetElementIndex() ? (*ClothCollection->GetSimMorphTargetName())[GetElementIndex()] : EmptyString
```

<a id="sym-114011"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetNumSimMorphTargetVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 16 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetNumSimMorphTargetVertices() const
```

AST · строки 16–22

```
18 Возвращает ClothCollection->GetNumElements( ClothCollection->GetSimMorphTargetVerticesStart(), ClothCollection->GetSimMorphTargetVerticesEnd(), GetElementIndex())
```

<a id="sym-114012"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetVerticesOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 24 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetVerticesOffset() const
```

AST · строки 24–30

```
26 Возвращает ClothCollection->GetElementsOffset( ClothCollection->GetSimMorphTargetVerticesStart(), GetBaseElementIndex(), GetElementIndex())
```

<a id="sym-114013"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetPositionDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 32 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetPositionDelta() const
```

AST · строки 32–39

```
34 Возвращает ClothCollection->GetElements( ClothCollection->GetSimMorphTargetPositionDelta(), ClothCollection->GetSimMorphTargetVerticesStart(), ClothCollection->GetSimMorphTargetVerticesEnd(), GetElementIndex())
```

<a id="sym-114014"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetTangentZDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 41 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetTangentZDelta() const
```

AST · строки 41–48

```
43 Возвращает ClothCollection->GetElements( ClothCollection->GetSimMorphTargetTangentZDelta(), ClothCollection->GetSimMorphTargetVerticesStart(), ClothCollection->GetSimMorphTargetVerticesEnd(), GetElementIndex())
```

<a id="sym-114015"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetSimVertex3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 50 · function

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetSimVertex3DIndex() const
```

AST · строки 50–57

```
52 Возвращает ClothCollection->GetElements( ClothCollection->GetSimMorphTargetSimVertex3DIndex(), ClothCollection->GetSimMorphTargetVerticesStart(), ClothCollection->GetSimMorphTargetVerticesEnd(), GetElementIndex())
```

<a id="sym-114016"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::IsEmpty

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 59 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::IsEmpty() const
```

AST · строки 59–62

```
61 Возвращает GetNumSimMorphTargetVertices() == 0
```

<a id="sym-114017"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::FCollectionClothSimMorphTargetConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 64 · function

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::FCollectionClothSimMorphTargetConstFacade(const TSharedRef<const FConstClothCollection> & ClothCollection,int32 InMorphTargetIndex)
```

AST · строки 64–70

```
65 Инициализирует — : ClothCollection(ClothCollection) , MorphTargetIndex(InMorphTargetIndex)
68 Вызывает check(ClothCollection->IsValid(EClothCollectionExtendedSchemas::CookedOnly) || ClothCollection->IsValid(EClothCollectionExtendedSchemas::SimMorphTargets))
69 Вызывает check(MorphTargetIndex >= 0 && MorphTargetIndex < ClothCollection->GetNumElements(ClothCollectionGroup::SimMorphTargets))
```

<a id="sym-114018"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 72 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Reset()
```

AST · строки 72–76

```
74 Вызывает SetNumSimMorphTargetVertices(0)
75 Вызывает SetDefaults()
```

<a id="sym-114019"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 78 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Initialize(const FCollectionClothSimMorphTargetConstFacade & Other,int32 SimVertex3DOffset)
```

AST · строки 78–90

```
80 Вызывает Reset()
83 Вызывает SetSimMorphTargetName(Other.GetSimMorphTargetName())
86 Вызывает SetNumSimMorphTargetVertices(Other.GetNumSimMorphTargetVertices())
87 Вызывает FClothCollection::CopyArrayViewData(GetSimMorphTargetPositionDelta(), Other.GetSimMorphTargetPositionDelta())
88 Вызывает FClothCollection::CopyArrayViewData(GetSimMorphTargetTangentZDelta(), Other.GetSimMorphTargetTangentZDelta())
89 Вызывает FClothCollection::CopyArrayViewDataAndApplyOffset(GetSimMorphTargetSimVertex3DIndex(), Other.GetSimMorphTargetSimVertex3DIndex(), SimVertex3DOffset)
```

<a id="sym-114020"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 92 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Initialize(const FString & Name,const TConstArrayView<FVector3f> & PositionDeltas,const TConstArrayView<FVector3f> & TangentZDeltas,const TConstArrayView<int32> & SimVertex3DIndices)
```

AST · строки 92–106

```
94 Вызывает check(PositionDeltas.Num() == TangentZDeltas.Num())
95 Вызывает check(PositionDeltas.Num() == SimVertex3DIndices.Num())
96 Вызывает Reset()
99 Вызывает SetSimMorphTargetName(Name)
102 Вызывает SetNumSimMorphTargetVertices(PositionDeltas.Num())
103 Вызывает FClothCollection::CopyArrayViewData(GetSimMorphTargetPositionDelta(), PositionDeltas)
104 Вызывает FClothCollection::CopyArrayViewData(GetSimMorphTargetTangentZDelta(), TangentZDeltas)
105 Вызывает FClothCollection::CopyArrayViewData(GetSimMorphTargetSimVertex3DIndex(), SimVertex3DIndices)
```

<a id="sym-114021"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetSimMorphTargetName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 108 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetSimMorphTargetName(const FString & MorphTargetName)
```

AST · строки 108–111

```
110 Записывает в (*GetClothCollection()->GetSimMorphTargetName())[GetElementIndex()] значение MorphTargetName
```

<a id="sym-114022"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetNumSimMorphTargetVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 113 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetNumSimMorphTargetVertices(int32 NumMorphTargetVertices)
```

AST · строки 113–121

```
115 Вызывает GetClothCollection()->SetNumElements( NumMorphTargetVertices, ClothCollectionGroup::SimMorphTargetVertices, GetClothCollection()->GetSimMorphTargetVerticesStart(), GetClothCollection()->GetSimMorphTargetVerticesEnd(), GetElementIndex())
```

<a id="sym-114023"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::RemoveSimMorphTargetVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 123 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::RemoveSimMorphTargetVertices(const TArray<int32> & SortedDeletionList)
```

AST · строки 123–139

```
125 Объявляет — TArray<int32> GlobalIndexSortedDeletionList;
126 Объявляет — const int32 Offset = GetSimMorphTargetVerticesOffset();
127 Вызывает GlobalIndexSortedDeletionList.SetNumUninitialized(SortedDeletionList.Num())
128 Цикл — for (int32 Idx = 0; Idx < SortedDeletionList.Num(); ++Idx)
130   Записывает в GlobalIndexSortedDeletionList[Idx] значение SortedDeletionList[Idx] + Offset
133 Вызывает GetClothCollection()->RemoveElements( ClothCollectionGroup::SimMorphTargetVertices, GlobalIndexSortedDeletionList, GetClothCollection()->GetSimMorphTargetVerticesStart(), GetClothCollection()->GetSimMorphTargetVerticesEnd(), GetElementIndex())
```

<a id="sym-114024"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetPositionDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 141 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetPositionDelta()
```

AST · строки 141–148

```
143 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimMorphTargetPositionDelta(), GetClothCollection()->GetSimMorphTargetVerticesStart(), GetClothCollection()->GetSimMorphTargetVerticesEnd(), GetElementIndex())
```

<a id="sym-114025"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetTangentZDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 150 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetTangentZDelta()
```

AST · строки 150–157

```
152 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimMorphTargetTangentZDelta(), GetClothCollection()->GetSimMorphTargetVerticesStart(), GetClothCollection()->GetSimMorphTargetVerticesEnd(), GetElementIndex())
```

<a id="sym-114026"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetSimVertex3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 159 · function

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetSimVertex3DIndex()
```

AST · строки 159–166

```
161 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimMorphTargetSimVertex3DIndex(), GetClothCollection()->GetSimMorphTargetVerticesStart(), GetClothCollection()->GetSimMorphTargetVerticesEnd(), GetElementIndex())
```

<a id="sym-114027"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Compact

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 168 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Compact()
```

AST · строки 168–180

```
170 Объявляет — TArray<int32> SortedDeletionList;
171 Объявляет — const TConstArrayView<int32> SimVertexIndices = GetSimMorphTargetSimVertex3DIndex();
172 Цикл — for(int32 Index = 0; Index <SimVertexIndices.Num(); ++Index)
174   Если (SimVertexIndices[Index] == INDEX_NONE)
176     Вызывает SortedDeletionList.Add(Index)
179 Вызывает RemoveSimMorphTargetVertices(SortedDeletionList)
```

<a id="sym-114028"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::FCollectionClothSimMorphTargetFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 182 · function

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::FCollectionClothSimMorphTargetFacade(const TSharedRef<FClothCollection> & ClothCollection,int32 InMorphTargetIndex)
```

AST · строки 182–185

```
183 Инициализирует — : FCollectionClothSimMorphTargetConstFacade(ClothCollection, InMorphTargetIndex)
184 Пустое тело функции.
```

<a id="sym-114029"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 187 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetDefaults()
```

AST · строки 187–193

```
189 Объявляет — const int32 ElementIndex = GetElementIndex();
190 Вызывает SetSimMorphTargetName(FString())
191 Записывает в (*GetClothCollection()->GetSimMorphTargetVerticesStart())[ElementIndex] значение INDEX_NONE
192 Записывает в (*GetClothCollection()->GetSimMorphTargetVerticesEnd())[ElementIndex] значение INDEX_NONE
```

<a id="sym-114030"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimMorphTargetFacade.cpp, строка 195 · function

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetClothCollection()
```

AST · строки 195–198

```
197 Возвращает StaticCastSharedRef<class FClothCollection>(ConstCastSharedRef<class FConstClothCollection>(ClothCollection))
```

<a id="sym-114031"></a>

## UE::Chaos::ClothAsset::Private::GetNumFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 13 · function

```
int32 UE::Chaos::ClothAsset::Private::GetNumFaces(const TArray<IndexType> & Indices)
```

AST · строки 13–13

```
13 Вызывает check(Indices.Num() % 3 == 0)
13 Возвращает Indices.Num() / 3
```

<a id="sym-114032"></a>

## UE::Chaos::ClothAsset::Private::GetNumFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 14 · function

```
int32 UE::Chaos::ClothAsset::Private::GetNumFaces(const TArray<FIntVector3> & Indices)
```

Возвращает результат Indices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает Indices.Num()
```

<a id="sym-114033"></a>

## UE::Chaos::ClothAsset::Private::GetIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 16 · function

```
int32 UE::Chaos::ClothAsset::Private::GetIndex(const TArray<IndexType> & Indices,int32 Index)
```

AST · строки 16–16

```
16 Возвращает (int32)Indices[Index * 3 + Component]
```

<a id="sym-114034"></a>

## UE::Chaos::ClothAsset::Private::GetIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 17 · function

```
int32 UE::Chaos::ClothAsset::Private::GetIndex(const TArray<FIntVector3> & Indices,int32 Index)
```

AST · строки 17–17

```
17 Возвращает Indices[Index][0]
```

<a id="sym-114035"></a>

## UE::Chaos::ClothAsset::Private::GetIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 18 · function

```
int32 UE::Chaos::ClothAsset::Private::GetIndex(const TArray<FIntVector3> & Indices,int32 Index)
```

AST · строки 18–18

```
18 Возвращает Indices[Index][1]
```

<a id="sym-114036"></a>

## UE::Chaos::ClothAsset::Private::GetIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 19 · function

```
int32 UE::Chaos::ClothAsset::Private::GetIndex(const TArray<FIntVector3> & Indices,int32 Index)
```

AST · строки 19–19

```
19 Возвращает Indices[Index][2]
```

<a id="sym-114037"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetNumSimVertices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 22 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetNumSimVertices2D() const
```

AST · строки 22–28

```
24 Возвращает ClothCollection->GetNumElements( ClothCollection->GetSimVertices2DStart(), ClothCollection->GetSimVertices2DEnd(), GetElementIndex())
```

<a id="sym-114038"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimVertices2DOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 30 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimVertices2DOffset() const
```

AST · строки 30–36

```
32 Возвращает ClothCollection->GetElementsOffset( ClothCollection->GetSimVertices2DStart(), GetBaseElementIndex(), GetElementIndex())
```

<a id="sym-114039"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimPosition2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 38 · function

```
TConstArrayView<FVector2f> UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimPosition2D() const
```

AST · строки 38–45

```
40 Возвращает ClothCollection->GetElements( ClothCollection->GetSimPosition2D(), ClothCollection->GetSimVertices2DStart(), ClothCollection->GetSimVertices2DEnd(), GetElementIndex())
```

<a id="sym-114040"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimVertex3DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 47 · function

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimVertex3DLookup() const
```

AST · строки 47–54

```
49 Возвращает ClothCollection->GetElements( ClothCollection->GetSimVertex3DLookup(), ClothCollection->GetSimVertices2DStart(), ClothCollection->GetSimVertices2DEnd(), GetElementIndex())
```

<a id="sym-114041"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimImportVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 56 · function

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimImportVertexID() const
```

AST · строки 56–63

```
58 Возвращает ClothCollection->GetElements( ClothCollection->GetSimImportVertexID(), ClothCollection->GetSimVertices2DStart(), ClothCollection->GetSimVertices2DEnd(), GetElementIndex())
```

<a id="sym-114042"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetNumSimFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 65 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetNumSimFaces() const
```

AST · строки 65–71

```
67 Возвращает ClothCollection->GetNumElements( ClothCollection->GetSimFacesStart(), ClothCollection->GetSimFacesEnd(), GetElementIndex())
```

<a id="sym-114043"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetFabricIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 73 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetFabricIndex() const
```

AST · строки 73–76

```
75 Возвращает ClothCollection->GetElements(ClothCollection->GetSimPatternFabric())[GetElementIndex()]
```

<a id="sym-114044"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimFacesOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 78 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimFacesOffset() const
```

AST · строки 78–84

```
80 Возвращает ClothCollection->GetElementsOffset( ClothCollection->GetSimFacesStart(), GetBaseElementIndex(), GetElementIndex())
```

<a id="sym-114045"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimIndices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 86 · function

```
TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimIndices2D() const
```

AST · строки 86–93

```
88 Возвращает ClothCollection->GetElements( ClothCollection->GetSimIndices2D(), ClothCollection->GetSimFacesStart(), ClothCollection->GetSimFacesEnd(), GetElementIndex())
```

<a id="sym-114046"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 95 · function

```
TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimIndices3D() const
```

AST · строки 95–102

```
97 Возвращает ClothCollection->GetElements( ClothCollection->GetSimIndices3D(), ClothCollection->GetSimFacesStart(), ClothCollection->GetSimFacesEnd(), GetElementIndex())
```

<a id="sym-114047"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::IsEmpty

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 104 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::IsEmpty() const
```

AST · строки 104–107

```
106 Возвращает GetNumSimFaces() == 0 && GetNumSimVertices2D() == 0
```

<a id="sym-114048"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::FCollectionClothSimPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 109 · function

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::FCollectionClothSimPatternConstFacade(const TSharedRef<const FConstClothCollection> & ClothCollection,int32 InPatternIndex)
```

AST · строки 109–115

```
110 Инициализирует — : ClothCollection(ClothCollection) , PatternIndex(InPatternIndex)
113 Вызывает check(ClothCollection->IsValid())
114 Вызывает check(PatternIndex >= 0 && PatternIndex < ClothCollection->GetNumElements(ClothCollectionGroup::SimPatterns))
```

<a id="sym-114049"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 117 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Reset()
```

AST · строки 117–122

```
119 Вызывает SetNumSimFaces(0)
120 Вызывает RemoveAllSimVertices2D()
121 Вызывает SetDefaults()
```

<a id="sym-114050"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 125 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Initialize(const TArray<FVector2f> & Positions2D,const TArray<FVector3f> & Positions3D,const TArray<IndexType> & Indices,const int32 FabricIndex,const TArray<FVector3f> & Normals)
```

AST · строки 125–200

```
127 Вызывает Reset()
129 Вызывает SetFabricIndex(FabricIndex)
131 Объявляет — const int32 NumSimVertices = Positions2D.Num();
132 Вызывает check(NumSimVertices == Positions3D.Num())
134 Объявляет — FCollectionClothFacade Cloth(GetClothCollection());
135 Объявляет — const FIntVector2 StartVertexIndex = AppendSimVertices(Positions2D.Num());
136 Вызывает check(StartVertexIndex[0] == 0)
138 Объявляет — const TArrayView<FVector2f> SimPosition2D = GetSimPosition2D();
139 Объявляет — const TArrayView<FVector3f> SimPosition3D = Cloth.GetSimPosition3D();
140 Объявляет — const TArrayView<FVector3f> SimNormal = Cloth.GetSimNormal();
142 Цикл — for (int32 SimVertexIndex = 0; SimVertexIndex < NumSimVertices; ++SimVertexIndex)
144   Записывает в SimPosition2D[SimVertexIndex] значение Positions2D[SimVertexIndex]
145   Записывает в SimPosition3D[SimVertexIndex + StartVertexIndex[1]] значение Positions3D[SimVertexIndex]
146   Записывает в SimNormal[SimVertexIndex + StartVertexIndex[1]] значение Normals.IsValidIndex(SimVertexIndex) ? Normals[SimVertexIndex] : FVector3f::ZeroVector
149 Объявляет — const int32 NumSimFaces = Private::GetNumFaces(Indices);
151 Вызывает SetNumSimFaces(NumSimFaces)
152 Объявляет — const TArrayView<FIntVector3> SimIndices2D = GetSimIndices2D();
153 Объявляет — const TArrayView<FIntVector3> SimIndices3D = GetSimIndices3D();
154 Объявляет — const int32 BaseVertex2D = GetSimVertices2DOffset();
155 Цикл — for (int32 SimFaceIndex = 0; SimFaceIndex < NumSimFaces; ++SimFaceIndex)
158   Объявляет — const int32 PatternVertexIndex0 = Private::GetIndex<0>(Indices, SimFaceIndex);
159   Объявляет — const int32 PatternVertexIndex1 = Private::GetIndex<1>(Indices, SimFaceIndex);
160   Объявляет — const int32 PatternVertexIndex2 = Private::GetIndex<2>(Indices, SimFaceIndex);
163   Объявляет — const int32 Vertex2DIndex0 = PatternVertexIndex0 + BaseVertex2D;
164   Объявляет — const int32 Vertex2DIndex1 = PatternVertexIndex1 + BaseVertex2D;
165   Объявляет — const int32 Vertex2DIndex2 = PatternVertexIndex2 + BaseVertex2D;
168   Объявляет — const int32 Vertex3DIndex0 = PatternVertexIndex0 + StartVertexIndex[1];
169   Объявляет — const int32 Vertex3DIndex1 = PatternVertexIndex1 + StartVertexIndex[1];
170   Объявляет — const int32 Vertex3DIndex2 = PatternVertexIndex2 + StartVertexIndex[1];
173   Записывает в SimIndices2D[SimFaceIndex] значение FIntVector3(Vertex2DIndex0, Vertex2DIndex1, Vertex2DIndex2)
174   Записывает в SimIndices3D[SimFaceIndex] значение FIntVector3(Vertex3DIndex0, Vertex3DIndex1, Vertex3DIndex2)
177   Объявляет — const FVector3f& Pos0 = SimPosition3D[Vertex3DIndex0];
178   Объявляет — const FVector3f& Pos1 = SimPosition3D[Vertex3DIndex1];
179   Объявляет — const FVector3f& Pos2 = SimPosition3D[Vertex3DIndex2];
180   Объявляет — const FVector3f Normal = (Pos2 - Pos0).Cross(Pos1 - Pos0).GetSafeNormal();
181   Если (!Normals.IsValidIndex(PatternVertexIndex0))
183     Обновляет SimNormal[Vertex3DIndex0] операцией += с Normal
185   Если (!Normals.IsValidIndex(PatternVertexIndex1))
187     Обновляет SimNormal[Vertex3DIndex1] операцией += с Normal
189   Если (!Normals.IsValidIndex(PatternVertexIndex2))
191     Обновляет SimNormal[Vertex3DIndex2] операцией += с Normal
196 Цикл — for (int32 SimVertexIndex = 0; SimVertexIndex < NumSimVertices; ++SimVertexIndex)
198   Записывает в SimNormal[SimVertexIndex + StartVertexIndex[1]] значение SimNormal[SimVertexIndex + StartVertexIndex[1]].GetSafeNormal(UE_SMALL_NUMBER, FVector3f::XAxisVector)
```

<a id="sym-114051"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 205 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Initialize(const FCollectionClothSimPatternConstFacade & Other,const int32 SimVertex3DOffset,const int32 FabricsOffset)
```

AST · строки 205–234

```
207 Вызывает Reset()
209 Вызывает SetFabricIndex(FabricsOffset+Other.GetFabricIndex())
212 Вызывает SetNumSimVertices2D(Other.GetNumSimVertices2D())
213 Вызывает FClothCollection::CopyArrayViewData(GetSimPosition2D(), Other.GetSimPosition2D())
214 Вызывает FClothCollection::CopyArrayViewDataAndApplyOffset(GetSimVertex3DLookup(), Other.GetSimVertex3DLookup(), SimVertex3DOffset)
217 Вызывает SetNumSimFaces(Other.GetNumSimFaces())
218 Объявляет — const int32 SimVertex2DOffset = GetSimVertices2DOffset() - Other.GetSimVertices2DOffset();
219 Вызывает FClothCollection::CopyArrayViewDataAndApplyOffset(GetSimIndices2D(), Other.GetSimIndices2D(), FIntVector(SimVertex2DOffset))
220 Вызывает FClothCollection::CopyArrayViewDataAndApplyOffset(GetSimIndices3D(), Other.GetSimIndices3D(), FIntVector(SimVertex3DOffset))
221 Если (Other.ClothCollection->IsValid(EClothCollectionExtendedSchemas::Import))
223   Вызывает FClothCollection::CopyArrayViewData(GetSimImportVertexID(), Other.GetSimImportVertexID())
225 Иначе
225   Если (ClothCollection->IsValid(EClothCollectionExtendedSchemas::Import))
228     Объявляет — TArrayView<int32> SimImportVertexID = GetSimImportVertexID();
229     Цикл — for (int32 Index = 0; Index < SimImportVertexID.Num(); ++Index)
231       Записывает в SimImportVertexID[Index] значение INDEX_NONE
```

<a id="sym-114052"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimPosition2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 236 · function

```
TArrayView<FVector2f> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimPosition2D()
```

AST · строки 236–243

```
238 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimPosition2D(), GetClothCollection()->GetSimVertices2DStart(), GetClothCollection()->GetSimVertices2DEnd(), GetElementIndex())
```

<a id="sym-114053"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimImportVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 245 · function

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimImportVertexID()
```

AST · строки 245–257

```
247 Если (!GetClothCollection()->IsValid(EClothCollectionExtendedSchemas::Import))
249   Вызывает GetClothCollection()->DefineSchema(EClothCollectionExtendedSchemas::Import)
252 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimImportVertexID(), GetClothCollection()->GetSimVertices2DStart(), GetClothCollection()->GetSimVertices2DEnd(), GetElementIndex())
```

<a id="sym-114054"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::AppendSimVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 259 · function

```
FIntVector2 UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::AppendSimVertices(int32 NumSimVertices)
```

AST · строки 259–289

```
261 Объявляет — const FIntVector2 OrigNumVertices(GetNumSimVertices2D(), ClothCollection->GetNumElements(ClothCollectionGroup::SimVertices3D));
264 Вызывает GetClothCollection()->SetNumElements(OrigNumVertices[1] + NumSimVertices, ClothCollectionGroup::SimVertices3D)
265 Вызывает SetNumSimVertices2D(OrigNumVertices[0] + NumSimVertices)
268 Объявляет — const int32 BaseVertex2DIndex = GetSimVertices2DOffset();
269 Объявляет — TArrayView<int32> SimVertex3DLookup = GetSimVertex3DLookup();
270 Объявляет — TArrayView<TArray<int32>> SimVertex2DLookup = GetClothCollection()->GetElements( GetClothCollection()->GetSimVertex2DLookup());
273 Объявляет — const bool bSetImportVertexID = ClothCollection->IsValid(EClothCollectionExtendedSchemas::Import);
274 Объявляет — TArrayView<int32> SimImportVertexID = bSetImportVertexID ? GetSimImportVertexID() : TArrayView<int32>();
275 Цикл — for (int32 NewVertexIndex = 0; NewVertexIndex < NumSimVertices; ++NewVertexIndex)
277   Объявляет — const int32 LocalVertex2D = OrigNumVertices[0] + NewVertexIndex;
278   Объявляет — const int32 GlobalVertex2D = LocalVertex2D + BaseVertex2DIndex;
279   Объявляет — const int32 Vertex3D = OrigNumVertices[1] + NewVertexIndex;
280   Записывает в SimVertex3DLookup[LocalVertex2D] значение Vertex3D
281   Вызывает SimVertex2DLookup[Vertex3D].Init(GlobalVertex2D, 1)
282   Если (bSetImportVertexID)
284     Записывает в SimImportVertexID[LocalVertex2D] значение INDEX_NONE
288 Возвращает OrigNumVertices
```

<a id="sym-114055"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimVertices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 291 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimVertices2D(int32 InNumSimVertices)
```

AST · строки 291–296

```
293 Объявляет — const int32 NumSimVertices = GetNumSimVertices2D();
294 Вызывает check(InNumSimVertices >= NumSimVertices)
295 Вызывает SetNumSimVertices2D(NumSimVertices - InNumSimVertices)
```

<a id="sym-114056"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimVertices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 298 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimVertices2D(const TArray<int32> & SortedDeletionList)
```

AST · строки 298–314

```
300 Объявляет — TArray<int32> GlobalIndexSortedDeletionList;
301 Объявляет — const int32 Offset = GetSimVertices2DOffset();
302 Вызывает GlobalIndexSortedDeletionList.SetNumUninitialized(SortedDeletionList.Num())
303 Цикл — for (int32 Idx = 0; Idx < SortedDeletionList.Num(); ++Idx)
305   Записывает в GlobalIndexSortedDeletionList[Idx] значение SortedDeletionList[Idx] + Offset
308 Вызывает GetClothCollection()->RemoveElements( ClothCollectionGroup::SimVertices2D, GlobalIndexSortedDeletionList, GetClothCollection()->GetSimVertices2DStart(), GetClothCollection()->GetSimVertices2DEnd(), GetElementIndex())
```

<a id="sym-114057"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetNumSimFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 316 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetNumSimFaces(int32 NumSimFaces)
```

AST · строки 316–324

```
318 Вызывает GetClothCollection()->SetNumElements( NumSimFaces, ClothCollectionGroup::SimFaces, GetClothCollection()->GetSimFacesStart(), GetClothCollection()->GetSimFacesEnd(), GetElementIndex())
```

<a id="sym-114058"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetFabricIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 326 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetFabricIndex(const int32 FabricIndex)
```

AST · строки 326–329

```
328 Записывает в GetClothCollection()->GetElements(GetClothCollection()->GetSimPatternFabric())[GetElementIndex()] значение FabricIndex
```

<a id="sym-114059"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimIndices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 331 · function

```
TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimIndices2D()
```

AST · строки 331–338

```
333 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimIndices2D(), GetClothCollection()->GetSimFacesStart(), GetClothCollection()->GetSimFacesEnd(), GetElementIndex())
```

<a id="sym-114060"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 340 · function

```
TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimIndices3D()
```

AST · строки 340–347

```
342 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimIndices3D(), GetClothCollection()->GetSimFacesStart(), GetClothCollection()->GetSimFacesEnd(), GetElementIndex())
```

<a id="sym-114061"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 349 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimFaces(const TArray<int32> & SortedDeletionList)
```

AST · строки 349–365

```
351 Объявляет — TArray<int32> GlobalIndexSortedDeletionList;
352 Объявляет — const int32 Offset = GetSimFacesOffset();
353 Вызывает GlobalIndexSortedDeletionList.SetNumUninitialized(SortedDeletionList.Num())
354 Цикл — for (int32 Idx = 0; Idx < SortedDeletionList.Num(); ++Idx)
356   Записывает в GlobalIndexSortedDeletionList[Idx] значение SortedDeletionList[Idx] + Offset
359 Вызывает GetClothCollection()->RemoveElements( ClothCollectionGroup::SimFaces, GlobalIndexSortedDeletionList, GetClothCollection()->GetSimFacesStart(), GetClothCollection()->GetSimFacesEnd(), GetElementIndex())
```

<a id="sym-114062"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::FCollectionClothSimPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 367 · function

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::FCollectionClothSimPatternFacade(const TSharedRef<FClothCollection> & ClothCollection,int32 InPatternIndex)
```

AST · строки 367–370

```
368 Инициализирует — : FCollectionClothSimPatternConstFacade(ClothCollection, InPatternIndex)
369 Пустое тело функции.
```

<a id="sym-114063"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 372 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetDefaults()
```

AST · строки 372–381

```
374 Объявляет — const int32 ElementIndex = GetElementIndex();
376 Записывает в (*GetClothCollection()->GetSimVertices2DStart())[ElementIndex] значение INDEX_NONE
377 Записывает в (*GetClothCollection()->GetSimVertices2DEnd())[ElementIndex] значение INDEX_NONE
378 Записывает в (*GetClothCollection()->GetSimFacesStart())[ElementIndex] значение INDEX_NONE
379 Записывает в (*GetClothCollection()->GetSimFacesEnd())[ElementIndex] значение INDEX_NONE
380 Записывает в (*GetClothCollection()->GetSimPatternFabric())[ElementIndex] значение INDEX_NONE
```

<a id="sym-114064"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetNumSimVertices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 383 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetNumSimVertices2D(int32 NumSimVertices)
```

AST · строки 383–391

```
385 Вызывает GetClothCollection()->SetNumElements( NumSimVertices, ClothCollectionGroup::SimVertices2D, GetClothCollection()->GetSimVertices2DStart(), GetClothCollection()->GetSimVertices2DEnd(), GetElementIndex())
```

<a id="sym-114065"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimVertex3DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 393 · function

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimVertex3DLookup()
```

AST · строки 393–400

```
395 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSimVertex3DLookup(), GetClothCollection()->GetSimVertices2DStart(), GetClothCollection()->GetSimVertices2DEnd(), GetElementIndex())
```

<a id="sym-114066"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimPatternFacade.cpp, строка 402 · function

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetClothCollection()
```

AST · строки 402–405

```
404 Возвращает StaticCastSharedRef<class FClothCollection>(ConstCastSharedRef<class FConstClothCollection>(ClothCollection))
```

<a id="sym-114067"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::HasSimMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 25 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothGeometryTools::HasSimMesh(const TSharedRef<const FManagedArrayCollection> & ClothCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113602)

Комментарий исходника

```
Return whether at least one pattern of this collection has any faces to simulate.
```

<a id="sym-114068"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::HasRenderMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 28 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothGeometryTools::HasRenderMesh(const TSharedRef<const FManagedArrayCollection> & ClothCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113603)

Комментарий исходника

```
Return whether at least one pattern of this collection has any faces to render.
```

<a id="sym-114069"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::DeleteRenderMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 31 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::DeleteRenderMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113604)

Комментарий исходника

```
Delete the render mesh data.
```

<a id="sym-114070"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::DeleteSimMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 34 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::DeleteSimMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113605)

Комментарий исходника

```
Delete the sim mesh data.
```

<a id="sym-114071"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::DeleteTethers

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 37 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::DeleteTethers(const TSharedRef<FManagedArrayCollection> & ClothCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113606)

Комментарий исходника

```
Remove all tethers.
```

<a id="sym-114072"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::DeleteSelections

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 40 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::DeleteSelections(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName Group=NAME_None)
```

[Разбор связанной реализации](symbols-0114.md#sym-113607)

Комментарий исходника

```
Remove all selections, or the selections from a specific group if specified.
```

<a id="sym-114073"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::CopySimMeshToRenderMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 43 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::CopySimMeshToRenderMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FSoftObjectPath & RenderMaterialPathName,bool bSingleRenderPattern)
```

[Разбор связанной реализации](symbols-0114.md#sym-113608)

Комментарий исходника

```
Turn the sim mesh portion of this ClothCollection into a render mesh.
```

<a id="sym-114074"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ReverseMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 46 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::ReverseMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection,bool bReverseSimMeshNormals,bool bReverseSimMeshWindingOrder,bool bReverseRenderMeshNormals,bool bReverseRenderMeshWindingOrder,const TArray<int32> & SimPatternSelection,const TArray<int32> & RenderPatternSelection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113609)

Комментарий исходника

```
Reverse the mesh normals. Will reverse all normals if pattern selection is empty.
```

<a id="sym-114075"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::RecalculateRenderMeshNormals

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 56 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::RecalculateRenderMeshNormals(const TSharedRef<FManagedArrayCollection> & ClothCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113613)

Комментарий исходника

```
Recalculate the render mesh normals.
```

<a id="sym-114076"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::BindMeshToRootBone

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 63 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::BindMeshToRootBone(const TSharedRef<FManagedArrayCollection> & ClothCollection,bool bBindSimMesh,bool bBindRenderMesh)
```

[Разбор связанной реализации](symbols-0114.md#sym-113615)

Комментарий исходника

```
Set the skinning weights for all of the sim/render vertices in ClothCollection to be bound to the root node.

@param Lods if empty will apply the change to all LODs. Otherwise only LODs specified in the array (if exist) are affected.
```

<a id="sym-114077"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::BuildSimMeshFromDynamicMeshes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 80 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::BuildSimMeshFromDynamicMeshes(const TSharedRef<FManagedArrayCollection> & ClothCollection,const UE::Geometry::FDynamicMesh3 & Mesh2D,const UE::Geometry::FDynamicMesh3 & Mesh3D,int32 PatternIndexLayerId,bool bTransferWeightMaps,bool bTransferSimSkinningData,bool bAppend,TMap<int,int32> & OutDynamicMeshToClothVertexMap)
```

[Разбор связанной реализации](symbols-0114.md#sym-113616)

Комментарий исходника

```
Build (or add to) a ClothCollection Sim Mesh from the given 2D and 3D mesh data. Uses a Polygroup Attribute Layer to specify Pattern topology.

@param ClothCollection					The cloth collection whose sim mesh (2D and 3D) will be modified
@param Mesh2D								Input 2D sim mesh data
@param Mesh3D								Input 3D sim mesh data
@param PatternIndexLayerId				Specifies which PolyGroup layer on Mesh2D contains pattern index per triangle information
@param bTransferWeightMaps				Copy any weight map layers from Mesh2D into the ClothCollection sim mesh
@param bTransferSimSkinningData			Copy any skinning weight data from Mesh2D into the ClothCollection sim mesh
@param bAppend							Whether to add the new mesh data to the existing sim mesh, or crete new sim mesh in the collection
@param OutDynamicMeshToClothVertexMap		(Output) Computed map of vertex indices in the input Meshes to vertex indices in the output ClothCollection
```

<a id="sym-114078"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::BuildSimMeshFromDynamicMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 94 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::BuildSimMeshFromDynamicMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection,const UE::Geometry::FDynamicMesh3 & DynamicMesh,int32 UVChannelIndex,const FVector2f & UVScale,bool bAppend,bool bImportNormals=false,TArray<int32> * OutSim2DToSourceIndex=nullptr)
```

[Разбор связанной реализации](symbols-0114.md#sym-113617)

Комментарий исходника

```
Unwrap and build SimMesh data from a DynamicMesh
Normals are only imported if the DynamicMesh has both a UVOverlay and a NormalOverlay
```

<a id="sym-114079"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::CleanupAndCompactMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 102 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::CleanupAndCompactMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113618)

Комментарий исходника

```
Remove (topologically) degenerate triangles. Remove any vertices that aren't in a triangle. Compact any lookup arrays that contain INDEX_NONEs.
Remove any empty patterns.
```

<a id="sym-114080"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::StripUnusedUserAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 105 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::StripUnusedUserAttributes(const TSharedRef<FManagedArrayCollection> & ClothCollection,bool bStripUnusedSimWeightMaps,const TArray<FName> & ExtraSimWeightMaps,bool bStripUnusedSets,const TArray<FName> & ExtraSets,bool bStripUnusedFaceIntMaps,const TArray<FName> & ExtraFaceIntMaps,bool bStripUnusedRenderWeightMaps,const TArray<FName> & ExtraRenderWeightMaps)
```

[Разбор связанной реализации](symbols-0114.md#sym-113619)

Комментарий исходника

```
Strip maps, sets, etc. that are not referenced by properties from a cloth collection.
```

<a id="sym-114081"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::BuildConnectedSeams

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 111 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::BuildConnectedSeams(const TArray<FIntVector2> & InputStitches,const UE::Geometry::FDynamicMesh3 & Mesh,TArray<TArray<FIntVector2>> & Seams)
```

[Разбор связанной реализации](symbols-0114.md#sym-113622)

Комментарий исходника

```
Find sets of connected stitches for the input stitches given in random order.
Stitch (A, B) is connected to stitch (C, D) if there exist edges {(A, C), (B, D)} *or* {(A, D), (B, C)} in the given DynamicMesh.
```

<a id="sym-114082"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::BuildConnectedSeams2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 120 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::BuildConnectedSeams2D(const TSharedRef<const FManagedArrayCollection> & ClothCollection,int32 SeamIndex,const UE::Geometry::FDynamicMesh3 & Mesh,TArray<TArray<FIntVector2>> & Seams)
```

[Разбор связанной реализации](symbols-0114.md#sym-113624)

Комментарий исходника

```
Find sets of connected stitches for the given seam.
Stitch (A, B) is connected to stitch (C, D) if there exist edges {(A, C), (B, D)} *or* {(A, D), (B, C)} in the given DynamicMesh.
ClothCollection meshes must be manifold.
```

<a id="sym-114083"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::SampleVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 133 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::SampleVertices(const TConstArrayView<FVector3f> VertexPositions,float CullDiameterSq,TSet<int32> & OutVertexSet)
```

[Разбор связанной реализации](symbols-0114.md#sym-113625)

Комментарий исходника

```
Use Poisson disk sampling to get a set of evenly-spaced vertices

@param VertexPositions set of vertex points to sample from
@param CullDiameterSq squared minimum distance between samples
@param OutVertexSet indices of the sampled subset of VertexPositions
```

<a id="sym-114084"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 146 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType(const TSharedRef<const FManagedArrayCollection> & ClothCollection,const FName & SelectionName,const FName & GroupName,bool bSecondarySelection,TSet<int32> & OutSelectionSet)
```

[Разбор связанной реализации](symbols-0114.md#sym-113626)

Комментарий исходника

```
Get a copy of the selection, converting to the desired group if possible.
Currently only conversions between vertex and face components on the same mesh type are supported.
@param ClothCollection to query
@param SelectionName the selection name
@param GroupName the group name
@param bSecondarySelection get the secondary selection
@param OutSelectionSet copy of the selection. Unchanged when function returns false.
@return success (will return false if the selection is not found or conversion is not possible)
```

<a id="sym-114085"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 157 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType(const TSharedRef<const FManagedArrayCollection> & ClothCollection,const FName & SelectionName,const FName & GroupName,TSet<int32> & OutSelectionSet)
```

[Разбор связанной реализации](symbols-0114.md#sym-113630)

Комментарий исходника

```
Get a copy of the selection, converting to the desired group if possible.
Currently only conversions between vertex and face components on the same mesh type are supported.
@param ClothCollection to query
@param SelectionName the selection name
@param GroupName the group name
@param OutSelectionSet copy of the selection. Unchanged when function returns false.
@return success (will return false if the selection is not found or conversion is not possible)
```

<a id="sym-114086"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::SelectAllInGroupType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 162 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::SelectAllInGroupType(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName & SelectionName,const FName & GroupName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113631)

Комментарий исходника

```
Create a selection set that selects all members of a group.
```

<a id="sym-114087"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::TransferWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 167 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::TransferWeightMap(const TConstArrayView<FVector3f> & SourcePositions,const TConstArrayView<FIntVector3> & InSourceIndices,const TConstArrayView<float> & SourceWeights,const TConstArrayView<FVector3f> & TargetPositions,const TConstArrayView<FVector3f> & TargetNormals,const TConstArrayView<FIntVector3> & InTargetIndices,const TArrayView<float> & TargetWeights)
```

[Разбор связанной реализации](symbols-0114.md#sym-113632)

Комментарий исходника

```
Transfer a vertex weight map from a source to target mesh
```

<a id="sym-114088"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::GenerateKinematicVertices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 179 · prototype

```
UE_API TSet<int32> UE::Chaos::ClothAsset::FClothGeometryTools::GenerateKinematicVertices3D(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName & MaxDistanceMap,const FVector2f & MaxDistanceValues,const FName & InputKinematicVertices,float KinematicDistanceThreshold=0.1f)
```

[Разбор связанной реализации](symbols-0114.md#sym-113633)

Комментарий исходника

```
Generate KinematicVertices3D set from the given MaxDistance weight map, MaxDistance values, and any additional kinematic vertices.
```

<a id="sym-114089"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ApplyProxyDeformer

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 184 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::ApplyProxyDeformer(const TSharedRef<FManagedArrayCollection> & ClothCollection,bool bIgnoreSkinningBlend)
```

[Разбор связанной реализации](symbols-0114.md#sym-113634)

Комментарий исходника

```
Update the render mesh by applying the proxy deformer.
```

<a id="sym-114090"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ApplyProxyDeformer

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/ClothGeometryTools.h, строка 185 · prototype

```
UE_API void UE::Chaos::ClothAsset::FClothGeometryTools::ApplyProxyDeformer(FCollectionClothFacade & ClothFacade,bool bIgnoreSkinningBlend,const TConstArrayView<FVector3f> & SimPositions,const TConstArrayView<FVector3f> & SimNormals)
```

[Разбор связанной реализации](symbols-0114.md#sym-113635)

<a id="sym-114091"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FCollectionClothFabricConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 36 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FCollectionClothFabricConstFacade()
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114092"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FCollectionClothFabricConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 38 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FCollectionClothFabricConstFacade(const FCollectionClothFabricConstFacade &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114093"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 39 · prototype

```
FCollectionClothFabricConstFacade & UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::operator =(const FCollectionClothFabricConstFacade &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114094"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FCollectionClothFabricConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 41 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FCollectionClothFabricConstFacade(FCollectionClothFabricConstFacade &&)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114095"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 42 · prototype

```
FCollectionClothFabricConstFacade & UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::operator =(FCollectionClothFabricConstFacade &&)
```

Явное объявление · строки 42–42

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114096"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::~FCollectionClothFabricConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 44 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::~FCollectionClothFabricConstFacade()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114097"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 49 · prototype

```
UE_API UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData(const float WeftValue,const float WarpValue,const float BiasValue)
```

[Разбор связанной реализации](symbols-0114.md#sym-113637)

<a id="sym-114098"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 50 · prototype

```
UE_API UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData(const FVector3f & VectorDatas)
```

[Разбор связанной реализации](symbols-0114.md#sym-113638)

<a id="sym-114099"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 51 · prototype

```
UE_API UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData(const float & FloatDatas)
```

[Разбор связанной реализации](symbols-0114.md#sym-113639)

<a id="sym-114100"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::GetVectorDatas

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 53 · prototype

```
UE_API FVector3f UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::GetVectorDatas() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113640)

<a id="sym-114101"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBendingStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 62 · prototype

```
UE_API FAnisotropicData UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBendingStiffness() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113641)

Комментарий исходника

```
Return the anisotropic bending stiffness
```

<a id="sym-114102"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBucklingRatio

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 65 · prototype

```
UE_API float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBucklingRatio() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113642)

Комментарий исходника

```
Return the buckling ratio
```

<a id="sym-114103"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBucklingStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 68 · prototype

```
UE_API FAnisotropicData UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBucklingStiffness() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113643)

Комментарий исходника

```
Return the anisotropic buckling stiffness
```

<a id="sym-114104"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetStretchStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 71 · prototype

```
UE_API FAnisotropicData UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetStretchStiffness() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113644)

Комментарий исходника

```
Return the anisotropic stretch stiffness
```

<a id="sym-114105"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetDensity

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 74 · prototype

```
UE_API float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetDensity() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113645)

Комментарий исходника

```
Return the fabric density
```

<a id="sym-114106"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetDamping

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 77 · prototype

```
UE_API float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetDamping() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113646)

Комментарий исходника

```
Return the fabric damping
```

<a id="sym-114107"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetFriction

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 80 · prototype

```
UE_API float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetFriction() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113647)

Комментарий исходника

```
Return the fabric friction
```

<a id="sym-114108"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetPressure

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 83 · prototype

```
UE_API float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetPressure() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113648)

Комментарий исходника

```
Return the fabric pressure
```

<a id="sym-114109"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetLayer

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 86 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetLayer() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113649)

Комментарий исходника

```
Return the fabric layer
```

<a id="sym-114110"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetCollisionThickness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 89 · prototype

```
UE_API float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetCollisionThickness() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113650)

Комментарий исходника

```
Return the collision thickness
```

<a id="sym-114111"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 92 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetElementIndex() const
```

AST · строки 92–92

```
92 Возвращает GetBaseElementIndex() + FabricIndex
```

<a id="sym-114112"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FCollectionClothFabricConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 97 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FCollectionClothFabricConstFacade(const TSharedRef<const class FConstClothCollection> & InClothCollection,int32 InFabricIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113651)

<a id="sym-114113"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBaseElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 99 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBaseElementIndex()
```

AST · строки 99–99

```
99 Возвращает 0
```

<a id="sym-114114"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::FCollectionClothFabricFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 116 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFabricFacade::FCollectionClothFabricFacade()
```

Явное объявление · строки 116–116

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114115"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::FCollectionClothFabricFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 118 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFabricFacade::FCollectionClothFabricFacade(const FCollectionClothFabricFacade &)
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114116"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 119 · prototype

```
FCollectionClothFabricFacade & UE::Chaos::ClothAsset::FCollectionClothFabricFacade::operator =(const FCollectionClothFabricFacade &)
```

Явное объявление · строки 119–119

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114117"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::FCollectionClothFabricFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 121 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFabricFacade::FCollectionClothFabricFacade(FCollectionClothFabricFacade &&)
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114118"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 122 · prototype

```
FCollectionClothFabricFacade & UE::Chaos::ClothAsset::FCollectionClothFabricFacade::operator =(FCollectionClothFabricFacade &&)
```

Явное объявление · строки 122–122

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114119"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::~FCollectionClothFabricFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 124 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFabricFacade::~FCollectionClothFabricFacade()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114120"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 127 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize(const FAnisotropicData & BendingStiffness,const float BucklingRatio,const FAnisotropicData & BucklingStiffness,const FAnisotropicData & StretchStiffness,const float Density,const float Friction,const float Damping,const float Pressure,const int32 Layer,const float CollisionThickness)
```

[Разбор связанной реализации](symbols-0114.md#sym-113652)

Комментарий исходника

```
Initialize the cloth fabric with simulation parameters.
```

<a id="sym-114121"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 132 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize(const FCollectionClothFabricConstFacade & OtherFabricFacade)
```

[Разбор связанной реализации](symbols-0114.md#sym-113654)

Комментарий исходника

```
Initialize the cloth fabric with another one.
```

<a id="sym-114122"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 135 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize(const FCollectionClothFabricConstFacade & OtherFabricFacade,const float Pressure,const int32 Layer,const float CollisionThickness)
```

[Разбор связанной реализации](symbols-0114.md#sym-113653)

Комментарий исходника

```
Initialize the cloth fabric from another one and from pattern datas
```

<a id="sym-114123"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::FCollectionClothFabricFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 140 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFabricFacade::FCollectionClothFabricFacade(const TSharedRef<class FClothCollection> & InClothCollection,int32 InFabricIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113655)

<a id="sym-114124"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 143 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothFabricFacade::SetDefaults()
```

[Разбор связанной реализации](symbols-0114.md#sym-113657)

Комментарий исходника

```
Set default values to the fabric properties
```

<a id="sym-114125"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 146 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Reset()
```

[Разбор связанной реализации](symbols-0114.md#sym-113656)

Комментарий исходника

```
Reset the fabric values properties
```

<a id="sym-114126"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFabricFacade.h, строка 149 · prototype

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothFabricFacade::GetClothCollection()
```

[Разбор связанной реализации](symbols-0114.md#sym-113658)

Комментарий исходника

```
Get the non const cloth collection
```

<a id="sym-114127"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 42 · prototype

```
UE_API UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade(const TSharedRef<const FManagedArrayCollection> & ManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113659)

<a id="sym-114128"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 44 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade()
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114129"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 46 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade(const FCollectionClothConstFacade &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114130"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 47 · prototype

```
FCollectionClothConstFacade & UE::Chaos::ClothAsset::FCollectionClothConstFacade::operator =(const FCollectionClothConstFacade &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114131"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 49 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade(FCollectionClothConstFacade &&)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114132"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 50 · prototype

```
FCollectionClothConstFacade & UE::Chaos::ClothAsset::FCollectionClothConstFacade::operator =(FCollectionClothConstFacade &&)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114133"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::~FCollectionClothConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 52 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothConstFacade::~FCollectionClothConstFacade()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114134"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::IsValid

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 55 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::IsValid(EClothCollectionExtendedSchemas OptionalSchemas=EClothCollectionExtendedSchemas::None) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113661)

Комментарий исходника

```
Return whether the facade is defined on the collection.
```

<a id="sym-114135"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidSimulationData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 58 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidSimulationData() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113662)

Комментарий исходника

```
Return whether the facade has a non-empty simulation mesh data.
```

<a id="sym-114136"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidRenderData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 61 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidRenderData() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113663)

Комментарий исходника

```
Return whether the facade has a non-empty sim mesh data.
```

<a id="sym-114137"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 64 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidData() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113664)

Комментарий исходника

```
Return whether the facade has a non-empty sim and render mesh data.
```

<a id="sym-114138"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateTypeHash

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 66 · prototype

```
UE_API uint32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateTypeHash(bool bIncludeWeightMaps,uint32 PreviousHash=0) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113665)

<a id="sym-114139"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateWeightMapTypeHash

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 67 · prototype

```
UE_API uint32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateWeightMapTypeHash(uint32 PreviousHash=0) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113666)

<a id="sym-114140"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateUserDefinedAttributesTypeHash

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 69 · prototype

```
uint32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateUserDefinedAttributesTypeHash(const FName & GroupName,uint32 PreviousHash=0) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113667)

<a id="sym-114141"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetPhysicsAssetSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 73 · prototype

```
UE_API const FSoftObjectPath & UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetPhysicsAssetSoftObjectPathName() const
```

Комментарий исходника

```
Return the physics asset path names used for this collection.
```

<a id="sym-114142"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSkeletalMeshSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 75 · prototype

```
UE_API const FSoftObjectPath & UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSkeletalMeshSoftObjectPathName() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113672)

Комментарий исходника

```
Return the skeleton asset path names used for this collection.
```

<a id="sym-114143"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetPhysicsAssetPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 77 · function

```
const FString & UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetPhysicsAssetPathName() const
```

Границы Ctags · строки 77–81

```
79 Объявляет — static const FString EmptyString;
80 Возвращает EmptyString
```

<a id="sym-114144"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSkeletalMeshPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 83 · function

```
const FString & UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSkeletalMeshPathName() const
```

Границы Ctags · строки 83–87

```
85 Объявляет — static const FString EmptyString;
86 Возвращает EmptyString
```

<a id="sym-114145"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetReferenceBoneName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 89 · prototype

```
UE_API FName UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetReferenceBoneName() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113673)

Комментарий исходника

```
Return the reference bone name used for this collection.
```

<a id="sym-114146"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCopyAllUserAttributesToSimModel

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 90 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCopyAllUserAttributesToSimModel() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113674)

<a id="sym-114147"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasSolverElement

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 94 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasSolverElement() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113675)

Комментарий исходника

```
Return true if the solver group has one element
```

<a id="sym-114148"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverGravity

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 96 · prototype

```
UE_API const FVector3f & UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverGravity() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113676)

Комментарий исходника

```
Return the solver gravity vector used for this collection.
```

<a id="sym-114149"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverAirDamping

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 98 · prototype

```
UE_API float UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverAirDamping() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113677)

Комментарий исходника

```
Return the solver air damping used for this collection.
```

<a id="sym-114150"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverTimeStep

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 100 · prototype

```
UE_API float UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverTimeStep() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113679)

Комментарий исходника

```
Return the solver time step used for this collection.
```

<a id="sym-114151"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverSubSteps

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 102 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverSubSteps() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113678)

Комментарий исходника

```
Return the solver sub steps used for this collection.
```

<a id="sym-114152"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimVertices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 106 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimVertices2D() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113680)

Комментарий исходника

```
Return the total number of 2D simulation vertices for this collection.
```

<a id="sym-114153"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPosition2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 107 · prototype

```
UE_API TConstArrayView<FVector2f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPosition2D() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113681)

<a id="sym-114154"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimVertex3DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 108 · prototype

```
UE_API TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimVertex3DLookup() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113682)

<a id="sym-114155"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimImportVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 109 · prototype

```
UE_API TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimImportVertexID() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113683)

<a id="sym-114156"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimVertices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 113 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimVertices3D() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113684)

Комментарий исходника

```
Return the total number of 3D simulation vertices for this collection.
```

<a id="sym-114157"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 114 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPosition3D() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113685)

<a id="sym-114158"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetPreResizedSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 115 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetPreResizedSimPosition3D() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113686)

<a id="sym-114159"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 116 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimNormal() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113687)

<a id="sym-114160"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 117 · prototype

```
UE_API TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimBoneIndices() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113688)

<a id="sym-114161"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 118 · prototype

```
UE_API TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimBoneWeights() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113689)

<a id="sym-114162"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetTetherKinematicIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 119 · prototype

```
UE_API TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetTetherKinematicIndex() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113690)

<a id="sym-114163"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetTetherReferenceLength

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 120 · prototype

```
UE_API TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetTetherReferenceLength() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113691)

<a id="sym-114164"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimVertex2DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 121 · prototype

```
UE_API TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimVertex2DLookup() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113692)

<a id="sym-114165"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSeamStitchLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 122 · prototype

```
UE_API TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSeamStitchLookup() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113693)

<a id="sym-114166"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 123 · prototype

```
UE_API TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimCustomResizingBlend() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113694)

<a id="sym-114167"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 127 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimFaces() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113695)

Комментарий исходника

```
Return the total number of simulation faces for this collection across all patterns.
```

<a id="sym-114168"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimIndices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 128 · prototype

```
UE_API TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimIndices2D() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113696)

<a id="sym-114169"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 129 · prototype

```
UE_API TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimIndices3D() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113697)

<a id="sym-114170"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 133 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimPatterns() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113698)

Комментарий исходника

```
Return the number of patterns in this collection.
```

<a id="sym-114171"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 135 · prototype

```
UE_API FCollectionClothSimPatternConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPattern(int32 PatternIndex) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113699)

Комментарий исходника

```
Return a pattern facade for the specified pattern index.
```

<a id="sym-114172"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimPatternByVertex2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 137 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimPatternByVertex2D(int32 Vertex2DIndex) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113700)

Комментарий исходника

```
Convenience to find which sim pattern a 2D vertex belongs to
```

<a id="sym-114173"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimPatternByFaceIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 139 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimPatternByFaceIndex(int32 FaceIndex) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113701)

Комментарий исходника

```
Convenience to find which sim pattern a sim face belongs to
```

<a id="sym-114174"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimMorphTargets

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 143 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimMorphTargets() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113702)

Комментарий исходника

```
Return the number of sim morph targets in this collection.
```

<a id="sym-114175"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimMorphTargetIndexByName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 145 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimMorphTargetIndexByName(const FString & MorphTargetName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113703)

Комментарий исходника

```
Lookup sim morph target by name. Returns INDEX_NONE if not found.
```

<a id="sym-114176"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTarget

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 147 · prototype

```
UE_API FCollectionClothSimMorphTargetConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTarget(int32 MorphTargetIndex) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113704)

Комментарий исходника

```
Return a sim morph target facade for the specified morph target index.
```

<a id="sym-114177"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 149 · prototype

```
UE_API TConstArrayView<FString> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetName() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113705)

Комментарий исходника

```
Return a view of all sim morph target names
```

<a id="sym-114178"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimAccessoryMeshes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 153 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimAccessoryMeshes() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113710)

Комментарий исходника

```
Return the number of accessory meshes in this collection.
```

<a id="sym-114179"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimAccessoryMeshIndexByName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 155 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimAccessoryMeshIndexByName(const FName & AccessoryMeshName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113711)

Комментарий исходника

```
Lookup sim accessory mesh by name. Returns INDEX_NONE if not found.
```

<a id="sym-114180"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 157 · prototype

```
UE_API FCollectionClothSimAccessoryMeshConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMesh(int32 MeshIndex) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113712)

Комментарий исходника

```
Return the sim accessory mesh facade for the specified accessor mesh index
```

<a id="sym-114181"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 158 · prototype

```
UE_API TConstArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshName() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113713)

<a id="sym-114182"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshPosition3DAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 159 · prototype

```
UE_API TConstArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshPosition3DAttribute() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113714)

<a id="sym-114183"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshNormalAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 160 · prototype

```
UE_API TConstArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshNormalAttribute() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113715)

<a id="sym-114184"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshBoneIndicesAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 161 · prototype

```
UE_API TConstArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshBoneIndicesAttribute() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113716)

<a id="sym-114185"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshBoneWeightsAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 162 · prototype

```
UE_API TConstArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshBoneWeightsAttribute() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113717)

<a id="sym-114186"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimMorphTargetVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 166 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimMorphTargetVertices() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113706)

Комментарий исходника

```
Return the total number of sim morph target vertices in this collection.
```

<a id="sym-114187"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetPositionDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 168 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetPositionDelta() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113707)

Комментарий исходника

```
Return a view of all sim morph target position deltas
```

<a id="sym-114188"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetTangentZDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 170 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetTangentZDelta() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113708)

Комментарий исходника

```
Return a view of all sim morph target tangent z deltas
```

<a id="sym-114189"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetSimVertex3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 172 · prototype

```
UE_API TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetSimVertex3DIndex() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113709)

Комментарий исходника

```
Return a view of all sim morph target sim vertex 3d indices
```

<a id="sym-114190"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 176 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderPatterns() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113718)

Комментарий исходника

```
Return the number of patterns in this collection.
```

<a id="sym-114191"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 178 · prototype

```
UE_API FCollectionClothRenderPatternConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderPattern(int32 PatternIndex) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113719)

Комментарий исходника

```
Return a pattern facade for the specified pattern index.
```

<a id="sym-114192"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerNumInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 180 · prototype

```
UE_API TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerNumInfluences() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113720)

Комментарий исходника

```
Return a view of all the render deformer number of influences used on this collection across all patterns.
```

<a id="sym-114193"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderMaterialSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 182 · prototype

```
UE_API TConstArrayView<FSoftObjectPath> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderMaterialSoftObjectPathName() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113721)

Комментарий исходника

```
Return a view of all the render materials used on this collection across all patterns.
```

<a id="sym-114194"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindRenderPatternByVertex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 184 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindRenderPatternByVertex(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113722)

Комментарий исходника

```
Convenience to find which render pattern a render vertex belongs to
```

<a id="sym-114195"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindRenderPatternByFaceIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 186 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindRenderPatternByFaceIndex(int32 FaceIndex) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113723)

Комментарий исходника

```
Convenience to find which render pattern a render face belongs to
```

<a id="sym-114196"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderMaterialPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 188 · function

```
TConstArrayView<FString> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderMaterialPathName() const
```

AST · строки 188–191

```
190 Возвращает TConstArrayView<FString>()
```

<a id="sym-114197"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSeams

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 195 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSeams() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113724)

Комментарий исходника

```
Return the number of seams in this collection.
```

<a id="sym-114198"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSeam

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 197 · prototype

```
UE_API FCollectionClothSeamConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSeam(int32 SeamIndex) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113725)

Комментарий исходника

```
Return a seam facade for the specified seam index.
```

<a id="sym-114199"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumFabrics

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 201 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumFabrics() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113726)

Комментарий исходника

```
Return the number of fabrics in this collection.
```

<a id="sym-114200"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetFabric

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 203 · prototype

```
UE_API FCollectionClothFabricConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetFabric(int32 FabricIndex) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113727)

Комментарий исходника

```
Return a fabric facade for the specified fabric index.
```

<a id="sym-114201"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 207 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderVertices() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113728)

Комментарий исходника

```
Return the total number of render vertices for this collection.
```

<a id="sym-114202"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderPosition

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 208 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderPosition() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113729)

<a id="sym-114203"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 209 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderNormal() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113730)

<a id="sym-114204"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderTangentU

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 210 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderTangentU() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113731)

<a id="sym-114205"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderTangentV

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 211 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderTangentV() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113732)

<a id="sym-114206"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderUVs

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 212 · prototype

```
UE_API TConstArrayView<TArray<FVector2f>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderUVs() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113733)

<a id="sym-114207"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderColor

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 213 · prototype

```
UE_API TConstArrayView<FLinearColor> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderColor() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113734)

<a id="sym-114208"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 214 · prototype

```
UE_API TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderBoneIndices() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113735)

<a id="sym-114209"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 215 · prototype

```
UE_API TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderBoneWeights() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113736)

<a id="sym-114210"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerPositionBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 216 · prototype

```
UE_API TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerPositionBaryCoordsAndDist() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113737)

<a id="sym-114211"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerNormalBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 217 · prototype

```
UE_API TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerNormalBaryCoordsAndDist() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113738)

<a id="sym-114212"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerTangentBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 218 · prototype

```
UE_API TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerTangentBaryCoordsAndDist() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113739)

<a id="sym-114213"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 219 · prototype

```
UE_API TConstArrayView<TArray<FIntVector3>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerSimIndices3D() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113740)

<a id="sym-114214"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerWeight

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 220 · prototype

```
UE_API TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerWeight() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113741)

<a id="sym-114215"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerSkinningBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 221 · prototype

```
UE_API TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerSkinningBlend() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113742)

<a id="sym-114216"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 222 · prototype

```
UE_API TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderCustomResizingBlend() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113743)

<a id="sym-114217"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 225 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderFaces() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113744)

Комментарий исходника

```
~ Render Faces Group
```

<a id="sym-114218"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 226 · prototype

```
UE_API TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderIndices() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113745)

<a id="sym-114219"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumCustomResizingRegions

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 229 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumCustomResizingRegions() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113746)

Комментарий исходника

```
~ Custom Resizing Regions Group
```

<a id="sym-114220"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCustomResizingRegionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 230 · prototype

```
UE_API TConstArrayView<FString> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCustomResizingRegionSet() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113747)

<a id="sym-114221"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCustomResizingRegionType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 231 · prototype

```
UE_API TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCustomResizingRegionType() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113748)

<a id="sym-114222"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 235 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasWeightMap(const FName & Name) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113749)

Комментарий исходника

```
Return whether this cloth collection has the specified weight map.
```

<a id="sym-114223"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetWeightMapNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 237 · prototype

```
UE_API TArray<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetWeightMapNames() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113750)

Комментарий исходника

```
Return the name of all user weight maps on this cloth collection.
```

<a id="sym-114224"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 238 · prototype

```
UE_API TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetWeightMap(const FName & Name) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113751)

<a id="sym-114225"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 242 · prototype

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113752)

Комментарий исходника

```
~ Other User-Defined Attributes (not instantiated for bools)
```

<a id="sym-114226"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 244 · prototype

```
TArray<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames(const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-114227"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 246 · prototype

```
TConstArrayView<T> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113761)

<a id="sym-114228"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::IsValidClothCollectionGroupName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 247 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::IsValidClothCollectionGroupName(const FName & GroupName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113766)

<a id="sym-114229"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetValidClothCollectionGroupName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 248 · prototype

```
UE_API TArray<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetValidClothCollectionGroupName()
```

[Разбор связанной реализации](symbols-0114.md#sym-113767)

<a id="sym-114230"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::BuildSimulationMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 250 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothConstFacade::BuildSimulationMesh(TArray<FVector3f> & Positions,TArray<FVector3f> & Normals,TArray<uint32> & Indices,TArray<FVector2f> & PatternsPositions,TArray<uint32> & PatternsIndices,TArray<uint32> & PatternToWeldedIndices,TArray<TArray<int32>> * OptionalWeldedToPatternIndices=nullptr) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113768)

<a id="sym-114231"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 254 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade(const TSharedRef<const class FConstClothCollection> & ClothCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113660)

<a id="sym-114232"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 273 · prototype

```
UE_API UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade(const TSharedRef<FManagedArrayCollection> & ManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113769)

<a id="sym-114233"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 275 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade()
```

Явное объявление · строки 275–275

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114234"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 277 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade(const FCollectionClothFacade &)
```

Явное объявление · строки 277–277

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114235"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 278 · prototype

```
FCollectionClothFacade & UE::Chaos::ClothAsset::FCollectionClothFacade::operator =(const FCollectionClothFacade &)
```

Явное объявление · строки 278–278

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114236"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 280 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade(FCollectionClothFacade &&)
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114237"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 281 · prototype

```
FCollectionClothFacade & UE::Chaos::ClothAsset::FCollectionClothFacade::operator =(FCollectionClothFacade &&)
```

Явное объявление · строки 281–281

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114238"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::~FCollectionClothFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 282 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFacade::~FCollectionClothFacade()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114239"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::DefineSchema

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 285 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::DefineSchema(EClothCollectionExtendedSchemas OptionalSchemas=EClothCollectionExtendedSchemas::None)
```

[Разбор связанной реализации](symbols-0114.md#sym-113771)

Комментарий исходника

```
Create this facade's groups and attributes.
```

<a id="sym-114240"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::PostSerialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 288 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0114.md#sym-113772)

Комментарий исходника

```
Post-Serialize upgrade cloth collection
```

<a id="sym-114241"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 291 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::Reset()
```

[Разбор связанной реализации](symbols-0114.md#sym-113773)

Комментарий исходника

```
Remove all LODs from this cloth.
```

<a id="sym-114242"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 294 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::Initialize(const FCollectionClothConstFacade & Other)
```

[Разбор связанной реализации](symbols-0114.md#sym-113774)

Комментарий исходника

```
Initialize the cloth using another cloth collection.
```

<a id="sym-114243"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::Append

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 297 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::Append(const FCollectionClothConstFacade & Other)
```

[Разбор связанной реализации](symbols-0114.md#sym-113775)

Комментарий исходника

```
Append data from another cloth collection.
```

<a id="sym-114244"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::InitializeCookedOnly

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 300 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::InitializeCookedOnly(const FCollectionClothConstFacade & Other)
```

[Разбор связанной реализации](symbols-0114.md#sym-113776)

Комментарий исходника

```
Copy only data that is not stripped on cook
```

<a id="sym-114245"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetPhysicsAssetSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 304 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetPhysicsAssetSoftObjectPathName(const FSoftObjectPath & PathName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113777)

Комментарий исходника

```
Set the physics asset path name.
```

<a id="sym-114246"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetSkeletalMeshSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 306 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetSkeletalMeshSoftObjectPathName(const FSoftObjectPath & PathName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113778)

Комментарий исходника

```
Set the skeletal mesh asset path name and the reference skeleton that will be used with this asset.
```

<a id="sym-114247"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetPhysicsAssetPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 308 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetPhysicsAssetPathName(const FString & PathName)
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-114248"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetSkeletalMeshPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 310 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetSkeletalMeshPathName(const FString & PathName)
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-114249"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetReferenceBoneName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 312 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetReferenceBoneName(const FName & BoneName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113779)

Комментарий исходника

```
Set the reference bone name for this asset.
```

<a id="sym-114250"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetCopyAllUserAttributesToSimModel

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 314 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetCopyAllUserAttributesToSimModel(bool bValue)
```

[Разбор связанной реализации](symbols-0114.md#sym-113780)

Комментарий исходника

```
Set whether all attributes should be copied to the FChaosClothSimulationModel (else legacy behavior of skipping unused sets and face int maps will be followed).
```

<a id="sym-114251"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverGravity

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 318 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverGravity(const FVector3f & SolverGravity)
```

[Разбор связанной реализации](symbols-0114.md#sym-113781)

Комментарий исходника

```
Set the solver gravity
```

<a id="sym-114252"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverAirDamping

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 320 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverAirDamping(const float SolverAirDamping)
```

[Разбор связанной реализации](symbols-0114.md#sym-113782)

Комментарий исходника

```
Set the solver air damping
```

<a id="sym-114253"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverTimeStep

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 322 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverTimeStep(const float SolverTimeStep)
```

[Разбор связанной реализации](symbols-0114.md#sym-113783)

Комментарий исходника

```
Set the solver time step
```

<a id="sym-114254"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverSubSteps

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 324 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverSubSteps(const int32 SolverSubSteps)
```

[Разбор связанной реализации](symbols-0114.md#sym-113784)

Комментарий исходника

```
Set the solver substeps
```

<a id="sym-114255"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPosition2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 328 · prototype

```
UE_API TArrayView<FVector2f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPosition2D()
```

[Разбор связанной реализации](symbols-0114.md#sym-113785)

Комментарий исходника

```
SetNumSimVertices2D per pattern within pattern facade.
```

<a id="sym-114256"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimImportVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 329 · prototype

```
UE_API TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimImportVertexID()
```

[Разбор связанной реализации](symbols-0114.md#sym-113787)

<a id="sym-114257"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 332 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPosition3D()
```

[Разбор связанной реализации](symbols-0114.md#sym-113788)

Комментарий исходника

```
~ Pattern Sim Vertices 3D Group
```

<a id="sym-114258"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetPreResizedSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 333 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetPreResizedSimPosition3D()
```

[Разбор связанной реализации](symbols-0114.md#sym-113789)

<a id="sym-114259"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 334 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimNormal()
```

[Разбор связанной реализации](symbols-0114.md#sym-113790)

<a id="sym-114260"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 335 · prototype

```
UE_API TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimBoneIndices()
```

[Разбор связанной реализации](symbols-0114.md#sym-113791)

<a id="sym-114261"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 336 · prototype

```
UE_API TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimBoneWeights()
```

[Разбор связанной реализации](symbols-0114.md#sym-113792)

<a id="sym-114262"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetTetherKinematicIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 337 · prototype

```
UE_API TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetTetherKinematicIndex()
```

[Разбор связанной реализации](symbols-0114.md#sym-113793)

<a id="sym-114263"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetTetherReferenceLength

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 338 · prototype

```
UE_API TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetTetherReferenceLength()
```

[Разбор связанной реализации](symbols-0114.md#sym-113794)

<a id="sym-114264"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 339 · prototype

```
UE_API TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimCustomResizingBlend()
```

[Разбор связанной реализации](symbols-0114.md#sym-113795)

<a id="sym-114265"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimVertices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 342 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimVertices3D(int32 NumSimVertices)
```

[Разбор связанной реализации](symbols-0114.md#sym-113798)

Комментарий исходника

```
This will remove the 3D vertices, but the associated seams and 2D vertices will still exist, and point to INDEX_NONE
```

<a id="sym-114266"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveAllSimVertices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 343 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveAllSimVertices3D()
```

AST · строки 343–343

```
343 Вызывает RemoveSimVertices3D(GetNumSimVertices3D())
```

<a id="sym-114267"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimVertices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 344 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimVertices3D(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0114.md#sym-113799)

<a id="sym-114268"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSimVertex2DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 346 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSimVertex2DLookup()
```

[Разбор связанной реализации](symbols-0114.md#sym-113800)

Комментарий исходника

```
Compact SimVertex2DLookup to remove any references to INDEX_NONE that may have been created by deleting 2D vertices.
```

<a id="sym-114269"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSeamStitchLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 348 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSeamStitchLookup()
```

[Разбор связанной реализации](symbols-0114.md#sym-113801)

Комментарий исходника

```
Compact SeamStitchLookup to remove any references to INDEX_NONE that may have been created by deleting stitches.
```

<a id="sym-114270"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimIndices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 352 · prototype

```
UE_API TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimIndices2D()
```

[Разбор связанной реализации](symbols-0114.md#sym-113802)

Комментарий исходника

```
SetNumSimFaces per pattern within pattern facade.
```

<a id="sym-114271"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 353 · prototype

```
UE_API TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimIndices3D()
```

[Разбор связанной реализации](symbols-0114.md#sym-113803)

<a id="sym-114272"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 357 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimPatterns(int32 NumPatterns)
```

[Разбор связанной реализации](symbols-0114.md#sym-113804)

Комментарий исходника

```
Set the new number of patterns to this cloth LOD.
```

<a id="sym-114273"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 359 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimPattern()
```

[Разбор связанной реализации](symbols-0114.md#sym-113805)

Комментарий исходника

```
Add a new pattern to this cloth LOD and return its index in the LOD pattern list.
```

<a id="sym-114274"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 361 · prototype

```
UE_API FCollectionClothSimPatternFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPattern(int32 PatternIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113806)

Комментарий исходника

```
Return a pattern facade for the specified pattern index.
```

<a id="sym-114275"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetSimPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 363 · function

```
FCollectionClothSimPatternFacade UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetSimPattern()
```

AST · строки 363–363

```
363 Возвращает GetSimPattern(AddSimPattern())
```

<a id="sym-114276"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 365 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimPatterns(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0114.md#sym-113807)

Комментарий исходника

```
Remove a sorted list of sim patterns.
```

<a id="sym-114277"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimMorphTargets

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 369 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimMorphTargets(int32 NumMorphTargets,bool bCookedOnly=false)
```

[Разбор связанной реализации](symbols-0114.md#sym-113808)

Комментарий исходника

```
Set the new number of sim morph targets to this cloth.
```

<a id="sym-114278"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimMorphTarget

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 371 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimMorphTarget()
```

[Разбор связанной реализации](symbols-0114.md#sym-113809)

Комментарий исходника

```
Add a sim morph target to this cloth and return its index in the sim morph target pattern list
```

<a id="sym-114279"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTarget

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 373 · prototype

```
UE_API FCollectionClothSimMorphTargetFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTarget(int32 MorphTargetIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113810)

Комментарий исходника

```
Return a sim morph target facade for the specified morph target index.
```

<a id="sym-114280"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetSimMorphTarget

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 375 · function

```
FCollectionClothSimMorphTargetFacade UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetSimMorphTarget()
```

AST · строки 375–375

```
375 Возвращает GetSimMorphTarget(AddSimMorphTarget())
```

<a id="sym-114281"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimMorphTargets

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 377 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimMorphTargets(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0114.md#sym-113811)

Комментарий исходника

```
Remove a sorted list of sim morph targets.
```

<a id="sym-114282"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSimMorphTargets

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 379 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSimMorphTargets()
```

[Разбор связанной реализации](symbols-0114.md#sym-113812)

Комментарий исходника

```
Remove all morph target vertices with invalid indices. This will also remove any morph targets that are empty.
```

<a id="sym-114283"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetPositionDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 383 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetPositionDelta()
```

[Разбор связанной реализации](symbols-0114.md#sym-113813)

Комментарий исходника

```
Return a view of all sim morph target position deltas
```

<a id="sym-114284"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetTangentZDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 385 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetTangentZDelta()
```

[Разбор связанной реализации](symbols-0114.md#sym-113814)

Комментарий исходника

```
Return a view of all sim morph target tangent z deltas
```

<a id="sym-114285"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetSimVertex3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 387 · prototype

```
UE_API TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetSimVertex3DIndex()
```

[Разбор связанной реализации](symbols-0114.md#sym-113815)

Комментарий исходника

```
Return a view of all sim morph target sim vertex 3d indices
```

<a id="sym-114286"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimMorphTargetVertices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 389 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimMorphTargetVertices3D(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0114.md#sym-113816)

Комментарий исходника

```
Remove a sorted list of sim morph target vertices.
```

<a id="sym-114287"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimAccessoryMeshes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 393 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimAccessoryMeshes(int32 NumMeshes,bool bCookedOnly=false)
```

[Разбор связанной реализации](symbols-0114.md#sym-113817)

Комментарий исходника

```
Set the new number of accessory meshes to this cloth.
```

<a id="sym-114288"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 395 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimAccessoryMesh()
```

[Разбор связанной реализации](symbols-0114.md#sym-113818)

Комментарий исходника

```
Add a new accessory mesh to this cloth and return its index in the accessory mesh list.
```

<a id="sym-114289"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 397 · prototype

```
UE_API FCollectionClothSimAccessoryMeshFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMesh(int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113819)

Комментарий исходника

```
Return an accessory mesh facade for the specified accessory mesh index.
```

<a id="sym-114290"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetSimAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 399 · function

```
FCollectionClothSimAccessoryMeshFacade UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetSimAccessoryMesh()
```

AST · строки 399–399

```
399 Возвращает GetSimAccessoryMesh(AddSimAccessoryMesh())
```

<a id="sym-114291"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimAccessoryMeshes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 401 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimAccessoryMeshes(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0114.md#sym-113820)

Комментарий исходника

```
Remove a sorted list of accessory meshes.
```

<a id="sym-114292"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 402 · prototype

```
UE_API TArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshName()
```

[Разбор связанной реализации](symbols-0114.md#sym-113821)

<a id="sym-114293"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshPosition3DAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 403 · prototype

```
UE_API TArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshPosition3DAttribute()
```

[Разбор связанной реализации](symbols-0114.md#sym-113822)

<a id="sym-114294"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshNormalAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 404 · prototype

```
UE_API TArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshNormalAttribute()
```

[Разбор связанной реализации](symbols-0114.md#sym-113823)

<a id="sym-114295"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshBoneIndicesAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 405 · prototype

```
UE_API TArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshBoneIndicesAttribute()
```

[Разбор связанной реализации](symbols-0114.md#sym-113824)

<a id="sym-114296"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshBoneWeightsAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 406 · prototype

```
UE_API TArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshBoneWeightsAttribute()
```

[Разбор связанной реализации](symbols-0114.md#sym-113825)

<a id="sym-114297"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumRenderPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 410 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumRenderPatterns(int32 NumPatterns)
```

[Разбор связанной реализации](symbols-0114.md#sym-113826)

Комментарий исходника

```
Set the new number of patterns to this cloth LOD.
```

<a id="sym-114298"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddRenderPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 412 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddRenderPattern()
```

[Разбор связанной реализации](symbols-0114.md#sym-113827)

Комментарий исходника

```
Add a new pattern to this cloth LOD and return its index in the LOD pattern list.
```

<a id="sym-114299"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 414 · prototype

```
UE_API FCollectionClothRenderPatternFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderPattern(int32 PatternIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113828)

Комментарий исходника

```
Return a pattern facade for the specified pattern index.
```

<a id="sym-114300"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetRenderPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 416 · function

```
FCollectionClothRenderPatternFacade UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetRenderPattern()
```

AST · строки 416–416

```
416 Возвращает GetRenderPattern(AddRenderPattern())
```

<a id="sym-114301"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveRenderPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 418 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveRenderPatterns(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0114.md#sym-113829)

Комментарий исходника

```
Remove a sorted list of render patterns.
```

<a id="sym-114302"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerNumInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 420 · prototype

```
UE_API TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerNumInfluences()
```

[Разбор связанной реализации](symbols-0114.md#sym-113830)

Комментарий исходника

```
Return a view of all the render deformer number of influences used on this collection across all patterns.
```

<a id="sym-114303"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderMaterialSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 422 · prototype

```
UE_API TArrayView<FSoftObjectPath> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderMaterialSoftObjectPathName()
```

[Разбор связанной реализации](symbols-0114.md#sym-113831)

Комментарий исходника

```
Return a view of all the render materials used on this collection across all patterns.
```

<a id="sym-114304"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderMaterialPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 424 · function

```
TArrayView<FString> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderMaterialPathName()
```

AST · строки 424–427

```
426 Возвращает TArrayView<FString>()
```

<a id="sym-114305"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSeams

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 431 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSeams(int32 NumSeams)
```

[Разбор связанной реализации](symbols-0114.md#sym-113832)

Комментарий исходника

```
Set the new number of seams to this cloth.
```

<a id="sym-114306"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddSeam

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 433 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddSeam()
```

[Разбор связанной реализации](symbols-0114.md#sym-113833)

Комментарий исходника

```
Add a new seam to this cloth and return its index in the seam list.
```

<a id="sym-114307"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSeam

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 435 · prototype

```
UE_API FCollectionClothSeamFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetSeam(int32 SeamIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113834)

Комментарий исходника

```
Return a seam facade for the specified seam index.
```

<a id="sym-114308"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetSeam

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 437 · function

```
FCollectionClothSeamFacade UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetSeam()
```

AST · строки 437–437

```
437 Возвращает GetSeam(AddSeam())
```

<a id="sym-114309"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSeams

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 439 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSeams(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0114.md#sym-113835)

Комментарий исходника

```
Remove a sorted list of seams.
```

<a id="sym-114310"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumFabrics

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 443 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumFabrics(int32 NumFabrics)
```

[Разбор связанной реализации](symbols-0114.md#sym-113836)

Комментарий исходника

```
Set the new number of fabrics to this cloth.
```

<a id="sym-114311"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddFabric

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 445 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddFabric()
```

[Разбор связанной реализации](symbols-0114.md#sym-113837)

Комментарий исходника

```
Add a new fabric to this cloth and return its index in the fabric list.
```

<a id="sym-114312"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetFabric

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 447 · prototype

```
UE_API FCollectionClothFabricFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetFabric(int32 FabricIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113838)

Комментарий исходника

```
Return a fabric facade for the specified fabric index.
```

<a id="sym-114313"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetFabric

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 449 · function

```
FCollectionClothFabricFacade UE::Chaos::ClothAsset::FCollectionClothFacade::AddGetFabric()
```

AST · строки 449–449

```
449 Возвращает GetFabric(AddFabric())
```

<a id="sym-114314"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveFabrics

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 451 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveFabrics(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0114.md#sym-113839)

Комментарий исходника

```
Remove a sorted list of fabrics.
```

<a id="sym-114315"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderPosition

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 455 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderPosition()
```

[Разбор связанной реализации](symbols-0114.md#sym-113840)

Комментарий исходника

```
SetNumRenderVertices per pattern within pattern facade.
```

<a id="sym-114316"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 456 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderNormal()
```

[Разбор связанной реализации](symbols-0114.md#sym-113841)

<a id="sym-114317"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderTangentU

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 457 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderTangentU()
```

[Разбор связанной реализации](symbols-0114.md#sym-113842)

<a id="sym-114318"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderTangentV

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 458 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderTangentV()
```

[Разбор связанной реализации](symbols-0114.md#sym-113843)

<a id="sym-114319"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderUVs

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 459 · prototype

```
UE_API TArrayView<TArray<FVector2f>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderUVs()
```

[Разбор связанной реализации](symbols-0114.md#sym-113844)

<a id="sym-114320"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderColor

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 460 · prototype

```
UE_API TArrayView<FLinearColor> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderColor()
```

[Разбор связанной реализации](symbols-0114.md#sym-113845)

<a id="sym-114321"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 461 · prototype

```
UE_API TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderBoneIndices()
```

[Разбор связанной реализации](symbols-0114.md#sym-113846)

<a id="sym-114322"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 462 · prototype

```
UE_API TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderBoneWeights()
```

[Разбор связанной реализации](symbols-0114.md#sym-113847)

<a id="sym-114323"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerPositionBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 463 · prototype

```
UE_API TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerPositionBaryCoordsAndDist()
```

[Разбор связанной реализации](symbols-0114.md#sym-113848)

<a id="sym-114324"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerNormalBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 464 · prototype

```
UE_API TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerNormalBaryCoordsAndDist()
```

[Разбор связанной реализации](symbols-0114.md#sym-113849)

<a id="sym-114325"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerTangentBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 465 · prototype

```
UE_API TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerTangentBaryCoordsAndDist()
```

[Разбор связанной реализации](symbols-0114.md#sym-113850)

<a id="sym-114326"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 466 · prototype

```
UE_API TArrayView<TArray<FIntVector3>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerSimIndices3D()
```

[Разбор связанной реализации](symbols-0114.md#sym-113851)

<a id="sym-114327"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerWeight

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 467 · prototype

```
UE_API TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerWeight()
```

[Разбор связанной реализации](symbols-0114.md#sym-113852)

<a id="sym-114328"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerSkinningBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 468 · prototype

```
UE_API TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerSkinningBlend()
```

[Разбор связанной реализации](symbols-0114.md#sym-113853)

<a id="sym-114329"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 469 · prototype

```
UE_API TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderCustomResizingBlend()
```

[Разбор связанной реализации](symbols-0114.md#sym-113854)

<a id="sym-114330"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 473 · prototype

```
UE_API TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderIndices()
```

[Разбор связанной реализации](symbols-0114.md#sym-113855)

Комментарий исходника

```
SetNumRenderFaces per pattern within pattern facade.
```

<a id="sym-114331"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumCustomResizingRegions

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 476 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumCustomResizingRegions(int32 NumGroups)
```

[Разбор связанной реализации](symbols-0114.md#sym-113856)

Комментарий исходника

```
~ Custom Resizing Regions Group
```

<a id="sym-114332"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetCustomResizingRegionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 477 · prototype

```
UE_API TArrayView<FString> UE::Chaos::ClothAsset::FCollectionClothFacade::GetCustomResizingRegionSet()
```

[Разбор связанной реализации](symbols-0114.md#sym-113857)

<a id="sym-114333"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetCustomResizingRegionType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 478 · prototype

```
UE_API TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothFacade::GetCustomResizingRegionType()
```

[Разбор связанной реализации](symbols-0114.md#sym-113858)

<a id="sym-114334"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 482 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::AddWeightMap(const FName & Name)
```

[Разбор связанной реализации](symbols-0114.md#sym-113859)

Комментарий исходника

```
Add a new weight map to this cloth. Access is then done per pattern.
```

<a id="sym-114335"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 484 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveWeightMap(const FName & Name)
```

[Разбор связанной реализации](symbols-0114.md#sym-113860)

Комментарий исходника

```
Remove a weight map from this cloth.
```

<a id="sym-114336"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 485 · prototype

```
UE_API TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothFacade::GetWeightMap(const FName & Name)
```

[Разбор связанной реализации](symbols-0114.md#sym-113861)

<a id="sym-114337"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 490 · prototype

```
bool UE::Chaos::ClothAsset::FCollectionClothFacade::AddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency=NAME_None)
```

[Разбор связанной реализации](symbols-0114.md#sym-113862)

Комментарий исходника

```
GroupName must be an existing group as defined in ClothCollectionGroup. Returns success
```

<a id="sym-114338"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 491 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

Реализация для этой записи пока не установлена.

<a id="sym-114339"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 493 · prototype

```
TArrayView<T> UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113867)

<a id="sym-114340"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 497 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetDefaults()
```

[Разбор связанной реализации](symbols-0114.md#sym-113872)

<a id="sym-114341"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 499 · prototype

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothFacade::GetClothCollection()
```

[Разбор связанной реализации](symbols-0114.md#sym-113873)

<a id="sym-114342"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 505 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade(const TSharedRef<class FClothCollection> & InClothCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113770)

<a id="sym-114343"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimVertex3DLookupPrivate

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 509 · prototype

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimVertex3DLookupPrivate()
```

[Разбор связанной реализации](symbols-0114.md#sym-113786)

Комментарий исходника

```
These methods are private because they're managed by the FCollectionClothSeamFacade.
~ Sim Vertices 2D Group
```

<a id="sym-114344"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSeamStitchLookupPrivate

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 512 · prototype

```
TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSeamStitchLookupPrivate()
```

[Разбор связанной реализации](symbols-0114.md#sym-113796)

Комментарий исходника

```
~ Sim Vertices 3D Group
```

<a id="sym-114345"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimVertex2DLookupPrivate

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothFacade.h, строка 513 · prototype

```
TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimVertex2DLookupPrivate()
```

[Разбор связанной реализации](symbols-0114.md#sym-113797)

<a id="sym-114346"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::FCollectionClothRenderPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 21 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::FCollectionClothRenderPatternConstFacade()
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114347"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::FCollectionClothRenderPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 23 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::FCollectionClothRenderPatternConstFacade(const FCollectionClothRenderPatternConstFacade &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114348"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 24 · prototype

```
FCollectionClothRenderPatternConstFacade & UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::operator =(const FCollectionClothRenderPatternConstFacade &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114349"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::FCollectionClothRenderPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 26 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::FCollectionClothRenderPatternConstFacade(FCollectionClothRenderPatternConstFacade &&)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114350"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 27 · prototype

```
FCollectionClothRenderPatternConstFacade & UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::operator =(FCollectionClothRenderPatternConstFacade &&)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114351"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::~FCollectionClothRenderPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 29 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::~FCollectionClothRenderPatternConstFacade()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114352"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerNumInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 32 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerNumInfluences() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113874)

Комментарий исходника

```
Return the render deformer number of influences for this pattern.
```

<a id="sym-114353"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderMaterialSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 34 · prototype

```
UE_API const FSoftObjectPath & UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderMaterialSoftObjectPathName() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113875)

Комментарий исходника

```
Return the render material for this pattern.
```

<a id="sym-114354"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderMaterialPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 36 · function

```
const FString & UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderMaterialPathName() const
```

Границы Ctags · строки 36–40

```
38 Объявляет — static const FString EmptyString;
39 Возвращает EmptyString
```

<a id="sym-114355"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetNumRenderVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 45 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetNumRenderVertices() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113876)

Комментарий исходника

```
Return the total number of render vertices for this pattern.
```

<a id="sym-114356"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderVerticesOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 47 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderVerticesOffset() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113877)

Комментарий исходника

```
Return the render vertices offset for this pattern in the render vertices for the collection.
```

<a id="sym-114357"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderPosition

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 48 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderPosition() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113878)

<a id="sym-114358"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 49 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderNormal() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113879)

<a id="sym-114359"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderTangentU

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 50 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderTangentU() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113880)

<a id="sym-114360"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderTangentV

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 51 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderTangentV() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113881)

<a id="sym-114361"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderUVs

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 52 · prototype

```
UE_API TConstArrayView<TArray<FVector2f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderUVs() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113882)

<a id="sym-114362"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderColor

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 53 · prototype

```
UE_API TConstArrayView<FLinearColor> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderColor() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113883)

<a id="sym-114363"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 54 · prototype

```
UE_API TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderBoneIndices() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113884)

<a id="sym-114364"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 55 · prototype

```
UE_API TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderBoneWeights() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113885)

<a id="sym-114365"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerPositionBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 56 · prototype

```
UE_API TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerPositionBaryCoordsAndDist() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113886)

<a id="sym-114366"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerNormalBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 57 · prototype

```
UE_API TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerNormalBaryCoordsAndDist() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113887)

<a id="sym-114367"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerTangentBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 58 · prototype

```
UE_API TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerTangentBaryCoordsAndDist() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113888)

<a id="sym-114368"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 59 · prototype

```
UE_API TConstArrayView<TArray<FIntVector3>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerSimIndices3D() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113889)

<a id="sym-114369"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerWeight

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 60 · prototype

```
UE_API TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerWeight() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113890)

<a id="sym-114370"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerSkinningBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 61 · prototype

```
UE_API TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerSkinningBlend() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113891)

<a id="sym-114371"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 62 · prototype

```
UE_API TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderCustomResizingBlend() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113892)

<a id="sym-114372"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetNumRenderFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 66 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetNumRenderFaces() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113893)

Комментарий исходника

```
~ Render Faces Group
Note: RenderIndices points to the collection arrays, not the pattern arrays
```

<a id="sym-114373"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderFacesOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 68 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderFacesOffset() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113894)

Комментарий исходника

```
Return the render faces offset for this pattern in the render faces
```

<a id="sym-114374"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 69 · prototype

```
UE_API TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderIndices() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113895)

<a id="sym-114375"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::IsEmpty

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 71 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::IsEmpty() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113896)

<a id="sym-114376"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetPatternIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 74 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetPatternIndex() const
```

AST · строки 74–74

```
74 Возвращает PatternIndex
```

<a id="sym-114377"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::FCollectionClothRenderPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 79 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::FCollectionClothRenderPatternConstFacade(const TSharedRef<const class FConstClothCollection> & InClothCollection,int32 InPatternIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113897)

<a id="sym-114378"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetBaseElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 81 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetBaseElementIndex()
```

AST · строки 81–81

```
81 Возвращает 0
```

<a id="sym-114379"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 82 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetElementIndex() const
```

AST · строки 82–82

```
82 Возвращает GetBaseElementIndex() + PatternIndex
```

<a id="sym-114380"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::FCollectionClothRenderPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 96 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::FCollectionClothRenderPatternFacade()
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114381"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::FCollectionClothRenderPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 98 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::FCollectionClothRenderPatternFacade(const FCollectionClothRenderPatternFacade &)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114382"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 99 · prototype

```
FCollectionClothRenderPatternFacade & UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::operator =(const FCollectionClothRenderPatternFacade &)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114383"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::FCollectionClothRenderPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 101 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::FCollectionClothRenderPatternFacade(FCollectionClothRenderPatternFacade &&)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114384"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 102 · prototype

```
FCollectionClothRenderPatternFacade & UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::operator =(FCollectionClothRenderPatternFacade &&)
```

Явное объявление · строки 102–102

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114385"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::~FCollectionClothRenderPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 104 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::~FCollectionClothRenderPatternFacade()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114386"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 107 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::Reset()
```

[Разбор связанной реализации](symbols-0114.md#sym-113898)

Комментарий исходника

```
Remove all geometry from this cloth pattern.
```

<a id="sym-114387"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 110 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::Initialize(const FCollectionClothRenderPatternConstFacade & Other,int32 SimVertex3DOffset)
```

[Разбор связанной реализации](symbols-0114.md#sym-113899)

Комментарий исходника

```
Initialize from another render pattern. Assumes all indices match between source and target.
```

<a id="sym-114388"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 114 · function

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::Initialize(const FCollectionClothRenderPatternConstFacade & Other)
```

Передаёт управление Initialize с аргументами Other, 0. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает Initialize(Other, 0)
```

<a id="sym-114389"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetRenderDeformerNumInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 117 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetRenderDeformerNumInfluences(int32 NumInfluences)
```

[Разбор связанной реализации](symbols-0114.md#sym-113900)

Комментарий исходника

```
Set the render deformer number of influences for this pattern.
```

<a id="sym-114390"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetRenderMaterialSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 119 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetRenderMaterialSoftObjectPathName(const FSoftObjectPath & PathName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113901)

Комментарий исходника

```
Set the render material for this pattern.
```

<a id="sym-114391"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetRenderMaterialPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 121 · function

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetRenderMaterialPathName(const FString & PathName)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-114392"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetNumRenderVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 126 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetNumRenderVertices(int32 NumRenderVertices)
```

[Разбор связанной реализации](symbols-0114.md#sym-113902)

Комментарий исходника

```
Grow or shrink the space reserved for render vertices for this pattern within the cloth collection and return its start index.
```

<a id="sym-114393"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::RemoveRenderVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 127 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::RemoveRenderVertices(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0114.md#sym-113903)

<a id="sym-114394"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderPosition

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 128 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderPosition()
```

[Разбор связанной реализации](symbols-0114.md#sym-113904)

<a id="sym-114395"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 129 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderNormal()
```

[Разбор связанной реализации](symbols-0114.md#sym-113905)

<a id="sym-114396"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderTangentU

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 130 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderTangentU()
```

[Разбор связанной реализации](symbols-0114.md#sym-113906)

<a id="sym-114397"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderTangentV

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 131 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderTangentV()
```

[Разбор связанной реализации](symbols-0114.md#sym-113907)

<a id="sym-114398"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderUVs

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 132 · prototype

```
UE_API TArrayView<TArray<FVector2f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderUVs()
```

[Разбор связанной реализации](symbols-0114.md#sym-113908)

<a id="sym-114399"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderColor

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 133 · prototype

```
UE_API TArrayView<FLinearColor> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderColor()
```

[Разбор связанной реализации](symbols-0114.md#sym-113909)

<a id="sym-114400"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 134 · prototype

```
UE_API TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderBoneIndices()
```

[Разбор связанной реализации](symbols-0114.md#sym-113910)

<a id="sym-114401"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 135 · prototype

```
UE_API TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderBoneWeights()
```

[Разбор связанной реализации](symbols-0114.md#sym-113911)

<a id="sym-114402"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerPositionBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 136 · prototype

```
UE_API TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerPositionBaryCoordsAndDist()
```

[Разбор связанной реализации](symbols-0114.md#sym-113912)

<a id="sym-114403"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerNormalBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 137 · prototype

```
UE_API TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerNormalBaryCoordsAndDist()
```

[Разбор связанной реализации](symbols-0114.md#sym-113913)

<a id="sym-114404"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerTangentBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 138 · prototype

```
UE_API TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerTangentBaryCoordsAndDist()
```

[Разбор связанной реализации](symbols-0114.md#sym-113914)

<a id="sym-114405"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 139 · prototype

```
UE_API TArrayView<TArray<FIntVector3>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerSimIndices3D()
```

[Разбор связанной реализации](symbols-0114.md#sym-113915)

<a id="sym-114406"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerWeight

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 140 · prototype

```
UE_API TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerWeight()
```

[Разбор связанной реализации](symbols-0114.md#sym-113916)

<a id="sym-114407"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerSkinningBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 141 · prototype

```
UE_API TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerSkinningBlend()
```

[Разбор связанной реализации](symbols-0114.md#sym-113917)

<a id="sym-114408"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 142 · prototype

```
UE_API TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderCustomResizingBlend()
```

[Разбор связанной реализации](symbols-0114.md#sym-113918)

<a id="sym-114409"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetNumRenderFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 146 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetNumRenderFaces(int32 NumRenderFaces)
```

[Разбор связанной реализации](symbols-0114.md#sym-113919)

Комментарий исходника

```
Grow or shrink the space reserved for render faces for this pattern within the cloth collection and return its start index.
```

<a id="sym-114410"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::RemoveRenderFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 147 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::RemoveRenderFaces(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0114.md#sym-113920)

<a id="sym-114411"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 148 · prototype

```
UE_API TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderIndices()
```

[Разбор связанной реализации](symbols-0114.md#sym-113921)

<a id="sym-114412"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::FCollectionClothRenderPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 152 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::FCollectionClothRenderPatternFacade(const TSharedRef<class FClothCollection> & InClothCollection,int32 InPatternIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113922)

<a id="sym-114413"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 154 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetDefaults()
```

[Разбор связанной реализации](symbols-0114.md#sym-113923)

<a id="sym-114414"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothRenderPatternFacade.h, строка 156 · prototype

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetClothCollection()
```

[Разбор связанной реализации](symbols-0114.md#sym-113924)

<a id="sym-114415"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::FCollectionClothSeamConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 19 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::FCollectionClothSeamConstFacade()
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114416"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::FCollectionClothSeamConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 21 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::FCollectionClothSeamConstFacade(const FCollectionClothSeamConstFacade &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114417"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 22 · prototype

```
FCollectionClothSeamConstFacade & UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::operator =(const FCollectionClothSeamConstFacade &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114418"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::FCollectionClothSeamConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 24 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::FCollectionClothSeamConstFacade(FCollectionClothSeamConstFacade &&)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114419"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 25 · prototype

```
FCollectionClothSeamConstFacade & UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::operator =(FCollectionClothSeamConstFacade &&)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114420"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::~FCollectionClothSeamConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 27 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::~FCollectionClothSeamConstFacade()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114421"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetNumSeamStitches

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 30 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetNumSeamStitches() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113943)

Комментарий исходника

```
Return the total number of stitches for this seam.
```

<a id="sym-114422"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitchesOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 33 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitchesOffset() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113944)

Комментарий исходника

```
Return the seam stitch offset for this seam in the seam stitches for the cloth.
```

<a id="sym-114423"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitch2DEndIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 37 · prototype

```
UE_API TConstArrayView<FIntVector2> UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitch2DEndIndices() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113945)

Комментарий исходника

```
~ Seam Stitches Group
Indices correspond with the FCollectionClothConstFacade indices
```

<a id="sym-114424"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitch3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 38 · prototype

```
UE_API TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitch3DIndex() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113946)

<a id="sym-114425"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 41 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamIndex() const
```

AST · строки 41–41

```
41 Возвращает SeamIndex
```

<a id="sym-114426"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::ValidateSeam

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 43 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::ValidateSeam() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113947)

<a id="sym-114427"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::FCollectionClothSeamConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 48 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::FCollectionClothSeamConstFacade(const TSharedRef<const class FConstClothCollection> & InClothCollection,int32 SeamIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113948)

<a id="sym-114428"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetBaseElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 50 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetBaseElementIndex()
```

AST · строки 50–50

```
50 Возвращает 0
```

<a id="sym-114429"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 51 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetElementIndex() const
```

AST · строки 51–51

```
51 Возвращает GetBaseElementIndex() + SeamIndex
```

<a id="sym-114430"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::FCollectionClothSeamFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 65 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSeamFacade::FCollectionClothSeamFacade()
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114431"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::FCollectionClothSeamFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 67 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSeamFacade::FCollectionClothSeamFacade(const FCollectionClothSeamFacade &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114432"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 68 · prototype

```
FCollectionClothSeamFacade & UE::Chaos::ClothAsset::FCollectionClothSeamFacade::operator =(const FCollectionClothSeamFacade &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114433"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::FCollectionClothSeamFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 70 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSeamFacade::FCollectionClothSeamFacade(FCollectionClothSeamFacade &&)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114434"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 71 · prototype

```
FCollectionClothSeamFacade & UE::Chaos::ClothAsset::FCollectionClothSeamFacade::operator =(FCollectionClothSeamFacade &&)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114435"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::~FCollectionClothSeamFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 73 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSeamFacade::~FCollectionClothSeamFacade()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114436"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 76 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Reset()
```

[Разбор связанной реализации](symbols-0114.md#sym-113949)

Комментарий исходника

```
Remove all stitches from this seam.
```

<a id="sym-114437"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 79 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize(TConstArrayView<FIntVector2> Stitches)
```

[Разбор связанной реализации](symbols-0114.md#sym-113950)

Комментарий исходника

```
Initialize from a list of stitches
```

<a id="sym-114438"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 82 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize(const FCollectionClothSeamConstFacade & Other,const int32 SimVertex2DOffset,const int32 SimVertex3DOffset)
```

[Разбор связанной реализации](symbols-0114.md#sym-113953)

Комментарий исходника

```
Initialize from another seam.
```

<a id="sym-114439"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::CleanupAndCompact

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 85 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::CleanupAndCompact()
```

[Разбор связанной реализации](symbols-0114.md#sym-113954)

Комментарий исходника

```
Clean up references to invalid indices, including updating stitches to maintain topology.
```

<a id="sym-114440"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::FCollectionClothSeamFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 89 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSeamFacade::FCollectionClothSeamFacade(const TSharedRef<class FClothCollection> & InClothCollection,int32 SeamIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113959)

<a id="sym-114441"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 91 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::SetDefaults()
```

[Разбор связанной реализации](symbols-0114.md#sym-113960)

<a id="sym-114442"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::SetNumSeamStitches

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 95 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::SetNumSeamStitches(const int32 NumStitches)
```

[Разбор связанной реализации](symbols-0114.md#sym-113956)

Комментарий исходника

```
~ Seam Stitches Group
Indices correspond with the FCollectionClothConstFacade indices (e.g., not pattern indices)
```

<a id="sym-114443"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetSeamStitch2DEndIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 96 · prototype

```
TArrayView<FIntVector2> UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetSeamStitch2DEndIndices()
```

[Разбор связанной реализации](symbols-0114.md#sym-113957)

<a id="sym-114444"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetSeamStitch3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 97 · prototype

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetSeamStitch3DIndex()
```

[Разбор связанной реализации](symbols-0114.md#sym-113958)

<a id="sym-114445"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSeamFacade.h, строка 99 · prototype

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetClothCollection()
```

[Разбор связанной реализации](symbols-0114.md#sym-113961)

<a id="sym-114446"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FCollectionClothSelectionConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 19 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FCollectionClothSelectionConstFacade(const TSharedRef<const FManagedArrayCollection> & ManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113962)

<a id="sym-114447"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FCollectionClothSelectionConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 21 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FCollectionClothSelectionConstFacade()
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114448"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FCollectionClothSelectionConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 22 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FCollectionClothSelectionConstFacade(const FCollectionClothSelectionConstFacade &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114449"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 23 · prototype

```
FCollectionClothSelectionConstFacade & UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::operator =(const FCollectionClothSelectionConstFacade &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114450"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FCollectionClothSelectionConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 24 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FCollectionClothSelectionConstFacade(FCollectionClothSelectionConstFacade &&)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114451"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 25 · prototype

```
FCollectionClothSelectionConstFacade & UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::operator =(FCollectionClothSelectionConstFacade &&)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114452"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::~FCollectionClothSelectionConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 26 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::~FCollectionClothSelectionConstFacade()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114453"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::IsValid

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 29 · prototype

```
bool UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::IsValid() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113963)

Комментарий исходника

```
Return whether the facade is defined on the collection.
```

<a id="sym-114454"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetNumSelections

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 32 · prototype

```
int32 UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetNumSelections() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113964)

Комментарий исходника

```
Return the number of selections in the collection.
```

<a id="sym-114455"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 35 · prototype

```
TArray<FName> UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetNames() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113965)

Комментарий исходника

```
Return an array of all the selections' name in the collection.
```

<a id="sym-114456"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::HasSelection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 38 · prototype

```
bool UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::HasSelection(const FName & Name) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113966)

Комментарий исходника

```
Return whether a selection with the given name currently exists in the collection.
```

<a id="sym-114457"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionGroup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 41 · prototype

```
FName UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionGroup(const FName & Name) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113967)

Комментарий исходника

```
Return the selection group dependency. The selection must exist to call this function.
```

<a id="sym-114458"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 44 · prototype

```
const TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSet(const FName & Name) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113968)

Комментарий исходника

```
Get the selection set for the given selection name. The selection must exist to call this function.
```

<a id="sym-114459"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FindSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 47 · prototype

```
const TSet<int32> * UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FindSelectionSet(const FName & Name) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113969)

Комментарий исходника

```
Find a selection with the given name, or nullptr if no such selection exists.
```

<a id="sym-114460"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::HasSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 52 · prototype

```
bool UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::HasSelectionSecondarySet(const FName & Name) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113970)

Комментарий исходника

```
Return whether a selection with the given name currently exists in the collection and has a secondary set associated with it.
```

<a id="sym-114461"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSecondaryGroup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 56 · prototype

```
FName UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSecondaryGroup(const FName & Name) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113971)

Комментарий исходника

```
Return the secondary selection set group dependency. The selection must exist and have a secondary set to call this function.
```

<a id="sym-114462"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 60 · prototype

```
const TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSecondarySet(const FName & Name) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113972)

Комментарий исходника

```
Get the secondary selection set for the given selection name. The selection must exist and have a secondary set to call this function.
```

<a id="sym-114463"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FindSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 64 · prototype

```
const TSet<int32> * UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FindSelectionSecondarySet(const FName & Name) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113973)

Комментарий исходника

```
Find the secondary selection set for the given selection name. Returns nullptr if no such selection exists or if it does not have an associated secondary set.
```

<a id="sym-114464"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 77 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade(const TSharedRef<FManagedArrayCollection> & ManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113974)

<a id="sym-114465"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 80 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade(const TSharedRef<const FManagedArrayCollection> & ManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113975)

<a id="sym-114466"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 82 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade()
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114467"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 83 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade(const FCollectionClothSelectionFacade &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114468"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 84 · prototype

```
FCollectionClothSelectionFacade & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::operator =(const FCollectionClothSelectionFacade &)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114469"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 85 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade(FCollectionClothSelectionFacade &&)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114470"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 86 · prototype

```
FCollectionClothSelectionFacade & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::operator =(FCollectionClothSelectionFacade &&)
```

Явное объявление · строки 86–86

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114471"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::~FCollectionClothSelectionFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 87 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::~FCollectionClothSelectionFacade()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114472"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::DefineSchema

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 90 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-0114.md#sym-113976)

Комментарий исходника

```
Add the Selection attributes to the underlying collection.
```

<a id="sym-114473"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::GetSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 93 · prototype

```
TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::GetSelectionSet(const FName & Name)
```

[Разбор связанной реализации](symbols-0114.md#sym-113979)

Комментарий исходника

```
Get the selection set for the given selection name. The selection must exist to call this function.
```

<a id="sym-114474"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 96 · prototype

```
TSet<int32> * UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindSelectionSet(const FName & Name)
```

[Разбор связанной реализации](symbols-0114.md#sym-113980)

Комментарий исходника

```
Find a selection with the given name, or nullptr if no such selection exists.
```

<a id="sym-114475"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::RemoveSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 99 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::RemoveSelectionSet(const FName & Name)
```

[Разбор связанной реализации](symbols-0114.md#sym-113981)

Комментарий исходника

```
Remove the selection with the given name if it exists.
```

<a id="sym-114476"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::GetSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 103 · prototype

```
TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::GetSelectionSecondarySet(const FName & Name)
```

[Разбор связанной реализации](symbols-0114.md#sym-113982)

Комментарий исходника

```
Get the secondary selection set for the given selection name. The selection must exist and have a secondary set to call this function.
```

<a id="sym-114477"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 107 · prototype

```
TSet<int32> * UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindSelectionSecondarySet(const FName & Name)
```

[Разбор связанной реализации](symbols-0114.md#sym-113983)

Комментарий исходника

```
Find the secondary selection set for the given selection name. Returns nullptr if no such selection exists or if it does not have an associated secondary set.
```

<a id="sym-114478"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::RemoveSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 111 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::RemoveSelectionSecondarySet(const FName & Name)
```

[Разбор связанной реализации](symbols-0114.md#sym-113984)

Комментарий исходника

```
Remove the secondary selection set from the selection with the given name if it exists.
```

<a id="sym-114479"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::Append

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 121 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::Append(const FCollectionClothSelectionConstFacade & Other,bool bOverwriteExistingIfMismatched)
```

AST · строки 121–124

```
123 Вызывает AppendWithOffsets(Other, bOverwriteExistingIfMismatched, TMap<FName, int32>())
```

<a id="sym-114480"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::AppendWithOffsets

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 134 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::AppendWithOffsets(const FCollectionClothSelectionConstFacade & Other,bool bOverwriteExistingIfMismatched,const TMap<FName,int32> & GroupOffsets)
```

[Разбор связанной реализации](symbols-0114.md#sym-113978)

Комментарий исходника

```
Append all sets from an existing collection to this collection. Apply an offset to Other's data if its GroupName is in the GroupOffsets table.
Matching sets (i.e., same name and type) will be unioned.
Mismatching sets (same name, different type) will be handled according to bOverwriteExistingIfMismatched

@param bOverwriteExistingIfMismatched: If true, overwrite existing mismatched sets.
  If false, keep the existing set.
```

<a id="sym-114481"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 141 · prototype

```
TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSet(const FName & Name,const FName & GroupName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113986)

Комментарий исходника

```
Find, or add if it doesn't already exist, a selection for the specified group with the given name.
If the group doesn't already exists, this function will create it.
If the selection already exists, but depends on a different group, the old selection will be deleted and a new one recreated with the new group dependency.
```

<a id="sym-114482"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 150 · prototype

```
TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSecondarySet(const FName & Name,const FName & GroupName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113987)

Комментарий исходника

```
Find, or add if it doesn't already exist, a secondary selection set for the specified group with the given name.
NOTE: A selection with the given name must already exist. This function just adds a secondary set to the existing selection.
If the group doesn't already exists, this function will create it.
If the secondary selection set already exists, but depends on a different group, the old secondary selection set will be deleted and a new one recreated with the new group dependency.
```

<a id="sym-114483"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSetInternal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSelectionFacade.h, строка 155 · prototype

```
TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSetInternal(const FName & Name,const FName & GroupName,const FName & SelectionGroupName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113985)

Комментарий исходника

```
Helper for FindOrAddSelectionSet and FindOrAddSelectionSecondarySet
```

<a id="sym-114484"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::FCollectionClothSimAccessoryMeshConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 21 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::FCollectionClothSimAccessoryMeshConstFacade()
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114485"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::FCollectionClothSimAccessoryMeshConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 23 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::FCollectionClothSimAccessoryMeshConstFacade(const FCollectionClothSimAccessoryMeshConstFacade &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114486"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 24 · prototype

```
FCollectionClothSimAccessoryMeshConstFacade & UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::operator =(const FCollectionClothSimAccessoryMeshConstFacade &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114487"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::FCollectionClothSimAccessoryMeshConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 26 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::FCollectionClothSimAccessoryMeshConstFacade(FCollectionClothSimAccessoryMeshConstFacade &&)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114488"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 27 · prototype

```
FCollectionClothSimAccessoryMeshConstFacade & UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::operator =(FCollectionClothSimAccessoryMeshConstFacade &&)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114489"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::~FCollectionClothSimAccessoryMeshConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 29 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::~FCollectionClothSimAccessoryMeshConstFacade()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114490"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 33 · prototype

```
UE_API FName UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshName() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113988)

Комментарий исходника

```
Return the name for this accessory mesh
```

<a id="sym-114491"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshPosition3DAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 35 · prototype

```
UE_API FName UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshPosition3DAttribute() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113989)

Комментарий исходника

```
Return the names of dynamic attributes associated with this accessory mesh
```

<a id="sym-114492"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshNormalAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 36 · prototype

```
UE_API FName UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshNormalAttribute() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113990)

<a id="sym-114493"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneIndicesAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 37 · prototype

```
UE_API FName UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneIndicesAttribute() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113991)

<a id="sym-114494"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneWeightsAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 38 · prototype

```
UE_API FName UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneWeightsAttribute() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113992)

<a id="sym-114495"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 41 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshPosition3D() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113993)

Комментарий исходника

```
~ Sim Vertices 3D Group
```

<a id="sym-114496"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 42 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshNormal() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113994)

<a id="sym-114497"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 43 · prototype

```
UE_API TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneIndices() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113995)

<a id="sym-114498"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 44 · prototype

```
UE_API TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneWeights() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113996)

<a id="sym-114499"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 47 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshIndex() const
```

AST · строки 47–47

```
47 Возвращает MeshIndex
```

<a id="sym-114500"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::FCollectionClothSimAccessoryMeshConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 52 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::FCollectionClothSimAccessoryMeshConstFacade(const TSharedRef<const class FConstClothCollection> & InClothCollection,int32 InMeshIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113997)

<a id="sym-114501"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetBaseElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 54 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetBaseElementIndex()
```

AST · строки 54–54

```
54 Возвращает 0
```

<a id="sym-114502"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 55 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetElementIndex() const
```

AST · строки 55–55

```
55 Возвращает GetBaseElementIndex() + MeshIndex
```

<a id="sym-114503"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::FCollectionClothSimAccessoryMeshFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 69 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::FCollectionClothSimAccessoryMeshFacade()
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114504"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::FCollectionClothSimAccessoryMeshFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 71 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::FCollectionClothSimAccessoryMeshFacade(const FCollectionClothSimAccessoryMeshFacade &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114505"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 72 · prototype

```
FCollectionClothSimAccessoryMeshFacade & UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::operator =(const FCollectionClothSimAccessoryMeshFacade &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114506"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::FCollectionClothSimAccessoryMeshFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 74 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::FCollectionClothSimAccessoryMeshFacade(FCollectionClothSimAccessoryMeshFacade &&)
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114507"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 75 · prototype

```
FCollectionClothSimAccessoryMeshFacade & UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::operator =(FCollectionClothSimAccessoryMeshFacade &&)
```

Явное объявление · строки 75–75

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114508"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::~FCollectionClothSimAccessoryMeshFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 77 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::~FCollectionClothSimAccessoryMeshFacade()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114509"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 80 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Reset()
```

[Разбор связанной реализации](symbols-0114.md#sym-113998)

Комментарий исходника

```
Remove all attributes from this accessory mesh.
```

<a id="sym-114510"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 83 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::SetDefaults()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-114511"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 86 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Initialize(const FCollectionClothSimAccessoryMeshConstFacade & Other)
```

[Разбор связанной реализации](symbols-0114.md#sym-113999)

Комментарий исходника

```
Initialize from another accessory mesh. Assumes all indices match between source and target. Does not try to preserve attribute names, just values.
```

<a id="sym-114512"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 89 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Initialize(const FName & Name,const TConstArrayView<FVector3f> & Positions,const TConstArrayView<FVector3f> & Normals,const TConstArrayView<TArray<int32>> & BoneIndices,const TConstArrayView<TArray<float>> & BoneWeights)
```

[Разбор связанной реализации](symbols-0114.md#sym-114000)

Комментарий исходника

```
Initialize
```

<a id="sym-114513"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::SetSimAccessoryMeshName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 93 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::SetSimAccessoryMeshName(const FName & MeshName)
```

[Разбор связанной реализации](symbols-0115.md#sym-114001)

Комментарий исходника

```
Set the name for this accessory mesh.
```

<a id="sym-114514"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 96 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshPosition3D()
```

[Разбор связанной реализации](symbols-0115.md#sym-114002)

Комментарий исходника

```
~ Sim Vertices 3D Group
```

<a id="sym-114515"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 97 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshNormal()
```

[Разбор связанной реализации](symbols-0115.md#sym-114003)

<a id="sym-114516"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 98 · prototype

```
UE_API TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshBoneIndices()
```

[Разбор связанной реализации](symbols-0115.md#sym-114004)

<a id="sym-114517"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 99 · prototype

```
UE_API TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetSimAccessoryMeshBoneWeights()
```

[Разбор связанной реализации](symbols-0115.md#sym-114005)

<a id="sym-114518"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::FCollectionClothSimAccessoryMeshFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 103 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::FCollectionClothSimAccessoryMeshFacade(const TSharedRef<class FClothCollection> & InClothCollection,int32 InMorphTargetIndex)
```

[Разбор связанной реализации](symbols-0115.md#sym-114006)

<a id="sym-114519"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::ClearDynamicAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 105 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::ClearDynamicAttributes()
```

[Разбор связанной реализации](symbols-0115.md#sym-114007)

<a id="sym-114520"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GenerateDynamicAttributesIfNecessary

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 106 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GenerateDynamicAttributesIfNecessary()
```

[Разбор связанной реализации](symbols-0115.md#sym-114008)

<a id="sym-114521"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.h, строка 108 · prototype

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::GetClothCollection()
```

[Разбор связанной реализации](symbols-0115.md#sym-114009)

<a id="sym-114522"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::FCollectionClothSimMorphTargetConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 21 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::FCollectionClothSimMorphTargetConstFacade()
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114523"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::FCollectionClothSimMorphTargetConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 23 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::FCollectionClothSimMorphTargetConstFacade(const FCollectionClothSimMorphTargetConstFacade &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114524"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 24 · prototype

```
FCollectionClothSimMorphTargetConstFacade & UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::operator =(const FCollectionClothSimMorphTargetConstFacade &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114525"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::FCollectionClothSimMorphTargetConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 26 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::FCollectionClothSimMorphTargetConstFacade(FCollectionClothSimMorphTargetConstFacade &&)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114526"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 27 · prototype

```
FCollectionClothSimMorphTargetConstFacade & UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::operator =(FCollectionClothSimMorphTargetConstFacade &&)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114527"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::~FCollectionClothSimMorphTargetConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 29 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::~FCollectionClothSimMorphTargetConstFacade()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114528"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 32 · prototype

```
UE_API const FString & UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetName() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114010)

Комментарий исходника

```
Return the name for this morph target
```

<a id="sym-114529"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetNumSimMorphTargetVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 36 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetNumSimMorphTargetVertices() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114011)

Комментарий исходника

```
Return the total number of vertices for this morph target.
```

<a id="sym-114530"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetVerticesOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 38 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetVerticesOffset() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114012)

Комментарий исходника

```
Return the morph target vertices offset for this morph target in the morph target vertices for the collection.
```

<a id="sym-114531"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetPositionDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 39 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetPositionDelta() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114013)

<a id="sym-114532"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetTangentZDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 40 · prototype

```
UE_API TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetTangentZDelta() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114014)

<a id="sym-114533"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetSimVertex3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 41 · prototype

```
UE_API TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetSimVertex3DIndex() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114015)

<a id="sym-114534"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::IsEmpty

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 43 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::IsEmpty() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114016)

<a id="sym-114535"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 46 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetSimMorphTargetIndex() const
```

AST · строки 46–46

```
46 Возвращает MorphTargetIndex
```

<a id="sym-114536"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::FCollectionClothSimMorphTargetConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 51 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::FCollectionClothSimMorphTargetConstFacade(const TSharedRef<const class FConstClothCollection> & InClothCollection,int32 InPatternIndex)
```

[Разбор связанной реализации](symbols-0115.md#sym-114017)

<a id="sym-114537"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetBaseElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 53 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetBaseElementIndex()
```

AST · строки 53–53

```
53 Возвращает 0
```

<a id="sym-114538"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 54 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetConstFacade::GetElementIndex() const
```

AST · строки 54–54

```
54 Возвращает GetBaseElementIndex() + MorphTargetIndex
```

<a id="sym-114539"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::FCollectionClothSimMorphTargetFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 68 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::FCollectionClothSimMorphTargetFacade()
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114540"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::FCollectionClothSimMorphTargetFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 70 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::FCollectionClothSimMorphTargetFacade(const FCollectionClothSimMorphTargetFacade &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114541"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 71 · prototype

```
FCollectionClothSimMorphTargetFacade & UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::operator =(const FCollectionClothSimMorphTargetFacade &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114542"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::FCollectionClothSimMorphTargetFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 73 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::FCollectionClothSimMorphTargetFacade(FCollectionClothSimMorphTargetFacade &&)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114543"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 74 · prototype

```
FCollectionClothSimMorphTargetFacade & UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::operator =(FCollectionClothSimMorphTargetFacade &&)
```

Явное объявление · строки 74–74

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114544"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::~FCollectionClothSimMorphTargetFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 76 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::~FCollectionClothSimMorphTargetFacade()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114545"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 79 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Reset()
```

[Разбор связанной реализации](symbols-0115.md#sym-114018)

Комментарий исходника

```
Remove all geometry from this morph target.
```

<a id="sym-114546"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 82 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Initialize(const FCollectionClothSimMorphTargetConstFacade & Other,int32 SimVertex3DOffset)
```

[Разбор связанной реализации](symbols-0115.md#sym-114019)

Комментарий исходника

```
Initialize from another morph target. Assumes all indices match between source and target.
```

<a id="sym-114547"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 85 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Initialize(const FString & Name,const TConstArrayView<FVector3f> & PositionDeltas,const TConstArrayView<FVector3f> & TangentZDeltas,const TConstArrayView<int32> & SimVertex3DIndices)
```

[Разбор связанной реализации](symbols-0115.md#sym-114020)

Комментарий исходника

```
Initialize
```

<a id="sym-114548"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetSimMorphTargetName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 88 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetSimMorphTargetName(const FString & MorphTargetName)
```

[Разбор связанной реализации](symbols-0115.md#sym-114021)

Комментарий исходника

```
Set the name for this morph target.
```

<a id="sym-114549"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetNumSimMorphTargetVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 92 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetNumSimMorphTargetVertices(int32 NumMorphTargetVertices)
```

[Разбор связанной реализации](symbols-0115.md#sym-114022)

Комментарий исходника

```
Grow or shrink the space reserved for morph target vertices for this morph target within the cloth collection and return its start index.
```

<a id="sym-114550"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::RemoveSimMorphTargetVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 93 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::RemoveSimMorphTargetVertices(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0115.md#sym-114023)

<a id="sym-114551"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetPositionDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 94 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetPositionDelta()
```

[Разбор связанной реализации](symbols-0115.md#sym-114024)

<a id="sym-114552"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetTangentZDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 95 · prototype

```
UE_API TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetTangentZDelta()
```

[Разбор связанной реализации](symbols-0115.md#sym-114025)

<a id="sym-114553"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetSimVertex3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 96 · prototype

```
UE_API TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetSimMorphTargetSimVertex3DIndex()
```

[Разбор связанной реализации](symbols-0115.md#sym-114026)

<a id="sym-114554"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Compact

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 99 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::Compact()
```

[Разбор связанной реализации](symbols-0115.md#sym-114027)

Комментарий исходника

```
Remove all morph target vertices with invalid indices.
```

<a id="sym-114555"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::FCollectionClothSimMorphTargetFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 103 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::FCollectionClothSimMorphTargetFacade(const TSharedRef<class FClothCollection> & InClothCollection,int32 InMorphTargetIndex)
```

[Разбор связанной реализации](symbols-0115.md#sym-114028)

<a id="sym-114556"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 105 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::SetDefaults()
```

[Разбор связанной реализации](symbols-0115.md#sym-114029)

<a id="sym-114557"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimMorphTargetFacade.h, строка 107 · prototype

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothSimMorphTargetFacade::GetClothCollection()
```

[Разбор связанной реализации](symbols-0115.md#sym-114030)

<a id="sym-114558"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::FCollectionClothSimPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 25 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::FCollectionClothSimPatternConstFacade()
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114559"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::FCollectionClothSimPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 27 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::FCollectionClothSimPatternConstFacade(const FCollectionClothSimPatternConstFacade &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114560"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 28 · prototype

```
FCollectionClothSimPatternConstFacade & UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::operator =(const FCollectionClothSimPatternConstFacade &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114561"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::FCollectionClothSimPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 30 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::FCollectionClothSimPatternConstFacade(FCollectionClothSimPatternConstFacade &&)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114562"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 31 · prototype

```
FCollectionClothSimPatternConstFacade & UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::operator =(FCollectionClothSimPatternConstFacade &&)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114563"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::~FCollectionClothSimPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 33 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::~FCollectionClothSimPatternConstFacade()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114564"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetNumSimVertices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 38 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetNumSimVertices2D() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114037)

Комментарий исходника

```
Return the total number of simulation vertices for this pattern.
```

<a id="sym-114565"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimVertices2DOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 40 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimVertices2DOffset() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114038)

Комментарий исходника

```
Return the simulation vertices offset for this pattern in the simulation vertices for the collection.
```

<a id="sym-114566"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimPosition2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 41 · prototype

```
UE_API TConstArrayView<FVector2f> UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimPosition2D() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114039)

<a id="sym-114567"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimVertex3DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 42 · prototype

```
UE_API TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimVertex3DLookup() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114040)

<a id="sym-114568"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimImportVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 43 · prototype

```
UE_API TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimImportVertexID() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114041)

<a id="sym-114569"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetNumSimFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 47 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetNumSimFaces() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114042)

Комментарий исходника

```
~ Sim Faces Group
Note: SimIndices points to the collection arrays, not the pattern arrays
```

<a id="sym-114570"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimFacesOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 49 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimFacesOffset() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114044)

Комментарий исходника

```
Return the simulation faces offset for this pattern in the simulation faces.
```

<a id="sym-114571"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimIndices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 50 · prototype

```
UE_API TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimIndices2D() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114045)

<a id="sym-114572"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 51 · prototype

```
UE_API TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetSimIndices3D() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114046)

<a id="sym-114573"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::IsEmpty

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 54 · prototype

```
UE_API bool UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::IsEmpty() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114047)

Комментарий исходника

```
Whether or not this pattern is empty.
```

<a id="sym-114574"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetPatternIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 57 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetPatternIndex() const
```

AST · строки 57–57

```
57 Возвращает PatternIndex
```

<a id="sym-114575"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetFabricIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 60 · prototype

```
UE_API int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetFabricIndex() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114043)

Комментарий исходника

```
Return the Pattern index this facade has been created with.
```

<a id="sym-114576"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::FCollectionClothSimPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 65 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::FCollectionClothSimPatternConstFacade(const TSharedRef<const class FConstClothCollection> & InClothCollection,int32 InPatternIndex)
```

[Разбор связанной реализации](symbols-0115.md#sym-114048)

<a id="sym-114577"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetBaseElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 67 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetBaseElementIndex()
```

AST · строки 67–67

```
67 Возвращает 0
```

<a id="sym-114578"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetElementIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 68 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSimPatternConstFacade::GetElementIndex() const
```

AST · строки 68–68

```
68 Возвращает GetBaseElementIndex() + PatternIndex
```

<a id="sym-114579"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::FCollectionClothSimPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 82 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::FCollectionClothSimPatternFacade()
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114580"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::FCollectionClothSimPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 84 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::FCollectionClothSimPatternFacade(const FCollectionClothSimPatternFacade &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-114581"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 85 · prototype

```
FCollectionClothSimPatternFacade & UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::operator =(const FCollectionClothSimPatternFacade &)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-114582"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::FCollectionClothSimPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 87 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::FCollectionClothSimPatternFacade(FCollectionClothSimPatternFacade &&)
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114583"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 88 · prototype

```
FCollectionClothSimPatternFacade & UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::operator =(FCollectionClothSimPatternFacade &&)
```

Явное объявление · строки 88–88

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-114584"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::~FCollectionClothSimPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 90 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::~FCollectionClothSimPatternFacade()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114585"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 93 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Reset()
```

[Разбор связанной реализации](symbols-0115.md#sym-114049)

Комментарий исходника

```
Remove all geometry from this cloth pattern.
```

<a id="sym-114586"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 97 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Initialize(const TArray<FVector2f> & Positions2D,const TArray<FVector3f> & Positions3D,const TArray<IndexType> & Indices,const int32 FabricIndex=INDEX_NONE,const TArray<FVector3f> & Normals=TArray<FVector3f> ())
```

[Разбор связанной реализации](symbols-0115.md#sym-114050)

Комментарий исходника

```
Initialize the cloth pattern using the specified 3D and 2D positions, and topology. If Normals are not supplied, they will be calculated from the face normals.
```

<a id="sym-114587"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 100 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::Initialize(const FCollectionClothSimPatternConstFacade & Other,const int32 SimVertex3DOffset,const int32 FabricsOffset=0)
```

[Разбор связанной реализации](symbols-0115.md#sym-114051)

Комментарий исходника

```
Initialize this pattern using another pattern collection.
```

<a id="sym-114588"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimPosition2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 104 · prototype

```
UE_API TArrayView<FVector2f> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimPosition2D()
```

[Разбор связанной реализации](symbols-0115.md#sym-114052)

Комментарий исходника

```
~ Sim Vertices 2D Group
Note: Use the FCollectionClothConstFacade accessors instead of these for the array indices to match the SimIndices2D values
```

<a id="sym-114589"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimImportVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 105 · prototype

```
UE_API TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimImportVertexID()
```

[Разбор связанной реализации](symbols-0115.md#sym-114053)

<a id="sym-114590"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimVertices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 108 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimVertices2D(int32 NumSimVertices)
```

[Разбор связанной реализации](symbols-0115.md#sym-114055)

Комментарий исходника

```
This will remove the 2D vertices, but the associated seams and 3D vertices will still exist, and point to INDEX_NONE
```

<a id="sym-114591"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveAllSimVertices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 109 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveAllSimVertices2D()
```

AST · строки 109–109

```
109 Вызывает RemoveSimVertices2D(GetNumSimVertices2D())
```

<a id="sym-114592"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimVertices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 110 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimVertices2D(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0115.md#sym-114056)

<a id="sym-114593"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetNumSimFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 115 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetNumSimFaces(int32 NumSimFaces)
```

[Разбор связанной реализации](symbols-0115.md#sym-114057)

Комментарий исходника

```
Grow or shrink the space reserved for simulation faces for this pattern within the cloth collection and return its start index.
```

<a id="sym-114594"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimIndices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 116 · prototype

```
UE_API TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimIndices2D()
```

[Разбор связанной реализации](symbols-0115.md#sym-114059)

<a id="sym-114595"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 117 · prototype

```
UE_API TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimIndices3D()
```

[Разбор связанной реализации](symbols-0115.md#sym-114060)

<a id="sym-114596"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 118 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::RemoveSimFaces(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0115.md#sym-114061)

<a id="sym-114597"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetFabricIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 121 · prototype

```
UE_API void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetFabricIndex(const int32 InFabricIndex)
```

[Разбор связанной реализации](symbols-0115.md#sym-114058)

Комментарий исходника

```
Set the fabric index used by this pattern
```

<a id="sym-114598"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::FCollectionClothSimPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 125 · prototype

```
UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::FCollectionClothSimPatternFacade(const TSharedRef<class FClothCollection> & InClothCollection,int32 InPatternIndex)
```

[Разбор связанной реализации](symbols-0115.md#sym-114062)

<a id="sym-114599"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 127 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetDefaults()
```

[Разбор связанной реализации](symbols-0115.md#sym-114063)

<a id="sym-114600"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::AppendSimVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 130 · prototype

```
FIntVector2 UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::AppendSimVertices(int32 NumSimVertices)
```

[Разбор связанной реализации](symbols-0115.md#sym-114054)

Комментарий исходника

```
Append this many 2D and 3D SimVertices which correspond to each other. Returns {2D start index (local pattern index), 3D start index}.
```

<a id="sym-114601"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetNumSimVertices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 132 · prototype

```
void UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::SetNumSimVertices2D(int32 NumSimVertices)
```

[Разбор связанной реализации](symbols-0115.md#sym-114064)

<a id="sym-114602"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimVertex3DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 133 · prototype

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetSimVertex3DLookup()
```

[Разбор связанной реализации](symbols-0115.md#sym-114065)

<a id="sym-114603"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Public/ChaosClothAsset/CollectionClothSimPatternFacade.h, строка 135 · prototype

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothSimPatternFacade::GetClothCollection()
```

[Разбор связанной реализации](symbols-0115.md#sym-114066)

<a id="sym-114604"></a>

## DEFINE_LOG_CATEGORY

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ChaosClothAssetEngineModule.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosClothAsset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-114605"></a>

## UE::Chaos::ClothAsset::FClothAssetEngineModule::StartupModule

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ChaosClothAssetEngineModule.cpp, строка 28 · function

```
void UE::Chaos::ClothAsset::FClothAssetEngineModule::StartupModule()
```

AST · строки 28–44

```
30 Записывает в ClothComponentCacheAdapter значение MakeUnique<FClothComponentCacheAdapter>()
31 Вызывает RegisterAdapter(ClothComponentCacheAdapter.Get())
33 Ветка препроцессора — #if WITH_EDITOR
35   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
36   Объявляет — const TSharedPtr<FPropertySection> Section = PropertyModule.FindOrCreateSection(UChaosClothComponent::StaticClass()->GetFName(), TEXT("ClothSim"), LOCTEXT("ClothSim", "Cloth Sim"));
37   Вызывает Section->AddCategory("Cloth Component")
39   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FClothAssetInteractorPropertyBag::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPropertyBagDetails::MakeInstance))
41   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
43 Вызывает IModularFeatures::Get().RegisterModularFeature(IClothingSimulationFactoryClassProvider::FeatureName, static_cast<IClothingSimulationFactoryClassProvider*>(this))
```

<a id="sym-114606"></a>

## UE::Chaos::ClothAsset::FClothAssetEngineModule::ShutdownModule

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ChaosClothAssetEngineModule.cpp, строка 46 · function

```
void UE::Chaos::ClothAsset::FClothAssetEngineModule::ShutdownModule()
```

AST · строки 46–59

```
48 Вызывает IModularFeatures::Get().UnregisterModularFeature(IClothingSimulationFactoryClassProvider::FeatureName, static_cast<IClothingSimulationFactoryClassProvider*>(this))
49 Ветка препроцессора — #if WITH_EDITOR
50   Если (UObjectInitialized())
53     Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
54     Вызывает PropertyModule.RemoveSection(UChaosClothComponent::StaticClass()->GetFName(), TEXT("ClothSim"))
56     Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FClothAssetInteractorPropertyBag::StaticStruct()->GetFName())
```

<a id="sym-114607"></a>

## UE::Chaos::ClothAsset::FClothAssetEngineModule::GetClothingSimulationFactoryClass

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ChaosClothAssetEngineModule.cpp, строка 63 · function

```
TSubclassOf<class UClothingSimulationFactory> UE::Chaos::ClothAsset::FClothAssetEngineModule::GetClothingSimulationFactoryClass() const
```

Возвращает результат UChaosClothAssetSKMClothingSimulationFactory::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает UChaosClothAssetSKMClothingSimulationFactory::StaticClass()
```

<a id="sym-114608"></a>

## IMPLEMENT_MODULE

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ChaosClothAssetEngineModule.cpp, строка 73 · prototype

```
IMPLEMENT_MODULE(UE::Chaos::ClothAsset::FClothAssetEngineModule,ChaosClothAssetEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-114609"></a>

## UE::Chaos::ClothAsset::Private::HasValidSkinweights

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 43 · function

```
bool UE::Chaos::ClothAsset::Private::HasValidSkinweights(const TConstArrayView<TArray<int32>> BoneIndices,TConstArrayView<TArray<float>> BoneWeights,const FReferenceSkeleton * RefSkeleton)
```

AST · строки 43–67

```
45 Если (!RefSkeleton)
47   Возвращает false
50 Вызывает check(BoneIndices.Num() == BoneWeights.Num())
51 Цикл — for (int32 Index = 0; Index < BoneIndices.Num(); ++Index)
53   Если (!BoneIndices[Index].Num() || !BoneWeights[Index].Num() || BoneIndices[Index].Num() != BoneWeights[Index].Num())
55     Возвращает false
57   Перебор — for (const int32 BoneIndex : BoneIndices[Index])
59     Если (!RefSkeleton->IsValidIndex(BoneIndex))
61       Возвращает false
66 Возвращает true
```

<a id="sym-114610"></a>

## UE::Chaos::ClothAsset::Private::Serialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 69 · function

```
::Chaos::FChaosArchive & UE::Chaos::ClothAsset::Private::Serialize(::Chaos::FChaosArchive & Ar,TArray<TSharedRef<const FManagedArrayCollection>> & ClothCollections)
```

Границы Ctags с фрагментами · строки 69–162

```
71 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
73 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::ClothCollectionSingleLodSchema)
76   Вызывает ClothCollections.Empty(1)
77   Объявляет — TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>();
78   Вызывает ClothCollection->Serialize(Ar)
81   Вызывает ClothCollection->Reset()
82   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
83   Вызывает ClothFacade.DefineSchema()
85   Вызывает ClothCollections.Emplace(MoveTemp(ClothCollection))
87   Возвращает Ar
89 Иначе
92   Вызывает ClothCollections.CountBytes(Ar)
93   Объявляет — int32 NumClothCollections = Ar.IsLoading() ? 0 : ClothCollections.Num();
94   Операция — Ar << NumClothCollections
95   Если (NumClothCollections == 0)
98     Если (Ar.IsLoading())
100       Вызывает ClothCollections.Empty()
102     Возвращает Ar
104   Вызывает check(NumClothCollections >= 0)
106   Если (Ar.IsError() || NumClothCollections < 0)
108     Вызывает Ar.SetError()
109     Возвращает Ar
111   Если (Ar.IsLoading())
114     Вызывает ClothCollections.Empty(NumClothCollections)
116     Цикл — for (int32 Index = 0; Index < NumClothCollections; ++Index)
118       Объявляет — TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>();
119       Вызывает ClothCollection->Serialize(Ar)
122       Объявляет — ::Chaos::Softs::FCollectionPropertyMutableFacade PropertyFacade(ClothCollection);
123       Вызывает PropertyFacade.PostSerialize(Ar)
126       Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
127       Вызывает ClothFacade.PostSerialize(Ar)
129       Вызывает ClothCollections.Emplace(MoveTemp(ClothCollection))
132   Иначе
134     Вызывает check(NumClothCollections == ClothCollections.Num())
135     Ветка препроцессора — #if WITH_EDITORONLY_DATA
136       Если (Ar.IsCooking() && Ar.IsSaving())
138         Объявляет — const bool bLog = !Ar.IsObjectReferenceCollector();
139         Объявляет — const FString AssetPath = FClothEngineTools::GetCookedAssetPath(Ar);
140         Цикл — for (int32 Index = 0; Index < NumClothCollections; ++Index)
142           Объявляет — const TSharedRef<const FManagedArrayCollection> Trimmed = FClothEngineTools::TrimClothCollectionOnCook( FString::Printf(TEXT("%s:[%d]"), *AssetPath, Index), ClothCollections[Index], bLog);
147           Вызывает ConstCastSharedRef<FManagedArrayCollection>(Trimmed)->Serialize(Ar)
150       Фрагмент с неоднозначным синтаксисом — else
153     Цикл — for (int32 Index = 0; Index < NumClothCollections; ++Index)
155       Вызывает ConstCastSharedRef<FManagedArrayCollection>(ClothCollections[Index])->Serialize(Ar)
160   Возвращает Ar
```

<a id="sym-114611"></a>

## UChaosClothAsset::UChaosClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 165 · function

```
UChaosClothAsset::UChaosClothAsset(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 165–177

```
166 Инициализирует — : Super(ObjectInitializer)
168 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DataflowInstance.SetDataflowTerminal(TEXT("ClothAssetTerminal"));
170 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Setup a single LOD's Cloth Collection TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>();
174 Объявляет — UE::Chaos::ClothAsset::FCollectionClothFacade ClothFacade(ClothCollection);
175 Вызывает ClothFacade.DefineSchema()
176 Вызывает GetClothCollectionsInternal().Emplace(MoveTemp(ClothCollection))
```

<a id="sym-114612"></a>

## UChaosClothAsset::UChaosClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 179 · function

```
UChaosClothAsset::UChaosClothAsset(FVTableHelper & Helper)
```

AST · строки 179–182

```
180 Инициализирует — : Super(Helper)
181 Пустое тело функции.
```

<a id="sym-114613"></a>

## UChaosClothAsset::~UChaosClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 185 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UChaosClothAsset::~UChaosClothAsset()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114614"></a>

## UChaosClothAsset::Serialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 188 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UChaosClothAsset::Serialize(FArchive & Ar)
```

AST · строки 188–276

```
190 Объявляет — using namespace UE::Chaos::ClothAsset;
192 Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/Cloth"))
193 Вызывает Super::Serialize(Ar)
195 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
196 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
198 Объявляет — bool bCooked = Ar.IsCooking();
199 Операция — Ar << bCooked
202 Объявляет — Chaos::FChaosArchive ChaosArchive(Ar);
203 Вызывает Private::Serialize(ChaosArchive, GetClothCollectionsInternal())
206 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AddClothAssetBase)
208   Операция — Ar << GetRefSkeleton()
211 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::ClothAssetSkinweightsValidation)
214   Перебор — for (TSharedRef<const FManagedArrayCollection>& ClothCollection : GetClothCollectionsInternal())
216     Объявляет — const FCollectionClothConstFacade ClothConstFacade(ClothCollection);
217     Если (ClothConstFacade.IsValid())
219       Объявляет — const bool bHasValidSimSkinweights = Private::HasValidSkinweights(ClothConstFacade.GetSimBoneIndices(), ClothConstFacade.GetSimBoneWeights(), &GetRefSkeleton());
220       Объявляет — const bool bHasValidRenderSkinweights = Private::HasValidSkinweights(ClothConstFacade.GetRenderBoneIndices(), ClothConstFacade.GetRenderBoneWeights(), &GetRefSkeleton());
221       Если (!bHasValidSimSkinweights || !bHasValidRenderSkinweights)
223         Объявляет — TSharedRef<FManagedArrayCollection> NewClothCollection = MakeShared<FManagedArrayCollection>(*ClothCollection);
224         Вызывает FClothGeometryTools::BindMeshToRootBone(NewClothCollection, !bHasValidSimSkinweights, !bHasValidRenderSkinweights)
225         Записывает в ClothCollection значение MoveTemp(NewClothCollection)
227         Вызывает UE_CLOGF(!bHasValidSimSkinweights, LogChaosClothAsset, Warning, "%ls had invalid simulation mesh skin weights. This asset must be resaved.", *GetFullName())
228         Вызывает UE_CLOGF(!bHasValidRenderSkinweights, LogChaosClothAsset, Warning, "%ls had invalid render mesh skin weights. This asset must be resaved.", *GetFullName())
234 Если (bCooked && !IsTemplate() && !Ar.IsCountingMemory())
237   Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/ClothRendering"))
238   Если (Ar.IsLoading())
240     Вызывает SetResourceForRendering(MakeUnique<FSkeletalMeshRenderData>())
241     Вызывает GetResourceForRendering()->Serialize(Ar, this)
242     Ветка препроцессора — #if WITH_EDITOR
243       Вызывает EstablishCookedHeadKey()
244       Ветка препроцессора — #else
245         Вызывает UE_LOGF(LogChaosClothAsset, Display, "[%ls] Serialize: cooked load.", *GetName())
248   Иначе
248     Если (Ar.IsSaving())
250       Ветка препроцессора — #if WITH_EDITOR
251         Если (FSkeletalMeshRenderData* const LocalRenderData = GetSerializeRenderData(Ar))
253           Вызывает LocalRenderData->Serialize(Ar, this)
255         Иначе
257           Завершает вызов без значения
259         Ветка препроцессора — #else
260           Вызывает GetResourceForRendering()->Serialize(Ar, this)
263     Иначе
265       Вызывает GetResourceForRendering()->Serialize(Ar, this)
269   Если (!ClothSimulationModel.IsValid())
271     Записывает в ClothSimulationModel значение MakeShared<FChaosClothSimulationModel>()
273   Объявляет — UScriptStruct* const Struct = FChaosClothSimulationModel::StaticStruct();
274   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)ClothSimulationModel.Get(), Struct, nullptr)
```

<a id="sym-114615"></a>

## UChaosClothAsset::PostLoad

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 278 · function

```
void UChaosClothAsset::PostLoad()
```

AST с фрагментами · строки 278–294

```
280 Вызывает Super::PostLoad()
282 Ветка препроцессора — #if WITH_EDITORONLY_DATA
283   Если (DataflowAsset_DEPRECATED != nullptr)
285     Вызывает SetDataflow(DataflowAsset_DEPRECATED)
286     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DataflowInstance.SetDataflowTerminal(FName(DataflowTerminal_DEPRECATED));
288     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS DataflowAsset_DEPRECATED = nullptr;
291     Вызывает DataflowTerminal_DEPRECATED.Empty()
```

<a id="sym-114616"></a>

## UChaosClothAsset::PostEditChangeProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 297 · function

```
void UChaosClothAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 297–304

```
299 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UChaosClothAsset, PhysicsAsset))
301   Вызывает OnAssetChanged()
303 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-114617"></a>

## UChaosClothAsset::ExecuteBuildInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 306 · function

```
void UChaosClothAsset::ExecuteBuildInternal(FSkinnedAssetBuildContext & Context)
```

AST · строки 306–318

```
308 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAsset::ExecuteBuildInternal)
311 Объявляет — FSkinnedAssetAsyncBuildScope AsyncBuildScope(this);
314 Вызывает CacheDerivedData(&Context)
317 Вызывает UpdateUVChannelData(true)
```

<a id="sym-114618"></a>

## UChaosClothAsset::BeginBuildInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 320 · function

```
void UChaosClothAsset::BeginBuildInternal(FSkinnedAssetBuildContext & Context)
```

AST · строки 320–338

```
322 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAsset::BeginBuildInternal)
324 Вызывает SetInternalFlags(EInternalObjectFlags::Async)
327 Записывает в Context.RecreateRenderStateContext значение MakeUnique<FSkinnedMeshComponentRecreateRenderStateContext>(this, false)
330 Вызывает ReleaseResources()
334 Вызывает ReleaseResourcesFence.Wait()
337 Вызывает USkinnedAsset::AcquireAsyncProperty()
```

<a id="sym-114619"></a>

## UChaosClothAsset::FinishBuildInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 340 · function

```
void UChaosClothAsset::FinishBuildInternal(FSkinnedAssetBuildContext & Context)
```

AST · строки 340–347

```
342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAsset::FinishBuildInternal)
344 Вызывает ClearInternalFlags(EInternalObjectFlags::Async)
346 Вызывает USkinnedAsset::ReleaseAsyncProperty()
```

<a id="sym-114620"></a>

## UChaosClothAsset::BeginPostLoadAssetImpl

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 351 · function

```
void UChaosClothAsset::BeginPostLoadAssetImpl(FSkinnedAssetPostLoadContext & Context)
```

AST · строки 351–399

```
353 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAsset::BeginPostLoadAssetImpl)
355 Объявляет — using namespace UE::Chaos::ClothAsset;
358 Если (GetClothCollectionsInternal().IsEmpty())
360   Вызывает UE_LOGF(LogChaosClothAsset, Warning, "Invalid Cloth Collection (no LODs) found while loading Cloth Asset %ls.", *GetFullName())
361   Объявляет — TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>();
362   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
363   Вызывает ClothFacade.DefineSchema()
364   Вызывает GetClothCollectionsInternal().Emplace(MoveTemp(ClothCollection))
368 Объявляет — const int32 NumLods = GetClothCollectionsInternal().Num();
369 Вызывает check(NumLods >= 1)
370 Цикл — for (int32 LODIndex = 0; LODIndex < NumLods; ++LODIndex)
372   Объявляет — const TSharedRef<const FManagedArrayCollection>& ClothCollection = GetClothCollectionsInternal()[LODIndex];
374   Объявляет — const FCollectionClothConstFacade ClothConstFacade(ClothCollection);
375   Если (!ClothConstFacade.IsValid())
377     Вызывает UE_LOGF(LogChaosClothAsset, Warning, "Invalid Cloth Collection found at LOD %i while loading Cloth Asset %ls.", LODIndex, *GetFullName())
378     Объявляет — TSharedRef<FManagedArrayCollection> NewClothCollection = MakeShared<FManagedArrayCollection>();
379     Объявляет — FCollectionClothFacade NewClothFacade = FCollectionClothFacade(NewClothCollection);
380     Вызывает NewClothFacade.DefineSchema()
381     Записывает в GetClothCollectionsInternal()[LODIndex] значение MoveTemp(NewClothCollection)
386 Вызывает ReleaseAsyncProperty(EClothAssetAsyncProperties::ClothCollection, ESkinnedAssetAsyncPropertyLockType::WriteOnly)
389 Вызывает BuildClothSimulationModel()
393 Объявляет — const bool bConvertMinLODData = (MinQualityLevelLOD.PerQuality.Num() == 0 && MinQualityLevelLOD.Default == 0) && (MinLod.PerPlatform.Num() != 0 || MinLod.Default != 0);
394 Если (IsMinLodQualityLevelEnable() && bConvertMinLODData)
396   Объявляет — constexpr bool bRequireAllPlatformsKnownTrue = true;
397   Вызывает MinQualityLevelLOD.ConvertQualityLevelDataUsingCVar(MinLod.PerPlatform, MinLod.Default, bRequireAllPlatformsKnownTrue)
```

<a id="sym-114621"></a>

## UChaosClothAsset::ExecutePostLoadAssetImpl

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 401 · function

```
void UChaosClothAsset::ExecutePostLoadAssetImpl(FSkinnedAssetPostLoadContext & Context)
```

AST · строки 401–413

```
403 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAsset::ExecutePostLoadAssetImpl)
405 Если (!GetOutermost()->bIsCookedForEditor)
407   Если (GetResourceForRendering() == nullptr)
409     Вызывает CacheDerivedData(&Context)
410     Записывает в Context.bHasCachedDerivedData значение true
```

<a id="sym-114622"></a>

## UChaosClothAsset::SetClothCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 417 · function

```
void UChaosClothAsset::SetClothCollections(TArray<TSharedRef<const FManagedArrayCollection>> && InClothCollections,bool bReregisterComponents)
```

AST · строки 417–426

```
419 Вызывает WaitUntilAsyncPropertyReleased(EClothAssetAsyncProperties::ClothCollection, ESkinnedAssetAsyncPropertyLockType::WriteOnly)
421 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ClothCollections = MoveTemp(InClothCollections);
423 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnPropertyChanged(bReregisterComponents);
```

<a id="sym-114623"></a>

## UChaosClothAsset::Build

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 428 · function

```
void UChaosClothAsset::Build(const TArray<TSharedRef<const FManagedArrayCollection>> & InClothCollections,TArray<FChaosClothAssetLodTransitionDataCache> * InOutTransitionCache,FText * ErrorText,FText * VerboseText)
```

AST с фрагментами · строки 428–578

```
434 Объявляет — using namespace UE::Chaos::ClothAsset;
437 Объявляет — TArray<TSharedRef<const FManagedArrayCollection>>& OutClothCollections = GetClothCollectionsInternal();
438 Вызывает OutClothCollections.Reset(InClothCollections.Num())
441 Объявляет — TArray<FSkeletalMaterial>& OutMaterials = GetMaterials();
442 Вызывает OutMaterials.Reset()
445 Объявляет — FSoftObjectPath PhysicsAssetPathName;
446 Цикл — for (int32 LodIndex = 0; LodIndex < InClothCollections.Num(); ++LodIndex)
449   Объявляет — TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>();
450   Объявляет — UE::Chaos::ClothAsset::FCollectionClothFacade ClothFacade(ClothCollection);
451   Вызывает ClothFacade.DefineSchema()
453   Объявляет — const FCollectionClothConstFacade InClothFacade(InClothCollections[LodIndex]);
454   Если (!InClothFacade.HasValidRenderData() && !InClothFacade.HasValidSimulationData())
456     Если (ErrorText && ErrorText->IsEmpty())
458       Записывает в *ErrorText значение LOCTEXT("BuildErrorText", "Invalid LOD.")
459       Если (VerboseText)
461         Записывает в *VerboseText значение FText::Format(LOCTEXT("BuildVerboseTextFirstError", "LOD {0} has no valid data."), LodIndex)
464     Иначе
464       Если (ErrorText && VerboseText)
466         Записывает в *VerboseText значение FText::Format(LOCTEXT("BuildVerboseTextThereafter", "{0}\nLOD {1} has no valid data."), *VerboseText, LodIndex)
470     Вызывает OutClothCollections.Emplace(MoveTemp(ClothCollection))
471     Переходит к следующей итерации — continue;
475   Вызывает ClothFacade.Initialize(InClothFacade)
478   Объявляет — const int32 NumLodMaterials = ClothFacade.GetNumRenderPatterns();
480   Вызывает OutMaterials.Reserve(OutMaterials.Num() + NumLodMaterials)
482   Объявляет — const TConstArrayView<FSoftObjectPath> LodRenderMaterialPathName = ClothFacade.GetRenderMaterialSoftObjectPathName();
483   Цикл — for (int32 LodMaterialIndex = 0; LodMaterialIndex < NumLodMaterials; ++LodMaterialIndex)
485     Объявляет — const FSoftObjectPath& RenderMaterialPathName = LodRenderMaterialPathName[LodMaterialIndex];
487     Если (UMaterialInterface* const Material = Cast<UMaterialInterface>(RenderMaterialPathName.TryLoad()))
489       Вызывает OutMaterials.Emplace(Material, true, false, Material->GetFName())
491     Иначе
493       Вызывает OutMaterials.Emplace()
498   Объявляет — constexpr bool bUpdateExistingProperties = false;
499   Объявляет — Chaos::Softs::FCollectionPropertyMutableFacade PropertyFacade(ClothCollection);
500   Вызывает PropertyFacade.Append(InClothCollections[LodIndex].ToSharedPtr(), bUpdateExistingProperties)
503   Объявляет — FCollectionClothSelectionFacade Selection(ClothCollection);
504   Объявляет — FCollectionClothSelectionConstFacade InSelection(InClothCollections[LodIndex]);
505   Если (InSelection.IsValid())
507     Вызывает Selection.DefineSchema()
508     Объявляет — const TArray<FName> InSelectionNames = InSelection.GetNames();
509     Перебор — for (const FName& InSelectionName : InSelectionNames)
511       Объявляет — const FName SelectionGroup = InSelection.GetSelectionGroup(InSelectionName);
512       Если (SelectionGroup == ClothCollectionGroup::SimVertices3D || SelectionGroup == ClothCollectionGroup::SimFaces)
515         Записывает в Selection.FindOrAddSelectionSet(InSelectionName, SelectionGroup) значение InSelection.GetSelectionSet(InSelectionName)
521   Объявляет — Chaos::Softs::FEmbeddedSpringFacade EmbeddedSpringFacade(ClothCollection.Get(), ClothCollectionGroup::SimVertices3D);
522   Объявляет — const Chaos::Softs::FEmbeddedSpringFacade InEmbeddedSpringFacade(InClothCollections[LodIndex].Get(), ClothCollectionGroup::SimVertices3D);
523   Если (InEmbeddedSpringFacade.IsValid())
525     Вызывает EmbeddedSpringFacade.DefineSchema()
526     Объявляет — constexpr int32 VertexOffset = 0;
527     Вызывает EmbeddedSpringFacade.Append(InEmbeddedSpringFacade, VertexOffset)
531   Если (LodIndex == 0)
533     Объявляет — using namespace ::Chaos::Softs;
534     Записывает в PhysicsAssetPathName значение InClothFacade.GetPhysicsAssetSoftObjectPathName()
535     Объявляет — const FSoftObjectPath& SkeletalMeshPathName = InClothFacade.GetSkeletalMeshSoftObjectPathName();
536     Объявляет — USkeletalMesh* const SkeletalMesh = Cast<USkeletalMesh>(SkeletalMeshPathName.TryLoad());
537     Если (!SkeletalMeshPathName.IsNull() && !SkeletalMesh && ErrorText)
539       Записывает в *ErrorText значение ErrorText->IsEmpty() ? FText::Format(LOCTEXT("BuildErrorTextMissingSkeletalMeshFirstError", "Skeletal Mesh {0} is missing cannot be loaded and used as source skeleton for this asset."), FText::FromString(SkeletalMeshPathName.ToString())) : FText::Format(LOCTEXT("BuildErrorTextMissingSkeletalMeshThereafter", "{0}\nSkeletal Mesh {1} is missing cannot be loaded and used as source skeleton for this asset."), *ErrorText, FText::FromString(SkeletalMeshPathName.ToString()))
545     Вызывает SetSkeleton(SkeletalMesh ? SkeletalMesh->GetSkeleton() : nullptr)
546     Вызывает Super::SetReferenceSkeleton(SkeletalMesh ? &SkeletalMesh->GetRefSkeleton() : nullptr)
550   Объявляет — const bool bHasValidSimSkinweights = Private::HasValidSkinweights(InClothFacade.GetSimBoneIndices(), InClothFacade.GetSimBoneWeights(), &GetRefSkeleton());
551   Объявляет — const bool bHasValidRenderSkinweights = Private::HasValidSkinweights(InClothFacade.GetRenderBoneIndices(), InClothFacade.GetRenderBoneWeights(), &GetRefSkeleton());
552   Если (!ensureAlwaysMsgf(bHasValidSimSkinweights && bHasValidRenderSkinweights, TEXT("A Dataflow node, likely an import node, has generated missing or invalid skin weights in this collection LOD. This must be fixed ASAP!")))
554     Вызывает FClothGeometryTools::BindMeshToRootBone(ClothCollection, !bHasValidSimSkinweights, !bHasValidRenderSkinweights)
557   Вызывает OutClothCollections.Emplace(MoveTemp(ClothCollection))
561 Если (OutClothCollections.Num() < 1)
563   Объявляет — TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>();
564   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
565   Вызывает ClothFacade.DefineSchema()
566   Вызывает OutClothCollections.Emplace(MoveTemp(ClothCollection))
570 Записывает в PhysicsAsset значение Cast<UPhysicsAsset>(PhysicsAssetPathName.TryLoad())
572 Вызывает SetHasVertexColors(true)
575 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Build(InOutTransitionCache);
577 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114624"></a>

## UChaosClothAsset::Build

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 580 · function

```
void UChaosClothAsset::Build(TArray<FChaosClothAssetLodTransitionDataCache> * InOutTransitionCache)
```

AST · строки 580–632

```
582 Объявляет — using namespace UE::Chaos::ClothAsset;
585 Объявляет — const FMultiComponentReregisterContext MultiComponentReregisterContext(GetDependentComponents());
587 Ветка препроцессора — #if WITH_EDITOR
588   Объявляет — FSkinnedAssetAsyncBuildScope AsyncBuildScope(this);
590   Объявляет — FSkinnedAssetBuildContext Context;
591   Вызывает BeginBuildInternal(Context)
592   Ветка препроцессора — #else
593     Вызывает ReleaseResources()
597 Записывает в AssetGuid значение FGuid::NewGuid()
600 Вызывает CalculateInvRefMatrices()
603 Объявляет — const int32 NumLods = FMath::Max(GetClothCollectionsInternal().Num(), 1);
606 Вызывает LODInfo.Reset(NumLods)
607 Вызывает LODInfo.AddDefaulted(NumLods)
610 Вызывает BuildClothSimulationModel(InOutTransitionCache)
612 Ветка препроцессора — #if WITH_EDITOR
614   Вызывает ExecuteBuildInternal(Context)
617   Вызывает CalculateBounds()
620 Если (FApp::CanEverRender())
622   Вызывает InitResources()
625 Ветка препроцессора — #if WITH_EDITOR
626   Вызывает FinishBuildInternal(Context)
630 Объявляет — constexpr bool bReregisterComponents = false;
631 Вызывает OnAssetChanged(bReregisterComponents)
```

<a id="sym-114625"></a>

## UChaosClothAsset::BuildClothSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 634 · function

```
void UChaosClothAsset::BuildClothSimulationModel(TArray<FChaosClothAssetLodTransitionDataCache> * InOutTransitionCache)
```

AST · строки 634–638

```
636 Записывает в ClothSimulationModel значение MakeShared<FChaosClothSimulationModel>(const_cast<const UChaosClothAsset*>(this)->GetClothCollections(), GetRefSkeleton(), InOutTransitionCache)
```

<a id="sym-114626"></a>

## UChaosClothAsset::GetAsyncPropertyName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 640 · function

```
FString UChaosClothAsset::GetAsyncPropertyName(uint64 Property) const
```

AST · строки 640–665

```
644 Объявляет — constexpr uint64 DerivedShift = 32ull;
645 Объявляет — constexpr uint64 BaseMask = (1ull << DerivedShift) - 1ull;
647 Объявляет — FString Result;
648 Если (const uint64 DerivedBits = Property >> DerivedShift)
650   Записывает в Result значение StaticEnum<EClothAssetAsyncProperties>()->GetValueOrBitfieldAsString(DerivedBits)
652 Если (const uint64 BaseBits = Property & BaseMask)
654   Объявляет — const FString BaseName = Super::GetAsyncPropertyName(BaseBits);
655   Если (!BaseName.IsEmpty())
657     Если (!Result.IsEmpty())
659       Обновляет Result операцией += с TEXT("|")
661     Обновляет Result операцией += с BaseName
664 Возвращает Result
```

<a id="sym-114627"></a>

## UChaosClothAsset::GetDerivedDataVersion

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 668 · function

```
const TCHAR * UChaosClothAsset::GetDerivedDataVersion() const
```

AST · строки 668–671

```
670 Возвращает CHAOS_CLOTH_ASSET_DERIVED_DATA_VERSION
```

<a id="sym-114628"></a>

## UChaosClothAsset::CacheDerivedData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 673 · function

```
void UChaosClothAsset::CacheDerivedData(FSkinnedAssetCompilationContext * Context)
```

AST · строки 673–691

```
675 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAsset::CacheDerivedData)
676 Вызывает check(Context)
679 Объявляет — ITargetPlatform* const RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
680 Если (!RunningPlatform)
682   Вызывает UE_LOGF(LogChaosClothAsset, Warning, "[%ls] DDC cache skipped: no running target platform.", *GetName())
683   Завершает вызов без значения
688 Вызывает SetResourceForRendering(MakeUnique<FSkeletalMeshRenderData>())
689 Вызывает PrepareMeshModel()
690 Вызывает GetResourceForRendering()->Cache(RunningPlatform, this, Context)
```

<a id="sym-114629"></a>

## UChaosClothAsset::PrepareMeshModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 693 · function

```
void UChaosClothAsset::PrepareMeshModel()
```

AST с фрагментами · строки 693–712

```
697 Вызывает WaitUntilAsyncPropertyReleased(EClothAssetAsyncProperties::ImportedModel)
698 Вызывает WaitUntilAsyncPropertyReleased(EClothAssetAsyncProperties::ClothCollection, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
700 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const int32 NumLods = FMath::Max(ClothCollections.Num(), 1);
702 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS MeshModel = MakeShared<FSkeletalMeshModel>();
705 Вызывает MeshModel->LODModels.Reset(NumLods)
706 Цикл — for (int32 LodIndex = 0; LodIndex < NumLods; ++LodIndex)
708   Вызывает MeshModel->LODModels.Add(new FSkeletalMeshLODModel())
711 Вызывает UE_LOGF(LogChaosClothAsset, Verbose, "[%ls] PrepareMeshModel: NumLODs=%d.", *GetName(), NumLods)
```

<a id="sym-114630"></a>

## UChaosClothAsset::BuildLODModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 714 · function

```
void UChaosClothAsset::BuildLODModel(FSkeletalMeshRenderData & RenderData,const ITargetPlatform * TargetPlatform,int32 LODIndex)
```

AST · строки 714–718

```
716 Вызывает check(GetImportedModel() && GetImportedModel()->LODModels.IsValidIndex(LODIndex))
717 Вызывает FBuilder::BuildLod(GetImportedModel()->LODModels[LODIndex], *this, LODIndex, TargetPlatform)
```

<a id="sym-114631"></a>

## UChaosClothAsset::BuildDerivedDataKey

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 720 · function

```
FString UChaosClothAsset::BuildDerivedDataKey(const ITargetPlatform * TargetPlatform)
```

AST · строки 720–734

```
722 Объявляет — FString KeySuffix;
723 Обновляет KeySuffix операцией += с AssetGuid.ToString()
728 Вызывает AppendBuildSettingsToDDCKey(KeySuffix, TargetPlatform)
730 Возвращает FDerivedDataCacheInterface::BuildCacheKey( GetDerivedDataPrefix(), GetDerivedDataVersion(), *KeySuffix)
```

<a id="sym-114632"></a>

## UChaosClothAsset::HasValidClothSimulationModels

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 737 · function

```
bool UChaosClothAsset::HasValidClothSimulationModels() const
```

AST · строки 737–740

```
739 Возвращает ClothSimulationModel && ClothSimulationModel->GetNumLods()
```

<a id="sym-114633"></a>

## UChaosClothAsset::SetPhysicsAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 742 · function

```
void UChaosClothAsset::SetPhysicsAsset(UPhysicsAsset * InPhysicsAsset)
```

AST · строки 742–747

```
744 Объявляет — using namespace UE::Chaos::ClothAsset;
746 Записывает в PhysicsAsset значение InPhysicsAsset
```

<a id="sym-114634"></a>

## UChaosClothAsset::SetReferenceSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 749 · function

```
void UChaosClothAsset::SetReferenceSkeleton(const FReferenceSkeleton * ReferenceSkeleton,bool bRebuildModels,bool bRebindMeshes)
```

AST с фрагментами · строки 749–763

```
751 Объявляет — using namespace UE::Chaos::ClothAsset;
754 Вызывает Super::SetReferenceSkeleton(ReferenceSkeleton)
757 Если (bRebuildModels)
759   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Build();
761   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114635"></a>

## UChaosClothAsset::UpdateSkeletonFromCollection

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 765 · function

```
void UChaosClothAsset::UpdateSkeletonFromCollection(bool)
```

AST · строки 765–778

```
767 Объявляет — using namespace UE::Chaos::ClothAsset;
769 Вызывает check(GetClothCollectionsInternal().Num())
770 Объявляет — FCollectionClothConstFacade ClothFacade(GetClothCollectionsInternal()[0]);
771 Вызывает check(ClothFacade.IsValid())
773 Объявляет — const FSoftObjectPath& SkeletalMeshPathName = ClothFacade.GetSkeletalMeshSoftObjectPathName();
774 Объявляет — USkeletalMesh* const SkeletalMesh = Cast<USkeletalMesh>(SkeletalMeshPathName.TryLoad());
776 Вызывает SetSkeleton(SkeletalMesh ? SkeletalMesh->GetSkeleton() : nullptr)
777 Вызывает Super::SetReferenceSkeleton(SkeletalMesh ? &SkeletalMesh->GetRefSkeleton() : nullptr)
```

<a id="sym-114636"></a>

## UChaosClothAsset::CopySimMeshToRenderMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 780 · function

```
void UChaosClothAsset::CopySimMeshToRenderMesh(UMaterialInterface * Material)
```

AST · строки 780–809

```
782 Объявляет — using namespace UE::Chaos::ClothAsset;
783 Вызывает check(GetClothCollectionsInternal().Num())
786 Объявляет — const FSoftObjectPath RenderMaterialPathName = FSoftObjectPath(Material ? Material->GetPathName() : FString(TEXT("/Engine/EditorMaterials/Cloth/CameraLitDoubleSided.CameraLitDoubleSided")));
790 Объявляет — bool bAnyLodHasRenderMesh = false;
791 Перебор — for (TSharedRef<const FManagedArrayCollection>& ClothCollection : GetClothCollectionsInternal())
793   Объявляет — TSharedRef<FManagedArrayCollection> NewClothCollection = MakeShared<FManagedArrayCollection>(*ClothCollection);
794   Объявляет — constexpr bool bSingleRenderPattern = true;
795   Вызывает FClothGeometryTools::CopySimMeshToRenderMesh(NewClothCollection, RenderMaterialPathName, bSingleRenderPattern)
796   Записывает в bAnyLodHasRenderMesh значение bAnyLodHasRenderMesh || FClothGeometryTools::HasRenderMesh(NewClothCollection)
797   Записывает в ClothCollection значение MoveTemp(NewClothCollection)
801 Вызывает Materials.Reset(1)
802 Если (bAnyLodHasRenderMesh)
804   Если (UMaterialInterface* const LoadedMaterial = Cast<UMaterialInterface>(RenderMaterialPathName.TryLoad()))
806     Вызывает Materials.Emplace(LoadedMaterial, true, false, LoadedMaterial->GetFName())
```

<a id="sym-114637"></a>

## UChaosClothAsset::CreatePreviewAssetCopy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAsset.cpp, строка 812 · function

```
UChaosClothAssetBase * UChaosClothAsset::CreatePreviewAssetCopy(UObject * Outer,EObjectFlags Flags) const
```

AST · строки 812–824

```
814 Объявляет — using namespace UE::Chaos::ClothAsset;
816 Объявляет — FSkeletalMeshRenderData* const RenderData = GetResourceForRendering();
817 Объявляет — const bool bHasRenderData = RenderData && RenderData->LODRenderData.Num() && RenderData->LODRenderData[0].GetTotalFaces();
821 Возвращает !bHasRenderData && HasValidClothSimulationModels() ? CreateSimModelPreviewAsset(*this, Outer, Flags, FClothEngineTools::GetSimPreviewMaterial()) : nullptr
```

<a id="sym-114638"></a>

## UE::Chaos::ClothAsset::Private::__anon24d72f210102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 66 · function

```
UE::Chaos::ClothAsset::Private::__anon24d72f210102(IConsoleVariable* )
```

Лямбда AST · строки 66–80

```
65 Захват лямбды — []
67 Ветка препроцессора — #if WITH_EDITOR || PLATFORM_DESKTOP
68   Если (GEngine && GEngine->UseClothAssetMinLODPerQualityLevels)
70     Цикл — for (TObjectIterator<UChaosClothAssetBase> It; It; ++It)
72       Объявляет — UChaosClothAssetBase* ClothAsset = *It;
73       Если (ClothAsset && ClothAsset->GetQualityLevelMinLod().PerQuality.Num() > 0)
75         Объявляет — FSkinnedMeshComponentRecreateRenderStateContext Context(ClothAsset, false);
```

<a id="sym-114639"></a>

## UE::Chaos::ClothAsset::Private::__anon24d72f210202

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 88 · function

```
UE::Chaos::ClothAsset::Private::__anon24d72f210202(TArray<FString> Args, FOutputDevice& Ar)
```

Лямбда AST · строки 88–154

```
87 Захват лямбды — []
89 Если (Args.Num() != 1)
91   Вызывает Ar.Logf(TEXT("Invalid usage, should be: p.ClothAsset.MemoryReport <ObjectName>"))
92   Завершает вызов без значения
95 Объявляет — const FString& ObjectName = Args[0];
96 Объявляет — UChaosClothAssetBase* Obj = FindFirstObject<UChaosClothAssetBase>(*ObjectName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("p.ClothAsset.MemoryReport"));
98 Если (!Obj)
100   Завершает вызов без значения
103 Объявляет — FString MemoryReport;
104 Вызывает MemoryReport.Appendf(TEXT("---- Memory report for [%s] [%s] ----"), *Obj->StaticClass()->GetName(), *Obj->GetName())
106 Объявляет — FResourceSizeEx RenderDataResourceSize;
107 Если (Obj->GetResourceForRendering())
109   Цикл — for (int32 LodIndex = 0; LodIndex < Obj->GetResourceForRendering()->LODRenderData.Num(); ++LodIndex)
111     Объявляет — FResourceSizeEx LODRenderDataResourceSize;
112     Вызывает Obj->GetResourceForRendering()->LODRenderData[LodIndex].GetResourceSizeEx(LODRenderDataResourceSize)
113     Вызывает MemoryReport.Appendf(TEXT("\n LODRenderData LOD%d size: %zu bytes"), LodIndex, LODRenderDataResourceSize.GetTotalMemoryBytes())
116   Вызывает Obj->GetResourceForRendering()->GetResourceSizeEx(RenderDataResourceSize)
118 Вызывает MemoryReport.Appendf(TEXT("\n Total RenderData size: %zu bytes"), RenderDataResourceSize.GetTotalMemoryBytes())
120 Объявляет — FResourceSizeEx ClothSimulationModelsResourceSize;
121 Цикл — for (int32 ModelIndex = 0; ModelIndex < Obj->GetNumClothSimulationModels(); ++ModelIndex)
123   Если (const TSharedPtr<FChaosClothSimulationModel> ClothSimulationModel = ConstCastSharedPtr<FChaosClothSimulationModel>(Obj->GetClothSimulationModel(ModelIndex)))
125     Цикл — for (int32 LodIndex = 0; LodIndex < ClothSimulationModel->GetNumLods(); ++LodIndex)
127       Объявляет — FResourceSizeEx ClothSimulationLodModelResourceSize;
128       Вызывает ClothSimulationModel->ClothSimulationLodModels[LodIndex].GetResourceSizeEx(ClothSimulationLodModelResourceSize)
129       Вызывает MemoryReport.Appendf(TEXT("\n ClothSimulationModel%d LOD%d size: %zu bytes"), ModelIndex, LodIndex, ClothSimulationLodModelResourceSize.GetTotalMemoryBytes())
132     Вызывает ClothSimulationModel->GetResourceSizeEx(ClothSimulationModelsResourceSize)
135 Вызывает MemoryReport.Appendf(TEXT("\n Total ClothSimulationModel(s) size: %zu bytes"), ClothSimulationModelsResourceSize.GetTotalMemoryBytes())
137 Объявляет — const int64 TotalResourceSize = RenderDataResourceSize.GetTotalMemoryBytes() + ClothSimulationModelsResourceSize.GetTotalMemoryBytes();
138 Вызывает MemoryReport.Appendf( TEXT("\n Total resource size for Cloth Asset [%s]: %lld bytes (%.3f MB)"), *Obj->GetName(), TotalResourceSize, (float)TotalResourceSize / (1024.f * 1024.f))
144 Объявляет — FResourceSizeEx CumulativeResourceSize(EResourceSizeMode::EstimatedTotal);
145 Вызывает Obj->GetResourceSizeEx(CumulativeResourceSize)
146 Объявляет — const int64 TotalSize = CumulativeResourceSize.GetTotalMemoryBytes();
147 Вызывает MemoryReport.Appendf( TEXT("\n Total size for Cloth Asset [%s]: %lld bytes (%.3f MB)"), *Obj->GetName(), TotalSize, (float)TotalSize / (1024.f * 1024.f))
153 Вызывает UE_LOGF(LogChaosClothAsset, Display, "\n%ls", *MemoryReport)
```

<a id="sym-114640"></a>

## UChaosClothAssetBase::UChaosClothAssetBase

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 160 · function

```
UChaosClothAssetBase::UChaosClothAssetBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 160–179

```
161 Инициализирует — : Super(ObjectInitializer) PRAGMA_DISABLE_DEPRECATION_WARNINGS , DataflowInstance(this) PRAGMA_ENABLE_DEPRECATION_WARNINGS , MinQualityLevelLOD(0) , DisableBelowMinLodStripping(FPerPlatformBool(false)) , MinLod(0) , bSupportRayTracing(true) , RayTracingMinLOD(0)
173 Вызывает LODInfo.SetNum(1)
176 Вызывает SetReferenceSkeleton(nullptr)
178 Вызывает MinQualityLevelLOD.SetQualityLevelCVarForCooking(UE::Chaos::ClothAsset::Private::MinLodQualityLevelCVarName, UE::Chaos::ClothAsset::Private::MinLodQualityLevelScalabilitySection)
```

<a id="sym-114641"></a>

## UChaosClothAssetBase::SetReferenceSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 181 · function

```
void UChaosClothAssetBase::SetReferenceSkeleton(const FReferenceSkeleton * ReferenceSkeleton)
```

AST · строки 181–203

```
184 Если (ReferenceSkeleton)
186   Записывает в GetRefSkeleton() значение *ReferenceSkeleton
188 Иначе
191   Вызывает GetRefSkeleton().Empty(1)
192   Объявляет — FReferenceSkeletonModifier ReferenceSkeletonModifier(GetRefSkeleton(), nullptr);
194   Объявляет — FMeshBoneInfo MeshBoneInfo;
195   Объявляет — constexpr const TCHAR* RootName = TEXT("Root");
196   Записывает в MeshBoneInfo.ParentIndex значение INDEX_NONE
197   Ветка препроцессора — #if WITH_EDITORONLY_DATA
198     Записывает в MeshBoneInfo.ExportName значение RootName
200   Записывает в MeshBoneInfo.Name значение FName(RootName)
201   Вызывает ReferenceSkeletonModifier.Add(MeshBoneInfo, FTransform::Identity)
```

<a id="sym-114642"></a>

## UChaosClothAssetBase::CreateDataflowContent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 205 · function

```
TObjectPtr<UDataflowBaseContent> UChaosClothAssetBase::CreateDataflowContent()
```

AST · строки 205–217

```
207 Объявляет — TObjectPtr<UDataflowBaseContent> DataflowContent = UE::DataflowContextHelpers::CreateNewDataflowContent<UDataflowBaseContent>(this);
209 Вызывает DataflowContent->SetDataflowOwner(this)
210 Вызывает DataflowContent->SetTerminalAsset(this)
212 Вызывает WriteDataflowContent(DataflowContent)
214 Вызывает DataflowContent->OnContentDataChanged.AddUObject(this, &UChaosClothAssetBase::UpdateSimulationActor)
216 Возвращает DataflowContent
```

<a id="sym-114643"></a>

## UChaosClothAssetBase::WriteDataflowContent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 219 · function

```
void UChaosClothAssetBase::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

AST · строки 219–226

```
221 Если (DataflowContent)
223   Вызывает DataflowContent->SetDataflowAsset(GetDataflowInstance().GetDataflowAsset())
224   Вызывает DataflowContent->SetDataflowTerminal(GetDataflowInstance().GetDataflowTerminal().ToString())
```

<a id="sym-114644"></a>

## UChaosClothAssetBase::ReadDataflowContent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 228 · function

```
void UChaosClothAssetBase::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

AST · строки 228–230

```
229 Пустое тело функции.
```

<a id="sym-114645"></a>

## UChaosClothAssetBase::UpdateSimulationActor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 232 · function

```
void UChaosClothAssetBase::UpdateSimulationActor(TObjectPtr<AActor> & SimulationActor) const
```

AST · строки 232–245

```
234 Объявляет — TInlineComponentArray<UChaosClothComponent*> ChaosClothComponents(SimulationActor);
235 Перебор — for(UChaosClothComponent* ClothComponent : ChaosClothComponents)
237   Если (ClothComponent->GetAsset() == this)
239     Ветка препроцессора — #if WITH_EDITOR
241       Вызывает ClothComponent->UpdateConfigProperties()
```

<a id="sym-114646"></a>

## UChaosClothAssetBase::RegisterOnPackageReloadedDelegate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 248 · function

```
void UChaosClothAssetBase::RegisterOnPackageReloadedDelegate()
```

AST · строки 248–264

```
250 Вызывает UnregisterOnPackageReloadedDelegate()
251 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddWeakLambda(this, [this](const EPackageReloadPhase PackageReloadPhase, FPackageReloadedEvent* PackageReloadedEvent) { UObject* ReloadedObject; if (PackageReloadPhase == EPackageReloadPhase::PostPackageFixup && PackageReloadedEvent && PackageReloadedEvent->GetRepointedObject(this, ReloadedObject)) { if (UChaosClothAssetBase* const ReloadedClothAsset = Cast<UChaosClothAssetBase>(ReloadedObject)) { constexpr bool bReregisterComponents = true; ReloadedClothAsset->OnAssetChanged(bReregisterComponents); } } })
```

<a id="sym-114647"></a>

## UChaosClothAssetBase::RegisterOnPackageReloadedDelegate::__anon24d72f210302

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 252 · function

```
UChaosClothAssetBase::RegisterOnPackageReloadedDelegate::__anon24d72f210302(const EPackageReloadPhase PackageReloadPhase, FPackageReloadedEvent* PackageReloadedEvent)
```

Лямбда AST · строки 252–263

```
251 Захват лямбды — [this]
253 Объявляет — UObject* ReloadedObject;
254 Если (PackageReloadPhase == EPackageReloadPhase::PostPackageFixup && PackageReloadedEvent && PackageReloadedEvent->GetRepointedObject(this, ReloadedObject))
257   Если (UChaosClothAssetBase* const ReloadedClothAsset = Cast<UChaosClothAssetBase>(ReloadedObject))
259     Объявляет — constexpr bool bReregisterComponents = true;
260     Вызывает ReloadedClothAsset->OnAssetChanged(bReregisterComponents)
```

<a id="sym-114648"></a>

## UChaosClothAssetBase::UnregisterOnPackageReloadedDelegate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 266 · function

```
void UChaosClothAssetBase::UnregisterOnPackageReloadedDelegate()
```

Передаёт управление FCoreUObjectDelegates::OnPackageReloaded.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
```

<a id="sym-114649"></a>

## UChaosClothAssetBase::GetDataflowInstance

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 272 · function

```
const FDataflowInstance & UChaosClothAssetBase::GetDataflowInstance() const
```

Границы Ctags с фрагментами · строки 272–277

```
274 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DataflowInstance;
276 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114650"></a>

## UChaosClothAssetBase::GetDataflowInstance

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 279 · function

```
FDataflowInstance & UChaosClothAssetBase::GetDataflowInstance()
```

Границы Ctags с фрагментами · строки 279–284

```
281 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DataflowInstance;
283 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114651"></a>

## UChaosClothAssetBase::BeginDestroy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 286 · function

```
void UChaosClothAssetBase::BeginDestroy()
```

AST · строки 286–298

```
288 Вызывает check(IsInGameThread())
290 Вызывает Super::BeginDestroy()
292 Ветка препроцессора — #if WITH_EDITOR
293   Вызывает UnregisterOnPackageReloadedDelegate()
297 Вызывает ReleaseResources()
```

<a id="sym-114652"></a>

## UChaosClothAssetBase::IsReadyForFinishDestroy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 300 · function

```
bool UChaosClothAssetBase::IsReadyForFinishDestroy()
```

AST · строки 300–311

```
302 Если (!Super::IsReadyForFinishDestroy())
304   Возвращает false
307 Вызывает ReleaseResources()
310 Возвращает ReleaseResourcesFence.IsFenceComplete()
```

<a id="sym-114653"></a>

## UChaosClothAssetBase::Serialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 313 · function

```
void UChaosClothAssetBase::Serialize(FArchive & Ar)
```

AST · строки 313–324

```
315 Вызывает Super::Serialize(Ar)
317 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
319 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AddClothAssetBase)
321   Завершает вызов без значения
323 Операция — Ar << GetRefSkeleton()
```

<a id="sym-114654"></a>

## UChaosClothAssetBase::SyncBPPreviewAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 328 · function

```
void UChaosClothAssetBase::SyncBPPreviewAsset(TSoftObjectPtr<T> & PreviewAsset,const TCHAR * const VarName)
```

AST · строки 328–369

```
334 Если (const UDataflow* const DataflowAsset = GetDataflowInstance().GetDataflowAsset())
336   Если (const UBlueprintGeneratedClass* const BlueprintGeneratedClass = Cast<const UBlueprintGeneratedClass>(DataflowAsset->PreviewBlueprintClass))
338     Если (const UBlueprint* const Blueprint = Cast<const UBlueprint>(BlueprintGeneratedClass->ClassGeneratedBy))
340       Объявляет — FInstancedPropertyBag& BlueprintVariables = GetDataflowInstance().GetPreviewBlueprintVariableOverrides();
342       Если (const FBPVariableDescription* const BPVariableDescription = Blueprint->NewVariables.FindByPredicate([VarName](const FBPVariableDescription& Element) { return Element.VarName == VarName; }))
348         Объявляет — const FName VarGuidAsName(BPVariableDescription->VarGuid.ToString());
349         Если (const TValueOrError<UObject*, EPropertyBagResult> ValueOrError = BlueprintVariables.GetValueObject(VarGuidAsName, T::StaticClass()); ValueOrError.HasValue())
353           Если (T* const Value = Cast<T>(ValueOrError.GetValue()))
355             Если (PreviewAsset.IsNull())
357               Записывает в PreviewAsset значение Value
360           Иначе
362             Вызывает BlueprintVariables.SetValueObject(VarGuidAsName, PreviewAsset.LoadSynchronous())
```

<a id="sym-114655"></a>

## UChaosClothAssetBase::SyncBPPreviewAsset::__anon24d72f210402

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 344 · function

```
UChaosClothAssetBase::SyncBPPreviewAsset::__anon24d72f210402(const FBPVariableDescription& Element)
```

Лямбда AST · строки 344–346

```
343 Захват лямбды — [VarName]
345 Возвращает Element.VarName == VarName
```

<a id="sym-114656"></a>

## UChaosClothAssetBase::PostLoad

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 372 · function

```
void UChaosClothAssetBase::PostLoad()
```

AST · строки 372–383

```
374 Вызывает Super::PostLoad()
376 Вызывает GetDataflowInstance().PostLoad()
378 Ветка препроцессора — #if WITH_EDITORONLY_DATA
380   Вызывает SyncBPPreviewAsset(PreviewSceneSkeletalMesh, TEXT("SkeletalMesh"))
381   Вызывает SyncBPPreviewAsset(PreviewSceneAnimation, TEXT("AnimationAsset"))
```

<a id="sym-114657"></a>

## UChaosClothAssetBase::PostInitProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 385 · function

```
void UChaosClothAssetBase::PostInitProperties()
```

AST · строки 385–395

```
387 Вызывает Super::PostInitProperties()
389 Ветка препроцессора — #if WITH_EDITOR
390   Если (!IsTemplate())
392     Вызывает RegisterOnPackageReloadedDelegate()
```

<a id="sym-114658"></a>

## UChaosClothAssetBase::GetAssetRegistryTags

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 397 · function

```
void UChaosClothAssetBase::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 397–411

```
400 Вызывает UE::Dataflow::InstanceUtils::GetAssetRegistryTags(this, Context)
402 Ветка препроцессора — #if WITH_EDITORONLY_DATA
403   Если (AssetImportData)
406     Вызывает Context.AddTag(FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden))
410 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-114659"></a>

## UChaosClothAssetBase::PostEditChangeProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 414 · function

```
void UChaosClothAssetBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 414–426

```
416 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UChaosClothAssetBase, OverlayMaterial))
419 Вызывает ReregisterComponents()
421 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // This invalidates the IDataflowContentOwner, not the Dataflow itself InvalidateDataflowContents();
425 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-114660"></a>

## UChaosClothAssetBase::GetResourceSizeEx

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 429 · function

```
void UChaosClothAssetBase::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 429–448

```
431 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
433 Если (GetResourceForRendering())
435   Вызывает GetResourceForRendering()->GetResourceSizeEx(CumulativeResourceSize)
438 Если (!GetClass()->HasAnyClassFlags(CLASS_Abstract))
440   Цикл — for (int32 ModelIndex = 0; ModelIndex < GetNumClothSimulationModels(); ++ModelIndex)
442     Если (const TSharedPtr<FChaosClothSimulationModel> ClothSimulationModel = ConstCastSharedPtr<FChaosClothSimulationModel>(GetClothSimulationModel(ModelIndex)))
444       Вызывает ClothSimulationModel->GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-114661"></a>

## UChaosClothAssetBase::GetLODInfo

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 450 · function

```
FSkeletalMeshLODInfo * UChaosClothAssetBase::GetLODInfo(int32 Index)
```

AST · строки 450–453

```
452 Возвращает LODInfo.IsValidIndex(Index) ? &LODInfo[Index] : nullptr
```

<a id="sym-114662"></a>

## UChaosClothAssetBase::GetLODInfo

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 455 · function

```
const FSkeletalMeshLODInfo * UChaosClothAssetBase::GetLODInfo(int32 Index) const
```

AST · строки 455–458

```
457 Возвращает LODInfo.IsValidIndex(Index) ? &LODInfo[Index] : nullptr
```

<a id="sym-114663"></a>

## UChaosClothAssetBase::GetRefSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 460 · function

```
FReferenceSkeleton & UChaosClothAssetBase::GetRefSkeleton()
```

Границы Ctags с фрагментами · строки 460–466

```
462 Вызывает WaitUntilAsyncPropertyReleased(EChaosClothAssetBaseAsyncProperties::RefSkeleton)
463 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RefSkeleton;
465 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114664"></a>

## UChaosClothAssetBase::GetRefSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 467 · function

```
const FReferenceSkeleton & UChaosClothAssetBase::GetRefSkeleton() const
```

Границы Ctags с фрагментами · строки 467–473

```
469 Вызывает WaitUntilAsyncPropertyReleased(EChaosClothAssetBaseAsyncProperties::RefSkeleton, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
470 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RefSkeleton;
472 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114665"></a>

## UChaosClothAssetBase::GetResourceForRendering

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 475 · function

```
FSkeletalMeshRenderData * UChaosClothAssetBase::GetResourceForRendering() const
```

AST · строки 475–479

```
477 Вызывает WaitUntilAsyncPropertyReleased(EChaosClothAssetBaseAsyncProperties::RenderData)
478 Возвращает SkeletalMeshRenderData.Get()
```

<a id="sym-114666"></a>

## UChaosClothAssetBase::GetOverlayMaterial

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 481 · function

```
UMaterialInterface * UChaosClothAssetBase::GetOverlayMaterial() const
```

AST с фрагментами · строки 481–487

```
483 Вызывает WaitUntilAsyncPropertyReleased(EChaosClothAssetBaseAsyncProperties::OverlayMaterial, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
484 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return OverlayMaterial;
486 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114667"></a>

## UChaosClothAssetBase::GetOverlayMaterialMaxDrawDistance

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 489 · function

```
float UChaosClothAssetBase::GetOverlayMaterialMaxDrawDistance() const
```

AST с фрагментами · строки 489–495

```
491 Вызывает WaitUntilAsyncPropertyReleased(EChaosClothAssetBaseAsyncProperties::OverlayMaterialMaxDrawDistance, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
492 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return OverlayMaterialMaxDrawDistance;
494 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114668"></a>

## UChaosClothAssetBase::GetUVChannelData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 497 · function

```
const FMeshUVChannelInfo * UChaosClothAssetBase::GetUVChannelData(int32 MaterialIndex) const
```

AST · строки 497–507

```
499 Если (GetMaterials().IsValidIndex(MaterialIndex))
503   Возвращает &GetMaterials()[MaterialIndex].UVChannelData
506 Возвращает nullptr
```

<a id="sym-114669"></a>

## UChaosClothAssetBase::GetMinLodIdx

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 509 · function

```
int32 UChaosClothAssetBase::GetMinLodIdx(bool bForceLowestLODIdx) const
```

AST · строки 509–519

```
511 Если (IsMinLodQualityLevelEnable())
513   Возвращает bForceLowestLODIdx ? GetQualityLevelMinLod().GetLowestValue() : GetQualityLevelMinLod().GetValue(UE::Chaos::ClothAsset::Private::MinLodQualityLevel)
515 Иначе
517   Возвращает GetMinLod().GetValue()
```

<a id="sym-114670"></a>

## UChaosClothAssetBase::GetHasVertexColors

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 521 · function

```
bool UChaosClothAssetBase::GetHasVertexColors() const
```

AST с фрагментами · строки 521–527

```
523 Вызывает WaitUntilAsyncPropertyReleased(EChaosClothAssetBaseAsyncProperties::HasVertexColors, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
524 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bHasVertexColors != 0;
526 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114671"></a>

## UChaosClothAssetBase::GetPlatformMinLODIdx

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 529 · function

```
int32 UChaosClothAssetBase::GetPlatformMinLODIdx(const ITargetPlatform * TargetPlatform) const
```

AST · строки 529–545

```
531 Ветка препроцессора — #if WITH_EDITOR
532   Вызывает check(TargetPlatform)
533   Если (IsMinLodQualityLevelEnable())
536     Возвращает GetQualityLevelMinLod().GetValueForPlatform(TargetPlatform)
538   Иначе
540     Возвращает GetMinLod().GetValueForPlatform(*TargetPlatform->IniPlatformName())
542   Ветка препроцессора — #else
543     Возвращает 0
```

<a id="sym-114672"></a>

## UChaosClothAssetBase::IsMinLodQualityLevelEnable

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 547 · function

```
bool UChaosClothAssetBase::IsMinLodQualityLevelEnable() const
```

AST · строки 547–550

```
549 Возвращает (GEngine && GEngine->UseClothAssetMinLODPerQualityLevels)
```

<a id="sym-114673"></a>

## UChaosClothAssetBase::SetOverlayMaterial

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 552 · function

```
void UChaosClothAssetBase::SetOverlayMaterial(UMaterialInterface * NewOverlayMaterial)
```

AST с фрагментами · строки 552–558

```
554 Вызывает WaitUntilAsyncPropertyReleased(EChaosClothAssetBaseAsyncProperties::OverlayMaterial)
555 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OverlayMaterial = NewOverlayMaterial;
557 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114674"></a>

## UChaosClothAssetBase::SetOverlayMaterialMaxDrawDistance

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 560 · function

```
void UChaosClothAssetBase::SetOverlayMaterialMaxDrawDistance(float InMaxDrawDistance)
```

AST с фрагментами · строки 560–566

```
562 Вызывает WaitUntilAsyncPropertyReleased(EChaosClothAssetBaseAsyncProperties::OverlayMaterialMaxDrawDistance)
563 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OverlayMaterialMaxDrawDistance = InMaxDrawDistance;
565 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114675"></a>

## UChaosClothAssetBase::SetDataflow

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 568 · function

```
void UChaosClothAssetBase::SetDataflow(UDataflow * InDataflow)
```

AST с фрагментами · строки 568–573

```
570 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DataflowInstance.SetDataflowAsset(InDataflow);
572 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114676"></a>

## UChaosClothAssetBase::GetDataflow

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 575 · function

```
UDataflow * UChaosClothAssetBase::GetDataflow()
```

AST с фрагментами · строки 575–580

```
577 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DataflowInstance.GetDataflowAsset();
579 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114677"></a>

## UChaosClothAssetBase::GetDataflow

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 582 · function

```
const UDataflow * UChaosClothAssetBase::GetDataflow() const
```

AST с фрагментами · строки 582–587

```
584 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DataflowInstance.GetDataflowAsset();
586 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114678"></a>

## UChaosClothAssetBase::InitResources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 589 · function

```
void UChaosClothAssetBase::InitResources()
```

AST · строки 589–600

```
591 Вызывает LLM_SCOPE_BYNAME(TEXT("ClothAsset/InitResources"))
594 Вызывает UpdateUVChannelData(false)
596 Если (SkeletalMeshRenderData.IsValid())
598   Вызывает SkeletalMeshRenderData->InitResources(GetHasVertexColors(), this)
```

<a id="sym-114679"></a>

## UChaosClothAssetBase::ReleaseResources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 602 · function

```
void UChaosClothAssetBase::ReleaseResources()
```

AST · строки 602–617

```
604 Если (SkeletalMeshRenderData && SkeletalMeshRenderData->IsInitialized())
606   Если (GIsEditor && !GIsPlayInEditorWorld)
609     Вызывает FlushRenderingCommands()
612   Вызывает SkeletalMeshRenderData->ReleaseResources()
615   Вызывает ReleaseResourcesFence.BeginFence()
```

<a id="sym-114680"></a>

## UChaosClothAssetBase::CalculateInvRefMatrices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 619 · function

```
void UChaosClothAssetBase::CalculateInvRefMatrices()
```

AST · строки 619–669

```
621 Объявляет — auto GetRefPoseMatrix = [this](int32 BoneIndex)->FMatrix { check(BoneIndex >= 0 && BoneIndex < GetRefSkeleton().GetRawBoneNum()); FTransform BoneTransform = GetRefSkeleton().GetRawRefBonePose()[BoneIndex]; BoneTransform.NormalizeRotation(); // Make sure quaternion is normalized! return BoneTransform.ToMatrixWithScale(); };
629 Объявляет — const int32 NumRealBones = GetRefSkeleton().GetRawBoneNum();
631 Вызывает RefBasesInvMatrix.Empty(NumRealBones)
632 Вызывает RefBasesInvMatrix.AddUninitialized(NumRealBones)
635 Объявляет — TArray<FMatrix> ComposedRefPoseMatrices;
636 Вызывает ComposedRefPoseMatrices.SetNumUninitialized(NumRealBones)
639 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumRealBones; ++BoneIndex)
642   Записывает в ComposedRefPoseMatrices[BoneIndex] значение GetRefPoseMatrix(BoneIndex)
645   Если (BoneIndex > 0)
647     Объявляет — int32 Parent = GetRefSkeleton().GetRawParentIndex(BoneIndex);
648     Записывает в ComposedRefPoseMatrices[BoneIndex] значение ComposedRefPoseMatrices[BoneIndex] * ComposedRefPoseMatrices[Parent]
651   Объявляет — FVector XAxis, YAxis, ZAxis;
652   Вызывает ComposedRefPoseMatrices[BoneIndex].GetScaledAxes(XAxis, YAxis, ZAxis)
653   Если (XAxis.IsNearlyZero(UE_SMALL_NUMBER) && YAxis.IsNearlyZero(UE_SMALL_NUMBER) && ZAxis.IsNearlyZero(UE_SMALL_NUMBER))
658     Вызывает UE_LOGF( LogChaosClothAsset, Warning, "Reference Pose for asset %ls for joint (%ls) includes NIL matrix. Zero scale isn't allowed on ref pose.", *GetPathName(), *GetRefSkeleton().GetBoneName(BoneIndex).ToString())
667   Записывает в RefBasesInvMatrix[BoneIndex] значение FMatrix44f(ComposedRefPoseMatrices[BoneIndex].Inverse())
```

<a id="sym-114681"></a>

## UChaosClothAssetBase::CalculateInvRefMatrices::__anon24d72f210502

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 622 · function

```
FMatrix UChaosClothAssetBase::CalculateInvRefMatrices::__anon24d72f210502(int32 BoneIndex)
```

Лямбда AST · строки 622–627

```
621 Захват лямбды — [this]
623 Вызывает check(BoneIndex >= 0 && BoneIndex < GetRefSkeleton().GetRawBoneNum())
624 Объявляет — FTransform BoneTransform = GetRefSkeleton().GetRawRefBonePose()[BoneIndex];
625 Вызывает BoneTransform.NormalizeRotation()
626 Возвращает BoneTransform.ToMatrixWithScale()
```

<a id="sym-114682"></a>

## UChaosClothAssetBase::SetResourceForRendering

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 671 · function

```
void UChaosClothAssetBase::SetResourceForRendering(TUniquePtr<FSkeletalMeshRenderData> && InSkeletalMeshRenderData)
```

AST · строки 671–675

```
673 Вызывает WaitUntilAsyncPropertyReleased(EChaosClothAssetBaseAsyncProperties::RenderData)
674 Записывает в SkeletalMeshRenderData значение MoveTemp(InSkeletalMeshRenderData)
```

<a id="sym-114683"></a>

## UChaosClothAssetBase::SetPreviewSceneSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 678 · function

```
void UChaosClothAssetBase::SetPreviewSceneSkeletalMesh(USkeletalMesh * Mesh)
```

Выполняет присваивание PreviewSceneSkeletalMesh из Mesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 678–681

```
680 Записывает в PreviewSceneSkeletalMesh значение Mesh
```

<a id="sym-114684"></a>

## UChaosClothAssetBase::GetPreviewSceneSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 683 · function

```
USkeletalMesh * UChaosClothAssetBase::GetPreviewSceneSkeletalMesh() const
```

Возвращает результат PreviewSceneSkeletalMesh.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 683–687

```
686 Возвращает PreviewSceneSkeletalMesh.LoadSynchronous()
```

<a id="sym-114685"></a>

## UChaosClothAssetBase::SetPreviewSceneAnimation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 689 · function

```
void UChaosClothAssetBase::SetPreviewSceneAnimation(UAnimationAsset * Animation)
```

Выполняет присваивание PreviewSceneAnimation из Animation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 689–692

```
691 Записывает в PreviewSceneAnimation значение Animation
```

<a id="sym-114686"></a>

## UChaosClothAssetBase::GetPreviewSceneAnimation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 694 · function

```
UAnimationAsset * UChaosClothAssetBase::GetPreviewSceneAnimation() const
```

Возвращает результат PreviewSceneAnimation.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–698

```
697 Возвращает PreviewSceneAnimation.LoadSynchronous()
```

<a id="sym-114687"></a>

## UChaosClothAssetBase::SetHasVertexColors

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 701 · function

```
void UChaosClothAssetBase::SetHasVertexColors(bool InbHasVertexColors)
```

AST с фрагментами · строки 701–707

```
703 Вызывает WaitUntilAsyncPropertyReleased(EChaosClothAssetBaseAsyncProperties::HasVertexColors)
704 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bHasVertexColors = InbHasVertexColors;
706 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114688"></a>

## UChaosClothAssetBase::GetAsyncPropertyName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 709 · function

```
FString UChaosClothAssetBase::GetAsyncPropertyName(uint64 Property) const
```

AST · строки 709–712

```
711 Возвращает StaticEnum<EChaosClothAssetBaseAsyncProperties>()->GetValueOrBitfieldAsString(Property)
```

<a id="sym-114689"></a>

## UChaosClothAssetBase::BeginPostLoadInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 714 · function

```
void UChaosClothAssetBase::BeginPostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

AST · строки 714–730

```
716 Ветка препроцессора — #if WITH_EDITOR
717   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAssetBase::BeginPostLoadInternal)
719   Вызывает checkf(IsInGameThread(), TEXT("Cannot execute function UChaosClothAssetBase::BeginPostLoadInternal asynchronously. Asset: %s"), *GetFullName())
720   Вызывает SetInternalFlags(EInternalObjectFlags::Async)
723   Вызывает USkinnedAsset::AcquireAsyncProperty()
726   Объявляет — FSkinnedAssetAsyncBuildScope AsyncBuildScope(this);
728   Вызывает BeginPostLoadAssetImpl(Context)
```

<a id="sym-114690"></a>

## UChaosClothAssetBase::ExecutePostLoadInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 732 · function

```
void UChaosClothAssetBase::ExecutePostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

AST · строки 732–742

```
734 Ветка препроцессора — #if WITH_EDITOR
735   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAssetBase::ExecutePostLoadInternal)
738   Объявляет — FSkinnedAssetAsyncBuildScope AsyncBuildScope(this);
740   Вызывает ExecutePostLoadAssetImpl(Context)
```

<a id="sym-114691"></a>

## UChaosClothAssetBase::FinishPostLoadInternal

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 744 · function

```
void UChaosClothAssetBase::FinishPostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

AST · строки 744–777

```
746 Ветка препроцессора — #if WITH_EDITOR
747   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAssetBase::FinishPostLoadInternal)
749   Вызывает checkf(IsInGameThread(), TEXT("Cannot execute function UChaosClothAssetBase::FinishPostLoadInternal asynchronously. Asset: %s"), *GetFullName())
750   Вызывает ClearInternalFlags(EInternalObjectFlags::Async)
753   Объявляет — FSkinnedAssetAsyncBuildScope AsyncBuildScope(this);
756   Если (Context.bHasCachedDerivedData)
758     Вызывает CalculateBounds()
762 Если (FApp::CanEverRender())
764   Вызывает InitResources()
766 Иначе
769   Вызывает UpdateUVChannelData(false)
772 Вызывает CalculateInvRefMatrices()
774 Ветка препроцессора — #if WITH_EDITOR
775   Вызывает USkinnedAsset::ReleaseAsyncProperty()
```

<a id="sym-114692"></a>

## UE::Chaos::ClothAssetBase::Private::FormatDDCKeyTail

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 783 · function

```
FString UE::Chaos::ClothAssetBase::Private::FormatDDCKeyTail(const FString & Key)
```

AST · строки 783–797

```
785 Объявляет — const int32 FirstUnderscore = Key.Find(TEXT("_"));
786 Объявляет — const int32 SecondUnderscore = FirstUnderscore != INDEX_NONE ? Key.Find(TEXT("_"), ESearchCase::CaseSensitive, ESearchDir::FromStart, FirstUnderscore + 1) : INDEX_NONE;
789 Если (SecondUnderscore == INDEX_NONE)
791   Возвращает Key
793 Объявляет — const int32 ThirdUnderscore = Key.Find(TEXT("_"), ESearchCase::CaseSensitive, ESearchDir::FromStart, SecondUnderscore + 1);
794 Возвращает ThirdUnderscore == INDEX_NONE ? Key.Mid(SecondUnderscore + 1) : Key.Mid(SecondUnderscore + 1, ThirdUnderscore - SecondUnderscore - 1)
```

<a id="sym-114693"></a>

## UChaosClothAssetBase::AppendBuildSettingsToDDCKey

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 800 · function

```
void UChaosClothAssetBase::AppendBuildSettingsToDDCKey(FString & InOutKeySuffix,const ITargetPlatform * TargetPlatform)
```

AST с фрагментами · строки 800–829

```
803 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const int32 MaxGPUSkinBones = FGPUBaseSkinVertexFactory::GetMaxGPUSkinBones(TargetPlatform);
805 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InOutKeySuffix += FString::FromInt(MaxGPUSkinBones);
809 Вызывает IMeshBuilderModule::GetForPlatform(TargetPlatform).AppendToDDCKey(InOutKeySuffix, true)
812 Объявляет — const bool bUnlimitedBoneInfluences = FGPUBaseSkinVertexFactory::GetUnlimitedBoneInfluences(TargetPlatform);
813 Обновляет InOutKeySuffix операцией += с bUnlimitedBoneInfluences ? TEXT("1") : TEXT("0")
816 Обновляет InOutKeySuffix операцией += с FString::FromInt( GetDefault<URendererSettings>()->DefaultBoneInfluenceLimit.GetValueForPlatform( *TargetPlatform->IniPlatformName()))
821 Объявляет — TArray<FSkeletalMeshLODInfo>& LODInfos = GetLODInfoArray();
822 Цикл — for (int32 LODIndex = 0; LODIndex < GetLODNum(); ++LODIndex)
824   Вызывает check(LODInfos.IsValidIndex(LODIndex))
825   Объявляет — FSkeletalMeshLODInfo& LOD = LODInfos[LODIndex];
826   Записывает в LOD.BuildGUID значение LOD.ComputeDeriveDataCacheKey(nullptr)
827   Обновляет InOutKeySuffix операцией += с LOD.BuildGUID.ToString(EGuidFormats::Digits)
```

<a id="sym-114694"></a>

## UChaosClothAssetBase::CacheDerivedData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 831 · function

```
void UChaosClothAssetBase::CacheDerivedData(FSkinnedAssetCompilationContext * Context)
```

AST с фрагментами · строки 831–910

```
833 Объявляет — using namespace UE::Chaos::ClothAssetBase::Private;
834 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAssetBase::CacheDerivedData)
839 Объявляет — ITargetPlatform* const RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
840 Если (!RunningPlatform)
842   Вызывает UE_LOGF(LogChaosClothAsset, Warning, "[%ls] DDC fetch skipped: no running target platform.", *GetName())
843   Завершает вызов без значения
846 Объявляет — const FString Key = BuildDerivedDataKey(RunningPlatform);
847 Объявляет — TArray64<uint8> DerivedData;
848 Объявляет — double FetchSeconds = 0.0;
849 Объявляет — bool bHit = false;
851 Объявляет — FScopedDurationTimer Timer(FetchSeconds);
852 Записывает в bHit значение GetDerivedDataCacheRef().GetSynchronous(*Key, DerivedData, GetPathName())
855 Если (bHit)
857   Вызывает SetResourceForRendering(MakeUnique<FSkeletalMeshRenderData>())
858   Объявляет — FLargeMemoryReader Ar(DerivedData.GetData(), DerivedData.Num(), ELargeMemoryReaderFlags::Persistent);
859   Вызывает GetResourceForRendering()->Serialize(Ar, this)
860   Записывает в GetResourceForRendering()->DerivedDataKey значение Key
861   Вызывает UE_LOGF(LogChaosClothAsset, Display, "[%ls] DDC hit: loaded %" INT64_FMT " bytes for [%ls] in %.1f ms (key=%ls).", *GetName(), DerivedData.Num(), *RunningPlatform->PlatformName(), FetchSeconds * 1000.0, *FormatDDCKeyTail(Key))
871   Если (const int32 NumFetchedLODs = FMath::Max(GetResourceForRendering()->LODRenderData.Num(), 1); NumFetchedLODs != LODInfo.Num())
874     Объявляет — const int32 NumPreviousLODInfoEntries = LODInfo.Num();
875     Вызывает LODInfo.SetNum(NumFetchedLODs)
876     Если (!GetResourceForRendering()->LODRenderData.Num())
878       Записывает в GetResourceForRendering()->DerivedDataKey значение BuildDerivedDataKey(RunningPlatform)
880     Иначе
882       Вызывает StoreDerivedData()
887     Если (!IsRunningCookCommandlet())
889       Вызывает UE_LOGF(LogChaosClothAsset, Warning, "[%ls] DDC hit: reconciled LODInfo from %d to %d entries to match the fetched render LODs. The package needs to be re-saved.", *GetName(), NumPreviousLODInfoEntries, NumFetchedLODs)
893     Иначе
895       Вызывает UE_LOGF(LogChaosClothAsset, Display, "[%ls] DDC hit: reconciled LODInfo from %d to %d entries to match the fetched render LODs.", *GetName(), NumPreviousLODInfoEntries, NumFetchedLODs)
901 Иначе
903   Вызывает UE_LOGF(LogChaosClothAsset, Display, "[%ls] DDC miss for [%ls] in %.1f ms (key=%ls).", *GetName(), *RunningPlatform->PlatformName(), FetchSeconds * 1000.0, *FormatDDCKeyTail(Key))
```

<a id="sym-114695"></a>

## UChaosClothAssetBase::StoreDerivedData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 912 · function

```
void UChaosClothAssetBase::StoreDerivedData()
```

AST с фрагментами · строки 912–958

```
914 Объявляет — using namespace UE::Chaos::ClothAssetBase::Private;
915 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAssetBase::StoreDerivedData)
917 Если (!GetResourceForRendering() || GetResourceForRendering()->LODRenderData.Num() == 0)
919   Вызывает UE_LOGF(LogChaosClothAsset, Warning, "[%ls] DDC store skipped: no render data.", *GetName())
920   Завершает вызов без значения
923 Объявляет — ITargetPlatform* const RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
924 Если (!RunningPlatform)
926   Вызывает UE_LOGF(LogChaosClothAsset, Warning, "[%ls] DDC store skipped: no running target platform.", *GetName())
927   Завершает вызов без значения
930 Объявляет — const FString Key = BuildDerivedDataKey(RunningPlatform);
933 Если (GetOutermost() == GetTransientPackage())
935   Записывает в GetResourceForRendering()->DerivedDataKey значение Key
936   Вызывает UE_LOGF(LogChaosClothAsset, Verbose, "[%ls] DDC store skipped: transient asset.", *GetName())
937   Завершает вызов без значения
940 Объявляет — int64 DerivedDataSize = 0;
941 Объявляет — double StoreSeconds = 0.0;
943 Объявляет — FScopedDurationTimer Timer(StoreSeconds);
946 Объявляет — FLargeMemoryWriter Ar(0, /*bIsPersistent=*/true);
947 Вызывает GetResourceForRendering()->Serialize(Ar, this)
948 Записывает в DerivedDataSize значение Ar.TotalSize()
949 Объявляет — TArrayView64<const uint8> ArView(Ar.GetData(), DerivedDataSize);
950 Вызывает GetDerivedDataCacheRef().Put(*Key, ArView, GetPathName())
952 Записывает в GetResourceForRendering()->DerivedDataKey значение Key
954 Вызывает UE_LOGF(LogChaosClothAsset, Display, "[%ls] DDC store: %" INT64_FMT " bytes for [%ls] in %.1f ms (key=%ls).", *GetName(), DerivedDataSize, *RunningPlatform->PlatformName(), StoreSeconds * 1000.0, *FormatDDCKeyTail(Key))
```

<a id="sym-114696"></a>

## UChaosClothAssetBase::PrepareMeshModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 960 · function

```
void UChaosClothAssetBase::PrepareMeshModel()
```

AST · строки 960–974

```
962 Объявляет — const FSkeletalMeshRenderData* const SourceRenderData = GetResourceForRendering();
963 Объявляет — const int32 NumLods = (SourceRenderData && SourceRenderData->LODRenderData.Num() > 0) ? SourceRenderData->LODRenderData.Num() : 1;
966 Записывает в MeshModel значение MakeShared<FSkeletalMeshModel>()
967 Вызывает MeshModel->LODModels.Reset(NumLods)
968 Цикл — for (int32 LodIndex = 0; LodIndex < NumLods; ++LodIndex)
970   Вызывает MeshModel->LODModels.Add(new FSkeletalMeshLODModel())
973 Вызывает UE_LOGF(LogChaosClothAsset, Verbose, "[%ls] PrepareMeshModel: NumLODs=%d.", *GetName(), NumLods)
```

<a id="sym-114697"></a>

## UChaosClothAssetBase::IsInitialBuildDone

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 976 · function

```
bool UChaosClothAssetBase::IsInitialBuildDone() const
```

AST · строки 976–981

```
979 Объявляет — const FSkeletalMeshRenderData* const RenderData = GetResourceForRendering();
980 Возвращает RenderData && !RenderData->DerivedDataKey.IsEmpty()
```

<a id="sym-114698"></a>

## UChaosClothAssetBase::GetPlatformSkeletalMeshRenderData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 983 · function

```
FSkeletalMeshRenderData & UChaosClothAssetBase::GetPlatformSkeletalMeshRenderData(const ITargetPlatform * TargetPlatform,bool bIsSerializeSaving)
```

Границы Ctags · строки 983–1074

```
985 Объявляет — using namespace UE::Chaos::ClothAssetBase::Private;
986 Вызывает check(TargetPlatform)
988 Объявляет — FSkeletalMeshRenderData* const HeadRenderData = GetResourceForRendering();
989 Вызывает check(HeadRenderData)
991 Если (GetOutermost()->bIsCookedForEditor)
994   Вызывает UE_LOGF(LogChaosClothAsset, Verbose, "[%ls] GetPlatformRenderData: cooked-for-editor, returning head for [%ls].", *GetName(), *TargetPlatform->PlatformName())
998   Возвращает *HeadRenderData
1003 Если (HeadRenderData->DerivedDataKey.IsEmpty())
1005   Вызывает UE_LOGF(LogChaosClothAsset, Error, "[%ls] GetPlatformRenderData: asset is unbuilt; returning empty head render data for [%ls] (no per-platform Cache).", *GetName(), *TargetPlatform->PlatformName())
1008   Возвращает *HeadRenderData
1013 Объявляет — const ITargetPlatform* const RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
1014 Вызывает check(RunningPlatform)
1015 Объявляет — const FString RunningPlatformDerivedDataKey = BuildDerivedDataKey(RunningPlatform);
1016 Вызывает checkf(HeadRenderData->DerivedDataKey == RunningPlatformDerivedDataKey, TEXT("Head linked-list render data must hold the running platform's data."))
1019 Объявляет — const FString PlatformDerivedDataKey = BuildDerivedDataKey(TargetPlatform);
1020 Объявляет — FSkeletalMeshRenderData* PlatformRenderData = HeadRenderData;
1021 Цикл с условием — while (PlatformRenderData && PlatformRenderData->DerivedDataKey != PlatformDerivedDataKey)
1023   Записывает в PlatformRenderData значение PlatformRenderData->NextCachedRenderData.Get()
1026 Если (!PlatformRenderData)
1029   Вызывает PrepareMeshModel()
1031   Записывает в PlatformRenderData значение new FSkeletalMeshRenderData()
1033   Объявляет — FSkinnedAssetBuildContext Context;
1034   Записывает в Context.bIsSerializeSaving значение bIsSerializeSaving
1035   Объявляет — double CacheSeconds = 0.0;
1037   Объявляет — FScopedDurationTimer Timer(CacheSeconds);
1038   Вызывает PlatformRenderData->Cache(TargetPlatform, this, &Context)
1041   Вызывает check(PlatformRenderData->DerivedDataKey == PlatformDerivedDataKey)
1043   Вызывает Swap(PlatformRenderData->NextCachedRenderData, HeadRenderData->NextCachedRenderData)
1044   Записывает в HeadRenderData->NextCachedRenderData значение TUniquePtr<FSkeletalMeshRenderData>(PlatformRenderData)
1046   Вызывает UE_LOGF(LogChaosClothAsset, Display, "[%ls] GetPlatformRenderData: built new for [%ls] in %.1f ms (key=%ls).", *GetName(), *TargetPlatform->PlatformName(), CacheSeconds * 1000.0, *FormatDDCKeyTail(PlatformDerivedDataKey))
1053 Иначе
1053   Если (PlatformRenderData == HeadRenderData)
1056     Вызывает UE_LOGF(LogChaosClothAsset, Verbose, "[%ls] GetPlatformRenderData: reusing running-platform head for [%ls].", *GetName(), *TargetPlatform->PlatformName())
1061   Иначе
1063     Вызывает UE_LOGF(LogChaosClothAsset, Display, "[%ls] GetPlatformRenderData: cached hit for [%ls] (key=%ls).", *GetName(), *TargetPlatform->PlatformName(), *FormatDDCKeyTail(PlatformDerivedDataKey))
1071 Вызывает MeshModel.Reset()
1073 Возвращает *PlatformRenderData
```

<a id="sym-114699"></a>

## UChaosClothAssetBase::EstablishCookedHeadKey

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1076 · function

```
void UChaosClothAssetBase::EstablishCookedHeadKey()
```

AST · строки 1076–1096

```
1078 Объявляет — using namespace UE::Chaos::ClothAssetBase::Private;
1079 Вызывает check(GetResourceForRendering())
1082 Если (ITargetPlatform* const RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform())
1084   Объявляет — const FString Key = BuildDerivedDataKey(RunningPlatform);
1085   Записывает в GetResourceForRendering()->DerivedDataKey значение Key
1086   Вызывает UE_LOGF(LogChaosClothAsset, Display, "[%ls] Serialize: cooked load for [%ls] (key=%ls).", *GetName(), *RunningPlatform->PlatformName(), *FormatDDCKeyTail(Key))
1091 Иначе
1093   Вызывает UE_LOGF(LogChaosClothAsset, Display, "[%ls] Serialize: cooked load (no running platform).", *GetName())
```

<a id="sym-114700"></a>

## UChaosClothAssetBase::GetSerializeRenderData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1098 · function

```
FSkeletalMeshRenderData * UChaosClothAssetBase::GetSerializeRenderData(FArchive & Ar)
```

AST · строки 1098–1133

```
1100 Объявляет — using namespace UE::Chaos::ClothAssetBase::Private;
1102 Если (!IsInitialBuildDone())
1104   Вызывает UE_LOGF(LogChaosClothAsset, Error, "[%ls] Serialize: refusing cooked save of unbuilt asset (no DDC entry, no source). The cook will fail for this asset.", *GetName())
1107   Вызывает Ar.SetError()
1108   Возвращает nullptr
1112 Объявляет — constexpr bool bIsSerializeSaving = true;
1113 Объявляет — const ITargetPlatform* const ArchiveCookingTarget = Ar.CookingTarget();
1114 Объявляет — FSkeletalMeshRenderData* LocalRenderData;
1115 Если (ArchiveCookingTarget)
1117   Записывает в LocalRenderData значение &GetPlatformSkeletalMeshRenderData(ArchiveCookingTarget, bIsSerializeSaving)
1119 Иначе
1121   Объявляет — const ITargetPlatform* const RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
1122   Вызывает check(RunningPlatform)
1123   Записывает в LocalRenderData значение &GetPlatformSkeletalMeshRenderData(RunningPlatform, bIsSerializeSaving)
1126 Вызывает UE_LOGF(LogChaosClothAsset, Display, "[%ls] Serialize: cooked save for [%ls] (key=%ls).", *GetName(), ArchiveCookingTarget ? *ArchiveCookingTarget->PlatformName() : TEXT("(running)"), *FormatDDCKeyTail(LocalRenderData->DerivedDataKey))
1132 Возвращает LocalRenderData
```

<a id="sym-114701"></a>

## UChaosClothAssetBase::BeginCacheForCookedPlatformData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1135 · function

```
void UChaosClothAssetBase::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1135–1138

```
1136 Пустое тело функции.
```

<a id="sym-114702"></a>

## UChaosClothAssetBase::IsCachedCookedPlatformDataLoaded

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1140 · function

```
bool UChaosClothAssetBase::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 1140–1151

```
1143 Если (IsCompiling())
1145   Вызывает UE_LOGF(LogChaosClothAsset, Verbose, "[%ls] IsCachedCookedPlatformDataLoaded: waiting on async build.", *GetName())
1146   Возвращает false
1148 Объявляет — constexpr bool bIsSerializeSaving = false;
1149 Вызывает GetPlatformSkeletalMeshRenderData(TargetPlatform, bIsSerializeSaving)
1150 Возвращает true
```

<a id="sym-114703"></a>

## UChaosClothAssetBase::ClearAllCachedCookedPlatformData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1153 · function

```
void UChaosClothAssetBase::ClearAllCachedCookedPlatformData()
```

AST · строки 1153–1161

```
1155 Если (GetResourceForRendering())
1157   Вызывает GetResourceForRendering()->NextCachedRenderData.Reset()
1159 Вызывает MeshModel.Reset()
1160 Вызывает UE_LOGF(LogChaosClothAsset, Display, "[%ls] Cleared cached cooked platform data.", *GetName())
```

<a id="sym-114704"></a>

## UChaosClothAssetBase::ExportToSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1163 · function

```
bool UChaosClothAssetBase::ExportToSkeletalMesh(USkeletalMesh & SkeletalMesh) const
```

AST · строки 1163–1185

```
1165 Объявляет — using namespace UE::Chaos::ClothAsset;
1166 Объявляет — using namespace UE::Geometry;
1168 Объявляет — const TArray<IClothAssetSkeletalMeshConverterClassProvider*> ClassProviders = IModularFeatures::Get().GetModularFeatureImplementations<IClothAssetSkeletalMeshConverterClassProvider>(IClothAssetSkeletalMeshConverterClassProvider::FeatureName);
1170 Если (const IClothAssetSkeletalMeshConverterClassProvider* const ClassProvider = ClassProviders.Num() ? ClassProviders[0] : nullptr)
1172   Если (const TSubclassOf<UClothAssetSkeletalMeshConverter> ClothAssetSkeletalMeshConverterClass = ClassProvider->GetClothAssetSkeletalMeshConverter())
1174     Если (UClothAssetSkeletalMeshConverter* const ClothAssetSkeletalMeshConverter = ClothAssetSkeletalMeshConverterClass->GetDefaultObject<UClothAssetSkeletalMeshConverter>())
1176       Возвращает ClothAssetSkeletalMeshConverter->ExportToSkeletalMesh(*this, SkeletalMesh)
1180 Иначе
1182   Вызывает UE_LOGF(LogChaosClothAsset, Error, "The export to SkeletalMesh has failed: Cannot find a SkeletalMesh converter. Make sure to enable the ChaosClothAssetEditor plugin.")
1184 Возвращает false
```

<a id="sym-114705"></a>

## UChaosClothAssetBase::CreateSimModelPreviewAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1187 · function

```
UChaosClothAssetBase * UChaosClothAssetBase::CreateSimModelPreviewAsset(const UChaosClothAssetBase & SourceAsset,UObject * Outer,EObjectFlags Flags,UMaterialInterface * Material)
```

AST · строки 1187–1228

```
1193 Объявляет — using namespace UE::Chaos::ClothAsset;
1196 Объявляет — TUniquePtr<FSkeletalMeshRenderData> SimRenderData = FClothEngineTools::BuildSimPreviewRenderData(SourceAsset);
1197 Если (!SimRenderData)
1199   Возвращает nullptr
1203 Объявляет — UChaosClothAssetBase* const Preview = NewObject<UChaosClothAssetBase>(Outer, SourceAsset.GetClass(), NAME_None, Flags);
1206 Вызывает Preview->Materials.Reset(1)
1207 Если (Material)
1209   Объявляет — constexpr bool bEnableShadowCasting = true;
1210   Объявляет — constexpr bool bRecomputeTangent = false;
1211   Вызывает Preview->Materials.Emplace(Material, bEnableShadowCasting, bRecomputeTangent, Material->GetFName())
1215 Вызывает Preview->SetReferenceSkeleton(&SourceAsset.GetRefSkeleton())
1216 Вызывает Preview->LODInfo.Reset(1)
1217 Вызывает Preview->LODInfo.AddDefaulted()
1220 Вызывает Preview->SetResourceForRendering(MoveTemp(SimRenderData))
1221 Вызывает Preview->CalculateBounds()
1222 Если (FApp::CanEverRender())
1224   Вызывает Preview->InitResources()
1226 Вызывает Preview->CalculateInvRefMatrices()
1227 Возвращает Preview
```

<a id="sym-114706"></a>

## UChaosClothAssetBase::OnPropertyChanged

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1231 · function

```
void UChaosClothAssetBase::OnPropertyChanged(const bool bReregisterComponents) const
```

AST · строки 1231–1277

```
1234 Объявляет — const FMultiComponentReregisterContext MultiComponentReregisterContext(bReregisterComponents ? GetDependentComponents() : TArray<UActorComponent*>());
1237 Цикл — for (TObjectIterator<UChaosClothComponent> ObjectIterator; ObjectIterator; ++ObjectIterator)
1239   Если (UChaosClothComponent* const Component = *ObjectIterator)
1241     Если (Component->GetAsset() == this)
1243       Вызывает Component->UpdateConfigProperties()
1248 Цикл — for (TObjectIterator<USkeletalMeshComponent> ObjectIterator; ObjectIterator; ++ObjectIterator)
1250   Если (USkeletalMeshComponent* const Component = *ObjectIterator)
1252     Если (Component->GetSkeletalMeshAsset())
1254       Перебор — for (const TObjectPtr<UClothingAssetBase>& ClothingAsset : Component->GetSkeletalMeshAsset()->GetMeshClothingAssets())
1256         Если (const UChaosClothAssetSKMClothingAsset* const ClothAssetSKMClothingAsset = Cast<UChaosClothAssetSKMClothingAsset>(ClothingAsset))
1258           Если (ClothAssetSKMClothingAsset->GetAsset() == this)
1260             Перебор — for (const FClothingSimulationInstance& ClothingSimulationInstance : Component->GetClothingSimulationInstances())
1262               Если (ClothingSimulationInstance.GetClothingSimulationFactory() && ClothingSimulationInstance.GetClothingSimulationFactory()->SupportsAsset(ClothAssetSKMClothingAsset))
1265                 Если (UClothingSimulationInteractor* const ClothingSimulationInteractor = ClothingSimulationInstance.GetClothingSimulationInteractor())
1267                   Вызывает ClothingSimulationInteractor->ClothConfigUpdated()
```

<a id="sym-114707"></a>

## UChaosClothAssetBase::OnAssetChanged

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1279 · function

```
void UChaosClothAssetBase::OnAssetChanged(const bool bReregisterComponents) const
```

AST · строки 1279–1301

```
1282 Объявляет — const FMultiComponentReregisterContext MultiComponentReregisterContext(bReregisterComponents ? GetDependentComponents() : TArray<UActorComponent*>());
1284 Ветка препроцессора — #if WITH_EDITOR
1285   Цикл — for (TObjectIterator<UChaosClothAssetSKMClothingAsset> ObjectIterator; ObjectIterator; ++ObjectIterator)
1287     Если (UChaosClothAssetSKMClothingAsset* const ClothingAsset = *ObjectIterator)
1289       Если (ClothingAsset->GetAsset() == this)
1291         Объявляет — constexpr bool bReregisterComponentsFromclothingAsset = false;
1292         Вызывает ClothingAsset->OnAssetChanged(bReregisterComponentsFromclothingAsset)
1298   Объявляет — FPropertyChangedEvent EmptyEvent(nullptr);
1299   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(const_cast<UChaosClothAssetBase*>(this), EmptyEvent)
```

<a id="sym-114708"></a>

## UChaosClothAssetBase::ReregisterComponents

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1303 · function

```
void UChaosClothAssetBase::ReregisterComponents() const
```

AST · строки 1303–1307

```
1306 Объявляет — FMultiComponentReregisterContext MultiComponentReregisterContext(GetDependentComponents());
```

<a id="sym-114709"></a>

## UChaosClothAssetBase::GetDependentComponents

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1309 · function

```
TArray<UActorComponent * > UChaosClothAssetBase::GetDependentComponents() const
```

AST · строки 1309–1348

```
1311 Объявляет — TArray<UActorComponent*> DependentComponents;
1314 Цикл — for (TObjectIterator<UChaosClothComponent> ObjectIterator; ObjectIterator; ++ObjectIterator)
1316   Если (UChaosClothComponent* const Component = *ObjectIterator)
1318     Если (Component->GetAsset() == this)
1320       Вызывает DependentComponents.Emplace(Component)
1325 Цикл — for (TObjectIterator<UChaosClothAssetSKMClothingAsset> ObjectIterator; ObjectIterator; ++ObjectIterator)
1327   Если (UChaosClothAssetSKMClothingAsset* const ClothingAsset = *ObjectIterator)
1329     Если (ClothingAsset->GetAsset() == this)
1331       Если (USkeletalMesh* const OwnerMesh = Cast<USkeletalMesh>(ClothingAsset->GetOuter()))
1333         Цикл — for (TObjectIterator<USkeletalMeshComponent> It; It; ++It)
1335           Если (USkeletalMeshComponent* const Component = *It)
1337             Если (Component->GetSkeletalMeshAsset() == OwnerMesh)
1339               Вызывает DependentComponents.AddUnique(Component)
1347 Возвращает DependentComponents
```

<a id="sym-114710"></a>

## UChaosClothAssetBase::CalculateBounds

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBase.cpp, строка 1350 · function

```
void UChaosClothAssetBase::CalculateBounds()
```

AST · строки 1350–1365

```
1352 Объявляет — FBox BoundingBox(ForceInit);
1353 Если (FSkeletalMeshRenderData* const RenderData = GetResourceForRendering())
1355   Перебор — for (const FSkeletalMeshLODRenderData& LOD : RenderData->LODRenderData)
1357     Объявляет — const FPositionVertexBuffer& PositionVertexBuffer = LOD.StaticVertexBuffers.PositionVertexBuffer;
1358     Цикл — for (uint32 VertexIndex = 0; VertexIndex < PositionVertexBuffer.GetNumVertices(); ++VertexIndex)
1360       Обновляет BoundingBox операцией += с FVector(PositionVertexBuffer.VertexPosition(VertexIndex))
1364 Записывает в Bounds значение FBoxSphereBounds(BoundingBox)
```

<a id="sym-114711"></a>

## UE::Chaos::ClothAsset::Private::GetNumVertices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBuilder.cpp, строка 31 · function

```
int32 UE::Chaos::ClothAsset::Private::GetNumVertices(const UChaosClothAsset & ClothAsset,int32 LodIndex)
```

AST · строки 31–37

```
33 Объявляет — const TSharedPtr<const FChaosClothSimulationModel> ClothSimulationModel = ClothAsset.GetClothSimulationModel();
34 Возвращает ClothSimulationModel && ClothSimulationModel->IsValidLodIndex(LodIndex) ? ClothSimulationModel->GetNumVertices(LodIndex) : 0
```

<a id="sym-114712"></a>

## UE::Chaos::ClothAsset::Private::GetSimPositions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBuilder.cpp, строка 39 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::Private::GetSimPositions(const UChaosClothAsset & ClothAsset,int32 LodIndex)
```

AST · строки 39–45

```
41 Объявляет — const TSharedPtr<const FChaosClothSimulationModel> ClothSimulationModel = ClothAsset.GetClothSimulationModel();
42 Возвращает ClothSimulationModel && ClothSimulationModel->IsValidLodIndex(LodIndex) ? ClothSimulationModel->GetPositions(LodIndex) : TConstArrayView<FVector3f>()
```

<a id="sym-114713"></a>

## UE::Chaos::ClothAsset::Private::GetSimIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBuilder.cpp, строка 47 · function

```
TConstArrayView<uint32> UE::Chaos::ClothAsset::Private::GetSimIndices(const UChaosClothAsset & ClothAsset,int32 LodIndex)
```

AST · строки 47–53

```
49 Объявляет — const TSharedPtr<const FChaosClothSimulationModel> ClothSimulationModel = ClothAsset.GetClothSimulationModel();
50 Возвращает ClothSimulationModel && ClothSimulationModel->IsValidLodIndex(LodIndex) ? ClothSimulationModel->GetIndices(LodIndex) : TConstArrayView<uint32>()
```

<a id="sym-114714"></a>

## UE::Chaos::ClothAsset::Private::ConformSkinWeightsToMaxInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBuilder.cpp, строка 55 · function

```
int32 UE::Chaos::ClothAsset::Private::ConformSkinWeightsToMaxInfluences(const TArray<int32> & InBoneIndices,const TArray<float> & InBoneWeights,TArray<int32> & OutBoneIndices,TArray<float> & OutBoneWeights,int32 MaxInfluences)
```

AST · строки 55–107

```
62 Вызывает check(InBoneIndices.Num() == InBoneWeights.Num())
63 Объявляет — const int32 NumInfluences = InBoneIndices.Num();
66 Объявляет — TArray<int32, TInlineAllocator<MAX_TOTAL_INFLUENCES>> SortedInfluences;
67 Вызывает SortedInfluences.Reserve(NumInfluences)
68 Цикл — for (int32 Index = 0; Index < NumInfluences; ++Index)
70   Вызывает SortedInfluences.Add(Index)
72 Вызывает SortedInfluences.Sort([&InBoneWeights](int32 Index0, int32 Index1) { return InBoneWeights[Index0] > InBoneWeights[Index1]; })
75 Вызывает OutBoneIndices.Reset(MAX_TOTAL_INFLUENCES)
76 Вызывает OutBoneWeights.Reset(MAX_TOTAL_INFLUENCES)
78 Объявляет — float BoneWeightsSum = 0.f;
80 Цикл — for (int32 Index = 0; Index < FMath::Min(NumInfluences, MaxInfluences); ++Index)
82   Объявляет — const float BoneWeight = InBoneWeights[SortedInfluences[Index]];
84   Если (!FMath::IsNearlyZero(BoneWeight))
86     Вызывает OutBoneIndices.Add(InBoneIndices[SortedInfluences[Index]])
87     Вызывает OutBoneWeights.Add(BoneWeight)
88     Обновляет BoneWeightsSum операцией += с BoneWeight
90   Иначе
92     Выходит из ближайшего цикла или switch — break;
95 Вызывает check(OutBoneIndices.Num() == OutBoneWeights.Num())
97 Если (BoneWeightsSum != 0.f && !FMath::IsNearlyEqual(BoneWeightsSum, 1.f))
99   Объявляет — const float BoneWeightsSumRecip = 1.f / BoneWeightsSum;
100   Перебор — for (float& OutBoneWeight : OutBoneWeights)
102     Обновляет OutBoneWeight операцией *= с BoneWeightsSumRecip
106 Возвращает OutBoneWeights.Num()
```

<a id="sym-114715"></a>

## UE::Chaos::ClothAsset::Private::ConformSkinWeightsToMaxInfluences::__anon1e877c2d0102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBuilder.cpp, строка 72 · function

```
UE::Chaos::ClothAsset::Private::ConformSkinWeightsToMaxInfluences::__anon1e877c2d0102(int32 Index0, int32 Index1)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [&InBoneWeights]
72 Возвращает InBoneWeights[Index0] > InBoneWeights[Index1]
```

<a id="sym-114716"></a>

## UChaosClothAsset::FBuilder::BuildLod

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBuilder.cpp, строка 110 · function

```
void UChaosClothAsset::FBuilder::BuildLod(FSkeletalMeshLODModel & LODModel,const UChaosClothAsset & ClothAsset,int32 LodIndex,const ITargetPlatform * TargetPlatform)
```

Границы Ctags с фрагментами · строки 110–550

```
112 Объявляет — using namespace UE::Chaos::ClothAsset;
113 Объявляет — using namespace ::Chaos::Softs;
115 Вызывает check(TargetPlatform)
118 Вызывает LODModel.Empty()
121 Записывает в LODModel.MaxImportVertex значение 0
124 Записывает в LODModel.NumTexCoords значение 1
127 Записывает в LODModel.NumVertices значение 0
130 Объявляет — int32 MaterialOffset = 0;
131 Цикл — for (int32 CollectionIndex = 0; CollectionIndex < LodIndex; ++CollectionIndex)
133   Объявляет — const TSharedRef<const FManagedArrayCollection> ClothCollection = ClothAsset.GetClothCollections()[CollectionIndex];
134   Объявляет — const FCollectionClothConstFacade ClothFacade(ClothCollection);
135   Обновляет MaterialOffset операцией += с ClothFacade.GetNumRenderPatterns()
138 Объявляет — const TSharedRef<const FManagedArrayCollection> ClothCollection = ClothAsset.GetClothCollections()[LodIndex];
140 Объявляет — const FCollectionClothConstFacade ClothFacade(ClothCollection);
143 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
146 Объявляет — const ClothingMeshUtils::ClothMeshDesc SourceMesh( Private::GetSimPositions(ClothAsset, LodIndex), Private::GetSimIndices(ClothAsset, LodIndex));
149 Объявляет — const bool bIsValidSourceMesh = (SourceMesh.GetPositions().Num() > 0);
151 Объявляет — const int32 NumLodSimVertices = Private::GetNumVertices(ClothAsset, LodIndex);
154 Объявляет — FCollectionPropertyConstFacade Properties(ClothCollection);
155 Объявляет — const FPointWeightMap MaxDistances = FClothEngineTools::GetMaxDistanceWeightMap(ClothFacade, Properties, NumLodSimVertices);
157 Объявляет — const int32 NumRenderVertices = ClothFacade.GetNumRenderVertices();
158 Вызывает LODModel.MeshToImportVertexMap.Reserve(NumRenderVertices)
161 Объявляет — const int32 NumSections = ClothFacade.GetNumRenderPatterns();
162 Вызывает LODModel.Sections.SetNum(NumSections)
164 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ClothAssetBuildLOD", "Building Cloth Asset LOD sections..."));
165 Вызывает SlowTask.MakeDialogDelayed(1.f)
167 Объявляет — const TConstArrayView<int32> RecomputeTangent = ClothFacade.GetUserDefinedAttribute<int32>(TEXT("RecomputeTangents"), ClothCollectionGroup::RenderPatterns);
169 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
170 Вызывает PendingTasks.Reserve(NumSections)
171 Объявляет — int32 BaseIndex = 0;
173 Объявляет — TArray<TSet<FBoneIndexType>> ActiveBoneIndicesArray;
175 Вызывает ActiveBoneIndicesArray.SetNum(FMath::Max(NumSections, 1))
178 Операция — struct FSkeletalMeshLODModelData { TArray<uint32> IndexBuffer; TArray<int32> MeshToImportVertexMap; int32 MaxImportVertex; uint32 NumTexCoords; }
186 Объявляет — TArray <FSkeletalMeshLODModelData> LODModelDatas;
187 Вызывает LODModelDatas.SetNum(NumSections)
190 Объявляет — UE::FMutex SourceMeshMutex;
191 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
194   Объявляет — TSet<FBoneIndexType>& ActiveBoneIndices = ActiveBoneIndicesArray[SectionIndex];
195   Вызывает ActiveBoneIndices.Reserve(ClothAsset.GetRefSkeleton().GetNum())
197   Объявляет — FCollectionClothRenderPatternConstFacade RenderPatternFacade = ClothFacade.GetRenderPattern(SectionIndex);
198   Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
199   Записывает в Section.OriginalDataSectionIndex значение SectionIndex
200   Объявляет — const int32 NumVertices = RenderPatternFacade.GetNumRenderVertices();
201   Объявляет — const int32 NumFaces = RenderPatternFacade.GetNumRenderFaces();
202   Объявляет — const int32 NumIndices = NumFaces * 3;
204   Записывает в Section.BaseIndex значение (uint32)BaseIndex
205   Обновляет BaseIndex операцией += с NumIndices
206   Записывает в Section.BaseVertexIndex значение LODModel.NumVertices
207   Обновляет LODModel.NumVertices операцией += с (uint32)NumVertices
209   Объявляет — FSkeletalMeshLODModelData& LODModelData = LODModelDatas[SectionIndex];
211   Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, // Instance data per thread, data that are not shared through different threads [SectionIndex, &Section, NumFaces, NumIndices, &LODModelData, &ActiveBoneIndices, // Const data that should not be modified or protected data by mutex. &ClothFacade, MaterialOffset, &ClothAsset, &RecomputeTangent, &MeshUtilities, bIsValidSourceMesh, &SourceMesh, &SourceMeshMutex, TargetPlatform, LodIndex, MaxDistances]() { FCollectionClothRenderPatternConstFacade RenderPatternFacade = ClothFacade.GetRenderPattern(SectionIndex); const int32 MaterialIndex = MaterialOffset + SectionIndex; if (!ClothAsset.GetMaterials().IsValidIndex(MaterialIndex)) { const FString MaterialPath = RenderPatternFacade.GetRenderMaterialSoftObjectPathName().ToString(); UE_LOGF(LogChaosClothAsset, Warning, "Cloth Asset BuildLod: Pattern %d in LOD %d has invalid material index. Material index is %d, asset has %d materials. Expected material path for this pattern: %ls", SectionIndex, LodIndex, MaterialIndex, ClothAsset.GetMaterials().Num(), *MaterialPath); } // Build the section face data (indices) Section.MaterialIndex = (uint16)MaterialIndex; Section.bRecomputeTangent = RecomputeTangent.IsValidIndex(MaterialIndex) && RecomputeTangent[MaterialIndex]; Section.RecomputeTangentsVertexMaskChannel = ESkinVertexColorChannel::None; Section.NumTriangles = (uint32)NumFaces; TArray<uint32> Indices; Indices.SetNumUninitialized(NumIndices); const TConstArrayView<FIntVector3> PatternRenderIndices = RenderPatternFacade.GetRenderIndices(); for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex) { const FIntVector3& RenderIndices = PatternRenderIndices[FaceIndex]; for (int32 VertexIndex = 0; VertexIndex < 3; ++VertexIndex) { const int32 RenderIndex = RenderIndices[VertexIndex]; Indices[FaceIndex * 3 + VertexIndex] = (uint32)RenderIndex; } } MeshUtilities.CacheOptimizeIndexBuffer(Indices); LODModelData.IndexBuffer.Append(MoveTemp(Indices)); // Build the section vertex data const int32 NumVertices = RenderPatternFacade.GetNumRenderVertices(); Section.SoftVertices.SetNumUninitialized(NumVertices); Section.NumVertices = NumVertices; const int32 PatternVertexOffset = RenderPatternFacade.GetRenderVerticesOffset(); checkSlow(Section.BaseVertexIndex == PatternVertexOffset); // Otherwise Section's Indices don't match RenderPattern indices // Map reference skeleton bone index to the index in the section's bone map
			TMap<FBoneIndexType, FBoneIndexType> ReferenceToSectionBoneMap;

			// Track how many bones we added to the section's bone map so far int CurSectionBoneMapNum = 0; const TConstArrayView<FVector3f> PatternRenderPosition = RenderPatternFacade.GetRenderPosition(); const TConstArrayView<FVector3f> PatternRenderTangentU = RenderPatternFacade.GetRenderTangentU(); const TConstArrayView<FVector3f> PatternRenderTangentV = RenderPatternFacade.GetRenderTangentV(); const TConstArrayView<FVector3f> PatternRenderNormal = RenderPatternFacade.GetRenderNormal(); const TConstArrayView<FLinearColor> PatternRenderColor = RenderPatternFacade.GetRenderColor(); const TConstArrayView<TArray<FVector2f>> PatternRenderUVs = RenderPatternFacade.GetRenderUVs(); const TConstArrayView<TArray<int32>> PatternRenderBoneIndices = RenderPatternFacade.GetRenderBoneIndices(); const TConstArrayView<TArray<float>> PatternRenderBoneWeights = RenderPatternFacade.GetRenderBoneWeights(); LODModelData.NumTexCoords = 1; for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex) { // Save the original indices for the newly added vertices LODModelData.MeshToImportVertexMap.Add(VertexIndex + PatternVertexOffset); LODModelData.MaxImportVertex = VertexIndex + PatternVertexOffset; FSoftSkinVertex& SoftVertex = Section.SoftVertices[VertexIndex]; SoftVertex.Position = PatternRenderPosition[VertexIndex]; SoftVertex.TangentX = PatternRenderTangentU[VertexIndex]; SoftVertex.TangentY = PatternRenderTangentV[VertexIndex]; SoftVertex.TangentZ = PatternRenderNormal[VertexIndex]; constexpr bool bSRGB = false; // Avoid linear to srgb conversion SoftVertex.Color = PatternRenderColor[VertexIndex].ToFColor(bSRGB); const TArray<FVector2f>& RenderUVs = PatternRenderUVs[VertexIndex]; FMemory::Memzero(SoftVertex.UVs, sizeof(SoftVertex.UVs)); const int32 NumTexCoords = FMath::Min(RenderUVs.Num(), (int32)MAX_TEXCOORDS); for (int32 TexCoord = 0; TexCoord < NumTexCoords; ++TexCoord) { SoftVertex.UVs[TexCoord] = RenderUVs[TexCoord]; } LODModelData.NumTexCoords = FMath::Max(LODModelData.NumTexCoords, (uint32)NumTexCoords); // Conform to the platform max number of influences const int32 MaxBoneInfluencesFromUnlimitedBoneInfluences = FGPUBaseSkinVertexFactory::GetUnlimitedBoneInfluences(TargetPlatform) ? MAX_TOTAL_INFLUENCES : EXTRA_BONE_INFLUENCES; const int32 MaxBoneInfluencesFromPlatformProjectSettings = FGPUBaseSkinVertexFactory::GetBoneInfluenceLimitForAsset(0, TargetPlatform); const int32 MaxNumInfluences = FMath::Min(MaxBoneInfluencesFromUnlimitedBoneInfluences, MaxBoneInfluencesFromPlatformProjectSettings); TArray<int32> BoneIndices; TArray<float> BoneWeights; const int32 NumInfluences = Private::ConformSkinWeightsToMaxInfluences( PatternRenderBoneIndices[VertexIndex], PatternRenderBoneWeights[VertexIndex], BoneIndices, BoneWeights, MaxNumInfluences); // Add all of the bones that have non-zero influence to the section's bone map and keep track of the order
				// that we added the reference bone via CurSectionBoneMapNum
				for (int32 Influence = 0; Influence < NumInfluences; ++Influence)
				{
					const FBoneIndexType InfluenceBone = (FBoneIndexType)BoneIndices[Influence];

					if (ReferenceToSectionBoneMap.Contains(InfluenceBone) == false)
					{
						ReferenceToSectionBoneMap.Add(InfluenceBone, CurSectionBoneMapNum);
						++CurSectionBoneMapNum;
					}
				}

				int32 Influence = 0;
				for (; Influence < NumInfluences; ++Influence)
				{
					const FBoneIndexType InfluenceBone = (FBoneIndexType)BoneIndices[Influence];
					const float InWeight = BoneWeights[Influence];
					const uint16 InfluenceWeight = static_cast<uint16>(InWeight * static_cast<float>(UE::AnimationCore::MaxRawBoneWeight) + 0.5f);

					// FSoftSkinVertex::InfluenceBones contain indices into the section's bone map and not the reference // skeleton, so we need to remap const FBoneIndexType* const MappedIndexPtr = ReferenceToSectionBoneMap.Find(InfluenceBone); // ReferenceToSectionBoneMap should always contain InfluenceBone since it was added above checkSlow(MappedIndexPtr); if (MappedIndexPtr != nullptr) { SoftVertex.InfluenceBones[Influence] = *MappedIndexPtr; SoftVertex.InfluenceWeights[Influence] = InfluenceWeight; } } for (; Influence < MAX_TOTAL_INFLUENCES; ++Influence) { SoftVertex.InfluenceBones[Influence] = 0; SoftVertex.InfluenceWeights[Influence] = 0; } } // Initialize the section bone map Section.BoneMap.SetNumUninitialized(ReferenceToSectionBoneMap.Num()); for (const TPair<FBoneIndexType, FBoneIndexType>& Pair : ReferenceToSectionBoneMap) { Section.BoneMap[Pair.Value] = Pair.Key; } ActiveBoneIndices.Append(Section.BoneMap); // Update max bone influences Section.CalcMaxBoneInfluences(); Section.CalcUse16BitBoneIndex(); // Setup clothing data if (bIsValidSourceMesh) { Section.ClothMappingDataLODs.SetNum(1); // TODO: LODBias maps for raytracing Section.ClothingData.AssetLodIndex = LodIndex; Section.ClothingData.AssetGuid = ClothAsset.AssetGuid; // There is only one cloth asset, Section.CorrespondClothAssetIndex = 0; // this one const int32 RenderDeformerNumInfluences = RenderPatternFacade.GetRenderDeformerNumInfluences(); if (RenderDeformerNumInfluences > 0) { TArray<FMeshToMeshVertData>& MeshToMeshVertData = Section.ClothMappingDataLODs[0]; MeshToMeshVertData.SetNumUninitialized(RenderDeformerNumInfluences * NumVertices); const TConstArrayView<TArray<FVector4f>> RenderDeformerPositionBaryCoordsAndDist = RenderPatternFacade.GetRenderDeformerPositionBaryCoordsAndDist(); const TConstArrayView<TArray<FVector4f>> RenderDeformerNormalBaryCoordsAndDist = RenderPatternFacade.GetRenderDeformerNormalBaryCoordsAndDist(); const TConstArrayView<TArray<FVector4f>> RenderDeformerTangentBaryCoordsAndDist = RenderPatternFacade.GetRenderDeformerTangentBaryCoordsAndDist(); const TConstArrayView<TArray<FIntVector3>> RenderDeformerSimIndices3D = RenderPatternFacade.GetRenderDeformerSimIndices3D(); const TConstArrayView<TArray<float>> RenderDeformerWeight = RenderPatternFacade.GetRenderDeformerWeight(); const TConstArrayView<float> RenderDeformerSkinningBlend = RenderPatternFacade.GetRenderDeformerSkinningBlend(); for (int32 Index = 0; Index < NumVertices; ++Index) { const uint16 SkinningBlend = (uint16)(FMath::Clamp(RenderDeformerSkinningBlend[Index], 0.f, 1.f) * (float)TNumericLimits<uint16>::Max()); check(RenderDeformerPositionBaryCoordsAndDist[Index].Num() == RenderDeformerNumInfluences); check(RenderDeformerNormalBaryCoordsAndDist[Index].Num() == RenderDeformerNumInfluences); check(RenderDeformerTangentBaryCoordsAndDist[Index].Num() == RenderDeformerNumInfluences); check(RenderDeformerSimIndices3D[Index].Num() == RenderDeformerNumInfluences); check(RenderDeformerWeight[Index].Num() == RenderDeformerNumInfluences); for (int32 Influence = 0; Influence < RenderDeformerNumInfluences; ++Influence) { const int32 InfluenceIndex = Index * RenderDeformerNumInfluences + Influence; MeshToMeshVertData[InfluenceIndex].PositionBaryCoordsAndDist = RenderDeformerPositionBaryCoordsAndDist[Index][Influence]; MeshToMeshVertData[InfluenceIndex].NormalBaryCoordsAndDist = RenderDeformerNormalBaryCoordsAndDist[Index][Influence]; MeshToMeshVertData[InfluenceIndex].TangentBaryCoordsAndDist = RenderDeformerTangentBaryCoordsAndDist[Index][Influence]; MeshToMeshVertData[InfluenceIndex].Weight = RenderDeformerWeight[Index][Influence]; const FIntVector3& SimIndices3D = RenderDeformerSimIndices3D[Index][Influence]; MeshToMeshVertData[InfluenceIndex].SourceMeshVertIndices[0] = (uint16)SimIndices3D[0]; MeshToMeshVertData[InfluenceIndex].SourceMeshVertIndices[1] = (uint16)SimIndices3D[1]; MeshToMeshVertData[InfluenceIndex].SourceMeshVertIndices[2] = (uint16)SimIndices3D[2]; MeshToMeshVertData[InfluenceIndex].SourceMeshVertIndices[3] = SkinningBlend; } } } else { // No mapping found in the collection, create them from scratch TArray<FVector3f> SectionRenderPositions; TArray<FVector3f> SectionRenderNormals; TArray<FVector3f> SectionRenderTangents; SectionRenderPositions.Reserve(NumVertices); SectionRenderNormals.Reserve(NumVertices); SectionRenderTangents.Reserve(NumVertices); for (const FSoftSkinVertex& SoftVert : Section.SoftVertices) { SectionRenderPositions.Add(SoftVert.Position); SectionRenderNormals.Add(SoftVert.TangentZ); SectionRenderTangents.Add(SoftVert.TangentX); } TArray<uint32> SectionRenderIndices; SectionRenderIndices.Reserve(NumIndices); const TArrayView<uint32> SectionIndexBuffer(LODModelData.IndexBuffer.GetData(), NumIndices); for (const uint32 LodModelVertIndex : SectionIndexBuffer) { SectionRenderIndices.Add(LodModelVertIndex - Section.BaseVertexIndex); } const ClothingMeshUtils::ClothMeshDesc TargetMesh( SectionRenderPositions, SectionRenderNormals, SectionRenderTangents, SectionRenderIndices); // SourceMesh has mutable AAbbtree which is modified so this function cannot be multi threaded SourceMeshMutex.Lock(); PRAGMA_DISABLE_DEPRECATION_WARNINGS ClothingMeshUtils::GenerateMeshToMeshVertData( Section.ClothMappingDataLODs[0], TargetMesh, SourceMesh, &MaxDistances, ClothAsset.bSmoothTransition_DEPRECATED, ClothAsset.bUseMultipleInfluences_DEPRECATED, ClothAsset.SkinningKernelRadius_DEPRECATED); PRAGMA_ENABLE_DEPRECATION_WARNINGS SourceMeshMutex.Unlock(); } } // Compute the overlapping vertices map (inspired from MeshUtilities::BuildSkeletalMesh) const TArray<FSoftSkinVertex>& SoftVertices = Section.SoftVertices; typedef TPair<float, int32> FIndexAndZ; // Acceleration structure, list of vertex Z / index pairs TArray<FIndexAndZ> IndexAndZs; IndexAndZs.Reserve(NumVertices); for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex) { const FVector3f& Position = SoftVertices[VertexIndex].Position; const float Z = 0.30f * Position.X + 0.33f * Position.Y + 0.37f * Position.Z; IndexAndZs.Emplace(Z, VertexIndex); } IndexAndZs.Sort([](const FIndexAndZ& A, const FIndexAndZ& B) { return A.Key < B.Key; }); for (int32 Index0 = 0; Index0 < IndexAndZs.Num(); ++Index0) { const float Z0 = IndexAndZs[Index0].Key; const uint32 VertexIndex0 = IndexAndZs[Index0].Value; const FVector3f& Position0 = SoftVertices[VertexIndex0].Position; // Only need to search forward, since we add pairs both ways for (int32 Index1 = Index0 + 1; Index1 < IndexAndZs.Num() && FMath::Abs(IndexAndZs[Index1].Key - Z0) <= THRESH_POINTS_ARE_SAME; ++Index1) { const uint32 VertexIndex1 = IndexAndZs[Index1].Value; const FVector3f& Position1 = SoftVertices[VertexIndex1].Position; if (PointsEqual(Position0, Position1)) { // Add to the overlapping map TArray<int32>& SrcValueArray = Section.OverlappingVertices.FindOrAdd(VertexIndex0); SrcValueArray.Add(VertexIndex1); TArray<int32>& IterValueArray = Section.OverlappingVertices.FindOrAdd(VertexIndex1); IterValueArray.Add(VertexIndex0); } } } });
504   Вызывает PendingTasks.Add(PendingTask)
506 Вызывает UE::Tasks::Wait(PendingTasks)
508 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
510   Объявляет — FSkeletalMeshLODModelData& LODModelData = LODModelDatas[SectionIndex];
511   Вызывает LODModel.IndexBuffer.Append(MoveTemp(LODModelData.IndexBuffer))
512   Записывает в LODModel.NumTexCoords значение FMath::Max(LODModel.NumTexCoords, LODModelData.NumTexCoords)
513   Вызывает LODModel.MeshToImportVertexMap.Append(MoveTemp(LODModelData.MeshToImportVertexMap))
514   Записывает в LODModel.MaxImportVertex значение LODModelData.MaxImportVertex
516   Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
519   Вызывает FSkelMeshSourceSectionUserData::GetSourceSectionUserData(LODModel.UserSectionsData, Section)
523 Цикл — for (int32 SectionIndex = 1; SectionIndex < NumSections; ++SectionIndex)
525   Вызывает ActiveBoneIndicesArray[0].Append(MoveTemp(ActiveBoneIndicesArray[SectionIndex]))
529 Записывает в LODModel.ActiveBoneIndices значение ActiveBoneIndicesArray[0].Array()
532 Вызывает ClothAsset.GetRefSkeleton().EnsureParentsExistAndSort(LODModel.ActiveBoneIndices)
533 Вызывает LODModel.ActiveBoneIndices.Shrink()
536 Записывает в LODModel.RequiredBones значение LODModel.ActiveBoneIndices
538 Если (const TSharedPtr<const FChaosClothSimulationModel> ClothSimulationModel = ClothAsset.GetClothSimulationModel())
540   Если (ensure(ClothSimulationModel->IsValidLodIndex(LodIndex)))
542     Вызывает ActiveBoneIndicesArray[0].Append(ClothSimulationModel->ClothSimulationLodModels[LodIndex].RequiredExtraBoneIndices)
544     Записывает в LODModel.RequiredBones значение ActiveBoneIndicesArray[0].Array()
546     Вызывает ClothAsset.GetRefSkeleton().EnsureParentsExistAndSort(LODModel.RequiredBones)
547     Вызывает LODModel.RequiredBones.Shrink()
```

<a id="sym-114717"></a>

## UChaosClothAsset::FBuilder::BuildLod::__anon1e877c2d0202

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBuilder.cpp, строка 216 · function

```
UChaosClothAsset::FBuilder::BuildLod::__anon1e877c2d0202()
```

Лямбда AST с фрагментами · строки 216–502

```
213 Захват лямбды — [SectionIndex, &Section, NumFaces, NumIndices, &LODModelData, &ActiveBoneIndices, // Const data that should not be modified or protected data by mutex. &ClothFacade, MaterialOffset, &ClothAsset, &RecomputeTangent, &MeshUtilities, bIsValidSourceMesh, &SourceMesh, &SourceMeshMutex, TargetPlatform, LodIndex, MaxDistances]
217 Объявляет — FCollectionClothRenderPatternConstFacade RenderPatternFacade = ClothFacade.GetRenderPattern(SectionIndex);
219 Объявляет — const int32 MaterialIndex = MaterialOffset + SectionIndex;
220 Если (!ClothAsset.GetMaterials().IsValidIndex(MaterialIndex))
222   Объявляет — const FString MaterialPath = RenderPatternFacade.GetRenderMaterialSoftObjectPathName().ToString();
223   Вызывает UE_LOGF(LogChaosClothAsset, Warning, "Cloth Asset BuildLod: Pattern %d in LOD %d has invalid material index. Material index is %d, asset has %d materials. Expected material path for this pattern: %ls", SectionIndex, LodIndex, MaterialIndex, ClothAsset.GetMaterials().Num(), *MaterialPath)
228 Записывает в Section.MaterialIndex значение (uint16)MaterialIndex
230 Записывает в Section.bRecomputeTangent значение RecomputeTangent.IsValidIndex(MaterialIndex) && RecomputeTangent[MaterialIndex]
231 Записывает в Section.RecomputeTangentsVertexMaskChannel значение ESkinVertexColorChannel::None
233 Записывает в Section.NumTriangles значение (uint32)NumFaces
235 Объявляет — TArray<uint32> Indices;
236 Вызывает Indices.SetNumUninitialized(NumIndices)
238 Объявляет — const TConstArrayView<FIntVector3> PatternRenderIndices = RenderPatternFacade.GetRenderIndices();
240 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
242   Объявляет — const FIntVector3& RenderIndices = PatternRenderIndices[FaceIndex];
243   Цикл — for (int32 VertexIndex = 0; VertexIndex < 3; ++VertexIndex)
245     Объявляет — const int32 RenderIndex = RenderIndices[VertexIndex];
246     Записывает в Indices[FaceIndex * 3 + VertexIndex] значение (uint32)RenderIndex
250 Вызывает MeshUtilities.CacheOptimizeIndexBuffer(Indices)
252 Вызывает LODModelData.IndexBuffer.Append(MoveTemp(Indices))
255 Объявляет — const int32 NumVertices = RenderPatternFacade.GetNumRenderVertices();
257 Вызывает Section.SoftVertices.SetNumUninitialized(NumVertices)
258 Записывает в Section.NumVertices значение NumVertices
260 Объявляет — const int32 PatternVertexOffset = RenderPatternFacade.GetRenderVerticesOffset();
261 Вызывает checkSlow(Section.BaseVertexIndex == PatternVertexOffset)
264 Объявляет — TMap<FBoneIndexType, FBoneIndexType> ReferenceToSectionBoneMap;
267 Объявляет — int CurSectionBoneMapNum = 0;
269 Объявляет — const TConstArrayView<FVector3f> PatternRenderPosition = RenderPatternFacade.GetRenderPosition();
270 Объявляет — const TConstArrayView<FVector3f> PatternRenderTangentU = RenderPatternFacade.GetRenderTangentU();
271 Объявляет — const TConstArrayView<FVector3f> PatternRenderTangentV = RenderPatternFacade.GetRenderTangentV();
272 Объявляет — const TConstArrayView<FVector3f> PatternRenderNormal = RenderPatternFacade.GetRenderNormal();
273 Объявляет — const TConstArrayView<FLinearColor> PatternRenderColor = RenderPatternFacade.GetRenderColor();
274 Объявляет — const TConstArrayView<TArray<FVector2f>> PatternRenderUVs = RenderPatternFacade.GetRenderUVs();
275 Объявляет — const TConstArrayView<TArray<int32>> PatternRenderBoneIndices = RenderPatternFacade.GetRenderBoneIndices();
276 Объявляет — const TConstArrayView<TArray<float>> PatternRenderBoneWeights = RenderPatternFacade.GetRenderBoneWeights();
278 Записывает в LODModelData.NumTexCoords значение 1
279 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
282   Вызывает LODModelData.MeshToImportVertexMap.Add(VertexIndex + PatternVertexOffset)
283   Записывает в LODModelData.MaxImportVertex значение VertexIndex + PatternVertexOffset
285   Объявляет — FSoftSkinVertex& SoftVertex = Section.SoftVertices[VertexIndex];
287   Записывает в SoftVertex.Position значение PatternRenderPosition[VertexIndex]
288   Записывает в SoftVertex.TangentX значение PatternRenderTangentU[VertexIndex]
289   Записывает в SoftVertex.TangentY значение PatternRenderTangentV[VertexIndex]
290   Записывает в SoftVertex.TangentZ значение PatternRenderNormal[VertexIndex]
292   Объявляет — constexpr bool bSRGB = false;
293   Записывает в SoftVertex.Color значение PatternRenderColor[VertexIndex].ToFColor(bSRGB)
295   Объявляет — const TArray<FVector2f>& RenderUVs = PatternRenderUVs[VertexIndex];
296   Вызывает FMemory::Memzero(SoftVertex.UVs, sizeof(SoftVertex.UVs))
297   Объявляет — const int32 NumTexCoords = FMath::Min(RenderUVs.Num(), (int32)MAX_TEXCOORDS);
298   Цикл — for (int32 TexCoord = 0; TexCoord < NumTexCoords; ++TexCoord)
300     Записывает в SoftVertex.UVs[TexCoord] значение RenderUVs[TexCoord]
302   Записывает в LODModelData.NumTexCoords значение FMath::Max(LODModelData.NumTexCoords, (uint32)NumTexCoords)
305   Объявляет — const int32 MaxBoneInfluencesFromUnlimitedBoneInfluences = FGPUBaseSkinVertexFactory::GetUnlimitedBoneInfluences(TargetPlatform) ? MAX_TOTAL_INFLUENCES : EXTRA_BONE_INFLUENCES;
306   Объявляет — const int32 MaxBoneInfluencesFromPlatformProjectSettings = FGPUBaseSkinVertexFactory::GetBoneInfluenceLimitForAsset(0, TargetPlatform);
307   Объявляет — const int32 MaxNumInfluences = FMath::Min(MaxBoneInfluencesFromUnlimitedBoneInfluences, MaxBoneInfluencesFromPlatformProjectSettings);
309   Объявляет — TArray<int32> BoneIndices;
310   Объявляет — TArray<float> BoneWeights;
311   Объявляет — const int32 NumInfluences = Private::ConformSkinWeightsToMaxInfluences( PatternRenderBoneIndices[VertexIndex], PatternRenderBoneWeights[VertexIndex], BoneIndices, BoneWeights, MaxNumInfluences);
320   Цикл — for (int32 Influence = 0; Influence < NumInfluences; ++Influence)
322     Объявляет — const FBoneIndexType InfluenceBone = (FBoneIndexType)BoneIndices[Influence];
324     Если (ReferenceToSectionBoneMap.Contains(InfluenceBone) == false)
326       Вызывает ReferenceToSectionBoneMap.Add(InfluenceBone, CurSectionBoneMapNum)
327       Операция — ++CurSectionBoneMapNum
331   Объявляет — int32 Influence = 0;
332   Цикл — for (; Influence < NumInfluences; ++Influence)
334     Объявляет — const FBoneIndexType InfluenceBone = (FBoneIndexType)BoneIndices[Influence];
335     Объявляет — const float InWeight = BoneWeights[Influence];
336     Объявляет — const uint16 InfluenceWeight = static_cast<uint16>(InWeight * static_cast<float>(UE::AnimationCore::MaxRawBoneWeight) + 0.5f);
340     Объявляет — const FBoneIndexType* const MappedIndexPtr = ReferenceToSectionBoneMap.Find(InfluenceBone);
343     Вызывает checkSlow(MappedIndexPtr)
344     Если (MappedIndexPtr != nullptr)
346       Записывает в SoftVertex.InfluenceBones[Influence] значение *MappedIndexPtr
347       Записывает в SoftVertex.InfluenceWeights[Influence] значение InfluenceWeight
351   Цикл — for (; Influence < MAX_TOTAL_INFLUENCES; ++Influence)
353     Записывает в SoftVertex.InfluenceBones[Influence] значение 0
354     Записывает в SoftVertex.InfluenceWeights[Influence] значение 0
359 Вызывает Section.BoneMap.SetNumUninitialized(ReferenceToSectionBoneMap.Num())
360 Перебор — for (const TPair<FBoneIndexType, FBoneIndexType>& Pair : ReferenceToSectionBoneMap)
362   Записывает в Section.BoneMap[Pair.Value] значение Pair.Key
365 Вызывает ActiveBoneIndices.Append(Section.BoneMap)
368 Вызывает Section.CalcMaxBoneInfluences()
369 Вызывает Section.CalcUse16BitBoneIndex()
372 Если (bIsValidSourceMesh)
374   Вызывает Section.ClothMappingDataLODs.SetNum(1)
376   Записывает в Section.ClothingData.AssetLodIndex значение LodIndex
377   Записывает в Section.ClothingData.AssetGuid значение ClothAsset.AssetGuid
378   Записывает в Section.CorrespondClothAssetIndex значение 0
380   Объявляет — const int32 RenderDeformerNumInfluences = RenderPatternFacade.GetRenderDeformerNumInfluences();
381   Если (RenderDeformerNumInfluences > 0)
383     Объявляет — TArray<FMeshToMeshVertData>& MeshToMeshVertData = Section.ClothMappingDataLODs[0];
384     Вызывает MeshToMeshVertData.SetNumUninitialized(RenderDeformerNumInfluences * NumVertices)
386     Объявляет — const TConstArrayView<TArray<FVector4f>> RenderDeformerPositionBaryCoordsAndDist = RenderPatternFacade.GetRenderDeformerPositionBaryCoordsAndDist();
387     Объявляет — const TConstArrayView<TArray<FVector4f>> RenderDeformerNormalBaryCoordsAndDist = RenderPatternFacade.GetRenderDeformerNormalBaryCoordsAndDist();
388     Объявляет — const TConstArrayView<TArray<FVector4f>> RenderDeformerTangentBaryCoordsAndDist = RenderPatternFacade.GetRenderDeformerTangentBaryCoordsAndDist();
389     Объявляет — const TConstArrayView<TArray<FIntVector3>> RenderDeformerSimIndices3D = RenderPatternFacade.GetRenderDeformerSimIndices3D();
390     Объявляет — const TConstArrayView<TArray<float>> RenderDeformerWeight = RenderPatternFacade.GetRenderDeformerWeight();
391     Объявляет — const TConstArrayView<float> RenderDeformerSkinningBlend = RenderPatternFacade.GetRenderDeformerSkinningBlend();
393     Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
395       Объявляет — const uint16 SkinningBlend = (uint16)(FMath::Clamp(RenderDeformerSkinningBlend[Index], 0.f, 1.f) * (float)TNumericLimits<uint16>::Max());
397       Вызывает check(RenderDeformerPositionBaryCoordsAndDist[Index].Num() == RenderDeformerNumInfluences)
398       Вызывает check(RenderDeformerNormalBaryCoordsAndDist[Index].Num() == RenderDeformerNumInfluences)
399       Вызывает check(RenderDeformerTangentBaryCoordsAndDist[Index].Num() == RenderDeformerNumInfluences)
400       Вызывает check(RenderDeformerSimIndices3D[Index].Num() == RenderDeformerNumInfluences)
401       Вызывает check(RenderDeformerWeight[Index].Num() == RenderDeformerNumInfluences)
403       Цикл — for (int32 Influence = 0; Influence < RenderDeformerNumInfluences; ++Influence)
405         Объявляет — const int32 InfluenceIndex = Index * RenderDeformerNumInfluences + Influence;
407         Записывает в MeshToMeshVertData[InfluenceIndex].PositionBaryCoordsAndDist значение RenderDeformerPositionBaryCoordsAndDist[Index][Influence]
408         Записывает в MeshToMeshVertData[InfluenceIndex].NormalBaryCoordsAndDist значение RenderDeformerNormalBaryCoordsAndDist[Index][Influence]
409         Записывает в MeshToMeshVertData[InfluenceIndex].TangentBaryCoordsAndDist значение RenderDeformerTangentBaryCoordsAndDist[Index][Influence]
410         Записывает в MeshToMeshVertData[InfluenceIndex].Weight значение RenderDeformerWeight[Index][Influence]
411         Объявляет — const FIntVector3& SimIndices3D = RenderDeformerSimIndices3D[Index][Influence];
412         Записывает в MeshToMeshVertData[InfluenceIndex].SourceMeshVertIndices[0] значение (uint16)SimIndices3D[0]
413         Записывает в MeshToMeshVertData[InfluenceIndex].SourceMeshVertIndices[1] значение (uint16)SimIndices3D[1]
414         Записывает в MeshToMeshVertData[InfluenceIndex].SourceMeshVertIndices[2] значение (uint16)SimIndices3D[2]
415         Записывает в MeshToMeshVertData[InfluenceIndex].SourceMeshVertIndices[3] значение SkinningBlend
419   Иначе
422     Объявляет — TArray<FVector3f> SectionRenderPositions;
423     Объявляет — TArray<FVector3f> SectionRenderNormals;
424     Объявляет — TArray<FVector3f> SectionRenderTangents;
425     Вызывает SectionRenderPositions.Reserve(NumVertices)
426     Вызывает SectionRenderNormals.Reserve(NumVertices)
427     Вызывает SectionRenderTangents.Reserve(NumVertices)
428     Перебор — for (const FSoftSkinVertex& SoftVert : Section.SoftVertices)
430       Вызывает SectionRenderPositions.Add(SoftVert.Position)
431       Вызывает SectionRenderNormals.Add(SoftVert.TangentZ)
432       Вызывает SectionRenderTangents.Add(SoftVert.TangentX)
434     Объявляет — TArray<uint32> SectionRenderIndices;
435     Вызывает SectionRenderIndices.Reserve(NumIndices)
436     Объявляет — const TArrayView<uint32> SectionIndexBuffer(LODModelData.IndexBuffer.GetData(), NumIndices);
437     Перебор — for (const uint32 LodModelVertIndex : SectionIndexBuffer)
439       Вызывает SectionRenderIndices.Add(LodModelVertIndex - Section.BaseVertexIndex)
442     Объявляет — const ClothingMeshUtils::ClothMeshDesc TargetMesh( SectionRenderPositions, SectionRenderNormals, SectionRenderTangents, SectionRenderIndices);
449     Вызывает SourceMeshMutex.Lock()
450     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ClothingMeshUtils::GenerateMeshToMeshVertData( Section.ClothMappingDataLODs[0], TargetMesh, SourceMesh, &MaxDistances, ClothAsset.bSmoothTransition_DEPRECATED, ClothAsset.bUseMultipleInfluences_DEPRECATED, ClothAsset.SkinningKernelRadius_DEPRECATED);
459     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SourceMeshMutex.Unlock();
465 Объявляет — const TArray<FSoftSkinVertex>& SoftVertices = Section.SoftVertices;
467 Операция — typedef TPair<float, int32> FIndexAndZ;
468 Объявляет — TArray<FIndexAndZ> IndexAndZs;
469 Вызывает IndexAndZs.Reserve(NumVertices)
470 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
472   Объявляет — const FVector3f& Position = SoftVertices[VertexIndex].Position;
474   Объявляет — const float Z = 0.30f * Position.X + 0.33f * Position.Y + 0.37f * Position.Z;
475   Вызывает IndexAndZs.Emplace(Z, VertexIndex)
477 Вызывает IndexAndZs.Sort([](const FIndexAndZ& A, const FIndexAndZ& B) { return A.Key < B.Key; })
479 Цикл — for (int32 Index0 = 0; Index0 < IndexAndZs.Num(); ++Index0)
481   Объявляет — const float Z0 = IndexAndZs[Index0].Key;
482   Объявляет — const uint32 VertexIndex0 = IndexAndZs[Index0].Value;
483   Объявляет — const FVector3f& Position0 = SoftVertices[VertexIndex0].Position;
486   Цикл — for (int32 Index1 = Index0 + 1; Index1 < IndexAndZs.Num() && FMath::Abs(IndexAndZs[Index1].Key - Z0) <= THRESH_POINTS_ARE_SAME; ++Index1)
488     Объявляет — const uint32 VertexIndex1 = IndexAndZs[Index1].Value;
489     Объявляет — const FVector3f& Position1 = SoftVertices[VertexIndex1].Position;
491     Если (PointsEqual(Position0, Position1))
494       Объявляет — TArray<int32>& SrcValueArray = Section.OverlappingVertices.FindOrAdd(VertexIndex0);
495       Вызывает SrcValueArray.Add(VertexIndex1)
497       Объявляет — TArray<int32>& IterValueArray = Section.OverlappingVertices.FindOrAdd(VertexIndex1);
498       Вызывает IterValueArray.Add(VertexIndex0)
```

<a id="sym-114718"></a>

## UChaosClothAsset::FBuilder::BuildLod::__anon1e877c2d0202::__anon1e877c2d0302

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBuilder.cpp, строка 477 · function

```
UChaosClothAsset::FBuilder::BuildLod::__anon1e877c2d0202::__anon1e877c2d0302(const FIndexAndZ& A, const FIndexAndZ& B)
```

Лямбда AST · строки 477–477

```
477 Захват лямбды — []
477 Возвращает A.Key < B.Key
```

<a id="sym-114719"></a>

## UChaosClothAsset::FBuilder::BuildLod

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetBuilder.h, строка 15 · prototype

```
void UChaosClothAsset::FBuilder::BuildLod(FSkeletalMeshLODModel & LODModel,const UChaosClothAsset & ClothAsset,int32 LodIndex,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0115.md#sym-114716)

Комментарий исходника

```
Build a FSkeletalMeshLODModel out of the cloth asset for the specified LOD index and specified platform.
```

<a id="sym-114720"></a>

## UE::Chaos::ClothAsset::Private::GetValueWithAlias

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 145 · function

```
T UE::Chaos::ClothAsset::Private::GetValueWithAlias(TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> & PropertyFacade,const FName PropertyName,const T & DefaultValue,const TFunctionRef<T (int32 KeyIndex)> & GetValue)
```

AST · строки 145–169

```
147 Вызывает check(PropertyFacade)
149 Объявляет — const int32 KeyIndex = PropertyFacade->GetKeyNameIndex(PropertyName);
150 Если (KeyIndex != INDEX_NONE)
152   Возвращает GetValue(KeyIndex)
156 Если (const TArray<FName>* FoundAliases = Aliases.Find(PropertyName))
158   Перебор — for (const FName& FoundAlias : *FoundAliases)
160     Объявляет — const int32 KeyIndex = PropertyFacade->GetKeyNameIndex(FoundAlias);
161     Если (KeyIndex != INDEX_NONE)
163       Возвращает GetValue(KeyIndex)
168 Возвращает DefaultValue
```

<a id="sym-114721"></a>

## UE::Chaos::ClothAsset::Private::SetValueWithAlias

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 171 · function

```
void UE::Chaos::ClothAsset::Private::SetValueWithAlias(TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> & PropertyFacade,const FName PropertyName,const TFunctionRef<void (const FName &)> & SetValue)
```

AST · строки 171–185

```
173 Вызывает check(PropertyFacade)
174 Если (const TArray<FName>* FoundAliases = Aliases.Find(PropertyName))
176   Перебор — for (const FName& FoundAlias : *FoundAliases)
178     Вызывает SetValue(FoundAlias)
181 Иначе
183   Вызывает SetValue(PropertyName)
```

<a id="sym-114722"></a>

## UChaosClothAssetInteractor::SetProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 188 · function

```
void UChaosClothAssetInteractor::SetProperties(const TArray<TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade>> & InCollectionPropertyFacades)
```

AST · строки 188–195

```
190 Вызывает CollectionPropertyFacades.Reset(InCollectionPropertyFacades.Num())
191 Перебор — for (const TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade>& InFacade : InCollectionPropertyFacades)
193   Вызывает CollectionPropertyFacades.Emplace(InFacade)
```

<a id="sym-114723"></a>

## UChaosClothAssetInteractor::ResetProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 197 · function

```
void UChaosClothAssetInteractor::ResetProperties()
```

Передаёт управление CollectionPropertyFacades.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает CollectionPropertyFacades.Reset()
```

<a id="sym-114724"></a>

## UChaosClothAssetInteractor::GetAllPropertyNames

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 202 · function

```
TArray<FName> UChaosClothAssetInteractor::GetAllPropertyNames(int32 LODIndex) const
```

AST · строки 202–258

```
204 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
206 Объявляет — TSet<FName> Keys;
207 Если (LODIndex == INDEX_NONE)
209   Цикл — for (int32 Index = 0; Index < CollectionPropertyFacades.Num(); ++Index)
211     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[Index].Pin())
213       Если (Keys.IsEmpty())
216         Вызывает Keys.Reserve(PropertyFacade->Num() + Aliases.Num())
217         Цикл — for (int32 KeyIndex = 0; KeyIndex < PropertyFacade->Num(); ++KeyIndex)
219           Вызывает Keys.Add(PropertyFacade->GetKeyName(KeyIndex))
222       Иначе
224         Цикл — for (int32 KeyIndex = 0; KeyIndex < PropertyFacade->Num(); ++KeyIndex)
226           Вызывает Keys.Add(PropertyFacade->GetKeyName(KeyIndex))
232 Иначе
234   Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
236     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
238       Вызывает Keys.Reserve(PropertyFacade->Num())
239       Цикл — for (int32 KeyIndex = 0; KeyIndex < PropertyFacade->Num(); ++KeyIndex)
241         Вызывает Keys.Add(PropertyFacade->GetKeyName(KeyIndex))
247 Цикл — for (TMap<FName, TArray<FName>>::TConstIterator AliasIter = Aliases.CreateConstIterator(); AliasIter; ++AliasIter)
249   Перебор — for (const FName& OtherName : AliasIter.Value())
251     Если (Keys.Contains(OtherName))
253       Вызывает Keys.Add(AliasIter.Key())
257 Возвращает Keys.Array()
```

<a id="sym-114725"></a>

## UChaosClothAssetInteractor::GetAllProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 260 · function

```
TArray<FString> UChaosClothAssetInteractor::GetAllProperties(int32 LODIndex) const
```

AST · строки 260–271

```
262 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
263 Объявляет — const TArray<FName> PropertyNames = GetAllPropertyNames(LODIndex);
264 Объявляет — TArray<FString> Result;
265 Вызывает Result.Reserve(PropertyNames.Num())
266 Перебор — for (const FName& Name : PropertyNames)
268   Вызывает Result.Emplace(Name.ToString())
270 Возвращает Result
```

<a id="sym-114726"></a>

## UChaosClothAssetInteractor::GetFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 273 · function

```
float UChaosClothAssetInteractor::GetFloatPropertyValue(const FName PropertyName,int32 LODIndex,float DefaultValue) const
```

AST · строки 273–288

```
275 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
276 Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
278   Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
280     Возвращает GetValueWithAlias<float>(PropertyFacade, PropertyName, DefaultValue, [&PropertyFacade](int32 KeyIndex) { return PropertyFacade->GetValue<float>(KeyIndex); })
287 Возвращает DefaultValue
```

<a id="sym-114727"></a>

## UChaosClothAssetInteractor::GetFloatPropertyValue::__anon4885f3410102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 282 · function

```
UChaosClothAssetInteractor::GetFloatPropertyValue::__anon4885f3410102(int32 KeyIndex)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [&PropertyFacade]
283 Возвращает PropertyFacade->GetValue<float>(KeyIndex)
```

<a id="sym-114728"></a>

## UChaosClothAssetInteractor::GetLowFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 290 · function

```
float UChaosClothAssetInteractor::GetLowFloatPropertyValue(const FName PropertyName,int32 LODIndex,float DefaultValue) const
```

AST · строки 290–305

```
292 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
293 Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
295   Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
297     Возвращает GetValueWithAlias<float>(PropertyFacade, PropertyName, DefaultValue, [&PropertyFacade](int32 KeyIndex) { return PropertyFacade->GetLowValue<float>(KeyIndex); })
304 Возвращает DefaultValue
```

<a id="sym-114729"></a>

## UChaosClothAssetInteractor::GetLowFloatPropertyValue::__anon4885f3410202

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 299 · function

```
UChaosClothAssetInteractor::GetLowFloatPropertyValue::__anon4885f3410202(int32 KeyIndex)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [&PropertyFacade]
300 Возвращает PropertyFacade->GetLowValue<float>(KeyIndex)
```

<a id="sym-114730"></a>

## UChaosClothAssetInteractor::GetHighFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 307 · function

```
float UChaosClothAssetInteractor::GetHighFloatPropertyValue(const FName PropertyName,int32 LODIndex,float DefaultValue) const
```

AST · строки 307–322

```
309 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
310 Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
312   Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
314     Возвращает GetValueWithAlias<float>(PropertyFacade, PropertyName, DefaultValue, [&PropertyFacade](int32 KeyIndex) { return PropertyFacade->GetHighValue<float>(KeyIndex); })
321 Возвращает DefaultValue
```

<a id="sym-114731"></a>

## UChaosClothAssetInteractor::GetHighFloatPropertyValue::__anon4885f3410302

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 316 · function

```
UChaosClothAssetInteractor::GetHighFloatPropertyValue::__anon4885f3410302(int32 KeyIndex)
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — [&PropertyFacade]
317 Возвращает PropertyFacade->GetHighValue<float>(KeyIndex)
```

<a id="sym-114732"></a>

## UChaosClothAssetInteractor::GetWeightedFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 324 · function

```
FVector2D UChaosClothAssetInteractor::GetWeightedFloatPropertyValue(const FName PropertyName,int32 LODIndex,FVector2D DefaultValue) const
```

AST · строки 324–339

```
326 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
327 Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
329   Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
331     Возвращает GetValueWithAlias<FVector2D>(PropertyFacade, PropertyName, DefaultValue, [&PropertyFacade](int32 KeyIndex) { return FVector2D(PropertyFacade->GetWeightedFloatValue(KeyIndex)); })
338 Возвращает DefaultValue
```

<a id="sym-114733"></a>

## UChaosClothAssetInteractor::GetWeightedFloatPropertyValue::__anon4885f3410402

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 333 · function

```
UChaosClothAssetInteractor::GetWeightedFloatPropertyValue::__anon4885f3410402(int32 KeyIndex)
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — [&PropertyFacade]
334 Возвращает FVector2D(PropertyFacade->GetWeightedFloatValue(KeyIndex))
```

<a id="sym-114734"></a>

## UChaosClothAssetInteractor::GetIntPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 341 · function

```
int32 UChaosClothAssetInteractor::GetIntPropertyValue(const FName PropertyName,int32 LODIndex,int32 DefaultValue) const
```

AST · строки 341–356

```
343 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
344 Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
346   Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
348     Возвращает GetValueWithAlias<int32>(PropertyFacade, PropertyName, DefaultValue, [&PropertyFacade](int32 KeyIndex) { return PropertyFacade->GetValue<int32>(KeyIndex); })
355 Возвращает DefaultValue
```

<a id="sym-114735"></a>

## UChaosClothAssetInteractor::GetIntPropertyValue::__anon4885f3410502

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 350 · function

```
UChaosClothAssetInteractor::GetIntPropertyValue::__anon4885f3410502(int32 KeyIndex)
```

Лямбда AST · строки 350–352

```
349 Захват лямбды — [&PropertyFacade]
351 Возвращает PropertyFacade->GetValue<int32>(KeyIndex)
```

<a id="sym-114736"></a>

## UChaosClothAssetInteractor::GetVectorPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 358 · function

```
FVector UChaosClothAssetInteractor::GetVectorPropertyValue(const FName PropertyName,int32 LODIndex,FVector DefaultValue) const
```

AST · строки 358–373

```
360 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
361 Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
363   Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
365     Возвращает GetValueWithAlias<FVector>(PropertyFacade, PropertyName, DefaultValue, [&PropertyFacade](int32 KeyIndex) { return FVector(PropertyFacade->GetValue<FVector3f>(KeyIndex)); })
372 Возвращает DefaultValue
```

<a id="sym-114737"></a>

## UChaosClothAssetInteractor::GetVectorPropertyValue::__anon4885f3410602

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 367 · function

```
UChaosClothAssetInteractor::GetVectorPropertyValue::__anon4885f3410602(int32 KeyIndex)
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — [&PropertyFacade]
368 Возвращает FVector(PropertyFacade->GetValue<FVector3f>(KeyIndex))
```

<a id="sym-114738"></a>

## UChaosClothAssetInteractor::GetStringPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 375 · function

```
FString UChaosClothAssetInteractor::GetStringPropertyValue(const FName PropertyName,int32 LODIndex,const FString & DefaultValue) const
```

AST · строки 375–390

```
377 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
378 Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
380   Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
382     Возвращает GetValueWithAlias<FString>(PropertyFacade, PropertyName, DefaultValue, [&PropertyFacade](int32 KeyIndex) { return PropertyFacade->GetStringValue(KeyIndex); })
389 Возвращает DefaultValue
```

<a id="sym-114739"></a>

## UChaosClothAssetInteractor::GetStringPropertyValue::__anon4885f3410702

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 384 · function

```
UChaosClothAssetInteractor::GetStringPropertyValue::__anon4885f3410702(int32 KeyIndex)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — [&PropertyFacade]
385 Возвращает PropertyFacade->GetStringValue(KeyIndex)
```

<a id="sym-114740"></a>

## UChaosClothAssetInteractor::SetPropertySet

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 392 · function

```
void UChaosClothAssetInteractor::SetPropertySet(const FClothAssetInteractorPropertyBag & PropertySet,int32 LODIndex)
```

AST · строки 392–437

```
394 Если (const UPropertyBag* const CurrentBagStruct = PropertySet.GetPropertyBagStruct())
396   Перебор — for (const FPropertyBagPropertyDesc& Desc : CurrentBagStruct->GetPropertyDescs())
398     Если (Desc.IsNumericFloatType())
400       Если (TValueOrError<float, EPropertyBagResult> Value = PropertySet.GetValueFloat(Desc); Value.IsValid())
402         Вызывает SetFloatPropertyValue(Desc.Name, LODIndex, Value.GetValue())
405     Иначе
405       Если (Desc.IsNumericType())
407         Если (TValueOrError<int32, EPropertyBagResult> Value = PropertySet.GetValueInt32(Desc); Value.IsValid())
409           Вызывает SetIntPropertyValue(Desc.Name, LODIndex, Value.GetValue())
412       Иначе
412         Если (Desc.ValueType == EPropertyBagPropertyType::String)
414           Если (TValueOrError<FString, EPropertyBagResult> Value = PropertySet.GetValueString(Desc); Value.IsValid())
416             Вызывает SetStringPropertyValue(Desc.Name, LODIndex, Value.GetValue())
419         Иначе
419           Если (Desc.ValueType == EPropertyBagPropertyType::Struct)
421             Если (TValueOrError<FStructView, EPropertyBagResult> VectorValue = PropertySet.GetValueStruct(Desc, TBaseStructure<FVector>::Get()); VectorValue.IsValid())
424               Объявляет — const FVector& Vector = VectorValue.GetValue().Get<FVector>();
425               Вызывает SetVectorPropertyValue(Desc.Name, LODIndex, Vector)
427             Иначе
427               Если (TValueOrError<FStructView, EPropertyBagResult> Vector2DValue = PropertySet.GetValueStruct(Desc, TBaseStructure<FVector2D>::Get()); Vector2DValue.IsValid())
430                 Объявляет — const FVector2D& Vector = Vector2DValue.GetValue().Get<FVector2D>();
431                 Вызывает SetWeightedFloatPropertyValue(Desc.Name, LODIndex, Vector)
```

<a id="sym-114741"></a>

## UChaosClothAssetInteractor::SetFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 439 · function

```
void UChaosClothAssetInteractor::SetFloatPropertyValue(const FName PropertyName,int32 LODIndex,float Value)
```

AST · строки 439–467

```
441 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
442 Если (LODIndex == INDEX_NONE)
444   Цикл — for (int32 Index = 0; Index < CollectionPropertyFacades.Num(); ++Index)
446     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[Index].Pin())
448       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, Value](const FName& Name) { PropertyFacade->SetValue(Name, Value); })
456 Иначе
456   Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
458     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
460       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, Value](const FName& Name) { PropertyFacade->SetValue(Name, Value); })
```

<a id="sym-114742"></a>

## UChaosClothAssetInteractor::SetFloatPropertyValue::__anon4885f3410802

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 450 · function

```
UChaosClothAssetInteractor::SetFloatPropertyValue::__anon4885f3410802(const FName& Name)
```

Лямбда AST · строки 450–452

```
449 Захват лямбды — [&PropertyFacade, Value]
451 Вызывает PropertyFacade->SetValue(Name, Value)
```

<a id="sym-114743"></a>

## UChaosClothAssetInteractor::SetFloatPropertyValue::__anon4885f3410902

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 462 · function

```
UChaosClothAssetInteractor::SetFloatPropertyValue::__anon4885f3410902(const FName& Name)
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — [&PropertyFacade, Value]
463 Вызывает PropertyFacade->SetValue(Name, Value)
```

<a id="sym-114744"></a>

## UChaosClothAssetInteractor::SetLowFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 469 · function

```
void UChaosClothAssetInteractor::SetLowFloatPropertyValue(const FName PropertyName,int32 LODIndex,float Value)
```

AST · строки 469–497

```
471 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
472 Если (LODIndex == INDEX_NONE)
474   Цикл — for (int32 Index = 0; Index < CollectionPropertyFacades.Num(); ++Index)
476     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[Index].Pin())
478       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, Value](const FName& Name) { PropertyFacade->SetLowValue(Name, Value); })
486 Иначе
486   Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
488     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
490       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, Value](const FName& Name) { PropertyFacade->SetLowValue(Name, Value); })
```

<a id="sym-114745"></a>

## UChaosClothAssetInteractor::SetLowFloatPropertyValue::__anon4885f3410a02

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 480 · function

```
UChaosClothAssetInteractor::SetLowFloatPropertyValue::__anon4885f3410a02(const FName& Name)
```

Лямбда AST · строки 480–482

```
479 Захват лямбды — [&PropertyFacade, Value]
481 Вызывает PropertyFacade->SetLowValue(Name, Value)
```

<a id="sym-114746"></a>

## UChaosClothAssetInteractor::SetLowFloatPropertyValue::__anon4885f3410b02

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 492 · function

```
UChaosClothAssetInteractor::SetLowFloatPropertyValue::__anon4885f3410b02(const FName& Name)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — [&PropertyFacade, Value]
493 Вызывает PropertyFacade->SetLowValue(Name, Value)
```

<a id="sym-114747"></a>

## UChaosClothAssetInteractor::SetHighFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 499 · function

```
void UChaosClothAssetInteractor::SetHighFloatPropertyValue(const FName PropertyName,int32 LODIndex,float Value)
```

AST · строки 499–527

```
501 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
502 Если (LODIndex == INDEX_NONE)
504   Цикл — for (int32 Index = 0; Index < CollectionPropertyFacades.Num(); ++Index)
506     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[Index].Pin())
508       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, Value](const FName& Name) { PropertyFacade->SetHighValue(Name, Value); })
516 Иначе
516   Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
518     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
520       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, Value](const FName& Name) { PropertyFacade->SetHighValue(Name, Value); })
```

<a id="sym-114748"></a>

## UChaosClothAssetInteractor::SetHighFloatPropertyValue::__anon4885f3410c02

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 510 · function

```
UChaosClothAssetInteractor::SetHighFloatPropertyValue::__anon4885f3410c02(const FName& Name)
```

Лямбда AST · строки 510–512

```
509 Захват лямбды — [&PropertyFacade, Value]
511 Вызывает PropertyFacade->SetHighValue(Name, Value)
```

<a id="sym-114749"></a>

## UChaosClothAssetInteractor::SetHighFloatPropertyValue::__anon4885f3410d02

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 522 · function

```
UChaosClothAssetInteractor::SetHighFloatPropertyValue::__anon4885f3410d02(const FName& Name)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — [&PropertyFacade, Value]
523 Вызывает PropertyFacade->SetHighValue(Name, Value)
```

<a id="sym-114750"></a>

## UChaosClothAssetInteractor::SetWeightedFloatPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 529 · function

```
void UChaosClothAssetInteractor::SetWeightedFloatPropertyValue(const FName PropertyName,int32 LODIndex,FVector2D Value)
```

AST · строки 529–557

```
531 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
532 Если (LODIndex == INDEX_NONE)
534   Цикл — for (int32 Index = 0; Index < CollectionPropertyFacades.Num(); ++Index)
536     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[Index].Pin())
538       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, &Value](const FName& Name) { PropertyFacade->SetWeightedFloatValue(Name, FVector2f(Value)); })
546 Иначе
546   Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
548     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
550       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, &Value](const FName& Name) { PropertyFacade->SetWeightedFloatValue(Name, FVector2f(Value)); })
```

<a id="sym-114751"></a>

## UChaosClothAssetInteractor::SetWeightedFloatPropertyValue::__anon4885f3410e02

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 540 · function

```
UChaosClothAssetInteractor::SetWeightedFloatPropertyValue::__anon4885f3410e02(const FName& Name)
```

Лямбда AST · строки 540–542

```
539 Захват лямбды — [&PropertyFacade, &Value]
541 Вызывает PropertyFacade->SetWeightedFloatValue(Name, FVector2f(Value))
```

<a id="sym-114752"></a>

## UChaosClothAssetInteractor::SetWeightedFloatPropertyValue::__anon4885f3410f02

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 552 · function

```
UChaosClothAssetInteractor::SetWeightedFloatPropertyValue::__anon4885f3410f02(const FName& Name)
```

Лямбда AST · строки 552–554

```
551 Захват лямбды — [&PropertyFacade, &Value]
553 Вызывает PropertyFacade->SetWeightedFloatValue(Name, FVector2f(Value))
```

<a id="sym-114753"></a>

## UChaosClothAssetInteractor::SetIntPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 559 · function

```
void UChaosClothAssetInteractor::SetIntPropertyValue(const FName PropertyName,int32 LODIndex,int32 Value)
```

AST · строки 559–587

```
561 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
562 Если (LODIndex == INDEX_NONE)
564   Цикл — for (int32 Index = 0; Index < CollectionPropertyFacades.Num(); ++Index)
566     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[Index].Pin())
568       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, Value](const FName& Name) { PropertyFacade->SetValue(Name, Value); })
576 Иначе
576   Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
578     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
580       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, Value](const FName& Name) { PropertyFacade->SetValue(Name, Value); })
```

<a id="sym-114754"></a>

## UChaosClothAssetInteractor::SetIntPropertyValue::__anon4885f3411002

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 570 · function

```
UChaosClothAssetInteractor::SetIntPropertyValue::__anon4885f3411002(const FName& Name)
```

Лямбда AST · строки 570–572

```
569 Захват лямбды — [&PropertyFacade, Value]
571 Вызывает PropertyFacade->SetValue(Name, Value)
```

<a id="sym-114755"></a>

## UChaosClothAssetInteractor::SetIntPropertyValue::__anon4885f3411102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 582 · function

```
UChaosClothAssetInteractor::SetIntPropertyValue::__anon4885f3411102(const FName& Name)
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [&PropertyFacade, Value]
583 Вызывает PropertyFacade->SetValue(Name, Value)
```

<a id="sym-114756"></a>

## UChaosClothAssetInteractor::SetVectorPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 589 · function

```
void UChaosClothAssetInteractor::SetVectorPropertyValue(const FName PropertyName,int32 LODIndex,FVector Value)
```

AST · строки 589–617

```
591 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
592 Если (LODIndex == INDEX_NONE)
594   Цикл — for (int32 Index = 0; Index < CollectionPropertyFacades.Num(); ++Index)
596     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[Index].Pin())
598       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, &Value](const FName& Name) { PropertyFacade->SetValue(Name, FVector3f(Value)); })
606 Иначе
606   Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
608     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
610       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, &Value](const FName& Name) { PropertyFacade->SetValue(Name, FVector3f(Value)); })
```

<a id="sym-114757"></a>

## UChaosClothAssetInteractor::SetVectorPropertyValue::__anon4885f3411202

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 600 · function

```
UChaosClothAssetInteractor::SetVectorPropertyValue::__anon4885f3411202(const FName& Name)
```

Лямбда AST · строки 600–602

```
599 Захват лямбды — [&PropertyFacade, &Value]
601 Вызывает PropertyFacade->SetValue(Name, FVector3f(Value))
```

<a id="sym-114758"></a>

## UChaosClothAssetInteractor::SetVectorPropertyValue::__anon4885f3411302

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 612 · function

```
UChaosClothAssetInteractor::SetVectorPropertyValue::__anon4885f3411302(const FName& Name)
```

Лямбда AST · строки 612–614

```
611 Захват лямбды — [&PropertyFacade, &Value]
613 Вызывает PropertyFacade->SetValue(Name, FVector3f(Value))
```

<a id="sym-114759"></a>

## UChaosClothAssetInteractor::SetStringPropertyValue

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 619 · function

```
void UChaosClothAssetInteractor::SetStringPropertyValue(const FName PropertyName,int32 LODIndex,const FString & Value)
```

AST · строки 619–647

```
621 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
622 Если (LODIndex == INDEX_NONE)
624   Цикл — for (int32 Index = 0; Index < CollectionPropertyFacades.Num(); ++Index)
626     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[Index].Pin())
628       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, &Value](const FName& Name) { PropertyFacade->SetStringValue(Name, Value); })
636 Иначе
636   Если (CollectionPropertyFacades.IsValidIndex(LODIndex))
638     Если (TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade> PropertyFacade = CollectionPropertyFacades[LODIndex].Pin())
640       Вызывает SetValueWithAlias(PropertyFacade, PropertyName, [&PropertyFacade, &Value](const FName& Name) { PropertyFacade->SetStringValue(Name, Value); })
```

<a id="sym-114760"></a>

## UChaosClothAssetInteractor::SetStringPropertyValue::__anon4885f3411402

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 630 · function

```
UChaosClothAssetInteractor::SetStringPropertyValue::__anon4885f3411402(const FName& Name)
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [&PropertyFacade, &Value]
631 Вызывает PropertyFacade->SetStringValue(Name, Value)
```

<a id="sym-114761"></a>

## UChaosClothAssetInteractor::SetStringPropertyValue::__anon4885f3411502

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractor.cpp, строка 642 · function

```
UChaosClothAssetInteractor::SetStringPropertyValue::__anon4885f3411502(const FName& Name)
```

Лямбда AST · строки 642–644

```
641 Захват лямбды — [&PropertyFacade, &Value]
643 Вызывает PropertyFacade->SetStringValue(Name, Value)
```

<a id="sym-114762"></a>

## UClothAssetInteractorDataAsset::PostEditChangeProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractorDataAsset.cpp, строка 8 · function

```
void UClothAssetInteractorDataAsset::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 8–26

```
10 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UClothAssetInteractorDataAsset, PropertySets) && (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayAdd))
13   Если (FMapProperty* Map = CastField<FMapProperty>(PropertyChangedEvent.Property))
15     Объявляет — FScriptMapHelper MapHelper(Map, &PropertySets);
16     Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_STRING_CHECKED(UClothAssetInteractorDataAsset, PropertySets));
17     Если (MapHelper.IsValidIndex(ArrayIndex))
19       Объявляет — FClothAssetInteractorPropertyBag* const ValuePtr = (FClothAssetInteractorPropertyBag*)MapHelper.GetValuePtr(ArrayIndex);
20       Вызывает ValuePtr->Reset()
21       Вызывает ValuePtr->MigrateToNewBagInstance(DefaultProperties)
25 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-114763"></a>

## UClothAssetInteractorDataAsset::SynchronizePropertySets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractorDataAsset.cpp, строка 29 · function

```
void UClothAssetInteractorDataAsset::SynchronizePropertySets()
```

AST · строки 29–50

```
31 Если (const UPropertyBag* const SourceBagStruct = DefaultProperties.GetPropertyBagStruct())
33   Цикл — for (TMap<FName, FClothAssetInteractorPropertyBag>::TIterator PropertyIter = PropertySets.CreateIterator(); PropertyIter; ++PropertyIter)
35     Если (const UPropertyBag* const TargetBagStruct = PropertyIter.Value().GetPropertyBagStruct())
37       Объявляет — constexpr bool bCheckNamesTrue = true;
38       Если (FStructUtils::TheSameLayout(SourceBagStruct, TargetBagStruct, bCheckNamesTrue))
40         Переходит к следующей итерации — continue;
43       Объявляет — const FClothAssetInteractorPropertyBag OrigTarget = PropertyIter.Value();
44       Вызывает PropertyIter.Value().Reset()
45       Вызывает PropertyIter.Value().MigrateToNewBagInstance(DefaultProperties)
46       Вызывает PropertyIter.Value().CopyMatchingValuesByID(OrigTarget)
```

<a id="sym-114764"></a>

## UClothAssetInteractorDataAsset::GetPropertySet

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractorDataAsset.h, строка 35 · function

```
const FClothAssetInteractorPropertyBag & UClothAssetInteractorDataAsset::GetPropertySet(const FName SetName) const
```

Границы Ctags · строки 35–42

```
37 Если (const FClothAssetInteractorPropertyBag* const FoundSet = PropertySets.Find(SetName))
39   Возвращает *FoundSet
41 Возвращает DefaultProperties
```

<a id="sym-114765"></a>

## UClothAssetInteractorDataAsset::SynchronizePropertySets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractorDataAsset.h, строка 46 · prototype

```
void UClothAssetInteractorDataAsset::SynchronizePropertySets()
```

[Разбор связанной реализации](symbols-0115.md#sym-114763)

Комментарий исходника

```
Synchronize the Property Sets with the Default Properties by adding/removing properties. Existing property values will not be modified.
```

<a id="sym-114766"></a>

## UClothAssetInteractorDataAsset::PostEditChangeProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetInteractorDataAsset.h, строка 49 · prototype

```
void UClothAssetInteractorDataAsset::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0115.md#sym-114762)

<a id="sym-114767"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosClothAsset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-114768"></a>

## UE::Chaos::ClothAsset::Private::MakeClothSimulationModelIdString

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 29 · function

```
FString UE::Chaos::ClothAsset::Private::MakeClothSimulationModelIdString(const FName Name,const FGuid Guid)
```

AST · строки 29–32

```
31 Возвращает FString::Format(TEXT("{0}-{1}"), { Name.ToString(), Guid.ToString() })
```

<a id="sym-114769"></a>

## UE::Chaos::ClothAsset::Private::UnbindClothingAndBackup

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 36 · function

```
void UE::Chaos::ClothAsset::Private::UnbindClothingAndBackup(USkeletalMesh & SkeletalMesh,const UChaosClothAssetSKMClothingAsset & ClothingAsset,TArray<ClothingAssetUtils::FClothingAssetMeshBinding> & ClothingBindings)
```

AST · строки 36–79

```
38 Вызывает ClothingBindings.Reset()
40 Если (SkeletalMesh.GetImportedModel())
42   Объявляет — auto UnbindClothingLODAndBackup = [&SkeletalMesh, &ClothingAsset](const int32 LODIndex, TArray<ClothingAssetUtils::FClothingAssetMeshBinding>& ClothingLODBindings) { ClothingLODBindings.Reset(); TIndirectArray<FSkeletalMeshLODModel>& LODModels = SkeletalMesh.GetImportedModel()->LODModels; if (LODModels.IsValidIndex(LODIndex)) { FSkeletalMeshLODModel& LODModel = LODModels[LODIndex]; // Store this LOD's bindings
						ClothingAssetUtils::GetAllLodMeshClothingAssetBindings(&SkeletalMesh, ClothingLODBindings, LODIndex);  // TODO: We only need the binding for the specified ClothingAsset

						// Unbind this Cloth's LOD for (ClothingAssetUtils::FClothingAssetMeshBinding& Binding : ClothingLODBindings) { if (Binding.LODIndex == LODIndex && Binding.Asset == &ClothingAsset) { const int32 OriginalDataSectionIndex = LODModel.Sections[Binding.SectionIndex].OriginalDataSectionIndex; Binding.Asset->UnbindFromSkeletalMesh(&SkeletalMesh, Binding.LODIndex, Binding.SectionIndex); Binding.SectionIndex = OriginalDataSectionIndex; FSkelMeshSourceSectionUserData& SectionUserData = LODModel.UserSectionsData.FindChecked(OriginalDataSectionIndex); SectionUserData.ClothingData.AssetGuid = FGuid(); SectionUserData.ClothingData.AssetLodIndex = INDEX_NONE; SectionUserData.CorrespondClothAssetIndex = INDEX_NONE; } } } };
72   Цикл — for (int32 LODIndex = 0; LODIndex < SkeletalMesh.GetImportedModel()->LODModels.Num(); ++LODIndex)
74     Объявляет — TArray<ClothingAssetUtils::FClothingAssetMeshBinding> ClothingLODBindings;
75     Вызывает UnbindClothingLODAndBackup(LODIndex, ClothingLODBindings)
76     Вызывает ClothingBindings.Append(ClothingLODBindings)
```

<a id="sym-114770"></a>

## UE::Chaos::ClothAsset::Private::UnbindClothingAndBackup::__anon9e9649e90102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 43 · function

```
UE::Chaos::ClothAsset::Private::UnbindClothingAndBackup::__anon9e9649e90102(const int32 LODIndex, TArray<ClothingAssetUtils::FClothingAssetMeshBinding>& ClothingLODBindings)
```

Лямбда AST · строки 43–70

```
42 Захват лямбды — [&SkeletalMesh, &ClothingAsset]
44 Вызывает ClothingLODBindings.Reset()
46 Объявляет — TIndirectArray<FSkeletalMeshLODModel>& LODModels = SkeletalMesh.GetImportedModel()->LODModels;
47 Если (LODModels.IsValidIndex(LODIndex))
49   Объявляет — FSkeletalMeshLODModel& LODModel = LODModels[LODIndex];
52   Вызывает ClothingAssetUtils::GetAllLodMeshClothingAssetBindings(&SkeletalMesh, ClothingLODBindings, LODIndex)
55   Перебор — for (ClothingAssetUtils::FClothingAssetMeshBinding& Binding : ClothingLODBindings)
57     Если (Binding.LODIndex == LODIndex && Binding.Asset == &ClothingAsset)
59       Объявляет — const int32 OriginalDataSectionIndex = LODModel.Sections[Binding.SectionIndex].OriginalDataSectionIndex;
60       Вызывает Binding.Asset->UnbindFromSkeletalMesh(&SkeletalMesh, Binding.LODIndex, Binding.SectionIndex)
61       Записывает в Binding.SectionIndex значение OriginalDataSectionIndex
63       Объявляет — FSkelMeshSourceSectionUserData& SectionUserData = LODModel.UserSectionsData.FindChecked(OriginalDataSectionIndex);
64       Записывает в SectionUserData.ClothingData.AssetGuid значение FGuid()
65       Записывает в SectionUserData.ClothingData.AssetLodIndex значение INDEX_NONE
66       Записывает в SectionUserData.CorrespondClothAssetIndex значение INDEX_NONE
```

<a id="sym-114771"></a>

## UE::Chaos::ClothAsset::Private::RestoreClothingFromBackup

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 82 · function

```
void UE::Chaos::ClothAsset::Private::RestoreClothingFromBackup(USkeletalMesh & SkeletalMesh,const UChaosClothAssetSKMClothingAsset & ClothingAsset,TArray<ClothingAssetUtils::FClothingAssetMeshBinding> & ClothingBindings)
```

AST · строки 82–120

```
84 Если (SkeletalMesh.GetImportedModel() && ClothingAsset.GetClothSimulationModelIndex() != INDEX_NONE)
86   Объявляет — auto RestoreClothingLODFromBackup = [&SkeletalMesh, &ClothingAsset](const int32 LODIndex, TArray<ClothingAssetUtils::FClothingAssetMeshBinding>& ClothingBindings) { TIndirectArray<FSkeletalMeshLODModel>& LODModels = SkeletalMesh.GetImportedModel()->LODModels; if (LODModels.IsValidIndex(LODIndex)) { FSkeletalMeshLODModel& LODModel = SkeletalMesh.GetImportedModel()->LODModels[LODIndex]; for (ClothingAssetUtils::FClothingAssetMeshBinding& Binding : ClothingBindings) { if (Binding.LODIndex == LODIndex && Binding.Asset == &ClothingAsset) { for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); ++SectionIndex) { if (LODModel.Sections[SectionIndex].OriginalDataSectionIndex == Binding.SectionIndex) { if (Binding.Asset->BindToSkeletalMesh(&SkeletalMesh, Binding.LODIndex, SectionIndex, Binding.AssetInternalLodIndex)) { // If successfull set back the section user data FSkelMeshSourceSectionUserData& SectionUserData = LODModel.UserSectionsData.FindChecked(Binding.SectionIndex); SectionUserData.CorrespondClothAssetIndex = LODModel.Sections[SectionIndex].CorrespondClothAssetIndex; SectionUserData.ClothingData = LODModel.Sections[SectionIndex].ClothingData; } break; // Found the section, next binding } } } } } };
115   Цикл — for (int32 LODIndex = 0; LODIndex < SkeletalMesh.GetImportedModel()->LODModels.Num(); ++LODIndex)
117     Вызывает RestoreClothingLODFromBackup(LODIndex, ClothingBindings)
```

<a id="sym-114772"></a>

## UE::Chaos::ClothAsset::Private::RestoreClothingFromBackup::__anon9e9649e90202

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 87 · function

```
UE::Chaos::ClothAsset::Private::RestoreClothingFromBackup::__anon9e9649e90202(const int32 LODIndex, TArray<ClothingAssetUtils::FClothingAssetMeshBinding>& ClothingBindings)
```

Лямбда AST · строки 87–113

```
86 Захват лямбды — [&SkeletalMesh, &ClothingAsset]
88 Объявляет — TIndirectArray<FSkeletalMeshLODModel>& LODModels = SkeletalMesh.GetImportedModel()->LODModels;
89 Если (LODModels.IsValidIndex(LODIndex))
91   Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh.GetImportedModel()->LODModels[LODIndex];
92   Перебор — for (ClothingAssetUtils::FClothingAssetMeshBinding& Binding : ClothingBindings)
94     Если (Binding.LODIndex == LODIndex && Binding.Asset == &ClothingAsset)
96       Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); ++SectionIndex)
98         Если (LODModel.Sections[SectionIndex].OriginalDataSectionIndex == Binding.SectionIndex)
100           Если (Binding.Asset->BindToSkeletalMesh(&SkeletalMesh, Binding.LODIndex, SectionIndex, Binding.AssetInternalLodIndex))
103             Объявляет — FSkelMeshSourceSectionUserData& SectionUserData = LODModel.UserSectionsData.FindChecked(Binding.SectionIndex);
104             Записывает в SectionUserData.CorrespondClothAssetIndex значение LODModel.Sections[SectionIndex].CorrespondClothAssetIndex
105             Записывает в SectionUserData.ClothingData значение LODModel.Sections[SectionIndex].ClothingData
107           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-114773"></a>

## UChaosClothAssetSKMClothingAsset::UChaosClothAssetSKMClothingAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 124 · function

```
UChaosClothAssetSKMClothingAsset::UChaosClothAssetSKMClothingAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 124–131

```
125 Инициализирует — : Super(ObjectInitializer)
127 Если (!IsTemplate())
129   Записывает в UClothingAssetBase::AssetGuid значение FGuid::NewGuid()
```

<a id="sym-114774"></a>

## UChaosClothAssetSKMClothingAsset::SetAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 134 · function

```
void UChaosClothAssetSKMClothingAsset::SetAsset(const UChaosClothAssetBase * InAsset)
```

AST · строки 134–141

```
136 Если (Asset != InAsset)
138   Записывает в Asset значение InAsset
139   Вызывает OnAssetChanged()
```

<a id="sym-114775"></a>

## UChaosClothAssetSKMClothingAsset::OnAssetChanged

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 143 · function

```
void UChaosClothAssetSKMClothingAsset::OnAssetChanged(const bool bReregisterComponents)
```

AST · строки 143–235

```
146 Объявляет — const FGuid ClothSimulationModelGuid = GetClothSimulationModelGuid();
147 Объявляет — FGuid ModelGuid;
148 Объявляет — int32 ModelIndex = INDEX_NONE;
150 Если (Asset)
152   Если (const int32 NumClothSimulationModels = Asset->GetNumClothSimulationModels())
155     Цикл — for (ModelIndex = 0; ModelIndex < NumClothSimulationModels; ++ModelIndex)
157       Если (Asset->GetAssetGuid(ModelIndex) == ClothSimulationModelGuid)
159         Выходит из ближайшего цикла или switch — break;
163     Если (ModelIndex == NumClothSimulationModels)
166       Объявляет — const FName ClothSimulationModelName = GetClothSimulationModelName();
168       Цикл — for (ModelIndex = 0; ModelIndex < Asset->GetNumClothSimulationModels(); ++ModelIndex)
170         Если (Asset->GetClothSimulationModelName(ModelIndex) == ClothSimulationModelName)
172           Выходит из ближайшего цикла или switch — break;
176       Если (ModelIndex == NumClothSimulationModels)
179         Записывает в ModelIndex значение 0
183     Если (ModelIndex != INDEX_NONE)
185       Записывает в ModelGuid значение Asset->GetAssetGuid(ModelIndex)
191 Если (ClothSimulationModelIndex != ModelIndex || ClothSimulationModelGuid != ModelGuid)
193   Записывает в ClothSimulationModelIndex значение ModelIndex
195   Вызывает OnModelChanged()
198 Если (const USkeletalMesh* const OwnerMesh = Cast<USkeletalMesh>(GetOuter()))
200   Если (bReregisterComponents)
202     Цикл — for (TObjectIterator<USkeletalMeshComponent> It; It; ++It)
204       Если (USkeletalMeshComponent* const Component = *It)
206         Если (Component->GetSkeletalMeshAsset() == OwnerMesh)
208           Объявляет — FComponentReregisterContext Context(Component);
216   Перебор — for (const UClothingAssetBase* const& MeshClothingAsset : OwnerMesh->GetMeshClothingAssets())
218     Если (const UChaosClothAssetSKMClothingAsset* const Other = Cast<const UChaosClothAssetSKMClothingAsset>(MeshClothingAsset))
220       Если (Other != this && Other->Asset == Asset && Other->ClothSimulationModelIndex == ClothSimulationModelIndex)
224         Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("WarningUsingDuplicateAssetModel", "This asset and simulation model is already set to another Clothing Data.\n" "For performance reason, prefer binding a single Clothing Data to multiple LOD sections instead."));
227         Записывает в NotificationInfo.ExpireDuration значение 10.f
228         Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
229         Вызывает UE_LOGF(LogChaosClothAsset, Warning, "%ls", *NotificationInfo.Text.Get().ToString())
230         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-114776"></a>

## UChaosClothAssetSKMClothingAsset::PostEditChangeProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 237 · function

```
void UChaosClothAssetSKMClothingAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 237–249

```
239 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
241 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UChaosClothAssetSKMClothingAsset, Asset))
243   Вызывает OnAssetChanged()
245 Иначе
245   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UChaosClothAssetSKMClothingAsset, ClothSimulationModelId))
247     Вызывает OnModelChanged()
```

<a id="sym-114777"></a>

## UChaosClothAssetSKMClothingAsset::GetSkinnedAssetDependency

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 251 · function

```
USkinnedAsset * UChaosClothAssetSKMClothingAsset::GetSkinnedAssetDependency() const
```

AST · строки 251–254

```
253 Возвращает const_cast<UChaosClothAssetBase*>(Asset.Get())
```

<a id="sym-114778"></a>

## UChaosClothAssetSKMClothingAsset::BindToSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 256 · function

```
bool UChaosClothAssetSKMClothingAsset::BindToSkeletalMesh(USkeletalMesh * SkeletalMesh,const int32 MeshLodIndex,const int32 SectionIndex,const int32 AssetLodIndex)
```

AST · строки 256–490

```
258 Объявляет — using namespace UE::Chaos::ClothAsset;
260 Если (!ensure(SkeletalMesh) || !ensure(SkeletalMesh == GetOuter()) || !ensure(SkeletalMesh->GetImportedModel()) || !ensure(SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(MeshLodIndex)) || !ensure(SkeletalMesh->GetImportedModel()->LODModels[MeshLodIndex].Sections.IsValidIndex(SectionIndex)) || !ensure(MeshLodIndex == AssetLodIndex))
267   Возвращает false
271 Объявляет — FScopedSkeletalMeshPostEditChange SkeletalMeshPostEditChange(SkeletalMesh);
274 Объявляет — FSkeletalMeshLODModel& SkeletalMeshLODModel = SkeletalMesh->GetImportedModel()->LODModels[MeshLodIndex];
275 Объявляет — FSkelMeshSection& SkelMeshSection = SkeletalMeshLODModel.Sections[SectionIndex];
280 Объявляет — const bool bWasPartiallyBound = (SkelMeshSection.ClothingData.AssetGuid == AssetGuid) && !SkelMeshSection.HasClothingData();
283 Вызывает SkelMeshSection.ClothMappingDataLODs.Reset()
286 Записывает в SkelMeshSection.ClothingData.AssetGuid значение AssetGuid
287 Записывает в SkelMeshSection.ClothingData.AssetLodIndex значение AssetLodIndex
290 Объявляет — int32 AssetIndex = INDEX_NONE;
291 Вызывает verify(SkeletalMesh->GetMeshClothingAssets().Find(this, AssetIndex))
292 Записывает в SkelMeshSection.CorrespondClothAssetIndex значение (int16)AssetIndex
295 Если (!Asset)
297   Объявляет — const FText Text = FText::Format( LOCTEXT("NoAssetHasBeenSet", "Clothing Data [{0}]: no Asset has been set."), FText::FromString(GetName()));
300   Вызывает WarningNotification(Text)
301   Возвращает true
303 Если (ClothSimulationModelIndex == INDEX_NONE)
305   Объявляет — const FText Text = FText::Format( LOCTEXT("NotAClothSimulationModelOfAsset", "Clothing Data [{0}]: [{1}] is not an existing Cloth Simulation Model of Asset [{2}]."), FText::FromString(GetName()), FText::FromName(GetClothSimulationModelName()), FText::FromName(Asset->GetFName()));
310   Вызывает WarningNotification(Text)
311   Возвращает true
313 Объявляет — const TSharedPtr<const FChaosClothSimulationModel> ClothSimulationModel = Asset->GetClothSimulationModel(ClothSimulationModelIndex);
314 Если (!ClothSimulationModel || !ClothSimulationModel->GetNumVertices(AssetLodIndex) || !ClothSimulationModel->GetNumTriangles(AssetLodIndex))
318   Объявляет — const FText Text = FText::Format( LOCTEXT("EmptyClothSimulationModel", "Clothing Data [{0}]: [{1}] is an empty Cloth Simulation Model of Asset [{2}]."), FText::FromString(GetName()), FText::FromName(GetClothSimulationModelName()), FText::FromName(Asset->GetFName()));
323   Вызывает WarningNotification(Text)
324   Возвращает true
326 Если (!ClothSimulationModel->IsValidLodIndex(AssetLodIndex))
328   Объявляет — const FText Text = FText::Format( LOCTEXT("NoLODInClothSimulationModel", "Clothing Data [{0}]: Cloth Simulation Model [{1}] has no LOD{2} in Asset [{3}]."), FText::FromString(GetName()), FText::FromName(GetClothSimulationModelName()), AssetLodIndex, FText::FromName(Asset->GetFName()));
334   Вызывает WarningNotification(Text)
335   Возвращает true
339 Объявляет — TArray<FBoneIndexType> BoneMap = SkelMeshSection.BoneMap;
340 Перебор — for (const FName BoneName : ClothSimulationModel->UsedBoneNames)
342   Объявляет — const int32 BoneIndex = SkeletalMesh->GetRefSkeleton().FindBoneIndex(BoneName);
343   Если (BoneIndex != INDEX_NONE)
345     Вызывает BoneMap.AddUnique(BoneIndex)
349 Записывает в SkelMeshSection.BoneMap значение MoveTemp(BoneMap)
351 Объявляет — bool bRequireBoneChange = false;
352 Перебор — for (FBoneIndexType& BoneIndex : SkelMeshSection.BoneMap)
354   Если (!SkeletalMeshLODModel.RequiredBones.Contains(BoneIndex))
356     Записывает в bRequireBoneChange значение true
357     Если (SkeletalMesh->GetRefSkeleton().IsValidIndex(BoneIndex))
359       Вызывает SkeletalMeshLODModel.RequiredBones.Add(BoneIndex)
360       Вызывает SkeletalMeshLODModel.ActiveBoneIndices.AddUnique(BoneIndex)
364 Если (bRequireBoneChange)
366   Вызывает SkeletalMeshLODModel.RequiredBones.Sort()
367   Вызывает SkeletalMesh->GetRefSkeleton().EnsureParentsExistAndSort(SkeletalMeshLODModel.ActiveBoneIndices)
371 Объявляет — int32 MatchingDeformerSectionIndex = INDEX_NONE;
372 Если (const FSkeletalMeshRenderData* const AssetRenderData = Asset->GetResourceForRendering())
375   Если (AssetRenderData->LODRenderData.IsValidIndex(AssetLodIndex))
377     Объявляет — const FSkeletalMeshLODRenderData& AssetLODRenderData = AssetRenderData->LODRenderData[AssetLodIndex];
378     Объявляет — const FPositionVertexBuffer& AssetPositionVertexBuffer = AssetLODRenderData.StaticVertexBuffers.PositionVertexBuffer;
380     Объявляет — TArray<FSoftSkinVertex> SkelMeshVertices;
381     Вызывает SkeletalMeshLODModel.GetVertices(SkelMeshVertices)
382     Объявляет — const int32 SkelMeshVertexOffset = SkelMeshSection.BaseVertexIndex;
384     Цикл — for (int32 DeformerSectionIndex = 0; DeformerSectionIndex < AssetLODRenderData.RenderSections.Num(); ++DeformerSectionIndex)
386       Объявляет — const FSkelMeshRenderSection& AssetRenderSection = AssetLODRenderData.RenderSections[DeformerSectionIndex];
387       Если (AssetRenderSection.CorrespondClothAssetIndex == ClothSimulationModelIndex && // The model index must match when binding with an Outfit Asset AssetRenderSection.HasClothingData() && // The section must have mapping to copy from AssetRenderSection.GetNumVertices() == SkelMeshSection.GetNumVertices())
391         Объявляет — const int32 AssetVertexOffset = AssetRenderSection.BaseVertexIndex;
393         Объявляет — bool bVertexPositionsMatch = true;
394         Цикл — for (int32 VertexIndex = 0; VertexIndex < AssetRenderSection.GetNumVertices(); ++VertexIndex)
396           Объявляет — const int32 SkelMeshVertexIndex = SkelMeshVertexOffset + VertexIndex;
397           Объявляет — const int32 AssetVertexIndex = AssetVertexOffset + VertexIndex;
399           Если (UE_SMALL_NUMBER < FVector3f::DistSquared( AssetPositionVertexBuffer.VertexPosition(AssetVertexIndex), SkelMeshVertices[SkelMeshVertexIndex].Position))
403             Записывает в bVertexPositionsMatch значение false
404             Выходит из ближайшего цикла или switch — break;
407         Если (bVertexPositionsMatch)
409           Вызывает SkelMeshSection.ClothMappingDataLODs.SetNum(1)
410           Записывает в SkelMeshSection.ClothMappingDataLODs[0] значение AssetRenderSection.ClothMappingDataLODs[0]
411           Записывает в MatchingDeformerSectionIndex значение DeformerSectionIndex
412           Выходит из ближайшего цикла или switch — break;
416     Если (MatchingDeformerSectionIndex == INDEX_NONE && AssetLODRenderData.RenderSections.Num())
418       Объявляет — const FText Text = FText::Format( LOCTEXT("NoMatchingRenderDeformerSection", "No matching render section found in Clothing Data [{0}] Asset [{1}] to copy render deformer data from, even though the Cloth/Outfit Asset contains render data."), FText::FromString(GetName()), FText::FromName(Asset->GetFName()));
423       Вызывает WarningNotification(Text)
427 Если (MatchingDeformerSectionIndex == INDEX_NONE)
430   Объявляет — const int32 NumIndices = SkelMeshSection.NumTriangles * 3;
431   Объявляет — const int32 NumVertices = SkelMeshSection.SoftVertices.Num();
432   Объявляет — const uint32 BaseIndex = SkelMeshSection.BaseIndex;
433   Объявляет — const uint32 BaseVertexIndex = SkelMeshSection.BaseVertexIndex;
435   Объявляет — TArray<FVector3f> RenderPositions;
436   Объявляет — TArray<FVector3f> RenderNormals;
437   Объявляет — TArray<FVector3f> RenderTangents;
438   Вызывает RenderPositions.Reserve(NumVertices)
439   Вызывает RenderNormals.Reserve(NumVertices)
440   Вызывает RenderTangents.Reserve(NumVertices)
441   Перебор — for (const FSoftSkinVertex& SoftSkinVertex : SkelMeshSection.SoftVertices)
443     Вызывает RenderPositions.Add(SoftSkinVertex.Position)
444     Вызывает RenderNormals.Add(SoftSkinVertex.TangentZ)
445     Вызывает RenderTangents.Add(SoftSkinVertex.TangentX)
448   Объявляет — const TConstArrayView<uint32> SectionRenderIndices(SkeletalMeshLODModel.IndexBuffer.GetData() + BaseIndex, NumIndices);
449   Объявляет — TArray<uint32> RenderIndices;
450   Вызывает RenderIndices.Reserve(SectionRenderIndices.Num())
451   Перебор — for (const uint32 SectionRenderIndex : SectionRenderIndices)
453     Вызывает RenderIndices.Add(SectionRenderIndex - BaseVertexIndex)
456   Объявляет — const ClothingMeshUtils::ClothMeshDesc TargetMesh(RenderPositions, RenderNormals, RenderTangents, RenderIndices);
457   Объявляет — const ClothingMeshUtils::ClothMeshDesc SourceMesh( ClothSimulationModel->GetPositions(AssetLodIndex), ClothSimulationModel->GetIndices(AssetLodIndex));
461   Объявляет — const TSharedRef<const FManagedArrayCollection>& Collection = Asset->GetCollections(ClothSimulationModelIndex)[AssetLodIndex];
462   Объявляет — FCollectionClothConstFacade ClothFacade(Collection);
463   Объявляет — ::Chaos::Softs::FCollectionPropertyConstFacade PropertyFacade(Collection);
464   Объявляет — const FPointWeightMap MaxDistances = FClothEngineTools::GetMaxDistanceWeightMap(ClothFacade, PropertyFacade, ClothSimulationModel->GetNumVertices(AssetLodIndex));
466   Объявляет — constexpr bool bSmoothTransition = true;
467   Объявляет — constexpr bool bUseMultipleInfluences = false;
468   Объявляет — constexpr float SkinningKernelRadius = 100.f;
469   Объявляет — TArray<FMeshToMeshVertData> MeshToMeshData;
470   Вызывает ClothingMeshUtils::GenerateMeshToMeshVertData( MeshToMeshData, TargetMesh, SourceMesh, &MaxDistances, bSmoothTransition, bUseMultipleInfluences, SkinningKernelRadius)
474   Вызывает SkelMeshSection.ClothMappingDataLODs.SetNum(1)
475   Записывает в SkelMeshSection.ClothMappingDataLODs[0] значение MoveTemp(MeshToMeshData)
479 Вызывает ClothingAssetUtils::UpdateLODBiasMappings(*this, SkeletalMesh, MeshLodIndex, SectionIndex)
484 Если (bWasPartiallyBound && IsInGameThread())
486   Вызывает SkeletalMesh->InvalidateDeriveDataCacheGUID()
489 Возвращает true
```

<a id="sym-114779"></a>

## UChaosClothAssetSKMClothingAsset::UnbindFromSkeletalMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 492 · function

```
void UChaosClothAssetSKMClothingAsset::UnbindFromSkeletalMesh(USkeletalMesh * SkeletalMesh,const int32 MeshLodIndex,const int32 SectionIndex)
```

AST · строки 492–498

```
494 Если (SkeletalMesh)
496   Вызывает ClothingAssetUtils::UnbindFromSkeletalMesh(*this, *SkeletalMesh, MeshLodIndex, SectionIndex)
```

<a id="sym-114780"></a>

## UChaosClothAssetSKMClothingAsset::UpdateAllLODBiasMappings

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 500 · function

```
void UChaosClothAssetSKMClothingAsset::UpdateAllLODBiasMappings(USkeletalMesh * SkeletalMesh)
```

AST · строки 500–529

```
502 Вызывает check(SkeletalMesh)
504 Если (FSkeletalMeshModel* const SkeletalMeshModel = SkeletalMesh->GetImportedModel())
507   Объявляет — TIndirectArray<FSkeletalMeshLODModel>& LODModels = SkeletalMeshModel->LODModels;
509   Цикл — for (int32 LODIndex = LODModels.Num() - 1; LODIndex >= 0; --LODIndex) // Iterate in reverse order to allow shrinking the mapping array first
512     Объявляет — TArray<FSkelMeshSection>& Sections = LODModels[LODIndex].Sections;
514     Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
516       Если (Sections[SectionIndex].ClothingData.AssetGuid == GetAssetGuid())
518         Вызывает Sections[SectionIndex].ClothMappingDataLODs.SetNum(1)
520         Если (SkeletalMesh->GetSupportRayTracing())
523           Вызывает ClothingAssetUtils::UpdateLODBiasMappings(*this, SkeletalMesh, LODIndex, SectionIndex)
```

<a id="sym-114781"></a>

## UChaosClothAssetSKMClothingAsset::GetSimulationMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 531 · function

```
void UChaosClothAssetSKMClothingAsset::GetSimulationMesh(const int32 InMeshLodIndex,TArray<FVector3f> & OutPositions,TArray<uint32> & OutIndices,TArray<float> & OutMaxDistances) const
```

AST · строки 531–559

```
533 Объявляет — using namespace UE::Chaos::ClothAsset;
535 Вызывает OutPositions.Reset()
536 Вызывает OutIndices.Reset()
537 Вызывает OutMaxDistances.Reset()
539 Если (Asset && ClothSimulationModelIndex >= 0 && ClothSimulationModelIndex < Asset->GetNumClothSimulationModels())
541   Объявляет — const TSharedPtr<const FChaosClothSimulationModel> ClothSimulationModel = Asset->GetClothSimulationModel(ClothSimulationModelIndex);
542   Если (ClothSimulationModel && InMeshLodIndex >= 0 && InMeshLodIndex < ClothSimulationModel->GetNumLods())
544     Записывает в OutPositions значение ClothSimulationModel->GetPositions(InMeshLodIndex)
545     Записывает в OutIndices значение ClothSimulationModel->GetIndices(InMeshLodIndex)
547     Объявляет — const TArray<TSharedRef<const FManagedArrayCollection>>& Collections = Asset->GetCollections(ClothSimulationModelIndex);
548     Если (Collections.IsValidIndex(InMeshLodIndex))
550       Объявляет — const TSharedRef<const FManagedArrayCollection>& Collection = Collections[InMeshLodIndex];
551       Объявляет — FCollectionClothConstFacade ClothFacade(Collection);
552       Объявляет — ::Chaos::Softs::FCollectionPropertyConstFacade PropertyFacade(Collection);
554       Объявляет — FPointWeightMap MaxDistances = FClothEngineTools::GetMaxDistanceWeightMap(ClothFacade, PropertyFacade, ClothSimulationModel->GetNumVertices(InMeshLodIndex));
555       Записывает в OutMaxDistances значение MoveTemp(MaxDistances.Values)
```

<a id="sym-114782"></a>

## UChaosClothAssetSKMClothingAsset::GetStats

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 561 · function

```
TArray<TPair<FText,FText>> UChaosClothAssetSKMClothingAsset::GetStats() const
```

AST · строки 561–580

```
563 Объявляет — TArray<TPair<FText, FText>> Stats;
564 Если (Asset && ClothSimulationModelIndex != INDEX_NONE)
566   Если (const TSharedPtr<const FChaosClothSimulationModel> ClothSimulationModel = Asset->GetClothSimulationModel(ClothSimulationModelIndex))
568     Цикл — for (int32 LodIndex = 0; LodIndex < ClothSimulationModel->GetNumLods(); ++LodIndex)
570       Вызывает Stats.Emplace(FText::Format(LOCTEXT("LodIndexLabel", "LOD {0}"), FText::AsNumber(LodIndex)), FText{})
571       Вызывает Stats.Emplace(LOCTEXT("VertexCount", "Vertices"), FText::AsNumber(ClothSimulationModel->GetNumVertices(LodIndex)))
572       Вызывает Stats.Emplace(LOCTEXT("TriangleCount", "Triangles"), FText::AsNumber(ClothSimulationModel->GetNumTriangles(LodIndex)))
573       Объявляет — const FChaosClothSimulationLodModel& ClothSimulationLodModel = ClothSimulationModel->ClothSimulationLodModels[LodIndex];
574       Вызывает Stats.Emplace(LOCTEXT("WeightMapCount", "Weight Maps"), FText::AsNumber(ClothSimulationLodModel.WeightMaps.Num()))
575       Вызывает Stats.Emplace(LOCTEXT("MaxBoneWeights", "Bone Weights"), FText::AsNumber(ClothSimulationLodModel.CalcMaxBoneInfluences()))
579 Возвращает Stats
```

<a id="sym-114783"></a>

## UChaosClothAssetSKMClothingAsset::OnModelChanged

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 582 · function

```
void UChaosClothAssetSKMClothingAsset::OnModelChanged()
```

AST · строки 582–603

```
585 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
586 Записывает в ClothSimulationModelId значение (ClothSimulationModelIndex != INDEX_NONE) ? MakeClothSimulationModelIdString(Asset->GetClothSimulationModelName(ClothSimulationModelIndex), Asset->GetAssetGuid(ClothSimulationModelIndex)) : FString()
591 Если (USkeletalMesh* const SkeletalMesh = Cast<USkeletalMesh>(GetOuter()))
593   Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMesh);
595   Объявляет — TArray<ClothingAssetUtils::FClothingAssetMeshBinding> ClothingBindings;
596   Вызывает UnbindClothingAndBackup(*SkeletalMesh, *this, ClothingBindings)
597   Вызывает RestoreClothingFromBackup(*SkeletalMesh, *this, ClothingBindings)
598   Вызывает SkeletalMesh->InvalidateDeriveDataCacheGUID()
602 Вызывает TransientSimulationModel.Reset()
```

<a id="sym-114784"></a>

## UChaosClothAssetSKMClothingAsset::GetClothSimulationModelGuid

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 605 · function

```
FGuid UChaosClothAssetSKMClothingAsset::GetClothSimulationModelGuid() const
```

AST · строки 605–610

```
607 Объявляет — int32 DashIndex;
608 Возвращает ClothSimulationModelId.FindLastChar(TEXT('-'), DashIndex) ? FGuid(ClothSimulationModelId.RightChop(DashIndex + 1)) : FGuid()
```

<a id="sym-114785"></a>

## UChaosClothAssetSKMClothingAsset::GetClothSimulationModelName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 612 · function

```
FName UChaosClothAssetSKMClothingAsset::GetClothSimulationModelName() const
```

AST · строки 612–617

```
614 Объявляет — int32 DashIndex;
615 Возвращает ClothSimulationModelId.FindLastChar(TEXT('-'), DashIndex) ? FName(ClothSimulationModelId.LeftChop(ClothSimulationModelId.Len() - DashIndex)) : FName()
```

<a id="sym-114786"></a>

## UChaosClothAssetSKMClothingAsset::GetClothSimulationModelIds

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 620 · function

```
TArray<FString> UChaosClothAssetSKMClothingAsset::GetClothSimulationModelIds() const
```

AST · строки 620–640

```
622 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
624 Объявляет — TArray<FString> ClothSimulationModelIds;
625 Если (Asset)
627   Объявляет — const int32 NumSimulationModels = Asset->GetNumClothSimulationModels();
628   Вызывает ClothSimulationModelIds.Reserve(NumSimulationModels)
629   Цикл — for (int32 ModelIndex = 0; ModelIndex < NumSimulationModels; ++ModelIndex)
631     Если (Asset->GetClothSimulationModel(ModelIndex).IsValid() && Asset->GetClothSimulationModel(ModelIndex)->GetNumLods())
633       Вызывает ClothSimulationModelIds.Emplace(MakeClothSimulationModelIdString( Asset->GetClothSimulationModelName(ModelIndex), Asset->GetAssetGuid(ModelIndex)))
639 Возвращает ClothSimulationModelIds
```

<a id="sym-114787"></a>

## UChaosClothAssetSKMClothingAsset::HasAnySimulationMeshData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 642 · function

```
bool UChaosClothAssetSKMClothingAsset::HasAnySimulationMeshData(const int32 LODIndex) const
```

AST · строки 642–655

```
644 Если (Asset && ClothSimulationModelIndex >= 0 && ClothSimulationModelIndex < Asset->GetNumClothSimulationModels())
646   Если (const TSharedPtr<const FChaosClothSimulationModel> ClothSimulationModel = Asset->GetClothSimulationModel(ClothSimulationModelIndex))
648     Возвращает ClothSimulationModel->IsValidLodIndex(LODIndex) && ClothSimulationModel->GetNumVertices(LODIndex) > 0 && ClothSimulationModel->GetNumTriangles(LODIndex) > 0
654 Возвращает false
```

<a id="sym-114788"></a>

## UChaosClothAssetSKMClothingAsset::GetTransientSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 657 · function

```
const TSharedPtr<const FChaosClothSimulationModel> & UChaosClothAssetSKMClothingAsset::GetTransientSimulationModel() const
```

Границы Ctags · строки 657–660

```
659 Возвращает TransientSimulationModel
```

<a id="sym-114789"></a>

## UChaosClothAssetSKMClothingAsset::RefreshBoneMapping

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingAsset.cpp, строка 662 · function

```
void UChaosClothAssetSKMClothingAsset::RefreshBoneMapping(USkeletalMesh * SkeletalMesh)
```

AST · строки 662–773

```
664 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosClothAssetSKMClothingAsset::RefreshBoneMapping)
667 Вызывает TransientSimulationModel.Reset()
669 Если (!SkeletalMesh)
671   Завершает вызов без значения
674 Если (!(GetAsset() && IsValid()))
676   Завершает вызов без значения
679 Объявляет — TSharedPtr<const FChaosClothSimulationModel> ClothSimulationModel = GetAsset()->GetClothSimulationModel(ClothSimulationModelIndex);
681 Если (!ClothSimulationModel)
683   Завершает вызов без значения
686 Объявляет — const int32 NumUsedBones = ClothSimulationModel->UsedBoneNames.Num();
688 Объявляет — TArray<int32> RemappedUsedBoneIndices;
689 Вызывает RemappedUsedBoneIndices.SetNumUninitialized(NumUsedBones)
691 Объявляет — bool bNeedsBoneRemap = false;
694 Цикл — for (int32 UsedBoneNameIndex = 0; UsedBoneNameIndex < NumUsedBones; ++UsedBoneNameIndex)
696   Объявляет — const FName& BoneName = ClothSimulationModel->UsedBoneNames[UsedBoneNameIndex];
697   Объявляет — int32 RefSkeletonBoneIndex = SkeletalMesh->GetRefSkeleton().FindBoneIndex(BoneName);
699   Обновляет bNeedsBoneRemap операцией |= с ClothSimulationModel->UsedBoneIndices[UsedBoneNameIndex] != RefSkeletonBoneIndex
701   Записывает в RemappedUsedBoneIndices[UsedBoneNameIndex] значение FMath::Max(0, RefSkeletonBoneIndex)
704 Объявляет — const int32 NumLODModels = ClothSimulationModel->ClothSimulationLodModels.Num();
706 Объявляет — TArray< TArray<uint16>, TInlineAllocator<16> > PerLODAdditionalRequiredBoneRemappedIndices;
707 Вызывает PerLODAdditionalRequiredBoneRemappedIndices.SetNum(NumLODModels)
711 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODModels; ++LODIndex)
713   Объявляет — const FChaosClothSimulationLodModel& LODModel = ClothSimulationModel->ClothSimulationLodModels[LODIndex];
714   Вызывает PerLODAdditionalRequiredBoneRemappedIndices[LODIndex].Reserve(LODModel.RequiredExtraBoneIndices.Num())
716   Перебор — for (uint16 BoneIndex : LODModel.RequiredExtraBoneIndices)
718     Объявляет — int32 BoneNameIndex = ClothSimulationModel->UsedBoneIndices.Find((int32)BoneIndex);
719     Если (BoneNameIndex != INDEX_NONE)
721       Объявляет — const FName& BoneName = ClothSimulationModel->UsedBoneNames[BoneNameIndex];
722       Объявляет — int32 RefSkeletonBoneNameIndex = SkeletalMesh->GetRefSkeleton().FindBoneIndex(BoneName);
725       Если (RefSkeletonBoneNameIndex != INDEX_NONE)
727         Вызывает PerLODAdditionalRequiredBoneRemappedIndices[LODIndex].Add((uint16)RefSkeletonBoneNameIndex)
732   Обновляет bNeedsBoneRemap операцией |= с PerLODAdditionalRequiredBoneRemappedIndices[LODIndex] != LODModel.RequiredExtraBoneIndices
737 Если (bNeedsBoneRemap)
740   Объявляет — TSharedPtr<FChaosClothSimulationModel> LocalMutTransientSimulationModel = MakeShared<FChaosClothSimulationModel>(*ClothSimulationModel);
742   Объявляет — const int32 ReferenceBoneNameIndex = ClothSimulationModel->UsedBoneIndices.Find(ClothSimulationModel->ReferenceBoneIndex);
744   Записывает в LocalMutTransientSimulationModel->ReferenceBoneIndex значение INDEX_NONE
745   Если (ReferenceBoneNameIndex != INDEX_NONE)
747     Объявляет — const FName& ReferenceBoneName = ClothSimulationModel->UsedBoneNames[ReferenceBoneNameIndex];
748     Записывает в LocalMutTransientSimulationModel->ReferenceBoneIndex значение SkeletalMesh->GetRefSkeleton().FindBoneIndex(ReferenceBoneName)
752   Если (LocalMutTransientSimulationModel->ReferenceBoneIndex == INDEX_NONE)
754     Записывает в LocalMutTransientSimulationModel->ReferenceBoneIndex значение 0
757   Вызывает check(RemappedUsedBoneIndices.Num() == LocalMutTransientSimulationModel->UsedBoneNames.Num())
758   Записывает в LocalMutTransientSimulationModel->UsedBoneIndices значение MoveTemp(RemappedUsedBoneIndices)
760   Вызывает check(LocalMutTransientSimulationModel->ClothSimulationLodModels.Num() == NumLODModels)
761   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODModels; ++LODIndex)
763     Объявляет — FChaosClothSimulationLodModel& LODModel = LocalMutTransientSimulationModel->ClothSimulationLodModels[LODIndex];
764     Записывает в LODModel.RequiredExtraBoneIndices значение MoveTemp(PerLODAdditionalRequiredBoneRemappedIndices[LODIndex])
770   Записывает в TransientSimulationModel значение LocalMutTransientSimulationModel
```

<a id="sym-114790"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::FSKMClothingSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 23 · prototype

```
UE::Chaos::ClothAsset::FSKMClothingSimulation::FSKMClothingSimulation()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114791"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::~FSKMClothingSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 24 · prototype

```
UE::Chaos::ClothAsset::FSKMClothingSimulation::~FSKMClothingSimulation()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114792"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::ResetConfigProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 26 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::ResetConfigProperties()
```

AST · строки 26–44

```
28 Вызывает check(IsInGameThread())
31 Перебор — for (FAssetClothSimulationProperties& Properties : AssetClothSimulationProperties)
33   Если (const UChaosClothAssetSKMClothingAsset* const ClothAssetSKMClothingAsset = Properties.Key)
35     Если (const int32 ClothSimulationModelIndex = ClothAssetSKMClothingAsset->GetClothSimulationModelIndex(); ClothSimulationModelIndex != INDEX_NONE)
37       Если (const UChaosClothAssetBase* const Asset = ClothAssetSKMClothingAsset->GetAsset(); ensure(Asset))
39         Вызывает Properties.Value.Initialize(Asset->GetCollections(ClothSimulationModelIndex))
```

<a id="sym-114793"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::RecreateClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 46 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::RecreateClothSimulationProxy()
```

AST · строки 46–54

```
48 Записывает в ClothSimulationProxy значение MakeShared<FClothSimulationProxy>(*this)
49 Если (ClothSimulationProxy.IsValid())
52   Вызывает ClothSimulationProxy->PostConstructor()
```

<a id="sym-114794"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetPropertyInteractor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 56 · function

```
UChaosClothAssetInteractor * UE::Chaos::ClothAsset::FSKMClothingSimulation::GetPropertyInteractor(const UChaosClothAssetBase * Asset,int32 ModelIndex) const
```

AST · строки 56–61

```
58 Объявляет — const int32 SimulationGroupId = GetSimulationGroupId(Asset, ModelIndex);
59 Вызывает checkf(SimulationGroupId != INDEX_NONE, TEXT("Invalid arguments"))
60 Возвращает AssetClothSimulationProperties[SimulationGroupId].Value.ClothOutfitInteractor
```

<a id="sym-114795"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 63 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::Initialize()
```

AST · строки 63–68

```
65 Вызывает Shutdown()
66 Записывает в CollisionSources значение MakeUnique<FCollisionSources>()
67 Записывает в ClothSimulationProxy значение MakeShared<FClothSimulationProxy>(*this)
```

<a id="sym-114796"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::Shutdown

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 70 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::Shutdown()
```

AST · строки 70–76

```
72 Вызывает DestroyActors()
73 Записывает в OwnerComponent значение nullptr
74 Записывает в CollisionSources значение nullptr
75 Записывает в ClothSimulationProxy значение nullptr
```

<a id="sym-114797"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::FillContextAndPrepareTick

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 78 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::FillContextAndPrepareTick(const USkeletalMeshComponent *,float InDeltaTime,IClothingSimulationContext * InOutContext,bool bIsInitialization,bool bForceTeleportResetOnly)
```

AST · строки 78–103

```
80 Если (FSKMClothingSimulationContext* const Context = static_cast<FSKMClothingSimulationContext*>(InOutContext))
82   Записывает в Context->DeltaTime значение InDeltaTime
84 Если (!bIsInitialization)
86   Если (ClothSimulationProxy.IsValid())
88     Если (bForceTeleportResetOnly)
90       Вызывает ClothSimulationProxy->ForcePendingReset_GameThread()
92     Иначе
94       Вызывает ClothSimulationProxy->PreProcess_GameThread(InDeltaTime)
95       Вызывает ClothSimulationProxy->PreSimulate_GameThread(InDeltaTime)
98       Записывает в bNeedsResetRestLengths значение false
```

<a id="sym-114798"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::CreateActor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 105 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::CreateActor(USkeletalMeshComponent * InOwnerComponent,const UClothingAssetBase * ClothingAsset,int32 SimDataIndex)
```

AST · строки 105–161

```
107 Вызывает check(InOwnerComponent)
108 Если (const UChaosClothAssetSKMClothingAsset* const ClothAssetSKMClothingAsset = Cast<UChaosClothAssetSKMClothingAsset>(ClothingAsset))
110   Если (const int32 ClothSimulationModelIndex = ClothAssetSKMClothingAsset->GetClothSimulationModelIndex(); ClothSimulationModelIndex != INDEX_NONE)
112     Объявляет — const UChaosClothAssetBase* const ClothAsset = ClothAssetSKMClothingAsset->GetAsset();
113     Вызывает check(ClothAsset)
115     Объявляет — const int32 NumClothSimulationModels = ClothAsset->GetNumClothSimulationModels();
116     Вызывает check(ClothSimulationModelIndex < NumClothSimulationModels)
119     Если (!OwnerComponent || OwnerComponent != InOwnerComponent)
121       Вызывает checkf(!OwnerComponent, TEXT("IClothingSimulationInterface::CreateActor() can't be called from multiple components."))
122       Записывает в OwnerComponent значение InOwnerComponent
125       Вызывает checkf(CollisionSources, TEXT("IClothingSimulationInterface::Initialize() must be called before calling IClothingSimulationInterface::CreateActor()."))
126       Вызывает CollisionSources->SetOwnerComponent(OwnerComponent)
127       Вызывает CollisionSources->SetCollideWithEnvironment(OwnerComponent->bCollideWithEnvironment)
131     Объявляет — const int32 PrevNum = AssetClothSimulationProperties.Num();
132     Вызывает AssetClothSimulationProperties.Reserve(SimDataIndex + 1)
133     Цикл — for (int32 Index = PrevNum; Index <= SimDataIndex; ++Index)
135       Вызывает AssetClothSimulationProperties.Emplace(nullptr, FChaosClothSimulationProperties())
139     Объявляет — auto ClothAssetPredicate = [ClothAsset, ClothSimulationModelIndex](const FAssetClothSimulationProperties& Properties) { return Properties.Key && Properties.Key->GetAsset() == ClothAsset && Properties.Key->GetClothSimulationModelIndex() == ClothSimulationModelIndex; };
146     Объявляет — const int32 FirstSimDataIndex = AssetClothSimulationProperties.IndexOfByPredicate(ClothAssetPredicate);
147     Если (FirstSimDataIndex == INDEX_NONE)
149       Объявляет — FChaosClothSimulationProperties& ClothSimulationProperties = AssetClothSimulationProperties[SimDataIndex].Value;
151       Вызывает ClothSimulationProperties.Initialize(ClothAsset->GetCollections(ClothSimulationModelIndex))
153     Иначе
153       Если (!ensureMsgf(SimDataIndex > FirstSimDataIndex, TEXT("CreateActor should be called with ascending SimDataIndex")))
155         Вызывает Swap(AssetClothSimulationProperties[SimDataIndex].Value, AssetClothSimulationProperties[FirstSimDataIndex].Value)
158     Записывает в AssetClothSimulationProperties[SimDataIndex].Key значение ClothAssetSKMClothingAsset
```

<a id="sym-114799"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::CreateActor::__anon84dc75ae0102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 140 · function

```
UE::Chaos::ClothAsset::FSKMClothingSimulation::CreateActor::__anon84dc75ae0102(const FAssetClothSimulationProperties& Properties)
```

Лямбда AST · строки 140–144

```
139 Захват лямбды — [ClothAsset, ClothSimulationModelIndex]
141 Возвращает Properties.Key && Properties.Key->GetAsset() == ClothAsset && Properties.Key->GetClothSimulationModelIndex() == ClothSimulationModelIndex
```

<a id="sym-114800"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::EndCreateActor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 163 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::EndCreateActor()
```

AST · строки 163–172

```
165 Вызывает CalculateLODHasAnyRenderClothMappingData()
167 Если (ClothSimulationProxy.IsValid())
170   Вызывает ClothSimulationProxy->PostConstructor()
```

<a id="sym-114801"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::DestroyActors

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 174 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::DestroyActors()
```

AST · строки 174–178

```
176 Вызывает AssetClothSimulationProperties.Reset()
177 Вызывает LODHasAnyRenderClothMappingData.Reset()
```

<a id="sym-114802"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::ShouldSimulateLOD

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 180 · function

```
bool UE::Chaos::ClothAsset::FSKMClothingSimulation::ShouldSimulateLOD(int32 OwnerLODIndex) const
```

AST · строки 180–187

```
182 Если (!OwnerComponent)
184   Возвращает false
186 Возвращает LODHasAnyRenderClothMappingData.IsValidIndex(OwnerLODIndex) && LODHasAnyRenderClothMappingData[OwnerLODIndex] && HasAnySimulationMeshData(OwnerLODIndex)
```

<a id="sym-114803"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::Simulate_AnyThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 189 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::Simulate_AnyThread(const IClothingSimulationContext * Context)
```

AST · строки 189–198

```
191 Если (const FSKMClothingSimulationContext* const SKMClothingSimulationContext = static_cast<const FSKMClothingSimulationContext*>(Context))
193   Если (ClothSimulationProxy.IsValid())
195     Вызывает ClothSimulationProxy->Tick()
```

<a id="sym-114804"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::ForceClothNextUpdateTeleportAndReset_AnyThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 200 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::ForceClothNextUpdateTeleportAndReset_AnyThread()
```

AST · строки 200–203

```
201 Пустое тело функции.
```

<a id="sym-114805"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::HardResetSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 205 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::HardResetSimulation(const IClothingSimulationContext * InContext)
```

AST · строки 205–212

```
207 Вызывает ResetConfigProperties()
208 Если (ClothSimulationProxy.IsValid())
210   Вызывает ClothSimulationProxy->HardResetSimulation_GameThread()
```

<a id="sym-114806"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::AppendSimulationData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 214 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::AppendSimulationData(TMap<int32,FClothSimulData> & InOutData,const USkeletalMeshComponent *,const USkinnedMeshComponent *) const
```

AST · строки 214–221

```
216 Если (ClothSimulationProxy.IsValid())
218   Вызывает ClothSimulationProxy->PostSimulate_GameThread(&InOutData)
219   Вызывает ClothSimulationProxy->PostProcess_GameThread(&InOutData)
```

<a id="sym-114807"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetBounds

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 223 · function

```
FBoxSphereBounds UE::Chaos::ClothAsset::FSKMClothingSimulation::GetBounds(const USkeletalMeshComponent *) const
```

AST · строки 223–230

```
225 Если (ClothSimulationProxy.IsValid())
227   Возвращает ClothSimulationProxy->CalculateBounds_AnyThread()
229 Возвращает FBoxSphereBounds(ForceInit)
```

<a id="sym-114808"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::AddExternalCollisions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 232 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::AddExternalCollisions(const FClothCollisionData & Data)
```

AST · строки 232–238

```
234 Если (CollisionSources)
236   Вызывает CollisionSources->AddExternalCollisions(Data)
```

<a id="sym-114809"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::ClearExternalCollisions

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 240 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::ClearExternalCollisions()
```

AST · строки 240–246

```
242 Если (CollisionSources)
244   Вызывает CollisionSources->ClearExternalCollisions()
```

<a id="sym-114810"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::SetNumIterations

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 248 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::SetNumIterations(int32 NumIterations)
```

AST · строки 248–257

```
250 Перебор — for (const TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade>& SolverPropertyFacade : GetSolverPropertyFacades())
252   Если (SolverPropertyFacade)
254     Вызывает SolverPropertyFacade->SetValue(::Chaos::FClothingSimulationSolver::NumIterationsName, NumIterations)
```

<a id="sym-114811"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::SetMaxNumIterations

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 259 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::SetMaxNumIterations(int32 MaxNumIterations)
```

AST · строки 259–268

```
261 Перебор — for (const TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade>& SolverPropertyFacade : GetSolverPropertyFacades())
263   Если (SolverPropertyFacade)
265     Вызывает SolverPropertyFacade->SetValue(::Chaos::FClothingSimulationSolver::MaxNumIterationsName, MaxNumIterations)
```

<a id="sym-114812"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::SetNumSubsteps

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 270 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::SetNumSubsteps(int32 NumSubsteps)
```

AST · строки 270–279

```
272 Перебор — for (const TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade>& SolverPropertyFacade : GetSolverPropertyFacades())
274   Если (SolverPropertyFacade)
276     Вызывает SolverPropertyFacade->SetValue(::Chaos::FClothingSimulationSolver::NumSubstepsName, NumSubsteps)
```

<a id="sym-114813"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetOwnerComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 281 · function

```
const USkinnedMeshComponent & UE::Chaos::ClothAsset::FSKMClothingSimulation::GetOwnerComponent() const
```

Границы Ctags · строки 281–285

```
283 Вызывает checkf(OwnerComponent, TEXT("No actors, owner component not set. Call CreateActor first."))
284 Возвращает *Cast<USkinnedMeshComponent>(OwnerComponent)
```

<a id="sym-114814"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetAssets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 287 · function

```
TArray<const UChaosClothAssetBase * > UE::Chaos::ClothAsset::FSKMClothingSimulation::GetAssets() const
```

AST · строки 287–302

```
289 Объявляет — TArray<const UChaosClothAssetBase*> Assets;
290 Вызывает Assets.Reserve(AssetClothSimulationProperties.Num())
291 Перебор — for (const FAssetClothSimulationProperties& Properties : AssetClothSimulationProperties)
293   Если (const UChaosClothAssetSKMClothingAsset* const ClothAssetSKMClothingAsset = Properties.Key)
295     Если (const UChaosClothAssetBase* const Asset = ClothAssetSKMClothingAsset->GetAsset())
297       Вызывает Assets.AddUnique(Asset)
301 Возвращает Assets
```

<a id="sym-114815"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetActiveClothSimulationModel

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 304 · function

```
TSharedPtr<const FChaosClothSimulationModel> UE::Chaos::ClothAsset::FSKMClothingSimulation::GetActiveClothSimulationModel(const UChaosClothAssetBase * Asset,int32 ModelIndex) const
```

AST · строки 304–333

```
307 Перебор — for (const FAssetClothSimulationProperties& SimProps : AssetClothSimulationProperties)
309   Объявляет — const UChaosClothAssetSKMClothingAsset* SKMClothingAsset = SimProps.Key;
311   Если (!SKMClothingAsset)
313     Переходит к следующей итерации — continue;
316   Если (!(SKMClothingAsset->GetAsset() == Asset && SKMClothingAsset->GetClothSimulationModelIndex() == ModelIndex))
318     Переходит к следующей итерации — continue;
321   Объявляет — TSharedPtr<const FChaosClothSimulationModel> TransientModel = SKMClothingAsset->GetTransientSimulationModel();
323   Если (TransientModel)
325     Возвращает TransientModel
328   Выходит из ближайшего цикла или switch — break;
332 Возвращает IClothComponentAdapter::GetActiveClothSimulationModel(Asset, ModelIndex)
```

<a id="sym-114816"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSimulationGroupId

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 335 · function

```
int32 UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSimulationGroupId(const UChaosClothAssetBase * Asset,int32 ModelIndex) const
```

AST · строки 335–350

```
337 Цикл — for (int32 Index = 0; Index < AssetClothSimulationProperties.Num(); ++Index)
339   Объявляет — const FAssetClothSimulationProperties& Properties = AssetClothSimulationProperties[Index];
340   Если (const UChaosClothAssetSKMClothingAsset* const ClothAssetSKMClothingAsset = Properties.Key)
342     Если (ClothAssetSKMClothingAsset->GetAsset() == Asset && ClothAssetSKMClothingAsset->GetClothSimulationModelIndex() == ModelIndex)
345       Возвращает Index
349 Возвращает INDEX_NONE
```

<a id="sym-114817"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNextLinkedSimulationGroupId

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 352 · function

```
int32 UE::Chaos::ClothAsset::FSKMClothingSimulation::GetNextLinkedSimulationGroupId(int32 PrevSimulationGroupId) const
```

AST · строки 352–376

```
354 Если (AssetClothSimulationProperties.IsValidIndex(PrevSimulationGroupId))
356   Если (const UChaosClothAssetSKMClothingAsset* const ClothAssetSKMClothingAsset = AssetClothSimulationProperties[PrevSimulationGroupId].Key)
358     Если (const UChaosClothAssetBase* const Asset = ClothAssetSKMClothingAsset->GetAsset())
360       Объявляет — const int32 ModelIndex = ClothAssetSKMClothingAsset->GetClothSimulationModelIndex();
361       Цикл — for (int32 Index = PrevSimulationGroupId + 1; Index < AssetClothSimulationProperties.Num(); ++Index)
363         Если (const UChaosClothAssetSKMClothingAsset* const NextClothAssetSKMClothingAsset = AssetClothSimulationProperties[Index].Key)
365           Если (NextClothAssetSKMClothingAsset->GetAsset() == Asset && NextClothAssetSKMClothingAsset->GetClothSimulationModelIndex() == ModelIndex)
368             Возвращает Index
375 Возвращает INDEX_NONE
```

<a id="sym-114818"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetReferenceSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 378 · function

```
const FReferenceSkeleton * UE::Chaos::ClothAsset::FSKMClothingSimulation::GetReferenceSkeleton() const
```

AST · строки 378–382

```
380 Вызывает checkf(OwnerComponent, TEXT("No actors, owner component not set. Call CreateActor first."))
381 Возвращает OwnerComponent->GetSkinnedAsset() ? &OwnerComponent->GetSkinnedAsset()->GetRefSkeleton() : nullptr
```

<a id="sym-114819"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetClothTeleportMode

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 384 · function

```
EClothingTeleportMode UE::Chaos::ClothAsset::FSKMClothingSimulation::GetClothTeleportMode() const
```

AST · строки 384–388

```
386 Вызывает checkf(OwnerComponent, TEXT("No actors, owner component not set. Call CreateActor first."))
387 Возвращает OwnerComponent->ClothTeleportMode
```

<a id="sym-114820"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::IsSimulationEnabled

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 390 · function

```
bool UE::Chaos::ClothAsset::FSKMClothingSimulation::IsSimulationEnabled() const
```

AST · строки 390–394

```
392 Вызывает checkf(OwnerComponent, TEXT("No actors, owner component not set. Call CreateActor first."))
393 Возвращает OwnerComponent->CanSimulateClothing()
```

<a id="sym-114821"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::IsSimulationSuspended

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 396 · function

```
bool UE::Chaos::ClothAsset::FSKMClothingSimulation::IsSimulationSuspended() const
```

AST · строки 396–400

```
398 Вызывает checkf(OwnerComponent, TEXT("No actors, owner component not set. Call CreateActor first."))
399 Возвращает OwnerComponent->IsClothingSimulationSuspended()
```

<a id="sym-114822"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetClothGeometryScale

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 402 · function

```
float UE::Chaos::ClothAsset::FSKMClothingSimulation::GetClothGeometryScale() const
```

AST · строки 402–406

```
404 Вызывает checkf(OwnerComponent, TEXT("No actors, owner component not set. Call CreateActor first."))
405 Возвращает OwnerComponent->ClothGeometryScale
```

<a id="sym-114823"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetPropertyCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 408 · function

```
const TArray<TSharedPtr<const FManagedArrayCollection>> & UE::Chaos::ClothAsset::FSKMClothingSimulation::GetPropertyCollections(const UChaosClothAssetBase * Asset,int32 ModelIndex) const
```

Границы Ctags · строки 408–413

```
410 Объявляет — const int32 SimulationGroupId = GetSimulationGroupId(Asset, ModelIndex);
411 Вызывает checkf(SimulationGroupId != INDEX_NONE, TEXT("Invalid arguments"))
412 Возвращает AssetClothSimulationProperties[SimulationGroupId].Value.PropertyCollections
```

<a id="sym-114824"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverPropertyCollections

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 415 · function

```
const TArray<TSharedPtr<const FManagedArrayCollection>> & UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverPropertyCollections() const
```

Границы Ctags · строки 415–423

```
417 Если (const FChaosClothSimulationProperties* const SolverProperties = FSKMClothingSimulation::GetSolverProperties())
419   Возвращает SolverProperties->PropertyCollections
421 Объявляет — static const TArray<TSharedPtr<const FManagedArrayCollection>> EmptyManagedArrayCollectionArray;
422 Возвращает EmptyManagedArrayCollectionArray
```

<a id="sym-114825"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::ClearPropertyCollectionsDirtyFlags

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 425 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::ClearPropertyCollectionsDirtyFlags(int32 LodIndex) const
```

AST · строки 425–441

```
427 Перебор — for (const FAssetClothSimulationProperties& Properties : AssetClothSimulationProperties)
429   Если (const UChaosClothAssetSKMClothingAsset* const ClothAssetSKMClothingAsset = Properties.Key)
431     Если (Properties.Value.CollectionPropertyFacades.IsValidIndex(LodIndex))
433       Объявляет — const TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade>& CollectionPropertyFacade = Properties.Value.CollectionPropertyFacades[LodIndex];
434       Если (CollectionPropertyFacade.IsValid())
436         Вызывает CollectionPropertyFacade->ClearDirtyFlags()
```

<a id="sym-114826"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::HasAnySimulationMeshData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 443 · function

```
bool UE::Chaos::ClothAsset::FSKMClothingSimulation::HasAnySimulationMeshData(int32 LodIndex) const
```

AST · строки 443–457

```
446 Перебор — for (const FAssetClothSimulationProperties& Properties : AssetClothSimulationProperties)
448   Если (const UChaosClothAssetSKMClothingAsset* const ClothAssetSKMClothingAsset = Properties.Key)
450     Если (ClothAssetSKMClothingAsset->HasAnySimulationMeshData(LodIndex))
452       Возвращает true
456 Возвращает false
```

<a id="sym-114827"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::AddReferencedObjects

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 459 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 459–468

```
461 Перебор — for (FAssetClothSimulationProperties& Properties : AssetClothSimulationProperties)
463   Если (Properties.Key && Properties.Value.ClothOutfitInteractor)
465     Вызывает Collector.AddReferencedObject(Properties.Value.ClothOutfitInteractor)
```

<a id="sym-114828"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetReferencerName

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 470 · function

```
FString UE::Chaos::ClothAsset::FSKMClothingSimulation::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UE::Chaos::ClothAsset::FSKMClothingSimulation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает TEXT("UE::Chaos::ClothAsset::FSKMClothingSimulation")
```

<a id="sym-114829"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 475 · function

```
const FChaosClothSimulationProperties * UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverProperties() const
```

AST · строки 475–488

```
477 Перебор — for (const FAssetClothSimulationProperties& Properties : AssetClothSimulationProperties)
479   Если (const UChaosClothAssetSKMClothingAsset* const ClothAssetSKMClothingAsset = Properties.Key)
481     Если (ClothAssetSKMClothingAsset->GetAsset())
483       Возвращает &Properties.Value
487 Возвращает nullptr
```

<a id="sym-114830"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverPropertyFacades

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 490 · function

```
const TArray<TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade>> & UE::Chaos::ClothAsset::FSKMClothingSimulation::GetSolverPropertyFacades() const
```

Границы Ctags · строки 490–498

```
492 Если (const FChaosClothSimulationProperties* const SolverProperties = FSKMClothingSimulation::GetSolverProperties())
494   Возвращает SolverProperties->CollectionPropertyFacades
496 Объявляет — static const TArray<TSharedPtr<::Chaos::Softs::FCollectionPropertyFacade>> EmptyManagedArrayCollectionArray;
497 Возвращает EmptyManagedArrayCollectionArray
```

<a id="sym-114831"></a>

## UE::Chaos::ClothAsset::FSKMClothingSimulation::CalculateLODHasAnyRenderClothMappingData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 500 · function

```
void UE::Chaos::ClothAsset::FSKMClothingSimulation::CalculateLODHasAnyRenderClothMappingData()
```

AST · строки 500–532

```
502 Вызывает LODHasAnyRenderClothMappingData.Reset()
503 Если (OwnerComponent)
505   Если (const USkeletalMesh* const SkeletalMesh = OwnerComponent->GetSkeletalMeshAsset())
507     Если (const FSkeletalMeshRenderData* const SkeletalMeshRenderData = SkeletalMesh->GetResourceForRendering())
509       Вызывает LODHasAnyRenderClothMappingData.Init(false, SkeletalMeshRenderData->LODRenderData.Num())
510       Цикл — for (int32 LodIndex = 0; LodIndex < SkeletalMeshRenderData->LODRenderData.Num(); ++LodIndex)
512         Перебор — for (const FSkelMeshRenderSection& SkelMeshRenderSection : SkeletalMeshRenderData->LODRenderData[LodIndex].RenderSections)
514           Если (SkelMeshRenderSection.HasClothingData() && AssetClothSimulationProperties.IsValidIndex(SkelMeshRenderSection.CorrespondClothAssetIndex))
517             Если (const UChaosClothAssetSKMClothingAsset* const ClothAssetSKMClothingAsset = AssetClothSimulationProperties[SkelMeshRenderSection.CorrespondClothAssetIndex].Key)
519               Если (SkelMeshRenderSection.ClothingData.AssetGuid == ClothAssetSKMClothingAsset->GetAssetGuid() && SkelMeshRenderSection.ClothingData.AssetLodIndex == LodIndex)
522                 Записывает в LODHasAnyRenderClothMappingData[LodIndex] значение true
523                 Переходит к следующей итерации — continue;
```

<a id="sym-114832"></a>

## UChaosClothAssetSKMClothingSimulationFactory::UChaosClothAssetSKMClothingSimulationFactory

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 535 · prototype

```
UChaosClothAssetSKMClothingSimulationFactory::UChaosClothAssetSKMClothingSimulationFactory()
```

Явное объявление · строки 535–535

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114833"></a>

## UChaosClothAssetSKMClothingSimulationFactory::~UChaosClothAssetSKMClothingSimulationFactory

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 536 · prototype

```
UChaosClothAssetSKMClothingSimulationFactory::~UChaosClothAssetSKMClothingSimulationFactory()
```

Явное объявление · строки 536–536

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114834"></a>

## UChaosClothAssetSKMClothingSimulationFactory::SupportsAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 538 · function

```
bool UChaosClothAssetSKMClothingSimulationFactory::SupportsAsset(const UClothingAssetBase * Asset) const
```

AST · строки 538–541

```
540 Возвращает Cast<UChaosClothAssetSKMClothingAsset>(Asset) != nullptr
```

<a id="sym-114835"></a>

## UChaosClothAssetSKMClothingSimulationFactory::CreateInteractor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulation.cpp, строка 543 · function

```
UClothingSimulationInteractor * UChaosClothAssetSKMClothingSimulationFactory::CreateInteractor()
```

AST · строки 543–546

```
545 Возвращает NewObject<UChaosClothAssetSKMClothingSimulationInteractor>(GetTransientPackage())
```

<a id="sym-114836"></a>

## UChaosClothAssetSKMClothingInteractor::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 12 · function

```
void UChaosClothAssetSKMClothingInteractor::Initialize(const UChaosClothAssetSKMClothingAsset * InClothingAsset,int32 InClothingId)
```

AST · строки 12–16

```
14 Записывает в ClothingId значение InClothingId
15 Записывает в ClothingAsset значение InClothingAsset
```

<a id="sym-114837"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::Sync

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 18 · function

```
void UChaosClothAssetSKMClothingSimulationInteractor::Sync(IClothingSimulationInterface * Simulation,const IClothingSimulationContext * Context)
```

AST · строки 18–53

```
20 Объявляет — using namespace UE::Chaos::ClothAsset;
22 Вызывает check(Simulation)
23 Вызывает check(Context)
25 Объявляет — FSKMClothingSimulation* const SKMClothingSimulation = static_cast<FSKMClothingSimulation*>(Simulation);
28 Перебор — for (TPair<FName, TObjectPtr<UClothingInteractor>>& ClothingInteractor : ClothingInteractors)
30   Если (const UChaosClothAssetSKMClothingInteractor* const DummyClothingInteractor = Cast<UChaosClothAssetSKMClothingInteractor>(ClothingInteractor.Value))
32     Если (const UChaosClothAssetSKMClothingAsset* const ClothingAsset = DummyClothingInteractor->ClothingAsset)
34       Если (const int32 ModelIndex = ClothingAsset->GetClothSimulationModelIndex(); ModelIndex != INDEX_NONE)
36         Записывает в ClothingInteractor.Value значение SKMClothingSimulation->GetPropertyInteractor(ClothingAsset->GetAsset(), ModelIndex)
45 Перебор — for (FCommand& Command : Commands)
47   Вызывает Command.Execute(SKMClothingSimulation)
49 Вызывает Commands.Reset()
52 Вызывает UClothingSimulationInteractor::Sync(Simulation, Context)
```

<a id="sym-114838"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::PhysicsAssetUpdated

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 55 · function

```
void UChaosClothAssetSKMClothingSimulationInteractor::PhysicsAssetUpdated()
```

AST · строки 55–62

```
57 Объявляет — using namespace UE::Chaos::ClothAsset;
58 Вызывает Commands.Add(FCommand::CreateLambda([](FSKMClothingSimulation* SKMClothingSimulation) { SKMClothingSimulation->RecreateClothSimulationProxy(); }))
```

<a id="sym-114839"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::PhysicsAssetUpdated::__anon372dd0a90102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 59 · function

```
UChaosClothAssetSKMClothingSimulationInteractor::PhysicsAssetUpdated::__anon372dd0a90102(FSKMClothingSimulation* SKMClothingSimulation)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Вызывает SKMClothingSimulation->RecreateClothSimulationProxy()
```

<a id="sym-114840"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::ClothConfigUpdated

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 64 · function

```
void UChaosClothAssetSKMClothingSimulationInteractor::ClothConfigUpdated()
```

AST · строки 64–71

```
66 Объявляет — using namespace UE::Chaos::ClothAsset;
67 Вызывает Commands.Add(FCommand::CreateLambda([](FSKMClothingSimulation* SKMClothingSimulation) { SKMClothingSimulation->ResetConfigProperties(); }))
```

<a id="sym-114841"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::ClothConfigUpdated::__anon372dd0a90202

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 68 · function

```
UChaosClothAssetSKMClothingSimulationInteractor::ClothConfigUpdated::__anon372dd0a90202(FSKMClothingSimulation* SKMClothingSimulation)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — []
69 Вызывает SKMClothingSimulation->ResetConfigProperties()
```

<a id="sym-114842"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::SetAnimDriveSpringStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 73 · function

```
void UChaosClothAssetSKMClothingSimulationInteractor::SetAnimDriveSpringStiffness(float Stiffness)
```

AST · строки 73–83

```
75 Перебор — for (TPair<FName, TObjectPtr<UClothingInteractor>>& ClothingInteractor : ClothingInteractors)
77   Если (UChaosClothAssetInteractor* const ClothAssetInteractor = Cast<UChaosClothAssetInteractor>(ClothingInteractor.Value))
79     Объявляет — constexpr int32 AllLODIndices = -1;
80     Вызывает ClothAssetInteractor->SetFloatPropertyValue(::Chaos::Softs::FPBDAnimDriveConstraint::AnimDriveStiffnessName, AllLODIndices, Stiffness)
```

<a id="sym-114843"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::EnableGravityOverride

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 85 · function

```
void UChaosClothAssetSKMClothingSimulationInteractor::EnableGravityOverride(const FVector & Gravity)
```

Передаёт управление UE_LOGF с аргументами LogChaosClothAsset, Warning, "EnableGravityOverride is not implemented for the Cloth Asset Clothing Simulation Interactor.". Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает UE_LOGF(LogChaosClothAsset, Warning, "EnableGravityOverride is not implemented for the Cloth Asset Clothing Simulation Interactor.")
```

<a id="sym-114844"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::DisableGravityOverride

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 90 · function

```
void UChaosClothAssetSKMClothingSimulationInteractor::DisableGravityOverride()
```

Передаёт управление UE_LOGF с аргументами LogChaosClothAsset, Warning, "DisableGravityOverride is not implemented for the Cloth Asset Clothing Simulation Interactor.". Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает UE_LOGF(LogChaosClothAsset, Warning, "DisableGravityOverride is not implemented for the Cloth Asset Clothing Simulation Interactor.")
```

<a id="sym-114845"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::SetNumIterations

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 95 · function

```
void UChaosClothAssetSKMClothingSimulationInteractor::SetNumIterations(int32 NumIterations)
```

AST · строки 95–105

```
97 Объявляет — using namespace UE::Chaos::ClothAsset;
98 Вызывает Commands.Add(FCommand::CreateLambda([NumIterations](FSKMClothingSimulation* SKMClothingSimulation) { if (SKMClothingSimulation) { SKMClothingSimulation->SetNumIterations(NumIterations); } }))
```

<a id="sym-114846"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::SetNumIterations::__anon372dd0a90302

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 99 · function

```
UChaosClothAssetSKMClothingSimulationInteractor::SetNumIterations::__anon372dd0a90302(FSKMClothingSimulation* SKMClothingSimulation)
```

Лямбда AST · строки 99–104

```
98 Захват лямбды — [NumIterations]
100 Если (SKMClothingSimulation)
102   Вызывает SKMClothingSimulation->SetNumIterations(NumIterations)
```

<a id="sym-114847"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::SetMaxNumIterations

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 107 · function

```
void UChaosClothAssetSKMClothingSimulationInteractor::SetMaxNumIterations(int32 MaxNumIterations)
```

AST · строки 107–117

```
109 Объявляет — using namespace UE::Chaos::ClothAsset;
110 Вызывает Commands.Add(FCommand::CreateLambda([MaxNumIterations](FSKMClothingSimulation* SKMClothingSimulation) { if (SKMClothingSimulation) { SKMClothingSimulation->SetMaxNumIterations(MaxNumIterations); } }))
```

<a id="sym-114848"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::SetMaxNumIterations::__anon372dd0a90402

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 111 · function

```
UChaosClothAssetSKMClothingSimulationInteractor::SetMaxNumIterations::__anon372dd0a90402(FSKMClothingSimulation* SKMClothingSimulation)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — [MaxNumIterations]
112 Если (SKMClothingSimulation)
114   Вызывает SKMClothingSimulation->SetMaxNumIterations(MaxNumIterations)
```

<a id="sym-114849"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::SetNumSubsteps

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 119 · function

```
void UChaosClothAssetSKMClothingSimulationInteractor::SetNumSubsteps(int32 NumSubsteps)
```

AST · строки 119–129

```
121 Объявляет — using namespace UE::Chaos::ClothAsset;
122 Вызывает Commands.Add(FCommand::CreateLambda([NumSubsteps](FSKMClothingSimulation* SKMClothingSimulation) { if (SKMClothingSimulation) { SKMClothingSimulation->SetNumSubsteps(NumSubsteps); } }))
```

<a id="sym-114850"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::SetNumSubsteps::__anon372dd0a90502

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 123 · function

```
UChaosClothAssetSKMClothingSimulationInteractor::SetNumSubsteps::__anon372dd0a90502(FSKMClothingSimulation* SKMClothingSimulation)
```

Лямбда AST · строки 123–128

```
122 Захват лямбды — [NumSubsteps]
124 Если (SKMClothingSimulation)
126   Вызывает SKMClothingSimulation->SetNumSubsteps(NumSubsteps)
```

<a id="sym-114851"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::CreateClothingInteractor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.cpp, строка 131 · function

```
void UChaosClothAssetSKMClothingSimulationInteractor::CreateClothingInteractor(const UClothingAssetBase * ClothingAsset,int32 ClothingId)
```

AST · строки 131–141

```
133 Если (const UChaosClothAssetSKMClothingAsset* const SKMClothingAsset = Cast<const UChaosClothAssetSKMClothingAsset>(ClothingAsset))
135   Объявляет — UChaosClothAssetSKMClothingInteractor* const ClothingInteractor = NewObject<UChaosClothAssetSKMClothingInteractor>(this);
136   Вызывает check(ClothingInteractor)
137   Вызывает ClothingInteractor->Initialize(SKMClothingAsset, ClothingId)
139   Вызывает ClothingInteractors.Emplace(ClothingAsset->GetName(), ClothingInteractor)
```

<a id="sym-114852"></a>

## UChaosClothAssetSKMClothingInteractor::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.h, строка 23 · prototype

```
void UChaosClothAssetSKMClothingInteractor::Initialize(const UChaosClothAssetSKMClothingAsset * InClothingAsset,int32 InClothingId)
```

[Разбор связанной реализации](symbols-0115.md#sym-114836)

<a id="sym-114853"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::DECLARE_DELEGATE_OneParam

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.h, строка 36 · prototype

```
UChaosClothAssetSKMClothingSimulationInteractor::DECLARE_DELEGATE_OneParam(FCommand,UE::Chaos::ClothAsset::FSKMClothingSimulation *)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FCommand,UE::Chaos::ClothAsset::FSKMClothingSimulation *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-114854"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::Sync

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.h, строка 40 · prototype

```
void UChaosClothAssetSKMClothingSimulationInteractor::Sync(IClothingSimulationInterface * InSimulation,const IClothingSimulationContext * InContext)
```

[Разбор связанной реализации](symbols-0115.md#sym-114837)

<a id="sym-114855"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::PhysicsAssetUpdated

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.h, строка 42 · prototype

```
void UChaosClothAssetSKMClothingSimulationInteractor::PhysicsAssetUpdated()
```

[Разбор связанной реализации](symbols-0115.md#sym-114838)

<a id="sym-114856"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::ClothConfigUpdated

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.h, строка 43 · prototype

```
void UChaosClothAssetSKMClothingSimulationInteractor::ClothConfigUpdated()
```

[Разбор связанной реализации](symbols-0115.md#sym-114840)

<a id="sym-114857"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::SetAnimDriveSpringStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.h, строка 44 · prototype

```
void UChaosClothAssetSKMClothingSimulationInteractor::SetAnimDriveSpringStiffness(float InStiffness)
```

[Разбор связанной реализации](symbols-0115.md#sym-114842)

<a id="sym-114858"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::EnableGravityOverride

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.h, строка 45 · prototype

```
void UChaosClothAssetSKMClothingSimulationInteractor::EnableGravityOverride(const FVector & InVector)
```

[Разбор связанной реализации](symbols-0115.md#sym-114843)

<a id="sym-114859"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::DisableGravityOverride

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.h, строка 46 · prototype

```
void UChaosClothAssetSKMClothingSimulationInteractor::DisableGravityOverride()
```

[Разбор связанной реализации](symbols-0115.md#sym-114844)

<a id="sym-114860"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::SetNumIterations

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.h, строка 48 · prototype

```
void UChaosClothAssetSKMClothingSimulationInteractor::SetNumIterations(int32 NumIterations)
```

[Разбор связанной реализации](symbols-0115.md#sym-114845)

<a id="sym-114861"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::SetMaxNumIterations

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.h, строка 49 · prototype

```
void UChaosClothAssetSKMClothingSimulationInteractor::SetMaxNumIterations(int32 MaxNumIterations)
```

[Разбор связанной реализации](symbols-0115.md#sym-114847)

<a id="sym-114862"></a>

## UChaosClothAssetSKMClothingSimulationInteractor::SetNumSubsteps

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothAssetSKMClothingSimulationInteractor.h, строка 50 · prototype

```
void UChaosClothAssetSKMClothingSimulationInteractor::SetNumSubsteps(int32 NumSubsteps)
```

[Разбор связанной реализации](symbols-0115.md#sym-114849)

<a id="sym-114863"></a>

## FChaosClothSimulationProperties::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 26 · function

```
void FChaosClothSimulationProperties::Initialize(const TArray<TSharedRef<const FManagedArrayCollection>> & AssetCollections)
```

AST · строки 26–44

```
28 Объявляет — using namespace ::Chaos::Softs;
29 Вызывает PropertyCollections.Reset(AssetCollections.Num())
30 Вызывает CollectionPropertyFacades.Reset(AssetCollections.Num())
31 Перебор — for (const TSharedRef<const FManagedArrayCollection>& AssetCollection : AssetCollections)
33   Объявляет — TSharedPtr<FManagedArrayCollection> PropertyCollection = MakeShared<FManagedArrayCollection>();
34   Объявляет — TSharedRef<FCollectionPropertyMutableFacade> CollectionPropertyMutableFacade = MakeShared<FCollectionPropertyMutableFacade>(PropertyCollection);
35   Вызывает CollectionPropertyMutableFacade->Copy(*AssetCollection)
36   Вызывает CollectionPropertyFacades.Emplace(StaticCastSharedRef<FCollectionPropertyFacade>(CollectionPropertyMutableFacade))
37   Вызывает PropertyCollections.Emplace(MoveTemp(PropertyCollection))
39 Если (!ClothOutfitInteractor)
41   Записывает в ClothOutfitInteractor значение NewObject<UChaosClothAssetInteractor>()
43 Вызывает ClothOutfitInteractor->SetProperties(CollectionPropertyFacades)
```

<a id="sym-114864"></a>

## UChaosClothComponent::UChaosClothComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 46 · function

```
UChaosClothComponent::UChaosClothComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 46–75

```
47 Инициализирует — : Super(ObjectInitializer) , bUseAttachedParentAsPoseComponent(1) // By default use the parent component as leader pose component , bWaitForParallelTask(0) , bEnableSimulation(1) , bSuspendSimulation(0) , bBindToLeaderComponent(0) , bTeleport(0) , bReset(1) , bCollideWithEnvironment(0) #if WITH_EDITORONLY_DATA , bSimulateInEditor(0) #endif , TeleportDistanceThreshold(300.f) , TeleportRotationThreshold(0.f) , ClothTeleportDistThresholdSquared(UE::ClothingSimulation::TeleportHelpers::ComputeTeleportDistanceThresholdSquared(TeleportDistanceThreshold)) , ClothTeleportCosineThresholdInRad(UE::ClothingSimulation::TeleportHelpers::ComputeTeleportCosineRotationThreshold(TeleportRotationThreshold)) , ClothTeleportMode(EClothingTeleportMode::None) , CollisionSources(MakeUnique<UE::Chaos::ClothAsset::FCollisionSources>(this, (bool)bCollideWithEnvironment))
66 Записывает в PrimaryComponentTick.EndTickGroup значение TG_PostPhysics
69 Записывает в EndTickFunction.TickGroup значение TG_LastDemotable
70 Записывает в EndTickFunction.EndTickGroup значение TG_LastDemotable
71 Записывает в EndTickFunction.bCanEverTick значение true
72 Записывает в EndTickFunction.bStartWithTickEnabled значение true
74 Записывает в PrevRootBoneMatrix значение GetBoneMatrix(0)
```

<a id="sym-114865"></a>

## UChaosClothComponent::UChaosClothComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 77 · function

```
UChaosClothComponent::UChaosClothComponent(FVTableHelper & Helper)
```

AST · строки 77–80

```
78 Инициализирует — : Super(Helper)
79 Пустое тело функции.
```

<a id="sym-114866"></a>

## UChaosClothComponent::~UChaosClothComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 82 · prototype

```
UChaosClothComponent::~UChaosClothComponent()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114867"></a>

## UChaosClothComponent::SetAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 84 · function

```
void UChaosClothComponent::SetAsset(UChaosClothAssetBase * InAsset)
```

AST с фрагментами · строки 84–93

```
86 Вызывает SetSkinnedAssetAndUpdate(InAsset)
88 Ветка препроцессора — #if WITH_EDITORONLY_DATA
89   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Asset = InAsset;
91   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114868"></a>

## UChaosClothComponent::GetAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 95 · function

```
UChaosClothAssetBase * UChaosClothComponent::GetAsset() const
```

AST · строки 95–98

```
97 Возвращает Cast<UChaosClothAssetBase>(GetSkinnedAsset())
```

<a id="sym-114869"></a>

## UChaosClothComponent::SetClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 100 · function

```
void UChaosClothComponent::SetClothAsset(UChaosClothAsset * InClothAsset)
```

Передаёт управление SetAsset с аргументами InClothAsset. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает SetAsset(InClothAsset)
```

<a id="sym-114870"></a>

## UChaosClothComponent::GetClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 105 · function

```
UChaosClothAsset * UChaosClothComponent::GetClothAsset() const
```

AST · строки 105–108

```
107 Возвращает Cast<UChaosClothAsset>(GetAsset())
```

<a id="sym-114871"></a>

## UChaosClothComponent::IsSimulationSuspended

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 110 · function

```
bool UChaosClothComponent::IsSimulationSuspended() const
```

AST · строки 110–113

```
112 Возвращает bSuspendSimulation || !IsSimulationEnabled()
```

<a id="sym-114872"></a>

## UChaosClothComponent::IsSimulationEnabled

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 115 · function

```
bool UChaosClothComponent::IsSimulationEnabled() const
```

AST · строки 115–120

```
117 Объявляет — static IConsoleVariable* const CVarClothPhysics = IConsoleManager::Get().FindConsoleVariable(TEXT("p.ClothPhysics"));
119 Возвращает bEnableSimulation && ClothSimulationProxy.IsValid() && (!CVarClothPhysics || CVarClothPhysics->GetBool())
```

<a id="sym-114873"></a>

## UChaosClothComponent::ResetConfigProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 122 · function

```
void UChaosClothComponent::ResetConfigProperties()
```

AST · строки 122–143

```
124 Вызывает ClothSimulationProperties.Reset()
126 Если (IsRegistered())
128   Если (GetAsset())
130     Объявляет — const int32 NumClothSimulationModels = GetAsset()->GetNumClothSimulationModels();
131     Вызывает ClothSimulationProperties.SetNum(NumClothSimulationModels)
133     Цикл — for (int32 ModelIndex = 0; ModelIndex < NumClothSimulationModels; ++ModelIndex)
135       Вызывает ClothSimulationProperties[ModelIndex].Initialize(GetAsset()->GetCollections(ModelIndex))
139 Иначе
141   Вызывает UE_LOGF(LogChaosClothAsset, Warning, "Chaos Cloth Component [%ls]: Trying to reset runtime config properties without being registered.", *GetName())
```

<a id="sym-114874"></a>

## UChaosClothComponent::UpdateConfigProperties

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 145 · function

```
void UChaosClothComponent::UpdateConfigProperties()
```

AST · строки 145–168

```
147 Объявляет — using namespace ::Chaos::Softs;
148 Если (IsRegistered())
150   Если (GetAsset() && GetAsset()->GetNumClothSimulationModels() == ClothSimulationProperties.Num())
152     Цикл — for (int32 ModelIndex = 0; ModelIndex < ClothSimulationProperties.Num(); ++ModelIndex)
154       Объявляет — const TArray<TSharedRef<const FManagedArrayCollection>>& AssetCollections = GetAsset()->GetCollections(ModelIndex);
155       Объявляет — TArray<TSharedPtr<const FManagedArrayCollection>>& PropertyCollections = ClothSimulationProperties[ModelIndex].PropertyCollections;
156       Если (AssetCollections.Num() == PropertyCollections.Num())
158         Объявляет — TArray<TSharedPtr<FCollectionPropertyFacade>>& CollectionPropertyFacades = ClothSimulationProperties[ModelIndex].CollectionPropertyFacades;
159         Вызывает check(CollectionPropertyFacades.Num() == AssetCollections.Num())
160         Цикл — for (int32 LODIndex = 0; LODIndex < AssetCollections.Num(); ++LODIndex)
162           Вызывает CollectionPropertyFacades[LODIndex]->UpdateProperties(AssetCollections[LODIndex].ToSharedPtr())
```

<a id="sym-114875"></a>

## UChaosClothComponent::WaitForExistingParallelClothSimulation_GameThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 170 · function

```
void UChaosClothComponent::WaitForExistingParallelClothSimulation_GameThread()
```

AST · строки 170–175

```
173 Вызывает check(IsInGameThread())
174 Вызывает HandleExistingParallelSimulation()
```

<a id="sym-114876"></a>

## UChaosClothComponent::RecreateClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 177 · function

```
void UChaosClothComponent::RecreateClothSimulationProxy()
```

AST · строки 177–193

```
179 Если (IsRegistered())
181   Вызывает ClothSimulationProxy.Reset()
183   Если (GetAsset() && GetAsset()->HasValidClothSimulationModels())
186     Вызывает CreateClothSimulationProxyImpl()
189 Иначе
191   Вызывает UE_LOGF(LogChaosClothAsset, Warning, "Chaos Cloth Component [%ls]: Trying to recreate the simulation proxy without being registered.", *GetName())
```

<a id="sym-114877"></a>

## UChaosClothComponent::PostLoad

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 195 · function

```
void UChaosClothComponent::PostLoad()
```

AST · строки 195–200

```
197 Вызывает Super::PostLoad()
199 Вызывает RefreshAsset()
```

<a id="sym-114878"></a>

## UChaosClothComponent::PostDuplicate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 202 · function

```
void UChaosClothComponent::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 202–207

```
204 Вызывает Super::PostDuplicate(bDuplicateForPIE)
206 Вызывает RefreshAsset()
```

<a id="sym-114879"></a>

## UChaosClothComponent::RefreshAsset

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 209 · function

```
void UChaosClothComponent::RefreshAsset()
```

AST с фрагментами · строки 209–216

```
211 Ветка препроцессора — #if WITH_EDITORONLY_DATA
212   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Asset = GetAsset();
214   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-114880"></a>

## UChaosClothComponent::PostEditChangeProperty

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 219 · function

```
void UChaosClothComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 219–248

```
221 Если (const FProperty* const Property = PropertyChangedEvent.Property)
223   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UChaosClothComponent, Asset))
226   Вызывает SetAsset(Asset)
228   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UChaosClothComponent, bSimulateInEditor))
231   Вызывает SetSimulateInEditor(bSimulateInEditor)
233   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UChaosClothComponent, bCollideWithEnvironment))
235     Вызывает CollisionSources->SetCollideWithEnvironment(bCollideWithEnvironment)
237   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UChaosClothComponent, TeleportDistanceThreshold))
239     Записывает в ClothTeleportDistThresholdSquared значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportDistanceThresholdSquared(TeleportDistanceThreshold)
241   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UChaosClothComponent, TeleportRotationThreshold))
243     Записывает в ClothTeleportCosineThresholdInRad значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportCosineRotationThreshold(TeleportRotationThreshold)
247 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-114881"></a>

## UChaosClothComponent::PostEditImport

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 250 · function

```
void UChaosClothComponent::PostEditImport()
```

AST · строки 250–256

```
252 Вызывает Super::PostEditImport()
255 Вызывает RefreshAsset()
```

<a id="sym-114882"></a>

## UChaosClothComponent::CanEditChange

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 258 · function

```
bool UChaosClothComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 258–274

```
260 Если (!Super::CanEditChange(InProperty))
262   Возвращает false
265 Объявляет — const FName& Name = InProperty->GetFName();
267 Если (Name == GET_MEMBER_NAME_CHECKED(ThisClass, SimulationAsset))
269   Объявляет — static const auto CVarEnableSimulationDataflow = IConsoleManager::Get().FindConsoleVariable(TEXT("p.Dataflow.EnableSimulation"));
270   Возвращает CVarEnableSimulationDataflow->GetBool()
273 Возвращает true
```

<a id="sym-114883"></a>

## UChaosClothComponent::GetComponentInstanceData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 276 · function

```
TStructOnScope<FActorComponentInstanceData> UChaosClothComponent::GetComponentInstanceData() const
```

AST · строки 276–279

```
278 Возвращает MakeStructOnScope<FActorComponentInstanceData, FChaosClothComponentInstanceData>(this)
```

<a id="sym-114884"></a>

## UChaosClothComponent::OnRegister

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 282 · function

```
void UChaosClothComponent::OnRegister()
```

AST · строки 282–313

```
284 Вызывает LLM_SCOPE(ELLMTag::Chaos)
287 Вызывает Super::OnRegister()
290 Вызывает UpdateComponentSpaceTransforms()
293 Вызывает ResetConfigProperties()
296 Вызывает RecreateClothSimulationProxy()
299 Вызывает UpdateVisibility()
302 Вызывает CollisionSources->SetCollideWithEnvironment(bCollideWithEnvironment)
305 Вызывает UE::Dataflow::RegisterSimulationInterface(this)
308 Записывает в ClothTeleportDistThresholdSquared значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportDistanceThresholdSquared(TeleportDistanceThreshold)
309 Записывает в ClothTeleportCosineThresholdInRad значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportCosineRotationThreshold(TeleportRotationThreshold)
312 Вызывает RegisterEndTick(ShouldUseEndTickWait() && !IsSimulationSuspended() && !ShouldWaitForParallelSimulationInTickComponent())
```

<a id="sym-114885"></a>

## UChaosClothComponent::SetComponentTickEnabled

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 315 · function

```
void UChaosClothComponent::SetComponentTickEnabled(bool bEnabled)
```

AST · строки 315–324

```
317 Вызывает Super::SetComponentTickEnabled(bEnabled)
320 Если (!bEnabled)
322   Вызывает RegisterEndTick(false)
```

<a id="sym-114886"></a>

## UChaosClothComponent::OnUnregister

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 326 · function

```
void UChaosClothComponent::OnUnregister()
```

AST · строки 326–340

```
328 Вызывает RegisterEndTick(false)
330 Вызывает Super::OnUnregister()
333 Вызывает ClothSimulationProxy.Reset()
336 Вызывает ClothSimulationProperties.Reset()
339 Вызывает UE::Dataflow::UnregisterSimulationInterface(this)
```

<a id="sym-114887"></a>

## UChaosClothComponent::IsComponentTickEnabled

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 342 · function

```
bool UChaosClothComponent::IsComponentTickEnabled() const
```

AST · строки 342–353

```
344 Объявляет — bool bLeaderClothComponentTickEnabled = false;
345 Если (bBindToLeaderComponent)
347   Если (UChaosClothComponent* const LeaderComponent = Cast<UChaosClothComponent>(LeaderPoseComponent.Get()))
349     Записывает в bLeaderClothComponentTickEnabled значение LeaderComponent->IsComponentTickEnabled()
352 Возвращает (bEnableSimulation || bLeaderClothComponentTickEnabled) && Super::IsComponentTickEnabled()
```

<a id="sym-114888"></a>

## UChaosClothComponent::TickComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 355 · function

```
void UChaosClothComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 355–395

```
357 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Physics)
358 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ClothComponentTick)
361 Вызывает RegisterEndTick(ShouldUseEndTickWait() && !IsSimulationSuspended() && !ShouldWaitForParallelSimulationInTickComponent())
364 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
367 Вызывает HandleExistingParallelSimulation()
369 Если (IsSimulationEnabled())
371   Вызывает UpdateClothTeleport()
374 Если (!SimulationAsset.DataflowAsset)
377   Вызывает StartNewParallelSimulation(DeltaTime)
380   Если (ShouldWaitForParallelSimulationInTickComponent())
382     Вызывает HandleExistingParallelSimulation()
386 Ветка препроцессора — #if WITH_EDITOR
387   Если (TickType == LEVELTICK_ViewportsOnly && bTickOnceInEditor && !bSimulateInEditor)
390     Записывает в bTickInEditor значение false
391     Записывает в bTickOnceInEditor значение false
394 Записывает в bResetRestLengthsFromMorphTarget значение false
```

<a id="sym-114889"></a>

## UChaosClothComponent::RequiresPreEndOfFrameSync

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 397 · function

```
bool UChaosClothComponent::RequiresPreEndOfFrameSync() const
```

AST · строки 397–411

```
399 Если (!ShouldUseEndTickWait() && !IsSimulationSuspended() && !ShouldWaitForParallelSimulationInTickComponent())
401   Возвращает true
403 Если (bBindToLeaderComponent)
405   Если (UChaosClothComponent* const LeaderComponent = LeaderClothComponent.Get())
407     Возвращает LeaderComponent->RequiresPreEndOfFrameSync()
410 Возвращает Super::RequiresPreEndOfFrameSync()
```

<a id="sym-114890"></a>

## UChaosClothComponent::OnPreEndOfFrameSync

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 413 · function

```
void UChaosClothComponent::OnPreEndOfFrameSync()
```

AST · строки 413–421

```
415 Вызывает Super::OnPreEndOfFrameSync()
417 Если (!ShouldUseEndTickWait())
419   Вызывает HandleExistingParallelSimulation()
```

<a id="sym-114891"></a>

## UChaosClothComponent::ShouldUseEndTickWait

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 423 · function

```
bool UChaosClothComponent::ShouldUseEndTickWait() const
```

AST · строки 423–428

```
426 Объявляет — static IConsoleVariable* const CVarClothPhysicsUseEndTickWait = IConsoleManager::Get().FindConsoleVariable(TEXT("p.ClothPhysics.UseEndTickWait"));
427 Возвращает !CVarClothPhysicsUseEndTickWait || CVarClothPhysicsUseEndTickWait->GetBool()
```

<a id="sym-114892"></a>

## FChaosClothComponentEndTickFunction::ExecuteTick

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 430 · function

```
void FChaosClothComponentEndTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 430–437

```
432 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FChaosClothComponentEndTickFunction_ExecuteTick)
433 Если (Target)
435   Вызывает Target->HandleExistingParallelSimulation()
```

<a id="sym-114893"></a>

## FChaosClothComponentEndTickFunction::DiagnosticMessage

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 439 · function

```
FString FChaosClothComponentEndTickFunction::DiagnosticMessage()
```

AST · строки 439–446

```
441 Если (Target)
443   Возвращает Target->GetFullName() + TEXT("[ClothEndTick]")
445 Возвращает TEXT("<NULL>[ClothEndTick]")
```

<a id="sym-114894"></a>

## FChaosClothComponentEndTickFunction::DiagnosticContext

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 448 · function

```
FName FChaosClothComponentEndTickFunction::DiagnosticContext(bool bDetailed)
```

Возвращает результат FName с аргументами "ChaosClothComponentEndTick". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает FName("ChaosClothComponentEndTick")
```

<a id="sym-114895"></a>

## UChaosClothComponent::RegisterEndTick

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 453 · function

```
void UChaosClothComponent::RegisterEndTick(bool bRegister)
```

AST · строки 453–471

```
455 Если (bRegister != EndTickFunction.IsTickFunctionRegistered())
457   Если (bRegister)
459     Если (SetupActorComponentTickFunction(&EndTickFunction))
461       Записывает в EndTickFunction.Target значение this
463       Вызывает EndTickFunction.AddPrerequisite(this, PrimaryComponentTick)
466   Иначе
468     Вызывает EndTickFunction.UnRegisterTickFunction()
```

<a id="sym-114896"></a>

## UChaosClothComponent::CalcBounds

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 473 · function

```
FBoxSphereBounds UChaosClothComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 473–569

```
475 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_CalcClothComponentBounds)
477 Объявляет — FBoxSphereBounds NewBounds(ForceInitToZero);
480 Если (bCachedWorldSpaceBoundsUpToDate || bCachedLocalBoundsUpToDate)
482   Записывает в NewBounds значение bCachedLocalBoundsUpToDate ? CachedWorldOrLocalSpaceBounds.TransformBy(LocalToWorld) : CachedWorldOrLocalSpaceBounds.TransformBy(CachedWorldToLocalTransform * LocalToWorld.ToMatrixWithScale())
486   Если (bIncludeComponentLocationIntoBounds)
488     Записывает в NewBounds значение NewBounds + FBoxSphereBounds(GetComponentLocation(), FVector(1.0f), 1.0f)
491 Иначе
493   Объявляет — FVector RootBoneOffset(ForceInitToZero);
496   Если (const USkeletalMeshComponent* const SkeletalMeshComponent = Cast<USkeletalMeshComponent>(LeaderPoseComponent.Get()))
498     Если (SkeletalMeshComponent->GetSkinnedAsset() && SkeletalMeshComponent->bComponentUseFixedSkelBounds)
500       Записывает в RootBoneOffset значение SkeletalMeshComponent->RootBoneTranslation
504   Объявляет — static IConsoleVariable* const CVarCacheLocalSpaceBounds = IConsoleManager::Get().FindConsoleVariable(TEXT("a.CacheLocalSpaceBounds"));
505   Объявляет — const bool bCacheLocalSpaceBounds = CVarCacheLocalSpaceBounds ? (CVarCacheLocalSpaceBounds->GetInt() != 0) : true;
507   Объявляет — const FTransform CachedBoundsTransform = bCacheLocalSpaceBounds ? FTransform::Identity : LocalToWorld;
510   Объявляет — constexpr bool bHasValidBodies = false;
511   Записывает в NewBounds значение CalcMeshBound((FVector3f)RootBoneOffset, bHasValidBodies, CachedBoundsTransform)
513   Если (bIncludeComponentLocationIntoBounds)
515     Объявляет — const FVector ComponentLocation = GetComponentLocation();
516     Объявляет — const FBoxSphereBounds ComponentLocationBounds(ComponentLocation, FVector(1.), 1.);
517     Если (bCacheLocalSpaceBounds)
519       Записывает в NewBounds значение NewBounds.TransformBy(LocalToWorld)
520       Записывает в NewBounds значение NewBounds + ComponentLocationBounds
521       Записывает в NewBounds значение NewBounds.TransformBy(LocalToWorld.ToInverseMatrixWithScale())
523     Иначе
525       Записывает в NewBounds значение NewBounds + ComponentLocationBounds
530   Объявляет — FBoxSphereBounds SimulationBounds(ForceInit);
531   Если (IsSimulationEnabled())
533     Записывает в SimulationBounds значение ClothSimulationProxy->CalculateBounds_AnyThread()
535   Иначе
535     Если (bBindToLeaderComponent)
537       Если (const UChaosClothComponent* const LeaderComponent = LeaderClothComponent.Get())
539         Если (LeaderComponent->IsSimulationEnabled())
541           Объявляет — const UE::Chaos::ClothAsset::FClothSimulationProxy* const LeaderProxy = LeaderComponent->GetClothSimulationProxy();
542           Вызывает check(LeaderProxy)
543           Записывает в SimulationBounds значение LeaderProxy->CalculateBounds_AnyThread()
547   Если (SimulationBounds.SphereRadius > UE_SMALL_NUMBER && FMath::IsFinite(SimulationBounds.Origin.X) && FMath::IsFinite(SimulationBounds.Origin.Y) && FMath::IsFinite(SimulationBounds.Origin.Z) && FMath::IsFinite(SimulationBounds.BoxExtent.X) && FMath::IsFinite(SimulationBounds.BoxExtent.Y) && FMath::IsFinite(SimulationBounds.BoxExtent.Z) && FMath::IsFinite(SimulationBounds.SphereRadius))
551     Записывает в NewBounds значение NewBounds + SimulationBounds.TransformBy(CachedBoundsTransform)
554   Записывает в CachedWorldOrLocalSpaceBounds значение NewBounds
555   Записывает в bCachedLocalBoundsUpToDate значение bCacheLocalSpaceBounds
556   Записывает в bCachedWorldSpaceBoundsUpToDate значение !bCacheLocalSpaceBounds
558   Если (bCacheLocalSpaceBounds)
560     Вызывает CachedWorldToLocalTransform.SetIdentity()
561     Записывает в NewBounds значение NewBounds.TransformBy(LocalToWorld)
563   Иначе
565     Записывает в CachedWorldToLocalTransform значение LocalToWorld.ToInverseMatrixWithScale()
568 Возвращает NewBounds
```

<a id="sym-114897"></a>

## UChaosClothComponent::OnAttachmentChanged

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 571 · function

```
void UChaosClothComponent::OnAttachmentChanged()
```

AST · строки 571–591

```
573 Если (bUseAttachedParentAsPoseComponent)
575   Объявляет — USkinnedMeshComponent* const AttachParentComponent = Cast<USkinnedMeshComponent>(GetAttachParent());
576   Если (UChaosClothComponent* const AttachClothComponent = Cast<UChaosClothComponent>(AttachParentComponent))
578     Записывает в LeaderClothComponent значение AttachClothComponent
581   Вызывает SetLeaderPoseComponent(AttachParentComponent)
584   Если (USkeletalMeshComponent* const SkeletalMeshComponent = Cast<USkeletalMeshComponent>(AttachParentComponent))
586     Вызывает SkeletalMeshComponent->RecalcRequiredBones(SkeletalMeshComponent->GetPredictedLODLevel())
590 Вызывает Super::OnAttachmentChanged()
```

<a id="sym-114898"></a>

## UChaosClothComponent::IsVisible

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 593 · function

```
bool UChaosClothComponent::IsVisible() const
```

AST · строки 593–596

```
595 Возвращает bHasValidRenderDataForVisibility && Super::IsVisible()
```

<a id="sym-114899"></a>

## UChaosClothComponent::RefreshBoneTransforms

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 598 · function

```
void UChaosClothComponent::RefreshBoneTransforms(FActorComponentTickFunction *)
```

AST · строки 598–606

```
600 Вызывает MarkRenderDynamicDataDirty()
602 Записывает в bNeedToFlipSpaceBaseBuffers значение true
603 Записывает в bHasValidBoneTransform значение false
604 Вызывает FlipEditableSpaceBases()
605 Записывает в bHasValidBoneTransform значение true
```

<a id="sym-114900"></a>

## UChaosClothComponent::GetUpdateClothSimulationData_AnyThread

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 608 · function

```
void UChaosClothComponent::GetUpdateClothSimulationData_AnyThread(TMap<int32,FClothSimulData> & OutClothSimulData,FMatrix & OutLocalToWorld,float & OutBlendWeight) const
```

AST · строки 608–633

```
610 Записывает в OutLocalToWorld значение GetComponentToWorld().ToMatrixWithScale()
612 Объявляет — const UChaosClothComponent* const LeaderPoseClothComponent = LeaderClothComponent.Get();
613 Если (LeaderPoseClothComponent && LeaderPoseClothComponent->ClothSimulationProxy && bBindToLeaderComponent)
615   Записывает в OutBlendWeight значение BlendWeight
616   Записывает в OutClothSimulData значение LeaderPoseClothComponent->ClothSimulationProxy->GetCurrentSimulationData_AnyThread()
618 Иначе
618   Если (IsSimulationEnabled() && !bBindToLeaderComponent && ClothSimulationProxy)
620     Записывает в OutBlendWeight значение BlendWeight
621     Записывает в OutClothSimulData значение ClothSimulationProxy->GetCurrentSimulationData_AnyThread()
623   Иначе
625     Вызывает OutClothSimulData.Reset()
629 Если (!OutClothSimulData.Num())
631   Записывает в OutBlendWeight значение 0.0f
```

<a id="sym-114901"></a>

## UChaosClothComponent::SetSkinnedAssetAndUpdate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 635 · function

```
void UChaosClothComponent::SetSkinnedAssetAndUpdate(USkinnedAsset * InSkinnedAsset,bool bReinitPose)
```

AST · строки 635–659

```
637 Если (InSkinnedAsset != GetSkinnedAsset())
642   Вызывает Super::SetSkinnedAssetAndUpdate(InSkinnedAsset, bReinitPose)
644   Если (IsRegistered())
647     Вызывает UpdateComponentSpaceTransforms()
650     Вызывает ResetConfigProperties()
653     Вызывает RecreateClothSimulationProxy()
657   Вызывает UpdateVisibility()
```

<a id="sym-114902"></a>

## UChaosClothComponent::GetAdditionalRequiredBonesForLeader

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 661 · function

```
void UChaosClothComponent::GetAdditionalRequiredBonesForLeader(int32 LeaderLODIndex,TArray<FBoneIndexType> & InOutRequiredBones) const
```

AST · строки 661–714

```
663 Объявляет — TArray<FBoneIndexType> RequiredBones;
666 Если (const FSkeletalMeshRenderData* const SkeletalMeshRenderData = GetSkeletalMeshRenderData())
668   Объявляет — const int32 MinLODIndex = ComputeMinLOD();
669   Объявляет — const int32 MaxLODIndex = FMath::Max(GetNumLODs() - 1, MinLODIndex);
671   Объявляет — const int32 LODIndex = FMath::Clamp(LeaderLODIndex, MinLODIndex, MaxLODIndex);
673   Если (SkeletalMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
675     Вызывает RequiredBones.Reserve(SkeletalMeshRenderData->LODRenderData[LODIndex].RequiredBones.Num())
677     Перебор — for (const FBoneIndexType RequiredBone : SkeletalMeshRenderData->LODRenderData[LODIndex].RequiredBones)
679       Если (GetLeaderBoneMap().IsValidIndex(RequiredBone))
681         Объявляет — const int32 FollowerRequiredLeaderBone = GetLeaderBoneMap()[RequiredBone];
682         Если (FollowerRequiredLeaderBone != INDEX_NONE)
684           Вызывает RequiredBones.Add((FBoneIndexType)FollowerRequiredLeaderBone)
690     Вызывает RequiredBones.Sort()
695 Если (GetAsset())
697   Цикл — for (int32 ModelIndex = 0; ModelIndex < GetAsset()->GetNumClothSimulationModels(); ++ModelIndex)
699     Если (const UPhysicsAsset* const PhysicsAsset = GetAsset()->GetPhysicsAssetForModel(ModelIndex))
701       Если (const USkinnedAsset* const LeaderSkinnedAsset = ensure(LeaderPoseComponent.IsValid()) ? LeaderPoseComponent->GetSkinnedAsset() : nullptr)
703         Вызывает USkinnedMeshComponent::GetPhysicsRequiredBones(LeaderSkinnedAsset, PhysicsAsset, RequiredBones)
709 Если (RequiredBones.Num())
712   Вызывает MergeInBoneIndexArrays(InOutRequiredBones, RequiredBones)
```

<a id="sym-114903"></a>

## UChaosClothComponent::FinalizeBoneTransform

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 716 · function

```
void UChaosClothComponent::FinalizeBoneTransform()
```

AST · строки 716–721

```
718 Вызывает Super::FinalizeBoneTransform()
720 Вызывает OnBoneTransformsFinalizedMC.Broadcast()
```

<a id="sym-114904"></a>

## UChaosClothComponent::RegisterOnBoneTransformsFinalizedDelegate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 723 · function

```
FDelegateHandle UChaosClothComponent::RegisterOnBoneTransformsFinalizedDelegate(const FOnBoneTransformsFinalizedMultiCast::FDelegate & Delegate)
```

Возвращает результат OnBoneTransformsFinalizedMC.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–726

```
725 Возвращает OnBoneTransformsFinalizedMC.Add(Delegate)
```

<a id="sym-114905"></a>

## UChaosClothComponent::UnregisterOnBoneTransformsFinalizedDelegate

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 728 · function

```
void UChaosClothComponent::UnregisterOnBoneTransformsFinalizedDelegate(const FDelegateHandle & DelegateHandle)
```

Передаёт управление OnBoneTransformsFinalizedMC.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 728–731

```
730 Вызывает OnBoneTransformsFinalizedMC.Remove(DelegateHandle)
```

<a id="sym-114906"></a>

## UChaosClothComponent::HasAnySimulationMeshData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 733 · function

```
bool UChaosClothComponent::HasAnySimulationMeshData(int32 LODIndex) const
```

AST · строки 733–751

```
735 Если (const UChaosClothAssetBase* const AssetToSimulate = GetAsset())
737   Объявляет — const int32 NumSimulationModels = AssetToSimulate->GetNumClothSimulationModels();
738   Цикл — for (int32 ModelIndex = 0; ModelIndex < NumSimulationModels; ++ModelIndex)
740     Если (const TSharedPtr<const FChaosClothSimulationModel> ClothSimulationModel = AssetToSimulate->GetClothSimulationModel(ModelIndex))
742       Если (ClothSimulationModel->IsValidLodIndex(LODIndex) && ClothSimulationModel->GetNumVertices(LODIndex) > 0)
745         Возвращает true
750 Возвращает false
```

<a id="sym-114907"></a>

## UChaosClothComponent::CreateClothSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 753 · function

```
TSharedPtr<UE::Chaos::ClothAsset::FClothSimulationProxy> UChaosClothComponent::CreateClothSimulationProxy()
```

AST · строки 753–757

```
755 Объявляет — using namespace UE::Chaos::ClothAsset;
756 Возвращает MakeShared<FClothSimulationProxy>(*this)
```

<a id="sym-114908"></a>

## UChaosClothComponent::CreateClothSimulationProxyImpl

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 759 · function

```
void UChaosClothComponent::CreateClothSimulationProxyImpl()
```

AST · строки 759–771

```
761 Объявляет — static IConsoleVariable* const CVarClothPhysics = IConsoleManager::Get().FindConsoleVariable(TEXT("p.ClothPhysics"));
762 Если (!CVarClothPhysics || CVarClothPhysics->GetBool())
765   Записывает в ClothSimulationProxy значение CreateClothSimulationProxy()
766   Если (ClothSimulationProxy)
768     Вызывает ClothSimulationProxy->PostConstructor()
```

<a id="sym-114909"></a>

## UChaosClothComponent::AddCollisionSource

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 773 · function

```
void UChaosClothComponent::AddCollisionSource(USkinnedMeshComponent * SourceComponent,const UPhysicsAsset * SourcePhysicsAsset,bool bUseSphylsOnly)
```

Передаёт управление CollisionSources->Add с аргументами SourceComponent, SourcePhysicsAsset, bUseSphylsOnly. Сам вызов записан как отдельная инструкция.

AST · строки 773–776

```
775 Вызывает CollisionSources->Add(SourceComponent, SourcePhysicsAsset, bUseSphylsOnly)
```

<a id="sym-114910"></a>

## UChaosClothComponent::RemoveCollisionSources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 778 · function

```
void UChaosClothComponent::RemoveCollisionSources(const USkinnedMeshComponent * SourceComponent)
```

Передаёт управление CollisionSources->Remove с аргументами SourceComponent. Сам вызов записан как отдельная инструкция.

AST · строки 778–781

```
780 Вызывает CollisionSources->Remove(SourceComponent)
```

<a id="sym-114911"></a>

## UChaosClothComponent::RemoveCollisionSource

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 783 · function

```
void UChaosClothComponent::RemoveCollisionSource(const USkinnedMeshComponent * SourceComponent,const UPhysicsAsset * SourcePhysicsAsset)
```

Передаёт управление CollisionSources->Remove с аргументами SourceComponent, SourcePhysicsAsset. Сам вызов записан как отдельная инструкция.

AST · строки 783–786

```
785 Вызывает CollisionSources->Remove(SourceComponent, SourcePhysicsAsset)
```

<a id="sym-114912"></a>

## UChaosClothComponent::ResetCollisionSources

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 788 · function

```
void UChaosClothComponent::ResetCollisionSources()
```

Передаёт управление CollisionSources->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 788–791

```
790 Вызывает CollisionSources->Reset()
```

<a id="sym-114913"></a>

## UChaosClothComponent::SetCollideWithEnvironment

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 793 · function

```
void UChaosClothComponent::SetCollideWithEnvironment(bool bCollide)
```

AST · строки 793–797

```
795 Записывает в bCollideWithEnvironment значение bCollide
796 Вызывает CollisionSources->SetCollideWithEnvironment(bCollideWithEnvironment)
```

<a id="sym-114914"></a>

## UChaosClothComponent::SetSimulateInEditor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 799 · function

```
void UChaosClothComponent::SetSimulateInEditor(const bool bInSimulateInEditor)
```

AST · строки 799–806

```
801 Ветка препроцессора — #if WITH_EDITOR
802   Записывает в bSimulateInEditor значение bInSimulateInEditor
804   Записывает в bTickInEditor значение bInSimulateInEditor
```

<a id="sym-114915"></a>

## UChaosClothComponent::StartNewParallelSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 808 · function

```
void UChaosClothComponent::StartNewParallelSimulation(float DeltaTime)
```

AST · строки 808–815

```
810 Если (ClothSimulationProxy.IsValid())
812   Вызывает CSV_SCOPED_TIMING_STAT(Animation, Cloth)
813   Вызывает ClothSimulationProxy->Tick_GameThread(DeltaTime)
```

<a id="sym-114916"></a>

## UChaosClothComponent::ClearPropertyCollectionsDirtyFlags

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 817 · function

```
void UChaosClothComponent::ClearPropertyCollectionsDirtyFlags(int32 LODIndex) const
```

AST · строки 817–828

```
819 Объявляет — using namespace ::Chaos::Softs;
820 Цикл — for (int32 ModelIndex = 0; ModelIndex < ClothSimulationProperties.Num(); ++ModelIndex)
822   Объявляет — const TArray<TSharedPtr<FCollectionPropertyFacade>>& CollectionPropertyFacades = ClothSimulationProperties[ModelIndex].CollectionPropertyFacades;
823   Если (CollectionPropertyFacades.IsValidIndex(LODIndex) && CollectionPropertyFacades[LODIndex].IsValid())
825     Вызывает CollectionPropertyFacades[LODIndex]->ClearDirtyFlags()
```

<a id="sym-114917"></a>

## UChaosClothComponent::UpdateClothTeleport

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 830 · function

```
void UChaosClothComponent::UpdateClothTeleport()
```

AST · строки 830–838

```
832 Объявляет — const FMatrix CurRootBoneMat = GetBoneMatrix(0);
833 Записывает в ClothTeleportMode значение (bTeleport || bTeleportOnce) ? ((bReset || bResetOnce) ? EClothingTeleportMode::TeleportAndReset : EClothingTeleportMode::Teleport) : EClothingTeleportMode::None
834 Записывает в ClothTeleportMode значение UE::ClothingSimulation::TeleportHelpers::CalculateClothingTeleport(ClothTeleportMode, CurRootBoneMat, PrevRootBoneMatrix, (bReset||bResetOnce), ClothTeleportDistThresholdSquared, ClothTeleportCosineThresholdInRad)
835 Записывает в PrevRootBoneMatrix значение CurRootBoneMat
836 Записывает в bTeleportOnce значение false
837 Записывает в bResetOnce значение false
```

<a id="sym-114918"></a>

## UChaosClothComponent::HandleExistingParallelSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 840 · function

```
void UChaosClothComponent::HandleExistingParallelSimulation()
```

AST · строки 840–855

```
842 Если (bBindToLeaderComponent)
844   Если (UChaosClothComponent* const LeaderComponent = LeaderClothComponent.Get())
846     Вызывает LeaderComponent->HandleExistingParallelSimulation()
850 Если (ClothSimulationProxy.IsValid() && ClothSimulationProxy->IsParallelSimulationTaskValid())
852   Вызывает ClothSimulationProxy->CompleteParallelSimulation_GameThread()
853   Вызывает InvalidateCachedBounds()
```

<a id="sym-114919"></a>

## UChaosClothComponent::ShouldWaitForParallelSimulationInTickComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 857 · function

```
bool UChaosClothComponent::ShouldWaitForParallelSimulationInTickComponent() const
```

AST · строки 857–862

```
859 Объявляет — static IConsoleVariable* const CVarClothPhysicsWaitForParallelClothTask = IConsoleManager::Get().FindConsoleVariable(TEXT("p.ClothPhysics.WaitForParallelClothTask"));
861 Возвращает bWaitForParallelTask || (CVarClothPhysicsWaitForParallelClothTask && CVarClothPhysicsWaitForParallelClothTask->GetBool())
```

<a id="sym-114920"></a>

## UChaosClothComponent::UpdateComponentSpaceTransforms

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 864 · function

```
void UChaosClothComponent::UpdateComponentSpaceTransforms()
```

AST · строки 864–877

```
866 Вызывает check(IsRegistered())
868 Если (!LeaderPoseComponent.IsValid() && GetAsset() && GetAsset()->GetResourceForRendering())
870   Объявляет — FSkeletalMeshLODRenderData& LODData = GetAsset()->GetResourceForRendering()->LODRenderData[GetPredictedLODLevel()];
871   Вызывает GetAsset()->FillComponentSpaceTransforms(GetAsset()->GetRefSkeleton().GetRefBonePose(), LODData.RequiredBones, GetEditableComponentSpaceTransforms())
873   Записывает в bNeedToFlipSpaceBaseBuffers значение true
874   Вызывает FlipEditableSpaceBases()
875   Записывает в bHasValidBoneTransform значение true
```

<a id="sym-114921"></a>

## UChaosClothComponent::UpdateVisibility

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 879 · function

```
void UChaosClothComponent::UpdateVisibility()
```

AST · строки 879–892

```
881 Если (GetAsset() && GetAsset()->GetResourceForRendering())
883   Объявляет — const FSkeletalMeshRenderData* const SkeletalMeshRenderData = GetAsset()->GetResourceForRendering();
884   Объявляет — const int32 FirstValidLODIdx = SkeletalMeshRenderData ? SkeletalMeshRenderData->GetFirstValidLODIdx(0) : INDEX_NONE;
885   Записывает в bHasValidRenderDataForVisibility значение FirstValidLODIdx != INDEX_NONE
887 Иначе
889   Записывает в bHasValidRenderDataForVisibility значение false
891 Вызывает SetVisibility(bHasValidRenderDataForVisibility)
```

<a id="sym-114922"></a>

## UChaosClothComponent::GetClothOutfitInteractor

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 894 · function

```
UChaosClothAssetInteractor * UChaosClothComponent::GetClothOutfitInteractor(int32 ModelIndex,const FName ClothSimulationModelName)
```

AST · строки 894–908

```
896 Вызывает check(IsInGameThread())
897 Если (ClothSimulationModelName != NAME_None && GetAsset() && GetAsset()->GetNumClothSimulationModels() == ClothSimulationProperties.Num())
899   Цикл — for (int32 Index = 0; Index < ClothSimulationProperties.Num(); ++Index)
901     Если (GetAsset()->GetClothSimulationModelName(Index) == ClothSimulationModelName)
903       Возвращает ClothSimulationProperties[Index].ClothOutfitInteractor
907 Возвращает ClothSimulationProperties.IsValidIndex(ModelIndex) ? ClothSimulationProperties[ModelIndex].ClothOutfitInteractor : nullptr
```

<a id="sym-114923"></a>

## UChaosClothComponent::BuildSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 910 · function

```
void UChaosClothComponent::BuildSimulationProxy()
```

Передаёт управление RecreateClothSimulationProxy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 910–913

```
912 Вызывает RecreateClothSimulationProxy()
```

<a id="sym-114924"></a>

## UChaosClothComponent::ResetSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 915 · function

```
void UChaosClothComponent::ResetSimulationProxy()
```

Передаёт управление ClothSimulationProxy.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 915–918

```
917 Вызывает ClothSimulationProxy.Reset()
```

<a id="sym-114925"></a>

## UChaosClothComponent::PreProcessSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 920 · function

```
void UChaosClothComponent::PreProcessSimulation(const float DeltaTime)
```

AST · строки 920–927

```
922 Если (ClothSimulationProxy.IsValid())
924   Объявляет — constexpr bool bForceWaitForInitialization = true;
925   Вызывает ClothSimulationProxy->PreProcess_GameThread(DeltaTime, bForceWaitForInitialization)
```

<a id="sym-114926"></a>

## UChaosClothComponent::WriteToSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 929 · function

```
void UChaosClothComponent::WriteToSimulation(const float DeltaTime,const bool bAsyncTask)
```

AST · строки 929–936

```
931 Объявляет — using namespace ::Chaos::Softs;
932 Если (ClothSimulationProxy.IsValid())
934   Вызывает ClothSimulationProxy->PreSimulate_GameThread(DeltaTime)
```

<a id="sym-114927"></a>

## UChaosClothComponent::ReadFromSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 938 · function

```
void UChaosClothComponent::ReadFromSimulation(const float,const bool)
```

AST · строки 938–945

```
940 Если (ClothSimulationProxy.IsValid())
942   Вызывает ClothSimulationProxy->PostSimulate_GameThread()
943   Вызывает InvalidateCachedBounds()
```

<a id="sym-114928"></a>

## UChaosClothComponent::PostProcessSimulation

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 947 · function

```
void UChaosClothComponent::PostProcessSimulation(const float)
```

AST · строки 947–953

```
949 Если (ClothSimulationProxy.IsValid())
951   Вызывает ClothSimulationProxy->PostProcess_GameThread()
```

<a id="sym-114929"></a>

## UChaosClothComponent::GetReferenceSkeleton

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 955 · function

```
const FReferenceSkeleton * UChaosClothComponent::GetReferenceSkeleton() const
```

AST · строки 955–958

```
957 Возвращает GetAsset() ? &GetAsset()->GetRefSkeleton() : nullptr
```

<a id="sym-114930"></a>

## UChaosClothComponent::GetSimulationGroupId

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 960 · function

```
int32 UChaosClothComponent::GetSimulationGroupId(const UChaosClothAssetBase * InAsset,int32 ModelIndex) const
```

AST · строки 960–967

```
962 Возвращает InAsset == GetAsset() && ModelIndex >= 0 && ModelIndex < InAsset->GetNumClothSimulationModels() && InAsset->GetClothSimulationModel(ModelIndex).IsValid() ? ModelIndex : INDEX_NONE
```

<a id="sym-114931"></a>

## UChaosClothComponent::GetSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 969 · function

```
FDataflowSimulationProxy * UChaosClothComponent::GetSimulationProxy()
```

Возвращает результат ClothSimulationProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–972

```
971 Возвращает ClothSimulationProxy.Get()
```

<a id="sym-114932"></a>

## UChaosClothComponent::GetSimulationProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 974 · function

```
const FDataflowSimulationProxy * UChaosClothComponent::GetSimulationProxy() const
```

Возвращает результат ClothSimulationProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–977

```
976 Возвращает ClothSimulationProxy.Get()
```

<a id="sym-114933"></a>

## UChaosClothComponent::GetTeleportRotationThreshold

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 979 · function

```
float UChaosClothComponent::GetTeleportRotationThreshold() const
```

AST · строки 979–982

```
981 Возвращает TeleportRotationThreshold
```

<a id="sym-114934"></a>

## UChaosClothComponent::SetTeleportRotationThreshold

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 984 · function

```
void UChaosClothComponent::SetTeleportRotationThreshold(float Threshold)
```

AST · строки 984–988

```
986 Записывает в TeleportRotationThreshold значение Threshold
987 Записывает в ClothTeleportCosineThresholdInRad значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportCosineRotationThreshold(TeleportRotationThreshold)
```

<a id="sym-114935"></a>

## UChaosClothComponent::GetTeleportDistanceThreshold

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 990 · function

```
float UChaosClothComponent::GetTeleportDistanceThreshold() const
```

AST · строки 990–993

```
992 Возвращает TeleportDistanceThreshold
```

<a id="sym-114936"></a>

## UChaosClothComponent::SetTeleportDistanceThreshold

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponent.cpp, строка 995 · function

```
void UChaosClothComponent::SetTeleportDistanceThreshold(float Threshold)
```

AST · строки 995–999

```
997 Записывает в TeleportDistanceThreshold значение Threshold
998 Записывает в ClothTeleportDistThresholdSquared значение UE::ClothingSimulation::TeleportHelpers::ComputeTeleportDistanceThresholdSquared(TeleportDistanceThreshold)
```

<a id="sym-114937"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::SupportsComponentClass

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 17 · function

```
::Chaos::FComponentCacheAdapter::SupportType UE::Chaos::ClothAsset::FClothComponentCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

AST · строки 17–30

```
19 Объявляет — const UClass* Desired = GetDesiredClass();
20 Если (InComponentClass == Desired)
22   Возвращает ::Chaos::FComponentCacheAdapter::SupportType::Direct
24 Иначе
24   Если (InComponentClass->IsChildOf(Desired))
26     Возвращает ::Chaos::FComponentCacheAdapter::SupportType::Derived
29 Возвращает ::Chaos::FComponentCacheAdapter::SupportType::None
```

<a id="sym-114938"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetDesiredClass

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 32 · function

```
UClass * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetDesiredClass() const
```

Возвращает результат UChaosClothComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает UChaosClothComponent::StaticClass()
```

<a id="sym-114939"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetPriority

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 37 · function

```
uint8 UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetPriority() const
```

AST · строки 37–40

```
39 Возвращает EngineAdapterPriorityBegin
```

<a id="sym-114940"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::Record_PostSolve

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 42 · function

```
void UE::Chaos::ClothAsset::FClothComponentCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComponent,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,::Chaos::FReal InTime) const
```

AST · строки 42–48

```
44 Если (const ::Chaos::FClothingSimulationSolver* ClothSolver = GetClothSolver(InComponent))
46   Вызывает ::Chaos::FClothingCacheSchema::RecordPostSolve(*ClothSolver, OutFrame, InTime)
```

<a id="sym-114941"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::Playback_PreSolve

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 50 · function

```
void UE::Chaos::ClothAsset::FClothComponentCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,::Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<::Chaos::TPBDRigidParticleHandle<::Chaos::FReal,3> * > & OutUpdatedRigids) const
```

AST · строки 50–57

```
52 Вызывает check(InCache)
53 Если (::Chaos::FClothingSimulationSolver* ClothSolver = GetClothSolver(InComponent))
55   Вызывает ::Chaos::FClothingCacheSchema::PlaybackPreSolve(*InCache, InTime, TickRecord, *ClothSolver)
```

<a id="sym-114942"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetGuid

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 59 · function

```
FGuid UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetGuid() const
```

AST · строки 59–64

```
61 Объявляет — FGuid NewGuid;
62 Вызывает checkSlow(FGuid::Parse(TEXT("C704F4F536A34CD4973ABBB7BFEEE432"), NewGuid))
63 Возвращает NewGuid
```

<a id="sym-114943"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::ValidForPlayback

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 66 · function

```
bool UE::Chaos::ClothAsset::FClothComponentCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

AST · строки 66–70

```
68 Объявляет — const UChaosClothComponent* ClothComp = GetClothComponent(InComponent);
69 Возвращает ClothComp && ::Chaos::FClothingCacheSchema::CacheIsValidForPlayback(InCache)
```

<a id="sym-114944"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::BuildEventsSolver

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 72 · function

```
::Chaos::FPhysicsSolverEvents * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

AST · строки 72–80

```
74 Если (UChaosClothComponent* ClothComp = GetClothComponent(InComponent))
76   Вызывает ClothComp->RecreateClothSimulationProxy()
77   Возвращает ClothComp->ClothSimulationProxy->Solver.Get()
79 Возвращает nullptr
```

<a id="sym-114945"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetComponentSolver

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 82 · function

```
::Chaos::FPhysicsSolver * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 82–85

```
84 Возвращает nullptr
```

<a id="sym-114946"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::SetRestState

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 87 · function

```
void UE::Chaos::ClothAsset::FClothComponentCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,::Chaos::FReal InTime) const
```

AST · строки 87–108

```
89 Если (!InCache || InCache->GetDuration() == 0.0f)
91   Завершает вызов без значения
94 Если (UChaosClothComponent* const ClothComponent = GetClothComponent(InComponent))
96   Если (FClothSimulationProxy* const Proxy = ClothComponent->ClothSimulationProxy.Get())
98     Объявляет — FClothingSimulationCacheData CacheData;
99     Вызывает ::Chaos::FClothingCacheSchema::LoadCacheData(InCache, InTime, CacheData)
101     Записывает в Proxy->CacheData значение MakeUnique<FClothingSimulationCacheData>(MoveTemp(CacheData))
102     Записывает в Proxy->SolverMode значение FClothSimulationProxy::ESolverMode::Default
103     Ветка препроцессора — #if WITH_EDITOR
104       Вызывает ClothComponent->SetTickOnceInEditor()
```

<a id="sym-114947"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::InitializeForRecord

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 110 · function

```
bool UE::Chaos::ClothAsset::FClothComponentCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

AST · строки 110–117

```
112 Если (FClothSimulationProxy* const Proxy = GetProxy(InComponent))
114   Записывает в Proxy->SolverMode значение FClothSimulationProxy::ESolverMode::EnableSolverForSimulateRecord
116 Возвращает true
```

<a id="sym-114948"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::InitializeForPlayback

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 119 · function

```
bool UE::Chaos::ClothAsset::FClothComponentCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache,float InTime)
```

AST · строки 119–128

```
121 Вызывает ::Chaos::EnsureIsInGameThreadContext()
123 Если (FClothSimulationProxy* const Proxy = GetProxy(InComponent))
125   Записывает в Proxy->SolverMode значение FClothSimulationProxy::ESolverMode::DisableSolverForPlayback
127 Возвращает true
```

<a id="sym-114949"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::WaitForSolverTasks

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 130 · function

```
void UE::Chaos::ClothAsset::FClothComponentCacheAdapter::WaitForSolverTasks(UPrimitiveComponent * InComponent) const
```

AST · строки 130–138

```
132 Вызывает ::Chaos::EnsureIsInGameThreadContext()
134 Если (UChaosClothComponent* const ClothComponent = GetClothComponent(InComponent))
136   Вызывает ClothComponent->WaitForExistingParallelClothSimulation_GameThread()
```

<a id="sym-114950"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetClothComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 140 · function

```
UChaosClothComponent * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetClothComponent(UPrimitiveComponent * InComponent) const
```

AST · строки 140–164

```
142 Если (InComponent)
144   Если (UChaosClothComponent* ClothComp = Cast<UChaosClothComponent>(InComponent))
146     Возвращает ClothComp
148   Иначе
148     Если (USkeletalMeshComponent* SkelComp = Cast<USkeletalMeshComponent>(InComponent))
150       Объявляет — TArray<USceneComponent*> Children;
151       Вызывает SkelComp->GetChildrenComponents(true, Children)
152       Объявляет — TArray<USceneComponent*> ClothComps = Children.FilterByPredicate([](USceneComponent* Child) { return Child->IsA<UChaosClothComponent>(); });
153       Если (ClothComps.Num() > 1)
155         Вызывает ensureMsgf(false, TEXT("Found more than one cloth component attached to a skeletal mesh component. This is not yet supported."))
157       Иначе
157         Если (ClothComps.Num() == 1)
159           Возвращает Cast<UChaosClothComponent>(ClothComps[0])
163 Возвращает nullptr
```

<a id="sym-114951"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetClothComponent::__anonb19b5e2e0102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 152 · function

```
UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetClothComponent::__anonb19b5e2e0102(USceneComponent* Child)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — []
152 Возвращает Child->IsA<UChaosClothComponent>()
```

<a id="sym-114952"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 166 · function

```
FClothSimulationProxy * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetProxy(UPrimitiveComponent * InComponent) const
```

AST · строки 166–173

```
168 Если (UChaosClothComponent* const ClothComponent = GetClothComponent(InComponent))
170   Возвращает ClothComponent->ClothSimulationProxy.Get()
172 Возвращает nullptr
```

<a id="sym-114953"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetClothSolver

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.cpp, строка 175 · function

```
::Chaos::FClothingSimulationSolver * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetClothSolver(UPrimitiveComponent * InComponent) const
```

AST · строки 175–182

```
177 Если (FClothSimulationProxy* const Proxy = GetProxy(InComponent))
179   Возвращает Proxy->Solver.Get()
181 Возвращает nullptr
```

<a id="sym-114954"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::~FClothComponentCacheAdapter

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 24 · prototype

```
UE::Chaos::ClothAsset::FClothComponentCacheAdapter::~FClothComponentCacheAdapter()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114955"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::SupportsComponentClass

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 27 · prototype

```
SupportType UE::Chaos::ClothAsset::FClothComponentCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114937)

Комментарий исходника

```
~Begin FComponentCacheAdapter interface
```

<a id="sym-114956"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetDesiredClass

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 28 · prototype

```
UClass * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetDesiredClass() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114938)

<a id="sym-114957"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetPriority

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 29 · prototype

```
uint8 UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetPriority() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114939)

<a id="sym-114958"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetGuid

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 30 · prototype

```
FGuid UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetGuid() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114942)

<a id="sym-114959"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::ValidForPlayback

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 31 · prototype

```
bool UE::Chaos::ClothAsset::FClothComponentCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114943)

<a id="sym-114960"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetComponentSolver

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 32 · prototype

```
::Chaos::FPhysicsSolver * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114945)

<a id="sym-114961"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::BuildEventsSolver

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 33 · prototype

```
::Chaos::FPhysicsSolverEvents * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114944)

<a id="sym-114962"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::SetRestState

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 34 · prototype

```
void UE::Chaos::ClothAsset::FClothComponentCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,::Chaos::FReal InTime) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114946)

<a id="sym-114963"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::InitializeForRecord

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 35 · prototype

```
bool UE::Chaos::ClothAsset::FClothComponentCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

[Разбор связанной реализации](symbols-0115.md#sym-114947)

<a id="sym-114964"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::InitializeForPlayback

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 36 · prototype

```
bool UE::Chaos::ClothAsset::FClothComponentCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache,float InTime)
```

[Разбор связанной реализации](symbols-0115.md#sym-114948)

<a id="sym-114965"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::Record_PostSolve

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 37 · prototype

```
void UE::Chaos::ClothAsset::FClothComponentCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComp,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,::Chaos::FReal InTime) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114940)

<a id="sym-114966"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::Playback_PreSolve

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 38 · prototype

```
void UE::Chaos::ClothAsset::FClothComponentCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,::Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<::Chaos::TPBDRigidParticleHandle<::Chaos::FReal,3> * > & OutUpdatedRigids) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114941)

<a id="sym-114967"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::WaitForSolverTasks

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 43 · prototype

```
void UE::Chaos::ClothAsset::FClothComponentCacheAdapter::WaitForSolverTasks(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114949)

<a id="sym-114968"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetClothComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 49 · prototype

```
UChaosClothComponent * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetClothComponent(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114950)

Комментарий исходника

```
Return the cloth component.
```

<a id="sym-114969"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetProxy

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 51 · prototype

```
FClothSimulationProxy * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetProxy(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114952)

<a id="sym-114970"></a>

## UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetClothSolver

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentCacheAdapter.h, строка 52 · prototype

```
::Chaos::FClothingSimulationSolver * UE::Chaos::ClothAsset::FClothComponentCacheAdapter::GetClothSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0115.md#sym-114953)

<a id="sym-114971"></a>

## FChaosClothComponentInstanceData::FChaosClothComponentInstanceData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentInstanceData.cpp, строка 9 · function

```
FChaosClothComponentInstanceData::FChaosClothComponentInstanceData(const UChaosClothComponent * SourceComponent)
```

AST · строки 9–29

```
10 Инициализирует — : FSceneComponentInstanceData(SourceComponent) , Asset(nullptr) , bSimulateInEditor(0) , bHasOverrides(0)
15 Ветка препроцессора — #if WITH_EDITOR
17   Объявляет — const bool bIsBlueprintCreatedComponent = SourceComponent->CreationMethod == EComponentCreationMethod::SimpleConstructionScript || SourceComponent->CreationMethod == EComponentCreationMethod::UserConstructionScript;
20   Если (bIsBlueprintCreatedComponent)
22     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Asset = SourceComponent->Asset;
24     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bSimulateInEditor = SourceComponent->GetSimulateInEditor();
26     Записывает в bHasOverrides значение 1
```

<a id="sym-114972"></a>

## FChaosClothComponentInstanceData::ContainsData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentInstanceData.cpp, строка 31 · function

```
bool FChaosClothComponentInstanceData::ContainsData() const
```

AST · строки 31–34

```
33 Возвращает Super::ContainsData() || bHasOverrides
```

<a id="sym-114973"></a>

## FChaosClothComponentInstanceData::ApplyToComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentInstanceData.cpp, строка 36 · function

```
void FChaosClothComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 36–50

```
38 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
40 Ветка препроцессора — #if WITH_EDITOR
41   Если (bHasOverrides)
43     Если (UChaosClothComponent* const ClothComponent = Cast<UChaosClothComponent>(Component))
45       Вызывает ClothComponent->SetAsset(Asset)
46       Вызывает ClothComponent->SetSimulateInEditor((bool)bSimulateInEditor)
```

<a id="sym-114974"></a>

## FChaosClothComponentInstanceData::FChaosClothComponentInstanceData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentInstanceData.h, строка 20 · prototype

```
FChaosClothComponentInstanceData::FChaosClothComponentInstanceData()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-114975"></a>

## FChaosClothComponentInstanceData::FChaosClothComponentInstanceData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentInstanceData.h, строка 21 · prototype

```
FChaosClothComponentInstanceData::FChaosClothComponentInstanceData(const UChaosClothComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-0115.md#sym-114971)

<a id="sym-114976"></a>

## FChaosClothComponentInstanceData::ContainsData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentInstanceData.h, строка 23 · prototype

```
bool FChaosClothComponentInstanceData::ContainsData() const
```

[Разбор связанной реализации](symbols-0115.md#sym-114972)

<a id="sym-114977"></a>

## FChaosClothComponentInstanceData::ApplyToComponent

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothComponentInstanceData.h, строка 24 · prototype

```
void FChaosClothComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-0115.md#sym-114973)

<a id="sym-114978"></a>

## UE::Chaos::ClothAsset::Private::AppendTetherData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 38 · function

```
void UE::Chaos::ClothAsset::Private::AppendTetherData(FCollectionClothFacade & ClothFacade,const FClothTetherData & TetherData)
```

AST · строки 38–57

```
41 Объявляет — TArrayView<TArray<int32>> TetherKinematicIndex = ClothFacade.GetTetherKinematicIndex();
42 Объявляет — TArrayView<TArray<float>> TetherReferenceLength = ClothFacade.GetTetherReferenceLength();
43 Перебор — for (const TArray<TTuple<int32, int32, float>>& TetherBatch : TetherData.Tethers)
45   Перебор — for (const TTuple<int32, int32, float>& Tether : TetherBatch)
48     Объявляет — const int32 DynamicIndex = Tether.Get<1>();
49     Объявляет — TArray<int32>& KinematicIndex = TetherKinematicIndex[DynamicIndex];
50     Объявляет — TArray<float>& ReferenceLength = TetherReferenceLength[DynamicIndex];
51     Вызывает check(KinematicIndex.Num() == ReferenceLength.Num())
52     Вызывает checkSlow(KinematicIndex.Find(Tether.Get<0>()) == INDEX_NONE)
53     Вызывает KinematicIndex.Add(Tether.Get<0>())
54     Вызывает ReferenceLength.Add(Tether.Get<2>())
```

<a id="sym-114979"></a>

## UE::Chaos::ClothAsset::Private::RemapBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 59 · function

```
void UE::Chaos::ClothAsset::Private::RemapBoneIndices(TArrayView<TArray<int32>> BoneIndices,const TArray<int32> & Remap)
```

AST · строки 59–71

```
61 Перебор — for (TArray<int32>& Array : BoneIndices)
63   Перебор — for (int32& Index : Array)
65     Если (Index != INDEX_NONE && ensure(Remap.IsValidIndex(Index)))
67       Записывает в Index значение Remap[Index]
```

<a id="sym-114980"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethers

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 74 · function

```
void UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethers(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName & WeightMapName,const bool bGenerateGeodesicTethers,const FVector2f & MaxDistanceValue)
```

AST · строки 74–112

```
76 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
77 Вызывает FClothGeometryTools::DeleteTethers(ClothCollection)
78 Если (ClothFacade.HasWeightMap(WeightMapName))
80   Объявляет — FClothTetherData TetherData;
81   Объявляет — TArray<uint32> SimIndices;
82   Вызывает SimIndices.Reserve(ClothFacade.GetNumSimFaces() * 3)
83   Перебор — for (const FIntVector3& Face : ClothFacade.GetSimIndices3D())
86     Если (Face[0] != INDEX_NONE && Face[1] != INDEX_NONE && Face[2] != INDEX_NONE && Face[0] != Face[1] && Face[0] != Face[2] && Face[1] != Face[2])
94       Вызывает SimIndices.Add(Face[0])
95       Вызывает SimIndices.Add(Face[1])
96       Вызывает SimIndices.Add(Face[2])
100   Если (MaxDistanceValue.Equals(FVector2f(0.f, 1.f)))
102     Вызывает TetherData.GenerateTethers(ClothFacade.GetSimPosition3D(), TConstArrayView<uint32>(SimIndices), ClothFacade.GetWeightMap(WeightMapName), bGenerateGeodesicTethers)
104   Иначе
106     Объявляет — const TSet<int32> KinematicVertices = FClothGeometryTools::GenerateKinematicVertices3D(ClothCollection, WeightMapName, MaxDistanceValue, NAME_None);
107     Вызывает TetherData.GenerateTethers(ClothFacade.GetSimPosition3D(), TConstArrayView<uint32>(SimIndices), KinematicVertices, bGenerateGeodesicTethers)
110   Вызывает Private::AppendTetherData(ClothFacade, TetherData)
```

<a id="sym-114981"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethersFromSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 114 · function

```
void UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethersFromSelectionSet(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName & FixedEndSet,const bool bGeodesicTethers)
```

AST · строки 114–145

```
116 Вызывает FClothGeometryTools::DeleteTethers(ClothCollection)
117 Объявляет — FCollectionClothSelectionConstFacade SelectionFacade(ClothCollection);
119 Если (SelectionFacade.HasSelection(FixedEndSet) && SelectionFacade.GetSelectionGroup(FixedEndSet) == UE::Chaos::ClothAsset::ClothCollectionGroup::SimVertices3D)
121   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
122   Объявляет — FClothTetherData TetherData;
123   Объявляет — TArray<uint32> SimIndices;
124   Вызывает SimIndices.Reserve(ClothFacade.GetNumSimFaces() * 3)
125   Перебор — for (const FIntVector3& Face : ClothFacade.GetSimIndices3D())
128     Если (Face[0] != INDEX_NONE && Face[1] != INDEX_NONE && Face[2] != INDEX_NONE && Face[0] != Face[1] && Face[0] != Face[2] && Face[1] != Face[2])
136       Вызывает SimIndices.Add(Face[0])
137       Вызывает SimIndices.Add(Face[1])
138       Вызывает SimIndices.Add(Face[2])
142   Вызывает TetherData.GenerateTethers(ClothFacade.GetSimPosition3D(), TConstArrayView<uint32>(SimIndices), SelectionFacade.GetSelectionSet(FixedEndSet), bGeodesicTethers)
143   Вызывает Private::AppendTetherData(ClothFacade, TetherData)
```

<a id="sym-114982"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethersFromCustomSelectionSets

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 147 · function

```
void UE::Chaos::ClothAsset::FClothEngineTools::GenerateTethersFromCustomSelectionSets(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName & InFixedEndSet,const TArray<TPair<FName,FName>> & CustomTetherEndSets,const bool bGeodesicTethers)
```

AST · строки 147–189

```
149 Вызывает FClothGeometryTools::DeleteTethers(ClothCollection)
150 Объявляет — FCollectionClothSelectionConstFacade SelectionFacade(ClothCollection);
151 Если (SelectionFacade.HasSelection(InFixedEndSet) && SelectionFacade.GetSelectionGroup(InFixedEndSet) == UE::Chaos::ClothAsset::ClothCollectionGroup::SimVertices3D)
154   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
155   Объявляет — TArray<uint32> SimIndices;
156   Вызывает SimIndices.Reserve(ClothFacade.GetNumSimFaces() * 3)
157   Перебор — for (const FIntVector3& Face : ClothFacade.GetSimIndices3D())
160     Если (Face[0] != INDEX_NONE && Face[1] != INDEX_NONE && Face[2] != INDEX_NONE && Face[0] != Face[1] && Face[0] != Face[2] && Face[1] != Face[2])
168       Вызывает SimIndices.Add(Face[0])
169       Вызывает SimIndices.Add(Face[1])
170       Вызывает SimIndices.Add(Face[2])
174   Объявляет — const TSet<int32>& FixedEndSet = SelectionFacade.GetSelectionSet(InFixedEndSet);
176   Перебор — for (const TPair<FName, FName>& TetherEnds : CustomTetherEndSets)
178     Объявляет — const FName& CustomDynamicEndSet = TetherEnds.Get<0>();
179     Объявляет — const FName& CustomFixedEndSet = TetherEnds.Get<1>();
180     Если (SelectionFacade.HasSelection(CustomFixedEndSet) && SelectionFacade.GetSelectionGroup(CustomFixedEndSet) == UE::Chaos::ClothAsset::ClothCollectionGroup::SimVertices3D && SelectionFacade.HasSelection(CustomDynamicEndSet) && SelectionFacade.GetSelectionGroup(CustomDynamicEndSet) == UE::Chaos::ClothAsset::ClothCollectionGroup::SimVertices3D)
183       Объявляет — FClothTetherData TetherData;
184       Вызывает TetherData.GenerateTethers(ClothFacade.GetSimPosition3D(), TConstArrayView<uint32>(SimIndices), FixedEndSet, SelectionFacade.GetSelectionSet(CustomFixedEndSet), SelectionFacade.GetSelectionSet(CustomDynamicEndSet), bGeodesicTethers)
185       Вызывает Private::AppendTetherData(ClothFacade, TetherData)
```

<a id="sym-114983"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GetMaxDistanceWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 191 · function

```
FPointWeightMap UE::Chaos::ClothAsset::FClothEngineTools::GetMaxDistanceWeightMap(const TSharedRef<const FManagedArrayCollection> & ClothCollection,const int32 NumLodSimVertices)
```

AST · строки 191–196

```
193 Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
194 Объявляет — ::Chaos::Softs::FCollectionPropertyConstFacade PropertyFacade(ClothCollection);
195 Возвращает GetMaxDistanceWeightMap(ClothFacade, PropertyFacade, NumLodSimVertices)
```

<a id="sym-114984"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GetMaxDistanceWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 198 · function

```
FPointWeightMap UE::Chaos::ClothAsset::FClothEngineTools::GetMaxDistanceWeightMap(const FCollectionClothConstFacade & ClothFacade,const::Chaos::Softs::FCollectionPropertyConstFacade & PropertyFacade,const int32 NumLodSimVertices)
```

AST · строки 198–212

```
200 Объявляет — int32 MaxDistancePropertyKeyIndex;
201 Объявляет — static const FName MaxDistanceName(TEXT("MaxDistance"), EFindName::FNAME_Find);
202 Вызывает check(MaxDistanceName != NAME_None)
203 Объявляет — const FString MaxDistanceString = PropertyFacade.GetStringValue(MaxDistanceName, MaxDistanceName.ToString(), &MaxDistancePropertyKeyIndex);
204 Объявляет — const bool bHasMaxDistanceProperty = (MaxDistancePropertyKeyIndex != INDEX_NONE);
205 Объявляет — const float MaxDistanceOffset = bHasMaxDistanceProperty ? PropertyFacade.GetLowValue<float>(MaxDistancePropertyKeyIndex) : TNumericLimits<float>::Max();
206 Объявляет — const float MaxDistanceScale = bHasMaxDistanceProperty ? PropertyFacade.GetHighValue<float>(MaxDistancePropertyKeyIndex) - MaxDistanceOffset : 0.f;
207 Объявляет — const TConstArrayView<float> MaxDistanceWeightMap = ClothFacade.GetWeightMap(FName(MaxDistanceString));
209 Возвращает (MaxDistanceWeightMap.Num() == NumLodSimVertices) ? FPointWeightMap(MaxDistanceWeightMap, MaxDistanceOffset, MaxDistanceScale) : FPointWeightMap(NumLodSimVertices, MaxDistanceOffset)
```

<a id="sym-114985"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CalculateReferenceBoneIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 214 · function

```
int32 UE::Chaos::ClothAsset::FClothEngineTools::CalculateReferenceBoneIndex(const TArray<int32> & UsedBones,const FReferenceSkeleton & ReferenceSkeleton)
```

AST · строки 214–285

```
217 Объявляет — int32 ReferenceBoneIndex = 0;
220 Объявляет — TArray<TArray<int32>> PathsToRoot;
222 Объявляет — const int32 NumUsedBones = UsedBones.Num();
223 Вызывает PathsToRoot.Reserve(NumUsedBones)
226 Цикл — for (int32 UsedBoneIndex = 0; UsedBoneIndex < NumUsedBones; ++UsedBoneIndex)
228   Вызывает PathsToRoot.AddDefaulted()
229   Объявляет — TArray<int32>& Path = PathsToRoot.Last();
231   Объявляет — int32 CurrentBone = UsedBones[UsedBoneIndex];
232   Вызывает Path.Add(CurrentBone)
234   Цикл с условием — while (CurrentBone != 0 && CurrentBone != INDEX_NONE)
236     Записывает в CurrentBone значение ReferenceSkeleton.GetParentIndex(CurrentBone)
237     Вызывает Path.Add(CurrentBone)
242 Перебор — for (TArray<int32>& Path : PathsToRoot)
244   Вызывает Algo::Reverse(Path)
248 Объявляет — const int32 NumPaths = PathsToRoot.Num();
249 Если (NumPaths > 0)
251   Объявляет — TArray<int32>& FirstPath = PathsToRoot[0];
253   Объявляет — const int32 FirstPathSize = FirstPath.Num();
254   Цикл — for (int32 PathEntryIndex = 0; PathEntryIndex < FirstPathSize; ++PathEntryIndex)
256     Объявляет — const int32 CurrentQueryIndex = FirstPath[PathEntryIndex];
257     Объявляет — bool bValidRoot = true;
259     Цикл — for (int32 PathIndex = 1; PathIndex < NumPaths; ++PathIndex)
261       Если (!PathsToRoot[PathIndex].Contains(CurrentQueryIndex))
263         Записывает в bValidRoot значение false
264         Выходит из ближайшего цикла или switch — break;
268     Если (bValidRoot)
270       Записывает в ReferenceBoneIndex значение CurrentQueryIndex
272     Иначе
275       Выходит из ближайшего цикла или switch — break;
279 Иначе
282   Записывает в ReferenceBoneIndex значение 0
284 Возвращает ReferenceBoneIndex
```

<a id="sym-114986"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CalculateReferenceBoneIndex

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 288 · function

```
int32 UE::Chaos::ClothAsset::FClothEngineTools::CalculateReferenceBoneIndex(const TSharedRef<const FManagedArrayCollection> & ClothCollection,const FReferenceSkeleton & ReferenceSkeleton)
```

AST · строки 288–309

```
290 Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
291 Объявляет — TConstArrayView<TArray<int32>> SimBoneIndices = ClothFacade.GetSimBoneIndices();
292 Объявляет — TConstArrayView<TArray<float>> SimBoneWeights = ClothFacade.GetSimBoneWeights();
294 Объявляет — TSet<int32> UsedBones;
295 Вызывает UsedBones.Reserve(ReferenceSkeleton.GetRawBoneNum())
296 Цикл — for (int32 VertexIndex = 0; VertexIndex < SimBoneIndices.Num(); ++VertexIndex)
298   Вызывает check(SimBoneIndices[VertexIndex].Num() == SimBoneWeights[VertexIndex].Num())
299   Цикл — for (int32 BoneIndex = 0; BoneIndex < SimBoneIndices[VertexIndex].Num(); ++BoneIndex)
301     Если (SimBoneWeights[VertexIndex][BoneIndex] > UE_SMALL_NUMBER)
303       Вызывает UsedBones.Add(SimBoneIndices[VertexIndex][BoneIndex])
308 Возвращает CalculateReferenceBoneIndex(UsedBones.Array(), ReferenceSkeleton)
```

<a id="sym-114987"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 311 · function

```
bool UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible(const FCollectionClothConstFacade & Cloth1,const FCollectionClothConstFacade & Cloth2,FSoftObjectPath & OutMergedSkeletalMeshPath,TArray<int32> & OutBoneIndicesRemapCloth1,TArray<int32> & OutBoneIndicesRemapCloth2,FText * OutIncompatibleErrorDetails)
```

AST · строки 311–447

```
319 Объявляет — const FSoftObjectPath& SkeletalMeshPathName1 = Cloth1.GetSkeletalMeshSoftObjectPathName();
320 Объявляет — const FSoftObjectPath& SkeletalMeshPathName2 = Cloth2.GetSkeletalMeshSoftObjectPathName();
321 Если (SkeletalMeshPathName1.IsNull() || SkeletalMeshPathName2.IsNull() || SkeletalMeshPathName1 == SkeletalMeshPathName2)
323   Записывает в OutMergedSkeletalMeshPath значение SkeletalMeshPathName1.IsNull() ? SkeletalMeshPathName2 : SkeletalMeshPathName1
324   Вызывает OutBoneIndicesRemapCloth1.Reset()
325   Вызывает OutBoneIndicesRemapCloth2.Reset()
326   Возвращает true
329 Объявляет — const USkeletalMesh* const SkeletalMesh1 = Cast<USkeletalMesh>(SkeletalMeshPathName1.TryLoad());
330 Объявляет — const USkeletalMesh* const SkeletalMesh2 = Cast<USkeletalMesh>(SkeletalMeshPathName2.TryLoad());
331 Если (!SkeletalMesh1 || !SkeletalMesh2)
333   Если (OutIncompatibleErrorDetails)
335     Записывает в *OutIncompatibleErrorDetails значение FText::Format( LOCTEXT( "IncompatibleSkeletalMeshesLoadFailureDetails", "Cloth collections failed to merge due to failing to load SkeletalMesh \"{0}\" to check compatibility."), !SkeletalMesh1 ? FText::FromString(SkeletalMeshPathName1.ToString()) : FText::FromString(SkeletalMeshPathName2.ToString()))
341   Возвращает false
344 Объявляет — const FReferenceSkeleton& RefSkeleton1 = SkeletalMesh1->GetRefSkeleton();
345 Объявляет — const FReferenceSkeleton& RefSkeleton2 = SkeletalMesh2->GetRefSkeleton();
347 Объявляет — const FReferenceSkeleton& MergedRefSkeleton = RefSkeleton1.GetNum() >= RefSkeleton2.GetNum() ? RefSkeleton1 : RefSkeleton2;
348 Объявляет — const FReferenceSkeleton& RemapRefSkeleton = RefSkeleton1.GetNum() >= RefSkeleton2.GetNum() ? RefSkeleton2 : RefSkeleton1;
349 Объявляет — const FSoftObjectPath& MergedSkeletalMeshPath = RefSkeleton1.GetNum() >= RefSkeleton2.GetNum() ? SkeletalMeshPathName1 : SkeletalMeshPathName2;
351 Объявляет — const TArray<FMeshBoneInfo>& RemapBoneInfo = RemapRefSkeleton.GetRefBoneInfo();
352 Объявляет — const TArray<FTransform>& MergedBonePose = MergedRefSkeleton.GetRefBonePose();
353 Объявляет — const TArray<FTransform>& RemapBonePose = RemapRefSkeleton.GetRefBonePose();
354 Объявляет — TArray<int32> RemapIndices;
355 Вызывает RemapIndices.SetNumUninitialized(RemapRefSkeleton.GetNum())
356 Объявляет — bool bAnyRemap = false;
357 Цикл — for (int32 BoneIndex = 0; BoneIndex < RemapRefSkeleton.GetNum(); ++BoneIndex)
359   Объявляет — const int32 MergedBoneIndex = MergedRefSkeleton.FindBoneIndex(RemapBoneInfo[BoneIndex].Name);
360   Если (MergedBoneIndex == INDEX_NONE)
362     Если (OutIncompatibleErrorDetails)
364       Записывает в *OutIncompatibleErrorDetails значение FText::Format( LOCTEXT( "IncompatibleSkeletalMeshesRefBoneInfoDetails", "Cloth collections failed to merge due to incompatible Skeletal Meshes, \"{0}\" and \"{1}\". Could not find bone \"{2}\" in \"{3}\"."), FText::FromString(SkeletalMeshPathName1.ToString()), FText::FromString(SkeletalMeshPathName2.ToString()), FText::FromName(RemapBoneInfo[BoneIndex].Name), FText::FromString(MergedSkeletalMeshPath.ToString()))
374     Возвращает false
376   Если (!RemapBonePose[BoneIndex].Equals(MergedBonePose[MergedBoneIndex]))
378     Если (OutIncompatibleErrorDetails)
380       Записывает в *OutIncompatibleErrorDetails значение FText::Format( LOCTEXT( "IncompatibleSkeletalMeshesRefBonePoseDetails", "Cloth collections failed to merge due to incompatible Skeletal Meshes, \"{0}\" and \"{1}\". RefBonePoses are mismatched for bone \"{2}\"."), FText::FromString(SkeletalMeshPathName1.ToString()), FText::FromString(SkeletalMeshPathName2.ToString()), FText::FromName(RemapBoneInfo[BoneIndex].Name))
389     Возвращает false
391   Записывает в RemapIndices[BoneIndex] значение MergedBoneIndex
392   Если (BoneIndex != MergedBoneIndex)
394     Записывает в bAnyRemap значение true
398 Записывает в OutMergedSkeletalMeshPath значение MergedSkeletalMeshPath
400 Если (bAnyRemap)
402   Если (&RemapRefSkeleton == &RefSkeleton1)
404     Записывает в OutBoneIndicesRemapCloth1 значение MoveTemp(RemapIndices)
405     Вызывает OutBoneIndicesRemapCloth2.Reset()
407   Иначе
409     Вызывает check(&RemapRefSkeleton == &RefSkeleton2)
410     Вызывает OutBoneIndicesRemapCloth1.Reset()
411     Записывает в OutBoneIndicesRemapCloth2 значение MoveTemp(RemapIndices)
414 Иначе
416   Вызывает OutBoneIndicesRemapCloth1.Reset()
417   Вызывает OutBoneIndicesRemapCloth2.Reset()
420 Если (OutIncompatibleErrorDetails)
422   Записывает в *OutIncompatibleErrorDetails значение FText()
425 Если (UE_LOG_ACTIVE(LogChaosClothAsset, VeryVerbose))
427   Вызывает UE_LOGF(LogChaosClothAsset, VeryVerbose, "--------- Calculate Remapped Bone Indices ---------")
428   Объявляет — const TArray<FMeshBoneInfo>& MeshBoneInfos1 = RefSkeleton1.GetRefBoneInfo();
429   Объявляет — const FString BoneNames1 = FString::JoinBy(MeshBoneInfos1, TEXT(", "), [](const FMeshBoneInfo& MeshBoneInfo) { return MeshBoneInfo.Name.ToString(); });
430   Вызывает UE_LOGF(LogChaosClothAsset, VeryVerbose, "Skeleton 1: %ls\n  %ls", *SkeletalMeshPathName1.GetAssetPathString(), *BoneNames1)
432   Объявляет — const TArray<FMeshBoneInfo>& MeshBoneInfos2 = RefSkeleton2.GetRefBoneInfo();
433   Объявляет — const FString BoneNames2 = FString::JoinBy(MeshBoneInfos2, TEXT(", "), [](const FMeshBoneInfo& MeshBoneInfo) { return MeshBoneInfo.Name.ToString(); });
434   Вызывает UE_LOGF(LogChaosClothAsset, VeryVerbose, "Skeleton 2: %ls\n  %ls", *SkeletalMeshPathName2.GetAssetPathString(), *BoneNames2)
436   Вызывает UE_LOGF(LogChaosClothAsset, VeryVerbose, "Out Skeleton: %ls", *OutMergedSkeletalMeshPath.GetAssetPathString())
438   Объявляет — const FString RemapIndices1 = FString::JoinBy(OutBoneIndicesRemapCloth1, TEXT(", "), [](const int32 Index) { return FString::FromInt(Index); });
439   Вызывает UE_LOGF(LogChaosClothAsset, VeryVerbose, "Remap Indices 1:\n  %ls", *RemapIndices1)
441   Объявляет — const FString RemapIndices2 = FString::JoinBy(OutBoneIndicesRemapCloth2, TEXT(", "), [](const int32 Index) { return FString::FromInt(Index); });
442   Вызывает UE_LOGF(LogChaosClothAsset, VeryVerbose, "Remap Indices 2:\n  %ls", *RemapIndices2)
443   Вызывает UE_LOGF(LogChaosClothAsset, VeryVerbose, "---------------------------------------------------")
446 Возвращает true
```

<a id="sym-114988"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible::__anon8ce5024d0102

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 429 · function

```
UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible::__anon8ce5024d0102(const FMeshBoneInfo& MeshBoneInfo)
```

Лямбда AST · строки 429–429

```
429 Захват лямбды — []
429 Возвращает MeshBoneInfo.Name.ToString()
```

<a id="sym-114989"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible::__anon8ce5024d0202

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 433 · function

```
UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible::__anon8ce5024d0202(const FMeshBoneInfo& MeshBoneInfo)
```

Лямбда AST · строки 433–433

```
433 Захват лямбды — []
433 Возвращает MeshBoneInfo.Name.ToString()
```

<a id="sym-114990"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible::__anon8ce5024d0302

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 438 · function

```
UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible::__anon8ce5024d0302(const int32 Index)
```

Лямбда AST · строки 438–438

```
438 Захват лямбды — []
438 Возвращает FString::FromInt(Index)
```

<a id="sym-114991"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible::__anon8ce5024d0402

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 441 · function

```
UE::Chaos::ClothAsset::FClothEngineTools::CalculateRemappedBoneIndicesIfCompatible::__anon8ce5024d0402(const int32 Index)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — []
441 Возвращает FString::FromInt(Index)
```

<a id="sym-114992"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::RemapBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 449 · function

```
void UE::Chaos::ClothAsset::FClothEngineTools::RemapBoneIndices(FCollectionClothFacade & Cloth,const TArray<int32> & BoneIndicesRemap,const int32 SimVertex3DOffset,const int32 RenderVertexOffset)
```

AST · строки 449–458

```
451 Вызывает Private::RemapBoneIndices(Cloth.GetSimBoneIndices().RightChop(SimVertex3DOffset), BoneIndicesRemap)
452 Вызывает Private::RemapBoneIndices(Cloth.GetRenderBoneIndices().RightChop(RenderVertexOffset), BoneIndicesRemap)
453 Цикл — for (int32 AccessoryMeshIndex = 0; AccessoryMeshIndex < Cloth.GetNumSimAccessoryMeshes(); ++AccessoryMeshIndex)
455   Объявляет — FCollectionClothSimAccessoryMeshFacade AccessoryMesh = Cloth.GetSimAccessoryMesh(AccessoryMeshIndex);
456   Вызывает Private::RemapBoneIndices(AccessoryMesh.GetSimAccessoryMeshBoneIndices().RightChop(SimVertex3DOffset), BoneIndicesRemap)
```

<a id="sym-114993"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CopySimMeshToSimAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 460 · function

```
int32 UE::Chaos::ClothAsset::FClothEngineTools::CopySimMeshToSimAccessoryMesh(const FName & AccessoryMeshName,FCollectionClothFacade & ToCloth,const FCollectionClothConstFacade & FromCloth,bool bUseSimImportVertexID,FText * OutIncompatibleErrorDetails)
```

AST · строки 460–608

```
462 Объявляет — auto GenerateUniqueAccessoryMeshName = [&AccessoryMeshName, &ToCloth]() { int32 MaxExistingNumber = -1; bool bFoundMatchWithIndex = false; for (const FName& Name : ToCloth.GetSimAccessoryMeshName()) { if (Name.GetComparisonIndex() == AccessoryMeshName.GetComparisonIndex()) { MaxExistingNumber = FMath::Max(MaxExistingNumber, Name.GetNumber()); } bFoundMatchWithIndex = bFoundMatchWithIndex || Name == AccessoryMeshName; } if (!bFoundMatchWithIndex) { return AccessoryMeshName; } FName UniqueName = AccessoryMeshName; UniqueName.SetNumber(MaxExistingNumber + 1); return UniqueName; };
484 Объявляет — FSoftObjectPath RemapSkeletalMeshPath;
485 Объявляет — TArray<int32> ToClothBoneRemap, FromClothBoneRemap;
486 Если (!CalculateRemappedBoneIndicesIfCompatible(ToCloth, FromCloth, RemapSkeletalMeshPath, ToClothBoneRemap, FromClothBoneRemap, OutIncompatibleErrorDetails))
488   Возвращает INDEX_NONE
491 Вызывает ToCloth.SetSkeletalMeshSoftObjectPathName(RemapSkeletalMeshPath)
492 Если (!ToClothBoneRemap.IsEmpty())
494   Вызывает RemapBoneIndices(ToCloth, ToClothBoneRemap)
497 Если (bUseSimImportVertexID)
499   Если (ToCloth.IsValid(EClothCollectionExtendedSchemas::Import) && FromCloth.IsValid(EClothCollectionExtendedSchemas::Import))
502     Объявляет — TArray<FVector3f> Positions(ToCloth.GetSimPosition3D());
503     Объявляет — TArray<FVector3f> Normals(ToCloth.GetSimNormal());
504     Объявляет — TArray<TArray<int32>> BoneIndices(ToCloth.GetSimBoneIndices());
505     Объявляет — TArray<TArray<float>> BoneWeights(ToCloth.GetSimBoneWeights());
507     Объявляет — TConstArrayView<int32> ToImportVertex = ToCloth.GetSimImportVertexID();
508     Объявляет — TConstArrayView<int32> FromImportVertex = FromCloth.GetSimImportVertexID();
510     Объявляет — TMap<int32, TArray<int32>> ToImportToSim2DLookup;
511     Вызывает ToImportToSim2DLookup.Reserve(ToImportVertex.Num())
512     Цикл — for (int32 ToSim2DIndex = 0; ToSim2DIndex < ToImportVertex.Num(); ++ToSim2DIndex)
514       Вызывает ToImportToSim2DLookup.FindOrAdd(ToImportVertex[ToSim2DIndex]).Add(ToSim2DIndex)
517     Объявляет — TConstArrayView<int32> ToSim3DLookup = ToCloth.GetSimVertex3DLookup();
518     Объявляет — TConstArrayView<int32> FromSim3DLookup = FromCloth.GetSimVertex3DLookup();
519     Объявляет — TConstArrayView<FVector3f> FromPositions = FromCloth.GetSimPosition3D();
520     Объявляет — TConstArrayView<FVector3f> FromNormals = FromCloth.GetSimNormal();
521     Объявляет — TConstArrayView<TArray<int32>> FromBoneIndices = FromCloth.GetSimBoneIndices();
522     Объявляет — TConstArrayView<TArray<float>> FromBoneWeights = FromCloth.GetSimBoneWeights();
523     Цикл — for (int32 FromSim2DIndex = 0; FromSim2DIndex < FromImportVertex.Num(); ++FromSim2DIndex)
525       Объявляет — const int32 FromSim3DIndex = FromSim3DLookup[FromSim2DIndex];
526       Если (FromPositions.IsValidIndex(FromSim3DIndex))
528         Если (const TArray<int32>* const ToSim2DIndices = ToImportToSim2DLookup.Find(FromImportVertex[FromSim2DIndex]))
533           Перебор — for (const int32 ToSim2DIndex : *ToSim2DIndices)
535             Объявляет — const int32 ToSim3DIndex = ToSim3DLookup[ToSim2DIndex];
536             Если (Positions.IsValidIndex(ToSim3DIndex))
538               Записывает в Positions[ToSim3DIndex] значение FromPositions[FromSim3DIndex]
539               Записывает в Normals[ToSim3DIndex] значение FromNormals[FromSim3DIndex]
540               Записывает в BoneIndices[ToSim3DIndex] значение FromBoneIndices[FromSim3DIndex]
541               Если (!FromClothBoneRemap.IsEmpty())
543                 Вызывает Private::RemapBoneIndices(TArrayView<TArray<int32>>(&BoneIndices[ToSim3DIndex], 1), FromClothBoneRemap)
545               Записывает в BoneWeights[ToSim3DIndex] значение FromBoneWeights[FromSim3DIndex]
552     Объявляет — FCollectionClothSimAccessoryMeshFacade AccessoryFacade = ToCloth.AddGetSimAccessoryMesh();
553     Вызывает AccessoryFacade.Initialize(GenerateUniqueAccessoryMeshName(), TConstArrayView<FVector3f>(Positions), TConstArrayView<FVector3f>(Normals), TConstArrayView<TArray<int32>>(BoneIndices), TConstArrayView<TArray<float>>(BoneWeights))
554     Возвращает AccessoryFacade.GetSimAccessoryMeshIndex()
558   Возвращает INDEX_NONE
561 Если (FromCloth.GetNumSimVertices3D() >= ToCloth.GetNumSimVertices3D())
564   Объявляет — const int32 NumToSimVertices3D = ToCloth.GetNumSimVertices3D();
565   Объявляет — FCollectionClothSimAccessoryMeshFacade AccessoryFacade = ToCloth.AddGetSimAccessoryMesh();
566   Вызывает AccessoryFacade.Initialize(GenerateUniqueAccessoryMeshName(), FromCloth.GetSimPosition3D().Left(NumToSimVertices3D), FromCloth.GetSimNormal().Left(NumToSimVertices3D), FromCloth.GetSimBoneIndices().Left(NumToSimVertices3D), FromCloth.GetSimBoneWeights().Left(NumToSimVertices3D))
567   Возвращает AccessoryFacade.GetSimAccessoryMeshIndex()
571 Объявляет — const int32 NumToSimVertices3D = ToCloth.GetNumSimVertices3D();
572 Объявляет — TArray<FVector3f> Positions;
573 Объявляет — TArray<FVector3f> Normals;
574 Объявляет — TArray<TArray<int32>> BoneIndices;
575 Объявляет — TArray<TArray<float>> BoneWeights;
576 Вызывает Positions.Reserve(NumToSimVertices3D)
577 Вызывает Normals.Reserve(NumToSimVertices3D)
578 Вызывает BoneIndices.Reserve(NumToSimVertices3D)
579 Вызывает BoneWeights.Reserve(NumToSimVertices3D)
581 Объявляет — TConstArrayView<FVector3f> FromPositions = FromCloth.GetSimPosition3D();
582 Объявляет — TConstArrayView<FVector3f> FromNormals = FromCloth.GetSimNormal();
583 Объявляет — TConstArrayView<TArray<int32>> FromBoneIndices = FromCloth.GetSimBoneIndices();
584 Объявляет — TConstArrayView<TArray<float>> FromBoneWeights = FromCloth.GetSimBoneWeights();
585 Цикл — for (int32 Index = 0; Index < FromCloth.GetNumSimVertices3D(); ++Index)
587   Вызывает Positions.Emplace(FromPositions[Index])
588   Вызывает Normals.Emplace(FromNormals[Index])
589   Вызывает BoneIndices.Emplace(FromBoneIndices[Index])
590   Вызывает BoneWeights.Emplace(FromBoneWeights[Index])
592 Объявляет — TConstArrayView<FVector3f> ToPositions = ToCloth.GetSimPosition3D();
593 Объявляет — TConstArrayView<FVector3f> ToNormals = ToCloth.GetSimNormal();
594 Объявляет — TConstArrayView<TArray<int32>> ToBoneIndices = ToCloth.GetSimBoneIndices();
595 Объявляет — TConstArrayView<TArray<float>> ToBoneWeights = ToCloth.GetSimBoneWeights();
596 Цикл — for (int32 Index = FromCloth.GetNumSimVertices3D(); Index < NumToSimVertices3D; ++Index)
598   Вызывает Positions.Emplace(ToPositions[Index])
599   Вызывает Normals.Emplace(ToNormals[Index])
600   Вызывает BoneIndices.Emplace(ToBoneIndices[Index])
601   Вызывает BoneWeights.Emplace(ToBoneWeights[Index])
604 Объявляет — FCollectionClothSimAccessoryMeshFacade AccessoryFacade = ToCloth.AddGetSimAccessoryMesh();
605 Вызывает AccessoryFacade.Initialize(GenerateUniqueAccessoryMeshName(), TConstArrayView<FVector3f>(Positions), TConstArrayView<FVector3f>(Normals), TConstArrayView<TArray<int32>>(BoneIndices), TConstArrayView<TArray<float>>(BoneWeights))
606 Возвращает AccessoryFacade.GetSimAccessoryMeshIndex()
```

<a id="sym-114994"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::CopySimMeshToSimAccessoryMesh::__anon8ce5024d0502

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 463 · function

```
UE::Chaos::ClothAsset::FClothEngineTools::CopySimMeshToSimAccessoryMesh::__anon8ce5024d0502()
```

Лямбда AST · строки 463–482

```
462 Захват лямбды — [&AccessoryMeshName, &ToCloth]
464 Объявляет — int32 MaxExistingNumber = -1;
465 Объявляет — bool bFoundMatchWithIndex = false;
466 Перебор — for (const FName& Name : ToCloth.GetSimAccessoryMeshName())
468   Если (Name.GetComparisonIndex() == AccessoryMeshName.GetComparisonIndex())
470     Записывает в MaxExistingNumber значение FMath::Max(MaxExistingNumber, Name.GetNumber())
472   Записывает в bFoundMatchWithIndex значение bFoundMatchWithIndex || Name == AccessoryMeshName
475 Если (!bFoundMatchWithIndex)
477   Возвращает AccessoryMeshName
479 Объявляет — FName UniqueName = AccessoryMeshName;
480 Вызывает UniqueName.SetNumber(MaxExistingNumber + 1)
481 Возвращает UniqueName
```

<a id="sym-114995"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::BuildSimPreviewRenderData

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 611 · function

```
TUniquePtr<FSkeletalMeshRenderData> UE::Chaos::ClothAsset::FClothEngineTools::BuildSimPreviewRenderData(const UChaosClothAssetBase & Asset)
```

AST · строки 611–774

```
613 Объявляет — const int32 NumModels = Asset.GetNumClothSimulationModels();
614 Если (!NumModels)
616   Возвращает nullptr
619 Объявляет — TUniquePtr<FSkeletalMeshRenderData> RenderData = MakeUnique<FSkeletalMeshRenderData>();
620 Вызывает RenderData->LODRenderData.Add(new FSkeletalMeshLODRenderData())
621 Объявляет — FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[0];
623 Объявляет — TArray<FVector3f> AllPositions;
624 Объявляет — TArray<FVector3f> AllNormals;
625 Объявляет — TArray<uint32> AllIndices;
626 Объявляет — TArray<FSkinWeightInfo> AllSkinWeights;
628 Цикл — for (int32 ModelIndex = 0; ModelIndex < NumModels; ++ModelIndex)
630   Объявляет — const TSharedPtr<const FChaosClothSimulationModel> SimModel = Asset.GetClothSimulationModel(ModelIndex);
631   Если (!SimModel || !SimModel->GetNumLods())
633     Переходит к следующей итерации — continue;
636   Объявляет — constexpr int32 PreviewLodIndex = 0;
637   Объявляет — const TConstArrayView<FVector3f> Positions = SimModel->GetPositions(PreviewLodIndex);
638   Объявляет — const TConstArrayView<FVector3f> Normals = SimModel->GetNormals(PreviewLodIndex);
639   Объявляет — const TConstArrayView<uint32> Indices = SimModel->GetIndices(PreviewLodIndex);
640   Объявляет — const TConstArrayView<FClothVertBoneData> BoneData = SimModel->GetBoneData(PreviewLodIndex);
642   Если (!Positions.Num() || !Indices.Num())
644     Переходит к следующей итерации — continue;
647   Объявляет — const uint32 VertexOffset = AllPositions.Num();
649   Вызывает AllPositions.Append(Positions.GetData(), Positions.Num())
650   Вызывает AllNormals.Append(Normals.GetData(), Normals.Num())
652   Объявляет — const uint32 IndexOffset = AllIndices.Num();
653   Вызывает AllIndices.Reserve(AllIndices.Num() + Indices.Num())
654   Перебор — for (const uint32 Index : Indices)
656     Вызывает AllIndices.Add(Index + VertexOffset)
660   Объявляет — TArray<FBoneIndexType> SectionBoneMap;
661   Объявляет — TMap<FBoneIndexType, FBoneIndexType> BoneIndexRemap;
663   Перебор — for (const FClothVertBoneData& VertBoneData : BoneData)
665     Объявляет — const int32 NumInfluences = FMath::Min(VertBoneData.NumInfluences, (int32)MAX_TOTAL_INFLUENCES);
666     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; ++InfluenceIndex)
668       Объявляет — const FBoneIndexType GlobalIndex = static_cast<FBoneIndexType>(VertBoneData.BoneIndices[InfluenceIndex]);
669       Если (!BoneIndexRemap.Contains(GlobalIndex))
671         Вызывает BoneIndexRemap.Add(GlobalIndex, static_cast<FBoneIndexType>(SectionBoneMap.Num()))
672         Вызывает SectionBoneMap.Add(GlobalIndex)
678   Если (!SectionBoneMap.Num())
680     Объявляет — constexpr FBoneIndexType RootBoneIndex = 0;
681     Вызывает SectionBoneMap.Add(RootBoneIndex)
685   Перебор — for (const FClothVertBoneData& VertBoneData : BoneData)
687     Объявляет — FSkinWeightInfo& SkinWeight = AllSkinWeights.AddDefaulted_GetRef();
688     Вызывает FMemory::Memset(SkinWeight.InfluenceBones, 0, sizeof(SkinWeight.InfluenceBones))
689     Вызывает FMemory::Memset(SkinWeight.InfluenceWeights, 0, sizeof(SkinWeight.InfluenceWeights))
691     Объявляет — const int32 NumInfluences = FMath::Min(VertBoneData.NumInfluences, (int32)MAX_TOTAL_INFLUENCES);
692     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumInfluences; ++InfluenceIndex)
694       Объявляет — const FBoneIndexType GlobalIndex = static_cast<FBoneIndexType>(VertBoneData.BoneIndices[InfluenceIndex]);
695       Записывает в SkinWeight.InfluenceBones[InfluenceIndex] значение BoneIndexRemap[GlobalIndex]
696       Записывает в SkinWeight.InfluenceWeights[InfluenceIndex] значение static_cast<uint16>(FMath::Clamp(VertBoneData.BoneWeights[InfluenceIndex] * 65535.f, 0.f, 65535.f))
702   Объявляет — FSkelMeshRenderSection& Section = LODRenderData.RenderSections.AddDefaulted_GetRef();
703   Записывает в Section.MaterialIndex значение 0
704   Записывает в Section.BaseIndex значение IndexOffset
705   Записывает в Section.NumTriangles значение (uint32)Indices.Num() / 3
706   Записывает в Section.BaseVertexIndex значение VertexOffset
707   Записывает в Section.NumVertices значение Positions.Num()
708   Записывает в Section.MaxBoneInfluences значение MAX_TOTAL_INFLUENCES
709   Записывает в Section.BoneMap значение MoveTemp(SectionBoneMap)
710   Записывает в Section.ClothingData.AssetGuid значение Asset.GetAssetGuid(ModelIndex)
711   Вызывает Section.DuplicatedVerticesBuffer.Init(0, TMap<int32, TArray<int32>>())
714 Объявляет — const uint32 NumVertices = AllPositions.Num();
715 Если (NumVertices)
718   Вызывает LODRenderData.StaticVertexBuffers.PositionVertexBuffer.Init(NumVertices)
719   Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
721     Записывает в LODRenderData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(VertexIndex) значение AllPositions[VertexIndex]
725   Вызывает LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.Init(NumVertices, 1)
726   Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
728     Вызывает LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents( VertexIndex, FVector3f::ZeroVector, FVector3f::ZeroVector, AllNormals[VertexIndex])
730     Вызывает LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexIndex, 0, FVector2f::ZeroVector)
734   Объявляет — const uint8 DataTypeSize = (NumVertices < static_cast<uint32>(TNumericLimits<uint16>::Max())) ? sizeof(uint16) : sizeof(uint32);
735   Вызывает LODRenderData.MultiSizeIndexContainer.RebuildIndexBuffer(DataTypeSize, AllIndices)
738   Вызывает LODRenderData.SkinWeightVertexBuffer.SetMaxBoneInfluences(MAX_TOTAL_INFLUENCES)
739   Записывает в LODRenderData.SkinWeightVertexBuffer значение AllSkinWeights
742   Вызывает LODRenderData.SkinWeightProfilesData.Init(&LODRenderData.SkinWeightVertexBuffer)
745   Объявляет — const FReferenceSkeleton& RefSkeleton = Asset.GetRefSkeleton();
746   Объявляет — TSet<FBoneIndexType> AllBoneIndices;
747   Вызывает AllBoneIndices.Add(0)
748   Перебор — for (const FSkelMeshRenderSection& Section : LODRenderData.RenderSections)
750     Перебор — for (const FBoneIndexType BoneIndex : Section.BoneMap)
752       Объявляет — int32 CurrentBone = BoneIndex;
753       Цикл с условием — while (CurrentBone != INDEX_NONE && !AllBoneIndices.Contains(static_cast<FBoneIndexType>(CurrentBone)))
755         Вызывает AllBoneIndices.Add(static_cast<FBoneIndexType>(CurrentBone))
756         Записывает в CurrentBone значение RefSkeleton.GetParentIndex(CurrentBone)
760   Вызывает LODRenderData.ActiveBoneIndices.Reset(AllBoneIndices.Num())
761   Вызывает LODRenderData.RequiredBones.Reset(AllBoneIndices.Num())
762   Перебор — for (const FBoneIndexType BoneIndex : AllBoneIndices)
764     Вызывает LODRenderData.ActiveBoneIndices.Add(BoneIndex)
765     Вызывает LODRenderData.RequiredBones.Add(BoneIndex)
767   Вызывает LODRenderData.ActiveBoneIndices.Sort()
768   Вызывает LODRenderData.RequiredBones.Sort()
770   Возвращает RenderData
773 Возвращает nullptr
```

<a id="sym-114996"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GetSimPreviewMaterial

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 776 · function

```
UMaterialInterface * UE::Chaos::ClothAsset::FClothEngineTools::GetSimPreviewMaterial()
```

AST · строки 776–781

```
778 Объявляет — static const FSoftObjectPath MaterialPath( TEXT("/Engine/EditorMaterials/Cloth/CameraLitDoubleSided.CameraLitDoubleSided"));
780 Возвращает Cast<UMaterialInterface>(MaterialPath.TryLoad())
```

<a id="sym-114997"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::TrimClothCollectionOnCook

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 785 · function

```
TSharedRef<const FManagedArrayCollection> UE::Chaos::ClothAsset::FClothEngineTools::TrimClothCollectionOnCook(const FString & AssetName,const TSharedRef<const FManagedArrayCollection> & ClothCollection,bool bLog)
```

AST · строки 785–832

```
790 Объявляет — const uint64 InputSize = (uint64)ClothCollection->GetAllocatedSize();
792 Если (Private::bClothCollectionOnlyCookRequiredFacades)
795   Объявляет — TSharedRef<FManagedArrayCollection> PropertyCollection = MakeShared<FManagedArrayCollection>();
796   Объявляет — ::Chaos::Softs::FCollectionPropertyMutableFacade CollectionPropertyMutableFacade(PropertyCollection);
797   Вызывает CollectionPropertyMutableFacade.Copy(*ClothCollection)
800   Объявляет — const ::Chaos::Softs::FEmbeddedSpringFacade InEmbeddedSpringFacade(ClothCollection.Get(), ClothCollectionGroup::SimVertices3D);
801   Если (InEmbeddedSpringFacade.IsValid())
803     Объявляет — ::Chaos::Softs::FEmbeddedSpringFacade EmbeddedSpringFacade(*PropertyCollection, ClothCollectionGroup::SimVertices3D);
804     Вызывает EmbeddedSpringFacade.DefineSchema()
805     Объявляет — constexpr int32 VertexOffset = 0;
806     Вызывает EmbeddedSpringFacade.Append(InEmbeddedSpringFacade, VertexOffset)
810   Объявляет — const FCollectionClothConstFacade InClothFacade(ClothCollection);
811   Если (InClothFacade.IsValid(EClothCollectionExtendedSchemas::CookedOnly))
813     Объявляет — FCollectionClothFacade ClothFacade(PropertyCollection);
814     Вызывает ClothFacade.DefineSchema(EClothCollectionExtendedSchemas::CookedOnly)
815     Вызывает ClothFacade.InitializeCookedOnly(InClothFacade)
818   Если (bLog)
820     Объявляет — const uint64 OutputSize = (uint64)PropertyCollection->GetAllocatedSize();
821     Вызывает UE_LOGF(LogChaosClothAsset, Display, "TrimOnCook[ON] %ls [%llu -> %llu, saved %llu bytes]", *AssetName, InputSize, OutputSize, InputSize - OutputSize)
824   Возвращает PropertyCollection
826 Если (bLog)
828   Вызывает UE_LOGF(LogChaosClothAsset, Display, "TrimOnCook[OFF] %ls [%llu bytes]", *AssetName, InputSize)
831 Возвращает ClothCollection
```

<a id="sym-114998"></a>

## UE::Chaos::ClothAsset::FClothEngineTools::GetCookedAssetPath

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothEngineTools.cpp, строка 834 · function

```
FString UE::Chaos::ClothAsset::FClothEngineTools::GetCookedAssetPath(const FArchive & Ar)
```

AST · строки 834–843

```
836 Объявляет — const FString ArchiveName = Ar.GetArchiveName();
837 Объявляет — static const FString HarvesterPrefix(TEXT("PackageHarvester ("));
838 Если (ArchiveName.StartsWith(HarvesterPrefix) && ArchiveName.EndsWith(TEXT(")")))
840   Возвращает ArchiveName.Mid(HarvesterPrefix.Len(), ArchiveName.Len() - HarvesterPrefix.Len() - 1)
842 Возвращает ArchiveName
```

<a id="sym-114999"></a>

## FChaosClothAssetLodTransitionDataCache::Serialize

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothLodTransitionDataCache.cpp, строка 7 · function

```
bool FChaosClothAssetLodTransitionDataCache::Serialize(FArchive & Ar)
```

AST · строки 7–23

```
10 Если (Ar.IsLoading() || Ar.IsSaving())
12   Объявляет — UScriptStruct* const Struct = FChaosClothAssetLodTransitionDataCache::StaticStruct();
13   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)this, Struct, nullptr)
16 Операция — Ar << ModelHash
18 Операция — Ar << LODTransitionUpData
19 Операция — Ar << LODTransitionDownData
22 Возвращает true
```

<a id="sym-115000"></a>

## UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::FClothSimulationAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/Private/ChaosClothAsset/ClothSimulationAccessoryMesh.cpp, строка 8 · function

```
UE::Chaos::ClothAsset::FClothSimulationAccessoryMesh::FClothSimulationAccessoryMesh(const TSharedRef<FCollectionClothConstFacade> & InClothFacade,const::Chaos::FClothingSimulationMesh & InMesh,const int32 InAccessoryMeshIndex)
```

AST · строки 8–13

```
9 Инициализирует — : ::Chaos::FClothingSimulationAccessoryMesh(InMesh, InClothFacade->GetSimAccessoryMeshName()[InAccessoryMeshIndex]) , AccessoryMeshFacade(InClothFacade->GetSimAccessoryMesh(InAccessoryMeshIndex))
12 Вызывает SetBoneData()
```

