# Записи 420001–421000

[По модулям](README.md) · [Предыдущий том](symbols-0420.md) · [Следующий том](symbols-0422.md)

<a id="sym-420001"></a>

## UInterchangeGenericAssetsPipeline::FMaterialConflictData::Reset

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 207 · function

```
void UInterchangeGenericAssetsPipeline::FMaterialConflictData::Reset()
```

AST · строки 207–214

```
209 Вызывает ConflictUniqueId.Invalidate()
210 Вызывает AssetMaterialNames.Empty()
211 Вызывает ImportMaterialNames.Empty()
212 Вызывает MatchMaterialIndexes.Empty()
213 Записывает в ReimportObject значение nullptr
```

<a id="sym-420002"></a>

## UInterchangeGenericAssetsPipeline::FSkeletonConflictData::Reset

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 225 · function

```
void UInterchangeGenericAssetsPipeline::FSkeletonConflictData::Reset()
```

AST · строки 225–230

```
227 Вызывает ConflictUniqueId.Invalidate()
228 Вызывает Joints.Empty()
229 Записывает в ReimportObject значение nullptr
```

<a id="sym-420003"></a>

## SInterchangeGenericAssetMaterialConflictWidget::SLATE_BEGIN_ARGS

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 256 · function

```
SInterchangeGenericAssetMaterialConflictWidget::SLATE_BEGIN_ARGS(SInterchangeGenericAssetMaterialConflictWidget)
```

AST · строки 256–261

```
257 Инициализирует — : _AssetMaterialNames() , _ImportMaterialNames() , _MatchMaterialIndexes() , _ReimportObject(nullptr)
261 Пустое тело функции.
```

<a id="sym-420004"></a>

## SInterchangeGenericAssetMaterialConflictWidget::SLATE_ARGUMENT

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 262 · prototype

```
SInterchangeGenericAssetMaterialConflictWidget::SLATE_ARGUMENT(TArray<FString>,AssetMaterialNames)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-420005"></a>

## SInterchangeGenericAssetMaterialConflictWidget::SupportsKeyboardFocus

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 269 · function

```
bool SInterchangeGenericAssetMaterialConflictWidget::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 269–269

```
269 Возвращает true
```

<a id="sym-420006"></a>

## SInterchangeGenericAssetMaterialConflictWidget::OnDone

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 271 · prototype

```
FReply SInterchangeGenericAssetMaterialConflictWidget::OnDone()
```

[Разбор связанной реализации](symbols-0420.md#sym-419517)

<a id="sym-420007"></a>

## SInterchangeGenericAssetMaterialConflictWidget::OnKeyDown

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 273 · prototype

```
FReply SInterchangeGenericAssetMaterialConflictWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0420.md#sym-419518)

<a id="sym-420008"></a>

## SInterchangeGenericAssetMaterialConflictWidget::OnGenerateRow

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 277 · prototype

```
TSharedRef<ITableRow> SInterchangeGenericAssetMaterialConflictWidget::OnGenerateRow(TSharedPtr<FListItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-420009"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::SLATE_BEGIN_ARGS

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 301 · function

```
SInterchangeGenericAssetSkeletonConflictWidget::SLATE_BEGIN_ARGS(SInterchangeGenericAssetSkeletonConflictWidget)
```

AST · строки 301–305

```
302 Инициализирует — : _AssetReferencingSkeleton() , _Joints() , _ReimportObject(nullptr)
305 Пустое тело функции.
```

<a id="sym-420010"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::Construct

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 314 · prototype

```
void SInterchangeGenericAssetSkeletonConflictWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0420.md#sym-419519)

<a id="sym-420011"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::SupportsKeyboardFocus

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 315 · function

```
bool SInterchangeGenericAssetSkeletonConflictWidget::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 315–315

```
315 Возвращает true
```

<a id="sym-420012"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::OnDone

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 317 · function

```
FReply SInterchangeGenericAssetSkeletonConflictWidget::OnDone()
```

AST · строки 317–324

```
319 Если (WidgetWindow.IsValid())
321   Вызывает WidgetWindow->RequestDestroyWindow()
323 Возвращает FReply::Handled()
```

<a id="sym-420013"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::OnKeyDown

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 327 · function

```
FReply SInterchangeGenericAssetSkeletonConflictWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 327–334

```
329 Если (InKeyEvent.GetKey() == EKeys::Escape)
331   Возвращает OnDone()
333 Возвращает FReply::Unhandled()
```

<a id="sym-420014"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::SInterchangeGenericAssetSkeletonConflictWidget

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 336 · function

```
SInterchangeGenericAssetSkeletonConflictWidget::SInterchangeGenericAssetSkeletonConflictWidget()
```

AST · строки 336–337

```
337 Пустое тело функции.
```

<a id="sym-420015"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::OnSetExpansionRecursive

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 346 · prototype

```
void SInterchangeGenericAssetSkeletonConflictWidget::OnSetExpansionRecursive(TSharedPtr<UInterchangeGenericAssetsPipeline::FSkeletonJoint> SkeletonJoint,bool bShouldBeExpanded,const FExpansionPredicate Predicate=FExpansionPredicate ())
```

[Разбор связанной реализации](symbols-0420.md#sym-419525)

Комментарий исходника

```

Recursive Expansion
```

<a id="sym-420016"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::OnExpandToConflict

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 352 · prototype

```
FReply SInterchangeGenericAssetSkeletonConflictWidget::OnExpandToConflict()
```

[Разбор связанной реализации](symbols-0420.md#sym-419521)

<a id="sym-420017"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::SetSectionVisible

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 353 · prototype

```
FReply SInterchangeGenericAssetSkeletonConflictWidget::SetSectionVisible(EInterchangeSkeletonCompareSection SectionIndex)
```

[Разбор связанной реализации](symbols-0420.md#sym-419522)

<a id="sym-420018"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::IsSectionVisible

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 354 · prototype

```
EVisibility SInterchangeGenericAssetSkeletonConflictWidget::IsSectionVisible(EInterchangeSkeletonCompareSection SectionIndex)
```

[Разбор связанной реализации](symbols-0420.md#sym-419523)

<a id="sym-420019"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::GetCollapsableArrow

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 355 · prototype

```
const FSlateBrush * SInterchangeGenericAssetSkeletonConflictWidget::GetCollapsableArrow(EInterchangeSkeletonCompareSection SectionIndex) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419524)

<a id="sym-420020"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::ConstructSkeletonComparison

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 364 · prototype

```
TSharedPtr<SWidget> SInterchangeGenericAssetSkeletonConflictWidget::ConstructSkeletonComparison()
```

[Разбор связанной реализации](symbols-0420.md#sym-419526)

Комментарий исходника

```
Construct slate
```

<a id="sym-420021"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::ConstructSkeletonReference

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 365 · prototype

```
TSharedPtr<SWidget> SInterchangeGenericAssetSkeletonConflictWidget::ConstructSkeletonReference()
```

[Разбор связанной реализации](symbols-0420.md#sym-419527)

<a id="sym-420022"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::OnGenerateRowCompareTreeView

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 367 · prototype

```
TSharedRef<ITableRow> SInterchangeGenericAssetSkeletonConflictWidget::OnGenerateRowCompareTreeView(TSharedPtr<UInterchangeGenericAssetsPipeline::FSkeletonJoint> RowData,const TSharedRef<STableViewBase> & Table)
```

[Разбор связанной реализации](symbols-0420.md#sym-419530)

Комментарий исходника

```
Slate events
```

<a id="sym-420023"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::OnGetChildrenRowCompareTreeView

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 368 · prototype

```
void SInterchangeGenericAssetSkeletonConflictWidget::OnGetChildrenRowCompareTreeView(TSharedPtr<UInterchangeGenericAssetsPipeline::FSkeletonJoint> InParent,TArray<TSharedPtr<UInterchangeGenericAssetsPipeline::FSkeletonJoint>> & OutChildren)
```

[Разбор связанной реализации](symbols-0420.md#sym-419531)

<a id="sym-420024"></a>

## SInterchangeGenericAssetSkeletonConflictWidget::OnGenerateRowAssetReferencingSkeleton

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipeline.h, строка 369 · prototype

```
TSharedRef<ITableRow> SInterchangeGenericAssetSkeletonConflictWidget::OnGenerateRowAssetReferencingSkeleton(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0420.md#sym-419532)

<a id="sym-420025"></a>

## UInterchangeGenericCommonMeshesProperties::GetPipelineCategory

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipelineSharedSettings.h, строка 58 · function

```
FString UInterchangeGenericCommonMeshesProperties::GetPipelineCategory(UClass * AssetClass)
```

Возвращает результат TEXT с аргументами "Common Meshes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TEXT("Common Meshes")
```

<a id="sym-420026"></a>

## UInterchangeGenericCommonMeshesProperties::IsPropertyChangeNeedRefresh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipelineSharedSettings.h, строка 162 · function

```
bool UInterchangeGenericCommonMeshesProperties::IsPropertyChangeNeedRefresh(const FPropertyChangedEvent & PropertyChangedEvent) const
```

AST · строки 162–178

```
164 Объявляет — static const TSet<FName> NeedRefreshProperties = { GET_MEMBER_NAME_CHECKED(UInterchangeGenericCommonMeshesProperties, ForceAllMeshAsType), GET_MEMBER_NAME_CHECKED(UInterchangeGenericCommonMeshesProperties, bConvertStaticsWithAnimatedTransformToSkeletals), GET_MEMBER_NAME_CHECKED(UInterchangeGenericCommonMeshesProperties, bConvertStaticsWithMorphTargetsToSkeletals), GET_MEMBER_NAME_CHECKED(UInterchangeGenericCommonMeshesProperties, bConvertStaticsInBoneHierarchyToSkeletals), GET_MEMBER_NAME_CHECKED(UInterchangeGenericCommonMeshesProperties, bSingleBoneSkeleton) };
173 Если (NeedRefreshProperties.Contains(PropertyChangedEvent.GetPropertyName()))
175   Возвращает true
177 Возвращает Super::IsPropertyChangeNeedRefresh(PropertyChangedEvent)
```

<a id="sym-420027"></a>

## UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::GetPipelineCategory

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipelineSharedSettings.h, строка 188 · function

```
FString UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::GetPipelineCategory(UClass * AssetClass)
```

Возвращает результат TEXT с аргументами "Common Skeletal Meshes and Animations". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает TEXT("Common Skeletal Meshes and Animations")
```

<a id="sym-420028"></a>

## UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::IsPropertyChangeNeedRefresh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipelineSharedSettings.h, строка 222 · function

```
bool UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::IsPropertyChangeNeedRefresh(const FPropertyChangedEvent & PropertyChangedEvent) const
```

AST · строки 222–237

```
224 Объявляет — static const TSet<FName> NeedRefreshProperties = { GET_MEMBER_NAME_CHECKED(UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties, Skeleton), GET_MEMBER_NAME_CHECKED(UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties, bImportOnlyAnimations), GET_MEMBER_NAME_CHECKED(UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties, bTryAutoSelectSkeleton), };
231 Если (NeedRefreshProperties.Contains(PropertyChangedEvent.GetPropertyName()))
233   Возвращает true
236 Возвращает Super::IsPropertyChangeNeedRefresh(PropertyChangedEvent)
```

<a id="sym-420029"></a>

## UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::PostEditChangeProperty

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipelineSharedSettings.h, строка 239 · prototype

```
void UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0420.md#sym-419711)

<a id="sym-420030"></a>

## UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::IsSettingsAreValid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipelineSharedSettings.h, строка 242 · function

```
bool UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::IsSettingsAreValid(TOptional<FText> & OutInvalidReason) const
```

AST · строки 242–250

```
244 Если (bImportOnlyAnimations && !IsSkeletonValid())
246   Записывает в OutInvalidReason значение NSLOCTEXT("UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties", "SkeletonMustBeSpecified", "When importing only animations, a valid skeleton must be set.")
247   Возвращает false
249 Возвращает Super::IsSettingsAreValid(OutInvalidReason)
```

<a id="sym-420031"></a>

## UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::CreateSkeletonFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipelineSharedSettings.h, строка 253 · prototype

```
UE_API UInterchangeSkeletonFactoryNode * UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::CreateSkeletonFactoryNode(UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & RootJointUid,const FString & SourceFileName)
```

[Разбор связанной реализации](symbols-0420.md#sym-419541)

Комментарий исходника

```
Create a UInterchangeSkeletonFactoryNode
```

<a id="sym-420032"></a>

## UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::IsSkeletonValid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAssetsPipelineSharedSettings.h, строка 255 · prototype

```
UE_API bool UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties::IsSkeletonValid() const
```

[Разбор связанной реализации](symbols-0420.md#sym-419542)

<a id="sym-420033"></a>

## UInterchangeGenericAudioPipeline::GetPipelineCategory

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAudioPipeline.h, строка 19 · prototype

```
UE_API FString UInterchangeGenericAudioPipeline::GetPipelineCategory(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0420.md#sym-419533)

<a id="sym-420034"></a>

## UInterchangeGenericAudioPipeline::IsScripted

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAudioPipeline.h, строка 29 · function

```
bool UInterchangeGenericAudioPipeline::IsScripted()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-420035"></a>

## UInterchangeGenericAudioPipeline::AdjustSettingsForContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAudioPipeline.h, строка 35 · prototype

```
UE_API void UInterchangeGenericAudioPipeline::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

[Разбор связанной реализации](symbols-0420.md#sym-419537)

<a id="sym-420036"></a>

## UInterchangeGenericAudioPipeline::ExecutePipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAudioPipeline.h, строка 36 · prototype

```
UE_API void UInterchangeGenericAudioPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * InBaseNodeContainer,const TArray<UInterchangeSourceData * > & InSourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0420.md#sym-419534)

<a id="sym-420037"></a>

## UInterchangeGenericAudioPipeline::IsPropertyChangeNeedRefresh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAudioPipeline.h, строка 39 · prototype

```
UE_API bool UInterchangeGenericAudioPipeline::IsPropertyChangeNeedRefresh(const FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419538)

<a id="sym-420038"></a>

## UInterchangeGenericAudioPipeline::FilterPropertiesFromTranslatedData

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAudioPipeline.h, строка 41 · prototype

```
UE_API void UInterchangeGenericAudioPipeline::FilterPropertiesFromTranslatedData(UInterchangeBaseNodeContainer * InBaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419539)

<a id="sym-420039"></a>

## UInterchangeGenericAudioPipeline::GetSupportAssetClasses

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAudioPipeline.h, строка 43 · prototype

```
UE_API void UInterchangeGenericAudioPipeline::GetSupportAssetClasses(TArray<UClass * > & PipelineSupportAssetClasses) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419540)

<a id="sym-420040"></a>

## UInterchangeGenericAudioPipeline::CanExecuteOnAnyThread

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAudioPipeline.h, строка 47 · function

```
bool UInterchangeGenericAudioPipeline::CanExecuteOnAnyThread(EInterchangePipelineTask PipelineTask)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-420041"></a>

## UInterchangeGenericAudioPipeline::CreateSoundWaveFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericAudioPipeline.h, строка 58 · prototype

```
UE_API UInterchangeAudioSoundWaveFactoryNode * UInterchangeGenericAudioPipeline::CreateSoundWaveFactoryNode(const UInterchangeAudioSoundWaveNode * SoundWaveNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419536)

Комментарий исходника

```
Creates a SoundWaveFactoryNode for a given SoundWaveNode, if one doesn't already exist.
Initializes the factory node, sets the custom directory path, and sets the target nodes
on both the factory and sound wave nodes.
```

<a id="sym-420042"></a>

## UInterchangeGenericGroomPipeline::GetPipelineCategory

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericGroomPipeline.h, строка 22 · prototype

```
UE_API FString UInterchangeGenericGroomPipeline::GetPipelineCategory(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0420.md#sym-419549)

<a id="sym-420043"></a>

## UInterchangeGenericGroomPipeline::ExecutePipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericGroomPipeline.h, строка 71 · prototype

```
UE_API void UInterchangeGenericGroomPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0420.md#sym-419550)

<a id="sym-420044"></a>

## UInterchangeGenericGroomPipeline::GetSupportAssetClasses

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericGroomPipeline.h, строка 75 · prototype

```
UE_API void UInterchangeGenericGroomPipeline::GetSupportAssetClasses(TArray<UClass * > & PipelineSupportAssetClasses) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419552)

<a id="sym-420045"></a>

## UInterchangeGenericGroomPipeline::FilterPropertiesFromTranslatedData

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericGroomPipeline.h, строка 76 · prototype

```
UE_API void UInterchangeGenericGroomPipeline::FilterPropertiesFromTranslatedData(UInterchangeBaseNodeContainer * InBaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419553)

<a id="sym-420046"></a>

## UInterchangeGenericGroomPipeline::IsPropertyChangeNeedRefresh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericGroomPipeline.h, строка 77 · prototype

```
UE_API bool UInterchangeGenericGroomPipeline::IsPropertyChangeNeedRefresh(const FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419555)

<a id="sym-420047"></a>

## UInterchangeGenericGroomPipeline::IsSettingsAreValid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericGroomPipeline.h, строка 80 · prototype

```
UE_API bool UInterchangeGenericGroomPipeline::IsSettingsAreValid(TOptional<FText> & OutInvalidReason) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419556)

<a id="sym-420048"></a>

## UInterchangeGenericMaterialPipeline::UInterchangeGenericMaterialPipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 67 · prototype

```
UE_API UInterchangeGenericMaterialPipeline::UInterchangeGenericMaterialPipeline()
```

[Разбор связанной реализации](symbols-0420.md#sym-419604)

<a id="sym-420049"></a>

## UInterchangeGenericMaterialPipeline::Serialize

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 70 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0420.md#sym-419605)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-420050"></a>

## UInterchangeGenericMaterialPipeline::GetPipelineCategory

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 73 · prototype

```
UE_API FString UInterchangeGenericMaterialPipeline::GetPipelineCategory(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0420.md#sym-419606)

<a id="sym-420051"></a>

## UInterchangeGenericMaterialPipeline::PreDialogCleanup

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 143 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::PreDialogCleanup(const FName PipelineStackName)
```

[Разбор связанной реализации](symbols-0420.md#sym-419607)

Комментарий исходника

```
BEGIN UInterchangePipelineBase overrides
```

<a id="sym-420052"></a>

## UInterchangeGenericMaterialPipeline::IsSettingsAreValid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 144 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::IsSettingsAreValid(TOptional<FText> & OutInvalidReason) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419608)

<a id="sym-420053"></a>

## UInterchangeGenericMaterialPipeline::AdjustSettingsForContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 145 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

[Разбор связанной реализации](symbols-0420.md#sym-419609)

<a id="sym-420054"></a>

## UInterchangeGenericMaterialPipeline::FilterPropertiesFromTranslatedData

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 147 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::FilterPropertiesFromTranslatedData(UInterchangeBaseNodeContainer * InBaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419610)

<a id="sym-420055"></a>

## UInterchangeGenericMaterialPipeline::IsPropertyChangeNeedRefresh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 148 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::IsPropertyChangeNeedRefresh(const FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419611)

<a id="sym-420056"></a>

## UInterchangeGenericMaterialPipeline::GetSupportAssetClasses

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 150 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::GetSupportAssetClasses(TArray<UClass * > & PipelineSupportAssetClasses) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419612)

<a id="sym-420057"></a>

## UInterchangeGenericMaterialPipeline::ExecutePipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 154 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * InBaseNodeContainer,const TArray<UInterchangeSourceData * > & InSourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0420.md#sym-419613)

<a id="sym-420058"></a>

## UInterchangeGenericMaterialPipeline::ExecutePostFactoryPipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 155 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::ExecutePostFactoryPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0420.md#sym-419617)

<a id="sym-420059"></a>

## UInterchangeGenericMaterialPipeline::ExecutePostImportPipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 156 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0420.md#sym-419618)

<a id="sym-420060"></a>

## UInterchangeGenericMaterialPipeline::SetReimportSourceIndex

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 157 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::SetReimportSourceIndex(UClass * ReimportObjectClass,const int32 SourceFileIndex)
```

[Разбор связанной реализации](symbols-0420.md#sym-419619)

<a id="sym-420061"></a>

## UInterchangeGenericMaterialPipeline::CreateBaseMaterialFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 166 · prototype

```
UE_API UInterchangeBaseMaterialFactoryNode * UInterchangeGenericMaterialPipeline::CreateBaseMaterialFactoryNode(const UInterchangeBaseNode * MaterialNode,TSubclassOf<UInterchangeBaseMaterialFactoryNode> NodeType,bool bAddMaterialInstanceSuffix=false)
```

[Разбор связанной реализации](symbols-0420.md#sym-419620)

<a id="sym-420062"></a>

## UInterchangeGenericMaterialPipeline::CreateMaterialFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 167 · prototype

```
UE_API UInterchangeMaterialFactoryNode * UInterchangeGenericMaterialPipeline::CreateMaterialFactoryNode(const UInterchangeShaderGraphNode * ShaderGraphNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419676)

<a id="sym-420063"></a>

## UInterchangeGenericMaterialPipeline::CreateMaterialFunctionFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 168 · prototype

```
UE_API UInterchangeMaterialFunctionFactoryNode * UInterchangeGenericMaterialPipeline::CreateMaterialFunctionFactoryNode(const UInterchangeShaderGraphNode * FunctionCallShaderNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419689)

<a id="sym-420064"></a>

## UInterchangeGenericMaterialPipeline::CreateMaterialInstanceFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 169 · prototype

```
UE_API UInterchangeMaterialInstanceFactoryNode * UInterchangeGenericMaterialPipeline::CreateMaterialInstanceFactoryNode(const UInterchangeShaderGraphNode * ShaderGraphNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419677)

<a id="sym-420065"></a>

## UInterchangeGenericMaterialPipeline::CreateSpecularProfileFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 170 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::CreateSpecularProfileFactoryNode(const UInterchangeSpecularProfileNode * SpecularProfileNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419679)

<a id="sym-420066"></a>

## UInterchangeGenericMaterialPipeline::HasClearCoat

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 173 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HasClearCoat(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419621)

Комментарий исходника

```
True if the shader graph has a clear coat input.
```

<a id="sym-420067"></a>

## UInterchangeGenericMaterialPipeline::IsClearCoatModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 175 · function

```
bool UInterchangeGenericMaterialPipeline::IsClearCoatModel(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

Возвращает результат HasClearCoat с аргументами ShaderGraphNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает HasClearCoat(ShaderGraphNode)
```

<a id="sym-420068"></a>

## UInterchangeGenericMaterialPipeline::HasSheen

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 181 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HasSheen(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419622)

Комментарий исходника

```
True if the shader graph has a sheen color input.
```

<a id="sym-420069"></a>

## UInterchangeGenericMaterialPipeline::IsSheenModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 183 · function

```
bool UInterchangeGenericMaterialPipeline::IsSheenModel(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

Возвращает результат HasSheen с аргументами ShaderGraphNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает HasSheen(ShaderGraphNode)
```

<a id="sym-420070"></a>

## UInterchangeGenericMaterialPipeline::HasSubsurface

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 189 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HasSubsurface(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419623)

Комментарий исходника

```
True if the shader graph has a subsurface color input.
```

<a id="sym-420071"></a>

## UInterchangeGenericMaterialPipeline::IsSubsurfaceModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 191 · function

```
bool UInterchangeGenericMaterialPipeline::IsSubsurfaceModel(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

Возвращает результат HasSubsurface с аргументами ShaderGraphNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает HasSubsurface(ShaderGraphNode)
```

<a id="sym-420072"></a>

## UInterchangeGenericMaterialPipeline::HasThinTranslucency

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 197 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HasThinTranslucency(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419624)

Комментарий исходника

```
True if the shader graph has a transmission color input.
```

<a id="sym-420073"></a>

## UInterchangeGenericMaterialPipeline::IsThinTranslucentModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 199 · function

```
bool UInterchangeGenericMaterialPipeline::IsThinTranslucentModel(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

Возвращает результат HasThinTranslucency с аргументами ShaderGraphNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает HasThinTranslucency(ShaderGraphNode)
```

<a id="sym-420074"></a>

## UInterchangeGenericMaterialPipeline::IsMetalRoughModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 205 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::IsMetalRoughModel(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419625)

Комментарий исходника

```
True if the shader graph has a base color input (Metallic/Roughness model).
```

<a id="sym-420075"></a>

## UInterchangeGenericMaterialPipeline::IsPBRModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 207 · function

```
bool UInterchangeGenericMaterialPipeline::IsPBRModel(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

Возвращает результат IsMetalRoughModel с аргументами ShaderGraphNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает IsMetalRoughModel(ShaderGraphNode)
```

<a id="sym-420076"></a>

## UInterchangeGenericMaterialPipeline::IsPhongModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 213 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::IsPhongModel(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419627)

Комментарий исходника

```
True if the shader graph has diffuse color and specular inputs.
```

<a id="sym-420077"></a>

## UInterchangeGenericMaterialPipeline::IsLambertModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 216 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::IsLambertModel(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419628)

Комментарий исходника

```
True if the shader graph has a diffuse color input.
```

<a id="sym-420078"></a>

## UInterchangeGenericMaterialPipeline::IsSurfaceUnlitModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 219 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::IsSurfaceUnlitModel(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419629)

Комментарий исходника

```
True if the shader graph has the surface unlit's shader type name.
```

<a id="sym-420079"></a>

## UInterchangeGenericMaterialPipeline::IsUnlitModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 222 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::IsUnlitModel(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419690)

Комментарий исходника

```
True if the shader graph has an unlit color input.
```

<a id="sym-420080"></a>

## UInterchangeGenericMaterialPipeline::IsSpecGlossModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 225 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::IsSpecGlossModel(const UInterchangeShaderGraphNode * ShaderGraphNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419626)

Комментарий исходника

```
True if the shader graph has specular color and glossiness scalar inputs.
```

<a id="sym-420081"></a>

## UInterchangeGenericMaterialPipeline::HandlePhongModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 227 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HandlePhongModel(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419631)

<a id="sym-420082"></a>

## UInterchangeGenericMaterialPipeline::HandleLambertModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 228 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HandleLambertModel(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419633)

<a id="sym-420083"></a>

## UInterchangeGenericMaterialPipeline::HandleMetalRoughnessModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 229 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HandleMetalRoughnessModel(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419634)

<a id="sym-420084"></a>

## UInterchangeGenericMaterialPipeline::HandleClearCoat

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 230 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HandleClearCoat(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419635)

<a id="sym-420085"></a>

## UInterchangeGenericMaterialPipeline::HandleSubsurface

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 231 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HandleSubsurface(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419636)

<a id="sym-420086"></a>

## UInterchangeGenericMaterialPipeline::HandleSheen

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 232 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HandleSheen(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419637)

<a id="sym-420087"></a>

## UInterchangeGenericMaterialPipeline::HandleThinTranslucent

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 233 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HandleThinTranslucent(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419638)

<a id="sym-420088"></a>

## UInterchangeGenericMaterialPipeline::HandleCommonParameters

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 234 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleCommonParameters(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419639)

<a id="sym-420089"></a>

## UInterchangeGenericMaterialPipeline::HandleBxDFInput

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 235 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HandleBxDFInput(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419688)

<a id="sym-420090"></a>

## UInterchangeGenericMaterialPipeline::HandleUnlitModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 236 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HandleUnlitModel(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419691)

<a id="sym-420091"></a>

## UInterchangeGenericMaterialPipeline::HandleSpecGlossModel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 237 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HandleSpecGlossModel(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419630)

<a id="sym-420092"></a>

## UInterchangeGenericMaterialPipeline::HandleSubstrate

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 238 · prototype

```
UE_API bool UInterchangeGenericMaterialPipeline::HandleSubstrate(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419692)

<a id="sym-420093"></a>

## UInterchangeGenericMaterialPipeline::HandleFlattenNormalNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 240 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleFlattenNormalNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * FlattenNormalFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419640)

<a id="sym-420094"></a>

## UInterchangeGenericMaterialPipeline::HandleNormalFromHeightMapNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 241 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleNormalFromHeightMapNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * NormalFromHeightMapFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419641)

<a id="sym-420095"></a>

## UInterchangeGenericMaterialPipeline::HandleMakeFloat3Node

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 242 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleMakeFloat3Node(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * MakeFloat3FactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419642)

<a id="sym-420096"></a>

## UInterchangeGenericMaterialPipeline::HandleTextureNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 243 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleTextureNode(const UInterchangeTextureNode * TextureNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * TextureBaseFactoryNode,const FString & ExpressionClassName,bool bIsAParameter)
```

[Разбор связанной реализации](symbols-0420.md#sym-419643)

<a id="sym-420097"></a>

## UInterchangeGenericMaterialPipeline::HandleTextureObjectNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 244 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleTextureObjectNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * TextureObjectFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419644)

<a id="sym-420098"></a>

## UInterchangeGenericMaterialPipeline::HandleTextureSampleNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 245 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleTextureSampleNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * TextureSampleFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419645)

<a id="sym-420099"></a>

## UInterchangeGenericMaterialPipeline::HandleTextureSampleBlurNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 246 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleTextureSampleBlurNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * TextureSampleFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419646)

<a id="sym-420100"></a>

## UInterchangeGenericMaterialPipeline::HandleTextureCoordinateNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 247 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleTextureCoordinateNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * & TextureSampleFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419647)

<a id="sym-420101"></a>

## UInterchangeGenericMaterialPipeline::HandleLerpNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 248 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleLerpNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * LerpFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419648)

<a id="sym-420102"></a>

## UInterchangeGenericMaterialPipeline::HandleMaskNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 249 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleMaskNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * MaskFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419649)

<a id="sym-420103"></a>

## UInterchangeGenericMaterialPipeline::HandleRotatorNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 250 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleRotatorNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * RotatorFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419650)

<a id="sym-420104"></a>

## UInterchangeGenericMaterialPipeline::HandleRotateAboutAxisNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 251 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleRotateAboutAxisNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * RotateAboutAxisFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419651)

<a id="sym-420105"></a>

## UInterchangeGenericMaterialPipeline::HandleTimeNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 252 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleTimeNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * TimeFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419652)

<a id="sym-420106"></a>

## UInterchangeGenericMaterialPipeline::HandleTransformPositionNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 253 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleTransformPositionNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * TransformPositionFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419653)

<a id="sym-420107"></a>

## UInterchangeGenericMaterialPipeline::HandleTransformVectorNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 254 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleTransformVectorNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * TransformVectorFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419654)

<a id="sym-420108"></a>

## UInterchangeGenericMaterialPipeline::HandleNoiseNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 255 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleNoiseNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * NoiseFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419655)

<a id="sym-420109"></a>

## UInterchangeGenericMaterialPipeline::HandleVectorNoiseNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 256 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleVectorNoiseNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * NoiseFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419656)

<a id="sym-420110"></a>

## UInterchangeGenericMaterialPipeline::HandleSwitchNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 257 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleSwitchNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * SwitchFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419657)

<a id="sym-420111"></a>

## UInterchangeGenericMaterialPipeline::HandleSlabBSDFNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 258 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleSlabBSDFNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * SlabBSDFFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419658)

<a id="sym-420112"></a>

## UInterchangeGenericMaterialPipeline::HandleLuminanceNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 259 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleLuminanceNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * LuminanceFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419659)

<a id="sym-420113"></a>

## UInterchangeGenericMaterialPipeline::HandleTexturePropertyNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 260 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleTexturePropertyNode(const UInterchangeShaderNode * ShaderNode,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * TexturePropertyFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419660)

<a id="sym-420114"></a>

## UInterchangeGenericMaterialPipeline::HandleTrigonometryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 261 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleTrigonometryNode(const UInterchangeShaderNode * ShaderNode,UClass * StaticClass,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,UInterchangeMaterialExpressionFactoryNode * TrigonometryFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419661)

<a id="sym-420115"></a>

## UInterchangeGenericMaterialPipeline::HandleScalarParameterNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 263 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleScalarParameterNode(const UInterchangeShaderNode * ShaderNode,UInterchangeMaterialExpressionFactoryNode * ScalarParameterFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419662)

<a id="sym-420116"></a>

## UInterchangeGenericMaterialPipeline::HandleVectorParameterNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 264 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleVectorParameterNode(const UInterchangeShaderNode * ShaderNode,UInterchangeMaterialExpressionFactoryNode * VectorParameterFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419663)

<a id="sym-420117"></a>

## UInterchangeGenericMaterialPipeline::HandleStaticBooleanParameterNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 265 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::HandleStaticBooleanParameterNode(const UInterchangeShaderNode * ShaderNode,UInterchangeMaterialExpressionFactoryNode * StaticBooleanParameterFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419664)

<a id="sym-420118"></a>

## UInterchangeGenericMaterialPipeline::CreateMaterialExpressionForShaderNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 267 · prototype

```
UE_API UInterchangeMaterialExpressionFactoryNode * UInterchangeGenericMaterialPipeline::CreateMaterialExpressionForShaderNode(UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,const UInterchangeShaderNode * ShaderNode,const FString & ParentUid)
```

[Разбор связанной реализации](symbols-0420.md#sym-419665)

<a id="sym-420119"></a>

## UInterchangeGenericMaterialPipeline::CreateMaterialExpressionForInput

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 268 · prototype

```
UE_API TTuple<UInterchangeMaterialExpressionFactoryNode *,FString> UInterchangeGenericMaterialPipeline::CreateMaterialExpressionForInput(UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode,const UInterchangeShaderNode * ShaderNode,const FString & InputName,const FString & ParentUid)
```

[Разбор связанной реализации](symbols-0420.md#sym-419675)

<a id="sym-420120"></a>

## UInterchangeGenericMaterialPipeline::CreateExpressionNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 270 · prototype

```
UE_API UInterchangeMaterialExpressionFactoryNode * UInterchangeGenericMaterialPipeline::CreateExpressionNode(const FString & ExpressionName,const FString & ParentUid,UClass * MaterialExpressionClass)
```

[Разбор связанной реализации](symbols-0420.md#sym-419666)

<a id="sym-420121"></a>

## UInterchangeGenericMaterialPipeline::HandleFloatInput

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 272 · prototype

```
UE_API UInterchangeMaterialExpressionFactoryNode * UInterchangeGenericMaterialPipeline::HandleFloatInput(const UInterchangeShaderNode * ShaderNode,const FString & InputName,const FString & ParentUid,bool bIsAParameter)
```

[Разбор связанной реализации](symbols-0420.md#sym-419667)

<a id="sym-420122"></a>

## UInterchangeGenericMaterialPipeline::CreateConstantExpression

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 273 · prototype

```
UE_API UInterchangeMaterialExpressionFactoryNode * UInterchangeGenericMaterialPipeline::CreateConstantExpression(const UInterchangeShaderNode * ShaderNode,const FString & InputName,const FString & ParentUid)
```

[Разбор связанной реализации](symbols-0420.md#sym-419668)

<a id="sym-420123"></a>

## UInterchangeGenericMaterialPipeline::CreateScalarParameterExpression

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 274 · prototype

```
UE_API UInterchangeMaterialExpressionFactoryNode * UInterchangeGenericMaterialPipeline::CreateScalarParameterExpression(const UInterchangeShaderNode * ShaderNode,const FString & InputName,const FString & ParentUid)
```

[Разбор связанной реализации](symbols-0420.md#sym-419669)

<a id="sym-420124"></a>

## UInterchangeGenericMaterialPipeline::HandleLinearColorInput

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 275 · prototype

```
UE_API UInterchangeMaterialExpressionFactoryNode * UInterchangeGenericMaterialPipeline::HandleLinearColorInput(const UInterchangeShaderNode * ShaderNode,const FString & InputName,const FString & ParentUid,bool bIsAParameter)
```

[Разбор связанной реализации](symbols-0420.md#sym-419670)

<a id="sym-420125"></a>

## UInterchangeGenericMaterialPipeline::CreateConstant3VectorExpression

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 276 · prototype

```
UE_API UInterchangeMaterialExpressionFactoryNode * UInterchangeGenericMaterialPipeline::CreateConstant3VectorExpression(const UInterchangeShaderNode * ShaderNode,const FString & InputName,const FString & ParentUid)
```

[Разбор связанной реализации](symbols-0420.md#sym-419671)

<a id="sym-420126"></a>

## UInterchangeGenericMaterialPipeline::CreateVectorParameterExpression

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 277 · prototype

```
UE_API UInterchangeMaterialExpressionFactoryNode * UInterchangeGenericMaterialPipeline::CreateVectorParameterExpression(const UInterchangeShaderNode * ShaderNode,const FString & InputName,const FString & ParentUid)
```

[Разбор связанной реализации](symbols-0420.md#sym-419672)

<a id="sym-420127"></a>

## UInterchangeGenericMaterialPipeline::CreateStaticBooleanParameterExpression

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 278 · prototype

```
UE_API UInterchangeMaterialExpressionFactoryNode * UInterchangeGenericMaterialPipeline::CreateStaticBooleanParameterExpression(const UInterchangeShaderNode * ShaderNode,const FString & InputName,const FString & ParentUid)
```

[Разбор связанной реализации](symbols-0420.md#sym-419673)

<a id="sym-420128"></a>

## UInterchangeGenericMaterialPipeline::CreateVector2ParameterExpression

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 279 · prototype

```
UE_API UInterchangeMaterialExpressionFactoryNode * UInterchangeGenericMaterialPipeline::CreateVector2ParameterExpression(const UInterchangeShaderNode * ShaderNode,const FString & InputName,const FString & ParentUid)
```

[Разбор связанной реализации](symbols-0420.md#sym-419674)

<a id="sym-420129"></a>

## UInterchangeGenericMaterialPipeline::CreateFunctionCallExpression

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 280 · prototype

```
UE_API UInterchangeMaterialExpressionFactoryNode * UInterchangeGenericMaterialPipeline::CreateFunctionCallExpression(const UInterchangeShaderNode * ShaderNode,const FString & MaterialExpressionUid,UInterchangeBaseMaterialFactoryNode * MaterialFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419693)

<a id="sym-420130"></a>

## UInterchangeGenericMaterialPipeline::VisitShaderGraphNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 286 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::VisitShaderGraphNode(const UInterchangeShaderGraphNode * ShaderGraphNode,UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419680)

Комментарий исходника

```
Visits a given shader node and its connections to find its strongest value.
The goal is to simplify a branch of a node graph to a single value, to be used for material instancing.
```

<a id="sym-420131"></a>

## UInterchangeGenericMaterialPipeline::VisitShaderNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 287 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::VisitShaderNode(const UInterchangeShaderNode * ShaderNode,UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode,TSet<const UInterchangeShaderNode * > & VisitedNodes) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419681)

<a id="sym-420132"></a>

## UInterchangeGenericMaterialPipeline::VisitShaderInput

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 288 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::VisitShaderInput(const UInterchangeShaderNode * ShaderNode,UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode,const FString & InputName,TSet<const UInterchangeShaderNode * > & VisitedNodes) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419682)

<a id="sym-420133"></a>

## UInterchangeGenericMaterialPipeline::VisitScalarParameterNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 290 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::VisitScalarParameterNode(const UInterchangeShaderNode * ShaderNode,UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419683)

<a id="sym-420134"></a>

## UInterchangeGenericMaterialPipeline::VisitTextureSampleNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 291 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::VisitTextureSampleNode(const UInterchangeShaderNode * ShaderNode,UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419684)

<a id="sym-420135"></a>

## UInterchangeGenericMaterialPipeline::VisitVectorParameterNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 292 · prototype

```
UE_API void UInterchangeGenericMaterialPipeline::VisitVectorParameterNode(const UInterchangeShaderNode * ShaderNode,UInterchangeMaterialInstanceFactoryNode * MaterialInstanceFactoryNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419685)

<a id="sym-420136"></a>

## UInterchangeGenericMaterialPipeline::GetTextureUidAttributeFromShaderNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 294 · prototype

```
UE_API FString UInterchangeGenericMaterialPipeline::GetTextureUidAttributeFromShaderNode(const UInterchangeShaderNode * ShaderNode,FName ParameterName,bool & OutIsAParameter) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419686)

<a id="sym-420137"></a>

## UInterchangeGenericMaterialPipeline::CreateInputKey

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 295 · prototype

```
UE_API FString UInterchangeGenericMaterialPipeline::CreateInputKey(const FString & InputName,bool bIsAParameter) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419687)

<a id="sym-420138"></a>

## UInterchangeGenericMaterialPipeline::UpdateSearchLocationProperty

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMaterialPipeline.h, строка 325 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UInterchangeGenericMaterialPipeline::UpdateSearchLocationProperty()
```

AST · строки 325–333

```
328 Если (SearchLocation == EInterchangeMaterialSearchLocation::DoNotSearch)
330   Записывает в bReuseExistingMaterials значение false
331   Записывает в SearchLocation значение EInterchangeMaterialSearchLocation::Local
```

<a id="sym-420139"></a>

## UInterchangeGenericMeshPipeline::GetPipelineCategory

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 59 · prototype

```
UE_API FString UInterchangeGenericMeshPipeline::GetPipelineCategory(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0420.md#sym-419712)

Комментарий исходника

```
IInterchangeGenericPipelineCategoryInterface
```

<a id="sym-420140"></a>

## UInterchangeGenericMeshPipeline::AdjustSettingsForContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 319 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

[Разбор связанной реализации](symbols-0420.md#sym-419713)

<a id="sym-420141"></a>

## UInterchangeGenericMeshPipeline::PreDialogCleanup

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 321 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::PreDialogCleanup(const FName PipelineStackName)
```

[Разбор связанной реализации](symbols-0420.md#sym-419715)

<a id="sym-420142"></a>

## UInterchangeGenericMeshPipeline::IsPropertyChangeNeedRefresh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 324 · prototype

```
UE_API bool UInterchangeGenericMeshPipeline::IsPropertyChangeNeedRefresh(const FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419714)

<a id="sym-420143"></a>

## UInterchangeGenericMeshPipeline::GetPropertyPossibleValues

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 325 · prototype

```
UE_API bool UInterchangeGenericMeshPipeline::GetPropertyPossibleValues(const FName PropertyPath,TArray<FString> & PossibleValues)
```

[Разбор связанной реализации](symbols-0420.md#sym-419716)

<a id="sym-420144"></a>

## UInterchangeGenericMeshPipeline::GetSupportAssetClasses

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 327 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::GetSupportAssetClasses(TArray<UClass * > & PipelineSupportAssetClasses) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419717)

<a id="sym-420145"></a>

## UInterchangeGenericMeshPipeline::CreateMeshPipelineUtilities

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 330 · prototype

```
UE_API UInterchangePipelineMeshesUtilities * UInterchangeGenericMeshPipeline::CreateMeshPipelineUtilities(UInterchangeBaseNodeContainer * InBaseNodeContainer,const UInterchangeGenericMeshPipeline * Pipeline)
```

[Разбор связанной реализации](symbols-0420.md#sym-419721)

<a id="sym-420146"></a>

## UInterchangeGenericMeshPipeline::ExecutePipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 334 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * InBaseNodeContainer,const TArray<UInterchangeSourceData * > & InSourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0420.md#sym-419722)

<a id="sym-420147"></a>

## UInterchangeGenericMeshPipeline::ExecutePostFactoryPipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 336 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::ExecutePostFactoryPipeline(const UInterchangeBaseNodeContainer * InBaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0420.md#sym-419723)

<a id="sym-420148"></a>

## UInterchangeGenericMeshPipeline::ExecutePostImportPipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 338 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * InBaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0420.md#sym-419724)

<a id="sym-420149"></a>

## UInterchangeGenericMeshPipeline::CanExecuteOnAnyThread

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 340 · function

```
bool UInterchangeGenericMeshPipeline::CanExecuteOnAnyThread(EInterchangePipelineTask PipelineTask)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 340–343

```
342 Возвращает true
```

<a id="sym-420150"></a>

## UInterchangeGenericMeshPipeline::SetReimportSourceIndex

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 345 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::SetReimportSourceIndex(UClass * ReimportObjectClass,const int32 SourceFileIndex)
```

[Разбор связанной реализации](symbols-0420.md#sym-419725)

<a id="sym-420151"></a>

## UInterchangeGenericMeshPipeline::DoClassesIncludeAllEditableStructProperties

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 356 · prototype

```
UE_API bool UInterchangeGenericMeshPipeline::DoClassesIncludeAllEditableStructProperties(const TArray<const UClass * > & Classes,const UStruct * Struct)
```

[Разбор связанной реализации](symbols-0420.md#sym-419726)

Комментарий исходника

```
This function return true if all UPROPERTYs of the @Struct exist in the provided @Classes.
@Struct UPROPERTY tested must be: not transient, editable

@param Classes - The array of UClass that should contains the Struct properties
@param Struct - The struct that has the referenced properties
```

<a id="sym-420152"></a>

## UInterchangeGenericMeshPipeline::UpdateAssemblyPartDependencyTable

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 371 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::UpdateAssemblyPartDependencyTable(UInterchangeMeshFactoryNode * MeshFactoryNode,const TMap<int32,TArray<FString>> & NodeUidsPerLodIndex)
```

[Разбор связанной реализации](symbols-0420.md#sym-419727)

Комментарий исходника

```
Update the MeshUid to MeshFactoryNode table with the given node uids
@param NodeUidsPerLodIndex - The NodeUids can be a UInterchangeSceneNode or a UInterchangeMeshNode.
```

<a id="sym-420153"></a>

## UInterchangeGenericMeshPipeline::CreateAssemblyPartDependencies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 376 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::CreateAssemblyPartDependencies()
```

[Разбор связанной реализации](symbols-0420.md#sym-419728)

Комментарий исходника

```
Creates the final dependencies between nanite assembly parts
```

<a id="sym-420154"></a>

## UInterchangeGenericMeshPipeline::ExecutePreImportPipelineSkeletalMesh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 384 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::ExecutePreImportPipelineSkeletalMesh()
```

[Разбор связанной реализации](symbols-0420.md#sym-419761)

Комментарий исходника

```
This function will create any skeletalmesh we need to create according to the pipeline options
```

<a id="sym-420155"></a>

## UInterchangeGenericMeshPipeline::CreateSkeletalMeshFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 391 · prototype

```
UE_API UInterchangeSkeletalMeshFactoryNode * UInterchangeGenericMeshPipeline::CreateSkeletalMeshFactoryNode(const FString & RootJointUid,const TArray<FString> & NodeUids)
```

[Разбор связанной реализации](symbols-0420.md#sym-419764)

Комментарий исходника

```
This function will create the SkeletalMeshFactoryNode and all necessary UInterchangeSkeletalMeshLodDataNode nodes.
It will also process/parse all input nodes into the created UInterchangeSkeletalMeshLodDataNode nodes, and will also generate the Transforms that should be used for Mesh acquisitions.
@param NodeUids - NodeUid Can be Mesh(Mesh/LODContainer/Bundle) or MeshInstance (SceneNode instantiating a Mesh).
```

<a id="sym-420156"></a>

## UInterchangeGenericMeshPipeline::PostImportSkeletalMesh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 396 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::PostImportSkeletalMesh(UObject * CreatedAsset,const UInterchangeFactoryBaseNode * FactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419767)

Комментарий исходника

```
This function will finish creating the skeletalmesh asset
```

<a id="sym-420157"></a>

## UInterchangeGenericMeshPipeline::PostImportPhysicsAssetImport

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 401 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::PostImportPhysicsAssetImport(UObject * CreatedAsset,const UInterchangeFactoryBaseNode * FactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419768)

Комментарий исходника

```
This function will finish creating the physics asset with the skeletalmesh render data
```

<a id="sym-420158"></a>

## UInterchangeGenericMeshPipeline::ImplementUseSourceNameForAssetOptionSkeletalMesh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 405 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::ImplementUseSourceNameForAssetOptionSkeletalMesh(const int32 MeshesImportedNodeCount,const bool bUseSourceNameForAsset,const FString & AssetName)
```

[Разбор связанной реализации](symbols-0420.md#sym-419771)

Комментарий исходника

```
Specialize for skeletalmesh
```

<a id="sym-420159"></a>

## UInterchangeGenericMeshPipeline::ExecutePreImportPipelineStaticMesh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 418 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::ExecutePreImportPipelineStaticMesh()
```

[Разбор связанной реализации](symbols-0420.md#sym-419778)

Комментарий исходника

```
This function will create any skeletalmesh we need to create according to the pipeline options
```

<a id="sym-420160"></a>

## UInterchangeGenericMeshPipeline::ExecutePostFactoryPipelineStaticMesh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 420 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::ExecutePostFactoryPipelineStaticMesh(const UInterchangeBaseNodeContainer * InBaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0420.md#sym-419783)

<a id="sym-420161"></a>

## UInterchangeGenericMeshPipeline::ApplyMeshProperties

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 428 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::ApplyMeshProperties(UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419789)

Комментарий исходника

```
Applies Common mesh properties and LODGroup settings.
```

<a id="sym-420162"></a>

## UInterchangeGenericMeshPipeline::CreateStaticMeshFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 436 · prototype

```
UE_API UInterchangeStaticMeshFactoryNode * UInterchangeGenericMeshPipeline::CreateStaticMeshFactoryNode(const TArray<FString> & NodeUids,const TArray<FString> & CollisionMeshUids={})
```

[Разбор связанной реализации](symbols-0420.md#sym-419790)

Комментарий исходника

```
This function can create a UInterchangeStaticMeshFactoryNode
@param NodeUids: All primary MeshUid references for which the Factory Node is created.
					In case a UInterchangeMeshLODContainerNode the containing UInterchangeMeshNodes won't be part of given Array.
					NodeUid Can be Mesh(Mesh/LODContainer/Bundle) or MeshInstance (SceneNode instantiating a Mesh).
```

<a id="sym-420163"></a>

## UInterchangeGenericMeshPipeline::MakeMeshFactoryNodeUidAndDisplayLabel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 442 · prototype

```
UE_API bool UInterchangeGenericMeshPipeline::MakeMeshFactoryNodeUidAndDisplayLabel(const TArray<FString> & NodeUids,FString & OutFactoryNodeUid,FString & OutFactoryDisplayLabel) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419784)

Комментарий исходника

```
Return a reasonable UID and display label for a new mesh factory node.
* @param NodeUids: NodeUid Can be Mesh(Mesh/LODContainer/Bundle) or MeshInstance (SceneNode instantiating a Mesh).
```

<a id="sym-420164"></a>

## UInterchangeGenericMeshPipeline::GetMeshesInformationFromTranslatedData

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 450 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::GetMeshesInformationFromTranslatedData(const UInterchangeBaseNodeContainer * InBaseNodeContainer,bool & bContainStaticMesh,bool & bContainSkeletalMesh,bool & bContainGeometryCache) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419718)

Комментарий исходника

```
Fill all reference parameter from the translated node found in the container
```

<a id="sym-420165"></a>

## UInterchangeGenericMeshPipeline::ExecutePreImportPipelineGeometryCache

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 461 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::ExecutePreImportPipelineGeometryCache()
```

[Разбор связанной реализации](symbols-0420.md#sym-419543)

Комментарий исходника

```
This function will create any geometry cache we need to create according to the pipeline options
```

<a id="sym-420166"></a>

## UInterchangeGenericMeshPipeline::CreateGeometryCacheFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 470 · prototype

```
UE_API UInterchangeGeometryCacheFactoryNode * UInterchangeGenericMeshPipeline::CreateGeometryCacheFactoryNode(const TArray<FString> & MeshUids)
```

[Разбор связанной реализации](symbols-0420.md#sym-419546)

Комментарий исходника

```
This function can create a UInterchangeGeometryCacheFactoryNode
@param MeshUids - The MeshUids can represent a SceneNode pointing on a MeshNode or directly a MeshNode
```

<a id="sym-420167"></a>

## UInterchangeGenericMeshPipeline::AddMeshesToGeometryCache

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 476 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::AddMeshesToGeometryCache(UInterchangeGeometryCacheFactoryNode * GeometryCacheFactoryNode,const TArray<FString> & NodeUids)
```

[Разбор связанной реализации](symbols-0420.md#sym-419547)

Комментарий исходника

```
This function add all mesh nodes to the geometry cache.
@param NodeUids - Can be a UInterchangeSceneNode or a UInterchangeMeshNode.
```

<a id="sym-420168"></a>

## UInterchangeGenericMeshPipeline::PostLoad

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 483 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::PostLoad()
```

[Разбор связанной реализации](symbols-0420.md#sym-419720)

<a id="sym-420169"></a>

## UInterchangeGenericMeshPipeline::AddToAssemblyPartMeshUidToFactoryNodeTable

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 485 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::AddToAssemblyPartMeshUidToFactoryNodeTable(const FString & MeshNodeUid,UInterchangeMeshFactoryNode * MeshFactoryNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419729)

<a id="sym-420170"></a>

## UInterchangeGenericMeshPipeline::CreateSkeletalMeshFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 496 · prototype

```
UE_API UInterchangeSkeletalMeshFactoryNode * UInterchangeGenericMeshPipeline::CreateSkeletalMeshFactoryNode(const FString & RootJointUid,const TMap<int32,TArray<FString>> & MeshUidsPerLodIndex)
```

[Разбор связанной реализации](symbols-0420.md#sym-419772)

Комментарий исходника

```
This function can create a UInterchangeSkeletalMeshFactoryNode
@param MeshUidsPerLodIndex - The MeshUids can represent a SceneNode pointing on a MeshNode or directly a MeshNode
```

<a id="sym-420171"></a>

## UInterchangeGenericMeshPipeline::CreateSkeletalMeshLodDataNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 500 · prototype

```
UE_API UInterchangeSkeletalMeshLodDataNode * UInterchangeGenericMeshPipeline::CreateSkeletalMeshLodDataNode(const FString & NodeName,const FString & NodeUniqueID,const FString & ParentNodeUniqueID)
```

[Разбор связанной реализации](symbols-0420.md#sym-419773)

Комментарий исходника

```
This function can create a UInterchangeSkeletalMeshLodDataNode which represent the LOD data need by the factory to create a lod mesh
```

<a id="sym-420172"></a>

## UInterchangeGenericMeshPipeline::AddLodDataToSkeletalMesh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 507 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::AddLodDataToSkeletalMesh(const UInterchangeSkeletonFactoryNode * SkeletonFactoryNode,UInterchangeSkeletalMeshFactoryNode * SkeletalMeshFactoryNode,const TMap<int32,TArray<FString>> & NodeUidsPerLodIndex)
```

[Разбор связанной реализации](symbols-0420.md#sym-419774)

Комментарий исходника

```
This function add all lod data node to the skeletal mesh.
@param NodeUidsPerLodIndex - The NodeUids can be a UInterchangeSceneNode or a UInterchangeMeshNode. The scene node can bake each instance of the mesh versus the mesh node will import only the modelled mesh.
```

<a id="sym-420173"></a>

## UInterchangeGenericMeshPipeline::CreateStaticMeshFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 514 · prototype

```
UE_API UInterchangeStaticMeshFactoryNode * UInterchangeGenericMeshPipeline::CreateStaticMeshFactoryNode(const TMap<int32,TArray<FString>> & MeshUidsPerLodIndex,const FString & BaseMeshUid=TEXT (""))
```

[Разбор связанной реализации](symbols-0420.md#sym-419791)

<a id="sym-420174"></a>

## UInterchangeGenericMeshPipeline::FindOrCreateStaticMeshLodDataNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 517 · prototype

```
UE_API UInterchangeStaticMeshLodDataNode * UInterchangeGenericMeshPipeline::FindOrCreateStaticMeshLodDataNode(UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode,const int32 LODIndex)
```

[Разбор связанной реализации](symbols-0420.md#sym-419792)

<a id="sym-420175"></a>

## UInterchangeGenericMeshPipeline::AddLodDataToStaticMesh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 520 · prototype

```
UE_API void UInterchangeGenericMeshPipeline::AddLodDataToStaticMesh(UInterchangeStaticMeshFactoryNode * StaticMeshFactoryNode,const TMap<int32,TArray<FString>> & NodeUidsPerLodIndex)
```

[Разбор связанной реализации](symbols-0420.md#sym-419793)

<a id="sym-420176"></a>

## UInterchangeGenericMeshPipeline::MakeMeshFactoryNodeUidAndDisplayLabel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericMeshPipeline.h, строка 523 · prototype

```
UE_API bool UInterchangeGenericMeshPipeline::MakeMeshFactoryNodeUidAndDisplayLabel(const TMap<int32,TArray<FString>> & MeshUidsPerLodIndex,int32 LodIndex,FString & NewMeshUid,FString & DisplayLabel,const FString & BaseMeshUid)
```

[Разбор связанной реализации](symbols-0420.md#sym-419775)

<a id="sym-420177"></a>

## UInterchangeGenericLevelPipeline::~UInterchangeGenericLevelPipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 42 · prototype

```
UE_API UInterchangeGenericLevelPipeline::~UInterchangeGenericLevelPipeline()
```

[Разбор связанной реализации](symbols-0420.md#sym-419734)

<a id="sym-420178"></a>

## UInterchangeGenericLevelPipeline::AdjustSettingsForContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 77 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

[Разбор связанной реализации](symbols-0420.md#sym-419735)

Комментарий исходника

```
BEGIN UInterchangePipelineBase overrides
```

<a id="sym-420179"></a>

## UInterchangeGenericLevelPipeline::ExecutePipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 81 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * InBaseNodeContainer,const TArray<UInterchangeSourceData * > & InSourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0420.md#sym-419736)

<a id="sym-420180"></a>

## UInterchangeGenericLevelPipeline::ExecutePostImportPipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 82 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0420.md#sym-419750)

<a id="sym-420181"></a>

## UInterchangeGenericLevelPipeline::ExecutePostBroadcastPipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 83 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::ExecutePostBroadcastPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0420.md#sym-419754)

<a id="sym-420182"></a>

## UInterchangeGenericLevelPipeline::CanExecuteOnAnyThread

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 85 · function

```
bool UInterchangeGenericLevelPipeline::CanExecuteOnAnyThread(EInterchangePipelineTask PipelineTask)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–88

```
87 Возвращает true
```

<a id="sym-420183"></a>

## UInterchangeGenericLevelPipeline::ExecuteSceneNodePreImport

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 94 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::ExecuteSceneNodePreImport(const FTransform & GlobalOffsetTransform,const UInterchangeSceneNode * SceneNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419743)

Комментарий исходника

```
PreImport step called for each translated SceneNode.
```

<a id="sym-420184"></a>

## UInterchangeGenericLevelPipeline::ExecuteSceneVariantSetNodePreImport

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 99 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::ExecuteSceneVariantSetNodePreImport(const UInterchangeSceneVariantSetsNode & SceneVariantSetNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419749)

Комментарий исходника

```
PreImport step called for each translated SceneVariantSetNode.
```

<a id="sym-420185"></a>

## UInterchangeGenericLevelPipeline::CreateActorFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 104 · prototype

```
UE_API UInterchangeActorFactoryNode * UInterchangeGenericLevelPipeline::CreateActorFactoryNode(const UInterchangeBaseNode * TranslatedAssetNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419745)

Комментарий исходника

```
Return a new Actor Factory Node to be used for the given SceneNode.
```

<a id="sym-420186"></a>

## UInterchangeGenericLevelPipeline::CreateActorFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 107 · function

```
UInterchangeActorFactoryNode * UInterchangeGenericLevelPipeline::CreateActorFactoryNode(const UInterchangeSceneNode * SceneNode,const UInterchangeBaseNode * TranslatedAssetNode) const
```

Возвращает результат CreateActorFactoryNode с аргументами TranslatedAssetNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает CreateActorFactoryNode(TranslatedAssetNode)
```

<a id="sym-420187"></a>

## UInterchangeGenericLevelPipeline::CreateComponentFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 115 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::CreateComponentFactoryNode(const UInterchangeSceneComponentNode * TranslatedAssetNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419746)

Комментарий исходника

```
Return a new Component Factory Node.
```

<a id="sym-420188"></a>

## UInterchangeGenericLevelPipeline::SetUpFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 120 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::SetUpFactoryNode(UInterchangeActorFactoryNode * ActorFactoryNode,const UInterchangeSceneNode * SceneNode,const UInterchangeBaseNode * TranslatedAssetNode,bool bIsRootJoint=false) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419748)

Комментарий исходника

```
Use to set up the given factory node's attributes after its initialization.
```

<a id="sym-420189"></a>

## UInterchangeGenericLevelPipeline::PopulateSceneNodesPreImport

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 122 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::PopulateSceneNodesPreImport(TArray<UInterchangeSceneNode * > & SceneNodes,TArray<UInterchangeSceneComponentNode * > & SceneComponentNodes) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419739)

<a id="sym-420190"></a>

## UInterchangeGenericLevelPipeline::SetUpComponents

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 128 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::SetUpComponents(UInterchangeActorFactoryNode * ActorFactoryNode,const UInterchangeSceneNode * SceneNode) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419741)

Комментарий исходника

```
Use to set up the given factory node's component's attributes after its initialization.
```

<a id="sym-420191"></a>

## UInterchangeGenericLevelPipeline::SetUpComponentDependencies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 130 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::SetUpComponentDependencies(UInterchangeActorFactoryNode * ActorFactoryNode,const TArray<FString> & SceneComponentUids) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419742)

<a id="sym-420192"></a>

## UInterchangeGenericLevelPipeline::FPostPipelineImportData::AddLevelInstanceActor

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 152 · prototype

```
void UInterchangeGenericLevelPipeline::FPostPipelineImportData::AddLevelInstanceActor(ALevelInstance * LevelInstanceActor,UWorld * ReferenceWorld)
```

[Разбор связанной реализации](symbols-0420.md#sym-419755)

<a id="sym-420193"></a>

## UInterchangeGenericLevelPipeline::CacheActiveJointUids

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 162 · prototype

```
UE_API void UInterchangeGenericLevelPipeline::CacheActiveJointUids()
```

[Разбор связанной реализации](symbols-0420.md#sym-419756)

<a id="sym-420194"></a>

## UInterchangeGenericLevelPipeline::CreateActorFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericScenesPipeline.h, строка 168 · prototype

```
void UInterchangeGenericLevelPipeline::CreateActorFactoryNode(const FTransform & GlobalOffsetTransform,const UInterchangeSceneNode * SceneNode,const FString & SkeletalMeshFactoryNodeUid)
```

[Разбор связанной реализации](symbols-0420.md#sym-419744)

<a id="sym-420195"></a>

## UInterchangeGenericTexturePipeline::GetPipelineCategory

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericTexturePipeline.h, строка 24 · prototype

```
UE_API FString UInterchangeGenericTexturePipeline::GetPipelineCategory(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0420.md#sym-419810)

<a id="sym-420196"></a>

## UInterchangeGenericTexturePipeline::AdjustSettingsForContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericTexturePipeline.h, строка 77 · prototype

```
UE_API void UInterchangeGenericTexturePipeline::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

[Разбор связанной реализации](symbols-0420.md#sym-419811)

<a id="sym-420197"></a>

## UInterchangeGenericTexturePipeline::ExecutePipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericTexturePipeline.h, строка 78 · prototype

```
UE_API void UInterchangeGenericTexturePipeline::ExecutePipeline(UInterchangeBaseNodeContainer * InBaseNodeContainer,const TArray<UInterchangeSourceData * > & InSourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0420.md#sym-419815)

<a id="sym-420198"></a>

## UInterchangeGenericTexturePipeline::ExecutePostFactoryPipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericTexturePipeline.h, строка 79 · prototype

```
UE_API void UInterchangeGenericTexturePipeline::ExecutePostFactoryPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0420.md#sym-419816)

<a id="sym-420199"></a>

## UInterchangeGenericTexturePipeline::IsPropertyChangeNeedRefresh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericTexturePipeline.h, строка 83 · prototype

```
UE_API bool UInterchangeGenericTexturePipeline::IsPropertyChangeNeedRefresh(const FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419812)

<a id="sym-420200"></a>

## UInterchangeGenericTexturePipeline::FilterPropertiesFromTranslatedData

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericTexturePipeline.h, строка 85 · prototype

```
UE_API void UInterchangeGenericTexturePipeline::FilterPropertiesFromTranslatedData(UInterchangeBaseNodeContainer * InBaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419813)

<a id="sym-420201"></a>

## UInterchangeGenericTexturePipeline::GetSupportAssetClasses

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericTexturePipeline.h, строка 87 · prototype

```
UE_API void UInterchangeGenericTexturePipeline::GetSupportAssetClasses(TArray<UClass * > & PipelineSupportAssetClasses) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419814)

<a id="sym-420202"></a>

## UInterchangeGenericTexturePipeline::HandleCreationOfTextureFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericTexturePipeline.h, строка 92 · prototype

```
UE_API UInterchangeTextureFactoryNode * UInterchangeGenericTexturePipeline::HandleCreationOfTextureFactoryNode(const UInterchangeTextureNode * TextureNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419817)

<a id="sym-420203"></a>

## UInterchangeGenericTexturePipeline::CreateTextureFactoryNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericTexturePipeline.h, строка 94 · prototype

```
UE_API UInterchangeTextureFactoryNode * UInterchangeGenericTexturePipeline::CreateTextureFactoryNode(const UInterchangeTextureNode * TextureNode,const TSubclassOf<UInterchangeTextureFactoryNode> & FactorySubclass)
```

[Разбор связанной реализации](symbols-0420.md#sym-419818)

<a id="sym-420204"></a>

## UInterchangeGenericTexturePipeline::PostImportTextureAssetImport

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeGenericTexturePipeline.h, строка 96 · prototype

```
UE_API void UInterchangeGenericTexturePipeline::PostImportTextureAssetImport(UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0420.md#sym-419819)

<a id="sym-420205"></a>

## UE::Interchange::CollisionHelper::GetCollisionMeshType

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeLODDataParser.h, строка 20 · prototype

```
TTuple<EInterchangeMeshCollision,FString> UE::Interchange::CollisionHelper::GetCollisionMeshType(TObjectPtr<UInterchangePipelineMeshesUtilities> PipelineMeshesUtilities,const UInterchangeBaseNodeContainer & NodeContainer,const FString & NodeUid,const TArray<FString> & AllNodeUids,bool bImportCollisionAccordingToMeshName)
```

[Разбор связанной реализации](symbols-0420.md#sym-419821)

<a id="sym-420206"></a>

## FInterchangeMeshLODDataParser::FInterchangeMeshLODDataParser

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeLODDataParser.h, строка 80 · prototype

```
FInterchangeMeshLODDataParser::FInterchangeMeshLODDataParser(UInterchangeBaseNodeContainer & InBaseNodeContainer,TMeshFactoryType * InStaticMeshFactoryNode,TObjectPtr<UInterchangePipelineMeshesUtilities> InPipelineMeshesUtilities,UInterchangeGenericMeshPipeline * InGenericMeshPipeline,const FString & InSourceAssetFileName,const FString & InRootJointNodeUid=TEXT (""),const FString & InSkeletonFactoryNodeUid=TEXT (""),const bool InbUseTimeZeroAsBindPose=false)
```

[Разбор связанной реализации](symbols-0420.md#sym-419826)

<a id="sym-420207"></a>

## FInterchangeMeshLODDataParser::ProcessNodeUids

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeLODDataParser.h, строка 96 · prototype

```
void FInterchangeMeshLODDataParser::ProcessNodeUids(const TArray<FString> & RenderNodeUids,const TArray<FString> & CollisionMeshUids={})
```

[Разбор связанной реализации](symbols-0420.md#sym-419835)

Комментарий исходника

```
Note Regarding CollisionMeshUids:
		-If bImportCollision:=false	=> we ignore the CollisionMeshUids array
		-If bImportCollision:=true:
				--If bImportCollisionAccordingToMeshName:=true	=> we add the CollisionMeshUids as Collisions
				--If bImportCollisionAccordingToMeshName:=false	=> we add the CollisionMeshUids as RenderMeshes
```

<a id="sym-420208"></a>

## FInterchangeMeshLODDataParser::GetUniqueMeshUids

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeLODDataParser.h, строка 98 · function

```
TSet<FString> FInterchangeMeshLODDataParser::GetUniqueMeshUids() const
```

AST · строки 98–98

```
98 Возвращает UniqueMeshUids
```

<a id="sym-420209"></a>

## FInterchangeMeshLODDataParser::CreateMeshLodDataNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeLODDataParser.h, строка 102 · prototype

```
void FInterchangeMeshLODDataParser::CreateMeshLodDataNode(const int32 LODIndex)
```

[Разбор связанной реализации](symbols-0420.md#sym-419827)

<a id="sym-420210"></a>

## FInterchangeMeshLODDataParser::GetMeshLodDataNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeLODDataParser.h, строка 103 · prototype

```
TLODDataNodeType * FInterchangeMeshLODDataParser::GetMeshLodDataNode(const int32 MappedLODIndex)
```

[Разбор связанной реализации](symbols-0420.md#sym-419828)

<a id="sym-420211"></a>

## FInterchangeMeshLODDataParser::LogWarning

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeLODDataParser.h, строка 104 · prototype

```
void FInterchangeMeshLODDataParser::LogWarning(const FText & Text)
```

[Разбор связанной реализации](symbols-0420.md#sym-419829)

<a id="sym-420212"></a>

## FInterchangeMeshLODDataParser::ProcessCollision

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeLODDataParser.h, строка 106 · prototype

```
void FInterchangeMeshLODDataParser::ProcessCollision(const FString & NodeUid,UInterchangeStaticMeshLodDataNode * LodDataNode,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0420.md#sym-419830)

<a id="sym-420213"></a>

## FInterchangeMeshLODDataParser::ProcessNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeLODDataParser.h, строка 112 · prototype

```
void FInterchangeMeshLODDataParser::ProcessNode(const UInterchangeBaseNode * BaseNode,const FTransform & MeshTransform,const UInterchangeSceneNode * CurrentTransformNode,const int32 LODIndex,bool bProcessAsSubMesh,bool bProcessAsCollision)
```

[Разбор связанной реализации](symbols-0420.md#sym-419831)

Комментарий исходника

```
bProcessAsSubMesh:= such as Mesh of a MeshLODContainerNode/MeshBundle/ISMComponentNode
					we track these, as the ones flagged as sub mesh do not need to be configured via TargetNodes and the AssemblyParts do not need to be set either.
```

<a id="sym-420214"></a>

## FInterchangeMeshLODDataParser::PreProcess

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeLODDataParser.h, строка 115 · prototype

```
void FInterchangeMeshLODDataParser::PreProcess(const TArray<FString> & NodeUids)
```

[Разбор связанной реализации](symbols-0420.md#sym-419833)

Комментарий исходника

```
Parses All nodes to identify used LODIndices, sets up OriginalToCompactLODIndexMap, and creates all MeshLodDataNodes.
```

<a id="sym-420215"></a>

## FInterchangeMeshLODDataParser::FindAllAvailableLODIndices

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeLODDataParser.h, строка 116 · prototype

```
void FInterchangeMeshLODDataParser::FindAllAvailableLODIndices(const UInterchangeBaseNode * BaseNode,TSet<int32> & AvailableLODIndices)
```

[Разбор связанной реализации](symbols-0420.md#sym-419834)

<a id="sym-420216"></a>

## GetTypeHash

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 22 · prototype

```
uint32 GetTypeHash(EInterchangeMaterialXSettings Key)
```

[Разбор связанной реализации](symbols-0420.md#sym-419865)

<a id="sym-420217"></a>

## operator ==

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 24 · prototype

```
bool operator ==(EInterchangeMaterialXSettings Lhs,EInterchangeMaterialXSettings Rhs)
```

[Разбор связанной реализации](symbols-0420.md#sym-419866)

<a id="sym-420218"></a>

## UMaterialXPipelineSettings::UMaterialXPipelineSettings

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 32 · prototype

```
UE_API UMaterialXPipelineSettings::UMaterialXPipelineSettings()
```

[Разбор связанной реализации](symbols-0420.md#sym-419852)

<a id="sym-420219"></a>

## UMaterialXPipelineSettings::AreRequiredPackagesLoaded

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 34 · prototype

```
UE_API bool UMaterialXPipelineSettings::AreRequiredPackagesLoaded()
```

[Разбор связанной реализации](symbols-0420.md#sym-419857)

<a id="sym-420220"></a>

## UMaterialXPipelineSettings::GetAssetPathString

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 36 · prototype

```
UE_API FString UMaterialXPipelineSettings::GetAssetPathString(EInterchangeMaterialXSettings EnumType) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419860)

<a id="sym-420221"></a>

## UMaterialXPipelineSettings::GetAssetPathString

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 39 · function

```
FString UMaterialXPipelineSettings::GetAssetPathString(EnumT EnumValue) const
```

AST · строки 39–48

```
41 Операция — static_assert(std::is_same_v<EnumT, EInterchangeMaterialXShaders> || std::is_same_v<EnumT, EInterchangeMaterialXBSDF> || std::is_same_v<EnumT, EInterchangeMaterialXEDF> || std::is_same_v<EnumT, EInterchangeMaterialXVDF>, "Enum type not supported");
47 Возвращает GetAssetPathString(EInterchangeMaterialXSettings{ TInPlaceType<EnumT>{}, EnumValue })
```

<a id="sym-420222"></a>

## UMaterialXPipelineSettings::InitPredefinedAssets

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 64 · prototype

```
UE_API void UMaterialXPipelineSettings::InitPredefinedAssets()
```

[Разбор связанной реализации](symbols-0420.md#sym-419859)

Комментарий исходника

```
Init the Predefined with Substrate assets, since the default value is set in BaseInterchange.ini and we have no way in the config file to conditionally init a property
```

<a id="sym-420223"></a>

## UMaterialXPipelineSettings::ShouldFilterAssets

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 72 · prototype

```
UE_API bool UMaterialXPipelineSettings::ShouldFilterAssets(UMaterialFunction * Asset,const TSet<FName> & Inputs,const TSet<FName> & Outputs)
```

[Разбор связанной реализации](symbols-0420.md#sym-419862)

<a id="sym-420224"></a>

## UMaterialXPipelineSettings::ToEnumKey

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 74 · prototype

```
UE_API EInterchangeMaterialXSettings UMaterialXPipelineSettings::ToEnumKey(uint8 EnumType,uint8 EnumValue)
```

[Разбор связанной реализации](symbols-0420.md#sym-419863)

<a id="sym-420225"></a>

## UMaterialXPipelineSettings::ToEnumKey

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 77 · function

```
EInterchangeMaterialXSettings UMaterialXPipelineSettings::ToEnumKey(EnumT EnumValue)
```

AST · строки 77–86

```
79 Операция — static_assert(std::is_same_v<EnumT, EInterchangeMaterialXShaders> || std::is_same_v<EnumT, EInterchangeMaterialXBSDF> || std::is_same_v<EnumT, EInterchangeMaterialXEDF> || std::is_same_v<EnumT, EInterchangeMaterialXVDF>, "Enum type not supported");
85 Возвращает EInterchangeMaterialXSettings{ TInPlaceType<EnumT>{}, EnumValue }
```

<a id="sym-420226"></a>

## UInterchangeMaterialXPipeline::UInterchangeMaterialXPipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 100 · prototype

```
UE_API UInterchangeMaterialXPipeline::UInterchangeMaterialXPipeline()
```

[Разбор связанной реализации](symbols-0420.md#sym-419853)

<a id="sym-420227"></a>

## UInterchangeMaterialXPipeline::AdjustSettingsForContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 116 · prototype

```
UE_API void UInterchangeMaterialXPipeline::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

[Разбор связанной реализации](symbols-0420.md#sym-419854)

<a id="sym-420228"></a>

## UInterchangeMaterialXPipeline::ExecutePipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 117 · prototype

```
UE_API void UInterchangeMaterialXPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0420.md#sym-419855)

<a id="sym-420229"></a>

## UInterchangeMaterialXPipeline::CanExecuteOnAnyThread

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeMaterialXPipeline.h, строка 119 · function

```
bool UInterchangeMaterialXPipeline::CanExecuteOnAnyThread(EInterchangePipelineTask PipelineTask)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–123

```
122 Возвращает true
```

<a id="sym-420230"></a>

## UE::Interchange::PipelineHelper::ShowModalDialog

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineHelper.h, строка 13 · prototype

```
void UE::Interchange::PipelineHelper::ShowModalDialog(TSharedRef<SInterchangeBaseConflictWidget> ConflictWidget,const FText & Title,const FVector2D & WindowSize)
```

[Разбор связанной реализации](symbols-0420.md#sym-419867)

<a id="sym-420231"></a>

## UE::Interchange::PipelineHelper::FillSubPathFromSourceNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineHelper.h, строка 16 · prototype

```
bool UE::Interchange::PipelineHelper::FillSubPathFromSourceNode(UInterchangeFactoryBaseNode * FactoryNode,const UInterchangeSourceNode * SourceNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419868)

Комментарий исходника

```
Fills in the FactoryNode's SubPath custom attribute with the SourceNode's sub path prefixes and suffixes
```

<a id="sym-420232"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInterchangePipelineMeshesUtilities,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-420233"></a>

## FInterchangeMeshInstance::FInterchangeMeshInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 33 · function

```
FInterchangeMeshInstance::FInterchangeMeshInstance()
```

AST · строки 33–42

```
34 Инициализирует — : bReferenceSkinnedMesh(false) , bReferenceMorphTarget(false) , bHasMorphTargets(false) , bIsGeometryCache(false) , bHasTransformAnimationTrack(false) , bIsVisible(false) , InstancingNode(nullptr)
41 Пустое тело функции.
```

<a id="sym-420234"></a>

## FInterchangeMeshInstance::IsNestedInSkeleton

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 77 · prototype

```
bool FInterchangeMeshInstance::IsNestedInSkeleton() const
```

[Разбор связанной реализации](symbols-0420.md#sym-419875)

Комментарий исходника

```
Returns true if this mesh instance is instanced from a Joint node (i.e. part of a skeleton)
```

<a id="sym-420235"></a>

## FInterchangeMeshInstance::DoNotInstantiateInLevel

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 80 · prototype

```
bool FInterchangeMeshInstance::DoNotInstantiateInLevel() const
```

[Разбор связанной реализации](symbols-0420.md#sym-419876)

Комментарий исходника

```
Returns true if the associated SceneNode is flagged as DoNotInstantiateInLevel.
```

<a id="sym-420236"></a>

## FInterchangeMeshGeometry::FInterchangeMeshGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 91 · function

```
FInterchangeMeshGeometry::FInterchangeMeshGeometry()
```

AST · строки 91–103

```
92 Инициализирует — : BaseNode(nullptr) , bIsReferencedBySkeleton(false) , bHasTransformAnimationTrack(false) , bIsMorphTarget(false) , bIsSkinnedMesh(false) , bHasMorphTargetDependencies(false) , bHasSkeletonDependencies(false) , bHasAssemblyPartDependencies(false) , AssemblyPartDependenciesArray() , AllUnderlyingMeshNodeUidsArray()
102 Пустое тело функции.
```

<a id="sym-420237"></a>

## FInterchangeMeshGeometry::SetupMeshGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 135 · prototype

```
void FInterchangeMeshGeometry::SetupMeshGeometry(const UInterchangeBaseNodeContainer & BaseNodeContainer,const UInterchangeBaseNode * InBaseNode)
```

[Разбор связанной реализации](symbols-0420.md#sym-419877)

<a id="sym-420238"></a>

## FInterchangeMeshGeometry::IsMorphTarget

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 137 · prototype

```
bool FInterchangeMeshGeometry::IsMorphTarget() const
```

[Разбор связанной реализации](symbols-0420.md#sym-419878)

<a id="sym-420239"></a>

## FInterchangeMeshGeometry::IsSkinnedMesh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 138 · function

```
bool FInterchangeMeshGeometry::IsSkinnedMesh() const
```

AST · строки 138–138

```
138 Возвращает bIsSkinnedMesh
```

<a id="sym-420240"></a>

## FInterchangeMeshGeometry::HasMorphTargetDependencies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 139 · function

```
bool FInterchangeMeshGeometry::HasMorphTargetDependencies() const
```

AST · строки 139–139

```
139 Возвращает bHasMorphTargetDependencies
```

<a id="sym-420241"></a>

## FInterchangeMeshGeometry::HasSkeletonDependecies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 140 · function

```
bool FInterchangeMeshGeometry::HasSkeletonDependecies() const
```

AST · строки 140–140

```
140 Возвращает bHasSkeletonDependencies
```

<a id="sym-420242"></a>

## FInterchangeMeshGeometry::HasAssemblyPartDependencies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 141 · function

```
bool FInterchangeMeshGeometry::HasAssemblyPartDependencies() const
```

AST · строки 141–141

```
141 Возвращает bHasAssemblyPartDependencies
```

<a id="sym-420243"></a>

## FInterchangeMeshGeometry::GetAssemblyPartDependencies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 142 · function

```
void FInterchangeMeshGeometry::GetAssemblyPartDependencies(TArray<FString> & AssemblyPartDependencies) const
```

Выполняет присваивание AssemblyPartDependencies из AssemblyPartDependenciesArray. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в AssemblyPartDependencies значение AssemblyPartDependenciesArray
```

<a id="sym-420244"></a>

## FInterchangeMeshGeometry::GetSkeletonRootUid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 144 · prototype

```
FString FInterchangeMeshGeometry::GetSkeletonRootUid(const UInterchangeBaseNodeContainer & BaseNodeContainer,const TArray<FString> & SkeletonRootNodeUids) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419879)

<a id="sym-420245"></a>

## FInterchangeMeshGeometry::ParseMeshOrLODContainerNode

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 152 · prototype

```
T FInterchangeMeshGeometry::ParseMeshOrLODContainerNode(const UInterchangeBaseNodeContainer & BaseNodeContainer,T DefaultValue,TFunctionRef<T (T,T)> HandleConflictFunction,TFunctionRef<T (const UInterchangeMeshNode * MeshNode)> MeshFunction) const
```

Комментарий исходника

```
Helper function to parse/process the above public functions on a UInterchangeMeshnode or UInterchangeMeshLODContainerNode.
```

<a id="sym-420246"></a>

## FInterchangeMeshGeometry::BoolConflictHandler

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 154 · prototype

```
bool FInterchangeMeshGeometry::BoolConflictHandler(bool bLeft,bool bRight)
```

[Разбор связанной реализации](symbols-0420.md#sym-419882)

<a id="sym-420247"></a>

## FInterchangeMeshGeometry::StringConflictHandler

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 158 · prototype

```
FString FInterchangeMeshGeometry::StringConflictHandler(const FString & Left,const FString & Right)
```

[Разбор связанной реализации](symbols-0420.md#sym-419883)

Комментарий исходника

```
Used for handling SkeletonRootUid conflicts, which shouldn't happen.
```

<a id="sym-420248"></a>

## FInterchangeMeshGeometry::SetIsSkinnedMesh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 164 · prototype

```
void FInterchangeMeshGeometry::SetIsSkinnedMesh(const UInterchangeBaseNodeContainer & BaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419884)

Комментарий исходника

```
Helper functions to set values
```

<a id="sym-420249"></a>

## FInterchangeMeshGeometry::SetHasMorphTargetDependencies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 165 · prototype

```
void FInterchangeMeshGeometry::SetHasMorphTargetDependencies(const UInterchangeBaseNodeContainer & BaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419886)

<a id="sym-420250"></a>

## FInterchangeMeshGeometry::SetHasSkeletonDependecies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 166 · prototype

```
void FInterchangeMeshGeometry::SetHasSkeletonDependecies(const UInterchangeBaseNodeContainer & BaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419888)

<a id="sym-420251"></a>

## FInterchangeMeshGeometry::SetHasAssemblyPartDependencies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 167 · prototype

```
void FInterchangeMeshGeometry::SetHasAssemblyPartDependencies(const UInterchangeBaseNodeContainer & BaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419890)

<a id="sym-420252"></a>

## FInterchangeMeshGeometry::SetAssemblyPartDependencies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 168 · prototype

```
void FInterchangeMeshGeometry::SetAssemblyPartDependencies(const UInterchangeBaseNodeContainer & BaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419892)

<a id="sym-420253"></a>

## FInterchangePipelineMeshesUtilitiesContext::FInterchangePipelineMeshesUtilitiesContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 189 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FInterchangePipelineMeshesUtilitiesContext::FInterchangePipelineMeshesUtilitiesContext()
```

Явное объявление · строки 189–189

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420254"></a>

## FInterchangePipelineMeshesUtilitiesContext::FInterchangePipelineMeshesUtilitiesContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 190 · prototype

```
FInterchangePipelineMeshesUtilitiesContext::FInterchangePipelineMeshesUtilitiesContext(const FInterchangePipelineMeshesUtilitiesContext &)
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420255"></a>

## FInterchangePipelineMeshesUtilitiesContext::FInterchangePipelineMeshesUtilitiesContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 191 · prototype

```
FInterchangePipelineMeshesUtilitiesContext::FInterchangePipelineMeshesUtilitiesContext(FInterchangePipelineMeshesUtilitiesContext &&)
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420256"></a>

## FInterchangePipelineMeshesUtilitiesContext::operator =

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 192 · prototype

```
FInterchangePipelineMeshesUtilitiesContext & FInterchangePipelineMeshesUtilitiesContext::operator =(const FInterchangePipelineMeshesUtilitiesContext &)
```

Явное объявление · строки 192–192

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-420257"></a>

## FInterchangePipelineMeshesUtilitiesContext::operator =

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 193 · prototype

```
FInterchangePipelineMeshesUtilitiesContext & FInterchangePipelineMeshesUtilitiesContext::operator =(FInterchangePipelineMeshesUtilitiesContext &&)
```

Явное объявление · строки 193–193

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-420258"></a>

## FInterchangePipelineMeshesUtilitiesContext::IsStaticMeshInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 248 · prototype

```
bool FInterchangePipelineMeshesUtilitiesContext::IsStaticMeshInstance(const FInterchangeMeshInstance & MeshInstance,UInterchangeBaseNodeContainer * BaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419895)

<a id="sym-420259"></a>

## FInterchangePipelineMeshesUtilitiesContext::IsSkeletalMeshInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 249 · prototype

```
bool FInterchangePipelineMeshesUtilitiesContext::IsSkeletalMeshInstance(const FInterchangeMeshInstance & MeshInstance,UInterchangeBaseNodeContainer * BaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419896)

<a id="sym-420260"></a>

## FInterchangePipelineMeshesUtilitiesContext::IsGeometryCacheInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 250 · prototype

```
bool FInterchangePipelineMeshesUtilitiesContext::IsGeometryCacheInstance(const FInterchangeMeshInstance & MeshInstance)
```

[Разбор связанной реализации](symbols-0420.md#sym-419897)

<a id="sym-420261"></a>

## FInterchangePipelineMeshesUtilitiesContext::IsStaticMeshGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 251 · prototype

```
bool FInterchangePipelineMeshesUtilitiesContext::IsStaticMeshGeometry(const FInterchangeMeshGeometry & MeshGeometry)
```

[Разбор связанной реализации](symbols-0420.md#sym-419898)

<a id="sym-420262"></a>

## FInterchangePipelineMeshesUtilitiesContext::IsSkeletalMeshGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 252 · prototype

```
bool FInterchangePipelineMeshesUtilitiesContext::IsSkeletalMeshGeometry(const FInterchangeMeshGeometry & MeshGeometry)
```

[Разбор связанной реализации](symbols-0420.md#sym-419899)

<a id="sym-420263"></a>

## FInterchangePipelineMeshesUtilitiesContext::IsGeometryCacheGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 253 · prototype

```
bool FInterchangePipelineMeshesUtilitiesContext::IsGeometryCacheGeometry(const FInterchangeMeshGeometry & MeshGeometry)
```

[Разбор связанной реализации](symbols-0420.md#sym-419900)

<a id="sym-420264"></a>

## FInterchangePipelineMeshesUtilitiesContext::IsSkeletalMeshInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 256 · function

```
bool FInterchangePipelineMeshesUtilitiesContext::IsSkeletalMeshInstance(const FInterchangeMeshInstance & MeshInstance,UInterchangeBaseNodeContainer * BaseNodeContainer,bool & bOutIsStaticMeshNestedInSkeleton)
```

AST · строки 256–260

```
258 Записывает в bOutIsStaticMeshNestedInSkeleton значение false
259 Возвращает IsSkeletalMeshInstance(MeshInstance, BaseNodeContainer)
```

<a id="sym-420265"></a>

## UInterchangePipelineMeshesUtilities::CreateInterchangePipelineMeshesUtilities

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 273 · prototype

```
UE_API UInterchangePipelineMeshesUtilities * UInterchangePipelineMeshesUtilities::CreateInterchangePipelineMeshesUtilities(UInterchangeBaseNodeContainer * BaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419902)

Комментарий исходника

```
Create an instance of UInterchangePipelineMeshesUtilities.
```

<a id="sym-420266"></a>

## UInterchangePipelineMeshesUtilities::GetAllMeshInstanceUids

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 279 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::GetAllMeshInstanceUids(TArray<FString> & MeshInstanceUids) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419910)

Комментарий исходника

```
Get the unique IDs of all mesh instances.
```

<a id="sym-420267"></a>

## UInterchangePipelineMeshesUtilities::IterateAllMeshInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 284 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::IterateAllMeshInstance(TFunctionRef<void (const FInterchangeMeshInstance &)> IterationLambda) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419911)

Комментарий исходника

```
Iterate over all mesh instances.
```

<a id="sym-420268"></a>

## UInterchangePipelineMeshesUtilities::GetAllSkinnedMeshInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 290 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::GetAllSkinnedMeshInstance(TArray<FString> & MeshInstanceUids) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419912)

Комментарий исходника

```
Get the unique IDs of all skinned mesh instances.
```

<a id="sym-420269"></a>

## UInterchangePipelineMeshesUtilities::IterateAllSkinnedMeshInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 295 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::IterateAllSkinnedMeshInstance(TFunctionRef<void (const FInterchangeMeshInstance &)> IterationLambda) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419913)

Комментарий исходника

```
Iterate over all skinned mesh instances.
```

<a id="sym-420270"></a>

## UInterchangePipelineMeshesUtilities::GetAllStaticMeshInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 301 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::GetAllStaticMeshInstance(TArray<FString> & MeshInstanceUids,const bool bAllowNotVisibles=true) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419914)

Комментарий исходника

```
Get the unique IDs of all static mesh instances.
```

<a id="sym-420271"></a>

## UInterchangePipelineMeshesUtilities::IterateAllStaticMeshInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 306 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::IterateAllStaticMeshInstance(TFunctionRef<void (const FInterchangeMeshInstance &)> IterationLambda) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419915)

Комментарий исходника

```
Iterate over all static mesh instances.
```

<a id="sym-420272"></a>

## UInterchangePipelineMeshesUtilities::GetAllGeometryCacheInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 312 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::GetAllGeometryCacheInstance(TArray<FString> & MeshInstanceUids) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419916)

Комментарий исходника

```
Get the unique IDs of all geometry cache instances.
```

<a id="sym-420273"></a>

## UInterchangePipelineMeshesUtilities::IterateAllGeometryCacheInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 317 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::IterateAllGeometryCacheInstance(TFunctionRef<void (const FInterchangeMeshInstance &)> IterationLambda) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419917)

Комментарий исходника

```
Iterate over all geometry cache instances.
```

<a id="sym-420274"></a>

## UInterchangePipelineMeshesUtilities::GetAllMeshGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 323 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::GetAllMeshGeometry(TArray<FString> & MeshGeometryUids) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419918)

Комментарий исходника

```
Get the unique IDs of all mesh geometry.
```

<a id="sym-420275"></a>

## UInterchangePipelineMeshesUtilities::IterateAllMeshGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 328 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::IterateAllMeshGeometry(TFunctionRef<void (const FInterchangeMeshGeometry &)> IterationLambda) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419919)

Комментарий исходника

```
Iterate over all mesh geometry.
```

<a id="sym-420276"></a>

## UInterchangePipelineMeshesUtilities::GetAllSkinnedMeshGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 334 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::GetAllSkinnedMeshGeometry(TArray<FString> & MeshGeometryUids) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419920)

Комментарий исходника

```
Get the unique IDs of all skinned mesh geometry.
```

<a id="sym-420277"></a>

## UInterchangePipelineMeshesUtilities::IterateAllSkinnedMeshGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 339 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::IterateAllSkinnedMeshGeometry(TFunctionRef<void (const FInterchangeMeshGeometry &)> IterationLambda) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419921)

Комментарий исходника

```
Iterate over all skinned mesh geometry.
```

<a id="sym-420278"></a>

## UInterchangePipelineMeshesUtilities::GetAllStaticMeshGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 345 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::GetAllStaticMeshGeometry(TArray<FString> & MeshGeometryUids) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419922)

Комментарий исходника

```
Get the unique IDs of all static mesh geometry.
```

<a id="sym-420279"></a>

## UInterchangePipelineMeshesUtilities::IterateAllStaticMeshGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 350 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::IterateAllStaticMeshGeometry(TFunctionRef<void (const FInterchangeMeshGeometry &)> IterationLambda) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419923)

Комментарий исходника

```
Iterate over all static mesh geometry.
```

<a id="sym-420280"></a>

## UInterchangePipelineMeshesUtilities::GetAllGeometryCacheGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 356 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::GetAllGeometryCacheGeometry(TArray<FString> & MeshGeometryUids) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419924)

Комментарий исходника

```
Get the unique IDs of all geometry cache geometry.
```

<a id="sym-420281"></a>

## UInterchangePipelineMeshesUtilities::IterateAllGeometryCacheGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 361 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::IterateAllGeometryCacheGeometry(TFunctionRef<void (const FInterchangeMeshGeometry &)> IterationLambda) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419925)

Комментарий исходника

```
Iterate over all geometry cache geometry.
```

<a id="sym-420282"></a>

## UInterchangePipelineMeshesUtilities::GetAllMeshGeometryNotInstanced

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 367 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::GetAllMeshGeometryNotInstanced(TArray<FString> & MeshGeometryUids) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419926)

Комментарий исходника

```
Get the unique IDs of all non-instanced mesh geometry.
```

<a id="sym-420283"></a>

## UInterchangePipelineMeshesUtilities::IterateAllMeshGeometryNotIntanced

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 372 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::IterateAllMeshGeometryNotIntanced(TFunctionRef<void (const FInterchangeMeshGeometry &)> IterationLambda) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419927)

Комментарий исходника

```
Iterate over all non-instanced mesh geometry.
```

<a id="sym-420284"></a>

## UInterchangePipelineMeshesUtilities::IsValidMeshInstanceUid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 378 · prototype

```
UE_API bool UInterchangePipelineMeshesUtilities::IsValidMeshInstanceUid(const FString & MeshInstanceUid) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419928)

Комментарий исходника

```
Return true if there is an existing FInterchangeMeshInstance that matches the MeshInstanceUid key.
```

<a id="sym-420285"></a>

## UInterchangePipelineMeshesUtilities::GetMeshInstanceByUid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 384 · prototype

```
UE_API const FInterchangeMeshInstance & UInterchangePipelineMeshesUtilities::GetMeshInstanceByUid(const FString & MeshInstanceUid) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419929)

Комментарий исходника

```
Get the instanced mesh from the unique ID.
```

<a id="sym-420286"></a>

## UInterchangePipelineMeshesUtilities::IsValidMeshGeometryUid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 390 · prototype

```
UE_API bool UInterchangePipelineMeshesUtilities::IsValidMeshGeometryUid(const FString & MeshGeometryUid) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419930)

Комментарий исходника

```
Return true if there is an existing FInterchangeMeshGeometry that matches the MeshInstanceUid key.
```

<a id="sym-420287"></a>

## UInterchangePipelineMeshesUtilities::GetMeshGeometryByUid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 396 · prototype

```
UE_API const FInterchangeMeshGeometry & UInterchangePipelineMeshesUtilities::GetMeshGeometryByUid(const FString & MeshGeometryUid) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419931)

Комментарий исходника

```
Get the geometry mesh from the unique ID.
```

<a id="sym-420288"></a>

## UInterchangePipelineMeshesUtilities::GetAllMeshInstanceUidsUsingMeshGeometryUid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 402 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::GetAllMeshInstanceUidsUsingMeshGeometryUid(const FString & MeshGeometryUid,TArray<FString> & MeshInstanceUids) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419932)

Комментарий исходника

```
Get all instanced mesh UIDs that use the mesh geometry unique ID.
```

<a id="sym-420289"></a>

## UInterchangePipelineMeshesUtilities::IterateAllMeshInstanceUsingMeshGeometry

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 407 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::IterateAllMeshInstanceUsingMeshGeometry(const FString & MeshGeometryUid,TFunctionRef<void (const FInterchangeMeshInstance &)> IterationLambda) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419933)

Комментарий исходника

```
Iterate over all instanced mesh UIDs that use the mesh geometry unique ID.
```

<a id="sym-420290"></a>

## UInterchangePipelineMeshesUtilities::GetCombinedSkinnedMeshInstances

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 416 · prototype

```
UE_API void UInterchangePipelineMeshesUtilities::GetCombinedSkinnedMeshInstances(TMap<FString,TArray<FString>> & OutMeshInstanceUidsPerSkeletonRootUid,bool bUseSingleBoneForConvertedMeshes=false,bool bVisibleOnly=false) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419934)

Комментарий исходника

```
Return a list of skinned FInterchangeMeshInstance UIDs that can be combined together.
We cannot create a skinned mesh that has multiple skeleton root nodes. This function returns a combined MeshInstance per skeleton roots.

@Param bUseSingleBoneForConvertedMeshes - If true, the skeleton roots assigned to non-skinned meshes will be using a single bone. Otherwise, the skeleton will follow the hierarchy scene node hierarchy.
@Param bVisibleOnly - If true, invisible meshes will be ignored
```

<a id="sym-420291"></a>

## UInterchangePipelineMeshesUtilities::GetMeshInstanceSkeletonRootUid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 424 · prototype

```
UE_API FString UInterchangePipelineMeshesUtilities::GetMeshInstanceSkeletonRootUid(const FString & MeshInstanceUid) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419935)

Комментарий исходника

```
Return the skeleton root node UID. This is the UID for a UInterchangeSceneNode that has a "Joint" specialized type.
Return an empty string if the MeshInstanceUid parameter points to nothing.
```

<a id="sym-420292"></a>

## UInterchangePipelineMeshesUtilities::GetMeshInstanceSkeletonRootUid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 426 · prototype

```
UE_API FString UInterchangePipelineMeshesUtilities::GetMeshInstanceSkeletonRootUid(const FInterchangeMeshInstance & MeshInstance) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419936)

<a id="sym-420293"></a>

## UInterchangePipelineMeshesUtilities::GetMeshGeometrySkeletonRootUid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 433 · prototype

```
UE_API FString UInterchangePipelineMeshesUtilities::GetMeshGeometrySkeletonRootUid(const FString & MeshGeometryUid) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419937)

Комментарий исходника

```
Return the skeleton root node UID. This is the UID for a UInterchangeSceneNode that has a "Joint" specialized type.
Return an empty string if the MeshGeometryUid parameter points to nothing.
```

<a id="sym-420294"></a>

## UInterchangePipelineMeshesUtilities::GetMeshGeometrySkeletonRootUid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 435 · prototype

```
UE_API FString UInterchangePipelineMeshesUtilities::GetMeshGeometrySkeletonRootUid(const FInterchangeMeshGeometry & MeshGeometry) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419938)

<a id="sym-420295"></a>

## UInterchangePipelineMeshesUtilities::HasAssemblyMeshDependencies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 440 · prototype

```
UE_API bool UInterchangePipelineMeshesUtilities::HasAssemblyMeshDependencies() const
```

[Разбор связанной реализации](symbols-0420.md#sym-419939)

Комментарий исходника

```
Returns true if there are nanite assembly mesh-to-mesh dependencies specified by the input meshes.
```

<a id="sym-420296"></a>

## UInterchangePipelineMeshesUtilities::IsAssemblyMeshUid

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 445 · prototype

```
UE_API bool UInterchangePipelineMeshesUtilities::IsAssemblyMeshUid(const FString & MeshUid) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419940)

Комментарий исходника

```
Returns true if the given mesh uid is the base or part mesh of a nanite assembly.
```

<a id="sym-420297"></a>

## UInterchangePipelineMeshesUtilities::SetContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 449 · function

```
void UInterchangePipelineMeshesUtilities::SetContext(const FInterchangePipelineMeshesUtilitiesContext & Context) const
```

Выполняет присваивание CurrentDataContext из Context. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 449–452

```
451 Записывает в CurrentDataContext значение Context
```

<a id="sym-420298"></a>

## UE::Interchange::MeshesUtilities::ApplySlotMaterialDependencies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 473 · function

```
void UE::Interchange::MeshesUtilities::ApplySlotMaterialDependencies(T & FactoryNode,const TMap<FString,FString> & SlotMaterialDependencies,const UInterchangeBaseNodeContainer & NodeContainer,TMap<FString,FString> * ExistingSlotMaterialDependenciesPtr)
```

AST · строки 473–535

```
478 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::MeshesUtilities::ApplySlotMaterialDependencies)
480 Объявляет — bool bKeepSectionsSeparate = false;
481 Объявляет — int32 IndexCounter = 0;
482 Если (ExistingSlotMaterialDependenciesPtr)
484   Вызывает FactoryNode.GetCustomKeepSectionsSeparate(bKeepSectionsSeparate)
485   Записывает в IndexCounter значение ExistingSlotMaterialDependenciesPtr->Num()
487 Перебор — for (const TPair<FString, FString>& SlotMaterialDependency : SlotMaterialDependencies)
489   Объявляет — FString NewSlotName = SlotMaterialDependency.Key;
490   Если (bKeepSectionsSeparate && ExistingSlotMaterialDependenciesPtr)
492     Если (ExistingSlotMaterialDependenciesPtr->Contains(NewSlotName))
494       Обновляет NewSlotName операцией += с TEXT("_Section") + FString::FromInt(IndexCounter)
496     Вызывает ExistingSlotMaterialDependenciesPtr->Add(NewSlotName, SlotMaterialDependency.Value)
497     Операция — IndexCounter++
501   Если (NodeContainer.GetNode(SlotMaterialDependency.Value))
503     Объявляет — const FString MaterialFactoryNodeUid = UInterchangeBaseMaterialFactoryNode::GetMaterialFactoryNodeUidFromMaterialNodeUid(SlotMaterialDependency.Value);
504     Вызывает FactoryNode.SetSlotMaterialDependencyUid(NewSlotName, MaterialFactoryNodeUid)
505     Если (UInterchangeBaseMaterialFactoryNode* MaterialFactoryNode = Cast<UInterchangeBaseMaterialFactoryNode>(NodeContainer.GetFactoryNode(MaterialFactoryNodeUid)))
507       Объявляет — bool IsMaterialImportEnabled = true;
508       Вызывает MaterialFactoryNode->GetCustomIsMaterialImportEnabled(IsMaterialImportEnabled)
509       Вызывает MaterialFactoryNode->SetEnabled(IsMaterialImportEnabled)
512       Вызывает FactoryNode.AddFactoryDependencyUid(MaterialFactoryNodeUid)
515   Иначе
519     Если (IsInGameThread())
521       Объявляет — FSoftObjectPath ContentPath{SlotMaterialDependency.Value};
522       Если (ContentPath.IsValid())
524         Вызывает ContentPath.TryLoad()
527     Вызывает FactoryNode.SetSlotMaterialDependencyUid(NewSlotName, SlotMaterialDependency.Value)
531 Если (ExistingSlotMaterialDependenciesPtr)
533   Вызывает ExistingSlotMaterialDependenciesPtr->Append(SlotMaterialDependencies)
```

<a id="sym-420299"></a>

## UE::Interchange::MeshesUtilities::ReorderSlotMaterialDependencies

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 538 · function

```
void UE::Interchange::MeshesUtilities::ReorderSlotMaterialDependencies(T & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 538–624

```
540 Объявляет — TMap<FString, FString> SlotMaterialDependencies;
541 Вызывает FactoryNode.GetSlotMaterialDependencies(SlotMaterialDependencies)
544 Вызывает FactoryNode.ResetSlotMaterialDependencies()
546 Операция — struct FOrderHelper { int32 Index; FString Name; FOrderHelper(int32 InIndex, const FString& InName) : Index(InIndex) , Name(InName) { } }
558 Объявляет — TArray<FOrderHelper> KeyReorder;
559 Вызывает KeyReorder.Reserve(SlotMaterialDependencies.Num())
561 Объявляет — TArray<FString> MissingSuffixMaterialNames;
562 Вызывает MissingSuffixMaterialNames.Reserve(SlotMaterialDependencies.Num())
564 Перебор — for (const TPair<FString, FString>& SlotMaterialDependency : SlotMaterialDependencies)
566   Объявляет — const FString& MaterialName = SlotMaterialDependency.Key;
567   Если (MaterialName.Len() > 6)
569     Объявляет — int32 Offset = MaterialName.Find(TEXT("_SKIN"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
570     Если (Offset != INDEX_NONE)
573       Объявляет — FString SkinXXNumber = MaterialName.Right(MaterialName.Len() - (Offset + 1)).RightChop(4);
574       Если (SkinXXNumber.IsNumeric())
576         Объявляет — int32 TmpIndex = FPlatformString::Atoi(*SkinXXNumber);
577         Если (TmpIndex >= 0)
579           Вызывает KeyReorder.Add(FOrderHelper(TmpIndex, MaterialName))
580           Переходит к следующей итерации — continue;
586   Вызывает MissingSuffixMaterialNames.Add(MaterialName)
589 Вызывает KeyReorder.Sort([](const FOrderHelper& A, const FOrderHelper& B) { if (A.Index == B.Index) { return A.Name < B.Name; } else { return A.Index < B.Index; } })
602 Объявляет — TMap<FString, FString> ReorderedSlotMaterialDependencies;
603 Вызывает ReorderedSlotMaterialDependencies.Reserve(SlotMaterialDependencies.Num())
605 Перебор — for (const FOrderHelper& Element : KeyReorder)
607   Объявляет — const FString& SlotMaterialUid = SlotMaterialDependencies.FindChecked(Element.Name);
608   Вызывает ReorderedSlotMaterialDependencies.Add(Element.Name, SlotMaterialUid)
612 Перебор — for (const FString& MaterialName : MissingSuffixMaterialNames)
614   Объявляет — const FString& SlotMaterialUid = SlotMaterialDependencies.FindChecked(MaterialName);
615   Вызывает ReorderedSlotMaterialDependencies.Add(MaterialName, SlotMaterialUid)
618 Вызывает check(ReorderedSlotMaterialDependencies.Num() == SlotMaterialDependencies.Num())
620 Перебор — for (const TPair<FString, FString>& SlotMaterialDependency : ReorderedSlotMaterialDependencies)
622   Вызывает FactoryNode.SetSlotMaterialDependencyUid(SlotMaterialDependency.Key, SlotMaterialDependency.Value)
```

<a id="sym-420300"></a>

## UE::Interchange::MeshesUtilities::ReorderSlotMaterialDependencies::FOrderHelper::FOrderHelper

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 550 · function

```
UE::Interchange::MeshesUtilities::ReorderSlotMaterialDependencies::FOrderHelper::FOrderHelper(int32 InIndex,const FString & InName)
```

AST · строки 550–555

```
551 Инициализирует — : Index(InIndex) , Name(InName)
553 Пустое тело функции.
```

<a id="sym-420301"></a>

## UE::Interchange::MeshesUtilities::ReorderSlotMaterialDependencies::__anonee06eabb0102

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineMeshesUtilities.h, строка 590 · function

```
UE::Interchange::MeshesUtilities::ReorderSlotMaterialDependencies::__anonee06eabb0102(const FOrderHelper& A, const FOrderHelper& B)
```

Лямбда AST · строки 590–599

```
589 Захват лямбды — []
591 Если (A.Index == B.Index)
593   Возвращает A.Name < B.Name
595 Иначе
597   Возвращает A.Index < B.Index
```

<a id="sym-420302"></a>

## FFortniteMainInterchangePipelineObjectVersion::FFortniteMainInterchangePipelineObjectVersion

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelineObjectVersion.h, строка 9 · prototype

```
FFortniteMainInterchangePipelineObjectVersion::FFortniteMainInterchangePipelineObjectVersion()
```

Явное объявление · строки 9–9

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-420303"></a>

## IInterchangePipelinesModule::Get

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelinesModule.h, строка 24 · function

```
IInterchangePipelinesModule & IInterchangePipelinesModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IInterchangePipelinesModule >( "InterchangePipelines" )
```

<a id="sym-420304"></a>

## IInterchangePipelinesModule::IsAvailable

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangePipelinesModule.h, строка 34 · function

```
bool IInterchangePipelinesModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "InterchangePipelines" )
```

<a id="sym-420305"></a>

## UInterchangeSparseVolumeTexturePipeline::GetPipelineCategory

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeSparseVolumeTexturePipeline.h, строка 24 · prototype

```
UE_API FString UInterchangeSparseVolumeTexturePipeline::GetPipelineCategory(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0420.md#sym-419949)

<a id="sym-420306"></a>

## UInterchangeSparseVolumeTexturePipeline::AdjustSettingsForContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeSparseVolumeTexturePipeline.h, строка 50 · prototype

```
UE_API void UInterchangeSparseVolumeTexturePipeline::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

[Разбор связанной реализации](symbols-0420.md#sym-419950)

<a id="sym-420307"></a>

## UInterchangeSparseVolumeTexturePipeline::ExecutePipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeSparseVolumeTexturePipeline.h, строка 51 · prototype

```
UE_API void UInterchangeSparseVolumeTexturePipeline::ExecutePipeline(UInterchangeBaseNodeContainer * InBaseNodeContainer,const TArray<UInterchangeSourceData * > & InSourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0420.md#sym-419954)

<a id="sym-420308"></a>

## UInterchangeSparseVolumeTexturePipeline::IsPropertyChangeNeedRefresh

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeSparseVolumeTexturePipeline.h, строка 57 · prototype

```
UE_API bool UInterchangeSparseVolumeTexturePipeline::IsPropertyChangeNeedRefresh(const FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419951)

<a id="sym-420309"></a>

## UInterchangeSparseVolumeTexturePipeline::FilterPropertiesFromTranslatedData

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeSparseVolumeTexturePipeline.h, строка 58 · prototype

```
UE_API void UInterchangeSparseVolumeTexturePipeline::FilterPropertiesFromTranslatedData(UInterchangeBaseNodeContainer * InBaseNodeContainer)
```

[Разбор связанной реализации](symbols-0420.md#sym-419952)

<a id="sym-420310"></a>

## UInterchangeSparseVolumeTexturePipeline::GetSupportAssetClasses

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeSparseVolumeTexturePipeline.h, строка 59 · prototype

```
UE_API void UInterchangeSparseVolumeTexturePipeline::GetSupportAssetClasses(TArray<UClass * > & PipelineSupportAssetClasses) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419953)

<a id="sym-420311"></a>

## UGLTFPipelineSettings::ValidateMaterialInstancesAndParameters

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeglTFPipeline.h, строка 30 · prototype

```
UE_API TArray<FString> UGLTFPipelineSettings::ValidateMaterialInstancesAndParameters() const
```

[Разбор связанной реализации](symbols-0420.md#sym-419956)

<a id="sym-420312"></a>

## UGLTFPipelineSettings::BuildMaterialInstance

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeglTFPipeline.h, строка 32 · prototype

```
UE_API UInterchangeMaterialInstanceFactoryNode * UGLTFPipelineSettings::BuildMaterialInstance(UInterchangeBaseNodeContainer * NodeContainer,const UInterchangeShaderGraphNode * ShaderGraphNode,const FString & OldFactoryNodeUId)
```

[Разбор связанной реализации](symbols-0420.md#sym-419959)

<a id="sym-420313"></a>

## UGLTFPipelineSettings::IsMaterialParentsEditible

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeglTFPipeline.h, строка 34 · function

```
bool UGLTFPipelineSettings::IsMaterialParentsEditible()
```

AST · строки 34–34

```
34 Возвращает bMaterialParentsEditible
```

<a id="sym-420314"></a>

## UGLTFPipelineSettings::SetMaterialParentsEditible

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeglTFPipeline.h, строка 35 · function

```
void UGLTFPipelineSettings::SetMaterialParentsEditible(bool bEditible)
```

Выполняет присваивание bMaterialParentsEditible из bEditible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bMaterialParentsEditible значение bEditible
```

<a id="sym-420315"></a>

## UGLTFPipelineSettings::GenerateExpectedParametersList

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeglTFPipeline.h, строка 37 · prototype

```
UE_API TSet<FString> UGLTFPipelineSettings::GenerateExpectedParametersList(const FString & Identifier) const
```

[Разбор связанной реализации](symbols-0420.md#sym-419957)

<a id="sym-420316"></a>

## UInterchangeGLTFPipeline::UInterchangeGLTFPipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeglTFPipeline.h, строка 53 · prototype

```
UE_API UInterchangeGLTFPipeline::UInterchangeGLTFPipeline()
```

[Разбор связанной реализации](symbols-0420.md#sym-419960)

<a id="sym-420317"></a>

## UInterchangeGLTFPipeline::AdjustSettingsForContext

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeglTFPipeline.h, строка 64 · prototype

```
UE_API void UInterchangeGLTFPipeline::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

[Разбор связанной реализации](symbols-0420.md#sym-419961)

<a id="sym-420318"></a>

## UInterchangeGLTFPipeline::ExecutePipeline

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeglTFPipeline.h, строка 65 · prototype

```
UE_API void UInterchangeGLTFPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0420.md#sym-419962)

<a id="sym-420319"></a>

## UInterchangeGLTFPipeline::CanExecuteOnAnyThread

Plugins/Interchange/Runtime/Source/Pipelines/Public/InterchangeglTFPipeline.h, строка 67 · function

```
bool UInterchangeGLTFPipeline::CanExecuteOnAnyThread(EInterchangePipelineTask PipelineTask)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–71

```
70 Возвращает true
```

<a id="sym-420320"></a>

## draco::AnimationSampler::InterpolationToString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 33 · function

```
std::string draco::AnimationSampler::InterpolationToString(SamplerInterpolation value)
```

AST · строки 33–42

```
34 Выбор ветви — switch (value)
35   Ветка SamplerInterpolation::STEP
36     Возвращает "STEP"
37   Ветка SamplerInterpolation::CUBICSPLINE
38     Возвращает "CUBICSPLINE"
39   Ветка default
40     Возвращает "LINEAR"
```

<a id="sym-420321"></a>

## draco::AnimationSampler::AnimationSampler

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 44 · function

```
draco::AnimationSampler::AnimationSampler()
```

AST · строки 44–47

```
45 Инициализирует — : input_index(-1), interpolation_type(SamplerInterpolation::LINEAR), output_index(-1)
47 Пустое тело функции.
```

<a id="sym-420322"></a>

## draco::AnimationSampler::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 49 · function

```
void draco::AnimationSampler::Copy(const AnimationSampler & src)
```

AST · строки 49–53

```
50 Записывает в input_index значение src.input_index
51 Записывает в interpolation_type значение src.interpolation_type
52 Записывает в output_index значение src.output_index
```

<a id="sym-420323"></a>

## draco::AnimationChannel::TransformationToString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 64 · function

```
std::string draco::AnimationChannel::TransformationToString(ChannelTransformation value)
```

AST · строки 64–75

```
65 Выбор ветви — switch (value)
66   Ветка ChannelTransformation::ROTATION
67     Возвращает "rotation"
68   Ветка ChannelTransformation::SCALE
69     Возвращает "scale"
70   Ветка ChannelTransformation::WEIGHTS
71     Возвращает "weights"
72   Ветка default
73     Возвращает "translation"
```

<a id="sym-420324"></a>

## draco::AnimationChannel::AnimationChannel

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 77 · function

```
draco::AnimationChannel::AnimationChannel()
```

AST · строки 77–80

```
78 Инициализирует — : target_index(-1), transformation_type(ChannelTransformation::TRANSLATION), sampler_index(-1)
80 Пустое тело функции.
```

<a id="sym-420325"></a>

## draco::AnimationChannel::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 82 · function

```
void draco::AnimationChannel::Copy(const AnimationChannel & src)
```

AST · строки 82–86

```
83 Записывает в target_index значение src.target_index
84 Записывает в transformation_type значение src.transformation_type
85 Записывает в sampler_index значение src.sampler_index
```

<a id="sym-420326"></a>

## draco::Animation::Animation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 96 · function

```
draco::Animation::Animation()
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-420327"></a>

## draco::Animation::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 98 · prototype

```
void draco::Animation::Copy(const Animation & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-420328"></a>

## draco::Animation::GetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 100 · function

```
const std::string & draco::Animation::GetName() const
```

Границы Ctags · строки 100–100

```
100 Возвращает name_
```

<a id="sym-420329"></a>

## draco::Animation::SetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 101 · function

```
void draco::Animation::SetName(const std::string & name)
```

Выполняет присваивание name_ из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в name_ значение name
```

<a id="sym-420330"></a>

## draco::Animation::NumChannels

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 104 · function

```
int draco::Animation::NumChannels() const
```

Возвращает результат channels_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает channels_.size()
```

<a id="sym-420331"></a>

## draco::Animation::NumSamplers

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 106 · function

```
int draco::Animation::NumSamplers() const
```

Возвращает результат samplers_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает samplers_.size()
```

<a id="sym-420332"></a>

## draco::Animation::NumNodeAnimationData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 108 · function

```
int draco::Animation::NumNodeAnimationData() const
```

Возвращает результат node_animation_data_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает node_animation_data_.size()
```

<a id="sym-420333"></a>

## draco::Animation::GetChannel

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 111 · function

```
AnimationChannel * draco::Animation::GetChannel(int index)
```

AST · строки 111–111

```
111 Возвращает channels_[index].get()
```

<a id="sym-420334"></a>

## draco::Animation::GetChannel

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 112 · function

```
const AnimationChannel * draco::Animation::GetChannel(int index) const
```

AST · строки 112–114

```
113 Возвращает channels_[index].get()
```

<a id="sym-420335"></a>

## draco::Animation::GetSampler

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 116 · function

```
AnimationSampler * draco::Animation::GetSampler(int index)
```

AST · строки 116–116

```
116 Возвращает samplers_[index].get()
```

<a id="sym-420336"></a>

## draco::Animation::GetSampler

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 117 · function

```
const AnimationSampler * draco::Animation::GetSampler(int index) const
```

AST · строки 117–119

```
118 Возвращает samplers_[index].get()
```

<a id="sym-420337"></a>

## draco::Animation::GetNodeAnimationData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 121 · function

```
NodeAnimationData * draco::Animation::GetNodeAnimationData(int index)
```

AST · строки 121–123

```
122 Возвращает node_animation_data_[index].get()
```

<a id="sym-420338"></a>

## draco::Animation::GetNodeAnimationData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 124 · function

```
const NodeAnimationData * draco::Animation::GetNodeAnimationData(int index) const
```

AST · строки 124–126

```
125 Возвращает node_animation_data_[index].get()
```

<a id="sym-420339"></a>

## draco::Animation::AddNodeAnimationData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 128 · function

```
void draco::Animation::AddNodeAnimationData(std::unique_ptr<NodeAnimationData> node_animation_data)
```

AST · строки 128–131

```
130 Вызывает node_animation_data_.push_back(std::move(node_animation_data))
```

<a id="sym-420340"></a>

## draco::Animation::AddSampler

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 132 · function

```
void draco::Animation::AddSampler(std::unique_ptr<AnimationSampler> sampler)
```

AST · строки 132–134

```
133 Вызывает samplers_.push_back(std::move(sampler))
```

<a id="sym-420341"></a>

## draco::Animation::AddChannel

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/animation.h, строка 135 · function

```
void draco::Animation::AddChannel(std::unique_ptr<AnimationChannel> channel)
```

AST · строки 135–137

```
136 Вызывает channels_.push_back(std::move(channel))
```

<a id="sym-420342"></a>

## draco::KeyframeAnimation::KeyframeAnimation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation.h, строка 34 · prototype

```
draco::KeyframeAnimation::KeyframeAnimation()
```

Реализация для этой записи пока не установлена.

<a id="sym-420343"></a>

## draco::KeyframeAnimation::SetTimestamps

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation.h, строка 39 · prototype

```
bool draco::KeyframeAnimation::SetTimestamps(const std::vector<TimestampType> & timestamp)
```

Комментарий исходника

```
Animation must have only one timestamp attribute.
This function must be called before adding any animation data.
Returns false if timestamp already exists.
```

<a id="sym-420344"></a>

## draco::KeyframeAnimation::AddKeyframes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation.h, строка 48 · prototype

```
int32_t draco::KeyframeAnimation::AddKeyframes(DataType data_type,uint32_t num_components,const std::vector<T> & data)
```

[Разбор связанной реализации](symbols-0421.md#sym-420350)

Комментарий исходника

```
Returns an id for the added animation data. This id will be used to
identify this animation.
Returns -1 if error, e.g. number of frames is not consistent.
Type |T| should be consistent with |DataType|, e.g:
float - DT_FLOAT32,
int32_t - DT_INT32, ...
```

<a id="sym-420345"></a>

## draco::KeyframeAnimation::timestamps

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation.h, строка 51 · function

```
const PointAttribute * draco::KeyframeAnimation::timestamps() const
```

Возвращает результат GetAttributeByUniqueId с аргументами kTimestampId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает GetAttributeByUniqueId(kTimestampId)
```

<a id="sym-420346"></a>

## draco::KeyframeAnimation::keyframes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation.h, строка 54 · function

```
const PointAttribute * draco::KeyframeAnimation::keyframes(int32_t animation_id) const
```

Возвращает результат GetAttributeByUniqueId с аргументами animation_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–56

```
55 Возвращает GetAttributeByUniqueId(animation_id)
```

<a id="sym-420347"></a>

## draco::KeyframeAnimation::set_num_frames

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation.h, строка 59 · function

```
void draco::KeyframeAnimation::set_num_frames(int32_t num_frames)
```

Передаёт управление set_num_points с аргументами num_frames. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает set_num_points(num_frames)
```

<a id="sym-420348"></a>

## draco::KeyframeAnimation::num_frames

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation.h, строка 60 · function

```
int32_t draco::KeyframeAnimation::num_frames() const
```

AST · строки 60–60

```
60 Возвращает static_cast<int32_t>(num_points())
```

<a id="sym-420349"></a>

## draco::KeyframeAnimation::num_animations

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation.h, строка 62 · function

```
int32_t draco::KeyframeAnimation::num_animations() const
```

AST · строки 62–62

```
62 Возвращает num_attributes() - 1
```

<a id="sym-420350"></a>

## draco::KeyframeAnimation::AddKeyframes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation.h, строка 70 · function

```
int32_t draco::KeyframeAnimation::AddKeyframes(DataType data_type,uint32_t num_components,const std::vector<T> & data)
```

AST · строки 70–103

```
74 Если (num_components == 0)
75   Возвращает -1
78 Если (!num_attributes())
80   Объявляет — std::unique_ptr<PointAttribute> temp_att = std::unique_ptr<PointAttribute>(new PointAttribute());
82   Вызывает temp_att->Init(GeometryAttribute::GENERIC, num_components, data_type, false, 0)
84   Вызывает this->AddAttribute(std::move(temp_att))
86   Вызывает set_num_frames(data.size() / num_components)
89 Если (data.size() != num_components * num_frames())
90   Возвращает -1
93 Объявляет — std::unique_ptr<PointAttribute> keyframe_att = std::unique_ptr<PointAttribute>(new PointAttribute());
95 Вызывает keyframe_att->Init(GeometryAttribute::GENERIC, num_components, data_type, false, num_frames())
97 Объявляет — const size_t stride = num_components;
98 Цикл — for (PointIndex i(0); i < num_frames(); ++i)
99   Вызывает keyframe_att->SetAttributeValue(keyframe_att->mapped_index(i), &data[i.value() * stride])
102 Возвращает this->AddAttribute(std::move(keyframe_att))
```

<a id="sym-420351"></a>

## draco::KeyframeAnimationDecoder::KeyframeAnimationDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation_decoder.h, строка 26 · function

```
draco::KeyframeAnimationDecoder::KeyframeAnimationDecoder()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-420352"></a>

## draco::KeyframeAnimationDecoder::Decode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation_decoder.h, строка 28 · prototype

```
Status draco::KeyframeAnimationDecoder::Decode(const DecoderOptions & options,DecoderBuffer * in_buffer,KeyframeAnimation * animation)
```

Реализация для этой записи пока не установлена.

<a id="sym-420353"></a>

## draco::KeyframeAnimationEncoder::KeyframeAnimationEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation_encoder.h, строка 29 · prototype

```
draco::KeyframeAnimationEncoder::KeyframeAnimationEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-420354"></a>

## draco::KeyframeAnimationEncoder::EncodeKeyframeAnimation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/keyframe_animation_encoder.h, строка 32 · prototype

```
Status draco::KeyframeAnimationEncoder::EncodeKeyframeAnimation(const KeyframeAnimation & animation,const EncoderOptions & options,EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encode an animation to a buffer.
```

<a id="sym-420355"></a>

## draco::NodeAnimationData::NodeAnimationData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 36 · function

```
draco::NodeAnimationData::NodeAnimationData()
```

AST · строки 36–36

```
36 Инициализирует — : type_(Type::SCALAR), count_(0), normalized_(false)
36 Пустое тело функции.
```

<a id="sym-420356"></a>

## draco::NodeAnimationData::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 38 · function

```
void draco::NodeAnimationData::Copy(const NodeAnimationData & src)
```

AST · строки 38–43

```
39 Записывает в type_ значение src.type_
40 Записывает в count_ значение src.count_
41 Записывает в normalized_ значение src.normalized_
42 Записывает в data_ значение src.data_
```

<a id="sym-420357"></a>

## draco::NodeAnimationData::type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 45 · function

```
Type draco::NodeAnimationData::type() const
```

AST · строки 45–45

```
45 Возвращает type_
```

<a id="sym-420358"></a>

## draco::NodeAnimationData::count

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 46 · function

```
int draco::NodeAnimationData::count() const
```

AST · строки 46–46

```
46 Возвращает count_
```

<a id="sym-420359"></a>

## draco::NodeAnimationData::normalized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 47 · function

```
bool draco::NodeAnimationData::normalized() const
```

AST · строки 47–47

```
47 Возвращает normalized_
```

<a id="sym-420360"></a>

## draco::NodeAnimationData::GetMutableData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 49 · function

```
std::vector<float> * draco::NodeAnimationData::GetMutableData()
```

Применяет унарный оператор & к data_ и возвращает результат.

AST · строки 49–49

```
49 Возвращает &data_
```

<a id="sym-420361"></a>

## draco::NodeAnimationData::GetData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 50 · function

```
const std::vector<float> * draco::NodeAnimationData::GetData() const
```

Применяет унарный оператор & к data_ и возвращает результат.

AST · строки 50–50

```
50 Возвращает &data_
```

<a id="sym-420362"></a>

## draco::NodeAnimationData::SetType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 52 · function

```
void draco::NodeAnimationData::SetType(Type type)
```

Выполняет присваивание type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в type_ значение type
```

<a id="sym-420363"></a>

## draco::NodeAnimationData::SetCount

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 53 · function

```
void draco::NodeAnimationData::SetCount(int count)
```

Выполняет присваивание count_ из count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в count_ значение count
```

<a id="sym-420364"></a>

## draco::NodeAnimationData::SetNormalized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 54 · function

```
void draco::NodeAnimationData::SetNormalized(bool normalized)
```

Выполняет присваивание normalized_ из normalized. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в normalized_ значение normalized
```

<a id="sym-420365"></a>

## draco::NodeAnimationData::ComponentSize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 56 · function

```
int draco::NodeAnimationData::ComponentSize() const
```

Возвращает результат sizeof с аргументами float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает sizeof(float)
```

<a id="sym-420366"></a>

## draco::NodeAnimationData::NumComponents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 57 · function

```
int draco::NodeAnimationData::NumComponents() const
```

AST · строки 57–68

```
58 Выбор ветви — switch (type_)
59   Ветка Type::SCALAR
60     Возвращает 1
61   Ветка Type::VEC3
62     Возвращает 3
63   Ветка Type::MAT4
64     Возвращает 16
65   Ветка default
66     Возвращает 4
```

<a id="sym-420367"></a>

## draco::NodeAnimationData::TypeAsString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 70 · function

```
std::string draco::NodeAnimationData::TypeAsString() const
```

AST · строки 70–81

```
71 Выбор ветви — switch (type_)
72   Ветка Type::SCALAR
73     Возвращает "SCALAR"
74   Ветка Type::VEC3
75     Возвращает "VEC3"
76   Ветка Type::MAT4
77     Возвращает "MAT4"
78   Ветка default
79     Возвращает "VEC4"
```

<a id="sym-420368"></a>

## draco::NodeAnimationData::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 83 · function

```
bool draco::NodeAnimationData::operator ==(const NodeAnimationData & nad) const
```

AST · строки 83–86

```
84 Возвращает type_ == nad.type_ && count_ == nad.count_ && normalized_ == nad.normalized_ && data_ == nad.data_
```

<a id="sym-420369"></a>

## draco::NodeAnimationDataHash::NodeAnimationDataHash

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 100 · prototype

```
draco::NodeAnimationDataHash::NodeAnimationDataHash()
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-420370"></a>

## draco::NodeAnimationDataHash::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 101 · prototype

```
NodeAnimationDataHash & draco::NodeAnimationDataHash::operator =(const NodeAnimationDataHash &)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-420371"></a>

## draco::NodeAnimationDataHash::NodeAnimationDataHash

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 102 · prototype

```
draco::NodeAnimationDataHash::NodeAnimationDataHash(NodeAnimationDataHash &&)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-420372"></a>

## draco::NodeAnimationDataHash::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 103 · prototype

```
NodeAnimationDataHash & draco::NodeAnimationDataHash::operator =(NodeAnimationDataHash &&)
```

Явное объявление · строки 103–103

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-420373"></a>

## draco::NodeAnimationDataHash::NodeAnimationDataHash

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 105 · function

```
draco::NodeAnimationDataHash::NodeAnimationDataHash(const NodeAnimationData * nad)
```

AST · строки 105–108

```
106 Инициализирует — : node_animation_data_(nad)
107 Записывает в hash_ значение NodeAnimationDataHash::HashNodeAnimationData(*node_animation_data_)
```

<a id="sym-420374"></a>

## draco::NodeAnimationDataHash::NodeAnimationDataHash

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 110 · function

```
draco::NodeAnimationDataHash::NodeAnimationDataHash(const NodeAnimationDataHash & nadh)
```

AST · строки 110–113

```
111 Записывает в node_animation_data_ значение nadh.node_animation_data_
112 Записывает в hash_ значение nadh.hash_
```

<a id="sym-420375"></a>

## draco::NodeAnimationDataHash::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 115 · function

```
bool draco::NodeAnimationDataHash::operator ==(const NodeAnimationDataHash & nadh) const
```

AST · строки 115–117

```
116 Возвращает *node_animation_data_ == *nadh.node_animation_data_
```

<a id="sym-420376"></a>

## draco::NodeAnimationDataHash::Hash::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 120 · function

```
size_t draco::NodeAnimationDataHash::Hash::operator ()(const NodeAnimationDataHash & nadh) const
```

AST · строки 120–122

```
121 Возвращает nadh.hash_
```

<a id="sym-420377"></a>

## draco::NodeAnimationDataHash::GetNodeAnimationData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 125 · function

```
const NodeAnimationData * draco::NodeAnimationDataHash::GetNodeAnimationData()
```

AST · строки 125–127

```
126 Возвращает node_animation_data_
```

<a id="sym-420378"></a>

## draco::NodeAnimationDataHash::HashNodeAnimationData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/node_animation_data.h, строка 131 · function

```
size_t draco::NodeAnimationDataHash::HashNodeAnimationData(const NodeAnimationData & nad)
```

AST · строки 131–141

```
132 Объявляет — size_t hash = 79;
133 Записывает в hash значение HashCombine(static_cast<int>(nad.type()), hash)
134 Записывает в hash значение HashCombine(nad.count(), hash)
135 Записывает в hash значение HashCombine(nad.normalized(), hash)
136 Объявляет — const uint64_t data_hash = FingerprintString(reinterpret_cast<const char *>(nad.GetData()->data()), nad.GetData()->size() * sizeof(float));
139 Записывает в hash значение HashCombine(data_hash, hash)
140 Возвращает hash
```

<a id="sym-420379"></a>

## draco::Skin::Skin

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/skin.h, строка 32 · function

```
draco::Skin::Skin()
```

AST · строки 32–32

```
32 Инициализирует — : joint_root_index_(-1)
32 Пустое тело функции.
```

<a id="sym-420380"></a>

## draco::Skin::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/skin.h, строка 34 · prototype

```
void draco::Skin::Copy(const Skin & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-420381"></a>

## draco::Skin::GetInverseBindMatrices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/skin.h, строка 36 · function

```
NodeAnimationData & draco::Skin::GetInverseBindMatrices()
```

Границы Ctags · строки 36–36

```
36 Возвращает inverse_bind_matrices_
```

<a id="sym-420382"></a>

## draco::Skin::GetInverseBindMatrices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/skin.h, строка 37 · function

```
const NodeAnimationData & draco::Skin::GetInverseBindMatrices() const
```

Границы Ctags · строки 37–39

```
38 Возвращает inverse_bind_matrices_
```

<a id="sym-420383"></a>

## draco::Skin::AddJoint

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/skin.h, строка 41 · function

```
int draco::Skin::AddJoint(SceneNodeIndex index)
```

AST · строки 41–44

```
42 Вызывает joints_.push_back(index)
43 Возвращает joints_.size() - 1
```

<a id="sym-420384"></a>

## draco::Skin::NumJoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/skin.h, строка 45 · function

```
int draco::Skin::NumJoints() const
```

Возвращает результат joints_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает joints_.size()
```

<a id="sym-420385"></a>

## draco::Skin::GetJoint

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/skin.h, строка 46 · function

```
SceneNodeIndex draco::Skin::GetJoint(int index) const
```

Возвращает результат индексирования joints_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа joints_.

AST · строки 46–46

```
46 Возвращает joints_[index]
```

<a id="sym-420386"></a>

## draco::Skin::GetJoint

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/skin.h, строка 47 · function

```
SceneNodeIndex & draco::Skin::GetJoint(int index)
```

Возвращает результат индексирования joints_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа joints_.

Границы Ctags · строки 47–47

```
47 Возвращает joints_[index]
```

<a id="sym-420387"></a>

## draco::Skin::GetJoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/skin.h, строка 48 · function

```
const std::vector<SceneNodeIndex> & draco::Skin::GetJoints() const
```

Границы Ctags · строки 48–48

```
48 Возвращает joints_
```

<a id="sym-420388"></a>

## draco::Skin::SetJointRoot

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/skin.h, строка 50 · function

```
void draco::Skin::SetJointRoot(SceneNodeIndex index)
```

Выполняет присваивание joint_root_index_ из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в joint_root_index_ значение index
```

<a id="sym-420389"></a>

## draco::Skin::GetJointRoot

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/animation/skin.h, строка 51 · function

```
SceneNodeIndex draco::Skin::GetJointRoot() const
```

AST · строки 51–51

```
51 Возвращает joint_root_index_
```

<a id="sym-420390"></a>

## draco::AttributeOctahedronTransform::AttributeOctahedronTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 28 · function

```
draco::AttributeOctahedronTransform::AttributeOctahedronTransform()
```

AST · строки 28–28

```
28 Инициализирует — : quantization_bits_(-1)
28 Пустое тело функции.
```

<a id="sym-420391"></a>

## draco::AttributeOctahedronTransform::Type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 31 · function

```
AttributeTransformType draco::AttributeOctahedronTransform::Type() const
```

AST · строки 31–33

```
32 Возвращает ATTRIBUTE_OCTAHEDRON_TRANSFORM
```

<a id="sym-420392"></a>

## draco::AttributeOctahedronTransform::InitFromAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 35 · prototype

```
bool draco::AttributeOctahedronTransform::InitFromAttribute(const PointAttribute & attribute)
```

Комментарий исходника

```
Try to init transform from attribute.
```

<a id="sym-420393"></a>

## draco::AttributeOctahedronTransform::CopyToAttributeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 37 · prototype

```
void draco::AttributeOctahedronTransform::CopyToAttributeTransformData(AttributeTransformData * out_data) const
```

Комментарий исходника

```
Copy parameter values into the provided AttributeTransformData instance.
```

<a id="sym-420394"></a>

## draco::AttributeOctahedronTransform::TransformAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 40 · prototype

```
bool draco::AttributeOctahedronTransform::TransformAttribute(const PointAttribute & attribute,const std::vector<PointIndex> & point_ids,PointAttribute * target_attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-420395"></a>

## draco::AttributeOctahedronTransform::InverseTransformAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 44 · prototype

```
bool draco::AttributeOctahedronTransform::InverseTransformAttribute(const PointAttribute & attribute,PointAttribute * target_attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-420396"></a>

## draco::AttributeOctahedronTransform::SetParameters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 48 · prototype

```
void draco::AttributeOctahedronTransform::SetParameters(int quantization_bits)
```

Комментарий исходника

```
Set number of quantization bits.
```

<a id="sym-420397"></a>

## draco::AttributeOctahedronTransform::EncodeParameters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 51 · prototype

```
bool draco::AttributeOctahedronTransform::EncodeParameters(EncoderBuffer * encoder_buffer) const
```

Комментарий исходника

```
Encode relevant parameters into buffer.
```

<a id="sym-420398"></a>

## draco::AttributeOctahedronTransform::DecodeParameters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 53 · prototype

```
bool draco::AttributeOctahedronTransform::DecodeParameters(const PointAttribute & attribute,DecoderBuffer * decoder_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420399"></a>

## draco::AttributeOctahedronTransform::is_initialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 56 · function

```
bool draco::AttributeOctahedronTransform::is_initialized() const
```

Результат определяет оператор != для левого операнда quantization_bits_ и правого операнда -1.

AST · строки 56–56

```
56 Возвращает quantization_bits_ != -1
```

<a id="sym-420400"></a>

## draco::AttributeOctahedronTransform::quantization_bits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 57 · function

```
int32_t draco::AttributeOctahedronTransform::quantization_bits() const
```

AST · строки 57–57

```
57 Возвращает quantization_bits_
```

<a id="sym-420401"></a>

## draco::AttributeOctahedronTransform::GetTransformedDataType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 60 · function

```
DataType draco::AttributeOctahedronTransform::GetTransformedDataType(const PointAttribute & attribute) const
```

AST · строки 60–63

```
62 Возвращает DT_UINT32
```

<a id="sym-420402"></a>

## draco::AttributeOctahedronTransform::GetTransformedNumComponents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 64 · function

```
int draco::AttributeOctahedronTransform::GetTransformedNumComponents(const PointAttribute & attribute) const
```

AST · строки 64–67

```
66 Возвращает 2
```

<a id="sym-420403"></a>

## draco::AttributeOctahedronTransform::GeneratePortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_octahedron_transform.h, строка 70 · prototype

```
bool draco::AttributeOctahedronTransform::GeneratePortableAttribute(const PointAttribute & attribute,const std::vector<PointIndex> & point_ids,int num_points,PointAttribute * target_attribute) const
```

Комментарий исходника

```
Perform the actual transformation.
```

<a id="sym-420404"></a>

## draco::AttributeQuantizationTransform::AttributeQuantizationTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 29 · function

```
draco::AttributeQuantizationTransform::AttributeQuantizationTransform()
```

AST · строки 29–29

```
29 Инициализирует — : quantization_bits_(-1), range_(0.f)
29 Пустое тело функции.
```

<a id="sym-420405"></a>

## draco::AttributeQuantizationTransform::Type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 31 · function

```
AttributeTransformType draco::AttributeQuantizationTransform::Type() const
```

AST · строки 31–33

```
32 Возвращает ATTRIBUTE_QUANTIZATION_TRANSFORM
```

<a id="sym-420406"></a>

## draco::AttributeQuantizationTransform::InitFromAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 35 · prototype

```
bool draco::AttributeQuantizationTransform::InitFromAttribute(const PointAttribute & attribute)
```

Комментарий исходника

```
Try to init transform from attribute.
```

<a id="sym-420407"></a>

## draco::AttributeQuantizationTransform::CopyToAttributeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 37 · prototype

```
void draco::AttributeQuantizationTransform::CopyToAttributeTransformData(AttributeTransformData * out_data) const
```

Комментарий исходника

```
Copy parameter values into the provided AttributeTransformData instance.
```

<a id="sym-420408"></a>

## draco::AttributeQuantizationTransform::TransformAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 40 · prototype

```
bool draco::AttributeQuantizationTransform::TransformAttribute(const PointAttribute & attribute,const std::vector<PointIndex> & point_ids,PointAttribute * target_attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-420409"></a>

## draco::AttributeQuantizationTransform::InverseTransformAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 44 · prototype

```
bool draco::AttributeQuantizationTransform::InverseTransformAttribute(const PointAttribute & attribute,PointAttribute * target_attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-420410"></a>

## draco::AttributeQuantizationTransform::SetParameters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 47 · prototype

```
bool draco::AttributeQuantizationTransform::SetParameters(int quantization_bits,const float * min_values,int num_components,float range)
```

Реализация для этой записи пока не установлена.

<a id="sym-420411"></a>

## draco::AttributeQuantizationTransform::ComputeParameters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 50 · prototype

```
bool draco::AttributeQuantizationTransform::ComputeParameters(const PointAttribute & attribute,const int quantization_bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-420412"></a>

## draco::AttributeQuantizationTransform::EncodeParameters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 54 · prototype

```
bool draco::AttributeQuantizationTransform::EncodeParameters(EncoderBuffer * encoder_buffer) const
```

Комментарий исходника

```
Encode relevant parameters into buffer.
```

<a id="sym-420413"></a>

## draco::AttributeQuantizationTransform::DecodeParameters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 56 · prototype

```
bool draco::AttributeQuantizationTransform::DecodeParameters(const PointAttribute & attribute,DecoderBuffer * decoder_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420414"></a>

## draco::AttributeQuantizationTransform::quantization_bits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 59 · function

```
int32_t draco::AttributeQuantizationTransform::quantization_bits() const
```

AST · строки 59–59

```
59 Возвращает quantization_bits_
```

<a id="sym-420415"></a>

## draco::AttributeQuantizationTransform::min_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 60 · function

```
float draco::AttributeQuantizationTransform::min_value(int axis) const
```

Возвращает результат индексирования min_values_ значением axis. Проверка допустимости индекса внутри оператора [] зависит от типа min_values_.

AST · строки 60–60

```
60 Возвращает min_values_[axis]
```

<a id="sym-420416"></a>

## draco::AttributeQuantizationTransform::min_values

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 61 · function

```
const std::vector<float> & draco::AttributeQuantizationTransform::min_values() const
```

Границы Ctags · строки 61–61

```
61 Возвращает min_values_
```

<a id="sym-420417"></a>

## draco::AttributeQuantizationTransform::range

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 62 · function

```
float draco::AttributeQuantizationTransform::range() const
```

AST · строки 62–62

```
62 Возвращает range_
```

<a id="sym-420418"></a>

## draco::AttributeQuantizationTransform::is_initialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 63 · function

```
bool draco::AttributeQuantizationTransform::is_initialized() const
```

Результат определяет оператор != для левого операнда quantization_bits_ и правого операнда -1.

AST · строки 63–63

```
63 Возвращает quantization_bits_ != -1
```

<a id="sym-420419"></a>

## draco::AttributeQuantizationTransform::GeneratePortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 68 · prototype

```
void draco::AttributeQuantizationTransform::GeneratePortableAttribute(const PointAttribute & attribute,int num_points,PointAttribute * target_attribute) const
```

Комментарий исходника

```
Create portable attribute using 1:1 mapping between points in the input and
output attribute.
```

<a id="sym-420420"></a>

## draco::AttributeQuantizationTransform::GeneratePortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 74 · prototype

```
void draco::AttributeQuantizationTransform::GeneratePortableAttribute(const PointAttribute & attribute,const std::vector<PointIndex> & point_ids,int num_points,PointAttribute * target_attribute) const
```

Комментарий исходника

```
Create portable attribute using custom mapping between input and output
points.
```

<a id="sym-420421"></a>

## draco::AttributeQuantizationTransform::GetTransformedDataType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 79 · function

```
DataType draco::AttributeQuantizationTransform::GetTransformedDataType(const PointAttribute & attribute) const
```

AST · строки 79–82

```
81 Возвращает DT_UINT32
```

<a id="sym-420422"></a>

## draco::AttributeQuantizationTransform::GetTransformedNumComponents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 83 · function

```
int draco::AttributeQuantizationTransform::GetTransformedNumComponents(const PointAttribute & attribute) const
```

Возвращает результат attribute.num_components без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает attribute.num_components()
```

<a id="sym-420423"></a>

## draco::AttributeQuantizationTransform::IsQuantizationValid

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_quantization_transform.h, строка 88 · prototype

```
bool draco::AttributeQuantizationTransform::IsQuantizationValid(int quantization_bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-420424"></a>

## draco::AttributeTransform::~AttributeTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 29 · prototype

```
draco::AttributeTransform::~AttributeTransform()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420425"></a>

## draco::AttributeTransform::Type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 32 · prototype

```
AttributeTransformType draco::AttributeTransform::Type() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420426"></a>

## draco::AttributeTransform::InitFromAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 34 · prototype

```
bool draco::AttributeTransform::InitFromAttribute(const PointAttribute & attribute)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420427"></a>

## draco::AttributeTransform::CopyToAttributeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 36 · prototype

```
void draco::AttributeTransform::CopyToAttributeTransformData(AttributeTransformData * out_data) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420428"></a>

## draco::AttributeTransform::TransferToAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 38 · prototype

```
bool draco::AttributeTransform::TransferToAttribute(PointAttribute * attribute) const
```

Реализация для этой записи пока не установлена.

<a id="sym-420429"></a>

## draco::AttributeTransform::TransformAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 43 · prototype

```
bool draco::AttributeTransform::TransformAttribute(const PointAttribute & attribute,const std::vector<PointIndex> & point_ids,PointAttribute * target_attribute)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420430"></a>

## draco::AttributeTransform::InverseTransformAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 51 · prototype

```
bool draco::AttributeTransform::InverseTransformAttribute(const PointAttribute & attribute,PointAttribute * target_attribute)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420431"></a>

## draco::AttributeTransform::EncodeParameters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 55 · prototype

```
bool draco::AttributeTransform::EncodeParameters(EncoderBuffer * encoder_buffer) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420432"></a>

## draco::AttributeTransform::DecodeParameters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 59 · prototype

```
bool draco::AttributeTransform::DecodeParameters(const PointAttribute & attribute,DecoderBuffer * decoder_buffer)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420433"></a>

## draco::AttributeTransform::InitTransformedAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 64 · prototype

```
std::unique_ptr<PointAttribute> draco::AttributeTransform::InitTransformedAttribute(const PointAttribute & src_attribute,int num_entries)
```

Комментарий исходника

```
Initializes a transformed attribute that can be used as target in the
TransformAttribute() function call.
```

<a id="sym-420434"></a>

## draco::AttributeTransform::GetTransformedDataType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 68 · prototype

```
DataType draco::AttributeTransform::GetTransformedDataType(const PointAttribute & attribute) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420435"></a>

## draco::AttributeTransform::GetTransformedNumComponents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform.h, строка 70 · prototype

```
int draco::AttributeTransform::GetTransformedNumComponents(const PointAttribute & attribute) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420436"></a>

## draco::AttributeTransformData::AttributeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform_data.h, строка 32 · function

```
draco::AttributeTransformData::AttributeTransformData()
```

AST · строки 32–32

```
32 Инициализирует — : transform_type_(ATTRIBUTE_INVALID_TRANSFORM)
32 Пустое тело функции.
```

<a id="sym-420437"></a>

## draco::AttributeTransformData::AttributeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform_data.h, строка 33 · prototype

```
draco::AttributeTransformData::AttributeTransformData(const AttributeTransformData & data)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420438"></a>

## draco::AttributeTransformData::transform_type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform_data.h, строка 36 · function

```
AttributeTransformType draco::AttributeTransformData::transform_type() const
```

AST · строки 36–36

```
36 Возвращает transform_type_
```

<a id="sym-420439"></a>

## draco::AttributeTransformData::set_transform_type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform_data.h, строка 37 · function

```
void draco::AttributeTransformData::set_transform_type(AttributeTransformType type)
```

Выполняет присваивание transform_type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–39

```
38 Записывает в transform_type_ значение type
```

<a id="sym-420440"></a>

## draco::AttributeTransformData::GetParameterValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform_data.h, строка 43 · function

```
DataTypeT draco::AttributeTransformData::GetParameterValue(int byte_offset) const
```

AST · строки 43–47

```
44 Объявляет — DataTypeT out_data;
45 Вызывает buffer_.Read(byte_offset, &out_data, sizeof(DataTypeT))
46 Возвращает out_data
```

<a id="sym-420441"></a>

## draco::AttributeTransformData::SetParameterValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform_data.h, строка 51 · function

```
void draco::AttributeTransformData::SetParameterValue(int byte_offset,const DataTypeT & in_data)
```

AST · строки 51–56

```
52 Если (byte_offset + sizeof(DataTypeT) > buffer_.data_size())
53   Вызывает buffer_.Resize(byte_offset + sizeof(DataTypeT))
55 Вызывает buffer_.Write(byte_offset, &in_data, sizeof(DataTypeT))
```

<a id="sym-420442"></a>

## draco::AttributeTransformData::AppendParameterValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/attribute_transform_data.h, строка 60 · function

```
void draco::AttributeTransformData::AppendParameterValue(const DataTypeT & in_data)
```

AST · строки 60–62

```
61 Вызывает SetParameterValue(static_cast<int>(buffer_.data_size()), in_data)
```

<a id="sym-420443"></a>

## draco::GeometryAttribute::GeometryAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 75 · prototype

```
draco::GeometryAttribute::GeometryAttribute()
```

Реализация для этой записи пока не установлена.

<a id="sym-420444"></a>

## draco::GeometryAttribute::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 77 · prototype

```
void draco::GeometryAttribute::Init(Type attribute_type,DataBuffer * buffer,uint8_t num_components,DataType data_type,bool normalized,int64_t byte_stride,int64_t byte_offset)
```

Комментарий исходника

```
Initializes and enables the attribute.
```

<a id="sym-420445"></a>

## draco::GeometryAttribute::IsValid

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 80 · function

```
bool draco::GeometryAttribute::IsValid() const
```

Результат определяет оператор != для левого операнда buffer_ и правого операнда nullptr.

AST · строки 80–80

```
80 Возвращает buffer_ != nullptr
```

<a id="sym-420446"></a>

## draco::GeometryAttribute::CopyFrom

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 85 · prototype

```
bool draco::GeometryAttribute::CopyFrom(const GeometryAttribute & src_att)
```

Комментарий исходника

```
Copies data from the source attribute to the this attribute.
This attribute must have a valid buffer allocated otherwise the operation
is going to fail and return false.
```

<a id="sym-420447"></a>

## draco::GeometryAttribute::GetValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 92 · function

```
std::array<T,att_components_t> draco::GeometryAttribute::GetValue(AttributeValueIndex att_index) const
```

AST · строки 92–99

```
95 Объявляет — const int64_t byte_pos = byte_offset_ + byte_stride_ * att_index.value();
96 Объявляет — std::array<T, att_components_t> out;
97 Вызывает buffer_->Read(byte_pos, &(out[0]), sizeof(out))
98 Возвращает out
```

<a id="sym-420448"></a>

## draco::GeometryAttribute::GetValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 105 · function

```
bool draco::GeometryAttribute::GetValue(AttributeValueIndex att_index,std::array<T,att_components_t> * out) const
```

AST · строки 105–115

```
108 Объявляет — const int64_t byte_pos = byte_offset_ + byte_stride_ * att_index.value();
110 Если (byte_pos + sizeof(*out) > buffer_->data_size())
111   Возвращает false
113 Вызывает buffer_->Read(byte_pos, &((*out)[0]), sizeof(*out))
114 Возвращает true
```

<a id="sym-420449"></a>

## draco::GeometryAttribute::GetBytePos

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 118 · function

```
int64_t draco::GeometryAttribute::GetBytePos(AttributeValueIndex att_index) const
```

AST · строки 118–120

```
119 Возвращает byte_offset_ + byte_stride_ * att_index.value()
```

<a id="sym-420450"></a>

## draco::GeometryAttribute::GetAddress

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 122 · function

```
const uint8_t * draco::GeometryAttribute::GetAddress(AttributeValueIndex att_index) const
```

AST · строки 122–125

```
123 Объявляет — const int64_t byte_pos = GetBytePos(att_index);
124 Возвращает buffer_->data() + byte_pos
```

<a id="sym-420451"></a>

## draco::GeometryAttribute::GetAddress

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 126 · function

```
uint8_t * draco::GeometryAttribute::GetAddress(AttributeValueIndex att_index)
```

AST · строки 126–129

```
127 Объявляет — const int64_t byte_pos = GetBytePos(att_index);
128 Возвращает buffer_->data() + byte_pos
```

<a id="sym-420452"></a>

## draco::GeometryAttribute::IsAddressValid

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 130 · function

```
bool draco::GeometryAttribute::IsAddressValid(const uint8_t * address) const
```

AST · строки 130–132

```
131 Возвращает ((buffer_->data() + buffer_->data_size()) > address)
```

<a id="sym-420453"></a>

## draco::GeometryAttribute::GetValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 136 · function

```
void draco::GeometryAttribute::GetValue(AttributeValueIndex att_index,void * out_data) const
```

AST · строки 136–139

```
137 Объявляет — const int64_t byte_pos = byte_offset_ + byte_stride_ * att_index.value();
138 Вызывает buffer_->Read(byte_pos, out_data, byte_stride_)
```

<a id="sym-420454"></a>

## draco::GeometryAttribute::SetAttributeValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 143 · function

```
void draco::GeometryAttribute::SetAttributeValue(AttributeValueIndex entry_index,const void * value)
```

AST · строки 143–146

```
144 Объявляет — const int64_t byte_pos = entry_index.value() * byte_stride();
145 Вызывает buffer_->Write(byte_pos, value, byte_stride())
```

<a id="sym-420455"></a>

## draco::GeometryAttribute::ConvertAndSetAttributeValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 154 · prototype

```
Status draco::GeometryAttribute::ConvertAndSetAttributeValue(AttributeValueIndex avi,int input_num_components,const InputT * value)
```

[Разбор связанной реализации](symbols-0421.md#sym-420478)

Комментарий исходника

```
Sets a value of an attribute entry. The input |value| must have
|input_num_components| entries and it will be automatically converted to
the internal format used by the geometry attribute. If the conversion is
not possible, an error status will be returned.
```

<a id="sym-420456"></a>

## draco::GeometryAttribute::ConvertValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 169 · function

```
bool draco::GeometryAttribute::ConvertValue(AttributeValueIndex att_id,OutT * out_val) const
```

Возвращает результат ConvertValue с аргументами att_id, out_att_components_t, out_val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–171

```
170 Возвращает ConvertValue(att_id, out_att_components_t, out_val)
```

<a id="sym-420457"></a>

## draco::GeometryAttribute::ConvertValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 178 · function

```
bool draco::GeometryAttribute::ConvertValue(AttributeValueIndex att_id,int8_t out_num_components,OutT * out_val) const
```

AST · строки 178–221

```
180 Если (out_val == nullptr)
181   Возвращает false
183 Выбор ветви — switch (data_type_)
184   Ветка DT_INT8
185     Возвращает ConvertTypedValue<int8_t, OutT>(att_id, out_num_components, out_val)
187   Ветка DT_UINT8
188     Возвращает ConvertTypedValue<uint8_t, OutT>(att_id, out_num_components, out_val)
190   Ветка DT_INT16
191     Возвращает ConvertTypedValue<int16_t, OutT>(att_id, out_num_components, out_val)
193   Ветка DT_UINT16
194     Возвращает ConvertTypedValue<uint16_t, OutT>(att_id, out_num_components, out_val)
196   Ветка DT_INT32
197     Возвращает ConvertTypedValue<int32_t, OutT>(att_id, out_num_components, out_val)
199   Ветка DT_UINT32
200     Возвращает ConvertTypedValue<uint32_t, OutT>(att_id, out_num_components, out_val)
202   Ветка DT_INT64
203     Возвращает ConvertTypedValue<int64_t, OutT>(att_id, out_num_components, out_val)
205   Ветка DT_UINT64
206     Возвращает ConvertTypedValue<uint64_t, OutT>(att_id, out_num_components, out_val)
208   Ветка DT_FLOAT32
209     Возвращает ConvertTypedValue<float, OutT>(att_id, out_num_components, out_val)
211   Ветка DT_FLOAT64
212     Возвращает ConvertTypedValue<double, OutT>(att_id, out_num_components, out_val)
214   Ветка DT_BOOL
215     Возвращает ConvertTypedValue<bool, OutT>(att_id, out_num_components, out_val)
217   Ветка default
219     Возвращает false
```

<a id="sym-420458"></a>

## draco::GeometryAttribute::ConvertValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 229 · function

```
bool draco::GeometryAttribute::ConvertValue(AttributeValueIndex att_index,OutT * out_value) const
```

AST · строки 229–231

```
230 Возвращает ConvertValue<OutT>(att_index, num_components_, out_value)
```

<a id="sym-420459"></a>

## draco::GeometryAttribute::TypeToString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 234 · function

```
std::string draco::GeometryAttribute::TypeToString(Type attribute_type)
```

AST · строки 234–251

```
235 Выбор ветви — switch (attribute_type)
236   Ветка INVALID
237     Возвращает "INVALID"
238   Ветка POSITION
239     Возвращает "POSITION"
240   Ветка NORMAL
241     Возвращает "NORMAL"
242   Ветка COLOR
243     Возвращает "COLOR"
244   Ветка TEX_COORD
245     Возвращает "TEX_COORD"
246   Ветка GENERIC
247     Возвращает "GENERIC"
248   Ветка default
249     Возвращает "UNKNOWN"
```

<a id="sym-420460"></a>

## draco::GeometryAttribute::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 253 · prototype

```
bool draco::GeometryAttribute::operator ==(const GeometryAttribute & va) const
```

Реализация для этой записи пока не установлена.

<a id="sym-420461"></a>

## draco::GeometryAttribute::attribute_type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 256 · function

```
Type draco::GeometryAttribute::attribute_type() const
```

AST · строки 256–256

```
256 Возвращает attribute_type_
```

<a id="sym-420462"></a>

## draco::GeometryAttribute::set_attribute_type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 257 · function

```
void draco::GeometryAttribute::set_attribute_type(Type type)
```

Выполняет присваивание attribute_type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–257

```
257 Записывает в attribute_type_ значение type
```

<a id="sym-420463"></a>

## draco::GeometryAttribute::data_type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 259 · function

```
DataType draco::GeometryAttribute::data_type() const
```

AST · строки 259–259

```
259 Возвращает data_type_
```

<a id="sym-420464"></a>

## draco::GeometryAttribute::num_components

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 263 · function

```
uint8_t draco::GeometryAttribute::num_components() const
```

AST · строки 263–263

```
263 Возвращает num_components_
```

<a id="sym-420465"></a>

## draco::GeometryAttribute::normalized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 266 · function

```
bool draco::GeometryAttribute::normalized() const
```

AST · строки 266–266

```
266 Возвращает normalized_
```

<a id="sym-420466"></a>

## draco::GeometryAttribute::set_normalized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 267 · function

```
void draco::GeometryAttribute::set_normalized(bool normalized)
```

Выполняет присваивание normalized_ из normalized. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–267

```
267 Записывает в normalized_ значение normalized
```

<a id="sym-420467"></a>

## draco::GeometryAttribute::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 269 · function

```
const DataBuffer * draco::GeometryAttribute::buffer() const
```

AST · строки 269–269

```
269 Возвращает buffer_
```

<a id="sym-420468"></a>

## draco::GeometryAttribute::byte_stride

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 272 · function

```
int64_t draco::GeometryAttribute::byte_stride() const
```

AST · строки 272–272

```
272 Возвращает byte_stride_
```

<a id="sym-420469"></a>

## draco::GeometryAttribute::byte_offset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 274 · function

```
int64_t draco::GeometryAttribute::byte_offset() const
```

AST · строки 274–274

```
274 Возвращает byte_offset_
```

<a id="sym-420470"></a>

## draco::GeometryAttribute::set_byte_offset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 275 · function

```
void draco::GeometryAttribute::set_byte_offset(int64_t byte_offset)
```

Выполняет присваивание byte_offset_ из byte_offset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 275–275

```
275 Записывает в byte_offset_ значение byte_offset
```

<a id="sym-420471"></a>

## draco::GeometryAttribute::buffer_descriptor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 276 · function

```
DataBufferDescriptor draco::GeometryAttribute::buffer_descriptor() const
```

AST · строки 276–276

```
276 Возвращает buffer_descriptor_
```

<a id="sym-420472"></a>

## draco::GeometryAttribute::unique_id

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 277 · function

```
uint32_t draco::GeometryAttribute::unique_id() const
```

AST · строки 277–277

```
277 Возвращает unique_id_
```

<a id="sym-420473"></a>

## draco::GeometryAttribute::set_unique_id

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 278 · function

```
void draco::GeometryAttribute::set_unique_id(uint32_t id)
```

Выполняет присваивание unique_id_ из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–278

```
278 Записывает в unique_id_ значение id
```

<a id="sym-420474"></a>

## draco::GeometryAttribute::ResetBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 282 · prototype

```
void draco::GeometryAttribute::ResetBuffer(DataBuffer * buffer,int64_t byte_stride,int64_t byte_offset)
```

Комментарий исходника

```
Sets a new internal storage for the attribute.
```

<a id="sym-420475"></a>

## draco::GeometryAttribute::ConvertTypedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 291 · function

```
bool draco::GeometryAttribute::ConvertTypedValue(AttributeValueIndex att_id,uint8_t out_num_components,OutT * out_value) const
```

AST · строки 291–312

```
293 Объявляет — const uint8_t *src_address = GetAddress(att_id);
296 Цикл — for (int i = 0; i < std::min(num_components_, out_num_components); ++i)
297   Если (!IsAddressValid(src_address))
298     Возвращает false
300   Объявляет — const T in_value = *reinterpret_cast<const T *>(src_address);
301   Если (!ConvertComponentValue<T, OutT>(in_value, normalized_, out_value + i))
303     Возвращает false
305   Обновляет src_address операцией += с sizeof(T)
308 Цикл — for (int i = num_components_; i < out_num_components; ++i)
309   Записывает в out_value[i] значение static_cast<OutT>(0)
311 Возвращает true
```

<a id="sym-420476"></a>

## draco::GeometryAttribute::ConvertAndSetAttributeTypedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 318 · function

```
Status draco::GeometryAttribute::ConvertAndSetAttributeTypedValue(AttributeValueIndex avi,int8_t input_num_components,const T * value)
```

AST · строки 318–341

```
321 Объявляет — uint8_t *address = GetAddress(avi);
324 Цикл — for (int i = 0; i < num_components_; ++i)
325   Если (!IsAddressValid(address))
326     Возвращает ErrorStatus("GeometryAttribute: Invalid address.")
328   Объявляет — OutT *const out_value = reinterpret_cast<OutT *>(address);
329   Если (i < input_num_components)
330     Если (!ConvertComponentValue<T, OutT>(*(value + i), normalized_, out_value))
332       Возвращает ErrorStatus( "GeometryAttribute: Failed to convert component value.")
335   Иначе
336     Записывает в *out_value значение static_cast<OutT>(0)
338   Обновляет address операцией += с sizeof(OutT)
340 Возвращает OkStatus()
```

<a id="sym-420477"></a>

## draco::GeometryAttribute::ConvertComponentValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 349 · function

```
bool draco::GeometryAttribute::ConvertComponentValue(const T & in_value,bool normalized,OutT * out_value)
```

AST · строки 349–428

```
352 Если (std::is_integral<OutT>::value)
355   Если (!std::is_same<T, bool>::value && std::is_integral<T>::value)
356     Объявляет — static constexpr OutT kOutMin = std::is_signed<T>::value ? std::numeric_limits<OutT>::min() : 0;
358     Если (in_value < kOutMin || in_value > std::numeric_limits<OutT>::max())
359       Возвращает false
364   Если (std::is_floating_point<T>::value)
367     Если (sizeof(in_value) > sizeof(double))
368       Если (std::isnan(static_cast<long double>(in_value)) || std::isinf(static_cast<long double>(in_value)))
370         Возвращает false
372     Иначе
372       Если (sizeof(in_value) > sizeof(float))
373         Если (std::isnan(static_cast<double>(in_value)) || std::isinf(static_cast<double>(in_value)))
375           Возвращает false
377       Иначе
378         Если (std::isnan(static_cast<float>(in_value)) || std::isinf(static_cast<float>(in_value)))
380           Возвращает false
386     Если (in_value < std::numeric_limits<OutT>::min() || in_value >= std::numeric_limits<OutT>::max())
388       Возвращает false
393 Если (std::is_integral<T>::value && std::is_floating_point<OutT>::value && normalized)
397   Записывает в *out_value значение static_cast<OutT>(in_value)
398   Обновляет *out_value операцией /= с static_cast<OutT>(std::numeric_limits<T>::max())
399 Иначе
399   Если (std::is_floating_point<T>::value && std::is_integral<OutT>::value && normalized)
402     Если (in_value > 1 || in_value < 0)
404       Возвращает false
409     Если (sizeof(OutT) > 4)
410       Возвращает false
415     Записывает в *out_value значение static_cast<OutT>(std::floor( in_value * static_cast<double>(std::numeric_limits<OutT>::max()) + 0.5))
418   Иначе
419     Записывает в *out_value значение static_cast<OutT>(in_value)
427 Возвращает true
```

<a id="sym-420478"></a>

## draco::GeometryAttribute::ConvertAndSetAttributeValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 453 · function

```
Status draco::GeometryAttribute::ConvertAndSetAttributeValue(AttributeValueIndex avi,int input_num_components,const InputT * value)
```

AST · строки 453–496

```
456 Выбор ветви — switch (this->data_type())
457   Ветка DT_INT8
458     Возвращает ConvertAndSetAttributeTypedValue<InputT, int8_t>( avi, input_num_components, value)
460   Ветка DT_UINT8
461     Возвращает ConvertAndSetAttributeTypedValue<InputT, uint8_t>( avi, input_num_components, value)
463   Ветка DT_INT16
464     Возвращает ConvertAndSetAttributeTypedValue<InputT, int16_t>( avi, input_num_components, value)
466   Ветка DT_UINT16
467     Возвращает ConvertAndSetAttributeTypedValue<InputT, uint16_t>( avi, input_num_components, value)
469   Ветка DT_INT32
470     Возвращает ConvertAndSetAttributeTypedValue<InputT, int32_t>( avi, input_num_components, value)
472   Ветка DT_UINT32
473     Возвращает ConvertAndSetAttributeTypedValue<InputT, uint32_t>( avi, input_num_components, value)
475   Ветка DT_INT64
476     Возвращает ConvertAndSetAttributeTypedValue<InputT, int64_t>( avi, input_num_components, value)
478   Ветка DT_UINT64
479     Возвращает ConvertAndSetAttributeTypedValue<InputT, uint64_t>( avi, input_num_components, value)
481   Ветка DT_FLOAT32
482     Возвращает ConvertAndSetAttributeTypedValue<InputT, float>( avi, input_num_components, value)
484   Ветка DT_FLOAT64
485     Возвращает ConvertAndSetAttributeTypedValue<InputT, double>( avi, input_num_components, value)
487   Ветка DT_BOOL
488     Возвращает ConvertAndSetAttributeTypedValue<InputT, bool>( avi, input_num_components, value)
490   Ветка default
491     Выходит из ближайшего цикла или switch — break;
493 Возвращает ErrorStatus( "GeometryAttribute::SetAndConvertAttributeValue: Unsupported " "attribute type.")
```

<a id="sym-420479"></a>

## draco::GeometryAttributeHasher::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 503 · function

```
size_t draco::GeometryAttributeHasher::operator ()(const GeometryAttribute & va) const
```

AST · строки 503–511

```
504 Объявляет — size_t hash = HashCombine(va.buffer_descriptor_.buffer_id, va.buffer_descriptor_.buffer_update_count);
506 Записывает в hash значение HashCombine(va.num_components_, hash)
507 Записывает в hash значение HashCombine(static_cast<int8_t>(va.data_type_), hash)
508 Записывает в hash значение HashCombine(static_cast<int8_t>(va.attribute_type_), hash)
509 Записывает в hash значение HashCombine(va.byte_stride_, hash)
510 Возвращает HashCombine(va.byte_offset_, hash)
```

<a id="sym-420480"></a>

## draco::GeometryAttributeTypeHasher::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_attribute.h, строка 516 · function

```
size_t draco::GeometryAttributeTypeHasher::operator ()(const GeometryAttribute::Type & at) const
```

AST · строки 516–518

```
517 Возвращает static_cast<size_t>(at)
```

<a id="sym-420481"></a>

## draco::DEFINE_NEW_DRACO_INDEX_TYPE

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_indices.h, строка 27 · prototype

```
draco::DEFINE_NEW_DRACO_INDEX_TYPE(uint32_t,AttributeValueIndex)
```

[Одноимённые определения макроса](macros.md#macro-431)

Комментарий исходника

```
Index of an attribute value entry stored in a GeometryAttribute.
```

<a id="sym-420482"></a>

## draco::kInvalidPointIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_indices.h, строка 40 · prototype

```
PointIndex draco::kInvalidPointIndex(std::numeric_limits<uint32_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-420483"></a>

## draco::kInvalidVertexIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_indices.h, строка 42 · prototype

```
VertexIndex draco::kInvalidVertexIndex(std::numeric_limits<uint32_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-420484"></a>

## draco::kInvalidCornerIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_indices.h, строка 44 · prototype

```
CornerIndex draco::kInvalidCornerIndex(std::numeric_limits<uint32_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-420485"></a>

## draco::kInvalidFaceIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/geometry_indices.h, строка 46 · prototype

```
FaceIndex draco::kInvalidFaceIndex(std::numeric_limits<uint32_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-420486"></a>

## draco::PointAttribute::PointAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 35 · prototype

```
draco::PointAttribute::PointAttribute()
```

Реализация для этой записи пока не установлена.

<a id="sym-420487"></a>

## draco::PointAttribute::PointAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 36 · prototype

```
draco::PointAttribute::PointAttribute(const GeometryAttribute & att)
```

Реализация для этой записи пока не установлена.

<a id="sym-420488"></a>

## draco::PointAttribute::PointAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 40 · prototype

```
draco::PointAttribute::PointAttribute(PointAttribute && attribute)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420489"></a>

## draco::PointAttribute::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 41 · prototype

```
PointAttribute & draco::PointAttribute::operator =(PointAttribute && attribute)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-420490"></a>

## draco::PointAttribute::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 46 · prototype

```
void draco::PointAttribute::Init(Type attribute_type,int8_t num_components,DataType data_type,bool normalized,size_t num_attribute_values)
```

Комментарий исходника

```
Initializes a point attribute. By default the attribute will be set to
identity mapping between point indices and attribute values. To set custom
mapping use SetExplicitMapping() function.
```

<a id="sym-420491"></a>

## draco::PointAttribute::CopyFrom

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 50 · prototype

```
void draco::PointAttribute::CopyFrom(const PointAttribute & src_att)
```

Комментарий исходника

```
Copies attribute data from the provided |src_att| attribute.
```

<a id="sym-420492"></a>

## draco::PointAttribute::Reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 53 · prototype

```
bool draco::PointAttribute::Reset(size_t num_attribute_values)
```

Комментарий исходника

```
Prepares the attribute storage for the specified number of entries.
```

<a id="sym-420493"></a>

## draco::PointAttribute::size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 55 · function

```
size_t draco::PointAttribute::size() const
```

AST · строки 55–55

```
55 Возвращает num_unique_entries_
```

<a id="sym-420494"></a>

## draco::PointAttribute::mapped_index

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 56 · function

```
AttributeValueIndex draco::PointAttribute::mapped_index(PointIndex point_index) const
```

AST · строки 56–61

```
57 Если (identity_mapping_)
58   Возвращает AttributeValueIndex(point_index.value())
60 Возвращает indices_map_[point_index]
```

<a id="sym-420495"></a>

## draco::PointAttribute::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 62 · function

```
DataBuffer * draco::PointAttribute::buffer() const
```

Возвращает результат attribute_buffer_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает attribute_buffer_.get()
```

<a id="sym-420496"></a>

## draco::PointAttribute::is_mapping_identity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 63 · function

```
bool draco::PointAttribute::is_mapping_identity() const
```

AST · строки 63–63

```
63 Возвращает identity_mapping_
```

<a id="sym-420497"></a>

## draco::PointAttribute::indices_map_size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 64 · function

```
size_t draco::PointAttribute::indices_map_size() const
```

AST · строки 64–69

```
65 Если (is_mapping_identity())
66   Возвращает 0
68 Возвращает indices_map_.size()
```

<a id="sym-420498"></a>

## draco::PointAttribute::GetAddressOfMappedIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 71 · function

```
const uint8_t * draco::PointAttribute::GetAddressOfMappedIndex(PointIndex point_index) const
```

AST · строки 71–73

```
72 Возвращает GetAddress(mapped_index(point_index))
```

<a id="sym-420499"></a>

## draco::PointAttribute::Resize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 82 · prototype

```
void draco::PointAttribute::Resize(size_t new_num_unique_entries)
```

Комментарий исходника

```
Sets the new number of unique attribute entries for the attribute. The
function resizes the attribute storage to hold |num_attribute_values|
entries.
All previous entries with AttributeValueIndex < |num_attribute_values|
are preserved. Caller needs to ensure that the PointAttribute is still
valid after the resizing operation (that is, each point is mapped to a
valid attribute value).
```

<a id="sym-420500"></a>

## draco::PointAttribute::SetIdentityMapping

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 88 · function

```
void draco::PointAttribute::SetIdentityMapping()
```

AST · строки 88–91

```
89 Записывает в identity_mapping_ значение true
90 Вызывает indices_map_.clear()
```

<a id="sym-420501"></a>

## draco::PointAttribute::SetExplicitMapping

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 94 · function

```
void draco::PointAttribute::SetExplicitMapping(size_t num_points)
```

AST · строки 94–97

```
95 Записывает в identity_mapping_ значение false
96 Вызывает indices_map_.resize(num_points, kInvalidAttributeValueIndex)
```

<a id="sym-420502"></a>

## draco::PointAttribute::SetPointMapEntry

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 100 · function

```
void draco::PointAttribute::SetPointMapEntry(PointIndex point_index,AttributeValueIndex entry_index)
```

AST · строки 100–104

```
102 Вызывает DRACO_DCHECK(!identity_mapping_)
103 Записывает в indices_map_[point_index] значение entry_index
```

<a id="sym-420503"></a>

## draco::PointAttribute::GetMappedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 108 · function

```
void draco::PointAttribute::GetMappedValue(PointIndex point_index,void * out_data) const
```

AST · строки 108–110

```
109 Возвращает GetValue(mapped_index(point_index), out_data)
```

<a id="sym-420504"></a>

## draco::PointAttribute::DeduplicateValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 116 · prototype

```
AttributeValueIndex::ValueType draco::PointAttribute::DeduplicateValues(const GeometryAttribute & in_att)
```

Комментарий исходника

```
Deduplicate |in_att| values into |this| attribute. |in_att| can be equal
to |this|.
Returns -1 if the deduplication failed.
```

<a id="sym-420505"></a>

## draco::PointAttribute::DeduplicateValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 121 · prototype

```
AttributeValueIndex::ValueType draco::PointAttribute::DeduplicateValues(const GeometryAttribute & in_att,AttributeValueIndex in_att_offset)
```

Комментарий исходника

```
Same as above but the values read from |in_att| are sampled with the
provided offset |in_att_offset|.
```

<a id="sym-420506"></a>

## draco::PointAttribute::SetAttributeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 128 · function

```
void draco::PointAttribute::SetAttributeTransformData(std::unique_ptr<AttributeTransformData> transform_data)
```

AST · строки 128–131

```
130 Записывает в attribute_transform_data_ значение std::move(transform_data)
```

<a id="sym-420507"></a>

## draco::PointAttribute::GetAttributeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 132 · function

```
const AttributeTransformData * draco::PointAttribute::GetAttributeTransformData() const
```

Возвращает результат attribute_transform_data_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает attribute_transform_data_.get()
```

<a id="sym-420508"></a>

## draco::PointAttribute::RemoveUnusedValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 139 · prototype

```
void draco::PointAttribute::RemoveUnusedValues()
```

Комментарий исходника

```
Removes unused values from the attribute. Value is unused when no point
is mapped to the value. Only applicable when the mapping is not identity.
```

<a id="sym-420509"></a>

## draco::PointAttribute::DeduplicateTypedValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 145 · prototype

```
AttributeValueIndex::ValueType draco::PointAttribute::DeduplicateTypedValues(const GeometryAttribute & in_att,AttributeValueIndex in_att_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-420510"></a>

## draco::PointAttribute::DeduplicateFormattedValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 148 · prototype

```
AttributeValueIndex::ValueType draco::PointAttribute::DeduplicateFormattedValues(const GeometryAttribute & in_att,AttributeValueIndex in_att_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-420511"></a>

## draco::PointAttributeHasher::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/attributes/point_attribute.h, строка 172 · function

```
size_t draco::PointAttributeHasher::operator ()(const PointAttribute & attribute) const
```

AST · строки 172–191

```
173 Объявляет — GeometryAttributeHasher base_hasher;
174 Объявляет — size_t hash = base_hasher(attribute);
175 Записывает в hash значение HashCombine(attribute.identity_mapping_, hash)
176 Записывает в hash значение HashCombine(attribute.num_unique_entries_, hash)
177 Записывает в hash значение HashCombine(attribute.indices_map_.size(), hash)
178 Если (!attribute.indices_map_.empty())
179   Объявляет — const uint64_t indices_hash = FingerprintString( reinterpret_cast<const char *>(attribute.indices_map_.data()), attribute.indices_map_.size());
182   Записывает в hash значение HashCombine(indices_hash, hash)
184 Если (attribute.attribute_buffer_ != nullptr)
185   Объявляет — const uint64_t buffer_hash = FingerprintString( reinterpret_cast<const char *>(attribute.attribute_buffer_->data()), attribute.attribute_buffer_->data_size());
188   Записывает в hash значение HashCombine(buffer_hash, hash)
190 Возвращает hash
```

<a id="sym-420512"></a>

## draco::AttributesDecoder::AttributesDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 34 · prototype

```
draco::AttributesDecoder::AttributesDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-420513"></a>

## draco::AttributesDecoder::~AttributesDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 35 · prototype

```
draco::AttributesDecoder::~AttributesDecoder()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420514"></a>

## draco::AttributesDecoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 39 · prototype

```
bool draco::AttributesDecoder::Init(PointCloudDecoder * decoder,PointCloud * pc)
```

Комментарий исходника

```
Called after all attribute decoders are created. It can be used to perform
any custom initialization.
```

<a id="sym-420515"></a>

## draco::AttributesDecoder::DecodeAttributesDecoderData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 42 · prototype

```
bool draco::AttributesDecoder::DecodeAttributesDecoderData(DecoderBuffer * in_buffer)
```

Комментарий исходника

```
Decodes any attribute decoder specific data from the |in_buffer|.
```

<a id="sym-420516"></a>

## draco::AttributesDecoder::GetAttributeId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 44 · function

```
int32_t draco::AttributesDecoder::GetAttributeId(int i) const
```

Возвращает результат индексирования point_attribute_ids_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа point_attribute_ids_.

AST · строки 44–46

```
45 Возвращает point_attribute_ids_[i]
```

<a id="sym-420517"></a>

## draco::AttributesDecoder::GetNumAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 47 · function

```
int32_t draco::AttributesDecoder::GetNumAttributes() const
```

AST · строки 47–49

```
48 Возвращает static_cast<int32_t>(point_attribute_ids_.size())
```

<a id="sym-420518"></a>

## draco::AttributesDecoder::GetDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 50 · function

```
PointCloudDecoder * draco::AttributesDecoder::GetDecoder() const
```

AST · строки 50–52

```
51 Возвращает point_cloud_decoder_
```

<a id="sym-420519"></a>

## draco::AttributesDecoder::DecodeAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 55 · function

```
bool draco::AttributesDecoder::DecodeAttributes(DecoderBuffer * in_buffer)
```

AST · строки 55–66

```
56 Если (!DecodePortableAttributes(in_buffer))
57   Возвращает false
59 Если (!DecodeDataNeededByPortableTransforms(in_buffer))
60   Возвращает false
62 Если (!TransformAttributesToOriginalFormat())
63   Возвращает false
65 Возвращает true
```

<a id="sym-420520"></a>

## draco::AttributesDecoder::GetLocalIdForPointAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 69 · function

```
int32_t draco::AttributesDecoder::GetLocalIdForPointAttribute(int32_t point_attribute_id) const
```

AST · строки 69–76

```
70 Объявляет — const int id_map_size = static_cast<int>(point_attribute_to_local_id_map_.size());
72 Если (point_attribute_id >= id_map_size)
73   Возвращает -1
75 Возвращает point_attribute_to_local_id_map_[point_attribute_id]
```

<a id="sym-420521"></a>

## draco::AttributesDecoder::DecodePortableAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 77 · prototype

```
bool draco::AttributesDecoder::DecodePortableAttributes(DecoderBuffer * in_buffer)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420522"></a>

## draco::AttributesDecoder::DecodeDataNeededByPortableTransforms

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 78 · function

```
bool draco::AttributesDecoder::DecodeDataNeededByPortableTransforms(DecoderBuffer * in_buffer)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–80

```
79 Возвращает true
```

<a id="sym-420523"></a>

## draco::AttributesDecoder::TransformAttributesToOriginalFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder.h, строка 81 · function

```
bool draco::AttributesDecoder::TransformAttributesToOriginalFormat()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-420524"></a>

## draco::AttributesDecoderInterface::AttributesDecoderInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder_interface.h, строка 33 · prototype

```
draco::AttributesDecoderInterface::AttributesDecoderInterface()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420525"></a>

## draco::AttributesDecoderInterface::~AttributesDecoderInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder_interface.h, строка 34 · prototype

```
draco::AttributesDecoderInterface::~AttributesDecoderInterface()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420526"></a>

## draco::AttributesDecoderInterface::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder_interface.h, строка 38 · prototype

```
bool draco::AttributesDecoderInterface::Init(PointCloudDecoder * decoder,PointCloud * pc)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420527"></a>

## draco::AttributesDecoderInterface::DecodeAttributesDecoderData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder_interface.h, строка 41 · prototype

```
bool draco::AttributesDecoderInterface::DecodeAttributesDecoderData(DecoderBuffer * in_buffer)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420528"></a>

## draco::AttributesDecoderInterface::DecodeAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder_interface.h, строка 45 · prototype

```
bool draco::AttributesDecoderInterface::DecodeAttributes(DecoderBuffer * in_buffer)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420529"></a>

## draco::AttributesDecoderInterface::GetAttributeId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder_interface.h, строка 47 · prototype

```
int32_t draco::AttributesDecoderInterface::GetAttributeId(int i) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420530"></a>

## draco::AttributesDecoderInterface::GetNumAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder_interface.h, строка 48 · prototype

```
int32_t draco::AttributesDecoderInterface::GetNumAttributes() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420531"></a>

## draco::AttributesDecoderInterface::GetDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder_interface.h, строка 49 · prototype

```
PointCloudDecoder * draco::AttributesDecoderInterface::GetDecoder() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420532"></a>

## draco::AttributesDecoderInterface::GetPortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_decoder_interface.h, строка 54 · function

```
const PointAttribute * draco::AttributesDecoderInterface::GetPortableAttribute(int32_t)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 54–57

```
56 Возвращает nullptr
```

<a id="sym-420533"></a>

## draco::AttributesEncoder::AttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 31 · prototype

```
draco::AttributesEncoder::AttributesEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-420534"></a>

## draco::AttributesEncoder::AttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 33 · prototype

```
draco::AttributesEncoder::AttributesEncoder(int point_attrib_id)
```

Комментарий исходника

```
Constructs an attribute encoder associated with a given point attribute.
```

<a id="sym-420535"></a>

## draco::AttributesEncoder::~AttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 34 · prototype

```
draco::AttributesEncoder::~AttributesEncoder()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420536"></a>

## draco::AttributesEncoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 40 · prototype

```
bool draco::AttributesEncoder::Init(PointCloudEncoder * encoder,const PointCloud * pc)
```

Комментарий исходника

```
Called after all attribute encoders are created. It can be used to perform
any custom initialization, including setting up attribute dependencies.
Note: no data should be encoded in this function, because the decoder may
process encoders in a different order from the decoder.
```

<a id="sym-420537"></a>

## draco::AttributesEncoder::EncodeAttributesEncoderData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 43 · prototype

```
bool draco::AttributesEncoder::EncodeAttributesEncoderData(EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encodes data needed by the target attribute decoder.
```

<a id="sym-420538"></a>

## draco::AttributesEncoder::GetUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 47 · prototype

```
uint8_t draco::AttributesEncoder::GetUniqueId() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420539"></a>

## draco::AttributesEncoder::EncodeAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 50 · function

```
bool draco::AttributesEncoder::EncodeAttributes(EncoderBuffer * out_buffer)
```

AST · строки 50–64

```
51 Если (!TransformAttributesToPortableFormat())
52   Возвращает false
54 Если (!EncodePortableAttributes(out_buffer))
55   Возвращает false
60 Если (!EncodeDataNeededByPortableTransforms(out_buffer))
61   Возвращает false
63 Возвращает true
```

<a id="sym-420540"></a>

## draco::AttributesEncoder::NumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 69 · function

```
int draco::AttributesEncoder::NumParentAttributes(int32_t) const
```

AST · строки 69–71

```
70 Возвращает 0
```

<a id="sym-420541"></a>

## draco::AttributesEncoder::GetParentAttributeId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 73 · function

```
int draco::AttributesEncoder::GetParentAttributeId(int32_t,int32_t) const
```

AST · строки 73–76

```
75 Возвращает -1
```

<a id="sym-420542"></a>

## draco::AttributesEncoder::MarkParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 79 · function

```
bool draco::AttributesEncoder::MarkParentAttribute(int32_t)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–81

```
80 Возвращает false
```

<a id="sym-420543"></a>

## draco::AttributesEncoder::GetPortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 86 · function

```
const PointAttribute * draco::AttributesEncoder::GetPortableAttribute(int32_t)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 86–89

```
88 Возвращает nullptr
```

<a id="sym-420544"></a>

## draco::AttributesEncoder::AddAttributeId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 91 · function

```
void draco::AttributesEncoder::AddAttributeId(int32_t id)
```

AST · строки 91–98

```
92 Вызывает point_attribute_ids_.push_back(id)
93 Если (id >= static_cast<int32_t>(point_attribute_to_local_id_map_.size()))
94   Вызывает point_attribute_to_local_id_map_.resize(id + 1, -1)
96 Записывает в point_attribute_to_local_id_map_[id] значение static_cast<int32_t>(point_attribute_ids_.size()) - 1
```

<a id="sym-420545"></a>

## draco::AttributesEncoder::SetAttributeIds

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 101 · function

```
void draco::AttributesEncoder::SetAttributeIds(const std::vector<int32_t> & point_attribute_ids)
```

AST · строки 101–107

```
102 Вызывает point_attribute_ids_.clear()
103 Вызывает point_attribute_to_local_id_map_.clear()
104 Перебор — for (int32_t att_id : point_attribute_ids)
105   Вызывает AddAttributeId(att_id)
```

<a id="sym-420546"></a>

## draco::AttributesEncoder::GetAttributeId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 109 · function

```
int32_t draco::AttributesEncoder::GetAttributeId(int i) const
```

Возвращает результат индексирования point_attribute_ids_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа point_attribute_ids_.

AST · строки 109–109

```
109 Возвращает point_attribute_ids_[i]
```

<a id="sym-420547"></a>

## draco::AttributesEncoder::num_attributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 110 · function

```
uint32_t draco::AttributesEncoder::num_attributes() const
```

AST · строки 110–112

```
111 Возвращает static_cast<uint32_t>(point_attribute_ids_.size())
```

<a id="sym-420548"></a>

## draco::AttributesEncoder::encoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 113 · function

```
PointCloudEncoder * draco::AttributesEncoder::encoder() const
```

AST · строки 113–113

```
113 Возвращает point_cloud_encoder_
```

<a id="sym-420549"></a>

## draco::AttributesEncoder::TransformAttributesToPortableFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 118 · function

```
bool draco::AttributesEncoder::TransformAttributesToPortableFormat()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-420550"></a>

## draco::AttributesEncoder::EncodePortableAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 123 · prototype

```
bool draco::AttributesEncoder::EncodePortableAttributes(EncoderBuffer * out_buffer)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420551"></a>

## draco::AttributesEncoder::EncodeDataNeededByPortableTransforms

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 127 · function

```
bool draco::AttributesEncoder::EncodeDataNeededByPortableTransforms(EncoderBuffer * out_buffer)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 127–129

```
128 Возвращает true
```

<a id="sym-420552"></a>

## draco::AttributesEncoder::GetLocalIdForPointAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/attributes_encoder.h, строка 131 · function

```
int32_t draco::AttributesEncoder::GetLocalIdForPointAttribute(int32_t point_attribute_id) const
```

AST · строки 131–138

```
132 Объявляет — const int id_map_size = static_cast<int>(point_attribute_to_local_id_map_.size());
134 Если (point_attribute_id >= id_map_size)
135   Возвращает -1
137 Возвращает point_attribute_to_local_id_map_[point_attribute_id]
```

<a id="sym-420553"></a>

## draco::KdTreeAttributesDecoder::KdTreeAttributesDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_decoder.h, строка 26 · prototype

```
draco::KdTreeAttributesDecoder::KdTreeAttributesDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-420554"></a>

## draco::KdTreeAttributesDecoder::DecodePortableAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_decoder.h, строка 29 · prototype

```
bool draco::KdTreeAttributesDecoder::DecodePortableAttributes(DecoderBuffer * in_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420555"></a>

## draco::KdTreeAttributesDecoder::DecodeDataNeededByPortableTransforms

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_decoder.h, строка 30 · prototype

```
bool draco::KdTreeAttributesDecoder::DecodeDataNeededByPortableTransforms(DecoderBuffer * in_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420556"></a>

## draco::KdTreeAttributesDecoder::TransformAttributesToOriginalFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_decoder.h, строка 31 · prototype

```
bool draco::KdTreeAttributesDecoder::TransformAttributesToOriginalFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-420557"></a>

## draco::KdTreeAttributesDecoder::DecodePoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_decoder.h, строка 35 · prototype

```
bool draco::KdTreeAttributesDecoder::DecodePoints(int total_dimensionality,int num_expected_points,DecoderBuffer * in_buffer,OutIteratorT * out_iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-420558"></a>

## draco::KdTreeAttributesDecoder::TransformAttributeBackToSignedType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_decoder.h, строка 39 · prototype

```
bool draco::KdTreeAttributesDecoder::TransformAttributeBackToSignedType(PointAttribute * att,int num_processed_signed_components)
```

Реализация для этой записи пока не установлена.

<a id="sym-420559"></a>

## draco::KdTreeAttributesEncoder::KdTreeAttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_encoder.h, строка 29 · prototype

```
draco::KdTreeAttributesEncoder::KdTreeAttributesEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-420560"></a>

## draco::KdTreeAttributesEncoder::KdTreeAttributesEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_encoder.h, строка 30 · prototype

```
draco::KdTreeAttributesEncoder::KdTreeAttributesEncoder(int att_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-420561"></a>

## draco::KdTreeAttributesEncoder::GetUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_encoder.h, строка 32 · function

```
uint8_t draco::KdTreeAttributesEncoder::GetUniqueId() const
```

AST · строки 32–32

```
32 Возвращает KD_TREE_ATTRIBUTE_ENCODER
```

<a id="sym-420562"></a>

## draco::KdTreeAttributesEncoder::TransformAttributesToPortableFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_encoder.h, строка 35 · prototype

```
bool draco::KdTreeAttributesEncoder::TransformAttributesToPortableFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-420563"></a>

## draco::KdTreeAttributesEncoder::EncodePortableAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_encoder.h, строка 36 · prototype

```
bool draco::KdTreeAttributesEncoder::EncodePortableAttributes(EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420564"></a>

## draco::KdTreeAttributesEncoder::EncodeDataNeededByPortableTransforms

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/kd_tree_attributes_encoder.h, строка 37 · prototype

```
bool draco::KdTreeAttributesEncoder::EncodeDataNeededByPortableTransforms(EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420565"></a>

## draco::LinearSequencer::LinearSequencer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/linear_sequencer.h, строка 26 · function

```
draco::LinearSequencer::LinearSequencer(int32_t num_points)
```

AST · строки 26–26

```
26 Инициализирует — : num_points_(num_points)
26 Пустое тело функции.
```

<a id="sym-420566"></a>

## draco::LinearSequencer::UpdatePointToAttributeIndexMapping

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/linear_sequencer.h, строка 28 · function

```
bool draco::LinearSequencer::UpdatePointToAttributeIndexMapping(PointAttribute * attribute)
```

AST · строки 28–31

```
29 Вызывает attribute->SetIdentityMapping()
30 Возвращает true
```

<a id="sym-420567"></a>

## draco::LinearSequencer::GenerateSequenceInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/linear_sequencer.h, строка 34 · function

```
bool draco::LinearSequencer::GenerateSequenceInternal()
```

AST · строки 34–43

```
35 Если (num_points_ < 0)
36   Возвращает false
38 Вызывает out_point_ids()->resize(num_points_)
39 Цикл — for (int i = 0; i < num_points_; ++i)
40   Записывает в out_point_ids()->at(i) значение PointIndex(i)
42 Возвращает true
```

<a id="sym-420568"></a>

## draco::MeshAttributeIndicesEncodingData::MeshAttributeIndicesEncodingData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/mesh_attribute_indices_encoding_data.h, строка 28 · function

```
draco::MeshAttributeIndicesEncodingData::MeshAttributeIndicesEncodingData()
```

AST · строки 28–28

```
28 Инициализирует — : num_values(0)
28 Пустое тело функции.
```

<a id="sym-420569"></a>

## draco::MeshAttributeIndicesEncodingData::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/mesh_attribute_indices_encoding_data.h, строка 30 · function

```
void draco::MeshAttributeIndicesEncodingData::Init(int num_vertices)
```

AST · строки 30–35

```
31 Вызывает vertex_to_encoded_attribute_value_index_map.resize(num_vertices)
34 Вызывает encoded_attribute_value_index_to_corner_map.reserve(num_vertices)
```

<a id="sym-420570"></a>

## draco::OctahedronToolBox::OctahedronToolBox

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 52 · function

```
draco::OctahedronToolBox::OctahedronToolBox()
```

AST · строки 52–57

```
53 Инициализирует — : quantization_bits_(-1), max_quantized_value_(-1), max_value_(-1), dequantization_scale_(1.f), center_value_(-1)
57 Пустое тело функции.
```

<a id="sym-420571"></a>

## draco::OctahedronToolBox::SetQuantizationBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 59 · function

```
bool draco::OctahedronToolBox::SetQuantizationBits(int32_t q)
```

AST · строки 59–69

```
60 Если (q < 2 || q > 30)
61   Возвращает false
63 Записывает в quantization_bits_ значение q
64 Записывает в max_quantized_value_ значение (1u << quantization_bits_) - 1
65 Записывает в max_value_ значение max_quantized_value_ - 1
66 Записывает в dequantization_scale_ значение 2.f / max_value_
67 Записывает в center_value_ значение max_value_ / 2
68 Возвращает true
```

<a id="sym-420572"></a>

## draco::OctahedronToolBox::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 70 · function

```
bool draco::OctahedronToolBox::IsInitialized() const
```

Результат определяет оператор != для левого операнда quantization_bits_ и правого операнда -1.

AST · строки 70–70

```
70 Возвращает quantization_bits_ != -1
```

<a id="sym-420573"></a>

## draco::OctahedronToolBox::CanonicalizeOctahedralCoords

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 75 · function

```
void draco::OctahedronToolBox::CanonicalizeOctahedralCoords(int32_t s,int32_t t,int32_t * out_s,int32_t * out_t) const
```

AST · строки 75–93

```
77 Если ((s == 0 && t == 0) || (s == 0 && t == max_value_) || (s == max_value_ && t == 0))
79   Записывает в s значение max_value_
80   Записывает в t значение max_value_
81 Иначе
81   Если (s == 0 && t > center_value_)
82     Записывает в t значение center_value_ - (t - center_value_)
83   Иначе
83     Если (s == max_value_ && t < center_value_)
84       Записывает в t значение center_value_ + (center_value_ - t)
85     Иначе
85       Если (t == max_value_ && s < center_value_)
86         Записывает в s значение center_value_ + (center_value_ - s)
87       Иначе
87         Если (t == 0 && s > center_value_)
88           Записывает в s значение center_value_ - (s - center_value_)
91 Записывает в *out_s значение s
92 Записывает в *out_t значение t
```

<a id="sym-420574"></a>

## draco::OctahedronToolBox::IntegerVectorToQuantizedOctahedralCoords

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 97 · function

```
void draco::OctahedronToolBox::IntegerVectorToQuantizedOctahedralCoords(const int32_t * int_vec,int32_t * out_s,int32_t * out_t) const
```

AST · строки 97–122

```
100 Вызывает DRACO_DCHECK_EQ( std::abs(int_vec[0]) + std::abs(int_vec[1]) + std::abs(int_vec[2]), center_value_)
103 Объявляет — int32_t s, t;
104 Если (int_vec[0] >= 0)
106   Записывает в s значение (int_vec[1] + center_value_)
107   Записывает в t значение (int_vec[2] + center_value_)
108 Иначе
110   Если (int_vec[1] < 0)
111     Записывает в s значение std::abs(int_vec[2])
112   Иначе
113     Записывает в s значение (max_value_ - std::abs(int_vec[2]))
115   Если (int_vec[2] < 0)
116     Записывает в t значение std::abs(int_vec[1])
117   Иначе
118     Записывает в t значение (max_value_ - std::abs(int_vec[1]))
121 Вызывает CanonicalizeOctahedralCoords(s, t, out_s, out_t)
```

<a id="sym-420575"></a>

## draco::OctahedronToolBox::FloatVectorToQuantizedOctahedralCoords

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 125 · function

```
void draco::OctahedronToolBox::FloatVectorToQuantizedOctahedralCoords(const T * vector,int32_t * out_s,int32_t * out_t) const
```

AST · строки 125–169

```
127 Объявляет — const double abs_sum = std::abs(static_cast<double>(vector[0])) + std::abs(static_cast<double>(vector[1])) + std::abs(static_cast<double>(vector[2]));
132 Объявляет — double scaled_vector[3];
133 Если (abs_sum > 1e-6)
135   Объявляет — const double scale = 1.0 / abs_sum;
136   Записывает в scaled_vector[0] значение vector[0] * scale
137   Записывает в scaled_vector[1] значение vector[1] * scale
138   Записывает в scaled_vector[2] значение vector[2] * scale
139 Иначе
140   Записывает в scaled_vector[0] значение 1.0
141   Записывает в scaled_vector[1] значение 0
142   Записывает в scaled_vector[2] значение 0
146 Объявляет — int32_t int_vec[3];
147 Записывает в int_vec[0] значение static_cast<int32_t>(floor(scaled_vector[0] * center_value_ + 0.5))
149 Записывает в int_vec[1] значение static_cast<int32_t>(floor(scaled_vector[1] * center_value_ + 0.5))
152 Записывает в int_vec[2] значение center_value_ - std::abs(int_vec[0]) - std::abs(int_vec[1])
153 Если (int_vec[2] < 0)
156   Если (int_vec[1] > 0)
157     Обновляет int_vec[1] операцией += с int_vec[2]
158   Иначе
159     Обновляет int_vec[1] операцией -= с int_vec[2]
161   Записывает в int_vec[2] значение 0
164 Если (scaled_vector[2] < 0)
165   Обновляет int_vec[2] операцией *= с -1
168 Вызывает IntegerVectorToQuantizedOctahedralCoords(int_vec, out_s, out_t)
```

<a id="sym-420576"></a>

## draco::OctahedronToolBox::CanonicalizeIntegerVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 173 · function

```
void draco::OctahedronToolBox::CanonicalizeIntegerVector(T * vec) const
```

AST · строки 173–195

```
174 Операция — static_assert(std::is_integral<T>::value, "T must be an integral type.");
175 Операция — static_assert(std::is_signed<T>::value, "T must be a signed type.");
176 Объявляет — const int64_t abs_sum = static_cast<int64_t>(std::abs(vec[0])) + static_cast<int64_t>(std::abs(vec[1])) + static_cast<int64_t>(std::abs(vec[2]));
180 Если (abs_sum == 0)
181   Записывает в vec[0] значение center_value_
182 Иначе
183   Записывает в vec[0] значение (static_cast<int64_t>(vec[0]) * static_cast<int64_t>(center_value_)) / abs_sum
186   Записывает в vec[1] значение (static_cast<int64_t>(vec[1]) * static_cast<int64_t>(center_value_)) / abs_sum
189   Если (vec[2] >= 0)
190     Записывает в vec[2] значение center_value_ - std::abs(vec[0]) - std::abs(vec[1])
191   Иначе
192     Записывает в vec[2] значение -(center_value_ - std::abs(vec[0]) - std::abs(vec[1]))
```

<a id="sym-420577"></a>

## draco::OctahedronToolBox::QuantizedOctahedralCoordsToUnitVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 197 · function

```
void draco::OctahedronToolBox::QuantizedOctahedralCoordsToUnitVector(int32_t in_s,int32_t in_t,float * out_vector) const
```

Передаёт управление OctahedralCoordsToUnitVector с аргументами in_s * dequantization_scale_ - 1.f, in_t * dequantization_scale_ - 1.f, out_vector. Сам вызов записан как отдельная инструкция.

AST · строки 197–202

```
199 Вызывает OctahedralCoordsToUnitVector(in_s * dequantization_scale_ - 1.f, in_t * dequantization_scale_ - 1.f, out_vector)
```

<a id="sym-420578"></a>

## draco::OctahedronToolBox::IsInDiamond

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 205 · function

```
bool draco::OctahedronToolBox::IsInDiamond(const int32_t & s,const int32_t & t) const
```

AST · строки 205–214

```
207 Вызывает DRACO_DCHECK_LE(s, center_value_)
208 Вызывает DRACO_DCHECK_LE(t, center_value_)
209 Вызывает DRACO_DCHECK_GE(s, -center_value_)
210 Вызывает DRACO_DCHECK_GE(t, -center_value_)
211 Объявляет — const uint32_t st = static_cast<uint32_t>(std::abs(s)) + static_cast<uint32_t>(std::abs(t));
213 Возвращает st <= center_value_
```

<a id="sym-420579"></a>

## draco::OctahedronToolBox::InvertDiamond

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 216 · function

```
void draco::OctahedronToolBox::InvertDiamond(int32_t * s,int32_t * t) const
```

AST · строки 216–258

```
218 Вызывает DRACO_DCHECK_LE(*s, center_value_)
219 Вызывает DRACO_DCHECK_LE(*t, center_value_)
220 Вызывает DRACO_DCHECK_GE(*s, -center_value_)
221 Вызывает DRACO_DCHECK_GE(*t, -center_value_)
222 Объявляет — int32_t sign_s = 0;
223 Объявляет — int32_t sign_t = 0;
224 Если (*s >= 0 && *t >= 0)
225   Записывает в sign_s значение 1
226   Записывает в sign_t значение 1
227 Иначе
227   Если (*s <= 0 && *t <= 0)
228     Записывает в sign_s значение -1
229     Записывает в sign_t значение -1
230   Иначе
231     Записывает в sign_s значение (*s > 0) ? 1 : -1
232     Записывает в sign_t значение (*t > 0) ? 1 : -1
238 Объявляет — const uint32_t corner_point_s = sign_s * center_value_;
239 Объявляет — const uint32_t corner_point_t = sign_t * center_value_;
240 Объявляет — uint32_t us = *s;
241 Объявляет — uint32_t ut = *t;
242 Записывает в us значение us + us - corner_point_s
243 Записывает в ut значение ut + ut - corner_point_t
244 Если (sign_s * sign_t >= 0)
245   Объявляет — uint32_t temp = us;
246   Записывает в us значение -ut
247   Записывает в ut значение -temp
248 Иначе
249   Вызывает std::swap(us, ut)
251 Записывает в us значение us + corner_point_s
252 Записывает в ut значение ut + corner_point_t
254 Записывает в *s значение us
255 Записывает в *t значение ut
256 Обновляет *s операцией /= с 2
257 Обновляет *t операцией /= с 2
```

<a id="sym-420580"></a>

## draco::OctahedronToolBox::InvertDirection

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 260 · function

```
void draco::OctahedronToolBox::InvertDirection(int32_t * s,int32_t * t) const
```

AST · строки 260–269

```
262 Вызывает DRACO_DCHECK_LE(*s, center_value_)
263 Вызывает DRACO_DCHECK_LE(*t, center_value_)
264 Вызывает DRACO_DCHECK_GE(*s, -center_value_)
265 Вызывает DRACO_DCHECK_GE(*t, -center_value_)
266 Обновляет *s операцией *= с -1
267 Обновляет *t операцией *= с -1
268 Вызывает this->InvertDiamond(s, t)
```

<a id="sym-420581"></a>

## draco::OctahedronToolBox::ModMax

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 272 · function

```
int32_t draco::OctahedronToolBox::ModMax(int32_t x) const
```

AST · строки 272–280

```
273 Если (x > this->center_value())
274   Возвращает x - this->max_quantized_value()
276 Если (x < -this->center_value())
277   Возвращает x + this->max_quantized_value()
279 Возвращает x
```

<a id="sym-420582"></a>

## draco::OctahedronToolBox::MakePositive

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 283 · function

```
int32_t draco::OctahedronToolBox::MakePositive(int32_t x) const
```

AST · строки 283–289

```
284 Вызывает DRACO_DCHECK_LE(x, this->center_value() * 2)
285 Если (x < 0)
286   Возвращает x + this->max_quantized_value()
288 Возвращает x
```

<a id="sym-420583"></a>

## draco::OctahedronToolBox::quantization_bits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 291 · function

```
int32_t draco::OctahedronToolBox::quantization_bits() const
```

AST · строки 291–291

```
291 Возвращает quantization_bits_
```

<a id="sym-420584"></a>

## draco::OctahedronToolBox::max_quantized_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 292 · function

```
int32_t draco::OctahedronToolBox::max_quantized_value() const
```

AST · строки 292–292

```
292 Возвращает max_quantized_value_
```

<a id="sym-420585"></a>

## draco::OctahedronToolBox::max_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 293 · function

```
int32_t draco::OctahedronToolBox::max_value() const
```

AST · строки 293–293

```
293 Возвращает max_value_
```

<a id="sym-420586"></a>

## draco::OctahedronToolBox::center_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 294 · function

```
int32_t draco::OctahedronToolBox::center_value() const
```

AST · строки 294–294

```
294 Возвращает center_value_
```

<a id="sym-420587"></a>

## draco::OctahedronToolBox::OctahedralCoordsToUnitVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/normal_compression_utils.h, строка 297 · function

```
void draco::OctahedronToolBox::OctahedralCoordsToUnitVector(float in_s_scaled,float in_t_scaled,float * out_vector) const
```

AST · строки 297–362

```
328 Объявляет — float y = in_s_scaled;
329 Объявляет — float z = in_t_scaled;
333 Объявляет — const float x = 1.f - std::abs(y) - std::abs(z);
341 Объявляет — float x_offset = -x;
342 Записывает в x_offset значение x_offset < 0 ? 0 : x_offset
347 Обновляет y операцией += с y < 0 ? x_offset : -x_offset
348 Обновляет z операцией += с z < 0 ? x_offset : -x_offset
351 Объявляет — const float norm_squared = x * x + y * y + z * z;
352 Если (norm_squared < 1e-6)
353   Записывает в out_vector[0] значение 0
354   Записывает в out_vector[1] значение 0
355   Записывает в out_vector[2] значение 0
356 Иначе
357   Объявляет — const float d = 1.0f / std::sqrt(norm_squared);
358   Записывает в out_vector[0] значение x * d
359   Записывает в out_vector[1] значение y * d
360   Записывает в out_vector[2] значение z * d
```

<a id="sym-420588"></a>

## draco::PseudoPointD::PseudoPointD

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 43 · function

```
draco::PseudoPointD::PseudoPointD(internal_t * mem,internal_t dimension)
```

AST · строки 43–44

```
44 Инициализирует — : mem_(mem), dimension_(dimension)
44 Пустое тело функции.
```

<a id="sym-420589"></a>

## draco::PseudoPointD::swap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 47 · function

```
void draco::PseudoPointD::swap(PseudoPointD & other)
```

AST · строки 47–51

```
48 Цикл — for (internal_t dim = 0; dim < dimension_; dim += 1)
49   Вызывает std::swap(mem_[dim], other.mem_[dim])
```

<a id="sym-420590"></a>

## draco::PseudoPointD::PseudoPointD

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 53 · function

```
draco::PseudoPointD::PseudoPointD(const PseudoPointD & other)
```

AST · строки 53–54

```
54 Инициализирует — : mem_(other.mem_), dimension_(other.dimension_)
54 Пустое тело функции.
```

<a id="sym-420591"></a>

## draco::PseudoPointD::operator []

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 56 · function

```
const internal_t & draco::PseudoPointD::operator [](const size_t & n) const
```

Границы Ctags · строки 56–59

```
57 Вызывает DRACO_DCHECK_LT(n, dimension_)
58 Возвращает mem_[n]
```

<a id="sym-420592"></a>

## draco::PseudoPointD::operator []

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 60 · function

```
internal_t & draco::PseudoPointD::operator [](const size_t & n)
```

Границы Ctags · строки 60–63

```
61 Вызывает DRACO_DCHECK_LT(n, dimension_)
62 Возвращает mem_[n]
```

<a id="sym-420593"></a>

## draco::PseudoPointD::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 65 · function

```
bool draco::PseudoPointD::operator ==(const PseudoPointD & other) const
```

AST · строки 65–72

```
66 Цикл — for (auto dim = 0; dim < dimension_; dim += 1)
67   Если (mem_[dim] != other.mem_[dim])
68     Возвращает false
71 Возвращает true
```

<a id="sym-420594"></a>

## draco::PseudoPointD::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 73 · function

```
bool draco::PseudoPointD::operator !=(const PseudoPointD & other) const
```

AST с фрагментами · строки 73–75

```
74 Возвращает !this->operator==(other)
```

<a id="sym-420595"></a>

## draco::swap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 84 · function

```
void draco::swap(draco::PseudoPointD<internal_t> && a,draco::PseudoPointD<internal_t> && b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает a.swap(b)
```

<a id="sym-420596"></a>

## draco::swap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 89 · function

```
void draco::swap(draco::PseudoPointD<internal_t> & a,draco::PseudoPointD<internal_t> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает a.swap(b)
```

<a id="sym-420597"></a>

## draco::PointDVector::PointDVector

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 97 · function

```
draco::PointDVector::PointDVector(const uint32_t n_items,const uint32_t dimensionality)
```

AST · строки 97–102

```
98 Инициализирует — : n_items_(n_items), dimensionality_(dimensionality), item_size_bytes_(dimensionality * sizeof(internal_t)), data_(n_items * dimensionality), data0_(data_.data())
102 Пустое тело функции.
```

<a id="sym-420598"></a>

## draco::PointDVector::PointDVectorIterator::operator *

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 117 · function

```
PseudoPointD<internal_t> draco::PointDVector::PointDVectorIterator::operator *() const
```

AST · строки 117–120

```
118 Возвращает PseudoPointD<internal_t>(vec_->data0_ + item_ * dimensionality_, dimensionality_)
```

<a id="sym-420599"></a>

## draco::PointDVector::PointDVectorIterator::operator ++

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 121 · function

```
const PointDVectorIterator & draco::PointDVector::PointDVectorIterator::operator ++()
```

Границы Ctags · строки 121–124

```
122 Обновляет item_ операцией += с 1
123 Возвращает *this
```

<a id="sym-420600"></a>

## draco::PointDVector::PointDVectorIterator::operator --

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 125 · function

```
const PointDVectorIterator & draco::PointDVector::PointDVectorIterator::operator --()
```

Границы Ctags · строки 125–128

```
126 Обновляет item_ операцией -= с 1
127 Возвращает *this
```

<a id="sym-420601"></a>

## draco::PointDVector::PointDVectorIterator::operator ++

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 129 · function

```
PointDVectorIterator draco::PointDVector::PointDVectorIterator::operator ++(int32_t)
```

AST · строки 129–133

```
130 Объявляет — PointDVectorIterator copy(*this);
131 Обновляет item_ операцией += с 1
132 Возвращает copy
```

<a id="sym-420602"></a>

## draco::PointDVector::PointDVectorIterator::operator --

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 134 · function

```
PointDVectorIterator draco::PointDVector::PointDVectorIterator::operator --(int32_t)
```

AST · строки 134–138

```
135 Объявляет — PointDVectorIterator copy(*this);
136 Обновляет item_ операцией -= с 1
137 Возвращает copy
```

<a id="sym-420603"></a>

## draco::PointDVector::PointDVectorIterator::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 139 · function

```
PointDVectorIterator & draco::PointDVector::PointDVectorIterator::operator =(const PointDVectorIterator & other)
```

Границы Ctags · строки 139–142

```
140 Записывает в this->item_ значение other.item_
141 Возвращает *this
```

<a id="sym-420604"></a>

## draco::PointDVector::PointDVectorIterator::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 144 · function

```
bool draco::PointDVector::PointDVectorIterator::operator ==(const PointDVectorIterator & ref) const
```

Результат определяет оператор == для левого операнда item_ и правого операнда ref.item_.

AST · строки 144–146

```
145 Возвращает item_ == ref.item_
```

<a id="sym-420605"></a>

## draco::PointDVector::PointDVectorIterator::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 147 · function

```
bool draco::PointDVector::PointDVectorIterator::operator !=(const PointDVectorIterator & ref) const
```

Результат определяет оператор != для левого операнда item_ и правого операнда ref.item_.

AST · строки 147–149

```
148 Возвращает item_ != ref.item_
```

<a id="sym-420606"></a>

## draco::PointDVector::PointDVectorIterator::operator <

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 150 · function

```
bool draco::PointDVector::PointDVectorIterator::operator <(const PointDVectorIterator & ref) const
```

Результат определяет оператор < для левого операнда item_ и правого операнда ref.item_.

AST · строки 150–152

```
151 Возвращает item_ < ref.item_
```

<a id="sym-420607"></a>

## draco::PointDVector::PointDVectorIterator::operator >

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 153 · function

```
bool draco::PointDVector::PointDVectorIterator::operator >(const PointDVectorIterator & ref) const
```

Результат определяет оператор > для левого операнда item_ и правого операнда ref.item_.

AST · строки 153–155

```
154 Возвращает item_ > ref.item_
```

<a id="sym-420608"></a>

## draco::PointDVector::PointDVectorIterator::operator <=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 156 · function

```
bool draco::PointDVector::PointDVectorIterator::operator <=(const PointDVectorIterator & ref) const
```

Результат определяет оператор <= для левого операнда item_ и правого операнда ref.item_.

AST · строки 156–158

```
157 Возвращает item_ <= ref.item_
```

<a id="sym-420609"></a>

## draco::PointDVector::PointDVectorIterator::operator >=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 159 · function

```
bool draco::PointDVector::PointDVectorIterator::operator >=(const PointDVectorIterator & ref) const
```

Результат определяет оператор >= для левого операнда item_ и правого операнда ref.item_.

AST · строки 159–161

```
160 Возвращает item_ >= ref.item_
```

<a id="sym-420610"></a>

## draco::PointDVector::PointDVectorIterator::operator +

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 163 · function

```
PointDVectorIterator draco::PointDVector::PointDVectorIterator::operator +(const int32_t & add) const
```

AST · строки 163–166

```
164 Объявляет — PointDVectorIterator copy(vec_, item_ + add);
165 Возвращает copy
```

<a id="sym-420611"></a>

## draco::PointDVector::PointDVectorIterator::operator +=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 167 · function

```
PointDVectorIterator & draco::PointDVector::PointDVectorIterator::operator +=(const int32_t & add)
```

Границы Ctags · строки 167–170

```
168 Обновляет item_ операцией += с add
169 Возвращает *this
```

<a id="sym-420612"></a>

## draco::PointDVector::PointDVectorIterator::operator -

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 171 · function

```
PointDVectorIterator draco::PointDVector::PointDVectorIterator::operator -(const int32_t & sub) const
```

AST · строки 171–174

```
172 Объявляет — PointDVectorIterator copy(vec_, item_ - sub);
173 Возвращает copy
```

<a id="sym-420613"></a>

## draco::PointDVector::PointDVectorIterator::operator -

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 175 · function

```
size_t draco::PointDVector::PointDVectorIterator::operator -(const PointDVectorIterator & sub) const
```

AST · строки 175–177

```
176 Возвращает (item_ - sub.item_)
```

<a id="sym-420614"></a>

## draco::PointDVector::PointDVectorIterator::operator -=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 179 · function

```
PointDVectorIterator & draco::PointDVector::PointDVectorIterator::operator -=(const int32_t & sub)
```

Границы Ctags · строки 179–182

```
180 Обновляет item_ операцией -= с sub
181 Возвращает *this
```

<a id="sym-420615"></a>

## draco::PointDVector::PointDVectorIterator::operator []

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 184 · function

```
internal_t * draco::PointDVector::PointDVectorIterator::operator [](const size_t & n) const
```

AST · строки 184–186

```
185 Возвращает vec_->data0_ + (item_ + n) * dimensionality_
```

<a id="sym-420616"></a>

## draco::PointDVector::PointDVectorIterator::PointDVectorIterator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 189 · function

```
draco::PointDVector::PointDVectorIterator::PointDVectorIterator(PointDVector * vec,size_t start_item)
```

AST · строки 189–190

```
190 Инициализирует — : item_(start_item), vec_(vec), dimensionality_(vec->dimensionality_)
190 Пустое тело функции.
```

<a id="sym-420617"></a>

## draco::PointDVector::begin

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 198 · function

```
PointDVectorIterator draco::PointDVector::begin()
```

Возвращает результат PointDVectorIterator с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает PointDVectorIterator(this, 0)
```

<a id="sym-420618"></a>

## draco::PointDVector::end

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 199 · function

```
PointDVectorIterator draco::PointDVector::end()
```

Возвращает результат PointDVectorIterator с аргументами this, n_items_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает PointDVectorIterator(this, n_items_)
```

<a id="sym-420619"></a>

## draco::PointDVector::operator []

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 203 · function

```
internal_t * draco::PointDVector::operator [](const uint32_t index)
```

AST · строки 203–206

```
204 Вызывает DRACO_DCHECK_LT(index, n_items_)
205 Возвращает data0_ + index * dimensionality_
```

<a id="sym-420620"></a>

## draco::PointDVector::operator []

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 207 · function

```
const internal_t * draco::PointDVector::operator [](const uint32_t index) const
```

AST · строки 207–210

```
208 Вызывает DRACO_DCHECK_LT(index, n_items_)
209 Возвращает data0_ + index * dimensionality_
```

<a id="sym-420621"></a>

## draco::PointDVector::size

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 212 · function

```
uint32_t draco::PointDVector::size() const
```

AST · строки 212–212

```
212 Возвращает n_items_
```

<a id="sym-420622"></a>

## draco::PointDVector::GetBufferSize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 213 · function

```
size_t draco::PointDVector::GetBufferSize() const
```

Возвращает результат data_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает data_.size()
```

<a id="sym-420623"></a>

## draco::PointDVector::CopyItem

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 216 · function

```
void draco::PointDVector::CopyItem(const PointDVector & source,const internal_t source_index,const internal_t destination_index)
```

AST с фрагментами · строки 216–229

```
218 Вызывает DRACO_DCHECK(&source != this || (&source == this && source_index != destination_index))
220 Вызывает DRACO_DCHECK_LT(destination_index, n_items_)
221 Вызывает DRACO_DCHECK_LT(source_index, source.n_items_)
224 Вызывает DRACO_DCHECK_EQ(source.dimensionality_, dimensionality_)
226 Объявляет — const internal_t *ref = source[source_index];
227 Объявляет — internal_t *const dest = this->operator[](destination_index);
228 Вызывает std::memcpy(dest, ref, item_size_bytes_)
```

<a id="sym-420624"></a>

## draco::PointDVector::CopyAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 233 · function

```
void draco::PointDVector::CopyAttribute(const internal_t attribute_dimensionality,const internal_t offset_dimensionality,const internal_t index,const void * const attribute_item_data)
```

AST · строки 233–246

```
241 Объявляет — const size_t copy_size = sizeof(internal_t) * attribute_dimensionality;
244 Вызывает std::memcpy(data0_ + index * dimensionality_ + offset_dimensionality, attribute_item_data, copy_size)
```

<a id="sym-420625"></a>

## draco::PointDVector::CopyAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/point_d_vector.h, строка 248 · function

```
void draco::PointDVector::CopyAttribute(const internal_t attribute_dimensionality,const internal_t offset_dimensionality,const internal_t * const attribute_mem)
```

AST · строки 248–274

```
254 Вызывает DRACO_DCHECK_LT(offset_dimensionality, dimensionality_ - attribute_dimensionality)
257 Если (dimensionality_ == attribute_dimensionality)
258   Вызывает DRACO_DCHECK_EQ(offset_dimensionality, 0)
259   Объявляет — const size_t copy_size = sizeof(internal_t) * attribute_dimensionality * n_items_;
261   Вызывает std::memcpy(data0_, attribute_mem, copy_size)
262 Иначе
263   Объявляет — const size_t copy_size = sizeof(internal_t) * attribute_dimensionality;
264   Объявляет — internal_t *internal_data;
265   Объявляет — const internal_t *attribute_data;
266   Объявляет — internal_t item;
267   Цикл — for (internal_data = data0_ + offset_dimensionality, attribute_data = attribute_mem, item = 0; item < n_items_; internal_data += dimensionality_, attribute_data += attribute_dimensionality, item += 1)
271     Вызывает std::memcpy(internal_data, attribute_data, copy_size)
```

<a id="sym-420626"></a>

## draco::PointsSequencer::PointsSequencer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/points_sequencer.h, строка 29 · function

```
draco::PointsSequencer::PointsSequencer()
```

AST · строки 29–29

```
29 Инициализирует — : out_point_ids_(nullptr)
29 Пустое тело функции.
```

<a id="sym-420627"></a>

## draco::PointsSequencer::~PointsSequencer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/points_sequencer.h, строка 30 · prototype

```
draco::PointsSequencer::~PointsSequencer()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420628"></a>

## draco::PointsSequencer::GenerateSequence

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/points_sequencer.h, строка 33 · function

```
bool draco::PointsSequencer::GenerateSequence(std::vector<PointIndex> * out_point_ids)
```

AST · строки 33–36

```
34 Записывает в out_point_ids_ значение out_point_ids
35 Возвращает GenerateSequenceInternal()
```

<a id="sym-420629"></a>

## draco::PointsSequencer::AddPointId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/points_sequencer.h, строка 39 · function

```
void draco::PointsSequencer::AddPointId(PointIndex point_id)
```

Передаёт управление out_point_ids_->push_back с аргументами point_id. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает out_point_ids_->push_back(point_id)
```

<a id="sym-420630"></a>

## draco::PointsSequencer::UpdatePointToAttributeIndexMapping

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/points_sequencer.h, строка 46 · function

```
bool draco::PointsSequencer::UpdatePointToAttributeIndexMapping(PointAttribute *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–48

```
47 Возвращает false
```

<a id="sym-420631"></a>

## draco::PointsSequencer::GenerateSequenceInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/points_sequencer.h, строка 54 · prototype

```
bool draco::PointsSequencer::GenerateSequenceInternal()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420632"></a>

## draco::PointsSequencer::out_point_ids

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/points_sequencer.h, строка 55 · function

```
std::vector<PointIndex> * draco::PointsSequencer::out_point_ids() const
```

AST · строки 55–55

```
55 Возвращает out_point_ids_
```

<a id="sym-420633"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::MeshPredictionSchemeConstrainedMultiParallelogramDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_decoder.h, строка 42 · function

```
draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::MeshPredictionSchemeConstrainedMultiParallelogramDecoder(const PointAttribute * attribute)
```

AST · строки 42–46

```
44 Инициализирует — : MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>( attribute), selected_mode_(Mode::OPTIMAL_MULTI_PARALLELOGRAM)
46 Пустое тело функции.
```

<a id="sym-420634"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::MeshPredictionSchemeConstrainedMultiParallelogramDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_decoder.h, строка 47 · function

```
draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::MeshPredictionSchemeConstrainedMultiParallelogramDecoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 47–52

```
50 Инициализирует — : MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data), selected_mode_(Mode::OPTIMAL_MULTI_PARALLELOGRAM)
52 Пустое тело функции.
```

<a id="sym-420635"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_decoder.h, строка 54 · prototype

```
bool draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420639)

<a id="sym-420636"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::DecodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_decoder.h, строка 58 · prototype

```
bool draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::DecodePredictionData(DecoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0421.md#sym-420640)

<a id="sym-420637"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_decoder.h, строка 60 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::GetPredictionMethod() const
```

AST · строки 60–62

```
61 Возвращает MESH_PREDICTION_CONSTRAINED_MULTI_PARALLELOGRAM
```

<a id="sym-420638"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_decoder.h, строка 64 · function

```
bool draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::IsInitialized() const
```

AST · строки 64–66

```
65 Возвращает this->mesh_data().IsInitialized()
```

<a id="sym-420639"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_decoder.h, строка 84 · function

```
bool draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int,int num_components,const PointIndex *)
```

AST · строки 84–188

```
87 Вызывает this->transform().Init(num_components)
91 Объявляет — std::vector<DataTypeT> pred_vals[kMaxNumParallelograms];
92 Цикл — for (int i = 0; i < kMaxNumParallelograms; ++i)
93   Вызывает pred_vals[i].resize(num_components, 0)
95 Вызывает this->transform().ComputeOriginalValue(pred_vals[0].data(), in_corr, out_data)
98 Объявляет — const CornerTable *const table = this->mesh_data().corner_table();
99 Объявляет — const std::vector<int32_t> *const vertex_to_data_map = this->mesh_data().vertex_to_data_map();
103 Объявляет — std::vector<int> is_crease_edge_pos(kMaxNumParallelograms, 0);
106 Объявляет — std::vector<DataTypeT> multi_pred_vals(num_components);
108 Объявляет — const int corner_map_size = static_cast<int>(this->mesh_data().data_to_corner_map()->size());
110 Цикл — for (int p = 1; p < corner_map_size; ++p)
111   Объявляет — const CornerIndex start_corner_id = this->mesh_data().data_to_corner_map()->at(p);
114   Объявляет — CornerIndex corner_id(start_corner_id);
115   Объявляет — int num_parallelograms = 0;
116   Объявляет — bool first_pass = true;
117   Цикл с условием — while (corner_id != kInvalidCornerIndex)
118     Если (ComputeParallelogramPrediction( p, corner_id, table, *vertex_to_data_map, out_data, num_components, &(pred_vals[num_parallelograms][0])))
123       Операция — ++num_parallelograms
126       Если (num_parallelograms == kMaxNumParallelograms)
127         Выходит из ближайшего цикла или switch — break;
133     Если (first_pass)
134       Записывает в corner_id значение table->SwingLeft(corner_id)
135     Иначе
136       Записывает в corner_id значение table->SwingRight(corner_id)
138     Если (corner_id == start_corner_id)
139       Выходит из ближайшего цикла или switch — break;
141     Если (corner_id == kInvalidCornerIndex && first_pass)
142       Записывает в first_pass значение false
143       Записывает в corner_id значение table->SwingRight(start_corner_id)
149   Объявляет — int num_used_parallelograms = 0;
150   Если (num_parallelograms > 0)
151     Цикл — for (int i = 0; i < num_components; ++i)
152       Записывает в multi_pred_vals[i] значение 0
155     Цикл — for (int i = 0; i < num_parallelograms; ++i)
156       Объявляет — const int context = num_parallelograms - 1;
157       Объявляет — const int pos = is_crease_edge_pos[context]++;
158       Если (is_crease_edge_[context].size() <= pos)
159         Возвращает false
161       Объявляет — const bool is_crease = is_crease_edge_[context][pos];
162       Если (!is_crease)
163         Операция — ++num_used_parallelograms
164         Цикл — for (int j = 0; j < num_components; ++j)
165           Записывает в multi_pred_vals[j] значение AddAsUnsigned(multi_pred_vals[j], pred_vals[i][j])
171   Объявляет — const int dst_offset = p * num_components;
172   Если (num_used_parallelograms == 0)
175     Объявляет — const int src_offset = (p - 1) * num_components;
176     Вызывает this->transform().ComputeOriginalValue( out_data + src_offset, in_corr + dst_offset, out_data + dst_offset)
178   Иначе
180     Цикл — for (int c = 0; c < num_components; ++c)
181       Обновляет multi_pred_vals[c] операцией /= с num_used_parallelograms
183     Вызывает this->transform().ComputeOriginalValue( multi_pred_vals.data(), in_corr + dst_offset, out_data + dst_offset)
187 Возвращает true
```

<a id="sym-420640"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::DecodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_decoder.h, строка 192 · function

```
bool draco::MeshPredictionSchemeConstrainedMultiParallelogramDecoder::DecodePredictionData(DecoderBuffer * buffer)
```

Границы Ctags · строки 192–232

```
194 Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
195   Если (buffer->bitstream_version() < DRACO_BITSTREAM_VERSION(2, 2))
197     Объявляет — uint8_t mode;
198     Если (!buffer->Decode(&mode))
199       Возвращает false
202     Если (mode != Mode::OPTIMAL_MULTI_PARALLELOGRAM)
204       Возвращает false
210 Цикл — for (int i = 0; i < kMaxNumParallelograms; ++i)
211   Объявляет — uint32_t num_flags;
212   Если (!DecodeVarint<uint32_t>(&num_flags, buffer))
213     Возвращает false
215   Если (num_flags > this->mesh_data().corner_table()->num_corners())
216     Возвращает false
218   Если (num_flags > 0)
219     Вызывает is_crease_edge_[i].resize(num_flags)
220     Объявляет — RAnsBitDecoder decoder;
221     Если (!decoder.StartDecoding(buffer))
222       Возвращает false
224     Цикл — for (uint32_t j = 0; j < num_flags; ++j)
225       Записывает в is_crease_edge_[i][j] значение decoder.DecodeNextBit()
227     Вызывает decoder.EndDecoding()
230 Возвращает MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>::DecodePredictionData(buffer)
```

<a id="sym-420641"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::MeshPredictionSchemeConstrainedMultiParallelogramEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 49 · function

```
draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::MeshPredictionSchemeConstrainedMultiParallelogramEncoder(const PointAttribute * attribute)
```

AST · строки 49–53

```
51 Инициализирует — : MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>( attribute), selected_mode_(Mode::OPTIMAL_MULTI_PARALLELOGRAM)
53 Пустое тело функции.
```

<a id="sym-420642"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::MeshPredictionSchemeConstrainedMultiParallelogramEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 54 · function

```
draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::MeshPredictionSchemeConstrainedMultiParallelogramEncoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 54–59

```
57 Инициализирует — : MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data), selected_mode_(Mode::OPTIMAL_MULTI_PARALLELOGRAM)
59 Пустое тело функции.
```

<a id="sym-420643"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 61 · prototype

```
bool draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420651)

<a id="sym-420644"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::EncodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 65 · prototype

```
bool draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::EncodePredictionData(EncoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0421.md#sym-420653)

<a id="sym-420645"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 67 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::GetPredictionMethod() const
```

AST · строки 67–69

```
68 Возвращает MESH_PREDICTION_CONSTRAINED_MULTI_PARALLELOGRAM
```

<a id="sym-420646"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 71 · function

```
bool draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::IsInitialized() const
```

AST · строки 71–73

```
72 Возвращает this->mesh_data().IsInitialized()
```

<a id="sym-420647"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::ComputeOverheadBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 83 · function

```
int64_t draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::ComputeOverheadBits(int64_t total_used_parallelograms,int64_t total_parallelogram) const
```

AST · строки 83–96

```
89 Объявляет — const double entropy = ComputeBinaryShannonEntropy( static_cast<uint32_t>(total_parallelogram), static_cast<uint32_t>(total_used_parallelograms));
94 Возвращает static_cast<int64_t>( ceil(static_cast<double>(total_parallelogram) * entropy))
```

<a id="sym-420648"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::Error::Error

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 101 · function

```
draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::Error::Error()
```

AST · строки 101–101

```
101 Инициализирует — : num_bits(0), residual_error(0)
101 Пустое тело функции.
```

<a id="sym-420649"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::Error::operator <

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 110 · function

```
bool draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::Error::operator <(const Error & e) const
```

AST · строки 110–118

```
111 Если (num_bits < e.num_bits)
112   Возвращает true
114 Если (num_bits > e.num_bits)
115   Возвращает false
117 Возвращает residual_error < e.residual_error
```

<a id="sym-420650"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::ComputeError

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 124 · function

```
Error draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::ComputeError(const DataTypeT * predicted_val,const DataTypeT * actual_val,int * out_residuals,int num_components)
```

AST · строки 124–146

```
127 Объявляет — Error error;
129 Цикл — for (int i = 0; i < num_components; ++i)
130   Объявляет — const int dif = (predicted_val[i] - actual_val[i]);
131   Обновляет error.residual_error операцией += с std::abs(dif)
132   Записывает в out_residuals[i] значение dif
135   Записывает в entropy_symbols_[i] значение ConvertSignedIntToSymbol(dif)
140 Объявляет — const auto entropy_data = entropy_tracker_.Peek(entropy_symbols_.data(), num_components);
143 Записывает в error.num_bits значение entropy_tracker_.GetNumberOfDataBits(entropy_data) + entropy_tracker_.GetNumberOfRAnsTableBits(entropy_data)
145 Возвращает error
```

<a id="sym-420651"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 170 · function

```
bool draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex *)
```

AST · строки 170–379

```
173 Вызывает this->transform().Init(in_data, size, num_components)
174 Объявляет — const CornerTable *const table = this->mesh_data().corner_table();
175 Объявляет — const std::vector<int32_t> *const vertex_to_data_map = this->mesh_data().vertex_to_data_map();
180 Объявляет — std::vector<DataTypeT> pred_vals[kMaxNumParallelograms];
181 Цикл — for (int i = 0; i < kMaxNumParallelograms; ++i)
182   Вызывает pred_vals[i].resize(num_components)
186 Объявляет — std::vector<DataTypeT> multi_pred_vals(num_components);
187 Вызывает entropy_symbols_.resize(num_components)
191 Операция — struct PredictionConfiguration { PredictionConfiguration() : error(), configuration(0), num_used_parallelograms(0) {} Error error; uint8_t configuration; // Bitfield, 1 use parallelogram, 0 don't use it. int num_used_parallelograms; std::vector<DataTypeT> predicted_value; std::vector<int32_t> residuals; }
203 Объявляет — bool exluded_parallelograms[kMaxNumParallelograms];
208 Объявляет — int64_t total_used_parallelograms[kMaxNumParallelograms] = {0};
209 Объявляет — int64_t total_parallelograms[kMaxNumParallelograms] = {0};
211 Объявляет — std::vector<int> current_residuals(num_components);
216 Цикл — for (int p = static_cast<int>(this->mesh_data().data_to_corner_map()->size()) - 1; p > 0; --p)
219   Объявляет — const CornerIndex start_corner_id = this->mesh_data().data_to_corner_map()->at(p);
224   Объявляет — CornerIndex corner_id(start_corner_id);
225   Объявляет — int num_parallelograms = 0;
226   Объявляет — bool first_pass = true;
227   Цикл с условием — while (corner_id != kInvalidCornerIndex)
228     Если (ComputeParallelogramPrediction( p, corner_id, table, *vertex_to_data_map, in_data, num_components, &(pred_vals[num_parallelograms][0])))
233       Операция — ++num_parallelograms
236       Если (num_parallelograms == kMaxNumParallelograms)
237         Выходит из ближайшего цикла или switch — break;
243     Если (first_pass)
244       Записывает в corner_id значение table->SwingLeft(corner_id)
245     Иначе
246       Записывает в corner_id значение table->SwingRight(corner_id)
248     Если (corner_id == start_corner_id)
249       Выходит из ближайшего цикла или switch — break;
251     Если (corner_id == kInvalidCornerIndex && first_pass)
252       Записывает в first_pass значение false
253       Записывает в corner_id значение table->SwingRight(start_corner_id)
258   Объявляет — const int dst_offset = p * num_components;
259   Объявляет — Error error;
265   Объявляет — PredictionConfiguration best_prediction;
269   Объявляет — const int src_offset = (p - 1) * num_components;
270   Записывает в error значение ComputeError(in_data + src_offset, in_data + dst_offset, &current_residuals[0], num_components)
273   Если (num_parallelograms > 0)
274     Обновляет total_parallelograms[num_parallelograms - 1] операцией += с num_parallelograms
275     Объявляет — const int64_t new_overhead_bits = ComputeOverheadBits(total_used_parallelograms[num_parallelograms - 1], total_parallelograms[num_parallelograms - 1]);
278     Обновляет error.num_bits операцией += с new_overhead_bits
281   Записывает в best_prediction.error значение error
282   Записывает в best_prediction.configuration значение 0
283   Записывает в best_prediction.num_used_parallelograms значение 0
284   Вызывает best_prediction.predicted_value.assign( in_data + src_offset, in_data + src_offset + num_components)
286   Вызывает best_prediction.residuals.assign(current_residuals.begin(), current_residuals.end())
290   Цикл — for (int num_used_parallelograms = 1; num_used_parallelograms <= num_parallelograms; ++num_used_parallelograms)
294     Вызывает std::fill(exluded_parallelograms, exluded_parallelograms + num_parallelograms, true)
298     Цикл — for (int j = 0; j < num_used_parallelograms; ++j)
299       Записывает в exluded_parallelograms[j] значение false
303     Тело цикла — do
305       Цикл — for (int j = 0; j < num_components; ++j)
306         Записывает в multi_pred_vals[j] значение 0
308       Объявляет — uint8_t configuration = 0;
309       Цикл — for (int j = 0; j < num_parallelograms; ++j)
310         Если (exluded_parallelograms[j])
311           Переходит к следующей итерации — continue;
313         Цикл — for (int c = 0; c < num_components; ++c)
314           Обновляет multi_pred_vals[c] операцией += с pred_vals[j][c]
317         Обновляет configuration операцией |= с (1 << j)
320       Цикл — for (int j = 0; j < num_components; ++j)
321         Обновляет multi_pred_vals[j] операцией /= с num_used_parallelograms
323       Записывает в error значение ComputeError(multi_pred_vals.data(), in_data + dst_offset, &current_residuals[0], num_components)
325       Если (num_parallelograms > 0)
326         Объявляет — const int64_t new_overhead_bits = ComputeOverheadBits( total_used_parallelograms[num_parallelograms - 1] + num_used_parallelograms, total_parallelograms[num_parallelograms - 1]);
332         Обновляет error.num_bits операцией += с new_overhead_bits
334       Если (error < best_prediction.error)
335         Записывает в best_prediction.error значение error
336         Записывает в best_prediction.configuration значение configuration
337         Записывает в best_prediction.num_used_parallelograms значение num_used_parallelograms
338         Вызывает best_prediction.predicted_value.assign(multi_pred_vals.begin(), multi_pred_vals.end())
340         Вызывает best_prediction.residuals.assign(current_residuals.begin(), current_residuals.end())
303     Условие продолжения — (std::next_permutation( exluded_parallelograms, exluded_parallelograms + num_parallelograms))
346   Если (num_parallelograms > 0)
347     Обновляет total_used_parallelograms[num_parallelograms - 1] операцией += с best_prediction.num_used_parallelograms
353   Цикл — for (int i = 0; i < num_components; ++i)
354     Записывает в entropy_symbols_[i] значение ConvertSignedIntToSymbol(best_prediction.residuals[i])
357   Вызывает entropy_tracker_.Push(entropy_symbols_.data(), num_components)
359   Цикл — for (int i = 0; i < num_parallelograms; ++i)
360     Если ((best_prediction.configuration & (1 << i)) == 0)
362       Вызывает is_crease_edge_[num_parallelograms - 1].push_back(true)
363     Иначе
366       Вызывает is_crease_edge_[num_parallelograms - 1].push_back(false)
369   Вызывает this->transform().ComputeCorrection(in_data + dst_offset, best_prediction.predicted_value.data(), out_corr + dst_offset)
374 Цикл — for (int i = 0; i < num_components; ++i)
375   Записывает в pred_vals[0][i] значение static_cast<DataTypeT>(0)
377 Вызывает this->transform().ComputeCorrection(in_data, pred_vals[0].data(), out_corr)
378 Возвращает true
```

<a id="sym-420652"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::ComputeCorrectionValues::PredictionConfiguration::PredictionConfiguration

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 192 · function

```
draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::ComputeCorrectionValues::PredictionConfiguration::PredictionConfiguration()
```

AST · строки 192–193

```
193 Инициализирует — : error(), configuration(0), num_used_parallelograms(0)
193 Пустое тело функции.
```

<a id="sym-420653"></a>

## draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::EncodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_constrained_multi_parallelogram_encoder.h, строка 383 · function

```
bool draco::MeshPredictionSchemeConstrainedMultiParallelogramEncoder::EncodePredictionData(EncoderBuffer * buffer)
```

Границы Ctags · строки 383–410

```
386 Цикл — for (int i = 0; i < kMaxNumParallelograms; ++i)
389   Объявляет — const int num_used_parallelograms = i + 1;
390   Вызывает EncodeVarint<uint32_t>(is_crease_edge_[i].size(), buffer)
391   Если (is_crease_edge_[i].size())
392     Объявляет — RAnsBitEncoder encoder;
393     Вызывает encoder.StartEncoding()
397     Цикл — for (int j = static_cast<int>(is_crease_edge_[i].size()) - num_used_parallelograms; j >= 0; j -= num_used_parallelograms)
401       Цикл — for (int k = 0; k < num_used_parallelograms; ++k)
402         Вызывает encoder.EncodeBit(is_crease_edge_[i][j + k])
405     Вызывает encoder.EndEncoding(buffer)
408 Возвращает MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>::EncodePredictionData(buffer)
```

<a id="sym-420654"></a>

## draco::MeshPredictionSchemeData::MeshPredictionSchemeData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_data.h, строка 29 · function

```
draco::MeshPredictionSchemeData::MeshPredictionSchemeData()
```

AST · строки 29–33

```
30 Инициализирует — : mesh_(nullptr), corner_table_(nullptr), vertex_to_data_map_(nullptr), data_to_corner_map_(nullptr)
33 Пустое тело функции.
```

<a id="sym-420655"></a>

## draco::MeshPredictionSchemeData::Set

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_data.h, строка 35 · function

```
void draco::MeshPredictionSchemeData::Set(const Mesh * mesh,const CornerTable * table,const std::vector<CornerIndex> * data_to_corner_map,const std::vector<int32_t> * vertex_to_data_map)
```

AST · строки 35–42

```
38 Записывает в mesh_ значение mesh
39 Записывает в corner_table_ значение table
40 Записывает в data_to_corner_map_ значение data_to_corner_map
41 Записывает в vertex_to_data_map_ значение vertex_to_data_map
```

<a id="sym-420656"></a>

## draco::MeshPredictionSchemeData::mesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_data.h, строка 44 · function

```
const Mesh * draco::MeshPredictionSchemeData::mesh() const
```

AST · строки 44–44

```
44 Возвращает mesh_
```

<a id="sym-420657"></a>

## draco::MeshPredictionSchemeData::corner_table

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_data.h, строка 45 · function

```
const CornerTable * draco::MeshPredictionSchemeData::corner_table() const
```

AST · строки 45–45

```
45 Возвращает corner_table_
```

<a id="sym-420658"></a>

## draco::MeshPredictionSchemeData::vertex_to_data_map

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_data.h, строка 46 · function

```
const std::vector<int32_t> * draco::MeshPredictionSchemeData::vertex_to_data_map() const
```

AST · строки 46–48

```
47 Возвращает vertex_to_data_map_
```

<a id="sym-420659"></a>

## draco::MeshPredictionSchemeData::data_to_corner_map

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_data.h, строка 49 · function

```
const std::vector<CornerIndex> * draco::MeshPredictionSchemeData::data_to_corner_map() const
```

AST · строки 49–51

```
50 Возвращает data_to_corner_map_
```

<a id="sym-420660"></a>

## draco::MeshPredictionSchemeData::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_data.h, строка 52 · function

```
bool draco::MeshPredictionSchemeData::IsInitialized() const
```

AST · строки 52–55

```
53 Возвращает mesh_ != nullptr && corner_table_ != nullptr && vertex_to_data_map_ != nullptr && data_to_corner_map_ != nullptr
```

<a id="sym-420661"></a>

## draco::MeshPredictionSchemeDecoder::MeshPredictionSchemeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_decoder.h, строка 31 · function

```
draco::MeshPredictionSchemeDecoder::MeshPredictionSchemeDecoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 31–35

```
34 Инициализирует — : PredictionSchemeDecoder<DataTypeT, TransformT>(attribute, transform), mesh_data_(mesh_data)
35 Пустое тело функции.
```

<a id="sym-420662"></a>

## draco::MeshPredictionSchemeDecoder::mesh_data

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_decoder.h, строка 38 · function

```
const MeshData & draco::MeshPredictionSchemeDecoder::mesh_data() const
```

Границы Ctags · строки 38–38

```
38 Возвращает mesh_data_
```

<a id="sym-420663"></a>

## draco::MeshPredictionSchemeEncoder::MeshPredictionSchemeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_encoder.h, строка 31 · function

```
draco::MeshPredictionSchemeEncoder::MeshPredictionSchemeEncoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 31–35

```
34 Инициализирует — : PredictionSchemeEncoder<DataTypeT, TransformT>(attribute, transform), mesh_data_(mesh_data)
35 Пустое тело функции.
```

<a id="sym-420664"></a>

## draco::MeshPredictionSchemeEncoder::mesh_data

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_encoder.h, строка 38 · function

```
const MeshData & draco::MeshPredictionSchemeEncoder::mesh_data() const
```

Границы Ctags · строки 38–38

```
38 Возвращает mesh_data_
```

<a id="sym-420665"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::MeshPredictionSchemeGeometricNormalDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 32 · function

```
draco::MeshPredictionSchemeGeometricNormalDecoder::MeshPredictionSchemeGeometricNormalDecoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 32–37

```
35 Инициализирует — : MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data), predictor_(mesh_data)
37 Пустое тело функции.
```

<a id="sym-420666"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::MeshPredictionSchemeGeometricNormalDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 40 · function

```
draco::MeshPredictionSchemeGeometricNormalDecoder::MeshPredictionSchemeGeometricNormalDecoder()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-420667"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 43 · prototype

```
bool draco::MeshPredictionSchemeGeometricNormalDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420675)

<a id="sym-420668"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::DecodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 47 · prototype

```
bool draco::MeshPredictionSchemeGeometricNormalDecoder::DecodePredictionData(DecoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0421.md#sym-420676)

<a id="sym-420669"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 49 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeGeometricNormalDecoder::GetPredictionMethod() const
```

AST · строки 49–51

```
50 Возвращает MESH_PREDICTION_GEOMETRIC_NORMAL
```

<a id="sym-420670"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 53 · function

```
bool draco::MeshPredictionSchemeGeometricNormalDecoder::IsInitialized() const
```

AST · строки 53–64

```
54 Если (!predictor_.IsInitialized())
55   Возвращает false
57 Если (!this->mesh_data().IsInitialized())
58   Возвращает false
60 Если (!octahedron_tool_box_.IsInitialized())
61   Возвращает false
63 Возвращает true
```

<a id="sym-420671"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::GetNumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 66 · function

```
int draco::MeshPredictionSchemeGeometricNormalDecoder::GetNumParentAttributes() const
```

AST · строки 66–66

```
66 Возвращает 1
```

<a id="sym-420672"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::GetParentAttributeType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 68 · function

```
GeometryAttribute::Type draco::MeshPredictionSchemeGeometricNormalDecoder::GetParentAttributeType(int i) const
```

AST · строки 68–72

```
69 Вызывает DRACO_DCHECK_EQ(i, 0)
70 Операция — (void)i
71 Возвращает GeometryAttribute::POSITION
```

<a id="sym-420673"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::SetParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 74 · function

```
bool draco::MeshPredictionSchemeGeometricNormalDecoder::SetParentAttribute(const PointAttribute * att)
```

AST · строки 74–83

```
75 Если (att->attribute_type() != GeometryAttribute::POSITION)
76   Возвращает false
78 Если (att->num_components() != 3)
79   Возвращает false
81 Вызывает predictor_.SetPositionAttribute(*att)
82 Возвращает true
```

<a id="sym-420674"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::SetQuantizationBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 84 · function

```
void draco::MeshPredictionSchemeGeometricNormalDecoder::SetQuantizationBits(int q)
```

Передаёт управление octahedron_tool_box_.SetQuantizationBits с аргументами q. Сам вызов записан как отдельная инструкция.

AST · строки 84–86

```
85 Вызывает octahedron_tool_box_.SetQuantizationBits(q)
```

<a id="sym-420675"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 99 · function

```
bool draco::MeshPredictionSchemeGeometricNormalDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int,int num_components,const PointIndex * entry_to_point_id_map)
```

Границы Ctags · строки 99–137

```
103 Вызывает this->SetQuantizationBits(this->transform().quantization_bits())
104 Вызывает predictor_.SetEntryToPointIdMap(entry_to_point_id_map)
105 Вызывает DRACO_DCHECK(this->IsInitialized())
108 Вызывает DRACO_DCHECK_EQ(num_components, 2)
110 Объявляет — const int corner_map_size = static_cast<int>(this->mesh_data().data_to_corner_map()->size());
113 Объявляет — VectorD<int32_t, 3> pred_normal_3d;
114 Объявляет — int32_t pred_normal_oct[2];
116 Цикл — for (int data_id = 0; data_id < corner_map_size; ++data_id)
117   Объявляет — const CornerIndex corner_id = this->mesh_data().data_to_corner_map()->at(data_id);
119   Вызывает predictor_.ComputePredictedValue(corner_id, pred_normal_3d.data())
122   Вызывает octahedron_tool_box_.CanonicalizeIntegerVector(pred_normal_3d.data())
123   Вызывает DRACO_DCHECK_EQ(pred_normal_3d.AbsSum(), octahedron_tool_box_.center_value())
125   Если (flip_normal_bit_decoder_.DecodeNextBit())
126     Записывает в pred_normal_3d значение -pred_normal_3d
128   Вызывает octahedron_tool_box_.IntegerVectorToQuantizedOctahedralCoords( pred_normal_3d.data(), pred_normal_oct, pred_normal_oct + 1)
131   Объявляет — const int data_offset = data_id * 2;
132   Вызывает this->transform().ComputeOriginalValue( pred_normal_oct, in_corr + data_offset, out_data + data_offset)
135 Вызывает flip_normal_bit_decoder_.EndDecoding()
136 Возвращает true
```

<a id="sym-420676"></a>

## draco::MeshPredictionSchemeGeometricNormalDecoder::DecodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_decoder.h, строка 141 · function

```
bool draco::MeshPredictionSchemeGeometricNormalDecoder::DecodePredictionData(DecoderBuffer * buffer)
```

Границы Ctags · строки 141–168

```
144 Если (!this->transform().DecodeTransformData(buffer))
145   Возвращает false
148 Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
149   Если (buffer->bitstream_version() < DRACO_BITSTREAM_VERSION(2, 2))
150     Объявляет — uint8_t prediction_mode;
151     Если (!buffer->Decode(&prediction_mode))
152       Возвращает false
155     Если (!predictor_.SetNormalPredictionMode( NormalPredictionMode(prediction_mode)))
157       Возвращает false
163 Если (!flip_normal_bit_decoder_.StartDecoding(buffer))
164   Возвращает false
167 Возвращает true
```

<a id="sym-420677"></a>

## draco::MeshPredictionSchemeGeometricNormalEncoder::MeshPredictionSchemeGeometricNormalEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_encoder.h, строка 35 · function

```
draco::MeshPredictionSchemeGeometricNormalEncoder::MeshPredictionSchemeGeometricNormalEncoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 35–40

```
38 Инициализирует — : MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data), predictor_(mesh_data)
40 Пустое тело функции.
```

<a id="sym-420678"></a>

## draco::MeshPredictionSchemeGeometricNormalEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_encoder.h, строка 42 · prototype

```
bool draco::MeshPredictionSchemeGeometricNormalEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420686)

<a id="sym-420679"></a>

## draco::MeshPredictionSchemeGeometricNormalEncoder::EncodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_encoder.h, строка 46 · prototype

```
bool draco::MeshPredictionSchemeGeometricNormalEncoder::EncodePredictionData(EncoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0421.md#sym-420687)

<a id="sym-420680"></a>

## draco::MeshPredictionSchemeGeometricNormalEncoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_encoder.h, строка 48 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeGeometricNormalEncoder::GetPredictionMethod() const
```

AST · строки 48–50

```
49 Возвращает MESH_PREDICTION_GEOMETRIC_NORMAL
```

<a id="sym-420681"></a>

## draco::MeshPredictionSchemeGeometricNormalEncoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_encoder.h, строка 52 · function

```
bool draco::MeshPredictionSchemeGeometricNormalEncoder::IsInitialized() const
```

AST · строки 52–60

```
53 Если (!predictor_.IsInitialized())
54   Возвращает false
56 Если (!this->mesh_data().IsInitialized())
57   Возвращает false
59 Возвращает true
```

<a id="sym-420682"></a>

## draco::MeshPredictionSchemeGeometricNormalEncoder::GetNumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_encoder.h, строка 62 · function

```
int draco::MeshPredictionSchemeGeometricNormalEncoder::GetNumParentAttributes() const
```

AST · строки 62–62

```
62 Возвращает 1
```

<a id="sym-420683"></a>

## draco::MeshPredictionSchemeGeometricNormalEncoder::GetParentAttributeType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_encoder.h, строка 64 · function

```
GeometryAttribute::Type draco::MeshPredictionSchemeGeometricNormalEncoder::GetParentAttributeType(int i) const
```

AST · строки 64–68

```
65 Вызывает DRACO_DCHECK_EQ(i, 0)
66 Операция — (void)i
67 Возвращает GeometryAttribute::POSITION
```

<a id="sym-420684"></a>

## draco::MeshPredictionSchemeGeometricNormalEncoder::SetParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_encoder.h, строка 70 · function

```
bool draco::MeshPredictionSchemeGeometricNormalEncoder::SetParentAttribute(const PointAttribute * att)
```

AST · строки 70–79

```
71 Если (att->attribute_type() != GeometryAttribute::POSITION)
72   Возвращает false
74 Если (att->num_components() != 3)
75   Возвращает false
77 Вызывает predictor_.SetPositionAttribute(*att)
78 Возвращает true
```

<a id="sym-420685"></a>

## draco::MeshPredictionSchemeGeometricNormalEncoder::SetQuantizationBits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_encoder.h, строка 82 · function

```
void draco::MeshPredictionSchemeGeometricNormalEncoder::SetQuantizationBits(int q)
```

AST · строки 82–86

```
83 Вызывает DRACO_DCHECK_GE(q, 2)
84 Вызывает DRACO_DCHECK_LE(q, 30)
85 Вызывает octahedron_tool_box_.SetQuantizationBits(q)
```

<a id="sym-420686"></a>

## draco::MeshPredictionSchemeGeometricNormalEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_encoder.h, строка 98 · function

```
bool draco::MeshPredictionSchemeGeometricNormalEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

AST · строки 98–163

```
101 Вызывает this->SetQuantizationBits(this->transform().quantization_bits())
102 Вызывает predictor_.SetEntryToPointIdMap(entry_to_point_id_map)
103 Вызывает DRACO_DCHECK(this->IsInitialized())
105 Вызывает DRACO_DCHECK_EQ(num_components, 2)
107 Вызывает flip_normal_bit_encoder_.StartEncoding()
109 Объявляет — const int corner_map_size = static_cast<int>(this->mesh_data().data_to_corner_map()->size());
112 Объявляет — VectorD<int32_t, 3> pred_normal_3d;
113 Объявляет — VectorD<int32_t, 2> pos_pred_normal_oct;
114 Объявляет — VectorD<int32_t, 2> neg_pred_normal_oct;
115 Объявляет — VectorD<int32_t, 2> pos_correction;
116 Объявляет — VectorD<int32_t, 2> neg_correction;
117 Цикл — for (int data_id = 0; data_id < corner_map_size; ++data_id)
118   Объявляет — const CornerIndex corner_id = this->mesh_data().data_to_corner_map()->at(data_id);
120   Вызывает predictor_.ComputePredictedValue(corner_id, pred_normal_3d.data())
123   Вызывает octahedron_tool_box_.CanonicalizeIntegerVector(pred_normal_3d.data())
124   Вызывает DRACO_DCHECK_EQ(pred_normal_3d.AbsSum(), octahedron_tool_box_.center_value())
128   Вызывает octahedron_tool_box_.IntegerVectorToQuantizedOctahedralCoords( pred_normal_3d.data(), pos_pred_normal_oct.data(), pos_pred_normal_oct.data() + 1)
131   Записывает в pred_normal_3d значение -pred_normal_3d
132   Вызывает octahedron_tool_box_.IntegerVectorToQuantizedOctahedralCoords( pred_normal_3d.data(), neg_pred_normal_oct.data(), neg_pred_normal_oct.data() + 1)
137   Объявляет — const int data_offset = data_id * 2;
138   Вызывает this->transform().ComputeCorrection(in_data + data_offset, pos_pred_normal_oct.data(), pos_correction.data())
141   Вызывает this->transform().ComputeCorrection(in_data + data_offset, neg_pred_normal_oct.data(), neg_correction.data())
144   Записывает в pos_correction[0] значение octahedron_tool_box_.ModMax(pos_correction[0])
145   Записывает в pos_correction[1] значение octahedron_tool_box_.ModMax(pos_correction[1])
146   Записывает в neg_correction[0] значение octahedron_tool_box_.ModMax(neg_correction[0])
147   Записывает в neg_correction[1] значение octahedron_tool_box_.ModMax(neg_correction[1])
148   Если (pos_correction.AbsSum() < neg_correction.AbsSum())
149     Вызывает flip_normal_bit_encoder_.EncodeBit(false)
150     Записывает в (out_corr + data_offset)[0] значение octahedron_tool_box_.MakePositive(pos_correction[0])
152     Записывает в (out_corr + data_offset)[1] значение octahedron_tool_box_.MakePositive(pos_correction[1])
154   Иначе
155     Вызывает flip_normal_bit_encoder_.EncodeBit(true)
156     Записывает в (out_corr + data_offset)[0] значение octahedron_tool_box_.MakePositive(neg_correction[0])
158     Записывает в (out_corr + data_offset)[1] значение octahedron_tool_box_.MakePositive(neg_correction[1])
162 Возвращает true
```

<a id="sym-420687"></a>

## draco::MeshPredictionSchemeGeometricNormalEncoder::EncodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_encoder.h, строка 167 · function

```
bool draco::MeshPredictionSchemeGeometricNormalEncoder::EncodePredictionData(EncoderBuffer * buffer)
```

Границы Ctags · строки 167–176

```
169 Если (!this->transform().EncodeTransformData(buffer))
170   Возвращает false
174 Вызывает flip_normal_bit_encoder_.EndEncoding(buffer)
175 Возвращает true
```

<a id="sym-420688"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorArea::MeshPredictionSchemeGeometricNormalPredictorArea

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_area.h, строка 33 · function

```
draco::MeshPredictionSchemeGeometricNormalPredictorArea::MeshPredictionSchemeGeometricNormalPredictorArea(const MeshDataT & md)
```

AST · строки 33–36

```
34 Инициализирует — : Base(md)
35 Вызывает this->SetNormalPredictionMode(TRIANGLE_AREA)
```

<a id="sym-420689"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorArea::~MeshPredictionSchemeGeometricNormalPredictorArea

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_area.h, строка 37 · function

```
draco::MeshPredictionSchemeGeometricNormalPredictorArea::~MeshPredictionSchemeGeometricNormalPredictorArea()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-420690"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorArea::ComputePredictedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_area.h, строка 40 · function

```
void draco::MeshPredictionSchemeGeometricNormalPredictorArea::ComputePredictedValue(CornerIndex corner_id,DataTypeT * prediction)
```

AST · строки 40–102

```
42 Вызывает DRACO_DCHECK(this->IsInitialized())
43 Операция — typedef typename MeshDataT::CornerTable CornerTable;
44 Объявляет — const CornerTable *const corner_table = this->mesh_data_.corner_table();
47 Объявляет — VertexCornersIterator<CornerTable> cit(corner_table, corner_id);
49 Объявляет — const VectorD<int64_t, 3> pos_cent = this->GetPositionForCorner(corner_id);
52 Объявляет — VectorD<int64_t, 3> normal;
53 Объявляет — CornerIndex c_next, c_prev;
54 Цикл с условием — while (!cit.End())
56   Если (this->normal_prediction_mode_ == ONE_TRIANGLE)
57     Записывает в c_next значение corner_table->Next(corner_id)
58     Записывает в c_prev значение corner_table->Previous(corner_id)
59   Иначе
60     Записывает в c_next значение corner_table->Next(cit.Corner())
61     Записывает в c_prev значение corner_table->Previous(cit.Corner())
63   Объявляет — const VectorD<int64_t, 3> pos_next = this->GetPositionForCorner(c_next);
64   Объявляет — const VectorD<int64_t, 3> pos_prev = this->GetPositionForCorner(c_prev);
67   Объявляет — const VectorD<int64_t, 3> delta_next = pos_next - pos_cent;
68   Объявляет — const VectorD<int64_t, 3> delta_prev = pos_prev - pos_cent;
71   Объявляет — const VectorD<int64_t, 3> cross = CrossProduct(delta_next, delta_prev);
74   Объявляет — auto normal_data = reinterpret_cast<uint64_t *>(normal.data());
75   Объявляет — auto cross_data = reinterpret_cast<const uint64_t *>(cross.data());
76   Записывает в normal_data[0] значение normal_data[0] + cross_data[0]
77   Записывает в normal_data[1] значение normal_data[1] + cross_data[1]
78   Записывает в normal_data[2] значение normal_data[2] + cross_data[2]
80   Вызывает cit.Next()
84 Объявляет — constexpr int64_t upper_bound = 1 << 29;
85 Если (this->normal_prediction_mode_ == ONE_TRIANGLE)
86   Объявляет — const int32_t abs_sum = static_cast<int32_t>(normal.AbsSum());
87   Если (abs_sum > upper_bound)
88     Объявляет — const int64_t quotient = abs_sum / upper_bound;
89     Записывает в normal значение normal / quotient
91 Иначе
92   Объявляет — const int64_t abs_sum = normal.AbsSum();
93   Если (abs_sum > upper_bound)
94     Объявляет — const int64_t quotient = abs_sum / upper_bound;
95     Записывает в normal значение normal / quotient
98 Вызывает DRACO_DCHECK_LE(normal.AbsSum(), upper_bound)
99 Записывает в prediction[0] значение static_cast<int32_t>(normal[0])
100 Записывает в prediction[1] значение static_cast<int32_t>(normal[1])
101 Записывает в prediction[2] значение static_cast<int32_t>(normal[2])
```

<a id="sym-420691"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorArea::SetNormalPredictionMode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_area.h, строка 103 · function

```
bool draco::MeshPredictionSchemeGeometricNormalPredictorArea::SetNormalPredictionMode(NormalPredictionMode mode)
```

AST · строки 103–112

```
104 Если (mode == ONE_TRIANGLE)
105   Записывает в this->normal_prediction_mode_ значение mode
106   Возвращает true
107 Иначе
107   Если (mode == TRIANGLE_AREA)
108     Записывает в this->normal_prediction_mode_ значение mode
109     Возвращает true
111 Возвращает false
```

<a id="sym-420692"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorBase::MeshPredictionSchemeGeometricNormalPredictorBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_base.h, строка 34 · function

```
draco::MeshPredictionSchemeGeometricNormalPredictorBase::MeshPredictionSchemeGeometricNormalPredictorBase(const MeshDataT & md)
```

AST · строки 34–37

```
35 Инициализирует — : pos_attribute_(nullptr), entry_to_point_id_map_(nullptr), mesh_data_(md)
37 Пустое тело функции.
```

<a id="sym-420693"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorBase::~MeshPredictionSchemeGeometricNormalPredictorBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_base.h, строка 38 · function

```
draco::MeshPredictionSchemeGeometricNormalPredictorBase::~MeshPredictionSchemeGeometricNormalPredictorBase()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-420694"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorBase::SetPositionAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_base.h, строка 41 · function

```
void draco::MeshPredictionSchemeGeometricNormalPredictorBase::SetPositionAttribute(const PointAttribute & position_attribute)
```

AST · строки 41–43

```
42 Записывает в pos_attribute_ значение &position_attribute
```

<a id="sym-420695"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorBase::SetEntryToPointIdMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_base.h, строка 44 · function

```
void draco::MeshPredictionSchemeGeometricNormalPredictorBase::SetEntryToPointIdMap(const PointIndex * map)
```

Выполняет присваивание entry_to_point_id_map_ из map. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–46

```
45 Записывает в entry_to_point_id_map_ значение map
```

<a id="sym-420696"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorBase::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_base.h, строка 47 · function

```
bool draco::MeshPredictionSchemeGeometricNormalPredictorBase::IsInitialized() const
```

AST · строки 47–55

```
48 Если (pos_attribute_ == nullptr)
49   Возвращает false
51 Если (entry_to_point_id_map_ == nullptr)
52   Возвращает false
54 Возвращает true
```

<a id="sym-420697"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorBase::SetNormalPredictionMode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_base.h, строка 57 · prototype

```
bool draco::MeshPredictionSchemeGeometricNormalPredictorBase::SetNormalPredictionMode(NormalPredictionMode mode)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420698"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorBase::GetNormalPredictionMode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_base.h, строка 58 · function

```
NormalPredictionMode draco::MeshPredictionSchemeGeometricNormalPredictorBase::GetNormalPredictionMode() const
```

AST · строки 58–60

```
59 Возвращает normal_prediction_mode_
```

<a id="sym-420699"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorBase::GetPositionForDataId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_base.h, строка 63 · function

```
VectorD<int64_t,3> draco::MeshPredictionSchemeGeometricNormalPredictorBase::GetPositionForDataId(int data_id) const
```

AST · строки 63–70

```
64 Вызывает DRACO_DCHECK(this->IsInitialized())
65 Объявляет — const auto point_id = entry_to_point_id_map_[data_id];
66 Объявляет — const auto pos_val_id = pos_attribute_->mapped_index(point_id);
67 Объявляет — VectorD<int64_t, 3> pos;
68 Вызывает pos_attribute_->ConvertValue(pos_val_id, &pos[0])
69 Возвращает pos
```

<a id="sym-420700"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorBase::GetPositionForCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_base.h, строка 71 · function

```
VectorD<int64_t,3> draco::MeshPredictionSchemeGeometricNormalPredictorBase::GetPositionForCorner(CornerIndex ci) const
```

AST · строки 71–77

```
72 Вызывает DRACO_DCHECK(this->IsInitialized())
73 Объявляет — const auto corner_table = mesh_data_.corner_table();
74 Объявляет — const auto vert_id = corner_table->Vertex(ci).value();
75 Объявляет — const auto data_id = mesh_data_.vertex_to_data_map()->at(vert_id);
76 Возвращает GetPositionForDataId(data_id)
```

<a id="sym-420701"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorBase::GetOctahedralCoordForDataId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_base.h, строка 78 · function

```
VectorD<int32_t,2> draco::MeshPredictionSchemeGeometricNormalPredictorBase::GetOctahedralCoordForDataId(int data_id,const DataTypeT * data) const
```

AST · строки 78–83

```
80 Вызывает DRACO_DCHECK(this->IsInitialized())
81 Объявляет — const int data_offset = data_id * 2;
82 Возвращает VectorD<int32_t, 2>(data[data_offset], data[data_offset + 1])
```

<a id="sym-420702"></a>

## draco::MeshPredictionSchemeGeometricNormalPredictorBase::ComputePredictedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_geometric_normal_predictor_base.h, строка 85 · prototype

```
void draco::MeshPredictionSchemeGeometricNormalPredictorBase::ComputePredictedValue(CornerIndex corner_id,DataTypeT * prediction)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420703"></a>

## draco::MeshPredictionSchemeMultiParallelogramDecoder::MeshPredictionSchemeMultiParallelogramDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_decoder.h, строка 36 · function

```
draco::MeshPredictionSchemeMultiParallelogramDecoder::MeshPredictionSchemeMultiParallelogramDecoder(const PointAttribute * attribute)
```

AST · строки 36–39

```
38 Инициализирует — : MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>( attribute)
39 Пустое тело функции.
```

<a id="sym-420704"></a>

## draco::MeshPredictionSchemeMultiParallelogramDecoder::MeshPredictionSchemeMultiParallelogramDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_decoder.h, строка 40 · function

```
draco::MeshPredictionSchemeMultiParallelogramDecoder::MeshPredictionSchemeMultiParallelogramDecoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 40–44

```
43 Инициализирует — : MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data)
44 Пустое тело функции.
```

<a id="sym-420705"></a>

## draco::MeshPredictionSchemeMultiParallelogramDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_decoder.h, строка 46 · prototype

```
bool draco::MeshPredictionSchemeMultiParallelogramDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420708)

<a id="sym-420706"></a>

## draco::MeshPredictionSchemeMultiParallelogramDecoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_decoder.h, строка 49 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeMultiParallelogramDecoder::GetPredictionMethod() const
```

AST · строки 49–51

```
50 Возвращает MESH_PREDICTION_MULTI_PARALLELOGRAM
```

<a id="sym-420707"></a>

## draco::MeshPredictionSchemeMultiParallelogramDecoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_decoder.h, строка 53 · function

```
bool draco::MeshPredictionSchemeMultiParallelogramDecoder::IsInitialized() const
```

AST · строки 53–55

```
54 Возвращает this->mesh_data().IsInitialized()
```

<a id="sym-420708"></a>

## draco::MeshPredictionSchemeMultiParallelogramDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_decoder.h, строка 61 · function

```
bool draco::MeshPredictionSchemeMultiParallelogramDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int,int num_components,const PointIndex *)
```

AST · строки 61–123

```
64 Вызывает this->transform().Init(num_components)
67 Объявляет — std::unique_ptr<DataTypeT[]> pred_vals(new DataTypeT[num_components]());
68 Объявляет — std::unique_ptr<DataTypeT[]> parallelogram_pred_vals( new DataTypeT[num_components]());
71 Вызывает this->transform().ComputeOriginalValue(pred_vals.get(), in_corr, out_data)
73 Объявляет — const CornerTable *const table = this->mesh_data().corner_table();
74 Объявляет — const std::vector<int32_t> *const vertex_to_data_map = this->mesh_data().vertex_to_data_map();
77 Объявляет — const int corner_map_size = static_cast<int>(this->mesh_data().data_to_corner_map()->size());
79 Цикл — for (int p = 1; p < corner_map_size; ++p)
80   Объявляет — const CornerIndex start_corner_id = this->mesh_data().data_to_corner_map()->at(p);
83   Объявляет — CornerIndex corner_id(start_corner_id);
84   Объявляет — int num_parallelograms = 0;
85   Цикл — for (int i = 0; i < num_components; ++i)
86     Записывает в pred_vals[i] значение static_cast<DataTypeT>(0)
88   Цикл с условием — while (corner_id != kInvalidCornerIndex)
89     Если (ComputeParallelogramPrediction( p, corner_id, table, *vertex_to_data_map, out_data, num_components, parallelogram_pred_vals.get()))
92       Цикл — for (int c = 0; c < num_components; ++c)
93         Записывает в pred_vals[c] значение AddAsUnsigned(pred_vals[c], parallelogram_pred_vals[c])
96       Операция — ++num_parallelograms
100     Записывает в corner_id значение table->SwingRight(corner_id)
101     Если (corner_id == start_corner_id)
102       Записывает в corner_id значение kInvalidCornerIndex
106   Объявляет — const int dst_offset = p * num_components;
107   Если (num_parallelograms == 0)
110     Объявляет — const int src_offset = (p - 1) * num_components;
111     Вызывает this->transform().ComputeOriginalValue( out_data + src_offset, in_corr + dst_offset, out_data + dst_offset)
113   Иначе
115     Цикл — for (int c = 0; c < num_components; ++c)
116       Обновляет pred_vals[c] операцией /= с num_parallelograms
118     Вызывает this->transform().ComputeOriginalValue( pred_vals.get(), in_corr + dst_offset, out_data + dst_offset)
122 Возвращает true
```

<a id="sym-420709"></a>

## draco::MeshPredictionSchemeMultiParallelogramEncoder::MeshPredictionSchemeMultiParallelogramEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_encoder.h, строка 38 · function

```
draco::MeshPredictionSchemeMultiParallelogramEncoder::MeshPredictionSchemeMultiParallelogramEncoder(const PointAttribute * attribute)
```

AST · строки 38–41

```
40 Инициализирует — : MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>( attribute)
41 Пустое тело функции.
```

<a id="sym-420710"></a>

## draco::MeshPredictionSchemeMultiParallelogramEncoder::MeshPredictionSchemeMultiParallelogramEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_encoder.h, строка 42 · function

```
draco::MeshPredictionSchemeMultiParallelogramEncoder::MeshPredictionSchemeMultiParallelogramEncoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 42–46

```
45 Инициализирует — : MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data)
46 Пустое тело функции.
```

<a id="sym-420711"></a>

## draco::MeshPredictionSchemeMultiParallelogramEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_encoder.h, строка 48 · prototype

```
bool draco::MeshPredictionSchemeMultiParallelogramEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420714)

<a id="sym-420712"></a>

## draco::MeshPredictionSchemeMultiParallelogramEncoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_encoder.h, строка 51 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeMultiParallelogramEncoder::GetPredictionMethod() const
```

AST · строки 51–53

```
52 Возвращает MESH_PREDICTION_MULTI_PARALLELOGRAM
```

<a id="sym-420713"></a>

## draco::MeshPredictionSchemeMultiParallelogramEncoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_encoder.h, строка 55 · function

```
bool draco::MeshPredictionSchemeMultiParallelogramEncoder::IsInitialized() const
```

AST · строки 55–57

```
56 Возвращает this->mesh_data().IsInitialized()
```

<a id="sym-420714"></a>

## draco::MeshPredictionSchemeMultiParallelogramEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_multi_parallelogram_encoder.h, строка 63 · function

```
bool draco::MeshPredictionSchemeMultiParallelogramEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex *)
```

AST · строки 63–129

```
66 Вызывает this->transform().Init(in_data, size, num_components)
67 Объявляет — const CornerTable *const table = this->mesh_data().corner_table();
68 Объявляет — const std::vector<int32_t> *const vertex_to_data_map = this->mesh_data().vertex_to_data_map();
72 Объявляет — std::unique_ptr<DataTypeT[]> pred_vals(new DataTypeT[num_components]());
73 Объявляет — std::unique_ptr<DataTypeT[]> parallelogram_pred_vals( new DataTypeT[num_components]());
78 Цикл — for (int p = static_cast<int>(this->mesh_data().data_to_corner_map()->size() - 1); p > 0; --p)
81   Объявляет — const CornerIndex start_corner_id = this->mesh_data().data_to_corner_map()->at(p);
86   Объявляет — CornerIndex corner_id(start_corner_id);
87   Объявляет — int num_parallelograms = 0;
88   Цикл — for (int i = 0; i < num_components; ++i)
89     Записывает в pred_vals[i] значение static_cast<DataTypeT>(0)
91   Цикл с условием — while (corner_id != kInvalidCornerIndex)
92     Если (ComputeParallelogramPrediction( p, corner_id, table, *vertex_to_data_map, in_data, num_components, parallelogram_pred_vals.get()))
95       Цикл — for (int c = 0; c < num_components; ++c)
96         Обновляет pred_vals[c] операцией += с parallelogram_pred_vals[c]
98       Операция — ++num_parallelograms
102     Записывает в corner_id значение table->SwingRight(corner_id)
103     Если (corner_id == start_corner_id)
104       Записывает в corner_id значение kInvalidCornerIndex
107   Объявляет — const int dst_offset = p * num_components;
108   Если (num_parallelograms == 0)
111     Объявляет — const int src_offset = (p - 1) * num_components;
112     Вызывает this->transform().ComputeCorrection( in_data + dst_offset, in_data + src_offset, out_corr + dst_offset)
114   Иначе
116     Цикл — for (int c = 0; c < num_components; ++c)
117       Обновляет pred_vals[c] операцией /= с num_parallelograms
119     Вызывает this->transform().ComputeCorrection(in_data + dst_offset, pred_vals.get(), out_corr + dst_offset)
124 Цикл — for (int i = 0; i < num_components; ++i)
125   Записывает в pred_vals[i] значение static_cast<DataTypeT>(0)
127 Вызывает this->transform().ComputeCorrection(in_data, pred_vals.get(), out_corr)
128 Возвращает true
```

<a id="sym-420715"></a>

## draco::MeshPredictionSchemeParallelogramDecoder::MeshPredictionSchemeParallelogramDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_decoder.h, строка 33 · function

```
draco::MeshPredictionSchemeParallelogramDecoder::MeshPredictionSchemeParallelogramDecoder(const PointAttribute * attribute)
```

AST · строки 33–36

```
35 Инициализирует — : MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>( attribute)
36 Пустое тело функции.
```

<a id="sym-420716"></a>

## draco::MeshPredictionSchemeParallelogramDecoder::MeshPredictionSchemeParallelogramDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_decoder.h, строка 37 · function

```
draco::MeshPredictionSchemeParallelogramDecoder::MeshPredictionSchemeParallelogramDecoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 37–41

```
40 Инициализирует — : MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data)
41 Пустое тело функции.
```

<a id="sym-420717"></a>

## draco::MeshPredictionSchemeParallelogramDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_decoder.h, строка 43 · prototype

```
bool draco::MeshPredictionSchemeParallelogramDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420720)

<a id="sym-420718"></a>

## draco::MeshPredictionSchemeParallelogramDecoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_decoder.h, строка 46 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeParallelogramDecoder::GetPredictionMethod() const
```

AST · строки 46–48

```
47 Возвращает MESH_PREDICTION_PARALLELOGRAM
```

<a id="sym-420719"></a>

## draco::MeshPredictionSchemeParallelogramDecoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_decoder.h, строка 50 · function

```
bool draco::MeshPredictionSchemeParallelogramDecoder::IsInitialized() const
```

AST · строки 50–52

```
51 Возвращает this->mesh_data().IsInitialized()
```

<a id="sym-420720"></a>

## draco::MeshPredictionSchemeParallelogramDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_decoder.h, строка 58 · function

```
bool draco::MeshPredictionSchemeParallelogramDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int,int num_components,const PointIndex *)
```

AST · строки 58–94

```
61 Вызывает this->transform().Init(num_components)
63 Объявляет — const CornerTable *const table = this->mesh_data().corner_table();
64 Объявляет — const std::vector<int32_t> *const vertex_to_data_map = this->mesh_data().vertex_to_data_map();
68 Объявляет — std::unique_ptr<DataTypeT[]> pred_vals(new DataTypeT[num_components]());
71 Вызывает this->transform().ComputeOriginalValue(pred_vals.get(), in_corr, out_data)
73 Объявляет — const int corner_map_size = static_cast<int>(this->mesh_data().data_to_corner_map()->size());
75 Цикл — for (int p = 1; p < corner_map_size; ++p)
76   Объявляет — const CornerIndex corner_id = this->mesh_data().data_to_corner_map()->at(p);
77   Объявляет — const int dst_offset = p * num_components;
78   Если (!ComputeParallelogramPrediction(p, corner_id, table, *vertex_to_data_map, out_data, num_components, pred_vals.get()))
84     Объявляет — const int src_offset = (p - 1) * num_components;
85     Вызывает this->transform().ComputeOriginalValue( out_data + src_offset, in_corr + dst_offset, out_data + dst_offset)
87   Иначе
89     Вызывает this->transform().ComputeOriginalValue( pred_vals.get(), in_corr + dst_offset, out_data + dst_offset)
93 Возвращает true
```

<a id="sym-420721"></a>

## draco::MeshPredictionSchemeParallelogramEncoder::MeshPredictionSchemeParallelogramEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_encoder.h, строка 44 · function

```
draco::MeshPredictionSchemeParallelogramEncoder::MeshPredictionSchemeParallelogramEncoder(const PointAttribute * attribute)
```

AST · строки 44–47

```
46 Инициализирует — : MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>( attribute)
47 Пустое тело функции.
```

<a id="sym-420722"></a>

## draco::MeshPredictionSchemeParallelogramEncoder::MeshPredictionSchemeParallelogramEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_encoder.h, строка 48 · function

```
draco::MeshPredictionSchemeParallelogramEncoder::MeshPredictionSchemeParallelogramEncoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 48–52

```
51 Инициализирует — : MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data)
52 Пустое тело функции.
```

<a id="sym-420723"></a>

## draco::MeshPredictionSchemeParallelogramEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_encoder.h, строка 54 · prototype

```
bool draco::MeshPredictionSchemeParallelogramEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420726)

<a id="sym-420724"></a>

## draco::MeshPredictionSchemeParallelogramEncoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_encoder.h, строка 57 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeParallelogramEncoder::GetPredictionMethod() const
```

AST · строки 57–59

```
58 Возвращает MESH_PREDICTION_PARALLELOGRAM
```

<a id="sym-420725"></a>

## draco::MeshPredictionSchemeParallelogramEncoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_encoder.h, строка 61 · function

```
bool draco::MeshPredictionSchemeParallelogramEncoder::IsInitialized() const
```

AST · строки 61–63

```
62 Возвращает this->mesh_data().IsInitialized()
```

<a id="sym-420726"></a>

## draco::MeshPredictionSchemeParallelogramEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_encoder.h, строка 69 · function

```
bool draco::MeshPredictionSchemeParallelogramEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex *)
```

AST · строки 69–107

```
72 Вызывает this->transform().Init(in_data, size, num_components)
74 Объявляет — std::unique_ptr<DataTypeT[]> pred_vals(new DataTypeT[num_components]());
78 Объявляет — const CornerTable *const table = this->mesh_data().corner_table();
79 Объявляет — const std::vector<int32_t> *const vertex_to_data_map = this->mesh_data().vertex_to_data_map();
81 Цикл — for (int p = static_cast<int>(this->mesh_data().data_to_corner_map()->size() - 1); p > 0; --p)
84   Объявляет — const CornerIndex corner_id = this->mesh_data().data_to_corner_map()->at(p);
85   Объявляет — const int dst_offset = p * num_components;
86   Если (!ComputeParallelogramPrediction(p, corner_id, table, *vertex_to_data_map, in_data, num_components, pred_vals.get()))
92     Объявляет — const int src_offset = (p - 1) * num_components;
93     Вызывает this->transform().ComputeCorrection( in_data + dst_offset, in_data + src_offset, out_corr + dst_offset)
95   Иначе
97     Вызывает this->transform().ComputeCorrection(in_data + dst_offset, pred_vals.get(), out_corr + dst_offset)
102 Цикл — for (int i = 0; i < num_components; ++i)
103   Записывает в pred_vals[i] значение static_cast<DataTypeT>(0)
105 Вызывает this->transform().ComputeCorrection(in_data, pred_vals.get(), out_corr)
106 Возвращает true
```

<a id="sym-420727"></a>

## draco::GetParallelogramEntries

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_shared.h, строка 28 · function

```
void draco::GetParallelogramEntries(const CornerIndex ci,const CornerTableT * table,const std::vector<int32_t> & vertex_to_data_map,int * opp_entry,int * next_entry,int * prev_entry)
```

AST · строки 28–38

```
35 Записывает в *opp_entry значение vertex_to_data_map[table->Vertex(ci).value()]
36 Записывает в *next_entry значение vertex_to_data_map[table->Vertex(table->Next(ci)).value()]
37 Записывает в *prev_entry значение vertex_to_data_map[table->Vertex(table->Previous(ci)).value()]
```

<a id="sym-420728"></a>

## draco::ComputeParallelogramPrediction

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_parallelogram_shared.h, строка 45 · function

```
bool draco::ComputeParallelogramPrediction(int data_entry_id,const CornerIndex ci,const CornerTableT * table,const std::vector<int32_t> & vertex_to_data_map,const DataTypeT * in_data,int num_components,DataTypeT * out_prediction)
```

AST · строки 45–74

```
49 Объявляет — const CornerIndex oci = table->Opposite(ci);
50 Если (oci == kInvalidCornerIndex)
51   Возвращает false
53 Объявляет — int vert_opp, vert_next, vert_prev;
54 Вызывает GetParallelogramEntries<CornerTableT>(oci, table, vertex_to_data_map, &vert_opp, &vert_next, &vert_prev)
56 Если (vert_opp < data_entry_id && vert_next < data_entry_id && vert_prev < data_entry_id)
59   Объявляет — const int v_opp_off = vert_opp * num_components;
60   Объявляет — const int v_next_off = vert_next * num_components;
61   Объявляет — const int v_prev_off = vert_prev * num_components;
62   Цикл — for (int c = 0; c < num_components; ++c)
63     Объявляет — const int64_t in_data_next_off = in_data[v_next_off + c];
64     Объявляет — const int64_t in_data_prev_off = in_data[v_prev_off + c];
65     Объявляет — const int64_t in_data_opp_off = in_data[v_opp_off + c];
66     Объявляет — const int64_t result = (in_data_next_off + in_data_prev_off) - in_data_opp_off;
69     Записывает в out_prediction[c] значение static_cast<DataTypeT>(result)
71   Возвращает true
73 Возвращает false
```

<a id="sym-420729"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::MeshPredictionSchemeTexCoordsDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 41 · function

```
draco::MeshPredictionSchemeTexCoordsDecoder::MeshPredictionSchemeTexCoordsDecoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data,int version)
```

AST · строки 41–49

```
44 Инициализирует — : MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data), pos_attribute_(nullptr), entry_to_point_id_map_(nullptr), num_components_(0), version_(version)
49 Пустое тело функции.
```

<a id="sym-420730"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 51 · prototype

```
bool draco::MeshPredictionSchemeTexCoordsDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420740)

<a id="sym-420731"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::DecodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 55 · prototype

```
bool draco::MeshPredictionSchemeTexCoordsDecoder::DecodePredictionData(DecoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0421.md#sym-420741)

<a id="sym-420732"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 57 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeTexCoordsDecoder::GetPredictionMethod() const
```

AST · строки 57–59

```
58 Возвращает MESH_PREDICTION_TEX_COORDS_DEPRECATED
```

<a id="sym-420733"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 61 · function

```
bool draco::MeshPredictionSchemeTexCoordsDecoder::IsInitialized() const
```

AST · строки 61–69

```
62 Если (pos_attribute_ == nullptr)
63   Возвращает false
65 Если (!this->mesh_data().IsInitialized())
66   Возвращает false
68 Возвращает true
```

<a id="sym-420734"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::GetNumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 71 · function

```
int draco::MeshPredictionSchemeTexCoordsDecoder::GetNumParentAttributes() const
```

AST · строки 71–71

```
71 Возвращает 1
```

<a id="sym-420735"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::GetParentAttributeType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 73 · function

```
GeometryAttribute::Type draco::MeshPredictionSchemeTexCoordsDecoder::GetParentAttributeType(int i) const
```

AST · строки 73–77

```
74 Вызывает DRACO_DCHECK_EQ(i, 0)
75 Операция — (void)i
76 Возвращает GeometryAttribute::POSITION
```

<a id="sym-420736"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::SetParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 79 · function

```
bool draco::MeshPredictionSchemeTexCoordsDecoder::SetParentAttribute(const PointAttribute * att)
```

AST · строки 79–91

```
80 Если (att == nullptr)
81   Возвращает false
83 Если (att->attribute_type() != GeometryAttribute::POSITION)
84   Возвращает false
86 Если (att->num_components() != 3)
87   Возвращает false
89 Записывает в pos_attribute_ значение att
90 Возвращает true
```

<a id="sym-420737"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::GetPositionForEntryId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 94 · function

```
Vector3f draco::MeshPredictionSchemeTexCoordsDecoder::GetPositionForEntryId(int entry_id) const
```

AST · строки 94–100

```
95 Объявляет — const PointIndex point_id = entry_to_point_id_map_[entry_id];
96 Объявляет — Vector3f pos;
97 Вызывает pos_attribute_->ConvertValue(pos_attribute_->mapped_index(point_id), &pos[0])
99 Возвращает pos
```

<a id="sym-420738"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::GetTexCoordForEntryId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 102 · function

```
Vector2f draco::MeshPredictionSchemeTexCoordsDecoder::GetTexCoordForEntryId(int entry_id,const DataTypeT * data) const
```

AST · строки 102–106

```
103 Объявляет — const int data_offset = entry_id * num_components_;
104 Возвращает Vector2f(static_cast<float>(data[data_offset]), static_cast<float>(data[data_offset + 1]))
```

<a id="sym-420739"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::ComputePredictedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 108 · prototype

```
bool draco::MeshPredictionSchemeTexCoordsDecoder::ComputePredictedValue(CornerIndex corner_id,const DataTypeT * data,int data_id)
```

[Разбор связанной реализации](symbols-0421.md#sym-420742)

<a id="sym-420740"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 123 · function

```
bool draco::MeshPredictionSchemeTexCoordsDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int,int num_components,const PointIndex * entry_to_point_id_map)
```

AST · строки 123–149

```
126 Если (num_components != 2)
128   Возвращает false
130 Записывает в num_components_ значение num_components
131 Записывает в entry_to_point_id_map_ значение entry_to_point_id_map
132 Записывает в predicted_value_ значение std::unique_ptr<DataTypeT[]>(new DataTypeT[num_components])
134 Вызывает this->transform().Init(num_components)
136 Объявляет — const int corner_map_size = static_cast<int>(this->mesh_data().data_to_corner_map()->size());
138 Цикл — for (int p = 0; p < corner_map_size; ++p)
139   Объявляет — const CornerIndex corner_id = this->mesh_data().data_to_corner_map()->at(p);
140   Если (!ComputePredictedValue(corner_id, out_data, p))
141     Возвращает false
144   Объявляет — const int dst_offset = p * num_components;
145   Вызывает this->transform().ComputeOriginalValue( predicted_value_.get(), in_corr + dst_offset, out_data + dst_offset)
148 Возвращает true
```

<a id="sym-420741"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::DecodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 153 · function

```
bool draco::MeshPredictionSchemeTexCoordsDecoder::DecodePredictionData(DecoderBuffer * buffer)
```

AST · строки 153–188

```
155 Объявляет — uint32_t num_orientations = 0;
156 Если (buffer->bitstream_version() < DRACO_BITSTREAM_VERSION(2, 2))
157   Если (!buffer->Decode(&num_orientations))
158     Возвращает false
160 Иначе
161   Если (!DecodeVarint(&num_orientations, buffer))
162     Возвращает false
165 Если (num_orientations == 0)
166   Возвращает false
168 Если (num_orientations > this->mesh_data().corner_table()->num_corners())
171   Возвращает false
173 Вызывает orientations_.resize(num_orientations)
174 Объявляет — bool last_orientation = true;
175 Объявляет — RAnsBitDecoder decoder;
176 Если (!decoder.StartDecoding(buffer))
177   Возвращает false
179 Цикл — for (uint32_t i = 0; i < num_orientations; ++i)
180   Если (!decoder.DecodeNextBit())
181     Записывает в last_orientation значение !last_orientation
183   Записывает в orientations_[i] значение last_orientation
185 Вызывает decoder.EndDecoding()
186 Возвращает MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>::DecodePredictionData(buffer)
```

<a id="sym-420742"></a>

## draco::MeshPredictionSchemeTexCoordsDecoder::ComputePredictedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_decoder.h, строка 192 · function

```
bool draco::MeshPredictionSchemeTexCoordsDecoder::ComputePredictedValue(CornerIndex corner_id,const DataTypeT * data,int data_id)
```

AST · строки 192–367

```
197 Объявляет — const CornerIndex next_corner_id = this->mesh_data().corner_table()->Next(corner_id);
199 Объявляет — const CornerIndex prev_corner_id = this->mesh_data().corner_table()->Previous(corner_id);
203 Объявляет — int next_data_id, prev_data_id;
205 Объявляет — int next_vert_id, prev_vert_id;
206 Записывает в next_vert_id значение this->mesh_data().corner_table()->Vertex(next_corner_id).value()
208 Записывает в prev_vert_id значение this->mesh_data().corner_table()->Vertex(prev_corner_id).value()
211 Записывает в next_data_id значение this->mesh_data().vertex_to_data_map()->at(next_vert_id)
212 Записывает в prev_data_id значение this->mesh_data().vertex_to_data_map()->at(prev_vert_id)
214 Если (prev_data_id < data_id && next_data_id < data_id)
216   Объявляет — const Vector2f n_uv = GetTexCoordForEntryId(next_data_id, data);
217   Объявляет — const Vector2f p_uv = GetTexCoordForEntryId(prev_data_id, data);
218   Если (p_uv == n_uv)
222     Перебор — for (const int i : {0, 1})
223       Если (std::isnan(p_uv[i]) || static_cast<double>(p_uv[i]) > INT_MAX || static_cast<double>(p_uv[i]) < INT_MIN)
225         Записывает в predicted_value_[i] значение INT_MIN
226       Иначе
227         Записывает в predicted_value_[i] значение static_cast<int>(p_uv[i])
230     Возвращает true
234   Объявляет — const Vector3f tip_pos = GetPositionForEntryId(data_id);
235   Объявляет — const Vector3f next_pos = GetPositionForEntryId(next_data_id);
236   Объявляет — const Vector3f prev_pos = GetPositionForEntryId(prev_data_id);
260   Объявляет — const Vector3f pn = prev_pos - next_pos;
261   Объявляет — const Vector3f cn = tip_pos - next_pos;
262   Объявляет — const float pn_norm2_squared = pn.SquaredNorm();
269   Объявляет — float s, t;
273   Если (version_ < DRACO_BITSTREAM_VERSION(1, 2) || pn_norm2_squared > 0)
274     Записывает в s значение pn.Dot(cn) / pn_norm2_squared
278     Записывает в t значение sqrt((cn - pn * s).SquaredNorm() / pn_norm2_squared)
279   Иначе
280     Записывает в s значение 0
281     Записывает в t значение 0
298   Объявляет — const Vector2f pn_uv = p_uv - n_uv;
299   Объявляет — const float pnus = pn_uv[0] * s + n_uv[0];
300   Объявляет — const float pnut = pn_uv[0] * t;
301   Объявляет — const float pnvs = pn_uv[1] * s + n_uv[1];
302   Объявляет — const float pnvt = pn_uv[1] * t;
303   Объявляет — Vector2f predicted_uv;
304   Если (orientations_.empty())
305     Возвращает false
309   Объявляет — const bool orientation = orientations_.back();
310   Вызывает orientations_.pop_back()
311   Если (orientation)
312     Записывает в predicted_uv значение Vector2f(pnus - pnvt, pnvs + pnut)
313   Иначе
314     Записывает в predicted_uv значение Vector2f(pnus + pnvt, pnvs - pnut)
316   Если (std::is_integral<DataTypeT>::value)
320     Объявляет — const double u = floor(predicted_uv[0] + 0.5);
321     Если (std::isnan(u) || u > INT_MAX || u < INT_MIN)
322       Записывает в predicted_value_[0] значение INT_MIN
323     Иначе
324       Записывает в predicted_value_[0] значение static_cast<int>(u)
326     Объявляет — const double v = floor(predicted_uv[1] + 0.5);
327     Если (std::isnan(v) || v > INT_MAX || v < INT_MIN)
328       Записывает в predicted_value_[1] значение INT_MIN
329     Иначе
330       Записывает в predicted_value_[1] значение static_cast<int>(v)
332   Иначе
333     Записывает в predicted_value_[0] значение static_cast<int>(predicted_uv[0])
334     Записывает в predicted_value_[1] значение static_cast<int>(predicted_uv[1])
337   Возвращает true
342 Объявляет — int data_offset = 0;
343 Если (prev_data_id < data_id)
345   Записывает в data_offset значение prev_data_id * num_components_
347 Если (next_data_id < data_id)
349   Записывает в data_offset значение next_data_id * num_components_
350 Иначе
353   Если (data_id > 0)
354     Записывает в data_offset значение (data_id - 1) * num_components_
355   Иначе
357     Цикл — for (int i = 0; i < num_components_; ++i)
358       Записывает в predicted_value_[i] значение 0
360     Возвращает true
363 Цикл — for (int i = 0; i < num_components_; ++i)
364   Записывает в predicted_value_[i] значение data[data_offset + i]
366 Возвращает true
```

<a id="sym-420743"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::MeshPredictionSchemeTexCoordsEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 39 · function

```
draco::MeshPredictionSchemeTexCoordsEncoder::MeshPredictionSchemeTexCoordsEncoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 39–46

```
42 Инициализирует — : MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data), pos_attribute_(nullptr), entry_to_point_id_map_(nullptr), num_components_(0)
46 Пустое тело функции.
```

<a id="sym-420744"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 48 · prototype

```
bool draco::MeshPredictionSchemeTexCoordsEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420754)

<a id="sym-420745"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::EncodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 52 · prototype

```
bool draco::MeshPredictionSchemeTexCoordsEncoder::EncodePredictionData(EncoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0421.md#sym-420755)

<a id="sym-420746"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 54 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeTexCoordsEncoder::GetPredictionMethod() const
```

AST · строки 54–56

```
55 Возвращает MESH_PREDICTION_TEX_COORDS_DEPRECATED
```

<a id="sym-420747"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 58 · function

```
bool draco::MeshPredictionSchemeTexCoordsEncoder::IsInitialized() const
```

AST · строки 58–66

```
59 Если (pos_attribute_ == nullptr)
60   Возвращает false
62 Если (!this->mesh_data().IsInitialized())
63   Возвращает false
65 Возвращает true
```

<a id="sym-420748"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::GetNumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 68 · function

```
int draco::MeshPredictionSchemeTexCoordsEncoder::GetNumParentAttributes() const
```

AST · строки 68–68

```
68 Возвращает 1
```

<a id="sym-420749"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::GetParentAttributeType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 70 · function

```
GeometryAttribute::Type draco::MeshPredictionSchemeTexCoordsEncoder::GetParentAttributeType(int i) const
```

AST · строки 70–74

```
71 Вызывает DRACO_DCHECK_EQ(i, 0)
72 Операция — (void)i
73 Возвращает GeometryAttribute::POSITION
```

<a id="sym-420750"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::SetParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 76 · function

```
bool draco::MeshPredictionSchemeTexCoordsEncoder::SetParentAttribute(const PointAttribute * att)
```

AST · строки 76–85

```
77 Если (att->attribute_type() != GeometryAttribute::POSITION)
78   Возвращает false
80 Если (att->num_components() != 3)
81   Возвращает false
83 Записывает в pos_attribute_ значение att
84 Возвращает true
```

<a id="sym-420751"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::GetPositionForEntryId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 88 · function

```
Vector3f draco::MeshPredictionSchemeTexCoordsEncoder::GetPositionForEntryId(int entry_id) const
```

AST · строки 88–94

```
89 Объявляет — const PointIndex point_id = entry_to_point_id_map_[entry_id];
90 Объявляет — Vector3f pos;
91 Вызывает pos_attribute_->ConvertValue(pos_attribute_->mapped_index(point_id), &pos[0])
93 Возвращает pos
```

<a id="sym-420752"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::GetTexCoordForEntryId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 96 · function

```
Vector2f draco::MeshPredictionSchemeTexCoordsEncoder::GetTexCoordForEntryId(int entry_id,const DataTypeT * data) const
```

AST · строки 96–100

```
97 Объявляет — const int data_offset = entry_id * num_components_;
98 Возвращает Vector2f(static_cast<float>(data[data_offset]), static_cast<float>(data[data_offset + 1]))
```

<a id="sym-420753"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::ComputePredictedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 102 · prototype

```
void draco::MeshPredictionSchemeTexCoordsEncoder::ComputePredictedValue(CornerIndex corner_id,const DataTypeT * data,int data_id)
```

[Разбор связанной реализации](symbols-0421.md#sym-420756)

<a id="sym-420754"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 116 · function

```
bool draco::MeshPredictionSchemeTexCoordsEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

AST · строки 116–137

```
119 Записывает в num_components_ значение num_components
120 Записывает в entry_to_point_id_map_ значение entry_to_point_id_map
121 Записывает в predicted_value_ значение std::unique_ptr<DataTypeT[]>(new DataTypeT[num_components])
123 Вызывает this->transform().Init(in_data, size, num_components)
126 Цикл — for (int p = static_cast<int>(this->mesh_data().data_to_corner_map()->size()) - 1; p >= 0; --p)
129   Объявляет — const CornerIndex corner_id = this->mesh_data().data_to_corner_map()->at(p);
130   Вызывает ComputePredictedValue(corner_id, in_data, p)
132   Объявляет — const int dst_offset = p * num_components;
133   Вызывает this->transform().ComputeCorrection( in_data + dst_offset, predicted_value_.get(), out_corr + dst_offset)
136 Возвращает true
```

<a id="sym-420755"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::EncodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 141 · function

```
bool draco::MeshPredictionSchemeTexCoordsEncoder::EncodePredictionData(EncoderBuffer * buffer)
```

AST · строки 141–155

```
143 Объявляет — const uint32_t num_orientations = static_cast<uint32_t>(orientations_.size());
144 Вызывает EncodeVarint(num_orientations, buffer)
145 Объявляет — bool last_orientation = true;
146 Объявляет — RAnsBitEncoder encoder;
147 Вызывает encoder.StartEncoding()
148 Перебор — for (bool orientation : orientations_)
149   Вызывает encoder.EncodeBit(orientation == last_orientation)
150   Записывает в last_orientation значение orientation
152 Вызывает encoder.EndEncoding(buffer)
153 Возвращает MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>::EncodePredictionData(buffer)
```

<a id="sym-420756"></a>

## draco::MeshPredictionSchemeTexCoordsEncoder::ComputePredictedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_encoder.h, строка 159 · function

```
void draco::MeshPredictionSchemeTexCoordsEncoder::ComputePredictedValue(CornerIndex corner_id,const DataTypeT * data,int data_id)
```

AST · строки 159–314

```
164 Объявляет — const CornerIndex next_corner_id = this->mesh_data().corner_table()->Next(corner_id);
166 Объявляет — const CornerIndex prev_corner_id = this->mesh_data().corner_table()->Previous(corner_id);
170 Объявляет — int next_data_id, prev_data_id;
172 Объявляет — int next_vert_id, prev_vert_id;
173 Записывает в next_vert_id значение this->mesh_data().corner_table()->Vertex(next_corner_id).value()
175 Записывает в prev_vert_id значение this->mesh_data().corner_table()->Vertex(prev_corner_id).value()
178 Записывает в next_data_id значение this->mesh_data().vertex_to_data_map()->at(next_vert_id)
179 Записывает в prev_data_id значение this->mesh_data().vertex_to_data_map()->at(prev_vert_id)
181 Если (prev_data_id < data_id && next_data_id < data_id)
183   Объявляет — const Vector2f n_uv = GetTexCoordForEntryId(next_data_id, data);
184   Объявляет — const Vector2f p_uv = GetTexCoordForEntryId(prev_data_id, data);
185   Если (p_uv == n_uv)
187     Записывает в predicted_value_[0] значение static_cast<int>(p_uv[0])
188     Записывает в predicted_value_[1] значение static_cast<int>(p_uv[1])
189     Завершает вызов без значения
193   Объявляет — const Vector3f tip_pos = GetPositionForEntryId(data_id);
194   Объявляет — const Vector3f next_pos = GetPositionForEntryId(next_data_id);
195   Объявляет — const Vector3f prev_pos = GetPositionForEntryId(prev_data_id);
219   Объявляет — const Vector3f pn = prev_pos - next_pos;
220   Объявляет — const Vector3f cn = tip_pos - next_pos;
221   Объявляет — const float pn_norm2_squared = pn.SquaredNorm();
228   Объявляет — float s, t;
232   Если (pn_norm2_squared > 0)
233     Записывает в s значение pn.Dot(cn) / pn_norm2_squared
237     Записывает в t значение sqrt((cn - pn * s).SquaredNorm() / pn_norm2_squared)
238   Иначе
239     Записывает в s значение 0
240     Записывает в t значение 0
257   Объявляет — const Vector2f pn_uv = p_uv - n_uv;
258   Объявляет — const float pnus = pn_uv[0] * s + n_uv[0];
259   Объявляет — const float pnut = pn_uv[0] * t;
260   Объявляет — const float pnvs = pn_uv[1] * s + n_uv[1];
261   Объявляет — const float pnvt = pn_uv[1] * t;
262   Объявляет — Vector2f predicted_uv;
266   Объявляет — const Vector2f predicted_uv_0(pnus - pnvt, pnvs + pnut);
267   Объявляет — const Vector2f predicted_uv_1(pnus + pnvt, pnvs - pnut);
268   Объявляет — const Vector2f c_uv = GetTexCoordForEntryId(data_id, data);
269   Если ((c_uv - predicted_uv_0).SquaredNorm() < (c_uv - predicted_uv_1).SquaredNorm())
271     Записывает в predicted_uv значение predicted_uv_0
272     Вызывает orientations_.push_back(true)
273   Иначе
274     Записывает в predicted_uv значение predicted_uv_1
275     Вызывает orientations_.push_back(false)
277   Если (std::is_integral<DataTypeT>::value)
279     Записывает в predicted_value_[0] значение static_cast<int>(floor(predicted_uv[0] + 0.5))
280     Записывает в predicted_value_[1] значение static_cast<int>(floor(predicted_uv[1] + 0.5))
281   Иначе
282     Записывает в predicted_value_[0] значение static_cast<int>(predicted_uv[0])
283     Записывает в predicted_value_[1] значение static_cast<int>(predicted_uv[1])
285   Завершает вызов без значения
290 Объявляет — int data_offset = 0;
291 Если (prev_data_id < data_id)
293   Записывает в data_offset значение prev_data_id * num_components_
295 Если (next_data_id < data_id)
297   Записывает в data_offset значение next_data_id * num_components_
298 Иначе
301   Если (data_id > 0)
302     Записывает в data_offset значение (data_id - 1) * num_components_
303   Иначе
305     Цикл — for (int i = 0; i < num_components_; ++i)
306       Записывает в predicted_value_[i] значение 0
308     Завершает вызов без значения
311 Цикл — for (int i = 0; i < num_components_; ++i)
312   Записывает в predicted_value_[i] значение data[data_offset + i]
```

<a id="sym-420757"></a>

## draco::MeshPredictionSchemeTexCoordsPortableDecoder::MeshPredictionSchemeTexCoordsPortableDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_decoder.h, строка 33 · function

```
draco::MeshPredictionSchemeTexCoordsPortableDecoder::MeshPredictionSchemeTexCoordsPortableDecoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 33–38

```
36 Инициализирует — : MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data), predictor_(mesh_data)
38 Пустое тело функции.
```

<a id="sym-420758"></a>

## draco::MeshPredictionSchemeTexCoordsPortableDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_decoder.h, строка 40 · prototype

```
bool draco::MeshPredictionSchemeTexCoordsPortableDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420765)

<a id="sym-420759"></a>

## draco::MeshPredictionSchemeTexCoordsPortableDecoder::DecodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_decoder.h, строка 44 · prototype

```
bool draco::MeshPredictionSchemeTexCoordsPortableDecoder::DecodePredictionData(DecoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0421.md#sym-420766)

<a id="sym-420760"></a>

## draco::MeshPredictionSchemeTexCoordsPortableDecoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_decoder.h, строка 46 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeTexCoordsPortableDecoder::GetPredictionMethod() const
```

AST · строки 46–48

```
47 Возвращает MESH_PREDICTION_TEX_COORDS_PORTABLE
```

<a id="sym-420761"></a>

## draco::MeshPredictionSchemeTexCoordsPortableDecoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_decoder.h, строка 50 · function

```
bool draco::MeshPredictionSchemeTexCoordsPortableDecoder::IsInitialized() const
```

AST · строки 50–58

```
51 Если (!predictor_.IsInitialized())
52   Возвращает false
54 Если (!this->mesh_data().IsInitialized())
55   Возвращает false
57 Возвращает true
```

<a id="sym-420762"></a>

## draco::MeshPredictionSchemeTexCoordsPortableDecoder::GetNumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_decoder.h, строка 60 · function

```
int draco::MeshPredictionSchemeTexCoordsPortableDecoder::GetNumParentAttributes() const
```

AST · строки 60–60

```
60 Возвращает 1
```

<a id="sym-420763"></a>

## draco::MeshPredictionSchemeTexCoordsPortableDecoder::GetParentAttributeType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_decoder.h, строка 62 · function

```
GeometryAttribute::Type draco::MeshPredictionSchemeTexCoordsPortableDecoder::GetParentAttributeType(int i) const
```

AST · строки 62–66

```
63 Вызывает DRACO_DCHECK_EQ(i, 0)
64 Операция — (void)i
65 Возвращает GeometryAttribute::POSITION
```

<a id="sym-420764"></a>

## draco::MeshPredictionSchemeTexCoordsPortableDecoder::SetParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_decoder.h, строка 68 · function

```
bool draco::MeshPredictionSchemeTexCoordsPortableDecoder::SetParentAttribute(const PointAttribute * att)
```

AST · строки 68–77

```
69 Если (!att || att->attribute_type() != GeometryAttribute::POSITION)
70   Возвращает false
72 Если (att->num_components() != 3)
73   Возвращает false
75 Вызывает predictor_.SetPositionAttribute(*att)
76 Возвращает true
```

<a id="sym-420765"></a>

## draco::MeshPredictionSchemeTexCoordsPortableDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_decoder.h, строка 87 · function

```
bool draco::MeshPredictionSchemeTexCoordsPortableDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int,int num_components,const PointIndex * entry_to_point_id_map)
```

Границы Ctags · строки 87–113

```
91 Если (num_components != MeshPredictionSchemeTexCoordsPortablePredictor< DataTypeT, MeshDataT>::kNumComponents)
93   Возвращает false
95 Вызывает predictor_.SetEntryToPointIdMap(entry_to_point_id_map)
96 Вызывает this->transform().Init(num_components)
98 Объявляет — const int corner_map_size = static_cast<int>(this->mesh_data().data_to_corner_map()->size());
100 Цикл — for (int p = 0; p < corner_map_size; ++p)
101   Объявляет — const CornerIndex corner_id = this->mesh_data().data_to_corner_map()->at(p);
102   Если (!predictor_.template ComputePredictedValue<false>(corner_id, out_data, p))
104     Возвращает false
107   Объявляет — const int dst_offset = p * num_components;
108   Вызывает this->transform().ComputeOriginalValue(predictor_.predicted_value(), in_corr + dst_offset, out_data + dst_offset)
112 Возвращает true
```

<a id="sym-420766"></a>

## draco::MeshPredictionSchemeTexCoordsPortableDecoder::DecodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_decoder.h, строка 117 · function

```
bool draco::MeshPredictionSchemeTexCoordsPortableDecoder::DecodePredictionData(DecoderBuffer * buffer)
```

Границы Ctags · строки 117–139

```
120 Объявляет — int32_t num_orientations = 0;
121 Если (!buffer->Decode(&num_orientations) || num_orientations < 0)
122   Возвращает false
124 Вызывает predictor_.ResizeOrientations(num_orientations)
125 Объявляет — bool last_orientation = true;
126 Объявляет — RAnsBitDecoder decoder;
127 Если (!decoder.StartDecoding(buffer))
128   Возвращает false
130 Цикл — for (int i = 0; i < num_orientations; ++i)
131   Если (!decoder.DecodeNextBit())
132     Записывает в last_orientation значение !last_orientation
134   Вызывает predictor_.set_orientation(i, last_orientation)
136 Вызывает decoder.EndDecoding()
137 Возвращает MeshPredictionSchemeDecoder<DataTypeT, TransformT, MeshDataT>::DecodePredictionData(buffer)
```

<a id="sym-420767"></a>

## draco::MeshPredictionSchemeTexCoordsPortableEncoder::MeshPredictionSchemeTexCoordsPortableEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_encoder.h, строка 36 · function

```
draco::MeshPredictionSchemeTexCoordsPortableEncoder::MeshPredictionSchemeTexCoordsPortableEncoder(const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data)
```

AST · строки 36–41

```
39 Инициализирует — : MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data), predictor_(mesh_data)
41 Пустое тело функции.
```

<a id="sym-420768"></a>

## draco::MeshPredictionSchemeTexCoordsPortableEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_encoder.h, строка 43 · prototype

```
bool draco::MeshPredictionSchemeTexCoordsPortableEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420775)

<a id="sym-420769"></a>

## draco::MeshPredictionSchemeTexCoordsPortableEncoder::EncodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_encoder.h, строка 47 · prototype

```
bool draco::MeshPredictionSchemeTexCoordsPortableEncoder::EncodePredictionData(EncoderBuffer * buffer)
```

[Разбор связанной реализации](symbols-0421.md#sym-420776)

<a id="sym-420770"></a>

## draco::MeshPredictionSchemeTexCoordsPortableEncoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_encoder.h, строка 49 · function

```
PredictionSchemeMethod draco::MeshPredictionSchemeTexCoordsPortableEncoder::GetPredictionMethod() const
```

AST · строки 49–51

```
50 Возвращает MESH_PREDICTION_TEX_COORDS_PORTABLE
```

<a id="sym-420771"></a>

## draco::MeshPredictionSchemeTexCoordsPortableEncoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_encoder.h, строка 53 · function

```
bool draco::MeshPredictionSchemeTexCoordsPortableEncoder::IsInitialized() const
```

AST · строки 53–61

```
54 Если (!predictor_.IsInitialized())
55   Возвращает false
57 Если (!this->mesh_data().IsInitialized())
58   Возвращает false
60 Возвращает true
```

<a id="sym-420772"></a>

## draco::MeshPredictionSchemeTexCoordsPortableEncoder::GetNumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_encoder.h, строка 63 · function

```
int draco::MeshPredictionSchemeTexCoordsPortableEncoder::GetNumParentAttributes() const
```

AST · строки 63–63

```
63 Возвращает 1
```

<a id="sym-420773"></a>

## draco::MeshPredictionSchemeTexCoordsPortableEncoder::GetParentAttributeType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_encoder.h, строка 65 · function

```
GeometryAttribute::Type draco::MeshPredictionSchemeTexCoordsPortableEncoder::GetParentAttributeType(int i) const
```

AST · строки 65–69

```
66 Вызывает DRACO_DCHECK_EQ(i, 0)
67 Операция — (void)i
68 Возвращает GeometryAttribute::POSITION
```

<a id="sym-420774"></a>

## draco::MeshPredictionSchemeTexCoordsPortableEncoder::SetParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_encoder.h, строка 71 · function

```
bool draco::MeshPredictionSchemeTexCoordsPortableEncoder::SetParentAttribute(const PointAttribute * att)
```

AST · строки 71–80

```
72 Если (att->attribute_type() != GeometryAttribute::POSITION)
73   Возвращает false
75 Если (att->num_components() != 3)
76   Возвращает false
78 Вызывает predictor_.SetPositionAttribute(*att)
79 Возвращает true
```

<a id="sym-420775"></a>

## draco::MeshPredictionSchemeTexCoordsPortableEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_encoder.h, строка 90 · function

```
bool draco::MeshPredictionSchemeTexCoordsPortableEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

AST · строки 90–112

```
93 Вызывает predictor_.SetEntryToPointIdMap(entry_to_point_id_map)
94 Вызывает this->transform().Init(in_data, size, num_components)
97 Цикл — for (int p = static_cast<int>(this->mesh_data().data_to_corner_map()->size() - 1); p >= 0; --p)
100   Объявляет — const CornerIndex corner_id = this->mesh_data().data_to_corner_map()->at(p);
101   Если (!predictor_.template ComputePredictedValue<true>(corner_id, in_data, p))
103     Возвращает false
106   Объявляет — const int dst_offset = p * num_components;
107   Вызывает this->transform().ComputeCorrection(in_data + dst_offset, predictor_.predicted_value(), out_corr + dst_offset)
111 Возвращает true
```

<a id="sym-420776"></a>

## draco::MeshPredictionSchemeTexCoordsPortableEncoder::EncodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_encoder.h, строка 116 · function

```
bool draco::MeshPredictionSchemeTexCoordsPortableEncoder::EncodePredictionData(EncoderBuffer * buffer)
```

Границы Ctags · строки 116–132

```
119 Объявляет — const int32_t num_orientations = predictor_.num_orientations();
120 Вызывает buffer->Encode(num_orientations)
121 Объявляет — bool last_orientation = true;
122 Объявляет — RAnsBitEncoder encoder;
123 Вызывает encoder.StartEncoding()
124 Цикл — for (int i = 0; i < num_orientations; ++i)
125   Объявляет — const bool orientation = predictor_.orientation(i);
126   Вызывает encoder.EncodeBit(orientation == last_orientation)
127   Записывает в last_orientation значение orientation
129 Вызывает encoder.EndEncoding(buffer)
130 Возвращает MeshPredictionSchemeEncoder<DataTypeT, TransformT, MeshDataT>::EncodePredictionData(buffer)
```

<a id="sym-420777"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::MeshPredictionSchemeTexCoordsPortablePredictor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 37 · function

```
draco::MeshPredictionSchemeTexCoordsPortablePredictor::MeshPredictionSchemeTexCoordsPortablePredictor(const MeshDataT & md)
```

AST · строки 37–40

```
38 Инициализирует — : pos_attribute_(nullptr), entry_to_point_id_map_(nullptr), mesh_data_(md)
40 Пустое тело функции.
```

<a id="sym-420778"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::SetPositionAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 41 · function

```
void draco::MeshPredictionSchemeTexCoordsPortablePredictor::SetPositionAttribute(const PointAttribute & position_attribute)
```

AST · строки 41–43

```
42 Записывает в pos_attribute_ значение &position_attribute
```

<a id="sym-420779"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::SetEntryToPointIdMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 44 · function

```
void draco::MeshPredictionSchemeTexCoordsPortablePredictor::SetEntryToPointIdMap(const PointIndex * map)
```

Выполняет присваивание entry_to_point_id_map_ из map. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–46

```
45 Записывает в entry_to_point_id_map_ значение map
```

<a id="sym-420780"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 47 · function

```
bool draco::MeshPredictionSchemeTexCoordsPortablePredictor::IsInitialized() const
```

Результат определяет оператор != для левого операнда pos_attribute_ и правого операнда nullptr.

AST · строки 47–47

```
47 Возвращает pos_attribute_ != nullptr
```

<a id="sym-420781"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::GetPositionForEntryId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 49 · function

```
VectorD<int64_t,3> draco::MeshPredictionSchemeTexCoordsPortablePredictor::GetPositionForEntryId(int entry_id) const
```

AST · строки 49–55

```
50 Объявляет — const PointIndex point_id = entry_to_point_id_map_[entry_id];
51 Объявляет — VectorD<int64_t, 3> pos;
52 Вызывает pos_attribute_->ConvertValue(pos_attribute_->mapped_index(point_id), &pos[0])
54 Возвращает pos
```

<a id="sym-420782"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::GetTexCoordForEntryId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 57 · function

```
VectorD<int64_t,2> draco::MeshPredictionSchemeTexCoordsPortablePredictor::GetTexCoordForEntryId(int entry_id,const DataTypeT * data) const
```

AST · строки 57–61

```
59 Объявляет — const int data_offset = entry_id * kNumComponents;
60 Возвращает VectorD<int64_t, 2>(data[data_offset], data[data_offset + 1])
```

<a id="sym-420783"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::ComputePredictedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 66 · prototype

```
bool draco::MeshPredictionSchemeTexCoordsPortablePredictor::ComputePredictedValue(CornerIndex corner_id,const DataTypeT * data,int data_id)
```

[Разбор связанной реализации](symbols-0421.md#sym-420789)

Комментарий исходника

```
Computes predicted UV coordinates on a given corner. The coordinates are
stored in |predicted_value_| member.
```

<a id="sym-420784"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::predicted_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 69 · function

```
const DataTypeT * draco::MeshPredictionSchemeTexCoordsPortablePredictor::predicted_value() const
```

AST · строки 69–69

```
69 Возвращает predicted_value_
```

<a id="sym-420785"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::orientation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 70 · function

```
bool draco::MeshPredictionSchemeTexCoordsPortablePredictor::orientation(int i) const
```

Возвращает результат индексирования orientations_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа orientations_.

AST · строки 70–70

```
70 Возвращает orientations_[i]
```

<a id="sym-420786"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::set_orientation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 71 · function

```
void draco::MeshPredictionSchemeTexCoordsPortablePredictor::set_orientation(int i,bool v)
```

AST · строки 71–71

```
71 Записывает в orientations_[i] значение v
```

<a id="sym-420787"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::num_orientations

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 72 · function

```
size_t draco::MeshPredictionSchemeTexCoordsPortablePredictor::num_orientations() const
```

Возвращает результат orientations_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает orientations_.size()
```

<a id="sym-420788"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::ResizeOrientations

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 73 · function

```
void draco::MeshPredictionSchemeTexCoordsPortablePredictor::ResizeOrientations(int num_orientations)
```

Передаёт управление orientations_.resize с аргументами num_orientations. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает orientations_.resize(num_orientations)
```

<a id="sym-420789"></a>

## draco::MeshPredictionSchemeTexCoordsPortablePredictor::ComputePredictedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/mesh_prediction_scheme_tex_coords_portable_predictor.h, строка 91 · function

```
bool draco::MeshPredictionSchemeTexCoordsPortablePredictor::ComputePredictedValue(CornerIndex corner_id,const DataTypeT * data,int data_id)
```

AST · строки 91–277

```
97 Объявляет — const CornerIndex next_corner_id = mesh_data_.corner_table()->Next(corner_id);
98 Объявляет — const CornerIndex prev_corner_id = mesh_data_.corner_table()->Previous(corner_id);
102 Объявляет — int next_data_id, prev_data_id;
104 Объявляет — int next_vert_id, prev_vert_id;
105 Записывает в next_vert_id значение mesh_data_.corner_table()->Vertex(next_corner_id).value()
106 Записывает в prev_vert_id значение mesh_data_.corner_table()->Vertex(prev_corner_id).value()
108 Записывает в next_data_id значение mesh_data_.vertex_to_data_map()->at(next_vert_id)
109 Записывает в prev_data_id значение mesh_data_.vertex_to_data_map()->at(prev_vert_id)
111 Операция — typedef VectorD<int64_t, 2> Vec2;
112 Операция — typedef VectorD<int64_t, 3> Vec3;
113 Операция — typedef VectorD<uint64_t, 2> Vec2u;
115 Если (prev_data_id < data_id && next_data_id < data_id)
117   Объявляет — const Vec2 n_uv = GetTexCoordForEntryId(next_data_id, data);
118   Объявляет — const Vec2 p_uv = GetTexCoordForEntryId(prev_data_id, data);
119   Если (p_uv == n_uv)
121     Записывает в predicted_value_[0] значение p_uv[0]
122     Записывает в predicted_value_[1] значение p_uv[1]
123     Возвращает true
127   Объявляет — const Vec3 tip_pos = GetPositionForEntryId(data_id);
128   Объявляет — const Vec3 next_pos = GetPositionForEntryId(next_data_id);
129   Объявляет — const Vec3 prev_pos = GetPositionForEntryId(prev_data_id);
145   Объявляет — const Vec3 pn = prev_pos - next_pos;
146   Объявляет — const uint64_t pn_norm2_squared = pn.SquaredNorm();
147   Если (pn_norm2_squared != 0)
152     Объявляет — const Vec3 cn = tip_pos - next_pos;
153     Объявляет — const int64_t cn_dot_pn = pn.Dot(cn);
155     Объявляет — const Vec2 pn_uv = p_uv - n_uv;
163     Объявляет — const int64_t n_uv_absmax_element = std::max(std::abs(n_uv[0]), std::abs(n_uv[1]));
165     Если (n_uv_absmax_element > std::numeric_limits<int64_t>::max() / pn_norm2_squared)
168       Возвращает false
170     Объявляет — const int64_t pn_uv_absmax_element = std::max(std::abs(pn_uv[0]), std::abs(pn_uv[1]));
172     Если (cn_dot_pn > std::numeric_limits<int64_t>::max() / pn_uv_absmax_element)
175       Возвращает false
177     Объявляет — const Vec2 x_uv = n_uv * pn_norm2_squared + (cn_dot_pn * pn_uv);
178     Объявляет — const int64_t pn_absmax_element = std::max(std::max(std::abs(pn[0]), std::abs(pn[1])), std::abs(pn[2]));
180     Если (cn_dot_pn > std::numeric_limits<int64_t>::max() / pn_absmax_element)
182       Возвращает false
186     Объявляет — const Vec3 x_pos = next_pos + (cn_dot_pn * pn) / pn_norm2_squared;
187     Объявляет — const uint64_t cx_norm2_squared = (tip_pos - x_pos).SquaredNorm();
203     Объявляет — Vec2 cx_uv(pn_uv[1], -pn_uv[0]);
205     Объявляет — const uint64_t norm_squared = IntSqrt(cx_norm2_squared * pn_norm2_squared);
208     Записывает в cx_uv значение cx_uv * norm_squared
212     Объявляет — Vec2 predicted_uv;
213     Если (is_encoder_t)
218       Объявляет — const Vec2 predicted_uv_0((x_uv + cx_uv) / pn_norm2_squared);
219       Объявляет — const Vec2 predicted_uv_1((x_uv - cx_uv) / pn_norm2_squared);
220       Объявляет — const Vec2 c_uv = GetTexCoordForEntryId(data_id, data);
221       Если ((c_uv - predicted_uv_0).SquaredNorm() < (c_uv - predicted_uv_1).SquaredNorm())
223         Записывает в predicted_uv значение predicted_uv_0
224         Вызывает orientations_.push_back(true)
225       Иначе
226         Записывает в predicted_uv значение predicted_uv_1
227         Вызывает orientations_.push_back(false)
229     Иначе
231       Если (orientations_.empty())
232         Возвращает false
234       Объявляет — const bool orientation = orientations_.back();
235       Вызывает orientations_.pop_back()
238       Если (orientation)
239         Записывает в predicted_uv значение Vec2(Vec2u(x_uv) + Vec2u(cx_uv)) / pn_norm2_squared
240       Иначе
241         Записывает в predicted_uv значение Vec2(Vec2u(x_uv) - Vec2u(cx_uv)) / pn_norm2_squared
244     Записывает в predicted_value_[0] значение static_cast<int>(predicted_uv[0])
245     Записывает в predicted_value_[1] значение static_cast<int>(predicted_uv[1])
246     Возвращает true
252 Объявляет — int data_offset = 0;
253 Если (prev_data_id < data_id)
255   Записывает в data_offset значение prev_data_id * kNumComponents
257 Если (next_data_id < data_id)
259   Записывает в data_offset значение next_data_id * kNumComponents
260 Иначе
263   Если (data_id > 0)
264     Записывает в data_offset значение (data_id - 1) * kNumComponents
265   Иначе
267     Цикл — for (int i = 0; i < kNumComponents; ++i)
268       Записывает в predicted_value_[i] значение 0
270     Возвращает true
273 Цикл — for (int i = 0; i < kNumComponents; ++i)
274   Записывает в predicted_value_[i] значение data[data_offset + i]
276 Возвращает true
```

<a id="sym-420790"></a>

## draco::PredictionSchemeDecoder::PredictionSchemeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 42 · function

```
draco::PredictionSchemeDecoder::PredictionSchemeDecoder(const PointAttribute * attribute)
```

AST · строки 42–43

```
43 Инициализирует — : PredictionSchemeDecoder(attribute, Transform())
43 Пустое тело функции.
```

<a id="sym-420791"></a>

## draco::PredictionSchemeDecoder::PredictionSchemeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 44 · function

```
draco::PredictionSchemeDecoder::PredictionSchemeDecoder(const PointAttribute * attribute,const Transform & transform)
```

AST · строки 44–46

```
46 Инициализирует — : attribute_(attribute), transform_(transform)
46 Пустое тело функции.
```

<a id="sym-420792"></a>

## draco::PredictionSchemeDecoder::DecodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 48 · function

```
bool draco::PredictionSchemeDecoder::DecodePredictionData(DecoderBuffer * buffer)
```

AST · строки 48–53

```
49 Если (!transform_.DecodeTransformData(buffer))
50   Возвращает false
52 Возвращает true
```

<a id="sym-420793"></a>

## draco::PredictionSchemeDecoder::GetAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 55 · function

```
const PointAttribute * draco::PredictionSchemeDecoder::GetAttribute() const
```

Возвращает результат attribute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает attribute()
```

<a id="sym-420794"></a>

## draco::PredictionSchemeDecoder::GetNumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 58 · function

```
int draco::PredictionSchemeDecoder::GetNumParentAttributes() const
```

AST · строки 58–58

```
58 Возвращает 0
```

<a id="sym-420795"></a>

## draco::PredictionSchemeDecoder::GetParentAttributeType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 61 · function

```
GeometryAttribute::Type draco::PredictionSchemeDecoder::GetParentAttributeType(int) const
```

AST · строки 61–63

```
62 Возвращает GeometryAttribute::INVALID
```

<a id="sym-420796"></a>

## draco::PredictionSchemeDecoder::SetParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 66 · function

```
bool draco::PredictionSchemeDecoder::SetParentAttribute(const PointAttribute *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–68

```
67 Возвращает false
```

<a id="sym-420797"></a>

## draco::PredictionSchemeDecoder::AreCorrectionsPositive

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 70 · function

```
bool draco::PredictionSchemeDecoder::AreCorrectionsPositive()
```

Возвращает результат transform_.AreCorrectionsPositive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–72

```
71 Возвращает transform_.AreCorrectionsPositive()
```

<a id="sym-420798"></a>

## draco::PredictionSchemeDecoder::GetTransformType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 74 · function

```
PredictionSchemeTransformType draco::PredictionSchemeDecoder::GetTransformType() const
```

Возвращает результат transform_.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает transform_.GetType()
```

<a id="sym-420799"></a>

## draco::PredictionSchemeDecoder::attribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 79 · function

```
const PointAttribute * draco::PredictionSchemeDecoder::attribute() const
```

AST · строки 79–79

```
79 Возвращает attribute_
```

<a id="sym-420800"></a>

## draco::PredictionSchemeDecoder::transform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 80 · function

```
const Transform & draco::PredictionSchemeDecoder::transform() const
```

Границы Ctags · строки 80–80

```
80 Возвращает transform_
```

<a id="sym-420801"></a>

## draco::PredictionSchemeDecoder::transform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder.h, строка 81 · function

```
Transform & draco::PredictionSchemeDecoder::transform()
```

Границы Ctags · строки 81–81

```
81 Возвращает transform_
```

<a id="sym-420802"></a>

## draco::MeshPredictionSchemeDecoderFactory::DispatchFunctor::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder_factory.h, строка 49 · function

```
std::unique_ptr<PredictionSchemeDecoder<DataTypeT,TransformT>> draco::MeshPredictionSchemeDecoderFactory::DispatchFunctor::operator ()(PredictionSchemeMethod method,const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data,uint16_t bitstream_version)
```

AST с фрагментами · строки 49–96

```
53 Если (method == MESH_PREDICTION_PARALLELOGRAM)
54   Возвращает std::unique_ptr<PredictionSchemeDecoder<DataTypeT, TransformT>>( new MeshPredictionSchemeParallelogramDecoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data))
59 Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
60   Объявляет — else if (method == MESH_PREDICTION_MULTI_PARALLELOGRAM)
61   Возвращает std::unique_ptr<PredictionSchemeDecoder<DataTypeT, TransformT>>( new MeshPredictionSchemeMultiParallelogramDecoder< DataTypeT, TransformT, MeshDataT>(attribute, transform, mesh_data))
67 Объявляет — else if (method == MESH_PREDICTION_CONSTRAINED_MULTI_PARALLELOGRAM)
68 Возвращает std::unique_ptr<PredictionSchemeDecoder<DataTypeT, TransformT>>( new MeshPredictionSchemeConstrainedMultiParallelogramDecoder< DataTypeT, TransformT, MeshDataT>(attribute, transform, mesh_data))
73 Ветка препроцессора — #ifdef DRACO_BACKWARDS_COMPATIBILITY_SUPPORTED
74   Объявляет — else if (method == MESH_PREDICTION_TEX_COORDS_DEPRECATED)
75   Возвращает std::unique_ptr<PredictionSchemeDecoder<DataTypeT, TransformT>>( new MeshPredictionSchemeTexCoordsDecoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data, bitstream_version))
81 Объявляет — else if (method == MESH_PREDICTION_TEX_COORDS_PORTABLE)
82 Возвращает std::unique_ptr<PredictionSchemeDecoder<DataTypeT, TransformT>>( new MeshPredictionSchemeTexCoordsPortableDecoder< DataTypeT, TransformT, MeshDataT>(attribute, transform, mesh_data))
87 Ветка препроцессора — #ifdef DRACO_NORMAL_ENCODING_SUPPORTED
88   Объявляет — else if (method == MESH_PREDICTION_GEOMETRIC_NORMAL)
89   Возвращает std::unique_ptr<PredictionSchemeDecoder<DataTypeT, TransformT>>( new MeshPredictionSchemeGeometricNormalDecoder< DataTypeT, TransformT, MeshDataT>(attribute, transform, mesh_data))
95 Возвращает nullptr
```

<a id="sym-420803"></a>

## draco::MeshPredictionSchemeDecoderFactory::DispatchFunctor::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder_factory.h, строка 107 · function

```
std::unique_ptr<PredictionSchemeDecoder<DataTypeT,TransformT>> draco::MeshPredictionSchemeDecoderFactory::DispatchFunctor::operator ()(PredictionSchemeMethod method,const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data,uint16_t bitstream_version)
```

AST · строки 107–118

```
111 Если (method == MESH_PREDICTION_GEOMETRIC_NORMAL)
112   Возвращает std::unique_ptr<PredictionSchemeDecoder<DataTypeT, TransformT>>( new MeshPredictionSchemeGeometricNormalDecoder< DataTypeT, TransformT, MeshDataT>(attribute, transform, mesh_data))
117 Возвращает nullptr
```

<a id="sym-420804"></a>

## draco::MeshPredictionSchemeDecoderFactory::DispatchFunctor::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder_factory.h, строка 123 · function

```
std::unique_ptr<PredictionSchemeDecoder<DataTypeT,TransformT>> draco::MeshPredictionSchemeDecoderFactory::DispatchFunctor::operator ()(PredictionSchemeMethod method,const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data,uint16_t bitstream_version)
```

AST · строки 123–134

```
127 Если (method == MESH_PREDICTION_GEOMETRIC_NORMAL)
128   Возвращает std::unique_ptr<PredictionSchemeDecoder<DataTypeT, TransformT>>( new MeshPredictionSchemeGeometricNormalDecoder< DataTypeT, TransformT, MeshDataT>(attribute, transform, mesh_data))
133 Возвращает nullptr
```

<a id="sym-420805"></a>

## draco::MeshPredictionSchemeDecoderFactory::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder_factory.h, строка 139 · function

```
std::unique_ptr<PredictionSchemeDecoder<DataTypeT,TransformT>> draco::MeshPredictionSchemeDecoderFactory::operator ()(PredictionSchemeMethod method,const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data,uint16_t bitstream_version)
```

AST · строки 139–145

```
143 Возвращает DispatchFunctor<TransformT, MeshDataT, TransformT::GetType()>()( method, attribute, transform, mesh_data, bitstream_version)
```

<a id="sym-420806"></a>

## draco::CreatePredictionSchemeForDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder_factory.h, строка 153 · function

```
std::unique_ptr<PredictionSchemeDecoder<DataTypeT,TransformT>> draco::CreatePredictionSchemeForDecoder(PredictionSchemeMethod method,int att_id,const PointCloudDecoder * decoder,const TransformT & transform)
```

AST · строки 153–181

```
156 Если (method == PREDICTION_NONE)
157   Возвращает nullptr
159 Объявляет — const PointAttribute *const att = decoder->point_cloud()->attribute(att_id);
160 Если (decoder->GetGeometryType() == TRIANGULAR_MESH)
166   Объявляет — const MeshDecoder *const mesh_decoder = static_cast<const MeshDecoder *>(decoder);
169   Объявляет — auto ret = CreateMeshPredictionScheme< MeshDecoder, PredictionSchemeDecoder<DataTypeT, TransformT>, MeshPredictionSchemeDecoderFactory<DataTypeT>>( mesh_decoder, method, att_id, transform, decoder->bitstream_version());
173   Если (ret)
174     Возвращает ret
179 Возвращает std::unique_ptr<PredictionSchemeDecoder<DataTypeT, TransformT>>( new PredictionSchemeDeltaDecoder<DataTypeT, TransformT>(att, transform))
```

<a id="sym-420807"></a>

## draco::CreatePredictionSchemeForDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder_factory.h, строка 186 · function

```
std::unique_ptr<PredictionSchemeDecoder<DataTypeT,TransformT>> draco::CreatePredictionSchemeForDecoder(PredictionSchemeMethod method,int att_id,const PointCloudDecoder * decoder)
```

AST · строки 186–190

```
188 Возвращает CreatePredictionSchemeForDecoder<DataTypeT, TransformT>( method, att_id, decoder, TransformT())
```

<a id="sym-420808"></a>

## draco::PredictionSchemeDecoderInterface::DecodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder_interface.h, строка 31 · prototype

```
bool draco::PredictionSchemeDecoderInterface::DecodePredictionData(DecoderBuffer * buffer)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420809"></a>

## draco::PredictionSchemeTypedDecoderInterface::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoder_interface.h, строка 46 · prototype

```
bool draco::PredictionSchemeTypedDecoderInterface::ComputeOriginalValues(const CorrTypeT * in_corr,DataTypeT * out_data,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420810"></a>

## draco::PredictionSchemeDecodingTransform::PredictionSchemeDecodingTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoding_transform.h, строка 33 · function

```
draco::PredictionSchemeDecodingTransform::PredictionSchemeDecodingTransform()
```

AST · строки 33–33

```
33 Инициализирует — : num_components_(0)
33 Пустое тело функции.
```

<a id="sym-420811"></a>

## draco::PredictionSchemeDecodingTransform::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoding_transform.h, строка 35 · function

```
void draco::PredictionSchemeDecodingTransform::Init(int num_components)
```

Выполняет присваивание num_components_ из num_components. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в num_components_ значение num_components
```

<a id="sym-420812"></a>

## draco::PredictionSchemeDecodingTransform::ComputeOriginalValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoding_transform.h, строка 39 · function

```
void draco::PredictionSchemeDecodingTransform::ComputeOriginalValue(const DataTypeT * predicted_vals,const CorrTypeT * corr_vals,DataTypeT * out_original_vals) const
```

AST · строки 39–48

```
42 Операция — static_assert(std::is_same<DataTypeT, CorrTypeT>::value, "For the default prediction transform, correction and input " "data must be of the same type.");
45 Цикл — for (int i = 0; i < num_components_; ++i)
46   Записывает в out_original_vals[i] значение predicted_vals[i] + corr_vals[i]
```

<a id="sym-420813"></a>

## draco::PredictionSchemeDecodingTransform::DecodeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoding_transform.h, строка 51 · function

```
bool draco::PredictionSchemeDecodingTransform::DecodeTransformData(DecoderBuffer *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-420814"></a>

## draco::PredictionSchemeDecodingTransform::AreCorrectionsPositive

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoding_transform.h, строка 54 · function

```
bool draco::PredictionSchemeDecodingTransform::AreCorrectionsPositive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-420815"></a>

## draco::PredictionSchemeDecodingTransform::num_components

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_decoding_transform.h, строка 57 · function

```
int draco::PredictionSchemeDecodingTransform::num_components() const
```

AST · строки 57–57

```
57 Возвращает num_components_
```

<a id="sym-420816"></a>

## draco::PredictionSchemeDeltaDecoder::PredictionSchemeDeltaDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_decoder.h, строка 31 · function

```
draco::PredictionSchemeDeltaDecoder::PredictionSchemeDeltaDecoder(const PointAttribute * attribute)
```

AST · строки 31–32

```
32 Инициализирует — : PredictionSchemeDecoder<DataTypeT, TransformT>(attribute)
32 Пустое тело функции.
```

<a id="sym-420817"></a>

## draco::PredictionSchemeDeltaDecoder::PredictionSchemeDeltaDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_decoder.h, строка 33 · function

```
draco::PredictionSchemeDeltaDecoder::PredictionSchemeDeltaDecoder(const PointAttribute * attribute,const TransformT & transform)
```

AST · строки 33–35

```
35 Инициализирует — : PredictionSchemeDecoder<DataTypeT, TransformT>(attribute, transform)
35 Пустое тело функции.
```

<a id="sym-420818"></a>

## draco::PredictionSchemeDeltaDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_decoder.h, строка 37 · prototype

```
bool draco::PredictionSchemeDeltaDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420821)

<a id="sym-420819"></a>

## draco::PredictionSchemeDeltaDecoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_decoder.h, строка 40 · function

```
PredictionSchemeMethod draco::PredictionSchemeDeltaDecoder::GetPredictionMethod() const
```

AST · строки 40–42

```
41 Возвращает PREDICTION_DIFFERENCE
```

<a id="sym-420820"></a>

## draco::PredictionSchemeDeltaDecoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_decoder.h, строка 43 · function

```
bool draco::PredictionSchemeDeltaDecoder::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-420821"></a>

## draco::PredictionSchemeDeltaDecoder::ComputeOriginalValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_decoder.h, строка 47 · function

```
bool draco::PredictionSchemeDeltaDecoder::ComputeOriginalValues(const CorrType * in_corr,DataTypeT * out_data,int size,int num_components,const PointIndex *)
```

AST · строки 47–61

```
50 Вызывает this->transform().Init(num_components)
52 Объявляет — std::unique_ptr<DataTypeT[]> zero_vals(new DataTypeT[num_components]());
53 Вызывает this->transform().ComputeOriginalValue(zero_vals.get(), in_corr, out_data)
56 Цикл — for (int i = num_components; i < size; i += num_components)
57   Вызывает this->transform().ComputeOriginalValue(out_data + i - num_components, in_corr + i, out_data + i)
60 Возвращает true
```

<a id="sym-420822"></a>

## draco::PredictionSchemeDeltaEncoder::PredictionSchemeDeltaEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_encoder.h, строка 33 · function

```
draco::PredictionSchemeDeltaEncoder::PredictionSchemeDeltaEncoder(const PointAttribute * attribute)
```

AST · строки 33–34

```
34 Инициализирует — : PredictionSchemeEncoder<DataTypeT, TransformT>(attribute)
34 Пустое тело функции.
```

<a id="sym-420823"></a>

## draco::PredictionSchemeDeltaEncoder::PredictionSchemeDeltaEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_encoder.h, строка 35 · function

```
draco::PredictionSchemeDeltaEncoder::PredictionSchemeDeltaEncoder(const PointAttribute * attribute,const TransformT & transform)
```

AST · строки 35–37

```
37 Инициализирует — : PredictionSchemeEncoder<DataTypeT, TransformT>(attribute, transform)
37 Пустое тело функции.
```

<a id="sym-420824"></a>

## draco::PredictionSchemeDeltaEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_encoder.h, строка 39 · prototype

```
bool draco::PredictionSchemeDeltaEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

[Разбор связанной реализации](symbols-0421.md#sym-420827)

<a id="sym-420825"></a>

## draco::PredictionSchemeDeltaEncoder::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_encoder.h, строка 42 · function

```
PredictionSchemeMethod draco::PredictionSchemeDeltaEncoder::GetPredictionMethod() const
```

AST · строки 42–44

```
43 Возвращает PREDICTION_DIFFERENCE
```

<a id="sym-420826"></a>

## draco::PredictionSchemeDeltaEncoder::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_encoder.h, строка 45 · function

```
bool draco::PredictionSchemeDeltaEncoder::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-420827"></a>

## draco::PredictionSchemeDeltaEncoder::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_delta_encoder.h, строка 50 · function

```
bool draco::PredictionSchemeDeltaEncoder::ComputeCorrectionValues(const DataTypeT * in_data,CorrType * out_corr,int size,int num_components,const PointIndex *)
```

AST · строки 50–65

```
55 Вызывает this->transform().Init(in_data, size, num_components)
57 Цикл — for (int i = size - num_components; i > 0; i -= num_components)
58   Вызывает this->transform().ComputeCorrection( in_data + i, in_data + i - num_components, out_corr + i)
62 Объявляет — std::unique_ptr<DataTypeT[]> zero_vals(new DataTypeT[num_components]());
63 Вызывает this->transform().ComputeCorrection(in_data, zero_vals.get(), out_corr)
64 Возвращает true
```

<a id="sym-420828"></a>

## draco::PredictionSchemeEncoder::PredictionSchemeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 42 · function

```
draco::PredictionSchemeEncoder::PredictionSchemeEncoder(const PointAttribute * attribute)
```

AST · строки 42–43

```
43 Инициализирует — : PredictionSchemeEncoder(attribute, Transform())
43 Пустое тело функции.
```

<a id="sym-420829"></a>

## draco::PredictionSchemeEncoder::PredictionSchemeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 44 · function

```
draco::PredictionSchemeEncoder::PredictionSchemeEncoder(const PointAttribute * attribute,const Transform & transform)
```

AST · строки 44–46

```
46 Инициализирует — : attribute_(attribute), transform_(transform)
46 Пустое тело функции.
```

<a id="sym-420830"></a>

## draco::PredictionSchemeEncoder::EncodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 48 · function

```
bool draco::PredictionSchemeEncoder::EncodePredictionData(EncoderBuffer * buffer)
```

AST · строки 48–53

```
49 Если (!transform_.EncodeTransformData(buffer))
50   Возвращает false
52 Возвращает true
```

<a id="sym-420831"></a>

## draco::PredictionSchemeEncoder::GetAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 55 · function

```
const PointAttribute * draco::PredictionSchemeEncoder::GetAttribute() const
```

Возвращает результат attribute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает attribute()
```

<a id="sym-420832"></a>

## draco::PredictionSchemeEncoder::GetNumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 58 · function

```
int draco::PredictionSchemeEncoder::GetNumParentAttributes() const
```

AST · строки 58–58

```
58 Возвращает 0
```

<a id="sym-420833"></a>

## draco::PredictionSchemeEncoder::GetParentAttributeType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 61 · function

```
GeometryAttribute::Type draco::PredictionSchemeEncoder::GetParentAttributeType(int) const
```

AST · строки 61–63

```
62 Возвращает GeometryAttribute::INVALID
```

<a id="sym-420834"></a>

## draco::PredictionSchemeEncoder::SetParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 66 · function

```
bool draco::PredictionSchemeEncoder::SetParentAttribute(const PointAttribute *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–68

```
67 Возвращает false
```

<a id="sym-420835"></a>

## draco::PredictionSchemeEncoder::AreCorrectionsPositive

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 70 · function

```
bool draco::PredictionSchemeEncoder::AreCorrectionsPositive()
```

Возвращает результат transform_.AreCorrectionsPositive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–72

```
71 Возвращает transform_.AreCorrectionsPositive()
```

<a id="sym-420836"></a>

## draco::PredictionSchemeEncoder::GetTransformType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 74 · function

```
PredictionSchemeTransformType draco::PredictionSchemeEncoder::GetTransformType() const
```

Возвращает результат transform_.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает transform_.GetType()
```

<a id="sym-420837"></a>

## draco::PredictionSchemeEncoder::attribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 79 · function

```
const PointAttribute * draco::PredictionSchemeEncoder::attribute() const
```

AST · строки 79–79

```
79 Возвращает attribute_
```

<a id="sym-420838"></a>

## draco::PredictionSchemeEncoder::transform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 80 · function

```
const Transform & draco::PredictionSchemeEncoder::transform() const
```

Границы Ctags · строки 80–80

```
80 Возвращает transform_
```

<a id="sym-420839"></a>

## draco::PredictionSchemeEncoder::transform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder.h, строка 81 · function

```
Transform & draco::PredictionSchemeEncoder::transform()
```

Границы Ctags · строки 81–81

```
81 Возвращает transform_
```

<a id="sym-420840"></a>

## draco::SelectPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder_factory.h, строка 38 · prototype

```
PredictionSchemeMethod draco::SelectPredictionMethod(int att_id,const PointCloudEncoder * encoder)
```

Комментарий исходника

```
Selects a prediction method based on the input geometry type and based on the
encoder options.
```

<a id="sym-420841"></a>

## draco::SelectPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder_factory.h, строка 41 · prototype

```
PredictionSchemeMethod draco::SelectPredictionMethod(int att_id,const EncoderOptions & options,const PointCloudEncoder * encoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-420842"></a>

## draco::MeshPredictionSchemeEncoderFactory::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder_factory.h, строка 49 · function

```
std::unique_ptr<PredictionSchemeEncoder<DataTypeT,TransformT>> draco::MeshPredictionSchemeEncoderFactory::operator ()(PredictionSchemeMethod method,const PointAttribute * attribute,const TransformT & transform,const MeshDataT & mesh_data,uint16_t bitstream_version)
```

AST с фрагментами · строки 49–78

```
53 Если (method == MESH_PREDICTION_PARALLELOGRAM)
54   Возвращает std::unique_ptr<PredictionSchemeEncoder<DataTypeT, TransformT>>( new MeshPredictionSchemeParallelogramEncoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data))
58 Иначе
58   Если (method == MESH_PREDICTION_CONSTRAINED_MULTI_PARALLELOGRAM)
59     Возвращает std::unique_ptr<PredictionSchemeEncoder<DataTypeT, TransformT>>( new MeshPredictionSchemeConstrainedMultiParallelogramEncoder< DataTypeT, TransformT, MeshDataT>(attribute, transform, mesh_data))
63   Иначе
63     Если (method == MESH_PREDICTION_TEX_COORDS_PORTABLE)
64       Возвращает std::unique_ptr<PredictionSchemeEncoder<DataTypeT, TransformT>>( new MeshPredictionSchemeTexCoordsPortableEncoder< DataTypeT, TransformT, MeshDataT>(attribute, transform, mesh_data))
69 Ветка препроцессора — #ifdef DRACO_NORMAL_ENCODING_SUPPORTED
70   Объявляет — else if (method == MESH_PREDICTION_GEOMETRIC_NORMAL)
71   Возвращает std::unique_ptr<PredictionSchemeEncoder<DataTypeT, TransformT>>( new MeshPredictionSchemeGeometricNormalEncoder<DataTypeT, TransformT, MeshDataT>( attribute, transform, mesh_data))
77 Возвращает nullptr
```

<a id="sym-420843"></a>

## draco::CreatePredictionSchemeForEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder_factory.h, строка 86 · function

```
std::unique_ptr<PredictionSchemeEncoder<DataTypeT,TransformT>> draco::CreatePredictionSchemeForEncoder(PredictionSchemeMethod method,int att_id,const PointCloudEncoder * encoder,const TransformT & transform)
```

AST · строки 86–117

```
89 Объявляет — const PointAttribute *const att = encoder->point_cloud()->attribute(att_id);
90 Если (method == PREDICTION_UNDEFINED)
91   Записывает в method значение SelectPredictionMethod(att_id, encoder)
93 Если (method == PREDICTION_NONE)
94   Возвращает nullptr
96 Если (encoder->GetGeometryType() == TRIANGULAR_MESH)
102   Объявляет — const MeshEncoder *const mesh_encoder = static_cast<const MeshEncoder *>(encoder);
104   Объявляет — const uint16_t bitstream_version = kDracoMeshBitstreamVersion;
105   Объявляет — auto ret = CreateMeshPredictionScheme< MeshEncoder, PredictionSchemeEncoder<DataTypeT, TransformT>, MeshPredictionSchemeEncoderFactory<DataTypeT>>( mesh_encoder, method, att_id, transform, bitstream_version);
109   Если (ret)
110     Возвращает ret
115 Возвращает std::unique_ptr<PredictionSchemeEncoder<DataTypeT, TransformT>>( new PredictionSchemeDeltaEncoder<DataTypeT, TransformT>(att, transform))
```

<a id="sym-420844"></a>

## draco::CreatePredictionSchemeForEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder_factory.h, строка 122 · function

```
std::unique_ptr<PredictionSchemeEncoder<DataTypeT,TransformT>> draco::CreatePredictionSchemeForEncoder(PredictionSchemeMethod method,int att_id,const PointCloudEncoder * encoder)
```

AST · строки 122–126

```
124 Возвращает CreatePredictionSchemeForEncoder<DataTypeT, TransformT>( method, att_id, encoder, TransformT())
```

<a id="sym-420845"></a>

## draco::GetPredictionMethodFromOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder_factory.h, строка 129 · prototype

```
PredictionSchemeMethod draco::GetPredictionMethodFromOptions(int att_id,const EncoderOptions & options)
```

Комментарий исходника

```
Returns the preferred prediction scheme based on the encoder options.
```

<a id="sym-420846"></a>

## draco::PredictionSchemeEncoderInterface::EncodePredictionData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder_interface.h, строка 31 · prototype

```
bool draco::PredictionSchemeEncoderInterface::EncodePredictionData(EncoderBuffer * buffer)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420847"></a>

## draco::PredictionSchemeTypedEncoderInterface::ComputeCorrectionValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoder_interface.h, строка 48 · prototype

```
bool draco::PredictionSchemeTypedEncoderInterface::ComputeCorrectionValues(const DataTypeT * in_data,CorrTypeT * out_corr,int size,int num_components,const PointIndex * entry_to_point_id_map)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420848"></a>

## draco::PredictionSchemeEncodingTransform::PredictionSchemeEncodingTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoding_transform.h, строка 32 · function

```
draco::PredictionSchemeEncodingTransform::PredictionSchemeEncodingTransform()
```

AST · строки 32–32

```
32 Инициализирует — : num_components_(0)
32 Пустое тело функции.
```

<a id="sym-420849"></a>

## draco::PredictionSchemeEncodingTransform::GetType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoding_transform.h, строка 34 · function

```
PredictionSchemeTransformType draco::PredictionSchemeEncodingTransform::GetType() const
```

AST · строки 34–36

```
35 Возвращает PREDICTION_TRANSFORM_DELTA
```

<a id="sym-420850"></a>

## draco::PredictionSchemeEncodingTransform::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoding_transform.h, строка 41 · function

```
void draco::PredictionSchemeEncodingTransform::Init(const DataTypeT *,int,int num_components)
```

Выполняет присваивание num_components_ из num_components. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в num_components_ значение num_components
```

<a id="sym-420851"></a>

## draco::PredictionSchemeEncodingTransform::ComputeCorrection

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoding_transform.h, строка 51 · function

```
void draco::PredictionSchemeEncodingTransform::ComputeCorrection(const DataTypeT * original_vals,const DataTypeT * predicted_vals,CorrTypeT * out_corr_vals)
```

AST · строки 51–60

```
54 Операция — static_assert(std::is_same<DataTypeT, CorrTypeT>::value, "For the default prediction transform, correction and input " "data must be of the same type.");
57 Цикл — for (int i = 0; i < num_components_; ++i)
58   Записывает в out_corr_vals[i] значение original_vals[i] - predicted_vals[i]
```

<a id="sym-420852"></a>

## draco::PredictionSchemeEncodingTransform::EncodeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoding_transform.h, строка 63 · function

```
bool draco::PredictionSchemeEncodingTransform::EncodeTransformData(EncoderBuffer *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-420853"></a>

## draco::PredictionSchemeEncodingTransform::AreCorrectionsPositive

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoding_transform.h, строка 66 · function

```
bool draco::PredictionSchemeEncodingTransform::AreCorrectionsPositive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-420854"></a>

## draco::PredictionSchemeEncodingTransform::num_components

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_encoding_transform.h, строка 69 · function

```
int draco::PredictionSchemeEncodingTransform::num_components() const
```

AST · строки 69–69

```
69 Возвращает num_components_
```

<a id="sym-420855"></a>

## draco::CreateMeshPredictionScheme

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_factory.h, строка 34 · function

```
std::unique_ptr<PredictionSchemeT> draco::CreateMeshPredictionScheme(const EncodingDataSourceT * source,PredictionSchemeMethod method,int att_id,const typename PredictionSchemeT::Transform & transform,uint16_t bitstream_version)
```

AST · строки 34–81

```
38 Объявляет — const PointAttribute *const att = source->point_cloud()->attribute(att_id);
39 Если (source->GetGeometryType() == TRIANGULAR_MESH && (method == MESH_PREDICTION_PARALLELOGRAM || method == MESH_PREDICTION_MULTI_PARALLELOGRAM || method == MESH_PREDICTION_CONSTRAINED_MULTI_PARALLELOGRAM || method == MESH_PREDICTION_TEX_COORDS_PORTABLE || method == MESH_PREDICTION_GEOMETRIC_NORMAL || method == MESH_PREDICTION_TEX_COORDS_DEPRECATED))
46   Объявляет — const CornerTable *const ct = source->GetCornerTable();
47   Объявляет — const MeshAttributeIndicesEncodingData *const encoding_data = source->GetAttributeEncodingData(att_id);
49   Если (ct == nullptr || encoding_data == nullptr)
51     Возвращает nullptr
54   Объявляет — const MeshAttributeCornerTable *const att_ct = source->GetAttributeCornerTable(att_id);
56   Если (att_ct != nullptr)
57     Операция — typedef MeshPredictionSchemeData<MeshAttributeCornerTable> MeshData;
58     Объявляет — MeshData md;
59     Вызывает md.Set(source->mesh(), att_ct, &encoding_data->encoded_attribute_value_index_to_corner_map, &encoding_data->vertex_to_encoded_attribute_value_index_map)
62     Объявляет — MeshPredictionSchemeFactoryT factory;
63     Объявляет — auto ret = factory(method, att, transform, md, bitstream_version);
64     Если (ret)
65       Возвращает ret
67   Иначе
68     Операция — typedef MeshPredictionSchemeData<CornerTable> MeshData;
69     Объявляет — MeshData md;
70     Вызывает md.Set(source->mesh(), ct, &encoding_data->encoded_attribute_value_index_to_corner_map, &encoding_data->vertex_to_encoded_attribute_value_index_map)
73     Объявляет — MeshPredictionSchemeFactoryT factory;
74     Объявляет — auto ret = factory(method, att, transform, md, bitstream_version);
75     Если (ret)
76       Возвращает ret
80 Возвращает nullptr
```

<a id="sym-420856"></a>

## draco::PredictionSchemeInterface::~PredictionSchemeInterface

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_interface.h, строка 29 · prototype

```
draco::PredictionSchemeInterface::~PredictionSchemeInterface()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420857"></a>

## draco::PredictionSchemeInterface::GetPredictionMethod

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_interface.h, строка 30 · prototype

```
PredictionSchemeMethod draco::PredictionSchemeInterface::GetPredictionMethod() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420858"></a>

## draco::PredictionSchemeInterface::GetAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_interface.h, строка 33 · prototype

```
const PointAttribute * draco::PredictionSchemeInterface::GetAttribute() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420859"></a>

## draco::PredictionSchemeInterface::IsInitialized

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_interface.h, строка 37 · prototype

```
bool draco::PredictionSchemeInterface::IsInitialized() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420860"></a>

## draco::PredictionSchemeInterface::GetNumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_interface.h, строка 40 · prototype

```
int draco::PredictionSchemeInterface::GetNumParentAttributes() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420861"></a>

## draco::PredictionSchemeInterface::GetParentAttributeType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_interface.h, строка 43 · prototype

```
GeometryAttribute::Type draco::PredictionSchemeInterface::GetParentAttributeType(int i) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420862"></a>

## draco::PredictionSchemeInterface::SetParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_interface.h, строка 48 · prototype

```
bool draco::PredictionSchemeInterface::SetParentAttribute(const PointAttribute * att)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420863"></a>

## draco::PredictionSchemeInterface::AreCorrectionsPositive

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_interface.h, строка 52 · prototype

```
bool draco::PredictionSchemeInterface::AreCorrectionsPositive()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420864"></a>

## draco::PredictionSchemeInterface::GetTransformType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_interface.h, строка 55 · prototype

```
PredictionSchemeTransformType draco::PredictionSchemeInterface::GetTransformType() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-420865"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_decoding_transform.h, строка 41 · function

```
draco::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-420866"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_decoding_transform.h, строка 44 · function

```
void draco::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform::Init(int num_components)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-420867"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform::DecodeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_decoding_transform.h, строка 46 · function

```
bool draco::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform::DecodeTransformData(DecoderBuffer * buffer)
```

AST · строки 46–66

```
47 Объявляет — DataTypeT max_quantized_value, center_value;
48 Если (!buffer->Decode(&max_quantized_value))
49   Возвращает false
51 Если (!buffer->Decode(&center_value))
52   Возвращает false
54 Операция — (void)center_value
55 Если (!this->set_max_quantized_value(max_quantized_value))
56   Возвращает false
59 Если (this->quantization_bits() < 2)
60   Возвращает false
62 Если (this->quantization_bits() > 30)
63   Возвращает false
65 Возвращает true
```

<a id="sym-420868"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform::ComputeOriginalValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_decoding_transform.h, строка 68 · function

```
void draco::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform::ComputeOriginalValue(const DataType * pred_vals,const CorrType * corr_vals,DataType * out_orig_vals) const
```

AST · строки 68–87

```
71 Вызывает DRACO_DCHECK_LE(pred_vals[0], 2 * this->center_value())
72 Вызывает DRACO_DCHECK_LE(pred_vals[1], 2 * this->center_value())
73 Вызывает DRACO_DCHECK_LE(corr_vals[0], 2 * this->center_value())
74 Вызывает DRACO_DCHECK_LE(corr_vals[1], 2 * this->center_value())
76 Вызывает DRACO_DCHECK_LE(0, pred_vals[0])
77 Вызывает DRACO_DCHECK_LE(0, pred_vals[1])
78 Вызывает DRACO_DCHECK_LE(0, corr_vals[0])
79 Вызывает DRACO_DCHECK_LE(0, corr_vals[1])
81 Объявляет — const Point2 pred = Point2(pred_vals[0], pred_vals[1]);
82 Объявляет — const Point2 corr = Point2(corr_vals[0], corr_vals[1]);
83 Объявляет — const Point2 orig = ComputeOriginalValue(pred, corr);
85 Записывает в out_orig_vals[0] значение orig[0]
86 Записывает в out_orig_vals[1] значение orig[1]
```

<a id="sym-420869"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform::ComputeOriginalValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_decoding_transform.h, строка 90 · function

```
Point2 draco::PredictionSchemeNormalOctahedronCanonicalizedDecodingTransform::ComputeOriginalValue(Point2 pred,Point2 corr) const
```

AST · строки 90–113

```
91 Объявляет — const Point2 t(this->center_value(), this->center_value());
92 Записывает в pred значение pred - t
93 Объявляет — const bool pred_is_in_diamond = this->IsInDiamond(pred[0], pred[1]);
94 Если (!pred_is_in_diamond)
95   Вызывает this->InvertDiamond(&pred[0], &pred[1])
97 Объявляет — const bool pred_is_in_bottom_left = this->IsInBottomLeft(pred);
98 Объявляет — const int32_t rotation_count = this->GetRotationCount(pred);
99 Если (!pred_is_in_bottom_left)
100   Записывает в pred значение this->RotatePoint(pred, rotation_count)
102 Объявляет — Point2 orig(this->ModMax(AddAsUnsigned(pred[0], corr[0])), this->ModMax(AddAsUnsigned(pred[1], corr[1])));
104 Если (!pred_is_in_bottom_left)
105   Объявляет — const int32_t reverse_rotation_count = (4 - rotation_count) % 4;
106   Записывает в orig значение this->RotatePoint(orig, reverse_rotation_count)
108 Если (!pred_is_in_diamond)
109   Вызывает this->InvertDiamond(&orig[0], &orig[1])
111 Записывает в orig значение orig + t
112 Возвращает orig
```

<a id="sym-420870"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_encoding_transform.h, строка 60 · function

```
draco::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform(DataType max_quantized_value)
```

AST · строки 60–62

```
62 Инициализирует — : Base(max_quantized_value)
62 Пустое тело функции.
```

<a id="sym-420871"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_encoding_transform.h, строка 65 · function

```
void draco::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform::Init(const DataTypeT * orig_data,int size,int num_components)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-420872"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform::EncodeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_encoding_transform.h, строка 67 · function

```
bool draco::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform::EncodeTransformData(EncoderBuffer * buffer)
```

AST · строки 67–71

```
68 Вызывает buffer->Encode(this->max_quantized_value())
69 Вызывает buffer->Encode(this->center_value())
70 Возвращает true
```

<a id="sym-420873"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform::ComputeCorrection

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_encoding_transform.h, строка 73 · function

```
void draco::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform::ComputeCorrection(const DataType * orig_vals,const DataType * pred_vals,CorrType * out_corr_vals) const
```

AST · строки 73–91

```
76 Вызывает DRACO_DCHECK_LE(pred_vals[0], this->center_value() * 2)
77 Вызывает DRACO_DCHECK_LE(pred_vals[1], this->center_value() * 2)
78 Вызывает DRACO_DCHECK_LE(orig_vals[0], this->center_value() * 2)
79 Вызывает DRACO_DCHECK_LE(orig_vals[1], this->center_value() * 2)
80 Вызывает DRACO_DCHECK_LE(0, pred_vals[0])
81 Вызывает DRACO_DCHECK_LE(0, pred_vals[1])
82 Вызывает DRACO_DCHECK_LE(0, orig_vals[0])
83 Вызывает DRACO_DCHECK_LE(0, orig_vals[1])
85 Объявляет — const Point2 orig = Point2(orig_vals[0], orig_vals[1]);
86 Объявляет — const Point2 pred = Point2(pred_vals[0], pred_vals[1]);
87 Объявляет — const Point2 corr = ComputeCorrection(orig, pred);
89 Записывает в out_corr_vals[0] значение corr[0]
90 Записывает в out_corr_vals[1] значение corr[1]
```

<a id="sym-420874"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform::ComputeCorrection

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_encoding_transform.h, строка 94 · function

```
Point2 draco::PredictionSchemeNormalOctahedronCanonicalizedEncodingTransform::ComputeCorrection(Point2 orig,Point2 pred) const
```

AST · строки 94–111

```
95 Объявляет — const Point2 t(this->center_value(), this->center_value());
96 Записывает в orig значение orig - t
97 Записывает в pred значение pred - t
98 Если (!this->IsInDiamond(pred[0], pred[1]))
99   Вызывает this->InvertDiamond(&orig[0], &orig[1])
100   Вызывает this->InvertDiamond(&pred[0], &pred[1])
102 Если (!this->IsInBottomLeft(pred))
103   Объявляет — const int32_t rotation_count = this->GetRotationCount(pred);
104   Записывает в orig значение this->RotatePoint(orig, rotation_count)
105   Записывает в pred значение this->RotatePoint(pred, rotation_count)
107 Объявляет — Point2 corr = orig - pred;
108 Записывает в corr[0] значение this->MakePositive(corr[0])
109 Записывает в corr[1] значение this->MakePositive(corr[1])
110 Возвращает corr
```

<a id="sym-420875"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::PredictionSchemeNormalOctahedronCanonicalizedTransformBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_transform_base.h, строка 40 · function

```
draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::PredictionSchemeNormalOctahedronCanonicalizedTransformBase()
```

AST · строки 40–40

```
40 Инициализирует — : Base()
40 Пустое тело функции.
```

<a id="sym-420876"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::PredictionSchemeNormalOctahedronCanonicalizedTransformBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_transform_base.h, строка 42 · function

```
draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::PredictionSchemeNormalOctahedronCanonicalizedTransformBase(DataType mod_value)
```

AST · строки 42–44

```
44 Инициализирует — : Base(mod_value)
44 Пустое тело функции.
```

<a id="sym-420877"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::GetType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_transform_base.h, строка 46 · function

```
PredictionSchemeTransformType draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::GetType()
```

AST · строки 46–48

```
47 Возвращает PREDICTION_TRANSFORM_NORMAL_OCTAHEDRON_CANONICALIZED
```

<a id="sym-420878"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::GetRotationCount

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_transform_base.h, строка 50 · function

```
int32_t draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::GetRotationCount(Point2 pred) const
```

AST · строки 50–77

```
51 Объявляет — const DataType sign_x = pred[0];
52 Объявляет — const DataType sign_y = pred[1];
54 Объявляет — int32_t rotation_count = 0;
55 Если (sign_x == 0)
56   Если (sign_y == 0)
57     Записывает в rotation_count значение 0
58   Иначе
58     Если (sign_y > 0)
59       Записывает в rotation_count значение 3
60     Иначе
61       Записывает в rotation_count значение 1
63 Иначе
63   Если (sign_x > 0)
64     Если (sign_y >= 0)
65       Записывает в rotation_count значение 2
66     Иначе
67       Записывает в rotation_count значение 1
69   Иначе
70     Если (sign_y <= 0)
71       Записывает в rotation_count значение 0
72     Иначе
73       Записывает в rotation_count значение 3
76 Возвращает rotation_count
```

<a id="sym-420879"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::RotatePoint

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_transform_base.h, строка 79 · function

```
Point2 draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::RotatePoint(Point2 p,int32_t rotation_count) const
```

AST · строки 79–90

```
80 Выбор ветви — switch (rotation_count)
81   Ветка 1
82     Возвращает Point2(p[1], -p[0])
83   Ветка 2
84     Возвращает Point2(-p[0], -p[1])
85   Ветка 3
86     Возвращает Point2(-p[1], p[0])
87   Ветка default
88     Возвращает p
```

<a id="sym-420880"></a>

## draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::IsInBottomLeft

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_canonicalized_transform_base.h, строка 92 · function

```
bool draco::PredictionSchemeNormalOctahedronCanonicalizedTransformBase::IsInBottomLeft(const Point2 & p) const
```

AST · строки 92–97

```
93 Если (p[0] == 0 && p[1] == 0)
94   Возвращает true
96 Возвращает (p[0] < 0 && p[1] <= 0)
```

<a id="sym-420881"></a>

## draco::PredictionSchemeNormalOctahedronDecodingTransform::PredictionSchemeNormalOctahedronDecodingTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_decoding_transform.h, строка 41 · function

```
draco::PredictionSchemeNormalOctahedronDecodingTransform::PredictionSchemeNormalOctahedronDecodingTransform()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-420882"></a>

## draco::PredictionSchemeNormalOctahedronDecodingTransform::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_decoding_transform.h, строка 44 · function

```
void draco::PredictionSchemeNormalOctahedronDecodingTransform::Init(int num_components)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-420883"></a>

## draco::PredictionSchemeNormalOctahedronDecodingTransform::DecodeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_decoding_transform.h, строка 45 · function

```
bool draco::PredictionSchemeNormalOctahedronDecodingTransform::DecodeTransformData(DecoderBuffer * buffer)
```

AST · строки 45–57

```
46 Объявляет — DataTypeT max_quantized_value, center_value;
47 Если (!buffer->Decode(&max_quantized_value))
48   Возвращает false
50 Если (buffer->bitstream_version() < DRACO_BITSTREAM_VERSION(2, 2))
51   Если (!buffer->Decode(&center_value))
52     Возвращает false
55 Операция — (void)center_value
56 Возвращает this->set_max_quantized_value(max_quantized_value)
```

<a id="sym-420884"></a>

## draco::PredictionSchemeNormalOctahedronDecodingTransform::ComputeOriginalValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_decoding_transform.h, строка 59 · function

```
void draco::PredictionSchemeNormalOctahedronDecodingTransform::ComputeOriginalValue(const DataType * pred_vals,const CorrType * corr_vals,DataType * out_orig_vals) const
```

AST · строки 59–78

```
62 Вызывает DRACO_DCHECK_LE(pred_vals[0], 2 * this->center_value())
63 Вызывает DRACO_DCHECK_LE(pred_vals[1], 2 * this->center_value())
64 Вызывает DRACO_DCHECK_LE(corr_vals[0], 2 * this->center_value())
65 Вызывает DRACO_DCHECK_LE(corr_vals[1], 2 * this->center_value())
67 Вызывает DRACO_DCHECK_LE(0, pred_vals[0])
68 Вызывает DRACO_DCHECK_LE(0, pred_vals[1])
69 Вызывает DRACO_DCHECK_LE(0, corr_vals[0])
70 Вызывает DRACO_DCHECK_LE(0, corr_vals[1])
72 Объявляет — const Point2 pred = Point2(pred_vals[0], pred_vals[1]);
73 Объявляет — const Point2 corr = Point2(corr_vals[0], corr_vals[1]);
74 Объявляет — const Point2 orig = ComputeOriginalValue(pred, corr);
76 Записывает в out_orig_vals[0] значение orig[0]
77 Записывает в out_orig_vals[1] значение orig[1]
```

<a id="sym-420885"></a>

## draco::PredictionSchemeNormalOctahedronDecodingTransform::ComputeOriginalValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_decoding_transform.h, строка 81 · function

```
Point2 draco::PredictionSchemeNormalOctahedronDecodingTransform::ComputeOriginalValue(Point2 pred,const Point2 & corr) const
```

AST · строки 81–109

```
82 Объявляет — const Point2 t(this->center_value(), this->center_value());
83 Операция — typedef typename std::make_unsigned<DataTypeT>::type UnsignedDataTypeT;
84 Операция — typedef VectorD<UnsignedDataTypeT, 2> Point2u;
88 Записывает в pred значение Point2(Point2u(pred) - Point2u(t))
90 Объявляет — const bool pred_is_in_diamond = this->IsInDiamond(pred[0], pred[1]);
91 Если (!pred_is_in_diamond)
92   Вызывает this->InvertDiamond(&pred[0], &pred[1])
97 Объявляет — Point2 orig(Point2u(pred) + Point2u(corr));
99 Записывает в orig[0] значение this->ModMax(orig[0])
100 Записывает в orig[1] значение this->ModMax(orig[1])
101 Если (!pred_is_in_diamond)
102   Вызывает this->InvertDiamond(&orig[0], &orig[1])
107 Записывает в orig значение Point2(Point2u(orig) + Point2u(t))
108 Возвращает orig
```

<a id="sym-420886"></a>

## draco::PredictionSchemeNormalOctahedronEncodingTransform::PredictionSchemeNormalOctahedronEncodingTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_encoding_transform.h, строка 54 · function

```
draco::PredictionSchemeNormalOctahedronEncodingTransform::PredictionSchemeNormalOctahedronEncodingTransform(DataType max_quantized_value)
```

AST · строки 54–56

```
56 Инициализирует — : Base(max_quantized_value)
56 Пустое тело функции.
```

<a id="sym-420887"></a>

## draco::PredictionSchemeNormalOctahedronEncodingTransform::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_encoding_transform.h, строка 58 · function

```
void draco::PredictionSchemeNormalOctahedronEncodingTransform::Init(const DataTypeT * orig_data,int size,int num_components)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-420888"></a>

## draco::PredictionSchemeNormalOctahedronEncodingTransform::EncodeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_encoding_transform.h, строка 60 · function

```
bool draco::PredictionSchemeNormalOctahedronEncodingTransform::EncodeTransformData(EncoderBuffer * buffer)
```

AST · строки 60–63

```
61 Вызывает buffer->Encode(this->max_quantized_value())
62 Возвращает true
```

<a id="sym-420889"></a>

## draco::PredictionSchemeNormalOctahedronEncodingTransform::ComputeCorrection

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_encoding_transform.h, строка 65 · function

```
void draco::PredictionSchemeNormalOctahedronEncodingTransform::ComputeCorrection(const DataType * orig_vals,const DataType * pred_vals,CorrType * out_corr_vals) const
```

AST · строки 65–83

```
68 Вызывает DRACO_DCHECK_LE(pred_vals[0], this->center_value() * 2)
69 Вызывает DRACO_DCHECK_LE(pred_vals[1], this->center_value() * 2)
70 Вызывает DRACO_DCHECK_LE(orig_vals[0], this->center_value() * 2)
71 Вызывает DRACO_DCHECK_LE(orig_vals[1], this->center_value() * 2)
72 Вызывает DRACO_DCHECK_LE(0, pred_vals[0])
73 Вызывает DRACO_DCHECK_LE(0, pred_vals[1])
74 Вызывает DRACO_DCHECK_LE(0, orig_vals[0])
75 Вызывает DRACO_DCHECK_LE(0, orig_vals[1])
77 Объявляет — const Point2 orig = Point2(orig_vals[0], orig_vals[1]);
78 Объявляет — const Point2 pred = Point2(pred_vals[0], pred_vals[1]);
79 Объявляет — const Point2 corr = ComputeCorrection(orig, pred);
81 Записывает в out_corr_vals[0] значение corr[0]
82 Записывает в out_corr_vals[1] значение corr[1]
```

<a id="sym-420890"></a>

## draco::PredictionSchemeNormalOctahedronEncodingTransform::ComputeCorrection

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_encoding_transform.h, строка 86 · function

```
Point2 draco::PredictionSchemeNormalOctahedronEncodingTransform::ComputeCorrection(Point2 orig,Point2 pred) const
```

AST · строки 86–100

```
87 Объявляет — const Point2 t(this->center_value(), this->center_value());
88 Записывает в orig значение orig - t
89 Записывает в pred значение pred - t
91 Если (!this->IsInDiamond(pred[0], pred[1]))
92   Вызывает this->InvertDiamond(&orig[0], &orig[1])
93   Вызывает this->InvertDiamond(&pred[0], &pred[1])
96 Объявляет — Point2 corr = orig - pred;
97 Записывает в corr[0] значение this->MakePositive(corr[0])
98 Записывает в corr[1] значение this->MakePositive(corr[1])
99 Возвращает corr
```

<a id="sym-420891"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::PredictionSchemeNormalOctahedronTransformBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 37 · function

```
draco::PredictionSchemeNormalOctahedronTransformBase::PredictionSchemeNormalOctahedronTransformBase()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-420892"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::PredictionSchemeNormalOctahedronTransformBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 39 · function

```
draco::PredictionSchemeNormalOctahedronTransformBase::PredictionSchemeNormalOctahedronTransformBase(DataType max_quantized_value)
```

Передаёт управление this->set_max_quantized_value с аргументами max_quantized_value. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает this->set_max_quantized_value(max_quantized_value)
```

<a id="sym-420893"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::GetType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 44 · function

```
PredictionSchemeTransformType draco::PredictionSchemeNormalOctahedronTransformBase::GetType()
```

AST · строки 44–46

```
45 Возвращает PREDICTION_TRANSFORM_NORMAL_OCTAHEDRON
```

<a id="sym-420894"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::AreCorrectionsPositive

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 49 · function

```
bool draco::PredictionSchemeNormalOctahedronTransformBase::AreCorrectionsPositive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-420895"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::max_quantized_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 51 · function

```
DataTypeT draco::PredictionSchemeNormalOctahedronTransformBase::max_quantized_value() const
```

Возвращает результат octahedron_tool_box_.max_quantized_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает octahedron_tool_box_.max_quantized_value()
```

<a id="sym-420896"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::center_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 54 · function

```
DataTypeT draco::PredictionSchemeNormalOctahedronTransformBase::center_value() const
```

Возвращает результат octahedron_tool_box_.center_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–56

```
55 Возвращает octahedron_tool_box_.center_value()
```

<a id="sym-420897"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::quantization_bits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 57 · function

```
int32_t draco::PredictionSchemeNormalOctahedronTransformBase::quantization_bits() const
```

Возвращает результат octahedron_tool_box_.quantization_bits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–59

```
58 Возвращает octahedron_tool_box_.quantization_bits()
```

<a id="sym-420898"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::set_max_quantized_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 62 · function

```
bool draco::PredictionSchemeNormalOctahedronTransformBase::set_max_quantized_value(DataTypeT max_quantized_value)
```

AST · строки 62–68

```
63 Если (max_quantized_value % 2 == 0)
64   Возвращает false
66 Объявляет — int q = MostSignificantBit(max_quantized_value) + 1;
67 Возвращает octahedron_tool_box_.SetQuantizationBits(q)
```

<a id="sym-420899"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::IsInDiamond

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 70 · function

```
bool draco::PredictionSchemeNormalOctahedronTransformBase::IsInDiamond(DataTypeT s,DataTypeT t) const
```

Возвращает результат octahedron_tool_box_.IsInDiamond с аргументами s, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–72

```
71 Возвращает octahedron_tool_box_.IsInDiamond(s, t)
```

<a id="sym-420900"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::InvertDiamond

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 73 · function

```
void draco::PredictionSchemeNormalOctahedronTransformBase::InvertDiamond(DataTypeT * s,DataTypeT * t) const
```

Возвращает результат octahedron_tool_box_.InvertDiamond с аргументами s, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–75

```
74 Возвращает octahedron_tool_box_.InvertDiamond(s, t)
```

<a id="sym-420901"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::ModMax

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 77 · function

```
int32_t draco::PredictionSchemeNormalOctahedronTransformBase::ModMax(int32_t x) const
```

Возвращает результат octahedron_tool_box_.ModMax с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает octahedron_tool_box_.ModMax(x)
```

<a id="sym-420902"></a>

## draco::PredictionSchemeNormalOctahedronTransformBase::MakePositive

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_normal_octahedron_transform_base.h, строка 80 · function

```
int32_t draco::PredictionSchemeNormalOctahedronTransformBase::MakePositive(int32_t x) const
```

Возвращает результат octahedron_tool_box_.MakePositive с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–82

```
81 Возвращает octahedron_tool_box_.MakePositive(x)
```

<a id="sym-420903"></a>

## draco::PredictionSchemeWrapDecodingTransform::PredictionSchemeWrapDecodingTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_decoding_transform.h, строка 32 · function

```
draco::PredictionSchemeWrapDecodingTransform::PredictionSchemeWrapDecodingTransform()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-420904"></a>

## draco::PredictionSchemeWrapDecodingTransform::ComputeOriginalValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_decoding_transform.h, строка 36 · function

```
void draco::PredictionSchemeWrapDecodingTransform::ComputeOriginalValue(const DataTypeT * predicted_vals,const CorrTypeT * corr_vals,DataTypeT * out_original_vals) const
```

AST · строки 36–64

```
40 Операция — static_assert(std::is_same<DataTypeT, CorrTypeT>::value, "Predictions and corrections must have the same type.");
44 Операция — static_assert(std::is_same<DataTypeT, int32_t>::value, "Only int32_t is supported for predicted values.");
47 Записывает в predicted_vals значение this->ClampPredictedValue(predicted_vals)
51 Объявляет — const uint32_t *const uint_predicted_vals = reinterpret_cast<const uint32_t *>(predicted_vals);
53 Объявляет — const uint32_t *const uint_corr_vals = reinterpret_cast<const uint32_t *>(corr_vals);
55 Цикл — for (int i = 0; i < this->num_components(); ++i)
56   Записывает в out_original_vals[i] значение static_cast<DataTypeT>(uint_predicted_vals[i] + uint_corr_vals[i])
58   Если (out_original_vals[i] > this->max_value())
59     Обновляет out_original_vals[i] операцией -= с this->max_dif()
60   Иначе
60     Если (out_original_vals[i] < this->min_value())
61       Обновляет out_original_vals[i] операцией += с this->max_dif()
```

<a id="sym-420905"></a>

## draco::PredictionSchemeWrapDecodingTransform::DecodeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_decoding_transform.h, строка 66 · function

```
bool draco::PredictionSchemeWrapDecodingTransform::DecodeTransformData(DecoderBuffer * buffer)
```

AST · строки 66–83

```
67 Объявляет — DataTypeT min_value, max_value;
68 Если (!buffer->Decode(&min_value))
69   Возвращает false
71 Если (!buffer->Decode(&max_value))
72   Возвращает false
74 Если (min_value > max_value)
75   Возвращает false
77 Вызывает this->set_min_value(min_value)
78 Вызывает this->set_max_value(max_value)
79 Если (!this->InitCorrectionBounds())
80   Возвращает false
82 Возвращает true
```

<a id="sym-420906"></a>

## draco::PredictionSchemeWrapEncodingTransform::PredictionSchemeWrapEncodingTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_encoding_transform.h, строка 30 · function

```
draco::PredictionSchemeWrapEncodingTransform::PredictionSchemeWrapEncodingTransform()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-420907"></a>

## draco::PredictionSchemeWrapEncodingTransform::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_encoding_transform.h, строка 32 · function

```
void draco::PredictionSchemeWrapEncodingTransform::Init(const DataTypeT * orig_data,int size,int num_components)
```

AST · строки 32–50

```
33 Вызывает PredictionSchemeWrapTransformBase<DataTypeT>::Init(num_components)
35 Если (size == 0)
36   Завершает вызов без значения
38 Объявляет — DataTypeT min_value = orig_data[0];
39 Объявляет — DataTypeT max_value = min_value;
40 Цикл — for (int i = 1; i < size; ++i)
41   Если (orig_data[i] < min_value)
42     Записывает в min_value значение orig_data[i]
43   Иначе
43     Если (orig_data[i] > max_value)
44       Записывает в max_value значение orig_data[i]
47 Вызывает this->set_min_value(min_value)
48 Вызывает this->set_max_value(max_value)
49 Вызывает this->InitCorrectionBounds()
```

<a id="sym-420908"></a>

## draco::PredictionSchemeWrapEncodingTransform::ComputeCorrection

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_encoding_transform.h, строка 55 · function

```
void draco::PredictionSchemeWrapEncodingTransform::ComputeCorrection(const DataTypeT * original_vals,const DataTypeT * predicted_vals,CorrTypeT * out_corr_vals) const
```

AST · строки 55–69

```
58 Цикл — for (int i = 0; i < this->num_components(); ++i)
59   Записывает в predicted_vals значение this->ClampPredictedValue(predicted_vals)
60   Записывает в out_corr_vals[i] значение original_vals[i] - predicted_vals[i]
62   Объявляет — DataTypeT &corr_val = out_corr_vals[i];
63   Если (corr_val < this->min_correction())
64     Обновляет corr_val операцией += с this->max_dif()
65   Иначе
65     Если (corr_val > this->max_correction())
66       Обновляет corr_val операцией -= с this->max_dif()
```

<a id="sym-420909"></a>

## draco::PredictionSchemeWrapEncodingTransform::EncodeTransformData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_encoding_transform.h, строка 71 · function

```
bool draco::PredictionSchemeWrapEncodingTransform::EncodeTransformData(EncoderBuffer * buffer)
```

AST · строки 71–76

```
73 Вызывает buffer->Encode(this->min_value())
74 Вызывает buffer->Encode(this->max_value())
75 Возвращает true
```

<a id="sym-420910"></a>

## draco::PredictionSchemeWrapTransformBase::PredictionSchemeWrapTransformBase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 43 · function

```
draco::PredictionSchemeWrapTransformBase::PredictionSchemeWrapTransformBase()
```

AST · строки 43–49

```
44 Инициализирует — : num_components_(0), min_value_(0), max_value_(0), max_dif_(0), max_correction_(0), min_correction_(0)
49 Пустое тело функции.
```

<a id="sym-420911"></a>

## draco::PredictionSchemeWrapTransformBase::GetType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 51 · function

```
PredictionSchemeTransformType draco::PredictionSchemeWrapTransformBase::GetType()
```

AST · строки 51–53

```
52 Возвращает PREDICTION_TRANSFORM_WRAP
```

<a id="sym-420912"></a>

## draco::PredictionSchemeWrapTransformBase::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 55 · function

```
void draco::PredictionSchemeWrapTransformBase::Init(int num_components)
```

AST · строки 55–58

```
56 Записывает в num_components_ значение num_components
57 Вызывает clamped_value_.resize(num_components)
```

<a id="sym-420913"></a>

## draco::PredictionSchemeWrapTransformBase::AreCorrectionsPositive

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 60 · function

```
bool draco::PredictionSchemeWrapTransformBase::AreCorrectionsPositive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-420914"></a>

## draco::PredictionSchemeWrapTransformBase::ClampPredictedValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 62 · function

```
const DataTypeT * draco::PredictionSchemeWrapTransformBase::ClampPredictedValue(const DataTypeT * predicted_val) const
```

AST · строки 62–74

```
64 Цикл — for (int i = 0; i < this->num_components(); ++i)
65   Если (predicted_val[i] > max_value_)
66     Записывает в clamped_value_[i] значение max_value_
67   Иначе
67     Если (predicted_val[i] < min_value_)
68       Записывает в clamped_value_[i] значение min_value_
69     Иначе
70       Записывает в clamped_value_[i] значение predicted_val[i]
73 Возвращает clamped_value_.data()
```

<a id="sym-420915"></a>

## draco::PredictionSchemeWrapTransformBase::quantization_bits

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 77 · function

```
int draco::PredictionSchemeWrapTransformBase::quantization_bits() const
```

AST · строки 77–80

```
78 Вызывает DRACO_DCHECK(false)
79 Возвращает -1
```

<a id="sym-420916"></a>

## draco::PredictionSchemeWrapTransformBase::InitCorrectionBounds

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 83 · function

```
bool draco::PredictionSchemeWrapTransformBase::InitCorrectionBounds()
```

AST · строки 83–96

```
84 Объявляет — const int64_t dif = static_cast<int64_t>(max_value_) - static_cast<int64_t>(min_value_);
86 Если (dif < 0 || dif >= std::numeric_limits<DataTypeT>::max())
87   Возвращает false
89 Записывает в max_dif_ значение 1 + static_cast<DataTypeT>(dif)
90 Записывает в max_correction_ значение max_dif_ / 2
91 Записывает в min_correction_ значение -max_correction_
92 Если ((max_dif_ & 1) == 0)
93   Обновляет max_correction_ операцией -= с 1
95 Возвращает true
```

<a id="sym-420917"></a>

## draco::PredictionSchemeWrapTransformBase::num_components

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 98 · function

```
int draco::PredictionSchemeWrapTransformBase::num_components() const
```

AST · строки 98–98

```
98 Возвращает num_components_
```

<a id="sym-420918"></a>

## draco::PredictionSchemeWrapTransformBase::min_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 99 · function

```
DataTypeT draco::PredictionSchemeWrapTransformBase::min_value() const
```

AST · строки 99–99

```
99 Возвращает min_value_
```

<a id="sym-420919"></a>

## draco::PredictionSchemeWrapTransformBase::set_min_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 100 · function

```
void draco::PredictionSchemeWrapTransformBase::set_min_value(const DataTypeT & v)
```

Выполняет присваивание min_value_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в min_value_ значение v
```

<a id="sym-420920"></a>

## draco::PredictionSchemeWrapTransformBase::max_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 101 · function

```
DataTypeT draco::PredictionSchemeWrapTransformBase::max_value() const
```

AST · строки 101–101

```
101 Возвращает max_value_
```

<a id="sym-420921"></a>

## draco::PredictionSchemeWrapTransformBase::set_max_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 102 · function

```
void draco::PredictionSchemeWrapTransformBase::set_max_value(const DataTypeT & v)
```

Выполняет присваивание max_value_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в max_value_ значение v
```

<a id="sym-420922"></a>

## draco::PredictionSchemeWrapTransformBase::max_dif

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 103 · function

```
DataTypeT draco::PredictionSchemeWrapTransformBase::max_dif() const
```

AST · строки 103–103

```
103 Возвращает max_dif_
```

<a id="sym-420923"></a>

## draco::PredictionSchemeWrapTransformBase::min_correction

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 104 · function

```
DataTypeT draco::PredictionSchemeWrapTransformBase::min_correction() const
```

AST · строки 104–104

```
104 Возвращает min_correction_
```

<a id="sym-420924"></a>

## draco::PredictionSchemeWrapTransformBase::max_correction

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/prediction_schemes/prediction_scheme_wrap_transform_base.h, строка 105 · function

```
DataTypeT draco::PredictionSchemeWrapTransformBase::max_correction() const
```

AST · строки 105–105

```
105 Возвращает max_correction_
```

<a id="sym-420925"></a>

## draco::SequentialAttributeDecoder::SequentialAttributeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 28 · prototype

```
draco::SequentialAttributeDecoder::SequentialAttributeDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-420926"></a>

## draco::SequentialAttributeDecoder::~SequentialAttributeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 29 · prototype

```
draco::SequentialAttributeDecoder::~SequentialAttributeDecoder()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420927"></a>

## draco::SequentialAttributeDecoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 31 · prototype

```
bool draco::SequentialAttributeDecoder::Init(PointCloudDecoder * decoder,int attribute_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-420928"></a>

## draco::SequentialAttributeDecoder::InitializeStandalone

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 35 · prototype

```
bool draco::SequentialAttributeDecoder::InitializeStandalone(PointAttribute * attribute)
```

Комментарий исходника

```
Initialization for a specific attribute. This can be used mostly for
standalone decoding of an attribute without an PointCloudDecoder.
```

<a id="sym-420929"></a>

## draco::SequentialAttributeDecoder::DecodePortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 38 · prototype

```
bool draco::SequentialAttributeDecoder::DecodePortableAttribute(const std::vector<PointIndex> & point_ids,DecoderBuffer * in_buffer)
```

Комментарий исходника

```
Performs lossless decoding of the portable attribute data.
```

<a id="sym-420930"></a>

## draco::SequentialAttributeDecoder::DecodeDataNeededByPortableTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 43 · prototype

```
bool draco::SequentialAttributeDecoder::DecodeDataNeededByPortableTransform(const std::vector<PointIndex> & point_ids,DecoderBuffer * in_buffer)
```

Комментарий исходника

```
Decodes any data needed to revert portable transform of the decoded
attribute.
```

<a id="sym-420931"></a>

## draco::SequentialAttributeDecoder::TransformAttributeToOriginalFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 48 · prototype

```
bool draco::SequentialAttributeDecoder::TransformAttributeToOriginalFormat(const std::vector<PointIndex> & point_ids)
```

Комментарий исходника

```
Reverts transformation performed by encoder in
SequentialAttributeEncoder::TransformAttributeToPortableFormat() method.
```

<a id="sym-420932"></a>

## draco::SequentialAttributeDecoder::GetPortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 51 · prototype

```
const PointAttribute * draco::SequentialAttributeDecoder::GetPortableAttribute()
```

Реализация для этой записи пока не установлена.

<a id="sym-420933"></a>

## draco::SequentialAttributeDecoder::attribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 53 · function

```
const PointAttribute * draco::SequentialAttributeDecoder::attribute() const
```

AST · строки 53–53

```
53 Возвращает attribute_
```

<a id="sym-420934"></a>

## draco::SequentialAttributeDecoder::attribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 54 · function

```
PointAttribute * draco::SequentialAttributeDecoder::attribute()
```

AST · строки 54–54

```
54 Возвращает attribute_
```

<a id="sym-420935"></a>

## draco::SequentialAttributeDecoder::attribute_id

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 55 · function

```
int draco::SequentialAttributeDecoder::attribute_id() const
```

AST · строки 55–55

```
55 Возвращает attribute_id_
```

<a id="sym-420936"></a>

## draco::SequentialAttributeDecoder::decoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 56 · function

```
PointCloudDecoder * draco::SequentialAttributeDecoder::decoder() const
```

AST · строки 56–56

```
56 Возвращает decoder_
```

<a id="sym-420937"></a>

## draco::SequentialAttributeDecoder::InitPredictionScheme

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 62 · prototype

```
bool draco::SequentialAttributeDecoder::InitPredictionScheme(PredictionSchemeInterface * ps)
```

Комментарий исходника

```
Should be used to initialize newly created prediction scheme.
Returns false when the initialization failed (in which case the scheme
cannot be used).
```

<a id="sym-420938"></a>

## draco::SequentialAttributeDecoder::DecodeValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 66 · prototype

```
bool draco::SequentialAttributeDecoder::DecodeValues(const std::vector<PointIndex> & point_ids,DecoderBuffer * in_buffer)
```

Комментарий исходника

```
The actual implementation of the attribute decoding. Should be overridden
for specialized decoders.
```

<a id="sym-420939"></a>

## draco::SequentialAttributeDecoder::SetPortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 69 · function

```
void draco::SequentialAttributeDecoder::SetPortableAttribute(std::unique_ptr<PointAttribute> att)
```

AST · строки 69–71

```
70 Записывает в portable_attribute_ значение std::move(att)
```

<a id="sym-420940"></a>

## draco::SequentialAttributeDecoder::portable_attribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoder.h, строка 73 · function

```
PointAttribute * draco::SequentialAttributeDecoder::portable_attribute()
```

Возвращает результат portable_attribute_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает portable_attribute_.get()
```

<a id="sym-420941"></a>

## draco::SequentialAttributeDecodersController::SequentialAttributeDecodersController

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoders_controller.h, строка 32 · prototype

```
draco::SequentialAttributeDecodersController::SequentialAttributeDecodersController(std::unique_ptr<PointsSequencer> sequencer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420942"></a>

## draco::SequentialAttributeDecodersController::DecodeAttributesDecoderData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoders_controller.h, строка 35 · prototype

```
bool draco::SequentialAttributeDecodersController::DecodeAttributesDecoderData(DecoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420943"></a>

## draco::SequentialAttributeDecodersController::DecodeAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoders_controller.h, строка 36 · prototype

```
bool draco::SequentialAttributeDecodersController::DecodeAttributes(DecoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420944"></a>

## draco::SequentialAttributeDecodersController::GetPortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoders_controller.h, строка 37 · function

```
const PointAttribute * draco::SequentialAttributeDecodersController::GetPortableAttribute(int32_t point_attribute_id)
```

AST · строки 37–44

```
39 Объявляет — const int32_t loc_id = GetLocalIdForPointAttribute(point_attribute_id);
40 Если (loc_id < 0)
41   Возвращает nullptr
43 Возвращает sequential_decoders_[loc_id]->GetPortableAttribute()
```

<a id="sym-420945"></a>

## draco::SequentialAttributeDecodersController::DecodePortableAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoders_controller.h, строка 47 · prototype

```
bool draco::SequentialAttributeDecodersController::DecodePortableAttributes(DecoderBuffer * in_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420946"></a>

## draco::SequentialAttributeDecodersController::DecodeDataNeededByPortableTransforms

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoders_controller.h, строка 48 · prototype

```
bool draco::SequentialAttributeDecodersController::DecodeDataNeededByPortableTransforms(DecoderBuffer * in_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420947"></a>

## draco::SequentialAttributeDecodersController::TransformAttributesToOriginalFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoders_controller.h, строка 49 · prototype

```
bool draco::SequentialAttributeDecodersController::TransformAttributesToOriginalFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-420948"></a>

## draco::SequentialAttributeDecodersController::CreateSequentialDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_decoders_controller.h, строка 50 · prototype

```
std::unique_ptr<SequentialAttributeDecoder> draco::SequentialAttributeDecodersController::CreateSequentialDecoder(uint8_t decoder_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-420949"></a>

## draco::SequentialAttributeEncoder::SequentialAttributeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 29 · prototype

```
draco::SequentialAttributeEncoder::SequentialAttributeEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-420950"></a>

## draco::SequentialAttributeEncoder::~SequentialAttributeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 30 · prototype

```
draco::SequentialAttributeEncoder::~SequentialAttributeEncoder()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-420951"></a>

## draco::SequentialAttributeEncoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 41 · prototype

```
bool draco::SequentialAttributeEncoder::Init(PointCloudEncoder * encoder,int attribute_id)
```

Комментарий исходника

```
Method that can be used for custom initialization of an attribute encoder,
such as creation of prediction schemes and initialization of attribute
encoder dependencies.
|encoder| is the parent PointCloudEncoder,
|attribute_id| is the id of the attribute that is being encoded by this
encoder.
This method is automatically called by the PointCloudEncoder after all
attribute encoders are created and it should not be called explicitly from
other places.
```

<a id="sym-420952"></a>

## draco::SequentialAttributeEncoder::InitializeStandalone

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 45 · prototype

```
bool draco::SequentialAttributeEncoder::InitializeStandalone(PointAttribute * attribute)
```

Комментарий исходника

```
Initialization for a specific attribute. This can be used mostly for
standalone encoding of an attribute without an PointCloudEncoder.
```

<a id="sym-420953"></a>

## draco::SequentialAttributeEncoder::TransformAttributeToPortableFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 49 · prototype

```
bool draco::SequentialAttributeEncoder::TransformAttributeToPortableFormat(const std::vector<PointIndex> & point_ids)
```

Комментарий исходника

```
Transforms attribute data into format that is going to be encoded
losslessly. The transform itself can be lossy.
```

<a id="sym-420954"></a>

## draco::SequentialAttributeEncoder::EncodePortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 53 · prototype

```
bool draco::SequentialAttributeEncoder::EncodePortableAttribute(const std::vector<PointIndex> & point_ids,EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Performs lossless encoding of the transformed attribute data.
```

<a id="sym-420955"></a>

## draco::SequentialAttributeEncoder::EncodeDataNeededByPortableTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 57 · prototype

```
bool draco::SequentialAttributeEncoder::EncodeDataNeededByPortableTransform(EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encodes any data related to the portable attribute transform.
```

<a id="sym-420956"></a>

## draco::SequentialAttributeEncoder::IsLossyEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 59 · function

```
bool draco::SequentialAttributeEncoder::IsLossyEncoder() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-420957"></a>

## draco::SequentialAttributeEncoder::NumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 61 · function

```
int draco::SequentialAttributeEncoder::NumParentAttributes() const
```

AST · строки 61–63

```
62 Возвращает static_cast<int>(parent_attributes_.size())
```

<a id="sym-420958"></a>

## draco::SequentialAttributeEncoder::GetParentAttributeId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 64 · function

```
int draco::SequentialAttributeEncoder::GetParentAttributeId(int i) const
```

Возвращает результат индексирования parent_attributes_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа parent_attributes_.

AST · строки 64–64

```
64 Возвращает parent_attributes_[i]
```

<a id="sym-420959"></a>

## draco::SequentialAttributeEncoder::GetPortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 66 · function

```
const PointAttribute * draco::SequentialAttributeEncoder::GetPortableAttribute() const
```

AST · строки 66–71

```
67 Если (portable_attribute_ != nullptr)
68   Возвращает portable_attribute_.get()
70 Возвращает attribute()
```

<a id="sym-420960"></a>

## draco::SequentialAttributeEncoder::MarkParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 75 · prototype

```
void draco::SequentialAttributeEncoder::MarkParentAttribute()
```

Комментарий исходника

```
Called when this attribute encoder becomes a parent encoder of another
encoder.
```

<a id="sym-420961"></a>

## draco::SequentialAttributeEncoder::GetUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 77 · function

```
uint8_t draco::SequentialAttributeEncoder::GetUniqueId() const
```

AST · строки 77–79

```
78 Возвращает SEQUENTIAL_ATTRIBUTE_ENCODER_GENERIC
```

<a id="sym-420962"></a>

## draco::SequentialAttributeEncoder::attribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 81 · function

```
const PointAttribute * draco::SequentialAttributeEncoder::attribute() const
```

AST · строки 81–81

```
81 Возвращает attribute_
```

<a id="sym-420963"></a>

## draco::SequentialAttributeEncoder::attribute_id

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 82 · function

```
int draco::SequentialAttributeEncoder::attribute_id() const
```

AST · строки 82–82

```
82 Возвращает attribute_id_
```

<a id="sym-420964"></a>

## draco::SequentialAttributeEncoder::encoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 83 · function

```
PointCloudEncoder * draco::SequentialAttributeEncoder::encoder() const
```

AST · строки 83–83

```
83 Возвращает encoder_
```

<a id="sym-420965"></a>

## draco::SequentialAttributeEncoder::InitPredictionScheme

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 89 · prototype

```
bool draco::SequentialAttributeEncoder::InitPredictionScheme(PredictionSchemeInterface * ps)
```

Комментарий исходника

```
Should be used to initialize newly created prediction scheme.
Returns false when the initialization failed (in which case the scheme
cannot be used).
```

<a id="sym-420966"></a>

## draco::SequentialAttributeEncoder::SetPredictionSchemeParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 94 · prototype

```
bool draco::SequentialAttributeEncoder::SetPredictionSchemeParentAttributes(PredictionSchemeInterface * ps)
```

Комментарий исходника

```
Sets parent attributes for a given prediction scheme. Must be called
after all prediction schemes are initialized, but before the prediction
scheme is used.
```

<a id="sym-420967"></a>

## draco::SequentialAttributeEncoder::EncodeValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 99 · prototype

```
bool draco::SequentialAttributeEncoder::EncodeValues(const std::vector<PointIndex> & point_ids,EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encodes all attribute values in the specified order. Should be overridden
for specialized  encoders.
```

<a id="sym-420968"></a>

## draco::SequentialAttributeEncoder::is_parent_encoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 102 · function

```
bool draco::SequentialAttributeEncoder::is_parent_encoder() const
```

AST · строки 102–102

```
102 Возвращает is_parent_encoder_
```

<a id="sym-420969"></a>

## draco::SequentialAttributeEncoder::SetPortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 104 · function

```
void draco::SequentialAttributeEncoder::SetPortableAttribute(std::unique_ptr<PointAttribute> att)
```

AST · строки 104–106

```
105 Записывает в portable_attribute_ значение std::move(att)
```

<a id="sym-420970"></a>

## draco::SequentialAttributeEncoder::portable_attribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoder.h, строка 111 · function

```
PointAttribute * draco::SequentialAttributeEncoder::portable_attribute()
```

Возвращает результат portable_attribute_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает portable_attribute_.get()
```

<a id="sym-420971"></a>

## draco::SequentialAttributeEncodersController::SequentialAttributeEncodersController

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 33 · prototype

```
draco::SequentialAttributeEncodersController::SequentialAttributeEncodersController(std::unique_ptr<PointsSequencer> sequencer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420972"></a>

## draco::SequentialAttributeEncodersController::SequentialAttributeEncodersController

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 35 · prototype

```
draco::SequentialAttributeEncodersController::SequentialAttributeEncodersController(std::unique_ptr<PointsSequencer> sequencer,int point_attrib_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-420973"></a>

## draco::SequentialAttributeEncodersController::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 38 · prototype

```
bool draco::SequentialAttributeEncodersController::Init(PointCloudEncoder * encoder,const PointCloud * pc)
```

Реализация для этой записи пока не установлена.

<a id="sym-420974"></a>

## draco::SequentialAttributeEncodersController::EncodeAttributesEncoderData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 39 · prototype

```
bool draco::SequentialAttributeEncodersController::EncodeAttributesEncoderData(EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420975"></a>

## draco::SequentialAttributeEncodersController::EncodeAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 40 · prototype

```
bool draco::SequentialAttributeEncodersController::EncodeAttributes(EncoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420976"></a>

## draco::SequentialAttributeEncodersController::GetUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 41 · function

```
uint8_t draco::SequentialAttributeEncodersController::GetUniqueId() const
```

AST · строки 41–41

```
41 Возвращает BASIC_ATTRIBUTE_ENCODER
```

<a id="sym-420977"></a>

## draco::SequentialAttributeEncodersController::NumParentAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 43 · function

```
int draco::SequentialAttributeEncodersController::NumParentAttributes(int32_t point_attribute_id) const
```

AST · строки 43–49

```
44 Объявляет — const int32_t loc_id = GetLocalIdForPointAttribute(point_attribute_id);
45 Если (loc_id < 0)
46   Возвращает 0
48 Возвращает sequential_encoders_[loc_id]->NumParentAttributes()
```

<a id="sym-420978"></a>

## draco::SequentialAttributeEncodersController::GetParentAttributeId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 51 · function

```
int draco::SequentialAttributeEncodersController::GetParentAttributeId(int32_t point_attribute_id,int32_t parent_i) const
```

AST · строки 51–58

```
53 Объявляет — const int32_t loc_id = GetLocalIdForPointAttribute(point_attribute_id);
54 Если (loc_id < 0)
55   Возвращает -1
57 Возвращает sequential_encoders_[loc_id]->GetParentAttributeId(parent_i)
```

<a id="sym-420979"></a>

## draco::SequentialAttributeEncodersController::MarkParentAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 60 · function

```
bool draco::SequentialAttributeEncodersController::MarkParentAttribute(int32_t point_attribute_id)
```

AST · строки 60–77

```
61 Объявляет — const int32_t loc_id = GetLocalIdForPointAttribute(point_attribute_id);
62 Если (loc_id < 0)
63   Возвращает false
67 Если (sequential_encoder_marked_as_parent_.size() <= loc_id)
68   Вызывает sequential_encoder_marked_as_parent_.resize(loc_id + 1, false)
70 Записывает в sequential_encoder_marked_as_parent_[loc_id] значение true
72 Если (sequential_encoders_.size() <= loc_id)
73   Возвращает true
75 Вызывает sequential_encoders_[loc_id]->MarkParentAttribute()
76 Возвращает true
```

<a id="sym-420980"></a>

## draco::SequentialAttributeEncodersController::GetPortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 79 · function

```
const PointAttribute * draco::SequentialAttributeEncodersController::GetPortableAttribute(int32_t point_attribute_id)
```

AST · строки 79–86

```
81 Объявляет — const int32_t loc_id = GetLocalIdForPointAttribute(point_attribute_id);
82 Если (loc_id < 0)
83   Возвращает nullptr
85 Возвращает sequential_encoders_[loc_id]->GetPortableAttribute()
```

<a id="sym-420981"></a>

## draco::SequentialAttributeEncodersController::TransformAttributesToPortableFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 89 · prototype

```
bool draco::SequentialAttributeEncodersController::TransformAttributesToPortableFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-420982"></a>

## draco::SequentialAttributeEncodersController::EncodePortableAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 90 · prototype

```
bool draco::SequentialAttributeEncodersController::EncodePortableAttributes(EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420983"></a>

## draco::SequentialAttributeEncodersController::EncodeDataNeededByPortableTransforms

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 91 · prototype

```
bool draco::SequentialAttributeEncodersController::EncodeDataNeededByPortableTransforms(EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420984"></a>

## draco::SequentialAttributeEncodersController::CreateSequentialEncoders

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 95 · prototype

```
bool draco::SequentialAttributeEncodersController::CreateSequentialEncoders()
```

Комментарий исходника

```
Creates all sequential encoders (one for each attribute associated with the
encoder).
```

<a id="sym-420985"></a>

## draco::SequentialAttributeEncodersController::CreateSequentialEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_attribute_encoders_controller.h, строка 100 · prototype

```
std::unique_ptr<SequentialAttributeEncoder> draco::SequentialAttributeEncodersController::CreateSequentialEncoder(int i)
```

Комментарий исходника

```
Create a sequential encoder for a given attribute based on the attribute
type
and the provided encoder options.
```

<a id="sym-420986"></a>

## draco::SequentialIntegerAttributeDecoder::SequentialIntegerAttributeDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_decoder.h, строка 27 · prototype

```
draco::SequentialIntegerAttributeDecoder::SequentialIntegerAttributeDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-420987"></a>

## draco::SequentialIntegerAttributeDecoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_decoder.h, строка 28 · prototype

```
bool draco::SequentialIntegerAttributeDecoder::Init(PointCloudDecoder * decoder,int attribute_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-420988"></a>

## draco::SequentialIntegerAttributeDecoder::TransformAttributeToOriginalFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_decoder.h, строка 30 · prototype

```
bool draco::SequentialIntegerAttributeDecoder::TransformAttributeToOriginalFormat(const std::vector<PointIndex> & point_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-420989"></a>

## draco::SequentialIntegerAttributeDecoder::DecodeValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_decoder.h, строка 34 · prototype

```
bool draco::SequentialIntegerAttributeDecoder::DecodeValues(const std::vector<PointIndex> & point_ids,DecoderBuffer * in_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420990"></a>

## draco::SequentialIntegerAttributeDecoder::DecodeIntegerValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_decoder.h, строка 36 · prototype

```
bool draco::SequentialIntegerAttributeDecoder::DecodeIntegerValues(const std::vector<PointIndex> & point_ids,DecoderBuffer * in_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-420991"></a>

## draco::SequentialIntegerAttributeDecoder::CreateIntPredictionScheme

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_decoder.h, строка 42 · prototype

```
std::unique_ptr<PredictionSchemeTypedDecoderInterface<int32_t>> draco::SequentialIntegerAttributeDecoder::CreateIntPredictionScheme(PredictionSchemeMethod method,PredictionSchemeTransformType transform_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-420992"></a>

## draco::SequentialIntegerAttributeDecoder::GetNumValueComponents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_decoder.h, строка 47 · function

```
int32_t draco::SequentialIntegerAttributeDecoder::GetNumValueComponents() const
```

AST · строки 47–49

```
48 Возвращает attribute()->num_components()
```

<a id="sym-420993"></a>

## draco::SequentialIntegerAttributeDecoder::StoreValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_decoder.h, строка 53 · prototype

```
bool draco::SequentialIntegerAttributeDecoder::StoreValues(uint32_t num_values)
```

Комментарий исходника

```
Called after all integer values are decoded. The implementation should
use this method to store the values into the attribute.
```

<a id="sym-420994"></a>

## draco::SequentialIntegerAttributeDecoder::PreparePortableAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_decoder.h, строка 55 · prototype

```
void draco::SequentialIntegerAttributeDecoder::PreparePortableAttribute(int num_entries,int num_components)
```

Реализация для этой записи пока не установлена.

<a id="sym-420995"></a>

## draco::SequentialIntegerAttributeDecoder::GetPortableAttributeData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_decoder.h, строка 57 · function

```
int32_t * draco::SequentialIntegerAttributeDecoder::GetPortableAttributeData()
```

AST · строки 57–63

```
58 Если (portable_attribute()->size() == 0)
59   Возвращает nullptr
61 Возвращает reinterpret_cast<int32_t *>( portable_attribute()->GetAddress(AttributeValueIndex(0)))
```

<a id="sym-420996"></a>

## draco::SequentialIntegerAttributeDecoder::StoreTypedValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_decoder.h, строка 68 · prototype

```
void draco::SequentialIntegerAttributeDecoder::StoreTypedValues(uint32_t num_values)
```

Комментарий исходника

```
Stores decoded values into the attribute with a data type AttributeTypeT.
```

<a id="sym-420997"></a>

## draco::SequentialIntegerAttributeEncoder::SequentialIntegerAttributeEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_encoder.h, строка 28 · prototype

```
draco::SequentialIntegerAttributeEncoder::SequentialIntegerAttributeEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-420998"></a>

## draco::SequentialIntegerAttributeEncoder::GetUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_encoder.h, строка 29 · function

```
uint8_t draco::SequentialIntegerAttributeEncoder::GetUniqueId() const
```

AST · строки 29–31

```
30 Возвращает SEQUENTIAL_ATTRIBUTE_ENCODER_INTEGER
```

<a id="sym-420999"></a>

## draco::SequentialIntegerAttributeEncoder::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_encoder.h, строка 33 · prototype

```
bool draco::SequentialIntegerAttributeEncoder::Init(PointCloudEncoder * encoder,int attribute_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-421000"></a>

## draco::SequentialIntegerAttributeEncoder::TransformAttributeToPortableFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/compression/attributes/sequential_integer_attribute_encoder.h, строка 34 · prototype

```
bool draco::SequentialIntegerAttributeEncoder::TransformAttributeToPortableFormat(const std::vector<PointIndex> & point_ids)
```

Реализация для этой записи пока не установлена.

