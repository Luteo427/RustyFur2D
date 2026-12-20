# Записи 325001–326000

[По модулям](README.md) · [Предыдущий том](symbols-0325.md) · [Следующий том](symbols-0327.md)

<a id="sym-325001"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetItemObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 53 · prototype

```
UE_API UObject * UE::SequenceNavigator::FNavigationToolBinding::GetItemObject() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322665)

<a id="sym-325002"></a>

## UE::SequenceNavigator::FNavigationToolBinding::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 54 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolBinding::IsAllowedInTool() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322666)

<a id="sym-325003"></a>

## UE::SequenceNavigator::FNavigationToolBinding::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 56 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolBinding::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322667)

<a id="sym-325004"></a>

## UE::SequenceNavigator::FNavigationToolBinding::CanBeTopLevel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 58 · function

```
bool UE::SequenceNavigator::FNavigationToolBinding::CanBeTopLevel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-325005"></a>

## UE::SequenceNavigator::FNavigationToolBinding::ShouldSort

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 59 · function

```
bool UE::SequenceNavigator::FNavigationToolBinding::ShouldSort() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-325006"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 61 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolBinding::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322668)

<a id="sym-325007"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 62 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolBinding::GetClassName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322669)

<a id="sym-325008"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 63 · prototype

```
UE_API FSlateIcon UE::SequenceNavigator::FNavigationToolBinding::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322670)

<a id="sym-325009"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 64 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolBinding::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322671)

<a id="sym-325010"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetIconColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 65 · prototype

```
UE_API FSlateColor UE::SequenceNavigator::FNavigationToolBinding::GetIconColor() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322672)

<a id="sym-325011"></a>

## UE::SequenceNavigator::FNavigationToolBinding::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 67 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolBinding::IsSelected(const FNavigationToolScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322673)

<a id="sym-325012"></a>

## UE::SequenceNavigator::FNavigationToolBinding::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 68 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolBinding::Select(FNavigationToolScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322674)

<a id="sym-325013"></a>

## UE::SequenceNavigator::FNavigationToolBinding::OnSelect

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 69 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolBinding::OnSelect()
```

[Разбор связанной реализации](symbols-0323.md#sym-322675)

<a id="sym-325014"></a>

## UE::SequenceNavigator::FNavigationToolBinding::OnDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 70 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolBinding::OnDoubleClick()
```

[Разбор связанной реализации](symbols-0323.md#sym-322676)

<a id="sym-325015"></a>

## UE::SequenceNavigator::FNavigationToolBinding::CanDelete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 72 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolBinding::CanDelete() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322677)

<a id="sym-325016"></a>

## UE::SequenceNavigator::FNavigationToolBinding::Delete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 73 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolBinding::Delete()
```

[Разбор связанной реализации](symbols-0323.md#sym-322678)

<a id="sym-325017"></a>

## UE::SequenceNavigator::FNavigationToolBinding::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 75 · prototype

```
UE_API FNavigationToolItemId UE::SequenceNavigator::FNavigationToolBinding::CalculateItemId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322679)

<a id="sym-325018"></a>

## UE::SequenceNavigator::FNavigationToolBinding::CanRename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 80 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolBinding::CanRename() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322680)

Комментарий исходника

```
~ Begin IRenameableExtension
```

<a id="sym-325019"></a>

## UE::SequenceNavigator::FNavigationToolBinding::Rename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 81 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolBinding::Rename(const FText & InNewName)
```

[Разбор связанной реализации](symbols-0323.md#sym-322681)

<a id="sym-325020"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 90 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolBinding::GetId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322682)

Комментарий исходника

```
~ Begin IIdExtension
```

<a id="sym-325021"></a>

## UE::SequenceNavigator::FNavigationToolBinding::ContainsPlayhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 94 · prototype

```
UE_API EItemContainsPlayhead UE::SequenceNavigator::FNavigationToolBinding::ContainsPlayhead() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322683)

Комментарий исходника

```
~ Begin IPlayheadExtension
```

<a id="sym-325022"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetBinding

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 97 · prototype

```
UE_API const FMovieSceneBinding & UE::SequenceNavigator::FNavigationToolBinding::GetBinding() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322686)

<a id="sym-325023"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 100 · prototype

```
UE_API UMovieSceneSequence * UE::SequenceNavigator::FNavigationToolBinding::GetSequence() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322687)

Комментарий исходника

```
@return The Sequence this binding belongs to
```

<a id="sym-325024"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetMovieScene

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 103 · prototype

```
UMovieScene * UE::SequenceNavigator::FNavigationToolBinding::GetMovieScene() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322688)

Комментарий исходника

```
@return The Movie Scene this binding belongs to
```

<a id="sym-325025"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetCachedBoundObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 106 · prototype

```
UE_API UObject * UE::SequenceNavigator::FNavigationToolBinding::GetCachedBoundObject() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322684)

Комментарий исходника

```
@return The cached object that is bound in sequencer.
```

<a id="sym-325026"></a>

## UE::SequenceNavigator::FNavigationToolBinding::CacheBoundObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 109 · prototype

```
UE_API UObject * UE::SequenceNavigator::FNavigationToolBinding::CacheBoundObject()
```

[Разбор связанной реализации](symbols-0323.md#sym-322685)

Комментарий исходника

```
Caches the object if it's not already been cached and returns the result.
```

<a id="sym-325027"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetViewModel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 111 · prototype

```
UE_API UE::Sequencer::TViewModelPtr<UE::Sequencer::FObjectBindingModel> UE::SequenceNavigator::FNavigationToolBinding::GetViewModel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-325028"></a>

## UE::SequenceNavigator::FNavigationToolComponent::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 22 · prototype

```
UE::SequenceNavigator::FNavigationToolComponent::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolComponent,FNavigationToolBinding)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-325029"></a>

## UE::SequenceNavigator::FNavigationToolComponent::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 32 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolComponent::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322691)

<a id="sym-325030"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetItemProxies

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 33 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolComponent::GetItemProxies(TArray<TSharedPtr<FNavigationToolItemProxy>> & OutItemProxies)
```

[Разбор связанной реализации](symbols-0323.md#sym-322692)

<a id="sym-325031"></a>

## UE::SequenceNavigator::FNavigationToolComponent::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 35 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolComponent::IsAllowedInTool() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322693)

<a id="sym-325032"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 36 · prototype

```
UE_API ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolComponent::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322694)

<a id="sym-325033"></a>

## UE::SequenceNavigator::FNavigationToolComponent::CanReceiveParentVisibilityPropagation

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 37 · function

```
bool UE::SequenceNavigator::FNavigationToolComponent::CanReceiveParentVisibilityPropagation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-325034"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GenerateLabelWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 38 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolComponent::GenerateLabelWidget(const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322695)

<a id="sym-325035"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetItemTintColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 40 · prototype

```
UE_API FLinearColor UE::SequenceNavigator::FNavigationToolComponent::GetItemTintColor() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322696)

<a id="sym-325036"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetTags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 41 · prototype

```
UE_API TArray<FName> UE::SequenceNavigator::FNavigationToolComponent::GetTags() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322697)

<a id="sym-325037"></a>

## UE::SequenceNavigator::FNavigationToolComponent::ShowVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 43 · function

```
bool UE::SequenceNavigator::FNavigationToolComponent::ShowVisibility() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-325038"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 44 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolComponent::GetVisibility() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322698)

<a id="sym-325039"></a>

## UE::SequenceNavigator::FNavigationToolComponent::OnVisibilityChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 45 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolComponent::OnVisibilityChanged(const bool bInNewVisibility)
```

[Разбор связанной реализации](symbols-0323.md#sym-322699)

<a id="sym-325040"></a>

## UE::SequenceNavigator::FNavigationToolComponent::CanRename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 50 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolComponent::CanRename() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322700)

Комментарий исходника

```
~ Begin IRenameableExtension
```

<a id="sym-325041"></a>

## UE::SequenceNavigator::FNavigationToolComponent::Rename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 51 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolComponent::Rename(const FText & InNewName)
```

[Разбор связанной реализации](symbols-0323.md#sym-322701)

<a id="sym-325042"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetComponent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolComponent.h, строка 54 · prototype

```
UE_API UActorComponent * UE::SequenceNavigator::FNavigationToolComponent::GetComponent() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322702)

<a id="sym-325043"></a>

## UE::SequenceNavigator::FNavigationToolItem::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 40 · prototype

```
UE::SequenceNavigator::FNavigationToolItem::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolItem,Sequencer::TOutlinerModelMixin<Sequencer::FViewModel>,INavigationToolItem,IColorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-325044"></a>

## UE::SequenceNavigator::FNavigationToolItem::FNavigationToolItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 48 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolItem::FNavigationToolItem(INavigationTool & InTool,const FNavigationToolViewModelPtr & InParentItem)
```

Реализация для этой записи пока не установлена.

<a id="sym-325045"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetOwnerTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 52 · prototype

```
UE_API INavigationTool & UE::SequenceNavigator::FNavigationToolItem::GetOwnerTool() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322704)

<a id="sym-325046"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 53 · prototype

```
UE_API TSharedPtr<FNavigationToolProvider> UE::SequenceNavigator::FNavigationToolItem::GetProvider() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322705)

<a id="sym-325047"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetProviderSaveState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 54 · prototype

```
UE_API FNavigationToolSaveState * UE::SequenceNavigator::FNavigationToolItem::GetProviderSaveState() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322755)

<a id="sym-325048"></a>

## UE::SequenceNavigator::FNavigationToolItem::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 55 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItem::IsItemValid() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322706)

<a id="sym-325049"></a>

## UE::SequenceNavigator::FNavigationToolItem::RefreshChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 57 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::RefreshChildren()
```

[Разбор связанной реализации](symbols-0323.md#sym-322707)

<a id="sym-325050"></a>

## UE::SequenceNavigator::FNavigationToolItem::ResetChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 58 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::ResetChildren()
```

[Разбор связанной реализации](symbols-0323.md#sym-322710)

<a id="sym-325051"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 60 · function

```
const TArray<FNavigationToolViewModelWeakPtr> & UE::SequenceNavigator::FNavigationToolItem::GetChildren() const
```

Границы Ctags · строки 60–60

```
60 Возвращает WeakChildren
```

<a id="sym-325052"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetChildrenMutable

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 61 · function

```
TArray<FNavigationToolViewModelWeakPtr> & UE::SequenceNavigator::FNavigationToolItem::GetChildrenMutable()
```

Границы Ctags · строки 61–61

```
61 Возвращает WeakChildren
```

<a id="sym-325053"></a>

## UE::SequenceNavigator::FNavigationToolItem::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 63 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322711)

<a id="sym-325054"></a>

## UE::SequenceNavigator::FNavigationToolItem::FindValidChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 65 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::FindValidChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322712)

<a id="sym-325055"></a>

## UE::SequenceNavigator::FNavigationToolItem::FindPath

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 68 · prototype

```
UE_API TArray<FNavigationToolViewModelPtr> UE::SequenceNavigator::FNavigationToolItem::FindPath(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322714)

<a id="sym-325056"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetFullPath

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 69 · prototype

```
UE_API FString UE::SequenceNavigator::FNavigationToolItem::GetFullPath() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322715)

<a id="sym-325057"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetChildIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 71 · prototype

```
UE_API IndexType UE::SequenceNavigator::FNavigationToolItem::GetChildIndex(const FNavigationToolViewModelWeakPtr & InWeakChildItem) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322716)

<a id="sym-325058"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetChildAt

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 72 · prototype

```
UE_API FNavigationToolViewModelWeakPtr UE::SequenceNavigator::FNavigationToolItem::GetChildAt(const IndexType InIndex) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322717)

<a id="sym-325059"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 74 · prototype

```
UE_API FNavigationToolViewModelPtr UE::SequenceNavigator::FNavigationToolItem::GetParent() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322718)

<a id="sym-325060"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetParents

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 75 · prototype

```
UE_API TSet<FNavigationToolViewModelPtr> UE::SequenceNavigator::FNavigationToolItem::GetParents(const bool bInIncludeRoot=false) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322719)

<a id="sym-325061"></a>

## UE::SequenceNavigator::FNavigationToolItem::SetParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 76 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::SetParent(FNavigationToolViewModelPtr InParent)
```

[Разбор связанной реализации](symbols-0323.md#sym-322723)

<a id="sym-325062"></a>

## UE::SequenceNavigator::FNavigationToolItem::ShouldSort

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 78 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::ShouldSort() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-325063"></a>

## UE::SequenceNavigator::FNavigationToolItem::CanAddChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 80 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItem::CanAddChild(const FNavigationToolViewModelPtr & InChild) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322720)

<a id="sym-325064"></a>

## UE::SequenceNavigator::FNavigationToolItem::AddChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 81 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItem::AddChild(const FNavigationToolAddItemParams & InAddItemParams)
```

[Разбор связанной реализации](symbols-0323.md#sym-322721)

<a id="sym-325065"></a>

## UE::SequenceNavigator::FNavigationToolItem::RemoveChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 82 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItem::RemoveChild(const FNavigationToolRemoveItemParams & InRemoveItemParams)
```

[Разбор связанной реализации](symbols-0323.md#sym-322722)

<a id="sym-325066"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 84 · prototype

```
UE_API FNavigationToolItemId UE::SequenceNavigator::FNavigationToolItem::GetItemId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322726)

<a id="sym-325067"></a>

## UE::SequenceNavigator::FNavigationToolItem::CanBeTopLevel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 85 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::CanBeTopLevel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-325068"></a>

## UE::SequenceNavigator::FNavigationToolItem::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 86 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::IsAllowedInTool() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-325069"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 87 · function

```
FText UE::SequenceNavigator::FNavigationToolItem::GetDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает FText::GetEmpty()
```

<a id="sym-325070"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 88 · function

```
FText UE::SequenceNavigator::FNavigationToolItem::GetClassName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает FText::GetEmpty()
```

<a id="sym-325071"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 90 · prototype

```
UE_API ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolItem::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322724)

<a id="sym-325072"></a>

## UE::SequenceNavigator::FNavigationToolItem::IsViewModeSupported

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 91 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItem::IsViewModeSupported(const ENavigationToolItemViewMode InViewMode,const INavigationToolView & InToolView) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322725)

<a id="sym-325073"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetItemLabelColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 93 · prototype

```
UE_API FSlateColor UE::SequenceNavigator::FNavigationToolItem::GetItemLabelColor() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322727)

<a id="sym-325074"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetItemTintColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 94 · prototype

```
UE_API FLinearColor UE::SequenceNavigator::FNavigationToolItem::GetItemTintColor() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322742)

<a id="sym-325075"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 95 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolItem::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322728)

<a id="sym-325076"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetIconColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 96 · prototype

```
UE_API FSlateColor UE::SequenceNavigator::FNavigationToolItem::GetIconColor() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322729)

<a id="sym-325077"></a>

## UE::SequenceNavigator::FNavigationToolItem::GenerateLabelWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 98 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolItem::GenerateLabelWidget(const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322730)

<a id="sym-325078"></a>

## UE::SequenceNavigator::FNavigationToolItem::ShowVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 100 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::ShowVisibility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-325079"></a>

## UE::SequenceNavigator::FNavigationToolItem::CanReceiveParentVisibilityPropagation

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 101 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::CanReceiveParentVisibilityPropagation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-325080"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 102 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::GetVisibility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–102

```
102 Возвращает false
```

<a id="sym-325081"></a>

## UE::SequenceNavigator::FNavigationToolItem::CanAutoExpand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 103 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::CanAutoExpand() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-325082"></a>

## UE::SequenceNavigator::FNavigationToolItem::CanDelete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 104 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::CanDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-325083"></a>

## UE::SequenceNavigator::FNavigationToolItem::Delete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 105 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItem::Delete()
```

[Разбор связанной реализации](symbols-0323.md#sym-322731)

<a id="sym-325084"></a>

## UE::SequenceNavigator::FNavigationToolItem::AddFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 107 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::AddFlags(ENavigationToolItemFlags Flags)
```

[Разбор связанной реализации](symbols-0323.md#sym-322732)

<a id="sym-325085"></a>

## UE::SequenceNavigator::FNavigationToolItem::RemoveFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 108 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::RemoveFlags(ENavigationToolItemFlags Flags)
```

[Разбор связанной реализации](symbols-0323.md#sym-322733)

<a id="sym-325086"></a>

## UE::SequenceNavigator::FNavigationToolItem::HasAnyFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 109 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItem::HasAnyFlags(ENavigationToolItemFlags Flags) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322734)

<a id="sym-325087"></a>

## UE::SequenceNavigator::FNavigationToolItem::HasAllFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 110 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItem::HasAllFlags(ENavigationToolItemFlags Flags) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322735)

<a id="sym-325088"></a>

## UE::SequenceNavigator::FNavigationToolItem::SetFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 111 · function

```
void UE::SequenceNavigator::FNavigationToolItem::SetFlags(ENavigationToolItemFlags InFlags)
```

Выполняет присваивание ItemFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в ItemFlags значение InFlags
```

<a id="sym-325089"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 112 · function

```
ENavigationToolItemFlags UE::SequenceNavigator::FNavigationToolItem::GetFlags() const
```

AST · строки 112–112

```
112 Возвращает ItemFlags
```

<a id="sym-325090"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetTags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 114 · function

```
TArray<FName> UE::SequenceNavigator::FNavigationToolItem::GetTags() const
```

AST · строки 114–114

```
114 Возвращает TArray<FName>()
```

<a id="sym-325091"></a>

## UE::SequenceNavigator::FNavigationToolItem::CanAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 116 · prototype

```
UE_API TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolItem::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0323.md#sym-322736)

<a id="sym-325092"></a>

## UE::SequenceNavigator::FNavigationToolItem::AcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 117 · prototype

```
UE_API FReply UE::SequenceNavigator::FNavigationToolItem::AcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0323.md#sym-322738)

<a id="sym-325093"></a>

## UE::SequenceNavigator::FNavigationToolItem::IsIgnoringPendingKill

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 119 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItem::IsIgnoringPendingKill() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322740)

<a id="sym-325094"></a>

## UE::SequenceNavigator::FNavigationToolItem::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 121 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322741)

<a id="sym-325095"></a>

## UE::SequenceNavigator::FNavigationToolItem::IsExpanded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 123 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItem::IsExpanded() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322743)

<a id="sym-325096"></a>

## UE::SequenceNavigator::FNavigationToolItem::SetExpansion

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 124 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::SetExpansion(const bool bInExpand)
```

[Разбор связанной реализации](symbols-0323.md#sym-322744)

<a id="sym-325097"></a>

## UE::SequenceNavigator::FNavigationToolItem::MakeSerializedItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 126 · prototype

```
UE_API FNavigationToolSerializedItem UE::SequenceNavigator::FNavigationToolItem::MakeSerializedItem()
```

[Разбор связанной реализации](symbols-0323.md#sym-322747)

<a id="sym-325098"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 131 · prototype

```
UE_API TOptional<FColor> UE::SequenceNavigator::FNavigationToolItem::GetColor() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322745)

Комментарий исходника

```
~ Begin IColorExtension
```

<a id="sym-325099"></a>

## UE::SequenceNavigator::FNavigationToolItem::SetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 132 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::SetColor(const TOptional<FColor> & InColor)
```

[Разбор связанной реализации](symbols-0323.md#sym-322746)

<a id="sym-325100"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetOutlinerSizing

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 136 · prototype

```
UE_API Sequencer::FOutlinerSizing UE::SequenceNavigator::FNavigationToolItem::GetOutlinerSizing() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322748)

Комментарий исходника

```
~ Begin IOutlinerExtension
```

<a id="sym-325101"></a>

## UE::SequenceNavigator::FNavigationToolItem::AsItemViewModel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 139 · function

```
Sequencer::TViewModelPtr<FNavigationToolItem> UE::SequenceNavigator::FNavigationToolItem::AsItemViewModel()
```

AST · строки 139–143

```
141 Объявляет — const TSharedRef<FNavigationToolItem> SharedThisRef = SharedThis(this);
142 Возвращает Sequencer::CastViewModel<FNavigationToolItem>(SharedThisRef)
```

<a id="sym-325102"></a>

## UE::SequenceNavigator::FNavigationToolItem::AsItemViewModelConst

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 145 · function

```
Sequencer::TViewModelPtr<FNavigationToolItem> UE::SequenceNavigator::FNavigationToolItem::AsItemViewModelConst() const
```

AST · строки 145–149

```
147 Объявляет — const TSharedRef<FNavigationToolItem> SharedThisRef = SharedThis(const_cast<FNavigationToolItem*>(this));
148 Возвращает Sequencer::CastViewModel<FNavigationToolItem>(SharedThisRef)
```

<a id="sym-325103"></a>

## UE::SequenceNavigator::FNavigationToolItem::SetProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 154 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::SetProvider(const TWeakPtr<FNavigationToolProvider> & InWeakProvider)
```

[Разбор связанной реализации](symbols-0323.md#sym-322749)

<a id="sym-325104"></a>

## UE::SequenceNavigator::FNavigationToolItem::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 157 · prototype

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolItem::CalculateItemId() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-325105"></a>

## UE::SequenceNavigator::FNavigationToolItem::RecalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 160 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::RecalculateItemId()
```

[Разбор связанной реализации](symbols-0323.md#sym-322750)

Комментарий исходника

```
Sets the ItemId member var to what CalculateItemId returns
```

<a id="sym-325106"></a>

## UE::SequenceNavigator::FNavigationToolItem::AddChildChecked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 163 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::AddChildChecked(const FNavigationToolAddItemParams & InAddItemParams)
```

[Разбор связанной реализации](symbols-0323.md#sym-322751)

Комментарий исходника

```
The actual implementation of putting the given item under the children array
```

<a id="sym-325107"></a>

## UE::SequenceNavigator::FNavigationToolItem::RemoveChildChecked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 166 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItem::RemoveChildChecked(const FNavigationToolRemoveItemParams & InRemoveItemParams)
```

[Разбор связанной реализации](symbols-0323.md#sym-322752)

Комментарий исходника

```
The actual implementation of removing the given item from the Children array
```

<a id="sym-325108"></a>

## UE::SequenceNavigator::FNavigationToolItem::HandleNewSortableChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 169 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItem::HandleNewSortableChildren(TArray<FNavigationToolViewModelWeakPtr> InWeakSortableChildren)
```

[Разбор связанной реализации](symbols-0323.md#sym-322753)

Комментарий исходника

```
Careful handling of multiple children being detected and added to this item children array
```

<a id="sym-325109"></a>

## UE::SequenceNavigator::FNavigationToolItemFlagGuard::FNavigationToolItemFlagGuard

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 192 · function

```
UE::SequenceNavigator::FNavigationToolItemFlagGuard::FNavigationToolItemFlagGuard(const FNavigationToolViewModelPtr & InItem,const ENavigationToolItemFlags InItemFlags)
```

AST · строки 192–200

```
194 Если (InItem.IsValid())
196   Записывает в WeakItem значение InItem
197   Записывает в OldItemFlags значение InItem->GetFlags()
198   Вызывает InItem->SetFlags(InItemFlags)
```

<a id="sym-325110"></a>

## UE::SequenceNavigator::FNavigationToolItemFlagGuard::~FNavigationToolItemFlagGuard

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItem.h, строка 202 · function

```
UE::SequenceNavigator::FNavigationToolItemFlagGuard::~FNavigationToolItemFlagGuard()
```

AST · строки 202–208

```
204 Если (const FNavigationToolViewModelPtr Item = WeakItem.Pin())
206   Вызывает Item->SetFlags(OldItemFlags)
```

<a id="sym-325111"></a>

## UE::SequenceNavigator::FNavigationToolItemId::GetObjectPath

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 24 · prototype

```
UE_API FString UE::SequenceNavigator::FNavigationToolItemId::GetObjectPath(const UObject * const InObject)
```

[Разбор связанной реализации](symbols-0323.md#sym-322770)

<a id="sym-325112"></a>

## UE::SequenceNavigator::FNavigationToolItemId::AddSeparatedSegment

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 26 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItemId::AddSeparatedSegment(FString & OutString,const FString & InSegment)
```

[Разбор связанной реализации](symbols-0323.md#sym-322771)

<a id="sym-325113"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 33 · prototype

```
UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-325114"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 36 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const FString & InUniqueId)
```

[Разбор связанной реализации](symbols-0323.md#sym-322756)

Комментарий исходника

```
More flexible option to just specify the string directly. Could be used for folders (e.g. for a nested folder C could be "A/B/C"
```

<a id="sym-325115"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 53 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const UObject * InObject,const FNavigationToolViewModelPtr & InReferencingItem,const FString & InReferencingId)
```

[Разбор связанной реализации](symbols-0323.md#sym-322757)

Комментарий исходника

```
Ctor used for Objects that are expected to appear multiple times in the Navigation Tool (e.g. a Material Ref)

Example Id #1:
[Component Path], [Full Path of Material Asset], [Slot Index]
"/Game/World.World:PersistentLevel.StaticMeshActor_0.StaticMeshComponent,/Game/Materials/M_TestMaterial.M_TestMaterial,[Slot 0]"

Example Id #2:
[Component Path], [Material Instance Dynamic Path], [Slot Index]
"/Game/World.World:PersistentLevel.StaticMeshActor_0.StaticMeshComponent,/Game/World.World:PersistentLevel.StaticMeshActor_0.StaticMeshComponent.MaterialInstanceDynamic_0,[Slot 0]"

@param InObject The Object being referenced multiple times (e.g. a Material)
@param InReferencingItem The Item holding a reference to the object (e.g. a Primitive Comp referencing a Material)
@param InReferencingId The Id to differentiate this reference from other references within the same object (e.g. can be slot or property name)
```

<a id="sym-325116"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 63 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const FNavigationToolViewModelPtr & InParentItem,const INavigationToolItemProxyFactory & InItemProxyFactory)
```

[Разбор связанной реализации](symbols-0323.md#sym-322758)

Комментарий исходника

```
Ctor used for making the Item Id for an item proxy that will be under the given Parent Item.
Used when the actual Item Proxy is not created yet, but know it's factory and want to know whether the item proxy already exists
@param InParentItem The parent item holding the item proxy
@param InItemProxyFactory The factory responsible for creating the item proxy
```

<a id="sym-325117"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 71 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const FNavigationToolViewModelPtr & InParentItem,const FNavigationToolViewModelPtr & InItemProxy)
```

[Разбор связанной реализации](symbols-0323.md#sym-322759)

Комментарий исходника

```
Ctor used for making the Item Id for an Item Proxy under the given Parent Item.
@param InParentItem The parent item holding the item proxy
@param InItemProxy The item proxy under the parent item
```

<a id="sym-325118"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 82 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const FNavigationToolViewModelPtr & InParentItem,const UMovieSceneSequence * const InSequence,const UMovieSceneSection * const InSection=nullptr,const int32 InSectionIndex=0,const FString & InReferenceId=FString ())
```

[Разбор связанной реализации](symbols-0323.md#sym-322760)

Комментарий исходника

```
Ctor used for making the Item Id for most sequence items
@param InParentItem The parent item holding the item proxy
@param InSequence The parent sequence object
@param InSection The parent section this sequence belongs to, if any
@param InSectionIndex The parent section index, if any. Should be specified if InSection is used.
@param InReferenceId The optional additional reference string
```

<a id="sym-325119"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 92 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const UE::Sequencer::FViewModelPtr & InViewModel)
```

[Разбор связанной реализации](symbols-0323.md#sym-322761)

Комментарий исходника

```
Ctor used for making the Item Id from a Sequencer view model
@param InViewModel The view model to construct the Id from
```

<a id="sym-325120"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 94 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const FNavigationToolItemId & Other)
```

[Разбор связанной реализации](symbols-0323.md#sym-322763)

<a id="sym-325121"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 95 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(FNavigationToolItemId && Other)
```

[Разбор связанной реализации](symbols-0323.md#sym-322764)

<a id="sym-325122"></a>

## UE::SequenceNavigator::FNavigationToolItemId::operator =

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 97 · prototype

```
UE_API FNavigationToolItemId & UE::SequenceNavigator::FNavigationToolItemId::operator =(const FNavigationToolItemId & Other)
```

[Разбор связанной реализации](symbols-0323.md#sym-322765)

<a id="sym-325123"></a>

## UE::SequenceNavigator::FNavigationToolItemId::operator =

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 98 · prototype

```
UE_API FNavigationToolItemId & UE::SequenceNavigator::FNavigationToolItemId::operator =(FNavigationToolItemId && Other)
```

[Разбор связанной реализации](symbols-0323.md#sym-322766)

<a id="sym-325124"></a>

## UE::SequenceNavigator::FNavigationToolItemId::operator ==

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 100 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItemId::operator ==(const FNavigationToolItemId & Other) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322767)

<a id="sym-325125"></a>

## UE::SequenceNavigator::GetTypeHash

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 102 · function

```
uint32 UE::SequenceNavigator::GetTypeHash(const FNavigationToolItemId & InItemId)
```

AST · строки 102–105

```
104 Возвращает InItemId.CachedHash
```

<a id="sym-325126"></a>

## UE::SequenceNavigator::FNavigationToolItemId::IsValidId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 108 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItemId::IsValidId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322768)

Комментарий исходника

```
Returns whether this Id has a cached hash (i.e. ran any ctor except the default one)
```

<a id="sym-325127"></a>

## UE::SequenceNavigator::FNavigationToolItemId::GetStringId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 110 · prototype

```
UE_API FString UE::SequenceNavigator::FNavigationToolItemId::GetStringId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322769)

<a id="sym-325128"></a>

## UE::SequenceNavigator::FNavigationToolItemId::ConstructId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 121 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItemId::ConstructId(const FNavigationToolViewModelPtr & InParentItem,const UMovieSceneSequence * const InSequence,const UMovieSceneSection * const InSection=nullptr,const int32 InSectionIndex=0,const FString & InReferenceId=FString ())
```

[Разбор связанной реализации](symbols-0323.md#sym-322762)

Комментарий исходника

```
Constructs an Item Id for most sequence items
@param InParentItem The parent item holding the item proxy
@param InSequence The parent sequence object
@param InSection The parent section this sequence belongs to, if any
@param InSectionIndex The parent section index, if any. Should be specified if InSection is used.
@param InReferenceId The optional additional reference string
```

<a id="sym-325129"></a>

## UE::SequenceNavigator::FNavigationToolItemId::CalculateTypeHash

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemId.h, строка 127 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItemId::CalculateTypeHash()
```

[Разбор связанной реализации](symbols-0323.md#sym-322772)

<a id="sym-325130"></a>

## UE::SequenceNavigator::ENUM_CLASS_FLAGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemParameters.h, строка 25 · prototype

```
UE::SequenceNavigator::ENUM_CLASS_FLAGS(ENavigationToolAddItemFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-325131"></a>

## UE::SequenceNavigator::FNavigationToolAddItemParams::FNavigationToolAddItemParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemParameters.h, строка 29 · function

```
UE::SequenceNavigator::FNavigationToolAddItemParams::FNavigationToolAddItemParams(const FNavigationToolViewModelPtr & InItem=nullptr,const ENavigationToolAddItemFlags InFlags=ENavigationToolAddItemFlags::None,const FNavigationToolViewModelPtr & InRelativeItem=nullptr,const TOptional<EItemDropZone> & InRelativeDropZone=TOptional<EItemDropZone> ())
```

AST · строки 29–38

```
33 Инициализирует — : WeakItem(InItem) , WeakRelativeItem(InRelativeItem) , RelativeDropZone(InRelativeDropZone) , Flags(InFlags) , SelectionFlags(ENavigationToolItemSelectionFlags::None)
38 Пустое тело функции.
```

<a id="sym-325132"></a>

## UE::SequenceNavigator::FNavigationToolRemoveItemParams::FNavigationToolRemoveItemParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemParameters.h, строка 58 · function

```
UE::SequenceNavigator::FNavigationToolRemoveItemParams::FNavigationToolRemoveItemParams(const FNavigationToolViewModelPtr & InItem=nullptr)
```

AST · строки 58–60

```
59 Инициализирует — : WeakItem(InItem)
60 Пустое тело функции.
```

<a id="sym-325133"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemProxy.h, строка 29 · prototype

```
UE::SequenceNavigator::FNavigationToolItemProxy::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolItemProxy,FNavigationToolItem)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-325134"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemProxy.h, строка 35 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItemProxy::IsItemValid() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322774)

Комментарий исходника

```
~ Begin INavigationToolItem
```

<a id="sym-325135"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemProxy.h, строка 36 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItemProxy::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322775)

<a id="sym-325136"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::SetParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemProxy.h, строка 38 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItemProxy::SetParent(FNavigationToolViewModelPtr InParent)
```

[Разбор связанной реализации](symbols-0323.md#sym-322776)

<a id="sym-325137"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemProxy.h, строка 39 · prototype

```
UE_API ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolItemProxy::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322777)

<a id="sym-325138"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::CanAutoExpand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemProxy.h, строка 40 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolItemProxy::CanAutoExpand() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322778)

<a id="sym-325139"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemProxy.h, строка 41 · function

```
FText UE::SequenceNavigator::FNavigationToolItemProxy::GetClassName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FText::GetEmpty()
```

<a id="sym-325140"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::GetPriority

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemProxy.h, строка 44 · function

```
uint32 UE::SequenceNavigator::FNavigationToolItemProxy::GetPriority() const
```

AST · строки 44–44

```
44 Возвращает Priority
```

<a id="sym-325141"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::SetPriority

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemProxy.h, строка 45 · function

```
void UE::SequenceNavigator::FNavigationToolItemProxy::SetPriority(const uint32 InPriority)
```

Выполняет присваивание Priority из InPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в Priority значение InPriority
```

<a id="sym-325142"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::GetProxiedItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemProxy.h, строка 48 · prototype

```
void UE::SequenceNavigator::FNavigationToolItemProxy::GetProxiedItems(const FNavigationToolViewModelPtr & InParent,TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-325143"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemProxy.h, строка 53 · prototype

```
UE_API FNavigationToolItemId UE::SequenceNavigator::FNavigationToolItemProxy::CalculateItemId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322779)

Комментарий исходника

```
~ Begin FNavigationToolItem
```

<a id="sym-325144"></a>

## UE::SequenceNavigator::ItemUtils::CompareToolItemOrder

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 31 · prototype

```
bool UE::SequenceNavigator::ItemUtils::CompareToolItemOrder(const FNavigationToolViewModelPtr & InA,const FNavigationToolViewModelPtr & InB)
```

[Разбор связанной реализации](symbols-0323.md#sym-322780)

Комментарий исходника

```
Compares the absolute order of the items in the Navigation Tool and returns true if A comes before B in the Navigation Tool.
Useful to use when sorting items.
```

<a id="sym-325145"></a>

## UE::SequenceNavigator::ItemUtils::SplitSortableAndUnsortableItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 34 · prototype

```
void UE::SequenceNavigator::ItemUtils::SplitSortableAndUnsortableItems(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,TArray<FNavigationToolViewModelWeakPtr> & OutWeakSortable,TArray<FNavigationToolViewModelWeakPtr> & OutWeakUnsortable)
```

[Разбор связанной реализации](symbols-0323.md#sym-322781)

Комментарий исходника

```
Returns two subset arrays of Items: one is containing only Sortable Items and the other Non Sortable Items
```

<a id="sym-325146"></a>

## UE::SequenceNavigator::ItemUtils::GetSequenceItemSubSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 39 · prototype

```
UMovieSceneSubSection * UE::SequenceNavigator::ItemUtils::GetSequenceItemSubSection(const FNavigationToolViewModelPtr & InItem)
```

[Разбор связанной реализации](symbols-0323.md#sym-322782)

<a id="sym-325147"></a>

## UE::SequenceNavigator::ItemUtils::GetSequenceItemMetaData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 42 · prototype

```
UE_API UMovieSceneMetaData * UE::SequenceNavigator::ItemUtils::GetSequenceItemMetaData(const FNavigationToolViewModelPtr & InItem)
```

[Разбор связанной реализации](symbols-0323.md#sym-322783)

<a id="sym-325148"></a>

## UE::SequenceNavigator::ItemUtils::RemoveSequenceDisplayNameParentPrefix

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 49 · prototype

```
void UE::SequenceNavigator::ItemUtils::RemoveSequenceDisplayNameParentPrefix(FText & InOutDisplayName,const Sequencer::TViewModelPtr<FNavigationToolSequence> & InSequenceItem)
```

Комментарий исходника

```
Removes the parent sequence prefix from the display name of a child sequence item.
@param InOutDisplayName The display name to modify, which will have the parent prefix removed if found.
@param InSequenceItem The child sequence item whose display name is being adjusted.
```

<a id="sym-325149"></a>

## UE::SequenceNavigator::ItemUtils::AppendSequenceDisplayNameDirtyStatus

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 58 · prototype

```
void UE::SequenceNavigator::ItemUtils::AppendSequenceDisplayNameDirtyStatus(FText & InOutDisplayName,const UMovieSceneSequence & InSequence)
```

[Разбор связанной реализации](symbols-0323.md#sym-322785)

Комментарий исходника

```
Appends the dirty symbol to the given display name.
If the associated package is dirty, a "*" tag is appended to the display name.
@param InOutDisplayName The display name to be appended with the status.
@param InSequence The sequence whose package is checked for a dirty status.
```

<a id="sym-325150"></a>

## UE::SequenceNavigator::ItemUtils::ENUM_CLASS_FLAGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 67 · function

```
UE::SequenceNavigator::ItemUtils::ENUM_CLASS_FLAGS(ENavigationToolCompareState)
```

Границы Ctags · строки 67–121

```
85 Объявляет — using namespace Sequencer;
87 Если (!InItem.IsValid())
89   Возвращает InDefaultState
92 Объявляет — const TViewModelListIterator<InItemType> WeakChildrenIter = InItem.AsModel()->GetChildrenOfType<InItemType>();
93 Если (!WeakChildrenIter)
95   Возвращает InDefaultState
98 Объявляет — const TArray<TViewModelPtr<InItemType>> WeakChildren = WeakChildrenIter.ToArray();
100 Объявляет — const bool bAllMatch = Algo::AllOf(WeakChildren, [&InTrueFunction](const TViewModelPtr<InItemType>& InItem) { return InTrueFunction(InItem); });
105 Если (bAllMatch)
107   Возвращает ENavigationToolCompareState::AllTrue
110 Объявляет — const bool bAllNoMatch = Algo::AllOf(WeakChildren, [&InFalseFunction](const Sequencer::TViewModelPtr<InItemType>& InItem) { return InFalseFunction(InItem); });
115 Если (bAllNoMatch)
117   Возвращает ENavigationToolCompareState::NoneTrue
120 Возвращает ENavigationToolCompareState::PartialTrue
```

<a id="sym-325151"></a>

## UE::SequenceNavigator::ItemUtils::ENUM_CLASS_FLAGS::__anon514c9e5c0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 102 · function

```
UE::SequenceNavigator::ItemUtils::ENUM_CLASS_FLAGS::__anon514c9e5c0102(const TViewModelPtr<InItemType>& InItem)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [&InTrueFunction]
103 Возвращает InTrueFunction(InItem)
```

<a id="sym-325152"></a>

## UE::SequenceNavigator::ItemUtils::ENUM_CLASS_FLAGS::__anon514c9e5c0202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 112 · function

```
UE::SequenceNavigator::ItemUtils::ENUM_CLASS_FLAGS::__anon514c9e5c0202(const Sequencer::TViewModelPtr<InItemType>& InItem)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&InFalseFunction]
113 Возвращает InFalseFunction(InItem)
```

<a id="sym-325153"></a>

## UE::SequenceNavigator::ItemUtils::CompareChildrenItemStateSimple

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 133 · function

```
ENavigationToolCompareState UE::SequenceNavigator::ItemUtils::CompareChildrenItemStateSimple(const FNavigationToolViewModelPtr & InItem,const TFunctionRef<bool (const InItemType * const)> & InTrueFunction)
```

AST · строки 133–172

```
136 Объявляет — using namespace Sequencer;
138 Если (!InItem)
140   Возвращает ENavigationToolCompareState::NoneTrue
143 Объявляет — const TViewModelListIterator<const InItemType> WeakChildrenIter = InItem.AsModel()->GetChildrenOfType<const InItemType>();
144 Если (!WeakChildrenIter)
146   Возвращает ENavigationToolCompareState::NoneTrue
149 Объявляет — const TArray<TViewModelPtr<const InItemType>> WeakChildren = WeakChildrenIter.ToArray();
151 Объявляет — const bool bAllMatch = Algo::AllOf(WeakChildren, [&InTrueFunction](const InItemType* const InItem) { return InTrueFunction(InItem); });
156 Если (bAllMatch)
158   Возвращает ENavigationToolCompareState::AllTrue
161 Объявляет — const bool bAllNoMatch = Algo::AllOf(WeakChildren, [&InTrueFunction](const InItemType* const InItem) { return !InTrueFunction(InItem); });
166 Если (bAllNoMatch)
168   Возвращает ENavigationToolCompareState::NoneTrue
171 Возвращает ENavigationToolCompareState::PartialTrue
```

<a id="sym-325154"></a>

## UE::SequenceNavigator::ItemUtils::CompareChildrenItemStateSimple::__anon514c9e5c0302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 153 · function

```
UE::SequenceNavigator::ItemUtils::CompareChildrenItemStateSimple::__anon514c9e5c0302(const InItemType* const InItem)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [&InTrueFunction]
154 Возвращает InTrueFunction(InItem)
```

<a id="sym-325155"></a>

## UE::SequenceNavigator::ItemUtils::CompareChildrenItemStateSimple::__anon514c9e5c0402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 163 · function

```
UE::SequenceNavigator::ItemUtils::CompareChildrenItemStateSimple::__anon514c9e5c0402(const InItemType* const InItem)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [&InTrueFunction]
164 Возвращает !InTrueFunction(InItem)
```

<a id="sym-325156"></a>

## UE::SequenceNavigator::ItemUtils::CompareArrayState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 185 · function

```
ENavigationToolCompareState UE::SequenceNavigator::ItemUtils::CompareArrayState(const TArray<InItemType * > & InArray,const TFunctionRef<bool (const InItemType * const)> & InTrueFunction,const TFunctionRef<bool (const InItemType * const)> & InFalseFunction)
```

AST · строки 185–215

```
189 Если (InArray.IsEmpty())
191   Возвращает ENavigationToolCompareState::AllTrue
194 Объявляет — const bool bAllMatch = Algo::AllOf(InArray, [&InTrueFunction](const InItemType* const InItem) { return InTrueFunction(InItem); });
199 Если (bAllMatch)
201   Возвращает ENavigationToolCompareState::AllTrue
204 Объявляет — const bool bAllNoMatch = Algo::AllOf(InArray, [&InFalseFunction](const InItemType* const InItem) { return InFalseFunction(InItem); });
209 Если (bAllNoMatch)
211   Возвращает ENavigationToolCompareState::NoneTrue
214 Возвращает ENavigationToolCompareState::PartialTrue
```

<a id="sym-325157"></a>

## UE::SequenceNavigator::ItemUtils::CompareArrayState::__anon514c9e5c0502

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 196 · function

```
UE::SequenceNavigator::ItemUtils::CompareArrayState::__anon514c9e5c0502(const InItemType* const InItem)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [&InTrueFunction]
197 Возвращает InTrueFunction(InItem)
```

<a id="sym-325158"></a>

## UE::SequenceNavigator::ItemUtils::CompareArrayState::__anon514c9e5c0602

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 206 · function

```
UE::SequenceNavigator::ItemUtils::CompareArrayState::__anon514c9e5c0602(const InItemType* const InItem)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [&InFalseFunction]
207 Возвращает InFalseFunction(InItem)
```

<a id="sym-325159"></a>

## UE::SequenceNavigator::ItemUtils::CompareArrayStateSimple

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 227 · function

```
ENavigationToolCompareState UE::SequenceNavigator::ItemUtils::CompareArrayStateSimple(const TArray<InItemType * > & InArray,const TFunctionRef<bool (const InItemType * const)> & InTrueFunction)
```

AST · строки 227–256

```
230 Если (InArray.IsEmpty())
232   Возвращает ENavigationToolCompareState::AllTrue
235 Объявляет — const bool bAllMatch = Algo::AllOf(InArray, [&InTrueFunction](const InItemType* const InItem) { return InTrueFunction(InItem); });
240 Если (bAllMatch)
242   Возвращает ENavigationToolCompareState::AllTrue
245 Объявляет — const bool bAllNoMatch = Algo::AllOf(InArray, [&InTrueFunction](const InItemType* const InItem) { return !InTrueFunction(InItem); });
250 Если (bAllNoMatch)
252   Возвращает ENavigationToolCompareState::NoneTrue
255 Возвращает ENavigationToolCompareState::PartialTrue
```

<a id="sym-325160"></a>

## UE::SequenceNavigator::ItemUtils::CompareArrayStateSimple::__anon514c9e5c0702

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 237 · function

```
UE::SequenceNavigator::ItemUtils::CompareArrayStateSimple::__anon514c9e5c0702(const InItemType* const InItem)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [&InTrueFunction]
238 Возвращает InTrueFunction(InItem)
```

<a id="sym-325161"></a>

## UE::SequenceNavigator::ItemUtils::CompareArrayStateSimple::__anon514c9e5c0802

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 247 · function

```
UE::SequenceNavigator::ItemUtils::CompareArrayStateSimple::__anon514c9e5c0802(const InItemType* const InItem)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [&InTrueFunction]
248 Возвращает !InTrueFunction(InItem)
```

<a id="sym-325162"></a>

## UE::SequenceNavigator::ItemUtils::GetItemBindingColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolItemUtils.h, строка 258 · prototype

```
FSlateColor UE::SequenceNavigator::ItemUtils::GetItemBindingColor(const ISequencer & InSequencer,UMovieSceneSequence & InSequence,const FGuid & InObjectGuid,const FSlateColor & DefaultColor=FSlateColor::UseForeground ())
```

[Разбор связанной реализации](symbols-0323.md#sym-322786)

<a id="sym-325163"></a>

## UE::SequenceNavigator::FNavigationToolMarker::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 29 · prototype

```
UE::SequenceNavigator::FNavigationToolMarker::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolMarker,FNavigationToolItem,Sequencer::IRenameableExtension,IInTimeExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-325164"></a>

## UE::SequenceNavigator::FNavigationToolMarker::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 41 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolMarker::IsItemValid() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322788)

<a id="sym-325165"></a>

## UE::SequenceNavigator::FNavigationToolMarker::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 42 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolMarker::IsAllowedInTool() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322789)

<a id="sym-325166"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 44 · prototype

```
UE_API ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolMarker::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322790)

<a id="sym-325167"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 46 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolMarker::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322791)

<a id="sym-325168"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 47 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolMarker::GetClassName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322792)

<a id="sym-325169"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 48 · prototype

```
UE_API FSlateIcon UE::SequenceNavigator::FNavigationToolMarker::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322793)

<a id="sym-325170"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 49 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolMarker::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322794)

<a id="sym-325171"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetIconColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 50 · prototype

```
UE_API FSlateColor UE::SequenceNavigator::FNavigationToolMarker::GetIconColor() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322795)

<a id="sym-325172"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 51 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolMarker::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322796)

<a id="sym-325173"></a>

## UE::SequenceNavigator::FNavigationToolMarker::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 53 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolMarker::IsSelected(const FNavigationToolScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322797)

<a id="sym-325174"></a>

## UE::SequenceNavigator::FNavigationToolMarker::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 54 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolMarker::Select(FNavigationToolScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322798)

<a id="sym-325175"></a>

## UE::SequenceNavigator::FNavigationToolMarker::OnSelect

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 55 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolMarker::OnSelect()
```

[Разбор связанной реализации](symbols-0323.md#sym-322799)

<a id="sym-325176"></a>

## UE::SequenceNavigator::FNavigationToolMarker::OnDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 56 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolMarker::OnDoubleClick()
```

[Разбор связанной реализации](symbols-0323.md#sym-322800)

<a id="sym-325177"></a>

## UE::SequenceNavigator::FNavigationToolMarker::CanDelete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 58 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolMarker::CanDelete() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322802)

<a id="sym-325178"></a>

## UE::SequenceNavigator::FNavigationToolMarker::Delete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 59 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolMarker::Delete()
```

[Разбор связанной реализации](symbols-0323.md#sym-322803)

<a id="sym-325179"></a>

## UE::SequenceNavigator::FNavigationToolMarker::CanRename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 64 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolMarker::CanRename() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322804)

Комментарий исходника

```
~ Begin IRenameableExtension
```

<a id="sym-325180"></a>

## UE::SequenceNavigator::FNavigationToolMarker::Rename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 65 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolMarker::Rename(const FText & InNewName)
```

[Разбор связанной реализации](symbols-0323.md#sym-322805)

<a id="sym-325181"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetInTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 69 · prototype

```
UE_API FFrameNumber UE::SequenceNavigator::FNavigationToolMarker::GetInTime() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322806)

Комментарий исходника

```
~ Begin IInTimeExtension
```

<a id="sym-325182"></a>

## UE::SequenceNavigator::FNavigationToolMarker::SetInTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 70 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolMarker::SetInTime(const FFrameNumber & InTime)
```

[Разбор связанной реализации](symbols-0323.md#sym-322807)

<a id="sym-325183"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetMarkedFrameIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 73 · prototype

```
UE_API int32 UE::SequenceNavigator::FNavigationToolMarker::GetMarkedFrameIndex() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322808)

<a id="sym-325184"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetMarkedFrame

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 75 · prototype

```
UE_API FMovieSceneMarkedFrame * UE::SequenceNavigator::FNavigationToolMarker::GetMarkedFrame() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322809)

<a id="sym-325185"></a>

## UE::SequenceNavigator::FNavigationToolMarker::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 79 · prototype

```
UE_API FNavigationToolItemId UE::SequenceNavigator::FNavigationToolMarker::CalculateItemId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322801)

Комментарий исходника

```
~ Begin INavigationToolItem
```

<a id="sym-325186"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetParentSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 82 · prototype

```
UE_API UMovieSceneSequence * UE::SequenceNavigator::FNavigationToolMarker::GetParentSequence() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322810)

<a id="sym-325187"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetParentMovieScene

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolMarker.h, строка 83 · prototype

```
UE_API UMovieScene * UE::SequenceNavigator::FNavigationToolMarker::GetParentMovieScene() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322811)

<a id="sym-325188"></a>

## UE::SequenceNavigator::FNavigationToolSequence::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 48 · prototype

```
UE::SequenceNavigator::FNavigationToolSequence::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolSequence,FNavigationToolItem,Sequencer::IRenameableExtension,Sequencer::IDeactivatableExtension,Sequencer::ILockableExtension,IMarkerVisibilityExtension,IRevisionControlExtension,IPlayheadExtension,IIdExtension,IInTimeExtension,IOutTimeExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-325189"></a>

## UE::SequenceNavigator::FNavigationToolSequence::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 68 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolSequence::IsItemValid() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322813)

<a id="sym-325190"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetItemObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 69 · prototype

```
UE_API UObject * UE::SequenceNavigator::FNavigationToolSequence::GetItemObject() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322814)

<a id="sym-325191"></a>

## UE::SequenceNavigator::FNavigationToolSequence::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 70 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolSequence::IsAllowedInTool() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322815)

<a id="sym-325192"></a>

## UE::SequenceNavigator::FNavigationToolSequence::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 72 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322816)

<a id="sym-325193"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetItemProxies

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 73 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::GetItemProxies(TArray<TSharedPtr<FNavigationToolItemProxy>> & OutItemProxies)
```

[Разбор связанной реализации](symbols-0323.md#sym-322818)

<a id="sym-325194"></a>

## UE::SequenceNavigator::FNavigationToolSequence::AddChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 75 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolSequence::AddChild(const FNavigationToolAddItemParams & InAddItemParams)
```

[Разбор связанной реализации](symbols-0323.md#sym-322819)

<a id="sym-325195"></a>

## UE::SequenceNavigator::FNavigationToolSequence::RemoveChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 76 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolSequence::RemoveChild(const FNavigationToolRemoveItemParams & InRemoveItemParams)
```

[Разбор связанной реализации](symbols-0323.md#sym-322820)

<a id="sym-325196"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 78 · prototype

```
UE_API ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolSequence::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322821)

<a id="sym-325197"></a>

## UE::SequenceNavigator::FNavigationToolSequence::CanBeTopLevel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 79 · function

```
bool UE::SequenceNavigator::FNavigationToolSequence::CanBeTopLevel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-325198"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 81 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolSequence::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322822)

<a id="sym-325199"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 82 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolSequence::GetClassName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322823)

<a id="sym-325200"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 83 · prototype

```
UE_API FSlateIcon UE::SequenceNavigator::FNavigationToolSequence::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322824)

<a id="sym-325201"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 84 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolSequence::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322825)

<a id="sym-325202"></a>

## UE::SequenceNavigator::FNavigationToolSequence::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 86 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolSequence::IsSelected(const FNavigationToolScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322826)

<a id="sym-325203"></a>

## UE::SequenceNavigator::FNavigationToolSequence::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 87 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::Select(FNavigationToolScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322827)

<a id="sym-325204"></a>

## UE::SequenceNavigator::FNavigationToolSequence::OnSelect

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 89 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::OnSelect()
```

[Разбор связанной реализации](symbols-0323.md#sym-322828)

<a id="sym-325205"></a>

## UE::SequenceNavigator::FNavigationToolSequence::OnDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 90 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::OnDoubleClick()
```

[Разбор связанной реализации](symbols-0323.md#sym-322829)

<a id="sym-325206"></a>

## UE::SequenceNavigator::FNavigationToolSequence::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 92 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322830)

<a id="sym-325207"></a>

## UE::SequenceNavigator::FNavigationToolSequence::CanRename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 97 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolSequence::CanRename() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322832)

Комментарий исходника

```
~ Begin Sequencer::IRenameableExtension
```

<a id="sym-325208"></a>

## UE::SequenceNavigator::FNavigationToolSequence::Rename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 98 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::Rename(const FText & InNewName)
```

[Разбор связанной реализации](symbols-0323.md#sym-322833)

<a id="sym-325209"></a>

## UE::SequenceNavigator::FNavigationToolSequence::IsDeactivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 102 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolSequence::IsDeactivated() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322834)

Комментарий исходника

```
~ Begin Sequencer::IDeactivatableExtension
```

<a id="sym-325210"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetIsDeactivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 103 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::SetIsDeactivated(const bool bInIsDeactivated)
```

[Разбор связанной реализации](symbols-0323.md#sym-322837)

<a id="sym-325211"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetLockState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 107 · prototype

```
UE_API Sequencer::ELockableLockState UE::SequenceNavigator::FNavigationToolSequence::GetLockState() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322838)

Комментарий исходника

```
~ Begin Sequencer::ILockableExtension
```

<a id="sym-325212"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetIsLocked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 108 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::SetIsLocked(const bool bInIsLocked)
```

[Разбор связанной реализации](symbols-0323.md#sym-322841)

<a id="sym-325213"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 112 · prototype

```
UE_API EItemMarkerVisibility UE::SequenceNavigator::FNavigationToolSequence::GetMarkerVisibility() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322842)

Комментарий исходника

```
~ Begin IMarkerVisibilityExtension
```

<a id="sym-325214"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 113 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::SetMarkerVisibility(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0323.md#sym-322843)

<a id="sym-325215"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 117 · prototype

```
UE_API TOptional<FColor> UE::SequenceNavigator::FNavigationToolSequence::GetColor() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322844)

Комментарий исходника

```
~ Begin IColorExtension
```

<a id="sym-325216"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 118 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::SetColor(const TOptional<FColor> & InColor)
```

[Разбор связанной реализации](symbols-0323.md#sym-322845)

<a id="sym-325217"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 122 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolSequence::GetId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322846)

Комментарий исходника

```
~ Begin IIdExtension
```

<a id="sym-325218"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 126 · prototype

```
UE_API EItemRevisionControlState UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlState() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322847)

Комментарий исходника

```
~ Begin IRevisionControlExtension
```

<a id="sym-325219"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlStatusIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 127 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlStatusIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322848)

<a id="sym-325220"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlStatusText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 128 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlStatusText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322849)

<a id="sym-325221"></a>

## UE::SequenceNavigator::FNavigationToolSequence::ContainsPlayhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 132 · prototype

```
UE_API EItemContainsPlayhead UE::SequenceNavigator::FNavigationToolSequence::ContainsPlayhead() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322850)

Комментарий исходника

```
~ Begin IPlayheadExtension
```

<a id="sym-325222"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetInTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 136 · prototype

```
UE_API FFrameNumber UE::SequenceNavigator::FNavigationToolSequence::GetInTime() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322851)

Комментарий исходника

```
~ Begin IInTimeExtension
```

<a id="sym-325223"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetInTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 137 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::SetInTime(const FFrameNumber & InTime)
```

[Разбор связанной реализации](symbols-0323.md#sym-322852)

<a id="sym-325224"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetOutTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 141 · prototype

```
UE_API FFrameNumber UE::SequenceNavigator::FNavigationToolSequence::GetOutTime() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322853)

Комментарий исходника

```
~ Begin IOutTimeExtension
```

<a id="sym-325225"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetOutTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 142 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSequence::SetOutTime(const FFrameNumber & InTime)
```

[Разбор связанной реализации](symbols-0323.md#sym-322854)

<a id="sym-325226"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 145 · prototype

```
UE_API UMovieSceneSequence * UE::SequenceNavigator::FNavigationToolSequence::GetSequence() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322855)

<a id="sym-325227"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSubSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 147 · prototype

```
UE_API UMovieSceneSubSection * UE::SequenceNavigator::FNavigationToolSequence::GetSubSection() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322856)

<a id="sym-325228"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSubSectionIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 148 · prototype

```
UE_API int32 UE::SequenceNavigator::FNavigationToolSequence::GetSubSectionIndex() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322857)

<a id="sym-325229"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSequenceMovieScene

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 150 · prototype

```
UE_API UMovieScene * UE::SequenceNavigator::FNavigationToolSequence::GetSequenceMovieScene() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322858)

<a id="sym-325230"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSortedBindings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 152 · prototype

```
UE_API TArray<FMovieSceneBinding> UE::SequenceNavigator::FNavigationToolSequence::GetSortedBindings() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322859)

<a id="sym-325231"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetViewModel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 154 · prototype

```
Sequencer::TViewModelPtr<Sequencer::FSectionModel> UE::SequenceNavigator::FNavigationToolSequence::GetViewModel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-325232"></a>

## UE::SequenceNavigator::FNavigationToolSequence::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSequence.h, строка 158 · prototype

```
UE_API FNavigationToolItemId UE::SequenceNavigator::FNavigationToolSequence::CalculateItemId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322831)

Комментарий исходника

```
~Begin FNavigationToolItem
```

<a id="sym-325233"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSubTrack.h, строка 25 · prototype

```
UE::SequenceNavigator::FNavigationToolSubTrack::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolSubTrack,FNavigationToolTrack,Sequencer::IDeactivatableExtension,IMarkerVisibilityExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-325234"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSubTrack.h, строка 38 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSubTrack::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322863)

Комментарий исходника

```
~ Begin INavigationToolItem
```

<a id="sym-325235"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::CanAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSubTrack.h, строка 39 · prototype

```
UE_API TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolSubTrack::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0323.md#sym-322864)

<a id="sym-325236"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::AcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSubTrack.h, строка 40 · prototype

```
UE_API FReply UE::SequenceNavigator::FNavigationToolSubTrack::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0323.md#sym-322865)

<a id="sym-325237"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::GetSubTrack

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSubTrack.h, строка 43 · prototype

```
UE_API UMovieSceneSubTrack * UE::SequenceNavigator::FNavigationToolSubTrack::GetSubTrack() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322866)

<a id="sym-325238"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::IsDeactivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSubTrack.h, строка 46 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolSubTrack::IsDeactivated() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322867)

Комментарий исходника

```
~ Begin Sequencer::IDeactivatableExtension
```

<a id="sym-325239"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::SetIsDeactivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSubTrack.h, строка 47 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSubTrack::SetIsDeactivated(const bool bInIsDeactivated)
```

[Разбор связанной реализации](symbols-0323.md#sym-322870)

<a id="sym-325240"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::GetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSubTrack.h, строка 51 · prototype

```
UE_API EItemMarkerVisibility UE::SequenceNavigator::FNavigationToolSubTrack::GetMarkerVisibility() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322871)

Комментарий исходника

```
~ Begin IMarkerVisibilityExtension
```

<a id="sym-325241"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::SetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolSubTrack.h, строка 52 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolSubTrack::SetMarkerVisibility(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0323.md#sym-322874)

<a id="sym-325242"></a>

## UE::SequenceNavigator::FNavigationToolTrack::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 32 · prototype

```
UE::SequenceNavigator::FNavigationToolTrack::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolTrack,FNavigationToolItem,Sequencer::ILockableExtension,IPlayheadExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-325243"></a>

## UE::SequenceNavigator::FNavigationToolTrack::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 46 · prototype

```
bool UE::SequenceNavigator::FNavigationToolTrack::IsItemValid() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322876)

<a id="sym-325244"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetItemObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 47 · prototype

```
UObject * UE::SequenceNavigator::FNavigationToolTrack::GetItemObject() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322877)

<a id="sym-325245"></a>

## UE::SequenceNavigator::FNavigationToolTrack::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 48 · prototype

```
bool UE::SequenceNavigator::FNavigationToolTrack::IsAllowedInTool() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322878)

<a id="sym-325246"></a>

## UE::SequenceNavigator::FNavigationToolTrack::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 50 · prototype

```
void UE::SequenceNavigator::FNavigationToolTrack::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322880)

<a id="sym-325247"></a>

## UE::SequenceNavigator::FNavigationToolTrack::CanBeTopLevel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 52 · function

```
bool UE::SequenceNavigator::FNavigationToolTrack::CanBeTopLevel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-325248"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 54 · prototype

```
FText UE::SequenceNavigator::FNavigationToolTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322881)

<a id="sym-325249"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 55 · prototype

```
FText UE::SequenceNavigator::FNavigationToolTrack::GetClassName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322882)

<a id="sym-325250"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetDefaultIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 56 · prototype

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolTrack::GetDefaultIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322883)

<a id="sym-325251"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 57 · prototype

```
FSlateIcon UE::SequenceNavigator::FNavigationToolTrack::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322884)

<a id="sym-325252"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 58 · prototype

```
FText UE::SequenceNavigator::FNavigationToolTrack::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322885)

<a id="sym-325253"></a>

## UE::SequenceNavigator::FNavigationToolTrack::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 60 · prototype

```
bool UE::SequenceNavigator::FNavigationToolTrack::IsSelected(const FNavigationToolScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322886)

<a id="sym-325254"></a>

## UE::SequenceNavigator::FNavigationToolTrack::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 61 · prototype

```
void UE::SequenceNavigator::FNavigationToolTrack::Select(FNavigationToolScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322887)

<a id="sym-325255"></a>

## UE::SequenceNavigator::FNavigationToolTrack::OnSelect

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 63 · prototype

```
void UE::SequenceNavigator::FNavigationToolTrack::OnSelect()
```

[Разбор связанной реализации](symbols-0323.md#sym-322888)

<a id="sym-325256"></a>

## UE::SequenceNavigator::FNavigationToolTrack::OnDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 64 · prototype

```
void UE::SequenceNavigator::FNavigationToolTrack::OnDoubleClick()
```

[Разбор связанной реализации](symbols-0323.md#sym-322889)

<a id="sym-325257"></a>

## UE::SequenceNavigator::FNavigationToolTrack::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 66 · prototype

```
void UE::SequenceNavigator::FNavigationToolTrack::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322890)

<a id="sym-325258"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetLockState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 71 · prototype

```
Sequencer::ELockableLockState UE::SequenceNavigator::FNavigationToolTrack::GetLockState() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322891)

Комментарий исходника

```
~ Begin ILockableExtension
```

<a id="sym-325259"></a>

## UE::SequenceNavigator::FNavigationToolTrack::SetIsLocked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 72 · prototype

```
void UE::SequenceNavigator::FNavigationToolTrack::SetIsLocked(const bool bInIsLocked)
```

[Разбор связанной реализации](symbols-0323.md#sym-322894)

<a id="sym-325260"></a>

## UE::SequenceNavigator::FNavigationToolTrack::ContainsPlayhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 76 · prototype

```
EItemContainsPlayhead UE::SequenceNavigator::FNavigationToolTrack::ContainsPlayhead() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322895)

Комментарий исходника

```
~ Begin IPlayheadExtension
```

<a id="sym-325261"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetTrack

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 79 · prototype

```
UMovieSceneTrack * UE::SequenceNavigator::FNavigationToolTrack::GetTrack() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322897)

<a id="sym-325262"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 81 · prototype

```
UMovieSceneSequence * UE::SequenceNavigator::FNavigationToolTrack::GetSequence() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322898)

<a id="sym-325263"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 82 · prototype

```
UMovieSceneSection * UE::SequenceNavigator::FNavigationToolTrack::GetSection() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322899)

<a id="sym-325264"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetSectionIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 83 · prototype

```
int32 UE::SequenceNavigator::FNavigationToolTrack::GetSectionIndex() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322900)

<a id="sym-325265"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetViewModel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 85 · prototype

```
UE::Sequencer::TViewModelPtr<UE::Sequencer::FTrackModel> UE::SequenceNavigator::FNavigationToolTrack::GetViewModel() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322901)

<a id="sym-325266"></a>

## UE::SequenceNavigator::FNavigationToolTrack::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 89 · prototype

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolTrack::CalculateItemId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322879)

Комментарий исходника

```
~ Begin FNavigationToolItem
```

<a id="sym-325267"></a>

## UE::SequenceNavigator::FNavigationToolTrack::OnTrackObjectChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolTrack.h, строка 92 · prototype

```
void UE::SequenceNavigator::FNavigationToolTrack::OnTrackObjectChanged()
```

[Разбор связанной реализации](symbols-0323.md#sym-322896)

<a id="sym-325268"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterBarContext.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPopulateFilterBarMenu,UToolMenu *)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPopulateFilterBarMenu,UToolMenu *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-325269"></a>

## UNavigationToolFilterBarContext::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterBarContext.h, строка 19 · function

```
void UNavigationToolFilterBarContext::Init(const TWeakPtr<UE::SequenceNavigator::INavigationToolFilterBar> & InFilterBarWeak)
```

Выполняет присваивание WeakFilterBar из InFilterBarWeak. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в WeakFilterBar значение InFilterBarWeak
```

<a id="sym-325270"></a>

## UNavigationToolFilterBarContext::GetFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterBarContext.h, строка 24 · function

```
TSharedPtr<UE::SequenceNavigator::INavigationToolFilterBar> UNavigationToolFilterBarContext::GetFilterBar() const
```

AST · строки 24–27

```
26 Возвращает WeakFilterBar.IsValid() ? WeakFilterBar.Pin() : nullptr
```

<a id="sym-325271"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::ConstructCustomMenuItemWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 22 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolFilterMenu::ConstructCustomMenuItemWidget(const TAttribute<FText> & InItemText,const FSimpleDelegate & InOnItemClicked,const TAttribute<ECheckBoxState> & InIsChecked,const FSlateBrush * const InButtonImage,const FSimpleDelegate & InOnButtonClicked,const bool bInRadioButton=false)
```

[Разбор связанной реализации](symbols-0323.md#sym-322976)

<a id="sym-325272"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::CreateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolFilterMenu::CreateMenu(const TSharedRef<INavigationToolFilterBar> & InFilterBar)
```

[Разбор связанной реализации](symbols-0323.md#sym-322965)

<a id="sym-325273"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 32 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322967)

<a id="sym-325274"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateCustomsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 34 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateCustomsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322968)

<a id="sym-325275"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateFilterOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 35 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateFilterOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322969)

<a id="sym-325276"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateCommonFilterSections

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 36 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateCommonFilterSections(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322970)

<a id="sym-325277"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::FillCustomTextFiltersMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 38 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::FillCustomTextFiltersMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322971)

<a id="sym-325278"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 40 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory(FToolMenuSection & InOutSection,const TSharedRef<FFilterCategory> InMenuCategory)
```

[Разбор связанной реализации](symbols-0323.md#sym-322972)

<a id="sym-325279"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 41 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory(UToolMenu * const InMenu,const TSharedRef<FFilterCategory> InMenuCategory)
```

[Разбор связанной реализации](symbols-0323.md#sym-322975)

<a id="sym-325280"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::OnFilterCategoryClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 43 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::OnFilterCategoryClicked(const TSharedRef<FFilterCategory> InMenuCategory)
```

[Разбор связанной реализации](symbols-0323.md#sym-322980)

<a id="sym-325281"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::GetFilterCategoryCheckedState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 44 · prototype

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolFilterMenu::GetFilterCategoryCheckedState(const TSharedRef<FFilterCategory> InMenuCategory) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322981)

<a id="sym-325282"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::OnFilterClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 46 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::OnFilterClicked(const TSharedRef<FNavigationToolFilter> InFilter)
```

[Разбор связанной реализации](symbols-0323.md#sym-322982)

<a id="sym-325283"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::OnCustomTextFilterClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 48 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::OnCustomTextFilterClicked(const FText InFilterLabel)
```

[Разбор связанной реализации](symbols-0323.md#sym-322983)

<a id="sym-325284"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::GetCustomTextFilerCheckState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 49 · prototype

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolFilterMenu::GetCustomTextFilerCheckState(const FText InFilterLabel) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322984)

<a id="sym-325285"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::OnEditCustomTextFilterClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 50 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::OnEditCustomTextFilterClicked(const FText InFilterLabel)
```

[Разбор связанной реализации](symbols-0323.md#sym-322985)

<a id="sym-325286"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::CanResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 52 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterMenu::CanResetFilters() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322986)

<a id="sym-325287"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::ResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenu.h, строка 53 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::ResetFilters()
```

[Разбор связанной реализации](symbols-0323.md#sym-322987)

<a id="sym-325288"></a>

## UNavigationToolFilterMenuContext::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenuContext.h, строка 16 · function

```
void UNavigationToolFilterMenuContext::Init(const TWeakPtr<UE::SequenceNavigator::FNavigationToolFilter> & InFilter)
```

Выполняет присваивание WeakFilter из InFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в WeakFilter значение InFilter
```

<a id="sym-325289"></a>

## UNavigationToolFilterMenuContext::GetFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolFilterMenuContext.h, строка 21 · function

```
TSharedPtr<UE::SequenceNavigator::FNavigationToolFilter> UNavigationToolFilterMenuContext::GetFilter() const
```

Возвращает результат WeakFilter.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает WeakFilter.Pin()
```

<a id="sym-325290"></a>

## UNavigationToolItemMenuContext::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolItemMenuContext.h, строка 25 · function

```
void UNavigationToolItemMenuContext::Init(const TWeakPtr<UE::SequenceNavigator::INavigationTool> & InTool,const TArray<UE::Sequencer::TWeakViewModelPtr<UE::SequenceNavigator::INavigationToolItem>> & InWeakItemList)
```

AST · строки 25–30

```
28 Записывает в WeakTool значение InTool
29 Вызывает WeakItemList.Append(InWeakItemList)
```

<a id="sym-325291"></a>

## UNavigationToolItemMenuContext::GetTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolItemMenuContext.h, строка 32 · function

```
TSharedPtr<UE::SequenceNavigator::INavigationTool> UNavigationToolItemMenuContext::GetTool() const
```

Возвращает результат WeakTool.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает WeakTool.Pin()
```

<a id="sym-325292"></a>

## UNavigationToolItemMenuContext::GetItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Menus/NavigationToolItemMenuContext.h, строка 37 · function

```
TConstArrayView<UE::Sequencer::TWeakViewModelPtr<UE::SequenceNavigator::INavigationToolItem>> UNavigationToolItemMenuContext::GetItems() const
```

AST · строки 37–40

```
39 Возвращает WeakItemList
```

<a id="sym-325293"></a>

## UE::SequenceNavigator::GetToolBarMenuName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolDefines.h, строка 23 · prototype

```
UE_API FName UE::SequenceNavigator::GetToolBarMenuName()
```

[Разбор связанной реализации](symbols-0324.md#sym-323203)

<a id="sym-325294"></a>

## UE::SequenceNavigator::GetItemContextMenuName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolDefines.h, строка 24 · prototype

```
UE_API FName UE::SequenceNavigator::GetItemContextMenuName()
```

[Разбор связанной реализации](symbols-0324.md#sym-323204)

<a id="sym-325295"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolDefines.h, строка 41 · prototype

```
ENUM_CLASS_FLAGS(ENavigationToolItemSelectionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-325296"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolDefines.h, строка 52 · prototype

```
ENUM_CLASS_FLAGS(ENavigationToolIgnoreNotifyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-325297"></a>

## UE::SequenceNavigator::FNavigationToolEditorSelection::FNavigationToolEditorSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolEditorSelection.h, строка 32 · function

```
UE::SequenceNavigator::FNavigationToolEditorSelection::FNavigationToolEditorSelection(FEditorModeTools & InModeTools,UObject * InChangedSelection=nullptr)
```

AST · строки 32–35

```
33 Инициализирует — : ModeTools(InModeTools) , ChangedSelectionWeak(InChangedSelection)
35 Пустое тело функции.
```

<a id="sym-325298"></a>

## UE::SequenceNavigator::FNavigationToolEditorSelection::IsValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolEditorSelection.h, строка 41 · function

```
bool UE::SequenceNavigator::FNavigationToolEditorSelection::IsValid() const
```

AST · строки 41–47

```
43 Возвращает !ChangedSelectionWeak.IsValid() || ChangedSelectionWeak == ModeTools.GetSelectedActors() || ChangedSelectionWeak == ModeTools.GetSelectedComponents() || ChangedSelectionWeak == ModeTools.GetSelectedObjects()
```

<a id="sym-325299"></a>

## UE::SequenceNavigator::FNavigationToolEditorSelection::GetChangedSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolEditorSelection.h, строка 49 · function

```
UObject * UE::SequenceNavigator::FNavigationToolEditorSelection::GetChangedSelection() const
```

Возвращает результат ChangedSelectionWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает ChangedSelectionWeak.Get()
```

<a id="sym-325300"></a>

## UE::SequenceNavigator::FNavigationToolEditorSelection::GetSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolEditorSelection.h, строка 53 · function

```
USelection * UE::SequenceNavigator::FNavigationToolEditorSelection::GetSelection() const
```

AST · строки 53–67

```
55 Если (TIsDerivedFrom<InObjectType, AActor>::Value)
57   Возвращает ModeTools.GetSelectedActors()
59 Иначе
59   Если (TIsDerivedFrom<InObjectType, UActorComponent>::Value)
61     Возвращает ModeTools.GetSelectedComponents()
63   Иначе
65     Возвращает ModeTools.GetSelectedObjects()
```

<a id="sym-325301"></a>

## UE::SequenceNavigator::FNavigationToolEditorSelection::GetSelectedObjects

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolEditorSelection.h, строка 73 · function

```
TArray<InObjectReturnType * > UE::SequenceNavigator::FNavigationToolEditorSelection::GetSelectedObjects() const
```

AST · строки 73–89

```
75 Объявляет — TArray<InObjectReturnType*> OutSelectedObjects;
77 Если (InSource == ENavigationToolSelectionSource::Single)
79   Записывает в OutSelectedObjects значение GetSelectedObjects<InObjectReturnType*>(GetSelection<InObjectType>())
81 Иначе
83   Операция — static_assert(InSource == ENavigationToolSelectionSource::All);
84   Вызывает OutSelectedObjects.Append(GetSelectedObjects<InObjectReturnType*>(GetSelection<AActor>()))
85   Вызывает OutSelectedObjects.Append(GetSelectedObjects<InObjectReturnType*>(GetSelection<UActorComponent>()))
86   Вызывает OutSelectedObjects.Append(GetSelectedObjects<InObjectReturnType*>(GetSelection<UObject>()))
88 Возвращает OutSelectedObjects
```

<a id="sym-325302"></a>

## UE::SequenceNavigator::FNavigationToolEditorSelection::GetSelectedObjects

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolEditorSelection.h, строка 93 · function

```
TArray<InElementType> UE::SequenceNavigator::FNavigationToolEditorSelection::GetSelectedObjects(USelection * InSelection) const
```

AST · строки 93–102

```
95 Если (!ensure(InSelection))
97   Возвращает TArray<InElementType>()
99 Объявляет — TArray<InElementType> OutSelectedObjects;
100 Вызывает InSelection->GetSelectedObjects(OutSelectedObjects)
101 Возвращает OutSelectedObjects
```

<a id="sym-325303"></a>

## UE::SequenceNavigator::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 24 · prototype

```
UE::SequenceNavigator::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnNavigationToolProvidersChanged,const FName,const TSharedRef<FNavigationToolProvider> &,const ENavigationToolProvidersChangeType)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNavigationToolProvidersChanged,const FName,const TSharedRef<FNavigationToolProvider> &,const ENavigationToolProvidersChangeType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-325304"></a>

## UE::SequenceNavigator::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 30 · prototype

```
UE::SequenceNavigator::DECLARE_MULTICAST_DELEGATE_OneParam(FOnItemDragDropOpInitialized,FNavigationToolItemDragDropOp &)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemDragDropOpInitialized,FNavigationToolItemDragDropOp &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-325305"></a>

## UE::SequenceNavigator::FNavigationToolExtender::Get

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 41 · prototype

```
UE_API FNavigationToolExtender & UE::SequenceNavigator::FNavigationToolExtender::Get()
```

[Разбор связанной реализации](symbols-0324.md#sym-323205)

<a id="sym-325306"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FNavigationToolExtender

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 43 · prototype

```
UE::SequenceNavigator::FNavigationToolExtender::FNavigationToolExtender()
```

[Разбор связанной реализации](symbols-0324.md#sym-323206)

<a id="sym-325307"></a>

## UE::SequenceNavigator::FNavigationToolExtender::~FNavigationToolExtender

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 44 · prototype

```
UE::SequenceNavigator::FNavigationToolExtender::~FNavigationToolExtender()
```

[Разбор связанной реализации](symbols-0324.md#sym-323207)

<a id="sym-325308"></a>

## UE::SequenceNavigator::FNavigationToolExtender::GetModularFeatureName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 46 · prototype

```
FName UE::SequenceNavigator::FNavigationToolExtender::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-0324.md#sym-323214)

<a id="sym-325309"></a>

## UE::SequenceNavigator::FNavigationToolExtender::GetToolInstanceId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 55 · prototype

```
UE_API FName UE::SequenceNavigator::FNavigationToolExtender::GetToolInstanceId(const ISequencer & InSequencer)
```

[Разбор связанной реализации](symbols-0324.md#sym-323215)

Комментарий исходника

```
Retrieves the unique name for the provided Sequencer instance.
The Navigation Tool instance name is based on its associated sequencer settings
object name. This provides a unique instance name for each Sequencer type.
@param InSequencer The Sequencer instance for which the name is being retrieved.
@return The name of the Navigation Tool instance if available; otherwise, NAME_None.
```

<a id="sym-325310"></a>

## UE::SequenceNavigator::FNavigationToolExtender::GetToolInstanceId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 56 · prototype

```
UE_API FName UE::SequenceNavigator::FNavigationToolExtender::GetToolInstanceId(const INavigationTool & InTool)
```

[Разбор связанной реализации](symbols-0324.md#sym-323216)

<a id="sym-325311"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindNavigationTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 59 · prototype

```
UE_API TSharedPtr<INavigationTool> UE::SequenceNavigator::FNavigationToolExtender::FindNavigationTool(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0324.md#sym-323217)

Комментарий исходника

```
Find the Navigation Tool instance associated with the given Sequencer instance
```

<a id="sym-325312"></a>

## UE::SequenceNavigator::FNavigationToolExtender::RegisterToolProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 69 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolExtender::RegisterToolProvider(const TSharedRef<ISequencer> & InSequencer,const TSharedRef<FNavigationToolProvider> & InProvider)
```

[Разбор связанной реализации](symbols-0324.md#sym-323218)

Комментарий исходника

```
Registers a Navigation Tool provider for a specified Navigation Tool instance.
This method ensures that the provider is associated with the given tool and replaces any
existing provider with the same identifier, if one exists.
@param InSequencer The Sequencer instance to create the Navigation Tool instance for.
@param InProvider The Navigation Tool provider being registered.
@return True if the provider was successfully registered, false otherwise.
```

<a id="sym-325313"></a>

## UE::SequenceNavigator::FNavigationToolExtender::UnregisterToolProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 78 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolExtender::UnregisterToolProvider(const FName InToolId,const FName InProviderId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323219)

Комментарий исходника

```
Unregisters a Navigation Tool provider associated with a specific instance and identifier.
@param InToolId The Id of the Navigation Tool from which the provider needs to be unregistered.
@param InProviderId The identifier of the provider to be unregistered.
@return True if the provider was successfully unregistered; false otherwise.
```

<a id="sym-325314"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindToolProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 81 · prototype

```
UE_API TSharedPtr<FNavigationToolProvider> UE::SequenceNavigator::FNavigationToolExtender::FindToolProvider(const FName InToolId,const FName InProviderId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323221)

<a id="sym-325315"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindToolProviders

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 89 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolExtender::FindToolProviders(const FName InToolId,TSet<TSharedRef<FNavigationToolProvider>> & OutProviders)
```

[Разбор связанной реализации](symbols-0324.md#sym-323222)

Комментарий исходника

```
Finds the tool providers associated with the given Navigation Tool instance.
@param InToolId The Navigation Tool Id for which to find associated providers.
@param OutProviders A set that will be populated with the found tool providers as weak pointers.
@return True if tool providers were found and populated into OutProviders; otherwise, false.
```

<a id="sym-325316"></a>

## UE::SequenceNavigator::FNavigationToolExtender::ForEachProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 98 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolExtender::ForEachProvider(const TFunction<bool (const FName InToolId,const TSharedRef<FNavigationToolProvider> & InProvider)> & InPredicate)
```

[Разбор связанной реализации](symbols-0324.md#sym-323223)

Комментарий исходника

```
Iterates over each Navigation Tool provider and executes the predicate function.
The provided predicate function determines whether the iteration continues or stops.
@param InPredicate A function that accepts a reference to an INavigationTool and a shared reference
                   to FNavigationToolProvider. Should return true to continue iteration or false to stop.
```

<a id="sym-325317"></a>

## UE::SequenceNavigator::FNavigationToolExtender::ForEachToolProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 109 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolExtender::ForEachToolProvider(const FName InToolId,const TFunction<bool (const TSharedRef<FNavigationToolProvider> & InProvider)> & InPredicate)
```

[Разбор связанной реализации](symbols-0324.md#sym-323224)

Комментарий исходника

```
Iterates over each Navigation Tool provider and executes the predicate function associated with the given
Navigation Tool instance. The iteration is controlled by the provided predicate function, which determines
whether it continues or stops.
@param InToolId The Navigation Tool Id whose providers are to be iterated over.
@param InPredicate A predicate function that takes a shared reference to a Navigation Tool provider as input.
                   The function should return true to continue iteration or false to stop it.
```

<a id="sym-325318"></a>

## UE::SequenceNavigator::FNavigationToolExtender::OnProvidersChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 113 · function

```
FOnNavigationToolProvidersChanged & UE::SequenceNavigator::FNavigationToolExtender::OnProvidersChanged()
```

Границы Ctags · строки 113–116

```
115 Возвращает Get().ProvidersChangedDelegate
```

<a id="sym-325319"></a>

## UE::SequenceNavigator::FNavigationToolExtender::OnItemDragDropOpInitialized

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 119 · function

```
FOnItemDragDropOpInitialized & UE::SequenceNavigator::FNavigationToolExtender::OnItemDragDropOpInitialized()
```

Границы Ctags · строки 119–122

```
121 Возвращает Get().ItemDragDropOpInitializedDelegate
```

<a id="sym-325320"></a>

## UE::SequenceNavigator::FNavigationToolExtender::GetItemProxyRegistry

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 124 · function

```
FNavigationToolItemProxyRegistry & UE::SequenceNavigator::FNavigationToolExtender::GetItemProxyRegistry()
```

Границы Ctags · строки 124–127

```
126 Возвращает Get().ItemProxyRegistry
```

<a id="sym-325321"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindOverrideIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 134 · prototype

```
UE_API FSlateIcon UE::SequenceNavigator::FNavigationToolExtender::FindOverrideIcon(const FNavigationToolViewModelPtr & InItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323230)

Комментарий исходника

```
Get the custom icon for the item if a customization for it exists.
@param InItem The item to find the icon of
@return The custom icon for the item if a customization is found, FSlateIcon() otherwise
```

<a id="sym-325322"></a>

## UE::SequenceNavigator::FNavigationToolExtender::AnyProviderSupportsSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 136 · prototype

```
bool UE::SequenceNavigator::FNavigationToolExtender::AnyProviderSupportsSequencer(const FName InToolId,const ISequencer & InSequencer)
```

[Разбор связанной реализации](symbols-0324.md#sym-323228)

<a id="sym-325323"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindToolProviders

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 156 · prototype

```
TSet<TSharedRef<FNavigationToolProvider>> * UE::SequenceNavigator::FNavigationToolExtender::FindToolProviders(const FName InToolId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323220)

<a id="sym-325324"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FindOrAddToolInstance_Internal

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 158 · prototype

```
FNavigationToolInstance * UE::SequenceNavigator::FNavigationToolExtender::FindOrAddToolInstance_Internal(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0324.md#sym-323208)

<a id="sym-325325"></a>

## UE::SequenceNavigator::FNavigationToolExtender::OnSequencerCreated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 160 · prototype

```
void UE::SequenceNavigator::FNavigationToolExtender::OnSequencerCreated(const TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0324.md#sym-323211)

<a id="sym-325326"></a>

## UE::SequenceNavigator::FNavigationToolExtender::OnSequencerActivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 161 · prototype

```
void UE::SequenceNavigator::FNavigationToolExtender::OnSequencerActivated(const FName InToolId,FMovieSceneSequenceIDRef InSequenceId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323212)

<a id="sym-325327"></a>

## UE::SequenceNavigator::FNavigationToolExtender::OnSequencerClosed

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 162 · prototype

```
void UE::SequenceNavigator::FNavigationToolExtender::OnSequencerClosed(const FName InToolId,const TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0324.md#sym-323213)

<a id="sym-325328"></a>

## UE::SequenceNavigator::FNavigationToolExtender::RegisterOverridenIcon_Internal

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 164 · prototype

```
void UE::SequenceNavigator::FNavigationToolExtender::RegisterOverridenIcon_Internal(const Sequencer::FViewModelTypeID & InItemTypeId,const TSharedRef<INavigationToolIconCustomization> & InIconCustomization)
```

[Разбор связанной реализации](symbols-0324.md#sym-323231)

<a id="sym-325329"></a>

## UE::SequenceNavigator::FNavigationToolExtender::UnregisterOverriddenIcon_Internal

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 165 · prototype

```
void UE::SequenceNavigator::FNavigationToolExtender::UnregisterOverriddenIcon_Internal(const Sequencer::FViewModelTypeID & InItemTypeId,const FName & InSpecializationIdentifier)
```

[Разбор связанной реализации](symbols-0324.md#sym-323232)

<a id="sym-325330"></a>

## UE::SequenceNavigator::FNavigationToolExtender::GetCustomizationForItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 172 · prototype

```
TSharedPtr<INavigationToolIconCustomization> UE::SequenceNavigator::FNavigationToolExtender::GetCustomizationForItem(const FNavigationToolViewModelPtr & InItem) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323233)

Комментарий исходника

```
Get the customization for the given item if any.
@param InItem Item to search the customization for.
@return The customization for the item if any; nullptr otherwise.
```

<a id="sym-325331"></a>

## UE::SequenceNavigator::FNavigationToolExtender::AddSequencerToolBarExtension

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 176 · prototype

```
void UE::SequenceNavigator::FNavigationToolExtender::AddSequencerToolBarExtension(const FNavigationToolInstance & InToolInstance)
```

[Разбор связанной реализации](symbols-0324.md#sym-323225)

<a id="sym-325332"></a>

## UE::SequenceNavigator::FNavigationToolExtender::RemoveSequencerToolBarExtension

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 177 · prototype

```
void UE::SequenceNavigator::FNavigationToolExtender::RemoveSequencerToolBarExtension(const FNavigationToolInstance & InToolInstance)
```

[Разбор связанной реализации](symbols-0324.md#sym-323227)

<a id="sym-325333"></a>

## UE::SequenceNavigator::FNavigationToolExtender::FIconCustomizationKey::operator ==

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 198 · function

```
bool UE::SequenceNavigator::FNavigationToolExtender::FIconCustomizationKey::operator ==(const FIconCustomizationKey & InOther) const
```

AST · строки 198–202

```
200 Возвращает ItemTypeId == InOther.ItemTypeId && CustomizationSpecializationIdentifier == InOther.CustomizationSpecializationIdentifier
```

<a id="sym-325334"></a>

## UE::SequenceNavigator::FNavigationToolExtender::GetTypeHash

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolExtender.h, строка 204 · function

```
uint32 UE::SequenceNavigator::FNavigationToolExtender::GetTypeHash(const FIconCustomizationKey & InCustomizationKey)
```

AST · строки 204–208

```
206 Возвращает HashCombine(GetTypeHash(InCustomizationKey.ItemTypeId) , GetTypeHash(InCustomizationKey.CustomizationSpecializationIdentifier))
```

<a id="sym-325335"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::FNavigationToolScopedSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 31 · prototype

```
UE::SequenceNavigator::FNavigationToolScopedSelection::FNavigationToolScopedSelection(ISequencer & InSequencer,ENavigationToolScopedSelectionPurpose InPurpose=ENavigationToolScopedSelectionPurpose::Read)
```

[Разбор связанной реализации](symbols-0324.md#sym-323234)

<a id="sym-325336"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::~FNavigationToolScopedSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 34 · prototype

```
UE::SequenceNavigator::FNavigationToolScopedSelection::~FNavigationToolScopedSelection()
```

[Разбор связанной реализации](symbols-0324.md#sym-323235)

<a id="sym-325337"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 36 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolScopedSelection::Select(const FGuid & InObjectGuid)
```

[Разбор связанной реализации](symbols-0324.md#sym-323236)

<a id="sym-325338"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 37 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolScopedSelection::Select(UMovieSceneSection * const InSection)
```

[Разбор связанной реализации](symbols-0324.md#sym-323237)

<a id="sym-325339"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 38 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolScopedSelection::Select(UMovieSceneTrack * const InTrack)
```

[Разбор связанной реализации](symbols-0324.md#sym-323238)

<a id="sym-325340"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 39 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolScopedSelection::Select(UMovieSceneSequence * const InSequence,const int32 InMarkedFrameIndex)
```

[Разбор связанной реализации](symbols-0324.md#sym-323239)

<a id="sym-325341"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 42 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected(const UObject * const InObject) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323240)

<a id="sym-325342"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 43 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected(const FGuid & InObjectGuid) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323241)

<a id="sym-325343"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 44 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected(UMovieSceneSection * const InSection) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323242)

<a id="sym-325344"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 45 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected(UMovieSceneTrack * const InTrack) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323243)

<a id="sym-325345"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 46 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolScopedSelection::IsSelected(UMovieSceneSequence * const InSequence,const int32 InMarkedFrameIndex) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323244)

<a id="sym-325346"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 49 · prototype

```
UE_API ISequencer & UE::SequenceNavigator::FNavigationToolScopedSelection::GetSequencer() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323246)

<a id="sym-325347"></a>

## UE::SequenceNavigator::FNavigationToolScopedSelection::SyncSelections

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolScopedSelection.h, строка 52 · prototype

```
void UE::SequenceNavigator::FNavigationToolScopedSelection::SyncSelections()
```

[Разбор связанной реализации](symbols-0324.md#sym-323245)

<a id="sym-325348"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 23 · prototype

```
ENUM_CLASS_FLAGS(ENavigationToolItemViewMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-325349"></a>

## FNavigationToolColumnView::FNavigationToolColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 30 · prototype

```
FNavigationToolColumnView::FNavigationToolColumnView()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-325350"></a>

## FNavigationToolColumnView::FNavigationToolColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 31 · function

```
FNavigationToolColumnView::FNavigationToolColumnView(const FText & InViewName)
```

AST · строки 31–33

```
32 Инициализирует — : ViewName(InViewName)
33 Пустое тело функции.
```

<a id="sym-325351"></a>

## FNavigationToolColumnView::operator ==

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 41 · function

```
bool FNavigationToolColumnView::operator ==(const FNavigationToolColumnView & InOtherView) const
```

Возвращает результат ViewName.EqualTo с аргументами InOtherView.ViewName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает ViewName.EqualTo(InOtherView.ViewName)
```

<a id="sym-325352"></a>

## GetTypeHash

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 46 · function

```
uint32 GetTypeHash(const FNavigationToolColumnView & InOtherView)
```

AST · строки 46–49

```
48 Возвращает GetTypeHash(InOtherView.ViewName.ToString())
```

<a id="sym-325353"></a>

## UNavigationToolSettings::OpenEditorSettings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 58 · prototype

```
void UNavigationToolSettings::OpenEditorSettings()
```

[Разбор связанной реализации](symbols-0324.md#sym-323248)

<a id="sym-325354"></a>

## UNavigationToolSettings::UNavigationToolSettings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 60 · prototype

```
UNavigationToolSettings::UNavigationToolSettings()
```

[Разбор связанной реализации](symbols-0324.md#sym-323247)

<a id="sym-325355"></a>

## UNavigationToolSettings::ShouldApplyDefaultColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 62 · prototype

```
bool UNavigationToolSettings::ShouldApplyDefaultColumnView() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323260)

<a id="sym-325356"></a>

## UNavigationToolSettings::SetApplyDefaultColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 63 · prototype

```
void UNavigationToolSettings::SetApplyDefaultColumnView(const bool bInApplyDefaultColumnView)
```

[Разбор связанной реализации](symbols-0324.md#sym-323261)

<a id="sym-325357"></a>

## UNavigationToolSettings::ShouldUseShortNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 65 · prototype

```
bool UNavigationToolSettings::ShouldUseShortNames() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323258)

<a id="sym-325358"></a>

## UNavigationToolSettings::SetUseShortNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 66 · prototype

```
void UNavigationToolSettings::SetUseShortNames(const bool bInUseShortNames)
```

[Разбор связанной реализации](symbols-0324.md#sym-323259)

<a id="sym-325359"></a>

## UNavigationToolSettings::ShouldUseMutedHierarchy

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 68 · prototype

```
bool UNavigationToolSettings::ShouldUseMutedHierarchy() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323249)

<a id="sym-325360"></a>

## UNavigationToolSettings::SetUseMutedHierarchy

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 69 · prototype

```
void UNavigationToolSettings::SetUseMutedHierarchy(const bool bInUseMutedHierarchy)
```

[Разбор связанной реализации](symbols-0324.md#sym-323250)

<a id="sym-325361"></a>

## UNavigationToolSettings::ShouldAutoExpandToSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 71 · prototype

```
bool UNavigationToolSettings::ShouldAutoExpandToSelection() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323251)

<a id="sym-325362"></a>

## UNavigationToolSettings::SetAutoExpandToSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 72 · prototype

```
void UNavigationToolSettings::SetAutoExpandToSelection(const bool bInAutoExpandToSelection)
```

[Разбор связанной реализации](symbols-0324.md#sym-323252)

<a id="sym-325363"></a>

## UNavigationToolSettings::ShouldAlwaysShowLockState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 74 · prototype

```
bool UNavigationToolSettings::ShouldAlwaysShowLockState() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323253)

<a id="sym-325364"></a>

## UNavigationToolSettings::SetAlwaysShowLockState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 75 · prototype

```
void UNavigationToolSettings::SetAlwaysShowLockState(const bool bInAlwaysShowLockState)
```

[Разбор связанной реализации](symbols-0324.md#sym-323254)

<a id="sym-325365"></a>

## UNavigationToolSettings::GetItemDefaultViewMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 77 · prototype

```
ENavigationToolItemViewMode UNavigationToolSettings::GetItemDefaultViewMode() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323262)

<a id="sym-325366"></a>

## UNavigationToolSettings::GetItemProxyViewMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 78 · prototype

```
ENavigationToolItemViewMode UNavigationToolSettings::GetItemProxyViewMode() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323263)

<a id="sym-325367"></a>

## UNavigationToolSettings::ToggleViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 80 · prototype

```
void UNavigationToolSettings::ToggleViewModeSupport(ENavigationToolItemViewMode & InOutViewMode,const ENavigationToolItemViewMode InFlags)
```

[Разбор связанной реализации](symbols-0324.md#sym-323255)

<a id="sym-325368"></a>

## UNavigationToolSettings::ToggleItemDefaultViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 81 · prototype

```
void UNavigationToolSettings::ToggleItemDefaultViewModeSupport(const ENavigationToolItemViewMode InFlags)
```

[Разбор связанной реализации](symbols-0324.md#sym-323256)

<a id="sym-325369"></a>

## UNavigationToolSettings::ToggleItemProxyViewModeSupport

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 82 · prototype

```
void UNavigationToolSettings::ToggleItemProxyViewModeSupport(const ENavigationToolItemViewMode InFlags)
```

[Разбор связанной реализации](symbols-0324.md#sym-323257)

<a id="sym-325370"></a>

## UNavigationToolSettings::GetCustomColumnViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 84 · function

```
TSet<FNavigationToolColumnView> & UNavigationToolSettings::GetCustomColumnViews()
```

Границы Ctags · строки 84–84

```
84 Возвращает CustomColumnViews
```

<a id="sym-325371"></a>

## UNavigationToolSettings::FindCustomColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 85 · prototype

```
FNavigationToolColumnView * UNavigationToolSettings::FindCustomColumnView(const FText & InColumnViewName)
```

[Разбор связанной реализации](symbols-0324.md#sym-323264)

<a id="sym-325372"></a>

## UNavigationToolSettings::GetEnabledBuiltInFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 87 · function

```
const TSet<FName> & UNavigationToolSettings::GetEnabledBuiltInFilters() const
```

Границы Ctags · строки 87–87

```
87 Возвращает EnabledBuiltInFilters
```

<a id="sym-325373"></a>

## UNavigationToolSettings::SetBuiltInFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 88 · prototype

```
void UNavigationToolSettings::SetBuiltInFilterEnabled(const FName InFilterName,const bool bInEnabled)
```

[Разбор связанной реализации](symbols-0324.md#sym-323265)

<a id="sym-325374"></a>

## UNavigationToolSettings::FindOrAddFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 90 · prototype

```
FSequencerFilterBarConfig & UNavigationToolSettings::FindOrAddFilterBar(const FName InIdentifier,const bool bInSaveConfig)
```

[Разбор связанной реализации](symbols-0324.md#sym-323266)

<a id="sym-325375"></a>

## UNavigationToolSettings::FindFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 91 · prototype

```
FSequencerFilterBarConfig * UNavigationToolSettings::FindFilterBar(const FName InIdentifier)
```

[Разбор связанной реализации](symbols-0324.md#sym-323267)

<a id="sym-325376"></a>

## UNavigationToolSettings::RemoveFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 92 · prototype

```
bool UNavigationToolSettings::RemoveFilterBar(const FName InIdentifier)
```

[Разбор связанной реализации](symbols-0324.md#sym-323268)

<a id="sym-325377"></a>

## UNavigationToolSettings::ShouldAutoExpandNodesOnFilterPass

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 94 · prototype

```
bool UNavigationToolSettings::ShouldAutoExpandNodesOnFilterPass() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323269)

<a id="sym-325378"></a>

## UNavigationToolSettings::SetAutoExpandNodesOnFilterPass

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 95 · prototype

```
void UNavigationToolSettings::SetAutoExpandNodesOnFilterPass(const bool bInAutoExpand)
```

[Разбор связанной реализации](symbols-0324.md#sym-323270)

<a id="sym-325379"></a>

## UNavigationToolSettings::ShouldUseFilterSubmenusForCategories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 97 · prototype

```
bool UNavigationToolSettings::ShouldUseFilterSubmenusForCategories() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323271)

<a id="sym-325380"></a>

## UNavigationToolSettings::SetUseFilterSubmenusForCategories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 98 · prototype

```
void UNavigationToolSettings::SetUseFilterSubmenusForCategories(const bool bInUseFilterSubmenusForCategories)
```

[Разбор связанной реализации](symbols-0324.md#sym-323272)

<a id="sym-325381"></a>

## UNavigationToolSettings::IsFilterBarVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 100 · prototype

```
bool UNavigationToolSettings::IsFilterBarVisible() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323273)

<a id="sym-325382"></a>

## UNavigationToolSettings::SetFilterBarVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 101 · prototype

```
void UNavigationToolSettings::SetFilterBarVisible(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0324.md#sym-323274)

<a id="sym-325383"></a>

## UNavigationToolSettings::GetFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 103 · prototype

```
EFilterBarLayout UNavigationToolSettings::GetFilterBarLayout() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323275)

<a id="sym-325384"></a>

## UNavigationToolSettings::SetFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 104 · prototype

```
void UNavigationToolSettings::SetFilterBarLayout(const EFilterBarLayout InLayout)
```

[Разбор связанной реализации](symbols-0324.md#sym-323276)

<a id="sym-325385"></a>

## UNavigationToolSettings::GetLastFilterBarSizeCoefficient

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 106 · prototype

```
float UNavigationToolSettings::GetLastFilterBarSizeCoefficient() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323277)

<a id="sym-325386"></a>

## UNavigationToolSettings::SetLastFilterBarSizeCoefficient

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 107 · prototype

```
void UNavigationToolSettings::SetLastFilterBarSizeCoefficient(const float bInSizeCoefficient,const bool bInSaveConfig)
```

[Разбор связанной реализации](symbols-0324.md#sym-323278)

<a id="sym-325387"></a>

## UNavigationToolSettings::ShouldSyncSelectionToNavigationTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 109 · prototype

```
bool UNavigationToolSettings::ShouldSyncSelectionToNavigationTool() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323279)

<a id="sym-325388"></a>

## UNavigationToolSettings::SetSyncSelectionToNavigationTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 110 · prototype

```
void UNavigationToolSettings::SetSyncSelectionToNavigationTool(const bool bInSync,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-0324.md#sym-323280)

<a id="sym-325389"></a>

## UNavigationToolSettings::ShouldSyncSelectionToSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 112 · prototype

```
bool UNavigationToolSettings::ShouldSyncSelectionToSequencer() const
```

[Разбор связанной реализации](symbols-0324.md#sym-323281)

<a id="sym-325390"></a>

## UNavigationToolSettings::SetSyncSelectionToSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolSettings.h, строка 113 · prototype

```
void UNavigationToolSettings::SetSyncSelectionToSequencer(const bool bInSync,const bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-0324.md#sym-323282)

<a id="sym-325391"></a>

## FNavigationToolStyle::Get

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolStyle.h, строка 10 · function

```
FNavigationToolStyle & FNavigationToolStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FNavigationToolStyle Instance;
13 Возвращает Instance
```

<a id="sym-325392"></a>

## FNavigationToolStyle::FNavigationToolStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/NavigationToolStyle.h, строка 16 · prototype

```
FNavigationToolStyle::FNavigationToolStyle()
```

[Разбор связанной реализации](symbols-0324.md#sym-323283)

<a id="sym-325393"></a>

## UE::SequenceNavigator::INavigationToolProvider::~INavigationToolProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 32 · prototype

```
UE::SequenceNavigator::INavigationToolProvider::~INavigationToolProvider()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-325394"></a>

## UE::SequenceNavigator::INavigationToolProvider::GetIdentifier

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 35 · prototype

```
FName UE::SequenceNavigator::INavigationToolProvider::GetIdentifier() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-325395"></a>

## UE::SequenceNavigator::INavigationToolProvider::GetSupportedSequenceClasses

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 38 · prototype

```
TSet<TSubclassOf<UMovieSceneSequence>> UE::SequenceNavigator::INavigationToolProvider::GetSupportedSequenceClasses() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-325396"></a>

## UE::SequenceNavigator::INavigationToolProvider::GetSaveState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 41 · prototype

```
FNavigationToolSaveState * UE::SequenceNavigator::INavigationToolProvider::GetSaveState(const INavigationTool & InTool) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-325397"></a>

## UE::SequenceNavigator::INavigationToolProvider::SetSaveState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 44 · prototype

```
void UE::SequenceNavigator::INavigationToolProvider::SetSaveState(const INavigationTool & InTool,const FNavigationToolSaveState & InSaveState) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-325398"></a>

## UE::SequenceNavigator::INavigationToolProvider::OnActivate

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 47 · function

```
void UE::SequenceNavigator::INavigationToolProvider::OnActivate()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-325399"></a>

## UE::SequenceNavigator::INavigationToolProvider::OnDeactivate

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 50 · function

```
void UE::SequenceNavigator::INavigationToolProvider::OnDeactivate()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-325400"></a>

## UE::SequenceNavigator::INavigationToolProvider::BindCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 52 · function

```
void UE::SequenceNavigator::INavigationToolProvider::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-325401"></a>

## UE::SequenceNavigator::INavigationToolProvider::OnExtendColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 59 · function

```
void UE::SequenceNavigator::INavigationToolProvider::OnExtendColumns(FNavigationToolColumnExtender & OutExtender)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-325402"></a>

## UE::SequenceNavigator::INavigationToolProvider::OnExtendColumnViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 66 · function

```
void UE::SequenceNavigator::INavigationToolProvider::OnExtendColumnViews(TSet<FNavigationToolColumnView> & OutColumnViews)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-325403"></a>

## UE::SequenceNavigator::INavigationToolProvider::OnExtendItemChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 76 · function

```
void UE::SequenceNavigator::INavigationToolProvider::OnExtendItemChildren(INavigationTool & InTool,const FNavigationToolViewModelPtr & InParentItem,TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 76–79

```
79 Пустое тело функции.
```

<a id="sym-325404"></a>

## UE::SequenceNavigator::INavigationToolProvider::OnExtendItemProxiesForItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 88 · function

```
void UE::SequenceNavigator::INavigationToolProvider::OnExtendItemProxiesForItem(INavigationTool & InTool,const FNavigationToolViewModelPtr & InItem,TArray<TSharedPtr<FNavigationToolItemProxy>> & OutItemProxies)
```

AST · строки 88–90

```
90 Пустое тело функции.
```

<a id="sym-325405"></a>

## UE::SequenceNavigator::INavigationToolProvider::OnExtendBuiltInFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 97 · function

```
void UE::SequenceNavigator::INavigationToolProvider::OnExtendBuiltInFilters(TArray<FNavigationToolBuiltInFilterParams> & OutFilterParams)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-325406"></a>

## UE::SequenceNavigator::INavigationToolProvider::ShouldLockTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 100 · prototype

```
bool UE::SequenceNavigator::INavigationToolProvider::ShouldLockTool() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-325407"></a>

## UE::SequenceNavigator::INavigationToolProvider::ShouldHideItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 103 · prototype

```
bool UE::SequenceNavigator::INavigationToolProvider::ShouldHideItem(const FNavigationToolViewModelPtr & InItem) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-325408"></a>

## UE::SequenceNavigator::INavigationToolProvider::GetDefaultColumnView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 106 · function

```
FText UE::SequenceNavigator::INavigationToolProvider::GetDefaultColumnView() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает FText::GetEmpty()
```

<a id="sym-325409"></a>

## UE::SequenceNavigator::INavigationToolProvider::OnToolItemCanAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 109 · prototype

```
TOptional<EItemDropZone> UE::SequenceNavigator::INavigationToolProvider::OnToolItemCanAcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-325410"></a>

## UE::SequenceNavigator::INavigationToolProvider::OnToolItemAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 114 · prototype

```
FReply UE::SequenceNavigator::INavigationToolProvider::OnToolItemAcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-325411"></a>

## UE::SequenceNavigator::INavigationToolProvider::UpdateItemIdContexts

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 118 · prototype

```
void UE::SequenceNavigator::INavigationToolProvider::UpdateItemIdContexts(const INavigationTool & InTool)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-325412"></a>

## UE::SequenceNavigator::INavigationToolProvider::NotifyToolItemRenamed

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 121 · function

```
void UE::SequenceNavigator::INavigationToolProvider::NotifyToolItemRenamed(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-325413"></a>

## UE::SequenceNavigator::INavigationToolProvider::NotifyToolItemDeleted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/INavigationToolProvider.h, строка 124 · function

```
void UE::SequenceNavigator::INavigationToolProvider::NotifyToolItemDeleted(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-325414"></a>

## UE::SequenceNavigator::FNavigationToolProvider::OnExtendColumnViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 27 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolProvider::OnExtendColumnViews(TSet<FNavigationToolColumnView> & OutColumnViews)
```

[Разбор связанной реализации](symbols-0324.md#sym-323608)

<a id="sym-325415"></a>

## UE::SequenceNavigator::FNavigationToolProvider::OnExtendBuiltInFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 28 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolProvider::OnExtendBuiltInFilters(TArray<FNavigationToolBuiltInFilterParams> & OutFilterParams)
```

[Разбор связанной реализации](symbols-0324.md#sym-323609)

<a id="sym-325416"></a>

## UE::SequenceNavigator::FNavigationToolProvider::ShouldLockTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 30 · function

```
bool UE::SequenceNavigator::FNavigationToolProvider::ShouldLockTool() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-325417"></a>

## UE::SequenceNavigator::FNavigationToolProvider::ShouldHideItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 31 · function

```
bool UE::SequenceNavigator::FNavigationToolProvider::ShouldHideItem(const FNavigationToolViewModelPtr & InItem) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-325418"></a>

## UE::SequenceNavigator::FNavigationToolProvider::UpdateItemIdContexts

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 33 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolProvider::UpdateItemIdContexts(const INavigationTool & InTool)
```

[Разбор связанной реализации](symbols-0324.md#sym-323610)

<a id="sym-325419"></a>

## UE::SequenceNavigator::FNavigationToolProvider::OnToolItemCanAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 35 · prototype

```
UE_API TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolProvider::OnToolItemCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323613)

<a id="sym-325420"></a>

## UE::SequenceNavigator::FNavigationToolProvider::OnToolItemAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 36 · prototype

```
UE_API FReply UE::SequenceNavigator::FNavigationToolProvider::OnToolItemAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

[Разбор связанной реализации](symbols-0324.md#sym-323614)

<a id="sym-325421"></a>

## UE::SequenceNavigator::FNavigationToolProvider::GetViewSaveState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 41 · prototype

```
FNavigationToolViewSaveState * UE::SequenceNavigator::FNavigationToolProvider::GetViewSaveState(const INavigationTool & InTool,const int32 InToolViewId) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323611)

Комментарий исходника

```
@return Editor only saved data for a specific view
```

<a id="sym-325422"></a>

## UE::SequenceNavigator::FNavigationToolProvider::EnsureToolViewCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 44 · prototype

```
void UE::SequenceNavigator::FNavigationToolProvider::EnsureToolViewCount(const INavigationTool & InTool,const int32 InToolViewId)
```

[Разбор связанной реализации](symbols-0324.md#sym-323612)

Комментарий исходника

```
Ensure saved editor only data contains an entry for a specific view, creating it if necessary
```

<a id="sym-325423"></a>

## UE::SequenceNavigator::FNavigationToolProvider::IsSequenceSupported

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 46 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolProvider::IsSequenceSupported(UMovieSceneSequence * const InSequence) const
```

[Разбор связанной реализации](symbols-0324.md#sym-323619)

<a id="sym-325424"></a>

## UE::SequenceNavigator::FNavigationToolProvider::Activate

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 52 · prototype

```
void UE::SequenceNavigator::FNavigationToolProvider::Activate(FNavigationTool & InTool)
```

[Разбор связанной реализации](symbols-0324.md#sym-323615)

<a id="sym-325425"></a>

## UE::SequenceNavigator::FNavigationToolProvider::Deactivate

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 53 · prototype

```
void UE::SequenceNavigator::FNavigationToolProvider::Deactivate(FNavigationTool & InTool)
```

[Разбор связанной реализации](symbols-0324.md#sym-323617)

<a id="sym-325426"></a>

## UE::SequenceNavigator::FNavigationToolProvider::SaveState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 55 · prototype

```
void UE::SequenceNavigator::FNavigationToolProvider::SaveState(FNavigationTool & InTool)
```

[Разбор связанной реализации](symbols-0324.md#sym-323620)

<a id="sym-325427"></a>

## UE::SequenceNavigator::FNavigationToolProvider::LoadState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 56 · prototype

```
void UE::SequenceNavigator::FNavigationToolProvider::LoadState(FNavigationTool & InTool)
```

[Разбор связанной реализации](symbols-0324.md#sym-323622)

<a id="sym-325428"></a>

## UE::SequenceNavigator::FNavigationToolProvider::SaveSerializedTree

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 58 · prototype

```
void UE::SequenceNavigator::FNavigationToolProvider::SaveSerializedTree(FNavigationTool & InTool,const bool bInResetTree)
```

[Разбор связанной реализации](symbols-0324.md#sym-323624)

<a id="sym-325429"></a>

## UE::SequenceNavigator::FNavigationToolProvider::SaveSerializedTreeRecursive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 60 · prototype

```
void UE::SequenceNavigator::FNavigationToolProvider::SaveSerializedTreeRecursive(const FNavigationToolViewModelPtr & InParentItem,FNavigationToolSerializedTree & InSerializedTree)
```

[Разбор связанной реализации](symbols-0324.md#sym-323625)

<a id="sym-325430"></a>

## UE::SequenceNavigator::FNavigationToolProvider::LoadSerializedTree

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 63 · prototype

```
void UE::SequenceNavigator::FNavigationToolProvider::LoadSerializedTree(const FNavigationToolViewModelPtr & InParentItem,FNavigationToolSerializedTree * const InSerializedTree)
```

[Разбор связанной реализации](symbols-0324.md#sym-323626)

<a id="sym-325431"></a>

## UE::SequenceNavigator::FNavigationToolProvider::CleanupExtendedColumnViews

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Providers/NavigationToolProvider.h, строка 66 · prototype

```
void UE::SequenceNavigator::FNavigationToolProvider::CleanupExtendedColumnViews()
```

[Разбор связанной реализации](symbols-0324.md#sym-323618)

<a id="sym-325432"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Widgets/SNavigationToolTreeRow.h, строка 21 · function

```
UE::SequenceNavigator::SNavigationToolTreeRow::SLATE_BEGIN_ARGS(SNavigationToolTreeRow)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-325433"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::SLATE_ATTRIBUTE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Widgets/SNavigationToolTreeRow.h, строка 22 · prototype

```
UE::SequenceNavigator::SNavigationToolTreeRow::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-325434"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::GenerateWidgetForColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Widgets/SNavigationToolTreeRow.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolTreeRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0325.md#sym-324232)

Комментарий исходника

```
~ Begin SMultiColumnTableRow
```

<a id="sym-325435"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::GetHighlightText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Widgets/SNavigationToolTreeRow.h, строка 34 · function

```
TAttribute<FText> UE::SequenceNavigator::SNavigationToolTreeRow::GetHighlightText() const
```

AST · строки 34–34

```
34 Возвращает HighlightText
```

<a id="sym-325436"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Widgets/SNavigationToolTreeRow.h, строка 36 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTreeRow::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324233)

<a id="sym-325437"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::OnMouseButtonDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Widgets/SNavigationToolTreeRow.h, строка 37 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTreeRow::OnMouseButtonDoubleClick(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324234)

<a id="sym-325438"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::GetToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Widgets/SNavigationToolTreeRow.h, строка 39 · prototype

```
TSharedPtr<FNavigationToolView> UE::SequenceNavigator::SNavigationToolTreeRow::GetToolView() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324235)

<a id="sym-325439"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::GetStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Widgets/SNavigationToolTreeRow.h, строка 41 · function

```
const FTableRowStyle * UE::SequenceNavigator::SNavigationToolTreeRow::GetStyle() const
```

AST · строки 41–41

```
41 Возвращает Style
```

<a id="sym-325440"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::OnDefaultDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Widgets/SNavigationToolTreeRow.h, строка 44 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTreeRow::OnDefaultDrop(const FDragDropEvent & InDragDropEvent) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324236)

Комментарий исходника

```
The default reply if a row did not handle AcceptDrop
```

<a id="sym-325441"></a>

## UE::JsonArchiveInputFormatter::Private::SerializeObject

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 20 · function

```
void UE::JsonArchiveInputFormatter::Private::SerializeObject(FStructuredArchiveRecord & InRootRecord,UObject * InObject,const TFunction<bool (FProperty *)> & ShouldSkipProperty)
```

AST · строки 20–56

```
24 Если (!InObject)
26   Завершает вызов без значения
29 Объявляет — FStructuredArchiveRecord ObjectRecord = InRootRecord.EnterRecord(*InObject->GetName());
30 Объявляет — FArchive& UnderlyingArchive = InRootRecord.GetUnderlyingArchive();
32 Цикл — for (FProperty* Property = InObject->GetClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
34   Если (!Property || Property->HasAnyPropertyFlags(CPF_Transient) || (ShouldSkipProperty && ShouldSkipProperty(Property)))
36     Переходит к следующей итерации — continue;
39   Объявляет — FStructuredArchiveSlot PropertyField = InRootRecord.EnterField(*Property->GetName());
41   Цикл — for (int32 Index = 0; Index < Property->ArrayDim; ++Index)
43     Объявляет — UObject* const Archetype = InObject->GetArchetype();
45     Объявляет — void* const Data = Property->ContainerPtrToValuePtr<void>(InObject, Index);
46     Объявляет — const void* const Defaults = Property->ContainerPtrToValuePtrForDefaults<void>(Archetype->GetClass() , Archetype , Index);
51     Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Property);
52     Вызывает Property->SerializeItem(PropertyField, Data, Defaults)
```

<a id="sym-325442"></a>

## FJsonArchiveInputFormatterEx::FJsonArchiveInputFormatterEx

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 59 · function

```
FJsonArchiveInputFormatterEx::FJsonArchiveInputFormatterEx(FArchive & InInner,UObject * InRootObject,TFunction<UObject * (const FPackageIndex)> InResolveObject)
```

AST · строки 59–74

```
60 Инициализирует — : Inner(InInner) , ResolveObject(InResolveObject) , RootObject(InRootObject)
64 Вызывает Inner.SetIsTextFormat(true)
65 Записывает в Inner.ArAllowLazyLoading значение false
67 Объявляет — TSharedPtr< FJsonObject > RootJsonObject;
68 Объявляет — TSharedRef< TJsonReader<UTF8CHAR> > Reader = TJsonReaderFactory<UTF8CHAR>::Create(&InInner);
69 Вызывает ensure(FJsonSerializer::Deserialize(Reader, RootJsonObject, FJsonSerializer::EFlags::None))
70 Вызывает ValueStack.Add(MakeShared<FJsonValueObject>(RootJsonObject))
72 Вызывает ValueStack.Reserve(64)
73 Вызывает ArrayValuesRemainingStack.Reserve(64)
```

<a id="sym-325443"></a>

## FJsonArchiveInputFormatterEx::~FJsonArchiveInputFormatterEx

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 76 · function

```
FJsonArchiveInputFormatterEx::~FJsonArchiveInputFormatterEx()
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-325444"></a>

## FJsonArchiveInputFormatterEx::GetUnderlyingArchive

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 80 · function

```
FArchive & FJsonArchiveInputFormatterEx::GetUnderlyingArchive()
```

Границы Ctags · строки 80–83

```
82 Возвращает Inner
```

<a id="sym-325445"></a>

## FJsonArchiveInputFormatterEx::CreateSubtreeReader

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 85 · function

```
FStructuredArchiveFormatter * FJsonArchiveInputFormatterEx::CreateSubtreeReader()
```

AST · строки 85–95

```
87 Объявляет — FJsonArchiveInputFormatterEx* Cloned = new FJsonArchiveInputFormatterEx(*this);
88 Вызывает Cloned->ObjectStack.Empty()
89 Вызывает Cloned->ValueStack.Empty()
90 Вызывает Cloned->MapIteratorStack.Empty()
91 Вызывает Cloned->ArrayValuesRemainingStack.Empty()
92 Вызывает Cloned->ValueStack.Push(ValueStack.Top())
94 Возвращает Cloned
```

<a id="sym-325446"></a>

## FJsonArchiveInputFormatterEx::HasDocumentTree

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 97 · function

```
bool FJsonArchiveInputFormatterEx::HasDocumentTree() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–100

```
99 Возвращает true
```

<a id="sym-325447"></a>

## FJsonArchiveInputFormatterEx::EnterRecord

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 102 · function

```
void FJsonArchiveInputFormatterEx::EnterRecord()
```

AST · строки 102–106

```
104 Объявляет — TSharedPtr<FJsonValue>& Value = ValueStack.Top();
105 Вызывает ObjectStack.Emplace(Value->AsObject(), ValueStack.Num())
```

<a id="sym-325448"></a>

## FJsonArchiveInputFormatterEx::LeaveRecord

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 108 · function

```
void FJsonArchiveInputFormatterEx::LeaveRecord()
```

Передаёт управление ObjectStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–113

```
112 Вызывает ObjectStack.Pop()
```

<a id="sym-325449"></a>

## FJsonArchiveInputFormatterEx::EnterField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 115 · function

```
void FJsonArchiveInputFormatterEx::EnterField(FArchiveFieldName Name)
```

AST · строки 115–121

```
117 Объявляет — TSharedPtr<FJsonObject>& NewObject = ObjectStack.Top().JsonObject;
118 Объявляет — TSharedPtr<FJsonValue> Field = NewObject->TryGetField(EscapeFieldName(Name.Name));
119 Вызывает check(Field.IsValid())
120 Вызывает ValueStack.Add(Field)
```

<a id="sym-325450"></a>

## FJsonArchiveInputFormatterEx::LeaveField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 123 · function

```
void FJsonArchiveInputFormatterEx::LeaveField()
```

Передаёт управление ValueStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает ValueStack.Pop()
```

<a id="sym-325451"></a>

## FJsonArchiveInputFormatterEx::TryEnterField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 128 · function

```
bool FJsonArchiveInputFormatterEx::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

AST · строки 128–138

```
130 Объявляет — TSharedPtr<FJsonObject>& NewObject = ObjectStack.Top().JsonObject;
131 Объявляет — TSharedPtr<FJsonValue> Field = NewObject->TryGetField(EscapeFieldName(Name.Name));
132 Если (Field.IsValid())
134   Вызывает ValueStack.Add(Field)
135   Возвращает true
137 Возвращает false
```

<a id="sym-325452"></a>

## FJsonArchiveInputFormatterEx::EnterArray

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 140 · function

```
void FJsonArchiveInputFormatterEx::EnterArray(int32 & NumElements)
```

AST · строки 140–152

```
142 Объявляет — TSharedPtr<FJsonValue>& Value = ValueStack.Top();
144 Объявляет — const TArray<TSharedPtr<FJsonValue>>& ArrayValue = Value->AsArray();
145 Цикл — for(int Idx = ArrayValue.Num() - 1; Idx >= 0; Idx--)
147   Вызывает ValueStack.Add(ArrayValue[Idx])
150 Записывает в NumElements значение ArrayValue.Num()
151 Вызывает ArrayValuesRemainingStack.Add(NumElements)
```

<a id="sym-325453"></a>

## FJsonArchiveInputFormatterEx::LeaveArray

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 154 · function

```
void FJsonArchiveInputFormatterEx::LeaveArray()
```

AST · строки 154–165

```
156 Вызывает check(ArrayValuesRemainingStack.Num() > 0)
157 Объявляет — int32 Remaining = ArrayValuesRemainingStack.Top();
158 Вызывает ArrayValuesRemainingStack.Pop()
159 Вызывает check(Remaining >= 0)
160 Вызывает check(Remaining <= ValueStack.Num())
161 Цикл с условием — while (Remaining-- > 0)
163   Вызывает ValueStack.Pop()
```

<a id="sym-325454"></a>

## FJsonArchiveInputFormatterEx::EnterArrayElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 167 · function

```
void FJsonArchiveInputFormatterEx::EnterArrayElement()
```

AST · строки 167–171

```
169 Вызывает check(ArrayValuesRemainingStack.Num() > 0)
170 Вызывает check(ArrayValuesRemainingStack.Top() > 0)
```

<a id="sym-325455"></a>

## FJsonArchiveInputFormatterEx::LeaveArrayElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 173 · function

```
void FJsonArchiveInputFormatterEx::LeaveArrayElement()
```

AST · строки 173–177

```
175 Вызывает ValueStack.Pop()
176 Операция — ArrayValuesRemainingStack.Top()--
```

<a id="sym-325456"></a>

## FJsonArchiveInputFormatterEx::EnterStream

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 179 · function

```
void FJsonArchiveInputFormatterEx::EnterStream()
```

AST · строки 179–183

```
181 Объявляет — int32 NumElements = 0;
182 Вызывает EnterArray(NumElements)
```

<a id="sym-325457"></a>

## FJsonArchiveInputFormatterEx::LeaveStream

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 185 · function

```
void FJsonArchiveInputFormatterEx::LeaveStream()
```

Передаёт управление LeaveArray без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает LeaveArray()
```

<a id="sym-325458"></a>

## FJsonArchiveInputFormatterEx::EnterStreamElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 190 · function

```
void FJsonArchiveInputFormatterEx::EnterStreamElement()
```

AST · строки 190–192

```
191 Пустое тело функции.
```

<a id="sym-325459"></a>

## FJsonArchiveInputFormatterEx::LeaveStreamElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 194 · function

```
void FJsonArchiveInputFormatterEx::LeaveStreamElement()
```

Передаёт управление LeaveArrayElement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает LeaveArrayElement()
```

<a id="sym-325460"></a>

## FJsonArchiveInputFormatterEx::EnterMap

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 199 · function

```
void FJsonArchiveInputFormatterEx::EnterMap(int32 & NumElements)
```

AST · строки 199–205

```
201 Объявляет — TSharedPtr<FJsonValue>& Value = ValueStack.Top();
202 Объявляет — TSharedPtr<FJsonObject> Object = Value->AsObject();
203 Вызывает MapIteratorStack.Add(Object->Values.CreateIterator())
204 Записывает в NumElements значение Object->Values.Num()
```

<a id="sym-325461"></a>

## FJsonArchiveInputFormatterEx::LeaveMap

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 207 · function

```
void FJsonArchiveInputFormatterEx::LeaveMap()
```

Передаёт управление MapIteratorStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает MapIteratorStack.Pop()
```

<a id="sym-325462"></a>

## FJsonArchiveInputFormatterEx::EnterMapElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 212 · function

```
void FJsonArchiveInputFormatterEx::EnterMapElement(FString & OutName)
```

AST · строки 212–216

```
214 Записывает в OutName значение UnescapeFieldName(*MapIteratorStack.Top()->Key)
215 Вызывает ValueStack.Add(MapIteratorStack.Top()->Value)
```

<a id="sym-325463"></a>

## FJsonArchiveInputFormatterEx::LeaveMapElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 218 · function

```
void FJsonArchiveInputFormatterEx::LeaveMapElement()
```

AST · строки 218–222

```
220 Вызывает ValueStack.Pop()
221 Операция — ++MapIteratorStack.Top()
```

<a id="sym-325464"></a>

## FJsonArchiveInputFormatterEx::EnterAttributedValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 224 · function

```
void FJsonArchiveInputFormatterEx::EnterAttributedValue()
```

AST · строки 224–241

```
226 Объявляет — TSharedPtr<FJsonValue>& Value = ValueStack.Top();
227 Объявляет — const TSharedPtr<FJsonObject>* ObjectPtr = nullptr;
228 Если (Value->TryGetObject(ObjectPtr))
230   Объявляет — FJsonObject& ObjectRef = **ObjectPtr;
232   Объявляет — TSharedPtr<FJsonValue> Field = ObjectRef.TryGetField(EscapeFieldName(TEXT("_Value")));
233   Если (Field.IsValid())
235     Вызывает ObjectStack.Emplace(*ObjectPtr, ValueStack.Num())
236     Завершает вызов без значения
240 Вызывает ObjectStack.Emplace(nullptr, ValueStack.Num())
```

<a id="sym-325465"></a>

## FJsonArchiveInputFormatterEx::EnterAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 243 · function

```
void FJsonArchiveInputFormatterEx::EnterAttribute(FArchiveFieldName AttributeName)
```

AST · строки 243–249

```
245 Объявляет — TSharedPtr<FJsonObject>& NewObject = ObjectStack.Top().JsonObject;
246 Объявляет — TSharedPtr<FJsonValue> Field = NewObject->TryGetField(EscapeFieldName(*FString::Printf(TEXT("_%s"), AttributeName.Name)));
247 Вызывает check(Field.IsValid())
248 Вызывает ValueStack.Add(Field)
```

<a id="sym-325466"></a>

## FJsonArchiveInputFormatterEx::EnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 251 · function

```
void FJsonArchiveInputFormatterEx::EnterAttributedValueValue()
```

AST · строки 251–263

```
253 Если (TSharedPtr<FJsonObject>& Object = ObjectStack.Top().JsonObject)
255   Объявляет — TSharedPtr<FJsonValue> Field = Object->TryGetField(EscapeFieldName(TEXT("_Value")));
256   Вызывает checkSlow(Field)
257   Вызывает ValueStack.Add(Field)
259 Иначе
261   Вызывает ValueStack.Add(CopyTemp(ValueStack.Top()))
```

<a id="sym-325467"></a>

## FJsonArchiveInputFormatterEx::TryEnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 265 · function

```
bool FJsonArchiveInputFormatterEx::TryEnterAttributedValueValue()
```

AST · строки 265–283

```
267 Объявляет — TSharedPtr<FJsonValue>& Value = ValueStack.Top();
268 Объявляет — const TSharedPtr<FJsonObject>* ObjectPtr = nullptr;
269 Если (Value->TryGetObject(ObjectPtr))
271   Объявляет — FJsonObject& ObjectRef = **ObjectPtr;
273   Объявляет — TSharedPtr<FJsonValue> Field = ObjectRef.TryGetField(EscapeFieldName(TEXT("_Value")));
274   Если (Field.IsValid())
276     Вызывает ObjectStack.Emplace(*ObjectPtr, ValueStack.Num())
277     Вызывает ValueStack.Add(Field)
278     Возвращает true
282 Возвращает false
```

<a id="sym-325468"></a>

## FJsonArchiveInputFormatterEx::LeaveAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 285 · function

```
void FJsonArchiveInputFormatterEx::LeaveAttribute()
```

Передаёт управление ValueStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает ValueStack.Pop()
```

<a id="sym-325469"></a>

## FJsonArchiveInputFormatterEx::LeaveAttributedValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 290 · function

```
void FJsonArchiveInputFormatterEx::LeaveAttributedValue()
```

Передаёт управление ObjectStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 290–294

```
293 Вызывает ObjectStack.Pop()
```

<a id="sym-325470"></a>

## FJsonArchiveInputFormatterEx::TryEnterAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 296 · function

```
bool FJsonArchiveInputFormatterEx::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSaving)
```

AST · строки 296–311

```
298 Если (TSharedPtr<FJsonObject>& Object = ObjectStack.Top().JsonObject)
300   Если (TSharedPtr<FJsonValue> Field = Object->TryGetField(EscapeFieldName(TEXT("_Value"))))
302     Объявляет — TSharedPtr<FJsonValue> Attribute = Object->TryGetField(EscapeFieldName(*FString::Printf(TEXT("_%s"), AttributeName.Name)));
303     Если (Attribute.IsValid())
305       Вызывает ValueStack.Add(Attribute)
306       Возвращает true
310 Возвращает false
```

<a id="sym-325471"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 313 · function

```
void FJsonArchiveInputFormatterEx::Serialize(uint8 & Value)
```

AST · строки 313–316

```
315 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-325472"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 318 · function

```
void FJsonArchiveInputFormatterEx::Serialize(uint16 & Value)
```

AST · строки 318–321

```
320 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-325473"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 323 · function

```
void FJsonArchiveInputFormatterEx::Serialize(uint32 & Value)
```

AST · строки 323–326

```
325 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-325474"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 328 · function

```
void FJsonArchiveInputFormatterEx::Serialize(uint64 & Value)
```

AST · строки 328–331

```
330 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-325475"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 333 · function

```
void FJsonArchiveInputFormatterEx::Serialize(int8 & Value)
```

AST · строки 333–336

```
335 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-325476"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 338 · function

```
void FJsonArchiveInputFormatterEx::Serialize(int16 & Value)
```

AST · строки 338–341

```
340 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-325477"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 343 · function

```
void FJsonArchiveInputFormatterEx::Serialize(int32 & Value)
```

AST · строки 343–346

```
345 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-325478"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 348 · function

```
void FJsonArchiveInputFormatterEx::Serialize(int64 & Value)
```

AST · строки 348–351

```
350 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-325479"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 353 · function

```
void FJsonArchiveInputFormatterEx::Serialize(float & Value)
```

AST · строки 353–356

```
355 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-325480"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 358 · function

```
void FJsonArchiveInputFormatterEx::Serialize(double & Value)
```

AST · строки 358–361

```
360 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-325481"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 363 · function

```
void FJsonArchiveInputFormatterEx::Serialize(bool & Value)
```

AST · строки 363–366

```
365 Записывает в Value значение ValueStack.Top()->AsBool()
```

<a id="sym-325482"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 368 · function

```
void FJsonArchiveInputFormatterEx::Serialize(UTF32CHAR & Value)
```

AST · строки 368–371

```
370 Вызывает verify(ValueStack.Top()->TryGetNumber(*(uint32*)&Value))
```

<a id="sym-325483"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 373 · function

```
void FJsonArchiveInputFormatterEx::Serialize(FString & Value)
```

AST с фрагментами · строки 373–382

```
376 Ветка препроцессора — #if DO_CHECK
377   Объявляет — bool bSuccess = #endif ValueStack.Top()->TryGetString(Value);
380   Вызывает check(bSuccess || ValueStack.Top()->IsNull())
381   Вызывает Value.RemoveFromStart(TEXT("String:"))
```

<a id="sym-325484"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 384 · function

```
void FJsonArchiveInputFormatterEx::Serialize(FName & Value)
```

AST · строки 384–388

```
386 Объявляет — FString StringValue = ValueStack.Top()->AsString();
387 Записывает в Value значение FName(*StringValue)
```

<a id="sym-325485"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 390 · function

```
void FJsonArchiveInputFormatterEx::Serialize(UObject * & Value)
```

AST · строки 390–409

```
392 Если (IsNestedObject())
394   Записывает в Value значение LoadNestedObject()
395   Завершает вызов без значения
398 Объявляет — FString StringValue;
399 Если (ValueStack.Top()->TryGetString(StringValue))
401   Объявляет — FPackageIndex ObjectIndex;
402   Вызывает LexFromString(ObjectIndex, *StringValue)
403   Записывает в Value значение ResolveObject(ObjectIndex)
405 Иначе
407   Записывает в Value значение nullptr
```

<a id="sym-325486"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 412 · function

```
void FJsonArchiveInputFormatterEx::Serialize(Verse::VCell * & Value)
```

Выполняет присваивание Value из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 412–415

```
414 Записывает в Value значение nullptr
```

<a id="sym-325487"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 418 · function

```
void FJsonArchiveInputFormatterEx::Serialize(FText & Value)
```

AST · строки 418–423

```
419 Пустое тело функции.
```

<a id="sym-325488"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 425 · function

```
void FJsonArchiveInputFormatterEx::Serialize(FWeakObjectPtr & Value)
```

AST · строки 425–430

```
427 Объявляет — UObject* Object = nullptr;
428 Вызывает Serialize(Object)
429 Записывает в Value значение Object
```

<a id="sym-325489"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 432 · function

```
void FJsonArchiveInputFormatterEx::Serialize(FSoftObjectPtr & Value)
```

AST · строки 432–445

```
435 Если (IsNestedObject())
437   Записывает в Value значение LoadNestedObject()
439 Иначе
441   Объявляет — FSoftObjectPath Path;
442   Вызывает Serialize(Path)
443   Записывает в Value значение Path
```

<a id="sym-325490"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 447 · function

```
void FJsonArchiveInputFormatterEx::Serialize(FSoftObjectPath & Value)
```

AST · строки 447–459

```
449 Объявляет — FString StringValue;
450 Объявляет — const auto& Prefix = TEXT("Object:");
451 Если (ValueStack.Top()->TryGetString(StringValue) && StringValue.StartsWith(Prefix))
453   Вызывает Value.SetPath(*StringValue + UE_ARRAY_COUNT(Prefix) - 1)
455 Иначе
457   Вызывает Value.Reset()
```

<a id="sym-325491"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 461 · function

```
void FJsonArchiveInputFormatterEx::Serialize(FLazyObjectPtr & Value)
```

AST · строки 461–475

```
463 Объявляет — FString StringValue;
464 Объявляет — const auto& Prefix = TEXT("Lazy:");
465 Если (ValueStack.Top()->TryGetString(StringValue) && StringValue.StartsWith(Prefix))
467   Объявляет — FUniqueObjectGuid Guid;
468   Вызывает Guid.FromString(*StringValue + UE_ARRAY_COUNT(Prefix) - 1)
469   Записывает в Value значение Guid
471 Иначе
473   Вызывает Value.Reset()
```

<a id="sym-325492"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 477 · function

```
void FJsonArchiveInputFormatterEx::Serialize(FObjectPtr & Value)
```

AST · строки 477–482

```
479 Объявляет — UObject* Object;
480 Вызывает Serialize(Object)
481 Записывает в Value значение Object
```

<a id="sym-325493"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 484 · function

```
void FJsonArchiveInputFormatterEx::Serialize(TArray<uint8> & Data)
```

AST · строки 484–541

```
486 Объявляет — const FJsonValue& Value = *ValueStack.Top();
487 Если (Value.Type == EJson::String)
490   Объявляет — FString RawData = ValueStack.Top()->AsString();
491   Вызывает ensure(RawData.RemoveFromStart(TEXT("Base64:")))
492   Вызывает FBase64::Decode(RawData, Data)
494 Иначе
494   Если (Value.Type == EJson::Object)
497     Объявляет — FJsonObject& Object = *Value.AsObject();
500     Объявляет — TSharedPtr<FJsonValue> DigestField = Object.TryGetField(TEXT("Digest"));
501     Вызывает checkf(DigestField.IsValid() && DigestField->Type == EJson::String, TEXT("Missing or invalid 'Digest' field for raw data"))
502     Объявляет — FString Digest = DigestField->AsString();
505     Объявляет — TSharedPtr<FJsonValue> Base64Field = Object.TryGetField(TEXT("Base64"));
506     Вызывает checkf(Base64Field.IsValid() && Base64Field->Type == EJson::Array, TEXT("Missing or invalid 'Base64' field for raw data"))
507     Объявляет — const TArray<TSharedPtr<FJsonValue>>& Base64Array = Base64Field->AsArray();
510     Объявляет — uint8 ExpectedDigest[FSHA1::DigestSize];
511     Вызывает verify(FString::ToHexBlob(DigestField->AsString(), ExpectedDigest, sizeof(ExpectedDigest)))
514     Объявляет — uint32 DecodedSize = 0;
515     Перебор — for(const TSharedPtr<FJsonValue>& Base64Line : Base64Array)
517       Обновляет DecodedSize операцией += с FBase64::GetDecodedDataSize(Base64Line->AsString())
521     Вызывает Data.SetNum(DecodedSize)
524     Объявляет — uint32 DecodedPos = 0;
525     Перебор — for(const TSharedPtr<FJsonValue>& Base64Line : Base64Array)
527       Объявляет — FString Base64String = Base64Line->AsString();
528       Вызывает verify(FBase64::Decode(*Base64String, Base64String.Len(), Data.GetData() + DecodedPos))
529       Обновляет DecodedPos операцией += с FBase64::GetDecodedDataSize(Base64String)
533     Объявляет — uint8 ActualDigest[FSHA1::DigestSize];
534     Вызывает FSHA1::HashBuffer(Data.GetData(), Data.Num(), ActualDigest)
535     Вызывает checkf(FMemory::Memcmp(ExpectedDigest, ActualDigest, FSHA1::DigestSize) == 0, TEXT("Digest does not match for raw data. Check that this file was merged correctly."))
537   Иначе
539     Вызывает checkf(false, TEXT("Invalid value type for raw data"))
```

<a id="sym-325494"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 543 · function

```
void FJsonArchiveInputFormatterEx::Serialize(void * Data,uint64 DataSize)
```

AST · строки 543–549

```
545 Объявляет — TArray<uint8> Buffer;
546 Вызывает Serialize(Buffer)
547 Вызывает check(Buffer.Num() == DataSize)
548 Вызывает memcpy(Data, Buffer.GetData(), DataSize)
```

<a id="sym-325495"></a>

## FJsonArchiveInputFormatterEx::IsNestedObject

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 551 · function

```
bool FJsonArchiveInputFormatterEx::IsNestedObject()
```

AST · строки 551–554

```
553 Возвращает TryEnterField(TEXT("Class"), false)
```

<a id="sym-325496"></a>

## FJsonArchiveInputFormatterEx::LoadNestedObject

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 556 · function

```
UObject * FJsonArchiveInputFormatterEx::LoadNestedObject()
```

AST · строки 556–625

```
558 Объявляет — FString ClassPathString;
559 Вызывает Serialize(ClassPathString)
560 Объявляет — const FSoftObjectPath ClassPath(ClassPathString);
561 Объявляет — const TSoftObjectPtr<UClass> ClassPtr(ClassPath);
562 Если (const UClass* const ObjectClass = ClassPtr.LoadSynchronous())
564   Объявляет — uint32 flags;
565   Вызывает EnterField(TEXT("Flags"))
566   Вызывает Serialize(flags)
567   Объявляет — const EObjectFlags ObjectFlags = static_cast<EObjectFlags>(flags);
569   Объявляет — FString OriginalObjectName;
570   Вызывает EnterField(TEXT("Name"))
571   Вызывает Serialize(OriginalObjectName)
575   Объявляет — UObject* const NestedObject = NewObject<UObject>(RootObject, ObjectClass, *OriginalObjectName, ObjectFlags);
577   Если (!NestedObject)
579     Возвращает nullptr
583   Вызывает EnterField(*OriginalObjectName)
584   Объявляет — FStructuredArchive ChildArchive(*this);
585   Объявляет — FStructuredArchiveRecord ObjectRecord = ChildArchive.Open().EnterRecord();
587   Цикл — for (FProperty* Property = NestedObject->GetClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
589     Если (!Property || Property->HasAnyPropertyFlags(CPF_Transient))
591       Переходит к следующей итерации — continue;
594     Объявляет — FStructuredArchiveSlot PropertyField = ObjectRecord.EnterField(*Property->GetName());
596     Цикл — for (int32 Index = 0; Index < Property->ArrayDim; ++Index)
598       Объявляет — UObject* const Archetype = NestedObject->GetArchetype();
600       Объявляет — void* const Data = Property->ContainerPtrToValuePtr<void>(NestedObject, Index);
601       Объявляет — const void* const Defaults = Property->ContainerPtrToValuePtrForDefaults<void>(Archetype->GetClass() , Archetype , Index);
607       Объявляет — FSerializedPropertyScope SerializedProperty(GetUnderlyingArchive(), Property);
608       Вызывает Property->SerializeItem(PropertyField, Data, Defaults)
616   Вызывает ChildArchive.Close()
619   Вызывает NestedObject->PostLoad()
621   Возвращает NestedObject
624 Возвращает nullptr
```

<a id="sym-325497"></a>

## FJsonArchiveInputFormatterEx::EscapeFieldName

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 627 · function

```
FString FJsonArchiveInputFormatterEx::EscapeFieldName(const TCHAR * Name)
```

AST · строки 627–637

```
629 Если (FCString::Stricmp(Name, TEXT("Base64")) == 0 || FCString::Stricmp(Name, TEXT("Digest")) == 0 || Name[0] == '_')
631   Возвращает FString::Printf(TEXT("_%s"), Name)
633 Иначе
635   Возвращает Name
```

<a id="sym-325498"></a>

## FJsonArchiveInputFormatterEx::UnescapeFieldName

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 639 · function

```
FString FJsonArchiveInputFormatterEx::UnescapeFieldName(const TCHAR * Name)
```

AST · строки 639–649

```
641 Если (Name[0] == '_')
643   Возвращает Name + 1
645 Иначе
647   Возвращает Name
```

<a id="sym-325499"></a>

## FJsonArchiveInputFormatterEx::GetValueType

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveInputFormatterEx.cpp, строка 651 · function

```
EArchiveValueType FJsonArchiveInputFormatterEx::GetValueType(const FJsonValue & Value)
```

AST · строки 651–728

```
653 Выбор ветви — switch (Value.Type)
655   Ветка EJson::String
656     Если (Value.AsString().StartsWith(TEXT("Object:")))
658       Возвращает EArchiveValueType::Object
660     Иначе
660       Если (Value.AsString().StartsWith(TEXT("Base64:")))
662         Возвращает EArchiveValueType::RawData
664       Иначе
666         Возвращает EArchiveValueType::String
668   Ветка EJson::Number
670     Объявляет — double Number = Value.AsNumber();
671     Объявляет — int64 NumberInt64 = (int64)Number;
672     Если ((double)NumberInt64 == Number)
674       Если ((int16)NumberInt64 == NumberInt64)
676         Если ((int8)NumberInt64 == NumberInt64)
678           Возвращает EArchiveValueType::Int8
680         Иначе
682           Возвращает EArchiveValueType::Int16
685       Иначе
687         Если ((int32)NumberInt64 == NumberInt64)
689           Возвращает EArchiveValueType::Int32
691         Иначе
693           Возвращает EArchiveValueType::Int64
697     Иначе
699       Если ((double)(float)Number == Number)
701         Возвращает EArchiveValueType::Float
703       Иначе
705         Возвращает EArchiveValueType::Double
709   Ветка EJson::Boolean
710     Возвращает EArchiveValueType::Bool
711   Ветка EJson::Array
712     Возвращает EArchiveValueType::Array
713   Ветка EJson::Object
714     Если (Value.AsObject()->HasField(TEXT("Base64")))
716       Возвращает EArchiveValueType::RawData
718     Иначе
720       Возвращает EArchiveValueType::Record
722   Ветка EJson::Null
723     Возвращает EArchiveValueType::Object
724   Ветка default
725     Вызывает checkf(false, TEXT("Unhandled value type in JSON archive (%d)"), (int)Value.Type)
726     Возвращает EArchiveValueType::None
```

<a id="sym-325500"></a>

## UE::JsonArchiveOutputFormatter::Private::SerializeObject

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 19 · function

```
void UE::JsonArchiveOutputFormatter::Private::SerializeObject(FStructuredArchiveRecord & InRootRecord,UObject * InObject,const TFunction<bool (FProperty *)> & ShouldSkipProperty=TFunction<bool (FProperty *)> ())
```

AST · строки 19–56

```
23 Если (!InObject)
25   Завершает вызов без значения
28 Объявляет — FStructuredArchiveRecord ObjectRecord = InRootRecord.EnterRecord(*InObject->GetName());
29 Объявляет — FArchive& UnderlyingArchive = InRootRecord.GetUnderlyingArchive();
31 Цикл — for (FProperty* Property = InObject->GetClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
33   Если (!Property || Property->HasAnyPropertyFlags(CPF_Transient) || (ShouldSkipProperty && ShouldSkipProperty(Property)))
35     Переходит к следующей итерации — continue;
38   Объявляет — FStructuredArchiveSlot PropertyField = ObjectRecord.EnterField(*Property->GetName());
40   Цикл — for (int32 Index = 0; Index < Property->ArrayDim; ++Index)
42     Объявляет — UObject* const Archetype = InObject->GetArchetype();
44     Объявляет — void* const Data = Property->ContainerPtrToValuePtr<void>(InObject, Index);
45     Объявляет — const void* const Defaults = Property->ContainerPtrToValuePtrForDefaults<void>(Archetype->GetClass() , Archetype , Index);
51     Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Property);
52     Вызывает Property->SerializeItem(PropertyField, Data, Defaults)
```

<a id="sym-325501"></a>

## FJsonArchiveOutputFormatterEx::FJsonArchiveOutputFormatterEx

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 59 · function

```
FJsonArchiveOutputFormatterEx::FJsonArchiveOutputFormatterEx(FArchive & InInner)
```

AST · строки 59–64

```
60 Инициализирует — : Inner(InInner) , Newline(LINE_TERMINATOR_ANSI, UE_ARRAY_COUNT(LINE_TERMINATOR_ANSI) - 1)
63 Вызывает Inner.SetIsTextFormat(true)
```

<a id="sym-325502"></a>

## FJsonArchiveOutputFormatterEx::~FJsonArchiveOutputFormatterEx

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 66 · function

```
FJsonArchiveOutputFormatterEx::~FJsonArchiveOutputFormatterEx()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-325503"></a>

## FJsonArchiveOutputFormatterEx::GetUnderlyingArchive

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 70 · function

```
FArchive & FJsonArchiveOutputFormatterEx::GetUnderlyingArchive()
```

Границы Ctags · строки 70–73

```
72 Возвращает Inner
```

<a id="sym-325504"></a>

## FJsonArchiveOutputFormatterEx::HasDocumentTree

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 75 · function

```
bool FJsonArchiveOutputFormatterEx::HasDocumentTree() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–78

```
77 Возвращает true
```

<a id="sym-325505"></a>

## FJsonArchiveOutputFormatterEx::EnterRecord

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 80 · function

```
void FJsonArchiveOutputFormatterEx::EnterRecord()
```

AST · строки 80–88

```
82 Вызывает WriteOptionalComma()
83 Вызывает WriteOptionalNewline()
84 Вызывает Write("{")
85 Вызывает Newline.Add('\t')
86 Записывает в bNeedsNewline значение true
87 Вызывает TextStartPosStack.Push(Inner.Tell())
```

<a id="sym-325506"></a>

## FJsonArchiveOutputFormatterEx::LeaveRecord

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 90 · function

```
void FJsonArchiveOutputFormatterEx::LeaveRecord()
```

AST · строки 90–101

```
92 Вызывает Newline.Pop(EAllowShrinking::No)
93 Если (TextStartPosStack.Pop() == Inner.Tell())
95   Записывает в bNeedsNewline значение false
97 Вызывает WriteOptionalNewline()
98 Вызывает Write("}")
99 Записывает в bNeedsComma значение true
100 Записывает в bNeedsNewline значение true
```

<a id="sym-325507"></a>

## FJsonArchiveOutputFormatterEx::EnterField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 103 · function

```
void FJsonArchiveOutputFormatterEx::EnterField(FArchiveFieldName Name)
```

AST · строки 103–108

```
105 Вызывает WriteOptionalComma()
106 Вызывает WriteOptionalNewline()
107 Вызывает WriteFieldName(Name.Name)
```

<a id="sym-325508"></a>

## FJsonArchiveOutputFormatterEx::LeaveField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 110 · function

```
void FJsonArchiveOutputFormatterEx::LeaveField()
```

AST · строки 110–114

```
112 Записывает в bNeedsComma значение true
113 Записывает в bNeedsNewline значение true
```

<a id="sym-325509"></a>

## FJsonArchiveOutputFormatterEx::TryEnterField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 116 · function

```
bool FJsonArchiveOutputFormatterEx::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

AST · строки 116–123

```
118 Если (bEnterWhenSaving)
120   Вызывает EnterField(Name)
122 Возвращает bEnterWhenSaving
```

<a id="sym-325510"></a>

## FJsonArchiveOutputFormatterEx::EnterArray

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 125 · function

```
void FJsonArchiveOutputFormatterEx::EnterArray(int32 & NumElements)
```

Передаёт управление EnterStream без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает EnterStream()
```

<a id="sym-325511"></a>

## FJsonArchiveOutputFormatterEx::LeaveArray

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 130 · function

```
void FJsonArchiveOutputFormatterEx::LeaveArray()
```

Передаёт управление LeaveStream без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает LeaveStream()
```

<a id="sym-325512"></a>

## FJsonArchiveOutputFormatterEx::EnterArrayElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 135 · function

```
void FJsonArchiveOutputFormatterEx::EnterArrayElement()
```

Передаёт управление EnterStreamElement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает EnterStreamElement()
```

<a id="sym-325513"></a>

## FJsonArchiveOutputFormatterEx::LeaveArrayElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 140 · function

```
void FJsonArchiveOutputFormatterEx::LeaveArrayElement()
```

Передаёт управление LeaveStreamElement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает LeaveStreamElement()
```

<a id="sym-325514"></a>

## FJsonArchiveOutputFormatterEx::EnterStream

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 145 · function

```
void FJsonArchiveOutputFormatterEx::EnterStream()
```

AST · строки 145–153

```
147 Вызывает WriteOptionalComma()
148 Вызывает WriteOptionalNewline()
149 Вызывает Write("[")
150 Вызывает Newline.Add('\t')
151 Записывает в bNeedsNewline значение true
152 Вызывает TextStartPosStack.Push(Inner.Tell())
```

<a id="sym-325515"></a>

## FJsonArchiveOutputFormatterEx::LeaveStream

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 155 · function

```
void FJsonArchiveOutputFormatterEx::LeaveStream()
```

AST · строки 155–166

```
157 Вызывает Newline.Pop(EAllowShrinking::No)
158 Если (TextStartPosStack.Pop() == Inner.Tell())
160   Записывает в bNeedsNewline значение false
162 Вызывает WriteOptionalNewline()
163 Вызывает Write("]")
164 Записывает в bNeedsComma значение true
165 Записывает в bNeedsNewline значение true
```

<a id="sym-325516"></a>

## FJsonArchiveOutputFormatterEx::EnterStreamElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 168 · function

```
void FJsonArchiveOutputFormatterEx::EnterStreamElement()
```

AST · строки 168–172

```
170 Вызывает WriteOptionalComma()
171 Вызывает WriteOptionalNewline()
```

<a id="sym-325517"></a>

## FJsonArchiveOutputFormatterEx::LeaveStreamElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 174 · function

```
void FJsonArchiveOutputFormatterEx::LeaveStreamElement()
```

AST · строки 174–178

```
176 Записывает в bNeedsComma значение true
177 Записывает в bNeedsNewline значение true
```

<a id="sym-325518"></a>

## FJsonArchiveOutputFormatterEx::EnterMap

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 180 · function

```
void FJsonArchiveOutputFormatterEx::EnterMap(int32 & NumElements)
```

Передаёт управление EnterRecord без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает EnterRecord()
```

<a id="sym-325519"></a>

## FJsonArchiveOutputFormatterEx::LeaveMap

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 185 · function

```
void FJsonArchiveOutputFormatterEx::LeaveMap()
```

Передаёт управление LeaveRecord без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает LeaveRecord()
```

<a id="sym-325520"></a>

## FJsonArchiveOutputFormatterEx::EnterMapElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 190 · function

```
void FJsonArchiveOutputFormatterEx::EnterMapElement(FString & Name)
```

AST · строки 190–193

```
192 Вызывает EnterField(FArchiveFieldName(*Name))
```

<a id="sym-325521"></a>

## FJsonArchiveOutputFormatterEx::LeaveMapElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 195 · function

```
void FJsonArchiveOutputFormatterEx::LeaveMapElement()
```

Передаёт управление LeaveField без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает LeaveField()
```

<a id="sym-325522"></a>

## FJsonArchiveOutputFormatterEx::EnterAttributedValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 200 · function

```
void FJsonArchiveOutputFormatterEx::EnterAttributedValue()
```

Передаёт управление NumAttributesStack.Push с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает NumAttributesStack.Push(0)
```

<a id="sym-325523"></a>

## FJsonArchiveOutputFormatterEx::EnterAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 205 · function

```
void FJsonArchiveOutputFormatterEx::EnterAttribute(FArchiveFieldName AttributeName)
```

AST · строки 205–215

```
207 Вызывает WriteOptionalComma()
208 Вызывает WriteOptionalNewline()
209 Вызывает WriteOptionalAttributedBlockOpening()
210 Вызывает WriteOptionalComma()
211 Вызывает WriteOptionalNewline()
212 Вызывает checkf(FCString::Strcmp(AttributeName.Name, TEXT("Value")) != 0, TEXT("Attributes called 'Value' are reserved by the implementation"))
213 Вызывает WriteFieldName(*FString::Printf(TEXT("_%s"), AttributeName.Name))
214 Операция — ++NumAttributesStack.Top()
```

<a id="sym-325524"></a>

## FJsonArchiveOutputFormatterEx::LeaveAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 217 · function

```
void FJsonArchiveOutputFormatterEx::LeaveAttribute()
```

AST · строки 217–221

```
219 Записывает в bNeedsComma значение true
220 Записывает в bNeedsNewline значение true
```

<a id="sym-325525"></a>

## FJsonArchiveOutputFormatterEx::LeaveAttributedValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 223 · function

```
void FJsonArchiveOutputFormatterEx::LeaveAttributedValue()
```

AST · строки 223–229

```
225 Вызывает WriteOptionalAttributedBlockClosing()
226 Вызывает NumAttributesStack.Pop()
227 Записывает в bNeedsComma значение true
228 Записывает в bNeedsNewline значение true
```

<a id="sym-325526"></a>

## FJsonArchiveOutputFormatterEx::EnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 231 · function

```
void FJsonArchiveOutputFormatterEx::EnterAttributedValueValue()
```

AST · строки 231–236

```
233 Вызывает WriteOptionalComma()
234 Вызывает WriteOptionalNewline()
235 Вызывает WriteOptionalAttributedBlockValue()
```

<a id="sym-325527"></a>

## FJsonArchiveOutputFormatterEx::TryEnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 238 · function

```
bool FJsonArchiveOutputFormatterEx::TryEnterAttributedValueValue()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 238–241

```
240 Возвращает false
```

<a id="sym-325528"></a>

## FJsonArchiveOutputFormatterEx::TryEnterAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 243 · function

```
bool FJsonArchiveOutputFormatterEx::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSaving)
```

AST · строки 243–250

```
245 Если (bEnterWhenSaving)
247   Вызывает EnterAttribute(AttributeName)
249 Возвращает bEnterWhenSaving
```

<a id="sym-325529"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 252 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(uint8 & Value)
```

AST · строки 252–255

```
254 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-325530"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 257 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(uint16 & Value)
```

AST · строки 257–260

```
259 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-325531"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 262 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(uint32 & Value)
```

AST · строки 262–265

```
264 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-325532"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 267 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(uint64 & Value)
```

AST · строки 267–270

```
269 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-325533"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 272 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(int8 & Value)
```

AST · строки 272–275

```
274 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-325534"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 277 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(int16 & Value)
```

AST · строки 277–280

```
279 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-325535"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 282 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(int32 & Value)
```

AST · строки 282–285

```
284 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-325536"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 287 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(int64 & Value)
```

AST · строки 287–290

```
289 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-325537"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 292 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(float & Value)
```

AST · строки 292–308

```
294 Если ((float)(int)Value == Value)
296   Вызывает WriteValue(LexToString((int)Value))
298 Иначе
300   Объявляет — FString String = FString::Printf(TEXT("%.17g"), Value);
301   Ветка препроцессора — #if DO_GUARD_SLOW
302     Объявляет — float RoundTripped;
303     Вызывает LexFromString(RoundTripped, *String)
304     Вызывает check(RoundTripped == Value)
306   Вызывает WriteValue(String)
```

<a id="sym-325538"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 310 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(double & Value)
```

AST · строки 310–326

```
312 Если ((double)(int)Value == Value)
314   Вызывает WriteValue(LexToString((int)Value))
316 Иначе
318   Объявляет — FString String = FString::Printf(TEXT("%.17g"), Value);
319   Ветка препроцессора — #if DO_GUARD_SLOW
320     Объявляет — double RoundTripped;
321     Вызывает LexFromString(RoundTripped, *String)
322     Вызывает check(RoundTripped == Value)
324   Вызывает WriteValue(String)
```

<a id="sym-325539"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 328 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(bool & Value)
```

AST · строки 328–331

```
330 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-325540"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 333 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(UTF32CHAR & Value)
```

AST · строки 333–336

```
335 Вызывает WriteValue(LexToString(*(uint32*)&Value))
```

<a id="sym-325541"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 338 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(FString & Value)
```

AST · строки 338–349

```
341 Если (Value.StartsWith(TEXT("Object:")) || Value.StartsWith(TEXT("String:")) || Value.StartsWith(TEXT("Base64:")))
343   Вызывает SerializeStringInternal(FString::Printf(TEXT("String:%s"), *Value))
345 Иначе
347   Вызывает SerializeStringInternal(Value)
```

<a id="sym-325542"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 351 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(FName & Value)
```

AST · строки 351–354

```
353 Вызывает SerializeStringInternal(*Value.ToString())
```

<a id="sym-325543"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 356 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(UObject * & Value)
```

AST · строки 356–395

```
358 Если (!bSerializeObjectsInPlace)
360   Если (Value != nullptr && IsObjectAllowed(Value))
362     Объявляет — FPackageIndex ObjectIndex = ObjectIndicesMap->FindChecked(Value);
363     Вызывает SerializeStringInternal(LexToString(ObjectIndex))
365   Иначе
367     Вызывает WriteValue(TEXT("null"))
370   Завершает вызов без значения
373 Объявляет — FStructuredArchive ChildArchive(*this);
374 Объявляет — FStructuredArchiveRecord ObjectRecord = ChildArchive.Open().EnterRecord();
376 Объявляет — const TSoftObjectPtr<UClass> ObjectClass = Value->GetClass();
378 Вызывает EnterField(TEXT("Class"))
379 Объявляет — FString ObjectClassString = ObjectClass.ToSoftObjectPath().ToString();
380 Вызывает Serialize(ObjectClassString)
381 Вызывает LeaveField()
383 Вызывает EnterField(TEXT("Name"))
384 Объявляет — FString Name = Value->GetName();
385 Вызывает Serialize(Name)
386 Вызывает LeaveField()
388 Вызывает EnterField(TEXT("Flags"))
389 Объявляет — uint32 Flags = static_cast<uint32>(Value->GetFlags());
390 Вызывает Serialize(Flags)
391 Вызывает LeaveField()
393 Вызывает UE::JsonArchiveOutputFormatter::Private::SerializeObject(ObjectRecord, Value)
394 Вызывает ChildArchive.Close()
```

<a id="sym-325544"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 398 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(Verse::VCell * & Value)
```

AST · строки 398–401

```
400 Вызывает WriteValue(TEXT("null"))
```

<a id="sym-325545"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 404 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(FText & Value)
```

AST · строки 404–409

```
405 Пустое тело функции.
```

<a id="sym-325546"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 411 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(FWeakObjectPtr & Value)
```

AST · строки 411–415

```
413 Объявляет — UObject* Ptr = Value.IsValid() ? Value.Get() : nullptr;
414 Вызывает Serialize(Ptr)
```

<a id="sym-325547"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 417 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(FSoftObjectPtr & Value)
```

AST · строки 417–421

```
419 Объявляет — FSoftObjectPath Path = Value.ToSoftObjectPath();
420 Вызывает Serialize(Path)
```

<a id="sym-325548"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 423 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(FSoftObjectPath & Value)
```

AST · строки 423–433

```
425 Если (Value.IsValid())
427   Вызывает SerializeStringInternal(FString::Printf(TEXT("Object:%s"), *Value.ToString()))
429 Иначе
431   Вызывает WriteValue(TEXT("null"))
```

<a id="sym-325549"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 435 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(FLazyObjectPtr & Value)
```

AST · строки 435–445

```
437 Если (Value.IsValid() && IsObjectAllowed(Value.Get()))
439   Вызывает SerializeStringInternal(FString::Printf(TEXT("Lazy:%s"), *Value.GetUniqueID().ToString()))
441 Иначе
443   Вызывает WriteValue(TEXT("null"))
```

<a id="sym-325550"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 447 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(FObjectPtr & Value)
```

AST · строки 447–451

```
449 Объявляет — UObject* Object = Value.Get();
450 Вызывает Serialize(Object)
```

<a id="sym-325551"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 453 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(TArray<uint8> & Data)
```

AST · строки 453–456

```
455 Вызывает Serialize(Data.GetData(), Data.Num())
```

<a id="sym-325552"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 458 · function

```
void FJsonArchiveOutputFormatterEx::Serialize(void * Data,uint64 DataSize)
```

AST · строки 458–517

```
460 Объявляет — static const int32 MaxLineChars = 120;
461 Объявляет — static const int32 MaxLineBytes = FBase64::GetMaxDecodedDataSize(MaxLineChars);
463 Если (DataSize < MaxLineBytes)
466   Вызывает WriteValue(FString::Printf(TEXT("\"Base64:%s\""), *FBase64::Encode((const uint8*)Data, DataSize)))
468 Иначе
471   Вызывает EnterRecord()
472   Вызывает Inner.Serialize(Newline.GetData(), Newline.Num())
475   Объявляет — uint8 Digest[FSHA1::DigestSize];
476   Вызывает FSHA1::HashBuffer(Data, DataSize, Digest)
479   Объявляет — ANSICHAR DigestString[(FSHA1::DigestSize * 2) + 1];
480   Цикл — for(int32 Idx = 0; Idx < UE_ARRAY_COUNT(Digest); Idx++)
482     Объявляет — static const ANSICHAR HexDigits[] = "0123456789abcdef";
483     Записывает в DigestString[(Idx * 2) + 0] значение HexDigits[Digest[Idx] >> 4]
484     Записывает в DigestString[(Idx * 2) + 1] значение HexDigits[Digest[Idx] & 15]
486   Записывает в DigestString[UE_ARRAY_COUNT(DigestString) - 1] значение 0
489   Вызывает Write("\"Digest\": \"")
490   Вызывает Write(DigestString)
491   Вызывает Write("\",")
492   Вызывает Inner.Serialize(Newline.GetData(), Newline.Num())
495   Вызывает Write("\"Base64\": ")
496   Цикл — for(uint64 DataPos = 0; DataPos < DataSize; DataPos += MaxLineBytes)
498     Вызывает Write((DataPos > 0)? ',' : '[')
499     Вызывает Inner.Serialize(Newline.GetData(), Newline.Num())
500     Вызывает Write("\t\"")
502     Объявляет — ANSICHAR LineData[MaxLineChars + 1];
503     Объявляет — uint64 NumLineChars = FBase64::Encode((const uint8*)Data + DataPos, FMath::Min<uint64>(DataSize - DataPos, MaxLineBytes), LineData);
504     Вызывает Inner.Serialize(LineData, NumLineChars)
506     Вызывает Write("\"")
510   Вызывает Inner.Serialize(Newline.GetData(), Newline.Num())
511   Вызывает Write(']')
512   Записывает в bNeedsNewline значение true
515   Вызывает LeaveRecord()
```

<a id="sym-325553"></a>

## FJsonArchiveOutputFormatterEx::Write

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 519 · function

```
void FJsonArchiveOutputFormatterEx::Write(ANSICHAR Character)
```

AST · строки 519–522

```
521 Вызывает Inner.Serialize((void*)&Character, 1)
```

<a id="sym-325554"></a>

## FJsonArchiveOutputFormatterEx::Write

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 524 · function

```
void FJsonArchiveOutputFormatterEx::Write(const ANSICHAR * Text)
```

AST · строки 524–527

```
526 Вызывает Inner.Serialize((void*)Text, TCString<ANSICHAR>::Strlen(Text))
```

<a id="sym-325555"></a>

## FJsonArchiveOutputFormatterEx::Write

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 529 · function

```
void FJsonArchiveOutputFormatterEx::Write(const FString & Text)
```

AST · строки 529–532

```
531 Вызывает Write(TCHAR_TO_UTF8(*Text))
```

<a id="sym-325556"></a>

## FJsonArchiveOutputFormatterEx::WriteFieldName

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 534 · function

```
void FJsonArchiveOutputFormatterEx::WriteFieldName(const TCHAR * Name)
```

AST · строки 534–548

```
536 Если (FCString::Stricmp(Name, TEXT("Base64")) == 0 || FCString::Stricmp(Name, TEXT("Digest")) == 0)
538   Вызывает Write(FString::Printf(TEXT("\"_%s\": "), Name))
540 Иначе
540   Если (Name[0] == '_')
542     Вызывает Write(FString::Printf(TEXT("\"_%s\": "), Name))
544   Иначе
546     Вызывает Write(FString::Printf(TEXT("\"%s\": "), Name))
```

<a id="sym-325557"></a>

## FJsonArchiveOutputFormatterEx::WriteValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 550 · function

```
void FJsonArchiveOutputFormatterEx::WriteValue(const FString & Text)
```

Передаёт управление Write с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 550–553

```
552 Вызывает Write(Text)
```

<a id="sym-325558"></a>

## FJsonArchiveOutputFormatterEx::WriteOptionalComma

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 555 · function

```
void FJsonArchiveOutputFormatterEx::WriteOptionalComma()
```

AST · строки 555–562

```
557 Если (bNeedsComma)
559   Вызывает Write(',')
560   Записывает в bNeedsComma значение false
```

<a id="sym-325559"></a>

## FJsonArchiveOutputFormatterEx::WriteOptionalNewline

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 564 · function

```
void FJsonArchiveOutputFormatterEx::WriteOptionalNewline()
```

AST · строки 564–571

```
566 Если (bNeedsNewline)
568   Вызывает Inner.Serialize(Newline.GetData(), Newline.Num())
569   Записывает в bNeedsNewline значение false
```

<a id="sym-325560"></a>

## FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockOpening

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 573 · function

```
void FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockOpening()
```

AST · строки 573–581

```
575 Если (NumAttributesStack.Top() == 0)
577   Вызывает Write('{')
578   Вызывает Newline.Add('\t')
579   Записывает в bNeedsNewline значение true
```

<a id="sym-325561"></a>

## FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 583 · function

```
void FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockValue()
```

AST · строки 583–589

```
585 Если (NumAttributesStack.Top() != 0)
587   Вызывает WriteFieldName(TEXT("_Value"))
```

<a id="sym-325562"></a>

## FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockClosing

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 591 · function

```
void FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockClosing()
```

AST · строки 591–601

```
593 Если (NumAttributesStack.Top() != 0)
595   Вызывает Newline.Pop(EAllowShrinking::No)
596   Вызывает WriteOptionalNewline()
597   Вызывает Write("}")
598   Записывает в bNeedsComma значение true
599   Записывает в bNeedsNewline значение true
```

<a id="sym-325563"></a>

## FJsonArchiveOutputFormatterEx::SerializeStringInternal

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 603 · function

```
void FJsonArchiveOutputFormatterEx::SerializeStringInternal(const FString & String)
```

AST · строки 603–648

```
605 Объявляет — FString Result = TEXT("\"");
608 Цикл — for (int32 Idx = 0; Idx < String.Len(); Idx++)
610   Выбор ветви — switch (String[Idx])
612     Ветка '\"'
613       Обновляет Result операцией += с "\\\""
614       Выходит из ближайшего цикла или switch — break;
615     Ветка '\\'
616       Обновляет Result операцией += с "\\\\"
617       Выходит из ближайшего цикла или switch — break;
618     Ветка '\b'
619       Обновляет Result операцией += с "\\b"
620       Выходит из ближайшего цикла или switch — break;
621     Ветка '\f'
622       Обновляет Result операцией += с "\\f"
623       Выходит из ближайшего цикла или switch — break;
624     Ветка '\n'
625       Обновляет Result операцией += с "\\n"
626       Выходит из ближайшего цикла или switch — break;
627     Ветка '\r'
628       Обновляет Result операцией += с "\\r"
629       Выходит из ближайшего цикла или switch — break;
630     Ветка '\t'
631       Обновляет Result операцией += с "\\t"
632       Выходит из ближайшего цикла или switch — break;
633     Ветка default
634       Если (String[Idx] <= 0x1f || String[Idx] >= 0x7f)
636         Обновляет Result операцией += с FString::Printf(TEXT("\\u%04x"), String[Idx])
638       Иначе
640         Вызывает Result.AppendChar(String[Idx])
642       Выходит из ближайшего цикла или switch — break;
645 Обновляет Result операцией += с TEXT("\"")
647 Вызывает WriteValue(Result)
```

<a id="sym-325564"></a>

## FJsonArchiveOutputFormatterEx::IsObjectAllowed

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/Formatters/JsonArchiveOutputFormatterEx.cpp, строка 650 · function

```
bool FJsonArchiveOutputFormatterEx::IsObjectAllowed(UObject * InObject) const
```

AST · строки 650–653

```
652 Возвращает ObjectIndicesMap && ObjectIndicesMap->Contains(InObject)
```

<a id="sym-325565"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/JsonSerializationModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogJsonSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-325566"></a>

## FJsonSerializationModule::StartupModule

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/JsonSerializationModule.cpp, строка 8 · function

```
void FJsonSerializationModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-325567"></a>

## FJsonSerializationModule::ShutdownModule

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/JsonSerializationModule.cpp, строка 12 · function

```
void FJsonSerializationModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-325568"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/JsonSerializationModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogJsonSerialization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-325569"></a>

## FJsonSerializationModule::StartupModule

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/JsonSerializationModule.h, строка 14 · prototype

```
void FJsonSerializationModule::StartupModule()
```

[Разбор связанной реализации](symbols-0326.md#sym-325566)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-325570"></a>

## FJsonSerializationModule::ShutdownModule

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Private/JsonSerializationModule.h, строка 15 · prototype

```
void FJsonSerializationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0326.md#sym-325567)

<a id="sym-325571"></a>

## FJsonArchiveInputFormatterEx::FJsonArchiveInputFormatterEx

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 35 · prototype

```
FJsonArchiveInputFormatterEx::FJsonArchiveInputFormatterEx(FArchive & InInner,UObject * InRootObject,TFunction<UObject * (const FPackageIndex)> InResolveObject=nullptr)
```

[Разбор связанной реализации](symbols-0326.md#sym-325442)

<a id="sym-325572"></a>

## FJsonArchiveInputFormatterEx::GetUnderlyingArchive

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 38 · prototype

```
FArchive & FJsonArchiveInputFormatterEx::GetUnderlyingArchive()
```

[Разбор связанной реализации](symbols-0326.md#sym-325444)

<a id="sym-325573"></a>

## FJsonArchiveInputFormatterEx::CreateSubtreeReader

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 39 · prototype

```
FStructuredArchiveFormatter * FJsonArchiveInputFormatterEx::CreateSubtreeReader()
```

[Разбор связанной реализации](symbols-0326.md#sym-325445)

<a id="sym-325574"></a>

## FJsonArchiveInputFormatterEx::HasDocumentTree

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 41 · prototype

```
bool FJsonArchiveInputFormatterEx::HasDocumentTree() const
```

[Разбор связанной реализации](symbols-0326.md#sym-325446)

<a id="sym-325575"></a>

## FJsonArchiveInputFormatterEx::EnterRecord

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 43 · prototype

```
void FJsonArchiveInputFormatterEx::EnterRecord()
```

[Разбор связанной реализации](symbols-0326.md#sym-325447)

<a id="sym-325576"></a>

## FJsonArchiveInputFormatterEx::LeaveRecord

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 44 · prototype

```
void FJsonArchiveInputFormatterEx::LeaveRecord()
```

[Разбор связанной реализации](symbols-0326.md#sym-325448)

<a id="sym-325577"></a>

## FJsonArchiveInputFormatterEx::EnterField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 45 · prototype

```
void FJsonArchiveInputFormatterEx::EnterField(FArchiveFieldName Name)
```

[Разбор связанной реализации](symbols-0326.md#sym-325449)

<a id="sym-325578"></a>

## FJsonArchiveInputFormatterEx::LeaveField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 46 · prototype

```
void FJsonArchiveInputFormatterEx::LeaveField()
```

[Разбор связанной реализации](symbols-0326.md#sym-325450)

<a id="sym-325579"></a>

## FJsonArchiveInputFormatterEx::TryEnterField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 47 · prototype

```
bool FJsonArchiveInputFormatterEx::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

[Разбор связанной реализации](symbols-0326.md#sym-325451)

<a id="sym-325580"></a>

## FJsonArchiveInputFormatterEx::EnterArray

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 49 · prototype

```
void FJsonArchiveInputFormatterEx::EnterArray(int32 & NumElements)
```

[Разбор связанной реализации](symbols-0326.md#sym-325452)

<a id="sym-325581"></a>

## FJsonArchiveInputFormatterEx::LeaveArray

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 50 · prototype

```
void FJsonArchiveInputFormatterEx::LeaveArray()
```

[Разбор связанной реализации](symbols-0326.md#sym-325453)

<a id="sym-325582"></a>

## FJsonArchiveInputFormatterEx::EnterArrayElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 51 · prototype

```
void FJsonArchiveInputFormatterEx::EnterArrayElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325454)

<a id="sym-325583"></a>

## FJsonArchiveInputFormatterEx::LeaveArrayElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 52 · prototype

```
void FJsonArchiveInputFormatterEx::LeaveArrayElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325455)

<a id="sym-325584"></a>

## FJsonArchiveInputFormatterEx::EnterStream

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 54 · prototype

```
void FJsonArchiveInputFormatterEx::EnterStream()
```

[Разбор связанной реализации](symbols-0326.md#sym-325456)

<a id="sym-325585"></a>

## FJsonArchiveInputFormatterEx::LeaveStream

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 55 · prototype

```
void FJsonArchiveInputFormatterEx::LeaveStream()
```

[Разбор связанной реализации](symbols-0326.md#sym-325457)

<a id="sym-325586"></a>

## FJsonArchiveInputFormatterEx::EnterStreamElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 56 · prototype

```
void FJsonArchiveInputFormatterEx::EnterStreamElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325458)

<a id="sym-325587"></a>

## FJsonArchiveInputFormatterEx::LeaveStreamElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 57 · prototype

```
void FJsonArchiveInputFormatterEx::LeaveStreamElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325459)

<a id="sym-325588"></a>

## FJsonArchiveInputFormatterEx::EnterMap

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 59 · prototype

```
void FJsonArchiveInputFormatterEx::EnterMap(int32 & NumElements)
```

[Разбор связанной реализации](symbols-0326.md#sym-325460)

<a id="sym-325589"></a>

## FJsonArchiveInputFormatterEx::LeaveMap

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 60 · prototype

```
void FJsonArchiveInputFormatterEx::LeaveMap()
```

[Разбор связанной реализации](symbols-0326.md#sym-325461)

<a id="sym-325590"></a>

## FJsonArchiveInputFormatterEx::EnterMapElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 61 · prototype

```
void FJsonArchiveInputFormatterEx::EnterMapElement(FString & Name)
```

[Разбор связанной реализации](symbols-0326.md#sym-325462)

<a id="sym-325591"></a>

## FJsonArchiveInputFormatterEx::LeaveMapElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 62 · prototype

```
void FJsonArchiveInputFormatterEx::LeaveMapElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325463)

<a id="sym-325592"></a>

## FJsonArchiveInputFormatterEx::EnterAttributedValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 64 · prototype

```
void FJsonArchiveInputFormatterEx::EnterAttributedValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325464)

<a id="sym-325593"></a>

## FJsonArchiveInputFormatterEx::EnterAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 65 · prototype

```
void FJsonArchiveInputFormatterEx::EnterAttribute(FArchiveFieldName AttributeName)
```

[Разбор связанной реализации](symbols-0326.md#sym-325465)

<a id="sym-325594"></a>

## FJsonArchiveInputFormatterEx::EnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 66 · prototype

```
void FJsonArchiveInputFormatterEx::EnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325466)

<a id="sym-325595"></a>

## FJsonArchiveInputFormatterEx::LeaveAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 67 · prototype

```
void FJsonArchiveInputFormatterEx::LeaveAttribute()
```

[Разбор связанной реализации](symbols-0326.md#sym-325468)

<a id="sym-325596"></a>

## FJsonArchiveInputFormatterEx::LeaveAttributedValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 68 · prototype

```
void FJsonArchiveInputFormatterEx::LeaveAttributedValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325469)

<a id="sym-325597"></a>

## FJsonArchiveInputFormatterEx::TryEnterAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 69 · prototype

```
bool FJsonArchiveInputFormatterEx::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSavin)
```

[Разбор связанной реализации](symbols-0326.md#sym-325470)

<a id="sym-325598"></a>

## FJsonArchiveInputFormatterEx::TryEnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 70 · prototype

```
bool FJsonArchiveInputFormatterEx::TryEnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325467)

<a id="sym-325599"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 72 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(uint8 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325471)

<a id="sym-325600"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 73 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(uint16 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325472)

<a id="sym-325601"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 74 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(uint32 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325473)

<a id="sym-325602"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 75 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(uint64 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325474)

<a id="sym-325603"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 76 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(int8 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325475)

<a id="sym-325604"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 77 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(int16 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325476)

<a id="sym-325605"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 78 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(int32 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325477)

<a id="sym-325606"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 79 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(int64 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325478)

<a id="sym-325607"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 80 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(float & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325479)

<a id="sym-325608"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 81 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(double & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325480)

<a id="sym-325609"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 82 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(bool & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325481)

<a id="sym-325610"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 83 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(UTF32CHAR & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325482)

<a id="sym-325611"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 84 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(FString & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325483)

<a id="sym-325612"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 85 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(FName & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325484)

<a id="sym-325613"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 86 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(UObject * & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325485)

<a id="sym-325614"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 88 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(Verse::VCell * & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325486)

<a id="sym-325615"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 90 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(FText & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325487)

<a id="sym-325616"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 91 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325488)

<a id="sym-325617"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 92 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325489)

<a id="sym-325618"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 93 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325490)

<a id="sym-325619"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 94 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325491)

<a id="sym-325620"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 95 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325492)

<a id="sym-325621"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 96 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(TArray<uint8> & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325493)

<a id="sym-325622"></a>

## FJsonArchiveInputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 97 · prototype

```
void FJsonArchiveInputFormatterEx::Serialize(void * Data,uint64 DataSize)
```

[Разбор связанной реализации](symbols-0326.md#sym-325494)

<a id="sym-325623"></a>

## FJsonArchiveInputFormatterEx::IsNestedObject

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 100 · prototype

```
bool FJsonArchiveInputFormatterEx::IsNestedObject()
```

[Разбор связанной реализации](symbols-0326.md#sym-325495)

<a id="sym-325624"></a>

## FJsonArchiveInputFormatterEx::LoadNestedObject

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 101 · prototype

```
UObject * FJsonArchiveInputFormatterEx::LoadNestedObject()
```

[Разбор связанной реализации](symbols-0326.md#sym-325496)

<a id="sym-325625"></a>

## FJsonArchiveInputFormatterEx::FObjectRecord::FObjectRecord

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 107 · function

```
FJsonArchiveInputFormatterEx::FObjectRecord::FObjectRecord(TSharedPtr<FJsonObject> InJsonObject,int64 InValueCount)
```

AST · строки 107–112

```
108 Инициализирует — : JsonObject(InJsonObject) , ValueCountOnCreation(InValueCount)
110 Пустое тело функции.
```

<a id="sym-325626"></a>

## FJsonArchiveInputFormatterEx::EscapeFieldName

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 125 · prototype

```
FString FJsonArchiveInputFormatterEx::EscapeFieldName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0326.md#sym-325497)

<a id="sym-325627"></a>

## FJsonArchiveInputFormatterEx::UnescapeFieldName

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 126 · prototype

```
FString FJsonArchiveInputFormatterEx::UnescapeFieldName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0326.md#sym-325498)

<a id="sym-325628"></a>

## FJsonArchiveInputFormatterEx::GetValueType

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveInputFormatterEx.h, строка 128 · prototype

```
EArchiveValueType FJsonArchiveInputFormatterEx::GetValueType(const FJsonValue & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325499)

<a id="sym-325629"></a>

## FJsonArchiveOutputFormatterEx::FJsonArchiveOutputFormatterEx

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 30 · prototype

```
FJsonArchiveOutputFormatterEx::FJsonArchiveOutputFormatterEx(FArchive & InInner)
```

[Разбор связанной реализации](symbols-0326.md#sym-325501)

<a id="sym-325630"></a>

## FJsonArchiveOutputFormatterEx::SerializeObjectsInPlace

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 33 · function

```
void FJsonArchiveOutputFormatterEx::SerializeObjectsInPlace(bool bEnabled)
```

Выполняет присваивание bSerializeObjectsInPlace из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в bSerializeObjectsInPlace значение bEnabled
```

<a id="sym-325631"></a>

## FJsonArchiveOutputFormatterEx::SerializeSoftObjectsInPlace

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 34 · function

```
void FJsonArchiveOutputFormatterEx::SerializeSoftObjectsInPlace(bool bEnabled)
```

Выполняет присваивание bSerializeSoftObjectsInPlace из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в bSerializeSoftObjectsInPlace значение bEnabled
```

<a id="sym-325632"></a>

## FJsonArchiveOutputFormatterEx::GetUnderlyingArchive

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 36 · prototype

```
FArchive & FJsonArchiveOutputFormatterEx::GetUnderlyingArchive()
```

[Разбор связанной реализации](symbols-0326.md#sym-325503)

<a id="sym-325633"></a>

## FJsonArchiveOutputFormatterEx::HasDocumentTree

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 38 · prototype

```
bool FJsonArchiveOutputFormatterEx::HasDocumentTree() const
```

[Разбор связанной реализации](symbols-0326.md#sym-325504)

<a id="sym-325634"></a>

## FJsonArchiveOutputFormatterEx::EnterRecord

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 40 · prototype

```
void FJsonArchiveOutputFormatterEx::EnterRecord()
```

[Разбор связанной реализации](symbols-0326.md#sym-325505)

<a id="sym-325635"></a>

## FJsonArchiveOutputFormatterEx::LeaveRecord

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 41 · prototype

```
void FJsonArchiveOutputFormatterEx::LeaveRecord()
```

[Разбор связанной реализации](symbols-0326.md#sym-325506)

<a id="sym-325636"></a>

## FJsonArchiveOutputFormatterEx::EnterField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 42 · prototype

```
void FJsonArchiveOutputFormatterEx::EnterField(FArchiveFieldName Name)
```

[Разбор связанной реализации](symbols-0326.md#sym-325507)

<a id="sym-325637"></a>

## FJsonArchiveOutputFormatterEx::LeaveField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 43 · prototype

```
void FJsonArchiveOutputFormatterEx::LeaveField()
```

[Разбор связанной реализации](symbols-0326.md#sym-325508)

<a id="sym-325638"></a>

## FJsonArchiveOutputFormatterEx::TryEnterField

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 44 · prototype

```
bool FJsonArchiveOutputFormatterEx::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

[Разбор связанной реализации](symbols-0326.md#sym-325509)

<a id="sym-325639"></a>

## FJsonArchiveOutputFormatterEx::EnterArray

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 46 · prototype

```
void FJsonArchiveOutputFormatterEx::EnterArray(int32 & NumElements)
```

[Разбор связанной реализации](symbols-0326.md#sym-325510)

<a id="sym-325640"></a>

## FJsonArchiveOutputFormatterEx::LeaveArray

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 47 · prototype

```
void FJsonArchiveOutputFormatterEx::LeaveArray()
```

[Разбор связанной реализации](symbols-0326.md#sym-325511)

<a id="sym-325641"></a>

## FJsonArchiveOutputFormatterEx::EnterArrayElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 48 · prototype

```
void FJsonArchiveOutputFormatterEx::EnterArrayElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325512)

<a id="sym-325642"></a>

## FJsonArchiveOutputFormatterEx::LeaveArrayElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 49 · prototype

```
void FJsonArchiveOutputFormatterEx::LeaveArrayElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325513)

<a id="sym-325643"></a>

## FJsonArchiveOutputFormatterEx::EnterStream

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 51 · prototype

```
void FJsonArchiveOutputFormatterEx::EnterStream()
```

[Разбор связанной реализации](symbols-0326.md#sym-325514)

<a id="sym-325644"></a>

## FJsonArchiveOutputFormatterEx::LeaveStream

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 52 · prototype

```
void FJsonArchiveOutputFormatterEx::LeaveStream()
```

[Разбор связанной реализации](symbols-0326.md#sym-325515)

<a id="sym-325645"></a>

## FJsonArchiveOutputFormatterEx::EnterStreamElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 53 · prototype

```
void FJsonArchiveOutputFormatterEx::EnterStreamElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325516)

<a id="sym-325646"></a>

## FJsonArchiveOutputFormatterEx::LeaveStreamElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 54 · prototype

```
void FJsonArchiveOutputFormatterEx::LeaveStreamElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325517)

<a id="sym-325647"></a>

## FJsonArchiveOutputFormatterEx::EnterMap

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 56 · prototype

```
void FJsonArchiveOutputFormatterEx::EnterMap(int32 & NumElements)
```

[Разбор связанной реализации](symbols-0326.md#sym-325518)

<a id="sym-325648"></a>

## FJsonArchiveOutputFormatterEx::LeaveMap

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 57 · prototype

```
void FJsonArchiveOutputFormatterEx::LeaveMap()
```

[Разбор связанной реализации](symbols-0326.md#sym-325519)

<a id="sym-325649"></a>

## FJsonArchiveOutputFormatterEx::EnterMapElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 58 · prototype

```
void FJsonArchiveOutputFormatterEx::EnterMapElement(FString & Name)
```

[Разбор связанной реализации](symbols-0326.md#sym-325520)

<a id="sym-325650"></a>

## FJsonArchiveOutputFormatterEx::LeaveMapElement

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 59 · prototype

```
void FJsonArchiveOutputFormatterEx::LeaveMapElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325521)

<a id="sym-325651"></a>

## FJsonArchiveOutputFormatterEx::EnterAttributedValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 61 · prototype

```
void FJsonArchiveOutputFormatterEx::EnterAttributedValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325522)

<a id="sym-325652"></a>

## FJsonArchiveOutputFormatterEx::EnterAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 62 · prototype

```
void FJsonArchiveOutputFormatterEx::EnterAttribute(FArchiveFieldName AttributeName)
```

[Разбор связанной реализации](symbols-0326.md#sym-325523)

<a id="sym-325653"></a>

## FJsonArchiveOutputFormatterEx::EnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 63 · prototype

```
void FJsonArchiveOutputFormatterEx::EnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325526)

<a id="sym-325654"></a>

## FJsonArchiveOutputFormatterEx::LeaveAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 64 · prototype

```
void FJsonArchiveOutputFormatterEx::LeaveAttribute()
```

[Разбор связанной реализации](symbols-0326.md#sym-325524)

<a id="sym-325655"></a>

## FJsonArchiveOutputFormatterEx::LeaveAttributedValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 65 · prototype

```
void FJsonArchiveOutputFormatterEx::LeaveAttributedValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325525)

<a id="sym-325656"></a>

## FJsonArchiveOutputFormatterEx::TryEnterAttribute

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 66 · prototype

```
bool FJsonArchiveOutputFormatterEx::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSaving)
```

[Разбор связанной реализации](symbols-0326.md#sym-325528)

<a id="sym-325657"></a>

## FJsonArchiveOutputFormatterEx::TryEnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 68 · prototype

```
bool FJsonArchiveOutputFormatterEx::TryEnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325527)

<a id="sym-325658"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 70 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(uint8 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325529)

<a id="sym-325659"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 71 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(uint16 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325530)

<a id="sym-325660"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 72 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(uint32 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325531)

<a id="sym-325661"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 73 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(uint64 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325532)

<a id="sym-325662"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 74 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(int8 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325533)

<a id="sym-325663"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 75 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(int16 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325534)

<a id="sym-325664"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 76 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(int32 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325535)

<a id="sym-325665"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 77 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(int64 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325536)

<a id="sym-325666"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 78 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(float & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325537)

<a id="sym-325667"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 79 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(double & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325538)

<a id="sym-325668"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 80 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(bool & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325539)

<a id="sym-325669"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 81 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(UTF32CHAR & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325540)

<a id="sym-325670"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 82 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(FString & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325541)

<a id="sym-325671"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 83 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(FName & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325542)

<a id="sym-325672"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 84 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(UObject * & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325543)

<a id="sym-325673"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 86 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(Verse::VCell * & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325544)

<a id="sym-325674"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 88 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(FText & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325545)

<a id="sym-325675"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 89 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325546)

<a id="sym-325676"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 90 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325547)

<a id="sym-325677"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 91 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325548)

<a id="sym-325678"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 92 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325549)

<a id="sym-325679"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 93 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325550)

<a id="sym-325680"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 94 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(TArray<uint8> & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325551)

<a id="sym-325681"></a>

## FJsonArchiveOutputFormatterEx::Serialize

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 95 · prototype

```
void FJsonArchiveOutputFormatterEx::Serialize(void * Data,uint64 DataSize)
```

[Разбор связанной реализации](symbols-0326.md#sym-325552)

<a id="sym-325682"></a>

## FJsonArchiveOutputFormatterEx::SetObjectIndicesMap

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 97 · function

```
void FJsonArchiveOutputFormatterEx::SetObjectIndicesMap(const TMap<UObject *,FPackageIndex> * InObjectIndicesMap)
```

Выполняет присваивание ObjectIndicesMap из InObjectIndicesMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в ObjectIndicesMap значение InObjectIndicesMap
```

<a id="sym-325683"></a>

## FJsonArchiveOutputFormatterEx::Write

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 116 · prototype

```
void FJsonArchiveOutputFormatterEx::Write(ANSICHAR Character)
```

[Разбор связанной реализации](symbols-0326.md#sym-325553)

<a id="sym-325684"></a>

## FJsonArchiveOutputFormatterEx::Write

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 118 · prototype

```
void FJsonArchiveOutputFormatterEx::Write(const ANSICHAR * Text)
```

[Разбор связанной реализации](symbols-0326.md#sym-325554)

<a id="sym-325685"></a>

## FJsonArchiveOutputFormatterEx::Write

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 119 · prototype

```
void FJsonArchiveOutputFormatterEx::Write(const FString & Text)
```

[Разбор связанной реализации](symbols-0326.md#sym-325555)

<a id="sym-325686"></a>

## FJsonArchiveOutputFormatterEx::WriteFieldName

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 121 · prototype

```
void FJsonArchiveOutputFormatterEx::WriteFieldName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0326.md#sym-325556)

<a id="sym-325687"></a>

## FJsonArchiveOutputFormatterEx::WriteValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 122 · prototype

```
void FJsonArchiveOutputFormatterEx::WriteValue(const FString & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325557)

<a id="sym-325688"></a>

## FJsonArchiveOutputFormatterEx::WriteOptionalComma

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 124 · prototype

```
void FJsonArchiveOutputFormatterEx::WriteOptionalComma()
```

[Разбор связанной реализации](symbols-0326.md#sym-325558)

<a id="sym-325689"></a>

## FJsonArchiveOutputFormatterEx::WriteOptionalNewline

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 125 · prototype

```
void FJsonArchiveOutputFormatterEx::WriteOptionalNewline()
```

[Разбор связанной реализации](symbols-0326.md#sym-325559)

<a id="sym-325690"></a>

## FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockOpening

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 126 · prototype

```
void FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockOpening()
```

[Разбор связанной реализации](symbols-0326.md#sym-325560)

<a id="sym-325691"></a>

## FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockValue

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 127 · prototype

```
void FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325561)

<a id="sym-325692"></a>

## FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockClosing

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 128 · prototype

```
void FJsonArchiveOutputFormatterEx::WriteOptionalAttributedBlockClosing()
```

[Разбор связанной реализации](symbols-0326.md#sym-325562)

<a id="sym-325693"></a>

## FJsonArchiveOutputFormatterEx::SerializeStringInternal

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 130 · prototype

```
void FJsonArchiveOutputFormatterEx::SerializeStringInternal(const FString & String)
```

[Разбор связанной реализации](symbols-0326.md#sym-325563)

<a id="sym-325694"></a>

## FJsonArchiveOutputFormatterEx::IsObjectAllowed

Plugins/Experimental/SerializationUtils/Source/JsonSerialization/Public/Formatters/JsonArchiveOutputFormatterEx.h, строка 132 · prototype

```
bool FJsonArchiveOutputFormatterEx::IsObjectAllowed(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0326.md#sym-325564)

<a id="sym-325695"></a>

## FXmlStructSerializerBackend::FImpl::FImpl

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Backends/XmlStructSerializerBackend.cpp, строка 19 · function

```
FXmlStructSerializerBackend::FImpl::FImpl()
```

AST · строки 19–28

```
21 Объявляет — pugi::xml_node decl = XmlDoc.prepend_child(pugi::node_declaration);
22 Записывает в decl.append_attribute("version") значение "1.0"
23 Записывает в decl.append_attribute("encoding") значение "utf-8"
25 Записывает в XmlElement значение XmlDoc.append_child()
26 Вызывает XmlElement.set_name("StructFileDocument")
27 Записывает в XmlElement.append_attribute(("Version")) значение "1.0"
```

<a id="sym-325696"></a>

## FXmlStructSerializerBackend::FXmlStructSerializerBackend

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Backends/XmlStructSerializerBackend.cpp, строка 35 · function

```
FXmlStructSerializerBackend::FXmlStructSerializerBackend(FArchive & InArchive,const EStructSerializerBackendFlags InFlags)
```

AST · строки 35–41

```
37 Инициализирует — : Impl(new FImpl) , Flags(InFlags)
40 Записывает в Impl->XmlWriter значение MakeUnique<FXmlWriter>(&InArchive)
```

<a id="sym-325697"></a>

## FXmlStructSerializerBackend::~FXmlStructSerializerBackend

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Backends/XmlStructSerializerBackend.cpp, строка 43 · function

```
FXmlStructSerializerBackend::~FXmlStructSerializerBackend()
```

AST · строки 43–46

```
45 Операция — delete Impl
```

<a id="sym-325698"></a>

## FXmlStructSerializerBackend::SaveDocument

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Backends/XmlStructSerializerBackend.cpp, строка 48 · function

```
void FXmlStructSerializerBackend::SaveDocument(EXmlSerializationEncoding InEncoding)
```

AST · строки 48–53

```
50 Объявляет — using namespace UE::XmlSerialization::Private;
51 Объявляет — const pugi::xml_encoding encoding = Utils::ToPugiEncoding(InEncoding);
52 Вызывает Impl->XmlDoc.save(*Impl->XmlWriter, "  ", pugi::format_default, encoding)
```

<a id="sym-325699"></a>

## FXmlStructSerializerBackend::BeginArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Backends/XmlStructSerializerBackend.cpp, строка 55 · function

```
void FXmlStructSerializerBackend::BeginArray(const FStructSerializerState & InState)
```

AST · строки 55–69

```
57 Объявляет — pugi::xml_node ArrayElement = Impl->XmlElement.append_child(pugi::node_element);
58 Вызывает ArrayElement.set_name("Array")
59 Если (InState.ValueProperty)
61   Записывает в ArrayElement.append_attribute("Name") значение STRING_CAST_UE_TO_PUGI(*InState.ValueProperty->GetName())
62   Записывает в ArrayElement.append_attribute("Type") значение STRING_CAST_UE_TO_PUGI(*InState.ValueProperty->GetClass()->GetName())
64 Если (InState.ValueType)
66   Записывает в ArrayElement.append_attribute("ValueType") значение STRING_CAST_UE_TO_PUGI(*InState.ValueType->GetName())
68 Записывает в Impl->XmlElement значение ArrayElement
```

<a id="sym-325700"></a>

## FXmlStructSerializerBackend::BeginStructure

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Backends/XmlStructSerializerBackend.cpp, строка 71 · function

```
void FXmlStructSerializerBackend::BeginStructure(const FStructSerializerState & InState)
```

AST · строки 71–85

```
73 Объявляет — pugi::xml_node StructElement = Impl->XmlElement.append_child(pugi::node_element);
74 Вызывает StructElement.set_name("Struct")
75 Если (InState.ValueProperty)
77   Записывает в StructElement.append_attribute("Name") значение STRING_CAST_UE_TO_PUGI(*InState.ValueProperty->GetName())
78   Записывает в StructElement.append_attribute("Type") значение STRING_CAST_UE_TO_PUGI(*InState.ValueProperty->GetClass()->GetName())
80 Если (InState.ValueType)
82   Записывает в StructElement.append_attribute("ValueType") значение STRING_CAST_UE_TO_PUGI(*InState.ValueType->GetName())
84 Записывает в Impl->XmlElement значение StructElement
```

<a id="sym-325701"></a>

## FXmlStructSerializerBackend::EndArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Backends/XmlStructSerializerBackend.cpp, строка 88 · function

```
void FXmlStructSerializerBackend::EndArray(const FStructSerializerState &)
```

AST · строки 88–92

```
91 Записывает в Impl->XmlElement значение Impl->XmlElement.parent()
```

<a id="sym-325702"></a>

## FXmlStructSerializerBackend::EndStructure

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Backends/XmlStructSerializerBackend.cpp, строка 95 · function

```
void FXmlStructSerializerBackend::EndStructure(const FStructSerializerState &)
```

AST · строки 95–99

```
98 Записывает в Impl->XmlElement значение Impl->XmlElement.parent()
```

<a id="sym-325703"></a>

## FXmlStructSerializerBackend::WriteComment

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Backends/XmlStructSerializerBackend.cpp, строка 101 · function

```
void FXmlStructSerializerBackend::WriteComment(const FString & InComment)
```

AST · строки 101–105

```
103 Объявляет — pugi::xml_node Child = Impl->XmlElement.append_child(pugi::node_comment);
104 Вызывает Child.set_value(STRING_CAST_UE_TO_PUGI(*InComment))
```

<a id="sym-325704"></a>

## FXmlStructSerializerBackend::WriteProperty

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Backends/XmlStructSerializerBackend.cpp, строка 107 · function

```
void FXmlStructSerializerBackend::WriteProperty(const FStructSerializerState & InState,int32 InArrayIndex)
```

AST · строки 107–245

```
110 Объявляет — pugi::xml_node PropertyElement = Impl->XmlElement.append_child(pugi::node_element);
111 Вызывает PropertyElement.set_name("Property")
112 Записывает в PropertyElement.append_attribute("Name") значение STRING_CAST_UE_TO_PUGI(*InState.ValueProperty->GetName())
113 Записывает в PropertyElement.append_attribute("Type") значение STRING_CAST_UE_TO_PUGI(*InState.ValueProperty->GetClass()->GetName())
114 Если (InState.ValueType)
116   Записывает в PropertyElement.append_attribute("ValueType") значение STRING_CAST_UE_TO_PUGI(*InState.ValueType->GetName())
118 Объявляет — pugi::xml_attribute ValueAttribute = PropertyElement.append_attribute("Value");
121 Если (InState.FieldType == FBoolProperty::StaticClass())
123   Вызывает ValueAttribute.set_value(CastFieldChecked<FBoolProperty>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))
127 Иначе
127   Если (InState.FieldType == FEnumProperty::StaticClass())
129     Объявляет — FEnumProperty* EnumProperty = CastFieldChecked<FEnumProperty>(InState.ValueProperty);
131     Вызывает ValueAttribute.set_value(STRING_CAST_UE_TO_PUGI(*EnumProperty->GetEnum()->GetNameStringByValue(EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(EnumProperty->ContainerPtrToValuePtr<void>(InState.ValueData, InArrayIndex)))))
133   Иначе
133     Если (InState.FieldType == FByteProperty::StaticClass())
135       Объявляет — FByteProperty* ByteProperty = CastFieldChecked<FByteProperty>(InState.ValueProperty);
137       Если (ByteProperty->IsEnum())
139         Вызывает ValueAttribute.set_value(STRING_CAST_UE_TO_PUGI(*ByteProperty->Enum->GetNameStringByValue(ByteProperty->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))))
141       Иначе
143         Вызывает ValueAttribute.set_value((int)ByteProperty->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))
148     Иначе
148       Если (InState.FieldType == FDoubleProperty::StaticClass())
150         Вызывает ValueAttribute.set_value(CastFieldChecked<FDoubleProperty>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))
152       Иначе
152         Если (InState.FieldType == FFloatProperty::StaticClass())
154           Вызывает ValueAttribute.set_value(CastFieldChecked<FFloatProperty>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))
158         Иначе
158           Если (InState.FieldType == FIntProperty::StaticClass())
160             Вызывает ValueAttribute.set_value((int)CastFieldChecked<FIntProperty>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))
162           Иначе
162             Если (InState.FieldType == FInt8Property::StaticClass())
164               Вызывает ValueAttribute.set_value((int)CastFieldChecked<FInt8Property>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))
166             Иначе
166               Если (InState.FieldType == FInt16Property::StaticClass())
168                 Вызывает ValueAttribute.set_value((int)CastFieldChecked<FInt16Property>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))
170               Иначе
170                 Если (InState.FieldType == FInt64Property::StaticClass())
172                   Вызывает ValueAttribute.set_value((long long)CastFieldChecked<FInt64Property>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))
176                 Иначе
176                   Если (InState.FieldType == FUInt16Property::StaticClass())
178                     Вызывает ValueAttribute.set_value((unsigned int)CastFieldChecked<FUInt16Property>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))
180                   Иначе
180                     Если (InState.FieldType == FUInt32Property::StaticClass())
182                       Вызывает ValueAttribute.set_value((unsigned int)CastFieldChecked<FUInt32Property>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))
184                     Иначе
184                       Если (InState.FieldType == FUInt64Property::StaticClass())
186                         Вызывает ValueAttribute.set_value((unsigned long long)CastFieldChecked<FUInt64Property>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex))
190                       Иначе
190                         Если (InState.FieldType == FNameProperty::StaticClass())
192                           Вызывает ValueAttribute.set_value(STRING_CAST_UE_TO_PUGI(*CastFieldChecked<FNameProperty>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex).ToString()))
194                         Иначе
194                           Если (InState.FieldType == FStrProperty::StaticClass())
196                             Вызывает ValueAttribute.set_value(STRING_CAST_UE_TO_PUGI(*CastFieldChecked<FStrProperty>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex)))
198                           Иначе
198                             Если (InState.FieldType == FTextProperty::StaticClass())
200                               Объявляет — const FText& TextValue = CastFieldChecked<FTextProperty>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex);
201                               Если (EnumHasAnyFlags(Flags, EStructSerializerBackendFlags::WriteTextAsComplexString))
203                                 Объявляет — FString TextValueString;
204                                 Вызывает FTextStringHelper::WriteToBuffer(TextValueString, TextValue)
205                                 Вызывает ValueAttribute.set_value(STRING_CAST_UE_TO_PUGI(*TextValueString))
207                               Иначе
209                                 Вызывает ValueAttribute.set_value(STRING_CAST_UE_TO_PUGI(*TextValue.ToString()))
214                             Иначе
214                               Если (InState.FieldType == FSoftClassProperty::StaticClass())
216                                 Объявляет — FSoftObjectPtr const& Value = CastFieldChecked<FSoftClassProperty>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex);
217                                 Вызывает ValueAttribute.set_value(STRING_CAST_UE_TO_PUGI(*(Value.IsValid() ? Value->GetPathName() : FString())))
219                               Иначе
219                                 Если (InState.FieldType == FWeakObjectProperty::StaticClass())
221                                   Объявляет — FWeakObjectPtr const& Value = CastFieldChecked<FWeakObjectProperty>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex);
222                                   Вызывает ValueAttribute.set_value(STRING_CAST_UE_TO_PUGI(*(Value.IsValid() ? Value.Get()->GetPathName() : FString())))
224                                 Иначе
224                                   Если (InState.FieldType == FSoftObjectProperty::StaticClass())
226                                     Объявляет — FSoftObjectPtr const& Value = CastFieldChecked<FSoftObjectProperty>(InState.ValueProperty)->GetPropertyValue_InContainer(InState.ValueData, InArrayIndex);
227                                     Вызывает ValueAttribute.set_value(STRING_CAST_UE_TO_PUGI(*Value.ToString()))
229                                   Иначе
229                                     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InState.ValueProperty))
234                                       Объявляет — UObject* const Value = ObjectProperty->GetObjectPropertyValue_InContainer(InState.ValueData, InArrayIndex);
235                                       Вызывает ValueAttribute.set_value(STRING_CAST_UE_TO_PUGI(*(Value ? Value->GetPathName() : FString())))
238                                     Иначе
240                                       Объявляет — const FString ValueType = InState.ValueType != nullptr ? InState.ValueType->GetFName().ToString() : TEXT("unknown");
241                                       Вызывает UE_LOGF(LogXmlSerialization, Verbose, "FXmlStructSerializerBackend: Property %ls cannot be serialized, because its type (%ls) is not supported" , *InState.ValueProperty->GetFName().ToString() , *ValueType)
```

<a id="sym-325705"></a>

## FXmlArchiveInputFormatter::FImpl::FImpl

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 25 · function

```
FXmlArchiveInputFormatter::FImpl::FImpl()
```

Передаёт управление XmlElements.Reserve с аргументами 64. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает XmlElements.Reserve(64)
```

<a id="sym-325706"></a>

## FXmlArchiveInputFormatter::FImpl::FImpl

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 31 · function

```
FXmlArchiveInputFormatter::FImpl::FImpl(const FImpl & InOther)
```

AST · строки 31–37

```
33 Вызывает XmlDocument.reset(InOther.XmlDocument)
34 Записывает в XmlParseResult значение InOther.XmlParseResult
35 Объявляет — const std::string NodePath = InOther.XmlElements.Top().path();
36 Вызывает XmlElements.Push(XmlDocument.first_element_by_path(NodePath.c_str()))
```

<a id="sym-325707"></a>

## FXmlArchiveInputFormatter::FImpl::Pop

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 39 · function

```
bool FXmlArchiveInputFormatter::FImpl::Pop(const TCHAR * InFuncName,const TCHAR * InTagName)
```

AST · строки 39–53

```
41 Объявляет — using namespace UE::XmlSerialization::Private;
44 Если (!Utils::IsElementA(XmlElements.Top(), InTagName))
46   Вызывает UE_LOGF(LogXmlSerialization, Warning, "FXmlArchiveInputFormatter::%ls: Requested to leave \"%ls\", but it is \"%ls\".", InFuncName, InTagName, *Utils::GetInfo(XmlElements.Top()))
51 Вызывает XmlElements.Pop()
52 Возвращает true
```

<a id="sym-325708"></a>

## FXmlArchiveInputFormatter::FImpl::Push

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 55 · function

```
void FXmlArchiveInputFormatter::FImpl::Push(const pugi::xml_node & InXmlNode)
```

Передаёт управление XmlElements.Push с аргументами InXmlNode. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает XmlElements.Push(InXmlNode)
```

<a id="sym-325709"></a>

## FXmlArchiveInputFormatter::FImpl::GetValueAttrib

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 60 · function

```
pugi::xml_attribute FXmlArchiveInputFormatter::FImpl::GetValueAttrib() const
```

AST · строки 60–71

```
62 Объявляет — using namespace UE::XmlSerialization::Private;
63 Объявляет — const pugi::xml_attribute Attrib = !XmlAttrib.empty() ? XmlAttrib : XmlElement().attribute("Value");
64 Если (Attrib.empty())
66   Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::Serialize: No current attribute. Current Node: \"%ls\"", *Utils::GetInfo(XmlElement()))
70 Возвращает Attrib
```

<a id="sym-325710"></a>

## FXmlArchiveInputFormatter::FImpl::XmlElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 74 · function

```
const pugi::xml_node & FXmlArchiveInputFormatter::FImpl::XmlElement() const
```

Возвращает результат XmlElements.Top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–74

```
74 Возвращает XmlElements.Top()
```

<a id="sym-325711"></a>

## FXmlArchiveInputFormatter::FImpl::XmlElementMutable

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 76 · function

```
pugi::xml_node & FXmlArchiveInputFormatter::FImpl::XmlElementMutable()
```

Возвращает результат XmlElements.Top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 76–76

```
76 Возвращает XmlElements.Top()
```

<a id="sym-325712"></a>

## FXmlArchiveInputFormatter::FXmlArchiveInputFormatter

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 98 · function

```
FXmlArchiveInputFormatter::FXmlArchiveInputFormatter(FArchive & InInner,UObject * InRootObject,const TFunction<UObject * (const FPackageIndex)> & InResolveObject)
```

AST · строки 98–141

```
99 Инициализирует — : Impl(new FImpl) , Inner(InInner) , ResolveObject(InResolveObject) , RootObject(InRootObject)
104 Вызывает Inner.SetIsTextFormat(true)
105 Записывает в Inner.ArAllowLazyLoading значение false
109 Объявляет — TArray<int8> Buffer;
110 Вызывает Buffer.SetNum(Inner.TotalSize())
111 Вызывает Inner.Serialize(Buffer.GetData(), Buffer.Num())
112 Записывает в Impl->XmlParseResult значение Impl->XmlDocument.load_buffer(Buffer.GetData(), Buffer.Num(), pugi::parse_default | pugi::parse_declaration | pugi::parse_comments)
115 Если (Impl->XmlParseResult.status != pugi::status_ok)
118   Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter: Failed to parse xml document.")
120 Иначе
123   Объявляет — pugi::xml_node RootNode = Impl->XmlDocument.document_element();
124   Если (FCStringAnsi::Strcmp(RootNode.name(), "ObjectFileDocument") != 0)
126     Записывает в RootNode значение RootNode.next_sibling("ObjectFileDocument")
127     Если (RootNode.empty())
129       Записывает в RootNode значение Impl->XmlDocument.document_element().child("ObjectFileDocument")
133   Если (RootNode.empty())
135     Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter: Document is missing the root tag.")
138   Вызывает Impl->Push(RootNode)
```

<a id="sym-325713"></a>

## FXmlArchiveInputFormatter::FXmlArchiveInputFormatter

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 143 · function

```
FXmlArchiveInputFormatter::FXmlArchiveInputFormatter(const FXmlArchiveInputFormatter & InOther)
```

AST · строки 143–150

```
144 Инициализирует — : Impl(new FImpl(*InOther.Impl)) , Inner(InOther.Inner) , ResolveObject(InOther.ResolveObject) , RootObject(InOther.RootObject)
148 Пустое тело функции.
```

<a id="sym-325714"></a>

## FXmlArchiveInputFormatter::~FXmlArchiveInputFormatter

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 152 · function

```
FXmlArchiveInputFormatter::~FXmlArchiveInputFormatter()
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-325715"></a>

## FXmlArchiveInputFormatter::IsParseResultStatusOk

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 156 · function

```
bool FXmlArchiveInputFormatter::IsParseResultStatusOk() const
```

AST · строки 156–159

```
158 Возвращает (Impl->XmlParseResult.status == pugi::status_ok)
```

<a id="sym-325716"></a>

## FXmlArchiveInputFormatter::GetUnderlyingArchive

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 161 · function

```
FArchive & FXmlArchiveInputFormatter::GetUnderlyingArchive()
```

Границы Ctags · строки 161–164

```
163 Возвращает Inner
```

<a id="sym-325717"></a>

## FXmlArchiveInputFormatter::CreateSubtreeReader

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 166 · function

```
FStructuredArchiveFormatter * FXmlArchiveInputFormatter::CreateSubtreeReader()
```

AST · строки 166–173

```
168 Объявляет — FXmlArchiveInputFormatter* Cloned = new FXmlArchiveInputFormatter(*this);
170 Вызывает Cloned->Impl->XmlDocument.append_copy(Impl->XmlElement())
171 Вызывает Cloned->Impl->Push(Cloned->Impl->XmlDocument.document_element())
172 Возвращает Cloned
```

<a id="sym-325718"></a>

## FXmlArchiveInputFormatter::HasDocumentTree

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 175 · function

```
bool FXmlArchiveInputFormatter::HasDocumentTree() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 175–178

```
177 Возвращает true
```

<a id="sym-325719"></a>

## FXmlArchiveInputFormatter::EnterRecord

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 180 · function

```
void FXmlArchiveInputFormatter::EnterRecord()
```

AST · строки 180–192

```
182 Объявляет — using namespace UE::XmlSerialization::Private;
183 Объявляет — const pugi::xml_node RecordElement = Impl->XmlElement().child("Record");
184 Если (RecordElement.empty())
186   Вызывает UE_LOGF(LogXmlSerialization, Warning, "FXmlArchiveInputFormatter::EnterRecord: Node \"%ls\" has no \"Record\" child.", *Utils::GetInfo(Impl->XmlElement()))
191 Вызывает Impl->Push(RecordElement)
```

<a id="sym-325720"></a>

## FXmlArchiveInputFormatter::LeaveRecord

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 194 · function

```
void FXmlArchiveInputFormatter::LeaveRecord()
```

AST · строки 194–197

```
196 Вызывает Impl->Pop(TEXT("LeaveRecord"), TEXT("Record"))
```

<a id="sym-325721"></a>

## FXmlArchiveInputFormatter::EnterField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 199 · function

```
void FXmlArchiveInputFormatter::EnterField(FArchiveFieldName InName)
```

AST · строки 199–213

```
201 Объявляет — using namespace UE::XmlSerialization::Private;
204 Объявляет — const pugi::xml_node FieldElement = Impl->XmlElement().find_child_by_attribute("Field", "Name", STRING_CAST_UE_TO_PUGI(InName.Name));
205 Если (FieldElement.empty())
207   Вызывает UE_LOGF(LogXmlSerialization, Warning, "FXmlArchiveInputFormatter::EnterField: Failed to find Field \"%ls\". Current Node: \"%ls\".", InName.Name, *Utils::GetInfo(Impl->XmlElement()))
212 Вызывает Impl->Push(FieldElement)
```

<a id="sym-325722"></a>

## FXmlArchiveInputFormatter::LeaveField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 215 · function

```
void FXmlArchiveInputFormatter::LeaveField()
```

AST · строки 215–218

```
217 Вызывает Impl->Pop(TEXT("LeaveField"), TEXT("Field"))
```

<a id="sym-325723"></a>

## FXmlArchiveInputFormatter::TryEnterField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 220 · function

```
bool FXmlArchiveInputFormatter::TryEnterField(FArchiveFieldName InName,bool bInEnterWhenSaving)
```

AST · строки 220–230

```
222 Объявляет — const pugi::xml_node FieldElement = Impl->XmlElement().find_child_by_attribute("Field", "Name", STRING_CAST_UE_TO_PUGI(InName.Name));
223 Если (FieldElement.empty())
225   Возвращает false
228 Вызывает Impl->Push(FieldElement)
229 Возвращает true
```

<a id="sym-325724"></a>

## FXmlArchiveInputFormatter::EnterArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 232 · function

```
void FXmlArchiveInputFormatter::EnterArray(int32 & OutNumElements)
```

AST · строки 232–260

```
234 Объявляет — using namespace UE::XmlSerialization::Private;
235 Объявляет — const pugi::xml_node ArrayElement = Impl->XmlElement().child("Array");
237 Если (!ArrayElement.empty())
239   Объявляет — const pugi::xml_attribute SizeAttrib = ArrayElement.attribute("Size");
240   Если (SizeAttrib.empty())
242     Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterArray: Node \"%ls\" doesn't have a \"Size\" attribute.", *Utils::GetInfo(Impl->XmlElement()))
247   Записывает в OutNumElements значение !SizeAttrib.empty() ? SizeAttrib.as_int() : 0
249 Иначе
251   Записывает в OutNumElements значение 0
253   Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterArray: Node \"%ls\" doesn't have an \"Array\" child.", *Utils::GetInfo(Impl->XmlElement()))
258 Записывает в Impl->LastArrayElement значение pugi::xml_node()
259 Вызывает Impl->Push(ArrayElement)
```

<a id="sym-325725"></a>

## FXmlArchiveInputFormatter::LeaveArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 262 · function

```
void FXmlArchiveInputFormatter::LeaveArray()
```

AST · строки 262–266

```
264 Вызывает Impl->Pop(TEXT("LeaveArray"), TEXT("Array"))
265 Записывает в Impl->LastArrayElement значение pugi::xml_node()
```

<a id="sym-325726"></a>

## FXmlArchiveInputFormatter::EnterArrayElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 268 · function

```
void FXmlArchiveInputFormatter::EnterArrayElement()
```

AST · строки 268–297

```
270 Объявляет — using namespace UE::XmlSerialization::Private;
271 Объявляет — pugi::xml_node ArrayElementElement;
273 Если (!Impl->LastArrayElement.empty())
275   Записывает в ArrayElementElement значение Impl->LastArrayElement.next_sibling("ArrayElement")
277   Если (ArrayElementElement.empty())
279     Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterArrayElement: Node \"%ls\" doesn't have a \"ArrayElement\" sibling.", *Utils::GetInfo(Impl->LastArrayElement))
284 Иначе
286   Записывает в ArrayElementElement значение Impl->XmlElement().child("ArrayElement")
288   Если (ArrayElementElement.empty())
290     Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterArrayElement: Node \"%ls\" doesn't have a \"ArrayElement\" child.", *Utils::GetInfo(Impl->XmlElement()))
296 Вызывает Impl->Push(ArrayElementElement)
```

<a id="sym-325727"></a>

## FXmlArchiveInputFormatter::LeaveArrayElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 299 · function

```
void FXmlArchiveInputFormatter::LeaveArrayElement()
```

AST · строки 299–304

```
301 Объявляет — using namespace UE::XmlSerialization::Private;
302 Записывает в Impl->LastArrayElement значение Utils::IsElementA(Impl->XmlElement(),TEXT("ArrayElement")) ? Impl->XmlElement() : pugi::xml_node()
303 Вызывает Impl->Pop(TEXT("LeaveArrayElement"), TEXT("ArrayElement"))
```

<a id="sym-325728"></a>

## FXmlArchiveInputFormatter::EnterStream

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 306 · function

```
void FXmlArchiveInputFormatter::EnterStream()
```

AST · строки 306–320

```
308 Объявляет — using namespace UE::XmlSerialization::Private;
309 Объявляет — const pugi::xml_node StreamElement = Impl->XmlElement().child("Stream");
311 Если (StreamElement.empty())
313   Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterStream: Node \"%ls\" doesn't have a \"Stream\" child.", *Utils::GetInfo(Impl->XmlElement()))
318 Вызывает Impl->Push(StreamElement)
319 Записывает в Impl->LastArrayElement значение pugi::xml_node()
```

<a id="sym-325729"></a>

## FXmlArchiveInputFormatter::LeaveStream

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 322 · function

```
void FXmlArchiveInputFormatter::LeaveStream()
```

AST · строки 322–326

```
324 Вызывает Impl->Pop(TEXT("LeaveStream"), TEXT("Stream"))
325 Записывает в Impl->LastArrayElement значение pugi::xml_node()
```

<a id="sym-325730"></a>

## FXmlArchiveInputFormatter::EnterStreamElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 328 · function

```
void FXmlArchiveInputFormatter::EnterStreamElement()
```

AST · строки 328–357

```
330 Объявляет — using namespace UE::XmlSerialization::Private;
331 Объявляет — pugi::xml_node StreamElementElement;
333 Если (!Impl->LastArrayElement.empty())
335   Записывает в StreamElementElement значение Impl->LastArrayElement.next_sibling("StreamElement")
337   Если (!StreamElementElement.empty())
339     Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterStreamElement: Node \"%ls\" doesn't have a \"StreamElement\" sibling.", *Utils::GetInfo(Impl->LastArrayElement))
344 Иначе
346   Записывает в StreamElementElement значение Impl->XmlElement().child("StreamElement")
348   Если (!StreamElementElement.empty())
350     Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterStreamElement: Node \"%ls\" doesn't have a \"StreamElement\" child.", *Utils::GetInfo(Impl->XmlElement()))
356 Вызывает Impl->Push(StreamElementElement)
```

<a id="sym-325731"></a>

## FXmlArchiveInputFormatter::LeaveStreamElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 359 · function

```
void FXmlArchiveInputFormatter::LeaveStreamElement()
```

AST · строки 359–364

```
361 Объявляет — using namespace UE::XmlSerialization::Private;
362 Записывает в Impl->LastArrayElement значение Utils::IsElementA(Impl->XmlElement(),TEXT("StreamElement")) ? Impl->XmlElement() : pugi::xml_node()
363 Вызывает Impl->Pop(TEXT("LeaveStreamElement"), TEXT("StreamElement"))
```

<a id="sym-325732"></a>

## FXmlArchiveInputFormatter::EnterMap

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 366 · function

```
void FXmlArchiveInputFormatter::EnterMap(int32 & OutNumElements)
```

AST · строки 366–415

```
368 Объявляет — using namespace UE::XmlSerialization::Private;
369 Объявляет — const pugi::xml_node MapElement = Impl->XmlElement().child("Map");
370 Если (!MapElement.empty())
372   Объявляет — const pugi::xml_attribute SizeAttrib = MapElement.attribute("Size");
374   Если (SizeAttrib.empty())
376     Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterMap: Node \"%s\" doesn't have a \"Size\" attribute.", MapElement.name())
379   Записывает в OutNumElements значение !SizeAttrib.empty() ? SizeAttrib.as_int() : 0
381   Вызывает Impl->Push(MapElement)
382   Записывает в Impl->LastArrayElement значение pugi::xml_node()
383   Завершает вызов без значения
388 Объявляет — pugi::xml_node RecordElement = Impl->XmlElement().child("Record");
389 Если (!RecordElement.empty())
392   Записывает в RecordElement.append_attribute("__HACK_SHOULD_BE__") значение "Map"
396   Записывает в OutNumElements значение 0
397   Перебор — for (pugi::xml_node Field : RecordElement.children("Field"))
399     Операция — OutNumElements++
402   Вызывает UE_LOGF(LogXmlSerialization, Verbose, "FXmlArchiveInputFormatter:EnterMap: Fallback: Entering \"Record\" node instead, with %d entries (Fields).", OutNumElements)
403   Вызывает Impl->Push(RecordElement)
404   Записывает в Impl->LastArrayElement значение pugi::xml_node()
405   Завершает вызов без значения
408 Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterMap: Node \"%ls\" doesn't have a \"Map\" (nor \"Record\") child.", *Utils::GetInfo(Impl->XmlElement()))
412 Записывает в OutNumElements значение 0
413 Вызывает Impl->Push(pugi::xml_node())
414 Записывает в Impl->LastArrayElement значение pugi::xml_node()
```

<a id="sym-325733"></a>

## ElementIsARecordButShouldBeAMap

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 417 · function

```
bool ElementIsARecordButShouldBeAMap(const pugi::xml_node & InElement)
```

AST · строки 417–425

```
419 Если (FCStringAnsi::Strcmp(InElement.name(), "Record") == 0)
421   Объявляет — const pugi::xml_attribute HackAttrib = InElement.attribute("__HACK_SHOULD_BE__");
422   Возвращает (!HackAttrib.empty() && FCStringAnsi::Strcmp(HackAttrib.as_string(), "Map") == 0) ? true : false
424 Возвращает false
```

<a id="sym-325734"></a>

## FXmlArchiveInputFormatter::LeaveMap

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 427 · function

```
void FXmlArchiveInputFormatter::LeaveMap()
```

AST · строки 427–438

```
429 Если (ElementIsARecordButShouldBeAMap(Impl->XmlElement()))
431   Вызывает Impl->Pop(TEXT("LeaveMap"), TEXT("Record"))
433 Иначе
435   Вызывает Impl->Pop(TEXT("LeaveMap"), TEXT("Map"))
437 Записывает в Impl->LastArrayElement значение pugi::xml_node()
```

<a id="sym-325735"></a>

## FXmlArchiveInputFormatter::EnterMapElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 440 · function

```
void FXmlArchiveInputFormatter::EnterMapElement(FString & OutName)
```

AST · строки 440–529

```
442 Объявляет — using namespace UE::XmlSerialization::Private;
445 Если (ElementIsARecordButShouldBeAMap(Impl->XmlElement()))
447   Объявляет — pugi::xml_node FieldElement;
449   Если (!Impl->LastArrayElement.empty())
451     Записывает в FieldElement значение Impl->LastArrayElement.next_sibling("Field")
453     Если (FieldElement.empty())
455       Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterMapElement:(Fallback) \"%ls\" node doesn't have a \"Field\" sibling, which was supposed to be a \"MapElement\".", *Utils::GetInfo(Impl->LastArrayElement))
460   Иначе
462     Записывает в FieldElement значение Impl->XmlElement().child("Field")
464     Если (FieldElement.empty())
466       Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterMapElement:(Fallback) \"%ls\" node doesn't have a \"Field\" child, which was supposed to be a \"MapElement\".", *Utils::GetInfo(Impl->XmlElement()))
472   Если (!FieldElement.empty())
474     Объявляет — const pugi::xml_attribute NameAttrib = FieldElement.attribute("Name");
475     Записывает в OutName значение NameAttrib.as_string()
476     Если (NameAttrib.empty())
478       Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterMapElement:(Fallback) \"%ls\" node doesn't have a \"Name\" attribute.", *Utils::GetInfo(FieldElement))
484     Записывает в FieldElement.append_attribute("__HACK_SHOULD_BE__") значение "MapElement"
487   Вызывает Impl->Push(FieldElement)
488   Завершает вызов без значения
491 Объявляет — pugi::xml_node MapElementElement;
493 Если (!Impl->LastArrayElement.empty())
495   Записывает в MapElementElement значение Impl->LastArrayElement.next_sibling("MapElement")
497   Если (MapElementElement.empty())
499     Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterMapElement: \"%ls\" node doesn't have a \"MapElement\" sibling.", *Utils::GetInfo(Impl->LastArrayElement))
504 Иначе
506   Записывает в MapElementElement значение Impl->XmlElement().child("MapElement")
508   Если (MapElementElement.empty())
510     Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterMapElement: \"%ls\" node doesn't have a \"MapElement\" child.", *Utils::GetInfo(Impl->XmlElement()))
516 Если (!MapElementElement.empty())
518   Объявляет — const pugi::xml_attribute NameAttrib = MapElementElement.attribute("Name");
519   Записывает в OutName значение NameAttrib.as_string()
520   Если (NameAttrib.empty())
522     Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterMapElement: \"%ls\" node doesn't have a \"Name\" attribute.", *Utils::GetInfo(MapElementElement))
528 Вызывает Impl->Push(MapElementElement)
```

<a id="sym-325736"></a>

## FXmlArchiveInputFormatter::LeaveMapElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 531 · function

```
void FXmlArchiveInputFormatter::LeaveMapElement()
```

AST · строки 531–554

```
533 Объявляет — using namespace UE::XmlSerialization::Private;
536 Объявляет — const pugi::xml_attribute HackAttrib = Impl->XmlElement().attribute("__HACK_SHOULD_BE__");
537 Если (!HackAttrib.empty())
540   Если (Utils::IsElementA(Impl->XmlElement(), TEXT("Value")))
542     Вызывает Impl->Pop(TEXT("LeaveMapElement"), TEXT("Value"))
546   Записывает в Impl->LastArrayElement значение Utils::IsElementA(Impl->XmlElement(),TEXT("Field")) ? Impl->XmlElement() : pugi::xml_node()
547   Вызывает Impl->Pop(TEXT("LeaveMapElement"), TEXT("Field"))
549 Иначе
551   Записывает в Impl->LastArrayElement значение Utils::IsElementA(Impl->XmlElement(),TEXT("MapElement")) ? Impl->XmlElement() : pugi::xml_node()
552   Вызывает Impl->Pop(TEXT("LeaveMapElement"), TEXT("MapElement"))
```

<a id="sym-325737"></a>

## FXmlArchiveInputFormatter::EnterAttributedValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 556 · function

```
void FXmlArchiveInputFormatter::EnterAttributedValue()
```

AST · строки 556–567

```
558 Объявляет — using namespace UE::XmlSerialization::Private;
559 Объявляет — const pugi::xml_node ValueElement = Impl->XmlElement().child("AttributedValue");
560 Если (ValueElement.empty())
562   Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterAttributedValue: Node \"%ls\" doesn't have an \"AttributedValue\" child.", *Utils::GetInfo(Impl->XmlElement()))
566 Вызывает Impl->Push(ValueElement)
```

<a id="sym-325738"></a>

## FXmlArchiveInputFormatter::EnterAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 569 · function

```
void FXmlArchiveInputFormatter::EnterAttribute(FArchiveFieldName AttributeName)
```

AST · строки 569–581

```
571 Объявляет — using namespace UE::XmlSerialization::Private;
572 Объявляет — const pugi::xml_node AttributeElement = Impl->XmlElement().find_child_by_attribute("Attribute", "Name", STRING_CAST_UE_TO_PUGI(AttributeName.Name));
573 Если (AttributeElement.empty())
575   Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterAttribute: Node \"%ls\" doesn't have an \"Attribute\" child of name \"%ls\".", *Utils::GetInfo(Impl->XmlElement()), AttributeName.Name)
580 Вызывает Impl->Push(AttributeElement)
```

<a id="sym-325739"></a>

## FXmlArchiveInputFormatter::EnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 583 · function

```
void FXmlArchiveInputFormatter::EnterAttributedValueValue()
```

AST · строки 583–594

```
585 Объявляет — using namespace UE::XmlSerialization::Private;
586 Объявляет — const pugi::xml_node ValueElement = Impl->XmlElement().child("AttributedValueValue");
587 Если (ValueElement.empty())
589   Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::EnterAttributedValueValue: Node \"%ls\" doesn't have an \"AttributedValueValue\" child.", *Utils::GetInfo(Impl->XmlElement()))
593 Вызывает Impl->Push(ValueElement)
```

<a id="sym-325740"></a>

## FXmlArchiveInputFormatter::TryEnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 596 · function

```
bool FXmlArchiveInputFormatter::TryEnterAttributedValueValue()
```

AST · строки 596–605

```
598 Объявляет — const pugi::xml_node ValueElement = Impl->XmlElement().child("AttributedValueValue");
599 Если (!ValueElement.empty())
601   Вызывает Impl->Push(ValueElement)
602   Возвращает true
604 Возвращает false
```

<a id="sym-325741"></a>

## FXmlArchiveInputFormatter::LeaveAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 607 · function

```
void FXmlArchiveInputFormatter::LeaveAttribute()
```

AST · строки 607–620

```
609 Объявляет — using namespace UE::XmlSerialization::Private;
612 Если (Utils::IsElementA(Impl->XmlElement(), TEXT("AttributedValueValue")))
614   Вызывает Impl->Pop(TEXT("LeaveAttribute"), TEXT("AttributedValueValue"))
616 Иначе
618   Вызывает Impl->Pop(TEXT("LeaveAttribute"), TEXT("Attribute"))
```

<a id="sym-325742"></a>

## FXmlArchiveInputFormatter::LeaveAttributedValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 622 · function

```
void FXmlArchiveInputFormatter::LeaveAttributedValue()
```

AST · строки 622–637

```
624 Объявляет — using namespace UE::XmlSerialization::Private;
627 Если (Utils::IsElementA(Impl->XmlElement(), TEXT("AttributedValueValue")))
629   Вызывает Impl->Pop(TEXT("LeaveAttributedValue"), TEXT("AttributedValueValue"))
631 Иначе
631   Если (Utils::IsElementA(Impl->XmlElement(), TEXT("Attribute")))
633     Вызывает Impl->Pop(TEXT("LeaveAttributedValue"), TEXT("Attribute"))
636 Вызывает Impl->Pop(TEXT("LeaveAttributedValue"), TEXT("AttributedValue"))
```

<a id="sym-325743"></a>

## FXmlArchiveInputFormatter::TryEnterAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 639 · function

```
bool FXmlArchiveInputFormatter::TryEnterAttribute(FArchiveFieldName InAttributeName,bool bInEnterWhenSaving)
```

AST · строки 639–648

```
641 Объявляет — const pugi::xml_node AttributeElement = Impl->XmlElement().find_child_by_attribute("Attribute", "Name", STRING_CAST_UE_TO_PUGI(InAttributeName.Name));
642 Если (!AttributeElement.empty())
644   Вызывает Impl->Push(AttributeElement)
645   Возвращает true
647 Возвращает false
```

<a id="sym-325744"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 650 · function

```
void FXmlArchiveInputFormatter::Serialize(uint8 & Value)
```

AST · строки 650–657

```
652 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
653 Если (!Attrib.empty())
655   Записывает в Value значение Attrib.as_uint()
```

<a id="sym-325745"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 659 · function

```
void FXmlArchiveInputFormatter::Serialize(uint16 & Value)
```

AST · строки 659–666

```
661 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
662 Если (!Attrib.empty())
664   Записывает в Value значение Attrib.as_uint()
```

<a id="sym-325746"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 668 · function

```
void FXmlArchiveInputFormatter::Serialize(uint32 & Value)
```

AST · строки 668–675

```
670 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
671 Если (!Attrib.empty())
673   Записывает в Value значение Attrib.as_uint()
```

<a id="sym-325747"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 677 · function

```
void FXmlArchiveInputFormatter::Serialize(uint64 & Value)
```

AST · строки 677–684

```
679 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
680 Если (!Attrib.empty())
682   Записывает в Value значение Attrib.as_ullong()
```

<a id="sym-325748"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 686 · function

```
void FXmlArchiveInputFormatter::Serialize(int8 & Value)
```

AST · строки 686–693

```
688 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
689 Если (!Attrib.empty())
691   Записывает в Value значение Attrib.as_int()
```

<a id="sym-325749"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 695 · function

```
void FXmlArchiveInputFormatter::Serialize(int16 & Value)
```

AST · строки 695–702

```
697 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
698 Если (!Attrib.empty())
700   Записывает в Value значение Attrib.as_int()
```

<a id="sym-325750"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 704 · function

```
void FXmlArchiveInputFormatter::Serialize(int32 & Value)
```

AST · строки 704–711

```
706 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
707 Если (!Attrib.empty())
709   Записывает в Value значение Attrib.as_int()
```

<a id="sym-325751"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 713 · function

```
void FXmlArchiveInputFormatter::Serialize(int64 & Value)
```

AST · строки 713–720

```
715 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
716 Если (!Attrib.empty())
718   Записывает в Value значение Attrib.as_llong()
```

<a id="sym-325752"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 722 · function

```
void FXmlArchiveInputFormatter::Serialize(float & Value)
```

AST · строки 722–729

```
724 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
725 Если (!Attrib.empty())
727   Записывает в Value значение Attrib.as_float()
```

<a id="sym-325753"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 731 · function

```
void FXmlArchiveInputFormatter::Serialize(double & Value)
```

AST · строки 731–738

```
733 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
734 Если (!Attrib.empty())
736   Записывает в Value значение Attrib.as_double()
```

<a id="sym-325754"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 740 · function

```
void FXmlArchiveInputFormatter::Serialize(bool & Value)
```

AST · строки 740–747

```
742 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
743 Если (!Attrib.empty())
745   Записывает в Value значение Attrib.as_bool()
```

<a id="sym-325755"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 749 · function

```
void FXmlArchiveInputFormatter::Serialize(UTF32CHAR & Value)
```

AST · строки 749–756

```
751 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
752 Если (!Attrib.empty())
754   Записывает в Value значение Attrib.as_uint()
```

<a id="sym-325756"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 758 · function

```
void FXmlArchiveInputFormatter::Serialize(FString & Value)
```

AST · строки 758–766

```
760 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
761 Если (!Attrib.empty())
763   Записывает в Value значение Attrib.as_string()
```

<a id="sym-325757"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 768 · function

```
void FXmlArchiveInputFormatter::Serialize(FName & Value)
```

AST · строки 768–776

```
770 Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
771 Если (!Attrib.empty())
773   Объявляет — const FString StringValue = Attrib.as_string();
774   Записывает в Value значение FName(*StringValue)
```

<a id="sym-325758"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 778 · function

```
void FXmlArchiveInputFormatter::Serialize(UObject * & Value)
```

AST · строки 778–800

```
781 Если (IsNestedObject())
783   Записывает в Value значение LoadNestedObject()
785 Иначе
787   Объявляет — const pugi::xml_attribute Attrib = Impl->GetValueAttrib();
788   Объявляет — const FString StringValue = !Attrib.empty() ? Attrib.as_string() : FString();
789   Если (!StringValue.IsEmpty())
791     Объявляет — FPackageIndex ObjectIndex;
792     Вызывает LexFromString(ObjectIndex, *StringValue)
793     Записывает в Value значение ResolveObject(ObjectIndex)
795   Иначе
797     Записывает в Value значение nullptr
```

<a id="sym-325759"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 802 · function

```
void FXmlArchiveInputFormatter::Serialize(FText & Value)
```

Передаёт управление UE_LOGF с аргументами LogXmlSerialization, Error, "FXmlArchiveInputFormatter::Serialize: FText value is not supported by this formatter.". Сам вызов записан как отдельная инструкция.

AST · строки 802–811

```
804 Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveInputFormatter::Serialize: FText value is not supported by this formatter.")
```

<a id="sym-325760"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 813 · function

```
void FXmlArchiveInputFormatter::Serialize(FWeakObjectPtr & Value)
```

AST · строки 813–818

```
815 Объявляет — UObject* Object = nullptr;
816 Вызывает Serialize(Object)
817 Записывает в Value значение Object
```

<a id="sym-325761"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 820 · function

```
void FXmlArchiveInputFormatter::Serialize(FSoftObjectPtr & Value)
```

AST · строки 820–833

```
823 Если (IsNestedObject())
825   Записывает в Value значение LoadNestedObject()
827 Иначе
829   Объявляет — FSoftObjectPath Path;
830   Вызывает Serialize(Path)
831   Записывает в Value значение Path
```

<a id="sym-325762"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 835 · function

```
void FXmlArchiveInputFormatter::Serialize(FSoftObjectPath & Value)
```

AST · строки 835–847

```
837 Объявляет — const FString StringValue = Impl->GetValueAttrib().as_string();
838 Объявляет — const auto& Prefix = TEXT("Object:");
839 Если (StringValue.StartsWith(Prefix))
841   Вызывает Value.SetPath(*StringValue + UE_ARRAY_COUNT(Prefix) - 1)
843 Иначе
845   Вызывает Value.Reset()
```

<a id="sym-325763"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 849 · function

```
void FXmlArchiveInputFormatter::Serialize(FLazyObjectPtr & Value)
```

AST · строки 849–863

```
851 Объявляет — const FString StringValue = Impl->GetValueAttrib().as_string();
852 Объявляет — const auto& Prefix = TEXT("Lazy:");
853 Если (StringValue.StartsWith(Prefix))
855   Объявляет — FUniqueObjectGuid Guid;
856   Вызывает Guid.FromString(*StringValue + UE_ARRAY_COUNT(Prefix) - 1)
857   Записывает в Value значение Guid
859 Иначе
861   Вызывает Value.Reset()
```

<a id="sym-325764"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 865 · function

```
void FXmlArchiveInputFormatter::Serialize(FObjectPtr & Value)
```

AST · строки 865–870

```
867 Объявляет — UObject* Object;
868 Вызывает Serialize(Object)
869 Записывает в Value значение Object
```

<a id="sym-325765"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 872 · function

```
void FXmlArchiveInputFormatter::Serialize(TArray<uint8> & Data)
```

AST · строки 872–881

```
875 Объявляет — FString RawData = Impl->GetValueAttrib().as_string();
876 Если (!RawData.IsEmpty())
878   Вызывает ensure(RawData.RemoveFromStart(TEXT("Base64:")))
879   Вызывает FBase64::Decode(RawData, Data)
```

<a id="sym-325766"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 883 · function

```
void FXmlArchiveInputFormatter::Serialize(void * Data,uint64 DataSize)
```

AST · строки 883–889

```
885 Объявляет — TArray<uint8> Buffer;
886 Вызывает Serialize(Buffer)
887 Вызывает check(Buffer.Num() == DataSize)
888 Вызывает memcpy(Data, Buffer.GetData(), DataSize)
```

<a id="sym-325767"></a>

## FXmlArchiveInputFormatter::IsNestedObject

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 891 · function

```
bool FXmlArchiveInputFormatter::IsNestedObject() const
```

AST · строки 891–899

```
893 Объявляет — const pugi::xml_node RecordChild = Impl->XmlElement().child("Record");
894 Если (!RecordChild.empty() && RecordChild.attribute("Class").empty() == false)
896   Возвращает true
898 Возвращает false
```

<a id="sym-325768"></a>

## FXmlArchiveInputFormatter::LoadNestedObject

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveInputFormatter.cpp, строка 901 · function

```
UObject * FXmlArchiveInputFormatter::LoadNestedObject()
```

AST · строки 901–943

```
903 Объявляет — using namespace UE::XmlSerialization::Private;
904 Объявляет — const pugi::xml_node RecordChild = Impl->XmlElement().child("Record");
905 Если (!RecordChild.empty() && RecordChild.attribute("Class").empty() == false)
907   Объявляет — const FSoftObjectPath ClassPath(RecordChild.attribute("Class").as_string());
908   Объявляет — const TSoftObjectPtr<UClass> ClassPtr(ClassPath);
909   Если (const UClass* const ObjectClass = ClassPtr.LoadSynchronous())
911     Объявляет — const EObjectFlags ObjectFlags = static_cast<EObjectFlags>(RecordChild.attribute("Flags").as_uint());
912     Объявляет — const FString OriginalObjectName(RecordChild.attribute("Name").as_string());
915     Объявляет — UObject* const NestedObject = NewObject<UObject>(RootObject, ObjectClass, NAME_None, ObjectFlags);
917     Если (!NestedObject)
919       Возвращает nullptr
924     Объявляет — const pugi::xml_node FieldElement = RecordChild.find_child_by_attribute("Field", "Name", STRING_CAST_UE_TO_PUGI(*OriginalObjectName));
925     Если (!FieldElement.empty())
927       Записывает в FieldElement.attribute("Name") значение STRING_CAST_UE_TO_PUGI(*NestedObject->GetName())
931     Объявляет — FStructuredArchive ChildArchive(*this);
932     Объявляет — FStructuredArchiveRecord ObjectRecord = ChildArchive.Open().EnterRecord();
933     Вызывает FormatterHelper::SerializeObject(ObjectRecord, NestedObject)
934     Вызывает ChildArchive.Close()
937     Вызывает NestedObject->PostLoad()
939     Возвращает NestedObject
942 Возвращает nullptr
```

<a id="sym-325769"></a>

## FXmlArchiveOutputFormatter::FImpl::FImpl

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 24 · function

```
FXmlArchiveOutputFormatter::FImpl::FImpl()
```

AST · строки 24–33

```
26 Объявляет — pugi::xml_node decl = XmlDoc.prepend_child(pugi::node_declaration);
27 Записывает в decl.append_attribute("version") значение "1.0"
28 Записывает в decl.append_attribute("encoding") значение "utf-8"
30 Записывает в XmlElement значение XmlDoc.append_child()
31 Вызывает XmlElement.set_name("ObjectFileDocument")
32 Записывает в XmlElement.append_attribute(("Version")) значение "1.0"
```

<a id="sym-325770"></a>

## FXmlArchiveOutputFormatter::FImpl::Pop

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 36 · function

```
bool FXmlArchiveOutputFormatter::FImpl::Pop(const TCHAR * FuncName,const TCHAR * TagName,bool bForce=true)
```

AST · строки 36–53

```
38 Объявляет — using namespace UE::XmlSerialization::Private;
39 Объявляет — bool bPop = true;
41 Если (!Utils::IsElementA(XmlElement, TagName))
43   Вызывает UE_LOGF(LogXmlSerialization, Error, "FXmlArchiveOutputFormatter::%ls: Requested to leave \"%ls\", but it is \"%ls\".", FuncName, TagName, *Utils::GetInfo(XmlElement))
46   Записывает в bPop значение false
48 Если (bPop || bForce)
50   Записывает в XmlElement значение XmlElement.parent()
52 Возвращает bPop
```

<a id="sym-325771"></a>

## FXmlArchiveOutputFormatter::FImpl::SetValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 56 · function

```
void FXmlArchiveOutputFormatter::FImpl::SetValue(ValueType Value)
```

AST · строки 56–68

```
58 Если (!XmlAttrib.empty())
60   Вызывает XmlAttrib.set_value(Value)
62 Иначе
66   Вызывает XmlElement.append_attribute(("Value")).set_value(Value)
```

<a id="sym-325772"></a>

## FXmlArchiveOutputFormatter::FImpl::SetValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 70 · function

```
void FXmlArchiveOutputFormatter::FImpl::SetValue(const TCHAR * Value)
```

AST · строки 70–82

```
72 Если (!XmlAttrib.empty())
74   Вызывает XmlAttrib.set_value(STRING_CAST_UE_TO_PUGI(Value))
76 Иначе
80   Вызывает XmlElement.append_attribute(("Value")).set_value(STRING_CAST_UE_TO_PUGI(Value))
```

<a id="sym-325773"></a>

## FXmlArchiveOutputFormatter::FXmlArchiveOutputFormatter

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 91 · function

```
FXmlArchiveOutputFormatter::FXmlArchiveOutputFormatter(FArchive & InInner)
```

AST · строки 91–96

```
92 Инициализирует — : Impl(new FImpl()) , Inner(InInner)
95 Вызывает Inner.SetIsTextFormat(true)
```

<a id="sym-325774"></a>

## FXmlArchiveOutputFormatter::~FXmlArchiveOutputFormatter

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 98 · function

```
FXmlArchiveOutputFormatter::~FXmlArchiveOutputFormatter()
```

AST · строки 98–109

```
100 Если (!Impl->bDocumentSaveAttempted)
102   Если (!SaveDocumentToInnerArchive())
104     Вызывает UE_LOGF(LogXmlSerialization, Error, "~FXmlArchiveOutputFormatter: Failed to save XML document to inner archive. Archive might be already destroyed, use SaveDocumentToInnerArchive() to ensure proper order.")
108 Операция — delete Impl
```

<a id="sym-325775"></a>

## FXmlArchiveOutputFormatter::SaveDocumentToInnerArchive

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 111 · function

```
bool FXmlArchiveOutputFormatter::SaveDocumentToInnerArchive(EXmlSerializationEncoding InEncoding)
```

AST · строки 111–134

```
113 Объявляет — using namespace UE::XmlSerialization::Private;
115 Если (Impl->bDocumentSaveAttempted)
117   Вызывает UE_LOGF(LogXmlSerialization, Warning, "FXmlArchiveOutputFormatter: Document has already been saved to archive. Prepare for unforeseen consequences.")
121 Объявляет — bool bSuccess = true;
122 Защищённый блок — try
124   Объявляет — const pugi::xml_encoding encoding = Utils::ToPugiEncoding(InEncoding);
125   Записывает в Impl->bDocumentSaveAttempted значение true
126   Объявляет — FXmlWriter XmlWriter(&Inner);
127   Вызывает Impl->XmlDoc.save(XmlWriter, "  ", pugi::format_default, encoding)
129   Обработчик исключения — catch (...)
131     Записывает в bSuccess значение false
133 Возвращает bSuccess
```

<a id="sym-325776"></a>

## FXmlArchiveOutputFormatter::GetUnderlyingArchive

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 137 · function

```
FArchive & FXmlArchiveOutputFormatter::GetUnderlyingArchive()
```

Границы Ctags · строки 137–140

```
139 Возвращает Inner
```

<a id="sym-325777"></a>

## FXmlArchiveOutputFormatter::HasDocumentTree

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 142 · function

```
bool FXmlArchiveOutputFormatter::HasDocumentTree() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–145

```
144 Возвращает true
```

<a id="sym-325778"></a>

## FXmlArchiveOutputFormatter::EnterRecord

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 147 · function

```
void FXmlArchiveOutputFormatter::EnterRecord()
```

AST · строки 147–152

```
149 Объявляет — pugi::xml_node RecordElement = Impl->XmlElement.append_child(pugi::node_element);
150 Вызывает RecordElement.set_name("Record")
151 Записывает в Impl->XmlElement значение RecordElement
```

<a id="sym-325779"></a>

## FXmlArchiveOutputFormatter::LeaveRecord

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 154 · function

```
void FXmlArchiveOutputFormatter::LeaveRecord()
```

AST · строки 154–157

```
156 Вызывает Impl->Pop(TEXT("LeaveRecord"), TEXT("Record"))
```

<a id="sym-325780"></a>

## FXmlArchiveOutputFormatter::EnterField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 159 · function

```
void FXmlArchiveOutputFormatter::EnterField(FArchiveFieldName Name)
```

AST · строки 159–165

```
161 Объявляет — pugi::xml_node FieldElement = Impl->XmlElement.append_child(pugi::node_element);
162 Вызывает FieldElement.set_name("Field")
163 Записывает в FieldElement.append_attribute("Name") значение STRING_CAST_UE_TO_PUGI(Name.Name)
164 Записывает в Impl->XmlElement значение FieldElement
```

<a id="sym-325781"></a>

## FXmlArchiveOutputFormatter::LeaveField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 167 · function

```
void FXmlArchiveOutputFormatter::LeaveField()
```

AST · строки 167–170

```
169 Вызывает Impl->Pop(TEXT("LeaveField"),TEXT("Field"))
```

<a id="sym-325782"></a>

## FXmlArchiveOutputFormatter::TryEnterField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 172 · function

```
bool FXmlArchiveOutputFormatter::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

AST · строки 172–179

```
174 Если (bEnterWhenSaving)
176   Вызывает EnterField(Name)
178 Возвращает bEnterWhenSaving
```

<a id="sym-325783"></a>

## FXmlArchiveOutputFormatter::EnterArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 181 · function

```
void FXmlArchiveOutputFormatter::EnterArray(int32 & NumElements)
```

AST · строки 181–187

```
183 Объявляет — pugi::xml_node ArrayElement = Impl->XmlElement.append_child(pugi::node_element);
184 Вызывает ArrayElement.set_name("Array")
185 Вызывает ArrayElement.append_attribute("Size").set_value(NumElements)
186 Записывает в Impl->XmlElement значение ArrayElement
```

<a id="sym-325784"></a>

## FXmlArchiveOutputFormatter::LeaveArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 189 · function

```
void FXmlArchiveOutputFormatter::LeaveArray()
```

AST · строки 189–192

```
191 Вызывает Impl->Pop(TEXT("LeaveArray"),TEXT("Array"))
```

<a id="sym-325785"></a>

## FXmlArchiveOutputFormatter::EnterArrayElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 194 · function

```
void FXmlArchiveOutputFormatter::EnterArrayElement()
```

AST · строки 194–199

```
196 Объявляет — pugi::xml_node ArrayElementElement = Impl->XmlElement.append_child(pugi::node_element);
197 Вызывает ArrayElementElement.set_name("ArrayElement")
198 Записывает в Impl->XmlElement значение ArrayElementElement
```

<a id="sym-325786"></a>

## FXmlArchiveOutputFormatter::LeaveArrayElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 201 · function

```
void FXmlArchiveOutputFormatter::LeaveArrayElement()
```

AST · строки 201–204

```
203 Вызывает Impl->Pop(TEXT("LeaveArrayElement"), TEXT("ArrayElement"))
```

<a id="sym-325787"></a>

## FXmlArchiveOutputFormatter::EnterStream

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 206 · function

```
void FXmlArchiveOutputFormatter::EnterStream()
```

AST · строки 206–211

```
208 Объявляет — pugi::xml_node StreamElement = Impl->XmlElement.append_child(pugi::node_element);
209 Вызывает StreamElement.set_name("Stream")
210 Записывает в Impl->XmlElement значение StreamElement
```

<a id="sym-325788"></a>

## FXmlArchiveOutputFormatter::LeaveStream

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 213 · function

```
void FXmlArchiveOutputFormatter::LeaveStream()
```

AST · строки 213–216

```
215 Вызывает Impl->Pop(TEXT("LeaveStream"), TEXT("Stream"))
```

<a id="sym-325789"></a>

## FXmlArchiveOutputFormatter::EnterStreamElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 218 · function

```
void FXmlArchiveOutputFormatter::EnterStreamElement()
```

AST · строки 218–223

```
220 Объявляет — pugi::xml_node StreamElementElement = Impl->XmlElement.append_child(pugi::node_element);
221 Вызывает StreamElementElement.set_name("StreamElement")
222 Записывает в Impl->XmlElement значение StreamElementElement
```

<a id="sym-325790"></a>

## FXmlArchiveOutputFormatter::LeaveStreamElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 225 · function

```
void FXmlArchiveOutputFormatter::LeaveStreamElement()
```

AST · строки 225–228

```
227 Вызывает Impl->Pop(TEXT("LeaveStreamElement"),TEXT("StreamElement"))
```

<a id="sym-325791"></a>

## FXmlArchiveOutputFormatter::EnterMap

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 230 · function

```
void FXmlArchiveOutputFormatter::EnterMap(int32 & NumElements)
```

AST · строки 230–236

```
232 Объявляет — pugi::xml_node MapElement = Impl->XmlElement.append_child(pugi::node_element);
233 Вызывает MapElement.set_name("Map")
234 Вызывает MapElement.append_attribute("Size").set_value(NumElements)
235 Записывает в Impl->XmlElement значение MapElement
```

<a id="sym-325792"></a>

## FXmlArchiveOutputFormatter::LeaveMap

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 238 · function

```
void FXmlArchiveOutputFormatter::LeaveMap()
```

AST · строки 238–241

```
240 Вызывает Impl->Pop(TEXT("LeaveMap"),TEXT("Map"))
```

<a id="sym-325793"></a>

## FXmlArchiveOutputFormatter::EnterMapElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 243 · function

```
void FXmlArchiveOutputFormatter::EnterMapElement(FString & Name)
```

AST · строки 243–249

```
245 Объявляет — pugi::xml_node MapElementElement = Impl->XmlElement.append_child(pugi::node_element);
246 Вызывает MapElementElement.set_name("MapElement")
247 Записывает в MapElementElement.append_attribute("Name") значение STRING_CAST_UE_TO_PUGI(*Name)
248 Записывает в Impl->XmlElement значение MapElementElement
```

<a id="sym-325794"></a>

## FXmlArchiveOutputFormatter::LeaveMapElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 251 · function

```
void FXmlArchiveOutputFormatter::LeaveMapElement()
```

AST · строки 251–254

```
253 Вызывает Impl->Pop(TEXT("LeaveMapElement"),TEXT("MapElement"))
```

<a id="sym-325795"></a>

## FXmlArchiveOutputFormatter::EnterAttributedValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 256 · function

```
void FXmlArchiveOutputFormatter::EnterAttributedValue()
```

AST · строки 256–261

```
258 Объявляет — pugi::xml_node ValueElement = Impl->XmlElement.append_child(pugi::node_element);
259 Вызывает ValueElement.set_name("AttributedValue")
260 Записывает в Impl->XmlElement значение ValueElement
```

<a id="sym-325796"></a>

## FXmlArchiveOutputFormatter::EnterAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 263 · function

```
void FXmlArchiveOutputFormatter::EnterAttribute(FArchiveFieldName AttributeName)
```

AST · строки 263–272

```
265 Объявляет — pugi::xml_node AttributeElement = Impl->XmlElement.append_child(pugi::node_element);
266 Вызывает AttributeElement.set_name("Attribute")
267 Записывает в AttributeElement.append_attribute("Name") значение STRING_CAST_UE_TO_PUGI(AttributeName.Name)
268 Записывает в Impl->XmlElement значение AttributeElement
```

<a id="sym-325797"></a>

## FXmlArchiveOutputFormatter::LeaveAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 274 · function

```
void FXmlArchiveOutputFormatter::LeaveAttribute()
```

AST · строки 274–292

```
276 Объявляет — using namespace UE::XmlSerialization::Private;
283 Если (Utils::IsElementA(Impl->XmlElement, TEXT("AttributedValueValue")))
285   Вызывает Impl->Pop(TEXT("LeaveAttribute"), TEXT("AttributedValueValue"))
287 Иначе
289   Вызывает Impl->Pop(TEXT("LeaveAttribute"), TEXT("Attribute"))
```

<a id="sym-325798"></a>

## FXmlArchiveOutputFormatter::LeaveAttributedValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 294 · function

```
void FXmlArchiveOutputFormatter::LeaveAttributedValue()
```

AST · строки 294–302

```
296 Если (FCStringAnsi::Strcmp(Impl->XmlElement.name(), "AttributedValueValue") == 0)
298   Вызывает Impl->Pop(TEXT("LeaveAttributedValue"),TEXT("AttributedValueValue"))
301 Вызывает Impl->Pop(TEXT("LeaveAttributedValue"), TEXT("AttributedValue"))
```

<a id="sym-325799"></a>

## FXmlArchiveOutputFormatter::EnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 304 · function

```
void FXmlArchiveOutputFormatter::EnterAttributedValueValue()
```

AST · строки 304–309

```
306 Объявляет — pugi::xml_node AttributedValueValueElement = Impl->XmlElement.append_child(pugi::node_element);
307 Вызывает AttributedValueValueElement.set_name("AttributedValueValue")
308 Записывает в Impl->XmlElement значение AttributedValueValueElement
```

<a id="sym-325800"></a>

## FXmlArchiveOutputFormatter::TryEnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 311 · function

```
bool FXmlArchiveOutputFormatter::TryEnterAttributedValueValue()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 311–314

```
313 Возвращает false
```

<a id="sym-325801"></a>

## FXmlArchiveOutputFormatter::TryEnterAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 316 · function

```
bool FXmlArchiveOutputFormatter::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSaving)
```

AST · строки 316–323

```
318 Если (bEnterWhenSaving)
320   Вызывает EnterAttribute(AttributeName)
322 Возвращает bEnterWhenSaving
```

<a id="sym-325802"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 325 · function

```
void FXmlArchiveOutputFormatter::Serialize(uint8 & Value)
```

Передаёт управление Impl->SetValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает Impl->SetValue(Value)
```

<a id="sym-325803"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 330 · function

```
void FXmlArchiveOutputFormatter::Serialize(uint16 & Value)
```

Передаёт управление Impl->SetValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает Impl->SetValue(Value)
```

<a id="sym-325804"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 335 · function

```
void FXmlArchiveOutputFormatter::Serialize(uint32 & Value)
```

Передаёт управление Impl->SetValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает Impl->SetValue(Value)
```

<a id="sym-325805"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 340 · function

```
void FXmlArchiveOutputFormatter::Serialize(uint64 & Value)
```

Передаёт управление Impl->SetValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает Impl->SetValue(Value)
```

<a id="sym-325806"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 345 · function

```
void FXmlArchiveOutputFormatter::Serialize(int8 & Value)
```

Передаёт управление Impl->SetValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает Impl->SetValue(Value)
```

<a id="sym-325807"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 350 · function

```
void FXmlArchiveOutputFormatter::Serialize(int16 & Value)
```

Передаёт управление Impl->SetValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает Impl->SetValue(Value)
```

<a id="sym-325808"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 355 · function

```
void FXmlArchiveOutputFormatter::Serialize(int32 & Value)
```

Передаёт управление Impl->SetValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает Impl->SetValue(Value)
```

<a id="sym-325809"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 360 · function

```
void FXmlArchiveOutputFormatter::Serialize(int64 & Value)
```

Передаёт управление Impl->SetValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает Impl->SetValue(Value)
```

<a id="sym-325810"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 365 · function

```
void FXmlArchiveOutputFormatter::Serialize(float & Value)
```

AST · строки 365–381

```
367 Если ((float)(int)Value == Value)
369   Вызывает Impl->SetValue((int)Value)
371 Иначе
373   Объявляет — FString String = FString::Printf(TEXT("%.17g"), Value);
374   Ветка препроцессора — #if DO_GUARD_SLOW
375     Объявляет — float RoundTripped;
376     Вызывает LexFromString(RoundTripped, *String)
377     Вызывает check(RoundTripped == Value)
379   Вызывает Impl->SetValue(*String)
```

<a id="sym-325811"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 383 · function

```
void FXmlArchiveOutputFormatter::Serialize(double & Value)
```

AST · строки 383–399

```
385 Если ((double)(int)Value == Value)
387   Вызывает Impl->SetValue((int)Value)
389 Иначе
391   Объявляет — FString String = FString::Printf(TEXT("%.17g"), Value);
392   Ветка препроцессора — #if DO_GUARD_SLOW
393     Объявляет — double RoundTripped;
394     Вызывает LexFromString(RoundTripped, *String)
395     Вызывает check(RoundTripped == Value)
397   Вызывает Impl->SetValue(*String)
```

<a id="sym-325812"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 401 · function

```
void FXmlArchiveOutputFormatter::Serialize(bool & Value)
```

Передаёт управление Impl->SetValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает Impl->SetValue(Value)
```

<a id="sym-325813"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 406 · function

```
void FXmlArchiveOutputFormatter::Serialize(UTF32CHAR & Value)
```

AST · строки 406–409

```
408 Вызывает Impl->SetValue(*(uint32*)&Value)
```

<a id="sym-325814"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 411 · function

```
void FXmlArchiveOutputFormatter::Serialize(FString & Value)
```

Передаёт управление Impl->SetValue с аргументами *Value. Сам вызов записан как отдельная инструкция.

AST · строки 411–424

```
413 Вызывает Impl->SetValue(*Value)
```

<a id="sym-325815"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 426 · function

```
void FXmlArchiveOutputFormatter::Serialize(FName & Value)
```

AST · строки 426–429

```
428 Вызывает Impl->SetValue(*Value.ToString())
```

<a id="sym-325816"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 431 · function

```
void FXmlArchiveOutputFormatter::Serialize(UObject * & Value)
```

AST · строки 431–470

```
433 Объявляет — using namespace UE::XmlSerialization::Private;
434 Если (bSerializeObjectsInPlace)
436   Если (Value != nullptr)
439     Вызывает Impl->XmlElement.append_child(pugi::node_comment).set_value("Object In Place")
442     Объявляет — FStructuredArchive ChildArchive(*this);
443     Объявляет — FStructuredArchiveRecord ObjectRecord = ChildArchive.Open().EnterRecord();
445     Объявляет — const TSoftObjectPtr<UClass> ObjectClass = Value->GetClass();
447     Записывает в Impl->XmlElement.append_attribute("Class") значение STRING_CAST_UE_TO_PUGI(*ObjectClass.ToSoftObjectPath().ToString())
448     Записывает в Impl->XmlElement.append_attribute("Name") значение STRING_CAST_UE_TO_PUGI(*Value->GetName())
449     Вызывает Impl->XmlElement.append_attribute("Flags").set_value(static_cast<uint32>(Value->GetFlags()))
450     Вызывает FormatterHelper::SerializeObject(ObjectRecord, Value)
451     Вызывает ChildArchive.Close()
453   Иначе
455     Вызывает Impl->SetValue(TEXT("null"))
458 Иначе
460   Если (Value != nullptr && IsObjectAllowed(Value))
462     Объявляет — FPackageIndex ObjectIndex = ObjectIndicesMap->FindChecked(Value);
463     Вызывает Impl->SetValue(*LexToString(ObjectIndex))
465   Иначе
467     Вызывает Impl->SetValue(TEXT("null"))
```

<a id="sym-325817"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 472 · function

```
void FXmlArchiveOutputFormatter::Serialize(FText & Value)
```

AST · строки 472–479

```
473 Пустое тело функции.
```

<a id="sym-325818"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 481 · function

```
void FXmlArchiveOutputFormatter::Serialize(FWeakObjectPtr & Value)
```

AST · строки 481–485

```
483 Объявляет — UObject* Ptr = Value.IsValid() ? Value.Get() : nullptr;
484 Вызывает Serialize(Ptr)
```

<a id="sym-325819"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 487 · function

```
void FXmlArchiveOutputFormatter::Serialize(FSoftObjectPtr & Value)
```

AST · строки 487–499

```
489 Если (bSerializeSoftObjectsInPlace)
491   Объявляет — UObject* Ptr = Value.IsValid() ? Value.Get() : nullptr;
492   Вызывает Serialize(Ptr)
494 Иначе
496   Объявляет — FSoftObjectPath Path = Value.ToSoftObjectPath();
497   Вызывает Serialize(Path)
```

<a id="sym-325820"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 501 · function

```
void FXmlArchiveOutputFormatter::Serialize(FSoftObjectPath & Value)
```

AST · строки 501–511

```
503 Если (Value.IsValid())
505   Вызывает Impl->SetValue(*FString::Printf(TEXT("Object:%s"), *Value.ToString()))
507 Иначе
509   Вызывает Impl->SetValue(TEXT("null"))
```

<a id="sym-325821"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 513 · function

```
void FXmlArchiveOutputFormatter::Serialize(FLazyObjectPtr & Value)
```

AST · строки 513–523

```
515 Если (Value.IsValid() && IsObjectAllowed(Value.Get()))
517   Вызывает Impl->SetValue(*FString::Printf(TEXT("Lazy:%s"), *Value.GetUniqueID().ToString()))
519 Иначе
521   Вызывает Impl->SetValue(TEXT("null"))
```

<a id="sym-325822"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 525 · function

```
void FXmlArchiveOutputFormatter::Serialize(FObjectPtr & Value)
```

AST · строки 525–529

```
527 Объявляет — UObject* Object = Value.Get();
528 Вызывает Serialize(Object)
```

<a id="sym-325823"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 531 · function

```
void FXmlArchiveOutputFormatter::Serialize(TArray<uint8> & Data)
```

AST · строки 531–534

```
533 Вызывает Serialize(Data.GetData(), Data.Num())
```

<a id="sym-325824"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 536 · function

```
void FXmlArchiveOutputFormatter::Serialize(void * Data,uint64 DataSize)
```

AST · строки 536–540

```
539 Вызывает Impl->SetValue(*FString::Printf(TEXT("Base64:%s"), *FBase64::Encode((const uint8*)Data, DataSize)))
```

<a id="sym-325825"></a>

## FXmlArchiveOutputFormatter::IsObjectAllowed

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlArchiveOutputFormatter.cpp, строка 542 · function

```
bool FXmlArchiveOutputFormatter::IsObjectAllowed(UObject * InObject) const
```

AST · строки 542–545

```
544 Возвращает ObjectIndicesMap && ObjectIndicesMap->Contains(InObject)
```

<a id="sym-325826"></a>

## UE::XmlSerialization::Private::FormatterHelper::SerializeObject

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlFormatterHelper.cpp, строка 10 · function

```
void UE::XmlSerialization::Private::FormatterHelper::SerializeObject(FStructuredArchiveRecord & InRootRecord,UObject * InObject,const TFunction<bool (FProperty *)> & ShouldSkipProperty)
```

AST · строки 10–47

```
14 Если (!InObject)
16   Завершает вызов без значения
19 Объявляет — FStructuredArchiveRecord ObjectRecord = InRootRecord.EnterRecord(*InObject->GetName());
20 Объявляет — FArchive& UnderlyingArchive = InRootRecord.GetUnderlyingArchive();
22 Цикл — for (FProperty* Property = InObject->GetClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
24   Если (!Property || Property->HasAnyPropertyFlags(CPF_Transient) || (ShouldSkipProperty && ShouldSkipProperty(Property)))
26     Переходит к следующей итерации — continue;
29   Объявляет — const FStructuredArchiveSlot PropertyField = ObjectRecord.EnterField(*Property->GetName());
31   Цикл — for (int32 Index = 0; Index < Property->ArrayDim; ++Index)
33     Объявляет — UObject* const Archetype = InObject->GetArchetype();
35     Объявляет — void* const Data = Property->ContainerPtrToValuePtr<void>(InObject, Index);
36     Объявляет — const void* const Defaults = Property->ContainerPtrToValuePtrForDefaults<void>(Archetype->GetClass() , Archetype , Index);
42     Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Property);
43     Вызывает Property->SerializeItem(PropertyField, Data, Defaults)
```

<a id="sym-325827"></a>

## UE::XmlSerialization::Private::FormatterHelper::SerializeObject

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Formatters/XmlFormatterHelper.h, строка 13 · prototype

```
void UE::XmlSerialization::Private::FormatterHelper::SerializeObject(FStructuredArchiveRecord & InRootRecord,UObject * InObject,const TFunction<bool (FProperty *)> & ShouldSkipProperty=TFunction<bool (FProperty *)> ())
```

[Разбор связанной реализации](symbols-0326.md#sym-325826)

<a id="sym-325828"></a>

## UE::XmlSerialization::Private::Utils::GetInfo

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Utils/XmlUtils.h, строка 30 · function

```
FString UE::XmlSerialization::Private::Utils::GetInfo(const pugi::xml_node & XmlElement)
```

AST · строки 30–41

```
32 Объявляет — const pugi::xml_attribute NameAttrib = XmlElement.attribute("Name");
33 Если (!NameAttrib.empty())
35   Возвращает FString::Printf(TEXT("%s Name=\"%s\""), STRING_CAST_PUGI_TO_UE(XmlElement.name()), STRING_CAST_PUGI_TO_UE(NameAttrib.as_string()))
37 Иначе
39   Возвращает FString(XmlElement.name())
```

<a id="sym-325829"></a>

## UE::XmlSerialization::Private::Utils::IsElementA

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Utils/XmlUtils.h, строка 43 · function

```
bool UE::XmlSerialization::Private::Utils::IsElementA(const pugi::xml_node & Element,const TCHAR * TagName)
```

AST · строки 43–46

```
45 Возвращает (FCStringAnsi::Strcmp(Element.name(), STRING_CAST_UE_TO_PUGI(TagName)) == 0) ? true : false
```

<a id="sym-325830"></a>

## UE::XmlSerialization::Private::Utils::IsElementShouldBe

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Utils/XmlUtils.h, строка 48 · function

```
bool UE::XmlSerialization::Private::Utils::IsElementShouldBe(const pugi::xml_node & Element,const TCHAR * TagName)
```

AST · строки 48–56

```
50 Объявляет — const pugi::xml_attribute HackAttrib = Element.attribute("__HACK_SHOULD_BE__");
51 Если (!HackAttrib.empty())
53   Возвращает (FCStringAnsi::Strcmp(HackAttrib.as_string(), STRING_CAST_UE_TO_PUGI(TagName)) == 0) ? true : false
55 Возвращает false
```

<a id="sym-325831"></a>

## UE::XmlSerialization::Private::Utils::ToPugiEncoding

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Utils/XmlUtils.h, строка 58 · function

```
pugi::xml_encoding UE::XmlSerialization::Private::Utils::ToPugiEncoding(EXmlSerializationEncoding InEncoding)
```

AST · строки 58–81

```
60 Выбор ветви — switch (InEncoding)
62   Ветка EXmlSerializationEncoding::Utf8
63     Возвращает pugi::encoding_utf8
64   Ветка EXmlSerializationEncoding::Utf16_Le
65     Возвращает pugi::encoding_utf16_le
66   Ветка EXmlSerializationEncoding::Utf16_Be
67     Возвращает pugi::encoding_utf16_be
68   Ветка EXmlSerializationEncoding::Utf16
69     Возвращает pugi::encoding_utf16
70   Ветка EXmlSerializationEncoding::Utf32_Le
71     Возвращает pugi::encoding_utf32_le
72   Ветка EXmlSerializationEncoding::Utf32_Be
73     Возвращает pugi::encoding_utf32_be
74   Ветка EXmlSerializationEncoding::Utf32
75     Возвращает pugi::encoding_utf32
76   Ветка EXmlSerializationEncoding::WChar
77     Возвращает pugi::encoding_wchar
78   Ветка default
79     Возвращает pugi::encoding_utf8
```

<a id="sym-325832"></a>

## FXmlWriter::FXmlWriter

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Utils/XmlWriter.h, строка 12 · function

```
FXmlWriter::FXmlWriter(FArchive * const InStream)
```

AST · строки 12–12

```
12 Инициализирует — : Stream(InStream)
12 Пустое тело функции.
```

<a id="sym-325833"></a>

## FXmlWriter::write

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/Utils/XmlWriter.h, строка 14 · function

```
void FXmlWriter::write(const void * data,size_t size)
```

AST · строки 14–20

```
16 Если (Stream != nullptr)
18   Вызывает Stream->Serialize(const_cast<void*>(data), size)
```

<a id="sym-325834"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/XmlSerializationModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogXmlSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-325835"></a>

## FXmlSerializationModule::StartupModule

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/XmlSerializationModule.cpp, строка 8 · function

```
void FXmlSerializationModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-325836"></a>

## FXmlSerializationModule::ShutdownModule

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/XmlSerializationModule.cpp, строка 12 · function

```
void FXmlSerializationModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-325837"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/XmlSerializationModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogXmlSerialization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-325838"></a>

## FXmlSerializationModule::StartupModule

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/XmlSerializationModule.h, строка 14 · prototype

```
void FXmlSerializationModule::StartupModule()
```

[Разбор связанной реализации](symbols-0326.md#sym-325835)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-325839"></a>

## FXmlSerializationModule::ShutdownModule

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Private/XmlSerializationModule.h, строка 15 · prototype

```
void FXmlSerializationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0326.md#sym-325836)

<a id="sym-325840"></a>

## FXmlStructSerializerBackend::FXmlStructSerializerBackend

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Backends/XmlStructSerializerBackend.h, строка 22 · prototype

```
FXmlStructSerializerBackend::FXmlStructSerializerBackend(FArchive & InArchive,const EStructSerializerBackendFlags InFlags)
```

[Разбор связанной реализации](symbols-0326.md#sym-325696)

Комментарий исходника

```
Creates and initializes a new instance with the given flags.

@param InArchive The archive to serialize into.
@param InFlags The flags that control the serialization behavior (typically EStructSerializerBackendFlags::Default).
```

<a id="sym-325841"></a>

## FXmlStructSerializerBackend::SaveDocument

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Backends/XmlStructSerializerBackend.h, строка 29 · prototype

```
void FXmlStructSerializerBackend::SaveDocument(EXmlSerializationEncoding InEncoding=EXmlSerializationEncoding::Utf8)
```

[Разбор связанной реализации](symbols-0326.md#sym-325698)

Комментарий исходника

```
Flush to archive.
```

<a id="sym-325842"></a>

## FXmlStructSerializerBackend::BeginArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Backends/XmlStructSerializerBackend.h, строка 32 · prototype

```
void FXmlStructSerializerBackend::BeginArray(const FStructSerializerState & InState)
```

[Разбор связанной реализации](symbols-0326.md#sym-325699)

Комментарий исходника

```
~ Begin IStructSerializerBackend
```

<a id="sym-325843"></a>

## FXmlStructSerializerBackend::BeginStructure

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Backends/XmlStructSerializerBackend.h, строка 33 · prototype

```
void FXmlStructSerializerBackend::BeginStructure(const FStructSerializerState & InState)
```

[Разбор связанной реализации](symbols-0326.md#sym-325700)

<a id="sym-325844"></a>

## FXmlStructSerializerBackend::EndArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Backends/XmlStructSerializerBackend.h, строка 34 · prototype

```
void FXmlStructSerializerBackend::EndArray(const FStructSerializerState & InState)
```

[Разбор связанной реализации](symbols-0326.md#sym-325701)

<a id="sym-325845"></a>

## FXmlStructSerializerBackend::EndStructure

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Backends/XmlStructSerializerBackend.h, строка 35 · prototype

```
void FXmlStructSerializerBackend::EndStructure(const FStructSerializerState & InState)
```

[Разбор связанной реализации](symbols-0326.md#sym-325702)

<a id="sym-325846"></a>

## FXmlStructSerializerBackend::WriteComment

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Backends/XmlStructSerializerBackend.h, строка 36 · prototype

```
void FXmlStructSerializerBackend::WriteComment(const FString & InComment)
```

[Разбор связанной реализации](symbols-0326.md#sym-325703)

<a id="sym-325847"></a>

## FXmlStructSerializerBackend::WriteProperty

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Backends/XmlStructSerializerBackend.h, строка 37 · prototype

```
void FXmlStructSerializerBackend::WriteProperty(const FStructSerializerState & InState,int32 InArrayIndex)
```

[Разбор связанной реализации](symbols-0326.md#sym-325704)

<a id="sym-325848"></a>

## FXmlArchiveInputFormatter::FXmlArchiveInputFormatter

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 21 · prototype

```
FXmlArchiveInputFormatter::FXmlArchiveInputFormatter(FArchive & InInner,UObject * InRootObject,const TFunction<UObject * (const FPackageIndex)> & InResolveObject=nullptr)
```

[Разбор связанной реализации](symbols-0326.md#sym-325712)

Комментарий исходника

```
Parse the given archive into an xml DOM for deserializing objects.

@param InInner Inner archive to read from. The whole archive is read in the constructor to parse into xml DOM.
@param InRootObject Specifies the root object to be the owner for nested objects. Can't be null.
@param InResolveObject Resolves reference for the UObject properties. This is not used if objects where serialized nested.
```

<a id="sym-325849"></a>

## FXmlArchiveInputFormatter::FXmlArchiveInputFormatter

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 22 · prototype

```
FXmlArchiveInputFormatter::FXmlArchiveInputFormatter(const FXmlArchiveInputFormatter & InOther)
```

[Разбор связанной реализации](symbols-0326.md#sym-325713)

<a id="sym-325850"></a>

## FXmlArchiveInputFormatter::IsParseResultStatusOk

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 26 · prototype

```
bool FXmlArchiveInputFormatter::IsParseResultStatusOk() const
```

[Разбор связанной реализации](symbols-0326.md#sym-325715)

<a id="sym-325851"></a>

## FXmlArchiveInputFormatter::GetUnderlyingArchive

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 28 · prototype

```
FArchive & FXmlArchiveInputFormatter::GetUnderlyingArchive()
```

[Разбор связанной реализации](symbols-0326.md#sym-325716)

<a id="sym-325852"></a>

## FXmlArchiveInputFormatter::CreateSubtreeReader

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 29 · prototype

```
FStructuredArchiveFormatter * FXmlArchiveInputFormatter::CreateSubtreeReader()
```

[Разбор связанной реализации](symbols-0326.md#sym-325717)

<a id="sym-325853"></a>

## FXmlArchiveInputFormatter::HasDocumentTree

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 31 · prototype

```
bool FXmlArchiveInputFormatter::HasDocumentTree() const
```

[Разбор связанной реализации](symbols-0326.md#sym-325718)

<a id="sym-325854"></a>

## FXmlArchiveInputFormatter::EnterRecord

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 33 · prototype

```
void FXmlArchiveInputFormatter::EnterRecord()
```

[Разбор связанной реализации](symbols-0326.md#sym-325719)

<a id="sym-325855"></a>

## FXmlArchiveInputFormatter::LeaveRecord

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 34 · prototype

```
void FXmlArchiveInputFormatter::LeaveRecord()
```

[Разбор связанной реализации](symbols-0326.md#sym-325720)

<a id="sym-325856"></a>

## FXmlArchiveInputFormatter::EnterField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 35 · prototype

```
void FXmlArchiveInputFormatter::EnterField(FArchiveFieldName InName)
```

[Разбор связанной реализации](symbols-0326.md#sym-325721)

<a id="sym-325857"></a>

## FXmlArchiveInputFormatter::LeaveField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 36 · prototype

```
void FXmlArchiveInputFormatter::LeaveField()
```

[Разбор связанной реализации](symbols-0326.md#sym-325722)

<a id="sym-325858"></a>

## FXmlArchiveInputFormatter::TryEnterField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 37 · prototype

```
bool FXmlArchiveInputFormatter::TryEnterField(FArchiveFieldName InName,bool bInEnterWhenSaving)
```

[Разбор связанной реализации](symbols-0326.md#sym-325723)

<a id="sym-325859"></a>

## FXmlArchiveInputFormatter::EnterArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 39 · prototype

```
void FXmlArchiveInputFormatter::EnterArray(int32 & OutNumElements)
```

[Разбор связанной реализации](symbols-0326.md#sym-325724)

<a id="sym-325860"></a>

## FXmlArchiveInputFormatter::LeaveArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 40 · prototype

```
void FXmlArchiveInputFormatter::LeaveArray()
```

[Разбор связанной реализации](symbols-0326.md#sym-325725)

<a id="sym-325861"></a>

## FXmlArchiveInputFormatter::EnterArrayElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 41 · prototype

```
void FXmlArchiveInputFormatter::EnterArrayElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325726)

<a id="sym-325862"></a>

## FXmlArchiveInputFormatter::LeaveArrayElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 42 · prototype

```
void FXmlArchiveInputFormatter::LeaveArrayElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325727)

<a id="sym-325863"></a>

## FXmlArchiveInputFormatter::EnterStream

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 44 · prototype

```
void FXmlArchiveInputFormatter::EnterStream()
```

[Разбор связанной реализации](symbols-0326.md#sym-325728)

<a id="sym-325864"></a>

## FXmlArchiveInputFormatter::LeaveStream

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 45 · prototype

```
void FXmlArchiveInputFormatter::LeaveStream()
```

[Разбор связанной реализации](symbols-0326.md#sym-325729)

<a id="sym-325865"></a>

## FXmlArchiveInputFormatter::EnterStreamElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 46 · prototype

```
void FXmlArchiveInputFormatter::EnterStreamElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325730)

<a id="sym-325866"></a>

## FXmlArchiveInputFormatter::LeaveStreamElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 47 · prototype

```
void FXmlArchiveInputFormatter::LeaveStreamElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325731)

<a id="sym-325867"></a>

## FXmlArchiveInputFormatter::EnterMap

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 49 · prototype

```
void FXmlArchiveInputFormatter::EnterMap(int32 & OutNumElements)
```

[Разбор связанной реализации](symbols-0326.md#sym-325732)

<a id="sym-325868"></a>

## FXmlArchiveInputFormatter::LeaveMap

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 50 · prototype

```
void FXmlArchiveInputFormatter::LeaveMap()
```

[Разбор связанной реализации](symbols-0326.md#sym-325734)

<a id="sym-325869"></a>

## FXmlArchiveInputFormatter::EnterMapElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 51 · prototype

```
void FXmlArchiveInputFormatter::EnterMapElement(FString & OutName)
```

[Разбор связанной реализации](symbols-0326.md#sym-325735)

<a id="sym-325870"></a>

## FXmlArchiveInputFormatter::LeaveMapElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 52 · prototype

```
void FXmlArchiveInputFormatter::LeaveMapElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325736)

<a id="sym-325871"></a>

## FXmlArchiveInputFormatter::EnterAttributedValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 54 · prototype

```
void FXmlArchiveInputFormatter::EnterAttributedValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325737)

<a id="sym-325872"></a>

## FXmlArchiveInputFormatter::EnterAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 55 · prototype

```
void FXmlArchiveInputFormatter::EnterAttribute(FArchiveFieldName InAttributeName)
```

[Разбор связанной реализации](symbols-0326.md#sym-325738)

<a id="sym-325873"></a>

## FXmlArchiveInputFormatter::EnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 56 · prototype

```
void FXmlArchiveInputFormatter::EnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325739)

<a id="sym-325874"></a>

## FXmlArchiveInputFormatter::LeaveAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 57 · prototype

```
void FXmlArchiveInputFormatter::LeaveAttribute()
```

[Разбор связанной реализации](symbols-0326.md#sym-325741)

<a id="sym-325875"></a>

## FXmlArchiveInputFormatter::LeaveAttributedValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 58 · prototype

```
void FXmlArchiveInputFormatter::LeaveAttributedValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325742)

<a id="sym-325876"></a>

## FXmlArchiveInputFormatter::TryEnterAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 59 · prototype

```
bool FXmlArchiveInputFormatter::TryEnterAttribute(FArchiveFieldName InAttributeName,bool bInEnterWhenSavin)
```

[Разбор связанной реализации](symbols-0326.md#sym-325743)

<a id="sym-325877"></a>

## FXmlArchiveInputFormatter::TryEnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 60 · prototype

```
bool FXmlArchiveInputFormatter::TryEnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325740)

<a id="sym-325878"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 62 · prototype

```
void FXmlArchiveInputFormatter::Serialize(uint8 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325744)

<a id="sym-325879"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 63 · prototype

```
void FXmlArchiveInputFormatter::Serialize(uint16 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325745)

<a id="sym-325880"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 64 · prototype

```
void FXmlArchiveInputFormatter::Serialize(uint32 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325746)

<a id="sym-325881"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 65 · prototype

```
void FXmlArchiveInputFormatter::Serialize(uint64 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325747)

<a id="sym-325882"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 66 · prototype

```
void FXmlArchiveInputFormatter::Serialize(int8 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325748)

<a id="sym-325883"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 67 · prototype

```
void FXmlArchiveInputFormatter::Serialize(int16 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325749)

<a id="sym-325884"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 68 · prototype

```
void FXmlArchiveInputFormatter::Serialize(int32 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325750)

<a id="sym-325885"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 69 · prototype

```
void FXmlArchiveInputFormatter::Serialize(int64 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325751)

<a id="sym-325886"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 70 · prototype

```
void FXmlArchiveInputFormatter::Serialize(float & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325752)

<a id="sym-325887"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 71 · prototype

```
void FXmlArchiveInputFormatter::Serialize(double & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325753)

<a id="sym-325888"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 72 · prototype

```
void FXmlArchiveInputFormatter::Serialize(bool & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325754)

<a id="sym-325889"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 73 · prototype

```
void FXmlArchiveInputFormatter::Serialize(UTF32CHAR & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325755)

<a id="sym-325890"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 74 · prototype

```
void FXmlArchiveInputFormatter::Serialize(FString & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325756)

<a id="sym-325891"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 75 · prototype

```
void FXmlArchiveInputFormatter::Serialize(FName & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325757)

<a id="sym-325892"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 76 · prototype

```
void FXmlArchiveInputFormatter::Serialize(UObject * & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325758)

<a id="sym-325893"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 77 · prototype

```
void FXmlArchiveInputFormatter::Serialize(FText & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325759)

<a id="sym-325894"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 78 · prototype

```
void FXmlArchiveInputFormatter::Serialize(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325760)

<a id="sym-325895"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 79 · prototype

```
void FXmlArchiveInputFormatter::Serialize(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325761)

<a id="sym-325896"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 80 · prototype

```
void FXmlArchiveInputFormatter::Serialize(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325762)

<a id="sym-325897"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 81 · prototype

```
void FXmlArchiveInputFormatter::Serialize(FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325763)

<a id="sym-325898"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 82 · prototype

```
void FXmlArchiveInputFormatter::Serialize(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325764)

<a id="sym-325899"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 83 · prototype

```
void FXmlArchiveInputFormatter::Serialize(TArray<uint8> & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325765)

<a id="sym-325900"></a>

## FXmlArchiveInputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 84 · prototype

```
void FXmlArchiveInputFormatter::Serialize(void * Data,uint64 DataSize)
```

[Разбор связанной реализации](symbols-0326.md#sym-325766)

<a id="sym-325901"></a>

## FXmlArchiveInputFormatter::IsNestedObject

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 87 · prototype

```
bool FXmlArchiveInputFormatter::IsNestedObject() const
```

[Разбор связанной реализации](symbols-0326.md#sym-325767)

<a id="sym-325902"></a>

## FXmlArchiveInputFormatter::LoadNestedObject

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveInputFormatter.h, строка 88 · prototype

```
UObject * FXmlArchiveInputFormatter::LoadNestedObject()
```

[Разбор связанной реализации](symbols-0326.md#sym-325768)

<a id="sym-325903"></a>

## FXmlArchiveOutputFormatter::FXmlArchiveOutputFormatter

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 15 · prototype

```
FXmlArchiveOutputFormatter::FXmlArchiveOutputFormatter(FXmlArchiveOutputFormatter &)
```

Явное объявление · строки 15–15

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-325904"></a>

## FXmlArchiveOutputFormatter::operator =

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 16 · prototype

```
FXmlArchiveOutputFormatter & FXmlArchiveOutputFormatter::operator =(const FXmlArchiveOutputFormatter &)
```

Явное объявление · строки 16–16

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-325905"></a>

## FXmlArchiveOutputFormatter::FXmlArchiveOutputFormatter

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 18 · prototype

```
FXmlArchiveOutputFormatter::FXmlArchiveOutputFormatter(FXmlArchiveOutputFormatter &&)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-325906"></a>

## FXmlArchiveOutputFormatter::operator =

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 19 · prototype

```
FXmlArchiveOutputFormatter & FXmlArchiveOutputFormatter::operator =(FXmlArchiveOutputFormatter &&)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-325907"></a>

## FXmlArchiveOutputFormatter::FXmlArchiveOutputFormatter

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 25 · prototype

```
FXmlArchiveOutputFormatter::FXmlArchiveOutputFormatter(FArchive & InInner)
```

[Разбор связанной реализации](symbols-0326.md#sym-325773)

Комментарий исходника

```
@remark Inner archive must remain valid throughout the lifetime of this object.
```

<a id="sym-325908"></a>

## FXmlArchiveOutputFormatter::SaveDocumentToInnerArchive

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 29 · prototype

```
bool FXmlArchiveOutputFormatter::SaveDocumentToInnerArchive(EXmlSerializationEncoding InEncoding=EXmlSerializationEncoding::Utf8)
```

[Разбор связанной реализации](symbols-0326.md#sym-325775)

<a id="sym-325909"></a>

## FXmlArchiveOutputFormatter::SerializeObjectsInPlace

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 31 · function

```
void FXmlArchiveOutputFormatter::SerializeObjectsInPlace(bool bEnabled)
```

Выполняет присваивание bSerializeObjectsInPlace из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в bSerializeObjectsInPlace значение bEnabled
```

<a id="sym-325910"></a>

## FXmlArchiveOutputFormatter::SerializeSoftObjectsInPlace

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 32 · function

```
void FXmlArchiveOutputFormatter::SerializeSoftObjectsInPlace(bool bEnabled)
```

Выполняет присваивание bSerializeSoftObjectsInPlace из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bSerializeSoftObjectsInPlace значение bEnabled
```

<a id="sym-325911"></a>

## FXmlArchiveOutputFormatter::GetUnderlyingArchive

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 34 · prototype

```
FArchive & FXmlArchiveOutputFormatter::GetUnderlyingArchive()
```

[Разбор связанной реализации](symbols-0326.md#sym-325776)

<a id="sym-325912"></a>

## FXmlArchiveOutputFormatter::HasDocumentTree

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 36 · prototype

```
bool FXmlArchiveOutputFormatter::HasDocumentTree() const
```

[Разбор связанной реализации](symbols-0326.md#sym-325777)

<a id="sym-325913"></a>

## FXmlArchiveOutputFormatter::EnterRecord

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 38 · prototype

```
void FXmlArchiveOutputFormatter::EnterRecord()
```

[Разбор связанной реализации](symbols-0326.md#sym-325778)

<a id="sym-325914"></a>

## FXmlArchiveOutputFormatter::LeaveRecord

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 39 · prototype

```
void FXmlArchiveOutputFormatter::LeaveRecord()
```

[Разбор связанной реализации](symbols-0326.md#sym-325779)

<a id="sym-325915"></a>

## FXmlArchiveOutputFormatter::EnterField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 40 · prototype

```
void FXmlArchiveOutputFormatter::EnterField(FArchiveFieldName Name)
```

[Разбор связанной реализации](symbols-0326.md#sym-325780)

<a id="sym-325916"></a>

## FXmlArchiveOutputFormatter::LeaveField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 41 · prototype

```
void FXmlArchiveOutputFormatter::LeaveField()
```

[Разбор связанной реализации](symbols-0326.md#sym-325781)

<a id="sym-325917"></a>

## FXmlArchiveOutputFormatter::TryEnterField

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 42 · prototype

```
bool FXmlArchiveOutputFormatter::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

[Разбор связанной реализации](symbols-0326.md#sym-325782)

<a id="sym-325918"></a>

## FXmlArchiveOutputFormatter::EnterArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 44 · prototype

```
void FXmlArchiveOutputFormatter::EnterArray(int32 & NumElements)
```

[Разбор связанной реализации](symbols-0326.md#sym-325783)

<a id="sym-325919"></a>

## FXmlArchiveOutputFormatter::LeaveArray

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 45 · prototype

```
void FXmlArchiveOutputFormatter::LeaveArray()
```

[Разбор связанной реализации](symbols-0326.md#sym-325784)

<a id="sym-325920"></a>

## FXmlArchiveOutputFormatter::EnterArrayElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 46 · prototype

```
void FXmlArchiveOutputFormatter::EnterArrayElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325785)

<a id="sym-325921"></a>

## FXmlArchiveOutputFormatter::LeaveArrayElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 47 · prototype

```
void FXmlArchiveOutputFormatter::LeaveArrayElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325786)

<a id="sym-325922"></a>

## FXmlArchiveOutputFormatter::EnterStream

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 49 · prototype

```
void FXmlArchiveOutputFormatter::EnterStream()
```

[Разбор связанной реализации](symbols-0326.md#sym-325787)

<a id="sym-325923"></a>

## FXmlArchiveOutputFormatter::LeaveStream

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 50 · prototype

```
void FXmlArchiveOutputFormatter::LeaveStream()
```

[Разбор связанной реализации](symbols-0326.md#sym-325788)

<a id="sym-325924"></a>

## FXmlArchiveOutputFormatter::EnterStreamElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 51 · prototype

```
void FXmlArchiveOutputFormatter::EnterStreamElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325789)

<a id="sym-325925"></a>

## FXmlArchiveOutputFormatter::LeaveStreamElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 52 · prototype

```
void FXmlArchiveOutputFormatter::LeaveStreamElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325790)

<a id="sym-325926"></a>

## FXmlArchiveOutputFormatter::EnterMap

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 54 · prototype

```
void FXmlArchiveOutputFormatter::EnterMap(int32 & NumElements)
```

[Разбор связанной реализации](symbols-0326.md#sym-325791)

<a id="sym-325927"></a>

## FXmlArchiveOutputFormatter::LeaveMap

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 55 · prototype

```
void FXmlArchiveOutputFormatter::LeaveMap()
```

[Разбор связанной реализации](symbols-0326.md#sym-325792)

<a id="sym-325928"></a>

## FXmlArchiveOutputFormatter::EnterMapElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 56 · prototype

```
void FXmlArchiveOutputFormatter::EnterMapElement(FString & Name)
```

[Разбор связанной реализации](symbols-0326.md#sym-325793)

<a id="sym-325929"></a>

## FXmlArchiveOutputFormatter::LeaveMapElement

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 57 · prototype

```
void FXmlArchiveOutputFormatter::LeaveMapElement()
```

[Разбор связанной реализации](symbols-0326.md#sym-325794)

<a id="sym-325930"></a>

## FXmlArchiveOutputFormatter::EnterAttributedValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 59 · prototype

```
void FXmlArchiveOutputFormatter::EnterAttributedValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325795)

<a id="sym-325931"></a>

## FXmlArchiveOutputFormatter::EnterAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 60 · prototype

```
void FXmlArchiveOutputFormatter::EnterAttribute(FArchiveFieldName AttributeName)
```

[Разбор связанной реализации](symbols-0326.md#sym-325796)

<a id="sym-325932"></a>

## FXmlArchiveOutputFormatter::EnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 61 · prototype

```
void FXmlArchiveOutputFormatter::EnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325799)

<a id="sym-325933"></a>

## FXmlArchiveOutputFormatter::LeaveAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 62 · prototype

```
void FXmlArchiveOutputFormatter::LeaveAttribute()
```

[Разбор связанной реализации](symbols-0326.md#sym-325797)

<a id="sym-325934"></a>

## FXmlArchiveOutputFormatter::LeaveAttributedValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 63 · prototype

```
void FXmlArchiveOutputFormatter::LeaveAttributedValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325798)

<a id="sym-325935"></a>

## FXmlArchiveOutputFormatter::TryEnterAttribute

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 64 · prototype

```
bool FXmlArchiveOutputFormatter::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSaving)
```

[Разбор связанной реализации](symbols-0326.md#sym-325801)

<a id="sym-325936"></a>

## FXmlArchiveOutputFormatter::TryEnterAttributedValueValue

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 66 · prototype

```
bool FXmlArchiveOutputFormatter::TryEnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-0326.md#sym-325800)

<a id="sym-325937"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 68 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(uint8 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325802)

<a id="sym-325938"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 69 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(uint16 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325803)

<a id="sym-325939"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 70 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(uint32 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325804)

<a id="sym-325940"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 71 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(uint64 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325805)

<a id="sym-325941"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 72 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(int8 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325806)

<a id="sym-325942"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 73 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(int16 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325807)

<a id="sym-325943"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 74 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(int32 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325808)

<a id="sym-325944"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 75 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(int64 & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325809)

<a id="sym-325945"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 76 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(float & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325810)

<a id="sym-325946"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 77 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(double & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325811)

<a id="sym-325947"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 78 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(bool & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325812)

<a id="sym-325948"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 79 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(UTF32CHAR & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325813)

<a id="sym-325949"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 80 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(FString & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325814)

<a id="sym-325950"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 81 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(FName & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325815)

<a id="sym-325951"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 82 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(UObject * & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325816)

<a id="sym-325952"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 83 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(FText & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325817)

<a id="sym-325953"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 84 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325818)

<a id="sym-325954"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 85 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325819)

<a id="sym-325955"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 86 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325820)

<a id="sym-325956"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 87 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325821)

<a id="sym-325957"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 88 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325822)

<a id="sym-325958"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 89 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(TArray<uint8> & Value)
```

[Разбор связанной реализации](symbols-0326.md#sym-325823)

<a id="sym-325959"></a>

## FXmlArchiveOutputFormatter::Serialize

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 90 · prototype

```
void FXmlArchiveOutputFormatter::Serialize(void * Data,uint64 DataSize)
```

[Разбор связанной реализации](symbols-0326.md#sym-325824)

<a id="sym-325960"></a>

## FXmlArchiveOutputFormatter::SetObjectIndicesMap

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 92 · function

```
void FXmlArchiveOutputFormatter::SetObjectIndicesMap(const TMap<UObject *,FPackageIndex> * InObjectIndicesMap)
```

Выполняет присваивание ObjectIndicesMap из InObjectIndicesMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в ObjectIndicesMap значение InObjectIndicesMap
```

<a id="sym-325961"></a>

## FXmlArchiveOutputFormatter::IsObjectAllowed

Plugins/Experimental/SerializationUtils/Source/XmlSerialization/Public/Formatters/XmlArchiveOutputFormatter.h, строка 98 · prototype

```
bool FXmlArchiveOutputFormatter::IsObjectAllowed(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0326.md#sym-325825)

<a id="sym-325962"></a>

## UShotgridEngine::GetInstance

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.cpp, строка 11 · function

```
UShotgridEngine * UShotgridEngine::GetInstance()
```

AST · строки 11–23

```
15 Объявляет — TArray<UClass*> ShotgridEngineClasses;
16 Вызывает GetDerivedClasses(UShotgridEngine::StaticClass(), ShotgridEngineClasses)
17 Объявляет — int32 NumClasses = ShotgridEngineClasses.Num();
18 Если (NumClasses > 0)
20   Возвращает Cast<UShotgridEngine>(ShotgridEngineClasses[NumClasses - 1]->GetDefaultObject())
22 Возвращает nullptr
```

<a id="sym-325963"></a>

## OnEditorExit

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.cpp, строка 25 · function

```
void OnEditorExit()
```

AST · строки 25–31

```
27 Если (UShotgridEngine* Engine = UShotgridEngine::GetInstance())
29   Вызывает Engine->Shutdown()
```

<a id="sym-325964"></a>

## UShotgridEngine::OnEngineInitialized

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.cpp, строка 33 · function

```
void UShotgridEngine::OnEngineInitialized() const
```

AST · строки 33–36

```
35 Вызывает IPythonScriptPlugin::Get()->OnPythonShutdown().AddStatic(OnEditorExit)
```

<a id="sym-325965"></a>

## UShotgridEngine::SetSelection

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.cpp, строка 38 · function

```
void UShotgridEngine::SetSelection(const TArray<FAssetData> * InSelectedAssets,const TArray<AActor * > * InSelectedActors)
```

AST · строки 38–68

```
40 Вызывает SelectedAssets.Reset()
41 Вызывает WeakSelectedActors.Reset()
43 Если (InSelectedAssets)
45   Записывает в SelectedAssets значение *InSelectedAssets
47 Если (InSelectedActors)
50   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
51   Объявляет — TArray<FAssetData> AllReferencedAssets;
52   Перебор — for (const AActor* Actor : *InSelectedActors)
54     Вызывает WeakSelectedActors.Add(Actor)
56     Объявляет — TArray<UObject*> ActorAssets = GetReferencedAssets(Actor);
57     Перебор — for (UObject* Asset : ActorAssets)
59       Если (IsValid(Asset) && Asset->IsAsset())
61         Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(Asset));
62         Вызывает AllReferencedAssets.AddUnique(MoveTemp(AssetData))
66   Записывает в SelectedAssets значение MoveTemp(AllReferencedAssets)
```

<a id="sym-325966"></a>

## UShotgridEngine::GetSelectedActors

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.cpp, строка 70 · function

```
TArray<AActor * > UShotgridEngine::GetSelectedActors()
```

AST · строки 70–81

```
72 Объявляет — TArray<AActor*> Actors;
73 Перебор — for (const FWeakObjectPtr& ObjPtr : WeakSelectedActors)
75   Если (AActor* Actor = Cast<AActor>(ObjPtr.Get()))
77     Вызывает Actors.Add(Actor)
80 Возвращает Actors
```

<a id="sym-325967"></a>

## UShotgridEngine::GetReferencedAssets

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.cpp, строка 83 · function

```
TArray<UObject * > UShotgridEngine::GetReferencedAssets(const AActor * Actor) const
```

AST · строки 83–93

```
85 Объявляет — TArray<UObject*> ReferencedAssets;
87 Если (Actor)
89   Вызывает Actor->GetReferencedContentObjects(ReferencedAssets)
92 Возвращает ReferencedAssets
```

<a id="sym-325968"></a>

## UShotgridEngine::GetShotgridWorkDir

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.cpp, строка 95 · function

```
FString UShotgridEngine::GetShotgridWorkDir()
```

AST · строки 95–98

```
97 Возвращает FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())
```

<a id="sym-325969"></a>

## UShotgridEngine::GetInstance

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.h, строка 47 · prototype

```
UShotgridEngine * UShotgridEngine::GetInstance()
```

[Разбор связанной реализации](symbols-0326.md#sym-325962)

Комментарий исходника

```
Get the instance of the Python Shotgrid Engine
```

<a id="sym-325970"></a>

## UShotgridEngine::OnEngineInitialized

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.h, строка 51 · prototype

```
void UShotgridEngine::OnEngineInitialized() const
```

[Разбор связанной реализации](symbols-0326.md#sym-325964)

Комментарий исходника

```
Callback for when the Python Shotgrid Engine has finished initialization
```

<a id="sym-325971"></a>

## UShotgridEngine::GetShotgridMenuItems

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.h, строка 55 · prototype

```
TArray<FShotgridMenuItem> UShotgridEngine::GetShotgridMenuItems() const
```

Явное объявление · строки 55–55

```
55 Объявляет событие UShotgridEngine::GetShotgridMenuItems для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-325972"></a>

## UShotgridEngine::ExecuteCommand

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.h, строка 59 · prototype

```
void UShotgridEngine::ExecuteCommand(const FString & CommandName) const
```

Явное объявление · строки 59–59

```
59 Объявляет событие UShotgridEngine::ExecuteCommand для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-325973"></a>

## UShotgridEngine::Shutdown

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.h, строка 63 · prototype

```
void UShotgridEngine::Shutdown() const
```

Явное объявление · строки 63–63

```
63 Объявляет событие UShotgridEngine::Shutdown для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-325974"></a>

## UShotgridEngine::SetSelection

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.h, строка 66 · prototype

```
void UShotgridEngine::SetSelection(const TArray<FAssetData> * InSelectedAssets,const TArray<AActor * > * InSelectedActors)
```

[Разбор связанной реализации](symbols-0326.md#sym-325965)

Комментарий исходника

```
Set the selected objects that will be used to determine the Shotgrid Engine context and execute Shotgrid commands
```

<a id="sym-325975"></a>

## UShotgridEngine::GetReferencedAssets

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.h, строка 70 · prototype

```
TArray<UObject * > UShotgridEngine::GetReferencedAssets(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-0326.md#sym-325967)

Комментарий исходника

```
Get the assets that are referenced by the given Actor
```

<a id="sym-325976"></a>

## UShotgridEngine::GetShotgridWorkDir

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.h, строка 74 · prototype

```
FString UShotgridEngine::GetShotgridWorkDir()
```

[Разбор связанной реализации](symbols-0326.md#sym-325968)

Комментарий исходника

```
Get the root path for the Shotgrid work area
```

<a id="sym-325977"></a>

## UShotgridEngine::GetSelectedActors

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridEngine.h, строка 85 · prototype

```
TArray<AActor * > UShotgridEngine::GetSelectedActors()
```

[Разбор связанной реализации](symbols-0326.md#sym-325966)

Комментарий исходника

```
Selected actors to be used for Shotgrid commands
```

<a id="sym-325978"></a>

## FShotgridModule::OnEngineStartupComplete

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridModule.cpp, строка 16 · function

```
void FShotgridModule::OnEngineStartupComplete()
```

AST · строки 16–21

```
18 Вызывает RegisterSettings()
20 Вызывает FShotgridUIManager::Initialize()
```

<a id="sym-325979"></a>

## FShotgridModule::OnEnginePreExit

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridModule.cpp, строка 23 · function

```
void FShotgridModule::OnEnginePreExit()
```

AST · строки 23–28

```
25 Вызывает FShotgridUIManager::Shutdown()
27 Вызывает UnregisterSettings()
```

<a id="sym-325980"></a>

## FShotgridModule::StartupModule

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridModule.cpp, строка 29 · function

```
void FShotgridModule::StartupModule()
```

AST · строки 29–36

```
31 Если (GIsEditor && !IsRunningCommandlet())
33   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddStatic(&OnEngineStartupComplete)
34   Вызывает FCoreDelegates::OnEnginePreExit.AddStatic(&OnEnginePreExit)
```

<a id="sym-325981"></a>

## FShotgridModule::ShutdownModule

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridModule.cpp, строка 38 · function

```
void FShotgridModule::ShutdownModule()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-325982"></a>

## FShotgridModule::RegisterSettings

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridModule.cpp, строка 43 · function

```
void FShotgridModule::RegisterSettings()
```

AST · строки 43–54

```
45 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
46 Если (SettingsModule != nullptr)
48   Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "Shotgrid", LOCTEXT("ShotgridSettingsName", "ShotGrid"), LOCTEXT("ShotgridSettingsDescription", "Configure the ShotGrid plugin."), GetMutableDefault<UShotgridSettings>() );
```

<a id="sym-325983"></a>

## FShotgridModule::UnregisterSettings

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridModule.cpp, строка 56 · function

```
void FShotgridModule::UnregisterSettings()
```

AST · строки 56–63

```
58 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
59 Если (SettingsModule != nullptr)
61   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Shotgrid")
```

<a id="sym-325984"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridModule.cpp, строка 66 · prototype

```
IMPLEMENT_MODULE(FShotgridModule,Shotgrid)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-325985"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridSettings.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogShotgrid,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-325986"></a>

## UShotgridSettings::PostInitProperties

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridSettings.cpp, строка 9 · function

```
void UShotgridSettings::PostInitProperties()
```

AST · строки 9–14

```
11 Вызывает Super::PostInitProperties()
13 Вызывает ApplyMetaDataTagsSettings()
```

<a id="sym-325987"></a>

## UShotgridSettings::ApplyMetaDataTagsSettings

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridSettings.cpp, строка 16 · function

```
void UShotgridSettings::ApplyMetaDataTagsSettings()
```

AST · строки 16–34

```
18 Объявляет — TSet<FName>& GlobalTagsForAssetRegistry = UObject::GetMetaDataTagsForAssetRegistry();
19 Перебор — for (FName Tag : MetaDataTagsForAssetRegistry)
21   Если (!Tag.IsNone())
23     Если (!GlobalTagsForAssetRegistry.Contains(Tag))
25       Вызывает GlobalTagsForAssetRegistry.Add(Tag)
27     Иначе
30       Вызывает UE_LOGF(LogShotgrid, Warning, "Cannot use duplicate metadata tag '%ls' for Asset Registry", *Tag.ToString())
```

<a id="sym-325988"></a>

## UShotgridSettings::ClearMetaDataTagsSettings

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridSettings.cpp, строка 36 · function

```
void UShotgridSettings::ClearMetaDataTagsSettings()
```

AST · строки 36–46

```
38 Объявляет — TSet<FName>& GlobalTagsForAssetRegistry = UObject::GetMetaDataTagsForAssetRegistry();
39 Перебор — for (FName Tag : MetaDataTagsForAssetRegistry)
41   Если (!Tag.IsNone())
43     Вызывает GlobalTagsForAssetRegistry.Remove(Tag)
```

<a id="sym-325989"></a>

## UShotgridSettings::PreEditChange

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridSettings.cpp, строка 48 · function

```
void UShotgridSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 48–60

```
50 Вызывает Super::PreEditChange(PropertyAboutToChange)
52 Если (PropertyAboutToChange != nullptr)
54   Объявляет — FName PropertyName = PropertyAboutToChange->GetFName();
55   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UShotgridSettings, MetaDataTagsForAssetRegistry))
57     Вызывает ClearMetaDataTagsSettings()
```

<a id="sym-325990"></a>

## UShotgridSettings::PostEditChangeProperty

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridSettings.cpp, строка 62 · function

```
void UShotgridSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 62–90

```
64 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
66 Объявляет — FName PropertyName = (PropertyChangedEvent.MemberProperty != NULL) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
67 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UShotgridSettings, MetaDataTagsForAssetRegistry))
69   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
72     Объявляет — int32 Index = PropertyChangedEvent.GetArrayIndex(PropertyName.ToString());
73     Если (Index > 0)
75       Объявляет — TSet<FName>::TIterator It = MetaDataTagsForAssetRegistry.CreateIterator();
76       Цикл — for (int32 i = 0; i < Index; ++i)
78         Операция — ++It
80       Объявляет — FName NewValue = It ? *It : FName();
81       Если (UObject::GetMetaDataTagsForAssetRegistry().Contains(NewValue))
83         Записывает в *It значение FName()
84         Вызывает UE_LOGF(LogShotgrid, Warning, "Cannot use duplicate metadata tag '%ls' for Asset Registry", *NewValue.ToString())
88   Вызывает ApplyMetaDataTagsSettings()
```

<a id="sym-325991"></a>

## UShotgridSettings::PostInitProperties

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridSettings.h, строка 21 · prototype

```
void UShotgridSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0326.md#sym-325986)

<a id="sym-325992"></a>

## UShotgridSettings::PreEditChange

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridSettings.h, строка 22 · prototype

```
void UShotgridSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0326.md#sym-325989)

<a id="sym-325993"></a>

## UShotgridSettings::PostEditChangeProperty

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridSettings.h, строка 23 · prototype

```
void UShotgridSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0326.md#sym-325990)

<a id="sym-325994"></a>

## UShotgridSettings::ApplyMetaDataTagsSettings

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridSettings.h, строка 26 · prototype

```
void UShotgridSettings::ApplyMetaDataTagsSettings()
```

[Разбор связанной реализации](symbols-0326.md#sym-325987)

<a id="sym-325995"></a>

## UShotgridSettings::ClearMetaDataTagsSettings

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridSettings.h, строка 27 · prototype

```
void UShotgridSettings::ClearMetaDataTagsSettings()
```

[Разбор связанной реализации](symbols-0326.md#sym-325988)

<a id="sym-325996"></a>

## FShotgridStyle::Initialize

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.cpp, строка 14 · function

```
void FShotgridStyle::Initialize()
```

AST · строки 14–21

```
16 Если (!ShotgridStyleInstance.IsValid())
18   Записывает в ShotgridStyleInstance значение Create()
19   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*ShotgridStyleInstance)
```

<a id="sym-325997"></a>

## FShotgridStyle::Shutdown

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.cpp, строка 23 · function

```
void FShotgridStyle::Shutdown()
```

AST · строки 23–30

```
25 Если (ShotgridStyleInstance.IsValid())
27   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*ShotgridStyleInstance)
28   Вызывает ShotgridStyleInstance.Reset()
```

<a id="sym-325998"></a>

## FShotgridStyle::GetStyleSetName

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.cpp, строка 32 · function

```
FName FShotgridStyle::GetStyleSetName()
```

AST · строки 32–36

```
34 Объявляет — static FName StyleSetName(TEXT("ShotgridStyle"));
35 Возвращает StyleSetName
```

<a id="sym-325999"></a>

## FShotgridStyle::GetContextName

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.cpp, строка 38 · function

```
FName FShotgridStyle::GetContextName()
```

AST · строки 38–42

```
40 Объявляет — static FName ContextName(TEXT("Shotgrid"));
41 Возвращает ContextName
```

<a id="sym-326000"></a>

## FShotgridStyle::Create

Plugins/Experimental/Shotgrid/Source/Shotgrid/Private/ShotgridStyle.cpp, строка 49 · function

```
TUniquePtr<FSlateStyleSet> FShotgridStyle::Create()
```

AST · строки 49–55

```
51 Объявляет — TUniquePtr< FSlateStyleSet > Style = MakeUnique<FSlateStyleSet>(GetStyleSetName());
52 Вызывает Style->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/Shotgrid/Resources"))
54 Возвращает Style
```

