# Записи 82001–83000

[По модулям](README.md) · [Предыдущий том](symbols-0082.md) · [Следующий том](symbols-0084.md)

<a id="sym-82001"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateUniqueCurveGroupName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 84 · prototype

```
UE_API FName UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateUniqueCurveGroupName() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81853)

Комментарий исходника

```
Generate a unique name for a curve group.
@return The unique name.
```

<a id="sym-82002"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::RemoveNonExistingMaskInfos

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 89 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::RemoveNonExistingMaskInfos()
```

[Разбор связанной реализации](symbols-0082.md#sym-81862)

Комментарий исходника

```
Remove mask infos for bones that do not exist in the bone include list.
```

<a id="sym-82003"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::ResetBoneMaskInfos

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 92 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::ResetBoneMaskInfos()
```

[Разбор связанной реализации](symbols-0082.md#sym-81854)

Комментарий исходника

```
Clear all bone mask infos.
```

<a id="sym-82004"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::ResetBoneGroupMaskInfos

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 95 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::ResetBoneGroupMaskInfos()
```

[Разбор связанной реализации](symbols-0082.md#sym-81855)

Комментарий исходника

```
Clear all bone group mask infos.
```

<a id="sym-82005"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneMaskInfos

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 107 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneMaskInfos(int32 HierarchyDepth)
```

[Разбор связанной реализации](symbols-0082.md#sym-81859)

Комментарий исходника

```
Generate bone mask infos for all bones in the bone input list.
Use a specific hierarchy depth for this, which defines how deep up and down the hierarchy we should traverse for each specific bone.
Imagine we generate the mask for a bone in a chain of bones. We look at all vertices skinned to this bone, and include those vertices in the mask.
With a hierarchy depth of 1, include all vertices skinned to its parent bone as well as to its child bone.
With a hierarchy depth of 2 we also include the parent of the parent and the child of the child if it exists.
We always want the mask to be large enough, otherwise if say skin stretches a lot, we will not capture the vertex deltas for those vertices far away from the bone, which can cause issues.
However we don't want the mask to be too large either, as that costs performance and memory usage.
@param HierarchyDepth The hierarchy depth to use, which should be a value of 1 or above.
```

<a id="sym-82006"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneGroupMaskInfos

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 115 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneGroupMaskInfos(int32 HierarchyDepth)
```

[Разбор связанной реализации](symbols-0082.md#sym-81860)

Комментарий исходника

```
Generate the mask infos for all bone groups. 
Look at the GenerateBoneMaskInfos method for a detailed description of the HierarchyDepth.
@param HierarchyDepth The hierarchy depth to use, which should be a value of 1 or above.
@see GenerateBoneMaskInfos
```

<a id="sym-82007"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneMaskInfo

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 124 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneMaskInfo(int32 InputInfoBoneIndex,int32 HierarchyDepth)
```

[Разбор связанной реализации](symbols-0082.md#sym-81857)

Комментарий исходника

```
Generate the mask info for a given bone.
Look at the GenerateBoneMaskInfos method for a detailed description of the HierarchyDepth.
@param InputInfoBoneIndex The bone index inside the input info object.
@param HierarchyDepth The hierarchy depth to use, which should be a value of 1 or above.
@see GenerateBoneMaskInfos
```

<a id="sym-82008"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneGroupMaskInfo

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 133 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::GenerateBoneGroupMaskInfo(int32 InputInfoBoneGroupIndex,int32 HierarchyDepth)
```

[Разбор связанной реализации](symbols-0082.md#sym-81858)

Комментарий исходника

```
Generate the mask info for a given bone group.
Look at the GenerateBoneMaskInfos method for a detailed description of the HierarchyDepth.
@param InputInfoBoneIndex The bone index inside the input info object.
@param HierarchyDepth The hierarchy depth to use, which should be a value of 1 or above.
@see GenerateBoneMaskInfos
```

<a id="sym-82009"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::SetMaskVisualizationItemIndex

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 141 · function

```
void UE::NeuralMorphModel::FNeuralMorphEditorModel::SetMaskVisualizationItemIndex(int32 InMaskVizItemIndex)
```

Выполняет присваивание MaskVizItemIndex из InMaskVizItemIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в MaskVizItemIndex значение InMaskVizItemIndex
```

<a id="sym-82010"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::GetMaskVisualizationItemIndex

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 149 · function

```
int32 UE::NeuralMorphModel::FNeuralMorphEditorModel::GetMaskVisualizationItemIndex() const
```

AST · строки 149–149

```
149 Возвращает MaskVizItemIndex
```

<a id="sym-82011"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::DebugDrawItemMask

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 158 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::DebugDrawItemMask(FPrimitiveDrawInterface * PDI,int32 MaskItemIndex,const FVector & DrawOffset)
```

[Разбор связанной реализации](symbols-0082.md#sym-81863)

Комментарий исходника

```
Draw the mask for a given item. An item can be a bone, curve or anything else that has a mask.
@param PDI The debug draw interface.
@param MaskItemIndex The item index. The valid range on default is [0..NumEditorInfoBones + NumEditorInfoCurves - 1]. The curves are attached after the bones.
       So if you have 10 bones, and 5 curves, and the MaskItemIndex is value 12, it will draw the mask for the third curve, because items [0..9] would be for the bones, and [10..14] for the curves.
@param DrawOffset The offset in world space units to draw the mask at.
```

<a id="sym-82012"></a>

## UE::NeuralMorphModel::FNeuralMorphEditorModel::AddTwistBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorModel.h, строка 170 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphEditorModel::AddTwistBones(const FReferenceSkeleton & RefSkel,TArray<int32> & SkelBoneIndices)
```

[Разбор связанной реализации](symbols-0082.md#sym-81856)

Комментарий исходника

```
Add child twist bones to the list of skeletal bone indices.
This will iterate over all bones inside the SkelBoneIndices array and check if there are direct child nodes inside the ref skeleton that contain
the substring "twist" inside their name. If so, that bone will be added to the SkelBoneIndices array as well.
The "twist" string is case-insensitive. The "twist" string can be configured on a per project basis inside the UNeuralMorphModel::TwistBoneSubString property, which 
is exposed in the per project .ini file. On default this value is "twist".
@param RefSkel The reference skeleton we use to find child nodes.
@param SkelBoneIndices The input and output array of indices inside the reference skeleton. This method potentially adds new entries to this array.
```

<a id="sym-82013"></a>

## UNeuralMorphEditorProjectSettings::Get

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorProjectSettings.h, строка 19 · prototype

```
UE_API const UNeuralMorphEditorProjectSettings * UNeuralMorphEditorProjectSettings::Get()
```

[Разбор связанной реализации](symbols-0082.md#sym-81865)

<a id="sym-82014"></a>

## UNeuralMorphEditorProjectSettings::GetContainerName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorProjectSettings.h, строка 22 · function

```
FName UNeuralMorphEditorProjectSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FName("Project")
```

<a id="sym-82015"></a>

## UNeuralMorphEditorProjectSettings::GetCategoryName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorProjectSettings.h, строка 23 · function

```
FName UNeuralMorphEditorProjectSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает FName("Plugins")
```

<a id="sym-82016"></a>

## UNeuralMorphEditorProjectSettings::GetSectionName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorProjectSettings.h, строка 24 · function

```
FName UNeuralMorphEditorProjectSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "Neural Morph Model". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает FName("Neural Morph Model")
```

<a id="sym-82017"></a>

## UNeuralMorphEditorProjectSettings::GetSectionText

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorProjectSettings.h, строка 26 · prototype

```
UE_API FText UNeuralMorphEditorProjectSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81866)

<a id="sym-82018"></a>

## UNeuralMorphEditorProjectSettings::GetSectionDescription

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphEditorProjectSettings.h, строка 27 · prototype

```
UE_API FText UNeuralMorphEditorProjectSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81867)

<a id="sym-82019"></a>

## UE::NeuralMorphModel::FNeuralMorphModelDetails::MakeInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphModelDetails.h, строка 23 · prototype

```
UE_API TSharedRef<IDetailCustomization> UE::NeuralMorphModel::FNeuralMorphModelDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0082.md#sym-81868)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-82020"></a>

## UE::NeuralMorphModel::FNeuralMorphModelDetails::CustomizeDetails

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphModelDetails.h, строка 26 · prototype

```
UE_API void UE::NeuralMorphModel::FNeuralMorphModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0082.md#sym-81869)

Комментарий исходника

```
ILayoutDetails overrides.
```

<a id="sym-82021"></a>

## UE::NeuralMorphModel::FNeuralMorphModelVizSettingsDetails::MakeInstance

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphModelVizSettingsDetails.h, строка 20 · function

```
TSharedRef<IDetailCustomization> UE::NeuralMorphModel::FNeuralMorphModelVizSettingsDetails::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShareable(new FNeuralMorphModelVizSettingsDetails())
```

<a id="sym-82022"></a>

## UNeuralMorphTrainingModel::Init

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphTrainingModel.h, строка 23 · prototype

```
UE_API void UNeuralMorphTrainingModel::Init(UE::MLDeformer::FMLDeformerEditorModel * InEditorModel)
```

[Разбор связанной реализации](symbols-0082.md#sym-81874)

<a id="sym-82023"></a>

## UNeuralMorphTrainingModel::Train

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphTrainingModel.h, строка 31 · prototype

```
UE_API int32 UNeuralMorphTrainingModel::Train() const
```

Явное объявление · строки 31–31

```
31 Объявляет событие UNeuralMorphTrainingModel::Train для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-82024"></a>

## UNeuralMorphTrainingModel::GetNumBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphTrainingModel.h, строка 34 · prototype

```
UE_API int32 UNeuralMorphTrainingModel::GetNumBoneGroups() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81875)

<a id="sym-82025"></a>

## UNeuralMorphTrainingModel::GetNumCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphTrainingModel.h, строка 37 · prototype

```
UE_API int32 UNeuralMorphTrainingModel::GetNumCurveGroups() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81876)

<a id="sym-82026"></a>

## UNeuralMorphTrainingModel::GenerateBoneGroupIndices

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphTrainingModel.h, строка 40 · prototype

```
UE_API TArray<int32> UNeuralMorphTrainingModel::GenerateBoneGroupIndices() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81877)

<a id="sym-82027"></a>

## UNeuralMorphTrainingModel::GenerateCurveGroupIndices

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphTrainingModel.h, строка 43 · prototype

```
UE_API TArray<int32> UNeuralMorphTrainingModel::GenerateCurveGroupIndices() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81878)

<a id="sym-82028"></a>

## UNeuralMorphTrainingModel::GetMorphTargetMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/NeuralMorphTrainingModel.h, строка 46 · prototype

```
UE_API TArray<float> UNeuralMorphTrainingModel::GetMorphTargetMasks() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81879)

<a id="sym-82029"></a>

## UE::NeuralMorphModel::FNeuralMorphBoneGroupsCommands::FNeuralMorphBoneGroupsCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 29 · prototype

```
UE::NeuralMorphModel::FNeuralMorphBoneGroupsCommands::FNeuralMorphBoneGroupsCommands()
```

[Разбор связанной реализации](symbols-0082.md#sym-81880)

<a id="sym-82030"></a>

## UE::NeuralMorphModel::FNeuralMorphBoneGroupsCommands::RegisterCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 30 · prototype

```
void UE::NeuralMorphModel::FNeuralMorphBoneGroupsCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0082.md#sym-81881)

<a id="sym-82031"></a>

## UE::NeuralMorphModel::FNeuralMorphBoneGroupsTreeElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 46 · prototype

```
TSharedRef<ITableRow> UE::NeuralMorphModel::FNeuralMorphBoneGroupsTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FNeuralMorphBoneGroupsTreeElement> InTreeElement,TSharedPtr<SNeuralMorphBoneGroupsWidget> InTreeWidget)
```

[Разбор связанной реализации](symbols-0082.md#sym-81896)

<a id="sym-82032"></a>

## UE::NeuralMorphModel::FNeuralMorphBoneGroupsTreeElement::IsGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 48 · function

```
bool UE::NeuralMorphModel::FNeuralMorphBoneGroupsTreeElement::IsGroup() const
```

Результат определяет оператор != для левого операнда GroupIndex и правого операнда INDEX_NONE.

AST · строки 48–48

```
48 Возвращает GroupIndex != INDEX_NONE
```

<a id="sym-82033"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsTreeRowWidget::Construct

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 64 · prototype

```
void UE::NeuralMorphModel::SNeuralMorphBoneGroupsTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FNeuralMorphBoneGroupsTreeElement> InTreeElement,TSharedPtr<SNeuralMorphBoneGroupsWidget> InTreeView)
```

[Разбор связанной реализации](symbols-0082.md#sym-81903)

<a id="sym-82034"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsTreeRowWidget::GetName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 68 · prototype

```
FText UE::NeuralMorphModel::SNeuralMorphBoneGroupsTreeRowWidget::GetName() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81905)

<a id="sym-82035"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 78 · function

```
UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::SLATE_BEGIN_ARGS(SNeuralMorphBoneGroupsWidget)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-82036"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::SLATE_ARGUMENT

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 79 · prototype

```
UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::SLATE_ARGUMENT(FNeuralMorphEditorModel *,EditorModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-82037"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::BindCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 84 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::BindCommands(TSharedPtr<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0082.md#sym-81882)

<a id="sym-82038"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::Refresh

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 85 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::Refresh(bool bBroadcastPropertyChanged=false)
```

[Разбор связанной реализации](symbols-0082.md#sym-81907)

<a id="sym-82039"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetSectionTitle

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 87 · prototype

```
UE_API FText UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81908)

<a id="sym-82040"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetNumSelectedGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 88 · prototype

```
UE_API int32 UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetNumSelectedGroups() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81894)

<a id="sym-82041"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetInputWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 89 · prototype

```
UE_API TSharedPtr<UE::MLDeformer::SMLDeformerInputWidget> UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetInputWidget() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81909)

<a id="sym-82042"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::AddElement

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 92 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::AddElement(TSharedPtr<FNeuralMorphBoneGroupsTreeElement> Element,TSharedPtr<FNeuralMorphBoneGroupsTreeElement> ParentElement)
```

[Разбор связанной реализации](symbols-0082.md#sym-81895)

<a id="sym-82043"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 93 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::HandleGetChildrenForTree(TSharedPtr<FNeuralMorphBoneGroupsTreeElement> InItem,TArray<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0082.md#sym-81898)

<a id="sym-82044"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnSelectionChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 94 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnSelectionChanged(TSharedPtr<FNeuralMorphBoneGroupsTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0082.md#sym-81884)

<a id="sym-82045"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetRootElements

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 95 · prototype

```
UE_API const TArray<TSharedPtr<FNeuralMorphBoneGroupsTreeElement>> & UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::GetRootElements() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81910)

<a id="sym-82046"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnKeyDown

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 96 · prototype

```
UE_API FReply UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0082.md#sym-81900)

<a id="sym-82047"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 97 · prototype

```
UE_API TSharedRef<ITableRow> UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::MakeTableRowWidget(TSharedPtr<FNeuralMorphBoneGroupsTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0082.md#sym-81897)

<a id="sym-82048"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::CreateContextMenuWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 98 · prototype

```
UE_API TSharedPtr<SWidget> UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::CreateContextMenuWidget() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81885)

<a id="sym-82049"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::UpdateTreeElements

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 100 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::UpdateTreeElements()
```

[Разбор связанной реализации](symbols-0082.md#sym-81899)

<a id="sym-82050"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::RefreshTree

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 101 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::RefreshTree(bool bBroadcastPropertyChanged)
```

[Разбор связанной реализации](symbols-0082.md#sym-81901)

<a id="sym-82051"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::BroadcastModelPropertyChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 102 · prototype

```
UE_API bool UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::BroadcastModelPropertyChanged(const FName PropertyName)
```

[Разбор связанной реализации](symbols-0082.md#sym-81906)

<a id="sym-82052"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::CreateContextWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 103 · prototype

```
UE_API TSharedPtr<SWidget> UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::CreateContextWidget() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81902)

<a id="sym-82053"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnCopyBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 105 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnCopyBoneGroups() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81886)

<a id="sym-82054"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnPasteBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 106 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnPasteBoneGroups()
```

[Разбор связанной реализации](symbols-0082.md#sym-81887)

<a id="sym-82055"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnCreateBoneGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 108 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnCreateBoneGroup()
```

[Разбор связанной реализации](symbols-0082.md#sym-81888)

<a id="sym-82056"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnDeleteSelectedItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 109 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnDeleteSelectedItems()
```

[Разбор связанной реализации](symbols-0082.md#sym-81889)

<a id="sym-82057"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnClearBoneGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 110 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnClearBoneGroups()
```

[Разбор связанной реализации](symbols-0082.md#sym-81892)

<a id="sym-82058"></a>

## UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnAddBoneToGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphBoneGroupsWidget.h, строка 111 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphBoneGroupsWidget::OnAddBoneToGroup()
```

[Разбор связанной реализации](symbols-0082.md#sym-81893)

<a id="sym-82059"></a>

## UE::NeuralMorphModel::FNeuralMorphCurveGroupsCommands::FNeuralMorphCurveGroupsCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 30 · prototype

```
UE::NeuralMorphModel::FNeuralMorphCurveGroupsCommands::FNeuralMorphCurveGroupsCommands()
```

[Разбор связанной реализации](symbols-0082.md#sym-81911)

<a id="sym-82060"></a>

## UE::NeuralMorphModel::FNeuralMorphCurveGroupsCommands::RegisterCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 31 · prototype

```
void UE::NeuralMorphModel::FNeuralMorphCurveGroupsCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0082.md#sym-81912)

<a id="sym-82061"></a>

## UE::NeuralMorphModel::FNeuralMorphCurveGroupsTreeElement::MakeTreeRowWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 47 · prototype

```
TSharedRef<ITableRow> UE::NeuralMorphModel::FNeuralMorphCurveGroupsTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FNeuralMorphCurveGroupsTreeElement> InTreeElement,TSharedPtr<SNeuralMorphCurveGroupsWidget> InTreeWidget)
```

[Разбор связанной реализации](symbols-0082.md#sym-81926)

<a id="sym-82062"></a>

## UE::NeuralMorphModel::FNeuralMorphCurveGroupsTreeElement::IsGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 49 · function

```
bool UE::NeuralMorphModel::FNeuralMorphCurveGroupsTreeElement::IsGroup() const
```

Результат определяет оператор != для левого операнда GroupIndex и правого операнда INDEX_NONE.

AST · строки 49–49

```
49 Возвращает GroupIndex != INDEX_NONE
```

<a id="sym-82063"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsTreeRowWidget::Construct

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 65 · prototype

```
void UE::NeuralMorphModel::SNeuralMorphCurveGroupsTreeRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FNeuralMorphCurveGroupsTreeElement> InTreeElement,TSharedPtr<SNeuralMorphCurveGroupsWidget> InTreeView)
```

[Разбор связанной реализации](symbols-0082.md#sym-81933)

<a id="sym-82064"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsTreeRowWidget::GetName

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 69 · prototype

```
FText UE::NeuralMorphModel::SNeuralMorphCurveGroupsTreeRowWidget::GetName() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81935)

<a id="sym-82065"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 79 · function

```
UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::SLATE_BEGIN_ARGS(SNeuralMorphCurveGroupsWidget)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-82066"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::SLATE_ARGUMENT

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 80 · prototype

```
UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::SLATE_ARGUMENT(FNeuralMorphEditorModel *,EditorModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-82067"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::BindCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 85 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::BindCommands(TSharedPtr<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0082.md#sym-81913)

<a id="sym-82068"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::Refresh

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 86 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::Refresh(bool bBroadcastPropertyChanged=false)
```

[Разбор связанной реализации](symbols-0082.md#sym-81939)

<a id="sym-82069"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetSectionTitle

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 88 · prototype

```
UE_API FText UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81938)

<a id="sym-82070"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetNumSelectedGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 89 · prototype

```
UE_API int32 UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetNumSelectedGroups() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81937)

<a id="sym-82071"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetInputWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 90 · prototype

```
UE_API TSharedPtr<UE::MLDeformer::SMLDeformerInputWidget> UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetInputWidget() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81940)

<a id="sym-82072"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::AddElement

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 93 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::AddElement(TSharedPtr<FNeuralMorphCurveGroupsTreeElement> Element,TSharedPtr<FNeuralMorphCurveGroupsTreeElement> ParentElement)
```

[Разбор связанной реализации](symbols-0082.md#sym-81925)

<a id="sym-82073"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::HandleGetChildrenForTree

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 94 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::HandleGetChildrenForTree(TSharedPtr<FNeuralMorphCurveGroupsTreeElement> InItem,TArray<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0082.md#sym-81928)

<a id="sym-82074"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnSelectionChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 95 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnSelectionChanged(TSharedPtr<FNeuralMorphCurveGroupsTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0082.md#sym-81915)

<a id="sym-82075"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetRootElements

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 96 · prototype

```
UE_API const TArray<TSharedPtr<FNeuralMorphCurveGroupsTreeElement>> & UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::GetRootElements() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81941)

<a id="sym-82076"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnKeyDown

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 97 · prototype

```
UE_API FReply UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0082.md#sym-81930)

<a id="sym-82077"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::MakeTableRowWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 98 · prototype

```
UE_API TSharedRef<ITableRow> UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::MakeTableRowWidget(TSharedPtr<FNeuralMorphCurveGroupsTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0082.md#sym-81927)

<a id="sym-82078"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::CreateContextMenuWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 99 · prototype

```
UE_API TSharedPtr<SWidget> UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::CreateContextMenuWidget() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81918)

<a id="sym-82079"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::UpdateTreeElements

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 101 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::UpdateTreeElements()
```

[Разбор связанной реализации](symbols-0082.md#sym-81929)

<a id="sym-82080"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::RefreshTree

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 102 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::RefreshTree(bool bBroadcastPropertyChanged)
```

[Разбор связанной реализации](symbols-0082.md#sym-81931)

<a id="sym-82081"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::BroadcastModelPropertyChanged

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 103 · prototype

```
UE_API bool UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::BroadcastModelPropertyChanged(const FName PropertyName)
```

[Разбор связанной реализации](symbols-0082.md#sym-81936)

<a id="sym-82082"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::CreateContextWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 104 · prototype

```
UE_API TSharedPtr<SWidget> UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::CreateContextWidget() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81932)

<a id="sym-82083"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnCopyCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 106 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnCopyCurveGroups() const
```

[Разбор связанной реализации](symbols-0082.md#sym-81916)

<a id="sym-82084"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnPasteCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 107 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnPasteCurveGroups()
```

[Разбор связанной реализации](symbols-0082.md#sym-81917)

<a id="sym-82085"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnCreateCurveGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 109 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnCreateCurveGroup()
```

[Разбор связанной реализации](symbols-0082.md#sym-81919)

<a id="sym-82086"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnDeleteSelectedItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 110 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnDeleteSelectedItems()
```

[Разбор связанной реализации](symbols-0082.md#sym-81920)

<a id="sym-82087"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnClearCurveGroups

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 111 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnClearCurveGroups()
```

[Разбор связанной реализации](symbols-0082.md#sym-81923)

<a id="sym-82088"></a>

## UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnAddCurveToGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphCurveGroupsWidget.h, строка 112 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphCurveGroupsWidget::OnAddCurveToGroup()
```

[Разбор связанной реализации](symbols-0082.md#sym-81924)

<a id="sym-82089"></a>

## UE::NeuralMorphModel::FNeuralMorphInputWidgetCommands::FNeuralMorphInputWidgetCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 33 · prototype

```
UE::NeuralMorphModel::FNeuralMorphInputWidgetCommands::FNeuralMorphInputWidgetCommands()
```

[Разбор связанной реализации](symbols-0082.md#sym-81942)

<a id="sym-82090"></a>

## UE::NeuralMorphModel::FNeuralMorphInputWidgetCommands::RegisterCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 34 · prototype

```
void UE::NeuralMorphModel::FNeuralMorphInputWidgetCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0082.md#sym-81943)

<a id="sym-82091"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::SLATE_BEGIN_ARGS

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 54 · function

```
UE::NeuralMorphModel::SNeuralMorphInputWidget::SLATE_BEGIN_ARGS(SNeuralMorphInputWidget)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-82092"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::SLATE_ARGUMENT

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 55 · prototype

```
UE::NeuralMorphModel::SNeuralMorphInputWidget::SLATE_ARGUMENT(UE::MLDeformer::FMLDeformerEditorModel *,EditorModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-82093"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::Refresh

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 61 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::Refresh()
```

[Разбор связанной реализации](symbols-0082.md#sym-81946)

Комментарий исходника

```
SMLDeformerInputWidget overrides.
```

<a id="sym-82094"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBonesMenuItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 62 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBonesMenuItems(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0082.md#sym-81953)

<a id="sym-82095"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBonesPlusIconMenuItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 63 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBonesPlusIconMenuItems(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0082.md#sym-81954)

<a id="sym-82096"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddInputBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 64 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddInputBones(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0082.md#sym-81972)

<a id="sym-82097"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddInputCurves

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 65 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddInputCurves(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0082.md#sym-81973)

<a id="sym-82098"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddAnimatedBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 66 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddAnimatedBones()
```

[Разбор связанной реализации](symbols-0082.md#sym-81974)

<a id="sym-82099"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnClearInputBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 67 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnClearInputBones()
```

[Разбор связанной реализации](symbols-0082.md#sym-81955)

<a id="sym-82100"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnDeleteInputBones

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 68 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnDeleteInputBones(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0082.md#sym-81956)

<a id="sym-82101"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnDeleteInputCurves

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 69 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnDeleteInputCurves(const TArray<FName> & Names)
```

[Разбор связанной реализации](symbols-0082.md#sym-81957)

<a id="sym-82102"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputBone

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 70 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputBone(FName BoneName)
```

[Разбор связанной реализации](symbols-0082.md#sym-81964)

<a id="sym-82103"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputCurve

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 71 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputCurve(FName BoneName)
```

[Разбор связанной реализации](symbols-0082.md#sym-81965)

<a id="sym-82104"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddAnimatedCurves

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 72 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnAddAnimatedCurves()
```

[Разбор связанной реализации](symbols-0082.md#sym-81975)

<a id="sym-82105"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ClearSelectionForAllWidgetsExceptThis

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 73 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::ClearSelectionForAllWidgetsExceptThis(TSharedPtr<SWidget> ExceptThisWidget)
```

[Разбор связанной реализации](symbols-0082.md#sym-81968)

<a id="sym-82106"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::GetExtraBonePickerWidget

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 74 · prototype

```
UE_API TSharedPtr<SWidget> UE::NeuralMorphModel::SNeuralMorphInputWidget::GetExtraBonePickerWidget()
```

[Разбор связанной реализации](symbols-0082.md#sym-81969)

<a id="sym-82107"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBoneGroupsMenuItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 77 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBoneGroupsMenuItems(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0082.md#sym-81958)

<a id="sym-82108"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBoneGroupsPlusIconMenuItems

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 78 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::AddInputBoneGroupsPlusIconMenuItems(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0082.md#sym-81959)

<a id="sym-82109"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputBoneGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 80 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputBoneGroup(TSharedPtr<FNeuralMorphBoneGroupsTreeElement> Element)
```

[Разбор связанной реализации](symbols-0082.md#sym-81966)

<a id="sym-82110"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputCurveGroup

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 81 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::OnSelectInputCurveGroup(TSharedPtr<FNeuralMorphCurveGroupsTreeElement> Element)
```

[Разбор связанной реализации](symbols-0082.md#sym-81967)

<a id="sym-82111"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::GetBoneGroupsCommandList

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 83 · function

```
TSharedPtr<FUICommandList> UE::NeuralMorphModel::SNeuralMorphInputWidget::GetBoneGroupsCommandList() const
```

AST · строки 83–83

```
83 Возвращает BoneGroupsCommandList
```

<a id="sym-82112"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::GetCurveGroupsCommandList

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 84 · function

```
TSharedPtr<FUICommandList> UE::NeuralMorphModel::SNeuralMorphInputWidget::GetCurveGroupsCommandList() const
```

AST · строки 84–84

```
84 Возвращает CurveGroupsCommandList
```

<a id="sym-82113"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::GetHierarchyDepth

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 86 · function

```
int32 UE::NeuralMorphModel::SNeuralMorphInputWidget::GetHierarchyDepth() const
```

AST · строки 86–86

```
86 Возвращает HierarchyDepth
```

<a id="sym-82114"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::CreateBoneGroupsSection

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 89 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::CreateBoneGroupsSection()
```

[Разбор связанной реализации](symbols-0082.md#sym-81961)

<a id="sym-82115"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::CreateCurveGroupsSection

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 90 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::CreateCurveGroupsSection()
```

[Разбор связанной реализации](symbols-0082.md#sym-81963)

<a id="sym-82116"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetAllBoneMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 92 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetAllBoneMasks()
```

[Разбор связанной реализации](symbols-0082.md#sym-81947)

<a id="sym-82117"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetSelectedBoneMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 93 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetSelectedBoneMasks()
```

[Разбор связанной реализации](symbols-0082.md#sym-81948)

<a id="sym-82118"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ExpandBoneMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 94 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::ExpandBoneMasks()
```

[Разбор связанной реализации](symbols-0082.md#sym-81949)

<a id="sym-82119"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetAllBoneGroupMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 96 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetAllBoneGroupMasks()
```

[Разбор связанной реализации](symbols-0082.md#sym-81950)

<a id="sym-82120"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetSelectedBoneGroupMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 97 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::ResetSelectedBoneGroupMasks()
```

[Разбор связанной реализации](symbols-0082.md#sym-81951)

<a id="sym-82121"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ExpandBoneGroupMasks

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 98 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::ExpandBoneGroupMasks()
```

[Разбор связанной реализации](symbols-0082.md#sym-81952)

<a id="sym-82122"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneMask

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 100 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneMask()
```

[Разбор связанной реализации](symbols-0082.md#sym-81976)

<a id="sym-82123"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneGroupMask

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 101 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::ConfigureBoneGroupMask()
```

[Разбор связанной реализации](symbols-0082.md#sym-81978)

<a id="sym-82124"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::BindCommands

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 103 · prototype

```
UE_API void UE::NeuralMorphModel::SNeuralMorphInputWidget::BindCommands()
```

[Разбор связанной реализации](symbols-0082.md#sym-81944)

<a id="sym-82125"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ShowBoneGroupsManageContextMenu

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 104 · prototype

```
UE_API FReply UE::NeuralMorphModel::SNeuralMorphInputWidget::ShowBoneGroupsManageContextMenu()
```

[Разбор связанной реализации](symbols-0082.md#sym-81960)

<a id="sym-82126"></a>

## UE::NeuralMorphModel::SNeuralMorphInputWidget::ShowCurveGroupsManageContextMenu

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/Public/SNeuralMorphInputWidget.h, строка 105 · prototype

```
UE_API FReply UE::NeuralMorphModel::SNeuralMorphInputWidget::ShowCurveGroupsManageContextMenu()
```

[Разбор связанной реализации](symbols-0082.md#sym-81962)

<a id="sym-82127"></a>

## UVertexDeltaGraphDataInterface::GetPinDefinitions

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 24 · function

```
TArray<FOptimusCDIPinDefinition> UVertexDeltaGraphDataInterface::GetPinDefinitions() const
```

AST · строки 24–29

```
26 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
27 Вызывает Defs.Add({ "PositionDelta", "ReadPositionDelta", Optimus::DomainName::Vertex, "ReadNumVertices" })
28 Возвращает Defs
```

<a id="sym-82128"></a>

## UVertexDeltaGraphDataInterface::GetRequiredComponentClass

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 31 · function

```
TSubclassOf<UActorComponent> UVertexDeltaGraphDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UMLDeformerComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает UMLDeformerComponent::StaticClass()
```

<a id="sym-82129"></a>

## UVertexDeltaGraphDataInterface::GetSupportedInputs

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 36 · function

```
void UVertexDeltaGraphDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 36–46

```
38 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
42 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPositionDelta")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-82130"></a>

## SHADER_PARAMETER

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 49 · function

```
FVertexDeltaGraphDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Возвращает результат TEXT с аргументами "MLD Vertex Delta Model". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–58

```
57 Возвращает TEXT("MLD Vertex Delta Model")
```

<a id="sym-82131"></a>

## UVertexDeltaGraphDataInterface::GetShaderParameters

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 60 · function

```
void UVertexDeltaGraphDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

AST · строки 60–63

```
62 Вызывает InOutBuilder.AddNestedStruct<FVertexDeltaGraphDataInterfaceParameters>(UID)
```

<a id="sym-82132"></a>

## UVertexDeltaGraphDataInterface::GetShaderVirtualPath

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 67 · function

```
TCHAR const * UVertexDeltaGraphDataInterface::GetShaderVirtualPath() const
```

AST · строки 67–70

```
69 Возвращает TemplateFilePath
```

<a id="sym-82133"></a>

## UVertexDeltaGraphDataInterface::GetShaderHash

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 72 · function

```
void UVertexDeltaGraphDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 72–75

```
74 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-82134"></a>

## UVertexDeltaGraphDataInterface::GetHLSL

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 77 · function

```
void UVertexDeltaGraphDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 77–87

```
79 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
84 Объявляет — FString TemplateFile;
85 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
86 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-82135"></a>

## UVertexDeltaGraphDataInterface::CreateDataProvider

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 89 · function

```
UComputeDataProvider * UVertexDeltaGraphDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 89–94

```
91 Объявляет — UVertexDeltaGraphDataProvider* Provider = NewObject<UVertexDeltaGraphDataProvider>();
92 Записывает в Provider->DeformerComponent значение Cast<UMLDeformerComponent>(InBinding)
93 Возвращает Provider
```

<a id="sym-82136"></a>

## UVertexDeltaGraphDataProvider::GetRenderProxy

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 96 · function

```
FComputeDataProviderRenderProxy * UVertexDeltaGraphDataProvider::GetRenderProxy()
```

AST · строки 96–99

```
98 Возвращает new UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy(DeformerComponent)
```

<a id="sym-82137"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::FVertexDeltaGraphDataProviderProxy

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 103 · function

```
UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::FVertexDeltaGraphDataProviderProxy(UMLDeformerComponent * DeformerComponent)
```

AST · строки 103–133

```
105 Объявляет — using namespace UE::MLDeformer;
107 Объявляет — const UMLDeformerAsset* DeformerAsset = DeformerComponent ? DeformerComponent->GetDeformerAsset() : nullptr;
108 Объявляет — const UMLDeformerModel* Model = DeformerAsset ? DeformerAsset->GetModel() : nullptr;
109 Объявляет — UMLDeformerModelInstance* ModelInstance = DeformerComponent ? DeformerComponent->GetModelInstance() : nullptr;
110 Объявляет — const UVertexDeltaModel* VertexDeltaModel = Cast<UVertexDeltaModel>(Model);
112 Записывает в Weight значение 0.0f
113 Если (Model && VertexDeltaModel && ModelInstance && ModelInstance->GetSkeletalMeshComponent())
115   Записывает в VertexDeltaModelInstance значение Cast<UVertexDeltaModelInstance>(ModelInstance)
116   Если (VertexDeltaModelInstance)
118     Объявляет — USkinnedMeshComponent* SkinnedMeshComp = ModelInstance->GetSkeletalMeshComponent();
119     Если (SkinnedMeshComp && SkinnedMeshComp->IsRegistered())
121       Записывает в SceneInterface значение SkinnedMeshComp->GetScene()
122       Записывает в ComponentId значение SkinnedMeshComp->GetPrimitiveSceneId()
124     Записывает в NNEModelInstanceRDG значение VertexDeltaModelInstance->GetNNEModelInstanceRDG()
126     Если (NNEModelInstanceRDG)
128       Записывает в Weight значение DeformerComponent->GetWeight()
129       Записывает в VertexMapBufferSRV значение VertexDeltaModel->GetVertexMapBuffer().ShaderResourceViewRHI
```

<a id="sym-82138"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::IsValid

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 135 · function

```
bool UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 135–149

```
137 Если (InValidationData.ParameterStructSize != sizeof(FVertexDeltaGraphDataInterfaceParameters))
139   Возвращает false
142 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
143 Если (!SkeletalMeshObject || NNEModelInstanceRDG == nullptr || VertexMapBufferSRV == nullptr)
145   Возвращает false
148 Возвращает true
```

<a id="sym-82139"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::AllocateResources

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 152 · function

```
void UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 152–159

```
154 Если (VertexDeltaModelInstance && VertexDeltaModelInstance->IsValidForDataProvider())
156   Записывает в Buffer значение GraphBuilder.RegisterExternalBuffer(VertexDeltaModelInstance->GetOutputRDGBuffer())
157   Записывает в BufferSRV значение GraphBuilder.CreateSRV(Buffer, PF_R32_FLOAT)
```

<a id="sym-82140"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::GatherDispatchData

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDataInterface.cpp, строка 161 · function

```
void UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 161–175

```
163 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
164 Объявляет — const FSkeletalMeshRenderData& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
165 Объявляет — const FSkeletalMeshLODRenderData* LodRenderData = SkeletalMeshRenderData.GetPendingFirstLOD(0);
166 Объявляет — const TStridedView<FVertexDeltaGraphDataInterfaceParameters> ParameterArray = MakeStridedParameterView<FVertexDeltaGraphDataInterfaceParameters>(InDispatchData);
167 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
169   Объявляет — FVertexDeltaGraphDataInterfaceParameters& Parameters = ParameterArray[InvocationIndex];
170   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
171   Записывает в Parameters.Weight значение Weight
172   Записывает в Parameters.PositionDeltaBuffer значение BufferSRV
173   Записывает в Parameters.VertexMapBuffer значение VertexMapBufferSRV
```

<a id="sym-82141"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetPinDefinitions

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 26 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FOptimusCDIPinDefinition> UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetPinDefinitions() const
```

AST · строки 26–34

```
28 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
29 Вызывает Defs.Add({ "HeatMapMode", "ReadHeatMapMode" })
30 Вызывает Defs.Add({ "HeatMapMax", "ReadHeatMapMax" })
31 Вызывает Defs.Add({ "GroundTruthLerp", "ReadGroundTruthLerp" })
32 Вызывает Defs.Add({ "PositionGroundTruth", "ReadPositionGroundTruth", Optimus::DomainName::Vertex, "ReadNumVertices" })
33 Возвращает Defs
```

<a id="sym-82142"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetRequiredComponentClass

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 36 · function

```
TSubclassOf<UActorComponent> UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetRequiredComponentClass() const
```

Возвращает результат UMLDeformerComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает UMLDeformerComponent::StaticClass()
```

<a id="sym-82143"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetSupportedInputs

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 41 · function

```
void UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 41–63

```
43 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
47 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadHeatMapMode")) .AddReturnType(EShaderFundamentalType::Int)
51 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadHeatMapMax")) .AddReturnType(EShaderFundamentalType::Float)
55 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadGroundTruthLerp")) .AddReturnType(EShaderFundamentalType::Float)
59 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadPositionGroundTruth")) .AddReturnType(EShaderFundamentalType::Float, 3) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-82144"></a>

## SHADER_PARAMETER

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 66 · function

```
FVertexDeltaGraphDebugDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Возвращает результат TEXT с аргументами "MLD Vertex Delta Model Debug". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–78

```
77 Возвращает TEXT("MLD Vertex Delta Model Debug")
```

<a id="sym-82145"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderParameters

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 80 · function

```
void UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

AST · строки 80–83

```
82 Вызывает InOutBuilder.AddNestedStruct<FVertexDeltaGraphDebugDataInterfaceParameters>(UID)
```

<a id="sym-82146"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderVirtualPath

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 87 · function

```
TCHAR const * UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderVirtualPath() const
```

AST · строки 87–90

```
89 Возвращает TemplateFilePath
```

<a id="sym-82147"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderHash

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 92 · function

```
void UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 92–95

```
94 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-82148"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetHLSL

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 97 · function

```
void UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 97–107

```
99 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
104 Объявляет — FString TemplateFile;
105 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
106 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-82149"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::CreateDataProvider

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 109 · function

```
UComputeDataProvider * UDEPRECATED_VertexDeltaGraphDebugDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 109–125

```
111 Объявляет — UDEPRECATED_VertexDeltaGraphDebugDataProvider* Provider = NewObject<UDEPRECATED_VertexDeltaGraphDebugDataProvider>();
112 Записывает в Provider->DeformerComponent значение Cast<UMLDeformerComponent>(InBinding)
113 Если (Provider->DeformerComponent)
115   Записывает в Provider->DeformerAsset значение Provider->DeformerComponent->GetDeformerAsset()
118 Ветка препроцессора — #if WITH_EDITORONLY_DATA
119   Если (Provider->DeformerAsset != nullptr)
121     Вызывает Provider->Init()
124 Возвращает Provider
```

<a id="sym-82150"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataProvider::GetRenderProxy

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 127 · function

```
FComputeDataProviderRenderProxy * UDEPRECATED_VertexDeltaGraphDebugDataProvider::GetRenderProxy()
```

AST · строки 127–146

```
129 Ветка препроцессора — #if WITH_EDITORONLY_DATA
130   Если (DeformerComponent && DeformerAsset && DeformerComponent->GetModelInstance() && DeformerComponent->GetModelInstance()->IsValidForDataProvider())
132     Объявляет — UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy* Proxy = new UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy(DeformerComponent, DeformerAsset, this);
133     Объявляет — UMLDeformerModel* Model = DeformerAsset->GetModel();
134     Если (Model->GetVizSettings()->GetHeatMapMode() == EMLDeformerHeatMapMode::GroundTruth)
136       Объявляет — const float SampleTime = DeformerComponent->GetModelInstance()->GetSkeletalMeshComponent()->GetPosition();
137       Вызывает Model->SampleGroundTruthPositions(SampleTime, Proxy->GetGroundTruthPositions())
139     Вызывает Proxy->HandleZeroGroundTruthPositions()
140     Возвращает Proxy
145 Возвращает new FComputeDataProviderRenderProxy()
```

<a id="sym-82151"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::FVertexDeltaGraphDebugDataProviderProxy

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 151 · function

```
UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::FVertexDeltaGraphDebugDataProviderProxy(UMLDeformerComponent * DeformerComponent,UMLDeformerAsset * DeformerAsset,UDEPRECATED_VertexDeltaGraphDebugDataProvider * InProvider)
```

AST · строки 151–173

```
152 Инициализирует — : FComputeDataProviderRenderProxy()
154 Записывает в Provider значение InProvider
156 Если (DeformerComponent && DeformerAsset)
158   Объявляет — const UMLDeformerModel* Model = DeformerAsset->GetModel();
159   Объявляет — const UMLDeformerVizSettings* VizSettings = Model->GetVizSettings();
160   Объявляет — const UMLDeformerModelInstance* ModelInstance = DeformerComponent->GetModelInstance();
162   Объявляет — USkinnedMeshComponent* SkinnedMeshComp = ModelInstance->GetSkeletalMeshComponent();
163   Если (SkinnedMeshComp && SkinnedMeshComp->IsRegistered())
165     Записывает в SceneInterface значение SkinnedMeshComp->GetScene()
166     Записывает в ComponentId значение SkinnedMeshComp->GetPrimitiveSceneId()
168   Записывает в VertexMapBufferSRV значение Model->GetVertexMapBuffer().ShaderResourceViewRHI
169   Записывает в HeatMapMode значение static_cast<int32>(VizSettings->GetHeatMapMode())
170   Записывает в HeatMapMax значение 1.0f / FMath::Max(VizSettings->GetHeatMapMax(), 0.00001f)
171   Записывает в GroundTruthLerp значение VizSettings->GetGroundTruthLerp()
```

<a id="sym-82152"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::HandleZeroGroundTruthPositions

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 175 · function

```
void UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::HandleZeroGroundTruthPositions()
```

AST · строки 175–191

```
177 Если (GroundTruthPositions.Num() == 0)
181   Вызывает GroundTruthPositions.Add(FVector3f::ZeroVector)
184   Если (HeatMapMode == static_cast<int32>(EMLDeformerHeatMapMode::GroundTruth))
186     Записывает в HeatMapMode значение -1
187     Записывает в HeatMapMax значение 0.0f
188     Записывает в GroundTruthLerp значение 0.0f
```

<a id="sym-82153"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::IsValid

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 193 · function

```
bool UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 193–207

```
195 Если (InValidationData.ParameterStructSize != sizeof(FVertexDeltaGraphDebugDataInterfaceParameters))
197   Возвращает false
200 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
201 Если (!SkeletalMeshObject || VertexMapBufferSRV == nullptr)
203   Возвращает false
206 Возвращает true
```

<a id="sym-82154"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::AllocateResources

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 209 · function

```
void UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 209–214

```
211 Записывает в GroundTruthBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(float), 3 * GroundTruthPositions.Num()), TEXT("MLDeformer.GroundTruthPositions"))
212 Записывает в GroundTruthBufferSRV значение GraphBuilder.CreateSRV(GroundTruthBuffer)
213 Вызывает GraphBuilder.QueueBufferUpload(GroundTruthBuffer, GroundTruthPositions.GetData(), sizeof(FVector3f) * GroundTruthPositions.Num(), ERDGInitialDataFlags::None)
```

<a id="sym-82155"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::GatherDispatchData

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaGraphDebugDataInterface.cpp, строка 216 · function

```
void UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 216–233

```
218 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
219 Объявляет — const FSkeletalMeshRenderData& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
220 Объявляет — const FSkeletalMeshLODRenderData* LodRenderData = SkeletalMeshRenderData.GetPendingFirstLOD(0);
221 Объявляет — const TStridedView<FVertexDeltaGraphDebugDataInterfaceParameters> ParameterArray = MakeStridedParameterView<FVertexDeltaGraphDebugDataInterfaceParameters>(InDispatchData);
222 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
224   Объявляет — FVertexDeltaGraphDebugDataInterfaceParameters& Parameters = ParameterArray[InvocationIndex];
225   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
226   Записывает в Parameters.HeatMapMode значение HeatMapMode
227   Записывает в Parameters.HeatMapMax значение HeatMapMax
228   Записывает в Parameters.GroundTruthLerp значение GroundTruthLerp
229   Записывает в Parameters.GroundTruthBufferSize значение GroundTruthPositions.Num()
230   Записывает в Parameters.PositionGroundTruthBuffer значение GroundTruthBufferSRV
231   Записывает в Parameters.VertexMapBuffer значение VertexMapBufferSRV
```

<a id="sym-82156"></a>

## UE::VertexDeltaModel::FVertexDeltaModelModule::StartupModule

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModel.cpp, строка 28 · function

```
void UE::VertexDeltaModel::FVertexDeltaModelModule::StartupModule()
```

AST · строки 28–33

```
31 Объявляет — const FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("VertexDeltaModel"))->GetBaseDir(), TEXT("Shaders"));
32 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/VertexDeltaModel"), PluginShaderDir)
```

<a id="sym-82157"></a>

## IMPLEMENT_MODULE

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModel.cpp, строка 36 · function

```
IMPLEMENT_MODULE(UE::VertexDeltaModel::FVertexDeltaModelModule,VertexDeltaModel)
```

Границы Ctags · строки 36–44

```
41 Ветка препроцессора — #if WITH_EDITORONLY_DATA
42   Вызывает SetVizSettings(ObjectInitializer.CreateEditorOnlyDefaultSubobject<UVertexDeltaModelVizSettings>(this, TEXT("VizSettings")))
```

<a id="sym-82158"></a>

## UVertexDeltaModel::SetNNEModelData

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModel.cpp, строка 46 · function

```
void UVertexDeltaModel::SetNNEModelData(TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 46–50

```
48 Записывает в NNEModel значение ModelData
49 Вызывает GetReinitModelInstanceDelegate().Broadcast()
```

<a id="sym-82159"></a>

## UVertexDeltaModel::CreateModelInstance

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModel.cpp, строка 52 · function

```
UMLDeformerModelInstance * UVertexDeltaModel::CreateModelInstance(UMLDeformerComponent * Component)
```

AST · строки 52–55

```
54 Возвращает NewObject<UVertexDeltaModelInstance>(Component)
```

<a id="sym-82160"></a>

## UVertexDeltaModel::GetDefaultDeformerGraphAssetPath

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModel.cpp, строка 57 · function

```
FString UVertexDeltaModel::GetDefaultDeformerGraphAssetPath() const
```

AST · строки 57–60

```
59 Возвращает FString(TEXT("/VertexDeltaModel/Deformers/DG_VertexDeltaModel.DG_VertexDeltaModel"))
```

<a id="sym-82161"></a>

## UVertexDeltaModel::IsTrained

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModel.cpp, строка 62 · function

```
bool UVertexDeltaModel::IsTrained() const
```

AST · строки 62–65

```
64 Возвращает NNEModel.Get() != nullptr
```

<a id="sym-82162"></a>

## UVertexDeltaModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModel.cpp, строка 67 · function

```
void UVertexDeltaModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 67–78

```
69 Вызывает Super::GetAssetRegistryTags(Context)
71 Ветка препроцессора — #if WITH_EDITORONLY_DATA
72   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.VertexDeltaModel.NumHiddenLayers", FString::FromInt(NumHiddenLayers), FAssetRegistryTag::TT_Numerical))
73   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.VertexDeltaModel.NumNeuronsPerLayer", FString::FromInt(NumNeuronsPerLayer), FAssetRegistryTag::TT_Numerical))
74   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.VertexDeltaModel.NumIterations", FString::FromInt(NumIterations), FAssetRegistryTag::TT_Numerical))
75   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.VertexDeltaModel.BatchSize", FString::FromInt(BatchSize), FAssetRegistryTag::TT_Numerical))
76   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.VertexDeltaModel.LearningRate", FString::Printf(TEXT("%f"), LearningRate), FAssetRegistryTag::TT_Numerical))
```

<a id="sym-82163"></a>

## UVertexDeltaModelInstance::GetVertexDeltaModel

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 9 · function

```
UVertexDeltaModel * UVertexDeltaModelInstance::GetVertexDeltaModel() const
```

AST · строки 9–12

```
11 Возвращает Cast<UVertexDeltaModel>(Model)
```

<a id="sym-82164"></a>

## UVertexDeltaModelInstance::GetNNEModelInstanceRDG

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 14 · function

```
UE::NNE::IModelInstanceRDG * UVertexDeltaModelInstance::GetNNEModelInstanceRDG() const
```

Возвращает результат ModelInstanceRDG.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает ModelInstanceRDG.Get()
```

<a id="sym-82165"></a>

## UVertexDeltaModelInstance::GetOutputRDGBuffer

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 19 · function

```
TRefCountPtr<FRDGPooledBuffer> UVertexDeltaModelInstance::GetOutputRDGBuffer() const
```

AST · строки 19–22

```
21 Возвращает RDGVertexDeltaBuffer
```

<a id="sym-82166"></a>

## UVertexDeltaModelInstance::CheckCompatibility

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 24 · function

```
FString UVertexDeltaModelInstance::CheckCompatibility(USkeletalMeshComponent * InSkelMeshComponent,bool bLogIssues)
```

AST · строки 24–47

```
26 Объявляет — FString ErrorString = Super::CheckCompatibility(InSkelMeshComponent, bLogIssues);
29 Объявляет — const UE::NNE::IModelInstanceRDG* RDGModelInstance = GetNNEModelInstanceRDG();
30 Если (RDGModelInstance && Model->GetDeformerAsset())
32   Объявляет — TConstArrayView<UE::NNE::FTensorDesc> GPUTensorDesc = RDGModelInstance->GetInputTensorDescs();
33   Объявляет — const int64 NumNeuralNetInputs = GPUTensorDesc[0].GetShape().GetData()[1];
34   Объявляет — const int64 NumDeformerAssetInputs = static_cast<int64>(Model->GetInputInfo()->CalcNumNeuralNetInputs(Model->GetNumFloatsPerBone(), Model->GetNumFloatsPerCurve()));
35   Если (NumNeuralNetInputs != NumDeformerAssetInputs)
37     Объявляет — const FString InputErrorString = "The number of network inputs doesn't match the asset. Please retrain the asset.";
38     Обновляет ErrorText операцией += с InputErrorString + "\n"
39     Если (bLogIssues)
41       Вызывает UE_LOGF(LogVertexDeltaModel, Error, "Deformer '%ls': %ls", *(Model->GetDeformerAsset()->GetName()), *InputErrorString)
46 Возвращает ErrorString
```

<a id="sym-82167"></a>

## UVertexDeltaModelInstance::IsValidForDataProvider

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 49 · function

```
bool UVertexDeltaModelInstance::IsValidForDataProvider() const
```

Возвращает результат ModelInstanceRDG.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ModelInstanceRDG.IsValid()
```

<a id="sym-82168"></a>

## UVertexDeltaModelInstance::Execute

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 54 · function

```
void UVertexDeltaModelInstance::Execute(float ModelWeight)
```

AST с фрагментами · строки 54–94

```
56 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVertexDeltaModelInstance::Execute)
58 Если (ModelInstanceRDG)
60   Вызывает ENQUEUE_RENDER_COMMAND(RunNeuralNetwork) ( [this](FRHICommandListImmediate& RHICmdList) { ERHIPipeline Pipeline = RHICmdList.GetPipeline(); if (Pipeline == ERHIPipeline::None) { RHICmdList.SwitchPipeline(ERHIPipeline::Graphics); } // Output deltas will be available on GPU for DeformerGraph via UMLDeformerDataProvider. FRDGBuilder GraphBuilder(RHICmdList); // Build Input Bindings TArray<UE::NNE::FTensorBindingRDG> InputBindingsRDG; UE::NNE::FTensorBindingRDG& BindingRDG = InputBindingsRDG.Emplace_GetRef(); BindingRDG.Buffer = GraphBuilder.RegisterExternalBuffer(RDGInputBuffer); GraphBuilder.QueueBufferUpload(BindingRDG.Buffer, NNEInputTensorBuffer.GetData(), NNEInputTensorBuffer.Num() * sizeof(float), ERDGInitialDataFlags::NoCopy); // Build Output Bindings TArray<UE::NNE::FTensorBindingRDG> OutputBindingsRDG; UE::NNE::FTensorBindingRDG& OutputBindingRDG = OutputBindingsRDG.Emplace_GetRef(); OutputBindingRDG.Buffer = GraphBuilder.RegisterExternalBuffer(RDGVertexDeltaBuffer); if (!ModelInstanceRDG.IsValid()) { return; } ModelInstanceRDG->EnqueueRDG(GraphBuilder, InputBindingsRDG, OutputBindingsRDG); GraphBuilder.Execute(); } )
```

<a id="sym-82169"></a>

## UVertexDeltaModelInstance::Execute::__anon01593dba0102

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 63 · function

```
UVertexDeltaModelInstance::Execute::__anon01593dba0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 63–91

```
62 Захват лямбды — [this]
64 Объявляет — ERHIPipeline Pipeline = RHICmdList.GetPipeline();
66 Если (Pipeline == ERHIPipeline::None)
68   Вызывает RHICmdList.SwitchPipeline(ERHIPipeline::Graphics)
71 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
74 Объявляет — TArray<UE::NNE::FTensorBindingRDG> InputBindingsRDG;
75 Объявляет — UE::NNE::FTensorBindingRDG& BindingRDG = InputBindingsRDG.Emplace_GetRef();
76 Записывает в BindingRDG.Buffer значение GraphBuilder.RegisterExternalBuffer(RDGInputBuffer)
77 Вызывает GraphBuilder.QueueBufferUpload(BindingRDG.Buffer, NNEInputTensorBuffer.GetData(), NNEInputTensorBuffer.Num() * sizeof(float), ERDGInitialDataFlags::NoCopy)
80 Объявляет — TArray<UE::NNE::FTensorBindingRDG> OutputBindingsRDG;
81 Объявляет — UE::NNE::FTensorBindingRDG& OutputBindingRDG = OutputBindingsRDG.Emplace_GetRef();
82 Записывает в OutputBindingRDG.Buffer значение GraphBuilder.RegisterExternalBuffer(RDGVertexDeltaBuffer)
84 Если (!ModelInstanceRDG.IsValid())
86   Завершает вызов без значения
88 Вызывает ModelInstanceRDG->EnqueueRDG(GraphBuilder, InputBindingsRDG, OutputBindingsRDG)
90 Вызывает GraphBuilder.Execute()
```

<a id="sym-82170"></a>

## UVertexDeltaModelInstance::GetRDGVertexBufferDesc

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 96 · function

```
bool UVertexDeltaModelInstance::GetRDGVertexBufferDesc(TConstArrayView<UE::NNE::FTensorDesc> & InOutputTensorDescs,FRDGBufferDesc & OutBufferDesc)
```

AST · строки 96–117

```
98 Если (InOutputTensorDescs.Num() > 0)
100   Объявляет — const uint32 ElemByteSize = InOutputTensorDescs[0].GetElementByteSize();
101   Объявляет — const UE::NNE::FSymbolicTensorShape& SymShape = InOutputTensorDescs[0].GetShape();
102   Цикл — for (int32 i = 1; i < InOutputTensorDescs.Num(); i++)
104     Если (InOutputTensorDescs[i].GetElementByteSize() != ElemByteSize || SymShape != InOutputTensorDescs[i].GetShape())
106       Возвращает false
110   Объявляет — const UE::NNE::FTensorShape OutputShape = UE::NNE::FTensorShape::MakeFromSymbolic(SymShape);
111   Записывает в OutBufferDesc.BytesPerElement значение ElemByteSize
112   Записывает в OutBufferDesc.NumElements значение OutputShape.Volume() * InOutputTensorDescs.Num()
113   Записывает в OutBufferDesc.Usage значение EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::VertexBuffer
114   Возвращает true
116 Возвращает false
```

<a id="sym-82171"></a>

## UVertexDeltaModelInstance::CreateRDGBuffers

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 119 · function

```
void UVertexDeltaModelInstance::CreateRDGBuffers(TConstArrayView<UE::NNE::FTensorDesc> & OutputTensorDescs)
```

AST · строки 119–146

```
121 Вызывает ENQUEUE_RENDER_COMMAND(VertexDeltaModelInstance_CreateOuputRDGBuffer) ( [this, &OutputTensorDescs](FRHICommandListImmediate& RHICmdList) { FRDGBuilder Builder(RHICmdList); FRDGBufferDesc VertexBufferDesc; if (GetRDGVertexBufferDesc(OutputTensorDescs, VertexBufferDesc)) { FRDGBuffer* RDGBuffer = Builder.CreateBuffer(VertexBufferDesc, TEXT("UVertexDeltaModelInstance_OutputBuffer")); RDGVertexDeltaBuffer = Builder.ConvertToExternalBuffer(RDGBuffer); } FRDGBufferDesc InputDesc = FRDGBufferDesc::CreateBufferDesc(sizeof(float), NNEInputTensorBuffer.Num()); InputDesc.Usage = EBufferUsageFlags(InputDesc.Usage | BUF_SourceCopy); FRDGBuffer* RDGBuffer = Builder.CreateBuffer(InputDesc, TEXT("UVertexDeltaModelInstance_InputBuffer"), ERDGBufferFlags::None); RDGInputBuffer = Builder.ConvertToExternalBuffer(RDGBuffer); Builder.Execute(); } )
143 Объявляет — FRenderCommandFence RenderFence;
144 Вызывает RenderFence.BeginFence()
145 Вызывает RenderFence.Wait()
```

<a id="sym-82172"></a>

## UVertexDeltaModelInstance::CreateRDGBuffers::__anon01593dba0202

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 124 · function

```
UVertexDeltaModelInstance::CreateRDGBuffers::__anon01593dba0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 124–140

```
123 Захват лямбды — [this, &OutputTensorDescs]
125 Объявляет — FRDGBuilder Builder(RHICmdList);
126 Объявляет — FRDGBufferDesc VertexBufferDesc;
127 Если (GetRDGVertexBufferDesc(OutputTensorDescs, VertexBufferDesc))
129   Объявляет — FRDGBuffer* RDGBuffer = Builder.CreateBuffer(VertexBufferDesc, TEXT("UVertexDeltaModelInstance_OutputBuffer"));
130   Записывает в RDGVertexDeltaBuffer значение Builder.ConvertToExternalBuffer(RDGBuffer)
133 Объявляет — FRDGBufferDesc InputDesc = FRDGBufferDesc::CreateBufferDesc(sizeof(float), NNEInputTensorBuffer.Num());
134 Записывает в InputDesc.Usage значение EBufferUsageFlags(InputDesc.Usage | BUF_SourceCopy)
136 Объявляет — FRDGBuffer* RDGBuffer = Builder.CreateBuffer(InputDesc, TEXT("UVertexDeltaModelInstance_InputBuffer"), ERDGBufferFlags::None);
137 Записывает в RDGInputBuffer значение Builder.ConvertToExternalBuffer(RDGBuffer)
139 Вызывает Builder.Execute()
```

<a id="sym-82173"></a>

## UVertexDeltaModelInstance::PostMLDeformerComponentInit

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 148 · function

```
void UVertexDeltaModelInstance::PostMLDeformerComponentInit()
```

AST · строки 148–155

```
150 Если (!bNNECreationAttempted)
152   Записывает в bNNECreationAttempted значение true
153   Вызывает CreateNNEModel()
```

<a id="sym-82174"></a>

## UVertexDeltaModelInstance::CreateNNEModel

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 157 · function

```
void UVertexDeltaModelInstance::CreateNNEModel()
```

AST · строки 157–203

```
159 Если (!ModelInstanceRDG.IsValid())
161   Объявляет — UVertexDeltaModel* VertexDeltaModel = Cast<UVertexDeltaModel>(Model);
162   Если (VertexDeltaModel)
164     Объявляет — const TWeakInterfacePtr<INNERuntime> Runtime = UE::NNE::GetRuntime<INNERuntime>(VertexDeltaModel->GetNNERuntimeName());
165     Объявляет — const TWeakInterfacePtr<INNERuntimeRDG> RuntimeRDG = UE::NNE::GetRuntime<INNERuntimeRDG>(VertexDeltaModel->GetNNERuntimeName());
166     Если (!Runtime.IsValid())
168       Вызывает UE_LOGF(LogVertexDeltaModel, Error, "Can't get NNE runtime: %ls", *VertexDeltaModel->GetNNERuntimeName())
169       Завершает вызов без значения
173     Объявляет — const TObjectPtr<UNNEModelData> ModelData = VertexDeltaModel->NNEModel;
174     Если (ModelData && RuntimeRDG.IsValid() && RuntimeRDG->CanCreateModelRDG(ModelData) == INNERuntimeRDG::ECanCreateModelRDGStatus::Ok)
177       Объявляет — const TSharedPtr<UE::NNE::IModelRDG> ModelRDG = RuntimeRDG->CreateModelRDG(ModelData);
178       Если (ModelRDG.IsValid())
180         Записывает в ModelInstanceRDG значение RuntimeRDG->CreateModelRDG(ModelData)->CreateModelInstanceRDG()
181         Если (ModelInstanceRDG)
184           Объявляет — const TConstArrayView<UE::NNE::FTensorDesc> InputTensorDescs = ModelInstanceRDG->GetInputTensorDescs();
185           Объявляет — UE::NNE::FTensorShape InputTensorShape = UE::NNE::FTensorShape::MakeFromSymbolic(InputTensorDescs[0].GetShape());
186           Вызывает ModelInstanceRDG->SetInputTensorShapes({ InputTensorShape })
187           Вызывает check(InputTensorDescs[0].GetElementByteSize() == sizeof(float))
188           Вызывает NNEInputTensorBuffer.SetNumUninitialized(InputTensorShape.Volume())
191           Объявляет — TConstArrayView<UE::NNE::FTensorDesc> OutputTensorDescs = ModelInstanceRDG->GetOutputTensorDescs();
192           Вызывает CreateRDGBuffers(OutputTensorDescs)
194         Иначе
196           Вызывает UE_LOGF(LogVertexDeltaModel, Error, "Failed to create NNE RDG Model for VertexDeltaModel.")
197           Завершает вызов без значения
```

<a id="sym-82175"></a>

## UVertexDeltaModelInstance::SetupInputs

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Private/VertexDeltaModelInstance.cpp, строка 205 · function

```
bool UVertexDeltaModelInstance::SetupInputs()
```

AST с фрагментами · строки 205–242

```
207 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVertexDeltaModelInstance::SetupInputs)
210 Если (!Model || !SkeletalMeshComponent || !SkeletalMeshComponent->GetSkeletalMeshAsset() || !bIsCompatible)
215   Возвращает false
219 Если (!ModelInstanceRDG)
221   Возвращает false
224 Объявляет — const TConstArrayView<UE::NNE::FTensorDesc> InputTensorDescs = ModelInstanceRDG->GetInputTensorDescs();
225 Объявляет — const UE::NNE::FTensorShape InputTensorShape = UE::NNE::FTensorShape::MakeFromSymbolic(InputTensorDescs[0].GetShape());
226 Объявляет — const int64 NumNeuralNetInputs = InputTensorShape.Volume();
227 Объявляет — const int64 NumDeformerAssetInputs = Model->GetInputInfo()->CalcNumNeuralNetInputs(Model->GetNumFloatsPerBone(), Model->GetNumFloatsPerCurve());
228 Если (NumNeuralNetInputs != NumDeformerAssetInputs)
230   Возвращает false
233 Если (NNEInputTensorBuffer.Num() != NumNeuralNetInputs)
235   Возвращает false
239 Объявляет — const int64 NumFloatsWritten = SetNeuralNetworkInputValues(NNEInputTensorBuffer.GetData(), NNEInputTensorBuffer.Num());
240 Вызывает check(NumFloatsWritten == NumNeuralNetInputs)
241 Возвращает true
```

<a id="sym-82176"></a>

## UVertexDeltaGraphDataInterface::GetDisplayName

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 36 · prototype

```
FString UVertexDeltaGraphDataInterface::GetDisplayName() const
```

Комментарий исходника

```
UOptimusComputeDataInterface overrides.
```

<a id="sym-82177"></a>

## UVertexDeltaGraphDataInterface::GetPinDefinitions

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 37 · prototype

```
TArray<FOptimusCDIPinDefinition> UVertexDeltaGraphDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82127)

<a id="sym-82178"></a>

## UVertexDeltaGraphDataInterface::GetRequiredComponentClass

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 38 · prototype

```
TSubclassOf<UActorComponent> UVertexDeltaGraphDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82128)

<a id="sym-82179"></a>

## UVertexDeltaGraphDataInterface::GetClassName

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 42 · function

```
TCHAR const * UVertexDeltaGraphDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "VertexDeltaModelData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT("VertexDeltaModelData")
```

<a id="sym-82180"></a>

## UVertexDeltaGraphDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 43 · function

```
bool UVertexDeltaGraphDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-82181"></a>

## UVertexDeltaGraphDataInterface::GetSupportedInputs

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 44 · prototype

```
void UVertexDeltaGraphDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82129)

<a id="sym-82182"></a>

## UVertexDeltaGraphDataInterface::GetShaderParameters

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 45 · prototype

```
void UVertexDeltaGraphDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82131)

<a id="sym-82183"></a>

## UVertexDeltaGraphDataInterface::GetShaderVirtualPath

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 46 · prototype

```
TCHAR const * UVertexDeltaGraphDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82132)

<a id="sym-82184"></a>

## UVertexDeltaGraphDataInterface::GetShaderHash

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 47 · prototype

```
void UVertexDeltaGraphDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82133)

<a id="sym-82185"></a>

## UVertexDeltaGraphDataInterface::GetHLSL

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 48 · prototype

```
void UVertexDeltaGraphDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82134)

<a id="sym-82186"></a>

## UVertexDeltaGraphDataInterface::CreateDataProvider

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 49 · prototype

```
UComputeDataProvider * UVertexDeltaGraphDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82135)

<a id="sym-82187"></a>

## UVertexDeltaGraphDataProvider::GetRenderProxy

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 69 · prototype

```
FComputeDataProviderRenderProxy * UVertexDeltaGraphDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0083.md#sym-82136)

Комментарий исходника

```
UComputeDataProvider overrides.
```

<a id="sym-82188"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::FVertexDeltaGraphDataProviderProxy

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 80 · prototype

```
UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::FVertexDeltaGraphDataProviderProxy(UMLDeformerComponent * DeformerComponent)
```

[Разбор связанной реализации](symbols-0083.md#sym-82137)

<a id="sym-82189"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::IsValid

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 83 · prototype

```
bool UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82138)

Комментарий исходника

```
FComputeDataProviderRenderProxy overrides.
```

<a id="sym-82190"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::GatherDispatchData

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 84 · prototype

```
void UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82140)

<a id="sym-82191"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::AllocateResources

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDataInterface.h, строка 85 · prototype

```
void UE::VertexDeltaModel::FVertexDeltaGraphDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82139)

<a id="sym-82192"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetDisplayName

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 33 · prototype

```
FString UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetDisplayName() const
```

Комментарий исходника

```
UOptimusComputeDataInterface overrides.
```

<a id="sym-82193"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetPinDefinitions

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 34 · prototype

```
TArray<FOptimusCDIPinDefinition> UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82141)

<a id="sym-82194"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetRequiredComponentClass

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 35 · prototype

```
TSubclassOf<UActorComponent> UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82142)

<a id="sym-82195"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetClassName

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 39 · function

```
TCHAR const * UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "VertexDeltaModelDebugData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает TEXT("VertexDeltaModelDebugData")
```

<a id="sym-82196"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::CanSupportUnifiedDispatch

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 40 · function

```
bool UDEPRECATED_VertexDeltaGraphDebugDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-82197"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetSupportedInputs

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 41 · prototype

```
void UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82143)

<a id="sym-82198"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderParameters

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 42 · prototype

```
void UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & OutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82145)

<a id="sym-82199"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderVirtualPath

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 43 · prototype

```
TCHAR const * UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82146)

<a id="sym-82200"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderHash

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 44 · prototype

```
void UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82147)

<a id="sym-82201"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetHLSL

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 45 · prototype

```
void UDEPRECATED_VertexDeltaGraphDebugDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82148)

<a id="sym-82202"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataInterface::CreateDataProvider

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 46 · prototype

```
UComputeDataProvider * UDEPRECATED_VertexDeltaGraphDebugDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82149)

<a id="sym-82203"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataProvider::Init

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 61 · function

```
void UDEPRECATED_VertexDeltaGraphDebugDataProvider::Init()
```

Границы Ctags · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-82204"></a>

## UDEPRECATED_VertexDeltaGraphDebugDataProvider::GetRenderProxy

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 64 · prototype

```
FComputeDataProviderRenderProxy * UDEPRECATED_VertexDeltaGraphDebugDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0083.md#sym-82150)

Комментарий исходника

```
UComputeDataProvider overrides.
```

<a id="sym-82205"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::FVertexDeltaGraphDebugDataProviderProxy

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 83 · prototype

```
UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::FVertexDeltaGraphDebugDataProviderProxy(UMLDeformerComponent * DeformerComponent,UMLDeformerAsset * DeformerAsset,UDEPRECATED_VertexDeltaGraphDebugDataProvider * InProvider)
```

[Разбор связанной реализации](symbols-0083.md#sym-82151)

<a id="sym-82206"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::HandleZeroGroundTruthPositions

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 85 · prototype

```
void UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::HandleZeroGroundTruthPositions()
```

[Разбор связанной реализации](symbols-0083.md#sym-82152)

<a id="sym-82207"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::IsValid

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 88 · prototype

```
bool UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82153)

Комментарий исходника

```
FComputeDataProviderRenderProxy overrides.
```

<a id="sym-82208"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::AllocateResources

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 89 · prototype

```
void UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82154)

<a id="sym-82209"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::GatherDispatchData

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 90 · prototype

```
void UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82155)

<a id="sym-82210"></a>

## UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::GetGroundTruthPositions

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaGraphDebugDataInterface.h, строка 93 · function

```
TArray<FVector3f> & UE::VertexDeltaModel::FVertexDeltaGraphDebugDataProviderProxy::GetGroundTruthPositions()
```

Границы Ctags · строки 93–93

```
93 Возвращает GroundTruthPositions
```

<a id="sym-82211"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVertexDeltaModel,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-82212"></a>

## UVertexDeltaModel::UVertexDeltaModel

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 29 · prototype

```
UVertexDeltaModel::UVertexDeltaModel(const FObjectInitializer & ObjectInitializer)
```

Вхождение вызова · строки 29–29

```
29 В теле другой функции вызывается UVertexDeltaModel(const FObjectInitializer& ObjectInitializer). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-82213"></a>

## UVertexDeltaModel::GetAssetRegistryTags

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 32 · prototype

```
void UVertexDeltaModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82162)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-82214"></a>

## UVertexDeltaModel::GetDisplayName

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 36 · function

```
FString UVertexDeltaModel::GetDisplayName() const
```

AST · строки 36–36

```
36 Возвращает "Vertex Delta Model"
```

<a id="sym-82215"></a>

## UVertexDeltaModel::CreateModelInstance

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 37 · prototype

```
UMLDeformerModelInstance * UVertexDeltaModel::CreateModelInstance(UMLDeformerComponent * Component)
```

[Разбор связанной реализации](symbols-0083.md#sym-82159)

<a id="sym-82216"></a>

## UVertexDeltaModel::IsNeuralNetworkOnGPU

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 38 · function

```
bool UVertexDeltaModel::IsNeuralNetworkOnGPU() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-82217"></a>

## UVertexDeltaModel::GetDefaultDeformerGraphAssetPath

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 39 · prototype

```
FString UVertexDeltaModel::GetDefaultDeformerGraphAssetPath() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82160)

<a id="sym-82218"></a>

## UVertexDeltaModel::IsTrained

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 40 · prototype

```
bool UVertexDeltaModel::IsTrained() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82161)

<a id="sym-82219"></a>

## UVertexDeltaModel::GetNumHiddenLayers

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 44 · function

```
int32 UVertexDeltaModel::GetNumHiddenLayers() const
```

AST · строки 44–44

```
44 Возвращает NumHiddenLayers
```

<a id="sym-82220"></a>

## UVertexDeltaModel::GetNumNeuronsPerLayer

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 45 · function

```
int32 UVertexDeltaModel::GetNumNeuronsPerLayer() const
```

AST · строки 45–45

```
45 Возвращает NumNeuronsPerLayer
```

<a id="sym-82221"></a>

## UVertexDeltaModel::GetNumIterations

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 46 · function

```
int32 UVertexDeltaModel::GetNumIterations() const
```

AST · строки 46–46

```
46 Возвращает NumIterations
```

<a id="sym-82222"></a>

## UVertexDeltaModel::GetBatchSize

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 47 · function

```
int32 UVertexDeltaModel::GetBatchSize() const
```

AST · строки 47–47

```
47 Возвращает BatchSize
```

<a id="sym-82223"></a>

## UVertexDeltaModel::GetLearningRate

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 48 · function

```
float UVertexDeltaModel::GetLearningRate() const
```

AST · строки 48–48

```
48 Возвращает LearningRate
```

<a id="sym-82224"></a>

## UVertexDeltaModel::SetNNEModelData

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 51 · prototype

```
void UVertexDeltaModel::SetNNEModelData(TObjectPtr<UNNEModelData> ModelData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82158)

<a id="sym-82225"></a>

## UVertexDeltaModel::GetNNERuntimeName

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModel.h, строка 52 · function

```
const FString UVertexDeltaModel::GetNNERuntimeName() const
```

Возвращает результат TEXT с аргументами "NNERuntimeORTDml". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает TEXT("NNERuntimeORTDml")
```

<a id="sym-82226"></a>

## UVertexDeltaModelInstance::CheckCompatibility

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModelInstance.h, строка 24 · prototype

```
FString UVertexDeltaModelInstance::CheckCompatibility(USkeletalMeshComponent * InSkelMeshComponent,bool bLogIssues)
```

[Разбор связанной реализации](symbols-0083.md#sym-82166)

Комментарий исходника

```
UMLDeformerModelInstance overrides.
```

<a id="sym-82227"></a>

## UVertexDeltaModelInstance::IsValidForDataProvider

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModelInstance.h, строка 25 · prototype

```
bool UVertexDeltaModelInstance::IsValidForDataProvider() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82167)

<a id="sym-82228"></a>

## UVertexDeltaModelInstance::Execute

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModelInstance.h, строка 26 · prototype

```
void UVertexDeltaModelInstance::Execute(float ModelWeight)
```

[Разбор связанной реализации](symbols-0083.md#sym-82168)

<a id="sym-82229"></a>

## UVertexDeltaModelInstance::SetupInputs

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModelInstance.h, строка 27 · prototype

```
bool UVertexDeltaModelInstance::SetupInputs()
```

[Разбор связанной реализации](symbols-0083.md#sym-82175)

<a id="sym-82230"></a>

## UVertexDeltaModelInstance::GetVertexDeltaModel

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModelInstance.h, строка 30 · prototype

```
UVertexDeltaModel * UVertexDeltaModelInstance::GetVertexDeltaModel() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82163)

<a id="sym-82231"></a>

## UVertexDeltaModelInstance::PostMLDeformerComponentInit

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModelInstance.h, строка 31 · prototype

```
void UVertexDeltaModelInstance::PostMLDeformerComponentInit()
```

[Разбор связанной реализации](symbols-0083.md#sym-82173)

<a id="sym-82232"></a>

## UVertexDeltaModelInstance::GetNNEModelInstanceRDG

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModelInstance.h, строка 37 · prototype

```
UE::NNE::IModelInstanceRDG * UVertexDeltaModelInstance::GetNNEModelInstanceRDG() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82164)

Комментарий исходника

```
Get the RDG Neural Network Model Instance
@return The IModelInstanceRDG if successfully created, or nullptr
```

<a id="sym-82233"></a>

## UVertexDeltaModelInstance::GetOutputRDGBuffer

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModelInstance.h, строка 43 · prototype

```
TRefCountPtr<FRDGPooledBuffer> UVertexDeltaModelInstance::GetOutputRDGBuffer() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82165)

Комментарий исходника

```
Get the output vertex delta buffer
@return The FRDGBuffer for vertex deltas
```

<a id="sym-82234"></a>

## UVertexDeltaModelInstance::GetRDGVertexBufferDesc

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModelInstance.h, строка 49 · prototype

```
bool UVertexDeltaModelInstance::GetRDGVertexBufferDesc(TConstArrayView<UE::NNE::FTensorDesc> & InOutputTensorDescs,FRDGBufferDesc & OutBufferDesc)
```

[Разбор связанной реализации](symbols-0083.md#sym-82170)

Комментарий исходника

```
Get the render graph buffer description required for the output of a neural network. Return false if a flat buffer is not appropriate
@return True if the OutputTensorDescs can be represented by a flat float  FRDGBuffer
```

<a id="sym-82235"></a>

## UVertexDeltaModelInstance::CreateRDGBuffers

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModelInstance.h, строка 53 · prototype

```
void UVertexDeltaModelInstance::CreateRDGBuffers(TConstArrayView<UE::NNE::FTensorDesc> & OutputTensorDescs)
```

[Разбор связанной реализации](symbols-0083.md#sym-82171)

<a id="sym-82236"></a>

## UVertexDeltaModelInstance::CreateNNEModel

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/Public/VertexDeltaModelInstance.h, строка 54 · prototype

```
void UVertexDeltaModelInstance::CreateNNEModel()
```

[Разбор связанной реализации](symbols-0083.md#sym-82174)

<a id="sym-82237"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::MakeInstance

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaEditorModel.cpp, строка 19 · function

```
FMLDeformerEditorModel * UE::VertexDeltaModel::FVertexDeltaEditorModel::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает new FVertexDeltaEditorModel()
```

<a id="sym-82238"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::GetVertexDeltaModel

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaEditorModel.cpp, строка 24 · function

```
UVertexDeltaModel * UE::VertexDeltaModel::FVertexDeltaEditorModel::GetVertexDeltaModel() const
```

AST · строки 24–27

```
26 Возвращает Cast<UVertexDeltaModel>(Model)
```

<a id="sym-82239"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::Train

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaEditorModel.cpp, строка 29 · function

```
ETrainingResult UE::VertexDeltaModel::FVertexDeltaEditorModel::Train()
```

AST · строки 29–32

```
31 Возвращает TrainModel<UVertexDeltaTrainingModel>(this)
```

<a id="sym-82240"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::LoadNeuralNetworkFromOnnx

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaEditorModel.cpp, строка 34 · function

```
TObjectPtr<UNNEModelData> UE::VertexDeltaModel::FVertexDeltaEditorModel::LoadNeuralNetworkFromOnnx(const FString & Filename) const
```

AST · строки 34–61

```
36 Объявляет — const FString OnnxFile = FPaths::ConvertRelativePathToFull(Filename);
37 Если (FPaths::FileExists(OnnxFile))
39   Вызывает UE_LOGF(LogVertexDeltaModel, Display, "Loading Onnx file '%ls'...", *OnnxFile)
40   Объявляет — TArray<uint8> RawModelData;
41   Объявляет — const bool bIsModelInMem = FFileHelper::LoadFileToArray(RawModelData, *OnnxFile);
43   Если (bIsModelInMem)
45     Объявляет — TObjectPtr<UNNEModelData> ModelData = NewObject<UNNEModelData>(Model);
46     Вызывает ModelData->Init(FString("onnx"), RawModelData)
47     Вызывает UE_LOGF(LogVertexDeltaModel, Display, "Finished loading Onnx file '%ls'...", *OnnxFile)
48     Возвращает ModelData
50   Иначе
52     Вызывает UE_LOGF(LogVertexDeltaModel, Error, "Failed to load Onnx file '%ls'", *OnnxFile)
55 Иначе
57   Вызывает UE_LOGF(LogVertexDeltaModel, Error, "Onnx file '%ls' does not exist!", *OnnxFile)
60 Возвращает TObjectPtr<UNNEModelData>()
```

<a id="sym-82241"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::LoadTrainedNetwork

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaEditorModel.cpp, строка 63 · function

```
bool UE::VertexDeltaModel::FVertexDeltaEditorModel::LoadTrainedNetwork() const
```

AST · строки 63–74

```
65 Объявляет — const FString OnnxFile = GetTrainedNetworkOnnxFile();
66 Объявляет — TObjectPtr<UNNEModelData> LoadedModelData = LoadNeuralNetworkFromOnnx(OnnxFile);
67 Если (LoadedModelData)
69   Вызывает GetVertexDeltaModel()->SetNNEModelData(LoadedModelData)
70   Возвращает true
73 Возвращает false
```

<a id="sym-82242"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::GetHeatMapDeformerGraphPath

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaEditorModel.cpp, строка 76 · function

```
FString UE::VertexDeltaModel::FVertexDeltaEditorModel::GetHeatMapDeformerGraphPath() const
```

AST · строки 76–79

```
78 Возвращает FString(TEXT("/VertexDeltaModel/Deformers/DG_VertexDeltaModel_HeatMap.DG_VertexDeltaModel_HeatMap"))
```

<a id="sym-82243"></a>

## UE::VertexDeltaModel::FVertexDeltaModelDetails::MakeInstance

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaModelDetails.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> UE::VertexDeltaModel::FVertexDeltaModelDetails::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShareable(new FVertexDeltaModelDetails())
```

<a id="sym-82244"></a>

## UE::VertexDeltaModel::FVertexDeltaModelDetails::CustomizeDetails

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaModelDetails.cpp, строка 21 · function

```
void UE::VertexDeltaModel::FVertexDeltaModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 21–44

```
24 Вызывает FMLDeformerGeomCacheModelDetails::CustomizeDetails(DetailBuilder)
27 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UVertexDeltaModel, NumHiddenLayers))
28 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UVertexDeltaModel, NumNeuronsPerLayer))
29 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UVertexDeltaModel, NumIterations))
30 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UVertexDeltaModel, BatchSize))
31 Вызывает TrainingSettingsCategoryBuilder->AddProperty(GET_MEMBER_NAME_CHECKED(UVertexDeltaModel, LearningRate))
33 Объявляет — FDetailWidgetRow& ExampleWarningRow = TrainingSettingsCategoryBuilder->AddCustomRow(FText::FromString("VertexDeltaModelWarning")) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("VertexDeltaModelWarningText", "The Vertex Delta Model is a GPU based example model that shouldn't be used in production. Please use the Neural Morph Model with the mode set to 'Global' to achieve similar results in production.")) ] ];
```

<a id="sym-82245"></a>

## UE::VertexDeltaModel::FVertexDeltaModelEditorModule::StartupModule

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaModelEditorModule.cpp, строка 20 · prototype

```
void UE::VertexDeltaModel::FVertexDeltaModelEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0083.md#sym-82247)

Комментарий исходника

```
IModuleInterface overrides.
```

<a id="sym-82246"></a>

## UE::VertexDeltaModel::FVertexDeltaModelEditorModule::ShutdownModule

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaModelEditorModule.cpp, строка 21 · prototype

```
void UE::VertexDeltaModel::FVertexDeltaModelEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0083.md#sym-82248)

<a id="sym-82247"></a>

## UE::VertexDeltaModel::FVertexDeltaModelEditorModule::StartupModule

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaModelEditorModule.cpp, строка 32 · function

```
void UE::VertexDeltaModel::FVertexDeltaModelEditorModule::StartupModule()
```

AST · строки 32–44

```
35 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
36 Вызывает PropertyModule.RegisterCustomClassLayout("VertexDeltaModelVizSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FVertexDeltaModelVizSettingsDetails::MakeInstance))
37 Вызывает PropertyModule.RegisterCustomClassLayout("VertexDeltaModel", FOnGetDetailCustomizationInstance::CreateStatic(&FVertexDeltaModelDetails::MakeInstance))
38 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
41 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
42 Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
43 Вызывает ModelRegistry.RegisterEditorModel(UVertexDeltaModel::StaticClass(), FOnGetEditorModelInstance::CreateStatic(&FVertexDeltaEditorModel::MakeInstance), /*ModelPriority*/50)
```

<a id="sym-82248"></a>

## UE::VertexDeltaModel::FVertexDeltaModelEditorModule::ShutdownModule

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Private/VertexDeltaModelEditorModule.cpp, строка 46 · function

```
void UE::VertexDeltaModel::FVertexDeltaModelEditorModule::ShutdownModule()
```

AST · строки 46–64

```
49 Если (FModuleManager::Get().IsModuleLoaded(TEXT("MLDeformerFrameworkEditor")))
51   Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::GetModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
52   Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
53   Вызывает ModelRegistry.UnregisterEditorModel(UVertexDeltaModel::StaticClass())
57 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
59   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
60   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("VertexDeltaModelVizSettings"))
61   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("VertexDeltaModel"))
62   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-82249"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::MakeInstance

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Public/VertexDeltaEditorModel.h, строка 24 · prototype

```
FMLDeformerEditorModel * UE::VertexDeltaModel::FVertexDeltaEditorModel::MakeInstance()
```

[Разбор связанной реализации](symbols-0083.md#sym-82237)

Комментарий исходника

```
We need to implement this static MakeInstance method.
```

<a id="sym-82250"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::GetReferencerName

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Public/VertexDeltaEditorModel.h, строка 27 · function

```
FString UE::VertexDeltaModel::FVertexDeltaEditorModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FVertexDeltaEditorModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("FVertexDeltaEditorModel")
```

<a id="sym-82251"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::Train

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Public/VertexDeltaEditorModel.h, строка 31 · prototype

```
ETrainingResult UE::VertexDeltaModel::FVertexDeltaEditorModel::Train()
```

[Разбор связанной реализации](symbols-0083.md#sym-82239)

Комментарий исходника

```
FMLDeformerEditorModel overrides.
```

<a id="sym-82252"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::LoadTrainedNetwork

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Public/VertexDeltaEditorModel.h, строка 32 · prototype

```
bool UE::VertexDeltaModel::FVertexDeltaEditorModel::LoadTrainedNetwork() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82241)

<a id="sym-82253"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::GetHeatMapDeformerGraphPath

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Public/VertexDeltaEditorModel.h, строка 33 · prototype

```
FString UE::VertexDeltaModel::FVertexDeltaEditorModel::GetHeatMapDeformerGraphPath() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82242)

<a id="sym-82254"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::LoadNeuralNetworkFromOnnx

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Public/VertexDeltaEditorModel.h, строка 36 · prototype

```
TObjectPtr<UNNEModelData> UE::VertexDeltaModel::FVertexDeltaEditorModel::LoadNeuralNetworkFromOnnx(const FString & Filename) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82240)

<a id="sym-82255"></a>

## UE::VertexDeltaModel::FVertexDeltaEditorModel::GetVertexDeltaModel

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Public/VertexDeltaEditorModel.h, строка 37 · prototype

```
UVertexDeltaModel * UE::VertexDeltaModel::FVertexDeltaEditorModel::GetVertexDeltaModel() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82238)

<a id="sym-82256"></a>

## UE::VertexDeltaModel::FVertexDeltaModelDetails::MakeInstance

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Public/VertexDeltaModelDetails.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> UE::VertexDeltaModel::FVertexDeltaModelDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0083.md#sym-82243)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-82257"></a>

## UE::VertexDeltaModel::FVertexDeltaModelDetails::CustomizeDetails

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Public/VertexDeltaModelDetails.h, строка 24 · prototype

```
void UE::VertexDeltaModel::FVertexDeltaModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0083.md#sym-82244)

Комментарий исходника

```
ILayoutDetails overrides.
```

<a id="sym-82258"></a>

## UE::VertexDeltaModel::FVertexDeltaModelVizSettingsDetails::MakeInstance

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Public/VertexDeltaModelVizSettingsDetails.h, строка 20 · function

```
TSharedRef<IDetailCustomization> UE::VertexDeltaModel::FVertexDeltaModelVizSettingsDetails::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShareable(new FVertexDeltaModelVizSettingsDetails())
```

<a id="sym-82259"></a>

## UVertexDeltaTrainingModel::Train

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/Public/VertexDeltaTrainingModel.h, строка 26 · prototype

```
int32 UVertexDeltaTrainingModel::Train() const
```

Явное объявление · строки 26–26

```
26 Объявляет событие UVertexDeltaTrainingModel::Train для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-82260"></a>

## UAnimNotifyState_MotionWarping::UAnimNotifyState_MotionWarping

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AnimNotifyState_MotionWarping.cpp, строка 14 · function

```
UAnimNotifyState_MotionWarping::UAnimNotifyState_MotionWarping(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в RootMotionModifier значение ObjectInitializer.CreateDefaultSubobject<URootMotionModifier_SkewWarp>(this, TEXT("RootMotionModifier_SkewWarp"))
```

<a id="sym-82261"></a>

## UAnimNotifyState_MotionWarping::OnBecomeRelevant

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AnimNotifyState_MotionWarping.cpp, строка 20 · function

```
void UAnimNotifyState_MotionWarping::OnBecomeRelevant(UMotionWarpingComponent * MotionWarpingComp,const UAnimSequenceBase * Animation,float StartTime,float EndTime) const
```

AST · строки 20–41

```
22 Объявляет — URootMotionModifier* RootMotionModifierNew = AddRootMotionModifier(MotionWarpingComp, Animation, StartTime, EndTime);
24 Если (RootMotionModifierNew)
26   Если (!RootMotionModifierNew->OnActivateDelegate.IsBound())
28     Вызывает RootMotionModifierNew->OnActivateDelegate.BindDynamic(const_cast<UAnimNotifyState_MotionWarping*>(this), &UAnimNotifyState_MotionWarping::OnRootMotionModifierActivate)
31   Если (!RootMotionModifierNew->OnUpdateDelegate.IsBound())
33     Вызывает RootMotionModifierNew->OnUpdateDelegate.BindDynamic(const_cast<UAnimNotifyState_MotionWarping*>(this), &UAnimNotifyState_MotionWarping::OnRootMotionModifierUpdate)
36   Если (!RootMotionModifierNew->OnDeactivateDelegate.IsBound())
38     Вызывает RootMotionModifierNew->OnDeactivateDelegate.BindDynamic(const_cast<UAnimNotifyState_MotionWarping*>(this), &UAnimNotifyState_MotionWarping::OnRootMotionModifierDeactivate)
```

<a id="sym-82262"></a>

## UAnimNotifyState_MotionWarping::AddRootMotionModifier_Implementation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AnimNotifyState_MotionWarping.cpp, строка 43 · function

```
URootMotionModifier * UAnimNotifyState_MotionWarping::AddRootMotionModifier_Implementation(UMotionWarpingComponent * MotionWarpingComp,const UAnimSequenceBase * Animation,float StartTime,float EndTime) const
```

AST · строки 43–51

```
45 Если (MotionWarpingComp && RootMotionModifier)
47   Возвращает MotionWarpingComp->AddModifierFromTemplate(RootMotionModifier, Animation, StartTime, EndTime)
50 Возвращает nullptr
```

<a id="sym-82263"></a>

## UAnimNotifyState_MotionWarping::OnRootMotionModifierActivate

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AnimNotifyState_MotionWarping.cpp, строка 53 · function

```
void UAnimNotifyState_MotionWarping::OnRootMotionModifierActivate(UMotionWarpingComponent * MotionWarpingComp,URootMotionModifier * Modifier)
```

Передаёт управление OnWarpBegin с аргументами MotionWarpingComp, Modifier. Сам вызов записан как отдельная инструкция.

AST · строки 53–57

```
56 Вызывает OnWarpBegin(MotionWarpingComp, Modifier)
```

<a id="sym-82264"></a>

## UAnimNotifyState_MotionWarping::OnRootMotionModifierUpdate

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AnimNotifyState_MotionWarping.cpp, строка 59 · function

```
void UAnimNotifyState_MotionWarping::OnRootMotionModifierUpdate(UMotionWarpingComponent * MotionWarpingComp,URootMotionModifier * Modifier)
```

Передаёт управление OnWarpUpdate с аргументами MotionWarpingComp, Modifier. Сам вызов записан как отдельная инструкция.

AST · строки 59–63

```
62 Вызывает OnWarpUpdate(MotionWarpingComp, Modifier)
```

<a id="sym-82265"></a>

## UAnimNotifyState_MotionWarping::OnRootMotionModifierDeactivate

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AnimNotifyState_MotionWarping.cpp, строка 65 · function

```
void UAnimNotifyState_MotionWarping::OnRootMotionModifierDeactivate(UMotionWarpingComponent * MotionWarpingComp,URootMotionModifier * Modifier)
```

Передаёт управление OnWarpEnd с аргументами MotionWarpingComp, Modifier. Сам вызов записан как отдельная инструкция.

AST · строки 65–69

```
68 Вызывает OnWarpEnd(MotionWarpingComp, Modifier)
```

<a id="sym-82266"></a>

## UAnimNotifyState_MotionWarping::ValidateAssociatedAssets

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AnimNotifyState_MotionWarping.cpp, строка 72 · function

```
void UAnimNotifyState_MotionWarping::ValidateAssociatedAssets()
```

AST · строки 72–116

```
74 Объявляет — static const FName NAME_AssetCheck("AssetCheck");
76 Если (UAnimSequenceBase* ContainingAsset = Cast<UAnimSequenceBase>(GetContainingAsset()))
78   Если (RootMotionModifier == nullptr)
80     Объявляет — FMessageLog AssetCheckLog(NAME_AssetCheck);
82     Объявляет — const FText MessageLooping = FText::Format( NSLOCTEXT("AnimNotify", "MotionWarping_InvalidRootMotionModifier", "Motion Warping window in {0} doesn't have a valid RootMotionModifier"), FText::AsCultureInvariant(GetNameSafe(ContainingAsset)));
85     Вызывает AssetCheckLog.Warning() ->AddToken(FUObjectToken::Create(ContainingAsset)) ->AddToken(FTextToken::Create(MessageLooping))
89     Если (GIsEditor)
91       Объявляет — const bool bForce = true;
92       Вызывает AssetCheckLog.Notify(MessageLooping, EMessageSeverity::Warning, bForce)
95   Иначе
95     Если (const URootMotionModifier_Warp* RootMotionModifierWarp = Cast<URootMotionModifier_Warp>(RootMotionModifier))
97       Если (RootMotionModifierWarp->WarpTargetName.IsNone())
99         Объявляет — FMessageLog AssetCheckLog(NAME_AssetCheck);
101         Объявляет — const FText MessageLooping = FText::Format( NSLOCTEXT("AnimNotify", "MotionWarping_InvalidWarpTargetName", "Motion Warping window in {0} doesn't specify a valid Warp Target Name"), FText::AsCultureInvariant(GetNameSafe(ContainingAsset)));
104         Вызывает AssetCheckLog.Warning() ->AddToken(FUObjectToken::Create(ContainingAsset)) ->AddToken(FTextToken::Create(MessageLooping))
108         Если (GIsEditor)
110           Объявляет — const bool bForce = true;
111           Вызывает AssetCheckLog.Notify(MessageLooping, EMessageSeverity::Warning, bForce)
```

<a id="sym-82267"></a>

## UAnimNotifyState_MotionWarping::DrawInEditor

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AnimNotifyState_MotionWarping.cpp, строка 118 · function

```
void UAnimNotifyState_MotionWarping::DrawInEditor(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * Animation,const FAnimNotifyEvent & NotifyEvent) const
```

AST · строки 118–130

```
120 Если (RootMotionModifier)
122   Объявляет — FAnimNotifyEvent NotifyEventWithColor = NotifyEvent;
123   Записывает в NotifyEventWithColor.NotifyColor значение NotifyColor
127   Объявляет — FMemMark Mark(FMemStack::Get());
128   Вызывает RootMotionModifier->DrawInEditor(PDI, MeshComp, Animation, NotifyEventWithColor)
```

<a id="sym-82268"></a>

## UAnimNotifyState_MotionWarping::DrawCanvasInEditor

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AnimNotifyState_MotionWarping.cpp, строка 132 · function

```
void UAnimNotifyState_MotionWarping::DrawCanvasInEditor(FCanvas & Canvas,FSceneView & View,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * Animation,const FAnimNotifyEvent & NotifyEvent) const
```

AST · строки 132–144

```
134 Если (RootMotionModifier)
136   Объявляет — FAnimNotifyEvent NotifyEventWithColor = NotifyEvent;
137   Записывает в NotifyEventWithColor.NotifyColor значение NotifyColor
141   Объявляет — FMemMark Mark(FMemStack::Get());
142   Вызывает RootMotionModifier->DrawCanvasInEditor(Canvas, View, MeshComp, Animation, NotifyEventWithColor)
```

<a id="sym-82269"></a>

## UAttributeBasedRootMotionComponent::UAttributeBasedRootMotionComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AttributeBasedRootMotionComponent.cpp, строка 19 · function

```
UAttributeBasedRootMotionComponent::UAttributeBasedRootMotionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в bWantsInitializeComponent значение true
23 Записывает в PrimaryComponentTick.TickGroup значение TG_PostUpdateWork
24 Записывает в PrimaryComponentTick.bCanEverTick значение true
```

<a id="sym-82270"></a>

## UAttributeBasedRootMotionComponent::InitializeComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AttributeBasedRootMotionComponent.cpp, строка 27 · function

```
void UAttributeBasedRootMotionComponent::InitializeComponent()
```

AST · строки 27–41

```
29 Вызывает Super::InitializeComponent()
31 Записывает в CharacterOwner значение Cast<ACharacter>(GetOwner())
33 Объявляет — ACharacter* Character = GetCharacterOwner();
34 Вызывает check(Character)
36 Записывает в PrePhysicsTickFunction.bCanEverTick значение true
37 Записывает в PrePhysicsTickFunction.bStartWithTickEnabled значение true
38 Вызывает PrePhysicsTickFunction.SetTickFunctionEnable(true)
39 Записывает в PrePhysicsTickFunction.TickGroup значение TG_PrePhysics
40 Записывает в PrePhysicsTickFunction.Target значение this
```

<a id="sym-82271"></a>

## UAttributeBasedRootMotionComponent::RegisterComponentTickFunctions

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AttributeBasedRootMotionComponent.cpp, строка 43 · function

```
void UAttributeBasedRootMotionComponent::RegisterComponentTickFunctions(bool bRegister)
```

AST · строки 43–64

```
45 Вызывает Super::RegisterComponentTickFunctions(bRegister)
47 Если (Mode == EAttributeBasedRootMotionMode::ApplyVelocity)
49   Если (bRegister)
51     Записывает в CharacterOwner значение Cast<ACharacter>(GetOwner())
52     Объявляет — ACharacter* Character = GetCharacterOwner();
53     Вызывает check(Character)
54     Объявляет — UCharacterMovementComponent* CharacterMovement = Character->GetCharacterMovement<UCharacterMovementComponent>();
56     Вызывает PrePhysicsTickFunction.RegisterTickFunction(GetComponentLevel())
57     Вызывает CharacterMovement->PrimaryComponentTick.AddPrerequisite(this, PrePhysicsTickFunction)
59   Иначе
61     Вызывает PrePhysicsTickFunction.UnRegisterTickFunction()
```

<a id="sym-82272"></a>

## UAttributeBasedRootMotionComponent::TickComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AttributeBasedRootMotionComponent.cpp, строка 67 · function

```
void UAttributeBasedRootMotionComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 67–100

```
69 Если (bEnableRootMotion)
71   Объявляет — static const FName RootMotionAttributeName = "RootMotionDelta";
72   Объявляет — static const UE::Anim::FAttributeId RootMotionAttributeId = { RootMotionAttributeName , FCompactPoseBoneIndex(0) };
74   Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
76   Если (ACharacter* Character = GetCharacterOwner())
78     Если (const USkeletalMeshComponent* Mesh = Character->GetMesh())
80       Если (const FTransformAnimationAttribute* RootMotionAttribute = Mesh->GetCustomAttributes().Find<FTransformAnimationAttribute>(RootMotionAttributeId))
82         Записывает в TranslationVelocity значение RootMotionAttribute->Value.GetTranslation() / DeltaTime
84         Объявляет — const FQuat RootMotionRotation = RootMotionAttribute->Value.GetRotation().GetShortestArcWith(FQuat::Identity);
85         Записывает в RotationVelocity значение RootMotionRotation.ToRotationVector() / DeltaTime
87         Если (Mode == EAttributeBasedRootMotionMode::ApplyDelta)
89           Если (UCharacterMovementComponent* CharacterMovement = Character->GetCharacterMovement<UCharacterMovementComponent>())
91             Вызывает CharacterMovement->RootMotionParams.Set(RootMotionAttribute->Value)
95         Вызывает UE_VLOG_ARROW(this, "Root Motion", Display, Character->GetActorTransform().GetLocation(), Character->GetActorTransform().GetLocation() + Mesh->GetComponentTransform().TransformVector(TranslationVelocity) * 0.1, FColor::Green, TEXT(""))
```

<a id="sym-82273"></a>

## FAttributeBasedRootMotionComponentPrePhysicsTickFunction::ExecuteTick

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AttributeBasedRootMotionComponent.cpp, строка 103 · function

```
void FAttributeBasedRootMotionComponentPrePhysicsTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 103–109

```
105 Вызывает FActorComponentTickFunction::ExecuteTickHelper(Target, /*bTickInEditor=*/ false, DeltaTime, TickType, [this](float DilatedTime) { Target->PrePhysicsTickComponent(DilatedTime); })
```

<a id="sym-82274"></a>

## FAttributeBasedRootMotionComponentPrePhysicsTickFunction::ExecuteTick::__anon954553da0102

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AttributeBasedRootMotionComponent.cpp, строка 106 · function

```
FAttributeBasedRootMotionComponentPrePhysicsTickFunction::ExecuteTick::__anon954553da0102(float DilatedTime)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [this]
107 Вызывает Target->PrePhysicsTickComponent(DilatedTime)
```

<a id="sym-82275"></a>

## FAttributeBasedRootMotionComponentPrePhysicsTickFunction::DiagnosticMessage

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AttributeBasedRootMotionComponent.cpp, строка 111 · function

```
FString FAttributeBasedRootMotionComponentPrePhysicsTickFunction::DiagnosticMessage()
```

AST · строки 111–114

```
113 Возвращает Target->GetFullName() + TEXT("[UAttributeBasedRootMotionComponent::PrePhysicsTick]")
```

<a id="sym-82276"></a>

## FAttributeBasedRootMotionComponentPrePhysicsTickFunction::DiagnosticContext

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AttributeBasedRootMotionComponent.cpp, строка 116 · function

```
FName FAttributeBasedRootMotionComponentPrePhysicsTickFunction::DiagnosticContext(bool bDetailed)
```

AST · строки 116–124

```
118 Если (bDetailed)
120   Возвращает FName(*FString::Printf(TEXT("AttributeBasedRootMotionComponentPrePhysicsTick/%s"), *GetFullNameSafe(Target)))
123 Возвращает FName(TEXT("AttributeBasedRootMotionComponentPrePhysicsTick"))
```

<a id="sym-82277"></a>

## UAttributeBasedRootMotionComponent::PrePhysicsTickComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/AttributeBasedRootMotionComponent.cpp, строка 126 · function

```
void UAttributeBasedRootMotionComponent::PrePhysicsTickComponent(float DeltaTime)
```

AST · строки 126–143

```
128 Если (!bEnableRootMotion)
130   Завершает вызов без значения
133 Если (ACharacter* Character = GetCharacterOwner())
135   Если (UCharacterMovementComponent* CharacterMovement = Character->GetCharacterMovement<UCharacterMovementComponent>())
137     Объявляет — FTransform RootMotion;
138     Вызывает RootMotion.SetTranslation(TranslationVelocity * DeltaTime)
139     Вызывает RootMotion.SetRotation(FQuat::MakeFromRotationVector(RotationVelocity*DeltaTime))
140     Вызывает CharacterMovement->RootMotionParams.Set(RootMotion)
```

<a id="sym-82278"></a>

## FMotionWarpingModule::StartupModule

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarping.cpp, строка 8 · function

```
void FMotionWarpingModule::StartupModule()
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-82279"></a>

## FMotionWarpingModule::ShutdownModule

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarping.cpp, строка 13 · function

```
void FMotionWarpingModule::ShutdownModule()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-82280"></a>

## UMotionWarpingCharacterAdapter::BeginDestroy

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingCharacterAdapter.cpp, строка 12 · function

```
void UMotionWarpingCharacterAdapter::BeginDestroy()
```

AST · строки 12–22

```
14 Объявляет — const ACharacter* RawTargetCharacter = TargetCharacter.Get();
15 Объявляет — UCharacterMovementComponent* CharacterMovement = RawTargetCharacter ? RawTargetCharacter->GetCharacterMovement() : nullptr;
16 Если (CharacterMovement)
18   Вызывает CharacterMovement->ProcessRootMotionPreConvertToWorld.Unbind()
21 Вызывает Super::BeginDestroy()
```

<a id="sym-82281"></a>

## UMotionWarpingCharacterAdapter::SetCharacter

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingCharacterAdapter.cpp, строка 24 · function

```
void UMotionWarpingCharacterAdapter::SetCharacter(ACharacter * InCharacter)
```

AST · строки 24–31

```
26 Если (ensureMsgf(InCharacter && InCharacter->GetCharacterMovement(), TEXT("Invalid Character or missing CharacterMovementComponent. Motion warping will not function.")))
28   Записывает в TargetCharacter значение InCharacter
29   Вызывает InCharacter->GetCharacterMovement()->ProcessRootMotionPreConvertToWorld.BindUObject(this, &UMotionWarpingCharacterAdapter::WarpLocalRootMotionOnCharacter)
```

<a id="sym-82282"></a>

## UMotionWarpingCharacterAdapter::GetActor

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingCharacterAdapter.cpp, строка 33 · function

```
AActor * UMotionWarpingCharacterAdapter::GetActor() const
```

AST · строки 33–36

```
35 Возвращает Cast<AActor>(TargetCharacter.Get())
```

<a id="sym-82283"></a>

## UMotionWarpingCharacterAdapter::GetMesh

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingCharacterAdapter.cpp, строка 38 · function

```
USkeletalMeshComponent * UMotionWarpingCharacterAdapter::GetMesh() const
```

AST · строки 38–45

```
40 Если (const ACharacter* RawTargetCharacter = TargetCharacter.Get())
42   Возвращает RawTargetCharacter->GetMesh()
44 Возвращает nullptr
```

<a id="sym-82284"></a>

## UMotionWarpingCharacterAdapter::GetVisualRootLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingCharacterAdapter.cpp, строка 47 · function

```
FVector UMotionWarpingCharacterAdapter::GetVisualRootLocation() const
```

AST · строки 47–56

```
49 Если (const ACharacter* RawTargetCharacter = TargetCharacter.Get())
51   Объявляет — const float CapsuleHalfHeight = RawTargetCharacter->GetCapsuleComponent()->GetScaledCapsuleHalfHeight();
52   Объявляет — const FQuat CurrentRotation = RawTargetCharacter->GetActorQuat();
53   Возвращает (RawTargetCharacter->GetActorLocation() - CurrentRotation.GetUpVector() * CapsuleHalfHeight)
55 Возвращает FVector::ZeroVector
```

<a id="sym-82285"></a>

## UMotionWarpingCharacterAdapter::GetBaseVisualTranslationOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingCharacterAdapter.cpp, строка 58 · function

```
FVector UMotionWarpingCharacterAdapter::GetBaseVisualTranslationOffset() const
```

AST · строки 58–65

```
60 Если (const ACharacter* RawTargetCharacter = TargetCharacter.Get())
62   Возвращает RawTargetCharacter->GetBaseTranslationOffset()
64 Возвращает FVector::ZeroVector
```

<a id="sym-82286"></a>

## UMotionWarpingCharacterAdapter::GetBaseVisualRotationOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingCharacterAdapter.cpp, строка 67 · function

```
FQuat UMotionWarpingCharacterAdapter::GetBaseVisualRotationOffset() const
```

AST · строки 67–74

```
69 Если (const ACharacter* RawTargetCharacter = TargetCharacter.Get())
71   Возвращает RawTargetCharacter->GetBaseRotationOffset()
73 Возвращает FQuat::Identity
```

<a id="sym-82287"></a>

## UMotionWarpingCharacterAdapter::WarpLocalRootMotionOnCharacter

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingCharacterAdapter.cpp, строка 76 · function

```
FTransform UMotionWarpingCharacterAdapter::WarpLocalRootMotionOnCharacter(const FTransform & LocalRootMotionTransform,UCharacterMovementComponent * TargetMoveComp,float DeltaSeconds)
```

AST · строки 76–122

```
78 Объявляет — const ACharacter* RawTargetCharacter = TargetCharacter.Get();
79 Если (WarpLocalRootMotionDelegate.IsBound() && RawTargetCharacter)
81   Объявляет — FMotionWarpingUpdateContext WarpingContext;
83   Записывает в WarpingContext.DeltaSeconds значение DeltaSeconds
86   Если (RawTargetCharacter->bClientUpdating)
88     Объявляет — const UCharacterMovementComponent* MoveComp = RawTargetCharacter->GetCharacterMovement();
89     Вызывает check(MoveComp)
91     Объявляет — const FSavedMove_Character* SavedMove = MoveComp->GetCurrentReplayedSavedMove();
92     Вызывает check(SavedMove)
94     Если (SavedMove->RootMotionMontage.IsValid())
96       Записывает в WarpingContext.Animation значение SavedMove->RootMotionMontage.Get()
97       Записывает в WarpingContext.CurrentPosition значение SavedMove->RootMotionTrackPosition
98       Записывает в WarpingContext.PreviousPosition значение SavedMove->RootMotionPreviousTrackPosition
99       Записывает в WarpingContext.PlayRate значение SavedMove->RootMotionPlayRateWithScale
102   Иначе
104     Если (const FAnimMontageInstance* RootMotionMontageInstance = RawTargetCharacter->GetRootMotionAnimMontageInstance())
106       Объявляет — const UAnimMontage* Montage = RootMotionMontageInstance->Montage;
107       Вызывает check(Montage)
109       Записывает в WarpingContext.Animation значение Montage
110       Записывает в WarpingContext.CurrentPosition значение RootMotionMontageInstance->GetPosition()
111       Записывает в WarpingContext.PreviousPosition значение RootMotionMontageInstance->GetPreviousPosition()
112       Записывает в WarpingContext.Weight значение RootMotionMontageInstance->GetWeight()
113       Записывает в WarpingContext.PlayRate значение RootMotionMontageInstance->Montage->RateScale * RootMotionMontageInstance->GetPlayRate()
118   Возвращает WarpLocalRootMotionDelegate.Execute(LocalRootMotionTransform, DeltaSeconds, &WarpingContext)
121 Возвращает LocalRootMotionTransform
```

<a id="sym-82288"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogMotionWarping)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-82289"></a>

## UMotionWarpingUtilities::ExtractLocalSpacePose

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 37 · function

```
void UMotionWarpingUtilities::ExtractLocalSpacePose(const UAnimSequenceBase * Animation,const FBoneContainer & BoneContainer,float Time,bool bExtractRootMotion,FCompactPose & OutPose)
```

AST · строки 37–57

```
39 Вызывает OutPose.SetBoneContainer(&BoneContainer)
41 Объявляет — FBlendedCurve Curve;
42 Вызывает Curve.InitFrom(BoneContainer)
44 Объявляет — FAnimExtractContext Context(static_cast<double>(Time), bExtractRootMotion);
46 Объявляет — UE::Anim::FStackAttributeContainer Attributes;
47 Объявляет — FAnimationPoseData AnimationPoseData(OutPose, Curve, Attributes);
48 Если (const UAnimSequence* AnimSequence = Cast<UAnimSequence>(Animation))
50   Вызывает AnimSequence->GetBonePose(AnimationPoseData, Context)
52 Иначе
52   Если (const UAnimMontage* AnimMontage = Cast<UAnimMontage>(Animation))
54     Объявляет — const FAnimTrack& AnimTrack = AnimMontage->SlotAnimTracks[0].AnimTrack;
55     Вызывает AnimTrack.GetAnimationPose(AnimationPoseData, Context)
```

<a id="sym-82290"></a>

## UMotionWarpingUtilities::ExtractComponentSpacePose

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 59 · function

```
void UMotionWarpingUtilities::ExtractComponentSpacePose(const UAnimSequenceBase * Animation,const FBoneContainer & BoneContainer,float Time,bool bExtractRootMotion,FCSPose<FCompactPose> & OutPose)
```

AST · строки 59–64

```
61 Объявляет — FCompactPose Pose;
62 Вызывает ExtractLocalSpacePose(Animation, BoneContainer, Time, bExtractRootMotion, Pose)
63 Вызывает OutPose.InitPose(MoveTemp(Pose))
```

<a id="sym-82291"></a>

## UMotionWarpingUtilities::ExtractRootMotionFromAnimation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 66 · function

```
FTransform UMotionWarpingUtilities::ExtractRootMotionFromAnimation(const UAnimSequenceBase * Animation,float StartTime,float EndTime)
```

AST · строки 66–100

```
68 Если (const UAnimMontage* Anim = Cast<UAnimMontage>(Animation))
73   Объявляет — FRootMotionMovementParams AccumulatedRootMotionParams;
75   Если (Anim->SlotAnimTracks.Num() > 0)
77     Объявляет — const FAnimTrack& RootMotionAnimTrack = Anim->SlotAnimTracks[0].AnimTrack;
79     Объявляет — TArray<FRootMotionExtractionStep> RootMotionExtractionSteps;
80     Вызывает RootMotionAnimTrack.GetRootMotionExtractionStepsForTrackRange(RootMotionExtractionSteps, StartTime, EndTime)
82     Перебор — for (const FRootMotionExtractionStep& CurStep : RootMotionExtractionSteps)
84       Если (CurStep.AnimSequence)
86         Вызывает AccumulatedRootMotionParams.Accumulate(CurStep.AnimSequence->ExtractRootMotionFromRange(CurStep.StartPosition, CurStep.EndPosition, FAnimExtractContext()))
91   Возвращает AccumulatedRootMotionParams.GetRootMotionTransform()
94 Если (const UAnimSequence* Anim = Cast<UAnimSequence>(Animation))
96   Возвращает Anim->ExtractRootMotionFromRange(StartTime, EndTime, FAnimExtractContext())
99 Возвращает FTransform::Identity
```

<a id="sym-82292"></a>

## UMotionWarpingUtilities::ExtractRootTransformFromAnimation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 102 · function

```
FTransform UMotionWarpingUtilities::ExtractRootTransformFromAnimation(const UAnimSequenceBase * Animation,float Time)
```

AST · строки 102–121

```
104 Если (const UAnimMontage* AnimMontage = Cast<UAnimMontage>(Animation))
106   Если (const FAnimSegment* Segment = AnimMontage->SlotAnimTracks[0].AnimTrack.GetSegmentAtTime(Time))
108     Если (const UAnimSequence* AnimSequence = Cast<UAnimSequence>(Segment->GetAnimReference()))
110       Объявляет — const float AnimSequenceTime = Segment->ConvertTrackPosToAnimPos(Time);
111       Возвращает AnimSequence->ExtractRootTrackTransform(FAnimExtractContext(static_cast<double>(AnimSequenceTime)), nullptr)
115 Иначе
115   Если (const UAnimSequence* AnimSequence = Cast<UAnimSequence>(Animation))
117     Возвращает AnimSequence->ExtractRootTrackTransform(FAnimExtractContext(static_cast<double>(Time)), nullptr)
120 Возвращает FTransform::Identity
```

<a id="sym-82293"></a>

## UMotionWarpingUtilities::GetMotionWarpingWindowsFromAnimation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 123 · function

```
void UMotionWarpingUtilities::GetMotionWarpingWindowsFromAnimation(const UAnimSequenceBase * Animation,TArray<FMotionWarpingWindowData> & OutWindows)
```

AST · строки 123–142

```
125 Если (Animation)
127   Вызывает OutWindows.Reset()
129   Цикл — for (int32 Idx = 0; Idx < Animation->Notifies.Num(); Idx++)
131     Объявляет — const FAnimNotifyEvent& NotifyEvent = Animation->Notifies[Idx];
132     Если (UAnimNotifyState_MotionWarping* Notify = Cast<UAnimNotifyState_MotionWarping>(NotifyEvent.NotifyStateClass))
134       Объявляет — FMotionWarpingWindowData Data;
135       Записывает в Data.AnimNotify значение Notify
136       Записывает в Data.StartTime значение NotifyEvent.GetTriggerTime()
137       Записывает в Data.EndTime значение NotifyEvent.GetEndTriggerTime()
138       Вызывает OutWindows.Add(Data)
```

<a id="sym-82294"></a>

## UMotionWarpingUtilities::GetMotionWarpingWindowsForWarpTargetFromAnimation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 144 · function

```
void UMotionWarpingUtilities::GetMotionWarpingWindowsForWarpTargetFromAnimation(const UAnimSequenceBase * Animation,FName WarpTargetName,TArray<FMotionWarpingWindowData> & OutWindows)
```

AST · строки 144–169

```
146 Если (Animation && WarpTargetName != NAME_None)
148   Вызывает OutWindows.Reset()
150   Цикл — for (int32 Idx = 0; Idx < Animation->Notifies.Num(); Idx++)
152     Объявляет — const FAnimNotifyEvent& NotifyEvent = Animation->Notifies[Idx];
153     Если (UAnimNotifyState_MotionWarping* Notify = Cast<UAnimNotifyState_MotionWarping>(NotifyEvent.NotifyStateClass))
155       Если (const URootMotionModifier_Warp* Modifier = Cast<const URootMotionModifier_Warp>(Notify->RootMotionModifier))
157         Если (Modifier->WarpTargetName == WarpTargetName)
159           Объявляет — FMotionWarpingWindowData Data;
160           Записывает в Data.AnimNotify значение Notify
161           Записывает в Data.StartTime значение NotifyEvent.GetTriggerTime()
162           Записывает в Data.EndTime значение NotifyEvent.GetEndTriggerTime()
163           Вызывает OutWindows.Add(Data)
```

<a id="sym-82295"></a>

## UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 172 · function

```
FTransform UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime(const ACharacter & Character,const UAnimSequenceBase * Animation,float Time,const FName & WarpPointBoneName)
```

AST · строки 172–201

```
174 Если (const USkeletalMeshComponent* Mesh = Character.GetMesh())
176   Если (const UAnimInstance* AnimInstance = Mesh->GetAnimInstance())
178     Объявляет — const FBoneContainer& FullBoneContainer = AnimInstance->GetRequiredBones();
179     Объявляет — const int32 BoneIndex = FullBoneContainer.GetPoseBoneIndexForBoneName(WarpPointBoneName);
180     Если (BoneIndex != INDEX_NONE)
182       Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray = { 0, (FBoneIndexType)BoneIndex };
183       Вызывает FullBoneContainer.GetReferenceSkeleton().EnsureParentsExistAndSort(RequiredBoneIndexArray)
185       Объявляет — FBoneContainer LimitedBoneContainer(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *FullBoneContainer.GetAsset());
187       Объявляет — FCSPose<FCompactPose> Pose;
188       Вызывает UMotionWarpingUtilities::ExtractComponentSpacePose(Animation, LimitedBoneContainer, Time, false, Pose)
191       Объявляет — const FTransform MeshCompRelativeRotInverse = FTransform(Character.GetBaseRotationOffset().Inverse());
193       Объявляет — const FTransform RootTransform = MeshCompRelativeRotInverse * Pose.GetComponentSpaceTransform(FCompactPoseBoneIndex(0));
194       Объявляет — const FTransform WarpPointTransform = MeshCompRelativeRotInverse * Pose.GetComponentSpaceTransform(FCompactPoseBoneIndex(1));
195       Возвращает RootTransform.GetRelativeTransform(WarpPointTransform)
200 Возвращает FTransform::Identity
```

<a id="sym-82296"></a>

## UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 204 · function

```
FTransform UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime(const UMotionWarpingBaseAdapter & WarpingAdapter,const UAnimSequenceBase * Animation,float Time,const FName & WarpPointBoneName)
```

AST · строки 204–233

```
206 Если (const USkeletalMeshComponent* Mesh = WarpingAdapter.GetMesh())
208   Если (const UAnimInstance* AnimInstance = Mesh->GetAnimInstance())
210     Объявляет — const FBoneContainer& FullBoneContainer = AnimInstance->GetRequiredBones();
211     Объявляет — const int32 BoneIndex = FullBoneContainer.GetPoseBoneIndexForBoneName(WarpPointBoneName);
212     Если (BoneIndex != INDEX_NONE)
214       Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray = { 0, (FBoneIndexType)BoneIndex };
215       Вызывает FullBoneContainer.GetReferenceSkeleton().EnsureParentsExistAndSort(RequiredBoneIndexArray)
217       Объявляет — FBoneContainer LimitedBoneContainer(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *FullBoneContainer.GetAsset());
219       Объявляет — FCSPose<FCompactPose> Pose;
220       Вызывает UMotionWarpingUtilities::ExtractComponentSpacePose(Animation, LimitedBoneContainer, Time, false, Pose)
223       Объявляет — const FTransform MeshCompRelativeRotInverse = FTransform(WarpingAdapter.GetBaseVisualRotationOffset().Inverse());
225       Объявляет — const FTransform RootTransform = MeshCompRelativeRotInverse * Pose.GetComponentSpaceTransform(FCompactPoseBoneIndex(0));
226       Объявляет — const FTransform WarpPointTransform = MeshCompRelativeRotInverse * Pose.GetComponentSpaceTransform(FCompactPoseBoneIndex(1));
227       Возвращает RootTransform.GetRelativeTransform(WarpPointTransform)
232 Возвращает FTransform::Identity
```

<a id="sym-82297"></a>

## UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 236 · function

```
FTransform UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime(const ACharacter & Character,const UAnimSequenceBase * Animation,float Time,const FTransform & WarpPointTransform)
```

AST · строки 236–242

```
239 Объявляет — const FTransform MeshCompRelativeRotInverse = FTransform(Character.GetBaseRotationOffset().Inverse());
240 Объявляет — const FTransform RootTransform = MeshCompRelativeRotInverse * UMotionWarpingUtilities::ExtractRootTransformFromAnimation(Animation, Time);
241 Возвращает RootTransform.GetRelativeTransform((MeshCompRelativeRotInverse * WarpPointTransform))
```

<a id="sym-82298"></a>

## UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 245 · function

```
FTransform UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime(const UMotionWarpingBaseAdapter & WarpingAdapter,const UAnimSequenceBase * Animation,float Time,const FTransform & WarpPointTransform)
```

AST · строки 245–251

```
248 Объявляет — const FTransform MeshCompRelativeRotInverse = FTransform(WarpingAdapter.GetBaseVisualRotationOffset().Inverse());
249 Объявляет — const FTransform RootTransform = MeshCompRelativeRotInverse * UMotionWarpingUtilities::ExtractRootTransformFromAnimation(Animation, Time);
250 Возвращает RootTransform.GetRelativeTransform((MeshCompRelativeRotInverse * WarpPointTransform))
```

<a id="sym-82299"></a>

## UMotionWarpingUtilities::ExtractBoneTransformFromAnimationAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 253 · function

```
void UMotionWarpingUtilities::ExtractBoneTransformFromAnimationAtTime(const UAnimInstance * AnimInstance,const UAnimSequenceBase * Animation,float Time,bool bExtractRootMotion,FName BoneName,bool bLocalSpace,FTransform & OutTransform)
```

AST · строки 253–280

```
255 Записывает в OutTransform значение FTransform::Identity
257 Если (AnimInstance && Animation)
259   Объявляет — FMemMark Mark(FMemStack::Get());
261   Объявляет — const int32 MeshBoneIndex = AnimInstance->GetRequiredBones().GetPoseBoneIndexForBoneName(BoneName);
262   Объявляет — const FCompactPoseBoneIndex PoseBoneIndex = AnimInstance->GetRequiredBones().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex));
264   Если (PoseBoneIndex != INDEX_NONE)
266     Если (bLocalSpace)
268       Объявляет — FCompactPose Pose;
269       Вызывает ExtractLocalSpacePose(Animation, AnimInstance->GetRequiredBones(), Time, bExtractRootMotion, Pose)
270       Записывает в OutTransform значение Pose[PoseBoneIndex]
272     Иначе
274       Объявляет — FCSPose<FCompactPose> Pose;
275       Вызывает UMotionWarpingUtilities::ExtractComponentSpacePose(Animation, AnimInstance->GetRequiredBones(), Time, bExtractRootMotion, Pose)
276       Записывает в OutTransform значение Pose.GetComponentSpaceTransform(PoseBoneIndex)
```

<a id="sym-82300"></a>

## UMotionWarpingComponent::UMotionWarpingComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 285 · function

```
UMotionWarpingComponent::UMotionWarpingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 285–290

```
286 Инициализирует — : Super(ObjectInitializer)
288 Записывает в bWantsInitializeComponent значение true
289 Вызывает SetIsReplicatedByDefault(true)
```

<a id="sym-82301"></a>

## UMotionWarpingComponent::GetLifetimeReplicatedProps

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 292 · function

```
void UMotionWarpingComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 292–300

```
294 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
296 Объявляет — FDoRepLifetimeParams Params;
297 Записывает в Params.bIsPushBased значение true
298 Записывает в Params.Condition значение COND_SimulatedOnly
299 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UMotionWarpingComponent, WarpTargets, Params)
```

<a id="sym-82302"></a>

## UMotionWarpingComponent::InitializeComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 302 · function

```
void UMotionWarpingComponent::InitializeComponent()
```

AST · строки 302–315

```
304 Вызывает Super::InitializeComponent()
307 Если (GetOwnerAdapter() == nullptr)
309   Если (ACharacter* CharacterOwner = Cast<ACharacter>(GetOwner()))
311     Объявляет — UMotionWarpingCharacterAdapter* CharacterAdapter = CreateOwnerAdapter<UMotionWarpingCharacterAdapter>();
312     Вызывает CharacterAdapter->SetCharacter(CharacterOwner)
```

<a id="sym-82303"></a>

## UMotionWarpingComponent::CreateOwnerAdapter

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 317 · function

```
UMotionWarpingBaseAdapter * UMotionWarpingComponent::CreateOwnerAdapter(TSubclassOf<UMotionWarpingBaseAdapter> AdapterClass)
```

AST · строки 317–324

```
319 Вызывает check(AdapterClass)
320 Записывает в OwnerAdapter значение NewObject<UMotionWarpingBaseAdapter>(this, AdapterClass)
321 Вызывает OwnerAdapter->WarpLocalRootMotionDelegate.BindUObject(this, &UMotionWarpingComponent::ProcessRootMotionPreConvertToWorld)
323 Возвращает OwnerAdapter
```

<a id="sym-82304"></a>

## UMotionWarpingComponent::ContainsModifier

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 326 · function

```
bool UMotionWarpingComponent::ContainsModifier(const UAnimSequenceBase * Animation,float StartTime,float EndTime) const
```

AST · строки 326–332

```
328 Возвращает Modifiers.ContainsByPredicate([=](const URootMotionModifier* Modifier) { return (Modifier->Animation == Animation && Modifier->StartTime == StartTime && Modifier->EndTime == EndTime); })
```

<a id="sym-82305"></a>

## UMotionWarpingComponent::ContainsModifier::__anon646e74bb0102

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 329 · function

```
UMotionWarpingComponent::ContainsModifier::__anon646e74bb0102(const URootMotionModifier* Modifier)
```

Лямбда AST · строки 329–331

```
328 Захват лямбды — [=]
330 Возвращает (Modifier->Animation == Animation && Modifier->StartTime == StartTime && Modifier->EndTime == EndTime)
```

<a id="sym-82306"></a>

## UMotionWarpingComponent::AddModifier

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 334 · function

```
int32 UMotionWarpingComponent::AddModifier(URootMotionModifier * Modifier)
```

AST · строки 334–346

```
336 Если (ensureAlways(Modifier))
338   Вызывает UE_LOGF(LogMotionWarping, Verbose, "MotionWarping: RootMotionModifier added. NetMode: %d WorldTime: %f Char: %ls Animation: %ls [%f %f] [%f %f] Loc: %ls Rot: %ls", GetWorld()->GetNetMode(), GetWorld()->GetTimeSeconds(), *GetNameSafe(GetOwner()), *GetNameSafe(Modifier->Animation.Get()), Modifier->StartTime, Modifier->EndTime, Modifier->PreviousPosition, Modifier->CurrentPosition, *GetOwner()->GetActorLocation().ToString(), *GetOwner()->GetActorRotation().ToCompactString())
342   Возвращает Modifiers.Add(Modifier)
345 Возвращает INDEX_NONE
```

<a id="sym-82307"></a>

## UMotionWarpingComponent::DisableAllRootMotionModifiers

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 348 · function

```
void UMotionWarpingComponent::DisableAllRootMotionModifiers()
```

AST · строки 348–357

```
350 Если (Modifiers.Num() > 0)
352   Перебор — for (URootMotionModifier* Modifier : Modifiers)
354     Вызывает Modifier->SetState(ERootMotionModifierState::Disabled)
```

<a id="sym-82308"></a>

## UMotionWarpingComponent::UpdateSwitchOffConditions

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 359 · function

```
void UMotionWarpingComponent::UpdateSwitchOffConditions()
```

AST · строки 359–424

```
361 Цикл — for (int32 i = WarpTargets.Num() - 1; i >= 0; --i)
363   Объявляет — FSwitchOffConditionData* SwitchOffConditionData = FindSwitchOffConditionData(WarpTargets[i].Name);
364   Если (!SwitchOffConditionData)
366     Переходит к следующей итерации — continue;
369   Объявляет — TArray<TObjectPtr<UMotionWarpingSwitchOffCondition>>* Conditions = &SwitchOffConditionData->SwitchOffConditions;
370   Если (!Conditions)
372     Переходит к следующей итерации — continue;
375   Объявляет — bool bClearCondition = false;
376   Объявляет — bool bPauseWarping = false;
377   Объявляет — bool bPauseRootMotion = false;
379   Перебор — for (const UMotionWarpingSwitchOffCondition* Condition : *Conditions)
381     Если (!IsValid(Condition) || !Condition->IsConditionValid())
383       Переходит к следующей итерации — continue;
385     Если (Condition->Check())
387       Выбор ветви — switch (Condition->GetEffect())
389         Ветка ESwitchOffConditionEffect::CancelFollow
390           Если (WarpTargets[i].bFollowComponent)
392             Записывает в WarpTargets[i].bFollowComponent значение false
393             Записывает в WarpTargets[i].Location значение Condition->GetTargetLocation()
394             Записывает в WarpTargets[i].Rotation значение Condition->GetTargetRotation()
396           Выходит из ближайшего цикла или switch — break;
397         Ветка ESwitchOffConditionEffect::CancelWarping
398           Записывает в bClearCondition значение true
399           Выходит из ближайшего цикла или switch — break;
400         Ветка ESwitchOffConditionEffect::PauseWarping
401           Записывает в bPauseWarping значение true
402           Выходит из ближайшего цикла или switch — break;
403         Ветка ESwitchOffConditionEffect::PauseRootMotion
404           Записывает в bPauseRootMotion значение true
405           Выходит из ближайшего цикла или switch — break;
406         Ветка default
407           Вызывает checkNoEntry()
413   Если (bClearCondition)
415     Вызывает RemoveSwitchOffConditions(WarpTargets[i].Name)
416     Вызывает WarpTargets.RemoveAtSwap(i)
418   Иначе
420     Записывает в WarpTargets[i].bWarpingPaused значение bPauseWarping
421     Записывает в WarpTargets[i].bRootMotionPaused значение bPauseRootMotion
```

<a id="sym-82309"></a>

## UMotionWarpingComponent::UpdateWithContext

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 426 · function

```
void UMotionWarpingComponent::UpdateWithContext(const FMotionWarpingUpdateContext & Context,float DeltaSeconds)
```

AST · строки 426–535

```
428 Вызывает UpdateSwitchOffConditions()
432 Если (!bPredictingTrajectory && Context.Animation.IsValid())
434   Объявляет — const UAnimSequenceBase* Animation = Context.Animation.Get();
435   Объявляет — const float PreviousPosition = Context.PreviousPosition;
436   Объявляет — const float CurrentPosition = Context.CurrentPosition;
439   Перебор — for (const FAnimNotifyEvent& NotifyEvent : Animation->Notifies)
441     Объявляет — const UAnimNotifyState_MotionWarping* MotionWarpingNotify = NotifyEvent.NotifyStateClass ? Cast<UAnimNotifyState_MotionWarping>(NotifyEvent.NotifyStateClass) : nullptr;
442     Если (MotionWarpingNotify)
444       Если (MotionWarpingNotify->RootMotionModifier == nullptr)
446         Вызывает UE_LOGF(LogMotionWarping, Warning, "MotionWarpingComponent::Update. A motion warping window in %ls doesn't have a valid root motion modifier!", *GetNameSafe(Animation))
447         Переходит к следующей итерации — continue;
450       Объявляет — const float StartTime = FMath::Clamp(NotifyEvent.GetTriggerTime(), 0.f, Animation->GetPlayLength());
451       Объявляет — const float EndTime = FMath::Clamp(NotifyEvent.GetEndTriggerTime(), 0.f, Animation->GetPlayLength());
453       Если (PreviousPosition >= StartTime && PreviousPosition < EndTime)
455         Если (!ContainsModifier(Animation, StartTime, EndTime))
457           Вызывает MotionWarpingNotify->OnBecomeRelevant(this, Animation, StartTime, EndTime)
463   Если (bSearchForWindowsInAnimsWithinMontages)
465     Если (const UAnimMontage* Montage = Cast<const UAnimMontage>(Context.Animation.Get()))
468       Цикл — for (int32 SlotIdx = 0; SlotIdx < Montage->SlotAnimTracks.Num(); SlotIdx++)
470         Объявляет — const FAnimTrack& AnimTrack = Montage->SlotAnimTracks[SlotIdx].AnimTrack;
472         Если (const FAnimSegment* AnimSegment = AnimTrack.GetSegmentAtTime(PreviousPosition))
474           Если (const UAnimSequenceBase* AnimReference = AnimSegment->GetAnimReference())
476             Перебор — for (const FAnimNotifyEvent& NotifyEvent : AnimReference->Notifies)
478               Объявляет — const UAnimNotifyState_MotionWarping* MotionWarpingNotify = NotifyEvent.NotifyStateClass ? Cast<UAnimNotifyState_MotionWarping>(NotifyEvent.NotifyStateClass) : nullptr;
479               Если (MotionWarpingNotify)
481                 Если (MotionWarpingNotify->RootMotionModifier == nullptr)
483                   Вызывает UE_LOGF(LogMotionWarping, Warning, "MotionWarpingComponent::Update. A motion warping window in %ls doesn't have a valid root motion modifier!", *GetNameSafe(AnimReference))
484                   Переходит к следующей итерации — continue;
487                 Объявляет — const float NotifyStartTime = FMath::Clamp(NotifyEvent.GetTriggerTime(), 0.f, AnimReference->GetPlayLength());
488                 Объявляет — const float NotifyEndTime = FMath::Clamp(NotifyEvent.GetEndTriggerTime(), 0.f, AnimReference->GetPlayLength());
491                 Объявляет — const float StartTime = (NotifyStartTime - AnimSegment->AnimStartTime) + AnimSegment->StartPos;
492                 Объявляет — const float EndTime = (NotifyEndTime - AnimSegment->AnimStartTime) + AnimSegment->StartPos;
494                 Если (PreviousPosition >= StartTime && PreviousPosition < EndTime)
496                   Если (!ContainsModifier(Montage, StartTime, EndTime))
498                     Вызывает MotionWarpingNotify->OnBecomeRelevant(this, Montage, StartTime, EndTime)
510 Вызывает OnPreUpdate.Broadcast(this)
513 Если (Modifiers.Num() > 0)
515   Перебор — for (URootMotionModifier* Modifier : Modifiers)
517     Вызывает Modifier->Update(Context)
521   Вызывает Modifiers.RemoveAll([this](const URootMotionModifier* Modifier) { if (Modifier->GetState() == ERootMotionModifierState::MarkedForRemoval) { UE_LOGF(LogMotionWarping, Verbose, "MotionWarping: RootMotionModifier removed. NetMode: %d WorldTime: %f Char: %ls Animation: %ls [%f %f] [%f %f] Loc: %ls Rot: %ls", GetWorld()->GetNetMode(), GetWorld()->GetTimeSeconds(), *GetNameSafe(GetOwner()), *GetNameSafe(Modifier->Animation.Get()), Modifier->StartTime, Modifier->EndTime, Modifier->PreviousPosition, Modifier->CurrentPosition, *GetOwner()->GetActorLocation().ToString(), *GetOwner()->GetActorRotation().ToCompactString()); return true; } return false; })
```

<a id="sym-82310"></a>

## UMotionWarpingComponent::UpdateWithContext::__anon646e74bb0202

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 522 · function

```
UMotionWarpingComponent::UpdateWithContext::__anon646e74bb0202(const URootMotionModifier* Modifier)
```

Лямбда AST · строки 522–533

```
521 Захват лямбды — [this]
523 Если (Modifier->GetState() == ERootMotionModifierState::MarkedForRemoval)
525   Вызывает UE_LOGF(LogMotionWarping, Verbose, "MotionWarping: RootMotionModifier removed. NetMode: %d WorldTime: %f Char: %ls Animation: %ls [%f %f] [%f %f] Loc: %ls Rot: %ls", GetWorld()->GetNetMode(), GetWorld()->GetTimeSeconds(), *GetNameSafe(GetOwner()), *GetNameSafe(Modifier->Animation.Get()), Modifier->StartTime, Modifier->EndTime, Modifier->PreviousPosition, Modifier->CurrentPosition, *GetOwner()->GetActorLocation().ToString(), *GetOwner()->GetActorRotation().ToCompactString())
529   Возвращает true
532 Возвращает false
```

<a id="sym-82311"></a>

## UMotionWarpingComponent::ProcessRootMotionPreConvertToWorld

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 537 · function

```
FTransform UMotionWarpingComponent::ProcessRootMotionPreConvertToWorld(const FTransform & InRootMotion,float DeltaSeconds,const FMotionWarpingUpdateContext * InContext)
```

AST · строки 537–670

```
539 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
540   Если (FMotionWarpingCVars::CVarMotionWarpingDisable.GetValueOnAnyThread() > 0)
542     Возвращает InRootMotion
545 Если (!InContext)
547   Возвращает InRootMotion
551 Вызывает UpdateWithContext(*InContext, DeltaSeconds)
553 Объявляет — FTransform FinalRootMotion = InRootMotion;
556 Перебор — for (URootMotionModifier* Modifier : Modifiers)
558   Если (Modifier->GetState() == ERootMotionModifierState::Active)
560     Записывает в FinalRootMotion значение Modifier->ProcessRootMotion(FinalRootMotion, DeltaSeconds)
564 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
565   Объявляет — const int32 DebugLevel = FMotionWarpingCVars::CVarMotionWarpingDebug.GetValueOnAnyThread();
566   Если (DebugLevel >= 2 && OwnerAdapter)
568     Объявляет — const float DrawDebugDuration = FMotionWarpingCVars::CVarMotionWarpingDrawDebugDuration.GetValueOnGameThread();
569     Объявляет — const float PointSize = 7.f;
570     Объявляет — const FVector ActorFeetLocation = OwnerAdapter->GetVisualRootLocation();
571     Если (Modifiers.Num() > 0)
573       Если (!OriginalRootMotionAccum.IsSet())
575         Записывает в OriginalRootMotionAccum значение ActorFeetLocation
576         Записывает в WarpedRootMotionAccum значение ActorFeetLocation
579       Записывает в OriginalRootMotionAccum значение OriginalRootMotionAccum.GetValue() + (OwnerAdapter->GetMesh()->ConvertLocalRootMotionToWorld(FTransform(InRootMotion.GetLocation()))).GetLocation()
580       Записывает в WarpedRootMotionAccum значение WarpedRootMotionAccum.GetValue() + (OwnerAdapter->GetMesh()->ConvertLocalRootMotionToWorld(FTransform(FinalRootMotion.GetLocation()))).GetLocation()
582       Вызывает DrawDebugPoint(GetWorld(), OriginalRootMotionAccum.GetValue(), PointSize, FColor::Red, false, DrawDebugDuration, 0)
583       Вызывает DrawDebugPoint(GetWorld(), WarpedRootMotionAccum.GetValue(), PointSize, FColor::Green, false, DrawDebugDuration, 0)
585     Иначе
587       Вызывает OriginalRootMotionAccum.Reset()
588       Вызывает WarpedRootMotionAccum.Reset()
591     Вызывает DrawDebugPoint(GetWorld(), ActorFeetLocation, PointSize, FColor::Blue, false, DrawDebugDuration, 0)
594   Объявляет — const int32 DebugValSwitchOffCondition = FMotionWarpingCVars::CVarWarpedSwitchOffConditionDebug->GetInt();
596   Объявляет — const bool bDebugSwitchOffCondition = (DebugValSwitchOffCondition == 1 && GetOwner()->IsSelected()) || DebugValSwitchOffCondition == 2;
598   Объявляет — const int32 DebugValTarget = FMotionWarpingCVars::CVarWarpedTargetDebug->GetInt();
599   Объявляет — const bool bDebugTarget = (DebugValTarget == 1 && GetOwner()->IsSelected()) || DebugValTarget == 2;
601   Объявляет — const FVector ActorLocation = GetOwner()->GetActorLocation();
602   Объявляет — FVector TextLocation = ActorLocation;
603   Объявляет — constexpr float VerticalTextOffset = -10.0f;
605   Объявляет — TArray<URootMotionModifier_Warp*> WarpModifiers;
606   Перебор — for (URootMotionModifier* Modifier : Modifiers)
608     Если (Modifier->GetState() == ERootMotionModifierState::Active)
610       Если (URootMotionModifier_Warp* WarpModifier = Cast<URootMotionModifier_Warp>(Modifier))
612         Вызывает WarpModifiers.Add(WarpModifier)
617   Цикл — for (int32 i = 0; i < WarpTargets.Num(); ++i)
619     Объявляет — const FMotionWarpingTarget& WarpingTarget = WarpTargets[i];
622     Если (!WarpModifiers.ContainsByPredicate([&WarpingTarget](const URootMotionModifier_Warp* Mod) {return Mod->WarpTargetName == WarpingTarget.Name; }))
624       Переходит к следующей итерации — continue;
628     Объявляет — FColor WarpTargetColor = (i % 2) != 0 ? FColor(21, 76, 190) : FColor::Green;
630     Если (bDebugTarget)
632       Объявляет — FVector TargetLocation = WarpingTarget.GetTargetTrasform().GetLocation();
633       Вызывает DrawDebugSphere(GetWorld(), TargetLocation, 5.0f, 16, WarpTargetColor, false)
635       Вызывает DrawDebugLine(GetWorld(), TextLocation, WarpingTarget.GetTargetTrasform().GetLocation(), WarpTargetColor)
637       Объявляет — FString DebugText = FString::Printf(TEXT("Warp target name: %s, is dynamic: %s"), *WarpingTarget.Name.ToString(), WarpingTarget.bFollowComponent ? TEXT("True") : TEXT("False"));
638       Вызывает DrawDebugString(GetWorld(), TextLocation, DebugText, nullptr, WarpTargetColor, 0.f, true)
639       Обновляет TextLocation.Z операцией += с VerticalTextOffset
642     Если (bDebugSwitchOffCondition)
644       Если (FSwitchOffConditionData* ConditionData = FindSwitchOffConditionData(WarpingTarget.Name))
646         Вызывает DrawDebugString(GetWorld(), TextLocation, TEXT("Switch off conditions:"), nullptr, FColor::White, 0.f, true)
647         Обновляет TextLocation.Z операцией += с VerticalTextOffset
649         Перебор — for (const UMotionWarpingSwitchOffCondition* Condition : ConditionData->SwitchOffConditions)
651           Объявляет — const bool bConditionTrue = Condition->Check();
652           Объявляет — FColor SwitchOffConditionTextColor = bConditionTrue ? FColor::Red : FColor::Yellow;
653           Вызывает DrawDebugString(GetWorld(), TextLocation, FString::Printf(TEXT("%s - %s"), *Condition->ExtraDebugInfo(), bConditionTrue ? TEXT("TRUE") : TEXT("FALSE")), nullptr, SwitchOffConditionTextColor, 0.f, true)
660           Обновляет TextLocation.Z операцией += с VerticalTextOffset
665     Обновляет TextLocation.Z операцией += с VerticalTextOffset
669 Возвращает FinalRootMotion
```

<a id="sym-82312"></a>

## UMotionWarpingComponent::ProcessRootMotionPreConvertToWorld::__anon646e74bb0302

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 622 · function

```
UMotionWarpingComponent::ProcessRootMotionPreConvertToWorld::__anon646e74bb0302(const URootMotionModifier_Warp* Mod)
```

Лямбда AST · строки 622–622

```
622 Захват лямбды — [&WarpingTarget]
622 Возвращает Mod->WarpTargetName == WarpingTarget.Name
```

<a id="sym-82313"></a>

## UMotionWarpingComponent::FindAndUpdateWarpTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 673 · function

```
bool UMotionWarpingComponent::FindAndUpdateWarpTarget(const FMotionWarpingTarget & WarpTarget)
```

AST · строки 673–685

```
675 Цикл — for (int32 Idx = 0; Idx < WarpTargets.Num(); Idx++)
677   Если (WarpTargets[Idx].Name == WarpTarget.Name)
679     Записывает в WarpTargets[Idx] значение WarpTarget
680     Возвращает true
684 Возвращает false
```

<a id="sym-82314"></a>

## UMotionWarpingComponent::AddOrUpdateWarpTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 687 · function

```
void UMotionWarpingComponent::AddOrUpdateWarpTarget(const FMotionWarpingTarget & WarpTarget)
```

AST · строки 687–707

```
689 Если (WarpTarget.Name != NAME_None)
692   Если (!FindAndUpdateWarpTarget(WarpTarget))
694     Объявляет — int32 Idx = WarpTargets.Add(WarpTarget);
696     Если (FSwitchOffConditionData* SwitchOffConditionData = FindSwitchOffConditionData(WarpTarget.Name))
698       Вызывает SwitchOffConditionData->SetMotionWarpingTarget(&WarpTargets[Idx])
702   Если (!bPredictingTrajectory)
704     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UMotionWarpingComponent, WarpTargets, this)
```

<a id="sym-82315"></a>

## UMotionWarpingComponent::RemoveWarpTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 709 · function

```
int32 UMotionWarpingComponent::RemoveWarpTarget(FName WarpTargetName)
```

AST · строки 709–721

```
711 Объявляет — const int32 NumRemoved = WarpTargets.RemoveAll([&WarpTargetName](const FMotionWarpingTarget& WarpTarget) { return WarpTarget.Name == WarpTargetName; });
713 Если (NumRemoved > 0 && !bPredictingTrajectory)
715   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UMotionWarpingComponent, WarpTargets, this)
718 Вызывает RemoveSwitchOffConditions(WarpTargetName)
720 Возвращает NumRemoved
```

<a id="sym-82316"></a>

## UMotionWarpingComponent::RemoveWarpTarget::__anon646e74bb0402

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 711 · function

```
UMotionWarpingComponent::RemoveWarpTarget::__anon646e74bb0402(const FMotionWarpingTarget& WarpTarget)
```

Лямбда AST · строки 711–711

```
711 Захват лямбды — [&WarpTargetName]
711 Возвращает WarpTarget.Name == WarpTargetName
```

<a id="sym-82317"></a>

## UMotionWarpingComponent::RemoveWarpTargets

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 723 · function

```
int32 UMotionWarpingComponent::RemoveWarpTargets(const TArray<FName> & WarpTargetNames)
```

AST · строки 723–737

```
725 Объявляет — int32 NumRemoved = 0;
726 Перебор — for (const FName& WarpTargetName : WarpTargetNames)
728   Обновляет NumRemoved операцией += с RemoveWarpTarget(WarpTargetName)
731 Если (NumRemoved > 0 && !bPredictingTrajectory)
733   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UMotionWarpingComponent, WarpTargets, this)
736 Возвращает NumRemoved
```

<a id="sym-82318"></a>

## UMotionWarpingComponent::AddSwitchOffCondition

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 739 · function

```
void UMotionWarpingComponent::AddSwitchOffCondition(FName WarpTargetName,UMotionWarpingSwitchOffCondition * Condition)
```

AST с фрагментами · строки 739–761

```
741 Если (IsValid(Condition))
743   Если (const FMotionWarpingTarget* MotionWarpingTarget = FindWarpTarget(WarpTargetName))
745     Вызывает Condition->SetMotionWarpingTarget(MotionWarpingTarget)
748   Если (FSwitchOffConditionData* SwitchOffConditionData = FindSwitchOffConditionData(WarpTargetName))
750     Вызывает SwitchOffConditionData->SwitchOffConditions.Add(Condition)
752   Иначе
754     Вызывает SwitchOffConditions.Add(FSwitchOffConditionData(WarpTargetName, Condition))
757 Иначе
759   Вызывает UE_LOGF(LogMotionWarping, Error, "Trying to add invalid switch off condition")
```

<a id="sym-82319"></a>

## UMotionWarpingComponent::RemoveSwitchOffConditions

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 763 · function

```
void UMotionWarpingComponent::RemoveSwitchOffConditions(FName WarpTargetName)
```

AST · строки 763–774

```
765 Объявляет — const int32 Index = SwitchOffConditions.IndexOfByPredicate([WarpTargetName](FSwitchOffConditionData Condition) { return Condition.WarpTargetName == WarpTargetName; });
770 Если (Index != INDEX_NONE)
772   Вызывает SwitchOffConditions.RemoveAtSwap(Index)
```

<a id="sym-82320"></a>

## UMotionWarpingComponent::RemoveSwitchOffConditions::__anon646e74bb0502

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 766 · function

```
UMotionWarpingComponent::RemoveSwitchOffConditions::__anon646e74bb0502(FSwitchOffConditionData Condition)
```

Лямбда AST · строки 766–768

```
765 Захват лямбды — [WarpTargetName]
767 Возвращает Condition.WarpTargetName == WarpTargetName
```

<a id="sym-82321"></a>

## UMotionWarpingComponent::FindSwitchOffConditionData

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 776 · function

```
FSwitchOffConditionData * UMotionWarpingComponent::FindSwitchOffConditionData(FName WarpTargetName)
```

AST · строки 776–782

```
778 Возвращает SwitchOffConditions.FindByPredicate([WarpTargetName](FSwitchOffConditionData Condition) { return Condition.WarpTargetName == WarpTargetName; })
```

<a id="sym-82322"></a>

## UMotionWarpingComponent::FindSwitchOffConditionData::__anon646e74bb0602

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 779 · function

```
UMotionWarpingComponent::FindSwitchOffConditionData::__anon646e74bb0602(FSwitchOffConditionData Condition)
```

Лямбда AST · строки 779–781

```
778 Захват лямбды — [WarpTargetName]
780 Возвращает Condition.WarpTargetName == WarpTargetName
```

<a id="sym-82323"></a>

## UMotionWarpingComponent::BeginTrajectoryPredictions

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 784 · function

```
void UMotionWarpingComponent::BeginTrajectoryPredictions(const FAnimMontageInstance * MontageInstance)
```

AST · строки 784–809

```
786 Вызывает check(!bPredictingTrajectory)
789 Вызывает ensure(SwitchOffConditions.IsEmpty())
791 Записывает в bPredictingTrajectory значение true
793 Записывает в CachedOwnerAdapter значение OwnerAdapter
795 Объявляет — UMotionWarpingMontageTrajectoryAdapter* MontageTrajectoryAdapter = nullptr;
796 Если (!PredictionAdapter)
799   Записывает в MontageTrajectoryAdapter значение CreateOwnerAdapter<UMotionWarpingMontageTrajectoryAdapter>()
800   Записывает в PredictionAdapter значение MontageTrajectoryAdapter
802 Иначе
804   Записывает в OwnerAdapter значение PredictionAdapter
805   Записывает в MontageTrajectoryAdapter значение CastChecked<UMotionWarpingMontageTrajectoryAdapter>(OwnerAdapter)
808 Вызывает MontageTrajectoryAdapter->InitializeFrom(CachedOwnerAdapter, MontageInstance)
```

<a id="sym-82324"></a>

## UMotionWarpingComponent::EndTrajectoryPredictions

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 811 · function

```
void UMotionWarpingComponent::EndTrajectoryPredictions()
```

AST · строки 811–825

```
813 Вызывает check(bPredictingTrajectory)
816 Записывает в OwnerAdapter значение CachedOwnerAdapter
819 Если (UMotionWarpingMontageTrajectoryAdapter* MontageTrajectoryAdapter = Cast<UMotionWarpingMontageTrajectoryAdapter>(PredictionAdapter))
821   Вызывает MontageTrajectoryAdapter->RestoreState()
824 Записывает в bPredictingTrajectory значение false
```

<a id="sym-82325"></a>

## UMotionWarpingComponent::IsPredictingTrajectory

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 827 · function

```
bool UMotionWarpingComponent::IsPredictingTrajectory() const
```

AST · строки 827–830

```
829 Возвращает bPredictingTrajectory
```

<a id="sym-82326"></a>

## UMotionWarpingComponent::RemoveAllWarpTargets

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 832 · function

```
int32 UMotionWarpingComponent::RemoveAllWarpTargets()
```

AST · строки 832–849

```
834 Объявляет — const int32 NumRemoved = WarpTargets.Num();
836 Перебор — for (const FMotionWarpingTarget& Target : WarpTargets)
838   Вызывает RemoveSwitchOffConditions(Target.Name)
841 Вызывает WarpTargets.Reset()
843 Если (NumRemoved > 0 && !bPredictingTrajectory)
845   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UMotionWarpingComponent, WarpTargets, this)
848 Возвращает NumRemoved
```

<a id="sym-82327"></a>

## UMotionWarpingComponent::AddOrUpdateWarpTargetFromTransform

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 851 · function

```
void UMotionWarpingComponent::AddOrUpdateWarpTargetFromTransform(FName WarpTargetName,FTransform TargetTransform)
```

AST · строки 851–854

```
853 Вызывает AddOrUpdateWarpTarget(FMotionWarpingTarget(WarpTargetName, TargetTransform))
```

<a id="sym-82328"></a>

## UMotionWarpingComponent::AddOrUpdateWarpTargetFromComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 856 · function

```
void UMotionWarpingComponent::AddOrUpdateWarpTargetFromComponent(FName WarpTargetName,const USceneComponent * Component,FName BoneName,bool bFollowComponent,FVector LocationOffset,FRotator RotationOffset)
```

Передаёт управление AddOrUpdateWarpTargetFromComponent с аргументами WarpTargetName, Component, BoneName, bFollowComponent, EWarpTargetLocationOffsetDirection::TargetsForwardVector, LocationOffset, RotationOffset. Сам вызов записан как отдельная инструкция.

AST · строки 856–859

```
858 Вызывает AddOrUpdateWarpTargetFromComponent(WarpTargetName, Component, BoneName, bFollowComponent, EWarpTargetLocationOffsetDirection::TargetsForwardVector, LocationOffset, RotationOffset)
```

<a id="sym-82329"></a>

## UMotionWarpingComponent::AddOrUpdateWarpTargetFromComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 861 · function

```
void UMotionWarpingComponent::AddOrUpdateWarpTargetFromComponent(FName WarpTargetName,const USceneComponent * Component,FName BoneName,bool bFollowComponent,EWarpTargetLocationOffsetDirection LocationOffsetDirection,FVector LocationOffset,FRotator RotationOffset)
```

AST · строки 861–870

```
863 Если (Component == nullptr)
865   Вызывает UE_LOGF(LogMotionWarping, Warning, "AddOrUpdateWarpTargetFromComponent has failed!. Reason: Invalid Component")
866   Завершает вызов без значения
869 Вызывает AddOrUpdateWarpTarget(FMotionWarpingTarget(WarpTargetName, Component, BoneName, bFollowComponent, LocationOffsetDirection, GetOwner(), LocationOffset, RotationOffset))
```

<a id="sym-82330"></a>

## UMotionWarpingComponent::AddModifierFromTemplate

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingComponent.cpp, строка 872 · function

```
URootMotionModifier * UMotionWarpingComponent::AddModifierFromTemplate(URootMotionModifier * Template,const UAnimSequenceBase * Animation,float StartTime,float EndTime)
```

AST · строки 872–889

```
874 Если (ensureAlways(Template))
876   Объявляет — FObjectDuplicationParameters Params(Template, this);
877   Объявляет — URootMotionModifier* NewRootMotionModifier = CastChecked<URootMotionModifier>(StaticDuplicateObjectEx(Params));
879   Записывает в NewRootMotionModifier->Animation значение Animation
880   Записывает в NewRootMotionModifier->StartTime значение StartTime
881   Записывает в NewRootMotionModifier->EndTime значение EndTime
883   Вызывает AddModifier(NewRootMotionModifier)
885   Возвращает NewRootMotionModifier
888 Возвращает nullptr
```

<a id="sym-82331"></a>

## UMotionWarpingFunctionLibrary::MakeMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingFunctionLibrary.cpp, строка 6 · function

```
FMotionWarpingTarget UMotionWarpingFunctionLibrary::MakeMotionWarpingTarget(const FName Name,const FVector Location,const FRotator Rotation,const USceneComponent * Component,FName BoneName,bool bFollowComponent,EWarpTargetLocationOffsetDirection LocationOffsetDirection,const AActor * AvatarActor,const FVector LocationOffset,const FRotator RotationOffset)
```

AST · строки 6–26

```
8 Если (Component)
10   Возвращает FMotionWarpingTarget(Name, Component, BoneName, bFollowComponent, LocationOffsetDirection, AvatarActor, LocationOffset, RotationOffset)
12 Иначе
14   Объявляет — FMotionWarpingTarget Result = FMotionWarpingTarget();
17   Записывает в Result.Name значение Name
18   Записывает в Result.Location значение Location
19   Записывает в Result.Rotation значение Rotation
20   Записывает в Result.Component значение nullptr
21   Записывает в Result.BoneName значение NAME_None
22   Записывает в Result.bFollowComponent значение false
24   Возвращает Result
```

<a id="sym-82332"></a>

## UMotionWarpingMontageTrajectoryAdapter::InitializeFrom

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingMontageTrajectoryAdapter.cpp, строка 11 · function

```
void UMotionWarpingMontageTrajectoryAdapter::InitializeFrom(const UMotionWarpingBaseAdapter * InAdapter,const FAnimMontageInstance * InMontageInstance)
```

AST · строки 11–49

```
13 Вызывает ensure(InAdapter)
14 Вызывает ensure(InMontageInstance)
16 Если (!InAdapter || !InMontageInstance)
18   Завершает вызов без значения
21 Записывает в CurrentTransform значение InAdapter->GetCurrentTransform()
22 Записывает в VisualRootLocation значение InAdapter->GetVisualRootLocation()
23 Записывает в BaseVisualTranslationOffset значение InAdapter->GetBaseVisualTranslationOffset()
24 Записывает в BaseVisualRotationOffset значение InAdapter->GetBaseVisualRotationOffset()
27 Записывает в Montage значение InMontageInstance->Montage
28 Записывает в MontageWeight значение InMontageInstance->GetWeight()
29 Записывает в MontagePlayRate значение InMontageInstance->Montage->RateScale * InMontageInstance->GetPlayRate()
33 Объявляет — UMotionWarpingComponent* WarpingComponent = CastChecked<UMotionWarpingComponent>(GetOuter());
36 Вызывает ensure(WarpingComponent->SwitchOffConditions.IsEmpty())
38 Записывает в CachedWarpState.Modifiers значение WarpingComponent->Modifiers
39 Записывает в CachedWarpState.WarpTargets значение WarpingComponent->WarpTargets
40 Записывает в CachedWarpState.SwitchOffConditions значение WarpingComponent->SwitchOffConditions
42 Вызывает CachedWarpState.ModifierSwapStates.Reset()
43 Перебор — for (URootMotionModifier* Modifer : WarpingComponent->Modifiers)
46   Вызывает CachedWarpState.ModifierSwapStates.Add(Modifer->GetSwapState())
```

<a id="sym-82333"></a>

## UMotionWarpingMontageTrajectoryAdapter::RestoreState

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingMontageTrajectoryAdapter.cpp, строка 51 · function

```
void UMotionWarpingMontageTrajectoryAdapter::RestoreState()
```

AST · строки 51–69

```
53 Объявляет — UMotionWarpingComponent* WarpingComponent = CastChecked<UMotionWarpingComponent>(GetOuter());
55 Записывает в WarpingComponent->Modifiers значение MoveTemp(CachedWarpState.Modifiers)
56 Записывает в WarpingComponent->WarpTargets значение MoveTemp(CachedWarpState.WarpTargets)
57 Записывает в WarpingComponent->SwitchOffConditions значение MoveTemp(CachedWarpState.SwitchOffConditions)
59 Вызывает ensure(WarpingComponent->Modifiers.Num() == CachedWarpState.ModifierSwapStates.Num())
60 Цикл — for (int32 Index = 0; Index < CachedWarpState.ModifierSwapStates.Num(); Index++)
62   Вызывает WarpingComponent->Modifiers[Index]->RestoreFromSwapState(CachedWarpState.ModifierSwapStates[Index])
65 Вызывает CachedWarpState.Modifiers.Reset()
66 Вызывает CachedWarpState.WarpTargets.Reset()
67 Вызывает CachedWarpState.SwitchOffConditions.Reset()
68 Вызывает CachedWarpState.ModifierSwapStates.Reset()
```

<a id="sym-82334"></a>

## UMotionWarpingMontageTrajectoryAdapter::GetCurrentTransform

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingMontageTrajectoryAdapter.cpp, строка 71 · function

```
FTransform UMotionWarpingMontageTrajectoryAdapter::GetCurrentTransform() const
```

AST · строки 71–74

```
73 Возвращает CurrentTransform
```

<a id="sym-82335"></a>

## UMotionWarpingMontageTrajectoryAdapter::GetVisualRootLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingMontageTrajectoryAdapter.cpp, строка 76 · function

```
FVector UMotionWarpingMontageTrajectoryAdapter::GetVisualRootLocation() const
```

AST · строки 76–79

```
78 Возвращает VisualRootLocation
```

<a id="sym-82336"></a>

## UMotionWarpingMontageTrajectoryAdapter::SetCurrentTransform

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingMontageTrajectoryAdapter.cpp, строка 81 · function

```
void UMotionWarpingMontageTrajectoryAdapter::SetCurrentTransform(const FTransform InCurrentTransform)
```

Выполняет присваивание CurrentTransform из InCurrentTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в CurrentTransform значение InCurrentTransform
```

<a id="sym-82337"></a>

## UMotionWarpingMontageTrajectoryAdapter::SetVisualRootLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingMontageTrajectoryAdapter.cpp, строка 86 · function

```
void UMotionWarpingMontageTrajectoryAdapter::SetVisualRootLocation(const FVector InVisualRootLocation)
```

Выполняет присваивание VisualRootLocation из InVisualRootLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в VisualRootLocation значение InVisualRootLocation
```

<a id="sym-82338"></a>

## UMotionWarpingMontageTrajectoryAdapter::GetBaseVisualTranslationOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingMontageTrajectoryAdapter.cpp, строка 91 · function

```
FVector UMotionWarpingMontageTrajectoryAdapter::GetBaseVisualTranslationOffset() const
```

AST · строки 91–94

```
93 Возвращает BaseVisualTranslationOffset
```

<a id="sym-82339"></a>

## UMotionWarpingMontageTrajectoryAdapter::GetBaseVisualRotationOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingMontageTrajectoryAdapter.cpp, строка 96 · function

```
FQuat UMotionWarpingMontageTrajectoryAdapter::GetBaseVisualRotationOffset() const
```

AST · строки 96–99

```
98 Возвращает BaseVisualRotationOffset
```

<a id="sym-82340"></a>

## UMotionWarpingMontageTrajectoryAdapter::WarpLocalRootMotionOnMontageTrajectory

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingMontageTrajectoryAdapter.cpp, строка 101 · function

```
FTransform UMotionWarpingMontageTrajectoryAdapter::WarpLocalRootMotionOnMontageTrajectory(const FTransform & LocalRootMotionTransform,float DeltaSeconds,float InMontagePreviousPosition,float InMontageCurrentPosition)
```

AST · строки 101–118

```
103 Если (WarpLocalRootMotionDelegate.IsBound() && Montage)
105   Объявляет — FMotionWarpingUpdateContext WarpingContext;
107   Записывает в WarpingContext.DeltaSeconds значение DeltaSeconds
108   Записывает в WarpingContext.Animation значение Montage
109   Записывает в WarpingContext.CurrentPosition значение InMontageCurrentPosition
110   Записывает в WarpingContext.PreviousPosition значение InMontagePreviousPosition
111   Записывает в WarpingContext.Weight значение MontageWeight
112   Записывает в WarpingContext.PlayRate значение MontagePlayRate
114   Возвращает WarpLocalRootMotionDelegate.Execute(LocalRootMotionTransform, DeltaSeconds, &WarpingContext)
117 Возвращает LocalRootMotionTransform
```

<a id="sym-82341"></a>

## FSwitchOffConditionData::SetMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 10 · function

```
void FSwitchOffConditionData::SetMotionWarpingTarget(const FMotionWarpingTarget * MotionWarpingTarget)
```

AST · строки 10–16

```
12 Перебор — for (UMotionWarpingSwitchOffCondition* SwitchOffCondition : SwitchOffConditions)
14   Вызывает SwitchOffCondition->SetMotionWarpingTarget(MotionWarpingTarget)
```

<a id="sym-82342"></a>

## UMotionWarpingSwitchOffCondition::Check

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 18 · function

```
bool UMotionWarpingSwitchOffCondition::Check() const
```

Возвращает результат OnCheck без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает OnCheck()
```

<a id="sym-82343"></a>

## UMotionWarpingSwitchOffCondition::GetTargetLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 23 · function

```
FVector UMotionWarpingSwitchOffCondition::GetTargetLocation() const
```

AST с фрагментами · строки 23–38

```
25 Если (bUseWarpTargetAsTargetLocation)
27   Если (MotionWarpingTarget)
29     Возвращает MotionWarpingTarget->GetLocation()
32   Вызывает UE_LOGF(LogMotionWarping, Warning, "Switch off condition is set to use warp target as target location, " "however warp target appears to be null. Make sure warp target is correctly passed, " "otherwise switch off condition will use target actor location.")
37 Возвращает TargetActor->GetActorLocation()
```

<a id="sym-82344"></a>

## UMotionWarpingSwitchOffCondition::GetTargetRotation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 40 · function

```
FRotator UMotionWarpingSwitchOffCondition::GetTargetRotation() const
```

AST с фрагментами · строки 40–55

```
42 Если (bUseWarpTargetAsTargetLocation)
44   Если (MotionWarpingTarget)
46     Возвращает MotionWarpingTarget->Rotator()
49   Вызывает UE_LOGF(LogMotionWarping, Warning, "Switch off condition is set to use warp target as target rotation, " "however warp target appears to be null. Make sure warp target is correctly passed, " "otherwise switch off condition will use target actor rotation.")
54 Возвращает TargetActor->GetActorRotation()
```

<a id="sym-82345"></a>

## UMotionWarpingSwitchOffCondition::SetWarpTargetForDestination

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 57 · function

```
void UMotionWarpingSwitchOffCondition::SetWarpTargetForDestination(const FMotionWarpingTarget * InMotionWarpingTarget)
```

Выполняет присваивание MotionWarpingTarget из InMotionWarpingTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в MotionWarpingTarget значение InMotionWarpingTarget
```

<a id="sym-82346"></a>

## UMotionWarpingSwitchOffCondition::IsConditionValid

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 62 · function

```
bool UMotionWarpingSwitchOffCondition::IsConditionValid() const
```

AST с фрагментами · строки 62–90

```
64 Если (!IsValid(OwnerActor))
67   Вызывает UE_LOGF(LogMotionWarping, Display, "%ls won't work due to invalid Owner Actor", *GetClass()->GetName())
68   Возвращает false
71 Если (bUseWarpTargetAsTargetLocation)
73   Если (!MotionWarpingTarget)
76     Вызывает UE_LOGF(LogMotionWarping, Display, "%ls is set to use Motion Warping Target as target location, but won't work due to null Motion Warping Target", *GetClass()->GetName())
77     Возвращает false
80   Возвращает true
83 Если (!IsValid(TargetActor))
85   Вызывает UE_LOGF(LogMotionWarping, Display, "%ls on actor %ls is set to use Actor as target location, but won't work due to invalid Target Actor", *GetClass()->GetName(), *OwnerActor->GetName())
86   Возвращает false
89 Возвращает true
```

<a id="sym-82347"></a>

## UMotionWarpingSwitchOffDistanceCondition::CreateSwitchOffDistanceCondition

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 92 · function

```
UMotionWarpingSwitchOffDistanceCondition * UMotionWarpingSwitchOffDistanceCondition::CreateSwitchOffDistanceCondition(AActor * InOwnerActor,ESwitchOffConditionEffect InEffect,ESwitchOffConditionDistanceOp InOperator,ESwitchOffConditionDistanceAxesType InAxesType,float InDistance,bool InbUseWarpTargetAsTargetLocation,AActor * InTargetActor)
```

AST · строки 92–104

```
94 Объявляет — UMotionWarpingSwitchOffDistanceCondition* SwitchOffDistanceCondition = NewObject<UMotionWarpingSwitchOffDistanceCondition>();
95 Записывает в SwitchOffDistanceCondition->OwnerActor значение InOwnerActor
96 Записывает в SwitchOffDistanceCondition->Effect значение InEffect
97 Записывает в SwitchOffDistanceCondition->Operator значение InOperator
98 Записывает в SwitchOffDistanceCondition->AxesType значение InAxesType
99 Записывает в SwitchOffDistanceCondition->Distance значение InDistance
100 Записывает в SwitchOffDistanceCondition->bUseWarpTargetAsTargetLocation значение InbUseWarpTargetAsTargetLocation
101 Записывает в SwitchOffDistanceCondition->TargetActor значение InTargetActor
103 Возвращает SwitchOffDistanceCondition
```

<a id="sym-82348"></a>

## UMotionWarpingSwitchOffDistanceCondition::OnCheck

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 106 · function

```
bool UMotionWarpingSwitchOffDistanceCondition::OnCheck() const
```

AST · строки 106–127

```
108 Выбор ветви — switch (AxesType)
110   Ветка ESwitchOffConditionDistanceAxesType::AllAxes
111     Возвращает Operator == ESwitchOffConditionDistanceOp::LessThan ? CalculateSqDistance() < FMath::Square(Distance) : CalculateSqDistance() > FMath::Square(Distance)
115   Ветка ESwitchOffConditionDistanceAxesType::IgnoreZAxis
116     Возвращает Operator == ESwitchOffConditionDistanceOp::LessThan ? CalculateSqDistance2D() < FMath::Square(Distance) : CalculateSqDistance2D() > FMath::Square(Distance)
120   Ветка ESwitchOffConditionDistanceAxesType::OnlyZAxis
121     Возвращает Operator == ESwitchOffConditionDistanceOp::LessThan ? CalculateZDistance() < Distance : CalculateZDistance() > Distance
126 Возвращает false
```

<a id="sym-82349"></a>

## UMotionWarpingSwitchOffDistanceCondition::CalculateSqDistance

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 129 · function

```
float UMotionWarpingSwitchOffDistanceCondition::CalculateSqDistance() const
```

AST · строки 129–132

```
131 Возвращает (OwnerActor->GetActorLocation() - GetTargetLocation()).SquaredLength()
```

<a id="sym-82350"></a>

## UMotionWarpingSwitchOffDistanceCondition::CalculateSqDistance2D

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 134 · function

```
float UMotionWarpingSwitchOffDistanceCondition::CalculateSqDistance2D() const
```

AST · строки 134–137

```
136 Возвращает (OwnerActor->GetActorLocation() - GetTargetLocation()).SizeSquared2D()
```

<a id="sym-82351"></a>

## UMotionWarpingSwitchOffDistanceCondition::CalculateZDistance

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 139 · function

```
float UMotionWarpingSwitchOffDistanceCondition::CalculateZDistance() const
```

AST · строки 139–142

```
141 Возвращает FMath::Abs(OwnerActor->GetActorLocation().Z - GetTargetLocation().Z)
```

<a id="sym-82352"></a>

## UMotionWarpingSwitchOffDistanceCondition::ExtraDebugInfo

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 144 · function

```
FString UMotionWarpingSwitchOffDistanceCondition::ExtraDebugInfo() const
```

AST · строки 144–168

```
146 Выбор ветви — switch (AxesType)
148   Ветка ESwitchOffConditionDistanceAxesType::AllAxes
149     Возвращает FString::Printf(TEXT("Distance: %f %c %f"), FMath::Sqrt(CalculateSqDistance()), (Operator == ESwitchOffConditionDistanceOp::GreaterThan ? '>' : '<'), Distance)
154   Ветка ESwitchOffConditionDistanceAxesType::IgnoreZAxis
155     Возвращает FString::Printf(TEXT("Distance2D: %f %c %f"), FMath::Sqrt(CalculateSqDistance2D()), (Operator == ESwitchOffConditionDistanceOp::GreaterThan ? '>' : '<'), Distance)
160   Ветка ESwitchOffConditionDistanceAxesType::OnlyZAxis
161     Возвращает FString::Printf(TEXT("Distance Z: %f %c %f"), CalculateZDistance(), (Operator == ESwitchOffConditionDistanceOp::GreaterThan ? '>' : '<'), Distance)
167 Возвращает FString()
```

<a id="sym-82353"></a>

## UMotionWarpingSwitchOffAngleToTargetCondition::CreateSwitchOffAngleToTargetCondition

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 170 · function

```
UMotionWarpingSwitchOffAngleToTargetCondition * UMotionWarpingSwitchOffAngleToTargetCondition::CreateSwitchOffAngleToTargetCondition(AActor * InOwnerActor,ESwitchOffConditionEffect InEffect,ESwitchOffConditionAngleOp InOperator,float InAngle,bool bInIgnoreZAxis,bool bInUseWarpTargetAsTargetLocation,AActor * InTargetActor)
```

AST · строки 170–181

```
172 Объявляет — UMotionWarpingSwitchOffAngleToTargetCondition* SwitchOffAngleToTargetCondition = NewObject<UMotionWarpingSwitchOffAngleToTargetCondition>();
173 Записывает в SwitchOffAngleToTargetCondition->OwnerActor значение InOwnerActor
174 Записывает в SwitchOffAngleToTargetCondition->Effect значение InEffect
175 Записывает в SwitchOffAngleToTargetCondition->Operator значение InOperator
176 Записывает в SwitchOffAngleToTargetCondition->Angle значение InAngle
177 Записывает в SwitchOffAngleToTargetCondition->bUseWarpTargetAsTargetLocation значение bInUseWarpTargetAsTargetLocation
178 Записывает в SwitchOffAngleToTargetCondition->TargetActor значение InTargetActor
180 Возвращает SwitchOffAngleToTargetCondition
```

<a id="sym-82354"></a>

## UMotionWarpingSwitchOffAngleToTargetCondition::OnCheck

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 183 · function

```
bool UMotionWarpingSwitchOffAngleToTargetCondition::OnCheck() const
```

AST · строки 183–191

```
185 Если (Operator == ESwitchOffConditionAngleOp::LessThan)
187   Возвращает CalculateAngleToTarget() < Angle
190 Возвращает CalculateAngleToTarget() > Angle
```

<a id="sym-82355"></a>

## UMotionWarpingSwitchOffAngleToTargetCondition::ExtraDebugInfo

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 193 · function

```
FString UMotionWarpingSwitchOffAngleToTargetCondition::ExtraDebugInfo() const
```

AST · строки 193–199

```
195 Возвращает FString::Printf(TEXT("Angle: %f %c %f"), CalculateAngleToTarget(), (Operator == ESwitchOffConditionAngleOp::GreaterThan ? '>' : '<'), Angle)
```

<a id="sym-82356"></a>

## UMotionWarpingSwitchOffAngleToTargetCondition::CalculateAngleToTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 201 · function

```
float UMotionWarpingSwitchOffAngleToTargetCondition::CalculateAngleToTarget() const
```

AST · строки 201–216

```
203 Объявляет — FVector OwnerForward = OwnerActor->GetActorForwardVector();
204 Объявляет — FVector OwnerToTarget = GetTargetLocation() - OwnerActor->GetActorLocation();
206 Если (bIgnoreZAxis)
208   Записывает в OwnerForward значение FVector(OwnerForward.X, OwnerForward.Y, 0)
209   Записывает в OwnerToTarget значение FVector(OwnerToTarget.X, OwnerToTarget.Y, 0)
210   Вызывает OwnerForward.Normalize()
213 Вызывает OwnerToTarget.Normalize()
215 Возвращает FMath::RadiansToDegrees(FMath::Acos(FVector::DotProduct(OwnerForward, OwnerToTarget)))
```

<a id="sym-82357"></a>

## UMotionWarpingSwitchOffCompositeCondition::SetOwnerActor

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 218 · function

```
void UMotionWarpingSwitchOffCompositeCondition::SetOwnerActor(const AActor * InOwnerActor)
```

AST · строки 218–224

```
220 Вызывает Super::SetOwnerActor(InOwnerActor)
222 Вызывает SwitchOffConditionA->SetOwnerActor(InOwnerActor)
223 Вызывает SwitchOffConditionB->SetOwnerActor(InOwnerActor)
```

<a id="sym-82358"></a>

## UMotionWarpingSwitchOffCompositeCondition::SetTargetActor

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 226 · function

```
void UMotionWarpingSwitchOffCompositeCondition::SetTargetActor(const AActor * InTargetActor)
```

AST · строки 226–232

```
228 Вызывает Super::SetTargetActor(InTargetActor)
230 Вызывает SwitchOffConditionA->SetTargetActor(InTargetActor)
231 Вызывает SwitchOffConditionB->SetTargetActor(InTargetActor)
```

<a id="sym-82359"></a>

## UMotionWarpingSwitchOffCompositeCondition::SetMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 234 · function

```
void UMotionWarpingSwitchOffCompositeCondition::SetMotionWarpingTarget(const FMotionWarpingTarget * InMotionWarpingTarget)
```

AST · строки 234–240

```
236 Вызывает Super::SetMotionWarpingTarget(InMotionWarpingTarget)
238 Вызывает SwitchOffConditionA->SetMotionWarpingTarget(InMotionWarpingTarget)
239 Вызывает SwitchOffConditionB->SetMotionWarpingTarget(InMotionWarpingTarget)
```

<a id="sym-82360"></a>

## UMotionWarpingSwitchOffCompositeCondition::SetWarpTargetForDestination

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 242 · function

```
void UMotionWarpingSwitchOffCompositeCondition::SetWarpTargetForDestination(const FMotionWarpingTarget * InMotionWarpingTarget)
```

AST · строки 242–252

```
244 Вызывает Super::SetWarpTargetForDestination(InMotionWarpingTarget)
246 Если (ensureMsgf(IsValid(SwitchOffConditionA), TEXT("Switch off condition A not setup in composite switch off condition on actor %s"), *OwnerActor->GetName()) && ensureMsgf(IsValid(SwitchOffConditionB), TEXT("Switch off condition B not setup in composite switch off condition on actor %s"), *OwnerActor->GetName()))
249   Вызывает SwitchOffConditionA->SetWarpTargetForDestination(InMotionWarpingTarget)
250   Вызывает SwitchOffConditionB->SetWarpTargetForDestination(InMotionWarpingTarget)
```

<a id="sym-82361"></a>

## UMotionWarpingSwitchOffCompositeCondition::OnCheck

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 254 · function

```
bool UMotionWarpingSwitchOffCompositeCondition::OnCheck() const
```

AST · строки 254–267

```
256 Если (ensureMsgf(IsValid(SwitchOffConditionA), TEXT("Switch off condition A not setup in composite switch off condition on actor %s"), *OwnerActor->GetName()) && ensureMsgf(IsValid(SwitchOffConditionB), TEXT("Switch off condition B not setup in composite switch off condition on actor %s"), *OwnerActor->GetName()))
259   Если (LogicOperator == ESwitchOffConditionCompositeOp::Or)
261     Возвращает SwitchOffConditionA->Check() || SwitchOffConditionB->Check()
263   Возвращает SwitchOffConditionA->Check() && SwitchOffConditionB->Check()
266 Возвращает false
```

<a id="sym-82362"></a>

## UMotionWarpingSwitchOffCompositeCondition::ExtraDebugInfo

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 269 · function

```
FString UMotionWarpingSwitchOffCompositeCondition::ExtraDebugInfo() const
```

AST · строки 269–275

```
271 Возвращает FString::Printf(TEXT("%s %s %s"), *SwitchOffConditionA->ExtraDebugInfo(), *(LogicOperator == ESwitchOffConditionCompositeOp::Or ? FString("OR") : FString("AND")), *SwitchOffConditionB->ExtraDebugInfo())
```

<a id="sym-82363"></a>

## UMotionWarpingSwitchOffCompositeCondition::IsConditionValid

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 277 · function

```
bool UMotionWarpingSwitchOffCompositeCondition::IsConditionValid() const
```

AST · строки 277–281

```
279 Возвращает IsValid(SwitchOffConditionA) && IsValid(SwitchOffConditionB) && SwitchOffConditionA->IsConditionValid() && SwitchOffConditionB->IsConditionValid()
```

<a id="sym-82364"></a>

## UMotionWarpingSwitchOffCompositeCondition::CreateSwitchOffCompositeCondition

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 283 · function

```
UMotionWarpingSwitchOffCompositeCondition * UMotionWarpingSwitchOffCompositeCondition::CreateSwitchOffCompositeCondition(AActor * InOwnerActor,ESwitchOffConditionEffect InEffect,UMotionWarpingSwitchOffCondition * InSwitchOffConditionA,ESwitchOffConditionCompositeOp InLogicOperator,UMotionWarpingSwitchOffCondition * InSwitchOffConditionB,bool bInUseWarpTargetAsTargetLocation,AActor * InTargetActor)
```

AST · строки 283–295

```
285 Объявляет — UMotionWarpingSwitchOffCompositeCondition* SwitchOffCompositeCondition = NewObject<UMotionWarpingSwitchOffCompositeCondition>();
286 Записывает в SwitchOffCompositeCondition->OwnerActor значение InOwnerActor
287 Записывает в SwitchOffCompositeCondition->Effect значение InEffect
288 Записывает в SwitchOffCompositeCondition->SwitchOffConditionA значение InSwitchOffConditionA
289 Записывает в SwitchOffCompositeCondition->LogicOperator значение InLogicOperator
290 Записывает в SwitchOffCompositeCondition->SwitchOffConditionB значение InSwitchOffConditionB
291 Записывает в SwitchOffCompositeCondition->bUseWarpTargetAsTargetLocation значение bInUseWarpTargetAsTargetLocation
292 Записывает в SwitchOffCompositeCondition->TargetActor значение InTargetActor
294 Возвращает SwitchOffCompositeCondition
```

<a id="sym-82365"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::OnCheck

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 297 · function

```
bool UMotionWarpingSwitchOffBlueprintableCondition::OnCheck() const
```

AST · строки 297–300

```
299 Возвращает BP_Check(OwnerActor, TargetActor, GetTargetLocation(), bUseWarpTargetAsTargetLocation)
```

<a id="sym-82366"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::ExtraDebugInfo

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 302 · function

```
FString UMotionWarpingSwitchOffBlueprintableCondition::ExtraDebugInfo() const
```

AST · строки 302–305

```
304 Возвращает BP_ExtraDebugInfo(OwnerActor, TargetActor, GetTargetLocation(), bUseWarpTargetAsTargetLocation)
```

<a id="sym-82367"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::CreateSwitchOffBlueprintableCondition

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 307 · function

```
UMotionWarpingSwitchOffBlueprintableCondition * UMotionWarpingSwitchOffBlueprintableCondition::CreateSwitchOffBlueprintableCondition(AActor * InOwnerActor,ESwitchOffConditionEffect InEffect,TSubclassOf<UMotionWarpingSwitchOffBlueprintableCondition> InBlueprintableCondition,bool bInUseWarpTargetAsTargetLocation,AActor * InTargetActor)
```

AST · строки 307–316

```
309 Объявляет — UMotionWarpingSwitchOffBlueprintableCondition* SwitchOffBlueprintableCondition = NewObject<UMotionWarpingSwitchOffBlueprintableCondition>(GetTransientPackage(), InBlueprintableCondition);
310 Записывает в SwitchOffBlueprintableCondition->OwnerActor значение InOwnerActor
311 Записывает в SwitchOffBlueprintableCondition->Effect значение InEffect
312 Записывает в SwitchOffBlueprintableCondition->bUseWarpTargetAsTargetLocation значение bInUseWarpTargetAsTargetLocation
313 Записывает в SwitchOffBlueprintableCondition->TargetActor значение InTargetActor
315 Возвращает SwitchOffBlueprintableCondition
```

<a id="sym-82368"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::GetWorld

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 318 · function

```
UWorld * UMotionWarpingSwitchOffBlueprintableCondition::GetWorld() const
```

AST · строки 318–326

```
320 Если (IsValid(OwnerActor))
322   Возвращает OwnerActor->GetWorld()
325 Возвращает nullptr
```

<a id="sym-82369"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::BP_ExtraDebugInfo_Implementation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 328 · function

```
FString UMotionWarpingSwitchOffBlueprintableCondition::BP_ExtraDebugInfo_Implementation(const AActor * InOwnerActor,const AActor * InTargetActor,FVector InTargetLocation,bool bInUseWarpTargetAsTargetLocation) const
```

Возвращает результат FString с аргументами "No extra debug info. Override BP_ExtraDebugInfo to add it.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает FString("No extra debug info. Override BP_ExtraDebugInfo to add it.")
```

<a id="sym-82370"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::BP_Check_Implementation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/MotionWarpingSwitchOffCondition.cpp, строка 333 · function

```
bool UMotionWarpingSwitchOffBlueprintableCondition::BP_Check_Implementation(const AActor * InOwnerActor,const AActor * InTargetActor,FVector InTargetLocation,bool bInUseWarpTargetAsTargetLocation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 333–336

```
335 Возвращает false
```

<a id="sym-82371"></a>

## FMotionWarpingTarget::FMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 29 · function

```
FMotionWarpingTarget::FMotionWarpingTarget(const FName & InName,const USceneComponent * InComp,FName InBoneName,bool bInFollowComponent,EWarpTargetLocationOffsetDirection InLocationOffsetDirection,const AActor * InAvatarActor,const FVector & InLocOffset,const FRotator & InRotOffset)
```

AST · строки 29–58

```
31 Если (ensure(InComp))
33   Записывает в Name значение InName
34   Записывает в Component значение InComp
35   Записывает в BoneName значение InBoneName
36   Записывает в bFollowComponent значение bInFollowComponent
37   Записывает в LocationOffset значение InLocOffset
38   Записывает в RotationOffset значение InRotOffset
39   Записывает в AvatarActor значение InAvatarActor
40   Записывает в LocationOffsetDirection значение InLocationOffsetDirection
42   Объявляет — FTransform Transform = FTransform::Identity;
43   Если (BoneName != NAME_None)
45     Записывает в Transform значение FMotionWarpingTarget::GetTargetTransformFromComponent(InComp, InBoneName)
47   Иначе
49     Записывает в Transform значение InComp->GetComponentTransform()
52   Вызывает CacheOffset(Transform)
53   Вызывает RecalculateOffset(Transform)
55   Записывает в Location значение Transform.GetLocation()
56   Записывает в Rotation значение Transform.Rotator()
```

<a id="sym-82372"></a>

## FMotionWarpingTarget::FMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 60 · function

```
FMotionWarpingTarget::FMotionWarpingTarget(const FName & InName,const USceneComponent * InComp,FName InBoneName,bool bInFollowComponent,const FVector & InLocOffset,const FRotator & InRotOffset)
```

AST · строки 60–63

```
61 Инициализирует — : FMotionWarpingTarget(InName, InComp, InBoneName, bInFollowComponent, EWarpTargetLocationOffsetDirection::TargetsForwardVector, nullptr, InLocOffset, InRotOffset)
62 Пустое тело функции.
```

<a id="sym-82373"></a>

## FMotionWarpingTarget::GetTargetTransformFromComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 65 · function

```
FTransform FMotionWarpingTarget::GetTargetTransformFromComponent(const USceneComponent * Comp,const FName & BoneName)
```

AST · строки 65–82

```
67 Если (Comp == nullptr)
69   Вызывает UE_LOGF(LogMotionWarping, Warning, "FMotionWarpingTarget::GetTargetTransformFromComponent: Invalid Component")
70   Возвращает FTransform::Identity
73 Если (Comp->DoesSocketExist(BoneName) == false)
75   Вызывает UE_LOGF(LogMotionWarping, Warning, "FMotionWarpingTarget::GetTargetTransformFromComponent: Invalid Bone or Socket. Comp: %ls Owner: %ls BoneName: %ls", *GetNameSafe(Comp), *GetNameSafe(Comp->GetOwner()), *BoneName.ToString())
78   Возвращает Comp->GetComponentTransform()
81 Возвращает Comp->GetSocketTransform(BoneName)
```

<a id="sym-82374"></a>

## URootMotionModifier_Warp::Serialize

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 84 · function

```
void URootMotionModifier_Warp::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 84–122

```
87 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
88 Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
89 Если (Ar.IsLoading())
91   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
95     Записывает в AddTranslationEasingFunc значение EAlphaBlendOption::Linear
100 Вызывает Super::Serialize(Ar)
102 Если (Ar.IsLoading())
104   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (CustomVersion < FFortniteMainBranchObjectVersion::RootMotionModifierRotationOffset)
107   Если (RotationType == EMotionWarpRotationType::OppositeDefault)
109     Записывает в RotationType значение EMotionWarpRotationType::Default
110     Обновляет AdditionalRotationOffset.Yaw операцией += с 180.0f
111     Вызывает AdditionalRotationOffset.Normalize()
113   Иначе
113     Если ( RotationType == EMotionWarpRotationType::OppositeFacing )
115       Записывает в RotationType значение EMotionWarpRotationType::Facing
116       Обновляет AdditionalRotationOffset.Yaw операцией += с 180.0f
117       Вызывает AdditionalRotationOffset.Normalize()
120   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-82375"></a>

## FMotionWarpingTarget::GetTargetTrasform

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 124 · function

```
FTransform FMotionWarpingTarget::GetTargetTrasform() const
```

AST · строки 124–143

```
126 Если (Component.IsValid() && bFollowComponent)
128   Объявляет — FTransform Transform = FTransform::Identity;
129   Если (BoneName != NAME_None)
131     Записывает в Transform значение FMotionWarpingTarget::GetTargetTransformFromComponent(Component.Get(), BoneName)
133   Иначе
135     Записывает в Transform значение Component->GetComponentTransform()
138   Вызывает RecalculateOffset(Transform)
139   Возвращает FTransform(Transform.GetRotation(), Transform.GetLocation())
142 Возвращает FTransform(Rotation, Location)
```

<a id="sym-82376"></a>

## FMotionWarpingTarget::CacheOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 146 · function

```
void FMotionWarpingTarget::CacheOffset(const FTransform & InTransform)
```

AST с фрагментами · строки 146–174

```
149 Записывает в bCacheForwardOffset значение LocationOffsetDirection == EWarpTargetLocationOffsetDirection::VectorFromTargetToOwner && LocationOffset.X > SMALL_NUMBER && (LocationOffset.Y > SMALL_NUMBER || LocationOffset.Z > SMALL_NUMBER)
154 Если (LocationOffsetDirection == EWarpTargetLocationOffsetDirection::VectorFromTargetToOwner)
156   Если (AvatarActor.IsValid())
158     Объявляет — const FVector ContextVector = (AvatarActor->GetActorLocation() - InTransform.GetLocation()).GetSafeNormal();
159     Объявляет — const FVector RightVector = -FVector::CrossProduct(ContextVector, FVector::UpVector);
161     Если (bCacheForwardOffset)
163       Записывает в CachedForwardOffset значение (ContextVector * LocationOffset.X)
166     Записывает в CachedRightOffset значение RightVector * LocationOffset.Y
167     Записывает в CachedUpOffset значение -FVector::CrossProduct(RightVector, ContextVector) * LocationOffset.Z
169   Иначе
171     Вызывает UE_LOGF(LogMotionWarping, Warning, "Motion warping offset is set to VectorFromTargetToOwner but avator actor is invalid")
```

<a id="sym-82377"></a>

## FMotionWarpingTarget::RecalculateOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 176 · function

```
void FMotionWarpingTarget::RecalculateOffset(FTransform & InTransform) const
```

AST с фрагментами · строки 176–216

```
178 Объявляет — FVector Offset = FVector::ZeroVector;
180 Выбор ветви — switch (LocationOffsetDirection)
182   Ветка EWarpTargetLocationOffsetDirection::TargetsForwardVector
183     Записывает в Offset значение LocationOffset
184     Выходит из ближайшего цикла или switch — break;
186   Ветка EWarpTargetLocationOffsetDirection::VectorFromTargetToOwner
187     Если (AvatarActor.IsValid())
189       Если (bCacheForwardOffset)
191         Записывает в Offset значение Component->GetComponentTransform().Inverse().TransformVector(CachedForwardOffset + CachedUpOffset + CachedRightOffset)
193       Иначе
195         Объявляет — const FVector ContextVector = (AvatarActor->GetActorLocation() - InTransform.GetLocation()).GetSafeNormal();
196         Объявляет — const FVector ForwardOffset = (ContextVector * LocationOffset.X);
198         Записывает в Offset значение Component->GetComponentTransform().Inverse().TransformVector(ForwardOffset + CachedUpOffset + CachedRightOffset)
201     Иначе
203       Вызывает UE_LOGF(LogMotionWarping, Warning, "Motion warping offset is set to VectorFromOwnerToTarget but avator actor is invalid")
205     Выходит из ближайшего цикла или switch — break;
207   Ветка EWarpTargetLocationOffsetDirection::WorldSpace
208     Записывает в Offset значение Component->GetComponentTransform().Inverse().TransformVector(LocationOffset)
209     Выходит из ближайшего цикла или switch — break;
211   Ветка default
212     Вызывает checkNoEntry()
215 Записывает в InTransform значение FTransform(RotationOffset, Offset) * InTransform
```

<a id="sym-82378"></a>

## URootMotionModifier::URootMotionModifier

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 221 · function

```
URootMotionModifier::URootMotionModifier(const FObjectInitializer & ObjectInitializer)
```

AST · строки 221–224

```
222 Инициализирует — : Super(ObjectInitializer)
223 Пустое тело функции.
```

<a id="sym-82379"></a>

## URootMotionModifier::GetOwnerComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 226 · function

```
UMotionWarpingComponent * URootMotionModifier::GetOwnerComponent() const
```

AST · строки 226–229

```
228 Возвращает Cast<UMotionWarpingComponent>(GetOuter())
```

<a id="sym-82380"></a>

## URootMotionModifier::GetOwnerAdapter

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 231 · function

```
UMotionWarpingBaseAdapter * URootMotionModifier::GetOwnerAdapter() const
```

AST · строки 231–235

```
233 Объявляет — UMotionWarpingComponent* OwnerComp = GetOwnerComponent();
234 Возвращает OwnerComp ? OwnerComp->GetOwnerAdapter() : nullptr
```

<a id="sym-82381"></a>

## URootMotionModifier::GetActorOwner

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 237 · function

```
AActor * URootMotionModifier::GetActorOwner() const
```

AST · строки 237–245

```
239 Если (UMotionWarpingBaseAdapter* OwnerAdapter = GetOwnerAdapter())
241   Возвращает OwnerAdapter->GetActor()
244 Возвращает nullptr
```

<a id="sym-82382"></a>

## URootMotionModifier::GetSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 247 · function

```
TSharedPtr<FRootMotionModifierSwapState> URootMotionModifier::GetSwapState() const
```

AST · строки 247–252

```
249 Объявляет — TSharedPtr<FRootMotionModifierSwapState> Result = MakeShared<FRootMotionModifierSwapState>();
250 Вызывает PopulateSwapState(Result)
251 Возвращает Result
```

<a id="sym-82383"></a>

## URootMotionModifier::PopulateSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 254 · function

```
void URootMotionModifier::PopulateSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState) const
```

AST · строки 254–266

```
256 Записывает в InSwapState->StartTime значение StartTime
257 Записывает в InSwapState->EndTime значение EndTime
258 Записывает в InSwapState->PreviousPosition значение PreviousPosition
259 Записывает в InSwapState->CurrentPosition значение CurrentPosition
260 Записывает в InSwapState->Weight значение Weight
261 Записывает в InSwapState->PlayRate значение PlayRate
262 Записывает в InSwapState->StartTransform значение StartTransform
263 Записывает в InSwapState->ActualStartTime значение ActualStartTime
264 Записывает в InSwapState->TotalRootMotionWithinWindow значение TotalRootMotionWithinWindow
265 Записывает в InSwapState->State значение State
```

<a id="sym-82384"></a>

## URootMotionModifier::RestoreFromSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 268 · function

```
void URootMotionModifier::RestoreFromSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState)
```

AST · строки 268–280

```
270 Записывает в StartTime значение InSwapState->StartTime
271 Записывает в EndTime значение InSwapState->EndTime
272 Записывает в PreviousPosition значение InSwapState->PreviousPosition
273 Записывает в CurrentPosition значение InSwapState->CurrentPosition
274 Записывает в Weight значение InSwapState->Weight
275 Записывает в PlayRate значение InSwapState->PlayRate
276 Записывает в StartTransform значение InSwapState->StartTransform
277 Записывает в ActualStartTime значение InSwapState->ActualStartTime
278 Записывает в TotalRootMotionWithinWindow значение InSwapState->TotalRootMotionWithinWindow
279 Записывает в State значение InSwapState->State
```

<a id="sym-82385"></a>

## URootMotionModifier::Update

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 282 · function

```
void URootMotionModifier::Update(const FMotionWarpingUpdateContext & Context)
```

AST · строки 282–344

```
284 Объявляет — const AActor* ActorOwner = GetActorOwner();
287 Если (!Context.Animation.IsValid() || Context.Animation.Get() != Animation)
289   Вызывает UE_LOGF(LogMotionWarping, Verbose, "MotionWarping: Marking RootMotionModifier for removal. Reason: Animation is not valid. Char: %ls Current Animation: %ls. Window: Animation: %ls [%f %f] [%f %f]", *GetNameSafe(ActorOwner), *GetNameSafe(Context.Animation.Get()), *GetNameSafe(Animation.Get()), StartTime, EndTime, PreviousPosition, CurrentPosition)
292   Вызывает SetState(ERootMotionModifierState::MarkedForRemoval)
293   Завершает вызов без значения
297 Записывает в PreviousPosition значение Context.PreviousPosition
298 Записывает в CurrentPosition значение Context.CurrentPosition
299 Записывает в Weight значение Context.Weight
300 Записывает в PlayRate значение Context.PlayRate
303 Если (PreviousPosition >= EndTime)
305   Вызывает UE_LOGF(LogMotionWarping, Verbose, "MotionWarping: Marking RootMotionModifier for removal. Reason: Window has ended. Char: %ls Animation: %ls [%f %f] [%f %f]", *GetNameSafe(ActorOwner), *GetNameSafe(Animation.Get()), StartTime, EndTime, PreviousPosition, CurrentPosition)
308   Вызывает SetState(ERootMotionModifierState::MarkedForRemoval)
309   Завершает вызов без значения
313 Если (State == ERootMotionModifierState::Active && PreviousPosition < EndTime && (CurrentPosition > EndTime || CurrentPosition < StartTime))
315   Объявляет — const float ExpectedDelta = Context.DeltaSeconds * Context.PlayRate;
316   Объявляет — const float ActualDelta = CurrentPosition - PreviousPosition;
317   Если (!FMath::IsNearlyZero(FMath::Abs(ActualDelta - ExpectedDelta), KINDA_SMALL_NUMBER))
319     Вызывает UE_LOGF(LogMotionWarping, Verbose, "MotionWarping: Marking RootMotionModifier for removal. Reason: CurrentPosition manually changed. PrevPos: %f CurrPos: %f DeltaTime: %f ExpectedDelta: %f ActualDelta: %f", PreviousPosition, CurrentPosition, Context.DeltaSeconds, ExpectedDelta, ActualDelta)
322     Вызывает SetState(ERootMotionModifierState::MarkedForRemoval)
323     Завершает вызов без значения
328 Если (PreviousPosition >= StartTime && PreviousPosition < EndTime)
331   Если (GetState() == ERootMotionModifierState::Waiting)
333     Вызывает SetState(ERootMotionModifierState::Active)
337 Если (State == ERootMotionModifierState::Active)
339   Если (UMotionWarpingComponent* OwnerComp = GetOwnerComponent())
341     Вызывает OnUpdateDelegate.ExecuteIfBound(OwnerComp, this)
```

<a id="sym-82386"></a>

## URootMotionModifier::SetState

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 346 · function

```
void URootMotionModifier::SetState(ERootMotionModifierState NewState)
```

AST · строки 346–356

```
348 Если (State != NewState)
350   Объявляет — ERootMotionModifierState LastState = State;
352   Записывает в State значение NewState
354   Вызывает OnStateChanged(LastState)
```

<a id="sym-82387"></a>

## URootMotionModifier::OnStateChanged

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 358 · function

```
void URootMotionModifier::OnStateChanged(ERootMotionModifierState LastState)
```

AST · строки 358–384

```
360 Если (UMotionWarpingComponent* OwnerComp = GetOwnerComponent())
362   Если (LastState != ERootMotionModifierState::Active && State == ERootMotionModifierState::Active)
364     Объявляет — const UMotionWarpingBaseAdapter* OwnerAdapter = GetOwnerAdapter();
366     Вызывает checkf(OwnerAdapter, TEXT("Root motion modifiers expect an owner and adapter"))
368     Объявляет — const FVector CurrentLocation = OwnerAdapter->GetVisualRootLocation();
369     Объявляет — const FQuat CurrentRotation = OwnerAdapter->GetCurrentRotation();
371     Записывает в ActualStartTime значение PreviousPosition
373     Записывает в StartTransform значение FTransform(CurrentRotation, CurrentLocation)
375     Записывает в TotalRootMotionWithinWindow значение UMotionWarpingUtilities::ExtractRootMotionFromAnimation(Animation.Get(), StartTime, EndTime)
377     Вызывает OnActivateDelegate.ExecuteIfBound(OwnerComp, this)
379   Иначе
379     Если (LastState == ERootMotionModifierState::Active && (State == ERootMotionModifierState::Disabled || State == ERootMotionModifierState::MarkedForRemoval))
381       Вызывает OnDeactivateDelegate.ExecuteIfBound(OwnerComp, this)
```

<a id="sym-82388"></a>

## URootMotionModifier_Warp::URootMotionModifier_Warp

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 386 · function

```
URootMotionModifier_Warp::URootMotionModifier_Warp(const FObjectInitializer & ObjectInitializer)
```

AST · строки 386–389

```
387 Инициализирует — : Super(ObjectInitializer)
388 Пустое тело функции.
```

<a id="sym-82389"></a>

## URootMotionModifier_Warp::Update

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 391 · function

```
void URootMotionModifier_Warp::Update(const FMotionWarpingUpdateContext & Context)
```

AST · строки 391–465

```
394 Вызывает Super::Update(Context)
397 Объявляет — const UMotionWarpingComponent* OwnerComp = GetOwnerComponent();
398 Если (OwnerComp && GetState() == ERootMotionModifierState::Active)
400   Объявляет — const FMotionWarpingTarget* WarpTargetPtr = OwnerComp->FindWarpTarget(WarpTargetName);
403   Если (WarpTargetPtr == nullptr)
405     Вызывает UE_LOGF(LogMotionWarping, Verbose, "MotionWarping: Marking RootMotionModifier as Disabled. Reason: Invalid Warp Target (%ls). Char: %ls Animation: %ls [%f %f] [%f %f]", *WarpTargetName.ToString(), *GetNameSafe(OwnerComp->GetOwner()), *GetNameSafe(Animation.Get()), StartTime, EndTime, PreviousPosition, CurrentPosition)
408     Вызывает SetState(ERootMotionModifierState::Disabled)
409     Завершает вызов без значения
412   Записывает в bRootMotionPaused значение WarpTargetPtr->bRootMotionPaused
413   Записывает в bWarpingPaused значение WarpTargetPtr->bWarpingPaused
416   Объявляет — FTransform WarpPointTransformGame = WarpTargetPtr->GetTargetTrasform();
419   Записывает в RotationOffset значение WarpTargetPtr->RotationOffset.Quaternion()
422   Объявляет — FTransform TargetTransform = WarpPointTransformGame;
426   Если (WarpPointAnimProvider != EWarpPointAnimProvider::None)
428     Если (!CachedOffsetFromWarpPoint.IsSet())
430       Если (const UMotionWarpingBaseAdapter* OwnerAdapter = GetOwnerAdapter())
432         Если (WarpPointAnimProvider == EWarpPointAnimProvider::Static)
434           Записывает в CachedOffsetFromWarpPoint значение UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime(*OwnerAdapter, GetAnimation(), EndTime, WarpPointAnimTransform)
436         Иначе
436           Если (WarpPointAnimProvider == EWarpPointAnimProvider::Bone)
438             Записывает в CachedOffsetFromWarpPoint значение UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime(*OwnerAdapter, GetAnimation(), EndTime, WarpPointAnimBoneName)
442         Если (FMotionWarpingRuntimeCVars::bUseMeshScale && CachedOffsetFromWarpPoint.IsSet())
444           Если (const USkeletalMeshComponent* Mesh = OwnerAdapter->GetMesh())
446             Вызывает CachedOffsetFromWarpPoint.GetValue().ScaleTranslation(Mesh->GetComponentTransform().GetScale3D())
453     Записывает в TargetTransform значение CachedOffsetFromWarpPoint.GetValue() * WarpPointTransformGame
456   Обновляет CachedTargetTransform операцией *= с RootMotionRemainingAfterNotify.Inverse()
458   Если (!CachedTargetTransform.Equals(TargetTransform))
460     Записывает в CachedTargetTransform значение TargetTransform
462     Вызывает OnTargetTransformChanged()
```

<a id="sym-82390"></a>

## URootMotionModifier_Warp::OnTargetTransformChanged

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 467 · function

```
void URootMotionModifier_Warp::OnTargetTransformChanged()
```

AST · строки 467–477

```
469 Если (const UMotionWarpingBaseAdapter* WarpingAdapter = GetOwnerAdapter())
471   Записывает в ActualStartTime значение PreviousPosition
473   Объявляет — const FQuat CurrentRotation = WarpingAdapter->GetCurrentRotation();
474   Объявляет — const FVector CurrentLocation = WarpingAdapter->GetVisualRootLocation();
475   Записывает в StartTransform значение FTransform(CurrentRotation, CurrentLocation)
```

<a id="sym-82391"></a>

## URootMotionModifier_Warp::OnStateChanged

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 479 · function

```
void URootMotionModifier_Warp::OnStateChanged(ERootMotionModifierState LastState)
```

AST · строки 479–487

```
481 Вызывает Super::OnStateChanged(LastState)
483 Если (bSubtractRemainingRootMotion)
485   Записывает в RootMotionRemainingAfterNotify значение UMotionWarpingUtilities::ExtractRootMotionFromAnimation(Animation.Get(), EndTime, Animation.Get()->GetPlayLength())
```

<a id="sym-82392"></a>

## URootMotionModifier_Warp::GetSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 490 · function

```
TSharedPtr<FRootMotionModifierSwapState> URootMotionModifier_Warp::GetSwapState() const
```

AST · строки 490–495

```
492 Объявляет — TSharedPtr<FRootMotionModifierSwapState> Result = MakeShared<FRootMotionModifier_WarpSwapState>();
493 Вызывает PopulateSwapState(Result)
494 Возвращает Result
```

<a id="sym-82393"></a>

## URootMotionModifier_Warp::PopulateSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 497 · function

```
void URootMotionModifier_Warp::PopulateSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState) const
```

AST · строки 497–510

```
499 Вызывает Super::PopulateSwapState(InSwapState)
501 Объявляет — TSharedPtr<FRootMotionModifier_WarpSwapState> WarpSwapState = StaticCastSharedPtr<FRootMotionModifier_WarpSwapState>(InSwapState);
503 Записывает в WarpSwapState->AdditionalRotationOffset значение AdditionalRotationOffset
504 Записывает в WarpSwapState->CachedTargetTransform значение CachedTargetTransform
505 Записывает в WarpSwapState->RootMotionRemainingAfterNotify значение RootMotionRemainingAfterNotify
506 Записывает в WarpSwapState->CachedOffsetFromWarpPoint значение CachedOffsetFromWarpPoint
507 Записывает в WarpSwapState->RotationOffset значение RotationOffset
508 Записывает в WarpSwapState->bWarpingPaused значение bWarpingPaused
509 Записывает в WarpSwapState->bRootMotionPaused значение bRootMotionPaused
```

<a id="sym-82394"></a>

## URootMotionModifier_Warp::RestoreFromSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 512 · function

```
void URootMotionModifier_Warp::RestoreFromSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState)
```

AST · строки 512–525

```
514 Вызывает Super::RestoreFromSwapState(InSwapState)
516 Объявляет — TSharedPtr<FRootMotionModifier_WarpSwapState> WarpSwapState = StaticCastSharedPtr<FRootMotionModifier_WarpSwapState>(InSwapState);
518 Записывает в AdditionalRotationOffset значение WarpSwapState->AdditionalRotationOffset
519 Записывает в CachedTargetTransform значение WarpSwapState->CachedTargetTransform
520 Записывает в RootMotionRemainingAfterNotify значение WarpSwapState->RootMotionRemainingAfterNotify
521 Записывает в CachedOffsetFromWarpPoint значение WarpSwapState->CachedOffsetFromWarpPoint
522 Записывает в RotationOffset значение WarpSwapState->RotationOffset
523 Записывает в bWarpingPaused значение WarpSwapState->bWarpingPaused
524 Записывает в bRootMotionPaused значение WarpSwapState->bRootMotionPaused
```

<a id="sym-82395"></a>

## URootMotionModifier_Warp::GetTargetRotation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 527 · function

```
FQuat URootMotionModifier_Warp::GetTargetRotation() const
```

AST · строки 527–548

```
529 Выбор ветви — switch (RotationType)
531   Ветка EMotionWarpRotationType::Default
532     Возвращает FQuat::MakeFromRotator(AdditionalRotationOffset) * CachedTargetTransform.GetRotation()
534   Ветка EMotionWarpRotationType::Facing
535     Если (const AActor* ActorOwner = GetActorOwner())
537       Объявляет — const FTransform& ActorTransform = ActorOwner->GetActorTransform();
538       Объявляет — const FVector ToSyncPoint = (CachedTargetTransform.GetLocation() - ActorTransform.GetLocation()).GetSafeNormal2D();
539       Возвращает FQuat::MakeFromRotator(AdditionalRotationOffset) * FRotationMatrix::MakeFromXZ(ToSyncPoint, FVector::UpVector).ToQuat()
541     Выходит из ближайшего цикла или switch — break;
543   Ветка default
544     Вызывает checkNoEntry()
547 Возвращает FQuat::Identity
```

<a id="sym-82396"></a>

## URootMotionModifier_Warp::WarpRotation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 550 · function

```
FQuat URootMotionModifier_Warp::WarpRotation(const FTransform & RootMotionDelta,const FTransform & RootMotionTotal,float DeltaSeconds)
```

AST · строки 550–622

```
552 Если (bRootMotionPaused)
554   Возвращает FQuat::Identity
557 Если (bWarpingPaused)
559   Возвращает RootMotionDelta.GetRotation()
562 Объявляет — FQuat CurrentRotation;
563 Объявляет — FQuat TargetRotation;
565 Если (const UMotionWarpingBaseAdapter* WarpingAdapter = GetOwnerAdapter())
567   Записывает в CurrentRotation значение WarpingAdapter->GetCurrentRotation() * WarpingAdapter->GetBaseVisualRotationOffset()
568   Записывает в TargetRotation значение CurrentRotation.Inverse() * (GetTargetRotation() * WarpingAdapter->GetBaseVisualRotationOffset() * RootMotionRemainingAfterNotify.GetRotation().Inverse())
570 Иначе
573   Возвращает FQuat::Identity
576 Объявляет — const FQuat TotalRootMotionRotation = RootMotionTotal.GetRotation();
578 Если (RotationMethod == EMotionWarpRotationMethod::Scale)
580   Объявляет — FRotator TotalRotator(TotalRootMotionRotation);
581   Объявляет — FRotator TargetRotator(TargetRotation);
582   Объявляет — const double YawDiff = FMath::FindDeltaAngleDegrees(TotalRotator.Yaw, TargetRotator.Yaw);
583   Объявляет — const double PitchDiff = FMath::FindDeltaAngleDegrees(TotalRotator.Pitch, TargetRotator.Pitch);
586   Объявляет — const double YawScale = FMath::IsNearlyZero(TotalRotator.Yaw) ? 0.0 : (TotalRotator.Yaw + YawDiff) / TotalRotator.Yaw;
587   Объявляет — const double PitchScale = FMath::IsNearlyZero(TotalRotator.Pitch) ? 0.0 : (TotalRotator.Pitch + PitchDiff) / TotalRotator.Pitch;
588   Объявляет — const float MaxRotation = WarpMaxRotationRate * DeltaSeconds;
589   Объявляет — FRotator ScaledDeltaRotation(RootMotionDelta.GetRotation());
590   Записывает в ScaledDeltaRotation.Yaw значение FMath::Clamp(ScaledDeltaRotation.Yaw * YawScale, -MaxRotation, MaxRotation)
591   Записывает в ScaledDeltaRotation.Pitch значение FMath::Clamp(ScaledDeltaRotation.Pitch * PitchScale, -MaxRotation, MaxRotation)
592   Возвращает ScaledDeltaRotation.Quaternion()
595 Объявляет — const float TimeRemaining = (EndTime - PreviousPosition) * WarpRotationTimeMultiplier;
596 Объявляет — const float PlayRateAdjustedDeltaSeconds = DeltaSeconds * PlayRate;
597 Объявляет — const float Alpha = FMath::Clamp(PlayRateAdjustedDeltaSeconds / TimeRemaining, 0.f, 1.f);
598 Объявляет — FQuat TargetRotThisFrame = FQuat::Slerp(TotalRootMotionRotation, TargetRotation, Alpha);
600 Если (RotationMethod != EMotionWarpRotationMethod::Slerp)
602   Объявляет — const float AngleDeltaThisFrame = TotalRootMotionRotation.AngularDistance(TargetRotThisFrame);
603   Объявляет — const float MaxAngleDelta = FMath::Abs(FMath::DegreesToRadians(PlayRateAdjustedDeltaSeconds * WarpMaxRotationRate));
604   Объявляет — const float TotalAngleDelta = TotalRootMotionRotation.AngularDistance(TargetRotation);
605   Если (RotationMethod == EMotionWarpRotationMethod::ConstantRate && (TotalAngleDelta <= MaxAngleDelta))
607     Записывает в TargetRotThisFrame значение TargetRotation
609   Иначе
609     Если ((AngleDeltaThisFrame > MaxAngleDelta) || RotationMethod == EMotionWarpRotationMethod::ConstantRate)
611       Объявляет — const FVector CrossProduct = FVector::CrossProduct(TotalRootMotionRotation.Vector(), TargetRotation.Vector());
612       Объявляет — const float SignDirection = FMath::Sign(CrossProduct.Z);
613       Объявляет — const FQuat ClampedRotationThisFrame = FQuat(FVector(0, 0, 1), MaxAngleDelta * SignDirection);
614       Записывает в TargetRotThisFrame значение ClampedRotationThisFrame
618 Объявляет — FQuat DeltaOut = TargetRotThisFrame * TotalRootMotionRotation.Inverse();
619 Записывает в DeltaOut значение DeltaOut.Equals(FQuat::Identity) ? FQuat::Identity : DeltaOut
621 Возвращает (DeltaOut * RootMotionDelta.GetRotation())
```

<a id="sym-82397"></a>

## URootMotionModifier_Warp::PrintLog

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 625 · function

```
void URootMotionModifier_Warp::PrintLog(const FString & Name,const FTransform & OriginalRootMotion,const FTransform & WarpedRootMotion) const
```

AST · строки 625–658

```
627 Объявляет — const AActor* ActorOwner = nullptr;
629 Объявляет — FVector CurrentLocation;
630 Объявляет — USkeletalMeshComponent* SkelMesh = nullptr;
632 Если (const UMotionWarpingBaseAdapter* WarpingAdapter = GetOwnerAdapter())
634   Записывает в ActorOwner значение WarpingAdapter->GetActor()
635   Записывает в SkelMesh значение WarpingAdapter->GetMesh()
636   Записывает в CurrentLocation значение WarpingAdapter->GetVisualRootLocation()
639 Если (ActorOwner && SkelMesh)
641   Объявляет — const FVector CurrentToTarget = (GetTargetLocation() - CurrentLocation).GetSafeNormal2D();
642   Объявляет — const FVector FutureLocation = CurrentLocation + (SkelMesh->ConvertLocalRootMotionToWorld(WarpedRootMotion)).GetTranslation();
643   Объявляет — const FRotator CurrentRotation = ActorOwner->GetActorRotation();
644   Объявляет — const FRotator FutureRotation = (WarpedRootMotion.GetRotation() * ActorOwner->GetActorQuat()).Rotator();
645   Объявляет — const float Dot = FVector::DotProduct(ActorOwner->GetActorForwardVector(), CurrentToTarget);
646   Объявляет — const float CurrentDist2D = FVector::Dist2D(GetTargetLocation(), CurrentLocation);
647   Объявляет — const float FutureDist2D = FVector::Dist2D(GetTargetLocation(), FutureLocation);
648   Объявляет — const float DeltaSeconds = ActorOwner->GetWorld()->GetDeltaSeconds();
649   Объявляет — const float Speed = WarpedRootMotion.GetTranslation().Size() / DeltaSeconds;
650   Объявляет — const float EndTimeOffset = CurrentPosition - EndTime;
652   Вызывает UE_LOGF(LogMotionWarping, Log, "%ls NetMode: %d Char: %ls Anim: %ls Win: [%f %f][%f %f] DT: %f WT: %f ETOffset: %f Dist2D: %f Z: %f FDist2D: %f FZ: %f Dot: %f Delta: %ls (%f) FDelta: %ls (%f) Speed: %f Loc: %ls FLoc: %ls Rot: %ls FRot: %ls", *Name, (int32)ActorOwner->GetWorld()->GetNetMode(), *GetNameSafe(ActorOwner), *GetNameSafe(Animation.Get()), StartTime, EndTime, PreviousPosition, CurrentPosition, DeltaSeconds, ActorOwner->GetWorld()->GetTimeSeconds(), EndTimeOffset, CurrentDist2D, (GetTargetLocation().Z - CurrentLocation.Z), FutureDist2D, (GetTargetLocation().Z - FutureLocation.Z), Dot, *OriginalRootMotion.GetTranslation().ToString(), OriginalRootMotion.GetTranslation().Size(), *WarpedRootMotion.GetTranslation().ToString(), WarpedRootMotion.GetTranslation().Size(), Speed, *CurrentLocation.ToString(), *FutureLocation.ToString(), *CurrentRotation.ToCompactString(), *FutureRotation.ToCompactString())
```

<a id="sym-82398"></a>

## UDEPRECATED_RootMotionModifier_SimpleWarp::UDEPRECATED_RootMotionModifier_SimpleWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 664 · function

```
UDEPRECATED_RootMotionModifier_SimpleWarp::UDEPRECATED_RootMotionModifier_SimpleWarp(const FObjectInitializer & ObjectInitializer)
```

AST · строки 664–667

```
665 Инициализирует — : Super(ObjectInitializer)
666 Пустое тело функции.
```

<a id="sym-82399"></a>

## UDEPRECATED_RootMotionModifier_SimpleWarp::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 669 · function

```
FTransform UDEPRECATED_RootMotionModifier_SimpleWarp::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

AST · строки 669–745

```
671 Объявляет — const ACharacter* CharacterOwner = nullptr;
673 Если (const UMotionWarpingBaseAdapter* Adapter = GetOwnerAdapter())
675   Записывает в CharacterOwner значение Cast<ACharacter>(Adapter->GetActor())
678 Если (CharacterOwner == nullptr)
680   Возвращает InRootMotion
683 Объявляет — const FTransform& CharacterTransform = CharacterOwner->GetActorTransform();
685 Объявляет — FTransform FinalRootMotion = InRootMotion;
687 Объявляет — const FTransform RootMotionTotal = UMotionWarpingUtilities::ExtractRootMotionFromAnimation(Animation.Get(), PreviousPosition, EndTime);
689 Если (bWarpTranslation)
691   Объявляет — FVector DeltaTranslation = InRootMotion.GetTranslation();
693   Объявляет — const FTransform RootMotionDelta = UMotionWarpingUtilities::ExtractRootMotionFromAnimation(Animation.Get(), PreviousPosition, FMath::Min(CurrentPosition, EndTime));
695   Объявляет — const float HorizontalDelta = RootMotionDelta.GetTranslation().Size2D();
696   Объявляет — const float HorizontalTarget = FVector::Dist2D(CharacterTransform.GetLocation(), GetTargetLocation());
697   Объявляет — const float HorizontalOriginal = RootMotionTotal.GetTranslation().Size2D();
698   Объявляет — const float HorizontalTranslationWarped = !FMath::IsNearlyZero(HorizontalOriginal) ? ((HorizontalDelta * HorizontalTarget) / HorizontalOriginal) : 0.f;
700   Объявляет — const FTransform MeshRelativeTransform = FTransform(CharacterOwner->GetBaseRotationOffset(), CharacterOwner->GetBaseTranslationOffset());
701   Объявляет — const FTransform MeshTransform = MeshRelativeTransform * CharacterOwner->GetActorTransform();
702   Записывает в DeltaTranslation значение MeshTransform.InverseTransformPositionNoScale(GetTargetLocation()).GetSafeNormal2D() * HorizontalTranslationWarped
704   Если (!bIgnoreZAxis)
706     Объявляет — const float CapsuleHalfHeight = CharacterOwner->GetCapsuleComponent()->GetScaledCapsuleHalfHeight();
707     Объявляет — const FVector CapsuleBottomLocation = (CharacterOwner->GetActorLocation() - FVector(0.f, 0.f, CapsuleHalfHeight));
708     Объявляет — const float VerticalDelta = RootMotionDelta.GetTranslation().Z;
709     Объявляет — const float VerticalTarget = GetTargetLocation().Z - CapsuleBottomLocation.Z;
710     Объявляет — const float VerticalOriginal = RootMotionTotal.GetTranslation().Z;
711     Объявляет — const float VerticalTranslationWarped = !FMath::IsNearlyZero(VerticalOriginal) ? ((VerticalDelta * VerticalTarget) / VerticalOriginal) : 0.f;
713     Записывает в DeltaTranslation.Z значение VerticalTranslationWarped
715   Иначе
717     Записывает в DeltaTranslation.Z значение InRootMotion.GetTranslation().Z
720   Вызывает FinalRootMotion.SetTranslation(DeltaTranslation)
723 Если (bWarpRotation)
725   Объявляет — const FQuat WarpedRotation = WarpRotation(InRootMotion, RootMotionTotal, DeltaSeconds);
726   Вызывает FinalRootMotion.SetRotation(WarpedRotation)
730 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
731   Объявляет — const int32 DebugLevel = FMotionWarpingCVars::CVarMotionWarpingDebug.GetValueOnGameThread();
732   Если (DebugLevel == 1 || DebugLevel == 3)
734     Вызывает PrintLog(TEXT("SimpleWarp"), InRootMotion, FinalRootMotion)
737   Если (DebugLevel == 2 || DebugLevel == 3)
739     Объявляет — const float DrawDebugDuration = FMotionWarpingCVars::CVarMotionWarpingDrawDebugDuration.GetValueOnGameThread();
740     Вызывает DrawDebugCoordinateSystem(CharacterOwner->GetWorld(), GetTargetLocation(), GetTargetRotator(), 50.f, false, DrawDebugDuration, 0, 1.f)
744 Возвращает FinalRootMotion
```

<a id="sym-82400"></a>

## URootMotionModifier_Scale::AddRootMotionModifierScale

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 750 · function

```
URootMotionModifier_Scale * URootMotionModifier_Scale::AddRootMotionModifierScale(UMotionWarpingComponent * InMotionWarpingComp,const UAnimSequenceBase * InAnimation,float InStartTime,float InEndTime,FVector InScale)
```

AST · строки 750–766

```
752 Если (ensureAlways(InMotionWarpingComp))
754   Объявляет — URootMotionModifier_Scale* NewModifier = NewObject<URootMotionModifier_Scale>(InMotionWarpingComp);
755   Записывает в NewModifier->Animation значение InAnimation
756   Записывает в NewModifier->StartTime значение InStartTime
757   Записывает в NewModifier->EndTime значение InEndTime
758   Записывает в NewModifier->Scale значение InScale
760   Вызывает InMotionWarpingComp->AddModifier(NewModifier)
762   Возвращает NewModifier
765 Возвращает nullptr
```

<a id="sym-82401"></a>

## URootMotionModifier_Blueprintable::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier.cpp, строка 772 · function

```
FTransform URootMotionModifier_Blueprintable::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

AST · строки 772–781

```
774 Вызывает check(IsInGameThread())
775 Если (const UMotionWarpingBaseAdapter* Adapter = GetOwnerAdapter())
777   Возвращает BP_ProcessRootMotion(Adapter->GetActor(), Adapter->GetMesh(), InRootMotion, DeltaSeconds)
780 Возвращает InRootMotion
```

<a id="sym-82402"></a>

## URootMotionModifier_AdjustmentBlendWarp::URootMotionModifier_AdjustmentBlendWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 19 · function

```
URootMotionModifier_AdjustmentBlendWarp::URootMotionModifier_AdjustmentBlendWarp(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-82403"></a>

## URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 24 · function

```
void URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtTime(FTransform & OutTransform,const FName & BoneName,float Time) const
```

AST · строки 24–28

```
26 Объявляет — const int32 TrackIndex = Result.TrackNames.IndexOfByKey(BoneName);
27 Вызывает ExtractBoneTransformAtTime(OutTransform, TrackIndex, Time)
```

<a id="sym-82404"></a>

## URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 30 · function

```
void URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtTime(FTransform & OutTransform,int32 TrackIndex,float Time) const
```

AST · строки 30–43

```
32 Если (!Result.AnimationTracks.IsValidIndex(TrackIndex))
34   Записывает в OutTransform значение FTransform::Identity
35   Завершает вызов без значения
38 Объявляет — const int32 TotalFrames = FMath::Max(Result.AnimationTracks[TrackIndex].PosKeys.Num(), Result.AnimationTracks[TrackIndex].RotKeys.Num());
39 Объявляет — const float TrackLength = (EndTime - ActualStartTime);
40 Объявляет — const float TimePercent = (Time - ActualStartTime) / (EndTime - ActualStartTime);
41 Объявляет — const float RemappedTime = TimePercent * TrackLength;
42 Вызывает FAnimationUtils::ExtractTransformFromTrack(Result.AnimationTracks[TrackIndex], static_cast<double>(RemappedTime), TotalFrames, TrackLength, EAnimInterpolationType::Linear, OutTransform)
```

<a id="sym-82405"></a>

## URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtFrame

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 45 · function

```
void URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtFrame(FTransform & OutTransform,int32 TrackIndex,int32 Frame) const
```

AST · строки 45–54

```
47 Если (!Result.AnimationTracks.IsValidIndex(TrackIndex) || !Result.AnimationTracks[TrackIndex].PosKeys.IsValidIndex(Frame))
49   Записывает в OutTransform значение FTransform::Identity
50   Завершает вызов без значения
53 Вызывает FAnimationUtils::ExtractTransformForFrameFromTrack(Result.AnimationTracks[TrackIndex], Frame, OutTransform)
```

<a id="sym-82406"></a>

## URootMotionModifier_AdjustmentBlendWarp::OnTargetTransformChanged

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 56 · function

```
void URootMotionModifier_AdjustmentBlendWarp::OnTargetTransformChanged()
```

AST · строки 56–75

```
58 Объявляет — const USkeletalMeshComponent* SkelMeshComp = nullptr;
60 Если (UMotionWarpingBaseAdapter* OwnerAdapter = GetOwnerAdapter())
62   Записывает в SkelMeshComp значение OwnerAdapter->GetMesh()
65 Если (SkelMeshComp)
67   Записывает в ActualStartTime значение PreviousPosition
68   Записывает в CachedRootMotion значение UMotionWarpingUtilities::ExtractRootMotionFromAnimation(Animation.Get(), ActualStartTime, EndTime)
69   Записывает в CachedMeshRelativeTransform значение SkelMeshComp->GetRelativeTransform()
70   Записывает в CachedMeshTransform значение SkelMeshComp->GetComponentTransform()
72   Вызывает Result.AnimationTracks.Reset()
73   Вызывает Result.TrackNames.Reset()
```

<a id="sym-82407"></a>

## URootMotionModifier_AdjustmentBlendWarp::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 77 · function

```
FTransform URootMotionModifier_AdjustmentBlendWarp::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

AST · строки 77–104

```
80 Если (Result.GetNum() == 0)
82   Вызывает PrecomputeWarpedTracks()
86 Объявляет — const FTransform FinalRootMotion = ExtractWarpedRootMotion();
89 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
90   Объявляет — const int32 DebugLevel = FMotionWarpingCVars::CVarMotionWarpingDebug.GetValueOnGameThread();
91   Если (DebugLevel == 1 || DebugLevel == 3)
93     Вызывает PrintLog(TEXT("AdjustmentBlendWarp"), InRootMotion, FinalRootMotion)
96   Если (DebugLevel == 2 || DebugLevel == 3)
98     Объявляет — const float DrawDebugDuration = FMotionWarpingCVars::CVarMotionWarpingDrawDebugDuration.GetValueOnGameThread();
99     Вызывает DrawDebugWarpedTracks(DrawDebugDuration)
103 Возвращает FinalRootMotion
```

<a id="sym-82408"></a>

## URootMotionModifier_AdjustmentBlendWarp::PrecomputeWarpedTracks

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 106 · function

```
void URootMotionModifier_AdjustmentBlendWarp::PrecomputeWarpedTracks()
```

AST · строки 106–212

```
108 Вызывает SCOPE_CYCLE_COUNTER(STAT_MotionWarping_PrecomputeWarpedTracks)
112 Объявляет — const USkeletalMeshComponent* SkelMesh = nullptr;
114 Если (const UMotionWarpingBaseAdapter* OwnerAdapter = GetOwnerAdapter())
116   Записывает в SkelMesh значение OwnerAdapter->GetMesh()
119 Если (!SkelMesh)
121   Завершает вызов без значения
124 Объявляет — const FBoneContainer& BoneContainer = SkelMesh->GetAnimInstance()->GetRequiredBones();
127 Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
128 Вызывает RequiredBoneIndexArray.Add(0)
130 Объявляет — const bool bShouldWarpIKBones = bWarpIKBones && IKBones.Num() > 0;
131 Если (bShouldWarpIKBones)
133   Перебор — for (const FName& BoneName : IKBones)
135     Объявляет — const int32 BoneIndex = BoneContainer.GetPoseBoneIndexForBoneName(BoneName);
136     Если (BoneIndex != INDEX_NONE)
138       Вызывает RequiredBoneIndexArray.Add(BoneIndex)
142   Вызывает BoneContainer.GetReferenceSkeleton().EnsureParentsExistAndSort(RequiredBoneIndexArray)
146 Объявляет — FBoneContainer RequiredBones(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *BoneContainer.GetAsset());
149 Объявляет — FCSPose<FCompactPose> CSPose;
150 Вызывает UMotionWarpingUtilities::ExtractComponentSpacePose(Animation.Get(), RequiredBones, EndTime, true, CSPose)
155 Объявляет — FVector RootTargetLocation = CachedMeshTransform.InverseTransformPositionNoScale(GetTargetLocation());
157 Объявляет — FVector RootTotalAdditiveTranslation = FVector::ZeroVector;
158 Если (bWarpTranslation)
160   Записывает в RootTotalAdditiveTranslation значение RootTargetLocation - CachedRootMotion.GetLocation()
162   Если (bIgnoreZAxis)
164     Записывает в RootTotalAdditiveTranslation.Z значение 0.f
169 Объявляет — FQuat RootTotalAdditiveRotation = FQuat::Identity;
170 Если (bWarpRotation)
172   Объявляет — const FQuat TargetRotation = GetTargetRotation();
173   Объявляет — const FQuat OriginalRotation = CachedMeshRelativeTransform.GetRotation().Inverse() * (CachedRootMotion * CachedMeshTransform).GetRotation();
174   Записывает в RootTotalAdditiveRotation значение FQuat::FindBetweenNormals(OriginalRotation.GetForwardVector(), TargetRotation.GetForwardVector())
178 Объявляет — FCSPose<FCompactPose> AdditivePose;
179 Вызывает AdditivePose.InitPose(&RequiredBones)
180 Вызывает AdditivePose.SetComponentSpaceTransform(FCompactPoseBoneIndex(0), FTransform(RootTotalAdditiveRotation, RootTotalAdditiveTranslation))
183 Если (bShouldWarpIKBones)
185   Объявляет — const FTransform RootTargetPoseCS = FTransform((RootTotalAdditiveRotation * CachedRootMotion.GetRotation()), CachedRootMotion.GetTranslation() + RootTotalAdditiveTranslation);
186   Цикл — for (int32 Idx = 1; Idx < CSPose.GetPose().GetNumBones(); Idx++)
188     Объявляет — const FName BoneName = RequiredBones.GetReferenceSkeleton().GetBoneName(RequiredBones.GetBoneIndicesArray()[Idx]);
189     Если (IKBones.Contains(BoneName))
191       Объявляет — const int32 BoneIdx = Idx;
192       Объявляет — const FTransform BonePoseCS = CSPose.GetComponentSpaceTransform(FCompactPoseBoneIndex(BoneIdx));
194       Объявляет — const FTransform BoneTargetPoseCS = BonePoseCS * RootTargetPoseCS;
195       Объявляет — const FTransform BoneOriginalPoseCS = BonePoseCS * CachedRootMotion;
197       Объявляет — const FVector TotalAdditiveTranslation = BoneTargetPoseCS.GetLocation() - BoneOriginalPoseCS.GetLocation();
199       Вызывает AdditivePose.SetComponentSpaceTransform(FCompactPoseBoneIndex(Idx), FTransform(TotalAdditiveTranslation))
207 Объявляет — const float SampleRate = 1 / 60.f;
208 Объявляет — FMotionDeltaTrackContainer MotionDeltaTracks;
209 Вызывает URootMotionModifier_AdjustmentBlendWarp::ExtractMotionDeltaFromRange(RequiredBones, Animation.Get(), ActualStartTime, EndTime, SampleRate, MotionDeltaTracks)
211 Вызывает URootMotionModifier_AdjustmentBlendWarp::AdjustmentBlendWarp(RequiredBones, AdditivePose, MotionDeltaTracks, Result)
```

<a id="sym-82409"></a>

## URootMotionModifier_AdjustmentBlendWarp::ExtractMotionDeltaFromRange

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 214 · function

```
void URootMotionModifier_AdjustmentBlendWarp::ExtractMotionDeltaFromRange(const FBoneContainer & BoneContainer,const UAnimSequenceBase * Animation,float StartTime,float EndTime,float SampleRate,FMotionDeltaTrackContainer & OutMotionDeltaTracks)
```

AST · строки 214–279

```
216 Вызывает SCOPE_CYCLE_COUNTER(STAT_MotionWarping_ExtractMotionDelta)
218 Вызывает check(Animation)
220 Объявляет — const int32 TotalFrames = FMath::CeilToInt((EndTime - StartTime) / SampleRate) + 1;
221 Объявляет — const int32 TotalBones = BoneContainer.GetCompactPoseNumBones();
223 Объявляет — FCompactPose FirstFramePose;
224 Вызывает UMotionWarpingUtilities::ExtractLocalSpacePose(Animation, BoneContainer, StartTime, false, FirstFramePose)
225 Объявляет — const FTransform RootTransformFirstFrame = FirstFramePose[FCompactPoseBoneIndex(0)];
227 Объявляет — FCSPose<FCompactPose> CSPose;
228 Вызывает UMotionWarpingUtilities::ExtractComponentSpacePose(Animation, BoneContainer, StartTime, false, CSPose)
230 Вызывает OutMotionDeltaTracks.Init(TotalBones)
231 Цикл — for (int32 BoneIdx = 0; BoneIdx < TotalBones; BoneIdx++)
233   Объявляет — const FTransform& BoneTransform = (CSPose.GetComponentSpaceTransform(FCompactPoseBoneIndex(BoneIdx)).GetRelativeTransform(RootTransformFirstFrame));
235   Объявляет — FMotionDeltaTrack& NewTrack = OutMotionDeltaTracks.Tracks.AddDefaulted_GetRef();
237   Вызывает NewTrack.BoneTransformTrack.Reserve(TotalFrames)
238   Вызывает NewTrack.DeltaTranslationTrack.Reserve(TotalFrames)
239   Вызывает NewTrack.DeltaRotationTrack.Reserve(TotalFrames)
241   Вызывает NewTrack.BoneTransformTrack.Add(BoneTransform)
242   Вызывает NewTrack.DeltaTranslationTrack.Add(FVector::ZeroVector)
243   Вызывает NewTrack.DeltaRotationTrack.Add(FRotator::ZeroRotator)
245   Записывает в NewTrack.TotalTranslation значение FVector::ZeroVector
246   Записывает в NewTrack.TotalRotation значение FRotator::ZeroRotator
249 Объявляет — float Time = StartTime;
250 Цикл с условием — while (Time < EndTime)
252   Обновляет Time операцией += с FMath::Min(SampleRate, EndTime - Time)
254   Вызывает UMotionWarpingUtilities::ExtractComponentSpacePose(Animation, BoneContainer, Time, false, CSPose)
256   Цикл — for (int32 BoneIdx = 0; BoneIdx < TotalBones; BoneIdx++)
258     Объявляет — FMotionDeltaTrack& Track = OutMotionDeltaTracks.Tracks[BoneIdx];
260     Объявляет — const FTransform& BoneTransform = (CSPose.GetComponentSpaceTransform(FCompactPoseBoneIndex(BoneIdx)).GetRelativeTransform(RootTransformFirstFrame));
262     Объявляет — const FTransform& LastBoneTransform = Track.BoneTransformTrack.Last();
264     Вызывает Track.BoneTransformTrack.Add(BoneTransform)
266     Объявляет — const FVector Translation = BoneTransform.GetTranslation();
267     Объявляет — const FVector LastTranslation = LastBoneTransform.GetTranslation();
268     Объявляет — const FVector DeltaTranslation(FMath::Abs(Translation.X - LastTranslation.X), FMath::Abs(Translation.Y - LastTranslation.Y), FMath::Abs(Translation.Z - LastTranslation.Z));
269     Вызывает Track.DeltaTranslationTrack.Add(DeltaTranslation)
270     Записывает в Track.TotalTranslation значение Track.TotalTranslation + DeltaTranslation
272     Объявляет — const FRotator Rotation = BoneTransform.GetRotation().Rotator();
273     Объявляет — const FRotator LastRotation = LastBoneTransform.GetRotation().Rotator();
274     Объявляет — const FRotator DeltaRotation(FMath::Abs(Rotation.Pitch - LastRotation.Pitch), FMath::Abs(Rotation.Yaw - LastRotation.Yaw), FMath::Abs(Rotation.Roll - LastRotation.Roll));
275     Вызывает Track.DeltaRotationTrack.Add(DeltaRotation)
276     Записывает в Track.TotalRotation значение Track.TotalRotation + DeltaRotation
```

<a id="sym-82410"></a>

## URootMotionModifier_AdjustmentBlendWarp::AdjustmentBlendWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 281 · function

```
void URootMotionModifier_AdjustmentBlendWarp::AdjustmentBlendWarp(const FBoneContainer & BoneContainer,const FCSPose<FCompactPose> & AdditivePose,const FMotionDeltaTrackContainer & MotionDeltaTracks,FAnimSequenceTrackContainer & Output)
```

AST · строки 281–351

```
283 Объявляет — auto CalculateAdditive = [](const FVector& Total, const FVector& Delta, const FVector& Additive, const FVector& PreviousAdditive, float Alpha) { FVector CurrentAdditive = FVector::ZeroVector; for (int32 Idx = 0; Idx < 3; Idx++) { if (!FMath::IsNearlyZero(Total[Idx], (FVector::FReal)1.f)) { const FVector::FReal Percent = Delta[Idx] / Total[Idx]; const FVector::FReal AdditiveDelta = FMath::Abs(Additive[Idx]) * Percent; CurrentAdditive[Idx] = (Additive[Idx] > 0.f) ? PreviousAdditive[Idx] + AdditiveDelta : PreviousAdditive[Idx] - AdditiveDelta; } else { CurrentAdditive[Idx] = Additive[Idx] * Alpha; } } return CurrentAdditive; };
302 Вызывает Output.Initialize(BoneContainer.GetCompactPoseNumBones())
304 Перебор — for (const FCompactPoseBoneIndex PoseBoneIndex : AdditivePose.GetPose().ForEachBoneIndex())
306   Объявляет — const FTransform& AdditiveTransform = AdditivePose.GetPose()[PoseBoneIndex];
307   Если (AdditiveTransform.Equals(FTransform::Identity))
309     Переходит к следующей итерации — continue;
312   Объявляет — const int32 BoneIndex = PoseBoneIndex.GetInt();
313   Объявляет — const FMotionDeltaTrack& MotionDeltaTrack = MotionDeltaTracks.Tracks[BoneIndex];
314   Объявляет — const int32 TotalFrames = MotionDeltaTrack.BoneTransformTrack.Num();
316   Объявляет — FRawAnimSequenceTrack& Track = Output.AnimationTracks[BoneIndex];
318   Вызывает Track.PosKeys.Reserve(TotalFrames)
319   Вызывает Track.RotKeys.Reserve(TotalFrames)
321   Вызывает Track.PosKeys.Add(FVector3f(MotionDeltaTrack.BoneTransformTrack[0].GetLocation()))
322   Вызывает Track.RotKeys.Add(FQuat4f(MotionDeltaTrack.BoneTransformTrack[0].GetRotation()))
324   Вызывает Track.ScaleKeys.Add(FVector3f(1))
326   Записывает в Output.TrackNames[BoneIndex] значение BoneContainer.GetReferenceSkeleton().GetBoneName(BoneContainer.GetBoneIndicesArray()[BoneIndex])
328   Объявляет — const FVector TotalAdditiveTranslation = AdditiveTransform.GetTranslation();
329   Объявляет — const FVector TotalAdditiveRotation = AdditiveTransform.GetRotation().Rotator().Euler();
331   Объявляет — FVector PrevAdditiveTranslation = FVector::ZeroVector;
332   Объявляет — FVector PrevAdditiveRotation = FVector::ZeroVector;
333   Цикл — for (int32 FrameIdx = 1; FrameIdx < TotalFrames; FrameIdx++)
335     Объявляет — const FTransform& BoneTransform = MotionDeltaTrack.BoneTransformTrack[FrameIdx];
336     Объявляет — const float Alpha = (FrameIdx / (float)(TotalFrames - 1));
339     Объявляет — const FVector DeltaTranslation = MotionDeltaTrack.DeltaTranslationTrack[FrameIdx];
340     Объявляет — const FVector CurrentAdditiveTranslation = CalculateAdditive(MotionDeltaTrack.TotalTranslation, DeltaTranslation, TotalAdditiveTranslation, PrevAdditiveTranslation, Alpha);
341     Вызывает Output.AnimationTracks[BoneIndex].PosKeys.Add(FVector3f(BoneTransform.GetTranslation() + CurrentAdditiveTranslation))
342     Записывает в PrevAdditiveTranslation значение CurrentAdditiveTranslation
345     Объявляет — const FVector DeltaRotation = MotionDeltaTrack.DeltaRotationTrack[FrameIdx].Euler();
346     Объявляет — const FVector CurrentAdditiveRotation = CalculateAdditive(MotionDeltaTrack.TotalRotation.Euler(), DeltaRotation, TotalAdditiveRotation, PrevAdditiveRotation, Alpha);
347     Вызывает Output.AnimationTracks[BoneIndex].RotKeys.Add(FQuat4f(FRotator::MakeFromEuler(BoneTransform.GetRotation().Rotator().Euler() + CurrentAdditiveRotation).Quaternion()))
348     Записывает в PrevAdditiveRotation значение CurrentAdditiveRotation
```

<a id="sym-82411"></a>

## URootMotionModifier_AdjustmentBlendWarp::AdjustmentBlendWarp::__anon1f4050a00102

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 284 · function

```
URootMotionModifier_AdjustmentBlendWarp::AdjustmentBlendWarp::__anon1f4050a00102(const FVector& Total, const FVector& Delta, const FVector& Additive, const FVector& PreviousAdditive, float Alpha)
```

Лямбда AST · строки 284–300

```
283 Захват лямбды — []
285 Объявляет — FVector CurrentAdditive = FVector::ZeroVector;
286 Цикл — for (int32 Idx = 0; Idx < 3; Idx++)
288   Если (!FMath::IsNearlyZero(Total[Idx], (FVector::FReal)1.f))
290     Объявляет — const FVector::FReal Percent = Delta[Idx] / Total[Idx];
291     Объявляет — const FVector::FReal AdditiveDelta = FMath::Abs(Additive[Idx]) * Percent;
292     Записывает в CurrentAdditive[Idx] значение (Additive[Idx] > 0.f) ? PreviousAdditive[Idx] + AdditiveDelta : PreviousAdditive[Idx] - AdditiveDelta
294   Иначе
296     Записывает в CurrentAdditive[Idx] значение Additive[Idx] * Alpha
299 Возвращает CurrentAdditive
```

<a id="sym-82412"></a>

## URootMotionModifier_AdjustmentBlendWarp::ExtractWarpedRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 353 · function

```
FTransform URootMotionModifier_AdjustmentBlendWarp::ExtractWarpedRootMotion() const
```

AST · строки 353–362

```
355 Объявляет — FTransform StartRootTransform;
356 Вызывает ExtractBoneTransformAtTime(StartRootTransform, 0, PreviousPosition)
358 Объявляет — FTransform EndRootTransform;
359 Вызывает ExtractBoneTransformAtTime(EndRootTransform, 0, CurrentPosition)
361 Возвращает EndRootTransform.GetRelativeTransform(StartRootTransform)
```

<a id="sym-82413"></a>

## URootMotionModifier_AdjustmentBlendWarp::DrawDebugWarpedTracks

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 365 · function

```
void URootMotionModifier_AdjustmentBlendWarp::DrawDebugWarpedTracks(float DrawDuration) const
```

AST · строки 365–407

```
367 Объявляет — const UWorld* World = nullptr;
368 Объявляет — const USkeletalMeshComponent* SkelMesh = nullptr;
370 Если (const UMotionWarpingBaseAdapter* OwnerAdapter = GetOwnerAdapter())
372   Записывает в World значение OwnerAdapter->GetActor()->GetWorld()
373   Записывает в SkelMesh значение OwnerAdapter->GetMesh()
376 Если (World && Result.GetNum() > 0 && PreviousPosition <= EndTime)
378   Объявляет — FTransform RootStartTransform;
379   Вызывает ExtractBoneTransformAtFrame(RootStartTransform, 0, 0)
381   Цикл — for (int32 TrackIndex = 0; TrackIndex < Result.GetNum(); TrackIndex++)
383     Объявляет — const int32 TotalFrames = Result.AnimationTracks[TrackIndex].PosKeys.Num();
384     Если (TotalFrames > 1)
386       Цикл — for (int32 FrameIdx = 0; FrameIdx < Result.AnimationTracks[TrackIndex].PosKeys.Num() - 1; FrameIdx++)
388         Объявляет — FTransform T1;
389         Вызывает ExtractBoneTransformAtFrame(T1, TrackIndex, FrameIdx)
390         Записывает в T1 значение T1 * RootStartTransform.Inverse() * CachedMeshTransform
392         Объявляет — FTransform T2;
393         Вызывает ExtractBoneTransformAtFrame(T2, TrackIndex, FrameIdx + 1)
394         Записывает в T2 значение T2 * RootStartTransform.Inverse() * CachedMeshTransform
396         Вызывает DrawDebugLine(World, T1.GetLocation(), T2.GetLocation(), FColor::Yellow, false, DrawDuration, 0, 0.5f)
401   Объявляет — const FTransform& MeshTransform = SkelMesh->GetComponentTransform();
402   Вызывает DrawDebugCoordinateSystem(World, CachedMeshTransform.GetLocation(), CachedMeshTransform.Rotator(), 20.f, false, DrawDuration, 0, 1.f)
403   Вызывает DrawDebugCoordinateSystem(World, MeshTransform.GetLocation(), MeshTransform.Rotator(), 20.f, false, DrawDuration, 0, 1.f)
404   Вызывает DrawDebugCoordinateSystem(World, GetTargetLocation(), GetTargetRotator(), 50.f, false, DrawDuration, 0, 1.f)
405   Вызывает DrawDebugCoordinateSystem(World, (CachedRootMotion * CachedMeshTransform).GetLocation(), (CachedRootMotion * CachedMeshTransform).Rotator(), 50.f, false, DrawDuration, 0, 1.f)
```

<a id="sym-82414"></a>

## URootMotionModifier_AdjustmentBlendWarp::GetIKBoneTransformAndAlpha

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 410 · function

```
void URootMotionModifier_AdjustmentBlendWarp::GetIKBoneTransformAndAlpha(FName BoneName,FTransform & OutTransform,float & OutAlpha) const
```

AST · строки 410–427

```
412 Если (Result.GetNum() == 0 || !bWarpIKBones || !IKBones.Contains(BoneName))
414   Записывает в OutTransform значение FTransform::Identity
415   Записывает в OutAlpha значение 0.f
416   Завершает вызов без значения
419 Объявляет — FTransform RootPrevPosition;
420 Вызывает ExtractBoneTransformAtTime(RootPrevPosition, 0, 0.f)
422 Объявляет — FTransform BoneTransform;
423 Вызывает ExtractBoneTransformAtTime(BoneTransform, BoneName, PreviousPosition)
425 Записывает в OutTransform значение BoneTransform * RootPrevPosition.Inverse() * CachedMeshTransform
426 Записывает в OutAlpha значение Weight
```

<a id="sym-82415"></a>

## URootMotionModifier_AdjustmentBlendWarp::GetAdjustmentBlendIKBoneTransformAndAlpha

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 429 · function

```
void URootMotionModifier_AdjustmentBlendWarp::GetAdjustmentBlendIKBoneTransformAndAlpha(ACharacter * Character,FName BoneName,FTransform & OutTransform,float & OutAlpha)
```

AST · строки 429–456

```
431 Записывает в OutTransform значение FTransform::Identity
432 Записывает в OutAlpha значение 0.f
434 Объявляет — const UMotionWarpingComponent* MotionWarpingComp = Character ? Character->FindComponentByClass<UMotionWarpingComponent>() : nullptr;
435 Если (MotionWarpingComp)
437   Перебор — for (URootMotionModifier* Modifier : MotionWarpingComp->GetModifiers())
439     Если (Modifier && Modifier->GetState() == ERootMotionModifierState::Active)
441       Если (URootMotionModifier_AdjustmentBlendWarp* AdjustmentBlendWarpModifier = Cast<URootMotionModifier_AdjustmentBlendWarp>(Modifier))
445         Объявляет — const FAnimMontageInstance* RootMotionMontageInstance = Character->GetRootMotionAnimMontageInstance();
446         Объявляет — const UAnimMontage* Montage = RootMotionMontageInstance ? ToRawPtr(RootMotionMontageInstance->Montage) : nullptr;
447         Если (Modifier->Animation == Montage)
449           Вызывает AdjustmentBlendWarpModifier->GetIKBoneTransformAndAlpha(BoneName, OutTransform, OutAlpha)
450           Завершает вызов без значения
```

<a id="sym-82416"></a>

## URootMotionModifier_AdjustmentBlendWarp::AddRootMotionModifierAdjustmentBlendWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_AdjustmentBlendWarp.cpp, строка 458 · function

```
URootMotionModifier_AdjustmentBlendWarp * URootMotionModifier_AdjustmentBlendWarp::AddRootMotionModifierAdjustmentBlendWarp(UMotionWarpingComponent * InMotionWarpingComp,const UAnimSequenceBase * InAnimation,float InStartTime,float InEndTime,FName InWarpTargetName,EWarpPointAnimProvider InWarpPointAnimProvider,FTransform InWarpPointAnimTransform,FName InWarpPointAnimBoneName,bool bInWarpTranslation,bool bInIgnoreZAxis,bool bInWarpRotation,bool bInWarpIKBones,const TArray<FName> & InIKBones)
```

AST · строки 458–484

```
462 Если (ensureAlways(InMotionWarpingComp))
464   Объявляет — URootMotionModifier_AdjustmentBlendWarp* NewModifier = NewObject<URootMotionModifier_AdjustmentBlendWarp>(InMotionWarpingComp);
465   Записывает в NewModifier->Animation значение InAnimation
466   Записывает в NewModifier->StartTime значение InStartTime
467   Записывает в NewModifier->EndTime значение InEndTime
468   Записывает в NewModifier->WarpTargetName значение InWarpTargetName
469   Записывает в NewModifier->WarpPointAnimProvider значение InWarpPointAnimProvider
470   Записывает в NewModifier->WarpPointAnimTransform значение InWarpPointAnimTransform
471   Записывает в NewModifier->WarpPointAnimBoneName значение InWarpPointAnimBoneName
472   Записывает в NewModifier->bWarpTranslation значение bInWarpTranslation
473   Записывает в NewModifier->bIgnoreZAxis значение bInIgnoreZAxis
474   Записывает в NewModifier->bWarpRotation значение bInWarpRotation
475   Записывает в NewModifier->bWarpIKBones значение bInWarpIKBones
476   Записывает в NewModifier->IKBones значение InIKBones
478   Вызывает InMotionWarpingComp->AddModifier(NewModifier)
480   Возвращает NewModifier
483 Возвращает nullptr
```

<a id="sym-82417"></a>

## URootMotionModifier_PrecomputedWarp::URootMotionModifier_PrecomputedWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_PrecomputedWarp.cpp, строка 28 · function

```
URootMotionModifier_PrecomputedWarp::URootMotionModifier_PrecomputedWarp(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–31

```
29 Инициализирует — : Super(ObjectInitializer)
30 Пустое тело функции.
```

<a id="sym-82418"></a>

## __anon354140240111::ExtractRootMotionHelper

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_PrecomputedWarp.cpp, строка 38 · function

```
FTransform __anon354140240111::ExtractRootMotionHelper(const UAnimSequenceBase * AnimationAsset,float CurrentTime,float DeltaTime,bool bLoop)
```

AST · строки 38–49

```
40 Объявляет — const FAnimExtractContext Context(static_cast<double>(CurrentTime), true, FDeltaTimeRecord(DeltaTime), bLoop);
41 Если (const UAnimMontage* Montage = Cast<UAnimMontage>(AnimationAsset))
43   Возвращает Montage->ExtractRootMotionFromTrackRange(CurrentTime, CurrentTime + DeltaTime, Context)
45 Иначе
47   Возвращает AnimationAsset->ExtractRootMotion(Context)
```

<a id="sym-82419"></a>

## __anon354140240111::GetTransformForFrame

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_PrecomputedWarp.cpp, строка 51 · function

```
void __anon354140240111::GetTransformForFrame(float Frame,const TArray<FTransform> & Trajectory,FTransform & OutTransform)
```

AST с фрагментами · строки 51–61

```
53 Вызывает check(!Trajectory.IsEmpty())
55 Объявляет — int32 LowerFrame = FMath::Clamp(floor(Frame), 0, Trajectory.Num() -1);
56 Объявляет — int32 UpperFrame = FMath::Min(Trajectory.Num() -1 , LowerFrame + 1);
57 Объявляет — float Alpha = Frame - LowerFrame;
59 Записывает в OutTransform значение Trajectory[LowerFrame]
60 Вызывает OutTransform.BlendWith(Trajectory[UpperFrame], Alpha)
```

<a id="sym-82420"></a>

## __anon354140240111::SampleCurve

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_PrecomputedWarp.cpp, строка 63 · function

```
float __anon354140240111::SampleCurve(float SampleTime,float StartTime,float EndTime,const TArray<float> & CurveData)
```

AST с фрагментами · строки 63–82

```
65 Вызывает check(!CurveData.IsEmpty())
67 Если (SampleTime <= StartTime)
69   Возвращает 0.0f
71 Если (SampleTime >= EndTime)
73   Возвращает 1.0
77 Объявляет — const int StartFrame = FMath::Clamp(round(StartTime / SamplingFrameTime), 0, CurveData.Num()-1);
78 Объявляет — const int EndFrame = FMath::Clamp(round(EndTime / SamplingFrameTime), 0, CurveData.Num()-1);
79 Объявляет — const int SampleFrame = FMath::Clamp(round(SampleTime / SamplingFrameTime), 0, CurveData.Num()-1);
81 Возвращает (CurveData[SampleFrame] - CurveData[StartFrame])/(CurveData[EndFrame] - CurveData[StartFrame])
```

<a id="sym-82421"></a>

## URootMotionModifier_PrecomputedWarp::GetWeight

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_PrecomputedWarp.cpp, строка 85 · function

```
float URootMotionModifier_PrecomputedWarp::GetWeight(float CurrentTime,const FPrecomputedWarpCurve & WarpCurve) const
```

AST · строки 85–139

```
87 Объявляет — float Result;
89 Если (WarpCurve.CurveType == EPrecomputedWarpWeightCurveType::FromRootMotionTranslation && !AnimTrajectoryData.TranslationCurve.IsEmpty())
91   Объявляет — const float Duration = (EndTime - StartTime);
92   Объявляет — const float StartCurveSampleTime = FMath::Max(WarpCurve.StartRatio * Duration, ActualStartTime) - ActualStartTime;
93   Возвращает SampleCurve(CurrentTime - ActualStartTime, StartCurveSampleTime, WarpCurve.EndRatio * Duration - ActualStartTime, AnimTrajectoryData.TranslationCurve)
95 Иначе
95   Если (WarpCurve.CurveType == EPrecomputedWarpWeightCurveType::FromRootMotionRotation && !AnimTrajectoryData.RotationCurve.IsEmpty())
97     Объявляет — const float Duration = (EndTime - StartTime);
98     Объявляет — const float StartCurveSampleTime = FMath::Max(WarpCurve.StartRatio * Duration, ActualStartTime) - ActualStartTime;
99     Возвращает SampleCurve(CurrentTime - ActualStartTime, StartCurveSampleTime, WarpCurve.EndRatio * Duration - ActualStartTime, AnimTrajectoryData.RotationCurve)
101   Иначе
103     Объявляет — const float StartTimeWithRatio = FMath::Max(FMath::Lerp(StartTime, EndTime, WarpCurve.StartRatio), ActualStartTime);
104     Объявляет — const float EndTimeWithRatio = FMath::Lerp(StartTime, EndTime, WarpCurve.EndRatio);
106     Объявляет — float CurrentRelativeTime;
107     Если (StartTimeWithRatio < EndTimeWithRatio - UE_SMALL_NUMBER)
109       Записывает в CurrentRelativeTime значение FMath::Clamp((CurrentTime - StartTimeWithRatio) / (EndTimeWithRatio - StartTimeWithRatio), 0, 1)
111     Иначе
113       Записывает в CurrentRelativeTime значение 1.f
116     Выбор ветви — switch(WarpCurve.CurveType)
118       Ветка EPrecomputedWarpWeightCurveType::EaseIn
119         Записывает в Result значение CubicEaseIn(CurrentRelativeTime)
120         Выходит из ближайшего цикла или switch — break;
121       Ветка EPrecomputedWarpWeightCurveType::EaseOut
122         Записывает в Result значение CubicEaseOut(CurrentRelativeTime)
123         Выходит из ближайшего цикла или switch — break;
124       Ветка EPrecomputedWarpWeightCurveType::EaseInOut
125         Записывает в Result значение CubicEaseInOut(CurrentRelativeTime)
126         Выходит из ближайшего цикла или switch — break;
127       Ветка EPrecomputedWarpWeightCurveType::Instant
128         Записывает в Result значение 1.f
129         Выходит из ближайшего цикла или switch — break;
130       Ветка EPrecomputedWarpWeightCurveType::DoNotWarp
131         Записывает в Result значение 0.f
132         Выходит из ближайшего цикла или switch — break;
133       Ветка default
134         Записывает в Result значение CurrentRelativeTime
138 Возвращает Result
```

<a id="sym-82422"></a>

## URootMotionModifier_PrecomputedWarp::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_PrecomputedWarp.cpp, строка 141 · function

```
FTransform URootMotionModifier_PrecomputedWarp::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

AST · строки 141–412

```
143 Объявляет — float CurrentTime = CurrentPosition;
144 Объявляет — URootMotionModifier_PrecomputedWarp* AlignmentNotify = this;
145 Объявляет — const UAnimSequenceBase* AnimationAsset = Animation.Get();
147 Объявляет — const UMotionWarpingBaseAdapter* OwnerAdapter = GetOwnerAdapter();
148 Объявляет — const AActor* OwnerAsActor = nullptr;
150 Объявляет — FTransform CurrentTransform;
151 Объявляет — FQuat MeshOffsetRotation;
152 Объявляет — UObject* VLogObject = this;
154 Если (OwnerAdapter)
156   Записывает в MeshOffsetRotation значение OwnerAdapter->GetBaseVisualRotationOffset()
157   Объявляет — FVector CurrentLocation = OwnerAdapter->GetVisualRootLocation();
158   Объявляет — FQuat CurrentRotation = OwnerAdapter->GetActor()->GetActorQuat() * MeshOffsetRotation;
159   Записывает в CurrentTransform значение FTransform(CurrentRotation, CurrentLocation)
160   Записывает в VLogObject значение OwnerAdapter->GetActor()
163 Если (bFirstFrame)
165   Записывает в bFirstFrame значение false
167   Записывает в ActualStartTime значение CurrentTime
168   Записывает в RoundedEndTime значение ActualStartTime + FMath::CeilToDouble((EndTime - ActualStartTime) / SamplingFrameTime) * SamplingFrameTime
170   Записывает в TargetTransform значение FTransform(GetTargetRotation() * MeshOffsetRotation, GetTargetLocation())
173   Объявляет — const float PredictionDelta = RoundedEndTime - CurrentTime;
175   Записывает в TargetTransform значение AlignmentNotify->AlignOffset * TargetTransform
177   Если (AlignmentNotify->bForceTargetTransformUpright)
179     Объявляет — FRotator Rotation = TargetTransform.GetRotation().Rotator();
180     Записывает в Rotation.Roll значение 0
181     Записывает в Rotation.Pitch значение 0
182     Вызывает TargetTransform.SetRotation(Rotation.Quaternion())
185   Объявляет — static const FBox UnitBox(FVector(-10, -10, -10), FVector(10, 10, 10));
186   Вызывает UE_VLOG_OBOX(VLogObject, "Alignment", Display, UnitBox, TargetTransform.ToMatrixWithScale(), FColor::Blue, TEXT(""))
188   Записывает в StartingRootTransform значение CurrentTransform
192   Объявляет — int NumFrames = 1 + (RoundedEndTime - ActualStartTime) / SamplingFrameTime;
194   Если (NumFrames <= 0)
196     Возвращает InRootMotion
199   Вызывает AnimTrajectoryData.Trajectory.SetNum(NumFrames)
200   Вызывает AnimTrajectoryData.TranslationCurve.SetNum(NumFrames)
201   Вызывает AnimTrajectoryData.RotationCurve.SetNum(NumFrames)
203   Объявляет — float SteeringAngleThreshold = FMath::DegreesToRadians(AlignmentNotify->SteeringSettings.AngleThreshold);
205   Объявляет — FTransform PredictedTransform;
206   Объявляет — float PredictionTime = CurrentTime;
208   Записывает в AnimTrajectoryData.Trajectory[0] значение PredictedTransform
209   Обновляет PredictionTime операцией += с SamplingFrameTime
210   Записывает в AnimTrajectoryData.TranslationCurve[0] значение 0
212   Цикл — for(int i=1;i<NumFrames; i++)
214     Объявляет — FTransform RootMotionThisFrame = ExtractRootMotionHelper(AnimationAsset, PredictionTime, SamplingFrameTime, false);
216     Записывает в PredictedTransform значение RootMotionThisFrame * PredictedTransform
217     Записывает в AnimTrajectoryData.Trajectory[i] значение PredictedTransform
218     Обновляет PredictionTime операцией += с SamplingFrameTime
220     Записывает в AnimTrajectoryData.TranslationCurve[i] значение RootMotionThisFrame.GetTranslation().Length() + AnimTrajectoryData.TranslationCurve[i-1]
221     Записывает в AnimTrajectoryData.RotationCurve[i] значение fabs(RootMotionThisFrame.GetRotation().GetAngle()) + AnimTrajectoryData.RotationCurve[i-1]
225   Если (AnimTrajectoryData.TranslationCurve.Last() < UE_SMALL_NUMBER)
227     Вызывает AnimTrajectoryData.TranslationCurve.Reset()
229   Иначе
231     Перебор — for(float& Value : AnimTrajectoryData.TranslationCurve)
233       Обновляет Value операцией /= с AnimTrajectoryData.TranslationCurve.Last()
237   Если (AnimTrajectoryData.RotationCurve.Last() < UE_SMALL_NUMBER)
239     Вызывает AnimTrajectoryData.RotationCurve.Reset()
241   Иначе
243     Перебор — for(float& Value : AnimTrajectoryData.RotationCurve)
245       Обновляет Value операцией /= с AnimTrajectoryData.RotationCurve.Last()
249   Объявляет — FVector UnWarpedPreviousPosition;
250   Объявляет — FVector WarpedPreviousPosition;
252   Если (AlignmentNotify->bEnableSteering && AlignmentNotify->SteeringSettings.bEnableSmoothing)
254     Записывает в FilteredSteeringTarget значение FQuat::Identity
255     Вызывает TargetSmoothingState.Reset()
257     Записывает в FilteredSteeringTarget значение UKismetMathLibrary::QuaternionSpringInterp(FilteredSteeringTarget, FQuat::Identity, TargetSmoothingState, AlignmentNotify->SteeringSettings.SmoothStiffness, AlignmentNotify->SteeringSettings.SmoothDamping, DeltaSeconds, 1, 0, true)
261   Вызывает WarpedTrajectory.SetNum(AnimTrajectoryData.Trajectory.Num())
263   Объявляет — FVector MovementDirection = CurrentTransform.GetRotation().GetRightVector();
265   Объявляет — FTransform InverseLastFrame = AnimTrajectoryData.Trajectory.Last().Inverse();
267   Цикл — for(int i=0;i<NumFrames; i++)
269     Объявляет — FTransform TransformFromRoot = AnimTrajectoryData.Trajectory[i] * CurrentTransform;
270     Объявляет — FTransform TransformFromTarget = AnimTrajectoryData.Trajectory[i] * InverseLastFrame * TargetTransform;
272     Объявляет — FVector OldPosition = TransformFromRoot.GetTranslation();
273     Объявляет — FVector UnWarpedDelta = OldPosition - UnWarpedPreviousPosition;
274     Записывает в UnWarpedPreviousPosition значение OldPosition
276     Объявляет — FVector NewPosition = OldPosition;
278     Если (AlignmentNotify->bSeparateTranslationCurves)
280       Объявляет — float InMovementDirectionWeight = GetWeight(ActualStartTime + SamplingFrameTime*i, AlignmentNotify->TranslationWarpingCurve_InMovementDirection);
281       Объявляет — float OutOfMovementDirectionWeight = GetWeight(ActualStartTime + SamplingFrameTime*i, AlignmentNotify->TranslationWarpingCurve_OutOfMovementDirection);
283       Объявляет — FVector Delta = TransformFromTarget.GetTranslation() - OldPosition;
284       Объявляет — FVector InMovementDirectionDelta = MovementDirection * Delta.Dot(MovementDirection);
285       Объявляет — FVector OutOfMovementDirectionDelta = Delta - InMovementDirectionDelta;
287       Записывает в NewPosition значение OldPosition + InMovementDirectionDelta * InMovementDirectionWeight + OutOfMovementDirectionDelta * OutOfMovementDirectionWeight
289     Иначе
291       Объявляет — float WarpWeight = GetWeight(ActualStartTime + SamplingFrameTime*i, AlignmentNotify->TranslationWarpingCurve);
292       Записывает в NewPosition значение FMath::Lerp(OldPosition, TransformFromTarget.GetTranslation(), WarpWeight)
295     Объявляет — FVector WarpedDelta = NewPosition - WarpedPreviousPosition;
296     Записывает в WarpedPreviousPosition значение NewPosition
298     Вызывает WarpedTrajectory[i].SetTranslation(NewPosition)
299     Вызывает WarpedTrajectory[i].SetRotation(TransformFromRoot.GetRotation())
301     Если (i > 0 && AlignmentNotify->bEnableSteering)
303       Объявляет — FQuat OldRotation = TransformFromRoot.GetRotation();
304       Объявляет — FQuat DirectionChange = FQuat::FindBetweenVectors(FVector(UnWarpedDelta.X, UnWarpedDelta.Y, 0) , FVector(WarpedDelta.X, WarpedDelta.Y, 0));
306       Если (AlignmentNotify->SteeringSettings.bEnableSmoothing)
308         Если (DirectionChange.GetAngle() < SteeringAngleThreshold)
310           Записывает в FilteredSteeringTarget значение UKismetMathLibrary::QuaternionSpringInterp(FilteredSteeringTarget, DirectionChange, TargetSmoothingState, AlignmentNotify->SteeringSettings.SmoothStiffness, AlignmentNotify->SteeringSettings.SmoothDamping, DeltaSeconds, 1, 0, true)
314         Записывает в DirectionChange значение FilteredSteeringTarget
315         Вызывает WarpedTrajectory[i].SetRotation(OldRotation*DirectionChange)
317       Иначе
319         Если (DirectionChange.GetAngle() < SteeringAngleThreshold)
321           Вызывает WarpedTrajectory[i].SetRotation(OldRotation*DirectionChange)
328   Цикл — for(int i=0;i<NumFrames; i++)
330     Объявляет — float WarpWeight = GetWeight(ActualStartTime + SamplingFrameTime*i, AlignmentNotify->RotationWarpingCurve);
332     Объявляет — FQuat OldRotation = WarpedTrajectory[i].GetRotation();
333     Объявляет — FTransform TransformFromTarget = AnimTrajectoryData.Trajectory[i] * InverseLastFrame * TargetTransform;
335     Вызывает WarpedTrajectory[i].SetRotation(FQuat::Slerp(OldRotation, TransformFromTarget.GetRotation(), WarpWeight))
339 Если (!WarpedTrajectory.IsEmpty())
341   Объявляет — float Frame = (CurrentTime + DeltaSeconds - ActualStartTime) / SamplingFrameTime;
343   Если (PreviousFrame < WarpedTrajectory.Num() - 1)
345     Объявляет — FTransform WorldTransform;
347     Если (Frame > WarpedTrajectory.Num()-1)
350       Объявляет — float PostAlignmentTime = (Frame - (WarpedTrajectory.Num() - 1)) * SamplingFrameTime;
351       Объявляет — FTransform PostAlignmentRootMotion = ExtractRootMotionHelper(AnimationAsset, RoundedEndTime, PostAlignmentTime, false);
352       Вызывает GetTransformForFrame(Frame, WarpedTrajectory, WorldTransform)
353       Записывает в WorldTransform значение PostAlignmentRootMotion * WarpedTrajectory.Last()
355     Иначе
357       Вызывает GetTransformForFrame(Frame, WarpedTrajectory, WorldTransform)
360     Объявляет — FTransform OutRootMotion;
362     Если (AlignmentNotify->UpdateMode == EPrecomputedWarpUpdateMode::World)
364       Записывает в OutRootMotion значение WorldTransform.GetRelativeTransform(CurrentTransform)
366     Иначе
368       Объявляет — FTransform PrevTransform;
369       Вызывает GetTransformForFrame(PreviousFrame, WarpedTrajectory, PrevTransform)
370       Записывает в OutRootMotion значение WorldTransform.GetRelativeTransform(PrevTransform)
374     Объявляет — FTransform PreviousTransform = AnimTrajectoryData.Trajectory[0] * StartingRootTransform;
375     Цикл — for(int i=1;i<AnimTrajectoryData.Trajectory.Num(); i++)
377       Объявляет — FTransform TransformFromRoot = AnimTrajectoryData.Trajectory[i] * StartingRootTransform;
378       Вызывает UE_VLOG_SEGMENT(VLogObject, "Alignment", Display, PreviousTransform.GetLocation(), TransformFromRoot.GetLocation(), i%2 == 0 ? FColor::Yellow : FColor::Red, TEXT(""))
379       Записывает в PreviousTransform значение TransformFromRoot
383     Объявляет — FTransform InverseLastFrame = AnimTrajectoryData.Trajectory.Last().Inverse();
384     Записывает в PreviousTransform значение AnimTrajectoryData.Trajectory[0] * InverseLastFrame * TargetTransform
385     Цикл — for(int i=1;i<AnimTrajectoryData.Trajectory.Num(); i++)
387       Объявляет — FTransform TransformFromTarget = AnimTrajectoryData.Trajectory[i] * InverseLastFrame * TargetTransform;
388       Вызывает UE_VLOG_SEGMENT(VLogObject, "Alignment", Display, PreviousTransform.GetLocation(), TransformFromTarget.GetLocation(), i%2 == 0 ? FColor::Yellow : FColor::Red, TEXT(""))
389       Записывает в PreviousTransform значение TransformFromTarget
393     Цикл — for(int i=1; i<WarpedTrajectory.Num(); i++)
395       Вызывает UE_VLOG_SEGMENT(VLogObject, "Alignment", Display, WarpedTrajectory[i-1].GetLocation(), WarpedTrajectory[i].GetLocation(), i%2 == 0 ? FColor::Green : FColor::Blue, TEXT(""))
399     Вызывает UE_VLOG_SPHERE(VLogObject, "Alignment", Display, CurrentTransform.GetLocation(), 1, FColor::Green, TEXT(""))
402     Вызывает UE_VLOG_SPHERE(VLogObject, "Alignment", Display, WorldTransform.GetLocation(), 1, FColor::Red, TEXT(""))
404     Записывает в PreviousFrame значение Frame
406     Возвращает OutRootMotion
411 Возвращает InRootMotion
```

<a id="sym-82423"></a>

## URootMotionModifier_PrecomputedWarp::GetSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_PrecomputedWarp.cpp, строка 414 · function

```
TSharedPtr<FRootMotionModifierSwapState> URootMotionModifier_PrecomputedWarp::GetSwapState() const
```

AST · строки 414–419

```
416 Объявляет — TSharedPtr<FRootMotionModifierSwapState> Result = MakeShared<FRootMotionModifier_PrecomputedWarpSwapState>();
417 Вызывает PopulateSwapState(Result)
418 Возвращает Result
```

<a id="sym-82424"></a>

## URootMotionModifier_PrecomputedWarp::PopulateSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_PrecomputedWarp.cpp, строка 421 · function

```
void URootMotionModifier_PrecomputedWarp::PopulateSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState) const
```

AST · строки 421–437

```
423 Вызывает Super::PopulateSwapState(InSwapState)
425 Объявляет — TSharedPtr<FRootMotionModifier_PrecomputedWarpSwapState> PrecomputedWarpSwapState = StaticCastSharedPtr<FRootMotionModifier_PrecomputedWarpSwapState>(InSwapState);
427 Записывает в PrecomputedWarpSwapState->bFirstFrame значение bFirstFrame
428 Записывает в PrecomputedWarpSwapState->ActualStartTime значение ActualStartTime
429 Записывает в PrecomputedWarpSwapState->RoundedEndTime значение RoundedEndTime
430 Записывает в PrecomputedWarpSwapState->PreviousFrame значение PreviousFrame
431 Записывает в PrecomputedWarpSwapState->StartingRootTransform значение StartingRootTransform
432 Записывает в PrecomputedWarpSwapState->TargetTransform значение TargetTransform
433 Записывает в PrecomputedWarpSwapState->FilteredSteeringTarget значение FilteredSteeringTarget
434 Записывает в PrecomputedWarpSwapState->TargetSmoothingState значение TargetSmoothingState
435 Записывает в PrecomputedWarpSwapState->WarpedTrajectory значение WarpedTrajectory
436 Записывает в PrecomputedWarpSwapState->AnimTrajectoryData значение AnimTrajectoryData
```

<a id="sym-82425"></a>

## URootMotionModifier_PrecomputedWarp::RestoreFromSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_PrecomputedWarp.cpp, строка 439 · function

```
void URootMotionModifier_PrecomputedWarp::RestoreFromSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState)
```

AST · строки 439–455

```
441 Вызывает Super::RestoreFromSwapState(InSwapState)
443 Объявляет — TSharedPtr<FRootMotionModifier_PrecomputedWarpSwapState> PrecomputedWarpSwapState = StaticCastSharedPtr<FRootMotionModifier_PrecomputedWarpSwapState>(InSwapState);
445 Записывает в bFirstFrame значение PrecomputedWarpSwapState->bFirstFrame
446 Записывает в ActualStartTime значение PrecomputedWarpSwapState->ActualStartTime
447 Записывает в RoundedEndTime значение PrecomputedWarpSwapState->RoundedEndTime
448 Записывает в PreviousFrame значение PrecomputedWarpSwapState->PreviousFrame
449 Записывает в StartingRootTransform значение PrecomputedWarpSwapState->StartingRootTransform
450 Записывает в TargetTransform значение PrecomputedWarpSwapState->TargetTransform
451 Записывает в FilteredSteeringTarget значение PrecomputedWarpSwapState->FilteredSteeringTarget
452 Записывает в TargetSmoothingState значение PrecomputedWarpSwapState->TargetSmoothingState
453 Записывает в WarpedTrajectory значение PrecomputedWarpSwapState->WarpedTrajectory
454 Записывает в AnimTrajectoryData значение PrecomputedWarpSwapState->AnimTrajectoryData
```

<a id="sym-82426"></a>

## URootMotionModifier_SkewWarp::URootMotionModifier_SkewWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_SkewWarp.cpp, строка 26 · function

```
URootMotionModifier_SkewWarp::URootMotionModifier_SkewWarp(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–29

```
27 Инициализирует — : Super(ObjectInitializer)
28 Пустое тело функции.
```

<a id="sym-82427"></a>

## URootMotionModifier_SkewWarp::WarpTranslation

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_SkewWarp.cpp, строка 31 · function

```
FVector URootMotionModifier_SkewWarp::WarpTranslation(const FTransform & CurrentTransform,const FVector & DeltaTranslation,const FVector & TotalTranslation,const FVector & TargetLocation)
```

AST · строки 31–135

```
33 Если (!DeltaTranslation.IsNearlyZero())
35   Объявляет — const FQuat CurrentRotation = CurrentTransform.GetRotation();
36   Объявляет — const FVector CurrentLocation = CurrentTransform.GetLocation();
37   Объявляет — const FVector FutureLocation = CurrentLocation + TotalTranslation;
38   Объявляет — const FVector CurrentToWorldOffset = TargetLocation - CurrentLocation;
39   Объявляет — const FVector CurrentToRootOffset = FutureLocation - CurrentLocation;
42   Объявляет — FVector ToRootNormalized = CurrentToRootOffset.GetSafeNormal();
44   Объявляет — float BestMatchDot = FMath::Abs(FVector::DotProduct(ToRootNormalized, CurrentRotation.GetAxisX()));
45   Объявляет — FMatrix ToRootSyncSpace = FRotationMatrix::MakeFromXZ(ToRootNormalized, CurrentRotation.GetAxisZ());
47   Объявляет — float ZDot = FMath::Abs(FVector::DotProduct(ToRootNormalized, CurrentRotation.GetAxisZ()));
48   Если (ZDot > BestMatchDot)
50     Записывает в ToRootSyncSpace значение FRotationMatrix::MakeFromXZ(ToRootNormalized, CurrentRotation.GetAxisX())
51     Записывает в BestMatchDot значение ZDot
54   Объявляет — float YDot = FMath::Abs(FVector::DotProduct(ToRootNormalized, CurrentRotation.GetAxisY()));
55   Если (YDot > BestMatchDot)
57     Записывает в ToRootSyncSpace значение FRotationMatrix::MakeFromXZ(ToRootNormalized, CurrentRotation.GetAxisZ())
61   Объявляет — const FVector RootMotionInSyncSpace = ToRootSyncSpace.InverseTransformVector(DeltaTranslation);
62   Объявляет — const FVector CurrentToWorldSync = ToRootSyncSpace.InverseTransformVector(CurrentToWorldOffset);
63   Объявляет — const FVector CurrentToRootMotionSync = ToRootSyncSpace.InverseTransformVector(CurrentToRootOffset);
65   Объявляет — FVector CurrentToWorldSyncNorm = CurrentToWorldSync;
66   Вызывает CurrentToWorldSyncNorm.Normalize()
68   Объявляет — FVector CurrentToRootMotionSyncNorm = CurrentToRootMotionSync;
69   Вызывает CurrentToRootMotionSyncNorm.Normalize()
72   Объявляет — FVector FlatToWorld = FVector(CurrentToWorldSyncNorm.X, CurrentToWorldSyncNorm.Y, 0.0f);
73   Вызывает FlatToWorld.Normalize()
74   Объявляет — FVector FlatToRoot = FVector(CurrentToRootMotionSyncNorm.X, CurrentToRootMotionSyncNorm.Y, 0.0f);
75   Вызывает FlatToRoot.Normalize()
76   Объявляет — float AngleAboutZ = FMath::Acos(FVector::DotProduct(FlatToWorld, FlatToRoot));
77   Объявляет — float AngleAboutZNorm = FMath::DegreesToRadians(FRotator::NormalizeAxis(FMath::RadiansToDegrees(AngleAboutZ)));
78   Если (FlatToWorld.Y < 0.0f)
80     Обновляет AngleAboutZNorm операцией *= с -1.0f
84   Объявляет — FVector ToWorldNoY = FVector(CurrentToWorldSyncNorm.X, 0.0f, CurrentToWorldSyncNorm.Z);
85   Вызывает ToWorldNoY.Normalize()
86   Объявляет — FVector ToRootNoY = FVector(CurrentToRootMotionSyncNorm.X, 0.0f, CurrentToRootMotionSyncNorm.Z);
87   Вызывает ToRootNoY.Normalize()
88   Объявляет — const float AngleAboutY = FMath::Acos(FVector::DotProduct(ToWorldNoY, ToRootNoY));
89   Объявляет — float AngleAboutYNorm = FMath::DegreesToRadians(FRotator::NormalizeAxis(FMath::RadiansToDegrees(AngleAboutY)));
90   Если (ToWorldNoY.Z < 0.0f)
92     Обновляет AngleAboutYNorm операцией *= с -1.0f
95   Объявляет — FVector SkewedRootMotion = FVector::ZeroVector;
96   Объявляет — float ProjectedScale = FVector::DotProduct(CurrentToWorldSync, CurrentToRootMotionSyncNorm) / CurrentToRootMotionSync.Size();
97   Если (ProjectedScale != 0.0f)
99     Объявляет — FMatrix ScaleMatrix;
100     Вызывает ScaleMatrix.SetIdentity()
101     Вызывает ScaleMatrix.SetAxis(0, FVector(ProjectedScale, 0.0f, 0.0f))
102     Вызывает ScaleMatrix.SetAxis(1, FVector(0.0f, 1.0f, 0.0f))
103     Вызывает ScaleMatrix.SetAxis(2, FVector(0.0f, 0.0f, 1.0f))
105     Объявляет — FMatrix ShearXAlongYMatrix;
106     Вызывает ShearXAlongYMatrix.SetIdentity()
107     Вызывает ShearXAlongYMatrix.SetAxis(0, FVector(1.0f, FMath::Tan(AngleAboutZNorm), 0.0f))
108     Вызывает ShearXAlongYMatrix.SetAxis(1, FVector(0.0f, 1.0f, 0.0f))
109     Вызывает ShearXAlongYMatrix.SetAxis(2, FVector(0.0f, 0.0f, 1.0f))
111     Объявляет — FMatrix ShearXAlongZMatrix;
112     Вызывает ShearXAlongZMatrix.SetIdentity()
113     Вызывает ShearXAlongZMatrix.SetAxis(0, FVector(1.0f, 0.0f, FMath::Tan(AngleAboutYNorm)))
114     Вызывает ShearXAlongZMatrix.SetAxis(1, FVector(0.0f, 1.0f, 0.0f))
115     Вызывает ShearXAlongZMatrix.SetAxis(2, FVector(0.0f, 0.0f, 1.0f))
117     Объявляет — FMatrix ScaledSkewMatrix = ScaleMatrix * ShearXAlongYMatrix * ShearXAlongZMatrix;
120     Записывает в SkewedRootMotion значение ScaledSkewMatrix.TransformVector(RootMotionInSyncSpace)
122   Иначе
122     Если (!CurrentToRootMotionSync.IsZero() && !CurrentToWorldSync.IsZero() && !RootMotionInSyncSpace.IsZero())
125       Объявляет — const float Scale = CurrentToWorldSync.Size() / CurrentToRootMotionSync.Size();
126       Объявляет — const float StepTowardTarget = RootMotionInSyncSpace.ProjectOnTo(RootMotionInSyncSpace).Size();
127       Записывает в SkewedRootMotion значение CurrentToWorldSyncNorm * (Scale * StepTowardTarget)
131   Возвращает ToRootSyncSpace.TransformVector(SkewedRootMotion)
134 Возвращает FVector::ZeroVector
```

<a id="sym-82428"></a>

## URootMotionModifier_SkewWarp::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_SkewWarp.cpp, строка 137 · function

```
FTransform URootMotionModifier_SkewWarp::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

AST · строки 137–274

```
139 Объявляет — const UMotionWarpingBaseAdapter* OwnerAdapter = GetOwnerAdapter();
141 Если (!OwnerAdapter)
143   Возвращает InRootMotion
146 Объявляет — FTransform FinalRootMotion = InRootMotion;
148 Объявляет — const FTransform RootMotionTotal = UMotionWarpingUtilities::ExtractRootMotionFromAnimation(Animation.Get(), PreviousPosition, EndTime);
149 Объявляет — const FTransform RootMotionDelta = UMotionWarpingUtilities::ExtractRootMotionFromAnimation(Animation.Get(), PreviousPosition, FMath::Min(CurrentPosition, EndTime));
151 Объявляет — FTransform ExtraRootMotion = FTransform::Identity;
152 Если (CurrentPosition > EndTime)
154   Записывает в ExtraRootMotion значение UMotionWarpingUtilities::ExtractRootMotionFromAnimation(Animation.Get(), EndTime, CurrentPosition)
157 Если (bWarpTranslation)
159   Если (bRootMotionPaused)
161     Вызывает FinalRootMotion.SetTranslation(FVector::ZeroVector)
163   Иначе
163     Если (!bWarpingPaused)
165       Объявляет — const FVector CurrentLocation = OwnerAdapter->GetVisualRootLocation();
166       Объявляет — const FQuat CurrentRotation = OwnerAdapter->GetCurrentRotation();
167       Объявляет — FVector MeshTranslationOffset = OwnerAdapter->GetBaseVisualTranslationOffset();
168       Если (!bWarpToFeetLocation)
170         Записывает в MeshTranslationOffset.Z значение 0.f
173       Объявляет — const FQuat MeshRotationOffset = OwnerAdapter->GetBaseVisualRotationOffset();
175       Объявляет — const FVector DeltaTranslation = RootMotionDelta.GetLocation();
176       Объявляет — const FVector TotalTranslation = RootMotionTotal.GetLocation();
178       Объявляет — FVector TargetLocation = GetTargetLocation();
179       Если (bIgnoreZAxis)
181         Записывает в TargetLocation.Z значение CurrentLocation.Z
186       Объявляет — constexpr double RootMotionThreshold = 2e-4;
189       Если (!TotalRootMotionWithinWindow.GetTranslation().IsNearlyZero(RootMotionThreshold))
191         Если (!DeltaTranslation.IsNearlyZero(RootMotionThreshold))
193           Объявляет — const FTransform MeshTransform = FTransform(MeshRotationOffset, MeshTranslationOffset) * OwnerAdapter->GetCurrentTransform();
194           Записывает в TargetLocation значение MeshTransform.InverseTransformPositionNoScale(TargetLocation) - RootMotionRemainingAfterNotify.GetTranslation()
196           Если (bIgnoreZAxis)
198             Записывает в TargetLocation.Z значение 0
201           Объявляет — FVector WarpedTranslation = WarpTranslation(FTransform::Identity, DeltaTranslation, TotalTranslation, TargetLocation) + ExtraRootMotion.GetLocation();
203           Если (MaxSpeedClampRatio > 0.0f)
205             Если (bIgnoreZAxis)
207               Объявляет — const float AnimationSpeed = DeltaTranslation.Size2D();
208               Записывает в WarpedTranslation значение WarpedTranslation.GetClampedToMaxSize2D(AnimationSpeed * MaxSpeedClampRatio)
210             Иначе
212               Объявляет — const float AnimationSpeed = DeltaTranslation.Size();
213               Записывает в WarpedTranslation значение WarpedTranslation.GetClampedToMaxSize(AnimationSpeed * MaxSpeedClampRatio)
216           Вызывает FinalRootMotion.SetTranslation(WarpedTranslation)
220       Иначе
222         Объявляет — const FVector DeltaToTarget = TargetLocation - CurrentLocation;
223         Если (DeltaToTarget.IsNearlyZero())
225           Вызывает FinalRootMotion.SetTranslation(FVector::ZeroVector)
227         Иначе
229           Объявляет — float Alpha = FMath::Clamp((CurrentPosition - ActualStartTime) / (EndTime - ActualStartTime), 0.f, 1.f);
230           Записывает в Alpha значение FAlphaBlend::AlphaToBlendOption(Alpha, AddTranslationEasingFunc, AddTranslationEasingCurve)
232           Объявляет — FVector NextLocation = FMath::Lerp<FVector, float>(StartTransform.GetLocation(), TargetLocation, Alpha);
233           Если (bIgnoreZAxis)
235             Записывает в NextLocation.Z значение CurrentLocation.Z
238           Объявляет — FVector FinalDeltaTranslation = (NextLocation - CurrentLocation);
239           Записывает в FinalDeltaTranslation значение (CurrentRotation.Inverse() * DeltaToTarget.ToOrientationQuat()).GetForwardVector() * FinalDeltaTranslation.Size()
240           Записывает в FinalDeltaTranslation значение MeshRotationOffset.UnrotateVector(FinalDeltaTranslation)
242           Вызывает FinalRootMotion.SetTranslation(FinalDeltaTranslation + ExtraRootMotion.GetLocation())
248 Если (bWarpRotation)
250   Объявляет — const FQuat WarpedRotation = ExtraRootMotion.GetRotation() * WarpRotation(RootMotionDelta, RootMotionTotal, DeltaSeconds);
251   Вызывает FinalRootMotion.SetRotation(WarpedRotation)
255 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
256   Объявляет — const int32 DebugLevel = FMotionWarpingCVars::CVarMotionWarpingDebug.GetValueOnAnyThread();
257   Если (DebugLevel == 1 || DebugLevel == 3)
259     Вызывает PrintLog(TEXT("SkewWarp"), InRootMotion, FinalRootMotion)
262   Если (DebugLevel == 2 || DebugLevel == 3)
264     Объявляет — const float DrawDebugDuration = FMotionWarpingCVars::CVarMotionWarpingDrawDebugDuration.GetValueOnGameThread();
266     Если (const AActor* OwnerAsActor = OwnerAdapter->GetActor())
268       Вызывает DrawDebugCoordinateSystem(OwnerAsActor->GetWorld(), GetTargetLocation(), GetTargetRotator(), 50.f, false, DrawDebugDuration, 0, 1.f)
273 Возвращает FinalRootMotion
```

<a id="sym-82429"></a>

## URootMotionModifier_SkewWarp::AddRootMotionModifierSkewWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_SkewWarp.cpp, строка 276 · function

```
URootMotionModifier_SkewWarp * URootMotionModifier_SkewWarp::AddRootMotionModifierSkewWarp(UMotionWarpingComponent * InMotionWarpingComp,const UAnimSequenceBase * InAnimation,float InStartTime,float InEndTime,FName InWarpTargetName,EWarpPointAnimProvider InWarpPointAnimProvider,FTransform InWarpPointAnimTransform,FName InWarpPointAnimBoneName,bool bInWarpTranslation,bool bInIgnoreZAxis,bool bInWarpRotation,EMotionWarpRotationType InRotationType,EMotionWarpRotationMethod InRotationMethod,float InWarpRotationTimeMultiplier,float InWarpMaxRotationRate)
```

AST · строки 276–304

```
280 Если (ensureAlways(InMotionWarpingComp))
282   Объявляет — URootMotionModifier_SkewWarp* NewModifier = NewObject<URootMotionModifier_SkewWarp>(InMotionWarpingComp);
283   Записывает в NewModifier->Animation значение InAnimation
284   Записывает в NewModifier->StartTime значение InStartTime
285   Записывает в NewModifier->EndTime значение InEndTime
286   Записывает в NewModifier->WarpTargetName значение InWarpTargetName
287   Записывает в NewModifier->WarpPointAnimProvider значение InWarpPointAnimProvider
288   Записывает в NewModifier->WarpPointAnimTransform значение InWarpPointAnimTransform
289   Записывает в NewModifier->WarpPointAnimBoneName значение InWarpPointAnimBoneName
290   Записывает в NewModifier->bWarpTranslation значение bInWarpTranslation
291   Записывает в NewModifier->bIgnoreZAxis значение bInIgnoreZAxis
292   Записывает в NewModifier->bWarpRotation значение bInWarpRotation
293   Записывает в NewModifier->RotationType значение InRotationType
294   Записывает в NewModifier->RotationMethod значение InRotationMethod
295   Записывает в NewModifier->WarpRotationTimeMultiplier значение InWarpRotationTimeMultiplier
296   Записывает в NewModifier->WarpMaxRotationRate значение InWarpMaxRotationRate
298   Вызывает InMotionWarpingComp->AddModifier(NewModifier)
300   Возвращает NewModifier
303 Возвращает nullptr
```

<a id="sym-82430"></a>

## URootMotionModifier_SkewWarp::GetDebugWarpPointTransform

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_SkewWarp.cpp, строка 308 · function

```
FTransform URootMotionModifier_SkewWarp::GetDebugWarpPointTransform(USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * InAnimation,const UMirrorDataTable * MirrorTable,const float NotifyEndTime) const
```

AST · строки 308–344

```
310 Объявляет — FTransform WarpPointTransform = FTransform::Identity;
311 Если (WarpPointAnimProvider == EWarpPointAnimProvider::None)
313   Записывает в WarpPointTransform значение UE::Anim::ExtractRootMotionFromAnimationAsset(InAnimation, MirrorTable, 0.0, NotifyEndTime)
315 Иначе
315   Если (WarpPointAnimProvider == EWarpPointAnimProvider::Static)
320     Объявляет — const FTransform FirstFrameTransform = UE::Anim::ExtractRootTransformFromAnimationAsset(InAnimation, 0.0f);
321     Записывает в WarpPointTransform значение WarpPointAnimTransform * FirstFrameTransform.Inverse()
323   Иначе
323     Если (WarpPointAnimProvider == EWarpPointAnimProvider::Bone)
325       Если (const UAnimInstance* AnimInstance = MeshComp->GetAnimInstance())
327         Объявляет — const FBoneContainer& FullBoneContainer = AnimInstance->GetRequiredBones();
328         Объявляет — const int32 BoneIndex = FullBoneContainer.GetPoseBoneIndexForBoneName(WarpPointAnimBoneName);
329         Если (BoneIndex != INDEX_NONE)
331           Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray = { 0, (FBoneIndexType)BoneIndex };
332           Вызывает FullBoneContainer.GetReferenceSkeleton().EnsureParentsExistAndSort(RequiredBoneIndexArray)
334           Объявляет — const FBoneContainer LimitedBoneContainer(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *FullBoneContainer.GetAsset());
336           Объявляет — FCSPose<FCompactPose> Pose;
337           Вызывает UMotionWarpingUtilities::ExtractComponentSpacePose(InAnimation, LimitedBoneContainer, NotifyEndTime, false, Pose)
339           Записывает в WarpPointTransform значение Pose.GetComponentSpaceTransform(FCompactPoseBoneIndex(1))
343 Возвращает WarpPointTransform
```

<a id="sym-82431"></a>

## URootMotionModifier_SkewWarp::DrawInEditor

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_SkewWarp.cpp, строка 346 · function

```
void URootMotionModifier_SkewWarp::DrawInEditor(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * InAnimation,const FAnimNotifyEvent & NotifyEvent) const
```

AST · строки 346–422

```
348 Объявляет — constexpr float DepthBias = 4.0f;
349 Объявляет — constexpr bool bScreenSpace = true;
351 Вызывает check(MeshComp)
352 Вызывает check(PDI)
355 Если (!InAnimation || !InAnimation->HasRootMotion())
357   Завершает вызов без значения
360 Объявляет — const float NotifyStartTime = NotifyEvent.GetTriggerTime();
361 Объявляет — const float NotifyEndTime = NotifyEvent.GetEndTriggerTime();
363 Объявляет — const UMirrorDataTable* MirrorTable = nullptr;
364 Объявляет — FTransform ReferenceTransform = FTransform::Identity;
365 Если (UDebugSkelMeshComponent* DebugMeshComp = Cast<UDebugSkelMeshComponent>(MeshComp))
367   Записывает в ReferenceTransform значение DebugMeshComp->RootMotionReferenceTransform
368   Записывает в MirrorTable значение DebugMeshComp->PreviewInstance ? DebugMeshComp->PreviewInstance->GetMirrorDataTable() : nullptr
371 Объявляет — const FTransform WarpPointTransform = GetDebugWarpPointTransform(MeshComp, InAnimation, MirrorTable, NotifyEndTime) * ReferenceTransform;
374 Объявляет — const FFrameRate FrameRate = InAnimation->GetSamplingFrameRate();
376 Объявляет — const int32 StartFrame = FrameRate.AsFrameTime(NotifyStartTime).CeilToFrame().Value;
377 Объявляет — const int32 EndFrame = FrameRate.AsFrameTime(NotifyEndTime).FloorToFrame().Value;
379 Объявляет — const FTransform StartRootTransform = UE::Anim::ExtractRootMotionFromAnimationAsset(InAnimation, MirrorTable, 0.0, NotifyStartTime) * ReferenceTransform;
380 Объявляет — const FTransform EndRootTransform = UE::Anim::ExtractRootMotionFromAnimationAsset(InAnimation, MirrorTable, 0.0, NotifyEndTime) * ReferenceTransform;
382 Объявляет — constexpr double TrackOffset = 2.0;
384 Объявляет — FVector PrevLocation = StartRootTransform.GetLocation() + StartRootTransform.GetUnitAxis(EAxis::Z) * TrackOffset;
385 Цикл — for (int32 Frame = StartFrame; Frame <= EndFrame; Frame++)
387   Объявляет — const double Time = FMath::Clamp(FrameRate.AsSeconds(Frame), 0., (double)InAnimation->GetPlayLength());
388   Объявляет — const FTransform Transform = UE::Anim::ExtractRootMotionFromAnimationAsset(InAnimation, MirrorTable, 0.0, Time) * ReferenceTransform;
389   Объявляет — const FVector Location = Transform.GetLocation() + Transform.GetUnitAxis(EAxis::Z) * TrackOffset;
391   Вызывает PDI->DrawTranslucentLine(PrevLocation, Location, NotifyEvent.NotifyColor, SDPG_World, 1.5f, DepthBias, bScreenSpace)
393   Записывает в PrevLocation значение Location
396 Объявляет — const FVector EndLocation = EndRootTransform.GetLocation() + EndRootTransform.GetUnitAxis(EAxis::Z) * TrackOffset;
397 Вызывает PDI->DrawTranslucentLine(PrevLocation, EndLocation, NotifyEvent.NotifyColor, SDPG_World, 1.5f, DepthBias, bScreenSpace)
398 Записывает в PrevLocation значение EndLocation
401 Если (FVector::Distance(PrevLocation, WarpPointTransform.GetLocation()) > 5.0)
403   Вызывает DrawDashedLine(PDI, PrevLocation, WarpPointTransform.GetLocation(), NotifyEvent.NotifyColor, 5.0f, SDPG_World, DepthBias)
407 Объявляет — constexpr double RangeTickSize = 5.0;
408 Вызывает PDI->DrawTranslucentLine(StartRootTransform.GetLocation(), StartRootTransform.GetLocation() + StartRootTransform.GetUnitAxis(EAxis::Z) * RangeTickSize, FColor::Black.WithAlpha(128), SDPG_World, 1, DepthBias, bScreenSpace)
409 Вызывает PDI->DrawTranslucentLine(EndRootTransform.GetLocation(), EndRootTransform.GetLocation() + EndRootTransform.GetUnitAxis(EAxis::Z) * RangeTickSize, FColor::Black.WithAlpha(128), SDPG_World, 1, DepthBias, bScreenSpace)
412 Объявляет — constexpr double WarpPointSize = 10.0;
413 Объявляет — const FVector WarpLocation = WarpPointTransform.GetLocation();
414 Объявляет — const FVector WarpAxisX = WarpPointTransform.GetUnitAxis(EAxis::X) * WarpPointSize;
415 Объявляет — const FVector WarpAxisY = WarpPointTransform.GetUnitAxis(EAxis::Y) * WarpPointSize;
416 Объявляет — const FVector WarpAxisZ = WarpPointTransform.GetUnitAxis(EAxis::Z) * WarpPointSize;
417 Вызывает PDI->DrawLine(WarpLocation, WarpLocation + WarpAxisX, FColor::Red, SDPG_Foreground, 1.0f, DepthBias, bScreenSpace)
418 Вызывает PDI->DrawLine(WarpLocation, WarpLocation + WarpAxisY, FColor::Green, SDPG_Foreground, 1.0f, DepthBias, bScreenSpace)
419 Вызывает PDI->DrawLine(WarpLocation, WarpLocation + WarpAxisZ, FColor::Blue, SDPG_Foreground, 1.0f, DepthBias, bScreenSpace)
```

<a id="sym-82432"></a>

## URootMotionModifier_SkewWarp::DrawCanvasInEditor

Plugins/Animation/MotionWarping/Source/MotionWarping/Private/RootMotionModifier_SkewWarp.cpp, строка 424 · function

```
void URootMotionModifier_SkewWarp::DrawCanvasInEditor(FCanvas & Canvas,FSceneView & View,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * InAnimation,const FAnimNotifyEvent & NotifyEvent) const
```

AST · строки 424–460

```
427 Если (!InAnimation || !InAnimation->HasRootMotion())
429   Завершает вызов без значения
432 Объявляет — const float NotifyEndTime = NotifyEvent.GetEndTriggerTime();
434 Объявляет — const UMirrorDataTable* MirrorTable = nullptr;
435 Объявляет — FTransform ReferenceTransform = FTransform::Identity;
436 Если (UDebugSkelMeshComponent* DebugMeshComp = Cast<UDebugSkelMeshComponent>(MeshComp))
438   Записывает в ReferenceTransform значение DebugMeshComp->RootMotionReferenceTransform
439   Записывает в MirrorTable значение DebugMeshComp->PreviewInstance ? DebugMeshComp->PreviewInstance->GetMirrorDataTable() : nullptr
442 Объявляет — const FTransform WarpPointTransform = GetDebugWarpPointTransform(MeshComp, InAnimation, MirrorTable, NotifyEndTime) * ReferenceTransform;
444 Если (!WarpTargetName.IsNone())
446   Объявляет — FVector2D PixelLocation;
447   Если (View.WorldToPixel(WarpPointTransform.GetLocation(),PixelLocation))
449     Записывает в PixelLocation.X значение FMath::RoundToFloat(PixelLocation.X)
450     Записывает в PixelLocation.Y значение FMath::RoundToFloat(PixelLocation.Y)
452     Объявляет — constexpr FColor LabelColor(200, 200, 200);
453     Объявляет — constexpr FLinearColor ShadowColor(0, 0, 0, 0.3f);
454     Объявляет — const UFont* SmallFont = GEngine->GetSmallFont();
456     Вызывает Canvas.DrawShadowedString(PixelLocation.X, PixelLocation.Y, *WarpTargetName.ToString(), SmallFont, NotifyEvent.NotifyColor, ShadowColor)
457     Обновляет PixelLocation.Y операцией += с SmallFont->GetMaxCharHeight()
```

<a id="sym-82433"></a>

## UAnimNotifyState_MotionWarping::UAnimNotifyState_MotionWarping

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 27 · prototype

```
UE_API UAnimNotifyState_MotionWarping::UAnimNotifyState_MotionWarping(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0083.md#sym-82260)

<a id="sym-82434"></a>

## UAnimNotifyState_MotionWarping::OnBecomeRelevant

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 30 · prototype

```
UE_API void UAnimNotifyState_MotionWarping::OnBecomeRelevant(UMotionWarpingComponent * MotionWarpingComp,const UAnimSequenceBase * Animation,float StartTime,float EndTime) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82261)

Комментарий исходника

```
Called from the MotionWarpingComp when this notify becomes relevant. See: UMotionWarpingComponent::Update
```

<a id="sym-82435"></a>

## UAnimNotifyState_MotionWarping::AddRootMotionModifier

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 34 · prototype

```
UE_API URootMotionModifier * UAnimNotifyState_MotionWarping::AddRootMotionModifier(UMotionWarpingComponent * MotionWarpingComp,const UAnimSequenceBase * Animation,float StartTime,float EndTime) const
```

Явное объявление · строки 34–34

```
34 Событие UAnimNotifyState_MotionWarping::AddRootMotionModifier допускает переопределение в Blueprint. Нативная точка реализации — AddRootMotionModifier_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0083.md#sym-82262)

<a id="sym-82436"></a>

## UAnimNotifyState_MotionWarping::OnRootMotionModifierActivate

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 37 · prototype

```
UE_API void UAnimNotifyState_MotionWarping::OnRootMotionModifierActivate(UMotionWarpingComponent * MotionWarpingComp,URootMotionModifier * Modifier)
```

[Разбор связанной реализации](symbols-0083.md#sym-82263)

<a id="sym-82437"></a>

## UAnimNotifyState_MotionWarping::OnRootMotionModifierUpdate

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 40 · prototype

```
UE_API void UAnimNotifyState_MotionWarping::OnRootMotionModifierUpdate(UMotionWarpingComponent * MotionWarpingComp,URootMotionModifier * Modifier)
```

[Разбор связанной реализации](symbols-0083.md#sym-82264)

<a id="sym-82438"></a>

## UAnimNotifyState_MotionWarping::OnRootMotionModifierDeactivate

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 43 · prototype

```
UE_API void UAnimNotifyState_MotionWarping::OnRootMotionModifierDeactivate(UMotionWarpingComponent * MotionWarpingComp,URootMotionModifier * Modifier)
```

[Разбор связанной реализации](symbols-0083.md#sym-82265)

<a id="sym-82439"></a>

## UAnimNotifyState_MotionWarping::OnWarpBegin

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 46 · prototype

```
UE_API void UAnimNotifyState_MotionWarping::OnWarpBegin(UMotionWarpingComponent * MotionWarpingComp,URootMotionModifier * Modifier) const
```

Явное объявление · строки 46–46

```
46 Объявляет событие UAnimNotifyState_MotionWarping::OnWarpBegin для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-82440"></a>

## UAnimNotifyState_MotionWarping::OnWarpUpdate

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 49 · prototype

```
UE_API void UAnimNotifyState_MotionWarping::OnWarpUpdate(UMotionWarpingComponent * MotionWarpingComp,URootMotionModifier * Modifier) const
```

Явное объявление · строки 49–49

```
49 Объявляет событие UAnimNotifyState_MotionWarping::OnWarpUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-82441"></a>

## UAnimNotifyState_MotionWarping::OnWarpEnd

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 52 · prototype

```
UE_API void UAnimNotifyState_MotionWarping::OnWarpEnd(UMotionWarpingComponent * MotionWarpingComp,URootMotionModifier * Modifier) const
```

Явное объявление · строки 52–52

```
52 Объявляет событие UAnimNotifyState_MotionWarping::OnWarpEnd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-82442"></a>

## UAnimNotifyState_MotionWarping::ValidateAssociatedAssets

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 55 · prototype

```
UE_API void UAnimNotifyState_MotionWarping::ValidateAssociatedAssets()
```

[Разбор связанной реализации](symbols-0083.md#sym-82266)

<a id="sym-82443"></a>

## UAnimNotifyState_MotionWarping::DrawInEditor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 57 · prototype

```
UE_API void UAnimNotifyState_MotionWarping::DrawInEditor(class FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * Animation,const FAnimNotifyEvent & NotifyEvent) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82267)

<a id="sym-82444"></a>

## UAnimNotifyState_MotionWarping::DrawCanvasInEditor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AnimNotifyState_MotionWarping.h, строка 58 · prototype

```
UE_API void UAnimNotifyState_MotionWarping::DrawCanvasInEditor(FCanvas & Canvas,FSceneView & View,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * Animation,const FAnimNotifyEvent & NotifyEvent) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82268)

<a id="sym-82445"></a>

## FAttributeBasedRootMotionComponentPrePhysicsTickFunction::ExecuteTick

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AttributeBasedRootMotionComponent.h, строка 28 · prototype

```
void FAttributeBasedRootMotionComponentPrePhysicsTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0083.md#sym-82273)

Комментарий исходника

```
Abstract function actually execute the tick.
@param DeltaTime - frame time to advance, in seconds
@param TickType - kind of tick for this frame
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created
@param MyCompletionGraphEvent - completion event for this task. Useful for holding the completion of this task until certain child tasks are complete.
```

<a id="sym-82446"></a>

## FAttributeBasedRootMotionComponentPrePhysicsTickFunction::DiagnosticMessage

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AttributeBasedRootMotionComponent.h, строка 31 · prototype

```
FString FAttributeBasedRootMotionComponentPrePhysicsTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0083.md#sym-82275)

Комментарий исходника

```
Abstract function to describe this tick. Used to print messages about illegal cycles in the dependency graph *
```

<a id="sym-82447"></a>

## FAttributeBasedRootMotionComponentPrePhysicsTickFunction::DiagnosticContext

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AttributeBasedRootMotionComponent.h, строка 34 · prototype

```
FName FAttributeBasedRootMotionComponentPrePhysicsTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-0083.md#sym-82276)

Комментарий исходника

```
Function used to describe this tick for active tick reporting. *
```

<a id="sym-82448"></a>

## UAttributeBasedRootMotionComponent::UAttributeBasedRootMotionComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AttributeBasedRootMotionComponent.h, строка 61 · prototype

```
UE_API UAttributeBasedRootMotionComponent::UAttributeBasedRootMotionComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0083.md#sym-82269)

<a id="sym-82449"></a>

## UAttributeBasedRootMotionComponent::InitializeComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AttributeBasedRootMotionComponent.h, строка 63 · prototype

```
UE_API void UAttributeBasedRootMotionComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0083.md#sym-82270)

<a id="sym-82450"></a>

## UAttributeBasedRootMotionComponent::RegisterComponentTickFunctions

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AttributeBasedRootMotionComponent.h, строка 64 · prototype

```
UE_API void UAttributeBasedRootMotionComponent::RegisterComponentTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-0083.md#sym-82271)

<a id="sym-82451"></a>

## UAttributeBasedRootMotionComponent::PrePhysicsTickComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AttributeBasedRootMotionComponent.h, строка 66 · prototype

```
UE_API void UAttributeBasedRootMotionComponent::PrePhysicsTickComponent(float DeltaTime)
```

[Разбор связанной реализации](symbols-0083.md#sym-82277)

<a id="sym-82452"></a>

## UAttributeBasedRootMotionComponent::TickComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AttributeBasedRootMotionComponent.h, строка 67 · prototype

```
UE_API void UAttributeBasedRootMotionComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0083.md#sym-82272)

<a id="sym-82453"></a>

## UAttributeBasedRootMotionComponent::GetCharacterOwner

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/AttributeBasedRootMotionComponent.h, строка 70 · function

```
ACharacter * UAttributeBasedRootMotionComponent::GetCharacterOwner() const
```

Возвращает результат CharacterOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает CharacterOwner.Get()
```

<a id="sym-82454"></a>

## FMotionWarpingModule::StartupModule

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarping.h, строка 12 · prototype

```
void FMotionWarpingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0083.md#sym-82278)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-82455"></a>

## FMotionWarpingModule::ShutdownModule

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarping.h, строка 13 · prototype

```
void FMotionWarpingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0083.md#sym-82279)

<a id="sym-82456"></a>

## UMotionWarpingBaseAdapter::~UMotionWarpingBaseAdapter

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingAdapter.h, строка 21 · prototype

```
UMotionWarpingBaseAdapter::~UMotionWarpingBaseAdapter()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-82457"></a>

## UMotionWarpingBaseAdapter::GetActor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingAdapter.h, строка 23 · function

```
AActor * UMotionWarpingBaseAdapter::GetActor() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–23

```
23 Возвращает nullptr
```

<a id="sym-82458"></a>

## UMotionWarpingBaseAdapter::GetMesh

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingAdapter.h, строка 24 · function

```
USkeletalMeshComponent * UMotionWarpingBaseAdapter::GetMesh() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 24–24

```
24 Возвращает nullptr
```

<a id="sym-82459"></a>

## UMotionWarpingBaseAdapter::GetCurrentTransform

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingAdapter.h, строка 27 · function

```
FTransform UMotionWarpingBaseAdapter::GetCurrentTransform() const
```

AST · строки 27–35

```
29 Если (AActor* OwningActor = GetActor())
31   Возвращает OwningActor->GetActorTransform()
34 Возвращает FTransform::Identity
```

<a id="sym-82460"></a>

## UMotionWarpingBaseAdapter::GetVisualRootLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingAdapter.h, строка 38 · function

```
FVector UMotionWarpingBaseAdapter::GetVisualRootLocation() const
```

AST · строки 38–41

```
40 Возвращает FVector::ZeroVector
```

<a id="sym-82461"></a>

## UMotionWarpingBaseAdapter::GetCurrentRotation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingAdapter.h, строка 44 · function

```
FQuat UMotionWarpingBaseAdapter::GetCurrentRotation() const
```

AST · строки 44–47

```
46 Возвращает GetCurrentTransform().GetRotation()
```

<a id="sym-82462"></a>

## UMotionWarpingBaseAdapter::GetBaseVisualTranslationOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingAdapter.h, строка 49 · function

```
FVector UMotionWarpingBaseAdapter::GetBaseVisualTranslationOffset() const
```

AST · строки 49–49

```
49 Возвращает FVector::ZeroVector
```

<a id="sym-82463"></a>

## UMotionWarpingBaseAdapter::GetBaseVisualRotationOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingAdapter.h, строка 50 · function

```
FQuat UMotionWarpingBaseAdapter::GetBaseVisualRotationOffset() const
```

AST · строки 50–50

```
50 Возвращает FQuat::Identity
```

<a id="sym-82464"></a>

## UMotionWarpingCharacterAdapter::BeginDestroy

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingCharacterAdapter.h, строка 18 · prototype

```
UE_API void UMotionWarpingCharacterAdapter::BeginDestroy()
```

[Разбор связанной реализации](symbols-0083.md#sym-82280)

<a id="sym-82465"></a>

## UMotionWarpingCharacterAdapter::SetCharacter

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingCharacterAdapter.h, строка 20 · prototype

```
UE_API void UMotionWarpingCharacterAdapter::SetCharacter(ACharacter * InCharacter)
```

[Разбор связанной реализации](symbols-0083.md#sym-82281)

<a id="sym-82466"></a>

## UMotionWarpingCharacterAdapter::GetActor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingCharacterAdapter.h, строка 22 · prototype

```
UE_API AActor * UMotionWarpingCharacterAdapter::GetActor() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82282)

<a id="sym-82467"></a>

## UMotionWarpingCharacterAdapter::GetMesh

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingCharacterAdapter.h, строка 23 · prototype

```
UE_API USkeletalMeshComponent * UMotionWarpingCharacterAdapter::GetMesh() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82283)

<a id="sym-82468"></a>

## UMotionWarpingCharacterAdapter::GetVisualRootLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingCharacterAdapter.h, строка 24 · prototype

```
UE_API FVector UMotionWarpingCharacterAdapter::GetVisualRootLocation() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82284)

<a id="sym-82469"></a>

## UMotionWarpingCharacterAdapter::GetBaseVisualTranslationOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingCharacterAdapter.h, строка 25 · prototype

```
UE_API FVector UMotionWarpingCharacterAdapter::GetBaseVisualTranslationOffset() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82285)

<a id="sym-82470"></a>

## UMotionWarpingCharacterAdapter::GetBaseVisualRotationOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingCharacterAdapter.h, строка 26 · prototype

```
UE_API FQuat UMotionWarpingCharacterAdapter::GetBaseVisualRotationOffset() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82286)

<a id="sym-82471"></a>

## UMotionWarpingCharacterAdapter::WarpLocalRootMotionOnCharacter

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingCharacterAdapter.h, строка 30 · prototype

```
FTransform UMotionWarpingCharacterAdapter::WarpLocalRootMotionOnCharacter(const FTransform & LocalRootMotionTransform,UCharacterMovementComponent * TargetMoveComp,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0083.md#sym-82287)

Комментарий исходника

```
Triggered when the character says it's time to pre-process local root motion. This adapter catches the request and passes along to the Warping component
```

<a id="sym-82472"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMotionWarping,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-82473"></a>

## UMotionWarpingUtilities::ExtractLocalSpacePose

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 63 · prototype

```
UE_API void UMotionWarpingUtilities::ExtractLocalSpacePose(const UAnimSequenceBase * Animation,const FBoneContainer & BoneContainer,float Time,bool bExtractRootMotion,FCompactPose & OutPose)
```

[Разбор связанной реализации](symbols-0083.md#sym-82289)

Комментарий исходника

```
Extract bone pose in local space for all bones in BoneContainer. If Animation is a Montage the pose is extracted from the first track
```

<a id="sym-82474"></a>

## UMotionWarpingUtilities::ExtractComponentSpacePose

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 66 · prototype

```
UE_API void UMotionWarpingUtilities::ExtractComponentSpacePose(const UAnimSequenceBase * Animation,const FBoneContainer & BoneContainer,float Time,bool bExtractRootMotion,FCSPose<FCompactPose> & OutPose)
```

[Разбор связанной реализации](symbols-0083.md#sym-82290)

Комментарий исходника

```
Extract bone pose in component space for all bones in BoneContainer. If Animation is a Montage the pose is extracted from the first track
```

<a id="sym-82475"></a>

## UMotionWarpingUtilities::ExtractRootMotionFromAnimation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 70 · prototype

```
UE_API FTransform UMotionWarpingUtilities::ExtractRootMotionFromAnimation(const UAnimSequenceBase * Animation,float StartTime,float EndTime)
```

[Разбор связанной реализации](symbols-0083.md#sym-82291)

Комментарий исходника

```
Extract Root Motion transform from a contiguous position range
```

<a id="sym-82476"></a>

## UMotionWarpingUtilities::ExtractRootTransformFromAnimation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 73 · prototype

```
UE_API FTransform UMotionWarpingUtilities::ExtractRootTransformFromAnimation(const UAnimSequenceBase * Animation,float Time)
```

[Разбор связанной реализации](symbols-0083.md#sym-82292)

Комментарий исходника

```
Extract root bone transform at a given time
```

<a id="sym-82477"></a>

## UMotionWarpingUtilities::GetMotionWarpingWindowsFromAnimation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 77 · prototype

```
UE_API void UMotionWarpingUtilities::GetMotionWarpingWindowsFromAnimation(const UAnimSequenceBase * Animation,TArray<FMotionWarpingWindowData> & OutWindows)
```

[Разбор связанной реализации](symbols-0083.md#sym-82293)

Комментарий исходника

```
@return All the MotionWarping windows within the supplied animation
```

<a id="sym-82478"></a>

## UMotionWarpingUtilities::GetMotionWarpingWindowsForWarpTargetFromAnimation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 81 · prototype

```
UE_API void UMotionWarpingUtilities::GetMotionWarpingWindowsForWarpTargetFromAnimation(const UAnimSequenceBase * Animation,FName WarpTargetName,TArray<FMotionWarpingWindowData> & OutWindows)
```

[Разбор связанной реализации](symbols-0083.md#sym-82294)

Комментарий исходника

```
@return All the MotionWarping windows within the supplied animation for a given Warp Target
```

<a id="sym-82479"></a>

## UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 84 · prototype

```
UE_API FTransform UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime(const ACharacter & Character,const UAnimSequenceBase * Animation,float Time,const FName & WarpPointBoneName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82295)

Комментарий исходника

```
@return root transform relative to the warp point bone at the supplied time
```

<a id="sym-82480"></a>

## UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 85 · prototype

```
UE_API FTransform UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime(const UMotionWarpingBaseAdapter & WarpingAdapter,const UAnimSequenceBase * Animation,float Time,const FName & WarpPointBoneName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82296)

<a id="sym-82481"></a>

## UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 88 · prototype

```
UE_API FTransform UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime(const ACharacter & Character,const UAnimSequenceBase * Animation,float Time,const FTransform & WarpPointTransform)
```

[Разбор связанной реализации](symbols-0083.md#sym-82297)

Комментарий исходника

```
@return root transform relative to the warp point transform at the supplied time
```

<a id="sym-82482"></a>

## UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 89 · prototype

```
UE_API FTransform UMotionWarpingUtilities::CalculateRootTransformRelativeToWarpPointAtTime(const UMotionWarpingBaseAdapter & WarpingAdapter,const UAnimSequenceBase * Animation,float Time,const FTransform & WarpPointTransform)
```

[Разбор связанной реализации](symbols-0083.md#sym-82298)

<a id="sym-82483"></a>

## UMotionWarpingUtilities::ExtractBoneTransformFromAnimationAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 93 · prototype

```
UE_API void UMotionWarpingUtilities::ExtractBoneTransformFromAnimationAtTime(const UAnimInstance * AnimInstance,const UAnimSequenceBase * Animation,float Time,bool bExtractRootMotion,FName BoneName,bool bLocalSpace,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0083.md#sym-82299)

Комментарий исходника

```
Extract bone transform from animation at a given time
```

<a id="sym-82484"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 97 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMotionWarpingPreUpdate,class UMotionWarpingComponent *,MotionWarpingComp)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FMotionWarpingPreUpdate,class UMotionWarpingComponent *,MotionWarpingComp). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-82485"></a>

## UMotionWarpingComponent::UMotionWarpingComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 118 · prototype

```
UE_API UMotionWarpingComponent::UMotionWarpingComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0083.md#sym-82300)

<a id="sym-82486"></a>

## UMotionWarpingComponent::InitializeComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 120 · prototype

```
UE_API void UMotionWarpingComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0083.md#sym-82302)

<a id="sym-82487"></a>

## UMotionWarpingComponent::GetLifetimeReplicatedProps

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 121 · prototype

```
UE_API void UMotionWarpingComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82301)

<a id="sym-82488"></a>

## UMotionWarpingComponent::CreateOwnerAdapter

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 124 · prototype

```
UE_API UMotionWarpingBaseAdapter * UMotionWarpingComponent::CreateOwnerAdapter(TSubclassOf<UMotionWarpingBaseAdapter> AdapterClass)
```

[Разбор связанной реализации](symbols-0083.md#sym-82303)

Комментарий исходника

```
Set a new adapter of a particular type
```

<a id="sym-82489"></a>

## UMotionWarpingComponent::CreateOwnerAdapter

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 127 · function

```
T * UMotionWarpingComponent::CreateOwnerAdapter()
```

AST · строки 127–131

```
129 Операция — static_assert(TPointerIsConvertibleFromTo<T, const UMotionWarpingBaseAdapter>::Value, "'T' template parameter to CreateOwnerAdapter must be derived from UMotionWarpingBaseAdapter");
130 Возвращает CastChecked<T>(CreateOwnerAdapter(T::StaticClass()))
```

<a id="sym-82490"></a>

## UMotionWarpingComponent::GetOwnerAdapter

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 134 · function

```
UMotionWarpingBaseAdapter * UMotionWarpingComponent::GetOwnerAdapter() const
```

AST · строки 134–134

```
134 Возвращает OwnerAdapter
```

<a id="sym-82491"></a>

## UMotionWarpingComponent::GetModifiers

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 137 · function

```
const TArray<URootMotionModifier * > & UMotionWarpingComponent::GetModifiers() const
```

Границы Ctags · строки 137–137

```
137 Возвращает Modifiers
```

<a id="sym-82492"></a>

## UMotionWarpingComponent::ContainsModifier

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 140 · prototype

```
UE_API bool UMotionWarpingComponent::ContainsModifier(const UAnimSequenceBase * Animation,float StartTime,float EndTime) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82304)

Комментарий исходника

```
Check if we contain a RootMotionModifier for the supplied animation and time range
```

<a id="sym-82493"></a>

## UMotionWarpingComponent::AddModifier

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 143 · prototype

```
UE_API int32 UMotionWarpingComponent::AddModifier(URootMotionModifier * Modifier)
```

[Разбор связанной реализации](symbols-0083.md#sym-82306)

Комментарий исходника

```
Add a new modifier
```

<a id="sym-82494"></a>

## UMotionWarpingComponent::DisableAllRootMotionModifiers

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 147 · prototype

```
UE_API void UMotionWarpingComponent::DisableAllRootMotionModifiers()
```

[Разбор связанной реализации](symbols-0083.md#sym-82307)

Комментарий исходника

```
Mark all the modifiers as Disable
```

<a id="sym-82495"></a>

## UMotionWarpingComponent::AddModifierFromTemplate

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 149 · prototype

```
UE_API URootMotionModifier * UMotionWarpingComponent::AddModifierFromTemplate(URootMotionModifier * Template,const UAnimSequenceBase * Animation,float StartTime,float EndTime)
```

[Разбор связанной реализации](symbols-0083.md#sym-82330)

<a id="sym-82496"></a>

## UMotionWarpingComponent::FindWarpTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 152 · function

```
const FMotionWarpingTarget * UMotionWarpingComponent::FindWarpTarget(const FName & WarpTargetName) const
```

AST · строки 152–155

```
154 Возвращает WarpTargets.FindByPredicate([&WarpTargetName](const FMotionWarpingTarget& WarpTarget){ return WarpTarget.Name == WarpTargetName; })
```

<a id="sym-82497"></a>

## UMotionWarpingComponent::FindWarpTarget::__anon51d965e40102

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 154 · function

```
UMotionWarpingComponent::FindWarpTarget::__anon51d965e40102(const FMotionWarpingTarget& WarpTarget)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [&WarpTargetName]
154 Возвращает WarpTarget.Name == WarpTargetName
```

<a id="sym-82498"></a>

## UMotionWarpingComponent::FindWarpTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 159 · function

```
UMotionWarpingComponent::FindWarpTarget(FName WarpTargetName,FMotionWarpingTarget & MotionWarpingTarget,bool & bFound)
```

AST · строки 159–171

```
161 Если (const FMotionWarpingTarget* FoundMotionWarpingTarget = FindWarpTarget(WarpTargetName))
163   Записывает в MotionWarpingTarget значение *FoundMotionWarpingTarget
164   Записывает в bFound значение true
166 Иначе
168   Записывает в MotionWarpingTarget значение FMotionWarpingTarget()
169   Записывает в bFound значение false
```

<a id="sym-82499"></a>

## UMotionWarpingComponent::GetWarpTargets

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 174 · function

```
TConstArrayView<FMotionWarpingTarget> UMotionWarpingComponent::GetWarpTargets() const
```

AST · строки 174–174

```
174 Возвращает WarpTargets
```

<a id="sym-82500"></a>

## UMotionWarpingComponent::AddOrUpdateWarpTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 178 · prototype

```
UE_API void UMotionWarpingComponent::AddOrUpdateWarpTarget(const FMotionWarpingTarget & WarpTarget)
```

[Разбор связанной реализации](symbols-0083.md#sym-82314)

Комментарий исходника

```
Adds or update a warp target
```

<a id="sym-82501"></a>

## UMotionWarpingComponent::AddOrUpdateWarpTargetFromTransform

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 186 · prototype

```
UE_API void UMotionWarpingComponent::AddOrUpdateWarpTargetFromTransform(FName WarpTargetName,FTransform TargetTransform)
```

[Разбор связанной реализации](symbols-0083.md#sym-82327)

Комментарий исходника

```
Create and adds or update a target associated with a specified name 
@param WarpTargetName Warp target identifier
@param TargetTransform Transform used to set the location and rotation for the warp target
```

<a id="sym-82502"></a>

## UMotionWarpingComponent::AddOrUpdateWarpTargetFromComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 200 · prototype

```
UE_API void UMotionWarpingComponent::AddOrUpdateWarpTargetFromComponent(FName WarpTargetName,const USceneComponent * Component,FName BoneName,bool bFollowComponent,EWarpTargetLocationOffsetDirection LocationOffsetDirection=EWarpTargetLocationOffsetDirection::TargetsForwardVector,FVector LocationOffset=FVector::ZeroVector,FRotator RotationOffset=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-0083.md#sym-82329)

Комментарий исходника

```
Create and adds or update a target associated with a specified name
@param WarpTargetName Warp target identifier
@param Component Scene Component used to get the target transform
@param BoneName Optional bone or socket in the component used to get the target transform. 
@param bFollowComponent Whether the target transform should update while the warping is active. Useful for tracking moving targets.
	  Note that this will be one frame off if our owner ticks before the target actor. Add tick pre-requisites to avoid this.
@param LocationOffsetDirection Direction of LocationOffset
@param LocationOffset Optional translation offset to apply to the transform we get from the component
@param RotationOffset Optional rotation offset to apply to the transform we get from the component
```

<a id="sym-82503"></a>

## UMotionWarpingComponent::AddOrUpdateWarpTargetFromComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 203 · prototype

```
UE_API void UMotionWarpingComponent::AddOrUpdateWarpTargetFromComponent(FName WarpTargetName,const USceneComponent * Component,FName BoneName,bool bFollowComponent,FVector LocationOffset=FVector::ZeroVector,FRotator RotationOffset=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-0083.md#sym-82328)

Комментарий исходника

```
@TODO: Deprecate this.
```

<a id="sym-82504"></a>

## UMotionWarpingComponent::AddOrUpdateWarpTargetFromLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 211 · function

```
void UMotionWarpingComponent::AddOrUpdateWarpTargetFromLocation(FName WarpTargetName,FVector TargetLocation)
```

AST · строки 211–214

```
213 Вызывает AddOrUpdateWarpTargetFromTransform(WarpTargetName, FTransform(TargetLocation))
```

<a id="sym-82505"></a>

## UMotionWarpingComponent::AddOrUpdateWarpTargetFromLocationAndRotation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 222 · function

```
void UMotionWarpingComponent::AddOrUpdateWarpTargetFromLocationAndRotation(FName WarpTargetName,FVector TargetLocation,FRotator TargetRotation)
```

AST · строки 222–225

```
224 Вызывает AddOrUpdateWarpTargetFromTransform(WarpTargetName, FTransform(TargetRotation, TargetLocation))
```

<a id="sym-82506"></a>

## UMotionWarpingComponent::RemoveWarpTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 229 · prototype

```
UE_API int32 UMotionWarpingComponent::RemoveWarpTarget(FName WarpTargetName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82315)

Комментарий исходника

```
Removes the warp target associated with the specified key
```

<a id="sym-82507"></a>

## UMotionWarpingComponent::RemoveAllWarpTargets

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 233 · prototype

```
UE_API int32 UMotionWarpingComponent::RemoveAllWarpTargets()
```

[Разбор связанной реализации](symbols-0083.md#sym-82326)

Комментарий исходника

```
Removes all warp targets
```

<a id="sym-82508"></a>

## UMotionWarpingComponent::RemoveWarpTargets

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 237 · prototype

```
UE_API int32 UMotionWarpingComponent::RemoveWarpTargets(const TArray<FName> & WarpTargetNames)
```

[Разбор связанной реализации](symbols-0083.md#sym-82317)

Комментарий исходника

```
Removes multiple warp targets
```

<a id="sym-82509"></a>

## UMotionWarpingComponent::AddSwitchOffCondition

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 240 · prototype

```
UE_API void UMotionWarpingComponent::AddSwitchOffCondition(FName WarpTargetName,UMotionWarpingSwitchOffCondition * Condition)
```

[Разбор связанной реализации](symbols-0083.md#sym-82318)

<a id="sym-82510"></a>

## UMotionWarpingComponent::RemoveSwitchOffConditions

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 242 · prototype

```
UE_API void UMotionWarpingComponent::RemoveSwitchOffConditions(FName WarpTargetName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82319)

<a id="sym-82511"></a>

## UMotionWarpingComponent::FindSwitchOffConditionData

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 244 · prototype

```
UE_API FSwitchOffConditionData * UMotionWarpingComponent::FindSwitchOffConditionData(FName WarpTargetName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82321)

<a id="sym-82512"></a>

## UMotionWarpingComponent::BeginTrajectoryPredictions

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 247 · prototype

```
UE_API void UMotionWarpingComponent::BeginTrajectoryPredictions(const FAnimMontageInstance * MontageInstance)
```

[Разбор связанной реализации](symbols-0083.md#sym-82323)

Комментарий исходника

```
Creates Prediction adapter if needed and swaps state to prediction state
```

<a id="sym-82513"></a>

## UMotionWarpingComponent::EndTrajectoryPredictions

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 250 · prototype

```
UE_API void UMotionWarpingComponent::EndTrajectoryPredictions()
```

[Разбор связанной реализации](symbols-0083.md#sym-82324)

Комментарий исходника

```
Reverts state back to before any predictions
```

<a id="sym-82514"></a>

## UMotionWarpingComponent::IsPredictingTrajectory

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 253 · prototype

```
UE_API bool UMotionWarpingComponent::IsPredictingTrajectory() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82325)

Комментарий исходника

```
True if we are currentl prediciting a trajectory
```

<a id="sym-82515"></a>

## UMotionWarpingComponent::UpdateSwitchOffConditions

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 291 · prototype

```
UE_API void UMotionWarpingComponent::UpdateSwitchOffConditions()
```

[Разбор связанной реализации](symbols-0083.md#sym-82308)

<a id="sym-82516"></a>

## UMotionWarpingComponent::UpdateWithContext

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 293 · prototype

```
UE_API void UMotionWarpingComponent::UpdateWithContext(const FMotionWarpingUpdateContext & Context,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0083.md#sym-82309)

<a id="sym-82517"></a>

## UMotionWarpingComponent::FindAndUpdateWarpTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 295 · prototype

```
UE_API bool UMotionWarpingComponent::FindAndUpdateWarpTarget(const FMotionWarpingTarget & WarpTarget)
```

[Разбор связанной реализации](symbols-0083.md#sym-82313)

<a id="sym-82518"></a>

## UMotionWarpingComponent::ProcessRootMotionPreConvertToWorld

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingComponent.h, строка 297 · prototype

```
UE_API FTransform UMotionWarpingComponent::ProcessRootMotionPreConvertToWorld(const FTransform & InRootMotion,float DeltaSeconds,const FMotionWarpingUpdateContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0083.md#sym-82311)

<a id="sym-82519"></a>

## UMotionWarpingFunctionLibrary::MakeMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingFunctionLibrary.h, строка 21 · prototype

```
UE_API FMotionWarpingTarget UMotionWarpingFunctionLibrary::MakeMotionWarpingTarget(const FName Name,const FVector Location,const FRotator Rotation,const USceneComponent * Component,FName BoneName,bool bFollowComponent,EWarpTargetLocationOffsetDirection LocationOffsetDirection,const AActor * AvatarActor,const FVector LocationOffset,const FRotator RotationOffset)
```

[Разбор связанной реализации](symbols-0083.md#sym-82331)

<a id="sym-82520"></a>

## UMotionWarpingMontageTrajectoryAdapter::InitializeFrom

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingMontageTrajectoryAdapter.h, строка 49 · prototype

```
UE_API void UMotionWarpingMontageTrajectoryAdapter::InitializeFrom(const UMotionWarpingBaseAdapter * InAdapter,const FAnimMontageInstance * InMontageInstance)
```

[Разбор связанной реализации](symbols-0083.md#sym-82332)

Комментарий исходника

```
Initialize current transforms from some other adapter & swaps component state to prediction state.
```

<a id="sym-82521"></a>

## UMotionWarpingMontageTrajectoryAdapter::RestoreState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingMontageTrajectoryAdapter.h, строка 52 · prototype

```
UE_API void UMotionWarpingMontageTrajectoryAdapter::RestoreState()
```

[Разбор связанной реализации](symbols-0083.md#sym-82333)

Комментарий исходника

```
Restores component state to before any prediction has been done
```

<a id="sym-82522"></a>

## UMotionWarpingMontageTrajectoryAdapter::GetCurrentTransform

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingMontageTrajectoryAdapter.h, строка 54 · prototype

```
UE_API FTransform UMotionWarpingMontageTrajectoryAdapter::GetCurrentTransform() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82334)

<a id="sym-82523"></a>

## UMotionWarpingMontageTrajectoryAdapter::GetVisualRootLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingMontageTrajectoryAdapter.h, строка 55 · prototype

```
UE_API FVector UMotionWarpingMontageTrajectoryAdapter::GetVisualRootLocation() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82335)

<a id="sym-82524"></a>

## UMotionWarpingMontageTrajectoryAdapter::SetCurrentTransform

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingMontageTrajectoryAdapter.h, строка 57 · prototype

```
UE_API void UMotionWarpingMontageTrajectoryAdapter::SetCurrentTransform(const FTransform InCurrentTransform)
```

[Разбор связанной реализации](symbols-0083.md#sym-82336)

<a id="sym-82525"></a>

## UMotionWarpingMontageTrajectoryAdapter::SetVisualRootLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingMontageTrajectoryAdapter.h, строка 58 · prototype

```
UE_API void UMotionWarpingMontageTrajectoryAdapter::SetVisualRootLocation(const FVector InVisualRootLocation)
```

[Разбор связанной реализации](symbols-0083.md#sym-82337)

<a id="sym-82526"></a>

## UMotionWarpingMontageTrajectoryAdapter::GetBaseVisualTranslationOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingMontageTrajectoryAdapter.h, строка 60 · prototype

```
UE_API FVector UMotionWarpingMontageTrajectoryAdapter::GetBaseVisualTranslationOffset() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82338)

<a id="sym-82527"></a>

## UMotionWarpingMontageTrajectoryAdapter::GetBaseVisualRotationOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingMontageTrajectoryAdapter.h, строка 61 · prototype

```
UE_API FQuat UMotionWarpingMontageTrajectoryAdapter::GetBaseVisualRotationOffset() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82339)

<a id="sym-82528"></a>

## UMotionWarpingMontageTrajectoryAdapter::WarpLocalRootMotionOnMontageTrajectory

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingMontageTrajectoryAdapter.h, строка 64 · prototype

```
UE_API FTransform UMotionWarpingMontageTrajectoryAdapter::WarpLocalRootMotionOnMontageTrajectory(const FTransform & LocalRootMotionTransform,float DeltaSeconds,float InMontagePreviousPosition,float InMontageCurrentPosition)
```

[Разбор связанной реализации](symbols-0083.md#sym-82340)

Комментарий исходника

```
Triggered iteratively as we sample the trajectory
```

<a id="sym-82529"></a>

## FSwitchOffConditionData::FSwitchOffConditionData

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 18 · function

```
FSwitchOffConditionData::FSwitchOffConditionData()
```

AST · строки 18–20

```
19 Инициализирует — : WarpTargetName(NAME_None), SwitchOffConditions(TArray<UMotionWarpingSwitchOffCondition*>())
20 Пустое тело функции.
```

<a id="sym-82530"></a>

## FSwitchOffConditionData::FSwitchOffConditionData

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 22 · function

```
FSwitchOffConditionData::FSwitchOffConditionData(FName InWarpTargetName,UMotionWarpingSwitchOffCondition * InSwitchOffCondition)
```

AST · строки 22–26

```
23 Инициализирует — : WarpTargetName(InWarpTargetName)
25 Вызывает SwitchOffConditions.Add(InSwitchOffCondition)
```

<a id="sym-82531"></a>

## FSwitchOffConditionData::FSwitchOffConditionData

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 28 · function

```
FSwitchOffConditionData::FSwitchOffConditionData(FName InWarpTargetName)
```

AST · строки 28–30

```
29 Инициализирует — : WarpTargetName(InWarpTargetName), SwitchOffConditions(TArray<UMotionWarpingSwitchOffCondition*>())
30 Пустое тело функции.
```

<a id="sym-82532"></a>

## FSwitchOffConditionData::SetMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 38 · prototype

```
UE_API void FSwitchOffConditionData::SetMotionWarpingTarget(const FMotionWarpingTarget * MotionWarpingTarget)
```

[Разбор связанной реализации](symbols-0083.md#sym-82341)

<a id="sym-82533"></a>

## UMotionWarpingSwitchOffCondition::GetEffect

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 77 · function

```
ESwitchOffConditionEffect UMotionWarpingSwitchOffCondition::GetEffect() const
```

AST · строки 77–77

```
77 Возвращает Effect
```

<a id="sym-82534"></a>

## UMotionWarpingSwitchOffCondition::Check

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 78 · prototype

```
UE_API bool UMotionWarpingSwitchOffCondition::Check() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82342)

<a id="sym-82535"></a>

## UMotionWarpingSwitchOffCondition::GetTargetLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 84 · prototype

```
UE_API FVector UMotionWarpingSwitchOffCondition::GetTargetLocation() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82343)

Комментарий исходника

```
If bUseWarpTargetAsTargetLocation is true, this will return target FMotionWarpingTarget location.
If bUseWarpTargetAsTargetLocation is false, this will return target actor location.
```

<a id="sym-82536"></a>

## UMotionWarpingSwitchOffCondition::GetTargetRotation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 90 · prototype

```
UE_API FRotator UMotionWarpingSwitchOffCondition::GetTargetRotation() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82344)

Комментарий исходника

```
If bUseWarpTargetAsTargetLocation is true, this will return target FMotionWarpingTarget rotation.
If bUseWarpTargetAsTargetLocation is false, this will return target actor rotation.
```

<a id="sym-82537"></a>

## UMotionWarpingSwitchOffCondition::SetWarpTargetForDestination

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 96 · prototype

```
UE_API void UMotionWarpingSwitchOffCondition::SetWarpTargetForDestination(const FMotionWarpingTarget * InMotionWarpingTarget)
```

[Разбор связанной реализации](symbols-0083.md#sym-82345)

Комментарий исходника

```
Set warp target as context for calculating switch off condition result
if bUseWarpTargetAsTargetLocation is set to true
```

<a id="sym-82538"></a>

## UMotionWarpingSwitchOffCondition::OnCheck

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 97 · function

```
bool UMotionWarpingSwitchOffCondition::OnCheck() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-82539"></a>

## UMotionWarpingSwitchOffCondition::ExtraDebugInfo

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 102 · function

```
FString UMotionWarpingSwitchOffCondition::ExtraDebugInfo() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает FString()
```

<a id="sym-82540"></a>

## UMotionWarpingSwitchOffCondition::IsConditionValid

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 103 · prototype

```
UE_API bool UMotionWarpingSwitchOffCondition::IsConditionValid() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82346)

<a id="sym-82541"></a>

## UMotionWarpingSwitchOffCondition::SetOwnerActor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 105 · function

```
void UMotionWarpingSwitchOffCondition::SetOwnerActor(const AActor * InOwnerActor)
```

Выполняет присваивание OwnerActor из InOwnerActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в OwnerActor значение InOwnerActor
```

<a id="sym-82542"></a>

## UMotionWarpingSwitchOffCondition::SetTargetActor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 106 · function

```
void UMotionWarpingSwitchOffCondition::SetTargetActor(const AActor * InTargetActor)
```

Выполняет присваивание TargetActor из InTargetActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в TargetActor значение InTargetActor
```

<a id="sym-82543"></a>

## UMotionWarpingSwitchOffCondition::SetMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 107 · function

```
void UMotionWarpingSwitchOffCondition::SetMotionWarpingTarget(const FMotionWarpingTarget * InMotionWarpingTarget)
```

Выполняет присваивание MotionWarpingTarget из InMotionWarpingTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в MotionWarpingTarget значение InMotionWarpingTarget
```

<a id="sym-82544"></a>

## UMotionWarpingSwitchOffDistanceCondition::CreateSwitchOffDistanceCondition

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 166 · prototype

```
UMotionWarpingSwitchOffDistanceCondition * UMotionWarpingSwitchOffDistanceCondition::CreateSwitchOffDistanceCondition(AActor * InOwnerActor,ESwitchOffConditionEffect InEffect,ESwitchOffConditionDistanceOp InOperator,ESwitchOffConditionDistanceAxesType InAxesType,float InDistance,bool InbUseWarpTargetAsTargetLocation=true,AActor * InTargetActor=nullptr)
```

[Разбор связанной реализации](symbols-0083.md#sym-82347)

Комментарий исходника

```
Creates Switch Off Distance Condition that checks distance between Owner Actor and Target Location.
If Use Warp Target Location is true, Target Location is corresponding Warp Target's location.
If Use Warp Target Location is false, Target Location is Target Actor's parameter location.
@param InOwnerActor Actor owning Motion Warping Component to which this switch off condition will be added.
@param InEffect What should happen if switch off condition is true
@param InOperator Distance comparison operator
@param InAxesType Specifier of the axes the distance should be calculated for
@param InDistance Distance to compare to
@param InbUseWarpTargetAsTargetLocation Should use corresponding warp target as context for this Switch Off Condition.
If set to false, will use TargetActor parameter
@param InTargetActor Target Actor to use as a context for this Switch Off Condition if Use Warp Target As Location parameter is false.
@return Created Switch Off Condition. This Switch Off Condition can be added to Motion Warping Component with Add Switch Off Condition node.
```

<a id="sym-82545"></a>

## UMotionWarpingSwitchOffDistanceCondition::OnCheck

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 176 · prototype

```
bool UMotionWarpingSwitchOffDistanceCondition::OnCheck() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82348)

<a id="sym-82546"></a>

## UMotionWarpingSwitchOffDistanceCondition::ExtraDebugInfo

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 177 · prototype

```
FString UMotionWarpingSwitchOffDistanceCondition::ExtraDebugInfo() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82352)

<a id="sym-82547"></a>

## UMotionWarpingSwitchOffDistanceCondition::CalculateSqDistance

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 179 · prototype

```
float UMotionWarpingSwitchOffDistanceCondition::CalculateSqDistance() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82349)

<a id="sym-82548"></a>

## UMotionWarpingSwitchOffDistanceCondition::CalculateSqDistance2D

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 180 · prototype

```
float UMotionWarpingSwitchOffDistanceCondition::CalculateSqDistance2D() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82350)

<a id="sym-82549"></a>

## UMotionWarpingSwitchOffDistanceCondition::CalculateZDistance

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 181 · prototype

```
float UMotionWarpingSwitchOffDistanceCondition::CalculateZDistance() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82351)

<a id="sym-82550"></a>

## UMotionWarpingSwitchOffAngleToTargetCondition::CreateSwitchOffAngleToTargetCondition

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 213 · prototype

```
UMotionWarpingSwitchOffAngleToTargetCondition * UMotionWarpingSwitchOffAngleToTargetCondition::CreateSwitchOffAngleToTargetCondition(AActor * InOwnerActor,ESwitchOffConditionEffect InEffect,ESwitchOffConditionAngleOp InOperator,float InAngle,bool bInIgnoreZAxis,bool bInUseWarpTargetAsTargetLocation=true,AActor * InTargetActor=nullptr)
```

[Разбор связанной реализации](symbols-0083.md#sym-82353)

Комментарий исходника

```
Creates Switch Off Angle To Target Condition that checks angle between Owner Actor and Target Location.
If Use Warp Target Location is true, Target Location is corresponding Warp Target's location.
If Use Warp Target Location is false, Target Location is Target Actor's parameter location.
@param InOwnerActor Actor owning Motion Warping Component to which this switch off condition will be added.
@param InEffect What should happen if switch off condition is true
@param InOperator Angle comparison operator
@param InAngle Angle to compare to
@param bInIgnoreZAxis Should ignore Z axis in Angle comparison
@param bInUseWarpTargetAsTargetLocation Should use corresponding warp target as context for this Switch Off Condition.
If set to false, will use TargetActor parameter
@param InTargetActor Target Actor to use as a context for this Switch Off Condition if Use Warp Target As Location parameter is false.
@return Created Switch Off Condition. This Switch Off Condition can be added to Motion Warping Component with Add Switch Off Condition node.
```

<a id="sym-82551"></a>

## UMotionWarpingSwitchOffAngleToTargetCondition::OnCheck

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 223 · prototype

```
bool UMotionWarpingSwitchOffAngleToTargetCondition::OnCheck() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82354)

<a id="sym-82552"></a>

## UMotionWarpingSwitchOffAngleToTargetCondition::ExtraDebugInfo

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 224 · prototype

```
FString UMotionWarpingSwitchOffAngleToTargetCondition::ExtraDebugInfo() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82355)

<a id="sym-82553"></a>

## UMotionWarpingSwitchOffAngleToTargetCondition::CalculateAngleToTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 226 · prototype

```
float UMotionWarpingSwitchOffAngleToTargetCondition::CalculateAngleToTarget() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82356)

<a id="sym-82554"></a>

## UMotionWarpingSwitchOffCompositeCondition::SetOwnerActor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 250 · prototype

```
void UMotionWarpingSwitchOffCompositeCondition::SetOwnerActor(const AActor * InOwnerActor)
```

[Разбор связанной реализации](symbols-0083.md#sym-82357)

<a id="sym-82555"></a>

## UMotionWarpingSwitchOffCompositeCondition::SetTargetActor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 251 · prototype

```
void UMotionWarpingSwitchOffCompositeCondition::SetTargetActor(const AActor * InTargetActor)
```

[Разбор связанной реализации](symbols-0083.md#sym-82358)

<a id="sym-82556"></a>

## UMotionWarpingSwitchOffCompositeCondition::SetMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 252 · prototype

```
void UMotionWarpingSwitchOffCompositeCondition::SetMotionWarpingTarget(const FMotionWarpingTarget * InMotionWarpingTarget)
```

[Разбор связанной реализации](symbols-0083.md#sym-82359)

<a id="sym-82557"></a>

## UMotionWarpingSwitchOffCompositeCondition::CreateSwitchOffCompositeCondition

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 267 · prototype

```
UMotionWarpingSwitchOffCompositeCondition * UMotionWarpingSwitchOffCompositeCondition::CreateSwitchOffCompositeCondition(AActor * InOwnerActor,ESwitchOffConditionEffect InEffect,UMotionWarpingSwitchOffCondition * InSwitchOffConditionA,ESwitchOffConditionCompositeOp InLogicOperator,UMotionWarpingSwitchOffCondition * InSwitchOffConditionB,bool bInUseWarpTargetAsTargetLocation=true,AActor * InTargetActor=nullptr)
```

[Разбор связанной реализации](symbols-0083.md#sym-82364)

Комментарий исходника

```
Creates Switch Off Composite Condition that lets you combine different switch off conditions with logic AND/OR operators.
@param InOwnerActor Actor owning Motion Warping Component to which this switch off condition will be added.
@param InEffect What should happen if switch off condition is true
@param InSwitchOffConditionA First Switch Off Condition to combine
@param InLogicOperator Logic operator to use for Switch Off Condition combination
@param InSwitchOffConditionB Second Switch Off Condition to combine
@param bInUseWarpTargetAsTargetLocation Should use corresponding warp target as context for this Switch Off Condition.
If set to false, will use TargetActor parameter
@param InTargetActor Target Actor to use as a context for this Switch Off Condition if Use Warp Target As Location parameter is false.
@return Created Switch Off Condition. This Switch Off Condition can be added to Motion Warping Component with Add Switch Off Condition node.
```

<a id="sym-82558"></a>

## UMotionWarpingSwitchOffCompositeCondition::SetWarpTargetForDestination

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 277 · prototype

```
void UMotionWarpingSwitchOffCompositeCondition::SetWarpTargetForDestination(const FMotionWarpingTarget * InMotionWarpingTarget)
```

[Разбор связанной реализации](symbols-0083.md#sym-82360)

<a id="sym-82559"></a>

## UMotionWarpingSwitchOffCompositeCondition::OnCheck

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 278 · prototype

```
bool UMotionWarpingSwitchOffCompositeCondition::OnCheck() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82361)

<a id="sym-82560"></a>

## UMotionWarpingSwitchOffCompositeCondition::ExtraDebugInfo

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 279 · prototype

```
FString UMotionWarpingSwitchOffCompositeCondition::ExtraDebugInfo() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82362)

<a id="sym-82561"></a>

## UMotionWarpingSwitchOffCompositeCondition::IsConditionValid

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 280 · prototype

```
bool UMotionWarpingSwitchOffCompositeCondition::IsConditionValid() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82363)

<a id="sym-82562"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::OnCheck

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 297 · prototype

```
bool UMotionWarpingSwitchOffBlueprintableCondition::OnCheck() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82365)

<a id="sym-82563"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::ExtraDebugInfo

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 298 · prototype

```
FString UMotionWarpingSwitchOffBlueprintableCondition::ExtraDebugInfo() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82366)

<a id="sym-82564"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::CreateSwitchOffBlueprintableCondition

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 311 · prototype

```
UMotionWarpingSwitchOffBlueprintableCondition * UMotionWarpingSwitchOffBlueprintableCondition::CreateSwitchOffBlueprintableCondition(AActor * InOwnerActor,ESwitchOffConditionEffect InEffect,TSubclassOf<UMotionWarpingSwitchOffBlueprintableCondition> InBlueprintableCondition,bool bInUseWarpTargetAsTargetLocation=true,AActor * InTargetActor=nullptr)
```

[Разбор связанной реализации](symbols-0083.md#sym-82367)

Комментарий исходника

```
Creates Switch Off Blueprintable Condition from WarpingSwitchOffBlueprintableCondition subclass.
@param InOwnerActor Actor owning Motion Warping Component to which this switch off condition will be added.
@param InEffect What should happen if switch off condition is true
@param InBlueprintableCondition Subclass of WarpingSwitchOffBlueprintableCondition
@param bInUseWarpTargetAsTargetLocation Should use corresponding warp target as context for this Switch Off Condition.
If set to false, will use TargetActor parameter 
@param InTargetActor Target Actor to use as a context for this Switch Off Condition if Use Warp Target As Location parameter is false.
@return Created Switch Off Condition. This Switch Off Condition can be added to Motion Warping Component with Add Switch Off Condition node.
```

<a id="sym-82565"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::GetWorld

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 319 · prototype

```
UWorld * UMotionWarpingSwitchOffBlueprintableCondition::GetWorld() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82368)

<a id="sym-82566"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::BP_Check

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 322 · prototype

```
bool UMotionWarpingSwitchOffBlueprintableCondition::BP_Check(const AActor * InOwnerActor,const AActor * InTargetActor,FVector InTargetLocation,bool bInUseWarpTargetAsTargetLocation) const
```

Явное объявление · строки 322–322

```
322 Событие UMotionWarpingSwitchOffBlueprintableCondition::BP_Check допускает переопределение в Blueprint. Нативная точка реализации — BP_Check_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0083.md#sym-82370)

<a id="sym-82567"></a>

## UMotionWarpingSwitchOffBlueprintableCondition::BP_ExtraDebugInfo

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/MotionWarpingSwitchOffCondition.h, строка 329 · prototype

```
FString UMotionWarpingSwitchOffBlueprintableCondition::BP_ExtraDebugInfo(const AActor * InOwnerActor,const AActor * InTargetActor,FVector InTargetLocation,bool bInUseWarpTargetAsTargetLocation) const
```

Явное объявление · строки 329–329

```
329 Событие UMotionWarpingSwitchOffBlueprintableCondition::BP_ExtraDebugInfo допускает переопределение в Blueprint. Нативная точка реализации — BP_ExtraDebugInfo_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0083.md#sym-82369)

<a id="sym-82568"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 65 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnRootMotionModifierDelegate,UMotionWarpingComponent *,MotionWarpingComp,URootMotionModifier *,RootMotionModifier)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRootMotionModifierDelegate,UMotionWarpingComponent *,MotionWarpingComp,URootMotionModifier *,RootMotionModifier). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-82569"></a>

## URootMotionModifier::URootMotionModifier

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 129 · prototype

```
UE_API URootMotionModifier::URootMotionModifier(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0083.md#sym-82378)

<a id="sym-82570"></a>

## URootMotionModifier::OnStateChanged

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 132 · prototype

```
UE_API void URootMotionModifier::OnStateChanged(ERootMotionModifierState LastState)
```

[Разбор связанной реализации](symbols-0083.md#sym-82387)

Комментарий исходника

```
Called when the state of the modifier changes
```

<a id="sym-82571"></a>

## URootMotionModifier::SetState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 135 · prototype

```
UE_API void URootMotionModifier::SetState(ERootMotionModifierState NewState)
```

[Разбор связанной реализации](symbols-0083.md#sym-82386)

Комментарий исходника

```
Sets the state of the modifier
```

<a id="sym-82572"></a>

## URootMotionModifier::GetState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 138 · function

```
ERootMotionModifierState URootMotionModifier::GetState() const
```

AST · строки 138–138

```
138 Возвращает State
```

<a id="sym-82573"></a>

## URootMotionModifier::GetOwnerComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 141 · prototype

```
UE_API UMotionWarpingComponent * URootMotionModifier::GetOwnerComponent() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82379)

Комментарий исходника

```
Returns a pointer to the component that owns this modifier
```

<a id="sym-82574"></a>

## URootMotionModifier::GetOwnerAdapter

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 144 · prototype

```
UE_API UMotionWarpingBaseAdapter * URootMotionModifier::GetOwnerAdapter() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82380)

Комментарий исходника

```
Returns a pointer to the adapter to the object being warped
```

<a id="sym-82575"></a>

## URootMotionModifier::GetActorOwner

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 147 · prototype

```
UE_API AActor * URootMotionModifier::GetActorOwner() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82381)

Комментарий исходника

```
Returns a pointer to the actor that owns the component that owns this modifier
```

<a id="sym-82576"></a>

## URootMotionModifier::GetSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 150 · prototype

```
UE_API TSharedPtr<FRootMotionModifierSwapState> URootMotionModifier::GetSwapState() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82382)

Комментарий исходника

```
Returns a snapshot of the current state of this modifier
```

<a id="sym-82577"></a>

## URootMotionModifier::RestoreFromSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 153 · prototype

```
UE_API void URootMotionModifier::RestoreFromSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState)
```

[Разбор связанной реализации](symbols-0083.md#sym-82384)

Комментарий исходника

```
Restores this modifer to some previous state snapshot
```

<a id="sym-82578"></a>

## URootMotionModifier::PopulateSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 156 · prototype

```
UE_API void URootMotionModifier::PopulateSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82383)

Комментарий исходника

```
Populates given swap state
```

<a id="sym-82579"></a>

## URootMotionModifier::Update

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 158 · prototype

```
UE_API void URootMotionModifier::Update(const FMotionWarpingUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0083.md#sym-82385)

<a id="sym-82580"></a>

## URootMotionModifier::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 159 · function

```
FTransform URootMotionModifier::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

AST · строки 159–159

```
159 Возвращает FTransform::Identity
```

<a id="sym-82581"></a>

## URootMotionModifier::GetAnimation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 161 · function

```
const UAnimSequenceBase * URootMotionModifier::GetAnimation() const
```

Возвращает результат Animation.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает Animation.Get()
```

<a id="sym-82582"></a>

## URootMotionModifier::DrawInEditor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 164 · function

```
void URootMotionModifier::DrawInEditor(class FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * InAnimation,const FAnimNotifyEvent & NotifyEvent) const
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-82583"></a>

## URootMotionModifier::DrawCanvasInEditor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 165 · function

```
void URootMotionModifier::DrawCanvasInEditor(class FCanvas & Canvas,class FSceneView & View,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * InAnimation,const FAnimNotifyEvent & NotifyEvent) const
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-82584"></a>

## FRootMotionModifierSwapState::~FRootMotionModifierSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 180 · prototype

```
FRootMotionModifierSwapState::~FRootMotionModifierSwapState()
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-82585"></a>

## FMotionWarpingTarget::FMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 264 · function

```
FMotionWarpingTarget::FMotionWarpingTarget()
```

AST · строки 264–265

```
265 Инициализирует — : Name(NAME_None), Location(FVector::ZeroVector), Rotation(FRotator::ZeroRotator), Component(nullptr), BoneName(NAME_None), bFollowComponent(false)
265 Пустое тело функции.
```

<a id="sym-82586"></a>

## FMotionWarpingTarget::FMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 267 · function

```
FMotionWarpingTarget::FMotionWarpingTarget(const FName & InName,const FTransform & InTransform)
```

AST · строки 267–268

```
268 Инициализирует — : Name(InName), Location(InTransform.GetLocation()), Rotation(InTransform.Rotator()), Component(nullptr), BoneName(NAME_None), bFollowComponent(false)
268 Пустое тело функции.
```

<a id="sym-82587"></a>

## FMotionWarpingTarget::FMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 270 · prototype

```
UE_API FMotionWarpingTarget::FMotionWarpingTarget(const FName & InName,const USceneComponent * InComp,FName InBoneName,bool bInbFollowComponent,EWarpTargetLocationOffsetDirection InLocationOffsetDirection=EWarpTargetLocationOffsetDirection::TargetsForwardVector,const AActor * InAvatarActor=nullptr,const FVector & InLocOffset=FVector::ZeroVector,const FRotator & InRotOffset=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-0083.md#sym-82371)

<a id="sym-82588"></a>

## FMotionWarpingTarget::FMotionWarpingTarget

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 273 · prototype

```
UE_API FMotionWarpingTarget::FMotionWarpingTarget(const FName & InName,const USceneComponent * InComp,FName InBoneName,bool bInbFollowComponent,const FVector & InLocOffset=FVector::ZeroVector,const FRotator & InRotOffset=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-0083.md#sym-82372)

Комментарий исходника

```
@TODO: Deprecate this.
```

<a id="sym-82589"></a>

## FMotionWarpingTarget::GetTargetTrasform

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 275 · prototype

```
UE_API FTransform FMotionWarpingTarget::GetTargetTrasform() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82375)

<a id="sym-82590"></a>

## FMotionWarpingTarget::CacheOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 276 · prototype

```
UE_API void FMotionWarpingTarget::CacheOffset(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0083.md#sym-82376)

<a id="sym-82591"></a>

## FMotionWarpingTarget::RecalculateOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 277 · prototype

```
UE_API void FMotionWarpingTarget::RecalculateOffset(FTransform & InTransform) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82377)

<a id="sym-82592"></a>

## FMotionWarpingTarget::GetLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 279 · function

```
FVector FMotionWarpingTarget::GetLocation() const
```

AST · строки 279–279

```
279 Возвращает GetTargetTrasform().GetLocation()
```

<a id="sym-82593"></a>

## FMotionWarpingTarget::GetRotation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 280 · function

```
FQuat FMotionWarpingTarget::GetRotation() const
```

AST · строки 280–280

```
280 Возвращает GetTargetTrasform().GetRotation()
```

<a id="sym-82594"></a>

## FMotionWarpingTarget::Rotator

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 281 · function

```
FRotator FMotionWarpingTarget::Rotator() const
```

AST · строки 281–281

```
281 Возвращает GetTargetTrasform().Rotator()
```

<a id="sym-82595"></a>

## FMotionWarpingTarget::operator ==

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 283 · function

```
bool FMotionWarpingTarget::operator ==(const FMotionWarpingTarget & Other) const
```

AST · строки 283–287

```
285 Возвращает Other.Name == Name && Other.Location.Equals(Location) && Other.Rotation.Equals(Rotation) && Other.Component == Component && Other.BoneName == BoneName && Other.bFollowComponent == bFollowComponent && Other.LocationOffsetDirection == LocationOffsetDirection && Other.LocationOffset.Equals(LocationOffset) && Other.RotationOffset.Equals(RotationOffset) && Other.AvatarActor.Get() == AvatarActor.Get()
```

<a id="sym-82596"></a>

## FMotionWarpingTarget::operator !=

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 289 · function

```
bool FMotionWarpingTarget::operator !=(const FMotionWarpingTarget & Other) const
```

AST · строки 289–293

```
291 Возвращает Other.Name != Name || !Other.Location.Equals(Location) || !Other.Rotation.Equals(Rotation) || Other.Component != Component || Other.BoneName != BoneName || Other.bFollowComponent != bFollowComponent || Other.LocationOffsetDirection != LocationOffsetDirection || !Other.LocationOffset.Equals(LocationOffset) || !Other.RotationOffset.Equals(RotationOffset) || Other.AvatarActor.Get() != AvatarActor.Get()
```

<a id="sym-82597"></a>

## FMotionWarpingTarget::GetTargetTransformFromComponent

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 295 · prototype

```
UE_API FTransform FMotionWarpingTarget::GetTargetTransformFromComponent(const USceneComponent * Comp,const FName & BoneName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82373)

<a id="sym-82598"></a>

## URootMotionModifier_Warp::Serialize

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 350 · prototype

```
UE_API void URootMotionModifier_Warp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0083.md#sym-82374)

Комментарий исходника

```
UObject interface
```

<a id="sym-82599"></a>

## URootMotionModifier_Warp::URootMotionModifier_Warp

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 420 · prototype

```
UE_API URootMotionModifier_Warp::URootMotionModifier_Warp(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0083.md#sym-82388)

<a id="sym-82600"></a>

## URootMotionModifier_Warp::Update

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 423 · prototype

```
UE_API void URootMotionModifier_Warp::Update(const FMotionWarpingUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0083.md#sym-82389)

Комментарий исходника

```
~ Begin FRootMotionModifier Interface
```

<a id="sym-82601"></a>

## URootMotionModifier_Warp::OnTargetTransformChanged

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 427 · prototype

```
UE_API void URootMotionModifier_Warp::OnTargetTransformChanged()
```

[Разбор связанной реализации](symbols-0083.md#sym-82390)

Комментарий исходника

```
Event called during update if the target transform changes while the warping is active
```

<a id="sym-82602"></a>

## URootMotionModifier_Warp::OnStateChanged

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 429 · prototype

```
UE_API void URootMotionModifier_Warp::OnStateChanged(ERootMotionModifierState LastState)
```

[Разбор связанной реализации](symbols-0083.md#sym-82391)

<a id="sym-82603"></a>

## URootMotionModifier_Warp::GetSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 431 · prototype

```
UE_API TSharedPtr<FRootMotionModifierSwapState> URootMotionModifier_Warp::GetSwapState() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82392)

<a id="sym-82604"></a>

## URootMotionModifier_Warp::PopulateSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 432 · prototype

```
UE_API void URootMotionModifier_Warp::PopulateSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82393)

<a id="sym-82605"></a>

## URootMotionModifier_Warp::RestoreFromSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 433 · prototype

```
UE_API void URootMotionModifier_Warp::RestoreFromSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState)
```

[Разбор связанной реализации](symbols-0083.md#sym-82394)

<a id="sym-82606"></a>

## URootMotionModifier_Warp::PrintLog

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 436 · prototype

```
UE_API void URootMotionModifier_Warp::PrintLog(const FString & Name,const FTransform & OriginalRootMotion,const FTransform & WarpedRootMotion) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82397)

<a id="sym-82607"></a>

## URootMotionModifier_Warp::GetTargetLocation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 439 · function

```
FVector URootMotionModifier_Warp::GetTargetLocation() const
```

Возвращает результат CachedTargetTransform.GetLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–439

```
439 Возвращает CachedTargetTransform.GetLocation()
```

<a id="sym-82608"></a>

## URootMotionModifier_Warp::GetTargetRotator

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 440 · function

```
FRotator URootMotionModifier_Warp::GetTargetRotator() const
```

AST · строки 440–440

```
440 Возвращает GetTargetRotation().Rotator()
```

<a id="sym-82609"></a>

## URootMotionModifier_Warp::GetTargetRotation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 441 · prototype

```
UE_API FQuat URootMotionModifier_Warp::GetTargetRotation() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82395)

<a id="sym-82610"></a>

## URootMotionModifier_Warp::WarpRotation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 443 · prototype

```
UE_API FQuat URootMotionModifier_Warp::WarpRotation(const FTransform & RootMotionDelta,const FTransform & RootMotionTotal,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0083.md#sym-82396)

<a id="sym-82611"></a>

## UDEPRECATED_RootMotionModifier_SimpleWarp::UDEPRECATED_RootMotionModifier_SimpleWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 485 · prototype

```
UE_API UDEPRECATED_RootMotionModifier_SimpleWarp::UDEPRECATED_RootMotionModifier_SimpleWarp(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0083.md#sym-82398)

<a id="sym-82612"></a>

## UDEPRECATED_RootMotionModifier_SimpleWarp::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 486 · prototype

```
UE_API FTransform UDEPRECATED_RootMotionModifier_SimpleWarp::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0083.md#sym-82399)

<a id="sym-82613"></a>

## URootMotionModifier_Scale::URootMotionModifier_Scale

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 503 · function

```
URootMotionModifier_Scale::URootMotionModifier_Scale(const FObjectInitializer & ObjectInitializer)
```

AST · строки 503–503

```
503 Инициализирует — : Super(ObjectInitializer)
503 Пустое тело функции.
```

<a id="sym-82614"></a>

## URootMotionModifier_Scale::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 505 · function

```
FTransform URootMotionModifier_Scale::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

AST · строки 505–510

```
507 Объявляет — FTransform FinalRootMotion = InRootMotion;
508 Вызывает FinalRootMotion.ScaleTranslation(Scale)
509 Возвращает FinalRootMotion
```

<a id="sym-82615"></a>

## URootMotionModifier_Scale::AddRootMotionModifierScale

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 513 · prototype

```
UE_API URootMotionModifier_Scale * URootMotionModifier_Scale::AddRootMotionModifierScale(UMotionWarpingComponent * InMotionWarpingComp,const UAnimSequenceBase * InAnimation,float InStartTime,float InEndTime,FVector InScale=FVector (1.f))
```

[Разбор связанной реализации](symbols-0083.md#sym-82400)

<a id="sym-82616"></a>

## URootMotionModifier_Blueprintable::URootMotionModifier_Blueprintable

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 531 · function

```
URootMotionModifier_Blueprintable::URootMotionModifier_Blueprintable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 531–531

```
531 Инициализирует — : Super(ObjectInitializer)
531 Пустое тело функции.
```

<a id="sym-82617"></a>

## URootMotionModifier_Blueprintable::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 533 · prototype

```
FTransform URootMotionModifier_Blueprintable::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0083.md#sym-82401)

<a id="sym-82618"></a>

## URootMotionModifier_Blueprintable::BP_ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier.h, строка 536 · prototype

```
UE_API FTransform URootMotionModifier_Blueprintable::BP_ProcessRootMotion(const AActor * Actor,const USkeletalMeshComponent * Mesh,const FTransform & InRootMotion,float DeltaSeconds) const
```

Явное объявление · строки 536–536

```
536 Объявляет событие URootMotionModifier_Blueprintable::BP_ProcessRootMotion для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-82619"></a>

## FMotionDeltaTrackContainer::Init

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 43 · function

```
void FMotionDeltaTrackContainer::Init(int32 InNumTracks)
```

Передаёт управление Tracks.Reserve с аргументами InNumTracks. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Tracks.Reserve(InNumTracks)
```

<a id="sym-82620"></a>

## URootMotionModifier_AdjustmentBlendWarp::URootMotionModifier_AdjustmentBlendWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 63 · prototype

```
UE_API URootMotionModifier_AdjustmentBlendWarp::URootMotionModifier_AdjustmentBlendWarp(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0083.md#sym-82402)

<a id="sym-82621"></a>

## URootMotionModifier_AdjustmentBlendWarp::OnTargetTransformChanged

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 65 · prototype

```
UE_API void URootMotionModifier_AdjustmentBlendWarp::OnTargetTransformChanged()
```

[Разбор связанной реализации](symbols-0083.md#sym-82406)

<a id="sym-82622"></a>

## URootMotionModifier_AdjustmentBlendWarp::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 66 · prototype

```
UE_API FTransform URootMotionModifier_AdjustmentBlendWarp::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0083.md#sym-82407)

<a id="sym-82623"></a>

## URootMotionModifier_AdjustmentBlendWarp::GetIKBoneTransformAndAlpha

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 68 · prototype

```
UE_API void URootMotionModifier_AdjustmentBlendWarp::GetIKBoneTransformAndAlpha(FName BoneName,FTransform & OutTransform,float & OutAlpha) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82414)

<a id="sym-82624"></a>

## URootMotionModifier_AdjustmentBlendWarp::AddRootMotionModifierAdjustmentBlendWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 71 · prototype

```
UE_API URootMotionModifier_AdjustmentBlendWarp * URootMotionModifier_AdjustmentBlendWarp::AddRootMotionModifierAdjustmentBlendWarp(UMotionWarpingComponent * InMotionWarpingComp,const UAnimSequenceBase * InAnimation,float InStartTime,float InEndTime,FName InWarpTargetName,EWarpPointAnimProvider InWarpPointAnimProvider,FTransform InWarpPointAnimTransform,FName InWarpPointAnimBoneName,bool bInWarpTranslation,bool bInIgnoreZAxis,bool bInWarpRotation,bool bInWarpIKBones,const TArray<FName> & InIKBones)
```

[Разбор связанной реализации](symbols-0083.md#sym-82416)

Комментарий исходника

```
UFUNCTION(BlueprintCallable, Category = "Motion Warping")
```

<a id="sym-82625"></a>

## URootMotionModifier_AdjustmentBlendWarp::GetAdjustmentBlendIKBoneTransformAndAlpha

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 76 · prototype

```
UE_API void URootMotionModifier_AdjustmentBlendWarp::GetAdjustmentBlendIKBoneTransformAndAlpha(ACharacter * Character,FName BoneName,FTransform & OutTransform,float & OutAlpha)
```

[Разбор связанной реализации](symbols-0083.md#sym-82415)

Комментарий исходника

```
UFUNCTION(BlueprintPure, Category = "Motion Warping")
```

<a id="sym-82626"></a>

## URootMotionModifier_AdjustmentBlendWarp::PrecomputeWarpedTracks

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 92 · prototype

```
UE_API void URootMotionModifier_AdjustmentBlendWarp::PrecomputeWarpedTracks()
```

[Разбор связанной реализации](symbols-0083.md#sym-82408)

<a id="sym-82627"></a>

## URootMotionModifier_AdjustmentBlendWarp::ExtractWarpedRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 94 · prototype

```
UE_API FTransform URootMotionModifier_AdjustmentBlendWarp::ExtractWarpedRootMotion() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82412)

<a id="sym-82628"></a>

## URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 96 · prototype

```
UE_API void URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtTime(FTransform & OutTransform,const FName & BoneName,float Time) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82403)

<a id="sym-82629"></a>

## URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtTime

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 97 · prototype

```
UE_API void URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtTime(FTransform & OutTransform,int32 TrackIndex,float Time) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82404)

<a id="sym-82630"></a>

## URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtFrame

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 98 · prototype

```
UE_API void URootMotionModifier_AdjustmentBlendWarp::ExtractBoneTransformAtFrame(FTransform & OutTransform,int32 TrackIndex,int32 Frame) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82405)

<a id="sym-82631"></a>

## URootMotionModifier_AdjustmentBlendWarp::DrawDebugWarpedTracks

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 101 · prototype

```
UE_API void URootMotionModifier_AdjustmentBlendWarp::DrawDebugWarpedTracks(float DrawDuration) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82413)

<a id="sym-82632"></a>

## URootMotionModifier_AdjustmentBlendWarp::ExtractMotionDeltaFromRange

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 104 · prototype

```
UE_API void URootMotionModifier_AdjustmentBlendWarp::ExtractMotionDeltaFromRange(const FBoneContainer & BoneContainer,const UAnimSequenceBase * Animation,float StartTime,float EndTime,float SampleRate,FMotionDeltaTrackContainer & OutMotionDeltaTracks)
```

[Разбор связанной реализации](symbols-0083.md#sym-82409)

<a id="sym-82633"></a>

## URootMotionModifier_AdjustmentBlendWarp::AdjustmentBlendWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_AdjustmentBlendWarp.h, строка 106 · prototype

```
UE_API void URootMotionModifier_AdjustmentBlendWarp::AdjustmentBlendWarp(const FBoneContainer & BoneContainer,const FCSPose<FCompactPose> & AdditivePose,const FMotionDeltaTrackContainer & MotionDeltaTracks,FAnimSequenceTrackContainer & Output)
```

[Разбор связанной реализации](symbols-0083.md#sym-82410)

<a id="sym-82634"></a>

## URootMotionModifier_PrecomputedWarp::URootMotionModifier_PrecomputedWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_PrecomputedWarp.h, строка 85 · prototype

```
URootMotionModifier_PrecomputedWarp::URootMotionModifier_PrecomputedWarp(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0083.md#sym-82417)

<a id="sym-82635"></a>

## URootMotionModifier_PrecomputedWarp::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_PrecomputedWarp.h, строка 87 · prototype

```
FTransform URootMotionModifier_PrecomputedWarp::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0083.md#sym-82422)

<a id="sym-82636"></a>

## URootMotionModifier_PrecomputedWarp::GetSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_PrecomputedWarp.h, строка 89 · prototype

```
TSharedPtr<FRootMotionModifierSwapState> URootMotionModifier_PrecomputedWarp::GetSwapState() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82423)

<a id="sym-82637"></a>

## URootMotionModifier_PrecomputedWarp::PopulateSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_PrecomputedWarp.h, строка 90 · prototype

```
void URootMotionModifier_PrecomputedWarp::PopulateSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82424)

<a id="sym-82638"></a>

## URootMotionModifier_PrecomputedWarp::RestoreFromSwapState

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_PrecomputedWarp.h, строка 91 · prototype

```
void URootMotionModifier_PrecomputedWarp::RestoreFromSwapState(TSharedPtr<FRootMotionModifierSwapState> InSwapState)
```

[Разбор связанной реализации](symbols-0083.md#sym-82425)

<a id="sym-82639"></a>

## URootMotionModifier_PrecomputedWarp::SetAlignOffset

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_PrecomputedWarp.h, строка 121 · function

```
void URootMotionModifier_PrecomputedWarp::SetAlignOffset(FTransform NewTransform)
```

Выполняет присваивание AlignOffset из NewTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в AlignOffset значение NewTransform
```

<a id="sym-82640"></a>

## URootMotionModifier_PrecomputedWarp::GetWeight

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_PrecomputedWarp.h, строка 143 · prototype

```
float URootMotionModifier_PrecomputedWarp::GetWeight(float CurrentTime,const FPrecomputedWarpCurve & WarpCurve) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82421)

<a id="sym-82641"></a>

## URootMotionModifier_SkewWarp::URootMotionModifier_SkewWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_SkewWarp.h, строка 17 · prototype

```
UE_API URootMotionModifier_SkewWarp::URootMotionModifier_SkewWarp(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0083.md#sym-82426)

<a id="sym-82642"></a>

## URootMotionModifier_SkewWarp::ProcessRootMotion

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_SkewWarp.h, строка 19 · prototype

```
UE_API FTransform URootMotionModifier_SkewWarp::ProcessRootMotion(const FTransform & InRootMotion,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0083.md#sym-82428)

<a id="sym-82643"></a>

## URootMotionModifier_SkewWarp::WarpTranslation

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_SkewWarp.h, строка 21 · prototype

```
UE_API FVector URootMotionModifier_SkewWarp::WarpTranslation(const FTransform & CurrentTransform,const FVector & DeltaTranslation,const FVector & TotalTranslation,const FVector & TargetLocation)
```

[Разбор связанной реализации](symbols-0083.md#sym-82427)

<a id="sym-82644"></a>

## URootMotionModifier_SkewWarp::DrawInEditor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_SkewWarp.h, строка 24 · prototype

```
UE_API void URootMotionModifier_SkewWarp::DrawInEditor(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * Animation,const FAnimNotifyEvent & NotifyEvent) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82431)

<a id="sym-82645"></a>

## URootMotionModifier_SkewWarp::DrawCanvasInEditor

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_SkewWarp.h, строка 25 · prototype

```
UE_API void URootMotionModifier_SkewWarp::DrawCanvasInEditor(FCanvas & Canvas,FSceneView & View,USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * Animation,const FAnimNotifyEvent & NotifyEvent) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82432)

<a id="sym-82646"></a>

## URootMotionModifier_SkewWarp::GetDebugWarpPointTransform

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_SkewWarp.h, строка 26 · prototype

```
UE_API FTransform URootMotionModifier_SkewWarp::GetDebugWarpPointTransform(USkeletalMeshComponent * MeshComp,const UAnimSequenceBase * InAnimation,const UMirrorDataTable * MirrorTable,const float NotifyEndTime) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82430)

<a id="sym-82647"></a>

## URootMotionModifier_SkewWarp::AddRootMotionModifierSkewWarp

Plugins/Animation/MotionWarping/Source/MotionWarping/Public/RootMotionModifier_SkewWarp.h, строка 30 · prototype

```
UE_API URootMotionModifier_SkewWarp * URootMotionModifier_SkewWarp::AddRootMotionModifierSkewWarp(UMotionWarpingComponent * InMotionWarpingComp,const UAnimSequenceBase * InAnimation,float InStartTime,float InEndTime,FName InWarpTargetName,EWarpPointAnimProvider InWarpPointAnimProvider,FTransform InWarpPointAnimTransform,FName InWarpPointAnimBoneName,bool bInWarpTranslation=true,bool bInIgnoreZAxis=true,bool bInWarpRotation=true,EMotionWarpRotationType InRotationType=EMotionWarpRotationType::Default,EMotionWarpRotationMethod InRotationMethod=EMotionWarpRotationMethod::Slerp,float InWarpRotationTimeMultiplier=1.f,float InWarpMaxRotationRate=0.f)
```

[Разбор связанной реализации](symbols-0083.md#sym-82429)

<a id="sym-82648"></a>

## ACaptureCharacter::ACaptureCharacter

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CaptureCharacter.cpp, строка 12 · function

```
ACaptureCharacter::ACaptureCharacter()
```

AST · строки 12–17

```
15 Записывает в PrimaryActorTick.bCanEverTick значение true
16 Записывает в RetargetComponent значение CreateDefaultSubobject<URetargetComponent>("RetargetComponent")
```

<a id="sym-82649"></a>

## ACaptureCharacter::SetCustomRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CaptureCharacter.cpp, строка 21 · function

```
void ACaptureCharacter::SetCustomRetargetProfile(FRetargetProfile InProfile)
```

Передаёт управление RetargetComponent->SetCustomRetargetProfile с аргументами InProfile. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает RetargetComponent->SetCustomRetargetProfile(InProfile)
```

<a id="sym-82650"></a>

## ACaptureCharacter::GetCustomRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CaptureCharacter.cpp, строка 27 · function

```
FRetargetProfile ACaptureCharacter::GetCustomRetargetProfile()
```

Возвращает результат RetargetComponent->GetCustomRetargetProfile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает RetargetComponent->GetCustomRetargetProfile()
```

<a id="sym-82651"></a>

## ACaptureCharacter::SetSourcePerformer

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CaptureCharacter.cpp, строка 32 · function

```
void ACaptureCharacter::SetSourcePerformer(ACapturePerformer * InPerformer)
```

Передаёт управление RetargetComponent->SetSourcePerformer с аргументами InPerformer. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает RetargetComponent->SetSourcePerformer(InPerformer)
```

<a id="sym-82652"></a>

## ACaptureCharacter::SetRetargetAsset

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CaptureCharacter.cpp, строка 38 · function

```
void ACaptureCharacter::SetRetargetAsset(UIKRetargeter * InRetargetAsset)
```

Передаёт управление RetargetComponent->SetRetargetAsset с аргументами InRetargetAsset. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает RetargetComponent->SetRetargetAsset(InRetargetAsset)
```

<a id="sym-82653"></a>

## ACaptureCharacter::SetForceAllSkeletalMeshesToFollowLeader

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CaptureCharacter.cpp, строка 43 · function

```
void ACaptureCharacter::SetForceAllSkeletalMeshesToFollowLeader(bool InFollowLeader)
```

Передаёт управление RetargetComponent->SetForceMeshesFollowLeader с аргументами InFollowLeader. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает RetargetComponent->SetForceMeshesFollowLeader(InFollowLeader)
```

<a id="sym-82654"></a>

## ACaptureCharacter::GetRetargetComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CaptureCharacter.cpp, строка 48 · function

```
URetargetComponent * ACaptureCharacter::GetRetargetComponent() const
```

AST · строки 48–51

```
50 Возвращает RetargetComponent
```

<a id="sym-82655"></a>

## ACaptureCharacter::PostLoad

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CaptureCharacter.cpp, строка 53 · function

```
void ACaptureCharacter::PostLoad()
```

AST с фрагментами · строки 53–82

```
55 Вызывает Super::PostLoad()
57 Ветка препроцессора — #if WITH_EDITORONLY_DATA
59   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (SourcePerformer_DEPRECATED.IsPending())
63   Записывает в RetargetComponent->SourcePerformer значение SourcePerformer_DEPRECATED
64   Вызывает SourcePerformer_DEPRECATED.Reset()
67   Если (RetargetAsset_DEPRECATED != nullptr)
69     Записывает в RetargetComponent->RetargetAsset значение RetargetAsset_DEPRECATED
70     Записывает в RetargetAsset_DEPRECATED значение nullptr
74   Если (!bForceAllSkeletalMeshesToFollowLeader_DEPRECATED)
76     Записывает в RetargetComponent->bForceOtherMeshesToFollowControlledMesh значение false
77     Записывает в bForceAllSkeletalMeshesToFollowLeader_DEPRECATED значение true
80   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-82656"></a>

## ACapturePerformer::ACapturePerformer

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CapturePerformer.cpp, строка 10 · function

```
ACapturePerformer::ACapturePerformer()
```

AST · строки 10–17

```
13 Записывает в PrimaryActorTick.bCanEverTick значение true
15 Записывает в PerformerComponent значение CreateDefaultSubobject<UPerformerComponent>("PerformerComponent")
16 Записывает в PerformerComponent->ControlledSkeletalMesh.OverrideComponent значение Cast<USkeletalMeshComponent>(GetRootComponent())
```

<a id="sym-82657"></a>

## ACapturePerformer::BeginPlay

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CapturePerformer.cpp, строка 20 · function

```
void ACapturePerformer::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Super::BeginPlay()
```

<a id="sym-82658"></a>

## ACapturePerformer::PostInitializeComponents

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CapturePerformer.cpp, строка 25 · function

```
void ACapturePerformer::PostInitializeComponents()
```

Передаёт управление Super::PostInitializeComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Super::PostInitializeComponents()
```

<a id="sym-82659"></a>

## ACapturePerformer::PostRegisterAllComponents

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CapturePerformer.cpp, строка 30 · function

```
void ACapturePerformer::PostRegisterAllComponents()
```

AST · строки 30–41

```
32 Вызывает Super::PostRegisterAllComponents()
34 Если (!HasAnyFlags(RF_ClassDefaultObject))
36   Записывает в PerformerComponent->ControlledSkeletalMesh.OverrideComponent значение GetSkeletalMeshComponent()
37   Вызывает PerformerComponent->SetLiveLinkSubject(SubjectName)
38   Записывает в PerformerComponent->bForceOtherMeshesToFollowControlledMesh значение bForceAllMeshesToFollowLeader
39   Вызывает PerformerComponent->InitiateAnimation()
```

<a id="sym-82660"></a>

## ACapturePerformer::OnConstruction

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CapturePerformer.cpp, строка 43 · function

```
void ACapturePerformer::OnConstruction(const FTransform & Transform)
```

Передаёт управление Super::OnConstruction с аргументами Transform. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Super::OnConstruction(Transform)
```

<a id="sym-82661"></a>

## ACapturePerformer::PostEditChangeProperty

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CapturePerformer.cpp, строка 49 · function

```
void ACapturePerformer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 49–70

```
51 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
53 Если (PropertyChangedEvent.Property != nullptr)
55   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ACapturePerformer, SubjectName))
57     Вызывает PerformerComponent->InitiateAnimation()
58     Вызывает PerformerComponent->SetLiveLinkSubject(SubjectName)
60   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ACapturePerformer, bForceAllMeshesToFollowLeader))
62     Записывает в PerformerComponent->bForceOtherMeshesToFollowControlledMesh значение bForceAllMeshesToFollowLeader
63     Вызывает PerformerComponent->InitiateAnimation()
65   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ACapturePerformer, bEvaluateAnimation))
67     Вызывает SetEvaluateLiveLinkData(bEvaluateAnimation)
```

<a id="sym-82662"></a>

## ACapturePerformer::SetLiveLinkSubject

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CapturePerformer.cpp, строка 73 · function

```
void ACapturePerformer::SetLiveLinkSubject(FLiveLinkSubjectName Subject)
```

AST · строки 73–77

```
75 Записывает в SubjectName значение Subject
76 Вызывает PerformerComponent->SetLiveLinkSubject(Subject)
```

<a id="sym-82663"></a>

## ACapturePerformer::GetLiveLinkSubject

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CapturePerformer.cpp, строка 79 · function

```
FLiveLinkSubjectName ACapturePerformer::GetLiveLinkSubject() const
```

AST · строки 79–82

```
81 Возвращает PerformerComponent->SubjectName
```

<a id="sym-82664"></a>

## ACapturePerformer::SetEvaluateLiveLinkData

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CapturePerformer.cpp, строка 84 · function

```
void ACapturePerformer::SetEvaluateLiveLinkData(bool bEvaluateLinkLink)
```

AST · строки 84–88

```
86 Записывает в bEvaluateAnimation значение bEvaluateLinkLink
87 Вызывает PerformerComponent->SetEvaluateLiveLinkData(bEvaluateLinkLink)
```

<a id="sym-82665"></a>

## ACapturePerformer::GetEvaluateLiveLinkData

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CapturePerformer.cpp, строка 90 · function

```
bool ACapturePerformer::GetEvaluateLiveLinkData()
```

AST · строки 90–101

```
92 Объявляет — USkeletalMeshComponent* ControlledMesh;
93 Записывает в ControlledMesh значение Cast<USkeletalMeshComponent>(PerformerComponent->ControlledSkeletalMesh.GetComponent(GetOwner()))
94 Объявляет — ULiveLinkInstance* LiveLinkAnimInstance = Cast<ULiveLinkInstance>(ControlledMesh->GetAnimInstance());
96 Если (IsValid(LiveLinkAnimInstance) && IsValid(ControlledMesh))
98   Возвращает LiveLinkAnimInstance->GetEnableLiveLinkEvaluation()
100 Возвращает false
```

<a id="sym-82666"></a>

## ACapturePerformer::SetMocapMesh

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/CapturePerformer.cpp, строка 103 · function

```
void ACapturePerformer::SetMocapMesh(USkeletalMesh * MocapMesh)
```

AST · строки 103–106

```
105 Вызывает GetSkeletalMeshComponent()->SetSkeletalMeshAsset(MocapMesh)
```

<a id="sym-82667"></a>

## FPerformanceCaptureCoreModule::StartupModule

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformanceCaptureCore.cpp, строка 7 · function

```
void FPerformanceCaptureCoreModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-82668"></a>

## FPerformanceCaptureCoreModule::ShutdownModule

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformanceCaptureCore.cpp, строка 12 · function

```
void FPerformanceCaptureCoreModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-82669"></a>

## UPerformerComponent::UPerformerComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 10 · function

```
UPerformerComponent::UPerformerComponent()
```

AST · строки 10–17

```
11 Инициализирует — :bIsDirty(true)
14 Записывает в PrimaryComponentTick.bCanEverTick значение true
15 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
16 Записывает в bTickInEditor значение true
```

<a id="sym-82670"></a>

## UPerformerComponent::DestroyComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 19 · function

```
void UPerformerComponent::DestroyComponent(bool bPromoteChildren)
```

AST · строки 19–32

```
22 Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
23 Вызывает GetOwner()->GetComponents<USkeletalMeshComponent>(SkeletalMeshComponents)
24 Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
26   Вызывает SkeletalMeshComponent->SetUpdateAnimationInEditor(false/* NewUpdateState */)
27   Вызывает SkeletalMeshComponent->SetAnimInstanceClass(nullptr)
28   Вызывает SkeletalMeshComponent->InitAnim(true/* bForceReinit */)
31 Вызывает Super::DestroyComponent(bPromoteChildren)
```

<a id="sym-82671"></a>

## UPerformerComponent::OnRegister

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 34 · function

```
void UPerformerComponent::OnRegister()
```

AST · строки 34–42

```
36 Вызывает Super::OnRegister()
38 Если (bIsDirty)
40   Вызывает InitiateAnimation()
```

<a id="sym-82672"></a>

## UPerformerComponent::PostEditChangeProperty

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 45 · function

```
void UPerformerComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 45–72

```
47 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
49 Если (PropertyChangedEvent.Property != nullptr)
51   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPerformerComponent, SubjectName))
53     Вызывает SetLiveLinkSubject(SubjectName)
54     Записывает в bIsDirty значение true
57   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPerformerComponent, bEvaluateAnimation))
59     Вызывает SetEvaluateLiveLinkData(bEvaluateAnimation)
62   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPerformerComponent, ControlledSkeletalMesh))
64     Записывает в bIsDirty значение true
67   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPerformerComponent, bForceOtherMeshesToFollowControlledMesh))
69     Записывает в bIsDirty значение true
```

<a id="sym-82673"></a>

## UPerformerComponent::TickComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 76 · function

```
void UPerformerComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 76–84

```
78 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
80 Если (bIsDirty)
82   Вызывает InitiateAnimation()
```

<a id="sym-82674"></a>

## UPerformerComponent::SetLiveLinkSubject

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 86 · function

```
void UPerformerComponent::SetLiveLinkSubject(FLiveLinkSubjectName Subject)
```

AST · строки 86–102

```
88 Записывает в SubjectName значение Subject
90 Объявляет — USkeletalMeshComponent* ControlledMesh;
91 Записывает в ControlledMesh значение Cast<USkeletalMeshComponent>(ControlledSkeletalMesh.GetComponent(GetOwner()))
93 Если (ControlledMesh)
95   Объявляет — ULiveLinkInstance* LiveLinkAnimInstance;
96   Записывает в LiveLinkAnimInstance значение Cast<ULiveLinkInstance>(ControlledMesh->GetAnimInstance())
97   Если (LiveLinkAnimInstance)
99     Вызывает LiveLinkAnimInstance->SetSubject(Subject)
```

<a id="sym-82675"></a>

## UPerformerComponent::GetLiveLinkSubject

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 104 · function

```
FLiveLinkSubjectName UPerformerComponent::GetLiveLinkSubject() const
```

AST · строки 104–107

```
106 Возвращает SubjectName
```

<a id="sym-82676"></a>

## UPerformerComponent::SetEvaluateLiveLinkData

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 109 · function

```
void UPerformerComponent::SetEvaluateLiveLinkData(bool bEvaluateLinkLink)
```

AST · строки 109–126

```
111 Записывает в bEvaluateAnimation значение bEvaluateLinkLink
113 Объявляет — USkeletalMeshComponent* ControlledMesh;
114 Записывает в ControlledMesh значение Cast<USkeletalMeshComponent>(ControlledSkeletalMesh.GetComponent(GetOwner()))
116 Если (ControlledMesh)
118   Объявляет — ULiveLinkInstance* LiveLinkAnimInstance;
119   Записывает в LiveLinkAnimInstance значение Cast<ULiveLinkInstance>(ControlledMesh->GetAnimInstance())
121   Если (LiveLinkAnimInstance)
123     Вызывает LiveLinkAnimInstance->EnableLiveLinkEvaluation(bEvaluateLinkLink)
```

<a id="sym-82677"></a>

## UPerformerComponent::GetEvaluateLiveLinkData

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 128 · function

```
bool UPerformerComponent::GetEvaluateLiveLinkData() const
```

AST · строки 128–131

```
130 Возвращает bEvaluateAnimation
```

<a id="sym-82678"></a>

## UPerformerComponent::SetControlledMesh

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 133 · function

```
bool UPerformerComponent::SetControlledMesh(USkeletalMeshComponent * SkeletalMesh)
```

AST · строки 133–146

```
135 Если (SkeletalMesh)
137   Если (SkeletalMesh->GetOwner() == this->GetOwner())
139     Записывает в ControlledSkeletalMesh.OverrideComponent значение SkeletalMesh
140     Записывает в bIsDirty значение true
141     Возвращает true
145 Возвращает false
```

<a id="sym-82679"></a>

## UPerformerComponent::SetForceMeshesFollowLeader

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 148 · function

```
void UPerformerComponent::SetForceMeshesFollowLeader(bool bInBool)
```

AST · строки 148–152

```
150 Записывает в bForceOtherMeshesToFollowControlledMesh значение bInBool
151 Записывает в bIsDirty значение true
```

<a id="sym-82680"></a>

## UPerformerComponent::InitiateAnimation

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/PerformerComponent.cpp, строка 154 · function

```
void UPerformerComponent::InitiateAnimation()
```

AST · строки 154–214

```
156 Объявляет — TArray<USkeletalMeshComponent*> OwnerSkeletalMeshComponents;
157 Вызывает GetOwner()->GetComponents<USkeletalMeshComponent>(OwnerSkeletalMeshComponents)
160 Объявляет — USkeletalMeshComponent* ControlledMesh = Cast<USkeletalMeshComponent>(ControlledSkeletalMesh.GetComponent(GetOwner()));
163 Если (!IsValid(ControlledMesh))
165   Перебор — for (USkeletalMeshComponent* OwnerSkeletalMeshComponent : OwnerSkeletalMeshComponents)
167     Вызывает OwnerSkeletalMeshComponent->SetAnimInstanceClass(nullptr)
168     Вызывает OwnerSkeletalMeshComponent->InitAnim(true /*bForceReinit*/)
169     Вызывает OwnerSkeletalMeshComponent->SetUpdateAnimationInEditor(true)
174 Перебор — for (USkeletalMeshComponent* OwnerSkeletalMeshComponent : OwnerSkeletalMeshComponents)
177   Если (bForceOtherMeshesToFollowControlledMesh)
179     Вызывает OwnerSkeletalMeshComponent->SetLeaderPoseComponent(nullptr)
181   Вызывает OwnerSkeletalMeshComponent->InitAnim(true /*bForceReinit*/)
184   Если (OwnerSkeletalMeshComponent->GetAnimClass()==ULiveLinkInstance::StaticClass())
186     Вызывает OwnerSkeletalMeshComponent->SetAnimInstanceClass(nullptr)
187     Вызывает OwnerSkeletalMeshComponent->InitAnim(true /*bForceReinit*/)
188     Вызывает OwnerSkeletalMeshComponent->SetUpdateAnimationInEditor(true)
192 Перебор — for (USkeletalMeshComponent* OwnerSkeletalMeshComponent : OwnerSkeletalMeshComponents)
194   Если (IsValid(OwnerSkeletalMeshComponent))
196     Если (OwnerSkeletalMeshComponent!=ControlledMesh && bForceOtherMeshesToFollowControlledMesh)
198       Вызывает OwnerSkeletalMeshComponent->SetLeaderPoseComponent(ControlledMesh)
203 Если (IsValid(ControlledMesh))
205   Вызывает ControlledMesh->SetAnimInstanceClass(ULiveLinkInstance::StaticClass())
206   Вызывает ControlledMesh->InitAnim(true /*bForceReinit*/)
207   Вызывает ControlledMesh->SetUpdateAnimationInEditor(true)
208   Записывает в ControlledMesh->bPropagateCurvesToFollowers значение true
209   Записывает в ControlledMesh->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
210   Вызывает SetLiveLinkSubject(SubjectName)
211   Вызывает SetEvaluateLiveLinkData(bEvaluateAnimation)
213 Записывает в bIsDirty значение false
```

<a id="sym-82681"></a>

## URetargetAnimInstance::UpdateCustomRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetAnimInstance.cpp, строка 12 · function

```
void URetargetAnimInstance::UpdateCustomRetargetProfile(const FRetargetProfile & InRetargetProfile)
```

AST · строки 12–16

```
14 Объявляет — FRetargetAnimInstanceProxy& Proxy = GetProxyOnGameThread<FRetargetAnimInstanceProxy>();
15 Записывает в Proxy.RetargetNode->CustomRetargetProfile значение InRetargetProfile
```

<a id="sym-82682"></a>

## URetargetAnimInstance::GetRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetAnimInstance.cpp, строка 18 · function

```
FRetargetProfile URetargetAnimInstance::GetRetargetProfile()
```

AST · строки 18–23

```
20 Объявляет — FRetargetAnimInstanceProxy& Proxy = GetProxyOnGameThread<FRetargetAnimInstanceProxy>();
21 Объявляет — FRetargetProfile OutProfile = Proxy.RetargetNode->CustomRetargetProfile;
22 Возвращает OutProfile
```

<a id="sym-82683"></a>

## URetargetAnimInstance::NativeInitializeAnimation

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetAnimInstance.cpp, строка 25 · function

```
void URetargetAnimInstance::NativeInitializeAnimation()
```

AST · строки 25–29

```
27 Объявляет — FRetargetAnimInstanceProxy& Proxy = GetProxyOnGameThread<FRetargetAnimInstanceProxy>();
28 Вызывает Proxy.Initialize(this)
```

<a id="sym-82684"></a>

## URetargetAnimInstance::ConfigureAnimInstance

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetAnimInstance.cpp, строка 31 · function

```
void URetargetAnimInstance::ConfigureAnimInstance(UIKRetargeter * InIKRetargetAsset,TWeakObjectPtr<USkeletalMeshComponent> InSourceMeshComponent,FRetargetProfile InRetargetProfile)
```

AST · строки 31–35

```
33 Объявляет — FRetargetAnimInstanceProxy& Proxy = GetProxyOnGameThread<FRetargetAnimInstanceProxy>();
34 Вызывает Proxy.ConfigureAnimInstanceProxy(InIKRetargetAsset, InSourceMeshComponent, InRetargetProfile)
```

<a id="sym-82685"></a>

## URetargetAnimInstance::CreateAnimInstanceProxy

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetAnimInstance.cpp, строка 37 · function

```
FAnimInstanceProxy * URetargetAnimInstance::CreateAnimInstanceProxy()
```

AST · строки 37–40

```
39 Возвращает new FRetargetAnimInstanceProxy(this, &RetargetNode)
```

<a id="sym-82686"></a>

## URetargetComponent::URetargetComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 12 · function

```
URetargetComponent::URetargetComponent()
```

AST · строки 12–18

```
15 Записывает в PrimaryComponentTick.bCanEverTick значение true
16 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
17 Записывает в bTickInEditor значение true
```

<a id="sym-82687"></a>

## URetargetComponent::SetCustomRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 20 · function

```
void URetargetComponent::SetCustomRetargetProfile(FRetargetProfile InProfile)
```

AST · строки 20–36

```
22 Записывает в CustomRetargetProfile значение InProfile
24 Объявляет — const TObjectPtr<USkeletalMeshComponent> ControlledMesh = Cast<USkeletalMeshComponent>(ControlledSkeletalMeshComponent.GetComponent(GetOwner()));
25 Если (ControlledMesh)
27   Если (ControlledMesh->GetAnimInstance())
29     Если (URetargetAnimInstance* AnimInstance = Cast<URetargetAnimInstance>(ControlledMesh->GetAnimInstance()))
31       Вызывает AnimInstance->UpdateCustomRetargetProfile(CustomRetargetProfile)
35 Записывает в bIsDirty значение true
```

<a id="sym-82688"></a>

## URetargetComponent::GetCustomRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 38 · function

```
FRetargetProfile URetargetComponent::GetCustomRetargetProfile()
```

AST · строки 38–53

```
41 Объявляет — FRetargetProfile OutProfile;
42 Если (TObjectPtr<USkeletalMeshComponent> ControlledMesh = Cast<USkeletalMeshComponent>(ControlledSkeletalMeshComponent.GetComponent(GetOwner())))
44   Если (ControlledMesh->GetAnimInstance())
46     Если (URetargetAnimInstance* AnimInstance = Cast<URetargetAnimInstance>(ControlledMesh->GetAnimInstance()))
48       Записывает в OutProfile значение AnimInstance->GetRetargetProfile()
52 Возвращает OutProfile
```

<a id="sym-82689"></a>

## URetargetComponent::SetForceMeshesFollowLeader

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 55 · function

```
void URetargetComponent::SetForceMeshesFollowLeader(const bool bInBool)
```

Передаёт управление SetForceOtherMeshesToFollowControlledMesh с аргументами bInBool. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает SetForceOtherMeshesToFollowControlledMesh(bInBool)
```

<a id="sym-82690"></a>

## URetargetComponent::SetSourcePerformer

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 60 · function

```
void URetargetComponent::SetSourcePerformer(ACapturePerformer * InPerformer)
```

AST · строки 60–73

```
62 Если (IsValid(InPerformer))
64   Записывает в SourcePerformer значение InPerformer
65   Вызывает SetSourcePerformerMesh(InPerformer->GetSkeletalMeshComponent())
67 Иначе
69   Записывает в SourcePerformer значение nullptr
70   Вызывает SetSourcePerformerMesh(Cast<USkeletalMeshComponent>(SourceSkeletalMeshComponent.GetComponent(GetOwner())))
72 Записывает в bIsDirty значение true
```

<a id="sym-82691"></a>

## URetargetComponent::SetSourcePerformerMesh

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 75 · function

```
void URetargetComponent::SetSourcePerformerMesh(USkeletalMeshComponent * InPerformerMesh)
```

AST · строки 75–79

```
77 Записывает в SourceSkeletalMeshComponent.OverrideComponent значение InPerformerMesh
78 Записывает в bIsDirty значение true
```

<a id="sym-82692"></a>

## URetargetComponent::SetControlledMesh

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 82 · function

```
void URetargetComponent::SetControlledMesh(USkeletalMeshComponent * InControlledMesh)
```

AST · строки 82–86

```
84 Записывает в ControlledSkeletalMeshComponent.OverrideComponent значение InControlledMesh
85 Записывает в bIsDirty значение true
```

<a id="sym-82693"></a>

## URetargetComponent::SetRetargetAsset

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 88 · function

```
void URetargetComponent::SetRetargetAsset(UIKRetargeter * InRetargetAsset)
```

AST · строки 88–110

```
90 Записывает в RetargetAsset значение InRetargetAsset
93 Если (TObjectPtr<USkeletalMeshComponent> ControlledMesh = Cast<USkeletalMeshComponent>(ControlledSkeletalMeshComponent.GetComponent(GetOwner())))
95   Если (ControlledMesh->GetAnimInstance())
97     Объявляет — URetargetAnimInstance* AnimInstance = Cast<URetargetAnimInstance>(ControlledMesh->GetAnimInstance());
99     Объявляет — const TObjectPtr<USkeletalMeshComponent> SourceMesh = Cast<USkeletalMeshComponent>(SourceSkeletalMeshComponent.GetComponent(GetOwner()));
101     Если (SourceMesh && AnimInstance)
103       Вызывает AnimInstance->ConfigureAnimInstance(RetargetAsset, SourceMesh, CustomRetargetProfile)
104       Вызывает SourceMesh->InitAnim(true /*bForceReinit*/)
106     Вызывает ControlledMesh->InitAnim(true /*bForceReinit*/)
109 Записывает в bIsDirty значение true
```

<a id="sym-82694"></a>

## URetargetComponent::OnRegister

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 112 · function

```
void URetargetComponent::OnRegister()
```

AST · строки 112–138

```
114 Вызывает Super::OnRegister()
116 Записывает в SourceSkeletalMeshComponent.OverrideComponent значение nullptr
118 Объявляет — USkeletalMeshComponent* ControlledMesh = Cast<USkeletalMeshComponent> (ControlledSkeletalMeshComponent.GetComponent(GetOwner()));
120 Если (ControlledMesh)
122   Объявляет — const TObjectPtr<URetargetAnimInstance> AnimInstance = Cast<URetargetAnimInstance>(ControlledMesh->GetAnimInstance());
124   Если (AnimInstance)
126     Вызывает SetForceMeshesFollowLeader(bForceOtherMeshesToFollowControlledMesh)
127     Вызывает SetCustomRetargetProfile(CustomRetargetProfile)
131 Если (!GetOwner()->HasAnyFlags(RF_ClassDefaultObject))
133   Вызывает SetControlledMesh(ControlledMesh)
134   Вызывает SetSourcePerformer(SourcePerformer.Get())
135   Вызывает SetRetargetAsset(RetargetAsset)
136   Вызывает SetForceMeshesFollowLeader(bForceOtherMeshesToFollowControlledMesh)
```

<a id="sym-82695"></a>

## URetargetComponent::TickComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 140 · function

```
void URetargetComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 140–147

```
142 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
143 Если (bIsDirty)
145   Вызывает InitiateAnimation()
```

<a id="sym-82696"></a>

## URetargetComponent::DestroyComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 149 · function

```
void URetargetComponent::DestroyComponent(bool bPromoteChildren)
```

AST · строки 149–167

```
152 Объявляет — TArray<USkeletalMeshComponent*> OwnerSkeletalMeshComponents;
153 Вызывает GetOwner()->GetComponents<USkeletalMeshComponent>(OwnerSkeletalMeshComponents)
155 Перебор — for (USkeletalMeshComponent* OwnerSkeletalMeshComponent : OwnerSkeletalMeshComponents)
158   Если (OwnerSkeletalMeshComponent->GetAnimClass()!=ULiveLinkInstance::StaticClass())
160     Вызывает OwnerSkeletalMeshComponent->SetAnimInstanceClass(nullptr)
161     Вызывает OwnerSkeletalMeshComponent->SetLeaderPoseComponent(nullptr)
162     Вызывает OwnerSkeletalMeshComponent->InitAnim(true /*bForceReinit*/)
163     Вызывает OwnerSkeletalMeshComponent->SetUpdateAnimationInEditor(false)
166 Вызывает Super::DestroyComponent(bPromoteChildren)
```

<a id="sym-82697"></a>

## URetargetComponent::PostEditChangeProperty

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 170 · function

```
void URetargetComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 170–220

```
172 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
174 Если (PropertyChangedEvent.Property != nullptr)
176   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URetargetComponent, SourceSkeletalMeshComponent))
179     Вызывает SetSourcePerformerMesh(nullptr)
182     Если (SourceSkeletalMeshComponent.OverrideComponent == nullptr && SourceSkeletalMeshComponent.OtherActor == nullptr)
184       Записывает в SourceSkeletalMeshComponent.OverrideComponent значение SourceSkeletalMeshComponent.GetComponent(GetOwner())
188   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URetargetComponent, ControlledSkeletalMeshComponent))
191     Вызывает SetControlledMesh(nullptr)
194     Если (ControlledSkeletalMeshComponent.OverrideComponent == nullptr && ControlledSkeletalMeshComponent.OtherActor == nullptr)
196       Записывает в ControlledSkeletalMeshComponent.OverrideComponent значение ControlledSkeletalMeshComponent.GetComponent(GetOwner())
200   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URetargetComponent, bForceOtherMeshesToFollowControlledMesh))
202     Вызывает SetForceOtherMeshesToFollowControlledMesh(bForceOtherMeshesToFollowControlledMesh)
205   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URetargetComponent, RetargetAsset))
207     Вызывает SetRetargetAsset(RetargetAsset)
210   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URetargetComponent, CustomRetargetProfile))
212     Вызывает SetCustomRetargetProfile(CustomRetargetProfile)
215   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URetargetComponent, SourcePerformer))
217     Вызывает SetSourcePerformer(SourcePerformer.Get())
```

<a id="sym-82698"></a>

## URetargetComponent::SetForceOtherMeshesToFollowControlledMesh

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 223 · function

```
void URetargetComponent::SetForceOtherMeshesToFollowControlledMesh(bool bInBool)
```

AST · строки 223–273

```
225 Записывает в bForceOtherMeshesToFollowControlledMesh значение bInBool
227 Объявляет — USkeletalMeshComponent* ControlledMesh = Cast<USkeletalMeshComponent> (ControlledSkeletalMeshComponent.GetComponent(GetOwner()));
228 Объявляет — const USkeletalMeshComponent* SourceMesh = Cast<USkeletalMeshComponent>(SourceSkeletalMeshComponent.GetComponent(GetOwner()));
230 Объявляет — TArray<USkeletalMeshComponent*> OwnerSkeletalMeshComponents;
232 Если (GetOwner())
234   Вызывает GetOwner()->GetComponents<USkeletalMeshComponent>(OwnerSkeletalMeshComponents)
237 Если (IsValid(ControlledMesh) && IsValid(SourceMesh))
239   Перебор — for (USkeletalMeshComponent* OwnerSkeletalMeshComponent : OwnerSkeletalMeshComponents)
241     Если (IsValid(OwnerSkeletalMeshComponent))
243       Объявляет — const bool bShouldResetMesh = OwnerSkeletalMeshComponent->GetAnimClass()!=ULiveLinkInstance::StaticClass() && OwnerSkeletalMeshComponent!=ControlledMesh && OwnerSkeletalMeshComponent!=SourceMesh;
245       Если (bShouldResetMesh)
247         Вызывает OwnerSkeletalMeshComponent->SetAnimInstanceClass(nullptr)
248         Вызывает OwnerSkeletalMeshComponent->InitAnim(true /*bForceReinit*/)
249         Вызывает OwnerSkeletalMeshComponent->SetUpdateAnimationInEditor(true)
250         Вызывает OwnerSkeletalMeshComponent->SetLeaderPoseComponent(nullptr)
255   Если (bForceOtherMeshesToFollowControlledMesh)
258     Перебор — for (USkeletalMeshComponent* OwnerSkeletalMeshComponent : OwnerSkeletalMeshComponents)
260       Вызывает OwnerSkeletalMeshComponent->SetUpdateAnimationInEditor(bInBool)
264       Объявляет — const bool bShouldSetLeaderPose = OwnerSkeletalMeshComponent!=ControlledMesh && OwnerSkeletalMeshComponent->GetAnimClass()!=ULiveLinkInstance::StaticClass() && OwnerSkeletalMeshComponent!=SourceMesh;
265       Если (bShouldSetLeaderPose)
267         Вызывает OwnerSkeletalMeshComponent->SetLeaderPoseComponent(ControlledMesh,true /*ForceUpdate*/, true /*FollowerShouldTickPose*/)
272 Записывает в bIsDirty значение true
```

<a id="sym-82699"></a>

## URetargetComponent::InitiateAnimation

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetComponent.cpp, строка 275 · function

```
void URetargetComponent::InitiateAnimation()
```

AST · строки 275–306

```
277 Объявляет — USkeletalMeshComponent* ControlledMesh = Cast<USkeletalMeshComponent> (ControlledSkeletalMeshComponent.GetComponent(GetOwner()));
278 Объявляет — USkeletalMeshComponent* SourceMesh = Cast<USkeletalMeshComponent>(SourceSkeletalMeshComponent.GetComponent(GetOwner()));
280 Объявляет — const bool bShouldBeReinitialized = IsValid(RetargetAsset) && IsValid(ControlledMesh);
282 Если (bShouldBeReinitialized)
285   Вызывает ControlledMesh->SetAnimInstanceClass(URetargetAnimInstance::StaticClass())
287   Объявляет — TObjectPtr<URetargetAnimInstance> AnimInstance = Cast<URetargetAnimInstance>(ControlledMesh->GetAnimInstance());
289   Если (SourceMesh && SourceMesh->GetOwner() && SourceMesh!=ControlledMesh)
291     Вызывает ControlledMesh->AddTickPrerequisiteComponent(SourceMesh)
294   Если (AnimInstance)
296     Вызывает RetargetAsset->IncrementVersion()
297     Вызывает AnimInstance->ConfigureAnimInstance(RetargetAsset, SourceMesh, CustomRetargetProfile)
298     Вызывает ControlledMesh->SetUpdateAnimationInEditor(true)
299     Записывает в ControlledMesh->bPropagateCurvesToFollowers значение true
300     Записывает в ControlledMesh->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
301     Вызывает ControlledMesh->InitAnim(true /*bForceReinit*/)
303   Вызывает ControlledMesh->InitAnim(true /*bForceReinit*/)
305 Записывает в bIsDirty значение false
```

<a id="sym-82700"></a>

## FRetargetAnimInstanceProxy::FRetargetAnimInstanceProxy

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.cpp, строка 11 · function

```
FRetargetAnimInstanceProxy::FRetargetAnimInstanceProxy(UAnimInstance * InAnimInstance,FAnimNode_RetargetPoseFromMesh * InRetargetNode)
```

AST · строки 11–15

```
12 Инициализирует — : FAnimInstanceProxy(InAnimInstance), RetargetNode(InRetargetNode)
14 Пустое тело функции.
```

<a id="sym-82701"></a>

## FRetargetAnimInstanceProxy::Initialize

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.cpp, строка 17 · function

```
void FRetargetAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST · строки 17–24

```
19 Вызывает FAnimInstanceProxy::Initialize(InAnimInstance)
22 Объявляет — FAnimationInitializeContext InitContext(this);
23 Вызывает RetargetNode->Initialize_AnyThread(InitContext)
```

<a id="sym-82702"></a>

## FRetargetAnimInstanceProxy::PreUpdate

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.cpp, строка 26 · function

```
void FRetargetAnimInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

AST · строки 26–37

```
28 Если (InAnimInstance)
30   Вызывает Super::PreUpdate(InAnimInstance, DeltaSeconds)
32   Если (RetargetNode->HasPreUpdate())
34     Вызывает RetargetNode->PreUpdate(InAnimInstance)
```

<a id="sym-82703"></a>

## FRetargetAnimInstanceProxy::CacheBones

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.cpp, строка 40 · function

```
void FRetargetAnimInstanceProxy::CacheBones()
```

AST · строки 40–48

```
42 Если (bBoneCachesInvalidated)
44   Объявляет — FAnimationCacheBonesContext Context(this);
45   Вызывает RetargetNode->CacheBones_AnyThread(Context)
46   Записывает в bBoneCachesInvalidated значение false
```

<a id="sym-82704"></a>

## FRetargetAnimInstanceProxy::Evaluate

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.cpp, строка 51 · function

```
bool FRetargetAnimInstanceProxy::Evaluate(FPoseContext & Output)
```

AST · строки 51–58

```
53 Вызывает Super::Evaluate(Output)
56 Вызывает RetargetNode->Evaluate_AnyThread(Output)
57 Возвращает true
```

<a id="sym-82705"></a>

## FRetargetAnimInstanceProxy::UpdateAnimationNode

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.cpp, строка 61 · function

```
void FRetargetAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

AST · строки 61–68

```
63 Вызывает Super::UpdateAnimationNode(InContext)
65 Вызывает UpdateCounter.Increment()
67 Вызывает RetargetNode->Update_AnyThread(InContext)
```

<a id="sym-82706"></a>

## FRetargetAnimInstanceProxy::ConfigureAnimInstanceProxy

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.cpp, строка 70 · function

```
void FRetargetAnimInstanceProxy::ConfigureAnimInstanceProxy(UIKRetargeter * InIKRetargetAsset,TWeakObjectPtr<USkeletalMeshComponent> InSourceMeshComponent,FRetargetProfile & InRetargetProfile)
```

AST · строки 70–81

```
72 Записывает в RetargetNode->IKRetargeterAsset значение InIKRetargetAsset
73 Записывает в RetargetNode->RetargetFrom значение ERetargetSourceMode::CustomSkeletalMeshComponent
74 Записывает в RetargetNode->SourceMeshComponent значение InSourceMeshComponent
75 Записывает в RetargetNode->CustomRetargetProfile значение InRetargetProfile
77 Если (FIKRetargetProcessor* Processor = RetargetNode->GetRetargetProcessor())
79   Вызывает Processor->SetNeedsInitialized()
```

<a id="sym-82707"></a>

## FRetargetAnimInstanceProxy::FRetargetAnimInstanceProxy

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.h, строка 23 · prototype

```
FRetargetAnimInstanceProxy::FRetargetAnimInstanceProxy()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-82708"></a>

## FRetargetAnimInstanceProxy::FRetargetAnimInstanceProxy

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.h, строка 25 · prototype

```
FRetargetAnimInstanceProxy::FRetargetAnimInstanceProxy(UAnimInstance * InAnimInstance,FAnimNode_RetargetPoseFromMesh * InRetargetNode)
```

[Разбор связанной реализации](symbols-0083.md#sym-82700)

<a id="sym-82709"></a>

## FRetargetAnimInstanceProxy::Initialize

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.h, строка 29 · prototype

```
void FRetargetAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0083.md#sym-82701)

Комментарий исходника

```
FAnimInstanceProxy Instance
```

<a id="sym-82710"></a>

## FRetargetAnimInstanceProxy::PreUpdate

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.h, строка 30 · prototype

```
void FRetargetAnimInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0083.md#sym-82702)

<a id="sym-82711"></a>

## FRetargetAnimInstanceProxy::CacheBones

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.h, строка 31 · prototype

```
void FRetargetAnimInstanceProxy::CacheBones()
```

[Разбор связанной реализации](symbols-0083.md#sym-82703)

<a id="sym-82712"></a>

## FRetargetAnimInstanceProxy::Evaluate

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.h, строка 32 · prototype

```
bool FRetargetAnimInstanceProxy::Evaluate(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0083.md#sym-82704)

<a id="sym-82713"></a>

## FRetargetAnimInstanceProxy::UpdateAnimationNode

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.h, строка 33 · prototype

```
void FRetargetAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-0083.md#sym-82705)

<a id="sym-82714"></a>

## FRetargetAnimInstanceProxy::ConfigureAnimInstanceProxy

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Private/RetargetInstanceProxy.h, строка 36 · prototype

```
void FRetargetAnimInstanceProxy::ConfigureAnimInstanceProxy(UIKRetargeter * InIKRetargetAsset,TWeakObjectPtr<USkeletalMeshComponent> InSourceMeshComponent,FRetargetProfile & InRetargetProfile)
```

[Разбор связанной реализации](symbols-0083.md#sym-82706)

<a id="sym-82715"></a>

## ACaptureCharacter::ACaptureCharacter

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CaptureCharacter.h, строка 23 · prototype

```
UE_API ACaptureCharacter::ACaptureCharacter()
```

[Разбор связанной реализации](symbols-0083.md#sym-82648)

Комментарий исходника

```
Sets default values for this actor's properties
```

<a id="sym-82716"></a>

## ACaptureCharacter::SetCustomRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CaptureCharacter.h, строка 53 · prototype

```
UE_API void ACaptureCharacter::SetCustomRetargetProfile(FRetargetProfile InProfile)
```

[Разбор связанной реализации](symbols-0083.md#sym-82649)

Комментарий исходника

```
Set a Custom Retarget Profile.
@param InProfile New Retarget Profile.
```

<a id="sym-82717"></a>

## ACaptureCharacter::GetCustomRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CaptureCharacter.h, строка 60 · prototype

```
UE_API FRetargetProfile ACaptureCharacter::GetCustomRetargetProfile()
```

[Разбор связанной реализации](symbols-0083.md#sym-82650)

Комментарий исходника

```
Get a Custom Retarget Profile.
@return Current Custom Retarget Profile.
```

<a id="sym-82718"></a>

## ACaptureCharacter::SetSourcePerformer

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CaptureCharacter.h, строка 67 · prototype

```
UE_API void ACaptureCharacter::SetSourcePerformer(ACapturePerformer * InPerformer)
```

[Разбор связанной реализации](symbols-0083.md#sym-82651)

Комментарий исходника

```
Set the Source CapturePerformer Actor.
@param InPerformer New Performer.
```

<a id="sym-82719"></a>

## ACaptureCharacter::SetRetargetAsset

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CaptureCharacter.h, строка 74 · prototype

```
UE_API void ACaptureCharacter::SetRetargetAsset(UIKRetargeter * InRetargetAsset)
```

[Разбор связанной реализации](symbols-0083.md#sym-82652)

Комментарий исходника

```
Set the Retarget Asset.
@param InRetargetAsset New IKRetarget Asset.
```

<a id="sym-82720"></a>

## ACaptureCharacter::SetForceAllSkeletalMeshesToFollowLeader

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CaptureCharacter.h, строка 81 · prototype

```
UE_API void ACaptureCharacter::SetForceAllSkeletalMeshesToFollowLeader(bool InFollowLeader)
```

[Разбор связанной реализации](symbols-0083.md#sym-82653)

Комментарий исходника

```
Force all Skeletal Meshes to follow the Controlled Skeletal mesh. 
@param InFollowLeader New Bool.
```

<a id="sym-82721"></a>

## ACaptureCharacter::GetRetargetComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CaptureCharacter.h, строка 87 · prototype

```
UE_API URetargetComponent * ACaptureCharacter::GetRetargetComponent() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82654)

Комментарий исходника

```
Return the retarget component
```

<a id="sym-82722"></a>

## ACaptureCharacter::PostLoad

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CaptureCharacter.h, строка 91 · prototype

```
void ACaptureCharacter::PostLoad()
```

[Разбор связанной реализации](symbols-0083.md#sym-82655)

Комментарий исходника

```
UObject interface
```

<a id="sym-82723"></a>

## ACapturePerformer::ACapturePerformer

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CapturePerformer.h, строка 23 · prototype

```
UE_API ACapturePerformer::ACapturePerformer()
```

[Разбор связанной реализации](symbols-0083.md#sym-82656)

Комментарий исходника

```
Sets default values for this actor's properties
```

<a id="sym-82724"></a>

## ACapturePerformer::SetLiveLinkSubject

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CapturePerformer.h, строка 48 · prototype

```
UE_API void ACapturePerformer::SetLiveLinkSubject(FLiveLinkSubjectName Subject)
```

[Разбор связанной реализации](symbols-0083.md#sym-82662)

Комментарий исходника

```
Set the LiveLink Subject Name. Subject must have the Animation Role Type.
@param Subject New LiveLink Subject.
```

<a id="sym-82725"></a>

## ACapturePerformer::GetLiveLinkSubject

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CapturePerformer.h, строка 55 · prototype

```
UE_API FLiveLinkSubjectName ACapturePerformer::GetLiveLinkSubject() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82663)

Комментарий исходника

```
Get the LiveLink Subject Name.
@return FLiveLinkSubjectName Current LiveLink Subject.
```

<a id="sym-82726"></a>

## ACapturePerformer::SetEvaluateLiveLinkData

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CapturePerformer.h, строка 62 · prototype

```
UE_API void ACapturePerformer::SetEvaluateLiveLinkData(bool bEvaluateLinkLink)
```

[Разбор связанной реализации](symbols-0083.md#sym-82664)

Комментарий исходника

```
Set the LiveLink data to update the Skeletal Mesh pose.
@param bEvaluateLinkLink Drive or pause the Skeletal Mesh from LiveLink Subject data.
```

<a id="sym-82727"></a>

## ACapturePerformer::GetEvaluateLiveLinkData

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CapturePerformer.h, строка 69 · prototype

```
UE_API bool ACapturePerformer::GetEvaluateLiveLinkData()
```

[Разбор связанной реализации](symbols-0083.md#sym-82665)

Комментарий исходника

```
Get state of LiveLink data evaluation. True = animation is updated.
@return bool Is LiveLink data being evaluated.
```

<a id="sym-82728"></a>

## ACapturePerformer::SetMocapMesh

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CapturePerformer.h, строка 76 · prototype

```
UE_API void ACapturePerformer::SetMocapMesh(USkeletalMesh * MocapMesh)
```

[Разбор связанной реализации](symbols-0083.md#sym-82666)

Комментарий исходника

```
Set the Skeletal Mesh Asset of the root Skeletal Mesh.
@param MocapMesh New Skeletal Mesh Asset.
```

<a id="sym-82729"></a>

## ACapturePerformer::BeginPlay

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CapturePerformer.h, строка 80 · prototype

```
UE_API void ACapturePerformer::BeginPlay()
```

[Разбор связанной реализации](symbols-0083.md#sym-82657)

Комментарий исходника

```
Called when the game starts or when spawned
```

<a id="sym-82730"></a>

## ACapturePerformer::PostInitializeComponents

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CapturePerformer.h, строка 81 · prototype

```
UE_API void ACapturePerformer::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0083.md#sym-82658)

<a id="sym-82731"></a>

## ACapturePerformer::PostRegisterAllComponents

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CapturePerformer.h, строка 82 · prototype

```
UE_API void ACapturePerformer::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0083.md#sym-82659)

<a id="sym-82732"></a>

## ACapturePerformer::OnConstruction

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CapturePerformer.h, строка 83 · prototype

```
UE_API void ACapturePerformer::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0083.md#sym-82660)

<a id="sym-82733"></a>

## ACapturePerformer::PostEditChangeProperty

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/CapturePerformer.h, строка 86 · prototype

```
UE_API void ACapturePerformer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0083.md#sym-82661)

<a id="sym-82734"></a>

## FPerformanceCaptureCoreModule::StartupModule

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformanceCaptureCore.h, строка 13 · prototype

```
void FPerformanceCaptureCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0083.md#sym-82667)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-82735"></a>

## FPerformanceCaptureCoreModule::ShutdownModule

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformanceCaptureCore.h, строка 14 · prototype

```
void FPerformanceCaptureCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0083.md#sym-82668)

<a id="sym-82736"></a>

## UPerformerComponent::UPerformerComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 22 · prototype

```
UE_API UPerformerComponent::UPerformerComponent()
```

[Разбор связанной реализации](symbols-0083.md#sym-82669)

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-82737"></a>

## UPerformerComponent::SetLiveLinkSubject

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 53 · prototype

```
UE_API void UPerformerComponent::SetLiveLinkSubject(FLiveLinkSubjectName Subject)
```

[Разбор связанной реализации](symbols-0083.md#sym-82674)

Комментарий исходника

```
Set the LiveLink Subject Name. Subject must have the Animation Role Type.
@param Subject New LiveLink Subject.
```

<a id="sym-82738"></a>

## UPerformerComponent::GetLiveLinkSubject

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 60 · prototype

```
UE_API FLiveLinkSubjectName UPerformerComponent::GetLiveLinkSubject() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82675)

Комментарий исходника

```
Get the LiveLink Subject Name.
@return FLiveLinkSubjectName Current LiveLink Subject.
```

<a id="sym-82739"></a>

## UPerformerComponent::SetEvaluateLiveLinkData

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 67 · prototype

```
UE_API void UPerformerComponent::SetEvaluateLiveLinkData(bool bEvaluateLinkLink)
```

[Разбор связанной реализации](symbols-0083.md#sym-82676)

Комментарий исходника

```
Set the LiveLink data to update the Skeletal Mesh pose.
@param bEvaluateLinkLink Drive or pause the Skeletal Mesh from LiveLink Subject data.
```

<a id="sym-82740"></a>

## UPerformerComponent::GetEvaluateLiveLinkData

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 74 · prototype

```
UE_API bool UPerformerComponent::GetEvaluateLiveLinkData() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82677)

Комментарий исходника

```
Get the LiveLink Evaluation State. Subject must have the Animation Role Type.
@return bool Is LiveLink data being evaluated.
```

<a id="sym-82741"></a>

## UPerformerComponent::SetControlledMesh

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 82 · prototype

```
UE_API bool UPerformerComponent::SetControlledMesh(USkeletalMeshComponent * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0083.md#sym-82678)

Комментарий исходника

```
Set the controlled skeletal mesh component. Must be a member of the owner actor of this component.
@param SkeletalMesh New SkeletalMesh.
@return bool Was the given skeletal mesh component successfully applied.
```

<a id="sym-82742"></a>

## UPerformerComponent::SetForceMeshesFollowLeader

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 89 · prototype

```
UE_API void UPerformerComponent::SetForceMeshesFollowLeader(bool bInBool)
```

[Разбор связанной реализации](symbols-0083.md#sym-82679)

Комментарий исходника

```
Set the bForceOtherMeshesToFollowControlledMesh variable. Changing will re-initialise animation.
@param bInBool DForce all other skeletal meshes in the Owner Actor to follow the pose of the Controlled Skeletal Mesh.
```

<a id="sym-82743"></a>

## UPerformerComponent::DestroyComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 92 · prototype

```
UE_API void UPerformerComponent::DestroyComponent(bool bPromoteChildren)
```

[Разбор связанной реализации](symbols-0083.md#sym-82670)

<a id="sym-82744"></a>

## UPerformerComponent::OnRegister

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 94 · prototype

```
UE_API void UPerformerComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0083.md#sym-82671)

<a id="sym-82745"></a>

## UPerformerComponent::PostEditChangeProperty

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 96 · prototype

```
UE_API void UPerformerComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0083.md#sym-82672)

<a id="sym-82746"></a>

## UPerformerComponent::TickComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 101 · prototype

```
UE_API void UPerformerComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0083.md#sym-82673)

Комментарий исходника

```
Called every frame
```

<a id="sym-82747"></a>

## UPerformerComponent::InitiateAnimation

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/PerformerComponent.h, строка 102 · prototype

```
UE_API void UPerformerComponent::InitiateAnimation()
```

[Разбор связанной реализации](symbols-0083.md#sym-82680)

<a id="sym-82748"></a>

## URetargetAnimInstance::ConfigureAnimInstance

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetAnimInstance.h, строка 34 · prototype

```
void URetargetAnimInstance::ConfigureAnimInstance(UIKRetargeter * InIKRetargetAsset,TWeakObjectPtr<USkeletalMeshComponent> InSourceMeshComponent,FRetargetProfile InRetargetProfile)
```

[Разбор связанной реализации](symbols-0083.md#sym-82684)

Комментарий исходника

```
Configure Retarget AnimInstance
@param InIKRetargetAsset IKRetargeter Asset to use for retargeting.
@param InSourceMeshComponent The mesh component that is the source of motion.
@param InRetargetProfile Retarget Profile struct to use.
```

<a id="sym-82749"></a>

## URetargetAnimInstance::UpdateCustomRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetAnimInstance.h, строка 40 · prototype

```
void URetargetAnimInstance::UpdateCustomRetargetProfile(const FRetargetProfile & InRetargetProfile)
```

[Разбор связанной реализации](symbols-0083.md#sym-82681)

Комментарий исходника

```
Update the RetargetProfile.
@param InRetargetProfile Retarget Profile struct to use.
```

<a id="sym-82750"></a>

## URetargetAnimInstance::GetRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetAnimInstance.h, строка 46 · prototype

```
FRetargetProfile URetargetAnimInstance::GetRetargetProfile()
```

[Разбор связанной реализации](symbols-0083.md#sym-82682)

Комментарий исходника

```
Retrieve the current RetargetProfile struct.
@return  Retarget Profile struct to use.
```

<a id="sym-82751"></a>

## URetargetAnimInstance::NativeInitializeAnimation

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetAnimInstance.h, строка 50 · prototype

```
void URetargetAnimInstance::NativeInitializeAnimation()
```

[Разбор связанной реализации](symbols-0083.md#sym-82683)

Комментарий исходника

```
UAnimInstance interface
```

<a id="sym-82752"></a>

## URetargetAnimInstance::CreateAnimInstanceProxy

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetAnimInstance.h, строка 51 · prototype

```
FAnimInstanceProxy * URetargetAnimInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-0083.md#sym-82685)

<a id="sym-82753"></a>

## URetargetComponent::URetargetComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 23 · prototype

```
UE_API URetargetComponent::URetargetComponent()
```

[Разбор связанной реализации](symbols-0083.md#sym-82686)

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-82754"></a>

## URetargetComponent::SetSourcePerformerMesh

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 67 · prototype

```
UE_API void URetargetComponent::SetSourcePerformerMesh(USkeletalMeshComponent * InPerformerMesh)
```

[Разбор связанной реализации](symbols-0083.md#sym-82691)

Комментарий исходника

```
Set the Source Performer Mesh.
@param InPerformerMesh New Source Skeletal Mesh.
```

<a id="sym-82755"></a>

## URetargetComponent::SetControlledMesh

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 74 · prototype

```
UE_API void URetargetComponent::SetControlledMesh(USkeletalMeshComponent * InControlledMesh)
```

[Разбор связанной реализации](symbols-0083.md#sym-82692)

Комментарий исходника

```
Set the Controlled Skeletal Mesh.
@param InControlledMesh New Controlled Skeletal Mesh Component.
```

<a id="sym-82756"></a>

## URetargetComponent::SetRetargetAsset

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 81 · prototype

```
UE_API void URetargetComponent::SetRetargetAsset(UIKRetargeter * InRetargetAsset)
```

[Разбор связанной реализации](symbols-0083.md#sym-82693)

Комментарий исходника

```
Set the Retarget Asset.
@param InRetargetAsset New IKRetarget Asset.
```

<a id="sym-82757"></a>

## URetargetComponent::SetCustomRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 88 · prototype

```
UE_API void URetargetComponent::SetCustomRetargetProfile(FRetargetProfile InProfile)
```

[Разбор связанной реализации](symbols-0083.md#sym-82687)

Комментарий исходника

```
Set a Custom Retarget Profile.
@param InProfile New Retarget Profile.
```

<a id="sym-82758"></a>

## URetargetComponent::GetCustomRetargetProfile

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 95 · prototype

```
UE_API FRetargetProfile URetargetComponent::GetCustomRetargetProfile()
```

[Разбор связанной реализации](symbols-0083.md#sym-82688)

Комментарий исходника

```
Get Retarget Profile.
@return Current Custom Retarget Profile.
```

<a id="sym-82759"></a>

## URetargetComponent::SetForceMeshesFollowLeader

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 102 · prototype

```
UE_API void URetargetComponent::SetForceMeshesFollowLeader(bool bInBool)
```

[Разбор связанной реализации](symbols-0083.md#sym-82689)

Комментарий исходника

```
Set the bForceOtherMeshesToFollowControlledMesh variable. Changing will re-initialise animation.
@param bInBool Force all other skeletal meshes in the Owner Actor to follow the pose of the Controlled Skeletal Mesh.
```

<a id="sym-82760"></a>

## URetargetComponent::SetSourcePerformer

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 109 · prototype

```
UE_API void URetargetComponent::SetSourcePerformer(ACapturePerformer * InPerformer)
```

[Разбор связанной реализации](symbols-0083.md#sym-82690)

Комментарий исходника

```
Set the Source CapturePerformer Actor.
@param InPerformer New Performer.
```

<a id="sym-82761"></a>

## URetargetComponent::OnRegister

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 113 · prototype

```
UE_API void URetargetComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0083.md#sym-82694)

Комментарий исходника

```
Called when the game starts
```

<a id="sym-82762"></a>

## URetargetComponent::TickComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 114 · prototype

```
UE_API void URetargetComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0083.md#sym-82695)

<a id="sym-82763"></a>

## URetargetComponent::DestroyComponent

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 115 · prototype

```
UE_API void URetargetComponent::DestroyComponent(bool bPromoteChildren)
```

[Разбор связанной реализации](symbols-0083.md#sym-82696)

<a id="sym-82764"></a>

## URetargetComponent::PostEditChangeProperty

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 118 · prototype

```
UE_API void URetargetComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0083.md#sym-82697)

<a id="sym-82765"></a>

## URetargetComponent::IsSourcePerformerNull

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 122 · function

```
bool URetargetComponent::IsSourcePerformerNull() const
```

Возвращает результат SourcePerformer.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает SourcePerformer.IsNull()
```

<a id="sym-82766"></a>

## URetargetComponent::InitiateAnimation

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 128 · prototype

```
UE_API void URetargetComponent::InitiateAnimation()
```

[Разбор связанной реализации](symbols-0083.md#sym-82699)

<a id="sym-82767"></a>

## URetargetComponent::SetForceOtherMeshesToFollowControlledMesh

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/Public/RetargetComponent.h, строка 130 · prototype

```
UE_API void URetargetComponent::SetForceOtherMeshesToFollowControlledMesh(bool bInBool)
```

[Разбор связанной реализации](symbols-0083.md#sym-82698)

<a id="sym-82768"></a>

## FCaptureCharacterCustomization::MakeInstance

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCoreEditor/Private/CaptureCharacterCustomization.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FCaptureCharacterCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FCaptureCharacterCustomization>()
```

<a id="sym-82769"></a>

## FCaptureCharacterCustomization::CustomizeDetails

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCoreEditor/Private/CaptureCharacterCustomization.cpp, строка 20 · function

```
void FCaptureCharacterCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–34

```
22 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
23 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
26 Если (CustomizedObjects.Num() != 1)
28   Завершает вызов без значения
31 Записывает в CustomizedCharacter значение Cast<ACaptureCharacter>(CustomizedObjects[0])
33 Вызывает CustomizePerformanceCaptureCategory(DetailBuilder)
```

<a id="sym-82770"></a>

## FCaptureCharacterCustomization::CustomizePerformanceCaptureCategory

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCoreEditor/Private/CaptureCharacterCustomization.cpp, строка 36 · function

```
void FCaptureCharacterCustomization::CustomizePerformanceCaptureCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 36–57

```
39 Объявляет — TObjectPtr<URetargetComponent> CustomizedRetargetComponent = CustomizedCharacter->GetRetargetComponent();
41 Если (CustomizedRetargetComponent == nullptr)
43   Завершает вызов без значения
46 Объявляет — IDetailCategoryBuilder& PCapCategory = DetailBuilder.EditCategory("Performance Capture", LOCTEXT("PerformanceCaptureCategoryName", "Performance Capture"));
48 Объявляет — const TArray<UObject*> CustomizedRetargetComponentObjects = { CustomizedRetargetComponent };
49 Вызывает PCapCategory.AddExternalObjectProperty(CustomizedRetargetComponentObjects, GET_MEMBER_NAME_CHECKED(URetargetComponent, ControlledSkeletalMeshComponent))
50 Вызывает PCapCategory.AddExternalObjectProperty(CustomizedRetargetComponentObjects, GET_MEMBER_NAME_CHECKED(URetargetComponent, bForceOtherMeshesToFollowControlledMesh))
51 Вызывает PCapCategory.AddExternalObjectProperty(CustomizedRetargetComponentObjects, GET_MEMBER_NAME_CHECKED(URetargetComponent, RetargetAsset))
52 Вызывает PCapCategory.AddExternalObjectProperty(CustomizedRetargetComponentObjects, GET_MEMBER_NAME_CHECKED(URetargetComponent, CustomRetargetProfile))
53 Вызывает PCapCategory.AddExternalObjectProperty(CustomizedRetargetComponentObjects, GET_MEMBER_NAME_CHECKED(URetargetComponent, SourceSkeletalMeshComponent))
55 Объявляет — IDetailGroup& CharacterGroup = PCapCategory.AddGroup("Character", LOCTEXT("PerformanceCaptureCharacterGroupName", "Character"));
56 Вызывает CharacterGroup.AddExternalObjectProperty(CustomizedRetargetComponentObjects, GET_MEMBER_NAME_CHECKED(URetargetComponent, SourcePerformer), EPropertyLocation::Default, FAddPropertyParams())
```

<a id="sym-82771"></a>

## FCaptureCharacterCustomization::MakeInstance

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCoreEditor/Private/CaptureCharacterCustomization.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FCaptureCharacterCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0083.md#sym-82768)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-82772"></a>

## FCaptureCharacterCustomization::CustomizeDetails

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCoreEditor/Private/CaptureCharacterCustomization.h, строка 22 · prototype

```
void FCaptureCharacterCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0083.md#sym-82769)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it */
static TSharedRef<IDetailCustomization> MakeInstance();

//~ Begin IDetailCustomization interface
```

<a id="sym-82773"></a>

## FCaptureCharacterCustomization::CustomizePerformanceCaptureCategory

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCoreEditor/Private/CaptureCharacterCustomization.h, строка 26 · prototype

```
void FCaptureCharacterCustomization::CustomizePerformanceCaptureCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0083.md#sym-82770)

<a id="sym-82774"></a>

## FPerformanceCaptureCoreEditorModule::StartupModule

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCoreEditor/Private/PerformanceCaptureCoreEditor.cpp, строка 14 · function

```
void FPerformanceCaptureCoreEditorModule::StartupModule()
```

AST · строки 14–23

```
16 Записывает в CaptureCharacterName значение ACaptureCharacter::StaticClass()->GetFName()
18 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
19 Вызывает PropertyEditorModule.RegisterCustomClassLayout( ACaptureCharacter::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCaptureCharacterCustomization::MakeInstance) )
```

<a id="sym-82775"></a>

## FPerformanceCaptureCoreEditorModule::ShutdownModule

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCoreEditor/Private/PerformanceCaptureCoreEditor.cpp, строка 25 · function

```
void FPerformanceCaptureCoreEditorModule::ShutdownModule()
```

AST · строки 25–31

```
27 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
29   Вызывает PropertyModule->UnregisterCustomClassLayout(CaptureCharacterName)
```

<a id="sym-82776"></a>

## LLM_DEFINE_TAG

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 41 · prototype

```
LLM_DEFINE_TAG(Animation_RigidBodyWithControl)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-82777"></a>

## FAnimNode_RigidBodyWithControl::FAnimNode_RigidBodyWithControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 127 · function

```
FAnimNode_RigidBodyWithControl::FAnimNode_RigidBodyWithControl()
```

AST · строки 127–200

```
128 Инициализирует — : OverridePhysicsAsset(nullptr) , PreviousCompWorldSpaceTM() , CurrentTransform() , PreviousTransform() , PhysicsAssetToUse(nullptr) , OverrideWorldGravity(0.0f) , ExternalForce(0.0f) , ComponentLinearAccScale(0.0f) , ComponentLinearVelScale(0.0f) , ComponentAppliedLinearAccClamp(10000.0f) , SimSpaceSettings() , CachedBoundsScale(1.2f) , bUpdateCacheEveryFrame(true) , BaseBoneRef() , OverlapChannel(ECC_WorldStatic) , SimulationSpace(ESimulationSpace::ComponentSpace) , bCalculateVelocitiesForWorldGeometry(true) , bForceDisableCollisionBetweenConstraintBodies(false) , bUseExternalClothCollision(false) , bMakeKinematicConstraints(true) , ResetSimulatedTeleportType(ETeleportType::None) , bEnableWorldGeometry(false) , bWorldGeometryCollisionEnabledHasPhysics(true) , bWorldGeometryCollisionEnabledHasQuery(false) , bWorldGeometryCollisionEnabledHasProbe(false) , bOverrideWorldGravity(false) , bTransferBoneVelocities(false) , bFreezeIncomingPoseOnStart(false) , PhysicsAssetConditioningConstraintPosition(MapConstraintsBehaviorType::None) , PhysicsAssetConditioningConstraintOrientation(MapConstraintsBehaviorType::None) , WorldSpaceMinimumScale(0.01f) , EvaluationResetTime(0.01f) , bEnableControls(false) , PhysicsAssetAuthoredSkeletalMesh(nullptr) , bEnabled(false) , bSimulationStarted(false) , bCheckForBodyTransformInit(false) , bHaveSetupControls(false) , SimulationTiming(ESimulationTiming::Synchronous) , WorldTimeSeconds(0.0f) , LastEvalTimeSeconds(0.0f) , AccumulatedDeltaTime(0.0f) , AnimPhysicsMinDeltaTime(0.0f) , bSimulateAnimPhysicsAfterReset(false) , SkelMeshCompWeakPtr() , Simulation(nullptr) , SolverSettings() , SolverIterations() , SimulationTask() , OutputBoneData() , Bodies() , SkeletonBoneIndexToBodyIndex() , BodyAnimData() , PendingRadialForces() , PerSolverField() , ComponentsInSim() , ComponentsInSimTick(0) , WorldSpaceGravity(0.0f) , TotalMass(0.0f) , CachedBounds(FVector::ZeroVector, 0.0f) , QueryParams(NAME_None, FCollisionQueryParams::GetUnknownStatId()) , UnsafeWorld(nullptr) , UnsafeOwner(nullptr) , SkeletalMeshAtLastPhysicsInit(nullptr) , CapturedBoneVelocityBoneContainer() , CapturedBoneVelocityPose() , CapturedFrozenPose() , CapturedFrozenCurves() , PreviousComponentLinearVelocity(0.0f) , PreviousSimulationSpaceTransform() , PreviousPreviousSimulationSpaceTransform()
199 Пустое тело функции.
```

<a id="sym-82778"></a>

## FAnimNode_RigidBodyWithControl::~FAnimNode_RigidBodyWithControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 202 · function

```
FAnimNode_RigidBodyWithControl::~FAnimNode_RigidBodyWithControl()
```

Передаёт управление DestroyPhysicsSimulation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает DestroyPhysicsSimulation()
```

<a id="sym-82779"></a>

## FAnimNode_RigidBodyWithControl::GatherDebugData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 207 · function

```
void FAnimNode_RigidBodyWithControl::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 207–223

```
209 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
210 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
212 Обновляет DebugLine операцией += с "("
213 Вызывает AddDebugNodeData(DebugLine)
214 Обновляет DebugLine операцией += с ")"
216 Вызывает DebugData.AddDebugItem(DebugLine)
218 Объявляет — const bool bUsingFrozenPose = bFreezeIncomingPoseOnStart && bSimulationStarted && (CapturedFrozenPose.GetPose().GetNumBones() > 0);
219 Если (!bUsingFrozenPose)
221   Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-82780"></a>

## FAnimNode_RigidBodyWithControl::Initialize_AnyThread

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 225 · function

```
void FAnimNode_RigidBodyWithControl::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 225–235

```
227 Вызывает Super::Initialize_AnyThread(Context)
229 Ветка препроцессора — #if WITH_EDITOR
230   Если (GIsReinstancing)
232     Вызывает InitPhysics(Cast<UAnimInstance>(Context.GetAnimInstanceObject()))
```

<a id="sym-82781"></a>

## FAnimNode_RigidBodyWithControl::UpdateComponentPose_AnyThread

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 238 · function

```
void FAnimNode_RigidBodyWithControl::UpdateComponentPose_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 238–262

```
240 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateComponentPose_AnyThread)
242 Если (bFreezeIncomingPoseOnStart && bSimulationStarted && ResetSimulatedTeleportType == ETeleportType::None)
246   Если (CapturedFrozenPose.GetPose().GetNumBones() > 0)
249   Иначе
253     Объявляет — FAnimationUpdateContext FrozenContext = Context.FractionalWeightAndTime(1.f, 0.f);
255     Вызывает Super::UpdateComponentPose_AnyThread(FrozenContext)
258 Иначе
260   Вызывает Super::UpdateComponentPose_AnyThread(Context)
```

<a id="sym-82782"></a>

## FAnimNode_RigidBodyWithControl::EvaluateComponentPose_AnyThread

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 264 · function

```
void FAnimNode_RigidBodyWithControl::EvaluateComponentPose_AnyThread(FComponentSpacePoseContext & Output)
```

AST с фрагментами · строки 264–296

```
266 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateComponentPose_AnyThread)
267 Если (bFreezeIncomingPoseOnStart && bSimulationStarted)
271   Если (ResetSimulatedTeleportType == ETeleportType::None && (CapturedFrozenPose.GetPose().GetNumBones() > 0))
273     Вызывает Output.Pose.CopyPose(CapturedFrozenPose)
274     Вызывает Output.Curve.CopyFrom(CapturedFrozenCurves)
277   Иначе
279     Вызывает Super::EvaluateComponentPose_AnyThread(Output)
280     Вызывает CapturedFrozenPose.CopyPose(Output.Pose)
281     Вызывает CapturedFrozenCurves.CopyFrom(Output.Curve)
284 Иначе
286   Вызывает Super::EvaluateComponentPose_AnyThread(Output)
291 Если (bTransferBoneVelocities && !bSimulationStarted)
293   Вызывает CapturedBoneVelocityPose.CopyPose(Output.Pose)
294   Вызывает CapturedBoneVelocityPose.CopyAndAssignBoneContainer(CapturedBoneVelocityBoneContainer)
```

<a id="sym-82783"></a>

## FAnimNode_RigidBodyWithControl::InitializeNewBodyTransformsDuringSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 298 · function

```
void FAnimNode_RigidBodyWithControl::InitializeNewBodyTransformsDuringSimulation(FComponentSpacePoseContext & Output,const FTransform & ComponentTransform,const FTransform & BaseBoneTM)
```

AST · строки 298–334

```
301 Перебор — for (const UE::PhysicsControl::FOutputBoneData& OutputData : OutputBoneData)
303   Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
304   Объявляет — FBodyAnimData& BodyData = BodyAnimData[BodyIndex];
305   Если (!BodyData.bBodyTransformInitialized)
307     Записывает в BodyData.bBodyTransformInitialized значение true
310     Если (OutputData.ParentBodyIndex != INDEX_NONE)
312       Вызывает ensure(BodyAnimData[OutputData.ParentBodyIndex].bBodyTransformInitialized)
314       Объявляет — FTransform BodyRelativeTransform = FTransform::Identity;
315       Перебор — for (const FCompactPoseBoneIndex& CompactBoneIndex : OutputData.BoneIndicesToParentBody)
317         Объявляет — const FTransform& LocalSpaceTM = Output.Pose.GetLocalSpaceTransform(CompactBoneIndex);
318         Записывает в BodyRelativeTransform значение BodyRelativeTransform * LocalSpaceTM
321       Объявляет — const FTransform WSBodyTM = BodyRelativeTransform * Bodies[OutputData.ParentBodyIndex]->GetWorldTransform();
322       Вызывает Bodies[BodyIndex]->InitWorldTransform(WSBodyTM)
325     Иначе
327       Объявляет — const FTransform& ComponentSpaceTM = Output.Pose.GetComponentSpaceTransform(OutputData.CompactPoseBoneIndex);
328       Объявляет — const FTransform BodyTM = ConvertCSTransformToSimSpace(SimulationSpace, ComponentSpaceTM, ComponentTransform, BaseBoneTM);
330       Вызывает Bodies[BodyIndex]->InitWorldTransform(BodyTM)
```

<a id="sym-82784"></a>

## FAnimNode_RigidBodyWithControl::InitSimulationSpace

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 336 · function

```
void FAnimNode_RigidBodyWithControl::InitSimulationSpace(const FTransform & ComponentToWorld,const FTransform & BoneToComponent)
```

AST · строки 336–343

```
340 Записывает в SimulationSpaceTransform значение SpaceToWorldTransform(SimulationSpace, ComponentToWorld, BoneToComponent)
341 Записывает в PreviousSimulationSpaceTransform значение SimulationSpaceTransform
342 Записывает в PreviousPreviousSimulationSpaceTransform значение SimulationSpaceTransform
```

<a id="sym-82785"></a>

## FAnimNode_RigidBodyWithControl::CalculateSimulationSpaceMotion

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 345 · function

```
void FAnimNode_RigidBodyWithControl::CalculateSimulationSpaceMotion(const float Dt,const FSimSpaceSettings & Settings,FVector & SpaceLinearVel,FVector & SpaceAngularVel,FVector & SpaceLinearAcc,FVector & SpaceAngularAcc)
```

AST · строки 345–410

```
353 Записывает в SpaceLinearVel значение FVector::ZeroVector
354 Записывает в SpaceAngularVel значение FVector::ZeroVector
355 Записывает в SpaceLinearAcc значение FVector::ZeroVector
356 Записывает в SpaceAngularAcc значение FVector::ZeroVector
359 Если ((Settings.WorldAlpha == 0.0f) || (Dt < UE_SMALL_NUMBER))
361   Завершает вызов без значения
365 Если (SimulationSpace == ESimulationSpace::WorldSpace)
367   Записывает в SpaceLinearVel значение Settings.ExternalLinearVelocity
368   Записывает в SpaceAngularVel значение Settings.ExternalAngularVelocity
369   Завершает вызов без значения
373 Объявляет — FVector PrevSpaceLinearVel = Chaos::FVec3::CalculateVelocity( PreviousPreviousSimulationSpaceTransform.GetTranslation(), PreviousSimulationSpaceTransform.GetTranslation(), Dt);
375 Записывает в SpaceLinearVel значение Chaos::FVec3::CalculateVelocity( PreviousSimulationSpaceTransform.GetTranslation(), SimulationSpaceTransform.GetTranslation(), Dt)
377 Записывает в SpaceLinearAcc значение (SpaceLinearVel - PrevSpaceLinearVel) / Dt
380 Объявляет — FVector PrevSpaceAngularVel = Chaos::FRotation3::CalculateAngularVelocity( PreviousPreviousSimulationSpaceTransform.GetRotation(), PreviousSimulationSpaceTransform.GetRotation(), Dt);
382 Записывает в SpaceAngularVel значение Chaos::FRotation3::CalculateAngularVelocity( PreviousSimulationSpaceTransform.GetRotation(), SimulationSpaceTransform.GetRotation(), Dt)
384 Записывает в SpaceAngularAcc значение (SpaceAngularVel - PrevSpaceAngularVel) / Dt
387 Обновляет SpaceLinearVel.Z операцией *= с Settings.VelocityScaleZ
388 Обновляет SpaceLinearAcc.Z операцией *= с Settings.VelocityScaleZ
391 Записывает в SpaceLinearVel значение SpaceLinearVel.GetClampedToMaxSize(Settings.MaxLinearVelocity) + Settings.ExternalLinearVelocity
392 Записывает в SpaceAngularVel значение SpaceAngularVel.GetClampedToMaxSize(Settings.MaxAngularVelocity) + Settings.ExternalAngularVelocity
393 Записывает в SpaceLinearAcc значение SpaceLinearAcc.GetClampedToMaxSize(Settings.MaxLinearAcceleration)
394 Записывает в SpaceAngularAcc значение SpaceAngularAcc.GetClampedToMaxSize(Settings.MaxAngularAcceleration)
397 Записывает в SpaceLinearVel значение SimulationSpaceTransform.InverseTransformVector(SpaceLinearVel)
398 Записывает в SpaceAngularVel значение SimulationSpaceTransform.InverseTransformVectorNoScale(SpaceAngularVel)
399 Записывает в SpaceLinearAcc значение SimulationSpaceTransform.InverseTransformVector(SpaceLinearAcc)
400 Записывает в SpaceAngularAcc значение SimulationSpaceTransform.InverseTransformVectorNoScale(SpaceAngularAcc)
403 Обновляет SpaceLinearVel операцией *= с Settings.WorldAlpha
404 Обновляет SpaceLinearAcc операцией *= с Settings.WorldAlpha
405 Обновляет SpaceAngularVel операцией *= с Settings.WorldAlpha
406 Обновляет SpaceAngularAcc операцией *= с Settings.WorldAlpha
408 Записывает в PreviousPreviousSimulationSpaceTransform значение PreviousSimulationSpaceTransform
409 Записывает в PreviousSimulationSpaceTransform значение SimulationSpaceTransform
```

<a id="sym-82786"></a>

## FAnimNode_RigidBodyWithControl::ShouldApplyPhysicsAssetConditioning

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 413 · function

```
bool FAnimNode_RigidBodyWithControl::ShouldApplyPhysicsAssetConditioning() const
```

AST · строки 413–418

```
415 Возвращает (PhysicsAssetConditioningConstraintPosition != MapConstraintsBehaviorType::None) && (PhysicsAssetConditioningConstraintOrientation != MapConstraintsBehaviorType::None) && (CVarEnableRigidBodyNodeWithControlMatchingConstraintsToSkeleton.GetValueOnAnyThread() > 0)
```

<a id="sym-82787"></a>

## FAnimNode_RigidBodyWithControl::RunPhysicsSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 420 · function

```
void FAnimNode_RigidBodyWithControl::RunPhysicsSimulation(float DeltaSeconds,const FVector & SimSpaceGravity)
```

AST · строки 420–432

```
422 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBodyWithControl"))
423 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_Simulation)
424 Вызывает CSV_SCOPED_TIMING_STAT(Animation, RigidBodyNodeWithControlSimulation)
425 Объявляет — FScopeCycleCounterUObject AdditionalScope(PhysicsAssetToUse, GET_STATID(STAT_RigidBodyNodeWithControl_Simulation));
427 Объявляет — const int32 MaxSteps = RBANWithControl_MaxSubSteps;
428 Объявляет — const float MaxDeltaSeconds = 1.f / 30.f;
430 Вызывает Simulation->Simulate_AssumesLocked(DeltaSeconds, MaxDeltaSeconds, MaxSteps, SimSpaceGravity)
431 Записывает в bSimulationStarted значение true
```

<a id="sym-82788"></a>

## FAnimNode_RigidBodyWithControl::FlushDeferredSimulationTask

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 434 · function

```
void FAnimNode_RigidBodyWithControl::FlushDeferredSimulationTask()
```

AST · строки 434–442

```
436 Если (SimulationTask.IsValid() && !SimulationTask.IsCompleted())
438   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_SimulationWait)
439   Вызывает CSV_SCOPED_TIMING_STAT(Animation, RigidBodyNodeWithControlSimulationWait)
440   Вызывает SimulationTask.Wait()
```

<a id="sym-82789"></a>

## FAnimNode_RigidBodyWithControl::DestroyPhysicsSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 444 · function

```
void FAnimNode_RigidBodyWithControl::DestroyPhysicsSimulation()
```

AST · строки 444–451

```
446 Вызывает ClothColliders.Reset()
447 Вызывает FlushDeferredSimulationTask()
448 Операция — delete Simulation
449 Записывает в Simulation значение nullptr
450 Записывает в CurrentConstraintProfile значение FName()
```

<a id="sym-82790"></a>

## FAnimNode_RigidBodyWithControl::SetupControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 453 · function

```
void FAnimNode_RigidBodyWithControl::SetupControls(USkeletalMeshComponent * const SkeletalMeshComponent)
```

AST · строки 453–476

```
455 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyWithControlSetupControlsTime)
457 Объявляет — bool bSuccess = false;
459 Если (SkeletalMeshComponent)
461   Если (USkeletalMesh* const SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
463     Вызывает CreateWorldSpaceControlRootBody(PhysicsAssetToUse)
464     Вызывает InitControlsAndBodyModifiers(SkeletalMesh->GetRefSkeleton())
465     Записывает в bHaveSetupControls значение true
467   Иначе
469     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Invalid Skeletal Mesh")
472 Иначе
474   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Invalid Skeletal Mesh Component")
```

<a id="sym-82791"></a>

## FAnimNode_RigidBodyWithControl::EvaluateSkeletalControl_AnyThread

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 479 · function

```
void FAnimNode_RigidBodyWithControl::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 479–886

```
481 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBodyWithControl"))
482 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
483 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_Eval)
484 Вызывает CSV_SCOPED_TIMING_STAT(Animation, RigidBodyEval)
485 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImmediateEvaluateSkeletalControl)
488 Если (CVarEnableRigidBodyNodeWithControlSimulation.GetValueOnAnyThread() == 0)
490   Завершает вызов без значения
493 Объявляет — const float DeltaSeconds = AccumulatedDeltaTime;
494 Записывает в AccumulatedDeltaTime значение 0.f
496 Если (bEnabled && Simulation)
498   Вызывает FlushDeferredSimulationTask()
501   Если (!bHaveSetupControls && bEnableControls)
503     Вызывает SetupControls(Output.AnimInstanceProxy->GetSkelMeshComponent())
505   Иначе
505     Если (bHaveSetupControls && !bEnableControls)
507       Вызывает DestroyControlsAndBodyModifiers()
510   Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
511   Объявляет — const FTransform CompWorldSpaceTM = Output.AnimInstanceProxy->GetComponentTransform();
513   Объявляет — bool bFirstEvalSinceReset = !Output.AnimInstanceProxy->GetEvaluationCounter().HasEverBeenUpdated();
516   Если (bFirstEvalSinceReset)
518     Записывает в PreviousCompWorldSpaceTM значение CompWorldSpaceTM
519     Записывает в ResetSimulatedTeleportType значение ETeleportType::ResetPhysics
526   Если ((EvaluationResetTime > 0.0f) && !bFirstEvalSinceReset)
532     Если (WorldTimeSeconds - (LastEvalTimeSeconds + DeltaSeconds) > EvaluationResetTime)
534       Вызывает UE_LOGF(LogPhysicsControl, Verbose, "%ls Time-Based Reset", *Output.AnimInstanceProxy->GetAnimInstanceName())
535       Записывает в ResetSimulatedTeleportType значение ETeleportType::ResetPhysics
540   Записывает в LastEvalTimeSeconds значение WorldTimeSeconds
543   Если ((SimulationSpace == ESimulationSpace::WorldSpace) && (CompWorldSpaceTM.GetScale3D().SizeSquared() < WorldSpaceMinimumScale * WorldSpaceMinimumScale))
545     Завершает вызов без значения
548   Объявляет — const FTransform BaseBoneTM = Output.Pose.GetComponentSpaceTransform(BaseBoneRef.GetCompactPoseIndex(BoneContainer));
551   Записывает в SimulationSpaceTransform значение SpaceToWorldTransform(SimulationSpace, CompWorldSpaceTM, BaseBoneTM)
554   Если (ResetSimulatedTeleportType == ETeleportType::None && bCheckForBodyTransformInit)
556     Записывает в bCheckForBodyTransformInit значение false
557     Вызывает InitializeNewBodyTransformsDuringSimulation(Output, CompWorldSpaceTM, BaseBoneTM)
562   Объявляет — const bool bResetOrTeleportBodies = (ResetSimulatedTeleportType != ETeleportType::None);
563   Если (bResetOrTeleportBodies)
566     Если (bTransferBoneVelocities && (CapturedBoneVelocityPose.GetPose().GetNumBones() > 0))
568       Перебор — for (const UE::PhysicsControl::FOutputBoneData& OutputData : OutputBoneData)
570         Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
571         Объявляет — FBodyAnimData& BodyData = BodyAnimData[BodyIndex];
573         Если (BodyData.bIsSimulated)
575           Объявляет — const FCompactPoseBoneIndex NextCompactPoseBoneIndex = OutputData.CompactPoseBoneIndex;
577           Объявляет — const FSkeletonPoseBoneIndex PoseSkeletonBoneIndex = BoneContainer.GetSkeletonPoseIndexFromCompactPoseIndex(NextCompactPoseBoneIndex);
580           Объявляет — const FCompactPoseBoneIndex PrevCompactPoseBoneIndex = CapturedBoneVelocityBoneContainer.GetCompactPoseIndexFromSkeletonPoseIndex(PoseSkeletonBoneIndex);
582           Если (PrevCompactPoseBoneIndex.IsValid())
584             Объявляет — const FTransform PrevCSTM = CapturedBoneVelocityPose.GetComponentSpaceTransform(PrevCompactPoseBoneIndex);
585             Объявляет — const FTransform NextCSTM = Output.Pose.GetComponentSpaceTransform(NextCompactPoseBoneIndex);
587             Объявляет — const FTransform PrevSSTM = ConvertCSTransformToSimSpace(SimulationSpace, PrevCSTM, CompWorldSpaceTM, BaseBoneTM);
588             Объявляет — const FTransform NextSSTM = ConvertCSTransformToSimSpace(SimulationSpace, NextCSTM, CompWorldSpaceTM, BaseBoneTM);
590             Если (DeltaSeconds > 0.0f)
593               Записывает в BodyData.TransferedBoneLinearVelocity значение ((NextSSTM.GetLocation() - PrevSSTM.GetLocation()) / DeltaSeconds)
596               Объявляет — const FQuat DeltaRotation = (NextSSTM.GetRotation().Inverse() * PrevSSTM.GetRotation()).GetShortestArcWith(FQuat::Identity);
597               Записывает в BodyData.TransferedBoneAngularVelocity значение DeltaRotation.ToRotationVector() / DeltaSeconds
599             Иначе
601               Записывает в BodyData.TransferedBoneLinearVelocity значение FVector::ZeroVector
602               Записывает в BodyData.TransferedBoneAngularVelocity значение FVector::ZeroVector
611     Выбор ветви — switch(ResetSimulatedTeleportType)
613       Ветка ETeleportType::TeleportPhysics
615         Вызывает UE_LOGF(LogPhysicsControl, Verbose, "%ls TeleportPhysics (Scale: %f %f %f)", *Output.AnimInstanceProxy->GetAnimInstanceName(), CompWorldSpaceTM.GetScale3D().X, CompWorldSpaceTM.GetScale3D().Y, CompWorldSpaceTM.GetScale3D().Z)
618         Перебор — for (const UE::PhysicsControl::FOutputBoneData& OutputData : OutputBoneData)
620           Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
621           Записывает в BodyAnimData[BodyIndex].bBodyTransformInitialized значение true
623           Объявляет — FTransform BodyTM = Bodies[BodyIndex]->GetWorldTransform();
624           Объявляет — FTransform ComponentSpaceTM;
626           Выбор ветви — switch(SimulationSpace)
628             Ветка ESimulationSpace::ComponentSpace
628               Записывает в ComponentSpaceTM значение BodyTM
628               Выходит из ближайшего цикла или switch — break;
629             Ветка ESimulationSpace::WorldSpace
629               Записывает в ComponentSpaceTM значение BodyTM.GetRelativeTransform(PreviousCompWorldSpaceTM)
629               Выходит из ближайшего цикла или switch — break;
630             Ветка ESimulationSpace::BaseBoneSpace
630               Записывает в ComponentSpaceTM значение BodyTM * BaseBoneTM
630               Выходит из ближайшего цикла или switch — break;
631             Ветка default
631               Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
631               Записывает в ComponentSpaceTM значение BodyTM
634           Записывает в BodyTM значение ConvertCSTransformToSimSpace(SimulationSpace, ComponentSpaceTM, CompWorldSpaceTM, BaseBoneTM)
635           Вызывает Bodies[BodyIndex]->SetWorldTransform(BodyTM)
638         Выходит из ближайшего цикла или switch — break;
640       Ветка ETeleportType::ResetPhysics
642         Вызывает UE_LOGF(LogPhysicsControl, Verbose, "%ls ResetPhysics (Scale: %f %f %f)", *Output.AnimInstanceProxy->GetAnimInstanceName(), CompWorldSpaceTM.GetScale3D().X, CompWorldSpaceTM.GetScale3D().Y, CompWorldSpaceTM.GetScale3D().Z)
644         Вызывает InitSimulationSpace(CompWorldSpaceTM, BaseBoneTM)
647         Перебор — for (const UE::PhysicsControl::FOutputBoneData& OutputData : OutputBoneData)
649           Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
650           Записывает в BodyAnimData[BodyIndex].bBodyTransformInitialized значение true
652           Объявляет — const FTransform& ComponentSpaceTM = Output.Pose.GetComponentSpaceTransform(OutputData.CompactPoseBoneIndex);
653           Объявляет — const FTransform BodyTM = ConvertCSTransformToSimSpace(SimulationSpace, ComponentSpaceTM, CompWorldSpaceTM, BaseBoneTM);
654           Вызывает Bodies[BodyIndex]->InitWorldTransform(BodyTM)
657         Выходит из ближайшего цикла или switch — break;
661     Записывает в PreviousCompWorldSpaceTM значение CompWorldSpaceTM
662     Записывает в PreviousComponentLinearVelocity значение FVector::ZeroVector
666   Объявляет — const bool bUseDeferredSimulationTask = (SimulationTiming == ESimulationTiming::Deferred) || ((SimulationTiming == ESimulationTiming::Default) && bRBANWithControl_DeferredSimulationDefault);
669   Объявляет — FVector SimSpaceGravity(0.f);
672   Объявляет — const bool bNeedsSimulationTick = ((bSimulateAnimPhysicsAfterReset || (ResetSimulatedTeleportType != ETeleportType::ResetPhysics)) && DeltaSeconds > AnimPhysicsMinDeltaTime);
675   Если (bNeedsSimulationTick)
679     Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_PoseUpdate)
680     Вызывает PoseData.Update( Output, OutputBoneData, SimulationSpace, BaseBoneRef, Output.AnimInstanceProxy->GetUpdateCounter())
685     Если (bTransferBoneVelocities && (CapturedBoneVelocityPose.GetPose().GetNumBones() > 0))
687       Перебор — for (const UE::PhysicsControl::FOutputBoneData& OutputData : OutputBoneData)
689         Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
690         Объявляет — const FBodyAnimData& BodyData = BodyAnimData[BodyIndex];
692         Если (BodyData.bIsSimulated)
694           Объявляет — ImmediatePhysics::FActorHandle* Body = Bodies[BodyIndex];
695           Вызывает Body->SetLinearVelocity(BodyData.TransferedBoneLinearVelocity)
696           Вызывает Body->SetAngularVelocity(BodyData.TransferedBoneAngularVelocity)
701       Вызывает CapturedBoneVelocityPose.Empty()
703     Иначе
703       Если ((SimulationSpace != ESimulationSpace::WorldSpace) && bRBANWithControl_EnableComponentAcceleration)
705         Если (!ComponentLinearVelScale.IsNearlyZero() || !ComponentLinearAccScale.IsNearlyZero())
708           Объявляет — const FVector ComponentDeltaLocation = CurrentTransform.GetTranslation() - PreviousTransform.GetTranslation();
709           Объявляет — const FVector ComponentLinearVelocity = ComponentDeltaLocation / DeltaSeconds;
711           Объявляет — FVector LinearAccelToApply = WorldVectorToSpaceNoScale(SimulationSpace, -ComponentLinearVelocity, CompWorldSpaceTM, BaseBoneTM) * ComponentLinearVelScale;
714           Объявляет — const FVector ComponentLinearAcceleration = (ComponentLinearVelocity - PreviousComponentLinearVelocity) / DeltaSeconds;
715           Записывает в PreviousComponentLinearVelocity значение ComponentLinearVelocity
717           Обновляет LinearAccelToApply операцией += с WorldVectorToSpaceNoScale(SimulationSpace, -ComponentLinearAcceleration, CompWorldSpaceTM, BaseBoneTM) * ComponentLinearAccScale
720           Если (!ComponentAppliedLinearAccClamp.IsNearlyZero())
722             Записывает в LinearAccelToApply значение LinearAccelToApply.BoundToBox(-ComponentAppliedLinearAccClamp, ComponentAppliedLinearAccClamp)
726           Перебор — for (const UE::PhysicsControl::FOutputBoneData& OutputData : OutputBoneData)
728             Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
729             Объявляет — const FBodyAnimData& BodyData = BodyAnimData[BodyIndex];
731             Если (BodyData.bIsSimulated)
733               Объявляет — ImmediatePhysics::FActorHandle* Body = Bodies[BodyIndex];
736               Объявляет — const float BodyInvMass = (float) Body->GetInverseMass();
737               Если (BodyInvMass > 0.f)
740                 Вызывает Body->AddForce(LinearAccelToApply / BodyInvMass)
747     Вызывает UpdateWorldForces(CompWorldSpaceTM, BaseBoneTM, DeltaSeconds)
748     Записывает в SimSpaceGravity значение WorldVectorToSpaceNoScale(SimulationSpace, WorldSpaceGravity, CompWorldSpaceTM, BaseBoneTM)
751     Если (ConstraintProfile != CurrentConstraintProfile)
753       Записывает в CurrentConstraintProfile значение ConstraintProfile
754       Вызывает ApplyCurrentConstraintProfile()
757     Если (bHaveSetupControls)
759       Если (ControlProfile != CurrentControlProfile)
761         Записывает в CurrentControlProfile значение ControlProfile
762         Вызывает ApplyCurrentControlProfile()
767       Вызывает ApplyControlAndModifierUpdatesAndParametersToRecords(ControlAndModifierUpdates, ControlAndModifierParameters)
768       Вызывает ApplyControlsAndModifiers(SimSpaceGravity, DeltaSeconds)
769       Вызывает ApplyForcesAndTorques(CompWorldSpaceTM, BaseBoneTM)
773     Перебор — for (const UE::PhysicsControl::FOutputBoneData& OutputData : OutputBoneData)
775       Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
776       Записывает в BodyAnimData[BodyIndex].bIsSimulated значение !Bodies[BodyIndex]->GetIsKinematic()
777       Если (!BodyAnimData[BodyIndex].bIsSimulated)
780         Если (ensure(PoseData.IsValidIndex(BodyIndex)))
782           Вызывает Bodies[BodyIndex]->SetKinematicTarget(PoseData.GetTM(BodyIndex).ToTransform())
790     Вызывает ApplyKinematicTargets(CompWorldSpaceTM, BaseBoneTM)
792     Объявляет — FSimSpaceSettings* SimSpaceSettingsToUse = &SimSpaceSettings;
793     Если (bRBANWithControl_SimSpace_EnableOverride)
795       Записывает в SimSpaceSettingsToUse значение &RBANWithControl_SimSpaceOverride
798     Объявляет — FVector SimulationSpaceLinearVelocity;
799     Объявляет — FVector SimulationSpaceAngularVelocity;
800     Объявляет — FVector SimulationSpaceLinearAcceleration;
801     Объявляет — FVector SimulationSpaceAngularAcceleration;
802     Вызывает CalculateSimulationSpaceMotion( DeltaSeconds, *SimSpaceSettingsToUse, SimulationSpaceLinearVelocity, SimulationSpaceAngularVelocity, SimulationSpaceLinearAcceleration, SimulationSpaceAngularAcceleration)
810     Вызывает UpdateWorldObjects(SimulationSpaceLinearVelocity, SimulationSpaceAngularVelocity, DeltaSeconds)
811     Вызывает UpdateClothColliderObjects()
813     Вызывает Simulation->UpdateSimulationSpace( SimulationSpaceTransform, SimulationSpaceLinearVelocity, SimulationSpaceAngularVelocity, SimulationSpaceLinearAcceleration, SimulationSpaceAngularAcceleration)
817     Вызывает Simulation->SetSimulationSpaceSettings( (SimSpaceSettingsToUse->WorldAlpha > 0.0f), SimSpaceSettingsToUse->DampingAlpha, SimSpaceSettingsToUse->ExternalLinearDragV)
820     Вызывает Simulation->SetSolverSettings( SolverSettings.FixedTimeStep, SolverSettings.CullDistance, SolverSettings.MaxDepenetrationVelocity, SolverSettings.bUseLinearJointSolver, SolverSettings.PositionIterations, SolverSettings.VelocityIterations, SolverSettings.ProjectionIterations, SolverSettings.bUseManifolds)
830     Объявляет — Chaos::FCollisionDetectorSettings CollisionDetectorSettings = Simulation->GetCollisionDetectorSettings();
831     Записывает в CollisionDetectorSettings.BoundsVelocityInflation значение BoundsVelocityMultiplier
832     Записывает в CollisionDetectorSettings.MaxVelocityBoundsExpansion значение MaxVelocityBoundsExpansion
833     Записывает в CollisionDetectorSettings.bAllowCCD значение bAllowCCD
834     Вызывает Simulation->SetCollisionDetectorSettings(CollisionDetectorSettings)
836     Если (!bUseDeferredSimulationTask)
838       Вызывает RunPhysicsSimulation(DeltaSeconds, SimSpaceGravity)
842     Если (bRBANWithControl_DebugDraw)
844       Вызывает Simulation->DebugDraw()
849   Объявляет — const FTransform& SimulationWorldSpaceTM = bUseDeferredSimulationTask ? PreviousCompWorldSpaceTM : CompWorldSpaceTM;
850   Перебор — for (const UE::PhysicsControl::FOutputBoneData& OutputData : OutputBoneData)
852     Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
854     Объявляет — FTransform BodyTM = Bodies[BodyIndex]->GetWorldTransform();
855     Если (ensure(!BodyTM.ContainsNaN()))
857       Объявляет — FTransform ComponentSpaceTM;
858       Выбор ветви — switch(SimulationSpace)
860         Ветка ESimulationSpace::ComponentSpace
860           Записывает в ComponentSpaceTM значение BodyTM
860           Выходит из ближайшего цикла или switch — break;
861         Ветка ESimulationSpace::WorldSpace
861           Записывает в ComponentSpaceTM значение BodyTM.GetRelativeTransform(SimulationWorldSpaceTM)
861           Выходит из ближайшего цикла или switch — break;
862         Ветка ESimulationSpace::BaseBoneSpace
862           Записывает в ComponentSpaceTM значение BodyTM * BaseBoneTM
862           Выходит из ближайшего цикла или switch — break;
863         Ветка default
863           Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
863           Записывает в ComponentSpaceTM значение BodyTM
866       Вызывает OutBoneTransforms.Add(FBoneTransform(OutputData.CompactPoseBoneIndex, ComponentSpaceTM))
871   Если (bNeedsSimulationTick && bUseDeferredSimulationTask)
874     Вызывает ensure(SimulationTask.IsCompleted())
875     Объявляет — const int32 PriorityIndex = FMath::Clamp<int32>(GRigidBodyNodeWithControlSimulationTaskPriority, 0, UE_ARRAY_COUNT(GRigidBodyNodeWithControlTaskPriorities) - 1);
876     Объявляет — const UE::Tasks::ETaskPriority TaskPriority = GRigidBodyNodeWithControlTaskPriorities[PriorityIndex];
877     Записывает в SimulationTask значение UE::Tasks::Launch( TEXT("RigidBodyNodeWithControlSimulationTask"), [this, DeltaSeconds, SimSpaceGravity] { RunPhysicsSimulation(DeltaSeconds, SimSpaceGravity); }, TaskPriority)
883   Записывает в PreviousCompWorldSpaceTM значение CompWorldSpaceTM
884   Записывает в ResetSimulatedTeleportType значение ETeleportType::None
```

<a id="sym-82792"></a>

## FAnimNode_RigidBodyWithControl::EvaluateSkeletalControl_AnyThread::__anon506a366a0102

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 879 · function

```
FAnimNode_RigidBodyWithControl::EvaluateSkeletalControl_AnyThread::__anon506a366a0102
```

Лямбда AST · строки 879–879

```
879 Захват лямбды — [this, DeltaSeconds, SimSpaceGravity]
879 Вызывает RunPhysicsSimulation(DeltaSeconds, SimSpaceGravity)
```

<a id="sym-82793"></a>

## ComputeBodyInsertionOrderWithControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 888 · function

```
void ComputeBodyInsertionOrderWithControl(TArray<FBoneIndexType> & InsertionOrder,const USkeletalMeshComponent & SKC)
```

AST · строки 888–935

```
894 Вызывает InsertionOrder.Reset()
896 Если (SKC.GetSkeletalMeshAsset() == nullptr)
898   Завершает вызов без значения
901 Объявляет — const int32 NumLODs = SKC.GetNumLODs();
902 Если (NumLODs > 0)
904   Объявляет — TArray<FBoneIndexType> RequiredBones0;
905   Объявляет — TArray<FBoneIndexType> ComponentSpaceTMs0;
906   Вызывает SKC.ComputeRequiredBones(RequiredBones0, ComponentSpaceTMs0, 0, /*bIgnorePhysicsAsset=*/ true)
908   Объявляет — TArray<bool> InSortedOrder;
909   Вызывает InSortedOrder.AddZeroed(SKC.GetSkeletalMeshAsset()->GetRefSkeleton().GetNum())
911   Объявляет — auto MergeIndices = [&InsertionOrder, &InSortedOrder](const TArray<FBoneIndexType>& RequiredBones) -> void { for (FBoneIndexType BoneIdx : RequiredBones) { if (!InSortedOrder[BoneIdx]) { InsertionOrder.Add(BoneIdx); } InSortedOrder[BoneIdx] = true; } };
925   Цикл — for(int32 LodIdx = NumLODs - 1; LodIdx > 0; --LodIdx)
927     Объявляет — TArray<FBoneIndexType> RequiredBones;
928     Объявляет — TArray<FBoneIndexType> ComponentSpaceTMs;
929     Вызывает SKC.ComputeRequiredBones(RequiredBones, ComponentSpaceTMs, LodIdx, /*bIgnorePhysicsAsset=*/ true)
930     Вызывает MergeIndices(RequiredBones)
933   Вызывает MergeIndices(RequiredBones0)
```

<a id="sym-82794"></a>

## ComputeBodyInsertionOrderWithControl::__anon506a366a0202

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 912 · function

```
void ComputeBodyInsertionOrderWithControl::__anon506a366a0202(const TArray<FBoneIndexType>& RequiredBones)
```

Лямбда AST · строки 912–922

```
911 Захват лямбды — [&InsertionOrder, &InSortedOrder]
913 Перебор — for (FBoneIndexType BoneIdx : RequiredBones)
915   Если (!InSortedOrder[BoneIdx])
917     Вызывает InsertionOrder.Add(BoneIdx)
920   Записывает в InSortedOrder[BoneIdx] значение true
```

<a id="sym-82795"></a>

## FAnimNode_RigidBodyWithControl::GetPhysicsAssetToBeUsed

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 937 · function

```
UPhysicsAsset * FAnimNode_RigidBodyWithControl::GetPhysicsAssetToBeUsed(const UAnimInstance * InAnimInstance) const
```

AST · строки 937–954

```
939 Если (IsValid(OverridePhysicsAsset))
941   Возвращает ToRawPtr(OverridePhysicsAsset)
944 Если (bDefaultToSkeletalMeshPhysicsAsset && ensure(InAnimInstance))
946   Объявляет — const USkeletalMeshComponent* SkeletalMeshComp = InAnimInstance->GetSkelMeshComponent();
947   Если (SkeletalMeshComp)
949     Возвращает SkeletalMeshComp->GetPhysicsAsset()
953 Возвращает nullptr
```

<a id="sym-82796"></a>

## FAnimNode_RigidBodyWithControl::InitPhysics

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 956 · function

```
void FAnimNode_RigidBodyWithControl::InitPhysics(const UAnimInstance * InAnimInstance)
```

AST · строки 956–1284

```
958 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyWithControlInitPhysicsTime)
960 Вызывает DestroyControlsAndBodyModifiers()
961 Вызывает DestroyPhysicsSimulation()
963 Объявляет — const USkeletalMeshComponent* SkeletalMeshComp = InAnimInstance->GetSkelMeshComponent();
964 Если (!SkeletalMeshComp)
966   Завершает вызов без значения
968 Объявляет — const USkeletalMesh* SkeletalMeshAsset = SkeletalMeshComp->GetSkeletalMeshAsset();
969 Объявляет — USkeleton* SkeletonAsset = InAnimInstance->CurrentSkeleton;
971 Если (!SkeletalMeshAsset || !SkeletonAsset)
975   Завершает вызов без значения
979 Записывает в SkeletalMeshAtLastPhysicsInit значение SkeletalMeshAsset
981 Объявляет — const FReferenceSkeleton& SkelMeshRefSkel = SkeletalMeshAsset->GetRefSkeleton();
982 Записывает в PhysicsAssetToUse значение GetPhysicsAssetToBeUsed(InAnimInstance)
984 Вызывает ensure(SkeletonAsset == SkeletalMeshAsset->GetSkeleton())
986 Объявляет — const FSkeletonToMeshLinkup& SkeletonToMeshLinkupTable = SkeletonAsset->FindOrAddMeshLinkupData(SkeletalMeshAsset);
987 Объявляет — const TArray<int32>& MeshToSkeletonBoneIndex = SkeletonToMeshLinkupTable.MeshToSkeletonTable;
989 Объявляет — const int32 NumSkeletonBones = SkeletonAsset->GetReferenceSkeleton().GetNum();
990 Вызывает SkeletonBoneIndexToBodyIndex.Reset(NumSkeletonBones)
991 Вызывает SkeletonBoneIndexToBodyIndex.Init(INDEX_NONE, NumSkeletonBones)
993 Записывает в PreviousTransform значение SkeletalMeshComp->GetComponentToWorld()
995 Вызывает ComponentsInSim.Reset()
996 Записывает в ComponentsInSimTick значение 0
998 Если (UPhysicsSettings* Settings = UPhysicsSettings::Get())
1000   Записывает в AnimPhysicsMinDeltaTime значение Settings->AnimPhysicsMinDeltaTime
1001   Записывает в bSimulateAnimPhysicsAfterReset значение Settings->bSimulateAnimPhysicsAfterReset
1003 Иначе
1005   Записывает в AnimPhysicsMinDeltaTime значение 0.f
1006   Записывает в bSimulateAnimPhysicsAfterReset значение false
1009 Записывает в bEnabled значение PhysicsAssetToUse && SkeletalMeshComp->GetAllowRigidBodyAnimNode() && CVarEnableRigidBodyNodeWithControl.GetValueOnAnyThread() != 0
1010 Если (bEnabled)
1012   Записывает в Simulation значение new ImmediatePhysics::FSimulation()
1014   Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
1015     Записывает в Simulation->GetChaosVDContextData().Id значение FChaosVDRuntimeModule::Get().GenerateUniqueID()
1016     Записывает в Simulation->GetChaosVDContextData().Type значение static_cast<int32>(EChaosVDContextType::Solver)
1019   Вызывает Simulation->SetRewindVelocities(true)
1021   Объявляет — const int32 NumBodies = PhysicsAssetToUse->SkeletalBodySetups.Num();
1022   Вызывает BodyNameToIndexMap.Reset()
1023   Вызывает Bodies.Empty(NumBodies)
1024   Вызывает Joints.Empty(NumBodies)
1025   Записывает в WorldSpaceControlActorHandle значение nullptr
1026   Вызывает BodyAnimData.Reset(NumBodies)
1027   Вызывает BodyAnimData.AddDefaulted(NumBodies)
1028   Записывает в TotalMass значение 0.f
1030   Вызывает DestroyControlsAndBodyModifiers()
1034   Объявляет — TArray<FBodyInstance*> HighLevelBodyInstances;
1035   Объявляет — TArray<FConstraintInstance*> HighLevelConstraintInstances;
1038   Объявляет — constexpr bool bCreateBodiesInRefPose = true;
1039   Вызывает SkeletalMeshComp->InstantiatePhysicsAssetRefPose( *PhysicsAssetToUse, SimulationSpace == ESimulationSpace::WorldSpace ? SkeletalMeshComp->GetComponentToWorld().GetScale3D() : FVector(1.f), HighLevelBodyInstances, HighLevelConstraintInstances, nullptr, nullptr, INDEX_NONE, FPhysicsAggregateHandle(), bCreateBodiesInRefPose)
1050   Если (ShouldApplyPhysicsAssetConditioning())
1052     Вызывает TransformConstraintsToMatchSkeletalMesh(SkeletalMeshAsset, PhysicsAssetConditioningConstraintPosition, PhysicsAssetConditioningConstraintOrientation, HighLevelConstraintInstances)
1055   Объявляет — TMap<FName, ImmediatePhysics::FActorHandle*> NamesToHandles;
1056   Объявляет — TArray<ImmediatePhysics::FActorHandle*> IgnoreCollisionActors;
1059   Объявляет — TMap<FName, ImmediatePhysics::FJointHandle*> NamesToJointHandles;
1061   Объявляет — TArray<FBoneIndexType> InsertionOrder;
1062   Вызывает ComputeBodyInsertionOrderWithControl(InsertionOrder, *SkeletalMeshComp)
1067   Объявляет — const int32 NumBonesLOD0 = InsertionOrder.Num();
1068   Объявляет — const int32 NumBonesTotal = SkelMeshRefSkel.GetNum();
1074   Объявляет — TArray<ImmediatePhysics::FActorHandle*> BodyIndexToActorHandle;
1075   Вызывает BodyIndexToActorHandle.AddZeroed(HighLevelBodyInstances.Num())
1077   Объявляет — TArray<FBodyInstance*> BodiesSorted;
1078   Вызывает BodiesSorted.AddZeroed(NumBonesTotal)
1080   Перебор — for (FBodyInstance* BI : HighLevelBodyInstances)
1082     Если (BI->IsValidBodyInstance())
1084       Записывает в BodiesSorted[BI->InstanceBoneIndex] значение BI
1089   Перебор — for (FBoneIndexType InsertBone : InsertionOrder)
1091     Если (FBodyInstance* BodyInstance = BodiesSorted[InsertBone])
1093       Объявляет — const UBodySetup* BodySetup = PhysicsAssetToUse->SkeletalBodySetups[BodyInstance->InstanceBodyIndex];
1097       Объявляет — bool bSimulated = (BodySetup->PhysicsType == EPhysicsType::PhysType_Simulated);
1098       Объявляет — ImmediatePhysics::EActorType ActorType = ImmediatePhysics::EActorType::DynamicActor;
1099       Объявляет — ImmediatePhysics::FActorHandle* ActorHandle = Simulation->CreateActor( ImmediatePhysics::MakeActorSetup(ActorType, BodyInstance, BodyInstance->GetUnrealWorldTransform()));
1101       Если (ActorHandle)
1103         Вызывает ActorHandle->SetCCDEnabled(BodySetup->DefaultInstance.bUseCCD)
1105         Вызывает ActorHandle->InitWorldTransform(BodyInstance->GetUnrealWorldTransform())
1107         Объявляет — const float InvMass = (float) ActorHandle->GetInverseMass();
1108         Обновляет TotalMass операцией += с InvMass > 0.f ? 1.f / InvMass : 0.f
1109         Если (!bSimulated)
1115           Вызывает ActorHandle->SetEnabled(true)
1116           Вызывает Simulation->SetIsKinematic(ActorHandle, true)
1119         Вызывает ActorHandle->SetName(BodySetup->BoneName)
1120         Объявляет — const int32 BodyIndex = AddBody(ActorHandle);
1121         Объявляет — const int32 SkeletonBoneIndex = MeshToSkeletonBoneIndex[InsertBone];
1122         Если (ensure(SkeletonBoneIndex >= 0))
1124           Записывает в SkeletonBoneIndexToBodyIndex[SkeletonBoneIndex] значение BodyIndex
1126         Записывает в BodyAnimData[BodyIndex].bIsSimulated значение bSimulated
1127         Вызывает NamesToHandles.Add(BodySetup->BoneName, ActorHandle)
1128         Записывает в BodyIndexToActorHandle[BodyInstance->InstanceBodyIndex] значение ActorHandle
1130         Если (BodySetup->CollisionReponse == EBodyCollisionResponse::BodyCollision_Disabled)
1132           Вызывает IgnoreCollisionActors.Add(ActorHandle)
1140   Объявляет — TArray<int32> InsertionOrderPerBone;
1141   Вызывает InsertionOrderPerBone.AddUninitialized(NumBonesTotal)
1143   Цикл — for(int32 Position = 0; Position < NumBonesLOD0; ++Position)
1145     Записывает в InsertionOrderPerBone[InsertionOrder[Position]] значение Position
1148   Вызывает HighLevelConstraintInstances.Sort([&InsertionOrderPerBone, &SkelMeshRefSkel](const FConstraintInstance& LHS, const FConstraintInstance& RHS) { if(LHS.IsValidConstraintInstance() && RHS.IsValidConstraintInstance()) { const int32 BoneIdxLHS1 = SkelMeshRefSkel.FindBoneIndex(LHS.ConstraintBone1); const int32 BoneIdxLHS2 = SkelMeshRefSkel.FindBoneIndex(LHS.ConstraintBone2); const int32 BoneIdxRHS1 = SkelMeshRefSkel.FindBoneIndex(RHS.ConstraintBone1); const int32 BoneIdxRHS2 = SkelMeshRefSkel.FindBoneIndex(RHS.ConstraintBone2); const int32 MaxPositionLHS = FMath::Max(InsertionOrderPerBone[BoneIdxLHS1], InsertionOrderPerBone[BoneIdxLHS2]); const int32 MaxPositionRHS = FMath::Max(InsertionOrderPerBone[BoneIdxRHS1], InsertionOrderPerBone[BoneIdxRHS2]); return MaxPositionLHS < MaxPositionRHS; } return false; })
1167   Вызывает Joints.SetNumZeroed(Bodies.Num())
1169   Объявляет — TArray<ImmediatePhysics::FSimulation::FIgnorePair> IgnorePairs;
1170   Если (NamesToHandles.Num() > 0)
1173     Цикл — for(int32 ConstraintIdx = 0; ConstraintIdx < HighLevelConstraintInstances.Num(); ++ConstraintIdx)
1175       Объявляет — FConstraintInstance* CI = HighLevelConstraintInstances[ConstraintIdx];
1176       Объявляет — ImmediatePhysics::FActorHandle* Body1Handle = NamesToHandles.FindRef(CI->ConstraintBone1);
1177       Объявляет — ImmediatePhysics::FActorHandle* Body2Handle = NamesToHandles.FindRef(CI->ConstraintBone2);
1179       Если (Body1Handle && Body2Handle)
1181         Если (bMakeKinematicConstraints || (Body1Handle->IsSimulated() || Body2Handle->IsSimulated()))
1183           Объявляет — ImmediatePhysics::FJointHandle* JointHandle = Simulation->CreateJoint(ImmediatePhysics::MakeJointSetup(CI, Body1Handle, Body2Handle));
1188           Вызывает NamesToJointHandles.Add(CI->ConstraintBone1, JointHandle)
1190           Если (bForceDisableCollisionBetweenConstraintBodies)
1192             Объявляет — int32 BodyIndex1 = PhysicsAssetToUse->FindBodyIndex(CI->ConstraintBone1);
1193             Объявляет — int32 BodyIndex2 = PhysicsAssetToUse->FindBodyIndex(CI->ConstraintBone2);
1194             Если (BodyIndex1 != INDEX_NONE && BodyIndex2 != INDEX_NONE)
1196               Вызывает PhysicsAssetToUse->DisableCollision(BodyIndex1, BodyIndex2)
1200           Объявляет — int32 BodyIndex;
1201           Если (Bodies.Find(Body1Handle, BodyIndex))
1203             Записывает в Joints[BodyIndex] значение JointHandle
1206           Если (CI->IsCollisionDisabled())
1208             Объявляет — ImmediatePhysics::FSimulation::FIgnorePair Pair;
1209             Записывает в Pair.A значение Body1Handle
1210             Записывает в Pair.B значение Body2Handle
1211             Вызывает IgnorePairs.Add(Pair)
1217     Записывает в ResetSimulatedTeleportType значение ETeleportType::ResetPhysics
1220   Если (!bHaveSetupControls && bEnableControls)
1222     Вызывает SetupControls(InAnimInstance->GetSkelMeshComponent())
1226   Перебор — for (FConstraintInstance* CI : HighLevelConstraintInstances)
1228     Вызывает CI->TermConstraint()
1229     Операция — delete CI
1233   Перебор — for(FBodyInstance* Instance : HighLevelBodyInstances)
1235     Если (Instance->IsValidBodyInstance())
1237       Вызывает Instance->TermBody(true)
1240     Операция — delete Instance
1243   Вызывает HighLevelConstraintInstances.Empty()
1244   Вызывает HighLevelBodyInstances.Empty()
1245   Вызывает BodiesSorted.Empty()
1247   Объявляет — const TMap<FRigidBodyIndexPair, bool>& DisableTable = PhysicsAssetToUse->CollisionDisableTable;
1248   Цикл — for(auto ConstItr = DisableTable.CreateConstIterator(); ConstItr; ++ConstItr)
1250     Объявляет — int32 IndexA = ConstItr.Key().Indices[0];
1251     Объявляет — int32 IndexB = ConstItr.Key().Indices[1];
1252     Если ((IndexA < BodyIndexToActorHandle.Num()) && (IndexB < BodyIndexToActorHandle.Num()))
1254       Если ((BodyIndexToActorHandle[IndexA] != nullptr) && (BodyIndexToActorHandle[IndexB] != nullptr))
1256         Объявляет — ImmediatePhysics::FSimulation::FIgnorePair Pair;
1257         Записывает в Pair.A значение BodyIndexToActorHandle[IndexA]
1258         Записывает в Pair.B значение BodyIndexToActorHandle[IndexB]
1259         Вызывает IgnorePairs.Add(Pair)
1264   Вызывает Simulation->SetIgnoreCollisionPairTable(IgnorePairs)
1265   Вызывает Simulation->SetIgnoreCollisionActors(IgnoreCollisionActors)
1267   Вызывает CollectClothColliderObjects(SkeletalMeshComp)
1269   Записывает в SolverSettings значение PhysicsAssetToUse->SolverSettings
1270   Вызывает Simulation->SetSolverSettings( SolverSettings.FixedTimeStep, SolverSettings.CullDistance, SolverSettings.MaxDepenetrationVelocity, SolverSettings.bUseLinearJointSolver, SolverSettings.PositionIterations, SolverSettings.VelocityIterations, SolverSettings.ProjectionIterations, SolverSettings.bUseManifolds)
1280   Записывает в SolverIterations значение PhysicsAssetToUse->SolverIterations
1282   Вызывает ApplyCurrentConstraintProfile()
```

<a id="sym-82797"></a>

## FAnimNode_RigidBodyWithControl::InitPhysics::__anon506a366a0302

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1149 · function

```
FAnimNode_RigidBodyWithControl::InitPhysics::__anon506a366a0302(const FConstraintInstance& LHS, const FConstraintInstance& RHS)
```

Лямбда AST · строки 1149–1165

```
1148 Захват лямбды — [&InsertionOrderPerBone, &SkelMeshRefSkel]
1150 Если (LHS.IsValidConstraintInstance() && RHS.IsValidConstraintInstance())
1152   Объявляет — const int32 BoneIdxLHS1 = SkelMeshRefSkel.FindBoneIndex(LHS.ConstraintBone1);
1153   Объявляет — const int32 BoneIdxLHS2 = SkelMeshRefSkel.FindBoneIndex(LHS.ConstraintBone2);
1155   Объявляет — const int32 BoneIdxRHS1 = SkelMeshRefSkel.FindBoneIndex(RHS.ConstraintBone1);
1156   Объявляет — const int32 BoneIdxRHS2 = SkelMeshRefSkel.FindBoneIndex(RHS.ConstraintBone2);
1158   Объявляет — const int32 MaxPositionLHS = FMath::Max(InsertionOrderPerBone[BoneIdxLHS1], InsertionOrderPerBone[BoneIdxLHS2]);
1159   Объявляет — const int32 MaxPositionRHS = FMath::Max(InsertionOrderPerBone[BoneIdxRHS1], InsertionOrderPerBone[BoneIdxRHS2]);
1161   Возвращает MaxPositionLHS < MaxPositionRHS
1164 Возвращает false
```

<a id="sym-82798"></a>

## FAnimNode_RigidBodyWithControl::UpdateWorldGeometry

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1288 · function

```
void FAnimNode_RigidBodyWithControl::UpdateWorldGeometry(const UWorld & World,const USkeletalMeshComponent & SKC)
```

AST · строки 1288–1319

```
1290 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBodyWithControl"))
1292 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImmediateUpdateWorldGeometry)
1293 Записывает в QueryParams значение FCollisionQueryParams(SCENE_QUERY_STAT(RagdollNodeFindGeometry), /*bTraceComplex=*/false)
1296 Записывает в QueryParams.MobilityType значение EQueryMobilityType::Any
1297 Вызывает QueryParams.AddIgnoredComponent(&SKC)
1300 Вызывает ExpireWorldObjects()
1303 Объявляет — FSphere Bounds = SKC.CalcBounds(SKC.GetComponentToWorld()).GetSphere();
1304 Если (!Bounds.IsInside(CachedBounds) || bUpdateCacheEveryFrame)
1307   Записывает в CachedBounds значение Bounds
1308   Обновляет CachedBounds.W операцией *= с CachedBoundsScale
1313   Записывает в UnsafeWorld значение &World
1314   Записывает в UnsafeOwner значение SKC.GetOwner()
1317   Операция — ++ComponentsInSimTick
```

<a id="sym-82799"></a>

## FAnimNode_RigidBodyWithControl::UpdateWorldForces

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1323 · function

```
void FAnimNode_RigidBodyWithControl::UpdateWorldForces(const FTransform & ComponentToWorld,const FTransform & BaseBoneTM,const float DeltaSeconds)
```

AST · строки 1323–1429

```
1325 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBodyWithControl"))
1326 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImmediateUpdateWorldForces)
1328 Если (TotalMass > 0.f)
1330   Перебор — for (const USkeletalMeshComponent::FPendingRadialForces& PendingRadialForce : PendingRadialForces)
1332     Объявляет — const FVector RadialForceOrigin = WorldPositionToSpace(SimulationSpace, PendingRadialForce.Origin, ComponentToWorld, BaseBoneTM);
1333     Перебор — for(ImmediatePhysics::FActorHandle* Body : Bodies)
1335       Объявляет — const float InvMass = (float) Body->GetInverseMass();
1336       Если (InvMass > 0.f)
1338         Объявляет — const float StrengthPerBody = PendingRadialForce.bIgnoreMass ? PendingRadialForce.Strength : PendingRadialForce.Strength / (TotalMass * InvMass);
1339         Объявляет — ImmediatePhysics::EForceType ForceType;
1340         Если (PendingRadialForce.Type == USkeletalMeshComponent::FPendingRadialForces::AddImpulse)
1342           Записывает в ForceType значение PendingRadialForce.bIgnoreMass ? ImmediatePhysics::EForceType::AddVelocity : ImmediatePhysics::EForceType::AddImpulse
1344         Иначе
1346           Записывает в ForceType значение PendingRadialForce.bIgnoreMass ? ImmediatePhysics::EForceType::AddAcceleration : ImmediatePhysics::EForceType::AddForce
1349         Вызывает Body->AddRadialForce(RadialForceOrigin, StrengthPerBody, PendingRadialForce.Radius, PendingRadialForce.Falloff, ForceType)
1354   Если (!ExternalForce.IsNearlyZero())
1356     Объявляет — const FVector ExternalForceInSimSpace = WorldVectorToSpaceNoScale(SimulationSpace, ExternalForce, ComponentToWorld, BaseBoneTM);
1357     Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1359       Объявляет — const float InvMass = (float) Body->GetInverseMass();
1360       Если (InvMass > 0.f)
1362         Вызывает Body->AddForce(ExternalForceInSimSpace)
1366   Если (DeltaSeconds != 0.0)
1368     Если (!PerSolverField.IsEmpty())
1370       Объявляет — TArray<FVector>& SamplePositions = PerSolverField.GetSamplePositions();
1371       Объявляет — TArray<FFieldContextIndex>& SampleIndices = PerSolverField.GetSampleIndices();
1373       Вызывает SamplePositions.SetNum(Bodies.Num(),EAllowShrinking::No)
1374       Вызывает SampleIndices.SetNum(Bodies.Num(), EAllowShrinking::No)
1376       Объявляет — int32 Index = 0;
1377       Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1379         Записывает в SamplePositions[Index] значение (Body->GetWorldTransform() * SpaceToWorldTransform(SimulationSpace, ComponentToWorld, BaseBoneTM)).GetLocation()
1380         Записывает в SampleIndices[Index] значение FFieldContextIndex(Index, Index)
1381         Операция — ++Index
1383       Вызывает PerSolverField.ComputeFieldRigidImpulse(WorldTimeSeconds)
1385       Объявляет — const TArray<FVector>& LinearVelocities = PerSolverField.GetOutputResults(EFieldCommandOutputType::LinearVelocity);
1386       Объявляет — const TArray<FVector>& LinearForces = PerSolverField.GetOutputResults(EFieldCommandOutputType::LinearForce);
1387       Объявляет — const TArray<FVector>& AngularVelocities = PerSolverField.GetOutputResults(EFieldCommandOutputType::AngularVelocity);
1388       Объявляет — const TArray<FVector>& AngularTorques = PerSolverField.GetOutputResults(EFieldCommandOutputType::AngularTorque);
1390       Если (LinearVelocities.Num() == Bodies.Num())
1392         Записывает в Index значение 0
1393         Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1395           Объявляет — const FVector ExternalForceInSimSpace = WorldVectorToSpaceNoScale(SimulationSpace, LinearVelocities[Index++], ComponentToWorld, BaseBoneTM) * Body->GetMass() / DeltaSeconds;
1396           Вызывает Body->AddForce(ExternalForceInSimSpace)
1399       Если (LinearForces.Num() == Bodies.Num())
1401         Записывает в Index значение 0
1402         Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1404           Объявляет — const FVector ExternalForceInSimSpace = WorldVectorToSpaceNoScale(SimulationSpace, LinearForces[Index++], ComponentToWorld, BaseBoneTM);
1405           Вызывает Body->AddForce(ExternalForceInSimSpace)
1408       Если (AngularVelocities.Num() == Bodies.Num())
1410         Записывает в Index значение 0
1411         Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1413           Объявляет — const FVector ExternalTorqueInSimSpace = WorldVectorToSpaceNoScale(SimulationSpace, AngularVelocities[Index++], ComponentToWorld, BaseBoneTM) * Body->GetInertia() / DeltaSeconds;
1414           Вызывает Body->AddTorque(ExternalTorqueInSimSpace)
1417       Если (AngularTorques.Num() == Bodies.Num())
1419         Записывает в Index значение 0
1420         Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1422           Объявляет — const FVector ExternalTorqueInSimSpace = WorldVectorToSpaceNoScale(SimulationSpace, AngularTorques[Index++], ComponentToWorld, BaseBoneTM);
1423           Вызывает Body->AddTorque(ExternalTorqueInSimSpace)
```

<a id="sym-82800"></a>

## FAnimNode_RigidBodyWithControl::NeedsDynamicReset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1431 · function

```
bool FAnimNode_RigidBodyWithControl::NeedsDynamicReset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1431–1434

```
1433 Возвращает true
```

<a id="sym-82801"></a>

## FAnimNode_RigidBodyWithControl::ResetDynamics

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1436 · function

```
void FAnimNode_RigidBodyWithControl::ResetDynamics(ETeleportType InTeleportType)
```

AST · строки 1436–1441

```
1440 Записывает в ResetSimulatedTeleportType значение ((InTeleportType > ResetSimulatedTeleportType) ? InTeleportType : ResetSimulatedTeleportType)
```

<a id="sym-82802"></a>

## FAnimNode_RigidBodyWithControl::SetOverridePhysicsAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1443 · function

```
void FAnimNode_RigidBodyWithControl::SetOverridePhysicsAsset(UPhysicsAsset * PhysicsAsset)
```

Выполняет присваивание OverridePhysicsAsset из PhysicsAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1443–1446

```
1445 Записывает в OverridePhysicsAsset значение PhysicsAsset
```

<a id="sym-82803"></a>

## FAnimNode_RigidBodyWithControl::PreUpdate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1448 · function

```
void FAnimNode_RigidBodyWithControl::PreUpdate(const UAnimInstance * InAnimInstance)
```

AST · строки 1448–1523

```
1450 Объявляет — USkeletalMeshComponent* const SKC = InAnimInstance->GetSkelMeshComponent();
1455 Объявляет — UPhysicsAsset* PhysicsAssetToBeUsed = GetPhysicsAssetToBeUsed(InAnimInstance);
1456 Объявляет — const USkeletalMesh* const SkeletalMeshAsset = (SKC) ? SKC->GetSkeletalMeshAsset() : nullptr;
1458 Если ((GetPhysicsAsset() != PhysicsAssetToBeUsed) || ((SkeletalMeshAsset != SkeletalMeshAtLastPhysicsInit) && ShouldApplyPhysicsAssetConditioning()))
1460   Вызывает InitPhysics(InAnimInstance)
1464   Вызывает InitializeBoneReferences(InAnimInstance->GetRequiredBones())
1468 Если (!bEnabled)
1470   Завершает вызов без значения
1473 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_PreUpdate)
1475 Объявляет — APawn* PawnOwner = InAnimInstance->TryGetPawnOwner();
1476 Объявляет — UPawnMovementComponent* MovementComp = PawnOwner ? PawnOwner->GetMovementComponent() : nullptr;
1478 Ветка препроцессора — #if WITH_EDITOR
1479   Если (bEnableWorldGeometry && SimulationSpace != ESimulationSpace::WorldSpace && SKC && SKC->GetRelativeScale3D() != FVector(1.f, 1.f, 1.f))
1481     Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("WorldCollisionComponentSpace", "Trying to use world collision without world space simulation for scaled ''{0}''. This is not supported, please change SimulationSpace to WorldSpace"), FText::FromString(GetPathNameSafe(SKC))))
1486 Объявляет — UWorld* World = InAnimInstance->GetWorld();
1487 Если (World)
1489   Записывает в WorldSpaceGravity значение bOverrideWorldGravity ? OverrideWorldGravity : (MovementComp ? FVector(0.f, 0.f, MovementComp->GetGravityZ()) : FVector(0.f, 0.f, World->GetGravityZ()))
1491   Если (SKC)
1494     Записывает в WorldTimeSeconds значение (float) (SKC->PrimaryComponentTick.bTickEvenWhenPaused ? World->UnpausedTimeSeconds : World->TimeSeconds)
1496     Если (Simulation && bEnableWorldGeometry)
1500       Вызывает UpdateWorldGeometry(*World, *SKC)
1503       Вызывает PurgeExpiredWorldObjects()
1506       Вызывает CollectWorldObjects()
1509     Записывает в PendingRadialForces значение SKC->GetPendingRadialForces()
1511     Записывает в PreviousTransform значение CurrentTransform
1512     Записывает в CurrentTransform значение SKC->GetComponentToWorld()
1514     Если (World->PhysicsField)
1516       Объявляет — const FBox BoundingBox = SKC->CalcBounds(SKC->GetComponentTransform()).GetBox();
1518       Вызывает World->PhysicsField->FillTransientCommands(false, BoundingBox, WorldTimeSeconds, PerSolverField.GetTransientCommands())
1519       Вызывает World->PhysicsField->FillPersistentCommands(false, BoundingBox, WorldTimeSeconds, PerSolverField.GetPersistentCommands())
```

<a id="sym-82804"></a>

## FAnimNode_RigidBodyWithControl::GetLODThreshold

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1525 · function

```
int32 FAnimNode_RigidBodyWithControl::GetLODThreshold() const
```

AST · строки 1525–1542

```
1527 Если (CVarRigidBodyNodeWithControlLODThreshold.GetValueOnAnyThread() != -1)
1529   Если (LODThreshold != -1)
1531     Возвращает FMath::Min(LODThreshold, CVarRigidBodyNodeWithControlLODThreshold.GetValueOnAnyThread())
1533   Иначе
1535     Возвращает CVarRigidBodyNodeWithControlLODThreshold.GetValueOnAnyThread()
1538 Иначе
1540   Возвращает LODThreshold
```

<a id="sym-82805"></a>

## FAnimNode_RigidBodyWithControl::UpdateInternal

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1544 · function

```
void FAnimNode_RigidBodyWithControl::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 1544–1571

```
1546 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBodyWithControl"))
1547 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateInternal)
1549 Если (!bEnabled)
1551   Завершает вызов без значения
1554 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_Update)
1557 Вызывает FlushDeferredSimulationTask()
1560 Обновляет AccumulatedDeltaTime операцией += с Context.AnimInstanceProxy->GetDeltaSeconds()
1562 Если (UnsafeWorld != nullptr)
1565   Записывает в bSimulationStarted значение true
1569 Записывает в UnsafeWorld значение nullptr
1570 Записывает в UnsafeOwner значение nullptr
```

<a id="sym-82806"></a>

## FAnimNode_RigidBodyWithControl::CollectClothColliderObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1573 · function

```
void FAnimNode_RigidBodyWithControl::CollectClothColliderObjects(const USkeletalMeshComponent * SkeletalMeshComp)
```

AST · строки 1573–1611

```
1575 Если (bUseExternalClothCollision && bRBANWithControl_IncludeClothColliders && SkeletalMeshComp && Simulation)
1577   Объявляет — const TArray<FClothCollisionSource>& SkeletalMeshClothCollisionSources = SkeletalMeshComp->GetClothCollisionSources();
1579   Перебор — for (const FClothCollisionSource& ClothCollisionSource : SkeletalMeshClothCollisionSources)
1581     Объявляет — const USkeletalMeshComponent* const SourceComponent = ClothCollisionSource.SourceComponent.Get();
1582     Объявляет — const UPhysicsAsset* const PhysicsAsset = ClothCollisionSource.SourcePhysicsAsset.Get();
1584     Если (SourceComponent && PhysicsAsset)
1586       Объявляет — TArray<FBodyInstance*> BodyInstances;
1587       Вызывает SourceComponent->InstantiatePhysicsAssetBodies(*PhysicsAsset, BodyInstances)
1589       Цикл — for (uint32 BodyInstanceIndex = 0, BodyInstanceMax = BodyInstances.Num(); BodyInstanceIndex < BodyInstanceMax; ++BodyInstanceIndex)
1591         Объявляет — FBodyInstance* const BodyInstance = BodyInstances[BodyInstanceIndex];
1593         Объявляет — ImmediatePhysics::FActorHandle* const ActorHandle = Simulation->CreateActor(ImmediatePhysics::MakeKinematicActorSetup(BodyInstance, BodyInstance->GetUnrealWorldTransform()));
1594         Вызывает Simulation->AddToCollidingPairs(ActorHandle)
1595         Вызывает ClothColliders.Add(FClothCollider(ActorHandle, SourceComponent, BodyInstance->InstanceBoneIndex))
1598         Если (BodyInstance->IsValidBodyInstance())
1600           Вызывает BodyInstance->TermBody(true)
1603         Операция — delete BodyInstance
1604         Записывает в BodyInstances[BodyInstanceIndex] значение nullptr
1607       Вызывает BodyInstances.Reset()
```

<a id="sym-82807"></a>

## FAnimNode_RigidBodyWithControl::RemoveClothColliderObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1613 · function

```
void FAnimNode_RigidBodyWithControl::RemoveClothColliderObjects()
```

AST · строки 1613–1621

```
1615 Перебор — for (const FClothCollider& ClothCollider : ClothColliders)
1617   Вызывает Simulation->DestroyActor(ClothCollider.ActorHandle)
1620 Вызывает ClothColliders.Reset()
```

<a id="sym-82808"></a>

## FAnimNode_RigidBodyWithControl::UpdateClothColliderObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1623 · function

```
void FAnimNode_RigidBodyWithControl::UpdateClothColliderObjects()
```

AST · строки 1623–1643

```
1625 Перебор — for (FClothCollider& ClothCollider : ClothColliders)
1627   Объявляет — const USkeletalMeshComponent* const SkeletalMeshComp = ClothCollider.SkeletalMeshComponent.Get();
1628   Если (ClothCollider.ActorHandle && SkeletalMeshComp)
1631     Объявляет — const FTransform CompWorldTransform = SkeletalMeshComp->GetBoneTransform(ClothCollider.BoneIndex);
1632     Объявляет — FTransform CompSpaceTransform;
1633     Вызывает CompSpaceTransform.SetTranslation(SimulationSpaceTransform.InverseTransformPosition( CompWorldTransform.GetLocation()))
1635     Вызывает CompSpaceTransform.SetRotation(SimulationSpaceTransform.InverseTransformRotation( CompWorldTransform.GetRotation()))
1637     Вызывает CompSpaceTransform.SetScale3D(FVector::OneVector)
1640     Вызывает ClothCollider.ActorHandle->SetWorldTransform(CompSpaceTransform)
```

<a id="sym-82809"></a>

## IsComponentCollisionEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1645 · function

```
bool IsComponentCollisionEnabled(const FAnimNode_RigidBodyWithControl * Node,const UPrimitiveComponent * const Component)
```

AST · строки 1645–1657

```
1647 Если (Component->GetCollisionResponseToChannel(ECC_PhysicsBody) != ECollisionResponse::ECR_Block)
1649   Возвращает false
1652 Объявляет — const ECollisionEnabled::Type CollisionEnabled = Component->GetBodyInstance()->GetCollisionEnabled();
1654 Возвращает (Node->bWorldGeometryCollisionEnabledHasPhysics && CollisionEnabledHasPhysics(CollisionEnabled)) || (Node->bWorldGeometryCollisionEnabledHasQuery && CollisionEnabledHasQuery(CollisionEnabled)) || (Node->bWorldGeometryCollisionEnabledHasProbe && CollisionEnabledHasProbe(CollisionEnabled))
```

<a id="sym-82810"></a>

## IsComponentDesiredInSim

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1659 · function

```
bool IsComponentDesiredInSim(const FAnimNode_RigidBodyWithControl * Node,const UPrimitiveComponent * Component)
```

AST · строки 1659–1678

```
1661 Если (!IsValid(Component))
1663   Возвращает false
1665 Если (!Component->GetBodyInstance())
1667   Возвращает false
1669 Если (!Component->GetBodyInstance()->IsValidBodyInstance())
1671   Возвращает false
1673 Если (!IsComponentCollisionEnabled(Node, Component))
1675   Возвращает false
1677 Возвращает true
```

<a id="sym-82811"></a>

## FAnimNode_RigidBodyWithControl::CollectWorldObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1681 · function

```
void FAnimNode_RigidBodyWithControl::CollectWorldObjects()
```

AST · строки 1681–1730

```
1683 Если (UnsafeWorld)
1686   Объявляет — TArray<FOverlapResult> Overlaps;
1687   Вызывает UnsafeWorld->OverlapMultiByChannel( Overlaps, CachedBounds.Center, FQuat::Identity, OverlapChannel, FCollisionShape::MakeSphere((float) CachedBounds.W), QueryParams, FCollisionResponseParams(ECR_Overlap))
1692   Перебор — for (const FOverlapResult& Overlap : Overlaps)
1694     Если (UPrimitiveComponent* OverlapComp = Overlap.GetComponent())
1696       Объявляет — FWorldObject* WorldObject = ComponentsInSim.Find(OverlapComp);
1697       Если (WorldObject != nullptr)
1700         Записывает в WorldObject->LastSeenTick значение ComponentsInSimTick
1702       Иначе
1705         Объявляет — const bool bIsSelf = (UnsafeOwner == OverlapComp->GetOwner());
1707         Если (!bIsSelf && IsComponentDesiredInSim(this, OverlapComp))
1711           Объявляет — FTransform TM = OverlapComp->GetComponentTransform();
1714           Объявляет — ImmediatePhysics::FActorHandle* ActorHandle = Simulation->CreateActor( ImmediatePhysics::MakeKinematicActorSetup(&OverlapComp->BodyInstance, TM));
1716           Вызывает ActorHandle->SetName(FName(OverlapComp->GetName()))
1717           Вызывает Simulation->AddToCollidingPairs(ActorHandle)
1718           Вызывает ComponentsInSim.Add( OverlapComp, FWorldObject(ActorHandle, ComponentsInSimTick, Overlap.Component))
```

<a id="sym-82812"></a>

## FAnimNode_RigidBodyWithControl::ExpireWorldObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1733 · function

```
void FAnimNode_RigidBodyWithControl::ExpireWorldObjects()
```

AST · строки 1733–1750

```
1736 Объявляет — TArray<const UPrimitiveComponent*> PrunedEntries;
1737 Перебор — for (auto& WorldEntry : ComponentsInSim)
1739   Объявляет — FWorldObject& WorldObject = WorldEntry.Value;
1740   Объявляет — const UPrimitiveComponent* WorldComp = WorldObject.Component.Get();
1743   Объявляет — const int32 ExpireTickCount = RBANWithControl_WorldObjectExpiry;
1744   Если (((ComponentsInSimTick - WorldObject.LastSeenTick) > ExpireTickCount) // Haven't seen this object for a while || !IsComponentDesiredInSim(this, WorldComp) )
1747     Записывает в WorldObject.bExpired значение true
```

<a id="sym-82813"></a>

## FAnimNode_RigidBodyWithControl::PurgeExpiredWorldObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1752 · function

```
void FAnimNode_RigidBodyWithControl::PurgeExpiredWorldObjects()
```

AST · строки 1752–1774

```
1755 Объявляет — TArray<const UPrimitiveComponent*> PurgedEntries;
1756 Перебор — for (auto& WorldEntry : ComponentsInSim)
1758   Объявляет — FWorldObject& WorldObject = WorldEntry.Value;
1760   Если (WorldObject.bExpired)
1762     Вызывает Simulation->DestroyActor(WorldObject.ActorHandle)
1763     Записывает в WorldObject.ActorHandle значение nullptr
1765     Вызывает PurgedEntries.Add(WorldEntry.Key)
1770 Перебор — for (const UPrimitiveComponent* PurgedEntry : PurgedEntries)
1772   Вызывает ComponentsInSim.Remove(PurgedEntry)
```

<a id="sym-82814"></a>

## FAnimNode_RigidBodyWithControl::UpdateWorldObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1779 · function

```
void FAnimNode_RigidBodyWithControl::UpdateWorldObjects(const FVector & LinearVel,const FVector & AngularVel,const float DeltaSeconds)
```

AST · строки 1779–1870

```
1782 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_UpdateWorldObjects)
1783 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBodyWithControl"))
1785 Если (ComponentsInSim.IsEmpty())
1787   Завершает вызов без значения
1790 Если (bCalculateVelocitiesForWorldGeometry)
1794   Объявляет — const FVector PrevSimSpacePosition = SimulationSpaceTransform.GetLocation() - LinearVel * DeltaSeconds;
1796   Объявляет — const FQuat SimSpaceDeltaOrientation = FQuat::MakeFromRotationVector(AngularVel * DeltaSeconds);
1797   Объявляет — const FQuat PrevSimSpaceOrientation = SimSpaceDeltaOrientation.Inverse() * SimulationSpaceTransform.GetRotation();
1799   Объявляет — const FTransform PrevSimSpaceTransform(PrevSimSpaceOrientation, PrevSimSpacePosition, FVector::OneVector);
1801   Перебор — for (const auto& WorldEntry : ComponentsInSim)
1803     Объявляет — const UPrimitiveComponent* OverlapComp = WorldEntry.Value.Component.Get();
1804     Если (OverlapComp != nullptr)
1806       Объявляет — ImmediatePhysics::FActorHandle* ActorHandle = WorldEntry.Value.ActorHandle;
1809       Объявляет — const FTransform CompWorldTransform = OverlapComp->BodyInstance.GetUnrealWorldTransform();
1810       Объявляет — const FVector CompWorldPosition = CompWorldTransform.GetLocation();
1811       Объявляет — const FQuat CompWorldOrientation = CompWorldTransform.GetRotation();
1813       Объявляет — const FVector CompSimSpacePosition = SimulationSpaceTransform.InverseTransformPosition(CompWorldPosition);
1814       Объявляет — const FQuat CompSimSpaceOrientation = SimulationSpaceTransform.InverseTransformRotation(CompWorldOrientation);
1817       Объявляет — const FTransform CompSimSpaceTransform(CompSimSpaceOrientation, CompSimSpacePosition, FVector::OneVector);
1827       Объявляет — const FVector Velocity = OverlapComp->BodyInstance.GetUnrealWorldVelocity();
1828       Объявляет — const FVector AngularVelocity = OverlapComp->BodyInstance.GetUnrealWorldAngularVelocityInRadians();
1833       Объявляет — const FVector PrevCompWorldPosition = CompWorldPosition - Velocity * DeltaSeconds;
1834       Объявляет — const FQuat DeltaWorldOrientation = FQuat::MakeFromRotationVector(AngularVelocity * DeltaSeconds);
1835       Объявляет — const FQuat PrevCompWorldOrientation = DeltaWorldOrientation.Inverse() * CompWorldOrientation;
1837       Объявляет — const FVector PrevCompSimSpacePosition = PrevSimSpaceTransform.InverseTransformPosition(CompWorldPosition);
1838       Объявляет — const FQuat PrevCompSimSpaceOrientation = PrevSimSpaceTransform.InverseTransformRotation(CompWorldOrientation);
1839       Объявляет — const FTransform PrevCompSimSpaceTransform(PrevCompSimSpaceOrientation, PrevCompSimSpacePosition, FVector::OneVector);
1841       Вызывает ActorHandle->InitWorldTransform(PrevCompSimSpaceTransform)
1842       Вызывает ActorHandle->SetKinematicTarget(CompSimSpaceTransform)
1846 Иначе
1848   Перебор — for (const auto& WorldEntry : ComponentsInSim)
1850     Объявляет — const UPrimitiveComponent* OverlapComp = WorldEntry.Value.Component.Get();
1851     Если (OverlapComp != nullptr)
1853       Объявляет — ImmediatePhysics::FActorHandle* ActorHandle = WorldEntry.Value.ActorHandle;
1856       Объявляет — const FTransform CompWorldTransform = OverlapComp->BodyInstance.GetUnrealWorldTransform();
1857       Объявляет — const FVector CompWorldPosition = CompWorldTransform.GetLocation();
1858       Объявляет — const FQuat CompWorldOrientation = CompWorldTransform.GetRotation();
1860       Объявляет — const FVector CompSimSpacePosition = SimulationSpaceTransform.InverseTransformPosition(CompWorldPosition);
1861       Объявляет — const FQuat CompSimSpaceOrientation = SimulationSpaceTransform.InverseTransformRotation(CompWorldOrientation);
1864       Объявляет — const FTransform CompSimSpaceTransform(CompSimSpaceOrientation, CompSimSpacePosition, FVector::OneVector);
1866       Вызывает ActorHandle->InitWorldTransform(CompSimSpaceTransform)
```

<a id="sym-82815"></a>

## FAnimNode_RigidBodyWithControl::InitializeBoneReferences

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 1872 · function

```
void FAnimNode_RigidBodyWithControl::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 1872–2001

```
1874 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences) /** We only need to update simulated bones and children of simulated bones*/ const
1876 Объявляет — int32 NumBodies = Bodies.Num();
1877 Вызывает OutputBoneData.Empty(NumBodies)
1879 Если (!RequiredBones.IsValid())
1881   Вызывает UE_LOGF(LogPhysicsControl, Warning, "FAnimNode_RigidBodyWithControl::InitializeBoneReferences: Required bones is invalid for Skeleton %ls / SkeletalMesh %ls.", *GetNameSafe(RequiredBones.GetSkeletonAsset()), *GetNameSafe(RequiredBones.GetSkeletalMeshAsset()))
1883   Завершает вызов без значения
1885 Объявляет — const FReferenceSkeleton& RefSkeleton = RequiredBones.GetReferenceSkeleton();
1886 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = RequiredBones.GetBoneIndicesArray();
1887 Объявляет — const int32 NumRequiredBoneIndices = RequiredBoneIndices.Num();
1889 Объявляет — int32 OutputBoneDataMaxBodyIndex = -1;
1891 Объявляет — int32 NumSimulatedBodies = 0;
1892 Объявляет — TArray<int32> SimulatedBodyIndices;
1894 Если (BaseBoneRef.BoneName == NAME_None)
1896   Записывает в BaseBoneRef.BoneName значение RefSkeleton.GetBoneName(0)
1899 Если (BaseBoneRef.BoneName != NAME_None)
1901   Вызывает BaseBoneRef.Initialize(RequiredBones)
1904 Если (!BaseBoneRef.HasValidSetup())
1908   Вызывает UE_LOGF(LogPhysicsControl, Log, "FAnimNode_RigidBodyWithControl: RigidBodyWithControl Simulation Base Bone \'%ls\' does not exist on SkeletalMesh %ls.", *BaseBoneRef.BoneName.ToString(), *GetNameSafe(RequiredBones.GetSkeletalMeshAsset()))
1911 Объявляет — bool bHasInvalidBoneReference = false;
1912 Цикл — for (int32 Index = 0; Index < NumRequiredBoneIndices; ++Index)
1914   Объявляет — const FCompactPoseBoneIndex CompactPoseBoneIndex(Index);
1915   Объявляет — const FBoneIndexType SkeletonBoneIndex = (FBoneIndexType) RequiredBones.GetSkeletonIndex(CompactPoseBoneIndex);
1916   Объявляет — const FBoneIndexType IndexToBodyNum = (FBoneIndexType) SkeletonBoneIndexToBodyIndex.Num();
1919   Если (SkeletonBoneIndex >= IndexToBodyNum)
1921     Записывает в bHasInvalidBoneReference значение true
1922     Выходит из ближайшего цикла или switch — break;
1925   Объявляет — const int32 BodyIndex = SkeletonBoneIndexToBodyIndex[SkeletonBoneIndex];
1927   Если (BodyIndex != INDEX_NONE)
1930     Объявляет — UE::PhysicsControl::FOutputBoneData& OutputData = OutputBoneData.AddDefaulted_GetRef();
1931     Записывает в OutputData.BodyIndex значение BodyIndex
1932     Записывает в OutputBoneDataMaxBodyIndex значение FMath::Max(OutputBoneDataMaxBodyIndex, BodyIndex)
1933     Записывает в OutputData.CompactPoseBoneIndex значение CompactPoseBoneIndex
1935     Если (BodyAnimData[BodyIndex].bIsSimulated)
1937       Операция — ++NumSimulatedBodies
1938       Вызывает SimulatedBodyIndices.AddUnique(BodyIndex)
1941     Вызывает OutputData.BoneIndicesToParentBody.Add(CompactPoseBoneIndex)
1944     Записывает в OutputData.ParentBodyIndex значение INDEX_NONE
1945     Объявляет — FCompactPoseBoneIndex CompactParentIndex = RequiredBones.GetParentBoneIndex(CompactPoseBoneIndex);
1946     Записывает в OutputData.CompactPoseParentBoneIndex значение CompactParentIndex
1947     Цикл с условием — while (CompactParentIndex != INDEX_NONE)
1949       Объявляет — const FBoneIndexType SkeletonParentBoneIndex = (FBoneIndexType ) RequiredBones.GetSkeletonIndex(CompactParentIndex);
1952       Если (SkeletonParentBoneIndex >= IndexToBodyNum)
1954         Записывает в bHasInvalidBoneReference значение true
1955         Выходит из ближайшего цикла или switch — break;
1958       Записывает в OutputData.ParentBodyIndex значение SkeletonBoneIndexToBodyIndex[SkeletonParentBoneIndex]
1959       Записывает в OutputData.CompactPoseParentBoneIndex значение CompactParentIndex
1960       Если (OutputData.ParentBodyIndex != INDEX_NONE)
1962         Выходит из ближайшего цикла или switch — break;
1965       Вызывает OutputData.BoneIndicesToParentBody.Add(CompactParentIndex)
1966       Записывает в CompactParentIndex значение RequiredBones.GetParentBoneIndex(CompactParentIndex)
1969     Если (bHasInvalidBoneReference)
1971       Выходит из ближайшего цикла или switch — break;
1976 Если (bHasInvalidBoneReference)
1979   Вызывает ensureMsgf(false, TEXT("FAnimNode_RigidBodyWithControl::InitializeBoneReferences: The Skeleton %s, is missing bones that SkeletalMesh %s needs. Skeleton might need to be resaved."), *GetNameSafe(RequiredBones.GetSkeletonAsset()), *GetNameSafe(RequiredBones.GetSkeletalMeshAsset()))
1981   Вызывает OutputBoneData.Empty()
1983 Иначе
1986   Вызывает PoseData.SetSize(OutputBoneDataMaxBodyIndex + 1)
1990   Записывает в bCheckForBodyTransformInit значение true
1992   Если (Simulation)
1994     Вызывает Simulation->SetNumActiveBodies(NumSimulatedBodies, SimulatedBodyIndices)
1998   Вызывает CapturedFrozenPose.Empty()
1999   Вызывает CapturedFrozenCurves.Empty()
```

<a id="sym-82816"></a>

## FAnimNode_RigidBodyWithControl::AddImpulseAtLocation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 2003 · function

```
void FAnimNode_RigidBodyWithControl::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName)
```

AST · строки 2003–2014

```
2006 Цикл — for (int32 BodyIndex = 0; BodyIndex < Bodies.Num(); ++BodyIndex)
2008   Объявляет — ImmediatePhysics::FActorHandle* Body = Bodies[BodyIndex];
2009   Если (Body->GetName() == BoneName)
2011     Вызывает Body->AddImpulseAtLocation(Impulse, Location)
```

<a id="sym-82817"></a>

## FAnimNode_RigidBodyWithControl::OnInitializeAnimInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 2016 · function

```
void FAnimNode_RigidBodyWithControl::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

Передаёт управление InitPhysics с аргументами InAnimInstance. Сам вызов записан как отдельная инструкция.

AST · строки 2016–2019

```
2018 Вызывает InitPhysics(InAnimInstance)
```

<a id="sym-82818"></a>

## FAnimNode_RigidBodyWithControl::PostSerialize

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 2022 · function

```
void FAnimNode_RigidBodyWithControl::PostSerialize(const FArchive & Ar)
```

AST · строки 2022–2024

```
2023 Пустое тело функции.
```

<a id="sym-82819"></a>

## FAnimNode_RigidBodyWithControl::IsValidToEvaluate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 2027 · function

```
bool FAnimNode_RigidBodyWithControl::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

Возвращает результат BaseBoneRef.IsValidToEvaluate с аргументами RequiredBones. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2027–2030

```
2029 Возвращает BaseBoneRef.IsValidToEvaluate(RequiredBones)
```

<a id="sym-82820"></a>

## FAnimNode_RigidBodyWithControl::GetNumBodies

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/AnimNode_RigidBodyWithControl.cpp, строка 2032 · function

```
const int32 FAnimNode_RigidBodyWithControl::GetNumBodies() const
```

Возвращает результат Bodies.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2032–2035

```
2034 Возвращает Bodies.Num()
```

<a id="sym-82821"></a>

## FInitialCharacterControls::FInitialCharacterControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlActor.cpp, строка 12 · prototype

```
FInitialCharacterControls::FInitialCharacterControls()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-82822"></a>

## FInitialCharacterControls::~FInitialCharacterControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlActor.cpp, строка 13 · prototype

```
FInitialCharacterControls::~FInitialCharacterControls()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-82823"></a>

## UPhysicsControlInitializerComponent::CreateInitialCharacterControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlActor.cpp, строка 16 · function

```
void UPhysicsControlInitializerComponent::CreateInitialCharacterControls(UPhysicsControlComponent * ControlComponent)
```

AST · строки 16–59

```
18 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = nullptr;
20 Если (InitialCharacterControls.CharacterActor.IsValid())
22   Если (InitialCharacterControls.SkeletalMeshComponentName != NAME_None)
24     Перебор — for (UActorComponent* Component : InitialCharacterControls.CharacterActor->GetComponents())
26       Если (Component->GetFName() == InitialCharacterControls.SkeletalMeshComponentName)
28         Записывает в SkeletalMeshComponent значение Cast<USkeletalMeshComponent>(Component)
29         Выходит из ближайшего цикла или switch — break;
33   Иначе
35     Записывает в SkeletalMeshComponent значение InitialCharacterControls.CharacterActor->GetComponentByClass<USkeletalMeshComponent>()
39 Если (SkeletalMeshComponent)
41   Объявляет — FPhysicsControlNames AllWorldSpaceControls;
42   Объявляет — TMap<FName, FPhysicsControlNames> LimbWorldSpaceControls;
43   Объявляет — FPhysicsControlNames AllParentSpaceControls;
44   Объявляет — TMap<FName, FPhysicsControlNames> LimbParentSpaceControls;
45   Объявляет — TMap<FName, FPhysicsControlNames> LimbBodyModifiers;
46   Объявляет — FPhysicsControlNames AllBodyModifiers;
48   Вызывает ControlComponent->CreateControlsAndBodyModifiersFromLimbBones( AllWorldSpaceControls, LimbWorldSpaceControls, AllParentSpaceControls, LimbParentSpaceControls, AllBodyModifiers, LimbBodyModifiers, SkeletalMeshComponent, InitialCharacterControls.LimbSetupData, InitialCharacterControls.WorldSpaceControlData, InitialCharacterControls.ParentSpaceControlData, InitialCharacterControls.BodyModifierData )
```

<a id="sym-82824"></a>

## UPhysicsControlInitializerComponent::CreateOrUpdateInitialControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlActor.cpp, строка 62 · function

```
void UPhysicsControlInitializerComponent::CreateOrUpdateInitialControls(UPhysicsControlComponent * ControlComponent)
```

AST · строки 62–140

```
65 Перебор — for (const TPair<FName, FInitialPhysicsControl>& InitialPhysicsControlPair : InitialControls)
67   Объявляет — const FName Name = InitialPhysicsControlPair.Key;
68   Объявляет — const FInitialPhysicsControl& InitialPhysicsControl = InitialPhysicsControlPair.Value;
70   Объявляет — UMeshComponent* ChildMeshComponent = nullptr;
71   Если (InitialPhysicsControl.ChildActor.IsValid())
73     Если (InitialPhysicsControl.ChildMeshComponentName != NAME_None)
75       Перебор — for (UActorComponent* Component : InitialPhysicsControl.ChildActor->GetComponents())
77         Если (Component->GetFName() == InitialPhysicsControl.ChildMeshComponentName)
79           Записывает в ChildMeshComponent значение Cast<UMeshComponent>(Component)
80           Выходит из ближайшего цикла или switch — break;
84     Иначе
86       Записывает в ChildMeshComponent значение Cast<UMeshComponent>(InitialPhysicsControl.ChildActor->GetRootComponent())
90   Если (!ChildMeshComponent)
92     Переходит к следующей итерации — continue;
95   Объявляет — UMeshComponent* ParentMeshComponent = nullptr;
96   Если (InitialPhysicsControl.ParentActor.IsValid())
98     Если (InitialPhysicsControl.ParentMeshComponentName != NAME_None)
100       Перебор — for (UActorComponent* Component : InitialPhysicsControl.ParentActor->GetComponents())
102         Если (Component->GetFName() == InitialPhysicsControl.ParentMeshComponentName)
104           Записывает в ParentMeshComponent значение Cast<UMeshComponent>(Component)
105           Выходит из ближайшего цикла или switch — break;
109     Иначе
111       Записывает в ParentMeshComponent значение Cast<UMeshComponent>(InitialPhysicsControl.ParentActor->GetRootComponent())
116   Объявляет — TArray<FName> Sets = ControlComponent->GetSetsContainingControl(Name);
117   Если (ControlComponent->GetControlExists(Name))
119     Вызывает ControlComponent->DestroyControl(Name)
122   Если (ControlComponent->CreateNamedControl( Name, ParentMeshComponent, InitialPhysicsControl.ParentBoneName, ChildMeshComponent, InitialPhysicsControl.ChildBoneName, InitialPhysicsControl.ControlData, InitialPhysicsControl.ControlTarget, "All"))
133     Объявляет — FPhysicsControlNames Names;
134     Перебор — for (FName Set : Sets)
136       Вызывает ControlComponent->AddControlToSet(Names, Name, Set)
```

<a id="sym-82825"></a>

## UPhysicsControlInitializerComponent::CreateOrUpdateInitialBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlActor.cpp, строка 143 · function

```
void UPhysicsControlInitializerComponent::CreateOrUpdateInitialBodyModifiers(UPhysicsControlComponent * ControlComponent)
```

AST · строки 143–194

```
146 Перебор — for (const TPair<FName, FInitialBodyModifier>& InitialBodyModifierPair : InitialBodyModifiers)
148   Объявляет — const FName Name = InitialBodyModifierPair.Key;
149   Объявляет — const FInitialBodyModifier& InitialBodyModifier = InitialBodyModifierPair.Value;
151   Объявляет — UMeshComponent* MeshComponent = nullptr;
152   Если (InitialBodyModifier.Actor.IsValid())
154     Если (InitialBodyModifier.MeshComponentName != NAME_None)
156       Перебор — for (UActorComponent* Component : InitialBodyModifier.Actor->GetComponents())
158         Если (Component->GetFName() == InitialBodyModifier.MeshComponentName)
160           Записывает в MeshComponent значение Cast<UMeshComponent>(Component)
161           Выходит из ближайшего цикла или switch — break;
165     Иначе
167       Записывает в MeshComponent значение Cast<UMeshComponent>(InitialBodyModifier.Actor->GetRootComponent())
171   Если (!MeshComponent)
173     Переходит к следующей итерации — continue;
177   Объявляет — TArray<FName> Sets = ControlComponent->GetSetsContainingBodyModifier(Name);
178   Если (ControlComponent->GetBodyModifierExists(Name))
180     Вызывает ControlComponent->DestroyBodyModifier(Name)
183   Если (ControlComponent->CreateNamedBodyModifier( Name, MeshComponent, InitialBodyModifier.BoneName, "All", InitialBodyModifier.BodyModifierData))
187     Объявляет — FPhysicsControlNames Names;
188     Перебор — for (FName Set : Sets)
190       Вызывает ControlComponent->AddBodyModifierToSet(Names, Name, Set)
```

<a id="sym-82826"></a>

## UPhysicsControlInitializerComponent::CreateControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlActor.cpp, строка 197 · function

```
void UPhysicsControlInitializerComponent::CreateControls(UPhysicsControlComponent * PhysicsControlComponent)
```

AST · строки 197–208

```
199 Если (!PhysicsControlComponent)
201   Завершает вызов без значения
203 Вызывает PhysicsControlComponent->RegisterAllComponentTickFunctions(true)
205 Вызывает CreateInitialCharacterControls(PhysicsControlComponent)
206 Вызывает CreateOrUpdateInitialControls(PhysicsControlComponent)
207 Вызывает CreateOrUpdateInitialBodyModifiers(PhysicsControlComponent)
```

<a id="sym-82827"></a>

## UPhysicsControlInitializerComponent::BeginPlay

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlActor.cpp, строка 211 · function

```
void UPhysicsControlInitializerComponent::BeginPlay()
```

AST · строки 211–222

```
213 Вызывает Super::BeginPlay()
214 Если (bCreateControlsAtBeginPlay)
216   Объявляет — UPhysicsControlComponent* ControlComponent = GetOwner()->GetComponentByClass<UPhysicsControlComponent>();
217   Если (ControlComponent)
219     Вызывает CreateControls(ControlComponent)
```

<a id="sym-82828"></a>

## UPhysicsControlInitializerComponent::UPhysicsControlInitializerComponent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlActor.cpp, строка 225 · function

```
UPhysicsControlInitializerComponent::UPhysicsControlInitializerComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 225–228

```
226 Инициализирует — : Super(ObjectInitializer)
227 Пустое тело функции.
```

<a id="sym-82829"></a>

## APhysicsControlActor::APhysicsControlActor

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlActor.cpp, строка 231 · function

```
APhysicsControlActor::APhysicsControlActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 231–255

```
232 Инициализирует — : Super(ObjectInitializer)
235 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> KBSJointTexture; FName NAME_Physics; FConstructorStatics() : KBSJointTexture(TEXT("/Engine/EditorResources/S_KBSJoint")) , NAME_Physics(TEXT("Physics")) { } }
245 Объявляет — static FConstructorStatics ConstructorStatics;
247 Записывает в ControlComponent значение CreateDefaultSubobject<UPhysicsControlComponent>(TEXT("MyControlComponent"))
248 Записывает в RootComponent значение ControlComponent
250 Записывает в ControlInitializerComponent значение CreateDefaultSubobject<UPhysicsControlInitializerComponent>(TEXT("MyControlInitializerComponent"))
252 Записывает в PrimaryActorTick.bCanEverTick значение true
254 Вызывает SetHidden(true)
```

<a id="sym-82830"></a>

## APhysicsControlActor::APhysicsControlActor::FConstructorStatics::FConstructorStatics

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlActor.cpp, строка 239 · function

```
APhysicsControlActor::APhysicsControlActor::FConstructorStatics::FConstructorStatics()
```

AST · строки 239–243

```
240 Инициализирует — : KBSJointTexture(TEXT("/Engine/EditorResources/S_KBSJoint")) , NAME_Physics(TEXT("Physics"))
242 Пустое тело функции.
```

<a id="sym-82831"></a>

## UPhysicsControlAsset::UPhysicsControlAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 11 · function

```
UPhysicsControlAsset::UPhysicsControlAsset()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-82832"></a>

## UPhysicsControlAsset::ShowCompiledData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 17 · function

```
void UPhysicsControlAsset::ShowCompiledData() const
```

AST · строки 17–49

```
19 Вызывает UE_LOGF(LogTemp, Log, "Character setup data:")
20 Перебор — for (const FPhysicsControlLimbSetupData& LimbSetupData : CharacterSetupData.LimbSetupData)
22   Вызывает UE_LOGF(LogTemp, Log, "Limb %ls", *LimbSetupData.LimbName.ToString())
23   Вызывает UE_LOGF(LogTemp, Log, "  Start bone %ls", *LimbSetupData.StartBone.ToString())
24   Вызывает UE_LOGF(LogTemp, Log, "  Include parent bone %d", LimbSetupData.bIncludeParentBone)
25   Вызывает UE_LOGF(LogTemp, Log, "  Create world space controls %d", LimbSetupData.bCreateWorldSpaceControls)
26   Вызывает UE_LOGF(LogTemp, Log, "  Create parent space controls %d", LimbSetupData.bCreateParentSpaceControls)
27   Вызывает UE_LOGF(LogTemp, Log, "  Create body modifiers %d", LimbSetupData.bCreateBodyModifiers)
29 Вызывает UE_LOGF(LogTemp, Log, "Additional controls and modifiers:")
30 Вызывает UE_LOGF(LogTemp, Log, "  Additional controls:")
31 Перебор — for (TMap<FName, FPhysicsControlCreationData>::ElementType ControlPair : AdditionalControlsAndModifiers.Controls)
33   Вызывает UE_LOGF(LogTemp, Log, "    %ls:", *ControlPair.Key.ToString())
34   Вызывает UE_LOGF(LogTemp, Log, "      Parent bone %ls:", *ControlPair.Value.Control.ParentBoneName.ToString())
35   Вызывает UE_LOGF(LogTemp, Log, "      Child bone %ls:", *ControlPair.Value.Control.ChildBoneName.ToString())
37 Вызывает UE_LOGF(LogTemp, Log, "  Additional modifiers:")
38 Перебор — for (TMap<FName, FPhysicsBodyModifierCreationData>::ElementType ModifierPair : AdditionalControlsAndModifiers.Modifiers)
40   Вызывает UE_LOGF(LogTemp, Log, "    %ls:", *ModifierPair.Key.ToString())
41   Вызывает UE_LOGF(LogTemp, Log, "      Bone %ls:", *ModifierPair.Value.Modifier.BoneName.ToString())
43 Вызывает UE_LOGF(LogTemp, Log, "Profiles:")
44 Перебор — for (TMap<FName, FPhysicsControlControlAndModifierUpdates>::ElementType ProfilePair : Profiles)
46   Вызывает UE_LOGF(LogTemp, Log, "  %ls:", *ProfilePair.Key.ToString())
```

<a id="sym-82833"></a>

## UPhysicsControlAsset::Compile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 52 · function

```
void UPhysicsControlAsset::Compile()
```

AST · строки 52–72

```
54 Записывает в CharacterSetupData значение GetCharacterSetupData()
55 Записывает в AdditionalControlsAndModifiers значение GetAdditionalControlsAndModifiers()
56 Записывает в AdditionalSets значение GetAdditionalSets()
57 Записывает в InitialControlAndModifierUpdates значение GetInitialControlAndModifierUpdates()
59 Объявляет — TArray<FName> OrigKeys;
60 Вызывает Profiles.GetKeys(OrigKeys)
62 Записывает в Profiles значение GetProfiles()
64 Объявляет — TArray<FName> NewKeys;
65 Вызывает Profiles.GetKeys(NewKeys)
67 Объявляет — bool bProfileListChanged = (OrigKeys != NewKeys);
69 Вызывает OnControlAssetCompiledDelegate.Broadcast(bProfileListChanged)
71 Вызывает Modify()
```

<a id="sym-82834"></a>

## UPhysicsControlAsset::IsCompilationNeeded

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 75 · function

```
bool UPhysicsControlAsset::IsCompilationNeeded() const
```

AST · строки 75–98

```
77 Если (CharacterSetupData != GetCharacterSetupData())
79   Возвращает true
81 Если (AdditionalControlsAndModifiers != GetAdditionalControlsAndModifiers())
83   Возвращает true
85 Если (AdditionalSets != GetAdditionalSets())
87   Возвращает true
89 Если (InitialControlAndModifierUpdates != GetInitialControlAndModifierUpdates())
91   Возвращает true
93 Если (!Profiles.OrderIndependentCompareEqual(GetProfiles()))
95   Возвращает true
97 Возвращает false
```

<a id="sym-82835"></a>

## UPhysicsControlAsset::IsSetupDirty

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 101 · function

```
bool UPhysicsControlAsset::IsSetupDirty() const
```

AST · строки 101–120

```
103 Если (CharacterSetupData != GetCharacterSetupData())
105   Возвращает true
107 Если (AdditionalControlsAndModifiers != GetAdditionalControlsAndModifiers())
109   Возвращает true
111 Если (AdditionalSets != GetAdditionalSets())
113   Возвращает true
115 Если (InitialControlAndModifierUpdates != GetInitialControlAndModifierUpdates())
117   Возвращает true
119 Возвращает false
```

<a id="sym-82836"></a>

## UPhysicsControlAsset::GetDirtyProfiles

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 123 · function

```
TArray<FName> UPhysicsControlAsset::GetDirtyProfiles() const
```

AST · строки 123–139

```
125 Объявляет — TArray<FName> DirtyProfiles;
127 Объявляет — TMap<FName, FPhysicsControlControlAndModifierUpdates> CompiledProfiles = GetProfiles();
129 Перебор — for (TMap<FName, FPhysicsControlControlAndModifierUpdates>::ElementType ProfilePair : Profiles)
131   Объявляет — FPhysicsControlControlAndModifierUpdates* Compiled = CompiledProfiles.Find(ProfilePair.Key);
132   Если (Compiled && *Compiled == ProfilePair.Value)
134     Переходит к следующей итерации — continue;
136   Вызывает DirtyProfiles.Push(ProfilePair.Key)
138 Возвращает DirtyProfiles
```

<a id="sym-82837"></a>

## UPhysicsControlAsset::GetCharacterSetupData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 143 · function

```
FPhysicsControlCharacterSetupData UPhysicsControlAsset::GetCharacterSetupData() const
```

AST · строки 143–152

```
145 Объявляет — FPhysicsControlCharacterSetupData CompiledCharacterSetupData;
146 Если (ParentAsset.LoadSynchronous())
148   Записывает в CompiledCharacterSetupData значение ParentAsset->GetCharacterSetupData()
150 Обновляет CompiledCharacterSetupData операцией += с MyCharacterSetupData
151 Возвращает CompiledCharacterSetupData
```

<a id="sym-82838"></a>

## UPhysicsControlAsset::GetAdditionalControlsAndModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 155 · function

```
FPhysicsControlAndBodyModifierCreationDatas UPhysicsControlAsset::GetAdditionalControlsAndModifiers() const
```

AST · строки 155–165

```
157 Объявляет — FPhysicsControlAndBodyModifierCreationDatas CompiledAdditionalControlsAndModifiers;
158 Если (ParentAsset.LoadSynchronous())
160   Записывает в CompiledAdditionalControlsAndModifiers значение ParentAsset->GetAdditionalControlsAndModifiers()
163 Обновляет CompiledAdditionalControlsAndModifiers операцией += с MyAdditionalControlsAndModifiers
164 Возвращает CompiledAdditionalControlsAndModifiers
```

<a id="sym-82839"></a>

## UPhysicsControlAsset::GetAdditionalSets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 168 · function

```
FPhysicsControlSetUpdates UPhysicsControlAsset::GetAdditionalSets() const
```

AST · строки 168–177

```
170 Объявляет — FPhysicsControlSetUpdates CompiledAdditionalSets;
171 Если (ParentAsset.LoadSynchronous())
173   Записывает в CompiledAdditionalSets значение ParentAsset->GetAdditionalSets()
175 Обновляет CompiledAdditionalSets операцией += с MyAdditionalSets
176 Возвращает CompiledAdditionalSets
```

<a id="sym-82840"></a>

## UPhysicsControlAsset::GetInitialControlAndModifierUpdates

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 180 · function

```
TArray<FPhysicsControlControlAndModifierUpdates> UPhysicsControlAsset::GetInitialControlAndModifierUpdates() const
```

AST · строки 180–189

```
182 Объявляет — TArray<FPhysicsControlControlAndModifierUpdates> CompiledInitialControlAndModifierUpdates;
183 Если (ParentAsset.LoadSynchronous())
185   Записывает в CompiledInitialControlAndModifierUpdates значение ParentAsset->GetInitialControlAndModifierUpdates()
187 Вызывает CompiledInitialControlAndModifierUpdates.Append(MyInitialControlAndModifierUpdates)
188 Возвращает CompiledInitialControlAndModifierUpdates
```

<a id="sym-82841"></a>

## UPhysicsControlAsset::GetProfiles

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 192 · function

```
TMap<FName,FPhysicsControlControlAndModifierUpdates> UPhysicsControlAsset::GetProfiles() const
```

AST · строки 192–208

```
194 Объявляет — TMap<FName, FPhysicsControlControlAndModifierUpdates> CompiledProfiles;
195 Если (ParentAsset.LoadSynchronous())
197   Записывает в CompiledProfiles значение ParentAsset->GetProfiles()
199 Перебор — for (const TSoftObjectPtr<UPhysicsControlAsset>& AdditionalProfileAsset : AdditionalProfileAssets)
201   Если (AdditionalProfileAsset.LoadSynchronous())
203     Вызывает CompiledProfiles.Append(AdditionalProfileAsset->GetProfiles())
206 Вызывает CompiledProfiles.Append(MyProfiles)
207 Возвращает CompiledProfiles
```

<a id="sym-82842"></a>

## UPhysicsControlAsset::GetPhysicsAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 214 · function

```
UPhysicsAsset * UPhysicsControlAsset::GetPhysicsAsset() const
```

Возвращает результат PhysicsAsset.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает PhysicsAsset.LoadSynchronous()
```

<a id="sym-82843"></a>

## UPhysicsControlAsset::SetPhysicsAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 220 · function

```
void UPhysicsControlAsset::SetPhysicsAsset(UPhysicsAsset * InPhysicsAsset)
```

Выполняет присваивание PhysicsAsset из InPhysicsAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–223

```
222 Записывает в PhysicsAsset значение InPhysicsAsset
```

<a id="sym-82844"></a>

## UPhysicsControlAsset::GetPreviewMeshPropertyName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 226 · function

```
const FName UPhysicsControlAsset::GetPreviewMeshPropertyName()
```

Возвращает результат GET_MEMBER_NAME_STRING_CHECKED с аргументами UPhysicsAsset, PreviewSkeletalMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает GET_MEMBER_NAME_STRING_CHECKED(UPhysicsAsset, PreviewSkeletalMesh)
```

<a id="sym-82845"></a>

## UPhysicsControlAsset::SetPreviewMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 234 · function

```
void UPhysicsControlAsset::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty)
```

AST · строки 234–242

```
236 Ветка препроцессора — #if WITH_EDITOR
237   Если (UPhysicsAsset* PA = GetPhysicsAsset())
239     Вызывает PA->SetPreviewMesh(PreviewMesh, bMarkAsDirty)
```

<a id="sym-82846"></a>

## UPhysicsControlAsset::GetPreviewMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlAsset.cpp, строка 245 · function

```
USkeletalMesh * UPhysicsControlAsset::GetPreviewMesh() const
```

AST · строки 245–254

```
247 Ветка препроцессора — #if WITH_EDITOR
248   Если (UPhysicsAsset* PA = GetPhysicsAsset())
250     Возвращает PA->GetPreviewMesh()
253 Возвращает nullptr
```

<a id="sym-82847"></a>

## FindNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 23 · function

```
const TArray<FName> * FindNamesInSet(const FPhysicsControlNameRecords & NameRecords,const FName SetName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–27

```
26 Возвращает nullptr
```

<a id="sym-82848"></a>

## FindNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 30 · function

```
const TArray<FName> * FindNamesInSet(const FPhysicsControlNameRecords & NameRecords,const FName SetName)
```

Возвращает результат NameRecords.ControlSets.Find с аргументами SetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–34

```
33 Возвращает NameRecords.ControlSets.Find(SetName)
```

<a id="sym-82849"></a>

## FindNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 37 · function

```
const TArray<FName> * FindNamesInSet(const FPhysicsControlNameRecords & NameRecords,const FName SetName)
```

Возвращает результат NameRecords.BodyModifierSets.Find с аргументами SetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–41

```
40 Возвращает NameRecords.BodyModifierSets.Find(SetName)
```

<a id="sym-82850"></a>

## GetNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 44 · function

```
TArray<FName> GetNamesInSet(const FRigidBodyWithControlReference & RigidBodyWithControl,const FName SetName)
```

AST · строки 44–61

```
47 Объявляет — TArray<FName> OutputNames;
49 Вызывает RigidBodyWithControl.CallAnimNodeFunction<FAnimNode_RigidBodyWithControl>( TEXT("GetControlNamesInSet"), [&OutputNames, SetName](FAnimNode_RigidBodyWithControl& InRigidBodyWithControl) { if (const TArray<FName>* FoundNames = FindNamesInSet<TParameterType>( InRigidBodyWithControl.GetNameRecords(), SetName)) { OutputNames = *FoundNames; } })
60 Возвращает OutputNames
```

<a id="sym-82851"></a>

## GetNamesInSet::__anonb9db3e510102

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 52 · function

```
GetNamesInSet::__anonb9db3e510102(FAnimNode_RigidBodyWithControl& InRigidBodyWithControl)
```

Лямбда AST · строки 52–58

```
51 Захват лямбды — [&OutputNames, SetName]
53 Если (const TArray<FName>* FoundNames = FindNamesInSet<TParameterType>( InRigidBodyWithControl.GetNameRecords(), SetName))
56   Записывает в OutputNames значение *FoundNames
```

<a id="sym-82852"></a>

## InterpolateParametersContainers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 64 · function

```
void InterpolateParametersContainers(TArray<TNamedParameters> & TargetContainer,const TArray<TNamedParameters> & SourceContainer,const float Weight)
```

AST · строки 64–82

```
67 Перебор — for (const TNamedParameters& Source : SourceContainer)
69   Объявляет — const FName SourceName = Source.Name;
70   Если (TNamedParameters* const ExistingUpdate = TargetContainer.FindByPredicate( [SourceName](const TNamedParameters& Element) { return Element.Name == SourceName; }))
74     Записывает в ExistingUpdate->Data значение Interpolate(ExistingUpdate->Data, Source.Data, Weight)
76   Иначе
79     Вызывает TargetContainer.Add(Source)
```

<a id="sym-82853"></a>

## InterpolateParametersContainers::__anonb9db3e510202

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 71 · function

```
InterpolateParametersContainers::__anonb9db3e510202(const TNamedParameters& Element)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [SourceName]
71 Возвращает Element.Name == SourceName
```

<a id="sym-82854"></a>

## BlendParametersThroughSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 85 · function

```
void BlendParametersThroughSet(const FPhysicsControlControlAndModifierParameters & InParametersContainer,const TNamedParameters & InStartParameters,const TNamedParameters & InEndParameters,const TArray<FName> & Names,FPhysicsControlControlAndModifierParameters & OutParametersContainer)
```

AST · строки 85–103

```
92 Записывает в OutParametersContainer значение InParametersContainer
94 Объявляет — const float WeightDelta = 1.0f / static_cast<float>(Names.Num() - 1);
95 Объявляет — float Weight = 0.0f;
97 Перебор — for (const FName& Name : Names)
99   Вызывает OutParametersContainer.Add( TNamedParameters(Name, Interpolate(InStartParameters.Data, InEndParameters.Data, Weight)))
101   Обновляет Weight операцией += с WeightDelta
```

<a id="sym-82855"></a>

## UPhysicsControlBPLibrary::AddControlParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 106 · function

```
void UPhysicsControlBPLibrary::AddControlParameters(FPhysicsControlControlAndModifierParameters & InParametersContainer,FPhysicsControlControlAndModifierParameters & OutParametersContainer,const FName Name,const FPhysicsControlSparseData & ControlData)
```

AST · строки 106–114

```
112 Записывает в OutParametersContainer значение InParametersContainer
113 Вызывает OutParametersContainer.Add(FPhysicsControlNamedControlParameters(Name, ControlData))
```

<a id="sym-82856"></a>

## UPhysicsControlBPLibrary::AddMultipleControlParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 117 · function

```
void UPhysicsControlBPLibrary::AddMultipleControlParameters(FPhysicsControlControlAndModifierParameters & InParametersContainer,FPhysicsControlControlAndModifierParameters & OutParametersContainer,const TArray<FName> & Names,const FPhysicsControlSparseData & ControlData)
```

AST · строки 117–130

```
123 Записывает в OutParametersContainer значение InParametersContainer
124 Вызывает OutParametersContainer.ControlParameters.Reserve(OutParametersContainer.ControlParameters.Num() + Names.Num())
126 Перебор — for (const FName Name : Names)
128   Вызывает OutParametersContainer.Add(FPhysicsControlNamedControlParameters(Name, ControlData))
```

<a id="sym-82857"></a>

## UPhysicsControlBPLibrary::AddModifierParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 133 · function

```
void UPhysicsControlBPLibrary::AddModifierParameters(FPhysicsControlControlAndModifierParameters & InParametersContainer,FPhysicsControlControlAndModifierParameters & OutParametersContainer,const FName Name,const FPhysicsControlModifierSparseData & ModifierData)
```

AST · строки 133–141

```
139 Записывает в OutParametersContainer значение InParametersContainer
140 Вызывает OutParametersContainer.Add(FPhysicsControlNamedModifierParameters(Name, ModifierData))
```

<a id="sym-82858"></a>

## UPhysicsControlBPLibrary::AddMultipleModifierParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 144 · function

```
void UPhysicsControlBPLibrary::AddMultipleModifierParameters(FPhysicsControlControlAndModifierParameters & InParametersContainer,FPhysicsControlControlAndModifierParameters & OutParametersContainer,const TArray<FName> & Names,const FPhysicsControlModifierSparseData & ModifierData)
```

AST · строки 144–157

```
150 Записывает в OutParametersContainer значение InParametersContainer
151 Вызывает OutParametersContainer.ModifierParameters.Reserve(OutParametersContainer.ModifierParameters.Num() + Names.Num())
153 Перебор — for (const FName Name : Names)
155   Вызывает OutParametersContainer.Add(FPhysicsControlNamedModifierParameters(Name, ModifierData))
```

<a id="sym-82859"></a>

## UPhysicsControlBPLibrary::BlendParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 160 · function

```
void UPhysicsControlBPLibrary::BlendParameters(FPhysicsControlControlAndModifierParameters & InParametersContainerA,FPhysicsControlControlAndModifierParameters & InParametersContainerB,const float InInterpolationWeight,FPhysicsControlControlAndModifierParameters & OutParametersContainers)
```

AST · строки 160–172

```
166 Записывает в OutParametersContainers значение InParametersContainerA
168 Вызывает InterpolateParametersContainers( OutParametersContainers.ControlParameters, InParametersContainerB.ControlParameters, InInterpolationWeight)
170 Вызывает InterpolateParametersContainers( OutParametersContainers.ModifierParameters, InParametersContainerB.ModifierParameters, InInterpolationWeight)
```

<a id="sym-82860"></a>

## UPhysicsControlBPLibrary::BlendControlParametersThroughSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 175 · function

```
void UPhysicsControlBPLibrary::BlendControlParametersThroughSet(FPhysicsControlControlAndModifierParameters & InParametersContainer,const FPhysicsControlNamedControlParameters & InStartParameters,const FPhysicsControlNamedControlParameters & InEndParameters,const TArray<FName> & InNames,FPhysicsControlControlAndModifierParameters & OutParametersContainer)
```

Передаёт управление BlendParametersThroughSet с аргументами InParametersContainer, InStartParameters, InEndParameters, InNames, OutParametersContainer. Сам вызов записан как отдельная инструкция.

AST · строки 175–183

```
182 Вызывает BlendParametersThroughSet(InParametersContainer, InStartParameters, InEndParameters, InNames, OutParametersContainer)
```

<a id="sym-82861"></a>

## UPhysicsControlBPLibrary::BlendModifierParametersThroughSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 186 · function

```
void UPhysicsControlBPLibrary::BlendModifierParametersThroughSet(FPhysicsControlControlAndModifierParameters & InParametersContainer,const FPhysicsControlNamedModifierParameters & InStartParameters,const FPhysicsControlNamedModifierParameters & InEndParameters,const TArray<FName> & InNames,FPhysicsControlControlAndModifierParameters & OutParametersContainer)
```

Передаёт управление BlendParametersThroughSet с аргументами InParametersContainer, InStartParameters, InEndParameters, InNames, OutParametersContainer. Сам вызов записан как отдельная инструкция.

AST · строки 186–194

```
193 Вызывает BlendParametersThroughSet(InParametersContainer, InStartParameters, InEndParameters, InNames, OutParametersContainer)
```

<a id="sym-82862"></a>

## UPhysicsControlBPLibrary::ConvertToRigidBodyWithControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 197 · function

```
FRigidBodyWithControlReference UPhysicsControlBPLibrary::ConvertToRigidBodyWithControl(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 197–202

```
201 Возвращает FAnimNodeReference::ConvertToType<FRigidBodyWithControlReference>(Node, Result)
```

<a id="sym-82863"></a>

## UPhysicsControlBPLibrary::SetOverridePhysicsAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 205 · function

```
FRigidBodyWithControlReference UPhysicsControlBPLibrary::SetOverridePhysicsAsset(const FRigidBodyWithControlReference & Node,UPhysicsAsset * PhysicsAsset)
```

AST · строки 205–216

```
208 Вызывает Node.CallAnimNodeFunction<FAnimNode_RigidBodyWithControl>( TEXT("SetOverridePhysicsAsset"), [PhysicsAsset](FAnimNode_RigidBodyWithControl& Node) { Node.SetOverridePhysicsAsset(PhysicsAsset); })
215 Возвращает Node
```

<a id="sym-82864"></a>

## UPhysicsControlBPLibrary::SetOverridePhysicsAsset::__anonb9db3e510302

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 211 · function

```
UPhysicsControlBPLibrary::SetOverridePhysicsAsset::__anonb9db3e510302(FAnimNode_RigidBodyWithControl& Node)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [PhysicsAsset]
212 Вызывает Node.SetOverridePhysicsAsset(PhysicsAsset)
```

<a id="sym-82865"></a>

## UPhysicsControlBPLibrary::GetControlNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 220 · function

```
TArray<FName> UPhysicsControlBPLibrary::GetControlNamesInSet(const FRigidBodyWithControlReference & RigidBodyWithControl,const FName SetName)
```

AST · строки 220–225

```
224 Возвращает GetNamesInSet<FPhysicsControl>(RigidBodyWithControl, SetName)
```

<a id="sym-82866"></a>

## UPhysicsControlBPLibrary::GetBodyModifierNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 229 · function

```
TArray<FName> UPhysicsControlBPLibrary::GetBodyModifierNamesInSet(const FRigidBodyWithControlReference & RigidBodyWithControl,const FName SetName)
```

AST · строки 229–234

```
233 Возвращает GetNamesInSet<FPhysicsBodyModifier>(RigidBodyWithControl, SetName)
```

<a id="sym-82867"></a>

## IsRigidParticle

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 240 · function

```
bool IsRigidParticle(const FPhysicsActorHandle Handle)
```

AST · строки 240–244

```
242 Возвращает Handle->GetParticle_LowLevel() != nullptr && Handle->GetParticle_LowLevel()->CastToRigidParticle() != nullptr
```

<a id="sym-82868"></a>

## ResolveCollisionPair

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 249 · function

```
bool ResolveCollisionPair(UPrimitiveComponent * FirstComponent,const FName FirstBoneName,UPrimitiveComponent * SecondComponent,const FName SecondBoneName,FPhysicsActorHandle & OutFirstHandle,FPhysicsActorHandle & OutSecondHandle)
```

AST · строки 249–295

```
254 Объявляет — FBodyInstance* const FirstBody = UE::PhysicsControl::GetBodyInstance(FirstComponent, FirstBoneName);
255 Объявляет — FBodyInstance* const SecondBody = UE::PhysicsControl::GetBodyInstance(SecondComponent, SecondBoneName);
256 Если (!FirstBody || !SecondBody)
258   Вызывает UE_LOGF(LogPhysicsControl, Warning, "CollisionBetweenBodies: could not resolve a body instance for one or both of (%ls / %ls)", *FirstBoneName.ToString(), *SecondBoneName.ToString())
261   Возвращает false
264 Записывает в OutFirstHandle значение FirstBody->GetPhysicsActor()
265 Записывает в OutSecondHandle значение SecondBody->GetPhysicsActor()
266 Если (!OutFirstHandle || !OutSecondHandle)
268   Вызывает UE_LOGF(LogPhysicsControl, Warning, "CollisionBetweenBodies: body instance(s) not initialised in the physics scene (%ls / %ls)", *FirstBoneName.ToString(), *SecondBoneName.ToString())
271   Возвращает false
274 Объявляет — Chaos::FPhysicsSolver* const SolverA = OutFirstHandle->GetSolver<Chaos::FPhysicsSolver>();
275 Объявляет — Chaos::FPhysicsSolver* const SolverB = OutSecondHandle->GetSolver<Chaos::FPhysicsSolver>();
276 Если (!SolverA || SolverA != SolverB)
278   Вызывает UE_LOGF(LogPhysicsControl, Warning, "CollisionBetweenBodies: bodies live in invalid/different physics solvers (%ls / %ls)", *FirstBoneName.ToString(), *SecondBoneName.ToString())
281   Возвращает false
286 Если (!IsRigidParticle(OutFirstHandle) || !IsRigidParticle(OutSecondHandle))
288   Вызывает UE_LOGF(LogPhysicsControl, Warning, "CollisionBetweenBodies: one or both bodies are static; pair-ignore not supported (%ls / %ls)", *FirstBoneName.ToString(), *SecondBoneName.ToString())
291   Возвращает false
294 Возвращает true
```

<a id="sym-82869"></a>

## UPhysicsControlBPLibrary::DisableCollisionBetweenBodies

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 298 · function

```
bool UPhysicsControlBPLibrary::DisableCollisionBetweenBodies(UPrimitiveComponent * FirstComponent,const FName FirstBoneName,UPrimitiveComponent * SecondComponent,const FName SecondBoneName)
```

AST · строки 298–331

```
302 Объявляет — FPhysicsActorHandle HandleA, HandleB;
303 Если (!ResolveCollisionPair(FirstComponent, FirstBoneName, SecondComponent, SecondBoneName, HandleA, HandleB))
305   Возвращает false
314 Объявляет — Chaos::FPhysicsSolver* const Solver = HandleA->GetSolver<Chaos::FPhysicsSolver>();
316 Вызывает Solver->EnqueueCommandImmediate([HandleA, HandleB]() { Chaos::FGeometryParticleHandle* const HA = HandleA->GetHandle_LowLevel(); Chaos::FGeometryParticleHandle* const HB = HandleB->GetHandle_LowLevel(); if (!HA || !HB) { return; } if (Chaos::FPhysicsSolver* const PhysicsThreadSolver = HandleA->GetSolver<Chaos::FPhysicsSolver>()) { PhysicsThreadSolver->GetEvolution()->GetBroadPhase().GetIgnoreCollisionManager(). AddIgnoreCollisions(HA, HB); } })
330 Возвращает true
```

<a id="sym-82870"></a>

## UPhysicsControlBPLibrary::DisableCollisionBetweenBodies::__anonb9db3e510402

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 317 · function

```
UPhysicsControlBPLibrary::DisableCollisionBetweenBodies::__anonb9db3e510402()
```

Лямбда AST · строки 317–329

```
316 Захват лямбды — [HandleA, HandleB]
318 Объявляет — Chaos::FGeometryParticleHandle* const HA = HandleA->GetHandle_LowLevel();
319 Объявляет — Chaos::FGeometryParticleHandle* const HB = HandleB->GetHandle_LowLevel();
320 Если (!HA || !HB)
322   Завершает вызов без значения
324 Если (Chaos::FPhysicsSolver* const PhysicsThreadSolver = HandleA->GetSolver<Chaos::FPhysicsSolver>())
326   Вызывает PhysicsThreadSolver->GetEvolution()->GetBroadPhase().GetIgnoreCollisionManager(). AddIgnoreCollisions(HA, HB)
```

<a id="sym-82871"></a>

## UPhysicsControlBPLibrary::EnableCollisionBetweenBodies

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 334 · function

```
bool UPhysicsControlBPLibrary::EnableCollisionBetweenBodies(UPrimitiveComponent * FirstComponent,const FName FirstBoneName,UPrimitiveComponent * SecondComponent,const FName SecondBoneName)
```

AST · строки 334–364

```
338 Объявляет — FPhysicsActorHandle HandleA, HandleB;
339 Если (!ResolveCollisionPair(FirstComponent, FirstBoneName, SecondComponent, SecondBoneName, HandleA, HandleB))
341   Возвращает false
347 Объявляет — Chaos::FPhysicsSolver* const Solver = HandleA->GetSolver<Chaos::FPhysicsSolver>();
349 Вызывает Solver->EnqueueCommandImmediate([HandleA, HandleB]() { Chaos::FGeometryParticleHandle* const HA = HandleA->GetHandle_LowLevel(); Chaos::FGeometryParticleHandle* const HB = HandleB->GetHandle_LowLevel(); if (!HA || !HB) { return; } if (Chaos::FPhysicsSolver* const PhysicsThreadSolver = HandleA->GetSolver<Chaos::FPhysicsSolver>()) { PhysicsThreadSolver->GetEvolution()->GetBroadPhase().GetIgnoreCollisionManager(). RemoveIgnoreCollisions(HA, HB); } })
363 Возвращает true
```

<a id="sym-82872"></a>

## UPhysicsControlBPLibrary::EnableCollisionBetweenBodies::__anonb9db3e510502

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 350 · function

```
UPhysicsControlBPLibrary::EnableCollisionBetweenBodies::__anonb9db3e510502()
```

Лямбда AST · строки 350–362

```
349 Захват лямбды — [HandleA, HandleB]
351 Объявляет — Chaos::FGeometryParticleHandle* const HA = HandleA->GetHandle_LowLevel();
352 Объявляет — Chaos::FGeometryParticleHandle* const HB = HandleB->GetHandle_LowLevel();
353 Если (!HA || !HB)
355   Завершает вызов без значения
357 Если (Chaos::FPhysicsSolver* const PhysicsThreadSolver = HandleA->GetSolver<Chaos::FPhysicsSolver>())
359   Вызывает PhysicsThreadSolver->GetEvolution()->GetBroadPhase().GetIgnoreCollisionManager(). RemoveIgnoreCollisions(HA, HB)
```

<a id="sym-82873"></a>

## UPhysicsControlBPLibrary::DisableCollisionBetweenBodyArrays

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 367 · function

```
bool UPhysicsControlBPLibrary::DisableCollisionBetweenBodyArrays(UPrimitiveComponent * FirstComponent,const TArray<FName> & FirstBoneNames,UPrimitiveComponent * SecondComponent,const TArray<FName> & SecondBoneNames)
```

AST · строки 367–429

```
374 Объявляет — const FName UnnamedFallback = NAME_None;
375 Объявляет — const TArrayView<const FName> FirstNames = FirstBoneNames.IsEmpty() ? MakeArrayView(&UnnamedFallback, 1) : MakeArrayView(FirstBoneNames);
377 Объявляет — const TArrayView<const FName> SecondNames = SecondBoneNames.IsEmpty() ? MakeArrayView(&UnnamedFallback, 1) : MakeArrayView(SecondBoneNames);
380 Объявляет — bool bAllOk = true;
381 Объявляет — TArray<TPair<FPhysicsActorHandle, FPhysicsActorHandle>> Pairs;
382 Вызывает Pairs.Reserve(FirstNames.Num() * SecondNames.Num())
383 Перебор — for (const FName& FirstBoneName : FirstNames)
385   Перебор — for (const FName& SecondBoneName : SecondNames)
387     Объявляет — FPhysicsActorHandle HandleA, HandleB;
388     Если (!ResolveCollisionPair(FirstComponent, FirstBoneName, SecondComponent, SecondBoneName, HandleA, HandleB))
390       Записывает в bAllOk значение false
391       Переходит к следующей итерации — continue;
394     Если (HandleA == HandleB)
396       Переходит к следующей итерации — continue;
398     Вызывает Pairs.Emplace(HandleA, HandleB)
401 Если (Pairs.IsEmpty())
403   Возвращает bAllOk
409 Объявляет — Chaos::FPhysicsSolver* const Solver = Pairs[0].Key->GetSolver<Chaos::FPhysicsSolver>();
411 Вызывает Solver->EnqueueCommandImmediate([Pairs = MoveTemp(Pairs)]() { for (const TPair<FPhysicsActorHandle, FPhysicsActorHandle>& Pair : Pairs) { Chaos::FGeometryParticleHandle* const HA = Pair.Key->GetHandle_LowLevel(); Chaos::FGeometryParticleHandle* const HB = Pair.Value->GetHandle_LowLevel(); if (!HA || !HB) { continue; } if (Chaos::FPhysicsSolver* const PhysicsThreadSolver = Pair.Key->GetSolver<Chaos::FPhysicsSolver>()) { PhysicsThreadSolver->GetEvolution()->GetBroadPhase().GetIgnoreCollisionManager(). AddIgnoreCollisions(HA, HB); } } })
428 Возвращает bAllOk
```

<a id="sym-82874"></a>

## UPhysicsControlBPLibrary::DisableCollisionBetweenBodyArrays::__anonb9db3e510602

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 412 · function

```
UPhysicsControlBPLibrary::DisableCollisionBetweenBodyArrays::__anonb9db3e510602()
```

Лямбда AST · строки 412–427

```
411 Захват лямбды — [Pairs = MoveTemp(Pairs)]
413 Перебор — for (const TPair<FPhysicsActorHandle, FPhysicsActorHandle>& Pair : Pairs)
415   Объявляет — Chaos::FGeometryParticleHandle* const HA = Pair.Key->GetHandle_LowLevel();
416   Объявляет — Chaos::FGeometryParticleHandle* const HB = Pair.Value->GetHandle_LowLevel();
417   Если (!HA || !HB)
419     Переходит к следующей итерации — continue;
421   Если (Chaos::FPhysicsSolver* const PhysicsThreadSolver = Pair.Key->GetSolver<Chaos::FPhysicsSolver>())
423     Вызывает PhysicsThreadSolver->GetEvolution()->GetBroadPhase().GetIgnoreCollisionManager(). AddIgnoreCollisions(HA, HB)
```

<a id="sym-82875"></a>

## UPhysicsControlBPLibrary::EnableCollisionBetweenBodyArrays

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 432 · function

```
bool UPhysicsControlBPLibrary::EnableCollisionBetweenBodyArrays(UPrimitiveComponent * FirstComponent,const TArray<FName> & FirstBoneNames,UPrimitiveComponent * SecondComponent,const TArray<FName> & SecondBoneNames)
```

AST · строки 432–491

```
439 Объявляет — const FName UnnamedFallback = NAME_None;
440 Объявляет — const TArrayView<const FName> FirstNames = FirstBoneNames.IsEmpty() ? MakeArrayView(&UnnamedFallback, 1) : MakeArrayView(FirstBoneNames);
442 Объявляет — const TArrayView<const FName> SecondNames = SecondBoneNames.IsEmpty() ? MakeArrayView(&UnnamedFallback, 1) : MakeArrayView(SecondBoneNames);
445 Объявляет — bool bAllOk = true;
446 Объявляет — TArray<TPair<FPhysicsActorHandle, FPhysicsActorHandle>> Pairs;
447 Вызывает Pairs.Reserve(FirstNames.Num() * SecondNames.Num())
448 Перебор — for (const FName& FirstBoneName : FirstNames)
450   Перебор — for (const FName& SecondBoneName : SecondNames)
452     Объявляет — FPhysicsActorHandle HandleA, HandleB;
453     Если (!ResolveCollisionPair(FirstComponent, FirstBoneName, SecondComponent, SecondBoneName, HandleA, HandleB))
455       Записывает в bAllOk значение false
456       Переходит к следующей итерации — continue;
458     Если (HandleA == HandleB)
460       Переходит к следующей итерации — continue;
462     Вызывает Pairs.Emplace(HandleA, HandleB)
465 Если (Pairs.IsEmpty())
467   Возвращает bAllOk
471 Объявляет — Chaos::FPhysicsSolver* const Solver = Pairs[0].Key->GetSolver<Chaos::FPhysicsSolver>();
473 Вызывает Solver->EnqueueCommandImmediate([Pairs = MoveTemp(Pairs)]() { for (const TPair<FPhysicsActorHandle, FPhysicsActorHandle>& Pair : Pairs) { Chaos::FGeometryParticleHandle* const HA = Pair.Key->GetHandle_LowLevel(); Chaos::FGeometryParticleHandle* const HB = Pair.Value->GetHandle_LowLevel(); if (!HA || !HB) { continue; } if (Chaos::FPhysicsSolver* const PhysicsThreadSolver = Pair.Key->GetSolver<Chaos::FPhysicsSolver>()) { PhysicsThreadSolver->GetEvolution()->GetBroadPhase().GetIgnoreCollisionManager(). RemoveIgnoreCollisions(HA, HB); } } })
490 Возвращает bAllOk
```

<a id="sym-82876"></a>

## UPhysicsControlBPLibrary::EnableCollisionBetweenBodyArrays::__anonb9db3e510702

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlBPLibrary.cpp, строка 474 · function

```
UPhysicsControlBPLibrary::EnableCollisionBetweenBodyArrays::__anonb9db3e510702()
```

Лямбда AST · строки 474–489

```
473 Захват лямбды — [Pairs = MoveTemp(Pairs)]
475 Перебор — for (const TPair<FPhysicsActorHandle, FPhysicsActorHandle>& Pair : Pairs)
477   Объявляет — Chaos::FGeometryParticleHandle* const HA = Pair.Key->GetHandle_LowLevel();
478   Объявляет — Chaos::FGeometryParticleHandle* const HB = Pair.Value->GetHandle_LowLevel();
479   Если (!HA || !HB)
481     Переходит к следующей итерации — continue;
483   Если (Chaos::FPhysicsSolver* const PhysicsThreadSolver = Pair.Key->GetSolver<Chaos::FPhysicsSolver>())
485     Вызывает PhysicsThreadSolver->GetEvolution()->GetBroadPhase().GetIgnoreCollisionManager(). RemoveIgnoreCollisions(HA, HB)
```

<a id="sym-82877"></a>

## GetControlTypeName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 39 · function

```
FName GetControlTypeName(EPhysicsControlType ControlType)
```

AST · строки 39–50

```
41 Выбор ветви — switch (ControlType)
43   Ветка EPhysicsControlType::ParentSpace
44     Возвращает "ParentSpace"
45   Ветка EPhysicsControlType::WorldSpace
46     Возвращает "WorldSpace"
47   Ветка default
48     Возвращает "None"
```

<a id="sym-82878"></a>

## FDisableNameWarnings::FDisableNameWarnings

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 57 · function

```
FDisableNameWarnings::FDisableNameWarnings(bool & bOriginal)
```

AST · строки 57–61

```
58 Инициализирует — : bSaved(bOriginal), bWarnAboutInvalidNames(bOriginal)
60 Записывает в bOriginal значение false
```

<a id="sym-82879"></a>

## FDisableNameWarnings::~FDisableNameWarnings

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 62 · function

```
FDisableNameWarnings::~FDisableNameWarnings()
```

Выполняет присваивание bWarnAboutInvalidNames из bSaved. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в bWarnAboutInvalidNames значение bSaved
```

<a id="sym-82880"></a>

## UPhysicsControlComponent::UPhysicsControlComponent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 71 · function

```
UPhysicsControlComponent::UPhysicsControlComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 71–83

```
72 Инициализирует — : Super(ObjectInitializer)
75 Записывает в bWantsInitializeComponent значение true
76 Записывает в PrimaryComponentTick.bCanEverTick значение true
77 Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение true
78 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
80 Ветка препроцессора — #if WITH_EDITORONLY_DATA
81   Записывает в bVisualizeComponent значение true
```

<a id="sym-82881"></a>

## UPhysicsControlComponent::InitializeComponent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 86 · function

```
void UPhysicsControlComponent::InitializeComponent()
```

AST · строки 86–90

```
88 Вызывает Super::InitializeComponent()
89 Вызывает ResetControls(false)
```

<a id="sym-82882"></a>

## UPhysicsControlComponent::BeginDestroy

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 93 · function

```
void UPhysicsControlComponent::BeginDestroy()
```

AST · строки 93–97

```
95 Вызывает DestroyPhysicsState()
96 Вызывает Super::BeginDestroy()
```

<a id="sym-82883"></a>

## UPhysicsControlComponent::UpdateTargetCaches

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 100 · function

```
void UPhysicsControlComponent::UpdateTargetCaches(float DeltaTime)
```

AST · строки 100–107

```
102 Вызывает SCOPE_CYCLE_COUNTER(STAT_PhysicsControl_UpdateTargetCaches)
103 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPhysicsControlComponent::UpdateTargetCaches)
106 Вызывает UpdateCachedSkeletalBoneData(DeltaTime)
```

<a id="sym-82884"></a>

## UPhysicsControlComponent::UpdateControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 110 · function

```
void UPhysicsControlComponent::UpdateControls(float DeltaTime)
```

AST · строки 110–167

```
112 Вызывает SCOPE_CYCLE_COUNTER(STAT_PhysicsControl_UpdateControls)
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPhysicsControlComponent::UpdateControls)
115 Вызывает ControlRecords.Compact()
116 Вызывает BodyModifierRecords.Compact()
118 Перебор — for (TPair<FName, FPhysicsControlRecord>& RecordPair : ControlRecords)
121   Объявляет — FName ControlName = RecordPair.Key;
122   Объявляет — FPhysicsControlRecord& Record = RecordPair.Value;
123   Если (!Record.ConstraintInstance)
125     Вызывает Record.InitConstraint(this, ControlName, bWarnAboutInvalidNames)
127   Иначе
127     Если (bAttemptToRecreateDisabledControls && !Record.ConstraintInstance->GetPhysicsScene())
131       Вызывает Record.InitConstraint(this, ControlName, false)
136   Объявляет — FConstraintInstance* PhysicsAssetConstraintInstance = nullptr;
137   Объявляет — const FConstraintInstance* DefaultConstraintInstance = nullptr;
138   Если (Record.PhysicsControl.ControlData.bUseSkeletalAnimation)
140     Если (USkeletalMeshComponent* ChildSKM = Cast<USkeletalMeshComponent>(Record.ChildComponent.Get()))
143       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PhysicsControl_RefreshJointConstraint)
144       Объявляет — UPhysicsAsset* PhysAsset = ChildSKM->GetPhysicsAsset();
145       Если (PhysAsset && Record.RefreshJointConstraintIndex(ChildSKM, PhysAsset))
147         Записывает в PhysicsAssetConstraintInstance значение ChildSKM->GetConstraintInstanceByIndex( Record.JointConstraintIndex)
149         Если (PhysicsAssetConstraintInstance)
151           Записывает в DefaultConstraintInstance значение &PhysAsset->ConstraintSetup[ Record.JointConstraintIndex]->DefaultInstance
158   Вызывает ApplyControl(Record, PhysicsAssetConstraintInstance, DefaultConstraintInstance)
162 Перебор — for (TPair<FName, FPhysicsBodyModifierRecord>& BodyModifierPair : BodyModifierRecords)
164   Объявляет — FPhysicsBodyModifierRecord& BodyModifier = BodyModifierPair.Value;
165   Вызывает ApplyBodyModifier(BodyModifier)
```

<a id="sym-82885"></a>

## UPhysicsControlComponent::TickComponent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 170 · function

```
void UPhysicsControlComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 170–188

```
175 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
180 Если (TickType != LEVELTICK_All)
182   Завершает вызов без значения
185 Вызывает UpdateTargetCaches(DeltaTime)
187 Вызывает UpdateControls(DeltaTime)
```

<a id="sym-82886"></a>

## UPhysicsControlComponent::GetLimbBonesFromSkeletalMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 191 · function

```
TMap<FName,FPhysicsControlLimbBones> UPhysicsControlComponent::GetLimbBonesFromSkeletalMesh(USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FPhysicsControlLimbSetupData> & LimbSetupDatas) const
```

AST · строки 191–214

```
195 Объявляет — TMap<FName, FPhysicsControlLimbBones> Result;
197 Объявляет — UPhysicsAsset* PhysicsAsset = SkeletalMeshComponent ? SkeletalMeshComponent->GetPhysicsAsset() : nullptr;
198 Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent ? SkeletalMeshComponent->GetSkeletalMeshAsset() : nullptr;
199 Если (!PhysicsAsset || !SkeletalMesh)
201   Вызывает UE_LOGF(LogPhysicsControl, Warning, "No physics asset or skeletal mesh in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
203   Возвращает Result
206 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
207 Записывает в Result значение UE::PhysicsControl::GetLimbBones(LimbSetupDatas, RefSkeleton, PhysicsAsset)
208 Перебор — for (TPair<FName, FPhysicsControlLimbBones>& Pair : Result)
210   Записывает в Pair.Value.SkeletalMeshComponent значение SkeletalMeshComponent
213 Возвращает Result
```

<a id="sym-82887"></a>

## UPhysicsControlComponent::CreateControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 218 · function

```
FName UPhysicsControlComponent::CreateControl(UPrimitiveComponent * ParentComponent,const FName ParentBoneName,UPrimitiveComponent * ChildComponent,const FName ChildBoneName,const FPhysicsControlData ControlData,const FPhysicsControlTarget ControlTarget,const FName Set,const FString NamePrefix)
```

AST · строки 218–236

```
228 Объявляет — const FName Name = UE::PhysicsControl::GetUniqueControlName( ParentComponent, ParentBoneName, ChildComponent, ChildBoneName, ControlRecords, NamePrefix);
230 Если (CreateNamedControl( Name, ParentComponent, ParentBoneName, ChildComponent, ChildBoneName, ControlData, ControlTarget, Set))
233   Возвращает Name
235 Возвращает FName()
```

<a id="sym-82888"></a>

## UPhysicsControlComponent::CreateNamedControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 240 · function

```
bool UPhysicsControlComponent::CreateNamedControl(const FName Name,UPrimitiveComponent * ParentComponent,const FName ParentBoneName,UPrimitiveComponent * ChildComponent,const FName ChildBoneName,const FPhysicsControlData ControlData,const FPhysicsControlTarget ControlTarget,const FName Set)
```

AST · строки 240–284

```
250 Если (FindControlRecord(Name))
252   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Unable to make a Control as one with the desired name %ls already exists in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
255   Возвращает false
258 Если (!ChildComponent)
260   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Unable to make a Control as the child mesh component has not been set in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
263   Возвращает false
266 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(ParentComponent))
268   Вызывает AddSkeletalMeshReferenceForCaching(SkeletalMeshComponent)
270 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(ChildComponent))
272   Вызывает AddSkeletalMeshReferenceForCaching(SkeletalMeshComponent)
275 Объявляет — FPhysicsControlRecord& NewRecord = ControlRecords.Add( Name, FPhysicsControlRecord( FPhysicsControl(ParentBoneName, ChildBoneName, ControlData), ControlTarget, ParentComponent, ChildComponent));
279 Вызывает NewRecord.ResetControlPoint()
281 Вызывает NameRecords.AddControl(Name, Set)
283 Возвращает true
```

<a id="sym-82889"></a>

## UPhysicsControlComponent::CreateControlsFromSkeletalMeshBelow

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 288 · function

```
TArray<FName> UPhysicsControlComponent::CreateControlsFromSkeletalMeshBelow(USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName,const bool bIncludeSelf,const EPhysicsControlType ControlType,const FPhysicsControlData ControlData,const FName Set)
```

AST · строки 288–348

```
296 Объявляет — TArray<FName> Result;
297 Объявляет — UPhysicsAsset* PhysicsAsset = SkeletalMeshComponent ? SkeletalMeshComponent->GetPhysicsAsset() : nullptr;
298 Если (!PhysicsAsset)
300   Вызывает UE_LOGF(LogPhysicsControl, Warning, "No physics asset in skeletal mesh in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
302   Возвращает Result
305 Объявляет — UPrimitiveComponent* ParentComponent = (ControlType == EPhysicsControlType::ParentSpace) ? SkeletalMeshComponent : nullptr;
308 Вызывает SkeletalMeshComponent->ForEachBodyBelow( BoneName, bIncludeSelf, /*bSkipCustomType=*/false, [ this, PhysicsAsset, ParentComponent, SkeletalMeshComponent, ControlType, &ControlData, Set, &Result ](const FBodyInstance* BI) { if (USkeletalBodySetup* BodySetup = Cast<USkeletalBodySetup>(BI->BodySetup.Get())) { const FName ChildBoneName = PhysicsAsset->SkeletalBodySetups[BI->InstanceBodyIndex]->BoneName; FName ParentBoneName; if (ParentComponent) { ParentBoneName = UE::PhysicsControl::GetPhysicalParentBone( SkeletalMeshComponent, ChildBoneName); if (ParentBoneName.IsNone()) { return; } } const FName ControlName = CreateControl( ParentComponent, ParentBoneName, SkeletalMeshComponent, ChildBoneName, ControlData, FPhysicsControlTarget(), FName(GetControlTypeName(ControlType).ToString().Append("_").Append(Set.ToString()))); if (!ControlName.IsNone()) { Result.Add(ControlName); NameRecords.AddControl(ControlName, GetControlTypeName(ControlType)); } else { UE_LOGF(LogPhysicsControl, Warning, "Failed to make control for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown")); } } })
347 Возвращает Result
```

<a id="sym-82890"></a>

## UPhysicsControlComponent::CreateControlsFromSkeletalMeshBelow::__anona7742b5d0102

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 314 · function

```
UPhysicsControlComponent::CreateControlsFromSkeletalMeshBelow::__anona7742b5d0102(const FBodyInstance* BI)
```

Лямбда AST · строки 314–345

```
310 Захват лямбды — [ this, PhysicsAsset, ParentComponent, SkeletalMeshComponent, ControlType, &ControlData, Set, &Result ]
315 Если (USkeletalBodySetup* BodySetup = Cast<USkeletalBodySetup>(BI->BodySetup.Get()))
317   Объявляет — const FName ChildBoneName = PhysicsAsset->SkeletalBodySetups[BI->InstanceBodyIndex]->BoneName;
319   Объявляет — FName ParentBoneName;
320   Если (ParentComponent)
322     Записывает в ParentBoneName значение UE::PhysicsControl::GetPhysicalParentBone( SkeletalMeshComponent, ChildBoneName)
324     Если (ParentBoneName.IsNone())
326       Завершает вызов без значения
329   Объявляет — const FName ControlName = CreateControl( ParentComponent, ParentBoneName, SkeletalMeshComponent, ChildBoneName, ControlData, FPhysicsControlTarget(), FName(GetControlTypeName(ControlType).ToString().Append("_").Append(Set.ToString())));
333   Если (!ControlName.IsNone())
335     Вызывает Result.Add(ControlName)
336     Вызывает NameRecords.AddControl(ControlName, GetControlTypeName(ControlType))
338   Иначе
340     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to make control for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
```

<a id="sym-82891"></a>

## UPhysicsControlComponent::CreateControlsFromSkeletalMeshAndConstraintProfileBelow

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 352 · function

```
TArray<FName> UPhysicsControlComponent::CreateControlsFromSkeletalMeshAndConstraintProfileBelow(USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName,const bool bIncludeSelf,const FName ConstraintProfile,const FName Set,const bool bEnabled)
```

AST · строки 352–426

```
360 Объявляет — TArray<FName> Result;
361 Объявляет — UPhysicsAsset* PhysicsAsset = SkeletalMeshComponent ? SkeletalMeshComponent->GetPhysicsAsset() : nullptr;
362 Если (!PhysicsAsset)
364   Вызывает UE_LOGF(LogPhysicsControl, Warning, "No physics asset in skeletal mesh in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
366   Возвращает Result
369 Вызывает SkeletalMeshComponent->ForEachBodyBelow( BoneName, bIncludeSelf, /*bSkipCustomType=*/false, [ this, PhysicsAsset, SkeletalMeshComponent, ConstraintProfile, Set, &Result, bEnabled ](const FBodyInstance* BI) { if (USkeletalBodySetup* BodySetup = Cast<USkeletalBodySetup>(BI->BodySetup.Get())) { const FName ChildBoneName = PhysicsAsset->SkeletalBodySetups[BI->InstanceBodyIndex]->BoneName; FName ParentBoneName; ParentBoneName = UE::PhysicsControl::GetPhysicalParentBone( SkeletalMeshComponent, ChildBoneName); if (ParentBoneName.IsNone()) { return; } FPhysicsControlData ControlData; // This is to match the skeletal mesh component velocity drive, which does not use the // target animation velocity. ControlData.AngularTargetVelocityMultiplier = 0; ControlData.LinearTargetVelocityMultiplier = 0; FConstraintProfileProperties ProfileProperties; if (!SkeletalMeshComponent->GetConstraintProfilePropertiesOrDefault( ProfileProperties, ChildBoneName, ConstraintProfile)) { UE_LOGF(LogPhysicsControl, Warning, "Failed get constraint profile for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown")); return; } UE::PhysicsControl::ConvertConstraintProfileToControlData(ControlData, ProfileProperties); ControlData.bEnabled = bEnabled; const FName ControlName = CreateControl( SkeletalMeshComponent, ParentBoneName, SkeletalMeshComponent, ChildBoneName, ControlData, FPhysicsControlTarget(), FName(GetControlTypeName(EPhysicsControlType::ParentSpace).ToString().Append("_").Append(Set.ToString()))); if (!ControlName.IsNone()) { Result.Add(ControlName); NameRecords.AddControl( ControlName, GetControlTypeName(EPhysicsControlType::ParentSpace)); } else { UE_LOGF(LogPhysicsControl, Warning, "Failed to make control for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown")); } } })
425 Возвращает Result
```

<a id="sym-82892"></a>

## UPhysicsControlComponent::CreateControlsFromSkeletalMeshAndConstraintProfileBelow::__anona7742b5d0202

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 375 · function

```
UPhysicsControlComponent::CreateControlsFromSkeletalMeshAndConstraintProfileBelow::__anona7742b5d0202(const FBodyInstance* BI)
```

Лямбда AST · строки 375–423

```
371 Захват лямбды — [ this, PhysicsAsset, SkeletalMeshComponent, ConstraintProfile, Set, &Result, bEnabled ]
376 Если (USkeletalBodySetup* BodySetup = Cast<USkeletalBodySetup>(BI->BodySetup.Get()))
378   Объявляет — const FName ChildBoneName = PhysicsAsset->SkeletalBodySetups[BI->InstanceBodyIndex]->BoneName;
380   Объявляет — FName ParentBoneName;
381   Записывает в ParentBoneName значение UE::PhysicsControl::GetPhysicalParentBone( SkeletalMeshComponent, ChildBoneName)
383   Если (ParentBoneName.IsNone())
385     Завершает вызов без значения
388   Объявляет — FPhysicsControlData ControlData;
391   Записывает в ControlData.AngularTargetVelocityMultiplier значение 0
392   Записывает в ControlData.LinearTargetVelocityMultiplier значение 0
393   Объявляет — FConstraintProfileProperties ProfileProperties;
394   Если (!SkeletalMeshComponent->GetConstraintProfilePropertiesOrDefault( ProfileProperties, ChildBoneName, ConstraintProfile))
397     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed get constraint profile for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
400     Завершает вызов без значения
403   Вызывает UE::PhysicsControl::ConvertConstraintProfileToControlData(ControlData, ProfileProperties)
404   Записывает в ControlData.bEnabled значение bEnabled
406   Объявляет — const FName ControlName = CreateControl( SkeletalMeshComponent, ParentBoneName, SkeletalMeshComponent, ChildBoneName, ControlData, FPhysicsControlTarget(), FName(GetControlTypeName(EPhysicsControlType::ParentSpace).ToString().Append("_").Append(Set.ToString())));
410   Если (!ControlName.IsNone())
412     Вызывает Result.Add(ControlName)
413     Вызывает NameRecords.AddControl( ControlName, GetControlTypeName(EPhysicsControlType::ParentSpace))
416   Иначе
418     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to make control for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
```

<a id="sym-82893"></a>

## UPhysicsControlComponent::CreateControlsFromSkeletalMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 430 · function

```
TArray<FName> UPhysicsControlComponent::CreateControlsFromSkeletalMesh(USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FName> & BoneNames,const EPhysicsControlType ControlType,const FPhysicsControlData ControlData,const FName Set)
```

AST · строки 430–478

```
437 Объявляет — TArray<FName> Result;
438 Объявляет — UPhysicsAsset* PhysicsAsset = SkeletalMeshComponent ? SkeletalMeshComponent->GetPhysicsAsset() : nullptr;
439 Если (!PhysicsAsset)
441   Вызывает UE_LOGF(LogPhysicsControl, Warning, "No physics asset in skeletal mesh in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
443   Возвращает Result
446 Объявляет — UPrimitiveComponent* ParentComponent = (ControlType == EPhysicsControlType::ParentSpace) ? SkeletalMeshComponent : nullptr;
449 Перебор — for (FName ChildBoneName : BoneNames)
451   Объявляет — FName ParentBoneName;
452   Если (ParentComponent)
454     Записывает в ParentBoneName значение UE::PhysicsControl::GetPhysicalParentBone( SkeletalMeshComponent, ChildBoneName)
456     Если (ParentBoneName.IsNone())
458       Переходит к следующей итерации — continue;
461   Объявляет — const FName ControlName = CreateControl( ParentComponent, ParentBoneName, SkeletalMeshComponent, ChildBoneName, ControlData, FPhysicsControlTarget(), FName(GetControlTypeName(ControlType).ToString().Append("_").Append(Set.ToString())));
465   Если (!ControlName.IsNone())
467     Вызывает Result.Add(ControlName)
468     Вызывает NameRecords.AddControl(ControlName, GetControlTypeName(ControlType))
470   Иначе
472     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to make control for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
477 Возвращает Result
```

<a id="sym-82894"></a>

## UPhysicsControlComponent::CreateControlsFromSkeletalMeshAndConstraintProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 482 · function

```
TArray<FName> UPhysicsControlComponent::CreateControlsFromSkeletalMeshAndConstraintProfile(USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FName> & BoneNames,const FName ConstraintProfile,const FName Set,const bool bEnabled)
```

AST · строки 482–542

```
489 Объявляет — TArray<FName> Result;
490 Объявляет — UPhysicsAsset* PhysicsAsset = SkeletalMeshComponent ? SkeletalMeshComponent->GetPhysicsAsset() : nullptr;
491 Если (!PhysicsAsset)
493   Вызывает UE_LOGF(LogPhysicsControl, Warning, "No physics asset in skeletal mesh in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
495   Возвращает Result
498 Перебор — for (FName ChildBoneName : BoneNames)
500   Объявляет — const FName ParentBoneName = UE::PhysicsControl::GetPhysicalParentBone(SkeletalMeshComponent, ChildBoneName);
502   Если (ParentBoneName.IsNone())
504     Переходит к следующей итерации — continue;
507   Объявляет — FPhysicsControlData ControlData;
510   Записывает в ControlData.AngularTargetVelocityMultiplier значение 0
511   Записывает в ControlData.LinearTargetVelocityMultiplier значение 0
512   Объявляет — FConstraintProfileProperties ProfileProperties;
513   Если (!SkeletalMeshComponent->GetConstraintProfilePropertiesOrDefault( ProfileProperties, ChildBoneName, ConstraintProfile))
516     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed get constraint profile for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
519     Переходит к следующей итерации — continue;
522   Вызывает UE::PhysicsControl::ConvertConstraintProfileToControlData(ControlData, ProfileProperties)
523   Записывает в ControlData.bEnabled значение bEnabled
525   Объявляет — const FName ControlName = CreateControl( SkeletalMeshComponent, ParentBoneName, SkeletalMeshComponent, ChildBoneName, ControlData, FPhysicsControlTarget(), FName(GetControlTypeName(EPhysicsControlType::ParentSpace).ToString().Append("_").Append(Set.ToString())));
529   Если (!ControlName.IsNone())
531     Вызывает Result.Add(ControlName)
532     Вызывает NameRecords.AddControl(ControlName, GetControlTypeName(EPhysicsControlType::ParentSpace))
534   Иначе
536     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to make control for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
541 Возвращает Result
```

<a id="sym-82895"></a>

## UPhysicsControlComponent::CreateControlsFromLimbBones

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 546 · function

```
TMap<FName,FPhysicsControlNames> UPhysicsControlComponent::CreateControlsFromLimbBones(FPhysicsControlNames & AllControls,const TMap<FName,FPhysicsControlLimbBones> & LimbBones,const EPhysicsControlType ControlType,const FPhysicsControlData ControlData,UPrimitiveComponent * WorldComponent,FName WorldBoneName,FString NamePrefix)
```

AST · строки 546–636

```
555 Объявляет — TMap<FName, FPhysicsControlNames> Result;
556 Вызывает Result.Reserve(LimbBones.Num())
558 Перебор — for (const TPair<FName, FPhysicsControlLimbBones>& LimbBoneEntry : LimbBones)
560   Объявляет — const FName LimbName = LimbBoneEntry.Key;
561   Объявляет — const FPhysicsControlLimbBones& BonesInLimb = LimbBoneEntry.Value;
563   Если (!BonesInLimb.SkeletalMeshComponent.IsValid())
565     Вызывает UE_LOGF(LogPhysicsControl, Warning, "No Skeletal mesh in limb %ls", *LimbName.ToString())
566     Переходит к следующей итерации — continue;
569   Если ((ControlType == EPhysicsControlType::WorldSpace && !BonesInLimb.bCreateWorldSpaceControls) || (ControlType == EPhysicsControlType::ParentSpace && !BonesInLimb.bCreateParentSpaceControls))
572     Переходит к следующей итерации — continue;
575   Объявляет — USkeletalMeshComponent* ParentSkeletalMeshComponent = (ControlType == EPhysicsControlType::ParentSpace) ? BonesInLimb.SkeletalMeshComponent.Get() : nullptr;
578   Объявляет — const int32 NumBonesInLimb = BonesInLimb.BoneNames.Num();
580   Объявляет — FPhysicsControlNames& LimbResult = Result.Add(LimbName);
581   Вызывает LimbResult.Names.Reserve(NumBonesInLimb)
582   Вызывает AllControls.Names.Reserve(AllControls.Names.Num() + NumBonesInLimb)
584   Объявляет — FString SetName = NamePrefix + GetControlTypeName(ControlType).ToString().Append("_").Append(LimbName.ToString());
587   Цикл — for (int32 BoneIndex = 0 ; BoneIndex != NumBonesInLimb ; ++BoneIndex)
590     Если (BoneIndex == 0 && BonesInLimb.bFirstBoneIsAdditional && ControlType == EPhysicsControlType::ParentSpace)
592       Переходит к следующей итерации — continue;
595     Объявляет — FName ChildBoneName = BonesInLimb.BoneNames[BoneIndex];
597     Объявляет — FName ParentBoneName;
598     Если (ParentSkeletalMeshComponent)
600       Записывает в ParentBoneName значение UE::PhysicsControl::GetPhysicalParentBone( ParentSkeletalMeshComponent, ChildBoneName)
602       Если (ParentBoneName.IsNone())
604         Переходит к следующей итерации — continue;
608     Объявляет — UPrimitiveComponent* ParentComponent = ParentSkeletalMeshComponent;
609     Если (!ParentComponent && WorldComponent)
611       Записывает в ParentComponent значение WorldComponent
612       Записывает в ParentBoneName значение WorldBoneName
617     Объявляет — const FName ControlName = CreateControl( ParentComponent, ParentBoneName, BonesInLimb.SkeletalMeshComponent.Get(), ChildBoneName, ControlData, FPhysicsControlTarget(), FName(SetName));
621     Если (!ControlName.IsNone())
623       Вызывает LimbResult.Names.Add(ControlName)
624       Вызывает AllControls.Names.Add(ControlName)
625       Вызывает NameRecords.AddControl(ControlName, { LimbName, GetControlTypeName(ControlType) }, false)
627     Иначе
629       Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to make control for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
635 Возвращает Result
```

<a id="sym-82896"></a>

## UPhysicsControlComponent::CreateControlsFromLimbBonesAndConstraintProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 639 · function

```
TMap<FName,FPhysicsControlNames> UPhysicsControlComponent::CreateControlsFromLimbBonesAndConstraintProfile(FPhysicsControlNames & AllControls,const TMap<FName,FPhysicsControlLimbBones> & LimbBones,const FName ConstraintProfile,const bool bEnabled)
```

AST · строки 639–729

```
645 Объявляет — TMap<FName, FPhysicsControlNames> Result;
646 Вызывает Result.Reserve(LimbBones.Num())
647 Перебор — for (const TPair< FName, FPhysicsControlLimbBones>& LimbBoneEntry : LimbBones)
649   Объявляет — const FName LimbName = LimbBoneEntry.Key;
650   Объявляет — const FPhysicsControlLimbBones& BonesInLimb = LimbBoneEntry.Value;
652   Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = BonesInLimb.SkeletalMeshComponent.Get();
653   Если (!SkeletalMeshComponent)
655     Вызывает UE_LOGF(LogPhysicsControl, Warning, "No Skeletal mesh in limb %ls in %ls", *LimbName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
657     Переходит к следующей итерации — continue;
659   Объявляет — UPhysicsAsset* PhysicsAsset = SkeletalMeshComponent ? SkeletalMeshComponent->GetPhysicsAsset() : nullptr;
660   Если (!PhysicsAsset)
662     Вызывает UE_LOGF(LogPhysicsControl, Warning, "No physics asset in skeletal mesh in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
664     Возвращает Result
667   Объявляет — const int32 NumBonesInLimb = BonesInLimb.BoneNames.Num();
669   Объявляет — FPhysicsControlNames& LimbResult = Result.Add(LimbName);
670   Вызывает LimbResult.Names.Reserve(NumBonesInLimb)
671   Вызывает AllControls.Names.Reserve(AllControls.Names.Num() + NumBonesInLimb)
673   Цикл — for (int32 BoneIndex = 0; BoneIndex != NumBonesInLimb; ++BoneIndex)
676     Если (BoneIndex == 0 && BonesInLimb.bFirstBoneIsAdditional)
678       Переходит к следующей итерации — continue;
681     Объявляет — const FName ChildBoneName = BonesInLimb.BoneNames[BoneIndex];
682     Объявляет — const FName ParentBoneName = UE::PhysicsControl::GetPhysicalParentBone(SkeletalMeshComponent, ChildBoneName);
684     Если (ParentBoneName.IsNone())
686       Переходит к следующей итерации — continue;
689     Объявляет — FPhysicsControlData ControlData;
692     Записывает в ControlData.AngularTargetVelocityMultiplier значение 0
693     Записывает в ControlData.LinearTargetVelocityMultiplier значение 0
695     Объявляет — FConstraintProfileProperties ProfileProperties;
696     Если (!SkeletalMeshComponent->GetConstraintProfilePropertiesOrDefault( ProfileProperties, ChildBoneName, ConstraintProfile))
700       Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed get constraint profile for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
703       Переходит к следующей итерации — continue;
706     Вызывает UE::PhysicsControl::ConvertConstraintProfileToControlData(ControlData, ProfileProperties)
707     Записывает в ControlData.bEnabled значение bEnabled
709     Объявляет — const FName ControlName = CreateControl( SkeletalMeshComponent, ParentBoneName, SkeletalMeshComponent, ChildBoneName, ControlData, FPhysicsControlTarget(), FName(GetControlTypeName(EPhysicsControlType::ParentSpace).ToString().Append("_").Append(LimbName.ToString())));
713     Если (!ControlName.IsNone())
715       Вызывает LimbResult.Names.Add(ControlName)
716       Вызывает AllControls.Names.Add(ControlName)
717       Вызывает NameRecords.AddControl( ControlName, { LimbName, GetControlTypeName(EPhysicsControlType::ParentSpace) }, false)
720     Иначе
722       Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to make control for %ls in %ls", *ChildBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
728 Возвращает Result
```

<a id="sym-82897"></a>

## UPhysicsControlComponent::DestroyAllControlsAndBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 732 · function

```
void UPhysicsControlComponent::DestroyAllControlsAndBodyModifiers()
```

AST · строки 732–736

```
734 Вызывает DestroyControl(TEXT("All"), true, true)
735 Вызывает DestroyBodyModifier(TEXT("All"), true, true)
```

<a id="sym-82898"></a>

## UPhysicsControlComponent::DestroyControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 739 · function

```
bool UPhysicsControlComponent::DestroyControl(const FName Name,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 739–766

```
741 Объявляет — bool bSuccessControl = true;
742 Если (bApplyToControlsWithName)
744   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
745   Записывает в bSuccessControl значение DestroyControl(Name, EDestroyBehavior::RemoveRecord)
748 Объявляет — bool bSuccessSet = true;
749 Если (bApplyToSetsWithName)
751   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
752   Записывает в bSuccessSet значение DestroyControlsInSet(Name)
755 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
759 Если (!bSuccess && bWarnAboutInvalidNames)
761   Вызывает UE_LOGF(LogPhysicsControl, Warning, "DestroyControl - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
765 Возвращает bSuccess
```

<a id="sym-82899"></a>

## UPhysicsControlComponent::DestroyControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 769 · function

```
bool UPhysicsControlComponent::DestroyControls(const TArray<FName> & Names,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 769–777

```
771 Объявляет — bool bSuccess = true;
772 Перебор — for (FName Name : Names)
774   Обновляет bSuccess операцией &= с DestroyControl(Name, bApplyToControlsWithName, bApplyToSetsWithName)
776 Возвращает bSuccess
```

<a id="sym-82900"></a>

## UPhysicsControlComponent::DestroyControlsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 780 · function

```
bool UPhysicsControlComponent::DestroyControlsInSet(const FName SetName)
```

AST · строки 780–798

```
782 Объявляет — TArray<FName> Names = GetControlNamesInSet(SetName);
783 Если (Names.IsEmpty())
785   Если (bWarnAboutInvalidNames)
787     Вызывает UE_LOGF(LogPhysicsControl, Warning, "DestroyControlsInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
792   Возвращает false
794 Иначе
796   Возвращает DestroyControls(Names, true, false)
```

<a id="sym-82901"></a>

## UPhysicsControlComponent::SetControlEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 801 · function

```
bool UPhysicsControlComponent::SetControlEnabled(const FName Name,const bool bEnable,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 801–839

```
804 Объявляет — bool bSuccessControl = true;
805 Если (bApplyToControlsWithName)
807   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
809   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
810   Если (Record)
812     Записывает в Record->PhysicsControl.ControlData.bEnabled значение bEnable
814   Иначе
816     Записывает в bSuccessControl значение false
819 Объявляет — bool bSuccessSet = true;
820 Если (bApplyToSetsWithName)
822   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
824   Записывает в bSuccessSet значение SetControlsInSetEnabled(Name, bEnable)
827 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
831 Если (!bSuccess && bWarnAboutInvalidNames)
833   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlEnabled - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
838 Возвращает bSuccess
```

<a id="sym-82902"></a>

## UPhysicsControlComponent::SetControlsEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 842 · function

```
bool UPhysicsControlComponent::SetControlsEnabled(const TArray<FName> & Names,const bool bEnable,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 842–851

```
845 Объявляет — bool bSuccess = true;
846 Перебор — for (FName Name : Names)
848   Обновляет bSuccess операцией &= с SetControlEnabled(Name, bEnable, bApplyToControlsWithName, bApplyToSetsWithName)
850 Возвращает bSuccess
```

<a id="sym-82903"></a>

## UPhysicsControlComponent::SetControlsInSetEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 854 · function

```
bool UPhysicsControlComponent::SetControlsInSetEnabled(FName SetName,bool bEnable)
```

AST · строки 854–872

```
856 Объявляет — const TArray<FName>& Names = GetControlNamesInSet(SetName);
857 Если (Names.IsEmpty())
859   Если (bWarnAboutInvalidNames)
861     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlsInSetEnabled - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
866   Возвращает false
868 Иначе
870   Возвращает SetControlsEnabled(GetControlNamesInSet(SetName), bEnable, true, false)
```

<a id="sym-82904"></a>

## UPhysicsControlComponent::SetControlParent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 875 · function

```
bool UPhysicsControlComponent::SetControlParent(const FName Name,UPrimitiveComponent * ParentComponent,const FName ParentBoneName,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 875–930

```
882 Объявляет — bool bSuccessControl = true;
883 Если (bApplyToControlsWithName)
885   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
887   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
888   Если (Record)
890     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Record->ParentComponent.Get()))
893       Вызывает RemoveSkeletalMeshReferenceForCaching(SkeletalMeshComponent)
896     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(ParentComponent))
898       Вызывает AddSkeletalMeshReferenceForCaching(SkeletalMeshComponent)
901     Записывает в Record->ParentComponent значение ParentComponent
902     Записывает в Record->PhysicsControl.ParentBoneName значение ParentBoneName
903     Вызывает Record->InitConstraint(this, Name, bWarnAboutInvalidNames)
905   Иначе
907     Записывает в bSuccessControl значение false
910 Объявляет — bool bSuccessSet = true;
911 Если (bApplyToSetsWithName)
913   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
915   Записывает в bSuccessSet значение SetControlParentsInSet(Name, ParentComponent, ParentBoneName)
918 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
922 Если (!bSuccess && bWarnAboutInvalidNames)
924   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlParent - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
929 Возвращает bSuccess
```

<a id="sym-82905"></a>

## UPhysicsControlComponent::SetControlParents

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 933 · function

```
bool UPhysicsControlComponent::SetControlParents(const TArray<FName> & Names,UPrimitiveComponent * ParentComponent,const FName ParentBoneName,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 933–946

```
940 Объявляет — bool bSuccess = true;
941 Перебор — for (FName Name : Names)
943   Обновляет bSuccess операцией &= с SetControlParent(Name, ParentComponent, ParentBoneName, bApplyToControlsWithName, bApplyToSetsWithName)
945 Возвращает bSuccess
```

<a id="sym-82906"></a>

## UPhysicsControlComponent::SetControlParentsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 949 · function

```
bool UPhysicsControlComponent::SetControlParentsInSet(const FName SetName,UPrimitiveComponent * ParentComponent,const FName ParentBoneName)
```

AST · строки 949–970

```
954 Объявляет — const TArray<FName>& Names = GetControlNamesInSet(SetName);
955 Если (Names.IsEmpty())
957   Если (bWarnAboutInvalidNames)
959     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlParentsInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
964   Возвращает false
966 Иначе
968   Возвращает SetControlParents(Names, ParentComponent, ParentBoneName, true, false)
```

<a id="sym-82907"></a>

## UPhysicsControlComponent::SetControlData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 974 · function

```
bool UPhysicsControlComponent::SetControlData(const FName Name,const FPhysicsControlData ControlData,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 974–1016

```
980 Объявляет — bool bSuccessControl = true;
981 Если (bApplyToControlsWithName)
983   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
985   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
986   Если (Record)
988     Записывает в Record->PhysicsControl.ControlData значение ControlData
990   Иначе
992     Записывает в bSuccessControl значение false
996 Объявляет — bool bSuccessSet = true;
997 Если (bApplyToSetsWithName)
999   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1001   Записывает в bSuccessSet значение SetControlDatasInSet(Name, ControlData)
1004 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
1008 Если (!bSuccess && bWarnAboutInvalidNames)
1010   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlData - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1015 Возвращает bSuccess
```

<a id="sym-82908"></a>

## UPhysicsControlComponent::SetControlDatas

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1019 · function

```
bool UPhysicsControlComponent::SetControlDatas(const TArray<FName> & Names,const FPhysicsControlData ControlData,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1019–1031

```
1025 Объявляет — bool bSuccess = true;
1026 Перебор — for (FName Name : Names)
1028   Обновляет bSuccess операцией &= с SetControlData(Name, ControlData, bApplyToControlsWithName, bApplyToSetsWithName)
1030 Возвращает bSuccess
```

<a id="sym-82909"></a>

## UPhysicsControlComponent::SetControlDatasInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1034 · function

```
bool UPhysicsControlComponent::SetControlDatasInSet(const FName SetName,const FPhysicsControlData ControlData)
```

AST · строки 1034–1054

```
1038 Объявляет — const TArray<FName>& Names = GetControlNamesInSet(SetName);
1039 Если (Names.IsEmpty())
1041   Если (bWarnAboutInvalidNames)
1043     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlDatasInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1048   Возвращает false
1050 Иначе
1052   Возвращает SetControlDatas(Names, ControlData, true, false)
```

<a id="sym-82910"></a>

## UPhysicsControlComponent::SetControlSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1058 · function

```
bool UPhysicsControlComponent::SetControlSparseData(const FName Name,const FPhysicsControlSparseData ControlData,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1058–1099

```
1064 Объявляет — bool bSuccessControl = true;
1065 Если (bApplyToControlsWithName)
1067   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1069   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
1070   Если (Record)
1072     Вызывает Record->PhysicsControl.ControlData.UpdateFromSparseData(ControlData)
1074   Иначе
1076     Записывает в bSuccessControl значение false
1080 Объявляет — bool bSuccessSet = true;
1081 Если (bApplyToSetsWithName)
1083   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1085   Записывает в bSuccessSet значение SetControlSparseDatasInSet(Name, ControlData)
1088 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
1092 Если (!bSuccess && bWarnAboutInvalidNames)
1094   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlSparseData - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1098 Возвращает bSuccess
```

<a id="sym-82911"></a>

## UPhysicsControlComponent::SetControlSparseDatas

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1102 · function

```
bool UPhysicsControlComponent::SetControlSparseDatas(const TArray<FName> & Names,const FPhysicsControlSparseData ControlData,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1102–1114

```
1108 Объявляет — bool bSuccess = true;
1109 Перебор — for (FName Name : Names)
1111   Обновляет bSuccess операцией &= с SetControlSparseData(Name, ControlData, bApplyToControlsWithName, bApplyToSetsWithName)
1113 Возвращает bSuccess
```

<a id="sym-82912"></a>

## UPhysicsControlComponent::SetControlSparseDatasInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1117 · function

```
bool UPhysicsControlComponent::SetControlSparseDatasInSet(const FName SetName,const FPhysicsControlSparseData ControlData)
```

AST · строки 1117–1137

```
1121 Объявляет — const TArray<FName>& Names = GetControlNamesInSet(SetName);
1122 Если (Names.IsEmpty())
1124   Если (bWarnAboutInvalidNames)
1126     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlSparseDatasInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1131   Возвращает false
1133 Иначе
1135   Возвращает SetControlSparseDatas(Names, ControlData, true, false)
```

<a id="sym-82913"></a>

## UPhysicsControlComponent::SetControlMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1141 · function

```
bool UPhysicsControlComponent::SetControlMultiplier(const FName Name,const FPhysicsControlMultiplier ControlMultiplier,const bool bEnableControl,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1141–1185

```
1148 Объявляет — bool bSuccessControl = true;
1149 Если (bApplyToControlsWithName)
1151   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1152   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
1153   Если (Record)
1155     Записывает в Record->PhysicsControl.ControlMultiplier значение ControlMultiplier
1156     Если (bEnableControl)
1158       Записывает в Record->PhysicsControl.ControlData.bEnabled значение true
1161   Иначе
1163     Записывает в bSuccessControl значение false
1167 Объявляет — bool bSuccessSet = true;
1168 Если (bApplyToSetsWithName)
1170   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1171   Записывает в bSuccessSet значение SetControlMultipliersInSet(Name, ControlMultiplier, bEnableControl)
1174 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
1178 Если (!bSuccess && bWarnAboutInvalidNames)
1180   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlMultiplier - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1184 Возвращает bSuccess
```

<a id="sym-82914"></a>

## UPhysicsControlComponent::SetControlMultipliers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1188 · function

```
bool UPhysicsControlComponent::SetControlMultipliers(const TArray<FName> & Names,const FPhysicsControlMultiplier ControlMultiplier,const bool bEnableControl,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1188–1201

```
1195 Объявляет — bool bSuccess = true;
1196 Перебор — for (FName Name : Names)
1198   Обновляет bSuccess операцией &= с SetControlMultiplier(Name, ControlMultiplier, bEnableControl, bApplyToControlsWithName, bApplyToSetsWithName)
1200 Возвращает bSuccess
```

<a id="sym-82915"></a>

## UPhysicsControlComponent::SetControlMultipliersInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1204 · function

```
bool UPhysicsControlComponent::SetControlMultipliersInSet(const FName SetName,const FPhysicsControlMultiplier ControlMultiplier,const bool bEnableControl)
```

AST · строки 1204–1225

```
1209 Объявляет — TArray<FName> Names = GetControlNamesInSet(SetName);
1210 Если (Names.IsEmpty())
1212   Если (bWarnAboutInvalidNames)
1214     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlMultipliersInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1219   Возвращает false
1221 Иначе
1223   Возвращает SetControlMultipliers(Names, ControlMultiplier, bEnableControl, true, false)
```

<a id="sym-82916"></a>

## UPhysicsControlComponent::SetControlSparseMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1229 · function

```
bool UPhysicsControlComponent::SetControlSparseMultiplier(const FName Name,const FPhysicsControlSparseMultiplier ControlMultiplier,const bool bEnableControl,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1229–1273

```
1236 Объявляет — bool bSuccessControl = true;
1237 Если (bApplyToControlsWithName)
1239   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1240   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
1241   Если (Record)
1243     Вызывает Record->PhysicsControl.ControlMultiplier.UpdateFromSparseData(ControlMultiplier)
1244     Если (bEnableControl)
1246       Записывает в Record->PhysicsControl.ControlData.bEnabled значение true
1249   Иначе
1251     Записывает в bSuccessControl значение false
1255 Объявляет — bool bSuccessSet = true;
1256 Если (bApplyToSetsWithName)
1258   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1259   Записывает в bSuccessSet значение SetControlSparseMultipliersInSet(Name, ControlMultiplier, bEnableControl)
1262 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
1266 Если (!bSuccess && bWarnAboutInvalidNames)
1268   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlSparseMultiplier - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1272 Возвращает bSuccess
```

<a id="sym-82917"></a>

## UPhysicsControlComponent::SetControlSparseMultipliers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1276 · function

```
bool UPhysicsControlComponent::SetControlSparseMultipliers(const TArray<FName> & Names,const FPhysicsControlSparseMultiplier ControlMultiplier,const bool bEnableControl,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1276–1289

```
1283 Объявляет — bool bSuccess = true;
1284 Перебор — for (FName Name : Names)
1286   Обновляет bSuccess операцией &= с SetControlSparseMultiplier(Name, ControlMultiplier, bEnableControl, bApplyToControlsWithName, bApplyToSetsWithName)
1288 Возвращает bSuccess
```

<a id="sym-82918"></a>

## UPhysicsControlComponent::SetControlSparseMultipliersInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1292 · function

```
bool UPhysicsControlComponent::SetControlSparseMultipliersInSet(const FName SetName,const FPhysicsControlSparseMultiplier ControlMultiplier,const bool bEnableControl)
```

AST · строки 1292–1313

```
1297 Объявляет — TArray<FName> Names = GetControlNamesInSet(SetName);
1298 Если (Names.IsEmpty())
1300   Если (bWarnAboutInvalidNames)
1302     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlSparseMultipliersInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1307   Возвращает false
1309 Иначе
1311   Возвращает SetControlSparseMultipliers(Names, ControlMultiplier, bEnableControl, true, false)
```

<a id="sym-82919"></a>

## UPhysicsControlComponent::SetControlLinearData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1316 · function

```
bool UPhysicsControlComponent::SetControlLinearData(const FName Name,const float Strength,const float DampingRatio,const float ExtraDamping,const float MaxForce,const bool bEnableControl,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1316–1371

```
1326 Объявляет — bool bSuccessControl = true;
1327 Если (bApplyToControlsWithName)
1329   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1330   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
1331   Если (Record)
1333     Записывает в Record->PhysicsControl.ControlData.LinearStrength значение Strength
1334     Записывает в Record->PhysicsControl.ControlData.LinearDampingRatio значение DampingRatio
1335     Записывает в Record->PhysicsControl.ControlData.LinearExtraDamping значение ExtraDamping
1336     Записывает в Record->PhysicsControl.ControlData.MaxForce значение MaxForce
1337     Если (bEnableControl)
1339       Записывает в Record->PhysicsControl.ControlData.bEnabled значение true
1342   Иначе
1344     Записывает в bSuccessControl значение false
1348 Объявляет — bool bSuccessSet = true;
1349 Если (bApplyToSetsWithName)
1351   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1352   Объявляет — TArray<FName> Names = GetControlNamesInSet(Name);
1353   Перебор — for (FName ControlName : Names)
1355     Обновляет bSuccessSet операцией &= с SetControlLinearData(ControlName, Strength, DampingRatio, ExtraDamping, MaxForce, bEnableControl, true, false)
1359 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
1363 Если (!bSuccess && bWarnAboutInvalidNames)
1365   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlLinearData - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1369 Возвращает bSuccess
```

<a id="sym-82920"></a>

## UPhysicsControlComponent::SetControlAngularData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1374 · function

```
bool UPhysicsControlComponent::SetControlAngularData(const FName Name,const float Strength,const float DampingRatio,const float ExtraDamping,const float MaxTorque,const bool bEnableControl,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1374–1428

```
1384 Объявляет — bool bSuccessControl = true;
1385 Если (bApplyToControlsWithName)
1387   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1388   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
1389   Если (Record)
1391     Записывает в Record->PhysicsControl.ControlData.AngularStrength значение Strength
1392     Записывает в Record->PhysicsControl.ControlData.AngularDampingRatio значение DampingRatio
1393     Записывает в Record->PhysicsControl.ControlData.AngularExtraDamping значение ExtraDamping
1394     Записывает в Record->PhysicsControl.ControlData.MaxTorque значение MaxTorque
1395     Если (bEnableControl)
1397       Записывает в Record->PhysicsControl.ControlData.bEnabled значение true
1400   Иначе
1402     Записывает в bSuccessControl значение false
1406 Объявляет — bool bSuccessSet = true;
1407 Если (bApplyToSetsWithName)
1409   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1410   Объявляет — TArray<FName> Names = GetControlNamesInSet(Name);
1411   Перебор — for (FName ControlName : Names)
1413     Обновляет bSuccessSet операцией &= с SetControlAngularData(ControlName, Strength, DampingRatio, ExtraDamping, MaxTorque, bEnableControl, true, false)
1417 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
1421 Если (!bSuccess && bWarnAboutInvalidNames)
1423   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlAngularData - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1427 Возвращает bSuccess
```

<a id="sym-82921"></a>

## UPhysicsControlComponent::SetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1431 · function

```
bool UPhysicsControlComponent::SetControlPoint(const FName Name,const FVector Position)
```

AST · строки 1431–1447

```
1433 Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
1434 Если (Record)
1436   Записывает в Record->PhysicsControl.ControlData.bUseCustomControlPoint значение true
1437   Записывает в Record->PhysicsControl.ControlData.CustomControlPoint значение Position
1438   Вызывает Record->UpdateConstraintControlPoint()
1439   Возвращает true
1441 Если (bWarnAboutInvalidNames)
1443   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlPoint - invalid control name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1446 Возвращает false
```

<a id="sym-82922"></a>

## UPhysicsControlComponent::ResetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1450 · function

```
bool UPhysicsControlComponent::ResetControlPoint(const FName Name)
```

AST · строки 1450–1464

```
1452 Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
1453 Если (Record)
1455   Вызывает Record->ResetControlPoint()
1456   Возвращает true
1458 Если (bWarnAboutInvalidNames)
1460   Вызывает UE_LOGF(LogPhysicsControl, Warning, "ResetControlPoint - invalid control name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1463 Возвращает false
```

<a id="sym-82923"></a>

## UPhysicsControlComponent::SetControlTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1467 · function

```
bool UPhysicsControlComponent::SetControlTarget(const FName Name,const FPhysicsControlTarget ControlTarget,const bool bEnableControl,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1467–1511

```
1474 Объявляет — bool bSuccessControl = true;
1475 Если (bApplyToControlsWithName)
1477   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1478   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
1479   Если (Record)
1481     Записывает в Record->ControlTarget значение ControlTarget
1482     Если (bEnableControl)
1484       Записывает в Record->PhysicsControl.ControlData.bEnabled значение true
1487   Иначе
1489     Записывает в bSuccessControl значение false
1493 Объявляет — bool bSuccessSet = true;
1494 Если (bApplyToSetsWithName)
1496   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1497   Записывает в bSuccessSet значение SetControlTargetsInSet(Name, ControlTarget, bEnableControl)
1500 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
1504 Если (!bSuccess && bWarnAboutInvalidNames)
1506   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTarget - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1510 Возвращает bSuccess
```

<a id="sym-82924"></a>

## UPhysicsControlComponent::SetControlTargets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1514 · function

```
bool UPhysicsControlComponent::SetControlTargets(const TArray<FName> & Names,const FPhysicsControlTarget ControlTarget,const bool bEnableControl,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1514–1527

```
1521 Объявляет — bool bSuccess = true;
1522 Перебор — for (FName Name : Names)
1524   Обновляет bSuccess операцией &= с SetControlTarget(Name, ControlTarget, bEnableControl, bApplyToControlsWithName, bApplyToSetsWithName)
1526 Возвращает bSuccess
```

<a id="sym-82925"></a>

## UPhysicsControlComponent::SetControlTargetsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1530 · function

```
bool UPhysicsControlComponent::SetControlTargetsInSet(const FName SetName,const FPhysicsControlTarget ControlTarget,const bool bEnableControl)
```

AST · строки 1530–1551

```
1535 Объявляет — TArray<FName> Names = GetControlNamesInSet(SetName);
1536 Если (Names.IsEmpty())
1538   Если (bWarnAboutInvalidNames)
1540     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTargetsInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1545   Возвращает false
1547 Иначе
1549   Возвращает SetControlTargets(Names, ControlTarget, bEnableControl, true, false)
```

<a id="sym-82926"></a>

## UPhysicsControlComponent::SetControlTargetPositionAndOrientation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1554 · function

```
bool UPhysicsControlComponent::SetControlTargetPositionAndOrientation(const FName Name,const FVector Position,const FRotator Orientation,const float VelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1554–1595

```
1564 Объявляет — bool bSuccessControl = true;
1565 Если (bApplyToControlsWithName)
1567   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1569   Обновляет bSuccessControl операцией &= с SetControlTargetPosition( Name, Position, VelocityDeltaTime, bEnableControl, bApplyControlPointToTarget, true, false)
1571   Обновляет bSuccessControl операцией &= с SetControlTargetOrientation( Name, Orientation, VelocityDeltaTime, bEnableControl, bApplyControlPointToTarget, true, false)
1575 Объявляет — bool bSuccessSet = true;
1576 Если (bApplyToSetsWithName)
1578   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1580   Записывает в bSuccessSet значение SetControlTargetPositionsAndOrientationsInSet( Name, Position, Orientation, VelocityDeltaTime, bEnableControl, bApplyControlPointToTarget)
1584 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
1588 Если (!bSuccess && bWarnAboutInvalidNames)
1590   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTargetPositionAndOrientation - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1594 Возвращает bSuccess
```

<a id="sym-82927"></a>

## UPhysicsControlComponent::SetControlTargetPositionsAndOrientations

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1598 · function

```
bool UPhysicsControlComponent::SetControlTargetPositionsAndOrientations(const TArray<FName> & Names,const FVector Position,const FRotator Orientation,const float VelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1598–1616

```
1608 Объявляет — bool bSuccess = true;
1609 Перебор — for (FName Name : Names)
1611   Обновляет bSuccess операцией &= с SetControlTargetPositionAndOrientation( Name, Position, Orientation, VelocityDeltaTime, bEnableControl, bApplyControlPointToTarget, bApplyToControlsWithName, bApplyToSetsWithName)
1615 Возвращает bSuccess
```

<a id="sym-82928"></a>

## UPhysicsControlComponent::SetControlTargetPositionsAndOrientationsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1619 · function

```
bool UPhysicsControlComponent::SetControlTargetPositionsAndOrientationsInSet(const FName SetName,const FVector Position,const FRotator Orientation,const float VelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget)
```

AST · строки 1619–1644

```
1627 Объявляет — const TArray<FName>& Names = GetControlNamesInSet(SetName);
1628 Если (Names.IsEmpty())
1630   Если (bWarnAboutInvalidNames)
1632     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTargetPositionsAndOrientationsInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1637   Возвращает false
1639 Иначе
1641   Возвращает SetControlTargetPositionsAndOrientations( Names, Position, Orientation, VelocityDeltaTime, bEnableControl, bApplyControlPointToTarget, true, false)
```

<a id="sym-82929"></a>

## UPhysicsControlComponent::SetControlTargetPosition

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1647 · function

```
bool UPhysicsControlComponent::SetControlTargetPosition(const FName Name,const FVector Position,const float VelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1647–1707

```
1656 Объявляет — bool bSuccessControl = true;
1657 Если (bApplyToControlsWithName)
1659   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1661   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
1662   Если (Record)
1664     Если (VelocityDeltaTime != 0)
1666       Записывает в Record->ControlTarget.TargetVelocity значение (Position - Record->ControlTarget.TargetPosition) / VelocityDeltaTime
1669     Иначе
1671       Записывает в Record->ControlTarget.TargetVelocity значение FVector::ZeroVector
1673     Записывает в Record->ControlTarget.TargetPosition значение Position
1674     Записывает в Record->ControlTarget.bApplyControlPointToTarget значение bApplyControlPointToTarget
1675     Если (bEnableControl)
1677       Записывает в Record->PhysicsControl.ControlData.bEnabled значение true
1680   Иначе
1682     Записывает в bSuccessControl значение false
1686 Объявляет — bool bSuccessSet = true;
1687 Если (bApplyToSetsWithName)
1689   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1691   Записывает в bSuccessSet значение SetControlTargetPositionsInSet( Name, Position, VelocityDeltaTime, bEnableControl, bApplyControlPointToTarget)
1695 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
1699 Если (!bSuccess && bWarnAboutInvalidNames)
1701   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTargetPosition - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1706 Возвращает bSuccess
```

<a id="sym-82930"></a>

## UPhysicsControlComponent::SetControlTargetPositions

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1710 · function

```
bool UPhysicsControlComponent::SetControlTargetPositions(const TArray<FName> & Names,const FVector Position,const float VelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1710–1727

```
1719 Объявляет — bool bSuccess = true;
1720 Перебор — for (FName Name : Names)
1722   Обновляет bSuccess операцией &= с SetControlTargetPosition( Name, Position, VelocityDeltaTime, bEnableControl, bApplyControlPointToTarget, bApplyToControlsWithName, bApplyToSetsWithName)
1726 Возвращает bSuccess
```

<a id="sym-82931"></a>

## UPhysicsControlComponent::SetControlTargetPositionsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1730 · function

```
bool UPhysicsControlComponent::SetControlTargetPositionsInSet(const FName SetName,const FVector Position,const float VelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget)
```

AST · строки 1730–1754

```
1737 Объявляет — const TArray<FName>& Names = GetControlNamesInSet(SetName);
1738 Если (Names.IsEmpty())
1740   Если (bWarnAboutInvalidNames)
1742     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTargetPositionsInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1747   Возвращает false
1749 Иначе
1751   Возвращает SetControlTargetPositions( Names, Position, VelocityDeltaTime, bEnableControl, bApplyControlPointToTarget, true, false)
```

<a id="sym-82932"></a>

## UPhysicsControlComponent::SetControlTargetOrientation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1757 · function

```
bool UPhysicsControlComponent::SetControlTargetOrientation(const FName Name,const FRotator Orientation,const float AngularVelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1757–1821

```
1766 Объявляет — bool bSuccessControl = true;
1767 Если (bApplyToControlsWithName)
1769   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1771   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
1772   Если (Record)
1774     Если (AngularVelocityDeltaTime != 0)
1776       Объявляет — const FQuat OldQ = Record->ControlTarget.TargetOrientation.Quaternion();
1777       Объявляет — const FQuat OrientationQ = Orientation.Quaternion();
1779       Объявляет — const FQuat DeltaQ = (OrientationQ * OldQ.Inverse()).GetShortestArcWith(FQuat::Identity);
1780       Записывает в Record->ControlTarget.TargetAngularVelocity значение DeltaQ.ToRotationVector() / (UE_TWO_PI * AngularVelocityDeltaTime)
1783     Иначе
1785       Записывает в Record->ControlTarget.TargetAngularVelocity значение FVector::ZeroVector
1787     Записывает в Record->ControlTarget.TargetOrientation значение Orientation
1788     Записывает в Record->ControlTarget.bApplyControlPointToTarget значение bApplyControlPointToTarget
1789     Если (bEnableControl)
1791       Записывает в Record->PhysicsControl.ControlData.bEnabled значение true
1794   Иначе
1796     Записывает в bSuccessControl значение false
1800 Объявляет — bool bSuccessSet = true;
1801 Если (bApplyToSetsWithName)
1803   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
1805   Обновляет bSuccessSet операцией &= с SetControlTargetOrientationsInSet( Name, Orientation, AngularVelocityDeltaTime, bEnableControl, bApplyControlPointToTarget)
1809 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
1813 Если (!bSuccess && bWarnAboutInvalidNames)
1815   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTargetOrientation - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1820 Возвращает bSuccess
```

<a id="sym-82933"></a>

## UPhysicsControlComponent::SetControlTargetOrientations

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1824 · function

```
bool UPhysicsControlComponent::SetControlTargetOrientations(const TArray<FName> & Names,const FRotator Orientation,const float AngularVelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 1824–1841

```
1833 Объявляет — bool bSuccess = true;
1834 Перебор — for (FName Name : Names)
1836   Обновляет bSuccess операцией &= с SetControlTargetOrientation( Name, Orientation, AngularVelocityDeltaTime, bEnableControl, bApplyControlPointToTarget, bApplyToControlsWithName, bApplyToSetsWithName)
1840 Возвращает bSuccess
```

<a id="sym-82934"></a>

## UPhysicsControlComponent::SetControlTargetOrientationsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1844 · function

```
bool UPhysicsControlComponent::SetControlTargetOrientationsInSet(const FName SetName,const FRotator Orientation,const float AngularVelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget)
```

AST · строки 1844–1868

```
1851 Объявляет — const TArray<FName>& Names = GetControlNamesInSet(SetName);
1852 Если (Names.IsEmpty())
1854   Если (bWarnAboutInvalidNames)
1856     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTargetOrientationsInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1861   Возвращает false
1863 Иначе
1865   Возвращает SetControlTargetOrientations( Names, Orientation, AngularVelocityDeltaTime, bEnableControl, bApplyControlPointToTarget, true, false)
```

<a id="sym-82935"></a>

## UPhysicsControlComponent::SetControlTargetPositionsFromArray

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1871 · function

```
bool UPhysicsControlComponent::SetControlTargetPositionsFromArray(const TArray<FName> & Names,const TArray<FVector> & Positions,const float VelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget)
```

AST · строки 1871–1893

```
1878 Объявляет — int32 NumControlNames = Names.Num();
1879 Объявляет — int32 NumPositions = Positions.Num();
1880 Если (NumControlNames != NumPositions)
1882   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTargetPositionsFromArray - names and positions arrays sizes do not match in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1885   Возвращает false
1887 Цикл — for (int32 Index = 0 ; Index != NumControlNames ; ++Index)
1889   Вызывает SetControlTargetPosition( Names[Index], Positions[Index], VelocityDeltaTime, bEnableControl, bApplyControlPointToTarget)
1892 Возвращает true
```

<a id="sym-82936"></a>

## UPhysicsControlComponent::SetControlTargetOrientationsFromArray

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1896 · function

```
bool UPhysicsControlComponent::SetControlTargetOrientationsFromArray(const TArray<FName> & Names,const TArray<FRotator> & Orientations,const float VelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget)
```

AST · строки 1896–1918

```
1903 Объявляет — int32 NumControlNames = Names.Num();
1904 Объявляет — int32 NumOrientations = Orientations.Num();
1905 Если (NumControlNames != NumOrientations)
1907   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTargetOrientationsFromArray - names and orientations arrays sizes do not match in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1910   Возвращает false
1912 Цикл — for (int32 Index = 0 ; Index != NumControlNames ; ++Index)
1914   Вызывает SetControlTargetOrientation( Names[Index], Orientations[Index], VelocityDeltaTime, bEnableControl, bApplyControlPointToTarget)
1917 Возвращает true
```

<a id="sym-82937"></a>

## UPhysicsControlComponent::SetControlTargetPositionsAndOrientationsFromArray

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1921 · function

```
bool UPhysicsControlComponent::SetControlTargetPositionsAndOrientationsFromArray(const TArray<FName> & Names,const TArray<FVector> & Positions,const TArray<FRotator> & Orientations,const float VelocityDeltaTime,const bool bEnableControl,const bool bApplyControlPointToTarget)
```

AST · строки 1921–1945

```
1929 Объявляет — int32 NumControlNames = Names.Num();
1930 Объявляет — int32 NumPositions = Positions.Num();
1931 Объявляет — int32 NumOrientations = Orientations.Num();
1932 Если (NumControlNames != NumPositions || NumControlNames != NumOrientations)
1934   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTargetPositionsAndOrientationsFromArray - names and positions/orientation arrays sizes do not match in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1937   Возвращает false
1939 Цикл — for (int32 Index = 0; Index != NumControlNames; ++Index)
1941   Вызывает SetControlTargetPositionAndOrientation( Names[Index], Positions[Index], Orientations[Index], VelocityDeltaTime, bEnableControl, bApplyControlPointToTarget)
1944 Возвращает true
```

<a id="sym-82938"></a>

## UPhysicsControlComponent::SetControlTargetPoses

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 1948 · function

```
bool UPhysicsControlComponent::SetControlTargetPoses(const FName Name,const FVector ParentPosition,const FRotator ParentOrientation,const FVector ChildPosition,const FRotator ChildOrientation,const float VelocityDeltaTime,const bool bEnableControl)
```

AST · строки 1948–1997

```
1957 Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
1958 Если (Record)
1960   Объявляет — const FTransform ParentTM(ParentOrientation, ParentPosition, FVector::One());
1961   Объявляет — const FTransform ChildTM(ChildOrientation, ChildPosition, FVector::One());
1963   Объявляет — const FTransform OffsetTM = ChildTM * ParentTM.Inverse();
1964   Объявляет — const FVector Position = OffsetTM.GetTranslation();
1965   Объявляет — const FQuat OrientationQ = OffsetTM.GetRotation();
1967   Если (VelocityDeltaTime != 0)
1969     Объявляет — const FQuat OldQ = Record->ControlTarget.TargetOrientation.Quaternion();
1971     Объявляет — FQuat DeltaQ = (OrientationQ * OldQ.Inverse()).GetShortestArcWith(FQuat::Identity);
1972     Записывает в Record->ControlTarget.TargetAngularVelocity значение DeltaQ.ToRotationVector() / (UE_TWO_PI * VelocityDeltaTime)
1974     Записывает в Record->ControlTarget.TargetVelocity значение (Position - Record->ControlTarget.TargetPosition) / VelocityDeltaTime
1977   Иначе
1979     Записывает в Record->ControlTarget.TargetAngularVelocity значение FVector::ZeroVector
1980     Записывает в Record->ControlTarget.TargetVelocity значение FVector::ZeroVector
1982   Записывает в Record->ControlTarget.TargetOrientation значение OrientationQ.Rotator()
1983   Записывает в Record->ControlTarget.TargetPosition значение Position
1984   Записывает в Record->ControlTarget.bApplyControlPointToTarget значение true
1985   Если (bEnableControl)
1987     Записывает в Record->PhysicsControl.ControlData.bEnabled значение true
1989   Возвращает true
1991 Если (bWarnAboutInvalidNames)
1993   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlTargetPoses - invalid control name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
1996 Возвращает false
```

<a id="sym-82939"></a>

## UPhysicsControlComponent::SetControlUseSkeletalAnimation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2000 · function

```
bool UPhysicsControlComponent::SetControlUseSkeletalAnimation(const FName Name,const bool bUseSkeletalAnimation,const float AngularTargetVelocityMultiplier,const float LinearTargetVelocityMultiplier,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 2000–2046

```
2008 Объявляет — bool bSuccessControl = true;
2009 Если (bApplyToControlsWithName)
2011   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2013   Объявляет — FPhysicsControl* PhysicsControl = FindControl(Name);
2014   Если (PhysicsControl)
2016     Записывает в PhysicsControl->ControlData.bUseSkeletalAnimation значение bUseSkeletalAnimation
2017     Записывает в PhysicsControl->ControlData.AngularTargetVelocityMultiplier значение AngularTargetVelocityMultiplier
2018     Записывает в PhysicsControl->ControlData.LinearTargetVelocityMultiplier значение LinearTargetVelocityMultiplier
2020   Иначе
2022     Записывает в bSuccessControl значение false
2026 Объявляет — bool bSuccessSet = true;
2027 Если (bApplyToSetsWithName)
2029   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2031   Вызывает SetControlsInSetUseSkeletalAnimation( Name, bUseSkeletalAnimation, AngularTargetVelocityMultiplier, LinearTargetVelocityMultiplier)
2035 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
2039 Если (!bSuccess && bWarnAboutInvalidNames)
2041   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlUseSkeletalAnimation - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2045 Возвращает bSuccess
```

<a id="sym-82940"></a>

## UPhysicsControlComponent::SetControlsUseSkeletalAnimation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2049 · function

```
bool UPhysicsControlComponent::SetControlsUseSkeletalAnimation(const TArray<FName> & Names,const bool bUseSkeletalAnimation,const float AngularTargetVelocityMultiplier,const float LinearTargetVelocityMultiplier,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 2049–2065

```
2057 Объявляет — bool bSuccess = true;
2058 Перебор — for (FName Name : Names)
2060   Обновляет bSuccess операцией &= с SetControlUseSkeletalAnimation( Name, bUseSkeletalAnimation, AngularTargetVelocityMultiplier, LinearTargetVelocityMultiplier, bApplyToControlsWithName, bApplyToSetsWithName)
2064 Возвращает bSuccess
```

<a id="sym-82941"></a>

## UPhysicsControlComponent::SetControlsInSetUseSkeletalAnimation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2068 · function

```
bool UPhysicsControlComponent::SetControlsInSetUseSkeletalAnimation(const FName SetName,const bool bUseSkeletalAnimation,const float AngularTargetVelocityMultiplier,const float LinearTargetVelocityMultiplier)
```

AST · строки 2068–2092

```
2074 Объявляет — const TArray<FName>& Names = GetControlNamesInSet(SetName);
2075 Если (Names.IsEmpty())
2077   Если (bWarnAboutInvalidNames)
2079     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlsInSetUseSkeletalAnimation - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2084   Возвращает false
2086 Иначе
2088   Возвращает SetControlsUseSkeletalAnimation( Names, bUseSkeletalAnimation, AngularTargetVelocityMultiplier, LinearTargetVelocityMultiplier, true, false)
```

<a id="sym-82942"></a>

## UPhysicsControlComponent::SetControlDisableCollision

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2095 · function

```
bool UPhysicsControlComponent::SetControlDisableCollision(const FName Name,const bool bDisableCollision,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 2095–2135

```
2101 Объявляет — bool bSuccessControl = true;
2102 Если (bApplyToControlsWithName)
2104   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2106   Объявляет — FPhysicsControl* PhysicsControl = FindControl(Name);
2107   Если (PhysicsControl)
2109     Записывает в PhysicsControl->ControlData.bDisableCollision значение bDisableCollision
2111   Иначе
2113     Записывает в bSuccessControl значение false
2117 Объявляет — bool bSuccessSet = true;
2118 Если (bApplyToSetsWithName)
2120   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2122   Записывает в bSuccessSet значение SetControlsInSetDisableCollision(Name, bDisableCollision)
2124 Объявляет — bool bSuccess = (bApplyToControlsWithName && bSuccessControl) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToControlsWithName && !bApplyToSetsWithName);
2128 Если (!bSuccess && bWarnAboutInvalidNames)
2130   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlDisableCollision - failed to find controls/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2134 Возвращает bSuccess
```

<a id="sym-82943"></a>

## UPhysicsControlComponent::SetControlsDisableCollision

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2138 · function

```
bool UPhysicsControlComponent::SetControlsDisableCollision(const TArray<FName> & Names,const bool bDisableCollision,const bool bApplyToControlsWithName,const bool bApplyToSetsWithName)
```

AST · строки 2138–2150

```
2144 Объявляет — bool bSuccess = true;
2145 Перебор — for (FName Name : Names)
2147   Обновляет bSuccess операцией &= с SetControlDisableCollision(Name, bDisableCollision, bApplyToControlsWithName, bApplyToSetsWithName)
2149 Возвращает bSuccess
```

<a id="sym-82944"></a>

## UPhysicsControlComponent::SetControlsInSetDisableCollision

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2153 · function

```
bool UPhysicsControlComponent::SetControlsInSetDisableCollision(const FName SetName,const bool bDisableCollision)
```

AST · строки 2153–2171

```
2155 Объявляет — const TArray<FName>& Names = GetControlNamesInSet(SetName);
2156 Если (Names.IsEmpty())
2158   Если (bWarnAboutInvalidNames)
2160     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlsInSetDisableCollision - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2165   Возвращает false
2167 Иначе
2169   Возвращает SetControlsDisableCollision(GetControlNamesInSet(SetName), bDisableCollision, true, false)
```

<a id="sym-82945"></a>

## UPhysicsControlComponent::SetControlsInSetDriveLimitViolationResponse

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2174 · function

```
bool UPhysicsControlComponent::SetControlsInSetDriveLimitViolationResponse(const FName Set,const EAngularDriveLimitViolationResponse Response)
```

AST · строки 2174–2224

```
2177 Объявляет — const TArray<FName>& Names = GetControlNamesInSet(Set);
2178 Если (Names.IsEmpty())
2180   Если (bWarnAboutInvalidNames)
2182     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetControlsInSetDriveLimitViolationResponse - Set %ls not found in %ls", *Set.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2186   Возвращает false
2189 Объявляет — bool bSuccess = true;
2190 Перебор — for (const FName ControlName : Names)
2192   Объявляет — FPhysicsControlRecord* Record = FindControlRecord(ControlName);
2193   Если (!Record)
2195     Записывает в bSuccess значение false
2196     Переходит к следующей итерации — continue;
2198   Объявляет — USkeletalMeshComponent* ChildSKM = Cast<USkeletalMeshComponent>(Record->ChildComponent.Get());
2199   Если (!ChildSKM)
2201     Записывает в bSuccess значение false
2202     Переходит к следующей итерации — continue;
2204   Объявляет — UPhysicsAsset* PhysAsset = ChildSKM->GetPhysicsAsset();
2205   Если (!PhysAsset)
2207     Записывает в bSuccess значение false
2208     Переходит к следующей итерации — continue;
2210   Если (!Record->RefreshJointConstraintIndex(ChildSKM, PhysAsset))
2212     Записывает в bSuccess значение false
2213     Переходит к следующей итерации — continue;
2215   Объявляет — FConstraintInstance* ConstraintInstance = ChildSKM->GetConstraintInstanceByIndex(Record->JointConstraintIndex);
2216   Если (!ConstraintInstance)
2218     Записывает в bSuccess значение false
2219     Переходит к следующей итерации — continue;
2221   Записывает в ConstraintInstance->ProfileInstance.AngularDrive.LimitViolationResponse значение Response
2223 Возвращает bSuccess
```

<a id="sym-82946"></a>

## UPhysicsControlComponent::GetControlData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2227 · function

```
bool UPhysicsControlComponent::GetControlData(const FName Name,FPhysicsControlData & ControlData) const
```

AST · строки 2227–2241

```
2229 Объявляет — const FPhysicsControl* PhysicsControl = FindControl(Name);
2230 Если (PhysicsControl)
2232   Записывает в ControlData значение PhysicsControl->ControlData
2233   Возвращает true
2235 Если (bWarnAboutInvalidNames)
2237   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetControlData - invalid control name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2240 Возвращает false
```

<a id="sym-82947"></a>

## UPhysicsControlComponent::GetControlMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2244 · function

```
bool UPhysicsControlComponent::GetControlMultiplier(const FName Name,FPhysicsControlMultiplier & ControlMultiplier) const
```

AST · строки 2244–2258

```
2246 Объявляет — const FPhysicsControl* PhysicsControl = FindControl(Name);
2247 Если (PhysicsControl)
2249   Записывает в ControlMultiplier значение PhysicsControl->ControlMultiplier
2250   Возвращает true
2252 Если (bWarnAboutInvalidNames)
2254   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetControlMultiplier - invalid control name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2257 Возвращает false
```

<a id="sym-82948"></a>

## UPhysicsControlComponent::GetControlTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2261 · function

```
bool UPhysicsControlComponent::GetControlTarget(const FName Name,FPhysicsControlTarget & ControlTarget) const
```

AST · строки 2261–2275

```
2263 Объявляет — const FPhysicsControlRecord* Record = FindControlRecord(Name);
2264 Если (Record)
2266   Записывает в ControlTarget значение Record->ControlTarget
2267   Возвращает true
2269 Если (bWarnAboutInvalidNames)
2271   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetControlTarget - invalid control name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2274 Возвращает false
```

<a id="sym-82949"></a>

## UPhysicsControlComponent::GetControlEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2278 · function

```
bool UPhysicsControlComponent::GetControlEnabled(const FName Name) const
```

AST · строки 2278–2291

```
2280 Объявляет — const FPhysicsControlRecord* Record = FindControlRecord(Name);
2281 Если (Record)
2283   Возвращает Record->PhysicsControl.IsEnabled()
2285 Если (bWarnAboutInvalidNames)
2287   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetControlEnabled - invalid control name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2290 Возвращает false
```

<a id="sym-82950"></a>

## UPhysicsControlComponent::CreateBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2294 · function

```
FName UPhysicsControlComponent::CreateBodyModifier(UPrimitiveComponent * Component,const FName BoneName,const FName Set,const FPhysicsControlModifierData BodyModifierData)
```

AST · строки 2294–2307

```
2300 Объявляет — const FName Name = UE::PhysicsControl::GetUniqueBodyModifierName( Component, BoneName, BodyModifierRecords, TEXT(""));
2302 Если (CreateNamedBodyModifier(Name, Component, BoneName, Set, BodyModifierData))
2304   Возвращает Name
2306 Возвращает FName()
```

<a id="sym-82951"></a>

## UPhysicsControlComponent::CreateNamedBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2310 · function

```
bool UPhysicsControlComponent::CreateNamedBodyModifier(const FName Name,UPrimitiveComponent * Component,const FName BoneName,const FName Set,const FPhysicsControlModifierData BodyModifierData)
```

AST · строки 2310–2346

```
2317 Если (FindBodyModifierRecord(Name))
2319   Вызывает UE_LOGF(LogPhysicsControl, Warning, "CreateNamedBodyModifier - modifier with name %ls already exists in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2322   Возвращает false
2325 Если (!Component)
2327   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Unable to make a PhysicsBodyModifier as the mesh component has not been set in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2330   Возвращает false
2333 Объявляет — FPhysicsBodyModifierRecord& Modifier = BodyModifierRecords.Add( Name, FPhysicsBodyModifierRecord(Component, BoneName, BodyModifierData));
2336 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Component);
2337 Если (SkeletalMeshComponent)
2339   Вызывает AddSkeletalMeshReferenceForCaching(SkeletalMeshComponent)
2340   Вызывает AddSkeletalMeshReferenceForModifier(SkeletalMeshComponent)
2343 Вызывает NameRecords.AddBodyModifier(Name, Set)
2345 Возвращает true
```

<a id="sym-82952"></a>

## UPhysicsControlComponent::CreateBodyModifiersFromSkeletalMeshBelow

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2349 · function

```
TArray<FName> UPhysicsControlComponent::CreateBodyModifiersFromSkeletalMeshBelow(USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName,const bool bIncludeSelf,const FName Set,const FPhysicsControlModifierData BodyModifierData)
```

AST · строки 2349–2380

```
2356 Объявляет — TArray<FName> Result;
2357 Объявляет — UPhysicsAsset* PhysicsAsset = SkeletalMeshComponent ? SkeletalMeshComponent->GetPhysicsAsset() : nullptr;
2358 Если (!PhysicsAsset)
2360   Вызывает UE_LOGF(LogPhysicsControl, Warning, "CreateBodyModifiersFromSkeletalMeshBelow - No physics asset available in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2363   Возвращает Result
2366 Вызывает SkeletalMeshComponent->ForEachBodyBelow( BoneName, bIncludeSelf, /*bSkipCustomType=*/false, [this, PhysicsAsset, SkeletalMeshComponent, Set, BodyModifierData, &Result](const FBodyInstance* BI) { if (USkeletalBodySetup* BodySetup = Cast<USkeletalBodySetup>(BI->BodySetup.Get())) { const FName BoneName = PhysicsAsset->SkeletalBodySetups[BI->InstanceBodyIndex]->BoneName; const FName BodyModifierName = CreateBodyModifier( SkeletalMeshComponent, BoneName, Set, BodyModifierData); Result.Add(BodyModifierName); } })
2379 Возвращает Result
```

<a id="sym-82953"></a>

## UPhysicsControlComponent::CreateBodyModifiersFromSkeletalMeshBelow::__anona7742b5d0302

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2369 · function

```
UPhysicsControlComponent::CreateBodyModifiersFromSkeletalMeshBelow::__anona7742b5d0302(const FBodyInstance* BI)
```

Лямбда AST · строки 2369–2377

```
2368 Захват лямбды — [this, PhysicsAsset, SkeletalMeshComponent, Set, BodyModifierData, &Result]
2370 Если (USkeletalBodySetup* BodySetup = Cast<USkeletalBodySetup>(BI->BodySetup.Get()))
2372   Объявляет — const FName BoneName = PhysicsAsset->SkeletalBodySetups[BI->InstanceBodyIndex]->BoneName;
2373   Объявляет — const FName BodyModifierName = CreateBodyModifier( SkeletalMeshComponent, BoneName, Set, BodyModifierData);
2375   Вызывает Result.Add(BodyModifierName)
```

<a id="sym-82954"></a>

## UPhysicsControlComponent::CreateBodyModifiersFromLimbBones

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2383 · function

```
TMap<FName,FPhysicsControlNames> UPhysicsControlComponent::CreateBodyModifiersFromLimbBones(FPhysicsControlNames & AllBodyModifiers,const TMap<FName,FPhysicsControlLimbBones> & LimbBones,const FPhysicsControlModifierData BodyModifierData)
```

AST · строки 2383–2426

```
2388 Объявляет — TMap<FName, FPhysicsControlNames> Result;
2389 Вызывает Result.Reserve(LimbBones.Num())
2391 Перебор — for (const TPair<FName, FPhysicsControlLimbBones>& LimbBoneEntry : LimbBones)
2393   Объявляет — const FName LimbName = LimbBoneEntry.Key;
2394   Объявляет — const FPhysicsControlLimbBones& BonesInLimb = LimbBoneEntry.Value;
2396   Если (!BonesInLimb.SkeletalMeshComponent.Get())
2398     Вызывает UE_LOGF(LogPhysicsControl, Warning, "No Skeletal mesh in limb %ls", *LimbName.ToString())
2399     Переходит к следующей итерации — continue;
2402   Объявляет — const int32 NumBonesInLimb = BonesInLimb.BoneNames.Num();
2404   Объявляет — FPhysicsControlNames& LimbResult = Result.Add(LimbName);
2405   Вызывает LimbResult.Names.Reserve(NumBonesInLimb)
2406   Вызывает AllBodyModifiers.Names.Reserve(AllBodyModifiers.Names.Num() + NumBonesInLimb)
2408   Перебор — for (const FName BoneName : BonesInLimb.BoneNames)
2410     Объявляет — const FName BodyModifierName = CreateBodyModifier( BonesInLimb.SkeletalMeshComponent.Get(), BoneName, LimbName, BodyModifierData);
2412     Если (!BodyModifierName.IsNone())
2414       Вызывает LimbResult.Names.Add(BodyModifierName)
2415       Вызывает AllBodyModifiers.Names.Add(BodyModifierName)
2417     Иначе
2419       Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to make body modifier for %ls in %ls", *BoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2425 Возвращает Result
```

<a id="sym-82955"></a>

## UPhysicsControlComponent::DestroyBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2429 · function

```
bool UPhysicsControlComponent::DestroyBodyModifier(const FName Name,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2429–2457

```
2432 Объявляет — bool bSuccessModifier = true;
2433 Если (bApplyToModifiersWithName)
2435   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2436   Обновляет bSuccessModifier операцией &= с DestroyBodyModifier(Name, EDestroyBehavior::RemoveRecord)
2439 Объявляет — bool bSuccessSet = true;
2440 Если (bApplyToSetsWithName)
2442   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2443   Записывает в bSuccessSet значение DestroyBodyModifiersInSet(Name)
2446 Объявляет — bool bSuccess = (bApplyToModifiersWithName && bSuccessModifier) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToModifiersWithName && !bApplyToSetsWithName);
2450 Если (!bSuccess && bWarnAboutInvalidNames)
2452   Вызывает UE_LOGF(LogPhysicsControl, Warning, "DestroyBodyModifier - failed to find modifier/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2456 Возвращает bSuccess
```

<a id="sym-82956"></a>

## UPhysicsControlComponent::DestroyBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2460 · function

```
bool UPhysicsControlComponent::DestroyBodyModifiers(const TArray<FName> & Names,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2460–2469

```
2463 Объявляет — bool bSuccess = true;
2464 Перебор — for (FName Name : Names)
2466   Обновляет bSuccess операцией &= с DestroyBodyModifier(Name, bApplyToModifiersWithName, bApplyToSetsWithName)
2468 Возвращает bSuccess
```

<a id="sym-82957"></a>

## UPhysicsControlComponent::DestroyBodyModifiersInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2472 · function

```
bool UPhysicsControlComponent::DestroyBodyModifiersInSet(const FName SetName)
```

AST · строки 2472–2490

```
2474 Объявляет — TArray<FName> Names = GetBodyModifierNamesInSet(SetName);
2475 Если (Names.IsEmpty())
2477   Если (bWarnAboutInvalidNames)
2479     Вызывает UE_LOGF(LogPhysicsControl, Warning, "DestroyBodyModifiersInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2484   Возвращает false
2486 Иначе
2488   Возвращает DestroyBodyModifiers(Names, true, false)
```

<a id="sym-82958"></a>

## UPhysicsControlComponent::SetBodyModifierData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2494 · function

```
bool UPhysicsControlComponent::SetBodyModifierData(const FName Name,const FPhysicsControlModifierData ModifierData,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2494–2533

```
2500 Объявляет — bool bSuccessModifier = true;
2501 Если (bApplyToModifiersWithName)
2503   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2504   Объявляет — FPhysicsBodyModifierRecord* Record = FindBodyModifierRecord(Name);
2505   Если (Record)
2507     Записывает в Record->BodyModifier.ModifierData значение ModifierData
2509   Иначе
2511     Записывает в bSuccessModifier значение false
2515 Объявляет — bool bSuccessSet = true;
2516 Если (bApplyToSetsWithName)
2518   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2519   Записывает в bSuccessSet значение SetBodyModifierDatasInSet(Name, ModifierData)
2522 Объявляет — bool bSuccess = (bApplyToModifiersWithName && bSuccessModifier) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToModifiersWithName && !bApplyToSetsWithName);
2526 Если (!bSuccess && bWarnAboutInvalidNames)
2528   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifierData - failed to find modifier/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2532 Возвращает bSuccess
```

<a id="sym-82959"></a>

## UPhysicsControlComponent::SetBodyModifierDatas

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2536 · function

```
bool UPhysicsControlComponent::SetBodyModifierDatas(const TArray<FName> & Names,const FPhysicsControlModifierData ModifierData,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2536–2548

```
2542 Объявляет — bool bSuccess = true;
2543 Перебор — for (FName Name : Names)
2545   Записывает в bSuccess значение SetBodyModifierData(Name, ModifierData, bApplyToModifiersWithName, bApplyToSetsWithName)
2547 Возвращает bSuccess
```

<a id="sym-82960"></a>

## UPhysicsControlComponent::SetBodyModifierDatasInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2551 · function

```
bool UPhysicsControlComponent::SetBodyModifierDatasInSet(const FName SetName,const FPhysicsControlModifierData ModifierData)
```

AST · строки 2551–2571

```
2555 Объявляет — TArray<FName> Names = GetBodyModifierNamesInSet(SetName);
2556 Если (Names.IsEmpty())
2558   Если (bWarnAboutInvalidNames)
2560     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifierDatasInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2565   Возвращает false
2567 Иначе
2569   Возвращает SetBodyModifierDatas(Names, ModifierData, true, false)
```

<a id="sym-82961"></a>

## UPhysicsControlComponent::SetBodyModifierSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2575 · function

```
bool UPhysicsControlComponent::SetBodyModifierSparseData(const FName Name,const FPhysicsControlModifierSparseData ModifierData,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2575–2615

```
2581 Объявляет — bool bSuccessModifier = true;
2582 Если (bApplyToModifiersWithName)
2584   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2585   Объявляет — FPhysicsBodyModifierRecord* Record = FindBodyModifierRecord(Name);
2586   Если (Record)
2588     Вызывает Record->BodyModifier.ModifierData.UpdateFromSparseData(ModifierData)
2590   Иначе
2592     Записывает в bSuccessModifier значение false
2596 Объявляет — bool bSuccessSet = true;
2597 Если (bApplyToSetsWithName)
2599   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2600   Записывает в bSuccessSet значение SetBodyModifierSparseDatasInSet(Name, ModifierData)
2603 Объявляет — bool bSuccess = (bApplyToModifiersWithName && bSuccessModifier) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToModifiersWithName && !bApplyToSetsWithName);
2607 Если (!bSuccess && bWarnAboutInvalidNames)
2609   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifierSparseData - failed to find modifier/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2613 Возвращает bSuccess
```

<a id="sym-82962"></a>

## UPhysicsControlComponent::SetBodyModifierSparseDatas

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2618 · function

```
bool UPhysicsControlComponent::SetBodyModifierSparseDatas(const TArray<FName> & Names,const FPhysicsControlModifierSparseData ModifierData,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2618–2630

```
2624 Объявляет — bool bSuccess = true;
2625 Перебор — for (FName Name : Names)
2627   Обновляет bSuccess операцией &= с SetBodyModifierSparseData(Name, ModifierData, bApplyToModifiersWithName, bApplyToSetsWithName)
2629 Возвращает bSuccess
```

<a id="sym-82963"></a>

## UPhysicsControlComponent::SetBodyModifierSparseDatasInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2633 · function

```
bool UPhysicsControlComponent::SetBodyModifierSparseDatasInSet(const FName SetName,const FPhysicsControlModifierSparseData ModifierData)
```

AST · строки 2633–2653

```
2637 Объявляет — TArray<FName> Names = GetBodyModifierNamesInSet(SetName);
2638 Если (Names.IsEmpty())
2640   Если (bWarnAboutInvalidNames)
2642     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifierSparseDatasInSet - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2647   Возвращает false
2649 Иначе
2651   Возвращает SetBodyModifierSparseDatas(Names, ModifierData, true, false)
```

<a id="sym-82964"></a>

## UPhysicsControlComponent::SetBodyModifierKinematicTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2656 · function

```
bool UPhysicsControlComponent::SetBodyModifierKinematicTarget(const FName Name,const FVector KinematicTargetPosition,const FRotator KinematicTargetOrienation,const bool bMakeKinematic)
```

AST · строки 2656–2679

```
2662 Объявляет — FPhysicsBodyModifierRecord* Record = FindBodyModifierRecord(Name);
2663 Если (Record)
2665   Записывает в Record->KinematicTarget.Translation значение KinematicTargetPosition
2666   Записывает в Record->KinematicTarget.Rotation значение KinematicTargetOrienation.Quaternion()
2667   Если (bMakeKinematic)
2669     Записывает в Record->BodyModifier.ModifierData.MovementType значение EPhysicsMovementType::Kinematic
2671   Возвращает true
2673 Если (bWarnAboutInvalidNames)
2675   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifierKinematicTarget - invalid modifier name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2678 Возвращает false
```

<a id="sym-82965"></a>

## UPhysicsControlComponent::SetBodyModifierMovementType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2682 · function

```
bool UPhysicsControlComponent::SetBodyModifierMovementType(const FName Name,const EPhysicsMovementType MovementType,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2682–2723

```
2688 Объявляет — bool bSuccessModifier = true;
2689 Если (bApplyToModifiersWithName)
2691   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2693   Объявляет — FPhysicsBodyModifierRecord* Record = FindBodyModifierRecord(Name);
2694   Если (Record)
2696     Записывает в Record->BodyModifier.ModifierData.MovementType значение MovementType
2698   Иначе
2700     Записывает в bSuccessModifier значение false
2704 Объявляет — bool bSuccessSet = true;
2705 Если (bApplyToSetsWithName)
2707   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2709   Записывает в bSuccessSet значение SetBodyModifiersInSetMovementType(Name, MovementType)
2712 Объявляет — bool bSuccess = (bApplyToModifiersWithName && bSuccessModifier) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToModifiersWithName && !bApplyToSetsWithName);
2716 Если (!bSuccess && bWarnAboutInvalidNames)
2718   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifierMovementType - failed to find modifier/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2722 Возвращает bSuccess
```

<a id="sym-82966"></a>

## UPhysicsControlComponent::SetBodyModifiersMovementType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2726 · function

```
bool UPhysicsControlComponent::SetBodyModifiersMovementType(const TArray<FName> & Names,const EPhysicsMovementType MovementType,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2726–2738

```
2732 Объявляет — bool bSuccess = true;
2733 Перебор — for (FName Name : Names)
2735   Обновляет bSuccess операцией &= с SetBodyModifierMovementType(Name, MovementType, bApplyToModifiersWithName, bApplyToSetsWithName)
2737 Возвращает bSuccess
```

<a id="sym-82967"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetMovementType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2741 · function

```
bool UPhysicsControlComponent::SetBodyModifiersInSetMovementType(const FName SetName,const EPhysicsMovementType MovementType)
```

AST · строки 2741–2761

```
2745 Объявляет — TArray<FName> Names = GetBodyModifierNamesInSet(SetName);
2746 Если (Names.IsEmpty())
2748   Если (bWarnAboutInvalidNames)
2750     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifiersInSetMovementType - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2755   Возвращает false
2757 Иначе
2759   Возвращает SetBodyModifiersMovementType(Names, MovementType, true, false)
```

<a id="sym-82968"></a>

## UPhysicsControlComponent::SetBodyModifierCollisionType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2764 · function

```
bool UPhysicsControlComponent::SetBodyModifierCollisionType(const FName Name,const ECollisionEnabled::Type CollisionType,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2764–2803

```
2770 Объявляет — bool bSuccessModifier = true;
2771 Если (bApplyToModifiersWithName)
2773   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2774   Объявляет — FPhysicsBodyModifierRecord* Record = FindBodyModifierRecord(Name);
2775   Если (Record)
2777     Записывает в Record->BodyModifier.ModifierData.CollisionType значение CollisionType
2779   Иначе
2781     Записывает в bSuccessModifier значение false
2785 Объявляет — bool bSuccessSet = true;
2786 Если (bApplyToSetsWithName)
2788   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2789   Записывает в bSuccessSet значение SetBodyModifiersInSetCollisionType(Name, CollisionType)
2792 Объявляет — bool bSuccess = (bApplyToModifiersWithName && bSuccessModifier) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToModifiersWithName && !bApplyToSetsWithName);
2796 Если (!bSuccess && bWarnAboutInvalidNames)
2798   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifierCollisionType - failed to find modifier/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2802 Возвращает bSuccess
```

<a id="sym-82969"></a>

## UPhysicsControlComponent::SetBodyModifiersCollisionType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2806 · function

```
bool UPhysicsControlComponent::SetBodyModifiersCollisionType(const TArray<FName> & Names,const ECollisionEnabled::Type CollisionType,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2806–2818

```
2812 Объявляет — bool bSuccess = true;
2813 Перебор — for (FName Name : Names)
2815   Обновляет bSuccess операцией &= с SetBodyModifierCollisionType(Name, CollisionType, bApplyToModifiersWithName, bApplyToSetsWithName)
2817 Возвращает bSuccess
```

<a id="sym-82970"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetCollisionType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2821 · function

```
bool UPhysicsControlComponent::SetBodyModifiersInSetCollisionType(const FName SetName,const ECollisionEnabled::Type CollisionType)
```

AST · строки 2821–2841

```
2825 Объявляет — TArray<FName> Names = GetBodyModifierNamesInSet(SetName);
2826 Если (Names.IsEmpty())
2828   Если (bWarnAboutInvalidNames)
2830     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifiersInSetCollisionType - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2835   Возвращает false
2837 Иначе
2839   Возвращает SetBodyModifiersCollisionType(Names, CollisionType, true, false)
```

<a id="sym-82971"></a>

## UPhysicsControlComponent::SetBodyModifierGravityMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2844 · function

```
bool UPhysicsControlComponent::SetBodyModifierGravityMultiplier(const FName Name,const float GravityMultiplier,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2844–2884

```
2850 Объявляет — bool bSuccessModifier = true;
2851 Если (bApplyToModifiersWithName)
2853   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2854   Объявляет — FPhysicsBodyModifierRecord* Record = FindBodyModifierRecord(Name);
2855   Если (Record)
2857     Записывает в Record->BodyModifier.ModifierData.GravityMultiplier значение GravityMultiplier
2859   Иначе
2861     Записывает в bSuccessModifier значение false
2865 Объявляет — bool bSuccessSet = true;
2866 Если (bApplyToSetsWithName)
2868   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2869   Записывает в bSuccessSet значение SetBodyModifiersInSetGravityMultiplier(Name, GravityMultiplier)
2872 Объявляет — bool bSuccess = (bApplyToModifiersWithName && bSuccessModifier) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToModifiersWithName && !bApplyToSetsWithName);
2876 Если (!bSuccess && bWarnAboutInvalidNames)
2878   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifierGravityMultiplier - failed to find modifier/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2882 Возвращает bSuccess
```

<a id="sym-82972"></a>

## UPhysicsControlComponent::SetBodyModifiersGravityMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2887 · function

```
bool UPhysicsControlComponent::SetBodyModifiersGravityMultiplier(const TArray<FName> & Names,const float GravityMultiplier,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2887–2899

```
2893 Объявляет — bool bSuccess = true;
2894 Перебор — for (FName Name : Names)
2896   Записывает в bSuccess значение SetBodyModifierGravityMultiplier(Name, GravityMultiplier, bApplyToModifiersWithName, bApplyToSetsWithName)
2898 Возвращает bSuccess
```

<a id="sym-82973"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetGravityMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2902 · function

```
bool UPhysicsControlComponent::SetBodyModifiersInSetGravityMultiplier(const FName SetName,const float GravityMultiplier)
```

AST · строки 2902–2922

```
2906 Объявляет — TArray<FName> Names = GetBodyModifierNamesInSet(SetName);
2907 Если (Names.IsEmpty())
2909   Если (bWarnAboutInvalidNames)
2911     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifiersInSetGravityMultiplier - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2916   Возвращает false
2918 Иначе
2920   Возвращает SetBodyModifiersGravityMultiplier(Names, GravityMultiplier, true, false)
```

<a id="sym-82974"></a>

## UPhysicsControlComponent::SetBodyModifierPhysicsBlendWeight

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2925 · function

```
bool UPhysicsControlComponent::SetBodyModifierPhysicsBlendWeight(const FName Name,const float PhysicsBlendWeight,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2925–2964

```
2931 Объявляет — bool bSuccessModifier = true;
2932 Если (bApplyToModifiersWithName)
2934   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2935   Объявляет — FPhysicsBodyModifierRecord* Record = FindBodyModifierRecord(Name);
2936   Если (Record)
2938     Записывает в Record->BodyModifier.ModifierData.PhysicsBlendWeight значение PhysicsBlendWeight
2940   Иначе
2942     Записывает в bSuccessModifier значение false
2946 Объявляет — bool bSuccessSet = true;
2947 Если (bApplyToSetsWithName)
2949   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
2950   Записывает в bSuccessSet значение SetBodyModifiersInSetPhysicsBlendWeight(Name, PhysicsBlendWeight)
2953 Объявляет — bool bSuccess = (bApplyToModifiersWithName && bSuccessModifier) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToModifiersWithName && !bApplyToSetsWithName);
2957 Если (!bSuccess && bWarnAboutInvalidNames)
2959   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifierPhysicsBlendWeight - failed to find modifier/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2963 Возвращает bSuccess
```

<a id="sym-82975"></a>

## UPhysicsControlComponent::SetBodyModifiersPhysicsBlendWeight

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2967 · function

```
bool UPhysicsControlComponent::SetBodyModifiersPhysicsBlendWeight(const TArray<FName> & Names,const float PhysicsBlendWeight,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 2967–2979

```
2973 Объявляет — bool bSuccess = true;
2974 Перебор — for (FName Name : Names)
2976   Обновляет bSuccess операцией &= с SetBodyModifierPhysicsBlendWeight(Name, PhysicsBlendWeight, bApplyToModifiersWithName, bApplyToSetsWithName)
2978 Возвращает bSuccess
```

<a id="sym-82976"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetPhysicsBlendWeight

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 2982 · function

```
bool UPhysicsControlComponent::SetBodyModifiersInSetPhysicsBlendWeight(const FName SetName,const float PhysicsBlendWeight)
```

AST · строки 2982–3002

```
2986 Объявляет — TArray<FName> Names = GetBodyModifierNamesInSet(SetName);
2987 Если (Names.IsEmpty())
2989   Если (bWarnAboutInvalidNames)
2991     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifiersInSetPhysicsBlendWeight - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
2996   Возвращает false
2998 Иначе
3000   Возвращает SetBodyModifiersPhysicsBlendWeight(Names, PhysicsBlendWeight, true, false)
```

<a id="sym-82977"></a>

## UPhysicsControlComponent::SetBodyModifierKinematicTargetSpace

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3005 · function

```
bool UPhysicsControlComponent::SetBodyModifierKinematicTargetSpace(const FName Name,const EPhysicsControlKinematicTargetSpace KinematicTargetSpace,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 3005–3044

```
3011 Объявляет — bool bSuccessModifier = true;
3012 Если (bApplyToModifiersWithName)
3014   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
3015   Объявляет — FPhysicsBodyModifierRecord* Record = FindBodyModifierRecord(Name);
3016   Если (Record)
3018     Записывает в Record->BodyModifier.ModifierData.KinematicTargetSpace значение KinematicTargetSpace
3020   Иначе
3022     Записывает в bSuccessModifier значение false
3026 Объявляет — bool bSuccessSet = true;
3027 Если (bApplyToSetsWithName)
3029   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
3030   Записывает в bSuccessSet значение SetBodyModifiersInSetKinematicTargetSpace(Name, KinematicTargetSpace)
3033 Объявляет — bool bSuccess = (bApplyToModifiersWithName && bSuccessModifier) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToModifiersWithName && !bApplyToSetsWithName);
3037 Если (!bSuccess && bWarnAboutInvalidNames)
3039   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifierKinematicTargetSpace - failed to find modifier/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3043 Возвращает bSuccess
```

<a id="sym-82978"></a>

## UPhysicsControlComponent::SetBodyModifiersKinematicTargetSpace

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3047 · function

```
bool UPhysicsControlComponent::SetBodyModifiersKinematicTargetSpace(const TArray<FName> & Names,const EPhysicsControlKinematicTargetSpace KinematicTargetSpace,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 3047–3059

```
3053 Объявляет — bool bSuccess = true;
3054 Перебор — for (FName Name : Names)
3056   Обновляет bSuccess операцией &= с SetBodyModifierKinematicTargetSpace(Name, KinematicTargetSpace, bApplyToModifiersWithName, bApplyToSetsWithName)
3058 Возвращает bSuccess
```

<a id="sym-82979"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetKinematicTargetSpace

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3062 · function

```
bool UPhysicsControlComponent::SetBodyModifiersInSetKinematicTargetSpace(const FName SetName,const EPhysicsControlKinematicTargetSpace KinematicTargetSpace)
```

AST · строки 3062–3082

```
3066 Объявляет — TArray<FName> Names = GetBodyModifierNamesInSet(SetName);
3067 Если (Names.IsEmpty())
3069   Если (bWarnAboutInvalidNames)
3071     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifiersInSetKinematicTargetSpace - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3076   Возвращает false
3078 Иначе
3080   Возвращает SetBodyModifiersKinematicTargetSpace(Names, KinematicTargetSpace, true, false)
```

<a id="sym-82980"></a>

## UPhysicsControlComponent::SetBodyModifierUpdateKinematicFromSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3085 · function

```
bool UPhysicsControlComponent::SetBodyModifierUpdateKinematicFromSimulation(const FName Name,const bool bUpdateKinematicFromSimulation,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 3085–3125

```
3091 Объявляет — bool bSuccessModifier = true;
3092 Если (bApplyToModifiersWithName)
3094   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
3095   Объявляет — FPhysicsBodyModifierRecord* Record = FindBodyModifierRecord(Name);
3096   Если (Record)
3098     Записывает в Record->BodyModifier.ModifierData.bUpdateKinematicFromSimulation значение bUpdateKinematicFromSimulation
3100   Иначе
3102     Записывает в bSuccessModifier значение false
3106 Объявляет — bool bSuccessSet = true;
3107 Если (bApplyToSetsWithName)
3109   Объявляет — FDisableNameWarnings DisableNameWarnings(bWarnAboutInvalidNames);
3110   Записывает в bSuccessSet значение SetBodyModifiersInSetUpdateKinematicFromSimulation(Name, bUpdateKinematicFromSimulation)
3113 Объявляет — bool bSuccess = (bApplyToModifiersWithName && bSuccessModifier) || (bApplyToSetsWithName && bSuccessSet) || (!bApplyToModifiersWithName && !bApplyToSetsWithName);
3117 Если (!bSuccess && bWarnAboutInvalidNames)
3119   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifierUpdateKinematicFromSimulation - failed to find modifier/set %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3123 Возвращает bSuccess
```

<a id="sym-82981"></a>

## UPhysicsControlComponent::SetBodyModifiersUpdateKinematicFromSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3128 · function

```
bool UPhysicsControlComponent::SetBodyModifiersUpdateKinematicFromSimulation(const TArray<FName> & Names,const bool bUpdateKinematicFromSimulation,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 3128–3141

```
3134 Объявляет — bool bSuccess = true;
3135 Перебор — for (FName Name : Names)
3137   Обновляет bSuccess операцией &= с SetBodyModifierUpdateKinematicFromSimulation( Name, bUpdateKinematicFromSimulation, bApplyToModifiersWithName, bApplyToSetsWithName)
3140 Возвращает bSuccess
```

<a id="sym-82982"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetUpdateKinematicFromSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3144 · function

```
bool UPhysicsControlComponent::SetBodyModifiersInSetUpdateKinematicFromSimulation(const FName SetName,const bool bUpdateKinematicFromSimulation)
```

AST · строки 3144–3164

```
3148 Объявляет — TArray<FName> Names = GetBodyModifierNamesInSet(SetName);
3149 Если (Names.IsEmpty())
3151   Если (bWarnAboutInvalidNames)
3153     Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetBodyModifiersInSetUpdateKinematicFromSimulation - Set %ls not found in %ls", *SetName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3158   Возвращает false
3160 Иначе
3162   Возвращает SetBodyModifiersUpdateKinematicFromSimulation(Names, bUpdateKinematicFromSimulation, true, false)
```

<a id="sym-82983"></a>

## UPhysicsControlComponent::GetAllControlNames

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3167 · function

```
const TArray<FName> & UPhysicsControlComponent::GetAllControlNames() const
```

Границы Ctags · строки 3167–3170

```
3169 Возвращает GetControlNamesInSet(TEXT("All"))
```

<a id="sym-82984"></a>

## UPhysicsControlComponent::CreateControlsAndBodyModifiersFromLimbBones

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3173 · function

```
bool UPhysicsControlComponent::CreateControlsAndBodyModifiersFromLimbBones(FPhysicsControlNames & AllWorldSpaceControls,TMap<FName,FPhysicsControlNames> & LimbWorldSpaceControls,FPhysicsControlNames & AllParentSpaceControls,TMap<FName,FPhysicsControlNames> & LimbParentSpaceControls,FPhysicsControlNames & AllBodyModifiers,TMap<FName,FPhysicsControlNames> & LimbBodyModifiers,USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FPhysicsControlLimbSetupData> & LimbSetupData,const FPhysicsControlData WorldSpaceControlData,const FPhysicsControlData ParentSpaceControlData,const FPhysicsControlModifierData BodyModifierData,UPrimitiveComponent * WorldComponent,FName WorldBoneName)
```

AST · строки 3173–3209

```
3188 Объявляет — UPhysicsAsset* PhysicsAsset = SkeletalMeshComponent ? SkeletalMeshComponent->GetPhysicsAsset() : nullptr;
3189 Если (!PhysicsAsset)
3191   Вызывает UE_LOGF(LogPhysicsControl, Warning, "No physics asset in skeletal mesh")
3192   Возвращает false
3195 Объявляет — TMap<FName, FPhysicsControlLimbBones> LimbBones = GetLimbBonesFromSkeletalMesh(SkeletalMeshComponent, LimbSetupData);
3198 Записывает в LimbWorldSpaceControls значение CreateControlsFromLimbBones( AllWorldSpaceControls, LimbBones, EPhysicsControlType::WorldSpace, WorldSpaceControlData, WorldComponent, WorldBoneName)
3202 Записывает в LimbParentSpaceControls значение CreateControlsFromLimbBones( AllParentSpaceControls, LimbBones, EPhysicsControlType::ParentSpace, ParentSpaceControlData)
3206 Записывает в LimbBodyModifiers значение CreateBodyModifiersFromLimbBones(AllBodyModifiers, LimbBones, BodyModifierData)
3208 Возвращает true
```

<a id="sym-82985"></a>

## UPhysicsControlComponent::CreateControlsAndBodyModifiersFromPhysicsControlAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3212 · function

```
bool UPhysicsControlComponent::CreateControlsAndBodyModifiersFromPhysicsControlAsset(USkeletalMeshComponent * SkeletalMeshComponent,UPrimitiveComponent * WorldComponent,FName WorldBoneName)
```

AST · строки 3212–3293

```
3217 Если (!PhysicsControlAsset.LoadSynchronous())
3219   Вызывает UE_LOGF(LogPhysicsControl, Warning, "CreateControlsAndBodyModifiersFromPhysicsControlAsset - unable to get/load the control profile asset in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3222   Возвращает false
3225 Объявляет — FPhysicsControlNames AllWorldSpaceControls;
3226 Объявляет — TMap<FName, FPhysicsControlNames> LimbWorldSpaceControls;
3227 Объявляет — FPhysicsControlNames AllParentSpaceControls;
3228 Объявляет — TMap<FName, FPhysicsControlNames> LimbParentSpaceControls;
3229 Объявляет — FPhysicsControlNames AllBodyModifiers;
3230 Объявляет — TMap<FName, FPhysicsControlNames> LimbBodyModifiers;
3232 Если (!CreateControlsAndBodyModifiersFromLimbBones( AllWorldSpaceControls, LimbWorldSpaceControls, AllParentSpaceControls, LimbParentSpaceControls, AllBodyModifiers, LimbBodyModifiers, SkeletalMeshComponent, PhysicsControlAsset->CharacterSetupData.LimbSetupData, PhysicsControlAsset->CharacterSetupData.DefaultWorldSpaceControlData, PhysicsControlAsset->CharacterSetupData.DefaultParentSpaceControlData, PhysicsControlAsset->CharacterSetupData.DefaultBodyModifierData, WorldComponent, WorldBoneName))
3245   Возвращает false
3249 Перебор — for (const TPair<FName, FPhysicsControlCreationData>& ControlPair : PhysicsControlAsset->AdditionalControlsAndModifiers.Controls)
3252   Объявляет — FName ControlName = ControlPair.Key;
3253   Объявляет — const FPhysicsControlCreationData& ControlCreationData = ControlPair.Value;
3254   Если (CreateNamedControl(ControlName, !ControlCreationData.Control.ParentBoneName.IsNone() ? SkeletalMeshComponent : nullptr, ControlCreationData.Control.ParentBoneName, SkeletalMeshComponent, ControlCreationData.Control.ChildBoneName, ControlCreationData.Control.ControlData, FPhysicsControlTarget(), FName()))
3260     Перебор — for (FName SetName : ControlCreationData.Sets)
3262       Вызывает NameRecords.AddControl(ControlName, SetName)
3268 Перебор — for (const TPair<FName, FPhysicsBodyModifierCreationData>& ModifierPair : PhysicsControlAsset->AdditionalControlsAndModifiers.Modifiers)
3271   Объявляет — FName ModifierName = ModifierPair.Key;
3272   Объявляет — const FPhysicsBodyModifierCreationData& ModifierCreationData = ModifierPair.Value;
3273   Если (CreateNamedBodyModifier(ModifierName, SkeletalMeshComponent, ModifierCreationData.Modifier.BoneName, FName(), ModifierCreationData.Modifier.ModifierData))
3277     Перебор — for (FName SetName : ModifierCreationData.Sets)
3279       Вызывает NameRecords.AddBodyModifier(ModifierName, SetName)
3285 Вызывает UE::PhysicsControl::CreateAdditionalSets( PhysicsControlAsset->AdditionalSets, BodyModifierRecords, ControlRecords, NameRecords)
3288 Перебор — for (FPhysicsControlControlAndModifierUpdates& Updates : PhysicsControlAsset->InitialControlAndModifierUpdates)
3290   Вызывает ApplyControlAndModifierUpdates(Updates)
3292 Возвращает true
```

<a id="sym-82986"></a>

## UPhysicsControlComponent::InvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3296 · function

```
bool UPhysicsControlComponent::InvokeControlProfile(const FName ProfileName,const FName ControlSetMask,const FName BodyModifierSetMask)
```

AST · строки 3296–3327

```
3299 Если (!PhysicsControlAsset.IsValid())
3301   Если (bWarnAboutInvalidNames)
3303     Вызывает UE_LOGF(LogPhysicsControl, Warning, "InvokeControlProfile - control profile asset is invalid or missing for %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3307   Возвращает false
3310 Объявляет — const FPhysicsControlControlAndModifierUpdates* ControlAndModifierUpdates = PhysicsControlAsset->Profiles.Find(ProfileName);
3313 Если (!ControlAndModifierUpdates)
3315   Если (bWarnAboutInvalidNames)
3317     Вызывает UE_LOGF(LogPhysicsControl, Warning, "InvokeControlProfile - control profile %ls not found for %ls", *ProfileName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3321   Возвращает false
3324 Вызывает ApplyControlAndModifierUpdates(*ControlAndModifierUpdates, ControlSetMask, BodyModifierSetMask)
3326 Возвращает true
```

<a id="sym-82987"></a>

## UPhysicsControlComponent::ApplyControlAndModifierUpdates

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3330 · function

```
void UPhysicsControlComponent::ApplyControlAndModifierUpdates(const FPhysicsControlControlAndModifierUpdates & ControlAndModifierUpdates,const FName ControlSetMask,const FName BodyModifierSetMask)
```

AST · строки 3330–3414

```
3339 Объявляет — const TArray<FName>& ControlsInMask = GetControlNamesInSet(ControlSetMask);
3340 Объявляет — const TArray<FName>& BodyModifiersInMask = GetBodyModifierNamesInSet(BodyModifierSetMask);
3342 Перебор — for (const FPhysicsControlNamedControlParameters& ControlParameters : ControlAndModifierUpdates.ControlUpdates)
3344   Объявляет — TArray<FName> Names = ExpandName(ControlParameters.Name, NameRecords.ControlSets);
3345   Перебор — for (FName Name : Names)
3347     Если (ControlsInMask.IsEmpty() || ControlsInMask.FindByKey(Name))
3349       Объявляет — const FPhysicsControlSparseData& ControlData = ControlParameters.Data;
3350       Если (FPhysicsControlRecord* ControlRecord = ControlRecords.Find(Name))
3352         Вызывает ControlRecord->PhysicsControl.ControlData.UpdateFromSparseData(ControlData)
3354       Иначе
3356         Если (bWarnAboutInvalidNames)
3358           Вызывает UE_LOGF(LogPhysicsControl, Warning, "ApplyControlAndModifierUpdates: Failed to find control with name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3367 Перебор — for (const FPhysicsControlNamedControlMultiplierParameters& ControlMultiplierParameters : ControlAndModifierUpdates.ControlMultiplierUpdates)
3370   Объявляет — TArray<FName> Names = ExpandName(ControlMultiplierParameters.Name, NameRecords.ControlSets);
3371   Перебор — for (FName Name : Names)
3373     Если (ControlsInMask.IsEmpty() || ControlsInMask.FindByKey(Name))
3375       Объявляет — const FPhysicsControlSparseMultiplier& Multiplier = ControlMultiplierParameters.Data;
3376       Если (FPhysicsControlRecord* ControlRecord = ControlRecords.Find(Name))
3378         Вызывает ControlRecord->PhysicsControl.ControlMultiplier.UpdateFromSparseData(Multiplier)
3380       Иначе
3382         Если (bWarnAboutInvalidNames)
3384           Вызывает UE_LOGF(LogPhysicsControl, Warning, "ApplyControlAndModifierUpdates: Failed to find control with name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3393 Перебор — for (const FPhysicsControlNamedModifierParameters& ModifierParameters : ControlAndModifierUpdates.ModifierUpdates)
3395   Объявляет — TArray<FName> Names = ExpandName(ModifierParameters.Name, NameRecords.BodyModifierSets);
3396   Перебор — for (FName Name : Names)
3398     Если (BodyModifiersInMask.IsEmpty() || BodyModifiersInMask.FindByKey(Name))
3400       Объявляет — const FPhysicsControlModifierSparseData& ModifierData = ModifierParameters.Data;
3401       Если (FPhysicsBodyModifierRecord* Record = BodyModifierRecords.Find(Name))
3403         Вызывает Record->BodyModifier.ModifierData.UpdateFromSparseData(ModifierData)
3405       Иначе
3407         Вызывает UE_LOGF(LogPhysicsControl, Warning, "ApplyControlAndModifierUpdates: Failed to find modifier with name %ls in %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
```

<a id="sym-82988"></a>

## UPhysicsControlComponent::AddControlToSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3417 · function

```
void UPhysicsControlComponent::AddControlToSet(FPhysicsControlNames & NewSet,const FName Control,const FName SetName)
```

AST · строки 3417–3424

```
3422 Вызывает NameRecords.AddControl(Control, SetName)
3423 Записывает в NewSet.Names значение GetControlNamesInSet(SetName)
```

<a id="sym-82989"></a>

## UPhysicsControlComponent::AddControlsToSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3427 · function

```
void UPhysicsControlComponent::AddControlsToSet(FPhysicsControlNames & NewSet,const TArray<FName> & Controls,const FName SetName)
```

AST · строки 3427–3437

```
3432 Перебор — for (FName Control : Controls)
3434   Вызывает NameRecords.AddControl(Control, SetName)
3436 Записывает в NewSet.Names значение GetControlNamesInSet(SetName)
```

<a id="sym-82990"></a>

## UPhysicsControlComponent::GetControlNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3440 · function

```
const TArray<FName> & UPhysicsControlComponent::GetControlNamesInSet(const FName SetName) const
```

Возвращает результат NameRecords.GetControlNamesInSet с аргументами SetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3440–3443

```
3442 Возвращает NameRecords.GetControlNamesInSet(SetName)
```

<a id="sym-82991"></a>

## UPhysicsControlComponent::GetAllBodyModifierNames

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3446 · function

```
const TArray<FName> & UPhysicsControlComponent::GetAllBodyModifierNames() const
```

Границы Ctags · строки 3446–3449

```
3448 Возвращает GetBodyModifierNamesInSet(TEXT("All"))
```

<a id="sym-82992"></a>

## UPhysicsControlComponent::GetBodyModifierNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3452 · function

```
const TArray<FName> & UPhysicsControlComponent::GetBodyModifierNamesInSet(const FName SetName) const
```

Возвращает результат NameRecords.GetBodyModifierNamesInSet с аргументами SetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3452–3455

```
3454 Возвращает NameRecords.GetBodyModifierNamesInSet(SetName)
```

<a id="sym-82993"></a>

## UPhysicsControlComponent::AddBodyModifierToSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3458 · function

```
void UPhysicsControlComponent::AddBodyModifierToSet(FPhysicsControlNames & NewSet,const FName BodyModifier,const FName SetName)
```

AST · строки 3458–3465

```
3463 Вызывает NameRecords.AddBodyModifier(BodyModifier, SetName)
3464 Записывает в NewSet.Names значение GetBodyModifierNamesInSet(SetName)
```

<a id="sym-82994"></a>

## UPhysicsControlComponent::AddBodyModifiersToSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3469 · function

```
void UPhysicsControlComponent::AddBodyModifiersToSet(FPhysicsControlNames & NewSet,const TArray<FName> & InBodyModifiers,const FName SetName)
```

AST · строки 3469–3479

```
3474 Перебор — for (FName BodyModifier : InBodyModifiers)
3476   Вызывает NameRecords.AddBodyModifier(BodyModifier, SetName)
3478 Записывает в NewSet.Names значение GetBodyModifierNamesInSet(SetName)
```

<a id="sym-82995"></a>

## UPhysicsControlComponent::GetSetsContainingControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3482 · function

```
TArray<FName> UPhysicsControlComponent::GetSetsContainingControl(const FName Control) const
```

AST · строки 3482–3496

```
3484 Объявляет — TArray<FName> Result;
3485 Перебор — for (const TPair<FName, TArray<FName>>& ControlSetPair : NameRecords.ControlSets)
3487   Перебор — for (const FName& ControlName : ControlSetPair.Value)
3489     Если (ControlName == Control)
3491       Вызывает Result.Add(ControlSetPair.Key)
3495 Возвращает Result
```

<a id="sym-82996"></a>

## UPhysicsControlComponent::GetSetsContainingBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3499 · function

```
TArray<FName> UPhysicsControlComponent::GetSetsContainingBodyModifier(const FName BodyModifier) const
```

AST · строки 3499–3513

```
3501 Объявляет — TArray<FName> Result;
3502 Перебор — for (const TPair<FName, TArray<FName>>& BodyModifierSetPair : NameRecords.BodyModifierSets)
3504   Перебор — for (const FName& BodyModifierName : BodyModifierSetPair.Value)
3506     Если (BodyModifierName == BodyModifier)
3508       Вызывает Result.Add(BodyModifierSetPair.Key)
3512 Возвращает Result
```

<a id="sym-82997"></a>

## UPhysicsControlComponent::GetCachedBoneTransforms

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3516 · function

```
TArray<FTransform> UPhysicsControlComponent::GetCachedBoneTransforms(const USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FName> & BoneNames)
```

AST · строки 3516–3544

```
3520 Объявляет — TArray<FTransform> Result;
3521 Вызывает Result.Reserve(BoneNames.Num())
3522 Объявляет — UE::PhysicsControl::FBoneData BoneData;
3523 Объявляет — const UE::PhysicsControl::FPhysicsControlPoseData* PoseData;
3525 Перебор — for (const FName& BoneName : BoneNames)
3527   Если (GetBoneData(BoneData, PoseData, SkeletalMeshComponent, BoneName))
3529     Объявляет — FTransform BoneTransform(BoneData.CurrentTM.GetRotation(), BoneData.CurrentTM.GetTranslation());
3530     Вызывает Result.Add(BoneTransform)
3532   Иначе
3534     Если (bWarnAboutInvalidNames)
3536       Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetCachedBoneTransforms - unable to get bone %ls data for %ls", *BoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3540     Вызывает Result.Add(FTransform::Identity)
3543 Возвращает Result
```

<a id="sym-82998"></a>

## UPhysicsControlComponent::GetCachedBonePositions

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3547 · function

```
TArray<FVector> UPhysicsControlComponent::GetCachedBonePositions(const USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FName> & BoneNames)
```

AST · строки 3547–3574

```
3551 Объявляет — TArray<FVector> Result;
3552 Вызывает Result.Reserve(BoneNames.Num())
3553 Объявляет — UE::PhysicsControl::FBoneData BoneData;
3554 Объявляет — const UE::PhysicsControl::FPhysicsControlPoseData* PoseData;
3556 Перебор — for (const FName& BoneName : BoneNames)
3558   Если (GetBoneData(BoneData, PoseData, SkeletalMeshComponent, BoneName))
3560     Вызывает Result.Add(BoneData.CurrentTM.GetTranslation())
3562   Иначе
3564     Если (bWarnAboutInvalidNames)
3566       Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetCachedBonePositions - unable to get bone %ls data for %ls", *BoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3570     Вызывает Result.Add(FVector::ZeroVector)
3573 Возвращает Result
```

<a id="sym-82999"></a>

## UPhysicsControlComponent::GetCachedBoneOrientations

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3577 · function

```
TArray<FRotator> UPhysicsControlComponent::GetCachedBoneOrientations(const USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FName> & BoneNames)
```

AST · строки 3577–3604

```
3581 Объявляет — TArray<FRotator> Result;
3582 Вызывает Result.Reserve(BoneNames.Num())
3583 Объявляет — UE::PhysicsControl::FBoneData BoneData;
3584 Объявляет — const UE::PhysicsControl::FPhysicsControlPoseData* PoseData;
3586 Перебор — for (const FName& BoneName : BoneNames)
3588   Если (GetBoneData(BoneData, PoseData, SkeletalMeshComponent, BoneName))
3590     Вызывает Result.Add(BoneData.CurrentTM.GetRotation().Rotator())
3592   Иначе
3594     Если (bWarnAboutInvalidNames)
3596       Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetCachedBoneOrientations - unable to get bone %ls data for %ls", *BoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3600     Вызывает Result.Add(FRotator::ZeroRotator)
3603 Возвращает Result
```

<a id="sym-83000"></a>

## UPhysicsControlComponent::GetCachedBoneTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3607 · function

```
FTransform UPhysicsControlComponent::GetCachedBoneTransform(const USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName)
```

AST · строки 3607–3624

```
3611 Объявляет — UE::PhysicsControl::FBoneData BoneData;
3612 Объявляет — const UE::PhysicsControl::FPhysicsControlPoseData* PoseData;
3613 Если (GetBoneData(BoneData, PoseData, SkeletalMeshComponent, BoneName))
3615   Возвращает FTransform(BoneData.CurrentTM.GetRotation(), BoneData.CurrentTM.GetTranslation())
3617 Если (bWarnAboutInvalidNames)
3619   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetCachedBoneTransform - invalid bone name %ls for %ls", *BoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3623 Возвращает FTransform()
```

