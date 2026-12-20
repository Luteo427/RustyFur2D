# Записи 97001–98000

[По модулям](README.md) · [Предыдущий том](symbols-0097.md) · [Следующий том](symbols-0099.md)

<a id="sym-97001"></a>

## SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1849 · function

```
FReply SVertexWeightItem::GenerateWidgetForColumn::__anon7c75ef467a02()
```

Лямбда AST · строки 1849–1858

```
1848 Захват лямбды — [this]
1852 Если (ParentTable->Tool.IsValid())
1854   Объявляет — constexpr float NegativeThreshold = -1.0f;
1855   Вызывает ParentTable->Tool->PruneWeights(NegativeThreshold, {Element->BoneIndex})
1857 Возвращает FReply::Handled()
```

<a id="sym-97002"></a>

## SVertexWeightEditor::~SVertexWeightEditor

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1872 · function

```
SVertexWeightEditor::~SVertexWeightEditor()
```

AST · строки 1872–1880

```
1874 Если (Tool.IsValid())
1876   Вызывает Tool->OnSelectionChanged.RemoveAll(this)
1877   Вызывает Tool->OnWeightsChanged.RemoveAll(this)
1878   Вызывает Tool.Reset()
```

<a id="sym-97003"></a>

## SVertexWeightEditor::Construct

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1882 · function

```
void SVertexWeightEditor::Construct(const FArguments & InArgs,USkinWeightsPaintTool * InSkinTool)
```

AST · строки 1882–1923

```
1884 Записывает в Tool значение InSkinTool
1886 Операция — ChildSlot [ SNew(SBox) [ SAssignNew( ListView, SWeightEditorListViewType ) .Visibility_Lambda([this]() { return Tool.IsValid() && !Tool->GetMainMeshSelector()->GetSelectedVertices().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &SVertexWeightEditor::OnSelectionChanged) .ListItemsSource( &ListViewItems ) .OnGenerateRow_Lambda([this](TSharedPtr<FWeightEditorElement> Element, const TSharedRef<STableViewBase>& OwnerTableView) { return SNew(SVertexWeightItem, OwnerTableView).Element(Element).ParentTable(SharedThis(this)); }) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ColumnName_Bone) .HAlignHeader(HAlign_Center) .DefaultLabel(LOCTEXT("WeightEditorBoneColumn", "Bone")) + SHeaderRow::Column(ColumnName_Weight) .HAlignHeader(HAlign_Center) .DefaultLabel(LOCTEXT("WeightEditorWeightColumn", "Weight (Average)")) + SHeaderRow::Column(ColumnName_Prune) .HAlignHeader(HAlign_Center) .DefaultLabel(LOCTEXT("WeightEditorPruneColumn", "Prune")) .FixedWidth(60.f) ) ] ]
1919 Вызывает RefreshView()
1921 Вызывает Tool->OnSelectionChanged.AddSP(this, &SVertexWeightEditor::RefreshView)
1922 Вызывает Tool->OnWeightsChanged.AddSP(this, &SVertexWeightEditor::RefreshView)
```

<a id="sym-97004"></a>

## SVertexWeightEditor::Construct::__anon7c75ef467b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1892 · function

```
SVertexWeightEditor::Construct::__anon7c75ef467b02()
```

Лямбда AST · строки 1892–1894

```
1891 Захват лямбды — [this]
1893 Возвращает Tool.IsValid() && !Tool->GetMainMeshSelector()->GetSelectedVertices().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-97005"></a>

## SVertexWeightEditor::Construct::__anon7c75ef467c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1899 · function

```
SVertexWeightEditor::Construct::__anon7c75ef467c02(TSharedPtr<FWeightEditorElement> Element, const TSharedRef<STableViewBase>& OwnerTableView)
```

Лямбда AST · строки 1899–1901

```
1898 Захват лямбды — [this]
1900 Возвращает SNew(SVertexWeightItem, OwnerTableView).Element(Element).ParentTable(SharedThis(this))
```

<a id="sym-97006"></a>

## SVertexWeightEditor::RefreshView

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1925 · function

```
void SVertexWeightEditor::RefreshView()
```

AST · строки 1925–1951

```
1927 Если (!Tool.IsValid())
1929   Завершает вызов без значения
1933 Объявляет — TArray<int32> Influences;
1934 Вызывает Tool->GetInfluences(Tool->GetMainMeshSelector()->GetSelectedVertices(), Influences)
1937 Объявляет — TArray<TSharedPtr<FWeightEditorElement>> PreviousItems = MoveTemp(ListViewItems);
1938 Вызывает ListViewItems.Reset()
1939 Вызывает ListViewItems.Reserve(Influences.Num())
1940 Перебор — for (const int32 InfluenceIndex : Influences)
1942   Объявляет — const TSharedPtr<FWeightEditorElement>* ExistingItem = PreviousItems.FindByPredicate( [InfluenceIndex](const TSharedPtr<FWeightEditorElement>& Item) { return Item.IsValid() && Item->BoneIndex == InfluenceIndex; });
1947   Вызывает ListViewItems.Add(ExistingItem ? *ExistingItem : MakeShareable(new FWeightEditorElement(InfluenceIndex)))
1950 Вызывает ListView->RequestListRefresh()
```

<a id="sym-97007"></a>

## SVertexWeightEditor::RefreshView::__anon7c75ef467d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1944 · function

```
SVertexWeightEditor::RefreshView::__anon7c75ef467d02(const TSharedPtr<FWeightEditorElement>& Item)
```

Лямбда AST · строки 1944–1946

```
1943 Захват лямбды — [InfluenceIndex]
1945 Возвращает Item.IsValid() && Item->BoneIndex == InfluenceIndex
```

<a id="sym-97008"></a>

## SVertexWeightEditor::OnSelectionChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.cpp, строка 1953 · function

```
void SVertexWeightEditor::OnSelectionChanged(TSharedPtr<FWeightEditorElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 1953–1969

```
1955 Если (!Selection.IsValid() || !Tool.IsValid())
1958   Завершает вызов без значения
1960 Объявляет — const USkinWeightsPaintTool& ToolRef = *Tool.Get();
1962 Если (const TSharedPtr<SReferenceSkeletonTree>& SkeletonTree = ToolRef.GetToolSkeletonTree())
1964   Объявляет — const FName BoneName = ToolRef.GetBoneNameFromIndex(Selection->BoneIndex);
1966   Объявляет — constexpr bool bFrameSelection = true;
1967   Вызывает SkeletonTree->SelectItemFromNames({ BoneName }, bFrameSelection)
```

<a id="sym-97009"></a>

## FSkinWeightDetailCustomization::MakeInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 21 · function

```
TSharedRef<IDetailCustomization> FSkinWeightDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSkinWeightDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MakeShareable(new FSkinWeightDetailCustomization)
```

<a id="sym-97010"></a>

## FSkinWeightDetailCustomization::CustomizeDetails

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 27 · prototype

```
void FSkinWeightDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0097.md#sym-96874)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-97011"></a>

## FSkinWeightDetailCustomization::OnSelectionChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 29 · function

```
void FSkinWeightDetailCustomization::OnSelectionChanged()
```

AST · строки 29–32

```
31 Вызывает ToolSettings.Get()->DirectEditState.Reset()
```

<a id="sym-97012"></a>

## FSkinWeightDetailCustomization::AddBrushUI

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 36 · prototype

```
void FSkinWeightDetailCustomization::AddBrushUI(IDetailLayoutBuilder & DetailBuilder) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96884)

<a id="sym-97013"></a>

## FSkinWeightDetailCustomization::AddSelectionUI

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 37 · prototype

```
void FSkinWeightDetailCustomization::AddSelectionUI(IDetailLayoutBuilder & DetailBuilder) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96904)

<a id="sym-97014"></a>

## FSkinWeightDetailCustomization::AddTransferUI

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 38 · prototype

```
void FSkinWeightDetailCustomization::AddTransferUI(IDetailLayoutBuilder & DetailBuilder) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96988)

<a id="sym-97015"></a>

## FWeightEditorElement::FWeightEditorElement

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 54 · function

```
FWeightEditorElement::FWeightEditorElement(int32 InBoneIndex)
```

AST · строки 54–54

```
54 Инициализирует — : BoneIndex(InBoneIndex)
54 Пустое тело функции.
```

<a id="sym-97016"></a>

## SVertexWeightItem::SLATE_BEGIN_ARGS

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 62 · function

```
SVertexWeightItem::SLATE_BEGIN_ARGS(SVertexWeightItem)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-97017"></a>

## SVertexWeightItem::SLATE_ARGUMENT

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 63 · prototype

```
SVertexWeightItem::SLATE_ARGUMENT(TSharedPtr<FWeightEditorElement>,Element)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-97018"></a>

## SVertexWeightItem::Construct

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 69 · prototype

```
void SVertexWeightItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

[Разбор связанной реализации](symbols-0097.md#sym-96993)

<a id="sym-97019"></a>

## SVertexWeightItem::GenerateWidgetForColumn

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 71 · prototype

```
TSharedRef<SWidget> SVertexWeightItem::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0097.md#sym-96994)

<a id="sym-97020"></a>

## SVertexWeightEditor::SLATE_BEGIN_ARGS

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 86 · function

```
SVertexWeightEditor::SLATE_BEGIN_ARGS(SVertexWeightEditor)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-97021"></a>

## SVertexWeightEditor::SLATE_END_ARGS

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 87 · prototype

```
SVertexWeightEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-97022"></a>

## SVertexWeightEditor::RefreshView

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 93 · prototype

```
void SVertexWeightEditor::RefreshView()
```

[Разбор связанной реализации](symbols-0098.md#sym-97006)

<a id="sym-97023"></a>

## SVertexWeightEditor::OnSelectionChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/DetailCustomization/SkinWeightDetailCustomization.h, строка 97 · prototype

```
void SVertexWeightEditor::OnSelectionChanged(TSharedPtr<FWeightEditorElement> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0098.md#sym-97008)

Комментарий исходника

```
Called when the selection in this editor changed
```

<a id="sym-97024"></a>

## ISkeletalMeshBackedDynamicMeshComponentProvider::GetComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Interfaces/ISKMBackedDynaMeshComponentProvider.h, строка 24 · prototype

```
USkeletalMeshBackedDynamicMeshComponent * ISkeletalMeshBackedDynamicMeshComponentProvider::GetComponent(UObject * SourceObject)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97025"></a>

## IMorphTargetManagerDataSource::GetMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 20 · prototype

```
TArray<FName> IMorphTargetManagerDataSource::GetMorphTargets()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97026"></a>

## IMorphTargetManagerDataSource::GetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 22 · prototype

```
float IMorphTargetManagerDataSource::GetMorphTargetWeight(FName MorphTarget)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97027"></a>

## IMorphTargetManagerDataSource::SetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 23 · prototype

```
void IMorphTargetManagerDataSource::SetMorphTargetWeight(FName MorphTarget,float Weight)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97028"></a>

## IMorphTargetManagerDataSource::GetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 25 · prototype

```
bool IMorphTargetManagerDataSource::GetMorphTargetAutoFill(FName MorphTarget)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97029"></a>

## IMorphTargetManagerDataSource::SetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 26 · prototype

```
void IMorphTargetManagerDataSource::SetMorphTargetAutoFill(FName MorphTarget,bool bAutoFill,float PreviousOverrideWeight)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97030"></a>

## IMorphTargetManagerDataSource::GetEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 28 · prototype

```
FName IMorphTargetManagerDataSource::GetEditingMorphTarget() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97031"></a>

## IMorphTargetManagerDataSource::SetEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 29 · prototype

```
void IMorphTargetManagerDataSource::SetEditingMorphTarget(FName MorphTarget)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97032"></a>

## IMorphTargetManagerDataSource::AddMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 31 · prototype

```
FName IMorphTargetManagerDataSource::AddMorphTarget(FName InName)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97033"></a>

## IMorphTargetManagerDataSource::AddMorphTargetsIfMissing

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 32 · prototype

```
TArray<FName> IMorphTargetManagerDataSource::AddMorphTargetsIfMissing(const TArray<FName> & Names)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97034"></a>

## IMorphTargetManagerDataSource::RenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 33 · prototype

```
FName IMorphTargetManagerDataSource::RenameMorphTarget(FName OldName,FName NewName)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97035"></a>

## IMorphTargetManagerDataSource::RemoveMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 34 · prototype

```
void IMorphTargetManagerDataSource::RemoveMorphTargets(const TArray<FName> & Names)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97036"></a>

## IMorphTargetManagerDataSource::DuplicateMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 35 · prototype

```
TArray<FName> IMorphTargetManagerDataSource::DuplicateMorphTargets(const TArray<FName> & Names)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97037"></a>

## IMorphTargetManagerDataSource::MirrorMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 36 · prototype

```
void IMorphTargetManagerDataSource::MirrorMorphTargets(const TArray<FName> & Names)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97038"></a>

## IMorphTargetManagerDataSource::FlipMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 37 · prototype

```
void IMorphTargetManagerDataSource::FlipMorphTargets(const TArray<FName> & Names)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97039"></a>

## IMorphTargetManagerDataSource::MergeMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 38 · prototype

```
FName IMorphTargetManagerDataSource::MergeMorphTargets(const TArray<FName> & Names)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97040"></a>

## IMorphTargetManagerDataSource::ApplyCurrentWeightToMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 39 · prototype

```
void IMorphTargetManagerDataSource::ApplyCurrentWeightToMorphTarget(FName Name)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97041"></a>

## IMorphTargetManagerDataSource::GenerateFlippedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 40 · prototype

```
void IMorphTargetManagerDataSource::GenerateFlippedMorphTargets(const TArray<TPair<FName,FName>> & InPairs)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97042"></a>

## IMorphTargetManagerDataSource::OnMorphTargetDataChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/MorphTargetManagerDataSource.h, строка 42 · prototype

```
FSimpleMulticastDelegate & IMorphTargetManagerDataSource::OnMorphTargetDataChanged()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-97043"></a>

## SMorphTargetManagerListRow::SLATE_BEGIN_ARGS

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 52 · function

```
SMorphTargetManagerListRow::SLATE_BEGIN_ARGS(SMorphTargetManagerListRow)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-97044"></a>

## SMorphTargetManagerListRow::SLATE_ARGUMENT

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 55 · function

```
SMorphTargetManagerListRow::SLATE_ARGUMENT(FMorphTargetInfoPtr,Item)
```

Границы Ctags · строки 55–72

```
67 Записывает в Item значение InArgs._Item
68 Записывает в Manager значение InArgs._Manager
69 Записывает в ListView значение InArgs._ListView
71 Вызывает SMultiColumnTableRow< FMorphTargetInfoPtr >::Construct( FSuperRowType::FArguments(), OwnerTableView )
```

<a id="sym-97045"></a>

## SMorphTargetManagerListRow::GenerateWidgetForColumn

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 75 · function

```
TSharedRef<SWidget> SMorphTargetManagerListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 75–157

```
77 Объявляет — using namespace MorphTargetManagerLocal;
79 Если ( ColumnName == ColumnId_MorphTargetNameLabel )
81   Объявляет — FText MorphNameText = FText::FromName(Item->Name);
82   Возвращает SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .Padding( 4.0f , 4.0f, 0.0f, 4.0f ) .VAlign( VAlign_Center ) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("MorphTargetEditToggleToolTip", "Activate Morph Target for editing")) .Style(FAppStyle::Get(), "RadioButton") .OnCheckStateChanged(this, &SMorphTargetManagerListRow::OnSetEditingMorphTarget) .IsChecked(this, &SMorphTargetManagerListRow::IsEditingMorphTarget) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding( 0.0f, 4.0f ) .VAlign( VAlign_Center ) [ SAssignNew(Item->EditableText, SInlineEditableTextBlock) .Text_Lambda([this]() { return FText::FromName(Item->Name); }) .HighlightText(Manager, &SMorphTargetManager::GetHighlightText, MorphNameText) .OnTextCommitted(this, &SMorphTargetManagerListRow::OnRenameMorphTarget) .IsSelected(this, &SMorphTargetManagerListRow::IsSelected) .IsReadOnly_Lambda([this]() { return !Item->bIsRenaming; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding( 4.0f, 4.0f) .VAlign( VAlign_Center ) [ SNew(STextBlock) .Text( LOCTEXT("EditingMorphTargetMarker", "(Editing)") ) .Visibility_Lambda([this]() { return IsEditingMorphTarget() == ECheckBoxState::Checked ? EVisibility::Visible : EVisibility::Collapsed; }) ]
123 Иначе
123   Если ( ColumnName == ColumnID_MorphTargetWeightLabel )
126     Возвращает SNew( SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding( 0.0f, 4.0f ) .VAlign( VAlign_Center ) [ SNew( SSpinBox<float> ) .MinSliderValue(0.f) .MaxSliderValue(1.f) .Value( this, &SMorphTargetManagerListRow::GetWeight ) .OnBeginSliderMovement(this, &SMorphTargetManagerListRow::OnBeginSlideMorphTargetWeight) .OnEndSliderMovement(this, &SMorphTargetManagerListRow::OnEndSlideMorphTargetWeight) .OnValueChanged( this, &SMorphTargetManagerListRow::OnMorphTargetWeightChanged ) .OnValueCommitted( this, &SMorphTargetManagerListRow::OnMorphTargetWeightValueCommitted ) .IsEnabled(this, &SMorphTargetManagerListRow::IsMorphTargetWeightSliderEnabled) ] + SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 4.0f ) .VAlign( VAlign_Center ) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("MorphTargetAutoFillToolTip", "When checked, animation system takes control of morph target weights")) .OnCheckStateChanged(this, &SMorphTargetManagerListRow::OnMorphTargetAutoFillChecked) .IsChecked(this, &SMorphTargetManagerListRow::IsMorphTargetAutoFillChangedChecked) ]
156 Возвращает SNullWidget::NullWidget
```

<a id="sym-97046"></a>

## SMorphTargetManagerListRow::GenerateWidgetForColumn::__anon525b047d0102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 102 · function

```
SMorphTargetManagerListRow::GenerateWidgetForColumn::__anon525b047d0102()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this]
103 Возвращает FText::FromName(Item->Name)
```

<a id="sym-97047"></a>

## SMorphTargetManagerListRow::GenerateWidgetForColumn::__anon525b047d0202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 108 · function

```
SMorphTargetManagerListRow::GenerateWidgetForColumn::__anon525b047d0202()
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [this]
108 Возвращает !Item->bIsRenaming
```

<a id="sym-97048"></a>

## SMorphTargetManagerListRow::GenerateWidgetForColumn::__anon525b047d0302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 118 · function

```
SMorphTargetManagerListRow::GenerateWidgetForColumn::__anon525b047d0302()
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [this]
119 Возвращает IsEditingMorphTarget() == ECheckBoxState::Checked ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-97049"></a>

## SMorphTargetManagerListRow::OnBeginSlideMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 166 · function

```
void SMorphTargetManagerListRow::OnBeginSlideMorphTargetWeight()
```

AST · строки 166–169

```
168 Вызывает GEditor->BeginTransaction(LOCTEXT("OverrideMorphTargetWeight", "Override Morph Target Weight"))
```

<a id="sym-97050"></a>

## SMorphTargetManagerListRow::OnEndSlideMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 170 · function

```
void SMorphTargetManagerListRow::OnEndSlideMorphTargetWeight(float Value)
```

Передаёт управление GEditor->EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает GEditor->EndTransaction()
```

<a id="sym-97051"></a>

## SMorphTargetManagerListRow::OnMorphTargetWeightChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 181 · function

```
void SMorphTargetManagerListRow::OnMorphTargetWeightChanged(float NewWeight)
```

AST · строки 181–185

```
183 Записывает в Item->Weight значение NewWeight
184 Вызывает Manager->SetMorphTargetWeight(Item->Name, NewWeight)
```

<a id="sym-97052"></a>

## SMorphTargetManagerListRow::OnMorphTargetWeightValueCommitted

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 193 · function

```
void SMorphTargetManagerListRow::OnMorphTargetWeightValueCommitted(float NewWeight,ETextCommit::Type CommitType)
```

Передаёт управление OnMorphTargetWeightChanged с аргументами  NewWeight . Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает OnMorphTargetWeightChanged( NewWeight )
```

<a id="sym-97053"></a>

## SMorphTargetManagerListRow::IsMorphTargetWeightSliderEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 201 · function

```
bool SMorphTargetManagerListRow::IsMorphTargetWeightSliderEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–204

```
203 Возвращает true
```

<a id="sym-97054"></a>

## SMorphTargetManagerListRow::OnMorphTargetAutoFillChecked

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 207 · function

```
void SMorphTargetManagerListRow::OnMorphTargetAutoFillChecked(ECheckBoxState InState)
```

Передаёт управление Manager->SetMorphTargetAutoFill с аргументами Item->Name, InState == ECheckBoxState::Checked, Item->Weight. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает Manager->SetMorphTargetAutoFill(Item->Name, InState == ECheckBoxState::Checked, Item->Weight)
```

<a id="sym-97055"></a>

## SMorphTargetManagerListRow::IsMorphTargetAutoFillChangedChecked

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 211 · function

```
ECheckBoxState SMorphTargetManagerListRow::IsMorphTargetAutoFillChangedChecked() const
```

AST · строки 211–214

```
213 Возвращает Manager->GetMorphTargetAutoFill(Item->Name) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-97056"></a>

## SMorphTargetManagerListRow::OnSetEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 217 · function

```
void SMorphTargetManagerListRow::OnSetEditingMorphTarget(ECheckBoxState InState)
```

AST · строки 217–221

```
219 Объявляет — FName EditingMorphTarget = InState == ECheckBoxState::Checked ? Item->Name : NAME_None;
220 Вызывает Manager->SetEditingMorphTarget(EditingMorphTarget)
```

<a id="sym-97057"></a>

## SMorphTargetManagerListRow::IsEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 222 · function

```
ECheckBoxState SMorphTargetManagerListRow::IsEditingMorphTarget() const
```

AST · строки 222–225

```
224 Возвращает Manager->IsEditingMorphTarget(Item->Name) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-97058"></a>

## SMorphTargetManagerListRow::GetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 233 · function

```
float SMorphTargetManagerListRow::GetWeight() const
```

Возвращает результат Manager->GetMorphTargetWeight с аргументами Item->Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает Manager->GetMorphTargetWeight(Item->Name)
```

<a id="sym-97059"></a>

## SMorphTargetManagerListRow::OnRenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 238 · function

```
void SMorphTargetManagerListRow::OnRenameMorphTarget(const FText & InNewName,ETextCommit::Type)
```

AST · строки 238–242

```
240 Записывает в Item->bIsRenaming значение false
241 Записывает в Item->Name значение Manager->RenameMorphTarget( Item->Name, *InNewName.ToString())
```

<a id="sym-97060"></a>

## SMorphTargetManager::Construct

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 256 · function

```
void SMorphTargetManager::Construct(const FArguments & InArgs)
```

AST · строки 256–375

```
258 Объявляет — using namespace MorphTargetManagerLocal;
260 Записывает в WeakDataSource значение InArgs._DataSource
262 Вызывает BindCommands()
264 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 2.f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.f, 0.0)) [ SNew(SPositiveActionButton) .OnGetMenuContent( this, &SMorphTargetManager::CreateNewMenuWidget ) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 6.f, 0.f)) [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButtonWithIcon")) .ForegroundColor(FSlateColor::UseStyle()) .OnGetMenuContent(this, &SMorphTargetManager::CreateFilterOptionsMenuWidget) .ToolTipText(LOCTEXT("MorphTargetFilterOptionsToolTip", "Filter options")) .HasDownArrow(false) .ButtonContent() [ SNew(SLayeredImage, TAttribute<const FSlateBrush*>::CreateLambda([this]() -> const FSlateBrush* { return (bInvertFilter || bDisableFilter) ? FAppStyle::Get().GetBrush("Icons.BadgeModified") : nullptr; }), TAttribute<FSlateColor>()) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Filter entry +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew( NameFilterBox, SSearchBox ) .SelectAllTextWhenFocused( true ) .OnTextChanged( this, &SMorphTargetManager::OnFilterTextChanged ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.f, 0.f)) [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &SMorphTargetManager::CreateSortMenuWidget) .ToolTipText(LOCTEXT("MorphTargetSortToolTip", "Change how morph targets are sorted")) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.SortDown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.f, 0.0)) [ // A dummy widget to inform user the morph target viewer was replaced with morph target manager // and how they can access the default viewer SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .IsChecked_Lambda([](){return ECheckBoxState::Checked;}) [ SNew(STextBlock) .ToolTipText(LOCTEXT("UsingMorphTargetManagerToolTip", "Deactivate Skeletal Mesh Editing Tools to access default Morph Target Viewer")) .Text(LOCTEXT("UsingMorphTargetManagerNote", "Editing Tools Enabled")) ] ] ] + SVerticalBox::Slot() .Padding( FMargin( 0.0f, 2.0f, 0.0f, 0.0f ) ) .FillHeight( 1.0f ) // This is required to make the scrollbar work, as content overflows Slate containers by default [ SAssignNew( ListView , SMorphTargetManagerListType ) .ListItemsSource( &List) .OnGenerateRow(this, &SMorphTargetManager::GenerateMorphTargetRow ) .OnMouseButtonDoubleClick(this, &SMorphTargetManager::OnDoubleClickMorphTarget) .OnContextMenuOpening( this, &SMorphTargetManager::OnGetContextMenuContent ) .OnItemScrolledIntoView(this, &SMorphTargetManager::OnItemScrolledIntoView) .HeaderRow ( SNew( SHeaderRow ) + SHeaderRow::Column( ColumnId_MorphTargetNameLabel ) .DefaultLabel( LOCTEXT( "MorphTargetNameLabel", "Morph Target Name" ) ) + SHeaderRow::Column( ColumnID_MorphTargetWeightLabel ) .DefaultLabel( LOCTEXT( "MorphTargetWeightLabel", "Weight" ) ) ) ] ]
369 Если (IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get())
371   Записывает в InvalidationHandle значение DataSource->OnMorphTargetDataChanged().AddSP(this, &SMorphTargetManager::RefreshList)
374 Вызывает RefreshList()
```

<a id="sym-97061"></a>

## SMorphTargetManager::Construct::__anon525b047d0402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 296 · function

```
const FSlateBrush * SMorphTargetManager::Construct::__anon525b047d0402()
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — [this]
297 Возвращает (bInvertFilter || bDisableFilter) ? FAppStyle::Get().GetBrush("Icons.BadgeModified") : nullptr
```

<a id="sym-97062"></a>

## SMorphTargetManager::Construct::__anon525b047d0502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 338 · function

```
SMorphTargetManager::Construct::__anon525b047d0502()
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — []
338 Возвращает ECheckBoxState::Checked
```

<a id="sym-97063"></a>

## SMorphTargetManager::~SMorphTargetManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 377 · function

```
SMorphTargetManager::~SMorphTargetManager()
```

AST · строки 377–386

```
379 Если (IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get())
381   Если (InvalidationHandle.IsValid())
383     Вызывает DataSource->OnMorphTargetDataChanged().Remove(InvalidationHandle)
```

<a id="sym-97064"></a>

## SMorphTargetManager::OnKeyDown

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 388 · function

```
FReply SMorphTargetManager::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 388–395

```
390 Если (CommandList->ProcessCommandBindings(InKeyEvent))
392   Возвращает FReply::Handled()
394 Возвращает FReply::Unhandled()
```

<a id="sym-97065"></a>

## SMorphTargetManager::BindCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 397 · function

```
void SMorphTargetManager::BindCommands()
```

AST · строки 397–452

```
399 Объявляет — const FSkeletalMeshModelingToolsCommands& Commands = FSkeletalMeshModelingToolsCommands::Get();
400 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
402 Записывает в CommandList значение MakeShared<FUICommandList>()
403 Вызывает CommandList->MapAction(Commands.NewMorphTarget, FSimpleDelegate::CreateSP(this, &SMorphTargetManager::AddMorphTarget) )
404 Вызывает CommandList->MapAction(Commands.AddMissingMorphTargetsFromSkeletalMesh, FExecuteAction::CreateSP(this, &SMorphTargetManager::OpenAddMissingMorphTargetsDialog))
405 Вызывает CommandList->MapAction( GenericCommands.Rename, FExecuteAction::CreateSP(this, &SMorphTargetManager::RenameSelectedMorphTarget), FCanExecuteAction::CreateSP(this, &SMorphTargetManager::CanRename) )
409 Вызывает CommandList->MapAction( GenericCommands.Delete, FExecuteAction::CreateSP(this, &SMorphTargetManager::RemoveSelectedMorphTargets), FCanExecuteAction::CreateSP(this, &SMorphTargetManager::CanRemove) )
414 Вызывает CommandList->MapAction( GenericCommands.Duplicate, FExecuteAction::CreateSP(this, &SMorphTargetManager::DuplicateSelectedMorphTargets), FCanExecuteAction::CreateSP(this, &SMorphTargetManager::CanDuplicate))
419 Вызывает CommandList->MapAction( Commands.MirrorSelectedMorphTarget, FExecuteAction::CreateSP(this, &SMorphTargetManager::MirrorSelectedMorphTargets), FCanExecuteAction::CreateSP(this, &SMorphTargetManager::CanMirror))
424 Вызывает CommandList->MapAction( Commands.FlipSelectedMorphTarget, FExecuteAction::CreateSP(this, &SMorphTargetManager::FlipSelectedMorphTargets), FCanExecuteAction::CreateSP(this, &SMorphTargetManager::CanFlip))
429 Вызывает CommandList->MapAction( Commands.MergeSelectedMorphTargets, FExecuteAction::CreateSP(this, &SMorphTargetManager::MergeSelectedMorphTargets), FCanExecuteAction::CreateSP(this, &SMorphTargetManager::CanMerge))
434 Вызывает CommandList->MapAction( Commands.ApplyCurrentWeightToMorphTarget, FExecuteAction::CreateSP(this, &SMorphTargetManager::ApplyCurrentWeightToSelectedMorphTarget), FCanExecuteAction::CreateSP(this, &SMorphTargetManager::CanApplyCurrentWeight))
439 Вызывает CommandList->MapAction( Commands.ToggleSelectedMorphTargetWeight, FExecuteAction::CreateSP(this, &SMorphTargetManager::ToggleSelectedMorphTargetsWeight), FCanExecuteAction::CreateSP(this, &SMorphTargetManager::CanToggleSelectedMorphTargetsWeight))
444 Вызывает CommandList->MapAction( Commands.ConfigureMorphTargetNamingConvention, FExecuteAction::CreateSP(this, &SMorphTargetManager::OpenConfigureNamingConventionDialog))
448 Вызывает CommandList->MapAction( Commands.GenerateFlippedMorphTargets, FExecuteAction::CreateSP(this, &SMorphTargetManager::GenerateFlippedMorphTargetsForSelection), FCanExecuteAction::CreateSP(this, &SMorphTargetManager::CanGenerateFlippedMorphTargets))
```

<a id="sym-97066"></a>

## SMorphTargetManager::RefreshList

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 454 · function

```
void SMorphTargetManager::RefreshList()
```

AST · строки 454–525

```
456 Объявляет — using namespace MorphTargetManagerLocal;
458 Вызывает List.Reset()
460 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
461 Если (!DataSource)
463   Вызывает ListView->RequestListRefresh()
464   Завершает вызов без значения
467 Объявляет — FText FilterText = GetFilterText();
469 Объявляет — const TArray<FName> MorphTargets = DataSource->GetMorphTargets();
471 Перебор — for (const FName& MorphTarget : MorphTargets)
473   Объявляет — bool bAddToList = true;
474   Если (!bDisableFilter && !FilterText.IsEmpty())
476     Объявляет — FRegexPattern Pattern(FilterText.ToString(), ERegexPatternFlags::CaseInsensitive);
477     Объявляет — FRegexMatcher Matcher(Pattern, MorphTarget.ToString());
479     Объявляет — const bool bMatches = Matcher.FindNext();
480     Записывает в bAddToList значение bInvertFilter ? !bMatches : bMatches
483   Если (bAddToList)
485     Объявляет — TSharedPtr<FMorphTargetInfo> Info = MakeShared<FMorphTargetInfo>();
486     Записывает в Info->Name значение MorphTarget
487     Записывает в Info->Weight значение DataSource->GetMorphTargetWeight(MorphTarget)
488     Вызывает List.Add(Info)
492 Если (SortMode == ESortMode::Alphabetical)
494   Вызывает List.Sort([](const FMorphTargetInfoPtr& A, const FMorphTargetInfoPtr& B) { return A->Name.Compare(B->Name) < 0; })
500 Вызывает ListView->RequestListRefresh()
502 Если (!Pending.ToSelect.IsEmpty())
504   Вызывает SelectMorphTargets(Pending.ToSelect.Array())
505   Вызывает Pending.ToSelect.Reset()
508 Если (!Pending.ToScrollTo.IsNone())
510   Если (const FMorphTargetInfoPtr* Info = List.FindByPredicate( [&](const FMorphTargetInfoPtr& Item){ return Item->Name == Pending.ToScrollTo; }))
513     Вызывает ListView->RequestScrollIntoView(*Info)
515   Записывает в Pending.ToScrollTo значение NAME_None
520 Если (!Pending.ToRename.IsNone() && !List.ContainsByPredicate( [&](const FMorphTargetInfoPtr& Item){ return Item->Name == Pending.ToRename; }))
523   Записывает в Pending.ToRename значение NAME_None
```

<a id="sym-97067"></a>

## SMorphTargetManager::RefreshList::__anon525b047d0602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 495 · function

```
SMorphTargetManager::RefreshList::__anon525b047d0602(const FMorphTargetInfoPtr& A, const FMorphTargetInfoPtr& B)
```

Лямбда AST · строки 495–497

```
494 Захват лямбды — []
496 Возвращает A->Name.Compare(B->Name) < 0
```

<a id="sym-97068"></a>

## SMorphTargetManager::RefreshList::__anon525b047d0702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 511 · function

```
SMorphTargetManager::RefreshList::__anon525b047d0702(const FMorphTargetInfoPtr& Item)
```

Лямбда AST · строки 511–511

```
511 Захват лямбды — [&]
511 Возвращает Item->Name == Pending.ToScrollTo
```

<a id="sym-97069"></a>

## SMorphTargetManager::RefreshList::__anon525b047d0802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 521 · function

```
SMorphTargetManager::RefreshList::__anon525b047d0802(const FMorphTargetInfoPtr& Item)
```

Лямбда AST · строки 521–521

```
521 Захват лямбды — [&]
521 Возвращает Item->Name == Pending.ToRename
```

<a id="sym-97070"></a>

## SMorphTargetManager::SelectMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 527 · function

```
void SMorphTargetManager::SelectMorphTargets(const TArray<FName> & MorphTargets)
```

AST · строки 527–550

```
529 Вызывает ListView->ClearSelection()
531 Объявляет — FMorphTargetInfoPtr First = nullptr;
532 Перебор — for (const FName& Name : MorphTargets)
534   Объявляет — FMorphTargetInfoPtr* Info = List.FindByPredicate([&](const FMorphTargetInfoPtr& InInfo) { return InInfo->Name == Name; });
539   Если (Info)
541     Вызывает ListView->SetItemSelection(*Info, true)
542     Если (!First)
544       Записывает в First значение *Info
549 Вызывает ListView->RequestNavigateToItem(First)
```

<a id="sym-97071"></a>

## SMorphTargetManager::SelectMorphTargets::__anon525b047d0902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 535 · function

```
SMorphTargetManager::SelectMorphTargets::__anon525b047d0902(const FMorphTargetInfoPtr& InInfo)
```

Лямбда AST · строки 535–537

```
534 Захват лямбды — [&]
536 Возвращает InInfo->Name == Name
```

<a id="sym-97072"></a>

## SMorphTargetManager::CreateNewMenuWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 552 · function

```
TSharedRef<SWidget> SMorphTargetManager::CreateNewMenuWidget()
```

AST · строки 552–565

```
554 Объявляет — const FSkeletalMeshModelingToolsCommands& Commands = FSkeletalMeshModelingToolsCommands::Get();
556 Объявляет — static constexpr bool bCloseAfterSelection = true;
557 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, CommandList);
559 Вызывает MenuBuilder.BeginSection("NewMorphTarget", LOCTEXT("AddNewMorphTargetOperations", "Morph Targets"))
560 Вызывает MenuBuilder.AddMenuEntry(Commands.NewMorphTarget)
561 Вызывает MenuBuilder.AddMenuEntry(Commands.AddMissingMorphTargetsFromSkeletalMesh)
562 Вызывает MenuBuilder.EndSection()
564 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-97073"></a>

## SMorphTargetManager::CreateSortMenuWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 567 · function

```
TSharedRef<SWidget> SMorphTargetManager::CreateSortMenuWidget()
```

AST · строки 567–599

```
569 Объявляет — static constexpr bool bCloseAfterSelection = true;
570 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
572 Вызывает MenuBuilder.BeginSection("MorphTargetSort", LOCTEXT("MorphTargetSort", "Sort By"))
574 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MorphTargetSortCustom", "Custom"), {}, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMorphTargetManager::SetSortMode, ESortMode::Custom), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMorphTargetManager::IsSortMode, ESortMode::Custom)), NAME_None, EUserInterfaceActionType::RadioButton)
585 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MorphTargetSortAlphabetical", "Alphabetical"), LOCTEXT("MorphTargetSortAlphabeticalToolTip", "Sort by morph target name"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMorphTargetManager::SetSortMode, ESortMode::Alphabetical), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMorphTargetManager::IsSortMode, ESortMode::Alphabetical)), NAME_None, EUserInterfaceActionType::RadioButton)
596 Вызывает MenuBuilder.EndSection()
598 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-97074"></a>

## SMorphTargetManager::SetSortMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 601 · function

```
void SMorphTargetManager::SetSortMode(ESortMode NewMode)
```

AST · строки 601–609

```
603 Если (SortMode == NewMode)
605   Завершает вызов без значения
607 Записывает в SortMode значение NewMode
608 Вызывает RefreshList()
```

<a id="sym-97075"></a>

## SMorphTargetManager::CreateFilterOptionsMenuWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 611 · function

```
TSharedRef<SWidget> SMorphTargetManager::CreateFilterOptionsMenuWidget()
```

AST · строки 611–643

```
613 Объявляет — static constexpr bool bCloseAfterSelection = true;
614 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
616 Вызывает MenuBuilder.BeginSection("MorphTargetFilterOptions", LOCTEXT("MorphTargetFilterOptions", "Filter"))
618 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MorphTargetInvertFilter", "Invert Filtering"), LOCTEXT("MorphTargetInvertFilterToolTip", "When enabled, hide morph targets that match the filter text instead of showing them"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMorphTargetManager::ToggleInvertFilter), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMorphTargetManager::IsInvertFilterEnabled)), NAME_None, EUserInterfaceActionType::Check)
629 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MorphTargetDisableFilter", "Disable Filtering"), LOCTEXT("MorphTargetDisableFilterToolTip", "When enabled, ignore the filter text and show every morph target. Lets you keep the text in place while peeking at the full list."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMorphTargetManager::ToggleDisableFilter), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMorphTargetManager::IsDisableFilterEnabled)), NAME_None, EUserInterfaceActionType::Check)
640 Вызывает MenuBuilder.EndSection()
642 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-97076"></a>

## SMorphTargetManager::ToggleInvertFilter

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 645 · function

```
void SMorphTargetManager::ToggleInvertFilter()
```

AST · строки 645–649

```
647 Записывает в bInvertFilter значение !bInvertFilter
648 Вызывает RefreshList()
```

<a id="sym-97077"></a>

## SMorphTargetManager::ToggleDisableFilter

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 651 · function

```
void SMorphTargetManager::ToggleDisableFilter()
```

AST · строки 651–655

```
653 Записывает в bDisableFilter значение !bDisableFilter
654 Вызывает RefreshList()
```

<a id="sym-97078"></a>

## SMorphTargetManager::OnFilterTextChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 657 · function

```
void SMorphTargetManager::OnFilterTextChanged(const FText & Text)
```

Передаёт управление RefreshList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 657–662

```
661 Вызывает RefreshList()
```

<a id="sym-97079"></a>

## SMorphTargetManager::GetFilterText

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 664 · function

```
FText SMorphTargetManager::GetFilterText() const
```

Возвращает результат NameFilterBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает NameFilterBox->GetText()
```

<a id="sym-97080"></a>

## SMorphTargetManager::GetHighlightText

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 669 · function

```
FText SMorphTargetManager::GetHighlightText(FText InName) const
```

AST · строки 669–688

```
671 Объявляет — FText FilterText = GetFilterText();
672 Если (!bDisableFilter && !FilterText.IsEmpty())
674   Объявляет — FRegexPattern Pattern(FilterText.ToString(), ERegexPatternFlags::CaseInsensitive);
675   Объявляет — FString Name = InName.ToString();
676   Объявляет — FRegexMatcher Matcher(Pattern, Name);
677   Если (Matcher.FindNext())
679     Объявляет — const int Begin = Matcher.GetMatchBeginning();
680     Объявляет — const int End = Matcher.GetMatchEnding();
681     Объявляет — const int MatchSize = End - Begin;
682     Объявляет — FString Highlight = Name.Mid(Begin, MatchSize);
683     Возвращает FText::FromString(Highlight)
687 Возвращает {}
```

<a id="sym-97081"></a>

## SMorphTargetManager::OnGetContextMenuContent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 690 · function

```
TSharedPtr<SWidget> SMorphTargetManager::OnGetContextMenuContent()
```

AST · строки 690–715

```
692 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
693 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, CommandList);
695 Вызывает MenuBuilder.BeginSection("MorphTargetManagerAction", LOCTEXT( "MorphsAction", "Selected Item Actions" ) )
697 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
698 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
699 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
700 Вызывает MenuBuilder.AddMenuEntry(FSkeletalMeshModelingToolsCommands::Get().MirrorSelectedMorphTarget)
701 Вызывает MenuBuilder.AddMenuEntry(FSkeletalMeshModelingToolsCommands::Get().FlipSelectedMorphTarget)
702 Вызывает MenuBuilder.AddMenuEntry(FSkeletalMeshModelingToolsCommands::Get().MergeSelectedMorphTargets)
703 Вызывает MenuBuilder.AddMenuEntry(FSkeletalMeshModelingToolsCommands::Get().ApplyCurrentWeightToMorphTarget)
704 Вызывает MenuBuilder.AddMenuEntry(FSkeletalMeshModelingToolsCommands::Get().ToggleSelectedMorphTargetWeight)
706 Вызывает MenuBuilder.EndSection()
708 Вызывает MenuBuilder.BeginSection("MorphTargetAdvanced", LOCTEXT("MorphsAdvanced", "Advanced"))
710 Вызывает MenuBuilder.AddMenuEntry(FSkeletalMeshModelingToolsCommands::Get().ConfigureMorphTargetNamingConvention)
711 Вызывает MenuBuilder.AddMenuEntry(FSkeletalMeshModelingToolsCommands::Get().GenerateFlippedMorphTargets)
713 Вызывает MenuBuilder.EndSection()
714 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-97082"></a>

## SMorphTargetManager::OnItemScrolledIntoView

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 717 · function

```
void SMorphTargetManager::OnItemScrolledIntoView(FMorphTargetInfoPtr InItem,const TSharedPtr<ITableRow> & InTableRow)
```

AST · строки 717–730

```
719 Если (Pending.ToRename.IsNone() || !InItem.IsValid() || InItem->Name != Pending.ToRename)
721   Завершает вызов без значения
723 Записывает в Pending.ToRename значение NAME_None
725 Если (InItem->EditableText.IsValid())
727   Записывает в InItem->bIsRenaming значение true
728   Вызывает InItem->EditableText->EnterEditingMode()
```

<a id="sym-97083"></a>

## SMorphTargetManager::SetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 732 · function

```
void SMorphTargetManager::SetMorphTargetWeight(FName MorphTarget,float Weight)
```

AST · строки 732–741

```
734 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
735 Если (!DataSource)
737   Завершает вызов без значения
739 Объявляет — FScopedTransaction Transaction(LOCTEXT("OverrideMorphTargetWeight", "Override Morph Target Weight"));
740 Вызывает DataSource->SetMorphTargetWeight(MorphTarget, Weight)
```

<a id="sym-97084"></a>

## SMorphTargetManager::GetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 743 · function

```
float SMorphTargetManager::GetMorphTargetWeight(FName MorphTarget)
```

AST · строки 743–751

```
745 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
746 Если (!DataSource)
748   Возвращает 0.0f
750 Возвращает DataSource->GetMorphTargetWeight(MorphTarget)
```

<a id="sym-97085"></a>

## SMorphTargetManager::SetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 753 · function

```
void SMorphTargetManager::SetMorphTargetAutoFill(FName MorphTarget,bool bAutoFill,float PreviousOverrideWeight)
```

AST · строки 753–763

```
755 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
756 Если (!DataSource)
758   Завершает вызов без значения
760 Объявляет — FText Title = bAutoFill ? LOCTEXT("ClearOverride", "Clear Morph Target Override") : LOCTEXT("OverrideMorphTargetWeight", "Override Morph Target Weight");
761 Объявляет — FScopedTransaction Transaction(Title);
762 Вызывает DataSource->SetMorphTargetAutoFill(MorphTarget, bAutoFill, PreviousOverrideWeight)
```

<a id="sym-97086"></a>

## SMorphTargetManager::GetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 765 · function

```
bool SMorphTargetManager::GetMorphTargetAutoFill(FName MorphTarget)
```

AST · строки 765–773

```
767 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
768 Если (!DataSource)
770   Возвращает false
772 Возвращает DataSource->GetMorphTargetAutoFill(MorphTarget)
```

<a id="sym-97087"></a>

## SMorphTargetManager::SetEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 775 · function

```
void SMorphTargetManager::SetEditingMorphTarget(FName MorphTarget)
```

AST · строки 775–785

```
777 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
778 Если (!DataSource)
780   Завершает вызов без значения
782 Объявляет — FText Title = MorphTarget != NAME_None ? LOCTEXT("EnabledMorphTargetEditing", "Enable Morph Target for editing") : LOCTEXT("DisabledMorphTargetEditing", "Disabled Morph Target For Editing");
783 Объявляет — FScopedTransaction Transaction(Title);
784 Вызывает DataSource->SetEditingMorphTarget(MorphTarget)
```

<a id="sym-97088"></a>

## SMorphTargetManager::IsEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 787 · function

```
bool SMorphTargetManager::IsEditingMorphTarget(FName MorphTarget)
```

AST · строки 787–795

```
789 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
790 Если (!DataSource)
792   Возвращает false
794 Возвращает DataSource->GetEditingMorphTarget() == MorphTarget
```

<a id="sym-97089"></a>

## SMorphTargetManager::AddMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 797 · function

```
void SMorphTargetManager::AddMorphTarget()
```

AST · строки 797–809

```
799 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
800 Если (!DataSource)
802   Завершает вызов без значения
804 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddMorphTarget", "Add Morph Target"));
805 Объявляет — const FName NewMorphTarget = DataSource->AddMorphTarget(TEXT("NewMorphTarget"));
806 Записывает в Pending.ToSelect значение { NewMorphTarget }
807 Записывает в Pending.ToScrollTo значение NewMorphTarget
808 Записывает в Pending.ToRename значение NewMorphTarget
```

<a id="sym-97090"></a>

## SMorphTargetManager::OpenAddMissingMorphTargetsDialog

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 811 · function

```
void SMorphTargetManager::OpenAddMissingMorphTargetsDialog()
```

AST · строки 811–897

```
813 Объявляет — TStrongObjectPtr<UMorphTargetManagerAddMissingMorphsSetting> Settings(NewObject<UMorphTargetManagerAddMissingMorphsSetting>());
815 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("AddMissingMorphTargetsTitle", "Add Empty Morph Targets From Template")) .ClientSize(FVector2D(440.f, 200.f)) .SupportsMaximize(false) .SupportsMinimize(false);
821 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
822 Объявляет — FDetailsViewArgs DetailsViewArgs;
823 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
824 Записывает в DetailsViewArgs.bShowOptions значение false
825 Записывает в DetailsViewArgs.bAllowSearch значение false
826 Объявляет — const TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
827 Вызывает DetailsView->SetObject(Settings.Get())
829 Объявляет — bool bConfirmed = false;
830 Объявляет — TWeakPtr<SWindow> WeakWindow = Window;
831 Вызывает Window->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(4.f) [ DetailsView ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(3.f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .Text(LOCTEXT("AddMissingOK", "OK")) .OnClicked_Lambda([WeakWindow, &bConfirmed]() { bConfirmed = true; if (TSharedPtr<SWindow> Pinned = WeakWindow.Pin()) { Pinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("AddMissingCancel", "Cancel")) .OnClicked_Lambda([WeakWindow]() { if (TSharedPtr<SWindow> Pinned = WeakWindow.Pin()) { Pinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] ])
884 Вызывает FSlateApplication::Get().AddModalWindow(Window, AsShared())
886 Если (!bConfirmed)
888   Завершает вызов без значения
890 Объявляет — USkeletalMesh* Source = Settings->SourceSkeletalMesh;
891 Если (!Source)
893   Завершает вызов без значения
896 Вызывает AddMissingMorphTargetsFromSkeletalMesh(Source)
```

<a id="sym-97091"></a>

## SMorphTargetManager::OpenAddMissingMorphTargetsDialog::__anon525b047d0a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 857 · function

```
SMorphTargetManager::OpenAddMissingMorphTargetsDialog::__anon525b047d0a02()
```

Лямбда AST · строки 857–864

```
856 Захват лямбды — [WeakWindow, &bConfirmed]
858 Записывает в bConfirmed значение true
859 Если (TSharedPtr<SWindow> Pinned = WeakWindow.Pin())
861   Вызывает Pinned->RequestDestroyWindow()
863 Возвращает FReply::Handled()
```

<a id="sym-97092"></a>

## SMorphTargetManager::OpenAddMissingMorphTargetsDialog::__anon525b047d0b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 874 · function

```
SMorphTargetManager::OpenAddMissingMorphTargetsDialog::__anon525b047d0b02()
```

Лямбда AST · строки 874–880

```
873 Захват лямбды — [WeakWindow]
875 Если (TSharedPtr<SWindow> Pinned = WeakWindow.Pin())
877   Вызывает Pinned->RequestDestroyWindow()
879 Возвращает FReply::Handled()
```

<a id="sym-97093"></a>

## SMorphTargetManager::AddMissingMorphTargetsFromSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 899 · function

```
void SMorphTargetManager::AddMissingMorphTargetsFromSkeletalMesh(USkeletalMesh * SourceMesh)
```

AST · строки 899–931

```
901 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
902 Если (!DataSource || !SourceMesh)
904   Завершает вызов без значения
907 Объявляет — const TArray<TObjectPtr<UMorphTarget>>& SourceMorphs = SourceMesh->GetMorphTargets();
908 Объявляет — TArray<FName> SourceNames;
909 Вызывает SourceNames.Reserve(SourceMorphs.Num())
910 Перебор — for (const TObjectPtr<UMorphTarget>& Morph : SourceMorphs)
912   Если (Morph)
914     Вызывает SourceNames.Add(Morph->GetFName())
917 Если (SourceNames.IsEmpty())
919   Завершает вызов без значения
922 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddMissingMorphTargets", "Add Empty Morph Targets From Template"));
923 Объявляет — const TArray<FName> Created = DataSource->AddMorphTargetsIfMissing(SourceNames);
924 Если (Created.IsEmpty())
926   Завершает вызов без значения
929 Записывает в Pending.ToSelect значение TSet<FName>(Created)
930 Записывает в Pending.ToScrollTo значение Created[0]
```

<a id="sym-97094"></a>

## SMorphTargetManager::OnDoubleClickMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 933 · function

```
void SMorphTargetManager::OnDoubleClickMorphTarget(FMorphTargetInfoPtr Item)
```

AST · строки 933–943

```
935 Если (!Item.IsValid())
937   Завершает вызов без значения
940 Объявляет — const float CurrentWeight = GetMorphTargetWeight(Item->Name);
941 Объявляет — const float NewWeight = (CurrentWeight != 1.0f) ? 1.0f : 0.0f;
942 Вызывает SetMorphTargetWeight(Item->Name, NewWeight)
```

<a id="sym-97095"></a>

## SMorphTargetManager::RenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 945 · function

```
FName SMorphTargetManager::RenameMorphTarget(FName InOldName,FName InNewName)
```

AST · строки 945–957

```
947 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
948 Если (!DataSource)
950   Возвращает InOldName
952 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameMorphTarget", "Rename Morph Target"));
953 Объявляет — FName NewName = DataSource->RenameMorphTarget(InOldName, InNewName);
954 Записывает в Pending.ToSelect значение { NewName }
956 Возвращает NewName
```

<a id="sym-97096"></a>

## SMorphTargetManager::RenameSelectedMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 959 · function

```
void SMorphTargetManager::RenameSelectedMorphTarget()
```

AST · строки 959–964

```
961 Объявляет — TArray<FMorphTargetInfoPtr> Items = ListView->GetSelectedItems();
962 Записывает в Items[0]->bIsRenaming значение true
963 Вызывает Items[0]->EditableText->EnterEditingMode()
```

<a id="sym-97097"></a>

## SMorphTargetManager::CanRename

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 966 · function

```
bool SMorphTargetManager::CanRename()
```

AST · строки 966–969

```
968 Возвращает ListView->GetSelectedItems().Num() == 1
```

<a id="sym-97098"></a>

## SMorphTargetManager::RemoveSelectedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 971 · function

```
void SMorphTargetManager::RemoveSelectedMorphTargets()
```

AST · строки 971–990

```
973 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
974 Если (!DataSource)
976   Завершает вызов без значения
979 Объявляет — TArray<FMorphTargetInfoPtr> Items = ListView->GetSelectedItems();
981 Объявляет — TArray<FName> Names;
982 Перебор — for (const FMorphTargetInfoPtr& Item : Items)
984   Вызывает Names.Add(Item->Name)
987 Объявляет — FText Title = Names.Num() > 1 ? LOCTEXT("RemoveMorph", "Remove Morph Targets") : LOCTEXT("RemoveMorphs", "Remove Morph Targets");
988 Объявляет — FScopedTransaction Transaction(Title);
989 Вызывает DataSource->RemoveMorphTargets(Names)
```

<a id="sym-97099"></a>

## SMorphTargetManager::CanRemove

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 992 · function

```
bool SMorphTargetManager::CanRemove()
```

AST · строки 992–995

```
994 Возвращает ListView->GetSelectedItems().Num() > 0
```

<a id="sym-97100"></a>

## SMorphTargetManager::DuplicateSelectedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 997 · function

```
void SMorphTargetManager::DuplicateSelectedMorphTargets()
```

AST · строки 997–1021

```
999 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
1000 Если (!DataSource)
1002   Завершает вызов без значения
1005 Объявляет — TArray<FMorphTargetInfoPtr> Items = ListView->GetSelectedItems();
1007 Объявляет — TArray<FName> Names;
1008 Перебор — for (const FMorphTargetInfoPtr& Item : Items)
1010   Вызывает Names.Add(Item->Name)
1013 Объявляет — FText Title = Names.Num() > 1 ? LOCTEXT("DuplicateMorphTargets", "Duplicate Morph Targets") : LOCTEXT("DuplicateMorphTarget", "Duplicate Morph Target");
1014 Объявляет — FScopedTransaction Transaction(Title);
1015 Объявляет — const TArray<FName> Duplicated = DataSource->DuplicateMorphTargets(Names);
1016 Записывает в Pending.ToSelect значение TSet<FName>(Duplicated)
1017 Если (!Duplicated.IsEmpty())
1019   Записывает в Pending.ToScrollTo значение Duplicated[0]
```

<a id="sym-97101"></a>

## SMorphTargetManager::CanDuplicate

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1023 · function

```
bool SMorphTargetManager::CanDuplicate()
```

AST · строки 1023–1026

```
1025 Возвращает ListView->GetSelectedItems().Num() > 0
```

<a id="sym-97102"></a>

## SMorphTargetManager::MirrorSelectedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1028 · function

```
void SMorphTargetManager::MirrorSelectedMorphTargets()
```

AST · строки 1028–1055

```
1030 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
1031 Если (!DataSource)
1033   Завершает вызов без значения
1036 Объявляет — TArray<FMorphTargetInfoPtr> Items = ListView->GetSelectedItems();
1037 Если (Items.IsEmpty())
1039   Завершает вызов без значения
1042 Объявляет — TArray<FName> Names;
1043 Вызывает Names.Reserve(Items.Num())
1044 Перебор — for (const FMorphTargetInfoPtr& Item : Items)
1046   Вызывает Names.Add(Item->Name)
1049 Объявляет — FText Title = Names.Num() > 1 ? LOCTEXT("MirrorMorphTargetsTransaction", "Mirror Morph Targets") : FText::Format(LOCTEXT("MirrorMorphTransaction", "Mirror {0}"), FText::FromName(Names[0]));
1052 Объявляет — FScopedTransaction Transaction(Title);
1054 Вызывает DataSource->MirrorMorphTargets(Names)
```

<a id="sym-97103"></a>

## SMorphTargetManager::CanMirror

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1057 · function

```
bool SMorphTargetManager::CanMirror()
```

AST · строки 1057–1060

```
1059 Возвращает ListView->GetSelectedItems().Num() >= 1
```

<a id="sym-97104"></a>

## SMorphTargetManager::FlipSelectedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1062 · function

```
void SMorphTargetManager::FlipSelectedMorphTargets()
```

AST · строки 1062–1089

```
1064 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
1065 Если (!DataSource)
1067   Завершает вызов без значения
1070 Объявляет — TArray<FMorphTargetInfoPtr> Items = ListView->GetSelectedItems();
1071 Если (Items.IsEmpty())
1073   Завершает вызов без значения
1076 Объявляет — TArray<FName> Names;
1077 Вызывает Names.Reserve(Items.Num())
1078 Перебор — for (const FMorphTargetInfoPtr& Item : Items)
1080   Вызывает Names.Add(Item->Name)
1083 Объявляет — FText Title = Names.Num() > 1 ? LOCTEXT("FlipMorphTargetsTransaction", "Flip Morph Targets") : FText::Format(LOCTEXT("FlipMorphTransaction", "Flip {0}"), FText::FromName(Names[0]));
1086 Объявляет — FScopedTransaction Transaction(Title);
1088 Вызывает DataSource->FlipMorphTargets(Names)
```

<a id="sym-97105"></a>

## SMorphTargetManager::CanFlip

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1091 · function

```
bool SMorphTargetManager::CanFlip()
```

AST · строки 1091–1094

```
1093 Возвращает ListView->GetSelectedItems().Num() >= 1
```

<a id="sym-97106"></a>

## SMorphTargetManager::MergeSelectedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1096 · function

```
void SMorphTargetManager::MergeSelectedMorphTargets()
```

AST · строки 1096–1127

```
1098 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
1099 Если (!DataSource)
1101   Завершает вызов без значения
1104 Объявляет — TArray<FMorphTargetInfoPtr> Items = ListView->GetSelectedItems();
1105 Если (Items.Num() < 2)
1107   Завершает вызов без значения
1110 Объявляет — TArray<FName> Names;
1111 Вызывает Names.Reserve(Items.Num())
1112 Перебор — for (const FMorphTargetInfoPtr& Item : Items)
1114   Вызывает Names.Add(Item->Name)
1117 Объявляет — FScopedTransaction Transaction(LOCTEXT("MergeMorphTargets", "Merge Morph Targets"));
1118 Объявляет — const FName MergedName = DataSource->MergeMorphTargets(Names);
1119 Если (MergedName.IsNone())
1121   Завершает вызов без значения
1124 Записывает в Pending.ToSelect значение { MergedName }
1125 Записывает в Pending.ToScrollTo значение MergedName
1126 Записывает в Pending.ToRename значение MergedName
```

<a id="sym-97107"></a>

## SMorphTargetManager::CanMerge

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1129 · function

```
bool SMorphTargetManager::CanMerge()
```

AST · строки 1129–1132

```
1131 Возвращает ListView->GetSelectedItems().Num() >= 2
```

<a id="sym-97108"></a>

## SMorphTargetManager::ApplyCurrentWeightToSelectedMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1134 · function

```
void SMorphTargetManager::ApplyCurrentWeightToSelectedMorphTarget()
```

AST · строки 1134–1150

```
1136 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
1137 Если (!DataSource)
1139   Завершает вызов без значения
1142 Объявляет — TArray<FMorphTargetInfoPtr> Items = ListView->GetSelectedItems();
1143 Вызывает check(Items.Num() == 1)
1145 Объявляет — FName MorphTargetName = Items[0]->Name;
1146 Объявляет — FText Title = FText::Format(LOCTEXT("ApplyCurrentWeightMorphTransaction", "Apply Current Weight to {0}"), FText::FromName(MorphTargetName));
1147 Объявляет — FScopedTransaction Transaction(Title);
1149 Вызывает DataSource->ApplyCurrentWeightToMorphTarget(MorphTargetName)
```

<a id="sym-97109"></a>

## SMorphTargetManager::CanApplyCurrentWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1152 · function

```
bool SMorphTargetManager::CanApplyCurrentWeight()
```

AST · строки 1152–1155

```
1154 Возвращает ListView->GetSelectedItems().Num() == 1
```

<a id="sym-97110"></a>

## SMorphTargetManager::ToggleSelectedMorphTargetsWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1157 · function

```
void SMorphTargetManager::ToggleSelectedMorphTargetsWeight()
```

AST · строки 1157–1169

```
1159 Объявляет — const TArray<FMorphTargetInfoPtr> Selected = ListView->GetSelectedItems();
1160 Перебор — for (const FMorphTargetInfoPtr& Item : Selected)
1162   Если (Item.IsValid())
1164     Объявляет — const float CurrentWeight = GetMorphTargetWeight(Item->Name);
1165     Объявляет — const float NewWeight = (CurrentWeight != 1.0f) ? 1.0f : 0.0f;
1166     Вызывает SetMorphTargetWeight(Item->Name, NewWeight)
```

<a id="sym-97111"></a>

## SMorphTargetManager::CanToggleSelectedMorphTargetsWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1171 · function

```
bool SMorphTargetManager::CanToggleSelectedMorphTargetsWeight()
```

AST · строки 1171–1174

```
1173 Возвращает ListView->GetSelectedItems().Num() > 0
```

<a id="sym-97112"></a>

## MorphTargetManagerLocal::SplitPattern

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1180 · function

```
bool MorphTargetManagerLocal::SplitPattern(const FString & Pattern,FString & OutPrefix,FString & OutSuffix)
```

AST · строки 1180–1193

```
1182 Объявляет — int32 First = INDEX_NONE;
1183 Объявляет — int32 Last = INDEX_NONE;
1184 Вызывает Pattern.FindChar(TEXT('*'), First)
1185 Вызывает Pattern.FindLastChar(TEXT('*'), Last)
1186 Если (First == INDEX_NONE || First != Last)
1188   Возвращает false
1190 Записывает в OutPrefix значение Pattern.Left(First)
1191 Записывает в OutSuffix значение Pattern.Mid(First + 1)
1192 Возвращает true
```

<a id="sym-97113"></a>

## MorphTargetManagerLocal::ExtractStem

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1199 · function

```
bool MorphTargetManagerLocal::ExtractStem(const FString & Name,const FString & Prefix,const FString & Suffix,FString & OutStem)
```

AST · строки 1199–1215

```
1201 Если (Name.Len() < Prefix.Len() + Suffix.Len())
1203   Возвращает false
1205 Если (!Prefix.IsEmpty() && !Name.StartsWith(Prefix, ESearchCase::CaseSensitive))
1207   Возвращает false
1209 Если (!Suffix.IsEmpty() && !Name.EndsWith(Suffix, ESearchCase::CaseSensitive))
1211   Возвращает false
1213 Записывает в OutStem значение Name.Mid(Prefix.Len(), Name.Len() - Prefix.Len() - Suffix.Len())
1214 Возвращает true
```

<a id="sym-97114"></a>

## SMorphTargetManager::OpenConfigureNamingConventionDialog

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1218 · function

```
void SMorphTargetManager::OpenConfigureNamingConventionDialog()
```

AST · строки 1218–1261

```
1220 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("ConfigureNamingConventionTitle", "Configure Naming Convention")) .ClientSize(FVector2D(420.f, 180.f)) .SupportsMaximize(false) .SupportsMinimize(false);
1226 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1227 Объявляет — FDetailsViewArgs DetailsViewArgs;
1228 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
1229 Записывает в DetailsViewArgs.bShowOptions значение false
1230 Записывает в DetailsViewArgs.bAllowSearch значение false
1231 Объявляет — const TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
1232 Вызывает DetailsView->SetObject(GetMutableDefault<UMorphTargetNamingConventionSettings>())
1234 Объявляет — TWeakPtr<SWindow> WeakWindow = Window;
1235 Вызывает Window->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(4.f) [ DetailsView ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(8.f) [ SNew(SButton) .Text(LOCTEXT("CloseConfigureNamingConvention", "Close")) .OnClicked_Lambda([WeakWindow]() { if (TSharedPtr<SWindow> Pinned = WeakWindow.Pin()) { Pinned->RequestDestroyWindow(); } return FReply::Handled(); }) ])
1260 Вызывает FSlateApplication::Get().AddModalWindow(Window, AsShared())
```

<a id="sym-97115"></a>

## SMorphTargetManager::OpenConfigureNamingConventionDialog::__anon525b047d0c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1251 · function

```
SMorphTargetManager::OpenConfigureNamingConventionDialog::__anon525b047d0c02()
```

Лямбда AST · строки 1251–1257

```
1250 Захват лямбды — [WeakWindow]
1252 Если (TSharedPtr<SWindow> Pinned = WeakWindow.Pin())
1254   Вызывает Pinned->RequestDestroyWindow()
1256 Возвращает FReply::Handled()
```

<a id="sym-97116"></a>

## SMorphTargetManager::GenerateFlippedMorphTargetsForSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1263 · function

```
void SMorphTargetManager::GenerateFlippedMorphTargetsForSelection()
```

AST · строки 1263–1312

```
1265 Объявляет — using namespace MorphTargetManagerLocal;
1267 Объявляет — IMorphTargetManagerDataSource* DataSource = WeakDataSource.Get();
1268 Если (!DataSource)
1270   Завершает вызов без значения
1273 Объявляет — const UMorphTargetNamingConventionSettings* Settings = GetDefault<UMorphTargetNamingConventionSettings>();
1274 Объявляет — FString LeftPrefix, LeftSuffix, RightPrefix, RightSuffix;
1275 Если (!SplitPattern(Settings->LeftPattern, LeftPrefix, LeftSuffix))
1277   Завершает вызов без значения
1279 Если (!SplitPattern(Settings->RightPattern, RightPrefix, RightSuffix))
1281   Завершает вызов без значения
1284 Объявляет — TArray<TPair<FName, FName>> Pairs;
1285 Перебор — for (const FMorphTargetInfoPtr& Item : ListView->GetSelectedItems())
1287   Объявляет — FString Stem;
1288   Если (!ExtractStem(Item->Name.ToString(), LeftPrefix, LeftSuffix, Stem))
1290     Переходит к следующей итерации — continue;
1292   Объявляет — const FName RightName(*(RightPrefix + Stem + RightSuffix));
1293   Вызывает Pairs.Add({Item->Name, RightName})
1296 Если (Pairs.IsEmpty())
1298   Завершает вызов без значения
1301 Объявляет — FScopedTransaction Transaction(LOCTEXT("GenerateFlippedMorphTargets", "Generate Flipped Morph Targets"));
1302 Вызывает DataSource->GenerateFlippedMorphTargets(Pairs)
1304 Объявляет — TSet<FName> RightNames;
1305 Вызывает RightNames.Reserve(Pairs.Num())
1306 Перебор — for (const TPair<FName, FName>& Pair : Pairs)
1308   Вызывает RightNames.Add(Pair.Value)
1310 Записывает в Pending.ToSelect значение MoveTemp(RightNames)
1311 Записывает в Pending.ToScrollTo значение Pairs[0].Value
```

<a id="sym-97117"></a>

## SMorphTargetManager::CanGenerateFlippedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1314 · function

```
bool SMorphTargetManager::CanGenerateFlippedMorphTargets()
```

AST · строки 1314–1340

```
1316 Объявляет — using namespace MorphTargetManagerLocal;
1318 Объявляет — const UMorphTargetNamingConventionSettings* Settings = GetDefault<UMorphTargetNamingConventionSettings>();
1319 Объявляет — FString LeftPrefix, LeftSuffix;
1320 Если (!SplitPattern(Settings->LeftPattern, LeftPrefix, LeftSuffix))
1322   Возвращает false
1325 Объявляет — FString IgnoredRightPrefix, IgnoredRightSuffix;
1326 Если (!SplitPattern(Settings->RightPattern, IgnoredRightPrefix, IgnoredRightSuffix))
1328   Возвращает false
1331 Перебор — for (const FMorphTargetInfoPtr& Item : ListView->GetSelectedItems())
1333   Объявляет — FString Stem;
1334   Если (ExtractStem(Item->Name.ToString(), LeftPrefix, LeftSuffix, Stem))
1336     Возвращает true
1339 Возвращает false
```

<a id="sym-97118"></a>

## SMorphTargetManager::GenerateMorphTargetRow

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.cpp, строка 1343 · function

```
TSharedRef<class ITableRow> SMorphTargetManager::GenerateMorphTargetRow(FMorphTargetInfoPtr MorphTargetItem,const TSharedRef<STableViewBase> & TableViewBase)
```

AST · строки 1343–1354

```
1347 Объявляет — TSharedPtr<SMorphTargetManagerListRow> Row = SNew(SMorphTargetManagerListRow, TableViewBase) .Item( MorphTargetItem ) .Manager(this) .ListView(ListView.Get());
1353 Возвращает Row.ToSharedRef()
```

<a id="sym-97119"></a>

## SMorphTargetManager::SLATE_BEGIN_ARGS

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 55 · function

```
SMorphTargetManager::SLATE_BEGIN_ARGS(SMorphTargetManager)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-97120"></a>

## SMorphTargetManager::SLATE_ARGUMENT

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 56 · prototype

```
SMorphTargetManager::SLATE_ARGUMENT(TWeakInterfacePtr<IMorphTargetManagerDataSource>,DataSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-97121"></a>

## SMorphTargetManager::~SMorphTargetManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 65 · prototype

```
SMorphTargetManager::~SMorphTargetManager()
```

[Разбор связанной реализации](symbols-0098.md#sym-97063)

Комментарий исходника

```
Destructor - resets the morph targets
```

<a id="sym-97122"></a>

## SMorphTargetManager::OnKeyDown

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 67 · prototype

```
FReply SMorphTargetManager::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0098.md#sym-97064)

<a id="sym-97123"></a>

## SMorphTargetManager::BindCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 68 · prototype

```
void SMorphTargetManager::BindCommands()
```

[Разбор связанной реализации](symbols-0098.md#sym-97065)

<a id="sym-97124"></a>

## SMorphTargetManager::RefreshList

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 69 · prototype

```
void SMorphTargetManager::RefreshList()
```

[Разбор связанной реализации](symbols-0098.md#sym-97066)

<a id="sym-97125"></a>

## SMorphTargetManager::SelectMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 70 · prototype

```
void SMorphTargetManager::SelectMorphTargets(const TArray<FName> & MorphTargets)
```

[Разбор связанной реализации](symbols-0098.md#sym-97070)

<a id="sym-97126"></a>

## SMorphTargetManager::CreateNewMenuWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 72 · prototype

```
TSharedRef<SWidget> SMorphTargetManager::CreateNewMenuWidget()
```

[Разбор связанной реализации](symbols-0098.md#sym-97072)

<a id="sym-97127"></a>

## SMorphTargetManager::CreateSortMenuWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 73 · prototype

```
TSharedRef<SWidget> SMorphTargetManager::CreateSortMenuWidget()
```

[Разбор связанной реализации](symbols-0098.md#sym-97073)

<a id="sym-97128"></a>

## SMorphTargetManager::SetSortMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 74 · prototype

```
void SMorphTargetManager::SetSortMode(ESortMode NewMode)
```

[Разбор связанной реализации](symbols-0098.md#sym-97074)

<a id="sym-97129"></a>

## SMorphTargetManager::IsSortMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 75 · function

```
bool SMorphTargetManager::IsSortMode(ESortMode Mode) const
```

Результат определяет оператор == для левого операнда SortMode и правого операнда Mode.

AST · строки 75–75

```
75 Возвращает SortMode == Mode
```

<a id="sym-97130"></a>

## SMorphTargetManager::CreateFilterOptionsMenuWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 76 · prototype

```
TSharedRef<SWidget> SMorphTargetManager::CreateFilterOptionsMenuWidget()
```

[Разбор связанной реализации](symbols-0098.md#sym-97075)

<a id="sym-97131"></a>

## SMorphTargetManager::ToggleInvertFilter

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 77 · prototype

```
void SMorphTargetManager::ToggleInvertFilter()
```

[Разбор связанной реализации](symbols-0098.md#sym-97076)

<a id="sym-97132"></a>

## SMorphTargetManager::IsInvertFilterEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 78 · function

```
bool SMorphTargetManager::IsInvertFilterEnabled() const
```

AST · строки 78–78

```
78 Возвращает bInvertFilter
```

<a id="sym-97133"></a>

## SMorphTargetManager::ToggleDisableFilter

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 79 · prototype

```
void SMorphTargetManager::ToggleDisableFilter()
```

[Разбор связанной реализации](symbols-0098.md#sym-97077)

<a id="sym-97134"></a>

## SMorphTargetManager::IsDisableFilterEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 80 · function

```
bool SMorphTargetManager::IsDisableFilterEnabled() const
```

AST · строки 80–80

```
80 Возвращает bDisableFilter
```

<a id="sym-97135"></a>

## SMorphTargetManager::OnFilterTextChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 81 · prototype

```
void SMorphTargetManager::OnFilterTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0098.md#sym-97078)

<a id="sym-97136"></a>

## SMorphTargetManager::GetFilterText

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 82 · prototype

```
FText SMorphTargetManager::GetFilterText() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97079)

<a id="sym-97137"></a>

## SMorphTargetManager::GetHighlightText

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 83 · prototype

```
FText SMorphTargetManager::GetHighlightText(FText InName) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97080)

<a id="sym-97138"></a>

## SMorphTargetManager::GenerateMorphTargetRow

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 85 · prototype

```
TSharedRef<class ITableRow> SMorphTargetManager::GenerateMorphTargetRow(FMorphTargetInfoPtr MorphTargetItem,const TSharedRef<STableViewBase> & TableViewBase)
```

[Разбор связанной реализации](symbols-0098.md#sym-97118)

<a id="sym-97139"></a>

## SMorphTargetManager::OnGetContextMenuContent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 86 · prototype

```
TSharedPtr<SWidget> SMorphTargetManager::OnGetContextMenuContent()
```

[Разбор связанной реализации](symbols-0098.md#sym-97081)

<a id="sym-97140"></a>

## SMorphTargetManager::OnItemScrolledIntoView

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 87 · prototype

```
void SMorphTargetManager::OnItemScrolledIntoView(FMorphTargetInfoPtr InItem,const TSharedPtr<ITableRow> & InTableRow)
```

[Разбор связанной реализации](symbols-0098.md#sym-97082)

<a id="sym-97141"></a>

## SMorphTargetManager::SetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 89 · prototype

```
void SMorphTargetManager::SetMorphTargetWeight(FName MorphTarget,float Weight)
```

[Разбор связанной реализации](symbols-0098.md#sym-97083)

<a id="sym-97142"></a>

## SMorphTargetManager::GetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 90 · prototype

```
float SMorphTargetManager::GetMorphTargetWeight(FName MorphTarget)
```

[Разбор связанной реализации](symbols-0098.md#sym-97084)

<a id="sym-97143"></a>

## SMorphTargetManager::SetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 91 · prototype

```
void SMorphTargetManager::SetMorphTargetAutoFill(FName MorphTarget,bool bAutoFill,float PreviousOverrideWeight)
```

[Разбор связанной реализации](symbols-0098.md#sym-97085)

<a id="sym-97144"></a>

## SMorphTargetManager::GetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 92 · prototype

```
bool SMorphTargetManager::GetMorphTargetAutoFill(FName MorphTarget)
```

[Разбор связанной реализации](symbols-0098.md#sym-97086)

<a id="sym-97145"></a>

## SMorphTargetManager::SetEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 93 · prototype

```
void SMorphTargetManager::SetEditingMorphTarget(FName MorphTarget)
```

[Разбор связанной реализации](symbols-0098.md#sym-97087)

<a id="sym-97146"></a>

## SMorphTargetManager::IsEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 94 · prototype

```
bool SMorphTargetManager::IsEditingMorphTarget(FName MorphTarget)
```

[Разбор связанной реализации](symbols-0098.md#sym-97088)

<a id="sym-97147"></a>

## SMorphTargetManager::AddMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 96 · prototype

```
void SMorphTargetManager::AddMorphTarget()
```

[Разбор связанной реализации](symbols-0098.md#sym-97089)

<a id="sym-97148"></a>

## SMorphTargetManager::OpenAddMissingMorphTargetsDialog

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 97 · prototype

```
void SMorphTargetManager::OpenAddMissingMorphTargetsDialog()
```

[Разбор связанной реализации](symbols-0098.md#sym-97090)

<a id="sym-97149"></a>

## SMorphTargetManager::AddMissingMorphTargetsFromSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 98 · prototype

```
void SMorphTargetManager::AddMissingMorphTargetsFromSkeletalMesh(USkeletalMesh * SourceMesh)
```

[Разбор связанной реализации](symbols-0098.md#sym-97093)

<a id="sym-97150"></a>

## SMorphTargetManager::RenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 99 · prototype

```
FName SMorphTargetManager::RenameMorphTarget(FName InOldName,FName InNewName)
```

[Разбор связанной реализации](symbols-0098.md#sym-97095)

<a id="sym-97151"></a>

## SMorphTargetManager::OnDoubleClickMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 100 · prototype

```
void SMorphTargetManager::OnDoubleClickMorphTarget(FMorphTargetInfoPtr Item)
```

[Разбор связанной реализации](symbols-0098.md#sym-97094)

<a id="sym-97152"></a>

## SMorphTargetManager::RenameSelectedMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 102 · prototype

```
void SMorphTargetManager::RenameSelectedMorphTarget()
```

[Разбор связанной реализации](symbols-0098.md#sym-97096)

<a id="sym-97153"></a>

## SMorphTargetManager::CanRename

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 103 · prototype

```
bool SMorphTargetManager::CanRename()
```

[Разбор связанной реализации](symbols-0098.md#sym-97097)

<a id="sym-97154"></a>

## SMorphTargetManager::RemoveSelectedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 104 · prototype

```
void SMorphTargetManager::RemoveSelectedMorphTargets()
```

[Разбор связанной реализации](symbols-0098.md#sym-97098)

<a id="sym-97155"></a>

## SMorphTargetManager::CanRemove

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 105 · prototype

```
bool SMorphTargetManager::CanRemove()
```

[Разбор связанной реализации](symbols-0098.md#sym-97099)

<a id="sym-97156"></a>

## SMorphTargetManager::DuplicateSelectedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 106 · prototype

```
void SMorphTargetManager::DuplicateSelectedMorphTargets()
```

[Разбор связанной реализации](symbols-0098.md#sym-97100)

<a id="sym-97157"></a>

## SMorphTargetManager::CanDuplicate

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 107 · prototype

```
bool SMorphTargetManager::CanDuplicate()
```

[Разбор связанной реализации](symbols-0098.md#sym-97101)

<a id="sym-97158"></a>

## SMorphTargetManager::MirrorSelectedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 108 · prototype

```
void SMorphTargetManager::MirrorSelectedMorphTargets()
```

[Разбор связанной реализации](symbols-0098.md#sym-97102)

<a id="sym-97159"></a>

## SMorphTargetManager::CanMirror

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 109 · prototype

```
bool SMorphTargetManager::CanMirror()
```

[Разбор связанной реализации](symbols-0098.md#sym-97103)

<a id="sym-97160"></a>

## SMorphTargetManager::FlipSelectedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 110 · prototype

```
void SMorphTargetManager::FlipSelectedMorphTargets()
```

[Разбор связанной реализации](symbols-0098.md#sym-97104)

<a id="sym-97161"></a>

## SMorphTargetManager::CanFlip

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 111 · prototype

```
bool SMorphTargetManager::CanFlip()
```

[Разбор связанной реализации](symbols-0098.md#sym-97105)

<a id="sym-97162"></a>

## SMorphTargetManager::MergeSelectedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 112 · prototype

```
void SMorphTargetManager::MergeSelectedMorphTargets()
```

[Разбор связанной реализации](symbols-0098.md#sym-97106)

<a id="sym-97163"></a>

## SMorphTargetManager::CanMerge

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 113 · prototype

```
bool SMorphTargetManager::CanMerge()
```

[Разбор связанной реализации](symbols-0098.md#sym-97107)

<a id="sym-97164"></a>

## SMorphTargetManager::ApplyCurrentWeightToSelectedMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 114 · prototype

```
void SMorphTargetManager::ApplyCurrentWeightToSelectedMorphTarget()
```

[Разбор связанной реализации](symbols-0098.md#sym-97108)

<a id="sym-97165"></a>

## SMorphTargetManager::CanApplyCurrentWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 115 · prototype

```
bool SMorphTargetManager::CanApplyCurrentWeight()
```

[Разбор связанной реализации](symbols-0098.md#sym-97109)

<a id="sym-97166"></a>

## SMorphTargetManager::ToggleSelectedMorphTargetsWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 116 · prototype

```
void SMorphTargetManager::ToggleSelectedMorphTargetsWeight()
```

[Разбор связанной реализации](symbols-0098.md#sym-97110)

<a id="sym-97167"></a>

## SMorphTargetManager::CanToggleSelectedMorphTargetsWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 117 · prototype

```
bool SMorphTargetManager::CanToggleSelectedMorphTargetsWeight()
```

[Разбор связанной реализации](symbols-0098.md#sym-97111)

<a id="sym-97168"></a>

## SMorphTargetManager::OpenConfigureNamingConventionDialog

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 118 · prototype

```
void SMorphTargetManager::OpenConfigureNamingConventionDialog()
```

[Разбор связанной реализации](symbols-0098.md#sym-97114)

<a id="sym-97169"></a>

## SMorphTargetManager::GenerateFlippedMorphTargetsForSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 119 · prototype

```
void SMorphTargetManager::GenerateFlippedMorphTargetsForSelection()
```

[Разбор связанной реализации](symbols-0098.md#sym-97116)

<a id="sym-97170"></a>

## SMorphTargetManager::CanGenerateFlippedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SMorphTargetManager.h, строка 120 · prototype

```
bool SMorphTargetManager::CanGenerateFlippedMorphTargets()
```

[Разбор связанной реализации](symbols-0098.md#sym-97117)

<a id="sym-97171"></a>

## SkeletalMeshEditingCacheSelector::Private::RemapSelectionToPreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 31 · function

```
FGeometrySelection SkeletalMeshEditingCacheSelector::Private::RemapSelectionToPreviewMesh(const FGeometrySelection & EditingSelection,const FDynamicSubmesh3 * SubmeshMapping,const FGroupTopology * PreviewGroupTopology=nullptr,ERemapSelectionMode RemapMode=ERemapSelectionMode::IncludeSoftSelection)
```

AST · строки 31–149

```
37 Если (!SubmeshMapping)
39   Возвращает EditingSelection
42 Объявляет — FGeometrySelection PreviewSelection;
43 Записывает в PreviewSelection.ElementType значение EditingSelection.ElementType
44 Записывает в PreviewSelection.TopologyType значение EditingSelection.TopologyType
45 Вызывает PreviewSelection.Selection.Reserve(EditingSelection.Selection.Num())
47 Перебор — for (uint64 EncodedID : EditingSelection.Selection)
49   Объявляет — FGeoSelectionID SelID(EncodedID);
50   Объявляет — FGeoSelectionID PreviewSelID;
51   Объявляет — bool bValid = false;
53   Если (EditingSelection.TopologyType == EGeometryTopologyType::Triangle)
55     Выбор ветви — switch (EditingSelection.ElementType)
57       Ветка EGeometryElementType::Face
59         Объявляет — int32 PreviewTID = SubmeshMapping->MapTriangleToSubmesh(static_cast<int32>(SelID.GeometryID));
60         Если (PreviewTID != FDynamicMesh3::InvalidID)
60           Записывает в PreviewSelID значение FGeoSelectionID::MeshTriangle(PreviewTID)
60           Записывает в bValid значение true
61         Выходит из ближайшего цикла или switch — break;
63       Ветка EGeometryElementType::Edge
65         Объявляет — FMeshTriEdgeID TriEdge(SelID.GeometryID);
66         Объявляет — int32 PreviewTID = SubmeshMapping->MapTriangleToSubmesh(static_cast<int32>(TriEdge.TriangleID));
67         Если (PreviewTID != FDynamicMesh3::InvalidID)
67           Записывает в PreviewSelID значение FGeoSelectionID::MeshEdge(FMeshTriEdgeID(PreviewTID, TriEdge.TriEdgeIndex))
67           Записывает в bValid значение true
68         Выходит из ближайшего цикла или switch — break;
70       Ветка EGeometryElementType::Vertex
72         Объявляет — int32 PreviewVID = SubmeshMapping->MapVertexToSubmesh(static_cast<int32>(SelID.GeometryID));
73         Если (PreviewVID != FDynamicMesh3::InvalidID)
73           Записывает в PreviewSelID значение FGeoSelectionID::MeshVertex(PreviewVID)
73           Записывает в bValid значение true
74         Выходит из ближайшего цикла или switch — break;
78   Иначе
78     Если (EditingSelection.TopologyType == EGeometryTopologyType::Polygroup)
80       Выбор ветви — switch (EditingSelection.ElementType)
82         Ветка EGeometryElementType::Face
84           Объявляет — int32 PreviewTID = SubmeshMapping->MapTriangleToSubmesh(static_cast<int32>(SelID.GeometryID));
85           Объявляет — int32 PreviewGID = SubmeshMapping->MapGroupToSubmesh(static_cast<int32>(SelID.TopologyID));
86           Если (PreviewTID != FDynamicMesh3::InvalidID && PreviewGID != FDynamicMesh3::InvalidID)
88             Записывает в PreviewSelID значение FGeoSelectionID::GroupFace(PreviewTID, PreviewGID)
89             Записывает в bValid значение true
91           Выходит из ближайшего цикла или switch — break;
93         Ветка EGeometryElementType::Edge
95           Если (PreviewGroupTopology)
97             Объявляет — FMeshTriEdgeID EditingTriEdge(SelID.GeometryID);
98             Объявляет — const FDynamicMesh3* BaseMesh = SubmeshMapping->GetBaseMesh();
99             Объявляет — int32 EditingEdgeID = BaseMesh->GetTriEdge(EditingTriEdge.TriangleID, EditingTriEdge.TriEdgeIndex);
100             Объявляет — int32 PreviewEdgeID = SubmeshMapping->MapEdgeToSubmesh(EditingEdgeID);
101             Если (PreviewEdgeID != FDynamicMesh3::InvalidID)
103               Объявляет — int32 PreviewGroupEdgeID = PreviewGroupTopology->FindGroupEdgeID(PreviewEdgeID);
104               Объявляет — FMeshTriEdgeID PreviewTriEdge = SubmeshMapping->GetSubmesh().GetTriEdgeIDFromEdgeID(PreviewEdgeID);
105               Если (PreviewGroupEdgeID >= 0 && PreviewTriEdge.TriangleID != FDynamicMesh3::InvalidID)
107                 Записывает в PreviewSelID значение FGeoSelectionID(PreviewTriEdge.Encoded(), PreviewGroupEdgeID)
108                 Записывает в bValid значение true
112           Выходит из ближайшего цикла или switch — break;
114         Ветка EGeometryElementType::Vertex
116           Объявляет — int32 PreviewVID = SubmeshMapping->MapVertexToSubmesh(static_cast<int32>(SelID.GeometryID));
117           Если (PreviewVID != FDynamicMesh3::InvalidID)
120             Записывает в PreviewSelID значение FGeoSelectionID(static_cast<uint32>(PreviewVID), 0)
121             Записывает в bValid значение true
123           Выходит из ближайшего цикла или switch — break;
128   Если (bValid)
130     Вызывает PreviewSelection.Selection.Add(PreviewSelID.Encoded())
134 Если (RemapMode == ERemapSelectionMode::IncludeSoftSelection)
136   Вызывает PreviewSelection.SoftSelectedVertices.Reserve(EditingSelection.SoftSelectedVertices.Num())
137   Перебор — for (const TPair<uint64, double>& Pair : EditingSelection.SoftSelectedVertices)
139     Объявляет — const int32 EditingVID = static_cast<int32>(FGeoSelectionID(Pair.Key).GeometryID);
140     Объявляет — const int32 PreviewVID = SubmeshMapping->MapVertexToSubmesh(EditingVID);
141     Если (PreviewVID != FDynamicMesh3::InvalidID)
143       Вызывает PreviewSelection.SoftSelectedVertices.Add(FGeoSelectionID::MeshVertex(PreviewVID).Encoded(), Pair.Value)
148 Возвращает PreviewSelection
```

<a id="sym-97172"></a>

## SkeletalMeshEditingCacheSelector::Private::RemapPreviewIDToEditingMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 156 · function

```
FGeoSelectionID SkeletalMeshEditingCacheSelector::Private::RemapPreviewIDToEditingMesh(FGeoSelectionID PreviewID,EGeometryTopologyType TopologyType,EGeometryElementType ElementType,const FDynamicSubmesh3 * SubmeshMapping,UDynamicMesh * PreviewMesh,UDynamicMesh * InEditingMesh,const FGroupTopology * EditingTopology)
```

AST · строки 156–218

```
165 Если (TopologyType == EGeometryTopologyType::Triangle)
167   Если (ElementType == EGeometryElementType::Face)
169     Объявляет — int32 EditingTID = SubmeshMapping->MapTriangleToBaseMesh(static_cast<int32>(PreviewID.GeometryID));
170     Возвращает FGeoSelectionID::MeshTriangle(EditingTID)
172   Иначе
172     Если (ElementType == EGeometryElementType::Edge)
174       Объявляет — FMeshTriEdgeID PreviewTriEdge(PreviewID.GeometryID);
175       Объявляет — int32 EditingTID = SubmeshMapping->MapTriangleToBaseMesh(static_cast<int32>(PreviewTriEdge.TriangleID));
176       Возвращает FGeoSelectionID::MeshEdge(FMeshTriEdgeID(EditingTID, PreviewTriEdge.TriEdgeIndex))
178     Иначе
178       Если (ElementType == EGeometryElementType::Vertex)
180         Объявляет — int32 EditingVID = SubmeshMapping->MapVertexToBaseMesh(static_cast<int32>(PreviewID.GeometryID));
181         Возвращает FGeoSelectionID::MeshVertex(EditingVID)
184 Иначе
184   Если (TopologyType == EGeometryTopologyType::Polygroup)
186     Если (ElementType == EGeometryElementType::Face)
188       Объявляет — int32 EditingTID = SubmeshMapping->MapTriangleToBaseMesh(static_cast<int32>(PreviewID.GeometryID));
189       Объявляет — int32 EditingGroupID = SubmeshMapping->MapGroupToBaseMesh(static_cast<int32>(PreviewID.TopologyID));
190       Возвращает FGeoSelectionID(static_cast<uint32>(EditingTID), static_cast<uint32>(EditingGroupID))
192     Иначе
192       Если (ElementType == EGeometryElementType::Edge)
194         Объявляет — FMeshTriEdgeID PreviewTriEdge(PreviewID.GeometryID);
195         Объявляет — int32 PreviewEdgeID = -1;
196         Вызывает PreviewMesh->ProcessMesh([&](const FDynamicMesh3& Mesh) { PreviewEdgeID = Mesh.IsTriangle(PreviewTriEdge.TriangleID) ? Mesh.GetTriEdge(PreviewTriEdge.TriangleID, PreviewTriEdge.TriEdgeIndex) : IndexConstants::InvalidID; })
201         Объявляет — int32 EditingEID = SubmeshMapping->MapEdgeToBaseMesh(PreviewEdgeID);
202         Если (EditingEID != FDynamicMesh3::InvalidID && EditingTopology)
204           Объявляет — int32 EditingGroupEdgeID = EditingTopology->FindGroupEdgeID(EditingEID);
205           Объявляет — FMeshTriEdgeID EditingTriEdgeID;
206           Вызывает InEditingMesh->ProcessMesh([&](const FDynamicMesh3& Mesh) { EditingTriEdgeID = Mesh.GetTriEdgeIDFromEdgeID(EditingEID); })
207           Возвращает FGeoSelectionID(EditingTriEdgeID.Encoded(), static_cast<uint32>(EditingGroupEdgeID))
210       Иначе
210         Если (ElementType == EGeometryElementType::Vertex)
212           Объявляет — int32 EditingVID = SubmeshMapping->MapVertexToBaseMesh(static_cast<int32>(PreviewID.GeometryID));
213           Объявляет — int32 EditingCornerID = EditingTopology ? EditingTopology->GetCornerIDFromVertexID(EditingVID) : 0;
214           Возвращает FGeoSelectionID(static_cast<uint32>(EditingVID), static_cast<uint32>(EditingCornerID))
217 Возвращает PreviewID
```

<a id="sym-97173"></a>

## SkeletalMeshEditingCacheSelector::Private::RemapPreviewIDToEditingMesh::__anonfa6188fb0102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 197 · function

```
SkeletalMeshEditingCacheSelector::Private::RemapPreviewIDToEditingMesh::__anonfa6188fb0102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 197–200

```
196 Захват лямбды — [&]
198 Записывает в PreviewEdgeID значение Mesh.IsTriangle(PreviewTriEdge.TriangleID) ? Mesh.GetTriEdge(PreviewTriEdge.TriangleID, PreviewTriEdge.TriEdgeIndex) : IndexConstants::InvalidID
```

<a id="sym-97174"></a>

## SkeletalMeshEditingCacheSelector::Private::RemapPreviewIDToEditingMesh::__anonfa6188fb0202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 206 · function

```
SkeletalMeshEditingCacheSelector::Private::RemapPreviewIDToEditingMesh::__anonfa6188fb0202(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [&]
206 Записывает в EditingTriEdgeID значение Mesh.GetTriEdgeIDFromEdgeID(EditingEID)
```

<a id="sym-97175"></a>

## SkeletalMeshEditingCacheSelector::Private::RemapPreviewIDsToEditingMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 225 · function

```
void SkeletalMeshEditingCacheSelector::Private::RemapPreviewIDsToEditingMesh(TArray<uint64> & Elements,EGeometryTopologyType TopologyType,EGeometryElementType ElementType,const FDynamicSubmesh3 * SubmeshMapping,UDynamicMesh * PreviewMesh,UDynamicMesh * InEditingMesh,const FGroupTopology * EditingTopology)
```

AST · строки 225–239

```
234 Перебор — for (uint64& Encoded : Elements)
236   Записывает в Encoded значение RemapPreviewIDToEditingMesh(FGeoSelectionID(Encoded), TopologyType, ElementType, SubmeshMapping, PreviewMesh, InEditingMesh, EditingTopology).Encoded()
```

<a id="sym-97176"></a>

## FSkeletalMeshEditingCacheSelectionTransformer::BeginTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 250 · function

```
void FSkeletalMeshEditingCacheSelectionTransformer::BeginTransform(const FGeometrySelection & Selection)
```

AST · строки 250–254

```
252 Объявляет — FGeometrySelection PreviewSelection = RemapSelectionToPreviewMesh(Selection, IsolationSubmeshMapping, PreviewGroupTopology);
253 Вызывает FBasicDynamicMeshSelectionTransformer::BeginTransform(PreviewSelection)
```

<a id="sym-97177"></a>

## FSkeletalMeshEditingCachePolygroupTransformer::BeginTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 256 · function

```
void FSkeletalMeshEditingCachePolygroupTransformer::BeginTransform(const FGeometrySelection & Selection)
```

AST · строки 256–260

```
258 Объявляет — FGeometrySelection PreviewSelection = RemapSelectionToPreviewMesh(Selection, IsolationSubmeshMapping, PreviewGroupTopology);
259 Вызывает FDynamicMeshPolygroupTransformer::BeginTransform(PreviewSelection)
```

<a id="sym-97178"></a>

## FSkeletalMeshEditingCacheSelector::~FSkeletalMeshEditingCacheSelector

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 267 · prototype

```
FSkeletalMeshEditingCacheSelector::~FSkeletalMeshEditingCacheSelector()
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-97179"></a>

## FSkeletalMeshEditingCacheSelector::InitializeFromEditingCache

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 269 · function

```
void FSkeletalMeshEditingCacheSelector::InitializeFromEditingCache(FGeometryIdentifier InSourceGeometryIdentifier,USkeletalMeshEditingCache * InEditingCache,TFunction<FName ()> InGetEditingMorphTargetFunc)
```

AST · строки 269–308

```
274 Вызывает check(InEditingCache)
276 Записывает в WeakEditingCache значение InEditingCache
277 Записывает в GetEditingMorphTargetFunc значение MoveTemp(InGetEditingMorphTargetFunc)
280 Объявляет — USkeletalMeshBackedDynamicMeshComponent* EditingMeshComponent = InEditingCache->GetEditingMeshComponent();
281 Записывает в EditingMesh значение EditingMeshComponent->GetDynamicMesh()
282 Записывает в EditingMeshIdentifier значение FGeometryIdentifier::PrimitiveComponent(EditingMeshComponent, FGeometryIdentifier::EObjectType::DynamicMeshComponent)
285 Записывает в EditingMesh_OnMeshChangedHandle значение EditingMesh->OnMeshChanged().AddLambda( [this](UDynamicMesh*, FDynamicMeshChangeInfo) { InvalidateEditingMeshCaches(); })
292 Объявляет — UDynamicMeshComponent* PreviewComponent = CastChecked<UDynamicMeshComponent>(InEditingCache->GetPreviewMeshComponent());
293 Объявляет — TWeakObjectPtr<USkeletalMeshEditingCache> WeakCache = InEditingCache;
294 Вызывает Initialize(InSourceGeometryIdentifier, PreviewComponent->GetDynamicMesh(), [WeakCache]() -> FTransformSRT3d { return WeakCache.IsValid() ? FTransformSRT3d(WeakCache->GetTransform()) : FTransformSRT3d::Identity(); })
301 Записывает в OnIsolationChangedHandle значение InEditingCache->GetOnIsolationChanged().AddRaw(this, &FSkeletalMeshEditingCacheSelector::HandleIsolationChanged)
304 Если (InEditingCache->HasIsolation())
306   Вызывает SetActiveSubmeshMapping(InEditingCache->GetIsolationSubmesh())
```

<a id="sym-97180"></a>

## FSkeletalMeshEditingCacheSelector::InitializeFromEditingCache::__anonfa6188fb0302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 287 · function

```
FSkeletalMeshEditingCacheSelector::InitializeFromEditingCache::__anonfa6188fb0302(UDynamicMesh*, FDynamicMeshChangeInfo)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this]
288 Вызывает InvalidateEditingMeshCaches()
```

<a id="sym-97181"></a>

## FSkeletalMeshEditingCacheSelector::InitializeFromEditingCache::__anonfa6188fb0402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 296 · function

```
FTransformSRT3d FSkeletalMeshEditingCacheSelector::InitializeFromEditingCache::__anonfa6188fb0402()
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — [WeakCache]
297 Возвращает WeakCache.IsValid() ? FTransformSRT3d(WeakCache->GetTransform()) : FTransformSRT3d::Identity()
```

<a id="sym-97182"></a>

## FSkeletalMeshEditingCacheSelector::Shutdown

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 310 · function

```
void FSkeletalMeshEditingCacheSelector::Shutdown()
```

AST · строки 310–329

```
312 Если (USkeletalMeshEditingCache* Cache = WeakEditingCache.Get())
314   Вызывает Cache->GetOnIsolationChanged().Remove(OnIsolationChangedHandle)
315   Вызывает OnIsolationChangedHandle.Reset()
318 Если (EditingMesh.IsValid() && EditingMesh_OnMeshChangedHandle.IsValid())
320   Вызывает EditingMesh->OnMeshChanged().Remove(EditingMesh_OnMeshChangedHandle)
321   Вызывает EditingMesh_OnMeshChangedHandle.Reset()
324 Вызывает EditingGroupTopology.Reset()
325 Записывает в EditingMesh значение nullptr
326 Записывает в ActiveSubmeshMapping значение nullptr
328 Вызывает FBaseDynamicMeshSelector::Shutdown()
```

<a id="sym-97183"></a>

## FSkeletalMeshEditingCacheSelector::SetActiveSubmeshMapping

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 331 · function

```
void FSkeletalMeshEditingCacheSelector::SetActiveSubmeshMapping(const FDynamicSubmesh3 * InSubmeshMapping)
```

Выполняет присваивание ActiveSubmeshMapping из InSubmeshMapping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в ActiveSubmeshMapping значение InSubmeshMapping
```

<a id="sym-97184"></a>

## FSkeletalMeshEditingCacheSelector::InvalidateEditingMeshCaches

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 342 · function

```
void FSkeletalMeshEditingCacheSelector::InvalidateEditingMeshCaches()
```

Передаёт управление EditingGroupTopology.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает EditingGroupTopology.Reset()
```

<a id="sym-97185"></a>

## FSkeletalMeshEditingCacheSelector::GetEditingMeshGroupTopology

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 347 · function

```
const FGroupTopology * FSkeletalMeshEditingCacheSelector::GetEditingMeshGroupTopology()
```

AST · строки 347–354

```
349 Если (!EditingGroupTopology.IsValid() && EditingMesh.IsValid())
351   Записывает в EditingGroupTopology значение MakePimpl<FGroupTopology>(EditingMesh->GetMeshPtr(), true)
353 Возвращает EditingGroupTopology.Get()
```

<a id="sym-97186"></a>

## FSkeletalMeshEditingCacheSelector::InitializeSelectionFromPredicate

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 356 · function

```
void FSkeletalMeshEditingCacheSelector::InitializeSelectionFromPredicate(FGeometrySelection & SelectionInOut,TFunctionRef<bool (FGeoSelectionID)> SelectionIDPredicate,EInitializeSelectionMode InitializeMode,const FGeometrySelection * ReferenceSelection)
```

AST · строки 356–400

```
362 Если (!ActiveSubmeshMapping)
364   Вызывает FBaseDynamicMeshSelector::InitializeSelectionFromPredicate(SelectionInOut, SelectionIDPredicate, InitializeMode, ReferenceSelection)
365   Завершает вызов без значения
368 Если (InitializeMode != EInitializeSelectionMode::All && !ensure(ReferenceSelection != nullptr))
370   Завершает вызов без значения
373 Объявляет — const FGroupTopology* PreviewTopology = FBaseDynamicMeshSelector::GetGroupTopology();
374 Объявляет — const FGroupTopology* EditingTopology = GetEditingMeshGroupTopology();
376 Объявляет — FGeometrySelection PreviewReference;
377 Объявляет — const FGeometrySelection* PreviewRefPtr = nullptr;
378 Если (ReferenceSelection)
380   Записывает в PreviewReference значение RemapSelectionToPreviewMesh(*ReferenceSelection, ActiveSubmeshMapping, PreviewTopology, ERemapSelectionMode::SelectionOnly)
381   Записывает в PreviewRefPtr значение &PreviewReference
385 Объявляет — auto WrappedPredicate = [&](FGeoSelectionID PreviewID) -> bool { FGeoSelectionID EditingID = RemapPreviewIDToEditingMesh(PreviewID, SelectionInOut.TopologyType, SelectionInOut.ElementType, ActiveSubmeshMapping, TargetMesh.Get(), EditingMesh.Get(), EditingTopology); return SelectionIDPredicate(EditingID); };
392 Объявляет — FGeometrySelection PreviewOut;
393 Вызывает PreviewOut.InitializeTypes(SelectionInOut.ElementType, SelectionInOut.TopologyType)
394 Вызывает FBaseDynamicMeshSelector::InitializeSelectionFromPredicate(PreviewOut, WrappedPredicate, InitializeMode, PreviewRefPtr)
396 Объявляет — TArray<uint64> EditingIDs = PreviewOut.Selection.Array();
397 Вызывает RemapPreviewIDsToEditingMesh(EditingIDs, SelectionInOut.TopologyType, SelectionInOut.ElementType, ActiveSubmeshMapping, TargetMesh.Get(), EditingMesh.Get(), EditingTopology)
399 Вызывает SelectionInOut.Selection.Append(EditingIDs)
```

<a id="sym-97187"></a>

## FSkeletalMeshEditingCacheSelector::InitializeSelectionFromPredicate::__anonfa6188fb0502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 386 · function

```
bool FSkeletalMeshEditingCacheSelector::InitializeSelectionFromPredicate::__anonfa6188fb0502(FGeoSelectionID PreviewID)
```

Лямбда AST · строки 386–390

```
385 Захват лямбды — [&]
387 Объявляет — FGeoSelectionID EditingID = RemapPreviewIDToEditingMesh(PreviewID, SelectionInOut.TopologyType, SelectionInOut.ElementType, ActiveSubmeshMapping, TargetMesh.Get(), EditingMesh.Get(), EditingTopology);
389 Возвращает SelectionIDPredicate(EditingID)
```

<a id="sym-97188"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionFromSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 402 · function

```
void FSkeletalMeshEditingCacheSelector::UpdateSelectionFromSelection(const FGeometrySelection & FromSelection,bool bAllowConversion,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionDelta * SelectionDelta)
```

AST · строки 402–440

```
409 Если (IsLockable() && IsLocked())
411   Завершает вызов без значения
414 Если (!ActiveSubmeshMapping)
416   Вызывает FBaseDynamicMeshSelector::UpdateSelectionFromSelection(FromSelection, bAllowConversion, SelectionEditor, UpdateConfig, SelectionDelta)
417   Завершает вызов без значения
420 Объявляет — const FGroupTopology* PreviewTopology = FBaseDynamicMeshSelector::GetGroupTopology();
421 Объявляет — const FGroupTopology* EditingTopology = GetEditingMeshGroupTopology();
423 Объявляет — FGeometrySelection PreviewFromSelection = RemapSelectionToPreviewMesh(FromSelection, ActiveSubmeshMapping, PreviewTopology, ERemapSelectionMode::SelectionOnly);
424 Объявляет — FGeometrySelection PreviewCurrentSelection = RemapSelectionToPreviewMesh(SelectionEditor.GetSelection(), ActiveSubmeshMapping, PreviewTopology, ERemapSelectionMode::SelectionOnly);
425 Объявляет — FGeometrySelectionEditor TempEditor;
426 Вызывает TempEditor.Initialize(&PreviewCurrentSelection, SelectionEditor.GetTopologyType() == EGeometryTopologyType::Polygroup)
428 Объявляет — FGeometrySelectionDelta TempDelta;
429 Вызывает FBaseDynamicMeshSelector::UpdateSelectionFromSelection(PreviewFromSelection, bAllowConversion, TempEditor, UpdateConfig, &TempDelta)
431 Если (TempDelta.IsEmpty())
433   Завершает вызов без значения
436 Объявляет — TArray<uint64> EditingSpaceIDs = PreviewCurrentSelection.Selection.Array();
437 Вызывает RemapPreviewIDsToEditingMesh(EditingSpaceIDs, SelectionEditor.GetTopologyType(), SelectionEditor.GetElementType(), ActiveSubmeshMapping, TargetMesh.Get(), EditingMesh.Get(), EditingTopology)
439 Вызывает UpdateSelectionWithNewElements(&SelectionEditor, EGeometrySelectionChangeType::Replace, EditingSpaceIDs, SelectionDelta)
```

<a id="sym-97189"></a>

## FSkeletalMeshEditingCacheSelector::ConvertSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 442 · function

```
bool FSkeletalMeshEditingCacheSelector::ConvertSelection(const FGeometrySelection & FromSelectionIn,FGeometrySelection & ToSelectionOut,const EEnumerateSelectionConversionParams ConversionParams)
```

AST · строки 442–464

```
447 Если (!ActiveSubmeshMapping)
449   Возвращает FBaseDynamicMeshSelector::ConvertSelection(FromSelectionIn, ToSelectionOut, ConversionParams)
452 Объявляет — const FGroupTopology* PreviewTopology = FBaseDynamicMeshSelector::GetGroupTopology();
453 Объявляет — FGeometrySelection PreviewFrom = RemapSelectionToPreviewMesh(FromSelectionIn, ActiveSubmeshMapping, PreviewTopology, ERemapSelectionMode::SelectionOnly);
454 Объявляет — FGeometrySelection PreviewTo;
455 Вызывает PreviewTo.InitializeTypes(ToSelectionOut.ElementType, ToSelectionOut.TopologyType)
457 Объявляет — const bool bResult = FBaseDynamicMeshSelector::ConvertSelection(PreviewFrom, PreviewTo, ConversionParams);
459 Объявляет — TArray<uint64> EditingIDs = PreviewTo.Selection.Array();
460 Вызывает RemapPreviewIDsToEditingMesh(EditingIDs, ToSelectionOut.TopologyType, ToSelectionOut.ElementType, ActiveSubmeshMapping, TargetMesh.Get(), EditingMesh.Get(), GetEditingMeshGroupTopology())
462 Вызывает ToSelectionOut.Selection.Append(EditingIDs)
463 Возвращает bResult
```

<a id="sym-97190"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSoftSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 467 · function

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS void FSkeletalMeshEditingCacheSelector::UpdateSoftSelection(FGeometrySelection & Selection,const FUpdateSoftSelectionConfig & InSoftSelectionConfig)
```

AST · строки 467–493

```
471 Если (!ActiveSubmeshMapping)
474   Вызывает FBaseDynamicMeshSelector::UpdateSoftSelection(Selection, InSoftSelectionConfig)
475   Завершает вызов без значения
479 Объявляет — FGeometrySelection PreviewSelection = RemapSelectionToPreviewMesh(Selection, ActiveSubmeshMapping, FBaseDynamicMeshSelector::GetGroupTopology(), ERemapSelectionMode::SelectionOnly);
480 Вызывает FBaseDynamicMeshSelector::UpdateSoftSelection(PreviewSelection, InSoftSelectionConfig)
483 Вызывает Selection.SoftSelectedVertices.Reset()
484 Перебор — for (const TPair<uint64, double>& Pair : PreviewSelection.SoftSelectedVertices)
486   Объявляет — int32 PreviewVID = static_cast<int32>(FGeoSelectionID(Pair.Key).GeometryID);
487   Объявляет — int32 EditingVID = RemapVertexToEditingMesh(PreviewVID);
488   Если (EditingVID != FDynamicMesh3::InvalidID)
490     Вызывает Selection.SoftSelectedVertices.Add(FGeoSelectionID::MeshVertex(EditingVID).Encoded(), Pair.Value)
```

<a id="sym-97191"></a>

## FSkeletalMeshEditingCacheSelector::AccumulateSelectionElements

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 501 · function

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS void FSkeletalMeshEditingCacheSelector::AccumulateSelectionElements(const FGeometrySelection & Selection,FGeometrySelectionElements & Elements,bool bTransformToWorld,EEnumerateSelectionMapping Flags)
```

AST · строки 501–525

```
507 Если (!ActiveSubmeshMapping)
509   Вызывает FBaseDynamicMeshSelector::AccumulateSelectionElements(Selection, Elements, bTransformToWorld, Flags)
510   Завершает вызов без значения
513 Объявляет — FGeometrySelection PreviewSelection = RemapSelectionToPreviewMesh(Selection, ActiveSubmeshMapping, FBaseDynamicMeshSelector::GetGroupTopology(), ERemapSelectionMode::SelectionOnly);
515 Объявляет — const FTransform UseWorldTransform = GetLocalToWorldTransform();
516 Объявляет — const FTransform* ApplyTransform = bTransformToWorld ? &UseWorldTransform : nullptr;
518 Вызывает ToolSelectionUtil::AccumulateSelectionElements( Elements, PreviewSelection, TargetMesh->GetMeshRef(), PreviewSelection.TopologyType == EGeometryTopologyType::Polygroup ? FBaseDynamicMeshSelector::GetGroupTopology() : nullptr, ApplyTransform, Flags)
```

<a id="sym-97192"></a>

## FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 527 · function

```
void FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds(const FGeometrySelection & Selection,FGeometrySelectionBounds & BoundsInOut,bool bTransformToWorld)
```

AST · строки 527–565

```
532 Если (!ActiveSubmeshMapping)
534   Вызывает FBaseDynamicMeshSelector::AccumulateSelectionBounds(Selection, BoundsInOut, bTransformToWorld)
535   Завершает вызов без значения
538 Объявляет — FGeometrySelection PreviewSelection = RemapSelectionToPreviewMesh(Selection, ActiveSubmeshMapping, FBaseDynamicMeshSelector::GetGroupTopology(), ERemapSelectionMode::SelectionOnly);
540 Объявляет — FTransform UseTransform = bTransformToWorld ? GetLocalToWorldTransform() : FTransform::Identity;
541 Объявляет — FAxisAlignedBox3d TargetWorldBounds = FAxisAlignedBox3d::Empty();
542 Объявляет — int32 ElementCount = 0;
544 Если (PreviewSelection.TopologyType == EGeometryTopologyType::Polygroup)
546   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& SourceMesh) { EnumeratePolygroupSelectionVertices(PreviewSelection, SourceMesh, FBaseDynamicMeshSelector::GetGroupTopology(), UseTransform, [&](uint32 VertexID, const FVector3d& Position) { TargetWorldBounds.Contain(Position); ElementCount++; }); })
552 Иначе
554   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& SourceMesh) { EnumerateTriangleSelectionVertices(PreviewSelection, SourceMesh, &UseTransform, [&](uint32 VertexID, const FVector3d& Position) { TargetWorldBounds.Contain(Position); ElementCount++; }); })
561 Если (ElementCount > 0)
563   Вызывает BoundsInOut.WorldBounds.Contain(TargetWorldBounds)
```

<a id="sym-97193"></a>

## FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds::__anonfa6188fb0602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 547 · function

```
FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds::__anonfa6188fb0602(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 547–550

```
546 Захват лямбды — [&]
548 Вызывает EnumeratePolygroupSelectionVertices(PreviewSelection, SourceMesh, FBaseDynamicMeshSelector::GetGroupTopology(), UseTransform, [&](uint32 VertexID, const FVector3d& Position) { TargetWorldBounds.Contain(Position); ElementCount++; })
```

<a id="sym-97194"></a>

## FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds::__anonfa6188fb0602::__anonfa6188fb0702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 549 · function

```
FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds::__anonfa6188fb0602::__anonfa6188fb0702(uint32 VertexID, const FVector3d& Position)
```

Лямбда AST · строки 549–549

```
549 Захват лямбды — [&]
549 Вызывает TargetWorldBounds.Contain(Position)
549 Операция — ElementCount++
```

<a id="sym-97195"></a>

## FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds::__anonfa6188fb0802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 555 · function

```
FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds::__anonfa6188fb0802(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 555–558

```
554 Захват лямбды — [&]
556 Вызывает EnumerateTriangleSelectionVertices(PreviewSelection, SourceMesh, &UseTransform, [&](uint32 VertexID, const FVector3d& Position) { TargetWorldBounds.Contain(Position); ElementCount++; })
```

<a id="sym-97196"></a>

## FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds::__anonfa6188fb0802::__anonfa6188fb0902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 557 · function

```
FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds::__anonfa6188fb0802::__anonfa6188fb0902(uint32 VertexID, const FVector3d& Position)
```

Лямбда AST · строки 557–557

```
557 Захват лямбды — [&]
557 Вызывает TargetWorldBounds.Contain(Position)
557 Операция — ElementCount++
```

<a id="sym-97197"></a>

## FSkeletalMeshEditingCacheSelector::GetSelectionFrame

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 567 · function

```
void FSkeletalMeshEditingCacheSelector::GetSelectionFrame(const FGeometrySelection & Selection,FFrame3d & SelectionFrame,bool bTransformToWorld)
```

AST · строки 567–602

```
572 Если (!ActiveSubmeshMapping)
574   Вызывает FBaseDynamicMeshSelector::GetSelectionFrame(Selection, SelectionFrame, bTransformToWorld)
575   Завершает вызов без значения
578 Объявляет — FGeometrySelection PreviewSelection = RemapSelectionToPreviewMesh(Selection, ActiveSubmeshMapping, FBaseDynamicMeshSelector::GetGroupTopology(), ERemapSelectionMode::SelectionOnly);
580 Если (PreviewSelection.TopologyType == EGeometryTopologyType::Polygroup)
582   Объявляет — const FGroupTopology* Topology = FBaseDynamicMeshSelector::GetGroupTopology();
583   Объявляет — FGroupTopologySelection TopoSelection;
584   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& SourceMesh) { ConvertPolygroupSelectionToTopologySelection(PreviewSelection, SourceMesh, Topology, TopoSelection); })
588   Записывает в SelectionFrame значение Topology->GetSelectionFrame(TopoSelection)
590 Иначе
592   Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& SourceMesh) { GetTriangleSelectionFrame(PreviewSelection, SourceMesh, SelectionFrame); })
598 Если (bTransformToWorld)
600   Вызывает SelectionFrame.Transform(GetLocalToWorldTransform())
```

<a id="sym-97198"></a>

## FSkeletalMeshEditingCacheSelector::GetSelectionFrame::__anonfa6188fb0a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 585 · function

```
FSkeletalMeshEditingCacheSelector::GetSelectionFrame::__anonfa6188fb0a02(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 585–587

```
584 Захват лямбды — [&]
586 Вызывает ConvertPolygroupSelectionToTopologySelection(PreviewSelection, SourceMesh, Topology, TopoSelection)
```

<a id="sym-97199"></a>

## FSkeletalMeshEditingCacheSelector::GetSelectionFrame::__anonfa6188fb0b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 593 · function

```
FSkeletalMeshEditingCacheSelector::GetSelectionFrame::__anonfa6188fb0b02(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [&]
594 Вызывает GetTriangleSelectionFrame(PreviewSelection, SourceMesh, SelectionFrame)
```

<a id="sym-97200"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 609 · function

```
void FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

AST · строки 609–666

```
615 Если (!ActiveSubmeshMapping)
617   Вызывает FBaseDynamicMeshSelector::UpdateSelectionViaRaycast(RayInfo, SelectionEditor, UpdateConfig, ResultOut)
618   Завершает вызов без значения
621 Если (IsLockable() && IsLocked())
623   Завершает вызов без значения
626 Если (SelectionEditor.GetTopologyType() == EGeometryTopologyType::Triangle)
628   Вызывает UpdateSelectionViaRaycast_MeshTopology(RayInfo, SelectionEditor, UpdateConfig, ResultOut)
629   Завершает вызов без значения
632 Вызывает check(SelectionEditor.GetTopologyType() == EGeometryTopologyType::Polygroup)
634 Если (SelectionEditor.GetElementType() == EGeometryElementType::Edge)
636   Вызывает UpdateSelectionViaRaycast_GroupEdges(RayInfo, SelectionEditor, UpdateConfig, ResultOut)
638 Иначе
641   Объявляет — FGeometrySelection TempSelection = RemapSelectionToPreviewMesh( SelectionEditor.GetSelection(), ActiveSubmeshMapping, FBaseDynamicMeshSelector::GetGroupTopology(), ERemapSelectionMode::SelectionOnly);
643   Объявляет — FGeometrySelectionEditor TempEditor;
644   Вызывает TempEditor.Initialize(&TempSelection, true)
646   Объявляет — FRay3d LocalRay = GetWorldTransformFunc().InverseTransformRay(RayInfo.WorldRay);
647   Объявляет — FGeometrySelectionUpdateResult TempResult;
648   Вызывает UpdateGroupSelectionViaRaycast( GetColliderMesh(), FBaseDynamicMeshSelector::GetGroupTopology(), &TempEditor, LocalRay, UpdateConfig, TempResult)
652   Записывает в ResultOut.bSelectionModified значение TempResult.bSelectionModified
653   Записывает в ResultOut.bSelectionMissed значение TempResult.bSelectionMissed
654   Если (!TempResult.bSelectionMissed)
656     Объявляет — TArray<uint64> EditingSpaceIDs = TempSelection.Selection.Array();
657     Вызывает RemapPreviewIDsToEditingMesh(EditingSpaceIDs, SelectionEditor.GetTopologyType(), SelectionEditor.GetElementType(), ActiveSubmeshMapping, TargetMesh.Get(), EditingMesh.Get(), GetEditingMeshGroupTopology())
661     Вызывает UpdateSelectionWithNewElements( &SelectionEditor, EGeometrySelectionChangeType::Replace, EditingSpaceIDs, &ResultOut.SelectionDelta)
```

<a id="sym-97201"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_MeshTopology

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 668 · function

```
void FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_MeshTopology(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

AST · строки 668–736

```
674 Если (!ActiveSubmeshMapping)
676   Вызывает FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_MeshTopology(RayInfo, SelectionEditor, UpdateConfig, ResultOut)
677   Завершает вызов без значения
682 Объявляет — FGeometrySelection TempSelection = RemapSelectionToPreviewMesh( SelectionEditor.GetSelection(), ActiveSubmeshMapping, FBaseDynamicMeshSelector::GetGroupTopology(), ERemapSelectionMode::SelectionOnly);
684 Объявляет — FGeometrySelectionEditor TempEditor;
685 Вызывает TempEditor.Initialize(&TempSelection, false)
687 Объявляет — FRay3d LocalRay = GetWorldTransformFunc().InverseTransformRay(RayInfo.WorldRay);
688 Объявляет — FGeometrySelectionUpdateResult TempResult;
689 Вызывает UpdateTriangleSelectionViaRaycast(GetColliderMesh(), &TempEditor, LocalRay, UpdateConfig, TempResult)
691 Записывает в ResultOut.bSelectionModified значение TempResult.bSelectionModified
692 Записывает в ResultOut.bSelectionMissed значение TempResult.bSelectionMissed
693 Если (!TempResult.bSelectionMissed)
695   Объявляет — TArray<uint64> EditingSpaceIDs = TempSelection.Selection.Array();
696   Вызывает RemapPreviewIDsToEditingMesh(EditingSpaceIDs, EGeometryTopologyType::Triangle, SelectionEditor.GetElementType(), ActiveSubmeshMapping, TargetMesh.Get(), EditingMesh.Get(), GetEditingMeshGroupTopology())
700   Вызывает UpdateSelectionWithNewElements( &SelectionEditor, EGeometrySelectionChangeType::Replace, EditingSpaceIDs, &ResultOut.SelectionDelta)
706 Если (ResultOut.bSelectionModified && SelectionEditor.GetElementType() == EGeometryElementType::Edge)
708   Объявляет — auto AffectBothTriEdgeIDs = [this, &SelectionEditor, &ResultOut](const EGeometrySelectionChangeType ChangeType) { const TArray<uint64>& DeltaElements = (ChangeType == EGeometrySelectionChangeType::Add ? ResultOut.SelectionDelta.Added : ResultOut.SelectionDelta.Removed); TArray<uint64> ElementsToUpdate; for (const uint64 Element : DeltaElements) { FMeshTriEdgeID TriEdgeID(FGeoSelectionID(Element).GeometryID); EditingMesh->ProcessMesh([TriEdgeID, &ElementsToUpdate](const FDynamicMesh3& SourceMesh) { const int32 EdgeID = SourceMesh.IsTriangle(TriEdgeID.TriangleID) ? SourceMesh.GetTriEdge(TriEdgeID.TriangleID, TriEdgeID.TriEdgeIndex) : IndexConstants::InvalidID; if (SourceMesh.IsEdge(EdgeID)) { SourceMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [TriEdgeID, &ElementsToUpdate](const FMeshTriEdgeID OtherTriEdgeID) { if (OtherTriEdgeID.TriangleID != TriEdgeID.TriangleID) { ElementsToUpdate.Add(OtherTriEdgeID.Encoded()); } }); } }); } UpdateSelectionWithNewElements(&SelectionEditor, ChangeType, ElementsToUpdate, &ResultOut.SelectionDelta); };
733   Вызывает AffectBothTriEdgeIDs(EGeometrySelectionChangeType::Remove)
734   Вызывает AffectBothTriEdgeIDs(EGeometrySelectionChangeType::Add)
```

<a id="sym-97202"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_MeshTopology::__anonfa6188fb0c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 709 · function

```
FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_MeshTopology::__anonfa6188fb0c02(const EGeometrySelectionChangeType ChangeType)
```

Лямбда AST · строки 709–732

```
708 Захват лямбды — [this, &SelectionEditor, &ResultOut]
710 Объявляет — const TArray<uint64>& DeltaElements = (ChangeType == EGeometrySelectionChangeType::Add ? ResultOut.SelectionDelta.Added : ResultOut.SelectionDelta.Removed);
711 Объявляет — TArray<uint64> ElementsToUpdate;
712 Перебор — for (const uint64 Element : DeltaElements)
714   Объявляет — FMeshTriEdgeID TriEdgeID(FGeoSelectionID(Element).GeometryID);
715   Вызывает EditingMesh->ProcessMesh([TriEdgeID, &ElementsToUpdate](const FDynamicMesh3& SourceMesh) { const int32 EdgeID = SourceMesh.IsTriangle(TriEdgeID.TriangleID) ? SourceMesh.GetTriEdge(TriEdgeID.TriangleID, TriEdgeID.TriEdgeIndex) : IndexConstants::InvalidID; if (SourceMesh.IsEdge(EdgeID)) { SourceMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [TriEdgeID, &ElementsToUpdate](const FMeshTriEdgeID OtherTriEdgeID) { if (OtherTriEdgeID.TriangleID != TriEdgeID.TriangleID) { ElementsToUpdate.Add(OtherTriEdgeID.Encoded()); } }); } })
731 Вызывает UpdateSelectionWithNewElements(&SelectionEditor, ChangeType, ElementsToUpdate, &ResultOut.SelectionDelta)
```

<a id="sym-97203"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_MeshTopology::__anonfa6188fb0c02::__anonfa6188fb0d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 716 · function

```
FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_MeshTopology::__anonfa6188fb0c02::__anonfa6188fb0d02(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 716–729

```
715 Захват лямбды — [TriEdgeID, &ElementsToUpdate]
717 Объявляет — const int32 EdgeID = SourceMesh.IsTriangle(TriEdgeID.TriangleID) ? SourceMesh.GetTriEdge(TriEdgeID.TriangleID, TriEdgeID.TriEdgeIndex) : IndexConstants::InvalidID;
718 Если (SourceMesh.IsEdge(EdgeID))
720   Вызывает SourceMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [TriEdgeID, &ElementsToUpdate](const FMeshTriEdgeID OtherTriEdgeID) { if (OtherTriEdgeID.TriangleID != TriEdgeID.TriangleID) { ElementsToUpdate.Add(OtherTriEdgeID.Encoded()); } })
```

<a id="sym-97204"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_MeshTopology::__anonfa6188fb0c02::__anonfa6188fb0d02::__anonfa6188fb0e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 722 · function

```
FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_MeshTopology::__anonfa6188fb0c02::__anonfa6188fb0d02::__anonfa6188fb0e02(const FMeshTriEdgeID OtherTriEdgeID)
```

Лямбда AST · строки 722–727

```
721 Захват лямбды — [TriEdgeID, &ElementsToUpdate]
723 Если (OtherTriEdgeID.TriangleID != TriEdgeID.TriangleID)
725   Вызывает ElementsToUpdate.Add(OtherTriEdgeID.Encoded())
```

<a id="sym-97205"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_GroupEdges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 738 · function

```
void FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_GroupEdges(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

AST · строки 738–773

```
744 Если (!ActiveSubmeshMapping)
746   Вызывает FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges(RayInfo, SelectionEditor, UpdateConfig, ResultOut)
747   Завершает вызов без значения
752 Объявляет — FGeometrySelection TempSelection = RemapSelectionToPreviewMesh( SelectionEditor.GetSelection(), ActiveSubmeshMapping, FBaseDynamicMeshSelector::GetGroupTopology(), ERemapSelectionMode::SelectionOnly);
754 Объявляет — FGeometrySelectionEditor TempEditor;
755 Вызывает TempEditor.Initialize(&TempSelection, true)
757 Объявляет — FGeometrySelectionUpdateResult TempResult;
758 Вызывает FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges(RayInfo, TempEditor, UpdateConfig, TempResult)
760 Записывает в ResultOut.bSelectionModified значение TempResult.bSelectionModified
761 Записывает в ResultOut.bSelectionMissed значение TempResult.bSelectionMissed
762 Если (!TempResult.bSelectionMissed)
764   Объявляет — TArray<uint64> EditingSpaceIDs = TempSelection.Selection.Array();
765   Вызывает RemapPreviewIDsToEditingMesh(EditingSpaceIDs, EGeometryTopologyType::Polygroup, EGeometryElementType::Edge, ActiveSubmeshMapping, TargetMesh.Get(), EditingMesh.Get(), GetEditingMeshGroupTopology())
769   Вызывает UpdateSelectionWithNewElements( &SelectionEditor, EGeometrySelectionChangeType::Replace, EditingSpaceIDs, &ResultOut.SelectionDelta)
```

<a id="sym-97206"></a>

## FSkeletalMeshEditingCacheSelector::GetSelectionPreviewForRaycast

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 775 · function

```
void FSkeletalMeshEditingCacheSelector::GetSelectionPreviewForRaycast(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & PreviewEditor)
```

AST · строки 775–786

```
779 Если (IsLockable() && IsLocked())
781   Завершает вызов без значения
784 Объявляет — FGeometrySelectionUpdateResult UpdateResult;
785 Вызывает UpdateSelectionViaRaycast(RayInfo, PreviewEditor, FGeometrySelectionUpdateConfig(), UpdateResult)
```

<a id="sym-97207"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionViaShape

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 788 · function

```
void FSkeletalMeshEditingCacheSelector::UpdateSelectionViaShape(const FWorldShapeQueryInfo & ShapeInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

AST · строки 788–823

```
794 Если (!ActiveSubmeshMapping)
796   Вызывает FBaseDynamicMeshSelector::UpdateSelectionViaShape(ShapeInfo, SelectionEditor, UpdateConfig, ResultOut)
797   Завершает вызов без значения
802 Объявляет — FGeometrySelection TempSelection = RemapSelectionToPreviewMesh( SelectionEditor.GetSelection(), ActiveSubmeshMapping, FBaseDynamicMeshSelector::GetGroupTopology(), ERemapSelectionMode::SelectionOnly);
804 Объявляет — FGeometrySelectionEditor TempEditor;
805 Вызывает TempEditor.Initialize(&TempSelection, SelectionEditor.GetTopologyType() == EGeometryTopologyType::Polygroup)
807 Объявляет — FGeometrySelectionUpdateResult TempResult;
808 Вызывает FBaseDynamicMeshSelector::UpdateSelectionViaShape(ShapeInfo, TempEditor, UpdateConfig, TempResult)
810 Записывает в ResultOut.bSelectionModified значение TempResult.bSelectionModified
811 Записывает в ResultOut.bSelectionMissed значение TempResult.bSelectionMissed
812 Если (!TempResult.bSelectionMissed)
814   Объявляет — TArray<uint64> EditingSpaceIDs = TempSelection.Selection.Array();
815   Вызывает RemapPreviewIDsToEditingMesh(EditingSpaceIDs, SelectionEditor.GetTopologyType(), SelectionEditor.GetElementType(), ActiveSubmeshMapping, TargetMesh.Get(), EditingMesh.Get(), GetEditingMeshGroupTopology())
819   Вызывает UpdateSelectionWithNewElements( &SelectionEditor, EGeometrySelectionChangeType::Replace, EditingSpaceIDs, &ResultOut.SelectionDelta)
```

<a id="sym-97208"></a>

## FSkeletalMeshEditingCacheSelector::RemapVertexToEditingMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 830 · function

```
int32 FSkeletalMeshEditingCacheSelector::RemapVertexToEditingMesh(int32 PreviewVertexID) const
```

AST · строки 830–833

```
832 Возвращает ActiveSubmeshMapping ? ActiveSubmeshMapping->MapVertexToBaseMesh(PreviewVertexID) : PreviewVertexID
```

<a id="sym-97209"></a>

## FSkeletalMeshEditingCacheSelector::RemapTriangleToEditingMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 835 · function

```
int32 FSkeletalMeshEditingCacheSelector::RemapTriangleToEditingMesh(int32 PreviewTriangleID) const
```

AST · строки 835–838

```
837 Возвращает ActiveSubmeshMapping ? ActiveSubmeshMapping->MapTriangleToBaseMesh(PreviewTriangleID) : PreviewTriangleID
```

<a id="sym-97210"></a>

## FSkeletalMeshEditingCacheSelector::RemapEdgeToEditingMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 840 · function

```
int32 FSkeletalMeshEditingCacheSelector::RemapEdgeToEditingMesh(int32 PreviewEdgeID) const
```

AST · строки 840–843

```
842 Возвращает ActiveSubmeshMapping ? ActiveSubmeshMapping->MapEdgeToBaseMesh(PreviewEdgeID) : PreviewEdgeID
```

<a id="sym-97211"></a>

## FSkeletalMeshEditingCacheSelector::RemapVertexToPreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 845 · function

```
int32 FSkeletalMeshEditingCacheSelector::RemapVertexToPreviewMesh(int32 EditingVertexID) const
```

AST · строки 845–848

```
847 Возвращает ActiveSubmeshMapping ? ActiveSubmeshMapping->MapVertexToSubmesh(EditingVertexID) : EditingVertexID
```

<a id="sym-97212"></a>

## FSkeletalMeshEditingCacheSelector::RemapTriangleToPreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 850 · function

```
int32 FSkeletalMeshEditingCacheSelector::RemapTriangleToPreviewMesh(int32 EditingTriangleID) const
```

AST · строки 850–853

```
852 Возвращает ActiveSubmeshMapping ? ActiveSubmeshMapping->MapTriangleToSubmesh(EditingTriangleID) : EditingTriangleID
```

<a id="sym-97213"></a>

## FSkeletalMeshEditingCacheSelector::HandleIsolationChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 860 · function

```
void FSkeletalMeshEditingCacheSelector::HandleIsolationChanged()
```

AST · строки 860–866

```
862 Объявляет — USkeletalMeshEditingCache* Cache = WeakEditingCache.Get();
863 Записывает в ActiveSubmeshMapping значение Cache ? Cache->GetIsolationSubmesh() : nullptr
```

<a id="sym-97214"></a>

## FSkeletalMeshEditingCacheSelector::InitializeTransformation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 873 · function

```
IGeometrySelectionTransformer * FSkeletalMeshEditingCacheSelector::InitializeTransformation(const FGeometrySelection & Selection)
```

AST · строки 873–899

```
875 Вызывает check(!ActiveTransformer)
877 Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
879   Объявляет — auto Transformer = MakeShared<FSkeletalMeshEditingCachePolygroupTransformer>();
880   Записывает в Transformer->IsolationSubmeshMapping значение ActiveSubmeshMapping
881   Записывает в Transformer->PreviewGroupTopology значение FBaseDynamicMeshSelector::GetGroupTopology()
882   Записывает в ActiveTransformer значение Transformer
884 Иначе
886   Объявляет — auto Transformer = MakeShared<FSkeletalMeshEditingCacheSelectionTransformer>();
887   Записывает в Transformer->IsolationSubmeshMapping значение ActiveSubmeshMapping
888   Записывает в Transformer->PreviewGroupTopology значение FBaseDynamicMeshSelector::GetGroupTopology()
889   Записывает в ActiveTransformer значение Transformer
892 Записывает в ActiveTransformer->bEnableSelectionTransformDrawing значение false
893 Вызывает ActiveTransformer->Initialize(this)
894 Записывает в ActiveTransformer->OnEndTransformFunc значение [this](IToolsContextTransactionsAPI*) { CommitMeshTransform(); }
898 Возвращает ActiveTransformer.Get()
```

<a id="sym-97215"></a>

## FSkeletalMeshEditingCacheSelector::InitializeTransformation::__anonfa6188fb0f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 895 · function

```
FSkeletalMeshEditingCacheSelector::InitializeTransformation::__anonfa6188fb0f02(IToolsContextTransactionsAPI*)
```

Лямбда AST · строки 895–897

```
894 Захват лямбды — [this]
896 Вызывает CommitMeshTransform()
```

<a id="sym-97216"></a>

## FSkeletalMeshEditingCacheSelector::ShutdownTransformation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 901 · function

```
void FSkeletalMeshEditingCacheSelector::ShutdownTransformation(IGeometrySelectionTransformer * Transformer)
```

Передаёт управление ActiveTransformer.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 901–904

```
903 Вызывает ActiveTransformer.Reset()
```

<a id="sym-97217"></a>

## FSkeletalMeshEditingCacheSelector::CommitMeshTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 906 · function

```
void FSkeletalMeshEditingCacheSelector::CommitMeshTransform()
```

AST · строки 906–921

```
908 Объявляет — USkeletalMeshEditingCache* Cache = WeakEditingCache.Get();
909 Если (!Cache)
911   Завершает вызов без значения
914 Объявляет — FName MorphTargetName = GetEditingMorphTargetFunc ? GetEditingMorphTargetFunc() : NAME_None;
916 Вызывает TargetMesh->ProcessMesh([&](const FDynamicMesh3& PreviewMesh) { Cache->HandleGeometryUpdate(PreviewMesh, MorphTargetName); Cache->RequestDeformPreviewMesh(); })
```

<a id="sym-97218"></a>

## FSkeletalMeshEditingCacheSelector::CommitMeshTransform::__anonfa6188fb1002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 917 · function

```
FSkeletalMeshEditingCacheSelector::CommitMeshTransform::__anonfa6188fb1002(const FDynamicMesh3& PreviewMesh)
```

Лямбда AST · строки 917–920

```
916 Захват лямбды — [&]
918 Вызывает Cache->HandleGeometryUpdate(PreviewMesh, MorphTargetName)
919 Вызывает Cache->RequestDeformPreviewMesh()
```

<a id="sym-97219"></a>

## FSkeletalMeshEditingCacheSelectorFactory::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 928 · function

```
void FSkeletalMeshEditingCacheSelectorFactory::Init(USkeletalMeshModelingToolsEditorMode * InEditorMode)
```

Выполняет присваивание WeakEditorMode из InEditorMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 928–931

```
930 Записывает в WeakEditorMode значение InEditorMode
```

<a id="sym-97220"></a>

## FSkeletalMeshEditingCacheSelectorFactory::CanBuildForTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 933 · function

```
bool FSkeletalMeshEditingCacheSelectorFactory::CanBuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

AST · строки 933–943

```
935 Если (USkeletalMeshModelingToolsEditorMode* EditorMode = WeakEditorMode.Get())
937   Если (EditorMode->GetCurrentEditingCache())
939     Возвращает true
942 Возвращает false
```

<a id="sym-97221"></a>

## FSkeletalMeshEditingCacheSelectorFactory::BuildForTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 945 · function

```
TUniquePtr<IGeometrySelector> FSkeletalMeshEditingCacheSelectorFactory::BuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

AST · строки 945–962

```
947 Объявляет — USkeletalMeshModelingToolsEditorMode* EditorMode = WeakEditorMode.Get();
948 Вызывает check(EditorMode)
949 Объявляет — USkeletalMeshEditingCache* Cache = EditorMode->GetCurrentEditingCache();
950 Вызывает check(Cache)
952 Объявляет — TUniquePtr<FSkeletalMeshEditingCacheSelector> Selector = MakeUnique<FSkeletalMeshEditingCacheSelector>();
954 Объявляет — TWeakObjectPtr<USkeletalMeshModelingToolsEditorMode> WeakMode = EditorMode;
955 Вызывает Selector->InitializeFromEditingCache( TargetIdentifier, Cache, [WeakMode]() { return WeakMode.IsValid() ? WeakMode->GetEditingMorphTarget() : NAME_None; } )
961 Возвращает Selector
```

<a id="sym-97222"></a>

## FSkeletalMeshEditingCacheSelectorFactory::BuildForTarget::__anonfa6188fb1102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.cpp, строка 958 · function

```
FSkeletalMeshEditingCacheSelectorFactory::BuildForTarget::__anonfa6188fb1102()
```

Лямбда AST · строки 958–958

```
958 Захват лямбды — [WeakMode]
958 Возвращает WeakMode.IsValid() ? WeakMode->GetEditingMorphTarget() : NAME_None
```

<a id="sym-97223"></a>

## FSkeletalMeshEditingCacheSelectionTransformer::BeginTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 30 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelectionTransformer::BeginTransform(const UE::Geometry::FGeometrySelection & Selection)
```

Реализация для этой записи пока не установлена.

<a id="sym-97224"></a>

## FSkeletalMeshEditingCachePolygroupTransformer::BeginTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 38 · prototype

```
UE_API void FSkeletalMeshEditingCachePolygroupTransformer::BeginTransform(const UE::Geometry::FGeometrySelection & Selection)
```

Реализация для этой записи пока не установлена.

<a id="sym-97225"></a>

## FSkeletalMeshEditingCacheSelector::~FSkeletalMeshEditingCacheSelector

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 59 · prototype

```
UE_API FSkeletalMeshEditingCacheSelector::~FSkeletalMeshEditingCacheSelector()
```

[Разбор связанной реализации](symbols-0098.md#sym-97178)

<a id="sym-97226"></a>

## FSkeletalMeshEditingCacheSelector::InitializeFromEditingCache

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 62 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::InitializeFromEditingCache(FGeometryIdentifier InSourceGeometryIdentifier,USkeletalMeshEditingCache * InEditingCache,TFunction<FName ()> InGetEditingMorphTargetFunc)
```

[Разбор связанной реализации](symbols-0098.md#sym-97179)

Комментарий исходника

```
Initialize from an editing cache. TargetMesh = preview mesh, stores editing mesh separately.
```

<a id="sym-97227"></a>

## FSkeletalMeshEditingCacheSelector::SetActiveSubmeshMapping

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 68 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::SetActiveSubmeshMapping(const UE::Geometry::FDynamicSubmesh3 * InSubmeshMapping)
```

Комментарий исходника

```
Set the active submesh mapping for ID remapping. nullptr when isolation is not active.
```

<a id="sym-97228"></a>

## FSkeletalMeshEditingCacheSelector::Shutdown

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 72 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::Shutdown()
```

[Разбор связанной реализации](symbols-0098.md#sym-97182)

<a id="sym-97229"></a>

## FSkeletalMeshEditingCacheSelector::InitializeSelectionFromPredicate

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 76 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::InitializeSelectionFromPredicate(FGeometrySelection & SelectionInOut,TFunctionRef<bool (UE::Geometry::FGeoSelectionID)> SelectionIDPredicate,EInitializeSelectionMode InitializeMode=EInitializeSelectionMode::All,const FGeometrySelection * ReferenceSelection=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-97230"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionFromSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 82 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::UpdateSelectionFromSelection(const FGeometrySelection & FromSelection,bool bAllowConversion,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,UE::Geometry::FGeometrySelectionDelta * SelectionDelta=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-97231"></a>

## FSkeletalMeshEditingCacheSelector::ConvertSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 89 · prototype

```
UE_API bool FSkeletalMeshEditingCacheSelector::ConvertSelection(const FGeometrySelection & FromSelectionIn,FGeometrySelection & ToSelectionOut,const UE::Geometry::EEnumerateSelectionConversionParams ConversionParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-97232"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSoftSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 96 · prototype

```
FSkeletalMeshEditingCacheSelector::UpdateSoftSelection(FGeometrySelection & Selection,const FUpdateSoftSelectionConfig & InSoftSelectionConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-97233"></a>

## FSkeletalMeshEditingCacheSelector::AccumulateSelectionElements

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 103 · prototype

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS UE_API void FSkeletalMeshEditingCacheSelector::AccumulateSelectionElements(const FGeometrySelection & Selection,FGeometrySelectionElements & Elements,bool bTransformToWorld,UE::Geometry::EEnumerateSelectionMapping Flags=UE::Geometry::EEnumerateSelectionMapping::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-97234"></a>

## FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 109 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::AccumulateSelectionBounds(const FGeometrySelection & Selection,FGeometrySelectionBounds & BoundsInOut,bool bTransformToWorld)
```

[Разбор связанной реализации](symbols-0098.md#sym-97192)

<a id="sym-97235"></a>

## FSkeletalMeshEditingCacheSelector::GetSelectionFrame

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 114 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::GetSelectionFrame(const FGeometrySelection & Selection,UE::Geometry::FFrame3d & SelectionFrame,bool bTransformToWorld)
```

Реализация для этой записи пока не установлена.

<a id="sym-97236"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 121 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0098.md#sym-97200)

<a id="sym-97237"></a>

## FSkeletalMeshEditingCacheSelector::GetSelectionPreviewForRaycast

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 127 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::GetSelectionPreviewForRaycast(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & PreviewEditor)
```

[Разбор связанной реализации](symbols-0098.md#sym-97206)

<a id="sym-97238"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionViaShape

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 131 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::UpdateSelectionViaShape(const FWorldShapeQueryInfo & ShapeInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0098.md#sym-97207)

<a id="sym-97239"></a>

## FSkeletalMeshEditingCacheSelector::InitializeTransformation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 139 · prototype

```
UE_API IGeometrySelectionTransformer * FSkeletalMeshEditingCacheSelector::InitializeTransformation(const FGeometrySelection & Selection)
```

[Разбор связанной реализации](symbols-0098.md#sym-97214)

<a id="sym-97240"></a>

## FSkeletalMeshEditingCacheSelector::ShutdownTransformation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 140 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::ShutdownTransformation(IGeometrySelectionTransformer * Transformer)
```

[Разбор связанной реализации](symbols-0098.md#sym-97216)

<a id="sym-97241"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_MeshTopology

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 145 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_MeshTopology(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0098.md#sym-97201)

<a id="sym-97242"></a>

## FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_GroupEdges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 151 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::UpdateSelectionViaRaycast_GroupEdges(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0098.md#sym-97205)

<a id="sym-97243"></a>

## FSkeletalMeshEditingCacheSelector::GetEditingMeshGroupTopology

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 164 · prototype

```
UE_API const UE::Geometry::FGroupTopology * FSkeletalMeshEditingCacheSelector::GetEditingMeshGroupTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-97244"></a>

## FSkeletalMeshEditingCacheSelector::InvalidateEditingMeshCaches

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 165 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::InvalidateEditingMeshCaches()
```

[Разбор связанной реализации](symbols-0098.md#sym-97184)

<a id="sym-97245"></a>

## FSkeletalMeshEditingCacheSelector::RemapVertexToEditingMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 175 · prototype

```
int32 FSkeletalMeshEditingCacheSelector::RemapVertexToEditingMesh(int32 PreviewVertexID) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97208)

Комментарий исходника

```
Remap from preview-mesh space to editing-mesh space. Identity when no submesh mapping active.
```

<a id="sym-97246"></a>

## FSkeletalMeshEditingCacheSelector::RemapTriangleToEditingMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 176 · prototype

```
int32 FSkeletalMeshEditingCacheSelector::RemapTriangleToEditingMesh(int32 PreviewTriangleID) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97209)

<a id="sym-97247"></a>

## FSkeletalMeshEditingCacheSelector::RemapEdgeToEditingMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 177 · prototype

```
int32 FSkeletalMeshEditingCacheSelector::RemapEdgeToEditingMesh(int32 PreviewEdgeID) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97210)

<a id="sym-97248"></a>

## FSkeletalMeshEditingCacheSelector::RemapVertexToPreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 180 · prototype

```
int32 FSkeletalMeshEditingCacheSelector::RemapVertexToPreviewMesh(int32 EditingVertexID) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97211)

Комментарий исходника

```
Remap from editing-mesh space to preview-mesh space. Returns InvalidID if not in submesh.
```

<a id="sym-97249"></a>

## FSkeletalMeshEditingCacheSelector::RemapTriangleToPreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 181 · prototype

```
int32 FSkeletalMeshEditingCacheSelector::RemapTriangleToPreviewMesh(int32 EditingTriangleID) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97212)

<a id="sym-97250"></a>

## FSkeletalMeshEditingCacheSelector::HandleIsolationChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 186 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::HandleIsolationChanged()
```

[Разбор связанной реализации](symbols-0098.md#sym-97213)

<a id="sym-97251"></a>

## FSkeletalMeshEditingCacheSelector::CommitMeshTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 193 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelector::CommitMeshTransform()
```

[Разбор связанной реализации](symbols-0098.md#sym-97217)

<a id="sym-97252"></a>

## FSkeletalMeshEditingCacheSelectorFactory::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 205 · prototype

```
UE_API void FSkeletalMeshEditingCacheSelectorFactory::Init(USkeletalMeshModelingToolsEditorMode * InEditorMode)
```

[Разбор связанной реализации](symbols-0098.md#sym-97219)

<a id="sym-97253"></a>

## FSkeletalMeshEditingCacheSelectorFactory::CanBuildForTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 207 · prototype

```
UE_API bool FSkeletalMeshEditingCacheSelectorFactory::CanBuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97220)

<a id="sym-97254"></a>

## FSkeletalMeshEditingCacheSelectorFactory::BuildForTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMEditingCacheSelector.h, строка 208 · prototype

```
UE_API TUniquePtr<IGeometrySelector> FSkeletalMeshEditingCacheSelectorFactory::BuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97221)

<a id="sym-97255"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::Setup

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.cpp, строка 17 · function

```
void USkeletalMeshGeometrySelectionTransformTweaker::Setup(UGeometrySelectionManager * InSelectionManager)
```

AST · строки 17–22

```
19 Записывает в SelectionManager значение InSelectionManager
21 Вызывает SelectionManager->OnSelectionModified.AddUObject(this, &USkeletalMeshGeometrySelectionTransformTweaker::OnSelectionManager_SelectionModified)
```

<a id="sym-97256"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::Shutdown

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.cpp, строка 24 · function

```
void USkeletalMeshGeometrySelectionTransformTweaker::Shutdown()
```

AST · строки 24–30

```
26 Если (SelectionManager.IsValid())
28   Вызывает SelectionManager->OnSelectionModified.RemoveAll(this)
```

<a id="sym-97257"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::GetSelectionFrameTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.cpp, строка 32 · function

```
const FTransform & USkeletalMeshGeometrySelectionTransformTweaker::GetSelectionFrameTransform()
```

Границы Ctags · строки 32–35

```
34 Возвращает CachedSelectionFrameTransform
```

<a id="sym-97258"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::BeginTransformEdit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.cpp, строка 37 · function

```
void USkeletalMeshGeometrySelectionTransformTweaker::BeginTransformEdit()
```

AST · строки 37–48

```
39 Записывает в StartSelectionFrameTransform значение CachedSelectionFrameTransform
40 Записывает в Scale значение FVector::One()
44 Если (!SelectionManager->IsInActiveTransformation())
46   Вызывает SelectionManager->BeginTransformation()
```

<a id="sym-97259"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::EndTransformEdit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.cpp, строка 50 · function

```
void USkeletalMeshGeometrySelectionTransformTweaker::EndTransformEdit()
```

AST · строки 50–55

```
52 Вызывает SelectionManager->EndTransformation()
54 Вызывает UpdateSelectionFrameTransform()
```

<a id="sym-97260"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::IsEditingTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.cpp, строка 57 · function

```
bool USkeletalMeshGeometrySelectionTransformTweaker::IsEditingTransform() const
```

Возвращает результат SelectionManager->IsInActiveTransformation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает SelectionManager->IsInActiveTransformation()
```

<a id="sym-97261"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::TweakTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.cpp, строка 62 · function

```
void USkeletalMeshGeometrySelectionTransformTweaker::TweakTransform(FVector & InDrag,FRotator & InRot,FVector & InScale,bool bInIsWorldSpace)
```

AST · строки 62–74

```
64 Вызывает CachedSelectionFrameTransform.AddToTranslation(InDrag)
65 Вызывает CachedSelectionFrameTransform.SetRotation(InRot.Quaternion() * CachedSelectionFrameTransform.GetRotation())
66 Обновляет Scale операцией += с InScale
68 Объявляет — FQuat RotationToApply = CachedSelectionFrameTransform.GetRotation() * StartSelectionFrameTransform.GetRotation().Inverse();
69 Объявляет — FVector TranslationToApply = CachedSelectionFrameTransform.GetLocation() - StartSelectionFrameTransform.GetLocation();
70 Объявляет — FVector ScaleToApply = Scale - 1;
72 Вызывает SelectionManager->UpdateTransformation(StartSelectionFrameTransform, TranslationToApply, RotationToApply, ScaleToApply, bInIsWorldSpace)
```

<a id="sym-97262"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::SetLocalFrameMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.cpp, строка 76 · function

```
void USkeletalMeshGeometrySelectionTransformTweaker::SetLocalFrameMode(EModelingSelectionInteraction_LocalFrameMode InLocalFrameMode)
```

AST · строки 76–83

```
78 Если (LocalFrameMode != InLocalFrameMode)
80   Записывает в LocalFrameMode значение InLocalFrameMode
81   Вызывает UpdateSelectionFrameTransform()
```

<a id="sym-97263"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::GetLocalFrameMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.cpp, строка 85 · function

```
EModelingSelectionInteraction_LocalFrameMode USkeletalMeshGeometrySelectionTransformTweaker::GetLocalFrameMode() const
```

AST · строки 85–88

```
87 Возвращает LocalFrameMode
```

<a id="sym-97264"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::OnSelectionManager_SelectionModified

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.cpp, строка 90 · function

```
void USkeletalMeshGeometrySelectionTransformTweaker::OnSelectionManager_SelectionModified()
```

Передаёт управление UpdateSelectionFrameTransform без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает UpdateSelectionFrameTransform()
```

<a id="sym-97265"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::UpdateSelectionFrameTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.cpp, строка 95 · function

```
void USkeletalMeshGeometrySelectionTransformTweaker::UpdateSelectionFrameTransform()
```

AST · строки 95–114

```
97 Если (!SelectionManager->HasSelection())
99   Завершает вызов без значения
102 Объявляет — FFrame3d SelectionFrame;
104 Если (LocalFrameMode == EModelingSelectionInteraction_LocalFrameMode::FromGeometry)
106   Вызывает SelectionManager->GetSelectionWorldFrame(SelectionFrame)
108 Иначе
110   Вызывает SelectionManager->GetTargetWorldFrame(SelectionFrame)
113 Записывает в CachedSelectionFrameTransform значение SelectionFrame.ToFTransform()
```

<a id="sym-97266"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::Setup

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.h, строка 21 · prototype

```
void USkeletalMeshGeometrySelectionTransformTweaker::Setup(UGeometrySelectionManager * InSelectionManager)
```

[Разбор связанной реализации](symbols-0098.md#sym-97255)

<a id="sym-97267"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::Shutdown

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.h, строка 22 · prototype

```
void USkeletalMeshGeometrySelectionTransformTweaker::Shutdown()
```

[Разбор связанной реализации](symbols-0098.md#sym-97256)

<a id="sym-97268"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::GetSelectionFrameTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.h, строка 24 · prototype

```
const FTransform & USkeletalMeshGeometrySelectionTransformTweaker::GetSelectionFrameTransform()
```

[Разбор связанной реализации](symbols-0098.md#sym-97257)

<a id="sym-97269"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::BeginTransformEdit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.h, строка 26 · prototype

```
void USkeletalMeshGeometrySelectionTransformTweaker::BeginTransformEdit()
```

[Разбор связанной реализации](symbols-0098.md#sym-97258)

<a id="sym-97270"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::EndTransformEdit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.h, строка 27 · prototype

```
void USkeletalMeshGeometrySelectionTransformTweaker::EndTransformEdit()
```

[Разбор связанной реализации](symbols-0098.md#sym-97259)

<a id="sym-97271"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::IsEditingTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.h, строка 28 · prototype

```
bool USkeletalMeshGeometrySelectionTransformTweaker::IsEditingTransform() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97260)

<a id="sym-97272"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::TweakTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.h, строка 29 · prototype

```
void USkeletalMeshGeometrySelectionTransformTweaker::TweakTransform(FVector & InDrag,FRotator & InRot,FVector & InScale,bool bInIsWorldSpace)
```

[Разбор связанной реализации](symbols-0098.md#sym-97261)

<a id="sym-97273"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::SetLocalFrameMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.h, строка 31 · prototype

```
void USkeletalMeshGeometrySelectionTransformTweaker::SetLocalFrameMode(EModelingSelectionInteraction_LocalFrameMode InLocalFrameMode)
```

[Разбор связанной реализации](symbols-0098.md#sym-97262)

<a id="sym-97274"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::GetLocalFrameMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.h, строка 32 · prototype

```
EModelingSelectionInteraction_LocalFrameMode USkeletalMeshGeometrySelectionTransformTweaker::GetLocalFrameMode() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97263)

<a id="sym-97275"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::UpdateSelectionFrameTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.h, строка 34 · prototype

```
void USkeletalMeshGeometrySelectionTransformTweaker::UpdateSelectionFrameTransform()
```

[Разбор связанной реализации](symbols-0098.md#sym-97265)

<a id="sym-97276"></a>

## USkeletalMeshGeometrySelectionTransformTweaker::OnSelectionManager_SelectionModified

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Selection/SKMGeometrySelectionTransformTweaker.h, строка 37 · prototype

```
void USkeletalMeshGeometrySelectionTransformTweaker::OnSelectionManager_SelectionModified()
```

[Разбор связанной реализации](symbols-0098.md#sym-97264)

<a id="sym-97277"></a>

## SkeletalMeshEditingCacheLocal::GetDPIUnscaledSize

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 33 · function

```
FIntPoint SkeletalMeshEditingCacheLocal::GetDPIUnscaledSize(FViewport * Viewport,FViewportClient * Client)
```

AST · строки 33–39

```
35 Объявляет — const FIntPoint Size = Viewport->GetSizeXY();
36 Объявляет — const float DPIScale = Client->GetDPIScale();
38 Возвращает FIntPoint(static_cast<int32>(Size.X / DPIScale), static_cast<int32>(Size.Y / DPIScale))
```

<a id="sym-97278"></a>

## FSkeletalMeshEditingCacheNotifier::FSkeletalMeshEditingCacheNotifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 42 · function

```
FSkeletalMeshEditingCacheNotifier::FSkeletalMeshEditingCacheNotifier(USkeletalMeshEditingCache * InEditingCahe)
```

AST · строки 42–45

```
43 Инициализирует — :EditingCache(InEditingCahe)
44 Пустое тело функции.
```

<a id="sym-97279"></a>

## FSkeletalMeshEditingCacheNotifier::HandleNotification

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 47 · function

```
void FSkeletalMeshEditingCacheNotifier::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

AST · строки 47–57

```
49 Если (Notifying())
51   Завершает вызов без значения
54 Вызывает EditingCache->HandleNotification(BoneNames, InNotifyType)
56 Вызывает Notify(BoneNames, InNotifyType)
```

<a id="sym-97280"></a>

## USkeletalMeshEditingCache::Spawn

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 59 · function

```
void USkeletalMeshEditingCache::Spawn(UWorld * World,USkeletalMeshComponent * InSkeletalMeshComponent,EMeshLODIdentifier InLOD,const FDelegates & InDelegates,IToolsContextTransactionsAPI * InTransactionsAPI)
```

AST · строки 59–227

```
61 Вызывает SetFlags(RF_Transactional)
63 Записывает в Delegates значение InDelegates
64 Записывает в TransactionsAPI значение InTransactionsAPI
65 Записывает в SkeletalMeshComponent значение InSkeletalMeshComponent
67 Записывает в HostActor значение World->SpawnActor(AActor::StaticClass())
68 Записывает в EditingMeshComponent значение NewObject<USkeletalMeshBackedDynamicMeshComponent>(HostActor)
70 Объявляет — USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
71 Вызывает EditingMeshComponent->Init(SkeletalMesh, InLOD)
73 Объявляет — TArray<UMaterialInterface*> Materials = SkeletalMeshComponent->GetMaterials();
74 Цикл — for (int k = 0; k < Materials.Num(); ++k)
76   Вызывает EditingMeshComponent->SetMaterial(k, Materials[k])
79 Вызывает EditingMeshComponent->GetOnRequestingVisibilityChange().AddUObject(this, &USkeletalMeshEditingCache::HandleVisibilityChangeRequest)
80 Вызывает EditingMeshComponent->OnChanged().AddUObject(this, &USkeletalMeshEditingCache::HandleComponentChanged)
81 Вызывает EditingMeshComponent->OnSkeletonChanged().AddUObject(this, &USkeletalMeshEditingCache::HandleSkeletonChanged)
83 Вызывает HostActor->AddInstanceComponent(EditingMeshComponent)
84 Вызывает HostActor->SetRootComponent(EditingMeshComponent)
85 Вызывает HostActor->RegisterAllComponents()
87 Объявляет — FTransform ActorTransform = SkeletalMeshComponent->GetComponentTransform();
89 Вызывает HostActor->SetActorTransform(ActorTransform)
91 Объявляет — FTransform PreviewActorTransform = ActorTransform ;
93 Записывает в PreviewMesh значение NewObject<UPreviewMesh>()
94 Вызывает PreviewMesh->CreateInWorld(World ,PreviewActorTransform)
96 Объявляет — UDynamicMesh* EditingDynamicMesh = EditingMeshComponent->GetDynamicMesh();
97 Вызывает EditingDynamicMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { FDynamicMesh3 PreviewMeshObject = ReadMesh; PreviewMesh->ReplaceMesh(MoveTemp(PreviewMeshObject)); })
103 Вызывает SkeletalMeshToolsHelper::SetupPreviewTangentMode(Cast<UDynamicMeshComponent>(PreviewMesh->GetRootComponent()))
105 Вызывает PreviewMesh->SetMaterials(Materials)
107 Записывает в RefSkeletonPoser значение NewObject<URefSkeletonPoser>()
108 Вызывает RefSkeletonPoser->SetRefSkeleton(EditingMeshComponent->GetRefSkeleton())
110 Вызывает EditingMeshComponent->SetVisibility(false)
111 Вызывает PreviewMesh->SetVisible(false)
112 Записывает в bForceEnableDynamicMesh значение false
114 Записывает в bCacheVisibility значение true
115 Записывает в CacheSkeletonDrawMode значение ESkeletonDrawMode::Default
116 Записывает в bCacheBoneManipulation значение true
118 Вызывает SetSkeletalMeshSkeletonDrawMode(CacheSkeletonDrawMode)
120 Если (Delegates.OnGetSkeletalMeshSkeletonNotifierDelegate.IsBound())
122   Объявляет — TSharedPtr<ISkeletalMeshNotifier> SkeletalMeshSkeletonNotifier = Delegates.OnGetSkeletalMeshSkeletonNotifierDelegate.Execute();
124   Вызывает SkeletalMeshSkeletonNotifierBindScope.Reset( new FSkeletalMeshNotifierBindScope(GetNotifier(), SkeletalMeshSkeletonNotifier))
128 Вызывает SkeletonChangeCountWatcher.Initialize( [this]() { return IsDynamicMeshSkeletonEnabled(); }, [this](bool bNewDynamicMeshSkeletonEnabled) { if (bNewDynamicMeshSkeletonEnabled) { SkeletalMeshSkeletonNotifierBindScope.Reset(); } else if (Delegates.OnGetSkeletalMeshSkeletonNotifierDelegate.IsBound()) { using namespace UE::SkeletalMeshEditorUtils; TSharedPtr<ISkeletalMeshNotifier> SkeletalMeshSkeletonNotifier = Delegates.OnGetSkeletalMeshSkeletonNotifierDelegate.Execute(); SkeletalMeshSkeletonNotifierBindScope.Reset( new FSkeletalMeshNotifierBindScope(GetNotifier(), SkeletalMeshSkeletonNotifier)); SkeletalMeshSkeletonNotifier->HandleNotification({}, ESkeletalMeshNotifyType::HierarchyChanged); SkeletalMeshSkeletonNotifier->HandleNotification(GetSelectedBones(), ESkeletalMeshNotifyType::BonesSelected); } }, IsDynamicMeshSkeletonEnabled())
151 Вызывает MeshVisibilityUpdater.Initialize( [this]() { FMeshVisibilityFactors Factors; Factors.bIsDynamicMeshEnabled = IsDynamicMeshEnabled(); Factors.bCacheVisibility = bCacheVisibility; return Factors; }, [this](FMeshVisibilityFactors Factors) { PreviewMesh->SetVisible( Factors.bIsDynamicMeshEnabled && Factors.bCacheVisibility); if (SkeletalMeshComponent.IsValid()) { SkeletalMeshComponent->SetVisibility( !Factors.bIsDynamicMeshEnabled && Factors.bCacheVisibility); } PreviewMeshVisibilityWatcher.CheckAndUpdate(); }, FMeshVisibilityFactors(IsDynamicMeshEnabled(), bCacheVisibility))
174 Вызывает SkeletonVisibilityUpdater.Initialize( [this]() { FSkeletonVisibilityFactors Factors; Factors.bIsDynamicMeshSkeletonEnabled = IsDynamicMeshSkeletonEnabled(); Factors.CacheSkeletonDrawMode = CacheSkeletonDrawMode; return Factors; }, [this](FSkeletonVisibilityFactors Factors) { if (Factors.bIsDynamicMeshSkeletonEnabled) { SetSkeletalMeshSkeletonDrawMode(ESkeletonDrawMode::Hidden); } else { SetSkeletalMeshSkeletonDrawMode(Factors.CacheSkeletonDrawMode); } }, FSkeletonVisibilityFactors(IsDynamicMeshSkeletonEnabled(), CacheSkeletonDrawMode) )
196 Вызывает BoneManipulationUpdater.Initialize( [this]() { FBoneManipulationFactors Factors; Factors.bIsDynamicMeshSkeletonEnabled = IsDynamicMeshSkeletonEnabled(); Factors.bCacheBoneManipulation = bCacheBoneManipulation; return Factors; }, [this](FBoneManipulationFactors Factors) { Delegates.ToggleSkeletalMeshBoneManipulationDelegate.ExecuteIfBound( !Factors.bIsDynamicMeshSkeletonEnabled && bCacheBoneManipulation); }, FBoneManipulationFactors(IsDynamicMeshSkeletonEnabled(), bCacheBoneManipulation) )
212 Вызывает PreviewMeshVisibilityWatcher.Initialize( [this]() { return PreviewMesh->IsVisible(); }, [this](bool bIsVisible) { if (bIsVisible) { RequestDeformPreviewMesh(); } }, PreviewMesh->IsVisible())
226 Вызывает PoseChangeDetector.GetNotifier().AddUObject(this, &USkeletalMeshEditingCache::HandlePoseChangeDetectorEvent)
```

<a id="sym-97281"></a>

## USkeletalMeshEditingCache::Spawn::__anondb61305c0102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 98 · function

```
USkeletalMeshEditingCache::Spawn::__anondb61305c0102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 98–101

```
97 Захват лямбды — [&]
99 Объявляет — FDynamicMesh3 PreviewMeshObject = ReadMesh;
100 Вызывает PreviewMesh->ReplaceMesh(MoveTemp(PreviewMeshObject))
```

<a id="sym-97282"></a>

## USkeletalMeshEditingCache::Spawn::__anondb61305c0202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 130 · function

```
USkeletalMeshEditingCache::Spawn::__anondb61305c0202()
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [this]
131 Возвращает IsDynamicMeshSkeletonEnabled()
```

<a id="sym-97283"></a>

## USkeletalMeshEditingCache::Spawn::__anondb61305c0302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 134 · function

```
USkeletalMeshEditingCache::Spawn::__anondb61305c0302(bool bNewDynamicMeshSkeletonEnabled)
```

Лямбда AST · строки 134–148

```
133 Захват лямбды — [this]
135 Если (bNewDynamicMeshSkeletonEnabled)
137   Вызывает SkeletalMeshSkeletonNotifierBindScope.Reset()
139 Иначе
139   Если (Delegates.OnGetSkeletalMeshSkeletonNotifierDelegate.IsBound())
141     Объявляет — using namespace UE::SkeletalMeshEditorUtils;
142     Объявляет — TSharedPtr<ISkeletalMeshNotifier> SkeletalMeshSkeletonNotifier = Delegates.OnGetSkeletalMeshSkeletonNotifierDelegate.Execute();
143     Вызывает SkeletalMeshSkeletonNotifierBindScope.Reset( new FSkeletalMeshNotifierBindScope(GetNotifier(), SkeletalMeshSkeletonNotifier))
145     Вызывает SkeletalMeshSkeletonNotifier->HandleNotification({}, ESkeletalMeshNotifyType::HierarchyChanged)
146     Вызывает SkeletalMeshSkeletonNotifier->HandleNotification(GetSelectedBones(), ESkeletalMeshNotifyType::BonesSelected)
```

<a id="sym-97284"></a>

## USkeletalMeshEditingCache::Spawn::__anondb61305c0402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 153 · function

```
USkeletalMeshEditingCache::Spawn::__anondb61305c0402()
```

Лямбда AST · строки 153–158

```
152 Захват лямбды — [this]
154 Объявляет — FMeshVisibilityFactors Factors;
155 Записывает в Factors.bIsDynamicMeshEnabled значение IsDynamicMeshEnabled()
156 Записывает в Factors.bCacheVisibility значение bCacheVisibility
157 Возвращает Factors
```

<a id="sym-97285"></a>

## USkeletalMeshEditingCache::Spawn::__anondb61305c0502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 160 · function

```
USkeletalMeshEditingCache::Spawn::__anondb61305c0502(FMeshVisibilityFactors Factors)
```

Лямбда AST · строки 160–171

```
159 Захват лямбды — [this]
161 Вызывает PreviewMesh->SetVisible( Factors.bIsDynamicMeshEnabled && Factors.bCacheVisibility)
164 Если (SkeletalMeshComponent.IsValid())
166   Вызывает SkeletalMeshComponent->SetVisibility( !Factors.bIsDynamicMeshEnabled && Factors.bCacheVisibility)
170 Вызывает PreviewMeshVisibilityWatcher.CheckAndUpdate()
```

<a id="sym-97286"></a>

## USkeletalMeshEditingCache::Spawn::__anondb61305c0602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 176 · function

```
USkeletalMeshEditingCache::Spawn::__anondb61305c0602()
```

Лямбда AST · строки 176–181

```
175 Захват лямбды — [this]
177 Объявляет — FSkeletonVisibilityFactors Factors;
178 Записывает в Factors.bIsDynamicMeshSkeletonEnabled значение IsDynamicMeshSkeletonEnabled()
179 Записывает в Factors.CacheSkeletonDrawMode значение CacheSkeletonDrawMode
180 Возвращает Factors
```

<a id="sym-97287"></a>

## USkeletalMeshEditingCache::Spawn::__anondb61305c0702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 183 · function

```
USkeletalMeshEditingCache::Spawn::__anondb61305c0702(FSkeletonVisibilityFactors Factors)
```

Лямбда AST · строки 183–192

```
182 Захват лямбды — [this]
184 Если (Factors.bIsDynamicMeshSkeletonEnabled)
186   Вызывает SetSkeletalMeshSkeletonDrawMode(ESkeletonDrawMode::Hidden)
188 Иначе
190   Вызывает SetSkeletalMeshSkeletonDrawMode(Factors.CacheSkeletonDrawMode)
```

<a id="sym-97288"></a>

## USkeletalMeshEditingCache::Spawn::__anondb61305c0802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 198 · function

```
USkeletalMeshEditingCache::Spawn::__anondb61305c0802()
```

Лямбда AST · строки 198–203

```
197 Захват лямбды — [this]
199 Объявляет — FBoneManipulationFactors Factors;
200 Записывает в Factors.bIsDynamicMeshSkeletonEnabled значение IsDynamicMeshSkeletonEnabled()
201 Записывает в Factors.bCacheBoneManipulation значение bCacheBoneManipulation
202 Возвращает Factors
```

<a id="sym-97289"></a>

## USkeletalMeshEditingCache::Spawn::__anondb61305c0902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 205 · function

```
USkeletalMeshEditingCache::Spawn::__anondb61305c0902(FBoneManipulationFactors Factors)
```

Лямбда AST · строки 205–208

```
204 Захват лямбды — [this]
206 Вызывает Delegates.ToggleSkeletalMeshBoneManipulationDelegate.ExecuteIfBound( !Factors.bIsDynamicMeshSkeletonEnabled && bCacheBoneManipulation)
```

<a id="sym-97290"></a>

## USkeletalMeshEditingCache::Spawn::__anondb61305c0a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 214 · function

```
USkeletalMeshEditingCache::Spawn::__anondb61305c0a02()
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [this]
215 Возвращает PreviewMesh->IsVisible()
```

<a id="sym-97291"></a>

## USkeletalMeshEditingCache::Spawn::__anondb61305c0b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 218 · function

```
USkeletalMeshEditingCache::Spawn::__anondb61305c0b02(bool bIsVisible)
```

Лямбда AST · строки 218–223

```
217 Захват лямбды — [this]
219 Если (bIsVisible)
221   Вызывает RequestDeformPreviewMesh()
```

<a id="sym-97292"></a>

## USkeletalMeshEditingCache::GetLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 229 · function

```
EMeshLODIdentifier USkeletalMeshEditingCache::GetLOD() const
```

Возвращает результат EditingMeshComponent->GetLOD без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает EditingMeshComponent->GetLOD()
```

<a id="sym-97293"></a>

## USkeletalMeshEditingCache::Destroy

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 235 · function

```
void USkeletalMeshEditingCache::Destroy()
```

AST · строки 235–246

```
237 Вызывает SkeletalMeshSkeletonNotifierBindScope.Reset()
238 Вызывает HostActor->Destroy()
239 Вызывает PreviewMesh->Disconnect()
241 Если (SkeletalMeshComponent.IsValid())
243   Вызывает SkeletalMeshComponent->SetVisibility(true)
244   Вызывает SetSkeletalMeshSkeletonDrawMode(ESkeletonDrawMode::Default)
```

<a id="sym-97294"></a>

## USkeletalMeshEditingCache::ApplyChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 248 · function

```
void USkeletalMeshEditingCache::ApplyChanges()
```

AST · строки 248–290

```
253 Объявляет — bool bCommitted = false;
254 Если (SkeletalMeshComponent.IsValid())
258   Объявляет — FComponentReregisterContext ComponentReregisterContext(SkeletalMeshComponent.Get());
260   Записывает в bCommitted значение EditingMeshComponent->CommitToSkeletalMesh()
263   Вызывает SkeletalMeshComponent->RecreatePhysicsState()
265 Иначе
267   Записывает в bCommitted значение EditingMeshComponent->CommitToSkeletalMesh()
270 Если (!bCommitted)
272   Завершает вызов без значения
277 Если (UDebugSkelMeshComponent* Mesh = GetDebugSkelMeshComponent())
279   Если (GUndo)
281     Вызывает Mesh->SetFlags(RF_Transactional)
282     Вызывает Mesh->Modify()
284   Объявляет — constexpr bool bRemoveZeroWeight = false;
285   Перебор — for (const TPair<FName, float>& MorphTargetOverride : MorphTargetOverrides)
287     Вызывает Mesh->SetMorphTarget(MorphTargetOverride.Key, MorphTargetOverride.Value, bRemoveZeroWeight)
```

<a id="sym-97295"></a>

## USkeletalMeshEditingCache::DiscardChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 292 · function

```
void USkeletalMeshEditingCache::DiscardChanges()
```

Передаёт управление EditingMeshComponent->DiscardChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает EditingMeshComponent->DiscardChanges()
```

<a id="sym-97296"></a>

## USkeletalMeshEditingCache::HandleComponentChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 297 · function

```
void USkeletalMeshEditingCache::HandleComponentChanged()
```

AST · строки 297–303

```
299 Вызывает RebuildPreviewMesh()
300 Вызывает MeshVisibilityUpdater.CheckAndUpdate()
302 Вызывает Delegates.OnComponentChangedEvent.Broadcast()
```

<a id="sym-97297"></a>

## USkeletalMeshEditingCache::HandleSkeletonChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 305 · function

```
void USkeletalMeshEditingCache::HandleSkeletonChanged()
```

AST · строки 305–315

```
307 Вызывает RefSkeletonPoser->SetRefSkeleton(GetEditingMeshComponent()->GetRefSkeleton())
308 Вызывает UpdateSelectedBoneIndices()
310 Вызывает SkeletonChangeCountWatcher.CheckAndUpdate()
311 Вызывает SkeletonVisibilityUpdater.CheckAndUpdate()
312 Вызывает BoneManipulationUpdater.CheckAndUpdate()
314 Вызывает Delegates.OnSkeletonChangedEvent.Broadcast()
```

<a id="sym-97298"></a>

## USkeletalMeshEditingCache::Tick

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 317 · function

```
void USkeletalMeshEditingCache::Tick()
```

AST · строки 317–331

```
319 Объявляет — const TArray<FTransform>& BoneTransforms = GetComponentSpaceBoneTransforms();
320 Объявляет — const TMap<FName, float>& MorphWeights = GetMorphTargetWeights();
321 Если (IsDynamicMeshEnabled())
323   Вызывает PoseChangeDetector.CheckPose(BoneTransforms, MorphWeights)
326 Если (bShouldDeformPreviewMesh)
328   Записывает в bShouldDeformPreviewMesh значение false
329   Вызывает DeformPreviewMesh(BoneTransforms, MorphWeights)
```

<a id="sym-97299"></a>

## USkeletalMeshEditingCache::HandleClick

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 333 · function

```
bool USkeletalMeshEditingCache::HandleClick(HHitProxy * HitProxy)
```

AST · строки 333–349

```
335 Если (IsDynamicMeshSkeletonEnabled())
337   Объявляет — TArray<FName> SelectedBones;
338   Если (const HBoneHitProxy* BoneHitProxy = HitProxyCast<HBoneHitProxy>(HitProxy))
340     Вызывает SelectedBones.Emplace(BoneHitProxy->BoneName)
343   Вызывает Notifier->HandleNotification(SelectedBones, ESkeletalMeshNotifyType::BonesSelected)
345   Возвращает true
348 Возвращает false
```

<a id="sym-97300"></a>

## USkeletalMeshEditingCache::Render

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 351 · function

```
void USkeletalMeshEditingCache::Render(FPrimitiveDrawInterface * PDI,TFunction<void (FSkelDebugDrawConfig &)> OverrideBoneDrawConfigFunc)
```

AST · строки 351–418

```
353 Объявляет — const ESkeletonDrawMode DynamicMeshSkeletonDrawMode = IsDynamicMeshSkeletonEnabled() ? CacheSkeletonDrawMode : ESkeletonDrawMode::Hidden;
355 Если (DynamicMeshSkeletonDrawMode == ESkeletonDrawMode::Hidden)
357   Завершает вызов без значения
360 Объявляет — const FReferenceSkeleton& RefSkeleton = EditingMeshComponent->GetRefSkeleton();
361 Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = GetComponentSpaceBoneTransforms();
362 Объявляет — const FTransform& PreviewActorTransform = PreviewMesh->GetActor()->GetActorTransform();
364 Объявляет — const int32 NumBones = FMath::Min(RefSkeleton.GetRawBoneNum(), ComponentSpaceTransforms.Num());
366 Объявляет — TArray<FTransform> WorldTransforms;
367 Вызывает WorldTransforms.AddUninitialized(NumBones)
369 Объявляет — TArray<FLinearColor> BoneColors;
370 Вызывает BoneColors.AddUninitialized(NumBones)
372 Объявляет — TArray<FBoneIndexType> RequiredBones;
373 Вызывает RequiredBones.AddUninitialized(NumBones)
375 Цикл — for ( int32 BoneIndex=0; BoneIndex<NumBones; ++BoneIndex )
377   Записывает в RequiredBones[BoneIndex] значение BoneIndex
378   Записывает в WorldTransforms[BoneIndex] значение ComponentSpaceTransforms[BoneIndex] * PreviewActorTransform
379   Записывает в BoneColors[BoneIndex] значение GetDefaultBoneColor(BoneIndex)
382 Объявляет — constexpr bool bForceDraw = false;
383 Объявляет — constexpr bool bAddHitProxy = true;
385 Объявляет — const bool bUseMultiColors = GetDefault<UPersonaOptions>()->bShowBoneColors;
387 Объявляет — FSkelDebugDrawConfig DrawConfig;
388 Записывает в DrawConfig.BoneDrawMode значение EBoneDrawMode::Type::All
389 Записывает в DrawConfig.BoneDrawSize значение 1.0f
390 Записывает в DrawConfig.bAddHitProxy значение bAddHitProxy
391 Записывает в DrawConfig.bForceDraw значение bForceDraw
392 Записывает в DrawConfig.bUseMultiColorAsDefaultColor значение bUseMultiColors
393 Записывает в DrawConfig.DefaultBoneColor значение GetMutableDefault<UPersonaOptions>()->DefaultBoneColor
394 Записывает в DrawConfig.AffectedBoneColor значение GetMutableDefault<UPersonaOptions>()->AffectedBoneColor
395 Записывает в DrawConfig.SelectedBoneColor значение GetMutableDefault<UPersonaOptions>()->SelectedBoneColor
396 Записывает в DrawConfig.ParentOfSelectedBoneColor значение GetMutableDefault<UPersonaOptions>()->ParentOfSelectedBoneColor
398 Вызывает OverrideBoneDrawConfigFunc(DrawConfig)
400 Объявляет — TArray<TRefCountPtr<HHitProxy>> HitProxies;
400 Вызывает HitProxies.Reserve(NumBones)
402 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
404   Вызывает HitProxies.Add(new HBoneHitProxy(Index, RefSkeleton.GetBoneName(Index)))
407 Вызывает SkeletalDebugRendering::DrawBones( PDI, PreviewActorTransform.GetLocation(), RequiredBones, RefSkeleton, WorldTransforms, SelectedBoneIndices, BoneColors, HitProxies, DrawConfig )
```

<a id="sym-97301"></a>

## USkeletalMeshEditingCache::DrawHUD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 420 · function

```
void USkeletalMeshEditingCache::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 420–451

```
422 Если (IsDynamicMeshSkeletonEnabled())
425   Объявляет — const FReferenceSkeleton& RefSkeleton = GetEditingMeshComponent()->GetRefSkeleton();
426   Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = GetComponentSpaceBoneTransforms();
427   Объявляет — const int32 BoneIndex = GetFirstSelectedBoneIndex();
430   Если (RefSkeleton.IsValidIndex(BoneIndex) && ComponentSpaceTransforms.IsValidIndex(BoneIndex))
432     Объявляет — const FIntPoint ViewPortSize = SkeletalMeshEditingCacheLocal::GetDPIUnscaledSize(Viewport, ViewportClient);
433     Объявляет — const int32 HalfX = ViewPortSize.X / 2;
434     Объявляет — const int32 HalfY = ViewPortSize.Y / 2;
436     Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
438     Объявляет — const FMatrix BoneMatrix = (ComponentSpaceTransforms[BoneIndex] * GetTransform()).ToMatrixNoScale();
439     Объявляет — const FPlane Proj = View->Project(BoneMatrix.GetOrigin());
440     Если (Proj.W > 0.f)
442       Объявляет — const int32 XPos = HalfX + static_cast<int32>(HalfX * Proj.X);
443       Объявляет — const int32 YPos = HalfY + static_cast<int32>(HalfY * Proj.Y * -1);
445       Объявляет — FCanvasTextItem TextItem(FVector2D(XPos, YPos), FText::FromString(BoneName.ToString()), GEngine->GetSmallFont(), FLinearColor::White);
446       Вызывает TextItem.EnableShadow(FLinearColor::Black)
447       Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-97302"></a>

## USkeletalMeshEditingCache::GetNotifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 453 · function

```
TSharedPtr<ISkeletalMeshNotifier> USkeletalMeshEditingCache::GetNotifier()
```

AST · строки 453–461

```
455 Если (!Notifier.IsValid())
457   Записывает в Notifier значение MakeShared<FSkeletalMeshEditingCacheNotifier>(this)
460 Возвращает Notifier
```

<a id="sym-97303"></a>

## USkeletalMeshEditingCache::HandleNotification

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 463 · function

```
void USkeletalMeshEditingCache::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

AST · строки 463–472

```
465 Выбор ветви — switch (InNotifyType)
467   Ветка ESkeletalMeshNotifyType::BonesSelected
468     Записывает в SelectedBoneNames значение BoneNames
469     Вызывает UpdateSelectedBoneIndices()
470     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-97304"></a>

## USkeletalMeshEditingCache::ToggleForceEnableDynamicMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 474 · function

```
void USkeletalMeshEditingCache::ToggleForceEnableDynamicMesh(bool bEnable)
```

AST · строки 474–483

```
476 Если (bForceEnableDynamicMesh == bEnable)
478   Завершает вызов без значения
480 Записывает в bForceEnableDynamicMesh значение bEnable
482 Вызывает MeshVisibilityUpdater.CheckAndUpdate()
```

<a id="sym-97305"></a>

## USkeletalMeshEditingCache::GetEditingMeshComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 485 · function

```
USkeletalMeshBackedDynamicMeshComponent * USkeletalMeshEditingCache::GetEditingMeshComponent() const
```

AST · строки 485–488

```
487 Возвращает EditingMeshComponent
```

<a id="sym-97306"></a>

## USkeletalMeshEditingCache::GetPreviewMeshComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 490 · function

```
UPrimitiveComponent * USkeletalMeshEditingCache::GetPreviewMeshComponent() const
```

Возвращает результат PreviewMesh->GetRootComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает PreviewMesh->GetRootComponent()
```

<a id="sym-97307"></a>

## USkeletalMeshEditingCache::HandleVisibilityChangeRequest

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 496 · function

```
void USkeletalMeshEditingCache::HandleVisibilityChangeRequest(bool bVisible)
```

AST · строки 496–505

```
498 Если (bCacheVisibility == bVisible)
500   Завершает вызов без значения
502 Записывает в bCacheVisibility значение bVisible
504 Вызывает MeshVisibilityUpdater.CheckAndUpdate()
```

<a id="sym-97308"></a>

## USkeletalMeshEditingCache::HandlePoseChangeDetectorEvent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 509 · function

```
void USkeletalMeshEditingCache::HandlePoseChangeDetectorEvent(SkeletalMeshToolsHelper::FPoseChangeDetector::FPayload Payload)
```

AST · строки 509–518

```
511 Объявляет — using namespace SkeletalMeshToolsHelper;
513 Если (Payload.CurrentState == FPoseChangeDetector::PoseJustChanged || Payload.CurrentState == FPoseChangeDetector::PoseChanged)
516   Вызывает RequestDeformPreviewMesh()
```

<a id="sym-97309"></a>

## USkeletalMeshEditingCache::GetComponentSpaceBoneTransforms

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 520 · function

```
const TArray<FTransform> & USkeletalMeshEditingCache::GetComponentSpaceBoneTransforms() const
```

Границы Ctags · строки 520–528

```
522 Если (IsDynamicMeshSkeletonEnabled())
524   Возвращает RefSkeletonPoser->GetComponentSpaceTransforms()
527 Возвращает SkeletalMeshComponent->GetComponentSpaceTransforms()
```

<a id="sym-97310"></a>

## USkeletalMeshEditingCache::GetTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 530 · function

```
FTransform USkeletalMeshEditingCache::GetTransform()
```

Возвращает результат PreviewMesh->GetTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–533

```
532 Возвращает PreviewMesh->GetTransform()
```

<a id="sym-97311"></a>

## USkeletalMeshEditingCache::ToggleBoneManipulation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 535 · function

```
void USkeletalMeshEditingCache::ToggleBoneManipulation(bool bEnable)
```

AST · строки 535–544

```
537 Если (bCacheBoneManipulation == bEnable)
539   Завершает вызов без значения
541 Записывает в bCacheBoneManipulation значение bEnable
543 Вызывает BoneManipulationUpdater.CheckAndUpdate()
```

<a id="sym-97312"></a>

## USkeletalMeshEditingCache::SetSkeletonDrawMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 546 · function

```
void USkeletalMeshEditingCache::SetSkeletonDrawMode(ESkeletonDrawMode InSkeletonDrawMode)
```

AST · строки 546–555

```
548 Если (CacheSkeletonDrawMode == InSkeletonDrawMode)
550   Завершает вызов без значения
552 Записывает в CacheSkeletonDrawMode значение InSkeletonDrawMode
554 Вызывает SkeletonVisibilityUpdater.CheckAndUpdate()
```

<a id="sym-97313"></a>

## USkeletalMeshEditingCache::IsDynamicMeshEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 557 · function

```
bool USkeletalMeshEditingCache::IsDynamicMeshEnabled() const
```

AST · строки 557–560

```
559 Возвращает bForceEnableDynamicMesh || GetEditingMeshComponent()->GetChangeCount() > 0
```

<a id="sym-97314"></a>

## USkeletalMeshEditingCache::IsDynamicMeshSkeletonEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 562 · function

```
bool USkeletalMeshEditingCache::IsDynamicMeshSkeletonEnabled() const
```

AST · строки 562–565

```
564 Возвращает GetEditingMeshComponent()->GetSkeletonChangeTracker().GetChangeCount() > 0
```

<a id="sym-97315"></a>

## USkeletalMeshEditingCache::IsDynamicMeshBoneManipulationEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 567 · function

```
bool USkeletalMeshEditingCache::IsDynamicMeshBoneManipulationEnabled() const
```

AST · строки 567–570

```
569 Возвращает IsDynamicMeshSkeletonEnabled() && bCacheBoneManipulation
```

<a id="sym-97316"></a>

## USkeletalMeshEditingCache::GetFirstSelectedBoneIndex

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 572 · function

```
int32 USkeletalMeshEditingCache::GetFirstSelectedBoneIndex() const
```

AST · строки 572–575

```
574 Возвращает !SelectedBoneIndices.IsEmpty() ? SelectedBoneIndices[0] : INDEX_NONE
```

<a id="sym-97317"></a>

## USkeletalMeshEditingCache::GetSelectedBones

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 577 · function

```
TArray<FName> USkeletalMeshEditingCache::GetSelectedBones() const
```

AST · строки 577–580

```
579 Возвращает SelectedBoneNames
```

<a id="sym-97318"></a>

## USkeletalMeshEditingCache::ResetDynamicMeshBoneTransforms

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 582 · function

```
void USkeletalMeshEditingCache::ResetDynamicMeshBoneTransforms(bool bSelectedOnly)
```

AST · строки 582–602

```
584 Если (!IsDynamicMeshSkeletonEnabled())
586   Завершает вызов без значения
589 Вызывает RefSkeletonPoser->BeginPoseChange()
590 Если (bSelectedOnly)
592   Перебор — for (int32 BoneIndex : SelectedBoneIndices)
594     Вызывает RefSkeletonPoser->ClearBoneAdditiveTransform(BoneIndex)
597 Иначе
599   Вызывает RefSkeletonPoser->ClearAllBoneAdditiveTransforms()
601 Вызывает RefSkeletonPoser->EndPoseChange()
```

<a id="sym-97319"></a>

## USkeletalMeshEditingCache::GetMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 604 · function

```
TArray<FName> USkeletalMeshEditingCache::GetMorphTargets() const
```

AST · строки 604–607

```
606 Возвращает EditingMeshComponent->GetMorphTargetChangeTracker().GetCurrentMorphTargetNames()
```

<a id="sym-97320"></a>

## USkeletalMeshEditingCache::GetMorphTargetWeights

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 609 · function

```
TMap<FName,float> USkeletalMeshEditingCache::GetMorphTargetWeights() const
```

AST · строки 609–638

```
611 Объявляет — TMap<FName, float> MorphTargetWeights;
613 Перебор — for (const FName& Name : GetMorphTargets())
615   Вызывает MorphTargetWeights.Emplace(Name, 0.0f)
618 Объявляет — const TMap<FName, float>& SkeletalMeshWeights = GetSkeletalMeshComponentMorphTargetWeights();
620 Перебор — for (const TPair<FName, float>& SkeletalMeshWeight : SkeletalMeshWeights)
622   Объявляет — FName UpdatedName = EditingMeshComponent->GetMorphTargetChangeTracker().GetCurrentMorphTargetName(SkeletalMeshWeight.Key);
623   Если (UpdatedName != NAME_None)
625     Записывает в MorphTargetWeights[UpdatedName] значение SkeletalMeshWeight.Value
629 Перебор — for (TPair<FName, float>& Entry : MorphTargetWeights)
631   Если (const float* Override = MorphTargetOverrides.Find(Entry.Key))
633     Записывает в Entry.Value значение *Override
637 Возвращает MorphTargetWeights
```

<a id="sym-97321"></a>

## USkeletalMeshEditingCache::GetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 640 · function

```
float USkeletalMeshEditingCache::GetMorphTargetWeight(FName MorphTarget) const
```

AST · строки 640–657

```
642 Если (const float* Weight = MorphTargetOverrides.Find(MorphTarget))
644   Возвращает *Weight
647 Объявляет — const TMap<FName, float>& SkeletalMeshWeights = GetSkeletalMeshComponentMorphTargetWeights();
649 Объявляет — FName OriginalName = EditingMeshComponent->GetMorphTargetChangeTracker().GetOriginalMorphTargetName(MorphTarget);
651 Если (const float* Weight = SkeletalMeshWeights.Find(OriginalName))
653   Возвращает *Weight
656 Возвращает 0.0f
```

<a id="sym-97322"></a>

## USkeletalMeshEditingCache::HandleSetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 660 · function

```
void USkeletalMeshEditingCache::HandleSetMorphTargetWeight(FName MorphTarget,float Weight)
```

AST · строки 660–685

```
662 Если (MorphTarget == NAME_None)
664   Завершает вызов без значения
667 Вызывает Modify()
669 Вызывает MorphTargetOverrides.Emplace(MorphTarget, Weight)
671 Объявляет — FName OriginalMorphTargetName = EditingMeshComponent->GetMorphTargetChangeTracker().GetOriginalMorphTargetName(MorphTarget);
672 Если (OriginalMorphTargetName != NAME_None)
674   Если (UDebugSkelMeshComponent* Mesh = GetDebugSkelMeshComponent())
676     Если (GUndo)
678       Вызывает Mesh->SetFlags(RF_Transactional)
679       Вызывает Mesh->Modify()
681     Объявляет — constexpr bool bRemoveZeroWeight = false;
682     Вызывает Mesh->SetMorphTarget(OriginalMorphTargetName, Weight, bRemoveZeroWeight)
```

<a id="sym-97323"></a>

## USkeletalMeshEditingCache::GetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 687 · function

```
bool USkeletalMeshEditingCache::GetMorphTargetAutoFill(FName Name)
```

AST · строки 687–690

```
689 Возвращает !MorphTargetOverrides.Contains(Name)
```

<a id="sym-97324"></a>

## USkeletalMeshEditingCache::HandleSetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 692 · function

```
void USkeletalMeshEditingCache::HandleSetMorphTargetAutoFill(FName Name,bool bAutoFill,float PreviousOverrideWeight)
```

AST · строки 692–728

```
694 Вызывает Modify()
696 Если (bAutoFill)
698   Вызывает MorphTargetOverrides.Remove(Name)
700 Иначе
702   Вызывает MorphTargetOverrides.Emplace(Name, PreviousOverrideWeight)
705 Если (UDebugSkelMeshComponent* Mesh = GetDebugSkelMeshComponent())
707   Объявляет — FName OriginalMorphTargetName = EditingMeshComponent->GetMorphTargetChangeTracker().GetOriginalMorphTargetName(Name);
708   Если (OriginalMorphTargetName != NAME_None)
710     Если (GUndo)
712       Вызывает Mesh->SetFlags(RF_Transactional)
713       Вызывает Mesh->Modify()
716     Если (bAutoFill)
718       Объявляет — constexpr bool bRemoveZeroWeight = true;
719       Вызывает Mesh->SetMorphTarget(OriginalMorphTargetName, 0.0f, bRemoveZeroWeight)
721     Иначе
723       Объявляет — constexpr bool bRemoveZeroWeight = false;
724       Вызывает Mesh->SetMorphTarget(OriginalMorphTargetName, MorphTargetOverrides[Name], bRemoveZeroWeight)
```

<a id="sym-97325"></a>

## USkeletalMeshEditingCache::HandleMorphTargetEdited

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 730 · function

```
void USkeletalMeshEditingCache::HandleMorphTargetEdited(FName MorphTarget)
```

Передаёт управление EditingMeshComponent->MarkMorphTargetEdited с аргументами MorphTarget. Сам вызов записан как отдельная инструкция.

AST · строки 730–733

```
732 Вызывает EditingMeshComponent->MarkMorphTargetEdited(MorphTarget)
```

<a id="sym-97326"></a>

## USkeletalMeshEditingCache::OverrideMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 735 · function

```
void USkeletalMeshEditingCache::OverrideMorphTargetWeight(FName MorphTarget,float Weight)
```

Передаёт управление HandleSetMorphTargetWeight с аргументами MorphTarget, Weight. Сам вызов записан как отдельная инструкция.

AST · строки 735–738

```
737 Вызывает HandleSetMorphTargetWeight(MorphTarget, Weight)
```

<a id="sym-97327"></a>

## USkeletalMeshEditingCache::ClearMorphTargetOverride

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 740 · function

```
void USkeletalMeshEditingCache::ClearMorphTargetOverride(FName MorphTarget)
```

AST · строки 740–748

```
742 Если (MorphTarget != NAME_None)
744   Объявляет — constexpr bool bAutoFill = true;
745   Объявляет — constexpr float DummyWeight = 0.0f;
746   Вызывает HandleSetMorphTargetAutoFill(MorphTarget, bAutoFill, DummyWeight)
```

<a id="sym-97328"></a>

## USkeletalMeshEditingCache::AddMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 750 · function

```
FName USkeletalMeshEditingCache::AddMorphTarget(FName InName)
```

Возвращает результат EditingMeshComponent->AddMorphTarget с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–753

```
752 Возвращает EditingMeshComponent->AddMorphTarget(InName)
```

<a id="sym-97329"></a>

## USkeletalMeshEditingCache::AddMorphTargetsIfMissing

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 755 · function

```
TArray<FName> USkeletalMeshEditingCache::AddMorphTargetsIfMissing(const TArray<FName> & Names)
```

Возвращает результат EditingMeshComponent->AddMorphTargetsIfMissing с аргументами Names. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает EditingMeshComponent->AddMorphTargetsIfMissing(Names)
```

<a id="sym-97330"></a>

## USkeletalMeshEditingCache::RenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 760 · function

```
FName USkeletalMeshEditingCache::RenameMorphTarget(FName InOldName,FName InNewName)
```

AST · строки 760–772

```
762 Объявляет — FName MorphTarget = EditingMeshComponent->RenameMorphTarget(InOldName, InNewName);
764 Если (float* OverrideWeight = MorphTargetOverrides.Find(InOldName))
766   Объявляет — float SavedWeight = *OverrideWeight;
767   Вызывает ClearMorphTargetOverride(InOldName)
768   Вызывает OverrideMorphTargetWeight(InNewName, SavedWeight)
771 Возвращает MorphTarget
```

<a id="sym-97331"></a>

## USkeletalMeshEditingCache::RemoveMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 774 · function

```
void USkeletalMeshEditingCache::RemoveMorphTargets(const TArray<FName> & InNames)
```

AST · строки 774–782

```
776 Вызывает EditingMeshComponent->RemoveMorphTargets(InNames)
778 Перебор — for (const FName& Name : InNames)
780   Вызывает ClearMorphTargetOverride(Name)
```

<a id="sym-97332"></a>

## USkeletalMeshEditingCache::DuplicateMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 784 · function

```
TArray<FName> USkeletalMeshEditingCache::DuplicateMorphTargets(const TArray<FName> & InNames)
```

Возвращает результат EditingMeshComponent->DuplicateMorphTargets с аргументами InNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает EditingMeshComponent->DuplicateMorphTargets(InNames)
```

<a id="sym-97333"></a>

## USkeletalMeshEditingCache::MirrorMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 789 · function

```
void USkeletalMeshEditingCache::MirrorMorphTargets(const TArray<FName> & InNames)
```

Передаёт управление EditingMeshComponent->MirrorMorphTargets с аргументами InNames. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает EditingMeshComponent->MirrorMorphTargets(InNames)
```

<a id="sym-97334"></a>

## USkeletalMeshEditingCache::FlipMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 794 · function

```
void USkeletalMeshEditingCache::FlipMorphTargets(const TArray<FName> & InNames)
```

Передаёт управление EditingMeshComponent->FlipMorphTargets с аргументами InNames. Сам вызов записан как отдельная инструкция.

AST · строки 794–797

```
796 Вызывает EditingMeshComponent->FlipMorphTargets(InNames)
```

<a id="sym-97335"></a>

## USkeletalMeshEditingCache::MergeMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 799 · function

```
FName USkeletalMeshEditingCache::MergeMorphTargets(const TArray<FName> & InNames)
```

Возвращает результат EditingMeshComponent->MergeMorphTargets с аргументами InNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–802

```
801 Возвращает EditingMeshComponent->MergeMorphTargets(InNames)
```

<a id="sym-97336"></a>

## USkeletalMeshEditingCache::ApplyCurrentWeightToMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 804 · function

```
void USkeletalMeshEditingCache::ApplyCurrentWeightToMorphTarget(FName InName)
```

AST · строки 804–813

```
806 Объявляет — const float CurrentWeight = GetMorphTargetWeight(InName);
807 Если (FMath::IsNearlyEqual(CurrentWeight, 1.0f))
809   Завершает вызов без значения
811 Вызывает EditingMeshComponent->ApplyWeightToMorphTarget(InName, CurrentWeight)
812 Вызывает OverrideMorphTargetWeight(InName, 1.0f)
```

<a id="sym-97337"></a>

## USkeletalMeshEditingCache::GenerateFlippedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 815 · function

```
void USkeletalMeshEditingCache::GenerateFlippedMorphTargets(const TArray<TPair<FName,FName>> & InPairs)
```

Передаёт управление EditingMeshComponent->GenerateFlippedMorphTargets с аргументами InPairs. Сам вызов записан как отдельная инструкция.

AST · строки 815–818

```
817 Вызывает EditingMeshComponent->GenerateFlippedMorphTargets(InPairs)
```

<a id="sym-97338"></a>

## USkeletalMeshEditingCache::GetBaseMeshSymmetry

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 820 · function

```
const UE::Geometry::FMeshPlanarSymmetry * USkeletalMeshEditingCache::GetBaseMeshSymmetry()
```

AST · строки 820–823

```
822 Возвращает EditingMeshComponent ? EditingMeshComponent->GetBaseMeshSymmetry() : nullptr
```

<a id="sym-97339"></a>

## USkeletalMeshEditingCache::HandleGeometryUpdate

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 825 · function

```
void USkeletalMeshEditingCache::HandleGeometryUpdate(const FDynamicMesh3 & InMesh,FName MorphTargetName)
```

AST · строки 825–840

```
827 Объявляет — using namespace SkeletalMeshToolsHelper;
829 Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = GetComponentSpaceBoneTransforms();
830 Объявляет — const TArray<FTransform>& ComponentSpaceTransformsRefPose = GetComponentSpaceBoneTransformsRefPose();
832 Объявляет — TArray<FMatrix> BoneMatrices = ComputeBoneMatrices( ComponentSpaceTransformsRefPose, ComponentSpaceTransforms );
837 Объявляет — TMap<FName, float> MorphTargetWeights = GetMorphTargetWeights();
839 Вызывает EditingMeshComponent->HandleGeometryUpdate(MorphTargetName, InMesh, BoneMatrices, MorphTargetWeights, GetIsolationSubmesh())
```

<a id="sym-97340"></a>

## USkeletalMeshEditingCache::GetSkeletonPoser

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 842 · function

```
URefSkeletonPoser * USkeletalMeshEditingCache::GetSkeletonPoser() const
```

AST · строки 842–845

```
844 Возвращает RefSkeletonPoser
```

<a id="sym-97341"></a>

## USkeletalMeshEditingCache::GetComponentSpaceBoneTransformsRefPose

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 848 · function

```
const TArray<FTransform> & USkeletalMeshEditingCache::GetComponentSpaceBoneTransformsRefPose() const
```

Возвращает результат EditingMeshComponent->GetComponentSpaceBoneTransformsRefPose без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 848–851

```
850 Возвращает EditingMeshComponent->GetComponentSpaceBoneTransformsRefPose()
```

<a id="sym-97342"></a>

## USkeletalMeshEditingCache::GetSkeletalMeshComponentMorphTargetWeights

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 853 · function

```
const TMap<FName,float> & USkeletalMeshEditingCache::GetSkeletalMeshComponentMorphTargetWeights() const
```

Границы Ctags · строки 853–857

```
855 Объявляет — UAnimInstance* AnimInstance = SkeletalMeshComponent->GetAnimInstance();
856 Возвращает AnimInstance->GetAnimationCurveList(EAnimCurveType::MorphTargetCurve)
```

<a id="sym-97343"></a>

## USkeletalMeshEditingCache::DeformPreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 859 · function

```
void USkeletalMeshEditingCache::DeformPreviewMesh(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights)
```

AST · строки 859–921

```
861 Если (!PreviewMesh->IsVisible())
863   Завершает вызов без значения
866 Если (ComponentSpaceTransforms.IsEmpty())
868   Завершает вызов без значения
871 Если (GetComponentSpaceBoneTransformsRefPose().Num() != ComponentSpaceTransforms.Num())
873   Завершает вызов без значения
876 Объявляет — using namespace UE::Geometry;
877 Объявляет — using namespace SkeletalMeshToolsHelper;
879 Объявляет — TArray<FMatrix> BoneMatrices = ComputeBoneMatrices(GetComponentSpaceBoneTransformsRefPose(), ComponentSpaceTransforms);
881 Объявляет — FDynamicMesh3& EditingMesh = *EditingMeshComponent->GetMesh();
884 Объявляет — const FDynamicSubmesh3* Submesh = GetIsolationSubmesh();
885 Объявляет — TArray<int32> IsolatedVertArray;
886 Если (Submesh)
888   Объявляет — const int32 NumSubmeshVerts = Submesh->GetSubmesh().VertexCount();
889   Вызывает IsolatedVertArray.Reserve(NumSubmeshVerts)
890   Перебор — for (int32 SubVID : Submesh->GetSubmesh().VertexIndicesItr())
892     Вызывает IsolatedVertArray.Add(Submesh->MapVertexToBaseMesh(SubVID))
896 Объявляет — auto DeformPreviewMeshFunc = [&](FDynamicMesh3& VisualMesh) { auto WriteFunc = [&](FVertInfo VertInfo, const FVector& PosedVertPos) { int32 PreviewVID = Submesh ? Submesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID; if (PreviewVID != FDynamicMesh3::InvalidID) { VisualMesh.SetVertex(PreviewVID, PosedVertPos); } }; GetPosedMesh(WriteFunc, EditingMesh, BoneMatrices, NAME_None, MorphTargetWeights, IsolatedVertArray); FMeshNormals::QuickRecomputeOverlayNormals(VisualMesh); };
911 Объявляет — constexpr bool bRebuildSpatial = false;
915 Объявляет — UDynamicMeshComponent* DynamicMeshComponent = CastChecked<UDynamicMeshComponent>(PreviewMesh->GetRootComponent());
916 Вызывает DynamicMeshComponent->EditMesh(DeformPreviewMeshFunc, EDynamicMeshComponentRenderUpdateMode::NoUpdate, EDynamicMeshChangeType::DeformationEdit, EDynamicMeshAttributeChangeFlags::VertexPositions | EDynamicMeshAttributeChangeFlags::NormalsTangents)
920 Вызывает Delegates.OnPreviewMeshDeformedEvent.Broadcast()
```

<a id="sym-97344"></a>

## USkeletalMeshEditingCache::DeformPreviewMesh::__anondb61305c0c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 897 · function

```
USkeletalMeshEditingCache::DeformPreviewMesh::__anondb61305c0c02(FDynamicMesh3& VisualMesh)
```

Лямбда AST · строки 897–909

```
896 Захват лямбды — [&]
898 Объявляет — auto WriteFunc = [&](FVertInfo VertInfo, const FVector& PosedVertPos) { int32 PreviewVID = Submesh ? Submesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID; if (PreviewVID != FDynamicMesh3::InvalidID) { VisualMesh.SetVertex(PreviewVID, PosedVertPos); } };
907 Вызывает GetPosedMesh(WriteFunc, EditingMesh, BoneMatrices, NAME_None, MorphTargetWeights, IsolatedVertArray)
908 Вызывает FMeshNormals::QuickRecomputeOverlayNormals(VisualMesh)
```

<a id="sym-97345"></a>

## USkeletalMeshEditingCache::DeformPreviewMesh::__anondb61305c0c02::__anondb61305c0d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 899 · function

```
USkeletalMeshEditingCache::DeformPreviewMesh::__anondb61305c0c02::__anondb61305c0d02(FVertInfo VertInfo, const FVector& PosedVertPos)
```

Лямбда AST · строки 899–905

```
898 Захват лямбды — [&]
900 Объявляет — int32 PreviewVID = Submesh ? Submesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID;
901 Если (PreviewVID != FDynamicMesh3::InvalidID)
903   Вызывает VisualMesh.SetVertex(PreviewVID, PosedVertPos)
```

<a id="sym-97346"></a>

## USkeletalMeshEditingCache::UpdateSelectedBoneIndices

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 923 · function

```
void USkeletalMeshEditingCache::UpdateSelectedBoneIndices()
```

AST · строки 923–930

```
925 Вызывает SelectedBoneIndices.Reset()
926 Перебор — for (const FName Name: SelectedBoneNames)
928   Вызывает SelectedBoneIndices.Add(GetEditingMeshComponent()->GetRefSkeleton().FindRawBoneIndex(Name))
```

<a id="sym-97347"></a>

## USkeletalMeshEditingCache::SetSkeletalMeshSkeletonDrawMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 932 · function

```
void USkeletalMeshEditingCache::SetSkeletalMeshSkeletonDrawMode(ESkeletonDrawMode DrawMode) const
```

AST · строки 932–938

```
934 Если (UDebugSkelMeshComponent* DebugSkelMeshComponent = GetDebugSkelMeshComponent())
936   Записывает в DebugSkelMeshComponent->SkeletonDrawMode значение DrawMode
```

<a id="sym-97348"></a>

## USkeletalMeshEditingCache::GetCurrentSkeletonDrawMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 940 · function

```
ESkeletonDrawMode USkeletalMeshEditingCache::GetCurrentSkeletonDrawMode() const
```

AST · строки 940–943

```
942 Возвращает CacheSkeletonDrawMode
```

<a id="sym-97349"></a>

## USkeletalMeshEditingCache::GetDefaultBoneColor

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 945 · function

```
FLinearColor USkeletalMeshEditingCache::GetDefaultBoneColor(int32 InBoneIndex) const
```

AST · строки 945–964

```
951 Если (GetCurrentSkeletonDrawMode() == ESkeletonDrawMode::GreyedOut)
953   Возвращает GetDefault<UPersonaOptions>()->DisabledBoneColor
957 Если (!GetDefault<UPersonaOptions>()->bShowBoneColors)
959   Возвращает GetDefault<UPersonaOptions>()->DefaultBoneColor
963 Возвращает SkeletalDebugRendering::GetSemiRandomColorForBone(InBoneIndex)
```

<a id="sym-97350"></a>

## USkeletalMeshEditingCache::GetDebugSkelMeshComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 966 · function

```
UDebugSkelMeshComponent * USkeletalMeshEditingCache::GetDebugSkelMeshComponent() const
```

AST · строки 966–969

```
968 Возвращает Cast<UDebugSkelMeshComponent>(SkeletalMeshComponent)
```

<a id="sym-97351"></a>

## USkeletalMeshEditingCache::GetIsolatedTriangles

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 974 · function

```
const TArray<int32> & USkeletalMeshEditingCache::GetIsolatedTriangles() const
```

Границы Ctags · строки 974–977

```
976 Возвращает IsolatedTrianglesFromFullMesh
```

<a id="sym-97352"></a>

## USkeletalMeshEditingCache::HasIsolation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 979 · function

```
bool USkeletalMeshEditingCache::HasIsolation() const
```

AST · строки 979–982

```
981 Возвращает !IsolatedTrianglesFromFullMesh.IsEmpty()
```

<a id="sym-97353"></a>

## USkeletalMeshEditingCache::GetIsolationSubmesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 984 · function

```
const UE::Geometry::FDynamicSubmesh3 * USkeletalMeshEditingCache::GetIsolationSubmesh() const
```

AST · строки 984–987

```
986 Возвращает IsolationSubmesh.IsSet() ? &IsolationSubmesh.GetValue() : nullptr
```

<a id="sym-97354"></a>

## USkeletalMeshEditingCache::ComputeIsolatedTriangles

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 991 · function

```
bool USkeletalMeshEditingCache::ComputeIsolatedTriangles(EIsolationOperation Operation,const UE::Geometry::FGeometrySelection & Selection,TArray<int32> & OutFullMeshTriangles) const
```

AST · строки 991–1051

```
996 Объявляет — using namespace UE::Geometry;
999 Объявляет — TSet<int32> SelectedTriIDs;
1000 Вызывает GetEditingMeshComponent()->ProcessMesh([&](const FDynamicMesh3& EditingMesh) { EnumerateSelectionTriangles(Selection, EditingMesh, [&SelectedTriIDs](int32 TriangleID) { SelectedTriIDs.Add(TriangleID); }); })
1009 Если (SelectedTriIDs.IsEmpty())
1011   Возвращает false
1015 Вызывает OutFullMeshTriangles.Reset()
1017 Если (Operation == EIsolationOperation::Isolate)
1019   Записывает в OutFullMeshTriangles значение SelectedTriIDs.Array()
1021 Иначе
1023   Если (IsolationSubmesh.IsSet())
1026     Перебор — for (int32 TriID : IsolatedTrianglesFromFullMesh)
1028       Если (!SelectedTriIDs.Contains(TriID))
1030         Вызывает OutFullMeshTriangles.Add(TriID)
1034   Иначе
1037     Вызывает GetEditingMeshComponent()->ProcessMesh([&](const FDynamicMesh3& EditingMesh) { for (int32 TriID : EditingMesh.TriangleIndicesItr()) { if (!SelectedTriIDs.Contains(TriID)) { OutFullMeshTriangles.Add(TriID); } } })
1050 Возвращает true
```

<a id="sym-97355"></a>

## USkeletalMeshEditingCache::ComputeIsolatedTriangles::__anondb61305c0e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1001 · function

```
USkeletalMeshEditingCache::ComputeIsolatedTriangles::__anondb61305c0e02(const FDynamicMesh3& EditingMesh)
```

Лямбда AST · строки 1001–1007

```
1000 Захват лямбды — [&]
1002 Вызывает EnumerateSelectionTriangles(Selection, EditingMesh, [&SelectedTriIDs](int32 TriangleID) { SelectedTriIDs.Add(TriangleID); })
```

<a id="sym-97356"></a>

## USkeletalMeshEditingCache::ComputeIsolatedTriangles::__anondb61305c0e02::__anondb61305c0f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1004 · function

```
USkeletalMeshEditingCache::ComputeIsolatedTriangles::__anondb61305c0e02::__anondb61305c0f02(int32 TriangleID)
```

Лямбда AST · строки 1004–1006

```
1003 Захват лямбды — [&SelectedTriIDs]
1005 Вызывает SelectedTriIDs.Add(TriangleID)
```

<a id="sym-97357"></a>

## USkeletalMeshEditingCache::ComputeIsolatedTriangles::__anondb61305c1002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1038 · function

```
USkeletalMeshEditingCache::ComputeIsolatedTriangles::__anondb61305c1002(const FDynamicMesh3& EditingMesh)
```

Лямбда AST · строки 1038–1046

```
1037 Захват лямбды — [&]
1039 Перебор — for (int32 TriID : EditingMesh.TriangleIndicesItr())
1041   Если (!SelectedTriIDs.Contains(TriID))
1043     Вызывает OutFullMeshTriangles.Add(TriID)
```

<a id="sym-97358"></a>

## USkeletalMeshEditingCache::IsolateSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1055 · function

```
bool USkeletalMeshEditingCache::IsolateSelection(const UE::Geometry::FGeometrySelection & InSelection)
```

AST · строки 1055–1065

```
1057 Объявляет — TArray<int32> NewTriangles;
1058 Если (!ComputeIsolatedTriangles(EIsolationOperation::Isolate, InSelection, NewTriangles))
1060   Возвращает false
1063 Вызывает SetTriangleIsolation(MoveTemp(NewTriangles))
1064 Возвращает true
```

<a id="sym-97359"></a>

## USkeletalMeshEditingCache::HideSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1067 · function

```
bool USkeletalMeshEditingCache::HideSelection(const UE::Geometry::FGeometrySelection & InSelection)
```

AST · строки 1067–1078

```
1069 Объявляет — TArray<int32> NewTriangles;
1070 Если (!ComputeIsolatedTriangles(EIsolationOperation::Hide, InSelection, NewTriangles))
1072   Возвращает false
1075 Вызывает SetTriangleIsolation(MoveTemp(NewTriangles))
1077 Возвращает true
```

<a id="sym-97360"></a>

## USkeletalMeshEditingCache::ShowFullMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1080 · function

```
bool USkeletalMeshEditingCache::ShowFullMesh(bool bSaveIsolation)
```

AST · строки 1080–1094

```
1082 Если (!HasIsolation())
1084   Возвращает false
1087 Если (bSaveIsolation)
1089   Записывает в SavedIsolationTriangles значение IsolatedTrianglesFromFullMesh
1092 Вызывает SetTriangleIsolation({})
1093 Возвращает true
```

<a id="sym-97361"></a>

## USkeletalMeshEditingCache::HasSavedIsolation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1096 · function

```
bool USkeletalMeshEditingCache::HasSavedIsolation() const
```

Возвращает результат SavedIsolationTriangles.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1096–1099

```
1098 Возвращает SavedIsolationTriangles.IsSet()
```

<a id="sym-97362"></a>

## USkeletalMeshEditingCache::GetSavedIsolationTriangles

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1101 · function

```
const TArray<int32> & USkeletalMeshEditingCache::GetSavedIsolationTriangles() const
```

Границы Ctags · строки 1101–1105

```
1103 Объявляет — static const TArray<int32> Empty;
1104 Возвращает SavedIsolationTriangles.IsSet() ? SavedIsolationTriangles.GetValue() : Empty
```

<a id="sym-97363"></a>

## USkeletalMeshEditingCache::RestoreSavedIsolation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1107 · function

```
void USkeletalMeshEditingCache::RestoreSavedIsolation()
```

AST · строки 1107–1114

```
1109 Если (SavedIsolationTriangles.IsSet())
1111   Вызывает SetTriangleIsolation(MoveTemp(SavedIsolationTriangles.GetValue()))
1112   Вызывает SavedIsolationTriangles.Reset()
```

<a id="sym-97364"></a>

## USkeletalMeshEditingCache::DiscardSavedIsolation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1116 · function

```
void USkeletalMeshEditingCache::DiscardSavedIsolation()
```

Передаёт управление SavedIsolationTriangles.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1116–1119

```
1118 Вызывает SavedIsolationTriangles.Reset()
```

<a id="sym-97365"></a>

## USkeletalMeshEditingCache::ConvertIsolationForTopologyMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1121 · function

```
bool USkeletalMeshEditingCache::ConvertIsolationForTopologyMode(UE::Geometry::EGeometryTopologyType NewTopologyType)
```

AST · строки 1121–1160

```
1123 Объявляет — using namespace UE::Geometry;
1125 Если (!HasIsolation())
1127   Возвращает false
1130 Если (NewTopologyType != EGeometryTopologyType::Polygroup)
1133   Возвращает false
1136 Объявляет — const FGroupTopology& FullMeshTopology = GetEditingMeshComponent()->GetGroupTopology();
1139 Объявляет — TSet<int32> TouchedGroupIDs;
1140 Перебор — for (int32 TriID : IsolatedTrianglesFromFullMesh)
1142   Вызывает TouchedGroupIDs.Add(FullMeshTopology.GetGroupID(TriID))
1146 Объявляет — TArray<int32> ExpandedTriangles;
1147 Перебор — for (int32 GroupID : TouchedGroupIDs)
1149   Вызывает ExpandedTriangles.Append(FullMeshTopology.GetGroupTriangles(GroupID))
1152 Если (ExpandedTriangles.Num() == IsolatedTrianglesFromFullMesh.Num())
1155   Возвращает false
1158 Вызывает SetTriangleIsolation(MoveTemp(ExpandedTriangles))
1159 Возвращает true
```

<a id="sym-97366"></a>

## __anondb61305c1111::FGeometryIsolationChange::Apply

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1172 · function

```
void __anondb61305c1111::FGeometryIsolationChange::Apply(UObject * Object)
```

AST · строки 1172–1178

```
1174 Если (USkeletalMeshEditingCache* Cache = Cast<USkeletalMeshEditingCache>(Object))
1176   Вызывает Cache->SetTriangleIsolation(TrianglesAfter)
```

<a id="sym-97367"></a>

## __anondb61305c1111::FGeometryIsolationChange::Revert

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1180 · function

```
void __anondb61305c1111::FGeometryIsolationChange::Revert(UObject * Object)
```

AST · строки 1180–1186

```
1182 Если (USkeletalMeshEditingCache* Cache = Cast<USkeletalMeshEditingCache>(Object))
1184   Вызывает Cache->SetTriangleIsolation(TrianglesBefore)
```

<a id="sym-97368"></a>

## __anondb61305c1111::FGeometryIsolationChange::ToString

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1188 · function

```
FString __anondb61305c1111::FGeometryIsolationChange::ToString() const
```

Возвращает результат TEXT с аргументами "Geometry Isolation Change". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1188–1191

```
1190 Возвращает TEXT("Geometry Isolation Change")
```

<a id="sym-97369"></a>

## USkeletalMeshEditingCache::SetTriangleIsolation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1195 · function

```
void USkeletalMeshEditingCache::SetTriangleIsolation(TArray<int32> InFullMeshTriangles)
```

AST · строки 1195–1223

```
1197 Объявляет — using namespace UE::Geometry;
1199 Объявляет — TArray<int32> OldTriangles = MoveTemp(IsolatedTrianglesFromFullMesh);
1202 Записывает в IsolatedTrianglesFromFullMesh значение MoveTemp(InFullMeshTriangles)
1203 Вызывает IsolationSubmesh.Reset()
1204 Если (!IsolatedTrianglesFromFullMesh.IsEmpty())
1206   Вызывает GetEditingMeshComponent()->ProcessMesh([this](const FDynamicMesh3& FullMesh) { IsolationSubmesh = FDynamicSubmesh3(&FullMesh, IsolatedTrianglesFromFullMesh); })
1212 Вызывает RebuildPreviewMesh()
1213 Вызывает OnIsolationChanged.Broadcast()
1216 Если (TransactionsAPI && !GIsTransacting)
1218   Объявляет — TUniquePtr<FGeometryIsolationChange> Change = MakeUnique<FGeometryIsolationChange>();
1219   Записывает в Change->TrianglesBefore значение MoveTemp(OldTriangles)
1220   Записывает в Change->TrianglesAfter значение IsolatedTrianglesFromFullMesh
1221   Вызывает TransactionsAPI->AppendChange(this, MoveTemp(Change), LOCTEXT("IsolationChange", "Isolation Change"))
```

<a id="sym-97370"></a>

## USkeletalMeshEditingCache::SetTriangleIsolation::__anondb61305c1202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1207 · function

```
USkeletalMeshEditingCache::SetTriangleIsolation::__anondb61305c1202(const FDynamicMesh3& FullMesh)
```

Лямбда AST · строки 1207–1209

```
1206 Захват лямбды — [this]
1208 Записывает в IsolationSubmesh значение FDynamicSubmesh3(&FullMesh, IsolatedTrianglesFromFullMesh)
```

<a id="sym-97371"></a>

## USkeletalMeshEditingCache::RequestDeformPreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1225 · function

```
void USkeletalMeshEditingCache::RequestDeformPreviewMesh()
```

Выполняет присваивание bShouldDeformPreviewMesh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1225–1228

```
1227 Записывает в bShouldDeformPreviewMesh значение true
```

<a id="sym-97372"></a>

## USkeletalMeshEditingCache::RebuildPreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1230 · function

```
void USkeletalMeshEditingCache::RebuildPreviewMesh()
```

AST · строки 1230–1241

```
1232 Объявляет — using namespace UE::Geometry;
1234 Вызывает GetEditingMeshComponent()->ProcessMesh([&](const FDynamicMesh3& FullMesh) { const FDynamicMesh3* NewPreviewMesh = IsolationSubmesh ? &IsolationSubmesh->GetSubmesh() : &FullMesh; PreviewMesh->ReplaceMesh(*NewPreviewMesh); })
1240 Вызывает RequestDeformPreviewMesh()
```

<a id="sym-97373"></a>

## USkeletalMeshEditingCache::RebuildPreviewMesh::__anondb61305c1302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.cpp, строка 1235 · function

```
USkeletalMeshEditingCache::RebuildPreviewMesh::__anondb61305c1302(const FDynamicMesh3& FullMesh)
```

Лямбда AST · строки 1235–1238

```
1234 Захват лямбды — [&]
1236 Объявляет — const FDynamicMesh3* NewPreviewMesh = IsolationSubmesh ? &IsolationSubmesh->GetSubmesh() : &FullMesh;
1237 Вызывает PreviewMesh->ReplaceMesh(*NewPreviewMesh)
```

<a id="sym-97374"></a>

## FSkeletalMeshEditingCacheNotifier::FSkeletalMeshEditingCacheNotifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 58 · prototype

```
FSkeletalMeshEditingCacheNotifier::FSkeletalMeshEditingCacheNotifier(USkeletalMeshEditingCache * InEditingCahe)
```

[Разбор связанной реализации](symbols-0098.md#sym-97278)

<a id="sym-97375"></a>

## FSkeletalMeshEditingCacheNotifier::HandleNotification

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 59 · prototype

```
void FSkeletalMeshEditingCacheNotifier::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-0098.md#sym-97279)

<a id="sym-97376"></a>

## USkeletalMeshEditingCache::DECLARE_DELEGATE_OneParam

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 71 · prototype

```
USkeletalMeshEditingCache::DECLARE_DELEGATE_OneParam(FToggleSkeletalMeshBoneManipulation,bool)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (FToggleSkeletalMeshBoneManipulation,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-97377"></a>

## USkeletalMeshEditingCache::DECLARE_DELEGATE_RetVal

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 72 · prototype

```
USkeletalMeshEditingCache::DECLARE_DELEGATE_RetVal(bool,FIsSkeletalMeshBoneManipulationEnabled)
```

Явное объявление · строки 72–72

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsSkeletalMeshBoneManipulationEnabled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-97378"></a>

## USkeletalMeshEditingCache::DECLARE_DELEGATE_RetVal

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 73 · prototype

```
USkeletalMeshEditingCache::DECLARE_DELEGATE_RetVal(TSharedPtr<ISkeletalMeshNotifier>,FOnGetSkeletalMeshSkeletonNotifier)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<ISkeletalMeshNotifier>,FOnGetSkeletalMeshSkeletonNotifier). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-97379"></a>

## USkeletalMeshEditingCache::Spawn

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 85 · prototype

```
void USkeletalMeshEditingCache::Spawn(UWorld * World,USkeletalMeshComponent * SkeletalMeshComponent,EMeshLODIdentifier LOD,const FDelegates & InDelegates,IToolsContextTransactionsAPI * InTransactionsAPI)
```

[Разбор связанной реализации](symbols-0098.md#sym-97280)

<a id="sym-97380"></a>

## USkeletalMeshEditingCache::GetLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 86 · prototype

```
EMeshLODIdentifier USkeletalMeshEditingCache::GetLOD() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97292)

<a id="sym-97381"></a>

## USkeletalMeshEditingCache::Destroy

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 88 · prototype

```
void USkeletalMeshEditingCache::Destroy()
```

[Разбор связанной реализации](symbols-0098.md#sym-97293)

<a id="sym-97382"></a>

## USkeletalMeshEditingCache::ApplyChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 90 · prototype

```
void USkeletalMeshEditingCache::ApplyChanges()
```

[Разбор связанной реализации](symbols-0098.md#sym-97294)

<a id="sym-97383"></a>

## USkeletalMeshEditingCache::DiscardChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 92 · prototype

```
void USkeletalMeshEditingCache::DiscardChanges()
```

[Разбор связанной реализации](symbols-0098.md#sym-97295)

<a id="sym-97384"></a>

## USkeletalMeshEditingCache::HandleComponentChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 94 · prototype

```
void USkeletalMeshEditingCache::HandleComponentChanged()
```

[Разбор связанной реализации](symbols-0098.md#sym-97296)

<a id="sym-97385"></a>

## USkeletalMeshEditingCache::HandleSkeletonChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 95 · prototype

```
void USkeletalMeshEditingCache::HandleSkeletonChanged()
```

[Разбор связанной реализации](symbols-0098.md#sym-97297)

<a id="sym-97386"></a>

## USkeletalMeshEditingCache::Tick

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 97 · prototype

```
void USkeletalMeshEditingCache::Tick()
```

[Разбор связанной реализации](symbols-0098.md#sym-97298)

<a id="sym-97387"></a>

## USkeletalMeshEditingCache::HandleClick

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 98 · prototype

```
bool USkeletalMeshEditingCache::HandleClick(HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-0098.md#sym-97299)

<a id="sym-97388"></a>

## USkeletalMeshEditingCache::Render

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 99 · prototype

```
void USkeletalMeshEditingCache::Render(FPrimitiveDrawInterface * PDI,TFunction<void (FSkelDebugDrawConfig &)> OverrideBoneDrawConfigFunc)
```

[Разбор связанной реализации](symbols-0098.md#sym-97300)

<a id="sym-97389"></a>

## USkeletalMeshEditingCache::DrawHUD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 100 · prototype

```
void USkeletalMeshEditingCache::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0098.md#sym-97301)

<a id="sym-97390"></a>

## USkeletalMeshEditingCache::GetNotifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 102 · prototype

```
TSharedPtr<ISkeletalMeshNotifier> USkeletalMeshEditingCache::GetNotifier()
```

[Разбор связанной реализации](symbols-0098.md#sym-97302)

<a id="sym-97391"></a>

## USkeletalMeshEditingCache::HandleNotification

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 103 · prototype

```
void USkeletalMeshEditingCache::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-0098.md#sym-97303)

<a id="sym-97392"></a>

## USkeletalMeshEditingCache::ToggleForceEnableDynamicMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 105 · prototype

```
void USkeletalMeshEditingCache::ToggleForceEnableDynamicMesh(bool bEnable)
```

[Разбор связанной реализации](symbols-0098.md#sym-97304)

<a id="sym-97393"></a>

## USkeletalMeshEditingCache::GetEditingMeshComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 107 · prototype

```
USkeletalMeshBackedDynamicMeshComponent * USkeletalMeshEditingCache::GetEditingMeshComponent() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97305)

<a id="sym-97394"></a>

## USkeletalMeshEditingCache::GetPreviewMeshComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 108 · prototype

```
UPrimitiveComponent * USkeletalMeshEditingCache::GetPreviewMeshComponent() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97306)

<a id="sym-97395"></a>

## USkeletalMeshEditingCache::GetComponentSpaceBoneTransforms

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 109 · prototype

```
const TArray<FTransform> & USkeletalMeshEditingCache::GetComponentSpaceBoneTransforms() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97309)

<a id="sym-97396"></a>

## USkeletalMeshEditingCache::GetTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 110 · prototype

```
FTransform USkeletalMeshEditingCache::GetTransform()
```

[Разбор связанной реализации](symbols-0098.md#sym-97310)

<a id="sym-97397"></a>

## USkeletalMeshEditingCache::ToggleBoneManipulation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 112 · prototype

```
void USkeletalMeshEditingCache::ToggleBoneManipulation(bool bEnable)
```

[Разбор связанной реализации](symbols-0098.md#sym-97311)

<a id="sym-97398"></a>

## USkeletalMeshEditingCache::SetSkeletonDrawMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 113 · prototype

```
void USkeletalMeshEditingCache::SetSkeletonDrawMode(ESkeletonDrawMode InSkeletonDrawMode)
```

[Разбор связанной реализации](symbols-0098.md#sym-97312)

<a id="sym-97399"></a>

## USkeletalMeshEditingCache::IsDynamicMeshSkeletonEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 115 · prototype

```
bool USkeletalMeshEditingCache::IsDynamicMeshSkeletonEnabled() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97314)

<a id="sym-97400"></a>

## USkeletalMeshEditingCache::IsDynamicMeshBoneManipulationEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 116 · prototype

```
bool USkeletalMeshEditingCache::IsDynamicMeshBoneManipulationEnabled() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97315)

<a id="sym-97401"></a>

## USkeletalMeshEditingCache::GetFirstSelectedBoneIndex

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 117 · prototype

```
int32 USkeletalMeshEditingCache::GetFirstSelectedBoneIndex() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97316)

<a id="sym-97402"></a>

## USkeletalMeshEditingCache::GetSelectedBones

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 118 · prototype

```
TArray<FName> USkeletalMeshEditingCache::GetSelectedBones() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97317)

<a id="sym-97403"></a>

## USkeletalMeshEditingCache::ResetDynamicMeshBoneTransforms

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 119 · prototype

```
void USkeletalMeshEditingCache::ResetDynamicMeshBoneTransforms(bool bSelectedOnly)
```

[Разбор связанной реализации](symbols-0098.md#sym-97318)

<a id="sym-97404"></a>

## USkeletalMeshEditingCache::GetMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 121 · prototype

```
TArray<FName> USkeletalMeshEditingCache::GetMorphTargets() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97319)

<a id="sym-97405"></a>

## USkeletalMeshEditingCache::GetMorphTargetWeights

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 122 · prototype

```
TMap<FName,float> USkeletalMeshEditingCache::GetMorphTargetWeights() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97320)

<a id="sym-97406"></a>

## USkeletalMeshEditingCache::GetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 123 · prototype

```
float USkeletalMeshEditingCache::GetMorphTargetWeight(FName MorphTarget) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97321)

<a id="sym-97407"></a>

## USkeletalMeshEditingCache::HandleSetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 125 · prototype

```
void USkeletalMeshEditingCache::HandleSetMorphTargetWeight(FName MorphTarget,float Weight)
```

[Разбор связанной реализации](symbols-0098.md#sym-97322)

<a id="sym-97408"></a>

## USkeletalMeshEditingCache::GetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 126 · prototype

```
bool USkeletalMeshEditingCache::GetMorphTargetAutoFill(FName MorphTarget)
```

[Разбор связанной реализации](symbols-0098.md#sym-97323)

<a id="sym-97409"></a>

## USkeletalMeshEditingCache::HandleSetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 127 · prototype

```
void USkeletalMeshEditingCache::HandleSetMorphTargetAutoFill(FName MorphTarget,bool bAutoFill,float PreviousOverrideWeight)
```

[Разбор связанной реализации](symbols-0098.md#sym-97324)

<a id="sym-97410"></a>

## USkeletalMeshEditingCache::HandleMorphTargetEdited

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 128 · prototype

```
void USkeletalMeshEditingCache::HandleMorphTargetEdited(FName MorphTarget)
```

[Разбор связанной реализации](symbols-0098.md#sym-97325)

<a id="sym-97411"></a>

## USkeletalMeshEditingCache::OverrideMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 130 · prototype

```
void USkeletalMeshEditingCache::OverrideMorphTargetWeight(FName MorphTarget,float Weight)
```

[Разбор связанной реализации](symbols-0098.md#sym-97326)

<a id="sym-97412"></a>

## USkeletalMeshEditingCache::ClearMorphTargetOverride

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 131 · prototype

```
void USkeletalMeshEditingCache::ClearMorphTargetOverride(FName MorphTarget)
```

[Разбор связанной реализации](symbols-0098.md#sym-97327)

<a id="sym-97413"></a>

## USkeletalMeshEditingCache::AddMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 133 · prototype

```
FName USkeletalMeshEditingCache::AddMorphTarget(FName InName)
```

[Разбор связанной реализации](symbols-0098.md#sym-97328)

<a id="sym-97414"></a>

## USkeletalMeshEditingCache::AddMorphTargetsIfMissing

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 134 · prototype

```
TArray<FName> USkeletalMeshEditingCache::AddMorphTargetsIfMissing(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0098.md#sym-97329)

<a id="sym-97415"></a>

## USkeletalMeshEditingCache::RenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 135 · prototype

```
FName USkeletalMeshEditingCache::RenameMorphTarget(FName InOldName,FName InNewName)
```

[Разбор связанной реализации](symbols-0098.md#sym-97330)

<a id="sym-97416"></a>

## USkeletalMeshEditingCache::RemoveMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 136 · prototype

```
void USkeletalMeshEditingCache::RemoveMorphTargets(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0098.md#sym-97331)

<a id="sym-97417"></a>

## USkeletalMeshEditingCache::DuplicateMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 137 · prototype

```
TArray<FName> USkeletalMeshEditingCache::DuplicateMorphTargets(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0098.md#sym-97332)

<a id="sym-97418"></a>

## USkeletalMeshEditingCache::MirrorMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 138 · prototype

```
void USkeletalMeshEditingCache::MirrorMorphTargets(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0098.md#sym-97333)

<a id="sym-97419"></a>

## USkeletalMeshEditingCache::FlipMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 139 · prototype

```
void USkeletalMeshEditingCache::FlipMorphTargets(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0098.md#sym-97334)

<a id="sym-97420"></a>

## USkeletalMeshEditingCache::MergeMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 140 · prototype

```
FName USkeletalMeshEditingCache::MergeMorphTargets(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0098.md#sym-97335)

<a id="sym-97421"></a>

## USkeletalMeshEditingCache::ApplyCurrentWeightToMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 141 · prototype

```
void USkeletalMeshEditingCache::ApplyCurrentWeightToMorphTarget(FName InName)
```

[Разбор связанной реализации](symbols-0098.md#sym-97336)

<a id="sym-97422"></a>

## USkeletalMeshEditingCache::GenerateFlippedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 142 · prototype

```
void USkeletalMeshEditingCache::GenerateFlippedMorphTargets(const TArray<TPair<FName,FName>> & InPairs)
```

[Разбор связанной реализации](symbols-0098.md#sym-97337)

<a id="sym-97423"></a>

## USkeletalMeshEditingCache::HandleGeometryUpdate

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 144 · prototype

```
void USkeletalMeshEditingCache::HandleGeometryUpdate(const UE::Geometry::FDynamicMesh3 & InMesh,FName MorphTargetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-97424"></a>

## USkeletalMeshEditingCache::GetBaseMeshSymmetry

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 146 · prototype

```
const UE::Geometry::FMeshPlanarSymmetry * USkeletalMeshEditingCache::GetBaseMeshSymmetry()
```

[Разбор связанной реализации](symbols-0098.md#sym-97338)

<a id="sym-97425"></a>

## USkeletalMeshEditingCache::GetSkeletonPoser

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 148 · prototype

```
URefSkeletonPoser * USkeletalMeshEditingCache::GetSkeletonPoser() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97340)

<a id="sym-97426"></a>

## USkeletalMeshEditingCache::IsolateSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 153 · prototype

```
bool USkeletalMeshEditingCache::IsolateSelection(const UE::Geometry::FGeometrySelection & InSelection)
```

[Разбор связанной реализации](symbols-0098.md#sym-97358)

Комментарий исходника

```
Geometry isolation — high-level APIs that compute
new isolation, mutate state, rebuild preview mesh
Returns false if no-op.
```

<a id="sym-97427"></a>

## USkeletalMeshEditingCache::HideSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 154 · prototype

```
bool USkeletalMeshEditingCache::HideSelection(const UE::Geometry::FGeometrySelection & InSelection)
```

[Разбор связанной реализации](symbols-0098.md#sym-97359)

<a id="sym-97428"></a>

## USkeletalMeshEditingCache::ShowFullMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 155 · prototype

```
bool USkeletalMeshEditingCache::ShowFullMesh(bool bSaveIsolation=false)
```

[Разбор связанной реализации](symbols-0098.md#sym-97360)

<a id="sym-97429"></a>

## USkeletalMeshEditingCache::ConvertIsolationForTopologyMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 159 · prototype

```
bool USkeletalMeshEditingCache::ConvertIsolationForTopologyMode(UE::Geometry::EGeometryTopologyType NewTopologyType)
```

[Разбор связанной реализации](symbols-0098.md#sym-97365)

Комментарий исходника

```
Converts isolation triangles when switching topology modes (e.g. expands to full polygroups).
Returns false if no-op.
```

<a id="sym-97430"></a>

## USkeletalMeshEditingCache::HasIsolation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 161 · prototype

```
bool USkeletalMeshEditingCache::HasIsolation() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97352)

<a id="sym-97431"></a>

## USkeletalMeshEditingCache::GetIsolatedTriangles

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 162 · prototype

```
const TArray<int32> & USkeletalMeshEditingCache::GetIsolatedTriangles() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97351)

<a id="sym-97432"></a>

## USkeletalMeshEditingCache::GetIsolationSubmesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 163 · prototype

```
const UE::Geometry::FDynamicSubmesh3 * USkeletalMeshEditingCache::GetIsolationSubmesh() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97353)

<a id="sym-97433"></a>

## USkeletalMeshEditingCache::GetOnIsolationChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 165 · function

```
FSimpleMulticastDelegate & USkeletalMeshEditingCache::GetOnIsolationChanged()
```

Границы Ctags · строки 165–165

```
165 Возвращает OnIsolationChanged
```

<a id="sym-97434"></a>

## USkeletalMeshEditingCache::HasSavedIsolation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 168 · prototype

```
bool USkeletalMeshEditingCache::HasSavedIsolation() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97361)

Комментарий исходника

```
Saved isolation — allows temporarily showing full mesh and restoring later (e.g. during tool use)
```

<a id="sym-97435"></a>

## USkeletalMeshEditingCache::GetSavedIsolationTriangles

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 169 · prototype

```
const TArray<int32> & USkeletalMeshEditingCache::GetSavedIsolationTriangles() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97362)

<a id="sym-97436"></a>

## USkeletalMeshEditingCache::RestoreSavedIsolation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 170 · prototype

```
void USkeletalMeshEditingCache::RestoreSavedIsolation()
```

[Разбор связанной реализации](symbols-0098.md#sym-97363)

<a id="sym-97437"></a>

## USkeletalMeshEditingCache::DiscardSavedIsolation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 171 · prototype

```
void USkeletalMeshEditingCache::DiscardSavedIsolation()
```

[Разбор связанной реализации](symbols-0098.md#sym-97364)

<a id="sym-97438"></a>

## USkeletalMeshEditingCache::SetTriangleIsolation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 175 · prototype

```
void USkeletalMeshEditingCache::SetTriangleIsolation(TArray<int32> InFullMeshTriangles)
```

[Разбор связанной реализации](symbols-0098.md#sym-97369)

Комментарий исходника

```
Sets isolation state and rebuilds the preview mesh. Records undo via TransactionsAPI.
```

<a id="sym-97439"></a>

## USkeletalMeshEditingCache::RequestDeformPreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 177 · prototype

```
void USkeletalMeshEditingCache::RequestDeformPreviewMesh()
```

[Разбор связанной реализации](symbols-0098.md#sym-97371)

<a id="sym-97440"></a>

## USkeletalMeshEditingCache::IsDynamicMeshEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 203 · prototype

```
bool USkeletalMeshEditingCache::IsDynamicMeshEnabled() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97313)

<a id="sym-97441"></a>

## USkeletalMeshEditingCache::HandleVisibilityChangeRequest

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 239 · prototype

```
void USkeletalMeshEditingCache::HandleVisibilityChangeRequest(bool bVisible)
```

[Разбор связанной реализации](symbols-0098.md#sym-97307)

<a id="sym-97442"></a>

## USkeletalMeshEditingCache::HandlePoseChangeDetectorEvent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 249 · prototype

```
void USkeletalMeshEditingCache::HandlePoseChangeDetectorEvent(SkeletalMeshToolsHelper::FPoseChangeDetector::FPayload Payload)
```

[Разбор связанной реализации](symbols-0098.md#sym-97308)

<a id="sym-97443"></a>

## USkeletalMeshEditingCache::GetComponentSpaceBoneTransformsRefPose

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 251 · prototype

```
const TArray<FTransform> & USkeletalMeshEditingCache::GetComponentSpaceBoneTransformsRefPose() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97341)

<a id="sym-97444"></a>

## USkeletalMeshEditingCache::GetSkeletalMeshComponentMorphTargetWeights

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 253 · prototype

```
const TMap<FName,float> & USkeletalMeshEditingCache::GetSkeletalMeshComponentMorphTargetWeights() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97342)

<a id="sym-97445"></a>

## USkeletalMeshEditingCache::DeformPreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 255 · prototype

```
void USkeletalMeshEditingCache::DeformPreviewMesh(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights)
```

[Разбор связанной реализации](symbols-0098.md#sym-97343)

<a id="sym-97446"></a>

## USkeletalMeshEditingCache::UpdateSelectedBoneIndices

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 262 · prototype

```
void USkeletalMeshEditingCache::UpdateSelectedBoneIndices()
```

[Разбор связанной реализации](symbols-0098.md#sym-97346)

<a id="sym-97447"></a>

## USkeletalMeshEditingCache::SetSkeletalMeshSkeletonDrawMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 264 · prototype

```
void USkeletalMeshEditingCache::SetSkeletalMeshSkeletonDrawMode(ESkeletonDrawMode DrawMode) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97347)

<a id="sym-97448"></a>

## USkeletalMeshEditingCache::GetCurrentSkeletonDrawMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 265 · prototype

```
ESkeletonDrawMode USkeletalMeshEditingCache::GetCurrentSkeletonDrawMode() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97348)

<a id="sym-97449"></a>

## USkeletalMeshEditingCache::GetDefaultBoneColor

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 267 · prototype

```
FLinearColor USkeletalMeshEditingCache::GetDefaultBoneColor(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97349)

<a id="sym-97450"></a>

## USkeletalMeshEditingCache::GetDebugSkelMeshComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 269 · prototype

```
UDebugSkelMeshComponent * USkeletalMeshEditingCache::GetDebugSkelMeshComponent() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97350)

<a id="sym-97451"></a>

## USkeletalMeshEditingCache::RebuildPreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 277 · prototype

```
void USkeletalMeshEditingCache::RebuildPreviewMesh()
```

[Разбор связанной реализации](symbols-0098.md#sym-97372)

<a id="sym-97452"></a>

## USkeletalMeshEditingCache::ComputeIsolatedTriangles

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditingCache.h, строка 287 · prototype

```
bool USkeletalMeshEditingCache::ComputeIsolatedTriangles(EIsolationOperation Operation,const UE::Geometry::FGeometrySelection & Selection,TArray<int32> & OutFullMeshTriangles) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97354)

<a id="sym-97453"></a>

## UE::SkeletalMeshEditorUtils::RegisterEditorContextObject

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 16 · function

```
bool UE::SkeletalMeshEditorUtils::RegisterEditorContextObject(UInteractiveToolsContext * ToolsContext)
```

Границы Ctags · строки 16–34

```
18 Если (ensure(ToolsContext))
20   Объявляет — const USkeletalMeshEditorContextObject* Found = ToolsContext->ContextObjectStore->FindContext<USkeletalMeshEditorContextObject>();
21   Если (Found)
23     Возвращает true
26   Объявляет — USkeletalMeshEditorContextObject* ContextObject = NewObject<USkeletalMeshEditorContextObject>(ToolsContext->ToolManager);
27   Если (ensure(ContextObject))
29     Вызывает ContextObject->Register(ToolsContext->ToolManager)
30     Возвращает true
33 Возвращает false
```

<a id="sym-97454"></a>

## UE::SkeletalMeshEditorUtils::UnregisterEditorContextObject

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 36 · function

```
bool UE::SkeletalMeshEditorUtils::UnregisterEditorContextObject(UInteractiveToolsContext * ToolsContext)
```

Границы Ctags · строки 36–49

```
38 Если (ensure(ToolsContext))
40   Объявляет — USkeletalMeshEditorContextObject* Found = ToolsContext->ContextObjectStore->FindContext<USkeletalMeshEditorContextObject>();
41   Если (Found != nullptr)
43     Вызывает Found->Unregister(ToolsContext->ToolManager)
44     Вызывает ToolsContext->ContextObjectStore->RemoveContextObject(Found)
46   Возвращает true
48 Возвращает false
```

<a id="sym-97455"></a>

## UE::SkeletalMeshEditorUtils::GetEditorContextObject

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 51 · function

```
USkeletalMeshEditorContextObject * UE::SkeletalMeshEditorUtils::GetEditorContextObject(UInteractiveToolsContext * ToolsContext)
```

Границы Ctags · строки 51–54

```
53 Возвращает ToolsContext->ContextObjectStore->FindContext<USkeletalMeshEditorContextObject>()
```

<a id="sym-97456"></a>

## USkeletalMeshEditorContextObject::Register

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 57 · function

```
void USkeletalMeshEditorContextObject::Register(UInteractiveToolManager * InToolManager)
```

AST · строки 57–66

```
59 Если (ensure(!bRegistered) == false)
61   Завершает вызов без значения
64 Вызывает InToolManager->GetContextObjectStore()->AddContextObject(this)
65 Записывает в bRegistered значение true
```

<a id="sym-97457"></a>

## USkeletalMeshEditorContextObject::Unregister

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 68 · function

```
void USkeletalMeshEditorContextObject::Unregister(UInteractiveToolManager * InToolManager)
```

AST · строки 68–77

```
70 Вызывает ensure(bRegistered)
72 Вызывает InToolManager->GetContextObjectStore()->RemoveContextObject(this)
74 Вызывает EditorBindings.Reset()
76 Записывает в bRegistered значение false
```

<a id="sym-97458"></a>

## USkeletalMeshEditorContextObject::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 79 · function

```
void USkeletalMeshEditorContextObject::Init(USkeletalMeshModelingToolsEditorMode * InEditorMode)
```

AST · строки 79–84

```
81 Записывает в EditorMode значение InEditorMode
83 Вызывает EditorBindings.Reset()
```

<a id="sym-97459"></a>

## USkeletalMeshEditorContextObject::GetEditingLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 86 · function

```
EMeshLODIdentifier USkeletalMeshEditorContextObject::GetEditingLOD()
```

AST · строки 86–93

```
88 Если (!EditorMode.IsValid())
90   Возвращает EMeshLODIdentifier::Default
92 Возвращает EditorMode->GetEditingLOD()
```

<a id="sym-97460"></a>

## USkeletalMeshEditorContextObject::HideSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 95 · function

```
void USkeletalMeshEditorContextObject::HideSkeleton()
```

AST · строки 95–102

```
97 Если (!EditorMode.IsValid())
99   Завершает вызов без значения
101 Вызывает EditorMode->HideSkeletonForTool()
```

<a id="sym-97461"></a>

## USkeletalMeshEditorContextObject::ShowSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 104 · function

```
void USkeletalMeshEditorContextObject::ShowSkeleton()
```

AST · строки 104–111

```
106 Если (!EditorMode.IsValid())
108   Завершает вызов без значения
110 Вызывает EditorMode->ShowSkeletonForTool()
```

<a id="sym-97462"></a>

## USkeletalMeshEditorContextObject::ToggleBoneManipulation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 113 · function

```
void USkeletalMeshEditorContextObject::ToggleBoneManipulation(bool bEnable)
```

AST · строки 113–120

```
115 Если (!EditorMode.IsValid())
117   Завершает вызов без значения
119 Вызывает EditorMode->ToggleBoneManipulation(bEnable)
```

<a id="sym-97463"></a>

## USkeletalMeshEditorContextObject::GetComponentSpaceBoneTransforms

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 122 · function

```
const TArray<FTransform> & USkeletalMeshEditorContextObject::GetComponentSpaceBoneTransforms(UToolTarget * InToolTarget)
```

Границы Ctags · строки 122–125

```
124 Возвращает EditorMode->GetCurrentEditingCache()->GetComponentSpaceBoneTransforms()
```

<a id="sym-97464"></a>

## USkeletalMeshEditorContextObject::GetEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 128 · function

```
FName USkeletalMeshEditorContextObject::GetEditingMorphTarget()
```

Возвращает результат EditorMode->GetEditingMorphTarget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает EditorMode->GetEditingMorphTarget()
```

<a id="sym-97465"></a>

## USkeletalMeshEditorContextObject::GetMorphTargetWeights

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 133 · function

```
TMap<FName,float> USkeletalMeshEditorContextObject::GetMorphTargetWeights()
```

AST · строки 133–136

```
135 Возвращает EditorMode->GetCurrentEditingCache()->GetMorphTargetWeights()
```

<a id="sym-97466"></a>

## USkeletalMeshEditorContextObject::NotifyMorphTargetEdited

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 138 · function

```
void USkeletalMeshEditorContextObject::NotifyMorphTargetEdited()
```

AST · строки 138–141

```
140 Возвращает EditorMode->GetCurrentEditingCache()->HandleMorphTargetEdited( EditorMode->GetEditingMorphTarget() )
```

<a id="sym-97467"></a>

## USkeletalMeshEditorContextObject::GetBaseMeshSymmetry

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 143 · function

```
const UE::Geometry::FMeshPlanarSymmetry * USkeletalMeshEditorContextObject::GetBaseMeshSymmetry()
```

AST · строки 143–151

```
145 Если (!EditorMode.IsValid())
147   Возвращает nullptr
149 Объявляет — USkeletalMeshEditingCache* Cache = EditorMode->GetCurrentEditingCache();
150 Возвращает Cache ? Cache->GetBaseMeshSymmetry() : nullptr
```

<a id="sym-97468"></a>

## USkeletalMeshEditorContextObject::GetIsolatedTriangles

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 153 · function

```
const TArray<int32> & USkeletalMeshEditorContextObject::GetIsolatedTriangles() const
```

Границы Ctags · строки 153–157

```
155 Объявляет — static const TArray<int32> Empty;
156 Возвращает (EditorMode.IsValid() && EditorMode->GetCurrentEditingCache()) ? EditorMode->GetCurrentEditingCache()->GetSavedIsolationTriangles() : Empty
```

<a id="sym-97469"></a>

## USkeletalMeshEditorContextObject::BindTo

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 159 · function

```
void USkeletalMeshEditorContextObject::BindTo(ISkeletalMeshEditingInterface * InEditingInterface)
```

AST · строки 159–168

```
161 Если (!InEditingInterface)
163   Завершает вызов без значения
166 Вызывает BindEditor(InEditingInterface)
167 Вызывает EditorMode->BindToolSkeletonTree(InEditingInterface)
```

<a id="sym-97470"></a>

## USkeletalMeshEditorContextObject::UnbindFrom

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 170 · function

```
void USkeletalMeshEditorContextObject::UnbindFrom(ISkeletalMeshEditingInterface * InEditingInterface)
```

AST · строки 170–182

```
172 Если (!InEditingInterface)
174   Завершает вызов без значения
177 Если (EditorMode.IsValid())
179   Вызывает EditorMode->UnbindToolSkeletonTree()
181 Вызывает UnbindEditor(InEditingInterface)
```

<a id="sym-97471"></a>

## USkeletalMeshEditorContextObject::BindInterfaceTo

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 186 · function

```
USkeletalMeshEditorContextObject::FBindData USkeletalMeshEditorContextObject::BindInterfaceTo(ISkeletalMeshEditingInterface * InInterface,TSharedPtr<ISkeletalMeshNotifier> InOtherNotifier)
```

AST · строки 186–195

```
190 Объявляет — FBindData BindData;
191 Вызывает BindData.BindScope.Reset(new FSkeletalMeshNotifierBindScope(InInterface->GetNotifier(), InOtherNotifier))
193 Возвращает BindData
```

<a id="sym-97472"></a>

## USkeletalMeshEditorContextObject::UnbindInterfaceFrom

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 197 · function

```
void USkeletalMeshEditorContextObject::UnbindInterfaceFrom(FBindData & InOutBindData)
```

Передаёт управление InOutBindData.BindScope.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–201

```
200 Вызывает InOutBindData.BindScope.Reset()
```

<a id="sym-97473"></a>

## USkeletalMeshEditorContextObject::BindEditor

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 203 · function

```
void USkeletalMeshEditorContextObject::BindEditor(ISkeletalMeshEditingInterface * InEditingInterface)
```

AST · строки 203–224

```
205 Если (!InEditingInterface || !EditorMode.IsValid())
207   Завершает вызов без значения
210 Если (EditorBindings.Contains(InEditingInterface))
212   Завершает вызов без значения
215 Объявляет — TSharedPtr<ISkeletalMeshEditorBinding> Binding = EditorMode.Pin()->GetModeBinding();
216 Если (!Binding.IsValid())
218   Завершает вызов без значения
221 Вызывает EditorBindings.Emplace(InEditingInterface, BindInterfaceTo(InEditingInterface, Binding->GetNotifier()))
223 Вызывает InEditingInterface->GetNotifier()->HandleNotification(Binding->GetSelectedBones(), ESkeletalMeshNotifyType::BonesSelected)
```

<a id="sym-97474"></a>

## USkeletalMeshEditorContextObject::UnbindEditor

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 226 · function

```
void USkeletalMeshEditorContextObject::UnbindEditor(ISkeletalMeshEditingInterface * InEditingInterface)
```

AST · строки 226–234

```
228 Если (FBindData* BindData = EditorBindings.Find(InEditingInterface))
230   Вызывает BindData->BindScope.Reset()
232   Вызывает EditorBindings.Remove(InEditingInterface)
```

<a id="sym-97475"></a>

## USkeletalMeshEditorContextObject::GetBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.cpp, строка 236 · function

```
TSharedPtr<ISkeletalMeshEditorBinding> USkeletalMeshEditorContextObject::GetBinding() const
```

AST · строки 236–239

```
238 Возвращает EditorMode.IsValid() ? EditorMode->GetModeBinding() : nullptr
```

<a id="sym-97476"></a>

## UE::SkeletalMeshEditorUtils::RegisterEditorContextObject

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 26 · prototype

```
UE_API bool UE::SkeletalMeshEditorUtils::RegisterEditorContextObject(UInteractiveToolsContext * InToolsContext)
```

[Разбор связанной реализации](symbols-0098.md#sym-97453)

<a id="sym-97477"></a>

## UE::SkeletalMeshEditorUtils::UnregisterEditorContextObject

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 27 · prototype

```
UE_API bool UE::SkeletalMeshEditorUtils::UnregisterEditorContextObject(UInteractiveToolsContext * InToolsContext)
```

[Разбор связанной реализации](symbols-0098.md#sym-97454)

<a id="sym-97478"></a>

## UE::SkeletalMeshEditorUtils::GetEditorContextObject

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 29 · prototype

```
UE_API USkeletalMeshEditorContextObject * UE::SkeletalMeshEditorUtils::GetEditorContextObject(UInteractiveToolsContext * InToolsContext)
```

[Разбор связанной реализации](symbols-0098.md#sym-97455)

<a id="sym-97479"></a>

## USkeletalMeshEditorContextObject::Register

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 45 · prototype

```
UE_API void USkeletalMeshEditorContextObject::Register(UInteractiveToolManager * InToolManager)
```

[Разбор связанной реализации](symbols-0098.md#sym-97456)

<a id="sym-97480"></a>

## USkeletalMeshEditorContextObject::Unregister

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 46 · prototype

```
UE_API void USkeletalMeshEditorContextObject::Unregister(UInteractiveToolManager * InToolManager)
```

[Разбор связанной реализации](symbols-0098.md#sym-97457)

<a id="sym-97481"></a>

## USkeletalMeshEditorContextObject::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 48 · prototype

```
UE_API void USkeletalMeshEditorContextObject::Init(USkeletalMeshModelingToolsEditorMode * InEditorMode)
```

[Разбор связанной реализации](symbols-0098.md#sym-97458)

<a id="sym-97482"></a>

## USkeletalMeshEditorContextObject::GetEditingLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 50 · prototype

```
UE_API EMeshLODIdentifier USkeletalMeshEditorContextObject::GetEditingLOD()
```

[Разбор связанной реализации](symbols-0098.md#sym-97459)

<a id="sym-97483"></a>

## USkeletalMeshEditorContextObject::HideSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 52 · prototype

```
UE_API void USkeletalMeshEditorContextObject::HideSkeleton()
```

[Разбор связанной реализации](symbols-0098.md#sym-97460)

<a id="sym-97484"></a>

## USkeletalMeshEditorContextObject::ShowSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 53 · prototype

```
UE_API void USkeletalMeshEditorContextObject::ShowSkeleton()
```

[Разбор связанной реализации](symbols-0098.md#sym-97461)

<a id="sym-97485"></a>

## USkeletalMeshEditorContextObject::ToggleBoneManipulation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 54 · prototype

```
UE_API void USkeletalMeshEditorContextObject::ToggleBoneManipulation(bool bEnable)
```

[Разбор связанной реализации](symbols-0098.md#sym-97462)

<a id="sym-97486"></a>

## USkeletalMeshEditorContextObject::GetComponentSpaceBoneTransforms

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 55 · prototype

```
UE_API const TArray<FTransform> & USkeletalMeshEditorContextObject::GetComponentSpaceBoneTransforms(UToolTarget * InToolTarget)
```

[Разбор связанной реализации](symbols-0098.md#sym-97463)

<a id="sym-97487"></a>

## USkeletalMeshEditorContextObject::GetEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 57 · prototype

```
UE_API FName USkeletalMeshEditorContextObject::GetEditingMorphTarget()
```

[Разбор связанной реализации](symbols-0098.md#sym-97464)

<a id="sym-97488"></a>

## USkeletalMeshEditorContextObject::GetMorphTargetWeights

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 58 · prototype

```
UE_API TMap<FName,float> USkeletalMeshEditorContextObject::GetMorphTargetWeights()
```

[Разбор связанной реализации](symbols-0098.md#sym-97465)

<a id="sym-97489"></a>

## USkeletalMeshEditorContextObject::NotifyMorphTargetEdited

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 59 · prototype

```
UE_API void USkeletalMeshEditorContextObject::NotifyMorphTargetEdited()
```

[Разбор связанной реализации](symbols-0098.md#sym-97466)

<a id="sym-97490"></a>

## USkeletalMeshEditorContextObject::GetBaseMeshSymmetry

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 60 · prototype

```
UE_API const UE::Geometry::FMeshPlanarSymmetry * USkeletalMeshEditorContextObject::GetBaseMeshSymmetry()
```

[Разбор связанной реализации](symbols-0098.md#sym-97467)

<a id="sym-97491"></a>

## USkeletalMeshEditorContextObject::GetIsolatedTriangles

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 61 · prototype

```
UE_API const TArray<int32> & USkeletalMeshEditorContextObject::GetIsolatedTriangles() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97468)

<a id="sym-97492"></a>

## USkeletalMeshEditorContextObject::BindTo

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 64 · prototype

```
UE_API void USkeletalMeshEditorContextObject::BindTo(ISkeletalMeshEditingInterface * InEditingInterface)
```

[Разбор связанной реализации](symbols-0098.md#sym-97469)

<a id="sym-97493"></a>

## USkeletalMeshEditorContextObject::UnbindFrom

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 65 · prototype

```
UE_API void USkeletalMeshEditorContextObject::UnbindFrom(ISkeletalMeshEditingInterface * InEditingInterface)
```

[Разбор связанной реализации](symbols-0098.md#sym-97470)

<a id="sym-97494"></a>

## USkeletalMeshEditorContextObject::GetBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 70 · prototype

```
UE_API TSharedPtr<ISkeletalMeshEditorBinding> USkeletalMeshEditorContextObject::GetBinding() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97475)

<a id="sym-97495"></a>

## USkeletalMeshEditorContextObject::BindInterfaceTo

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 78 · prototype

```
UE_API FBindData USkeletalMeshEditorContextObject::BindInterfaceTo(ISkeletalMeshEditingInterface * InInterface,TSharedPtr<ISkeletalMeshNotifier> InOtherNotifier)
```

[Разбор связанной реализации](symbols-0098.md#sym-97471)

<a id="sym-97496"></a>

## USkeletalMeshEditorContextObject::UnbindInterfaceFrom

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 82 · prototype

```
UE_API void USkeletalMeshEditorContextObject::UnbindInterfaceFrom(FBindData & InOutBindData)
```

[Разбор связанной реализации](symbols-0098.md#sym-97472)

<a id="sym-97497"></a>

## USkeletalMeshEditorContextObject::BindEditor

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 85 · prototype

```
UE_API void USkeletalMeshEditorContextObject::BindEditor(ISkeletalMeshEditingInterface * InEditingInterface)
```

[Разбор связанной реализации](symbols-0098.md#sym-97473)

<a id="sym-97498"></a>

## USkeletalMeshEditorContextObject::UnbindEditor

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshEditorUtils.h, строка 86 · prototype

```
UE_API void USkeletalMeshEditorContextObject::UnbindEditor(ISkeletalMeshEditingInterface * InEditingInterface)
```

[Разбор связанной реализации](symbols-0098.md#sym-97474)

<a id="sym-97499"></a>

## UE::SkeletalMeshGizmoUtils::RegisterTransformGizmoContextObject

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 18 · function

```
bool UE::SkeletalMeshGizmoUtils::RegisterTransformGizmoContextObject(UInteractiveToolsContext * ToolsContext)
```

Границы Ctags · строки 18–36

```
20 Если (ensure(ToolsContext))
22   Объявляет — const USkeletalMeshGizmoContextObject* Found = ToolsContext->ContextObjectStore->FindContext<USkeletalMeshGizmoContextObject>();
23   Если (Found)
25     Возвращает true
28   Объявляет — USkeletalMeshGizmoContextObject* GizmoContextObject = NewObject<USkeletalMeshGizmoContextObject>(ToolsContext->ToolManager);
29   Если (ensure(GizmoContextObject))
31     Вызывает GizmoContextObject->RegisterGizmosWithManager(ToolsContext->ToolManager)
32     Возвращает true
35 Возвращает false
```

<a id="sym-97500"></a>

## UE::SkeletalMeshGizmoUtils::UnregisterTransformGizmoContextObject

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 38 · function

```
bool UE::SkeletalMeshGizmoUtils::UnregisterTransformGizmoContextObject(UInteractiveToolsContext * ToolsContext)
```

Границы Ctags · строки 38–51

```
40 Если (ensure(ToolsContext))
42   Объявляет — USkeletalMeshGizmoContextObject* Found = ToolsContext->ContextObjectStore->FindContext<USkeletalMeshGizmoContextObject>();
43   Если (Found != nullptr)
45     Вызывает Found->UnregisterGizmosWithManager(ToolsContext->ToolManager)
46     Вызывает ToolsContext->ContextObjectStore->RemoveContextObject(Found)
48   Возвращает true
50 Возвращает false
```

<a id="sym-97501"></a>

## UE::SkeletalMeshGizmoUtils::CreateTransformGizmo

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 53 · function

```
UTransformGizmo * UE::SkeletalMeshGizmoUtils::CreateTransformGizmo(UInteractiveToolManager * ToolManager,void * Owner)
```

Границы Ctags · строки 53–86

```
55 Если (!ToolManager)
57   Возвращает nullptr
60 Объявляет — UEditorInteractiveGizmoManager* GizmoManager = Cast<UEditorInteractiveGizmoManager>(ToolManager->GetPairedGizmoManager());
61 Если (!GizmoManager)
63   Возвращает nullptr
66 Объявляет — const USkeletalMeshGizmoContextObject* Found = GizmoManager->GetContextObjectStore()->FindContext<USkeletalMeshGizmoContextObject>();
67 Если (!Found)
69   Возвращает nullptr
72 Объявляет — static const FString InstanceIdentifier;
73 Объявляет — UTransformGizmo* NewGizmo = Cast<UTransformGizmo>( GizmoManager->CreateGizmo( USkeletalMeshGizmoContextObject::TransformBuilderIdentifier(), InstanceIdentifier, Owner) );
76 Если (ensure(NewGizmo))
78   Вызывает GizmoManager->OnGizmosParametersChangedDelegate().AddUObject(NewGizmo, &UTransformGizmo::OnParametersChanged)
79   Если (GizmoManager->GetDefaultGizmosParameters())
81     Вызывает NewGizmo->OnParametersChanged(*GizmoManager->GetDefaultGizmosParameters())
85 Возвращает NewGizmo
```

<a id="sym-97502"></a>

## USkeletalMeshGizmoContextObject::TransformBuilderIdentifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 88 · function

```
const FString & USkeletalMeshGizmoContextObject::TransformBuilderIdentifier()
```

Границы Ctags · строки 88–92

```
90 Объявляет — static const FString Identifier(TEXT("SkeletalMeshTransformGizmo"));
91 Возвращает Identifier
```

<a id="sym-97503"></a>

## USkeletalMeshGizmoContextObject::RegisterGizmosWithManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 94 · function

```
void USkeletalMeshGizmoContextObject::RegisterGizmosWithManager(UInteractiveToolManager * InToolManager)
```

AST · строки 94–112

```
96 Если (ensure(!bGizmosRegistered) == false)
98   Завершает вызов без значения
101 Вызывает InToolManager->GetContextObjectStore()->AddContextObject(this)
103 Объявляет — UEditorInteractiveGizmoManager* GizmoManager = Cast<UEditorInteractiveGizmoManager>(InToolManager->GetPairedGizmoManager());
104 Если (ensure(GizmoManager))
106   Объявляет — UEditorTransformGizmoBuilder* GizmoBuilder = NewObject<UEditorTransformGizmoBuilder>(this);
107   Записывает в GizmoBuilder->CustomizationFunction значение [] { return GetGizmoCustomization(); }
108   Вызывает GizmoManager->RegisterGizmoType(TransformBuilderIdentifier(), GizmoBuilder)
111 Записывает в bGizmosRegistered значение true
```

<a id="sym-97504"></a>

## USkeletalMeshGizmoContextObject::RegisterGizmosWithManager::__anond1ae1ebb0102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 107 · function

```
USkeletalMeshGizmoContextObject::RegisterGizmosWithManager::__anond1ae1ebb0102
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — []
107 Возвращает GetGizmoCustomization()
```

<a id="sym-97505"></a>

## USkeletalMeshGizmoContextObject::UnregisterGizmosWithManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 114 · function

```
void USkeletalMeshGizmoContextObject::UnregisterGizmosWithManager(UInteractiveToolManager * InToolManager)
```

AST · строки 114–124

```
116 Вызывает ensure(bGizmosRegistered)
118 Вызывает InToolManager->GetContextObjectStore()->RemoveContextObject(this)
120 Объявляет — UInteractiveGizmoManager* GizmoManager = InToolManager->GetPairedGizmoManager();
121 Вызывает GizmoManager->DeregisterGizmoType(TransformBuilderIdentifier())
123 Записывает в bGizmosRegistered значение false
```

<a id="sym-97506"></a>

## USkeletalMeshGizmoContextObject::GetNewWrapper

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 126 · function

```
USkeletalMeshGizmoWrapperBase * USkeletalMeshGizmoContextObject::GetNewWrapper(UInteractiveToolManager * InToolManager,UObject * Outer,IGizmoStateTarget * InStateTarget,const TScriptInterface<ITransformGizmoSource> & GizmoSource)
```

AST · строки 126–166

```
128 Если (!bGizmosRegistered)
130   Возвращает nullptr
133 Объявляет — UTransformGizmo* Gizmo = UE::SkeletalMeshGizmoUtils::CreateTransformGizmo(InToolManager, Outer);
134 Если (!Gizmo)
136   Возвращает nullptr
139 Записывает в Gizmo->TransformGizmoSource значение GizmoSource
140 Вызывает Gizmo->SetVisibility(true)
142 Объявляет — USkeletonTransformProxy* SkeletonTransformProxy = NewObject<USkeletonTransformProxy>(Outer);
143 Записывает в SkeletonTransformProxy->bRotatePerObject значение true
145 Вызывает Gizmo->SetActiveTarget(SkeletonTransformProxy, nullptr, InStateTarget)
147 Если (UGizmoElementHitMultiTarget* HitMultiTarget = Cast< UGizmoElementHitMultiTarget>(Gizmo->HitTarget))
149   Записывает в HitMultiTarget->GizmoTransformProxy значение SkeletonTransformProxy
152 Объявляет — USkeletalMeshGizmoWrapper* GizmoWrapper = NewObject<USkeletalMeshGizmoWrapper>(Outer);
153 Записывает в GizmoWrapper->TransformGizmo значение Gizmo
154 Записывает в GizmoWrapper->TransformProxy значение SkeletonTransformProxy
156 Если (Gizmo->HitTarget)
158   Объявляет — TWeakObjectPtr<USkeletalMeshGizmoWrapper> WeakWrapper = MakeWeakObjectPtr(GizmoWrapper);
159   Записывает в Gizmo->HitTarget->Condition значение [WeakWrapper](const FInputDeviceRay&) { return WeakWrapper.IsValid() ? WeakWrapper->CanInteract() : false; }
165 Возвращает GizmoWrapper
```

<a id="sym-97507"></a>

## USkeletalMeshGizmoContextObject::GetNewWrapper::__anond1ae1ebb0202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 160 · function

```
USkeletalMeshGizmoContextObject::GetNewWrapper::__anond1ae1ebb0202(const FInputDeviceRay&)
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [WeakWrapper]
161 Возвращает WeakWrapper.IsValid() ? WeakWrapper->CanInteract() : false
```

<a id="sym-97508"></a>

## USkeletalMeshGizmoContextObject::GetGizmoCustomization

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 168 · function

```
const FGizmoCustomization & USkeletalMeshGizmoContextObject::GetGizmoCustomization()
```

Границы Ctags · строки 168–174

```
170 Объявляет — static FGizmoCustomization Customization;
171 Записывает в Customization.SizeCoefficient значение 1.5f
173 Возвращает Customization
```

<a id="sym-97509"></a>

## USkeletalMeshGizmoWrapper::CanInteract

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 176 · function

```
bool USkeletalMeshGizmoWrapper::CanInteract() const
```

AST · строки 176–183

```
178 Если (!TransformProxy || !TransformGizmo)
180   Возвращает false
182 Возвращает TransformProxy->IsValid() && TransformGizmo->bVisible
```

<a id="sym-97510"></a>

## USkeletalMeshGizmoWrapper::IsGizmoHit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 185 · function

```
bool USkeletalMeshGizmoWrapper::IsGizmoHit(const FInputDeviceRay & PressPos) const
```

AST · строки 185–192

```
187 Если (!TransformGizmo || !TransformGizmo->bVisible)
189   Возвращает false
191 Возвращает TransformGizmo->HitTarget ? TransformGizmo->HitTarget->IsHit(PressPos).bHit : false
```

<a id="sym-97511"></a>

## USkeletalMeshGizmoWrapper::Clear

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 194 · function

```
void USkeletalMeshGizmoWrapper::Clear()
```

AST · строки 194–211

```
196 Если (TransformProxy)
198   Вызывает TransformProxy->Initialize(FTransform::Identity, EToolContextCoordinateSystem::Local)
201 Если (TransformGizmo)
203   Вызывает TransformGizmo->SetVisibility(false)
204   Вызывает TransformGizmo->ClearActiveTarget()
206   Если (UInteractiveGizmoManager* GizmoManager = TransformGizmo->GetGizmoManager())
208     Вызывает GizmoManager->DestroyGizmo(TransformGizmo)
```

<a id="sym-97512"></a>

## USkeletalMeshGizmoWrapper::Initialize

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 213 · function

```
void USkeletalMeshGizmoWrapper::Initialize(const FTransform & InTransform,const EToolContextCoordinateSystem & InTransformMode)
```

AST · строки 213–224

```
215 Если (TransformProxy)
217   Вызывает TransformProxy->Initialize(InTransform, InTransformMode)
220 Если (TransformGizmo)
222   Вызывает TransformGizmo->SetVisibility(TransformProxy ? TransformProxy->IsValid() : false)
```

<a id="sym-97513"></a>

## USkeletalMeshGizmoWrapper::HandleBoneTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.cpp, строка 226 · function

```
void USkeletalMeshGizmoWrapper::HandleBoneTransform(FGetTransform GetTransformFunc,FSetTransform SetTransformFunc)
```

AST · строки 226–244

```
228 Если (!TransformProxy || !Component.IsValid())
230   Завершает вызов без значения
233 Объявляет — static constexpr bool bModifyComponentOnTransform = false;
234 Вызывает TransformProxy->AddComponentCustom(Component.Get(), MoveTemp(GetTransformFunc), MoveTemp(SetTransformFunc), INDEX_NONE, bModifyComponentOnTransform)
240 Если (TransformGizmo)
242   Вызывает TransformGizmo->SetVisibility(TransformProxy->IsValid())
```

<a id="sym-97514"></a>

## UE::SkeletalMeshGizmoUtils::RegisterTransformGizmoContextObject

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 35 · prototype

```
bool UE::SkeletalMeshGizmoUtils::RegisterTransformGizmoContextObject(UInteractiveToolsContext * InToolsContext)
```

[Разбор связанной реализации](symbols-0098.md#sym-97499)

Комментарий исходника

```
If one does not already exist, create a new instance of USkeletalMeshGizmoContextObject and add it to the
ToolsContext's ContextObjectStore
@return true if the ContextObjectStore now has a USkeletalMeshGizmoContextObject (whether it already existed, or was created)
```

<a id="sym-97515"></a>

## UE::SkeletalMeshGizmoUtils::UnregisterTransformGizmoContextObject

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 41 · prototype

```
bool UE::SkeletalMeshGizmoUtils::UnregisterTransformGizmoContextObject(UInteractiveToolsContext * InToolsContext)
```

[Разбор связанной реализации](symbols-0098.md#sym-97500)

Комментарий исходника

```
Remove any existing USkeletalMeshGizmoContextObject from the ToolsContext's ContextObjectStore
@return true if the ContextObjectStore no longer has a USkeletalMeshGizmoContextObject (whether it was removed, or did not exist)
```

<a id="sym-97516"></a>

## UE::SkeletalMeshGizmoUtils::CreateTransformGizmo

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 46 · prototype

```
UTransformGizmo * UE::SkeletalMeshGizmoUtils::CreateTransformGizmo(UInteractiveToolManager * ToolManager,void * Owner=nullptr)
```

[Разбор связанной реализации](symbols-0098.md#sym-97501)

Комментарий исходника

```
Spawn an editor like Transform Gizmo. ToolManager's ToolsContext must have a USkeletalMeshGizmoContextObject registered
```

<a id="sym-97517"></a>

## USkeletalMeshGizmoWrapper::Initialize

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 61 · prototype

```
UE_API void USkeletalMeshGizmoWrapper::Initialize(const FTransform & InTransform=FTransform::Identity,const EToolContextCoordinateSystem & InTransformMode=EToolContextCoordinateSystem::Local)
```

[Разбор связанной реализации](symbols-0098.md#sym-97512)

<a id="sym-97518"></a>

## USkeletalMeshGizmoWrapper::HandleBoneTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 62 · prototype

```
UE_API void USkeletalMeshGizmoWrapper::HandleBoneTransform(FGetTransform GetTransformFunc,FSetTransform SetTransformFunc)
```

[Разбор связанной реализации](symbols-0098.md#sym-97513)

<a id="sym-97519"></a>

## USkeletalMeshGizmoWrapper::Clear

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 63 · prototype

```
UE_API void USkeletalMeshGizmoWrapper::Clear()
```

[Разбор связанной реализации](symbols-0098.md#sym-97511)

<a id="sym-97520"></a>

## USkeletalMeshGizmoWrapper::CanInteract

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 65 · prototype

```
UE_API bool USkeletalMeshGizmoWrapper::CanInteract() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97509)

<a id="sym-97521"></a>

## USkeletalMeshGizmoWrapper::IsGizmoHit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 66 · prototype

```
UE_API bool USkeletalMeshGizmoWrapper::IsGizmoHit(const FInputDeviceRay & PressPos) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97510)

<a id="sym-97522"></a>

## USkeletalMeshGizmoContextObject::TransformBuilderIdentifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 87 · prototype

```
UE_API const FString & USkeletalMeshGizmoContextObject::TransformBuilderIdentifier()
```

[Разбор связанной реализации](symbols-0098.md#sym-97502)

Комментарий исходника

```
builder identifiers for transform gizmo
```

<a id="sym-97523"></a>

## USkeletalMeshGizmoContextObject::RegisterGizmosWithManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 89 · prototype

```
UE_API void USkeletalMeshGizmoContextObject::RegisterGizmosWithManager(UInteractiveToolManager * InToolManager)
```

[Разбор связанной реализации](symbols-0098.md#sym-97503)

<a id="sym-97524"></a>

## USkeletalMeshGizmoContextObject::UnregisterGizmosWithManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 90 · prototype

```
UE_API void USkeletalMeshGizmoContextObject::UnregisterGizmosWithManager(UInteractiveToolManager * InToolManager)
```

[Разбор связанной реализации](symbols-0098.md#sym-97505)

<a id="sym-97525"></a>

## USkeletalMeshGizmoContextObject::GetNewWrapper

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 92 · prototype

```
UE_API USkeletalMeshGizmoWrapperBase * USkeletalMeshGizmoContextObject::GetNewWrapper(UInteractiveToolManager * InToolManager,UObject * Outer=nullptr,IGizmoStateTarget * InStateTarget=nullptr,const TScriptInterface<ITransformGizmoSource> & GizmoSource=nullptr)
```

[Разбор связанной реализации](symbols-0098.md#sym-97506)

<a id="sym-97526"></a>

## USkeletalMeshGizmoContextObject::GetGizmoCustomization

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshGizmoUtils.h, строка 96 · prototype

```
UE_API const FGizmoCustomization & USkeletalMeshGizmoContextObject::GetGizmoCustomization()
```

[Разбор связанной реализации](symbols-0098.md#sym-97508)

<a id="sym-97527"></a>

## FSkeletalMeshModelingToolsCommands::RegisterCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.cpp, строка 13 · function

```
void FSkeletalMeshModelingToolsCommands::RegisterCommands()
```

AST · строки 13–61

```
15 Вызывает UI_COMMAND(BeginSkeletalMeshRunMeshProcessorBlueprintTool, "Run Mesh Processor Blueprint", "Run a UEditorDynamicMeshProcessorBlueprint against the current mesh and preview the result in pose. Defaults to preview-only; toggle off Preview Only to commit the result back to the asset on Accept.", EUserInterfaceActionType::ToggleButton, FInputChord())
19 Вызывает UI_COMMAND(LoadMiscTools, "Misc", "Additional Utility Tools", EUserInterfaceActionType::RadioButton, FInputChord())
21 Вызывает UI_COMMAND(ToggleEditingToolsMode, "Enable Editing Tools", "Toggles editing tools on or off.", EUserInterfaceActionType::ToggleButton, FInputChord())
23 Вызывает UI_COMMAND(NewMorphTarget, "New Morph Target", "Add a new Morph Target.", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(AddMissingMorphTargetsFromSkeletalMesh, "Add Empty Morph Targets From Template...", "Pick a template Skeletal Mesh and add empty Morph Targets here for every name that exists on the template but not on the current mesh. Only Morph Target names are read; no delta data is transferred.", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(MirrorSelectedMorphTarget, "Mirror Selected Morph Targets", "Mirror each selected Morph Target", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(MirrorEditingMorphTarget, "Mirror Editing Morph Target", "Mirror the Morph Target currently selected for editing, if geometry selection is active", EUserInterfaceActionType::Button, FInputChord(EKeys::M))
31 Вызывает UI_COMMAND(FlipSelectedMorphTarget, "Flip Selected Morph Targets", "Flip each selected Morph Target", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(FlipEditingMorphTarget, "Flip Editing Morph Target", "Flip the Morph Target currently selected for editing, if geometry selection is active", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(MergeSelectedMorphTargets, "Merge Selected Morph Targets", "Create a new Morph Target by summing the deltas of all selected Morph Targets", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(ApplyCurrentWeightToMorphTarget, "Apply Current Weight To Morph Target", "Bake the current weight into the Morph Target deltas and reset the override weight to 1", EUserInterfaceActionType::Button, FInputChord())
39 Вызывает UI_COMMAND(ToggleSelectedMorphTargetWeight, "Toggle Morph Target Weight (double click)", "Toggle the weight of the selected Morph Target(s) between 0 and 1. Double-clicking a row in the list does the same thing.", EUserInterfaceActionType::Button, FInputChord())
41 Вызывает UI_COMMAND(ConfigureMorphTargetNamingConvention, "Configure Naming Convention...", "Configure the wildcard patterns that identify left- and right-side Morph Targets for batch operations", EUserInterfaceActionType::Button, FInputChord())
43 Вызывает UI_COMMAND(GenerateFlippedMorphTargets, "Generate Flipped Morph Targets", "For each selected Morph Target whose name matches the configured left-side pattern, write a flipped copy of its deltas into the right-side counterpart (creating it if missing)", EUserInterfaceActionType::Button, FInputChord())
45 Вызывает UI_COMMAND(IsolateSelection, "Isolate Selection", "Show only the selected geometry, hiding everything else", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::H))
46 Вызывает UI_COMMAND(HideSelection, "Hide Selected", "Hide the selected geometry from the viewport", EUserInterfaceActionType::Button, FInputChord(EKeys::H))
47 Вызывает UI_COMMAND(ShowFullMesh, "Show Full Mesh", "Restore visibility of all geometry", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::H))
49 Вызывает UI_COMMAND(BeginSelectionAction_SelectAll, "Select All", "Select all elements", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::A))
50 Вызывает UI_COMMAND(BeginSelectionAction_Invert, "Invert Selection", "Invert the current selection", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::I))
51 Вызывает UI_COMMAND(BeginSelectionAction_ExpandToConnected, "Expand To Connected (double click)", "Expand the selection to all geometrically-connected elements", EUserInterfaceActionType::Button, FInputChord())
52 Вызывает UI_COMMAND(BeginSelectionAction_InvertConnected, "Invert Connected", "Invert the current selection across geometrically-connected elements", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control|EModifierKey::Shift, EKeys::I))
53 Вызывает UI_COMMAND(BeginSelectionAction_Expand, "Expand Selection", "Expand the current selection by one ring of elements", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Period))
54 Вызывает UI_COMMAND(BeginSelectionAction_Contract, "Contract Selection", "Contract the current selection by one ring of elements", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Comma))
56 Вызывает UI_COMMAND(ShowQuickAccessMenu, "Quick Access Menu", "Open a context menu at the cursor with selection-mode toggles and the most recently used tool", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::Q))
58 Вызывает UI_COMMAND(ToggleHotkeyHints, "Toggle Hotkey Hints", "Show/hide the active tool's hotkey hints overlay in the viewport", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::Slash))
60 Вызывает UI_COMMAND(ToggleShowAllLocalRotationAxes, "Show All Local Rotation Axes", "When enabled shows all local rotation axes, otherwise for the selected bone only", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-97528"></a>

## FSkeletalMeshModelingToolsCommands::Get

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.cpp, строка 63 · function

```
const FSkeletalMeshModelingToolsCommands & FSkeletalMeshModelingToolsCommands::Get()
```

Границы Ctags · строки 63–66

```
65 Возвращает TCommands<FSkeletalMeshModelingToolsCommands>::Get()
```

<a id="sym-97529"></a>

## FSkeletalMeshModelingToolsActionCommands::FSkeletalMeshModelingToolsActionCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.cpp, строка 68 · function

```
FSkeletalMeshModelingToolsActionCommands::FSkeletalMeshModelingToolsActionCommands()
```

AST · строки 68–76

```
68 Инициализирует — : TInteractiveToolCommands<FSkeletalMeshModelingToolsActionCommands>( "SeletalMeshModelingToolsEditMode", // Context name for fast lookup NSLOCTEXT("Contexts", "SeletalMeshModelingToolsEditMode", "Skeletal Mesh Modeling Tools - Shared Shortcuts"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
75 Пустое тело функции.
```

<a id="sym-97530"></a>

## FSkeletalMeshModelingToolsActionCommands::GetToolDefaultObjectList

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.cpp, строка 78 · function

```
void FSkeletalMeshModelingToolsActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-97531"></a>

## FSkeletalMeshModelingToolsActionCommands::RegisterAllToolActions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.cpp, строка 108 · function

```
void FSkeletalMeshModelingToolsActionCommands::RegisterAllToolActions()
```

AST · строки 108–113

```
110 Вызывает UE::SkeletalMeshModelingTools::FSkeletonEditingToolActionCommands::Register()
111 Вызывает UE::SkeletalMeshModelingTools::FSkinWeightsPaintToolActionCommands::Register()
112 Вызывает UE::SkeletalMeshModelingTools::FMeshGroupPaintToolActionCommands::Register()
```

<a id="sym-97532"></a>

## FSkeletalMeshModelingToolsActionCommands::UnregisterAllToolActions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.cpp, строка 115 · function

```
void FSkeletalMeshModelingToolsActionCommands::UnregisterAllToolActions()
```

AST · строки 115–120

```
117 Вызывает UE::SkeletalMeshModelingTools::FSkeletonEditingToolActionCommands::Unregister()
118 Вызывает UE::SkeletalMeshModelingTools::FSkinWeightsPaintToolActionCommands::Unregister()
119 Вызывает UE::SkeletalMeshModelingTools::FMeshGroupPaintToolActionCommands::Unregister()
```

<a id="sym-97533"></a>

## FSkeletalMeshModelingToolsActionCommands::UpdateToolCommandBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.cpp, строка 122 · function

```
void FSkeletalMeshModelingToolsActionCommands::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind)
```

AST · строки 122–142

```
124 Операция — #define UPDATE_BINDING(CommandsType) \ if (!bUnbind) { CommandsType::Get().BindCommandsForCurrentTool(UICommandList, Tool); } \ else { CommandsType::Get().UnbindActiveCommands(UICommandList); }
128 Если (ExactCast<USkeletonEditingTool>(Tool) != nullptr)
130   Вызывает UPDATE_BINDING(UE::SkeletalMeshModelingTools::FSkeletonEditingToolActionCommands)
133 Если (ExactCast<USkinWeightsPaintTool>(Tool) != nullptr)
135   Вызывает UPDATE_BINDING(UE::SkeletalMeshModelingTools::FSkinWeightsPaintToolActionCommands)
138 Если (ExactCast<UMeshGroupPaintTool>(Tool) != nullptr)
140   Вызывает UPDATE_BINDING(UE::SkeletalMeshModelingTools::FMeshGroupPaintToolActionCommands)
```

<a id="sym-97534"></a>

## FSkeletalMeshModelingToolsCommands::FSkeletalMeshModelingToolsCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.h, строка 15 · function

```
FSkeletalMeshModelingToolsCommands::FSkeletalMeshModelingToolsCommands()
```

AST · строки 15–22

```
16 Инициализирует — : TCommands<FSkeletalMeshModelingToolsCommands>( TEXT("SkeletalMeshModelingTools"), NSLOCTEXT("Contexts", "SkeletalMeshModelingToolsCommands", "Skeletal Mesh Modeling Tools"), NAME_None, FSkeletalMeshModelingToolsStyle::Get().GetStyleSetName())
21 Пустое тело функции.
```

<a id="sym-97535"></a>

## FSkeletalMeshModelingToolsCommands::RegisterCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.h, строка 24 · prototype

```
void FSkeletalMeshModelingToolsCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0098.md#sym-97527)

<a id="sym-97536"></a>

## FSkeletalMeshModelingToolsCommands::Get

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.h, строка 25 · prototype

```
const FSkeletalMeshModelingToolsCommands & FSkeletalMeshModelingToolsCommands::Get()
```

[Разбор связанной реализации](symbols-0098.md#sym-97528)

<a id="sym-97537"></a>

## FSkeletalMeshModelingToolsActionCommands::FSkeletalMeshModelingToolsActionCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.h, строка 85 · prototype

```
FSkeletalMeshModelingToolsActionCommands::FSkeletalMeshModelingToolsActionCommands()
```

[Разбор связанной реализации](symbols-0098.md#sym-97529)

<a id="sym-97538"></a>

## FSkeletalMeshModelingToolsActionCommands::GetToolDefaultObjectList

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.h, строка 88 · prototype

```
void FSkeletalMeshModelingToolsActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

[Разбор связанной реализации](symbols-0098.md#sym-97530)

Комментарий исходника

```
TInteractiveToolCommands
```

<a id="sym-97539"></a>

## FSkeletalMeshModelingToolsActionCommands::RegisterAllToolActions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.h, строка 90 · prototype

```
void FSkeletalMeshModelingToolsActionCommands::RegisterAllToolActions()
```

[Разбор связанной реализации](symbols-0098.md#sym-97531)

<a id="sym-97540"></a>

## FSkeletalMeshModelingToolsActionCommands::UnregisterAllToolActions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.h, строка 91 · prototype

```
void FSkeletalMeshModelingToolsActionCommands::UnregisterAllToolActions()
```

[Разбор связанной реализации](symbols-0098.md#sym-97532)

<a id="sym-97541"></a>

## FSkeletalMeshModelingToolsActionCommands::UpdateToolCommandBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsCommands.h, строка 92 · prototype

```
void FSkeletalMeshModelingToolsActionCommands::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind=false)
```

[Разбор связанной реализации](symbols-0098.md#sym-97533)

<a id="sym-97542"></a>

## FStylusStateTracker::FStylusStateTracker

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 136 · function

```
FStylusStateTracker::FStylusStateTracker()
```

AST · строки 136–143

```
138 Объявляет — UStylusInputSubsystem* StylusSubsystem = GEditor->GetEditorSubsystem<UStylusInputSubsystem>();
139 Вызывает StylusSubsystem->AddMessageHandler(*this)
141 Записывает в ActiveDevice значение FindFirstPenDevice(StylusSubsystem, ActiveDeviceIndex)
142 Записывает в bPenDown значение false
```

<a id="sym-97543"></a>

## FStylusStateTracker::~FStylusStateTracker

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 145 · function

```
FStylusStateTracker::~FStylusStateTracker()
```

AST · строки 145–154

```
147 Если (GEditor)
149   Если (UStylusInputSubsystem* StylusSubsystem = GEditor->GetEditorSubsystem<UStylusInputSubsystem>())
151     Вызывает StylusSubsystem->RemoveMessageHandler(*this)
```

<a id="sym-97544"></a>

## FStylusStateTracker::OnStylusStateChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 156 · function

```
void FStylusStateTracker::OnStylusStateChanged(const FStylusState & NewState,int32 StylusIndex)
```

AST · строки 156–169

```
158 Если (ActiveDevice == nullptr)
160   Объявляет — UStylusInputSubsystem* StylusSubsystem = GEditor->GetEditorSubsystem<UStylusInputSubsystem>();
161   Записывает в ActiveDevice значение FindFirstPenDevice(StylusSubsystem, ActiveDeviceIndex)
162   Записывает в bPenDown значение false
164 Если (ActiveDevice != nullptr && ActiveDeviceIndex == StylusIndex)
166   Записывает в bPenDown значение NewState.IsStylusDown()
167   Записывает в ActivePressure значение NewState.GetPressure()
```

<a id="sym-97545"></a>

## FStylusStateTracker::HaveActiveStylusState

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 172 · function

```
bool FStylusStateTracker::HaveActiveStylusState() const
```

AST · строки 172–175

```
174 Возвращает ActiveDevice != nullptr && bPenDown
```

<a id="sym-97546"></a>

## FStylusStateTracker::FindFirstPenDevice

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 177 · function

```
const IStylusInputDevice * FStylusStateTracker::FindFirstPenDevice(const UStylusInputSubsystem * StylusSubsystem,int32 & ActiveDeviceOut)
```

AST · строки 177–194

```
179 Объявляет — int32 NumDevices = StylusSubsystem->NumInputDevices();
180 Цикл — for (int32 k = 0; k < NumDevices; ++k)
182   Объявляет — const IStylusInputDevice* Device = StylusSubsystem->GetInputDevice(k);
183   Объявляет — const TArray<EStylusInputType>& Inputs = Device->GetSupportedInputs();
184   Перебор — for (EStylusInputType Input : Inputs)
186     Если (Input == EStylusInputType::Pressure)
188       Записывает в ActiveDeviceOut значение k
189       Возвращает Device
193 Возвращает nullptr
```

<a id="sym-97547"></a>

## FStylusStateTracker::GetCurrentPressure

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 199 · function

```
float FStylusStateTracker::GetCurrentPressure() const
```

AST · строки 199–202

```
201 Возвращает (ActiveDevice != nullptr && bPenDown) ? ActivePressure : 1.0f
```

<a id="sym-97548"></a>

## ShowEditorMessage

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 213 · function

```
void ShowEditorMessage(ELogVerbosity::Type InMessageType,const FText & InMessage)
```

AST · строки 213–235

```
215 Объявляет — FNotificationInfo Notification(InMessage);
216 Записывает в Notification.bUseSuccessFailIcons значение true
217 Записывает в Notification.ExpireDuration значение 5.0f
219 Объявляет — SNotificationItem::ECompletionState State = SNotificationItem::CS_Success;
221 Выбор ветви — switch(InMessageType)
223   Ветка ELogVerbosity::Warning
224     Вызывает UE_LOGF(LogSkeletalMeshModelingTools, Warning, "%ls", *InMessage.ToString())
225     Выходит из ближайшего цикла или switch — break;
226   Ветка ELogVerbosity::Error
227     Записывает в State значение SNotificationItem::CS_Fail
228     Вызывает UE_LOGF(LogSkeletalMeshModelingTools, Error, "%ls", *InMessage.ToString())
229     Выходит из ближайшего цикла или switch — break;
230   Ветка default
231     Выходит из ближайшего цикла или switch — break;
234 Вызывает FSlateNotificationManager::Get().AddNotification(Notification)->SetCompletionState(State)
```

<a id="sym-97549"></a>

## FSkeletalMeshModelingToolsEditorModeNotifier::FSkeletalMeshModelingToolsEditorModeNotifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 242 · function

```
FSkeletalMeshModelingToolsEditorModeNotifier::FSkeletalMeshModelingToolsEditorModeNotifier(USkeletalMeshModelingToolsEditorMode * InEditorMode)
```

AST · строки 242–245

```
243 Инициализирует — :EditorMode(InEditorMode)
244 Пустое тело функции.
```

<a id="sym-97550"></a>

## FSkeletalMeshModelingToolsEditorModeNotifier::HandleNotification

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 247 · function

```
void FSkeletalMeshModelingToolsEditorModeNotifier::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

AST · строки 247–262

```
249 Если (Notifying())
251   Завершает вызов без значения
254 Выбор ветви — switch (InNotifyType)
256   Ветка ESkeletalMeshNotifyType::BonesSelected
257     Вызывает EditorMode->SetSelectedBones(BoneNames)
258     Выходит из ближайшего цикла или switch — break;
261 Вызывает Notify(BoneNames, InNotifyType)
```

<a id="sym-97551"></a>

## FSkeletalMeshModelingToolsEditorModeBinding::FSkeletalMeshModelingToolsEditorModeBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 264 · function

```
FSkeletalMeshModelingToolsEditorModeBinding::FSkeletalMeshModelingToolsEditorModeBinding(USkeletalMeshModelingToolsEditorMode * InEditorMode)
```

AST · строки 264–267

```
265 Инициализирует — : EditorMode(InEditorMode)
266 Пустое тело функции.
```

<a id="sym-97552"></a>

## FSkeletalMeshModelingToolsEditorModeBinding::GetNotifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 269 · function

```
TSharedPtr<ISkeletalMeshNotifier> FSkeletalMeshModelingToolsEditorModeBinding::GetNotifier()
```

AST · строки 269–277

```
271 Если (!Notifier)
273   Записывает в Notifier значение MakeShared<FSkeletalMeshModelingToolsEditorModeNotifier>(EditorMode.Get())
276 Возвращает Notifier
```

<a id="sym-97553"></a>

## FSkeletalMeshModelingToolsEditorModeBinding::GetNameFunction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 279 · function

```
ISkeletalMeshEditorBinding::NameFunction FSkeletalMeshModelingToolsEditorModeBinding::GetNameFunction()
```

AST · строки 279–283

```
282 Возвращает {}
```

<a id="sym-97554"></a>

## FSkeletalMeshModelingToolsEditorModeBinding::GetSelectedBones

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 285 · function

```
TArray<FName> FSkeletalMeshModelingToolsEditorModeBinding::GetSelectedBones() const
```

Возвращает результат EditorMode->GetSelectedBones без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает EditorMode->GetSelectedBones()
```

<a id="sym-97555"></a>

## USkeletalMeshModelingToolsEditorMode::USkeletalMeshModelingToolsEditorMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 290 · function

```
USkeletalMeshModelingToolsEditorMode::USkeletalMeshModelingToolsEditorMode()
```

AST · строки 290–293

```
292 Записывает в Info значение FEditorModeInfo(Id, LOCTEXT("SkeletalMeshEditingMode", "Skeletal Mesh Editing"), FSlateIcon(), false)
```

<a id="sym-97556"></a>

## USkeletalMeshModelingToolsEditorMode::USkeletalMeshModelingToolsEditorMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 296 · function

```
USkeletalMeshModelingToolsEditorMode::USkeletalMeshModelingToolsEditorMode(FVTableHelper & Helper)
```

AST · строки 296–300

```
296 Инициализирует — : UBaseLegacyWidgetEdMode(Helper)
298 Пустое тело функции.
```

<a id="sym-97557"></a>

## USkeletalMeshModelingToolsEditorMode::~USkeletalMeshModelingToolsEditorMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 303 · function

```
USkeletalMeshModelingToolsEditorMode::~USkeletalMeshModelingToolsEditorMode()
```

AST · строки 303–306

```
304 Пустое тело функции.
```

<a id="sym-97558"></a>

## USkeletalMeshModelingToolsEditorMode::Initialize

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 309 · function

```
void USkeletalMeshModelingToolsEditorMode::Initialize()
```

AST · строки 309–313

```
311 Вызывает UBaseLegacyWidgetEdMode::Initialize()
312 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-97559"></a>

## USkeletalMeshModelingToolsEditorMode::Enter

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 316 · function

```
void USkeletalMeshModelingToolsEditorMode::Enter()
```

AST · строки 316–550

```
318 Объявляет — using namespace UE::SkeletalMeshModelingTools;
320 Вызывает UEdMode::Enter()
322 Объявляет — UEditorInteractiveToolsContext* EditorInteractiveToolsContext = GetInteractiveToolsContext(EToolsContextScope::Editor);
323 Записывает в bDeactivateOnPIEStartStateToRestore значение EditorInteractiveToolsContext->GetDeactivateToolsOnPIEStart()
324 Вызывает EditorInteractiveToolsContext->SetDeactivateToolsOnPIEStart(false)
328 Записывает в bDeactivateOnSaveWorldStateToRestore значение EditorInteractiveToolsContext->GetDeactivateToolsOnSaveWorld()
329 Вызывает EditorInteractiveToolsContext->SetDeactivateToolsOnSaveWorld(false)
331 Объявляет — UEditorInteractiveToolsContext* InteractiveToolsContext = GetInteractiveToolsContext();
333 Если (TObjectPtr<UToolTargetManager> ToolTargetManager = InteractiveToolsContext->TargetManager)
336   Объявляет — USkeletalMeshBackedDynamicMeshComponentToolTargetFactory* SKMDynaMeshFactory = NewObject<USkeletalMeshBackedDynamicMeshComponentToolTargetFactory>(ToolTargetManager);
337   Вызывает SKMDynaMeshFactory->Init(this)
339   Вызывает ToolTargetManager->AddTargetFactory(SKMDynaMeshFactory)
340   Вызывает ToolTargetManager->AddTargetFactory( NewObject<USkeletalMeshReadOnlyToolTargetFactory>(ToolTargetManager) )
344 Ветка препроцессора — #if ENABLE_STYLUS_SUPPORT
345   Записывает в StylusStateTracker значение MakeUnique<FStylusStateTracker>()
348 Вызывает UE::TransformGizmoUtil::RegisterTransformGizmoContextObject(InteractiveToolsContext)
349 Вызывает UE::SkeletalMeshGizmoUtils::RegisterTransformGizmoContextObject(InteractiveToolsContext)
350 Вызывает UE::SkeletalMeshEditorUtils::RegisterEditorContextObject(InteractiveToolsContext)
352 Объявляет — const FModelingToolsManagerCommands& ToolManagerCommands = FModelingToolsManagerCommands::Get();
354 Вызывает RegisterTool(ToolManagerCommands.BeginPolyEditTool, TEXT("BeginPolyEditTool"), NewObject<UEditMeshPolygonsToolBuilder>())
355 Объявляет — UEditMeshPolygonsToolBuilder* TriEditBuilder = NewObject<UEditMeshPolygonsToolBuilder>();
356 Записывает в TriEditBuilder->bTriangleMode значение true
357 Вызывает RegisterTool(ToolManagerCommands.BeginTriEditTool, TEXT("BeginTriEditTool"), TriEditBuilder)
358 Вызывает RegisterTool(ToolManagerCommands.BeginPolyDeformTool, TEXT("BeginPolyDeformTool"), NewObject<UDeformMeshPolygonsToolBuilder>())
359 Вызывает RegisterTool(ToolManagerCommands.BeginHoleFillTool, TEXT("BeginHoleFillTool"), NewObject<UHoleFillToolBuilder>())
360 Вызывает RegisterTool(ToolManagerCommands.BeginPolygonCutTool, TEXT("BeginPolyCutTool"), NewObject<UPolygonOnMeshToolBuilder>())
362 Вызывает RegisterTool(ToolManagerCommands.BeginSimplifyMeshTool, TEXT("BeginSimplifyMeshTool"), NewObject<USimplifyMeshToolBuilder>())
363 Вызывает RegisterTool(ToolManagerCommands.BeginRemeshMeshTool, TEXT("BeginRemeshMeshTool"), NewObject<URemeshMeshToolBuilder>())
364 Вызывает RegisterTool(ToolManagerCommands.BeginWeldEdgesTool, TEXT("BeginWeldEdgesTool"), NewObject<UWeldMeshEdgesToolBuilder>())
365 Вызывает RegisterTool(ToolManagerCommands.BeginRemoveOccludedTrianglesTool, TEXT("BeginRemoveOccludedTrianglesTool"), NewObject<URemoveOccludedTrianglesToolBuilder>())
366 Вызывает RegisterTool(ToolManagerCommands.BeginProjectToTargetTool, TEXT("BeginProjectToTargetTool"), NewObject<UProjectToTargetToolBuilder>())
368 Вызывает RegisterTool(ToolManagerCommands.BeginPolyGroupsTool, TEXT("BeginPolyGroupsTool"), NewObject<UConvertToPolygonsToolBuilder>())
369 Объявляет — UMeshGroupPaintToolBuilder* MeshGroupPaintToolBuilder = NewObject<UMeshGroupPaintToolBuilder>();
370 Ветка препроцессора — #if ENABLE_STYLUS_SUPPORT
371   Записывает в MeshGroupPaintToolBuilder->StylusAPI значение StylusStateTracker.Get()
373 Вызывает RegisterTool(ToolManagerCommands.BeginMeshGroupPaintTool, TEXT("BeginMeshGroupPaintTool"), MeshGroupPaintToolBuilder)
375 Объявляет — UMeshVertexSculptToolBuilder* MoveVerticesToolBuilder = NewObject<UMeshVertexSculptToolBuilder>();
376 Ветка препроцессора — #if ENABLE_STYLUS_SUPPORT
377   Записывает в MoveVerticesToolBuilder->StylusAPI значение StylusStateTracker.Get()
379 Вызывает RegisterTool(ToolManagerCommands.BeginSculptMeshTool, TEXT("BeginSculptMeshTool"), MoveVerticesToolBuilder)
381 Объявляет — UDynamicMeshSculptToolBuilder* DynaSculptToolBuilder = NewObject<UDynamicMeshSculptToolBuilder>();
382 Записывает в DynaSculptToolBuilder->bEnableRemeshing значение true
383 Ветка препроцессора — #if ENABLE_STYLUS_SUPPORT
384   Записывает в DynaSculptToolBuilder->StylusAPI значение StylusStateTracker.Get()
386 Вызывает RegisterTool(ToolManagerCommands.BeginRemeshSculptMeshTool, TEXT("BeginRemeshSculptMeshTool"), DynaSculptToolBuilder)
388 Вызывает RegisterTool(ToolManagerCommands.BeginSmoothMeshTool, TEXT("BeginSmoothMeshTool"), NewObject<USmoothMeshToolBuilder>())
389 Вызывает RegisterTool(ToolManagerCommands.BeginOffsetMeshTool, TEXT("BeginOffsetMeshTool"), NewObject<UOffsetMeshToolBuilder>())
390 Вызывает RegisterTool(ToolManagerCommands.BeginMeshSpaceDeformerTool, TEXT("BeginMeshSpaceDeformerTool"), NewObject<UMeshSpaceDeformerToolBuilder>())
391 Вызывает RegisterTool(ToolManagerCommands.BeginLatticeDeformerTool, TEXT("BeginLatticeDeformerTool"), NewObject<ULatticeDeformerToolBuilder>())
392 Вызывает RegisterTool(ToolManagerCommands.BeginDisplaceMeshTool, TEXT("BeginDisplaceMeshTool"), NewObject<UDisplaceMeshToolBuilder>())
394 Вызывает RegisterTool(ToolManagerCommands.BeginAttributeEditorTool, TEXT("BeginAttributeEditorTool"), NewObject<UAttributeEditorToolBuilder>())
395 Объявляет — bool bUseExperimentalAttributePaintTool = true;
396 Если (IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(TEXT("ModelingTools.UseExperimentalMeshAttributePaintTool")))
398   Если (Variable->GetBool() == false)
400     Записывает в bUseExperimentalAttributePaintTool значение false
403 Если (bUseExperimentalAttributePaintTool)
405   Вызывает RegisterTool(ToolManagerCommands.BeginMeshAttributePaintTool, TEXT("BeginMeshAttributePaintTool"), NewObject<USkeletalMeshVertexAttributePaintToolBuilder>())
407 Иначе
409   Вызывает RegisterTool(ToolManagerCommands.BeginMeshAttributePaintTool, TEXT("BeginMeshAttributePaintTool"), NewObject<UMeshAttributePaintToolBuilder>())
411 Вызывает RegisterTool(ToolManagerCommands.BeginMeshVertexPaintTool, TEXT("BeginMeshVertexPaintTool"), NewObject<UMeshVertexPaintToolBuilder>())
412 Вызывает RegisterTool(ToolManagerCommands.BeginSkinWeightsPaintTool, TEXT("BeginSkinWeightsPaintTool"), NewObject<USkinWeightsPaintToolBuilder>())
413 Вызывает RegisterTool(ToolManagerCommands.BeginSkinWeightsBindingTool, TEXT("BeginSkinWeightsBindingTool"), NewObject<USkinWeightsBindingToolBuilder>())
416 Вызывает RegisterTool(ToolManagerCommands.BeginSkeletonEditingTool, TEXT("BeginSkeletonEditingTool"), NewObject<USkeletonEditingToolBuilder>())
419 Вызывает RegisterTool(FSkeletalMeshModelingToolsCommands::Get().BeginSkeletalMeshRunMeshProcessorBlueprintTool, TEXT("BeginSkeletalMeshRunMeshProcessorBlueprintTool"), NewObject<USkeletalMeshRunMeshProcessorBlueprintToolBuilder>())
421 Вызывает RegisterTool(ToolManagerCommands.BeginBakeMeshAttributeVertexTool, TEXT("BeginBakeMeshAttributeVertexTool"), NewObject<UBakeMeshAttributeVertexToolBuilder>())
424 Вызывает RegisterExtensions()
427 Вызывает GetInteractiveToolsContext()->ToolManager->SelectActiveToolType(EToolSide::Left, TEXT("BeginSkinWeightsPaintTool"))
430 Записывает в ToolSwitchModeToRestoreOnExit значение GetInteractiveToolsContext()->ToolManager->GetToolSwitchMode()
432 Вызывает GetInteractiveToolsContext()->ToolManager->SetToolSwitchMode(EToolManagerToolSwitchMode::AcceptIfAble)
434 Вызывает GetInteractiveToolsContext()->ToolManager->OnToolPostBuild.AddUObject(this, &USkeletalMeshModelingToolsEditorMode::OnToolPostBuild)
435 Вызывает GetInteractiveToolsContext()->ToolManager->OnToolEndedWithStatus.AddUObject(this, &USkeletalMeshModelingToolsEditorMode::OnToolEndedWithStatus)
437 Вызывает InitializeGeometrySelectionSystems()
439 Вызывает ExtendSkeletalMeshEditorViewportToolbar(*this, Toolkit->GetToolkitCommands())
441 Объявляет — const TWeakPtr<FModeToolkit> WeakToolkit = GetToolkit();
442 Если (WeakToolkit.IsValid())
444   Вызывает ExtendSkeletalMeshEditorViewportToolbar(*this, WeakToolkit.Pin()->GetToolkitCommands())
447 Если (UModeManagerInteractiveToolsContext* const ModeManagerInteractiveToolsContext = GetModeManager()->GetInteractiveToolsContext())
449   Вызывает ModeManagerInteractiveToolsContext->OnBuildViewportInteractions().AddUObject(this, &USkeletalMeshModelingToolsEditorMode::OnBuildViewportInteractions)
450   Вызывает ModeManagerInteractiveToolsContext->PostBuildViewportInteractions().AddUObject(this, &USkeletalMeshModelingToolsEditorMode::PostBuildViewportInteractions)
455 Вызывает GeometrySelectionStateWatcher.Initialize( [this]() { return IsGeometrySelectionActive(); }, [this](bool InActive) { if (GetCurrentEditingCache()) { GetCurrentEditingCache()->ToggleForceEnableDynamicMesh(InActive); } DesiredSkeletonState.bManipulation = !InActive; ToggleGeometrySelectionViewportInteractions(InActive); }, IsGeometrySelectionActive())
471 Вызывает SkeletonStateUpdater.Initialize( [this]() { return GetSkeletonStateFactors(); }, [this](FSkeletonStateFactors InFactors) { if (GetCurrentEditingCache()) { const bool bManipulation = !InFactors.bIsGeometrySelectionActive && InFactors.DesiredSkeletonState.bManipulation; GetCurrentEditingCache()->ToggleBoneManipulation(bManipulation); ESkeletonDrawMode SkeletonDrawMode = ESkeletonDrawMode::Hidden; if (InFactors.DesiredSkeletonState.bVisible) { SkeletonDrawMode = ESkeletonDrawMode::Default; if (InFactors.bIsGeometrySelectionActive) { SkeletonDrawMode = ESkeletonDrawMode::GreyedOut; } } GetCurrentEditingCache()->SetSkeletonDrawMode(SkeletonDrawMode); } }, GetSkeletonStateFactors())
500 Вызывает SkeletonTreeHostStateUpdater.Initialize( [this]() { FSkeletonTreeHostStateFactors State; State.bEnableDynamicMeshSkeleton = GetCurrentEditingCache() ? GetCurrentEditingCache()->IsDynamicMeshSkeletonEnabled() : false; State.bIsUsingToolSkeletonWidget = bIsUsingToolSkeletonWidget; State.bActiveToolModifiesSkeleton = bActiveToolModifiesSkeleton; return State; }, [this](const FSkeletonTreeHostStateFactors& State) { if (!TypedToolkit.IsValid() || !GetEditor().IsValid()) { return; } if (State.bActiveToolModifiesSkeleton) { TypedToolkit.Pin()->DisableEditingCacheSkeletonCommands(); } else { if (State.bEnableDynamicMeshSkeleton) { TypedToolkit.Pin()->EnableDynamicMeshSkeletonCommands(); } else { TypedToolkit.Pin()->EnableSkeletalMeshSkeletonCommands(); } } if (State.bIsUsingToolSkeletonWidget) { TypedToolkit.Pin()->ShowToolSkeletonTree(); } else { if (State.bEnableDynamicMeshSkeleton) { TypedToolkit.Pin()->ShowDynamicMeshSkeletonTree(); } else { TypedToolkit.Pin()->ShowSkeletalMeshSkeletonTree(); } } }, FSkeletonTreeHostStateFactors())
```

<a id="sym-97560"></a>

## USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 457 · function

```
USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100102()
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [this]
458 Возвращает IsGeometrySelectionActive()
```

<a id="sym-97561"></a>

## USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 461 · function

```
USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100202(bool InActive)
```

Лямбда AST · строки 461–468

```
460 Захват лямбды — [this]
462 Если (GetCurrentEditingCache())
464   Вызывает GetCurrentEditingCache()->ToggleForceEnableDynamicMesh(InActive)
466 Записывает в DesiredSkeletonState.bManipulation значение !InActive
467 Вызывает ToggleGeometrySelectionViewportInteractions(InActive)
```

<a id="sym-97562"></a>

## USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 473 · function

```
USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100302()
```

Лямбда AST · строки 473–475

```
472 Захват лямбды — [this]
474 Возвращает GetSkeletonStateFactors()
```

<a id="sym-97563"></a>

## USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 477 · function

```
USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100402(FSkeletonStateFactors InFactors)
```

Лямбда AST · строки 477–496

```
476 Захват лямбды — [this]
478 Если (GetCurrentEditingCache())
480   Объявляет — const bool bManipulation = !InFactors.bIsGeometrySelectionActive && InFactors.DesiredSkeletonState.bManipulation;
481   Вызывает GetCurrentEditingCache()->ToggleBoneManipulation(bManipulation)
483   Объявляет — ESkeletonDrawMode SkeletonDrawMode = ESkeletonDrawMode::Hidden;
484   Если (InFactors.DesiredSkeletonState.bVisible)
486     Записывает в SkeletonDrawMode значение ESkeletonDrawMode::Default
488     Если (InFactors.bIsGeometrySelectionActive)
490       Записывает в SkeletonDrawMode значение ESkeletonDrawMode::GreyedOut
493   Вызывает GetCurrentEditingCache()->SetSkeletonDrawMode(SkeletonDrawMode)
```

<a id="sym-97564"></a>

## USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 502 · function

```
USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100502()
```

Лямбда AST · строки 502–508

```
501 Захват лямбды — [this]
503 Объявляет — FSkeletonTreeHostStateFactors State;
504 Записывает в State.bEnableDynamicMeshSkeleton значение GetCurrentEditingCache() ? GetCurrentEditingCache()->IsDynamicMeshSkeletonEnabled() : false
505 Записывает в State.bIsUsingToolSkeletonWidget значение bIsUsingToolSkeletonWidget
506 Записывает в State.bActiveToolModifiesSkeleton значение bActiveToolModifiesSkeleton
507 Возвращает State
```

<a id="sym-97565"></a>

## USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 510 · function

```
USkeletalMeshModelingToolsEditorMode::Enter::__anonbbc307100602(const FSkeletonTreeHostStateFactors& State)
```

Лямбда AST · строки 510–547

```
509 Захват лямбды — [this]
511 Если (!TypedToolkit.IsValid() || !GetEditor().IsValid())
513   Завершает вызов без значения
516 Если (State.bActiveToolModifiesSkeleton)
518   Вызывает TypedToolkit.Pin()->DisableEditingCacheSkeletonCommands()
520 Иначе
522   Если (State.bEnableDynamicMeshSkeleton)
524     Вызывает TypedToolkit.Pin()->EnableDynamicMeshSkeletonCommands()
526   Иначе
528     Вызывает TypedToolkit.Pin()->EnableSkeletalMeshSkeletonCommands()
532 Если (State.bIsUsingToolSkeletonWidget)
534   Вызывает TypedToolkit.Pin()->ShowToolSkeletonTree()
536 Иначе
538   Если (State.bEnableDynamicMeshSkeleton)
540     Вызывает TypedToolkit.Pin()->ShowDynamicMeshSkeletonTree()
542   Иначе
544     Вызывает TypedToolkit.Pin()->ShowSkeletalMeshSkeletonTree()
```

<a id="sym-97566"></a>

## USkeletalMeshModelingToolsEditorMode::GetSkelMeshComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 552 · function

```
UDebugSkelMeshComponent * USkeletalMeshModelingToolsEditorMode::GetSkelMeshComponent() const
```

AST · строки 552–561

```
554 Если (!Editor.IsValid())
556   Возвращает nullptr
559 Объявляет — TSharedRef<class IPersonaToolkit> PersonaToolKit = Editor.Pin()->GetPersonaToolkit();
560 Возвращает PersonaToolKit->GetPreviewMeshComponent()
```

<a id="sym-97567"></a>

## USkeletalMeshModelingToolsEditorMode::GetAssociatedTabManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 564 · function

```
TSharedPtr<FTabManager> USkeletalMeshModelingToolsEditorMode::GetAssociatedTabManager()
```

AST · строки 564–572

```
566 Если (Editor.IsValid())
568   Возвращает Editor.Pin()->GetAssociatedTabManager()
571 Возвращает nullptr
```

<a id="sym-97568"></a>

## USkeletalMeshModelingToolsEditorMode::BindToolSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 574 · function

```
void USkeletalMeshModelingToolsEditorMode::BindToolSkeletonTree(ISkeletalMeshEditingInterface * InEditingInterface)
```

AST · строки 574–585

```
576 Вызывает SetActiveToolModifiesSkeleton(InEditingInterface->CanModifySkeleton())
577 Если (InEditingInterface->CanModifySkeleton())
580   Вызывает EditingCacheNotifierBindScope.Reset()
581   Вызывает GetCurrentEditingCache()->GetNotifier()->HandleNotification({}, ESkeletalMeshNotifyType::BonesSelected)
584 Вызывает SetIsUsingToolSkeletonWidget(TypedToolkit.Pin()->BindToolSkeletonTree(InEditingInterface))
```

<a id="sym-97569"></a>

## USkeletalMeshModelingToolsEditorMode::UnbindToolSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 587 · function

```
void USkeletalMeshModelingToolsEditorMode::UnbindToolSkeletonTree()
```

AST · строки 587–603

```
589 Вызывает TypedToolkit.Pin()->UnbindToolSkeletonTree()
590 Если (!EditingCacheNotifierBindScope.IsValid())
592   Вызывает EditingCacheNotifierBindScope.Reset( new FSkeletalMeshNotifierBindScope( GetModeBinding()->GetNotifier(), GetCurrentEditingCache()->GetNotifier()))
597   Вызывает GetCurrentEditingCache()->GetNotifier()->HandleNotification({}, ESkeletalMeshNotifyType::HierarchyChanged)
598   Вызывает GetCurrentEditingCache()->GetNotifier()->HandleNotification(GetSelectedBones(), ESkeletalMeshNotifyType::BonesSelected)
601 Вызывает SetIsUsingToolSkeletonWidget(false)
602 Вызывает SetActiveToolModifiesSkeleton(false)
```

<a id="sym-97570"></a>

## USkeletalMeshModelingToolsEditorMode::ToggleBoneManipulation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 606 · function

```
void USkeletalMeshModelingToolsEditorMode::ToggleBoneManipulation(bool bEnable)
```

AST · строки 606–611

```
608 Записывает в DesiredSkeletonState.bManipulation значение bEnable
610 Вызывает SkeletonStateUpdater.CheckAndUpdate()
```

<a id="sym-97571"></a>

## USkeletalMeshModelingToolsEditorMode::GetSkeletonReader

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 613 · function

```
USkeletonModifier * USkeletalMeshModelingToolsEditorMode::GetSkeletonReader()
```

AST · строки 613–616

```
615 Возвращает SkeletonReader
```

<a id="sym-97572"></a>

## USkeletalMeshModelingToolsEditorMode::SetSelectedBones

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 618 · function

```
void USkeletalMeshModelingToolsEditorMode::SetSelectedBones(const TArray<FName> & InSelectedBones)
```

Выполняет присваивание SelectedBones из InSelectedBones. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 618–621

```
620 Записывает в SelectedBones значение InSelectedBones
```

<a id="sym-97573"></a>

## USkeletalMeshModelingToolsEditorMode::GetSelectedBones

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 623 · function

```
TArray<FName> USkeletalMeshModelingToolsEditorMode::GetSelectedBones() const
```

AST · строки 623–626

```
625 Возвращает SelectedBones
```

<a id="sym-97574"></a>

## USkeletalMeshModelingToolsEditorMode::GetEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 628 · function

```
FName USkeletalMeshModelingToolsEditorMode::GetEditingMorphTarget() const
```

AST · строки 628–641

```
630 Если (!GetCurrentEditingCache())
632   Возвращает NAME_None
635 Если (!GetCurrentEditingCache()->GetMorphTargets().Contains(EditingMorphTarget))
637   Возвращает NAME_None
640 Возвращает EditingMorphTarget
```

<a id="sym-97575"></a>

## USkeletalMeshModelingToolsEditorMode::FToolReactivateScope::FToolReactivateScope

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 643 · function

```
USkeletalMeshModelingToolsEditorMode::FToolReactivateScope::FToolReactivateScope(USkeletalMeshModelingToolsEditorMode * InMode)
```

Границы Ctags · строки 643–659

```
646 Если (Mode->ToolReactivateScopeDepth == 0)
648   Объявляет — UInteractiveToolManager* ToolManager = Mode->GetInteractiveToolsContext()->ToolManager;
649   Если (ToolManager->HasActiveTool(EToolSide::Left))
651     Объявляет — EToolShutdownType ShutdownType = ToolManager->CanAcceptActiveTool(EToolSide::Left) ? EToolShutdownType::Accept : EToolShutdownType::Completed;
654     Вызывает ToolManager->DeactivateTool(EToolSide::Left, ShutdownType)
655     Записывает в bNeedsReactivate значение true
658 Операция — Mode->ToolReactivateScopeDepth++
```

<a id="sym-97576"></a>

## USkeletalMeshModelingToolsEditorMode::FToolReactivateScope::~FToolReactivateScope

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 661 · function

```
USkeletalMeshModelingToolsEditorMode::FToolReactivateScope::~FToolReactivateScope()
```

Границы Ctags · строки 661–669

```
663 Операция — Mode->ToolReactivateScopeDepth--
664 Если (Mode->ToolReactivateScopeDepth == 0 && bNeedsReactivate)
666   Объявляет — UInteractiveToolManager* ToolManager = Mode->GetInteractiveToolsContext()->ToolManager;
667   Вызывает ToolManager->ActivateTool(EToolSide::Left)
```

<a id="sym-97577"></a>

## USkeletalMeshModelingToolsEditorMode::SetEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 671 · function

```
void USkeletalMeshModelingToolsEditorMode::SetEditingMorphTarget(FName InMorphTarget)
```

AST · строки 671–678

```
673 Объявляет — FToolReactivateScope ReactivateScope(this);
676 Вызывает Modify()
677 Записывает в EditingMorphTarget значение InMorphTarget
```

<a id="sym-97578"></a>

## USkeletalMeshModelingToolsEditorMode::GetMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 682 · function

```
TArray<FName> USkeletalMeshModelingToolsEditorMode::GetMorphTargets()
```

AST · строки 682–689

```
684 Если (!GetCurrentEditingCache())
686   Возвращает {}
688 Возвращает GetCurrentEditingCache()->GetMorphTargets()
```

<a id="sym-97579"></a>

## USkeletalMeshModelingToolsEditorMode::GetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 691 · function

```
float USkeletalMeshModelingToolsEditorMode::GetMorphTargetWeight(FName MorphTarget)
```

AST · строки 691–699

```
693 Если (!GetCurrentEditingCache())
695   Возвращает 0
698 Возвращает GetCurrentEditingCache()->GetMorphTargetWeight(MorphTarget)
```

<a id="sym-97580"></a>

## USkeletalMeshModelingToolsEditorMode::AddMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 701 · function

```
FName USkeletalMeshModelingToolsEditorMode::AddMorphTarget(FName InName)
```

AST · строки 701–711

```
703 Объявляет — FToolReactivateScope ReactivateScope(this);
705 Объявляет — FName NewMorphTarget = GetCurrentEditingCache()->AddMorphTarget(InName);
706 Вызывает GetCurrentEditingCache()->OverrideMorphTargetWeight(NewMorphTarget, 1.0f)
708 Вызывает SetEditingMorphTarget(NewMorphTarget)
710 Возвращает NewMorphTarget
```

<a id="sym-97581"></a>

## USkeletalMeshModelingToolsEditorMode::AddMorphTargetsIfMissing

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 713 · function

```
TArray<FName> USkeletalMeshModelingToolsEditorMode::AddMorphTargetsIfMissing(const TArray<FName> & Names)
```

AST · строки 713–717

```
715 Объявляет — FToolReactivateScope ReactivateScope(this);
716 Возвращает GetCurrentEditingCache()->AddMorphTargetsIfMissing(Names)
```

<a id="sym-97582"></a>

## USkeletalMeshModelingToolsEditorMode::RenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 719 · function

```
FName USkeletalMeshModelingToolsEditorMode::RenameMorphTarget(FName OldName,FName NewName)
```

AST · строки 719–733

```
721 Объявляет — FToolReactivateScope ReactivateScope(this);
723 Объявляет — bool bIsRenamingEditingMorphTarget = (GetEditingMorphTarget() == OldName);
725 Объявляет — FName FinalNewName = GetCurrentEditingCache()->RenameMorphTarget(OldName, NewName);
727 Если (bIsRenamingEditingMorphTarget)
729   Вызывает SetEditingMorphTarget(FinalNewName)
732 Возвращает FinalNewName
```

<a id="sym-97583"></a>

## USkeletalMeshModelingToolsEditorMode::RemoveMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 735 · function

```
void USkeletalMeshModelingToolsEditorMode::RemoveMorphTargets(const TArray<FName> & Names)
```

AST · строки 735–747

```
737 Объявляет — FToolReactivateScope ReactivateScope(this);
739 Объявляет — bool bIsRemovingEditingMorphTarget = Names.Contains(GetEditingMorphTarget());
741 Вызывает GetCurrentEditingCache()->RemoveMorphTargets(Names)
743 Если (bIsRemovingEditingMorphTarget)
745   Вызывает SetEditingMorphTarget(NAME_None)
```

<a id="sym-97584"></a>

## USkeletalMeshModelingToolsEditorMode::DuplicateMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 749 · function

```
TArray<FName> USkeletalMeshModelingToolsEditorMode::DuplicateMorphTargets(const TArray<FName> & Names)
```

AST · строки 749–753

```
751 Объявляет — FToolReactivateScope ReactivateScope(this);
752 Возвращает GetCurrentEditingCache()->DuplicateMorphTargets(Names)
```

<a id="sym-97585"></a>

## USkeletalMeshModelingToolsEditorMode::MirrorMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 755 · function

```
void USkeletalMeshModelingToolsEditorMode::MirrorMorphTargets(const TArray<FName> & Names)
```

AST · строки 755–759

```
757 Объявляет — FToolReactivateScope ReactivateScope(this);
758 Вызывает GetCurrentEditingCache()->MirrorMorphTargets(Names)
```

<a id="sym-97586"></a>

## USkeletalMeshModelingToolsEditorMode::FlipMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 761 · function

```
void USkeletalMeshModelingToolsEditorMode::FlipMorphTargets(const TArray<FName> & Names)
```

AST · строки 761–765

```
763 Объявляет — FToolReactivateScope ReactivateScope(this);
764 Вызывает GetCurrentEditingCache()->FlipMorphTargets(Names)
```

<a id="sym-97587"></a>

## USkeletalMeshModelingToolsEditorMode::MergeMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 767 · function

```
FName USkeletalMeshModelingToolsEditorMode::MergeMorphTargets(const TArray<FName> & Names)
```

AST · строки 767–771

```
769 Объявляет — FToolReactivateScope ReactivateScope(this);
770 Возвращает GetCurrentEditingCache()->MergeMorphTargets(Names)
```

<a id="sym-97588"></a>

## USkeletalMeshModelingToolsEditorMode::ApplyCurrentWeightToMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 773 · function

```
void USkeletalMeshModelingToolsEditorMode::ApplyCurrentWeightToMorphTarget(FName Name)
```

AST · строки 773–777

```
775 Объявляет — FToolReactivateScope ReactivateScope(this);
776 Вызывает GetCurrentEditingCache()->ApplyCurrentWeightToMorphTarget(Name)
```

<a id="sym-97589"></a>

## USkeletalMeshModelingToolsEditorMode::GenerateFlippedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 779 · function

```
void USkeletalMeshModelingToolsEditorMode::GenerateFlippedMorphTargets(const TArray<TPair<FName,FName>> & InPairs)
```

AST · строки 779–783

```
781 Объявляет — FToolReactivateScope ReactivateScope(this);
782 Вызывает GetCurrentEditingCache()->GenerateFlippedMorphTargets(InPairs)
```

<a id="sym-97590"></a>

## USkeletalMeshModelingToolsEditorMode::SetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 785 · function

```
void USkeletalMeshModelingToolsEditorMode::SetMorphTargetWeight(FName MorphTarget,float Weight)
```

AST · строки 785–788

```
787 Возвращает GetCurrentEditingCache()->HandleSetMorphTargetWeight(MorphTarget, Weight)
```

<a id="sym-97591"></a>

## USkeletalMeshModelingToolsEditorMode::GetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 790 · function

```
bool USkeletalMeshModelingToolsEditorMode::GetMorphTargetAutoFill(FName MorphTarget)
```

AST · строки 790–798

```
792 Если (!GetCurrentEditingCache())
794   Возвращает false
797 Возвращает GetCurrentEditingCache()->GetMorphTargetAutoFill(MorphTarget)
```

<a id="sym-97592"></a>

## USkeletalMeshModelingToolsEditorMode::SetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 800 · function

```
void USkeletalMeshModelingToolsEditorMode::SetMorphTargetAutoFill(FName MorphTarget,bool bAutoFill,float PreviousOverrideWeight)
```

AST · строки 800–803

```
802 Возвращает GetCurrentEditingCache()->HandleSetMorphTargetAutoFill(MorphTarget, bAutoFill, PreviousOverrideWeight)
```

<a id="sym-97593"></a>

## USkeletalMeshModelingToolsEditorMode::Exit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 806 · function

```
void USkeletalMeshModelingToolsEditorMode::Exit()
```

AST · строки 806–867

```
808 Объявляет — using namespace UE::SkeletalMeshModelingTools;
810 Если (UModeManagerInteractiveToolsContext* const ModeManagerInteractiveToolsContext = GetModeManager()->GetInteractiveToolsContext())
812   Вызывает ModeManagerInteractiveToolsContext->OnBuildViewportInteractions().RemoveAll(this)
813   Вызывает ModeManagerInteractiveToolsContext->PostBuildViewportInteractions().RemoveAll(this)
816 Вызывает RemoveSkeletalMeshEditorViewportToolbarExtensions()
819 Вызывает SelectionTransformTweaker->Shutdown()
823 Если (SelectionManager != nullptr)
825   Вызывает GetInteractiveToolsContext()->ContextObjectStore->RemoveContextObject(SelectionManager)
826   Вызывает SelectionManager->ClearSelection()
827   Вызывает SelectionManager->Shutdown()
828   Записывает в SelectionManager значение nullptr
832 Если (GetCurrentEditingCache())
834   Вызывает GetCurrentEditingCache()->Destroy()
835   Записывает в CurrentEditingCache значение nullptr
838 Объявляет — UEditorInteractiveToolsContext* InteractiveToolsContext = GetInteractiveToolsContext();
839 Вызывает UE::TransformGizmoUtil::DeregisterTransformGizmoContextObject(InteractiveToolsContext)
840 Вызывает UE::SkeletalMeshGizmoUtils::UnregisterTransformGizmoContextObject(InteractiveToolsContext)
841 Вызывает UE::SkeletalMeshEditorUtils::UnregisterEditorContextObject(InteractiveToolsContext)
843 Объявляет — UEditorInteractiveToolsContext* EditorInteractiveToolsContext = GetInteractiveToolsContext(EToolsContextScope::Editor);
844 Вызывает EditorInteractiveToolsContext->SetDeactivateToolsOnPIEStart(bDeactivateOnPIEStartStateToRestore)
845 Вызывает EditorInteractiveToolsContext->SetDeactivateToolsOnSaveWorld(bDeactivateOnSaveWorldStateToRestore)
848 Вызывает GetInteractiveToolsContext()->ToolManager->SetToolSwitchMode(ToolSwitchModeToRestoreOnExit)
850 Если (Editor.IsValid())
852   Вызывает Editor.Pin()->OnPreSaveAsset().RemoveAll(this)
853   Вызывает Editor.Pin()->OnPreSaveAssetAs().RemoveAll(this)
856 Если (SkeletalMesh.IsValid())
858   Вызывает SkeletalMesh->GetOnPreMeshChange().RemoveAll(this)
859   Вызывает SkeletalMesh->GetOnMeshChanged().RemoveAll(this)
862 Ветка препроцессора — #if ENABLE_STYLUS_SUPPORT
863   Записывает в StylusStateTracker значение nullptr
866 Вызывает UEdMode::Exit()
```

<a id="sym-97594"></a>

## USkeletalMeshModelingToolsEditorMode::Render

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 869 · function

```
void USkeletalMeshModelingToolsEditorMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 869–885

```
871 Вызывает Super::Render(View, Viewport, PDI)
873 Если (GetCurrentEditingCache())
875   Объявляет — auto SetBoneDrawConfig = [Viewport](FSkelDebugDrawConfig& Config) { if (const FAnimationViewportClient* AnimViewportClient = static_cast<FAnimationViewportClient*>(Viewport->GetClient())) { Config.BoneDrawMode = AnimViewportClient->GetBoneDrawMode(); Config.BoneDrawSize = AnimViewportClient->GetBoneDrawSize(); } };
883   Вызывает GetCurrentEditingCache()->Render(PDI, SetBoneDrawConfig)
```

<a id="sym-97595"></a>

## USkeletalMeshModelingToolsEditorMode::Render::__anonbbc307100702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 876 · function

```
USkeletalMeshModelingToolsEditorMode::Render::__anonbbc307100702(FSkelDebugDrawConfig& Config)
```

Лямбда AST · строки 876–882

```
875 Захват лямбды — [Viewport]
877 Если (const FAnimationViewportClient* AnimViewportClient = static_cast<FAnimationViewportClient*>(Viewport->GetClient()))
879   Записывает в Config.BoneDrawMode значение AnimViewportClient->GetBoneDrawMode()
880   Записывает в Config.BoneDrawSize значение AnimViewportClient->GetBoneDrawSize()
```

<a id="sym-97596"></a>

## USkeletalMeshModelingToolsEditorMode::RegisterExtensions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 887 · function

```
void USkeletalMeshModelingToolsEditorMode::RegisterExtensions()
```

AST · строки 887–924

```
889 Объявляет — TArray<ISkeletalMeshModelingModeToolExtension*> Extensions = IModularFeatures::Get().GetModularFeatureImplementations<ISkeletalMeshModelingModeToolExtension>( ISkeletalMeshModelingModeToolExtension::GetModularFeatureName());
891 Если (Extensions.IsEmpty())
893   Завершает вызов без значения
896 Объявляет — UEditorInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext();
898 Объявляет — FExtensionToolQueryInfo ExtensionQueryInfo;
899 Записывает в ExtensionQueryInfo.ToolsContext значение ToolsContext
900 Записывает в ExtensionQueryInfo.AssetAPI значение nullptr
901 Ветка препроцессора — #if ENABLE_STYLUS_SUPPORT
902   Записывает в ExtensionQueryInfo.StylusAPI значение StylusStateTracker.Get()
905 Перебор — for (ISkeletalMeshModelingModeToolExtension* Extension: Extensions)
907   Объявляет — TArray<FExtensionToolDescription> ToolSet;
908   Вызывает Extension->GetExtensionTools(ExtensionQueryInfo, ToolSet)
909   Перебор — for (const FExtensionToolDescription& ToolInfo : ToolSet)
911     Вызывает RegisterTool(ToolInfo.ToolCommand, ToolInfo.ToolName.ToString(), ToolInfo.ToolBuilder)
912     Вызывает ExtensionToolToInfo.Add(ToolInfo.ToolName.ToString(), ToolInfo)
915   Объявляет — TArray<TSubclassOf<UToolTargetFactory>> ExtensionToolTargetFactoryClasses;
916   Если (Extension->GetExtensionToolTargets(ExtensionToolTargetFactoryClasses))
918     Перебор — for (const TSubclassOf<UToolTargetFactory>& ExtensionTargetFactoryClass : ExtensionToolTargetFactoryClasses)
920       Вызывает ToolsContext->TargetManager->AddTargetFactory(NewObject<UToolTargetFactory>(GetToolManager(), ExtensionTargetFactoryClass.Get()))
```

<a id="sym-97597"></a>

## USkeletalMeshModelingToolsEditorMode::TryGetExtensionToolCommandGetter

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 926 · function

```
bool USkeletalMeshModelingToolsEditorMode::TryGetExtensionToolCommandGetter(UInteractiveToolManager * InManager,const UInteractiveTool * InTool,TFunction<const UE::IInteractiveToolCommandsInterface & ()> & GetterOut) const
```

AST · строки 926–950

```
930 Если (!ensure(InManager && InTool) || InManager->GetActiveTool(EToolSide::Mouse) != InTool)
933   Возвращает false
936 Объявляет — const FString ToolName = InManager->GetActiveToolName(EToolSide::Mouse);
937 Если (ToolName.IsEmpty())
939   Возвращает false
942 Объявляет — const FExtensionToolDescription* ToolDescription = ExtensionToolToInfo.Find(ToolName);
943 Если (!ToolDescription || !ToolDescription->ToolCommandsGetter)
945   Возвращает false
948 Записывает в GetterOut значение ToolDescription->ToolCommandsGetter
949 Возвращает true
```

<a id="sym-97598"></a>

## USkeletalMeshModelingToolsEditorMode::GetSelectionManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 952 · function

```
UGeometrySelectionManager * USkeletalMeshModelingToolsEditorMode::GetSelectionManager() const
```

AST · строки 952–955

```
954 Возвращает SelectionManager
```

<a id="sym-97599"></a>

## USkeletalMeshModelingToolsEditorMode::UpdateGeometrySelectionDerivedState

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 957 · function

```
void USkeletalMeshModelingToolsEditorMode::UpdateGeometrySelectionDerivedState()
```

AST · строки 957–961

```
959 Вызывает GeometrySelectionStateWatcher.CheckAndUpdate()
960 Вызывает SkeletonStateUpdater.CheckAndUpdate()
```

<a id="sym-97600"></a>

## USkeletalMeshModelingToolsEditorMode::SetSuspendGeometrySelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 963 · function

```
void USkeletalMeshModelingToolsEditorMode::SetSuspendGeometrySelection(bool bSuspend)
```

AST · строки 963–972

```
965 Если (bSuspendGeometrySelection == bSuspend)
967   Завершает вызов без значения
969 Записывает в bSuspendGeometrySelection значение bSuspend
971 Вызывает UpdateGeometrySelectionDerivedState()
```

<a id="sym-97601"></a>

## USkeletalMeshModelingToolsEditorMode::SetIsUsingToolSkeletonWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 974 · function

```
void USkeletalMeshModelingToolsEditorMode::SetIsUsingToolSkeletonWidget(bool bUsing)
```

AST · строки 974–983

```
976 Если (bIsUsingToolSkeletonWidget == bUsing)
978   Завершает вызов без значения
980 Записывает в bIsUsingToolSkeletonWidget значение bUsing
982 Вызывает SkeletonTreeHostStateUpdater.CheckAndUpdate()
```

<a id="sym-97602"></a>

## USkeletalMeshModelingToolsEditorMode::SetActiveToolModifiesSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 985 · function

```
void USkeletalMeshModelingToolsEditorMode::SetActiveToolModifiesSkeleton(bool bModifies)
```

AST · строки 985–994

```
987 Если (bActiveToolModifiesSkeleton == bModifies)
989   Завершает вызов без значения
991 Записывает в bActiveToolModifiesSkeleton значение bModifies
993 Вызывает SkeletonTreeHostStateUpdater.CheckAndUpdate()
```

<a id="sym-97603"></a>

## USkeletalMeshModelingToolsEditorMode::HandleEditingCacheComponentChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 996 · function

```
void USkeletalMeshModelingToolsEditorMode::HandleEditingCacheComponentChanged()
```

Передаёт управление OnMorphTargetDataChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 996–999

```
998 Вызывает OnMorphTargetDataChangedDelegate.Broadcast()
```

<a id="sym-97604"></a>

## USkeletalMeshModelingToolsEditorMode::HandleEditingCacheSkeletonChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1001 · function

```
void USkeletalMeshModelingToolsEditorMode::HandleEditingCacheSkeletonChanged()
```

AST · строки 1001–1007

```
1003 Вызывает SkeletonReader->ExternalUpdate(GetCurrentEditingCache()->GetEditingMeshComponent()->GetRefSkeleton())
1004 Вызывает TypedToolkit.Pin()->RefreshDynamicMeshSkeletonTreeIfNeeded()
1006 Вызывает SkeletonTreeHostStateUpdater.CheckAndUpdate()
```

<a id="sym-97605"></a>

## USkeletalMeshModelingToolsEditorMode::HandleEditingCachePreviewMeshDeformed

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1009 · function

```
void USkeletalMeshModelingToolsEditorMode::HandleEditingCachePreviewMeshDeformed()
```

Передаёт управление SelectionTransformTweaker->UpdateSelectionFrameTransform без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1009–1012

```
1011 Вызывает SelectionTransformTweaker->UpdateSelectionFrameTransform()
```

<a id="sym-97606"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1014 · function

```
void USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems()
```

AST · строки 1014–1362

```
1016 Объявляет — TWeakObjectPtr<USkeletalMeshModelingToolsEditorMode> WeakThis(this);
1018 Объявляет — const FModelingToolsManagerCommands& ToolManagerCommands = FModelingToolsManagerCommands::Get();
1020 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
1023 Записывает в SelectionManager значение NewObject<UGeometrySelectionManager>(GetToolManager())
1024 Вызывает SelectionManager->Initialize(GetInteractiveToolsContext(), GetToolManager()->GetContextTransactionsAPI())
1026 Объявляет — TUniquePtr<FSkeletalMeshEditingCacheSelectorFactory> SelectorFactory = MakeUnique<FSkeletalMeshEditingCacheSelectorFactory>();
1027 Вызывает SelectorFactory->Init(this)
1028 Вызывает SelectionManager->RegisterSelectorFactory(MoveTemp(SelectorFactory))
1034 Вызывает SelectionManager->OnSelectionModified.AddUObject( this, &USkeletalMeshModelingToolsEditorMode::UpdateGeometrySelectionDerivedState)
1037 Вызывает GetInteractiveToolsContext()->ContextObjectStore->AddContextObject(SelectionManager)
1039 Записывает в SelectionTransformTweaker значение NewObject<USkeletalMeshGeometrySelectionTransformTweaker>()
1040 Вызывает SelectionTransformTweaker->Setup(SelectionManager)
1042 Объявляет — const UModelingToolsModeCustomizationSettings* ModelingEditorSettings = GetDefault<UModelingToolsModeCustomizationSettings>();
1045 Вызывает SelectionManager->SetSelectionColors(ModelingEditorSettings->UnselectedColor, ModelingEditorSettings->HoverOverSelectedColor, ModelingEditorSettings->HoverOverUnselectedColor, ModelingEditorSettings->GeometrySelectedColor, ModelingEditorSettings->GeometrySoftSelectedColor)
1047 Записывает в ActiveGeometrySelectionCommandList значение MakeShared<FUICommandList>()
1049 Объявляет — auto RegisterSelectionCommand = [this, &CommandList](UGeometrySelectionEditCommand* Command, TSharedPtr<FUICommandInfo> UICommand, bool bAlwaysVisible) { ModelingModeCommands.Add(Command); const FUIAction Action( FExecuteAction::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::ExecuteSelectionCommand, Command), FCanExecuteAction::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::CanExecuteSelectionCommand, Command), FIsActionChecked(), (bAlwaysVisible) ? FIsActionButtonVisible() : FIsActionButtonVisible::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::CanExecuteSelectionCommand, Command), EUIActionRepeatMode::RepeatDisabled); CommandList->MapAction(UICommand, Action); ActiveGeometrySelectionCommandList->MapAction(UICommand, Action); };
1063 Объявляет — const FSkeletalMeshModelingToolsCommands& ModeCommands = FSkeletalMeshModelingToolsCommands::Get();
1064 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand>(), ModeCommands.BeginSelectionAction_SelectAll, true)
1065 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand_Invert>(), ModeCommands.BeginSelectionAction_Invert, true)
1066 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand_ExpandToConnected>(), ModeCommands.BeginSelectionAction_ExpandToConnected, true)
1067 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand_InvertConnected>(), ModeCommands.BeginSelectionAction_InvertConnected, true)
1068 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand_Expand>(), ModeCommands.BeginSelectionAction_Expand, true)
1069 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand_Contract>(), ModeCommands.BeginSelectionAction_Contract, true)
1074 Вызывает GetInteractiveToolsContext()->OnRender.AddUObject(this, &USkeletalMeshModelingToolsEditorMode::OnToolContextRender)
1075 Вызывает GetInteractiveToolsContext()->OnDrawHUD.AddUObject(this, &USkeletalMeshModelingToolsEditorMode::OnToolContextDrawHUD)
1079 Объявляет — auto ToggleFromGeometryAction = [WeakThis](EModelingSelectionInteraction_LocalFrameMode LocalFrameMode) { return FUIAction( FExecuteAction::CreateLambda([WeakThis, LocalFrameMode] { if (!WeakThis.IsValid()) { return; } WeakThis->SelectionTransformTweaker->SetLocalFrameMode(LocalFrameMode); UModelingToolsModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UModelingToolsModeCustomizationSettings>(); ModelingEditorSettings->LastMeshSelectionLocalFrameMode = static_cast<int>(LocalFrameMode); ModelingEditorSettings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakThis, LocalFrameMode]() { if (!WeakThis.IsValid()) { return false; } return WeakThis->SelectionTransformTweaker->GetLocalFrameMode() == LocalFrameMode; })); };
1104 Вызывает CommandList->MapAction(ToolManagerCommands.SelectionLocalFrameMode_Geometry, ToggleFromGeometryAction(EModelingSelectionInteraction_LocalFrameMode::FromGeometry))
1106 Вызывает CommandList->MapAction(ToolManagerCommands.SelectionLocalFrameMode_Object, ToggleFromGeometryAction( EModelingSelectionInteraction_LocalFrameMode::FromObject))
1110 Объявляет — FUIAction ToggleHitBackFacesAction = FUIAction( FExecuteAction::CreateLambda([WeakThis] { UModelingToolsModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UModelingToolsModeCustomizationSettings>(); ModelingEditorSettings->bMeshSelectionHitBackFaces = !ModelingEditorSettings->bMeshSelectionHitBackFaces; WeakThis->SelectionManager->SetHitBackFaces(ModelingEditorSettings->bMeshSelectionHitBackFaces); ModelingEditorSettings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakThis]() { if (!WeakThis.IsValid()) { return false; } return WeakThis->SelectionManager->GetHitBackFaces(); }));
1127 Вызывает CommandList->MapAction(ToolManagerCommands.SelectionHitBackFaces, ToggleHitBackFacesAction)
1130 Вызывает CommandList->MapAction(FSkeletalMeshModelingToolsCommands::Get().IsolateSelection, FUIAction( FExecuteAction::CreateLambda([WeakThis] { if (!WeakThis.IsValid() || !WeakThis->GetToolManager() || !WeakThis->GetToolManager()->GetContextTransactionsAPI()) { return; } IToolsContextTransactionsAPI* TransactionsAPI = WeakThis->GetToolManager()->GetContextTransactionsAPI(); TransactionsAPI->BeginUndoTransaction(LOCTEXT("IsolateSelectionTransaction", "Isolate Selection")); if (!WeakThis->IsolateSelection()) { TransactionsAPI->CancelUndoTransaction(); return; } TransactionsAPI->EndUndoTransaction(); }), FCanExecuteAction::CreateLambda([WeakThis]() { return WeakThis.IsValid() && WeakThis->HasActiveGeometrySelection(); })))
1152 Вызывает CommandList->MapAction(FSkeletalMeshModelingToolsCommands::Get().HideSelection, FUIAction( FExecuteAction::CreateLambda([WeakThis] { if (!WeakThis.IsValid() || !WeakThis->GetToolManager() || !WeakThis->GetToolManager()->GetContextTransactionsAPI()) { return; } IToolsContextTransactionsAPI* TransactionsAPI = WeakThis->GetToolManager()->GetContextTransactionsAPI(); TransactionsAPI->BeginUndoTransaction(LOCTEXT("HideSelectionTransaction", "Hide Selection")); if (!WeakThis->HideSelection()) { TransactionsAPI->CancelUndoTransaction(); return; } TransactionsAPI->EndUndoTransaction(); }), FCanExecuteAction::CreateLambda([WeakThis]() { return WeakThis.IsValid() && WeakThis->HasActiveGeometrySelection(); })))
1174 Вызывает CommandList->MapAction(FSkeletalMeshModelingToolsCommands::Get().ShowFullMesh, FUIAction( FExecuteAction::CreateLambda([WeakThis] { if (!WeakThis.IsValid() || !WeakThis->GetToolManager() || !WeakThis->GetToolManager()->GetContextTransactionsAPI()) { return; } IToolsContextTransactionsAPI* TransactionsAPI = WeakThis->GetToolManager()->GetContextTransactionsAPI(); TransactionsAPI->BeginUndoTransaction(LOCTEXT("ShowFullMeshTransaction", "Show Full Mesh")); if (!WeakThis->ShowFullMesh()) { TransactionsAPI->CancelUndoTransaction(); return; } TransactionsAPI->EndUndoTransaction(); }), FCanExecuteAction::CreateLambda([WeakThis]() { return WeakThis.IsValid() && WeakThis->CurrentEditingCache && WeakThis->CurrentEditingCache->HasIsolation(); })))
1197 Объявляет — FUIAction ToggleSoftSelectionAction = FUIAction( FExecuteAction::CreateLambda([WeakThis] { if (!WeakThis.IsValid()) { return; } bool bIsSoftSelectionEnabled = WeakThis->SelectionManager->IsSoftSelectionEnabled(); WeakThis->SelectionManager->SetSoftSelectionEnabled(!bIsSoftSelectionEnabled); }), FCanExecuteAction::CreateLambda([WeakThis]() { if (!WeakThis.IsValid()) { return false; } return WeakThis->IsGeometrySelectionActive(); }), FIsActionChecked::CreateLambda([WeakThis]() { if (!WeakThis.IsValid()) { return false; } return WeakThis->SelectionManager->IsSoftSelectionEnabled(); }));
1223 Вызывает CommandList->MapAction(ToolManagerCommands.SelectionEnableSoftSelection, ToggleSoftSelectionAction)
1226 Объявляет — FUIAction MirrorEditingMorphTargetAction = FUIAction( FExecuteAction::CreateLambda([WeakThis] { if (!WeakThis.IsValid() || !WeakThis->GetToolManager() || !WeakThis->GetToolManager()->GetContextTransactionsAPI()) { return; } FName MorphTargetName = WeakThis->GetEditingMorphTarget(); FText Title = FText::Format( LOCTEXT("MirrorEditingMorphTransaction", "Mirror {0}"), FText::FromName(MorphTargetName)); IToolsContextTransactionsAPI* TransactionsAPI = WeakThis->GetToolManager()->GetContextTransactionsAPI(); TransactionsAPI->BeginUndoTransaction(Title); WeakThis->MirrorMorphTargets({MorphTargetName}); TransactionsAPI->EndUndoTransaction(); }), FCanExecuteAction::CreateLambda([WeakThis]() { if (!WeakThis.IsValid()) { return false; } return WeakThis->GetEditingMorphTarget() != NAME_None && WeakThis->IsGeometrySelectionActive(); }));
1251 Вызывает CommandList->MapAction(FSkeletalMeshModelingToolsCommands::Get().MirrorEditingMorphTarget, MirrorEditingMorphTargetAction)
1254 Объявляет — FUIAction FlipEditingMorphTargetAction = FUIAction( FExecuteAction::CreateLambda([WeakThis] { if (!WeakThis.IsValid() || !WeakThis->GetToolManager() || !WeakThis->GetToolManager()->GetContextTransactionsAPI()) { return; } FName MorphTargetName = WeakThis->GetEditingMorphTarget(); FText Title = FText::Format( LOCTEXT("FlipEditingMorphTransaction", "Flip {0}"), FText::FromName(MorphTargetName)); IToolsContextTransactionsAPI* TransactionsAPI = WeakThis->GetToolManager()->GetContextTransactionsAPI(); TransactionsAPI->BeginUndoTransaction(Title); WeakThis->FlipMorphTargets({MorphTargetName}); TransactionsAPI->EndUndoTransaction(); }), FCanExecuteAction::CreateLambda([WeakThis]() { if (!WeakThis.IsValid()) { return false; } return WeakThis->GetEditingMorphTarget() != NAME_None && WeakThis->IsGeometrySelectionActive(); }));
1279 Вызывает CommandList->MapAction(FSkeletalMeshModelingToolsCommands::Get().FlipEditingMorphTarget, FlipEditingMorphTargetAction)
1281 Вызывает CommandList->MapAction(FSkeletalMeshModelingToolsCommands::Get().ShowQuickAccessMenu, FExecuteAction::CreateUObject(this, &USkeletalMeshModelingToolsEditorMode::ShowQuickAccessMenu))
1284 Вызывает CommandList->MapAction(FSkeletalMeshModelingToolsCommands::Get().ToggleHotkeyHints, FExecuteAction::CreateLambda([WeakThis]() { if (WeakThis.IsValid()) { WeakThis->bShowHotkeyHints = !WeakThis->bShowHotkeyHints; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakThis]() { return WeakThis.IsValid() && WeakThis->bShowHotkeyHints; }))
1299 Объявляет — auto RegisterSelectionMode = [WeakThis](UGeometrySelectionManager::EMeshTopologyMode TopoMode, UE::Geometry::EGeometryElementType ElementMode, TSharedPtr<FUICommandInfo> UICommand) { WeakThis->Toolkit->GetToolkitCommands()->MapAction(UICommand, FExecuteAction::CreateLambda([WeakThis, TopoMode, ElementMode]() { if ( WeakThis.IsValid() && WeakThis->GetToolManager() && WeakThis->GetToolManager()->GetContextTransactionsAPI()) { // Accept/complete active tool before switching selection mode UInteractiveToolManager* ToolManager = WeakThis->GetToolManager(); if (ToolManager->HasActiveTool(EToolSide::Left)) { EToolShutdownType ShutdownType = ToolManager->CanAcceptActiveTool(EToolSide::Left) ? EToolShutdownType::Accept : EToolShutdownType::Completed; ToolManager->DeactivateTool(EToolSide::Left, ShutdownType); } IToolsContextTransactionsAPI* TransactionsAPI = ToolManager->GetContextTransactionsAPI(); TransactionsAPI->BeginUndoTransaction(LOCTEXT("ChangeSelectionMode", "Selection Mode")); if (WeakThis->GetCurrentEditingCache() && WeakThis->GetCurrentEditingCache()->HasIsolation()) { UE::Geometry::EGeometryTopologyType NewTopologyType = (TopoMode == UGeometrySelectionManager::EMeshTopologyMode::Polygroup) ? UE::Geometry::EGeometryTopologyType::Polygroup : UE::Geometry::EGeometryTopologyType::Triangle; WeakThis->GetCurrentEditingCache()->ConvertIsolationForTopologyMode(NewTopologyType); } WeakThis->SelectionManager->SetMeshSelectionTypeAndMode(ElementMode, TopoMode, TopoMode != UGeometrySelectionManager::EMeshTopologyMode::None); TransactionsAPI->EndUndoTransaction(); if (UModelingToolsModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UModelingToolsModeCustomizationSettings>()) { ModelingEditorSettings->LastMeshSelectionTopologyMode = static_cast<int>(TopoMode); ModelingEditorSettings->LastMeshSelectionElementType = static_cast<int>(ElementMode); ModelingEditorSettings->SaveConfig(); } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakThis, TopoMode, ElementMode]() { if (!WeakThis.IsValid() || !WeakThis->SelectionManager) { return false; } // Don't want to show the current active mode when a tool is running, it would be quite confusing if (WeakThis->bSuspendGeometrySelection) { return false; } return WeakThis->SelectionManager->GetMeshTopologyMode() == TopoMode && WeakThis->SelectionManager->GetSelectionElementType() == ElementMode; }), EUIActionRepeatMode::RepeatDisabled); };
1354 Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::None, UGeometrySelectionManager::EGeometryElementType::Face, ToolManagerCommands.MeshSelectionModeAction_NoSelection)
1355 Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Triangle, UGeometrySelectionManager::EGeometryElementType::Face, ToolManagerCommands.MeshSelectionModeAction_MeshTriangles)
1356 Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Triangle, UGeometrySelectionManager::EGeometryElementType::Vertex, ToolManagerCommands.MeshSelectionModeAction_MeshVertices)
1357 Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Triangle, UGeometrySelectionManager::EGeometryElementType::Edge, ToolManagerCommands.MeshSelectionModeAction_MeshEdges)
1358 Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Polygroup, UGeometrySelectionManager::EGeometryElementType::Face, ToolManagerCommands.MeshSelectionModeAction_GroupFaces)
1359 Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Polygroup, UGeometrySelectionManager::EGeometryElementType::Vertex, ToolManagerCommands.MeshSelectionModeAction_GroupCorners)
1360 Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Polygroup, UGeometrySelectionManager::EGeometryElementType::Edge, ToolManagerCommands.MeshSelectionModeAction_GroupEdges)
```

<a id="sym-97607"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1050 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100802(UGeometrySelectionEditCommand* Command, TSharedPtr<FUICommandInfo> UICommand, bool bAlwaysVisible)
```

Лямбда AST · строки 1050–1061

```
1049 Захват лямбды — [this, &CommandList]
1051 Вызывает ModelingModeCommands.Add(Command)
1052 Объявляет — const FUIAction Action( FExecuteAction::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::ExecuteSelectionCommand, Command), FCanExecuteAction::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::CanExecuteSelectionCommand, Command), FIsActionChecked(), (bAlwaysVisible) ? FIsActionButtonVisible() : FIsActionButtonVisible::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::CanExecuteSelectionCommand, Command), EUIActionRepeatMode::RepeatDisabled);
1059 Вызывает CommandList->MapAction(UICommand, Action)
1060 Вызывает ActiveGeometrySelectionCommandList->MapAction(UICommand, Action)
```

<a id="sym-97608"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1080 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100902(EModelingSelectionInteraction_LocalFrameMode LocalFrameMode)
```

Лямбда AST · строки 1080–1102

```
1079 Захват лямбды — [WeakThis]
1081 Возвращает FUIAction( FExecuteAction::CreateLambda([WeakThis, LocalFrameMode] { if (!WeakThis.IsValid()) { return; } WeakThis->SelectionTransformTweaker->SetLocalFrameMode(LocalFrameMode); UModelingToolsModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UModelingToolsModeCustomizationSettings>(); ModelingEditorSettings->LastMeshSelectionLocalFrameMode = static_cast<int>(LocalFrameMode); ModelingEditorSettings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakThis, LocalFrameMode]() { if (!WeakThis.IsValid()) { return false; } return WeakThis->SelectionTransformTweaker->GetLocalFrameMode() == LocalFrameMode; }))
```

<a id="sym-97609"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100902::__anonbbc307100a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1083 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100902::__anonbbc307100a02
```

Лямбда AST · строки 1083–1092

```
1082 Захват лямбды — [WeakThis, LocalFrameMode]
1084 Если (!WeakThis.IsValid())
1086   Завершает вызов без значения
1088 Вызывает WeakThis->SelectionTransformTweaker->SetLocalFrameMode(LocalFrameMode)
1089 Объявляет — UModelingToolsModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UModelingToolsModeCustomizationSettings>();
1090 Записывает в ModelingEditorSettings->LastMeshSelectionLocalFrameMode значение static_cast<int>(LocalFrameMode)
1091 Вызывает ModelingEditorSettings->SaveConfig()
```

<a id="sym-97610"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100902::__anonbbc307100b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1095 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100902::__anonbbc307100b02()
```

Лямбда AST · строки 1095–1101

```
1094 Захват лямбды — [WeakThis, LocalFrameMode]
1096 Если (!WeakThis.IsValid())
1098   Возвращает false
1100 Возвращает WeakThis->SelectionTransformTweaker->GetLocalFrameMode() == LocalFrameMode
```

<a id="sym-97611"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1112 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100c02
```

Лямбда AST · строки 1112–1117

```
1111 Захват лямбды — [WeakThis]
1113 Объявляет — UModelingToolsModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UModelingToolsModeCustomizationSettings>();
1114 Записывает в ModelingEditorSettings->bMeshSelectionHitBackFaces значение !ModelingEditorSettings->bMeshSelectionHitBackFaces
1115 Вызывает WeakThis->SelectionManager->SetHitBackFaces(ModelingEditorSettings->bMeshSelectionHitBackFaces)
1116 Вызывает ModelingEditorSettings->SaveConfig()
```

<a id="sym-97612"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1120 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100d02()
```

Лямбда AST · строки 1120–1126

```
1119 Захват лямбды — [WeakThis]
1121 Если (!WeakThis.IsValid())
1123   Возвращает false
1125 Возвращает WeakThis->SelectionManager->GetHitBackFaces()
```

<a id="sym-97613"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1132 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100e02
```

Лямбда AST · строки 1132–1146

```
1131 Захват лямбды — [WeakThis]
1133 Если (!WeakThis.IsValid() || !WeakThis->GetToolManager() || !WeakThis->GetToolManager()->GetContextTransactionsAPI())
1135   Завершает вызов без значения
1137 Объявляет — IToolsContextTransactionsAPI* TransactionsAPI = WeakThis->GetToolManager()->GetContextTransactionsAPI();
1138 Вызывает TransactionsAPI->BeginUndoTransaction(LOCTEXT("IsolateSelectionTransaction", "Isolate Selection"))
1139 Если (!WeakThis->IsolateSelection())
1141   Вызывает TransactionsAPI->CancelUndoTransaction()
1142   Завершает вызов без значения
1145 Вызывает TransactionsAPI->EndUndoTransaction()
```

<a id="sym-97614"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1148 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307100f02()
```

Лямбда AST · строки 1148–1150

```
1147 Захват лямбды — [WeakThis]
1149 Возвращает WeakThis.IsValid() && WeakThis->HasActiveGeometrySelection()
```

<a id="sym-97615"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1154 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101002
```

Лямбда AST · строки 1154–1168

```
1153 Захват лямбды — [WeakThis]
1155 Если (!WeakThis.IsValid() || !WeakThis->GetToolManager() || !WeakThis->GetToolManager()->GetContextTransactionsAPI())
1157   Завершает вызов без значения
1159 Объявляет — IToolsContextTransactionsAPI* TransactionsAPI = WeakThis->GetToolManager()->GetContextTransactionsAPI();
1160 Вызывает TransactionsAPI->BeginUndoTransaction(LOCTEXT("HideSelectionTransaction", "Hide Selection"))
1161 Если (!WeakThis->HideSelection())
1163   Вызывает TransactionsAPI->CancelUndoTransaction()
1164   Завершает вызов без значения
1167 Вызывает TransactionsAPI->EndUndoTransaction()
```

<a id="sym-97616"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1170 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101102()
```

Лямбда AST · строки 1170–1172

```
1169 Захват лямбды — [WeakThis]
1171 Возвращает WeakThis.IsValid() && WeakThis->HasActiveGeometrySelection()
```

<a id="sym-97617"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1176 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101202
```

Лямбда AST · строки 1176–1190

```
1175 Захват лямбды — [WeakThis]
1177 Если (!WeakThis.IsValid() || !WeakThis->GetToolManager() || !WeakThis->GetToolManager()->GetContextTransactionsAPI())
1179   Завершает вызов без значения
1181 Объявляет — IToolsContextTransactionsAPI* TransactionsAPI = WeakThis->GetToolManager()->GetContextTransactionsAPI();
1182 Вызывает TransactionsAPI->BeginUndoTransaction(LOCTEXT("ShowFullMeshTransaction", "Show Full Mesh"))
1183 Если (!WeakThis->ShowFullMesh())
1185   Вызывает TransactionsAPI->CancelUndoTransaction()
1186   Завершает вызов без значения
1189 Вызывает TransactionsAPI->EndUndoTransaction()
```

<a id="sym-97618"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1192 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101302()
```

Лямбда AST · строки 1192–1194

```
1191 Захват лямбды — [WeakThis]
1193 Возвращает WeakThis.IsValid() && WeakThis->CurrentEditingCache && WeakThis->CurrentEditingCache->HasIsolation()
```

<a id="sym-97619"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1199 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101402
```

Лямбда AST · строки 1199–1206

```
1198 Захват лямбды — [WeakThis]
1200 Если (!WeakThis.IsValid())
1202   Завершает вызов без значения
1204 Объявляет — bool bIsSoftSelectionEnabled = WeakThis->SelectionManager->IsSoftSelectionEnabled();
1205 Вызывает WeakThis->SelectionManager->SetSoftSelectionEnabled(!bIsSoftSelectionEnabled)
```

<a id="sym-97620"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1208 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101502()
```

Лямбда AST · строки 1208–1214

```
1207 Захват лямбды — [WeakThis]
1209 Если (!WeakThis.IsValid())
1211   Возвращает false
1213 Возвращает WeakThis->IsGeometrySelectionActive()
```

<a id="sym-97621"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1216 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101602()
```

Лямбда AST · строки 1216–1222

```
1215 Захват лямбды — [WeakThis]
1217 Если (!WeakThis.IsValid())
1219   Возвращает false
1221 Возвращает WeakThis->SelectionManager->IsSoftSelectionEnabled()
```

<a id="sym-97622"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1228 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101702
```

Лямбда AST · строки 1228–1242

```
1227 Захват лямбды — [WeakThis]
1229 Если (!WeakThis.IsValid() || !WeakThis->GetToolManager() || !WeakThis->GetToolManager()->GetContextTransactionsAPI())
1231   Завершает вызов без значения
1234 Объявляет — FName MorphTargetName = WeakThis->GetEditingMorphTarget();
1235 Объявляет — FText Title = FText::Format( LOCTEXT("MirrorEditingMorphTransaction", "Mirror {0}"), FText::FromName(MorphTargetName));
1236 Объявляет — IToolsContextTransactionsAPI* TransactionsAPI = WeakThis->GetToolManager()->GetContextTransactionsAPI();
1237 Вызывает TransactionsAPI->BeginUndoTransaction(Title)
1239 Вызывает WeakThis->MirrorMorphTargets({MorphTargetName})
1241 Вызывает TransactionsAPI->EndUndoTransaction()
```

<a id="sym-97623"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1244 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101802()
```

Лямбда AST · строки 1244–1250

```
1243 Захват лямбды — [WeakThis]
1245 Если (!WeakThis.IsValid())
1247   Возвращает false
1249 Возвращает WeakThis->GetEditingMorphTarget() != NAME_None && WeakThis->IsGeometrySelectionActive()
```

<a id="sym-97624"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1256 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101902
```

Лямбда AST · строки 1256–1270

```
1255 Захват лямбды — [WeakThis]
1257 Если (!WeakThis.IsValid() || !WeakThis->GetToolManager() || !WeakThis->GetToolManager()->GetContextTransactionsAPI())
1259   Завершает вызов без значения
1262 Объявляет — FName MorphTargetName = WeakThis->GetEditingMorphTarget();
1263 Объявляет — FText Title = FText::Format( LOCTEXT("FlipEditingMorphTransaction", "Flip {0}"), FText::FromName(MorphTargetName));
1264 Объявляет — IToolsContextTransactionsAPI* TransactionsAPI = WeakThis->GetToolManager()->GetContextTransactionsAPI();
1265 Вызывает TransactionsAPI->BeginUndoTransaction(Title)
1267 Вызывает WeakThis->FlipMorphTargets({MorphTargetName})
1269 Вызывает TransactionsAPI->EndUndoTransaction()
```

<a id="sym-97625"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1272 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101a02()
```

Лямбда AST · строки 1272–1278

```
1271 Захват лямбды — [WeakThis]
1273 Если (!WeakThis.IsValid())
1275   Возвращает false
1277 Возвращает WeakThis->GetEditingMorphTarget() != NAME_None && WeakThis->IsGeometrySelectionActive()
```

<a id="sym-97626"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1286 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101b02()
```

Лямбда AST · строки 1286–1291

```
1285 Захват лямбды — [WeakThis]
1287 Если (WeakThis.IsValid())
1289   Записывает в WeakThis->bShowHotkeyHints значение !WeakThis->bShowHotkeyHints
```

<a id="sym-97627"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1294 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101c02()
```

Лямбда AST · строки 1294–1296

```
1293 Захват лямбды — [WeakThis]
1295 Возвращает WeakThis.IsValid() && WeakThis->bShowHotkeyHints
```

<a id="sym-97628"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1300 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101d02(UGeometrySelectionManager::EMeshTopologyMode TopoMode, UE::Geometry::EGeometryElementType ElementMode, TSharedPtr<FUICommandInfo> UICommand)
```

Лямбда AST · строки 1300–1352

```
1299 Захват лямбды — [WeakThis]
1301 Вызывает WeakThis->Toolkit->GetToolkitCommands()->MapAction(UICommand, FExecuteAction::CreateLambda([WeakThis, TopoMode, ElementMode]() { if ( WeakThis.IsValid() && WeakThis->GetToolManager() && WeakThis->GetToolManager()->GetContextTransactionsAPI()) { // Accept/complete active tool before switching selection mode UInteractiveToolManager* ToolManager = WeakThis->GetToolManager(); if (ToolManager->HasActiveTool(EToolSide::Left)) { EToolShutdownType ShutdownType = ToolManager->CanAcceptActiveTool(EToolSide::Left) ? EToolShutdownType::Accept : EToolShutdownType::Completed; ToolManager->DeactivateTool(EToolSide::Left, ShutdownType); } IToolsContextTransactionsAPI* TransactionsAPI = ToolManager->GetContextTransactionsAPI(); TransactionsAPI->BeginUndoTransaction(LOCTEXT("ChangeSelectionMode", "Selection Mode")); if (WeakThis->GetCurrentEditingCache() && WeakThis->GetCurrentEditingCache()->HasIsolation()) { UE::Geometry::EGeometryTopologyType NewTopologyType = (TopoMode == UGeometrySelectionManager::EMeshTopologyMode::Polygroup) ? UE::Geometry::EGeometryTopologyType::Polygroup : UE::Geometry::EGeometryTopologyType::Triangle; WeakThis->GetCurrentEditingCache()->ConvertIsolationForTopologyMode(NewTopologyType); } WeakThis->SelectionManager->SetMeshSelectionTypeAndMode(ElementMode, TopoMode, TopoMode != UGeometrySelectionManager::EMeshTopologyMode::None); TransactionsAPI->EndUndoTransaction(); if (UModelingToolsModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UModelingToolsModeCustomizationSettings>()) { ModelingEditorSettings->LastMeshSelectionTopologyMode = static_cast<int>(TopoMode); ModelingEditorSettings->LastMeshSelectionElementType = static_cast<int>(ElementMode); ModelingEditorSettings->SaveConfig(); } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakThis, TopoMode, ElementMode]() { if (!WeakThis.IsValid() || !WeakThis->SelectionManager) { return false; } // Don't want to show the current active mode when a tool is running, it would be quite confusing if (WeakThis->bSuspendGeometrySelection) { return false; } return WeakThis->SelectionManager->GetMeshTopologyMode() == TopoMode && WeakThis->SelectionManager->GetSelectionElementType() == ElementMode; }), EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-97629"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101d02::__anonbbc307101e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1302 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101d02::__anonbbc307101e02()
```

Лямбда AST · строки 1302–1334

```
1302 Захват лямбды — [WeakThis, TopoMode, ElementMode]
1303 Если ( WeakThis.IsValid() && WeakThis->GetToolManager() && WeakThis->GetToolManager()->GetContextTransactionsAPI())
1306   Объявляет — UInteractiveToolManager* ToolManager = WeakThis->GetToolManager();
1307   Если (ToolManager->HasActiveTool(EToolSide::Left))
1309     Объявляет — EToolShutdownType ShutdownType = ToolManager->CanAcceptActiveTool(EToolSide::Left) ? EToolShutdownType::Accept : EToolShutdownType::Completed;
1312     Вызывает ToolManager->DeactivateTool(EToolSide::Left, ShutdownType)
1315   Объявляет — IToolsContextTransactionsAPI* TransactionsAPI = ToolManager->GetContextTransactionsAPI();
1316   Вызывает TransactionsAPI->BeginUndoTransaction(LOCTEXT("ChangeSelectionMode", "Selection Mode"))
1317   Если (WeakThis->GetCurrentEditingCache() && WeakThis->GetCurrentEditingCache()->HasIsolation())
1319     Объявляет — UE::Geometry::EGeometryTopologyType NewTopologyType = (TopoMode == UGeometrySelectionManager::EMeshTopologyMode::Polygroup) ? UE::Geometry::EGeometryTopologyType::Polygroup : UE::Geometry::EGeometryTopologyType::Triangle;
1322     Вызывает WeakThis->GetCurrentEditingCache()->ConvertIsolationForTopologyMode(NewTopologyType)
1324   Вызывает WeakThis->SelectionManager->SetMeshSelectionTypeAndMode(ElementMode, TopoMode, TopoMode != UGeometrySelectionManager::EMeshTopologyMode::None)
1325   Вызывает TransactionsAPI->EndUndoTransaction()
1327   Если (UModelingToolsModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UModelingToolsModeCustomizationSettings>())
1329     Записывает в ModelingEditorSettings->LastMeshSelectionTopologyMode значение static_cast<int>(TopoMode)
1330     Записывает в ModelingEditorSettings->LastMeshSelectionElementType значение static_cast<int>(ElementMode)
1331     Вызывает ModelingEditorSettings->SaveConfig()
```

<a id="sym-97630"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101d02::__anonbbc307101f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1337 · function

```
USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems::__anonbbc307101d02::__anonbbc307101f02()
```

Лямбда AST · строки 1337–1350

```
1336 Захват лямбды — [WeakThis, TopoMode, ElementMode]
1338 Если (!WeakThis.IsValid() || !WeakThis->SelectionManager)
1340   Возвращает false
1344 Если (WeakThis->bSuspendGeometrySelection)
1346   Возвращает false
1349 Возвращает WeakThis->SelectionManager->GetMeshTopologyMode() == TopoMode && WeakThis->SelectionManager->GetSelectionElementType() == ElementMode
```

<a id="sym-97631"></a>

## USkeletalMeshModelingToolsEditorMode::OnBuildViewportInteractions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1364 · function

```
void USkeletalMeshModelingToolsEditorMode::OnBuildViewportInteractions(UViewportInteractionsBehaviorSource * Source)
```

AST · строки 1364–1399

```
1366 Объявляет — USkeletalMeshModelingToolsGeometryFrustumSelection* GeometryFrustumSelection = Source->AddInteraction<USkeletalMeshModelingToolsGeometryFrustumSelection>();
1368 Вызывает GeometryFrustumSelection->BindSelectionManager(SelectionManager)
1370 Объявляет — USkeletalMeshModelingToolsGeometryClickSelection* GeometryClickSelection = Source->AddInteraction<USkeletalMeshModelingToolsGeometryClickSelection>();
1372 Вызывает GeometryClickSelection->BindSelectionManager(SelectionManager)
1374 Объявляет — USkeletalMeshModelingToolsGeometryDoubleClickSelection* GeometryDoubleClickSelection = Source->AddInteraction<USkeletalMeshModelingToolsGeometryDoubleClickSelection>();
1377 Объявляет — TWeakObjectPtr<USkeletalMeshModelingToolsEditorMode> WeakThis(this);
1378 Вызывает GeometryDoubleClickSelection->BindSelection(SelectionManager, [WeakThis]() -> UPrimitiveComponent* { if (USkeletalMeshModelingToolsEditorMode* Mode = WeakThis.Get()) { if (USkeletalMeshEditingCache* Cache = Mode->GetCurrentEditingCache()) { return Cache->GetEditingMeshComponent(); } } return nullptr; })
1392 Объявляет — USkeletalMeshModelingToolsGeometryHoverInteraction* GeometryHoverInteraction = Source->AddInteraction<USkeletalMeshModelingToolsGeometryHoverInteraction>();
1394 Вызывает GeometryHoverInteraction->BindSelectionManager(SelectionManager)
1396 Объявляет — USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction* GeometrySoftSelectDrag = Source->AddInteraction<USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction>();
1398 Вызывает GeometrySoftSelectDrag->BindSelectionManager(SelectionManager)
```

<a id="sym-97632"></a>

## USkeletalMeshModelingToolsEditorMode::OnBuildViewportInteractions::__anonbbc307102002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1380 · function

```
UPrimitiveComponent * USkeletalMeshModelingToolsEditorMode::OnBuildViewportInteractions::__anonbbc307102002()
```

Лямбда AST · строки 1380–1389

```
1379 Захват лямбды — [WeakThis]
1381 Если (USkeletalMeshModelingToolsEditorMode* Mode = WeakThis.Get())
1383   Если (USkeletalMeshEditingCache* Cache = Mode->GetCurrentEditingCache())
1385     Возвращает Cache->GetEditingMeshComponent()
1388 Возвращает nullptr
```

<a id="sym-97633"></a>

## USkeletalMeshModelingToolsEditorMode::PostBuildViewportInteractions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1401 · function

```
void USkeletalMeshModelingToolsEditorMode::PostBuildViewportInteractions(const UViewportInteractionsBehaviorSource * Source)
```

AST · строки 1401–1406

```
1405 Вызывает ToggleGeometrySelectionViewportInteractions(IsGeometrySelectionActive())
```

<a id="sym-97634"></a>

## USkeletalMeshModelingToolsEditorMode::IsGeometrySelectionActive

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1408 · function

```
bool USkeletalMeshModelingToolsEditorMode::IsGeometrySelectionActive() const
```

AST · строки 1408–1411

```
1410 Возвращает !bSuspendGeometrySelection && SelectionManager->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None
```

<a id="sym-97635"></a>

## USkeletalMeshModelingToolsEditorMode::HasActiveGeometrySelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1413 · function

```
bool USkeletalMeshModelingToolsEditorMode::HasActiveGeometrySelection() const
```

AST · строки 1413–1416

```
1415 Возвращает IsGeometrySelectionActive() && SelectionManager->HasSelection()
```

<a id="sym-97636"></a>

## USkeletalMeshModelingToolsEditorMode::ToggleGeometrySelectionViewportInteractions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1418 · function

```
void USkeletalMeshModelingToolsEditorMode::ToggleGeometrySelectionViewportInteractions(bool bEnable)
```

AST · строки 1418–1432

```
1420 Если (GetModeManager()->GetInteractiveToolsContext()->UsesViewportInteractions())
1422   Объявляет — UViewportInteractionsBehaviorSource* BehaviorSource = GetModeManager()->GetInteractiveToolsContext()->GetViewportInteractionsBehaviorSource();
1424   Вызывает BehaviorSource->FindInteraction(USkeletalMeshModelingToolsGeometryFrustumSelection::StaticClass())->SetEnabled(bEnable)
1425   Вызывает BehaviorSource->FindInteraction(USkeletalMeshModelingToolsGeometryClickSelection::StaticClass())->SetEnabled(bEnable)
1426   Вызывает BehaviorSource->FindInteraction(USkeletalMeshModelingToolsGeometryDoubleClickSelection::StaticClass())->SetEnabled(bEnable)
1427   Вызывает BehaviorSource->FindInteraction(USkeletalMeshModelingToolsGeometryHoverInteraction::StaticClass())->SetEnabled(bEnable)
1428   Вызывает BehaviorSource->FindInteraction(USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::StaticClass())->SetEnabled(bEnable)
1430   Вызывает BehaviorSource->FindInteraction(UViewportMoveYawInteraction::StaticClass())->SetEnabled(!bEnable)
```

<a id="sym-97637"></a>

## USkeletalMeshModelingToolsEditorMode::GetSkeletonStateFactors

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1435 · function

```
USkeletalMeshModelingToolsEditorMode::FSkeletonStateFactors USkeletalMeshModelingToolsEditorMode::GetSkeletonStateFactors()
```

AST · строки 1435–1442

```
1437 Объявляет — FSkeletonStateFactors Factors;
1438 Записывает в Factors.bIsGeometrySelectionActive значение IsGeometrySelectionActive()
1439 Записывает в Factors.DesiredSkeletonState значение DesiredSkeletonState
1441 Возвращает Factors
```

<a id="sym-97638"></a>

## USkeletalMeshModelingToolsEditorMode::CreateToolkit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1444 · function

```
void USkeletalMeshModelingToolsEditorMode::CreateToolkit()
```

AST · строки 1444–1449

```
1446 Объявляет — TSharedPtr<FSkeletalMeshModelingToolsEditorModeToolkit> NewToolKit = MakeShareable(new FSkeletalMeshModelingToolsEditorModeToolkit);
1447 Записывает в Toolkit значение NewToolKit
1448 Записывает в TypedToolkit значение NewToolKit
```

<a id="sym-97639"></a>

## USkeletalMeshModelingToolsEditorMode::IsCompatibleWith

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1451 · function

```
bool USkeletalMeshModelingToolsEditorMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

AST · строки 1451–1459

```
1453 Если (OtherModeID == FPersonaEditModes::SkeletonSelection)
1455   Возвращает true
1458 Возвращает Super::IsCompatibleWith(OtherModeID)
```

<a id="sym-97640"></a>

## USkeletalMeshModelingToolsEditorMode::Tick

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1461 · function

```
void USkeletalMeshModelingToolsEditorMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 1461–1470

```
1463 Вызывает Super::Tick(ViewportClient, DeltaTime)
1466 Если (GetCurrentEditingCache())
1468   Вызывает GetCurrentEditingCache()->Tick()
```

<a id="sym-97641"></a>

## USkeletalMeshModelingToolsEditorMode::HandleClick

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1472 · function

```
bool USkeletalMeshModelingToolsEditorMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 1472–1495

```
1474 Если (GetCurrentEditingCache() && GetCurrentEditingCache()->HandleClick(HitProxy))
1476   Возвращает true
1480 Если (TSharedPtr<ISkeletalMeshEditorBinding> EditorBindingPtr = GetEditorBinding())
1482   Объявляет — TArray<FName> Selected;
1483   Если (HitProxy && EditorBindingPtr->GetNameFunction())
1485     Если (TOptional<FName> BoneName = EditorBindingPtr->GetNameFunction()(HitProxy))
1487       Вызывает Selected.Emplace(*BoneName)
1491   Вызывает GetModeBinding()->GetNotifier()->HandleNotification(Selected, ESkeletalMeshNotifyType::BonesSelected)
1494 Возвращает Super::HandleClick(InViewportClient, HitProxy, Click)
```

<a id="sym-97642"></a>

## USkeletalMeshModelingToolsEditorMode::PostUndo

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1497 · function

```
void USkeletalMeshModelingToolsEditorMode::PostUndo()
```

Передаёт управление Super::PostUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1497–1500

```
1499 Вызывает Super::PostUndo()
```

<a id="sym-97643"></a>

## USkeletalMeshModelingToolsEditorMode::OnRequestClose

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1502 · function

```
bool USkeletalMeshModelingToolsEditorMode::OnRequestClose()
```

AST · строки 1502–1537

```
1504 Если (GetCurrentEditingCache())
1506   Объявляет — int32 ChangeCount = GetCurrentEditingCache()->GetEditingMeshComponent()->GetChangeCount();
1507   Если (ChangeCount > 0 && GetSkeletalMesh())
1509     Объявляет — EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNoCancel, FText::Format( LOCTEXT("Prompt_SkeletalMeshModelingToolsClose", "Skeletal Mesh \"{0}\" has {1} unapplied {1}|plural(one=change,other=changes). Would you like to apply before closing?"), FText::FromString(GetSkeletalMesh()->GetPathName()), ChangeCount));
1517     Выбор ветви — switch (Reply)
1519       Ветка EAppReturnType::Yes
1521         Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyChangesToAssetOnModeExit", "Apply Changes To Skeletal Mesh"));
1522         Вызывает GetCurrentEditingCache()->ApplyChanges()
1523         Возвращает true
1525       Ветка EAppReturnType::No
1527         Объявляет — FScopedTransaction Transaction(LOCTEXT("DiscardChangesOnModeExit", "Discard Pending Changes"));
1528         Вызывает GetCurrentEditingCache()->DiscardChanges()
1529         Возвращает true
1531       Ветка EAppReturnType::Cancel
1532         Возвращает false
1536 Возвращает Super::OnRequestClose()
```

<a id="sym-97644"></a>

## USkeletalMeshModelingToolsEditorMode::ComputeBoundingBoxForViewportFocus

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1539 · function

```
bool USkeletalMeshModelingToolsEditorMode::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox) const
```

AST · строки 1539–1614

```
1542 Если (GetToolManager()->HasAnyActiveTool())
1544   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
1545   Объявляет — IInteractiveToolCameraFocusAPI* FocusAPI = Cast<IInteractiveToolCameraFocusAPI>(Tool);
1546   Если (FocusAPI && FocusAPI->SupportsWorldSpaceFocusBox())
1548     Записывает в InOutBox значение FocusAPI->GetWorldSpaceFocusBox()
1549     Возвращает true
1553 Если (HasActiveGeometrySelection())
1555   Объявляет — UE::Geometry::FGeometrySelectionBounds SelectionBounds;
1556   Вызывает GetSelectionManager()->GetSelectionBounds(SelectionBounds)
1557   Объявляет — FBox FocusBox = (FBox)SelectionBounds.WorldBounds;
1558   Объявляет — const double MaxDimension = FocusBox.GetExtent().GetMax();
1559   Записывает в InOutBox значение FocusBox.ExpandBy(MaxDimension * 0.2)
1560   Возвращает true
1563 Если (GetCurrentEditingCache())
1565   Объявляет — TArray<FName> Selection = GetCurrentEditingCache()->GetSelectedBones();
1568   Если (!Selection.IsEmpty())
1570     Объявляет — const FReferenceSkeleton& RefSkeleton = GetCurrentEditingCache()->GetEditingMeshComponent()->GetRefSkeleton();
1571     Объявляет — TArray<FTransform> WorldTransforms = GetCurrentEditingCache()->GetComponentSpaceBoneTransforms();
1572     Объявляет — FTransform MeshTransform = GetCurrentEditingCache()->GetTransform();
1573     Перебор — for (FTransform& Transform : WorldTransforms)
1575       Обновляет Transform операцией *= с MeshTransform
1578     Объявляет — TArray<FName> AllChildren;
1580     Перебор — for (const FName& BoneName: Selection)
1582       Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
1583       Если (BoneIndex > INDEX_NONE && WorldTransforms.IsValidIndex(BoneIndex))
1586         Обновляет InOutBox операцией += с WorldTransforms[BoneIndex].GetLocation()
1589         Объявляет — TArray<int32> Children;
1590         Вызывает RefSkeleton.GetDirectChildBones(BoneIndex, Children)
1591         Вызывает Algo::Transform(Children, AllChildren, [&RefSkeleton](int ChildrenIndex) { return RefSkeleton.GetBoneName(ChildrenIndex); })
1599     Перебор — for (const FName& BoneName: AllChildren)
1601       Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
1602       Если (BoneIndex > INDEX_NONE && WorldTransforms.IsValidIndex(BoneIndex))
1604         Обновляет InOutBox операцией += с WorldTransforms[BoneIndex].GetLocation()
1608     Возвращает true
1613 Возвращает Super::ComputeBoundingBoxForViewportFocus(Actor, PrimitiveComponent, InOutBox)
```

<a id="sym-97645"></a>

## USkeletalMeshModelingToolsEditorMode::ComputeBoundingBoxForViewportFocus::__anonbbc307102102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1592 · function

```
USkeletalMeshModelingToolsEditorMode::ComputeBoundingBoxForViewportFocus::__anonbbc307102102(int ChildrenIndex)
```

Лямбда AST · строки 1592–1594

```
1591 Захват лямбды — [&RefSkeleton]
1593 Возвращает RefSkeleton.GetBoneName(ChildrenIndex)
```

<a id="sym-97646"></a>

## USkeletalMeshModelingToolsEditorMode::OnToolStarted

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1616 · function

```
void USkeletalMeshModelingToolsEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 1616–1628

```
1621 Записывает в ActiveToolCommandList значение MakeShared<FUICommandList>()
1623 Вызывает FSkeletalMeshModelingToolsActionCommands::UpdateToolCommandBinding(Tool, ActiveToolCommandList, false)
1624 Если (TryGetExtensionToolCommandGetter(Manager, Tool, ExtensionToolCommandsGetter) && ensure(ExtensionToolCommandsGetter))
1626   Вызывает ExtensionToolCommandsGetter().BindCommandsForCurrentTool(ActiveToolCommandList, Tool)
```

<a id="sym-97647"></a>

## USkeletalMeshModelingToolsEditorMode::RegisterTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1630 · function

```
void USkeletalMeshModelingToolsEditorMode::RegisterTool(TSharedPtr<FUICommandInfo> UICommand,FString ToolIdentifier,UInteractiveToolBuilder * Builder,EToolsContextScope ToolScope)
```

AST · строки 1630–1638

```
1632 Если (UICommand.IsValid() && !ToolIdentifier.IsEmpty())
1634   Вызывает ToolIdentifierToCommand.Add(ToolIdentifier, UICommand)
1637 Вызывает Super::RegisterTool(UICommand, MoveTemp(ToolIdentifier), Builder, ToolScope)
```

<a id="sym-97648"></a>

## USkeletalMeshModelingToolsEditorMode::FindCommandForTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1640 · function

```
TSharedPtr<FUICommandInfo> USkeletalMeshModelingToolsEditorMode::FindCommandForTool(const FString & ToolIdentifier) const
```

AST · строки 1640–1647

```
1642 Если (const TSharedPtr<FUICommandInfo>* Found = ToolIdentifierToCommand.Find(ToolIdentifier))
1644   Возвращает *Found
1646 Возвращает nullptr
```

<a id="sym-97649"></a>

## USkeletalMeshModelingToolsEditorMode::OnToolPostBuild

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1649 · function

```
void USkeletalMeshModelingToolsEditorMode::OnToolPostBuild(UInteractiveToolManager * InToolManager,EToolSide InSide,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & ToolState)
```

AST · строки 1649–1674

```
1654 Если (GetSelectionManager() && GetSelectionManager()->HasSelection())
1656   Вызывает ensureMsgf(!GetSelectionManager()->HasSavedSelection(), TEXT("Selection manager should not already have a saved selection before we save-on-clear here in tool setup."))
1657   Вызывает GetSelectionManager()->ClearSelection(/*bSaveSelectionBeforeClear*/ true)
1660 Если (GetCurrentEditingCache()->HasIsolation())
1662   Вызывает ensureMsgf(!GetCurrentEditingCache()->HasSavedIsolation(), TEXT("Editing Cache should not already have a saved isolation before we save-on-clear here in tool setup."))
1663   Объявляет — constexpr bool bSaveIsolation = true;
1664   Вызывает GetCurrentEditingCache()->ShowFullMesh(bSaveIsolation)
1668 Вызывает ToggleBoneManipulation(false)
1671 Вызывает SetSuspendGeometrySelection(true)
1673 Записывает в LastActivatedToolName значение InToolManager->GetActiveToolName(InSide)
```

<a id="sym-97650"></a>

## USkeletalMeshModelingToolsEditorMode::MouseEnter

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1676 · function

```
bool USkeletalMeshModelingToolsEditorMode::MouseEnter(FEditorViewportClient *,FViewport *,int32,int32)
```

AST · строки 1676–1690

```
1680 Если (FSlateApplication::Get().AnyMenusVisible())
1682   Возвращает false
1685 Если (UPersonaEditorModeManagerContext* PersonaModeManagerContext = GetInteractiveToolsContext()->ContextObjectStore->FindContext<UPersonaEditorModeManagerContext>())
1687   Вызывает PersonaModeManagerContext->SetFocusInViewport()
1689 Возвращает false
```

<a id="sym-97651"></a>

## USkeletalMeshModelingToolsEditorMode::OnToolEndedWithStatus

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1692 · function

```
void USkeletalMeshModelingToolsEditorMode::OnToolEndedWithStatus(UInteractiveToolManager * Manager,UInteractiveTool * Tool,EToolShutdownType ShutdownType)
```

AST · строки 1692–1757

```
1695 Объявляет — bool bRestoreEverything = (ShutdownType == EToolShutdownType::Cancel);
1696 Объявляет — bool bCanRestoreIsolation = false;
1698 Если (ISkeletalMeshGeometryIsolationAwareTool* IsolateAwareTool = Cast<ISkeletalMeshGeometryIsolationAwareTool>(Tool))
1700   Записывает в bCanRestoreIsolation значение bRestoreEverything || IsolateAwareTool->IsInputIsolationValidOnOutput()
1703 Если (bCanRestoreIsolation)
1705   Вызывает GetCurrentEditingCache()->RestoreSavedIsolation()
1707 Иначе
1709   Вызывает GetCurrentEditingCache()->DiscardSavedIsolation()
1711 Вызывает ensureMsgf(!GetCurrentEditingCache()->HasSavedIsolation(), TEXT("Editing Cache's saved isolation should be cleared on tool end."))
1714 Объявляет — bool bCanRestoreSelection = false;
1715 Если (IInteractiveToolManageGeometrySelectionAPI* ManageSelectionTool = Cast<IInteractiveToolManageGeometrySelectionAPI>(Tool))
1717   Записывает в bCanRestoreSelection значение bRestoreEverything || ManageSelectionTool->IsInputSelectionValidOnOutput()
1720 Если (bCanRestoreSelection)
1722   Вызывает GetSelectionManager()->RestoreSavedSelection()
1724 Иначе
1726   Вызывает GetSelectionManager()->DiscardSavedSelection()
1729 Вызывает ensureMsgf(!GetSelectionManager()->HasSavedSelection(), TEXT("Selection manager's saved selection should be cleared on tool end."))
1731 Если (ActiveToolCommandList.IsValid())
1733   Вызывает FSkeletalMeshModelingToolsActionCommands::UpdateToolCommandBinding(Tool, ActiveToolCommandList, true)
1734   Если (ExtensionToolCommandsGetter)
1736     Вызывает ExtensionToolCommandsGetter().UnbindActiveCommands(ActiveToolCommandList)
1739 Записывает в ExtensionToolCommandsGetter значение nullptr
1740 Вызывает ActiveToolCommandList.Reset()
1742 Вызывает ToggleBoneManipulation(true)
1744 Вызывает SetSuspendGeometrySelection(false)
1746 Если (bApplyChangesToAssetOnToolEnd)
1748   Записывает в bApplyChangesToAssetOnToolEnd значение false
1749   Если (HasUnappliedChanges())
1753     Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyChangesToAssetOnToolEnd","Apply Changes To Skeletal Mesh"));
1754     Вызывает ApplyChanges()
```

<a id="sym-97652"></a>

## USkeletalMeshModelingToolsEditorMode::InputKey

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1759 · function

```
bool USkeletalMeshModelingToolsEditorMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 1759–1777

```
1761 Если (Event != IE_Released)
1763   Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
1764   Если (ActiveToolCommandList.IsValid() && ActiveToolCommandList->ProcessCommandBindings(Key, ModifierKeys, Event == IE_Repeat))
1767     Возвращает true
1769   Если (IsGeometrySelectionActive() && ActiveGeometrySelectionCommandList.IsValid() && ActiveGeometrySelectionCommandList->ProcessCommandBindings(Key, ModifierKeys, Event == IE_Repeat))
1773     Возвращает true
1776 Возвращает Super::InputKey(ViewportClient, Viewport, Key, Event)
```

<a id="sym-97653"></a>

## USkeletalMeshModelingToolsEditorMode::OnToolContextRender

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1779 · function

```
void USkeletalMeshModelingToolsEditorMode::OnToolContextRender(IToolsContextRenderAPI * ToolsContextRenderAPI)
```

Передаёт управление SelectionManager->DebugRender с аргументами ToolsContextRenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 1779–1782

```
1781 Вызывает SelectionManager->DebugRender(ToolsContextRenderAPI)
```

<a id="sym-97654"></a>

## USkeletalMeshModelingToolsEditorMode::OnToolContextDrawHUD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1784 · function

```
void USkeletalMeshModelingToolsEditorMode::OnToolContextDrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * ToolsContextRenderAPI)
```

AST · строки 1784–1787

```
1785 Пустое тело функции.
```

<a id="sym-97655"></a>

## USkeletalMeshModelingToolsEditorMode::ShouldToolStartBeAllowed

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1789 · function

```
bool USkeletalMeshModelingToolsEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1789–1794

```
1793 Возвращает true
```

<a id="sym-97656"></a>

## USkeletalMeshModelingToolsEditorMode::InputDelta

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1798 · function

```
bool USkeletalMeshModelingToolsEditorMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 1798–1865

```
1801 Объявляет — const ECoordSystem CoordSystem = InViewportClient->GetWidgetCoordSystemSpace();
1802 Если (SelectionTransformTweaker->IsEditingTransform())
1804   Вызывает SelectionTransformTweaker->TweakTransform(InDrag, InRot, InScale, CoordSystem == COORD_World)
1807 Если (GetCurrentEditingCache() && GetCurrentEditingCache()->GetSkeletonPoser()->IsRecordingPoseChange())
1810   Объявляет — const EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
1812   Если (CurrentAxis != EAxisList::Type::None)
1814     Объявляет — URefSkeletonPoser* Poser = GetCurrentEditingCache()->GetSkeletonPoser();
1816     Объявляет — int32 BoneIndex = GetCurrentEditingCache()->GetFirstSelectedBoneIndex();
1817     Объявляет — const FTransform& ComponentTransform = GetCurrentEditingCache()->GetTransform();
1818     Объявляет — const FTransform& ComponentSpaceTransform = Poser->GetComponentSpaceTransform(BoneIndex);
1819     Объявляет — FTransform BoneGlobal = ComponentSpaceTransform * ComponentTransform;
1821     Объявляет — FTransform BaseTransform = BoneGlobal;
1822     Если (TOptional<FTransform> Additive = Poser->GetBoneAdditiveTransform(BoneIndex))
1824       Записывает в BaseTransform значение BoneGlobal.GetRelativeTransformReverse(*Additive)
1827     Вызывает Poser->ModifyBoneAdditiveTransform(BoneIndex, [&BaseTransform, &InDrag, &InRot, &InScale, &CoordSystem](FTransform& InTransform) { FVector Offset = BaseTransform.TransformVector(InDrag); FVector RotAxis; float RotAngle; InRot.Quaternion().ToAxisAndAngle(RotAxis, RotAngle); FVector4 BoneSpaceAxis = BaseTransform.TransformVectorNoScale(RotAxis); //Calculate the new delta rotation FQuat DeltaQuat(BoneSpaceAxis, RotAngle); DeltaQuat.Normalize(); FQuat NewRotation = (InTransform * FTransform(DeltaQuat)).GetRotation(); FVector4 BoneSpaceScaleOffset; if (CoordSystem == COORD_World) { BoneSpaceScaleOffset = BaseTransform.TransformVector(InScale); } else { BoneSpaceScaleOffset = InScale; } InTransform.SetTranslation(InTransform.GetTranslation() + Offset); InTransform.SetRotation(NewRotation); InTransform.SetScale3D(InTransform.GetScale3D() + BoneSpaceScaleOffset); })
1860     Возвращает true
1864 Возвращает false
```

<a id="sym-97657"></a>

## USkeletalMeshModelingToolsEditorMode::InputDelta::__anonbbc307102202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1829 · function

```
USkeletalMeshModelingToolsEditorMode::InputDelta::__anonbbc307102202(FTransform& InTransform)
```

Лямбда AST · строки 1829–1858

```
1828 Захват лямбды — [&BaseTransform, &InDrag, &InRot, &InScale, &CoordSystem]
1830 Объявляет — FVector Offset = BaseTransform.TransformVector(InDrag);
1832 Объявляет — FVector RotAxis;
1833 Объявляет — float RotAngle;
1834 Вызывает InRot.Quaternion().ToAxisAndAngle(RotAxis, RotAngle)
1836 Объявляет — FVector4 BoneSpaceAxis = BaseTransform.TransformVectorNoScale(RotAxis);
1839 Объявляет — FQuat DeltaQuat(BoneSpaceAxis, RotAngle);
1840 Вызывает DeltaQuat.Normalize()
1842 Объявляет — FQuat NewRotation = (InTransform * FTransform(DeltaQuat)).GetRotation();
1844 Объявляет — FVector4 BoneSpaceScaleOffset;
1846 Если (CoordSystem == COORD_World)
1848   Записывает в BoneSpaceScaleOffset значение BaseTransform.TransformVector(InScale)
1850 Иначе
1852   Записывает в BoneSpaceScaleOffset значение InScale
1855 Вызывает InTransform.SetTranslation(InTransform.GetTranslation() + Offset)
1856 Вызывает InTransform.SetRotation(NewRotation)
1857 Вызывает InTransform.SetScale3D(InTransform.GetScale3D() + BoneSpaceScaleOffset)
```

<a id="sym-97658"></a>

## USkeletalMeshModelingToolsEditorMode::DrawHUD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1867 · function

```
void USkeletalMeshModelingToolsEditorMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 1867–1877

```
1870 Если (GetCurrentEditingCache())
1873   Вызывает GetCurrentEditingCache()->DrawHUD(ViewportClient, Viewport, View, Canvas)
1876 Вызывает DrawActiveToolHotkeyHints(Viewport, Canvas)
```

<a id="sym-97659"></a>

## USkeletalMeshModelingToolsEditorMode::DrawActiveToolHotkeyHints

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 1879 · function

```
void USkeletalMeshModelingToolsEditorMode::DrawActiveToolHotkeyHints(FViewport * Viewport,FCanvas * Canvas) const
```

AST · строки 1879–2018

```
1881 Если (Canvas == nullptr || Viewport == nullptr)
1883   Завершает вызов без значения
1886 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
1887 Объявляет — UInteractiveTool* ActiveTool = ToolManager ? ToolManager->GetActiveTool(EToolSide::Left) : nullptr;
1889 Операция — using FHotkeyHint = IHotkeyHintProvider::FHotkeyHint;
1890 Объявляет — TArray<FHotkeyHint> Hints;
1894 Объявляет — const FSkeletalMeshModelingToolsCommands& ModeCommands = FSkeletalMeshModelingToolsCommands::Get();
1895 Объявляет — const TSharedPtr<FUICommandList> ToolkitCommandList = Toolkit.IsValid() ? Toolkit->GetToolkitCommands().ToSharedPtr(): nullptr;
1896 Вызывает IHotkeyHintProvider::TryAppendCommandHint(Hints, ModeCommands.ShowQuickAccessMenu, ToolkitCommandList)
1900 Если (const TSharedPtr<const FUICommandInfo> MeshEdgesCmd = FShowFlagMenuCommands::Get().FindCommandForFlag(FEngineShowFlags::EShowFlag::SF_MeshEdges))
1903   Вызывает Hints.Add({ LOCTEXT("HintToggleMeshEdgeRendering", "Toggle Mesh Edges Rendering"), MeshEdgesCmd->GetInputText() })
1906 Если (ActiveTool)
1908   Если (const IHotkeyHintProvider* Provider = Cast<IHotkeyHintProvider>(ActiveTool))
1910     Вызывает Provider->GetHotkeyHints(Hints)
1913 Иначе
1915   Вызывает GetHotkeyHints(Hints)
1918 Объявляет — const float DPIInvScale = Canvas->GetDPIScale() > 0.f ? (1.f / Canvas->GetDPIScale()) : 1.f;
1919 Объявляет — constexpr int32 RightMargin = 20;
1920 Объявляет — constexpr int32 TopInset = 20;
1921 Объявляет — constexpr int32 RowPadding = 4;
1923 Объявляет — const int32 ViewportWidth = static_cast<int32>(Viewport->GetSizeXY().X * DPIInvScale);
1929 Объявляет — FText TitleLabelText = LOCTEXT("HotkeysTitle", "Hotkeys");
1930 Объявляет — FText TitleChordText;
1931 Если (const TSharedPtr<FUICommandInfo> ToggleCmd = FSkeletalMeshModelingToolsCommands::Get().ToggleHotkeyHints)
1933   Объявляет — const TSharedRef<const FInputChord> ToggleChord = ToggleCmd->GetActiveChord(EMultipleKeyBindingIndex::Primary);
1934   Если (ToggleChord->IsValidChord())
1936     Записывает в TitleLabelText значение FText::Format(LOCTEXT("HotkeysTitleLabelWithChord", "{0}: "), TitleLabelText)
1937     Записывает в TitleChordText значение ToggleChord->GetInputText()
1940 Объявляет — FCanvasTextItem TitleLabelItem(FVector2D::ZeroVector, TitleLabelText, GEngine->GetLargeFont(), FLinearColor::Transparent);
1942 Вызывает Canvas->DrawItem(TitleLabelItem)
1943 Объявляет — const float TitleLabelWidth = TitleLabelItem.DrawnSize.X * DPIInvScale;
1945 Объявляет — FCanvasTextItem TitleChordItem(FVector2D::ZeroVector, TitleChordText, GEngine->GetLargeFont(), FLinearColor::Transparent);
1947 Объявляет — float TitleChordWidth = 0.f;
1948 Если (!TitleChordText.IsEmpty())
1950   Вызывает Canvas->DrawItem(TitleChordItem)
1951   Записывает в TitleChordWidth значение TitleChordItem.DrawnSize.X * DPIInvScale
1953 Объявляет — float MaxRowWidth = TitleLabelWidth + TitleChordWidth;
1955 Объявляет — TArray<FCanvasTextItem> LabelItems;
1956 Объявляет — TArray<FCanvasTextItem> ValueItems;
1957 Объявляет — TArray<float> LabelWidths;
1958 Если (bShowHotkeyHints)
1960   Вызывает LabelItems.Reserve(Hints.Num())
1961   Вызывает ValueItems.Reserve(Hints.Num())
1962   Вызывает LabelWidths.Reserve(Hints.Num())
1963   Перебор — for (const FHotkeyHint& Hint : Hints)
1965     Объявляет — const FText LabelText = FText::Format(LOCTEXT("HotkeyHintLabelFormat", "{0}: "), Hint.Label);
1966     Объявляет — FCanvasTextItem& LabelItem = LabelItems.Emplace_GetRef(FVector2D::ZeroVector, LabelText, GEngine->GetSmallFont(), FLinearColor::Transparent);
1968     Объявляет — FCanvasTextItem& ValueItem = ValueItems.Emplace_GetRef(FVector2D::ZeroVector, Hint.HotkeyText, GEngine->GetSmallFont(), FLinearColor::Transparent);
1971     Вызывает Canvas->DrawItem(LabelItem)
1972     Вызывает Canvas->DrawItem(ValueItem)
1973     Объявляет — const float LabelWidth = LabelItem.DrawnSize.X * DPIInvScale;
1974     Объявляет — const float ValueWidth = ValueItem.DrawnSize.X * DPIInvScale;
1975     Вызывает LabelWidths.Add(LabelWidth)
1976     Записывает в MaxRowWidth значение FMath::Max(MaxRowWidth, LabelWidth + ValueWidth)
1980 Объявляет — const int32 LeftEdgeX = static_cast<int32>(ViewportWidth - RightMargin - MaxRowWidth);
1981 Объявляет — int32 Y = TopInset;
1983 Объявляет — const FLinearColor ChordColor = FStyleColors::AccentBlue.GetSpecifiedColor();
1985 Записывает в TitleLabelItem.Position значение FVector2D(LeftEdgeX, Y)
1986 Вызывает TitleLabelItem.SetColor(FLinearColor::White)
1987 Вызывает Canvas->DrawItem(TitleLabelItem)
1988 Объявляет — const float TitleRowHeight = TitleLabelItem.DrawnSize.Y * DPIInvScale;
1990 Если (!TitleChordText.IsEmpty())
1992   Записывает в TitleChordItem.Position значение FVector2D(LeftEdgeX + TitleLabelWidth, Y)
1993   Вызывает TitleChordItem.SetColor(ChordColor)
1994   Вызывает Canvas->DrawItem(TitleChordItem)
1996 Обновляет Y операцией += с TitleRowHeight + RowPadding * 2
1998 Если (!bShowHotkeyHints)
2000   Завершает вызов без значения
2003 Цикл — for (int32 Index = 0; Index < LabelItems.Num(); ++Index)
2005   Объявляет — FCanvasTextItem& LabelItem = LabelItems[Index];
2006   Объявляет — FCanvasTextItem& ValueItem = ValueItems[Index];
2008   Записывает в LabelItem.Position значение FVector2D(LeftEdgeX, Y)
2009   Вызывает LabelItem.SetColor(FLinearColor::White)
2010   Вызывает Canvas->DrawItem(LabelItem)
2012   Записывает в ValueItem.Position значение FVector2D(LeftEdgeX + LabelWidths[Index], Y)
2013   Вызывает ValueItem.SetColor(ChordColor)
2014   Вызывает Canvas->DrawItem(ValueItem)
2016   Обновляет Y операцией += с LabelItem.DrawnSize.Y * DPIInvScale + RowPadding
```

<a id="sym-97660"></a>

## USkeletalMeshModelingToolsEditorMode::GetHotkeyHints

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2020 · function

```
void USkeletalMeshModelingToolsEditorMode::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

AST · строки 2020–2051

```
2022 Объявляет — const FSkeletalMeshModelingToolsCommands& ModeCommands = FSkeletalMeshModelingToolsCommands::Get();
2023 Объявляет — const TSharedPtr<FUICommandList> ToolkitCommandList = Toolkit.IsValid() ? Toolkit->GetToolkitCommands().ToSharedPtr(): nullptr;
2026 Если (IsGeometrySelectionActive())
2028   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ModeCommands.BeginSelectionAction_SelectAll, ToolkitCommandList)
2029   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ModeCommands.BeginSelectionAction_Invert, ToolkitCommandList)
2030   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ModeCommands.BeginSelectionAction_InvertConnected, ToolkitCommandList)
2031   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ModeCommands.BeginSelectionAction_Expand, ToolkitCommandList)
2032   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ModeCommands.BeginSelectionAction_Contract, ToolkitCommandList)
2034   Вызывает OutHints.Add({ LOCTEXT("HintSelectIsland", "Select Connected Island"), LOCTEXT("HintSelectIslandChord", "Double-click") })
2036   Вызывает OutHints.Add({ LOCTEXT("HintSoftSelectRadius", "Soft Selection Radius"), LOCTEXT("HintSoftSelectRadiusChord", "B + drag left/right") })
2039   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ModeCommands.IsolateSelection, ToolkitCommandList)
2040   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ModeCommands.HideSelection, ToolkitCommandList)
2041   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ModeCommands.ShowFullMesh, ToolkitCommandList)
2043   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ModeCommands.MirrorEditingMorphTarget, ToolkitCommandList)
2045 Иначе
2045   Если (GetEditor())
2047     Объявляет — const TSharedPtr<FUICommandList> EditorCommandList = GetEditor()->GetToolkitCommands();
2048     Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, GetEditor()->GetResetBoneTransformsCommand(), EditorCommandList)
2049     Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, GetEditor()->GetResetAllBonesTransformsCommand(), EditorCommandList)
```

<a id="sym-97661"></a>

## USkeletalMeshModelingToolsEditorMode::AllowWidgetMove

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2053 · function

```
bool USkeletalMeshModelingToolsEditorMode::AllowWidgetMove()
```

AST · строки 2053–2065

```
2055 Если (HasActiveGeometrySelection())
2057   Возвращает true
2060 Если (GetCurrentEditingCache() && GetCurrentEditingCache()->IsDynamicMeshSkeletonEnabled())
2062   Возвращает ShouldDrawWidget()
2064 Возвращает Super::AllowWidgetMove()
```

<a id="sym-97662"></a>

## USkeletalMeshModelingToolsEditorMode::ShouldDrawWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2067 · function

```
bool USkeletalMeshModelingToolsEditorMode::ShouldDrawWidget() const
```

AST · строки 2067–2090

```
2069 Если (HasActiveGeometrySelection())
2071   Если (GetEditingMorphTarget() == NAME_None)
2073     Возвращает bAllowEditingBaseMeshViaGeometrySelection
2076   Возвращает true
2079 Если (GetCurrentEditingCache() && GetCurrentEditingCache()->IsDynamicMeshSkeletonEnabled())
2081   Если (GetCurrentEditingCache()->IsDynamicMeshBoneManipulationEnabled() && GetCurrentEditingCache()->GetFirstSelectedBoneIndex() != INDEX_NONE )
2083     Возвращает true
2086   Возвращает false
2089 Возвращает Super::ShouldDrawWidget()
```

<a id="sym-97663"></a>

## USkeletalMeshModelingToolsEditorMode::UsesTransformWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2092 · function

```
bool USkeletalMeshModelingToolsEditorMode::UsesTransformWidget() const
```

AST · строки 2092–2106

```
2095 Если (HasActiveGeometrySelection())
2097   Возвращает true
2100 Если (GetCurrentEditingCache() && GetCurrentEditingCache()->IsDynamicMeshSkeletonEnabled())
2102   Возвращает true
2105 Возвращает false
```

<a id="sym-97664"></a>

## USkeletalMeshModelingToolsEditorMode::GetWidgetLocation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2108 · function

```
FVector USkeletalMeshModelingToolsEditorMode::GetWidgetLocation() const
```

AST · строки 2108–2133

```
2110 Если (HasActiveGeometrySelection())
2112   Возвращает SelectionTransformTweaker->GetSelectionFrameTransform().GetLocation()
2115 Если (GetCurrentEditingCache() && GetCurrentEditingCache()->IsDynamicMeshSkeletonEnabled())
2117   Объявляет — int32 BoneIndex = GetCurrentEditingCache()->GetFirstSelectedBoneIndex();
2118   Объявляет — URefSkeletonPoser* Poser = GetCurrentEditingCache()->GetSkeletonPoser();
2119   Объявляет — FTransform ComponentTransform = GetCurrentEditingCache()->GetTransform();
2120   Если (BoneIndex != INDEX_NONE)
2122     Объявляет — FTransform ComponentSpaceTransform = Poser->GetComponentSpaceTransform(BoneIndex);
2124     Объявляет — FTransform WorldSpaceTransform = ComponentSpaceTransform * ComponentTransform;
2126     Возвращает WorldSpaceTransform.GetLocation()
2129   Возвращает ComponentTransform.GetLocation()
2132 Возвращает Super::GetWidgetLocation()
```

<a id="sym-97665"></a>

## USkeletalMeshModelingToolsEditorMode::GetCustomDrawingCoordinateSystem

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2137 · function

```
bool USkeletalMeshModelingToolsEditorMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

AST · строки 2137–2174

```
2139 Если (HasActiveGeometrySelection())
2141   Записывает в InMatrix значение SelectionTransformTweaker->GetSelectionFrameTransform().ToMatrixNoScale().RemoveTranslation()
2142   Возвращает true
2145 Если (GetCurrentEditingCache() && GetCurrentEditingCache()->IsDynamicMeshSkeletonEnabled())
2147   Объявляет — const bool bIsParentMode = Owner ? Owner->GetCoordSystem() == COORD_Parent : false;
2149   Объявляет — const FReferenceSkeleton& RefSkeleton = GetCurrentEditingCache()->GetEditingMeshComponent()->GetRefSkeleton();
2150   Объявляет — int32 BoneIndex = GetCurrentEditingCache()->GetFirstSelectedBoneIndex();
2151   Объявляет — URefSkeletonPoser* Poser = GetCurrentEditingCache()->GetSkeletonPoser();
2152   Объявляет — FTransform ComponentTransform = GetCurrentEditingCache()->GetTransform();
2153   Если (RefSkeleton.IsValidIndex(BoneIndex))
2155     Если (bIsParentMode)
2157       Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
2158       Если (ParentIndex != INDEX_NONE)
2160         Записывает в BoneIndex значение ParentIndex
2164     Объявляет — FTransform BoneGlobalTransform = Poser->GetComponentSpaceTransform(BoneIndex) * ComponentTransform;
2166     Записывает в InMatrix значение BoneGlobalTransform.ToMatrixNoScale().RemoveTranslation()
2167     Возвращает true
2170   Возвращает false
2173 Возвращает Super::GetCustomDrawingCoordinateSystem(InMatrix, InData)
```

<a id="sym-97666"></a>

## USkeletalMeshModelingToolsEditorMode::GetCustomInputCoordinateSystem

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2176 · function

```
bool USkeletalMeshModelingToolsEditorMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

AST · строки 2176–2189

```
2178 Если (HasActiveGeometrySelection())
2180   Возвращает GetCustomDrawingCoordinateSystem(InMatrix, InData)
2183 Если (GetCurrentEditingCache() && GetCurrentEditingCache()->IsDynamicMeshSkeletonEnabled())
2185   Возвращает GetCustomDrawingCoordinateSystem(InMatrix, InData)
2188 Возвращает Super::GetCustomInputCoordinateSystem(InMatrix, InData)
```

<a id="sym-97667"></a>

## USkeletalMeshModelingToolsEditorMode::GetComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2191 · function

```
USkeletalMeshBackedDynamicMeshComponent * USkeletalMeshModelingToolsEditorMode::GetComponent(UObject * SourceObject)
```

AST · строки 2191–2199

```
2193 Если (!GetCurrentEditingCache())
2195   Возвращает nullptr
2198 Возвращает GetCurrentEditingCache()->GetEditingMeshComponent()
```

<a id="sym-97668"></a>

## USkeletalMeshModelingToolsEditorMode::RequestApplyChangesToAssetOnToolEnd

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2201 · function

```
void USkeletalMeshModelingToolsEditorMode::RequestApplyChangesToAssetOnToolEnd()
```

Выполняет присваивание bApplyChangesToAssetOnToolEnd из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2201–2204

```
2203 Записывает в bApplyChangesToAssetOnToolEnd значение true
```

<a id="sym-97669"></a>

## USkeletalMeshModelingToolsEditorMode::BeginTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2207 · function

```
bool USkeletalMeshModelingToolsEditorMode::BeginTransform(const FGizmoState & InState)
```

AST · строки 2207–2224

```
2209 Если (HasActiveGeometrySelection())
2211   Вызывает SelectionTransformTweaker->BeginTransformEdit()
2214 Если (GetCurrentEditingCache() && GetCurrentEditingCache()->IsDynamicMeshBoneManipulationEnabled())
2216   Если (GetCurrentEditingCache()->GetFirstSelectedBoneIndex() != INDEX_NONE)
2218     Вызывает GetCurrentEditingCache()->GetSkeletonPoser()->BeginPoseChange()
2219     Возвращает true
2223 Возвращает false
```

<a id="sym-97670"></a>

## USkeletalMeshModelingToolsEditorMode::EndTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2226 · function

```
bool USkeletalMeshModelingToolsEditorMode::EndTransform(const FGizmoState & InState)
```

AST · строки 2226–2242

```
2228 Если (SelectionTransformTweaker->IsEditingTransform())
2230   Вызывает SelectionTransformTweaker->EndTransformEdit()
2232   Возвращает true
2235 Если (GetCurrentEditingCache() && GetCurrentEditingCache()->GetSkeletonPoser()->IsRecordingPoseChange())
2237   Вызывает GetCurrentEditingCache()->GetSkeletonPoser()->EndPoseChange()
2239   Возвращает true
2241 Возвращает false
```

<a id="sym-97671"></a>

## USkeletalMeshModelingToolsEditorMode::GetModeBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2245 · function

```
TSharedPtr<ISkeletalMeshEditorBinding> USkeletalMeshModelingToolsEditorMode::GetModeBinding()
```

AST · строки 2245–2253

```
2247 Если (!ModeBinding.IsValid())
2249   Записывает в ModeBinding значение MakeShared<FSkeletalMeshModelingToolsEditorModeBinding>(this)
2252 Возвращает ModeBinding
```

<a id="sym-97672"></a>

## USkeletalMeshModelingToolsEditorMode::SetEditorBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2255 · function

```
void USkeletalMeshModelingToolsEditorMode::SetEditorBinding(const TWeakPtr<ISkeletalMeshEditor> & InSkeletalMeshEditor)
```

AST · строки 2255–2283

```
2257 Если (!InSkeletalMeshEditor.IsValid())
2259   Завершает вызов без значения
2262 Записывает в EditorBinding значение InSkeletalMeshEditor.Pin()->GetBinding()
2263 Записывает в Editor значение InSkeletalMeshEditor
2265 Вызывает Editor.Pin()->OnPreSaveAsset().AddUObject(this, &USkeletalMeshModelingToolsEditorMode::HandlePreSaveAsset)
2266 Вызывает Editor.Pin()->OnPreSaveAssetAs().AddUObject(this, &USkeletalMeshModelingToolsEditorMode::HandlePreSaveAsset)
2268 Записывает в SkeletalMesh значение InSkeletalMeshEditor.Pin()->GetPersonaToolkit()->GetMesh()
2269 Вызывает SkeletalMesh->GetOnPreMeshChange().AddUObject(this, &USkeletalMeshModelingToolsEditorMode::HandleSkeletalMeshPreChange)
2270 Вызывает SkeletalMesh->GetOnMeshChanged().AddUObject(this, &USkeletalMeshModelingToolsEditorMode::HandleSkeletalMeshChanged)
2271 Записывает в SkeletonReader значение NewObject<USkeletonModifier>()
2272 Вызывает SkeletonReader->SetReferenceSkeleton(SkeletalMesh->GetRefSkeleton())
2273 Вызывает SkeletonReader->SetReadOnly(true)
2275 Записывает в SelectedBones значение EditorBinding.Pin()->GetSelectedBones()
2277 Если (USkeletalMeshEditorContextObject* ContextObject = UE::SkeletalMeshEditorUtils::GetEditorContextObject(GetInteractiveToolsContext()))
2279   Вызывает ContextObject->Init(this)
2282 Вызывает OnInitializedDelegate.Broadcast()
```

<a id="sym-97673"></a>

## USkeletalMeshModelingToolsEditorMode::GetEditorBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2285 · function

```
TSharedPtr<ISkeletalMeshEditorBinding> USkeletalMeshModelingToolsEditorMode::GetEditorBinding()
```

AST · строки 2285–2293

```
2287 Если (!EditorBinding.IsValid())
2289   Возвращает nullptr
2292 Возвращает EditorBinding.Pin()
```

<a id="sym-97674"></a>

## USkeletalMeshModelingToolsEditorMode::GetEditor

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2295 · function

```
TSharedPtr<ISkeletalMeshEditor> USkeletalMeshModelingToolsEditorMode::GetEditor() const
```

AST · строки 2295–2303

```
2297 Если (!Editor.IsValid())
2299   Возвращает nullptr
2302 Возвращает Editor.Pin()
```

<a id="sym-97675"></a>

## USkeletalMeshModelingToolsEditorMode::GetSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2305 · function

```
USkeletalMesh * USkeletalMeshModelingToolsEditorMode::GetSkeletalMesh() const
```

Возвращает результат SkeletalMesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2305–2308

```
2307 Возвращает SkeletalMesh.Get()
```

<a id="sym-97676"></a>

## USkeletalMeshModelingToolsEditorMode::HandleSkeletalMeshPreChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2310 · function

```
void USkeletalMeshModelingToolsEditorMode::HandleSkeletalMeshPreChange()
```

AST · строки 2310–2326

```
2312 Если (GetCurrentEditingCache())
2315   Если (!GetCurrentEditingCache()->GetEditingMeshComponent()->IsExpectingAssetChange())
2318     Если (HasUnappliedChanges())
2320       Записывает в bExternalChangeDetected значение true
2321       Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyPendingBeforeExternalChange", "Apply Pending Changes To Skeletal Mesh"));
2322       Вызывает GetCurrentEditingCache()->ApplyChanges()
```

<a id="sym-97677"></a>

## USkeletalMeshModelingToolsEditorMode::HandleSkeletalMeshChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2328 · function

```
void USkeletalMeshModelingToolsEditorMode::HandleSkeletalMeshChanged()
```

AST · строки 2328–2372

```
2330 Объявляет — USkeletalMeshBackedDynamicMeshComponent* EditingMeshComponent = GetCurrentEditingCache() ? GetCurrentEditingCache()->GetEditingMeshComponent() : nullptr;
2331 Если (!EditingMeshComponent)
2333   Завершает вызов без значения
2336 Если (EditingMeshComponent->IsExpectingAssetChange())
2338   Вызывает EditingMeshComponent->ClearExpectAssetChange()
2341   Если (!bExternalChangeDetected)
2344     Вызывает GetEditorBinding()->GetNotifier()->HandleNotification({}, ESkeletalMeshNotifyType::HierarchyChanged)
2345     Вызывает GetEditorBinding()->GetNotifier()->HandleNotification(GetSelectedBones(), ESkeletalMeshNotifyType::BonesSelected)
2346     Завершает вызов без значения
2351 Объявляет — int32 ChangeCount = EditingMeshComponent->GetChangeCount();
2352 Если (bExternalChangeDetected)
2355   Вызывает ensure(ChangeCount == 0)
2357 Иначе
2361   Если (ChangeCount > 0)
2363     Объявляет — FText Message = FText::Format(LOCTEXT("ExternalAssetChangeDiscardPendingToolChanges", "{0} change(s) discarded due to untracked external asset change"), ChangeCount);
2364     Вызывает GetToolManager()->DisplayMessage(Message, EToolMessageLevel::UserWarning)
2365     Вызывает ShowEditorMessage(ELogVerbosity::Type::Warning, Message)
2369 Вызывает RecreateEditingCache(GetEditingLOD())
2371 Записывает в bExternalChangeDetected значение false
```

<a id="sym-97678"></a>

## USkeletalMeshModelingToolsEditorMode::CanSetEditingLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2374 · function

```
bool USkeletalMeshModelingToolsEditorMode::CanSetEditingLOD()
```

AST · строки 2374–2377

```
2376 Возвращает !GetToolManager()->HasAnyActiveTool()
```

<a id="sym-97679"></a>

## USkeletalMeshModelingToolsEditorMode::SetEditingLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2379 · function

```
void USkeletalMeshModelingToolsEditorMode::SetEditingLOD(EMeshLODIdentifier InEditingLOD)
```

AST · строки 2379–2398

```
2381 Если (GetCurrentEditingCache() && HasUnappliedChanges())
2383   Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyChangesBeforeLODChange", "Apply Changes Before LOD Change"));
2384   Вызывает GetCurrentEditingCache()->ApplyChanges()
2386 Вызывает RecreateEditingCache(InEditingLOD)
2388 Если (GetCurrentEditingCache())
2390   Вызывает SkeletonReader->ExternalUpdate(GetCurrentEditingCache()->GetEditingMeshComponent()->GetRefSkeleton())
2392   Объявляет — TObjectPtr<UToolTargetManager> TargetManager = GetInteractiveToolsContext(EToolsContextScope::EdMode)->TargetManager;
2393   Если (USkeletalMeshComponentToolTargetFactory* SkeletalMeshTargetFactory = TargetManager->FindFirstFactoryByType<USkeletalMeshComponentToolTargetFactory>())
2395     Вызывает SkeletalMeshTargetFactory->SetActiveEditingLOD(InEditingLOD)
```

<a id="sym-97680"></a>

## USkeletalMeshModelingToolsEditorMode::GetEditingLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2400 · function

```
EMeshLODIdentifier USkeletalMeshModelingToolsEditorMode::GetEditingLOD()
```

AST · строки 2400–2407

```
2402 Если (!GetCurrentEditingCache())
2404   Возвращает EMeshLODIdentifier::LOD0
2406 Возвращает GetCurrentEditingCache()->GetLOD()
```

<a id="sym-97681"></a>

## USkeletalMeshModelingToolsEditorMode::RecreateEditingCache

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2409 · function

```
void USkeletalMeshModelingToolsEditorMode::RecreateEditingCache(EMeshLODIdentifier InLOD)
```

AST · строки 2409–2468

```
2411 Вызывает SelectionManager->ClearActiveTargets()
2413 Если (CurrentEditingCache)
2415   Вызывает CurrentEditingCache->Destroy()
2416   Вызывает EditingCacheNotifierBindScope.Reset()
2419 Если (!Editor.IsValid())
2421   Завершает вызов без значения
2424 Если (!ensure(GetSkelMeshComponent()) || !ensure(GetSkelMeshComponent()->GetSkeletalMeshAsset()))
2426   Вызывает UE_LOGF(LogSkeletalMeshModelingTools, Error, "Failed to create editing cache for Skeletal Mesh")
2427   Завершает вызов без значения
2430 Объявляет — TSharedRef<IPersonaPreviewScene> PreviewScene = Editor.Pin()->GetPersonaToolkit()->GetPreviewScene();
2431 Объявляет — UWorld* PreviewWorld = PreviewScene->GetWorld();
2433 Записывает в CurrentEditingCache значение NewObject<USkeletalMeshEditingCache>()
2436 Объявляет — USkeletalMeshEditingCache::FDelegates Delegates;
2437 Вызывает Delegates.ToggleSkeletalMeshBoneManipulationDelegate.BindUObject(this, &USkeletalMeshModelingToolsEditorMode::ToggleSkeletalMeshBoneManipulation)
2438 Вызывает Delegates.IsSkeletalMeshBoneManipulationEnabledDelegate.BindUObject(this, &USkeletalMeshModelingToolsEditorMode::IsSkeletalMeshBoneManipulationEnabled)
2440 Вызывает Delegates.OnGetSkeletalMeshSkeletonNotifierDelegate.BindLambda([WeakThis = TWeakObjectPtr<USkeletalMeshModelingToolsEditorMode>(this)]() { // Skeletal Mesh Skeleton bone selection state is governed by the skeleton tree in the base editor if (WeakThis.IsValid()) { return WeakThis->GetEditorBinding()->GetNotifier(); } return TSharedPtr<ISkeletalMeshNotifier>(); })
2451 Вызывает Delegates.OnComponentChangedEvent.AddUObject(this, &USkeletalMeshModelingToolsEditorMode::HandleEditingCacheComponentChanged)
2452 Вызывает Delegates.OnSkeletonChangedEvent.AddUObject(this, &USkeletalMeshModelingToolsEditorMode::HandleEditingCacheSkeletonChanged)
2453 Вызывает Delegates.OnPreviewMeshDeformedEvent.AddUObject(this, &USkeletalMeshModelingToolsEditorMode::HandleEditingCachePreviewMeshDeformed)
2456 Вызывает CurrentEditingCache->Spawn(PreviewWorld, GetSkelMeshComponent(), InLOD, Delegates, GetToolManager()->GetContextTransactionsAPI())
2458 Вызывает EditingCacheNotifierBindScope.Reset(new FSkeletalMeshNotifierBindScope(GetModeBinding()->GetNotifier(), CurrentEditingCache->GetNotifier()))
2460 Вызывает CurrentEditingCache->GetNotifier()->HandleNotification({}, ESkeletalMeshNotifyType::HierarchyChanged)
2461 Вызывает CurrentEditingCache->GetNotifier()->HandleNotification(GetSelectedBones(), ESkeletalMeshNotifyType::BonesSelected)
2462 Вызывает OnMorphTargetDataChangedDelegate.Broadcast()
2465 Вызывает SelectionManager->AddActiveTarget(FGeometryIdentifier::PrimitiveComponent(CurrentEditingCache->GetEditingMeshComponent(), FGeometryIdentifier::EObjectType::DynamicMeshComponent))
```

<a id="sym-97682"></a>

## USkeletalMeshModelingToolsEditorMode::RecreateEditingCache::__anonbbc307102302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2441 · function

```
USkeletalMeshModelingToolsEditorMode::RecreateEditingCache::__anonbbc307102302()
```

Лямбда AST · строки 2441–2449

```
2440 Захват лямбды — [WeakThis = TWeakObjectPtr<USkeletalMeshModelingToolsEditorMode>(this)]
2443 Если (WeakThis.IsValid())
2445   Возвращает WeakThis->GetEditorBinding()->GetNotifier()
2448 Возвращает TSharedPtr<ISkeletalMeshNotifier>()
```

<a id="sym-97683"></a>

## USkeletalMeshModelingToolsEditorMode::GetCurrentEditingCache

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2472 · function

```
USkeletalMeshEditingCache * USkeletalMeshModelingToolsEditorMode::GetCurrentEditingCache() const
```

AST · строки 2472–2475

```
2474 Возвращает CurrentEditingCache
```

<a id="sym-97684"></a>

## USkeletalMeshModelingToolsEditorMode::HasUnappliedChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2477 · function

```
bool USkeletalMeshModelingToolsEditorMode::HasUnappliedChanges() const
```

AST · строки 2477–2485

```
2479 Если (!GetCurrentEditingCache())
2481   Возвращает false
2484 Возвращает GetCurrentEditingCache()->GetEditingMeshComponent()->IsDirty()
```

<a id="sym-97685"></a>

## USkeletalMeshModelingToolsEditorMode::ApplyChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2487 · function

```
void USkeletalMeshModelingToolsEditorMode::ApplyChanges()
```

AST · строки 2487–2494

```
2489 Если (!GetCurrentEditingCache())
2491   Завершает вызов без значения
2493 Вызывает GetCurrentEditingCache()->ApplyChanges()
```

<a id="sym-97686"></a>

## USkeletalMeshModelingToolsEditorMode::HandlePreSaveAsset

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2496 · function

```
void USkeletalMeshModelingToolsEditorMode::HandlePreSaveAsset()
```

AST · строки 2496–2517

```
2503 Если (!GetCurrentEditingCache())
2505   Завершает вызов без значения
2508 Объявляет — UInteractiveToolManager* ToolManager = GetInteractiveToolsContext()->ToolManager;
2509 Если (!ToolManager->HasActiveTool(EToolSide::Left) && !HasUnappliedChanges())
2511   Завершает вызов без значения
2514 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyChangesOnSave", "Apply Changes To Skeletal Mesh Before Save"));
2515 Объявляет — FToolReactivateScope ReactivateScope(this);
2516 Вызывает ApplyChanges()
```

<a id="sym-97687"></a>

## USkeletalMeshModelingToolsEditorMode::DiscardChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2519 · function

```
void USkeletalMeshModelingToolsEditorMode::DiscardChanges()
```

AST · строки 2519–2527

```
2521 Если (!GetCurrentEditingCache())
2523   Завершает вызов без значения
2526 Вызывает GetCurrentEditingCache()->DiscardChanges()
```

<a id="sym-97688"></a>

## USkeletalMeshModelingToolsEditorMode::GetToolAcceptAction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2529 · function

```
USkeletalMeshModelingToolsEditorMode::EToolAcceptAction USkeletalMeshModelingToolsEditorMode::GetToolAcceptAction() const
```

AST · строки 2529–2532

```
2531 Возвращает ToolAcceptAction
```

<a id="sym-97689"></a>

## USkeletalMeshModelingToolsEditorMode::SetToolAcceptAction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2534 · function

```
void USkeletalMeshModelingToolsEditorMode::SetToolAcceptAction(EToolAcceptAction InAction)
```

Выполняет присваивание ToolAcceptAction из InAction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2534–2537

```
2536 Записывает в ToolAcceptAction значение InAction
```

<a id="sym-97690"></a>

## USkeletalMeshModelingToolsEditorMode::HideSkeletonForTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2539 · function

```
void USkeletalMeshModelingToolsEditorMode::HideSkeletonForTool()
```

AST · строки 2539–2543

```
2541 Записывает в DesiredSkeletonState.bVisible значение false
2542 Вызывает SkeletonStateUpdater.CheckAndUpdate()
```

<a id="sym-97691"></a>

## USkeletalMeshModelingToolsEditorMode::ShowSkeletonForTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2545 · function

```
void USkeletalMeshModelingToolsEditorMode::ShowSkeletonForTool()
```

AST · строки 2545–2549

```
2547 Записывает в DesiredSkeletonState.bVisible значение true
2548 Вызывает SkeletonStateUpdater.CheckAndUpdate()
```

<a id="sym-97692"></a>

## USkeletalMeshModelingToolsEditorMode::GetSkeletonInterface

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2551 · function

```
ISkeletalMeshEditingInterface * USkeletalMeshModelingToolsEditorMode::GetSkeletonInterface(UInteractiveTool * InTool)
```

AST · строки 2551–2558

```
2553 Если (!IsValid(InTool) || !InTool->Implements<USkeletalMeshEditingInterface>())
2555   Возвращает nullptr
2557 Возвращает static_cast<ISkeletalMeshEditingInterface*>(InTool->GetInterfaceAddress(USkeletalMeshEditingInterface::StaticClass()))
```

<a id="sym-97693"></a>

## USkeletalMeshModelingToolsEditorMode::ToggleSkeletalMeshBoneManipulation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2561 · function

```
void USkeletalMeshModelingToolsEditorMode::ToggleSkeletalMeshBoneManipulation(bool bEnable)
```

AST · строки 2561–2574

```
2563 Если (Owner)
2565   Если (bEnable)
2567     Вызывает Owner->ActivateMode(FPersonaEditModes::SkeletonSelection)
2569   Иначе
2571     Вызывает Owner->DeactivateMode(FPersonaEditModes::SkeletonSelection)
```

<a id="sym-97694"></a>

## USkeletalMeshModelingToolsEditorMode::IsSkeletalMeshBoneManipulationEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2576 · function

```
bool USkeletalMeshModelingToolsEditorMode::IsSkeletalMeshBoneManipulationEnabled()
```

AST · строки 2576–2584

```
2578 Если (Owner)
2580   Возвращает Owner->IsModeActive(FPersonaEditModes::SkeletonSelection)
2583 Возвращает true
```

<a id="sym-97695"></a>

## USkeletalMeshModelingToolsEditorMode::IsolateSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2589 · function

```
bool USkeletalMeshModelingToolsEditorMode::IsolateSelection()
```

AST · строки 2589–2601

```
2591 Если (!CurrentEditingCache || !SelectionManager || !SelectionManager->HasSelection())
2593   Возвращает false
2596 Объявляет — UPrimitiveComponent* EditingComponent = CurrentEditingCache->GetEditingMeshComponent();
2597 Объявляет — UE::Geometry::FGeometrySelection Selection;
2598 Вызывает SelectionManager->GetSelectionForComponent(EditingComponent, Selection)
2600 Возвращает CurrentEditingCache->IsolateSelection(Selection)
```

<a id="sym-97696"></a>

## USkeletalMeshModelingToolsEditorMode::HideSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2603 · function

```
bool USkeletalMeshModelingToolsEditorMode::HideSelection()
```

AST · строки 2603–2615

```
2605 Если (!CurrentEditingCache || !SelectionManager || !SelectionManager->HasSelection())
2607   Возвращает false
2610 Объявляет — UPrimitiveComponent* EditingComponent = CurrentEditingCache->GetEditingMeshComponent();
2611 Объявляет — UE::Geometry::FGeometrySelection Selection;
2612 Вызывает SelectionManager->GetSelectionForComponent(EditingComponent, Selection)
2614 Возвращает CurrentEditingCache->HideSelection(Selection)
```

<a id="sym-97697"></a>

## USkeletalMeshModelingToolsEditorMode::ShowFullMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2617 · function

```
bool USkeletalMeshModelingToolsEditorMode::ShowFullMesh()
```

AST · строки 2617–2625

```
2619 Если (!CurrentEditingCache || !SelectionManager)
2621   Возвращает false
2624 Возвращает CurrentEditingCache->ShowFullMesh()
```

<a id="sym-97698"></a>

## USkeletalMeshModelingToolsEditorMode::ShowQuickAccessMenu

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2627 · function

```
void USkeletalMeshModelingToolsEditorMode::ShowQuickAccessMenu()
```

AST · строки 2627–2706

```
2629 Если (!Toolkit.IsValid())
2631   Завершает вызов без значения
2634 Объявляет — const TWeakObjectPtr<USkeletalMeshModelingToolsEditorMode> WeakThis(this);
2635 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
2636 Объявляет — const bool bToolActive = ToolManager && ToolManager->HasActiveTool(EToolSide::Left);
2638 Объявляет — auto Populate = [WeakThis, bToolActive](FMenuBuilder& MenuBuilder) { if (!WeakThis.IsValid()) { return; } const FModelingToolsManagerCommands& Commands = FModelingToolsManagerCommands::Get(); MenuBuilder.BeginSection("SelectionMode", LOCTEXT("QuickAccessSelectionSection", "Selection")); MenuBuilder.AddMenuEntry(Commands.MeshSelectionModeAction_NoSelection); MenuBuilder.AddMenuEntry(Commands.MeshSelectionModeAction_MeshVertices); MenuBuilder.AddMenuEntry(Commands.MeshSelectionModeAction_MeshEdges); MenuBuilder.AddMenuEntry(Commands.MeshSelectionModeAction_MeshTriangles); MenuBuilder.EndSection(); if (!bToolActive && !WeakThis->LastActivatedToolName.IsEmpty()) { if (const TSharedPtr<FUICommandInfo>* ToolCommand = WeakThis->ToolIdentifierToCommand.Find(WeakThis->LastActivatedToolName)) { if (ToolCommand->IsValid()) { MenuBuilder.BeginSection("LastTool", LOCTEXT("QuickAccessLastToolSection", "Recently Used")); MenuBuilder.AddMenuEntry( (*ToolCommand)->GetLabel(), (*ToolCommand)->GetDescription(), (*ToolCommand)->GetIcon(), FUIAction(FExecuteAction::CreateLambda([WeakThis, ToolCommandRef = ToolCommand->ToSharedRef()]() { if (WeakThis.IsValid()) { WeakThis->Toolkit->GetToolkitCommands()->ExecuteAction(ToolCommandRef); } }), FCanExecuteAction::CreateLambda([WeakThis, ToolCommandRef = ToolCommand->ToSharedRef()]() { return WeakThis.IsValid() && WeakThis->Toolkit->GetToolkitCommands()->CanExecuteAction(ToolCommandRef); })), NAME_None, EUserInterfaceActionType::Button); MenuBuilder.EndSection(); } } } };
2684 Объявляет — TSharedRef<SSkeletalMeshModelingToolsQuickAccessMenu> Menu = SNew(SSkeletalMeshModelingToolsQuickAccessMenu) .CommandList(Toolkit->GetToolkitCommands()) .OnPopulateMenu_Lambda(Populate);
2689 Объявляет — TSharedPtr<SWidget> ParentWidget = FSlateApplication::Get().GetUserFocusedWidget(0);
2690 Если (!ParentWidget.IsValid())
2692   Записывает в ParentWidget значение FGlobalTabmanager::Get()->GetRootWindow()
2695 Если (!ParentWidget.IsValid())
2697   Завершает вызов без значения
2700 Вызывает FSlateApplication::Get().PushMenu( ParentWidget.ToSharedRef(), FWidgetPath(), Menu, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-97699"></a>

## USkeletalMeshModelingToolsEditorMode::ShowQuickAccessMenu::__anonbbc307102402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2639 · function

```
USkeletalMeshModelingToolsEditorMode::ShowQuickAccessMenu::__anonbbc307102402(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2639–2682

```
2638 Захват лямбды — [WeakThis, bToolActive]
2640 Если (!WeakThis.IsValid())
2642   Завершает вызов без значения
2645 Объявляет — const FModelingToolsManagerCommands& Commands = FModelingToolsManagerCommands::Get();
2647 Вызывает MenuBuilder.BeginSection("SelectionMode", LOCTEXT("QuickAccessSelectionSection", "Selection"))
2648 Вызывает MenuBuilder.AddMenuEntry(Commands.MeshSelectionModeAction_NoSelection)
2649 Вызывает MenuBuilder.AddMenuEntry(Commands.MeshSelectionModeAction_MeshVertices)
2650 Вызывает MenuBuilder.AddMenuEntry(Commands.MeshSelectionModeAction_MeshEdges)
2651 Вызывает MenuBuilder.AddMenuEntry(Commands.MeshSelectionModeAction_MeshTriangles)
2652 Вызывает MenuBuilder.EndSection()
2654 Если (!bToolActive && !WeakThis->LastActivatedToolName.IsEmpty())
2656   Если (const TSharedPtr<FUICommandInfo>* ToolCommand = WeakThis->ToolIdentifierToCommand.Find(WeakThis->LastActivatedToolName))
2658     Если (ToolCommand->IsValid())
2660       Вызывает MenuBuilder.BeginSection("LastTool", LOCTEXT("QuickAccessLastToolSection", "Recently Used"))
2661       Вызывает MenuBuilder.AddMenuEntry( (*ToolCommand)->GetLabel(), (*ToolCommand)->GetDescription(), (*ToolCommand)->GetIcon(), FUIAction(FExecuteAction::CreateLambda([WeakThis, ToolCommandRef = ToolCommand->ToSharedRef()]() { if (WeakThis.IsValid()) { WeakThis->Toolkit->GetToolkitCommands()->ExecuteAction(ToolCommandRef); } }), FCanExecuteAction::CreateLambda([WeakThis, ToolCommandRef = ToolCommand->ToSharedRef()]() { return WeakThis.IsValid() && WeakThis->Toolkit->GetToolkitCommands()->CanExecuteAction(ToolCommandRef); })), NAME_None, EUserInterfaceActionType::Button)
2678       Вызывает MenuBuilder.EndSection()
```

<a id="sym-97700"></a>

## USkeletalMeshModelingToolsEditorMode::ShowQuickAccessMenu::__anonbbc307102402::__anonbbc307102502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2666 · function

```
USkeletalMeshModelingToolsEditorMode::ShowQuickAccessMenu::__anonbbc307102402::__anonbbc307102502()
```

Лямбда AST · строки 2666–2671

```
2665 Захват лямбды — [WeakThis, ToolCommandRef = ToolCommand->ToSharedRef()]
2667 Если (WeakThis.IsValid())
2669   Вызывает WeakThis->Toolkit->GetToolkitCommands()->ExecuteAction(ToolCommandRef)
```

<a id="sym-97701"></a>

## USkeletalMeshModelingToolsEditorMode::ShowQuickAccessMenu::__anonbbc307102402::__anonbbc307102602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.cpp, строка 2673 · function

```
USkeletalMeshModelingToolsEditorMode::ShowQuickAccessMenu::__anonbbc307102402::__anonbbc307102602()
```

Лямбда AST · строки 2673–2675

```
2672 Захват лямбды — [WeakThis, ToolCommandRef = ToolCommand->ToSharedRef()]
2674 Возвращает WeakThis.IsValid() && WeakThis->Toolkit->GetToolkitCommands()->CanExecuteAction(ToolCommandRef)
```

<a id="sym-97702"></a>

## FSkeletalMeshModelingToolsEditorModeNotifier::FSkeletalMeshModelingToolsEditorModeNotifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 58 · prototype

```
FSkeletalMeshModelingToolsEditorModeNotifier::FSkeletalMeshModelingToolsEditorModeNotifier(USkeletalMeshModelingToolsEditorMode * InEditorMode)
```

[Разбор связанной реализации](symbols-0098.md#sym-97549)

<a id="sym-97703"></a>

## FSkeletalMeshModelingToolsEditorModeNotifier::HandleNotification

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 59 · prototype

```
void FSkeletalMeshModelingToolsEditorModeNotifier::HandleNotification(const TArray<FName> & BoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-0098.md#sym-97550)

<a id="sym-97704"></a>

## FSkeletalMeshModelingToolsEditorModeBinding::FSkeletalMeshModelingToolsEditorModeBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 67 · prototype

```
FSkeletalMeshModelingToolsEditorModeBinding::FSkeletalMeshModelingToolsEditorModeBinding(USkeletalMeshModelingToolsEditorMode * InEditorMode)
```

[Разбор связанной реализации](symbols-0098.md#sym-97551)

<a id="sym-97705"></a>

## FSkeletalMeshModelingToolsEditorModeBinding::GetNotifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 69 · prototype

```
TSharedPtr<ISkeletalMeshNotifier> FSkeletalMeshModelingToolsEditorModeBinding::GetNotifier()
```

[Разбор связанной реализации](symbols-0098.md#sym-97552)

<a id="sym-97706"></a>

## FSkeletalMeshModelingToolsEditorModeBinding::GetNameFunction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 70 · prototype

```
NameFunction FSkeletalMeshModelingToolsEditorModeBinding::GetNameFunction()
```

[Разбор связанной реализации](symbols-0098.md#sym-97553)

<a id="sym-97707"></a>

## FSkeletalMeshModelingToolsEditorModeBinding::GetSelectedBones

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 71 · prototype

```
TArray<FName> FSkeletalMeshModelingToolsEditorModeBinding::GetSelectedBones() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97554)

<a id="sym-97708"></a>

## USkeletalMeshModelingToolsEditorMode::USkeletalMeshModelingToolsEditorMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 93 · prototype

```
USkeletalMeshModelingToolsEditorMode::USkeletalMeshModelingToolsEditorMode()
```

[Разбор связанной реализации](symbols-0098.md#sym-97555)

<a id="sym-97709"></a>

## USkeletalMeshModelingToolsEditorMode::USkeletalMeshModelingToolsEditorMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 94 · prototype

```
USkeletalMeshModelingToolsEditorMode::USkeletalMeshModelingToolsEditorMode(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0098.md#sym-97556)

<a id="sym-97710"></a>

## USkeletalMeshModelingToolsEditorMode::Initialize

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 98 · prototype

```
void USkeletalMeshModelingToolsEditorMode::Initialize()
```

[Разбор связанной реализации](symbols-0098.md#sym-97558)

Комментарий исходника

```
UEdMode overrides
```

<a id="sym-97711"></a>

## USkeletalMeshModelingToolsEditorMode::Enter

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 99 · prototype

```
void USkeletalMeshModelingToolsEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0098.md#sym-97559)

<a id="sym-97712"></a>

## USkeletalMeshModelingToolsEditorMode::Exit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 100 · prototype

```
void USkeletalMeshModelingToolsEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0098.md#sym-97593)

<a id="sym-97713"></a>

## USkeletalMeshModelingToolsEditorMode::Render

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 101 · prototype

```
void USkeletalMeshModelingToolsEditorMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0098.md#sym-97594)

<a id="sym-97714"></a>

## USkeletalMeshModelingToolsEditorMode::CreateToolkit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 102 · prototype

```
void USkeletalMeshModelingToolsEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0098.md#sym-97638)

<a id="sym-97715"></a>

## USkeletalMeshModelingToolsEditorMode::IsCompatibleWith

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 103 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97639)

<a id="sym-97716"></a>

## USkeletalMeshModelingToolsEditorMode::UsesPropertyWidgets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 104 · function

```
bool USkeletalMeshModelingToolsEditorMode::UsesPropertyWidgets() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-97717"></a>

## USkeletalMeshModelingToolsEditorMode::Tick

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 106 · prototype

```
void USkeletalMeshModelingToolsEditorMode::Tick(FEditorViewportClient * InViewportClient,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0098.md#sym-97640)

<a id="sym-97718"></a>

## USkeletalMeshModelingToolsEditorMode::ComputeBoundingBoxForViewportFocus

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 107 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97644)

<a id="sym-97719"></a>

## USkeletalMeshModelingToolsEditorMode::UsesToolkits

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 108 · function

```
bool USkeletalMeshModelingToolsEditorMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–108

```
108 Возвращает true
```

<a id="sym-97720"></a>

## USkeletalMeshModelingToolsEditorMode::ShouldToolStartBeAllowed

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 109 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97655)

<a id="sym-97721"></a>

## USkeletalMeshModelingToolsEditorMode::RegisterTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 110 · prototype

```
void USkeletalMeshModelingToolsEditorMode::RegisterTool(TSharedPtr<FUICommandInfo> UICommand,FString ToolIdentifier,UInteractiveToolBuilder * Builder,EToolsContextScope ToolScope=EToolsContextScope::Default)
```

[Разбор связанной реализации](symbols-0098.md#sym-97647)

<a id="sym-97722"></a>

## USkeletalMeshModelingToolsEditorMode::FindCommandForTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 113 · prototype

```
TSharedPtr<FUICommandInfo> USkeletalMeshModelingToolsEditorMode::FindCommandForTool(const FString & ToolIdentifier) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97648)

Комментарий исходника

```
Returns the FUICommandInfo that registered the given tool identifier (palette button command), or nullptr if not registered through RegisterTool.
```

<a id="sym-97723"></a>

## USkeletalMeshModelingToolsEditorMode::MouseEnter

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 115 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-0098.md#sym-97650)

<a id="sym-97724"></a>

## USkeletalMeshModelingToolsEditorMode::InputDelta

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 118 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0098.md#sym-97656)

Комментарий исходника

```
virtual bool StartTracking(FEditorViewportClient* InViewportClient, FViewport* InViewport) override;
virtual bool EndTracking(FEditorViewportClient* InViewportClient, FViewport* InViewport) override;
```

<a id="sym-97725"></a>

## USkeletalMeshModelingToolsEditorMode::InputKey

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 119 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0098.md#sym-97652)

<a id="sym-97726"></a>

## USkeletalMeshModelingToolsEditorMode::DrawHUD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 120 · prototype

```
void USkeletalMeshModelingToolsEditorMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0098.md#sym-97658)

<a id="sym-97727"></a>

## USkeletalMeshModelingToolsEditorMode::AllowWidgetMove

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 121 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::AllowWidgetMove()
```

[Разбор связанной реализации](symbols-0098.md#sym-97661)

<a id="sym-97728"></a>

## USkeletalMeshModelingToolsEditorMode::ShouldDrawWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 122 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97662)

<a id="sym-97729"></a>

## USkeletalMeshModelingToolsEditorMode::UsesTransformWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 123 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97663)

<a id="sym-97730"></a>

## USkeletalMeshModelingToolsEditorMode::GetWidgetLocation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 124 · prototype

```
FVector USkeletalMeshModelingToolsEditorMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97664)

<a id="sym-97731"></a>

## USkeletalMeshModelingToolsEditorMode::GetCustomDrawingCoordinateSystem

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 125 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0098.md#sym-97665)

<a id="sym-97732"></a>

## USkeletalMeshModelingToolsEditorMode::GetCustomInputCoordinateSystem

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 126 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0098.md#sym-97666)

<a id="sym-97733"></a>

## USkeletalMeshModelingToolsEditorMode::HandleClick

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 127 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0098.md#sym-97641)

<a id="sym-97734"></a>

## USkeletalMeshModelingToolsEditorMode::RequiresLegacyViewportInteractions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 128 · function

```
bool USkeletalMeshModelingToolsEditorMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-97735"></a>

## USkeletalMeshModelingToolsEditorMode::PostUndo

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 130 · prototype

```
void USkeletalMeshModelingToolsEditorMode::PostUndo()
```

[Разбор связанной реализации](symbols-0098.md#sym-97642)

<a id="sym-97736"></a>

## USkeletalMeshModelingToolsEditorMode::OnRequestClose

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 131 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::OnRequestClose()
```

[Разбор связанной реализации](symbols-0098.md#sym-97643)

<a id="sym-97737"></a>

## USkeletalMeshModelingToolsEditorMode::GetComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 134 · prototype

```
USkeletalMeshBackedDynamicMeshComponent * USkeletalMeshModelingToolsEditorMode::GetComponent(UObject * SourceObject)
```

[Разбор связанной реализации](symbols-0098.md#sym-97667)

Комментарий исходника

```
ISkeletalMeshBackedDynamicMeshComponentProvider
```

<a id="sym-97738"></a>

## USkeletalMeshModelingToolsEditorMode::BeginTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 138 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0098.md#sym-97669)

Комментарий исходника

```
IGizmoEdModeInterface
```

<a id="sym-97739"></a>

## USkeletalMeshModelingToolsEditorMode::EndTransform

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 139 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-0098.md#sym-97670)

<a id="sym-97740"></a>

## USkeletalMeshModelingToolsEditorMode::GetModeBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 142 · prototype

```
TSharedPtr<ISkeletalMeshEditorBinding> USkeletalMeshModelingToolsEditorMode::GetModeBinding()
```

[Разбор связанной реализации](symbols-0098.md#sym-97671)

Комментарий исходника

```
binding
```

<a id="sym-97741"></a>

## USkeletalMeshModelingToolsEditorMode::SetEditorBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 144 · prototype

```
void USkeletalMeshModelingToolsEditorMode::SetEditorBinding(const TWeakPtr<ISkeletalMeshEditor> & InSkeletalMeshEditor)
```

[Разбор связанной реализации](symbols-0098.md#sym-97672)

<a id="sym-97742"></a>

## USkeletalMeshModelingToolsEditorMode::GetEditorBinding

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 145 · prototype

```
TSharedPtr<ISkeletalMeshEditorBinding> USkeletalMeshModelingToolsEditorMode::GetEditorBinding()
```

[Разбор связанной реализации](symbols-0098.md#sym-97673)

<a id="sym-97743"></a>

## USkeletalMeshModelingToolsEditorMode::GetEditor

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 146 · prototype

```
TSharedPtr<ISkeletalMeshEditor> USkeletalMeshModelingToolsEditorMode::GetEditor() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97674)

<a id="sym-97744"></a>

## USkeletalMeshModelingToolsEditorMode::GetSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 148 · prototype

```
USkeletalMesh * USkeletalMeshModelingToolsEditorMode::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97675)

<a id="sym-97745"></a>

## USkeletalMeshModelingToolsEditorMode::HandleSkeletalMeshPreChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 149 · prototype

```
void USkeletalMeshModelingToolsEditorMode::HandleSkeletalMeshPreChange()
```

[Разбор связанной реализации](symbols-0098.md#sym-97676)

<a id="sym-97746"></a>

## USkeletalMeshModelingToolsEditorMode::HandleSkeletalMeshChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 150 · prototype

```
void USkeletalMeshModelingToolsEditorMode::HandleSkeletalMeshChanged()
```

[Разбор связанной реализации](symbols-0098.md#sym-97677)

<a id="sym-97747"></a>

## USkeletalMeshModelingToolsEditorMode::CanSetEditingLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 152 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::CanSetEditingLOD()
```

[Разбор связанной реализации](symbols-0098.md#sym-97678)

<a id="sym-97748"></a>

## USkeletalMeshModelingToolsEditorMode::SetEditingLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 153 · prototype

```
void USkeletalMeshModelingToolsEditorMode::SetEditingLOD(EMeshLODIdentifier EditingLOD)
```

[Разбор связанной реализации](symbols-0098.md#sym-97679)

<a id="sym-97749"></a>

## USkeletalMeshModelingToolsEditorMode::GetEditingLOD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 154 · prototype

```
EMeshLODIdentifier USkeletalMeshModelingToolsEditorMode::GetEditingLOD()
```

[Разбор связанной реализации](symbols-0098.md#sym-97680)

<a id="sym-97750"></a>

## USkeletalMeshModelingToolsEditorMode::GetCurrentEditingCache

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 156 · prototype

```
USkeletalMeshEditingCache * USkeletalMeshModelingToolsEditorMode::GetCurrentEditingCache() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97683)

<a id="sym-97751"></a>

## USkeletalMeshModelingToolsEditorMode::HasUnappliedChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 157 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::HasUnappliedChanges() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97684)

<a id="sym-97752"></a>

## USkeletalMeshModelingToolsEditorMode::ApplyChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 158 · prototype

```
void USkeletalMeshModelingToolsEditorMode::ApplyChanges()
```

[Разбор связанной реализации](symbols-0098.md#sym-97685)

<a id="sym-97753"></a>

## USkeletalMeshModelingToolsEditorMode::DiscardChanges

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 159 · prototype

```
void USkeletalMeshModelingToolsEditorMode::DiscardChanges()
```

[Разбор связанной реализации](symbols-0098.md#sym-97687)

<a id="sym-97754"></a>

## USkeletalMeshModelingToolsEditorMode::GetToolAcceptAction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 167 · prototype

```
EToolAcceptAction USkeletalMeshModelingToolsEditorMode::GetToolAcceptAction() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97688)

<a id="sym-97755"></a>

## USkeletalMeshModelingToolsEditorMode::SetToolAcceptAction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 168 · prototype

```
void USkeletalMeshModelingToolsEditorMode::SetToolAcceptAction(EToolAcceptAction InAction)
```

[Разбор связанной реализации](symbols-0098.md#sym-97689)

<a id="sym-97756"></a>

## USkeletalMeshModelingToolsEditorMode::RequestApplyChangesToAssetOnToolEnd

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 170 · prototype

```
void USkeletalMeshModelingToolsEditorMode::RequestApplyChangesToAssetOnToolEnd()
```

[Разбор связанной реализации](symbols-0098.md#sym-97668)

<a id="sym-97757"></a>

## USkeletalMeshModelingToolsEditorMode::HideSkeletonForTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 172 · prototype

```
void USkeletalMeshModelingToolsEditorMode::HideSkeletonForTool()
```

[Разбор связанной реализации](symbols-0098.md#sym-97690)

<a id="sym-97758"></a>

## USkeletalMeshModelingToolsEditorMode::ShowSkeletonForTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 173 · prototype

```
void USkeletalMeshModelingToolsEditorMode::ShowSkeletonForTool()
```

[Разбор связанной реализации](symbols-0098.md#sym-97691)

<a id="sym-97759"></a>

## USkeletalMeshModelingToolsEditorMode::ToggleBoneManipulation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 174 · prototype

```
void USkeletalMeshModelingToolsEditorMode::ToggleBoneManipulation(bool bEnable)
```

[Разбор связанной реализации](symbols-0098.md#sym-97570)

<a id="sym-97760"></a>

## USkeletalMeshModelingToolsEditorMode::GetSkeletonReader

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 175 · prototype

```
USkeletonModifier * USkeletalMeshModelingToolsEditorMode::GetSkeletonReader()
```

[Разбор связанной реализации](symbols-0098.md#sym-97571)

<a id="sym-97761"></a>

## USkeletalMeshModelingToolsEditorMode::SetSelectedBones

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 176 · prototype

```
void USkeletalMeshModelingToolsEditorMode::SetSelectedBones(const TArray<FName> & InSelectedBones)
```

[Разбор связанной реализации](symbols-0098.md#sym-97572)

<a id="sym-97762"></a>

## USkeletalMeshModelingToolsEditorMode::GetSelectedBones

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 177 · prototype

```
TArray<FName> USkeletalMeshModelingToolsEditorMode::GetSelectedBones() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97573)

<a id="sym-97763"></a>

## USkeletalMeshModelingToolsEditorMode::GetMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 180 · prototype

```
TArray<FName> USkeletalMeshModelingToolsEditorMode::GetMorphTargets()
```

[Разбор связанной реализации](symbols-0098.md#sym-97578)

Комментарий исходника

```
IMorphTargetManagerDataSource
```

<a id="sym-97764"></a>

## USkeletalMeshModelingToolsEditorMode::GetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 181 · prototype

```
float USkeletalMeshModelingToolsEditorMode::GetMorphTargetWeight(FName MorphTarget)
```

[Разбор связанной реализации](symbols-0098.md#sym-97579)

<a id="sym-97765"></a>

## USkeletalMeshModelingToolsEditorMode::SetMorphTargetWeight

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 182 · prototype

```
void USkeletalMeshModelingToolsEditorMode::SetMorphTargetWeight(FName MorphTarget,float Weight)
```

[Разбор связанной реализации](symbols-0098.md#sym-97590)

<a id="sym-97766"></a>

## USkeletalMeshModelingToolsEditorMode::GetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 183 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::GetMorphTargetAutoFill(FName MorphTarget)
```

[Разбор связанной реализации](symbols-0098.md#sym-97591)

<a id="sym-97767"></a>

## USkeletalMeshModelingToolsEditorMode::SetMorphTargetAutoFill

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 184 · prototype

```
void USkeletalMeshModelingToolsEditorMode::SetMorphTargetAutoFill(FName MorphTarget,bool bAutoFill,float PreviousOverrideWeight)
```

[Разбор связанной реализации](symbols-0098.md#sym-97592)

<a id="sym-97768"></a>

## USkeletalMeshModelingToolsEditorMode::GetEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 185 · prototype

```
FName USkeletalMeshModelingToolsEditorMode::GetEditingMorphTarget() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97574)

<a id="sym-97769"></a>

## USkeletalMeshModelingToolsEditorMode::SetEditingMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 186 · prototype

```
void USkeletalMeshModelingToolsEditorMode::SetEditingMorphTarget(FName MorphTarget)
```

[Разбор связанной реализации](symbols-0098.md#sym-97577)

<a id="sym-97770"></a>

## USkeletalMeshModelingToolsEditorMode::AddMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 187 · prototype

```
FName USkeletalMeshModelingToolsEditorMode::AddMorphTarget(FName InName)
```

[Разбор связанной реализации](symbols-0098.md#sym-97580)

<a id="sym-97771"></a>

## USkeletalMeshModelingToolsEditorMode::AddMorphTargetsIfMissing

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 188 · prototype

```
TArray<FName> USkeletalMeshModelingToolsEditorMode::AddMorphTargetsIfMissing(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0098.md#sym-97581)

<a id="sym-97772"></a>

## USkeletalMeshModelingToolsEditorMode::RenameMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 189 · prototype

```
FName USkeletalMeshModelingToolsEditorMode::RenameMorphTarget(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0098.md#sym-97582)

<a id="sym-97773"></a>

## USkeletalMeshModelingToolsEditorMode::RemoveMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 190 · prototype

```
void USkeletalMeshModelingToolsEditorMode::RemoveMorphTargets(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0098.md#sym-97583)

<a id="sym-97774"></a>

## USkeletalMeshModelingToolsEditorMode::DuplicateMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 191 · prototype

```
TArray<FName> USkeletalMeshModelingToolsEditorMode::DuplicateMorphTargets(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0098.md#sym-97584)

<a id="sym-97775"></a>

## USkeletalMeshModelingToolsEditorMode::MirrorMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 192 · prototype

```
void USkeletalMeshModelingToolsEditorMode::MirrorMorphTargets(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0098.md#sym-97585)

<a id="sym-97776"></a>

## USkeletalMeshModelingToolsEditorMode::FlipMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 193 · prototype

```
void USkeletalMeshModelingToolsEditorMode::FlipMorphTargets(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0098.md#sym-97586)

<a id="sym-97777"></a>

## USkeletalMeshModelingToolsEditorMode::MergeMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 194 · prototype

```
FName USkeletalMeshModelingToolsEditorMode::MergeMorphTargets(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0098.md#sym-97587)

<a id="sym-97778"></a>

## USkeletalMeshModelingToolsEditorMode::ApplyCurrentWeightToMorphTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 195 · prototype

```
void USkeletalMeshModelingToolsEditorMode::ApplyCurrentWeightToMorphTarget(FName Name)
```

[Разбор связанной реализации](symbols-0098.md#sym-97588)

<a id="sym-97779"></a>

## USkeletalMeshModelingToolsEditorMode::GenerateFlippedMorphTargets

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 196 · prototype

```
void USkeletalMeshModelingToolsEditorMode::GenerateFlippedMorphTargets(const TArray<TPair<FName,FName>> & InPairs)
```

[Разбор связанной реализации](symbols-0098.md#sym-97589)

<a id="sym-97780"></a>

## USkeletalMeshModelingToolsEditorMode::OnMorphTargetDataChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 197 · function

```
FSimpleMulticastDelegate & USkeletalMeshModelingToolsEditorMode::OnMorphTargetDataChanged()
```

Границы Ctags · строки 197–197

```
197 Возвращает OnMorphTargetDataChangedDelegate
```

<a id="sym-97781"></a>

## USkeletalMeshModelingToolsEditorMode::GetAssociatedTabManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 199 · prototype

```
TSharedPtr<FTabManager> USkeletalMeshModelingToolsEditorMode::GetAssociatedTabManager()
```

[Разбор связанной реализации](symbols-0098.md#sym-97567)

<a id="sym-97782"></a>

## USkeletalMeshModelingToolsEditorMode::BindToolSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 201 · prototype

```
void USkeletalMeshModelingToolsEditorMode::BindToolSkeletonTree(ISkeletalMeshEditingInterface * InEditingInterface)
```

[Разбор связанной реализации](symbols-0098.md#sym-97568)

<a id="sym-97783"></a>

## USkeletalMeshModelingToolsEditorMode::UnbindToolSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 202 · prototype

```
void USkeletalMeshModelingToolsEditorMode::UnbindToolSkeletonTree()
```

[Разбор связанной реализации](symbols-0098.md#sym-97569)

<a id="sym-97784"></a>

## USkeletalMeshModelingToolsEditorMode::OnInitialized

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 204 · function

```
FSimpleMulticastDelegate & USkeletalMeshModelingToolsEditorMode::OnInitialized()
```

Границы Ctags · строки 204–204

```
204 Возвращает OnInitializedDelegate
```

<a id="sym-97785"></a>

## USkeletalMeshModelingToolsEditorMode::GetSelectionManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 206 · prototype

```
UGeometrySelectionManager * USkeletalMeshModelingToolsEditorMode::GetSelectionManager() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97598)

<a id="sym-97786"></a>

## USkeletalMeshModelingToolsEditorMode::OnToolStarted

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 209 · prototype

```
void USkeletalMeshModelingToolsEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0098.md#sym-97646)

<a id="sym-97787"></a>

## USkeletalMeshModelingToolsEditorMode::OnToolPostBuild

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 210 · prototype

```
void USkeletalMeshModelingToolsEditorMode::OnToolPostBuild(UInteractiveToolManager * InToolManager,EToolSide InSide,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & ToolState)
```

[Разбор связанной реализации](symbols-0098.md#sym-97649)

<a id="sym-97788"></a>

## USkeletalMeshModelingToolsEditorMode::OnToolEndedWithStatus

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 211 · prototype

```
void USkeletalMeshModelingToolsEditorMode::OnToolEndedWithStatus(UInteractiveToolManager * Manager,UInteractiveTool * Tool,EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0098.md#sym-97651)

<a id="sym-97789"></a>

## USkeletalMeshModelingToolsEditorMode::OnToolContextRender

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 213 · prototype

```
void USkeletalMeshModelingToolsEditorMode::OnToolContextRender(IToolsContextRenderAPI * ToolsContextRenderAPI)
```

[Разбор связанной реализации](symbols-0098.md#sym-97653)

<a id="sym-97790"></a>

## USkeletalMeshModelingToolsEditorMode::OnToolContextDrawHUD

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 214 · prototype

```
void USkeletalMeshModelingToolsEditorMode::OnToolContextDrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * ToolsContextRenderAPI)
```

[Разбор связанной реализации](symbols-0098.md#sym-97654)

<a id="sym-97791"></a>

## USkeletalMeshModelingToolsEditorMode::HandlePreSaveAsset

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 216 · prototype

```
void USkeletalMeshModelingToolsEditorMode::HandlePreSaveAsset()
```

[Разбор связанной реализации](symbols-0098.md#sym-97686)

<a id="sym-97792"></a>

## USkeletalMeshModelingToolsEditorMode::RecreateEditingCache

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 231 · prototype

```
void USkeletalMeshModelingToolsEditorMode::RecreateEditingCache(EMeshLODIdentifier InLOD)
```

[Разбор связанной реализации](symbols-0098.md#sym-97681)

<a id="sym-97793"></a>

## USkeletalMeshModelingToolsEditorMode::GetSkeletonInterface

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 248 · prototype

```
ISkeletalMeshEditingInterface * USkeletalMeshModelingToolsEditorMode::GetSkeletonInterface(UInteractiveTool * InTool)
```

[Разбор связанной реализации](symbols-0098.md#sym-97692)

<a id="sym-97794"></a>

## USkeletalMeshModelingToolsEditorMode::GetSkelMeshComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 250 · prototype

```
UDebugSkelMeshComponent * USkeletalMeshModelingToolsEditorMode::GetSkelMeshComponent() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97566)

<a id="sym-97795"></a>

## USkeletalMeshModelingToolsEditorMode::ToggleSkeletalMeshBoneManipulation

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 251 · prototype

```
void USkeletalMeshModelingToolsEditorMode::ToggleSkeletalMeshBoneManipulation(bool bEnable)
```

[Разбор связанной реализации](symbols-0098.md#sym-97693)

<a id="sym-97796"></a>

## USkeletalMeshModelingToolsEditorMode::IsSkeletalMeshBoneManipulationEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 252 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::IsSkeletalMeshBoneManipulationEnabled()
```

[Разбор связанной реализации](symbols-0098.md#sym-97694)

<a id="sym-97797"></a>

## USkeletalMeshModelingToolsEditorMode::RegisterExtensions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 286 · prototype

```
void USkeletalMeshModelingToolsEditorMode::RegisterExtensions()
```

[Разбор связанной реализации](symbols-0098.md#sym-97596)

<a id="sym-97798"></a>

## USkeletalMeshModelingToolsEditorMode::TryGetExtensionToolCommandGetter

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 291 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::TryGetExtensionToolCommandGetter(UInteractiveToolManager * InManager,const UInteractiveTool * InTool,TFunction<const UE::IInteractiveToolCommandsInterface & ()> & OutGetter) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97597)

Комментарий исходника

```
Note: this will only work when the given tool is active, because we get the tool identifier
out of the manager using GetActiveToolName
```

<a id="sym-97799"></a>

## USkeletalMeshModelingToolsEditorMode::DrawActiveToolHotkeyHints

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 304 · prototype

```
void USkeletalMeshModelingToolsEditorMode::DrawActiveToolHotkeyHints(FViewport * Viewport,FCanvas * Canvas) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97659)

<a id="sym-97800"></a>

## USkeletalMeshModelingToolsEditorMode::GetHotkeyHints

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 305 · prototype

```
void USkeletalMeshModelingToolsEditorMode::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97660)

<a id="sym-97801"></a>

## USkeletalMeshModelingToolsEditorMode::HandleEditingCacheComponentChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 319 · prototype

```
void USkeletalMeshModelingToolsEditorMode::HandleEditingCacheComponentChanged()
```

[Разбор связанной реализации](symbols-0098.md#sym-97603)

Комментарий исходника

```
Handlers for USkeletalMeshEditingCache events. Wired up in RecreateEditingCache.
```

<a id="sym-97802"></a>

## USkeletalMeshModelingToolsEditorMode::HandleEditingCacheSkeletonChanged

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 320 · prototype

```
void USkeletalMeshModelingToolsEditorMode::HandleEditingCacheSkeletonChanged()
```

[Разбор связанной реализации](symbols-0098.md#sym-97604)

<a id="sym-97803"></a>

## USkeletalMeshModelingToolsEditorMode::HandleEditingCachePreviewMeshDeformed

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 321 · prototype

```
void USkeletalMeshModelingToolsEditorMode::HandleEditingCachePreviewMeshDeformed()
```

[Разбор связанной реализации](symbols-0098.md#sym-97605)

<a id="sym-97804"></a>

## USkeletalMeshModelingToolsEditorMode::UpdateGeometrySelectionDerivedState

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 327 · prototype

```
void USkeletalMeshModelingToolsEditorMode::UpdateGeometrySelectionDerivedState()
```

[Разбор связанной реализации](symbols-0098.md#sym-97599)

Комментарий исходника

```
GeometrySelectionStateWatcher writes DesiredSkeletonState.bManipulation, which
SkeletonStateUpdater reads — run them in order so the cascade settles in one pass.
Also bound to SelectionManager->OnSelectionModified so any manager-driven state change
(including undo/redo of selection mode) re-settles the derived state.
```

<a id="sym-97805"></a>

## USkeletalMeshModelingToolsEditorMode::SetSuspendGeometrySelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 329 · prototype

```
void USkeletalMeshModelingToolsEditorMode::SetSuspendGeometrySelection(bool bSuspend)
```

[Разбор связанной реализации](symbols-0098.md#sym-97600)

<a id="sym-97806"></a>

## USkeletalMeshModelingToolsEditorMode::SetIsUsingToolSkeletonWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 330 · prototype

```
void USkeletalMeshModelingToolsEditorMode::SetIsUsingToolSkeletonWidget(bool bUsing)
```

[Разбор связанной реализации](symbols-0098.md#sym-97601)

<a id="sym-97807"></a>

## USkeletalMeshModelingToolsEditorMode::SetActiveToolModifiesSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 331 · prototype

```
void USkeletalMeshModelingToolsEditorMode::SetActiveToolModifiesSkeleton(bool bModifies)
```

[Разбор связанной реализации](symbols-0098.md#sym-97602)

<a id="sym-97808"></a>

## USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 335 · prototype

```
void USkeletalMeshModelingToolsEditorMode::InitializeGeometrySelectionSystems()
```

[Разбор связанной реализации](symbols-0098.md#sym-97606)

<a id="sym-97809"></a>

## USkeletalMeshModelingToolsEditorMode::OnBuildViewportInteractions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 337 · prototype

```
void USkeletalMeshModelingToolsEditorMode::OnBuildViewportInteractions(UViewportInteractionsBehaviorSource * Source)
```

[Разбор связанной реализации](symbols-0098.md#sym-97631)

<a id="sym-97810"></a>

## USkeletalMeshModelingToolsEditorMode::PostBuildViewportInteractions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 338 · prototype

```
void USkeletalMeshModelingToolsEditorMode::PostBuildViewportInteractions(const UViewportInteractionsBehaviorSource * Source)
```

[Разбор связанной реализации](symbols-0098.md#sym-97633)

<a id="sym-97811"></a>

## USkeletalMeshModelingToolsEditorMode::IsGeometrySelectionActive

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 346 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::IsGeometrySelectionActive() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97634)

<a id="sym-97812"></a>

## USkeletalMeshModelingToolsEditorMode::HasActiveGeometrySelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 347 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::HasActiveGeometrySelection() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97635)

<a id="sym-97813"></a>

## USkeletalMeshModelingToolsEditorMode::ToggleGeometrySelectionViewportInteractions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 348 · prototype

```
void USkeletalMeshModelingToolsEditorMode::ToggleGeometrySelectionViewportInteractions(bool bEnable)
```

[Разбор связанной реализации](symbols-0098.md#sym-97636)

<a id="sym-97814"></a>

## USkeletalMeshModelingToolsEditorMode::IsolateSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 351 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::IsolateSelection()
```

[Разбор связанной реализации](symbols-0098.md#sym-97695)

Комментарий исходника

```
Geometry isolation (return false if no-op)
```

<a id="sym-97815"></a>

## USkeletalMeshModelingToolsEditorMode::HideSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 352 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::HideSelection()
```

[Разбор связанной реализации](symbols-0098.md#sym-97696)

<a id="sym-97816"></a>

## USkeletalMeshModelingToolsEditorMode::ShowFullMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 353 · prototype

```
bool USkeletalMeshModelingToolsEditorMode::ShowFullMesh()
```

[Разбор связанной реализации](symbols-0098.md#sym-97697)

<a id="sym-97817"></a>

## USkeletalMeshModelingToolsEditorMode::ShowQuickAccessMenu

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 359 · prototype

```
void USkeletalMeshModelingToolsEditorMode::ShowQuickAccessMenu()
```

[Разбор связанной реализации](symbols-0098.md#sym-97698)

<a id="sym-97818"></a>

## USkeletalMeshModelingToolsEditorMode::GetSkeletonStateFactors

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 368 · prototype

```
FSkeletonStateFactors USkeletalMeshModelingToolsEditorMode::GetSkeletonStateFactors()
```

[Разбор связанной реализации](symbols-0098.md#sym-97637)

<a id="sym-97819"></a>

## USkeletalMeshModelingToolsEditorMode::FToolReactivateScope::FToolReactivateScope

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 376 · prototype

```
USkeletalMeshModelingToolsEditorMode::FToolReactivateScope::FToolReactivateScope(USkeletalMeshModelingToolsEditorMode * InMode)
```

[Разбор связанной реализации](symbols-0098.md#sym-97575)

<a id="sym-97820"></a>

## USkeletalMeshModelingToolsEditorMode::FToolReactivateScope::~FToolReactivateScope

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorMode.h, строка 377 · prototype

```
USkeletalMeshModelingToolsEditorMode::FToolReactivateScope::~FToolReactivateScope()
```

[Разбор связанной реализации](symbols-0098.md#sym-97576)

<a id="sym-97821"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::~FSkeletalMeshModelingToolsEditorModeToolkit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 52 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::~FSkeletalMeshModelingToolsEditorModeToolkit()
```

AST · строки 52–64

```
54 Если (UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode))
56   Вызывает Context->OnToolNotificationMessage.RemoveAll(this)
57   Вызывает Context->OnToolWarningMessage.RemoveAll(this)
60 Если (UModelingToolsModeCustomizationSettings* ModelingCustomizationSettings = GetMutableDefault<UModelingToolsModeCustomizationSettings>())
62   Вызывает ModelingCustomizationSettings->OnSettingChanged().RemoveAll(this)
```

<a id="sym-97822"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 66 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 66–146

```
70 Записывает в bUsesToolkitBuilder значение true
72 Вызывает FModeToolkit::Init(InToolkitHost, InOwningMode)
74 Вызывает SetupCommands()
76 Записывает в ModeWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
80 Вызывает ModeWarningArea->SetText(FText::GetEmpty())
81 Вызывает ModeWarningArea->SetVisibility(EVisibility::Collapsed)
83 Записывает в ModeHeaderArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 12))
86 Вызывает ModeHeaderArea->SetText(LOCTEXT("SelectToolLabel", "Select a Tool from the Toolbar"))
87 Вызывает ModeHeaderArea->SetJustification(ETextJustify::Center)
89 Записывает в ToolWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
93 Вызывает ToolWarningArea->SetText(FText::GetEmpty())
96 Вызывает RegisterPalettes()
98 Вызывает ClearNotification()
99 Вызывает ClearWarning()
103 Если (ModeDetailsView.IsValid())
105   Объявляет — constexpr FLinearColorRampCustomizationArgs Args({ .bWithAlphaChannel = false });
107   Вызывает ModeDetailsView->RegisterInstancedCustomPropertyTypeLayout( FLinearColorRamp::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLinearColorRampCustomization::MakeInstance, Args))
112 Записывает в ToolkitSections->ModeWarningArea значение ModeWarningArea
113 Записывает в ToolkitSections->DetailsView значение ModeDetailsView
114 Записывает в ToolkitSections->ToolWarningArea значение ToolWarningArea
115 Записывает в ToolkitSections->Footer значение MakeFooterWidget()
117 Операция — SAssignNew(ToolkitWidget, SBorder) .HAlign(HAlign_Fill) .Padding(0) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ToolkitBuilder->GenerateWidget()->AsShared() ]
126 Записывает в ActiveToolName значение FText::GetEmpty()
127 Записывает в ActiveToolMessage значение FText::GetEmpty()
129 Если (UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode))
131   Вызывает Context->OnToolNotificationMessage.AddSP(this, &FSkeletalMeshModelingToolsEditorModeToolkit::PostNotification)
132   Вызывает Context->OnToolWarningMessage.AddSP(this, &FSkeletalMeshModelingToolsEditorModeToolkit::PostWarning)
136 Вызывает MakeToolAcceptCancelWidget()
139 Записывает в EditorMode значение CastChecked<USkeletalMeshModelingToolsEditorMode>(InOwningMode.Get())
140 Вызывает EditorMode->OnInitialized().AddSP(this, &FSkeletalMeshModelingToolsEditorModeToolkit::OnEditorModeInitialized)
142 Объявляет — UModelingToolsModeCustomizationSettings* ModelingCustomizationSettings = GetMutableDefault<UModelingToolsModeCustomizationSettings>();
143 Вызывает ModelingCustomizationSettings->OnSettingChanged().AddSP(SharedThis(this), &FSkeletalMeshModelingToolsEditorModeToolkit::UpdateSelectionColors)
```

<a id="sym-97823"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetToolkitFName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 148 · function

```
FName FSkeletalMeshModelingToolsEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "SkeletalMeshModelingToolsEditorModeToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FName("SkeletalMeshModelingToolsEditorModeToolkit")
```

<a id="sym-97824"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetBaseToolkitName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 153 · function

```
FText FSkeletalMeshModelingToolsEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Skeletal Mesh Editing Tools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает LOCTEXT("DisplayName", "Skeletal Mesh Editing Tools")
```

<a id="sym-97825"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::OnToolStarted

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 158 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 158–180

```
160 Вызывает UpdateActiveToolProperties(Tool)
162 Вызывает Tool->OnPropertySetsModified.AddSP(this, &FSkeletalMeshModelingToolsEditorModeToolkit::UpdateActiveToolProperties, Tool)
164 Вызывает ModeHeaderArea->SetVisibility(EVisibility::Collapsed)
168 Объявляет — const FString ActiveToolIdentifier = GetScriptableEditorMode()->GetToolManager()->GetActiveToolName(EToolSide::Left);
169 Объявляет — const TSharedPtr<FUICommandInfo> ActiveToolCommand = EditorMode.IsValid() ? EditorMode->FindCommandForTool(ActiveToolIdentifier) : nullptr;
170 Записывает в ActiveToolName значение ActiveToolCommand.IsValid() ? ActiveToolCommand->GetLabel() : Tool->GetToolInfo().ToolDisplayName
172 Объявляет — FString ActiveToolIdentifierString = ActiveToolIdentifier;
173 Вызывает ActiveToolIdentifierString.InsertAt(0, ".")
174 Объявляет — FName ActiveToolIconName = ISlateStyle::Join(FModelingToolsManagerCommands::Get().GetContextName(), TCHAR_TO_ANSI(*ActiveToolIdentifierString));
175 Записывает в ActiveToolIcon значение FModelingToolsEditorModeStyle::Get()->GetOptionalBrush(ActiveToolIconName)
177 Вызывает GetToolkitHost()->AddViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
179 Вызывает AssetConfigPanel->SetExpanded_Animated(false)
```

<a id="sym-97826"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::OnToolEnded

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 182 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 182–201

```
184 Если (IsHosted())
186   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
189 Если (Tool)
191   Вызывает Tool->OnPropertySetsModified.RemoveAll(this)
194 Вызывает ModeHeaderArea->SetVisibility(EVisibility::Visible)
195 Вызывает ModeDetailsView->SetObject(nullptr)
196 Записывает в ActiveToolName значение FText::GetEmpty()
197 Вызывает ClearNotification()
198 Вызывает ClearWarning()
200 Вызывает AssetConfigPanel->SetExpanded_Animated(true)
```

<a id="sym-97827"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetActiveToolDisplayName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 203 · function

```
FText FSkeletalMeshModelingToolsEditorModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 203–206

```
205 Возвращает ActiveToolName
```

<a id="sym-97828"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetActiveToolMessage

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 209 · function

```
FText FSkeletalMeshModelingToolsEditorModeToolkit::GetActiveToolMessage() const
```

AST · строки 209–212

```
211 Возвращает ActiveToolMessage
```

<a id="sym-97829"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::InvokeUI

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 214 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::InvokeUI()
```

AST · строки 214–248

```
220 Если (ModeUILayer.IsValid())
222   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
223   Объявляет — TSharedPtr<FTabManager> TabManager = ModeUILayerPtr->GetTabManager();
226   Вызывает SAssignNew(MorphTargetManagerWidget, SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder"))
232   Объявляет — const FName& MorphTargetTabID = FPersonaTabs::MorphTargetsID;
233   Объявляет — TSharedPtr<SDockTab> MorphTargetTab = TabManager->FindExistingLiveTab(MorphTargetTabID);
234   Если (!MorphTargetTab.IsValid())
236     Записывает в MorphTargetTab значение TabManager->TryInvokeTab(MorphTargetTabID)
240   Записывает в DefaultMorphTargetWidget значение MorphTargetTab->GetContent()
242   Вызывает MorphTargetTab->SetContent(MorphTargetManagerWidget.ToSharedRef())
```

<a id="sym-97830"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ShutdownUI

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 250 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ShutdownUI()
```

AST · строки 250–277

```
253 Вызывает EnableSkeletalMeshSkeletonCommands()
254 Вызывает ShowSkeletalMeshSkeletonTree()
257 Если (ModeUILayer.IsValid())
259   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
260   Объявляет — TSharedPtr<FTabManager> TabManager = ModeUILayerPtr->GetTabManager();
263   Объявляет — const FName& MorphTargetTabID = FPersonaTabs::MorphTargetsID;
264   Объявляет — TSharedPtr<SDockTab> MorphTargetTab = TabManager->FindExistingLiveTab(MorphTargetTabID);
265   Если (MorphTargetTab.IsValid())
268     Если (DefaultMorphTargetWidget)
270       Вызывает MorphTargetTab->SetContent(DefaultMorphTargetWidget.ToSharedRef())
276 Вызывает FModeToolkit::ShutdownUI()
```

<a id="sym-97831"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetSelectedBonesForDynamicMeshSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 279 · function

```
TArray<FName> FSkeletalMeshModelingToolsEditorModeToolkit::GetSelectedBonesForDynamicMeshSkeleton()
```

AST · строки 279–284

```
281 Объявляет — TArray<FName> SelectedBones;
282 Вызывает DynamicMeshSkeletonTree->GetSelectedBoneNames(SelectedBones)
283 Возвращает SelectedBones
```

<a id="sym-97832"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ResetDynamicMeshBoneTransforms

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 286 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ResetDynamicMeshBoneTransforms(bool bSelectedOnly)
```

AST · строки 286–296

```
288 Объявляет — FText Title = bSelectedOnly ? LOCTEXT("ResetBoneTransforms", "Reset Bone Transforms") : LOCTEXT("ResetAllBonesTransforms", "Reset All Bone Transforms");
290 Объявляет — FScopedTransaction Transaction(Title);
292 Если (EditorMode.IsValid() && EditorMode->GetCurrentEditingCache())
294   Вызывает EditorMode->GetCurrentEditingCache()->ResetDynamicMeshBoneTransforms(bSelectedOnly)
```

<a id="sym-97833"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::RegisterPalettes

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 299 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::RegisterPalettes()
```

AST · строки 299–381

```
301 Объявляет — const FModelingToolsManagerCommands& Commands = FModelingToolsManagerCommands::Get();
302 Объявляет — const TSharedPtr<FUICommandList> CommandList = GetToolkitCommands();
304 Записывает в ToolkitSections значение MakeShared<FToolkitSections>()
305 Объявляет — FToolkitBuilderArgs ToolkitBuilderArgs(GetScriptableEditorMode()->GetModeInfo().ToolbarCustomizationName);
306 Записывает в ToolkitBuilderArgs.ToolkitCommandList значение GetToolkitCommands()
307 Записывает в ToolkitBuilderArgs.ToolkitSections значение ToolkitSections
308 Записывает в ToolkitBuilderArgs.SelectedCategoryTitleVisibility значение EVisibility::Collapsed
309 Записывает в ToolkitBuilder значение MakeShared<FToolkitBuilder>(ToolkitBuilderArgs)
314 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> SkinCommands({ Commands.BeginSkeletonEditingTool, Commands.BeginSkinWeightsBindingTool, Commands.BeginSkinWeightsPaintTool, Commands.BeginAttributeEditorTool, Commands.BeginMeshAttributePaintTool, Commands.BeginMeshVertexPaintTool, Commands.BeginPolyGroupsTool, Commands.BeginMeshGroupPaintTool });
324 Вызывает ToolkitBuilder->AddPalette( MakeShareable( new FToolPalette( Commands.LoadSkinTools.ToSharedRef(), SkinCommands ) ) )
327 Вызывает RegisterExtensionsPalettes()
329 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> DeformCommands({ Commands.BeginSculptMeshTool, Commands.BeginRemeshSculptMeshTool, Commands.BeginSmoothMeshTool, Commands.BeginOffsetMeshTool, Commands.BeginMeshSpaceDeformerTool, Commands.BeginLatticeDeformerTool, Commands.BeginDisplaceMeshTool });
338 Вызывает ToolkitBuilder->AddPalette( MakeShareable( new FToolPalette( Commands.LoadDeformTools.ToSharedRef(), DeformCommands ) ) )
341 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> ModelingMeshCommands({ Commands.BeginPolyEditTool, Commands.BeginTriEditTool, Commands.BeginPolyDeformTool, Commands.BeginHoleFillTool, Commands.BeginPolygonCutTool, });
348 Вызывает ToolkitBuilder->AddPalette( MakeShareable( new FToolPalette( Commands.LoadPolyTools.ToSharedRef(), ModelingMeshCommands ) ) )
351 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> ProcessMeshCommands({ Commands.BeginSimplifyMeshTool, Commands.BeginRemeshMeshTool, Commands.BeginWeldEdgesTool, Commands.BeginRemoveOccludedTrianglesTool, Commands.BeginProjectToTargetTool });
358 Вызывает ToolkitBuilder->AddPalette( MakeShareable( new FToolPalette( Commands.LoadMeshOpsTools.ToSharedRef(), ProcessMeshCommands ) ) )
361 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> BakeCommands({ Commands.BeginBakeMeshAttributeVertexTool });
364 Вызывает ToolkitBuilder->AddPalette( MakeShareable( new FToolPalette( Commands.LoadBakingTools.ToSharedRef(), BakeCommands ) ) )
367 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> MiscCommands({ FSkeletalMeshModelingToolsCommands::Get().BeginSkeletalMeshRunMeshProcessorBlueprintTool });
370 Вызывает ToolkitBuilder->AddPalette( MakeShareable( new FToolPalette( FSkeletalMeshModelingToolsCommands::Get().LoadMiscTools.ToSharedRef(), MiscCommands ) ) )
373 Вызывает ToolkitBuilder->SetActivePaletteOnLoad(Commands.LoadSkinTools.Get())
374 Вызывает ToolkitBuilder->UpdateWidget()
377 Записывает в ActivePaletteChangedHandle значение ToolkitBuilder->OnActivePaletteChanged.AddLambda([this]() { ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible); })
```

<a id="sym-97834"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::RegisterPalettes::__anon13e37c560102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 378 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::RegisterPalettes::__anon13e37c560102()
```

Лямбда AST · строки 378–380

```
377 Захват лямбды — [this]
379 Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible)
```

<a id="sym-97835"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::RegisterExtensionsPalettes

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 383 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::RegisterExtensionsPalettes() const
```

AST · строки 383–430

```
385 Объявляет — const TArray<ISkeletalMeshModelingModeToolExtension*> Extensions = IModularFeatures::Get().GetModularFeatureImplementations<ISkeletalMeshModelingModeToolExtension>( ISkeletalMeshModelingModeToolExtension::GetModularFeatureName());
388 Если (Extensions.IsEmpty())
390   Завершает вызов без значения
393 Перебор — for (ISkeletalMeshModelingModeToolExtension* Extension: Extensions)
395   Объявляет — const FText ExtensionName = Extension->GetExtensionName();
396   Объявляет — const FText SectionName = Extension->GetToolSectionName();
398   Объявляет — FModelingModeExtensionExtendedInfo ExtensionExtendedInfo;
399   Объявляет — const bool bHasExtendedInfo = Extension->GetExtensionExtendedInfo(ExtensionExtendedInfo);
401   Объявляет — TSharedPtr<FUICommandInfo> PaletteCommand;
402   Если (bHasExtendedInfo && ExtensionExtendedInfo.ExtensionCommand.IsValid())
404     Записывает в PaletteCommand значение ExtensionExtendedInfo.ExtensionCommand
406   Иначе
408     Объявляет — const FText UseTooltipText = (bHasExtendedInfo && ExtensionExtendedInfo.ToolPaletteButtonTooltip.IsEmpty() == false) ? ExtensionExtendedInfo.ToolPaletteButtonTooltip : SectionName;
410     Записывает в PaletteCommand значение FModelingToolsManagerCommands::RegisterExtensionPaletteCommand( FName(ExtensionName.ToString()), SectionName, UseTooltipText, FSlateIcon())
415   Объявляет — TArray<TSharedPtr<FUICommandInfo>> PaletteItems;
416   Объявляет — FExtensionToolQueryInfo ExtensionQueryInfo;
417   Записывает в ExtensionQueryInfo.bIsInfoQueryOnly значение true
419   Объявляет — TArray<FExtensionToolDescription> ToolSet;
420   Вызывает Extension->GetExtensionTools(ExtensionQueryInfo, ToolSet)
422   Перебор — for (const FExtensionToolDescription& ToolInfo : ToolSet)
424     Вызывает PaletteItems.Add(ToolInfo.ToolCommand)
427   Вызывает ToolkitBuilder->AddPalette( MakeShareable(new FToolPalette(PaletteCommand.ToSharedRef(), PaletteItems)))
```

<a id="sym-97836"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 432 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget()
```

AST · строки 432–612

```
434 Операция — SAssignNew(ViewportOverlayWidget, SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(8.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SImage) .Image_Lambda([this] () { return ActiveToolIcon; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text(this, &FSkeletalMeshModelingToolsEditorModeToolkit::GetActiveToolDisplayName) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0, 0.f, 2.f, 0.f)) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext(); return (Context->ActiveToolHasAccept() || Context->CanCompleteActiveTool()) ? EVisibility::Visible : EVisibility::Collapsed; }) // Left side: "Apply to Asset" button (green, visible in ApplyOnToolExit mode) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ SNew(SButton) .ButtonStyle(FSkeletalMeshModelingToolsStyle::Get(), "SkeletalMeshModelingTools.AcceptButton.ApplyToAsset") .Text(LOCTEXT("OverlayApplyToAsset", "Apply to Asset")) .ToolTipText(LOCTEXT("OverlayApplyToAssetToolTip", "Accept the current tool change and apply all pending changes to the skeletal mesh asset")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { EditorMode->RequestApplyChangesToAssetOnToolEnd(); const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext(); Context->CanAcceptActiveTool() ? GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept) : GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext(); return Context->CanAcceptActiveTool() || Context->CanCompleteActiveTool(); }) .Visibility_Lambda([this]() { return EditorMode->GetToolAcceptAction() == USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ApplyToAsset ? EVisibility::Visible : EVisibility::Collapsed; }) ] // Left side: "Exit Tool" button (blue, visible in ApplyManually mode) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ SNew(SButton) .ButtonStyle(FSkeletalMeshModelingToolsStyle::Get(), "SkeletalMeshModelingTools.AcceptButton.ExitTool") .Text(LOCTEXT("OverlayExitTool", "Exit Tool")) .ToolTipText(LOCTEXT("OverlayExitToolToolTip", "Accept changes and exit the tool without applying to the asset")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext(); Context->CanAcceptActiveTool() ? GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept) : GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext(); return Context->CanAcceptActiveTool() || Context->CanCompleteActiveTool(); }) .Visibility_Lambda([this]() { return EditorMode->GetToolAcceptAction() == USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ExitTool ? EVisibility::Visible : EVisibility::Collapsed; }) ] // Right side: dropdown arrow for alternative action +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ SNew(SComboButton) .HasDownArrow(true) .ContentPadding(0.f) .ComboButtonStyle(FSkeletalMeshModelingToolsStyle::Get(), "SkeletalMeshModelingTools.AcceptButton.ComboButton") .MenuPlacement(MenuPlacement_ComboBoxRight) .OnGetMenuContent_Lambda([this]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr); const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext(); const bool bCanAccept = Context->CanAcceptActiveTool(); const FText AcceptOrComplete = bCanAccept ? LOCTEXT("AcceptVerb", "Accept") : LOCTEXT("CompleteVerb", "Complete"); if (EditorMode->GetToolAcceptAction() == USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ApplyToAsset) { MenuBuilder.AddMenuEntry( LOCTEXT("SwitchToExitTool", "Apply Later"), LOCTEXT("SwitchToExitToolTip", "Exit the tool without applying changes to the asset. Changes can be applied later."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { EditorMode->SetToolAcceptAction(USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ExitTool); const UEditorInteractiveToolsContext* Ctx = GetScriptableEditorMode()->GetInteractiveToolsContext(); Ctx->CanAcceptActiveTool() ? GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept) : GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); })) ); } else { const bool bIsAcceptTool = GetScriptableEditorMode()->GetInteractiveToolsContext()->CanAcceptActiveTool(); int32 ChangeCount = EditorMode->GetCurrentEditingCache()->GetEditingMeshComponent()->GetChangeCount(); ChangeCount += (bIsAcceptTool ? 1 : 0); MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("SwitchToApplyToAsset", "Apply {0} {0}|plural(one=Change,other=Changes) to Asset"), FText::AsNumber(ChangeCount)), LOCTEXT("SwitchToApplyToAssetTip", "Apply the current tool change and all pending changes to the skeletal mesh asset."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { EditorMode->SetToolAcceptAction(USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ApplyToAsset); EditorMode->RequestApplyChangesToAssetOnToolEnd(); const UEditorInteractiveToolsContext* Ctx = GetScriptableEditorMode()->GetInteractiveToolsContext(); Ctx->CanAcceptActiveTool() ? GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept) : GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); })) ); } return MenuBuilder.MakeWidget(); }) .IsEnabled_Lambda([this]() { const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext(); return Context->CanAcceptActiveTool() || Context->CanCompleteActiveTool(); }) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FSkeletalMeshModelingToolsStyle::Get(), "SkeletalMeshModelingTools.CancelButton") .Text(LOCTEXT("OverlayCancel", "Cancel")) .ToolTipText(LOCTEXT("OverlayCancelTooltip", "Cancel the active Tool [Esc]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ]
```

<a id="sym-97837"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 453 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560202()
```

Лямбда AST · строки 453–453

```
453 Захват лямбды — [this]
453 Возвращает ActiveToolIcon
```

<a id="sym-97838"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 471 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560302()
```

Лямбда AST · строки 471–474

```
470 Захват лямбды — [this]
472 Объявляет — const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext();
473 Возвращает (Context->ActiveToolHasAccept() || Context->CanCompleteActiveTool()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-97839"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 487 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560402()
```

Лямбда AST · строки 487–494

```
486 Захват лямбды — [this]
488 Вызывает EditorMode->RequestApplyChangesToAssetOnToolEnd()
489 Объявляет — const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext();
490 Операция — Context->CanAcceptActiveTool() ? GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept) : GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed)
493 Возвращает FReply::Handled()
```

<a id="sym-97840"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 496 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560502()
```

Лямбда AST · строки 496–499

```
495 Захват лямбды — [this]
497 Объявляет — const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext();
498 Возвращает Context->CanAcceptActiveTool() || Context->CanCompleteActiveTool()
```

<a id="sym-97841"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 500 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560602()
```

Лямбда AST · строки 500–500

```
500 Захват лямбды — [this]
500 Возвращает EditorMode->GetToolAcceptAction() == USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ApplyToAsset ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-97842"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 514 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560702()
```

Лямбда AST · строки 514–520

```
513 Захват лямбды — [this]
515 Объявляет — const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext();
516 Операция — Context->CanAcceptActiveTool() ? GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept) : GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed)
519 Возвращает FReply::Handled()
```

<a id="sym-97843"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 522 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560802()
```

Лямбда AST · строки 522–525

```
521 Захват лямбды — [this]
523 Объявляет — const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext();
524 Возвращает Context->CanAcceptActiveTool() || Context->CanCompleteActiveTool()
```

<a id="sym-97844"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 526 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560902()
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — [this]
526 Возвращает EditorMode->GetToolAcceptAction() == USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ExitTool ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-97845"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 540 · function

```
TSharedRef<SWidget> FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560a02()
```

Лямбда AST · строки 540–588

```
539 Захват лямбды — [this]
541 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
543 Объявляет — const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext();
544 Объявляет — const bool bCanAccept = Context->CanAcceptActiveTool();
545 Объявляет — const FText AcceptOrComplete = bCanAccept ? LOCTEXT("AcceptVerb", "Accept") : LOCTEXT("CompleteVerb", "Complete");
549 Если (EditorMode->GetToolAcceptAction() == USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ApplyToAsset)
551   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SwitchToExitTool", "Apply Later"), LOCTEXT("SwitchToExitToolTip", "Exit the tool without applying changes to the asset. Changes can be applied later."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { EditorMode->SetToolAcceptAction(USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ExitTool); const UEditorInteractiveToolsContext* Ctx = GetScriptableEditorMode()->GetInteractiveToolsContext(); Ctx->CanAcceptActiveTool() ? GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept) : GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); })) )
565 Иначе
567   Объявляет — const bool bIsAcceptTool = GetScriptableEditorMode()->GetInteractiveToolsContext()->CanAcceptActiveTool();
568   Объявляет — int32 ChangeCount = EditorMode->GetCurrentEditingCache()->GetEditingMeshComponent()->GetChangeCount();
569   Обновляет ChangeCount операцией += с (bIsAcceptTool ? 1 : 0)
571   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("SwitchToApplyToAsset", "Apply {0} {0}|plural(one=Change,other=Changes) to Asset"), FText::AsNumber(ChangeCount)), LOCTEXT("SwitchToApplyToAssetTip", "Apply the current tool change and all pending changes to the skeletal mesh asset."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { EditorMode->SetToolAcceptAction(USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ApplyToAsset); EditorMode->RequestApplyChangesToAssetOnToolEnd(); const UEditorInteractiveToolsContext* Ctx = GetScriptableEditorMode()->GetInteractiveToolsContext(); Ctx->CanAcceptActiveTool() ? GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept) : GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); })) )
587 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-97846"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560a02::__anon13e37c560b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 556 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560a02::__anon13e37c560b02()
```

Лямбда AST · строки 556–562

```
555 Захват лямбды — [this]
557 Вызывает EditorMode->SetToolAcceptAction(USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ExitTool)
558 Объявляет — const UEditorInteractiveToolsContext* Ctx = GetScriptableEditorMode()->GetInteractiveToolsContext();
559 Операция — Ctx->CanAcceptActiveTool() ? GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept) : GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed)
```

<a id="sym-97847"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560a02::__anon13e37c560c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 576 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560a02::__anon13e37c560c02()
```

Лямбда AST · строки 576–583

```
575 Захват лямбды — [this]
577 Вызывает EditorMode->SetToolAcceptAction(USkeletalMeshModelingToolsEditorMode::EToolAcceptAction::ApplyToAsset)
578 Вызывает EditorMode->RequestApplyChangesToAssetOnToolEnd()
579 Объявляет — const UEditorInteractiveToolsContext* Ctx = GetScriptableEditorMode()->GetInteractiveToolsContext();
580 Операция — Ctx->CanAcceptActiveTool() ? GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept) : GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed)
```

<a id="sym-97848"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 590 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560d02()
```

Лямбда AST · строки 590–593

```
589 Захват лямбды — [this]
591 Объявляет — const UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext();
592 Возвращает Context->CanAcceptActiveTool() || Context->CanCompleteActiveTool()
```

<a id="sym-97849"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 606 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560e02()
```

Лямбда AST · строки 606–606

```
606 Захват лямбды — [this]
606 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
606 Возвращает FReply::Handled()
```

<a id="sym-97850"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 607 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c560f02()
```

Лямбда AST · строки 607–607

```
607 Захват лямбды — [this]
607 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-97851"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c561002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 608 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget::__anon13e37c561002()
```

Лямбда AST · строки 608–608

```
608 Захват лямбды — [this]
608 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-97852"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::SetupCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 614 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::SetupCommands()
```

AST · строки 614–635

```
616 Объявляет — const FSkeletalMeshModelingToolsCommands& Commands = FSkeletalMeshModelingToolsCommands::Get();
618 Вызывает GetToolkitCommands()->MapAction( Commands.ToggleShowAllLocalRotationAxes, FUIAction( FExecuteAction::CreateLambda([]() { USkeletalMeshModelingToolsEditorSettings* const Settings = GetMutableDefault<USkeletalMeshModelingToolsEditorSettings>(); Settings->SetShowAllLocalRotationAxes(!Settings->GetShowAllLocalRotationAxes()); Settings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { const USkeletalMeshModelingToolsEditorSettings* const Settings = GetDefault<USkeletalMeshModelingToolsEditorSettings>(); return Settings->GetShowAllLocalRotationAxes(); }) ) )
```

<a id="sym-97853"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::SetupCommands::__anon13e37c561102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 622 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::SetupCommands::__anon13e37c561102()
```

Лямбда AST · строки 622–626

```
621 Захват лямбды — []
623 Объявляет — USkeletalMeshModelingToolsEditorSettings* const Settings = GetMutableDefault<USkeletalMeshModelingToolsEditorSettings>();
624 Вызывает Settings->SetShowAllLocalRotationAxes(!Settings->GetShowAllLocalRotationAxes())
625 Вызывает Settings->SaveConfig()
```

<a id="sym-97854"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::SetupCommands::__anon13e37c561202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 629 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::SetupCommands::__anon13e37c561202()
```

Лямбда AST · строки 629–632

```
628 Захват лямбды — []
630 Объявляет — const USkeletalMeshModelingToolsEditorSettings* const Settings = GetDefault<USkeletalMeshModelingToolsEditorSettings>();
631 Возвращает Settings->GetShowAllLocalRotationAxes()
```

<a id="sym-97855"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::PostNotification

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 637 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::PostNotification(const FText & InMessage)
```

AST · строки 637–648

```
639 Вызывает ClearNotification()
641 Записывает в ActiveToolMessage значение InMessage
643 Если (ModeUILayer.IsValid())
645   Объявляет — const FName StatusBarName = ModeUILayer.Pin()->GetStatusBarName();
646   Записывает в ActiveToolMessageHandle значение GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PushStatusBarMessage(StatusBarName, ActiveToolMessage)
```

<a id="sym-97856"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ClearNotification

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 651 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ClearNotification()
```

AST · строки 651–661

```
653 Записывает в ActiveToolMessage значение FText::GetEmpty()
655 Если (ModeUILayer.IsValid())
657   Объявляет — const FName StatusBarName = ModeUILayer.Pin()->GetStatusBarName();
658   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PopStatusBarMessage(StatusBarName, ActiveToolMessageHandle)
660 Вызывает ActiveToolMessageHandle.Reset()
```

<a id="sym-97857"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::PostWarning

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 664 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::PostWarning(const FText & Message)
```

AST · строки 664–668

```
666 Вызывает ToolWarningArea->SetText(Message)
667 Вызывает ToolWarningArea->SetVisibility(EVisibility::Visible)
```

<a id="sym-97858"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ClearWarning

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 671 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ClearWarning()
```

AST · строки 671–675

```
673 Вызывает ToolWarningArea->SetText(FText())
674 Вызывает ToolWarningArea->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-97859"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::OnEditorModeInitialized

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 677 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::OnEditorModeInitialized()
```

AST · строки 677–739

```
679 Объявляет — USkeletalMesh* SkeletalMesh = EditorMode->GetSkeletalMesh();
681 Объявляет — constexpr bool bSkipAutoGenerated= true;
682 Записывает в AssetAvailableLODs значение UE::ToolTarget::GetAvailableLODs(SkeletalMesh, bSkipAutoGenerated)
683 Вызывает ensure(!AssetAvailableLODs.IsEmpty())
684 Если (AssetAvailableLODs.IsEmpty())
686   Вызывает AssetAvailableLODs.Add(EMeshLODIdentifier::LOD0)
689 Перебор — for (EMeshLODIdentifier LOD : AssetAvailableLODs)
691   Объявляет — int32 LODIndex = static_cast<int32>(LOD);
692   Объявляет — FString LODName = TEXT("LOD") + FString::FromInt(LODIndex);
693   Вызывает AssetLODModes.Add(MakeShared<FString>(LODName))
696 Вызывает AssetLODMode->SetSelectedItem(AssetLODModes[0])
699 Операция — SAssignNew(DynamicMeshSkeletonWidget, SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(DynamicMeshSkeletonTree, SReferenceSkeletonTree) .Modifier(EditorMode->GetSkeletonReader()) ]
708 Вызывает SAssignNew(ToolSkeletonTreeHost, SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder"))
713 Если (ensure(ModeUILayer.IsValid()))
715   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
716   Объявляет — TSharedPtr<FTabManager> TabManager = ModeUILayerPtr->GetTabManager();
719   Объявляет — const FName& SkeletonTreeId = FPersonaTabs::SkeletonTreeViewID;
720   Объявляет — TSharedPtr<SDockTab> SkeletonTab = TabManager->FindExistingLiveTab(SkeletonTreeId);
721   Если (!SkeletonTab.IsValid())
723     Записывает в SkeletonTab значение TabManager->TryInvokeTab(SkeletonTreeId)
725   Записывает в DefaultSkeletonWidget значение SkeletonTab->GetContent()
729 Объявляет — const TSharedRef<FUICommandList>& CommandList = EditorMode->GetEditor()->GetToolkitCommands();
730 Записывает в DefaultResetBoneTransformsAction значение *(CommandList->GetActionForCommand(EditorMode->GetEditor()->GetResetBoneTransformsCommand()))
731 Записывает в DefaultResetAllBoneTransformsAction значение *(CommandList->GetActionForCommand(EditorMode->GetEditor()->GetResetAllBonesTransformsCommand()))
735 Вызывает SAssignNew(MorphTargetManager, SMorphTargetManager) .DataSource(EditorMode.Get())
737 Вызывает MorphTargetManagerWidget->SetContent(MorphTargetManager.ToSharedRef())
```

<a id="sym-97860"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::UpdateSelectionColors

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 741 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::UpdateSelectionColors(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent) const
```

AST · строки 741–748

```
743 Если (EditorMode->GetSelectionManager())
745   Объявляет — const UModelingToolsModeCustomizationSettings* UISettings = GetMutableDefault<UModelingToolsModeCustomizationSettings>();
746   Вызывает EditorMode->GetSelectionManager()->SetSelectionColors(UISettings->UnselectedColor, UISettings->HoverOverSelectedColor, UISettings->HoverOverUnselectedColor, UISettings->GeometrySelectedColor, UISettings->GeometrySoftSelectedColor)
```

<a id="sym-97861"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ShowDynamicMeshSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 750 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ShowDynamicMeshSkeletonTree()
```

AST · строки 750–778

```
752 Если (ModeUILayer.IsValid())
754   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
755   Объявляет — TSharedPtr<FTabManager> TabManager = ModeUILayerPtr->GetTabManager();
757   Объявляет — const FName& SkeletonTreeId = FPersonaTabs::SkeletonTreeViewID;
758   Объявляет — TSharedPtr<SDockTab> SkeletonTab = TabManager->FindExistingLiveTab(SkeletonTreeId);
759   Если (!SkeletonTab.IsValid())
761     Записывает в SkeletonTab значение TabManager->TryInvokeTab(SkeletonTreeId)
764   Вызывает SkeletonTab->SetContent(DynamicMeshSkeletonWidget.ToSharedRef())
767   Вызывает DynamicMeshSkeletonTreeNotifierBindScope.Reset( new FSkeletalMeshNotifierBindScope( EditorMode->GetModeBinding()->GetNotifier(), DynamicMeshSkeletonTree->GetNotifier()))
772   Объявляет — TArray<FName> SelectedBones = EditorMode->GetSelectedBones();
773   Вызывает DynamicMeshSkeletonTree->GetNotifier()->HandleNotification({}, ESkeletalMeshNotifyType::HierarchyChanged)
774   Вызывает DynamicMeshSkeletonTree->GetNotifier()->HandleNotification(SelectedBones, ESkeletalMeshNotifyType::BonesSelected)
776   Записывает в SkeletonTreeTabState значение ESkeletonTabState::DisplayDynamicMeshSkeletonTree
```

<a id="sym-97862"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ShowSkeletalMeshSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 780 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ShowSkeletalMeshSkeletonTree()
```

AST · строки 780–801

```
782 Если (ModeUILayer.IsValid())
784   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
785   Объявляет — TSharedPtr<FTabManager> TabManager = ModeUILayerPtr->GetTabManager();
787   Объявляет — const FName& SkeletonTreeViewID = FPersonaTabs::SkeletonTreeViewID;
788   Объявляет — TSharedPtr<SDockTab> SkeletonTab = TabManager->FindExistingLiveTab(SkeletonTreeViewID);
789   Если (!SkeletonTab.IsValid())
791     Записывает в SkeletonTab значение TabManager->TryInvokeTab(SkeletonTreeViewID)
794   Вызывает SkeletonTab->SetContent(DefaultSkeletonWidget.ToSharedRef())
796   Вызывает DynamicMeshSkeletonTreeNotifierBindScope.Reset()
797   Вызывает DynamicMeshSkeletonTree->GetNotifier()->HandleNotification({}, ESkeletalMeshNotifyType::BonesSelected)
799   Записывает в SkeletonTreeTabState значение ESkeletonTabState::DisplayDefaultSkeletalMeshSkeletonTree
```

<a id="sym-97863"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ShowToolSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 803 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ShowToolSkeletonTree()
```

AST · строки 803–821

```
805 Если (ModeUILayer.IsValid())
807   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
808   Объявляет — TSharedPtr<FTabManager> TabManager = ModeUILayerPtr->GetTabManager();
810   Объявляет — const FName& SkeletonTreeViewID = FPersonaTabs::SkeletonTreeViewID;
811   Объявляет — TSharedPtr<SDockTab> SkeletonTab = TabManager->FindExistingLiveTab(SkeletonTreeViewID);
812   Если (!SkeletonTab.IsValid())
814     Записывает в SkeletonTab значение TabManager->TryInvokeTab(SkeletonTreeViewID)
817   Вызывает SkeletonTab->SetContent(ToolSkeletonTreeHost.ToSharedRef())
819   Записывает в SkeletonTreeTabState значение ESkeletonTabState::DisplayToolSkeletonTree
```

<a id="sym-97864"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::RefreshDynamicMeshSkeletonTreeIfNeeded

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 823 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::RefreshDynamicMeshSkeletonTreeIfNeeded()
```

AST · строки 823–830

```
825 Если (SkeletonTreeTabState == ESkeletonTabState::DisplayDynamicMeshSkeletonTree)
827   Вызывает DynamicMeshSkeletonTree->GetNotifier()->HandleNotification({}, ESkeletalMeshNotifyType::HierarchyChanged)
828   Вызывает DynamicMeshSkeletonTree->GetNotifier()->HandleNotification(EditorMode->GetSelectedBones(), ESkeletalMeshNotifyType::BonesSelected)
```

<a id="sym-97865"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::EnableDynamicMeshSkeletonCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 832 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::EnableDynamicMeshSkeletonCommands()
```

AST · строки 832–849

```
834 Объявляет — const TSharedPtr<ISkeletalMeshEditor> Editor = EditorMode.IsValid() ? EditorMode->GetEditor() : nullptr;
835 Если (!Editor.IsValid())
837   Завершает вызов без значения
840 Объявляет — const TSharedRef<FUICommandList>& CommandList = Editor->GetToolkitCommands();
843 Объявляет — static constexpr bool bSelectedOnly = true;
844 Вызывает CommandList->MapAction(Editor->GetResetBoneTransformsCommand(), FExecuteAction::CreateSP(this, &FSkeletalMeshModelingToolsEditorModeToolkit::ResetDynamicMeshBoneTransforms, bSelectedOnly))
847 Вызывает CommandList->MapAction(Editor->GetResetAllBonesTransformsCommand(), FExecuteAction::CreateSP(this, &FSkeletalMeshModelingToolsEditorModeToolkit::ResetDynamicMeshBoneTransforms, !bSelectedOnly))
```

<a id="sym-97866"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::EnableSkeletalMeshSkeletonCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 851 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::EnableSkeletalMeshSkeletonCommands()
```

AST · строки 851–865

```
853 Объявляет — const TSharedPtr<ISkeletalMeshEditor> Editor = EditorMode.IsValid() ? EditorMode->GetEditor() : nullptr;
854 Если (!Editor.IsValid())
856   Завершает вызов без значения
860 Объявляет — const TSharedRef<FUICommandList>& CommandList = Editor->GetToolkitCommands();
863 Вызывает CommandList->MapAction(Editor->GetResetBoneTransformsCommand(), DefaultResetBoneTransformsAction)
864 Вызывает CommandList->MapAction(Editor->GetResetAllBonesTransformsCommand(), DefaultResetAllBoneTransformsAction)
```

<a id="sym-97867"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::DisableEditingCacheSkeletonCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 867 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::DisableEditingCacheSkeletonCommands()
```

AST · строки 867–881

```
869 Объявляет — const TSharedPtr<ISkeletalMeshEditor> Editor = EditorMode.IsValid() ? EditorMode->GetEditor() : nullptr;
870 Если (!Editor.IsValid())
872   Завершает вызов без значения
876 Объявляет — const TSharedRef<FUICommandList>& CommandList = Editor->GetToolkitCommands();
879 Вызывает CommandList->UnmapAction(Editor->GetResetBoneTransformsCommand())
880 Вызывает CommandList->UnmapAction(Editor->GetResetAllBonesTransformsCommand())
```

<a id="sym-97868"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::BindToolSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 883 · function

```
bool FSkeletalMeshModelingToolsEditorModeToolkit::BindToolSkeletonTree(ISkeletalMeshEditingInterface * InEditingInterface)
```

AST · строки 883–895

```
885 Объявляет — TSharedPtr<SWidget> ToolSkeletonTree = InEditingInterface->GetCustomSkeletonTreeWidget(EditorMode->GetModeBinding());
887 Если (!ToolSkeletonTree.IsValid())
889   Возвращает false
892 Вызывает ToolSkeletonTreeHost->SetContent(ToolSkeletonTree.ToSharedRef())
894 Возвращает true
```

<a id="sym-97869"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::UnbindToolSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 897 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::UnbindToolSkeletonTree()
```

Передаёт управление ToolSkeletonTreeHost->SetContent с аргументами SNullWidget::NullWidget. Сам вызов записан как отдельная инструкция.

AST · строки 897–900

```
899 Вызывает ToolSkeletonTreeHost->SetContent(SNullWidget::NullWidget)
```

<a id="sym-97870"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeFooterWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 902 · function

```
TSharedPtr<SWidget> FSkeletalMeshModelingToolsEditorModeToolkit::MakeFooterWidget()
```

AST · строки 902–1018

```
906 Записывает в AssetLODMode значение SNew(STextComboBox) .OptionsSource(&AssetLODModes) .IsEnabled(this, &FSkeletalMeshModelingToolsEditorModeToolkit::CanChangeAssetEditingSettings) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> String, ESelectInfo::Type) { int32 Index = AssetLODModes.IndexOfByKey(String); check(AssetAvailableLODs.Num() == AssetLODModes.Num()); EMeshLODIdentifier NewSelectedLOD = AssetAvailableLODs[Index]; if (EditorMode.IsValid()) { EditorMode->SetEditingLOD(NewSelectedLOD); } })
921 Записывает в AssetLODModeLabel значение SNew(STextBlock) .Text(LOCTEXT("ActiveLODLabel", "Editing LOD")) .ToolTipText(LOCTEXT("ActiveLODLabelToolTip", "Select the LOD to be used when editing an existing mesh."))
930 Объявляет — const TSharedPtr<SVerticalBox> Content = SNew(SVerticalBox) + SVerticalBox::Slot().HAlign(HAlign_Fill) .Padding(0, 8, 0, 4) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().Padding(0).HAlign(HAlign_Left).VAlign(VAlign_Center).FillWidth(2.f) [ AssetLODModeLabel->AsShared() ] + SHorizontalBox::Slot().Padding(0).HAlign(HAlign_Fill).Padding(0).FillWidth(4.f) [ AssetLODMode->AsShared() ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HeightOverride(50.f) .HAlign(HAlign_Fill) .Padding(0, 10, 5,10) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .ToolTipText(LOCTEXT("DiscardButtonToolTip", "Discard Pending Changes")) .ForegroundColor(FLinearColor::White) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled(this, &FSkeletalMeshModelingToolsEditorModeToolkit::IsDiscardButtonEnabled) .OnClicked(this, &FSkeletalMeshModelingToolsEditorModeToolkit::OnDiscardButtonPressed) [ SNew( SImage ) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SBox) .HeightOverride(50.f) .HAlign(HAlign_Fill) .Padding(5, 10, 0, 10) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), FName("FlatButton.Success")) .ForegroundColor(FLinearColor::White) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled(this, &FSkeletalMeshModelingToolsEditorModeToolkit::IsApplyButtonEnabled) .OnClicked(this, &FSkeletalMeshModelingToolsEditorModeToolkit::OnApplyButtonPressed) [ SNew(STextBlock) .Text(this, &FSkeletalMeshModelingToolsEditorModeToolkit::GetApplyButtonText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] ] ];
998 Записывает в AssetConfigPanel значение SNew(SExpandableArea) .HeaderPadding(FMargin(0.f)) .Padding(FMargin(8.f)) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .AreaTitleFont(FAppStyle::Get().GetFontStyle("EditorModesPanel.CategoryFontStyle")) .BodyContent() [ Content->AsShared() ] .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().HAlign(HAlign_Left).VAlign(VAlign_Center).FillWidth(2.f) [ SNew(STextBlock) .Text(LOCTEXT("SkeletalMeshModelingToolFooterHeader", "Asset Editing Settings")) ] ]
1017 Возвращает AssetConfigPanel
```

<a id="sym-97871"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeFooterWidget::__anon13e37c561302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 910 · function

```
FSkeletalMeshModelingToolsEditorModeToolkit::MakeFooterWidget::__anon13e37c561302(TSharedPtr<FString> String, ESelectInfo::Type)
```

Лямбда AST · строки 910–919

```
909 Захват лямбды — [this]
911 Объявляет — int32 Index = AssetLODModes.IndexOfByKey(String);
912 Вызывает check(AssetAvailableLODs.Num() == AssetLODModes.Num())
913 Объявляет — EMeshLODIdentifier NewSelectedLOD = AssetAvailableLODs[Index];
915 Если (EditorMode.IsValid())
917   Вызывает EditorMode->SetEditingLOD(NewSelectedLOD)
```

<a id="sym-97872"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::IsApplyButtonEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 1020 · function

```
bool FSkeletalMeshModelingToolsEditorModeToolkit::IsApplyButtonEnabled() const
```

AST · строки 1020–1023

```
1022 Возвращает CanChangeAssetEditingSettings() && EditorMode->HasUnappliedChanges()
```

<a id="sym-97873"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::OnApplyButtonPressed

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 1025 · function

```
FReply FSkeletalMeshModelingToolsEditorModeToolkit::OnApplyButtonPressed()
```

AST · строки 1025–1031

```
1027 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyChangesToAsset","Apply Changes To Skeletal Mesh"));
1028 Вызывает EditorMode->ApplyChanges()
1030 Возвращает FReply::Handled()
```

<a id="sym-97874"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetApplyButtonText

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 1033 · function

```
FText FSkeletalMeshModelingToolsEditorModeToolkit::GetApplyButtonText() const
```

AST · строки 1033–1042

```
1035 Объявляет — int32 ChangeCount = EditorMode->GetCurrentEditingCache() ? EditorMode->GetCurrentEditingCache()->GetEditingMeshComponent()->GetChangeCount() : 0;
1036 Если (ChangeCount == 0)
1038   Возвращает FText::Format(LOCTEXT("ApplyButtonZeroChangeText", "No Pending Changes"), FText::AsNumber(ChangeCount))
1041 Возвращает FText::Format(LOCTEXT("ApplyButtonChangeText", "Apply {0} {0}|plural(one=Change, other=Changes)"), FText::AsNumber(ChangeCount))
```

<a id="sym-97875"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::IsDiscardButtonEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 1044 · function

```
bool FSkeletalMeshModelingToolsEditorModeToolkit::IsDiscardButtonEnabled() const
```

Возвращает результат IsApplyButtonEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1044–1047

```
1046 Возвращает IsApplyButtonEnabled()
```

<a id="sym-97876"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::OnDiscardButtonPressed

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 1049 · function

```
FReply FSkeletalMeshModelingToolsEditorModeToolkit::OnDiscardButtonPressed()
```

AST · строки 1049–1054

```
1051 Объявляет — FScopedTransaction Transaction(LOCTEXT("DiscardChanges","Discard Changes"));
1052 Вызывает EditorMode->DiscardChanges()
1053 Возвращает FReply::Handled()
```

<a id="sym-97877"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::CanChangeAssetEditingSettings

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 1056 · function

```
bool FSkeletalMeshModelingToolsEditorModeToolkit::CanChangeAssetEditingSettings() const
```

AST · строки 1056–1059

```
1058 Возвращает !GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->HasAnyActiveTool()
```

<a id="sym-97878"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::UpdateActiveToolProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.cpp, строка 1061 · function

```
void FSkeletalMeshModelingToolsEditorModeToolkit::UpdateActiveToolProperties(UInteractiveTool * Tool)
```

AST · строки 1061–1070

```
1063 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left);
1064 Если (CurTool == nullptr)
1066   Завершает вызов без значения
1069 Вызывает ModeDetailsView->SetObjects(CurTool->GetToolProperties(true))
```

<a id="sym-97879"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 27 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0098.md#sym-97822)

Комментарий исходника

```
IToolkit overrides
```

<a id="sym-97880"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetToolkitFName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 28 · prototype

```
FName FSkeletalMeshModelingToolsEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97823)

<a id="sym-97881"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetBaseToolkitName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 29 · prototype

```
FText FSkeletalMeshModelingToolsEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97824)

<a id="sym-97882"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetInlineContent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 30 · function

```
TSharedPtr<SWidget> FSkeletalMeshModelingToolsEditorModeToolkit::GetInlineContent() const
```

AST · строки 30–30

```
30 Возвращает ToolkitWidget
```

<a id="sym-97883"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::OnToolStarted

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 33 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0098.md#sym-97825)

Комментарий исходника

```
FModeToolkit overrides
```

<a id="sym-97884"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::OnToolEnded

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 34 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0098.md#sym-97826)

<a id="sym-97885"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetActiveToolDisplayName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 35 · prototype

```
FText FSkeletalMeshModelingToolsEditorModeToolkit::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97827)

<a id="sym-97886"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetActiveToolMessage

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 36 · prototype

```
FText FSkeletalMeshModelingToolsEditorModeToolkit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97828)

<a id="sym-97887"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::InvokeUI

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 37 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::InvokeUI()
```

[Разбор связанной реализации](symbols-0098.md#sym-97829)

<a id="sym-97888"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ShutdownUI

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 38 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ShutdownUI()
```

[Разбор связанной реализации](symbols-0098.md#sym-97830)

<a id="sym-97889"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetSelectedBonesForDynamicMeshSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 40 · prototype

```
TArray<FName> FSkeletalMeshModelingToolsEditorModeToolkit::GetSelectedBonesForDynamicMeshSkeleton()
```

[Разбор связанной реализации](symbols-0098.md#sym-97831)

<a id="sym-97890"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ResetDynamicMeshBoneTransforms

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 41 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ResetDynamicMeshBoneTransforms(bool bSelectedOnly)
```

[Разбор связанной реализации](symbols-0098.md#sym-97832)

<a id="sym-97891"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ShowDynamicMeshSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 42 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ShowDynamicMeshSkeletonTree()
```

[Разбор связанной реализации](symbols-0098.md#sym-97861)

<a id="sym-97892"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ShowSkeletalMeshSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 43 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ShowSkeletalMeshSkeletonTree()
```

[Разбор связанной реализации](symbols-0098.md#sym-97862)

<a id="sym-97893"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ShowToolSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 44 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ShowToolSkeletonTree()
```

[Разбор связанной реализации](symbols-0098.md#sym-97863)

<a id="sym-97894"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::EnableDynamicMeshSkeletonCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 46 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::EnableDynamicMeshSkeletonCommands()
```

[Разбор связанной реализации](symbols-0098.md#sym-97865)

<a id="sym-97895"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::EnableSkeletalMeshSkeletonCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 47 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::EnableSkeletalMeshSkeletonCommands()
```

[Разбор связанной реализации](symbols-0098.md#sym-97866)

<a id="sym-97896"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::DisableEditingCacheSkeletonCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 49 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::DisableEditingCacheSkeletonCommands()
```

[Разбор связанной реализации](symbols-0098.md#sym-97867)

Комментарий исходника

```
When tool has its own skeleton, the editing cache skeleton is hidden and shouldn't receive commands like reset bone transforms
```

<a id="sym-97897"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::BindToolSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 51 · prototype

```
bool FSkeletalMeshModelingToolsEditorModeToolkit::BindToolSkeletonTree(ISkeletalMeshEditingInterface * InTool)
```

[Разбор связанной реализации](symbols-0098.md#sym-97868)

<a id="sym-97898"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::UnbindToolSkeletonTree

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 52 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::UnbindToolSkeletonTree()
```

[Разбор связанной реализации](symbols-0098.md#sym-97869)

<a id="sym-97899"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::RefreshDynamicMeshSkeletonTreeIfNeeded

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 54 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::RefreshDynamicMeshSkeletonTreeIfNeeded()
```

[Разбор связанной реализации](symbols-0098.md#sym-97864)

<a id="sym-97900"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::SetupCommands

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 56 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::SetupCommands()
```

[Разбор связанной реализации](symbols-0098.md#sym-97852)

<a id="sym-97901"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::PostNotification

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 58 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::PostNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-0098.md#sym-97855)

<a id="sym-97902"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ClearNotification

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 59 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ClearNotification()
```

[Разбор связанной реализации](symbols-0098.md#sym-97856)

<a id="sym-97903"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::PostWarning

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 61 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::PostWarning(const FText & Message)
```

[Разбор связанной реализации](symbols-0098.md#sym-97857)

<a id="sym-97904"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::ClearWarning

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 62 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::ClearWarning()
```

[Разбор связанной реализации](symbols-0098.md#sym-97858)

<a id="sym-97905"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::OnEditorModeInitialized

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 65 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::OnEditorModeInitialized()
```

[Разбор связанной реализации](symbols-0098.md#sym-97859)

<a id="sym-97906"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::UpdateSelectionColors

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 66 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::UpdateSelectionColors(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97860)

<a id="sym-97907"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeFooterWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 68 · prototype

```
TSharedPtr<SWidget> FSkeletalMeshModelingToolsEditorModeToolkit::MakeFooterWidget()
```

[Разбор связанной реализации](symbols-0098.md#sym-97870)

<a id="sym-97908"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::IsApplyButtonEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 69 · prototype

```
bool FSkeletalMeshModelingToolsEditorModeToolkit::IsApplyButtonEnabled() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97872)

<a id="sym-97909"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::OnApplyButtonPressed

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 70 · prototype

```
FReply FSkeletalMeshModelingToolsEditorModeToolkit::OnApplyButtonPressed()
```

[Разбор связанной реализации](symbols-0098.md#sym-97873)

<a id="sym-97910"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::GetApplyButtonText

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 71 · prototype

```
FText FSkeletalMeshModelingToolsEditorModeToolkit::GetApplyButtonText() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97874)

<a id="sym-97911"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::IsDiscardButtonEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 72 · prototype

```
bool FSkeletalMeshModelingToolsEditorModeToolkit::IsDiscardButtonEnabled() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97875)

<a id="sym-97912"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::OnDiscardButtonPressed

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 73 · prototype

```
FReply FSkeletalMeshModelingToolsEditorModeToolkit::OnDiscardButtonPressed()
```

[Разбор связанной реализации](symbols-0098.md#sym-97876)

<a id="sym-97913"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::CanChangeAssetEditingSettings

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 74 · prototype

```
bool FSkeletalMeshModelingToolsEditorModeToolkit::CanChangeAssetEditingSettings() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97877)

<a id="sym-97914"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::UpdateActiveToolProperties

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 76 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::UpdateActiveToolProperties(UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0098.md#sym-97878)

<a id="sym-97915"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::RegisterPalettes

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 78 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::RegisterPalettes()
```

[Разбор связанной реализации](symbols-0098.md#sym-97833)

<a id="sym-97916"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::RegisterExtensionsPalettes

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 79 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::RegisterExtensionsPalettes() const
```

[Разбор связанной реализации](symbols-0098.md#sym-97835)

<a id="sym-97917"></a>

## FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsEditorModeToolkit.h, строка 82 · prototype

```
void FSkeletalMeshModelingToolsEditorModeToolkit::MakeToolAcceptCancelWidget()
```

[Разбор связанной реализации](symbols-0098.md#sym-97836)

<a id="sym-97918"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 20 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogSkeletalMeshModelingToolsMeshConverter,Log,All)
```

Границы Ctags · строки 20–46

```
26 Объявляет — FNotificationInfo Notification(InMessage);
27 Записывает в Notification.bUseSuccessFailIcons значение true
28 Записывает в Notification.FadeOutDuration значение 5.0f
30 Объявляет — SNotificationItem::ECompletionState State = SNotificationItem::CS_Success;
32 Выбор ветви — switch(InMessageType)
34   Ветка ELogVerbosity::Warning
35     Вызывает UE_LOGF(LogSkeletalMeshModelingToolsMeshConverter, Warning, "%ls", InLogMessage ? *InLogMessage->ToString() : *InMessage.ToString())
36     Выходит из ближайшего цикла или switch — break;
37   Ветка ELogVerbosity::Error
38     Записывает в State значение SNotificationItem::CS_Fail
39     Вызывает UE_LOGF(LogSkeletalMeshModelingToolsMeshConverter, Error, "%ls", InLogMessage ? *InLogMessage->ToString() : *InMessage.ToString())
40     Выходит из ближайшего цикла или switch — break;
41   Ветка default
42     Вызывает checkNoEntry()
45 Вызывает FSlateNotificationManager::Get().AddNotification(Notification)->SetCompletionState(State)
```

<a id="sym-97919"></a>

## USkeletonFromStaticMeshFactory::USkeletonFromStaticMeshFactory

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 50 · function

```
USkeletonFromStaticMeshFactory::USkeletonFromStaticMeshFactory(const FObjectInitializer & InObjectInitializer)
```

AST · строки 50–58

```
52 Инициализирует — : Super(InObjectInitializer)
55 Записывает в SupportedClass значение USkeleton::StaticClass()
56 Записывает в bCreateNew значение true
57 Записывает в bEditAfterNew значение false
```

<a id="sym-97920"></a>

## USkeletonFromStaticMeshFactory::FactoryCreateNew

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 61 · function

```
UObject * USkeletonFromStaticMeshFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST с фрагментами · строки 61–99

```
70 Объявляет — USkeleton* Skeleton = NewObject<USkeleton>(InParent, InName, InFlags);
72 Объявляет — FVector WantedRootPosition;
73 Выбор ветви — switch(PositionReference)
75   Ветка ERootBonePositionReference::Absolute
76     Записывает в WantedRootPosition значение RootPosition
77     Выходит из ближайшего цикла или switch — break;
79   Ветка ERootBonePositionReference::Relative
81     Объявляет — const FBox Bounds = StaticMesh->GetBoundingBox();
82     Записывает в WantedRootPosition значение Bounds.Min + (Bounds.Max - Bounds.Min) * RootPosition
84     Выходит из ближайшего цикла или switch — break;
86   Ветка default
87     Вызывает checkNoEntry()
91 Объявляет — const TCHAR* RootBoneName = TEXT("Root");
92 Объявляет — FTransform RootTransform(FTransform::Identity);
93 Вызывает RootTransform.SetTranslation(WantedRootPosition)
95 Объявляет — FReferenceSkeletonModifier Modifier(Skeleton);
96 Вызывает Modifier.Add(FMeshBoneInfo(RootBoneName, RootBoneName, INDEX_NONE), RootTransform)
98 Возвращает Skeleton
```

<a id="sym-97921"></a>

## USkeletalMeshFromStaticMeshFactory::USkeletalMeshFromStaticMeshFactory

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 102 · function

```
USkeletalMeshFromStaticMeshFactory::USkeletalMeshFromStaticMeshFactory(const FObjectInitializer & InObjectInitializer)
```

AST · строки 102–110

```
104 Инициализирует — : Super(InObjectInitializer)
107 Записывает в SupportedClass значение USkeletalMesh::StaticClass()
108 Записывает в bCreateNew значение true
109 Записывает в bEditAfterNew значение true
```

<a id="sym-97922"></a>

## USkeletalMeshFromStaticMeshFactory::FactoryCreateNew

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 113 · function

```
UObject * USkeletalMeshFromStaticMeshFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 113–139

```
122 Объявляет — USkeletalMesh* SkeletalMesh = NewObject<USkeletalMesh>(InParent, InName, InFlags);
124 Если (!FStaticToSkeletalMeshConverter::InitializeSkeletalMeshFromStaticMesh(SkeletalMesh, StaticMesh, ReferenceSkeleton, BindBoneName))
126   Возвращает nullptr
131 Вызывает SkeletalMesh->SetSkeleton(Skeleton)
132 Вызывает Skeleton->MergeAllBonesToBoneTree(SkeletalMesh)
133 Если (!Skeleton->GetPreviewMesh())
135   Вызывает Skeleton->SetPreviewMesh(SkeletalMesh)
138 Возвращает SkeletalMesh
```

<a id="sym-97923"></a>

## UStaticMeshToSkeletalMeshConvertOptions::GetSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 142 · function

```
USkeleton * UStaticMeshToSkeletalMeshConvertOptions::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

AST · строки 142–161

```
148 Выбор ветви — switch (SkeletonImportOption)
150   Ветка default
151   Ветка EReferenceSkeletonImportOption::CreateNew
152     Возвращает nullptr
153   Ветка EReferenceSkeletonImportOption::UseExistingSkeleton
154     Возвращает Cast<USkeleton>(Skeleton.ResolveObject())
155   Ветка EReferenceSkeletonImportOption::UseExistingSkeletalMesh
157     Объявляет — USkeletalMesh* SkeletalMeshPtr = Cast<USkeletalMesh>(SkeletalMesh.ResolveObject());
158     Возвращает SkeletalMeshPtr ? SkeletalMeshPtr->GetSkeleton() : nullptr
```

<a id="sym-97924"></a>

## UStaticMeshToSkeletalMeshConvertOptions::PostEditChangeProperty

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 164 · function

```
void UStaticMeshToSkeletalMeshConvertOptions::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 164–197

```
166 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
168 Если (PropertyChangedEvent.Property)
170   Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
171   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UStaticMeshToSkeletalMeshConvertOptions, SkeletonImportOption) || PropertyName == GET_MEMBER_NAME_CHECKED(UStaticMeshToSkeletalMeshConvertOptions, Skeleton) || PropertyName == GET_MEMBER_NAME_CHECKED(UStaticMeshToSkeletalMeshConvertOptions, SkeletalMesh))
176     Если (!BindingBoneName.BoneName.IsNone())
178       Объявляет — const FReferenceSkeleton* RefSkeleton = nullptr;
179       Если (SkeletonImportOption == EReferenceSkeletonImportOption::UseExistingSkeleton)
181         Объявляет — const USkeleton* SkeletonPtr = Cast<USkeleton>(Skeleton.ResolveObject());
182         Записывает в RefSkeleton значение SkeletonPtr ? &SkeletonPtr->GetReferenceSkeleton() : nullptr
184       Иначе
184         Если (SkeletonImportOption == EReferenceSkeletonImportOption::UseExistingSkeletalMesh)
186           Объявляет — const USkeletalMesh* SkeletalMeshPtr = Cast<USkeletalMesh>(SkeletalMesh.ResolveObject());
187           Записывает в RefSkeleton значение SkeletalMeshPtr ? &SkeletalMeshPtr->GetRefSkeleton() : nullptr
190       Если (RefSkeleton && RefSkeleton->FindBoneIndex(BindingBoneName.BoneName) == INDEX_NONE)
192         Вызывает BindingBoneName.Reset()
```

<a id="sym-97925"></a>

## CreateAssetName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 199 · function

```
void CreateAssetName(const UPackage * InTemplatePackageName,const FString & InTargetPackagePath,const FString & InPrefixToRemove,const FString & InPrefixToAdd,const FString & InSuffixToAdd,FString & OutNewAssetName,FString & OutNewPackageName)
```

AST · строки 199–219

```
209 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
211 Объявляет — FString TemplatePackageName = InTemplatePackageName->GetName();
212 Объявляет — FString TemplateAssetName = FPackageName::GetLongPackageAssetName(TemplatePackageName);
213 Вызывает TemplateAssetName.RemoveFromStart(InPrefixToRemove)
214 Вызывает TemplateAssetName.InsertAt(0, InPrefixToAdd)
216 Записывает в TemplatePackageName значение InTargetPackagePath + TEXT("/") + TemplateAssetName
218 Вызывает AssetTools.CreateUniqueAssetName(TemplatePackageName, InSuffixToAdd, OutNewPackageName, OutNewAssetName)
```

<a id="sym-97926"></a>

## ConvertSingleMeshToSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 221 · function

```
bool ConvertSingleMeshToSkeletalMesh(const UStaticMeshToSkeletalMeshConvertOptions * InOptions,UStaticMesh * InStaticMesh,TArray<UObject * > & OutObjectsAdded)
```

AST · строки 221–322

```
227 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
228 Объявляет — FReferenceSkeleton ReferenceSkeleton;
229 Объявляет — USkeleton* Skeleton = nullptr;
230 Объявляет — FName BindBoneName;
232 Выбор ветви — switch(InOptions->SkeletonImportOption)
234   Ветка EReferenceSkeletonImportOption::CreateNew
236     Объявляет — FString SkeletonName;
237     Объявляет — FString SkeletonPackageName;
239     Вызывает CreateAssetName(InStaticMesh->GetPackage(), InOptions->DestinationPath.Path, InOptions->PrefixToRemove, InOptions->SkeletonPrefixToAdd, InOptions->SkeletonSuffixToAdd, SkeletonName, SkeletonPackageName)
241     Объявляет — USkeletonFromStaticMeshFactory* SkeletonFactory = NewObject<USkeletonFromStaticMeshFactory>();
242     Записывает в SkeletonFactory->StaticMesh значение InStaticMesh
244     Выбор ветви — switch(InOptions->RootBonePlacement)
246       Ветка ERootBonePlacementOptions::BottomCenter
247         Записывает в SkeletonFactory->RootPosition значение FVector(0.5, 0.5, 0.0)
248         Записывает в SkeletonFactory->PositionReference значение ERootBonePositionReference::Relative
249         Выходит из ближайшего цикла или switch — break;
250       Ветка ERootBonePlacementOptions::Center
251         Записывает в SkeletonFactory->RootPosition значение FVector(0.5, 0.5, 0.5)
252         Записывает в SkeletonFactory->PositionReference значение ERootBonePositionReference::Relative
253         Выходит из ближайшего цикла или switch — break;
254       Ветка ERootBonePlacementOptions::Origin
255         Записывает в SkeletonFactory->RootPosition значение FVector(0.0, 0.0, 0.0)
256         Записывает в SkeletonFactory->PositionReference значение ERootBonePositionReference::Absolute
257         Выходит из ближайшего цикла или switch — break;
260     Записывает в Skeleton значение Cast<USkeleton>(AssetTools.CreateAsset(SkeletonName, FPackageName::GetLongPackagePath(SkeletonPackageName), USkeleton::StaticClass(), SkeletonFactory))
261     Если (!Skeleton)
263       Возвращает false
265     Записывает в ReferenceSkeleton значение Skeleton->GetReferenceSkeleton()
267     Вызывает OutObjectsAdded.Add(Skeleton)
269     Выходит из ближайшего цикла или switch — break;
271   Ветка EReferenceSkeletonImportOption::UseExistingSkeleton
273     Записывает в Skeleton значение Cast<USkeleton>(InOptions->Skeleton.ResolveObject())
274     Если (!Skeleton)
276       Вызывает UE_LOGF(LogSkeletalMeshModelingToolsMeshConverter, Error, "No valid skeleton given as a reference. Aborting conversion.")
277       Возвращает false
279     Записывает в ReferenceSkeleton значение Skeleton->GetReferenceSkeleton()
280     Записывает в BindBoneName значение InOptions->BindingBoneName.BoneName
282     Выходит из ближайшего цикла или switch — break;
283   Ветка EReferenceSkeletonImportOption::UseExistingSkeletalMesh
285     Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InOptions->SkeletalMesh.ResolveObject());
286     Если (!SkeletalMesh)
288       Вызывает UE_LOGF(LogSkeletalMeshModelingToolsMeshConverter, Error, "No valid skeletal mesh given as reference. Aborting conversion.")
289       Возвращает false
291     Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
292     Записывает в ReferenceSkeleton значение SkeletalMesh->GetRefSkeleton()
293     Записывает в BindBoneName значение InOptions->BindingBoneName.BoneName
295     Выходит из ближайшего цикла или switch — break;
298 Объявляет — USkeletalMesh *SkeletalMesh = nullptr;
299 Если (ensure(Skeleton) && ensure(ReferenceSkeleton.GetNum() != 0))
301   Объявляет — FString SkeletalMeshName;
302   Объявляет — FString SkeletalMeshPackageName;
304   Вызывает CreateAssetName(InStaticMesh->GetPackage(), InOptions->DestinationPath.Path, InOptions->PrefixToRemove, InOptions->SkeletalMeshPrefixToAdd, InOptions->SkeletalMeshSuffixToAdd, SkeletalMeshName, SkeletalMeshPackageName)
306   Объявляет — USkeletalMeshFromStaticMeshFactory* SkeletalMeshFactory = NewObject<USkeletalMeshFromStaticMeshFactory>();
307   Записывает в SkeletalMeshFactory->StaticMesh значение InStaticMesh
308   Записывает в SkeletalMeshFactory->ReferenceSkeleton значение ReferenceSkeleton
309   Записывает в SkeletalMeshFactory->Skeleton значение Skeleton
310   Записывает в SkeletalMeshFactory->BindBoneName значение BindBoneName
312   Записывает в SkeletalMesh значение Cast<USkeletalMesh>(AssetTools.CreateAsset(SkeletalMeshName, FPackageName::GetLongPackagePath(SkeletalMeshPackageName), USkeletalMesh::StaticClass(), SkeletalMeshFactory))
315 Если (ensure(SkeletalMesh))
317   Вызывает OutObjectsAdded.Add(SkeletalMesh)
318   Возвращает true
321 Возвращает false
```

<a id="sym-97927"></a>

## ConvertMultipleMeshesToSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 324 · function

```
bool ConvertMultipleMeshesToSkeletalMesh(UStaticMeshToSkeletalMeshConvertOptions * InOptions,TArray<UStaticMesh * > InStaticMeshes,TArray<UObject * > & OutObjectsAdded)
```

AST · строки 324–338

```
330 Перебор — for (UStaticMesh* StaticMesh: InStaticMeshes)
332   Если (!ConvertSingleMeshToSkeletalMesh(InOptions, StaticMesh, OutObjectsAdded))
334     Возвращает false
337 Возвращает true
```

<a id="sym-97928"></a>

## DoConversion

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 340 · function

```
void DoConversion(UStaticMeshToSkeletalMeshConvertOptions * InOptions,const TArray<UStaticMesh * > & InMeshesToConvert)
```

AST с фрагментами · строки 340–395

```
345 Объявляет — auto IsValidPathPart = [](const FString& InPathPart, FStringView InPathPartName, const FText& InMessage)-> bool { FText FailureReason; const FText FailureContext = FText::FromStringView(InPathPartName); if (!FName::IsValidXName(InPathPart, INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &FailureReason, &FailureContext)) { ShowEditorMessage(ELogVerbosity::Error, InMessage, &FailureReason); return false; } return true; };
357 Объявляет — FPackageName::EErrorCode PackagePathErrorCode;
358 Если (!FPackageName::IsValidLongPackageName(InOptions->DestinationPath.Path, false, &PackagePathErrorCode))
360   Объявляет — const FText LogMessage = FPackageName::FormatErrorAsText(InOptions->DestinationPath.Path, PackagePathErrorCode);
361   Вызывает ShowEditorMessage(ELogVerbosity::Error, LOCTEXT("InvalidDestinationPath", "Destination Path is Invalid"), &LogMessage)
362   Завершает вызов без значения
365 Если (!IsValidPathPart(InOptions->SkeletalMeshPrefixToAdd, TEXT("Skeletal Mesh Prefix"), LOCTEXT("InvalidSkeletalMeshPrefix", "Invalid Characters in Skeletal Mesh Prefix")) || !IsValidPathPart(InOptions->SkeletalMeshSuffixToAdd, TEXT("Skeletal Mesh Suffix"), LOCTEXT("InvalidSkeletalMeshSuffix", "Invalid Characters in Skeletal Mesh Suffix")))
368   Завершает вызов без значения
371 Если (InOptions->SkeletonImportOption == EReferenceSkeletonImportOption::CreateNew)
373   Если (!IsValidPathPart(InOptions->SkeletonPrefixToAdd, TEXT("Skeleton Prefix"), LOCTEXT("InvalidSkeletonPrefix", "Invalid Characters in Skeleton Prefix")) || !IsValidPathPart(InOptions->SkeletonSuffixToAdd, TEXT("Skeleton Suffix"), LOCTEXT("InvalidSkeletonSuffix", "Invalid Characters in Skeleton Suffix")))
376     Завершает вызов без значения
380 Вызывает InOptions->SaveConfig()
382 Объявляет — TArray<UObject*> ObjectsAdded;
383 Если (ConvertMultipleMeshesToSkeletalMesh(InOptions, InMeshesToConvert, ObjectsAdded))
385   Вызывает FAssetToolsModule::GetModule().Get().SyncBrowserToAssets(ObjectsAdded)
387 Иначе
389   Перебор — for (UObject* ObjectToDelete: ObjectsAdded)
391     Вызывает FAssetRegistryModule::AssetDeleted(ObjectToDelete)
392     Вызывает ObjectToDelete->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
```

<a id="sym-97929"></a>

## DoConversion::__anona488b6690102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 346 · function

```
bool DoConversion::__anona488b6690102(const FString& InPathPart, FStringView InPathPartName, const FText& InMessage)
```

Лямбда AST с фрагментами · строки 346–355

```
345 Захват лямбды — []
347 Объявляет — FText FailureReason;
348 Объявляет — const FText FailureContext = FText::FromStringView(InPathPartName);
349 Если (!FName::IsValidXName(InPathPart, INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &FailureReason, &FailureContext))
351   Вызывает ShowEditorMessage(ELogVerbosity::Error, InMessage, &FailureReason)
352   Возвращает false
354 Возвращает true
```

<a id="sym-97930"></a>

## ConvertStaticMeshAssetsToSkeletalMeshesInteractive

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 397 · function

```
void ConvertStaticMeshAssetsToSkeletalMeshesInteractive(const TArray<FAssetData> & InStaticMeshAssets)
```

AST · строки 397–459

```
401 Объявляет — TArray<UStaticMesh*> MeshesToConvert;
403 Перебор — for (const FAssetData& AssetData: InStaticMeshAssets)
405   Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(AssetData.GetAsset());
406   Если (!ensure(StaticMesh))
408     Переходит к следующей итерации — continue;
411   Вызывает MeshesToConvert.Add(StaticMesh)
413 Если (MeshesToConvert.IsEmpty())
415   Завершает вызов без значения
418 Объявляет — TStrongObjectPtr<UStaticMeshToSkeletalMeshConvertOptions> Options(NewObject<UStaticMeshToSkeletalMeshConvertOptions>());
419 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
423 Если (Cast<USkeleton>(Options->Skeleton.ResolveObject()) == nullptr)
425   Вызывает Options->Skeleton.Reset()
427 Если (Cast<USkeletalMesh>(Options->SkeletalMesh.ResolveObject()) == nullptr)
429   Вызывает Options->SkeletalMesh.Reset()
432 Записывает в Options->DestinationPath.Path значение FPackageName::GetLongPackagePath(MeshesToConvert[0]->GetPackage()->GetPathName())
434 Объявляет — FDetailsViewArgs DetailsViewArgs;
435 Записывает в DetailsViewArgs.bAllowSearch значение false
436 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
437 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
438 Вызывает DetailsView->SetObject(Options.Get(), /*bForceRefresh*/true)
440 Объявляет — TSharedRef<SCustomDialog> OptionsDialog = SNew(SCustomDialog) .Title(LOCTEXT("OptionsDialogTitle", "Static Mesh Conversion Options")) .Content() [ SNew(SBox) .MinDesiredWidth(450) [ DetailsView ] ] .Buttons({ SCustomDialog::FButton(LOCTEXT("DialogButtonConvert", "Convert"), FSimpleDelegate::CreateLambda([Options, MeshesToConvert]() { DoConversion(Options.Get(), MeshesToConvert); })), SCustomDialog::FButton(LOCTEXT("DialogButtonCancel", "Cancel")) });
458 Вызывает OptionsDialog->Show()
```

<a id="sym-97931"></a>

## ConvertStaticMeshAssetsToSkeletalMeshesInteractive::__anona488b6690202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.cpp, строка 452 · function

```
ConvertStaticMeshAssetsToSkeletalMeshesInteractive::__anona488b6690202()
```

Лямбда AST · строки 452–454

```
451 Захват лямбды — [Options, MeshesToConvert]
453 Вызывает DoConversion(Options.Get(), MeshesToConvert)
```

<a id="sym-97932"></a>

## USkeletonFromStaticMeshFactory::USkeletonFromStaticMeshFactory

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.h, строка 32 · prototype

```
USkeletonFromStaticMeshFactory::USkeletonFromStaticMeshFactory(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0098.md#sym-97919)

<a id="sym-97933"></a>

## USkeletonFromStaticMeshFactory::FactoryCreateNew

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.h, строка 35 · prototype

```
UObject * USkeletonFromStaticMeshFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0098.md#sym-97920)

Комментарий исходника

```
UFactory overrides
```

<a id="sym-97934"></a>

## USkeletonFromStaticMeshFactory::ShouldShowInNewMenu

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.h, строка 44 · function

```
bool USkeletonFromStaticMeshFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-97935"></a>

## USkeletalMeshFromStaticMeshFactory::USkeletalMeshFromStaticMeshFactory

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.h, строка 63 · prototype

```
USkeletalMeshFromStaticMeshFactory::USkeletalMeshFromStaticMeshFactory(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0098.md#sym-97921)

<a id="sym-97936"></a>

## USkeletalMeshFromStaticMeshFactory::FactoryCreateNew

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.h, строка 66 · prototype

```
UObject * USkeletalMeshFromStaticMeshFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0098.md#sym-97922)

Комментарий исходника

```
UFactory overrides
```

<a id="sym-97937"></a>

## USkeletalMeshFromStaticMeshFactory::ShouldShowInNewMenu

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.h, строка 75 · function

```
bool USkeletalMeshFromStaticMeshFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-97938"></a>

## UStaticMeshToSkeletalMeshConvertOptions::GetSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.h, строка 150 · prototype

```
USkeleton * UStaticMeshToSkeletalMeshConvertOptions::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

[Разбор связанной реализации](symbols-0098.md#sym-97923)

Комментарий исходника

```
IBoneReferenceSkeletonProvider implementation.
```

<a id="sym-97939"></a>

## UStaticMeshToSkeletalMeshConvertOptions::PostEditChangeProperty

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.h, строка 153 · prototype

```
void UStaticMeshToSkeletalMeshConvertOptions::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0098.md#sym-97924)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-97940"></a>

## ConvertStaticMeshAssetsToSkeletalMeshesInteractive

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsMeshConverter.h, строка 158 · prototype

```
void ConvertStaticMeshAssetsToSkeletalMeshesInteractive(const TArray<FAssetData> & InStaticMeshAssets)
```

[Разбор связанной реализации](symbols-0098.md#sym-97930)

Комментарий исходника

```
Converts a static mesh to a skeletal mesh, creating both a skeletal mesh and a skeleton assets that link up.
```

<a id="sym-97941"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogSkeletalMeshModelingTools)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-97942"></a>

## IMPLEMENT_MODULE

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FSkeletalMeshModelingToolsModule,SkeletalMeshModelingTools)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-97943"></a>

## FSkeletalMeshModelingToolsModule::StartupModule

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 42 · function

```
void FSkeletalMeshModelingToolsModule::StartupModule()
```

AST · строки 42–63

```
44 Вызывает FSkeletalMeshModelingToolsStyle::Register()
45 Вызывает FSkeletalMeshModelingToolsCommands::Register()
47 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FSkeletalMeshModelingToolsModule::RegisterMenusAndToolbars))
50 Объявляет — ISkeletalMeshEditorModule& SkelMeshEditorModule = FModuleManager::Get().LoadModuleChecked<ISkeletalMeshEditorModule>("SkeletalMeshEditor");
52 Объявляет — TArray<ISkeletalMeshEditorModule::FSkeletalMeshEditorToolbarExtender>& ToolbarExtenders = SkelMeshEditorModule.GetAllSkeletalMeshEditorToolbarExtenders();
53 Вызывает ToolbarExtenders.Add(ISkeletalMeshEditorModule::FSkeletalMeshEditorToolbarExtender::CreateRaw(this, &FSkeletalMeshModelingToolsModule::ExtendSkelMeshEditorToolbar))
54 Записывает в SkelMeshEditorExtenderHandle значение ToolbarExtenders.Last().GetHandle()
56 Объявляет — TArray<ISkeletalMeshEditorModule::FOnSkeletalMeshEditorInitialized>& PostInitDelegates = SkelMeshEditorModule.GetPostEditorInitDelegates();
57 Вызывает PostInitDelegates.Add(ISkeletalMeshEditorModule::FOnSkeletalMeshEditorInitialized::CreateRaw(this, &FSkeletalMeshModelingToolsModule::CheckEnableEditingToolModeOnOpen))
58 Записывает в SkelMeshEditorPostInitHandle значение PostInitDelegates.Last().GetHandle()
60 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FSkeletalMeshModelingToolsModule::OnPostEngineInit)
62 Вызывает RegisterPropertyCustomizations()
```

<a id="sym-97944"></a>

## FSkeletalMeshModelingToolsModule::ShutdownModule

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 65 · function

```
void FSkeletalMeshModelingToolsModule::ShutdownModule()
```

AST · строки 65–88

```
67 Вызывает UnregisterPropertyCustomizations()
69 Если (ISkeletalMeshEditorModule* SkelMeshEditorModule = FModuleManager::GetModulePtr<ISkeletalMeshEditorModule>("SkeletalMeshEditor"))
72   Объявляет — TArray<ISkeletalMeshEditorModule::FSkeletalMeshEditorToolbarExtender>& Extenders = SkelMeshEditorModule->GetAllSkeletalMeshEditorToolbarExtenders();
73   Вызывает Extenders.RemoveAll([this](const ISkeletalMeshEditorModule::FSkeletalMeshEditorToolbarExtender& InDelegate) { return InDelegate.GetHandle() == SkelMeshEditorExtenderHandle; })
76   Объявляет — TArray<ISkeletalMeshEditorModule::FOnSkeletalMeshEditorInitialized>& PostInitDelegates = SkelMeshEditorModule->GetPostEditorInitDelegates();
77   Вызывает PostInitDelegates.RemoveAll([this](const ISkeletalMeshEditorModule::FOnSkeletalMeshEditorInitialized& InDelegate) { return InDelegate.GetHandle() == SkelMeshEditorPostInitHandle; })
80 Вызывает UToolMenus::UnregisterOwner(this)
82 Вызывает FSkeletalMeshModelingToolsCommands::Unregister()
83 Вызывает FSkeletalMeshModelingToolsStyle::Unregister()
84 Вызывает FModelingToolsManagerCommands::Unregister()
86 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
87 Вызывает FSkeletalMeshModelingToolsActionCommands::UnregisterAllToolActions()
```

<a id="sym-97945"></a>

## FSkeletalMeshModelingToolsModule::ShutdownModule::__anon7098b0ea0102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 73 · function

```
FSkeletalMeshModelingToolsModule::ShutdownModule::__anon7098b0ea0102(const ISkeletalMeshEditorModule::FSkeletalMeshEditorToolbarExtender& InDelegate)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [this]
73 Возвращает InDelegate.GetHandle() == SkelMeshEditorExtenderHandle
```

<a id="sym-97946"></a>

## FSkeletalMeshModelingToolsModule::ShutdownModule::__anon7098b0ea0202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 77 · function

```
FSkeletalMeshModelingToolsModule::ShutdownModule::__anon7098b0ea0202(const ISkeletalMeshEditorModule::FOnSkeletalMeshEditorInitialized& InDelegate)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [this]
77 Возвращает InDelegate.GetHandle() == SkelMeshEditorPostInitHandle
```

<a id="sym-97947"></a>

## FSkeletalMeshModelingToolsModule::RegisterMenusAndToolbars

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 91 · function

```
void FSkeletalMeshModelingToolsModule::RegisterMenusAndToolbars()
```

AST · строки 91–136

```
93 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
95 Если (UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu("AssetEditor.SkeletalMeshEditor.ToolBar"))
97   Объявляет — FToolMenuSection& Section = ToolMenu->FindOrAddSection("SkeletalMesh");
98   Вызывает Section.AddDynamicEntry("ToggleModelingToolsMode", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { const USkeletalMeshToolMenuContext* Context = InSection.FindContext<USkeletalMeshToolMenuContext>(); if (Context && Context->SkeletalMeshEditor.IsValid()) { InSection.AddEntry(FToolMenuEntry::InitToolBarButton( FSkeletalMeshModelingToolsCommands::Get().ToggleEditingToolsMode, LOCTEXT("SkeletalMeshEditorModelingMode", "Editing Tools"), LOCTEXT("SkeletalMeshEditorModelingModeTooltip", "Opens the Editing Tools palette that provides selected skeletal mesh modification tools, including skeleton, skin weights and attributes editing."), FSlateIcon("ModelingToolsStyle", "LevelEditor.ModelingToolsMode"))); } }))
112 Если (UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.StaticMesh"))
114   Объявляет — FToolMenuSection& Section = ToolMenu->FindOrAddSection("GetAssetActions");
115   Вызывает Section.AddDynamicEntry("ConvertToSkeletalMesh", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->bCanBeModified) { const TAttribute<FText> Label = LOCTEXT("ConvertToSkeletalMesh", "Convert to Skeletal Mesh"); const TAttribute<FText> ToolTip = LOCTEXT("ConvertToSkeletalMeshToolTip", "Converts a non-Nanite static mesh to a skeletal mesh with an associated skeleton."); const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(USkeletalMesh::StaticClass()); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InMenuContext) { if (const UContentBrowserAssetContextMenuContext* Context = InMenuContext.FindContext<UContentBrowserAssetContextMenuContext>()) { ConvertStaticMeshAssetsToSkeletalMeshesInteractive( Context->GetSelectedAssetsOfType(UStaticMesh::StaticClass())); } }); InSection.AddMenuEntry("ConvertToSkeletalMesh", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-97948"></a>

## FSkeletalMeshModelingToolsModule::RegisterMenusAndToolbars::__anon7098b0ea0302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 98 · function

```
FSkeletalMeshModelingToolsModule::RegisterMenusAndToolbars::__anon7098b0ea0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 98–108

```
98 Захват лямбды — [this]
99 Объявляет — const USkeletalMeshToolMenuContext* Context = InSection.FindContext<USkeletalMeshToolMenuContext>();
100 Если (Context && Context->SkeletalMeshEditor.IsValid())
102   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton( FSkeletalMeshModelingToolsCommands::Get().ToggleEditingToolsMode, LOCTEXT("SkeletalMeshEditorModelingMode", "Editing Tools"), LOCTEXT("SkeletalMeshEditorModelingModeTooltip", "Opens the Editing Tools palette that provides selected skeletal mesh modification tools, including skeleton, skin weights and attributes editing."), FSlateIcon("ModelingToolsStyle", "LevelEditor.ModelingToolsMode")))
```

<a id="sym-97949"></a>

## FSkeletalMeshModelingToolsModule::RegisterMenusAndToolbars::__anon7098b0ea0402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 116 · function

```
FSkeletalMeshModelingToolsModule::RegisterMenusAndToolbars::__anon7098b0ea0402(FToolMenuSection& InSection)
```

Лямбда AST · строки 116–134

```
115 Захват лямбды — []
117 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
118 Если (Context && Context->bCanBeModified)
120   Объявляет — const TAttribute<FText> Label = LOCTEXT("ConvertToSkeletalMesh", "Convert to Skeletal Mesh");
121   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ConvertToSkeletalMeshToolTip", "Converts a non-Nanite static mesh to a skeletal mesh with an associated skeleton.");
122   Объявляет — const FSlateIcon Icon = FSlateIconFinder::FindIconForClass(USkeletalMesh::StaticClass());
123   Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InMenuContext) { if (const UContentBrowserAssetContextMenuContext* Context = InMenuContext.FindContext<UContentBrowserAssetContextMenuContext>()) { ConvertStaticMeshAssetsToSkeletalMeshesInteractive( Context->GetSelectedAssetsOfType(UStaticMesh::StaticClass())); } });
132   Вызывает InSection.AddMenuEntry("ConvertToSkeletalMesh", Label, ToolTip, Icon, UIAction)
```

<a id="sym-97950"></a>

## FSkeletalMeshModelingToolsModule::RegisterMenusAndToolbars::__anon7098b0ea0402::__anon7098b0ea0502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 124 · function

```
FSkeletalMeshModelingToolsModule::RegisterMenusAndToolbars::__anon7098b0ea0402::__anon7098b0ea0502(const FToolMenuContext& InMenuContext)
```

Лямбда AST · строки 124–130

```
123 Захват лямбды — []
125 Если (const UContentBrowserAssetContextMenuContext* Context = InMenuContext.FindContext<UContentBrowserAssetContextMenuContext>())
127   Вызывает ConvertStaticMeshAssetsToSkeletalMeshesInteractive( Context->GetSelectedAssetsOfType(UStaticMesh::StaticClass()))
```

<a id="sym-97951"></a>

## FSkeletalMeshModelingToolsModule::ExtendSkelMeshEditorToolbar

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 139 · function

```
TSharedRef<FExtender> FSkeletalMeshModelingToolsModule::ExtendSkelMeshEditorToolbar(const TSharedRef<FUICommandList> InCommandList,TSharedRef<ISkeletalMeshEditor> InSkeletalMeshEditor)
```

AST · строки 139–152

```
142 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
144 Объявляет — TWeakPtr<ISkeletalMeshEditor> EditorPtr(InSkeletalMeshEditor);
146 Вызывает InCommandList->MapAction(FSkeletalMeshModelingToolsCommands::Get().ToggleEditingToolsMode, FExecuteAction::CreateRaw(this, &FSkeletalMeshModelingToolsModule::OnToggleEditingToolsMode, EditorPtr), FCanExecuteAction::CreateRaw(this, &FSkeletalMeshModelingToolsModule::IsMeshEditable, EditorPtr), FIsActionChecked::CreateRaw(this, &FSkeletalMeshModelingToolsModule::IsEditingToolModeActive, EditorPtr))
151 Возвращает ToolbarExtender.ToSharedRef()
```

<a id="sym-97952"></a>

## FSkeletalMeshModelingToolsModule::IsEditingToolModeActive

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 155 · function

```
bool FSkeletalMeshModelingToolsModule::IsEditingToolModeActive(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor) const
```

AST · строки 155–159

```
157 Объявляет — TSharedPtr<ISkeletalMeshEditor> SkeletalMeshEditor = InSkeletalMeshEditor.Pin();
158 Возвращает SkeletalMeshEditor.IsValid() && SkeletalMeshEditor->GetEditorModeManager().IsModeActive(USkeletalMeshModelingToolsEditorMode::Id)
```

<a id="sym-97953"></a>

## FSkeletalMeshModelingToolsModule::OnToggleEditingToolsMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 162 · function

```
void FSkeletalMeshModelingToolsModule::OnToggleEditingToolsMode(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor)
```

AST · строки 162–194

```
164 Объявляет — TSharedPtr<ISkeletalMeshEditor> SkeletalMeshEditor = InSkeletalMeshEditor.Pin();
165 Если (SkeletalMeshEditor.IsValid())
167   Объявляет — FEditorModeTools& EditorModeManager = SkeletalMeshEditor->GetEditorModeManager();
168   Если (!IsEditingToolModeActive(InSkeletalMeshEditor))
170     Вызывает EditorModeManager.ActivateMode(USkeletalMeshModelingToolsEditorMode::Id, true)
173     Объявляет — UEdMode* ActiveMode = EditorModeManager.GetActiveScriptableMode(USkeletalMeshModelingToolsEditorMode::Id);
174     Если (USkeletalMeshModelingToolsEditorMode* SkeletalMeshMode = CastChecked<USkeletalMeshModelingToolsEditorMode>(ActiveMode))
176       Вызывает SkeletalMeshMode->SetEditorBinding(SkeletalMeshEditor)
179   Иначе
181     Вызывает EditorModeManager.DeactivateMode(USkeletalMeshModelingToolsEditorMode::Id)
185   Вызывает GConfig->SetBool(ConfigSection, ConfigEditingModeActiveKey, IsEditingToolModeActive(InSkeletalMeshEditor), GEditorPerProjectIni)
189   Если (!EditorModeManager.IsModeActive(FPersonaEditModes::SkeletonSelection))
191     Вызывает EditorModeManager.ActivateMode(FPersonaEditModes::SkeletonSelection)
```

<a id="sym-97954"></a>

## FSkeletalMeshModelingToolsModule::CheckEnableEditingToolModeOnOpen

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 196 · function

```
void FSkeletalMeshModelingToolsModule::CheckEnableEditingToolModeOnOpen(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor)
```

AST · строки 196–205

```
198 Объявляет — bool bEditingModeActive = true;
199 Вызывает GConfig->GetBool(ConfigSection, ConfigEditingModeActiveKey, bEditingModeActive, GEditorPerProjectIni)
201 Если (bEditingModeActive && !IsEditingToolModeActive(InSkeletalMeshEditor) && IsMeshEditable(InSkeletalMeshEditor))
203   Вызывает OnToggleEditingToolsMode(InSkeletalMeshEditor)
```

<a id="sym-97955"></a>

## FSkeletalMeshModelingToolsModule::IsMeshEditable

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 207 · function

```
bool FSkeletalMeshModelingToolsModule::IsMeshEditable(TWeakPtr<ISkeletalMeshEditor> InSkeletonEditor)
```

AST · строки 207–221

```
210 Объявляет — TSharedPtr<ISkeletalMeshEditor> SkeletalMeshEditor = InSkeletonEditor.Pin();
211 Если (!SkeletalMeshEditor.IsValid())
213   Возвращает false
216 Если (USkeletalMesh* Mesh = SkeletalMeshEditor->GetPersonaToolkit()->GetMesh())
218   Возвращает Mesh->HasMeshDescription(0)
220 Возвращает false
```

<a id="sym-97956"></a>

## FSkeletalMeshModelingToolsModule::OnPostEngineInit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 223 · function

```
void FSkeletalMeshModelingToolsModule::OnPostEngineInit()
```

AST · строки 223–228

```
225 Вызывает FSkeletalMeshModelingToolsActionCommands::RegisterAllToolActions()
226 Вызывает FModelingToolsEditorModeStyle::Initialize()
227 Вызывает FModelingToolsManagerCommands::Register()
```

<a id="sym-97957"></a>

## FSkeletalMeshModelingToolsModule::RegisterPropertyCustomizations

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 230 · function

```
void FSkeletalMeshModelingToolsModule::RegisterPropertyCustomizations()
```

AST · строки 230–261

```
232 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
234 Объявляет — auto RegisterPropertyCustomization = [&](FName InStructName, auto InCustomizationFactory) { PropertyModule.RegisterCustomPropertyTypeLayout( InStructName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(InCustomizationFactory) ); CustomizedProperties.Add(InStructName); };
243 Объявляет — auto RegisterDetailCustomization = [&](FName InStructName, auto InCustomizationFactory) { PropertyModule.RegisterCustomClassLayout( InStructName, FOnGetDetailCustomizationInstance::CreateStatic(InCustomizationFactory) ); CustomizedClasses.Add(InStructName); };
253 Вызывает RegisterDetailCustomization(USkinWeightsPaintToolProperties::StaticClass()->GetFName(), &FSkinWeightDetailCustomization::MakeInstance)
254 Вызывает RegisterDetailCustomization(USkeletonEditingTool::StaticClass()->GetFName(), &FSkeletonEditingToolDetailCustomization::MakeInstance)
255 Вызывает RegisterDetailCustomization(USkeletonEditingProperties::StaticClass()->GetFName(), &FSkeletonEditingPropertiesDetailCustomization::MakeInstance)
256 Вызывает RegisterDetailCustomization(UMirroringProperties::StaticClass()->GetFName(), &FMirroringPropertiesDetailCustomization::MakeInstance)
257 Вызывает RegisterDetailCustomization(UOrientingProperties::StaticClass()->GetFName(), &FOrientingPropertiesDetailCustomization::MakeInstance)
258 Вызывает RegisterDetailCustomization(UProjectionProperties::StaticClass()->GetFName(), &FProjectionPropertiesDetailCustomization::MakeInstance)
260 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-97958"></a>

## FSkeletalMeshModelingToolsModule::RegisterPropertyCustomizations::__anon7098b0ea0602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 235 · function

```
FSkeletalMeshModelingToolsModule::RegisterPropertyCustomizations::__anon7098b0ea0602(FName InStructName, auto InCustomizationFactory)
```

Лямбда AST · строки 235–241

```
234 Захват лямбды — [&]
236 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( InStructName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(InCustomizationFactory) )
240 Вызывает CustomizedProperties.Add(InStructName)
```

<a id="sym-97959"></a>

## FSkeletalMeshModelingToolsModule::RegisterPropertyCustomizations::__anon7098b0ea0702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 244 · function

```
FSkeletalMeshModelingToolsModule::RegisterPropertyCustomizations::__anon7098b0ea0702(FName InStructName, auto InCustomizationFactory)
```

Лямбда AST · строки 244–250

```
243 Захват лямбды — [&]
245 Вызывает PropertyModule.RegisterCustomClassLayout( InStructName, FOnGetDetailCustomizationInstance::CreateStatic(InCustomizationFactory) )
249 Вызывает CustomizedClasses.Add(InStructName)
```

<a id="sym-97960"></a>

## FSkeletalMeshModelingToolsModule::UnregisterPropertyCustomizations

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.cpp, строка 263 · function

```
void FSkeletalMeshModelingToolsModule::UnregisterPropertyCustomizations()
```

AST · строки 263–277

```
265 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
267   Перебор — for (const FName& PropertyName: CustomizedProperties)
269     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(PropertyName)
271   Перебор — for (const FName& ClassName : CustomizedClasses)
273     Вызывает PropertyModule->UnregisterCustomClassLayout(ClassName)
275   Вызывает PropertyModule->NotifyCustomizationModuleChanged()
```

<a id="sym-97961"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalMeshModelingTools,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-97962"></a>

## FSkeletalMeshModelingToolsModule::StartupModule

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 22 · prototype

```
void FSkeletalMeshModelingToolsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0098.md#sym-97943)

Комментарий исходника

```
IModuleInterface implementations
```

<a id="sym-97963"></a>

## FSkeletalMeshModelingToolsModule::ShutdownModule

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 23 · prototype

```
void FSkeletalMeshModelingToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0098.md#sym-97944)

<a id="sym-97964"></a>

## FSkeletalMeshModelingToolsModule::RegisterMenusAndToolbars

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 27 · prototype

```
void FSkeletalMeshModelingToolsModule::RegisterMenusAndToolbars()
```

[Разбор связанной реализации](symbols-0098.md#sym-97947)

Комментарий исходника

```
Extend toolbars and menus
```

<a id="sym-97965"></a>

## FSkeletalMeshModelingToolsModule::ExtendSkelMeshEditorToolbar

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 29 · prototype

```
TSharedRef<FExtender> FSkeletalMeshModelingToolsModule::ExtendSkelMeshEditorToolbar(const TSharedRef<FUICommandList> InCommandList,TSharedRef<ISkeletalMeshEditor> InSkeletalMeshEditor)
```

[Разбор связанной реализации](symbols-0098.md#sym-97951)

<a id="sym-97966"></a>

## FSkeletalMeshModelingToolsModule::IsEditingToolModeActive

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 32 · prototype

```
bool FSkeletalMeshModelingToolsModule::IsEditingToolModeActive(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor) const
```

[Разбор связанной реализации](symbols-0098.md#sym-97952)

<a id="sym-97967"></a>

## FSkeletalMeshModelingToolsModule::OnToggleEditingToolsMode

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 33 · prototype

```
void FSkeletalMeshModelingToolsModule::OnToggleEditingToolsMode(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor)
```

[Разбор связанной реализации](symbols-0098.md#sym-97953)

<a id="sym-97968"></a>

## FSkeletalMeshModelingToolsModule::CheckEnableEditingToolModeOnOpen

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 34 · prototype

```
void FSkeletalMeshModelingToolsModule::CheckEnableEditingToolModeOnOpen(TWeakPtr<ISkeletalMeshEditor> InSkeletalMeshEditor)
```

[Разбор связанной реализации](symbols-0098.md#sym-97954)

<a id="sym-97969"></a>

## FSkeletalMeshModelingToolsModule::IsMeshEditable

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 35 · prototype

```
bool FSkeletalMeshModelingToolsModule::IsMeshEditable(TWeakPtr<ISkeletalMeshEditor> InSkeletonEditor)
```

[Разбор связанной реализации](symbols-0098.md#sym-97955)

<a id="sym-97970"></a>

## FSkeletalMeshModelingToolsModule::OnPostEngineInit

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 37 · prototype

```
void FSkeletalMeshModelingToolsModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0098.md#sym-97956)

<a id="sym-97971"></a>

## FSkeletalMeshModelingToolsModule::RegisterPropertyCustomizations

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 39 · prototype

```
void FSkeletalMeshModelingToolsModule::RegisterPropertyCustomizations()
```

[Разбор связанной реализации](symbols-0098.md#sym-97957)

<a id="sym-97972"></a>

## FSkeletalMeshModelingToolsModule::UnregisterPropertyCustomizations

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsModule.h, строка 40 · prototype

```
void FSkeletalMeshModelingToolsModule::UnregisterPropertyCustomizations()
```

[Разбор связанной реализации](symbols-0098.md#sym-97960)

<a id="sym-97973"></a>

## FSkeletalMeshModelingToolsStyle::FSkeletalMeshModelingToolsStyle

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsStyle.cpp, строка 15 · function

```
FSkeletalMeshModelingToolsStyle::FSkeletalMeshModelingToolsStyle()
```

AST · строки 15–116

```
16 Инициализирует — : FSlateStyleSet("SkeletalMeshModelingToolsStyle")
19 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
21 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
22 Вызывает Set("SkeletalMeshModelingTools.BeginSkeletalMeshRunMeshProcessorBlueprintTool", new FSlateVectorImageBrush(RootToCoreContentDir(TEXT("../Editor/Slate/Starship/AssetIcons/Blueprint_64.svg")), Icon20x20))
24 Вызывает Set("SkeletalMeshModelingTools.BeginSkeletalMeshRunMeshProcessorBlueprintTool.Small", new FSlateVectorImageBrush(RootToCoreContentDir(TEXT("../Editor/Slate/Starship/AssetIcons/Blueprint_64.svg")), Icon20x20))
29 Если (TSharedPtr<IPlugin> ModelingToolsEditorModePlugin = IPluginManager::Get().FindPlugin(TEXT("ModelingToolsEditorMode")))
31   Объявляет — const FString MiscIconPath = ModelingToolsEditorModePlugin->GetContentDir() / TEXT("Icons/LoadLodsTools.svg");
32   Вызывает Set("SkeletalMeshModelingTools.LoadMiscTools", new FSlateVectorImageBrush(MiscIconPath, Icon20x20))
34   Вызывает Set("SkeletalMeshModelingTools.LoadMiscTools.Small", new FSlateVectorImageBrush(MiscIconPath, Icon20x20))
38 Объявляет — FCheckBoxStyle BaseCheckBoxStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
39 Вызывает Set("SkeletalMeshModelingTools.ToggleButtonCheckbox", BaseCheckBoxStyle .SetUncheckedImage(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f, FStyleColors::Input, 1.0f)) .SetUncheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.0f, FStyleColors::Input, 1.0f)) .SetUncheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.0f, FStyleColors::Input, 1.0f)) .SetCheckedImage(FSlateRoundedBoxBrush(FStyleColors::Primary, 4.0f, FStyleColors::Input, 1.0f)) .SetCheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, 4.0f, FStyleColors::Input, 1.0f)) .SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, 4.0f, FStyleColors::Input, 1.0f)) .SetPadding(FMargin(16, 6)) )
53 Объявляет — const float Radius = 4.0f;
54 Объявляет — const FVector4 StartCorners(Radius, 0.f, 0.f, Radius);
55 Объявляет — const FVector4 EndCorners(0.f, Radius, Radius, 0.f);
56 Объявляет — const FVector4 AllCorners(Radius, Radius, Radius, Radius);
58 Объявляет — const FButtonStyle& BaseButton = FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
63 Объявляет — const FLinearColor SuccessBase(0.10616f, 0.48777f, 0.10616f);
64 Объявляет — FLinearColor SuccessNormal = SuccessBase * 0.8f;
64 Записывает в SuccessNormal.A значение 1.0f
65 Объявляет — FLinearColor SuccessHovered = SuccessBase * 1.0f;
65 Записывает в SuccessHovered.A значение 1.0f
66 Объявляет — FLinearColor SuccessPressed = SuccessBase * 0.6f;
66 Записывает в SuccessPressed.A значение 1.0f
68 Вызывает Set("SkeletalMeshModelingTools.AcceptButton.ApplyToAsset", FButtonStyle(BaseButton) .SetNormal(FSlateRoundedBoxBrush(SuccessNormal, StartCorners)) .SetHovered(FSlateRoundedBoxBrush(SuccessHovered, StartCorners)) .SetPressed(FSlateRoundedBoxBrush(SuccessPressed, StartCorners)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Dropdown, StartCorners)) )
79 Вызывает Set("SkeletalMeshModelingTools.AcceptButton.ExitTool", FButtonStyle(BaseButton) .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Primary, StartCorners)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, StartCorners)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::PrimaryPress, StartCorners)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Dropdown, StartCorners)) )
90 Вызывает Set("SkeletalMeshModelingTools.AcceptButton.ComboButton", FComboButtonStyle(FCoreStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton")) .SetButtonStyle( FButtonStyle(BaseButton) .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Secondary, EndCorners)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Hover, EndCorners)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Header, EndCorners)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Dropdown, EndCorners)) .SetNormalPadding(0.f) .SetPressedPadding(0.f) ) .SetDownArrowPadding(FMargin(2.0f)) )
107 Вызывает Set("SkeletalMeshModelingTools.CancelButton", FButtonStyle(BaseButton) .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Secondary, AllCorners)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Hover, AllCorners)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Header, AllCorners)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Dropdown, AllCorners)) )
```

<a id="sym-97974"></a>

## FSkeletalMeshModelingToolsStyle::Get

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsStyle.cpp, строка 118 · function

```
FSkeletalMeshModelingToolsStyle & FSkeletalMeshModelingToolsStyle::Get()
```

Границы Ctags · строки 118–122

```
120 Объявляет — static FSkeletalMeshModelingToolsStyle Instance;
121 Возвращает Instance
```

<a id="sym-97975"></a>

## FSkeletalMeshModelingToolsStyle::Register

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsStyle.cpp, строка 124 · function

```
void FSkeletalMeshModelingToolsStyle::Register()
```

AST · строки 124–127

```
126 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-97976"></a>

## FSkeletalMeshModelingToolsStyle::Unregister

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsStyle.cpp, строка 129 · function

```
void FSkeletalMeshModelingToolsStyle::Unregister()
```

AST · строки 129–132

```
131 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-97977"></a>

## FSkeletalMeshModelingToolsStyle::Get

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsStyle.h, строка 12 · prototype

```
FSkeletalMeshModelingToolsStyle & FSkeletalMeshModelingToolsStyle::Get()
```

[Разбор связанной реализации](symbols-0098.md#sym-97974)

<a id="sym-97978"></a>

## FSkeletalMeshModelingToolsStyle::Register

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsStyle.h, строка 17 · prototype

```
void FSkeletalMeshModelingToolsStyle::Register()
```

[Разбор связанной реализации](symbols-0098.md#sym-97975)

<a id="sym-97979"></a>

## FSkeletalMeshModelingToolsStyle::Unregister

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsStyle.h, строка 18 · prototype

```
void FSkeletalMeshModelingToolsStyle::Unregister()
```

[Разбор связанной реализации](symbols-0098.md#sym-97976)

<a id="sym-97980"></a>

## FSkeletalMeshModelingToolsStyle::FSkeletalMeshModelingToolsStyle

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsStyle.h, строка 21 · prototype

```
FSkeletalMeshModelingToolsStyle::FSkeletalMeshModelingToolsStyle()
```

[Разбор связанной реализации](symbols-0098.md#sym-97973)

<a id="sym-97981"></a>

## UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::CreateFloatSliderWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 36 · function

```
TSharedRef<SWidget> UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::CreateFloatSliderWidget(const FText & TooltipText,const float MaxValue,const TAttribute<TOptional<float>> & ValueAttribute,const SNumericEntryBox<float>::FOnValueChanged & OnValueChangedDelegate)
```

AST · строки 36–60

```
42 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinSliderValue(0.0f) .MaxSliderValue(MaxValue) .Value(ValueAttribute) .OnValueChanged(OnValueChangedDelegate) .ToolTipText(TooltipText) ] ]
```

<a id="sym-97982"></a>

## UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisLengthWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 63 · function

```
TSharedRef<SWidget> UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisLengthWidget()
```

AST · строки 63–82

```
65 Объявляет — const FText Tooltip = LOCTEXT("SkeletalMeshEditorAxesLengthTooltip", "Sets the length of displayed local rotation axes");
66 Объявляет — constexpr float MaxValue = 25.f;
68 Возвращает SkeletalMeshEditorMenu::CreateFloatSliderWidget( Tooltip, MaxValue, TAttribute<TOptional<float>>::CreateLambda([]() { return GetDefault<USkeletalMeshModelingToolsEditorSettings>()->GetLocalRotationAxisLength(); }), SNumericEntryBox<float>::FOnValueChanged::CreateLambda([](float Value) { USkeletalMeshModelingToolsEditorSettings* Settings = GetMutableDefault<USkeletalMeshModelingToolsEditorSettings>(); Settings->SetLocalRotationAxisLength(FMath::Max(0.f, Value)); Settings->SaveConfig(); }) )
```

<a id="sym-97983"></a>

## UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisLengthWidget::__anonc49bc5b40102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 72 · function

```
UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisLengthWidget::__anonc49bc5b40102()
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Возвращает GetDefault<USkeletalMeshModelingToolsEditorSettings>()->GetLocalRotationAxisLength()
```

<a id="sym-97984"></a>

## UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisLengthWidget::__anonc49bc5b40202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 76 · function

```
UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisLengthWidget::__anonc49bc5b40202(float Value)
```

Лямбда AST · строки 76–80

```
75 Захват лямбды — []
77 Объявляет — USkeletalMeshModelingToolsEditorSettings* Settings = GetMutableDefault<USkeletalMeshModelingToolsEditorSettings>();
78 Вызывает Settings->SetLocalRotationAxisLength(FMath::Max(0.f, Value))
79 Вызывает Settings->SaveConfig()
```

<a id="sym-97985"></a>

## UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisThicknessWidget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 85 · function

```
TSharedRef<SWidget> UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisThicknessWidget()
```

AST · строки 85–104

```
87 Объявляет — const FText Tooltip = LOCTEXT("SkeletalMeshEditorAxesThicknessTooltip", "Sets the thickness of displayed local rotation axes");
88 Объявляет — constexpr float MaxValue = 1.f;
90 Возвращает SkeletalMeshEditorMenu::CreateFloatSliderWidget( Tooltip, MaxValue, TAttribute<TOptional<float>>::CreateLambda([]() { return GetDefault<USkeletalMeshModelingToolsEditorSettings>()->GetLocalRotationAxisThickness(); }), SNumericEntryBox<float>::FOnValueChanged::CreateLambda([](float Value) { USkeletalMeshModelingToolsEditorSettings* Settings = GetMutableDefault<USkeletalMeshModelingToolsEditorSettings>(); Settings->SetLocalRotationAxisThickness(FMath::Max(0.f, Value)); Settings->SaveConfig(); }) )
```

<a id="sym-97986"></a>

## UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisThicknessWidget::__anonc49bc5b40302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 94 · function

```
UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisThicknessWidget::__anonc49bc5b40302()
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — []
95 Возвращает GetDefault<USkeletalMeshModelingToolsEditorSettings>()->GetLocalRotationAxisThickness()
```

<a id="sym-97987"></a>

## UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisThicknessWidget::__anonc49bc5b40402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 98 · function

```
UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::MakeAxisThicknessWidget::__anonc49bc5b40402(float Value)
```

Лямбда AST · строки 98–102

```
97 Захват лямбды — []
99 Объявляет — USkeletalMeshModelingToolsEditorSettings* Settings = GetMutableDefault<USkeletalMeshModelingToolsEditorSettings>();
100 Вызывает Settings->SetLocalRotationAxisThickness(FMath::Max(0.f, Value))
101 Вызывает Settings->SaveConfig()
```

<a id="sym-97988"></a>

## UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::CreateSkeletalMeshEditorViewportToolbarMenu

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 107 · function

```
void UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::CreateSkeletalMeshEditorViewportToolbarMenu(const TSharedRef<FUICommandList> & InCommandList,UToolMenu & InOutPersonaViewportToolbar)
```

AST · строки 107–179

```
111 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "SkeletalMeshEditor", LOCTEXT("SkeletalMeshEditorMenuLabel", "Skeletal Mesh"), LOCTEXT("SkeletalMeshEditorMenuTooltip", "Skeletal Mesh editor related settings"), FNewToolMenuDelegate::CreateLambda( [WeakCommandList = InCommandList.ToWeakPtr()](UToolMenu* SubMenu) -> void { if (const TSharedPtr<FUICommandList> CommandList = WeakCommandList.Pin()) { // Local Rotation Axes section { FToolMenuSection& SkeletalMeshEditorSection = SubMenu->FindOrAddSection( "SkeletalMeshEditor", LOCTEXT("SkeletalMeshEditorLabel", "Local Rotation Axes")); const FSkeletalMeshModelingToolsCommands& Commands = FSkeletalMeshModelingToolsCommands::Get(); SkeletalMeshEditorSection.AddMenuEntryWithCommandList(Commands.ToggleShowAllLocalRotationAxes, WeakCommandList.Pin()); SkeletalMeshEditorSection.AddEntry(FToolMenuEntry::InitWidget( "AxisLength", MakeAxisLengthWidget(), LOCTEXT("SkeletalMeshEditorLocalRotationAxesLength", "Axes Length"))); SkeletalMeshEditorSection.AddEntry(FToolMenuEntry::InitWidget( "AxisThickness", MakeAxisThicknessWidget(), LOCTEXT("SkeletalMeshEditorLocalRotationAxesThickness", "Axes Thickness"))); } // Show bones section { using namespace UE::Persona::ViewportToolbar; const EShowBonesMenuEntryFlags ShowFlags = EShowBonesMenuEntryFlags::DrawAll | EShowBonesMenuEntryFlags::DrawNone; MakeShowBonesMenuSection(SubMenu, ShowFlags); } } }) );
156 Записывает в Entry.InsertPosition значение FToolMenuInsert("Show", EToolMenuInsertType::After)
157 Записывает в Entry.Icon значение FSlateIconFinder::FindIconForClass(USkeletalMesh::StaticClass())
158 Записывает в Entry.ToolBarData.LabelOverride значение FText::GetEmpty()
161 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение std::numeric_limits<int32>::max()
163 Объявляет — FToolMenuSection* const RightSection = InOutPersonaViewportToolbar.FindSection("Right");
164 Если (ensureMsgf(RightSection, TEXT("Cannot find the right section in the persona viewport toolbar, cannot extend menu")))
166   Вызывает RightSection->AddDynamicEntry( "SkeletalMeshEditor", FNewToolMenuSectionDelegate::CreateLambda([Entry](FToolMenuSection& Section) { // Only extending the menu for skeletal mesh editor const USkeletalMeshToolMenuContext* Context = Section.FindContext<USkeletalMeshToolMenuContext>(); if (Context && Context->SkeletalMeshEditor.IsValid()) { Section.AddEntry(Entry); } }) )
```

<a id="sym-97989"></a>

## UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::CreateSkeletalMeshEditorViewportToolbarMenu::__anonc49bc5b40502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 117 · function

```
void UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::CreateSkeletalMeshEditorViewportToolbarMenu::__anonc49bc5b40502(UToolMenu* SubMenu)
```

Лямбда AST · строки 117–153

```
116 Захват лямбды — [WeakCommandList = InCommandList.ToWeakPtr()]
118 Если (const TSharedPtr<FUICommandList> CommandList = WeakCommandList.Pin())
122   Объявляет — FToolMenuSection& SkeletalMeshEditorSection = SubMenu->FindOrAddSection( "SkeletalMeshEditor", LOCTEXT("SkeletalMeshEditorLabel", "Local Rotation Axes"));
127   Объявляет — const FSkeletalMeshModelingToolsCommands& Commands = FSkeletalMeshModelingToolsCommands::Get();
129   Вызывает SkeletalMeshEditorSection.AddMenuEntryWithCommandList(Commands.ToggleShowAllLocalRotationAxes, WeakCommandList.Pin())
131   Вызывает SkeletalMeshEditorSection.AddEntry(FToolMenuEntry::InitWidget( "AxisLength", MakeAxisLengthWidget(), LOCTEXT("SkeletalMeshEditorLocalRotationAxesLength", "Axes Length")))
136   Вызывает SkeletalMeshEditorSection.AddEntry(FToolMenuEntry::InitWidget( "AxisThickness", MakeAxisThicknessWidget(), LOCTEXT("SkeletalMeshEditorLocalRotationAxesThickness", "Axes Thickness")))
144   Объявляет — using namespace UE::Persona::ViewportToolbar;
146   Объявляет — const EShowBonesMenuEntryFlags ShowFlags = EShowBonesMenuEntryFlags::DrawAll | EShowBonesMenuEntryFlags::DrawNone;
150   Вызывает MakeShowBonesMenuSection(SubMenu, ShowFlags)
```

<a id="sym-97990"></a>

## UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::CreateSkeletalMeshEditorViewportToolbarMenu::__anonc49bc5b40602

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 169 · function

```
UE::SkeletalMeshModelingTools::SkeletalMeshEditorMenu::CreateSkeletalMeshEditorViewportToolbarMenu::__anonc49bc5b40602(FToolMenuSection& Section)
```

Лямбда AST · строки 169–176

```
168 Захват лямбды — [Entry]
171 Объявляет — const USkeletalMeshToolMenuContext* Context = Section.FindContext<USkeletalMeshToolMenuContext>();
172 Если (Context && Context->SkeletalMeshEditor.IsValid())
174   Вызывает Section.AddEntry(Entry)
```

<a id="sym-97991"></a>

## UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 185 · function

```
void UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu(USkeletalMeshModelingToolsEditorMode & InEdMode,const TSharedRef<FUICommandList> & CommandList,UToolMenu & InOutPersonaViewportToolbar)
```

AST с фрагментами · строки 185–434

```
190 Объявляет — const TWeakObjectPtr<USkeletalMeshModelingToolsEditorMode> WeakEdMode = &InEdMode;
192 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Mesh Element Selection", LOCTEXT("MeshElementSelectionSubmenuLabel", "Mesh Element Selection"), LOCTEXT("MeshElementSelectionSubmenuTooltip", "Mesh Element Selection settings in the viewport"), FNewToolMenuDelegate::CreateLambda([WeakEdMode, WeakCommandList = CommandList.ToWeakPtr()](UToolMenu* Submenu) -> void { FToolMenuSection& MeshElementSelectionOptionsSection = Submenu->FindOrAddSection("Element Selection", LOCTEXT("ElementSelectionLabel", "Element Selection")); if (const TSharedPtr<const FUICommandList>& CommandList = WeakCommandList.Pin()) { MeshElementSelectionOptionsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().ShowQuickAccessMenu, CommandList)); MeshElementSelectionOptionsSection.AddSeparator(NAME_None); auto CreateToolMenuEntry = [&CommandList, &MeshElementSelectionOptionsSection](const TSharedPtr<FUICommandInfo>& Command) { FToolMenuEntry MESMode = FToolMenuEntry::InitMenuEntryWithCommandList(Command, CommandList); MESMode.SetShowInToolbarTopLevel(true); // add button to toolbar MeshElementSelectionOptionsSection.AddEntry(MESMode); }; // add all Mesh Element Selection modes CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_NoSelection); MeshElementSelectionOptionsSection.AddSeparator(NAME_None); CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_MeshVertices); CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_MeshEdges); CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_MeshTriangles); MeshElementSelectionOptionsSection.AddSeparator(NAME_None); CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_GroupCorners); CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_GroupEdges); CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_GroupFaces); // Section for Selection Edits { FToolMenuSection& SelectionEditsSection = Submenu->FindOrAddSection("SelectionEdits", LOCTEXT("SelectionEditsLabel", "Selection Edits")); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_SelectAll, CommandList)); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_ExpandToConnected, CommandList)); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_Invert, CommandList)); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_InvertConnected, CommandList)); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_Expand, CommandList)); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_Contract, CommandList)); } // Section for Local Frame Mode setting { FToolMenuSection& LocalFrameModeSection = Submenu->FindOrAddSection("Local Frame Mode", LOCTEXT("LocalFrameModeLabel", "Local Frame Mode")); LocalFrameModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FModelingToolsManagerCommands::Get().SelectionLocalFrameMode_Geometry, CommandList)); LocalFrameModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FModelingToolsManagerCommands::Get().SelectionLocalFrameMode_Object, CommandList)); } // Section for Selection Filters { FToolMenuSection& SelectionFilterSection = Submenu->FindOrAddSection("Selection Filters", LOCTEXT("SelectionFiltersLabel", "Selection Filters")); SelectionFilterSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FModelingToolsManagerCommands::Get().SelectionHitBackFaces, CommandList)); } // Section for Geometry Isolation { FToolMenuSection& IsolationSection = Submenu->FindOrAddSection("Geometry Isolation", LOCTEXT("GeometryIsolationLabel", "Geometry Isolation")); IsolationSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().IsolateSelection, CommandList)); IsolationSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().HideSelection, CommandList)); IsolationSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().ShowFullMesh, CommandList)); } // Section for Soft Selection { FToolMenuSection& SoftSelectionSection = Submenu->FindOrAddSection("Soft Selection", LOCTEXT("SoftSelectionLabel", "Soft Selection")); SoftSelectionSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FModelingToolsManagerCommands::Get().SelectionEnableSoftSelection, CommandList)); const TSharedRef<SWidget> SoftSelectionRadiusWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.9f) [ SNew(SSpinBox<double>) .MinValue(0.0f) .Value_Lambda( [WeakEdMode]() -> double { const UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr; return SelectionManager ? SelectionManager->GetSoftSelectionRadius() : 0.0; }) .OnValueChanged_Lambda( [WeakEdMode](double InValue) { UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr; if (SelectionManager) { SelectionManager->SetSoftSelectionRadius(InValue); } }) ] + SHorizontalBox::Slot() .FillWidth(0.1f); SoftSelectionSection.AddEntry( FToolMenuEntry::InitWidget( "SoftSelectionRadius", SoftSelectionRadiusWidget, LOCTEXT("SoftSelectionRadiusLabel", "Radius"))); PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS auto GetSoftSelectionDistanceModeText = [](IGeometrySelector::ESoftSelectionDistanceMode InMode) -> FText { switch (InMode) { case IGeometrySelector::ESoftSelectionDistanceMode::Volume: return LOCTEXT("SoftSelectionDistanceModeVolume", "Volume"); case IGeometrySelector::ESoftSelectionDistanceMode::Surface: default: return LOCTEXT("SoftSelectionDistanceModeSurface", "Surface"); } }; PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS const TSharedRef<SWidget> SoftSelectionDistanceModeWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.9f) [ SNew(SComboButton) .OnGetMenuContent_Lambda([WeakEdMode, GetSoftSelectionDistanceModeText]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS auto AddModeEntry = [&MenuBuilder, WeakEdMode, GetSoftSelectionDistanceModeText](IGeometrySelector::ESoftSelectionDistanceMode InMode) { MenuBuilder.AddMenuEntry( GetSoftSelectionDistanceModeText(InMode), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakEdMode, InMode]() { UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr; if (SelectionManager) { SelectionManager->SetSoftSelectionDistanceMode(InMode); } })), NAME_None, EUserInterfaceActionType::None); }; AddModeEntry(IGeometrySelector::ESoftSelectionDistanceMode::Surface); AddModeEntry(IGeometrySelector::ESoftSelectionDistanceMode::Volume); PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(STextBlock) .Text_Lambda( [WeakEdMode, GetSoftSelectionDistanceModeText]() -> FText { PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS const UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr; if (!SelectionManager) { return GetSoftSelectionDistanceModeText(IGeometrySelector::ESoftSelectionDistanceMode::Surface); } return GetSoftSelectionDistanceModeText(SelectionManager->GetSoftSelectionDistanceMode()); PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS }) ] ] + SHorizontalBox::Slot() .FillWidth(0.1f); SoftSelectionSection.AddEntry( FToolMenuEntry::InitWidget( "SoftSelectionDistanceMode", SoftSelectionDistanceModeWidget, LOCTEXT("SoftSelectionDistanceModeLabel", "Mode"))); } // Section for Morph Target actions { FToolMenuSection& MorphTargetSection = Submenu->FindOrAddSection("Morph Target", LOCTEXT("MorphTargetLabel", "Morph Target")); MorphTargetSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().MirrorEditingMorphTarget, CommandList)); MorphTargetSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().FlipEditingMorphTarget, CommandList)); } } }) );
414 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 950
415 Записывает в Entry.ToolBarData.LabelOverride значение FText()
416 Записывает в Entry.InsertPosition значение FToolMenuInsert("Transform", EToolMenuInsertType::After)
417 Записывает в Entry.Icon значение FSlateIcon(FModelingToolsEditorModeStyle::GetStyleSetName(), "ModelingToolsManagerCommands.MeshElementSelection")
419 Объявляет — FToolMenuSection* const LeftSection = InOutPersonaViewportToolbar.FindSection("Left");
420 Если (ensureMsgf(LeftSection, TEXT("Cannot find the left section in the persona viewport toolbar, cannot extend menu")))
422   Вызывает LeftSection->AddDynamicEntry(TEXT("Mesh Element Selection"), FNewToolMenuSectionDelegate::CreateLambda([Entry](FToolMenuSection& InSection) { // Only extending the menu for skeletal mesh editor const USkeletalMeshToolMenuContext* Context = InSection.FindContext<USkeletalMeshToolMenuContext>(); if (Context && Context->SkeletalMeshEditor.IsValid()) { InSection.AddEntry(Entry); } }) )
```

<a id="sym-97992"></a>

## UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 197 · function

```
void UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702(UToolMenu* Submenu)
```

Лямбда AST с фрагментами · строки 197–411

```
196 Захват лямбды — [WeakEdMode, WeakCommandList = CommandList.ToWeakPtr()]
198 Объявляет — FToolMenuSection& MeshElementSelectionOptionsSection = Submenu->FindOrAddSection("Element Selection", LOCTEXT("ElementSelectionLabel", "Element Selection"));
200 Если (const TSharedPtr<const FUICommandList>& CommandList = WeakCommandList.Pin())
202   Вызывает MeshElementSelectionOptionsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().ShowQuickAccessMenu, CommandList))
204   Вызывает MeshElementSelectionOptionsSection.AddSeparator(NAME_None)
206   Объявляет — auto CreateToolMenuEntry = [&CommandList, &MeshElementSelectionOptionsSection](const TSharedPtr<FUICommandInfo>& Command) { FToolMenuEntry MESMode = FToolMenuEntry::InitMenuEntryWithCommandList(Command, CommandList); MESMode.SetShowInToolbarTopLevel(true); // add button to toolbar MeshElementSelectionOptionsSection.AddEntry(MESMode); };
214   Вызывает CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_NoSelection)
215   Вызывает MeshElementSelectionOptionsSection.AddSeparator(NAME_None)
216   Вызывает CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_MeshVertices)
217   Вызывает CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_MeshEdges)
218   Вызывает CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_MeshTriangles)
219   Вызывает MeshElementSelectionOptionsSection.AddSeparator(NAME_None)
220   Вызывает CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_GroupCorners)
221   Вызывает CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_GroupEdges)
222   Вызывает CreateToolMenuEntry(FModelingToolsManagerCommands::Get().MeshSelectionModeAction_GroupFaces)
226   Объявляет — FToolMenuSection& SelectionEditsSection = Submenu->FindOrAddSection("SelectionEdits", LOCTEXT("SelectionEditsLabel", "Selection Edits"));
229   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_SelectAll, CommandList))
232   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_ExpandToConnected, CommandList))
235   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_Invert, CommandList))
238   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_InvertConnected, CommandList))
241   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_Expand, CommandList))
244   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().BeginSelectionAction_Contract, CommandList))
251   Объявляет — FToolMenuSection& LocalFrameModeSection = Submenu->FindOrAddSection("Local Frame Mode", LOCTEXT("LocalFrameModeLabel", "Local Frame Mode"));
253   Вызывает LocalFrameModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FModelingToolsManagerCommands::Get().SelectionLocalFrameMode_Geometry, CommandList))
256   Вызывает LocalFrameModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FModelingToolsManagerCommands::Get().SelectionLocalFrameMode_Object, CommandList))
263   Объявляет — FToolMenuSection& SelectionFilterSection = Submenu->FindOrAddSection("Selection Filters", LOCTEXT("SelectionFiltersLabel", "Selection Filters"));
265   Вызывает SelectionFilterSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FModelingToolsManagerCommands::Get().SelectionHitBackFaces, CommandList))
272   Объявляет — FToolMenuSection& IsolationSection = Submenu->FindOrAddSection("Geometry Isolation", LOCTEXT("GeometryIsolationLabel", "Geometry Isolation"));
274   Вызывает IsolationSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().IsolateSelection, CommandList))
277   Вызывает IsolationSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().HideSelection, CommandList))
280   Вызывает IsolationSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().ShowFullMesh, CommandList))
287   Объявляет — FToolMenuSection& SoftSelectionSection = Submenu->FindOrAddSection("Soft Selection", LOCTEXT("SoftSelectionLabel", "Soft Selection"));
289   Вызывает SoftSelectionSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FModelingToolsManagerCommands::Get().SelectionEnableSoftSelection, CommandList))
292   Объявляет — const TSharedRef<SWidget> SoftSelectionRadiusWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.9f) [ SNew(SSpinBox<double>) .MinValue(0.0f) .Value_Lambda( [WeakEdMode]() -> double { const UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr; return SelectionManager ? SelectionManager->GetSoftSelectionRadius() : 0.0; }) .OnValueChanged_Lambda( [WeakEdMode](double InValue) { UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr; if (SelectionManager) { SelectionManager->SetSoftSelectionRadius(InValue); } }) ] + SHorizontalBox::Slot() .FillWidth(0.1f);
318   Вызывает SoftSelectionSection.AddEntry( FToolMenuEntry::InitWidget( "SoftSelectionRadius", SoftSelectionRadiusWidget, LOCTEXT("SoftSelectionRadiusLabel", "Radius")))
324   Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS auto GetSoftSelectionDistanceModeText = [](IGeometrySelector::ESoftSelectionDistanceMode InMode) -> FText { switch (InMode) { case IGeometrySelector::ESoftSelectionDistanceMode::Volume: return LOCTEXT("SoftSelectionDistanceModeVolume", "Volume"); case IGeometrySelector::ESoftSelectionDistanceMode::Surface: default: return LOCTEXT("SoftSelectionDistanceModeSurface", "Surface"); } };
336   Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS const TSharedRef<SWidget> SoftSelectionDistanceModeWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.9f) [ SNew(SComboButton) .OnGetMenuContent_Lambda([WeakEdMode, GetSoftSelectionDistanceModeText]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS auto AddModeEntry = [&MenuBuilder, WeakEdMode, GetSoftSelectionDistanceModeText](IGeometrySelector::ESoftSelectionDistanceMode InMode) { MenuBuilder.AddMenuEntry( GetSoftSelectionDistanceModeText(InMode), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakEdMode, InMode]() { UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr; if (SelectionManager) { SelectionManager->SetSoftSelectionDistanceMode(InMode); } })), NAME_None, EUserInterfaceActionType::None); }; AddModeEntry(IGeometrySelector::ESoftSelectionDistanceMode::Surface); AddModeEntry(IGeometrySelector::ESoftSelectionDistanceMode::Volume); PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(STextBlock) .Text_Lambda( [WeakEdMode, GetSoftSelectionDistanceModeText]() -> FText { PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS const UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr; if (!SelectionManager) { return GetSoftSelectionDistanceModeText(IGeometrySelector::ESoftSelectionDistanceMode::Surface); } return GetSoftSelectionDistanceModeText(SelectionManager->GetSoftSelectionDistanceMode()); PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS }) ] ] + SHorizontalBox::Slot() .FillWidth(0.1f);
392   Вызывает SoftSelectionSection.AddEntry( FToolMenuEntry::InitWidget( "SoftSelectionDistanceMode", SoftSelectionDistanceModeWidget, LOCTEXT("SoftSelectionDistanceModeLabel", "Mode")))
401   Объявляет — FToolMenuSection& MorphTargetSection = Submenu->FindOrAddSection("Morph Target", LOCTEXT("MorphTargetLabel", "Morph Target"));
403   Вызывает MorphTargetSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().MirrorEditingMorphTarget, CommandList))
406   Вызывает MorphTargetSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FSkeletalMeshModelingToolsCommands::Get().FlipEditingMorphTarget, CommandList))
```

<a id="sym-97993"></a>

## UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40802

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 207 · function

```
UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40802(const TSharedPtr<FUICommandInfo>& Command)
```

Лямбда AST · строки 207–211

```
206 Захват лямбды — [&CommandList, &MeshElementSelectionOptionsSection]
208 Объявляет — FToolMenuEntry MESMode = FToolMenuEntry::InitMenuEntryWithCommandList(Command, CommandList);
209 Вызывает MESMode.SetShowInToolbarTopLevel(true)
210 Вызывает MeshElementSelectionOptionsSection.AddEntry(MESMode)
```

<a id="sym-97994"></a>

## UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40902

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 301 · function

```
double UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40902()
```

Лямбда AST · строки 301–304

```
300 Захват лямбды — [WeakEdMode]
302 Объявляет — const UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr;
303 Возвращает SelectionManager ? SelectionManager->GetSoftSelectionRadius() : 0.0
```

<a id="sym-97995"></a>

## UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40a02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 307 · function

```
UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40a02(double InValue)
```

Лямбда AST · строки 307–313

```
306 Захват лямбды — [WeakEdMode]
308 Объявляет — UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr;
309 Если (SelectionManager)
311   Вызывает SelectionManager->SetSoftSelectionRadius(InValue)
```

<a id="sym-97996"></a>

## UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40b02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 326 · function

```
FText UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40b02(IGeometrySelector::ESoftSelectionDistanceMode InMode)
```

Лямбда AST · строки 326–335

```
325 Захват лямбды — []
327 Выбор ветви — switch (InMode)
329   Ветка IGeometrySelector::ESoftSelectionDistanceMode::Volume
330     Возвращает LOCTEXT("SoftSelectionDistanceModeVolume", "Volume")
331   Ветка IGeometrySelector::ESoftSelectionDistanceMode::Surface
332   Ветка default
333     Возвращает LOCTEXT("SoftSelectionDistanceModeSurface", "Surface")
```

<a id="sym-97997"></a>

## UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40c02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 345 · function

```
TSharedRef<SWidget> UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40c02()
```

Лямбда AST с фрагментами · строки 345–372

```
344 Захват лямбды — [WeakEdMode, GetSoftSelectionDistanceModeText]
346 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
348 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS auto AddModeEntry = [&MenuBuilder, WeakEdMode, GetSoftSelectionDistanceModeText](IGeometrySelector::ESoftSelectionDistanceMode InMode) { MenuBuilder.AddMenuEntry( GetSoftSelectionDistanceModeText(InMode), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakEdMode, InMode]() { UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr; if (SelectionManager) { SelectionManager->SetSoftSelectionDistanceMode(InMode); } })), NAME_None, EUserInterfaceActionType::None); };
367 Вызывает AddModeEntry(IGeometrySelector::ESoftSelectionDistanceMode::Surface)
368 Вызывает AddModeEntry(IGeometrySelector::ESoftSelectionDistanceMode::Volume)
369 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS return MenuBuilder.MakeWidget();
```

<a id="sym-97998"></a>

## UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40c02::__anonc49bc5b40d02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 350 · function

```
UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40c02::__anonc49bc5b40d02(IGeometrySelector::ESoftSelectionDistanceMode InMode)
```

Лямбда AST · строки 350–365

```
349 Захват лямбды — [&MenuBuilder, WeakEdMode, GetSoftSelectionDistanceModeText]
351 Вызывает MenuBuilder.AddMenuEntry( GetSoftSelectionDistanceModeText(InMode), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakEdMode, InMode]() { UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr; if (SelectionManager) { SelectionManager->SetSoftSelectionDistanceMode(InMode); } })), NAME_None, EUserInterfaceActionType::None)
```

<a id="sym-97999"></a>

## UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40c02::__anonc49bc5b40d02::__anonc49bc5b40e02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 356 · function

```
UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40c02::__anonc49bc5b40d02::__anonc49bc5b40e02()
```

Лямбда AST · строки 356–362

```
355 Захват лямбды — [WeakEdMode, InMode]
357 Объявляет — UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr;
358 Если (SelectionManager)
360   Вызывает SelectionManager->SetSoftSelectionDistanceMode(InMode)
```

<a id="sym-98000"></a>

## UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40f02

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 377 · function

```
FText UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b40702::__anonc49bc5b40f02()
```

Лямбда AST с фрагментами · строки 377–386

```
376 Захват лямбды — [WeakEdMode, GetSoftSelectionDistanceModeText]
378 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS const UGeometrySelectionManager* const SelectionManager = WeakEdMode.IsValid() ? WeakEdMode->GetSelectionManager() : nullptr;
380 Если (!SelectionManager)
382   Возвращает GetSoftSelectionDistanceModeText(IGeometrySelector::ESoftSelectionDistanceMode::Surface)
384 Возвращает GetSoftSelectionDistanceModeText(SelectionManager->GetSoftSelectionDistanceMode())
385 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

