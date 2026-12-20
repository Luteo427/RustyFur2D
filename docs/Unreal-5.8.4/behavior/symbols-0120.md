# Записи 119001–120000

[По модулям](README.md) · [Предыдущий том](symbols-0119.md) · [Следующий том](symbols-0121.md)

<a id="sym-119001"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddOutfit

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 838 · function

```
void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddOutfit(const FGuid & Guid,const int32 BodySize,const FString & Name,const TMap<FGuid,FString> & Pieces)
```

AST · строки 838–889

```
840 Объявляет — using namespace OutfitCollection;
841 Вызывает check(IsValid())
843 Объявляет — auto FindOutfitIndex = [this](const FGuid& Guid, const int32 BodySize) -> int32 { for (int32 Index = 0; Index < GetOutfitCollection()->Outfits.Guid->Num(); ++Index) { if ((*GetOutfitCollection()->Outfits.Guid)[Index] == Guid && (*GetOutfitCollection()->Outfits.BodySize)[Index] == BodySize) { return Index; } } return INDEX_NONE; };
856 Объявляет — int32 OutfitIndex = FindOutfitIndex(Guid, BodySize);
857 Если (OutfitIndex == INDEX_NONE)
859   Записывает в OutfitIndex значение GetOutfitCollection()->ManagedArrayCollection.AddElements(1, OutfitCollection::Group::Outfits)
860   Записывает в (*GetOutfitCollection()->Outfits.Guid)[OutfitIndex] значение Guid
861   Записывает в (*GetOutfitCollection()->Outfits.BodySize)[OutfitIndex] значение BodySize
864 Записывает в (*GetOutfitCollection()->Outfits.Name)[OutfitIndex] значение Name
867 Объявляет — int32& PiecesCount = (*GetOutfitCollection()->Outfits.PiecesCount)[OutfitIndex];
868 Объявляет — int32& PiecesStart = (*GetOutfitCollection()->Outfits.PiecesStart)[OutfitIndex];
869 Если (PiecesStart != INDEX_NONE && PiecesCount)
871   Вызывает GetOutfitCollection()->ManagedArrayCollection.RemoveElements(OutfitCollection::Group::Pieces, PiecesCount, PiecesStart)
873 Записывает в PiecesCount значение Pieces.Num()
874 Если (PiecesCount)
876   Записывает в PiecesStart значение GetOutfitCollection()->ManagedArrayCollection.AddElements(PiecesCount, Group::Pieces)
877   Объявляет — int32 Index = PiecesStart;
878   Перебор — for (const TPair<FGuid, FString>& Piece : Pieces)
880     Записывает в (*GetOutfitCollection()->Pieces.Guid)[Index] значение Piece.Key
881     Записывает в (*GetOutfitCollection()->Pieces.Name)[Index] значение Piece.Value
882     Операция — ++Index
885 Иначе
887   Вызывает check(PiecesStart == INDEX_NONE)
```

<a id="sym-119002"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddOutfit::__anon8df45aaa0a02

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 844 · function

```
int32 UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddOutfit::__anon8df45aaa0a02(const FGuid& Guid, const int32 BodySize)
```

Лямбда AST · строки 844–854

```
843 Захват лямбды — [this]
845 Цикл — for (int32 Index = 0; Index < GetOutfitCollection()->Outfits.Guid->Num(); ++Index)
847   Если ((*GetOutfitCollection()->Outfits.Guid)[Index] == Guid && (*GetOutfitCollection()->Outfits.BodySize)[Index] == BodySize)
850     Возвращает Index
853 Возвращает INDEX_NONE
```

<a id="sym-119003"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddOutfit

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 891 · function

```
void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddOutfit(const FGuid & Guid,const int32 BodySize,const UChaosClothAssetBase & ClothAssetBase)
```

AST · строки 891–908

```
893 Объявляет — TMap<FGuid, FString> PieceInfos;
894 Объявляет — const int32 NumPieces = ClothAssetBase.GetNumClothSimulationModels();
895 Вызывает PieceInfos.Reserve(NumPieces)
896 Цикл — for (int32 Index = 0; Index < NumPieces; ++Index)
898   Вызывает PieceInfos.Emplace( ClothAssetBase.GetAssetGuid(Index), ClothAssetBase.GetClothSimulationModelName(Index).ToString())
903 Вызывает AddOutfit( Guid, BodySize, ClothAssetBase.GetName(), PieceInfos)
```

<a id="sym-119004"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::Append

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 910 · function

```
void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::Append(const FCollectionOutfitConstFacade & Other,int32 SelectedBodySize)
```

AST · строки 910–963

```
912 Вызывает check(IsValid())
913 Если (!Other.IsValid())
915   Завершает вызов без значения
919 Объявляет — int32 NumBodySizes;
920 Если (SelectedBodySize == INDEX_NONE)
923   Записывает в NumBodySizes значение Other.GetNumBodySizes()
924   Записывает в SelectedBodySize значение 0
926 Иначе
929   Записывает в NumBodySizes значение 1
930   Вызывает check(SelectedBodySize >= 0 && SelectedBodySize < Other.GetNumBodySizes())
933 Объявляет — TArray<int32> RemappedBodySize;
934 Вызывает RemappedBodySize.SetNumUninitialized(NumBodySizes)
935 Цикл — for (int32 BodySize = SelectedBodySize; BodySize < SelectedBodySize + NumBodySizes; ++BodySize)
937   Вызывает UE_CLOGF(HasBodySize(Other.GetBodySizeName(BodySize)), LogChaosOutfitAsset, Display, "Outfit Collection Append operation caused body size [%ls] to be replaced.", *Other.GetBodySizeName(BodySize))
941   Записывает в RemappedBodySize[BodySize - SelectedBodySize] значение AddBodySize( Other.GetBodySizeName(BodySize), Other.GetBodySizeBodyPartsSkeletalMeshPaths(BodySize), Other.GetBodySizeMeasurements(BodySize), Other.GetBodySizeInterpolationData(BodySize))
949 Перебор — for (const FGuid& Guid : Other.GetOutfitGuids())
951   Перебор — for (const int32 BodySize : Other.GetOutfitBodySizes(Guid))
953     Если (NumBodySizes > 1 || BodySize == SelectedBodySize)
955       Вызывает AddOutfit( Guid, RemappedBodySize[BodySize - SelectedBodySize], Other.GetOutfitName(Guid, BodySize), Other.GetOutfitPieces(Guid, BodySize))
```

<a id="sym-119005"></a>

## UChaosOutfit::FLODRenderData::FDummyHalfEdgeBuffer::IsCPUDataValid

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 37 · function

```
bool UChaosOutfit::FLODRenderData::FDummyHalfEdgeBuffer::IsCPUDataValid() const
```

AST · строки 37–40

```
39 Возвращает bHasHalfEdges
```

<a id="sym-119006"></a>

## UChaosOutfit::FLODRenderData::FDummyHalfEdgeBuffer::CleanUp

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 41 · function

```
void UChaosOutfit::FLODRenderData::FDummyHalfEdgeBuffer::CleanUp()
```

Выполняет присваивание bHasHalfEdges из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в bHasHalfEdges значение false
```

<a id="sym-119007"></a>

## UChaosOutfit::FLODRenderData::FDummyHalfEdgeBuffer::Init

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 45 · function

```
void UChaosOutfit::FLODRenderData::FDummyHalfEdgeBuffer::Init(UChaosOutfit::FLODRenderData &)
```

Выполняет присваивание bHasHalfEdges из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в bHasHalfEdges значение true
```

<a id="sym-119008"></a>

## UChaosOutfit::FLODRenderData::GetNumVertices

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 61 · function

```
uint32 UChaosOutfit::FLODRenderData::GetNumVertices() const
```

Возвращает результат StaticVertexBuffers.PositionVertexBuffer.GetNumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает StaticVertexBuffers.PositionVertexBuffer.GetNumVertices()
```

<a id="sym-119009"></a>

## UChaosOutfit::FLODRenderData::HasClothData

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 66 · function

```
bool UChaosOutfit::FLODRenderData::HasClothData() const
```

AST · строки 66–76

```
68 Цикл — for (int32 SectionIdx = 0; SectionIdx < RenderSections.Num(); SectionIdx++)
70   Если (RenderSections[SectionIdx].HasClothingData())
72     Возвращает true
75 Возвращает false
```

<a id="sym-119010"></a>

## UChaosOutfit::operator <<

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 78 · function

```
FArchive & UChaosOutfit::operator <<(FArchive & Ar,UChaosOutfit::FLODRenderData & LODRenderData)
```

Границы Ctags · строки 78–111

```
80 Объявляет — static const FName MultiSizeIndexContainerName(TEXT("UChaosOutfit::FLODRenderData.MultiSizeIndexContainer"));
81 Объявляет — static const FName StaticPositionVertexBufferName(TEXT("UChaosOutfit::FLODRenderData.StaticVertexBuffers.PositionVertexBuffer"));
82 Объявляет — static const FName StaticMeshVertexBufferName(TEXT("UChaosOutfit::FLODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer"));
83 Объявляет — static const FName StaticColorVertexBufferName(TEXT("UChaosOutfit::FLODRenderData.StaticVertexBuffers.ColorVertexBuffer"));
84 Объявляет — static const FName ClothVertexBufferName(TEXT("UChaosOutfit::FLODRenderData.ClothVertexBuffer"));
85 Объявляет — static const FName SourceRayTracingGeometryName(TEXT("UChaosOutfit::FLODRenderData.SourceRayTracingGeometry"));
87 Объявляет — constexpr bool bNeedsCPUAccess = true;
89 Операция — Ar << LODRenderData.RenderSections
91 Вызывает LODRenderData.MultiSizeIndexContainer.Serialize(Ar, bNeedsCPUAccess)
92 Вызывает LODRenderData.MultiSizeIndexContainer.GetIndexBuffer()->SetResourceName(MultiSizeIndexContainerName)
94 Вызывает LODRenderData.StaticVertexBuffers.PositionVertexBuffer.Serialize(Ar, bNeedsCPUAccess)
95 Вызывает LODRenderData.StaticVertexBuffers.PositionVertexBuffer.SetResourceName(StaticPositionVertexBufferName)
96 Вызывает LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.Serialize(Ar, bNeedsCPUAccess)
97 Вызывает LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.SetResourceName(StaticMeshVertexBufferName)
99 Операция — Ar << LODRenderData.SkinWeightVertexBuffer
100 Если (LODRenderData.HasClothData())
102   Операция — Ar << LODRenderData.ClothVertexBuffer
103   Вызывает LODRenderData.ClothVertexBuffer.SetResourceName(ClothVertexBufferName)
106 Операция — Ar << LODRenderData.ActiveBoneIndices
107 Операция — Ar << LODRenderData.RequiredBones
108 Операция — Ar << LODRenderData.HalfEdgeBuffer.bHasHalfEdges
110 Возвращает Ar
```

<a id="sym-119011"></a>

## UChaosOutfit::operator <<

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 121 · function

```
FArchive & UChaosOutfit::operator <<(FArchive & Ar,UChaosOutfit::FRenderData & InRenderData)
```

Границы Ctags · строки 121–129

```
123 Операция — Ar << InRenderData.LODRenderData
124 Операция — Ar << InRenderData.NumInlinedLODs
125 Операция — Ar << InRenderData.NumNonOptionalLODs
126 Операция — Ar << InRenderData.bSupportRayTracing
128 Возвращает Ar
```

<a id="sym-119012"></a>

## UE::Chaos::OutfitAsset::Private::Clone

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 135 · function

```
FChaosOutfitPiece UE::Chaos::OutfitAsset::Private::Clone(const T & Pieces,int32 ModelIndex)
```

Возвращает результат FChaosOutfitPiece с аргументами Pieces, ModelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FChaosOutfitPiece(Pieces, ModelIndex)
```

<a id="sym-119013"></a>

## UE::Chaos::OutfitAsset::Private::GetAssetGuid

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 141 · prototype

```
FGuid UE::Chaos::OutfitAsset::Private::GetAssetGuid(const T & Pieces,int32 ModelIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-119014"></a>

## UE::Chaos::OutfitAsset::Private::GetAssetGuid

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 144 · function

```
FGuid UE::Chaos::OutfitAsset::Private::GetAssetGuid(const UChaosClothAssetBase & Pieces,int32 ModelIndex)
```

Возвращает результат Pieces.GetAssetGuid с аргументами ModelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает Pieces.GetAssetGuid(ModelIndex)
```

<a id="sym-119015"></a>

## UE::Chaos::OutfitAsset::Private::GetAssetGuid

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 150 · function

```
FGuid UE::Chaos::OutfitAsset::Private::GetAssetGuid(const TArray<FChaosOutfitPiece> & Pieces,int32 ModelIndex)
```

AST · строки 150–153

```
152 Возвращает Pieces[ModelIndex].AssetGuid
```

<a id="sym-119016"></a>

## UE::Chaos::OutfitAsset::Private::SerializeCollections

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 155 · function

```
void UE::Chaos::OutfitAsset::Private::SerializeCollections(FArchive & Ar,TArray<TSharedRef<const FManagedArrayCollection>> & Collections,const FString & PieceName)
```

AST с фрагментами · строки 155–204

```
157 Объявляет — int32 NumCollections = Collections.Num();
158 Операция — Ar << NumCollections
160 Если (Ar.IsLoading())
162   Вызывает Collections.Reset(NumCollections)
163   Цикл — for (int32 Index = 0; Index < NumCollections; ++Index)
165     Объявляет — TSharedRef<FManagedArrayCollection> NewCollection = MakeShared<FManagedArrayCollection>();
166     Вызывает NewCollection->Serialize(Ar)
168     Объявляет — ::Chaos::Softs::FCollectionPropertyMutableFacade MutablePropertyFacade(NewCollection);
169     Вызывает MutablePropertyFacade.PostSerialize(Ar)
171     Объявляет — UE::Chaos::ClothAsset::FCollectionClothFacade ClothFacade(NewCollection);
172     Вызывает ClothFacade.PostSerialize(Ar)
174     Вызывает Collections.Emplace(MoveTemp(NewCollection))
177 Иначе
179   Ветка препроцессора — #if WITH_EDITORONLY_DATA
180     Если (Ar.IsCooking() && Ar.IsSaving())
183       Объявляет — const bool bLog = !Ar.IsObjectReferenceCollector();
184       Объявляет — const FString OutfitPath = UE::Chaos::ClothAsset::FClothEngineTools::GetCookedAssetPath(Ar);
185       Цикл — for (int32 Index = 0; Index < NumCollections; ++Index)
187         Объявляет — const TSharedRef<const FManagedArrayCollection> Trimmed = UE::Chaos::ClothAsset::FClothEngineTools::TrimClothCollectionOnCook( FString::Printf(TEXT("%s OutfitPiece[%s]:[%d]"), *OutfitPath, *PieceName, Index), Collections[Index], bLog);
192         Вызывает ConstCastSharedRef<FManagedArrayCollection>(Trimmed)->Serialize(Ar)
195     Фрагмент с неоднозначным синтаксисом — else
198   Цикл — for (int32 Index = 0; Index < NumCollections; ++Index)
200     Вызывает ConstCastSharedRef<FManagedArrayCollection>(Collections[Index])->Serialize(Ar)
```

<a id="sym-119017"></a>

## FChaosOutfitPiece::FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 207 · function

```
FChaosOutfitPiece::FChaosOutfitPiece()
```

AST · строки 207–210

```
208 Инициализирует — : ClothSimulationModel(MakeShared<FChaosClothSimulationModel>())
209 Пустое тело функции.
```

<a id="sym-119018"></a>

## FChaosOutfitPiece::~FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 212 · prototype

```
FChaosOutfitPiece::~FChaosOutfitPiece()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-119019"></a>

## FChaosOutfitPiece::FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 214 · function

```
FChaosOutfitPiece::FChaosOutfitPiece(FName InName,FGuid InAssetGuid,const UPhysicsAsset * InPhysicsAsset,const FChaosClothSimulationModel & InClothSimulationModel,const TArray<TSharedRef<const FManagedArrayCollection>> & InCollections)
```

AST · строки 214–226

```
220 Инициализирует — : Name(InName) , AssetGuid(InAssetGuid) , PhysicsAsset(InPhysicsAsset) , ClothSimulationModel(MakeShared<FChaosClothSimulationModel>(InClothSimulationModel))
225 Вызывает DeepCopyCollections(InCollections)
```

<a id="sym-119020"></a>

## FChaosOutfitPiece::FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 228 · function

```
FChaosOutfitPiece::FChaosOutfitPiece(const UChaosClothAssetBase & ClothAssetBase,int32 ModelIndex)
```

AST · строки 228–235

```
229 Инициализирует — : FChaosOutfitPiece( ClothAssetBase.GetClothSimulationModelName(ModelIndex), ClothAssetBase.GetAssetGuid(ModelIndex), ClothAssetBase.GetPhysicsAssetForModel(ModelIndex), *ClothAssetBase.GetClothSimulationModel(ModelIndex), ClothAssetBase.GetCollections(ModelIndex))
235 Пустое тело функции.
```

<a id="sym-119021"></a>

## FChaosOutfitPiece::FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 237 · function

```
FChaosOutfitPiece::FChaosOutfitPiece(const FChaosOutfitPiece & Other)
```

AST · строки 237–244

```
238 Инициализирует — : FChaosOutfitPiece( Other.Name, Other.AssetGuid, Other.PhysicsAsset, *Other.ClothSimulationModel, Other.Collections)
244 Пустое тело функции.
```

<a id="sym-119022"></a>

## FChaosOutfitPiece::FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 246 · function

```
FChaosOutfitPiece::FChaosOutfitPiece(FChaosOutfitPiece && Other)
```

AST · строки 246–252

```
247 Инициализирует — : Name(MoveTemp(Other.Name)) , AssetGuid(MoveTemp(Other.AssetGuid)) , PhysicsAsset(MoveTemp(Other.PhysicsAsset)) , ClothSimulationModel(MoveTemp(Other.ClothSimulationModel)) , Collections(MoveTemp(Other.Collections))
252 Пустое тело функции.
```

<a id="sym-119023"></a>

## FChaosOutfitPiece::operator =

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 254 · function

```
FChaosOutfitPiece & FChaosOutfitPiece::operator =(const FChaosOutfitPiece & Other)
```

Границы Ctags · строки 254–265

```
256 Если (&Other != this)
258   Записывает в Name значение Other.Name
259   Записывает в PhysicsAsset значение Other.PhysicsAsset
260   Записывает в AssetGuid значение Other.AssetGuid
261   Записывает в *ClothSimulationModel значение *Other.ClothSimulationModel
262   Вызывает DeepCopyCollections(Other.Collections)
264 Возвращает *this
```

<a id="sym-119024"></a>

## FChaosOutfitPiece::operator =

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 267 · function

```
FChaosOutfitPiece & FChaosOutfitPiece::operator =(FChaosOutfitPiece && Other)
```

Границы Ctags · строки 267–278

```
269 Если (&Other != this)
271   Записывает в Name значение MoveTemp(Other.Name)
272   Записывает в PhysicsAsset значение MoveTemp(Other.PhysicsAsset)
273   Записывает в AssetGuid значение MoveTemp(Other.AssetGuid)
274   Записывает в ClothSimulationModel значение MoveTemp(Other.ClothSimulationModel)
275   Записывает в Collections значение MoveTemp(Other.Collections)
277 Возвращает *this
```

<a id="sym-119025"></a>

## FChaosOutfitPiece::Serialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 280 · function

```
bool FChaosOutfitPiece::Serialize(FArchive & Ar)
```

AST · строки 280–295

```
284 Объявляет — UScriptStruct* const Struct = FChaosOutfitPiece::StaticStruct();
285 Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)this, Struct, nullptr)
289 Объявляет — UScriptStruct* const Struct = FChaosClothSimulationModel::StaticStruct();
290 Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)&ClothSimulationModel.Get(), Struct, nullptr)
293 Вызывает UE::Chaos::OutfitAsset::Private::SerializeCollections(Ar, Collections, Name.ToString())
294 Возвращает true
```

<a id="sym-119026"></a>

## FChaosOutfitPiece::DeepCopyCollections

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 297 · function

```
void FChaosOutfitPiece::DeepCopyCollections(const TArray<TSharedRef<const FManagedArrayCollection>> & Other)
```

AST · строки 297–304

```
299 Вызывает Collections.Reserve(Other.Num())
300 Перебор — for (const TSharedRef<const FManagedArrayCollection>& Collection : Other)
302   Вызывает Collections.Emplace(MakeShared<const FManagedArrayCollection>(*Collection))
```

<a id="sym-119027"></a>

## FChaosOutfitPiece::RemapBoneIndices

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 306 · function

```
void FChaosOutfitPiece::RemapBoneIndices(const TArray<int32> & BoneMap)
```

Передаёт управление ClothSimulationModel->RemapBoneIndices с аргументами BoneMap. Сам вызов записан как отдельная инструкция.

AST · строки 306–309

```
308 Вызывает ClothSimulationModel->RemapBoneIndices(BoneMap)
```

<a id="sym-119028"></a>

## UChaosOutfit::UChaosOutfit

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 311 · function

```
UChaosOutfit::UChaosOutfit(const FObjectInitializer & ObjectInitializer)
```

AST · строки 311–320

```
312 Инициализирует — : Super(ObjectInitializer)
314 Вызывает Init( Pieces, ReferenceSkeleton, RenderData, Materials, OutfitCollection)
```

<a id="sym-119029"></a>

## UChaosOutfit::UChaosOutfit

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 322 · function

```
UChaosOutfit::UChaosOutfit(FVTableHelper & Helper)
```

AST · строки 322–324

```
323 Инициализирует — : Super(Helper)
324 Пустое тело функции.
```

<a id="sym-119030"></a>

## UChaosOutfit::~UChaosOutfit

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 326 · prototype

```
UChaosOutfit::~UChaosOutfit()
```

Явное объявление · строки 326–326

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-119031"></a>

## UChaosOutfit::Append

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 328 · function

```
void UChaosOutfit::Append(const UChaosOutfit & Other,const FString & BodySizeNameFilter)
```

AST · строки 328–343

```
330 Вызывает Merge( Other.GetReferenceSkeleton(), Other.RenderData.Get(), Other.Materials, Other.OutfitCollection, Other.Pieces, Other.Pieces.Num(), BodySizeNameFilter, Pieces, ReferenceSkeleton, RenderData.Get(), Materials, OutfitCollection)
```

<a id="sym-119032"></a>

## UChaosOutfit::Add

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 345 · function

```
void UChaosOutfit::Add(const UChaosClothAssetBase & ClothAssetBase)
```

AST · строки 345–385

```
347 Объявляет — using namespace UE::Chaos::OutfitAsset;
350 Объявляет — TOptional<FManagedArrayCollection> InOutfitCollection;
351 Объявляет — const FManagedArrayCollection* InOutfitCollectionPtr = nullptr;
353 Если (const UChaosClothAsset* ClothAsset = ExactCast<const UChaosClothAsset>(&ClothAssetBase))
356   Объявляет — FCollectionOutfitFacade InOutfitFacade(InOutfitCollection.Emplace());
357   Вызывает InOutfitFacade.DefineSchema()
359   Объявляет — const FGuid OutfitGuid = FGuid::NewGuid();
360   Объявляет — const int32 BodySize = InOutfitFacade.FindOrAddBodySize(DefaultBodySize.ToString());
361   Вызывает InOutfitFacade.AddOutfit(OutfitGuid, BodySize, ClothAssetBase)
363   Записывает в InOutfitCollectionPtr значение &InOutfitCollection.GetValue()
365 Иначе
365   Если (const UChaosOutfitAsset* const OutfitAsset = ExactCast<const UChaosOutfitAsset>(&ClothAssetBase))
367     Записывает в InOutfitCollectionPtr значение &OutfitAsset->GetOutfitCollection()
369 Вызывает check(InOutfitCollectionPtr)
372 Вызывает Merge( ClothAssetBase.GetRefSkeleton(), ClothAssetBase.GetResourceForRendering(), ClothAssetBase.GetMaterials(), *InOutfitCollectionPtr, ClothAssetBase, ClothAssetBase.GetNumClothSimulationModels(), {}, Pieces, ReferenceSkeleton, RenderData.Get(), Materials, OutfitCollection)
```

<a id="sym-119033"></a>

## UChaosOutfit::Add

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 387 · function

```
void UChaosOutfit::Add(const FChaosSizedOutfitSource & SizedOutfitSource,const FGuid & OutfitGuid)
```

AST · строки 387–483

```
389 Объявляет — using namespace UE::Chaos::OutfitAsset;
392 Объявляет — FManagedArrayCollection InOutfitCollection;
393 Объявляет — FCollectionOutfitFacade InOutfitFacade(InOutfitCollection);
394 Вызывает InOutfitFacade.DefineSchema()
396 Объявляет — int32 BodySize = INDEX_NONE;
398 Объявляет — const FString BodySizeName = SizedOutfitSource.GetBodySizeName();
399 Если (!BodySizeName.IsEmpty())
401   Объявляет — TArray<FSoftObjectPath> BodyPartsSkeletalMeshes;
402   Объявляет — TArray<TArray<int32>> InterpolationData_SampleIndices;
403   Объявляет — TArray<TArray<FVector3f>> InterpolationData_SampleRestPositions;
404   Объявляет — TArray<TArray<float>> InterpolationData_InterpolationWeights;
405   Вызывает BodyPartsSkeletalMeshes.Reserve(SizedOutfitSource.SourceBodyParts.Num())
406   Объявляет — TMap<FString, float> Measurements;
407   Перебор — for (const TObjectPtr<const USkeletalMesh>& SourceBodyPart : SizedOutfitSource.SourceBodyParts)
409     Если (SourceBodyPart)
411       Если (SourceBodyPart->GetAssetUserDataArray())
413         Перебор — for (const UAssetUserData* const AssetUserData : *SourceBodyPart->GetAssetUserDataArray()) // Not using the simpler GetAssetUserDataOfClass here because it is not const
415           Если (const UChaosOutfitAssetBodyUserData* const BodyAssetUserData = Cast<const UChaosOutfitAssetBodyUserData>(AssetUserData))
418             Вызывает Measurements.Append(BodyAssetUserData->Measurements)
419             Выходит из ближайшего цикла или switch — break;
423       Вызывает BodyPartsSkeletalMeshes.Emplace(SourceBodyPart->GetPathName())
424       Ветка препроцессора — #if WITH_EDITORONLY_DATA
425         Если (SizedOutfitSource.NumResizingInterpolationPoints > 0)
427           Объявляет — FMeshResizingRBFInterpolationData InterpData;
428           Если (const FMeshDescription* const MeshDescription = SourceBodyPart->GetMeshDescription(0))
430             Объявляет — constexpr float NumSteps = 1.f;
431             Объявляет — FScopedSlowTask SlowTask(NumSteps);
432             Вызывает SlowTask.MakeDialog()
433             Вызывает SlowTask.EnterProgressFrame(NumSteps, LOCTEXT("GeneratingRBFInterpolationWeights", "Generating RBF interpolation weights (please wait, this can take several minutes)..."))
434             Вызывает SlowTask.TickProgress()
435             Вызывает SlowTask.ForceRefresh()
436             Вызывает UE::MeshResizing::FRBFInterpolation::GenerateWeights(*MeshDescription, SizedOutfitSource.NumResizingInterpolationPoints, InterpData)
438           Вызывает InterpolationData_SampleIndices.Emplace(MoveTemp(InterpData.SampleIndices))
439           Вызывает InterpolationData_SampleRestPositions.Emplace(MoveTemp(InterpData.SampleRestPositions))
440           Вызывает InterpolationData_InterpolationWeights.Emplace(MoveTemp(InterpData.InterpolationWeights))
445   Объявляет — FCollectionOutfitConstFacade::FRBFInterpolationDataWrapper InterpolationData;
446   Записывает в InterpolationData.SampleIndices значение TConstArrayView<TArray<int32>>(InterpolationData_SampleIndices)
447   Записывает в InterpolationData.SampleRestPositions значение TConstArrayView<TArray<FVector3f>>(InterpolationData_SampleRestPositions)
448   Записывает в InterpolationData.InterpolationWeights значение TConstArrayView<TArray<float>>(InterpolationData_InterpolationWeights)
449   Записывает в BodySize значение InOutfitFacade.AddBodySize(BodySizeName, BodyPartsSkeletalMeshes, Measurements, InterpolationData)
451 Иначе
453   Записывает в BodySize значение InOutfitFacade.FindOrAddBodySize(DefaultBodySize.ToString())
457 Если (const UChaosClothAssetBase* const ClothAssetBase = SizedOutfitSource.SourceAsset)
460   Вызывает InOutfitFacade.AddOutfit(OutfitGuid, BodySize, *ClothAssetBase)
463   Вызывает Merge( ClothAssetBase->GetRefSkeleton(), ClothAssetBase->GetResourceForRendering(), ClothAssetBase->GetMaterials(), InOutfitCollection, *ClothAssetBase, ClothAssetBase->GetNumClothSimulationModels(), {}, Pieces, ReferenceSkeleton, RenderData.Get(), Materials, OutfitCollection)
477 Иначе
480   Объявляет — FCollectionOutfitFacade OutfitFacade(OutfitCollection);
481   Вызывает OutfitFacade.Append(InOutfitFacade)
```

<a id="sym-119034"></a>

## UChaosOutfit::CopyTo

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 485 · function

```
void UChaosOutfit::CopyTo(TArray<FChaosOutfitPiece> & OutPieces,FReferenceSkeleton & OutReferenceSkeleton,TUniquePtr<FSkeletalMeshRenderData> & OutSkeletalMeshRenderData,TArray<FSkeletalMaterial> & OutMaterials,FManagedArrayCollection & OutOutfitCollection) const
```

AST · строки 485–512

```
492 Вызывает Init( OutPieces, OutReferenceSkeleton, OutSkeletalMeshRenderData, OutMaterials, OutOutfitCollection)
499 Вызывает Merge( ReferenceSkeleton, RenderData.Get(), Materials, OutfitCollection, Pieces, Pieces.Num(), {}, OutPieces, OutReferenceSkeleton, OutSkeletalMeshRenderData.Get(), OutMaterials, OutOutfitCollection)
```

<a id="sym-119035"></a>

## UChaosOutfit::GetNumLods

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 514 · function

```
int32 UChaosOutfit::GetNumLods() const
```

AST · строки 514–522

```
516 Объявляет — int32 NumLods = 0;
517 Перебор — for (const FChaosOutfitPiece& Piece : Pieces)
519   Записывает в NumLods значение FMath::Max(Piece.Collections.Num(), NumLods)
521 Возвращает NumLods
```

<a id="sym-119036"></a>

## UChaosOutfit::GetClothCollections

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 524 · function

```
TArray<TSharedRef<const FManagedArrayCollection>> UChaosOutfit::GetClothCollections(int32 StartLodIndex) const
```

AST · строки 524–555

```
526 Объявляет — int32 NumLods;
527 Если (StartLodIndex == INDEX_NONE)
530   Записывает в NumLods значение GetNumLods()
531   Записывает в StartLodIndex значение 0
533 Иначе
535   Записывает в NumLods значение 1
538 Объявляет — TArray<TSharedRef<const FManagedArrayCollection>> ClothCollections;
539 Вызывает ClothCollections.Reserve(NumLods * Pieces.Num())
541 Объявляет — TSharedRef<FManagedArrayCollection> EmptyClothCollection = MakeShared<FManagedArrayCollection>();
542 Объявляет — UE::Chaos::ClothAsset::FCollectionClothFacade ClothFacade(EmptyClothCollection);
543 Вызывает ClothFacade.DefineSchema()
545 Перебор — for (const FChaosOutfitPiece& Piece : Pieces)
547   Цикл — for (int32 LodIndex = StartLodIndex; LodIndex < StartLodIndex + NumLods; ++LodIndex)
549     Вызывает ClothCollections.Emplace(Piece.Collections.IsValidIndex(LodIndex) ? Piece.Collections[LodIndex] : EmptyClothCollection)
554 Возвращает ClothCollections
```

<a id="sym-119037"></a>

## UChaosOutfit::HasBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 557 · function

```
bool UChaosOutfit::HasBodySize(const FString & SizeName) const
```

AST · строки 557–561

```
559 Объявляет — UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade OutfitFacade(OutfitCollection);
560 Возвращает OutfitFacade.IsValid() && OutfitFacade.HasBodySize(SizeName)
```

<a id="sym-119038"></a>

## UChaosOutfit::Serialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 563 · function

```
void UChaosOutfit::Serialize(FArchive & Ar)
```

AST · строки 563–574

```
565 Вызывает Super::Serialize(Ar)
567 Операция — Ar << ReferenceSkeleton
568 Операция — Ar << *RenderData
569 Если (Ar.IsLoading())
571   Объявляет — UE::Chaos::OutfitAsset::FCollectionOutfitFacade OutfitFacade(OutfitCollection);
572   Вызывает OutfitFacade.PostSerialize(Ar)
```

<a id="sym-119039"></a>

## UChaosOutfit::Init

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 577 · function

```
void UChaosOutfit::Init(TArray<FChaosOutfitPiece> & OutPieces,FReferenceSkeleton & OutReferenceSkeleton,TUniquePtr<RenderDataType> & OutSkeletalMeshRenderData,TArray<FSkeletalMaterial> & OutMaterials,FManagedArrayCollection & OutOutfitCollection)
```

AST · строки 577–608

```
584 Вызывает OutPieces.Reset()
585 Вызывает OutReferenceSkeleton.Empty()
586 Записывает в OutSkeletalMeshRenderData значение MakeUnique<RenderDataType>()
587 Вызывает OutMaterials.Reset()
588 Вызывает OutOutfitCollection.Reset()
591 Вызывает OutReferenceSkeleton.Empty(1)
592 Объявляет — FReferenceSkeletonModifier ReferenceSkeletonModifier(OutReferenceSkeleton, nullptr);
593 Объявляет — FMeshBoneInfo MeshBoneInfo;
594 Объявляет — constexpr const TCHAR* RootName = TEXT("Root");
595 Записывает в MeshBoneInfo.ParentIndex значение INDEX_NONE
596 Ветка препроцессора — #if WITH_EDITORONLY_DATA
597   Записывает в MeshBoneInfo.ExportName значение RootName
599 Записывает в MeshBoneInfo.Name значение FName(RootName)
600 Вызывает ReferenceSkeletonModifier.Add(MeshBoneInfo, FTransform::Identity)
603 Записывает в OutSkeletalMeshRenderData->bSupportRayTracing значение false
606 Объявляет — UE::Chaos::OutfitAsset::FCollectionOutfitFacade OutfitFacade(OutOutfitCollection);
607 Вызывает OutfitFacade.DefineSchema()
```

<a id="sym-119040"></a>

## UChaosOutfit::MergeLODRenderDatas

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 611 · function

```
void UChaosOutfit::MergeLODRenderDatas(const InLODRenderDataType & LODRenderData,const TArray<FGuid> & AssetGuids,const int32 MaterialOffset,const FReferenceSkeleton & ReferenceSkeleton,const TArray<int32> & BoneMap,OutLODRenderDataType & OutLODRenderData)
```

AST · строки 611–809

```
619 Объявляет — using namespace UE::Chaos::OutfitAsset;
621 Объявляет — const uint32 VertexOffset = OutLODRenderData.GetNumVertices();
622 Объявляет — const uint32 NumVertices = VertexOffset + LODRenderData.GetNumVertices();
625 Объявляет — TArray<uint32> IndexBuffer = GetIndices(OutLODRenderData.MultiSizeIndexContainer);
626 Объявляет — const uint32 IndexOffset = IndexBuffer.Num();
628 Вызывает IndexBuffer.Append(GetIndices(LODRenderData.MultiSizeIndexContainer, VertexOffset))
629 Объявляет — const uint32 NumIndices = IndexBuffer.Num();
631 Объявляет — const uint8 DataTypeSize = (NumVertices < (uint32)TNumericLimits<uint16>::Max()) ? sizeof(uint16) : sizeof(uint32);
632 Вызывает OutLODRenderData.MultiSizeIndexContainer.RebuildIndexBuffer(DataTypeSize, IndexBuffer)
635 Объявляет — TArray<FVector3f> Positions = GetPositions(OutLODRenderData.StaticVertexBuffers.PositionVertexBuffer);
636 Вызывает Positions.Append(GetPositions(LODRenderData.StaticVertexBuffers.PositionVertexBuffer))
637 Вызывает check(Positions.Num() == NumVertices)
640 Объявляет — const bool bUseHighPrecisionTangentBasis = OutLODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.GetUseHighPrecisionTangentBasis() || LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.GetUseHighPrecisionTangentBasis();
644 Объявляет — TArray<FVector4f> Tangents[3];
645 Цикл — for (int Axis = 0; Axis < 3; ++Axis)
647   Записывает в Tangents[Axis] значение GetTangents(OutLODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer, Axis)
648   Вызывает Tangents[Axis].Append(GetTangents(LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer, Axis))
649   Вызывает check(Tangents[Axis].Num() == NumVertices)
653 Объявляет — const uint32 MaxTexCoords = FMath::Max( LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords(), OutLODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords());
656 Объявляет — const bool bUseFullPrecisionUVs = OutLODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs() || LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs();
660 Объявляет — TArray<FVector2f> VertexUVs = GetVertexUVs(OutLODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer, MaxTexCoords);
661 Вызывает VertexUVs.Append(GetVertexUVs(LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer, MaxTexCoords))
662 Вызывает check(VertexUVs.Num() == NumVertices * MaxTexCoords)
671 Объявляет — const bool bHasVertexColors = NumVertices && ( OutLODRenderData.StaticVertexBuffers.ColorVertexBuffer.GetAllocatedSize() != 0 || LODRenderData.StaticVertexBuffers.ColorVertexBuffer.GetAllocatedSize() != 0);
675 Объявляет — TArray<FColor> VertexColors;
676 Если (bHasVertexColors)
678   Записывает в VertexColors значение GetVertexColors(OutLODRenderData.StaticVertexBuffers)
679   Вызывает VertexColors.Append(GetVertexColors(LODRenderData.StaticVertexBuffers))
680   Вызывает check(VertexColors.Num() == NumVertices)
684 Объявляет — FPositionVertexBuffer& PositionVertexBuffer = OutLODRenderData.StaticVertexBuffers.PositionVertexBuffer;
685 Объявляет — FStaticMeshVertexBuffer& StaticMeshVertexBuffer = OutLODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer;
687 Вызывает StaticMeshVertexBuffer.SetUseFullPrecisionUVs(bUseFullPrecisionUVs)
688 Вызывает StaticMeshVertexBuffer.SetUseHighPrecisionTangentBasis(bUseHighPrecisionTangentBasis)
690 Вызывает PositionVertexBuffer.Init(NumVertices)
691 Вызывает StaticMeshVertexBuffer.Init(NumVertices, MaxTexCoords)
693 Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
695   Записывает в PositionVertexBuffer.VertexPosition(VertexIndex) значение Positions[VertexIndex]
696   Вызывает StaticMeshVertexBuffer.SetVertexTangents(VertexIndex, Tangents[0][VertexIndex], Tangents[1][VertexIndex], Tangents[2][VertexIndex])
697   Цикл — for (uint32 UVIndex = 0; UVIndex < MaxTexCoords; ++UVIndex)
699     Вызывает StaticMeshVertexBuffer.SetVertexUV(VertexIndex, UVIndex, VertexUVs[VertexIndex * MaxTexCoords + UVIndex])
702 Если (bHasVertexColors)
704   Объявляет — FColorVertexBuffer& ColorVertexBuffer = OutLODRenderData.StaticVertexBuffers.ColorVertexBuffer;
705   Вызывает ColorVertexBuffer.InitFromColorArray(VertexColors.GetData(), NumVertices)
709 Объявляет — const bool bNeedsCPUAccess = OutLODRenderData.SkinWeightVertexBuffer.GetNeedsCPUAccess() || LODRenderData.SkinWeightVertexBuffer.GetNeedsCPUAccess();
712 Объявляет — const uint32 MaxBoneInfluences = FMath::Max( OutLODRenderData.SkinWeightVertexBuffer.GetMaxBoneInfluences(), LODRenderData.SkinWeightVertexBuffer.GetMaxBoneInfluences());
715 Объявляет — const bool bUse16BitBoneIndex = OutLODRenderData.SkinWeightVertexBuffer.Use16BitBoneIndex() || LODRenderData.SkinWeightVertexBuffer.Use16BitBoneIndex();
718 Объявляет — const bool bUse16BitBoneWeight = OutLODRenderData.SkinWeightVertexBuffer.Use16BitBoneWeight() || LODRenderData.SkinWeightVertexBuffer.Use16BitBoneWeight();
722 Объявляет — TArray<FSkinWeightInfo> SkinWeights = GetSkinWeights(OutLODRenderData.SkinWeightVertexBuffer, bUse16BitBoneWeight);
723 Вызывает SkinWeights.Append(GetSkinWeights(LODRenderData.SkinWeightVertexBuffer, bUse16BitBoneWeight, &BoneMap))
725 Вызывает OutLODRenderData.SkinWeightVertexBuffer.SetNeedsCPUAccess(bNeedsCPUAccess)
726 Вызывает OutLODRenderData.SkinWeightVertexBuffer.SetMaxBoneInfluences(MaxBoneInfluences)
727 Вызывает OutLODRenderData.SkinWeightVertexBuffer.SetUse16BitBoneIndex(bUse16BitBoneIndex)
728 Вызывает OutLODRenderData.SkinWeightVertexBuffer.SetUse16BitBoneWeight(bUse16BitBoneWeight)
729 Записывает в OutLODRenderData.SkinWeightVertexBuffer значение SkinWeights
732 Вызывает OutLODRenderData.SkinWeightProfilesData.Init(&OutLODRenderData.SkinWeightVertexBuffer)
739 Объявляет — const bool bHasHalfEdges = NumVertices && ( OutLODRenderData.HalfEdgeBuffer.IsCPUDataValid() || LODRenderData.HalfEdgeBuffer.IsCPUDataValid());
743 Если (bHasHalfEdges)
745   Вызывает OutLODRenderData.HalfEdgeBuffer.CleanUp()
746   Вызывает OutLODRenderData.HalfEdgeBuffer.Init(OutLODRenderData)
750 Объявляет — const bool bHasClothingData = NumVertices && ( OutLODRenderData.ClothVertexBuffer.GetNumVertices() != 0 || // Note GetNumVertices() doesn't return NumVertices because LODRenderData.ClothVertexBuffer.GetNumVertices() != 0);
754 Если (bHasClothingData)
756   Объявляет — TArray<FMeshToMeshVertData> ClothMappingData = GetClothMappingData(OutLODRenderData.RenderSections);
757   Вызывает ClothMappingData.Append(GetClothMappingData(LODRenderData.RenderSections, &AssetGuids))
759   Если (ClothMappingData.Num())
761     Объявляет — TArray<FClothBufferIndexMapping> ClothIndexMappings = GetClothBufferIndexMappings(OutLODRenderData.ClothVertexBuffer, OutLODRenderData.RenderSections);
763     Вызывает ClothIndexMappings.Append( GetClothBufferIndexMappings(LODRenderData.ClothVertexBuffer, LODRenderData.RenderSections, VertexOffset, &AssetGuids))
766     Вызывает OutLODRenderData.ClothVertexBuffer.Init(ClothMappingData, ClothIndexMappings)
771 Объявляет — const int32 SectionOffset = OutLODRenderData.RenderSections.Num();
772 Объявляет — const int32 NumSections = SectionOffset + LODRenderData.RenderSections.Num();
773 Вызывает OutLODRenderData.RenderSections.Reserve(NumSections)
775 Перебор — for (const FSkelMeshRenderSection& RenderSection : LODRenderData.RenderSections)
777   Объявляет — const int32 PieceIndex = AssetGuids.Find(RenderSection.ClothingData.AssetGuid);
778   Если (PieceIndex != INDEX_NONE || !RenderSection.ClothingData.AssetGuid.IsValid())
780     Объявляет — FSkelMeshRenderSection& OutRenderSection = OutLODRenderData.RenderSections.AddDefaulted_GetRef();
782     Записывает в OutRenderSection.MaterialIndex значение RenderSection.MaterialIndex + MaterialOffset
783     Записывает в OutRenderSection.BaseIndex значение RenderSection.BaseIndex + IndexOffset
784     Записывает в OutRenderSection.NumTriangles значение RenderSection.NumTriangles
785     Записывает в OutRenderSection.bRecomputeTangent значение RenderSection.bRecomputeTangent
786     Записывает в OutRenderSection.bCastShadow значение RenderSection.bCastShadow
787     Записывает в OutRenderSection.bVisibleInRayTracing значение RenderSection.bVisibleInRayTracing
788     Записывает в OutRenderSection.RecomputeTangentsVertexMaskChannel значение RenderSection.RecomputeTangentsVertexMaskChannel
789     Записывает в OutRenderSection.BaseVertexIndex значение RenderSection.BaseVertexIndex + VertexOffset
790     Записывает в OutRenderSection.ClothMappingDataLODs значение RenderSection.ClothMappingDataLODs
791     Записывает в OutRenderSection.BoneMap значение RenderSection.BoneMap
792     Записывает в OutRenderSection.NumVertices значение RenderSection.NumVertices
793     Записывает в OutRenderSection.MaxBoneInfluences значение RenderSection.MaxBoneInfluences
794     Записывает в OutRenderSection.CorrespondClothAssetIndex значение PieceIndex
795     Записывает в OutRenderSection.ClothingData значение RenderSection.ClothingData
796     Вызывает OutRenderSection.DuplicatedVerticesBuffer.Init(0, TMap<int32, TArray<int32>>())
797     Записывает в OutRenderSection.bDisabled значение RenderSection.bDisabled
799     Перебор — for (FBoneIndexType& BoneIndex : OutRenderSection.BoneMap)
801       Записывает в BoneIndex значение BoneMap[BoneIndex]
807 Вызывает MergeBones(ReferenceSkeleton, BoneMap, LODRenderData.ActiveBoneIndices, OutLODRenderData.ActiveBoneIndices)
808 Вызывает MergeBones(ReferenceSkeleton, BoneMap, LODRenderData.RequiredBones, OutLODRenderData.RequiredBones)
```

<a id="sym-119041"></a>

## UChaosOutfit::Merge

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 812 · function

```
void UChaosOutfit::Merge(const FReferenceSkeleton & InReferenceSkeleton,const InRenderDataType * const InSkeletalMeshRenderData,const TArray<FSkeletalMaterial> & InMaterials,const FManagedArrayCollection & InOutfitCollection,const PiecesType & Pieces,const int32 NumPieces,const FString & BodySizeNameFilter,TArray<FChaosOutfitPiece> & OutPieces,FReferenceSkeleton & OutReferenceSkeleton,OutRenderDataType * const OutSkeletalMeshRenderData,TArray<FSkeletalMaterial> & OutMaterials,FManagedArrayCollection & OutOutfitCollection)
```

AST · строки 812–952

```
826 Объявляет — using namespace UE::Chaos::OutfitAsset;
829 Объявляет — TArray<FGuid> AssetGuidsFilter;
831 Объявляет — const FCollectionOutfitConstFacade InOutfitFacade(InOutfitCollection);
832 Объявляет — FCollectionOutfitFacade OutOutfitFacade(OutOutfitCollection);
833 Вызывает check(InOutfitFacade.IsValid())
834 Вызывает check(OutOutfitFacade.IsValid())
836 Если (!BodySizeNameFilter.IsEmpty())
839   Объявляет — const int32 BodySize = InOutfitFacade.FindBodySize(BodySizeNameFilter);
840   Если (BodySize == INDEX_NONE)
842     Вызывает UE_LOGF(LogChaosOutfitAsset, Display, "The requested body size [%ls] isn't available to merge.", *BodySizeNameFilter)
843     Завершает вызов без значения
847   Объявляет — TMap<FGuid, FString> OutfitPieces;
848   Перебор — for (const FGuid& Guid : InOutfitFacade.GetOutfitGuids())
850     Вызывает OutfitPieces.Append(InOutfitFacade.GetOutfitPieces(Guid, BodySize))
852   Вызывает OutfitPieces.GetKeys(AssetGuidsFilter)
855   Вызывает OutOutfitFacade.Append(InOutfitFacade, BodySize)
857 Иначе
860   Записывает в AssetGuidsFilter значение InOutfitFacade.GetOutfitPiecesGuids()
863   Вызывает OutOutfitFacade.Append(InOutfitFacade)
867 Объявляет — TArray<int32> BoneMap;
868 Вызывает MergeSkeletons(InReferenceSkeleton, OutReferenceSkeleton, BoneMap)
871 Объявляет — TArray<FGuid> AssetGuids;
872 Вызывает AssetGuids.Reserve(NumPieces)
873 Вызывает OutPieces.Reserve(OutPieces.Num() + NumPieces)
875 Цикл — for (int32 PieceIndex = 0; PieceIndex < NumPieces; ++PieceIndex)
877   Если (AssetGuidsFilter.Contains(Private::GetAssetGuid(Pieces, PieceIndex)))
879     Объявляет — FChaosOutfitPiece& Piece = OutPieces.Add_GetRef(Private::Clone(Pieces, PieceIndex));
880     Вызывает Piece.RemapBoneIndices(BoneMap)
882     Вызывает UE_CLOGF(AssetGuids.Contains(Piece.AssetGuid), LogChaosOutfitAsset, Warning, "Piece [%ls] already exists in this Outfit!", *Piece.Name.ToString())
883     Вызывает AssetGuids.Add(Piece.AssetGuid)
888 Объявляет — const int32 MaterialOffset = OutMaterials.Num();
889 Вызывает OutMaterials.Append(InMaterials)
894 Если (InSkeletalMeshRenderData)
896   Операция — using InLODRenderDataType = decltype(InSkeletalMeshRenderData->LODRenderData);
897   Операция — using OutLODRenderDataType = decltype(OutSkeletalMeshRenderData->LODRenderData);
898   Операция — using LODRenderDataElementType = typename OutLODRenderDataType::ElementType;
900   Объявляет — const InLODRenderDataType& InLODRenderData = InSkeletalMeshRenderData->LODRenderData;
901   Объявляет — OutLODRenderDataType& LODRenderData = OutSkeletalMeshRenderData->LODRenderData;
903   Объявляет — const int32 NumLODs = InLODRenderData.Num();
904   Вызывает LODRenderData.Reserve(NumLODs)
906   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
908     Если (LODIndex >= LODRenderData.Num())
910       Вызывает LODRenderData.Add(new LODRenderDataElementType())
914   Если (NumLODs > 1)
917     Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
918     Вызывает PendingTasks.Reserve(NumLODs)
919     Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
921       Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [LODIndex , &InLODRenderData, &AssetGuids, MaterialOffset, &OutReferenceSkeleton, &BoneMap, &LODRenderData]() { MergeLODRenderDatas( InLODRenderData[LODIndex], AssetGuids, MaterialOffset, OutReferenceSkeleton, BoneMap, LODRenderData[LODIndex]); });
931       Вызывает PendingTasks.Add(PendingTask)
933     Вызывает UE::Tasks::Wait(PendingTasks)
935   Иначе
935     Если (NumLODs == 1)
937       Объявляет — const int32 LODIndex = 0;
939       Вызывает MergeLODRenderDatas( InLODRenderData[LODIndex], AssetGuids, MaterialOffset, OutReferenceSkeleton, BoneMap, LODRenderData[LODIndex])
948   Записывает в OutSkeletalMeshRenderData->NumInlinedLODs значение NumLODs
949   Записывает в OutSkeletalMeshRenderData->NumNonOptionalLODs значение NumLODs
950   Записывает в OutSkeletalMeshRenderData->bSupportRayTracing значение OutSkeletalMeshRenderData->bSupportRayTracing || InSkeletalMeshRenderData->bSupportRayTracing
```

<a id="sym-119042"></a>

## UChaosOutfit::Merge::__anon53063dea0102

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/Outfit.cpp, строка 922 · function

```
UChaosOutfit::Merge::__anon53063dea0102()
```

Лямбда AST · строки 922–930

```
921 Захват лямбды — [LODIndex , &InLODRenderData, &AssetGuids, MaterialOffset, &OutReferenceSkeleton, &BoneMap, &LODRenderData]
923 Вызывает MergeLODRenderDatas( InLODRenderData[LODIndex], AssetGuids, MaterialOffset, OutReferenceSkeleton, BoneMap, LODRenderData[LODIndex])
```

<a id="sym-119043"></a>

## UChaosOutfitAsset::UChaosOutfitAsset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 31 · function

```
UChaosOutfitAsset::UChaosOutfitAsset(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 31–52

```
32 Инициализирует — : Super(ObjectInitializer)
34 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DataflowInstance.SetDataflowTerminal(TEXT("OutfitAssetTerminal"));
36 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Templates/CDOs are never rendered and shouldn't run the asset Build path. // Base class construction already sets up LODInfo[0] and the default reference skeleton, // so a template has the minimal valid state without our Build. if (!IsTemplate())
49 Объявляет — const bool bDeferResourceInit = HasAnyFlags(RF_NeedLoad);
50 Вызывает Build(nullptr, nullptr, bDeferResourceInit)
```

<a id="sym-119044"></a>

## UChaosOutfitAsset::UChaosOutfitAsset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 54 · function

```
UChaosOutfitAsset::UChaosOutfitAsset(FVTableHelper & Helper)
```

AST · строки 54–57

```
55 Инициализирует — : Super(Helper)
56 Пустое тело функции.
```

<a id="sym-119045"></a>

## UChaosOutfitAsset::~UChaosOutfitAsset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 59 · prototype

```
UChaosOutfitAsset::~UChaosOutfitAsset()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-119046"></a>

## UChaosOutfitAsset::HasValidClothSimulationModels

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 61 · function

```
bool UChaosOutfitAsset::HasValidClothSimulationModels() const
```

AST · строки 61–71

```
63 Перебор — for (const FChaosOutfitPiece& Piece : Pieces)
65   Если (Piece.ClothSimulationModel->GetNumLods())
67     Возвращает true
70 Возвращает false
```

<a id="sym-119047"></a>

## UChaosOutfitAsset::Build

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 73 · function

```
void UChaosOutfitAsset::Build(const TObjectPtr<const UChaosOutfit> InOutfit,UE::Dataflow::IContextAssetStoreInterface * ContextAssetStore,bool bDeferResourceInit)
```

AST · строки 73–275

```
75 Объявляет — using namespace UE::Chaos::OutfitAsset;
77 Объявляет — FAutoScopedDurationTimer BuildTimer;
78 Если (InOutfit)
80   Вызывает UE_LOGF(LogChaosOutfitAsset, Display, "[%ls] Build start: InOutfit=%ls Pieces=%d.", *GetName(), *InOutfit->GetName(), InOutfit->GetPieces().Num())
86 Иначе
89   Вызывает UE_LOGF(LogChaosOutfitAsset, Verbose, "[%ls] Build start: empty placeholder.", *GetName())
93 Объявляет — const FMultiComponentReregisterContext MultiComponentReregisterContext(GetDependentComponents());
96 Вызывает ReleaseResources()
99 Объявляет — TUniquePtr<FSkeletalMeshRenderData> TempSkeletalMeshRenderData = MakeUnique<FSkeletalMeshRenderData>();
100 Объявляет — FReferenceSkeleton TempReferenceSkeleton;
102 Если (InOutfit)
104   Вызывает InOutfit->CopyTo( Pieces, TempReferenceSkeleton, TempSkeletalMeshRenderData, Materials, OutfitCollection)
111   Ветка препроцессора — #if WITH_EDITORONLY_DATA
112     Если (Outfit != InOutfit)
114       Объявляет — const FName UniqueOutfitName = MakeUniqueObjectName(this, UChaosOutfit::StaticClass());
115       Записывает в Outfit значение DuplicateObject<UChaosOutfit>(InOutfit, this, UniqueOutfitName)
118   Если (ContextAssetStore)
121     Объявляет — TMap<FSoftObjectPath, FSoftObjectPath> MaterialPathsToFixUp;
122     Вызывает MaterialPathsToFixUp.Reserve(Materials.Num())
124     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Materials.Num(); ++MaterialIndex)
126       Объявляет — FSkeletalMaterial& Material = Materials[MaterialIndex];
127       Если (Material.MaterialInterface && Material.MaterialInterface->GetOuter() == GetTransientPackage())
129         Объявляет — const FString TransientPathName = Material.MaterialInterface->GetPathName();
130         Записывает в Material.MaterialInterface значение Cast<UMaterialInterface>(ContextAssetStore->CommitAsset(TransientPathName))
131         Ветка препроцессора — #if WITH_EDITORONLY_DATA
132           Если (Outfit)
134             Записывает в Outfit->GetMaterials()[MaterialIndex].MaterialInterface значение Material.MaterialInterface
137         Вызывает MaterialPathsToFixUp.Emplace(TransientPathName, Material.MaterialInterface ? Material.MaterialInterface->GetPathName() : FString())
142     Если (MaterialPathsToFixUp.Num())
144       Объявляет — auto FixUpPiecesMaterials = [&MaterialPathsToFixUp](TArrayView<FChaosOutfitPiece> PiecesToFixUp) { using namespace UE::Chaos::ClothAsset; for (FChaosOutfitPiece& Piece : PiecesToFixUp) { for (TSharedRef<const FManagedArrayCollection>& Collection : Piece.Collections) { TOptional<TSharedRef<FManagedArrayCollection>> FixedUpCollection; TOptional<FCollectionClothFacade> FixedUpClothFacade; FCollectionClothConstFacade ClothFacade(Collection); const TConstArrayView<FSoftObjectPath> RenderMaterialPathNames = ClothFacade.GetRenderMaterialSoftObjectPathName(); for (int32 PathIndex = 0; PathIndex < RenderMaterialPathNames.Num(); ++PathIndex) { const FSoftObjectPath& RenderMaterialPathName = RenderMaterialPathNames[PathIndex]; if (const FSoftObjectPath* MaterialPathToFixUp = MaterialPathsToFixUp.Find(RenderMaterialPathName)) { if (!FixedUpCollection.IsSet()) { FixedUpCollection.Emplace(MakeShared<FManagedArrayCollection>(*Collection)); FixedUpClothFacade.Emplace(FixedUpCollection.GetValue()); } TArrayView<FSoftObjectPath> FixedUpRenderMaterialPathNames = FixedUpClothFacade->GetRenderMaterialSoftObjectPathName(); check(FixedUpRenderMaterialPathNames[PathIndex] == RenderMaterialPathName); FixedUpRenderMaterialPathNames[PathIndex] = *MaterialPathToFixUp; } } if (FixedUpCollection.IsSet()) { Collection = MoveTemp(FixedUpCollection.GetValue()); } } } };
182       Вызывает FixUpPiecesMaterials(Pieces)
184       Ветка препроцессора — #if WITH_EDITORONLY_DATA
186         Если (Outfit)
188           Вызывает FixUpPiecesMaterials(Outfit->GetPieces())
194 Иначе
196   Вызывает UChaosOutfit::Init( Pieces, TempReferenceSkeleton, TempSkeletalMeshRenderData, Materials, OutfitCollection)
203   Ветка препроцессора — #if WITH_EDITORONLY_DATA
204     Записывает в Outfit значение nullptr
209 Объявляет — const FCollectionOutfitConstFacade OutfitFacade(OutfitCollection);
210 Объявляет — const TArray<FSoftObjectPath> OutfitBodyPartsSkeletalMeshes = OutfitFacade.GetOutfitBodyPartsSkeletalMeshPaths();
211 Вызывает Bodies.Reset(OutfitBodyPartsSkeletalMeshes.Num())
212 Перебор — for (const FSoftObjectPath& OutfitBodyPartsSkeletalMesh : OutfitBodyPartsSkeletalMeshes)
214   Если (USkeletalMesh* const Body = Cast<USkeletalMesh>(OutfitBodyPartsSkeletalMesh.TryLoad()))
216     Вызывает Bodies.Emplace(Body)
221 Вызывает SetReferenceSkeleton(&TempReferenceSkeleton)
224 Если (!TempSkeletalMeshRenderData->LODRenderData.Num())
226   Вызывает TempSkeletalMeshRenderData->LODRenderData.Add(new FSkeletalMeshLODRenderData())
227   Вызывает TempSkeletalMeshRenderData->LODRenderData[0].StaticVertexBuffers.PositionVertexBuffer.Init(0)
228   Вызывает TempSkeletalMeshRenderData->LODRenderData[0].StaticVertexBuffers.StaticMeshVertexBuffer.Init(0, 0)
231 Вызывает ReleaseResourcesFence.Wait()
232 Вызывает SetResourceForRendering(MoveTemp(TempSkeletalMeshRenderData))
235 Объявляет — const int32 NumLODs = GetResourceForRendering()->LODRenderData.Num();
236 Вызывает LODInfo.Reset(NumLODs)
237 Вызывает LODInfo.AddDefaulted(NumLODs)
239 Вызывает CalculateBounds()
241 Ветка препроцессора — #if WITH_EDITOR
243   Если (InOutfit)
245     Вызывает StoreDerivedData()
249 Если (!bDeferResourceInit)
251   Если (FApp::CanEverRender())
253     Вызывает InitResources()
255   Иначе
257     Вызывает UpdateUVChannelData(false)
260   Вызывает CalculateInvRefMatrices()
263 Если (InOutfit)
265   Вызывает UE_LOGF(LogChaosOutfitAsset, Display, "[%ls] Build complete in %.1f ms.", *GetName(), BuildTimer.GetTime() * 1000.0)
267 Иначе
269   Вызывает UE_LOGF(LogChaosOutfitAsset, Verbose, "[%ls] Build complete (empty placeholder) in %.1f ms.", *GetName(), BuildTimer.GetTime() * 1000.0)
273 Объявляет — constexpr bool bReregisterComponents = false;
274 Вызывает OnAssetChanged(bReregisterComponents)
```

<a id="sym-119048"></a>

## UChaosOutfitAsset::Build::__anond239308a0102

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 145 · function

```
UChaosOutfitAsset::Build::__anond239308a0102(TArrayView<FChaosOutfitPiece> PiecesToFixUp)
```

Лямбда AST · строки 145–179

```
144 Захват лямбды — [&MaterialPathsToFixUp]
146 Объявляет — using namespace UE::Chaos::ClothAsset;
147 Перебор — for (FChaosOutfitPiece& Piece : PiecesToFixUp)
149   Перебор — for (TSharedRef<const FManagedArrayCollection>& Collection : Piece.Collections)
151     Объявляет — TOptional<TSharedRef<FManagedArrayCollection>> FixedUpCollection;
152     Объявляет — TOptional<FCollectionClothFacade> FixedUpClothFacade;
154     Объявляет — FCollectionClothConstFacade ClothFacade(Collection);
155     Объявляет — const TConstArrayView<FSoftObjectPath> RenderMaterialPathNames = ClothFacade.GetRenderMaterialSoftObjectPathName();
156     Цикл — for (int32 PathIndex = 0; PathIndex < RenderMaterialPathNames.Num(); ++PathIndex)
158       Объявляет — const FSoftObjectPath& RenderMaterialPathName = RenderMaterialPathNames[PathIndex];
159       Если (const FSoftObjectPath* MaterialPathToFixUp = MaterialPathsToFixUp.Find(RenderMaterialPathName))
161         Если (!FixedUpCollection.IsSet())
163           Вызывает FixedUpCollection.Emplace(MakeShared<FManagedArrayCollection>(*Collection))
164           Вызывает FixedUpClothFacade.Emplace(FixedUpCollection.GetValue())
166         Объявляет — TArrayView<FSoftObjectPath> FixedUpRenderMaterialPathNames = FixedUpClothFacade->GetRenderMaterialSoftObjectPathName();
167         Вызывает check(FixedUpRenderMaterialPathNames[PathIndex] == RenderMaterialPathName)
169         Записывает в FixedUpRenderMaterialPathNames[PathIndex] значение *MaterialPathToFixUp
173     Если (FixedUpCollection.IsSet())
175       Записывает в Collection значение MoveTemp(FixedUpCollection.GetValue())
```

<a id="sym-119049"></a>

## UChaosOutfitAsset::Serialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 277 · function

```
void UChaosOutfitAsset::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 277–342

```
279 Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/Cloth"))
280 Вызывает Super::Serialize(Ar)
282 Объявляет — bool bCooked = Ar.IsCooking();
284 Ветка препроцессора — #if WITH_EDITORONLY_DATA
288   Если (Outfit || Ar.IsLoadingFromCookedPackage() || bCooked)
291     Операция — Ar << bCooked
293     Если (bCooked && !IsTemplate() && !Ar.IsCountingMemory())
295       Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/ClothRendering"))
296       Если (Ar.IsLoading())
300         Вызывает SetResourceForRendering(MakeUnique<FSkeletalMeshRenderData>())
301         Вызывает GetResourceForRendering()->Serialize(Ar, this)
305         Если (const int32 NumCookedLODs = FMath::Max(GetResourceForRendering()->LODRenderData.Num(), 1); NumCookedLODs != LODInfo.Num())
308           Объявляет — const int32 NumPreviousLODInfoEntries = LODInfo.Num();
309           Вызывает LODInfo.SetNum(NumCookedLODs)
310           Вызывает UE_LOGF(LogChaosOutfitAsset, Display, "[%ls] Serialize: reconciled LODInfo from %d to %d entries to match the cooked render LODs.", *GetName(), NumPreviousLODInfoEntries, NumCookedLODs)
314         Ветка препроцессора — #if WITH_EDITOR
315           Вызывает EstablishCookedHeadKey()
316           Ветка препроцессора — #else
317             Вызывает UE_LOGF(LogChaosOutfitAsset, Display, "[%ls] Serialize: cooked load.", *GetName())
320       Иначе
320         Если (Ar.IsSaving())
322           Ветка препроцессора — #if WITH_EDITOR
323             Если (FSkeletalMeshRenderData* const LocalRenderData = GetSerializeRenderData(Ar))
325               Вызывает LocalRenderData->Serialize(Ar, this)
327             Иначе
329               Завершает вызов без значения
331             Ветка препроцессора — #else
332               Вызывает GetResourceForRendering()->Serialize(Ar, this)
337   Если (Ar.IsLoading())
339     Объявляет — UE::Chaos::OutfitAsset::FCollectionOutfitFacade OutfitFacade(OutfitCollection);
340     Вызывает OutfitFacade.PostSerialize(Ar)
```

<a id="sym-119050"></a>

## UChaosOutfitAsset::PostLoad

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 344 · function

```
void UChaosOutfitAsset::PostLoad()
```

AST · строки 344–349

```
346 Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/Cloth"))
348 Вызывает Super::PostLoad()
```

<a id="sym-119051"></a>

## UChaosOutfitAsset::GetDerivedDataVersion

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 352 · function

```
const TCHAR * UChaosOutfitAsset::GetDerivedDataVersion() const
```

AST · строки 352–355

```
354 Возвращает UE_CHAOS_OUTFIT_ASSET_DERIVED_DATA_VERSION
```

<a id="sym-119052"></a>

## UChaosOutfitAsset::BuildLODModel

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 357 · function

```
void UChaosOutfitAsset::BuildLODModel(FSkeletalMeshRenderData & RenderData,const ITargetPlatform * TargetPlatform,int32 LODIndex)
```

AST · строки 357–374

```
359 Вызывает UE_LOGF(LogChaosOutfitAsset, Verbose, "[%ls] BuildLODModel: LOD %d for [%ls].", *GetName(), LODIndex, TargetPlatform ? *TargetPlatform->PlatformName() : TEXT("(null)"))
367 Вызывает check(GetImportedModel() && GetImportedModel()->LODModels.IsValidIndex(LODIndex))
368 Объявляет — const FSkeletalMeshRenderData* const SourceRenderData = GetResourceForRendering();
369 Вызывает check(SourceRenderData && SourceRenderData->LODRenderData.IsValidIndex(LODIndex))
370 Вызывает FBuilder::BuildLod( GetImportedModel()->LODModels[LODIndex], SourceRenderData->LODRenderData[LODIndex], TargetPlatform)
```

<a id="sym-119053"></a>

## UChaosOutfitAsset::BuildDerivedDataKey

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 376 · function

```
FString UChaosOutfitAsset::BuildDerivedDataKey(const ITargetPlatform * TargetPlatform)
```

AST · строки 376–397

```
378 Объявляет — FString KeySuffix;
381 Перебор — for (const FChaosOutfitPiece& Piece : Pieces)
383   Обновляет KeySuffix операцией += с Piece.AssetGuid.ToString()
387 Обновляет KeySuffix операцией += с TEXT("_")
388 Обновляет KeySuffix операцией += с FString::FromInt(GetNumLODsFromPieces())
391 Вызывает AppendBuildSettingsToDDCKey(KeySuffix, TargetPlatform)
393 Возвращает FDerivedDataCacheInterface::BuildCacheKey( GetDerivedDataPrefix(), GetDerivedDataVersion(), *KeySuffix)
```

<a id="sym-119054"></a>

## UChaosOutfitAsset::BeginPostLoadAssetImpl

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 399 · function

```
void UChaosOutfitAsset::BeginPostLoadAssetImpl(FSkinnedAssetPostLoadContext & Context)
```

AST с фрагментами · строки 399–495

```
401 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosOutfitAsset::BeginPostLoadAssetImpl)
403 Ветка препроцессора — #if WITH_EDITORONLY_DATA
404   Если (Outfit)
408     Объявляет — const bool bNeedsRenderData = !GetOutermost()->bIsCookedForEditor && !IsInitialBuildDone();
409     Если (bNeedsRenderData)
413       Вызывает CacheDerivedData(&Context)
414       Записывает в Context.bHasCachedDerivedData значение true
416       Если (!IsInitialBuildDone())
418         Объявляет — const int32 NumPreviousLODInfoEntries = LODInfo.Num();
422         Объявляет — constexpr bool bDeferResourceInit = true;
423         Вызывает Build(Outfit, nullptr, bDeferResourceInit)
425         Если (LODInfo.Num() != NumPreviousLODInfoEntries)
429           Если (!IsRunningCookCommandlet())
431             Вызывает UE_LOGF(LogChaosOutfitAsset, Warning, "[%ls] PostLoad: reconciled LODInfo from %d to %d entries to match the rebuilt render LODs. The package needs to be re-saved.", *GetName(), NumPreviousLODInfoEntries, LODInfo.Num())
435           Иначе
437             Вызывает UE_LOGF(LogChaosOutfitAsset, Display, "[%ls] PostLoad: reconciled LODInfo from %d to %d entries to match the rebuilt render LODs.", *GetName(), NumPreviousLODInfoEntries, LODInfo.Num())
444     Иначе
446       Вызывает UE_LOGF(LogChaosOutfitAsset, Display, "[%ls] PostLoad: skipped (cooked-for-editor or already built).", *GetName())
449   Фрагмент с неоднозначным синтаксисом — else
452 Если (GetDataflow())
454   Вызывает UE_LOGF(LogChaosOutfitAsset, Display, "[%ls] PostLoad: legacy path (no cached Outfit), re-evaluating Dataflow.", *GetName())
456   Если (GetDataflowInstance().UpdateOwnerAsset())
458     Если (UPackage* const Package = GetOutermost())
460       Вызывает Package->SetDirtyFlag(true)
462     Вызывает UE_LOGF(LogChaosOutfitAsset, Warning, "Outfit Asset [%ls] needs to be re-saved.", *GetName())
468 Если (!IsInitialBuildDone() && !GetOutermost()->bIsCookedForEditor)
470   Вызывает CacheDerivedData(&Context)
471   Записывает в Context.bHasCachedDerivedData значение true
472   Если (!IsInitialBuildDone())
474     Вызывает UE_LOGF(LogChaosOutfitAsset, Error, "[%ls] PostLoad: no Outfit, no Dataflow, no DDC entry; asset is unbuilt and cannot produce render data.", *GetName())
480     Если (const FSkeletalMeshRenderData* const PlaceholderRenderData = GetResourceForRendering())
482       Если (const int32 NumPlaceholderLODs = FMath::Max(PlaceholderRenderData->LODRenderData.Num(), 1); NumPlaceholderLODs != LODInfo.Num())
485         Объявляет — const int32 NumPreviousLODInfoEntries = LODInfo.Num();
486         Вызывает LODInfo.SetNum(NumPlaceholderLODs)
487         Вызывает UE_LOGF(LogChaosOutfitAsset, Display, "[%ls] PostLoad: reconciled LODInfo from %d to %d entries to match the placeholder render LODs.", *GetName(), NumPreviousLODInfoEntries, NumPlaceholderLODs)
```

<a id="sym-119055"></a>

## UChaosOutfitAsset::GetClothSimulationModelName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 498 · function

```
FName UChaosOutfitAsset::GetClothSimulationModelName(int32 ModelIndex) const
```

AST · строки 498–501

```
500 Возвращает Pieces[ModelIndex].Name
```

<a id="sym-119056"></a>

## UChaosOutfitAsset::GetClothSimulationModel

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 503 · function

```
TSharedPtr<const FChaosClothSimulationModel> UChaosOutfitAsset::GetClothSimulationModel(int32 ModelIndex) const
```

AST · строки 503–506

```
505 Возвращает Pieces[ModelIndex].ClothSimulationModel
```

<a id="sym-119057"></a>

## UChaosOutfitAsset::GetCollections

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 508 · function

```
const TArray<TSharedRef<const FManagedArrayCollection>> & UChaosOutfitAsset::GetCollections(int32 ModelIndex) const
```

Границы Ctags · строки 508–511

```
510 Возвращает Pieces[ModelIndex].Collections
```

<a id="sym-119058"></a>

## UChaosOutfitAsset::GetPhysicsAssetForModel

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 513 · function

```
const UPhysicsAsset * UChaosOutfitAsset::GetPhysicsAssetForModel(int32 ModelIndex) const
```

AST · строки 513–516

```
515 Возвращает Pieces[ModelIndex].PhysicsAsset
```

<a id="sym-119059"></a>

## UChaosOutfitAsset::GetAssetGuid

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 518 · function

```
FGuid UChaosOutfitAsset::GetAssetGuid(int32 ModelIndex) const
```

AST · строки 518–521

```
520 Возвращает Pieces[ModelIndex].AssetGuid
```

<a id="sym-119060"></a>

## UChaosOutfitAsset::GetNumLODsFromPieces

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 523 · function

```
int32 UChaosOutfitAsset::GetNumLODsFromPieces() const
```

AST · строки 523–531

```
525 Объявляет — int32 NumLODs = 0;
526 Перебор — for (const FChaosOutfitPiece& Piece : Pieces)
528   Записывает в NumLODs значение FMath::Max(Piece.Collections.Num(), NumLODs)
530 Возвращает FMath::Max(NumLODs, 1)
```

<a id="sym-119061"></a>

## UChaosOutfitAsset::CreatePreviewAssetCopyImpl

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAsset.cpp, строка 534 · function

```
UChaosClothAssetBase * UChaosOutfitAsset::CreatePreviewAssetCopyImpl(UObject * Outer,EObjectFlags Flags,bool bFilterToSingleSize,bool bBuildSimModelRenderData) const
```

AST · строки 534–585

```
540 Объявляет — using namespace UE::Chaos::ClothAsset;
541 Объявляет — using namespace UE::Chaos::OutfitAsset;
543 Объявляет — UChaosOutfitAsset* PreviewAsset = nullptr;
546 Объявляет — const FCollectionOutfitConstFacade OutfitFacade(GetOutfitCollection());
547 Если (bFilterToSingleSize && OutfitFacade.IsValid() && OutfitFacade.GetNumBodySizes() >= 2)
549   Объявляет — const FString& SizeName = OutfitFacade.GetBodySizeName(0);
550   Если (!SizeName.IsEmpty())
552     Объявляет — UChaosOutfit* const FullOutfit = NewObject<UChaosOutfit>();
553     Вызывает FullOutfit->Add(*this)
555     Объявляет — UChaosOutfit* const FilteredOutfit = NewObject<UChaosOutfit>();
556     Вызывает FilteredOutfit->Append(*FullOutfit, SizeName)
558     Записывает в PreviewAsset значение NewObject<UChaosOutfitAsset>(Outer, StaticClass(), NAME_None, Flags)
559     Вызывает PreviewAsset->Build(FilteredOutfit)
563 Если (!bBuildSimModelRenderData)
565   Возвращает PreviewAsset
569 Объявляет — const UChaosClothAssetBase* const AssetToPreview = PreviewAsset ? PreviewAsset : this;
570 Объявляет — FSkeletalMeshRenderData* const RenderData = AssetToPreview->GetResourceForRendering();
571 Объявляет — const bool bHasRenderData = RenderData && RenderData->LODRenderData.Num() && RenderData->LODRenderData[0].GetTotalFaces();
575 Если (!bHasRenderData && AssetToPreview->HasValidClothSimulationModels())
577   Если (UChaosClothAssetBase* const SimPreview = CreateSimModelPreviewAsset( *AssetToPreview, Outer, Flags, FClothEngineTools::GetSimPreviewMaterial()))
580     Записывает в PreviewAsset значение CastChecked<UChaosOutfitAsset>(SimPreview)
584 Возвращает PreviewAsset
```

<a id="sym-119062"></a>

## UChaosOutfitAsset::FBuilder::BuildLod

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetBuilder.cpp, строка 14 · function

```
void UChaosOutfitAsset::FBuilder::BuildLod(FSkeletalMeshLODModel & LODModel,const FSkeletalMeshLODRenderData & SourceLODRenderData,const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 14–270

```
19 Объявляет — using namespace UE::Chaos::OutfitAsset;
21 Вызывает check(TargetPlatform)
23 Вызывает LODModel.Empty()
24 Записывает в LODModel.MaxImportVertex значение 0
25 Записывает в LODModel.NumTexCoords значение SourceLODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords()
26 Записывает в LODModel.NumVertices значение 0
28 Объявляет — const TArray<FSkelMeshRenderSection>& SourceSections = SourceLODRenderData.RenderSections;
29 Объявляет — const int32 NumSections = SourceSections.Num();
30 Если (NumSections == 0)
32   Завершает вызов без значения
36 Объявляет — const uint32 TotalVertices = SourceLODRenderData.GetNumVertices();
37 Объявляет — const FPositionVertexBuffer& PositionBuffer = SourceLODRenderData.StaticVertexBuffers.PositionVertexBuffer;
38 Объявляет — const FStaticMeshVertexBuffer& VertexBuffer = SourceLODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer;
39 Объявляет — const FColorVertexBuffer& ColorBuffer = SourceLODRenderData.StaticVertexBuffers.ColorVertexBuffer;
40 Объявляет — const FSkinWeightVertexBuffer& SkinWeightBuffer = SourceLODRenderData.SkinWeightVertexBuffer;
41 Если (TotalVertices == 0 || PositionBuffer.GetNumVertices() != TotalVertices || VertexBuffer.GetNumVertices() != TotalVertices || SkinWeightBuffer.GetNumVertices() != TotalVertices)
46   Вызывает UE_LOGF( LogChaosOutfitAsset, Warning, "OutfitAsset BuildLod: skipping LOD with inconsistent vertex buffers (Total=%u, Pos=%u, Vert=%u, Skin=%u).", TotalVertices, PositionBuffer.GetNumVertices(), VertexBuffer.GetNumVertices(), SkinWeightBuffer.GetNumVertices())
54   Завершает вызов без значения
58 Объявляет — const int32 MaxBoneInfluencesFromUnlimitedBoneInfluences = FGPUBaseSkinVertexFactory::GetUnlimitedBoneInfluences(TargetPlatform) ? MAX_TOTAL_INFLUENCES : EXTRA_BONE_INFLUENCES;
60 Объявляет — const int32 MaxBoneInfluencesFromPlatformProjectSettings = FGPUBaseSkinVertexFactory::GetBoneInfluenceLimitForAsset(0, TargetPlatform);
62 Объявляет — const int32 MaxNumInfluences = FMath::Min(MaxBoneInfluencesFromUnlimitedBoneInfluences, MaxBoneInfluencesFromPlatformProjectSettings);
65 Объявляет — TArray<uint32> SourceIndices = GetIndices(SourceLODRenderData.MultiSizeIndexContainer);
66 Если (SourceIndices.IsEmpty())
68   Вызывает UE_LOGF(LogChaosOutfitAsset, Warning, "OutfitAsset BuildLod: skipping LOD with empty index buffer.")
69   Завершает вызов без значения
73 Объявляет — const bool bSourceHasVertexColors = ColorBuffer.GetAllocatedSize() != 0 && ColorBuffer.GetNumVertices() == TotalVertices;
76 Объявляет — const uint32 NumTexCoords = VertexBuffer.GetNumTexCoords();
77 Объявляет — const uint32 SourceMaxBoneInfluences = SkinWeightBuffer.GetMaxBoneInfluences();
80 Вызывает LODModel.Sections.SetNum(NumSections)
82 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
84   Объявляет — const FSkelMeshRenderSection& SourceSection = SourceSections[SectionIndex];
85   Объявляет — FSkelMeshSection& OutSection = LODModel.Sections[SectionIndex];
87   Записывает в OutSection.OriginalDataSectionIndex значение SectionIndex
88   Записывает в OutSection.MaterialIndex значение SourceSection.MaterialIndex
89   Записывает в OutSection.NumTriangles значение SourceSection.NumTriangles
90   Записывает в OutSection.BaseIndex значение SourceSection.BaseIndex
91   Записывает в OutSection.BaseVertexIndex значение SourceSection.BaseVertexIndex
92   Записывает в OutSection.NumVertices значение SourceSection.NumVertices
93   Записывает в OutSection.bRecomputeTangent значение SourceSection.bRecomputeTangent
94   Записывает в OutSection.RecomputeTangentsVertexMaskChannel значение SourceSection.RecomputeTangentsVertexMaskChannel
95   Записывает в OutSection.bCastShadow значение SourceSection.bCastShadow
96   Записывает в OutSection.bVisibleInRayTracing значение SourceSection.bVisibleInRayTracing
97   Записывает в OutSection.bDisabled значение SourceSection.bDisabled
98   Записывает в OutSection.CorrespondClothAssetIndex значение SourceSection.CorrespondClothAssetIndex
99   Записывает в OutSection.ClothingData значение SourceSection.ClothingData
100   Записывает в OutSection.ClothMappingDataLODs значение SourceSection.ClothMappingDataLODs
103   Записывает в OutSection.BoneMap значение SourceSection.BoneMap
106   Объявляет — const uint32 SectionBaseVertex = SourceSection.BaseVertexIndex;
107   Объявляет — const int32 SectionNumVertices = SourceSection.NumVertices;
108   Вызывает OutSection.SoftVertices.SetNumUninitialized(SectionNumVertices)
110   Цикл — for (int32 VertexIndex = 0; VertexIndex < SectionNumVertices; ++VertexIndex)
112     Объявляет — const uint32 GlobalVertexIndex = SectionBaseVertex + VertexIndex;
113     Объявляет — FSoftSkinVertex& SoftVertex = OutSection.SoftVertices[VertexIndex];
116     Записывает в SoftVertex.Position значение PositionBuffer.VertexPosition(GlobalVertexIndex)
119     Объявляет — const FVector4f TangentX = VertexBuffer.VertexTangentX(GlobalVertexIndex);
120     Объявляет — const FVector4f TangentZ = VertexBuffer.VertexTangentZ(GlobalVertexIndex);
121     Записывает в SoftVertex.TangentX значение FVector3f(TangentX.X, TangentX.Y, TangentX.Z)
122     Записывает в SoftVertex.TangentZ значение TangentZ
124     Объявляет — const FVector3f TangentZVec(TangentZ.X, TangentZ.Y, TangentZ.Z);
125     Записывает в SoftVertex.TangentY значение FVector3f::CrossProduct(TangentZVec, SoftVertex.TangentX) * TangentZ.W
128     Вызывает FMemory::Memzero(SoftVertex.UVs, sizeof(SoftVertex.UVs))
129     Цикл — for (uint32 UVIndex = 0; UVIndex < FMath::Min(NumTexCoords, (uint32)MAX_TEXCOORDS); ++UVIndex)
131       Записывает в SoftVertex.UVs[UVIndex] значение VertexBuffer.GetVertexUV(GlobalVertexIndex, UVIndex)
135     Записывает в SoftVertex.Color значение bSourceHasVertexColors ? ColorBuffer.VertexColor(GlobalVertexIndex) : FColor::White
139     Объявляет — int32 NumNonZeroInfluences = 0;
140     Объявляет — const uint32 SourceInfluenceLoopLimit = FMath::Min(SourceMaxBoneInfluences, (uint32)MAX_TOTAL_INFLUENCES);
141     Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < SourceInfluenceLoopLimit; ++InfluenceIndex)
143       Объявляет — const uint16 BoneIndex = (uint16)SkinWeightBuffer.GetBoneIndex(GlobalVertexIndex, InfluenceIndex);
144       Объявляет — const uint16 BoneWeight = SkinWeightBuffer.GetBoneWeight(GlobalVertexIndex, InfluenceIndex);
145       Если (BoneWeight > 0)
147         Записывает в SoftVertex.InfluenceBones[NumNonZeroInfluences] значение BoneIndex
148         Записывает в SoftVertex.InfluenceWeights[NumNonZeroInfluences] значение BoneWeight
149         Операция — ++NumNonZeroInfluences
153     Цикл — for (int32 InfluenceIndex = NumNonZeroInfluences; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
155       Записывает в SoftVertex.InfluenceBones[InfluenceIndex] значение 0
156       Записывает в SoftVertex.InfluenceWeights[InfluenceIndex] значение 0
160     Если (NumNonZeroInfluences > MaxNumInfluences)
163       Объявляет — TArray<TPair<uint16, uint16>, TInlineAllocator<MAX_TOTAL_INFLUENCES>> SortedInfluences;
164       Вызывает SortedInfluences.Reserve(NumNonZeroInfluences)
165       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < NumNonZeroInfluences; ++InfluenceIndex)
167         Вызывает SortedInfluences.Emplace(SoftVertex.InfluenceWeights[InfluenceIndex], SoftVertex.InfluenceBones[InfluenceIndex])
169       Вызывает SortedInfluences.Sort( [](const TPair<uint16, uint16>& Left, const TPair<uint16, uint16>& Right) { return Left.Key > Right.Key; })
176       Объявляет — uint32 TotalWeight = 0;
177       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MaxNumInfluences; ++InfluenceIndex)
179         Записывает в SoftVertex.InfluenceBones[InfluenceIndex] значение SortedInfluences[InfluenceIndex].Value
180         Записывает в SoftVertex.InfluenceWeights[InfluenceIndex] значение SortedInfluences[InfluenceIndex].Key
181         Обновляет TotalWeight операцией += с SoftVertex.InfluenceWeights[InfluenceIndex]
183       Цикл — for (int32 InfluenceIndex = MaxNumInfluences; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
185         Записывает в SoftVertex.InfluenceBones[InfluenceIndex] значение 0
186         Записывает в SoftVertex.InfluenceWeights[InfluenceIndex] значение 0
189       Если (TotalWeight > 0 && TotalWeight != TNumericLimits<uint16>::Max())
191         Объявляет — const int32 WeightDiff = (int32)TNumericLimits<uint16>::Max() - (int32)TotalWeight;
192         Записывает в SoftVertex.InfluenceWeights[0] значение (uint16)FMath::Clamp( (int32)SoftVertex.InfluenceWeights[0] + WeightDiff, 0, (int32)TNumericLimits<uint16>::Max())
198   Вызывает OutSection.CalcMaxBoneInfluences()
199   Вызывает OutSection.CalcUse16BitBoneIndex()
202   Объявляет — const TArray<FSoftSkinVertex>& SoftVertices = OutSection.SoftVertices;
203   Операция — using FVertexProjectionPair = TPair<float, int32>;
204   Объявляет — TArray<FVertexProjectionPair> VertexProjectionPairs;
205   Вызывает VertexProjectionPairs.Reserve(SectionNumVertices)
210   Объявляет — constexpr float ProjectionCoefficientX = 0.30f;
211   Объявляет — constexpr float ProjectionCoefficientY = 0.33f;
212   Объявляет — constexpr float ProjectionCoefficientZ = 0.37f;
214   Цикл — for (int32 VertexIndex = 0; VertexIndex < SectionNumVertices; ++VertexIndex)
216     Объявляет — const FVector3f& Position = SoftVertices[VertexIndex].Position;
217     Объявляет — const float ProjectedValue = ProjectionCoefficientX * Position.X + ProjectionCoefficientY * Position.Y + ProjectionCoefficientZ * Position.Z;
221     Вызывает VertexProjectionPairs.Emplace(ProjectedValue, VertexIndex)
223   Вызывает VertexProjectionPairs.Sort( [](const FVertexProjectionPair& Left, const FVertexProjectionPair& Right) { return Left.Key < Right.Key; })
229   Цикл — for (int32 Index0 = 0; Index0 < VertexProjectionPairs.Num(); ++Index0)
231     Объявляет — const float ProjectedValue0 = VertexProjectionPairs[Index0].Key;
232     Объявляет — const int32 VertexIndex0 = VertexProjectionPairs[Index0].Value;
233     Объявляет — const FVector3f& Position0 = SoftVertices[VertexIndex0].Position;
235     Цикл — for (int32 Index1 = Index0 + 1; Index1 < VertexProjectionPairs.Num() && FMath::Abs(VertexProjectionPairs[Index1].Key - ProjectedValue0) <= UE_THRESH_POINTS_ARE_SAME; ++Index1)
239       Объявляет — const int32 VertexIndex1 = VertexProjectionPairs[Index1].Value;
240       Объявляет — const FVector3f& Position1 = SoftVertices[VertexIndex1].Position;
242       Если (PointsEqual(Position0, Position1))
244         Вызывает OutSection.OverlappingVertices.FindOrAdd(VertexIndex0).Add(VertexIndex1)
245         Вызывает OutSection.OverlappingVertices.FindOrAdd(VertexIndex1).Add(VertexIndex0)
250   Вызывает FSkelMeshSourceSectionUserData::GetSourceSectionUserData(LODModel.UserSectionsData, OutSection)
252   Обновляет LODModel.NumVertices операцией += с SectionNumVertices
256 Записывает в LODModel.IndexBuffer значение MoveTemp(SourceIndices)
259 Вызывает LODModel.MeshToImportVertexMap.SetNumUninitialized(TotalVertices)
260 Цикл — for (uint32 VertexIndex = 0; VertexIndex < TotalVertices; ++VertexIndex)
262   Записывает в LODModel.MeshToImportVertexMap[VertexIndex] значение VertexIndex
264 Записывает в LODModel.MaxImportVertex значение (TotalVertices > 0) ? (int32)(TotalVertices - 1) : 0
265 Записывает в LODModel.NumTexCoords значение FMath::Max(LODModel.NumTexCoords, 1u)
268 Записывает в LODModel.ActiveBoneIndices значение SourceLODRenderData.ActiveBoneIndices
269 Записывает в LODModel.RequiredBones значение SourceLODRenderData.RequiredBones
```

<a id="sym-119063"></a>

## UChaosOutfitAsset::FBuilder::BuildLod::__anon84907df10102

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetBuilder.cpp, строка 171 · function

```
UChaosOutfitAsset::FBuilder::BuildLod::__anon84907df10102(const TPair<uint16, uint16>& Left, const TPair<uint16, uint16>& Right)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — []
172 Возвращает Left.Key > Right.Key
```

<a id="sym-119064"></a>

## UChaosOutfitAsset::FBuilder::BuildLod::__anon84907df10202

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetBuilder.cpp, строка 225 · function

```
UChaosOutfitAsset::FBuilder::BuildLod::__anon84907df10202(const FVertexProjectionPair& Left, const FVertexProjectionPair& Right)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — []
226 Возвращает Left.Key < Right.Key
```

<a id="sym-119065"></a>

## UChaosOutfitAsset::FBuilder::BuildLod

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetBuilder.h, строка 20 · prototype

```
void UChaosOutfitAsset::FBuilder::BuildLod(FSkeletalMeshLODModel & OutLODModel,const FSkeletalMeshLODRenderData & SourceLODRenderData,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0120.md#sym-119062)

Комментарий исходника

```
Convert one LOD of merged render data into an FSkeletalMeshLODModel for the specified target platform.
```

<a id="sym-119066"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosOutfitAsset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-119067"></a>

## UE::Chaos::OutfitAsset::MergeBoneToSkeleton

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 14 · function

```
int32 UE::Chaos::OutfitAsset::MergeBoneToSkeleton(const int32 BoneIndex,const FReferenceSkeleton & InSkeleton,FReferenceSkeleton & InOutSkeleton)
```

AST · строки 14–70

```
16 Объявляет — const FName BoneName = InSkeleton.GetBoneName(BoneIndex);
17 Объявляет — const int32 ParentBoneIndex = InSkeleton.GetParentIndex(BoneIndex);
18 Объявляет — const int32 ExistingBoneIndex = InOutSkeleton.FindBoneIndex(BoneName);
20 Если (ParentBoneIndex == INDEX_NONE)
22   Объявляет — constexpr int32 RootBoneIndex = 0;
23   Объявляет — const FName ExistingRootBoneName = InOutSkeleton.GetBoneName(RootBoneIndex);
25   Если (ExistingBoneIndex != INDEX_NONE)
27     Вызывает UE_CLOGF(ExistingRootBoneName != BoneName, // Warn if this bone is not the root in the existing hierarchy LogChaos, Warning, "Root bone [%ls] is no longer root bone in the merged hierarchy.", *BoneName.ToString())
30     Возвращает ExistingBoneIndex
32   Иначе
34     Объявляет — FReferenceSkeletonModifier ReferenceSkeletonModifier(InOutSkeleton, nullptr);
35     Вызывает ReferenceSkeletonModifier.Rename(ExistingRootBoneName, BoneName)
37     Вызывает UE_LOGF(LogChaos, Display, "Root bone name updated from [%ls] to [%ls].", *ExistingRootBoneName.ToString(), *BoneName.ToString())
39     Возвращает RootBoneIndex
42 Иначе
44   Объявляет — const FName ParentBoneName = InSkeleton.GetBoneName(ParentBoneIndex);
45   Объявляет — const int32 ExistingParentBoneIndex = InOutSkeleton.FindBoneIndex(ParentBoneName);
46   Вызывает checkf(ExistingParentBoneIndex != INDEX_NONE, TEXT("Parent bones must always be merged first before their children."))
48   Если (ExistingBoneIndex != INDEX_NONE)
50     Вызывает UE_CLOG(ExistingParentBoneIndex != InOutSkeleton.GetParentIndex(ExistingBoneIndex), // Warn if the found bone parent's position doesn't match the original parent bone name's position LogChaos, Warning, TEXT("Bone [%s] has already been merged to an Outfit but with a different hierarchy for its parent [%s]."), *BoneName.ToString(), *ParentBoneName.ToString())
53     Возвращает ExistingBoneIndex
55   Иначе
57     Объявляет — FReferenceSkeletonModifier ReferenceSkeletonModifier(InOutSkeleton, nullptr);
59     Объявляет — FMeshBoneInfo MeshBoneInfo;
60     Ветка препроцессора — #if WITH_EDITORONLY_DATA
61       Записывает в MeshBoneInfo.ExportName значение BoneName.ToString()
63     Записывает в MeshBoneInfo.Name значение BoneName
64     Записывает в MeshBoneInfo.ParentIndex значение ExistingParentBoneIndex
65     Вызывает ReferenceSkeletonModifier.Add(MeshBoneInfo, InSkeleton.GetRefBonePose()[BoneIndex])
67     Возвращает ReferenceSkeletonModifier.FindBoneIndex(BoneName)
```

<a id="sym-119068"></a>

## UE::Chaos::OutfitAsset::GetChildren

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 72 · function

```
TArray<int32> UE::Chaos::OutfitAsset::GetChildren(const TArray<FMeshBoneInfo> & MeshBoneInfos,const int32 ParentIndex)
```

AST · строки 72–84

```
74 Объявляет — TArray<int32> Children;
75 Цикл — for (int32 Index = 0; Index < MeshBoneInfos.Num(); ++Index)
77   Объявляет — const FMeshBoneInfo& MeshBoneInfo = MeshBoneInfos[Index];
78   Если (MeshBoneInfo.ParentIndex == ParentIndex)
80     Вызывает Children.Emplace(Index)
83 Возвращает Children
```

<a id="sym-119069"></a>

## UE::Chaos::OutfitAsset::LogHierarchy

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 86 · function

```
void UE::Chaos::OutfitAsset::LogHierarchy(const TArray<FMeshBoneInfo> & MeshBoneInfos,const int32 ParentIndex,int32 Indent)
```

AST · строки 86–108

```
88 Объявляет — auto MakeIndentString = [](const int32 Indent) -> FString { FString IndentString; for (int32 Index = 0; Index < Indent; ++Index) { IndentString += TEXT("   "); } return IndentString; };
98 Объявляет — const FString IndentString = MakeIndentString(Indent);
100 Перебор — for (const int32 ChildIndex : GetChildren(MeshBoneInfos, ParentIndex))
102   Объявляет — const FString IndentedName = IndentString + MeshBoneInfos[ChildIndex].Name.ToString();
104   Вызывает UE_LOGF(LogChaos, VeryVerbose, "%d - %ls", ChildIndex, *IndentedName)
106   Вызывает LogHierarchy(MeshBoneInfos, ChildIndex, Indent + 1)
```

<a id="sym-119070"></a>

## UE::Chaos::OutfitAsset::LogHierarchy::__anon0ac69d5e0102

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 89 · function

```
FString UE::Chaos::OutfitAsset::LogHierarchy::__anon0ac69d5e0102(const int32 Indent)
```

Лямбда AST · строки 89–96

```
88 Захват лямбды — []
90 Объявляет — FString IndentString;
91 Цикл — for (int32 Index = 0; Index < Indent; ++Index)
93   Обновляет IndentString операцией += с TEXT("   ")
95 Возвращает IndentString
```

<a id="sym-119071"></a>

## UE::Chaos::OutfitAsset::MergeSkeletons

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 110 · function

```
void UE::Chaos::OutfitAsset::MergeSkeletons(const FReferenceSkeleton & InSkeleton,FReferenceSkeleton & InOutSkeleton,TArray<int32> & OutBoneMap)
```

AST · строки 110–151

```
112 Объявляет — const int32 NumBones = InSkeleton.GetNum();
114 Вызывает OutBoneMap.SetNumZeroed(NumBones)
116 Объявляет — TBitArray BonesToProcess(true, NumBones);
118 Цикл — for (;;)
121   Объявляет — int32 BoneIndex = BonesToProcess.Find(true);
122   Если (BoneIndex == INDEX_NONE)
124     Выходит из ближайшего цикла или switch — break;
128   Цикл — for (int32 ParentBoneIndex = InSkeleton.GetParentIndex(BoneIndex); ParentBoneIndex != INDEX_NONE && BonesToProcess[ParentBoneIndex]; ParentBoneIndex = InSkeleton.GetParentIndex(ParentBoneIndex))
132     Записывает в BoneIndex значение ParentBoneIndex
136   Объявляет — const int32 NewBoneIndex = MergeBoneToSkeleton(BoneIndex, InSkeleton, InOutSkeleton);
137   Записывает в OutBoneMap[BoneIndex] значение NewBoneIndex
140   Записывает в BonesToProcess[BoneIndex] значение false
143 Вызывает UE_LOGF(LogChaos, VeryVerbose, "-------- Outfit Reference Skeleton Merging --------")
144 Вызывает LogHierarchy(InOutSkeleton.GetRefBoneInfo())
145 Вызывает UE_LOGF(LogChaos, VeryVerbose, "---------------------------------------------------")
146 Цикл — for (int32 Index = 0; Index < OutBoneMap.Num(); ++Index)
148   Вызывает UE_LOGF(LogChaos, VeryVerbose, "%d -> %d", Index, OutBoneMap[Index])
150 Вызывает UE_LOGF(LogChaos, VeryVerbose, "---------------------------------------------------")
```

<a id="sym-119072"></a>

## UE::Chaos::OutfitAsset::GetIndices

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 153 · function

```
TArray<uint32> UE::Chaos::OutfitAsset::GetIndices(const FMultiSizeIndexContainer & MultiSizeIndexContainer,int32 VertexOffset)
```

AST · строки 153–168

```
155 Объявляет — TArray<uint32> IndexBuffer;
156 Если (MultiSizeIndexContainer.IsIndexBufferValid())
158   Вызывает MultiSizeIndexContainer.GetIndexBuffer(IndexBuffer)
159   Если (VertexOffset)
161     Перебор — for (uint32& Index : IndexBuffer)
163       Обновляет Index операцией += с VertexOffset
167 Возвращает IndexBuffer
```

<a id="sym-119073"></a>

## UE::Chaos::OutfitAsset::GetPositions

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 170 · function

```
TArray<FVector3f> UE::Chaos::OutfitAsset::GetPositions(const FPositionVertexBuffer & PositionVertexBuffer)
```

AST · строки 170–180

```
172 Объявляет — const uint32 NumVertices = PositionVertexBuffer.GetNumVertices();
173 Объявляет — TArray<FVector3f> Positions;
174 Вызывает Positions.SetNumUninitialized(NumVertices)
175 Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
177   Записывает в Positions[VertexIndex] значение PositionVertexBuffer.VertexPosition(VertexIndex)
179 Возвращает Positions
```

<a id="sym-119074"></a>

## UE::Chaos::OutfitAsset::GetTangents

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 182 · function

```
TArray<FVector4f> UE::Chaos::OutfitAsset::GetTangents(const FStaticMeshVertexBuffer & StaticMeshVertexBuffer,int Axis)
```

AST · строки 182–198

```
184 Объявляет — const uint32 NumVertices = StaticMeshVertexBuffer.GetNumVertices();
185 Объявляет — TArray<FVector4f> Tangents;
186 Вызывает Tangents.SetNumUninitialized(NumVertices)
187 Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
189   Выбор ветви — switch (Axis)
191     Ветка default
191       Вызывает checkNoEntry()
192     Ветка 0
192       Записывает в Tangents[VertexIndex] значение StaticMeshVertexBuffer.VertexTangentX(VertexIndex)
192       Выходит из ближайшего цикла или switch — break;
193     Ветка 1
193       Записывает в Tangents[VertexIndex] значение StaticMeshVertexBuffer.VertexTangentY(VertexIndex)
193       Выходит из ближайшего цикла или switch — break;
194     Ветка 2
194       Записывает в Tangents[VertexIndex] значение StaticMeshVertexBuffer.VertexTangentZ(VertexIndex)
194       Выходит из ближайшего цикла или switch — break;
197 Возвращает Tangents
```

<a id="sym-119075"></a>

## UE::Chaos::OutfitAsset::GetVertexUVs

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 200 · function

```
TArray<FVector2f> UE::Chaos::OutfitAsset::GetVertexUVs(const FStaticMeshVertexBuffer & StaticMeshVertexBuffer,const uint32 MaxTexCoords)
```

AST · строки 200–221

```
202 Объявляет — const uint32 NumVertices = StaticMeshVertexBuffer.GetNumVertices();
203 Объявляет — const uint32 NumTexCoords = StaticMeshVertexBuffer.GetNumTexCoords();
204 Вызывает check(NumTexCoords <= MaxTexCoords)
206 Объявляет — TArray<FVector2f> VertexUVs;
207 Вызывает VertexUVs.SetNumUninitialized(NumVertices * MaxTexCoords)
209 Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
211   Цикл — for (uint32 UVIndex = 0; UVIndex < NumTexCoords; ++UVIndex)
213     Записывает в VertexUVs[VertexIndex * MaxTexCoords + UVIndex] значение StaticMeshVertexBuffer.GetVertexUV(VertexIndex, UVIndex)
215   Цикл — for (uint32 UVIndex = NumTexCoords; UVIndex < MaxTexCoords; ++UVIndex)
217     Записывает в VertexUVs[VertexIndex * MaxTexCoords + UVIndex] значение FVector2f::ZeroVector
220 Возвращает VertexUVs
```

<a id="sym-119076"></a>

## UE::Chaos::OutfitAsset::GetSkinWeights

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 223 · function

```
TArray<FSkinWeightInfo> UE::Chaos::OutfitAsset::GetSkinWeights(const FSkinWeightVertexBuffer & SkinWeightVertexBuffer,const bool bUse16BitBoneWeight,const TArray<int32> * const BoneMap)
```

AST · строки 223–271

```
225 Вызывает checkf(SkinWeightVertexBuffer.Use16BitBoneWeight() || !bUse16BitBoneWeight, TEXT("Weights can only be read from 8bit to 8bit, or 8bit to 16bit, but not 16bit to 8bit."))
226 Объявляет — const bool bRenormalizeTo16BitBoneWeight = bUse16BitBoneWeight && !SkinWeightVertexBuffer.Use16BitBoneWeight();
227 Объявляет — const uint32 MaxBoneInfluences = SkinWeightVertexBuffer.GetMaxBoneInfluences();
228 Объявляет — const uint32 NumVertices = SkinWeightVertexBuffer.GetNumVertices();
229 Объявляет — TArray<FSkinWeightInfo> SkinWeights;
230 Вызывает SkinWeights.SetNumUninitialized(NumVertices)
231 Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
233   Объявляет — FSkinWeightInfo& SkinWeight = SkinWeights[VertexIndex];
234   Если (!bRenormalizeTo16BitBoneWeight)
236     Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; ++InfluenceIndex)
238       Записывает в SkinWeight.InfluenceBones[InfluenceIndex] значение SkinWeightVertexBuffer.GetBoneIndex(VertexIndex, InfluenceIndex)
239       Записывает в SkinWeight.InfluenceWeights[InfluenceIndex] значение SkinWeightVertexBuffer.GetBoneWeight(VertexIndex, InfluenceIndex)
242   Иначе
244     Объявляет — uint16 TotalInfluenceWeight = 0;
245     Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; ++InfluenceIndex)
247       Записывает в SkinWeight.InfluenceBones[InfluenceIndex] значение SkinWeightVertexBuffer.GetBoneIndex(VertexIndex, InfluenceIndex) << 8
248       Записывает в SkinWeight.InfluenceWeights[InfluenceIndex] значение SkinWeightVertexBuffer.GetBoneWeight(VertexIndex, InfluenceIndex)
249       Обновляет TotalInfluenceWeight операцией += с SkinWeight.InfluenceWeights[InfluenceIndex]
251     Обновляет SkinWeight.InfluenceWeights[0] операцией += с TNumericLimits<uint16>::Max() - TotalInfluenceWeight
254   Цикл — for (uint32 InfluenceIndex = MaxBoneInfluences; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
256     Записывает в SkinWeight.InfluenceBones[InfluenceIndex] значение 0
257     Записывает в SkinWeight.InfluenceWeights[InfluenceIndex] значение 0
260 Если (BoneMap)
262   Перебор — for (FSkinWeightInfo& SkinWeight : SkinWeights)
264     Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; ++InfluenceIndex)
266       Записывает в SkinWeight.InfluenceBones[InfluenceIndex] значение (*BoneMap)[SkinWeight.InfluenceBones[InfluenceIndex]]
270 Возвращает SkinWeights
```

<a id="sym-119077"></a>

## UE::Chaos::OutfitAsset::GetVertexColors

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 273 · function

```
TArray<FColor> UE::Chaos::OutfitAsset::GetVertexColors(const FStaticMeshVertexBuffers & StaticMeshVertexBuffers)
```

AST · строки 273–296

```
275 Объявляет — const uint32 NumVertices = StaticMeshVertexBuffers.PositionVertexBuffer.GetNumVertices();
276 Объявляет — const FColorVertexBuffer& ColorVertexBuffer = StaticMeshVertexBuffers.ColorVertexBuffer;
277 Объявляет — TArray<FColor> VertexColors;
278 Вызывает VertexColors.SetNumUninitialized(NumVertices)
279 Объявляет — const bool bHasVertexColors = ColorVertexBuffer.GetAllocatedSize() != 0;
280 Если (bHasVertexColors)
282   Вызывает check(ColorVertexBuffer.GetNumVertices() == NumVertices)
283   Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
285     Записывает в VertexColors[VertexIndex] значение ColorVertexBuffer.VertexColor(VertexIndex)
288 Иначе
290   Перебор — for (FColor& VertexColor : VertexColors)
292     Записывает в VertexColor значение FColor::White
295 Возвращает VertexColors
```

<a id="sym-119078"></a>

## UE::Chaos::OutfitAsset::GetClothMappingData

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 298 · function

```
TArray<FMeshToMeshVertData> UE::Chaos::OutfitAsset::GetClothMappingData(const TArray<FSkelMeshRenderSection> & RenderSections,const TArray<FGuid> * AssetGuids)
```

AST · строки 298–328

```
300 Объявляет — TArray<FMeshToMeshVertData> MappingData;
301 Объявляет — int32 NumMappingData = 0;
302 Перебор — for (const FSkelMeshRenderSection& RenderSection : RenderSections)
304   Если (!AssetGuids || !RenderSection.ClothingData.AssetGuid.IsValid() || AssetGuids->Find(RenderSection.ClothingData.AssetGuid) != INDEX_NONE)
308     Перебор — for (const TArray<FMeshToMeshVertData>& ClothMappingDataLOD : RenderSection.ClothMappingDataLODs)
310       Обновляет NumMappingData операцией += с ClothMappingDataLOD.Num()
314 Вызывает MappingData.Reserve(NumMappingData)
315 Перебор — for (const FSkelMeshRenderSection& RenderSection : RenderSections)
317   Если (!AssetGuids || !RenderSection.ClothingData.AssetGuid.IsValid() || AssetGuids->Find(RenderSection.ClothingData.AssetGuid) != INDEX_NONE)
321     Перебор — for (const TArray<FMeshToMeshVertData>& ClothMappingDataLOD : RenderSection.ClothMappingDataLODs)
323       Вызывает MappingData.Append(ClothMappingDataLOD)
327 Возвращает MappingData
```

<a id="sym-119079"></a>

## UE::Chaos::OutfitAsset::GetClothBufferIndexMappings

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 330 · function

```
TArray<FClothBufferIndexMapping> UE::Chaos::OutfitAsset::GetClothBufferIndexMappings(const FSkeletalMeshVertexClothBuffer & ClothVertexBuffer,const TArray<FSkelMeshRenderSection> & RenderSections,const int32 VertexOffset,const TArray<FGuid> * AssetGuids)
```

AST · строки 330–371

```
336 Объявляет — int32 NumRenderSections = 0;
337 Перебор — for (const FSkelMeshRenderSection& RenderSection : RenderSections)
339   Если (!AssetGuids || !RenderSection.ClothingData.AssetGuid.IsValid() || AssetGuids->Find(RenderSection.ClothingData.AssetGuid) != INDEX_NONE)
343     Операция — ++NumRenderSections
347 Объявляет — TArray<FClothBufferIndexMapping> ClothBufferIndexMappings;
348 Если (!ClothVertexBuffer.GetClothIndexMapping().Num())
351   Вызывает ClothBufferIndexMappings.SetNumZeroed(NumRenderSections)
353 Иначе
356   Цикл — for (int32 SectionIndex = 0; SectionIndex < RenderSections.Num(); ++SectionIndex)
358     Объявляет — const FSkelMeshRenderSection& RenderSection = RenderSections[SectionIndex];
359     Если (!AssetGuids || !RenderSection.ClothingData.AssetGuid.IsValid() || AssetGuids->Find(RenderSection.ClothingData.AssetGuid) != INDEX_NONE)
363       Объявляет — FClothBufferIndexMapping& ClothBufferIndexMapping = ClothBufferIndexMappings.Add_GetRef(ClothVertexBuffer.GetClothIndexMapping()[SectionIndex]);
364       Обновляет ClothBufferIndexMapping.BaseVertexIndex операцией += с VertexOffset
365       Обновляет ClothBufferIndexMapping.MappingOffset операцией += с VertexOffset
370 Возвращает ClothBufferIndexMappings
```

<a id="sym-119080"></a>

## UE::Chaos::OutfitAsset::MergeBones

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/OutfitAssetUtility.cpp, строка 373 · function

```
void UE::Chaos::OutfitAsset::MergeBones(const FReferenceSkeleton & ReferenceSkeleton,const TArray<int32> & BoneMap,const TArray<FBoneIndexType> & BoneIndices,TArray<FBoneIndexType> & OutBoneIndices)
```

AST · строки 373–382

```
375 Вызывает OutBoneIndices.Reserve(OutBoneIndices.Num() + BoneIndices.Num())
376 Перебор — for (const uint16 BoneIndex : BoneIndices)
378   Вызывает OutBoneIndices.AddUnique(BoneMap[BoneIndex])
380 Вызывает ReferenceSkeleton.EnsureParentsExistAndSort(OutBoneIndices)
381 Вызывает OutBoneIndices.Shrink()
```

<a id="sym-119081"></a>

## FChaosSizedOutfitSource::GetBodySizeName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/SizedOutfitSource.cpp, строка 7 · function

```
FString FChaosSizedOutfitSource::GetBodySizeName() const
```

AST · строки 7–28

```
9 Объявляет — FString BodySizeName = SizeName;
10 Если (BodySizeName.IsEmpty())
13   Если (const TObjectPtr<const USkeletalMesh>* const SkeletalMesh = SourceBodyParts.FindByPredicate( [](const TObjectPtr<const USkeletalMesh>& SourceBodyPart) -> bool { return !!SourceBodyPart; }))
19     Записывает в BodySizeName значение SkeletalMesh->GetName()
21   Иначе
21     Если (SourceAsset && SourceAsset->GetNumClothSimulationModels())
24       Записывает в BodySizeName значение UE::Chaos::OutfitAsset::DefaultBodySize.ToString()
27 Возвращает BodySizeName
```

<a id="sym-119082"></a>

## FChaosSizedOutfitSource::GetBodySizeName::__anondd3bc27a0102

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/SizedOutfitSource.cpp, строка 15 · function

```
bool FChaosSizedOutfitSource::GetBodySizeName::__anondd3bc27a0102(const TObjectPtr<const USkeletalMesh>& SourceBodyPart)
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — []
16 Возвращает !!SourceBodyPart
```

<a id="sym-119083"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 37 · prototype

```
UE_API UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade(const TSharedRef<const FManagedArrayCollection> & InManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0119.md#sym-118968)

<a id="sym-119084"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 38 · prototype

```
UE_API UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade(const FManagedArrayCollection & InManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0119.md#sym-118969)

<a id="sym-119085"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 40 · prototype

```
UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade()
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-119086"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 41 · prototype

```
UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade(const FCollectionOutfitConstFacade &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-119087"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::operator =

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 42 · prototype

```
FCollectionOutfitConstFacade & UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::operator =(const FCollectionOutfitConstFacade &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-119088"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 43 · prototype

```
UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade(FCollectionOutfitConstFacade &&)
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-119089"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::operator =

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 44 · prototype

```
FCollectionOutfitConstFacade & UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::operator =(FCollectionOutfitConstFacade &&)
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-119090"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::~FCollectionOutfitConstFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 45 · prototype

```
UE_API UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::~FCollectionOutfitConstFacade()
```

[Разбор связанной реализации](symbols-0119.md#sym-118970)

<a id="sym-119091"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::IsValid

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 48 · prototype

```
UE_API bool UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::IsValid() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118971)

Комментарий исходника

```
Return whether the facade is defined on the collection.
```

<a id="sym-119092"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitGuids

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 51 · prototype

```
UE_API TArray<FGuid> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitGuids() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118972)

Комментарий исходника

```
Return the sized outfits GUID, one per sized outfit which can contain different sized outfits.
```

<a id="sym-119093"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::HasValidBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 54 · prototype

```
UE_API bool UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::HasValidBodySize(bool bBodyPartMustExist=false,bool bMeasurementsMustExist=false,bool bInterpolationDataMustExist=false) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118973)

Комментарий исходника

```
Return whether this outfit has at least one valid body size. Definition of valid depends on the passed arguments.
```

<a id="sym-119094"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodyPartsSkeletalMeshPaths

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 57 · prototype

```
UE_API TArray<FSoftObjectPath> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodyPartsSkeletalMeshPaths() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118976)

Комментарий исходника

```
Return all unique body part skeletal meshes used by this outfit.
```

<a id="sym-119095"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodyPartsSkeletalMeshes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 59 · prototype

```
UE_API TArray<FString> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodyPartsSkeletalMeshes() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118977)

<a id="sym-119096"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodySizes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 62 · prototype

```
UE_API TArray<int32> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodySizes(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118978)

Комментарий исходника

```
Return the body size available for the specified outfit GUID.
```

<a id="sym-119097"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 65 · prototype

```
UE_API const FString & UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitName(const FGuid & Guid,const int32 BodySize) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118979)

Комментарий исходника

```
Return the name of the original asset making up the specified outfit body size.
```

<a id="sym-119098"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitPiecesGuids

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 68 · prototype

```
UE_API TConstArrayView<FGuid> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitPiecesGuids() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118980)

Комментарий исходника

```
Return all outfit pieces asset GUIDs.
```

<a id="sym-119099"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitPieces

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 71 · prototype

```
UE_API TMap<FGuid,FString> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitPieces(const FGuid & Guid,const int32 BodySize) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118981)

Комментарий исходника

```
Return the outfit pieces making up the specified outfit body size.
```

<a id="sym-119100"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetNumBodySizes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 74 · prototype

```
UE_API int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetNumBodySizes() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118983)

Комментарий исходника

```
Return the number of body sizes.
```

<a id="sym-119101"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::HasBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 77 · function

```
bool UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::HasBodySize(const FString & Name) const
```

AST · строки 77–80

```
79 Возвращает FindBodySize(Name) != INDEX_NONE
```

<a id="sym-119102"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 83 · prototype

```
UE_API int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindBodySize(const FString & Name) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118984)

Комментарий исходника

```
Return the body size index for the specified name, or INDEX_NONE if it doesn't exist in this outfit.
```

<a id="sym-119103"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindClosestBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 86 · prototype

```
UE_API int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindClosestBodySize(const TMap<FString,float> & Measurements) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118985)

Комментарий исходника

```
Return the closest size to the specified measurements, or INDEX_NONE if this outfit has no sizes or the measurements are incomplete.
```

<a id="sym-119104"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindClosestBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 89 · prototype

```
UE_API int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindClosestBodySize(const USkeletalMesh & BodyPart) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118986)

Комментарий исходника

```
Return the closest size to the specified body, or INDEX_NONE if this outfit has no sizes or the body has no measurement data.
```

<a id="sym-119105"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 92 · prototype

```
UE_API const FString & UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeName(const int32 BodySize) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118987)

Комментарий исходника

```
Return the specified body size name which is unique.
```

<a id="sym-119106"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartsSkeletalMeshPaths

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 95 · prototype

```
UE_API TConstArrayView<FSoftObjectPath> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartsSkeletalMeshPaths(const int32 BodySize) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118988)

Комментарий исходника

```
Return the body part skeletal meshes path name for the specified body size.
```

<a id="sym-119107"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartsSkeletalMeshes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 97 · function

```
TConstArrayView<FString> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartsSkeletalMeshes(const int32 BodySize) const
```

AST · строки 97–100

```
99 Возвращает TConstArrayView<FString>()
```

<a id="sym-119108"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartOffset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 103 · prototype

```
UE_API int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartOffset(const int32 BodySize) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118989)

Комментарий исходника

```
Return the body size body part offset (to index into the global body part array). Returns INDEX_NONE if BodySize is invalid.
```

<a id="sym-119109"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartCount

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 106 · prototype

```
UE_API int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartCount(const int32 BodySize) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118990)

Комментарий исходника

```
Return the body size body part count. Returns 0 if BodySize is invalid.
```

<a id="sym-119110"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeInterpolationData

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 109 · prototype

```
UE_API FRBFInterpolationDataWrapper UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeInterpolationData(const int32 BodySize) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118991)

Комментарий исходника

```
Return  for the specified body size.
```

<a id="sym-119111"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeMeasurements

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 112 · prototype

```
UE_API TMap<FString,float> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeMeasurements(const int32 BodySize) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118992)

Комментарий исходника

```
Return the body measurements stored for this specified body size.
```

<a id="sym-119112"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitCollection

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 116 · function

```
const Private::FOutfitCollection * UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitCollection() const
```

Возвращает результат OutfitCollection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает OutfitCollection.Get()
```

<a id="sym-119113"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 129 · prototype

```
UE_API UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade(const TSharedRef<FManagedArrayCollection> & InManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0119.md#sym-118993)

<a id="sym-119114"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 130 · prototype

```
UE_API UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade(FManagedArrayCollection & InManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0119.md#sym-118994)

<a id="sym-119115"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 132 · prototype

```
UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade()
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-119116"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 133 · prototype

```
UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade(const FCollectionOutfitFacade &)
```

Явное объявление · строки 133–133

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-119117"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::operator =

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 134 · prototype

```
FCollectionOutfitFacade & UE::Chaos::OutfitAsset::FCollectionOutfitFacade::operator =(const FCollectionOutfitFacade &)
```

Явное объявление · строки 134–134

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-119118"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 135 · prototype

```
UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade(FCollectionOutfitFacade &&)
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-119119"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::operator =

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 136 · prototype

```
FCollectionOutfitFacade & UE::Chaos::OutfitAsset::FCollectionOutfitFacade::operator =(FCollectionOutfitFacade &&)
```

Явное объявление · строки 136–136

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-119120"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::~FCollectionOutfitFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 137 · prototype

```
UE_API UE::Chaos::OutfitAsset::FCollectionOutfitFacade::~FCollectionOutfitFacade()
```

[Разбор связанной реализации](symbols-0119.md#sym-118996)

<a id="sym-119121"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::PostSerialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 140 · prototype

```
UE_API void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0119.md#sym-118995)

Комментарий исходника

```
Do post-serialization fixups
```

<a id="sym-119122"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::DefineSchema

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 143 · prototype

```
UE_API void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-0119.md#sym-118997)

Комментарий исходника

```
Add the Selection attributes to the underlying collection.
```

<a id="sym-119123"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::Reset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 146 · prototype

```
UE_API void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::Reset()
```

[Разбор связанной реализации](symbols-0119.md#sym-118998)

Комментарий исходника

```
Remove all outfit and size information from this collection.
```

<a id="sym-119124"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 152 · prototype

```
UE_API int32 UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddBodySize(const FString & Name,const TConstArrayView<FSoftObjectPath> BodyPartsSkeletalMeshes,const TMap<FString,float> & Measurements,const FRBFInterpolationDataWrapper & InterpolationData)
```

[Разбор связанной реализации](symbols-0119.md#sym-118999)

Комментарий исходника

```
Add a new body size and returns its index.
Any pre-existing sizes data will be replaced.
```

<a id="sym-119125"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 158 · prototype

```
UE_API int32 UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddBodySize(const FString & Name,const TConstArrayView<FString> BodyPartsSkeletalMeshes,const TMap<FString,float> & Measurements,const FRBFInterpolationDataWrapper & InterpolationData)
```

[Разбор связанной реализации](symbols-0119.md#sym-119000)

<a id="sym-119126"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FindOrAddBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 165 · function

```
int32 UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FindOrAddBodySize(const FString & Name)
```

AST · строки 165–170

```
167 Объявляет — const int32 BodySize = FindBodySize(Name);
169 Возвращает BodySize != INDEX_NONE ? BodySize : AddBodySize(Name, TConstArrayView<FSoftObjectPath>(), {}, {})
```

<a id="sym-119127"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddOutfit

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 176 · prototype

```
UE_API void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddOutfit(const FGuid & Guid,const int32 BodySize,const UChaosClothAssetBase & ClothAssetBase)
```

[Разбор связанной реализации](symbols-0120.md#sym-119003)

Комментарий исходника

```
Add a new sized outfit under the specified outfit GUID.
Any pre-existing sizes data will be replaced.
```

<a id="sym-119128"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::Append

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 187 · prototype

```
UE_API void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::Append(const FCollectionOutfitConstFacade & Other,int32 SelectedBodySize=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0120.md#sym-119004)

Комментарий исходника

```
Append an existing outfit facade to this collection.
Any pre-existing sizes data will be replaced.
@param Other The source outfit collection to get the data from.
@param SelectedBodySize The body size of the source outfit to append, or INDEX_NONE to append all sizes.
```

<a id="sym-119129"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::Append

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 193 · function

```
void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::Append(const FManagedArrayCollection & InManagedArrayCollection)
```

AST · строки 193–197

```
195 Объявляет — FCollectionOutfitConstFacade Other(InManagedArrayCollection);
196 Вызывает Append(Other)
```

<a id="sym-119130"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddOutfit

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 200 · prototype

```
void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddOutfit(const FGuid & Guid,const int32 BodySize,const FString & Name,const TMap<FGuid,FString> & Pieces)
```

[Разбор связанной реализации](symbols-0120.md#sym-119001)

<a id="sym-119131"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::GetOutfitCollection

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/CollectionOutfitFacade.h, строка 206 · function

```
Private::FOutfitCollection * UE::Chaos::OutfitAsset::FCollectionOutfitFacade::GetOutfitCollection()
```

AST · строки 206–206

```
206 Возвращает const_cast<Private::FOutfitCollection*>(OutfitCollection.Get())
```

<a id="sym-119132"></a>

## FChaosOutfitPiece::FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 42 · prototype

```
UE_API FChaosOutfitPiece::FChaosOutfitPiece()
```

[Разбор связанной реализации](symbols-0120.md#sym-119017)

<a id="sym-119133"></a>

## FChaosOutfitPiece::~FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 43 · prototype

```
UE_API FChaosOutfitPiece::~FChaosOutfitPiece()
```

[Разбор связанной реализации](symbols-0120.md#sym-119018)

<a id="sym-119134"></a>

## FChaosOutfitPiece::FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 44 · prototype

```
UE_API FChaosOutfitPiece::FChaosOutfitPiece(FName InName,FGuid InAssetGuid,const UPhysicsAsset * InPhysicsAsset,const FChaosClothSimulationModel & InClothSimulationModel,const TArray<TSharedRef<const FManagedArrayCollection>> & InCollections)
```

[Разбор связанной реализации](symbols-0120.md#sym-119019)

<a id="sym-119135"></a>

## FChaosOutfitPiece::FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 51 · prototype

```
UE_API FChaosOutfitPiece::FChaosOutfitPiece(const UChaosClothAssetBase & ClothAssetBase,int32 ModelIndex)
```

[Разбор связанной реализации](symbols-0120.md#sym-119020)

<a id="sym-119136"></a>

## FChaosOutfitPiece::FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 52 · function

```
FChaosOutfitPiece::FChaosOutfitPiece(const TArray<FChaosOutfitPiece> & Pieces,int32 ModelIndex)
```

AST · строки 52–52

```
52 Инициализирует — : FChaosOutfitPiece(Pieces[ModelIndex])
52 Пустое тело функции.
```

<a id="sym-119137"></a>

## FChaosOutfitPiece::FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 54 · prototype

```
UE_API FChaosOutfitPiece::FChaosOutfitPiece(const FChaosOutfitPiece & Other)
```

[Разбор связанной реализации](symbols-0120.md#sym-119021)

<a id="sym-119138"></a>

## FChaosOutfitPiece::FChaosOutfitPiece

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 56 · prototype

```
UE_API FChaosOutfitPiece::FChaosOutfitPiece(FChaosOutfitPiece && Other)
```

[Разбор связанной реализации](symbols-0120.md#sym-119022)

<a id="sym-119139"></a>

## FChaosOutfitPiece::operator =

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 58 · prototype

```
UE_API FChaosOutfitPiece & FChaosOutfitPiece::operator =(const FChaosOutfitPiece & Other)
```

[Разбор связанной реализации](symbols-0120.md#sym-119023)

<a id="sym-119140"></a>

## FChaosOutfitPiece::operator =

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 59 · prototype

```
UE_API FChaosOutfitPiece & FChaosOutfitPiece::operator =(FChaosOutfitPiece && Other)
```

[Разбор связанной реализации](symbols-0120.md#sym-119024)

<a id="sym-119141"></a>

## FChaosOutfitPiece::Serialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 61 · prototype

```
UE_API bool FChaosOutfitPiece::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0120.md#sym-119025)

<a id="sym-119142"></a>

## FChaosOutfitPiece::DeepCopyCollections

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 66 · prototype

```
void FChaosOutfitPiece::DeepCopyCollections(const TArray<TSharedRef<const FManagedArrayCollection>> & Other)
```

[Разбор связанной реализации](symbols-0120.md#sym-119026)

<a id="sym-119143"></a>

## FChaosOutfitPiece::RemapBoneIndices

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 68 · prototype

```
void FChaosOutfitPiece::RemapBoneIndices(const TArray<int32> & BoneMap)
```

[Разбор связанной реализации](symbols-0120.md#sym-119027)

<a id="sym-119144"></a>

## UChaosOutfit::UChaosOutfit

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 89 · prototype

```
UE_API UChaosOutfit::UChaosOutfit(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0120.md#sym-119028)

<a id="sym-119145"></a>

## UChaosOutfit::UChaosOutfit

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 90 · prototype

```
UE_API UChaosOutfit::UChaosOutfit(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0120.md#sym-119029)

<a id="sym-119146"></a>

## UChaosOutfit::~UChaosOutfit

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 91 · prototype

```
UE_API UChaosOutfit::~UChaosOutfit()
```

[Разбор связанной реализации](symbols-0120.md#sym-119030)

<a id="sym-119147"></a>

## UChaosOutfit::Append

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 93 · prototype

```
UE_API void UChaosOutfit::Append(const UChaosOutfit & Other,const FString & BodySizeNameFilter={})
```

[Разбор связанной реализации](symbols-0120.md#sym-119031)

<a id="sym-119148"></a>

## UChaosOutfit::Add

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 95 · prototype

```
UE_API void UChaosOutfit::Add(const UChaosClothAssetBase & ClothAssetBase)
```

[Разбор связанной реализации](symbols-0120.md#sym-119032)

<a id="sym-119149"></a>

## UChaosOutfit::Add

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 96 · prototype

```
UE_API void UChaosOutfit::Add(const FChaosSizedOutfitSource & SizedOutfitSource,const FGuid & OutfitGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0120.md#sym-119033)

<a id="sym-119150"></a>

## UChaosOutfit::CopyTo

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 98 · prototype

```
UE_API void UChaosOutfit::CopyTo(TArray<FChaosOutfitPiece> & OutPieces,FReferenceSkeleton & OutReferenceSkeleton,TUniquePtr<FSkeletalMeshRenderData> & OutSkeletalMeshRenderData,TArray<FSkeletalMaterial> & OutMaterials,FManagedArrayCollection & OutOutfitCollection) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119034)

<a id="sym-119151"></a>

## UChaosOutfit::GetPieces

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 105 · function

```
const TArray<FChaosOutfitPiece> & UChaosOutfit::GetPieces() const
```

Границы Ctags · строки 105–108

```
107 Возвращает Pieces
```

<a id="sym-119152"></a>

## UChaosOutfit::GetPieces

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 110 · function

```
TArrayView<FChaosOutfitPiece> UChaosOutfit::GetPieces()
```

AST · строки 110–113

```
112 Возвращает Pieces
```

<a id="sym-119153"></a>

## UChaosOutfit::GetMaterials

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 115 · function

```
const TArray<FSkeletalMaterial> & UChaosOutfit::GetMaterials() const
```

Границы Ctags · строки 115–118

```
117 Возвращает Materials
```

<a id="sym-119154"></a>

## UChaosOutfit::GetMaterials

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 120 · function

```
TArray<FSkeletalMaterial> & UChaosOutfit::GetMaterials()
```

Границы Ctags · строки 120–123

```
122 Возвращает Materials
```

<a id="sym-119155"></a>

## UChaosOutfit::GetOutfitCollection

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 125 · function

```
const FManagedArrayCollection & UChaosOutfit::GetOutfitCollection() const
```

Границы Ctags · строки 125–128

```
127 Возвращает OutfitCollection
```

<a id="sym-119156"></a>

## UChaosOutfit::GetOutfitCollection

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 129 · function

```
FManagedArrayCollection & UChaosOutfit::GetOutfitCollection()
```

Границы Ctags · строки 129–132

```
131 Возвращает OutfitCollection
```

<a id="sym-119157"></a>

## UChaosOutfit::GetNumLods

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 135 · prototype

```
UE_API int32 UChaosOutfit::GetNumLods() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119035)

Комментарий исходника

```
Return the number of LODs (max LOD contained in any piece).
```

<a id="sym-119158"></a>

## UChaosOutfit::GetClothCollections

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 138 · prototype

```
UE_API TArray<TSharedRef<const FManagedArrayCollection>> UChaosOutfit::GetClothCollections(int32 LodIndex) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119036)

Комментарий исходника

```
Return the outfit pieces cloth collections for all LODs.
```

<a id="sym-119159"></a>

## UChaosOutfit::GetReferenceSkeleton

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 140 · function

```
const FReferenceSkeleton & UChaosOutfit::GetReferenceSkeleton() const
```

Границы Ctags · строки 140–143

```
142 Возвращает ReferenceSkeleton
```

<a id="sym-119160"></a>

## UChaosOutfit::HasBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 145 · prototype

```
UE_API bool UChaosOutfit::HasBodySize(const FString & SizeName) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119037)

<a id="sym-119161"></a>

## UChaosOutfit::Serialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 148 · prototype

```
UE_API void UChaosOutfit::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0120.md#sym-119038)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-119162"></a>

## UChaosOutfit::Init

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 155 · prototype

```
void UChaosOutfit::Init(TArray<FChaosOutfitPiece> & OutPieces,FReferenceSkeleton & OutReferenceSkeleton,TUniquePtr<RenderDataType> & OutSkeletalMeshRenderData,TArray<FSkeletalMaterial> & OutMaterials,FManagedArrayCollection & OutOutfitCollection)
```

[Разбор связанной реализации](symbols-0120.md#sym-119039)

<a id="sym-119163"></a>

## UChaosOutfit::MergeLODRenderDatas

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 163 · prototype

```
void UChaosOutfit::MergeLODRenderDatas(const InLODRenderDataType & LODRenderData,const TArray<FGuid> & AssetGuids,const int32 MaterialOffset,const FReferenceSkeleton & ReferenceSkeleton,const TArray<int32> & BoneMap,OutLODRenderDataType & OutLODRenderData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119040)

<a id="sym-119164"></a>

## UChaosOutfit::Merge

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/Outfit.h, строка 172 · prototype

```
void UChaosOutfit::Merge(const FReferenceSkeleton & InReferenceSkeleton,const InRenderDataType * const InRenderData,const TArray<FSkeletalMaterial> & InMaterials,const FManagedArrayCollection & InOutfitCollection,const PiecesType & Pieces,const int32 NumPieces,const FString & BodySizeNameFilter,TArray<FChaosOutfitPiece> & OutPieces,FReferenceSkeleton & OutReferenceSkeleton,OutRenderDataType * const OutRenderData,TArray<FSkeletalMaterial> & OutMaterials,FManagedArrayCollection & OutOutfitCollection)
```

[Разбор связанной реализации](symbols-0120.md#sym-119041)

<a id="sym-119165"></a>

## UChaosOutfitAsset::UChaosOutfitAsset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 22 · prototype

```
UE_API UChaosOutfitAsset::UChaosOutfitAsset(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0120.md#sym-119043)

<a id="sym-119166"></a>

## UChaosOutfitAsset::UChaosOutfitAsset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 23 · prototype

```
UE_API UChaosOutfitAsset::UChaosOutfitAsset(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0120.md#sym-119044)

<a id="sym-119167"></a>

## UChaosOutfitAsset::~UChaosOutfitAsset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 24 · prototype

```
UE_API UChaosOutfitAsset::~UChaosOutfitAsset()
```

[Разбор связанной реализации](symbols-0120.md#sym-119045)

<a id="sym-119168"></a>

## UChaosOutfitAsset::Build

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 26 · prototype

```
UE_API void UChaosOutfitAsset::Build(const TObjectPtr<const UChaosOutfit> InOutfit,UE::Dataflow::IContextAssetStoreInterface * ContextAssetStore=nullptr,bool bDeferResourceInit=false)
```

[Разбор связанной реализации](symbols-0120.md#sym-119047)

<a id="sym-119169"></a>

## UChaosOutfitAsset::Serialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 29 · prototype

```
UE_API void UChaosOutfitAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0120.md#sym-119049)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-119170"></a>

## UChaosOutfitAsset::PostLoad

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 30 · prototype

```
UE_API void UChaosOutfitAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0120.md#sym-119050)

<a id="sym-119171"></a>

## UChaosOutfitAsset::GetOutfitCollection

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 33 · function

```
const FManagedArrayCollection & UChaosOutfitAsset::GetOutfitCollection() const
```

Границы Ctags · строки 33–36

```
35 Возвращает OutfitCollection
```

<a id="sym-119172"></a>

## UChaosOutfitAsset::GetOutfit

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 39 · function

```
TObjectPtr<const UChaosOutfit> UChaosOutfitAsset::GetOutfit() const
```

AST · строки 39–42

```
41 Возвращает Outfit
```

<a id="sym-119173"></a>

## UChaosOutfitAsset::HasValidClothSimulationModels

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 47 · prototype

```
UE_API bool UChaosOutfitAsset::HasValidClothSimulationModels() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119046)

Комментарий исходника

```
~ Begin UChaosClothAssetBase interface
```

<a id="sym-119174"></a>

## UChaosOutfitAsset::GetNumClothSimulationModels

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 48 · function

```
int32 UChaosOutfitAsset::GetNumClothSimulationModels() const
```

Возвращает результат Pieces.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает Pieces.Num()
```

<a id="sym-119175"></a>

## UChaosOutfitAsset::GetClothSimulationModelName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 52 · prototype

```
UE_API FName UChaosOutfitAsset::GetClothSimulationModelName(int32 ModelIndex) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119055)

<a id="sym-119176"></a>

## UChaosOutfitAsset::GetClothSimulationModel

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 53 · prototype

```
UE_API TSharedPtr<const FChaosClothSimulationModel> UChaosOutfitAsset::GetClothSimulationModel(int32 ModelIndex) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119056)

<a id="sym-119177"></a>

## UChaosOutfitAsset::GetCollections

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 54 · prototype

```
UE_API const TArray<TSharedRef<const FManagedArrayCollection>> & UChaosOutfitAsset::GetCollections(int32 ModelIndex) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119057)

<a id="sym-119178"></a>

## UChaosOutfitAsset::GetPhysicsAssetForModel

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 55 · prototype

```
UE_API const UPhysicsAsset * UChaosOutfitAsset::GetPhysicsAssetForModel(int32 ModelIndex) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119058)

<a id="sym-119179"></a>

## UChaosOutfitAsset::GetAssetGuid

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 56 · prototype

```
UE_API FGuid UChaosOutfitAsset::GetAssetGuid(int32 ModelIndex) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119059)

<a id="sym-119180"></a>

## UChaosOutfitAsset::CreatePreviewAssetCopy

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 58 · function

```
UChaosClothAssetBase * UChaosOutfitAsset::CreatePreviewAssetCopy(UObject * Outer,EObjectFlags Flags) const
```

AST · строки 58–63

```
60 Объявляет — constexpr bool bFilterToSingleSize = true;
61 Объявляет — constexpr bool bBuildSimModelRenderData = true;
62 Возвращает CreatePreviewAssetCopyImpl(Outer, Flags, bFilterToSingleSize, bBuildSimModelRenderData)
```

<a id="sym-119181"></a>

## UChaosOutfitAsset::GetPhysicsAsset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 69 · function

```
UPhysicsAsset * UChaosOutfitAsset::GetPhysicsAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 69–72

```
71 Возвращает nullptr
```

<a id="sym-119182"></a>

## UChaosOutfitAsset::GetSkeleton

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 73 · function

```
USkeleton * UChaosOutfitAsset::GetSkeleton()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 73–76

```
75 Возвращает nullptr
```

<a id="sym-119183"></a>

## UChaosOutfitAsset::GetSkeleton

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 77 · function

```
const USkeleton * UChaosOutfitAsset::GetSkeleton() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 77–80

```
79 Возвращает nullptr
```

<a id="sym-119184"></a>

## UChaosOutfitAsset::SetSkeleton

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 81 · function

```
void UChaosOutfitAsset::SetSkeleton(USkeleton * InSkeleton)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-119185"></a>

## UChaosOutfitAsset::BuildDerivedDataKey

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 83 · prototype

```
UE_API FString UChaosOutfitAsset::BuildDerivedDataKey(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0120.md#sym-119053)

<a id="sym-119186"></a>

## UChaosOutfitAsset::BuildLODModel

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 84 · prototype

```
void UChaosOutfitAsset::BuildLODModel(FSkeletalMeshRenderData & RenderData,const ITargetPlatform * TargetPlatform,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0120.md#sym-119052)

<a id="sym-119187"></a>

## UChaosOutfitAsset::GetDerivedDataPrefix

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 85 · function

```
const TCHAR * UChaosOutfitAsset::GetDerivedDataPrefix() const
```

Возвращает результат TEXT с аргументами "CHAOSOUTFIT". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает TEXT("CHAOSOUTFIT")
```

<a id="sym-119188"></a>

## UChaosOutfitAsset::GetDerivedDataVersion

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 89 · prototype

```
UE_API const TCHAR * UChaosOutfitAsset::GetDerivedDataVersion() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119051)

<a id="sym-119189"></a>

## UChaosOutfitAsset::BeginPostLoadAssetImpl

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 90 · prototype

```
void UChaosOutfitAsset::BeginPostLoadAssetImpl(FSkinnedAssetPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-0120.md#sym-119054)

<a id="sym-119190"></a>

## UChaosOutfitAsset::GetNumLODsFromPieces

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 95 · prototype

```
int32 UChaosOutfitAsset::GetNumLODsFromPieces() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119060)

Комментарий исходника

```
Return the number of LODs derived from Pieces (at least 1).
```

<a id="sym-119191"></a>

## UChaosOutfitAsset::CreatePreviewAssetCopyImpl

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAsset.h, строка 109 · prototype

```
UE_API UChaosClothAssetBase * UChaosOutfitAsset::CreatePreviewAssetCopyImpl(UObject * Outer,EObjectFlags Flags,bool bFilterToSingleSize,bool bBuildSimModelRenderData) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119061)

Комментарий исходника

```
Create a preview copy with outfit-specific options.
@param Outer The outer object for the preview copy.
@param Flags Object flags for the preview copy.
@param bFilterToSingleSize If true, multi-size outfits are filtered to the first body size.
@param bBuildSimModelRenderData If true and the asset has no render data, creates render data
  from the simulation model vertex positions, normals, and bone weights for preview visualization.
@return A transient asset copy, or nullptr if this asset can be used directly.
```

<a id="sym-119192"></a>

## UE::Chaos::OutfitAsset::MergeBoneToSkeleton

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 23 · prototype

```
int32 UE::Chaos::OutfitAsset::MergeBoneToSkeleton(const int32 BoneIndex,const FReferenceSkeleton & InSkeleton,FReferenceSkeleton & InOutSkeleton)
```

[Разбор связанной реализации](symbols-0120.md#sym-119067)

Комментарий исходника

```
Merge bone to a new skeleton and return its new index in the new skeleton
```

<a id="sym-119193"></a>

## UE::Chaos::OutfitAsset::GetChildren

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 25 · prototype

```
TArray<int32> UE::Chaos::OutfitAsset::GetChildren(const TArray<FMeshBoneInfo> & MeshBoneInfos,const int32 ParentIndex)
```

[Разбор связанной реализации](symbols-0120.md#sym-119068)

<a id="sym-119194"></a>

## UE::Chaos::OutfitAsset::LogHierarchy

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 27 · prototype

```
void UE::Chaos::OutfitAsset::LogHierarchy(const TArray<FMeshBoneInfo> & MeshBoneInfos,const int32 ParentIndex=INDEX_NONE,int32 Indent=0)
```

[Разбор связанной реализации](symbols-0120.md#sym-119069)

<a id="sym-119195"></a>

## UE::Chaos::OutfitAsset::MergeSkeletons

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 29 · prototype

```
void UE::Chaos::OutfitAsset::MergeSkeletons(const FReferenceSkeleton & InSkeleton,FReferenceSkeleton & InOutSkeleton,TArray<int32> & OutBoneMap)
```

[Разбор связанной реализации](symbols-0120.md#sym-119071)

<a id="sym-119196"></a>

## UE::Chaos::OutfitAsset::GetIndices

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 31 · prototype

```
TArray<uint32> UE::Chaos::OutfitAsset::GetIndices(const FMultiSizeIndexContainer & MultiSizeIndexContainer,int32 VertexOffset=0)
```

[Разбор связанной реализации](symbols-0120.md#sym-119072)

<a id="sym-119197"></a>

## UE::Chaos::OutfitAsset::GetPositions

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 33 · prototype

```
TArray<FVector3f> UE::Chaos::OutfitAsset::GetPositions(const FPositionVertexBuffer & PositionVertexBuffer)
```

[Разбор связанной реализации](symbols-0120.md#sym-119073)

<a id="sym-119198"></a>

## UE::Chaos::OutfitAsset::GetTangents

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 35 · prototype

```
TArray<FVector4f> UE::Chaos::OutfitAsset::GetTangents(const FStaticMeshVertexBuffer & StaticMeshVertexBuffer,int Axis)
```

[Разбор связанной реализации](symbols-0120.md#sym-119074)

<a id="sym-119199"></a>

## UE::Chaos::OutfitAsset::GetVertexUVs

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 37 · prototype

```
TArray<FVector2f> UE::Chaos::OutfitAsset::GetVertexUVs(const FStaticMeshVertexBuffer & StaticMeshVertexBuffer,const uint32 MaxTexCoords)
```

[Разбор связанной реализации](symbols-0120.md#sym-119075)

<a id="sym-119200"></a>

## UE::Chaos::OutfitAsset::GetSkinWeights

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 39 · prototype

```
TArray<FSkinWeightInfo> UE::Chaos::OutfitAsset::GetSkinWeights(const FSkinWeightVertexBuffer & SkinWeightVertexBuffer,const bool bUse16BitBoneWeight,const TArray<int32> * const BoneMap=nullptr)
```

[Разбор связанной реализации](symbols-0120.md#sym-119076)

<a id="sym-119201"></a>

## UE::Chaos::OutfitAsset::GetVertexColors

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 41 · prototype

```
TArray<FColor> UE::Chaos::OutfitAsset::GetVertexColors(const FStaticMeshVertexBuffers & StaticMeshVertexBuffers)
```

[Разбор связанной реализации](symbols-0120.md#sym-119077)

<a id="sym-119202"></a>

## UE::Chaos::OutfitAsset::GetClothMappingData

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 43 · prototype

```
TArray<FMeshToMeshVertData> UE::Chaos::OutfitAsset::GetClothMappingData(const TArray<FSkelMeshRenderSection> & RenderSections,const TArray<FGuid> * AssetGuids=nullptr)
```

[Разбор связанной реализации](symbols-0120.md#sym-119078)

<a id="sym-119203"></a>

## UE::Chaos::OutfitAsset::GetClothBufferIndexMappings

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 45 · prototype

```
TArray<FClothBufferIndexMapping> UE::Chaos::OutfitAsset::GetClothBufferIndexMappings(const FSkeletalMeshVertexClothBuffer & ClothVertexBuffer,const TArray<FSkelMeshRenderSection> & RenderSections,const int32 VertexOffset=0,const TArray<FGuid> * AssetGuids=nullptr)
```

[Разбор связанной реализации](symbols-0120.md#sym-119079)

<a id="sym-119204"></a>

## UE::Chaos::OutfitAsset::MergeBones

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/OutfitAssetUtility.h, строка 51 · prototype

```
void UE::Chaos::OutfitAsset::MergeBones(const FReferenceSkeleton & ReferenceSkeleton,const TArray<int32> & BoneMap,const TArray<FBoneIndexType> & BoneIndices,TArray<FBoneIndexType> & OutBoneIndices)
```

[Разбор связанной реализации](symbols-0120.md#sym-119080)

<a id="sym-119205"></a>

## FChaosSizedOutfitSource::GENERATED_USTRUCT_BODY

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/SizedOutfitSource.h, строка 19 · prototype

```
FChaosSizedOutfitSource::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-119206"></a>

## FChaosSizedOutfitSource::GetBodySizeName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Public/ChaosOutfitAsset/SizedOutfitSource.h, строка 59 · prototype

```
FString FChaosSizedOutfitSource::GetBodySizeName() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119081)

Комментарий исходника

```
Get a usable name for the body size.
Return SizeName unless empty, in which case return the name of the first valid body part.
If both SizeName and the SourceBodyParts are empty, but a valid SourceAsset is provided,
it will return "Default" as the body size name.
Otherwise if none of these are valid, an empty string is returned.
```

<a id="sym-119207"></a>

## AChaosVDDataContainerBaseActor::AChaosVDDataContainerBaseActor

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 17 · function

```
AChaosVDDataContainerBaseActor::AChaosVDDataContainerBaseActor()
```

Выполняет присваивание PrimaryActorTick.bCanEverTick из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в PrimaryActorTick.bCanEverTick значение false
```

<a id="sym-119208"></a>

## AChaosVDDataContainerBaseActor::~AChaosVDDataContainerBaseActor

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 22 · function

```
AChaosVDDataContainerBaseActor::~AChaosVDDataContainerBaseActor()
```

AST · строки 22–25

```
24 Вызывает FChaosVDExtensionsManager::Get().OnExtensionRegistered().RemoveAll(this)
```

<a id="sym-119209"></a>

## AChaosVDDataContainerBaseActor::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 27 · function

```
void AChaosVDDataContainerBaseActor::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

AST · строки 27–37

```
29 Объявляет — TInlineComponentArray<UChaosVDSolverDataComponent*> SolverDataComponents(this);
30 Перебор — for (UChaosVDSolverDataComponent* Component : SolverDataComponents)
32   Если (Component)
34     Вызывает Component->UpdateFromNewGameFrameData(InGameFrameData)
```

<a id="sym-119210"></a>

## AChaosVDDataContainerBaseActor::UpdateFromNewSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 39 · function

```
void AChaosVDDataContainerBaseActor::UpdateFromNewSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

AST · строки 39–49

```
41 Объявляет — TInlineComponentArray<UChaosVDSolverDataComponent*> SolverDataComponents(this);
42 Перебор — for (UChaosVDSolverDataComponent* Component : SolverDataComponents)
44   Если (Component)
46     Вызывает Component->UpdateFromSolverFrameData(InSolverFrameData)
```

<a id="sym-119211"></a>

## AChaosVDDataContainerBaseActor::UpdateFromNewSolverStageData

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 51 · function

```
void AChaosVDDataContainerBaseActor::UpdateFromNewSolverStageData(const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData)
```

AST · строки 51–61

```
53 Объявляет — TInlineComponentArray<UChaosVDSolverDataComponent*> SolverDataComponents(this);
54 Перебор — for (UChaosVDSolverDataComponent* Component : SolverDataComponents)
56   Если (Component)
58     Вызывает Component->UpdateFromNewSolverStageData(InSolverFrameData, InSolverFrameStageData)
```

<a id="sym-119212"></a>

## AChaosVDDataContainerBaseActor::Destroyed

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 63 · function

```
void AChaosVDDataContainerBaseActor::Destroyed()
```

AST · строки 63–75

```
65 Объявляет — TInlineComponentArray<UChaosVDSolverDataComponent*> SolverDataComponents(this);
66 Перебор — for (UChaosVDSolverDataComponent* Component : SolverDataComponents)
68   Если (Component)
70     Вызывает Component->ClearData()
74 Вызывает Super::Destroyed()
```

<a id="sym-119213"></a>

## AChaosVDDataContainerBaseActor::PostActorCreated

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 77 · function

```
void AChaosVDDataContainerBaseActor::PostActorCreated()
```

AST · строки 77–89

```
79 Вызывает Super::PostActorCreated()
81 Вызывает FChaosVDExtensionsManager::Get().EnumerateExtensions([this](const TSharedRef<FChaosVDExtension>& Extension) { HandlePostInitializationExtensionRegistered(Extension); return true; })
88 Вызывает FChaosVDExtensionsManager::Get().OnExtensionRegistered().AddUObject(this, &AChaosVDDataContainerBaseActor::HandlePostInitializationExtensionRegistered)
```

<a id="sym-119214"></a>

## AChaosVDDataContainerBaseActor::PostActorCreated::__anonee9142930102

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 82 · function

```
AChaosVDDataContainerBaseActor::PostActorCreated::__anonee9142930102(const TSharedRef<FChaosVDExtension>& Extension)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — [this]
83 Вызывает HandlePostInitializationExtensionRegistered(Extension)
85 Возвращает true
```

<a id="sym-119215"></a>

## AChaosVDDataContainerBaseActor::SetIsTemporarilyHiddenInEditor

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 91 · function

```
void AChaosVDDataContainerBaseActor::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

AST · строки 91–103

```
93 Объявляет — TInlineComponentArray<UChaosVDSolverDataComponent*> SolverDataComponents(this);
94 Перебор — for (UChaosVDSolverDataComponent* Component : SolverDataComponents)
96   Если (Component)
98     Вызывает Component->SetVisibility(!bIsHidden)
102 Вызывает Super::SetIsTemporarilyHiddenInEditor(bIsHidden)
```

<a id="sym-119216"></a>

## AChaosVDDataContainerBaseActor::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 105 · function

```
void AChaosVDDataContainerBaseActor::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

AST · строки 105–118

```
107 Объявляет — int32& CurrentCount = OutStateTestData.ObjectsCountByType.FindOrAdd(Chaos::VD::Test::SceneObjectTypes::SolverID);
108 Операция — CurrentCount++
110 Объявляет — TInlineComponentArray<UChaosVDSolverDataComponent*> SolverDataComponents(this);
111 Перебор — for (UChaosVDSolverDataComponent* Component : SolverDataComponents)
113   Если (Component)
115     Вызывает Component->AppendSceneCompositionTestData(OutStateTestData)
```

<a id="sym-119217"></a>

## AChaosVDDataContainerBaseActor::HandlePostInitializationExtensionRegistered

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 120 · function

```
void AChaosVDDataContainerBaseActor::HandlePostInitializationExtensionRegistered(const TSharedRef<FChaosVDExtension> & NewExtension)
```

AST · строки 120–135

```
122 Объявляет — TConstArrayView<TSubclassOf<UActorComponent>> CustomDataComponentsClasses = NewExtension->GetSolverDataComponentsClasses();
124 Перебор — for (const TSubclassOf<UActorComponent>& ComponentClass : CustomDataComponentsClasses)
126   Объявляет — UActorComponent* DataComponent = NewObject<UActorComponent>(this, ComponentClass);
127   Вызывает AddOwnedComponent(DataComponent)
128   Вызывает DataComponent->RegisterComponent()
130   Если (UChaosVDSolverDataComponent* SolverDataComponent = Cast<UChaosVDSolverDataComponent>(DataComponent))
132     Вызывает SolverDataComponent->SetSolverID(SolverDataID)
```

<a id="sym-119218"></a>

## AChaosVDDataContainerBaseActor::HandleWorldStreamingLocationUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 137 · function

```
void AChaosVDDataContainerBaseActor::HandleWorldStreamingLocationUpdated(const FVector & InLocation)
```

AST · строки 137–147

```
139 Объявляет — TInlineComponentArray<UChaosVDSolverDataComponent*> SolverDataComponents(this);
140 Перебор — for (UChaosVDSolverDataComponent* Component : SolverDataComponents)
142   Если (Component)
144     Вызывает Component->HandleWorldStreamingLocationUpdated(InLocation)
```

<a id="sym-119219"></a>

## AChaosVDDataContainerBaseActor::SetSolverID

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 149 · function

```
void AChaosVDDataContainerBaseActor::SetSolverID(int32 InSolverID)
```

AST · строки 149–161

```
151 Записывает в SolverDataID значение InSolverID
153 Объявляет — TInlineComponentArray<UChaosVDSolverDataComponent*> SolverDataComponents(this);
154 Перебор — for (UChaosVDSolverDataComponent* Component : SolverDataComponents)
156   Если (Component)
158     Вызывает Component->SetSolverID(InSolverID)
```

<a id="sym-119220"></a>

## AChaosVDDataContainerBaseActor::UpdateVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDDataContainerBaseActor.cpp, строка 163 · function

```
void AChaosVDDataContainerBaseActor::UpdateVisibility(bool bIsVisible)
```

AST · строки 163–173

```
165 Объявляет — TInlineComponentArray<UChaosVDSolverDataComponent*> SolverDataComponents(this);
166 Перебор — for (UChaosVDSolverDataComponent* Component : SolverDataComponents)
168   Если (Component)
170     Вызывает Component->SetVisibility(bIsVisible)
```

<a id="sym-119221"></a>

## AChaosVDGameFrameInfoActor::AChaosVDGameFrameInfoActor

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDGameFrameInfoActor.cpp, строка 9 · function

```
AChaosVDGameFrameInfoActor::AChaosVDGameFrameInfoActor()
```

Выполняет присваивание PrimaryActorTick.bCanEverTick из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–13

```
11 Записывает в PrimaryActorTick.bCanEverTick значение false
```

<a id="sym-119222"></a>

## AChaosVDGameFrameInfoActor::AChaosVDGameFrameInfoActor

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDGameFrameInfoActor.h, строка 21 · prototype

```
AChaosVDGameFrameInfoActor::AChaosVDGameFrameInfoActor()
```

[Разбор связанной реализации](symbols-0120.md#sym-119221)

<a id="sym-119223"></a>

## AChaosVDGeometryContainer::AChaosVDGeometryContainer

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDGeometryContainer.cpp, строка 11 · function

```
AChaosVDGeometryContainer::AChaosVDGeometryContainer()
```

Выполняет присваивание PrimaryActorTick.bCanEverTick из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в PrimaryActorTick.bCanEverTick значение false
```

<a id="sym-119224"></a>

## AChaosVDGeometryContainer::CleanUp

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDGeometryContainer.cpp, строка 16 · function

```
void AChaosVDGeometryContainer::CleanUp()
```

AST · строки 16–39

```
19 Объявляет — FMemMark Mark(FMemStack::Get());
20 Объявляет — TArray<UMeshComponent*, TMemStackAllocator<>> ComponentsToDestroy;
22 Вызывает GetComponents<UMeshComponent>(ComponentsToDestroy)
24 Объявляет — constexpr float AmountOfWork = 1.0f;
25 Объявляет — const float PercentagePerElement = 1.0f / static_cast<float>(ComponentsToDestroy.Num());
27 Объявляет — FScopedSlowTask CleaningDataSlowTask(AmountOfWork, NSLOCTEXT("ChaosVisualDebugger", "CleaningupGeometryData", "Clearing Geoemtry Data ..."));
28 Вызывает CleaningDataSlowTask.MakeDialog()
30 Перебор — for (UMeshComponent* Component : ComponentsToDestroy)
32   Если (Component)
34     Вызывает Component->DestroyComponent()
37   Вызывает CleaningDataSlowTask.EnterProgressFrame(PercentagePerElement)
```

<a id="sym-119225"></a>

## AChaosVDGeometryContainer::AChaosVDGeometryContainer

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDGeometryContainer.h, строка 19 · prototype

```
AChaosVDGeometryContainer::AChaosVDGeometryContainer()
```

[Разбор связанной реализации](symbols-0120.md#sym-119223)

<a id="sym-119226"></a>

## AChaosVDGeometryContainer::SetScene

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDGeometryContainer.h, строка 21 · function

```
void AChaosVDGeometryContainer::SetScene(TWeakPtr<FChaosVDScene> InScene)
```

Выполняет присваивание SceneWeakPtr из InScene. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в SceneWeakPtr значение InScene
```

<a id="sym-119227"></a>

## AChaosVDGeometryContainer::GetScene

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDGeometryContainer.h, строка 26 · function

```
TSharedPtr<FChaosVDScene> AChaosVDGeometryContainer::GetScene() const
```

Возвращает результат SceneWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает SceneWeakPtr.Pin()
```

<a id="sym-119228"></a>

## AChaosVDGeometryContainer::CleanUp

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDGeometryContainer.h, строка 31 · prototype

```
void AChaosVDGeometryContainer::CleanUp()
```

[Разбор связанной реализации](symbols-0120.md#sym-119224)

<a id="sym-119229"></a>

## AChaosVDSolverInfoActor::AChaosVDSolverInfoActor

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.cpp, строка 23 · function

```
AChaosVDSolverInfoActor::AChaosVDSolverInfoActor()
```

AST · строки 23–34

```
25 Записывает в CollisionDataComponent значение CreateDefaultSubobject<UChaosVDSolverCollisionDataComponent>(TEXT("SolverCollisionDataComponent"))
26 Записывает в ParticleDataComponent значение CreateDefaultSubobject<UChaosVDParticleDataComponent>(TEXT("ParticleDataComponent"))
27 Записывает в JointsDataComponent значение CreateDefaultSubobject<UChaosVDSolverJointConstraintDataComponent>(TEXT("JointDataComponent"))
28 Записывает в CharacterGroundConstraintDataComponent значение CreateDefaultSubobject<UChaosVDSolverCharacterGroundConstraintDataComponent>(TEXT("CharacterGroundConstraintDataComponent"))
29 Записывает в SceneQueryDataComponent значение CreateDefaultSubobject<UChaosVDSceneQueryDataComponent>(TEXT("ChaosVDSceneQueryDataComponent"))
30 Записывает в GTDataReRouteComponent значение CreateDefaultSubobject<UChaosVDAdditionalGTDataRouterComponent>(TEXT("ChaosVDAdditionalGTDataRouterComponent"))
31 Записывает в ParticleExtraDataComponent значение CreateDefaultSubobject<UChaosVDParticleExtraDataComponent>(TEXT("ParticleExtraDataComponent"))
33 Записывает в bIsServer значение false
```

<a id="sym-119230"></a>

## AChaosVDSolverInfoActor::SetSolverName

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.cpp, строка 36 · function

```
void AChaosVDSolverInfoActor::SetSolverName(const FName & InSolverName)
```

AST · строки 36–40

```
38 Записывает в SolverName значение InSolverName
39 Вызывает SetActorLabel(TEXT("Solver Data Container | ") + InSolverName.ToString())
```

<a id="sym-119231"></a>

## AChaosVDSolverInfoActor::FindAndUpdateFromCorrectGameFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.cpp, строка 42 · function

```
void AChaosVDSolverInfoActor::FindAndUpdateFromCorrectGameFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

AST · строки 42–61

```
48 Объявляет — TSharedPtr<FChaosVDScene> CVDScene = SceneWeakPtr.Pin();
49 Объявляет — TSharedPtr<FChaosVDRecording> Recording = CVDScene ? CVDScene->GetLoadedRecording() : nullptr;
51 Объявляет — const FChaosVDGameFrameData* GameFrameData = Recording ? Recording->GetGameFrameData_AssumesLocked(Recording->GetLowestGameFrameNumberAtCycle_AssumesLocked(InSolverFrameData.FrameCycle)) : nullptr;
52 Если (!GameFrameData)
54   Завершает вызов без значения
58 Объявляет — FScopedGameFrameDataReRouting ScopedGTDataReRoute(this);
59 Вызывает UpdateFromNewGameFrameData(*GameFrameData)
```

<a id="sym-119232"></a>

## AChaosVDSolverInfoActor::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.cpp, строка 63 · function

```
void AChaosVDSolverInfoActor::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

AST · строки 63–71

```
65 Если (!ensure(bInternallyReRoutingGameFrameData))
67   Завершает вызов без значения
70 Вызывает Super::UpdateFromNewGameFrameData(InGameFrameData)
```

<a id="sym-119233"></a>

## AChaosVDSolverInfoActor::UpdateFromNewSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.cpp, строка 73 · function

```
void AChaosVDSolverInfoActor::UpdateFromNewSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

AST · строки 73–82

```
75 Если (!EnumHasAnyFlags(InSolverFrameData.GetAttributes(), EChaosVDSolverFrameAttributes::HasGTDataToReRoute))
77   Вызывает FindAndUpdateFromCorrectGameFrameData(InSolverFrameData)
80 Вызывает SetSimulationTransform(InSolverFrameData.SimulationTransform)
81 Вызывает Super::UpdateFromNewSolverFrameData(InSolverFrameData)
```

<a id="sym-119234"></a>

## AChaosVDSolverInfoActor::SetScene

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.cpp, строка 84 · function

```
void AChaosVDSolverInfoActor::SetScene(TWeakPtr<FChaosVDScene> InScene)
```

AST · строки 84–107

```
86 Вызывает Super::SetScene(InScene)
88 Если (TSharedPtr<FChaosVDScene> ScenePtr = InScene.Pin())
90   Вызывает RegisterSelectionSetObject(ScenePtr->GetElementSelectionSet())
92   Вызывает ScenePtr->OnSolverVisibilityUpdated().Broadcast(SolverDataID, IsVisible())
95 Объявляет — TInlineComponentArray<UChaosVDSolverDataComponent*> SolverDataComponents(this);
96 Вызывает GetComponents(SolverDataComponents)
98 Перебор — for (UChaosVDSolverDataComponent* Component : SolverDataComponents)
100   Если (!Component)
102     Переходит к следующей итерации — continue;
105   Вызывает Component->SetScene(InScene)
```

<a id="sym-119235"></a>

## AChaosVDSolverInfoActor::GetCustomIconName

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.cpp, строка 109 · function

```
FName AChaosVDSolverInfoActor::GetCustomIconName() const
```

AST · строки 109–113

```
111 Объявляет — static FName SolverIconName = FName("SolverIcon");
112 Возвращает SolverIconName
```

<a id="sym-119236"></a>

## AChaosVDSolverInfoActor::GetParticleInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.cpp, строка 115 · function

```
TSharedPtr<FChaosVDSceneParticle> AChaosVDSolverInfoActor::GetParticleInstance(int32 ParticleID) const
```

AST · строки 115–123

```
117 Если (ensure(ParticleDataComponent))
119   Возвращает ParticleDataComponent->GetParticleInstanceByID(ParticleID)
122 Возвращает nullptr
```

<a id="sym-119237"></a>

## AChaosVDSolverInfoActor::IsVisible

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.cpp, строка 125 · function

```
bool AChaosVDSolverInfoActor::IsVisible() const
```

AST · строки 125–128

```
127 Возвращает !IsTemporarilyHiddenInEditor()
```

<a id="sym-119238"></a>

## AChaosVDSolverInfoActor::SetIsTemporarilyHiddenInEditor

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.cpp, строка 131 · function

```
void AChaosVDSolverInfoActor::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

AST · строки 131–142

```
133 Если (IsTemporarilyHiddenInEditor() != bIsHidden)
135   Если (const TSharedPtr<FChaosVDScene> CVDScene = SceneWeakPtr.Pin())
137     Вызывает CVDScene->OnSolverVisibilityUpdated().Broadcast(SolverDataID, !bIsHidden)
141 Вызывает Super::SetIsTemporarilyHiddenInEditor(bIsHidden)
```

<a id="sym-119239"></a>

## AChaosVDSolverInfoActor::AChaosVDSolverInfoActor

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 34 · prototype

```
AChaosVDSolverInfoActor::AChaosVDSolverInfoActor()
```

[Разбор связанной реализации](symbols-0120.md#sym-119229)

<a id="sym-119240"></a>

## AChaosVDSolverInfoActor::SetSolverName

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 36 · prototype

```
void AChaosVDSolverInfoActor::SetSolverName(const FName & InSolverName)
```

[Разбор связанной реализации](symbols-0120.md#sym-119230)

<a id="sym-119241"></a>

## AChaosVDSolverInfoActor::GetSolverName

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 37 · function

```
const FName & AChaosVDSolverInfoActor::GetSolverName()
```

Границы Ctags · строки 37–40

```
39 Возвращает SolverName
```

<a id="sym-119242"></a>

## AChaosVDSolverInfoActor::SetIsServer

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 42 · function

```
void AChaosVDSolverInfoActor::SetIsServer(bool bInIsServer)
```

Выполняет присваивание bIsServer из bInIsServer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в bIsServer значение bInIsServer
```

<a id="sym-119243"></a>

## AChaosVDSolverInfoActor::GetIsServer

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 47 · function

```
bool AChaosVDSolverInfoActor::GetIsServer() const
```

AST · строки 47–50

```
49 Возвращает bIsServer
```

<a id="sym-119244"></a>

## AChaosVDSolverInfoActor::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 53 · prototype

```
void AChaosVDSolverInfoActor::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119232)

<a id="sym-119245"></a>

## AChaosVDSolverInfoActor::UpdateFromNewSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 55 · prototype

```
void AChaosVDSolverInfoActor::UpdateFromNewSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119233)

<a id="sym-119246"></a>

## AChaosVDSolverInfoActor::SetScene

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 57 · prototype

```
void AChaosVDSolverInfoActor::SetScene(TWeakPtr<FChaosVDScene> InScene)
```

[Разбор связанной реализации](symbols-0120.md#sym-119234)

<a id="sym-119247"></a>

## AChaosVDSolverInfoActor::SetSimulationTransform

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 59 · function

```
void AChaosVDSolverInfoActor::SetSimulationTransform(const FTransform & InSimulationTransform)
```

Выполняет присваивание SimulationTransform из InSimulationTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в SimulationTransform значение InSimulationTransform
```

<a id="sym-119248"></a>

## AChaosVDSolverInfoActor::GetSimulationTransform

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 63 · function

```
const FTransform & AChaosVDSolverInfoActor::GetSimulationTransform() const
```

Границы Ctags · строки 63–66

```
65 Возвращает SimulationTransform
```

<a id="sym-119249"></a>

## AChaosVDSolverInfoActor::GetCollisionDataComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 68 · function

```
UChaosVDSolverCollisionDataComponent * AChaosVDSolverInfoActor::GetCollisionDataComponent()
```

AST · строки 68–71

```
70 Возвращает CollisionDataComponent
```

<a id="sym-119250"></a>

## AChaosVDSolverInfoActor::GetParticleDataComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 73 · function

```
UChaosVDParticleDataComponent * AChaosVDSolverInfoActor::GetParticleDataComponent()
```

AST · строки 73–76

```
75 Возвращает ParticleDataComponent
```

<a id="sym-119251"></a>

## AChaosVDSolverInfoActor::GetCharacterGroundConstraintDataComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 78 · function

```
UChaosVDSolverCharacterGroundConstraintDataComponent * AChaosVDSolverInfoActor::GetCharacterGroundConstraintDataComponent()
```

AST · строки 78–81

```
80 Возвращает CharacterGroundConstraintDataComponent
```

<a id="sym-119252"></a>

## AChaosVDSolverInfoActor::GetSceneQueryDataComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 83 · function

```
UChaosVDSceneQueryDataComponent * AChaosVDSolverInfoActor::GetSceneQueryDataComponent() const
```

Возвращает результат SceneQueryDataComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает SceneQueryDataComponent.Get()
```

<a id="sym-119253"></a>

## AChaosVDSolverInfoActor::GetCustomIconName

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 88 · prototype

```
FName AChaosVDSolverInfoActor::GetCustomIconName() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119235)

<a id="sym-119254"></a>

## AChaosVDSolverInfoActor::GetParticleInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 90 · prototype

```
TSharedPtr<FChaosVDSceneParticle> AChaosVDSolverInfoActor::GetParticleInstance(int32 ParticleID) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119236)

<a id="sym-119255"></a>

## AChaosVDSolverInfoActor::IsVisible

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 92 · prototype

```
bool AChaosVDSolverInfoActor::IsVisible() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119237)

<a id="sym-119256"></a>

## AChaosVDSolverInfoActor::SetIsTemporarilyHiddenInEditor

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 95 · prototype

```
void AChaosVDSolverInfoActor::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

[Разбор связанной реализации](symbols-0120.md#sym-119238)

<a id="sym-119257"></a>

## AChaosVDSolverInfoActor::FindAndUpdateFromCorrectGameFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Actors/ChaosVDSolverInfoActor.h, строка 103 · prototype

```
void AChaosVDSolverInfoActor::FindAndUpdateFromCorrectGameFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119231)

Комментарий исходника

```
Finds the correct game frame data and executes the update flow for it based on the provided solver frame timing data.
@param InSolverFrameData Solver frame data where to get the timing data from
```

<a id="sym-119258"></a>

## FChaosVDBaseSceneObject::SetParentParentActor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDBaseSceneObject.cpp, строка 8 · function

```
void FChaosVDBaseSceneObject::SetParentParentActor(AActor * NewParent)
```

Выполняет присваивание ParentActor из NewParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в ParentActor значение NewParent
```

<a id="sym-119259"></a>

## FChaosVDCollisionDataDetailsTab::~FChaosVDCollisionDataDetailsTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDCollisionDataDetailsTab.cpp, строка 12 · function

```
FChaosVDCollisionDataDetailsTab::~FChaosVDCollisionDataDetailsTab()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-119260"></a>

## FChaosVDCollisionDataDetailsTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDCollisionDataDetailsTab.cpp, строка 16 · function

```
TSharedRef<SDockTab> FChaosVDCollisionDataDetailsTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 16–41

```
18 Объявляет — TSharedRef<SDockTab> DetailsPanelTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("CollisionInspectorTab", "Collision Data Inspector")) .ToolTipText(LOCTEXT("CollisionInspectorTabTip", "See the details of the any collision data for the selected object"));
24 Если (const TSharedPtr<SChaosVDMainTab> MainTabPtr = OwningTabWidget.Pin())
26   Вызывает DetailsPanelTab->SetContent ( SAssignNew(CollisionDataInspector, SChaosVDCollisionDataInspector, GetChaosVDScene(), MainTabPtr.ToSharedRef()) )
31 Иначе
33   Вызывает DetailsPanelTab->SetContent(GenerateErrorWidget())
36 Вызывает DetailsPanelTab->SetTabIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "CollisionAnalyzer.TabIcon").GetIcon())
38 Вызывает HandleTabSpawned(DetailsPanelTab)
40 Возвращает DetailsPanelTab
```

<a id="sym-119261"></a>

## FChaosVDCollisionDataDetailsTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDCollisionDataDetailsTab.cpp, строка 43 · function

```
void FChaosVDCollisionDataDetailsTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

AST · строки 43–48

```
45 Вызывает FChaosVDTabSpawnerBase::HandleTabClosed(InTabClosed)
47 Вызывает CollisionDataInspector.Reset()
```

<a id="sym-119262"></a>

## FChaosVDCollisionDataDetailsTab::FChaosVDCollisionDataDetailsTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDCollisionDataDetailsTab.h, строка 15 · function

```
FChaosVDCollisionDataDetailsTab::FChaosVDCollisionDataDetailsTab(const FName & InTabID,const TSharedPtr<FTabManager> & InTabManager,const TWeakPtr<SChaosVDMainTab> & InOwningTabWidget)
```

AST · строки 15–18

```
16 Инициализирует — : FChaosVDTabSpawnerBase(InTabID, InTabManager, InOwningTabWidget)
17 Пустое тело функции.
```

<a id="sym-119263"></a>

## FChaosVDCollisionDataDetailsTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDCollisionDataDetailsTab.h, строка 21 · prototype

```
TSharedRef<SDockTab> FChaosVDCollisionDataDetailsTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0120.md#sym-119260)

<a id="sym-119264"></a>

## FChaosVDCollisionDataDetailsTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDCollisionDataDetailsTab.h, строка 22 · prototype

```
void FChaosVDCollisionDataDetailsTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

[Разбор связанной реализации](symbols-0120.md#sym-119261)

<a id="sym-119265"></a>

## FChaosVDCollisionDataDetailsTab::GetCollisionInspectorInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDCollisionDataDetailsTab.h, строка 24 · function

```
TWeakPtr<SChaosVDCollisionDataInspector> FChaosVDCollisionDataDetailsTab::GetCollisionInspectorInstance() const
```

AST · строки 24–24

```
24 Возвращает CollisionDataInspector
```

<a id="sym-119266"></a>

## FChaosVDCommands::FChaosVDCommands

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDCommands.cpp, строка 9 · function

```
FChaosVDCommands::FChaosVDCommands()
```

AST · строки 9–11

```
9 Инициализирует — : TCommands<FChaosVDCommands>(TEXT("ChaosVDEditor"), LOCTEXT("ChaosVisualDebuggerEditor", "Chaos Visual Debugger Editor"), NAME_None, FChaosVDStyle::GetStyleSetName())
10 Пустое тело функции.
```

<a id="sym-119267"></a>

## FChaosVDCommands::RegisterCommands

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDCommands.cpp, строка 13 · function

```
void FChaosVDCommands::RegisterCommands()
```

AST · строки 13–40

```
16 Вызывает UI_COMMAND(ToggleFollowSelectedObject, "Follow Selected Object", "Start or Stop following the selected object", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::F8))
17 Вызывает UI_COMMAND(OverridePlaybackFrameRate, "Override Recorded Framerate", "When enabled, allows to playback the recording at a fixed framerate", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::R))
18 Вызывает UI_COMMAND(AllowTranslucentSelection, "Allow Translucent Selection", "Allows translucent objects to be selected", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::T))
19 Вызывает UI_COMMAND(HideSelected, "Hide Selected", "Hides the selected particle", EUserInterfaceActionType::Button, FInputChord(EKeys::H))
20 Вызывает UI_COMMAND(ShowAll, "Show All Particles", "Un-hides any manually hidden particle", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control , EKeys::H))
21 Вызывает UI_COMMAND(DeselectAll, "Deselect all objects", "Clears any active selection (Particle or Solver Data)", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
24 Вызывает UI_COMMAND(OpenFile, "Open File", "Opens the file browser modal", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control ,EKeys::O))
25 Вызывает UI_COMMAND(BrowseLiveSessions, "Browse Live Sessions", "Open the connect to session modal", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::S))
26 Вызывает UI_COMMAND(DisconnectFromLiveSession, "Disconnect from Live Session", "Disconnects from a legacy live session", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::X))
27 Вызывает UI_COMMAND(CombineOpenFiles, "Combine Files", "Combines all open sessions into a single file (if possible)", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift , EKeys::C))
28 Вызывает UI_COMMAND(OpenSceneQueryBrowser, "Scene query Browser", "Opens the Scene Query browser window", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control , EKeys::Q))
32 Вызывает UI_COMMAND(PlayPauseTrack, "Play/Pause", "Plays or pauses the playback for the current active track", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::SpaceBar))
33 Вызывает UI_COMMAND(StopTrack, "Stop", "Stops the playback for the current active track", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::SpaceBar))
35 Вызывает UI_COMMAND(NextFrame, "Next Frame", "Plays the next frame of the current track", EUserInterfaceActionType::Button, FInputChord(EKeys::Period))
36 Вызывает UI_COMMAND(PrevFrame, "Prev Frame", "Plays the previous frame of the current track", EUserInterfaceActionType::Button, FInputChord(EKeys::Comma))
38 Вызывает UI_COMMAND(NextStage, "Next Stage", "Plays the next solver stage of the current track", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Period))
39 Вызывает UI_COMMAND(PrevStage, "Prev Stage", "Plays the previous solver stage of the current track", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Comma))
```

<a id="sym-119268"></a>

## FChaosVDCommands::FChaosVDCommands

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDCommands.h, строка 12 · prototype

```
FChaosVDCommands::FChaosVDCommands()
```

[Разбор связанной реализации](symbols-0120.md#sym-119266)

<a id="sym-119269"></a>

## FChaosVDCommands::RegisterCommands

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDCommands.h, строка 15 · prototype

```
void FChaosVDCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0120.md#sym-119267)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-119270"></a>

## FChaosVDConstraintDataInspectorTab::~FChaosVDConstraintDataInspectorTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDConstraintDataInspectorTab.cpp, строка 10 · function

```
FChaosVDConstraintDataInspectorTab::~FChaosVDConstraintDataInspectorTab()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-119271"></a>

## FChaosVDConstraintDataInspectorTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDConstraintDataInspectorTab.cpp, строка 14 · function

```
TSharedRef<SDockTab> FChaosVDConstraintDataInspectorTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 14–39

```
16 Объявляет — TSharedRef<SDockTab> DetailsPanelTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("ConstraintDataInspectorTab", "Constraint Inspector")) .ToolTipText(LOCTEXT("ConstraintDataInspectorTabToolTip", "See the details of the any non-collision constraint selected in the viewport"));
22 Если (const TSharedPtr<SChaosVDMainTab> MainTabPtr = OwningTabWidget.Pin())
24   Вызывает DetailsPanelTab->SetContent ( SAssignNew(ConstraintDataInspector, SChaosVDConstraintDataInspector, GetChaosVDScene(), MainTabPtr.ToSharedRef()) )
29 Иначе
31   Вызывает DetailsPanelTab->SetContent(GenerateErrorWidget())
34 Вызывает DetailsPanelTab->SetTabIcon(FChaosVDStyle::Get().GetBrush("ConnectionIcon"))
36 Вызывает HandleTabSpawned(DetailsPanelTab)
38 Возвращает DetailsPanelTab
```

<a id="sym-119272"></a>

## FChaosVDConstraintDataInspectorTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDConstraintDataInspectorTab.cpp, строка 41 · function

```
void FChaosVDConstraintDataInspectorTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

AST · строки 41–46

```
43 Вызывает FChaosVDTabSpawnerBase::HandleTabClosed(InTabClosed)
45 Вызывает ConstraintDataInspector.Reset()
```

<a id="sym-119273"></a>

## FChaosVDConstraintDataInspectorTab::FChaosVDConstraintDataInspectorTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDConstraintDataInspectorTab.h, строка 15 · function

```
FChaosVDConstraintDataInspectorTab::FChaosVDConstraintDataInspectorTab(const FName & InTabID,const TSharedPtr<FTabManager> & InTabManager,const TWeakPtr<SChaosVDMainTab> & InOwningTabWidget)
```

AST · строки 15–18

```
16 Инициализирует — : FChaosVDTabSpawnerBase(InTabID, InTabManager, InOwningTabWidget)
17 Пустое тело функции.
```

<a id="sym-119274"></a>

## FChaosVDConstraintDataInspectorTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDConstraintDataInspectorTab.h, строка 21 · prototype

```
TSharedRef<SDockTab> FChaosVDConstraintDataInspectorTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0120.md#sym-119271)

<a id="sym-119275"></a>

## FChaosVDConstraintDataInspectorTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDConstraintDataInspectorTab.h, строка 22 · prototype

```
void FChaosVDConstraintDataInspectorTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

[Разбор связанной реализации](symbols-0120.md#sym-119272)

<a id="sym-119276"></a>

## FChaosVDConstraintDataInspectorTab::GetConstraintDataInspectorInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDConstraintDataInspectorTab.h, строка 24 · function

```
TWeakPtr<SChaosVDConstraintDataInspector> FChaosVDConstraintDataInspectorTab::GetConstraintDataInspectorInstance() const
```

AST · строки 24–24

```
24 Возвращает ConstraintDataInspector
```

<a id="sym-119277"></a>

## FChaosVDConvexMeshGenerator::GenerateFromConvex

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDConvexMeshGenerator.cpp, строка 21 · function

```
void FChaosVDConvexMeshGenerator::GenerateFromConvex(const Chaos::FConvex & Convex)
```

AST · строки 21–97

```
23 Объявляет — using namespace Chaos;
24 Операция — using FRealType = FRealSingle;
25 Операция — using FVec3Type = TVec3<FRealType>;
27 Объявляет — const int32 FacesNum = Convex.GetFaces().Num();
29 Объявляет — TArray<FChaosVDTriangleData> PerFaceTriangleData;
30 Вызывает PerFaceTriangleData.Reserve(FacesNum)
33 Объявляет — int32 TriangleCount = 0;
34 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < Convex.GetFaces().Num(); ++PlaneIndex)
36   Объявляет — const int32 PlaneVerticesNum = Convex.NumPlaneVertices(PlaneIndex);
39   Объявляет — TArray<FVector> PlaneVertices;
40   Вызывает PlaneVertices.Reserve(PlaneVerticesNum)
42   Цикл — for (int32 PlaneLocalVertexIndex = 0; PlaneLocalVertexIndex < PlaneVerticesNum; ++PlaneLocalVertexIndex)
44     Объявляет — const int32 GlobalVertexIndex = Convex.GetPlaneVertex(PlaneIndex, PlaneLocalVertexIndex);
45     Вызывает PlaneVertices.Add(FVector(UE::Math::TVector<double>(Convex.GetVertex(GlobalVertexIndex))))
48   Объявляет — FChaosVDTriangleData FaceTriangleData;
49   Вызывает PolygonTriangulation::TriangulateSimplePolygon(PlaneVertices,FaceTriangleData.FaceTriangles)
51   Записывает в FaceTriangleData.Normal значение Convex.GetPlane(PlaneIndex).Normal()
52   Записывает в FaceTriangleData.FaceIndex значение PlaneIndex
54   Обновляет TriangleCount операцией += с FaceTriangleData.FaceTriangles.Num()
56   Вызывает PerFaceTriangleData.Add(MoveTemp(FaceTriangleData))
59 Объявляет — const TArray<FVec3Type>& ConvexVertices = Convex.GetVertices();
60 Объявляет — const int32 NormalsNum = TriangleCount * 3;
61 Объявляет — constexpr int32 UVsNum = 0;
62 Вызывает SetBufferSizes(ConvexVertices.Num(), TriangleCount, UVsNum, NormalsNum)
65 Цикл — for (int32 i = 0; i < ConvexVertices.Num(); ++i)
67   Записывает в Vertices[i] значение FVector3d(UE::Math::TVector<double>(ConvexVertices[i]))
70 Объявляет — int32 TriangleIndex = 0;
71 Объявляет — int CurrentNormalIndex = 0;
72 Перебор — for (FChaosVDTriangleData& Data : PerFaceTriangleData)
74   Перебор — for (FIndex3i& PolyTriangle : Data.FaceTriangles)
77     Записывает в PolyTriangle.A значение Convex.GetPlaneVertex(Data.FaceIndex, PolyTriangle.A)
78     Записывает в PolyTriangle.B значение Convex.GetPlaneVertex(Data.FaceIndex, PolyTriangle.B)
79     Записывает в PolyTriangle.C значение Convex.GetPlaneVertex(Data.FaceIndex, PolyTriangle.C)
82     Цикл — for (int LocalVertexIndex = 0; LocalVertexIndex < 3; ++LocalVertexIndex)
84       Записывает в Normals[CurrentNormalIndex] значение UE::Math::TVector<float>(Data.Normal)
85       Записывает в Data.NormalIndices[LocalVertexIndex] значение CurrentNormalIndex
86       Операция — CurrentNormalIndex++
89     Вызывает SetTriangle(TriangleIndex, PolyTriangle)
90     Вызывает SetTrianglePolygon(TriangleIndex,Data.FaceIndex)
91     Вызывает SetTriangleNormals(TriangleIndex, Data.NormalIndices[0], Data.NormalIndices[1], Data.NormalIndices[2])
92     Операция — TriangleIndex++
96 Записывает в bIsGenerated значение true
```

<a id="sym-119278"></a>

## FChaosVDConvexMeshGenerator::Generate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDConvexMeshGenerator.cpp, строка 99 · function

```
UE::Geometry::FMeshShapeGenerator & FChaosVDConvexMeshGenerator::Generate()
```

Границы Ctags · строки 99–103

```
101 Вызывает ensureAlwaysMsgf(bIsGenerated, TEXT("You need to call FChaosVDConvexMeshGenerator::GenerateFromConvex before calling Generate"))
102 Возвращает *this
```

<a id="sym-119279"></a>

## FChaosVDConvexMeshGenerator::GenerateFromConvex

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDConvexMeshGenerator.h, строка 22 · prototype

```
void FChaosVDConvexMeshGenerator::GenerateFromConvex(const Chaos::FConvex & Convex)
```

[Разбор связанной реализации](symbols-0120.md#sym-119277)

Комментарий исходника

```
Prepares the Mesh Generator so the Generate method can generate the desired Dynamic Mesh
@param Convex shape data used to generate the dynamic mesh
```

<a id="sym-119280"></a>

## FChaosVDConvexMeshGenerator::Generate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDConvexMeshGenerator.h, строка 24 · prototype

```
FMeshShapeGenerator & FChaosVDConvexMeshGenerator::Generate()
```

[Разбор связанной реализации](symbols-0120.md#sym-119278)

<a id="sym-119281"></a>

## FChaosVDEdModeWidgetHelper::GetWidgetLocation

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.cpp, строка 15 · function

```
FVector FChaosVDEdModeWidgetHelper::GetWidgetLocation() const
```

AST · строки 15–25

```
17 Если (const AActor* SelectedActor = GetCurrentSelectedActor())
19   Возвращает SelectedActor->GetActorLocation()
21 Иначе
23   Возвращает FLegacyEdModeWidgetHelper::GetWidgetLocation()
```

<a id="sym-119282"></a>

## FChaosVDEdModeWidgetHelper::GetCurrentSelectedActor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.cpp, строка 27 · function

```
AActor * FChaosVDEdModeWidgetHelper::GetCurrentSelectedActor() const
```

AST · строки 27–41

```
29 Если (!ensure(Owner))
31   Возвращает nullptr
34 Если (USelection* CurrentSelection = Owner->GetSelectedActors())
36   Вызывает ensureMsgf(CurrentSelection->Num() < 2, TEXT("CVD does not support multi selection yet"))
37   Возвращает CurrentSelection->GetTop<AActor>()
40 Возвращает nullptr
```

<a id="sym-119283"></a>

## FChaosVDEdModeWidgetHelper::InputDelta

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.cpp, строка 43 · function

```
bool FChaosVDEdModeWidgetHelper::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 43–67

```
45 Объявляет — bool bHandled = false;
46 Если (InViewportClient->bWidgetAxisControlledByDrag)
48   Если (AActor* SelectedActor = GetCurrentSelectedActor())
51     Вызывает FActorElementEditorViewportInteractionCustomization::ApplyDeltaToActor( SelectedActor, true, &InDrag, &InRot, &InScale, SelectedActor->GetActorLocation(), FInputDeviceState())
55     Записывает в bHandled значение true
59 Если (bHandled)
61   Возвращает true
63 Иначе
65   Возвращает FLegacyEdModeWidgetHelper::InputDelta(InViewportClient, InViewport, InDrag, InRot, InScale)
```

<a id="sym-119284"></a>

## FChaosVDEdModeWidgetHelper::UsesTransformWidget

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.cpp, строка 69 · function

```
bool FChaosVDEdModeWidgetHelper::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

Возвращает результат UsesTransformWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–73

```
72 Возвращает UsesTransformWidget()
```

<a id="sym-119285"></a>

## FChaosVDEdModeWidgetHelper::UsesTransformWidget

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.cpp, строка 75 · function

```
bool FChaosVDEdModeWidgetHelper::UsesTransformWidget() const
```

AST · строки 75–84

```
77 Если (const AActor* SelectedActor = GetCurrentSelectedActor())
80   Возвращает !SelectedActor->IsA(AChaosVDSolverInfoActor::StaticClass())
83 Возвращает false
```

<a id="sym-119286"></a>

## UChaosVDEditorMode::UChaosVDEditorMode

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.cpp, строка 86 · function

```
UChaosVDEditorMode::UChaosVDEditorMode()
```

AST · строки 86–94

```
86 Инициализирует — : UBaseLegacyWidgetEdMode()
88 Записывает в Info значение FEditorModeInfo(UChaosVDEditorMode::EM_ChaosVisualDebugger, NSLOCTEXT("ChaosVisualDebugger", "ChaosVisualDebuggerEditorModeName", "Chaos Visual Debugger Editor Mode"), FSlateIcon(), false)
93 Записывает в Toolkit значение nullptr
```

<a id="sym-119287"></a>

## UChaosVDEditorMode::CanAutoSave

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.cpp, строка 96 · function

```
bool UChaosVDEditorMode::CanAutoSave() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-119288"></a>

## UChaosVDEditorMode::GetWorld

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.cpp, строка 101 · function

```
UWorld * UChaosVDEditorMode::GetWorld() const
```

AST · строки 101–104

```
103 Возвращает CVDWorldPtr.IsValid() ? CVDWorldPtr.Get() : nullptr
```

<a id="sym-119289"></a>

## UChaosVDEditorMode::CreateWidgetHelper

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.cpp, строка 106 · function

```
TSharedRef<FLegacyEdModeWidgetHelper> UChaosVDEditorMode::CreateWidgetHelper()
```

AST · строки 106–109

```
108 Возвращает MakeShared<FChaosVDEdModeWidgetHelper>()
```

<a id="sym-119290"></a>

## FChaosVDEdModeWidgetHelper::GetWidgetLocation

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 18 · prototype

```
FVector FChaosVDEdModeWidgetHelper::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119281)

<a id="sym-119291"></a>

## FChaosVDEdModeWidgetHelper::InputDelta

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 19 · prototype

```
bool FChaosVDEdModeWidgetHelper::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0120.md#sym-119283)

<a id="sym-119292"></a>

## FChaosVDEdModeWidgetHelper::UsesTransformWidget

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 20 · prototype

```
bool FChaosVDEdModeWidgetHelper::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119284)

<a id="sym-119293"></a>

## FChaosVDEdModeWidgetHelper::UsesTransformWidget

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 21 · prototype

```
bool FChaosVDEdModeWidgetHelper::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119285)

<a id="sym-119294"></a>

## FChaosVDEdModeWidgetHelper::GetCurrentSelectedActor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 24 · prototype

```
AActor * FChaosVDEdModeWidgetHelper::GetCurrentSelectedActor() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119282)

<a id="sym-119295"></a>

## UChaosVDEditorMode::UChaosVDEditorMode

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 36 · prototype

```
UChaosVDEditorMode::UChaosVDEditorMode()
```

[Разбор связанной реализации](symbols-0120.md#sym-119286)

<a id="sym-119296"></a>

## UChaosVDEditorMode::IsCompatibleWith

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 38 · function

```
bool UChaosVDEditorMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-119297"></a>

## UChaosVDEditorMode::UsesToolkits

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 42 · function

```
bool UChaosVDEditorMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-119298"></a>

## UChaosVDEditorMode::CanAutoSave

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 44 · prototype

```
bool UChaosVDEditorMode::CanAutoSave() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119287)

<a id="sym-119299"></a>

## UChaosVDEditorMode::GetWorld

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 46 · prototype

```
UWorld * UChaosVDEditorMode::GetWorld() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119288)

<a id="sym-119300"></a>

## UChaosVDEditorMode::SetWorld

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 48 · function

```
void UChaosVDEditorMode::SetWorld(UWorld * InWorld)
```

Выполняет присваивание CVDWorldPtr из InWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в CVDWorldPtr значение InWorld
```

<a id="sym-119301"></a>

## UChaosVDEditorMode::CreateWidgetHelper

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorMode.h, строка 52 · prototype

```
TSharedRef<FLegacyEdModeWidgetHelper> UChaosVDEditorMode::CreateWidgetHelper()
```

[Разбор связанной реализации](symbols-0120.md#sym-119289)

<a id="sym-119302"></a>

## FChaosVDEditorModeTools::FChaosVDEditorModeTools

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.cpp, строка 10 · function

```
FChaosVDEditorModeTools::FChaosVDEditorModeTools(const TWeakPtr<FChaosVDScene> & InScenePtr)
```

AST · строки 10–13

```
10 Инициализирует — : FEditorModeTools(), ScenePtr(InScenePtr)
12 Вызывает USelection::SelectNoneEvent.RemoveAll(this)
```

<a id="sym-119303"></a>

## FChaosVDEditorModeTools::GetReferencerName

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.cpp, строка 15 · function

```
FString FChaosVDEditorModeTools::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FChaosVDEditorModeTools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TEXT("FChaosVDEditorModeTools")
```

<a id="sym-119304"></a>

## FChaosVDEditorModeTools::GetSelectedActors

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.cpp, строка 20 · function

```
USelection * FChaosVDEditorModeTools::GetSelectedActors() const
```

AST · строки 20–28

```
22 Если (const TSharedPtr<FChaosVDScene> SceneSharedPtr = ScenePtr.Pin())
24   Возвращает SceneSharedPtr->GetActorSelectionObject()
27 Возвращает nullptr
```

<a id="sym-119305"></a>

## FChaosVDEditorModeTools::GetSelectedObjects

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.cpp, строка 30 · function

```
USelection * FChaosVDEditorModeTools::GetSelectedObjects() const
```

AST · строки 30–38

```
32 Если (const TSharedPtr<FChaosVDScene> SceneSharedPtr = ScenePtr.Pin())
34   Возвращает SceneSharedPtr->GetObjectsSelectionObject()
37 Возвращает nullptr
```

<a id="sym-119306"></a>

## FChaosVDEditorModeTools::GetSelectedComponents

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.cpp, строка 40 · function

```
USelection * FChaosVDEditorModeTools::GetSelectedComponents() const
```

AST · строки 40–48

```
42 Если (const TSharedPtr<FChaosVDScene> SceneSharedPtr = ScenePtr.Pin())
44   Возвращает SceneSharedPtr->GetComponentsSelectionObject()
47 Возвращает nullptr
```

<a id="sym-119307"></a>

## FChaosVDEditorModeTools::GetEditorSelectionSet

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.cpp, строка 50 · function

```
UTypedElementSelectionSet * FChaosVDEditorModeTools::GetEditorSelectionSet() const
```

AST · строки 50–58

```
52 Если (const TSharedPtr<FChaosVDScene> SceneSharedPtr = ScenePtr.Pin())
54   Возвращает SceneSharedPtr->GetElementSelectionSet()
57 Возвращает nullptr
```

<a id="sym-119308"></a>

## FChaosVDEditorModeTools::GetWorld

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.cpp, строка 60 · function

```
UWorld * FChaosVDEditorModeTools::GetWorld() const
```

AST · строки 60–68

```
62 Если (const TSharedPtr<FChaosVDScene> SceneSharedPtr = ScenePtr.Pin())
64   Возвращает SceneSharedPtr->GetUnderlyingWorld()
67 Возвращает nullptr
```

<a id="sym-119309"></a>

## FChaosVDEditorModeTools::FChaosVDEditorModeTools

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.h, строка 12 · prototype

```
FChaosVDEditorModeTools::FChaosVDEditorModeTools(const TWeakPtr<FChaosVDScene> & InScenePtr)
```

[Разбор связанной реализации](symbols-0120.md#sym-119302)

<a id="sym-119310"></a>

## FChaosVDEditorModeTools::GetReferencerName

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.h, строка 14 · prototype

```
FString FChaosVDEditorModeTools::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119303)

<a id="sym-119311"></a>

## FChaosVDEditorModeTools::GetSelectedActors

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.h, строка 15 · prototype

```
USelection * FChaosVDEditorModeTools::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119304)

<a id="sym-119312"></a>

## FChaosVDEditorModeTools::GetSelectedObjects

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.h, строка 16 · prototype

```
USelection * FChaosVDEditorModeTools::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119305)

<a id="sym-119313"></a>

## FChaosVDEditorModeTools::GetSelectedComponents

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.h, строка 17 · prototype

```
USelection * FChaosVDEditorModeTools::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119306)

<a id="sym-119314"></a>

## FChaosVDEditorModeTools::GetEditorSelectionSet

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.h, строка 18 · prototype

```
UTypedElementSelectionSet * FChaosVDEditorModeTools::GetEditorSelectionSet() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119307)

<a id="sym-119315"></a>

## FChaosVDEditorModeTools::GetWorld

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.h, строка 19 · prototype

```
UWorld * FChaosVDEditorModeTools::GetWorld() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119308)

<a id="sym-119316"></a>

## FChaosVDEditorModeTools::GetScene

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEditorModeTools.h, строка 22 · function

```
TWeakPtr<FChaosVDScene> FChaosVDEditorModeTools::GetScene() const
```

AST · строки 22–22

```
22 Возвращает ScenePtr
```

<a id="sym-119317"></a>

## FChaosVDEngine::FChaosVDEngine

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 19 · function

```
FChaosVDEngine::FChaosVDEngine()
```

AST · строки 19–22

```
21 Записывает в InstanceGUID значение FGuid::NewGuid()
```

<a id="sym-119318"></a>

## FChaosVDEngine::~FChaosVDEngine

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 24 · function

```
FChaosVDEngine::~FChaosVDEngine()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-119319"></a>

## FChaosVDEngine::Initialize

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 28 · function

```
void FChaosVDEngine::Initialize()
```

AST · строки 28–65

```
30 Если (bIsInitialized)
32   Завершает вызов без значения
36 Записывает в CurrentScene значение MakeShared<FChaosVDScene>()
37 Вызывает CurrentScene->Initialize()
39 Записывает в PlaybackController значение MakeShared<FChaosVDPlaybackController>(CurrentScene)
40 Вызывает PlaybackController->Initialize()
42 Объявляет — using namespace UE::TraceBasedDebuggers;
43 Если (const TSharedPtr<FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager())
45   Записывает в LiveSessionStoppedDelegateHandle значение RemoteSessionManager->OnSessionRecordingStopped().AddLambda([WeakThis = AsWeak()](TWeakPtr<FSessionInfo> Session) { if (const TSharedPtr<FChaosVDEngine> CVDEngine = WeakThis.Pin()) { if (CVDEngine->HasAnyLiveSessionActive()) { CVDEngine->StopActiveTraceSessions(); if (CVDEngine->PlaybackController) { CVDEngine->PlaybackController->HandleDisconnectedFromSession(); } } } })
62 Вызывает RestoreDataChannelsEnabledStateFromSave()
64 Записывает в bIsInitialized значение true
```

<a id="sym-119320"></a>

## FChaosVDEngine::Initialize::__anonaeb01a3d0102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 46 · function

```
FChaosVDEngine::Initialize::__anonaeb01a3d0102(TWeakPtr<FSessionInfo> Session)
```

Лямбда AST · строки 46–59

```
45 Захват лямбды — [WeakThis = AsWeak()]
47 Если (const TSharedPtr<FChaosVDEngine> CVDEngine = WeakThis.Pin())
49   Если (CVDEngine->HasAnyLiveSessionActive())
51     Вызывает CVDEngine->StopActiveTraceSessions()
53     Если (CVDEngine->PlaybackController)
55       Вызывает CVDEngine->PlaybackController->HandleDisconnectedFromSession()
```

<a id="sym-119321"></a>

## FChaosVDEngine::CloseActiveTraceSessions

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 67 · function

```
void FChaosVDEngine::CloseActiveTraceSessions()
```

AST · строки 67–87

```
69 Объявляет — using namespace UE::TraceBasedDebuggers;
70 Если (const TSharedPtr<FTraceSessionsManager> CVDTraceManager = FChaosVDModule::Get().GetTraceSessionsManager())
72   Перебор — for (FTraceSessionDescriptor& SessionDescriptor : CurrentSessionDescriptors)
74     Вызывает OnTraceSessionClosed().Broadcast(SessionDescriptor)
76     Вызывает CVDTraceManager->CloseSession(SessionDescriptor.SessionName)
77     Записывает в SessionDescriptor.bIsLiveSession значение false
81 Вызывает CurrentSessionDescriptors.Reset()
83 Если (PlaybackController)
85   Вызывает PlaybackController->UnloadCurrentRecording(EChaosVDUnloadRecordingFlags::BroadcastChanges)
```

<a id="sym-119322"></a>

## FChaosVDEngine::CloseSessionByRemoteSessionID

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 89 · function

```
void FChaosVDEngine::CloseSessionByRemoteSessionID(FGuid RemoteSessionID)
```

AST · строки 89–111

```
91 Объявляет — using namespace UE::TraceBasedDebuggers;
92 Объявляет — FTraceSessionDescriptor DescriptorFoundCopy = GetTraceSessionDescriptor(RemoteSessionID);
94 Если (!DescriptorFoundCopy.IsValid())
96   Завершает вызов без значения
99 Если (const TSharedPtr<FTraceSessionsManager> CVDTraceManager = FChaosVDModule::Get().GetTraceSessionsManager())
101   Вызывает CVDTraceManager->CloseSession(DescriptorFoundCopy.SessionName)
104 Вызывает OnTraceSessionClosed().Broadcast(DescriptorFoundCopy)
105 Вызывает CurrentSessionDescriptors.Remove(DescriptorFoundCopy)
107 Если (PlaybackController && CurrentSessionDescriptors.IsEmpty())
109   Вызывает PlaybackController->UnloadCurrentRecording(EChaosVDUnloadRecordingFlags::BroadcastChanges)
```

<a id="sym-119323"></a>

## FChaosVDEngine::StopActiveTraceSessions

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 113 · function

```
void FChaosVDEngine::StopActiveTraceSessions()
```

AST · строки 113–123

```
115 Объявляет — using namespace UE::TraceBasedDebuggers;
116 Если (const TSharedPtr<FTraceSessionsManager> CVDTraceManager = FChaosVDModule::Get().GetTraceSessionsManager())
118   Перебор — for (FTraceSessionDescriptor& SessionDescriptor : CurrentSessionDescriptors)
120     Вызывает CVDTraceManager->StopSession(SessionDescriptor.SessionName)
```

<a id="sym-119324"></a>

## FChaosVDEngine::DeInitialize

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 125 · function

```
void FChaosVDEngine::DeInitialize()
```

AST · строки 125–158

```
127 Если (!bIsInitialized)
129   Завершает вызов без значения
132 Вызывает CurrentScene->DeInitialize()
133 Вызывает CurrentScene.Reset()
134 Вызывает PlaybackController->DeInitialize()
135 Вызывает PlaybackController.Reset()
137 Вызывает CloseActiveTraceSessions()
139 Если (const TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager())
141   Вызывает RemoteSessionManager->OnSessionRecordingStopped().Remove(LiveSessionStoppedDelegateHandle)
144 Записывает в LiveSessionStoppedDelegateHandle значение FDelegateHandle()
146 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
148 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
150   Если (DataChannelStateUpdatedHandle.IsValid())
152     Вызывает Chaos::VisualDebugger::FChaosVDDataChannelsManager::Get().OnChannelStateChanged().Remove(DataChannelStateUpdatedHandle)
157 Записывает в bIsInitialized значение false
```

<a id="sym-119325"></a>

## FChaosVDEngine::RestoreDataChannelsEnabledStateFromSave

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 160 · function

```
void FChaosVDEngine::RestoreDataChannelsEnabledStateFromSave()
```

AST · строки 160–186

```
162 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
164   Объявляет — UChaosVDMiscSettings* MiscSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDMiscSettings>();
165   Если (!MiscSettings)
167     Завершает вызов без значения
170   Объявляет — using namespace Chaos::VisualDebugger;
171   Вызывает FChaosVDDataChannelsManager::Get().EnumerateDataChannels([MiscSettings](const TWeakPtr<FChaosVDOptionalDataChannel>& Channel) { if (TSharedPtr<FChaosVDOptionalDataChannel> LockedChannel = Channel.Pin()) { if (bool* SavedEnabledState = MiscSettings->DataChannelEnabledState.Find(LockedChannel->GetId().ToString())) { LockedChannel->SetChannelEnabled(*SavedEnabledState); } } return true; })
183   Записывает в DataChannelStateUpdatedHandle значение FChaosVDDataChannelsManager::Get().OnChannelStateChanged().AddSP(this, &FChaosVDEngine::UpdateSavedDataChannelsEnabledState)
```

<a id="sym-119326"></a>

## FChaosVDEngine::RestoreDataChannelsEnabledStateFromSave::__anonaeb01a3d0202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 172 · function

```
FChaosVDEngine::RestoreDataChannelsEnabledStateFromSave::__anonaeb01a3d0202(const TWeakPtr<FChaosVDOptionalDataChannel>& Channel)
```

Лямбда AST · строки 172–181

```
171 Захват лямбды — [MiscSettings]
173 Если (TSharedPtr<FChaosVDOptionalDataChannel> LockedChannel = Channel.Pin())
175   Если (bool* SavedEnabledState = MiscSettings->DataChannelEnabledState.Find(LockedChannel->GetId().ToString()))
177     Вызывает LockedChannel->SetChannelEnabled(*SavedEnabledState)
180 Возвращает true
```

<a id="sym-119327"></a>

## FChaosVDEngine::UpdateSavedDataChannelsEnabledState

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 188 · function

```
void FChaosVDEngine::UpdateSavedDataChannelsEnabledState(TWeakPtr<Chaos::VisualDebugger::FChaosVDOptionalDataChannel> DataChannelChanged)
```

AST · строки 188–206

```
190 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
192   Объявляет — UChaosVDMiscSettings* MiscSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDMiscSettings>();
193   Если (!MiscSettings)
195     Завершает вызов без значения
198   Если (TSharedPtr<Chaos::VisualDebugger::FChaosVDOptionalDataChannel> DataChannelPtr = DataChannelChanged.Pin())
200     Записывает в MiscSettings->DataChannelEnabledState.FindOrAdd(DataChannelPtr->GetId().ToString()) значение DataChannelPtr->IsChannelEnabled()
203   Вызывает MiscSettings->SaveConfig()
```

<a id="sym-119328"></a>

## FChaosVDEngine::UpdateRecentFilesList

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 208 · function

```
void FChaosVDEngine::UpdateRecentFilesList(const FString & InFilename)
```

AST · строки 208–235

```
210 Объявляет — UChaosVDMiscSettings* MiscSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDMiscSettings>();
211 Если (!MiscSettings)
213   Завершает вызов без значения
216 Объявляет — FDateTime CurrentTime = FDateTime::UtcNow();
217 Если (FChaosVDRecentFile* RecentProject = MiscSettings->RecentFiles.FindByKey(InFilename))
219   Записывает в RecentProject->LastOpenTime значение CurrentTime
221 Иначе
223   Объявляет — FChaosVDRecentFile RecentFileEntry(InFilename, CurrentTime);
224   Вызывает MiscSettings->RecentFiles.Emplace(RecentFileEntry)
227 Вызывает MiscSettings->RecentFiles.Sort(FChaosVDRecentFile::FRecentFilesSortPredicate())
229 Если (MiscSettings->RecentFiles.Num() > MiscSettings->MaxRecentFilesNum)
231   Вызывает MiscSettings->RecentFiles.SetNum(MiscSettings->MaxRecentFilesNum)
234 Вызывает MiscSettings->SaveConfig()
```

<a id="sym-119329"></a>

## FChaosVDEngine::HasAnyLiveSessionActive

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 237 · function

```
bool FChaosVDEngine::HasAnyLiveSessionActive() const
```

AST · строки 237–240

```
239 Возвращает PlaybackController && PlaybackController->IsPlayingLiveSession()
```

<a id="sym-119330"></a>

## FChaosVDEngine::GetSessionDescriptor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 243 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FChaosVDTraceSessionDescriptor & FChaosVDEngine::GetSessionDescriptor(FGuid) const
```

Границы Ctags · строки 243–247

```
245 Объявляет — static FChaosVDTraceSessionDescriptor InvalidSessionDescriptor;
246 Возвращает InvalidSessionDescriptor
```

<a id="sym-119331"></a>

## FChaosVDEngine::GetTraceSessionDescriptor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 250 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const UE::TraceBasedDebuggers::FTraceSessionDescriptor & FChaosVDEngine::GetTraceSessionDescriptor(FGuid RemoteSessionID) const
```

Границы Ctags · строки 250–260

```
252 Объявляет — using namespace UE::TraceBasedDebuggers;
253 Объявляет — static FTraceSessionDescriptor InvalidSessionDescriptor;
254 Объявляет — const FTraceSessionDescriptor* DescriptorFound = CurrentSessionDescriptors.FindByPredicate([RemoteSessionID](const FTraceSessionDescriptor& InDescriptor) { return RemoteSessionID == InDescriptor.RemoteSessionID; });
259 Возвращает DescriptorFound ? *DescriptorFound : InvalidSessionDescriptor
```

<a id="sym-119332"></a>

## FChaosVDEngine::GetTraceSessionDescriptor::__anonaeb01a3d0302

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 255 · function

```
FChaosVDEngine::GetTraceSessionDescriptor::__anonaeb01a3d0302(const FTraceSessionDescriptor& InDescriptor)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — [RemoteSessionID]
256 Возвращает RemoteSessionID == InDescriptor.RemoteSessionID
```

<a id="sym-119333"></a>

## FChaosVDEngine::GetTraceSessionDescriptors

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 262 · function

```
TArrayView<UE::TraceBasedDebuggers::FTraceSessionDescriptor> FChaosVDEngine::GetTraceSessionDescriptors()
```

AST · строки 262–265

```
264 Возвращает CurrentSessionDescriptors
```

<a id="sym-119334"></a>

## FChaosVDEngine::LoadRecording_Internal

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 267 · function

```
void FChaosVDEngine::LoadRecording_Internal(const TFunction<FString (const TSharedPtr<FChaosVDRecording> &)> & LoadCallback,EChaosVDLoadRecordedDataMode LoadingMode)
```

AST · строки 267–290

```
269 Объявляет — TSharedPtr<FChaosVDRecording> ExistingRecordingInstance = nullptr;
270 Если (LoadingMode == EChaosVDLoadRecordedDataMode::MultiSource && !CurrentSessionDescriptors.IsEmpty())
272   Если (const TSharedPtr<const TraceServices::IAnalysisSession> TraceSession = FChaosVDModule::Get().GetTraceSessionsManager()->GetSession(CurrentSessionDescriptors[0].SessionName))
274     Если (const FChaosVDTraceProvider* ChaosVDProvider = TraceSession->ReadProvider<FChaosVDTraceProvider>(FChaosVDTraceProvider::ProviderName))
276       Записывает в ExistingRecordingInstance значение ChaosVDProvider->GetRecordingForSession()
281 Объявляет — using namespace UE::TraceBasedDebuggers;
282 Объявляет — FTraceSessionDescriptor NewSessionFromFileDescriptor;
283 Записывает в NewSessionFromFileDescriptor.SessionName значение LoadCallback(ExistingRecordingInstance)
284 Записывает в NewSessionFromFileDescriptor.bIsLiveSession значение false
286 Если (NewSessionFromFileDescriptor.IsValid())
288   Вызывает OpenSession(NewSessionFromFileDescriptor, LoadingMode)
```

<a id="sym-119335"></a>

## FChaosVDEngine::LoadRecording

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 292 · function

```
void FChaosVDEngine::LoadRecording(const FString & FilePath,EChaosVDLoadRecordedDataMode LoadingMode)
```

AST · строки 292–316

```
294 Если (LoadingMode == EChaosVDLoadRecordedDataMode::SingleSource)
296   Вызывает CloseActiveTraceSessions()
299 Если (FilePath.EndsWith(TEXT("cvdmulti")))
301   Вызывает LoadCombinedMultiRecording(FilePath)
302   Завершает вызов без значения
305 Объявляет — auto LoadSingleFilePathFromTraceManager = [&FilePath](const TSharedPtr<FChaosVDRecording>& ExistingRecordingInstance) { return FChaosVDModule::Get().GetTraceSessionsManager()->LoadTraceFile(FilePath, /*PreStartAnalysisCallback*/ [ExistingRecordingInstance] { FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr = ExistingRecordingInstance; }); };
314 Вызывает LoadRecording_Internal(LoadSingleFilePathFromTraceManager, LoadingMode)
315 Вызывает UpdateRecentFilesList(FilePath)
```

<a id="sym-119336"></a>

## FChaosVDEngine::LoadRecording::__anonaeb01a3d0402

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 306 · function

```
FChaosVDEngine::LoadRecording::__anonaeb01a3d0402(const TSharedPtr<FChaosVDRecording>& ExistingRecordingInstance)
```

Лямбда AST · строки 306–312

```
305 Захват лямбды — [&FilePath]
307 Возвращает FChaosVDModule::Get().GetTraceSessionsManager()->LoadTraceFile(FilePath, /*PreStartAnalysisCallback*/ [ExistingRecordingInstance] { FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr = ExistingRecordingInstance; })
```

<a id="sym-119337"></a>

## FChaosVDEngine::LoadRecording::__anonaeb01a3d0402::__anonaeb01a3d0502

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 309 · function

```
FChaosVDEngine::LoadRecording::__anonaeb01a3d0402::__anonaeb01a3d0502
```

Лямбда AST · строки 309–311

```
308 Захват лямбды — [ExistingRecordingInstance]
310 Записывает в FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr значение ExistingRecordingInstance
```

<a id="sym-119338"></a>

## FChaosVDEngine::LoadCombinedMultiRecording

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 318 · function

```
void FChaosVDEngine::LoadCombinedMultiRecording(const FString & FilePath)
```

AST · строки 318–355

```
320 Вызывает CloseActiveTraceSessions()
322 Если (!ensure(FilePath.EndsWith(TEXT("cvdmulti"))))
324   Завершает вызов без значения
327 Объявляет — using namespace Chaos::VisualDebugger;
329 Объявляет — TArray<TUniquePtr<IFileHandle>> ExtractedHandles = CombinedTraceFile::GetInnerFileHandles(FilePath);
331 Если (!ensure(!ExtractedHandles.IsEmpty()))
333   Завершает вызов без значения
336 Объявляет — int32 CurrentFileIndex = 0;
337 Перебор — for (TUniquePtr<IFileHandle>& Handle : ExtractedHandles)
339   Объявляет — const FStringFormatOrderedArguments Args {FilePath, FString::FromInt(CurrentFileIndex)};
340   Объявляет — FString SessionName = FString::Format(TEXT("{0}-{1}"), Args);
341   Объявляет — auto LoadSingleFileHandleFromTraceManager = [&Handle, &SessionName](const TSharedPtr<FChaosVDRecording>& ExistingRecordingInstance) { return FChaosVDModule::Get().GetTraceSessionsManager()->LoadTraceFile(MoveTemp(Handle), SessionName, /*PreStartAnalysisCallback*/ [ExistingRecordingInstance] { FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr = ExistingRecordingInstance; }); };
350   Вызывает LoadRecording_Internal(LoadSingleFileHandleFromTraceManager, EChaosVDLoadRecordedDataMode::MultiSource)
351   Операция — CurrentFileIndex++
354 Вызывает UpdateRecentFilesList(FilePath)
```

<a id="sym-119339"></a>

## FChaosVDEngine::LoadCombinedMultiRecording::__anonaeb01a3d0602

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 342 · function

```
FChaosVDEngine::LoadCombinedMultiRecording::__anonaeb01a3d0602(const TSharedPtr<FChaosVDRecording>& ExistingRecordingInstance)
```

Лямбда AST · строки 342–348

```
341 Захват лямбды — [&Handle, &SessionName]
343 Возвращает FChaosVDModule::Get().GetTraceSessionsManager()->LoadTraceFile(MoveTemp(Handle), SessionName, /*PreStartAnalysisCallback*/ [ExistingRecordingInstance] { FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr = ExistingRecordingInstance; })
```

<a id="sym-119340"></a>

## FChaosVDEngine::LoadCombinedMultiRecording::__anonaeb01a3d0602::__anonaeb01a3d0702

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 345 · function

```
FChaosVDEngine::LoadCombinedMultiRecording::__anonaeb01a3d0602::__anonaeb01a3d0702
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — [ExistingRecordingInstance]
346 Записывает в FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr значение ExistingRecordingInstance
```

<a id="sym-119341"></a>

## FChaosVDEngine::ConnectToLiveSession

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 357 · function

```
bool FChaosVDEngine::ConnectToLiveSession(uint32 SessionID,const FString & InSessionAddress,EChaosVDLoadRecordedDataMode LoadingMode)
```

AST · строки 357–392

```
359 Если (LoadingMode == EChaosVDLoadRecordedDataMode::SingleSource)
361   Вызывает CloseActiveTraceSessions()
364 Объявляет — using namespace UE::TraceBasedDebuggers;
365 Объявляет — FTraceSessionDescriptor NewSessionFromFileDescriptor;
367 Записывает в NewSessionFromFileDescriptor.bIsLiveSession значение true
369 Объявляет — TSharedPtr<FChaosVDRecording> ExistingRecordingInstance = nullptr;
370 Если (LoadingMode == EChaosVDLoadRecordedDataMode::MultiSource && PlaybackController)
372   Записывает в ExistingRecordingInstance значение PlaybackController->GetCurrentRecording().Pin()
375 Объявляет — auto PreStartAnalysisCallback = [ExistingRecordingInstance] { FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr = ExistingRecordingInstance; };
380 Записывает в NewSessionFromFileDescriptor.SessionName значение FChaosVDModule::Get().GetTraceSessionsManager()->ConnectToLiveSession(InSessionAddress, SessionID, PreStartAnalysisCallback)
383 Объявляет — bool bSuccess = false;
385 Если (NewSessionFromFileDescriptor.IsValid())
387   Вызывает OpenSession(NewSessionFromFileDescriptor, LoadingMode)
388   Записывает в bSuccess значение true
391 Возвращает bSuccess
```

<a id="sym-119342"></a>

## FChaosVDEngine::ConnectToLiveSession::__anonaeb01a3d0802

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 376 · function

```
FChaosVDEngine::ConnectToLiveSession::__anonaeb01a3d0802
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — [ExistingRecordingInstance]
377 Записывает в FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr значение ExistingRecordingInstance
```

<a id="sym-119343"></a>

## FChaosVDEngine::ConnectToLiveSession_Direct

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 395 · function

```
bool FChaosVDEngine::ConnectToLiveSession_Direct(EChaosVDLoadRecordedDataMode LoadingMode)
```

AST · строки 395–399

```
397 Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%s] This method is no longer supported. Please use the overload that takes a Remote Session ID.", __func__)
398 Возвращает false
```

<a id="sym-119344"></a>

## FChaosVDEngine::ConnectToLiveSession_Direct

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 401 · function

```
bool FChaosVDEngine::ConnectToLiveSession_Direct(FGuid RemoteSessionID,EChaosVDLoadRecordedDataMode LoadingMode)
```

AST · строки 401–437

```
403 Если (LoadingMode == EChaosVDLoadRecordedDataMode::SingleSource)
405   Вызывает CloseActiveTraceSessions()
408 Объявляет — using namespace UE::TraceBasedDebuggers;
409 Объявляет — FTraceSessionDescriptor NewSessionFromFileDescriptor;
411 Записывает в NewSessionFromFileDescriptor.RemoteSessionID значение RemoteSessionID
412 Записывает в NewSessionFromFileDescriptor.bIsLiveSession значение true
414 Объявляет — TSharedPtr<FChaosVDRecording> ExistingRecordingInstance = nullptr;
415 Если (LoadingMode == EChaosVDLoadRecordedDataMode::MultiSource && PlaybackController)
417   Записывает в ExistingRecordingInstance значение PlaybackController->GetCurrentRecording().Pin()
420 Объявляет — auto PreStartAnalysisCallback = [ExistingRecordingInstance] { FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr = ExistingRecordingInstance; };
425 Записывает в NewSessionFromFileDescriptor.SessionName значение FChaosVDModule::Get().GetTraceSessionsManager()->ConnectToLiveSession_Direct(RemoteSessionID, NewSessionFromFileDescriptor.SessionPort, PreStartAnalysisCallback)
428 Объявляет — bool bSuccess = false;
430 Если (NewSessionFromFileDescriptor.IsValid())
432   Вызывает OpenSession(NewSessionFromFileDescriptor, LoadingMode)
433   Записывает в bSuccess значение true
436 Возвращает bSuccess
```

<a id="sym-119345"></a>

## FChaosVDEngine::ConnectToLiveSession_Direct::__anonaeb01a3d0902

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 421 · function

```
FChaosVDEngine::ConnectToLiveSession_Direct::__anonaeb01a3d0902
```

Лямбда AST · строки 421–423

```
420 Захват лямбды — [ExistingRecordingInstance]
422 Записывает в FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr значение ExistingRecordingInstance
```

<a id="sym-119346"></a>

## FChaosVDEngine::ConnectToLiveSession_Relay

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 439 · function

```
bool FChaosVDEngine::ConnectToLiveSession_Relay(FGuid RemoteSessionID,EChaosVDLoadRecordedDataMode LoadingMode)
```

AST · строки 439–475

```
441 Если (LoadingMode == EChaosVDLoadRecordedDataMode::SingleSource)
443   Вызывает CloseActiveTraceSessions()
446 Объявляет — using namespace UE::TraceBasedDebuggers;
447 Объявляет — FTraceSessionDescriptor NewSessionFromFileDescriptor;
449 Записывает в NewSessionFromFileDescriptor.bIsLiveSession значение true
451 Объявляет — TSharedPtr<FChaosVDRecording> ExistingRecordingInstance = nullptr;
452 Если (LoadingMode == EChaosVDLoadRecordedDataMode::MultiSource && PlaybackController)
454   Записывает в ExistingRecordingInstance значение PlaybackController->GetCurrentRecording().Pin()
457 Объявляет — auto PreStartAnalysisCallback = [ExistingRecordingInstance] { FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr = ExistingRecordingInstance; };
462 Записывает в NewSessionFromFileDescriptor.RemoteSessionID значение RemoteSessionID
463 Записывает в NewSessionFromFileDescriptor.SessionName значение FChaosVDModule::Get().GetTraceSessionsManager()->ConnectToLiveSession_Relay(RemoteSessionID, PreStartAnalysisCallback)
466 Объявляет — bool bSuccess = false;
468 Если (NewSessionFromFileDescriptor.IsValid())
470   Вызывает OpenSession(NewSessionFromFileDescriptor, LoadingMode)
471   Записывает в bSuccess значение true
474 Возвращает bSuccess
```

<a id="sym-119347"></a>

## FChaosVDEngine::ConnectToLiveSession_Relay::__anonaeb01a3d0a02

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 458 · function

```
FChaosVDEngine::ConnectToLiveSession_Relay::__anonaeb01a3d0a02
```

Лямбда AST · строки 458–460

```
457 Захват лямбды — [ExistingRecordingInstance]
459 Записывает в FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr значение ExistingRecordingInstance
```

<a id="sym-119348"></a>

## FChaosVDEngine::OpenSession

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 477 · function

```
void FChaosVDEngine::OpenSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & SessionDescriptor,EChaosVDLoadRecordedDataMode LoadingMode)
```

AST · строки 477–487

```
479 Вызывает CurrentSessionDescriptors.Emplace(SessionDescriptor)
481 Если (CurrentSessionDescriptors.Num() <= 1)
483   Вызывает PlaybackController->LoadChaosVDRecordingFromTraceSession(SessionDescriptor)
486 Вызывает OnTraceSessionOpened().Broadcast(SessionDescriptor)
```

<a id="sym-119349"></a>

## FChaosVDEngine::SaveOpenSessionToCombinedFile

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 489 · function

```
bool FChaosVDEngine::SaveOpenSessionToCombinedFile(const FString & InTargetFilePath)
```

AST с фрагментами · строки 489–536

```
491 Если (!ensure(CurrentSessionDescriptors.Num() > 0))
493   Возвращает false
496 Объявляет — IPlatformFile& FileSystem = IPlatformFile::GetPlatformPhysical();
498 Объявляет — TArray<TUniquePtr<IFileHandle>> FilePathsToCombine;
499 Вызывает FilePathsToCombine.Reserve(CurrentSessionDescriptors.Num())
501 Объявляет — using namespace UE::TraceBasedDebuggers;
502 Перебор — for (FTraceSessionDescriptor& SessionDescriptor : CurrentSessionDescriptors)
504   Если (SessionDescriptor.SessionName.EndsWith(TEXT("cvdmulti")))
506     Вызывает UE_LOGF(LogChaosVDEditor, Error, "Failed to combine files, because one of the files is a multi cvd file and that is not supported yet | [%ls]", *SessionDescriptor.SessionName)
507     Возвращает false
510   Объявляет — IFileHandle* ContainerFileHandle = FileSystem.OpenRead(*SessionDescriptor.SessionName);
511   Если (!ContainerFileHandle)
513     Вызывает UE_LOGF(LogChaosVDEditor, Error, "Failed to combine files, because one fo the files cannot be open | [%ls]", *SessionDescriptor.SessionName)
514     Возвращает false
517   Вызывает FilePathsToCombine.Emplace(TUniquePtr<IFileHandle>(ContainerFileHandle))
520 Объявляет — FString FinalFilePath = InTargetFilePath;
522 Если (FinalFilePath.IsEmpty())
524   Объявляет — FString PathPart;
525   Объявляет — FString FilenamePart;
526   Объявляет — FString ExtensionPart;
527   Вызывает FPaths::Split(CurrentSessionDescriptors[0].SessionName, PathPart, FilenamePart, ExtensionPart)
529   Объявляет — FStringFormatOrderedArguments NameArgs { FilenamePart, CurrentSessionDescriptors.Num(),FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S")) };
530   Записывает в FinalFilePath значение FPaths::Combine(PathPart, FString::Format(TEXT("ChaosVD-{0}-Combined-{1}-Sessions-{2}.cvdmulti"), NameArgs))
533 Объявляет — using namespace Chaos::VisualDebugger::CombinedTraceFile;
535 Возвращает ensure(CombineFiles(FilePathsToCombine, FinalFilePath))
```

<a id="sym-119350"></a>

## FChaosVDEngine::CanCombineOpenSessions

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 538 · function

```
bool FChaosVDEngine::CanCombineOpenSessions() const
```

AST · строки 538–555

```
540 Если (CurrentSessionDescriptors.Num() > 1)
542   Объявляет — using namespace UE::TraceBasedDebuggers;
543   Перебор — for (const FTraceSessionDescriptor& Session : CurrentSessionDescriptors)
545     Если (Session.SessionName.EndsWith(TEXT("cvdmulti")))
547       Возвращает false
551   Возвращает true
554 Возвращает false
```

<a id="sym-119351"></a>

## FChaosVDEngine::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDEngine.cpp, строка 557 · function

```
bool FChaosVDEngine::Tick(float DeltaTime)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 557–560

```
559 Возвращает true
```

<a id="sym-119352"></a>

## FChaosVDExtractedGeometryDataHandle::SetGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDExtractedGeometryDataHandle.cpp, строка 7 · function

```
void FChaosVDExtractedGeometryDataHandle::SetGeometryKey(const uint32 Key)
```

Выполняет присваивание GeometryKey из Key. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в GeometryKey значение Key
```

<a id="sym-119353"></a>

## FChaosVDExtractedGeometryDataHandle::GetTypeName

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDExtractedGeometryDataHandle.cpp, строка 12 · function

```
FName FChaosVDExtractedGeometryDataHandle::GetTypeName() const
```

AST · строки 12–19

```
14 Объявляет — using namespace Chaos;
16 Объявляет — static FName InvalidName = TEXT("Invalid");
18 Возвращает ImplicitObject ? GetImplicitObjectTypeName(GetInnerType(ImplicitObject->GetType())) : InvalidName
```

<a id="sym-119354"></a>

## Chaos::VisualDebugger::SetTriangleAttributes

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 52 · function

```
void Chaos::VisualDebugger::SetTriangleAttributes(const UE::Geometry::FMeshShapeGenerator & Generator,FDynamicMesh3 & OutDynamicMesh,int32 AppendedTriangleID,int32 GeneratorTriangleIndex)
```

AST · строки 52–66

```
54 Объявляет — UE::Geometry::FDynamicMeshUVOverlay* UVOverlay = OutDynamicMesh.Attributes()->PrimaryUV();
55 Объявляет — UE::Geometry::FDynamicMeshNormalOverlay* NormalOverlay = OutDynamicMesh.Attributes()->PrimaryNormals();
57 Если (UVOverlay &&Generator.TriangleUVs.IsValidIndex(GeneratorTriangleIndex))
59   Вызывает UVOverlay->SetTriangle(AppendedTriangleID, Generator.TriangleUVs[GeneratorTriangleIndex])
62 Если (ensure(NormalOverlay && Generator.TriangleUVs.IsValidIndex(GeneratorTriangleIndex)))
64   Вызывает NormalOverlay->SetTriangle(AppendedTriangleID, Generator.TriangleNormals[GeneratorTriangleIndex])
```

<a id="sym-119355"></a>

## Chaos::VisualDebugger::HandleTriangleAddedToDynamicMesh

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 68 · function

```
void Chaos::VisualDebugger::HandleTriangleAddedToDynamicMesh(const UE::Geometry::FMeshShapeGenerator & Generator,FDynamicMesh3 & OutDynamicMesh,int32 TriangleIDResult,int32 GroupID,int32 GeneratorTriangleIndex,int32 & OutSkippedTriangles,bool bAttemptToFixNoManifoldError=true)
```

AST · строки 68–113

```
72 Объявляет — const bool bHasUnhandledError = TriangleIDResult < 0 ? true : (TriangleIDResult + OutSkippedTriangles) != GeneratorTriangleIndex;
74 Если (!bHasUnhandledError)
76   Вызывает SetTriangleAttributes(Generator, OutDynamicMesh, TriangleIDResult, GeneratorTriangleIndex)
77   Завершает вызов без значения
80 Если (TriangleIDResult == FDynamicMesh3::NonManifoldID && bAttemptToFixNoManifoldError)
85   Объявляет — const UE::Geometry::FIndex3i& TriangleData = Generator.Triangles[GeneratorTriangleIndex];
86   Объявляет — UE::Geometry::FIndex3i DuplicatedVertices( OutDynamicMesh.AppendVertex(OutDynamicMesh.GetVertex(TriangleData.A)), OutDynamicMesh.AppendVertex(OutDynamicMesh.GetVertex(TriangleData.B)), OutDynamicMesh.AppendVertex(OutDynamicMesh.GetVertex(TriangleData.C)) );
92   Объявляет — const int32 RepairedTriangleID = OutDynamicMesh.AppendTriangle(DuplicatedVertices, GroupID);
94   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "Failed to add triangle | [%d] but expected [%d] | Attempting to fix it ... Repaired triangle ID [%d]", TriangleIDResult, GeneratorTriangleIndex, RepairedTriangleID)
97   Объявляет — constexpr bool bShouldAttemptToFixNoManifoldError = false;
98   Вызывает HandleTriangleAddedToDynamicMesh(Generator, OutDynamicMesh, RepairedTriangleID, GroupID, GeneratorTriangleIndex, OutSkippedTriangles, bShouldAttemptToFixNoManifoldError)
99   Завершает вызов без значения
102 Если (TriangleIDResult == FDynamicMesh3::DuplicateTriangleID)
104   Операция — OutSkippedTriangles++
105   Вызывает UE_LOGF(LogTemp, Verbose, "Failed to add triangle | [%d] but expected [%d] | Ignoring Duplicated triangle.", TriangleIDResult, GeneratorTriangleIndex)
106   Завершает вызов без значения
109 Операция — OutSkippedTriangles++
110 Вызывает UE_LOGF(LogTemp, Error, "Failed to add triangle | [%d] but expected [%d]. This geometry will have missing triangles.", TriangleIDResult, GeneratorTriangleIndex)
112 Вызывает ensure(!bHasUnhandledError)
```

<a id="sym-119356"></a>

## Chaos::VisualDebugger::GenerateDynamicMeshFromGenerator

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 115 · function

```
void Chaos::VisualDebugger::GenerateDynamicMeshFromGenerator(const UE::Geometry::FMeshShapeGenerator & Generator,FDynamicMesh3 & OutDynamicMesh)
```

AST · строки 115–170

```
117 Вызывает OutDynamicMesh.Clear()
119 Вызывает OutDynamicMesh.EnableTriangleGroups()
121 Если (ensure(Generator.HasAttributes()))
123   Вызывает OutDynamicMesh.EnableAttributes()
125 Иначе
127   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Attempted to created a mesh using a generator without attributes. CVD Meshes requiere attributes, this should have not happened.", ANSI_TO_TCHAR(__FUNCTION__))
128   Завершает вызов без значения
131 Объявляет — const int32 NumVerts = Generator.Vertices.Num();
132 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVerts; ++VertexIndex)
134   Вызывает OutDynamicMesh.AppendVertex(Generator.Vertices[VertexIndex])
137 Если (Cvars::bDisableUVsSupport)
140   Вызывает OutDynamicMesh.Attributes()->SetNumUVLayers(0)
142 Иначе
142   Если (UE::Geometry::FDynamicMeshUVOverlay* UVOverlay = OutDynamicMesh.Attributes()->PrimaryUV())
144     Объявляет — const int32 NumUVs = Generator.UVs.Num();
145     Цикл — for (int32 UVIndex = 0; UVIndex < NumUVs; ++UVIndex)
147       Вызывает UVOverlay->AppendElement(Generator.UVs[UVIndex])
151 Если (UE::Geometry::FDynamicMeshNormalOverlay* NormalOverlay = OutDynamicMesh.Attributes()->PrimaryNormals())
153   Объявляет — const int32 NumNormals = Generator.Normals.Num();
154   Цикл — for (int32 NormalIndex = 0; NormalIndex < NumNormals; ++NormalIndex)
156     Вызывает NormalOverlay->AppendElement(Generator.Normals[NormalIndex])
160 Объявляет — int32 SkippedTriangles = 0;
161 Объявляет — const int32 NumTris = Generator.Triangles.Num();
162 Цикл — for (int32 GeneratorTriangleIndex = 0; GeneratorTriangleIndex < NumTris; ++GeneratorTriangleIndex)
164   Объявляет — const int32 PolygonGroupID = Generator.TrianglePolygonIDs.Num() > 0 ? 1 + Generator.TrianglePolygonIDs[GeneratorTriangleIndex] : 0;
165   Объявляет — const int32 ResultingTriangleID = OutDynamicMesh.AppendTriangle(Generator.Triangles[GeneratorTriangleIndex], PolygonGroupID);
167   Объявляет — constexpr bool bShouldAttemptToFixNoManifoldError = true;
168   Вызывает HandleTriangleAddedToDynamicMesh(Generator, OutDynamicMesh, ResultingTriangleID, PolygonGroupID, GeneratorTriangleIndex, SkippedTriangles, bShouldAttemptToFixNoManifoldError)
```

<a id="sym-119357"></a>

## FChaosVDGeometryBuilder::~FChaosVDGeometryBuilder

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 173 · function

```
FChaosVDGeometryBuilder::~FChaosVDGeometryBuilder()
```

Передаёт управление DeInitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает DeInitialize()
```

<a id="sym-119358"></a>

## FChaosVDGeometryBuilder::CachePreBuiltMeshes

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 178 · function

```
void FChaosVDGeometryBuilder::CachePreBuiltMeshes()
```

AST · строки 178–190

```
180 Объявляет — using namespace Chaos;
181 Если (UChaosVDCoreSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCoreSettings>())
187   Вызывает StaticMeshCacheMap.Add(ImplicitObjectType::Box, Settings->BoxMesh.Get())
188   Вызывает StaticMeshCacheMap.Add(ImplicitObjectType::Sphere, Settings->SphereMesh.Get())
```

<a id="sym-119359"></a>

## FChaosVDGeometryBuilder::Initialize

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 192 · function

```
void FChaosVDGeometryBuilder::Initialize(const TWeakPtr<FChaosVDScene> & ChaosVDScene)
```

AST · строки 192–277

```
194 Если (!ChaosVDScene.Pin())
196   Завершает вызов без значения
199 Записывает в SceneWeakPtr значение ChaosVDScene
201 Объявляет — auto ProcessMeshComponent = [WeakThis = AsWeak()](uint32 GeometryKey, const TWeakObjectPtr<UMeshComponent> Object) { const TSharedPtr<FChaosVDGeometryBuilder> GeometryBuilder = WeakThis.Pin(); if (!GeometryBuilder) { UE_LOGF(LogChaosVDEditor, Verbose, " [%ls] Failed to update mesh for Handle | Geometry Key [%u] | Geometry Builder is invalid", ANSI_TO_TCHAR(__FUNCTION__), GeometryKey); // If the builder is no longer valid, just consume the request return true; } return GeometryBuilder->ApplyMeshToComponentFromKey(Object, GeometryKey); };
215 Объявляет — auto ShouldProcessObjectsForKey = [WeakThis = AsWeak()](uint32 GeometryKey) { if (const TSharedPtr<FChaosVDGeometryBuilder> GeometryBuilder = WeakThis.Pin()) { return GeometryBuilder->HasGeometryInCache(GeometryKey); } return false; };
225 Объявляет — auto UpdateMeshMaterialForComponent = [WeakThis = AsWeak()](const TWeakObjectPtr<UMeshComponent> Object) { const TSharedPtr<FChaosVDGeometryBuilder> GeometryBuilder = WeakThis.Pin(); if (!GeometryBuilder) { UE_LOGF(LogChaosVDEditor, Verbose, " [%ls] Failed to Create Material for Mesh | Geometry builder is no longer valid ", ANSI_TO_TCHAR(__FUNCTION__)); // If the builder is no longer valid, just consume the request return true; } UMeshComponent* MeshComponent = Object.Get(); if (IChaosVDGeometryComponent* CVDMeshComponent = Cast<IChaosVDGeometryComponent>(MeshComponent)) { GeometryBuilder->SetMeshComponentMaterial(CVDMeshComponent); } return true; };
244 Объявляет — auto LaunchGeometryGenerationTaskDeferred = [](TSharedPtr<FChaosVDGeometryGenerationTask> GeometryGenerationTask) { if(GeometryGenerationTask) { GeometryGenerationTask->TaskHandle = UE::Tasks::Launch(TEXT("GeometryGeneration"), [GeometryGenerationTask]() { if (GeometryGenerationTask) { if (GeometryGenerationTask->IsCanceled()) { return; } GeometryGenerationTask->GenerateGeometry(); } }); } return true; };
265 Записывает в MeshComponentsWaitingForGeometry значение MakeUnique<FObjectsWaitingGeometryList<FMeshComponentWeakPtr>>(ProcessMeshComponent, NSLOCTEXT("ChaosVisualDebugger", "GeometryGenNotification","Mesh Components"), ShouldProcessObjectsForKey)
266 Записывает в MeshComponentsWaitingForMaterial значение MakeUnique<FObjectsWaitingProcessingQueue<FMeshComponentWeakPtr>>(UpdateMeshMaterialForComponent, NSLOCTEXT("ChaosVisualDebugger", "GeometryMaterialNotification","Component Materials"))
267 Записывает в GeometryTasksPendingLaunch значение MakeUnique<FObjectsWaitingProcessingQueue<TSharedPtr<FChaosVDGeometryGenerationTask>>>(LaunchGeometryGenerationTaskDeferred, NSLOCTEXT("ChaosVisualDebugger", "GeometryTaskLauchNotification","Static Meshes"))
269 Записывает в GameThreadTickDelegate значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FChaosVDGeometryBuilder::GameThreadTick))
271 Объявляет — constexpr int32 MeshPendingDisposalContainerDefaultSize = 500;
272 Вызывает MeshComponentsPendingDisposal.Reserve(MeshPendingDisposalContainerDefaultSize)
274 Вызывает CachePreBuiltMeshes()
276 Записывает в bInitialized значение true
```

<a id="sym-119360"></a>

## FChaosVDGeometryBuilder::Initialize::__anona3cb471a0102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 202 · function

```
FChaosVDGeometryBuilder::Initialize::__anona3cb471a0102(uint32 GeometryKey, const TWeakObjectPtr<UMeshComponent> Object)
```

Лямбда AST · строки 202–213

```
201 Захват лямбды — [WeakThis = AsWeak()]
203 Объявляет — const TSharedPtr<FChaosVDGeometryBuilder> GeometryBuilder = WeakThis.Pin();
204 Если (!GeometryBuilder)
206   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, " [%ls] Failed to update mesh for Handle | Geometry Key [%u] | Geometry Builder is invalid", ANSI_TO_TCHAR(__FUNCTION__), GeometryKey)
209   Возвращает true
212 Возвращает GeometryBuilder->ApplyMeshToComponentFromKey(Object, GeometryKey)
```

<a id="sym-119361"></a>

## FChaosVDGeometryBuilder::Initialize::__anona3cb471a0202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 216 · function

```
FChaosVDGeometryBuilder::Initialize::__anona3cb471a0202(uint32 GeometryKey)
```

Лямбда AST · строки 216–223

```
215 Захват лямбды — [WeakThis = AsWeak()]
217 Если (const TSharedPtr<FChaosVDGeometryBuilder> GeometryBuilder = WeakThis.Pin())
219   Возвращает GeometryBuilder->HasGeometryInCache(GeometryKey)
222 Возвращает false
```

<a id="sym-119362"></a>

## FChaosVDGeometryBuilder::Initialize::__anona3cb471a0302

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 226 · function

```
FChaosVDGeometryBuilder::Initialize::__anona3cb471a0302(const TWeakObjectPtr<UMeshComponent> Object)
```

Лямбда AST · строки 226–242

```
225 Захват лямбды — [WeakThis = AsWeak()]
227 Объявляет — const TSharedPtr<FChaosVDGeometryBuilder> GeometryBuilder = WeakThis.Pin();
228 Если (!GeometryBuilder)
230   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, " [%ls] Failed to Create Material for Mesh | Geometry builder is no longer valid ", ANSI_TO_TCHAR(__FUNCTION__))
233   Возвращает true
236 Объявляет — UMeshComponent* MeshComponent = Object.Get();
237 Если (IChaosVDGeometryComponent* CVDMeshComponent = Cast<IChaosVDGeometryComponent>(MeshComponent))
239   Вызывает GeometryBuilder->SetMeshComponentMaterial(CVDMeshComponent)
241 Возвращает true
```

<a id="sym-119363"></a>

## FChaosVDGeometryBuilder::Initialize::__anona3cb471a0402

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 245 · function

```
FChaosVDGeometryBuilder::Initialize::__anona3cb471a0402(TSharedPtr<FChaosVDGeometryGenerationTask> GeometryGenerationTask)
```

Лямбда AST · строки 245–263

```
244 Захват лямбды — []
246 Если (GeometryGenerationTask)
248   Записывает в GeometryGenerationTask->TaskHandle значение UE::Tasks::Launch(TEXT("GeometryGeneration"), [GeometryGenerationTask]() { if (GeometryGenerationTask) { if (GeometryGenerationTask->IsCanceled()) { return; } GeometryGenerationTask->GenerateGeometry(); } })
262 Возвращает true
```

<a id="sym-119364"></a>

## FChaosVDGeometryBuilder::Initialize::__anona3cb471a0402::__anona3cb471a0502

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 250 · function

```
FChaosVDGeometryBuilder::Initialize::__anona3cb471a0402::__anona3cb471a0502()
```

Лямбда AST · строки 250–259

```
249 Захват лямбды — [GeometryGenerationTask]
251 Если (GeometryGenerationTask)
253   Если (GeometryGenerationTask->IsCanceled())
255     Завершает вызов без значения
257   Вызывает GeometryGenerationTask->GenerateGeometry()
```

<a id="sym-119365"></a>

## FChaosVDGeometryBuilder::DeInitialize

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 279 · function

```
void FChaosVDGeometryBuilder::DeInitialize()
```

AST · строки 279–343

```
281 Если (!bInitialized)
283   Завершает вызов без значения
286 Объявляет — constexpr float MaxAmountOfWork = 1.0f;
287 Объявляет — const int32 WorkRemaining = GeometryBeingGeneratedByKey.Num() + StaticMeshCacheMap.Num();
288 Объявляет — const float PercentagePerElement = 1.0f / static_cast<float>(WorkRemaining);
290 Объявляет — FScopedSlowTask CleaningGeometrySlowTask(MaxAmountOfWork, NSLOCTEXT("ChaosVisualDebugger", "DeInitializeGeometrybuilderSlowTask", "Deinitialiing GeometryBuilder"));
292 Вызывает FTSTicker::RemoveTicker(GameThreadTickDelegate)
294 Объявляет — int32 TasksFailedToCancelNum = 0;
296 Перебор — for (const TPair<uint32, TSharedPtr<FChaosVDGeometryGenerationTask>>& TaskWithID : GeometryBeingGeneratedByKey)
298   Если (TaskWithID.Value)
300     Вызывает TaskWithID.Value->CancelTask()
303   Если (!TaskWithID.Value->TaskHandle.Wait(FTimespan::FromSeconds(10.0f)))
305     Операция — TasksFailedToCancelNum++
308   Вызывает CleaningGeometrySlowTask.EnterProgressFrame(PercentagePerElement)
311 Если (TasksFailedToCancelNum > 0)
313   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Failed to cancel [%d] tasks", ANSI_TO_TCHAR(__FUNCTION__), TasksFailedToCancelNum)
316 Вызывает GeometryBeingGeneratedByKey.Reset()
318 Вызывает FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.RemoveAll(this)
320 Перебор — for (const TPair<uint32, TObjectPtr<UStaticMesh>>& StaticMeshByKey : StaticMeshCacheMap)
322   Объявляет — const TObjectPtr<UStaticMesh>& StaticMesh = StaticMeshByKey.Value;
323   Если (StaticMesh && !StaticMesh->IsAsset())
325     Вызывает StaticMesh->ClearFlags(RF_Standalone)
326     Вызывает StaticMesh->MarkAsGarbage()
328   Вызывает CleaningGeometrySlowTask.EnterProgressFrame(PercentagePerElement)
331 Вызывает MeshComponentsPendingDisposal.Reset()
332 Вызывает TranslucentMirroredInstancedMeshComponentByGeometryKey.Reset()
333 Вызывает MirroredInstancedMeshComponentByGeometryKey.Reset()
334 Вызывает TranslucentInstancedMeshComponentByGeometryKey.Reset()
335 Вызывает InstancedMeshComponentByGeometryKey.Reset()
336 Вызывает GeometryTasksPendingLaunch.Reset()
337 Вызывает MeshComponentsWaitingForMaterial.Reset()
338 Вызывает MeshComponentsWaitingForGeometry.Reset()
339 Вызывает StaticMeshCacheMap.Reset()
340 Вызывает SourceGeometryCache.Reset()
342 Записывает в bInitialized значение false
```

<a id="sym-119366"></a>

## FChaosVDGeometryBuilder::CreateMeshesFromImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 345 · function

```
void FChaosVDGeometryBuilder::CreateMeshesFromImplicitObject(const Chaos::FImplicitObject * InImplicitObject,TArray<TPair<TSharedPtr<FChaosVDExtractedGeometryDataHandle>,TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>>> & OutMeshDataHandles,Chaos::VD::FChaosVDImplicitObjectView * Root,int32 AvailableShapeDataNum,const int32 DesiredLODCount,const Chaos::FRigidTransform3 & InTransform,const int32 MeshIndex)
```

Передаёт управление CreateMeshesFromImplicit_Internal с аргументами InImplicitObject, InImplicitObject, OutMeshDataHandles, Root, DesiredLODCount, InTransform, MeshIndex, AvailableShapeDataNum. Сам вызов записан как отдельная инструкция.

AST · строки 345–349

```
348 Вызывает CreateMeshesFromImplicit_Internal(InImplicitObject, InImplicitObject, OutMeshDataHandles, Root, DesiredLODCount, InTransform, MeshIndex, AvailableShapeDataNum)
```

<a id="sym-119367"></a>

## FChaosVDGeometryBuilder::AddReferencedObjects

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 351 · function

```
void FChaosVDGeometryBuilder::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 351–355

```
353 Вызывает Collector.AddStableReferenceMap(StaticMeshCacheMap)
354 Вызывает Collector.AddReferencedObjects(MeshComponentsPendingDisposal)
```

<a id="sym-119368"></a>

## FChaosVDGeometryBuilder::DoesImplicitContainType

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 357 · function

```
bool FChaosVDGeometryBuilder::DoesImplicitContainType(const Chaos::FImplicitObject * InImplicitObject,const Chaos::EImplicitObjectType ImplicitTypeToCheck)
```

AST · строки 357–394

```
359 Объявляет — using namespace Chaos;
361 Если (!InImplicitObject)
363   Возвращает false
366 Объявляет — const EImplicitObjectType InnerType = GetInnerType(InImplicitObject->GetType());
368 Выбор ветви — switch (InnerType)
370   Ветка ImplicitObjectType::Union
371   Ветка ImplicitObjectType::UnionClustered
373     Если (const FImplicitObjectUnion* Union = InImplicitObject->template AsA<FImplicitObjectUnion>())
375       Объявляет — const TArray<Chaos::FImplicitObjectPtr>& UnionObjects = Union->GetObjects();
376       Перебор — for (const FImplicitObjectPtr& UnionImplicit : UnionObjects)
378         Если (DoesImplicitContainType(UnionImplicit.GetReference(), ImplicitTypeToCheck))
380           Возвращает true
384     Возвращает false
386   Ветка ImplicitObjectType::Transformed
388     Объявляет — const TImplicitObjectTransformed<FReal, 3>* Transformed = InImplicitObject->template GetObject<TImplicitObjectTransformed<FReal, 3>>();
389     Возвращает DoesImplicitContainType(Transformed->GetTransformedObject(), ImplicitTypeToCheck)
391   Ветка default
392     Возвращает InnerType == ImplicitTypeToCheck
```

<a id="sym-119369"></a>

## FChaosVDGeometryBuilder::HasNegativeScale

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 396 · function

```
bool FChaosVDGeometryBuilder::HasNegativeScale(const Chaos::FRigidTransform3 & InTransform)
```

AST · строки 396–400

```
398 Объявляет — const FVector ScaleSignVector = InTransform.GetScale3D().GetSignVector();
399 Возвращает ScaleSignVector.X * ScaleSignVector.Y * ScaleSignVector.Z < 0
```

<a id="sym-119370"></a>

## FChaosVDGeometryBuilder::CreateMeshesFromImplicit_Internal

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 402 · function

```
void FChaosVDGeometryBuilder::CreateMeshesFromImplicit_Internal(const Chaos::FImplicitObject * InRootImplicitObject,const Chaos::FImplicitObject * InLeafImplicitObject,TArray<TPair<TSharedPtr<FChaosVDExtractedGeometryDataHandle>,TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>>> & OutMeshDataHandles,Chaos::VD::FChaosVDImplicitObjectView * Root,const int32 DesiredLODCount,const Chaos::FRigidTransform3 & InTransform,const int32 ParentShapeInstanceIndex,int32 AvailableShapeDataNum)
```

AST · строки 402–471

```
404 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChaosVDGeometryBuilder::CreateMeshesFromImplicit_Internal)
406 Объявляет — using namespace Chaos;
408 Объявляет — const EImplicitObjectType InnerType = GetInnerType(InLeafImplicitObject->GetType());
410 Объявляет — TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView> ImplicitView = MakeShared<Chaos::VD::FChaosVDImplicitObjectView>();
411 Записывает в ImplicitView->ImplicitObjectType значение InnerType
413 Вызывает Root->AddChild(ImplicitView)
415 Если (InnerType == ImplicitObjectType::Union || InnerType == ImplicitObjectType::UnionClustered)
417   Если (const FImplicitObjectUnion* Union = InLeafImplicitObject->template AsA<FImplicitObjectUnion>())
419     Объявляет — const bool bIsRootUnion = InRootImplicitObject == InLeafImplicitObject;
421     Объявляет — const bool bIsCluster = InnerType == ImplicitObjectType::UnionClustered;
423     Цикл — for (int32 ObjectIndex = 0; ObjectIndex < Union->GetObjects().Num(); ++ObjectIndex)
425       Объявляет — const FImplicitObjectPtr& UnionImplicit = Union->GetObjects()[ObjectIndex];
427       Объявляет — int32 CurrentShapeInstanceIndex = ParentShapeInstanceIndex;
429       Если (bIsRootUnion)
431         Если (bIsCluster)
435           Объявляет — constexpr int32 SingleShapeInstanceDataIndex = 0;
436           Записывает в CurrentShapeInstanceIndex значение AvailableShapeDataNum == 1 ? SingleShapeInstanceDataIndex : ParentShapeInstanceIndex
438         Иначе
441           Записывает в CurrentShapeInstanceIndex значение ObjectIndex
445       Вызывает CreateMeshesFromImplicit_Internal(InRootImplicitObject, UnionImplicit.GetReference(), OutMeshDataHandles, ImplicitView.Get(), DesiredLODCount, InTransform, CurrentShapeInstanceIndex, AvailableShapeDataNum)
449   Завершает вызов без значения
452 Если (InnerType == ImplicitObjectType::Transformed)
454   Если (const TImplicitObjectTransformed<FReal, 3>* Transformed = InLeafImplicitObject->template GetObject<TImplicitObjectTransformed<FReal, 3>>())
457     Вызывает CreateMeshesFromImplicit_Internal(InRootImplicitObject, Transformed->GetTransformedObject(), OutMeshDataHandles, ImplicitView.Get(), DesiredLODCount, Transformed->GetTransform(), ParentShapeInstanceIndex, AvailableShapeDataNum)
460   Завершает вызов без значения
463 Если (const TSharedPtr<FChaosVDExtractedGeometryDataHandle> MeshDataHandle = ExtractGeometryDataForImplicit(InLeafImplicitObject, InTransform))
465   Вызывает MeshDataHandle->SetImplicitObject(InLeafImplicitObject)
466   Вызывает MeshDataHandle->SetShapeInstanceIndex(ParentShapeInstanceIndex)
467   Вызывает MeshDataHandle->SetRootImplicitObject(InRootImplicitObject)
469   Вызывает OutMeshDataHandles.Add(TPair<TSharedPtr<FChaosVDExtractedGeometryDataHandle>, TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>>(MeshDataHandle, ImplicitView))
```

<a id="sym-119371"></a>

## FChaosVDGeometryBuilder::HasGeometryInCache

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 473 · function

```
bool FChaosVDGeometryBuilder::HasGeometryInCache(uint32 GeometryKey)
```

AST · строки 473–477

```
475 Объявляет — FReadScopeLock ReadLock(GeometryCacheRWLock);
476 Возвращает HasGeometryInCache_AssumesLocked(GeometryKey)
```

<a id="sym-119372"></a>

## FChaosVDGeometryBuilder::HasGeometryInCache_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 479 · function

```
bool FChaosVDGeometryBuilder::HasGeometryInCache_AssumesLocked(uint32 GeometryKey) const
```

Возвращает результат StaticMeshCacheMap.Contains с аргументами GeometryKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–482

```
481 Возвращает StaticMeshCacheMap.Contains(GeometryKey)
```

<a id="sym-119373"></a>

## FChaosVDGeometryBuilder::GetCachedMeshForImplicit

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 484 · function

```
UStaticMesh * FChaosVDGeometryBuilder::GetCachedMeshForImplicit(const uint32 GeometryCacheKey)
```

AST · строки 484–492

```
486 Если (const TObjectPtr<UStaticMesh>* MeshPtrPtr = StaticMeshCacheMap.Find(GeometryCacheKey))
488   Возвращает MeshPtrPtr->Get()
491 Возвращает nullptr
```

<a id="sym-119374"></a>

## FChaosVDGeometryBuilder::CreateAndCacheStaticMesh

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 494 · function

```
UStaticMesh * FChaosVDGeometryBuilder::CreateAndCacheStaticMesh(const uint32 GeometryCacheKey,UE::Geometry::FMeshShapeGenerator & MeshGenerator,const int32 LODsToGenerateNum)
```

AST · строки 494–584

```
497 Объявляет — FReadScopeLock ReadLock(GeometryCacheRWLock);
498 Если (TObjectPtr<UStaticMesh>* StaticMeshPtrPtr = StaticMeshCacheMap.Find(GeometryCacheKey))
500   Возвращает *StaticMeshPtrPtr
507 Объявляет — UStaticMesh* MainStaticMesh = NewObject<UStaticMesh>();
508 Вызывает MainStaticMesh->GetStaticMaterials().Add(FStaticMaterial())
510 Объявляет — const int32 MeshDescriptionsToGenerate = LODsToGenerateNum + 1;
512 Объявляет — TArray<const FMeshDescription*> LODDescriptions;
513 Вызывает LODDescriptions.Reserve(MeshDescriptionsToGenerate)
515 Вызывает MainStaticMesh->SetNumSourceModels(MeshDescriptionsToGenerate)
517 Объявляет — FDynamicMesh3 DynamicMesh;
519 Если (Chaos::VisualDebugger::Cvars::bUseCVDDynamicMeshGenerator)
521   Вызывает Chaos::VisualDebugger::GenerateDynamicMeshFromGenerator(MeshGenerator.Generate(), DynamicMesh)
523 Иначе
525   Вызывает DynamicMesh.Copy(&MeshGenerator.Generate())
528 Цикл — for (int32 i = 0; i < MeshDescriptionsToGenerate; i++)
530   Если (i > 0)
532     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChaosVDGeometryBuilder::CreateAndCacheStaticMesh_LOD)
534     Объявляет — const int32 DesiredTriangleCount = DynamicMesh.TriangleCount() / (i * 2);
536     Объявляет — UE::Geometry::FMeshConstraints Constraints;
537     Вызывает UE::Geometry::FMeshConstraintsUtil::ConstrainAllBoundariesAndSeams(Constraints, DynamicMesh, UE::Geometry::EEdgeRefineFlags::NoFlip, UE::Geometry::EEdgeRefineFlags::NoConstraint, UE::Geometry::EEdgeRefineFlags::NoConstraint, false, false, true)
541     Объявляет — UE::Geometry::FQEMSimplification Simplifier(&DynamicMesh);
542     Вызывает Simplifier.SetExternalConstraints(MoveTemp(Constraints))
543     Вызывает Simplifier.SimplifyToTriangleCount(DesiredTriangleCount)
546   Объявляет — FMeshDescription* MeshDescription = new FMeshDescription();
547   Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
548   Вызывает Attributes.Register()
550   Объявляет — FDynamicMeshToMeshDescription Converter;
551   Вызывает Converter.Convert(&DynamicMesh, *MeshDescription, true)
552   Вызывает LODDescriptions.Add(MeshDescription)
556 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChaosVDGeometryBuilder::CreateAndCacheStaticMesh_BUILD)
557 Объявляет — UStaticMesh::FBuildMeshDescriptionsParams Params;
558 Записывает в Params.bUseHashAsGuid значение true
559 Записывает в Params.bMarkPackageDirty значение false
560 Записывает в Params.bBuildSimpleCollision значение false
561 Записывает в Params.bCommitMeshDescription значение false
562 Записывает в Params.bFastBuild значение true
564 Записывает в MainStaticMesh->GetNaniteSettings().bEnabled значение true
565 Вызывает MainStaticMesh->BuildFromMeshDescriptions(LODDescriptions, Params)
567 Вызывает MainStaticMesh->SetAutoComputeLODScreenSize(true)
571 Объявляет — FWriteScopeLock WriteLock(GeometryCacheRWLock);
572 Вызывает StaticMeshCacheMap.Add(GeometryCacheKey, MainStaticMesh)
575 Перебор — for (const FMeshDescription* Desc : LODDescriptions)
577   Операция — delete Desc
578   Записывает в Desc значение nullptr
581 Вызывает LODDescriptions.Reset()
583 Возвращает MainStaticMesh
```

<a id="sym-119375"></a>

## FChaosVDGeometryBuilder::SetMeshComponentMaterial

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 585 · function

```
void FChaosVDGeometryBuilder::SetMeshComponentMaterial(IChaosVDGeometryComponent * GeometryComponent)
```

AST · строки 585–606

```
587 Если (!GeometryComponent)
589   Завершает вызов без значения
594 Если (GeometryComponent->GetIsDestroyed())
596   Завершает вызов без значения
599 Объявляет — UMaterialInterface* Material = ComponentMeshPool.GetMaterialForType(GeometryComponent->GetMaterialType());
600 Вызывает ensure(Material)
602 Если (UMeshComponent* AsMeshComponent = Cast<UMeshComponent>(GeometryComponent))
604   Вызывает AsMeshComponent->SetMaterial(0, Material)
```

<a id="sym-119376"></a>

## FChaosVDGeometryBuilder::HandleNewGeometryData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 608 · function

```
void FChaosVDGeometryBuilder::HandleNewGeometryData(const Chaos::FConstImplicitObjectPtr & Geometry,const uint32 GeometryID)
```

AST · строки 608–647

```
610 Если (!Geometry)
612   Завершает вызов без значения
623 Вызывает Geometry->VisitObjects([this](const Chaos::FImplicitObject* Implicit, const Chaos::FRigidTransform3& Transform, const int32 RootObjectIndex, const int32 ObjectIndex, const int32 LeafObjectIndex) { auto CacheImplicitObjectHashIfNeeded = [this](const Chaos::FImplicitObject* ImplicitObject) { if (!ImplicitObject) { return; } if (!SourceGeometryCache.HasGeometryInHashCache(ImplicitObject)) { SourceGeometryCache.CacheImplicitObjectHash(ImplicitObject, ImplicitObject->GetTypeHash()); } }; CacheImplicitObjectHashIfNeeded(Implicit); if (ImplicitObjectNeedsUnpacking(Implicit)) { Chaos::FRigidTransform3 ExtractedTransform; CacheImplicitObjectHashIfNeeded(UnpackImplicitObject(Implicit, ExtractedTransform)); } return true; })
```

<a id="sym-119377"></a>

## FChaosVDGeometryBuilder::HandleNewGeometryData::__anona3cb471a0602

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 624 · function

```
FChaosVDGeometryBuilder::HandleNewGeometryData::__anona3cb471a0602(const Chaos::FImplicitObject* Implicit, const Chaos::FRigidTransform3& Transform, const int32 RootObjectIndex, const int32 ObjectIndex, const int32 LeafObjectIndex)
```

Лямбда AST · строки 624–646

```
623 Захват лямбды — [this]
625 Объявляет — auto CacheImplicitObjectHashIfNeeded = [this](const Chaos::FImplicitObject* ImplicitObject) { if (!ImplicitObject) { return; } if (!SourceGeometryCache.HasGeometryInHashCache(ImplicitObject)) { SourceGeometryCache.CacheImplicitObjectHash(ImplicitObject, ImplicitObject->GetTypeHash()); } };
638 Вызывает CacheImplicitObjectHashIfNeeded(Implicit)
640 Если (ImplicitObjectNeedsUnpacking(Implicit))
642   Объявляет — Chaos::FRigidTransform3 ExtractedTransform;
643   Вызывает CacheImplicitObjectHashIfNeeded(UnpackImplicitObject(Implicit, ExtractedTransform))
645 Возвращает true
```

<a id="sym-119378"></a>

## FChaosVDGeometryBuilder::HandleNewGeometryData::__anona3cb471a0602::__anona3cb471a0702

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 626 · function

```
FChaosVDGeometryBuilder::HandleNewGeometryData::__anona3cb471a0602::__anona3cb471a0702(const Chaos::FImplicitObject* ImplicitObject)
```

Лямбда AST · строки 626–636

```
625 Захват лямбды — [this]
627 Если (!ImplicitObject)
629   Завершает вызов без значения
632 Если (!SourceGeometryCache.HasGeometryInHashCache(ImplicitObject))
634   Вызывает SourceGeometryCache.CacheImplicitObjectHash(ImplicitObject, ImplicitObject->GetTypeHash())
```

<a id="sym-119379"></a>

## FChaosVDGeometryBuilder::DestroyMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 649 · function

```
void FChaosVDGeometryBuilder::DestroyMeshComponent(UMeshComponent * MeshComponent)
```

AST · строки 649–668

```
651 Если (IChaosVDGeometryComponent* AsCVDGeometryComponent = Cast<IChaosVDGeometryComponent>(MeshComponent))
653   Если (Cast<UChaosVDInstancedStaticMeshComponent>(MeshComponent))
655     Объявляет — EChaosVDMeshAttributesFlags MeshAttributes = AsCVDGeometryComponent->GetMeshComponentAttributeFlags();
656     Объявляет — TMap<uint32, UChaosVDInstancedStaticMeshComponent*>& InstancedMeshComponentCache = GetInstancedStaticMeshComponentCacheMap(MeshAttributes);
657     Вызывает InstancedMeshComponentCache.Remove(AsCVDGeometryComponent->GetGeometryKey())
660   Вызывает RemoveMeshComponentWaitingForGeometry(AsCVDGeometryComponent->GetGeometryKey(), MeshComponent)
661   Вызывает AsCVDGeometryComponent->OnComponentEmpty()->RemoveAll(this)
664   Вызывает AsCVDGeometryComponent->SetIsDestroyed(true)
667 Вызывает MeshComponentsPendingDisposal.Add(MeshComponent)
```

<a id="sym-119380"></a>

## FChaosVDGeometryBuilder::RequestMaterialUpdate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 670 · function

```
void FChaosVDGeometryBuilder::RequestMaterialUpdate(UMeshComponent * MeshComponent)
```

Передаёт управление MeshComponentsWaitingForMaterial->EnqueueObject с аргументами MeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 670–673

```
672 Вызывает MeshComponentsWaitingForMaterial->EnqueueObject(MeshComponent)
```

<a id="sym-119381"></a>

## FChaosVDGeometryBuilder::GetInstancedStaticMeshComponentCacheMap

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 675 · function

```
TMap<uint32,UChaosVDInstancedStaticMeshComponent * > & FChaosVDGeometryBuilder::GetInstancedStaticMeshComponentCacheMap(EChaosVDMeshAttributesFlags MeshAttributeFlags)
```

Границы Ctags · строки 675–699

```
677 Если (EnumHasAnyFlags(MeshAttributeFlags, EChaosVDMeshAttributesFlags::MirroredGeometry))
679   Если (EnumHasAnyFlags(MeshAttributeFlags, EChaosVDMeshAttributesFlags::TranslucentGeometry))
681     Возвращает TranslucentMirroredInstancedMeshComponentByGeometryKey
683   Иначе
685     Возвращает MirroredInstancedMeshComponentByGeometryKey
688 Иначе
690   Если (EnumHasAnyFlags(MeshAttributeFlags, EChaosVDMeshAttributesFlags::TranslucentGeometry))
692     Возвращает TranslucentInstancedMeshComponentByGeometryKey
694   Иначе
696     Возвращает InstancedMeshComponentByGeometryKey
```

<a id="sym-119382"></a>

## FChaosVDGeometryBuilder::ApplyMeshToComponentFromKey

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 701 · function

```
bool FChaosVDGeometryBuilder::ApplyMeshToComponentFromKey(TWeakObjectPtr<UMeshComponent> MeshComponent,const uint32 GeometryKey)
```

AST · строки 701–741

```
703 Объявляет — bool bApplyMeshRequestProcessed = false;
704 Если (!MeshComponent.IsValid())
706   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Failed to apply geometry with key [%d] | Mesh Component is invalid", ANSI_TO_TCHAR(__FUNCTION__), GeometryKey)
709   Записывает в bApplyMeshRequestProcessed значение true
710   Возвращает bApplyMeshRequestProcessed
713 Объявляет — IChaosVDGeometryComponent* DataComponent = Cast<IChaosVDGeometryComponent>(MeshComponent.Get());
714 Если (!DataComponent)
718   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Failed to apply geometry with key [%d] | Mesh component is not a ChaosVDGeometryDataComponent", ANSI_TO_TCHAR(__FUNCTION__), GeometryKey)
720   Записывает в bApplyMeshRequestProcessed значение true
721   Возвращает bApplyMeshRequestProcessed
724 Если (HasGeometryInCache(GeometryKey))
726   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
728     Вызывает StaticMeshComponent->SetStaticMesh(GetCachedMeshForImplicit(GeometryKey))
731   Вызывает DataComponent->SetIsMeshReady(true)
732   Вызывает DataComponent->OnMeshReady()->Broadcast(*DataComponent)
733   Записывает в bApplyMeshRequestProcessed значение true
735 Иначе
737   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%ls] Failed to apply geometry with key [%u] | Geometry was not ready", ANSI_TO_TCHAR(__FUNCTION__), GeometryKey)
740 Возвращает bApplyMeshRequestProcessed
```

<a id="sym-119383"></a>

## FChaosVDGeometryBuilder::CreateMeshGeneratorForImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 743 · function

```
TSharedPtr<UE::Geometry::FMeshShapeGenerator> FChaosVDGeometryBuilder::CreateMeshGeneratorForImplicitObject(const Chaos::FImplicitObject * InImplicit,float SimpleShapesComplexityFactor)
```

AST · строки 743–839

```
745 Объявляет — using namespace Chaos;
747 Выбор ветви — switch (GetInnerType(InImplicit->GetType()))
749   Ветка ImplicitObjectType::Sphere
751     Если (const Chaos::FSphere* Sphere = InImplicit->template GetObject<Chaos::FSphere>())
753       Объявляет — TSharedPtr<UE::Geometry::FSphereGenerator> SphereGen = MakeShared<UE::Geometry::FSphereGenerator>();
754       Записывает в SphereGen->Radius значение Sphere->GetRadiusf()
755       Записывает в SphereGen->NumTheta значение static_cast<int32>(25 * SimpleShapesComplexityFactor)
756       Записывает в SphereGen->NumPhi значение static_cast<int32>(25 * SimpleShapesComplexityFactor)
757       Записывает в SphereGen->bPolygroupPerQuad значение false
759       Возвращает SphereGen
761     Выходит из ближайшего цикла или switch — break;
763   Ветка ImplicitObjectType::Box
765     Если (const Chaos::TBox<FReal, 3>* Box = InImplicit->template GetObject<Chaos::TBox<FReal, 3>>())
767       Объявляет — TSharedPtr<UE::Geometry::FMinimalBoxMeshGenerator> BoxGen = MakeShared<UE::Geometry::FMinimalBoxMeshGenerator>();
768       Объявляет — UE::Geometry::FOrientedBox3d OrientedBox;
769       Записывает в OrientedBox.Frame значение UE::Geometry::FFrame3d(Box->Center())
770       Записывает в OrientedBox.Extents значение Box->Extents() * 0.5
771       Записывает в BoxGen->Box значение OrientedBox
772       Возвращает BoxGen
774     Выходит из ближайшего цикла или switch — break;
776   Ветка ImplicitObjectType::Capsule
778     Если (const Chaos::FCapsule* Capsule = InImplicit->template GetObject<Chaos::FCapsule>())
780       Объявляет — TSharedPtr<UE::Geometry::FCapsuleGenerator> CapsuleGenerator = MakeShared<UE::Geometry::FCapsuleGenerator>();
781       Записывает в CapsuleGenerator->Radius значение FMath::Max(FMathf::ZeroTolerance, Capsule->GetRadiusf())
782       Записывает в CapsuleGenerator->SegmentLength значение FMath::Max(FMathf::ZeroTolerance, Capsule->GetSegment().GetLength())
783       Записывает в CapsuleGenerator->NumHemisphereArcSteps значение static_cast<int32>(12 * SimpleShapesComplexityFactor)
784       Записывает в CapsuleGenerator->NumCircleSteps значение static_cast<int32>(12 * SimpleShapesComplexityFactor)
786       Возвращает CapsuleGenerator
789     Выходит из ближайшего цикла или switch — break;
791   Ветка ImplicitObjectType::Convex
793     Если (const Chaos::FConvex* Convex = InImplicit->template GetObject<Chaos::FConvex>())
795       Объявляет — TSharedPtr<FChaosVDConvexMeshGenerator> ConvexMeshGen = MakeShared<FChaosVDConvexMeshGenerator>();
796       Вызывает ConvexMeshGen->GenerateFromConvex(*Convex)
797       Возвращает ConvexMeshGen
800     Выходит из ближайшего цикла или switch — break;
802   Ветка ImplicitObjectType::TriangleMesh
804     Если (const Chaos::FTriangleMeshImplicitObject* TriangleMesh = InImplicit->template GetObject<Chaos::FTriangleMeshImplicitObject>())
806       Объявляет — TSharedPtr<FChaosVDTriMeshGenerator> TriMeshGen = MakeShared<FChaosVDTriMeshGenerator>();
807       Записывает в TriMeshGen->bReverseOrientation значение true
808       Вызывает TriMeshGen->GenerateFromTriMesh(*TriangleMesh)
809       Возвращает TriMeshGen
812     Выходит из ближайшего цикла или switch — break;
814   Ветка ImplicitObjectType::HeightField
816     Если (const Chaos::FHeightField* HeightField = InImplicit->template GetObject<Chaos::FHeightField>())
818       Объявляет — TSharedPtr<FChaosVDHeightFieldMeshGenerator> HeightFieldMeshGen = MakeShared<FChaosVDHeightFieldMeshGenerator>();
819       Записывает в HeightFieldMeshGen->bReverseOrientation значение false
820       Вызывает HeightFieldMeshGen->GenerateFromHeightField(*HeightField)
821       Возвращает HeightFieldMeshGen
824     Выходит из ближайшего цикла или switch — break;
826   Ветка ImplicitObjectType::Plane
827   Ветка ImplicitObjectType::LevelSet
828   Ветка ImplicitObjectType::TaperedCylinder
829   Ветка ImplicitObjectType::Cylinder
832     Выходит из ближайшего цикла или switch — break;
834   Ветка default
835     Выходит из ближайшего цикла или switch — break;
838 Возвращает nullptr
```

<a id="sym-119384"></a>

## FChaosVDGeometryBuilder::UnpackImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 841 · function

```
const Chaos::FImplicitObject * FChaosVDGeometryBuilder::UnpackImplicitObject(const Chaos::FImplicitObject * InImplicitObject,Chaos::FRigidTransform3 & InOutTransform) const
```

AST · строки 841–866

```
843 Объявляет — using namespace Chaos;
845 Объявляет — const EImplicitObjectType InnerType = GetInnerType(InImplicitObject->GetType());
846 Выбор ветви — switch (InnerType)
848   Ветка ImplicitObjectType::Convex
850     Возвращает GetGeometryBasedOnPackedType<FConvex>(InImplicitObject, InOutTransform, InImplicitObject->GetType())
852   Ветка ImplicitObjectType::TriangleMesh
854     Возвращает GetGeometryBasedOnPackedType<FTriangleMeshImplicitObject>(InImplicitObject, InOutTransform, InImplicitObject->GetType())
856   Ветка ImplicitObjectType::HeightField
858     Возвращает GetGeometryBasedOnPackedType<FHeightField>(InImplicitObject, InOutTransform, InImplicitObject->GetType())
860   Ветка default
861     Вызывает ensureMsgf(false, TEXT("Unpacking [%s] is not supported"), *GetImplicitObjectTypeName(InnerType).ToString())
862     Выходит из ближайшего цикла или switch — break;
865 Возвращает nullptr
```

<a id="sym-119385"></a>

## FChaosVDGeometryBuilder::AdjustedTransformForImplicit

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 868 · function

```
void FChaosVDGeometryBuilder::AdjustedTransformForImplicit(const Chaos::FImplicitObject * InImplicit,FTransform & OutAdjustedTransform,EChaosVDGeometryTransformGeneratorFlags Options)
```

AST · строки 868–941

```
870 Объявляет — using namespace Chaos;
872 Объявляет — EImplicitObjectType InnerType = GetInnerType(InImplicit->GetType());
873 Выбор ветви — switch (InnerType)
876   Ветка ImplicitObjectType::Capsule
878     Если (const FCapsule* Capsule = InImplicit->template GetObject<FCapsule>())
881       Объявляет — const FVector FinalLocation = OutAdjustedTransform.TransformPosition(FVector(Capsule->GetCenterf()) - FVector(Capsule->GetAxisf()) * Capsule->GetSegment().GetLength() * 0.5f);
882       Объявляет — const FQuat Rotation = FRotationMatrix::MakeFromZ(FVector(Capsule->GetAxisf())).Rotator().Quaternion();
884       Вызывает OutAdjustedTransform.SetRotation(OutAdjustedTransform.GetRotation() * Rotation)
885       Вызывает OutAdjustedTransform.SetLocation(FinalLocation)
887     Выходит из ближайшего цикла или switch — break;
890   Ветка default
891     Выходит из ближайшего цикла или switch — break;
894 Если (EnumHasAnyFlags(Options, EChaosVDGeometryTransformGeneratorFlags::UseScaleForSize))
896   Выбор ветви — switch (InnerType)
898     Ветка ImplicitObjectType::Sphere
900       Если (const Chaos::FSphere* Sphere = InImplicit->template GetObject<Chaos::FSphere>())
902         Объявляет — const FVector FinalLocation = OutAdjustedTransform.TransformPosition(FVector(Sphere->GetCenterf()));
903         Объявляет — const FVector FinalScale = OutAdjustedTransform.GetScale3D() * (Sphere->GetRadiusf());
904         Вызывает OutAdjustedTransform.SetScale3D(FinalScale)
905         Вызывает OutAdjustedTransform.SetLocation(FinalLocation)
908       Выходит из ближайшего цикла или switch — break;
910     Ветка ImplicitObjectType::Box
912       Если (const Chaos::TBox<FReal, 3>* Box = InImplicit->template GetObject<Chaos::TBox<FReal, 3>>())
914         Объявляет — const FVector FinalLocation = OutAdjustedTransform.TransformPosition(FVector(Box->GetCenter()));
915         Объявляет — const FVector FinalScale = OutAdjustedTransform.GetScale3D() * Box->Extents();
916         Вызывает OutAdjustedTransform.SetLocation(FinalLocation)
917         Вызывает OutAdjustedTransform.SetScale3D(FinalScale)
920     Ветка default
921       Выходит из ближайшего цикла или switch — break;
924 Иначе
926   Выбор ветви — switch (InnerType)
928     Ветка ImplicitObjectType::Sphere
930       Если (const Chaos::FSphere* Sphere = InImplicit->template GetObject<Chaos::FSphere>())
932         Объявляет — const FVector FinalLocation = OutAdjustedTransform.TransformPosition(FVector(Sphere->GetCenterf()));
933         Вызывает OutAdjustedTransform.SetLocation(FinalLocation)
935       Выходит из ближайшего цикла или switch — break;
937     Ветка default
938       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-119386"></a>

## FChaosVDGeometryBuilder::ExtractGeometryDataForImplicit

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 943 · function

```
TSharedPtr<FChaosVDExtractedGeometryDataHandle> FChaosVDGeometryBuilder::ExtractGeometryDataForImplicit(const Chaos::FImplicitObject * InImplicitObject,const Chaos::FRigidTransform3 & InTransform)
```

AST с фрагментами · строки 943–993

```
945 Объявляет — const uint32 ImplicitObjectHash = SourceGeometryCache.GetAndCacheGeometryHash(InImplicitObject);
947 Объявляет — Chaos::FRigidTransform3 ExtractedTransform = InTransform;
948 Объявляет — const bool bNeedsUnpack = ImplicitObjectNeedsUnpacking(InImplicitObject);
949 Если (const Chaos::FImplicitObject* ImplicitObjectToProcess = bNeedsUnpack ? UnpackImplicitObject(InImplicitObject, ExtractedTransform) : InImplicitObject)
951   Объявляет — Chaos::EImplicitObjectType ImplicitObjectType = Chaos::GetInnerType(ImplicitObjectToProcess->GetType());
952   Объявляет — TSharedPtr<FChaosVDExtractedGeometryDataHandle> MeshDataHandle = MakeShared<FChaosVDExtractedGeometryDataHandle>();
954   Объявляет — uint32 GeometryKey = 0;
955   Если (UsesPreBuiltGeometry(ImplicitObjectType))
957     Записывает в GeometryKey значение GetTypeHash(ImplicitObjectType)
959     Вызывает MeshDataHandle->SetGeometryKey(GeometryKey)
962     Вызывает MeshDataHandle->SetDataComponentKey(bNeedsUnpack ? ImplicitObjectHash : SourceGeometryCache.GetAndCacheGeometryHash(ImplicitObjectToProcess))
964   Иначе
966     Записывает в GeometryKey значение SourceGeometryCache.GetAndCacheGeometryHash(ImplicitObjectToProcess)
968     Если (Chaos::VisualDebugger::Cvars::bDeduplicateSimpleGeometry && !ensureMsgf(GeometryKey != Chaos::ImplicitObjectType::Box && GeometryKey != Chaos::ImplicitObjectType::Sphere, TEXT("A calculate geometry key is colliding with a deduplicated geometry key (either Box or Sphere). This should not happen. | Geometry key [%u] | Type [%u]"), GeometryKey, ImplicitObjectType))
971       Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "Geometry key [%u] | Implicit Object Type [%ls]", GeometryKey, *Chaos::GetImplicitObjectTypeName(ImplicitObjectType).ToString())
974     Вызывает MeshDataHandle->SetGeometryKey(GeometryKey)
977     Вызывает MeshDataHandle->SetDataComponentKey(bNeedsUnpack ? ImplicitObjectHash : GeometryKey)
980   Если (!HasGeometryInCache(GeometryKey))
982     Вызывает DispatchCreateAndCacheMeshForImplicitAsync(GeometryKey, ImplicitObjectToProcess)
985   Объявляет — EChaosVDGeometryTransformGeneratorFlags TransformUpdateFlags = Chaos::VisualDebugger::Cvars::bDeduplicateSimpleGeometry ? EChaosVDGeometryTransformGeneratorFlags::UseScaleForSize : EChaosVDGeometryTransformGeneratorFlags::None;
986   Вызывает AdjustedTransformForImplicit(ImplicitObjectToProcess, ExtractedTransform, TransformUpdateFlags)
987   Вызывает MeshDataHandle->SetTransform(ExtractedTransform)
989   Возвращает MeshDataHandle
992 Возвращает nullptr
```

<a id="sym-119387"></a>

## FChaosVDGeometryBuilder::ImplicitObjectNeedsUnpacking

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 995 · function

```
bool FChaosVDGeometryBuilder::ImplicitObjectNeedsUnpacking(const Chaos::FImplicitObject * InImplicitObject) const
```

AST · строки 995–1001

```
997 Объявляет — using namespace Chaos;
998 Объявляет — const EImplicitObjectType InnerType = GetInnerType(InImplicitObject->GetType());
1000 Возвращает InnerType == ImplicitObjectType::Convex || InnerType == ImplicitObjectType::TriangleMesh || InnerType == ImplicitObjectType::HeightField
```

<a id="sym-119388"></a>

## FChaosVDGeometryBuilder::GameThreadTick

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 1003 · function

```
bool FChaosVDGeometryBuilder::GameThreadTick(float DeltaTime)
```

AST · строки 1003–1033

```
1005 Объявляет — const float BudgetPerCategory = Chaos::VisualDebugger::Cvars::GeometryGenerationTaskLaunchBudgetSeconds / 3;
1007 Если (GeometryTasksPendingLaunch)
1009   Вызывает GeometryTasksPendingLaunch->ProcessWaitingTasks(BudgetPerCategory)
1012 Если (MeshComponentsWaitingForGeometry)
1014   Вызывает MeshComponentsWaitingForGeometry->ProcessWaitingObjects(BudgetPerCategory)
1017 Если (MeshComponentsWaitingForMaterial)
1019   Вызывает MeshComponentsWaitingForMaterial->ProcessWaitingTasks(BudgetPerCategory)
1022 Перебор — for (TObjectPtr<UMeshComponent>& MeshComponentPtr : MeshComponentsPendingDisposal)
1024   Если (MeshComponentPtr)
1026     Вызывает ComponentMeshPool.DisposeMeshComponent(MeshComponentPtr)
1030 Вызывает MeshComponentsPendingDisposal.Reset()
1032 Возвращает true
```

<a id="sym-119389"></a>

## FChaosVDGeometryBuilder::AddMeshComponentWaitingForGeometry

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 1035 · function

```
void FChaosVDGeometryBuilder::AddMeshComponentWaitingForGeometry(uint32 GeometryKey,TWeakObjectPtr<UMeshComponent> MeshComponent) const
```

AST · строки 1035–1050

```
1037 Если (!MeshComponent.IsValid())
1039   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%ls] Failed to add mesh component update for geometry key [%d] | Mesh component is invalid", ANSI_TO_TCHAR(__FUNCTION__), GeometryKey)
1040   Завершает вызов без значения
1043 Если (!ensure(MeshComponentsWaitingForGeometry.IsValid()))
1045   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Failed to add mesh component update for geometry key [%d] | WaitingListObject is invalid", ANSI_TO_TCHAR(__FUNCTION__), GeometryKey)
1046   Завершает вызов без значения
1049 Вызывает MeshComponentsWaitingForGeometry->AddObject(GeometryKey, MeshComponent)
```

<a id="sym-119390"></a>

## FChaosVDGeometryBuilder::RemoveMeshComponentWaitingForGeometry

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 1052 · function

```
void FChaosVDGeometryBuilder::RemoveMeshComponentWaitingForGeometry(uint32 GeometryKey,TWeakObjectPtr<UMeshComponent> MeshComponent) const
```

AST · строки 1052–1067

```
1054 Если (!MeshComponent.IsValid())
1056   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%ls] Failed to remove mesh component update for geometry key [%d] | Mesh component is invalid", ANSI_TO_TCHAR(__FUNCTION__), GeometryKey)
1057   Завершает вызов без значения
1060 Если (!ensure(MeshComponentsWaitingForGeometry.IsValid()))
1062   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Failed to remove mesh component update for geometry key [%d] | WaitingListObject is invalid", ANSI_TO_TCHAR(__FUNCTION__), GeometryKey)
1063   Завершает вызов без значения
1066 Вызывает MeshComponentsWaitingForGeometry->RemoveObject(GeometryKey, MeshComponent)
```

<a id="sym-119391"></a>

## FChaosVDGeometryBuilder::RequestMeshForComponent

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 1069 · function

```
void FChaosVDGeometryBuilder::RequestMeshForComponent(const TSharedRef<FChaosVDExtractedGeometryDataHandle> & SourceGeometry,UMeshComponent * MeshComponent)
```

AST · строки 1069–1074

```
1071 Объявляет — using namespace Chaos;
1073 Вызывает AddMeshComponentWaitingForGeometry(SourceGeometry->GetGeometryKey(), MeshComponent)
```

<a id="sym-119392"></a>

## FChaosVDGeometryBuilder::UsesPreBuiltGeometry

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 1076 · function

```
bool FChaosVDGeometryBuilder::UsesPreBuiltGeometry(Chaos::EImplicitObjectType ObjetType) const
```

AST · строки 1076–1079

```
1078 Возвращает Chaos::VisualDebugger::Cvars::bDeduplicateSimpleGeometry ? ObjetType == Chaos::ImplicitObjectType::Box || ObjetType == Chaos::ImplicitObjectType::Sphere : false
```

<a id="sym-119393"></a>

## FChaosVDGeometryBuilder::HandleStaticMeshComponentInstanceIndexUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 1081 · function

```
void FChaosVDGeometryBuilder::HandleStaticMeshComponentInstanceIndexUpdated(UInstancedStaticMeshComponent * InComponent,TArrayView<const FInstancedStaticMeshDelegates::FInstanceIndexUpdateData> InIndexUpdates)
```

AST · строки 1081–1087

```
1083 Если (UChaosVDInstancedStaticMeshComponent* CVDInstancedStaticMeshComponent = Cast<UChaosVDInstancedStaticMeshComponent>(InComponent))
1085   Вызывает CVDInstancedStaticMeshComponent->HandleInstanceIndexUpdated(InIndexUpdates)
```

<a id="sym-119394"></a>

## FChaosVDGeometryBuilder::DispatchCreateAndCacheMeshForImplicitAsync

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 1089 · function

```
void FChaosVDGeometryBuilder::DispatchCreateAndCacheMeshForImplicitAsync(const uint32 GeometryKey,const Chaos::FImplicitObject * ImplicitObject,const int32 LODsToGenerateNum)
```

AST · строки 1089–1109

```
1091 Вызывает ensure(IsInGameThread())
1094 Объявляет — FReadScopeLock ReadLock(GeometryCacheRWLock);
1095 Если (GeometryBeingGeneratedByKey.Contains(GeometryKey))
1097   Завершает вызов без значения
1101 Объявляет — TSharedPtr<FChaosVDGeometryGenerationTask> GenerationTask = MakeShared<FChaosVDGeometryGenerationTask>(AsWeak(), GeometryKey, ImplicitObject, LODsToGenerateNum);
1104 Объявляет — FWriteScopeLock WriteLock(GeometryCacheRWLock);
1105 Вызывает GeometryBeingGeneratedByKey.Add(GeometryKey, GenerationTask)
1108 Вызывает GeometryTasksPendingLaunch->EnqueueObject(GenerationTask)
```

<a id="sym-119395"></a>

## FChaosVDGeometryGenerationTask::GenerateGeometry

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryBuilder.cpp, строка 1111 · function

```
void FChaosVDGeometryGenerationTask::GenerateGeometry()
```

AST · строки 1111–1124

```
1113 Если (const TSharedPtr<FChaosVDGeometryBuilder> BuilderPtr = Builder.Pin())
1115   Если (TSharedPtr<UE::Geometry::FMeshShapeGenerator> MeshGenerator = BuilderPtr->CreateMeshGeneratorForImplicitObject(ImplicitObject))
1117     Вызывает BuilderPtr->CreateAndCacheStaticMesh(GeometryKey, *MeshGenerator.Get(), LODsToGenerateNum)
1119     Объявляет — FWriteScopeLock WriteLock(BuilderPtr->GeometryCacheRWLock);
1120     Вызывает BuilderPtr->GeometryBeingGeneratedByKey.Remove(GeometryKey)
```

<a id="sym-119396"></a>

## FChaosVDInstancedMeshData::FChaosVDInstancedMeshData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 22 · function

```
FChaosVDInstancedMeshData::FChaosVDInstancedMeshData(int32 InInstanceIndex,UMeshComponent * InMeshComponent,int32 InParticleID,int32 InSolverID,const TSharedRef<FChaosVDExtractedGeometryDataHandle> & InSourceGeometryHandle)
```

AST · строки 22–50

```
23 Инициализирует — : ExtractedGeometryHandle(InSourceGeometryHandle)
25 Записывает в InstanceState.MeshComponent значение InMeshComponent
26 Записывает в InstanceState.MeshInstanceIndex значение InInstanceIndex
27 Записывает в InstanceState.OwningParticleID значение InParticleID
28 Записывает в InstanceState.OwningSolverID значение InSolverID
30 Если (Cast<UInstancedStaticMeshComponent>(InstanceState.MeshComponent))
32   Записывает в InstanceState.MeshComponentType значение EChaosVDMeshComponent::InstancedStatic
34 Иначе
34   Если (Cast<UStaticMeshComponent>(InstanceState.MeshComponent))
36     Записывает в InstanceState.MeshComponentType значение EChaosVDMeshComponent::Static
38   Иначе
40     Записывает в InstanceState.MeshComponentType значение EChaosVDMeshComponent::Dynamic
43 Записывает в ExtractedGeometryHandle значение InSourceGeometryHandle
45 Записывает в InstanceState.ImplicitObjectInfo.bIsRootObject значение ExtractedGeometryHandle->GetRootImplicitObject() == ExtractedGeometryHandle->GetImplicitObject()
46 Записывает в InstanceState.ImplicitObjectInfo.ShapeInstanceIndex значение ExtractedGeometryHandle->GetShapeInstanceIndex()
47 Записывает в InstanceState.ImplicitObjectInfo.ImplicitObjectType значение ExtractedGeometryHandle->GetTypeName()
48 Записывает в InstanceState.ImplicitObjectInfo.ImplicitObjectTypeEnum значение Chaos::GetInnerType(ExtractedGeometryHandle->GetImplicitObject()->GetType())
49 Записывает в InstanceState.ImplicitObjectInfo.RelativeTransform значение ExtractedGeometryHandle->GetRelativeTransform()
```

<a id="sym-119397"></a>

## FChaosVDInstancedMeshData::SetWorldTransform

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 52 · function

```
void FChaosVDInstancedMeshData::SetWorldTransform(const FTransform & InTransform)
```

AST · строки 52–64

```
54 Объявляет — const FTransform ExtractedRelativeTransform = ExtractedGeometryHandle->GetRelativeTransform();
56 Вызывает InstanceState.CurrentWorldTransform.SetLocation(InTransform.TransformPosition(ExtractedRelativeTransform.GetLocation()))
57 Вызывает InstanceState.CurrentWorldTransform.SetRotation(InTransform.TransformRotation(ExtractedRelativeTransform.GetRotation()))
58 Вызывает InstanceState.CurrentWorldTransform.SetScale3D(ExtractedRelativeTransform.GetScale3D())
60 Если (IChaosVDGeometryComponent* CVDGeometryComponent = Cast<IChaosVDGeometryComponent>(GetMeshComponent()))
62   Вызывает CVDGeometryComponent->UpdateWorldTransformForInstance(AsShared())
```

<a id="sym-119398"></a>

## FChaosVDInstancedMeshData::SetInstanceColor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 66 · function

```
void FChaosVDInstancedMeshData::SetInstanceColor(const FLinearColor & NewColor)
```

AST · строки 66–76

```
68 Если (InstanceState.CurrentGeometryColor != NewColor)
70   Если (IChaosVDGeometryComponent* CVDGeometryComponent = Cast<IChaosVDGeometryComponent>(GetMeshComponent()))
72     Записывает в InstanceState.CurrentGeometryColor значение NewColor
73     Вызывает CVDGeometryComponent->UpdateColorForInstance(AsShared())
```

<a id="sym-119399"></a>

## FChaosVDInstancedMeshData::UpdateMeshComponentForCollisionData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 78 · function

```
void FChaosVDInstancedMeshData::UpdateMeshComponentForCollisionData(const FChaosVDShapeCollisionData & InCollisionData)
```

AST · строки 78–125

```
80 Если (InCollisionData.bIsValid && InstanceState.CollisionData != InCollisionData)
82   Если (const TSharedPtr<FChaosVDGeometryBuilder> GeometryBuilderPtr = GeometryBuilderInstance.Pin())
84     Объявляет — EChaosVDMeshAttributesFlags RequiredMeshAttributes = EChaosVDMeshAttributesFlags::None;
87     Если (InCollisionData.bQueryCollision && !InCollisionData.bSimCollision)
89       Вызывает EnumAddFlags(RequiredMeshAttributes, EChaosVDMeshAttributesFlags::TranslucentGeometry)
93     Если (GeometryBuilderPtr->HasNegativeScale(ExtractedGeometryHandle->GetRelativeTransform()))
95       Вызывает EnumAddFlags(RequiredMeshAttributes, EChaosVDMeshAttributesFlags::MirroredGeometry)
99     Объявляет — bool bMeshComponentWasUpdated = false;
100     Если (IChaosVDGeometryComponent* CVDOldGeometryComponent = Cast<IChaosVDGeometryComponent>(GetMeshComponent()))
102       Если (RequiredMeshAttributes != CVDOldGeometryComponent->GetMeshComponentAttributeFlags())
104         Вызывает CVDOldGeometryComponent->RemoveMeshInstance(AsShared(), IChaosVDGeometryComponent::ERemovalMode::Instant)
106         Вызывает GeometryBuilderPtr->UpdateMeshDataInstance<UChaosVDInstancedStaticMeshComponent>(AsShared(), RequiredMeshAttributes)
108         Записывает в bMeshComponentWasUpdated значение true
112     Если (bMeshComponentWasUpdated)
114       Если (IChaosVDGeometryComponent* CVDNewGeometryComponent = Cast<IChaosVDGeometryComponent>(GetMeshComponent()))
117         Записывает в InstanceState.CurrentGeometryColor значение FLinearColor(ForceInitToZero)
119         Вызывает CVDNewGeometryComponent->UpdateVisibilityForInstance(AsShared())
120         Вызывает CVDNewGeometryComponent->UpdateSelectionStateForInstance(AsShared())
```

<a id="sym-119400"></a>

## FChaosVDInstancedMeshData::SetGeometryCollisionData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 127 · function

```
void FChaosVDInstancedMeshData::SetGeometryCollisionData(const FChaosVDShapeCollisionData && InCollisionData)
```

AST · строки 127–137

```
131 Если (GetMeshComponentType() == EChaosVDMeshComponent::InstancedStatic)
133   Вызывает UpdateMeshComponentForCollisionData(InCollisionData)
136 Записывает в InstanceState.CollisionData значение InCollisionData
```

<a id="sym-119401"></a>

## FChaosVDInstancedMeshData::SetIsSelected

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 139 · function

```
void FChaosVDInstancedMeshData::SetIsSelected(bool bInIsSelected)
```

AST · строки 139–146

```
141 Записывает в InstanceState.bIsSelected значение bInIsSelected
142 Если (IChaosVDGeometryComponent* CVDGeometryComponent = Cast<IChaosVDGeometryComponent>(GetMeshComponent()))
144   Вызывает CVDGeometryComponent->UpdateSelectionStateForInstance(AsShared())
```

<a id="sym-119402"></a>

## FChaosVDInstancedMeshData::SetVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 148 · function

```
void FChaosVDInstancedMeshData::SetVisibility(bool bInIsVisible)
```

AST · строки 148–159

```
150 Если (InstanceState.bIsVisible != bInIsVisible)
152   Записывает в InstanceState.bIsVisible значение bInIsVisible
154   Если (IChaosVDGeometryComponent* CVDGeometryComponent = Cast<IChaosVDGeometryComponent>(GetMeshComponent()))
156     Вызывает CVDGeometryComponent->UpdateVisibilityForInstance(AsShared())
```

<a id="sym-119403"></a>

## FChaosVDGeometryComponentUtils::UpdateCollisionDataFromShapeArray

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 161 · function

```
void FChaosVDGeometryComponentUtils::UpdateCollisionDataFromShapeArray(TArrayView<FChaosVDShapeCollisionData> InShapeArray,const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

AST · строки 161–192

```
163 Объявляет — FChaosVDMeshDataInstanceState& InstanceState = InInstanceHandle->GetState();
165 Если (UNLIKELY(!InShapeArray.IsValidIndex(InstanceState.ImplicitObjectInfo.ShapeInstanceIndex)))
167   Объявляет — const FName ImplicitObjectTypeName = InInstanceHandle->GetState().ImplicitObjectInfo.ImplicitObjectType;
168   Объявляет — const TSharedRef<FChaosVDExtractedGeometryDataHandle>& ExtractedGeometryHandle = InInstanceHandle->GetGeometryHandle();
169   Объявляет — const Chaos::FImplicitObject* RootImplicitObject = ExtractedGeometryHandle->GetRootImplicitObject();
170   Объявляет — const FName RootImplicitObjectTypeName = !InInstanceHandle->GetState().ImplicitObjectInfo.bIsRootObject && RootImplicitObject ? Chaos::GetImplicitObjectTypeName(Chaos::GetInnerType(RootImplicitObject->GetType())) : TEXT("None");
172   Объявляет — FString ErrorMessage = FString::Printf(TEXT("[%s] Failed to find shape instance data at Index [%d] | Particle ID[%d] | Available Shape instance Data Num [%d] | Implicit Type [%s] - Root Implicit Type [%s] | This geometry will be hidden..."), ANSI_TO_TCHAR(__FUNCTION__), InstanceState.ImplicitObjectInfo.ShapeInstanceIndex, InInstanceHandle->GetOwningParticleID(), InShapeArray.Num(), *ImplicitObjectTypeName.ToString(), *RootImplicitObjectTypeName.ToString());
174   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%ls]", *ErrorMessage)
176   Вызывает ensureMsgf(false, TEXT("[%s]"), *ErrorMessage)
178   Записывает в InInstanceHandle->bFailedToUpdateShapeInstanceData значение true
179   Завершает вызов без значения
181 Иначе
181   Если (InInstanceHandle->bFailedToUpdateShapeInstanceData)
183     Записывает в InInstanceHandle->bFailedToUpdateShapeInstanceData значение false
184     Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%ls] Recovered from failing to find shape instance data at Index [%d] | Particle ID[%d] | Available Shape instance Data Num [%d] | This geometry will be shown again...", ANSI_TO_TCHAR(__FUNCTION__), InstanceState.ImplicitObjectInfo.ShapeInstanceIndex, InInstanceHandle->GetOwningParticleID(), InShapeArray.Num())
187 Объявляет — FChaosVDShapeCollisionData CollisionDataToUpdate = InShapeArray[InstanceState.ImplicitObjectInfo.ShapeInstanceIndex];
188 Записывает в CollisionDataToUpdate.bIsComplex значение InstanceState.ImplicitObjectInfo.ImplicitObjectTypeEnum == Chaos::ImplicitObjectType::HeightField || InstanceState.ImplicitObjectInfo.ImplicitObjectTypeEnum == Chaos::ImplicitObjectType::TriangleMesh
189 Записывает в CollisionDataToUpdate.bIsValid значение true
191 Вызывает InInstanceHandle->SetGeometryCollisionData(MoveTemp(CollisionDataToUpdate))
```

<a id="sym-119404"></a>

## FChaosVDGeometryComponentUtils::UpdateMeshColor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 194 · function

```
void FChaosVDGeometryComponentUtils::UpdateMeshColor(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle,const FChaosVDParticleDataWrapper & InParticleData,bool bIsServer)
```

AST · строки 194–208

```
196 Объявляет — const FChaosVDShapeCollisionData& ShapeData = InInstanceHandle->GetGeometryCollisionData();
197 Объявляет — const bool bIsQueryOnly = ShapeData.bQueryCollision && !ShapeData.bSimCollision;
199 Если (ShapeData.bIsValid)
201   Объявляет — FLinearColor ColorToApply = GetGeometryParticleColor(InInstanceHandle->GetGeometryHandle(), InParticleData, bIsServer);
203   Объявляет — constexpr float QueryOnlyShapeOpacity = 0.6f;
204   Записывает в ColorToApply.A значение bIsQueryOnly ? QueryOnlyShapeOpacity : 1.0f
206   Вызывает InInstanceHandle->SetInstanceColor(ColorToApply)
```

<a id="sym-119405"></a>

## FChaosVDGeometryComponentUtils::UpdateMeshVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 210 · function

```
void FChaosVDGeometryComponentUtils::UpdateMeshVisibility(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle,const FChaosVDParticleDataWrapper & InParticleData,bool bIsActive)
```

AST · строки 210–262

```
212 Если (!bIsActive)
214   Вызывает InInstanceHandle->SetVisibility(bIsActive)
215   Завершает вызов без значения
218 Если (const UChaosVDParticleVisualizationSettings* ParticleVisualizationSettings = GetParticleVisualizationSettings())
220   Объявляет — const EChaosVDGeometryVisibilityFlags CurrentVisibilityFlags = static_cast<EChaosVDGeometryVisibilityFlags>(ParticleVisualizationSettings->GeometryVisibilityFlags);
222   Объявляет — bool bShouldGeometryBeVisible = false;
224   Если (!EnumHasAnyFlags(CurrentVisibilityFlags, EChaosVDGeometryVisibilityFlags::ShowDisabledParticles))
226     Если (InParticleData.ParticleDynamicsMisc.HasValidData() && InParticleData.ParticleDynamicsMisc.bDisabled)
228       Вызывает InInstanceHandle->SetVisibility(bShouldGeometryBeVisible)
229       Завершает вызов без значения
236   Объявляет — const bool bIsHeightfield = InInstanceHandle->GetState().ImplicitObjectInfo.ImplicitObjectTypeEnum == Chaos::ImplicitObjectType::HeightField;
238   Если (bIsHeightfield && EnumHasAnyFlags(CurrentVisibilityFlags, EChaosVDGeometryVisibilityFlags::ShowHeightfields))
240     Записывает в bShouldGeometryBeVisible значение true
242   Иначе
244     Объявляет — const FChaosVDShapeCollisionData& InstanceShapeData = InInstanceHandle->GetGeometryCollisionData();
246     Если (InstanceShapeData.bIsValid)
249       Объявляет — const bool bShouldBeVisibleIfComplex = InstanceShapeData.bIsComplex && EnumHasAnyFlags(CurrentVisibilityFlags, EChaosVDGeometryVisibilityFlags::Complex);
250       Объявляет — const bool bShouldBeVisibleIfSimple = !InstanceShapeData.bIsComplex && EnumHasAnyFlags(CurrentVisibilityFlags, EChaosVDGeometryVisibilityFlags::Simple);
252       Если (bShouldBeVisibleIfComplex || bShouldBeVisibleIfSimple)
254         Записывает в bShouldGeometryBeVisible значение (InstanceShapeData.bSimCollision && EnumHasAnyFlags(CurrentVisibilityFlags, EChaosVDGeometryVisibilityFlags::Simulated)) || (InstanceShapeData.bQueryCollision && EnumHasAnyFlags(CurrentVisibilityFlags, EChaosVDGeometryVisibilityFlags::Query))
260   Вызывает InInstanceHandle->SetVisibility(bShouldGeometryBeVisible)
```

<a id="sym-119406"></a>

## FChaosVDGeometryComponentUtils::GetGeometryParticleColor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 264 · function

```
FLinearColor FChaosVDGeometryComponentUtils::GetGeometryParticleColor(const TSharedRef<FChaosVDExtractedGeometryDataHandle> & InGeometryHandle,const FChaosVDParticleDataWrapper & InParticleData,bool bIsServer)
```

AST · строки 264–314

```
266 Объявляет — constexpr FLinearColor DefaultColor(0.088542f, 0.088542f, 0.088542f);
267 Объявляет — FLinearColor ColorToApply = DefaultColor;
269 Объявляет — const UChaosVDParticleVisualizationColorSettings* VisualizationSettings = GetParticleColorSettings();
270 Если (!VisualizationSettings)
272   Возвращает ColorToApply
275 Выбор ветви — switch (VisualizationSettings->ParticleColorMode)
277   Ветка EChaosVDParticleDebugColorMode::ShapeType
279     Записывает в ColorToApply значение InGeometryHandle->GetImplicitObject() ? VisualizationSettings->ColorsByShapeType.GetColorFromShapeType(Chaos::GetInnerType(InGeometryHandle->GetImplicitObject()->GetType())) : DefaultColor
280     Выходит из ближайшего цикла или switch — break;
282   Ветка EChaosVDParticleDebugColorMode::State
284     Если (InParticleData.Type == EChaosVDParticleType::Static)
286       Записывает в ColorToApply значение VisualizationSettings->ColorsByParticleState.GetColorFromState(EChaosVDObjectStateType::Static)
288     Иначе
290       Записывает в ColorToApply значение VisualizationSettings->ColorsByParticleState.GetColorFromState(InParticleData.ParticleDynamicsMisc.MObjectState)
292     Выходит из ближайшего цикла или switch — break;
294   Ветка EChaosVDParticleDebugColorMode::ClientServer
296     Если (InParticleData.Type == EChaosVDParticleType::Static)
298       Записывает в ColorToApply значение VisualizationSettings->ColorsByClientServer.GetColorFromState(bIsServer, EChaosVDObjectStateType::Static)
300     Иначе
302       Записывает в ColorToApply значение VisualizationSettings->ColorsByClientServer.GetColorFromState(bIsServer, InParticleData.ParticleDynamicsMisc.MObjectState)
304     Выходит из ближайшего цикла или switch — break;
307   Ветка EChaosVDParticleDebugColorMode::None
308   Ветка default
310     Выходит из ближайшего цикла или switch — break;
313 Возвращает ColorToApply
```

<a id="sym-119407"></a>

## FChaosVDGeometryComponentUtils::GetParticleColorSettings

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 316 · function

```
const UChaosVDParticleVisualizationColorSettings * FChaosVDGeometryComponentUtils::GetParticleColorSettings()
```

AST · строки 316–326

```
318 Если (CachedParticleColorSettings)
320   Возвращает CachedParticleColorSettings.Get()
323 Записывает в CachedParticleColorSettings значение FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDParticleVisualizationColorSettings>()
325 Возвращает CachedParticleColorSettings.Get()
```

<a id="sym-119408"></a>

## FChaosVDGeometryComponentUtils::GetParticleVisualizationSettings

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 328 · function

```
const UChaosVDParticleVisualizationSettings * FChaosVDGeometryComponentUtils::GetParticleVisualizationSettings()
```

AST · строки 328–338

```
330 Если (CachedParticleVisualizationSettings)
332   Возвращает CachedParticleVisualizationSettings.Get()
335 Записывает в CachedParticleVisualizationSettings значение FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDParticleVisualizationSettings>()
337 Возвращает CachedParticleVisualizationSettings.Get()
```

<a id="sym-119409"></a>

## FChaosVDGeometryComponentUtils::GetBaseMaterialForType

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 340 · function

```
UMaterialInterface * FChaosVDGeometryComponentUtils::GetBaseMaterialForType(EChaosVDMaterialType Type)
```

AST · строки 340–361

```
342 Объявляет — const UChaosVDCoreSettings* EditorSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCoreSettings>();
343 Если (!EditorSettings)
345   Возвращает nullptr
348 Выбор ветви — switch(Type)
350   Ветка EChaosVDMaterialType::SMTranslucent
351     Возвращает EditorSettings->QueryOnlyMeshesMaterial.Get()
352   Ветка EChaosVDMaterialType::SMOpaque
353     Возвращает EditorSettings->SimOnlyMeshesMaterial.Get()
354   Ветка EChaosVDMaterialType::ISMCOpaque
355     Возвращает EditorSettings->InstancedMeshesMaterial.Get()
356   Ветка EChaosVDMaterialType::ISMCTranslucent
357     Возвращает EditorSettings->InstancedMeshesQueryOnlyMaterial.Get()
358   Ветка default
359     Возвращает nullptr
```

<a id="sym-119410"></a>

## Chaos::VisualDebugger::SelectParticleWithGeometryInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDGeometryDataComponent.cpp, строка 363 · function

```
void Chaos::VisualDebugger::SelectParticleWithGeometryInstance(const TSharedRef<FChaosVDScene> & InScene,FChaosVDSceneParticle * Particle,const TSharedPtr<FChaosVDInstancedMeshData> & InMeshDataHandle)
```

Границы Ctags · строки 363–372

```
365 Вызывает InScene->SetSelectedObject(nullptr)
367 Если (Particle)
369   Вызывает Particle->SetSelectedMeshInstance(InMeshDataHandle)
370   Вызывает InScene->SetSelected(VD::TypedElementDataUtil::AcquireTypedElementHandleForStruct(Particle, true))
```

<a id="sym-119411"></a>

## FChaosVDHeightFieldMeshGenerator::AppendTriangle

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDHeightfieldMeshGenerator.cpp, строка 7 · function

```
void FChaosVDHeightFieldMeshGenerator::AppendTriangle(const Chaos::TVec2<Chaos::FReal> & InCellCoordinates,const UE::Geometry::FIndex3i & InTriangle,const Chaos::FHeightField & InHeightField,int32 PolygonID,int32 TriangleIndex)
```

AST · строки 7–20

```
9 Объявляет — int32 StartNormalIndex = TriangleIndex * 3;
10 Объявляет — FVector3f CellNormal(InHeightField.GetNormalAt(InCellCoordinates));
12 Цикл — for (int32 LocalVertexIndex = 0; LocalVertexIndex < 3; ++LocalVertexIndex)
14   Записывает в Normals[StartNormalIndex + LocalVertexIndex] значение CellNormal
17 Вызывает SetTriangle(TriangleIndex, InTriangle)
18 Вызывает SetTrianglePolygon(TriangleIndex, PolygonID)
19 Вызывает SetTriangleNormals(TriangleIndex, StartNormalIndex, StartNormalIndex + 1, StartNormalIndex + 2)
```

<a id="sym-119412"></a>

## FChaosVDHeightFieldMeshGenerator::GenerateFromHeightField

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDHeightfieldMeshGenerator.cpp, строка 22 · function

```
void FChaosVDHeightFieldMeshGenerator::GenerateFromHeightField(const Chaos::FHeightField & InHeightField)
```

AST · строки 22–127

```
24 Объявляет — using namespace UE::Geometry;
26 Объявляет — const int32 VertexGridNumRows = InHeightField.GetNumRows();
27 Объявляет — const int32 VertexGridNumColumns = InHeightField.GetNumCols();
28 Объявляет — const int32 VertexCount = VertexGridNumRows * VertexGridNumColumns;
31 Объявляет — const int32 PolygonsGridNumRows = VertexGridNumRows -1;
32 Объявляет — const int32 PolygonsGridNumColumns = VertexGridNumColumns -1;
34 Объявляет — const int32 NumQuads = PolygonsGridNumRows * PolygonsGridNumColumns;
35 Объявляет — const int32 NumTris = NumQuads * 2;
37 Объявляет — const int32 NumNormals = NumTris * 3;
38 Объявляет — constexpr int32 NumUVs = 0;
40 Вызывает SetBufferSizes(VertexCount, NumTris, NumUVs, NumNormals)
43 Объявляет — constexpr int32 MaxRowsNumToProcessInSingleThread = 8;
45 Объявляет — EParallelForFlags VerticesProcessingLoopFlags = VertexGridNumRows > MaxRowsNumToProcessInSingleThread ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None;
48 Вызывает ParallelFor(VertexGridNumRows, [this, VertexGridNumColumns, &InHeightField](int32 RowIndex) { for (int32 ColumnIndex = 0; ColumnIndex < VertexGridNumColumns; ++ColumnIndex) { const int32 SampleIndex = RowIndex * VertexGridNumColumns + ColumnIndex; Vertices[SampleIndex] = InHeightField.GetPointScaled(SampleIndex); } }, VerticesProcessingLoopFlags)
57 Объявляет — EParallelForFlags PolygonsRowsProcessingLoopFlags = PolygonsGridNumRows > MaxRowsNumToProcessInSingleThread ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None;
59 Объявляет — FThreadSafeBool bHasHoles = false;
61 Вызывает ParallelFor(PolygonsGridNumRows, [this, VertexGridNumColumns, PolygonsGridNumColumns, &InHeightField, &bHasHoles](int32 RowIndex) { for (int32 ColumIndex = 0; ColumIndex < PolygonsGridNumColumns; ++ColumIndex) { if (InHeightField.IsHole(ColumIndex, RowIndex)) { bHasHoles = true; continue; } Chaos::TVec2<Chaos::FReal> CellCoordinates(ColumIndex,RowIndex); // Vertices of each corner of the current cell // Starting from the vertex index in the actual vertex grid instead of the polygon one const int32 Vertex0 = RowIndex * VertexGridNumColumns + ColumIndex; const int32 Vertex1 = Vertex0 + 1; const int32 Vertex2 = Vertex0 + VertexGridNumColumns; const int32 Vertex3 = Vertex2 + 1; // Define the two triangles that form the current cell and add it to the generator FIndex3i Triangle(Vertex0,Vertex3,Vertex1); FIndex3i Triangle2(Vertex0,Vertex2,Vertex3); // Calculate which index in the polygon grid we are creating we are supposed to be in if it was represented in one-dimension array // And then use that as Polygon id for both triangles we are creating to for the Quad polygon const int32 PolygonID = RowIndex * PolygonsGridNumColumns + ColumIndex; // The start triangle index will always be 2x the polygon index, because we have two triangles per polygon constexpr int32 TrianglesPerCell = 2; const int32 LocalTriangleStartIndex = PolygonID * TrianglesPerCell; AppendTriangle(CellCoordinates, Triangle, InHeightField, PolygonID, LocalTriangleStartIndex); AppendTriangle(CellCoordinates, Triangle2, InHeightField, PolygonID, LocalTriangleStartIndex + 1); } }, PolygonsRowsProcessingLoopFlags)
98 Если (bHasHoles)
100   Объявляет — int32 WriteIndex = 0;
101   Цикл — for (int32 ReadIndex = 0; ReadIndex < NumTris; ReadIndex++)
103     Объявляет — const UE::Geometry::FIndex3i& TriangleIndices = Triangles[ReadIndex];
106     Если (TriangleIndices.A < 0 || TriangleIndices.B < 0 || TriangleIndices.C < 0)
108       Переходит к следующей итерации — continue;
110     Если (WriteIndex != ReadIndex)
112       Записывает в Triangles[WriteIndex] значение TriangleIndices
113       Записывает в TrianglePolygonIDs[WriteIndex] значение TrianglePolygonIDs[ReadIndex]
114       Записывает в TriangleUVs[WriteIndex] значение TriangleUVs[ReadIndex]
115       Записывает в TriangleNormals[WriteIndex] значение TriangleNormals[ReadIndex]
117     Операция — WriteIndex++
120   Вызывает Triangles.SetNum(WriteIndex, EAllowShrinking::No)
121   Вызывает TrianglePolygonIDs.SetNum(WriteIndex, EAllowShrinking::No)
122   Вызывает TriangleUVs.SetNum(WriteIndex, EAllowShrinking::No)
123   Вызывает TriangleNormals.SetNum(WriteIndex, EAllowShrinking::No)
126 Записывает в bIsGenerated значение true
```

<a id="sym-119413"></a>

## FChaosVDHeightFieldMeshGenerator::GenerateFromHeightField::__anonf2df91980102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDHeightfieldMeshGenerator.cpp, строка 49 · function

```
FChaosVDHeightFieldMeshGenerator::GenerateFromHeightField::__anonf2df91980102(int32 RowIndex)
```

Лямбда AST · строки 49–55

```
48 Захват лямбды — [this, VertexGridNumColumns, &InHeightField]
50 Цикл — for (int32 ColumnIndex = 0; ColumnIndex < VertexGridNumColumns; ++ColumnIndex)
52   Объявляет — const int32 SampleIndex = RowIndex * VertexGridNumColumns + ColumnIndex;
53   Записывает в Vertices[SampleIndex] значение InHeightField.GetPointScaled(SampleIndex)
```

<a id="sym-119414"></a>

## FChaosVDHeightFieldMeshGenerator::GenerateFromHeightField::__anonf2df91980202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDHeightfieldMeshGenerator.cpp, строка 62 · function

```
FChaosVDHeightFieldMeshGenerator::GenerateFromHeightField::__anonf2df91980202(int32 RowIndex)
```

Лямбда AST · строки 62–95

```
61 Захват лямбды — [this, VertexGridNumColumns, PolygonsGridNumColumns, &InHeightField, &bHasHoles]
63 Цикл — for (int32 ColumIndex = 0; ColumIndex < PolygonsGridNumColumns; ++ColumIndex)
65   Если (InHeightField.IsHole(ColumIndex, RowIndex))
67     Записывает в bHasHoles значение true
68     Переходит к следующей итерации — continue;
71   Объявляет — Chaos::TVec2<Chaos::FReal> CellCoordinates(ColumIndex,RowIndex);
75   Объявляет — const int32 Vertex0 = RowIndex * VertexGridNumColumns + ColumIndex;
76   Объявляет — const int32 Vertex1 = Vertex0 + 1;
77   Объявляет — const int32 Vertex2 = Vertex0 + VertexGridNumColumns;
78   Объявляет — const int32 Vertex3 = Vertex2 + 1;
81   Объявляет — FIndex3i Triangle(Vertex0,Vertex3,Vertex1);
82   Объявляет — FIndex3i Triangle2(Vertex0,Vertex2,Vertex3);
86   Объявляет — const int32 PolygonID = RowIndex * PolygonsGridNumColumns + ColumIndex;
89   Объявляет — constexpr int32 TrianglesPerCell = 2;
90   Объявляет — const int32 LocalTriangleStartIndex = PolygonID * TrianglesPerCell;
92   Вызывает AppendTriangle(CellCoordinates, Triangle, InHeightField, PolygonID, LocalTriangleStartIndex)
93   Вызывает AppendTriangle(CellCoordinates, Triangle2, InHeightField, PolygonID, LocalTriangleStartIndex + 1)
```

<a id="sym-119415"></a>

## FChaosVDHeightFieldMeshGenerator::Generate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDHeightfieldMeshGenerator.cpp, строка 129 · function

```
UE::Geometry::FMeshShapeGenerator & FChaosVDHeightFieldMeshGenerator::Generate()
```

Границы Ctags · строки 129–133

```
131 Вызывает ensureAlwaysMsgf(bIsGenerated, TEXT("You need to call FChaosVDHeightFieldMeshGenerator::GenerateFromHeightField before calling Generate"))
132 Возвращает *this
```

<a id="sym-119416"></a>

## FChaosVDHeightFieldMeshGenerator::GenerateFromHeightField

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDHeightfieldMeshGenerator.h, строка 22 · prototype

```
void FChaosVDHeightFieldMeshGenerator::GenerateFromHeightField(const Chaos::FHeightField & InHeightField)
```

[Разбор связанной реализации](symbols-0120.md#sym-119412)

Комментарий исходника

```
Prepares the Mesh Generator so the Generate method can generate the desired Dynamic Mesh
@param InHeightField Implicit object used to generate the dynamic mesh
```

<a id="sym-119417"></a>

## FChaosVDHeightFieldMeshGenerator::Generate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDHeightfieldMeshGenerator.h, строка 24 · prototype

```
FMeshShapeGenerator & FChaosVDHeightFieldMeshGenerator::Generate()
```

[Разбор связанной реализации](symbols-0120.md#sym-119415)

<a id="sym-119418"></a>

## FChaosVDHeightFieldMeshGenerator::AppendTriangle

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDHeightfieldMeshGenerator.h, строка 27 · prototype

```
void FChaosVDHeightFieldMeshGenerator::AppendTriangle(const Chaos::TVec2<Chaos::FReal> & InCellCoordinates,const UE::Geometry::FIndex3i & InTriangle,const Chaos::FHeightField & InHeightField,int32 PolygonID,int32 TriangleIndex)
```

[Разбор связанной реализации](symbols-0120.md#sym-119411)

<a id="sym-119419"></a>

## FChaosVDIndependentDetailsPanelManager::FChaosVDIndependentDetailsPanelManager

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDIndependentDetailsPanelManager.cpp, строка 9 · function

```
FChaosVDIndependentDetailsPanelManager::FChaosVDIndependentDetailsPanelManager(const TSharedRef<SChaosVDMainTab> & InMainTab)
```

AST · строки 9–20

```
9 Инициализирует — : MainTab(InMainTab)
11 Вызывает AvailableDetailsPanelIDs.Add(FChaosVDTabID::IndependentDetailsPanel1)
12 Вызывает AvailableDetailsPanelIDs.Add(FChaosVDTabID::IndependentDetailsPanel2)
13 Вызывает AvailableDetailsPanelIDs.Add(FChaosVDTabID::IndependentDetailsPanel3)
14 Вызывает AvailableDetailsPanelIDs.Add(FChaosVDTabID::IndependentDetailsPanel4)
16 Вызывает InMainTab->RegisterTabSpawner<FChaosVDStandAloneObjectDetailsTab>(FChaosVDTabID::IndependentDetailsPanel1)
17 Вызывает InMainTab->RegisterTabSpawner<FChaosVDStandAloneObjectDetailsTab>(FChaosVDTabID::IndependentDetailsPanel2)
18 Вызывает InMainTab->RegisterTabSpawner<FChaosVDStandAloneObjectDetailsTab>(FChaosVDTabID::IndependentDetailsPanel3)
19 Вызывает InMainTab->RegisterTabSpawner<FChaosVDStandAloneObjectDetailsTab>(FChaosVDTabID::IndependentDetailsPanel4)
```

<a id="sym-119420"></a>

## FChaosVDIndependentDetailsPanelManager::GetAvailableStandAloneDetailsPanelTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDIndependentDetailsPanelManager.cpp, строка 22 · function

```
TSharedPtr<FChaosVDStandAloneObjectDetailsTab> FChaosVDIndependentDetailsPanelManager::GetAvailableStandAloneDetailsPanelTab()
```

AST · строки 22–48

```
24 Если (AvailableDetailsPanelIDs.IsEmpty())
26   Возвращает nullptr
29 Объявляет — TSharedPtr<SChaosVDMainTab> OwningTabPtr = MainTab.Pin();
30 Если (!OwningTabPtr.IsValid())
32   Возвращает nullptr
35 Если (const TSharedPtr<FTabManager> TabManager = OwningTabPtr->GetTabManager())
37   Объявляет — FName AvailableTabID = AvailableDetailsPanelIDs.Pop();
38   Если (const TSharedPtr<FChaosVDStandAloneObjectDetailsTab> DetailsTab = OwningTabPtr->GetTabSpawnerInstance<FChaosVDStandAloneObjectDetailsTab>(AvailableTabID).Pin())
40     Вызывает DetailsTab->OnTabDestroyed().AddSP(this, &FChaosVDIndependentDetailsPanelManager::HandleTabDestroyed, AvailableTabID)
41     Вызывает TabManager->TryInvokeTab(AvailableTabID)
43     Возвращает DetailsTab
47 Возвращает nullptr
```

<a id="sym-119421"></a>

## FChaosVDIndependentDetailsPanelManager::HandleTabDestroyed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDIndependentDetailsPanelManager.cpp, строка 50 · function

```
void FChaosVDIndependentDetailsPanelManager::HandleTabDestroyed(TSharedRef<SDockTab> Tab,FName TabID)
```

AST · строки 50–61

```
52 Вызывает AvailableDetailsPanelIDs.Add(TabID)
54 Если (TSharedPtr<SChaosVDMainTab> OwningTabPtr = MainTab.Pin())
56   Если (const TSharedPtr<FChaosVDStandAloneObjectDetailsTab> DetailsTab = OwningTabPtr->GetTabSpawnerInstance<FChaosVDStandAloneObjectDetailsTab>(TabID).Pin())
58     Вызывает DetailsTab->OnTabDestroyed().RemoveAll(this)
```

<a id="sym-119422"></a>

## FChaosVDIndependentDetailsPanelManager::FChaosVDIndependentDetailsPanelManager

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDIndependentDetailsPanelManager.h, строка 17 · prototype

```
FChaosVDIndependentDetailsPanelManager::FChaosVDIndependentDetailsPanelManager(const TSharedRef<SChaosVDMainTab> & InMainTab)
```

[Разбор связанной реализации](symbols-0120.md#sym-119419)

<a id="sym-119423"></a>

## FChaosVDIndependentDetailsPanelManager::GetAvailableStandAloneDetailsPanelTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDIndependentDetailsPanelManager.h, строка 20 · prototype

```
TSharedPtr<FChaosVDStandAloneObjectDetailsTab> FChaosVDIndependentDetailsPanelManager::GetAvailableStandAloneDetailsPanelTab()
```

[Разбор связанной реализации](symbols-0120.md#sym-119420)

Комментарий исходника

```
Returns a shared ptr to a new selection independent details panel tab or null if no panels are available
```

<a id="sym-119424"></a>

## FChaosVDIndependentDetailsPanelManager::HandleTabDestroyed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDIndependentDetailsPanelManager.h, строка 24 · prototype

```
void FChaosVDIndependentDetailsPanelManager::HandleTabDestroyed(TSharedRef<SDockTab> Tab,FName TabID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119421)

<a id="sym-119425"></a>

## FChaosVDMeshComponentPool::AddReferencedObjects

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDMeshComponentPool.cpp, строка 9 · function

```
void FChaosVDMeshComponentPool::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 9–15

```
11 Вызывает Collector.AddReferencedObject(CachedISMCOpaqueMaterialBase)
12 Вызывает Collector.AddReferencedObject(CachedISMCTranslucentBase)
13 Вызывает Collector.AddReferencedObject(CachedStaticMeshComponentTranslucentMaterialBase)
14 Вызывает Collector.AddReferencedObject(CachedStaticMeshComponentOpaqueMaterialBase)
```

<a id="sym-119426"></a>

## FChaosVDMeshComponentPool::FChaosVDMeshComponentPool

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDMeshComponentPool.cpp, строка 17 · function

```
FChaosVDMeshComponentPool::FChaosVDMeshComponentPool()
```

AST · строки 17–26

```
19 Записывает в CachedISMCOpaqueMaterialBase значение FChaosVDGeometryComponentUtils::GetBaseMaterialForType(EChaosVDMaterialType::ISMCOpaque)
20 Записывает в CachedISMCTranslucentBase значение FChaosVDGeometryComponentUtils::GetBaseMaterialForType(EChaosVDMaterialType::ISMCTranslucent)
21 Записывает в CachedStaticMeshComponentTranslucentMaterialBase значение FChaosVDGeometryComponentUtils::GetBaseMaterialForType(EChaosVDMaterialType::SMTranslucent)
22 Записывает в CachedStaticMeshComponentOpaqueMaterialBase значение FChaosVDGeometryComponentUtils::GetBaseMaterialForType(EChaosVDMaterialType::SMOpaque)
24 Вызывает StaticMeshComponentPool.SetPoolName(TEXT("Static Mesh Components Pool"))
25 Вызывает InstancedStaticMeshComponentPool.SetPoolName(TEXT("Instanced Static Mesh Components Pool"))
```

<a id="sym-119427"></a>

## FChaosVDMeshComponentPool::DisposeMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDMeshComponentPool.cpp, строка 28 · function

```
void FChaosVDMeshComponentPool::DisposeMeshComponent(UMeshComponent * MeshComponent)
```

AST · строки 28–38

```
30 Если (UChaosVDStaticMeshComponent* AsStaticMeshComponent = Cast<UChaosVDStaticMeshComponent>(MeshComponent))
32   Вызывает StaticMeshComponentPool.DisposeObject(AsStaticMeshComponent)
34 Иначе
34   Если (UChaosVDInstancedStaticMeshComponent* AsInstancedStaticMeshComponent = Cast<UChaosVDInstancedStaticMeshComponent>(MeshComponent))
36     Вызывает InstancedStaticMeshComponentPool.DisposeObject(AsInstancedStaticMeshComponent)
```

<a id="sym-119428"></a>

## FChaosVDMeshComponentPool::GetMaterialForType

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDMeshComponentPool.cpp, строка 40 · function

```
UMaterialInterface * FChaosVDMeshComponentPool::GetMaterialForType(EChaosVDMaterialType Type)
```

AST · строки 40–59

```
42 Выбор ветви — switch(Type)
44   Ветка EChaosVDMaterialType::SMTranslucent
45     Возвращает CachedStaticMeshComponentTranslucentMaterialBase
46   Ветка EChaosVDMaterialType::SMOpaque
47     Возвращает CachedStaticMeshComponentOpaqueMaterialBase
48   Ветка EChaosVDMaterialType::ISMCOpaque
49     Возвращает CachedISMCOpaqueMaterialBase
50   Ветка EChaosVDMaterialType::ISMCTranslucent
51     Возвращает CachedISMCTranslucentBase
52   Ветка default
54     Вызывает ensure(false)
55     Возвращает nullptr
```

<a id="sym-119429"></a>

## FChaosVDMeshComponentPool::FChaosVDMeshComponentPool

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDMeshComponentPool.h, строка 14 · prototype

```
FChaosVDMeshComponentPool::FChaosVDMeshComponentPool()
```

[Разбор связанной реализации](symbols-0120.md#sym-119426)

<a id="sym-119430"></a>

## FChaosVDMeshComponentPool::GetReferencerName

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDMeshComponentPool.h, строка 16 · function

```
FString FChaosVDMeshComponentPool::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FChaosVDMeshComponentPool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXT("FChaosVDMeshComponentPool")
```

<a id="sym-119431"></a>

## FChaosVDMeshComponentPool::AddReferencedObjects

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDMeshComponentPool.h, строка 21 · prototype

```
void FChaosVDMeshComponentPool::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0120.md#sym-119425)

<a id="sym-119432"></a>

## FChaosVDMeshComponentPool::AcquireMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDMeshComponentPool.h, строка 24 · prototype

```
TMeshComponent * FChaosVDMeshComponentPool::AcquireMeshComponent(UObject * Outer,FName Name)
```

[Разбор связанной реализации](symbols-0120.md#sym-119435)

<a id="sym-119433"></a>

## FChaosVDMeshComponentPool::DisposeMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDMeshComponentPool.h, строка 26 · prototype

```
void FChaosVDMeshComponentPool::DisposeMeshComponent(UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0120.md#sym-119427)

<a id="sym-119434"></a>

## FChaosVDMeshComponentPool::GetMaterialForType

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDMeshComponentPool.h, строка 28 · prototype

```
UMaterialInterface * FChaosVDMeshComponentPool::GetMaterialForType(EChaosVDMaterialType Type)
```

[Разбор связанной реализации](symbols-0120.md#sym-119428)

<a id="sym-119435"></a>

## FChaosVDMeshComponentPool::AcquireMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDMeshComponentPool.h, строка 42 · function

```
TMeshComponent * FChaosVDMeshComponentPool::AcquireMeshComponent(UObject * Outer,FName Name)
```

AST · строки 42–56

```
44 Если (std::is_base_of_v<UStaticMeshComponent, TMeshComponent> && !std::is_base_of_v<UInstancedStaticMeshComponent, TMeshComponent>)
46   Возвращает StaticMeshComponentPool.AcquireObject(Outer, Name)
48 Иначе
48   Если (std::is_base_of_v<UInstancedStaticMeshComponent, TMeshComponent>)
50     Возвращает InstancedStaticMeshComponentPool.AcquireObject(Outer, Name)
52   Иначе
54     Возвращает nullptr
```

<a id="sym-119436"></a>

## DEFINE_LOG_CATEGORY

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosVDEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-119437"></a>

## __anon15cc1d6d0102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 38 · function

```
__anon15cc1d6d0102(const TArray<FString>& Args)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — []
39 Вызывает FChaosVDModule::Get().TakePlaybackEngineStateSnapshot()
```

<a id="sym-119438"></a>

## FChaosVDModule::Get

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 45 · function

```
FChaosVDModule & FChaosVDModule::Get()
```

Границы Ctags · строки 45–48

```
47 Возвращает FModuleManager::Get().LoadModuleChecked<FChaosVDModule>(TEXT("ChaosVD"))
```

<a id="sym-119439"></a>

## FChaosVDModule::StartupModule

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 50 · function

```
void FChaosVDModule::StartupModule()
```

AST · строки 50–100

```
52 Вызывает FChaosVDStyle::Initialize()
54 Вызывает FChaosVDCommands::Register()
56 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FChaosVDTabID::ChaosVisualDebuggerTab, FOnSpawnTab::CreateRaw(this, &FChaosVDModule::SpawnMainTab)) .SetDisplayName(LOCTEXT("VisualDebuggerTabTitle", "Chaos Visual Debugger")) .SetTooltipText(LOCTEXT("VisualDebuggerTabDesc", "Opens the Chaos Visual Debugger window")) .SetIcon(FSlateIcon(FChaosVDStyle::GetStyleSetName(), "ChaosVisualDebugger")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory())
62 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
63   Записывает в ChaosVDTraceManager значение MakeShared<UE::TraceBasedDebuggers::FTraceSessionsManager>( FChaosVDRuntimeModule::Get() , FChaosVDEngineEditorBridge::Get() , MakeShared<FChaosVDTraceModule>() , /*DefaultSavePath*/TEXT("ChaosVisualDebugger"))
71   Вызывает ChaosVDTraceManager->SetSaveRecordingsToDisk(MakeAttributeLambda([] { if (const UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>()) { return Settings->bSaveRecordingsToDisk; } return false; }))
80   Вызывает ChaosVDTraceManager->SetSavePathOverride(MakeAttributeLambda([] { if (const UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>()) { return Settings->DefaultSavePathOverride; } return FFilePath{}; }))
89   Вызывает UE::Trace::ToggleChannel(TEXT("ChaosVD"), /*bEnabled*/true)
92 Если (IsStandaloneChaosVisualDebugger())
96   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FChaosVDModule::SpawnCVDTab)
99 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FChaosVDModule::CloseActiveInstances)
```

<a id="sym-119440"></a>

## FChaosVDModule::StartupModule::__anon15cc1d6d0202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 72 · function

```
FChaosVDModule::StartupModule::__anon15cc1d6d0202
```

Лямбда AST · строки 72–78

```
71 Захват лямбды — []
73 Если (const UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
75   Возвращает Settings->bSaveRecordingsToDisk
77 Возвращает false
```

<a id="sym-119441"></a>

## FChaosVDModule::StartupModule::__anon15cc1d6d0302

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 81 · function

```
FChaosVDModule::StartupModule::__anon15cc1d6d0302
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — []
82 Если (const UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
84   Возвращает Settings->DefaultSavePathOverride
86 Возвращает FFilePath{}
```

<a id="sym-119442"></a>

## FChaosVDModule::ShutdownModule

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 102 · function

```
void FChaosVDModule::ShutdownModule()
```

AST · строки 102–122

```
104 Вызывает FChaosVDStyle::Shutdown()
106 Вызывает FChaosVDCommands::Unregister()
108 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(FChaosVDTabID::ChaosVisualDebuggerTab)
110 Если (IsStandaloneChaosVisualDebugger())
112   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
115 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
117 Вызывает CloseActiveInstances()
119 Вызывает FChaosVDExtensionsManager::TearDown()
121 Вызывает FChaosVDSettingsManager::TearDown()
```

<a id="sym-119443"></a>

## FChaosVDModule::SpawnCVDTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 124 · function

```
void FChaosVDModule::SpawnCVDTab()
```

AST · строки 124–133

```
126 Если (IsStandaloneChaosVisualDebugger())
129   Вызывает FModuleManager::Get().LoadModule("StatusBar")
132 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FChaosVDTabID::ChaosVisualDebuggerTab)
```

<a id="sym-119444"></a>

## FChaosVDModule::SpawnMainTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 135 · function

```
TSharedRef<SDockTab> FChaosVDModule::SpawnMainTab(const FSpawnTabArgs & Args)
```

AST · строки 135–163

```
137 Объявляет — TSharedRef<SDockTab> MainTabInstance = SNew(SDockTab) .TabRole(ETabRole::MajorTab) .Label(LOCTEXT("MainTabLabel", "Chaos Visual Debugger")) .ToolTipText(LOCTEXT("MainTabToolTip", "Chaos Visual Debugger is an experimental tool and it can be unstable"));
145 Объявляет — const TSharedPtr<FChaosVDEngine> ChaosVDEngineInstance = MakeShared<FChaosVDEngine>();
146 Вызывает ChaosVDEngineInstance->Initialize()
148 Вызывает MainTabInstance->SetContent ( SNew(SChaosVDMainTab, ChaosVDEngineInstance) .OwnerTab(MainTabInstance.ToSharedPtr()) )
154 Объявляет — const FGuid InstanceGuid = ChaosVDEngineInstance->GetInstanceGuid();
155 Вызывает RegisterChaosVDEngineInstance(InstanceGuid, ChaosVDEngineInstance)
157 Объявляет — const SDockTab::FOnTabClosedCallback ClosedCallback = SDockTab::FOnTabClosedCallback::CreateRaw(this, &FChaosVDModule::HandleTabClosed, InstanceGuid);
158 Вызывает MainTabInstance->SetOnTabClosed(ClosedCallback)
160 Вызывает RegisterChaosVDTabInstance(InstanceGuid, MainTabInstance.ToSharedPtr())
162 Возвращает MainTabInstance
```

<a id="sym-119445"></a>

## FChaosVDModule::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 165 · function

```
void FChaosVDModule::HandleTabClosed(TSharedRef<SDockTab> ClosedTab,FGuid InstanceGUID)
```

AST · строки 165–195

```
167 Если (IsStandaloneChaosVisualDebugger())
170   Вызывает RequestEngineExit(TEXT("MainCVDTabClosed"))
180 Если (bIsShuttingDown)
182   Вызывает DeregisterChaosVDTabInstance(InstanceGUID)
183   Вызывает DeregisterChaosVDEngineInstance(InstanceGUID)
185 Иначе
187   Вызывает DeregisterChaosVDTabInstance(InstanceGUID)
189   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, InstanceGUID](float DeltaTime)->bool { DeregisterChaosVDEngineInstance(InstanceGUID); return false; }))
```

<a id="sym-119446"></a>

## FChaosVDModule::HandleTabClosed::__anon15cc1d6d0402

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 190 · function

```
bool FChaosVDModule::HandleTabClosed::__anon15cc1d6d0402(float DeltaTime)
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [this, InstanceGUID]
191 Вызывает DeregisterChaosVDEngineInstance(InstanceGUID)
192 Возвращает false
```

<a id="sym-119447"></a>

## FChaosVDModule::RegisterChaosVDEngineInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 197 · function

```
void FChaosVDModule::RegisterChaosVDEngineInstance(const FGuid & InstanceGuid,TSharedPtr<FChaosVDEngine> Instance)
```

Передаёт управление ActiveChaosVDInstances.Add с аргументами InstanceGuid, Instance. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает ActiveChaosVDInstances.Add(InstanceGuid, Instance)
```

<a id="sym-119448"></a>

## FChaosVDModule::DeregisterChaosVDEngineInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 202 · function

```
void FChaosVDModule::DeregisterChaosVDEngineInstance(const FGuid & InstanceGuid)
```

AST · строки 202–213

```
204 Если (TSharedPtr<FChaosVDEngine>* InstancePtrPtr = ActiveChaosVDInstances.Find(InstanceGuid))
206   Если (TSharedPtr<FChaosVDEngine> InstancePtr = *InstancePtrPtr)
208     Вызывает InstancePtr->DeInitialize()
211   Вызывает ActiveChaosVDInstances.Remove(InstanceGuid)
```

<a id="sym-119449"></a>

## FChaosVDModule::RegisterChaosVDTabInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 215 · function

```
void FChaosVDModule::RegisterChaosVDTabInstance(const FGuid & InstanceGuid,TSharedPtr<SDockTab> Instance)
```

Передаёт управление ActiveCVDTabs.Add с аргументами InstanceGuid, Instance. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает ActiveCVDTabs.Add(InstanceGuid, Instance)
```

<a id="sym-119450"></a>

## FChaosVDModule::DeregisterChaosVDTabInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 220 · function

```
void FChaosVDModule::DeregisterChaosVDTabInstance(const FGuid & InstanceGuid)
```

Передаёт управление ActiveCVDTabs.Remove с аргументами InstanceGuid. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает ActiveCVDTabs.Remove(InstanceGuid)
```

<a id="sym-119451"></a>

## FChaosVDModule::CloseActiveInstances

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 225 · function

```
void FChaosVDModule::CloseActiveInstances()
```

AST · строки 225–243

```
227 Записывает в bIsShuttingDown значение true
228 Перебор — for (const TPair<FGuid, TWeakPtr<SDockTab>>& CVDTabWithID : ActiveCVDTabs)
230   Если (TSharedPtr<SDockTab> CVDTab = CVDTabWithID.Value.Pin())
232     Вызывает CVDTab->RequestCloseTab()
234   Иначе
237     Вызывает DeregisterChaosVDEngineInstance(CVDTabWithID.Key)
241 Вызывает ActiveChaosVDInstances.Reset()
242 Вызывает ActiveCVDTabs.Reset()
```

<a id="sym-119452"></a>

## FChaosVDModule::IsStandaloneChaosVisualDebugger

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 245 · function

```
bool FChaosVDModule::IsStandaloneChaosVisualDebugger()
```

AST · строки 245–248

```
247 Возвращает FPlatformProperties::IsProgram() && FApp::GetProjectName() == ChaosVisualDebuggerProgramName
```

<a id="sym-119453"></a>

## FChaosVDModule::ReloadInstanceUI

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 250 · function

```
void FChaosVDModule::ReloadInstanceUI(FGuid InstanceGUID)
```

AST · строки 250–272

```
255 Объявляет — TWeakPtr<SDockTab>* ActiveTabPtrPtr = ActiveCVDTabs.Find(InstanceGUID);
256 Если (TSharedPtr<SDockTab> TabPtr = ActiveTabPtrPtr ? ActiveTabPtrPtr->Pin() : nullptr)
258   Объявляет — TSharedPtr<FChaosVDEngine>* ChaosVDEngineInstancePtrPtr = ActiveChaosVDInstances.Find(InstanceGUID);
259   Если (TSharedPtr<FChaosVDEngine> ChaosVDEngineInstancePtr = ChaosVDEngineInstancePtrPtr ? *ChaosVDEngineInstancePtrPtr : nullptr)
261     Вызывает TabPtr->SetContent(SNew(SChaosVDMainTab, ChaosVDEngineInstancePtr).OwnerTab(TabPtr))
263   Иначе
265     Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%s]: Failed to find CVD engine instance with ID [%ls]. The UI was not reloaded.", __func__, *InstanceGUID.ToString())
268 Иначе
270   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%s]: Failed to find CVD tab instance with ID [%ls]. The UI was not reloaded.", __func__, *InstanceGUID.ToString())
```

<a id="sym-119454"></a>

## FChaosVDModule::TakePlaybackEngineStateSnapshot

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDModule.cpp, строка 275 · function

```
void FChaosVDModule::TakePlaybackEngineStateSnapshot()
```

AST · строки 275–333

```
277 Если (ActiveChaosVDInstances.IsEmpty())
279   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%s]: There are no active CVD Instances.", __func__)
280   Завершает вызов без значения
283 Если (ActiveChaosVDInstances.Num() > 1)
285   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%s]: Snapshots can only be taken when only one CVD instance is active.", __func__)
286   Завершает вызов без значения
289 Объявляет — TSharedPtr<FChaosVDEngine> CVDEngineInstance;
290 Перебор — for (const TPair<FGuid, TSharedPtr<FChaosVDEngine>>& EngineInstanceWithID : ActiveChaosVDInstances)
292   Если (EngineInstanceWithID.Value)
294     Записывает в CVDEngineInstance значение EngineInstanceWithID.Value
295     Выходит из ближайшего цикла или switch — break;
299 Объявляет — FChaosVDPlaybackEngineSnapshot StateData = CVDEngineInstance->GetPlaybackController()->GeneratePlaybackEngineSnapshot();
301 Объявляет — TArray<FString> OutSelectedFilenames;
302 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
304   Объявляет — FString ExtensionStr;
305   Обновляет ExtensionStr операцией += с TEXT("CVD Playback Engine State|*.cvdplaystate")
307   Вызывает DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("PlaybackSnapshotSaveDialogTitle", "Dump Playback Engine Sate").ToString(), *FPaths::ProfilingDir(), TEXT(""), *ExtensionStr, EFileDialogFlags::None, OutSelectedFilenames )
318 Если (!OutSelectedFilenames.IsEmpty())
320   Объявляет — const FString& TargetFilePath = OutSelectedFilenames[0];
322   Объявляет — IFileManager& FileManager = IFileManager::Get();
323   Объявляет — FArchive* FileWriter = FileManager.CreateFileWriter(*TargetFilePath);
325   Объявляет — TArray<uint8> RawData;
326   Объявляет — FMemoryWriter MemWriter(RawData);
327   Вызывает FChaosVDPlaybackEngineSnapshot::StaticStruct()->SerializeTaggedProperties(MemWriter, reinterpret_cast<uint8*>(&StateData),FChaosVDPlaybackEngineSnapshot::StaticStruct(), nullptr)
329   Вызывает FileWriter->Serialize(RawData.GetData(), RawData.Num())
330   Вызывает FileWriter->Close()
331   Вызывает FPlatformProcess::ExploreFolder(*TargetFilePath)
```

<a id="sym-119455"></a>

## FChaosVDStandAloneObjectDetailsTab::AddUnsupportedStruct

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectDetailsTab.cpp, строка 27 · function

```
void FChaosVDStandAloneObjectDetailsTab::AddUnsupportedStruct(const UStruct * Struct)
```

Передаёт управление UnsupportedStructs.Add с аргументами Struct. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает UnsupportedStructs.Add(Struct)
```

<a id="sym-119456"></a>

## FChaosVDStandAloneObjectDetailsTab::IsSupportedStruct

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectDetailsTab.cpp, строка 32 · function

```
bool FChaosVDStandAloneObjectDetailsTab::IsSupportedStruct(const TWeakObjectPtr<const UStruct> & InWeakStructPtr)
```

AST · строки 32–35

```
34 Возвращает !UnsupportedStructs.Contains(InWeakStructPtr)
```

<a id="sym-119457"></a>

## FChaosVDStandAloneObjectDetailsTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectDetailsTab.cpp, строка 37 · function

```
TSharedRef<SDockTab> FChaosVDStandAloneObjectDetailsTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 37–97

```
39 Объявляет — TSharedRef<SDockTab> DetailsPanelTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("DetailsPanel", "Details")) .ToolTipText(LOCTEXT("DetailsPanelToolTip", "See the details of the selected object"));
46 Вызывает AddUnsupportedStruct(FChaosVDConstraintDataWrapperBase::StaticStruct())
47 Вызывает AddUnsupportedStruct(FChaosVDQueryDataWrapper::StaticStruct())
48 Вызывает AddUnsupportedStruct(FChaosVDParticlePairMidPhase::StaticStruct())
50 Объявляет — float CurrentSlotSize = 0;
52 Если (const TSharedPtr<SChaosVDMainTab> MainTabPtr = OwningTabWidget.Pin())
54   Вызывает DetailsPanelTab->SetContent ( SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(DetailsSplitter, SSplitter) .MinimumSlotHeight(60.0f) .Orientation(Orient_Vertical) .Style(FAppStyle::Get(), "SplitterDark") .PhysicalSplitterHandleSize(2.0f) + SSplitter::Slot() [ SAssignNew(DetailsPanelView, SChaosVDDetailsView, MainTabPtr.ToSharedRef()) ] ] )
71   Операция — DetailsSplitter->AddSlot(0) .Value(.2f) [ SAssignNew(GeometryTreeWidget, SChaosVDGeometryTree, GetChaosVDScene()) ]
76   Записывает в CurrentSlotSize значение DetailsSplitter->SlotAt(0).GetSizeValue()
78 Иначе
80   Вызывает DetailsPanelTab->SetContent(GenerateErrorWidget())
83 Если (CurrentSlotSize != 0)
85   Записывает в SavedSplitSize значение CurrentSlotSize
88 Вызывает UpdateTreeDetailsSplit(nullptr)
90 Вызывает DetailsPanelTab->SetTabIcon(FChaosVDStyle::Get().GetBrush("TabIconDetailsPanel"))
92 Записывает в SpawnedTab значение DetailsPanelTab
94 Вызывает HandleTabSpawned(DetailsPanelTab)
96 Возвращает DetailsPanelTab
```

<a id="sym-119458"></a>

## FChaosVDStandAloneObjectDetailsTab::UpdateTabLabel

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectDetailsTab.cpp, строка 99 · function

```
void FChaosVDStandAloneObjectDetailsTab::UpdateTabLabel(const FText & NewLabel)
```

AST · строки 99–106

```
101 Если (TSharedPtr<SDockTab> Tab = SpawnedTab.Pin())
103   Вызывает Tab->SetLabel(NewLabel)
104   Вызывает Tab->SetTabToolTipWidget(SNew(SToolTip).Text(NewLabel))
```

<a id="sym-119459"></a>

## FChaosVDStandAloneObjectDetailsTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectDetailsTab.cpp, строка 108 · function

```
void FChaosVDStandAloneObjectDetailsTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

AST · строки 108–116

```
110 Вызывает FChaosVDTabSpawnerBase::HandleTabClosed(InTabClosed)
112 Вызывает SpawnedTab.Reset()
113 Вызывает GeometryTreeWidget.Reset()
114 Вызывает DetailsSplitter.Reset()
115 Вызывает DetailsPanelView.Reset()
```

<a id="sym-119460"></a>

## FChaosVDStandAloneObjectDetailsTab::UpdateTreeDetailsSplit

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectDetailsTab.cpp, строка 118 · function

```
void FChaosVDStandAloneObjectDetailsTab::UpdateTreeDetailsSplit(const FChaosVDSceneParticle * Particle)
```

AST · строки 118–152

```
120 Если (!GeometryTreeWidget || !DetailsSplitter || DetailsSplitter->GetChildren()->NumSlot() < 2)
122   Завершает вызов без значения
124 Вызывает GeometryTreeWidget->SetDataToInspect(Particle)
125 Если (Particle == nullptr)
127   Объявляет — float CurrentSize = DetailsSplitter->SlotAt(0).GetSizeValue();
128   Если (CurrentSize != 0)
130     Записывает в SavedSplitSize значение CurrentSize
132   Вызывает DetailsSplitter->SlotAt(0).SetSizeValue(0)
133   Вызывает DetailsSplitter->SlotAt(0).SetResizable(false)
134   Вызывает DetailsSplitter->SlotAt(1).SetResizable(false)
135   Вызывает GeometryTreeWidget->SetVisibility(EVisibility::Hidden)
137 Иначе
139   Вызывает GeometryTreeWidget->SetVisibility(EVisibility::All)
140   Вызывает DetailsSplitter->SlotAt(0).SetResizable(true)
141   Вызывает DetailsSplitter->SlotAt(1).SetResizable(true)
142   Объявляет — float CurrentSize = DetailsSplitter->SlotAt(0).GetSizeValue();
143   Если (CurrentSize != 0)
145     Записывает в SavedSplitSize значение CurrentSize
147   Если (SavedSplitSize != 0)
149     Вызывает DetailsSplitter->SlotAt(0).SetSizeValue(SavedSplitSize)
```

<a id="sym-119461"></a>

## FChaosVDObjectDetailsTab::HandleActorsSelection

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectDetailsTab.cpp, строка 154 · function

```
void FChaosVDObjectDetailsTab::HandleActorsSelection(TArrayView<AActor * > SelectedActors)
```

AST · строки 154–173

```
156 Если (SelectedActors.Num() > 0)
159   Вызывает ensure(SelectedActors.Num() == 1)
161   Записывает в CurrentSelectedObject значение SelectedActors[0]
163   Если (DetailsPanelView)
165     Вызывает DetailsPanelView->SetSelectedObject(CurrentSelectedObject.Get())
168 Иначе
170   Записывает в CurrentSelectedObject значение nullptr
172 Вызывает UpdateTreeDetailsSplit(nullptr)
```

<a id="sym-119462"></a>

## FChaosVDObjectDetailsTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectDetailsTab.cpp, строка 175 · function

```
TSharedRef<SDockTab> FChaosVDObjectDetailsTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 175–196

```
177 Объявляет — TSharedRef<SDockTab> NewTab = FChaosVDStandAloneObjectDetailsTab::HandleTabSpawnRequest(Args);
179 Если (const TSharedPtr<FChaosVDScene> ScenePtr = GetChaosVDScene().Pin())
181   Вызывает RegisterSelectionSetObject(ScenePtr->GetElementSelectionSet())
183   Если (TSharedPtr<FChaosVDSolverDataSelection> SolverDataSelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin())
185     Вызывает SolverDataSelectionObject->GetDataSelectionChangedDelegate().AddSP(this, &FChaosVDObjectDetailsTab::HandleSolverDataSelectionChange)
190 Если (DetailsPanelView.IsValid() && CurrentSelectedObject.IsValid())
192   Вызывает DetailsPanelView->SetSelectedObject(CurrentSelectedObject.Get())
195 Возвращает NewTab
```

<a id="sym-119463"></a>

## FChaosVDObjectDetailsTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectDetailsTab.cpp, строка 198 · function

```
void FChaosVDObjectDetailsTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

AST · строки 198–209

```
200 Если (const TSharedPtr<FChaosVDScene> ScenePtr = GetChaosVDScene().Pin())
202   Если (TSharedPtr<FChaosVDSolverDataSelection> SolverDataSelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin())
204     Вызывает SolverDataSelectionObject->GetDataSelectionChangedDelegate().RemoveAll(this)
208 Вызывает FChaosVDStandAloneObjectDetailsTab::HandleTabClosed(InTabClosed)
```

<a id="sym-119464"></a>

## FChaosVDObjectDetailsTab::HandlePostSelectionChange

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectDetailsTab.cpp, строка 211 · function

```
void FChaosVDObjectDetailsTab::HandlePostSelectionChange(const UTypedElementSelectionSet * ChangedSelectionSet)
```

AST · строки 211–243

```
213 Объявляет — TArray<AActor*> SelectedActors = ChangedSelectionSet->GetSelectedObjects<AActor>();
214 Если (SelectedActors.Num() > 0)
216   Вызывает HandleActorsSelection(SelectedActors)
217   Завершает вызов без значения
220 Объявляет — constexpr int32 MaxElements = 1;
221 Объявляет — TArray<FTypedElementHandle, TInlineAllocator<MaxElements>> SelectedParticlesHandles;
222 Вызывает ChangedSelectionSet->GetSelectedElementHandles(SelectedParticlesHandles, UChaosVDSelectionInterface::StaticClass())
224 Если (SelectedParticlesHandles.Num() > 0)
227   Вызывает ensure(SelectedParticlesHandles.Num() == MaxElements)
229   Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
231   Вызывает DetailsPanelView->SetSelectedStruct(GetStructOnScopeDataFromTypedElementHandle(SelectedParticlesHandles[0]))
233   Объявляет — const FStructTypedElementData* StructElement = SelectedParticlesHandles[0].GetData<FStructTypedElementData>(true);
234   Объявляет — const FChaosVDSceneParticle* PartPtr = StructElement ? StructElement->GetData<FChaosVDSceneParticle>() : nullptr;
235   Вызывает UpdateTreeDetailsSplit(PartPtr)
237   Завершает вызов без значения
240 Вызывает UpdateTreeDetailsSplit(nullptr)
241 Вызывает DetailsPanelView->SetSelectedObject(nullptr)
242 Вызывает DetailsPanelView->SetSelectedStruct(nullptr)
```

<a id="sym-119465"></a>

## FChaosVDObjectDetailsTab::HandleSolverDataSelectionChange

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectDetailsTab.cpp, строка 245 · function

```
void FChaosVDObjectDetailsTab::HandleSolverDataSelectionChange(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & SelectionHandle)
```

AST · строки 245–258

```
247 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = SelectionHandle ? SelectionHandle->GetDataAsStructScope() : nullptr;
248 Если (!StructOnScope || !IsSupportedStruct(StructOnScope->GetStructPtr()))
250   Вызывает DetailsPanelView->SetSelectedStruct(nullptr)
251   Вызывает UpdateTreeDetailsSplit(nullptr)
252   Завершает вызов без значения
255 Вызывает HandleActorsSelection(TArrayView<AActor*>())
257 Вызывает DetailsPanelView->SetSelectedStruct(SelectionHandle->GetCustomDataReadOnlyStructViewForDetails())
```

<a id="sym-119466"></a>

## TChaosVDObjectPool::TChaosVDObjectPool

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 27 · prototype

```
TChaosVDObjectPool::TChaosVDObjectPool()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-119467"></a>

## TChaosVDObjectPool::AddReferencedObjects

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 30 · prototype

```
void TChaosVDObjectPool::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0120.md#sym-119475)

<a id="sym-119468"></a>

## TChaosVDObjectPool::SetPoolName

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 32 · function

```
void TChaosVDObjectPool::SetPoolName(const FString & InName)
```

Выполняет присваивание PoolName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в PoolName значение InName
```

<a id="sym-119469"></a>

## TChaosVDObjectPool::GetReferencerName

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 34 · function

```
FString TChaosVDObjectPool::GetReferencerName() const
```

AST · строки 34–37

```
36 Возвращает PoolName
```

<a id="sym-119470"></a>

## TChaosVDObjectPool::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 39 · prototype

```
bool TChaosVDObjectPool::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0120.md#sym-119476)

<a id="sym-119471"></a>

## TChaosVDObjectPool::AcquireObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 41 · prototype

```
ObjectType * TChaosVDObjectPool::AcquireObject(UObject * Outer,FName Name)
```

[Разбор связанной реализации](symbols-0120.md#sym-119479)

<a id="sym-119472"></a>

## TChaosVDObjectPool::DisposeObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 43 · prototype

```
void TChaosVDObjectPool::DisposeObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0120.md#sym-119480)

<a id="sym-119473"></a>

## TChaosVDObjectPool::DestroyUObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 48 · prototype

```
void TChaosVDObjectPool::DestroyUObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0120.md#sym-119481)

<a id="sym-119474"></a>

## TChaosVDObjectPool::~TChaosVDObjectPool

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 60 · function

```
TChaosVDObjectPool::~TChaosVDObjectPool()
```

AST · строки 60–75

```
62 Объявляет — float HitMissRatio = PoolRequests > 0 ? ((static_cast<float>(PoolHits) / static_cast<float>(PoolRequests)) * 100.0f) : 0;
63 Вызывает UE_LOGF(LogChaosVDEditor, Log, "Object pooling Statics for pool [%ls] | Hits [%d] | Total Acquire requests [%d] | [%f] percent hit/miss ratio", *PoolName, PoolHits, PoolRequests, HitMissRatio)
65 Если (FChaosVDObjectPoolCVars::bUseObjectPool)
67   Объявляет — FWriteScopeLock WriteLock(PoolLock);
68   Перебор — for (TObjectPtr<ObjectType> ObjectToDestroy : PooledObjects)
70     Вызывает DestroyUObject(ObjectToDestroy.Get())
73   Вызывает PooledObjects.Empty()
```

<a id="sym-119475"></a>

## TChaosVDObjectPool::AddReferencedObjects

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 78 · function

```
void TChaosVDObjectPool::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами PooledObjects. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Collector.AddReferencedObjects(PooledObjects)
```

<a id="sym-119476"></a>

## TChaosVDObjectPool::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 84 · function

```
bool TChaosVDObjectPool::Tick(float DeltaTime)
```

AST · строки 84–133

```
86 Объявляет — constexpr int32 MinimumPoolSize = 250;
87 Если (FChaosVDObjectPoolCVars::bUseObjectPool && PoolSize < MinimumPoolSize && !bGrowingPoolInBackground)
89   Объявляет — const int32 ObjectsToCreate = MinimumPoolSize - PoolSize;
90   Вызывает UE::Tasks::Launch(TEXT("GrowingCVDObjectPool"), [this, ObjectsToCreate]() { bGrowingPoolInBackground = true; TArray<TObjectPtr<ObjectType>, TInlineAllocator<MinimumPoolSize>> CreatedObjects; UPackage* TransientPackage = GetTransientPackage(); for (int32 Count = 0; Count < ObjectsToCreate; Count++) { const FName NewName = MakeUniqueObjectName(TransientPackage, ObjectType::StaticClass()); ObjectType* CreatedObject = nullptr; if (ObjectFactoryOverride) { CreatedObject = ObjectFactoryOverride(TransientPackage, NewName); } else { CreatedObject = NewObject<ObjectType>(TransientPackage, NewName); } CreatedObjects.Emplace(CreatedObject); } { FWriteScopeLock WriteLock(PoolLock); PooledObjects.Append(CreatedObjects); PoolSize = PooledObjects.Num(); // Clear the async flag. It seems to be added to objects created outside the GT and prevents the object from being GC'd // We intend to use these objects only in the GT ParallelFor(CreatedObjects.Num(), [&CreatedObjects](int32 ObjectIndex) { CreatedObjects[ObjectIndex]->ClearInternalFlags(EInternalObjectFlags::Async); }); } bGrowingPoolInBackground = false; })
132 Возвращает true
```

<a id="sym-119477"></a>

## TChaosVDObjectPool::Tick::__anonaa74119d0102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 91 · function

```
TChaosVDObjectPool::Tick::__anonaa74119d0102()
```

Лямбда AST · строки 91–129

```
90 Захват лямбды — [this, ObjectsToCreate]
92 Записывает в bGrowingPoolInBackground значение true
93 Объявляет — TArray<TObjectPtr<ObjectType>, TInlineAllocator<MinimumPoolSize>> CreatedObjects;
95 Объявляет — UPackage* TransientPackage = GetTransientPackage();
97 Цикл — for (int32 Count = 0; Count < ObjectsToCreate; Count++)
99   Объявляет — const FName NewName = MakeUniqueObjectName(TransientPackage, ObjectType::StaticClass());
101   Объявляет — ObjectType* CreatedObject = nullptr;
102   Если (ObjectFactoryOverride)
104     Записывает в CreatedObject значение ObjectFactoryOverride(TransientPackage, NewName)
106   Иначе
108     Записывает в CreatedObject значение NewObject<ObjectType>(TransientPackage, NewName)
111   Вызывает CreatedObjects.Emplace(CreatedObject)
115 Объявляет — FWriteScopeLock WriteLock(PoolLock);
117 Вызывает PooledObjects.Append(CreatedObjects)
118 Записывает в PoolSize значение PooledObjects.Num()
122 Вызывает ParallelFor(CreatedObjects.Num(), [&CreatedObjects](int32 ObjectIndex) { CreatedObjects[ObjectIndex]->ClearInternalFlags(EInternalObjectFlags::Async); })
128 Записывает в bGrowingPoolInBackground значение false
```

<a id="sym-119478"></a>

## TChaosVDObjectPool::Tick::__anonaa74119d0102::__anonaa74119d0202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 123 · function

```
TChaosVDObjectPool::Tick::__anonaa74119d0102::__anonaa74119d0202(int32 ObjectIndex)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [&CreatedObjects]
124 Вызывает CreatedObjects[ObjectIndex]->ClearInternalFlags(EInternalObjectFlags::Async)
```

<a id="sym-119479"></a>

## TChaosVDObjectPool::AcquireObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 136 · function

```
ObjectType * TChaosVDObjectPool::AcquireObject(UObject * Outer,FName Name)
```

AST · строки 136–185

```
138 Операция — PoolRequests++
141 Если (FChaosVDObjectPoolCVars::bUseObjectPool && PoolSize > 0)
143   Объявляет — ObjectType* Object = nullptr;
146   Объявляет — FWriteScopeLock WriteLock(PoolLock);
147   Записывает в Object значение PooledObjects.Pop()
148   Записывает в PoolSize значение PooledObjects.Num()
151   Если (Object)
153     Объявляет — const FName NewName = MakeUniqueObjectName(Outer, ObjectType::StaticClass(), Name);
154     Вызывает Object->Rename(*NewName.ToString() , Outer, REN_NonTransactional | REN_DoNotDirty | REN_SkipGeneratedClasses | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
156     Если (IChaosVDPooledObject* AsPooledObject = Cast<IChaosVDPooledObject>(Object))
158       Вызывает AsPooledObject->OnAcquired()
161     Операция — PoolHits++
163     Возвращает Object
167 Объявляет — const FName NewName = MakeUniqueObjectName(Outer, ObjectType::StaticClass(), Name);
169 Объявляет — ObjectType* CreatedObject = nullptr;
170 Если (ObjectFactoryOverride)
172   Записывает в CreatedObject значение ObjectFactoryOverride(Outer, NewName)
174 Иначе
176   Записывает в CreatedObject значение NewObject<ObjectType>(Outer, NewName)
179 Если (IChaosVDPooledObject* AsPooledObject = Cast<IChaosVDPooledObject>(CreatedObject))
181   Вызывает AsPooledObject->OnAcquired()
184 Возвращает CreatedObject
```

<a id="sym-119480"></a>

## TChaosVDObjectPool::DisposeObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 188 · function

```
void TChaosVDObjectPool::DisposeObject(UObject * Object)
```

AST · строки 188–214

```
192 Если (!FChaosVDObjectPoolCVars::bUseObjectPool)
194   Вызывает DestroyUObject(Object)
196   Завершает вызов без значения
199 Если (IChaosVDPooledObject* AsPooledObject = Cast<IChaosVDPooledObject>(Object))
201   Вызывает AsPooledObject->OnDisposed()
204 Объявляет — UPackage* TransientPackage = GetTransientPackage();
205 Объявляет — const FName NewName = MakeUniqueObjectName(TransientPackage, ObjectType::StaticClass());
206 Вызывает Object->Rename(*NewName.ToString(), TransientPackage, REN_NonTransactional | REN_DoNotDirty | REN_SkipGeneratedClasses | REN_DontCreateRedirectors)
209 Объявляет — FWriteScopeLock WriteLock(PoolLock);
210 Вызывает PooledObjects.Emplace(Cast<ObjectType>(Object))
213 Записывает в PoolSize значение PooledObjects.Num()
```

<a id="sym-119481"></a>

## TChaosVDObjectPool::DestroyUObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDObjectPool.h, строка 217 · function

```
void TChaosVDObjectPool::DestroyUObject(UObject * Object)
```

AST · строки 217–231

```
219 Если (UActorComponent* AsActorComponent = Cast<UActorComponent>(Object))
221   Вызывает AsActorComponent->DestroyComponent()
223 Иначе
223   Если (AActor* AsActor = Cast<AActor>(Object))
225     Вызывает AsActor->Destroy()
227   Иначе
229     Вызывает Object->ConditionalBeginDestroy()
```

<a id="sym-119482"></a>

## FChaosVDOutputLogTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDOutputLogTab.cpp, строка 15 · function

```
TSharedRef<SDockTab> FChaosVDOutputLogTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 15–46

```
17 Объявляет — FOutputLogCreationParams Params;
18 Записывает в Params.bCreateDockInLayoutButton значение true
19 Записывает в Params.SettingsMenuCreationFlags значение EOutputLogSettingsMenuFlags::SkipClearOnPie | EOutputLogSettingsMenuFlags::SkipOpenSourceButton | EOutputLogSettingsMenuFlags::SkipEnableWordWrapping
23 Записывает в Params.AllowAsInitialLogCategory значение FAllowLogCategoryCallback::CreateLambda([](const FName LogCategory) { return LogCategory == LogChaosVDEditor.GetCategoryName() || LogCategory == LogChaos.GetCategoryName() || LogCategory == FName("Cmd"); })
27 Вызывает Params.DefaultCategorySelection.Emplace(LogChaosVDEditor.GetCategoryName(), true)
28 Вызывает Params.DefaultCategorySelection.Emplace(LogChaos.GetCategoryName(), true)
29 Вызывает Params.DefaultCategorySelection.Emplace(FName("Cmd"), true)
31 Объявляет — TSharedRef<SDockTab> OutputLogTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("OutputLogTabLabel", "Output Log"));
36 Вызывает OutputLogTab->SetContent ( FOutputLogModule::Get().MakeOutputLogWidget(Params) )
41 Вызывает OutputLogTab->SetTabIcon(FChaosVDStyle::Get().GetBrush("TabIconOutputLog"))
43 Вызывает HandleTabSpawned(OutputLogTab)
45 Возвращает OutputLogTab
```

<a id="sym-119483"></a>

## FChaosVDOutputLogTab::HandleTabSpawnRequest::__anon1925cbf10102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDOutputLogTab.cpp, строка 23 · function

```
FChaosVDOutputLogTab::HandleTabSpawnRequest::__anon1925cbf10102(const FName LogCategory)
```

Лямбда AST · строки 23–25

```
23 Захват лямбды — []
24 Возвращает LogCategory == LogChaosVDEditor.GetCategoryName() || LogCategory == LogChaos.GetCategoryName() || LogCategory == FName("Cmd")
```

<a id="sym-119484"></a>

## FChaosVDOutputLogTab::FChaosVDOutputLogTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDOutputLogTab.h, строка 17 · function

```
FChaosVDOutputLogTab::FChaosVDOutputLogTab(const FName & InTabID,TSharedPtr<FTabManager> InTabManager,TWeakPtr<SChaosVDMainTab> InOwningTabWidget)
```

AST · строки 17–19

```
17 Инициализирует — : FChaosVDTabSpawnerBase(InTabID, InTabManager, InOwningTabWidget)
18 Пустое тело функции.
```

<a id="sym-119485"></a>

## FChaosVDOutputLogTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDOutputLogTab.h, строка 21 · prototype

```
TSharedRef<SDockTab> FChaosVDOutputLogTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0120.md#sym-119482)

<a id="sym-119486"></a>

## FChaosVDTrackInfo::operator ==

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 35 · function

```
bool FChaosVDTrackInfo::operator ==(const FChaosVDTrackInfo & Other) const
```

AST · строки 35–38

```
37 Возвращает Other.TrackID == TrackID && Other.TrackType == TrackType
```

<a id="sym-119487"></a>

## FChaosVDTrackInfo::AreSameTrack

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 40 · function

```
bool FChaosVDTrackInfo::AreSameTrack(const TSharedRef<const FChaosVDTrackInfo> & TrackA,const TSharedRef<const FChaosVDTrackInfo> & TrackB)
```

AST · строки 40–43

```
42 Возвращает TrackA->TrackID == TrackB->TrackID && TrackA->TrackType == TrackB->TrackType
```

<a id="sym-119488"></a>

## FChaosVDPlaybackController::FChaosVDPlaybackController

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 45 · function

```
FChaosVDPlaybackController::FChaosVDPlaybackController(const TWeakPtr<FChaosVDScene> & InSceneToControl)
```

AST · строки 45–48

```
45 Инициализирует — : ActiveTrack(MakeShared<FChaosVDTrackInfo>())
47 Записывает в SceneToControl значение InSceneToControl
```

<a id="sym-119489"></a>

## FChaosVDPlaybackController::~FChaosVDPlaybackController

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 50 · function

```
FChaosVDPlaybackController::~FChaosVDPlaybackController()
```

AST · строки 50–54

```
52 Вызывает UnloadCurrentRecording(EChaosVDUnloadRecordingFlags::Silent)
53 Вызывает DeInitialize()
```

<a id="sym-119490"></a>

## FChaosVDPlaybackController::Initialize

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 56 · function

```
void FChaosVDPlaybackController::Initialize()
```

AST · строки 56–71

```
58 Если (bInitialized)
60   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%s] Playback controller already initialized", __func__)
61   Завершает вызов без значения
64 Если (UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
66   Вызывает HandleGeneralSettingsUpdated(Settings)
67   Вызывает Settings->OnSettingsChanged().AddSP(this, &FChaosVDPlaybackController::HandleGeneralSettingsUpdated)
70 Записывает в bInitialized значение true
```

<a id="sym-119491"></a>

## FChaosVDPlaybackController::DeInitialize

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 73 · function

```
void FChaosVDPlaybackController::DeInitialize()
```

AST · строки 73–87

```
75 Если (!bInitialized)
77   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%s] Playback controller not initialized", __func__)
78   Завершает вызов без значения
81 Если (UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
83   Вызывает Settings->OnSettingsChanged().RemoveAll(this)
86 Записывает в bInitialized значение false
```

<a id="sym-119492"></a>

## FChaosVDPlaybackController::LoadChaosVDRecordingFromTraceSession

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 89 · function

```
bool FChaosVDPlaybackController::LoadChaosVDRecordingFromTraceSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

AST · строки 89–128

```
91 Если (!ensure(InSessionDescriptor.IsValid()))
93   Возвращает false
96 Если (LoadedRecording.IsValid())
98   Вызывает UnloadCurrentRecording()
101 Если (const TSharedPtr<const TraceServices::IAnalysisSession> TraceSession = FChaosVDModule::Get().GetTraceSessionsManager()->GetSession(InSessionDescriptor.SessionName))
103   Если (const FChaosVDTraceProvider* ChaosVDProvider = TraceSession->ReadProvider<FChaosVDTraceProvider>(FChaosVDTraceProvider::ProviderName))
105     Записывает в LoadedRecording значение ChaosVDProvider->GetRecordingForSession()
109 Если (!ensure(LoadedRecording.IsValid()))
111   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("LoadRecordingFailedMessage", "Failed to load the selected CVD recording. Please see the logs for more details... "))
113   Возвращает false
116 Вызывает LoadedRecording->SetIsLive(InSessionDescriptor.bIsLiveSession)
118 Если (TSharedPtr<FChaosVDScene> ScenePtr = SceneToControl.Pin())
120   Вызывает ScenePtr->SetLoadedRecording(LoadedRecording)
123 Вызывает HandleCurrentRecordingUpdated()
125 Записывает в bHasPendingGTUpdateBroadcast значение true
127 Возвращает true
```

<a id="sym-119493"></a>

## FChaosVDPlaybackController::UnloadCurrentRecording

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 130 · function

```
void FChaosVDPlaybackController::UnloadCurrentRecording(EChaosVDUnloadRecordingFlags UnloadOptions)
```

AST · строки 130–174

```
132 Вызывает ensure(IsInGameThread())
134 Записывает в RecordingLastSeenTimeUpdatedAsCycle значение 0
136 Вызывает TrackInfoUpdateGTQueue.Empty()
138 Если (const TSharedPtr<FChaosVDScene> SceneToControlSharedPtr = SceneToControl.Pin())
140   Если (SceneToControlSharedPtr->IsInitialized())
142     Вызывает SceneToControlSharedPtr->CleanUpScene(EChaosVDSceneCleanUpOptions::ReInitializeGeometryBuilder | EChaosVDSceneCleanUpOptions::CollectGarbage)
146 Если (LoadedRecording.IsValid())
148   Вызывает LoadedRecording.Reset()
153 Вызывает TrackInfoPerType.Reset()
154 Вызывает HandleCurrentRecordingUpdated()
158 Объявляет — const TWeakPtr<FChaosVDPlaybackController> ThisWeakPtr = DoesSharedInstanceExist() ? AsWeak() : nullptr;
159 Если (TSharedPtr<const FChaosVDTrackInfo> GameTrackInfo = GetTrackInfo(EChaosVDTrackType::Game, GameTrackID))
161   Объявляет — TSharedRef<const FChaosVDTrackInfo> GTTrackInfoAsSharedRef = GameTrackInfo.ToSharedRef();
162   Вызывает TrySetActiveTrack(GTTrackInfoAsSharedRef)
163   Вызывает EnqueueTrackInfoUpdate(GTTrackInfoAsSharedRef, PlaybackSelfInstigatorID)
164   Вызывает ProcessQueuedTrackInfoUpdates(ThisWeakPtr)
167 Если (EnumHasAnyFlags(UnloadOptions, EChaosVDUnloadRecordingFlags::BroadcastChanges))
169   Вызывает BroadcastGTDataUpdate(ThisWeakPtr)
170   Записывает в bHasPendingGTUpdateBroadcast значение false
173 Записывает в bPlayedFirstFrame значение false
```

<a id="sym-119494"></a>

## FChaosVDPlaybackController::PlayFromClosestKeyFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 176 · function

```
void FChaosVDPlaybackController::PlayFromClosestKeyFrame_AssumesLocked(const int32 InTrackID,const int32 FrameNumber,FChaosVDScene & InSceneToControl)
```

AST · строки 176–217

```
178 Если (!LoadedRecording.IsValid())
180   Завершает вызов без значения
183 Объявляет — const int32 KeyFrameNumber = LoadedRecording->FindFirstSolverKeyFrameNumberFromFrame_AssumesLocked(InTrackID, FrameNumber);
184 Если (KeyFrameNumber < 0)
188   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Failed to find a keyframe close to frame [%d] of track [%d]", ANSI_TO_TCHAR(__FUNCTION__), FrameNumber, InTrackID)
189   Завершает вызов без значения
193 Объявляет — constexpr int32 SolverStage = 0;
196 Если (KeyFrameNumber == FrameNumber)
198   Объявляет — constexpr bool bRequestingKeyFrameOnly = true;
199   Если (const FChaosVDSolverFrameData* SolverFrameData = LoadedRecording->GetSolverFrameData_AssumesLocked(InTrackID, FrameNumber, bRequestingKeyFrameOnly))
201     Вызывает PlaySolverStageData(InTrackID, InSceneToControl.AsShared(), *SolverFrameData, SolverStage)
203   Иначе
205     Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Failed to find a keyframe data for frame [%d] of track [%d]. The visualization might be out of sync until a new keyframe is played.", ANSI_TO_TCHAR(__FUNCTION__), FrameNumber, InTrackID)
208   Завершает вызов без значения
213 Объявляет — FChaosVDSolverFrameData CollapsedFrameData;
214 Вызывает LoadedRecording->CollapseSolverFramesRange_AssumesLocked(InTrackID, KeyFrameNumber, FrameNumber, CollapsedFrameData)
216 Вызывает PlaySolverStageData(InTrackID, InSceneToControl.AsShared(), CollapsedFrameData, SolverStage)
```

<a id="sym-119495"></a>

## FChaosVDPlaybackController::EnqueueTrackInfoUpdate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 219 · function

```
void FChaosVDPlaybackController::EnqueueTrackInfoUpdate(const TSharedRef<const FChaosVDTrackInfo> & InTrackInfo,FGuid InstigatorID)
```

AST · строки 219–227

```
222 Объявляет — FChaosVDQueuedTrackInfoUpdate InfoUpdate;
223 Записывает в InfoUpdate.TrackInfo значение InTrackInfo
224 Записывает в InfoUpdate.InstigatorID значение InstigatorID
226 Вызывает TrackInfoUpdateGTQueue.Enqueue(InfoUpdate)
```

<a id="sym-119496"></a>

## FChaosVDPlaybackController::PlaySolverStageData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 229 · function

```
void FChaosVDPlaybackController::PlaySolverStageData(int32 TrackID,const TSharedRef<FChaosVDScene> & InSceneToControlSharedPtr,const FChaosVDSolverFrameData & InSolverFrameData,int32 StageIndex)
```

AST · строки 229–240

```
231 Если (InSolverFrameData.SolverSteps.IsValidIndex(StageIndex))
233   Вызывает InSceneToControlSharedPtr->UpdateFromRecordedSolverStageData(TrackID, InSolverFrameData.SolverSteps[StageIndex], InSolverFrameData)
235 Иначе
238   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%ls] Tried to scrub to an invalid step | Step Number [%d] ...", ANSI_TO_TCHAR(__FUNCTION__), StageIndex)
```

<a id="sym-119497"></a>

## FChaosVDPlaybackController::CreateTrackInfo

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 242 · function

```
TSharedRef<FChaosVDTrackInfo> FChaosVDPlaybackController::CreateTrackInfo(int32 SlotIndex)
```

AST · строки 242–249

```
244 Объявляет — TSharedRef<FChaosVDTrackInfo> NewTrack = MakeShared<FChaosVDTrackInfo>();
246 Записывает в NewTrack->TrackSlot значение SlotIndex == INDEX_NONE ? ++LastAssignedTrackSlot : SlotIndex
248 Возвращает NewTrack
```

<a id="sym-119498"></a>

## FChaosVDPlaybackController::HandleGeneralSettingsUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 251 · function

```
void FChaosVDPlaybackController::HandleGeneralSettingsUpdated(UObject * SettingsObject)
```

AST · строки 251–257

```
253 Если (UChaosVDGeneralSettings* GeneralSettings = Cast<UChaosVDGeneralSettings>(SettingsObject))
255   Записывает в bStartLiveSessionPlaybackAutomatically значение GeneralSettings->bAutoStartLiveSessionsPlayback
```

<a id="sym-119499"></a>

## FChaosVDPlaybackController::GoToRecordedSolverStage_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 259 · function

```
void FChaosVDPlaybackController::GoToRecordedSolverStage_AssumesLocked(const int32 InTrackID,const int32 FrameNumber,const int32 StageNumber,FGuid InstigatorID)
```

AST · строки 259–347

```
261 Если (const TSharedPtr<FChaosVDScene> SceneToControlSharedPtr = SceneToControl.Pin())
263   Если (ensure(LoadedRecording.IsValid()))
265     Объявляет — TSharedPtr<FChaosVDTrackInfo> CurrentTrackInfo = GetMutableTrackInfo(EChaosVDTrackType::Solver, InTrackID);
267     Если (!ensure(CurrentTrackInfo.IsValid()))
269       Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Track info for track ID [%d]. We can't continue...", ANSI_TO_TCHAR(__FUNCTION__), InTrackID)
270       Завершает вызов без значения
273     Если (FChaosVDSolverFrameData* SolverFrameData = LoadedRecording->GetSolverFrameData_AssumesLocked(InTrackID, FrameNumber))
275       Объявляет — int32 TargetStageIndex = StageNumber;
277       Если (!SolverFrameData->SolverSteps.IsValidIndex(TargetStageIndex))
279         Если (SolverFrameData->SolverSteps.IsEmpty() || TargetStageIndex != INDEX_NONE)
281           Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%ls] Invalid solver stage index [%d] at frame [%d] for Solver ID [%d]. We can't continue...", ANSI_TO_TCHAR(__FUNCTION__), TargetStageIndex, FrameNumber, InTrackID)
282           Завершает вызов без значения
286         Записывает в TargetStageIndex значение SolverFrameData->SolverSteps.Num() -1
289       Объявляет — const int32 FrameDiff = FrameNumber - CurrentTrackInfo->CurrentFrame;
290       Объявляет — constexpr int32 FrameDriftTolerance = 1;
297       Объявляет — const bool bNeedsToPlayFromKeyframe = !bPlayedFirstFrame || FrameDiff < 0 || FMath::Abs(FrameDiff) > FrameDriftTolerance;
299       Если (bNeedsToPlayFromKeyframe || CurrentTrackInfo->CurrentFrame == 0)
302         Вызывает PlayFromClosestKeyFrame_AssumesLocked(InTrackID, FrameNumber, *SceneToControlSharedPtr.Get())
306       Объявляет — const int32 StageNumberDiff = TargetStageIndex - CurrentTrackInfo->CurrentStage;
307       Объявляет — const bool bIsPlayingNewSolverFrame = CurrentTrackInfo->CurrentFrame != FrameNumber;
309       Объявляет — const bool bNeedsPlayPreviousSteps = bIsPlayingNewSolverFrame || StageNumberDiff < 0 || FMath::Abs(StageNumberDiff) > FrameDriftTolerance;
311       Если (Chaos::VisualDebugger::Cvars::bPlayAllPreviousFrameSteps && bNeedsPlayPreviousSteps)
313         Цикл — for (int32 StageIndex = 0; StageIndex <= TargetStageIndex; StageIndex++)
315           Вызывает PlaySolverStageData(InTrackID, SceneToControlSharedPtr.ToSharedRef(), *SolverFrameData, StageIndex)
318       Иначе
320         Вызывает PlaySolverStageData(InTrackID, SceneToControlSharedPtr.ToSharedRef(), *SolverFrameData, TargetStageIndex)
323       Если (CurrentTrackInfo->CurrentFrame != FrameNumber)
325         Записывает в CurrentTrackInfo->CurrentFrame значение FrameNumber
328         Записывает в CurrentTrackInfo->bHasNetworkSyncData значение SolverFrameData->HasNetworkSyncData(CurrentTrackInfo->bIsServer ? EChaosVDNetworkSyncDataRequirements::InternalFrameNumber : EChaosVDNetworkSyncDataRequirements::All)
330         Вызывает SceneToControlSharedPtr->HandleEnterNewSolverFrame(FrameNumber, *SolverFrameData)
333       Записывает в CurrentTrackInfo->CurrentStage значение TargetStageIndex
334       Записывает в CurrentTrackInfo->bIsReSimulated значение SolverFrameData->bIsResimulated
336       Вызывает CurrentTrackInfo->CurrentStageNames.Reset()
337       Вызывает Algo::Transform(SolverFrameData->SolverSteps, CurrentTrackInfo->CurrentStageNames, &FChaosVDFrameStageData::StepName)
339       Вызывает EnqueueTrackInfoUpdate(CurrentTrackInfo.ToSharedRef(), InstigatorID)
343 Иначе
345   Вызывает ensureMsgf(false, TEXT("GoToRecordedStep Called without a valid scene to control"))
```

<a id="sym-119500"></a>

## FChaosVDPlaybackController::GoToRecordedGameFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 349 · function

```
void FChaosVDPlaybackController::GoToRecordedGameFrame_AssumesLocked(const int32 FrameNumber,FGuid InstigatorID)
```

AST · строки 349–386

```
351 Если (const TSharedPtr<FChaosVDScene> SceneToControlSharedPtr = SceneToControl.Pin())
353   Если (ensure(LoadedRecording.IsValid()))
355     Объявляет — const TSharedPtr<FChaosVDTrackInfo> TrackInfoSharedPtr = GetMutableTrackInfo(EChaosVDTrackType::Game, GameTrackID);
356     Если (!ensure(TrackInfoSharedPtr))
358       Завершает вызов без значения
361     Если (const FChaosVDGameFrameData* FoundGameFrameData = LoadedRecording->GetGameFrameData_AssumesLocked(FrameNumber))
363       Объявляет — TArray<int32, TInlineAllocator<FChaosVDRecording::CommonTrackCount>> AvailableSolversID;
364       Объявляет — TArray<int32, TInlineAllocator<FChaosVDRecording::CommonTrackCount>> RemovedSolversID;
366       Вызывает AvailableSolversID.Reset()
367       Вызывает RemovedSolversID.Reset()
368       Вызывает LoadedRecording->GetAvailableSolverIDsAtGameFrameNumber_AssumesLocked(FrameNumber, AvailableSolversID)
370       Вызывает SceneToControlSharedPtr->HandleEnterNewGameFrame(FrameNumber, AvailableSolversID, *FoundGameFrameData, RemovedSolversID)
373       Перебор — for (const int32 SolverID : RemovedSolversID)
375         Если (TSharedPtr<FChaosVDTrackInfo> RemovedSolverTrackPtr = GetMutableTrackInfo(EChaosVDTrackType::Solver, SolverID))
377           Записывает в RemovedSolverTrackPtr->CurrentFrame значение 0
381       Записывает в TrackInfoSharedPtr->CurrentFrame значение FrameNumber
382       Вызывает EnqueueTrackInfoUpdate(TrackInfoSharedPtr.ToSharedRef(), InstigatorID)
```

<a id="sym-119501"></a>

## FChaosVDPlaybackController::GoToTrackFrame

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 388 · function

```
void FChaosVDPlaybackController::GoToTrackFrame(FGuid InstigatorID,EChaosVDTrackType TrackType,int32 InTrackID,int32 FrameNumber,int32 StageNumber)
```

AST · строки 388–397

```
390 Если (!LoadedRecording.IsValid())
392   Завершает вызов без значения
395 Объявляет — FReadScopeLock ReadLock(LoadedRecording->GetRecordingDataLock());
396 Вызывает GoToTrackFrame_AssumesLocked(InstigatorID, TrackType, InTrackID, FrameNumber, StageNumber)
```

<a id="sym-119502"></a>

## FChaosVDPlaybackController::GoToTrackFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 399 · function

```
void FChaosVDPlaybackController::GoToTrackFrame_AssumesLocked(FGuid InstigatorID,EChaosVDTrackType TrackType,int32 InTrackID,int32 FrameNumber,int32 StageNumber)
```

AST · строки 399–413

```
401 Выбор ветви — switch (TrackType)
403   Ветка EChaosVDTrackType::Game
404     Вызывает GoToRecordedGameFrame_AssumesLocked(FrameNumber, InstigatorID)
405     Выходит из ближайшего цикла или switch — break;
406   Ветка EChaosVDTrackType::Solver
407     Вызывает GoToRecordedSolverStage_AssumesLocked(InTrackID, FrameNumber, StageNumber, InstigatorID)
408     Выходит из ближайшего цикла или switch — break;
409   Ветка default
410     Вызывает ensure(false)
411     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-119503"></a>

## FChaosVDPlaybackController::GoToTrackFrameAndSync

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 415 · function

```
void FChaosVDPlaybackController::GoToTrackFrameAndSync(FGuid InstigatorID,EChaosVDTrackType TrackType,int32 InTrackID,int32 FrameNumber,int32 StageNumber)
```

AST · строки 415–424

```
417 Если (!ensure(LoadedRecording.IsValid()))
419   Завершает вызов без значения
422 Объявляет — FReadScopeLock ReadLock(LoadedRecording->GetRecordingDataLock());
423 Вызывает GoToTrackFrame_AssumesLockedAndSync(InstigatorID, TrackType, InTrackID, FrameNumber, StageNumber)
```

<a id="sym-119504"></a>

## FChaosVDPlaybackController::GoToTrackFrame_AssumesLockedAndSync

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 426 · function

```
void FChaosVDPlaybackController::GoToTrackFrame_AssumesLockedAndSync(FGuid InstigatorID,EChaosVDTrackType TrackType,int32 InTrackID,int32 FrameNumber,int32 StageNumber)
```

AST · строки 426–437

```
428 Вызывает GoToTrackFrame_AssumesLocked(InstigatorID, TrackType, InTrackID, FrameNumber, StageNumber)
430 Если (CurrentSyncMode != EChaosVDSyncTimelinesMode::Manual)
432   Если (TSharedPtr<const FChaosVDTrackInfo> TrackToSyncWith = GetTrackInfo(TrackType, InTrackID))
434     Вызывает SyncTracks_AssumesLocked(TrackToSyncWith.ToSharedRef(), InstigatorID, CurrentSyncMode)
```

<a id="sym-119505"></a>

## FChaosVDPlaybackController::GetTrackStagesNumberAtFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 439 · function

```
int32 FChaosVDPlaybackController::GetTrackStagesNumberAtFrame_AssumesLocked(EChaosVDTrackType TrackType,const int32 InTrackID,const int32 FrameNumber) const
```

AST · строки 439–465

```
441 Если (!LoadedRecording.IsValid())
443   Возвращает INDEX_NONE
446 Выбор ветви — switch (TrackType)
448   Ветка EChaosVDTrackType::Game
450     Возвращает 0
451   Ветка EChaosVDTrackType::Solver
453     Если (const FChaosVDSolverFrameData* FrameData = LoadedRecording->GetSolverFrameData_AssumesLocked(InTrackID, FrameNumber))
455       Возвращает FrameData->SolverSteps.Num() > 0 ? FrameData->SolverSteps.Num() : INDEX_NONE
457     Иначе
459       Возвращает INDEX_NONE
462   Ветка default
463     Возвращает INDEX_NONE
```

<a id="sym-119506"></a>

## FChaosVDPlaybackController::GetTrackStagesDataAtFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 467 · function

```
const FChaosVDFrameStagesContainer * FChaosVDPlaybackController::GetTrackStagesDataAtFrame_AssumesLocked(EChaosVDTrackType TrackType,int32 InTrackID,int32 FrameNumber) const
```

AST · строки 467–493

```
469 Если (!LoadedRecording.IsValid())
471   Возвращает nullptr
474 Выбор ветви — switch (TrackType)
476   Ветка EChaosVDTrackType::Game
478     Возвращает nullptr
479   Ветка EChaosVDTrackType::Solver
481     Если (const FChaosVDSolverFrameData* FrameData = LoadedRecording->GetSolverFrameData_AssumesLocked(InTrackID, FrameNumber))
483       Возвращает &FrameData->SolverSteps
485     Иначе
487       Возвращает nullptr
490   Ветка default
491     Возвращает nullptr
```

<a id="sym-119507"></a>

## FChaosVDPlaybackController::GetTrackFramesNumber_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 495 · function

```
int32 FChaosVDPlaybackController::GetTrackFramesNumber_AssumesLocked(EChaosVDTrackType TrackType,const int32 InTrackID) const
```

AST · строки 495–519

```
497 Если (!LoadedRecording.IsValid())
499   Возвращает INDEX_NONE
502 Выбор ветви — switch (TrackType)
504   Ветка EChaosVDTrackType::Game
507     Объявляет — int32 GameFrames = LoadedRecording->GetAvailableGameFramesNumber_AssumesLocked();
508     Возвращает GameFrames > 0 ? GameFrames : INDEX_NONE
511   Ветка EChaosVDTrackType::Solver
513     Объявляет — int32 SolverFrames = LoadedRecording->GetAvailableSolverFramesNumber_AssumesLocked(InTrackID);
514     Возвращает SolverFrames > 0 ? SolverFrames : INDEX_NONE
516   Ветка default
517     Возвращает INDEX_NONE
```

<a id="sym-119508"></a>

## FChaosVDPlaybackController::GetTrackFramesNumber

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 521 · function

```
int32 FChaosVDPlaybackController::GetTrackFramesNumber(EChaosVDTrackType TrackType,int32 InTrackID) const
```

AST · строки 521–530

```
523 Если (!LoadedRecording.IsValid())
525   Возвращает INDEX_NONE
528 Объявляет — FReadScopeLock ReadLock(LoadedRecording->GetRecordingDataLock());
529 Возвращает GetTrackFramesNumber_AssumesLocked(TrackType, InTrackID)
```

<a id="sym-119509"></a>

## FChaosVDPlaybackController::ConvertCurrentFrameToOtherTrackFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 532 · function

```
int32 FChaosVDPlaybackController::ConvertCurrentFrameToOtherTrackFrame_AssumesLocked(const TSharedRef<const FChaosVDTrackInfo> & InFromTrack,const TSharedRef<const FChaosVDTrackInfo> & InToTrack,EChaosVDSyncTimelinesMode TrackSyncMode)
```

AST · строки 532–646

```
534 Если (!ensure(LoadedRecording.IsValid()))
536   Возвращает INDEX_NONE
544 Если (FChaosVDTrackInfo::AreSameTrack(InFromTrack, InToTrack))
546   Возвращает InFromTrack->CurrentFrame
549 Выбор ветви — switch (InFromTrack->TrackType)
551   Ветка EChaosVDTrackType::Game
553     Вызывает ensureMsgf(TrackSyncMode != EChaosVDSyncTimelinesMode::NetworkTick, TEXT("Game tracks cannot be converted to solver tracks using network sync mode. Falling back to timestamp mode."))
555     Возвращает LoadedRecording->GetLowestSolverFrameNumberGameFrame_AssumesLocked(InFromTrack->TrackID, InFromTrack->CurrentFrame)
557   Ветка EChaosVDTrackType::Solver
559     Если (InToTrack->TrackType == EChaosVDTrackType::Solver)
561       Выбор ветви — switch (TrackSyncMode)
563         Ветка EChaosVDSyncTimelinesMode::RecordedTimestamp
565           Объявляет — const FChaosVDSolverFrameData* FromSolverFrameData = LoadedRecording->GetSolverFrameData_AssumesLocked(InFromTrack->TrackID, InFromTrack->CurrentFrame);
566           Возвращает ensure(FromSolverFrameData) ? LoadedRecording->GetLowestSolverFrameNumberAtCycle_AssumesLocked(InToTrack->TrackID, FromSolverFrameData->FrameCycle) : INDEX_NONE
568         Ветка EChaosVDSyncTimelinesMode::NetworkTick
570           Объявляет — int32 ToFrame = INDEX_NONE;
571           Объявляет — const FChaosVDSolverFrameData* FromSolverFrameData = LoadedRecording->GetSolverFrameData_AssumesLocked(InFromTrack->TrackID, InFromTrack->CurrentFrame);
572           Объявляет — const FChaosVDSolverFrameData* ToSolverFrameData = LoadedRecording->GetSolverFrameData_AssumesLocked(InToTrack->TrackID, InToTrack->CurrentFrame);
573           Если (FromSolverFrameData && ToSolverFrameData)
575             Объявляет — const bool bTargetTrackIsActualSolverTrack = !EnumHasAnyFlags(ToSolverFrameData->GetAttributes(), EChaosVDSolverFrameAttributes::HasGTDataToReRoute);
576             Если (bTargetTrackIsActualSolverTrack)
578               Если (InFromTrack->bIsServer)
580                 Если (ToSolverFrameData->NetworkTickOffset != INDEX_NONE)
582                   Записывает в ToFrame значение FromSolverFrameData->InternalFrameNumber - ToSolverFrameData->NetworkTickOffset
585                 Иначе
587                   Записывает в ToFrame значение INDEX_NONE
590               Иначе
594                 Объявляет — const int32 ToTrackNetworkTick = InToTrack->bIsServer && ToSolverFrameData->NetworkTickOffset == INDEX_NONE ? 0 : ToSolverFrameData->NetworkTickOffset;
595                 Объявляет — const int32 FromTrackNetworkTick = InFromTrack->bIsServer && FromSolverFrameData->NetworkTickOffset == INDEX_NONE ? 0 : FromSolverFrameData->NetworkTickOffset;
599                 Если (ToTrackNetworkTick != INDEX_NONE || FromTrackNetworkTick != INDEX_NONE)
601                   Объявляет — const int32 FrameOffset = ToTrackNetworkTick - FromTrackNetworkTick;
602                   Записывает в ToFrame значение FromSolverFrameData->InternalFrameNumber - FrameOffset
604                 Иначе
606                   Записывает в ToFrame значение INDEX_NONE
610             Иначе
615               Возвращает LoadedRecording->GetLowestSolverFrameNumberAtCycle_AssumesLocked(InToTrack->TrackID, FromSolverFrameData->FrameCycle)
619           Если (ToFrame != INDEX_NONE)
621             Возвращает LoadedRecording->GetLowestSolverFrameNumberAtNetworkFrameNumber_AssumesLocked(InToTrack->TrackID, ToFrame)
626           Если (FromSolverFrameData)
628             Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%s] Failed to map frame number from recorded network tick offsets. Falling back to timestamp mode | From Track [%ls] To Track [%ls]", __func__, *InFromTrack->TrackName.ToString(), *InToTrack->TrackName.ToString())
629             Возвращает LoadedRecording->GetLowestSolverFrameNumberAtCycle_AssumesLocked(InToTrack->TrackID, FromSolverFrameData->FrameCycle)
632         Ветка default
633           Выходит из ближайшего цикла или switch — break;
640     Возвращает LoadedRecording->GetLowestGameFrameAtSolverFrameNumber_AssumesLocked(InFromTrack->TrackID, InFromTrack->CurrentFrame)
642   Ветка default
643     Вызывает ensure(false)
644     Возвращает INDEX_NONE
```

<a id="sym-119510"></a>

## FChaosVDPlaybackController::GetTrackCurrentFrame

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 648 · function

```
int32 FChaosVDPlaybackController::GetTrackCurrentFrame(EChaosVDTrackType TrackType,const int32 InTrackID) const
```

AST · строки 648–660

```
650 Если (const TrackInfoByIDMap* TrackInfoByID = TrackInfoPerType.Find(TrackType))
652   Объявляет — const TSharedPtr<FChaosVDTrackInfo>* TrackInfoPtrPtr = TrackInfoByID->Find(InTrackID);
653   Если (const TSharedPtr<FChaosVDTrackInfo> TrackInfoSharedPtr = TrackInfoPtrPtr ? *TrackInfoPtrPtr : nullptr)
655     Возвращает TrackInfoSharedPtr->CurrentFrame
659 Возвращает INDEX_NONE
```

<a id="sym-119511"></a>

## FChaosVDPlaybackController::GetTrackCurrentStage

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 662 · function

```
int32 FChaosVDPlaybackController::GetTrackCurrentStage(EChaosVDTrackType TrackType,const int32 InTrackID) const
```

AST · строки 662–674

```
664 Если (const TrackInfoByIDMap* TrackInfoByID = TrackInfoPerType.Find(TrackType))
666   Объявляет — const TSharedPtr<FChaosVDTrackInfo>* TrackInfoPtrPtr = TrackInfoByID->Find(InTrackID);
667   Если (const TSharedPtr<FChaosVDTrackInfo> TrackInfoSharedPtr = TrackInfoPtrPtr ? *TrackInfoPtrPtr : nullptr)
669     Возвращает TrackInfoSharedPtr->CurrentStage
673 Возвращает INDEX_NONE
```

<a id="sym-119512"></a>

## FChaosVDPlaybackController::GetTrackLastStageAtFrame

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 676 · function

```
int32 FChaosVDPlaybackController::GetTrackLastStageAtFrame(EChaosVDTrackType TrackType,int32 InTrackID,int32 InFrameNumber) const
```

AST · строки 676–685

```
678 Если (!LoadedRecording.IsValid())
680   Возвращает INDEX_NONE
683 Объявляет — FReadScopeLock ReadLock(LoadedRecording->GetRecordingDataLock());
684 Возвращает GetTrackLastStageAtFrame_AssumesLocked(TrackType, InTrackID, InFrameNumber)
```

<a id="sym-119513"></a>

## FChaosVDPlaybackController::GetTrackLastStageAtFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 687 · function

```
int32 FChaosVDPlaybackController::GetTrackLastStageAtFrame_AssumesLocked(EChaosVDTrackType TrackType,int32 InTrackID,int32 InFrameNumber) const
```

AST · строки 687–700

```
689 Выбор ветви — switch (TrackType)
691   Ветка EChaosVDTrackType::Solver
693     Объявляет — const int32 AvailableSteps = GetTrackStagesNumberAtFrame_AssumesLocked(EChaosVDTrackType::Solver, InTrackID, InFrameNumber);
694     Возвращает AvailableSteps == INDEX_NONE ? INDEX_NONE: AvailableSteps -1
696   Ветка EChaosVDTrackType::Game
697   Ветка default
698     Возвращает INDEX_NONE
```

<a id="sym-119514"></a>

## FChaosVDPlaybackController::GetTrackInfo

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 702 · function

```
TSharedPtr<const FChaosVDTrackInfo> FChaosVDPlaybackController::GetTrackInfo(EChaosVDTrackType TrackType,int32 TrackID)
```

Возвращает результат GetMutableTrackInfo с аргументами TrackType, TrackID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает GetMutableTrackInfo(TrackType, TrackID)
```

<a id="sym-119515"></a>

## FChaosVDPlaybackController::GetMutableTrackInfo

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 707 · function

```
TSharedPtr<FChaosVDTrackInfo> FChaosVDPlaybackController::GetMutableTrackInfo(EChaosVDTrackType TrackType,int32 TrackID)
```

AST · строки 707–719

```
709 Если (const TrackInfoByIDMap* TrackInfoByID = TrackInfoPerType.Find(TrackType))
711   Объявляет — const TSharedPtr<FChaosVDTrackInfo>* TrackInfoPtrPtr = TrackInfoByID->Find(TrackID);
712   Если (const TSharedPtr<FChaosVDTrackInfo> TrackInfoSharedPtr = TrackInfoPtrPtr ? *TrackInfoPtrPtr : nullptr)
714     Возвращает TrackInfoSharedPtr
718 Возвращает nullptr
```

<a id="sym-119516"></a>

## FChaosVDPlaybackController::LockTrackInCurrentStage

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 721 · function

```
void FChaosVDPlaybackController::LockTrackInCurrentStage(EChaosVDTrackType TrackType,int32 TrackID)
```

AST · строки 721–727

```
723 Если (TSharedPtr<FChaosVDTrackInfo> TrackInfo = GetMutableTrackInfo(TrackType, TrackID))
725   Записывает в TrackInfo->LockedOnStage значение TrackInfo->CurrentStage
```

<a id="sym-119517"></a>

## FChaosVDPlaybackController::UnlockTrackStage

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 729 · function

```
void FChaosVDPlaybackController::UnlockTrackStage(EChaosVDTrackType TrackType,int32 TrackID)
```

AST · строки 729–735

```
731 Если (TSharedPtr<FChaosVDTrackInfo> TrackInfo = GetMutableTrackInfo(TrackType, TrackID))
733   Записывает в TrackInfo->LockedOnStage значение INDEX_NONE
```

<a id="sym-119518"></a>

## FChaosVDPlaybackController::GetAvailableTracks

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 737 · function

```
void FChaosVDPlaybackController::GetAvailableTracks(EChaosVDTrackType TrackType,TArray<TSharedPtr<const FChaosVDTrackInfo>> & OutTrackInfo)
```

AST · строки 737–747

```
739 Вызывает OutTrackInfo.Reset()
741 Объявляет — TMap<int32, TSharedPtr<FChaosVDTrackInfo>>& AvailableTracksByType = TrackInfoPerType.FindOrAdd(TrackType);
743 Перебор — for (const TPair<int32, TSharedPtr<FChaosVDTrackInfo>>& Track : AvailableTracksByType)
745   Вызывает OutTrackInfo.Emplace(Track.Value)
```

<a id="sym-119519"></a>

## FChaosVDPlaybackController::GetMutableAvailableTracks

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 749 · function

```
void FChaosVDPlaybackController::GetMutableAvailableTracks(EChaosVDTrackType TrackType,TArray<TSharedPtr<FChaosVDTrackInfo>> & OutTrackInfo)
```

AST · строки 749–753

```
751 Вызывает OutTrackInfo.Reset()
752 Вызывает TrackInfoPerType.FindOrAdd(TrackType).GenerateValueArray(OutTrackInfo)
```

<a id="sym-119520"></a>

## FChaosVDPlaybackController::GetAvailableTrackInfosAtTrackFrame

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 755 · function

```
void FChaosVDPlaybackController::GetAvailableTrackInfosAtTrackFrame(EChaosVDTrackType TrackTypeToFind,const TSharedRef<const FChaosVDTrackInfo> & InFromTrack,TArray<TSharedPtr<const FChaosVDTrackInfo>> & OutTrackInfo)
```

AST · строки 755–764

```
757 Если (!LoadedRecording.IsValid())
759   Завершает вызов без значения
762 Объявляет — FReadScopeLock ReadLock(LoadedRecording->GetRecordingDataLock());
763 Вызывает GetAvailableTrackInfosAtTrackFrame_AssumesLocked(TrackTypeToFind, InFromTrack, OutTrackInfo)
```

<a id="sym-119521"></a>

## FChaosVDPlaybackController::GetAvailableTrackInfosAtTrackFrame_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 766 · function

```
void FChaosVDPlaybackController::GetAvailableTrackInfosAtTrackFrame_AssumesLocked(EChaosVDTrackType TrackTypeToFind,const TSharedRef<const FChaosVDTrackInfo> & InFromTrack,TArray<TSharedPtr<const FChaosVDTrackInfo>> & OutTrackInfo)
```

AST · строки 766–821

```
768 Вызывает OutTrackInfo.Reset()
770 Если (!LoadedRecording.IsValid())
772   Завершает вызов без значения
775 Объявляет — int32 CorrectedFrameNumber = INDEX_NONE;
776 Выбор ветви — switch (InFromTrack->TrackType)
778   Ветка EChaosVDTrackType::Game
780     Записывает в CorrectedFrameNumber значение InFromTrack->CurrentFrame
782     Выходит из ближайшего цикла или switch — break;
783   Ветка EChaosVDTrackType::Solver
785     Записывает в CorrectedFrameNumber значение LoadedRecording->GetLowestGameFrameAtSolverFrameNumber_AssumesLocked(InFromTrack->TrackID, InFromTrack->CurrentFrame)
786     Выходит из ближайшего цикла или switch — break;
788   Ветка default
789     Вызывает ensure(false)
790     Выходит из ближайшего цикла или switch — break;
793 Выбор ветви — switch (TrackTypeToFind)
795   Ветка EChaosVDTrackType::Game
797     Вызывает OutTrackInfo.Add(GetTrackInfo(EChaosVDTrackType::Game, GameTrackID))
798     Выходит из ближайшего цикла или switch — break;
800   Ветка EChaosVDTrackType::Solver
802     Объявляет — TArray<int32, TInlineAllocator<FChaosVDRecording::CommonTrackCount>> AvailableSolversID;
803     Вызывает LoadedRecording->GetAvailableSolverIDsAtGameFrameNumber_AssumesLocked(CorrectedFrameNumber, AvailableSolversID)
805     Объявляет — TrackInfoByIDMap& TrackInfoMap = TrackInfoPerType.FindOrAdd(TrackTypeToFind);
806     Перебор — for (const int32 SolverID : AvailableSolversID)
810       Если (const TSharedPtr<FChaosVDTrackInfo>* SolverTrackInfo = TrackInfoMap.Find(SolverID))
812         Вызывает OutTrackInfo.Add(*SolverTrackInfo)
815     Выходит из ближайшего цикла или switch — break;
817   Ветка default
818     Вызывает ensure(false)
819     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-119522"></a>

## FChaosVDPlaybackController::BroadcastGTDataUpdate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 823 · function

```
void FChaosVDPlaybackController::BroadcastGTDataUpdate(const TWeakPtr<FChaosVDPlaybackController> & InControllerWeakPtr)
```

AST · строки 823–834

```
825 Вызывает ensure(IsInGameThread())
827 Вызывает FChaosVDExtensionsManager::Get().EnumerateExtensions([InControllerWeakPtr](const TSharedRef<FChaosVDExtension>& Extension) { Extension->HandlePlaybackControllerDataUpdated(InControllerWeakPtr); return true; })
833 Вызывает ControllerUpdatedDelegate.Broadcast(InControllerWeakPtr)
```

<a id="sym-119523"></a>

## FChaosVDPlaybackController::BroadcastGTDataUpdate::__anona8cf14b20102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 828 · function

```
FChaosVDPlaybackController::BroadcastGTDataUpdate::__anona8cf14b20102(const TSharedRef<FChaosVDExtension>& Extension)
```

Лямбда AST · строки 828–831

```
827 Захват лямбды — [InControllerWeakPtr]
829 Вызывает Extension->HandlePlaybackControllerDataUpdated(InControllerWeakPtr)
830 Возвращает true
```

<a id="sym-119524"></a>

## FChaosVDPlaybackController::ProcessQueuedTrackInfoUpdates

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 836 · function

```
void FChaosVDPlaybackController::ProcessQueuedTrackInfoUpdates(const TWeakPtr<FChaosVDPlaybackController> & InControllerWeakPtr)
```

AST · строки 836–851

```
838 Вызывает ensure(IsInGameThread())
840 Объявляет — FChaosVDQueuedTrackInfoUpdate TrackInfoUpdate;
841 Цикл с условием — while (TrackInfoUpdateGTQueue.Dequeue(TrackInfoUpdate))
843   Вызывает OnTrackFrameUpdated().Broadcast(InControllerWeakPtr, TrackInfoUpdate.TrackInfo, TrackInfoUpdate.InstigatorID)
845   Вызывает FChaosVDExtensionsManager::Get().EnumerateExtensions([InControllerWeakPtr, &TrackInfoUpdate](const TSharedRef<FChaosVDExtension>& Extension) { Extension->HandleControllerTrackFrameUpdated(InControllerWeakPtr, TrackInfoUpdate.TrackInfo, TrackInfoUpdate.InstigatorID); return true; })
```

<a id="sym-119525"></a>

## FChaosVDPlaybackController::ProcessQueuedTrackInfoUpdates::__anona8cf14b20202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 846 · function

```
FChaosVDPlaybackController::ProcessQueuedTrackInfoUpdates::__anona8cf14b20202(const TSharedRef<FChaosVDExtension>& Extension)
```

Лямбда AST · строки 846–849

```
845 Захват лямбды — [InControllerWeakPtr, &TrackInfoUpdate]
847 Вызывает Extension->HandleControllerTrackFrameUpdated(InControllerWeakPtr, TrackInfoUpdate.TrackInfo, TrackInfoUpdate.InstigatorID)
848 Возвращает true
```

<a id="sym-119526"></a>

## FChaosVDPlaybackController::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 853 · function

```
bool FChaosVDPlaybackController::Tick(float DeltaTime)
```

AST · строки 853–951

```
855 Вызывает TickPlayback(DeltaTime)
857 Объявляет — const TWeakPtr<FChaosVDPlaybackController> ThisWeakPtr = DoesSharedInstanceExist() ? AsWeak() : nullptr;
858 Если (!ThisWeakPtr.IsValid())
860   Возвращает true
863 Объявляет — const bool bIsRecordingLoaded = LoadedRecording.IsValid();
865 Если (bIsRecordingLoaded)
867   Объявляет — uint64 CurrentLastUpdatedTime = LoadedRecording->GetLastUpdatedTimeAsCycle();
868   Если (CurrentLastUpdatedTime != RecordingLastSeenTimeUpdatedAsCycle)
870     Записывает в RecordingLastSeenTimeUpdatedAsCycle значение CurrentLastUpdatedTime
872     Вызывает HandleCurrentRecordingUpdated()
876 Если (bHasPendingGTUpdateBroadcast)
878   Вызывает BroadcastGTDataUpdate(ThisWeakPtr)
879   Записывает в bHasPendingGTUpdateBroadcast значение false
882 Если (!TrackInfoUpdateGTQueue.IsEmpty())
884   Вызывает ProcessQueuedTrackInfoUpdates(ThisWeakPtr)
887 Если (bIsRecordingLoaded)
890   Если (!bPlayedFirstFrame)
893     Объявляет — const TSharedPtr<const FChaosVDTrackInfo> GameTrackInfo = GetTrackInfo(EChaosVDTrackType::Game, GameTrackID);
894     Объявляет — const bool bHasValidGameThreadTrackData = GameTrackInfo && GameTrackInfo->MaxFrames > 0;
895     Объявляет — const TrackInfoByIDMap* TracksByType = bHasValidGameThreadTrackData ? TrackInfoPerType.Find(EChaosVDTrackType::Solver) : nullptr;
897     Если (const bool bHasSolverTrackData = TracksByType && !TracksByType->IsEmpty())
900       Если (IsPlayingLiveSession() && bStartLiveSessionPlaybackAutomatically)
902         Объявляет — constexpr int32 GameFrameToLoad = 0;
903         Объявляет — constexpr int32 SolverStageToLoad = 0;
905         Вызывает GoToTrackFrameAndSync(PlaybackSelfInstigatorID, EChaosVDTrackType::Game, GameTrackID, GameFrameToLoad, SolverStageToLoad)
907         Вызывает HandleFramePlaybackControlInput(EChaosVDPlaybackButtonsID::Play, GameTrackInfo.ToSharedRef(), PlaybackSelfInstigatorID)
908         Записывает в bPlayedFirstFrame значение true
910       Иначе
910         Если (!LoadedRecording->IsEmpty())
912           Объявляет — constexpr int32 GameFrameToLoad = 0;
914           Объявляет — constexpr int32 SolverStageToLoad = 0;
915           Вызывает GoToTrackFrameAndSync(PlaybackSelfInstigatorID, EChaosVDTrackType::Game, GameTrackID, GameFrameToLoad, SolverStageToLoad)
916           Записывает в bPlayedFirstFrame значение true
919       Если (bPlayedFirstFrame)
921         Объявляет — const TWeakPtr<FChaosVDPlaybackController> InControllerWeakPtr = DoesSharedInstanceExist() ? AsWeak() : nullptr;
923         Вызывает FChaosVDExtensionsManager::Get().EnumerateExtensions([InControllerWeakPtr](const TSharedRef<FChaosVDExtension>& Extension) { Extension->HandleRecordingFirstFrameLoaded(InControllerWeakPtr); return true; })
933   Если (!bPauseRequested && IsPlayingLiveSession() && ActiveTrack->bIsPlaying)
935     Если (const TSharedPtr<const FChaosVDTrackInfo> GameTrackInfo = GetTrackInfo(EChaosVDTrackType::Game, GameTrackID))
937       Объявляет — const int32 CurrentFrameDeltaFromLast = FMath::Abs(GameTrackInfo->MaxFrames - GameTrackInfo->CurrentFrame);
938       Если (CurrentFrameDeltaFromLast > MaxFramesLaggingBehindDuringLiveSession)
942         Объявляет — const int32 GameFrameToLoad = LoadedRecording->GetAvailableGameFramesNumber() - MinFramesLaggingBehindDuringLiveSession;
943         Объявляет — constexpr int32 Step = 0;
944         Вызывает GoToTrackFrameAndSync(PlaybackSelfInstigatorID, EChaosVDTrackType::Game, GameTrackID, GameFrameToLoad, Step)
950 Возвращает true
```

<a id="sym-119527"></a>

## FChaosVDPlaybackController::Tick::__anona8cf14b20302

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 924 · function

```
FChaosVDPlaybackController::Tick::__anona8cf14b20302(const TSharedRef<FChaosVDExtension>& Extension)
```

Лямбда AST · строки 924–927

```
923 Захват лямбды — [InControllerWeakPtr]
925 Вызывает Extension->HandleRecordingFirstFrameLoaded(InControllerWeakPtr)
926 Возвращает true
```

<a id="sym-119528"></a>

## FChaosVDPlaybackController::IsPlayingLiveSession

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 953 · function

```
bool FChaosVDPlaybackController::IsPlayingLiveSession() const
```

AST · строки 953–956

```
955 Возвращает LoadedRecording.IsValid() ? LoadedRecording->IsLive() : false
```

<a id="sym-119529"></a>

## FChaosVDPlaybackController::HandleDisconnectedFromSession

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 958 · function

```
void FChaosVDPlaybackController::HandleDisconnectedFromSession()
```

AST · строки 958–967

```
960 Если (LoadedRecording.IsValid())
962   Вызывает LoadedRecording->SetIsLive(false)
966 Записывает в bHasPendingGTUpdateBroadcast значение true
```

<a id="sym-119530"></a>

## FChaosVDPlaybackController::StopPlayback

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 969 · function

```
void FChaosVDPlaybackController::StopPlayback(const FGuid & InstigatorGUID)
```

AST · строки 969–988

```
971 Если (TSharedPtr<const FChaosVDTrackInfo> GameFramesTrack = GetTrackInfo(EChaosVDTrackType::Game, GameTrackID))
973   Объявляет — constexpr int32 FrameNumber = 0;
974   Объявляет — constexpr int32 StepNumber = 0;
976   Вызывает GoToTrackFrameAndSync(InstigatorGUID, GameFramesTrack->TrackType, GameFramesTrack->TrackID, FrameNumber, StepNumber)
979 Вызывает VisitAvailableTracks([this](const TSharedPtr<FChaosVDTrackInfo>& TrackInfo) { if (TrackInfo) { TrackInfo->bIsPlaying = false; } return true; })
```

<a id="sym-119531"></a>

## FChaosVDPlaybackController::StopPlayback::__anona8cf14b20402

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 980 · function

```
FChaosVDPlaybackController::StopPlayback::__anona8cf14b20402(const TSharedPtr<FChaosVDTrackInfo>& TrackInfo)
```

Лямбда AST · строки 980–987

```
979 Захват лямбды — [this]
981 Если (TrackInfo)
983   Записывает в TrackInfo->bIsPlaying значение false
986 Возвращает true
```

<a id="sym-119532"></a>

## FChaosVDPlaybackController::GetFrameTimeOverride

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 990 · function

```
float FChaosVDPlaybackController::GetFrameTimeOverride() const
```

AST · строки 990–994

```
992 Объявляет — constexpr int32 MinimumFrameRateOverride = 1;
993 Возвращает (CurrentFrameRateOverride >= MinimumFrameRateOverride) ? 1.0f / static_cast<float>(CurrentFrameRateOverride) : InvalidFrameRateOverride
```

<a id="sym-119533"></a>

## FChaosVDPlaybackController::GetFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 996 · function

```
int32 FChaosVDPlaybackController::GetFrameRateOverride() const
```

AST · строки 996–1000

```
998 Объявляет — constexpr int32 MinimumFrameRateOverride = 1;
999 Возвращает (CurrentFrameRateOverride >= MinimumFrameRateOverride) ? CurrentFrameRateOverride : InvalidFrameRateOverride
```

<a id="sym-119534"></a>

## FChaosVDPlaybackController::SetFrameRateOverride

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1002 · function

```
void FChaosVDPlaybackController::SetFrameRateOverride(float NewFrameRateOverride)
```

AST · строки 1002–1006

```
1004 Объявляет — constexpr int32 MinimumFrameRateOverride = 1;
1005 Записывает в CurrentFrameRateOverride значение (NewFrameRateOverride >= MinimumFrameRateOverride) ? static_cast<int32>(NewFrameRateOverride) : InvalidFrameRateOverride
```

<a id="sym-119535"></a>

## FChaosVDPlaybackController::GetFrameTimeForTrack_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1008 · function

```
float FChaosVDPlaybackController::GetFrameTimeForTrack_AssumesLocked(EChaosVDTrackType TrackType,int32 TrackID,const TSharedRef<const FChaosVDTrackInfo> & InTrackInfo) const
```

AST · строки 1008–1045

```
1010 Объявляет — const float TargetFrameTimeOverride = GetFrameTimeOverride();
1011 Объявляет — const bool bHasValidFrameRateOverride = bUseFrameRateOverride && !FMath::IsNearlyEqual(TargetFrameTimeOverride, InvalidFrameRateOverride);
1012 Если (bHasValidFrameRateOverride)
1014   Возвращает TargetFrameTimeOverride
1017 Объявляет — float CurrentTargetFrameTime = FallbackFrameTime;
1018 Если (LoadedRecording)
1020   Выбор ветви — switch(TrackType)
1022     Ветка EChaosVDTrackType::Solver
1024       Если (const FChaosVDSolverFrameData* FrameData = LoadedRecording->GetSolverFrameData_AssumesLocked(TrackID, InTrackInfo->CurrentFrame))
1026         Записывает в CurrentTargetFrameTime значение static_cast<float>(FrameData->GetFrameTime())
1028       Выходит из ближайшего цикла или switch — break;
1030     Ветка EChaosVDTrackType::Game
1032       Если (const FChaosVDGameFrameData* FrameData = LoadedRecording->GetGameFrameData_AssumesLocked(InTrackInfo->CurrentFrame))
1034         Записывает в CurrentTargetFrameTime значение static_cast<float>(FrameData->GetFrameTime())
1037       Выходит из ближайшего цикла или switch — break;
1039     Ветка default
1040       Выходит из ближайшего цикла или switch — break;
1044 Возвращает CurrentTargetFrameTime
```

<a id="sym-119536"></a>

## FChaosVDPlaybackController::GetFrameTimeForTrack

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1047 · function

```
float FChaosVDPlaybackController::GetFrameTimeForTrack(EChaosVDTrackType TrackType,int32 TrackID,const TSharedRef<const FChaosVDTrackInfo> & InTrackInfo) const
```

AST · строки 1047–1056

```
1049 Если (!LoadedRecording)
1051   Возвращает FallbackFrameTime
1054 Объявляет — FReadScopeLock ReadLock(LoadedRecording->GetRecordingDataLock());
1055 Возвращает GetFrameTimeForTrack_AssumesLocked(TrackType, TrackID, InTrackInfo)
```

<a id="sym-119537"></a>

## FChaosVDPlaybackController::UpdateTrackVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1058 · function

```
void FChaosVDPlaybackController::UpdateTrackVisibility(EChaosVDTrackType Type,int32 TrackID,bool bNewVisibility)
```

AST · строки 1058–1078

```
1060 Выбор ветви — switch (Type)
1062   Ветка EChaosVDTrackType::Solver
1064     Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneToControl.Pin())
1066       Если (AChaosVDSolverInfoActor* SolverActorInfo = ScenePtr->GetSolverInfoActor(TrackID))
1068         Вызывает SolverActorInfo->SetIsTemporarilyHiddenInEditor(!bNewVisibility)
1071     Выходит из ближайшего цикла или switch — break;
1073   Ветка EChaosVDTrackType::Game
1074   Ветка default
1075     Вызывает ensure(false)
1076     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-119538"></a>

## FChaosVDPlaybackController::IsTrackVisible

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1080 · function

```
bool FChaosVDPlaybackController::IsTrackVisible(EChaosVDTrackType Type,int32 TrackID)
```

AST · строки 1080–1099

```
1082 Выбор ветви — switch (Type)
1084   Ветка EChaosVDTrackType::Solver
1086     Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneToControl.Pin())
1088       Если (AChaosVDSolverInfoActor* SolverActorInfo = ScenePtr->GetSolverInfoActor(TrackID))
1090         Возвращает SolverActorInfo->IsVisible()
1093     Возвращает false
1095   Ветка EChaosVDTrackType::Game
1096   Ветка default
1097     Возвращает ensure(false)
```

<a id="sym-119539"></a>

## FChaosVDPlaybackController::HandleFramePlaybackControlInput

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1101 · function

```
void FChaosVDPlaybackController::HandleFramePlaybackControlInput(EChaosVDPlaybackButtonsID ButtonID,const TSharedRef<const FChaosVDTrackInfo> & InTrackInfoRef,FGuid Instigator)
```

AST · строки 1101–1172

```
1103 Если (!IsRecordingLoaded())
1105   Завершает вызов без значения
1108 Если (InTrackInfoRef->TrackID != GameTrackID && !IsCompatibleWithSyncMode(InTrackInfoRef, CurrentSyncMode))
1110   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Attempted to perform a playback action with an incompatible sync mode | Ignoring... ", ANSI_TO_TCHAR(__FUNCTION__))
1111   Завершает вызов без значения
1114 Если (InTrackInfoRef != ActiveTrack)
1116   Если (ButtonID == EChaosVDPlaybackButtonsID::Play && ActiveTrack->bIsPlaying)
1118     Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Attempted to play when there was another track playing. This should not happen, this is probably a widget with controls not properly disabled.", ANSI_TO_TCHAR(__FUNCTION__))
1119     Записывает в ActiveTrack->bIsPlaying значение false
1124 Записывает в ActiveTrack значение ConstCastSharedRef<FChaosVDTrackInfo>(InTrackInfoRef)
1126 Выбор ветви — switch (ButtonID)
1128   Ветка EChaosVDPlaybackButtonsID::Play
1130     Записывает в bPauseRequested значение false
1132     Записывает в ActiveTrack->bIsPlaying значение true
1133     Выходит из ближайшего цикла или switch — break;
1135   Ветка EChaosVDPlaybackButtonsID::Pause
1137     Если (ensure(ActiveTrack->bIsPlaying))
1139       Записывает в ActiveTrack->bIsPlaying значение false
1141     Иначе
1143       Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Attempted to pause but there was not a track currently playing. This should not happen.", ANSI_TO_TCHAR(__FUNCTION__))
1146     Записывает в bPauseRequested значение true
1148     Выходит из ближайшего цикла или switch — break;
1150   Ветка EChaosVDPlaybackButtonsID::Stop
1152     Вызывает StopPlayback(Instigator)
1153     Выходит из ближайшего цикла или switch — break;
1155   Ветка EChaosVDPlaybackButtonsID::Next
1157     Объявляет — const int32 NextFrame = InTrackInfoRef->CurrentFrame +1;
1158     Объявляет — const int32 LastSolverStage = GetTrackLastStageAtFrame(InTrackInfoRef->TrackType, InTrackInfoRef->TrackID, NextFrame);
1159     Вызывает GoToTrackFrameAndSync(Instigator, InTrackInfoRef->TrackType, InTrackInfoRef->TrackID, NextFrame, LastSolverStage)
1161     Выходит из ближайшего цикла или switch — break;
1162   Ветка EChaosVDPlaybackButtonsID::Prev
1164     Объявляет — const int32 PrevFrame = InTrackInfoRef->CurrentFrame -1;
1165     Объявляет — const int32 LastSolverStage = GetTrackLastStageAtFrame(InTrackInfoRef->TrackType, InTrackInfoRef->TrackID, PrevFrame);
1166     Вызывает GoToTrackFrameAndSync(Instigator, InTrackInfoRef->TrackType, InTrackInfoRef->TrackID, PrevFrame, LastSolverStage)
1168     Выходит из ближайшего цикла или switch — break;
1169   Ветка default
1170     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-119540"></a>

## FChaosVDPlaybackController::HandleFrameStagePlaybackControlInput

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1174 · function

```
void FChaosVDPlaybackController::HandleFrameStagePlaybackControlInput(EChaosVDPlaybackButtonsID ButtonID,const TSharedRef<const FChaosVDTrackInfo> & InTrackInfoRef,FGuid Instigator)
```

AST · строки 1174–1213

```
1176 Если (!IsRecordingLoaded())
1178   Завершает вызов без значения
1181 Если (ActiveTrack->bIsPlaying)
1183   Завершает вызов без значения
1187 Записывает в ActiveTrack значение ConstCastSharedRef<FChaosVDTrackInfo>(InTrackInfoRef)
1189 Выбор ветви — switch (ButtonID)
1191   Ветка EChaosVDPlaybackButtonsID::Next
1193     Объявляет — int32 NextSolverStage = InTrackInfoRef->CurrentStage +1;
1194     Вызывает GoToTrackFrame(Instigator, EChaosVDTrackType::Solver, InTrackInfoRef->TrackID, InTrackInfoRef->CurrentFrame, NextSolverStage)
1195     Выходит из ближайшего цикла или switch — break;
1197   Ветка EChaosVDPlaybackButtonsID::Prev
1199     Объявляет — int32 PrevSolverStage = InTrackInfoRef->CurrentStage -1;
1200     Вызывает GoToTrackFrame(Instigator, EChaosVDTrackType::Solver, InTrackInfoRef->TrackID, InTrackInfoRef->CurrentFrame, PrevSolverStage)
1202     Выходит из ближайшего цикла или switch — break;
1203   Ветка EChaosVDPlaybackButtonsID::Play
1204   Ветка EChaosVDPlaybackButtonsID::Pause
1205   Ветка EChaosVDPlaybackButtonsID::Stop
1206   Ветка default
1208     Вызывает ensure(false)
1209     Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Unsupported Input type | [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *(UEnum::GetDisplayValueAsText(ButtonID).ToString()))
1210     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-119541"></a>

## FChaosVDPlaybackController::TickPlayback

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1215 · function

```
void FChaosVDPlaybackController::TickPlayback(float DeltaTime)
```

AST · строки 1215–1241

```
1217 Если (!ActiveTrack->IsValidTrack() || !ActiveTrack->bIsPlaying)
1219   Завершает вызов без значения
1222 Если (!IsPlayingLiveSession() && ActiveTrack->CurrentFrame == ActiveTrack->MaxFrames - 1)
1224   Вызывает StopPlayback(PlaybackSelfInstigatorID)
1225   Завершает вызов без значения
1228 Обновляет CurrentPlaybackTime операцией += с DeltaTime
1230 Объявляет — const float TargetFrameTime = GetFrameTimeForTrack(ActiveTrack->TrackType, ActiveTrack->TrackID, ActiveTrack);
1232 Объявляет — const bool bIsGameTrack = ActiveTrack->TrackType == EChaosVDTrackType::Game;
1234 Объявляет — const int32 FramesToAdvance = static_cast<int32>(FMath::Floor(CurrentPlaybackTime / TargetFrameTime));
1236 Обновляет CurrentPlaybackTime операцией -= с TargetFrameTime * static_cast<float>(FramesToAdvance)
1238 Объявляет — const int32 NextFrame = FMath::Clamp(ActiveTrack->CurrentFrame + FramesToAdvance, 0, ActiveTrack->MaxFrames);
1239 Объявляет — const int32 NextStageNumber = bIsGameTrack ? 0 : GetTrackLastStageAtFrame(ActiveTrack->TrackType, ActiveTrack->TrackID, NextFrame);
1240 Вызывает GoToTrackFrameAndSync(PlaybackSelfInstigatorID, ActiveTrack->TrackType, ActiveTrack->TrackID, NextFrame, NextStageNumber)
```

<a id="sym-119542"></a>

## FChaosVDPlaybackController::GetTracksByType

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1243 · function

```
void FChaosVDPlaybackController::GetTracksByType(EChaosVDTrackType Type,TArray<TSharedPtr<FChaosVDTrackInfo>> & OutTracks)
```

AST · строки 1243–1250

```
1245 Вызывает OutTracks.Reset()
1246 Если (TrackInfoByIDMap* TracksById = TrackInfoPerType.Find(Type))
1248   Вызывает TracksById->GenerateValueArray(OutTracks)
```

<a id="sym-119543"></a>

## FChaosVDPlaybackController::SyncTracks

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1252 · function

```
void FChaosVDPlaybackController::SyncTracks(const TSharedRef<const FChaosVDTrackInfo> & FromTrack,FGuid InstigatorID,EChaosVDSyncTimelinesMode TrackSyncMode)
```

AST · строки 1252–1261

```
1254 Если (!LoadedRecording.IsValid())
1256   Завершает вызов без значения
1259 Объявляет — FReadScopeLock ReadLock(LoadedRecording->GetRecordingDataLock());
1260 Вызывает SyncTracks_AssumesLocked(FromTrack, InstigatorID, TrackSyncMode)
```

<a id="sym-119544"></a>

## FChaosVDPlaybackController::SyncTracks_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1263 · function

```
void FChaosVDPlaybackController::SyncTracks_AssumesLocked(const TSharedRef<const FChaosVDTrackInfo> & FromTrack,FGuid InstigatorID,EChaosVDSyncTimelinesMode TrackSyncMode)
```

AST · строки 1263–1345

```
1265 Если (!FromTrack->bTrackSyncEnabled)
1267   Завершает вызов без значения
1270 Объявляет — TArray<TSharedPtr<const FChaosVDTrackInfo>> AvailableSolverTracks;
1271 Вызывает GetAvailableTrackInfosAtTrackFrame_AssumesLocked(EChaosVDTrackType::Solver, FromTrack, AvailableSolverTracks)
1273 Выбор ветви — switch (FromTrack->TrackType)
1275   Ветка EChaosVDTrackType::Game
1283     Если (!IsCompatibleWithSyncMode(FromTrack, CurrentSyncMode))
1285       Объявляет — TSharedPtr<const FChaosVDTrackInfo> TrackToReSyncFrom = GetTrackToReSyncFromOnModeChange_AssumesLocked(CurrentSyncMode);
1287       Объявляет — const bool bCanUseNewTrackForResync = TrackToReSyncFrom && TrackToReSyncFrom->TrackID != GameTrackID;
1288       Если (bCanUseNewTrackForResync)
1290         Объявляет — const int32 SolverFrameNumber = LoadedRecording->GetLowestSolverFrameNumberGameFrame_AssumesLocked(TrackToReSyncFrom->TrackID, FromTrack->CurrentFrame);
1291         Объявляет — const int32 StageNumber = GetTrackLastStageAtFrame_AssumesLocked(EChaosVDTrackType::Solver, TrackToReSyncFrom->TrackID, SolverFrameNumber);
1293         Вызывает GoToTrackFrame_AssumesLocked(InstigatorID, EChaosVDTrackType::Solver, TrackToReSyncFrom->TrackID, SolverFrameNumber, StageNumber)
1295         Возвращает SyncTracks_AssumesLocked(TrackToReSyncFrom.ToSharedRef(), InstigatorID, TrackSyncMode)
1299     Перебор — for (const TSharedPtr<const FChaosVDTrackInfo>& SolverTrack : AvailableSolverTracks)
1301       Если (!SolverTrack->bTrackSyncEnabled)
1303         Переходит к следующей итерации — continue;
1306       Объявляет — const int32 SolverFrameNumber = LoadedRecording->GetLowestSolverFrameNumberGameFrame_AssumesLocked(SolverTrack->TrackID, FromTrack->CurrentFrame);
1307       Объявляет — const int32 StageNumber = GetTrackLastStageAtFrame_AssumesLocked(EChaosVDTrackType::Solver, SolverTrack->TrackID, SolverFrameNumber);
1309       Вызывает GoToTrackFrame_AssumesLocked(InstigatorID, EChaosVDTrackType::Solver, SolverTrack->TrackID, SolverFrameNumber, StageNumber)
1311     Выходит из ближайшего цикла или switch — break;
1313   Ветка EChaosVDTrackType::Solver
1315     Если (const TSharedPtr<const FChaosVDTrackInfo>& GameFramesTrackInfo = GetTrackInfo(EChaosVDTrackType::Game, GameTrackID))
1317       Объявляет — const int32 TargetGameFrameNumber = ConvertCurrentFrameToOtherTrackFrame_AssumesLocked(FromTrack, GameFramesTrackInfo.ToSharedRef(), TrackSyncMode);
1318       Объявляет — constexpr int32 StageNumber = 0;
1319       Вызывает GoToTrackFrame_AssumesLocked(InstigatorID, GameFramesTrackInfo->TrackType, GameFramesTrackInfo->TrackID, TargetGameFrameNumber, StageNumber)
1322     Перебор — for (const TSharedPtr<const FChaosVDTrackInfo>& SolverTrack : AvailableSolverTracks)
1324       Если (!SolverTrack->bTrackSyncEnabled)
1326         Переходит к следующей итерации — continue;
1329       Если (FChaosVDTrackInfo::AreSameTrack(FromTrack, SolverTrack.ToSharedRef()))
1331         Переходит к следующей итерации — continue;
1334       Объявляет — const int32 SolverFrameNumber = ConvertCurrentFrameToOtherTrackFrame_AssumesLocked(FromTrack, SolverTrack.ToSharedRef(), TrackSyncMode);
1335       Объявляет — const int32 StageNumber = GetTrackLastStageAtFrame_AssumesLocked(EChaosVDTrackType::Solver, SolverTrack->TrackID, SolverFrameNumber);
1337       Вызывает GoToTrackFrame_AssumesLocked(InstigatorID, EChaosVDTrackType::Solver, SolverTrack->TrackID, SolverFrameNumber, StageNumber)
1339     Выходит из ближайшего цикла или switch — break;
1341   Ветка default
1342     Вызывает ensure(false)
1343     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-119545"></a>

## FChaosVDPlaybackController::ToggleTrackSyncEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1347 · function

```
void FChaosVDPlaybackController::ToggleTrackSyncEnabled(const TSharedRef<const FChaosVDTrackInfo> & InTrackInfoRef)
```

AST · строки 1347–1351

```
1349 Объявляет — TSharedRef<FChaosVDTrackInfo> MutableTrackInfoRef = ConstCastSharedRef<FChaosVDTrackInfo>(InTrackInfoRef);
1350 Записывает в MutableTrackInfoRef->bTrackSyncEnabled значение !MutableTrackInfoRef->bTrackSyncEnabled
```

<a id="sym-119546"></a>

## FChaosVDPlaybackController::IsPlaying

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1353 · function

```
bool FChaosVDPlaybackController::IsPlaying() const
```

AST · строки 1353–1356

```
1355 Возвращает ActiveTrack->bIsPlaying
```

<a id="sym-119547"></a>

## FChaosVDPlaybackController::SetScrubbingTimeline

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1358 · function

```
void FChaosVDPlaybackController::SetScrubbingTimeline(bool bNewIsScrubbingTimeline)
```

Выполняет присваивание bIsScrubbingTimeline из bNewIsScrubbingTimeline. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1358–1361

```
1360 Записывает в bIsScrubbingTimeline значение bNewIsScrubbingTimeline
```

<a id="sym-119548"></a>

## FChaosVDPlaybackController::GetTrackToReSyncFromOnModeChange

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1363 · function

```
TSharedPtr<const FChaosVDTrackInfo> FChaosVDPlaybackController::GetTrackToReSyncFromOnModeChange(EChaosVDSyncTimelinesMode SyncMode)
```

AST · строки 1363–1372

```
1365 Если (!LoadedRecording)
1367   Возвращает nullptr
1370 Объявляет — FReadScopeLock ReadLock(LoadedRecording->GetRecordingDataLock());
1371 Возвращает GetTrackToReSyncFromOnModeChange_AssumesLocked(SyncMode)
```

<a id="sym-119549"></a>

## FChaosVDPlaybackController::GetTrackToReSyncFromOnModeChange_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1374 · function

```
TSharedPtr<const FChaosVDTrackInfo> FChaosVDPlaybackController::GetTrackToReSyncFromOnModeChange_AssumesLocked(EChaosVDSyncTimelinesMode SyncMode)
```

AST · строки 1374–1412

```
1376 Выбор ветви — switch (SyncMode)
1378   Ветка EChaosVDSyncTimelinesMode::RecordedTimestamp
1380     Возвращает ActiveTrack->IsValidTrack() ? ActiveTrack : GetTrackInfo(EChaosVDTrackType::Game, GameTrackID)
1382   Ветка EChaosVDSyncTimelinesMode::NetworkTick
1385     Если (ActiveTrack->IsValidTrack() && ActiveTrack->TrackType != EChaosVDTrackType::Game)
1387       Возвращает ActiveTrack
1390     Объявляет — TSharedPtr<const FChaosVDTrackInfo> GameThreadTrack = GetTrackInfo(EChaosVDTrackType::Game, GameTrackID);
1391     Если (GameThreadTrack && GameThreadTrack->IsValidTrack())
1393       Объявляет — TArray<TSharedPtr<const FChaosVDTrackInfo>> AvailableSolverTracks;
1394       Вызывает GetAvailableTrackInfosAtTrackFrame_AssumesLocked(EChaosVDTrackType::Solver, GameThreadTrack.ToSharedRef(), AvailableSolverTracks)
1396       Перебор — for (const TSharedPtr<const FChaosVDTrackInfo>& Track : AvailableSolverTracks)
1398         Если (Track->bHasNetworkSyncData)
1400           Возвращает Track
1404       Возвращает nullptr
1407     Возвращает nullptr
1409   Ветка default
1410     Возвращает nullptr
```

<a id="sym-119550"></a>

## FChaosVDPlaybackController::IsCompatibleWithSyncMode

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1414 · function

```
bool FChaosVDPlaybackController::IsCompatibleWithSyncMode(const TSharedRef<const FChaosVDTrackInfo> & InTrackRef,EChaosVDSyncTimelinesMode SyncMode)
```

AST · строки 1414–1434

```
1416 Выбор ветви — switch (SyncMode)
1418   Ветка EChaosVDSyncTimelinesMode::RecordedTimestamp
1419     Возвращает true
1420   Ветка EChaosVDSyncTimelinesMode::NetworkTick
1422     Если (InTrackRef->TrackID == GameTrackID)
1424       Возвращает false
1426     Возвращает InTrackRef->bHasNetworkSyncData
1428   Ветка EChaosVDSyncTimelinesMode::Manual
1429     Возвращает true
1430   Ветка EChaosVDSyncTimelinesMode::None
1431   Ветка default
1432     Возвращает false
```

<a id="sym-119551"></a>

## FChaosVDPlaybackController::SetTimelineSyncMode

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1436 · function

```
void FChaosVDPlaybackController::SetTimelineSyncMode(EChaosVDSyncTimelinesMode SyncMode)
```

AST · строки 1436–1468

```
1438 Если (CurrentSyncMode != SyncMode)
1440   Записывает в CurrentSyncMode значение SyncMode
1442   Объявляет — const TSharedPtr<const FChaosVDTrackInfo> TrackToReSyncFrom = GetTrackToReSyncFromOnModeChange(SyncMode);
1444   Если (TrackToReSyncFrom && TrackToReSyncFrom->IsValidTrack())
1446     Объявляет — bool bWasIsPlaying = IsPlaying();
1447     Объявляет — const TSharedRef<const FChaosVDTrackInfo> TrackToReSyncFromRef = TrackToReSyncFrom.ToSharedRef();
1449     Вызывает TrySetActiveTrack(TrackToReSyncFromRef)
1451     Если (CurrentSyncMode != EChaosVDSyncTimelinesMode::Manual)
1453       Вызывает SyncTracks(TrackToReSyncFromRef, PlaybackSelfInstigatorID, CurrentSyncMode)
1456     Если (bWasIsPlaying)
1458       Вызывает HandleFramePlaybackControlInput(EChaosVDPlaybackButtonsID::Play, TrackToReSyncFromRef, PlaybackSelfInstigatorID)
1461     Вызывает OnDataUpdated().Broadcast(AsWeak())
1463   Иначе
1465     Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Failed to re-sync tracks after sync mode was changed.", ANSI_TO_TCHAR(__FUNCTION__))
```

<a id="sym-119552"></a>

## FChaosVDPlaybackController::TrySetActiveTrack

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1470 · function

```
void FChaosVDPlaybackController::TrySetActiveTrack(int32 SlotIndex)
```

AST · строки 1470–1487

```
1472 Вызывает VisitAvailableTracks([this, SlotIndex](const TSharedPtr<FChaosVDTrackInfo>& TrackInfo) { if (TrackInfo && TrackInfo->TrackSlot == SlotIndex) { if (ActiveTrack->IsValidTrack()) { ActiveTrack->bIsPlaying = false; } ActiveTrack = TrackInfo.ToSharedRef(); return false; } return true; })
```

<a id="sym-119553"></a>

## FChaosVDPlaybackController::TrySetActiveTrack::__anona8cf14b20502

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1473 · function

```
FChaosVDPlaybackController::TrySetActiveTrack::__anona8cf14b20502(const TSharedPtr<FChaosVDTrackInfo>& TrackInfo)
```

Лямбда AST · строки 1473–1486

```
1472 Захват лямбды — [this, SlotIndex]
1474 Если (TrackInfo && TrackInfo->TrackSlot == SlotIndex)
1476   Если (ActiveTrack->IsValidTrack())
1478     Записывает в ActiveTrack->bIsPlaying значение false
1481   Записывает в ActiveTrack значение TrackInfo.ToSharedRef()
1482   Возвращает false
1485 Возвращает true
```

<a id="sym-119554"></a>

## FChaosVDPlaybackController::TrySetActiveTrack

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1489 · function

```
void FChaosVDPlaybackController::TrySetActiveTrack(const TSharedRef<const FChaosVDTrackInfo> & NewActiveTrack)
```

AST · строки 1489–1502

```
1491 Вызывает VisitAvailableTracks([this, NewActiveTrack](const TSharedPtr<FChaosVDTrackInfo>& TrackInfo) { if (TrackInfo && FChaosVDTrackInfo::AreSameTrack(TrackInfo.ToSharedRef(), NewActiveTrack)) { ActiveTrack->bIsPlaying = false; ActiveTrack = TrackInfo.ToSharedRef(); return false; } return true; })
```

<a id="sym-119555"></a>

## FChaosVDPlaybackController::TrySetActiveTrack::__anona8cf14b20602

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1492 · function

```
FChaosVDPlaybackController::TrySetActiveTrack::__anona8cf14b20602(const TSharedPtr<FChaosVDTrackInfo>& TrackInfo)
```

Лямбда AST · строки 1492–1501

```
1491 Захват лямбды — [this, NewActiveTrack]
1493 Если (TrackInfo && FChaosVDTrackInfo::AreSameTrack(TrackInfo.ToSharedRef(), NewActiveTrack))
1495   Записывает в ActiveTrack->bIsPlaying значение false
1496   Записывает в ActiveTrack значение TrackInfo.ToSharedRef()
1497   Возвращает false
1500 Возвращает true
```

<a id="sym-119556"></a>

## FChaosVDPlaybackController::GeneratePlaybackEngineSnapshot

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1504 · function

```
FChaosVDPlaybackEngineSnapshot FChaosVDPlaybackController::GeneratePlaybackEngineSnapshot()
```

AST · строки 1504–1537

```
1506 Объявляет — FChaosVDPlaybackEngineSnapshot PlaybackEngineState;
1508 Записывает в PlaybackEngineState.TimelineSyncMode значение GetTimelineSyncMode()
1510 Если (const TSharedPtr<const FChaosVDTrackInfo> GameTrackInfo = GetTrackInfo(EChaosVDTrackType::Game, GameTrackID))
1512   Вызывает PlaybackEngineState.FrameIndexDataByTrackID.Add(GameTrackID, { GameTrackInfo->CurrentFrame, GameTrackInfo->CurrentStage })
1513   Объявляет — TArray<TSharedPtr<const FChaosVDTrackInfo>> TrackInfoArray;
1514   Вызывает GetAvailableTrackInfosAtTrackFrame(EChaosVDTrackType::Solver, GameTrackInfo.ToSharedRef(), TrackInfoArray)
1516   Перебор — for (const TSharedPtr<const FChaosVDTrackInfo>& SolversTrackInfo : TrackInfoArray)
1518     Если (SolversTrackInfo)
1520       Вызывает PlaybackEngineState.FrameIndexDataByTrackID.Add(SolversTrackInfo->TrackID, { SolversTrackInfo->CurrentFrame, SolversTrackInfo->CurrentStage })
1525 Вызывает FChaosVDExtensionsManager::Get().EnumerateExtensions([&PlaybackEngineState](const TSharedRef<FChaosVDExtension>& Extension) { PlaybackEngineState.InstalledExtensionsNames.Add(Extension->GetExtensionType()); return true; })
1531 Если (TSharedPtr<FChaosVDScene> CVDScenePtr = SceneToControl.Pin())
1533   Вызывает CVDScenePtr->AppendSceneCompositionTestData(PlaybackEngineState)
1536 Возвращает PlaybackEngineState
```

<a id="sym-119557"></a>

## FChaosVDPlaybackController::GeneratePlaybackEngineSnapshot::__anona8cf14b20702

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1526 · function

```
FChaosVDPlaybackController::GeneratePlaybackEngineSnapshot::__anona8cf14b20702(const TSharedRef<FChaosVDExtension>& Extension)
```

Лямбда AST · строки 1526–1529

```
1525 Захват лямбды — [&PlaybackEngineState]
1527 Вызывает PlaybackEngineState.InstalledExtensionsNames.Add(Extension->GetExtensionType())
1528 Возвращает true
```

<a id="sym-119558"></a>

## FChaosVDPlaybackController::UpdateSolverTracksData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1539 · function

```
void FChaosVDPlaybackController::UpdateSolverTracksData()
```

AST · строки 1539–1585

```
1541 Если (!LoadedRecording.IsValid())
1544   Если (TrackInfoByIDMap* SolverTracks = TrackInfoPerType.Find(EChaosVDTrackType::Solver))
1546     Вызывает SolverTracks->Empty()
1549   Завершает вызов без значения
1552 Объявляет — FReadScopeLock RecordingReadLock(LoadedRecording->GetRecordingDataLock());
1554 Объявляет — const TMap<int32, TArray<FChaosVDSolverFrameData>>& SolversByID = LoadedRecording->GetAvailableSolvers_AssumesLocked();
1555 Перебор — for (const TPair<int32, TArray<FChaosVDSolverFrameData>>& SolverIDPair : SolversByID)
1557   Объявляет — TSharedPtr<FChaosVDTrackInfo>& SolverTrackInfo = TrackInfoPerType[EChaosVDTrackType::Solver].FindOrAdd(SolverIDPair.Key);
1559   Объявляет — bool bIsNewTrack = !SolverTrackInfo.IsValid();
1560   Если (bIsNewTrack)
1562     Записывает в SolverTrackInfo значение CreateTrackInfo()
1569     Записывает в SolverTrackInfo->bCanShowTrackControls значение true
1570     Записывает в SolverTrackInfo->CurrentFrame значение 0
1571     Записывает в SolverTrackInfo->CurrentStage значение 0
1574   Записывает в SolverTrackInfo->TrackID значение SolverIDPair.Key
1575   Записывает в SolverTrackInfo->MaxFrames значение GetTrackFramesNumber_AssumesLocked(EChaosVDTrackType::Solver, SolverIDPair.Key)
1576   Записывает в SolverTrackInfo->TrackName значение LoadedRecording->GetSolverFName_AssumedLocked(SolverIDPair.Key)
1577   Записывает в SolverTrackInfo->TrackType значение EChaosVDTrackType::Solver
1578   Записывает в SolverTrackInfo->bIsServer значение LoadedRecording->IsServerSolver_AssumesLocked(SolverIDPair.Key)
1580   Если (bIsNewTrack)
1582     Вызывает SyncTracks_AssumesLocked(ActiveTrack, PlaybackSelfInstigatorID, CurrentSyncMode)
```

<a id="sym-119559"></a>

## FChaosVDPlaybackController::HandleCurrentRecordingUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackController.cpp, строка 1587 · function

```
void FChaosVDPlaybackController::HandleCurrentRecordingUpdated()
```

AST · строки 1587–1616

```
1590 Вызывает TrackInfoPerType.FindOrAdd(EChaosVDTrackType::Game)
1591 Вызывает TrackInfoPerType.FindOrAdd(EChaosVDTrackType::Solver)
1594 Объявляет — TSharedPtr<FChaosVDTrackInfo>& GameTrackInfo = TrackInfoPerType[EChaosVDTrackType::Game].FindOrAdd(GameTrackID);
1595 Если (!GameTrackInfo.IsValid())
1597   Записывает в GameTrackInfo значение CreateTrackInfo(GameTrackSlot)
1598   Записывает в GameTrackInfo->TrackID значение GameTrackID
1599   Записывает в GameTrackInfo->CurrentFrame значение 0
1600   Записывает в GameTrackInfo->CurrentStage значение 0
1603   Если (!ActiveTrack->IsValidTrack())
1605     Записывает в ActiveTrack значение GameTrackInfo.ToSharedRef()
1609 Записывает в GameTrackInfo->MaxFrames значение LoadedRecording.IsValid() ? LoadedRecording->GetAvailableGameFramesNumber() : INDEX_NONE
1610 Записывает в GameTrackInfo->TrackType значение EChaosVDTrackType::Game
1613 Вызывает UpdateSolverTracksData()
1615 Записывает в bHasPendingGTUpdateBroadcast значение true
```

<a id="sym-119560"></a>

## IChaosVDPlaybackControllerInstigator::IChaosVDPlaybackControllerInstigator

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackControllerInstigator.h, строка 10 · function

```
IChaosVDPlaybackControllerInstigator::IChaosVDPlaybackControllerInstigator()
```

AST · строки 10–12

```
10 Инициализирует — : ID(FGuid::NewGuid())
11 Пустое тело функции.
```

<a id="sym-119561"></a>

## IChaosVDPlaybackControllerInstigator::GetInstigatorID

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackControllerInstigator.h, строка 16 · function

```
const FGuid & IChaosVDPlaybackControllerInstigator::GetInstigatorID() const
```

Границы Ctags · строки 16–16

```
16 Возвращает ID
```

<a id="sym-119562"></a>

## FChaosVDPlaybackControllerObserver::~FChaosVDPlaybackControllerObserver

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackControllerObserver.cpp, строка 8 · function

```
FChaosVDPlaybackControllerObserver::~FChaosVDPlaybackControllerObserver()
```

AST · строки 8–15

```
10 Если (const TSharedPtr<FChaosVDPlaybackController> CurrentPlaybackControllerPtr = PlaybackController.Pin())
12   Вызывает CurrentPlaybackControllerPtr->OnDataUpdated().RemoveAll(this)
13   Вызывает CurrentPlaybackControllerPtr->OnTrackFrameUpdated().RemoveAll(this)
```

<a id="sym-119563"></a>

## FChaosVDPlaybackControllerObserver::GetObservedController

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackControllerObserver.cpp, строка 17 · function

```
TWeakPtr<FChaosVDPlaybackController> FChaosVDPlaybackControllerObserver::GetObservedController()
```

AST · строки 17–20

```
19 Возвращает PlaybackController
```

<a id="sym-119564"></a>

## FChaosVDPlaybackControllerObserver::RegisterNewController

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackControllerObserver.cpp, строка 22 · function

```
void FChaosVDPlaybackControllerObserver::RegisterNewController(TWeakPtr<FChaosVDPlaybackController> NewController)
```

AST · строки 22–46

```
24 Если (PlaybackController != NewController)
26   Если (const TSharedPtr<FChaosVDPlaybackController> CurrentPlaybackControllerPtr = PlaybackController.Pin())
28     Вызывает CurrentPlaybackControllerPtr->OnDataUpdated().RemoveAll(this)
29     Вызывает CurrentPlaybackControllerPtr->OnTrackFrameUpdated().RemoveAll(this)
32   Записывает в PlaybackController значение NewController
34   Если (const TSharedPtr<FChaosVDPlaybackController> NewPlaybackControllerPtr = PlaybackController.Pin())
36     Если (TSharedPtr<FChaosVDScene> ScenePtr = NewPlaybackControllerPtr->GetControllerScene().Pin())
38       Вызывает RegisterSelectionSetObject(ScenePtr->GetElementSelectionSet())
41     Вызывает NewPlaybackControllerPtr->OnDataUpdated().AddRaw(this, &FChaosVDPlaybackControllerObserver::HandlePlaybackControllerDataUpdated)
42     Вызывает NewPlaybackControllerPtr->OnTrackFrameUpdated().AddRaw(this, &FChaosVDPlaybackControllerObserver::HandleControllerTrackFrameUpdated)
43     Вызывает HandlePlaybackControllerDataUpdated(PlaybackController)
```

<a id="sym-119565"></a>

## FChaosVDPlaybackControllerObserver::GetObservedController

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackControllerObserver.h, строка 24 · prototype

```
TWeakPtr<FChaosVDPlaybackController> FChaosVDPlaybackControllerObserver::GetObservedController()
```

[Разбор связанной реализации](symbols-0120.md#sym-119563)

Комментарий исходника

```
Returns a Weak Ptr to the Playback Controller we are currently observing
```

<a id="sym-119566"></a>

## FChaosVDPlaybackControllerObserver::RegisterNewController

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackControllerObserver.h, строка 27 · prototype

```
void FChaosVDPlaybackControllerObserver::RegisterNewController(TWeakPtr<FChaosVDPlaybackController> NewController)
```

[Разбор связанной реализации](symbols-0120.md#sym-119564)

<a id="sym-119567"></a>

## FChaosVDPlaybackControllerObserver::HandlePlaybackControllerDataUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackControllerObserver.h, строка 28 · function

```
void FChaosVDPlaybackControllerObserver::HandlePlaybackControllerDataUpdated(TWeakPtr<FChaosVDPlaybackController> InController)
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-119568"></a>

## FChaosVDPlaybackControllerObserver::HandleControllerTrackFrameUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackControllerObserver.h, строка 29 · function

```
void FChaosVDPlaybackControllerObserver::HandleControllerTrackFrameUpdated(TWeakPtr<FChaosVDPlaybackController> InController,TWeakPtr<const FChaosVDTrackInfo> UpdatedTrackInfo,FGuid InstigatorGuid)
```

Границы Ctags · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-119569"></a>

## FChaosVDPlaybackControllerObserver::HandlePostSelectionChange

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackControllerObserver.h, строка 31 · function

```
void FChaosVDPlaybackControllerObserver::HandlePostSelectionChange(const UTypedElementSelectionSet * ChangesSelectionSet)
```

Границы Ctags · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-119570"></a>

## FChaosVDPlaybackViewportClient::FChaosVDPlaybackViewportClient

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 23 · function

```
FChaosVDPlaybackViewportClient::FChaosVDPlaybackViewportClient(const TSharedPtr<FEditorModeTools> & InModeTools,const TSharedPtr<SEditorViewport> & InEditorViewportWidget)
```

AST · строки 23–36

```
23 Инициализирует — : FEditorViewportClient(InModeTools.Get(), nullptr, InEditorViewportWidget), CVDWorld(nullptr)
25 Вызывает Widget->SetUsesEditorModeTools(InModeTools.Get())
27 Если (GEngine)
29   Вызывает GEngine->OnActorMoving().AddRaw(this, &FChaosVDPlaybackViewportClient::HandleActorMoving)
33 Объявляет — constexpr float DefaultFarClipPlaneOverride = 0.0f;
34 Вызывает OverrideFarClipPlane(DefaultFarClipPlaneOverride)
35 Вызывает OverrideNearClipPlane(UE_KINDA_SMALL_NUMBER)
```

<a id="sym-119571"></a>

## FChaosVDPlaybackViewportClient::~FChaosVDPlaybackViewportClient

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 38 · function

```
FChaosVDPlaybackViewportClient::~FChaosVDPlaybackViewportClient()
```

AST · строки 38–52

```
40 Если (FocusRequestDelegateHandle.IsValid())
42   Если (TSharedPtr<FChaosVDScene> ScenePtr = CVDScene.Pin())
44     Вызывает ScenePtr->OnFocusRequest().Remove(FocusRequestDelegateHandle)
48 Если (GEngine)
50   Вызывает GEngine->OnActorMoving().RemoveAll(this)
```

<a id="sym-119572"></a>

## FChaosVDPlaybackViewportClient::ProcessClick

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 54 · function

```
void FChaosVDPlaybackViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 54–136

```
56 Вызывает FEditorViewportClient::ProcessClick(View, HitProxy, Key, Event, HitX, HitY)
58 Если (HitProxy == nullptr)
60   Завершает вызов без значения
63 Объявляет — const TSharedPtr<SChaosVDMainTab> MainTabToolkitHost = ModeTools.IsValid() ? StaticCastSharedPtr<SChaosVDMainTab>(ModeTools->GetToolkitHost()) : nullptr;
64 Если (!MainTabToolkitHost.IsValid())
66   Завершает вызов без значения
69 Объявляет — const bool bIsShiftKeyDown = Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift);
71 Объявляет — const FViewportClick Click(&View, this, Key, Event, HitX, HitY);
73 Если (const TSharedPtr<FChaosVDScene> ScenePtr = CVDScene.Pin())
75   Объявляет — bool bClickHandled = false;
77   Объявляет — HComponentVisProxy* ComponentVisProxy = HitProxyCast<HComponentVisProxy>(HitProxy);
78   Объявляет — const TConstArrayView<TSharedPtr<FComponentVisualizer>> AllVisualizers = MainTabToolkitHost->GetAllComponentVisualizers();
79   Перебор — for (const TSharedPtr<FComponentVisualizer>& Visualizer : AllVisualizers)
84     Если (Visualizer->VisProxyHandleClick(this, ComponentVisProxy, Click))
86       Записывает в bClickHandled значение true
87       Выходит из ближайшего цикла или switch — break;
91   Если (bClickHandled)
93     Завершает вызов без значения
96   Объявляет — const IChaosVDGeometryComponent* AsCVDGeometryComponent = nullptr;
97   Объявляет — int32 MeshInstanceIndex = INDEX_NONE;
99   Если (const HInstancedStaticMeshInstance* InstancedStaticMeshProxy = HitProxyCast<HInstancedStaticMeshInstance>(HitProxy))
101     Записывает в AsCVDGeometryComponent значение Cast<IChaosVDGeometryComponent>(InstancedStaticMeshProxy->Component)
102     Записывает в MeshInstanceIndex значение InstancedStaticMeshProxy->InstanceIndex
104   Иначе
104     Если (const HActor* ActorHitProxy = HitProxyCast<HActor>(HitProxy))
106       Записывает в AsCVDGeometryComponent значение Cast<IChaosVDGeometryComponent>(ActorHitProxy->PrimComponent.Get())
107       Записывает в MeshInstanceIndex значение 0
110   Если (AsCVDGeometryComponent && MeshInstanceIndex != INDEX_NONE)
112     Если (const TSharedPtr<FChaosVDInstancedMeshData> MeshDataHandle = AsCVDGeometryComponent->GetMeshDataInstanceHandle(MeshInstanceIndex))
114       Если (TSharedPtr<FChaosVDSceneParticle> ClickedActor = ScenePtr->GetParticleInstance(MeshDataHandle->GetOwningSolverID(), MeshDataHandle->GetOwningParticleID()))
116         Вызывает Chaos::VisualDebugger::SelectParticleWithGeometryInstance(ScenePtr.ToSharedRef(), ClickedActor.Get(), bIsShiftKeyDown ? MeshDataHandle : nullptr)
117         Записывает в bClickHandled значение true
122   Если (bClickHandled)
124     Завершает вызов без значения
127   Если (HitProxy->IsA(HActor::StaticGetType()))
129     Объявляет — const HActor* ActorHitProxy = static_cast<HActor*>(HitProxy);
130     Если (AActor* ClickedActor = ActorHitProxy->Actor)
132       Вызывает ScenePtr->SetSelectedObject(ClickedActor)
```

<a id="sym-119573"></a>

## FChaosVDPlaybackViewportClient::SetScene

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 138 · function

```
void FChaosVDPlaybackViewportClient::SetScene(TWeakPtr<FChaosVDScene> InScene)
```

AST · строки 138–147

```
140 Если (TSharedPtr<FChaosVDScene> ScenePtr = InScene.Pin())
142   Записывает в CVDWorld значение ScenePtr->GetUnderlyingWorld()
143   Записывает в CVDScene значение InScene
145   Записывает в FocusRequestDelegateHandle значение ScenePtr->OnFocusRequest().AddRaw(this, &FChaosVDPlaybackViewportClient::HandleFocusRequest)
```

<a id="sym-119574"></a>

## FChaosVDPlaybackViewportClient::SetCanSelectTranslucentGeometry

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 149 · function

```
void FChaosVDPlaybackViewportClient::SetCanSelectTranslucentGeometry(bool bCanSelect)
```

AST · строки 149–154

```
151 Записывает в bAllowTranslucentHitProxies значение bCanSelect
153 Вызывает Invalidate()
```

<a id="sym-119575"></a>

## FChaosVDPlaybackViewportClient::ToggleCanSelectTranslucentGeometry

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 156 · function

```
void FChaosVDPlaybackViewportClient::ToggleCanSelectTranslucentGeometry()
```

Передаёт управление SetCanSelectTranslucentGeometry с аргументами !bAllowTranslucentHitProxies. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает SetCanSelectTranslucentGeometry(!bAllowTranslucentHitProxies)
```

<a id="sym-119576"></a>

## FChaosVDPlaybackViewportClient::Internal_InputKey

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 161 · function

```
bool FChaosVDPlaybackViewportClient::Internal_InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 161–181

```
163 Если (bAutoTrackSelectedObject && !IsFlightCameraActive())
165   Объявляет — constexpr float TrackingViewZoomStepSize = 50.0f;
166   Объявляет — const float CameraSpeed = GetCameraSpeed();
167   Объявляет — const float TargetDistanceChangeStep = TrackingViewZoomStepSize * CameraSpeed;
168   Если (EventArgs.Key == EKeys::MouseScrollUp)
170     Обновляет TrackingViewDistance операцией -= с TargetDistanceChangeStep
172   Иначе
172     Если (EventArgs.Key == EKeys::MouseScrollDown)
174       Обновляет TrackingViewDistance операцией += с TargetDistanceChangeStep
177   Записывает в TrackingViewDistance значение TrackingViewDistance < 0 ? 0 : TrackingViewDistance
180 Возвращает FEditorViewportClient::Internal_InputKey(EventArgs)
```

<a id="sym-119577"></a>

## FChaosVDPlaybackViewportClient::ExecuteVisualizationCallback

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 183 · function

```
void FChaosVDPlaybackViewportClient::ExecuteVisualizationCallback(const TSharedRef<SChaosVDMainTab> & InMainTabToolkitHostRef,const TSharedRef<FChaosVDScene> & SceneRef,const TFunction<void (const UActorComponent *,const TSharedRef<FComponentVisualizer> &)> & VisitorCallback)
```

AST · строки 183–214

```
187 Объявляет — TInlineComponentArray<const UActorComponent*> ComponentsToVisualize;
189 Объявляет — TConstArrayView<TObjectPtr<AChaosVDDataContainerBaseActor>> DataContainerActors = SceneRef->GetDataContainerActorsView();
190 Перебор — for (const TObjectPtr<AChaosVDDataContainerBaseActor>& DataContainerActor : DataContainerActors)
192   Если (DataContainerActor)
194     Объявляет — constexpr bool bIncludeFromChildActors = false;
195     Вызывает DataContainerActor->ForEachComponent(bIncludeFromChildActors, [&ComponentsToVisualize](UActorComponent* Component) { ComponentsToVisualize.Emplace(Component); })
202 Перебор — for (const UActorComponent* Component : ComponentsToVisualize)
204   Если (!FChaosVDDebugDrawUtils::CanDebugDraw())
206     Выходит из ближайшего цикла или switch — break;
209   Если (const TSharedPtr<FComponentVisualizer> Visualizer = InMainTabToolkitHostRef->FindComponentVisualizer(Component->GetClass()))
211     Вызывает VisitorCallback(Component, Visualizer.ToSharedRef())
```

<a id="sym-119578"></a>

## FChaosVDPlaybackViewportClient::ExecuteVisualizationCallback::__anon43f050ad0102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 196 · function

```
FChaosVDPlaybackViewportClient::ExecuteVisualizationCallback::__anon43f050ad0102(UActorComponent* Component)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [&ComponentsToVisualize]
197 Вызывает ComponentsToVisualize.Emplace(Component)
```

<a id="sym-119579"></a>

## FChaosVDPlaybackViewportClient::HandleFocusRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 216 · function

```
void FChaosVDPlaybackViewportClient::HandleFocusRequest(FBox BoxToFocusOn)
```

Передаёт управление FocusViewportOnBox с аргументами BoxToFocusOn. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает FocusViewportOnBox(BoxToFocusOn)
```

<a id="sym-119580"></a>

## FChaosVDPlaybackViewportClient::HandleActorMoving

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 221 · function

```
void FChaosVDPlaybackViewportClient::HandleActorMoving(AActor * MovedActor) const
```

AST · строки 221–234

```
223 Если (Cast<ADirectionalLight>(MovedActor))
225   Если (const TSharedPtr<FChaosVDScene> SceneSharedPtr = CVDScene.Pin())
227     Если (SceneSharedPtr->GetSkySphereActor()->Implements<UChaosVDSkySphereInterface>())
229       Объявляет — FEditorScriptExecutionGuard AllowEditorScriptGuard;
230       Вызывает IChaosVDSkySphereInterface::Execute_Refresh(SceneSharedPtr->GetSkySphereActor())
```

<a id="sym-119581"></a>

## FChaosVDPlaybackViewportClient::UpdateObjectTracking

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 236 · function

```
void FChaosVDPlaybackViewportClient::UpdateObjectTracking()
```

AST · строки 236–252

```
238 Если (!bAutoTrackSelectedObject)
240   Вызывает ToggleOrbitCamera(false)
241   Завершает вызов без значения
244 Объявляет — const FBox SelectionBounds = GetSelectionBounds();
245 Вызывает ToggleOrbitCamera(static_cast<bool>(SelectionBounds.IsValid))
247 Если (SelectionBounds.IsValid)
249   Объявляет — const float TargetViewDistance = TrackingViewDistance + static_cast<float>(SelectionBounds.GetExtent().Size());
250   Вызывает SetViewLocationForOrbiting(SelectionBounds.GetCenter(), TargetViewDistance)
```

<a id="sym-119582"></a>

## FChaosVDPlaybackViewportClient::FocusOnSelectedObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 254 · function

```
void FChaosVDPlaybackViewportClient::FocusOnSelectedObject()
```

AST · строки 254–261

```
256 Объявляет — FBox SelectionBounds = GetSelectionBounds();
257 Если (SelectionBounds.IsValid)
259   Вызывает FocusViewportOnBox(SelectionBounds.ExpandBy(TrackingViewDistance), true)
```

<a id="sym-119583"></a>

## FChaosVDPlaybackViewportClient::GetSelectionBounds

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 263 · function

```
FBox FChaosVDPlaybackViewportClient::GetSelectionBounds() const
```

AST · строки 263–285

```
265 Если (const TSharedPtr<FChaosVDScene> CVDSceneSharedPtr = CVDScene.Pin())
267   Объявляет — UTypedElementSelectionSet* SelectionSet = CVDSceneSharedPtr->GetElementSelectionSet();
270   Объявляет — constexpr int32 MaxElements = 1;
271   Объявляет — TArray<FTypedElementHandle, TInlineAllocator<MaxElements>> SelectedParticlesHandles;
272   Вызывает SelectionSet->GetSelectedElementHandles(SelectedParticlesHandles, UChaosVDSelectionInterface::StaticClass())
274   Если (SelectedParticlesHandles.Num() > 0)
276     Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
277     Если (FChaosVDSceneParticle* Particle = GetStructDataFromTypedElementHandle<FChaosVDSceneParticle>(SelectedParticlesHandles[0]))
279       Возвращает Particle->GetBoundingBox()
284 Возвращает FBox()
```

<a id="sym-119584"></a>

## FChaosVDPlaybackViewportClient::UpdateMouseDelta

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 287 · function

```
void FChaosVDPlaybackViewportClient::UpdateMouseDelta()
```

AST · строки 287–293

```
290 Вызывает UpdateObjectTracking()
292 Вызывает FEditorViewportClient::UpdateMouseDelta()
```

<a id="sym-119585"></a>

## FChaosVDPlaybackViewportClient::HandleCVDSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 295 · function

```
void FChaosVDPlaybackViewportClient::HandleCVDSceneUpdated()
```

AST · строки 295–299

```
297 Вызывает UpdateObjectTracking()
298 Вызывает Invalidate()
```

<a id="sym-119586"></a>

## FChaosVDPlaybackViewportClient::ToggleObjectTrackingIfSelected

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 301 · function

```
void FChaosVDPlaybackViewportClient::ToggleObjectTrackingIfSelected()
```

AST · строки 301–304

```
303 Записывает в bAutoTrackSelectedObject значение !bAutoTrackSelectedObject
```

<a id="sym-119587"></a>

## FChaosVDPlaybackViewportClient::SetAutoTrackingViewDistance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 306 · function

```
void FChaosVDPlaybackViewportClient::SetAutoTrackingViewDistance(float NewDistance)
```

Выполняет присваивание TrackingViewDistance из NewDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в TrackingViewDistance значение NewDistance
```

<a id="sym-119588"></a>

## FChaosVDPlaybackViewportClient::GoToLocation

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 311 · function

```
void FChaosVDPlaybackViewportClient::GoToLocation(const FVector & InLocation)
```

AST · строки 311–317

```
313 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
314 Вызывает ViewTransform.SetLocation(InLocation)
316 Вызывает Invalidate()
```

<a id="sym-119589"></a>

## FChaosVDPlaybackViewportClient::Draw

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 319 · function

```
void FChaosVDPlaybackViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 319–350

```
321 Если (View)
326   Записывает в const_cast<FSceneView*>(View)->bAllowTranslucentPrimitivesInHitProxy значение bAllowTranslucentHitProxies
329 Объявляет — const TSharedPtr<SChaosVDMainTab> MainTabToolkitHost = ModeTools.IsValid() ? StaticCastSharedPtr<SChaosVDMainTab>(ModeTools->GetToolkitHost()) : nullptr;
330 Если (!MainTabToolkitHost.IsValid())
332   Завершает вызов без значения
335 Если (const TSharedPtr<FChaosVDScene> ScenePtr = CVDScene.Pin())
337   Вызывает ScenePtr->UpdateWorldStreamingLocation(GetViewLocation())
339   Объявляет — auto DrawComponentVisualization = [&View, &PDI](const UActorComponent* Component, const TSharedRef<FComponentVisualizer>& InVisualizer) { InVisualizer->DrawVisualization(Component, View, PDI); };
344   Вызывает ExecuteVisualizationCallback(MainTabToolkitHost.ToSharedRef(), ScenePtr.ToSharedRef(), DrawComponentVisualization)
347 Вызывает FEditorViewportClient::Draw(View, PDI)
349 Вызывает FChaosVDDebugDrawUtils::DebugDrawFrameEnd()
```

<a id="sym-119590"></a>

## FChaosVDPlaybackViewportClient::Draw::__anon43f050ad0202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 340 · function

```
FChaosVDPlaybackViewportClient::Draw::__anon43f050ad0202(const UActorComponent* Component, const TSharedRef<FComponentVisualizer>& InVisualizer)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — [&View, &PDI]
341 Вызывает InVisualizer->DrawVisualization(Component, View, PDI)
```

<a id="sym-119591"></a>

## FChaosVDPlaybackViewportClient::DrawCanvas

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 352 · function

```
void FChaosVDPlaybackViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 352–373

```
354 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
356 Вызывает FChaosVDDebugDrawUtils::DrawCanvas(InViewport, View, Canvas)
360 Объявляет — const TSharedPtr<SChaosVDMainTab> MainTabToolkitHost = ModeTools.IsValid() ? StaticCastSharedPtr<SChaosVDMainTab>(ModeTools->GetToolkitHost()) : nullptr;
361 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = CVDScene.Pin();
363 Если (MainTabToolkitHost && ScenePtr)
365   Объявляет — auto DrawComponentHUDVisualization = [&View, &Canvas, &InViewport](const UActorComponent* Component, const TSharedRef<FComponentVisualizer>& InVisualizer) { InVisualizer->DrawVisualizationHUD(Component, &InViewport, &View, &Canvas); };
370   Вызывает ExecuteVisualizationCallback(MainTabToolkitHost.ToSharedRef(), ScenePtr.ToSharedRef(), DrawComponentHUDVisualization)
```

<a id="sym-119592"></a>

## FChaosVDPlaybackViewportClient::DrawCanvas::__anon43f050ad0302

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportClient.cpp, строка 366 · function

```
FChaosVDPlaybackViewportClient::DrawCanvas::__anon43f050ad0302(const UActorComponent* Component, const TSharedRef<FComponentVisualizer>& InVisualizer)
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — [&View, &Canvas, &InViewport]
367 Вызывает InVisualizer->DrawVisualizationHUD(Component, &InViewport, &View, &Canvas)
```

<a id="sym-119593"></a>

## FChaosVDPlaybackViewportTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportTab.cpp, строка 15 · function

```
TSharedRef<SDockTab> FChaosVDPlaybackViewportTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 15–40

```
17 Объявляет — TSharedRef<SDockTab> ViewportTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("ViewportTabLabel", "Playback Viewport")) .ToolTipText(LOCTEXT("ViewportTabToolTip", "Contains the viewport where the recorded physics scene will be rendered"));
23 Если (TSharedPtr<SChaosVDMainTab> MainTabPtr = OwningTabWidget.Pin())
25   Вызывает ViewportTab->SetContent ( SAssignNew(PlaybackViewportWidget, SChaosVDPlaybackViewport, GetChaosVDScene(), MainTabPtr->GetChaosVDEngineInstance()->GetPlaybackController(), MainTabPtr->GetEditorModeManager().AsShared()) )
30 Иначе
32   Вызывает ViewportTab->SetContent(GenerateErrorWidget())
35 Вызывает ViewportTab->SetTabIcon(FChaosVDStyle::Get().GetBrush("ChaosVisualDebugger"))
37 Вызывает HandleTabSpawned(ViewportTab)
39 Возвращает ViewportTab
```

<a id="sym-119594"></a>

## FChaosVDPlaybackViewportTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportTab.cpp, строка 42 · function

```
void FChaosVDPlaybackViewportTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

AST · строки 42–47

```
44 Вызывает FChaosVDTabSpawnerBase::HandleTabClosed(InTabClosed)
46 Вызывает PlaybackViewportWidget.Reset()
```

<a id="sym-119595"></a>

## FChaosVDPlaybackViewportTab::FChaosVDPlaybackViewportTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportTab.h, строка 17 · function

```
FChaosVDPlaybackViewportTab::FChaosVDPlaybackViewportTab(const FName & InTabID,TSharedPtr<FTabManager> InTabManager,TWeakPtr<SChaosVDMainTab> InOwningTabWidget)
```

AST · строки 17–19

```
17 Инициализирует — : FChaosVDTabSpawnerBase(InTabID, InTabManager, InOwningTabWidget)
18 Пустое тело функции.
```

<a id="sym-119596"></a>

## FChaosVDPlaybackViewportTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportTab.h, строка 21 · prototype

```
TSharedRef<SDockTab> FChaosVDPlaybackViewportTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0120.md#sym-119593)

<a id="sym-119597"></a>

## FChaosVDPlaybackViewportTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportTab.h, строка 23 · prototype

```
void FChaosVDPlaybackViewportTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

[Разбор связанной реализации](symbols-0120.md#sym-119594)

<a id="sym-119598"></a>

## FChaosVDPlaybackViewportTab::GetPlaybackViewportWidget

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDPlaybackViewportTab.h, строка 25 · function

```
TWeakPtr<SChaosVDPlaybackViewport> FChaosVDPlaybackViewportTab::GetPlaybackViewportWidget()
```

AST · строки 25–25

```
25 Возвращает PlaybackViewportWidget
```

<a id="sym-119599"></a>

## FChaosVDRecordedLogTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDRecordedLogTab.cpp, строка 15 · function

```
TSharedRef<SDockTab> FChaosVDRecordedLogTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 15–42

```
17 Объявляет — TSharedRef<SDockTab> RecordedLogTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("RecordedOutputLogTabLabel", "Recorded Output Log"));
22 Если (const TSharedPtr<SChaosVDMainTab> MainTabPtr = OwningTabWidget.Pin())
24   Вызывает RecordedLogTab->SetContent ( SNew(SChaosVDRecordedLogInstances, RecordedLogTab, MainTabPtr->GetChaosVDEngineInstance()) )
29 Иначе
31   Вызывает RecordedLogTab->SetContent ( GenerateErrorWidget() )
37 Вызывает RecordedLogTab->SetTabIcon(FChaosVDStyle::Get().GetBrush("TabIconOutputLog"))
39 Вызывает HandleTabSpawned(RecordedLogTab)
41 Возвращает RecordedLogTab
```

<a id="sym-119600"></a>

## FChaosVDRecordedLogTab::FChaosVDRecordedLogTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDRecordedLogTab.h, строка 17 · function

```
FChaosVDRecordedLogTab::FChaosVDRecordedLogTab(const FName & InTabID,TSharedPtr<FTabManager> InTabManager,TWeakPtr<SChaosVDMainTab> InOwningTabWidget)
```

AST · строки 17–19

```
17 Инициализирует — : FChaosVDTabSpawnerBase(InTabID, InTabManager, InOwningTabWidget)
18 Пустое тело функции.
```

<a id="sym-119601"></a>

## FChaosVDRecordedLogTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDRecordedLogTab.h, строка 21 · prototype

```
TSharedRef<SDockTab> FChaosVDRecordedLogTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0120.md#sym-119599)

<a id="sym-119602"></a>

## FChaosVDScene::FChaosVDScene

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 45 · prototype

```
FChaosVDScene::FChaosVDScene()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-119603"></a>

## FChaosVDScene::~FChaosVDScene

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 47 · prototype

```
FChaosVDScene::~FChaosVDScene()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-119604"></a>

## FChaosVDScene::Initialize

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 58 · function

```
void FChaosVDScene::Initialize()
```

AST · строки 58–89

```
60 Если (!ensure(!bIsInitialized))
62   Завершает вызов без значения
65 Вызывает InitializeSelectionSets()
67 Записывает в StreamableManager значение MakeShared<FStreamableManager>()
69 Если (UChaosVDCoreSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCoreSettings>())
73   Вызывает StreamableManager->RequestSyncLoad(Settings->QueryOnlyMeshesMaterial.ToSoftObjectPath())
74   Вызывает StreamableManager->RequestSyncLoad(Settings->SimOnlyMeshesMaterial.ToSoftObjectPath())
75   Вызывает StreamableManager->RequestSyncLoad(Settings->InstancedMeshesMaterial.ToSoftObjectPath())
76   Вызывает StreamableManager->RequestSyncLoad(Settings->InstancedMeshesQueryOnlyMaterial.ToSoftObjectPath())
77   Вызывает StreamableManager->RequestSyncLoad(Settings->AmbientCubeMapTexture.ToSoftObjectPath())
78   Вызывает StreamableManager->RequestSyncLoad(Settings->BoxMesh.ToSoftObjectPath())
79   Вызывает StreamableManager->RequestSyncLoad(Settings->SphereMesh.ToSoftObjectPath())
82 Записывает в PhysicsVDWorld значение CreatePhysicsVDWorld()
84 Записывает в GeometryGenerator значение MakeShared<FChaosVDGeometryBuilder>()
86 Вызывает GeometryGenerator->Initialize(AsWeak())
88 Записывает в bIsInitialized значение true
```

<a id="sym-119605"></a>

## FChaosVDScene::PerformGarbageCollection

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 91 · function

```
void FChaosVDScene::PerformGarbageCollection()
```

AST · строки 91–99

```
93 Объявляет — FScopedSlowTask CollectingGarbageSlowTask(1, LOCTEXT("CollectingGarbageDataMessage", "Collecting Garbage ..."));
94 Вызывает CollectingGarbageSlowTask.MakeDialog()
96 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
98 Вызывает CollectingGarbageSlowTask.EnterProgressFrame()
```

<a id="sym-119606"></a>

## FChaosVDScene::DeInitialize

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 101 · function

```
void FChaosVDScene::DeInitialize()
```

AST · строки 101–132

```
103 Объявляет — constexpr float AmountOfWork = 1.0f;
104 Объявляет — FScopedSlowTask ClosingSceneSlowTask(AmountOfWork, LOCTEXT("ClosingSceneMessage", "Closing Scene ..."));
105 Вызывает ClosingSceneSlowTask.MakeDialog()
107 Если (!ensure(bIsInitialized))
109   Завершает вызов без значения
112 Вызывает CleanUpScene()
114 Вызывает DeInitializeSelectionSets()
116 Вызывает GeometryGenerator.Reset()
118 Если (PhysicsVDWorld)
120   Вызывает PhysicsVDWorld->RemoveOnActorDestroyedHandler(ActorDestroyedHandle)
122   Вызывает PhysicsVDWorld->DestroyWorld(true)
123   Вызывает GEngine->DestroyWorldContext(PhysicsVDWorld)
125   Вызывает PhysicsVDWorld->MarkAsGarbage()
126   Записывает в PhysicsVDWorld значение nullptr
129 Вызывает PerformGarbageCollection()
131 Записывает в bIsInitialized значение false
```

<a id="sym-119607"></a>

## FChaosVDScene::AddReferencedObjects

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 134 · function

```
void FChaosVDScene::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 134–142

```
136 Вызывает Collector.AddReferencedObject(PhysicsVDWorld)
137 Вызывает Collector.AddReferencedObject(SelectionSet)
138 Вызывает Collector.AddReferencedObject(ObjectSelection)
139 Вызывает Collector.AddReferencedObject(ActorSelection)
140 Вызывает Collector.AddReferencedObject(ComponentSelection)
141 Вызывает Collector.AddStableReferenceArray(&AvailableDataContainerActors)
```

<a id="sym-119608"></a>

## FChaosVDScene::UpdateFromRecordedSolverStageData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 144 · function

```
void FChaosVDScene::UpdateFromRecordedSolverStageData(const int32 SolverID,const FChaosVDFrameStageData & InRecordedStepData,const FChaosVDSolverFrameData & InFrameData)
```

AST · строки 144–166

```
146 Объявляет — AChaosVDSolverInfoActor* SolverSceneData = nullptr;
147 Если (AChaosVDSolverInfoActor** SolverSceneDataPtrPtr = SolverDataContainerBySolverID.Find(SolverID))
149   Записывает в SolverSceneData значение *SolverSceneDataPtrPtr
151 Иначе
153   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Attempted to playback a solver frame from an invalid solver container", ANSI_TO_TCHAR(__FUNCTION__))
156 Если (!SolverSceneData)
158   Завершает вызов без значения
161 Вызывает SolverSceneData->SetSimulationTransform(InFrameData.SimulationTransform)
163 Вызывает SolverSceneData->UpdateFromNewSolverStageData(InFrameData, InRecordedStepData)
165 Записывает в bPendingUpdateRequest значение true
```

<a id="sym-119609"></a>

## FChaosVDScene::AddFromCVDWorldTagToActor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 168 · function

```
void FChaosVDScene::AddFromCVDWorldTagToActor(AActor * Actor)
```

AST · строки 168–185

```
170 Объявляет — using namespace UE::Editor::DataStorage;
172 Если (const ICompatibilityProvider* Compatibility = GetDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
174   Объявляет — RowHandle Row = Compatibility->FindRowWithCompatibleObject(Actor);
175   Если (Row != InvalidRowHandle)
177     Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
179       Вызывает DataStorage->AddColumn<FTypedElementFromCVDWorldTag>(Row)
180       Вызывает DataStorage->AddColumn<FChaosVDActiveObjectTag>(Row)
181       Вызывает DataStorage->AddColumn<FTypedElementSyncFromWorldTag>(Row)
```

<a id="sym-119610"></a>

## FChaosVDScene::SetLoadedRecording

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 187 · function

```
void FChaosVDScene::SetLoadedRecording(const TSharedPtr<FChaosVDRecording> & NewRecordingInstance)
```

AST · строки 187–205

```
189 Если (LoadedRecording != NewRecordingInstance)
191   Если (LoadedRecording)
193     Объявляет — FWriteScopeLock RecordingWriteLock(LoadedRecording->GetRecordingDataLock());
194     Вызывает LoadedRecording->OnGeometryDataLoaded().RemoveAll(GeometryGenerator.Get())
197   Записывает в LoadedRecording значение NewRecordingInstance
199   Если (GeometryGenerator)
201     Объявляет — FWriteScopeLock RecordingWriteLock(LoadedRecording->GetRecordingDataLock());
202     Вызывает LoadedRecording->OnGeometryDataLoaded().AddSP(GeometryGenerator.ToSharedRef(), &FChaosVDGeometryBuilder::HandleNewGeometryData)
```

<a id="sym-119611"></a>

## FChaosVDScene::GetMeshComponentsContainerActor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 207 · function

```
AActor * FChaosVDScene::GetMeshComponentsContainerActor() const
```

AST · строки 207–210

```
209 Возвращает MeshComponentContainerActor
```

<a id="sym-119612"></a>

## FChaosVDScene::GetOrCreateSolverInfoActor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 212 · function

```
AChaosVDSolverInfoActor * FChaosVDScene::GetOrCreateSolverInfoActor(int32 SolverID)
```

AST · строки 212–243

```
214 Если (AChaosVDSolverInfoActor** SolverInfoActorPtrPtr = SolverDataContainerBySolverID.Find(SolverID))
216   Возвращает *SolverInfoActorPtrPtr
219 Объявляет — AChaosVDSolverInfoActor* SolverDataInfo = PhysicsVDWorld->SpawnActor<AChaosVDSolverInfoActor>();
220 Вызывает check(SolverDataInfo)
222 Объявляет — FName SolverName = LoadedRecording->GetSolverFName_AssumedLocked(SolverID);
223 Объявляет — FString NameAsString = SolverName.ToString();
224 Объявляет — const bool bIsServer = NameAsString.Contains(TEXT("Server"));
226 Объявляет — const FStringFormatOrderedArguments Args {NameAsString, FString::FromInt(SolverID)};
227 Объявляет — const FName FolderPath = *FString::Format(TEXT("Solver {0} | ID {1}"), Args);
229 Вызывает SolverDataInfo->SetFolderPath(FolderPath)
230 Вызывает SolverDataInfo->SetSolverName(SolverName)
231 Вызывает SolverDataInfo->SetIsServer(bIsServer)
232 Вызывает SolverDataInfo->SetSolverID(SolverID)
233 Вызывает SolverDataInfo->SetScene(AsWeak())
235 Вызывает SolverDataContainerBySolverID.Add(SolverID, SolverDataInfo)
236 Вызывает AvailableDataContainerActors.Add(SolverDataInfo)
238 Вызывает AddFromCVDWorldTagToActor(SolverDataInfo)
240 Вызывает SolverInfoActorCreatedDelegate.Broadcast(SolverDataInfo)
242 Возвращает SolverDataInfo
```

<a id="sym-119613"></a>

## FChaosVDScene::GetOrCreateGameFrameInfoActor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 245 · function

```
AChaosVDGameFrameInfoActor * FChaosVDScene::GetOrCreateGameFrameInfoActor()
```

AST · строки 245–258

```
247 Если (!GameFrameDataInfoActor)
249   Объявляет — const FName FolderPath("ChaosVisualDebugger/GameFrameData");
251   Записывает в GameFrameDataInfoActor значение PhysicsVDWorld->SpawnActor<AChaosVDGameFrameInfoActor>()
252   Вызывает GameFrameDataInfoActor->SetFolderPath(FolderPath)
253   Вызывает GameFrameDataInfoActor->SetScene(AsWeak())
254   Вызывает AvailableDataContainerActors.Add(GameFrameDataInfoActor)
257 Возвращает GameFrameDataInfoActor
```

<a id="sym-119614"></a>

## FChaosVDScene::HandleEnterNewGameFrame

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 260 · function

```
void FChaosVDScene::HandleEnterNewGameFrame(int32 FrameNumber,const TArray<int32,TInlineAllocator<16>> & AvailableSolversIds,const FChaosVDGameFrameData & InNewGameFrameData,TArray<int32,TInlineAllocator<16>> & OutRemovedSolversIds)
```

AST · строки 260–314

```
268 Объявляет — TSet<int32> AvailableSolversSet;
269 Вызывает AvailableSolversSet.Reserve(AvailableSolversIds.Num())
271 Перебор — for (int32 SolverID : AvailableSolversIds)
273   Вызывает AvailableSolversSet.Add(SolverID)
275   Объявляет — AChaosVDSolverInfoActor* SolverInfoActor = GetOrCreateSolverInfoActor(SolverID);
276   Если (!ensure(SolverInfoActor))
278     Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%s] Failed to create solver data actor for id [%d]", __func__, SolverID)
282 Объявляет — int32 AmountRemoved = 0;
284 Цикл — for (TMap<int32, AChaosVDSolverInfoActor*>::TIterator RemoveIterator = SolverDataContainerBySolverID.CreateIterator(); RemoveIterator; ++RemoveIterator)
286   Если (!AvailableSolversSet.Contains(RemoveIterator.Key()))
288     Вызывает UE_LOGF(LogChaosVDEditor, Log, "[%ls] Removing Solver [%d] as it is no longer present in the recording", ANSI_TO_TCHAR(__FUNCTION__), RemoveIterator.Key())
290     Если (AChaosVDSolverInfoActor* SolverInfoActor = RemoveIterator.Value())
292       Вызывает AvailableDataContainerActors.Remove(SolverInfoActor)
293       Вызывает PhysicsVDWorld->DestroyActor(SolverInfoActor)
296     Вызывает OutRemovedSolversIds.Add(RemoveIterator.Key())
298     Вызывает RemoveIterator.RemoveCurrent()
299     Операция — AmountRemoved++
303 Если (AmountRemoved > 0)
305   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
308 Если (AChaosVDGameFrameInfoActor* GameFrameDataContainer = GetOrCreateGameFrameInfoActor())
310   Вызывает GameFrameDataContainer->UpdateFromNewGameFrameData(InNewGameFrameData)
313 Записывает в bPendingUpdateRequest значение true
```

<a id="sym-119615"></a>

## FChaosVDScene::HandleEnterNewSolverFrame

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 316 · function

```
void FChaosVDScene::HandleEnterNewSolverFrame(int32 FrameNumber,const FChaosVDSolverFrameData & InFrameData)
```

AST · строки 316–328

```
318 Если (AChaosVDSolverInfoActor** SolverDataInfoContainerPtrPtr = SolverDataContainerBySolverID.Find(InFrameData.SolverID))
320   Объявляет — AChaosVDSolverInfoActor* SolverDataInfoContainerPtr = *SolverDataInfoContainerPtrPtr;
321   Если (SolverDataInfoContainerPtrPtr)
323     Вызывает SolverDataInfoContainerPtr->UpdateFromNewSolverFrameData(InFrameData)
327 Записывает в bPendingUpdateRequest значение true
```

<a id="sym-119616"></a>

## FChaosVDScene::CleanUpScene

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 330 · function

```
void FChaosVDScene::CleanUpScene(EChaosVDSceneCleanUpOptions Options)
```

AST · строки 330–383

```
333 Вызывает ensure(AvailableDataContainerActors.Num() >= SolverDataContainerBySolverID.Num())
335 Если (AvailableDataContainerActors.Num() > 0)
337   Объявляет — constexpr float AmountOfWork = 1.0f;
338   Объявляет — const float PercentagePerElement = 1.0f / static_cast<float>(AvailableDataContainerActors.Num());
340   Объявляет — FScopedSlowTask CleaningSceneSlowTask(AmountOfWork, LOCTEXT("CleaningupSceneSolverMessage", "Clearing Solver Data ..."));
341   Вызывает CleaningSceneSlowTask.MakeDialog()
343   Вызывает ClearSelectionAndNotify()
345   Если (PhysicsVDWorld)
347     Перебор — for (TObjectPtr<AChaosVDDataContainerBaseActor>& DataContainerActor : AvailableDataContainerActors)
349       Если (DataContainerActor)
351         Вызывает PhysicsVDWorld->DestroyActor(DataContainerActor.Get())
354       Вызывает CleaningSceneSlowTask.EnterProgressFrame(PercentagePerElement)
358   Вызывает AvailableDataContainerActors.Reset()
359   Вызывает SolverDataContainerBySolverID.Reset()
360   Записывает в GameFrameDataInfoActor значение nullptr
363 Если (Chaos::VisualDebugger::Cvars:: bReInitializeGeometryBuilderOnCleanup && EnumHasAnyFlags(Options, EChaosVDSceneCleanUpOptions::ReInitializeGeometryBuilder))
365   Если (AChaosVDGeometryContainer* AsGeometryContainer = Cast<AChaosVDGeometryContainer>(MeshComponentContainerActor))
367     Вызывает AsGeometryContainer->CleanUp()
370   Вызывает GeometryGenerator->DeInitialize()
371   Вызывает GeometryGenerator.Reset()
373   Записывает в GeometryGenerator значение MakeShared<FChaosVDGeometryBuilder>()
374   Вызывает GeometryGenerator->Initialize(AsWeak())
377 Если (EnumHasAnyFlags(Options, EChaosVDSceneCleanUpOptions::CollectGarbage))
379   Вызывает PerformGarbageCollection()
382 Вызывает Chaos::VD::TypedElementDataUtil::CleanUpTypedElementStore()
```

<a id="sym-119617"></a>

## FChaosVDScene::GetUpdatedGeometry

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 385 · function

```
Chaos::FConstImplicitObjectPtr FChaosVDScene::GetUpdatedGeometry(int32 GeometryID) const
```

AST · строки 385–400

```
387 Если (ensure(LoadedRecording.IsValid()))
389   Если (const Chaos::FConstImplicitObjectPtr* Geometry = LoadedRecording->GetGeometryMap().Find(GeometryID))
391     Возвращает *Geometry
393   Иначе
395     Вызывает UE_LOGF(LogChaosVDEditor, Warning, "Geometry for key [%d] is not loaded in the recording yet", GeometryID)
399 Возвращает nullptr
```

<a id="sym-119618"></a>

## FChaosVDScene::UnpackGeometry

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 402 · function

```
const Chaos::FImplicitObject * FChaosVDScene::UnpackGeometry(const Chaos::FImplicitObject * InImplicitObject,Chaos::FRigidTransform3 & InOutTransform) const
```

Возвращает результат GeometryGenerator->UnpackImplicitObject с аргументами InImplicitObject, InOutTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает GeometryGenerator->UnpackImplicitObject(InImplicitObject, InOutTransform)
```

<a id="sym-119619"></a>

## FChaosVDScene::DoesGeometryNeedUnpacking

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 407 · function

```
bool FChaosVDScene::DoesGeometryNeedUnpacking(const Chaos::FImplicitObject * InImplicitObject) const
```

Возвращает результат GeometryGenerator->ImplicitObjectNeedsUnpacking с аргументами InImplicitObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает GeometryGenerator->ImplicitObjectNeedsUnpacking(InImplicitObject)
```

<a id="sym-119620"></a>

## FChaosVDScene::GetParticleInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 412 · function

```
TSharedPtr<FChaosVDSceneParticle> FChaosVDScene::GetParticleInstance(int32 SolverID,int32 ParticleID)
```

AST · строки 412–420

```
414 Если (AChaosVDSolverInfoActor** SolverDataInfo = SolverDataContainerBySolverID.Find(SolverID))
416   Возвращает (*SolverDataInfo)->GetParticleInstance(ParticleID)
419 Возвращает nullptr
```

<a id="sym-119621"></a>

## FChaosVDScene::GetSolverInfoActor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 422 · function

```
AChaosVDSolverInfoActor * FChaosVDScene::GetSolverInfoActor(int32 SolverID)
```

AST · строки 422–430

```
424 Если (AChaosVDSolverInfoActor** SolverDataInfo = SolverDataContainerBySolverID.Find(SolverID))
426   Возвращает *SolverDataInfo
429 Возвращает nullptr
```

<a id="sym-119622"></a>

## FChaosVDScene::CreateBaseLights

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 432 · function

```
void FChaosVDScene::CreateBaseLights(UWorld * TargetWorld)
```

AST · строки 432–485

```
434 Если (!TargetWorld)
436   Завершает вызов без значения
439 Объявляет — const FName LightingFolderPath("ChaosVisualDebugger/Lighting");
441 Объявляет — const FVector SpawnPosition(0.0, 0.0, 2000.0);
443 Если (const UChaosVDCoreSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCoreSettings>())
445   Если (ADirectionalLight* DirectionalLightActor = TargetWorld->SpawnActor<ADirectionalLight>())
447     Вызывает DirectionalLightActor->SetCastShadows(false)
448     Вызывает DirectionalLightActor->SetMobility(EComponentMobility::Movable)
449     Вызывает DirectionalLightActor->SetActorLocation(SpawnPosition)
451     Вызывает DirectionalLightActor->SetBrightness(4.0f)
453     Вызывает DirectionalLightActor->SetFolderPath(LightingFolderPath)
455     Объявляет — TSubclassOf<AActor> SkySphereClass = Settings->SkySphereActorClass.TryLoadClass<AActor>();
456     Записывает в SkySphere значение TargetWorld->SpawnActor(SkySphereClass.Get())
457     Если (SkySphere)
459       Вызывает SkySphere->SetActorLocation(SpawnPosition)
460       Вызывает SkySphere->SetFolderPath(LightingFolderPath)
462       Если (SkySphere->Implements<UChaosVDSkySphereInterface>())
464         Объявляет — FEditorScriptExecutionGuard AllowEditorScriptGuard;
465         Вызывает IChaosVDSkySphereInterface::Execute_SetDirectionalLightSource(SkySphere, DirectionalLightActor)
470       Объявляет — const TSet<UActorComponent*>& Components = SkySphere->GetComponents();
471       Перебор — for (UActorComponent* Component : Components)
473         Если (UStaticMeshComponent* AsStaticMeshComponent = Cast<UStaticMeshComponent>(Component))
475           Записывает в AsStaticMeshComponent->bOverrideWireframeColor значение true
476           Записывает в AsStaticMeshComponent->WireframeColorOverride значение FColor::Black
480       Вызывает AddFromCVDWorldTagToActor(SkySphere)
481       Вызывает AddFromCVDWorldTagToActor(DirectionalLightActor)
```

<a id="sym-119623"></a>

## FChaosVDScene::CreatePostProcessingVolumes

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 487 · function

```
void FChaosVDScene::CreatePostProcessingVolumes(UWorld * TargetWorld)
```

AST · строки 487–513

```
489 Объявляет — const FName LightingFolderPath("ChaosVisualDebugger/Lighting");
491 Если (const UChaosVDCoreSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCoreSettings>())
493   Объявляет — APostProcessVolume* PostProcessingVolume = TargetWorld->SpawnActor<APostProcessVolume>();
494   Если (ensure(PostProcessingVolume))
496     Вызывает PostProcessingVolume->SetFolderPath(LightingFolderPath)
497     Записывает в PostProcessingVolume->Settings.bOverride_AmbientCubemapIntensity значение true
498     Записывает в PostProcessingVolume->Settings.AmbientCubemapIntensity значение 0.3f
499     Записывает в PostProcessingVolume->bUnbound значение true
500     Записывает в PostProcessingVolume->bEnabled значение true
502     Объявляет — UTextureCube* AmbientCubemap = Settings->AmbientCubeMapTexture.Get();
503     Если (ensure(AmbientCubemap))
505       Записывает в PostProcessingVolume->Settings.AmbientCubemap значение AmbientCubemap
508     Вызывает PostProcessingVolume->MarkComponentsRenderStateDirty()
510     Вызывает AddFromCVDWorldTagToActor(PostProcessingVolume)
```

<a id="sym-119624"></a>

## FChaosVDScene::CreateMeshComponentsContainer

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 515 · function

```
AActor * FChaosVDScene::CreateMeshComponentsContainer(UWorld * TargetWorld)
```

AST · строки 515–524

```
517 Объявляет — const FName GeometryFolderPath("ChaosVisualDebugger/GeneratedMeshComponents");
519 Записывает в MeshComponentContainerActor значение TargetWorld->SpawnActor<AChaosVDGeometryContainer>()
520 Вызывает MeshComponentContainerActor->SetFolderPath(GeometryFolderPath)
521 Вызывает MeshComponentContainerActor->SetScene(AsWeak())
523 Возвращает MeshComponentContainerActor
```

<a id="sym-119625"></a>

## FChaosVDScene::CreatePhysicsVDWorld

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 526 · function

```
UWorld * FChaosVDScene::CreatePhysicsVDWorld()
```

AST · строки 526–558

```
528 Объявляет — const FName UniqueWorldName = FName(FGuid::NewGuid().ToString());
529 Объявляет — UWorld* NewWorld = NewObject<UWorld>( GetTransientPackage(), UniqueWorldName );
531 Записывает в NewWorld->WorldType значение EWorldType::EditorPreview
533 Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext( NewWorld->WorldType );
534 Вызывает WorldContext.SetCurrentWorld(NewWorld)
536 Вызывает NewWorld->InitializeNewWorld( UWorld::InitializationValues() .AllowAudioPlayback( false ) .CreatePhysicsScene( false ) .RequiresHitProxies( true ) .CreateNavigation( false ) .CreateAISystem( false ) .ShouldSimulatePhysics( false ) .SetTransactional( false ) )
546 Если (ULevel* Level = NewWorld->GetCurrentLevel())
548   Вызывает Level->SetUseActorFolders(true)
551 Вызывает CreateBaseLights(NewWorld)
552 Вызывает CreateMeshComponentsContainer(NewWorld)
553 Вызывает CreatePostProcessingVolumes(NewWorld)
555 Записывает в ActorDestroyedHandle значение NewWorld->AddOnActorDestroyedHandler(FOnActorDestroyed::FDelegate::CreateRaw(this, &FChaosVDScene::HandleActorDestroyed))
557 Возвращает NewWorld
```

<a id="sym-119626"></a>

## FChaosVDScene::GetSelectedElementHandles

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 560 · function

```
TArray<FTypedElementHandle> FChaosVDScene::GetSelectedElementHandles()
```

AST · строки 560–563

```
562 Возвращает GetElementSelectionSet()->GetSelectedElementHandles(UChaosVDSelectionInterface::StaticClass())
```

<a id="sym-119627"></a>

## FChaosVDScene::GetSelectionHandleForObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 565 · function

```
FTypedElementHandle FChaosVDScene::GetSelectionHandleForObject(const UObject * Object) const
```

AST · строки 565–582

```
567 Объявляет — FTypedElementHandle Handle;
568 Если (const AActor* Actor = Cast<AActor>(Object))
570   Записывает в Handle значение UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor)
572 Иначе
572   Если (const UActorComponent* Component = Cast<UActorComponent>(Object))
574     Записывает в Handle значение UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component)
576   Иначе
578     Записывает в Handle значение UEngineElementsLibrary::AcquireEditorObjectElementHandle(Object)
581 Возвращает Handle
```

<a id="sym-119628"></a>

## FChaosVDScene::UpdateSelectionProxiesForActors

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 584 · function

```
void FChaosVDScene::UpdateSelectionProxiesForActors(TArrayView<AActor * > SelectedActors)
```

AST · строки 584–593

```
586 Перебор — for (AActor* SelectedActor : SelectedActors)
588   Если (SelectedActor)
590     Вызывает SelectedActor->PushSelectionToProxies()
```

<a id="sym-119629"></a>

## FChaosVDScene::GetTEDSSelectionSetName

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 595 · function

```
FName FChaosVDScene::GetTEDSSelectionSetName()
```

AST · строки 595–598

```
597 Возвращает TEDSSelectionSetName
```

<a id="sym-119630"></a>

## FChaosVDScene::HandleDeSelectElement

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 600 · function

```
void FChaosVDScene::HandleDeSelectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 600–610

```
602 Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
603 Если (FChaosVDSceneParticle* Particle = GetStructDataFromTypedElementHandle<FChaosVDSceneParticle>(InElementSelectionHandle))
605   Если (Particle)
607     Вызывает Particle->HandleDeSelected()
```

<a id="sym-119631"></a>

## FChaosVDScene::HandleSelectElement

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 612 · function

```
void FChaosVDScene::HandleSelectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 612–622

```
614 Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
615 Если (FChaosVDSceneParticle* Particle = GetStructDataFromTypedElementHandle<FChaosVDSceneParticle>(InElementSelectionHandle))
617   Если (Particle)
619     Вызывает Particle->HandleSelected()
```

<a id="sym-119632"></a>

## FChaosVDScene::ClearSelectionAndNotify

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 624 · function

```
void FChaosVDScene::ClearSelectionAndNotify()
```

AST · строки 624–633

```
626 Если (!SelectionSet)
628   Завершает вызов без значения
631 Вызывает SelectionSet->ClearSelection(FTypedElementSelectionOptions())
632 Вызывает SelectionSet->NotifyPendingChanges()
```

<a id="sym-119633"></a>

## FChaosVDScene::RequestUpdate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 635 · function

```
void FChaosVDScene::RequestUpdate()
```

Выполняет присваивание bPendingUpdateRequest из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 635–638

```
637 Записывает в bPendingUpdateRequest значение true
```

<a id="sym-119634"></a>

## FChaosVDScene::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 640 · function

```
bool FChaosVDScene::Tick(float DeltaTime)
```

AST · строки 640–649

```
642 Если (bPendingUpdateRequest)
644   Вызывает OnSceneUpdated().Broadcast()
645   Записывает в bPendingUpdateRequest значение false
648 Возвращает true
```

<a id="sym-119635"></a>

## FChaosVDScene::UpdateWorldStreamingLocation

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 651 · function

```
void FChaosVDScene::UpdateWorldStreamingLocation(const FVector & InLocation)
```

AST · строки 651–661

```
653 Записывает в WorldStreamingLocation значение InLocation
654 Перебор — for (TObjectPtr<AChaosVDDataContainerBaseActor>& DataContainerActor : AvailableDataContainerActors)
656   Если (DataContainerActor)
658     Вызывает DataContainerActor->HandleWorldStreamingLocationUpdated(WorldStreamingLocation)
```

<a id="sym-119636"></a>

## FChaosVDScene::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 663 · function

```
void FChaosVDScene::AppendSceneCompositionTestData(FChaosVDPlaybackEngineSnapshot & OutStateTestData)
```

AST · строки 663–672

```
665 Перебор — for (TObjectPtr<AChaosVDDataContainerBaseActor>& DataContainerActor : AvailableDataContainerActors)
667   Если (DataContainerActor)
669     Вызывает DataContainerActor->AppendSceneCompositionTestData(OutStateTestData.SceneComposition)
```

<a id="sym-119637"></a>

## FChaosVDScene::InitializeSelectionSets

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 674 · function

```
void FChaosVDScene::InitializeSelectionSets()
```

AST · строки 674–703

```
676 Записывает в SelectionSet значение NewObject<UTypedElementSelectionSet>(GetTransientPackage(), NAME_None, RF_Transactional)
678 Записывает в TEDSSelectionSetName значение FName(FString::Printf(TEXT("CVDSelectionSet%p"), SelectionSet.Get()))
679 Вызывает SelectionSet->SetNameForTedsIntegration(TEDSSelectionSetName)
681 Вызывает SelectionSet->AddToRoot()
683 Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
685 Вызывает SelectionSet->RegisterInterfaceCustomizationByTypeName(NAME_Actor, MakeUnique<FChaosVDSelectionCustomization>(AsShared()))
686 Вызывает SelectionSet->RegisterInterfaceCustomizationByTypeName(NAME_CVD_StructDataElement, MakeUnique<FChaosVDSelectionCustomization>(AsShared()))
687 Вызывает SelectionSet->RegisterInterfaceCustomizationByTypeName(NAME_Components, MakeUnique<FChaosVDSelectionCustomization>(AsShared()))
688 Вызывает SelectionSet->RegisterInterfaceCustomizationByTypeName(NAME_Object, MakeUnique<FChaosVDSelectionCustomization>(AsShared()))
690 Объявляет — FString ActorSelectionObjectName = FString::Printf(TEXT("CVDSelectedActors-%s"), *FGuid::NewGuid().ToString());
691 Записывает в ActorSelection значение USelection::CreateActorSelection(GetTransientPackage(), *ActorSelectionObjectName, RF_Transactional)
692 Вызывает ActorSelection->SetElementSelectionSet(SelectionSet)
694 Объявляет — FString ComponentSelectionObjectName = FString::Printf(TEXT("CVDSelectedComponents-%s"), *FGuid::NewGuid().ToString());
695 Записывает в ComponentSelection значение USelection::CreateComponentSelection(GetTransientPackage(), *ComponentSelectionObjectName, RF_Transactional)
696 Вызывает ComponentSelection->SetElementSelectionSet(SelectionSet)
698 Объявляет — FString ObjectSelectionObjectName = FString::Printf(TEXT("CVDSelectedObjects-%s"), *FGuid::NewGuid().ToString());
699 Записывает в ObjectSelection значение USelection::CreateObjectSelection(GetTransientPackage(), *ObjectSelectionObjectName, RF_Transactional)
700 Вызывает ObjectSelection->SetElementSelectionSet(SelectionSet)
702 Записывает в SolverDataSelectionObject значение MakeShared<FChaosVDSolverDataSelection>()
```

<a id="sym-119638"></a>

## FChaosVDScene::DeInitializeSelectionSets

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 705 · function

```
void FChaosVDScene::DeInitializeSelectionSets()
```

AST · строки 705–713

```
707 Вызывает ActorSelection->SetElementSelectionSet(nullptr)
708 Вызывает ComponentSelection->SetElementSelectionSet(nullptr)
709 Вызывает ObjectSelection->SetElementSelectionSet(nullptr)
711 Вызывает SelectionSet->OnPreChange().RemoveAll(this)
712 Вызывает SelectionSet->OnChanged().RemoveAll(this)
```

<a id="sym-119639"></a>

## FChaosVDScene::HandleActorDestroyed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 715 · function

```
void FChaosVDScene::HandleActorDestroyed(AActor * ActorDestroyed)
```

AST · строки 715–721

```
717 Если (IsObjectSelected(ActorDestroyed))
719   Вызывает ClearSelectionAndNotify()
```

<a id="sym-119640"></a>

## FChaosVDScene::SetSelectedObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 723 · function

```
void FChaosVDScene::SetSelectedObject(UObject * SelectedObject)
```

AST · строки 723–748

```
725 Если (!SelectionSet)
727   Завершает вызов без значения
730 Если (!::IsValid(SelectedObject))
732   Вызывает ClearSelectionAndNotify()
733   Завершает вызов без значения
736 Если (IsObjectSelected(SelectedObject))
739   Завершает вызов без значения
742 Вызывает SelectionSet->ClearSelection(FTypedElementSelectionOptions())
744 Объявляет — TArray<FTypedElementHandle> NewEditorSelection = { GetSelectionHandleForObject(SelectedObject) };
746 Вызывает SelectionSet->SetSelection(NewEditorSelection, FTypedElementSelectionOptions())
747 Вызывает SelectionSet->NotifyPendingChanges()
```

<a id="sym-119641"></a>

## FChaosVDScene::SetSelected

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 750 · function

```
void FChaosVDScene::SetSelected(const FTypedElementHandle & InElementHandle)
```

AST · строки 750–769

```
752 Если (!SelectionSet)
754   Завершает вызов без значения
757 Если (SelectionSet->IsElementSelected(InElementHandle, FTypedElementIsSelectedOptions()))
760   Завершает вызов без значения
763 Вызывает SelectionSet->ClearSelection(FTypedElementSelectionOptions())
765 Объявляет — TArray<FTypedElementHandle> NewEditorSelection = { InElementHandle };
767 Вызывает SelectionSet->SetSelection(NewEditorSelection, FTypedElementSelectionOptions())
768 Вызывает SelectionSet->NotifyPendingChanges()
```

<a id="sym-119642"></a>

## FChaosVDScene::IsObjectSelected

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 771 · function

```
bool FChaosVDScene::IsObjectSelected(const UObject * Object)
```

AST · строки 771–784

```
773 Если (!SelectionSet)
775   Возвращает false
778 Если (!::IsValid(Object))
780   Возвращает false
783 Возвращает SelectionSet->IsElementSelected(GetSelectionHandleForObject(Object), FTypedElementIsSelectedOptions())
```

<a id="sym-119643"></a>

## FChaosVDScene::IsSelected

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDScene.cpp, строка 786 · function

```
bool FChaosVDScene::IsSelected(const FTypedElementHandle & InElementHandle) const
```

AST · строки 786–789

```
788 Возвращает SelectionSet->IsElementSelected(InElementHandle, FTypedElementIsSelectedOptions())
```

<a id="sym-119644"></a>

## FChaosVDSceneParticle::~FChaosVDSceneParticle

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 45 · function

```
FChaosVDSceneParticle::~FChaosVDSceneParticle()
```

AST · строки 45–60

```
47 Вызывает VisitGeometryInstances([](const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle) { if (IChaosVDGeometryComponent* AsGeometryComponent = Cast<IChaosVDGeometryComponent>(MeshDataHandle->GetMeshComponent())) { AsGeometryComponent->RemoveMeshInstance(MeshDataHandle); } })
55 Вызывает MeshDataHandles.Empty()
57 Вызывает SetIsActive(false)
59 Вызывает ParticleDestroyedDelegate.ExecuteIfBound()
```

<a id="sym-119645"></a>

## FChaosVDSceneParticle::~FChaosVDSceneParticle::__anoncb315ec90102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 48 · function

```
FChaosVDSceneParticle::~FChaosVDSceneParticle::__anoncb315ec90102(const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle)
```

Лямбда AST · строки 48–53

```
47 Захват лямбды — []
49 Если (IChaosVDGeometryComponent* AsGeometryComponent = Cast<IChaosVDGeometryComponent>(MeshDataHandle->GetMeshComponent()))
51   Вызывает AsGeometryComponent->RemoveMeshInstance(MeshDataHandle)
```

<a id="sym-119646"></a>

## FChaosVDSceneParticle::FChaosVDSceneParticle

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 62 · function

```
FChaosVDSceneParticle::FChaosVDSceneParticle()
```

AST · строки 62–69

```
64 Объявляет — static FString UnnamedParticle("UnnamedParticle");
65 Вызывает SetDisplayName(UnnamedParticle)
67 Объявляет — static FName DefaultIconName("RigidBodyIcon");
68 Вызывает SetIconName(DefaultIconName)
```

<a id="sym-119647"></a>

## FChaosVDSceneParticle::RemoveAllGeometry

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 71 · function

```
void FChaosVDSceneParticle::RemoveAllGeometry()
```

AST · строки 71–84

```
73 Вызывает VisitGeometryInstances([](const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle) { if (IChaosVDGeometryComponent* AsGeometryComponent = Cast<IChaosVDGeometryComponent>(MeshDataHandle->GetMeshComponent())) { AsGeometryComponent->RemoveMeshInstance(MeshDataHandle); } })
81 Вызывает MeshDataHandles.Reset()
83 Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Geometry)
```

<a id="sym-119648"></a>

## FChaosVDSceneParticle::RemoveAllGeometry::__anoncb315ec90202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 74 · function

```
FChaosVDSceneParticle::RemoveAllGeometry::__anoncb315ec90202(const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle)
```

Лямбда AST · строки 74–79

```
73 Захват лямбды — []
75 Если (IChaosVDGeometryComponent* AsGeometryComponent = Cast<IChaosVDGeometryComponent>(MeshDataHandle->GetMeshComponent()))
77   Вызывает AsGeometryComponent->RemoveMeshInstance(MeshDataHandle)
```

<a id="sym-119649"></a>

## FChaosVDSceneParticle::GetStreamingBounds

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 86 · function

```
FBox FChaosVDSceneParticle::GetStreamingBounds() const
```

AST · строки 86–95

```
88 Если (!CachedBounds.IsValid)
91   Вызывает ensure(!CurrentRootGeometry)
94 Возвращает CachedBounds
```

<a id="sym-119650"></a>

## FChaosVDSceneParticle::SyncStreamingState

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 97 · function

```
void FChaosVDSceneParticle::SyncStreamingState()
```

AST · строки 97–117

```
99 Если (StreamingState == EStreamingState::Visible)
101   Если (MeshDataHandles.IsEmpty())
103     Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::PreUpdatePass)
104     Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Geometry)
105     Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Coloring)
106     Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Visibility)
107     Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Transform)
108     Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::CollisionData)
110     Вызывает ProcessPendingParticleDataUpdates()
113 Иначе
113   Если (!MeshDataHandles.IsEmpty())
115     Вызывает RemoveAllGeometry()
```

<a id="sym-119651"></a>

## FChaosVDSceneParticle::GetStreamingID

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 119 · function

```
int32 FChaosVDSceneParticle::GetStreamingID() const
```

AST · строки 119–127

```
121 Если (ensure(ParticleDataPtr))
123   Возвращает ParticleDataPtr->ParticleIndex
126 Возвращает INDEX_NONE
```

<a id="sym-119652"></a>

## FChaosVDSceneParticle::UpdateParent

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 129 · function

```
void FChaosVDSceneParticle::UpdateParent(const TSharedPtr<FChaosVDParticleDataWrapper> & InRecordedData)
```

AST · строки 129–157

```
131 Если (TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
133   Объявляет — TSharedPtr<FChaosVDSceneParticle> ParentClusterParticle = InRecordedData->ParticleCluster.HasValidData() ? ScenePtr->GetParticleInstance(InRecordedData->SolverID, InRecordedData->ParticleCluster.ParentParticleID) : nullptr;
136   Если (ParentClusterParticle)
138     Вызывает SetParent(ParentClusterParticle)
140   Иначе
142     Объявляет — AChaosVDSolverInfoActor* SolverData = ScenePtr->GetSolverInfoActor(InRecordedData->SolverID);
143     Если (UChaosVDParticleDataComponent* ParticleDataComponent = SolverData ? SolverData->GetParticleDataComponent() : nullptr)
145       Вызывает SetParent(ParticleDataComponent->GetParticleContainerByType(InRecordedData->Type))
147     Иначе
149       Вызывает SetParent(nullptr)
154 Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::TEDS)
156 Вызывает EnumRemoveFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Parent)
```

<a id="sym-119653"></a>

## FChaosVDSceneParticle::PreUpdateFromRecordedParticleData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 159 · function

```
void FChaosVDSceneParticle::PreUpdateFromRecordedParticleData(const TSharedPtr<FChaosVDParticleDataWrapper> & InRecordedData,const Chaos::FRigidTransform3 & SimulationTransform)
```

AST · строки 159–268

```
161 Если (!ensure(InRecordedData.IsValid()))
163   Завершает вызов без значения
166 Если (!ParticleDataPtr || ParticleDataPtr->ParticleCluster.HasValidData() != InRecordedData->ParticleCluster.HasValidData() || ParticleDataPtr->ParticleCluster.ParentParticleID != InRecordedData->ParticleCluster.ParentParticleID || ParticleDataPtr->Type != InRecordedData->Type)
171   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Parent)
176 Записывает в CachedSimulationTransform значение SimulationTransform
178 Если (InRecordedData->ParticlePositionRotation.HasValidData())
180   Объявляет — const FVector TargetLocation = SimulationTransform.TransformPosition(InRecordedData->ParticlePositionRotation.MX);
181   Объявляет — const FVector CurrentLocation = SimulationTransform.TransformPosition(ParticleDataPtr && ParticleDataPtr->ParticlePositionRotation.HasValidData() ? ParticleDataPtr->ParticlePositionRotation.MX : FVector::ZeroVector);
183   Объявляет — const FQuat TargetRotation = SimulationTransform.GetRotation() * InRecordedData->ParticlePositionRotation.MR;
184   Объявляет — const FQuat CurrentRotation = SimulationTransform.GetRotation() * (ParticleDataPtr && ParticleDataPtr->ParticlePositionRotation.HasValidData() ? ParticleDataPtr->ParticlePositionRotation.MR : FQuat::Identity);
186   Вызывает PendingParticleTransform.SetLocation(TargetLocation)
187   Вызывает PendingParticleTransform.SetRotation(TargetRotation)
188   Вызывает PendingParticleTransform.SetScale3D(FVector(1.0f,1.0f,1.0f))
190   Если (CurrentRotation != TargetRotation || CurrentLocation != TargetLocation)
192     Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Transform)
198 Объявляет — const bool bShapeDataIsDirty = !ParticleDataPtr || (ParticleDataPtr->CollisionDataPerShape != InRecordedData->CollisionDataPerShape);
199 Объявляет — const bool bDisabledStateChanged = ParticleDataPtr && (ParticleDataPtr->ParticleDynamicsMisc.bDisabled != InRecordedData->ParticleDynamicsMisc.bDisabled);
200 Объявляет — const bool bHasNewGeometry = !ParticleDataPtr || (ParticleDataPtr->GeometryHash != InRecordedData->GeometryHash);
201 Объявляет — const bool bStateChanged = !ParticleDataPtr || (ParticleDataPtr->ParticleDynamicsMisc.MObjectState != InRecordedData->ParticleDynamicsMisc.MObjectState);
204 Объявляет — const bool bHasNewName = !ParticleDataPtr || (ParticleDataPtr->MetadataId != InRecordedData->MetadataId);
206 Объявляет — static FString UnnamedParticle("UnnamedParticle");
207 Если (bHasNewName)
209   Вызывает SetDisplayName(InRecordedData->GetDebugName().IsEmpty() ? UnnamedParticle : InRecordedData->GetDebugName())
210   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::TEDS)
213 Записывает в ParticleDataPtr значение InRecordedData
215 Если (bHasNewGeometry)
217   Если (const TSharedPtr<FChaosVDScene>& ScenePtr = SceneWeakPtr.Pin())
219     Объявляет — uint32 GeometryHash = ParticleDataPtr->GeometryHash;
221     Если (GeometryHash != 0)
223       Записывает в CurrentRootGeometry значение ScenePtr->GetUpdatedGeometry(GeometryHash)
225       Если (!ensure(CurrentRootGeometry))
228         Вызывает UE_LOGF(LogChaosVDEditor, Warning, "Failed to find Geometry for Particle ID [%d] | Geometry Hash [%u] | Debug Name [%ls]", ParticleDataPtr->ParticleIndex, GeometryHash, *ParticleDataPtr->GetDebugName())
231     Иначе
233       Записывает в CurrentRootGeometry значение nullptr
237   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Geometry)
241 Если (bShapeDataIsDirty || bHasNewGeometry)
243   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::CollisionData)
245 Иначе
245   Если (bDisabledStateChanged)
247     Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Visibility)
250 Если (EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Visibility) || EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Parent))
252   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::TEDS)
255 Если (bStateChanged || EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Visibility) || EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::CollisionData) || EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Geometry))
259   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Coloring)
262 Если (EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Transform) || EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Geometry))
264   Вызывает CalculateAndCacheBounds()
267 Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::PreUpdatePass)
```

<a id="sym-119654"></a>

## FChaosVDSceneParticle::ProcessPendingParticleDataUpdates

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 270 · function

```
void FChaosVDSceneParticle::ProcessPendingParticleDataUpdates()
```

AST с фрагментами · строки 270–323

```
272 Если (!ParticleDataPtr)
274   Завершает вызов без значения
277 Если (!ensure(IsInGameThread()))
279   Вызывает UE_LOGF(LogChaosVDEditor, Error, "Attempted to update for particle [%ls] outside of the game thread!. This is not supported!", *GetDisplayName())
283 Если (!ensure(EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::PreUpdatePass)))
285   Вызывает UE_LOGF(LogChaosVDEditor, Error, "Attempted to process update for particle [%ls] without doing a pre pass first!. Current particle data is out of date!", *GetDisplayName())
289 Если (StreamingState == EStreamingState::Visible)
291   Если (EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Geometry))
293     Вызывает UpdateGeometry(CurrentRootGeometry, EChaosVDActorGeometryUpdateFlags::ForceUpdate)
296   Если (EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Transform))
298     Вызывает ApplyPendingTransformData()
301   Если (EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::CollisionData))
303     Вызывает UpdateShapeDataComponents()
306   Если (EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Visibility))
308     Вызывает UpdateGeometryComponentsVisibility()
311   Если (EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Coloring))
313     Вызывает UpdateGeometryColors()
317 Если (EnumHasAnyFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Parent))
319   Вызывает UpdateParent(ParticleDataPtr)
322 Вызывает EnumRemoveFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::PreUpdatePass)
```

<a id="sym-119655"></a>

## FChaosVDSceneParticle::SetSelectedMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 325 · function

```
void FChaosVDSceneParticle::SetSelectedMeshInstance(const TWeakPtr<FChaosVDInstancedMeshData> & GeometryInstanceToSelect)
```

AST · строки 325–342

```
327 Если (!ParticleDataPtr)
329   Завершает вызов без значения
332 Объявляет — const TSharedPtr<FChaosVDInstancedMeshData> GeometryInstanceToSelectPtr = GeometryInstanceToSelect.Pin();
333 Если (!GeometryInstanceToSelectPtr)
335   Завершает вызов без значения
338 Если (ensure(ParticleDataPtr->ParticleIndex == GeometryInstanceToSelectPtr->GetOwningParticleID()))
340   Записывает в CurrentSelectedGeometryInstance значение GeometryInstanceToSelect
```

<a id="sym-119656"></a>

## FChaosVDSceneParticle::HandleDeSelected

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 344 · function

```
void FChaosVDSceneParticle::HandleDeSelected()
```

AST · строки 344–348

```
346 Записывает в CurrentSelectedGeometryInstance значение nullptr
347 Вызывает UpdateMeshInstancesSelectionState()
```

<a id="sym-119657"></a>

## FChaosVDSceneParticle::HandleSelected

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 350 · function

```
void FChaosVDSceneParticle::HandleSelected()
```

Передаёт управление UpdateMeshInstancesSelectionState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает UpdateMeshInstancesSelectionState()
```

<a id="sym-119658"></a>

## FChaosVDSceneParticle::IsSelected

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 355 · function

```
bool FChaosVDSceneParticle::IsSelected()
```

AST · строки 355–365

```
359 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
361   Возвращает ScenePtr->IsSelected(Chaos::VD::TypedElementDataUtil::AcquireTypedElementHandleForStruct(this, true))
364 Возвращает false
```

<a id="sym-119659"></a>

## FChaosVDSceneParticle::ProcessUpdatedAndRemovedHandles

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 367 · function

```
void FChaosVDSceneParticle::ProcessUpdatedAndRemovedHandles(TArray<TPair<TSharedPtr<FChaosVDExtractedGeometryDataHandle>,TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>>> & OutExtractedGeometryDataHandles)
```

AST · строки 367–408

```
369 Цикл — for (TArray<TSharedRef<FChaosVDInstancedMeshData>>::TIterator MeshDataHandleRemoveIterator = MeshDataHandles.CreateIterator(); MeshDataHandleRemoveIterator; ++MeshDataHandleRemoveIterator)
371   Объявляет — TSharedRef<FChaosVDInstancedMeshData>& ExistingMeshDataHandle = *MeshDataHandleRemoveIterator;
373   Объявляет — bool bExists = false;
377   Цикл — for (TArray<TPair<TSharedPtr<FChaosVDExtractedGeometryDataHandle>, TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>>>::TIterator HandleRemoveIterator = OutExtractedGeometryDataHandles.CreateIterator(); HandleRemoveIterator; ++HandleRemoveIterator)
379     Объявляет — const TSharedPtr<FChaosVDExtractedGeometryDataHandle> GeometryDataHandle = HandleRemoveIterator->Key;
380     Объявляет — const TSharedRef<FChaosVDExtractedGeometryDataHandle> ExistingComponentGeometryDataHandle = ExistingMeshDataHandle->GetGeometryHandle();
382     Если (GeometryDataHandle && *GeometryDataHandle == *ExistingMeshDataHandle->GetGeometryHandle())
384       Записывает в bExists значение true
388       Записывает в *ExistingMeshDataHandle->GetGeometryHandle() значение *GeometryDataHandle
389       Вызывает HandleRemoveIterator->Value->SetMeshData(ExistingMeshDataHandle)
392       Вызывает HandleRemoveIterator.RemoveCurrent()
393       Выходит из ближайшего цикла или switch — break;
397   Если (!bExists)
399     Если (IChaosVDGeometryComponent* AsGeometryComponent = Cast<IChaosVDGeometryComponent>(ExistingMeshDataHandle->GetMeshComponent()))
401       Вызывает AsGeometryComponent->RemoveMeshInstance(ExistingMeshDataHandle)
402       Вызывает ExistingMeshDataHandle->MarkPendingDestroy()
405     Вызывает MeshDataHandleRemoveIterator.RemoveCurrent()
```

<a id="sym-119660"></a>

## FChaosVDSceneParticle::UpdateGeometry

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 410 · function

```
void FChaosVDSceneParticle::UpdateGeometry(const Chaos::FConstImplicitObjectPtr & InImplicitObject,EChaosVDActorGeometryUpdateFlags OptionsFlags)
```

AST · строки 410–556

```
412 Если (EnumHasAnyFlags(OptionsFlags, EChaosVDActorGeometryUpdateFlags::ForceUpdate))
414   Записывает в bIsGeometryDataGenerationStarted значение false
417 Если (bIsGeometryDataGenerationStarted)
419   Завершает вызов без значения
422 Если (!ParticleDataPtr)
424   Завершает вызов без значения
427 Если (!InImplicitObject.IsValid())
429   Вызывает RemoveAllGeometry()
430   Вызывает EnumRemoveFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Geometry)
431   Завершает вызов без значения
434 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
435 Если (!ScenePtr.IsValid())
437   Завершает вызов без значения
440 Объявляет — const TSharedPtr<FChaosVDGeometryBuilder> GeometryGenerator = ScenePtr->GetGeometryGenerator().Pin();
441 Если (!GeometryGenerator.IsValid())
443   Завершает вызов без значения
446 Объявляет — const int32 ObjectsToGenerateNum = InImplicitObject->CountLeafObjectsInHierarchyImpl();
449 Если (ObjectsToGenerateNum == 0)
451   Вызывает VisitGeometryInstances([this](const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle) { if (IChaosVDGeometryComponent* AsGeometryComponent = Cast<IChaosVDGeometryComponent>(MeshDataHandle->GetMeshComponent())) { AsGeometryComponent->RemoveMeshInstance(MeshDataHandle); } })
459   Вызывает MeshDataHandles.Reset()
460   Завершает вызов без значения
463 Объявляет — TArray<TPair<TSharedPtr<FChaosVDExtractedGeometryDataHandle>, TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>>> OutExtractedGeometryDataHandles;
464 Вызывает OutExtractedGeometryDataHandles.Reserve(ObjectsToGenerateNum)
466 Объявляет — bool bHasToUseStaticMeshComponent = Chaos::VisualDebugger::Cvars::bForceStaticMeshComponentUse;
468 Если (!bHasToUseStaticMeshComponent && !Chaos::VisualDebugger::Cvars::bUseInstancedStaticMeshForLandscape)
471   Записывает в bHasToUseStaticMeshComponent значение FChaosVDGeometryBuilder::DoesImplicitContainType(InImplicitObject, Chaos::ImplicitObjectType::HeightField)
474 Объявляет — constexpr int32 LODsToGenerateNum = 3;
475 Объявляет — constexpr int32 LODsToGenerateNumForInstancedStaticMesh = 0;
477 Записывает в RootImplicitView значение TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>()
479 Объявляет — TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView> ImplicitRoot = MakeShared<Chaos::VD::FChaosVDImplicitObjectView>();
480 Записывает в ImplicitRoot->ImplicitObjectType значение InImplicitObject->GetType()
482 Вызывает GeometryGenerator->CreateMeshesFromImplicitObject(InImplicitObject, OutExtractedGeometryDataHandles, ImplicitRoot.Get(), ParticleDataPtr->CollisionDataPerShape.Num(), bHasToUseStaticMeshComponent ? LODsToGenerateNum : LODsToGenerateNumForInstancedStaticMesh)
485 Если (!ensure(ObjectsToGenerateNum == OutExtractedGeometryDataHandles.Num()))
487   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Geometry objects being generated doesn't match the number of objects in the implicit object | Expected [%d] | Being generated [%d] | Particle Actor [%ls]", ANSI_TO_TCHAR(__FUNCTION__), ObjectsToGenerateNum, OutExtractedGeometryDataHandles.Num(), *GetDisplayName())
491 Вызывает ProcessUpdatedAndRemovedHandles(OutExtractedGeometryDataHandles)
493 Если (OutExtractedGeometryDataHandles.Num() > 0)
495   Перебор — for (const TPair<TSharedPtr<FChaosVDExtractedGeometryDataHandle>, TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>>& ExtractedPair : OutExtractedGeometryDataHandles)
497     Объявляет — TSharedPtr<FChaosVDExtractedGeometryDataHandle> ExtractedGeometryDataHandle = ExtractedPair.Key;
499     Объявляет — TSharedPtr<FChaosVDInstancedMeshData> MeshDataInstance;
501     Если (!ExtractedGeometryDataHandle)
503       Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Failed To Create mesh data instance for [%ls] | Invalid Source geometry", ANSI_TO_TCHAR(__FUNCTION__), *GetDisplayName())
504       Переходит к следующей итерации — continue;
507     Если (bHasToUseStaticMeshComponent)
509       Записывает в MeshDataInstance значение GeometryGenerator->CreateMeshDataInstance<UChaosVDStaticMeshComponent>(*ParticleDataPtr.Get(), ExtractedGeometryDataHandle.ToSharedRef())
511     Иначе
513       Записывает в MeshDataInstance значение GeometryGenerator->CreateMeshDataInstance<UChaosVDInstancedStaticMeshComponent>(*ParticleDataPtr.Get(), ExtractedGeometryDataHandle.ToSharedRef())
516     Если (!MeshDataInstance)
518       Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Failed To Create mesh data instance for [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetDisplayName())
519       Переходит к следующей итерации — continue;
522     Объявляет — IChaosVDGeometryComponent* CreatedMeshComponent = Cast<IChaosVDGeometryComponent>(MeshDataInstance->GetMeshComponent());
523     Если (!CreatedMeshComponent)
525       Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Failed To Create mesh component for [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetDisplayName())
526       Переходит к следующей итерации — continue;
530     Если (ParticleDataPtr && ParticleDataPtr->ParticlePositionRotation.HasValidData())
532       Объявляет — const FVector TargetLocation = CachedSimulationTransform.TransformPosition(ParticleDataPtr->ParticlePositionRotation.MX);
533       Объявляет — const FQuat TargetRotation = CachedSimulationTransform.GetRotation() * ParticleDataPtr->ParticlePositionRotation.MR;
535       Объявляет — FTransform ParticleTransform;
536       Вызывает ParticleTransform.SetLocation(TargetLocation)
537       Вызывает ParticleTransform.SetRotation(TargetRotation)
539       Вызывает MeshDataInstance->SetWorldTransform(ParticleTransform)
542     Вызывает ExtractedPair.Value->SetMeshData(MeshDataInstance.ToSharedRef())
544     Вызывает MeshDataHandles.Add(MeshDataInstance.ToSharedRef())
548   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Visibility)
549   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Coloring)
550   Вызывает EnumRemoveFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Geometry)
552   Записывает в bIsGeometryDataGenerationStarted значение true
555 Записывает в RootImplicitView значение ImplicitRoot
```

<a id="sym-119661"></a>

## FChaosVDSceneParticle::UpdateGeometry::__anoncb315ec90302

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 452 · function

```
FChaosVDSceneParticle::UpdateGeometry::__anoncb315ec90302(const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle)
```

Лямбда AST · строки 452–457

```
451 Захват лямбды — [this]
453 Если (IChaosVDGeometryComponent* AsGeometryComponent = Cast<IChaosVDGeometryComponent>(MeshDataHandle->GetMeshComponent()))
455   Вызывает AsGeometryComponent->RemoveMeshInstance(MeshDataHandle)
```

<a id="sym-119662"></a>

## FChaosVDSceneParticle::CalculateAndCacheBounds

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 558 · function

```
void FChaosVDSceneParticle::CalculateAndCacheBounds() const
```

AST · строки 558–570

```
560 Если (CurrentRootGeometry == nullptr)
562   Завершает вызов без значения
565 Если (CurrentRootGeometry->HasBoundingBox())
567   Объявляет — Chaos::FAABB3 ChaosBox = CurrentRootGeometry->CalculateTransformedBounds(PendingParticleTransform);
568   Записывает в CachedBounds значение FBox(ChaosBox.Min(),ChaosBox.Max())
```

<a id="sym-119663"></a>

## FChaosVDSceneParticle::GetBoundingBox

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 572 · function

```
FBox FChaosVDSceneParticle::GetBoundingBox() const
```

AST · строки 572–580

```
574 Если (!CachedBounds.IsValid)
576   Вызывает CalculateAndCacheBounds()
579 Возвращает CachedBounds
```

<a id="sym-119664"></a>

## FChaosVDSceneParticle::GetInflatedBoundingBox

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 582 · function

```
FBox FChaosVDSceneParticle::GetInflatedBoundingBox() const
```

AST · строки 582–589

```
584 Если (ParticleDataPtr && ParticleDataPtr->ParticleInflatedBounds.HasValidData())
586   Возвращает FBox(ParticleDataPtr->ParticleInflatedBounds.MMin, ParticleDataPtr->ParticleInflatedBounds.MMax)
588 Возвращает GetBoundingBox()
```

<a id="sym-119665"></a>

## FChaosVDSceneParticle::GetChaosBoundingBox

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 591 · function

```
Chaos::TAABB<double,3> FChaosVDSceneParticle::GetChaosBoundingBox() const
```

AST · строки 591–596

```
593 Объявляет — FBox Bounds = GetBoundingBox();
595 Возвращает Chaos::TAABB<double, 3>(Bounds.Min, Bounds.Max)
```

<a id="sym-119666"></a>

## FChaosVDSceneParticle::GetCollisionData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 598 · function

```
TConstArrayView<TSharedPtr<FChaosVDParticlePairMidPhase>> FChaosVDSceneParticle::GetCollisionData()
```

AST · строки 598–605

```
600 Если (const TArray<TSharedPtr<FChaosVDParticlePairMidPhase>>* MidPhases = GetCollisionMidPhasesArray())
602   Возвращает *MidPhases
604 Возвращает TConstArrayView<TSharedPtr<FChaosVDParticlePairMidPhase>>()
```

<a id="sym-119667"></a>

## FChaosVDSceneParticle::HasCollisionData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 607 · function

```
bool FChaosVDSceneParticle::HasCollisionData()
```

AST · строки 607–615

```
609 Если (const TArray<TSharedPtr<FChaosVDParticlePairMidPhase>>* MidPhases = GetCollisionMidPhasesArray())
611   Возвращает MidPhases->Num() > 0
614 Возвращает false
```

<a id="sym-119668"></a>

## FChaosVDSceneParticle::UpdateMeshInstancesSelectionState

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 617 · function

```
void FChaosVDSceneParticle::UpdateMeshInstancesSelectionState()
```

AST · строки 617–627

```
619 Объявляет — TSharedPtr<FChaosVDInstancedMeshData> CurrentSelectedGeometry = CurrentSelectedGeometryInstance.Pin();
620 Объявляет — const bool bIsOwningParticleSelectedInEditor = IsSelected();
621 Вызывает VisitGeometryInstances([this, bIsOwningParticleSelectedInEditor, CurrentSelectedGeometry](const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle) { const bool bShouldSelectInstance = bIsOwningParticleSelectedInEditor ? (CurrentSelectedGeometry ? CurrentSelectedGeometryInstance == MeshDataHandle : true) : false; MeshDataHandle->SetIsSelected(bShouldSelectInstance); })
```

<a id="sym-119669"></a>

## FChaosVDSceneParticle::UpdateMeshInstancesSelectionState::__anoncb315ec90402

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 622 · function

```
FChaosVDSceneParticle::UpdateMeshInstancesSelectionState::__anoncb315ec90402(const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle)
```

Лямбда AST · строки 622–626

```
621 Захват лямбды — [this, bIsOwningParticleSelectedInEditor, CurrentSelectedGeometry]
623 Объявляет — const bool bShouldSelectInstance = bIsOwningParticleSelectedInEditor ? (CurrentSelectedGeometry ? CurrentSelectedGeometryInstance == MeshDataHandle : true) : false;
625 Вызывает MeshDataHandle->SetIsSelected(bShouldSelectInstance)
```

<a id="sym-119670"></a>

## FChaosVDSceneParticle::GetCharacterGroundConstraintData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 629 · function

```
void FChaosVDSceneParticle::GetCharacterGroundConstraintData(TArray<TSharedPtr<FChaosVDCharacterGroundConstraint>> & OutConstraintsFound)
```

AST · строки 629–640

```
631 Если (const TArray<TSharedPtr<FChaosVDConstraintDataWrapperBase>>* Constraints = GetCharacterGroundConstraintArray())
633   Вызывает OutConstraintsFound.Reserve(Constraints->Num())
635   Перебор — for (const TSharedPtr<FChaosVDConstraintDataWrapperBase>& Constraint : *Constraints)
637     Вызывает OutConstraintsFound.Add(StaticCastSharedPtr<FChaosVDCharacterGroundConstraint>(Constraint))
```

<a id="sym-119671"></a>

## FChaosVDSceneParticle::HasCharacterGroundConstraintData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 642 · function

```
bool FChaosVDSceneParticle::HasCharacterGroundConstraintData()
```

AST · строки 642–650

```
644 Если (const TArray<TSharedPtr<FChaosVDConstraintDataWrapperBase>>* Constraints = GetCharacterGroundConstraintArray())
646   Возвращает Constraints->Num() > 0
649 Возвращает false
```

<a id="sym-119672"></a>

## FChaosVDSceneParticle::GetCollisionMidPhasesArray

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 652 · function

```
const TArray<TSharedPtr<FChaosVDParticlePairMidPhase>> * FChaosVDSceneParticle::GetCollisionMidPhasesArray() const
```

AST · строки 652–674

```
654 Если (!ParticleDataPtr.IsValid())
656   Возвращает nullptr
659 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
660 Если (!ScenePtr.IsValid())
662   Возвращает nullptr
665 Если (AChaosVDSolverInfoActor* SolverInfoActor = ScenePtr->GetSolverInfoActor(ParticleDataPtr->SolverID))
667   Если (const UChaosVDSolverCollisionDataComponent* CollisionDataComponent = SolverInfoActor->GetCollisionDataComponent())
669     Возвращает CollisionDataComponent->GetMidPhasesForParticle(ParticleDataPtr->ParticleIndex, EChaosVDParticlePairSlot::Any)
673 Возвращает nullptr
```

<a id="sym-119673"></a>

## FChaosVDSceneParticle::GetCharacterGroundConstraintArray

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 676 · function

```
const TArray<TSharedPtr<FChaosVDConstraintDataWrapperBase>> * FChaosVDSceneParticle::GetCharacterGroundConstraintArray() const
```

AST · строки 676–698

```
678 Если (!ParticleDataPtr.IsValid())
680   Возвращает nullptr
683 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
684 Если (!ScenePtr.IsValid())
686   Возвращает nullptr
689 Если (AChaosVDSolverInfoActor* SolverInfoActor = ScenePtr->GetSolverInfoActor(ParticleDataPtr->SolverID))
691   Если (const UChaosVDSolverCharacterGroundConstraintDataComponent* ConstraintDataComponent = SolverInfoActor->GetCharacterGroundConstraintDataComponent())
693     Возвращает ConstraintDataComponent->GetConstraintsForParticle(ParticleDataPtr->ParticleIndex, EChaosVDParticlePairSlot::Primary)
697 Возвращает nullptr
```

<a id="sym-119674"></a>

## FChaosVDSceneParticle::UpdateShapeDataComponents

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 700 · function

```
void FChaosVDSceneParticle::UpdateShapeDataComponents()
```

AST · строки 700–713

```
702 Вызывает VisitGeometryInstances([this](const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle) { if (ParticleDataPtr) { FChaosVDGeometryComponentUtils::UpdateCollisionDataFromShapeArray(ParticleDataPtr->CollisionDataPerShape, MeshDataHandle); } })
711 Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Visibility)
712 Вызывает EnumRemoveFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::CollisionData)
```

<a id="sym-119675"></a>

## FChaosVDSceneParticle::UpdateShapeDataComponents::__anoncb315ec90502

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 703 · function

```
FChaosVDSceneParticle::UpdateShapeDataComponents::__anoncb315ec90502(const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle)
```

Лямбда AST · строки 703–708

```
702 Захват лямбды — [this]
704 Если (ParticleDataPtr)
706   Вызывает FChaosVDGeometryComponentUtils::UpdateCollisionDataFromShapeArray(ParticleDataPtr->CollisionDataPerShape, MeshDataHandle)
```

<a id="sym-119676"></a>

## FChaosVDSceneParticle::ApplyPendingTransformData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 715 · function

```
void FChaosVDSceneParticle::ApplyPendingTransformData()
```

AST · строки 715–723

```
717 Вызывает VisitGeometryInstances([this](const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle) { MeshDataHandle->SetWorldTransform(PendingParticleTransform); })
722 Вызывает EnumRemoveFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Transform)
```

<a id="sym-119677"></a>

## FChaosVDSceneParticle::ApplyPendingTransformData::__anoncb315ec90602

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 718 · function

```
FChaosVDSceneParticle::ApplyPendingTransformData::__anoncb315ec90602(const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle)
```

Лямбда AST · строки 718–720

```
717 Захват лямбды — [this]
719 Вызывает MeshDataHandle->SetWorldTransform(PendingParticleTransform)
```

<a id="sym-119678"></a>

## FChaosVDSceneParticle::SetParent

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 725 · function

```
void FChaosVDSceneParticle::SetParent(const TSharedPtr<FChaosVDBaseSceneObject> & NewParent)
```

AST · строки 725–730

```
727 Вызывает FChaosVDBaseSceneObject::SetParent(NewParent)
729 Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::TEDS)
```

<a id="sym-119679"></a>

## FChaosVDSceneParticle::UpdateGeometryComponentsVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 732 · function

```
void FChaosVDSceneParticle::UpdateGeometryComponentsVisibility(EChaosVDParticleVisibilityUpdateFlags Flags)
```

AST · строки 732–751

```
734 Вызывает VisitGeometryInstances([this](const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle) { if (ParticleDataPtr) { FChaosVDGeometryComponentUtils::UpdateMeshVisibility(MeshDataHandle, *ParticleDataPtr.Get(), IsVisible()); } })
742 Вызывает EnumRemoveFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Visibility)
744 Если (EnumHasAnyFlags(Flags, EChaosVDParticleVisibilityUpdateFlags::DirtyScene))
746   Если (TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
748     Вызывает ScenePtr->RequestUpdate()
```

<a id="sym-119680"></a>

## FChaosVDSceneParticle::UpdateGeometryComponentsVisibility::__anoncb315ec90702

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 735 · function

```
FChaosVDSceneParticle::UpdateGeometryComponentsVisibility::__anoncb315ec90702(const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle)
```

Лямбда AST · строки 735–740

```
734 Захват лямбды — [this]
736 Если (ParticleDataPtr)
738   Вызывает FChaosVDGeometryComponentUtils::UpdateMeshVisibility(MeshDataHandle, *ParticleDataPtr.Get(), IsVisible())
```

<a id="sym-119681"></a>

## FChaosVDSceneParticle::UpdateGeometryColors

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 753 · function

```
void FChaosVDSceneParticle::UpdateGeometryColors()
```

AST · строки 753–764

```
755 Вызывает VisitGeometryInstances([this](const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle) { if (ParticleDataPtr) { FChaosVDGeometryComponentUtils::UpdateMeshColor(MeshDataHandle, *ParticleDataPtr.Get(), GetIsServerParticle()); } })
763 Вызывает EnumRemoveFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Coloring)
```

<a id="sym-119682"></a>

## FChaosVDSceneParticle::UpdateGeometryColors::__anoncb315ec90802

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 756 · function

```
FChaosVDSceneParticle::UpdateGeometryColors::__anoncb315ec90802(const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle)
```

Лямбда AST · строки 756–761

```
755 Захват лямбды — [this]
757 Если (ParticleDataPtr)
759   Вызывает FChaosVDGeometryComponentUtils::UpdateMeshColor(MeshDataHandle, *ParticleDataPtr.Get(), GetIsServerParticle())
```

<a id="sym-119683"></a>

## FChaosVDSceneParticle::SetIsActive

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 766 · function

```
void FChaosVDSceneParticle::SetIsActive(bool bNewActive)
```

AST · строки 766–784

```
768 Если (bIsActive != bNewActive)
770   Записывает в bIsActive значение bNewActive
772   Если (bNewActive)
774     Вызывает RemoveHiddenFlag(EChaosVDHideParticleFlags::HiddenByActiveState)
776   Иначе
778     Вызывает AddHiddenFlag(EChaosVDHideParticleFlags::HiddenByActiveState)
781   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::TEDS)
782   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Active)
```

<a id="sym-119684"></a>

## FChaosVDSceneParticle::AddHiddenFlag

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 786 · function

```
void FChaosVDSceneParticle::AddHiddenFlag(EChaosVDHideParticleFlags Flag)
```

AST · строки 786–796

```
788 Объявляет — bool bOldIsVisible = IsVisible();
790 Вызывает EnumAddFlags(HideParticleFlags, Flag)
792 Если (bOldIsVisible != IsVisible())
794   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Visibility)
```

<a id="sym-119685"></a>

## FChaosVDSceneParticle::RemoveHiddenFlag

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 798 · function

```
void FChaosVDSceneParticle::RemoveHiddenFlag(EChaosVDHideParticleFlags Flag)
```

AST · строки 798–808

```
800 Объявляет — bool bOldIsVisible = IsVisible();
802 Вызывает EnumRemoveFlags(HideParticleFlags, Flag)
804 Если (bOldIsVisible != IsVisible())
806   Вызывает EnumAddFlags(DirtyFlags, EChaosVDSceneParticleDirtyFlags::Visibility)
```

<a id="sym-119686"></a>

## FChaosVDSceneParticle::HideImmediate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 810 · function

```
void FChaosVDSceneParticle::HideImmediate(EChaosVDHideParticleFlags Flag)
```

AST · строки 810–815

```
812 Вызывает AddHiddenFlag(Flag)
813 Вызывает UpdateGeometryComponentsVisibility(EChaosVDParticleVisibilityUpdateFlags::DirtyScene)
814 Вызывает Chaos::VD::TedsUtils::AddColumnToObject<FTypedElementSyncFromWorldTag>(this)
```

<a id="sym-119687"></a>

## FChaosVDSceneParticle::ShowImmediate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticle.cpp, строка 817 · function

```
void FChaosVDSceneParticle::ShowImmediate()
```

AST · строки 817–822

```
819 Записывает в HideParticleFlags значение EChaosVDHideParticleFlags::None
820 Вызывает UpdateGeometryComponentsVisibility(EChaosVDParticleVisibilityUpdateFlags::DirtyScene)
821 Вызывает Chaos::VD::TedsUtils::AddColumnToObject<FTypedElementSyncFromWorldTag>(this)
```

<a id="sym-119688"></a>

## FChaosVDSceneParticleCustomization::FChaosVDSceneParticleCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 31 · function

```
FChaosVDSceneParticleCustomization::FChaosVDSceneParticleCustomization(const TWeakPtr<SChaosVDMainTab> & InMainTab)
```

AST · строки 31–39

```
33 Вызывает AllowedCategories.Add(FChaosVDSceneParticleCustomization::ParticleDataCategoryName)
34 Вызывает AllowedCategories.Add(FChaosVDSceneParticleCustomization::GeometryCategoryName)
36 Записывает в MainTabWeakPtr значение InMainTab
38 Вызывает ResetCachedView()
```

<a id="sym-119689"></a>

## FChaosVDSceneParticleCustomization::~FChaosVDSceneParticleCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 41 · function

```
FChaosVDSceneParticleCustomization::~FChaosVDSceneParticleCustomization()
```

Передаёт управление RegisterCVDScene с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает RegisterCVDScene(nullptr)
```

<a id="sym-119690"></a>

## FChaosVDSceneParticleCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 46 · function

```
TSharedRef<IDetailCustomization> FChaosVDSceneParticleCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> InMainTab)
```

AST · строки 46–49

```
48 Возвращает MakeShared<FChaosVDSceneParticleCustomization>(InMainTab)
```

<a id="sym-119691"></a>

## FChaosVDSceneParticleCustomization::AddParticleDataButtons

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 52 · function

```
void FChaosVDSceneParticleCustomization::AddParticleDataButtons(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 52–70

```
54 Объявляет — IDetailCategoryBuilder& ParticleDataCategoryBuilder = DetailBuilder.EditCategory(ParticleDataCategoryName);
56 Операция — ParticleDataCategoryBuilder.AddCustomRow(FText::GetEmpty()). WholeRowContent() [ GenerateOpenInNewDetailsPanelButton().ToSharedRef() ]
62 Объявляет — const FText CollisionDataRowLabel = LOCTEXT("ParticleCollisionData", "Particle Collision Data");
63 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory("CollisionData", CollisionDataRowLabel);
65 Операция — CategoryBuilder.AddCustomRow(CollisionDataRowLabel). WholeRowContent() [ GenerateShowCollisionDataButton().ToSharedRef() ]
```

<a id="sym-119692"></a>

## FChaosVDSceneParticleCustomization::CustomizeDetails

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 73 · function

```
void FChaosVDSceneParticleCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST с фрагментами · строки 73–193

```
75 Записывает в CachedDetailBuilder значение &DetailBuilder
76 Объявляет — TGuardValue<bool> InsideCustomizeDetailsGuard(bIsInsideCustomizeDetails, true);
78 Вызывает FChaosVDDetailsCustomizationUtils::HideAllCategories(DetailBuilder, AllowedCategories)
80 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = MainTabWeakPtr.Pin();
81 Объявляет — TSharedPtr<FChaosVDScene> Scene = MainTabPtr ? MainTabPtr->GetChaosVDEngineInstance()->GetCurrentScene() : nullptr;
83 Вызывает RegisterCVDScene(Scene)
85 Если (!Scene)
87   Вызывает ResetCachedView()
88   Завершает вызов без значения
97 Объявляет — TArray<TSharedPtr<FStructOnScope>> SelectedObjects;
98 Вызывает DetailBuilder.GetStructsBeingCustomized(SelectedObjects)
99 Если (SelectedObjects.Num() > 0)
102   Если (!ensure(SelectedObjects.Num() == 1))
104     Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] [%d] objects were selected but this customization panel only support single object selection.", ANSI_TO_TCHAR(__FUNCTION__), SelectedObjects.Num())
107   Объявляет — FChaosVDSceneParticle* CurrentParticleInstance = CurrentObservedParticle;
108   Объявляет — FChaosVDSceneParticle* SelectedParticleInstance = nullptr;
110   Объявляет — TSharedPtr<FStructOnScope>& SelectedStruct = SelectedObjects[0];
111   Если (SelectedStruct->GetStruct() == FChaosVDSceneParticle::StaticStruct())
113     Записывает в SelectedParticleInstance значение reinterpret_cast<FChaosVDSceneParticle*>(SelectedStruct->GetStructMemory())
116   Если (CurrentParticleInstance && CurrentParticleInstance != SelectedParticleInstance)
118     Вызывает ResetCachedView()
121   Если (SelectedParticleInstance)
123     Вызывает UpdateObserverParticlePtr(SelectedParticleInstance)
125     Вызывает HandleSceneUpdated()
130     Если (TSharedPtr<IDetailsView> View = DetailBuilder.GetDetailsViewSharedPtr())
132       Если (!View->GetIsPropertyReadOnlyDelegate().IsBound())
134         Вызывает View->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateLambda( [](const FPropertyAndParent&) { return true; }))
139     Если (TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData = SelectedParticleInstance->GetParticleData())
143       Если (!ParticleData->HasLegacyDebugName())
145         Вызывает AddExternalStructure(CachedParticleMetadata, DetailBuilder, FName("Particle Metadata"), LOCTEXT("ParticleMetadataStructName", "Particle Metadata"))
149     Объявляет — TSharedPtr<IPropertyHandle> InspectedDataPropertyHandlePtr;
151     Если (TSharedPtr<FChaosVDInstancedMeshData> SelectedGeometryInstance = SelectedParticleInstance->GetSelectedMeshInstance().Pin())
153       Записывает в InspectedDataPropertyHandlePtr значение AddExternalStructure(CachedGeometryDataInstanceCopy, DetailBuilder, GeometryCategoryName, LOCTEXT("GeometryShapeDataStructName", "Geometry Shape Data"))
155       Объявляет — IDetailCategoryBuilder& ParticleDataCategoryBuilder = DetailBuilder.EditCategory(GeometryCategoryName);
157       Операция — ParticleDataCategoryBuilder.AddCustomRow(FText::GetEmpty()). WholeRowContent() [ GenerateOpenInNewDetailsPanelButton().ToSharedRef() ]
163     Иначе
165       Записывает в InspectedDataPropertyHandlePtr значение AddExternalStructure(CachedParticleData, DetailBuilder, ParticleDataCategoryName, LOCTEXT("ParticleDataStructName", "Particle Data"))
166       Вызывает AddParticleDataButtons(DetailBuilder)
169     Если (InspectedDataPropertyHandlePtr)
171       Объявляет — TSharedRef<IPropertyHandle> InspectedDataPropertyHandleRef = InspectedDataPropertyHandlePtr.ToSharedRef();
172       Вызывает FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties({&InspectedDataPropertyHandleRef, 1}, DetailBuilder)
177     Если (TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData = SelectedParticleInstance->GetParticleData())
179       Объявляет — const int32 SolverID = ParticleData->SolverID;
180       Объявляет — const int32 ParticleID = ParticleData->ParticleIndex;
181       Если (SolverID != INDEX_NONE && ParticleID != INDEX_NONE)
183         Вызывает Scene->OnParticleDetailsExtraDataRequested().Broadcast(SolverID, ParticleID, DetailBuilder)
188 Иначе
190   Вызывает ResetCachedView()
```

<a id="sym-119693"></a>

## FChaosVDSceneParticleCustomization::CustomizeDetails::__anon3c2a68e20102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 135 · function

```
FChaosVDSceneParticleCustomization::CustomizeDetails::__anon3c2a68e20102(const FPropertyAndParent&)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — []
135 Возвращает true
```

<a id="sym-119694"></a>

## FChaosVDSceneParticleCustomization::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 195 · function

```
void FChaosVDSceneParticleCustomization::HandleSceneUpdated()
```

AST · строки 195–265

```
197 Если (!CurrentObservedParticle)
199   Вызывает ResetCachedView()
200   Завершает вызов без значения
204 Если (TSharedPtr<FChaosVDInstancedMeshData> SelectedGeometryInstance = CurrentObservedParticle->GetSelectedMeshInstance().Pin())
206   Вызывает CurrentObservedParticle->VisitGeometryInstances([this, SelectedGeometryInstance](const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle) { if (MeshDataHandle == SelectedGeometryInstance) { CachedGeometryDataInstanceCopy = MeshDataHandle->GetState(); } })
214 Иначе
216   Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> ParticleDataPtr = CurrentObservedParticle->GetParticleData();
217   Записывает в CachedParticleData значение ParticleDataPtr ? *ParticleDataPtr : FChaosVDParticleDataWrapper()
219   Если (ParticleDataPtr)
221     Записывает в CachedParticleData значение *ParticleDataPtr
222     Если (const TSharedPtr<FChaosVDParticleMetadata>& MetadataInstance = ParticleDataPtr->GetMetadataInstance())
224       Записывает в CachedParticleMetadata значение *MetadataInstance
226     Иначе
228       Записывает в CachedParticleMetadata значение FChaosVDParticleMetadata()
231   Иначе
233     Записывает в CachedParticleData значение FChaosVDParticleDataWrapper()
234     Записывает в CachedParticleMetadata значение FChaosVDParticleMetadata()
242 Если (const TSharedPtr<FChaosVDScene> Scene = SceneWeakPtr.Pin())
244   Если (Scene->OnParticleDetailsExtraDataRefreshRequested().IsBound())
246     Если (TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData = CurrentObservedParticle->GetParticleData())
248       Объявляет — const int32 SolverID = ParticleData->SolverID;
249       Объявляет — const int32 ParticleID = ParticleData->ParticleIndex;
250       Если (SolverID != INDEX_NONE && ParticleID != INDEX_NONE)
252         Объявляет — bool bNeedsFullRebuild = false;
253         Вызывает Scene->OnParticleDetailsExtraDataRefreshRequested().Broadcast(SolverID, ParticleID, bNeedsFullRebuild)
255         Если (bNeedsFullRebuild && CachedDetailBuilder && !bIsInsideCustomizeDetails)
257           Объявляет — IDetailLayoutBuilder* BuilderToRefresh = CachedDetailBuilder;
258           Записывает в CachedDetailBuilder значение nullptr
259           Вызывает BuilderToRefresh->ForceRefreshDetails()
```

<a id="sym-119695"></a>

## FChaosVDSceneParticleCustomization::HandleSceneUpdated::__anon3c2a68e20202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 207 · function

```
FChaosVDSceneParticleCustomization::HandleSceneUpdated::__anon3c2a68e20202(const TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle)
```

Лямбда AST · строки 207–212

```
206 Захват лямбды — [this, SelectedGeometryInstance]
208 Если (MeshDataHandle == SelectedGeometryInstance)
210   Записывает в CachedGeometryDataInstanceCopy значение MeshDataHandle->GetState()
```

<a id="sym-119696"></a>

## FChaosVDSceneParticleCustomization::GetCollisionDataButtonEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 267 · function

```
bool FChaosVDSceneParticleCustomization::GetCollisionDataButtonEnabled() const
```

AST · строки 267–270

```
269 Возвращает CurrentObservedParticle && CurrentObservedParticle->HasCollisionData()
```

<a id="sym-119697"></a>

## FChaosVDSceneParticleCustomization::ShowCollisionDataForSelectedObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 272 · function

```
FReply FChaosVDSceneParticleCustomization::ShowCollisionDataForSelectedObject()
```

AST · строки 272–299

```
274 Если (!CurrentObservedParticle)
276   Возвращает FReply::Handled()
279 Объявляет — TSharedPtr<SChaosVDMainTab> OwningTabPtr = MainTabWeakPtr.Pin();
280 Если (!OwningTabPtr.IsValid())
282   Возвращает FReply::Handled()
285 Если (const TSharedPtr<FChaosVDCollisionDataDetailsTab> CollisionDataTab = OwningTabPtr->GetTabSpawnerInstance<FChaosVDCollisionDataDetailsTab>(FChaosVDTabID::CollisionDataDetails).Pin())
287   Если (const TSharedPtr<FTabManager> TabManager = OwningTabPtr->GetTabManager())
289     Вызывает TabManager->TryInvokeTab(FChaosVDTabID::CollisionDataDetails)
291     Если (const TSharedPtr<SChaosVDCollisionDataInspector> CollisionInspector = CollisionDataTab->GetCollisionInspectorInstance().Pin())
293       Вызывает CollisionInspector->SetCollisionDataListToInspect(CurrentObservedParticle->GetCollisionData())
298 Возвращает FReply::Handled()
```

<a id="sym-119698"></a>

## MakeParticleDetailsPanelLabel

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 304 · function

```
FText MakeParticleDetailsPanelLabel(const FChaosVDSceneParticle * Particle,const TSharedPtr<SChaosVDMainTab> & MainTab)
```

AST · строки 304–350

```
306 Объявляет — const TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData = Particle ? Particle->GetParticleData() : nullptr;
307 Если (!ParticleData)
309   Возвращает LOCTEXT("DetailsPanel", "Details")
312 Объявляет — TSharedPtr<FChaosVDScene> Scene = MainTab ? MainTab->GetChaosVDEngineInstance()->GetCurrentScene() : nullptr;
314 Объявляет — FName SolverName;
315 Если (Scene)
317   Если (AChaosVDSolverInfoActor* SolverActor = Scene->GetSolverInfoActor(ParticleData->SolverID))
319     Записывает в SolverName значение SolverActor->GetSolverName()
323 Объявляет — FName OwnerName;
324 Если (const TSharedPtr<FChaosVDParticleMetadata>& Metadata = ParticleData->GetMetadataInstance())
326   Записывает в OwnerName значение Metadata->OwnerName
329 Если (SolverName.IsNone() && OwnerName.IsNone())
331   Возвращает LOCTEXT("DetailsPanel", "Details")
336 Объявляет — FString LabelStr;
337 Если (!SolverName.IsNone())
339   Записывает в LabelStr значение SolverName.ToString()
341 Если (!OwnerName.IsNone())
343   Если (!LabelStr.IsEmpty())
345     Обновляет LabelStr операцией += с TEXT(" | ")
347   Обновляет LabelStr операцией += с OwnerName.ToString()
349 Возвращает FText::FromString(LabelStr)
```

<a id="sym-119699"></a>

## FChaosVDSceneParticleCustomization::OpenNewDetailsPanel

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 352 · function

```
FReply FChaosVDSceneParticleCustomization::OpenNewDetailsPanel()
```

AST · строки 352–381

```
354 Если (!CurrentObservedParticle)
356   Возвращает FReply::Handled()
359 Объявляет — TSharedPtr<SChaosVDMainTab> OwningTabPtr = MainTabWeakPtr.Pin();
360 Если (!OwningTabPtr.IsValid())
362   Возвращает FReply::Handled()
365 Если (TSharedPtr<FChaosVDIndependentDetailsPanelManager> IndependentDetailsPanelManager = OwningTabPtr->GetIndependentDetailsPanelManager())
367   Если (TSharedPtr<FChaosVDStandAloneObjectDetailsTab> DetailsTab = IndependentDetailsPanelManager->GetAvailableStandAloneDetailsPanelTab())
369     Вызывает DetailsTab->SetStructToInspect(CurrentObservedParticle)
370     Вызывает DetailsTab->UpdateTabLabel(MakeParticleDetailsPanelLabel(CurrentObservedParticle, OwningTabPtr))
372     Возвращает FReply::Handled()
374   Иначе
376     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("OpenDetailsPanelError", "No (selection independent) Details Panel slot available.\n\nPlease close a panel and try again."))
380 Возвращает FReply::Handled()
```

<a id="sym-119700"></a>

## FChaosVDSceneParticleCustomization::ResetCachedView

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 383 · function

```
void FChaosVDSceneParticleCustomization::ResetCachedView()
```

AST · строки 383–394

```
385 Если (CurrentObservedParticle)
387   Вызывает CurrentObservedParticle->ParticleDestroyedDelegate.Unbind()
390 Записывает в CurrentObservedParticle значение nullptr
391 Записывает в CachedParticleData значение FChaosVDParticleDataWrapper()
392 Записывает в CachedGeometryDataInstanceCopy значение FChaosVDMeshDataInstanceState()
393 Записывает в CachedParticleMetadata значение FChaosVDParticleMetadata()
```

<a id="sym-119701"></a>

## FChaosVDSceneParticleCustomization::RegisterCVDScene

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 396 · function

```
void FChaosVDSceneParticleCustomization::RegisterCVDScene(const TSharedPtr<FChaosVDScene> & InScene)
```

AST · строки 396–413

```
398 Объявляет — TSharedPtr<FChaosVDScene> CurrentScene = SceneWeakPtr.Pin();
399 Если (InScene != CurrentScene)
401   Если (CurrentScene)
403     Вызывает CurrentScene->OnSceneUpdated().RemoveAll(this)
406   Если (InScene)
408     Вызывает InScene->OnSceneUpdated().AddSP(this, &FChaosVDSceneParticleCustomization::HandleSceneUpdated)
411   Записывает в SceneWeakPtr значение InScene
```

<a id="sym-119702"></a>

## MakeCVDDetailsButton

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 415 · function

```
TSharedRef<SWidget> MakeCVDDetailsButton(const FText & Tooltip,const FText & Label,FOnClicked OnClicked,TAttribute<bool> IsEnabled=true)
```

AST · строки 415–443

```
417 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(12.0f, 7.0f, 12.0f, 7.0f) .FillWidth(1.0f) [ SNew(SButton) .ToolTip(SNew(SToolTip).Text(Tooltip)) .IsEnabled(IsEnabled) .ContentPadding(FMargin(0, 5.f, 0, 4.f)) .OnClicked(OnClicked) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(3, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallButtonText") .Text(Label) ] ] ]
```

<a id="sym-119703"></a>

## FChaosVDSceneParticleCustomization::GenerateShowCollisionDataButton

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 445 · function

```
TSharedPtr<SWidget> FChaosVDSceneParticleCustomization::GenerateShowCollisionDataButton()
```

AST · строки 445–452

```
447 Возвращает MakeCVDDetailsButton( LOCTEXT("OpenCollisionDataDesc", "Click here to open the collision data for this particle on the collision data inspector."), LOCTEXT("ShowCollisionDataOnInspector", "Show Collision Data in Inspector"), FOnClicked::CreateRaw(this, &FChaosVDSceneParticleCustomization::ShowCollisionDataForSelectedObject), TAttribute<bool>::CreateRaw(this, &FChaosVDSceneParticleCustomization::GetCollisionDataButtonEnabled))
```

<a id="sym-119704"></a>

## FChaosVDSceneParticleCustomization::GenerateOpenInNewDetailsPanelButton

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 454 · function

```
TSharedPtr<SWidget> FChaosVDSceneParticleCustomization::GenerateOpenInNewDetailsPanelButton()
```

AST · строки 454–460

```
456 Возвращает MakeCVDDetailsButton( LOCTEXT("OpenDetailsPanelDesc", "Click here to open a new (selection independent) details panel for this particle."), LOCTEXT("OpenDetailsPanelText", "Show Data in New Panel"), FOnClicked::CreateRaw(this, &FChaosVDSceneParticleCustomization::OpenNewDetailsPanel))
```

<a id="sym-119705"></a>

## FChaosVDSceneParticleCustomization::UpdateObserverParticlePtr

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 462 · function

```
void FChaosVDSceneParticleCustomization::UpdateObserverParticlePtr(FChaosVDSceneParticle * NewObservedParticle)
```

AST · строки 462–478

```
464 Если (CurrentObservedParticle)
466   Вызывает CurrentObservedParticle->ParticleDestroyedDelegate.Unbind()
469 Если (NewObservedParticle)
471   Вызывает NewObservedParticle->ParticleDestroyedDelegate.BindSP(this, &FChaosVDSceneParticleCustomization::HandleObservedParticleInstanceDestroyed)
472   Записывает в CurrentObservedParticle значение NewObservedParticle
474 Иначе
476   Вызывает ResetCachedView()
```

<a id="sym-119706"></a>

## FChaosVDSceneParticleCustomization::HandleObservedParticleInstanceDestroyed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.cpp, строка 481 · function

```
void FChaosVDSceneParticleCustomization::HandleObservedParticleInstanceDestroyed()
```

Передаёт управление ResetCachedView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает ResetCachedView()
```

<a id="sym-119707"></a>

## FChaosVDSceneParticleCustomization::FChaosVDSceneParticleCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 22 · prototype

```
FChaosVDSceneParticleCustomization::FChaosVDSceneParticleCustomization(const TWeakPtr<SChaosVDMainTab> & InMainTab)
```

[Разбор связанной реализации](symbols-0120.md#sym-119688)

<a id="sym-119708"></a>

## FChaosVDSceneParticleCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 28 · prototype

```
TSharedRef<IDetailCustomization> FChaosVDSceneParticleCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> InMainTab)
```

[Разбор связанной реализации](symbols-0120.md#sym-119690)

<a id="sym-119709"></a>

## FChaosVDSceneParticleCustomization::CustomizeDetails

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 30 · prototype

```
void FChaosVDSceneParticleCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0120.md#sym-119692)

<a id="sym-119710"></a>

## FChaosVDSceneParticleCustomization::AddParticleDataButtons

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 34 · prototype

```
void FChaosVDSceneParticleCustomization::AddParticleDataButtons(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0120.md#sym-119691)

<a id="sym-119711"></a>

## FChaosVDSceneParticleCustomization::AddExternalStructure

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 37 · prototype

```
TSharedPtr<IPropertyHandle> FChaosVDSceneParticleCustomization::AddExternalStructure(TStruct & CachedStruct,IDetailLayoutBuilder & DetailBuilder,FName CategoryName,const FText & InPropertyName)
```

[Разбор связанной реализации](symbols-0120.md#sym-119722)

<a id="sym-119712"></a>

## FChaosVDSceneParticleCustomization::ResetCachedView

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 43 · prototype

```
void FChaosVDSceneParticleCustomization::ResetCachedView()
```

[Разбор связанной реализации](symbols-0120.md#sym-119700)

<a id="sym-119713"></a>

## FChaosVDSceneParticleCustomization::RegisterCVDScene

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 45 · prototype

```
void FChaosVDSceneParticleCustomization::RegisterCVDScene(const TSharedPtr<FChaosVDScene> & InScene)
```

[Разбор связанной реализации](symbols-0120.md#sym-119701)

<a id="sym-119714"></a>

## FChaosVDSceneParticleCustomization::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 47 · prototype

```
void FChaosVDSceneParticleCustomization::HandleSceneUpdated()
```

[Разбор связанной реализации](symbols-0120.md#sym-119694)

<a id="sym-119715"></a>

## FChaosVDSceneParticleCustomization::GetCollisionDataButtonEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 49 · prototype

```
bool FChaosVDSceneParticleCustomization::GetCollisionDataButtonEnabled() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119696)

<a id="sym-119716"></a>

## FChaosVDSceneParticleCustomization::ShowCollisionDataForSelectedObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 51 · prototype

```
FReply FChaosVDSceneParticleCustomization::ShowCollisionDataForSelectedObject()
```

[Разбор связанной реализации](symbols-0120.md#sym-119697)

<a id="sym-119717"></a>

## FChaosVDSceneParticleCustomization::OpenNewDetailsPanel

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 52 · prototype

```
FReply FChaosVDSceneParticleCustomization::OpenNewDetailsPanel()
```

[Разбор связанной реализации](symbols-0120.md#sym-119699)

<a id="sym-119718"></a>

## FChaosVDSceneParticleCustomization::GenerateShowCollisionDataButton

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 54 · prototype

```
TSharedPtr<SWidget> FChaosVDSceneParticleCustomization::GenerateShowCollisionDataButton()
```

[Разбор связанной реализации](symbols-0120.md#sym-119703)

<a id="sym-119719"></a>

## FChaosVDSceneParticleCustomization::GenerateOpenInNewDetailsPanelButton

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 55 · prototype

```
TSharedPtr<SWidget> FChaosVDSceneParticleCustomization::GenerateOpenInNewDetailsPanelButton()
```

[Разбор связанной реализации](symbols-0120.md#sym-119704)

<a id="sym-119720"></a>

## FChaosVDSceneParticleCustomization::UpdateObserverParticlePtr

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 57 · prototype

```
void FChaosVDSceneParticleCustomization::UpdateObserverParticlePtr(FChaosVDSceneParticle * NewObservedParticle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119705)

<a id="sym-119721"></a>

## FChaosVDSceneParticleCustomization::HandleObservedParticleInstanceDestroyed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 59 · prototype

```
void FChaosVDSceneParticleCustomization::HandleObservedParticleInstanceDestroyed()
```

[Разбор связанной реализации](symbols-0120.md#sym-119706)

<a id="sym-119722"></a>

## FChaosVDSceneParticleCustomization::AddExternalStructure

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneParticleCustomization.h, строка 83 · function

```
TSharedPtr<IPropertyHandle> FChaosVDSceneParticleCustomization::AddExternalStructure(TStruct & CachedStruct,IDetailLayoutBuilder & DetailBuilder,FName CategoryName,const FText & InPropertyName)
```

AST · строки 83–104

```
85 Вызывает DetailBuilder.EditCategory(CategoryName, FText::GetEmpty(), ECategoryPriority::Important)
86 Объявляет — IDetailCategoryBuilder& CVDMainCategoryBuilder = DetailBuilder.EditCategory(CategoryName).InitiallyCollapsed(false);
88 Объявляет — const TSharedPtr<FStructOnScope> DataView = MakeShared<FStructOnScope>(TStruct::StaticStruct(), reinterpret_cast<uint8*>(&CachedStruct));
90 Объявляет — FAddPropertyParams AddParams;
91 Вызывает AddParams.CreateCategoryNodes(true)
93 Если (IDetailPropertyRow* PropertyRow = CVDMainCategoryBuilder.AddExternalStructureProperty(DataView, NAME_None, EPropertyLocation::Default, AddParams))
95   Вызывает PropertyRow->ShouldAutoExpand(true)
96   Вызывает PropertyRow->DisplayName(InPropertyName)
99   Вызывает PropertyRow->OverrideResetToDefault(FResetToDefaultOverride::Hide(/* bPropagateToChildren= */ true))
100   Возвращает PropertyRow->GetPropertyHandle()
103 Возвращает nullptr
```

<a id="sym-119723"></a>

## FChaosVDSceneQueryDataInspectorTab::~FChaosVDSceneQueryDataInspectorTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneQueryDataInspectorTab.cpp, строка 12 · function

```
FChaosVDSceneQueryDataInspectorTab::~FChaosVDSceneQueryDataInspectorTab()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-119724"></a>

## FChaosVDSceneQueryDataInspectorTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneQueryDataInspectorTab.cpp, строка 16 · function

```
TSharedRef<SDockTab> FChaosVDSceneQueryDataInspectorTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 16–41

```
18 Объявляет — TSharedRef<SDockTab> DetailsPanelTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("SceneQueryInspectorTab", "Scene Query Data Inspector")) .ToolTipText(LOCTEXT("SceneQueryInspectorTabTip", "See the details of the any scene query selected in the viewport"));
24 Если (const TSharedPtr<SChaosVDMainTab> MainTabPtr = OwningTabWidget.Pin())
26   Вызывает DetailsPanelTab->SetContent ( SAssignNew(SceneQueryDataInspector, SChaosVDSceneQueryDataInspector, GetChaosVDScene(), MainTabPtr.ToSharedRef()) )
31 Иначе
33   Вызывает DetailsPanelTab->SetContent(GenerateErrorWidget())
36 Вызывает DetailsPanelTab->SetTabIcon(FChaosVDStyle::Get().GetBrush("SceneQueriesInspectorIcon"))
38 Вызывает HandleTabSpawned(DetailsPanelTab)
40 Возвращает DetailsPanelTab
```

<a id="sym-119725"></a>

## FChaosVDSceneQueryDataInspectorTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneQueryDataInspectorTab.cpp, строка 43 · function

```
void FChaosVDSceneQueryDataInspectorTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

AST · строки 43–48

```
45 Вызывает FChaosVDTabSpawnerBase::HandleTabClosed(InTabClosed)
47 Вызывает SceneQueryDataInspector.Reset()
```

<a id="sym-119726"></a>

## FChaosVDSceneQueryDataInspectorTab::FChaosVDSceneQueryDataInspectorTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneQueryDataInspectorTab.h, строка 14 · function

```
FChaosVDSceneQueryDataInspectorTab::FChaosVDSceneQueryDataInspectorTab(const FName & InTabID,const TSharedPtr<FTabManager> & InTabManager,const TWeakPtr<SChaosVDMainTab> & InOwningTabWidget)
```

AST · строки 14–17

```
15 Инициализирует — : FChaosVDTabSpawnerBase(InTabID, InTabManager, InOwningTabWidget)
16 Пустое тело функции.
```

<a id="sym-119727"></a>

## FChaosVDSceneQueryDataInspectorTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneQueryDataInspectorTab.h, строка 20 · prototype

```
TSharedRef<SDockTab> FChaosVDSceneQueryDataInspectorTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0120.md#sym-119724)

<a id="sym-119728"></a>

## FChaosVDSceneQueryDataInspectorTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneQueryDataInspectorTab.h, строка 21 · prototype

```
void FChaosVDSceneQueryDataInspectorTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

[Разбор связанной реализации](symbols-0120.md#sym-119725)

<a id="sym-119729"></a>

## FChaosVDSceneQueryDataInspectorTab::GetSceneQueryDataInspectorInstance

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneQueryDataInspectorTab.h, строка 23 · function

```
TWeakPtr<SChaosVDSceneQueryDataInspector> FChaosVDSceneQueryDataInspectorTab::GetSceneQueryDataInspectorInstance() const
```

AST · строки 23–23

```
23 Возвращает SceneQueryDataInspector
```

<a id="sym-119730"></a>

## FChaosVDSceneSelectionObserver::FChaosVDSceneSelectionObserver

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneSelectionObserver.cpp, строка 7 · function

```
FChaosVDSceneSelectionObserver::FChaosVDSceneSelectionObserver()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-119731"></a>

## FChaosVDSceneSelectionObserver::~FChaosVDSceneSelectionObserver

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneSelectionObserver.cpp, строка 11 · function

```
FChaosVDSceneSelectionObserver::~FChaosVDSceneSelectionObserver()
```

AST · строки 11–18

```
13 Если (ObservedSelection.IsValid())
15   Вызывает ObservedSelection->OnPreChange().RemoveAll(this)
16   Вызывает ObservedSelection->OnChanged().RemoveAll(this)
```

<a id="sym-119732"></a>

## FChaosVDSceneSelectionObserver::RegisterSelectionSetObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneSelectionObserver.cpp, строка 20 · function

```
void FChaosVDSceneSelectionObserver::RegisterSelectionSetObject(UTypedElementSelectionSet * SelectionSetObject)
```

AST · строки 20–34

```
22 Если (ObservedSelection.IsValid())
24   Вызывает ObservedSelection->OnPreChange().RemoveAll(this)
25   Вызывает ObservedSelection->OnChanged().RemoveAll(this)
28 Если (SelectionSetObject)
30   Записывает в ObservedSelection значение TWeakObjectPtr<UTypedElementSelectionSet>(SelectionSetObject)
31   Вызывает ObservedSelection->OnPreChange().AddRaw(this, &FChaosVDSceneSelectionObserver::HandlePreSelectionChange)
32   Вызывает ObservedSelection->OnChanged().AddRaw(this, &FChaosVDSceneSelectionObserver::HandlePostSelectionChange)
```

<a id="sym-119733"></a>

## FChaosVDSceneStreaming::FChaosVDSceneStreaming

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 15 · function

```
FChaosVDSceneStreaming::FChaosVDSceneStreaming()
```

AST · строки 15–19

```
17 Вызывает UpdateStreamingQueryShape()
18 Вызывает StreamingAccelerationStructure.SetTreeToDynamic()
```

<a id="sym-119734"></a>

## FChaosVDSceneStreaming::~FChaosVDSceneStreaming

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 21 · function

```
FChaosVDSceneStreaming::~FChaosVDSceneStreaming()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-119735"></a>

## FChaosVDSceneStreaming::Initialize

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 25 · function

```
void FChaosVDSceneStreaming::Initialize()
```

AST · строки 25–33

```
27 Если (UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
29   Вызывает Settings->OnSettingsChanged().AddRaw(this, &FChaosVDSceneStreaming::HandleSettingsChanged)
31   Вызывает HandleSettingsChanged(Settings)
```

<a id="sym-119736"></a>

## FChaosVDSceneStreaming::DeInitialize

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 35 · function

```
void FChaosVDSceneStreaming::DeInitialize()
```

AST · строки 35–43

```
37 Если (UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
39   Вызывает Settings->OnSettingsChanged().RemoveAll(this)
42 Вызывает Reset()
```

<a id="sym-119737"></a>

## FChaosVDSceneStreaming::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 45 · function

```
bool FChaosVDSceneStreaming::Tick(float DeltaTime)
```

AST · строки 45–86

```
47 Если (!bIsStreamingSystemEnabled)
49   Возвращает true
52 Если (bProcessPendingOperationsQueueInWorkerThread && CurrentProcessingTaskHandle.IsCompleted() && !PendingOperationsPerParticle.IsEmpty())
54   Записывает в CurrentProcessingTaskHandle значение UE::Tasks::Launch(TEXT("UpdatingCVDStreamingAccel"), [this]() { ProcessPendingOperations(); })
60 Если (!bProcessPendingOperationsQueueInWorkerThread)
62   Вызывает ProcessPendingOperations()
66 Объявляет — bool bHasDirtyFlags = false;
68 Объявляет — FReadScopeLock ReadLock(DirtyFlagsLock);
69 Записывает в bHasDirtyFlags значение DirtyFlags != EChaosVDStreamingDirtyFlags::None
72 Объявляет — const bool bIsOverTheThreshold = LastStreamingLocationUpdate.IsSet() ? FVector::Distance(CurrentStreamingSourceLocation, LastStreamingLocationUpdate.GetValue()) > MovementThreshold : true;
73 Если (bIsOverTheThreshold || bHasDirtyFlags)
76   Объявляет — FWriteScopeLock WriteLock(DirtyFlagsLock);
77   Записывает в DirtyFlags значение EChaosVDStreamingDirtyFlags::None
80   Записывает в LastStreamingLocationUpdate значение CurrentStreamingSourceLocation
81   Вызывает UpdateStreamingState()
85 Возвращает true
```

<a id="sym-119738"></a>

## FChaosVDSceneStreaming::Tick::__anon4d946f9f0102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 55 · function

```
FChaosVDSceneStreaming::Tick::__anon4d946f9f0102()
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this]
56 Вызывает ProcessPendingOperations()
```

<a id="sym-119739"></a>

## FChaosVDSceneStreaming::EnqueuePendingTrackingOperation

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 88 · function

```
void FChaosVDSceneStreaming::EnqueuePendingTrackingOperation(const FPendingTrackingOperation && Operation)
```

AST · строки 88–96

```
90 Если (!bIsStreamingSystemEnabled)
92   Завершает вызов без значения
95 Вызывает PendingOperationsPerParticle.Enqueue(Operation)
```

<a id="sym-119740"></a>

## FChaosVDSceneStreaming::EnqueuePendingTrackingOperation

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 98 · function

```
void FChaosVDSceneStreaming::EnqueuePendingTrackingOperation(const TSharedRef<FChaosVDBaseSceneObject> & InSceneObject,FPendingTrackingOperation::EType Type)
```

AST · строки 98–106

```
100 Если (!bIsStreamingSystemEnabled)
102   Завершает вызов без значения
105 Вызывает PendingOperationsPerParticle.Enqueue(CreateStreamingTrackingOperation(InSceneObject, FPendingTrackingOperation::EType::AddOrUpdate))
```

<a id="sym-119741"></a>

## FChaosVDSceneStreaming::UpdateStreamingSourceLocation

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 108 · function

```
void FChaosVDSceneStreaming::UpdateStreamingSourceLocation(const FVector & NewLocation)
```

AST · строки 108–112

```
110 Записывает в CurrentStreamingSourceLocation значение NewLocation
111 Записывает в SteamingViewBox значение SteamingViewBox.MoveTo(NewLocation)
```

<a id="sym-119742"></a>

## FChaosVDSceneStreaming::IsInStreamingRange

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 114 · function

```
bool FChaosVDSceneStreaming::IsInStreamingRange(const FBox & Bounds) const
```

AST · строки 114–122

```
116 Если (bIsStreamingSystemEnabled)
118   Возвращает Bounds.IsValid ? SteamingViewBox.Intersect(Bounds) : false
121 Возвращает true
```

<a id="sym-119743"></a>

## FChaosVDSceneStreaming::UpdateStreamingStateForObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 124 · function

```
void FChaosVDSceneStreaming::UpdateStreamingStateForObject(const TSharedRef<FChaosVDBaseSceneObject> & InSceneObject) const
```

AST · строки 124–140

```
126 Если (IsInStreamingRange(InSceneObject->GetStreamingBounds()))
128   Если (InSceneObject->GetStreamingState() == FChaosVDSceneParticle::EStreamingState::Hidden)
130     Вызывает InSceneObject->SetStreamingState(FChaosVDSceneParticle::EStreamingState::Visible)
133 Иначе
135   Если (InSceneObject->GetStreamingState() == FChaosVDSceneParticle::EStreamingState::Visible)
137     Вызывает InSceneObject->SetStreamingState(FChaosVDSceneParticle::EStreamingState::Hidden)
```

<a id="sym-119744"></a>

## FChaosVDSceneStreaming::CreateStreamingTrackingOperation

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 142 · function

```
FChaosVDSceneStreaming::FPendingTrackingOperation FChaosVDSceneStreaming::CreateStreamingTrackingOperation(const TSharedRef<FChaosVDBaseSceneObject> & InSceneObject,FPendingTrackingOperation::EType Type)
```

AST · строки 142–145

```
144 Возвращает {.Bounds = InSceneObject->GetStreamingBounds(), .ObjectID = InSceneObject->GetStreamingID(), .OperationType = Type }
```

<a id="sym-119745"></a>

## FChaosVDSceneStreaming::Reset

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 147 · function

```
void FChaosVDSceneStreaming::Reset()
```

AST с фрагментами · строки 147–162

```
149 Вызывает ensure(IsInGameThread())
151 Объявляет — constexpr double TimeoutSeconds = 10.0;
152 Если (!ensure(CurrentProcessingTaskHandle.Wait(FTimespan::FromSeconds(TimeoutSeconds))))
154   Вызывает UE_LOGF(LogChaosVDEditor, Error, "Failed to cancel pending operations processing queue after [%f]", TimeoutSeconds)
158 Объявляет — FWriteScopeLock WriteLock(StreamingAccelerationOperationsLock);
159 Вызывает StreamingAccelerationStructure.Reset()
160 Вызывает StreamingAccelerationStructure.SetTreeToDynamic()
```

<a id="sym-119746"></a>

## FChaosVDSceneStreaming::SetStreamingDataSource

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 164 · function

```
void FChaosVDSceneStreaming::SetStreamingDataSource(IChaosVDStreamingDataSource * InStreamingDataSource)
```

Выполняет присваивание StreamingDataSource из InStreamingDataSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–167

```
166 Записывает в StreamingDataSource значение InStreamingDataSource
```

<a id="sym-119747"></a>

## FChaosVDSceneStreaming::SetStreamingEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 169 · function

```
void FChaosVDSceneStreaming::SetStreamingEnabled(bool bNewEnabled)
```

AST · строки 169–187

```
171 Если (bIsStreamingSystemEnabled != bNewEnabled)
173   Если (bNewEnabled)
175     Вызывает ReBuildAccelStructureFromSourceDataArray()
177     Вызывает SetDirtyFlags(EChaosVDStreamingDirtyFlags::StreamingEnabled)
179   Иначе
181     Вызывает PendingOperationsPerParticle.Empty()
182     Вызывает MakeEverythingVisible()
185   Записывает в bIsStreamingSystemEnabled значение bNewEnabled
```

<a id="sym-119748"></a>

## FChaosVDSceneStreaming::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 189 · function

```
void FChaosVDSceneStreaming::HandleSettingsChanged(UObject * SettingsObject)
```

AST · строки 189–207

```
191 Если (UChaosVDGeneralSettings* Settings = Cast<UChaosVDGeneralSettings>(SettingsObject))
193   Если (StreamingExtent != Settings->StreamingBoxExtentSize)
195     Вызывает SetStreamingExtent(Settings->StreamingBoxExtentSize)
198   Если (bProcessPendingOperationsQueueInWorkerThread && !Settings->bProcessPendingOperationsQueueInWorkerThread)
200     Вызывает CurrentProcessingTaskHandle.Wait()
203   Записывает в bProcessPendingOperationsQueueInWorkerThread значение Settings->bProcessPendingOperationsQueueInWorkerThread
205   Вызывает SetStreamingEnabled(Settings->bStreamingSystemEnabled)
```

<a id="sym-119749"></a>

## FChaosVDSceneStreaming::SetDirtyFlags

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 209 · function

```
void FChaosVDSceneStreaming::SetDirtyFlags(EChaosVDStreamingDirtyFlags Flag)
```

AST · строки 209–213

```
211 Объявляет — FWriteScopeLock WriteScopeLock(DirtyFlagsLock);
212 Вызывает EnumAddFlags(DirtyFlags, Flag)
```

<a id="sym-119750"></a>

## FChaosVDSceneStreaming::RemoveDirtyFlag

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 215 · function

```
void FChaosVDSceneStreaming::RemoveDirtyFlag(EChaosVDStreamingDirtyFlags Flag)
```

AST · строки 215–219

```
217 Объявляет — FWriteScopeLock WriteScopeLock(DirtyFlagsLock);
218 Вызывает EnumRemoveFlags(DirtyFlags, Flag)
```

<a id="sym-119751"></a>

## FChaosVDSceneStreaming::ProcessPendingOperations

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 221 · function

```
void FChaosVDSceneStreaming::ProcessPendingOperations()
```

AST · строки 221–242

```
223 Цикл с условием — while (!PendingOperationsPerParticle.IsEmpty())
225   Объявляет — FPendingTrackingOperation PendingOperation;
226   Вызывает PendingOperationsPerParticle.Dequeue(PendingOperation)
229   Объявляет — FWriteScopeLock WriteLock(StreamingAccelerationOperationsLock);
230   Если (PendingOperation.OperationType == FPendingTrackingOperation::EType::AddOrUpdate)
232     Вызывает StreamingAccelerationStructure.UpdateElement(PendingOperation.ObjectID, Chaos::TAABB<double,3>(PendingOperation.Bounds.Min, PendingOperation.Bounds.Max), true)
234   Иначе
234     Если (PendingOperation.OperationType == FPendingTrackingOperation::EType::Remove)
236       Вызывает StreamingAccelerationStructure.RemoveElement(PendingOperation.ObjectID)
240   Вызывает SetDirtyFlags(EChaosVDStreamingDirtyFlags::AccelerationStructure)
```

<a id="sym-119752"></a>

## FChaosVDSceneStreaming::UpdateStreamingState

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 244 · function

```
void FChaosVDSceneStreaming::UpdateStreamingState()
```

AST · строки 244–308

```
246 Если (!StreamingDataSource)
248   Завершает вызов без значения
251 Объявляет — FMemMark StackMarker(FMemStack::Get());
252 Объявляет — TSet<int32> InStreamingRangeObjects;
254 Объявляет — FQueryVisitor Collector(InStreamingRangeObjects);
255 Объявляет — FReadScopeLock ReadLock(StreamingAccelerationOperationsLock);
256 Вызывает StreamingAccelerationStructure.Overlap(Chaos::TAABB<double,3>(SteamingViewBox.Min, SteamingViewBox.Max), Collector)
259 Объявляет — TQueue<TSharedPtr<FChaosVDBaseSceneObject>, EQueueMode::Mpsc> ObjectsThatNeedStreamingStateUpdate;
262 Объявляет — TConstArrayView<TSharedRef<FChaosVDBaseSceneObject>> StreamableObjectsArray = StreamingDataSource->GetStreamableSceneObjects();
263 Объявляет — FReadScopeLock ObjectsReadLock(StreamingDataSource->GetObjectsLock());
265 Вызывает ParallelFor(StreamableObjectsArray.Num(),[&StreamableObjectsArray, &InStreamingRangeObjects, &ObjectsThatNeedStreamingStateUpdate, this](int32 Index) { const TSharedRef<FChaosVDBaseSceneObject>& SceneObject = StreamableObjectsArray[Index]; if (InStreamingRangeObjects.Contains(SceneObject->GetStreamingID())) { if (SceneObject->GetStreamingState() == FChaosVDSceneParticle::EStreamingState::Hidden) { SceneObject->SetStreamingState(FChaosVDSceneParticle::EStreamingState::Visible); ObjectsThatNeedStreamingStateUpdate.Enqueue(SceneObject); } } else { if (SceneObject->GetStreamingState() == FChaosVDSceneParticle::EStreamingState::Visible) { SceneObject->SetStreamingState(FChaosVDSceneParticle::EStreamingState::Hidden); ObjectsThatNeedStreamingStateUpdate.Enqueue(SceneObject); } } })
288 Объявляет — bool bWasStreamingUpdated = !ObjectsThatNeedStreamingStateUpdate.IsEmpty();
290 Цикл с условием — while (!ObjectsThatNeedStreamingStateUpdate.IsEmpty())
292   Объявляет — TSharedPtr<FChaosVDBaseSceneObject> SceneObject;
293   Вызывает ObjectsThatNeedStreamingStateUpdate.Dequeue(SceneObject)
295   Если (SceneObject)
297     Вызывает SceneObject->SyncStreamingState()
301 Если (bWasStreamingUpdated)
303   Если (TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
305     Вызывает ScenePtr->RequestUpdate()
```

<a id="sym-119753"></a>

## FChaosVDSceneStreaming::UpdateStreamingState::__anon4d946f9f0202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 266 · function

```
FChaosVDSceneStreaming::UpdateStreamingState::__anon4d946f9f0202(int32 Index)
```

Лямбда AST · строки 266–285

```
265 Захват лямбды — [&StreamableObjectsArray, &InStreamingRangeObjects, &ObjectsThatNeedStreamingStateUpdate, this]
267 Объявляет — const TSharedRef<FChaosVDBaseSceneObject>& SceneObject = StreamableObjectsArray[Index];
269 Если (InStreamingRangeObjects.Contains(SceneObject->GetStreamingID()))
271   Если (SceneObject->GetStreamingState() == FChaosVDSceneParticle::EStreamingState::Hidden)
273     Вызывает SceneObject->SetStreamingState(FChaosVDSceneParticle::EStreamingState::Visible)
274     Вызывает ObjectsThatNeedStreamingStateUpdate.Enqueue(SceneObject)
277 Иначе
279   Если (SceneObject->GetStreamingState() == FChaosVDSceneParticle::EStreamingState::Visible)
281     Вызывает SceneObject->SetStreamingState(FChaosVDSceneParticle::EStreamingState::Hidden)
282     Вызывает ObjectsThatNeedStreamingStateUpdate.Enqueue(SceneObject)
```

<a id="sym-119754"></a>

## FChaosVDSceneStreaming::SetStreamingExtent

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 310 · function

```
void FChaosVDSceneStreaming::SetStreamingExtent(float NewExtent)
```

AST · строки 310–314

```
312 Записывает в StreamingExtent значение NewExtent
313 Вызывает UpdateStreamingQueryShape()
```

<a id="sym-119755"></a>

## FChaosVDSceneStreaming::UpdateStreamingQueryShape

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 316 · function

```
void FChaosVDSceneStreaming::UpdateStreamingQueryShape()
```

AST · строки 316–321

```
318 Записывает в SteamingViewBox значение FBox(ForceInitToZero).ExpandBy(StreamingExtent).MoveTo(CurrentStreamingSourceLocation)
320 Вызывает SetDirtyFlags(EChaosVDStreamingDirtyFlags::StreamingExtents)
```

<a id="sym-119756"></a>

## FChaosVDSceneStreaming::ReBuildAccelStructureFromSourceDataArray

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 323 · function

```
void FChaosVDSceneStreaming::ReBuildAccelStructureFromSourceDataArray()
```

AST · строки 323–348

```
325 Вызывает Reset()
327 Если (!StreamingDataSource)
329   Завершает вызов без значения
333 Объявляет — TConstArrayView<TSharedRef<FChaosVDBaseSceneObject>> StreamableObjectsArray = StreamingDataSource->GetStreamableSceneObjects();
334 Объявляет — FReadScopeLock ObjectsReadLock(StreamingDataSource->GetObjectsLock());
336 Объявляет — FWriteScopeLock AccelStructLock(StreamingAccelerationOperationsLock);
337 Перебор — for (const TSharedRef<FChaosVDBaseSceneObject>& SceneObject : StreamableObjectsArray)
339   Объявляет — FBox ObjectStreamingBounds = SceneObject->GetStreamingBounds();
340   Вызывает StreamingAccelerationStructure.UpdateElement(SceneObject->GetStreamingID(), Chaos::TAABB<double, 3>(ObjectStreamingBounds.Min, ObjectStreamingBounds.Max), true)
344 Если (TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
346   Вызывает ScenePtr->RequestUpdate()
```

<a id="sym-119757"></a>

## FChaosVDSceneStreaming::MakeEverythingVisible

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSceneStreaming.cpp, строка 350 · function

```
void FChaosVDSceneStreaming::MakeEverythingVisible()
```

AST · строки 350–377

```
352 Вызывает Reset()
354 Если (!StreamingDataSource)
356   Завершает вызов без значения
360 Объявляет — TConstArrayView<TSharedRef<FChaosVDBaseSceneObject>> StreamableObjectsArray = StreamingDataSource->GetStreamableSceneObjects();
361 Объявляет — FReadScopeLock ObjectsReadLock(StreamingDataSource->GetObjectsLock());
362 Перебор — for (const TSharedRef<FChaosVDBaseSceneObject>& SceneObject : StreamableObjectsArray)
364   Если (SceneObject->GetStreamingState() != FChaosVDSceneParticle::EStreamingState::Visible)
366     Вызывает SceneObject->SetStreamingState(FChaosVDBaseSceneObject::EStreamingState::Visible)
369   Вызывает SceneObject->SyncStreamingState()
373 Если (TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
375   Вызывает ScenePtr->RequestUpdate()
```

<a id="sym-119758"></a>

## FChaosVDSelectionCustomization::DeselectElement

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSelectionCustomization.cpp, строка 7 · function

```
bool FChaosVDSelectionCustomization::DeselectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 7–17

```
9 Объявляет — const bool bSelectionChanged = FTypedElementSelectionCustomization::DeselectElement(InElementSelectionHandle, InSelectionSet, InSelectionOptions);
11 Если (TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
13   Вызывает ScenePtr->HandleDeSelectElement(InElementSelectionHandle, InSelectionSet, InSelectionOptions)
16 Возвращает bSelectionChanged
```

<a id="sym-119759"></a>

## FChaosVDSelectionCustomization::SelectElement

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSelectionCustomization.cpp, строка 20 · function

```
bool FChaosVDSelectionCustomization::SelectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

AST · строки 20–31

```
22 Объявляет — const bool bSelectionChanged = FTypedElementSelectionCustomization::SelectElement(InElementSelectionHandle, InSelectionSet, InSelectionOptions);
25 Если (TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
27   Вызывает ScenePtr->HandleSelectElement(InElementSelectionHandle, InSelectionSet, InSelectionOptions)
30 Возвращает bSelectionChanged
```

<a id="sym-119760"></a>

## FChaosVDSelectionCustomization::FChaosVDSelectionCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSelectionCustomization.h, строка 13 · function

```
FChaosVDSelectionCustomization::FChaosVDSelectionCustomization(const TWeakPtr<FChaosVDScene> & InScene)
```

AST · строки 13–15

```
13 Инициализирует — : SceneWeakPtr(InScene)
14 Пустое тело функции.
```

<a id="sym-119761"></a>

## FChaosVDSelectionCustomization::DeselectElement

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSelectionCustomization.h, строка 17 · prototype

```
bool FChaosVDSelectionCustomization::DeselectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-0120.md#sym-119758)

<a id="sym-119762"></a>

## FChaosVDSelectionCustomization::SelectElement

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSelectionCustomization.h, строка 18 · prototype

```
bool FChaosVDSelectionCustomization::SelectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-0120.md#sym-119759)

<a id="sym-119763"></a>

## FChaosVDSettingsManager::FChaosVDSettingsManager

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSettingsManager.cpp, строка 9 · function

```
FChaosVDSettingsManager::FChaosVDSettingsManager()
```

AST · строки 9–12

```
11 Записывает в SettingsOuter значение NewObject<UChaosVDSettingsObjectsOuter>()
```

<a id="sym-119764"></a>

## FChaosVDSettingsManager::AddReferencedObjects

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSettingsManager.cpp, строка 14 · function

```
void FChaosVDSettingsManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 14–18

```
16 Вызывает Collector.AddReferencedObject(SettingsOuter)
17 Вызывает Collector.AddStableReferenceMap(AvailableSettingsObject)
```

<a id="sym-119765"></a>

## FChaosVDSettingsManager::GetReferencerName

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSettingsManager.cpp, строка 20 · function

```
FString FChaosVDSettingsManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FChaosVDSettingsManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TEXT("FChaosVDSettingsManager")
```

<a id="sym-119766"></a>

## FChaosVDSettingsManager::Get

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSettingsManager.cpp, строка 25 · function

```
FChaosVDSettingsManager & FChaosVDSettingsManager::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает TLazySingleton<FChaosVDSettingsManager>::Get()
```

<a id="sym-119767"></a>

## FChaosVDSettingsManager::TryGet

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSettingsManager.cpp, строка 30 · function

```
FChaosVDSettingsManager * FChaosVDSettingsManager::TryGet()
```

AST · строки 30–33

```
32 Возвращает TLazySingleton<FChaosVDSettingsManager>::TryGet()
```

<a id="sym-119768"></a>

## FChaosVDSettingsManager::TearDown

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSettingsManager.cpp, строка 35 · function

```
void FChaosVDSettingsManager::TearDown()
```

AST · строки 35–38

```
37 Вызывает TLazySingleton<FChaosVDSettingsManager>::TearDown()
```

<a id="sym-119769"></a>

## FChaosVDSettingsManager::GetSettingsObject

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSettingsManager.cpp, строка 40 · function

```
UChaosVDSettingsObjectBase * FChaosVDSettingsManager::GetSettingsObject(UClass * SettingsClass)
```

AST · строки 40–55

```
42 Если (TObjectPtr<UChaosVDSettingsObjectBase>* ObjectPtrPtr = AvailableSettingsObject.Find(SettingsClass))
44   Возвращает ObjectPtrPtr->Get()
47 Объявляет — UChaosVDSettingsObjectBase* NewSettingsObject = NewObject<UChaosVDSettingsObjectBase>(SettingsOuter, SettingsClass);
50 Вызывает NewSettingsObject->SetFlags(RF_Transactional)
52 Вызывает AvailableSettingsObject.Add(SettingsClass, NewSettingsObject)
54 Возвращает NewSettingsObject
```

<a id="sym-119770"></a>

## FChaosVDSettingsManager::ResetSettings

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSettingsManager.cpp, строка 57 · function

```
void FChaosVDSettingsManager::ResetSettings(UClass * SettingsClass)
```

AST · строки 57–74

```
59 Объявляет — UChaosVDSettingsObjectBase* SettingsObject = GetSettingsObject(SettingsClass);
60 Если (ensure(GConfig && SettingsClass && SettingsObject))
62   Объявляет — FString ConfigFile = SettingsClass->GetConfigName();
63   Объявляет — FStringView Section = SettingsObject->GetConfigSectionName();
65   Вызывает GConfig->EmptySection(Section.GetData(), ConfigFile)
66   Вызывает GConfig->Flush(false)
68   Вызывает FConfigContext::ForceReloadIntoGConfig().Load(*FPaths::GetBaseFilename(ConfigFile))
70   Вызывает RestoreConfigPropertiesValuesFromCDO(SettingsObject)
72   Вызывает SettingsObject->BroadcastSettingsChanged()
```

<a id="sym-119771"></a>

## FChaosVDSettingsManager::RestoreConfigPropertiesValuesFromCDO

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSettingsManager.cpp, строка 76 · function

```
void FChaosVDSettingsManager::RestoreConfigPropertiesValuesFromCDO(UChaosVDSettingsObjectBase * TargetSettingsObject)
```

AST · строки 76–96

```
78 Объявляет — const UChaosVDSettingsObjectBase* CDOSettingsObject = TargetSettingsObject ? GetDefault<UChaosVDSettingsObjectBase>(TargetSettingsObject->GetClass()) : nullptr;
79 Если (!ensure(CDOSettingsObject && TargetSettingsObject))
81   Завершает вызов без значения
84 Цикл — for (FProperty* Property = CDOSettingsObject->GetClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
86   Если (!Property->HasAnyPropertyFlags(CPF_Config) )
88     Переходит к следующей итерации — continue;
91   Объявляет — const void* CDOPropertyAddress = Property->ContainerPtrToValuePtr<void>(CDOSettingsObject);
92   Объявляет — void* TargetPropertyAddr = Property->ContainerPtrToValuePtr<void>(TargetSettingsObject);
94   Вызывает Property->CopyCompleteValue(TargetPropertyAddr, CDOPropertyAddress)
```

<a id="sym-119772"></a>

## IChaosVDSkySphereInterface::SetDirectionalLightSource

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSkySphereInterface.h, строка 25 · prototype

```
void IChaosVDSkySphereInterface::SetDirectionalLightSource(ADirectionalLight * NewLightSource)
```

Явное объявление · строки 25–25

```
25 Событие IChaosVDSkySphereInterface::SetDirectionalLightSource допускает переопределение в Blueprint. Нативная точка реализации — SetDirectionalLightSource_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-119773"></a>

## IChaosVDSkySphereInterface::Refresh

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSkySphereInterface.h, строка 28 · prototype

```
void IChaosVDSkySphereInterface::Refresh()
```

Явное объявление · строки 28–28

```
28 Событие IChaosVDSkySphereInterface::Refresh допускает переопределение в Blueprint. Нативная точка реализации — Refresh_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-119774"></a>

## FChaosVDSolverDataSelectionHandle::SetOwner

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSolverDataSelection.cpp, строка 7 · function

```
void FChaosVDSolverDataSelectionHandle::SetOwner(const TSharedPtr<FChaosVDSolverDataSelection> & InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в Owner значение InOwner
```

<a id="sym-119775"></a>

## FChaosVDSolverDataSelectionHandle::IsSelected

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSolverDataSelection.cpp, строка 12 · function

```
bool FChaosVDSolverDataSelectionHandle::IsSelected()
```

AST · строки 12–20

```
14 Если (TSharedPtr<FChaosVDSolverDataSelection> OwnerPtr = Owner.Pin())
16   Возвращает OwnerPtr->IsSelectionHandleSelected(AsShared())
19 Возвращает false
```

<a id="sym-119776"></a>

## FChaosVDSolverDataSelectionHandle::IsValid

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSolverDataSelection.cpp, строка 22 · function

```
bool FChaosVDSolverDataSelectionHandle::IsValid() const
```

AST · строки 22–25

```
24 Возвращает SelectedDataStruct.IsValid() && SelectedDataStruct->IsValid()
```

<a id="sym-119777"></a>

## FChaosVDSolverDataSelection::SelectData

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSolverDataSelection.cpp, строка 27 · function

```
void FChaosVDSolverDataSelection::SelectData(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InSelectionHandle)
```

AST · строки 27–32

```
29 Записывает в CurrentSelectedSolverDataHandle значение InSelectionHandle
31 Вызывает SolverDataSelectionChangeDelegate.Broadcast(CurrentSelectedSolverDataHandle)
```

<a id="sym-119778"></a>

## FChaosVDSolverDataSelection::IsSelectionHandleSelected

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSolverDataSelection.cpp, строка 34 · function

```
bool FChaosVDSolverDataSelection::IsSelectionHandleSelected(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InSelectionHandle) const
```

AST · строки 34–44

```
36 Объявляет — const bool bBothHandlesAreValid = CurrentSelectedSolverDataHandle && InSelectionHandle;
38 Если (!bBothHandlesAreValid)
40   Возвращает false
43 Возвращает (*CurrentSelectedSolverDataHandle) == (*InSelectionHandle)
```

<a id="sym-119779"></a>

## FChaosVDSolversTracksTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSolversTracksTab.cpp, строка 13 · function

```
TSharedRef<SDockTab> FChaosVDSolversTracksTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 13–38

```
15 Объявляет — TSharedRef<SDockTab> SolverTracksTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("SolverTracksTabLabel", "Solver Tracks")) .ToolTipText(LOCTEXT("SolverTracksTabToolTip", "Playback controls for the available solvers on the current Frame"));
21 Если (const TSharedPtr<SChaosVDMainTab> MainTabPtr = OwningTabWidget.Pin())
23   Вызывает SolverTracksTab->SetContent ( SAssignNew(SolverTracksWidget, SChaosVDSolverTracks, MainTabPtr->GetChaosVDEngineInstance()->GetPlaybackController(), OwningTabWidget) )
28 Иначе
30   Вызывает SolverTracksTab->SetContent(GenerateErrorWidget())
33 Вызывает SolverTracksTab->SetTabIcon(FChaosVDStyle::Get().GetBrush("TabIconSolverTracks"))
35 Вызывает HandleTabSpawned(SolverTracksTab)
37 Возвращает SolverTracksTab
```

<a id="sym-119780"></a>

## FChaosVDSolversTracksTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSolversTracksTab.cpp, строка 40 · function

```
void FChaosVDSolversTracksTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

Передаёт управление SolverTracksWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает SolverTracksWidget.Reset()
```

<a id="sym-119781"></a>

## FChaosVDSolversTracksTab::FChaosVDSolversTracksTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSolversTracksTab.h, строка 14 · function

```
FChaosVDSolversTracksTab::FChaosVDSolversTracksTab(const FName & InTabID,TSharedPtr<FTabManager> InTabManager,TWeakPtr<SChaosVDMainTab> InOwningTabWidget)
```

AST · строки 14–16

```
14 Инициализирует — : FChaosVDTabSpawnerBase(InTabID, InTabManager, InOwningTabWidget)
15 Пустое тело функции.
```

<a id="sym-119782"></a>

## FChaosVDSolversTracksTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSolversTracksTab.h, строка 18 · prototype

```
TSharedRef<SDockTab> FChaosVDSolversTracksTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0120.md#sym-119779)

<a id="sym-119783"></a>

## FChaosVDSolversTracksTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDSolversTracksTab.h, строка 20 · prototype

```
void FChaosVDSolversTracksTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

[Разбор связанной реализации](symbols-0120.md#sym-119780)

<a id="sym-119784"></a>

## FChaosVDStyle::Initialize

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDStyle.cpp, строка 15 · function

```
void FChaosVDStyle::Initialize()
```

AST · строки 15–22

```
17 Если (!StyleInstance.IsValid())
19   Записывает в StyleInstance значение Create()
20   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-119785"></a>

## FChaosVDStyle::Shutdown

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDStyle.cpp, строка 24 · function

```
void FChaosVDStyle::Shutdown()
```

AST · строки 24–29

```
26 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
27 Вызывает ensure(StyleInstance.IsUnique())
28 Вызывает StyleInstance.Reset()
```

<a id="sym-119786"></a>

## FChaosVDStyle::GetStyleSetName

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDStyle.cpp, строка 31 · function

```
FName FChaosVDStyle::GetStyleSetName()
```

AST · строки 31–35

```
33 Объявляет — static FName StyleSetName(TEXT("ChaosVDStyle"));
34 Возвращает StyleSetName
```

<a id="sym-119787"></a>

## FChaosVDStyle::Create

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDStyle.cpp, строка 42 · function

```
TSharedRef<FSlateStyleSet> FChaosVDStyle::Create()
```

AST · строки 42–80

```
44 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("ChaosVDStyle"));
45 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("ChaosVD")->GetBaseDir() / TEXT("Resources"))
47 Вызывает Style->Set("ChaosVD.OpenPluginWindow", new IMAGE_BRUSH_SVG(TEXT("PlaceholderButtonIcon"), Icon20x20))
49 Вызывает Style->Set("PlayIcon", new IMAGE_BRUSH_SVG(TEXT("PlayControlsPlayForward"), Icon16x16))
50 Вызывает Style->Set("StopIcon", new IMAGE_BRUSH_SVG(TEXT("PlayControlsStop"), Icon16x16))
51 Вызывает Style->Set("NextIcon", new IMAGE_BRUSH_SVG(TEXT("PlayControlsToNext"), Icon16x16))
52 Вызывает Style->Set("PrevIcon", new IMAGE_BRUSH_SVG( TEXT("PlayControlsToPrevious"), Icon16x16))
53 Вызывает Style->Set("PauseIcon", new IMAGE_BRUSH_SVG( TEXT("PlayControlsPause"), Icon16x16))
55 Вызывает Style->Set("TabIconDetailsPanel", new IMAGE_BRUSH_SVG(TEXT("Details"), Icon16x16))
56 Вызывает Style->Set("TabIconPlaybackViewport", new IMAGE_BRUSH_SVG(TEXT("ChaosVisualDebugger_16"), Icon16x16))
57 Вызывает Style->Set("TabIconWorldOutliner", new IMAGE_BRUSH_SVG(TEXT("WorldOutliner"), Icon16x16))
58 Вызывает Style->Set("TabIconOutputLog", new IMAGE_BRUSH_SVG(TEXT("OutputLog"), Icon16x16))
59 Вызывает Style->Set("TabIconSolverTracks", new IMAGE_BRUSH_SVG(TEXT("ChaosSolverTrack_16"), Icon16x16))
61 Вызывает Style->Set("ChaosVisualDebugger", new IMAGE_BRUSH_SVG(TEXT("ChaosVisualDebugger_16"), Icon16x16))
62 Вызывает Style->Set("OpenFileIcon", new IMAGE_BRUSH_SVG(TEXT("File_20"), Icon20x20))
63 Вызывает Style->Set("OpenSessionIcon", new IMAGE_BRUSH_SVG(TEXT("Session_20"), Icon20x20))
64 Вызывает Style->Set("SceneQueriesInspectorIcon", new IMAGE_BRUSH_SVG(TEXT("ChaosSceneQueries_16"), Icon16x16))
66 Вызывает Style->Set("LockIcon", new IMAGE_BRUSH_SVG(TEXT("lock"), Icon16x16))
67 Вызывает Style->Set("UnlockedIcon", new IMAGE_BRUSH_SVG(TEXT("lock-unlocked"), Icon16x16))
68 Вызывает Style->Set("RecordIcon", new IMAGE_BRUSH_SVG(TEXT("PlayControlsRecord"), Icon16x16))
69 Вызывает Style->Set("RecordToFileIcon", new IMAGE_BRUSH(TEXT("RecordToFile"), Icon16x16))
70 Вызывает Style->Set("RecordToLiveIcon", new IMAGE_BRUSH(TEXT("RecordLiveSession"), Icon16x16))
71 Вызывает Style->Set("ConnectionIcon", new IMAGE_BRUSH_SVG(TEXT("Connection"), Icon16x16))
73 Вызывает Style->Set("LinkedIcon", new IMAGE_BRUSH_SVG(TEXT("Linked"), Icon16x16))
74 Вызывает Style->Set("UnLinkedIcon", new IMAGE_BRUSH_SVG(TEXT("UnLinked"), Icon16x16))
76 Вызывает Style->Set("RigidBodyIcon", new IMAGE_BRUSH(TEXT("RigidBodyIcon_16x"), Icon16x16))
77 Вызывает Style->Set("SolverIcon", new IMAGE_BRUSH(TEXT("SolverIcon_16x"), Icon16x16))
79 Возвращает Style
```

<a id="sym-119788"></a>

## FChaosVDStyle::ReloadTextures

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDStyle.cpp, строка 82 · function

```
void FChaosVDStyle::ReloadTextures()
```

AST · строки 82–88

```
84 Если (FSlateApplication::IsInitialized())
86   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-119789"></a>

## FChaosVDStyle::Get

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDStyle.cpp, строка 90 · function

```
const ISlateStyle & FChaosVDStyle::Get()
```

Границы Ctags · строки 90–93

```
92 Возвращает *StyleInstance
```

<a id="sym-119790"></a>

## FChaosVDTabSpawnerBase::FChaosVDTabSpawnerBase

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTabSpawnerBase.cpp, строка 12 · function

```
FChaosVDTabSpawnerBase::FChaosVDTabSpawnerBase(const FName & InTabID,TSharedPtr<FTabManager> InTabManager,TWeakPtr<SChaosVDMainTab> InOwningTabWidget)
```

AST · строки 12–17

```
14 Записывает в TabID значение InTabID
15 Записывает в OwningTabWidget значение InOwningTabWidget
16 Вызывает InTabManager->RegisterTabSpawner(InTabID, FOnSpawnTab::CreateRaw(this, &FChaosVDTabSpawnerBase::HandleTabSpawnRequest))
```

<a id="sym-119791"></a>

## FChaosVDTabSpawnerBase::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTabSpawnerBase.cpp, строка 19 · function

```
void FChaosVDTabSpawnerBase::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

AST · строки 19–23

```
21 Вызывает OnTabDestroyed().Broadcast(InTabClosed)
22 Вызывает InTabClosed->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
```

<a id="sym-119792"></a>

## FChaosVDTabSpawnerBase::HandleTabSpawned

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTabSpawnerBase.cpp, строка 25 · function

```
void FChaosVDTabSpawnerBase::HandleTabSpawned(TSharedRef<SDockTab> InTabSpawned)
```

AST · строки 25–29

```
27 Вызывает OnTabSpawned().Broadcast(InTabSpawned)
28 Вызывает InTabSpawned->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FChaosVDTabSpawnerBase::HandleTabClosed))
```

<a id="sym-119793"></a>

## FChaosVDTabSpawnerBase::GenerateErrorWidget

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTabSpawnerBase.cpp, строка 31 · function

```
TSharedRef<SWidget> FChaosVDTabSpawnerBase::GenerateErrorWidget()
```

AST · строки 31–39

```
33 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("ChaosVDEditorTabSpawner", "Failed to generate Tab content")) ]
```

<a id="sym-119794"></a>

## FChaosVDTabSpawnerBase::GetChaosVDWorld

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTabSpawnerBase.cpp, строка 41 · function

```
UWorld * FChaosVDTabSpawnerBase::GetChaosVDWorld() const
```

AST · строки 41–49

```
43 Если (TSharedPtr<FChaosVDScene> ScenePtr = GetChaosVDScene().Pin())
45   Возвращает ScenePtr->GetUnderlyingWorld()
48 Возвращает nullptr
```

<a id="sym-119795"></a>

## FChaosVDTabSpawnerBase::GetChaosVDScene

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTabSpawnerBase.cpp, строка 51 · function

```
TWeakPtr<FChaosVDScene> FChaosVDTabSpawnerBase::GetChaosVDScene() const
```

AST · строки 51–63

```
53 Объявляет — const TSharedPtr<SChaosVDMainTab> MainTabPtr = OwningTabWidget.Pin();
54 Если (ensure(MainTabPtr))
56   Объявляет — const TSharedRef<FChaosVDEngine> ChaosVDEngine = MainTabPtr->GetChaosVDEngineInstance();
57   Если (TSharedPtr<FChaosVDScene> ScenePtr = ChaosVDEngine->GetCurrentScene())
59     Возвращает ScenePtr
62 Возвращает nullptr
```

<a id="sym-119796"></a>

## FChaosVDTriMeshGenerator::GenerateFromTriMesh

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTriMeshGenerator.cpp, строка 6 · function

```
void FChaosVDTriMeshGenerator::GenerateFromTriMesh(const Chaos::FTriangleMeshImplicitObject & InTriMesh)
```

AST · строки 6–33

```
8 Объявляет — const int32 NumTriangles = InTriMesh.Elements().GetNumTriangles();
9 Объявляет — const int32 NumVertices = InTriMesh.Particles().Size();
11 Объявляет — const int32 NormalsNum = NumTriangles * 3;
12 Объявляет — constexpr int32 UVsNum = 0;
13 Вызывает SetBufferSizes(NumVertices, NumTriangles , UVsNum, NormalsNum)
15 Объявляет — EParallelForFlags Flags = NumVertices > MaxElementsNumToProcessInSingleThread ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None;
17 Вызывает ParallelFor(NumVertices, [this, &InTriMesh](int32 VertexIndex) { Vertices[VertexIndex] = FVector3d(UE::Math::TVector<double>(InTriMesh.Particles().GetX(VertexIndex))); }, Flags)
22 Объявляет — const Chaos::FTrimeshIndexBuffer& IdxBuffer = InTriMesh.Elements();
23 Если (IdxBuffer.RequiresLargeIndices())
25   Вызывает ProcessTriangles(IdxBuffer.GetLargeIndexBuffer(), NumTriangles, InTriMesh)
27 Иначе
29   Вызывает ProcessTriangles(IdxBuffer.GetSmallIndexBuffer(), NumTriangles, InTriMesh)
32 Записывает в bIsGenerated значение true
```

<a id="sym-119797"></a>

## FChaosVDTriMeshGenerator::GenerateFromTriMesh::__anon8441238a0102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTriMeshGenerator.cpp, строка 18 · function

```
FChaosVDTriMeshGenerator::GenerateFromTriMesh::__anon8441238a0102(int32 VertexIndex)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [this, &InTriMesh]
19 Записывает в Vertices[VertexIndex] значение FVector3d(UE::Math::TVector<double>(InTriMesh.Particles().GetX(VertexIndex)))
```

<a id="sym-119798"></a>

## FChaosVDTriMeshGenerator::Generate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTriMeshGenerator.cpp, строка 35 · function

```
UE::Geometry::FMeshShapeGenerator & FChaosVDTriMeshGenerator::Generate()
```

Границы Ctags · строки 35–39

```
37 Вызывает ensureAlwaysMsgf(bIsGenerated, TEXT("You need to call FChaosVDTriMeshGenerator::GenerateFromTriMesh before calling Generate"))
38 Возвращает *this
```

<a id="sym-119799"></a>

## FChaosVDTriMeshGenerator::GenerateFromTriMesh

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTriMeshGenerator.h, строка 18 · prototype

```
void FChaosVDTriMeshGenerator::GenerateFromTriMesh(const Chaos::FTriangleMeshImplicitObject & InTriMesh)
```

[Разбор связанной реализации](symbols-0120.md#sym-119796)

Комментарий исходника

```
Triangle Mesh Implicit object used as data source to generate the dynamic mesh
```

<a id="sym-119800"></a>

## FChaosVDTriMeshGenerator::Generate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTriMeshGenerator.h, строка 20 · prototype

```
FMeshShapeGenerator & FChaosVDTriMeshGenerator::Generate()
```

[Разбор связанной реализации](symbols-0120.md#sym-119798)

<a id="sym-119801"></a>

## FChaosVDTriMeshGenerator::ProcessTriangles

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTriMeshGenerator.h, строка 25 · prototype

```
void FChaosVDTriMeshGenerator::ProcessTriangles(const TArray<BufferIndexType> & InTriangles,const int32 NumTriangles,const Chaos::FTriangleMeshImplicitObject & InTriMesh)
```

[Разбор связанной реализации](symbols-0120.md#sym-119802)

<a id="sym-119802"></a>

## FChaosVDTriMeshGenerator::ProcessTriangles

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTriMeshGenerator.h, строка 36 · function

```
void FChaosVDTriMeshGenerator::ProcessTriangles(const TArray<BufferIndexType> & InTriangles,const int32 NumTriangles,const Chaos::FTriangleMeshImplicitObject & InTriMesh)
```

AST · строки 36–56

```
38 Объявляет — EParallelForFlags Flags = NumTriangles > MaxElementsNumToProcessInSingleThread ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None;
39 Вызывает ParallelFor(NumTriangles, [this, &InTriangles, &InTriMesh](int32 TriangleIndex) { UE::Geometry::FIndex3i Triangle(InTriangles[TriangleIndex][0],InTriangles[TriangleIndex][1],InTriangles[TriangleIndex][2]); FVector3f FaceNormal(InTriMesh.GetFaceNormal(TriangleIndex)); int32 StartNormalIndexNumber = TriangleIndex * 3; // Create a Normal entry per triangle vertex. for (int32 LocalVertexIndex = 0; LocalVertexIndex < 3; ++LocalVertexIndex) { // Use the normal of the face for all it's vertices Normals[StartNormalIndexNumber + LocalVertexIndex] = FaceNormal; } SetTrianglePolygon(TriangleIndex, TriangleIndex); SetTriangleNormals(TriangleIndex, StartNormalIndexNumber, StartNormalIndexNumber + 1, StartNormalIndexNumber + 2); SetTriangle(TriangleIndex, MoveTemp(Triangle)); }, Flags)
```

<a id="sym-119803"></a>

## FChaosVDTriMeshGenerator::ProcessTriangles::__anon54bfe22f0102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDTriMeshGenerator.h, строка 40 · function

```
FChaosVDTriMeshGenerator::ProcessTriangles::__anon54bfe22f0102(int32 TriangleIndex)
```

Лямбда AST · строки 40–55

```
39 Захват лямбды — [this, &InTriangles, &InTriMesh]
41 Объявляет — UE::Geometry::FIndex3i Triangle(InTriangles[TriangleIndex][0],InTriangles[TriangleIndex][1],InTriangles[TriangleIndex][2]);
43 Объявляет — FVector3f FaceNormal(InTriMesh.GetFaceNormal(TriangleIndex));
44 Объявляет — int32 StartNormalIndexNumber = TriangleIndex * 3;
46 Цикл — for (int32 LocalVertexIndex = 0; LocalVertexIndex < 3; ++LocalVertexIndex)
49   Записывает в Normals[StartNormalIndexNumber + LocalVertexIndex] значение FaceNormal
52 Вызывает SetTrianglePolygon(TriangleIndex, TriangleIndex)
53 Вызывает SetTriangleNormals(TriangleIndex, StartNormalIndexNumber, StartNormalIndexNumber + 1, StartNormalIndexNumber + 2)
54 Вызывает SetTriangle(TriangleIndex, MoveTemp(Triangle))
```

<a id="sym-119804"></a>

## Chaos::VD::SceneOutlinerUtils::Private::GetParticleInstanceFromOutlinerItem

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 30 · function

```
FChaosVDSceneParticle * Chaos::VD::SceneOutlinerUtils::Private::GetParticleInstanceFromOutlinerItem(const TSharedRef<ISceneOutlinerTreeItem> & TreeItemRef)
```

AST · строки 30–52

```
32 Объявляет — using namespace UE::Editor::Outliner;
33 Объявляет — using namespace UE::Editor::DataStorage;
34 Если (FTedsOutlinerTreeItem* TEDSItem = TreeItemRef->CastTo<FTedsOutlinerTreeItem>())
36   Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
37   Если (TEDSItem->IsValid() && Storage)
39     Объявляет — const FTypedElementExternalObjectColumn* RawObjectColumn = Storage->GetColumn<FTypedElementExternalObjectColumn>(TEDSItem->GetRowHandle());
40     Объявляет — const FTypedElementScriptStructTypeInfoColumn* TypeInfoColumn = Storage->GetColumn<FTypedElementScriptStructTypeInfoColumn>(TEDSItem->GetRowHandle());
41     Если (RawObjectColumn && TypeInfoColumn)
43       Если (RawObjectColumn->Object && TypeInfoColumn->TypeInfo == FChaosVDSceneParticle::StaticStruct())
45         Возвращает static_cast<FChaosVDSceneParticle*>(RawObjectColumn->Object)
51 Возвращает nullptr
```

<a id="sym-119805"></a>

## Chaos::VD::SceneOutlinerUtils::Private::GetActorFromOutlinerItem

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 54 · function

```
AActor * Chaos::VD::SceneOutlinerUtils::Private::GetActorFromOutlinerItem(const TSharedRef<ISceneOutlinerTreeItem> & TreeItemRef)
```

AST · строки 54–70

```
56 Объявляет — using namespace UE::Editor::Outliner;
57 Объявляет — using namespace UE::Editor::DataStorage;
59 Если (FTedsOutlinerTreeItem* TEDSItem = TreeItemRef->CastTo<FTedsOutlinerTreeItem>())
61   Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
62   Если (TEDSItem->IsValid() && Storage)
64     Объявляет — const FTypedElementUObjectColumn* RawObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(TEDSItem->GetRowHandle());
65     Возвращает RawObjectColumn ? Cast<AActor>(RawObjectColumn->Object) : nullptr
69 Возвращает nullptr
```

<a id="sym-119806"></a>

## Chaos::VD::SceneOutlinerUtils::Private::GetActorFromOutlinerItem

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 72 · function

```
AActor * Chaos::VD::SceneOutlinerUtils::Private::GetActorFromOutlinerItem(const TWeakPtr<ISceneOutlinerTreeItem> & WeakTreeItem)
```

AST · строки 72–80

```
74 Если (const TSharedPtr<ISceneOutlinerTreeItem> TreeItem = WeakTreeItem.Pin())
76   Возвращает GetActorFromOutlinerItem(TreeItem.ToSharedRef())
79 Возвращает nullptr
```

<a id="sym-119807"></a>

## Chaos::VD::SceneOutlinerUtils::Private::GetParticleInstanceFromOutlinerItem

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 82 · function

```
FChaosVDSceneParticle * Chaos::VD::SceneOutlinerUtils::Private::GetParticleInstanceFromOutlinerItem(const TWeakPtr<ISceneOutlinerTreeItem> & WeakTreeItem)
```

AST · строки 82–89

```
84 Если (const TSharedPtr<ISceneOutlinerTreeItem> TreeItem = WeakTreeItem.Pin())
86   Возвращает GetParticleInstanceFromOutlinerItem(TreeItem.ToSharedRef())
88 Возвращает nullptr
```

<a id="sym-119808"></a>

## FChaosVDParticleOutlinerSelector::operator ()

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 94 · function

```
bool FChaosVDParticleOutlinerSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,FChaosVDSceneParticle * & ParticlePtrOut) const
```

AST · строки 94–103

```
96 Если (FChaosVDSceneParticle* ParticleInstance = Chaos::VD::SceneOutlinerUtils::Private::GetParticleInstanceFromOutlinerItem(Item))
98   Записывает в ParticlePtrOut значение ParticleInstance
99   Возвращает true
102 Возвращает false
```

<a id="sym-119809"></a>

## FChaosVDActorOutlinerSelector::operator ()

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 105 · function

```
bool FChaosVDActorOutlinerSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,AActor * & ActorPtrOut) const
```

AST · строки 105–114

```
107 Если (AActor* Actor = Chaos::VD::SceneOutlinerUtils::Private::GetActorFromOutlinerItem(Item))
109   Записывает в ActorPtrOut значение Actor
110   Возвращает true
113 Возвращает false
```

<a id="sym-119810"></a>

## FChaosVDWorldOutlinerMode::FChaosVDWorldOutlinerMode

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 116 · function

```
FChaosVDWorldOutlinerMode::FChaosVDWorldOutlinerMode(const UE::Editor::Outliner::FTedsOutlinerParams & InModeParams,TWeakPtr<FChaosVDScene> InScene,TWeakPtr<FChaosVDPlaybackController> InPlaybackController)
```

AST · строки 116–174

```
117 Инициализирует — : FTedsOutlinerMode(InModeParams) , CVDScene(InScene) , PlaybackController(InPlaybackController)
121 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = CVDScene.Pin();
122 Если (!ensure(ScenePtr.IsValid()))
124   Завершает вызов без значения
127 Если (SceneOutliner)
129   Объявляет — TAttribute<bool> ConditionalEnabledAttribute;
130   Вызывает ConditionalEnabledAttribute.BindRaw(this, &FChaosVDWorldOutlinerMode::CanPopulate)
132   Вызывает SceneOutliner->SetEnabled(ConditionalEnabledAttribute)
135 Вызывает RegisterSelectionSetObject(ScenePtr->GetElementSelectionSet())
137 Если (UE::Editor::DataStorage::ICoreProvider* DataStorage = TedsOutlinerImpl ? TedsOutlinerImpl->GetStorage() : nullptr)
139   Объявляет — using namespace UE::Editor::DataStorage;
140   Объявляет — using namespace UE::Editor::DataStorage::Queries;
141   Объявляет — using namespace UE::Editor::Outliner;
143   Объявляет — FQueryDescription RowAdditionQueryDescription = Select( TEXT("Add CVD Row to Outliner"), FObserver::OnAdd<FChaosVDActiveObjectTag>().SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, RowHandle Row) { RowsPendingAddition.Emplace(Row); RowsPendingRemoval.Remove(Row); }) .Compile();
154   Записывает в CustomRowAdditionQueryHandle значение DataStorage->RegisterQuery(MoveTemp(RowAdditionQueryDescription))
157   Объявляет — FQueryDescription RowRemovalQueryDescription = Select( TEXT("Remove CVD Row from Outliner"), FObserver::OnRemove<FChaosVDActiveObjectTag>().SetExecutionMode(EExecutionMode::GameThread), [this](IQueryContext& Context, RowHandle Row) { RowsPendingAddition.Remove(Row); RowsPendingRemoval.Emplace(Row); }) .Compile();
168   Записывает в CustomRowRemovalQueryHandle значение DataStorage->RegisterQuery(MoveTemp(RowRemovalQueryDescription))
171   Вызывает DataStorage->OnUpdateCompleted().AddRaw(this, &FChaosVDWorldOutlinerMode::OnDataStorageUpdateCompleted)
```

<a id="sym-119811"></a>

## FChaosVDWorldOutlinerMode::FChaosVDWorldOutlinerMode::__anon65f578e60102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 148 · function

```
FChaosVDWorldOutlinerMode::FChaosVDWorldOutlinerMode::__anon65f578e60102(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 148–151

```
147 Захват лямбды — [this]
149 Вызывает RowsPendingAddition.Emplace(Row)
150 Вызывает RowsPendingRemoval.Remove(Row)
```

<a id="sym-119812"></a>

## FChaosVDWorldOutlinerMode::FChaosVDWorldOutlinerMode::__anon65f578e60202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 162 · function

```
FChaosVDWorldOutlinerMode::FChaosVDWorldOutlinerMode::__anon65f578e60202(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 162–165

```
161 Захват лямбды — [this]
163 Вызывает RowsPendingAddition.Remove(Row)
164 Вызывает RowsPendingRemoval.Emplace(Row)
```

<a id="sym-119813"></a>

## FChaosVDWorldOutlinerMode::~FChaosVDWorldOutlinerMode

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 176 · function

```
FChaosVDWorldOutlinerMode::~FChaosVDWorldOutlinerMode()
```

AST · строки 176–191

```
178 Если (SceneOutliner)
180   Объявляет — TAttribute<bool> EmptyConditionalEnabledAttribute;
181   Вызывает SceneOutliner->SetEnabled(EmptyConditionalEnabledAttribute)
184 Если (UE::Editor::DataStorage::ICoreProvider* DataStorage = TedsOutlinerImpl ? TedsOutlinerImpl->GetStorage() : nullptr)
186   Вызывает DataStorage->UnregisterQuery(CustomRowAdditionQueryHandle)
187   Вызывает DataStorage->UnregisterQuery(CustomRowRemovalQueryHandle)
189   Вызывает DataStorage->OnUpdateCompleted().RemoveAll(this)
```

<a id="sym-119814"></a>

## FChaosVDWorldOutlinerMode::OnItemSelectionChanged

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 193 · function

```
void FChaosVDWorldOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 193–224

```
195 Если (SelectionType == ESelectInfo::Direct)
197   Завершает вызов без значения
200 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = CVDScene.Pin();
201 Если (!ScenePtr.IsValid())
203   Завершает вызов без значения
206 Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
208 Объявляет — TArray<FChaosVDSceneParticle*> OutlinerSelectedParticles = Selection.GetData<FChaosVDSceneParticle*>(FChaosVDParticleOutlinerSelector());
209 Если (!OutlinerSelectedParticles.IsEmpty())
211   Вызывает ScenePtr->SetSelected(AcquireTypedElementHandleForStruct(OutlinerSelectedParticles[0], true))
212   Завершает вызов без значения
215 Объявляет — TArray<AActor*> OutlinerSelectedActors = Selection.GetData<AActor*>(FChaosVDActorOutlinerSelector());
217 Если (!OutlinerSelectedActors.IsEmpty())
219   Вызывает ScenePtr->SetSelected(UEngineElementsLibrary::AcquireEditorActorElementHandle(OutlinerSelectedActors[0]))
220   Завершает вызов без значения
223 Вызывает ScenePtr->SetSelected(FTypedElementHandle())
```

<a id="sym-119815"></a>

## FChaosVDWorldOutlinerMode::OnItemDoubleClick

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 226 · function

```
void FChaosVDWorldOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 226–242

```
228 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = CVDScene.Pin();
229 Если (!ScenePtr.IsValid())
231   Завершает вызов без значения
234 Если (FChaosVDSceneParticle* ParticleInstance = Chaos::VD::SceneOutlinerUtils::Private::GetParticleInstanceFromOutlinerItem(Item))
236   Вызывает ScenePtr->OnFocusRequest().Broadcast(ParticleInstance->GetBoundingBox())
238 Иначе
238   Если (AActor* ActorItem = Chaos::VD::SceneOutlinerUtils::Private::GetActorFromOutlinerItem(Item))
240     Вызывает ScenePtr->OnFocusRequest().Broadcast(ActorItem->GetComponentsBoundingBox(false))
```

<a id="sym-119816"></a>

## FChaosVDWorldOutlinerMode::CanInteract

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 244 · function

```
bool FChaosVDWorldOutlinerMode::CanInteract(const ISceneOutlinerTreeItem & Item) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 244–250

```
249 Возвращает true
```

<a id="sym-119817"></a>

## FChaosVDWorldOutlinerMode::CanPopulate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 252 · function

```
bool FChaosVDWorldOutlinerMode::CanPopulate() const
```

AST · строки 252–274

```
254 Если (TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
256   Объявляет — const bool bIsContinuousPlayback = PlaybackControllerPtr->IsScrubbingTimeline() || PlaybackControllerPtr->IsPlaying();
258   Если (!bIsContinuousPlayback)
260     Возвращает true
265   Если (const UChaosVDGeneralSettings* GeneralSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
267     Возвращает GeneralSettings->bUpdateSceneOutlinerDuringPlayback && !PlaybackControllerPtr->IsScrubbingTimeline()
270   Возвращает false
273 Возвращает true
```

<a id="sym-119818"></a>

## FChaosVDWorldOutlinerMode::HandlePostSelectionChange

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 276 · function

```
void FChaosVDWorldOutlinerMode::HandlePostSelectionChange(const UTypedElementSelectionSet * ChangesSelectionSet)
```

AST · строки 276–297

```
278 Объявляет — TArray<FTypedElementHandle> SelectedParticlesHandles = ChangesSelectionSet->GetSelectedElementHandles(UChaosVDSelectionInterface::StaticClass());
280 Если (SelectedParticlesHandles.Num() > 0)
283   Вызывает ensure(SelectedParticlesHandles.Num() == 1)
285   Объявляет — using namespace UE::Editor::DataStorage;
286   Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
288   Если (TTypedElement<ITedsTypedElementBridgeInterface> BridgeInterface = UTypedElementRegistry::GetInstance()->GetElement<ITedsTypedElementBridgeInterface>(SelectedParticlesHandles[0]))
290     Объявляет — UE::Editor::DataStorage::RowHandle RowHandle = BridgeInterface.GetRowHandle();
291     Если (FSceneOutlinerTreeItemPtr TreeItem = SceneOutliner->GetTreeItem(RowHandle, true))
293       Вызывает SceneOutliner->ScrollItemIntoView(TreeItem)
```

<a id="sym-119819"></a>

## FChaosVDWorldOutlinerMode::ProcessPendingActionsList

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 299 · function

```
void FChaosVDWorldOutlinerMode::ProcessPendingActionsList(double TimeBudgetInSeconds,TSet<UE::Editor::DataStorage::RowHandle> & PendingItemsToProcess,EPendingOperationType Type)
```

AST · строки 299–341

```
301 Если (!TedsOutlinerImpl)
303   Завершает вызов без значения
306 Объявляет — const double StartTimeSeconds = FPlatformTime::Seconds();
307 Объявляет — double CurrentTimeSpentSeconds = 0.0;
308 Объявляет — int32 CurrentTasksProcessedNum = 0;
310 Объявляет — FSceneOutlinerHierarchyChangedData EventData;
311 Записывает в EventData.Type значение Type == EPendingOperationType::Add ? FSceneOutlinerHierarchyChangedData::Added : FSceneOutlinerHierarchyChangedData::Removed
313 Цикл — for (TSet<UE::Editor::DataStorage::RowHandle>::TIterator PendingItemsIDIterator(PendingItemsToProcess); PendingItemsIDIterator; ++PendingItemsIDIterator)
316   Если (CurrentTasksProcessedNum % 5 == 0)
318     Обновляет CurrentTimeSpentSeconds операцией += с FPlatformTime::Seconds() - StartTimeSeconds
320     Если (CurrentTimeSpentSeconds > TimeBudgetInSeconds)
322       Выходит из ближайшего цикла или switch — break;
326   Если (Type == EPendingOperationType::Add)
328     Вызывает EventData.Items.Add(CreateItemFor<UE::Editor::Outliner::FTedsOutlinerTreeItem>(UE::Editor::Outliner::FTedsOutlinerTreeItem(*PendingItemsIDIterator, TedsOutlinerImpl.ToSharedRef())))
331   Иначе
333     Вызывает EventData.ItemIDs.Add(*PendingItemsIDIterator)
336   Вызывает PendingItemsIDIterator.RemoveCurrent()
337   Операция — CurrentTasksProcessedNum++
340 Вызывает GetHierarchy()->OnHierarchyChanged().Broadcast(MoveTemp(EventData))
```

<a id="sym-119820"></a>

## FChaosVDWorldOutlinerMode::OnDataStorageUpdateCompleted

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 343 · function

```
void FChaosVDWorldOutlinerMode::OnDataStorageUpdateCompleted()
```

AST · строки 343–355

```
345 Если (!CanPopulate())
347   Вызывает SceneOutliner->SetNextUIRefreshDelay(1.0f)
349 Иначе
351   Объявляет — constexpr double TimeBudgetInSeconds = 0.002;
352   Вызывает ProcessPendingActionsList(TimeBudgetInSeconds, RowsPendingAddition, EPendingOperationType::Add)
353   Вызывает ProcessPendingActionsList(TimeBudgetInSeconds, RowsPendingRemoval, EPendingOperationType::Remove)
```

<a id="sym-119821"></a>

## FChaosVDWorldOutlinerMode::GetStatusText

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 357 · function

```
FText FChaosVDWorldOutlinerMode::GetStatusText() const
```

AST · строки 357–371

```
359 Если (CanPopulate())
361   Объявляет — const int32 PendingUpdated = RowsPendingAddition.Num() + RowsPendingRemoval.Num();
362   Если (PendingUpdated > 0)
364     Возвращает FText::Format(LOCTEXT("SceneOutlinerUpdatingMessage", "Processing {0} changes..."), FText::AsNumber(PendingUpdated))
367   Возвращает FText::GetEmpty()
370 Возвращает LOCTEXT("SceneOutlinerDisabledWarning", "Outliner updates are disabled during playback or scrubbing")
```

<a id="sym-119822"></a>

## FChaosVDWorldOutlinerMode::GetStatusTextColor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.cpp, строка 373 · function

```
FSlateColor FChaosVDWorldOutlinerMode::GetStatusTextColor() const
```

AST · строки 373–376

```
375 Возвращает CanPopulate() ? FStyleColors::Foreground : FStyleColors::Warning
```

<a id="sym-119823"></a>

## FChaosVDParticleOutlinerSelector::FChaosVDParticleOutlinerSelector

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 20 · function

```
FChaosVDParticleOutlinerSelector::FChaosVDParticleOutlinerSelector()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-119824"></a>

## FChaosVDParticleOutlinerSelector::operator ()

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 24 · prototype

```
bool FChaosVDParticleOutlinerSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,FChaosVDSceneParticle * & ParticlePtrOut) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119808)

<a id="sym-119825"></a>

## FChaosVDActorOutlinerSelector::FChaosVDActorOutlinerSelector

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 29 · function

```
FChaosVDActorOutlinerSelector::FChaosVDActorOutlinerSelector()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-119826"></a>

## FChaosVDActorOutlinerSelector::operator ()

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 33 · prototype

```
bool FChaosVDActorOutlinerSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,AActor * & ActorPtrOut) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119809)

<a id="sym-119827"></a>

## FChaosVDWorldOutlinerMode::FChaosVDWorldOutlinerMode

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 45 · prototype

```
FChaosVDWorldOutlinerMode::FChaosVDWorldOutlinerMode(const UE::Editor::Outliner::FTedsOutlinerParams & InModeParams,TWeakPtr<FChaosVDScene> InScene,TWeakPtr<FChaosVDPlaybackController> InPlaybackController)
```

[Разбор связанной реализации](symbols-0120.md#sym-119810)

<a id="sym-119828"></a>

## FChaosVDWorldOutlinerMode::OnItemSelectionChanged

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 49 · prototype

```
void FChaosVDWorldOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-0120.md#sym-119814)

<a id="sym-119829"></a>

## FChaosVDWorldOutlinerMode::OnItemDoubleClick

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 50 · prototype

```
void FChaosVDWorldOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0120.md#sym-119815)

<a id="sym-119830"></a>

## FChaosVDWorldOutlinerMode::CreateViewContent

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 52 · function

```
void FChaosVDWorldOutlinerMode::CreateViewContent(FMenuBuilder & MenuBuilder)
```

AST · строки 52–55

```
53 Пустое тело функции.
```

<a id="sym-119831"></a>

## FChaosVDWorldOutlinerMode::ShouldShowFolders

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 57 · function

```
bool FChaosVDWorldOutlinerMode::ShouldShowFolders() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-119832"></a>

## FChaosVDWorldOutlinerMode::CanInteract

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 62 · prototype

```
bool FChaosVDWorldOutlinerMode::CanInteract(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119816)

<a id="sym-119833"></a>

## FChaosVDWorldOutlinerMode::CanPopulate

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 63 · prototype

```
bool FChaosVDWorldOutlinerMode::CanPopulate() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119817)

<a id="sym-119834"></a>

## FChaosVDWorldOutlinerMode::GetSelectionMode

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 66 · function

```
ESelectionMode::Type FChaosVDWorldOutlinerMode::GetSelectionMode() const
```

AST · строки 66–69

```
68 Возвращает ESelectionMode::Single
```

<a id="sym-119835"></a>

## FChaosVDWorldOutlinerMode::CanSupportDragAndDrop

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 70 · function

```
bool FChaosVDWorldOutlinerMode::CanSupportDragAndDrop() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–73

```
72 Возвращает false
```

<a id="sym-119836"></a>

## FChaosVDWorldOutlinerMode::CreateContextMenu

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 75 · function

```
TSharedPtr<SWidget> FChaosVDWorldOutlinerMode::CreateContextMenu()
```

AST · строки 75–78

```
77 Возвращает SNullWidget::NullWidget
```

<a id="sym-119837"></a>

## FChaosVDWorldOutlinerMode::OnDataStorageUpdateCompleted

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 80 · prototype

```
void FChaosVDWorldOutlinerMode::OnDataStorageUpdateCompleted()
```

[Разбор связанной реализации](symbols-0120.md#sym-119820)

<a id="sym-119838"></a>

## FChaosVDWorldOutlinerMode::ShowStatusBar

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 82 · function

```
bool FChaosVDWorldOutlinerMode::ShowStatusBar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–85

```
84 Возвращает true
```

<a id="sym-119839"></a>

## FChaosVDWorldOutlinerMode::GetStatusText

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 87 · prototype

```
FText FChaosVDWorldOutlinerMode::GetStatusText() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119821)

<a id="sym-119840"></a>

## FChaosVDWorldOutlinerMode::GetStatusTextColor

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 89 · prototype

```
FSlateColor FChaosVDWorldOutlinerMode::GetStatusTextColor() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119822)

<a id="sym-119841"></a>

## FChaosVDWorldOutlinerMode::HandlePostSelectionChange

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 93 · prototype

```
void FChaosVDWorldOutlinerMode::HandlePostSelectionChange(const UTypedElementSelectionSet * ChangesSelectionSet)
```

[Разбор связанной реализации](symbols-0120.md#sym-119818)

<a id="sym-119842"></a>

## FChaosVDWorldOutlinerMode::ProcessPendingActionsList

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerMode.h, строка 100 · prototype

```
void FChaosVDWorldOutlinerMode::ProcessPendingActionsList(double TimeBudgetInSeconds,TSet<UE::Editor::DataStorage::RowHandle> & PendingItemsToProcess,EPendingOperationType Type)
```

[Разбор связанной реализации](symbols-0120.md#sym-119819)

<a id="sym-119843"></a>

## FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.cpp, строка 28 · function

```
void FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget()
```

AST · строки 28–134

```
30 Объявляет — TWeakPtr<FChaosVDPlaybackController> PlaybackController;
31 Если (TSharedPtr<SChaosVDMainTab> MainTabPtr = OwningTabWidget.Pin())
33   Записывает в PlaybackController значение MainTabPtr->GetChaosVDEngineInstance()->GetPlaybackController()
36 Объявляет — using namespace UE::Editor::DataStorage::Queries;
37 Объявляет — using namespace UE::Editor::Outliner;
39 Объявляет — FQueryDescription OutlinerQueryDescription = Select() .ReadOnly<FTypedElementLabelColumn>() .Where((TColumn<FChaosVDObjectDataTag>() || TColumn<FTypedElementActorTag>()) && TColumn<FTypedElementFromCVDWorldTag>() && TColumn<FChaosVDActiveObjectTag>()) .Compile();
45 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
46 Записывает в InitOptions.bShowHeaderRow значение true
47 Записывает в InitOptions.FilterBarOptions.bHasFilterBar значение true
48 Записывает в InitOptions.FilterBarOptions.bUseSharedSettings значение false
49 Записывает в InitOptions.bShowTransient значение true
50 Записывает в InitOptions.OutlinerIdentifier значение "CVDTEDSOutliner"
52 Объявляет — FTedsOutlinerParams Params(nullptr);
53 Записывает в Params.QueryDescription значение OutlinerQueryDescription
54 Записывает в Params.bShowRowHandleColumn значение false
55 Записывает в Params.bUseDefaultObservers значение false
57 Объявляет — const TMap<TWeakObjectPtr<const UScriptStruct>, FTedsOutlinerColumnParams> ColumnParams { {FVisibleInEditorColumn::StaticStruct(), FTedsOutlinerColumnParams(FTedsOutlinerColumnParams::EColumnPriorityGroup::Left)} };
62 Записывает в Params.ColumnDescription значение FTedsOutlinerColumnDescription({FVisibleInEditorColumn::StaticStruct()}, ColumnParams)
64 Объявляет — const FTedsOutlinerHierarchyData::FGetParentRowHandle RowHandleGetter = FTedsOutlinerHierarchyData::FGetParentRowHandle::CreateLambda([](const void* InColumnData) { if(const FTableRowParentColumn* ParentColumn = static_cast<const FTableRowParentColumn *>(InColumnData)) { return ParentColumn->Parent; } return InvalidRowHandle; });
74 Объявляет — const FTedsOutlinerHierarchyData::FGetChildrenRowsHandles ChildrenRowHandlesGetter = FTedsOutlinerHierarchyData::FGetChildrenRowsHandles::CreateLambda([](void* InColumnData) { if (FChaosVDTableRowParentColumn* ParentColumn = static_cast<FChaosVDTableRowParentColumn *>(InColumnData)) { ParentColumn->Children.Reset(ParentColumn->ChildrenSet.Num()); for (RowHandle Handle : ParentColumn->ChildrenSet) { ParentColumn->Children.Emplace(Handle); } return TArrayView<RowHandle>(ParentColumn->Children); } return TArrayView<RowHandle>(); });
89 Объявляет — const FTedsOutlinerHierarchyData::FSetParentRowHandle RowHandleSetter = FTedsOutlinerHierarchyData::FSetParentRowHandle::CreateLambda([](void* InColumnData, RowHandle InRowHandle) { if (FChaosVDTableRowParentColumn* ParentColumn = static_cast<FChaosVDTableRowParentColumn*>(InColumnData)) { ParentColumn->ParentObject = InRowHandle; } });
98 Записывает в Params.HierarchyData значение MakeShared<FTedsOutlinerLegacyHierarchyInterface>(FTedsOutlinerHierarchyData(FChaosVDTableRowParentColumn::StaticStruct(), RowHandleGetter, RowHandleSetter, ChildrenRowHandlesGetter))
100 Если (TSharedPtr<FChaosVDScene> CvdScene = GetChaosVDScene().Pin())
102   Записывает в Params.SelectionSet значение CvdScene->GetElementSelectionSet()
106 Записывает в InitOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([this, PlaybackController, &Params](SSceneOutliner* Outliner) { Params.SceneOutliner = Outliner; // The mode is deleted by the Outliner when it is destroyed return new FChaosVDWorldOutlinerMode(Params, GetChaosVDScene(), PlaybackController); })
114 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 10))
116 Объявляет — TSharedRef<ISceneOutliner> TedsOutliner = SNew(SSceneOutliner, InitOptions);
118 Объявляет — using namespace UE::Editor::DataStorage;
119 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
121 Записывает в SceneOutlinerWidget значение TedsOutliner
125 Записывает в DeferredOutlinerUpdateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([WeakOutliner = SceneOutlinerWidget.ToWeakPtr()](float DeltaTime) { if (TSharedPtr<ISceneOutliner> OutlinerPtr = WeakOutliner.Pin()) { OutlinerPtr->FullRefresh(); } return false; }))
```

<a id="sym-119844"></a>

## FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget::__anond63b3b780102

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.cpp, строка 65 · function

```
FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget::__anond63b3b780102(const void* InColumnData)
```

Лямбда AST · строки 65–72

```
64 Захват лямбды — []
66 Если (const FTableRowParentColumn* ParentColumn = static_cast<const FTableRowParentColumn *>(InColumnData))
68   Возвращает ParentColumn->Parent
71 Возвращает InvalidRowHandle
```

<a id="sym-119845"></a>

## FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget::__anond63b3b780202

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.cpp, строка 75 · function

```
FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget::__anond63b3b780202(void* InColumnData)
```

Лямбда AST · строки 75–87

```
74 Захват лямбды — []
76 Если (FChaosVDTableRowParentColumn* ParentColumn = static_cast<FChaosVDTableRowParentColumn *>(InColumnData))
78   Вызывает ParentColumn->Children.Reset(ParentColumn->ChildrenSet.Num())
79   Перебор — for (RowHandle Handle : ParentColumn->ChildrenSet)
81     Вызывает ParentColumn->Children.Emplace(Handle)
83   Возвращает TArrayView<RowHandle>(ParentColumn->Children)
86 Возвращает TArrayView<RowHandle>()
```

<a id="sym-119846"></a>

## FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget::__anond63b3b780302

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.cpp, строка 91 · function

```
FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget::__anond63b3b780302(void* InColumnData, RowHandle InRowHandle)
```

Лямбда AST · строки 91–96

```
89 Захват лямбды — []
92 Если (FChaosVDTableRowParentColumn* ParentColumn = static_cast<FChaosVDTableRowParentColumn*>(InColumnData))
94   Записывает в ParentColumn->ParentObject значение InRowHandle
```

<a id="sym-119847"></a>

## FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget::__anond63b3b780402

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.cpp, строка 107 · function

```
FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget::__anond63b3b780402(SSceneOutliner* Outliner)
```

Лямбда AST · строки 107–112

```
106 Захват лямбды — [this, PlaybackController, &Params]
108 Записывает в Params.SceneOutliner значение Outliner
111 Возвращает new FChaosVDWorldOutlinerMode(Params, GetChaosVDScene(), PlaybackController)
```

<a id="sym-119848"></a>

## FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget::__anond63b3b780502

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.cpp, строка 126 · function

```
FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget::__anond63b3b780502(float DeltaTime)
```

Лямбда AST · строки 126–133

```
125 Захват лямбды — [WeakOutliner = SceneOutlinerWidget.ToWeakPtr()]
127 Если (TSharedPtr<ISceneOutliner> OutlinerPtr = WeakOutliner.Pin())
129   Вызывает OutlinerPtr->FullRefresh()
132 Возвращает false
```

<a id="sym-119849"></a>

## FChaosVDWorldOutlinerTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.cpp, строка 136 · function

```
TSharedRef<SDockTab> FChaosVDWorldOutlinerTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 136–156

```
138 Вызывает CreateWorldOutlinerWidget()
140 Объявляет — TSharedRef<SDockTab> OutlinerTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("Physics World Outliner", "Physics World Outliner")) .ToolTipText(LOCTEXT("PhysicsWorldOutlinerTabToolTip", "Hierarchy view of the physics objects by category"));
146 Вызывает OutlinerTab->SetContent ( SceneOutlinerWidget.ToSharedRef() )
151 Вызывает OutlinerTab->SetTabIcon(FChaosVDStyle::Get().GetBrush("TabIconWorldOutliner"))
153 Вызывает HandleTabSpawned(OutlinerTab)
155 Возвращает OutlinerTab
```

<a id="sym-119850"></a>

## FChaosVDWorldOutlinerTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.cpp, строка 158 · function

```
void FChaosVDWorldOutlinerTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

AST · строки 158–166

```
160 Вызывает FTSTicker::RemoveTicker(DeferredOutlinerUpdateHandle)
161 Записывает в DeferredOutlinerUpdateHandle значение FTSTicker::FDelegateHandle()
163 Вызывает FChaosVDTabSpawnerBase::HandleTabClosed(InTabClosed)
165 Вызывает SceneOutlinerWidget.Reset()
```

<a id="sym-119851"></a>

## FChaosVDWorldOutlinerTab::FChaosVDWorldOutlinerTab

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.h, строка 29 · function

```
FChaosVDWorldOutlinerTab::FChaosVDWorldOutlinerTab(const FName & InTabID,TSharedPtr<FTabManager> InTabManager,TWeakPtr<SChaosVDMainTab> InOwningTabWidget)
```

AST · строки 29–31

```
29 Инициализирует — : FChaosVDTabSpawnerBase(InTabID, InTabManager, InOwningTabWidget)
30 Пустое тело функции.
```

<a id="sym-119852"></a>

## FChaosVDWorldOutlinerTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.h, строка 33 · prototype

```
TSharedRef<SDockTab> FChaosVDWorldOutlinerTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0120.md#sym-119849)

<a id="sym-119853"></a>

## FChaosVDWorldOutlinerTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.h, строка 34 · prototype

```
void FChaosVDWorldOutlinerTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

[Разбор связанной реализации](symbols-0120.md#sym-119850)

<a id="sym-119854"></a>

## FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget

Plugins/ChaosVD/Source/ChaosVD/Private/ChaosVDWorldOutlinerTab.h, строка 37 · prototype

```
void FChaosVDWorldOutlinerTab::CreateWorldOutlinerWidget()
```

[Разбор связанной реализации](symbols-0120.md#sym-119843)

<a id="sym-119855"></a>

## UChaosVDAdditionalGTDataRouterComponent::UpdateFromSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDAdditionalGTDataRouterComponent.cpp, строка 11 · function

```
void UChaosVDAdditionalGTDataRouterComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

AST · строки 11–28

```
13 Если (!EnumHasAnyFlags(InSolverFrameData.GetAttributes(), EChaosVDSolverFrameAttributes::HasGTDataToReRoute))
15   Завершает вызов без значения
18 Если (AChaosVDSolverInfoActor* Owner = Cast<AChaosVDSolverInfoActor>(GetOwner()))
20   Если (TSharedPtr<FChaosVDScene> CVDScene = Owner->GetScene().Pin())
22     Если (TSharedPtr<FChaosVDGameFrameDataWrapper> GTFrameDataWrapper = InSolverFrameData.GetCustomData().GetData<FChaosVDGameFrameDataWrapper>())
24       Вызывает CVDScene->OnSceneUpdated().AddUObject(this, &UChaosVDAdditionalGTDataRouterComponent::ApplyDelayedSolverFrameDataUpdate, GTFrameDataWrapper)
```

<a id="sym-119856"></a>

## UChaosVDAdditionalGTDataRouterComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDAdditionalGTDataRouterComponent.cpp, строка 30 · function

```
void UChaosVDAdditionalGTDataRouterComponent::ClearData()
```

AST · строки 30–40

```
32 Объявляет — AChaosVDSolverInfoActor* Owner = Cast<AChaosVDSolverInfoActor>(GetOwner());
33 Объявляет — TSharedPtr<FChaosVDScene> CVDScene = Owner ? Owner->GetScene().Pin() : nullptr;
34 Если (!CVDScene)
36   Завершает вызов без значения
39 Вызывает CVDScene->OnSceneUpdated().RemoveAll(this)
```

<a id="sym-119857"></a>

## UChaosVDAdditionalGTDataRouterComponent::ApplyDelayedSolverFrameDataUpdate

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDAdditionalGTDataRouterComponent.cpp, строка 42 · function

```
void UChaosVDAdditionalGTDataRouterComponent::ApplyDelayedSolverFrameDataUpdate(TSharedPtr<FChaosVDGameFrameDataWrapper> PendingFrameUpdate)
```

AST · строки 42–80

```
44 Объявляет — AChaosVDSolverInfoActor* Owner = Cast<AChaosVDSolverInfoActor>(GetOwner());
45 Объявляет — TSharedPtr<FChaosVDScene> CVDScene = Owner ? Owner->GetScene().Pin() : nullptr;
46 Если (!CVDScene)
48   Завершает вызов без значения
51 Вызывает CVDScene->OnSceneUpdated().RemoveAll(this)
53 Если (PendingFrameUpdate)
55   Если (TSharedPtr<FChaosVDGameFrameDataWrapperContext> FrameDataContext = PendingFrameUpdate->FrameData->GetCustomDataHandler().GetData<FChaosVDGameFrameDataWrapperContext>())
57     Объявляет — bool bHasNewData = false;
58     Перебор — for (int32 SupportedSolverID : FrameDataContext->SupportedSolverIDs)
60       Если (AChaosVDSolverInfoActor* SolverInfoActor = CVDScene->GetSolverInfoActor(SupportedSolverID))
62         Объявляет — AChaosVDDataContainerBaseActor::FScopedGameFrameDataReRouting ScopedGTDataUpdate(SolverInfoActor);
63         Вызывает SolverInfoActor->UpdateFromNewGameFrameData(*PendingFrameUpdate->FrameData)
64         Записывает в bHasNewData значение true
66       Иначе
68         Объявляет — AChaosVDDataContainerBaseActor::FScopedGameFrameDataReRouting ScopedGTDataUpdate(Owner);
69         Вызывает Owner->UpdateFromNewGameFrameData(*PendingFrameUpdate->FrameData)
70         Записывает в bHasNewData значение true
74     Если (bHasNewData)
76       Вызывает CVDScene->RequestUpdate()
```

<a id="sym-119858"></a>

## UChaosVDAdditionalGTDataRouterComponent::UpdateFromSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDAdditionalGTDataRouterComponent.h, строка 19 · prototype

```
void UChaosVDAdditionalGTDataRouterComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119855)

<a id="sym-119859"></a>

## UChaosVDAdditionalGTDataRouterComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDAdditionalGTDataRouterComponent.h, строка 21 · prototype

```
void UChaosVDAdditionalGTDataRouterComponent::ClearData()
```

[Разбор связанной реализации](symbols-0120.md#sym-119856)

<a id="sym-119860"></a>

## UChaosVDAdditionalGTDataRouterComponent::ApplyDelayedSolverFrameDataUpdate

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDAdditionalGTDataRouterComponent.h, строка 23 · prototype

```
void UChaosVDAdditionalGTDataRouterComponent::ApplyDelayedSolverFrameDataUpdate(TSharedPtr<FChaosVDGameFrameDataWrapper> PendingFrameUpdate)
```

[Разбор связанной реализации](symbols-0120.md#sym-119857)

<a id="sym-119861"></a>

## UChaosVDConstraintDataComponent::UChaosVDConstraintDataComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.cpp, строка 11 · function

```
UChaosVDConstraintDataComponent::UChaosVDConstraintDataComponent()
```

AST · строки 11–16

```
13 Вызывает SetCanEverAffectNavigation(false)
14 Записывает в bNavigationRelevant значение false
15 Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-119862"></a>

## UChaosVDConstraintDataComponent::GetConstraintsForParticle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.cpp, строка 18 · function

```
const FChaosVDConstraintDataArray * UChaosVDConstraintDataComponent::GetConstraintsForParticle(int32 ParticleID,EChaosVDParticlePairSlot Options) const
```

AST · строки 18–21

```
20 Возвращает Chaos::VisualDebugger::Utils::GetDataFromParticlePairMaps<FChaosVDConstraintDataByParticleMap, TSharedPtr<FChaosVDConstraintDataWrapperBase>>(ConstraintByParticle0, ConstraintByParticle1, ParticleID, Options)
```

<a id="sym-119863"></a>

## UChaosVDConstraintDataComponent::GetConstraintByIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.cpp, строка 23 · function

```
TSharedPtr<FChaosVDConstraintDataWrapperBase> UChaosVDConstraintDataComponent::GetConstraintByIndex(int32 ConstraintIndex)
```

AST · строки 23–31

```
25 Если (TSharedPtr<FChaosVDConstraintDataWrapperBase>* ConstraintPtrPtr = ConstraintByConstraintIndex.Find(ConstraintIndex))
27   Возвращает *ConstraintPtrPtr
30 Возвращает nullptr
```

<a id="sym-119864"></a>

## UChaosVDConstraintDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.cpp, строка 33 · function

```
void UChaosVDConstraintDataComponent::ClearData()
```

AST · строки 33–39

```
35 Вызывает AllConstraints.Empty()
36 Вызывает ConstraintByParticle0.Empty()
37 Вызывает ConstraintByParticle1.Empty()
38 Вызывает ConstraintByConstraintIndex.Empty()
```

<a id="sym-119865"></a>

## UChaosVDConstraintDataComponent::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.cpp, строка 41 · function

```
void UChaosVDConstraintDataComponent::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

AST · строки 41–47

```
43 Вызывает Super::AppendSceneCompositionTestData(OutStateTestData)
45 Объявляет — int32& CurrentCount = OutStateTestData.ObjectsCountByType.FindOrAdd(Chaos::VD::Test::SceneObjectTypes::CollisionConstraint);
46 Обновляет CurrentCount операцией += с AllConstraints.Num()
```

<a id="sym-119866"></a>

## UChaosVDConstraintDataComponent::UChaosVDConstraintDataComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.h, строка 21 · prototype

```
UChaosVDConstraintDataComponent::UChaosVDConstraintDataComponent()
```

[Разбор связанной реализации](symbols-0120.md#sym-119861)

<a id="sym-119867"></a>

## UChaosVDConstraintDataComponent::UpdateConstraintData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.h, строка 24 · prototype

```
void UChaosVDConstraintDataComponent::UpdateConstraintData(const TArray<TSharedPtr<ConstraintDataType>> & InData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119873)

<a id="sym-119868"></a>

## UChaosVDConstraintDataComponent::GetAllConstraints

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.h, строка 26 · function

```
const FChaosVDConstraintDataArray & UChaosVDConstraintDataComponent::GetAllConstraints() const
```

Границы Ctags · строки 26–26

```
26 Возвращает AllConstraints
```

<a id="sym-119869"></a>

## UChaosVDConstraintDataComponent::GetConstraintsForParticle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.h, строка 27 · prototype

```
const FChaosVDConstraintDataArray * UChaosVDConstraintDataComponent::GetConstraintsForParticle(int32 ParticleID,EChaosVDParticlePairSlot Options) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119862)

<a id="sym-119870"></a>

## UChaosVDConstraintDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.h, строка 29 · prototype

```
void UChaosVDConstraintDataComponent::ClearData()
```

[Разбор связанной реализации](symbols-0120.md#sym-119864)

<a id="sym-119871"></a>

## UChaosVDConstraintDataComponent::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.h, строка 31 · prototype

```
void UChaosVDConstraintDataComponent::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119865)

<a id="sym-119872"></a>

## UChaosVDConstraintDataComponent::GetConstraintByIndex

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.h, строка 35 · prototype

```
TSharedPtr<FChaosVDConstraintDataWrapperBase> UChaosVDConstraintDataComponent::GetConstraintByIndex(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-0120.md#sym-119863)

<a id="sym-119873"></a>

## UChaosVDConstraintDataComponent::UpdateConstraintData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataComponent.h, строка 47 · function

```
void UChaosVDConstraintDataComponent::UpdateConstraintData(const TArray<TSharedPtr<ConstraintDataType>> & InData)
```

AST · строки 47–68

```
49 Вызывает ClearData()
51 Вызывает AllConstraints.Reserve(InData.Num())
52 Вызывает ConstraintByParticle0.Reserve(InData.Num())
53 Вызывает ConstraintByParticle1.Reserve(InData.Num())
54 Вызывает ConstraintByConstraintIndex.Reserve(InData.Num())
56 Перебор — for (const TSharedPtr<FChaosVDConstraintDataWrapperBase>& Constraint : InData)
58   Если (!Constraint)
60     Переходит к следующей итерации — continue;
63   Вызывает AllConstraints.Emplace(Constraint)
64   Вызывает ConstraintByConstraintIndex.Add(Constraint->GetConstraintIndex(), Constraint)
65   Вызывает Chaos::VisualDebugger::Utils::AddDataDataToParticleIDMap(ConstraintByParticle0, Constraint, Constraint->GetParticleIDAtSlot(EChaosVDParticlePairIndex::Index_0))
66   Вызывает Chaos::VisualDebugger::Utils::AddDataDataToParticleIDMap(ConstraintByParticle1, Constraint, Constraint->GetParticleIDAtSlot(EChaosVDParticlePairIndex::Index_1))
```

<a id="sym-119874"></a>

## Chaos::VisualDebugger::Utils::AddDataDataToParticleIDMap

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataHelpers.h, строка 22 · function

```
void Chaos::VisualDebugger::Utils::AddDataDataToParticleIDMap(MapType & MapToUpdate,const TData & MidPhaseData,int32 ParticleID)
```

AST · строки 22–32

```
24 Если (TArray<TData>* ParticleCollisionData = MapToUpdate.Find(ParticleID))
26   Вызывает ParticleCollisionData->Add(MidPhaseData)
28 Иначе
30   Вызывает MapToUpdate.Add(ParticleID, { MidPhaseData })
```

<a id="sym-119875"></a>

## Chaos::VisualDebugger::Utils::GetDataFromParticlePairMaps

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDConstraintDataHelpers.h, строка 35 · function

```
const TArray<TData> * Chaos::VisualDebugger::Utils::GetDataFromParticlePairMaps(const MapType & Map0ToQuery,const MapType & Map1ToQuery,int32 ParticleID,EChaosVDParticlePairSlot Options)
```

AST · строки 35–57

```
37 Выбор ветви — switch (Options)
39   Ветка EChaosVDParticlePairSlot::Primary
41     Возвращает Map0ToQuery.Find(ParticleID)
42     Выходит из ближайшего цикла или switch — break;
44   Ветка EChaosVDParticlePairSlot::Secondary
46     Возвращает Map1ToQuery.Find(ParticleID)
47     Выходит из ближайшего цикла или switch — break;
49   Ветка EChaosVDParticlePairSlot::Any
51     Объявляет — const TArray<TData>* FoundMidPhasesContainer = Map0ToQuery.Find(ParticleID);
52     Возвращает FoundMidPhasesContainer ? FoundMidPhasesContainer : Map1ToQuery.Find(ParticleID)
53     Выходит из ближайшего цикла или switch — break;
56 Возвращает nullptr
```

<a id="sym-119876"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateVisibilityForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 13 · function

```
void UChaosVDInstancedStaticMeshComponent::UpdateVisibilityForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

AST · строки 13–22

```
15 Если (InInstanceHandle->GetMeshComponent() != this)
17   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Attempted to update a mesh instance using a handle from another component. No instances were updated | Handle Component [%ls] | Current Component [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(InInstanceHandle->GetMeshComponent()), *GetNameSafe(this))
18   Завершает вызов без значения
21 Вызывает EnqueueMeshInstanceOperation(InInstanceHandle, EChaosVDMeshInstanceOperationsFlags::TransformUpdate)
```

<a id="sym-119877"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateSelectionStateForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 24 · function

```
void UChaosVDInstancedStaticMeshComponent::UpdateSelectionStateForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

AST · строки 24–33

```
26 Если (InInstanceHandle->GetMeshComponent() != this)
28   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Attempted to update a mesh instance using a handle from another component. No instances were updated | Handle Component [%ls] | Current Component [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(InInstanceHandle->GetMeshComponent()), *GetNameSafe(this))
29   Завершает вызов без значения
32 Вызывает EnqueueMeshInstanceOperation(InInstanceHandle, EChaosVDMeshInstanceOperationsFlags::SelectionUpdate)
```

<a id="sym-119878"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateColorForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 35 · function

```
void UChaosVDInstancedStaticMeshComponent::UpdateColorForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

AST · строки 35–59

```
37 Объявляет — FLinearColor NewColor = InInstanceHandle->GetInstanceColor();
41 Объявляет — const bool bIsSolidColor = FMath::IsNearlyEqual(NewColor.A, 1.0f);
42 Объявляет — const bool bMeshComponentSupportsTranslucentInstances = EnumHasAnyFlags(static_cast<EChaosVDMeshAttributesFlags>(MeshComponentAttributeFlags), EChaosVDMeshAttributesFlags::TranslucentGeometry);
43 Если (bIsSolidColor)
45   Если (!ensure(!bMeshComponentSupportsTranslucentInstances))
47     Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Desired Color is not supported in this mesh component [%ls]...", ANSI_TO_TCHAR(__FUNCTION__), *NewColor.ToString())
50 Иначе
52   Если (!ensure(bMeshComponentSupportsTranslucentInstances))
54     Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Desired Color is not supported in this mesh component [%ls]...", ANSI_TO_TCHAR(__FUNCTION__), *NewColor.ToString())
58 Вызывает EnqueueMeshInstanceOperation(InInstanceHandle, EChaosVDMeshInstanceOperationsFlags::ColorUpdate)
```

<a id="sym-119879"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateWorldTransformForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 61 · function

```
void UChaosVDInstancedStaticMeshComponent::UpdateWorldTransformForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

AST · строки 61–70

```
63 Если (InInstanceHandle->GetMeshComponent() != this)
65   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Attempted to update a mesh instance using a handle from another component. No instances were updated | Handle Component [%ls] | Current Component [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(InInstanceHandle->GetMeshComponent()), *GetNameSafe(this))
66   Завершает вызов без значения
69 Вызывает EnqueueMeshInstanceOperation(InInstanceHandle, EChaosVDMeshInstanceOperationsFlags::TransformUpdate)
```

<a id="sym-119880"></a>

## UChaosVDInstancedStaticMeshComponent::Reset

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 72 · function

```
void UChaosVDInstancedStaticMeshComponent::Reset()
```

AST · строки 72–86

```
74 Записывает в bIsMeshReady значение false
75 Записывает в bIsDestroyed значение false
76 Записывает в MeshReadyDelegate значение FChaosVDMeshReadyDelegate()
77 Записывает в ComponentEmptyDelegate значение FChaosVDMeshComponentEmptyDelegate()
79 Вызывает SetStaticMesh(nullptr)
81 Вызывает EmptyOverrideMaterials()
83 Вызывает ClearInstanceHandles()
85 Записывает в CurrentGeometryKey значение 0
```

<a id="sym-119881"></a>

## UChaosVDInstancedStaticMeshComponent::Initialize

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 88 · function

```
void UChaosVDInstancedStaticMeshComponent::Initialize()
```

AST · строки 88–107

```
93 Записывает в bReverseCulling значение EnumHasAnyFlags(MeshComponentAttributeFlags, EChaosVDMeshAttributesFlags::MirroredGeometry)
95 Объявляет — TSharedPtr<FChaosVDGeometryBuilder> GeometryBuilder = GeometryBuilderWeakPtr.Pin();
96 Если (ensure(GeometryBuilder))
98   Если (!ensure(!HasOverrideMaterials()))
100     Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] | Component [%ls] already had a material, which is not expected!. It likely it was modified after being disposed.", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(this))
102     Вызывает EmptyOverrideMaterials()
105   Вызывает GeometryBuilder->RequestMaterialUpdate(this)
```

<a id="sym-119882"></a>

## UChaosVDInstancedStaticMeshComponent::SetGeometryBuilder

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 109 · function

```
void UChaosVDInstancedStaticMeshComponent::SetGeometryBuilder(TWeakPtr<FChaosVDGeometryBuilder> GeometryBuilder)
```

Выполняет присваивание GeometryBuilderWeakPtr из GeometryBuilder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в GeometryBuilderWeakPtr значение GeometryBuilder
```

<a id="sym-119883"></a>

## UChaosVDInstancedStaticMeshComponent::GetMaterialType

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 114 · function

```
EChaosVDMaterialType UChaosVDInstancedStaticMeshComponent::GetMaterialType() const
```

AST · строки 114–122

```
116 Если (EnumHasAnyFlags(MeshComponentAttributeFlags, EChaosVDMeshAttributesFlags::TranslucentGeometry))
118   Возвращает EChaosVDMaterialType::ISMCTranslucent
121 Возвращает EChaosVDMaterialType::ISMCOpaque
```

<a id="sym-119884"></a>

## UChaosVDInstancedStaticMeshComponent::OnDisposed

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 124 · function

```
void UChaosVDInstancedStaticMeshComponent::OnDisposed()
```

AST · строки 124–143

```
126 Вызывает Reset()
128 Записывает в bIsDestroyed значение true
130 Вызывает SetRelativeTransform(FTransform::Identity)
132 Если (IsRegistered())
134   Вызывает UnregisterComponent()
137 Если (AActor* Owner = GetOwner())
139   Вызывает Owner->RemoveOwnedComponent(this)
142 Вызывает FTSTicker::RemoveTicker(ExternalTickerHandle)
```

<a id="sym-119885"></a>

## UChaosVDInstancedStaticMeshComponent::ExternalTick

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 145 · function

```
bool UChaosVDInstancedStaticMeshComponent::ExternalTick(float DeltaTime)
```

AST · строки 145–149

```
147 Вызывает ProcessChanges()
148 Возвращает true
```

<a id="sym-119886"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 151 · function

```
bool UChaosVDInstancedStaticMeshComponent::UpdateGeometryKey(const uint32 NewHandleGeometryKey)
```

AST · строки 151–166

```
153 Если (CurrentGeometryKey != 0 && CurrentGeometryKey != NewHandleGeometryKey)
155   Вызывает ensure(false)
157   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Attempted to add a mesh instance belonging to another geometry key. No instance was added | CurrentKey [%u] | New Key [%u]", ANSI_TO_TCHAR(__FUNCTION__), CurrentGeometryKey, NewHandleGeometryKey)
158   Возвращает false
160 Иначе
162   Записывает в CurrentGeometryKey значение NewHandleGeometryKey
165 Возвращает true
```

<a id="sym-119887"></a>

## UChaosVDInstancedStaticMeshComponent::AddMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 168 · function

```
TSharedPtr<FChaosVDInstancedMeshData> UChaosVDInstancedStaticMeshComponent::AddMeshInstance(const FTransform InstanceTransform,bool bIsWorldSpace,const TSharedRef<FChaosVDExtractedGeometryDataHandle> & InGeometryHandle,int32 ParticleID,int32 SolverID)
```

AST · строки 168–182

```
170 Объявляет — const TSharedPtr<FChaosVDInstancedMeshData> InstanceHandle = MakeShared<FChaosVDInstancedMeshData>(INDEX_NONE, this, ParticleID, SolverID, InGeometryHandle);
172 Объявляет — const uint32 NewHandleGeometryKey = InGeometryHandle->GetGeometryKey();
174 Если (!UpdateGeometryKey(NewHandleGeometryKey))
176   Возвращает nullptr
179 Вызывает EnqueueMeshInstanceOperation(InstanceHandle.ToSharedRef(), EChaosVDMeshInstanceOperationsFlags::Add)
181 Возвращает InstanceHandle
```

<a id="sym-119888"></a>

## UChaosVDInstancedStaticMeshComponent::AddExistingMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 184 · function

```
void UChaosVDInstancedStaticMeshComponent::AddExistingMeshInstance(const TSharedRef<FChaosVDInstancedMeshData> & InMeshDataHandle)
```

AST · строки 184–197

```
186 Объявляет — const uint32 NewHandleGeometryKey = InMeshDataHandle->ExtractedGeometryHandle->GetGeometryKey();
188 Если (!UpdateGeometryKey(NewHandleGeometryKey))
190   Завершает вызов без значения
193 Вызывает InMeshDataHandle->SetMeshInstanceIndex(INDEX_NONE)
194 Вызывает InMeshDataHandle->SetMeshComponent(this)
196 Вызывает EnqueueMeshInstanceOperation(InMeshDataHandle, EChaosVDMeshInstanceOperationsFlags::Add)
```

<a id="sym-119889"></a>

## UChaosVDInstancedStaticMeshComponent::RemoveMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 199 · function

```
void UChaosVDInstancedStaticMeshComponent::RemoveMeshInstance(const TSharedRef<FChaosVDInstancedMeshData> & InHandleToRemove,ERemovalMode Mode)
```

AST · строки 199–240

```
201 Если (InHandleToRemove->GetMeshComponent() != this)
203   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Attempted to remove a mesh instace using a handle from another component. No instanced were removed | Handle Component [%ls] | Current Component [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(InHandleToRemove->GetMeshComponent()), *GetNameSafe(this))
204   Завершает вызов без значения
207 Если (Mode == ERemovalMode::Deferred)
209   Вызывает EnqueueMeshInstanceOperation(InHandleToRemove, EChaosVDMeshInstanceOperationsFlags::Remove)
211 Иначе
213   Вызывает PendingOperationsByInstance.Remove(InHandleToRemove)
215   Объявляет — int32 InstanceIndex = InHandleToRemove->GetMeshInstanceIndex();
217   Если (InstanceIndex == INDEX_NONE)
220     Завершает вызов без значения
223   Если (!ensure(!InHandleToRemove->IsPendingDestroy()))
225     Завершает вызов без значения
229   Объявляет — const int32 CurrentInstanceCount = GetInstanceCount();
230   Если (!ensure(IsValidInstance(InstanceIndex)))
232     Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Mesh Data Handle has an invalid instance index. No instanced were removed | Handle Instance Index [%d] | Current Instance Count [%d]", ANSI_TO_TCHAR(__FUNCTION__), InHandleToRemove->GetMeshInstanceIndex(), CurrentInstanceCount)
233     Завершает вызов без значения
237   Вызывает RemoveInstance(InstanceIndex)
238   Вызывает InHandleToRemove->SetMeshInstanceIndex(INDEX_NONE)
```

<a id="sym-119890"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateInstanceHandle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 242 · function

```
void UChaosVDInstancedStaticMeshComponent::UpdateInstanceHandle(int32 OldIndex,int32 NewIndex)
```

AST · строки 242–261

```
244 Объявляет — TSharedPtr<FChaosVDInstancedMeshData> RelocatedHandle;
245 Вызывает ensure(CurrentInstanceHandlesByIndex.RemoveAndCopyValue(OldIndex, RelocatedHandle))
247 Если (!ensure(RelocatedHandle->GetMeshComponent() == this))
249   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Trying to update an instance from another component | Handle Component [%ls] | This component [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(RelocatedHandle->GetMeshComponent()), *GetNameSafe(this))
252 Если (RelocatedHandle)
254   Вызывает RelocatedHandle->SetMeshInstanceIndex(NewIndex)
256   Если (NewIndex != INDEX_NONE)
258     Вызывает CurrentInstanceHandlesByIndex.Add(NewIndex, RelocatedHandle)
```

<a id="sym-119891"></a>

## UChaosVDInstancedStaticMeshComponent::HandleInstanceIndexUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 263 · function

```
void UChaosVDInstancedStaticMeshComponent::HandleInstanceIndexUpdated(TArrayView<const FInstancedStaticMeshDelegates::FInstanceIndexUpdateData> InIndexUpdates)
```

AST · строки 263–297

```
265 Объявляет — bool bComponentCleared = false;
266 Перебор — for (const FInstancedStaticMeshDelegates::FInstanceIndexUpdateData& IndexUpdateData : InIndexUpdates)
268   Выбор ветви — switch (IndexUpdateData.Type)
270     Ветка FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Added
271       Выходит из ближайшего цикла или switch — break;
272     Ветка FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Relocated
274       Вызывает UpdateInstanceHandle(IndexUpdateData.OldIndex, IndexUpdateData.Index)
275       Выходит из ближайшего цикла или switch — break;
277     Ветка FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Removed
279       Вызывает UpdateInstanceHandle(IndexUpdateData.Index, INDEX_NONE)
280       Выходит из ближайшего цикла или switch — break;
282     Ветка FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Destroyed
283     Ветка FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Cleared
285       Записывает в bComponentCleared значение true
286       Выходит из ближайшего цикла или switch — break;
288     Ветка default
289       Выходит из ближайшего цикла или switch — break;
291 Операция — ;
293 Если (bComponentCleared)
295   Вызывает ClearInstanceHandles()
```

<a id="sym-119892"></a>

## UChaosVDInstancedStaticMeshComponent::Modify

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 299 · function

```
bool UChaosVDInstancedStaticMeshComponent::Modify(bool bAlwaysMarkDirty)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 299–303

```
302 Возвращает false
```

<a id="sym-119893"></a>

## UChaosVDInstancedStaticMeshComponent::IsNavigationRelevant

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 305 · function

```
bool UChaosVDInstancedStaticMeshComponent::IsNavigationRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 305–308

```
307 Возвращает false
```

<a id="sym-119894"></a>

## UChaosVDInstancedStaticMeshComponent::ClearInstanceHandles

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 310 · function

```
void UChaosVDInstancedStaticMeshComponent::ClearInstanceHandles()
```

AST · строки 310–314

```
312 Вызывает CurrentInstanceHandlesByIndex.Reset()
313 Вызывает PendingOperationsByInstance.Reset()
```

<a id="sym-119895"></a>

## UChaosVDInstancedStaticMeshComponent::OnAcquired

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 316 · function

```
void UChaosVDInstancedStaticMeshComponent::OnAcquired()
```

AST · строки 316–321

```
318 Записывает в bIsDestroyed значение false
320 Записывает в ExternalTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UChaosVDInstancedStaticMeshComponent::ExternalTick))
```

<a id="sym-119896"></a>

## UChaosVDInstancedStaticMeshComponent::EnqueueMeshInstanceOperation

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 323 · function

```
void UChaosVDInstancedStaticMeshComponent::EnqueueMeshInstanceOperation(const TSharedRef<FChaosVDInstancedMeshData> & MeshInstanceHandle,EChaosVDMeshInstanceOperationsFlags Operation)
```

AST · строки 323–373

```
325 Если (!ensure(!bIsDestroyed))
327   Завершает вызов без значения
330 Если (!ensure(!MeshInstanceHandle->IsPendingDestroy()))
332   Завершает вызов без значения
335 Если (EChaosVDMeshInstanceOperationsFlags* PendingOperation = PendingOperationsByInstance.Find(MeshInstanceHandle))
337   Если (EnumHasAnyFlags(Operation, EChaosVDMeshInstanceOperationsFlags::Remove))
339     Объявляет — const int32 CurrentInstanceCount = GetInstanceCount();
341     Если (CurrentInstanceCount == 0)
344       Вызывает PendingOperationsByInstance.Remove(MeshInstanceHandle)
346     Иначе
348       Если (EnumHasAnyFlags(*PendingOperation, EChaosVDMeshInstanceOperationsFlags::Add))
350         Вызывает ensure(MeshInstanceHandle->GetMeshInstanceIndex() == INDEX_NONE)
351         Вызывает PendingOperationsByInstance.Remove(MeshInstanceHandle)
352         Завершает вызов без значения
356       Записывает в *PendingOperation значение Operation
359   Иначе
359     Если (EnumHasAnyFlags(Operation, EChaosVDMeshInstanceOperationsFlags::Add))
361       Вызывает EnumRemoveFlags(*PendingOperation, EChaosVDMeshInstanceOperationsFlags::Remove)
363     Иначе
365       Вызывает EnumRemoveFlags(*PendingOperation, EChaosVDMeshInstanceOperationsFlags::Remove)
366       Вызывает EnumAddFlags(*PendingOperation, Operation)
369 Иначе
371   Вызывает PendingOperationsByInstance.Add(MeshInstanceHandle, Operation)
```

<a id="sym-119897"></a>

## UChaosVDInstancedStaticMeshComponent::CancelMeshInstanceOperation

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 375 · function

```
void UChaosVDInstancedStaticMeshComponent::CancelMeshInstanceOperation(const TSharedRef<FChaosVDInstancedMeshData> & MeshInstanceHandle,EChaosVDMeshInstanceOperationsFlags Operation)
```

AST · строки 375–386

```
377 Если (EChaosVDMeshInstanceOperationsFlags* PendingOperation = PendingOperationsByInstance.Find(MeshInstanceHandle))
379   Вызывает EnumRemoveFlags(*PendingOperation, Operation)
381   Если (*PendingOperation == EChaosVDMeshInstanceOperationsFlags::None)
383     Вызывает PendingOperationsByInstance.Remove(MeshInstanceHandle)
```

<a id="sym-119898"></a>

## UChaosVDInstancedStaticMeshComponent::CanExecuteOperation

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 388 · function

```
bool UChaosVDInstancedStaticMeshComponent::CanExecuteOperation(EChaosVDMeshInstanceOperationsFlags Operation,EChaosVDMeshInstanceOperationsFlags PendingOperations)
```

AST · строки 388–403

```
390 Если (!EnumHasAnyFlags(PendingOperations, Operation))
392   Возвращает false
395 Если (EnumHasAnyFlags(Operation, EChaosVDMeshInstanceOperationsFlags::ColorUpdate) || EnumHasAnyFlags(Operation, EChaosVDMeshInstanceOperationsFlags::SelectionUpdate) || EnumHasAnyFlags(Operation, EChaosVDMeshInstanceOperationsFlags::TransformUpdate))
399   Возвращает !EnumHasAnyFlags(PendingOperations, EChaosVDMeshInstanceOperationsFlags::Add)
402 Возвращает true
```

<a id="sym-119899"></a>

## UChaosVDInstancedStaticMeshComponent::ProcessChanges

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 405 · function

```
void UChaosVDInstancedStaticMeshComponent::ProcessChanges()
```

AST · строки 405–505

```
407 Если (bIsMeshReady)
409   Объявляет — bool bHasSelectionChange = false;
410   Цикл — for (TMap<TSharedPtr<FChaosVDInstancedMeshData>, EChaosVDMeshInstanceOperationsFlags>::TIterator HandleOperationsIterator = PendingOperationsByInstance.CreateIterator(); HandleOperationsIterator; ++HandleOperationsIterator)
412     Объявляет — TPair<TSharedPtr<FChaosVDInstancedMeshData>, EChaosVDMeshInstanceOperationsFlags>& OperationHandle = *HandleOperationsIterator;
414     Если (CanExecuteOperation(EChaosVDMeshInstanceOperationsFlags::Add, OperationHandle.Value))
416       Объявляет — int32 InstanceIndex = AddInstance(OperationHandle.Key->GetWorldTransform(), true);
417       Вызывает OperationHandle.Key->SetMeshInstanceIndex(InstanceIndex)
419       Вызывает CurrentInstanceHandlesByIndex.Add(InstanceIndex, OperationHandle.Key)
421       Вызывает EnumRemoveFlags(OperationHandle.Value, EChaosVDMeshInstanceOperationsFlags::Add)
424     Если (CanExecuteOperation(EChaosVDMeshInstanceOperationsFlags::TransformUpdate, OperationHandle.Value))
426       Объявляет — constexpr bool bIsWorldSpaceTransform = true;
427       Объявляет — constexpr bool bMarkRenderDirty = true;
428       Объявляет — constexpr bool bTeleport = true;
430       Объявляет — FTransform Transform = OperationHandle.Key->GetWorldTransform();
431       Если (!OperationHandle.Key->GetVisibility())
434         Вызывает Transform.SetScale3D(FVector::ZeroVector)
437       Вызывает UpdateInstanceTransform(OperationHandle.Key->GetMeshInstanceIndex(), Transform, bIsWorldSpaceTransform, bMarkRenderDirty, bTeleport)
439       Вызывает EnumRemoveFlags(OperationHandle.Value, EChaosVDMeshInstanceOperationsFlags::TransformUpdate)
442     Если (CanExecuteOperation(EChaosVDMeshInstanceOperationsFlags::ColorUpdate, OperationHandle.Value))
444       Вызывает SetNumCustomDataFloats(4)
445       Объявляет — FLinearColor NewColor = OperationHandle.Key->GetInstanceColor();
446       Вызывает SetCustomData(OperationHandle.Key->GetMeshInstanceIndex(), TArrayView<float>(reinterpret_cast<float*>(&NewColor), 4))
448       Вызывает EnumRemoveFlags(OperationHandle.Value, EChaosVDMeshInstanceOperationsFlags::ColorUpdate)
451     Если (CanExecuteOperation(EChaosVDMeshInstanceOperationsFlags::SelectionUpdate, OperationHandle.Value))
453       Объявляет — const int32 InstanceIndex = OperationHandle.Key->GetMeshInstanceIndex();
455       Если (!ensure(IsValidInstance(InstanceIndex)))
457         Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Attempted to update a mesh instance using a handle with an invalid instance index | Handle Instance Index [%d] | Current Instance Conut [%d]", ANSI_TO_TCHAR(__FUNCTION__), InstanceIndex, GetInstanceCount())
458         Вызывает EnumRemoveFlags(OperationHandle.Value, EChaosVDMeshInstanceOperationsFlags::SelectionUpdate)
460       Иначе
462         Вызывает NotifySMInstanceSelectionChanged({this, InstanceIndex}, OperationHandle.Key->InstanceState.bIsSelected)
463         Вызывает EnumRemoveFlags(OperationHandle.Value, EChaosVDMeshInstanceOperationsFlags::SelectionUpdate)
464         Записывает в bHasSelectionChange значение true
468     Если (CanExecuteOperation(EChaosVDMeshInstanceOperationsFlags::Remove, OperationHandle.Value))
470       Объявляет — int32 InstanceIndex = OperationHandle.Key->GetMeshInstanceIndex();
471       Объявляет — const int32 CurrentInstanceCount = GetInstanceCount();
473       Если (!ensure(IsValidInstance(InstanceIndex)))
475         Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Mesh Data Handle has an invalid instance index. No instanced were removed | Handle Instance Index [%d] | Current Instance Count [%d]", ANSI_TO_TCHAR(__FUNCTION__), OperationHandle.Key->GetMeshInstanceIndex(), CurrentInstanceCount)
477       Иначе
479         Вызывает RemoveInstance(InstanceIndex)
480         Вызывает OperationHandle.Key->SetMeshInstanceIndex(INDEX_NONE)
484       Записывает в OperationHandle.Value значение EChaosVDMeshInstanceOperationsFlags::None
487     Если (OperationHandle.Value == EChaosVDMeshInstanceOperationsFlags::None)
489       Вызывает HandleOperationsIterator.RemoveCurrent()
493   Если (bHasSelectionChange)
495     Вызывает SChaosVDPlaybackViewport::ExecuteExternalViewportInvalidateRequest()
498   Если (CurrentInstanceHandlesByIndex.Num() == 0 && PendingOperationsByInstance.Num() == 0)
500     Вызывает ensure(GetInstanceCount() == 0)
502     Вызывает ComponentEmptyDelegate.Broadcast(this)
```

<a id="sym-119900"></a>

## UChaosVDInstancedStaticMeshComponent::GetGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 507 · function

```
uint32 UChaosVDInstancedStaticMeshComponent::GetGeometryKey() const
```

AST · строки 507–510

```
509 Возвращает CurrentGeometryKey
```

<a id="sym-119901"></a>

## UChaosVDInstancedStaticMeshComponent::GetMeshDataInstanceHandle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 512 · function

```
TSharedPtr<FChaosVDInstancedMeshData> UChaosVDInstancedStaticMeshComponent::GetMeshDataInstanceHandle(int32 InstanceIndex) const
```

AST · строки 512–520

```
514 Если (const TSharedPtr<FChaosVDInstancedMeshData>* FoundHandle = CurrentInstanceHandlesByIndex.Find(InstanceIndex))
516   Возвращает *FoundHandle
519 Возвращает nullptr
```

<a id="sym-119902"></a>

## UChaosVDInstancedStaticMeshComponent::SetIsMeshReady

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.cpp, строка 522 · function

```
void UChaosVDInstancedStaticMeshComponent::SetIsMeshReady(bool bIsReady)
```

Выполняет присваивание bIsMeshReady из bIsReady. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 522–525

```
524 Записывает в bIsMeshReady значение bIsReady
```

<a id="sym-119903"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 22 · prototype

```
ENUM_CLASS_FLAGS(EChaosVDMeshInstanceOperationsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-119904"></a>

## UChaosVDInstancedStaticMeshComponent::UChaosVDInstancedStaticMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 30 · function

```
UChaosVDInstancedStaticMeshComponent::UChaosVDInstancedStaticMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–39

```
31 Инициализирует — : Super(ObjectInitializer)
33 Вызывает SetRemoveSwap()
34 Вызывает SetCanEverAffectNavigation(false)
35 Записывает в bHasPerInstanceHitProxies значение true
37 Записывает в bOverrideWireframeColor значение true
38 Записывает в WireframeColorOverride значение FColor::White
```

<a id="sym-119905"></a>

## UChaosVDInstancedStaticMeshComponent::EnqueueMeshInstanceOperation

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 41 · prototype

```
void UChaosVDInstancedStaticMeshComponent::EnqueueMeshInstanceOperation(const TSharedRef<FChaosVDInstancedMeshData> & MeshInstanceHandle,EChaosVDMeshInstanceOperationsFlags Operation)
```

[Разбор связанной реализации](symbols-0120.md#sym-119896)

<a id="sym-119906"></a>

## UChaosVDInstancedStaticMeshComponent::CancelMeshInstanceOperation

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 42 · prototype

```
void UChaosVDInstancedStaticMeshComponent::CancelMeshInstanceOperation(const TSharedRef<FChaosVDInstancedMeshData> & MeshInstanceHandle,EChaosVDMeshInstanceOperationsFlags Operation)
```

[Разбор связанной реализации](symbols-0120.md#sym-119897)

<a id="sym-119907"></a>

## UChaosVDInstancedStaticMeshComponent::CanExecuteOperation

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 44 · prototype

```
bool UChaosVDInstancedStaticMeshComponent::CanExecuteOperation(EChaosVDMeshInstanceOperationsFlags Operation,EChaosVDMeshInstanceOperationsFlags PendingOperations)
```

[Разбор связанной реализации](symbols-0120.md#sym-119898)

<a id="sym-119908"></a>

## UChaosVDInstancedStaticMeshComponent::ProcessChanges

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 46 · prototype

```
void UChaosVDInstancedStaticMeshComponent::ProcessChanges()
```

[Разбор связанной реализации](symbols-0120.md#sym-119899)

<a id="sym-119909"></a>

## UChaosVDInstancedStaticMeshComponent::GetGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 50 · prototype

```
uint32 UChaosVDInstancedStaticMeshComponent::GetGeometryKey() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119900)

<a id="sym-119910"></a>

## UChaosVDInstancedStaticMeshComponent::GetMeshDataInstanceHandle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 52 · prototype

```
TSharedPtr<FChaosVDInstancedMeshData> UChaosVDInstancedStaticMeshComponent::GetMeshDataInstanceHandle(int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119901)

<a id="sym-119911"></a>

## UChaosVDInstancedStaticMeshComponent::IsMeshReady

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 54 · function

```
bool UChaosVDInstancedStaticMeshComponent::IsMeshReady() const
```

AST · строки 54–57

```
56 Возвращает bIsMeshReady
```

<a id="sym-119912"></a>

## UChaosVDInstancedStaticMeshComponent::SetIsMeshReady

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 59 · prototype

```
void UChaosVDInstancedStaticMeshComponent::SetIsMeshReady(bool bIsReady)
```

[Разбор связанной реализации](symbols-0120.md#sym-119902)

<a id="sym-119913"></a>

## UChaosVDInstancedStaticMeshComponent::OnMeshReady

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 61 · function

```
FChaosVDMeshReadyDelegate * UChaosVDInstancedStaticMeshComponent::OnMeshReady()
```

Применяет унарный оператор & к MeshReadyDelegate и возвращает результат.

AST · строки 61–64

```
63 Возвращает &MeshReadyDelegate
```

<a id="sym-119914"></a>

## UChaosVDInstancedStaticMeshComponent::OnComponentEmpty

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 66 · function

```
FChaosVDMeshComponentEmptyDelegate * UChaosVDInstancedStaticMeshComponent::OnComponentEmpty()
```

Применяет унарный оператор & к ComponentEmptyDelegate и возвращает результат.

AST · строки 66–69

```
68 Возвращает &ComponentEmptyDelegate
```

<a id="sym-119915"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateVisibilityForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 71 · prototype

```
void UChaosVDInstancedStaticMeshComponent::UpdateVisibilityForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119876)

<a id="sym-119916"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateSelectionStateForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 73 · prototype

```
void UChaosVDInstancedStaticMeshComponent::UpdateSelectionStateForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119877)

<a id="sym-119917"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateColorForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 75 · prototype

```
void UChaosVDInstancedStaticMeshComponent::UpdateColorForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119878)

<a id="sym-119918"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateWorldTransformForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 77 · prototype

```
void UChaosVDInstancedStaticMeshComponent::UpdateWorldTransformForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119879)

<a id="sym-119919"></a>

## UChaosVDInstancedStaticMeshComponent::SetMeshComponentAttributeFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 79 · function

```
void UChaosVDInstancedStaticMeshComponent::SetMeshComponentAttributeFlags(EChaosVDMeshAttributesFlags Flags)
```

Выполняет присваивание MeshComponentAttributeFlags из Flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в MeshComponentAttributeFlags значение Flags
```

<a id="sym-119920"></a>

## UChaosVDInstancedStaticMeshComponent::GetMeshComponentAttributeFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 83 · function

```
EChaosVDMeshAttributesFlags UChaosVDInstancedStaticMeshComponent::GetMeshComponentAttributeFlags() const
```

AST · строки 83–86

```
85 Возвращает MeshComponentAttributeFlags
```

<a id="sym-119921"></a>

## UChaosVDInstancedStaticMeshComponent::GetIsDestroyed

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 88 · function

```
bool UChaosVDInstancedStaticMeshComponent::GetIsDestroyed() const
```

AST · строки 88–91

```
90 Возвращает bIsDestroyed
```

<a id="sym-119922"></a>

## UChaosVDInstancedStaticMeshComponent::SetIsDestroyed

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 93 · function

```
void UChaosVDInstancedStaticMeshComponent::SetIsDestroyed(bool bNewIsDestroyed)
```

Выполняет присваивание bIsDestroyed из bNewIsDestroyed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в bIsDestroyed значение bNewIsDestroyed
```

<a id="sym-119923"></a>

## UChaosVDInstancedStaticMeshComponent::Reset

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 98 · prototype

```
void UChaosVDInstancedStaticMeshComponent::Reset()
```

[Разбор связанной реализации](symbols-0120.md#sym-119880)

<a id="sym-119924"></a>

## UChaosVDInstancedStaticMeshComponent::Initialize

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 100 · prototype

```
void UChaosVDInstancedStaticMeshComponent::Initialize()
```

[Разбор связанной реализации](symbols-0120.md#sym-119881)

<a id="sym-119925"></a>

## UChaosVDInstancedStaticMeshComponent::SetGeometryBuilder

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 102 · prototype

```
void UChaosVDInstancedStaticMeshComponent::SetGeometryBuilder(TWeakPtr<FChaosVDGeometryBuilder> GeometryBuilder)
```

[Разбор связанной реализации](symbols-0120.md#sym-119882)

<a id="sym-119926"></a>

## UChaosVDInstancedStaticMeshComponent::GetMaterialType

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 104 · prototype

```
EChaosVDMaterialType UChaosVDInstancedStaticMeshComponent::GetMaterialType() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119883)

<a id="sym-119927"></a>

## UChaosVDInstancedStaticMeshComponent::AddMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 107 · prototype

```
TSharedPtr<FChaosVDInstancedMeshData> UChaosVDInstancedStaticMeshComponent::AddMeshInstance(const FTransform InstanceTransform,bool bIsWorldSpace,const TSharedRef<FChaosVDExtractedGeometryDataHandle> & InGeometryHandle,int32 ParticleID,int32 SolverID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119887)

<a id="sym-119928"></a>

## UChaosVDInstancedStaticMeshComponent::AddExistingMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 108 · prototype

```
void UChaosVDInstancedStaticMeshComponent::AddExistingMeshInstance(const TSharedRef<FChaosVDInstancedMeshData> & InMeshDataHandle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119888)

<a id="sym-119929"></a>

## UChaosVDInstancedStaticMeshComponent::RemoveMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 109 · prototype

```
void UChaosVDInstancedStaticMeshComponent::RemoveMeshInstance(const TSharedRef<FChaosVDInstancedMeshData> & InHandleToRemove,ERemovalMode Mode=ERemovalMode::Deferred)
```

[Разбор связанной реализации](symbols-0120.md#sym-119889)

<a id="sym-119930"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateInstanceHandle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 111 · prototype

```
void UChaosVDInstancedStaticMeshComponent::UpdateInstanceHandle(int32 OldIndex,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0120.md#sym-119890)

<a id="sym-119931"></a>

## UChaosVDInstancedStaticMeshComponent::HandleInstanceIndexUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 114 · prototype

```
void UChaosVDInstancedStaticMeshComponent::HandleInstanceIndexUpdated(TArrayView<const FInstancedStaticMeshDelegates::FInstanceIndexUpdateData> InIndexUpdates)
```

[Разбор связанной реализации](symbols-0120.md#sym-119891)

Комментарий исходника

```
Handles a mesh instance index update reported by the mesh component used to render this mesh instance
```

<a id="sym-119932"></a>

## UChaosVDInstancedStaticMeshComponent::Modify

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 116 · prototype

```
bool UChaosVDInstancedStaticMeshComponent::Modify(bool bAlwaysMarkDirty)
```

[Разбор связанной реализации](symbols-0120.md#sym-119892)

<a id="sym-119933"></a>

## UChaosVDInstancedStaticMeshComponent::IsNavigationRelevant

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 118 · prototype

```
bool UChaosVDInstancedStaticMeshComponent::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119893)

<a id="sym-119934"></a>

## UChaosVDInstancedStaticMeshComponent::ClearInstanceHandles

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 120 · prototype

```
void UChaosVDInstancedStaticMeshComponent::ClearInstanceHandles()
```

[Разбор связанной реализации](symbols-0120.md#sym-119894)

<a id="sym-119935"></a>

## UChaosVDInstancedStaticMeshComponent::OnAcquired

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 123 · prototype

```
void UChaosVDInstancedStaticMeshComponent::OnAcquired()
```

[Разбор связанной реализации](symbols-0120.md#sym-119895)

Комментарий исходника

```
BEGIN IChaosVDPooledObject Interface
```

<a id="sym-119936"></a>

## UChaosVDInstancedStaticMeshComponent::OnDisposed

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 124 · prototype

```
void UChaosVDInstancedStaticMeshComponent::OnDisposed()
```

[Разбор связанной реализации](symbols-0120.md#sym-119884)

<a id="sym-119937"></a>

## UChaosVDInstancedStaticMeshComponent::ExternalTick

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 127 · prototype

```
bool UChaosVDInstancedStaticMeshComponent::ExternalTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0120.md#sym-119885)

<a id="sym-119938"></a>

## UChaosVDInstancedStaticMeshComponent::UpdateGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDInstancedStaticMeshComponent.h, строка 131 · prototype

```
bool UChaosVDInstancedStaticMeshComponent::UpdateGeometryKey(uint32 NewHandleGeometryKey)
```

[Разбор связанной реализации](symbols-0120.md#sym-119886)

<a id="sym-119939"></a>

## UChaosVDParticleDataComponent::UChaosVDParticleDataComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 49 · function

```
UChaosVDParticleDataComponent::UChaosVDParticleDataComponent()
```

AST · строки 49–69

```
51 Если (HasAnyFlags(RF_ClassDefaultObject))
53   Завершает вызов без значения
56 Если (UChaosVDParticleVisualizationSettings* ParticleVisualizationSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDParticleVisualizationSettings>())
58   Вызывает ParticleVisualizationSettings->OnSettingsChanged().AddUObject(this, &UChaosVDParticleDataComponent::HandleVisibilitySettingsUpdated)
61 Если (UChaosVDParticleVisualizationColorSettings* ColorVisualizationSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDParticleVisualizationColorSettings>())
63   Вызывает ColorVisualizationSettings->OnSettingsChanged().AddUObject(this, &UChaosVDParticleDataComponent::HandleColorsSettingsUpdated)
66 Вызывает StreamingSystem.SetStreamingDataSource(this)
68 Вызывает StreamingSystem.Initialize()
```

<a id="sym-119940"></a>

## UChaosVDParticleDataComponent::SetScene

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 71 · function

```
void UChaosVDParticleDataComponent::SetScene(const TWeakPtr<FChaosVDScene> & InSceneWeakPtr)
```

AST · строки 71–76

```
73 Вызывает Super::SetScene(InSceneWeakPtr)
75 Вызывает StreamingSystem.SetScene(InSceneWeakPtr)
```

<a id="sym-119941"></a>

## UChaosVDParticleDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 78 · function

```
void UChaosVDParticleDataComponent::ClearData()
```

AST · строки 78–125

```
80 Если (HasAnyFlags(RF_ClassDefaultObject))
82   Завершает вызов без значения
85 Если (UChaosVDParticleVisualizationSettings* ParticleVisualizationSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDParticleVisualizationSettings>())
87   Вызывает ParticleVisualizationSettings->OnSettingsChanged().RemoveAll(this)
90 Если (UChaosVDParticleVisualizationColorSettings* ColorVisualizationSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDParticleVisualizationColorSettings>())
92   Вызывает ColorVisualizationSettings->OnSettingsChanged().RemoveAll(this)
95 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
96 Если (ScenePtr && GetSelectedParticle())
98   Вызывает ScenePtr->ClearSelectionAndNotify()
101 Вызывает StreamingSystem.SetStreamingDataSource(nullptr)
102 Вызывает StreamingSystem.DeInitialize()
105 Объявляет — FReadScopeLock ReadLock(ParticleSceneObjectsLock);
106 Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
107 Перебор — for (const TPair<int32, TSharedRef<FChaosVDSceneParticle>>& ParticleWithID : SolverParticlesByID)
109   Вызывает DestroyTypedElementHandleForStruct(&ParticleWithID.Value.Get())
111   Вызывает Chaos::VD::TedsUtils::RemoveObjectToFromDataStorage(&ParticleWithID.Value.Get())
114 Перебор — for (const TPair<EChaosVDParticleType, TSharedPtr<FChaosVDBaseSceneObject>>& ContainerWithID : ParticleSceneContainersByType)
116   Вызывает Chaos::VD::TedsUtils::RemoveObjectToFromDataStorage(ContainerWithID.Value.Get())
121 Объявляет — FWriteScopeLock WriteScopeLock(ParticleSceneObjectsLock);
122 Вызывает SolverParticlesByID.Reset()
123 Вызывает SolverParticlesArray.Reset()
```

<a id="sym-119942"></a>

## UChaosVDParticleDataComponent::GetSelectedParticle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 127 · function

```
FChaosVDSceneParticle * UChaosVDParticleDataComponent::GetSelectedParticle() const
```

AST · строки 127–143

```
129 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
130 Если (!ScenePtr)
132   Возвращает nullptr
135 Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
137 Объявляет — constexpr int32 MaxElements = 1;
139 Объявляет — TArray<FTypedElementHandle, TInlineAllocator<MaxElements>> SelectedParticlesHandles;
140 Вызывает ScenePtr->GetElementSelectionSet()->GetSelectedElementHandles(SelectedParticlesHandles, UChaosVDSelectionInterface::StaticClass())
142 Возвращает SelectedParticlesHandles.Num() > 0 ? GetStructDataFromTypedElementHandle<FChaosVDSceneParticle>(SelectedParticlesHandles[0]) : nullptr
```

<a id="sym-119943"></a>

## UChaosVDParticleDataComponent::HandleWorldStreamingLocationUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 145 · function

```
void UChaosVDParticleDataComponent::HandleWorldStreamingLocationUpdated(const FVector & InLocation)
```

Передаёт управление StreamingSystem.UpdateStreamingSourceLocation с аргументами InLocation. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает StreamingSystem.UpdateStreamingSourceLocation(InLocation)
```

<a id="sym-119944"></a>

## UChaosVDParticleDataComponent::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 150 · function

```
void UChaosVDParticleDataComponent::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

AST · строки 150–164

```
152 Вызывает Super::AppendSceneCompositionTestData(OutStateTestData)
154 Объявляет — int32& CurrentCount = OutStateTestData.ObjectsCountByType.FindOrAdd(Chaos::VD::Test::SceneObjectTypes::ActiveParticles);
156 Перебор — for (const TPair<int32, TSharedRef<FChaosVDSceneParticle>>& ParticleWithID : SolverParticlesByID)
159   Если (ParticleWithID.Value->IsActive())
161     Операция — CurrentCount++
```

<a id="sym-119945"></a>

## UChaosVDParticleDataComponent::GetMaxElementCountForBatchTEDSUpdate_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 166 · function

```
int32 UChaosVDParticleDataComponent::GetMaxElementCountForBatchTEDSUpdate_AssumesLocked() const
```

AST · строки 166–170

```
169 Возвращает SolverParticlesByID.Num() + ParticleSceneContainersByType.Num() + 1
```

<a id="sym-119946"></a>

## UChaosVDParticleDataComponent::ProcessRemovedParticles_AssumessLocked

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 172 · function

```
void UChaosVDParticleDataComponent::ProcessRemovedParticles_AssumessLocked(const TSharedRef<FChaosVDScene> & SceneRef,const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData,const TSet<int32> & ParticlesUpdatedIDsForKeyFrameDiff,FTedsHandlesForBatchArray & OutRemovedTedsHandles)
```

AST · строки 172–243

```
177 Объявляет — FChaosVDSceneParticle* SelectedParticleInstance = GetSelectedParticle();
178 Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> SelectedParticleInstanceData = SelectedParticleInstance ? SelectedParticleInstance->GetParticleData() : nullptr;
179 Если (SelectedParticleInstanceData && InSolverFrameData.ParticlesDestroyedIDs.Contains(SelectedParticleInstanceData->ParticleIndex))
181   Вызывает SceneRef->ClearSelectionAndNotify()
183   Вызывает Chaos::VD::TypedElementDataUtil::DestroyTypedElementHandleForStruct(SelectedParticleInstance)
187 Объявляет — TQueue<TSharedPtr<FChaosVDSceneParticle>, EQueueMode::Mpsc> DestroyedParticlesToProcessInGT;
190 Если (Chaos::VisualDebugger::Cvars::bUnloadParticleDataUsingKeyFrameDiff && InSolverFrameData.bIsKeyFrame && EnumHasAnyFlags(InSolverFrameStageData.StageFlags, EChaosVDSolverStageFlags::ExplicitStage))
192   Объявляет — TArray<int32, TInlineAllocator<256, TMemStackAllocator<>>> AvailableParticlesIDs;
193   Вызывает SolverParticlesByID.GenerateKeyArray(AvailableParticlesIDs)
195   Вызывает ParallelFor(SolverParticlesByID.Num(),[&InSolverFrameData, &AvailableParticlesIDs, &ParticlesUpdatedIDsForKeyFrameDiff, &DestroyedParticlesToProcessInGT, this](int32 Index) { int32 ParticleID = AvailableParticlesIDs[Index]; if (bool bShouldDestroyParticle = InSolverFrameData.ParticlesDestroyedIDs.Contains(Index) || !ParticlesUpdatedIDsForKeyFrameDiff.Contains(ParticleID)) { if (TSharedRef<FChaosVDSceneParticle>* FoundParticle = SolverParticlesByID.Find(ParticleID)) { (*FoundParticle)->SetIsActive(false); DestroyedParticlesToProcessInGT.Enqueue(*FoundParticle); } } })
210 Иначе
212   Объявляет — TArray<int32, TInlineAllocator<256, TMemStackAllocator<>>> DestroyedParticlesArray;
213   Цикл — for (TSet<int32>::TConstIterator SetIt(InSolverFrameData.ParticlesDestroyedIDs);SetIt;++SetIt)
215     Вызывает DestroyedParticlesArray.Add(*SetIt)
218   Вызывает ParallelFor(DestroyedParticlesArray.Num(),[&DestroyedParticlesArray, &DestroyedParticlesToProcessInGT, this](int32 ParticleIndex) { int32 DestroyedParticlesID = DestroyedParticlesArray[ParticleIndex]; if (TSharedRef<FChaosVDSceneParticle>* FoundParticle = SolverParticlesByID.Find(DestroyedParticlesID)) { (*FoundParticle)->SetIsActive(false); DestroyedParticlesToProcessInGT.Enqueue(*FoundParticle); } })
230 Цикл с условием — while (!DestroyedParticlesToProcessInGT.IsEmpty())
232   Объявляет — TSharedPtr<FChaosVDSceneParticle> ParticleToProcessInGT;
233   Вызывает DestroyedParticlesToProcessInGT.Dequeue(ParticleToProcessInGT)
235   Если (EnumHasAnyFlags(ParticleToProcessInGT->DirtyFlags, EChaosVDSceneParticleDirtyFlags::Active))
237     Вызывает OutRemovedTedsHandles.Emplace(ParticleToProcessInGT->GetTedsRowHandle())
238     Вызывает EnumRemoveFlags(ParticleToProcessInGT->DirtyFlags, EChaosVDSceneParticleDirtyFlags::Active)
241   Вызывает ParticleToProcessInGT->UpdateGeometryComponentsVisibility()
```

<a id="sym-119947"></a>

## UChaosVDParticleDataComponent::ProcessRemovedParticles_AssumessLocked::__anon4037abdd0102

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 196 · function

```
UChaosVDParticleDataComponent::ProcessRemovedParticles_AssumessLocked::__anon4037abdd0102(int32 Index)
```

Лямбда AST · строки 196–208

```
195 Захват лямбды — [&InSolverFrameData, &AvailableParticlesIDs, &ParticlesUpdatedIDsForKeyFrameDiff, &DestroyedParticlesToProcessInGT, this]
197 Объявляет — int32 ParticleID = AvailableParticlesIDs[Index];
199 Если (bool bShouldDestroyParticle = InSolverFrameData.ParticlesDestroyedIDs.Contains(Index) || !ParticlesUpdatedIDsForKeyFrameDiff.Contains(ParticleID))
201   Если (TSharedRef<FChaosVDSceneParticle>* FoundParticle = SolverParticlesByID.Find(ParticleID))
203     Вызывает (*FoundParticle)->SetIsActive(false)
205     Вызывает DestroyedParticlesToProcessInGT.Enqueue(*FoundParticle)
```

<a id="sym-119948"></a>

## UChaosVDParticleDataComponent::ProcessRemovedParticles_AssumessLocked::__anon4037abdd0202

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 219 · function

```
UChaosVDParticleDataComponent::ProcessRemovedParticles_AssumessLocked::__anon4037abdd0202(int32 ParticleIndex)
```

Лямбда AST · строки 219–227

```
218 Захват лямбды — [&DestroyedParticlesArray, &DestroyedParticlesToProcessInGT, this]
220 Объявляет — int32 DestroyedParticlesID = DestroyedParticlesArray[ParticleIndex];
221 Если (TSharedRef<FChaosVDSceneParticle>* FoundParticle = SolverParticlesByID.Find(DestroyedParticlesID))
223   Вызывает (*FoundParticle)->SetIsActive(false)
225   Вызывает DestroyedParticlesToProcessInGT.Enqueue(*FoundParticle)
```

<a id="sym-119949"></a>

## UChaosVDParticleDataComponent::BatchTEDSSyncFromWorldTag

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 245 · function

```
void UChaosVDParticleDataComponent::BatchTEDSSyncFromWorldTag(FTedsHandlesForBatchArray & ParticlesPendingTEDSTagSync,const UE::Editor::DataStorage::ICompatibilityProvider * CompatibilityStorage,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

AST · строки 245–262

```
249 Если (CompatibilityStorage && DataStorage)
253   Вызывает ParticlesPendingTEDSTagSync.Emplace(CompatibilityStorage->FindRowWithCompatibleObject(GetOwner()))
255   Перебор — for (const TPair<EChaosVDParticleType, TSharedPtr<FChaosVDBaseSceneObject>>& ParticleContainer : ParticleSceneContainersByType)
257     Вызывает ParticlesPendingTEDSTagSync.Emplace(ParticleContainer.Value->GetTedsRowHandle())
260   Вызывает DataStorage->BatchAddRemoveColumns(ParticlesPendingTEDSTagSync, { FTypedElementSyncFromWorldTag::StaticStruct() }, {})
```

<a id="sym-119950"></a>

## UChaosVDParticleDataComponent::BatchTEDSCombinedSyncFromWorldAndActiveTag

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 264 · function

```
void UChaosVDParticleDataComponent::BatchTEDSCombinedSyncFromWorldAndActiveTag(FTedsHandlesForBatchArray & ParticlesPendingCombinedTEDSTagSync,const UE::Editor::DataStorage::ICompatibilityProvider * CompatibilityStorage,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

AST · строки 264–285

```
266 Объявляет — FMemMark StackMarker(FMemStack::Get());
267 Объявляет — FTedsHandlesForBatchArray OwnersPendingTEDSWorldSyncTag;
268 Если (CompatibilityStorage && DataStorage)
273   Вызывает OwnersPendingTEDSWorldSyncTag.Emplace(CompatibilityStorage->FindRowWithCompatibleObject(GetOwner()))
275   Перебор — for (const TPair<EChaosVDParticleType, TSharedPtr<FChaosVDBaseSceneObject>>& ParticleContainer : ParticleSceneContainersByType)
277     Вызывает OwnersPendingTEDSWorldSyncTag.Emplace(ParticleContainer.Value->GetTedsRowHandle())
280   Вызывает BatchTEDSAddRemoveTags(DataStorage, OwnersPendingTEDSWorldSyncTag, { FTypedElementSyncFromWorldTag::StaticStruct() }, {})
282   Объявляет — TArray<const UScriptStruct*, TInlineAllocator<2>> ColumnsToAdd = { FTypedElementSyncFromWorldTag::StaticStruct(), FChaosVDActiveObjectTag::StaticStruct() };
283   Вызывает BatchTEDSAddRemoveTags(DataStorage, ParticlesPendingCombinedTEDSTagSync, ColumnsToAdd, {})
```

<a id="sym-119951"></a>

## UChaosVDParticleDataComponent::BatchTEDSAddRemoveTags

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 287 · function

```
void UChaosVDParticleDataComponent::BatchTEDSAddRemoveTags(UE::Editor::DataStorage::ICoreProvider * EditorDataStorage,FTedsHandlesForBatchArray & ParticlesPendingTEDSTagSync,TConstArrayView<const UScriptStruct * > ColumnsToAdd,TConstArrayView<const UScriptStruct * > ColumnsToRemove)
```

AST · строки 287–296

```
290 Если (!EditorDataStorage)
292   Завершает вызов без значения
295 Вызывает EditorDataStorage->BatchAddRemoveColumns(ParticlesPendingTEDSTagSync, ColumnsToAdd, ColumnsToRemove)
```

<a id="sym-119952"></a>

## UChaosVDParticleDataComponent::UpdateFromNewSolverStageData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 298 · function

```
void UChaosVDParticleDataComponent::UpdateFromNewSolverStageData(const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData)
```

AST · строки 298–454

```
302 Объявляет — constexpr float AmountOfWork = 4.0f;
304 Объявляет — const FText InitialProgressBarTitle = FText::Format(FTextFormat(LOCTEXT("UpdatingParticleDataMessage", "Updating Particle Data for {0} Solver with ID {1} ...")), FText::FromString(GetSolverName()), FText::AsNumber(SolverID));
305 Объявляет — FScopedSlowTask UpdatingParticleData(AmountOfWork, InitialProgressBarTitle);
306 Вызывает UpdatingParticleData.MakeDialogDelayed(ChaosVDSceneUIOptions::DelayToShowProgressDialogThreshold, ChaosVDSceneUIOptions::bShowCancelButton, ChaosVDSceneUIOptions::bAllowInPIE)
307 Вызывает UpdatingParticleData.EnterProgressFrame(1.0f, InitialProgressBarTitle)
309 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
310 Если (!ScenePtr)
312   Завершает вызов без значения
315 Объявляет — TQueue<TSharedPtr<FChaosVDSceneParticle>, EQueueMode::Mpsc> SceneParticleToProcessInGT;
318 Объявляет — using namespace UE::Editor::DataStorage;
319 Объявляет — ICompatibilityProvider* Compatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
320 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
323 Вызывает ParallelFor(InSolverFrameStageData.RecordedParticlesData.Num(),[this, &DataStorage, &Compatibility, &SceneParticleToProcessInGT, &InSolverFrameStageData, &InSolverFrameData](int32 ParticleIndex) { const TSharedPtr<FChaosVDParticleDataWrapper>& Particle = InSolverFrameStageData.RecordedParticlesData[ParticleIndex]; if (!Particle) { return; } const int32 ParticleVDInstanceID = Particle ? Particle->ParticleIndex : INDEX_NONE; if (InSolverFrameStageData.ParticlesDestroyedIDs.Contains(ParticleVDInstanceID)) { // Do not process the particle if it was destroyed in the same step return; } TSharedPtr<FChaosVDSceneParticle> ParticleInstanceToUpdate = nullptr; { FReadScopeLock ReadLock(ParticleSceneObjectsLock); ParticleInstanceToUpdate = GetParticleInstanceByID_AssumesLocked(ParticleVDInstanceID); } if (ParticleInstanceToUpdate) { // We have new data for this particle, so re-activate the existing actor if (!ParticleInstanceToUpdate->IsActive()) { ParticleInstanceToUpdate->SetIsActive(true); } ParticleInstanceToUpdate->PreUpdateFromRecordedParticleData(Particle, InSolverFrameData.SimulationTransform); } else { { FWriteScopeLock WriteLock(ParticleSceneObjectsLock); TSharedRef<FChaosVDSceneParticle> NewParticleRef = CreateSceneParticle_AssumesLocked(Particle.ToSharedRef(), InSolverFrameData); NewParticleRef->SetTedsRowHandle(Chaos::VD::TedsUtils::AddObjectToDataStorage(&NewParticleRef.Get(), DataStorage, Compatibility)); ParticleInstanceToUpdate = NewParticleRef; } ParticleInstanceToUpdate->PreUpdateFromRecordedParticleData(Particle, InSolverFrameData.SimulationTransform); StreamingSystem.EnqueuePendingTrackingOperation(ParticleInstanceToUpdate.ToSharedRef(), FChaosVDSceneStreaming::FPendingTrackingOperation::EType::AddOrUpdate); } SceneParticleToProcessInGT.Enqueue(ParticleInstanceToUpdate); })
376 Объявляет — using namespace UE::Editor::DataStorage;
378 Объявляет — FMemMark StackMarker(FMemStack::Get());
382 Объявляет — TArray<RowHandle, TInlineAllocator<256, TMemStackAllocator<>>> ParticlesPendingTEDSSyncFromWorldTagSync;
383 Вызывает ParticlesPendingTEDSSyncFromWorldTagSync.Reserve(InSolverFrameStageData.RecordedParticlesData.Num())
385 Объявляет — TSet<int32> ParticlesUpdatedIDsForKeyFrameDiff;
386 Если (Chaos::VisualDebugger::Cvars::bUnloadParticleDataUsingKeyFrameDiff)
388   Вызывает ParticlesUpdatedIDsForKeyFrameDiff.Reserve(InSolverFrameStageData.RecordedParticlesData.Num())
391 Объявляет — FTedsHandlesForBatchArray ParticlesPendingTEDSActiveStateTagAddition;
392 Объявляет — FTedsHandlesForBatchArray ParticlesPendingTEDSActiveStateAndSyncTagAddition;
395 Объявляет — const FText UpdatingSceneMessage = FText::Format(FTextFormat(LOCTEXT("UpdatingSceneMessage", "Updating Scene for {0} Solver with ID {1} ...")), FText::FromString(GetSolverName()), FText::AsNumber(SolverID));
396 Вызывает UpdatingParticleData.EnterProgressFrame(1.0f, UpdatingSceneMessage)
401 Цикл с условием — while (!SceneParticleToProcessInGT.IsEmpty())
403   Объявляет — TSharedPtr<FChaosVDSceneParticle> ParticleToProcessInGT;
404   Вызывает SceneParticleToProcessInGT.Dequeue(ParticleToProcessInGT)
406   Если (EnumHasAnyFlags(ParticleToProcessInGT->DirtyFlags, EChaosVDSceneParticleDirtyFlags::Transform))
408     Вызывает StreamingSystem.EnqueuePendingTrackingOperation(ParticleToProcessInGT.ToSharedRef(), FChaosVDSceneStreaming::FPendingTrackingOperation::EType::AddOrUpdate)
411   Вызывает ParticleToProcessInGT->ProcessPendingParticleDataUpdates()
413   Если (Chaos::VisualDebugger::Cvars::bUnloadParticleDataUsingKeyFrameDiff)
415     Если (TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData = ParticleToProcessInGT->GetParticleData())
417       Вызывает ParticlesUpdatedIDsForKeyFrameDiff.Emplace(ParticleData->ParticleIndex)
421   Если (EnumHasAllFlags(ParticleToProcessInGT->DirtyFlags, EChaosVDSceneParticleDirtyFlags::Active | EChaosVDSceneParticleDirtyFlags::TEDS))
423     Вызывает ParticlesPendingTEDSActiveStateAndSyncTagAddition.Emplace(ParticleToProcessInGT->GetTedsRowHandle())
424     Вызывает EnumRemoveFlags(ParticleToProcessInGT->DirtyFlags, EChaosVDSceneParticleDirtyFlags::Active | EChaosVDSceneParticleDirtyFlags::TEDS)
426   Иначе
428     Если (EnumHasAnyFlags(ParticleToProcessInGT->DirtyFlags, EChaosVDSceneParticleDirtyFlags::Active))
431       Вызывает ParticlesPendingTEDSActiveStateTagAddition.Emplace(ParticleToProcessInGT->GetTedsRowHandle())
432       Вызывает EnumRemoveFlags(ParticleToProcessInGT->DirtyFlags, EChaosVDSceneParticleDirtyFlags::Active)
435     Если (EnumHasAnyFlags(ParticleToProcessInGT->DirtyFlags, EChaosVDSceneParticleDirtyFlags::TEDS))
437       Вызывает ParticlesPendingTEDSSyncFromWorldTagSync.Emplace(ParticleToProcessInGT->GetTedsRowHandle())
438       Вызывает EnumRemoveFlags(ParticleToProcessInGT->DirtyFlags, EChaosVDSceneParticleDirtyFlags::TEDS)
444 Объявляет — FTedsHandlesForBatchArray ParticlesPendingTEDSActiveStateTagRemoval;
445 Вызывает ProcessRemovedParticles_AssumessLocked(ScenePtr.ToSharedRef(), InSolverFrameData, InSolverFrameStageData, ParticlesUpdatedIDsForKeyFrameDiff, ParticlesPendingTEDSActiveStateTagRemoval)
447 Объявляет — const ICompatibilityProvider* EditorDataStorageCompatibility = GetDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
448 Объявляет — ICoreProvider* EditorDataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
450 Вызывает BatchTEDSCombinedSyncFromWorldAndActiveTag(ParticlesPendingTEDSActiveStateAndSyncTagAddition, EditorDataStorageCompatibility, EditorDataStorage)
451 Вызывает BatchTEDSSyncFromWorldTag(ParticlesPendingTEDSSyncFromWorldTagSync, EditorDataStorageCompatibility, EditorDataStorage)
452 Вызывает BatchTEDSAddRemoveTags(EditorDataStorage, ParticlesPendingTEDSActiveStateAndSyncTagAddition, { FChaosVDActiveObjectTag::StaticStruct() } , {})
453 Вызывает BatchTEDSAddRemoveTags(EditorDataStorage, ParticlesPendingTEDSActiveStateTagRemoval, {}, { FChaosVDActiveObjectTag::StaticStruct() })
```

<a id="sym-119953"></a>

## UChaosVDParticleDataComponent::UpdateFromNewSolverStageData::__anon4037abdd0302

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 324 · function

```
UChaosVDParticleDataComponent::UpdateFromNewSolverStageData::__anon4037abdd0302(int32 ParticleIndex)
```

Лямбда AST · строки 324–373

```
323 Захват лямбды — [this, &DataStorage, &Compatibility, &SceneParticleToProcessInGT, &InSolverFrameStageData, &InSolverFrameData]
325 Объявляет — const TSharedPtr<FChaosVDParticleDataWrapper>& Particle = InSolverFrameStageData.RecordedParticlesData[ParticleIndex];
326 Если (!Particle)
328   Завершает вызов без значения
331 Объявляет — const int32 ParticleVDInstanceID = Particle ? Particle->ParticleIndex : INDEX_NONE;
333 Если (InSolverFrameStageData.ParticlesDestroyedIDs.Contains(ParticleVDInstanceID))
336   Завершает вызов без значения
339 Объявляет — TSharedPtr<FChaosVDSceneParticle> ParticleInstanceToUpdate = nullptr;
341 Объявляет — FReadScopeLock ReadLock(ParticleSceneObjectsLock);
342 Записывает в ParticleInstanceToUpdate значение GetParticleInstanceByID_AssumesLocked(ParticleVDInstanceID)
345 Если (ParticleInstanceToUpdate)
348   Если (!ParticleInstanceToUpdate->IsActive())
350     Вызывает ParticleInstanceToUpdate->SetIsActive(true)
353   Вызывает ParticleInstanceToUpdate->PreUpdateFromRecordedParticleData(Particle, InSolverFrameData.SimulationTransform)
355 Иначе
358   Объявляет — FWriteScopeLock WriteLock(ParticleSceneObjectsLock);
360   Объявляет — TSharedRef<FChaosVDSceneParticle> NewParticleRef = CreateSceneParticle_AssumesLocked(Particle.ToSharedRef(), InSolverFrameData);
362   Вызывает NewParticleRef->SetTedsRowHandle(Chaos::VD::TedsUtils::AddObjectToDataStorage(&NewParticleRef.Get(), DataStorage, Compatibility))
364   Записывает в ParticleInstanceToUpdate значение NewParticleRef
367   Вызывает ParticleInstanceToUpdate->PreUpdateFromRecordedParticleData(Particle, InSolverFrameData.SimulationTransform)
369   Вызывает StreamingSystem.EnqueuePendingTrackingOperation(ParticleInstanceToUpdate.ToSharedRef(), FChaosVDSceneStreaming::FPendingTrackingOperation::EType::AddOrUpdate)
372 Вызывает SceneParticleToProcessInGT.Enqueue(ParticleInstanceToUpdate)
```

<a id="sym-119954"></a>

## UChaosVDParticleDataComponent::CreateSceneParticle_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 456 · function

```
TSharedRef<FChaosVDSceneParticle> UChaosVDParticleDataComponent::CreateSceneParticle_AssumesLocked(const TSharedRef<FChaosVDParticleDataWrapper> & InParticleData,const FChaosVDSolverFrameData & InFrameData)
```

AST · строки 456–479

```
458 Объявляет — using namespace Chaos;
459 Объявляет — using namespace UE::Editor::DataStorage;
461 Объявляет — TSharedRef<FChaosVDSceneParticle> NewRepresentation = MakeShared<FChaosVDSceneParticle>();
463 Объявляет — TSharedPtr<FChaosVDBaseSceneObject> Container = GetParticleContainerByType_AssumesLocked(InParticleData->Type);
464 Вызывает NewRepresentation->SetParent(Container)
466 Вызывает NewRepresentation->SetScene(SceneWeakPtr)
467 Вызывает NewRepresentation->SetIsActive(true)
468 Вызывает NewRepresentation->SetIsServerParticle(IsServerData())
470 Если (!StreamingSystem.IsEnabled())
472   Вызывает NewRepresentation->SetStreamingState(FChaosVDBaseSceneObject::EStreamingState::Visible)
475 Вызывает SolverParticlesByID.Emplace(InParticleData->ParticleIndex, NewRepresentation)
476 Вызывает SolverParticlesArray.Emplace(StaticCastSharedRef<FChaosVDBaseSceneObject>(NewRepresentation))
478 Возвращает NewRepresentation
```

<a id="sym-119955"></a>

## UChaosVDParticleDataComponent::UpdateFromSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 481 · function

```
void UChaosVDParticleDataComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

Передаёт управление Super::UpdateFromSolverFrameData с аргументами InSolverFrameData. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает Super::UpdateFromSolverFrameData(InSolverFrameData)
```

<a id="sym-119956"></a>

## UChaosVDParticleDataComponent::IsServerData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 486 · function

```
bool UChaosVDParticleDataComponent::IsServerData()
```

AST · строки 486–501

```
488 Если (bCachedIsServerData.IsSet())
490   Возвращает bCachedIsServerData.GetValue()
493 Если (AChaosVDSolverInfoActor* AsSolverInfoActor = Cast<AChaosVDSolverInfoActor>(GetOwner()))
495   Записывает в bCachedIsServerData значение AsSolverInfoActor->GetIsServer()
496   Возвращает bCachedIsServerData.GetValue()
500 Возвращает ensure(false)
```

<a id="sym-119957"></a>

## UChaosVDParticleDataComponent::GetSolverName

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 503 · function

```
const FString & UChaosVDParticleDataComponent::GetSolverName()
```

Границы Ctags · строки 503–522

```
505 Если (bCachedSolverName.IsSet())
507   Возвращает bCachedSolverName.GetValue()
510 Если (AChaosVDSolverInfoActor* AsSolverInfoActor = Cast<AChaosVDSolverInfoActor>(GetOwner()))
512   Записывает в bCachedSolverName значение AsSolverInfoActor->GetSolverName().ToString()
514 Иначе
517   Вызывает ensure(false)
518   Записывает в bCachedSolverName значение TEXT("Unknown")
521 Возвращает bCachedSolverName.GetValue()
```

<a id="sym-119958"></a>

## UChaosVDParticleDataComponent::BatchApplySolverVisibilityToParticle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 524 · function

```
void UChaosVDParticleDataComponent::BatchApplySolverVisibilityToParticle(bool bNewIsVisible)
```

AST · строки 524–561

```
526 Объявляет — using namespace UE::Editor::DataStorage;
528 Объявляет — FReadScopeLock ReadLock(ParticleSceneObjectsLock);
530 Объявляет — FMemMark StackMarker(FMemStack::Get());
531 Объявляет — TArray<RowHandle, TInlineAllocator<256, TMemStackAllocator<>>> ParticlesPendingTEDSTagSync;
532 Вызывает ParticlesPendingTEDSTagSync.Reserve(GetMaxElementCountForBatchTEDSUpdate_AssumesLocked())
534 Перебор — for (const TPair<int32, TSharedRef<FChaosVDSceneParticle>>& ParticleWithIDPair : SolverParticlesByID)
536   Если (bNewIsVisible)
538     Вызывает ParticleWithIDPair.Value->RemoveHiddenFlag(EChaosVDHideParticleFlags::HiddenBySolverVisibility)
540   Иначе
544     Вызывает ParticleWithIDPair.Value->RemoveHiddenFlag(EChaosVDHideParticleFlags::HiddenBySceneOutliner)
545     Вызывает ParticleWithIDPair.Value->AddHiddenFlag(EChaosVDHideParticleFlags::HiddenBySolverVisibility)
548   Вызывает ParticlesPendingTEDSTagSync.Emplace(ParticleWithIDPair.Value->GetTedsRowHandle())
550   Вызывает ParticleWithIDPair.Value->UpdateGeometryComponentsVisibility()
553 Объявляет — const ICompatibilityProvider* EditorDataStorageCompatibility = GetDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
554 Объявляет — ICoreProvider* EditorDataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
555 Вызывает BatchTEDSSyncFromWorldTag(ParticlesPendingTEDSTagSync, EditorDataStorageCompatibility, EditorDataStorage)
557 Если (TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
559   Вызывает ScenePtr->RequestUpdate()
```

<a id="sym-119959"></a>

## UChaosVDParticleDataComponent::SetVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 563 · function

```
void UChaosVDParticleDataComponent::SetVisibility(bool bNewIsVisible)
```

AST · строки 563–568

```
565 Вызывает Super::SetVisibility(bNewIsVisible)
567 Вызывает BatchApplySolverVisibilityToParticle(bNewIsVisible)
```

<a id="sym-119960"></a>

## UChaosVDParticleDataComponent::GetParticleInstanceByID

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 570 · function

```
TSharedPtr<FChaosVDSceneParticle> UChaosVDParticleDataComponent::GetParticleInstanceByID(int32 ParticleID) const
```

AST · строки 570–574

```
572 Объявляет — FReadScopeLock ReadLock(ParticleSceneObjectsLock);
573 Возвращает GetParticleInstanceByID_AssumesLocked(ParticleID)
```

<a id="sym-119961"></a>

## UChaosVDParticleDataComponent::GetParticleInstanceByID_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 576 · function

```
TSharedPtr<FChaosVDSceneParticle> UChaosVDParticleDataComponent::GetParticleInstanceByID_AssumesLocked(int32 ParticleID) const
```

AST · строки 576–580

```
578 Объявляет — const TSharedRef<FChaosVDSceneParticle>* FoundParticleActor = SolverParticlesByID.Find(ParticleID);
579 Возвращает FoundParticleActor ? FoundParticleActor->ToSharedPtr() : nullptr
```

<a id="sym-119962"></a>

## UChaosVDParticleDataComponent::HandleVisibilitySettingsUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 582 · function

```
void UChaosVDParticleDataComponent::HandleVisibilitySettingsUpdated(UObject * SettingsObject)
```

AST · строки 582–585

```
584 Вызывает BatchApplySolverVisibilityToParticle(IsVisible())
```

<a id="sym-119963"></a>

## UChaosVDParticleDataComponent::HandleColorsSettingsUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 587 · function

```
void UChaosVDParticleDataComponent::HandleColorsSettingsUpdated(UObject * SettingsObject)
```

AST · строки 587–594

```
589 Объявляет — FReadScopeLock ReadLock(ParticleSceneObjectsLock);
590 Перебор — for (const TPair<int32, TSharedRef<FChaosVDSceneParticle>>& ParticleWithIDPair : SolverParticlesByID)
592   Вызывает ParticleWithIDPair.Value->UpdateGeometryColors()
```

<a id="sym-119964"></a>

## UChaosVDParticleDataComponent::GetParticleContainerByType

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 596 · function

```
TSharedPtr<FChaosVDBaseSceneObject> UChaosVDParticleDataComponent::GetParticleContainerByType(EChaosVDParticleType ParticleType)
```

AST · строки 596–600

```
598 Объявляет — FReadScopeLock ReadLock(ParticleSceneObjectsLock);
599 Возвращает GetParticleContainerByType_AssumesLocked(ParticleType)
```

<a id="sym-119965"></a>

## UChaosVDParticleDataComponent::GetParticleContainerByType_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleDataComponent.cpp, строка 602 · function

```
TSharedPtr<FChaosVDBaseSceneObject> UChaosVDParticleDataComponent::GetParticleContainerByType_AssumesLocked(EChaosVDParticleType ParticleType)
```

AST · строки 602–628

```
604 Объявляет — using namespace Chaos;
605 Объявляет — using namespace UE::Editor::DataStorage;
607 Если (TSharedPtr<FChaosVDBaseSceneObject>* FoundContainerPtrPtr = ParticleSceneContainersByType.Find(ParticleType))
609   Возвращает *FoundContainerPtrPtr
612 Если (AActor* Owner = GetOwner())
614   Объявляет — TSharedPtr<FChaosVDBaseSceneObject> NewContainer = MakeShared<FChaosVDBaseSceneObject>();
616   Вызывает NewContainer->SetDisplayName(UEnum::GetDisplayValueAsText(ParticleType).ToString())
617   Вызывает NewContainer->SetParentParentActor(Owner)
618   Вызывает NewContainer->SetIconName(Owner->GetCustomIconName())
620   Вызывает NewContainer->SetTedsRowHandle(Chaos::VD::TedsUtils::AddObjectToDataStorage(NewContainer.Get()))
622   Вызывает ParticleSceneContainersByType.Add(ParticleType, NewContainer)
624   Возвращает NewContainer
627 Возвращает nullptr
```

<a id="sym-119966"></a>

## UChaosVDParticleExtraDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleExtraDataComponent.cpp, строка 20 · function

```
void UChaosVDParticleExtraDataComponent::ClearData()
```

AST · строки 20–26

```
22 Вызывает CurrentFrameContainer.Reset()
23 Вызывает CachedScopeEntries.Reset()
24 Записывает в CachedSolverID значение INDEX_NONE
25 Записывает в CachedParticleID значение INDEX_NONE
```

<a id="sym-119967"></a>

## UChaosVDParticleExtraDataComponent::UpdateFromSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleExtraDataComponent.cpp, строка 28 · function

```
void UChaosVDParticleExtraDataComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

AST · строки 28–31

```
30 Записывает в CurrentFrameContainer значение InSolverFrameData.GetCustomData().GetData<FChaosVDParticleExtraDataContainer>()
```

<a id="sym-119968"></a>

## UChaosVDParticleExtraDataComponent::SetScene

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleExtraDataComponent.cpp, строка 33 · function

```
void UChaosVDParticleExtraDataComponent::SetScene(const TWeakPtr<FChaosVDScene> & InSceneWeakPtr)
```

AST · строки 33–51

```
36 Если (TSharedPtr<FChaosVDScene> OldScene = SceneWeakPtr.Pin())
38   Вызывает UnbindFromScene(OldScene)
41 Вызывает Super::SetScene(InSceneWeakPtr)
43 Если (TSharedPtr<FChaosVDScene> NewScene = SceneWeakPtr.Pin())
45   Записывает в ExtraDataDelegateHandle значение NewScene->OnParticleDetailsExtraDataRequested().AddUObject( this, &UChaosVDParticleExtraDataComponent::HandleParticleDetailsExtraData)
48   Записывает в RefreshDelegateHandle значение NewScene->OnParticleDetailsExtraDataRefreshRequested().AddUObject( this, &UChaosVDParticleExtraDataComponent::HandleParticleDetailsRefresh)
```

<a id="sym-119969"></a>

## UChaosVDParticleExtraDataComponent::UnbindFromScene

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleExtraDataComponent.cpp, строка 53 · function

```
void UChaosVDParticleExtraDataComponent::UnbindFromScene(const TSharedPtr<FChaosVDScene> & Scene)
```

AST · строки 53–69

```
55 Если (Scene)
57   Если (ExtraDataDelegateHandle.IsValid())
59     Вызывает Scene->OnParticleDetailsExtraDataRequested().Remove(ExtraDataDelegateHandle)
60     Вызывает ExtraDataDelegateHandle.Reset()
63   Если (RefreshDelegateHandle.IsValid())
65     Вызывает Scene->OnParticleDetailsExtraDataRefreshRequested().Remove(RefreshDelegateHandle)
66     Вызывает RefreshDelegateHandle.Reset()
```

<a id="sym-119970"></a>

## UChaosVDParticleExtraDataComponent::HandleParticleDetailsExtraData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleExtraDataComponent.cpp, строка 71 · function

```
void UChaosVDParticleExtraDataComponent::HandleParticleDetailsExtraData(int32 InSolverID,int32 InParticleID,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 71–179

```
73 Если (!CurrentFrameContainer)
75   Завершает вызов без значения
79 Если (InSolverID != SolverID)
81   Завершает вызов без значения
84 Объявляет — const TMap<int32, TSharedPtr<FChaosVDParticleExtraData>>* DataByParticle = CurrentFrameContainer->DataBySolverAndParticleID.Find(SolverID);
86 Если (!DataByParticle)
88   Завершает вызов без значения
91 Объявляет — const TSharedPtr<FChaosVDParticleExtraData>* ExtraDataPtr = DataByParticle->Find(InParticleID);
92 Если (!ExtraDataPtr || !(*ExtraDataPtr))
94   Завершает вызов без значения
97 Объявляет — const FChaosVDParticleExtraData& ExtraData = **ExtraDataPtr;
99 Объявляет — TSharedPtr<FChaosVDSerializableNameTable> NameTable = CurrentFrameContainer->NameTable;
100 Если (!NameTable)
102   Завершает вызов без значения
108 Объявляет — const bool bNeedsCacheRebuild = (InSolverID != CachedSolverID || InParticleID != CachedParticleID || CachedScopeEntries.IsEmpty());
110 Если (bNeedsCacheRebuild)
112   Вызывает CachedScopeEntries.Reset()
113   Записывает в CachedSolverID значение InSolverID
114   Записывает в CachedParticleID значение InParticleID
116   Перебор — for (const FChaosVDExtraDataCategory& Category : ExtraData.Categories)
118     Перебор — for (const FChaosVDExtraDataStructEntry& Entry : Category.Entries)
120       Объявляет — UScriptStruct* Struct = FindObject<UScriptStruct>(nullptr, *Entry.StructTypePath.ToString());
121       Если (!Struct)
123         Вызывает UE_LOGF(LogChaosVDEditor, Warning, "UChaosVDParticleExtraDataComponent: Could not resolve UScriptStruct '%ls'  - type may not be loaded.", *Entry.StructTypePath.ToString())
126         Переходит к следующей итерации — continue;
129       Объявляет — TSharedPtr<FStructOnScope> StructScope = MakeShared<FStructOnScope>(Struct);
130       Объявляет — FChaosVDStructCollectionMemoryReader Reader(Entry.Bytes, NameTable.ToSharedRef());
131       Если (Entry.SerializationMode == EChaosVDExtraDataSerializationMode::SerializeBin)
133         Вызывает Struct->SerializeBin(Reader, StructScope->GetStructMemory())
135       Иначе
137         Вызывает Struct->SerializeItem(Reader, StructScope->GetStructMemory(), nullptr)
140       Если (Reader.IsError())
142         Вызывает UE_LOGF(LogChaosVDEditor, Warning, "UChaosVDParticleExtraDataComponent: Failed to deserialize '%ls'  - skipping entry.", *Entry.StructTypePath.ToString())
145         Переходит к следующей итерации — continue;
148       Вызывает CachedScopeEntries.Add({ Category.CategoryName, Entry.StructTypePath, StructScope })
155 Если (TSharedPtr<IDetailsView> View = DetailBuilder.GetDetailsViewSharedPtr())
157   Если (!View->GetIsPropertyReadOnlyDelegate().IsBound())
159     Вызывает View->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateLambda( [](const FPropertyAndParent&) { return true; }))
168 Перебор — for (const FChaosVDExtraDataScopeEntry& ScopeEntry : CachedScopeEntries)
170   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(ScopeEntry.CategoryName);
171   Если (IDetailPropertyRow* Row = CategoryBuilder.AddExternalStructure(ScopeEntry.Scope))
173     Вызывает Row->DisplayName(ScopeEntry.Scope->GetStruct()->GetDisplayNameText())
174     Вызывает Row->ShouldAutoExpand(true)
176     Вызывает Row->OverrideResetToDefault(FResetToDefaultOverride::Hide(/* bPropagateToChildren= */ true))
```

<a id="sym-119971"></a>

## UChaosVDParticleExtraDataComponent::HandleParticleDetailsExtraData::__anonc1060c810102

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleExtraDataComponent.cpp, строка 161 · function

```
UChaosVDParticleExtraDataComponent::HandleParticleDetailsExtraData::__anonc1060c810102(const FPropertyAndParent&)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — []
162 Возвращает true
```

<a id="sym-119972"></a>

## UChaosVDParticleExtraDataComponent::HandleParticleDetailsRefresh

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDParticleExtraDataComponent.cpp, строка 181 · function

```
void UChaosVDParticleExtraDataComponent::HandleParticleDetailsRefresh(int32 InSolverID,int32 InParticleID,bool & bOutNeedsFullRebuild)
```

AST · строки 181–257

```
184 Если (CachedScopeEntries.IsEmpty() || InSolverID != CachedSolverID || InParticleID != CachedParticleID)
186   Завершает вызов без значения
189 Если (!CurrentFrameContainer || InSolverID != SolverID)
191   Завершает вызов без значения
194 Объявляет — const TMap<int32, TSharedPtr<FChaosVDParticleExtraData>>* DataByParticle = CurrentFrameContainer->DataBySolverAndParticleID.Find(InSolverID);
196 Если (!DataByParticle)
198   Завершает вызов без значения
201 Объявляет — const TSharedPtr<FChaosVDParticleExtraData>* ExtraDataPtr = DataByParticle->Find(InParticleID);
202 Если (!ExtraDataPtr || !(*ExtraDataPtr))
204   Завершает вызов без значения
207 Объявляет — const FChaosVDParticleExtraData& ExtraData = **ExtraDataPtr;
209 Объявляет — TSharedPtr<FChaosVDSerializableNameTable> NameTable = CurrentFrameContainer->NameTable;
210 Если (!NameTable)
212   Завершает вызов без значения
219 Объявляет — int32 ScopeIndex = 0;
220 Перебор — for (const FChaosVDExtraDataCategory& Category : ExtraData.Categories)
222   Перебор — for (const FChaosVDExtraDataStructEntry& Entry : Category.Entries)
224     Если (ScopeIndex >= CachedScopeEntries.Num())
227       Записывает в bOutNeedsFullRebuild значение true
228       Завершает вызов без значения
231     Объявляет — FChaosVDExtraDataScopeEntry& ScopeEntry = CachedScopeEntries[ScopeIndex];
235     Если (ScopeEntry.CategoryName != Category.CategoryName || ScopeEntry.StructTypePath != Entry.StructTypePath)
237       Записывает в bOutNeedsFullRebuild значение true
238       Завершает вызов без значения
241     Если (UScriptStruct* Struct = const_cast<UScriptStruct*>(Cast<const UScriptStruct>(ScopeEntry.Scope->GetStruct())))
243       Объявляет — FChaosVDStructCollectionMemoryReader Reader(Entry.Bytes, NameTable.ToSharedRef());
244       Если (Entry.SerializationMode == EChaosVDExtraDataSerializationMode::SerializeBin)
246         Вызывает Struct->SerializeBin(Reader, ScopeEntry.Scope->GetStructMemory())
248       Иначе
250         Вызывает Struct->SerializeItem(Reader, ScopeEntry.Scope->GetStructMemory(), nullptr)
254     Операция — ++ScopeIndex
```

<a id="sym-119973"></a>

## UChaosVDSceneQueryDataComponent::UChaosVDSceneQueryDataComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.cpp, строка 13 · function

```
UChaosVDSceneQueryDataComponent::UChaosVDSceneQueryDataComponent()
```

AST · строки 13–19

```
15 Записывает в PrimaryComponentTick.bCanEverTick значение false
17 Вызывает SetCanEverAffectNavigation(false)
18 Записывает в bNavigationRelevant значение false
```

<a id="sym-119974"></a>

## UChaosVDSceneQueryDataComponent::ClearSceneQuerySelection

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.cpp, строка 21 · function

```
void UChaosVDSceneQueryDataComponent::ClearSceneQuerySelection()
```

AST · строки 21–34

```
23 Объявляет — const AChaosVDSolverInfoActor* SolverInfo = Cast<AChaosVDSolverInfoActor>(GetOwner());
24 Объявляет — const TSharedPtr<FChaosVDScene> CVDScene = SolverInfo ? SolverInfo->GetScene().Pin() : nullptr;
26 Если (TSharedPtr<FChaosVDSolverDataSelection> SolverDataSelectionObject = CVDScene ? CVDScene->GetSolverDataSelectionObject().Pin() : nullptr)
28   Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> SelectionHandle = SolverDataSelectionObject->GetCurrentSelectionHandle();
29   Если (SelectionHandle && SelectionHandle->IsA<FChaosVDQueryDataWrapper>())
31     Вызывает SolverDataSelectionObject->SelectData(nullptr)
```

<a id="sym-119975"></a>

## UChaosVDSceneQueryDataComponent::ProccessSQData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.cpp, строка 36 · function

```
void UChaosVDSceneQueryDataComponent::ProccessSQData(const TMap<int32,TSharedPtr<FChaosVDQueryDataWrapper>> * RecordedQueriesByQueryID)
```

AST · строки 36–64

```
38 Если (!RecordedQueriesByQueryID)
40   Вызывает ClearSceneQuerySelection()
41   Вызывает ClearData()
42   Завершает вызов без значения
45 Объявляет — const int32 RecordedQueriesNum = RecordedQueriesByQueryID->Num();
47 Вызывает RecordedQueriesByType.Empty(RecordedQueriesNum)
48 Вызывает RecordedQueriesByID.Empty(RecordedQueriesNum)
49 Вызывает RecordedQueries.Empty(RecordedQueriesNum)
51 Перебор — for (const TPair<int32, TSharedPtr<FChaosVDQueryDataWrapper>>& QueryIDPair : (*RecordedQueriesByQueryID))
53   Если (TSharedPtr<FChaosVDQueryDataWrapper> QueryData = QueryIDPair.Value)
55     Объявляет — TArray<TSharedPtr<FChaosVDQueryDataWrapper>>& QueriesForType = RecordedQueriesByType.FindOrAdd(QueryData->Type);
56     Вызывает QueriesForType.Emplace(QueryData)
58     Вызывает RecordedQueriesByID.Add(QueryIDPair.Key, QueryData)
59     Вызывает RecordedQueries.Add(QueryData)
63 Вызывает ClearSceneQuerySelection()
```

<a id="sym-119976"></a>

## UChaosVDSceneQueryDataComponent::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.cpp, строка 66 · function

```
void UChaosVDSceneQueryDataComponent::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

AST · строки 66–76

```
68 Объявляет — const TMap<int32, TSharedPtr<FChaosVDQueryDataWrapper>>* RecordedQueriesByQueryID = nullptr;
70 Если (TSharedPtr<FChaosVDSceneQueriesDataContainer> SQDataContainer = InGameFrameData.GetCustomDataHandler().GetData<FChaosVDSceneQueriesDataContainer>())
72   Записывает в RecordedQueriesByQueryID значение SQDataContainer->RecordedSceneQueriesBySolverID.Find(SolverID)
75 Вызывает ProccessSQData(RecordedQueriesByQueryID)
```

<a id="sym-119977"></a>

## UChaosVDSceneQueryDataComponent::GetQueriesByType

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.cpp, строка 78 · function

```
TConstArrayView<TSharedPtr<FChaosVDQueryDataWrapper>> UChaosVDSceneQueryDataComponent::GetQueriesByType(EChaosVDSceneQueryType Type) const
```

AST · строки 78–86

```
80 Если (const TArray<TSharedPtr<FChaosVDQueryDataWrapper>>* FoundQueries = RecordedQueriesByType.Find(Type))
82   Возвращает MakeArrayView(*FoundQueries)
85 Возвращает TArrayView<TSharedPtr<FChaosVDQueryDataWrapper>>()
```

<a id="sym-119978"></a>

## UChaosVDSceneQueryDataComponent::GetAllQueries

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.cpp, строка 88 · function

```
TConstArrayView<TSharedPtr<FChaosVDQueryDataWrapper>> UChaosVDSceneQueryDataComponent::GetAllQueries() const
```

AST · строки 88–91

```
90 Возвращает RecordedQueries
```

<a id="sym-119979"></a>

## UChaosVDSceneQueryDataComponent::GetQueryByID

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.cpp, строка 93 · function

```
TSharedPtr<FChaosVDQueryDataWrapper> UChaosVDSceneQueryDataComponent::GetQueryByID(int32 QueryID) const
```

AST · строки 93–101

```
95 Если (const TSharedPtr<FChaosVDQueryDataWrapper>* FoundQuery = RecordedQueriesByID.Find(QueryID))
97   Возвращает *FoundQuery
100 Возвращает nullptr
```

<a id="sym-119980"></a>

## UChaosVDSceneQueryDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.cpp, строка 103 · function

```
void UChaosVDSceneQueryDataComponent::ClearData()
```

AST · строки 103–108

```
105 Вызывает RecordedQueriesByType.Reset()
106 Вызывает RecordedQueriesByID.Reset()
107 Вызывает RecordedQueries.Reset()
```

<a id="sym-119981"></a>

## UChaosVDSceneQueryDataComponent::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.cpp, строка 110 · function

```
void UChaosVDSceneQueryDataComponent::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

AST · строки 110–116

```
112 Вызывает Super::AppendSceneCompositionTestData(OutStateTestData)
114 Объявляет — int32& CurrentCount = OutStateTestData.ObjectsCountByType.FindOrAdd(Chaos::VD::Test::SceneObjectTypes::SceneQuery);
115 Обновляет CurrentCount операцией += с RecordedQueries.Num()
```

<a id="sym-119982"></a>

## UChaosVDSceneQueryDataComponent::UChaosVDSceneQueryDataComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.h, строка 20 · prototype

```
UChaosVDSceneQueryDataComponent::UChaosVDSceneQueryDataComponent()
```

[Разбор связанной реализации](symbols-0120.md#sym-119973)

<a id="sym-119983"></a>

## UChaosVDSceneQueryDataComponent::ClearSceneQuerySelection

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.h, строка 21 · prototype

```
void UChaosVDSceneQueryDataComponent::ClearSceneQuerySelection()
```

[Разбор связанной реализации](symbols-0120.md#sym-119974)

<a id="sym-119984"></a>

## UChaosVDSceneQueryDataComponent::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.h, строка 23 · prototype

```
void UChaosVDSceneQueryDataComponent::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119976)

<a id="sym-119985"></a>

## UChaosVDSceneQueryDataComponent::GetQueriesByType

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.h, строка 25 · prototype

```
TConstArrayView<TSharedPtr<FChaosVDQueryDataWrapper>> UChaosVDSceneQueryDataComponent::GetQueriesByType(EChaosVDSceneQueryType Type) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119977)

<a id="sym-119986"></a>

## UChaosVDSceneQueryDataComponent::GetAllQueries

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.h, строка 26 · prototype

```
TConstArrayView<TSharedPtr<FChaosVDQueryDataWrapper>> UChaosVDSceneQueryDataComponent::GetAllQueries() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119978)

<a id="sym-119987"></a>

## UChaosVDSceneQueryDataComponent::GetQueryByID

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.h, строка 27 · prototype

```
TSharedPtr<FChaosVDQueryDataWrapper> UChaosVDSceneQueryDataComponent::GetQueryByID(int32 QueryID) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119979)

<a id="sym-119988"></a>

## UChaosVDSceneQueryDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.h, строка 29 · prototype

```
void UChaosVDSceneQueryDataComponent::ClearData()
```

[Разбор связанной реализации](symbols-0120.md#sym-119980)

<a id="sym-119989"></a>

## UChaosVDSceneQueryDataComponent::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.h, строка 31 · prototype

```
void UChaosVDSceneQueryDataComponent::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119981)

<a id="sym-119990"></a>

## UChaosVDSceneQueryDataComponent::ProccessSQData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSceneQueryDataComponent.h, строка 35 · prototype

```
void UChaosVDSceneQueryDataComponent::ProccessSQData(const TMap<int32,TSharedPtr<FChaosVDQueryDataWrapper>> * RecordedQueriesByQueryID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119975)

<a id="sym-119991"></a>

## UChaosVDSolverCharacterGroundConstraintDataComponent::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCharacterGroundConstraintDataComponent.cpp, строка 17 · function

```
void UChaosVDSolverCharacterGroundConstraintDataComponent::HandleSceneUpdated()
```

AST · строки 17–60

```
19 Если (const UChaosVDCharacterConstraintsVisualizationSettings* CharacterConstraintsVisualizationSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCharacterConstraintsVisualizationSettings>())
21   Если (!CharacterConstraintsVisualizationSettings->bAutoSelectConstraintFromSelectedParticle)
23     Завершает вызов без значения
27 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
28 Если (!ScenePtr)
30   Завершает вызов без значения
33 Объявляет — AChaosVDSolverInfoActor* OwnerSolverData = Cast<AChaosVDSolverInfoActor>(GetOwner());
34 Если (!OwnerSolverData)
36   Завершает вызов без значения
39 Объявляет — UChaosVDParticleDataComponent* ParticleDataComponent = OwnerSolverData->GetParticleDataComponent();
40 Если (!ParticleDataComponent)
42   Завершает вызов без значения
45 Объявляет — TSharedPtr<FChaosVDSolverDataSelection> SolverDataSelection = ScenePtr->GetSolverDataSelectionObject().Pin();
46 Если (!SolverDataSelection)
48   Завершает вызов без значения
51 Если (FChaosVDSceneParticle* ParticleInstance = ParticleDataComponent->GetSelectedParticle())
53   Если (ParticleInstance->HasCharacterGroundConstraintData())
55     Объявляет — TArray<TSharedPtr<FChaosVDCharacterGroundConstraint>> FoundConstraintData;
56     Вызывает ParticleInstance->GetCharacterGroundConstraintData(FoundConstraintData)
57     Вызывает SolverDataSelection->SelectData(SolverDataSelection->MakeSelectionHandle(FoundConstraintData[0]))
```

<a id="sym-119992"></a>

## UChaosVDSolverCharacterGroundConstraintDataComponent::BeginDestroy

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCharacterGroundConstraintDataComponent.cpp, строка 62 · function

```
void UChaosVDSolverCharacterGroundConstraintDataComponent::BeginDestroy()
```

AST · строки 62–73

```
64 Вызывает Super::BeginDestroy()
66 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
67 Если (!ScenePtr)
69   Завершает вызов без значения
72 Вызывает ScenePtr->OnSceneUpdated().RemoveAll(this)
```

<a id="sym-119993"></a>

## UChaosVDSolverCharacterGroundConstraintDataComponent::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCharacterGroundConstraintDataComponent.cpp, строка 75 · function

```
void UChaosVDSolverCharacterGroundConstraintDataComponent::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

AST · строки 75–81

```
77 Вызывает Super::AppendSceneCompositionTestData(OutStateTestData)
79 Объявляет — int32& CurrentCount = OutStateTestData.ObjectsCountByType.FindOrAdd(Chaos::VD::Test::SceneObjectTypes::CharacterGroundConstraint);
80 Обновляет CurrentCount операцией += с AllConstraints.Num()
```

<a id="sym-119994"></a>

## UChaosVDSolverCharacterGroundConstraintDataComponent::SetScene

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCharacterGroundConstraintDataComponent.cpp, строка 83 · function

```
void UChaosVDSolverCharacterGroundConstraintDataComponent::SetScene(const TWeakPtr<FChaosVDScene> & InSceneWeakPtr)
```

AST · строки 83–94

```
85 Вызывает Super::SetScene(InSceneWeakPtr)
87 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
88 Если (!ScenePtr)
90   Завершает вызов без значения
93 Вызывает ScenePtr->OnSceneUpdated().AddUObject(this, &UChaosVDSolverCharacterGroundConstraintDataComponent::HandleSceneUpdated)
```

<a id="sym-119995"></a>

## UChaosVDSolverCharacterGroundConstraintDataComponent::UpdateFromSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCharacterGroundConstraintDataComponent.cpp, строка 96 · function

```
void UChaosVDSolverCharacterGroundConstraintDataComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

Передаёт управление UpdateConstraintData с аргументами InSolverFrameData.RecordedCharacterGroundConstraints. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает UpdateConstraintData(InSolverFrameData.RecordedCharacterGroundConstraints)
```

<a id="sym-119996"></a>

## UChaosVDSolverCharacterGroundConstraintDataComponent::SetScene

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCharacterGroundConstraintDataComponent.h, строка 15 · prototype

```
UE_API void UChaosVDSolverCharacterGroundConstraintDataComponent::SetScene(const TWeakPtr<FChaosVDScene> & InSceneWeakPtr)
```

[Разбор связанной реализации](symbols-0120.md#sym-119994)

<a id="sym-119997"></a>

## UChaosVDSolverCharacterGroundConstraintDataComponent::UpdateFromSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCharacterGroundConstraintDataComponent.h, строка 17 · prototype

```
UE_API void UChaosVDSolverCharacterGroundConstraintDataComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119995)

<a id="sym-119998"></a>

## UChaosVDSolverCharacterGroundConstraintDataComponent::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCharacterGroundConstraintDataComponent.h, строка 19 · prototype

```
UE_API void UChaosVDSolverCharacterGroundConstraintDataComponent::HandleSceneUpdated()
```

[Разбор связанной реализации](symbols-0120.md#sym-119991)

<a id="sym-119999"></a>

## UChaosVDSolverCharacterGroundConstraintDataComponent::BeginDestroy

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCharacterGroundConstraintDataComponent.h, строка 21 · prototype

```
UE_API void UChaosVDSolverCharacterGroundConstraintDataComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0120.md#sym-119992)

<a id="sym-120000"></a>

## UChaosVDSolverCharacterGroundConstraintDataComponent::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCharacterGroundConstraintDataComponent.h, строка 23 · prototype

```
void UChaosVDSolverCharacterGroundConstraintDataComponent::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119993)

