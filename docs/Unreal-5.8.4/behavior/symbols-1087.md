# Записи 1086001–1087000

[По модулям](README.md) · [Предыдущий том](symbols-1086.md) · [Следующий том](symbols-1088.md)

<a id="sym-1086001"></a>

## FComponentTreeItem::ShouldShowVisibilityState

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 50 · function

```
bool FComponentTreeItem::ShouldShowVisibilityState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1086002"></a>

## FComponentTreeItem::HasVisibilityInfo

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 51 · function

```
bool FComponentTreeItem::HasVisibilityInfo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1086003"></a>

## FComponentTreeItem::GetVisibility

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 52 · function

```
bool FComponentTreeItem::GetVisibility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-1086004"></a>

## SceneOutliner::FFolderPathSelector::operator ()

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 17 · prototype

```
bool SceneOutliner::FFolderPathSelector::operator ()(TWeakPtr<ISceneOutlinerTreeItem> Item,FFolder & DataOut) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085149)

<a id="sym-1086005"></a>

## FFolderTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 29 · prototype

```
FFolderTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilterPredicate,const FFolder &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const FFolder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1086006"></a>

## FFolderTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 30 · prototype

```
FFolderTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FInteractivePredicate,const FFolder &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const FFolder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1086007"></a>

## FFolderTreeItem::Filter

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 32 · function

```
bool FFolderTreeItem::Filter(FFilterPredicate Pred) const
```

AST · строки 32–35

```
34 Возвращает Pred.Execute(GetFolder())
```

<a id="sym-1086008"></a>

## FFolderTreeItem::GetInteractiveState

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 37 · function

```
bool FFolderTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

AST · строки 37–40

```
39 Возвращает Pred.Execute(GetFolder())
```

<a id="sym-1086009"></a>

## FFolderTreeItem::FFolderTreeItem

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 48 · prototype

```
UE_API FFolderTreeItem::FFolderTreeItem(const FFolder & InFolder,FSceneOutlinerTreeItemType InType)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085150)

<a id="sym-1086010"></a>

## FFolderTreeItem::FFolderTreeItem

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 49 · prototype

```
UE_API FFolderTreeItem::FFolderTreeItem(const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085151)

<a id="sym-1086011"></a>

## FFolderTreeItem::FFolderTreeItem

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 51 · prototype

```
UE_API FFolderTreeItem::FFolderTreeItem(FName InPath)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085152)

Комментарий исходника

```
Constructor that takes a path to this folder (including leaf-name)
```

<a id="sym-1086012"></a>

## FFolderTreeItem::FFolderTreeItem

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 53 · prototype

```
UE_API FFolderTreeItem::FFolderTreeItem(FName InPath,FSceneOutlinerTreeItemType Type)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085153)

Комментарий исходника

```
Constructor that takes a path to this folder and a subclass tree item type (used for subclassing FFolderTreeItem)
```

<a id="sym-1086013"></a>

## FFolderTreeItem::IsValid

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 56 · function

```
bool FFolderTreeItem::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1086014"></a>

## FFolderTreeItem::GetID

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 57 · prototype

```
UE_API FSceneOutlinerTreeItemID FFolderTreeItem::GetID() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085155)

<a id="sym-1086015"></a>

## FFolderTreeItem::GetRootObject

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 58 · prototype

```
UE_API FFolder::FRootObject FFolderTreeItem::GetRootObject() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085156)

<a id="sym-1086016"></a>

## FFolderTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 59 · prototype

```
UE_API FString FFolderTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085157)

<a id="sym-1086017"></a>

## FFolderTreeItem::CanInteract

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 60 · prototype

```
UE_API bool FFolderTreeItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085158)

<a id="sym-1086018"></a>

## FFolderTreeItem::GenerateContextMenu

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 61 · prototype

```
UE_API void FFolderTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085160)

<a id="sym-1086019"></a>

## FFolderTreeItem::Delete

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 63 · function

```
void FFolderTreeItem::Delete(const FFolder & InNewParentFolder)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1086020"></a>

## FFolderTreeItem::SetPath

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 65 · prototype

```
UE_API void FFolderTreeItem::SetPath(const FName & InNewPath)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085154)

<a id="sym-1086021"></a>

## FFolderTreeItem::GetPath

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 66 · function

```
const FName & FFolderTreeItem::GetPath() const
```

Границы Ctags · строки 66–66

```
66 Возвращает Path
```

<a id="sym-1086022"></a>

## FFolderTreeItem::GetLeafName

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 67 · function

```
const FName & FFolderTreeItem::GetLeafName() const
```

Границы Ctags · строки 67–67

```
67 Возвращает LeafName
```

<a id="sym-1086023"></a>

## FFolderTreeItem::GetFolder

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 68 · function

```
FFolder FFolderTreeItem::GetFolder() const
```

Возвращает результат FFolder с аргументами RootObject, Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает FFolder(RootObject, Path)
```

<a id="sym-1086024"></a>

## FFolderTreeItem::ShouldShowPinnedState

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 70 · function

```
bool FFolderTreeItem::ShouldShowPinnedState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-1086025"></a>

## FFolderTreeItem::HasPinnedStateInfo

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 71 · function

```
bool FFolderTreeItem::HasPinnedStateInfo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-1086026"></a>

## FFolderTreeItem::MoveTo

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 75 · function

```
void FFolderTreeItem::MoveTo(const FFolder & InNewParentFolder)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1086027"></a>

## FFolderTreeItem::CreateSubFolder

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 78 · function

```
void FFolderTreeItem::CreateSubFolder(TWeakPtr<SSceneOutliner> WeakOutliner)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1086028"></a>

## FFolderTreeItem::DuplicateHierarchy

Source/Editor/SceneOutliner/Public/FolderTreeItem.h, строка 80 · prototype

```
UE_API void FFolderTreeItem::DuplicateHierarchy(TWeakPtr<SSceneOutliner> WeakOutliner)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085159)

Комментарий исходника

```
Duplicate folder hierarchy
```

<a id="sym-1086029"></a>

## ISceneOutliner::Refresh

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 25 · prototype

```
void ISceneOutliner::Refresh()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086030"></a>

## ISceneOutliner::FullRefresh

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 28 · prototype

```
void ISceneOutliner::FullRefresh()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086031"></a>

## ISceneOutliner::GetFilterHighlightText

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 31 · prototype

```
TAttribute<FText> ISceneOutliner::GetFilterHighlightText() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086032"></a>

## ISceneOutliner::GetSharedData

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 34 · prototype

```
const FSharedSceneOutlinerData & ISceneOutliner::GetSharedData() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086033"></a>

## ISceneOutliner::GetTree

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 37 · prototype

```
const STreeView<FSceneOutlinerTreeItemPtr> & ISceneOutliner::GetTree() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086034"></a>

## ISceneOutliner::SetKeyboardFocus

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 40 · prototype

```
void ISceneOutliner::SetKeyboardFocus()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086035"></a>

## ISceneOutliner::GetCachedIconForClass

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 43 · prototype

```
const FSlateBrush * ISceneOutliner::GetCachedIconForClass(FName InClassName) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086036"></a>

## ISceneOutliner::CacheIconForClass

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 46 · prototype

```
void ISceneOutliner::CacheIconForClass(FName InClassName,const FSlateBrush * InSlateBrush)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086037"></a>

## ISceneOutliner::CanExecuteRenameRequest

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 49 · prototype

```
bool ISceneOutliner::CanExecuteRenameRequest(const ISceneOutlinerTreeItem & ItemPtr) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086038"></a>

## ISceneOutliner::AddFilter

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 56 · prototype

```
int32 ISceneOutliner::AddFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086039"></a>

## ISceneOutliner::AddFilterToFilterBar

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 62 · prototype

```
void ISceneOutliner::AddFilterToFilterBar(const TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> & InFilter)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086040"></a>

## ISceneOutliner::DisableAllFilterBarFilters

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 68 · prototype

```
void ISceneOutliner::DisableAllFilterBarFilters(bool bRemove)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086041"></a>

## ISceneOutliner::RemoveFilter

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 75 · prototype

```
bool ISceneOutliner::RemoveFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086042"></a>

## ISceneOutliner::AddInteractiveFilter

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 82 · prototype

```
int32 ISceneOutliner::AddInteractiveFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086043"></a>

## ISceneOutliner::RemoveInteractiveFilter

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 89 · prototype

```
bool ISceneOutliner::RemoveInteractiveFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086044"></a>

## ISceneOutliner::GetFilterAtIndex

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 96 · prototype

```
TSharedPtr<FSceneOutlinerFilter> ISceneOutliner::GetFilterAtIndex(int32 Index)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086045"></a>

## ISceneOutliner::GetFilterCount

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 99 · prototype

```
int32 ISceneOutliner::GetFilterCount() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086046"></a>

## ISceneOutliner::AddColumn

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 107 · prototype

```
void ISceneOutliner::AddColumn(FName ColumnId,const FSceneOutlinerColumnInfo & ColumnInfo)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086047"></a>

## ISceneOutliner::RemoveColumn

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 113 · prototype

```
void ISceneOutliner::RemoveColumn(FName ColumnId)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086048"></a>

## ISceneOutliner::GetColumnIds

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 116 · prototype

```
TArray<FName> ISceneOutliner::GetColumnIds() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086049"></a>

## ISceneOutliner::GetColumnSortMode

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 119 · prototype

```
EColumnSortMode::Type ISceneOutliner::GetColumnSortMode(const FName ColumnId) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086050"></a>

## ISceneOutliner::GetTypeSortPriority

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 121 · prototype

```
uint32 ISceneOutliner::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086051"></a>

## ISceneOutliner::RequestSort

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 124 · prototype

```
void ISceneOutliner::RequestSort()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086052"></a>

## ISceneOutliner::Delete_CanExecute

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 127 · prototype

```
bool ISceneOutliner::Delete_CanExecute()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086053"></a>

## ISceneOutliner::Rename_CanExecute

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 130 · prototype

```
bool ISceneOutliner::Rename_CanExecute()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086054"></a>

## ISceneOutliner::Rename_Execute

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 133 · prototype

```
void ISceneOutliner::Rename_Execute()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086055"></a>

## ISceneOutliner::Cut_CanExecute

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 136 · prototype

```
bool ISceneOutliner::Cut_CanExecute()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086056"></a>

## ISceneOutliner::Copy_CanExecute

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 139 · prototype

```
bool ISceneOutliner::Copy_CanExecute()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086057"></a>

## ISceneOutliner::Paste_CanExecute

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 142 · prototype

```
bool ISceneOutliner::Paste_CanExecute()
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086058"></a>

## ISceneOutliner::CanSupportDragAndDrop

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 145 · prototype

```
bool ISceneOutliner::CanSupportDragAndDrop() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086059"></a>

## ISceneOutliner::SetSelection

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 148 · prototype

```
void ISceneOutliner::SetSelection(const TFunctionRef<bool (ISceneOutlinerTreeItem &)> Selector)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086060"></a>

## ISceneOutliner::PinItems

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 151 · prototype

```
void ISceneOutliner::PinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086061"></a>

## ISceneOutliner::UnpinItems

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 154 · prototype

```
void ISceneOutliner::UnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086062"></a>

## ISceneOutliner::CanPinItems

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 157 · prototype

```
bool ISceneOutliner::CanPinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086063"></a>

## ISceneOutliner::CanUnpinItems

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 160 · prototype

```
bool ISceneOutliner::CanUnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086064"></a>

## ISceneOutliner::PinSelectedItems

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 163 · prototype

```
void ISceneOutliner::PinSelectedItems()
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086065"></a>

## ISceneOutliner::UnpinSelectedItems

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 166 · prototype

```
void ISceneOutliner::UnpinSelectedItems()
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086066"></a>

## ISceneOutliner::CanPinSelectedItems

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 169 · prototype

```
bool ISceneOutliner::CanPinSelectedItems() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086067"></a>

## ISceneOutliner::CanUnpinSelectedItems

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 172 · prototype

```
bool ISceneOutliner::CanUnpinSelectedItems() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086068"></a>

## ISceneOutliner::FrameSelectedItems

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 175 · prototype

```
void ISceneOutliner::FrameSelectedItems()
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086069"></a>

## ISceneOutliner::FrameItem

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 178 · prototype

```
void ISceneOutliner::FrameItem(const FSceneOutlinerTreeItemID & Item)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086070"></a>

## ISceneOutliner::SetItemExpansion

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 181 · function

```
void ISceneOutliner::SetItemExpansion(const FSceneOutlinerTreeItemPtr & Item,bool bIsExpanded)
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-1086071"></a>

## ISceneOutliner::GetMode

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 184 · function

```
const ISceneOutlinerMode * ISceneOutliner::GetMode() const
```

AST · строки 184–184

```
184 Возвращает Mode
```

<a id="sym-1086072"></a>

## ISceneOutliner::GetItemSourceControl

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 187 · prototype

```
TSharedPtr<FSceneOutlinerTreeItemSCC> ISceneOutliner::GetItemSourceControl(const FSceneOutlinerTreeItemPtr & InItem)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086073"></a>

## ISceneOutliner::IsFilterActive

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 190 · prototype

```
bool ISceneOutliner::IsFilterActive(const FString & FilterName) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086074"></a>

## ISceneOutliner::GetTreeItem

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 193 · prototype

```
FSceneOutlinerTreeItemPtr ISceneOutliner::GetTreeItem(FSceneOutlinerTreeItemID,bool bIncludePending=false)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086075"></a>

## ISceneOutliner::SetNextUIRefreshDelay

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 197 · prototype

```
void ISceneOutliner::SetNextUIRefreshDelay(float InDelay)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086076"></a>

## ISceneOutliner::GetOutlinerIdentifier

Source/Editor/SceneOutliner/Public/ISceneOutliner.h, строка 200 · prototype

```
FName ISceneOutliner::GetOutlinerIdentifier() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086077"></a>

## ISceneOutlinerColumn::~ISceneOutlinerColumn

Source/Editor/SceneOutliner/Public/ISceneOutlinerColumn.h, строка 18 · prototype

```
ISceneOutlinerColumn::~ISceneOutlinerColumn()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1086078"></a>

## ISceneOutlinerColumn::GetColumnID

Source/Editor/SceneOutliner/Public/ISceneOutlinerColumn.h, строка 20 · prototype

```
FName ISceneOutlinerColumn::GetColumnID()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086079"></a>

## ISceneOutlinerColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Public/ISceneOutlinerColumn.h, строка 22 · prototype

```
SHeaderRow::FColumn::FArguments ISceneOutlinerColumn::ConstructHeaderRowColumn()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086080"></a>

## ISceneOutlinerColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Public/ISceneOutlinerColumn.h, строка 24 · prototype

```
const TSharedRef<SWidget> ISceneOutlinerColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086081"></a>

## ISceneOutlinerColumn::Tick

Source/Editor/SceneOutliner/Public/ISceneOutlinerColumn.h, строка 26 · function

```
void ISceneOutlinerColumn::Tick(double InCurrentTime,float InDeltaTime)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1086082"></a>

## ISceneOutlinerColumn::PopulateSearchStrings

Source/Editor/SceneOutliner/Public/ISceneOutlinerColumn.h, строка 30 · function

```
void ISceneOutlinerColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1086083"></a>

## ISceneOutlinerColumn::SupportsSorting

Source/Editor/SceneOutliner/Public/ISceneOutlinerColumn.h, строка 32 · function

```
bool ISceneOutlinerColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1086084"></a>

## ISceneOutlinerColumn::SortItems

Source/Editor/SceneOutliner/Public/ISceneOutlinerColumn.h, строка 34 · function

```
void ISceneOutlinerColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1086085"></a>

## ISceneOutlinerColumn::OnSortRequested

Source/Editor/SceneOutliner/Public/ISceneOutlinerColumn.h, строка 37 · function

```
void ISceneOutlinerColumn::OnSortRequested(const EColumnSortPriority::Type SortPriority,const EColumnSortMode::Type InSortMode)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1086086"></a>

## ISceneOutlinerColumn::IsSortReady

Source/Editor/SceneOutliner/Public/ISceneOutlinerColumn.h, строка 40 · function

```
bool ISceneOutlinerColumn::IsSortReady()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1086087"></a>

## ISceneOutlinerHierarchy::ISceneOutlinerHierarchy

Source/Editor/SceneOutliner/Public/ISceneOutlinerHierarchy.h, строка 14 · function

```
ISceneOutlinerHierarchy::ISceneOutlinerHierarchy(ISceneOutlinerMode * InMode)
```

AST · строки 14–14

```
14 Инициализирует — : Mode(InMode)
14 Пустое тело функции.
```

<a id="sym-1086088"></a>

## ISceneOutlinerHierarchy::~ISceneOutlinerHierarchy

Source/Editor/SceneOutliner/Public/ISceneOutlinerHierarchy.h, строка 15 · function

```
ISceneOutlinerHierarchy::~ISceneOutlinerHierarchy()
```

Передаёт управление HierarchyChangedEvent.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–15

```
15 Вызывает HierarchyChangedEvent.Clear()
```

<a id="sym-1086089"></a>

## ISceneOutlinerHierarchy::CreateItems

Source/Editor/SceneOutliner/Public/ISceneOutlinerHierarchy.h, строка 18 · prototype

```
void ISceneOutlinerHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086090"></a>

## ISceneOutlinerHierarchy::CreateChildren

Source/Editor/SceneOutliner/Public/ISceneOutlinerHierarchy.h, строка 20 · prototype

```
void ISceneOutlinerHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086091"></a>

## ISceneOutlinerHierarchy::FindOrCreateParentItem

Source/Editor/SceneOutliner/Public/ISceneOutlinerHierarchy.h, строка 22 · prototype

```
FSceneOutlinerTreeItemPtr ISceneOutlinerHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate=false)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086092"></a>

## ISceneOutlinerHierarchy::DECLARE_EVENT_OneParam

Source/Editor/SceneOutliner/Public/ISceneOutlinerHierarchy.h, строка 24 · function

```
ISceneOutlinerHierarchy::DECLARE_EVENT_OneParam(ISceneOutlinerHierarchy,FHierarchyChangedEvent,FSceneOutlinerHierarchyChangedData)
```

Границы Ctags · строки 24–25

```
25 Возвращает HierarchyChangedEvent
```

<a id="sym-1086093"></a>

## ISceneOutlinerMode::ISceneOutlinerMode

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 19 · function

```
ISceneOutlinerMode::ISceneOutlinerMode(SSceneOutliner * InSceneOutliner)
```

AST · строки 19–19

```
19 Инициализирует — : SceneOutliner(InSceneOutliner)
19 Пустое тело функции.
```

<a id="sym-1086094"></a>

## ISceneOutlinerMode::~ISceneOutlinerMode

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 21 · prototype

```
ISceneOutlinerMode::~ISceneOutlinerMode()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1086095"></a>

## ISceneOutlinerMode::Rebuild

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 24 · prototype

```
void ISceneOutlinerMode::Rebuild()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086096"></a>

## ISceneOutlinerMode::CreateItemFor

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 33 · function

```
FSceneOutlinerTreeItemPtr ISceneOutlinerMode::CreateItemFor(const TreeItemData & Data,bool bForce=false)
```

AST · строки 33–37

```
35 Возвращает SceneOutliner->CreateItemFor<TreeItemType>(Data, [this](const ISceneOutlinerTreeItem& Item) { OnItemPassesFilters(Item); }, bForce)
```

<a id="sym-1086097"></a>

## ISceneOutlinerMode::CreateItemFor::__anon2ce1e0dc0102

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 36 · function

```
ISceneOutlinerMode::CreateItemFor::__anon2ce1e0dc0102(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [this]
36 Вызывает OnItemPassesFilters(Item)
```

<a id="sym-1086098"></a>

## ISceneOutlinerMode::CreateViewContent

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 40 · function

```
void ISceneOutlinerMode::CreateViewContent(FMenuBuilder & MenuBuilder)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1086099"></a>

## ISceneOutlinerMode::InitializeViewMenuExtender

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 43 · function

```
void ISceneOutlinerMode::InitializeViewMenuExtender(TSharedPtr<FExtender> Extender)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1086100"></a>

## ISceneOutlinerMode::CreateFolderPickerMode

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 46 · function

```
FCreateSceneOutlinerMode ISceneOutlinerMode::CreateFolderPickerMode(const FFolder::FRootObject & InRootObject=FFolder::GetInvalidRootObject ()) const
```

Возвращает результат FCreateSceneOutlinerMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FCreateSceneOutlinerMode()
```

<a id="sym-1086101"></a>

## ISceneOutlinerMode::CreateDragDropOperation

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 49 · function

```
TSharedPtr<FDragDropOperation> ISceneOutlinerMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 49–49

```
49 Возвращает nullptr
```

<a id="sym-1086102"></a>

## ISceneOutlinerMode::ParseDragDrop

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 56 · function

```
bool ISceneOutlinerMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-1086103"></a>

## ISceneOutlinerMode::ValidateDrop

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 59 · function

```
FSceneOutlinerDragValidationInfo ISceneOutlinerMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

Возвращает результат FSceneOutlinerDragValidationInfo::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает FSceneOutlinerDragValidationInfo::Invalid()
```

<a id="sym-1086104"></a>

## ISceneOutlinerMode::OnDrop

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 62 · function

```
void ISceneOutlinerMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1086105"></a>

## ISceneOutlinerMode::OnDragOverItem

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 65 · function

```
FReply ISceneOutlinerMode::OnDragOverItem(const FDragDropEvent & Event,const ISceneOutlinerTreeItem & Item) const
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает FReply::Handled()
```

<a id="sym-1086106"></a>

## ISceneOutlinerMode::UpdateOperationDecorator

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 68 · function

```
bool ISceneOutlinerMode::UpdateOperationDecorator(const FDragDropEvent & Event,const FSceneOutlinerDragValidationInfo * ValidationInfo) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-1086107"></a>

## ISceneOutlinerMode::OnItemAdded

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 73 · function

```
void ISceneOutlinerMode::OnItemAdded(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1086108"></a>

## ISceneOutlinerMode::OnItemRemoved

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 75 · function

```
void ISceneOutlinerMode::OnItemRemoved(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1086109"></a>

## ISceneOutlinerMode::OnItemSelectionChanged

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 77 · function

```
void ISceneOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1086110"></a>

## ISceneOutlinerMode::OnItemDoubleClick

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 79 · function

```
void ISceneOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1086111"></a>

## ISceneOutlinerMode::OnItemClicked

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 81 · function

```
void ISceneOutlinerMode::OnItemClicked(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1086112"></a>

## ISceneOutlinerMode::OnFilterTextChanged

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 83 · function

```
void ISceneOutlinerMode::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1086113"></a>

## ISceneOutlinerMode::OnFilterTextCommited

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 85 · function

```
void ISceneOutlinerMode::OnFilterTextCommited(FSceneOutlinerItemSelection & Selection,ETextCommit::Type CommitType)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1086114"></a>

## ISceneOutlinerMode::OnItemPassesFilters

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 87 · function

```
void ISceneOutlinerMode::OnItemPassesFilters(const ISceneOutlinerTreeItem & Item)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1086115"></a>

## ISceneOutlinerMode::OnKeyDown

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 89 · function

```
FReply ISceneOutlinerMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает FReply::Unhandled()
```

<a id="sym-1086116"></a>

## ISceneOutlinerMode::CreateContextMenu

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 92 · function

```
TSharedPtr<SWidget> ISceneOutlinerMode::CreateContextMenu()
```

AST · строки 92–92

```
92 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1086117"></a>

## ISceneOutlinerMode::CanRenameItem

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 94 · function

```
bool ISceneOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–94

```
94 Возвращает false
```

<a id="sym-1086118"></a>

## ISceneOutlinerMode::CanCustomizeToolbar

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 96 · function

```
bool ISceneOutlinerMode::CanCustomizeToolbar() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-1086119"></a>

## ISceneOutlinerMode::CustomAddToToolbar

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 98 · function

```
void ISceneOutlinerMode::CustomAddToToolbar(TSharedPtr<SHorizontalBox> Toolbar)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1086120"></a>

## ISceneOutlinerMode::CanInteract

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 100 · function

```
bool ISceneOutlinerMode::CanInteract(const ISceneOutlinerTreeItem & Item) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-1086121"></a>

## ISceneOutlinerMode::CanPopulate

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 102 · function

```
bool ISceneOutlinerMode::CanPopulate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-1086122"></a>

## ISceneOutlinerMode::SynchronizeSelection

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 105 · function

```
void ISceneOutlinerMode::SynchronizeSelection()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1086123"></a>

## ISceneOutlinerMode::OnDuplicateSelected

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 107 · function

```
void ISceneOutlinerMode::OnDuplicateSelected()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1086124"></a>

## ISceneOutlinerMode::GetRootObject

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 110 · function

```
FFolder::FRootObject ISceneOutlinerMode::GetRootObject() const
```

Возвращает результат FFolder::GetInvalidRootObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает FFolder::GetInvalidRootObject()
```

<a id="sym-1086125"></a>

## ISceneOutlinerMode::GetPasteTargetRootObject

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 112 · function

```
FFolder::FRootObject ISceneOutlinerMode::GetPasteTargetRootObject() const
```

Возвращает результат FFolder::GetInvalidRootObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает FFolder::GetInvalidRootObject()
```

<a id="sym-1086126"></a>

## ISceneOutlinerMode::GetSelectionMode

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 115 · function

```
ESelectionMode::Type ISceneOutlinerMode::GetSelectionMode() const
```

AST · строки 115–115

```
115 Возвращает ESelectionMode::Single
```

<a id="sym-1086127"></a>

## ISceneOutlinerMode::GetTypeSortPriority

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 117 · function

```
int32 ISceneOutlinerMode::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 117–117

```
117 Возвращает 0
```

<a id="sym-1086128"></a>

## ISceneOutlinerMode::SupportsKeyboardFocus

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 119 · function

```
bool ISceneOutlinerMode::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-1086129"></a>

## ISceneOutlinerMode::GetStatusText

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 121 · function

```
FText ISceneOutlinerMode::GetStatusText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает FText()
```

<a id="sym-1086130"></a>

## ISceneOutlinerMode::GetStatusTextColor

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 123 · function

```
FSlateColor ISceneOutlinerMode::GetStatusTextColor() const
```

Возвращает результат FSlateColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает FSlateColor()
```

<a id="sym-1086131"></a>

## ISceneOutlinerMode::ShouldShowFolders

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 125 · function

```
bool ISceneOutlinerMode::ShouldShowFolders() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 125–125

```
125 Возвращает false
```

<a id="sym-1086132"></a>

## ISceneOutlinerMode::SupportsCreateNewFolder

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 127 · function

```
bool ISceneOutlinerMode::SupportsCreateNewFolder() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-1086133"></a>

## ISceneOutlinerMode::IsInteractive

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 129 · function

```
bool ISceneOutlinerMode::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–129

```
129 Возвращает false
```

<a id="sym-1086134"></a>

## ISceneOutlinerMode::ShowStatusBar

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 131 · function

```
bool ISceneOutlinerMode::ShowStatusBar() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–131

```
131 Возвращает false
```

<a id="sym-1086135"></a>

## ISceneOutlinerMode::ShowViewButton

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 133 · function

```
bool ISceneOutlinerMode::ShowViewButton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–133

```
133 Возвращает false
```

<a id="sym-1086136"></a>

## ISceneOutlinerMode::ShowFilterOptions

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 135 · function

```
bool ISceneOutlinerMode::ShowFilterOptions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–135

```
135 Возвращает false
```

<a id="sym-1086137"></a>

## ISceneOutlinerMode::CanDelete

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 138 · function

```
bool ISceneOutlinerMode::CanDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-1086138"></a>

## ISceneOutlinerMode::CanRename

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 140 · function

```
bool ISceneOutlinerMode::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 140–140

```
140 Возвращает false
```

<a id="sym-1086139"></a>

## ISceneOutlinerMode::CanCut

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 142 · function

```
bool ISceneOutlinerMode::CanCut() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–142

```
142 Возвращает false
```

<a id="sym-1086140"></a>

## ISceneOutlinerMode::CanCopy

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 144 · function

```
bool ISceneOutlinerMode::CanCopy() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–144

```
144 Возвращает false
```

<a id="sym-1086141"></a>

## ISceneOutlinerMode::CanPaste

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 146 · function

```
bool ISceneOutlinerMode::CanPaste() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–146

```
146 Возвращает false
```

<a id="sym-1086142"></a>

## ISceneOutlinerMode::CanSupportDragAndDrop

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 149 · function

```
bool ISceneOutlinerMode::CanSupportDragAndDrop() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–149

```
149 Возвращает false
```

<a id="sym-1086143"></a>

## ISceneOutlinerMode::HasErrors

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 152 · function

```
bool ISceneOutlinerMode::HasErrors() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–152

```
152 Возвращает false
```

<a id="sym-1086144"></a>

## ISceneOutlinerMode::GetErrorsText

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 155 · function

```
FText ISceneOutlinerMode::GetErrorsText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает FText()
```

<a id="sym-1086145"></a>

## ISceneOutlinerMode::RepairErrors

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 158 · function

```
void ISceneOutlinerMode::RepairErrors() const
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1086146"></a>

## ISceneOutlinerMode::BindCommands

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 161 · function

```
void ISceneOutlinerMode::BindCommands(const TSharedRef<FUICommandList> & OutCommandList)
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-1086147"></a>

## ISceneOutlinerMode::CreateNewFolder

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 167 · function

```
FFolder ISceneOutlinerMode::CreateNewFolder()
```

Возвращает результат FFolder::GetInvalidFolder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает FFolder::GetInvalidFolder()
```

<a id="sym-1086148"></a>

## ISceneOutlinerMode::GetFolder

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 169 · function

```
FFolder ISceneOutlinerMode::GetFolder(const FFolder & ParentPath,const FName & LeafName)
```

Возвращает результат FFolder::GetInvalidFolder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает FFolder::GetInvalidFolder()
```

<a id="sym-1086149"></a>

## ISceneOutlinerMode::CreateFolder

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 171 · function

```
bool ISceneOutlinerMode::CreateFolder(const FFolder & NewFolder)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 171–171

```
171 Возвращает false
```

<a id="sym-1086150"></a>

## ISceneOutlinerMode::ReparentItemToFolder

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 173 · function

```
bool ISceneOutlinerMode::ReparentItemToFolder(const FFolder & FolderPath,const FSceneOutlinerTreeItemPtr & Item)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–173

```
173 Возвращает false
```

<a id="sym-1086151"></a>

## ISceneOutlinerMode::SelectFoldersDescendants

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 175 · function

```
void ISceneOutlinerMode::SelectFoldersDescendants(const TArray<FFolderTreeItem * > & FolderItems,bool bSelectImmediateChildrenOnly)
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1086152"></a>

## ISceneOutlinerMode::HasCustomFolderDoubleClick

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 177 · function

```
bool ISceneOutlinerMode::HasCustomFolderDoubleClick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–177

```
177 Возвращает false
```

<a id="sym-1086153"></a>

## ISceneOutlinerMode::PinItems

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 180 · function

```
void ISceneOutlinerMode::PinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1086154"></a>

## ISceneOutlinerMode::UnpinItems

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 182 · function

```
void ISceneOutlinerMode::UnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1086155"></a>

## ISceneOutlinerMode::CanPinItems

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 184 · function

```
bool ISceneOutlinerMode::CanPinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 184–184

```
184 Возвращает false
```

<a id="sym-1086156"></a>

## ISceneOutlinerMode::CanUnpinItems

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 186 · function

```
bool ISceneOutlinerMode::CanUnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–186

```
186 Возвращает false
```

<a id="sym-1086157"></a>

## ISceneOutlinerMode::CompareItemWithClassName

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 189 · function

```
bool ISceneOutlinerMode::CompareItemWithClassName(SceneOutliner::FilterBarType InItem,const TSet<FTopLevelAssetPath> &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 189–189

```
189 Возвращает false
```

<a id="sym-1086158"></a>

## ISceneOutlinerMode::Tick

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 192 · function

```
void ISceneOutlinerMode::Tick()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1086159"></a>

## ISceneOutlinerMode::GetHierarchy

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 196 · function

```
ISceneOutlinerHierarchy * ISceneOutlinerMode::GetHierarchy()
```

Возвращает результат Hierarchy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает Hierarchy.Get()
```

<a id="sym-1086160"></a>

## ISceneOutlinerMode::GetFilterInfos

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 197 · function

```
TMap<FName,FSceneOutlinerFilterInfo> & ISceneOutlinerMode::GetFilterInfos()
```

Границы Ctags · строки 197–197

```
197 Возвращает FilterInfoMap
```

<a id="sym-1086161"></a>

## ISceneOutlinerMode::CreateHierarchy

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 199 · prototype

```
TUniquePtr<ISceneOutlinerHierarchy> ISceneOutlinerMode::CreateHierarchy()
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086162"></a>

## ISceneOutlinerMode::ISceneOutlinerMode

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 206 · prototype

```
ISceneOutlinerMode::ISceneOutlinerMode()
```

Явное объявление · строки 206–206

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1086163"></a>

## ISceneOutlinerMode::ISceneOutlinerMode

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 207 · prototype

```
ISceneOutlinerMode::ISceneOutlinerMode(const ISceneOutliner &)
```

Явное объявление · строки 207–207

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1086164"></a>

## ISceneOutlinerMode::operator =

Source/Editor/SceneOutliner/Public/ISceneOutlinerMode.h, строка 208 · prototype

```
ISceneOutlinerMode & ISceneOutlinerMode::operator =(const ISceneOutliner &)
```

Явное объявление · строки 208–208

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1086165"></a>

## ISceneOutlinerTreeItem::FlagsType::FlagsType

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 37 · function

```
ISceneOutlinerTreeItem::FlagsType::FlagsType()
```

AST · строки 37–37

```
37 Инициализирует — : bIsExpanded(1), bIsFilteredOut(0), bInteractive(1), bChildrenRequireSort(1)
37 Пустое тело функции.
```

<a id="sym-1086166"></a>

## ISceneOutlinerTreeItem::DECLARE_DELEGATE

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 49 · prototype

```
ISceneOutlinerTreeItem::DECLARE_DELEGATE(FOnRenameRequest)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequest). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1086167"></a>

## ISceneOutlinerTreeItem::ISceneOutlinerTreeItem

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 57 · function

```
ISceneOutlinerTreeItem::ISceneOutlinerTreeItem(FSceneOutlinerTreeItemType InType)
```

AST · строки 57–57

```
57 Инициализирует — : Parent(nullptr), TreeType(InType)
57 Пустое тело функции.
```

<a id="sym-1086168"></a>

## ISceneOutlinerTreeItem::~ISceneOutlinerTreeItem

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 58 · prototype

```
ISceneOutlinerTreeItem::~ISceneOutlinerTreeItem()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1086169"></a>

## ISceneOutlinerTreeItem::GetParent

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 74 · function

```
FSceneOutlinerTreeItemPtr ISceneOutlinerTreeItem::GetParent() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает Parent.Pin()
```

<a id="sym-1086170"></a>

## ISceneOutlinerTreeItem::AddChild

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 80 · function

```
void ISceneOutlinerTreeItem::AddChild(FSceneOutlinerTreeItemRef Child)
```

AST · строки 80–85

```
82 Вызывает check(!Children.Contains(Child))
83 Записывает в Child->Parent значение AsShared()
84 Вызывает Children.Add(MoveTemp(Child))
```

<a id="sym-1086171"></a>

## ISceneOutlinerTreeItem::RemoveChild

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 88 · function

```
void ISceneOutlinerTreeItem::RemoveChild(const FSceneOutlinerTreeItemRef & Child)
```

AST · строки 88–94

```
90 Если (Children.Remove(Child))
92   Записывает в Child->Parent значение nullptr
```

<a id="sym-1086172"></a>

## ISceneOutlinerTreeItem::GetChildren

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 97 · function

```
const TSet<TWeakPtr<ISceneOutlinerTreeItem>> & ISceneOutlinerTreeItem::GetChildren() const
```

Границы Ctags · строки 97–100

```
99 Возвращает Children
```

<a id="sym-1086173"></a>

## ISceneOutlinerTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 102 · prototype

```
ISceneOutlinerTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilterPredicate,const ISceneOutlinerTreeItem & Item)
```

Явное объявление · строки 102–102

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const ISceneOutlinerTreeItem & Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1086174"></a>

## ISceneOutlinerTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 103 · prototype

```
ISceneOutlinerTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FInteractivePredicate,const ISceneOutlinerTreeItem & Item)
```

Явное объявление · строки 103–103

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const ISceneOutlinerTreeItem & Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1086175"></a>

## ISceneOutlinerTreeItem::Filter

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 105 · function

```
bool ISceneOutlinerTreeItem::Filter(FFilterPredicate Pred) const
```

Возвращает результат Pred.Execute с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает Pred.Execute(*this)
```

<a id="sym-1086176"></a>

## ISceneOutlinerTreeItem::GetInteractiveState

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 110 · function

```
bool ISceneOutlinerTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

Возвращает результат Pred.Execute с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Pred.Execute(*this)
```

<a id="sym-1086177"></a>

## ISceneOutlinerTreeItem::CastTo

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 117 · function

```
T * ISceneOutlinerTreeItem::CastTo()
```

AST · строки 117–120

```
119 Возвращает TreeType.IsA(T::Type) ? StaticCast<T*>(this) : nullptr
```

<a id="sym-1086178"></a>

## ISceneOutlinerTreeItem::CastTo

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 123 · function

```
const T * ISceneOutlinerTreeItem::CastTo() const
```

AST · строки 123–126

```
125 Возвращает TreeType.IsA(T::Type) ? StaticCast<const T*>(this) : nullptr
```

<a id="sym-1086179"></a>

## ISceneOutlinerTreeItem::IsA

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 129 · function

```
bool ISceneOutlinerTreeItem::IsA() const
```

Возвращает результат TreeType.IsA с аргументами T::Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает TreeType.IsA(T::Type)
```

<a id="sym-1086180"></a>

## ISceneOutlinerTreeItem::IsA

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 134 · function

```
bool ISceneOutlinerTreeItem::IsA(const FSceneOutlinerTreeItemType & InType) const
```

Возвращает результат TreeType.IsA с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает TreeType.IsA(InType)
```

<a id="sym-1086181"></a>

## ISceneOutlinerTreeItem::GetType

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 139 · function

```
const FSceneOutlinerTreeItemType & ISceneOutlinerTreeItem::GetType() const
```

Границы Ctags · строки 139–139

```
139 Возвращает TreeType
```

<a id="sym-1086182"></a>

## ISceneOutlinerTreeItem::IsValid

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 142 · prototype

```
bool ISceneOutlinerTreeItem::IsValid() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086183"></a>

## ISceneOutlinerTreeItem::GetID

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 147 · prototype

```
FSceneOutlinerTreeItemID ISceneOutlinerTreeItem::GetID() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086184"></a>

## ISceneOutlinerTreeItem::GetRootObject

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 150 · function

```
FFolder::FRootObject ISceneOutlinerTreeItem::GetRootObject() const
```

Возвращает результат FFolder::GetInvalidRootObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает FFolder::GetInvalidRootObject()
```

<a id="sym-1086185"></a>

## ISceneOutlinerTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 153 · prototype

```
FString ISceneOutlinerTreeItem::GetDisplayString() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086186"></a>

## ISceneOutlinerTreeItem::CanInteract

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 156 · prototype

```
bool ISceneOutlinerTreeItem::CanInteract() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1086187"></a>

## ISceneOutlinerTreeItem::OnExpansionChanged

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 159 · function

```
void ISceneOutlinerTreeItem::OnExpansionChanged()
```

Границы Ctags · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1086188"></a>

## ISceneOutlinerTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 162 · function

```
TSharedRef<SWidget> ISceneOutlinerTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

AST · строки 162–162

```
162 Возвращает SNullWidget::NullWidget
```

<a id="sym-1086189"></a>

## ISceneOutlinerTreeItem::GenerateContextMenu

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 165 · function

```
void ISceneOutlinerTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1086190"></a>

## ISceneOutlinerTreeItem::OnVisibilityChanged

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 168 · function

```
void ISceneOutlinerTreeItem::OnVisibilityChanged(const bool bNewVisibility)
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1086191"></a>

## ISceneOutlinerTreeItem::ShouldShowVisibilityState

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 171 · function

```
bool ISceneOutlinerTreeItem::ShouldShowVisibilityState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–171

```
171 Возвращает true
```

<a id="sym-1086192"></a>

## ISceneOutlinerTreeItem::HasVisibilityInfo

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 174 · function

```
bool ISceneOutlinerTreeItem::HasVisibilityInfo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 174–174

```
174 Возвращает false
```

<a id="sym-1086193"></a>

## ISceneOutlinerTreeItem::GetVisibility

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 177 · function

```
bool ISceneOutlinerTreeItem::GetVisibility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–177

```
177 Возвращает false
```

<a id="sym-1086194"></a>

## ISceneOutlinerTreeItem::ShouldShowPinnedState

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 180 · function

```
bool ISceneOutlinerTreeItem::ShouldShowPinnedState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 180–180

```
180 Возвращает false
```

<a id="sym-1086195"></a>

## ISceneOutlinerTreeItem::HasPinnedStateInfo

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 183 · function

```
bool ISceneOutlinerTreeItem::HasPinnedStateInfo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 183–183

```
183 Возвращает false
```

<a id="sym-1086196"></a>

## ISceneOutlinerTreeItem::GetPinnedState

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 186 · function

```
bool ISceneOutlinerTreeItem::GetPinnedState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–186

```
186 Возвращает false
```

<a id="sym-1086197"></a>

## ISceneOutlinerTreeItem::OnLabelChanged

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 189 · function

```
void ISceneOutlinerTreeItem::OnLabelChanged()
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-1086198"></a>

## ISceneOutlinerTreeItem::ShouldRemoveOnceLastChildRemoved

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 192 · function

```
bool ISceneOutlinerTreeItem::ShouldRemoveOnceLastChildRemoved() const
```

AST · строки 192–192

```
192 Вызывает check(GetChildren().IsEmpty())
192 Возвращает Flags.bIsFilteredOut
```

<a id="sym-1086199"></a>

## ISceneOutlinerTreeItem::GetPackageName

Source/Editor/SceneOutliner/Public/ISceneOutlinerTreeItem.h, строка 195 · function

```
FString ISceneOutlinerTreeItem::GetPackageName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает FString()
```

<a id="sym-1086200"></a>

## FLevelTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/LevelTreeItem.h, строка 18 · prototype

```
FLevelTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilterPredicate,const ULevel *)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const ULevel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1086201"></a>

## FLevelTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/LevelTreeItem.h, строка 19 · prototype

```
FLevelTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FInteractivePredicate,const ULevel *)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const ULevel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1086202"></a>

## FLevelTreeItem::Filter

Source/Editor/SceneOutliner/Public/LevelTreeItem.h, строка 21 · function

```
bool FLevelTreeItem::Filter(FFilterPredicate Pred) const
```

AST · строки 21–24

```
23 Возвращает Pred.Execute(Level.Get())
```

<a id="sym-1086203"></a>

## FLevelTreeItem::GetInteractiveState

Source/Editor/SceneOutliner/Public/LevelTreeItem.h, строка 26 · function

```
bool FLevelTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

AST · строки 26–29

```
28 Возвращает Pred.Execute(Level.Get())
```

<a id="sym-1086204"></a>

## FLevelTreeItem::FLevelTreeItem

Source/Editor/SceneOutliner/Public/LevelTreeItem.h, строка 38 · prototype

```
UE_API FLevelTreeItem::FLevelTreeItem(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085166)

Комментарий исходника

```
Construct this item from a level
```

<a id="sym-1086205"></a>

## FLevelTreeItem::IsValid

Source/Editor/SceneOutliner/Public/LevelTreeItem.h, строка 41 · function

```
bool FLevelTreeItem::IsValid() const
```

Возвращает результат Level.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает Level.IsValid()
```

<a id="sym-1086206"></a>

## FLevelTreeItem::GetID

Source/Editor/SceneOutliner/Public/LevelTreeItem.h, строка 42 · function

```
FSceneOutlinerTreeItemID FLevelTreeItem::GetID() const
```

AST · строки 42–42

```
42 Возвращает ID
```

<a id="sym-1086207"></a>

## FLevelTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Public/LevelTreeItem.h, строка 43 · prototype

```
UE_API FString FLevelTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085167)

<a id="sym-1086208"></a>

## FLevelTreeItem::CanInteract

Source/Editor/SceneOutliner/Public/LevelTreeItem.h, строка 44 · prototype

```
UE_API bool FLevelTreeItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085169)

<a id="sym-1086209"></a>

## FLevelTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Public/LevelTreeItem.h, строка 45 · prototype

```
UE_API TSharedRef<SWidget> FLevelTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085168)

<a id="sym-1086210"></a>

## FLevelTreeItem::GenerateContextMenu

Source/Editor/SceneOutliner/Public/LevelTreeItem.h, строка 46 · prototype

```
UE_API void FLevelTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085170)

<a id="sym-1086211"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 16 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-1086212"></a>

## SSceneOutlinerTreeView::Construct

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 24 · prototype

```
void SSceneOutlinerTreeView::Construct(const FArguments & InArgs,TSharedRef<SSceneOutliner> Owner)
```

Комментарий исходника

```
Construct this widget
```

<a id="sym-1086213"></a>

## SSceneOutlinerTreeView::FlashHighlightOnItem

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 26 · prototype

```
void SSceneOutlinerTreeView::FlashHighlightOnItem(FSceneOutlinerTreeItemPtr FlashHighlightOnItem)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085177)

<a id="sym-1086214"></a>

## SSceneOutlinerTreeView::GetOutlinerPtr

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 28 · function

```
const TWeakPtr<SSceneOutliner> & SSceneOutlinerTreeView::GetOutlinerPtr()
```

Границы Ctags · строки 28–28

```
28 Возвращает SceneOutlinerWeak
```

<a id="sym-1086215"></a>

## SSceneOutlinerTreeView::OnDragOver

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 31 · prototype

```
FReply SSceneOutlinerTreeView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085178)

<a id="sym-1086216"></a>

## SSceneOutlinerTreeView::OnDragLeave

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 33 · prototype

```
void SSceneOutlinerTreeView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085179)

<a id="sym-1086217"></a>

## SSceneOutlinerTreeView::OnDrop

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 35 · prototype

```
FReply SSceneOutlinerTreeView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085180)

<a id="sym-1086218"></a>

## SSceneOutlinerTreeView::Private_UpdateParentHighlights

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 38 · prototype

```
void SSceneOutlinerTreeView::Private_UpdateParentHighlights()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085181)

<a id="sym-1086219"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 47 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1086220"></a>

## SSceneOutlinerTreeRow::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 57 · function

```
SSceneOutlinerTreeRow::SLATE_BEGIN_ARGS(SSceneOutlinerTreeRow)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1086221"></a>

## SSceneOutlinerTreeRow::SLATE_ARGUMENT

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 60 · prototype

```
SSceneOutlinerTreeRow::SLATE_ARGUMENT(FSceneOutlinerTreeItemPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The list item for this row
```

<a id="sym-1086222"></a>

## SSceneOutlinerTreeRow::GenerateWidgetForColumn

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 69 · prototype

```
TSharedRef<SWidget> SSceneOutlinerTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085189)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-1086223"></a>

## SSceneOutlinerTreeRow::FlashHighlight

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 71 · prototype

```
void SSceneOutlinerTreeRow::FlashHighlight()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085191)

<a id="sym-1086224"></a>

## SSceneOutlinerTreeRow::ComputeVolatility

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 74 · prototype

```
bool SSceneOutlinerTreeRow::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085192)

<a id="sym-1086225"></a>

## SSceneOutlinerTreeRow::OnMouseButtonDown

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 76 · prototype

```
FReply SSceneOutlinerTreeRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085186)

<a id="sym-1086226"></a>

## SSceneOutlinerTreeRow::OnMouseButtonUp

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 77 · prototype

```
FReply SSceneOutlinerTreeRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085187)

<a id="sym-1086227"></a>

## SSceneOutlinerTreeRow::OnMouseButtonDoubleClick

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 78 · prototype

```
FReply SSceneOutlinerTreeRow::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085188)

<a id="sym-1086228"></a>

## SSceneOutlinerTreeRow::OnDragEnter

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 80 · prototype

```
void SSceneOutlinerTreeRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085183)

<a id="sym-1086229"></a>

## SSceneOutlinerTreeRow::OnDragLeave

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 82 · prototype

```
void SSceneOutlinerTreeRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085184)

<a id="sym-1086230"></a>

## SSceneOutlinerTreeRow::OnDragOver

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 84 · prototype

```
FReply SSceneOutlinerTreeRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085185)

<a id="sym-1086231"></a>

## SSceneOutlinerTreeRow::OnDrop

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 86 · prototype

```
FReply SSceneOutlinerTreeRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085182)

<a id="sym-1086232"></a>

## SSceneOutlinerTreeRow::IsRowEnabled

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 88 · prototype

```
bool SSceneOutlinerTreeRow::IsRowEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1086233"></a>

## SSceneOutlinerTreeRow::Tick

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 100 · prototype

```
void SSceneOutlinerTreeRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085193)

<a id="sym-1086234"></a>

## SSceneOutlinerTreeRow::OnPaint

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 102 · prototype

```
int32 SSceneOutlinerTreeRow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085194)

<a id="sym-1086235"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 136 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–136

```
136 Возвращает true
```

<a id="sym-1086236"></a>

## SSceneOutlinerPinnedTreeRow::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 146 · function

```
SSceneOutlinerPinnedTreeRow::SLATE_BEGIN_ARGS(SSceneOutlinerPinnedTreeRow)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1086237"></a>

## SSceneOutlinerPinnedTreeRow::SLATE_ARGUMENT

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 149 · prototype

```
SSceneOutlinerPinnedTreeRow::SLATE_ARGUMENT(FSceneOutlinerTreeItemPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The list item for this row
```

<a id="sym-1086238"></a>

## SSceneOutlinerPinnedTreeRow::GenerateWidgetForColumn

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 158 · prototype

```
TSharedRef<SWidget> SSceneOutlinerPinnedTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085196)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-1086239"></a>

## SSceneOutlinerPinnedTreeRow::ConstructChildren

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 162 · function

```
void SSceneOutlinerPinnedTreeRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 162–172

```
164 Записывает в STableRow<FSceneOutlinerTreeItemPtr>::Content значение InContent
167 Операция — this->ChildSlot .Padding(InPadding) [ InContent ]
```

<a id="sym-1086240"></a>

## SSceneOutlinerPinnedTreeRow::OnDragEnter

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 174 · prototype

```
void SSceneOutlinerPinnedTreeRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085198)

<a id="sym-1086241"></a>

## SSceneOutlinerPinnedTreeRow::OnDragLeave

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 175 · prototype

```
void SSceneOutlinerPinnedTreeRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085199)

<a id="sym-1086242"></a>

## SSceneOutlinerPinnedTreeRow::OnDragOver

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 176 · prototype

```
FReply SSceneOutlinerPinnedTreeRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085200)

<a id="sym-1086243"></a>

## SSceneOutlinerPinnedTreeRow::OnDrop

Source/Editor/SceneOutliner/Public/SOutlinerTreeView.h, строка 177 · prototype

```
FReply SSceneOutlinerPinnedTreeRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085197)

<a id="sym-1086244"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 50 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSceneOutliner,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1086245"></a>

## SceneOutliner::DECLARE_EVENT_OneParam

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 58 · prototype

```
SceneOutliner::DECLARE_EVENT_OneParam(SSceneOutliner,FTreeItemPtrEvent,FSceneOutlinerTreeItemPtr)
```

Явное объявление · строки 58–58

```
Объявляет событие. Аргументы объявления — (SSceneOutliner,FTreeItemPtrEvent,FSceneOutlinerTreeItemPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1086246"></a>

## SceneOutliner::DECLARE_EVENT_TwoParams

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 60 · prototype

```
SceneOutliner::DECLARE_EVENT_TwoParams(SSceneOutliner,FOnItemSelectionChanged,FSceneOutlinerTreeItemPtr,ESelectInfo::Type)
```

Явное объявление · строки 60–60

```
Объявляет событие. Аргументы объявления — (SSceneOutliner,FOnItemSelectionChanged,FSceneOutlinerTreeItemPtr,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1086247"></a>

## SceneOutliner::FPendingTreeOperation::FPendingTreeOperation

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 68 · function

```
SceneOutliner::FPendingTreeOperation::FPendingTreeOperation(EType InType,TSharedRef<ISceneOutlinerTreeItem> InItem)
```

AST · строки 68–68

```
68 Инициализирует — : Type(InType), Item(InItem)
68 Пустое тело функции.
```

<a id="sym-1086248"></a>

## FSceneOutlinerItemSelection::FSceneOutlinerItemSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 108 · function

```
FSceneOutlinerItemSelection::FSceneOutlinerItemSelection()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1086249"></a>

## FSceneOutlinerItemSelection::FSceneOutlinerItemSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 110 · function

```
FSceneOutlinerItemSelection::FSceneOutlinerItemSelection(const TArray<FSceneOutlinerTreeItemPtr> & InSelectedItems)
```

AST · строки 110–111

```
111 Инициализирует — : SelectedItems(InSelectedItems)
111 Пустое тело функции.
```

<a id="sym-1086250"></a>

## FSceneOutlinerItemSelection::FSceneOutlinerItemSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 113 · function

```
FSceneOutlinerItemSelection::FSceneOutlinerItemSelection(SSceneOutlinerTreeView & Tree)
```

AST · строки 113–114

```
114 Инициализирует — : FSceneOutlinerItemSelection(Tree.GetSelectedItems())
114 Пустое тело функции.
```

<a id="sym-1086251"></a>

## FSceneOutlinerItemSelection::Has

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 118 · function

```
bool FSceneOutlinerItemSelection::Has() const
```

AST · строки 118–131

```
120 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : SelectedItems)
122   Если (const auto ItemPtr = Item.Pin())
124     Если (ItemPtr->IsA<TreeType>())
126       Возвращает true
130 Возвращает false
```

<a id="sym-1086252"></a>

## FSceneOutlinerItemSelection::Num

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 134 · function

```
uint32 FSceneOutlinerItemSelection::Num() const
```

Возвращает результат SelectedItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает SelectedItems.Num()
```

<a id="sym-1086253"></a>

## FSceneOutlinerItemSelection::Num

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 141 · function

```
uint32 FSceneOutlinerItemSelection::Num() const
```

AST · строки 141–155

```
143 Объявляет — uint32 Result = 0;
144 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : SelectedItems)
146   Если (const auto ItemPtr = Item.Pin())
148     Если ((ItemPtr->IsA<TreeTypes>() || ...))
150       Операция — ++Result
154 Возвращает Result
```

<a id="sym-1086254"></a>

## FSceneOutlinerItemSelection::Add

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 158 · function

```
void FSceneOutlinerItemSelection::Add(FSceneOutlinerTreeItemPtr NewItem)
```

Передаёт управление SelectedItems.Add с аргументами NewItem. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает SelectedItems.Add(NewItem)
```

<a id="sym-1086255"></a>

## FSceneOutlinerItemSelection::Get

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 165 · function

```
void FSceneOutlinerItemSelection::Get(TArray<TreeType * > & OutArray) const
```

AST · строки 165–177

```
167 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : SelectedItems)
169   Если (const auto ItemPtr = Item.Pin())
171     Если (TreeType* CastedItem = ItemPtr->CastTo<TreeType>())
173       Вызывает OutArray.Add(CastedItem)
```

<a id="sym-1086256"></a>

## FSceneOutlinerItemSelection::Get

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 179 · function

```
void FSceneOutlinerItemSelection::Get(TArray<FSceneOutlinerTreeItemPtr> & OutArray) const
```

AST · строки 179–188

```
181 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : SelectedItems)
183   Если (const auto ItemPtr = Item.Pin())
185     Вызывает OutArray.Add(ItemPtr)
```

<a id="sym-1086257"></a>

## FSceneOutlinerItemSelection::ForEachItem

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 192 · function

```
void FSceneOutlinerItemSelection::ForEachItem(TFunctionRef<void (TreeType &)> Func) const
```

AST · строки 192–204

```
194 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : SelectedItems)
196   Если (const auto ItemPtr = Item.Pin())
198     Если (TreeType* CastedItem = ItemPtr->CastTo<TreeType>())
200       Вызывает Func(*CastedItem)
```

<a id="sym-1086258"></a>

## FSceneOutlinerItemSelection::ForEachItem

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 207 · function

```
void FSceneOutlinerItemSelection::ForEachItem(TFunctionRef<void (FSceneOutlinerTreeItemPtr &)> Func) const
```

AST · строки 207–216

```
209 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : SelectedItems)
211   Если (auto ItemPtr = Item.Pin())
213     Вызывает Func(ItemPtr)
```

<a id="sym-1086259"></a>

## FSceneOutlinerItemSelection::GetData

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 220 · function

```
TArray<DataType> FSceneOutlinerItemSelection::GetData(TFunctionRef<bool (const TWeakPtr<ISceneOutlinerTreeItem> &,DataType &)> Selector) const
```

AST · строки 220–232

```
222 Объявляет — TArray<DataType> Result;
223 Перебор — for (TWeakPtr<ISceneOutlinerTreeItem>& Item : SelectedItems)
225   Объявляет — DataType Data;
226   Если (Selector(Item, Data))
228     Вызывает Result.Add(Data)
231 Возвращает Result
```

<a id="sym-1086260"></a>

## SSceneOutliner::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 243 · function

```
SSceneOutliner::SLATE_BEGIN_ARGS(SSceneOutliner)
```

AST · строки 243–244

```
244 Пустое тело функции.
```

<a id="sym-1086261"></a>

## SSceneOutliner::SLATE_END_ARGS

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 245 · prototype

```
SSceneOutliner::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1086262"></a>

## SSceneOutliner::SSceneOutliner

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 256 · function

```
SSceneOutliner::SSceneOutliner()
```

AST · строки 256–260

```
257 Инициализирует — : SharedData(MakeShareable(new FSharedSceneOutlinerData)) , Filters(MakeShareable(new FSceneOutlinerFilters)) , InteractiveFilters(MakeShareable(new FSceneOutlinerFilters))
260 Пустое тело функции.
```

<a id="sym-1086263"></a>

## SSceneOutliner::~SSceneOutliner

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 263 · prototype

```
UE_API SSceneOutliner::~SSceneOutliner()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085214)

Комментарий исходника

```
SSceneOutliner destructor
```

<a id="sym-1086264"></a>

## SSceneOutliner::Tick

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 266 · prototype

```
UE_API void SSceneOutliner::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085334)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1086265"></a>

## SSceneOutliner::SupportsKeyboardFocus

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 267 · prototype

```
UE_API bool SSceneOutliner::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085332)

<a id="sym-1086266"></a>

## SSceneOutliner::OnKeyDown

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 268 · prototype

```
UE_API FReply SSceneOutliner::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085333)

<a id="sym-1086267"></a>

## SSceneOutliner::Refresh

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 271 · prototype

```
UE_API void SSceneOutliner::Refresh()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085219)

Комментарий исходника

```
Sends a requests to the Scene Outliner to refresh itself the next chance it gets
```

<a id="sym-1086268"></a>

## SSceneOutliner::RefreshSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 273 · prototype

```
UE_API void SSceneOutliner::RefreshSelection()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085222)

<a id="sym-1086269"></a>

## SSceneOutliner::PostUndo

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 276 · prototype

```
UE_API void SSceneOutliner::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085313)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1086270"></a>

## SSceneOutliner::PostRedo

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 277 · function

```
void SSceneOutliner::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 277–277

```
277 Вызывает PostUndo(bSuccess)
```

<a id="sym-1086271"></a>

## SSceneOutliner::GetSharedData

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 281 · function

```
const FSharedSceneOutlinerData & SSceneOutliner::GetSharedData() const
```

Границы Ctags · строки 281–284

```
283 Возвращает *SharedData
```

<a id="sym-1086272"></a>

## SSceneOutliner::GetTree

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 287 · function

```
const STreeView<FSceneOutlinerTreeItemPtr> & SSceneOutliner::GetTree() const
```

Границы Ctags · строки 287–290

```
289 Возвращает *OutlinerTreeView
```

<a id="sym-1086273"></a>

## SSceneOutliner::GetTreeView

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 292 · function

```
const TSharedPtr<SSceneOutlinerTreeView> & SSceneOutliner::GetTreeView() const
```

Границы Ctags · строки 292–295

```
294 Возвращает OutlinerTreeView
```

<a id="sym-1086274"></a>

## SSceneOutliner::GetFilterHighlightText

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 298 · prototype

```
UE_API TAttribute<FText> SSceneOutliner::GetFilterHighlightText() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085326)

Комментарий исходника

```
@return Returns a string to use for highlighting results in the outliner list
```

<a id="sym-1086275"></a>

## SSceneOutliner::OnTextFilterChanged

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 301 · prototype

```
UE_API SceneOutliner::TreeItemTextFilter::FChangedEvent & SSceneOutliner::OnTextFilterChanged() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085328)

Комментарий исходника

```
@return Returns an Event to use for highlighting changes in the outliner list
```

<a id="sym-1086276"></a>

## SSceneOutliner::SetKeyboardFocus

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 304 · prototype

```
UE_API void SSceneOutliner::SetKeyboardFocus()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085329)

Комментарий исходника

```
Set the keyboard focus to the outliner
```

<a id="sym-1086277"></a>

## SSceneOutliner::GetCachedIconForClass

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 307 · prototype

```
UE_API const FSlateBrush * SSceneOutliner::GetCachedIconForClass(FName InClassName) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085330)

Комментарий исходника

```
Gets the cached icon for this class name
```

<a id="sym-1086278"></a>

## SSceneOutliner::CacheIconForClass

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 310 · prototype

```
UE_API void SSceneOutliner::CacheIconForClass(FName InClassName,const FSlateBrush * InSlateBrush)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085331)

Комментарий исходника

```
Sets the cached icon for this class name
```

<a id="sym-1086279"></a>

## SSceneOutliner::CanExecuteRenameRequest

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 313 · prototype

```
UE_API bool SSceneOutliner::CanExecuteRenameRequest(const ISceneOutlinerTreeItem & ItemPtr) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085248)

Комментарий исходника

```
Should the scene outliner accept a request to rename a object
```

<a id="sym-1086280"></a>

## SSceneOutliner::AddFilter

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 320 · prototype

```
UE_API int32 SSceneOutliner::AddFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085249)

Комментарий исходника

```
Add a filter to the scene outliner
@param Filter The filter to apply to the scene outliner
@return The index of the filter.
```

<a id="sym-1086281"></a>

## SSceneOutliner::AddFilterToFilterBar

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 326 · prototype

```
UE_API void SSceneOutliner::AddFilterToFilterBar(const TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> & InFilter)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085250)

Комментарий исходника

```
Add a filter to the scene outliner's filter bar
@param Filter The filter to add
```

<a id="sym-1086282"></a>

## SSceneOutliner::DisableAllFilterBarFilters

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 332 · prototype

```
UE_API void SSceneOutliner::DisableAllFilterBarFilters(bool bRemove)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085251)

Комментарий исходника

```
Disable all filters currently active in the filter bar
@param bRemove if true, the filter will also be unpinned and removed from the filter bar
```

<a id="sym-1086283"></a>

## SSceneOutliner::RemoveFilter

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 340 · prototype

```
UE_API bool SSceneOutliner::RemoveFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085252)

Комментарий исходника

```
Remove a filter from the scene outliner
@param Filter The Filter to remove
@return True if the filter was removed.
```

<a id="sym-1086284"></a>

## SSceneOutliner::AddInteractiveFilter

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 347 · prototype

```
UE_API int32 SSceneOutliner::AddInteractiveFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085253)

Комментарий исходника

```
Add an interactive filter to the scene outliner
@param Filter The filter used to determine if scene outliner items are interactive.
@return The index of the filter.
```

<a id="sym-1086285"></a>

## SSceneOutliner::RemoveInteractiveFilter

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 354 · prototype

```
UE_API bool SSceneOutliner::RemoveInteractiveFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085254)

Комментарий исходника

```
Remove an interactive  filter from the scene outliner
@param Filter The Filter to remove
@return True if the filter was removed.
```

<a id="sym-1086286"></a>

## SSceneOutliner::GetFilterAtIndex

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 361 · prototype

```
UE_API TSharedPtr<FSceneOutlinerFilter> SSceneOutliner::GetFilterAtIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085255)

Комментарий исходника

```
Retrieve the filter at the specified index
@param Index The index of the filter to retrive
@return A valid poiter to a filter if the index was valid
```

<a id="sym-1086287"></a>

## SSceneOutliner::GetFilterCount

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 364 · prototype

```
UE_API int32 SSceneOutliner::GetFilterCount() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085256)

Комментарий исходника

```
Get number of filters applied to the scene outliner
```

<a id="sym-1086288"></a>

## SSceneOutliner::AddColumn

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 372 · prototype

```
UE_API void SSceneOutliner::AddColumn(FName ColumnId,const FSceneOutlinerColumnInfo & ColumnInfo)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085257)

Комментарий исходника

```
Add or replace a column of the scene outliner
Note: The column id must match the id of the column returned by the factory
@param ColumnId The id of the column to add
@param ColumnInfo The struct that contains the information on how to present and retrieve the column
```

<a id="sym-1086289"></a>

## SSceneOutliner::RemoveColumn

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 378 · prototype

```
UE_API void SSceneOutliner::RemoveColumn(FName ColumnId)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085258)

Комментарий исходника

```
Remove a column of the scene outliner
@param ColumnId The name of the column to remove
```

<a id="sym-1086290"></a>

## SSceneOutliner::SetColumnVisibility

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 380 · prototype

```
UE_API void SSceneOutliner::SetColumnVisibility(FName ColumnId,bool bIsVisible)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085259)

<a id="sym-1086291"></a>

## SSceneOutliner::GetColumnIds

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 383 · prototype

```
UE_API TArray<FName> SSceneOutliner::GetColumnIds() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085260)

Комментарий исходника

```
Return the name/Id of the columns of the scene outliner
```

<a id="sym-1086292"></a>

## SSceneOutliner::GetColumnSortMode

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 386 · prototype

```
UE_API EColumnSortMode::Type SSceneOutliner::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085335)

Комментарий исходника

```
@return Returns the current sort mode of the specified column
```

<a id="sym-1086293"></a>

## SSceneOutliner::RequestSort

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 389 · prototype

```
UE_API void SSceneOutliner::RequestSort()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085337)

Комментарий исходника

```
Request that the tree be sorted at a convenient time
```

<a id="sym-1086294"></a>

## SSceneOutliner::Delete_CanExecute

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 392 · prototype

```
UE_API bool SSceneOutliner::Delete_CanExecute()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085241)

Комментарий исходника

```
Returns true if edit delete can be executed
```

<a id="sym-1086295"></a>

## SSceneOutliner::Rename_CanExecute

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 395 · prototype

```
UE_API bool SSceneOutliner::Rename_CanExecute()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085242)

Комментарий исходника

```
Returns true if edit rename can be executed
```

<a id="sym-1086296"></a>

## SSceneOutliner::Rename_Execute

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 398 · prototype

```
UE_API void SSceneOutliner::Rename_Execute()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085243)

Комментарий исходника

```
Executes rename.
```

<a id="sym-1086297"></a>

## SSceneOutliner::Cut_CanExecute

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 401 · prototype

```
UE_API bool SSceneOutliner::Cut_CanExecute()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085244)

Комментарий исходника

```
Returns true if edit cut can be executed
```

<a id="sym-1086298"></a>

## SSceneOutliner::Copy_CanExecute

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 404 · prototype

```
UE_API bool SSceneOutliner::Copy_CanExecute()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085245)

Комментарий исходника

```
Returns true if edit copy can be executed
```

<a id="sym-1086299"></a>

## SSceneOutliner::Paste_CanExecute

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 407 · prototype

```
UE_API bool SSceneOutliner::Paste_CanExecute()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085246)

Комментарий исходника

```
Returns true if edit paste can be executed
```

<a id="sym-1086300"></a>

## SSceneOutliner::CanSupportDragAndDrop

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 410 · prototype

```
UE_API bool SSceneOutliner::CanSupportDragAndDrop() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085247)

Комментарий исходника

```
Can the scene outliner rows generated on drag event
```

<a id="sym-1086301"></a>

## SSceneOutliner::FullRefresh

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 413 · prototype

```
UE_API void SSceneOutliner::FullRefresh()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085221)

Комментарий исходника

```
Tells the scene outliner that it should do a full refresh, which will clear the entire tree and rebuild it from scratch.
```

<a id="sym-1086302"></a>

## SSceneOutliner::CustomAddToToolbar

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 416 · prototype

```
UE_API void SSceneOutliner::CustomAddToToolbar(TSharedPtr<class SHorizontalBox> Toolbar)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085220)

Комментарий исходника

```
Hook to add custom options to toolbar in a derived class. Defaults to delegating to the mode's CustomAddToToolbar.
```

<a id="sym-1086303"></a>

## SSceneOutliner::IsFilterActive

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 419 · prototype

```
UE_API bool SSceneOutliner::IsFilterActive(const FString & FilterName) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085381)

Комментарий исходника

```
Check if a filter with the given name exists and is active in the filter bar for this Outliner (if this Outliner has a filter bar).
```

<a id="sym-1086304"></a>

## SSceneOutliner::GetTreeItem

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 422 · prototype

```
UE_API FSceneOutlinerTreeItemPtr SSceneOutliner::GetTreeItem(FSceneOutlinerTreeItemID,bool bIncludePending=false)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085231)

Комментарий исходника

```
Retrieve an ISceneOutlinerTreeItem by its ID if it exists in the tree
```

<a id="sym-1086305"></a>

## SSceneOutliner::SetNextUIRefreshDelay

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 426 · prototype

```
UE_API void SSceneOutliner::SetNextUIRefreshDelay(float InDelay)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085232)

Комментарий исходника

```
Set a delay (in seconds) before the the next requested UI refresh executes. Note: This only applies until the next refresh that executes
and any subsequent ones will be immediate.
```

<a id="sym-1086306"></a>

## SSceneOutliner::GetDoubleClickEvent

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 430 · function

```
SceneOutliner::FTreeItemPtrEvent & SSceneOutliner::GetDoubleClickEvent()
```

Границы Ctags · строки 430–430

```
430 Возвращает OnDoubleClickOnTreeEvent
```

<a id="sym-1086307"></a>

## SSceneOutliner::GetOnItemSelectionChanged

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 436 · function

```
SceneOutliner::FOnItemSelectionChanged & SSceneOutliner::GetOnItemSelectionChanged()
```

Границы Ctags · строки 436–436

```
436 Возвращает OnItemSelectionChanged
```

<a id="sym-1086308"></a>

## SSceneOutliner::GetOnFullRefreshDone

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 439 · function

```
FSimpleMulticastDelegate & SSceneOutliner::GetOnFullRefreshDone()
```

Границы Ctags · строки 439–439

```
439 Возвращает OnFullRefreshDone
```

<a id="sym-1086309"></a>

## SSceneOutliner::SetSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 442 · prototype

```
UE_API void SSceneOutliner::SetSelection(const TFunctionRef<bool (ISceneOutlinerTreeItem &)> Selector)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085261)

Комментарий исходника

```
Set the item selection of the outliner based on a selector function. Any items which return true will be added
```

<a id="sym-1086310"></a>

## SSceneOutliner::SetItemSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 445 · prototype

```
UE_API void SSceneOutliner::SetItemSelection(const TArray<FSceneOutlinerTreeItemPtr> & InItems,bool bSelected,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085262)

Комментарий исходника

```
Set the selection status of a set of items in the scene outliner
```

<a id="sym-1086311"></a>

## SSceneOutliner::SetItemSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 448 · prototype

```
UE_API void SSceneOutliner::SetItemSelection(const FSceneOutlinerTreeItemPtr & InItem,bool bSelected,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085263)

Комментарий исходника

```
Set the selection status of a single item in the scene outliner
```

<a id="sym-1086312"></a>

## SSceneOutliner::AddToSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 451 · prototype

```
UE_API void SSceneOutliner::AddToSelection(const TArray<FSceneOutlinerTreeItemPtr> & InItems,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085264)

Комментарий исходника

```
Adds a set of items to the current selection
```

<a id="sym-1086313"></a>

## SSceneOutliner::RemoveFromSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 454 · prototype

```
UE_API void SSceneOutliner::RemoveFromSelection(const TArray<FSceneOutlinerTreeItemPtr> & InItems,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085266)

Комментарий исходника

```
Remove a set of items from the current selection
```

<a id="sym-1086314"></a>

## SSceneOutliner::RemoveFromSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 457 · prototype

```
UE_API void SSceneOutliner::RemoveFromSelection(const FSceneOutlinerTreeItemPtr & InItem,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085267)

Комментарий исходника

```
Remove a single item from the current selection
```

<a id="sym-1086315"></a>

## SSceneOutliner::AddToSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 460 · prototype

```
UE_API void SSceneOutliner::AddToSelection(const FSceneOutlinerTreeItemPtr & InItem,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085265)

Комментарий исходника

```
Adds a single item to the current selection
```

<a id="sym-1086316"></a>

## SSceneOutliner::GetSelectedItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 465 · function

```
TArray<FSceneOutlinerTreeItemPtr> SSceneOutliner::GetSelectedItems() const
```

Возвращает результат OutlinerTreeView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–465

```
465 Возвращает OutlinerTreeView->GetSelectedItems()
```

<a id="sym-1086317"></a>

## SSceneOutliner::GetSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 470 · function

```
FSceneOutlinerItemSelection SSceneOutliner::GetSelection() const
```

Возвращает результат FSceneOutlinerItemSelection с аргументами *OutlinerTreeView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает FSceneOutlinerItemSelection(*OutlinerTreeView)
```

<a id="sym-1086318"></a>

## SSceneOutliner::PinItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 475 · prototype

```
UE_API void SSceneOutliner::PinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085349)

Комментарий исходника

```
Pins an item list in the outliner.
```

<a id="sym-1086319"></a>

## SSceneOutliner::UnpinItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 480 · prototype

```
UE_API void SSceneOutliner::UnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085350)

Комментарий исходника

```
Unpins an item list in the outliner.
```

<a id="sym-1086320"></a>

## SSceneOutliner::CanPinItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 485 · prototype

```
UE_API bool SSceneOutliner::CanPinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085351)

Комментарий исходника

```
Returns true if any of the items can be pinned.
```

<a id="sym-1086321"></a>

## SSceneOutliner::CanUnpinItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 490 · prototype

```
UE_API bool SSceneOutliner::CanUnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085352)

Комментарий исходника

```
Returns true if any of the items can be unpinned.
```

<a id="sym-1086322"></a>

## SSceneOutliner::PinSelectedItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 495 · prototype

```
UE_API void SSceneOutliner::PinSelectedItems()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085353)

Комментарий исходника

```
Pin selected items
```

<a id="sym-1086323"></a>

## SSceneOutliner::UnpinSelectedItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 500 · prototype

```
UE_API void SSceneOutliner::UnpinSelectedItems()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085354)

Комментарий исходника

```
Unpins selected items
```

<a id="sym-1086324"></a>

## SSceneOutliner::CanPinSelectedItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 505 · prototype

```
UE_API bool SSceneOutliner::CanPinSelectedItems() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085355)

Комментарий исходника

```
Returns true if any of the selected items can be pinned
```

<a id="sym-1086325"></a>

## SSceneOutliner::CanUnpinSelectedItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 510 · prototype

```
UE_API bool SSceneOutliner::CanUnpinSelectedItems() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085356)

Комментарий исходника

```
Returns true if any of the selected items can be unpinned
```

<a id="sym-1086326"></a>

## SSceneOutliner::FrameSelectedItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 516 · prototype

```
UE_API void SSceneOutliner::FrameSelectedItems()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085357)

Комментарий исходника

```
Scrolls the outliner to the selected item(s).
If more are selected, the chosen item is undeterministic.
```

<a id="sym-1086327"></a>

## SSceneOutliner::FrameItem

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 522 · prototype

```
UE_API void SSceneOutliner::FrameItem(const FSceneOutlinerTreeItemID & Item)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085358)

Комментарий исходника

```
Scrolls the outliner to the specified item if it's found.
No action is done otherwise.
```

<a id="sym-1086328"></a>

## SSceneOutliner::FindParent

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 527 · prototype

```
UE_API FSceneOutlinerTreeItemPtr SSceneOutliner::FindParent(const ISceneOutlinerTreeItem & InItem) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085359)

Комментарий исходника

```
Returns the parent tree item for a given item if it exists, nullptr otherwise.
```

<a id="sym-1086329"></a>

## SSceneOutliner::AddFolderToSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 533 · prototype

```
UE_API void SSceneOutliner::AddFolderToSelection(const FName & FolderName)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085268)

Комментарий исходника

```
Add a folder to the selection of the scene outliner
@param FolderName The name of the folder to add to selection
```

<a id="sym-1086330"></a>

## SSceneOutliner::RemoveFolderFromSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 539 · prototype

```
UE_API void SSceneOutliner::RemoveFolderFromSelection(const FName & FolderName)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085269)

Комментарий исходника

```
Remove a folder from the selection of the scene outliner
@param FolderName The name of the folder to remove from the selection
```

<a id="sym-1086331"></a>

## SSceneOutliner::ClearSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 542 · prototype

```
UE_API void SSceneOutliner::ClearSelection()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085270)

Комментарий исходника

```
Deselect all selected items
```

<a id="sym-1086332"></a>

## SSceneOutliner::SetPendingRenameItem

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 545 · function

```
void SSceneOutliner::SetPendingRenameItem(const FSceneOutlinerTreeItemPtr & InItem)
```

AST · строки 545–545

```
545 Записывает в PendingRenameItem значение InItem
545 Вызывает Refresh()
```

<a id="sym-1086333"></a>

## SSceneOutliner::GetFilters

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 548 · function

```
TSharedPtr<FSceneOutlinerFilters> & SSceneOutliner::GetFilters()
```

Границы Ctags · строки 548–548

```
548 Возвращает Filters
```

<a id="sym-1086334"></a>

## SSceneOutliner::CreateDragDropOperation

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 551 · prototype

```
UE_API TSharedPtr<FDragDropOperation> SSceneOutliner::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085343)

Комментарий исходника

```
Create a drag drop operation
```

<a id="sym-1086335"></a>

## SSceneOutliner::ParseDragDrop

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 554 · prototype

```
UE_API bool SSceneOutliner::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085344)

Комментарий исходника

```
Parse a drag drop operation into a payload
```

<a id="sym-1086336"></a>

## SSceneOutliner::ValidateDrop

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 557 · prototype

```
UE_API FSceneOutlinerDragValidationInfo SSceneOutliner::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085345)

Комментарий исходника

```
Validate a drag drop operation on a drop target
```

<a id="sym-1086337"></a>

## SSceneOutliner::OnDropPayload

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 560 · prototype

```
UE_API void SSceneOutliner::OnDropPayload(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085346)

Комментарий исходника

```
Called when a payload is dropped onto a target
```

<a id="sym-1086338"></a>

## SSceneOutliner::OnDragOverItem

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 563 · prototype

```
UE_API FReply SSceneOutliner::OnDragOverItem(const FDragDropEvent & Event,const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085347)

Комментарий исходника

```
Called when a payload is dragged over an item
```

<a id="sym-1086339"></a>

## SSceneOutliner::UpdateOperationDecorator

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 566 · prototype

```
UE_API bool SSceneOutliner::UpdateOperationDecorator(const FDragDropEvent & Event,const FSceneOutlinerDragValidationInfo * ValidationInfo) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085348)

Комментарий исходника

```
Called when a drag-over/enter/leave warrants updating the DragDrop decorator
```

<a id="sym-1086340"></a>

## SSceneOutliner::GetIsReentrant

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 569 · function

```
bool SSceneOutliner::GetIsReentrant() const
```

AST · строки 569–569

```
569 Возвращает bIsReentrant
```

<a id="sym-1086341"></a>

## SSceneOutliner::GetOutlinerIdentifier

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 572 · function

```
FName SSceneOutliner::GetOutlinerIdentifier() const
```

AST · строки 572–572

```
572 Возвращает OutlinerIdentifier
```

<a id="sym-1086342"></a>

## SSceneOutliner::SetShowTransient

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 575 · function

```
void SSceneOutliner::SetShowTransient(bool bInShowTransient)
```

AST · строки 575–575

```
575 Записывает в SharedData.Get()->bShowTransient значение bInShowTransient
```

<a id="sym-1086343"></a>

## SSceneOutliner::EmptyTreeItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 581 · prototype

```
UE_API void SSceneOutliner::EmptyTreeItems()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085225)

Комментарий исходника

```
Empty all the tree item containers maintained by this outliner
```

<a id="sym-1086344"></a>

## SSceneOutliner::Populate

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 584 · prototype

```
UE_API void SSceneOutliner::Populate()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085223)

Комментарий исходника

```
Apply incremental changes to, or a complete repopulation of the tree
```

<a id="sym-1086345"></a>

## SSceneOutliner::RepopulateEntireTree

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 587 · prototype

```
UE_API void SSceneOutliner::RepopulateEntireTree()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085228)

Комментарий исходника

```
Repopulates the entire tree
```

<a id="sym-1086346"></a>

## SSceneOutliner::AddPendingItem

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 590 · prototype

```
UE_API void SSceneOutliner::AddPendingItem(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085226)

Комментарий исходника

```
Adds a single new item to the pending map and creates an add operation for it
```

<a id="sym-1086347"></a>

## SSceneOutliner::AddPendingItemAndChildren

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 593 · prototype

```
UE_API void SSceneOutliner::AddPendingItemAndChildren(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085227)

Комментарий исходника

```
Adds a new item and all of its children to the pending items.
```

<a id="sym-1086348"></a>

## SSceneOutliner::AddItemToTree

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 596 · prototype

```
UE_API bool SSceneOutliner::AddItemToTree(FSceneOutlinerTreeItemRef InItem)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085235)

Комментарий исходника

```
Attempts to add a pending item to the current tree. Will add any parents if required.
```

<a id="sym-1086349"></a>

## SSceneOutliner::AddUnfilteredItemToTree

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 599 · prototype

```
UE_API void SSceneOutliner::AddUnfilteredItemToTree(FSceneOutlinerTreeItemRef Item)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085236)

Комментарий исходника

```
Add an item to the tree, even if it doesn't match the filter terms. Used to add parent's that would otherwise be filtered out
```

<a id="sym-1086350"></a>

## SSceneOutliner::EnsureParentForItem

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 602 · prototype

```
UE_API FSceneOutlinerTreeItemPtr SSceneOutliner::EnsureParentForItem(FSceneOutlinerTreeItemRef Item)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085234)

Комментарий исходника

```
Ensure that the specified item's parent is added to the tree, if applicable
```

<a id="sym-1086351"></a>

## SSceneOutliner::RemoveItemFromTree

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 605 · prototype

```
UE_API void SSceneOutliner::RemoveItemFromTree(FSceneOutlinerTreeItemRef InItem)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085233)

Комментарий исходника

```
Remove the specified item from the tree
```

<a id="sym-1086352"></a>

## SSceneOutliner::OnChildRemovedFromParent

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 608 · prototype

```
UE_API void SSceneOutliner::OnChildRemovedFromParent(ISceneOutlinerTreeItem & Parent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085229)

Комментарий исходника

```
Called when a child has been removed from the specified parent. Will potentially remove the parent from the tree
```

<a id="sym-1086353"></a>

## SSceneOutliner::OnItemMoved

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 611 · prototype

```
UE_API void SSceneOutliner::OnItemMoved(const FSceneOutlinerTreeItemRef & Item)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085230)

Комментарий исходника

```
Called when a child has been moved in the tree hierarchy
```

<a id="sym-1086354"></a>

## SSceneOutliner::CreateItemFor

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 616 · function

```
FSceneOutlinerTreeItemPtr SSceneOutliner::CreateItemFor(const TreeItemData & Data,TFunctionRef<void (const TreeItemType &)> OnItemPassesFilters,bool bForce=false)
```

AST · строки 616–646

```
618 Объявляет — const TreeItemType Temporary(Data);
619 Объявляет — bool bPassesFilters = Filters->PassesAllFilters(Temporary);
621 Если (FilterCollection)
623   Обновляет bPassesFilters операцией &= с FilterCollection->PassesAllFilters(Temporary)
626 Если (bPassesFilters)
628   Вызывает OnItemPassesFilters(Temporary)
631 Если (SearchBoxFilter)
633   Обновляет bPassesFilters операцией &= с SearchBoxFilter->PassesFilter(Temporary)
636 Если (bForce || bPassesFilters)
638   Объявляет — FSceneOutlinerTreeItemPtr Result = MakeShareable(new TreeItemType(Data));
639   Записывает в Result->WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(AsShared())
640   Записывает в Result->Flags.bIsFilteredOut значение !bPassesFilters
641   Записывает в Result->Flags.bInteractive значение Filters->GetInteractiveState(*Result) && InteractiveFilters->GetInteractiveState(*Result)
642   Возвращает Result
645 Возвращает nullptr
```

<a id="sym-1086355"></a>

## SSceneOutliner::OnItemAdded

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 649 · prototype

```
UE_API void SSceneOutliner::OnItemAdded(const FSceneOutlinerTreeItemID & ItemID,uint8 ActionMask)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085215)

Комментарий исходника

```
Instruct the outliner to perform an action on the specified item when it is created
```

<a id="sym-1086356"></a>

## SSceneOutliner::GetColumns

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 652 · function

```
const TMap<FName,TSharedPtr<ISceneOutlinerColumn>> & SSceneOutliner::GetColumns() const
```

Границы Ctags · строки 652–655

```
654 Возвращает Columns
```

<a id="sym-1086357"></a>

## SSceneOutliner::GetSortedColumnIDs

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 657 · prototype

```
UE_API void SSceneOutliner::GetSortedColumnIDs(TArray<FName> & OutColumnIDs) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085207)

<a id="sym-1086358"></a>

## SSceneOutliner::PassesFilters

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 659 · function

```
bool SSceneOutliner::PassesFilters(const ISceneOutlinerTreeItem & Item) const
```

Возвращает результат Filters->PassesAllFilters с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–662

```
661 Возвращает Filters->PassesAllFilters(Item)
```

<a id="sym-1086359"></a>

## SSceneOutliner::IsTextFilterActive

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 665 · prototype

```
UE_API bool SSceneOutliner::IsTextFilterActive() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085323)

Комментарий исходника

```
@return	Returns true if the text filter is currently active
```

<a id="sym-1086360"></a>

## SSceneOutliner::PassesTextFilter

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 667 · function

```
bool SSceneOutliner::PassesTextFilter(const FSceneOutlinerTreeItemPtr & Item) const
```

Возвращает результат PassesAllFilters с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает PassesAllFilters(Item)
```

<a id="sym-1086361"></a>

## SSceneOutliner::PassesAllFilters

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 672 · function

```
bool SSceneOutliner::PassesAllFilters(const FSceneOutlinerTreeItemPtr & Item) const
```

AST · строки 672–688

```
674 Объявляет — bool bPassesFilters = false;
676 Если (SearchBoxFilter)
678   Записывает в bPassesFilters значение SearchBoxFilter->PassesFilter(*Item)
681 Если (FilterCollection)
683   Обновляет bPassesFilters операцией &= с FilterCollection->PassesAllFilters(*Item)
686 Возвращает bPassesFilters
```

<a id="sym-1086362"></a>

## SSceneOutliner::HasSelectorFocus

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 690 · function

```
bool SSceneOutliner::HasSelectorFocus(FSceneOutlinerTreeItemPtr Item) const
```

Возвращает результат OutlinerTreeView->Private_HasSelectorFocus с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает OutlinerTreeView->Private_HasSelectorFocus(Item)
```

<a id="sym-1086363"></a>

## SSceneOutliner::OnItemLabelChanged

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 696 · prototype

```
UE_API void SSceneOutliner::OnItemLabelChanged(FSceneOutlinerTreeItemPtr ChangedItem,bool bFlashHighlight=true)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085314)

Комментарий исходника

```
Handler for when a property changes on any item. Called by the mode
```

<a id="sym-1086364"></a>

## SSceneOutliner::BindCommands

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 700 · prototype

```
UE_API void SSceneOutliner::BindCommands(const TSharedPtr<FUICommandList> & InCommandListToAppend)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085315)

Комментарий исходника

```
BindCommands for this Outliner with additional commands to append
```

<a id="sym-1086365"></a>

## SSceneOutliner::SetupColumns

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 706 · prototype

```
UE_API void SSceneOutliner::SetupColumns()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085211)

Комментарий исходника

```
Set up the columns required for this outliner
```

<a id="sym-1086366"></a>

## SSceneOutliner::HandleHiddenColumnsChanged

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 708 · prototype

```
UE_API void SSceneOutliner::HandleHiddenColumnsChanged()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085206)

<a id="sym-1086367"></a>

## SSceneOutliner::RefreshColumns

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 711 · prototype

```
UE_API void SSceneOutliner::RefreshColumns()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085212)

Комментарий исходника

```
Refresh the scene outliner columns
```

<a id="sym-1086368"></a>

## SSceneOutliner::AddColumn_Internal

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 713 · prototype

```
UE_API void SSceneOutliner::AddColumn_Internal(const FName & ColumnId,const FSceneOutlinerColumnInfo & ColumnInfo,const TMap<FName,bool> & ColumnVisibilities,int32 InsertPosition=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085209)

<a id="sym-1086369"></a>

## SSceneOutliner::RemoveColumn_Internal

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 714 · prototype

```
UE_API void SSceneOutliner::RemoveColumn_Internal(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085210)

<a id="sym-1086370"></a>

## SSceneOutliner::PopulateSearchStrings

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 717 · prototype

```
UE_API void SSceneOutliner::PopulateSearchStrings(const ISceneOutlinerTreeItem & TreeItem,OUT TArray<FString> & OutSearchStrings) const
```

Комментарий исходника

```
Populates OutSearchStrings with the strings associated with TreeItem that should be used in searching
```

<a id="sym-1086371"></a>

## SSceneOutliner::CreateTextFilter

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 722 · prototype

```
UE_API TSharedPtr<SceneOutliner::TreeItemTextFilter> SSceneOutliner::CreateTextFilter() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085238)

Комментарий исходника

```
Creates a TextFilter for ISceneOutlinerTreeItem used to save searches as Text Filters
```

<a id="sym-1086372"></a>

## SSceneOutliner::CompareItemWithClassName

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 724 · prototype

```
UE_API bool SSceneOutliner::CompareItemWithClassName(SceneOutliner::FilterBarType InItem,const TSet<FTopLevelAssetPath> &) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085378)

<a id="sym-1086373"></a>

## SSceneOutliner::OnFilterBarFilterChanged

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 727 · prototype

```
UE_API void SSceneOutliner::OnFilterBarFilterChanged()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085377)

Комментарий исходника

```
Delegate for when a filter in the filter bar is changed
```

<a id="sym-1086374"></a>

## SSceneOutliner::CreateFilterBar

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 730 · prototype

```
UE_API void SSceneOutliner::CreateFilterBar(const FSceneOutlinerFilterBarOptions & FilterBarOptions)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085379)

Комментарий исходника

```
Create the filter bar for this outliner using the specified init options
```

<a id="sym-1086375"></a>

## SSceneOutliner::ScrollItemIntoView

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 736 · prototype

```
UE_API void SSceneOutliner::ScrollItemIntoView(const FSceneOutlinerTreeItemPtr & Item)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085301)

Комментарий исходника

```
Scroll the specified item into view
```

<a id="sym-1086376"></a>

## SSceneOutliner::SetItemExpansion

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 738 · prototype

```
UE_API void SSceneOutliner::SetItemExpansion(const FSceneOutlinerTreeItemPtr & Item,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085302)

<a id="sym-1086377"></a>

## SSceneOutliner::IsItemExpanded

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 740 · prototype

```
UE_API bool SSceneOutliner::IsItemExpanded(const FSceneOutlinerTreeItemPtr & Item) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085303)

<a id="sym-1086378"></a>

## SSceneOutliner::ExpandAll

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 742 · prototype

```
UE_API void SSceneOutliner::ExpandAll()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085340)

<a id="sym-1086379"></a>

## SSceneOutliner::CollapseAll

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 743 · prototype

```
UE_API void SSceneOutliner::CollapseAll()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085341)

<a id="sym-1086380"></a>

## SSceneOutliner::ShouldShowFolders

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 748 · prototype

```
UE_API bool SSceneOutliner::ShouldShowFolders() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085224)

Комментарий исходника

```
Check whether we should be showing folders or not in this scene outliner
```

<a id="sym-1086381"></a>

## SSceneOutliner::GetSelectedFolders

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 751 · prototype

```
UE_API void SSceneOutliner::GetSelectedFolders(TArray<FFolderTreeItem * > & OutFolders) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085239)

Комментарий исходника

```
Get an array of selected folders
```

<a id="sym-1086382"></a>

## SSceneOutliner::OnGenerateRowForOutlinerTree

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 757 · prototype

```
UE_API TSharedRef<ITableRow> SSceneOutliner::OnGenerateRowForOutlinerTree(FSceneOutlinerTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085304)

Комментарий исходника

```
Called by STreeView to generate a table row for the specified item
```

<a id="sym-1086383"></a>

## SSceneOutliner::OnGeneratePinnedRowForOutlinerTree

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 760 · prototype

```
UE_API TSharedRef<ITableRow> SSceneOutliner::OnGeneratePinnedRowForOutlinerTree(FSceneOutlinerTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085305)

Комментарий исходника

```
Called by STreeView to generate a table row for the specified item is pinned
```

<a id="sym-1086384"></a>

## SSceneOutliner::OnGetChildrenForOutlinerTree

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 763 · prototype

```
UE_API void SSceneOutliner::OnGetChildrenForOutlinerTree(FSceneOutlinerTreeItemPtr InParent,TArray<FSceneOutlinerTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085306)

Комментарий исходника

```
Called by STreeView to get child items for the specified parent item
```

<a id="sym-1086385"></a>

## SSceneOutliner::OnOutlinerTreeSelectionChanged

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 766 · prototype

```
UE_API void SSceneOutliner::OnOutlinerTreeSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085307)

Комментарий исходника

```
Called by STreeView when the tree's selection has changed
```

<a id="sym-1086386"></a>

## SSceneOutliner::OnOutlinerTreeDoubleClick

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 769 · prototype

```
UE_API void SSceneOutliner::OnOutlinerTreeDoubleClick(FSceneOutlinerTreeItemPtr TreeItem)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085308)

Комментарий исходника

```
Called by STreeView when the user double-clicks on an item in the tree
```

<a id="sym-1086387"></a>

## SSceneOutliner::OnOutlinerTreeSingleClick

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 772 · prototype

```
UE_API void SSceneOutliner::OnOutlinerTreeSingleClick(FSceneOutlinerTreeItemPtr TreeItem) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085309)

Комментарий исходника

```
Called by STreeView when the user single-clicks on an item in the tree
```

<a id="sym-1086388"></a>

## SSceneOutliner::OnOutlinerTreeItemScrolledIntoView

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 775 · prototype

```
UE_API void SSceneOutliner::OnOutlinerTreeItemScrolledIntoView(FSceneOutlinerTreeItemPtr TreeItem,const TSharedPtr<ITableRow> & Widget)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085310)

Комментарий исходника

```
Called by STreeView when an item is scrolled into view
```

<a id="sym-1086389"></a>

## SSceneOutliner::OnItemExpansionChanged

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 778 · prototype

```
UE_API void SSceneOutliner::OnItemExpansionChanged(FSceneOutlinerTreeItemPtr TreeItem,bool bIsExpanded) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085311)

Комментарий исходника

```
Called when an item in the tree has been collapsed or expanded
```

<a id="sym-1086390"></a>

## SSceneOutliner::OnHierarchyChangedEvent

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 783 · prototype

```
UE_API void SSceneOutliner::OnHierarchyChangedEvent(FSceneOutlinerHierarchyChangedData Event)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085312)

<a id="sym-1086391"></a>

## SSceneOutliner::OnAssetReloaded

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 786 · prototype

```
UE_API void SSceneOutliner::OnAssetReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085316)

Комментарий исходника

```
Handler for when an asset is reloaded
```

<a id="sym-1086392"></a>

## SSceneOutliner::CopyFoldersToClipboard

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 790 · prototype

```
UE_API void SSceneOutliner::CopyFoldersToClipboard(const TArray<FName> & InFolders,const FString & InPrevClipboardContents)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085285)

Комментарий исходника

```
Copy specified folders to clipboard, keeping current clipboard contents if they differ from previous clipboard contents (meaning items were copied)
```

<a id="sym-1086393"></a>

## SSceneOutliner::CopyFoldersBegin

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 793 · prototype

```
UE_API void SSceneOutliner::CopyFoldersBegin()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085283)

Комментарий исходника

```
Called by copy and duplicate
```

<a id="sym-1086394"></a>

## SSceneOutliner::CopyFoldersEnd

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 796 · prototype

```
UE_API void SSceneOutliner::CopyFoldersEnd()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085284)

Комментарий исходника

```
Called by copy and duplicate
```

<a id="sym-1086395"></a>

## SSceneOutliner::PasteFoldersBegin

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 799 · prototype

```
UE_API void SSceneOutliner::PasteFoldersBegin(TArray<FName> InFolders)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085287)

Комментарий исходника

```
Called by paste and duplicate
```

<a id="sym-1086396"></a>

## SSceneOutliner::PasteFoldersEnd

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 802 · prototype

```
UE_API void SSceneOutliner::PasteFoldersEnd()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085289)

Комментарий исходника

```
Paste folders end logic
```

<a id="sym-1086397"></a>

## SSceneOutliner::DeleteFoldersBegin

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 805 · prototype

```
UE_API void SSceneOutliner::DeleteFoldersBegin()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085293)

Комментарий исходника

```
Called by cut and delete
```

<a id="sym-1086398"></a>

## SSceneOutliner::DeleteFoldersEnd

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 808 · prototype

```
UE_API void SSceneOutliner::DeleteFoldersEnd()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085294)

Комментарий исходника

```
Called by cut and delete
```

<a id="sym-1086399"></a>

## SSceneOutliner::GetClipboardPasteFolders

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 811 · prototype

```
UE_API TArray<FName> SSceneOutliner::GetClipboardPasteFolders() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085298)

Комментарий исходника

```
Get an array of folders to paste
```

<a id="sym-1086400"></a>

## SSceneOutliner::ExportFolderList

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 814 · prototype

```
UE_API FString SSceneOutliner::ExportFolderList(TArray<FName> InFolders) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085299)

Комментарий исходника

```
Construct folders export string to be used in clipboard
```

<a id="sym-1086401"></a>

## SSceneOutliner::ImportFolderList

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 817 · prototype

```
UE_API TArray<FName> SSceneOutliner::ImportFolderList(const FString & InStrBuffer) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085300)

Комментарий исходника

```
Construct array of folders to be created based on input clipboard string
```

<a id="sym-1086402"></a>

## SSceneOutliner::DuplicateFoldersHierarchy

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 821 · prototype

```
UE_API void SSceneOutliner::DuplicateFoldersHierarchy()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085290)

Комментарий исходника

```
Duplicates current folder and all descendants
```

<a id="sym-1086403"></a>

## SSceneOutliner::GetPrimaryColumnName

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 823 · prototype

```
FName SSceneOutliner::GetPrimaryColumnName() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085292)

<a id="sym-1086404"></a>

## SSceneOutliner::GetCommonRootObjectFromSelection

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 848 · prototype

```
UE_API bool SSceneOutliner::GetCommonRootObjectFromSelection(FFolder::FRootObject & OutCommonRootObject) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085286)

<a id="sym-1086405"></a>

## SSceneOutliner::OnFilterTextChanged

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 853 · prototype

```
UE_API void SSceneOutliner::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085317)

Комментарий исходника

```
Called by the editable text control when the filter text is changed by the user
```

<a id="sym-1086406"></a>

## SSceneOutliner::OnFilterTextCommitted

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 856 · prototype

```
UE_API void SSceneOutliner::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085318)

Комментарий исходника

```
Called by the editable text control when a user presses enter or commits their text change
```

<a id="sym-1086407"></a>

## SSceneOutliner::GetFilterButtonGlyph

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 859 · prototype

```
UE_API const FSlateBrush * SSceneOutliner::GetFilterButtonGlyph() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085324)

Комментарий исходника

```
Called by the filter button to get the image to display in the button
```

<a id="sym-1086408"></a>

## SSceneOutliner::GetFilterButtonToolTip

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 862 · prototype

```
UE_API FString SSceneOutliner::GetFilterButtonToolTip() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085325)

Комментарий исходника

```
@return	The filter button tool-tip text
```

<a id="sym-1086409"></a>

## SSceneOutliner::GetFilterStatusVisibility

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 865 · prototype

```
UE_API EVisibility SSceneOutliner::GetFilterStatusVisibility() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085319)

Комментарий исходника

```
@return	Returns whether the filter status line should be drawn
```

<a id="sym-1086410"></a>

## SSceneOutliner::GetFilterStatusText

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 868 · prototype

```
UE_API FText SSceneOutliner::GetFilterStatusText() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085321)

Комментарий исходника

```
@return	Returns the filter status text
```

<a id="sym-1086411"></a>

## SSceneOutliner::GetFilterStatusTextColor

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 871 · prototype

```
UE_API FSlateColor SSceneOutliner::GetFilterStatusTextColor() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085322)

Комментарий исходника

```
@return Returns color for the filter status text message, based on success of search filter
```

<a id="sym-1086412"></a>

## SSceneOutliner::GetEmptyLabelVisibility

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 874 · prototype

```
UE_API EVisibility SSceneOutliner::GetEmptyLabelVisibility() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085320)

Комментарий исходника

```
Returns the current visibility of the Empty label
```

<a id="sym-1086413"></a>

## SSceneOutliner::GetSelectionMode

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 877 · prototype

```
UE_API ESelectionMode::Type SSceneOutliner::GetSelectionMode() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085218)

Комментарий исходника

```
@return the selection mode; disabled entirely if in PIE/SIE mode
```

<a id="sym-1086414"></a>

## SSceneOutliner::GetViewButtonContent

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 880 · prototype

```
UE_API TSharedRef<SWidget> SSceneOutliner::GetViewButtonContent(bool bShowFilters)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085217)

Комментарий исходника

```
@return the content for the view button
```

<a id="sym-1086415"></a>

## SSceneOutliner::GetViewButtonForegroundColor

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 883 · prototype

```
UE_API FSlateColor SSceneOutliner::GetViewButtonForegroundColor() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085216)

Комментарий исходника

```
@return the foreground color for the view button
```

<a id="sym-1086416"></a>

## SSceneOutliner::OnOpenContextMenu

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 888 · prototype

```
UE_API TSharedPtr<SWidget> SSceneOutliner::OnOpenContextMenu()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085240)

Комментарий исходника

```
Open a context menu for this scene outliner
```

<a id="sym-1086417"></a>

## SSceneOutliner::FillFoldersSubMenu

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 890 · prototype

```
UE_API void SSceneOutliner::FillFoldersSubMenu(UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085271)

<a id="sym-1086418"></a>

## SSceneOutliner::AddMoveToFolderOutliner

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 891 · prototype

```
UE_API void SSceneOutliner::AddMoveToFolderOutliner(UToolMenu * Menu) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085274)

<a id="sym-1086419"></a>

## SSceneOutliner::FillSelectionSubMenu

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 892 · prototype

```
UE_API void SSceneOutliner::FillSelectionSubMenu(UToolMenu * Menun) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085278)

<a id="sym-1086420"></a>

## SSceneOutliner::GatherInvalidMoveToDestinations

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 893 · prototype

```
UE_API TSharedRef<TSet<FFolder>> SSceneOutliner::GatherInvalidMoveToDestinations() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085272)

<a id="sym-1086421"></a>

## SSceneOutliner::SelectFoldersDescendants

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 896 · prototype

```
UE_API void SSceneOutliner::SelectFoldersDescendants(bool bSelectImmediateChildrenOnly=false)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085279)

Комментарий исходника

```
Called to select descendants of the currently selected folders
```

<a id="sym-1086422"></a>

## SSceneOutliner::MoveSelectionTo

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 899 · prototype

```
UE_API void SSceneOutliner::MoveSelectionTo(const FFolder & NewParent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085280)

Комментарий исходника

```
Moves the current selection to the specified folder path
```

<a id="sym-1086423"></a>

## SSceneOutliner::CreateFolder

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 902 · prototype

```
UE_API void SSceneOutliner::CreateFolder()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085282)

Комментарий исходника

```
Create a new folder under the specified parent name (NAME_None for root)
```

<a id="sym-1086424"></a>

## SSceneOutliner::OnCreateFolderClicked

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 906 · prototype

```
UE_API FReply SSceneOutliner::OnCreateFolderClicked()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085281)

Комментарий исходника

```
Called when the user has clicked the button to add a new folder
```

<a id="sym-1086425"></a>

## SSceneOutliner::OnColumnPermissionListChanged

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 948 · prototype

```
UE_API void SSceneOutliner::OnColumnPermissionListChanged()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085213)

Комментарий исходника

```
Called when SceneOutlinerModule column permission list changes.
```

<a id="sym-1086426"></a>

## SSceneOutliner::AddReferencedObjects

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1027 · function

```
void SSceneOutliner::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 1027–1027

```
1027 Пустое тело функции.
```

<a id="sym-1086427"></a>

## SSceneOutliner::GetReferencerName

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1028 · function

```
FString SSceneOutliner::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SceneOutliner::SSceneOutliner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1031

```
1030 Возвращает TEXT("SceneOutliner::SSceneOutliner")
```

<a id="sym-1086428"></a>

## SSceneOutliner::ToggleStackHierarchyHeaders

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1053 · prototype

```
UE_API void SSceneOutliner::ToggleStackHierarchyHeaders()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085360)

<a id="sym-1086429"></a>

## SSceneOutliner::ShouldStackHierarchyHeaders

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1055 · prototype

```
UE_API bool SSceneOutliner::ShouldStackHierarchyHeaders() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085361)

<a id="sym-1086430"></a>

## SSceneOutliner::OnColumnSortModeChanged

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1058 · prototype

```
UE_API void SSceneOutliner::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085336)

Комментарий исходника

```
Handles column sorting mode change
```

<a id="sym-1086431"></a>

## SSceneOutliner::SortItems

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1061 · prototype

```
UE_API void SSceneOutliner::SortItems(TArray<FSceneOutlinerTreeItemPtr> & Items) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085338)

Комментарий исходника

```
Sort the specified array of items based on the current sort column
```

<a id="sym-1086432"></a>

## SSceneOutliner::GetTypeSortPriority

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1063 · prototype

```
UE_API uint32 SSceneOutliner::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085339)

<a id="sym-1086433"></a>

## SSceneOutliner::SetItemExpansionRecursive

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1066 · prototype

```
UE_API void SSceneOutliner::SetItemExpansionRecursive(FSceneOutlinerTreeItemPtr Model,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085342)

Комментарий исходника

```
Handler for recursively expanding/collapsing items
```

<a id="sym-1086434"></a>

## SSceneOutliner::GetMutableConfig

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1073 · prototype

```
UE_API struct FSceneOutlinerConfig * SSceneOutliner::GetMutableConfig()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085362)

Комментарий исходника

```
Get a mutable version of the outliner config for setting values.
@returns		The outliner config for this outliner.
@note		If FSceneOutlinerInitializationOptions.OutlinerIdentifier is not set, it is not possible to store settings for this outliner.
```

<a id="sym-1086435"></a>

## SSceneOutliner::GetConstConfig

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1080 · prototype

```
UE_API const FSceneOutlinerConfig * SSceneOutliner::GetConstConfig() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085363)

Комментарий исходника

```
Get a const version of the outliner config for getting values.
@returns		The outliner config for this outliner.
@note		If FSceneOutlinerInitializationOptions.OutlinerIdentifier is not set, it is not possible to retrieve settings for this outliner.
```

<a id="sym-1086436"></a>

## SSceneOutliner::SaveConfig

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1082 · prototype

```
UE_API void SSceneOutliner::SaveConfig()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085364)

<a id="sym-1086437"></a>

## SSceneOutliner::GetItemSourceControl

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1087 · prototype

```
UE_API TSharedPtr<FSceneOutlinerTreeItemSCC> SSceneOutliner::GetItemSourceControl(const FSceneOutlinerTreeItemPtr & InItem)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085368)

<a id="sym-1086438"></a>

## SSceneOutliner::AddSourceControlMenuOptions

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1089 · prototype

```
UE_API void SSceneOutliner::AddSourceControlMenuOptions(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085369)

<a id="sym-1086439"></a>

## SSceneOutliner::FilterByType

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1091 · prototype

```
UE_API void SSceneOutliner::FilterByType(TSharedPtr<FCustomClassFilterData> CustomClassFilterData)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085370)

<a id="sym-1086440"></a>

## SSceneOutliner::FilterByTypeCategory

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1092 · prototype

```
UE_API void SSceneOutliner::FilterByTypeCategory(TSharedPtr<FFilterCategory> TypeCategory,TArray<TSharedPtr<FCustomClassFilterData>> Classes)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085371)

<a id="sym-1086441"></a>

## SSceneOutliner::NeedsRefresh

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1093 · prototype

```
UE_API bool SSceneOutliner::NeedsRefresh() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085372)

<a id="sym-1086442"></a>

## SSceneOutliner::AddTypeFilterToFilterBar

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1101 · prototype

```
UE_API void SSceneOutliner::AddTypeFilterToFilterBar(const TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> & InFilter,TArrayView<const TSharedPtr<FFilterCategory>> InAdditionalCategories={}) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085373)

Комментарий исходника

```
Add a type filter to the scene outliner's filter bar. Added separately so it can appear in the 'Type Filters' section
of the Add Filter menu rather than "Other Filters". The filter will appear under its primary category (set in the Filter)
and each additional category in the "Add Filter" menu. Toggling from any category activates the same filter instance,
providing a shared state.
```

<a id="sym-1086443"></a>

## SSceneOutliner::CreateCustomTextFilter

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1104 · prototype

```
UE_API void SSceneOutliner::CreateCustomTextFilter(const FCustomTextFilterData & InFilterData,bool bApplyFilter)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085374)

<a id="sym-1086444"></a>

## SSceneOutliner::ModifyCustomTextFilter

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1105 · prototype

```
UE_API void SSceneOutliner::ModifyCustomTextFilter(const FCustomTextFilterData & InFilterData,const TSharedPtr<ICustomTextFilter<SceneOutliner::FilterBarType>> & InFilter)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085375)

<a id="sym-1086445"></a>

## SSceneOutliner::DeleteCustomTextFilter

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1106 · prototype

```
UE_API void SSceneOutliner::DeleteCustomTextFilter(const TSharedPtr<ICustomTextFilter<SceneOutliner::FilterBarType>> & InFilter)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085376)

<a id="sym-1086446"></a>

## FSceneOutlinerMenuHelper::AddMenuEntryCreateFolder

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1111 · prototype

```
UE_API void FSceneOutlinerMenuHelper::AddMenuEntryCreateFolder(FToolMenuSection & InSection,SSceneOutliner & InOutliner)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085365)

<a id="sym-1086447"></a>

## FSceneOutlinerMenuHelper::AddMenuEntryCleanupFolders

Source/Editor/SceneOutliner/Public/SSceneOutliner.h, строка 1112 · prototype

```
UE_API void FSceneOutlinerMenuHelper::AddMenuEntryCleanupFolders(FToolMenuSection & InSection,ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085366)

<a id="sym-1086448"></a>

## SSocketChooserPopup::DECLARE_DELEGATE_OneParam

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 30 · prototype

```
SSocketChooserPopup::DECLARE_DELEGATE_OneParam(FOnSocketChosen,FName)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSocketChosen,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1086449"></a>

## SSocketChooserPopup::FSocketInfo::Make

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 40 · function

```
TSharedRef<FSocketInfo> SSocketChooserPopup::FSocketInfo::Make(FComponentSocketDescription Description)
```

AST · строки 40–43

```
42 Возвращает MakeShareable( new FSocketInfo(Description) )
```

<a id="sym-1086450"></a>

## SSocketChooserPopup::FSocketInfo::FSocketInfo

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 46 · function

```
SSocketChooserPopup::FSocketInfo::FSocketInfo(FComponentSocketDescription InDescription)
```

AST · строки 46–49

```
47 Инициализирует — : Description(InDescription) , FilterContext(InDescription.Name.ToString())
49 Пустое тело функции.
```

<a id="sym-1086451"></a>

## SSocketChooserPopup::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 77 · function

```
SSocketChooserPopup::SLATE_BEGIN_ARGS(SSocketChooserPopup)
```

AST · строки 77–80

```
78 Инициализирует — : _SceneComponent(NULL) , _ProvideNoSocketOption(true)
80 Пустое тело функции.
```

<a id="sym-1086452"></a>

## SSocketChooserPopup::MakeItemWidget

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 98 · function

```
TSharedRef<ITableRow> SSocketChooserPopup::MakeItemWidget(TSharedPtr<FSocketInfo> SocketInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 98–133

```
100 Объявляет — const FSlateBrush* Brush = FAppStyle::GetBrush(TEXT("SocketIcon.None"));
102 Если (SocketInfo->Description.Type == EComponentSocketType::Socket)
104   Записывает в Brush значение FAppStyle::GetBrush( TEXT("SocketIcon.Socket") )
106 Иначе
106   Если (SocketInfo->Description.Type == EComponentSocketType::Bone)
108     Записывает в Brush значение FAppStyle::GetBrush(TEXT("SocketIcon.Bone"))
111 Возвращает SNew( STableRow< TSharedPtr<FSocketInfo> >, OwnerTable ) . Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Brush) ] +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(SocketInfo->Description.Name)) .HighlightText_Lambda([this]() { return TextFilterPtr->GetFilterText(); }) ] ]
```

<a id="sym-1086453"></a>

## SSocketChooserPopup::MakeItemWidget::__anon480c713d0102

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 130 · function

```
SSocketChooserPopup::MakeItemWidget::__anon480c713d0102()
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [this]
130 Возвращает TextFilterPtr->GetFilterText()
```

<a id="sym-1086454"></a>

## SSocketChooserPopup::SelectedSocket

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 136 · function

```
void SSocketChooserPopup::SelectedSocket(TSharedPtr<FSocketInfo> SocketInfo,ESelectInfo::Type SelectType)
```

AST · строки 136–142

```
138 Если (SelectType == ESelectInfo::OnMouseClick)
140   Вызывает ChooseSocket(SocketInfo)
```

<a id="sym-1086455"></a>

## SSocketChooserPopup::ChooseSocket

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 145 · function

```
void SSocketChooserPopup::ChooseSocket(TSharedPtr<FSocketInfo> SocketInfo)
```

AST · строки 145–155

```
147 Объявляет — const FName SocketName = SocketInfo->Description.Name;
149 Вызывает FSlateApplication::Get().DismissAllMenus()
151 Если (OnSocketChosen.IsBound())
153   Вызывает OnSocketChosen.Execute(SocketName)
```

<a id="sym-1086456"></a>

## SSocketChooserPopup::Construct

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 157 · function

```
void SSocketChooserPopup::Construct(const FArguments & InArgs)
```

AST · строки 157–224

```
159 Записывает в OnSocketChosen значение InArgs._OnSocketChosen
160 Записывает в SceneComponent значение InArgs._SceneComponent
163 Если (InArgs._ProvideNoSocketOption)
165   Вызывает Sockets.Add( SSocketChooserPopup::FSocketInfo::Make(FComponentSocketDescription(NAME_None, EComponentSocketType::Invalid)) )
168 Записывает в TextFilterPtr значение MakeShareable(new FTextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::BasicString))
171 Если (SceneComponent != NULL)
173   Объявляет — TArray<FComponentSocketDescription> Descriptions;
174   Вызывает SceneComponent->QuerySupportedSockets(/*out*/ Descriptions)
175   Цикл — for (auto DescriptionIt = Descriptions.CreateConstIterator(); DescriptionIt; ++DescriptionIt)
177     Вызывает Sockets.Add( SSocketChooserPopup::FSocketInfo::Make(*DescriptionIt) )
180   Вызывает FilteredSockets.Append(Sockets)
184 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Menu.Background"))) .Padding(5.f) .Content() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 1.0f) [ SNew(STextBlock) .Font( FAppStyle::GetFontStyle(TEXT("SocketChooser.TitleFont")) ) .Text( NSLOCTEXT("SocketChooser", "ChooseSocketOrBoneLabel", "Choose Socket or Bone") ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 1.0f) [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SSocketChooserPopup::HandleSearchTextChanged) ] +SVerticalBox::Slot() .AutoHeight() .MaxHeight(512.f) [ SNew(SBox) .WidthOverride(256.f) .Content() [ SAssignNew(SocketListView, SListView< TSharedPtr<FSocketInfo> >) .ListItemsSource( &FilteredSockets) .OnGenerateRow( this, &SSocketChooserPopup::MakeItemWidget ) .OnSelectionChanged( this, &SSocketChooserPopup::SelectedSocket ) .SelectionMode(ESelectionMode::Single) ] ] ] ]
```

<a id="sym-1086457"></a>

## SSocketChooserPopup::Tick

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 227 · function

```
void SSocketChooserPopup::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 227–254

```
230 Объявляет — TSharedPtr<SWindow> Window = CheckAndGetWindowPtr();
231 Если (Window.IsValid())
233   Объявляет — FVector2f WindowLocation = Window->IsMorphing() ? Window->GetMorphTargetPosition() : Window->GetPositionInScreen();
234   Объявляет — FVector2f WindowSize = Window->GetDesiredSize();
235   Объявляет — FSlateRect Anchor(WindowLocation.X, WindowLocation.Y, WindowLocation.X, WindowLocation.Y);
236   Записывает в WindowLocation значение FSlateApplication::Get().CalculatePopupWindowPosition( Anchor, WindowSize, false )
239   Если ( Window->IsMorphing() )
241     Если ( WindowLocation != Window->GetMorphTargetPosition() )
243       Вызывает Window->UpdateMorphTargetShape( FSlateRect(WindowLocation.X, WindowLocation.Y, WindowLocation.X + WindowSize.X, WindowLocation.Y + WindowSize.Y) )
246   Иначе
248     Если ( WindowLocation != Window->GetPositionInScreen() )
250       Вызывает Window->MoveWindowTo(WindowLocation)
```

<a id="sym-1086458"></a>

## SSocketChooserPopup::HandleSearchTextChanged

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 256 · function

```
void SSocketChooserPopup::HandleSearchTextChanged(const FText & InText)
```

AST · строки 256–278

```
258 Вызывает TextFilterPtr->SetFilterText(InText)
260 Вызывает FilteredSockets.Reset()
262 Если (InText.IsEmpty())
264   Вызывает FilteredSockets.Append(Sockets)
266 Иначе
268   Перебор — for (TSharedPtr<FSocketInfo>& SocketInfo : Sockets)
270     Если (TextFilterPtr->TestTextFilter(SocketInfo->FilterContext))
272       Вызывает FilteredSockets.Add(SocketInfo)
277 Вызывает SocketListView->RequestListRefresh()
```

<a id="sym-1086459"></a>

## SSocketChooserPopup::OnKeyDown

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 280 · function

```
FReply SSocketChooserPopup::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 280–293

```
282 Если (InKeyEvent.GetKey() == EKeys::Enter)
284   Объявляет — TArray<TSharedPtr<FSocketInfo>> SelectedItems = SocketListView->GetSelectedItems();
285   Если (SelectedItems.Num() > 0)
287     Вызывает ChooseSocket(SelectedItems[0])
288     Возвращает FReply::Handled()
292 Возвращает FReply::Unhandled()
```

<a id="sym-1086460"></a>

## SSocketChooserPopup::SupportsKeyboardFocus

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 295 · function

```
bool SSocketChooserPopup::SupportsKeyboardFocus() const
```

Возвращает результат SearchBox->SupportsKeyboardFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает SearchBox->SupportsKeyboardFocus()
```

<a id="sym-1086461"></a>

## SSocketChooserPopup::HasKeyboardFocus

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 300 · function

```
bool SSocketChooserPopup::HasKeyboardFocus() const
```

Возвращает результат SearchBox->HasKeyboardFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–304

```
303 Возвращает SearchBox->HasKeyboardFocus()
```

<a id="sym-1086462"></a>

## SSocketChooserPopup::OnFocusReceived

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 306 · function

```
FReply SSocketChooserPopup::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 306–310

```
309 Возвращает FReply::Handled().SetUserFocus(SearchBox.ToSharedRef(), InFocusEvent.GetCause())
```

<a id="sym-1086463"></a>

## SSocketChooserPopup::CheckAndGetWindowPtr

Source/Editor/SceneOutliner/Public/SSocketChooser.h, строка 314 · function

```
TSharedPtr<SWindow> SSocketChooserPopup::CheckAndGetWindowPtr()
```

AST · строки 314–326

```
316 Если (WidgetWindow.IsValid())
318   Возвращает WidgetWindow.Pin()
320 Иначе
322   Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
323   Записывает в WidgetWindow значение Window
324   Возвращает Window
```

<a id="sym-1086464"></a>

## FSceneOutlinerDelegates::Get

Source/Editor/SceneOutliner/Public/SceneOutlinerDelegates.h, строка 11 · function

```
FSceneOutlinerDelegates & FSceneOutlinerDelegates::Get()
```

Границы Ctags · строки 11–16

```
14 Объявляет — static FSceneOutlinerDelegates Singleton;
15 Возвращает Singleton
```

<a id="sym-1086465"></a>

## FSceneOutlinerDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/SceneOutliner/Public/SceneOutlinerDelegates.h, строка 22 · prototype

```
FSceneOutlinerDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnComponentSelectionChanged,class UActorComponent *)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnComponentSelectionChanged,class UActorComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1086466"></a>

## FSceneOutlinerDragDropPayload::FSceneOutlinerDragDropPayload

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 44 · function

```
FSceneOutlinerDragDropPayload::FSceneOutlinerDragDropPayload(const FDragDropOperation & InOperation=FDragDropOperation ())
```

AST · строки 44–47

```
45 Инициализирует — : SourceOperation(InOperation)
46 Пустое тело функции.
```

<a id="sym-1086467"></a>

## FSceneOutlinerDragDropPayload::FSceneOutlinerDragDropPayload

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 51 · function

```
FSceneOutlinerDragDropPayload::FSceneOutlinerDragDropPayload(const TArray<TreeType> & InDraggedItems,const FDragDropOperation & InOperation=FDragDropOperation ())
```

AST · строки 51–58

```
52 Инициализирует — : SourceOperation(InOperation)
54 Перебор — for (const auto& Item : InDraggedItems)
56   Вызывает DraggedItems.Add(Item)
```

<a id="sym-1086468"></a>

## FSceneOutlinerDragDropPayload::Has

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 62 · function

```
bool FSceneOutlinerDragDropPayload::Has() const
```

AST · строки 62–75

```
64 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : DraggedItems)
66   Если (const auto ItemPtr = Item.Pin())
68     Если (ItemPtr->IsA<TreeType>())
70       Возвращает true
74 Возвращает false
```

<a id="sym-1086469"></a>

## FSceneOutlinerDragDropPayload::Get

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 79 · function

```
TArray<TreeType * > FSceneOutlinerDragDropPayload::Get() const
```

AST · строки 79–93

```
81 Объявляет — TArray<TreeType*> Result;
82 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : DraggedItems)
84   Если (const auto ItemPtr = Item.Pin())
86     Если (TreeType* CastedItem = ItemPtr->CastTo<TreeType>())
88       Вызывает Result.Add(CastedItem)
92 Возвращает Result
```

<a id="sym-1086470"></a>

## FSceneOutlinerDragDropPayload::ForEachItem

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 97 · function

```
void FSceneOutlinerDragDropPayload::ForEachItem(TFunctionRef<void (TreeType &)> Func) const
```

AST · строки 97–109

```
99 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : DraggedItems)
101   Если (const auto ItemPtr = Item.Pin())
103     Если (TreeType* CastedItem = ItemPtr->CastTo<TreeType>())
105       Вызывает Func(*CastedItem)
```

<a id="sym-1086471"></a>

## FSceneOutlinerDragDropPayload::GetData

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 113 · function

```
TArray<DataType> FSceneOutlinerDragDropPayload::GetData(TFunctionRef<bool (TWeakPtr<ISceneOutlinerTreeItem>,DataType &)> Selector) const
```

AST · строки 113–125

```
115 Объявляет — TArray<DataType> Result;
116 Перебор — for (TWeakPtr<ISceneOutlinerTreeItem>& Item : DraggedItems)
118   Объявляет — DataType Data;
119   Если (Selector(Item, Data))
121     Вызывает Result.Add(Data)
124 Возвращает Result
```

<a id="sym-1086472"></a>

## FSceneOutlinerDragValidationInfo::FSceneOutlinerDragValidationInfo

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 144 · function

```
FSceneOutlinerDragValidationInfo::FSceneOutlinerDragValidationInfo(const ESceneOutlinerDropCompatibility InCompatibilityType,const FText InValidationText)
```

AST · строки 144–147

```
145 Инициализирует — : CompatibilityType(InCompatibilityType) , ValidationText(InValidationText)
147 Пустое тело функции.
```

<a id="sym-1086473"></a>

## FSceneOutlinerDragValidationInfo::Invalid

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 150 · function

```
FSceneOutlinerDragValidationInfo FSceneOutlinerDragValidationInfo::Invalid()
```

AST · строки 150–153

```
152 Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText())
```

<a id="sym-1086474"></a>

## FSceneOutlinerDragValidationInfo::IsValid

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 156 · function

```
bool FSceneOutlinerDragValidationInfo::IsValid() const
```

AST · строки 156–170

```
158 Выбор ветви — switch(CompatibilityType)
160   Ветка ESceneOutlinerDropCompatibility::Compatible
161   Ветка ESceneOutlinerDropCompatibility::CompatibleAttach
162   Ветка ESceneOutlinerDropCompatibility::CompatibleGeneric
163   Ветка ESceneOutlinerDropCompatibility::CompatibleMultipleAttach
164   Ветка ESceneOutlinerDropCompatibility::CompatibleDetach
165   Ветка ESceneOutlinerDropCompatibility::CompatibleMultipleDetach
166     Возвращает true
167   Ветка default
168     Возвращает false
```

<a id="sym-1086475"></a>

## FSceneOutlinerDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 176 · prototype

```
FSceneOutlinerDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSceneOutlinerDragDropOp,FCompositeDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1086476"></a>

## FSceneOutlinerDragDropOp::FSceneOutlinerDragDropOp

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 178 · prototype

```
UE_API FSceneOutlinerDragDropOp::FSceneOutlinerDragDropOp()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085429)

<a id="sym-1086477"></a>

## FSceneOutlinerDragDropOp::ResetTooltip

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 182 · function

```
void FSceneOutlinerDragDropOp::ResetTooltip()
```

AST · строки 182–186

```
184 Записывает в OverrideText значение FText()
185 Записывает в OverrideIcon значение nullptr
```

<a id="sym-1086478"></a>

## FSceneOutlinerDragDropOp::SetTooltip

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 188 · function

```
void FSceneOutlinerDragDropOp::SetTooltip(FText InOverrideText,const FSlateBrush * InOverrideIcon)
```

AST · строки 188–192

```
190 Записывает в OverrideText значение InOverrideText
191 Записывает в OverrideIcon значение InOverrideIcon
```

<a id="sym-1086479"></a>

## FSceneOutlinerDragDropOp::GetDefaultDecorator

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 194 · prototype

```
UE_API TSharedPtr<SWidget> FSceneOutlinerDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085432)

<a id="sym-1086480"></a>

## FSceneOutlinerDragDropOp::GetOverrideVisibility

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 198 · prototype

```
UE_API EVisibility FSceneOutlinerDragDropOp::GetOverrideVisibility() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085430)

<a id="sym-1086481"></a>

## FSceneOutlinerDragDropOp::GetDefaultVisibility

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 199 · prototype

```
UE_API EVisibility FSceneOutlinerDragDropOp::GetDefaultVisibility() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085431)

<a id="sym-1086482"></a>

## FSceneOutlinerDragDropOp::GetOverrideText

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 202 · function

```
FText FSceneOutlinerDragDropOp::GetOverrideText() const
```

AST · строки 202–202

```
202 Возвращает OverrideText
```

<a id="sym-1086483"></a>

## FSceneOutlinerDragDropOp::GetOverrideIcon

Source/Editor/SceneOutliner/Public/SceneOutlinerDragDrop.h, строка 205 · function

```
const FSlateBrush * FSceneOutlinerDragDropOp::GetOverrideIcon() const
```

AST · строки 205–205

```
205 Возвращает OverrideIcon
```

<a id="sym-1086484"></a>

## FSceneOutlinerFilterInfo::FSceneOutlinerFilterInfo

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 28 · function

```
FSceneOutlinerFilterInfo::FSceneOutlinerFilterInfo(const FText & InFilterTitle,const FText & InFilterTooltip,bool bInActive,const FCreateSceneOutlinerFilter & InFactory=FCreateSceneOutlinerFilter ())
```

AST · строки 28–33

```
29 Инициализирует — : FilterTitle(InFilterTitle) , FilterTooltip(InFilterTooltip) , bActive(bInActive) , Factory(InFactory)
33 Пустое тело функции.
```

<a id="sym-1086485"></a>

## FSceneOutlinerFilterInfo::InitFilter

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 36 · prototype

```
UE_API void FSceneOutlinerFilterInfo::InitFilter(TSharedPtr<FSceneOutlinerFilters> InFilters)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085473)

Комментарий исходника

```
Initialize and apply a new filter
```

<a id="sym-1086486"></a>

## FSceneOutlinerFilterInfo::AddMenu

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 39 · prototype

```
UE_API void FSceneOutlinerFilterInfo::AddMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085474)

Комментарий исходника

```
Add menu for this filter
```

<a id="sym-1086487"></a>

## FSceneOutlinerFilterInfo::IsFilterActive

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 41 · prototype

```
UE_API bool FSceneOutlinerFilterInfo::IsFilterActive() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085477)

<a id="sym-1086488"></a>

## FSceneOutlinerFilterInfo::DECLARE_EVENT_OneParam

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 43 · prototype

```
FSceneOutlinerFilterInfo::DECLARE_EVENT_OneParam(FSceneOutlinerFilterInfo,FOnToggle,bool)
```

Явное объявление · строки 43–43

```
Объявляет событие. Аргументы объявления — (FSceneOutlinerFilterInfo,FOnToggle,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1086489"></a>

## FSceneOutlinerFilterInfo::OnToggle

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 44 · function

```
FOnToggle & FSceneOutlinerFilterInfo::OnToggle()
```

Границы Ctags · строки 44–44

```
44 Возвращает OnToggleEvent
```

<a id="sym-1086490"></a>

## FSceneOutlinerFilterInfo::ApplyFilter

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 47 · prototype

```
UE_API void FSceneOutlinerFilterInfo::ApplyFilter(bool bActive)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085475)

<a id="sym-1086491"></a>

## FSceneOutlinerFilterInfo::ToggleFilterActive

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 48 · prototype

```
UE_API void FSceneOutlinerFilterInfo::ToggleFilterActive()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085476)

<a id="sym-1086492"></a>

## FSceneOutlinerFilter::DECLARE_DERIVED_EVENT

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 71 · prototype

```
FSceneOutlinerFilter::DECLARE_DERIVED_EVENT(FSceneOutlinerFilter,IFilter<const ISceneOutlinerTreeItem &>::FChangedEvent,FChangedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event that is fired if this filter changes
```

<a id="sym-1086493"></a>

## FSceneOutlinerFilter::OnChanged

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 72 · function

```
FChangedEvent & FSceneOutlinerFilter::OnChanged()
```

Границы Ctags · строки 72–72

```
72 Возвращает ChangedEvent
```

<a id="sym-1086494"></a>

## FSceneOutlinerFilter::FSceneOutlinerFilter

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 83 · function

```
FSceneOutlinerFilter::FSceneOutlinerFilter(EDefaultBehaviour InDefaultBehaviour)
```

AST · строки 83–85

```
84 Инициализирует — : DefaultBehaviour(InDefaultBehaviour)
85 Пустое тело функции.
```

<a id="sym-1086495"></a>

## FSceneOutlinerFilter::PassesFilter

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 92 · function

```
bool FSceneOutlinerFilter::PassesFilter(const ISceneOutlinerTreeItem & InItem) const
```

AST · строки 92–96

```
94 Записывает в bTransientFilterResult значение (DefaultBehaviour == EDefaultBehaviour::Pass)
95 Возвращает bTransientFilterResult
```

<a id="sym-1086496"></a>

## FSceneOutlinerFilter::GetInteractiveState

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 102 · function

```
bool FSceneOutlinerFilter::GetInteractiveState(const ISceneOutlinerTreeItem & InItem) const
```

Возвращает результат PassesFilter с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает PassesFilter(InItem)
```

<a id="sym-1086497"></a>

## TSceneOutlinerFilter::TSceneOutlinerFilter

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 112 · function

```
TSceneOutlinerFilter::TSceneOutlinerFilter(EDefaultBehaviour InDefaultBehaviour)
```

AST · строки 112–114

```
113 Инициализирует — : FSceneOutlinerFilter(InDefaultBehaviour)
114 Пустое тело функции.
```

<a id="sym-1086498"></a>

## TSceneOutlinerFilter::PassesFilter

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 116 · function

```
bool TSceneOutlinerFilter::PassesFilter(const ISceneOutlinerTreeItem & InItem) const
```

AST · строки 116–123

```
118 Если (const T* CastedItem = InItem.CastTo<T>())
120   Возвращает PassesFilterImpl(*CastedItem)
122 Возвращает DefaultBehaviour == EDefaultBehaviour::Pass
```

<a id="sym-1086499"></a>

## TSceneOutlinerFilter::PassesFilterImpl

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 125 · function

```
bool TSceneOutlinerFilter::PassesFilterImpl(const T & InItem) const
```

Результат определяет оператор == для левого операнда DefaultBehaviour и правого операнда EDefaultBehaviour::Pass.

AST · строки 125–128

```
127 Возвращает DefaultBehaviour == EDefaultBehaviour::Pass
```

<a id="sym-1086500"></a>

## TSceneOutlinerFilter::GetInteractiveState

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 130 · function

```
bool TSceneOutlinerFilter::GetInteractiveState(const ISceneOutlinerTreeItem & InItem) const
```

AST · строки 130–137

```
132 Если (const T* CastedItem = InItem.CastTo<T>())
134   Возвращает GetInteractiveStateImpl(*CastedItem)
136 Возвращает DefaultBehaviour == EDefaultBehaviour::Pass
```

<a id="sym-1086501"></a>

## TSceneOutlinerFilter::GetInteractiveStateImpl

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 140 · function

```
bool TSceneOutlinerFilter::GetInteractiveStateImpl(const T & InItem) const
```

Возвращает результат PassesFilterImpl с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает PassesFilterImpl(InItem)
```

<a id="sym-1086502"></a>

## TSceneOutlinerPredicateFilter::TSceneOutlinerPredicateFilter

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 158 · function

```
TSceneOutlinerPredicateFilter::TSceneOutlinerPredicateFilter(TFilterPredicate InFilterPred,FSceneOutlinerFilter::EDefaultBehaviour InDefaultBehaviour,TInteractivePredicate InInteractivePredicate=TInteractivePredicate ())
```

AST · строки 158–162

```
159 Инициализирует — : TSceneOutlinerFilter<T>(InDefaultBehaviour) , FilterPred(InFilterPred) , InteractivePred(InInteractivePredicate)
162 Пустое тело функции.
```

<a id="sym-1086503"></a>

## TSceneOutlinerPredicateFilter::PassesFilterImpl

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 164 · function

```
bool TSceneOutlinerPredicateFilter::PassesFilterImpl(const T & InItem) const
```

Возвращает результат InItem.Filter с аргументами FilterPred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает InItem.Filter(FilterPred)
```

<a id="sym-1086504"></a>

## TSceneOutlinerPredicateFilter::GetInteractiveStateImpl

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 169 · function

```
bool TSceneOutlinerPredicateFilter::GetInteractiveStateImpl(const T & InItem) const
```

AST · строки 169–178

```
171 Если (InteractivePred.IsBound())
173   Возвращает InItem.GetInteractiveState(InteractivePred)
177 Возвращает PassesFilterImpl(InItem)
```

<a id="sym-1086505"></a>

## FSceneOutlinerFilters::Add

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 185 · function

```
int32 FSceneOutlinerFilters::Add(const TSharedPtr<FSceneOutlinerFilter> & Filter)
```

Возвращает результат TFilterCollection::Add с аргументами Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает TFilterCollection::Add(Filter)
```

<a id="sym-1086506"></a>

## FSceneOutlinerFilters::GetInteractiveState

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 191 · function

```
bool FSceneOutlinerFilters::GetInteractiveState(const ISceneOutlinerTreeItem & InItem) const
```

AST · строки 191–202

```
193 Перебор — for (const auto& Filter : ChildFilters)
195   Если (!StaticCastSharedPtr<FSceneOutlinerFilter>(Filter)->GetInteractiveState(InItem))
197     Возвращает false
201 Возвращает true
```

<a id="sym-1086507"></a>

## FSceneOutlinerFilters::AddFilterPredicate

Source/Editor/SceneOutliner/Public/SceneOutlinerFilters.h, строка 206 · function

```
void FSceneOutlinerFilters::AddFilterPredicate(typename T::FFilterPredicate InFilterPred,FSceneOutlinerFilter::EDefaultBehaviour InDefaultBehaviour=FSceneOutlinerFilter::EDefaultBehaviour::Pass,typename T::FInteractivePredicate InInteractivePred=typename T::FInteractivePredicate ())
```

AST · строки 206–209

```
208 Вызывает Add(MakeShareable(new TSceneOutlinerPredicateFilter<T>(InFilterPred, InDefaultBehaviour, InInteractivePred)))
```

<a id="sym-1086508"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/SceneOutliner/Public/SceneOutlinerFwd.h, строка 38 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSceneOutlinerItemPicked,TSharedRef<ISceneOutlinerTreeItem>)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSceneOutlinerItemPicked,TSharedRef<ISceneOutlinerTreeItem>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1086509"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/SceneOutliner/Public/SceneOutlinerFwd.h, строка 40 · prototype

```
DECLARE_DELEGATE_OneParam(FCustomSceneOutlinerDeleteDelegate,const TArray<TWeakPtr<ISceneOutlinerTreeItem>> &)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FCustomSceneOutlinerDeleteDelegate,const TArray<TWeakPtr<ISceneOutlinerTreeItem>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1086510"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/SceneOutliner/Public/SceneOutlinerFwd.h, строка 46 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<FSceneOutlinerFilter>,FCreateSceneOutlinerFilter)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FSceneOutlinerFilter>,FCreateSceneOutlinerFilter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1086511"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/SceneOutlinerFwd.h, строка 49 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<ISceneOutliner>,FSceneOutlinerFactory,FSceneOutlinerInitializationOptions)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<ISceneOutliner>,FSceneOutlinerFactory,FSceneOutlinerInitializationOptions). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1086512"></a>

## FSceneOutlinerGutter::FSceneOutlinerGutter

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 27 · prototype

```
UE_API FSceneOutlinerGutter::FSceneOutlinerGutter(ISceneOutliner & Outliner)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085497)

Комментарий исходника

```
Constructor
```

<a id="sym-1086513"></a>

## FSceneOutlinerGutter::~FSceneOutlinerGutter

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 29 · prototype

```
FSceneOutlinerGutter::~FSceneOutlinerGutter()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1086514"></a>

## FSceneOutlinerGutter::GetID

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 31 · function

```
FName FSceneOutlinerGutter::GetID()
```

Возвращает результат FSceneOutlinerBuiltInColumnTypes::Gutter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает FSceneOutlinerBuiltInColumnTypes::Gutter()
```

<a id="sym-1086515"></a>

## FSceneOutlinerGutter::GetDisplayName

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 33 · function

```
FText FSceneOutlinerGutter::GetDisplayName()
```

Возвращает результат FSceneOutlinerBuiltInColumnTypes::Gutter_Localized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FSceneOutlinerBuiltInColumnTypes::Gutter_Localized()
```

<a id="sym-1086516"></a>

## FSceneOutlinerGutter::GetColumnID

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 37 · prototype

```
UE_API FName FSceneOutlinerGutter::GetColumnID()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085499)

Комментарий исходника

```
-----------------------------------------
ISceneOutlinerColumn Implementation
```

<a id="sym-1086517"></a>

## FSceneOutlinerGutter::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 39 · prototype

```
UE_API SHeaderRow::FColumn::FArguments FSceneOutlinerGutter::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085500)

<a id="sym-1086518"></a>

## FSceneOutlinerGutter::ConstructRowWidget

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 41 · prototype

```
UE_API const TSharedRef<SWidget> FSceneOutlinerGutter::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085501)

<a id="sym-1086519"></a>

## FSceneOutlinerGutter::Tick

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 43 · prototype

```
UE_API void FSceneOutlinerGutter::Tick(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085498)

<a id="sym-1086520"></a>

## FSceneOutlinerGutter::SupportsSorting

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 45 · function

```
bool FSceneOutlinerGutter::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1086521"></a>

## FSceneOutlinerGutter::SortItems

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 47 · prototype

```
UE_API void FSceneOutlinerGutter::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085502)

<a id="sym-1086522"></a>

## FSceneOutlinerGutter::IsItemVisible

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 51 · function

```
bool FSceneOutlinerGutter::IsItemVisible(const ISceneOutlinerTreeItem & Item)
```

Возвращает результат VisibilityCache.GetVisibility с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает VisibilityCache.GetVisibility(Item)
```

<a id="sym-1086523"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 68 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-1086524"></a>

## SVisibilityWidget::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 75 · function

```
SVisibilityWidget::SLATE_BEGIN_ARGS(SVisibilityWidget)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1086525"></a>

## SVisibilityWidget::SLATE_END_ARGS

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 76 · prototype

```
SVisibilityWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1086526"></a>

## SVisibilityWidget::IsEnabled

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 84 · function

```
bool SVisibilityWidget::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-1086527"></a>

## SVisibilityWidget::GetBrush

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 87 · prototype

```
UE_API const FSlateBrush * SVisibilityWidget::GetBrush() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085491)

Комментарий исходника

```
Get the brush for this widget
```

<a id="sym-1086528"></a>

## SVisibilityWidget::OnDragDetected

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 90 · prototype

```
UE_API FReply SVisibilityWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085484)

Комментарий исходника

```
Start a new drag/drop operation for this widget
```

<a id="sym-1086529"></a>

## SVisibilityWidget::OnDragEnter

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 93 · prototype

```
UE_API void SVisibilityWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085485)

Комментарий исходника

```
If a visibility drag drop operation has entered this widget, set its item to the new visibility state
```

<a id="sym-1086530"></a>

## SVisibilityWidget::HandleClick

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 95 · prototype

```
UE_API FReply SVisibilityWidget::HandleClick()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085486)

<a id="sym-1086531"></a>

## SVisibilityWidget::OnMouseButtonDoubleClick

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 97 · prototype

```
UE_API FReply SVisibilityWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085487)

<a id="sym-1086532"></a>

## SVisibilityWidget::OnMouseButtonDown

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 100 · prototype

```
UE_API FReply SVisibilityWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085488)

Комментарий исходника

```
Called when the mouse button is pressed down on this widget
```

<a id="sym-1086533"></a>

## SVisibilityWidget::OnMouseButtonUp

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 103 · prototype

```
UE_API FReply SVisibilityWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085489)

Комментарий исходника

```
Process a mouse up message
```

<a id="sym-1086534"></a>

## SVisibilityWidget::OnMouseCaptureLost

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 106 · prototype

```
UE_API void SVisibilityWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085490)

Комментарий исходника

```
Called when this widget had captured the mouse, but that capture has been revoked for some reason.
```

<a id="sym-1086535"></a>

## SVisibilityWidget::OnSetItemVisibility

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 109 · prototype

```
UE_API void SVisibilityWidget::OnSetItemVisibility(ISceneOutlinerTreeItem & Item,const bool bNewVisibility)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085496)

Комментарий исходника

```
Called when visibility change happens on an Item.
```

<a id="sym-1086536"></a>

## SVisibilityWidget::ShouldPropagateVisibilityChangeOnChildren

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 112 · function

```
bool SVisibilityWidget::ShouldPropagateVisibilityChangeOnChildren() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–112

```
112 Возвращает true
```

<a id="sym-1086537"></a>

## SVisibilityWidget::GetForegroundColor

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 114 · prototype

```
UE_API FSlateColor SVisibilityWidget::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085492)

<a id="sym-1086538"></a>

## SVisibilityWidget::IsVisible

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 117 · prototype

```
UE_API bool SVisibilityWidget::IsVisible(const FSceneOutlinerTreeItemPtr & Item,const TSharedPtr<FSceneOutlinerGutter> & Column)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085493)

Комментарий исходника

```
Check if the specified item is visible
```

<a id="sym-1086539"></a>

## SVisibilityWidget::IsVisible

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 120 · prototype

```
UE_API bool SVisibilityWidget::IsVisible() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085494)

Комментарий исходника

```
Check if our wrapped tree item is visible
```

<a id="sym-1086540"></a>

## SVisibilityWidget::SetIsVisible

Source/Editor/SceneOutliner/Public/SceneOutlinerGutter.h, строка 123 · prototype

```
UE_API void SVisibilityWidget::SetIsVisible(const bool bVisible)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085495)

Комментарий исходника

```
Set the item this widget is responsible for to be hidden or shown
```

<a id="sym-1086541"></a>

## SceneOutliner::FSceneOutlinerHelpers::GetExternalPackageName

Source/Editor/SceneOutliner/Public/SceneOutlinerHelpers.h, строка 17 · prototype

```
UE_API FString SceneOutliner::FSceneOutlinerHelpers::GetExternalPackageName(const ISceneOutlinerTreeItem & TreeItem)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085505)

<a id="sym-1086542"></a>

## SceneOutliner::FSceneOutlinerHelpers::GetExternalPackage

Source/Editor/SceneOutliner/Public/SceneOutlinerHelpers.h, строка 20 · prototype

```
UE_API UPackage * SceneOutliner::FSceneOutlinerHelpers::GetExternalPackage(const ISceneOutlinerTreeItem & TreeItem)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085506)

<a id="sym-1086543"></a>

## SceneOutliner::FSceneOutlinerHelpers::ChooseRepresentingWorld

Source/Editor/SceneOutliner/Public/SceneOutlinerHelpers.h, строка 22 · prototype

```
UE_API void SceneOutliner::FSceneOutlinerHelpers::ChooseRepresentingWorld(TWeakObjectPtr<UWorld> & OutWorld,const TWeakObjectPtr<UWorld> & InSpecifiedWorldToDisplay=nullptr,const TWeakObjectPtr<UWorld> & InUserChosenWorld=nullptr)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085507)

<a id="sym-1086544"></a>

## SceneOutliner::FSceneOutlinerHelpers::GetClassHyperlink

Source/Editor/SceneOutliner/Public/SceneOutlinerHelpers.h, строка 26 · prototype

```
UE_API TSharedPtr<SWidget> SceneOutliner::FSceneOutlinerHelpers::GetClassHyperlink(UObject * InObject)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085508)

<a id="sym-1086545"></a>

## SceneOutliner::FSceneOutlinerHelpers::PopulateExtraSearchStrings

Source/Editor/SceneOutliner/Public/SceneOutlinerHelpers.h, строка 28 · prototype

```
UE_API void SceneOutliner::FSceneOutlinerHelpers::PopulateExtraSearchStrings(const ISceneOutlinerTreeItem & TreeItem,TArray<FString> & OutSearchStrings)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085509)

<a id="sym-1086546"></a>

## SceneOutliner::FSceneOutlinerHelpers::ValidateFolderName

Source/Editor/SceneOutliner/Public/SceneOutlinerHelpers.h, строка 30 · prototype

```
UE_API bool SceneOutliner::FSceneOutlinerHelpers::ValidateFolderName(const FFolder & InFolder,UWorld * World,const FText & InLabel,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085511)

<a id="sym-1086547"></a>

## SceneOutliner::FSceneOutlinerHelpers::RenameFolder

Source/Editor/SceneOutliner/Public/SceneOutlinerHelpers.h, строка 32 · prototype

```
UE_API void SceneOutliner::FSceneOutlinerHelpers::RenameFolder(const FFolder & InFolder,const FText & NewFolderName,UWorld * World)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085510)

<a id="sym-1086548"></a>

## SceneOutliner::FSceneOutlinerHelpers::IsFolderCurrent

Source/Editor/SceneOutliner/Public/SceneOutlinerHelpers.h, строка 34 · prototype

```
UE_API bool SceneOutliner::FSceneOutlinerHelpers::IsFolderCurrent(const FFolder & InFolder,UWorld * World)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085512)

<a id="sym-1086549"></a>

## SceneOutliner::FSceneOutlinerHelpers::GetActorFromOutlinerTreeItem

Source/Editor/SceneOutliner/Public/SceneOutlinerHelpers.h, строка 36 · prototype

```
UE_API TWeakObjectPtr<AActor> SceneOutliner::FSceneOutlinerHelpers::GetActorFromOutlinerTreeItem(const ISceneOutlinerTreeItem & TreeItem,const TSharedPtr<ISceneOutliner> & Outliner)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085513)

<a id="sym-1086550"></a>

## USceneOutlinerMenuContext::USceneOutlinerMenuContext

Source/Editor/SceneOutliner/Public/SceneOutlinerMenuContext.h, строка 18 · function

```
USceneOutlinerMenuContext::USceneOutlinerMenuContext(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–28

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bShowParentTree значение false
22 Записывает в bRepresentingPartitionedWorld значение false
23 Записывает в bRepresentingGameWorld значение false
24 Записывает в NumSelectedItems значение 0
25 Записывает в NumSelectedFolders значение 0
26 Записывает в NumWorldsSelected значение 0
27 Записывает в NumPinnedItems значение 0
```

<a id="sym-1086551"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnActorPicked,AActor *)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActorPicked,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1086552"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnComponentPicked,UActorComponent *)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComponentPicked,UActorComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1086553"></a>

## FSceneOutlinerModule::FSceneOutlinerModule

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 30 · prototype

```
FSceneOutlinerModule::FSceneOutlinerModule()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085530)

<a id="sym-1086554"></a>

## FSceneOutlinerModule::CreateSceneOutliner

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 40 · prototype

```
TSharedRef<ISceneOutliner> FSceneOutlinerModule::CreateSceneOutliner(const FSceneOutlinerInitializationOptions & InitOptions) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085534)

Комментарий исходника

```
Creates a scene outliner widget

@param	InitOptions						Programmer-driven configuration for this widget instance
@param	OutlinerModeFactory				Factory delegate used to create the outliner mode

@return	New scene outliner widget
```

<a id="sym-1086555"></a>

## FSceneOutlinerModule::CreateActorPicker

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 46 · prototype

```
TSharedRef<ISceneOutliner> FSceneOutlinerModule::CreateActorPicker(const FSceneOutlinerInitializationOptions & InInitOptions,const FOnActorPicked & OnActorPickedDelegate,TWeakObjectPtr<UWorld> SpecifiedWorld=nullptr,bool bHideLevelInstanceHierarchy=true) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085535)

Комментарий исходника

```
Creates an actor picker widget. Calls the OnActorPickedDelegate when an item is selected.
```

<a id="sym-1086556"></a>

## FSceneOutlinerModule::CreateComponentPicker

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 52 · prototype

```
TSharedRef<ISceneOutliner> FSceneOutlinerModule::CreateComponentPicker(const FSceneOutlinerInitializationOptions & InInitOptions,const FOnComponentPicked & OnComponentPickedDelegate,TWeakObjectPtr<UWorld> SpecifiedWorld=nullptr) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085538)

Комментарий исходника

```
Creates a component picker widget. Calls the OnComponentPickedDelegate when an item is selected.
```

<a id="sym-1086557"></a>

## FSceneOutlinerModule::CreateActorBrowser

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 58 · prototype

```
TSharedRef<ISceneOutliner> FSceneOutlinerModule::CreateActorBrowser(const FSceneOutlinerInitializationOptions & InInitOptions,TWeakObjectPtr<UWorld> SpecifiedWorld=nullptr) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085541)

Комментарий исходника

```
Creates an actor browser widget (also known as a World Outliner).
```

<a id="sym-1086558"></a>

## FSceneOutlinerModule::RegisterCustomSceneOutlinerFactory

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 64 · prototype

```
UE_INTERNAL void FSceneOutlinerModule::RegisterCustomSceneOutlinerFactory(FName ID,FSceneOutlinerFactory InOutlinerFactory)
```

Комментарий исходника

```
Register a factory to create a custom Scene Outliner
```

<a id="sym-1086559"></a>

## FSceneOutlinerModule::UnregisterCustomSceneOutlinerFactory

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 67 · prototype

```
UE_INTERNAL void FSceneOutlinerModule::UnregisterCustomSceneOutlinerFactory(FName ID)
```

Комментарий исходника

```
Unregister a factory to create a custom Scene Outliner
```

<a id="sym-1086560"></a>

## FSceneOutlinerModule::CreateCustomRegisteredOutliner

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 70 · prototype

```
UE_INTERNAL TSharedPtr<ISceneOutliner> FSceneOutlinerModule::CreateCustomRegisteredOutliner(FName ID,FSceneOutlinerInitializationOptions InInitOptions)
```

Комментарий исходника

```
Try to create a custom scene outliner using a registered factory (nullptr if ID was not registered)
```

<a id="sym-1086561"></a>

## FSceneOutlinerModule::IsCustomSceneOutlinerFactoryRegistered

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 73 · prototype

```
UE_INTERNAL bool FSceneOutlinerModule::IsCustomSceneOutlinerFactoryRegistered(FName ID)
```

Комментарий исходника

```
Check if a custom scene outliner factory is registered with the given ID
```

<a id="sym-1086562"></a>

## FSceneOutlinerModule::CreateActorBrowserColumns

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 78 · prototype

```
void FSceneOutlinerModule::CreateActorBrowserColumns(FSceneOutlinerInitializationOptions & InInitOptions,UWorld * InWorld=nullptr) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085547)

Комментарий исходника

```
Add the columns present in the level editor's Outliner (Actor Browser) to the given init options
 @param InWorld The world the Outliner initialized by InInitOptions will look it, defaults to the level editor's world if nullptr
```

<a id="sym-1086563"></a>

## FSceneOutlinerModule::GetColumnPermissionList

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 81 · function

```
TSharedRef<FNamePermissionList> & FSceneOutlinerModule::GetColumnPermissionList()
```

Границы Ctags · строки 81–81

```
81 Возвращает ColumnPermissionList
```

<a id="sym-1086564"></a>

## FSceneOutlinerModule::DECLARE_MULTICAST_DELEGATE

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 84 · prototype

```
FSceneOutlinerModule::DECLARE_MULTICAST_DELEGATE(FOnColumnPermissionListChanged)
```

Явное объявление · строки 84–84

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnColumnPermissionListChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1086565"></a>

## FSceneOutlinerModule::OnColumnPermissionListChanged

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 85 · function

```
FOnColumnPermissionListChanged & FSceneOutlinerModule::OnColumnPermissionListChanged()
```

Границы Ctags · строки 85–85

```
85 Возвращает ColumnPermissionListChanged
```

<a id="sym-1086566"></a>

## FSceneOutlinerModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 88 · prototype

```
FSceneOutlinerModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCreateActorBrowserColumns,FSceneOutlinerInitializationOptions &,UWorld *)
```

Явное объявление · строки 88–88

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCreateActorBrowserColumns,FSceneOutlinerInitializationOptions &,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1086567"></a>

## FSceneOutlinerModule::OnCreateActorBrowserColumns

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 89 · function

```
FOnCreateActorBrowserColumns & FSceneOutlinerModule::OnCreateActorBrowserColumns()
```

Границы Ctags · строки 89–89

```
89 Возвращает CreateActorBrowserColumnsDelegate
```

<a id="sym-1086568"></a>

## FSceneOutlinerModule::RegisterColumnType

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 94 · function

```
void FSceneOutlinerModule::RegisterColumnType()
```

AST · строки 94–105

```
96 Объявляет — auto ID = T::GetID();
97 Если ( !ColumnMap.Contains( ID ) )
99   Объявляет — auto CreateColumn = []( ISceneOutliner& Outliner ){ return TSharedRef< ISceneOutlinerColumn >( MakeShareable( new T(Outliner) ) ); };
103   Вызывает ColumnMap.Add( ID, FCreateSceneOutlinerColumn::CreateStatic( CreateColumn ) )
```

<a id="sym-1086569"></a>

## FSceneOutlinerModule::RegisterColumnType::__anon8fe63a140102

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 99 · function

```
FSceneOutlinerModule::RegisterColumnType::__anon8fe63a140102( ISceneOutliner& Outliner )
```

Лямбда AST · строки 99–101

```
99 Захват лямбды — []
100 Возвращает TSharedRef< ISceneOutlinerColumn >( MakeShareable( new T(Outliner) ) )
```

<a id="sym-1086570"></a>

## FSceneOutlinerModule::RegisterDefaultColumnType

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 109 · function

```
void FSceneOutlinerModule::RegisterDefaultColumnType(FSceneOutlinerColumnInfo InColumnInfo)
```

AST · строки 109–121

```
111 Объявляет — auto ID = T::GetID();
112 Если ( !ColumnMap.Contains( ID ) )
114   Объявляет — auto CreateColumn = []( ISceneOutliner& Outliner ){ return TSharedRef< ISceneOutlinerColumn >( MakeShareable( new T(Outliner) ) ); };
118   Вызывает ColumnMap.Add( ID, FCreateSceneOutlinerColumn::CreateStatic( CreateColumn ) )
119   Вызывает DefaultColumnMap.Add( ID, InColumnInfo)
```

<a id="sym-1086571"></a>

## FSceneOutlinerModule::RegisterDefaultColumnType::__anon8fe63a140202

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 114 · function

```
FSceneOutlinerModule::RegisterDefaultColumnType::__anon8fe63a140202( ISceneOutliner& Outliner )
```

Лямбда AST · строки 114–116

```
114 Захват лямбды — []
115 Возвращает TSharedRef< ISceneOutlinerColumn >( MakeShareable( new T(Outliner) ) )
```

<a id="sym-1086572"></a>

## FSceneOutlinerModule::UnRegisterColumnType

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 125 · function

```
void FSceneOutlinerModule::UnRegisterColumnType()
```

AST · строки 125–129

```
127 Вызывает ColumnMap.Remove( T::GetID() )
128 Вызывает DefaultColumnMap.Remove( T::GetID() )
```

<a id="sym-1086573"></a>

## FSceneOutlinerModule::FactoryColumn

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 132 · function

```
TSharedPtr<ISceneOutlinerColumn> FSceneOutlinerModule::FactoryColumn(FName ID,ISceneOutliner & Outliner) const
```

AST · строки 132–140

```
134 Если ( auto* Factory = ColumnMap.Find( ID ) )
136   Возвращает Factory->Execute(Outliner)
139 Возвращает nullptr
```

<a id="sym-1086574"></a>

## FSceneOutlinerModule::CreateActorInfoColumns

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 142 · prototype

```
void FSceneOutlinerModule::CreateActorInfoColumns(FSceneOutlinerInitializationOptions & InInitOptions,UWorld * WorldPtr=nullptr) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085548)

<a id="sym-1086575"></a>

## FSceneOutlinerModule::StartupModule

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 167 · prototype

```
void FSceneOutlinerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085532)

<a id="sym-1086576"></a>

## FSceneOutlinerModule::ShutdownModule

Source/Editor/SceneOutliner/Public/SceneOutlinerModule.h, строка 168 · prototype

```
void FSceneOutlinerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085533)

<a id="sym-1086577"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 21 · prototype

```
DECLARE_DELEGATE_TwoParams(FSceneOutlinerModifyContextMenu,FName &,FToolMenuContext &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FSceneOutlinerModifyContextMenu,FName &,FToolMenuContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1086578"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 24 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(ISceneOutlinerMode *,FCreateSceneOutlinerMode,SSceneOutliner *)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (ISceneOutlinerMode *,FCreateSceneOutlinerMode,SSceneOutliner *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1086579"></a>

## FSceneOutlinerColumnInfo::FSceneOutlinerColumnInfo

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 78 · function

```
FSceneOutlinerColumnInfo::FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility InVisibility,uint8 InPriorityIndex,const FCreateSceneOutlinerColumn & InFactory=FCreateSceneOutlinerColumn (),bool inCanBeHidden=true,TOptional<float> InFillSize=TOptional<float> (),TAttribute<FText> InColumnLabel=TAttribute<FText> (),EHeaderComboVisibility InHeaderComboVisibility=EHeaderComboVisibility::OnHover,FOnGetContent InOnGetMenuContent=FOnGetContent ())
```

AST · строки 78–86

```
82 Инициализирует — : Visibility(InVisibility), PriorityIndex(InPriorityIndex), bCanBeHidden(inCanBeHidden) , Factory(InFactory), FillSize(InFillSize), ColumnLabel(InColumnLabel) , HeaderComboVisibility(InHeaderComboVisibility), OnGetHeaderContextMenuContent(InOnGetMenuContent)
85 Пустое тело функции.
```

<a id="sym-1086580"></a>

## FSceneOutlinerColumnInfo::FSceneOutlinerColumnInfo

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 88 · function

```
FSceneOutlinerColumnInfo::FSceneOutlinerColumnInfo()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1086581"></a>

## FSceneOutlinerColumnInfo::FSceneOutlinerColumnInfo

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 90 · function

```
FSceneOutlinerColumnInfo::FSceneOutlinerColumnInfo(const FSceneOutlinerColumnInfo & InColumnInfo)
```

AST · строки 90–96

```
91 Инициализирует — : Visibility(InColumnInfo.Visibility), PriorityIndex(InColumnInfo.PriorityIndex) , bCanBeHidden(InColumnInfo.bCanBeHidden), Factory(InColumnInfo.Factory) , FillSize(InColumnInfo.FillSize), ColumnLabel(InColumnInfo.ColumnLabel) , HeaderComboVisibility(InColumnInfo.HeaderComboVisibility) , OnGetHeaderContextMenuContent(InColumnInfo.OnGetHeaderContextMenuContent)
96 Пустое тело функции.
```

<a id="sym-1086582"></a>

## FSharedSceneOutlinerData::FSharedSceneOutlinerData

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 134 · function

```
FSharedSceneOutlinerData::FSharedSceneOutlinerData()
```

AST · строки 134–138

```
135 Инициализирует — : bShowParentTree( true ) , bOnlyShowFolders( false ) , bShowTransient( false )
138 Пустое тело функции.
```

<a id="sym-1086583"></a>

## FSharedSceneOutlinerData::UseDefaultColumns

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 141 · prototype

```
UE_API void FSharedSceneOutlinerData::UseDefaultColumns()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085619)

Комментарий исходника

```
Set up a default array of columns for this outliner
```

<a id="sym-1086584"></a>

## FSceneOutlinerInitializationOptions::FSceneOutlinerInitializationOptions

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 213 · function

```
FSceneOutlinerInitializationOptions::FSceneOutlinerInitializationOptions()
```

AST · строки 213–223

```
214 Инициализирует — : bShowHeaderRow( true ) , bCanSelectGeneratedColumns( true ) , bShowSearchBox( true ) , bFocusSearchBoxWhenOpened( false ) , bShowCreateNewFolder( true ) , Filters( new FSceneOutlinerFilters ) , ModeFactory() , OutlinerIdentifier(NAME_None) , PrimaryColumnName(FSceneOutlinerBuiltInColumnTypes::Label())
223 Пустое тело функции.
```

<a id="sym-1086585"></a>

## FSceneOutlinerDefaultTreeItemMetrics::RowHeight

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 229 · function

```
int32 FSceneOutlinerDefaultTreeItemMetrics::RowHeight()
```

AST · строки 229–229

```
229 Возвращает 20
```

<a id="sym-1086586"></a>

## FSceneOutlinerDefaultTreeItemMetrics::IconSize

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 230 · function

```
int32 FSceneOutlinerDefaultTreeItemMetrics::IconSize()
```

AST · строки 230–230

```
230 Возвращает 16
```

<a id="sym-1086587"></a>

## FSceneOutlinerDefaultTreeItemMetrics::IconPadding

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 231 · function

```
FMargin FSceneOutlinerDefaultTreeItemMetrics::IconPadding()
```

Возвращает результат FMargin с аргументами 0.f, 1.f, 6.f, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает FMargin(0.f, 1.f, 6.f, 1.f)
```

<a id="sym-1086588"></a>

## FSceneOutlinerVisibilityCache::RecurseChildren

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 241 · prototype

```
UE_API bool FSceneOutlinerVisibilityCache::RecurseChildren(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085478)

Комментарий исходника

```
Get an item's visibility based on its children
```

<a id="sym-1086589"></a>

## FSceneOutlinerVisibilityCache::GetVisibility

Source/Editor/SceneOutliner/Public/SceneOutlinerPublicTypes.h, строка 243 · prototype

```
UE_API bool FSceneOutlinerVisibilityCache::GetVisibility(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085479)

<a id="sym-1086590"></a>

## FSceneOutlinerSCCHandler::FSceneOutlinerSCCHandler

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 14 · prototype

```
FSceneOutlinerSCCHandler::FSceneOutlinerSCCHandler()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085594)

<a id="sym-1086591"></a>

## FSceneOutlinerSCCHandler::~FSceneOutlinerSCCHandler

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 15 · prototype

```
FSceneOutlinerSCCHandler::~FSceneOutlinerSCCHandler()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085595)

<a id="sym-1086592"></a>

## FSceneOutlinerSCCHandler::AddSourceControlMenuOptions

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 17 · prototype

```
bool FSceneOutlinerSCCHandler::AddSourceControlMenuOptions(UToolMenu * Menu,TArray<FSceneOutlinerTreeItemPtr> InSelectedItems)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085597)

<a id="sym-1086593"></a>

## FSceneOutlinerSCCHandler::GetItemSourceControl

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 19 · prototype

```
TSharedPtr<FSceneOutlinerTreeItemSCC> FSceneOutlinerSCCHandler::GetItemSourceControl(const FSceneOutlinerTreeItemPtr & InItem) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085596)

<a id="sym-1086594"></a>

## FSceneOutlinerSCCHandler::AllowExecuteSourceControlRevert

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 23 · prototype

```
bool FSceneOutlinerSCCHandler::AllowExecuteSourceControlRevert() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085598)

<a id="sym-1086595"></a>

## FSceneOutlinerSCCHandler::AllowExecuteSourceControlRevertUnsaved

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 24 · prototype

```
bool FSceneOutlinerSCCHandler::AllowExecuteSourceControlRevertUnsaved() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085599)

<a id="sym-1086596"></a>

## FSceneOutlinerSCCHandler::CanExecuteSourceControlActions

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 25 · prototype

```
bool FSceneOutlinerSCCHandler::CanExecuteSourceControlActions() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085600)

<a id="sym-1086597"></a>

## FSceneOutlinerSCCHandler::CacheCanExecuteVars

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 26 · prototype

```
void FSceneOutlinerSCCHandler::CacheCanExecuteVars()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085601)

<a id="sym-1086598"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCC

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 27 · prototype

```
bool FSceneOutlinerSCCHandler::CanExecuteSCC() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085602)

<a id="sym-1086599"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCCheckOut

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 28 · prototype

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCCheckOut() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085603)

<a id="sym-1086600"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCCheckIn

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 29 · prototype

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCCheckIn() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085604)

<a id="sym-1086601"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCRevert

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 30 · prototype

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCRevert() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085605)

<a id="sym-1086602"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCHistory

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 31 · prototype

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCHistory() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085606)

<a id="sym-1086603"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCRefresh

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 32 · prototype

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCRefresh() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085607)

<a id="sym-1086604"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCShowInChangelist

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 33 · prototype

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCShowInChangelist() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085608)

<a id="sym-1086605"></a>

## FSceneOutlinerSCCHandler::FillSourceControlSubMenu

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 34 · prototype

```
void FSceneOutlinerSCCHandler::FillSourceControlSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085609)

<a id="sym-1086606"></a>

## FSceneOutlinerSCCHandler::GetSelectedPackageNames

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 35 · prototype

```
void FSceneOutlinerSCCHandler::GetSelectedPackageNames(TArray<FString> & OutPackageNames) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085610)

<a id="sym-1086607"></a>

## FSceneOutlinerSCCHandler::GetSelectedPackages

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 36 · prototype

```
void FSceneOutlinerSCCHandler::GetSelectedPackages(TArray<UPackage * > & OutPackages) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085611)

<a id="sym-1086608"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCRefresh

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 37 · prototype

```
void FSceneOutlinerSCCHandler::ExecuteSCCRefresh()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085613)

<a id="sym-1086609"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCCheckOut

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 38 · prototype

```
void FSceneOutlinerSCCHandler::ExecuteSCCCheckOut()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085614)

<a id="sym-1086610"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCCheckIn

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 39 · prototype

```
void FSceneOutlinerSCCHandler::ExecuteSCCCheckIn()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085615)

<a id="sym-1086611"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCRevert

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 40 · prototype

```
void FSceneOutlinerSCCHandler::ExecuteSCCRevert()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085616)

<a id="sym-1086612"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCHistory

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 41 · prototype

```
void FSceneOutlinerSCCHandler::ExecuteSCCHistory()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085617)

<a id="sym-1086613"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCShowInChangelist

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 42 · prototype

```
void FSceneOutlinerSCCHandler::ExecuteSCCShowInChangelist()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085612)

<a id="sym-1086614"></a>

## FSceneOutlinerSCCHandler::OnMapChanged

Source/Editor/SceneOutliner/Public/SceneOutlinerSCCHandler.h, строка 44 · prototype

```
void FSceneOutlinerSCCHandler::OnMapChanged(UWorld * InWorld,EMapChangeType MapChangedType)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085618)

<a id="sym-1086615"></a>

## FSceneOutlinerSourceControlColumn::FSceneOutlinerSourceControlColumn

Source/Editor/SceneOutliner/Public/SceneOutlinerSourceControlColumn.h, строка 21 · function

```
FSceneOutlinerSourceControlColumn::FSceneOutlinerSourceControlColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 21–21

```
21 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
21 Пустое тело функции.
```

<a id="sym-1086616"></a>

## FSceneOutlinerSourceControlColumn::~FSceneOutlinerSourceControlColumn

Source/Editor/SceneOutliner/Public/SceneOutlinerSourceControlColumn.h, строка 23 · prototype

```
FSceneOutlinerSourceControlColumn::~FSceneOutlinerSourceControlColumn()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1086617"></a>

## FSceneOutlinerSourceControlColumn::GetID

Source/Editor/SceneOutliner/Public/SceneOutlinerSourceControlColumn.h, строка 25 · function

```
FName FSceneOutlinerSourceControlColumn::GetID()
```

Возвращает результат FSceneOutlinerBuiltInColumnTypes::SourceControl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает FSceneOutlinerBuiltInColumnTypes::SourceControl()
```

<a id="sym-1086618"></a>

## FSceneOutlinerSourceControlColumn::GetDisplayName

Source/Editor/SceneOutliner/Public/SceneOutlinerSourceControlColumn.h, строка 27 · function

```
FText FSceneOutlinerSourceControlColumn::GetDisplayName()
```

Возвращает результат FSceneOutlinerBuiltInColumnTypes::SourceControl_Localized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FSceneOutlinerBuiltInColumnTypes::SourceControl_Localized()
```

<a id="sym-1086619"></a>

## FSceneOutlinerSourceControlColumn::GetColumnID

Source/Editor/SceneOutliner/Public/SceneOutlinerSourceControlColumn.h, строка 32 · prototype

```
UE_API FName FSceneOutlinerSourceControlColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085622)

<a id="sym-1086620"></a>

## FSceneOutlinerSourceControlColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Public/SceneOutlinerSourceControlColumn.h, строка 34 · prototype

```
UE_API SHeaderRow::FColumn::FArguments FSceneOutlinerSourceControlColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085623)

<a id="sym-1086621"></a>

## FSceneOutlinerSourceControlColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Public/SceneOutlinerSourceControlColumn.h, строка 36 · prototype

```
UE_API const TSharedRef<SWidget> FSceneOutlinerSourceControlColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085624)

<a id="sym-1086622"></a>

## FSceneOutlinerSourceControlColumn::SupportsSorting

Source/Editor/SceneOutliner/Public/SceneOutlinerSourceControlColumn.h, строка 38 · function

```
bool FSceneOutlinerSourceControlColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-1086623"></a>

## FSceneOutlinerSourceControlColumn::GetHeaderIconBadge

Source/Editor/SceneOutliner/Public/SceneOutlinerSourceControlColumn.h, строка 43 · prototype

```
UE_API const FSlateBrush * FSceneOutlinerSourceControlColumn::GetHeaderIconBadge() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085625)

<a id="sym-1086624"></a>

## FFolderKey::FFolderKey

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 16 · function

```
FFolderKey::FFolderKey(const FName & InPath,const FFolder::FRootObject & InRootObject)
```

AST · строки 16–19

```
17 Инициализирует — : Path(InPath) , RootObjectKey(InRootObject)
19 Пустое тело функции.
```

<a id="sym-1086625"></a>

## FFolderKey::operator ==

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 21 · function

```
bool FFolderKey::operator ==(const FFolderKey & InOther) const
```

AST · строки 21–24

```
23 Возвращает (Path == InOther.Path) && (RootObjectKey == InOther.RootObjectKey)
```

<a id="sym-1086626"></a>

## GetTypeHash

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 30 · function

```
uint32 GetTypeHash(FFolderKey Key)
```

AST · строки 30–33

```
32 Возвращает HashCombineFast(GetTypeHash(Key.Path), GetTypeHash(Key.RootObjectKey))
```

<a id="sym-1086627"></a>

## FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 44 · function

```
FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID()
```

AST · строки 44–44

```
44 Инициализирует — : Type(EType::Null), CachedHash(0)
44 Пустое тело функции.
```

<a id="sym-1086628"></a>

## FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 47 · function

```
FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID(const UObject * InObject)
```

AST · строки 47–52

```
47 Инициализирует — : Type(EType::Object)
49 Вызывает check(InObject)
50 Операция — new (Data) FObjectKey(InObject)
51 Записывает в CachedHash значение CalculateTypeHash()
```

<a id="sym-1086629"></a>

## FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 53 · function

```
FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID(const FObjectKey & InKey)
```

AST · строки 53–57

```
53 Инициализирует — : Type(EType::Object)
55 Операция — new (Data) FObjectKey(InKey)
56 Записывает в CachedHash значение CalculateTypeHash()
```

<a id="sym-1086630"></a>

## FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 60 · function

```
FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID(const FFolderKey & InKey)
```

AST · строки 60–64

```
60 Инициализирует — : Type(EType::Folder)
62 Операция — new (Data) FFolderKey(InKey)
63 Записывает в CachedHash значение CalculateTypeHash()
```

<a id="sym-1086631"></a>

## FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 66 · function

```
FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID(const FFolder & InFolder)
```

AST · строки 66–68

```
67 Инициализирует — : FSceneOutlinerTreeItemID(FFolderKey(InFolder.GetPath(), InFolder.GetRootObject()))
68 Пустое тело функции.
```

<a id="sym-1086632"></a>

## FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 71 · function

```
FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID(const FUniqueID & CustomID)
```

AST · строки 71–75

```
71 Инициализирует — : Type(EType::UniqueID)
73 Операция — new (Data) FUniqueID(CustomID)
74 Записывает в CachedHash значение CalculateTypeHash()
```

<a id="sym-1086633"></a>

## FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 77 · function

```
FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID(const FGuid & InGuid)
```

AST · строки 77–81

```
77 Инициализирует — : Type(EType::Guid)
79 Операция — new (Data) FGuid(InGuid)
80 Записывает в CachedHash значение CalculateTypeHash()
```

<a id="sym-1086634"></a>

## FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 84 · function

```
FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID(const FSceneOutlinerTreeItemID & Other)
```

AST · строки 84–87

```
86 Записывает в *this значение Other
```

<a id="sym-1086635"></a>

## FSceneOutlinerTreeItemID::operator =

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 88 · function

```
FSceneOutlinerTreeItemID & FSceneOutlinerTreeItemID::operator =(const FSceneOutlinerTreeItemID & Other)
```

Границы Ctags · строки 88–102

```
90 Записывает в Type значение Other.Type
91 Выбор ветви — switch(Type)
93   Ветка EType::Object
93     Операция — new (Data) FObjectKey(Other.GetAsObjectKey())
93     Выходит из ближайшего цикла или switch — break;
94   Ветка EType::Folder
94     Операция — new (Data) FFolderKey(Other.GetAsFolderRef())
94     Выходит из ближайшего цикла или switch — break;
95   Ветка EType::Guid
95     Операция — new (Data) FGuid(Other.GetAsGuid())
95     Выходит из ближайшего цикла или switch — break;
96   Ветка EType::UniqueID
96     Операция — new (Data) FUniqueID(Other.GetAsHash())
96     Выходит из ближайшего цикла или switch — break;
97   Ветка default
97     Выходит из ближайшего цикла или switch — break;
100 Записывает в CachedHash значение CalculateTypeHash()
101 Возвращает *this
```

<a id="sym-1086636"></a>

## FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 105 · function

```
FSceneOutlinerTreeItemID::FSceneOutlinerTreeItemID(FSceneOutlinerTreeItemID && Other)
```

AST · строки 105–108

```
107 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1086637"></a>

## FSceneOutlinerTreeItemID::operator =

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 109 · function

```
FSceneOutlinerTreeItemID & FSceneOutlinerTreeItemID::operator =(FSceneOutlinerTreeItemID && Other)
```

Границы Ctags · строки 109–113

```
111 Вызывает Swap(*this, Other)
112 Возвращает *this
```

<a id="sym-1086638"></a>

## FSceneOutlinerTreeItemID::~FSceneOutlinerTreeItemID

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 115 · function

```
FSceneOutlinerTreeItemID::~FSceneOutlinerTreeItemID()
```

AST · строки 115–125

```
117 Выбор ветви — switch(Type)
119   Ветка EType::Object
119     Вызывает GetAsObjectKey().~FObjectKey()
119     Выходит из ближайшего цикла или switch — break;
120   Ветка EType::Folder
120     Вызывает GetAsFolderRef().~FFolderKey()
120     Выходит из ближайшего цикла или switch — break;
121   Ветка EType::Guid
121     Вызывает GetAsGuid().~FGuid()
121     Выходит из ближайшего цикла или switch — break;
122   Ветка EType::UniqueID
122     Выходит из ближайшего цикла или switch — break;
123   Ветка default
123     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1086639"></a>

## FSceneOutlinerTreeItemID::operator ==

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 127 · function

```
bool FSceneOutlinerTreeItemID::operator ==(const FSceneOutlinerTreeItemID & Other) const
```

AST · строки 127–130

```
129 Возвращает Type == Other.Type && CachedHash == Other.CachedHash && Compare(Other)
```

<a id="sym-1086640"></a>

## FSceneOutlinerTreeItemID::operator !=

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 131 · function

```
bool FSceneOutlinerTreeItemID::operator !=(const FSceneOutlinerTreeItemID & Other) const
```

AST · строки 131–134

```
133 Возвращает Type != Other.Type || CachedHash != Other.CachedHash || !Compare(Other)
```

<a id="sym-1086641"></a>

## FSceneOutlinerTreeItemID::CalculateTypeHash

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 136 · function

```
uint32 FSceneOutlinerTreeItemID::CalculateTypeHash() const
```

AST · строки 136–149

```
138 Объявляет — uint32 Hash = 0;
139 Выбор ветви — switch(Type)
141   Ветка EType::Object
141     Записывает в Hash значение GetTypeHash(GetAsObjectKey())
141     Выходит из ближайшего цикла или switch — break;
142   Ветка EType::Folder
142     Записывает в Hash значение GetTypeHash(GetAsFolderRef())
142     Выходит из ближайшего цикла или switch — break;
143   Ветка EType::Guid
143     Записывает в Hash значение GetTypeHash(GetAsGuid())
143     Выходит из ближайшего цикла или switch — break;
144   Ветка EType::UniqueID
144     Записывает в Hash значение GetTypeHash(GetAsHash())
144     Выходит из ближайшего цикла или switch — break;
145   Ветка default
145     Выходит из ближайшего цикла или switch — break;
148 Возвращает HashCombineFast((uint8)Type, Hash)
```

<a id="sym-1086642"></a>

## GetTypeHash

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 151 · function

```
uint32 GetTypeHash(const FSceneOutlinerTreeItemID & ItemID)
```

AST · строки 151–154

```
153 Возвращает ItemID.CachedHash
```

<a id="sym-1086643"></a>

## FSceneOutlinerTreeItemID::GetAsObjectKey

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 158 · function

```
FObjectKey & FSceneOutlinerTreeItemID::GetAsObjectKey() const
```

Границы Ctags · строки 158–158

```
158 Возвращает *reinterpret_cast<FObjectKey*>(Data)
```

<a id="sym-1086644"></a>

## FSceneOutlinerTreeItemID::GetAsFolderRef

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 159 · function

```
FFolderKey & FSceneOutlinerTreeItemID::GetAsFolderRef() const
```

Границы Ctags · строки 159–159

```
159 Возвращает *reinterpret_cast<FFolderKey*>(Data)
```

<a id="sym-1086645"></a>

## FSceneOutlinerTreeItemID::GetAsGuid

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 160 · function

```
FGuid & FSceneOutlinerTreeItemID::GetAsGuid() const
```

Границы Ctags · строки 160–160

```
160 Возвращает *reinterpret_cast<FGuid*>(Data)
```

<a id="sym-1086646"></a>

## FSceneOutlinerTreeItemID::GetAsHash

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 161 · function

```
FUniqueID & FSceneOutlinerTreeItemID::GetAsHash() const
```

Границы Ctags · строки 161–161

```
161 Возвращает *reinterpret_cast<FUniqueID*>(Data)
```

<a id="sym-1086647"></a>

## FSceneOutlinerTreeItemID::Compare

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 164 · function

```
bool FSceneOutlinerTreeItemID::Compare(const FSceneOutlinerTreeItemID & Other) const
```

AST · строки 164–175

```
166 Выбор ветви — switch(Type)
168   Ветка EType::Object
168     Возвращает GetAsObjectKey() == Other.GetAsObjectKey()
169   Ветка EType::Folder
169     Возвращает GetAsFolderRef() == Other.GetAsFolderRef()
170   Ветка EType::Guid
170     Возвращает GetAsGuid() == Other.GetAsGuid()
171   Ветка EType::UniqueID
171     Возвращает GetAsHash() == Other.GetAsHash()
172   Ветка EType::Null
172     Возвращает true
173   Ветка default
173     Вызывает check(false)
173     Возвращает false
```

<a id="sym-1086648"></a>

## FSceneOutlinerTreeItemType::FSceneOutlinerTreeItemType

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 187 · function

```
FSceneOutlinerTreeItemType::FSceneOutlinerTreeItemType(const FSceneOutlinerTreeItemType * Parent=nullptr)
```

AST · строки 187–187

```
187 Инициализирует — : ID(++NextUniqueID), ParentType(Parent)
187 Пустое тело функции.
```

<a id="sym-1086649"></a>

## FSceneOutlinerTreeItemType::operator ==

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 189 · function

```
bool FSceneOutlinerTreeItemType::operator ==(const FSceneOutlinerTreeItemType & Other) const
```

AST · строки 189–192

```
191 Возвращает ID == Other.ID || (ParentType != nullptr && *ParentType == Other)
```

<a id="sym-1086650"></a>

## FSceneOutlinerTreeItemType::IsA

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 194 · function

```
bool FSceneOutlinerTreeItemType::IsA(const FSceneOutlinerTreeItemType & Other) const
```

AST · строки 194–197

```
196 Возвращает (ID == Other.ID) || (ParentType && ParentType->IsA(Other))
```

<a id="sym-1086651"></a>

## GetTypeHash

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 199 · function

```
uint32 GetTypeHash(const FSceneOutlinerTreeItemType & Type)
```

AST · строки 199–202

```
201 Возвращает Type.ID
```

<a id="sym-1086652"></a>

## FSceneOutlinerCommonLabelData::GetForegroundColor

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 215 · prototype

```
UE_API TOptional<FLinearColor> FSceneOutlinerCommonLabelData::GetForegroundColor(TWeakPtr<ISceneOutliner> WeakSceneOutliner,const ISceneOutlinerTreeItem & TreeItem)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085626)

<a id="sym-1086653"></a>

## FSceneOutlinerCommonLabelData::GetForegroundColor

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 217 · prototype

```
UE_API TOptional<FLinearColor> FSceneOutlinerCommonLabelData::GetForegroundColor(const ISceneOutlinerTreeItem & TreeItem) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085627)

<a id="sym-1086654"></a>

## FSceneOutlinerCommonLabelData::CanExecuteRenameRequest

Source/Editor/SceneOutliner/Public/SceneOutlinerStandaloneTypes.h, строка 219 · prototype

```
UE_API bool FSceneOutlinerCommonLabelData::CanExecuteRenameRequest(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085628)

<a id="sym-1086655"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/SceneOutlinerTextInfoColumn.h, строка 20 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FString,FGetTextForItem,const ISceneOutlinerTreeItem &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FGetTextForItem,const ISceneOutlinerTreeItem &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1086656"></a>

## FTextInfoColumn::FTextInfoColumn

Source/Editor/SceneOutliner/Public/SceneOutlinerTextInfoColumn.h, строка 35 · prototype

```
UE_API FTextInfoColumn::FTextInfoColumn(ISceneOutliner & Outliner,const FName InColumnName,const FGetTextForItem & InGetTextForItem,const FText InColumnToolTip)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085630)

Комментарий исходника

```
Constructor
```

<a id="sym-1086657"></a>

## FTextInfoColumn::~FTextInfoColumn

Source/Editor/SceneOutliner/Public/SceneOutlinerTextInfoColumn.h, строка 37 · prototype

```
FTextInfoColumn::~FTextInfoColumn()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1086658"></a>

## FTextInfoColumn::CreateTextInfoColumn

Source/Editor/SceneOutliner/Public/SceneOutlinerTextInfoColumn.h, строка 40 · prototype

```
UE_API TSharedRef<ISceneOutlinerColumn> FTextInfoColumn::CreateTextInfoColumn(ISceneOutliner & Outliner,const FName InColumnName,const FGetTextForItem InGetTextForItem,const FText InColumnToolTip)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085629)

Комментарий исходника

```
Factory function to create a TextInfoColumn (This column is not registered by default because of it's requirements and therefore requires a factory!)
```

<a id="sym-1086659"></a>

## FTextInfoColumn::GetColumnID

Source/Editor/SceneOutliner/Public/SceneOutlinerTextInfoColumn.h, строка 45 · prototype

```
UE_API FName FTextInfoColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085631)

<a id="sym-1086660"></a>

## FTextInfoColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Public/SceneOutlinerTextInfoColumn.h, строка 47 · prototype

```
UE_API SHeaderRow::FColumn::FArguments FTextInfoColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085632)

<a id="sym-1086661"></a>

## FTextInfoColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Public/SceneOutlinerTextInfoColumn.h, строка 49 · prototype

```
UE_API const TSharedRef<SWidget> FTextInfoColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085633)

<a id="sym-1086662"></a>

## FTextInfoColumn::PopulateSearchStrings

Source/Editor/SceneOutliner/Public/SceneOutlinerTextInfoColumn.h, строка 51 · prototype

```
UE_API void FTextInfoColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085634)

<a id="sym-1086663"></a>

## FTextInfoColumn::SupportsSorting

Source/Editor/SceneOutliner/Public/SceneOutlinerTextInfoColumn.h, строка 53 · prototype

```
UE_API bool FTextInfoColumn::SupportsSorting() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085635)

<a id="sym-1086664"></a>

## FTextInfoColumn::SortItems

Source/Editor/SceneOutliner/Public/SceneOutlinerTextInfoColumn.h, строка 55 · prototype

```
UE_API void FTextInfoColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085636)

<a id="sym-1086665"></a>

## FTextInfoColumn::GetInfoForItem

Source/Editor/SceneOutliner/Public/SceneOutlinerTextInfoColumn.h, строка 62 · prototype

```
UE_API FText FTextInfoColumn::GetInfoForItem(TWeakPtr<ISceneOutlinerTreeItem> TreeItem) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085638)

<a id="sym-1086666"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 12 · prototype

```
DECLARE_DELEGATE_OneParam(FSourceControlStateChangedDelegate,FSourceControlStatePtr)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FSourceControlStateChangedDelegate,FSourceControlStatePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1086667"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FUncontrolledStateChangedDelegate,TSharedPtr<FUncontrolledChangelistState>)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FUncontrolledStateChangedDelegate,TSharedPtr<FUncontrolledChangelistState>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1086668"></a>

## FSceneOutlinerTreeItemSCC::FSceneOutlinerTreeItemSCC

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 19 · prototype

```
FSceneOutlinerTreeItemSCC::FSceneOutlinerTreeItemSCC(FSceneOutlinerTreeItemPtr InTreeItemPtr)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085639)

<a id="sym-1086669"></a>

## FSceneOutlinerTreeItemSCC::~FSceneOutlinerTreeItemSCC

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 20 · prototype

```
FSceneOutlinerTreeItemSCC::~FSceneOutlinerTreeItemSCC()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085640)

<a id="sym-1086670"></a>

## FSceneOutlinerTreeItemSCC::Initialize

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 23 · prototype

```
void FSceneOutlinerTreeItemSCC::Initialize()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085641)

Комментарий исходника

```
Actually attempt to connect to Revision Control and get the item's status
```

<a id="sym-1086671"></a>

## FSceneOutlinerTreeItemSCC::GetSourceControlState

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 25 · prototype

```
FSourceControlStatePtr FSceneOutlinerTreeItemSCC::GetSourceControlState()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085644)

<a id="sym-1086672"></a>

## FSceneOutlinerTreeItemSCC::RefreshSourceControlState

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 26 · prototype

```
FSourceControlStatePtr FSceneOutlinerTreeItemSCC::RefreshSourceControlState()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085645)

<a id="sym-1086673"></a>

## FSceneOutlinerTreeItemSCC::GetUncontrolledChangelistState

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 27 · function

```
TWeakPtr<FUncontrolledChangelistState> FSceneOutlinerTreeItemSCC::GetUncontrolledChangelistState()
```

AST · строки 27–27

```
27 Возвращает UncontrolledChangelistState
```

<a id="sym-1086674"></a>

## FSceneOutlinerTreeItemSCC::HasValidPackage

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 29 · function

```
bool FSceneOutlinerTreeItemSCC::HasValidPackage() const
```

AST · строки 29–29

```
29 Возвращает !ExternalPackageName.IsEmpty()
```

<a id="sym-1086675"></a>

## FSceneOutlinerTreeItemSCC::GetPackageName

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 30 · function

```
FString FSceneOutlinerTreeItemSCC::GetPackageName() const
```

AST · строки 30–30

```
30 Возвращает ExternalPackageName
```

<a id="sym-1086676"></a>

## FSceneOutlinerTreeItemSCC::GetPackageFileName

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 31 · function

```
FString FSceneOutlinerTreeItemSCC::GetPackageFileName() const
```

AST · строки 31–31

```
31 Возвращает ExternalPackageFileName
```

<a id="sym-1086677"></a>

## FSceneOutlinerTreeItemSCC::GetPackage

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 32 · prototype

```
UPackage * FSceneOutlinerTreeItemSCC::GetPackage() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085646)

<a id="sym-1086678"></a>

## FSceneOutlinerTreeItemSCC::LoadPackage

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 33 · prototype

```
UPackage * FSceneOutlinerTreeItemSCC::LoadPackage() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085647)

<a id="sym-1086679"></a>

## FSceneOutlinerTreeItemSCC::ConnectSourceControl

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 38 · prototype

```
void FSceneOutlinerTreeItemSCC::ConnectSourceControl()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085648)

<a id="sym-1086680"></a>

## FSceneOutlinerTreeItemSCC::DisconnectSourceControl

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 39 · prototype

```
void FSceneOutlinerTreeItemSCC::DisconnectSourceControl()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085651)

<a id="sym-1086681"></a>

## FSceneOutlinerTreeItemSCC::HandleSourceControlStateChanged

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 40 · prototype

```
void FSceneOutlinerTreeItemSCC::HandleSourceControlStateChanged(EStateCacheUsage::Type CacheUsage)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085652)

<a id="sym-1086682"></a>

## FSceneOutlinerTreeItemSCC::HandleSourceControlProviderChanged

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 41 · prototype

```
void FSceneOutlinerTreeItemSCC::HandleSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085653)

<a id="sym-1086683"></a>

## FSceneOutlinerTreeItemSCC::BroadcastNewState

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 42 · prototype

```
void FSceneOutlinerTreeItemSCC::BroadcastNewState(FSourceControlStatePtr SourceControlState)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085655)

<a id="sym-1086684"></a>

## FSceneOutlinerTreeItemSCC::HandleUncontrolledChangelistsStateChanged

Source/Editor/SceneOutliner/Public/SceneOutlinerTreeItemSCC.h, строка 43 · prototype

```
void FSceneOutlinerTreeItemSCC::HandleUncontrolledChangelistsStateChanged()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085656)

<a id="sym-1086685"></a>

## SceneOutliner::FNumericStringWrapper::FNumericStringWrapper

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 17 · function

```
SceneOutliner::FNumericStringWrapper::FNumericStringWrapper()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-1086686"></a>

## SceneOutliner::FNumericStringWrapper::FNumericStringWrapper

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 19 · function

```
SceneOutliner::FNumericStringWrapper::FNumericStringWrapper(FString && InString)
```

AST · строки 19–21

```
20 Инициализирует — : String(InString)
21 Пустое тело функции.
```

<a id="sym-1086687"></a>

## SceneOutliner::FNumericStringWrapper::FNumericStringWrapper

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 22 · function

```
SceneOutliner::FNumericStringWrapper::FNumericStringWrapper(FNumericStringWrapper && Other)
```

AST · строки 22–24

```
23 Инициализирует — : String(MoveTemp(Other.String))
24 Пустое тело функции.
```

<a id="sym-1086688"></a>

## SceneOutliner::FNumericStringWrapper::operator =

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 25 · function

```
FNumericStringWrapper & SceneOutliner::FNumericStringWrapper::operator =(FNumericStringWrapper && Other)
```

Границы Ctags · строки 25–29

```
27 Записывает в String значение MoveTemp(Other.String)
28 Возвращает *this
```

<a id="sym-1086689"></a>

## SceneOutliner::FNumericStringWrapper::operator <

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 30 · function

```
bool SceneOutliner::FNumericStringWrapper::operator <(const FNumericStringWrapper & Other) const
```

AST · строки 30–33

```
32 Возвращает UE::ComparisonUtility::CompareNaturalOrder(String, Other.String) < 0
```

<a id="sym-1086690"></a>

## SceneOutliner::FNumericStringWrapper::operator >

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 34 · function

```
bool SceneOutliner::FNumericStringWrapper::operator >(const FNumericStringWrapper & Other) const
```

AST · строки 34–37

```
36 Возвращает UE::ComparisonUtility::CompareNaturalOrder(String, Other.String) > 0
```

<a id="sym-1086691"></a>

## SceneOutliner::FNumericStringWrapper::operator ==

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 38 · function

```
bool SceneOutliner::FNumericStringWrapper::operator ==(const FNumericStringWrapper & Other) const
```

Результат определяет оператор == для левого операнда String и правого операнда Other.String.

AST · строки 38–41

```
40 Возвращает String == Other.String
```

<a id="sym-1086692"></a>

## SceneOutliner::FNumericStringWrapper::FNumericStringWrapper

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 43 · prototype

```
SceneOutliner::FNumericStringWrapper::FNumericStringWrapper(const FNumericStringWrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1086693"></a>

## SceneOutliner::FNumericStringWrapper::operator =

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 44 · prototype

```
FNumericStringWrapper & SceneOutliner::FNumericStringWrapper::operator =(const FNumericStringWrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1086694"></a>

## FSceneOutlinerSortHelper::FSceneOutlinerSortHelper

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 66 · function

```
FSceneOutlinerSortHelper::FSceneOutlinerSortHelper()
```

AST · строки 66–68

```
67 Инициализирует — : PrimarySortMode(EColumnSortMode::None), SecondarySortMode(EColumnSortMode::None)
68 Пустое тело функции.
```

<a id="sym-1086695"></a>

## FSceneOutlinerSortHelper::Primary

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 71 · function

```
FSceneOutlinerSortHelper & FSceneOutlinerSortHelper::Primary(FPrimaryFunction && Function,EColumnSortMode::Type SortMode)
```

Границы Ctags · строки 71–76

```
73 Записывает в PrimarySortMode значение SortMode
74 Записывает в PrimaryFunction значение MoveTemp(Function)
75 Возвращает *this
```

<a id="sym-1086696"></a>

## FSceneOutlinerSortHelper::Secondary

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 79 · function

```
FSceneOutlinerSortHelper & FSceneOutlinerSortHelper::Secondary(FSecondaryFunction && Function,EColumnSortMode::Type SortMode)
```

Границы Ctags · строки 79–84

```
81 Записывает в SecondarySortMode значение SortMode
82 Записывает в SecondaryFunction значение MoveTemp(Function)
83 Возвращает *this
```

<a id="sym-1086697"></a>

## FSceneOutlinerSortHelper::Sort

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 87 · function

```
void FSceneOutlinerSortHelper::Sort(TArray<FSceneOutlinerTreeItemPtr> & Array)
```

AST · строки 87–130

```
89 Объявляет — TArray<FSortPayload> SortData;
90 Вызывает SortData.Reserve(Array.Num())
91 Объявляет — const auto End = Array.Num();
92 Цикл — for (int32 Index = 0; Index < End; ++Index)
94   Объявляет — const auto& Element = Array[Index];
96   Объявляет — PrimaryKeyType PrimaryKey = PrimaryFunction(*Element);
98   Объявляет — SecondaryKeyType SecondaryKey;
99   Если (SecondarySortMode != EColumnSortMode::None)
101     Записывает в SecondaryKey значение SecondaryFunction(*Element)
104   Объявляет — const int32 DefaultSortID = Element.IsValid() ? GetTypeHash(Element->GetID()) : 0;
105   Вызывает SortData.Emplace(Index, MoveTemp(PrimaryKey), MoveTemp(SecondaryKey), DefaultSortID)
108 Вызывает SortData.Sort([&](const FSortPayload& One, const FSortPayload& Two){ if (PrimarySortMode == EColumnSortMode::Ascending && One.PrimaryKey != Two.PrimaryKey) return One.PrimaryKey < Two.PrimaryKey; else if (PrimarySortMode == EColumnSortMode::Descending && One.PrimaryKey != Two.PrimaryKey) return One.PrimaryKey > Two.PrimaryKey; if (SecondarySortMode == EColumnSortMode::Ascending && One.SecondaryKey != Two.SecondaryKey) return One.SecondaryKey < Two.SecondaryKey; else if (SecondarySortMode == EColumnSortMode::Descending && One.SecondaryKey != Two.SecondaryKey) return One.SecondaryKey > Two.SecondaryKey; return One.DefaultSortID < Two.DefaultSortID; })
122 Объявляет — TArray<FSceneOutlinerTreeItemPtr> NewArray;
123 Вызывает NewArray.Reserve(Array.Num())
125 Перебор — for (const auto& Element : SortData)
127   Вызывает NewArray.Add(Array[Element.OriginalIndex])
129 Записывает в Array значение MoveTemp(NewArray)
```

<a id="sym-1086698"></a>

## FSceneOutlinerSortHelper::Sort::__anon09ff21560102

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 108 · function

```
FSceneOutlinerSortHelper::Sort::__anon09ff21560102(const FSortPayload& One, const FSortPayload& Two)
```

Лямбда AST · строки 108–120

```
108 Захват лямбды — [&]
109 Если (PrimarySortMode == EColumnSortMode::Ascending && One.PrimaryKey != Two.PrimaryKey)
110   Возвращает One.PrimaryKey < Two.PrimaryKey
111 Иначе
111   Если (PrimarySortMode == EColumnSortMode::Descending && One.PrimaryKey != Two.PrimaryKey)
112     Возвращает One.PrimaryKey > Two.PrimaryKey
114 Если (SecondarySortMode == EColumnSortMode::Ascending && One.SecondaryKey != Two.SecondaryKey)
115   Возвращает One.SecondaryKey < Two.SecondaryKey
116 Иначе
116   Если (SecondarySortMode == EColumnSortMode::Descending && One.SecondaryKey != Two.SecondaryKey)
117     Возвращает One.SecondaryKey > Two.SecondaryKey
119 Возвращает One.DefaultSortID < Two.DefaultSortID
```

<a id="sym-1086699"></a>

## FSceneOutlinerSortHelper::FSortPayload::FSortPayload

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 150 · function

```
FSceneOutlinerSortHelper::FSortPayload::FSortPayload(int32 InOriginalIndex,PrimaryKeyType && InPrimaryKey,SecondaryKeyType && InSecondaryKey,int32 InDefaultSortID)
```

AST · строки 150–152

```
151 Инициализирует — : OriginalIndex(InOriginalIndex), PrimaryKey(MoveTemp(InPrimaryKey)), SecondaryKey(MoveTemp(InSecondaryKey)), DefaultSortID(InDefaultSortID)
152 Пустое тело функции.
```

<a id="sym-1086700"></a>

## FSceneOutlinerSortHelper::FSortPayload::FSortPayload

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 154 · function

```
FSceneOutlinerSortHelper::FSortPayload::FSortPayload(FSortPayload && Other)
```

AST · строки 154–157

```
156 Записывает в (*this) значение MoveTemp(Other)
```

<a id="sym-1086701"></a>

## FSceneOutlinerSortHelper::FSortPayload::operator =

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 158 · function

```
FSortPayload & FSceneOutlinerSortHelper::FSortPayload::operator =(FSortPayload && rhs)
```

Границы Ctags · строки 158–165

```
160 Записывает в OriginalIndex значение rhs.OriginalIndex
161 Записывает в PrimaryKey значение MoveTemp(rhs.PrimaryKey)
162 Записывает в SecondaryKey значение MoveTemp(rhs.SecondaryKey)
163 Записывает в DefaultSortID значение rhs.DefaultSortID
164 Возвращает *this
```

<a id="sym-1086702"></a>

## FSceneOutlinerSortHelper::FSortPayload::FSortPayload

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 168 · prototype

```
FSceneOutlinerSortHelper::FSortPayload::FSortPayload(const FSortPayload &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1086703"></a>

## FSceneOutlinerSortHelper::FSortPayload::operator =

Source/Editor/SceneOutliner/Public/SortHelper.h, строка 169 · prototype

```
FSortPayload & FSceneOutlinerSortHelper::FSortPayload::operator =(const FSortPayload &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1086704"></a>

## SceneOutliner::GetWorldDescription

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 17 · prototype

```
FText SceneOutliner::GetWorldDescription(UWorld * World)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085689)

Комментарий исходника

```
Get a description of a world to display in the scene outliner
```

<a id="sym-1086705"></a>

## FWorldTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 24 · prototype

```
FWorldTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilterPredicate,const UWorld *)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1086706"></a>

## FWorldTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 25 · prototype

```
FWorldTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FInteractivePredicate,const UWorld *)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1086707"></a>

## FWorldTreeItem::Filter

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 27 · function

```
bool FWorldTreeItem::Filter(FFilterPredicate Pred) const
```

AST · строки 27–30

```
29 Возвращает Pred.Execute(World.Get())
```

<a id="sym-1086708"></a>

## FWorldTreeItem::GetInteractiveState

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 32 · function

```
bool FWorldTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

AST · строки 32–35

```
34 Возвращает Pred.Execute(World.Get())
```

<a id="sym-1086709"></a>

## FWorldTreeItem::FWorldTreeItem

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 47 · prototype

```
UE_API FWorldTreeItem::FWorldTreeItem(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085697)

Комментарий исходника

```
Construct this item from a world
```

<a id="sym-1086710"></a>

## FWorldTreeItem::FWorldTreeItem

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 48 · prototype

```
UE_API FWorldTreeItem::FWorldTreeItem(TWeakObjectPtr<UWorld> InWorld)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085698)

<a id="sym-1086711"></a>

## FWorldTreeItem::IsValid

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 51 · function

```
bool FWorldTreeItem::IsValid() const
```

Возвращает результат World.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает World.IsValid()
```

<a id="sym-1086712"></a>

## FWorldTreeItem::GetID

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 52 · prototype

```
UE_API FSceneOutlinerTreeItemID FWorldTreeItem::GetID() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085699)

<a id="sym-1086713"></a>

## FWorldTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 53 · prototype

```
UE_API FString FWorldTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085700)

<a id="sym-1086714"></a>

## FWorldTreeItem::CanInteract

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 54 · prototype

```
UE_API bool FWorldTreeItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085702)

<a id="sym-1086715"></a>

## FWorldTreeItem::GenerateContextMenu

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 55 · prototype

```
UE_API void FWorldTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085703)

<a id="sym-1086716"></a>

## FWorldTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 56 · prototype

```
UE_API TSharedRef<SWidget> FWorldTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085704)

<a id="sym-1086717"></a>

## FWorldTreeItem::OpenWorldSettings

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 60 · prototype

```
UE_API void FWorldTreeItem::OpenWorldSettings() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085705)

Комментарий исходника

```
Open the world settings for the contained world
```

<a id="sym-1086718"></a>

## FWorldTreeItem::BrowseToAsset

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 62 · prototype

```
UE_API void FWorldTreeItem::BrowseToAsset() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085706)

Комментарий исходника

```
Browse to world asset in content browser
```

<a id="sym-1086719"></a>

## FWorldTreeItem::CanBrowseToAsset

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 63 · prototype

```
UE_API bool FWorldTreeItem::CanBrowseToAsset() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085707)

<a id="sym-1086720"></a>

## FWorldTreeItem::GetWorldName

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 66 · prototype

```
UE_API FString FWorldTreeItem::GetWorldName() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085701)

Комментарий исходника

```
Get just the name of the world, for tooltip use
```

<a id="sym-1086721"></a>

## FWorldTreeItem::RegisterContextMenuProvider

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 69 · prototype

```
UE_API void FWorldTreeItem::RegisterContextMenuProvider(FName InProviderName,const FContextMenuProviderFunc & InProviderFunc)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085708)

<a id="sym-1086722"></a>

## FWorldTreeItem::UnregisterContextMenuProvider

Source/Editor/SceneOutliner/Public/WorldTreeItem.h, строка 70 · prototype

```
UE_API void FWorldTreeItem::UnregisterContextMenuProvider(FName InProviderName)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085709)

<a id="sym-1086723"></a>

## UDetailsView::ReleaseSlateResources

Source/Editor/ScriptableEditorWidgets/Private/Components/DetailsView.cpp, строка 36 · function

```
void UDetailsView::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 36–41

```
38 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
40 Вызывает DetailViewWidget.Reset()
```

<a id="sym-1086724"></a>

## UDetailsView::BuildContentWidget

Source/Editor/ScriptableEditorWidgets/Private/Components/DetailsView.cpp, строка 44 · function

```
void UDetailsView::BuildContentWidget()
```

AST · строки 44–120

```
46 Вызывает DetailViewWidget.Reset()
48 Если (!GetDisplayWidget().IsValid())
50   Завершает вызов без значения
53 Объявляет — bool bCreateMissingWidget = true;
54 Объявляет — FText MissingWidgetText = FPropertyViewHelper::EditorOnlyText;
56 Если (GIsEditor)
58   Объявляет — UObject* ViewedObject = GetObject();
59   Если (ViewedObject == nullptr)
61     Объявляет — bool bIsObjectNull = Object.IsNull();
62     Если (bIsObjectNull)
64       Записывает в MissingWidgetText значение FPropertyViewHelper::UndefinedObjectText
66     Иначе
68       Записывает в MissingWidgetText значение FPropertyViewHelper::UnloadedObjectText
71   Иначе
73     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
75     Объявляет — FDetailsViewArgs DetailsViewArgs;
76     Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
77     Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
78     Записывает в DetailsViewArgs.bLockable значение false
79     Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
80     Записывает в DetailsViewArgs.NotifyHook значение this
82     Записывает в DetailsViewArgs.ViewIdentifier значение ViewIdentifier
83     Записывает в DetailsViewArgs.bAllowSearch значение bAllowFiltering
84     Записывает в DetailsViewArgs.bAllowFavoriteSystem значение bAllowFavoriteSystem
85     Записывает в DetailsViewArgs.bShowOptions значение bAllowFiltering
86     Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение bShowModifiedPropertiesOption
87     Записывает в DetailsViewArgs.bShowKeyablePropertiesOption значение bShowKeyablePropertiesOption
88     Записывает в DetailsViewArgs.bShowAnimatedPropertiesOption значение bShowAnimatedPropertiesOption
89     Записывает в DetailsViewArgs.bShowScrollBar значение bShowScrollBar
90     Записывает в DetailsViewArgs.bForceHiddenPropertyVisibility значение bForceHiddenPropertyVisibility
91     Записывает в DetailsViewArgs.ColumnWidth значение ColumnWidth
92     Записывает в DetailsViewArgs.bShowCustomFilterOption значение PropertiesToShow.Num() != 0 || CategoriesToShow.Num() != 0
94     Записывает в DetailViewWidget значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
96     Вызывает DetailViewWidget->SetCustomFilterLabel(LOCTEXT("ShowAllParameters", "Show All Parameters"))
97     Вызывает DetailViewWidget->SetCustomFilterDelegate(FSimpleDelegate::CreateUObject(this, &UDetailsView::ToggleShowingOnlyAllowedProperties))
98     Вызывает DetailViewWidget->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateUObject(this, &UDetailsView::GetIsPropertyVisible))
99     Вызывает DetailViewWidget->SetIsCustomRowVisibleDelegate(FIsCustomRowVisible::CreateUObject(this, &UDetailsView::GetIsRowVisible))
100     Вызывает DetailViewWidget->SetObject(ViewedObject)
101     Если (DetailViewWidget.IsValid())
103       Вызывает GetDisplayWidget()->SetContent(DetailViewWidget.ToSharedRef())
104       Записывает в bCreateMissingWidget значение false
106     Иначе
108       Записывает в MissingWidgetText значение FPropertyViewHelper::UnknownErrorText
113 Если (bCreateMissingWidget)
115   Вызывает GetDisplayWidget()->SetContent( SNew(STextBlock) .Text(MissingWidgetText) )
```

<a id="sym-1086725"></a>

## UDetailsView::OnObjectChanged

Source/Editor/ScriptableEditorWidgets/Private/Components/DetailsView.cpp, строка 123 · function

```
void UDetailsView::OnObjectChanged()
```

AST · строки 123–134

```
125 Объявляет — UObject* ViewedObject = GetObject();
126 Если (DetailViewWidget.IsValid() && ViewedObject != nullptr)
128   Вызывает DetailViewWidget->SetObject(ViewedObject)
130 Иначе
132   Вызывает BuildContentWidget()
```

<a id="sym-1086726"></a>

## UDetailsView::NotifyPostChange

Source/Editor/ScriptableEditorWidgets/Private/Components/DetailsView.cpp, строка 137 · function

```
void UDetailsView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 137–143

```
139 Вызывает FNotifyHook::NotifyPostChange(PropertyChangedEvent, PropertyThatChanged)
141 Объявляет — FName PropertyName = PropertyThatChanged ? PropertyThatChanged->GetFName() : NAME_None;
142 Вызывает OnPropertyChangedBroadcast(PropertyName)
```

<a id="sym-1086727"></a>

## UDetailsView::PostEditChangeProperty

Source/Editor/ScriptableEditorWidgets/Private/Components/DetailsView.cpp, строка 146 · function

```
void UDetailsView::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 146–165

```
148 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
150 Если (IsDesignTime())
152   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDetailsView, ViewIdentifier) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDetailsView, bAllowFiltering) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDetailsView, bAllowFavoriteSystem) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDetailsView, bShowModifiedPropertiesOption) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDetailsView, bShowKeyablePropertiesOption) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDetailsView, bShowAnimatedPropertiesOption) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDetailsView, bShowScrollBar) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDetailsView, bForceHiddenPropertyVisibility) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDetailsView, ColumnWidth))
162     Вызывает BuildContentWidget()
```

<a id="sym-1086728"></a>

## UDetailsView::ToggleShowingOnlyAllowedProperties

Source/Editor/ScriptableEditorWidgets/Private/Components/DetailsView.cpp, строка 168 · function

```
void UDetailsView::ToggleShowingOnlyAllowedProperties()
```

AST · строки 168–175

```
170 Записывает в bShowOnlyAllowed значение !bShowOnlyAllowed
171 Если (DetailViewWidget.IsValid())
173   Вызывает DetailViewWidget->ForceRefresh()
```

<a id="sym-1086729"></a>

## UDetailsView::IsRowVisibilityFiltered

Source/Editor/ScriptableEditorWidgets/Private/Components/DetailsView.cpp, строка 177 · function

```
bool UDetailsView::IsRowVisibilityFiltered() const
```

AST · строки 177–180

```
179 Возвращает bShowOnlyAllowed && (PropertiesToShow.Num() > 0 || CategoriesToShow.Num() > 0)
```

<a id="sym-1086730"></a>

## UDetailsView::GetIsPropertyVisible

Source/Editor/ScriptableEditorWidgets/Private/Components/DetailsView.cpp, строка 182 · function

```
bool UDetailsView::GetIsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 182–220

```
184 Если (!IsRowVisibilityFiltered())
186   Возвращает true
188 Если (PropertiesToShow.Contains(PropertyAndParent.Property.GetFName()))
190   Возвращает true
193 Объявляет — const FProperty* Property = PropertyAndParent.ParentProperties.Num() > 0 ? PropertyAndParent.ParentProperties.Last() : &PropertyAndParent.Property;
196 Если (PropertiesToShow.Contains(Property->GetFName()))
198   Возвращает true
202 Объявляет — const FString CategoryString = FObjectEditorUtils::GetCategoryFName(Property).ToString();
203 Объявляет — FString SubcategoryString = CategoryString;
205 Объявляет — int32 SubcategoryStart;
206 Если (CategoryString.FindChar(TEXT('|'), SubcategoryStart))
208   Записывает в SubcategoryString значение CategoryString.Left(SubcategoryStart)
211 Если (CategoriesToShow.ContainsByPredicate([&CategoryString, &SubcategoryString](const FName& Element) { FString ElementString = Element.ToString(); return CategoryString == ElementString || SubcategoryString == ElementString; }))
217   Возвращает true
219 Возвращает false
```

<a id="sym-1086731"></a>

## UDetailsView::GetIsPropertyVisible::__anon76106e820102

Source/Editor/ScriptableEditorWidgets/Private/Components/DetailsView.cpp, строка 212 · function

```
UDetailsView::GetIsPropertyVisible::__anon76106e820102(const FName& Element)
```

Лямбда AST · строки 212–215

```
211 Захват лямбды — [&CategoryString, &SubcategoryString]
213 Объявляет — FString ElementString = Element.ToString();
214 Возвращает CategoryString == ElementString || SubcategoryString == ElementString
```

<a id="sym-1086732"></a>

## UDetailsView::GetIsRowVisible

Source/Editor/ScriptableEditorWidgets/Private/Components/DetailsView.cpp, строка 222 · function

```
bool UDetailsView::GetIsRowVisible(FName InRowName,FName InParentName) const
```

AST · строки 222–237

```
224 Если (!IsRowVisibilityFiltered())
226   Возвращает true
228 Если (PropertiesToShow.Contains(InRowName))
230   Возвращает true
232 Если (CategoriesToShow.Contains(InParentName))
234   Возвращает true
236 Возвращает false
```

<a id="sym-1086733"></a>

## UPropertyViewBase::ReleaseSlateResources

Source/Editor/ScriptableEditorWidgets/Private/Components/PropertyViewBase.cpp, строка 20 · function

```
void UPropertyViewBase::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 20–24

```
22 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
23 Вызывает DisplayedWidget.Reset()
```

<a id="sym-1086734"></a>

## UPropertyViewBase::RebuildWidget

Source/Editor/ScriptableEditorWidgets/Private/Components/PropertyViewBase.cpp, строка 27 · function

```
TSharedRef<SWidget> UPropertyViewBase::RebuildWidget()
```

AST · строки 27–38

```
29 Записывает в DisplayedWidget значение SNew(SBorder) .Padding(0.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(FAppStyle::GetBrush("NoBorder"))
35 Вызывает BuildContentWidget()
37 Возвращает DisplayedWidget.ToSharedRef()
```

<a id="sym-1086735"></a>

## UPropertyViewBase::GetObject

Source/Editor/ScriptableEditorWidgets/Private/Components/PropertyViewBase.cpp, строка 41 · function

```
UObject * UPropertyViewBase::GetObject() const
```

Возвращает результат Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Object.Get()
```

<a id="sym-1086736"></a>

## UPropertyViewBase::SetObject

Source/Editor/ScriptableEditorWidgets/Private/Components/PropertyViewBase.cpp, строка 47 · function

```
void UPropertyViewBase::SetObject(UObject * InObject)
```

AST · строки 47–54

```
49 Если (Object.Get() != InObject)
51   Записывает в Object значение InObject
52   Вызывает OnObjectChanged()
```

<a id="sym-1086737"></a>

## UPropertyViewBase::OnPropertyChangedBroadcast

Source/Editor/ScriptableEditorWidgets/Private/Components/PropertyViewBase.cpp, строка 57 · function

```
void UPropertyViewBase::OnPropertyChangedBroadcast(FName PropertyName)
```

Передаёт управление OnPropertyChanged.Broadcast с аргументами PropertyName. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает OnPropertyChanged.Broadcast(PropertyName)
```

<a id="sym-1086738"></a>

## UPropertyViewBase::PostLoad

Source/Editor/ScriptableEditorWidgets/Private/Components/PropertyViewBase.cpp, строка 63 · function

```
void UPropertyViewBase::PostLoad()
```

AST · строки 63–77

```
65 Вызывает Super::PostLoad()
67 Если (Object.IsNull() && !SoftObjectPath_DEPRECATED.IsNull())
69   Записывает в Object значение SoftObjectPath_DEPRECATED
72 Если (!Object.IsValid() && Object.ToSoftObjectPath().IsAsset() && bAutoLoadAsset && !HasAnyFlags(RF_BeginDestroyed))
74   Вызывает Object.LoadSynchronous()
75   Вызывает BuildContentWidget()
```

<a id="sym-1086739"></a>

## UPropertyViewBase::PostEditChangeProperty

Source/Editor/ScriptableEditorWidgets/Private/Components/PropertyViewBase.cpp, строка 80 · function

```
void UPropertyViewBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 80–88

```
82 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UPropertyViewBase, Object))
84   Вызывает OnObjectChanged()
87 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1086740"></a>

## UPropertyViewBase::GetPaletteCategory

Source/Editor/ScriptableEditorWidgets/Private/Components/PropertyViewBase.cpp, строка 91 · function

```
const FText UPropertyViewBase::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Editor", "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает LOCTEXT("Editor", "Editor")
```

<a id="sym-1086741"></a>

## USinglePropertyView::ReleaseSlateResources

Source/Editor/ScriptableEditorWidgets/Private/Components/SinglePropertyView.cpp, строка 33 · function

```
void USinglePropertyView::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 33–38

```
35 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
37 Вызывает SinglePropertyViewWidget.Reset()
```

<a id="sym-1086742"></a>

## USinglePropertyView::BuildContentWidget

Source/Editor/ScriptableEditorWidgets/Private/Components/SinglePropertyView.cpp, строка 41 · function

```
void USinglePropertyView::BuildContentWidget()
```

AST · строки 41–128

```
43 Вызывает SinglePropertyViewWidget.Reset()
45 Если (!GetDisplayWidget().IsValid())
47   Завершает вызов без значения
50 Объявляет — bool bCreateMissingWidget = true;
51 Объявляет — FText MissingWidgetText = FPropertyViewHelper::EditorOnlyText;
53 Если (GIsEditor)
55   Объявляет — UObject* ViewedObject = GetObject();
56   Если (ViewedObject == nullptr)
58     Объявляет — bool bIsObjectNull = Object.IsNull();
59     Если (bIsObjectNull)
61       Записывает в MissingWidgetText значение FPropertyViewHelper::UndefinedObjectText
63     Иначе
65       Записывает в MissingWidgetText значение FPropertyViewHelper::UnloadedObjectText
68   Иначе
68     Если (PropertyName == NAME_None)
70       Записывает в MissingWidgetText значение FPropertyViewHelper::UndefinedPropertyText
72     Иначе
74       Объявляет — FProperty* Property = ViewedObject->GetClass()->FindPropertyByName(PropertyName);
75       Если (Property == nullptr)
77         Записывает в MissingWidgetText значение FPropertyViewHelper::UnknownPropertyText
79       Иначе
79         Если (!Property->HasAllPropertyFlags(CPF_Edit))
81           Записывает в MissingWidgetText значение FPropertyViewHelper::InvalidPropertyText
83         Иначе
83           Если (CastField<FArrayProperty>(Property) || CastField<FMapProperty>(Property) || CastField<FSetProperty>(Property))
85             Записывает в MissingWidgetText значение FPropertyViewHelper::UnsupportedPropertyText
87           Иначе
89             Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
90             Объявляет — FSinglePropertyParams SinglePropertyArgs;
91             Записывает в SinglePropertyArgs.NameOverride значение NameOverride
92             Записывает в SinglePropertyViewWidget значение PropertyEditorModule.CreateSingleProperty(ViewedObject, PropertyName, SinglePropertyArgs)
94             Если (SinglePropertyViewWidget.IsValid())
96               Если (const TSharedPtr<IPropertyHandle> Handle = SinglePropertyViewWidget->GetPropertyHandle())
98                 Объявляет — FSimpleDelegate PropertyChanged = FSimpleDelegate::CreateUObject(this, &USinglePropertyView::InternalSinglePropertyChanged);
99                 Вызывает Handle->SetOnPropertyValueChanged(PropertyChanged)
100                 Вызывает Handle->SetOnChildPropertyValueChanged(PropertyChanged)
102               Вызывает GetDisplayWidget()->SetContent(SinglePropertyViewWidget.ToSharedRef())
103               Записывает в bCreateMissingWidget значение false
105             Иначе
108               Если (CastField<FStructProperty>(Property))
110                 Записывает в MissingWidgetText значение FPropertyViewHelper::UnsupportedPropertyText
112               Иначе
114                 Записывает в MissingWidgetText значение FPropertyViewHelper::UnknownErrorText
121 Если (bCreateMissingWidget)
123   Вызывает GetDisplayWidget()->SetContent( SNew(STextBlock) .Text(MissingWidgetText) )
```

<a id="sym-1086743"></a>

## USinglePropertyView::GetPropertyName

Source/Editor/ScriptableEditorWidgets/Private/Components/SinglePropertyView.cpp, строка 131 · function

```
FName USinglePropertyView::GetPropertyName() const
```

AST · строки 131–134

```
133 Возвращает PropertyName
```

<a id="sym-1086744"></a>

## USinglePropertyView::SetPropertyName

Source/Editor/ScriptableEditorWidgets/Private/Components/SinglePropertyView.cpp, строка 137 · function

```
void USinglePropertyView::SetPropertyName(FName InPropertyName)
```

AST · строки 137–144

```
139 Если (PropertyName != InPropertyName)
141   Записывает в PropertyName значение InPropertyName
142   Вызывает BuildContentWidget()
```

<a id="sym-1086745"></a>

## USinglePropertyView::GetNameOverride

Source/Editor/ScriptableEditorWidgets/Private/Components/SinglePropertyView.cpp, строка 146 · function

```
FText USinglePropertyView::GetNameOverride() const
```

AST · строки 146–149

```
148 Возвращает NameOverride
```

<a id="sym-1086746"></a>

## USinglePropertyView::SetNameOverride

Source/Editor/ScriptableEditorWidgets/Private/Components/SinglePropertyView.cpp, строка 152 · function

```
void USinglePropertyView::SetNameOverride(FText InNameOverride)
```

AST · строки 152–159

```
154 Если (!NameOverride.EqualTo(InNameOverride))
156   Записывает в NameOverride значение InNameOverride
157   Вызывает BuildContentWidget()
```

<a id="sym-1086747"></a>

## USinglePropertyView::OnObjectChanged

Source/Editor/ScriptableEditorWidgets/Private/Components/SinglePropertyView.cpp, строка 161 · function

```
void USinglePropertyView::OnObjectChanged()
```

Передаёт управление BuildContentWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает BuildContentWidget()
```

<a id="sym-1086748"></a>

## USinglePropertyView::InternalSinglePropertyChanged

Source/Editor/ScriptableEditorWidgets/Private/Components/SinglePropertyView.cpp, строка 167 · function

```
void USinglePropertyView::InternalSinglePropertyChanged()
```

AST · строки 167–170

```
169 Вызывает OnPropertyChangedBroadcast(GetPropertyName())
```

<a id="sym-1086749"></a>

## USinglePropertyView::PostEditChangeProperty

Source/Editor/ScriptableEditorWidgets/Private/Components/SinglePropertyView.cpp, строка 173 · function

```
void USinglePropertyView::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 173–185

```
175 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
177 Если (IsDesignTime())
179   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(USinglePropertyView, PropertyName) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(USinglePropertyView, NameOverride))
182     Вызывает BuildContentWidget()
```

<a id="sym-1086750"></a>

## IMPLEMENT_MODULE

Source/Editor/ScriptableEditorWidgets/Private/ScriptableEditorWidgetsModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FScriptableEditorWidgetsModule,ScriptableEditorWidgets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1086751"></a>

## FScriptableEditorWidgetsModule::StartupModule

Source/Editor/ScriptableEditorWidgets/Private/ScriptableEditorWidgetsModule.cpp, строка 9 · function

```
void FScriptableEditorWidgetsModule::StartupModule()
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-1086752"></a>

## FScriptableEditorWidgetsModule::ShutdownModule

Source/Editor/ScriptableEditorWidgets/Private/ScriptableEditorWidgetsModule.cpp, строка 14 · function

```
void FScriptableEditorWidgetsModule::ShutdownModule()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-1086753"></a>

## UDetailsView::BuildContentWidget

Source/Editor/ScriptableEditorWidgets/Public/Components/DetailsView.h, строка 79 · prototype

```
UE_API void UDetailsView::BuildContentWidget()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086724)

<a id="sym-1086754"></a>

## UDetailsView::OnObjectChanged

Source/Editor/ScriptableEditorWidgets/Public/Components/DetailsView.h, строка 80 · prototype

```
UE_API void UDetailsView::OnObjectChanged()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086725)

<a id="sym-1086755"></a>

## UDetailsView::ReleaseSlateResources

Source/Editor/ScriptableEditorWidgets/Public/Components/DetailsView.h, строка 85 · prototype

```
UE_API void UDetailsView::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086723)

Комментарий исходника

```
~ UWidget interface
```

<a id="sym-1086756"></a>

## UDetailsView::NotifyPostChange

Source/Editor/ScriptableEditorWidgets/Public/Components/DetailsView.h, строка 89 · prototype

```
UE_API void UDetailsView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086726)

Комментарий исходника

```
~ FNotifyHook interface
```

<a id="sym-1086757"></a>

## UDetailsView::PostEditChangeProperty

Source/Editor/ScriptableEditorWidgets/Public/Components/DetailsView.h, строка 93 · prototype

```
UE_API void UDetailsView::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086727)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1086758"></a>

## UDetailsView::ToggleShowingOnlyAllowedProperties

Source/Editor/ScriptableEditorWidgets/Public/Components/DetailsView.h, строка 97 · prototype

```
UE_API void UDetailsView::ToggleShowingOnlyAllowedProperties()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086728)

<a id="sym-1086759"></a>

## UDetailsView::IsRowVisibilityFiltered

Source/Editor/ScriptableEditorWidgets/Public/Components/DetailsView.h, строка 98 · prototype

```
UE_API bool UDetailsView::IsRowVisibilityFiltered() const
```

[Разбор связанной реализации](symbols-1087.md#sym-1086729)

<a id="sym-1086760"></a>

## UDetailsView::GetIsPropertyVisible

Source/Editor/ScriptableEditorWidgets/Public/Components/DetailsView.h, строка 99 · prototype

```
UE_API bool UDetailsView::GetIsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1087.md#sym-1086730)

<a id="sym-1086761"></a>

## UDetailsView::GetIsRowVisible

Source/Editor/ScriptableEditorWidgets/Public/Components/DetailsView.h, строка 100 · prototype

```
UE_API bool UDetailsView::GetIsRowVisible(FName InRowName,FName InParentName) const
```

[Разбор связанной реализации](symbols-1087.md#sym-1086732)

<a id="sym-1086762"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPropertyValueChanged,FName,PropertyName)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertyValueChanged,FName,PropertyName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1086763"></a>

## UPropertyViewBase::GetObject

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 47 · prototype

```
UE_API UObject * UPropertyViewBase::GetObject() const
```

[Разбор связанной реализации](symbols-1087.md#sym-1086735)

<a id="sym-1086764"></a>

## UPropertyViewBase::SetObject

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 50 · prototype

```
UE_API void UPropertyViewBase::SetObject(UObject * NewObject)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086736)

<a id="sym-1086765"></a>

## UPropertyViewBase::BuildContentWidget

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 53 · prototype

```
void UPropertyViewBase::BuildContentWidget()
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1086766"></a>

## UPropertyViewBase::OnObjectChanged

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 54 · function

```
void UPropertyViewBase::OnObjectChanged()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1086767"></a>

## UPropertyViewBase::GetDisplayWidget

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 55 · function

```
TSharedPtr<SBorder> UPropertyViewBase::GetDisplayWidget() const
```

AST · строки 55–55

```
55 Возвращает DisplayedWidget
```

<a id="sym-1086768"></a>

## UPropertyViewBase::OnPropertyChangedBroadcast

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 56 · prototype

```
UE_API void UPropertyViewBase::OnPropertyChangedBroadcast(FName PropertyName)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086737)

<a id="sym-1086769"></a>

## UPropertyViewBase::ReleaseSlateResources

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 60 · prototype

```
UE_API void UPropertyViewBase::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086733)

<a id="sym-1086770"></a>

## UPropertyViewBase::GetPaletteCategory

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 61 · prototype

```
UE_API const FText UPropertyViewBase::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086740)

<a id="sym-1086771"></a>

## UPropertyViewBase::RebuildWidget

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 64 · prototype

```
UE_API TSharedRef<SWidget> UPropertyViewBase::RebuildWidget()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086734)

<a id="sym-1086772"></a>

## UPropertyViewBase::PostLoad

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 69 · prototype

```
UE_API void UPropertyViewBase::PostLoad()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086738)

<a id="sym-1086773"></a>

## UPropertyViewBase::PostEditChangeProperty

Source/Editor/ScriptableEditorWidgets/Public/Components/PropertyViewBase.h, строка 70 · prototype

```
UE_API void UPropertyViewBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086739)

<a id="sym-1086774"></a>

## USinglePropertyView::GetPropertyName

Source/Editor/ScriptableEditorWidgets/Public/Components/SinglePropertyView.h, строка 39 · prototype

```
UE_API FName USinglePropertyView::GetPropertyName() const
```

[Разбор связанной реализации](symbols-1087.md#sym-1086743)

<a id="sym-1086775"></a>

## USinglePropertyView::SetPropertyName

Source/Editor/ScriptableEditorWidgets/Public/Components/SinglePropertyView.h, строка 42 · prototype

```
UE_API void USinglePropertyView::SetPropertyName(FName NewPropertyName)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086744)

<a id="sym-1086776"></a>

## USinglePropertyView::GetNameOverride

Source/Editor/ScriptableEditorWidgets/Public/Components/SinglePropertyView.h, строка 45 · prototype

```
UE_API FText USinglePropertyView::GetNameOverride() const
```

[Разбор связанной реализации](symbols-1087.md#sym-1086745)

<a id="sym-1086777"></a>

## USinglePropertyView::SetNameOverride

Source/Editor/ScriptableEditorWidgets/Public/Components/SinglePropertyView.h, строка 48 · prototype

```
UE_API void USinglePropertyView::SetNameOverride(FText NewPropertyName)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086746)

<a id="sym-1086778"></a>

## USinglePropertyView::InternalSinglePropertyChanged

Source/Editor/ScriptableEditorWidgets/Public/Components/SinglePropertyView.h, строка 51 · prototype

```
UE_API void USinglePropertyView::InternalSinglePropertyChanged()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086748)

<a id="sym-1086779"></a>

## USinglePropertyView::BuildContentWidget

Source/Editor/ScriptableEditorWidgets/Public/Components/SinglePropertyView.h, строка 55 · prototype

```
UE_API void USinglePropertyView::BuildContentWidget()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086742)

<a id="sym-1086780"></a>

## USinglePropertyView::OnObjectChanged

Source/Editor/ScriptableEditorWidgets/Public/Components/SinglePropertyView.h, строка 56 · prototype

```
UE_API void USinglePropertyView::OnObjectChanged()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086747)

<a id="sym-1086781"></a>

## USinglePropertyView::ReleaseSlateResources

Source/Editor/ScriptableEditorWidgets/Public/Components/SinglePropertyView.h, строка 61 · prototype

```
UE_API void USinglePropertyView::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086741)

<a id="sym-1086782"></a>

## USinglePropertyView::PostEditChangeProperty

Source/Editor/ScriptableEditorWidgets/Public/Components/SinglePropertyView.h, строка 66 · prototype

```
UE_API void USinglePropertyView::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086749)

<a id="sym-1086783"></a>

## FScriptableEditorWidgetsModule::StartupModule

Source/Editor/ScriptableEditorWidgets/Public/ScriptableEditorWidgetsModule.h, строка 12 · prototype

```
void FScriptableEditorWidgetsModule::StartupModule()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086751)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-1086784"></a>

## FScriptableEditorWidgetsModule::ShutdownModule

Source/Editor/ScriptableEditorWidgets/Public/ScriptableEditorWidgetsModule.h, строка 13 · prototype

```
void FScriptableEditorWidgetsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086752)

<a id="sym-1086785"></a>

## FActorGroupDetailsCustomization::CustomizeDetails

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 22 · function

```
void FActorGroupDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 22–99

```
25 Вызывает DetailLayout.HideProperty(GET_MEMBER_NAME_CHECKED(USequenceRecorderActorGroup, RecordedActors))
28 Вызывает DetailLayout.HideProperty(GET_MEMBER_NAME_CHECKED(USequenceRecorderActorGroup, GroupName))
30 Операция — DetailLayout.EditCategory(TEXT("Recording Groups")) .AddCustomRow(FText::FromString(TEXT("Group Selector"))).WholeRowContent() [ SNew(SHorizontalBox) .IsEnabled_Lambda([]() { return !FSequenceRecorder::Get().IsRecording(); }) .ToolTipText(LOCTEXT("ProfileName", "Select and edit the current sequence recorder group.")) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "ToolBar.Button") .OnGetMenuContent(this, &FActorGroupDetailsCustomization::FillRecordingProfileOptions) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ButtonContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 2.0f, 3.0f) [ SAssignNew(SequenceRecorderGroupNameTextBox, SEditableTextBox) .Text_Lambda([]() { TWeakObjectPtr<USequenceRecorderActorGroup> Group = FSequenceRecorder::Get().GetCurrentRecordingGroup(); if (Group.IsValid()) { return FText::FromName(Group->GroupName); } return FText::FromName(NAME_None); }) .IsEnabled_Lambda([]() { return FSequenceRecorder::Get().GetRecordingGroupNames().Num() > 0; }) .OnTextChanged_Lambda([this](const FText& InText) { FName ProfileAsName = *InText.ToString(); // Check to see that no other profile is using this name. const FSequenceRecorder& SeqRec = FSequenceRecorder::Get(); if( SeqRec.GetCurrentRecordingGroup().IsValid() && SeqRec.GetCurrentRecordingGroup()->GroupName != ProfileAsName && SeqRec.GetRecordingGroupNames().Contains(ProfileAsName)) { SequenceRecorderGroupNameTextBox->SetError(FText::Format(LOCTEXT("GroupNameAlreadyExists", "Group '{0}' already exists"), InText)); } else { SequenceRecorderGroupNameTextBox->SetError(FText::GetEmpty()); } }) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &FActorGroupDetailsCustomization::HandleRecordingGroupNameCommitted)) ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ CreateRecordingGroupButton(FEditorFontGlyphs::File, FSequenceRecorderCommands::Get().AddRecordingGroup) ] +SHorizontalBox::Slot() .AutoWidth() [ CreateRecordingGroupButton(FEditorFontGlyphs::Trash, FSequenceRecorderCommands::Get().RemoveRecordingGroup) ] ]
```

<a id="sym-1086786"></a>

## FActorGroupDetailsCustomization::CustomizeDetails::__anon397736d90102

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 34 · function

```
FActorGroupDetailsCustomization::CustomizeDetails::__anon397736d90102()
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Возвращает !FSequenceRecorder::Get().IsRecording()
```

<a id="sym-1086787"></a>

## FActorGroupDetailsCustomization::CustomizeDetails::__anon397736d90202

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 54 · function

```
FActorGroupDetailsCustomization::CustomizeDetails::__anon397736d90202()
```

Лямбда AST · строки 54–62

```
53 Захват лямбды — []
55 Объявляет — TWeakObjectPtr<USequenceRecorderActorGroup> Group = FSequenceRecorder::Get().GetCurrentRecordingGroup();
56 Если (Group.IsValid())
58   Возвращает FText::FromName(Group->GroupName)
61 Возвращает FText::FromName(NAME_None)
```

<a id="sym-1086788"></a>

## FActorGroupDetailsCustomization::CustomizeDetails::__anon397736d90302

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 64 · function

```
FActorGroupDetailsCustomization::CustomizeDetails::__anon397736d90302()
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — []
65 Возвращает FSequenceRecorder::Get().GetRecordingGroupNames().Num() > 0
```

<a id="sym-1086789"></a>

## FActorGroupDetailsCustomization::CustomizeDetails::__anon397736d90402

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 68 · function

```
FActorGroupDetailsCustomization::CustomizeDetails::__anon397736d90402(const FText& InText)
```

Лямбда AST · строки 68–83

```
67 Захват лямбды — [this]
69 Объявляет — FName ProfileAsName = *InText.ToString();
72 Объявляет — const FSequenceRecorder& SeqRec = FSequenceRecorder::Get();
73 Если ( SeqRec.GetCurrentRecordingGroup().IsValid() && SeqRec.GetCurrentRecordingGroup()->GroupName != ProfileAsName && SeqRec.GetRecordingGroupNames().Contains(ProfileAsName))
77   Вызывает SequenceRecorderGroupNameTextBox->SetError(FText::Format(LOCTEXT("GroupNameAlreadyExists", "Group '{0}' already exists"), InText))
79 Иначе
81   Вызывает SequenceRecorderGroupNameTextBox->SetError(FText::GetEmpty())
```

<a id="sym-1086790"></a>

## FActorGroupDetailsCustomization::CreateRecordingGroupButton

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 101 · function

```
TSharedRef<SWidget> FActorGroupDetailsCustomization::CreateRecordingGroupButton(const FText & InGlyph,TSharedPtr<FUICommandInfo> InCommand)
```

AST · строки 101–138

```
103 Вызывает check(InCommand.IsValid())
105 Объявляет — TWeakPtr<FUICommandInfo> LocalCommandPtr = InCommand;
106 Возвращает SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ToolTipText(InCommand->GetDescription()) .IsEnabled_Lambda([this, LocalCommandPtr]() { return SequenceRecorder.Pin()->GetCommandList()->CanExecuteAction(LocalCommandPtr.Pin().ToSharedRef()); }) .OnClicked(FOnClicked::CreateLambda([this, LocalCommandPtr]() { return SequenceRecorder.Pin()->GetCommandList()->ExecuteAction(LocalCommandPtr.Pin().ToSharedRef()) ? FReply::Handled() : FReply::Unhandled(); })) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(InGlyph) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ SNew(STextBlock) .Text(InCommand->GetLabel()) ] ]
```

<a id="sym-1086791"></a>

## FActorGroupDetailsCustomization::CreateRecordingGroupButton::__anon397736d90502

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 112 · function

```
FActorGroupDetailsCustomization::CreateRecordingGroupButton::__anon397736d90502()
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [this, LocalCommandPtr]
113 Возвращает SequenceRecorder.Pin()->GetCommandList()->CanExecuteAction(LocalCommandPtr.Pin().ToSharedRef())
```

<a id="sym-1086792"></a>

## FActorGroupDetailsCustomization::CreateRecordingGroupButton::__anon397736d90602

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 116 · function

```
FActorGroupDetailsCustomization::CreateRecordingGroupButton::__anon397736d90602()
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this, LocalCommandPtr]
117 Возвращает SequenceRecorder.Pin()->GetCommandList()->ExecuteAction(LocalCommandPtr.Pin().ToSharedRef()) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1086793"></a>

## FActorGroupDetailsCustomization::FillRecordingProfileOptions

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 140 · function

```
TSharedRef<SWidget> FActorGroupDetailsCustomization::FillRecordingProfileOptions()
```

AST · строки 140–200

```
142 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
143 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, SequenceRecorder.Pin()->GetCommandList());
145 Объявляет — TSharedPtr<SSequenceRecorder> LocalSequenceRecorder = SequenceRecorder.Pin();
146 Объявляет — const FSequenceRecorderCommands& Commands = FSequenceRecorderCommands::Get();
147 Вызывает MenuBuilder.BeginSection("CurrentActorGroup", LOCTEXT("CurrentRecordingActorGroupMenu", "Current Actor Group"))
149 Вызывает MenuBuilder.AddMenuEntry(Commands.DuplicateRecordingGroup)
151 Вызывает MenuBuilder.EndSection()
153 Вызывает MenuBuilder.BeginSection("RecordingActorGroup", LOCTEXT("RecordingActorGroupMenu", "Recording Actor Group"))
155 Объявляет — TArray<FName> GroupNames;
156 Вызывает GroupNames.Add(NAME_None)
157 Вызывает GroupNames.Append(FSequenceRecorder::Get().GetRecordingGroupNames())
160 Цикл — for (int32 GroupIdx = GroupNames.Num() - 1; GroupIdx > 0; --GroupIdx)
162   Если (GroupNames[GroupIdx] == NAME_None)
164     Вызывает GroupNames.RemoveAtSwap(GroupIdx)
168 Перебор — for (FName GroupName : GroupNames)
170   Объявляет — FUIAction Action;
172   Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda([GroupName, LocalSequenceRecorder]() { //Ensure focus is removed because the menu has already closed and the cached value (the one the user has typed) is going to apply to the new profile FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::SetDirectly); LocalSequenceRecorder->HandleLoadRecordingActorGroup(GroupName); })
179   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda([GroupName]() { TWeakObjectPtr<USequenceRecorderActorGroup> ActiveGroup = FSequenceRecorder::Get().GetCurrentRecordingGroup(); return (ActiveGroup.IsValid() && ActiveGroup->GroupName == GroupName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
185   Объявляет — TSharedRef<SWidget> RecordingGroupButton = SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(GroupName.ToString())) ];
194   Вызывает MenuBuilder.AddMenuEntry(Action, RecordingGroupButton, NAME_None, TAttribute<FText>(), EUserInterfaceActionType::Check)
197 Вызывает MenuBuilder.EndSection()
199 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1086794"></a>

## FActorGroupDetailsCustomization::FillRecordingProfileOptions::__anon397736d90702

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 173 · function

```
FActorGroupDetailsCustomization::FillRecordingProfileOptions::__anon397736d90702()
```

Лямбда AST · строки 173–177

```
172 Захват лямбды — [GroupName, LocalSequenceRecorder]
175 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::SetDirectly)
176 Вызывает LocalSequenceRecorder->HandleLoadRecordingActorGroup(GroupName)
```

<a id="sym-1086795"></a>

## FActorGroupDetailsCustomization::FillRecordingProfileOptions::__anon397736d90802

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 180 · function

```
FActorGroupDetailsCustomization::FillRecordingProfileOptions::__anon397736d90802()
```

Лямбда AST · строки 180–183

```
179 Захват лямбды — [GroupName]
181 Объявляет — TWeakObjectPtr<USequenceRecorderActorGroup> ActiveGroup = FSequenceRecorder::Get().GetCurrentRecordingGroup();
182 Возвращает (ActiveGroup.IsValid() && ActiveGroup->GroupName == GroupName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1086796"></a>

## FActorGroupDetailsCustomization::HandleRecordingGroupNameCommitted

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.cpp, строка 202 · function

```
void FActorGroupDetailsCustomization::HandleRecordingGroupNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 202–247

```
204 Вызывает SequenceRecorderGroupNameTextBox->SetError(FText::GetEmpty())
206 Если (InCommitType != ETextCommit::OnCleared)
209   Объявляет — TWeakObjectPtr<USequenceRecorderActorGroup> CurrentGroup = FSequenceRecorder::Get().GetCurrentRecordingGroup();
210   Если (CurrentGroup.IsValid())
212     Объявляет — const TArray<FName> ExistingGroupNames = FSequenceRecorder::Get().GetRecordingGroupNames();
213     Объявляет — const FString NewNameAsString = InText.ToString();
214     Объявляет — FName NewName = FName(*NewNameAsString);
218     Если (CurrentGroup->GroupName == NewName)
220       Завершает вызов без значения
225     Если (ExistingGroupNames.Contains(NewName))
227       Записывает в NewName значение FName(*SequenceRecorderUtils::MakeNewGroupName(*CurrentGroup.Get()->SequenceRecordingBasePath.Path, InText.ToString(), ExistingGroupNames))
231     Записывает в CurrentGroup->GroupName значение NewName
232     Записывает в CurrentGroup->SequenceName значение NewNameAsString
233     Записывает в CurrentGroup->TargetLevelSequence значение nullptr
235     Перебор — for (UActorRecording* ActorRecording : CurrentGroup->RecordedActors)
237       Если (ActorRecording != nullptr)
239         Записывает в ActorRecording->TakeNumber значение 1
244     Вызывает SequenceRecorder.Pin()->HandleLoadRecordingActorGroup(NewName)
```

<a id="sym-1086797"></a>

## FActorGroupDetailsCustomization::MakeInstance

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.h, строка 18 · function

```
TSharedRef<IDetailCustomization> FActorGroupDetailsCustomization::MakeInstance(TWeakPtr<SSequenceRecorder> InSequenceRecorder)
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FActorGroupDetailsCustomization(InSequenceRecorder))
```

<a id="sym-1086798"></a>

## FActorGroupDetailsCustomization::FActorGroupDetailsCustomization

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.h, строка 23 · function

```
FActorGroupDetailsCustomization::FActorGroupDetailsCustomization(TWeakPtr<SSequenceRecorder> InSequenceRecorder)
```

Выполняет присваивание SequenceRecorder из InSequenceRecorder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в SequenceRecorder значение InSequenceRecorder
```

<a id="sym-1086799"></a>

## FActorGroupDetailsCustomization::CustomizeDetails

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.h, строка 29 · prototype

```
void FActorGroupDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086785)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1086800"></a>

## FActorGroupDetailsCustomization::CreateRecordingGroupButton

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.h, строка 32 · prototype

```
TSharedRef<SWidget> FActorGroupDetailsCustomization::CreateRecordingGroupButton(const FText & InGlyph,TSharedPtr<FUICommandInfo> InCommand)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086790)

<a id="sym-1086801"></a>

## FActorGroupDetailsCustomization::FillRecordingProfileOptions

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.h, строка 33 · prototype

```
TSharedRef<SWidget> FActorGroupDetailsCustomization::FillRecordingProfileOptions()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086793)

<a id="sym-1086802"></a>

## FActorGroupDetailsCustomization::HandleRecordingGroupNameCommitted

Source/Editor/SequenceRecorder/Private/ActorGroupDetailsCustomization.h, строка 34 · prototype

```
void FActorGroupDetailsCustomization::HandleRecordingGroupNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086796)

<a id="sym-1086803"></a>

## UActorRecording::UActorRecording

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 37 · function

```
UActorRecording::UActorRecording(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–53

```
38 Инициализирует — : Super(ObjectInitializer) , ActorSettings(this)
41 Записывает в TakeNumber значение 1
42 Записывает в bActive значение true
43 Записывает в bCreateLevelSequence значение false
44 Записывает в bWasSpawnedPostRecord значение false
45 Вызывает Guid.Invalidate()
46 Записывает в bNewComponentAddedWhileRecording значение false
48 Если (!HasAnyFlags(RF_ClassDefaultObject))
50   Объявляет — const USequenceRecorderSettings* Settings = GetDefault<USequenceRecorderSettings>();
51   Записывает в AnimationSettings значение Settings->DefaultAnimationSettings
```

<a id="sym-1086804"></a>

## UActorRecording::IsRelevantForRecording

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 55 · function

```
bool UActorRecording::IsRelevantForRecording(AActor * Actor)
```

AST · строки 55–78

```
57 Объявляет — const USequenceRecorderSettings* Settings = GetDefault<USequenceRecorderSettings>();
60 Если (!Settings->bRecordSequencerSpawnedActors && Actor->ActorHasTag(SequencerActorTag))
62   Возвращает false
65 Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents(Actor);
66 Перебор — for(UActorComponent* ActorComponent : ActorComponents)
68   Перебор — for (const FPropertiesToRecordForClass& PropertiesToRecordForClass : Settings->ClassesAndPropertiesToRecord)
70     Если (PropertiesToRecordForClass.Class != nullptr && ActorComponent->IsA(PropertiesToRecordForClass.Class))
72       Возвращает true
77 Возвращает false
```

<a id="sym-1086805"></a>

## UActorRecording::StartRecording

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 80 · function

```
bool UActorRecording::StartRecording(ULevelSequence * CurrentSequence,float CurrentSequenceTime,const FString & BaseAssetPath,const FString & SessionName)
```

AST · строки 80–181

```
82 Если (!bActive)
84   Возвращает false
87 Объявляет — const USequenceRecorderSettings* Settings = GetDefault<USequenceRecorderSettings>();
89 Объявляет — AActor* Actor = GetActorToRecord();
91 Если (Actor && bCreateLevelSequence)
93   Объявляет — FString AssetPath = BaseAssetPath / GetTargetName(Actor);
95   Записывает в TakeNumber значение SequenceRecorderUtils::GetNewTakeNumber(AssetPath, GetTargetName(Actor), SessionName, TakeNumber)
96   Объявляет — FString TakeName = SequenceRecorderUtils::MakeTakeName(GetTargetName(Actor), SessionName, TakeNumber);
98   Если (TargetLevelSequence != nullptr)
100     Записывает в CurrentSequence значение TargetLevelSequence
102     Если (ShouldDuplicateLevelSequence())
104       Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
106       Записывает в CurrentSequence значение CastChecked<ULevelSequence>(SequenceRecorderUtils::DuplicateAsset(AssetPath, TakeName, TargetLevelSequence))
108       Записывает в TargetLevelSequence значение CurrentSequence
111   Иначе
113     Записывает в CurrentSequence значение SequenceRecorderUtils::MakeNewAsset<ULevelSequence>(AssetPath, TakeName)
115     Если (CurrentSequence)
117       Вызывает CurrentSequence->Initialize()
120     Если (bCreateLevelSequence)
122       Записывает в TargetLevelSequence значение CurrentSequence
126   Если (CurrentSequence)
128     Вызывает FAssetRegistryModule::AssetCreated(CurrentSequence)
132 Записывает в bNewComponentAddedWhileRecording значение false
133 Вызывает DuplicatedDynamicComponents.Reset()
135 Если (Actor)
137   Если (TargetAnimation != nullptr)
139     Объявляет — IAssetEditorInstance* EditorInstance = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(TargetAnimation, false);
140     Если (EditorInstance)
142       Вызывает UE_LOGF(LogAnimation, Log, "Closing '%ls' so we don't invalidate the open version when unloading it.", *TargetAnimation->GetName())
143       Вызывает EditorInstance->CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
147   Если (CurrentSequence != nullptr)
149     Вызывает StartRecordingActorProperties(CurrentSequence, CurrentSequenceTime)
151   Иначе
153     Объявляет — FString AnimAssetPath;
154     Объявляет — FString AnimAssetName;
155     Если (TargetLevelSequence != nullptr)
157       Записывает в AnimAssetName значение TargetLevelSequence->GetName()
158       Записывает в AnimAssetPath значение FPaths::GetPath(TargetLevelSequence->GetPathName())
159       Если (Settings->AnimationSubDirectory.Len() > 0)
161         Обновляет AnimAssetPath операцией /= с Settings->AnimationSubDirectory
168     Если (AnimationSettings.bRemoveRootAnimation)
170       Записывает в AnimationSettings.bRecordInWorldSpace значение false
173     Объявляет — TSharedPtr<FMovieSceneAnimationSectionRecorder> AnimationRecorder = MakeShareable(new FMovieSceneAnimationSectionRecorder(AnimationSettings, TargetAnimation, AnimAssetPath, AnimAssetName));
174     Вызывает AnimationRecorder->CreateSection(GetActorToRecord(), nullptr, FGuid(), 0.0f)
175     Вызывает AnimationRecorder->Record(0.0f)
176     Вызывает SectionRecorders.Add(AnimationRecorder)
180 Возвращает true
```

<a id="sym-1086806"></a>

## UActorRecording::GetNonSceneActorComponents

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 183 · function

```
void UActorRecording::GetNonSceneActorComponents(TArray<UActorComponent * > & OutArray)
```

AST · строки 183–198

```
185 Если (GetActorToRecord() != nullptr)
187   Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents(GetActorToRecord());
188   Вызывает OutArray.Reserve(ActorComponents.Num())
189   Перебор — for(UActorComponent* ActorComponent: ActorComponents)
191     Если (!ActorComponent->IsA<USceneComponent>())
193       Вызывает OutArray.Add(ActorComponent)
```

<a id="sym-1086807"></a>

## UActorRecording::GetAllComponents

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 199 · function

```
void UActorRecording::GetAllComponents(TArray<UActorComponent * > & OutArray,bool bIncludeNonCDO)
```

AST · строки 199–203

```
201 Вызывает GetSceneComponents(OutArray, bIncludeNonCDO)
202 Вызывает GetNonSceneActorComponents(OutArray)
```

<a id="sym-1086808"></a>

## UActorRecording::GetSceneComponents

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 205 · function

```
void UActorRecording::GetSceneComponents(TArray<UActorComponent * > & OutArray,bool bIncludeNonCDO)
```

AST · строки 205–264

```
207 Объявляет — TArray<USceneComponent*> SceneComponents;
208 Если (GetActorToRecord() != nullptr)
210   Объявляет — USceneComponent* RootComponent = GetActorToRecord()->GetRootComponent();
211   Если (RootComponent)
216     Вызывает GetActorToRecord()->GetComponents(SceneComponents)
217     Вызывает OutArray.Add(RootComponent)
219     Перебор — for (USceneComponent* SceneComponent : SceneComponents)
221       Вызывает OutArray.Emplace(SceneComponent)
226   Объявляет — TInlineComponentArray<USceneComponent*> OwnedComponents(GetActorToRecord());
227   Перебор — for(USceneComponent* OwnedComponent : OwnedComponents)
229     Вызывает check(OwnedComponent)
230     Если (OwnedComponent->GetAttachParent() == nullptr && OwnedComponent != RootComponent)
232       Вызывает OutArray.Add(OwnedComponent)
236   Если (!bIncludeNonCDO)
238     Объявляет — AActor* CDO = Cast<AActor>(GetActorToRecord()->GetClass()->GetDefaultObject());
240     Объявляет — auto ShouldRemovePredicate = [&](UActorComponent* PossiblyRemovedComponent) { if (PossiblyRemovedComponent == nullptr) { return true; } // try to find a component with this name in the CDO for (UActorComponent* SearchComponent : CDO->GetComponents()) { if (SearchComponent->GetClass() == PossiblyRemovedComponent->GetClass() && SearchComponent->GetFName() == PossiblyRemovedComponent->GetFName()) { return false; } } // remove if its not found return true; };
261     Вызывает OutArray.RemoveAllSwap(ShouldRemovePredicate)
```

<a id="sym-1086809"></a>

## UActorRecording::GetSceneComponents::__anonf81544ea0102

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 241 · function

```
UActorRecording::GetSceneComponents::__anonf81544ea0102(UActorComponent* PossiblyRemovedComponent)
```

Лямбда AST · строки 241–259

```
240 Захват лямбды — [&]
242 Если (PossiblyRemovedComponent == nullptr)
244   Возвращает true
248 Перебор — for (UActorComponent* SearchComponent : CDO->GetComponents())
250   Если (SearchComponent->GetClass() == PossiblyRemovedComponent->GetClass() && SearchComponent->GetFName() == PossiblyRemovedComponent->GetFName())
253     Возвращает false
258 Возвращает true
```

<a id="sym-1086810"></a>

## UActorRecording::SyncTrackedComponents

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 266 · function

```
void UActorRecording::SyncTrackedComponents(bool bIncludeNonCDO)
```

AST · строки 266–301

```
268 Объявляет — TArray<UActorComponent*> NewComponentArray;
269 Вызывает GetAllComponents(NewComponentArray, bIncludeNonCDO)
272 Объявляет — TSet<UActorComponent*> ExpiredComponents;
273 Перебор — for (TWeakObjectPtr<UActorComponent>& WeakComponent : TrackedComponents)
275   Если (UActorComponent* Component = WeakComponent.Get())
277     Вызывает ExpiredComponents.Add(Component)
280 Перебор — for (UActorComponent* Component : NewComponentArray)
282   Вызывает ExpiredComponents.Remove(Component)
285 Перебор — for (TSharedPtr<IMovieSceneSectionRecorder>& SectionRecorder : SectionRecorders)
287   Если (UActorComponent* Component = Cast<UActorComponent>(SectionRecorder->GetSourceObject()))
289     Если (ExpiredComponents.Contains(Component))
291       Вызывает SectionRecorder->InvalidateObjectToRecord()
296 Вызывает TrackedComponents.Reset(NewComponentArray.Num())
297 Перебор — for(UActorComponent* ActorComponent : NewComponentArray)
299   Вызывает TrackedComponents.Add(ActorComponent)
```

<a id="sym-1086811"></a>

## UActorRecording::InvalidateObjectToRecord

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 303 · function

```
void UActorRecording::InvalidateObjectToRecord()
```

AST · строки 303–310

```
305 Записывает в ActorToRecord значение nullptr
306 Перебор — for(auto& SectionRecorder : SectionRecorders)
308   Вызывает SectionRecorder->InvalidateObjectToRecord()
```

<a id="sym-1086812"></a>

## UActorRecording::ValidComponent

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 312 · function

```
bool UActorRecording::ValidComponent(UActorComponent * ActorComponent) const
```

AST · строки 312–327

```
314 Если (ActorComponent != nullptr)
316   Объявляет — const USequenceRecorderSettings* Settings = GetDefault<USequenceRecorderSettings>();
317   Перебор — for (const FPropertiesToRecordForClass& PropertiesToRecordForClass : Settings->ClassesAndPropertiesToRecord)
319     Если (PropertiesToRecordForClass.Class != nullptr && ActorComponent->IsA(PropertiesToRecordForClass.Class) && !ActorComponent->bIsEditorOnly)
321       Возвращает true
326 Возвращает false
```

<a id="sym-1086813"></a>

## UActorRecording::FindOrAddFolder

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 329 · function

```
void UActorRecording::FindOrAddFolder(UMovieScene * MovieScene)
```

AST · строки 329–366

```
331 Вызывает check(GetActorToRecord() != nullptr)
333 Объявляет — FName FolderName(NAME_None);
334 Если (GetActorToRecord()->IsA<ACharacter>() || GetActorToRecord()->IsA<ASkeletalMeshActor>())
336   Записывает в FolderName значение TEXT("Characters")
338 Иначе
338   Если (GetActorToRecord()->IsA<ACameraActor>() || GetActorToRecord()->IsA<ACameraRig_Crane>() || GetActorToRecord()->IsA<ACameraRig_Rail>())
340     Записывает в FolderName значение TEXT("Cameras")
342   Иначе
344     Записывает в FolderName значение TEXT("Misc")
348 Объявляет — UMovieSceneFolder* FolderToUse = nullptr;
349 Перебор — for(UMovieSceneFolder* Folder : MovieScene->GetRootFolders())
351   Если (Folder->GetFolderName() == FolderName)
353     Записывает в FolderToUse значение Folder
354     Выходит из ближайшего цикла или switch — break;
358 Если (FolderToUse == nullptr)
360   Записывает в FolderToUse значение NewObject<UMovieSceneFolder>(MovieScene, NAME_None, RF_Transactional)
361   Вызывает FolderToUse->SetFolderName(FolderName)
362   Вызывает MovieScene->AddRootFolder(FolderToUse)
365 Вызывает FolderToUse->AddChildObjectBinding(Guid)
```

<a id="sym-1086814"></a>

## UActorRecording::GetActiveLevelSequence

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 368 · function

```
ULevelSequence * UActorRecording::GetActiveLevelSequence(ULevelSequence * InLevelSequence)
```

AST · строки 368–376

```
370 Если (TargetLevelSequence != nullptr)
372   Возвращает TargetLevelSequence
375 Возвращает InLevelSequence
```

<a id="sym-1086815"></a>

## UActorRecording::ShouldDuplicateLevelSequence

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 378 · function

```
bool UActorRecording::ShouldDuplicateLevelSequence()
```

AST · строки 378–397

```
381 Если (TargetLevelSequence != nullptr)
383   Объявляет — FString TakeName = TargetLevelSequence->GetName();
384   Объявляет — FString TargetActorName;
385   Объявляет — FString TargetSessionName;
386   Объявляет — uint32 TargetTakeNumber;
387   Если (SequenceRecorderUtils::ParseTakeName(TakeName, TargetActorName, TargetSessionName, TargetTakeNumber))
389     Если (TargetTakeNumber != TakeNumber)
391       Возвращает true
396 Возвращает false
```

<a id="sym-1086816"></a>

## UActorRecording::GetTargetName

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 400 · function

```
FString UActorRecording::GetTargetName(AActor * InActor)
```

AST · строки 400–413

```
402 Если (!TargetName.IsEmpty())
404   Возвращает TargetName.ToString()
407 Если (InActor)
409   Возвращает InActor->GetActorLabel()
412 Возвращает FString()
```

<a id="sym-1086817"></a>

## UActorRecording::GetActorInSequence

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 416 · function

```
FGuid UActorRecording::GetActorInSequence(AActor * InActor,ULevelSequence * CurrentSequence)
```

AST · строки 416–433

```
418 Объявляет — FString ActorTargetName = GetTargetName(InActor);
420 Записывает в CurrentSequence значение GetActiveLevelSequence(CurrentSequence)
422 Объявляет — UMovieScene* MovieScene = CurrentSequence->GetMovieScene();
424 Цикл — for (int32 PossessableCount = 0; PossessableCount < MovieScene->GetPossessableCount(); ++PossessableCount)
426   Объявляет — const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(PossessableCount);
427   Если (Possessable.GetName() == ActorTargetName || Possessable.Tags.Contains(*InActor->GetActorLabel()))
429     Возвращает Possessable.GetGuid()
432 Возвращает FGuid()
```

<a id="sym-1086818"></a>

## UActorRecording::StartRecordingActorProperties

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 435 · function

```
void UActorRecording::StartRecordingActorProperties(ULevelSequence * CurrentSequence,float CurrentSequenceTime)
```

AST · строки 435–589

```
437 Записывает в CurrentSequence значение GetActiveLevelSequence(CurrentSequence)
439 Если (CurrentSequence != nullptr)
442   Объявляет — UMovieScene* MovieScene = CurrentSequence->GetMovieScene();
444   Объявляет — AActor* Actor = GetActorToRecord();
447   Объявляет — FString ObjectBindingName = GetTargetName(Actor);
448   Записывает в Guid значение GetActorInSequence(Actor, CurrentSequence)
451   Если (!Guid.IsValid())
453     Если (bRecordToPossessable)
455       Объявляет — UWorld* World = Actor->GetWorld();
456       Записывает в Guid значение MovieScene->AddPossessable(ObjectBindingName, Actor->GetClass())
457       Вызывает CurrentSequence->BindPossessableObject(Guid, *Actor, Actor->GetWorld())
458       Вызывает MovieScene->FindPossessable(Guid)->FixupPossessedObjectClass(CurrentSequence, World)
460     Иначе
462       Объявляет — FString TemplateName = MovieSceneHelpers::MakeUniqueBindingName(MovieScene, Actor->GetName());
464       Объявляет — AActor* ObjectTemplate = CastChecked<AActor>(CurrentSequence->MakeSpawnableTemplateFromInstance(*Actor, *TemplateName));
466       Если (ObjectTemplate)
468         Перебор — for (UActorComponent* Component : ObjectTemplate->GetComponents())
470           Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Component))
472             Вызывает SkeletalMeshComponent->SetAnimationMode(EAnimationMode::AnimationSingleNode)
473             Записывает в SkeletalMeshComponent->bEnableUpdateRateOptimizations значение false
474             Записывает в SkeletalMeshComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
475             Вызывает SkeletalMeshComponent->SetForcedLOD(1)
480         Если (ObjectTemplate->IsA(APawn::StaticClass()))
482           Объявляет — APawn* Pawn = CastChecked<APawn>(ObjectTemplate);
483           Записывает в Pawn->AutoPossessPlayer значение EAutoReceiveInput::Disabled
486         Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
487         Записывает в CreateBindingParams.bAllowCustomBinding значение true
488         Записывает в CreateBindingParams.bSpawnable значение true
489         Записывает в CreateBindingParams.BindingNameOverride значение ObjectBindingName
490         Записывает в Guid значение FSequencerUtilities::CreateOrReplaceBinding(nullptr, CurrentSequence, ObjectTemplate, CreateBindingParams)
496   Если (Guid.IsValid())
499     Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(Guid))
501       Если (!Possessable->Tags.Contains(*Actor->GetActorLabel()))
503         Вызывает Possessable->Tags.AddUnique(FName(*Actor->GetActorLabel()))
505       Вызывает Possessable->SetName(ObjectBindingName)
509     Вызывает FindOrAddFolder(MovieScene)
512     Объявляет — UMovieScene3DTransformSectionRecorderSettings* TransformSettings = ActorSettings.GetSettingsObject<UMovieScene3DTransformSectionRecorderSettings>();
513     Вызывает check(TransformSettings)
514     Если (!TransformSettings->bRecordTransforms)
516       Вызывает UE_LOGF(LogAnimation, Warning, "Transform recording is not enabled for '%ls'. Resulting animation may not match gameplay.", *Actor->GetActorLabel())
522     Объявляет — const bool bIncludeNonCDO = false;
523     Вызывает SyncTrackedComponents(bIncludeNonCDO)
525     Объявляет — TInlineComponentArray<USceneComponent*> SceneComponents(GetActorToRecord());
528     Объявляет — TInlineComponentArray<UActorComponent*> ValidActorComponents;
529     Перебор — for(TWeakObjectPtr<UActorComponent>& ActorComponent : TrackedComponents)
531       Если (ValidComponent(ActorComponent.Get()))
533         Вызывает ValidActorComponents.Add(ActorComponent.Get())
536         Объявляет — USceneComponent *SceneComponent = Cast<USceneComponent>(ActorComponent);
537         Если (SceneComponent)
539           Объявляет — TArray<USceneComponent*> ParentComponents;
540           Вызывает SceneComponent->GetParentComponents(ParentComponents)
541           Перебор — for (USceneComponent* ParentComponent : ParentComponents)
543             Вызывает ValidActorComponents.AddUnique(ParentComponent)
549     Вызывает ProcessNewComponentArray(ValidActorComponents)
551     Объявляет — TSharedPtr<FMovieSceneAnimationSectionRecorder> FirstAnimRecorder = nullptr;
552     Перебор — for(UActorComponent* ActorComponent : ValidActorComponents)
554       Объявляет — TSharedPtr<FMovieSceneAnimationSectionRecorder> AnimRecorder = StartRecordingComponentProperties(ActorComponent->GetFName(), ActorComponent, GetActorToRecord(), CurrentSequence, CurrentSequenceTime, AnimationSettings, TargetAnimation);
555       Если (!FirstAnimRecorder.IsValid() && AnimRecorder.IsValid() && GetActorToRecord()->IsA<ACharacter>())
557         Записывает в FirstAnimRecorder значение AnimRecorder
562     Если (FSequenceRecorder::Get().GetTransformRecorderFactory().CanRecordObject(GetActorToRecord()))
564       Объявляет — TSharedPtr<IMovieSceneSectionRecorder> Recorder = FSequenceRecorder::Get().GetTransformRecorderFactory().CreateSectionRecorder(TransformSettings->bRecordTransforms, FirstAnimRecorder);
565       Если (Recorder.IsValid())
567         Вызывает Recorder->CreateSection(GetActorToRecord(), MovieScene, Guid, CurrentSequenceTime)
568         Вызывает Recorder->Record(CurrentSequenceTime)
569         Вызывает SectionRecorders.Add(Recorder)
573     Объявляет — TArray<IMovieSceneSectionRecorderFactory*> ModularFeatures = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneSectionRecorderFactory>(MovieSceneSectionRecorderFactoryName);
574     Перебор — for (IMovieSceneSectionRecorderFactory* Factory : ModularFeatures)
576       Если (Factory->CanRecordObject(GetActorToRecord()))
578         Объявляет — TSharedPtr<IMovieSceneSectionRecorder> Recorder = Factory->CreateSectionRecorder(ActorSettings);
579         Если (Recorder.IsValid())
581           Вызывает Recorder->CreateSection(GetActorToRecord(), MovieScene, Guid, CurrentSequenceTime)
582           Вызывает Recorder->Record(CurrentSequenceTime)
583           Вызывает SectionRecorders.Add(Recorder)
```

<a id="sym-1086819"></a>

## UActorRecording::StartRecordingComponentProperties

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 591 · function

```
TSharedPtr<FMovieSceneAnimationSectionRecorder> UActorRecording::StartRecordingComponentProperties(const FName & BindingName,UActorComponent * ActorComponent,UObject * BindingContext,ULevelSequence * CurrentSequence,float CurrentSequenceTime,const FAnimationRecordingSettings & InAnimationSettings,UAnimSequence * InTargetSequence)
```

AST · строки 591–676

```
593 Записывает в CurrentSequence значение GetActiveLevelSequence(CurrentSequence)
596 Объявляет — UMovieScene* OwnerMovieScene = CurrentSequence->GetMovieScene();
598 Объявляет — FGuid PossessableGuid;
599 Цикл — for (int32 PossessableCount = 0; PossessableCount < OwnerMovieScene->GetPossessableCount(); ++PossessableCount)
601   Объявляет — const FMovieScenePossessable& Possessable = OwnerMovieScene->GetPossessable(PossessableCount);
602   Если (Possessable.GetParent() == Guid && Possessable.GetName() == BindingName.ToString() && Possessable.GetPossessedObjectClass() == ActorComponent->GetClass())
604     Записывает в PossessableGuid значение Possessable.GetGuid()
605     Выходит из ближайшего цикла или switch — break;
609 Если (!PossessableGuid.IsValid())
611   Записывает в PossessableGuid значение OwnerMovieScene->AddPossessable(BindingName.ToString(), ActorComponent->GetClass())
615 Объявляет — FMovieScenePossessable* ChildPossessable = OwnerMovieScene->FindPossessable(PossessableGuid);
616 Если (ensure(ChildPossessable))
618   Вызывает ChildPossessable->SetParent(Guid, OwnerMovieScene)
621 Вызывает CurrentSequence->BindPossessableObject(PossessableGuid, *ActorComponent, BindingContext)
623 Объявляет — const USequenceRecorderSettings* Settings = GetDefault<USequenceRecorderSettings>();
626 Объявляет — TSharedPtr<FMovieSceneAnimationSectionRecorder> AnimationRecorder = nullptr;
627 Если (FSequenceRecorder::Get().GetAnimationRecorderFactory().CanRecordObject(ActorComponent))
629   Объявляет — FString AnimAssetPath;
630   Объявляет — FString AnimAssetName;
631   Если (TargetLevelSequence != nullptr)
633     Записывает в AnimAssetName значение TargetLevelSequence->GetName()
634     Записывает в AnimAssetPath значение FPaths::GetPath(TargetLevelSequence->GetPathName())
635     Если (Settings->AnimationSubDirectory.Len() > 0)
637       Обновляет AnimAssetPath операцией /= с Settings->AnimationSubDirectory
641   Записывает в AnimationRecorder значение FSequenceRecorder::Get().GetAnimationRecorderFactory().CreateSectionRecorder(InTargetSequence, InAnimationSettings, AnimAssetPath, AnimAssetName)
642   Вызывает AnimationRecorder->CreateSection(ActorComponent, OwnerMovieScene, PossessableGuid, CurrentSequenceTime)
643   Вызывает AnimationRecorder->Record(CurrentSequenceTime)
644   Вызывает SectionRecorders.Add(AnimationRecorder)
648 Если (FSequenceRecorder::Get().GetTransformRecorderFactory().CanRecordObject(ActorComponent))
650   Объявляет — TSharedPtr<IMovieSceneSectionRecorder> Recorder = FSequenceRecorder::Get().GetTransformRecorderFactory().CreateSectionRecorder(true, nullptr);
651   Если (Recorder.IsValid())
653     Вызывает Recorder->CreateSection(ActorComponent, OwnerMovieScene, PossessableGuid, CurrentSequenceTime)
654     Вызывает Recorder->Record(CurrentSequenceTime)
655     Вызывает SectionRecorders.Add(Recorder)
660 Объявляет — TArray<IMovieSceneSectionRecorderFactory*> ModularFeatures = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneSectionRecorderFactory>(MovieSceneSectionRecorderFactoryName);
661 Перебор — for (IMovieSceneSectionRecorderFactory* Factory : ModularFeatures)
663   Если (Factory->CanRecordObject(ActorComponent))
665     Объявляет — TSharedPtr<IMovieSceneSectionRecorder> Recorder = Factory->CreateSectionRecorder(ActorSettings);
666     Если (Recorder.IsValid())
668       Вызывает Recorder->CreateSection(ActorComponent, OwnerMovieScene, PossessableGuid, CurrentSequenceTime)
669       Вызывает Recorder->Record(CurrentSequenceTime)
670       Вызывает SectionRecorders.Add(Recorder)
675 Возвращает AnimationRecorder
```

<a id="sym-1086820"></a>

## UActorRecording::Tick

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 678 · function

```
void UActorRecording::Tick(ULevelSequence * CurrentSequence,float CurrentSequenceTime)
```

AST · строки 678–701

```
680 Если (IsRecording())
682   Записывает в CurrentSequence значение GetActiveLevelSequence(CurrentSequence)
684   Если (CurrentSequence)
687     Объявляет — static TArray<UActorComponent*> ActorCompnents;
688     Вызывает GetAllComponents(ActorCompnents)
690     Если (TrackedComponents.Num() != ActorCompnents.Num())
692       Вызывает StartRecordingNewComponents(CurrentSequence, CurrentSequenceTime)
696   Перебор — for(auto& SectionRecorder : SectionRecorders)
698     Вызывает SectionRecorder->Record(CurrentSequenceTime)
```

<a id="sym-1086821"></a>

## UActorRecording::StopRecording

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 703 · function

```
bool UActorRecording::StopRecording(ULevelSequence * OriginalSequence,float CurrentSequenceTime)
```

AST · строки 703–828

```
705 Если (!bActive)
707   Возвращает false
710 Объявляет — ULevelSequence* CurrentSequence = GetActiveLevelSequence(OriginalSequence);
712 Объявляет — FString ActorName;
713 Если (CurrentSequence)
715   Объявляет — UMovieScene* MovieScene = CurrentSequence->GetMovieScene();
716   Вызывает check(MovieScene)
718   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(Guid);
719   Если (Possessable)
721     Записывает в ActorName значение Possessable->GetName()
725 Объявляет — FScopedSlowTask SlowTask((float)SectionRecorders.Num() + 1.0f, FText::Format(NSLOCTEXT("SequenceRecorder", "ProcessingActor", "Processing Actor {0}"), FText::FromString(ActorName)));
728 Перебор — for(auto& SectionRecorder : SectionRecorders)
730   Вызывает SlowTask.EnterProgressFrame()
732   Вызывает SectionRecorder->FinalizeSection(CurrentSequenceTime)
735 Вызывает SlowTask.EnterProgressFrame()
737 Вызывает SectionRecorders.Empty()
739 Если (TargetLevelSequence != nullptr)
742   Вызывает SequenceRecorderUtils::ExtendSequencePlaybackRange(TargetLevelSequence)
744   Объявляет — const USequenceRecorderSettings* Settings = GetDefault<USequenceRecorderSettings>();
745   Если (Settings->bAutoSaveAsset || GEditor == nullptr)
747     Вызывает SequenceRecorderUtils::SaveAsset(TargetLevelSequence)
752 Если (CurrentSequence && OriginalSequence && OriginalSequence != CurrentSequence)
754   Объявляет — UMovieScene* MovieScene = OriginalSequence->GetMovieScene();
755   Объявляет — UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(MovieScene->FindTrack(UMovieSceneSubTrack::StaticClass()));
756   Если (!SubTrack)
758     Записывает в SubTrack значение Cast<UMovieSceneSubTrack>(MovieScene->AddTrack(UMovieSceneSubTrack::StaticClass()))
762   Объявляет — FString CurrentActorName;
763   Объявляет — FString CurrentSessionName;
764   Объявляет — uint32 CurrentTakeNumber;
765   Объявляет — TOptional<int32> RowIndex;
766   Объявляет — TOptional<int32> NewTakeNumber;
767   Если (SequenceRecorderUtils::ParseTakeName(CurrentSequence->GetName(), CurrentActorName, CurrentSessionName, CurrentTakeNumber))
769     Записывает в NewTakeNumber значение CurrentTakeNumber + 1
771     Перебор — for (UMovieSceneSection* Section : SubTrack->GetAllSections())
773       Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
774       Объявляет — UMovieSceneSequence* SubSequence = SubSection->GetSequence();
775       Если (SubSequence)
777         Объявляет — FString SubActorName;
778         Объявляет — FString SubSessionName;
779         Объявляет — uint32 SubTakeNumber;
780         Если (SequenceRecorderUtils::ParseTakeName(SubSequence->GetName(), SubActorName, SubSessionName, SubTakeNumber))
782           Если (SubActorName == CurrentActorName && SubSessionName == CurrentSessionName)
784             Записывает в RowIndex значение Section->GetRowIndex()
785             Вызывает SubTrack->RemoveSection(*Section)
786             Выходит из ближайшего цикла или switch — break;
794   Если (!RowIndex.IsSet())
796     Записывает в RowIndex значение SubTrack->GetMaxRowIndex() + 1
799   Объявляет — FFrameNumber RecordStartTime = OriginalSequence->GetMovieScene()->GetPlaybackRange().GetLowerBoundValue();
800   Объявляет — UMovieSceneSubSection* SubSection = SubTrack->AddSequence(CurrentSequence, RecordStartTime, UE::MovieScene::DiscreteSize(CurrentSequence->GetMovieScene()->GetPlaybackRange()));
802   Если (SubSection->GetAutoSizeRange().IsSet())
804     Вызывает SubSection->SetRange(SubSection->GetAutoSizeRange().GetValue())
807   Вызывает SubSection->SetRowIndex(RowIndex.GetValue())
809   Вызывает SubTrack->FixRowIndices()
812   Если (NewTakeNumber.IsSet())
814     Записывает в TakeNumber значение NewTakeNumber.GetValue()
819 Если (AActor* Actor = ActorToRecord.Get())
821   Если (AActor* EditorActor = EditorUtilities::GetEditorWorldCounterpartActor(Actor))
823     Записывает в ActorToRecord значение EditorActor
827 Возвращает true
```

<a id="sym-1086822"></a>

## UActorRecording::IsRecording

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 830 · function

```
bool UActorRecording::IsRecording() const
```

AST · строки 830–833

```
832 Возвращает GetActorToRecord() && SectionRecorders.Num() > 0
```

<a id="sym-1086823"></a>

## UActorRecording::GetActorToRecord

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 835 · function

```
AActor * UActorRecording::GetActorToRecord() const
```

AST · строки 835–850

```
837 Если (AActor* AssignedActor = ActorToRecord.Get())
839   Объявляет — AActor* OutActor = EditorUtilities::GetSimWorldCounterpartActor(AssignedActor);
841   Если (OutActor != nullptr)
843     Возвращает OutActor
846   Возвращает AssignedActor
849 Возвращает nullptr
```

<a id="sym-1086824"></a>

## UActorRecording::SetActorToRecord

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 852 · function

```
void UActorRecording::SetActorToRecord(AActor * InActor)
```

AST · строки 852–869

```
854 Записывает в ActorToRecord значение InActor
856 Если (InActor != nullptr)
858   Записывает в bRecordToPossessable значение false
860   Объявляет — const USequenceRecorderSettings* Settings = GetDefault<USequenceRecorderSettings>();
861   Перебор — for (const FSettingsForActorClass& SettingsForActorClass : Settings->PerActorSettings)
863     Если (InActor->GetClass()->IsChildOf(SettingsForActorClass.Class))
865       Записывает в bRecordToPossessable значение SettingsForActorClass.bRecordToPossessable
```

<a id="sym-1086825"></a>

## UActorRecording::PostEditChangeProperty

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 871 · function

```
void UActorRecording::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 871–889

```
873 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UActorRecording, ActorToRecord))
875   Если (AActor* Actor = GetActorToRecord())
877     Записывает в bRecordToPossessable значение false
879     Объявляет — const USequenceRecorderSettings* Settings = GetDefault<USequenceRecorderSettings>();
880     Перебор — for (const FSettingsForActorClass& SettingsForActorClass : Settings->PerActorSettings)
882       Если (Actor->GetClass()->IsChildOf(SettingsForActorClass.Class))
884         Записывает в bRecordToPossessable значение SettingsForActorClass.bRecordToPossessable
```

<a id="sym-1086826"></a>

## FindParentComponentOwnerClassName

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 891 · function

```
FName FindParentComponentOwnerClassName(UActorComponent * ActorComponent,UBlueprint * Blueprint)
```

AST · строки 891–911

```
893 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(ActorComponent);
894 Если (SceneComponent->GetAttachParent())
896   Объявляет — FName AttachName = SceneComponent->GetAttachParent()->GetFName();
899   Цикл с условием — while(Blueprint)
901     Если (Blueprint->SimpleConstructionScript->FindSCSNode(AttachName) != nullptr)
903       Возвращает Blueprint->GetFName()
906     Записывает в Blueprint значение Cast<UBlueprint>(Blueprint->GeneratedClass->GetSuperClass()->ClassGeneratedBy)
910 Возвращает NAME_None
```

<a id="sym-1086827"></a>

## GetAttachmentDepth

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 913 · function

```
int32 GetAttachmentDepth(USceneComponent * Component)
```

AST · строки 913–925

```
915 Объявляет — int32 Depth = 0;
917 Объявляет — USceneComponent* Parent = Component->GetAttachParent();
918 Цикл с условием — while (Parent)
920   Операция — ++Depth
921   Записывает в Parent значение Parent->GetAttachParent()
924 Возвращает Depth
```

<a id="sym-1086828"></a>

## UActorRecording::ProcessNewComponentArray

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 927 · function

```
void UActorRecording::ProcessNewComponentArray(TInlineComponentArray<UActorComponent * > & ProspectiveComponents) const
```

AST · строки 927–976

```
930 Объявляет — int32 LastIndex = ProspectiveComponents.Num();
931 Цикл — for (int32 Index = 0; Index < LastIndex; ++Index)
933   Объявляет — USceneComponent* NewComponent = Cast<USceneComponent>(ProspectiveComponents[Index]);
934   Если (NewComponent)
936     Объявляет — USceneComponent* Parent = NewComponent->GetAttachParent();
938     Цикл с условием — while (Parent)
940       Объявляет — TWeakObjectPtr<USceneComponent> WeakParent(Parent);
941       Если (TrackedComponents.Contains(WeakParent) || ProspectiveComponents.Contains(Parent) || Parent->GetOwner() != NewComponent->GetOwner())
943         Выходит из ближайшего цикла или switch — break;
945       Иначе
947         Вызывает ProspectiveComponents.Add(Parent)
950       Записывает в Parent значение Parent->GetAttachParent()
956 Объявляет — TMap<UActorComponent*, int32> AttachmentDepths;
957 Перебор — for (UActorComponent* ActorComponent : ProspectiveComponents)
959   Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(ActorComponent);
960   Если (SceneComponent)
962     Вызывает AttachmentDepths.Add(ActorComponent, GetAttachmentDepth(SceneComponent))
964   Иначе
966     Вызывает AttachmentDepths.Add(ActorComponent, 0)
970 Вызывает ProspectiveComponents.Sort( [&](UActorComponent& A, UActorComponent& B) { return *AttachmentDepths.Find(&A) < *AttachmentDepths.Find(&B); } )
```

<a id="sym-1086829"></a>

## UActorRecording::ProcessNewComponentArray::__anonf81544ea0202

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 972 · function

```
UActorRecording::ProcessNewComponentArray::__anonf81544ea0202(UActorComponent& A, UActorComponent& B)
```

Лямбда AST · строки 972–974

```
971 Захват лямбды — [&]
973 Возвращает *AttachmentDepths.Find(&A) < *AttachmentDepths.Find(&B)
```

<a id="sym-1086830"></a>

## UActorRecording::StartRecordingNewComponents

Source/Editor/SequenceRecorder/Private/ActorRecording.cpp, строка 978 · function

```
void UActorRecording::StartRecordingNewComponents(ULevelSequence * CurrentSequence,float CurrentSequenceTime)
```

AST · строки 978–1106

```
980 Записывает в CurrentSequence значение GetActiveLevelSequence(CurrentSequence)
982 Если (GetActorToRecord() != nullptr)
985   Объявляет — TInlineComponentArray<UActorComponent*> NewComponents;
986   Объявляет — TArray<UActorComponent*> ActorComponents;
987   Вызывает GetAllComponents(ActorComponents)
988   Перебор — for(UActorComponent* ActorComponent : ActorComponents)
990     Если (ValidComponent(ActorComponent))
992       Объявляет — TWeakObjectPtr<UActorComponent> WeakActorComponent(ActorComponent);
993       Объявляет — int32 FoundIndex = TrackedComponents.Find(WeakActorComponent);
994       Если (FoundIndex == INDEX_NONE)
997         Вызывает NewComponents.Add(ActorComponent)
1002   Вызывает ProcessNewComponentArray(NewComponents)
1004   Объявляет — UMovieScene* MovieScene = CurrentSequence->GetMovieScene();
1005   Вызывает check(MovieScene)
1007   Объявляет — FAnimationRecordingSettings ComponentAnimationSettings = AnimationSettings;
1008   Записывает в ComponentAnimationSettings.bRemoveRootAnimation значение false
1009   Записывает в ComponentAnimationSettings.bRecordInWorldSpace значение false
1011   Объявляет — const USequenceRecorderSettings* Settings = GetDefault<USequenceRecorderSettings>();
1012   Если (!bRecordToPossessable)
1014     Объявляет — TSharedRef<UE::MovieScene::FSharedPlaybackState> TransientPlaybackState = MovieSceneHelpers::CreateTransientSharedPlaybackState(GetActorToRecord()->GetWorld(), CurrentSequence);
1016     Объявляет — AActor* ObjectTemplate = Cast<AActor>(MovieSceneHelpers::GetObjectTemplate(CurrentSequence, Guid, TransientPlaybackState, 0));
1018     Перебор — for (UActorComponent* ActorComponent : NewComponents)
1021       Объявляет — FName NewName;
1022       Если (ActorComponent->CreationMethod != EComponentCreationMethod::SimpleConstructionScript)
1025         Записывает в NewName значение *FString::Printf(TEXT("Dynamic%s"), *ActorComponent->GetFName().GetPlainNameString())
1026         Вызывает NewName.SetNumber(1)
1027         Цикл с условием — while (FindObjectFast<UObject>(ObjectTemplate, NewName))
1029           Вызывает NewName.SetNumber(NewName.GetNumber() + 1)
1032         Объявляет — USceneComponent* TemplateRoot = ObjectTemplate->GetRootComponent();
1033         Объявляет — USceneComponent* AttachToComponent = nullptr;
1036         Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(ActorComponent);
1037         Если (SceneComponent)
1039           Объявляет — USceneComponent* AttachParent = SceneComponent->GetAttachParent();
1040           Если (AttachParent != nullptr)
1044             Если (TWeakObjectPtr<UActorComponent>* DuplicatedComponent = DuplicatedDynamicComponents.Find(AttachParent))
1046               Объявляет — UActorComponent* LocalActorComponent = DuplicatedComponent->Get();
1047               Записывает в AttachToComponent значение Cast<USceneComponent>(LocalActorComponent)
1051             Если (!AttachToComponent)
1053               Объявляет — FName AttachName = SceneComponent->GetAttachParent()->GetFName();
1055               Перебор — for (UActorComponent* Component : ObjectTemplate->GetComponents())
1057                 Если (USceneComponent* Child = Cast<USceneComponent>(Component))
1059                   Вызывает CA_SUPPRESS(28182)
1060                   Если (Child->GetFName() == AttachName)
1062                     Записывает в AttachToComponent значение Child
1063                     Выходит из ближайшего цикла или switch — break;
1070           Если (!AttachToComponent)
1072             Записывает в AttachToComponent значение ObjectTemplate->GetRootComponent()
1075           Объявляет — USceneComponent* NewTemplateComponent = Cast<USceneComponent>(StaticDuplicateObject(SceneComponent, ObjectTemplate, NewName, RF_AllFlags & ~RF_Transient));
1076           Вызывает NewTemplateComponent->AttachToComponent(AttachToComponent, FAttachmentTransformRules::KeepRelativeTransform, SceneComponent->GetAttachSocketName())
1078           Вызывает ObjectTemplate->AddInstanceComponent(NewTemplateComponent)
1080           Вызывает DuplicatedDynamicComponents.Add(ActorComponent, TWeakObjectPtr< USceneComponent >( NewTemplateComponent ) )
1083       Иначе
1085         Записывает в NewName значение ActorComponent->GetFName()
1088       Вызывает StartRecordingComponentProperties(NewName, ActorComponent, GetActorToRecord(), CurrentSequence, CurrentSequenceTime, ComponentAnimationSettings, nullptr)
1090       Записывает в bNewComponentAddedWhileRecording значение true
1093     Вызывает SyncTrackedComponents()
1095   Иначе
1097     Перебор — for (UActorComponent* ActorComponent : NewComponents)
1100       Вызывает StartRecordingComponentProperties(ActorComponent->GetFName(), ActorComponent, GetActorToRecord(), CurrentSequence, CurrentSequenceTime, ComponentAnimationSettings, nullptr)
1103     Вызывает SyncTrackedComponents()
```

<a id="sym-1086831"></a>

## FActorRecordingDetailsCustomization::CustomizeDetails

Source/Editor/SequenceRecorder/Private/ActorRecordingDetailsCustomization.cpp, строка 19 · function

```
void FActorRecordingDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 19–43

```
21 Объявляет — TSharedPtr<class IPropertyHandle> ActorSettingsHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UActorRecording, ActorSettings));
22 Вызывает ActorSettingsHandle->MarkHiddenByCustomization()
23 Объявляет — TSharedPtr<class IPropertyHandle> SettingsHandle = ActorSettingsHandle->GetChildHandle("Settings");
24 Вызывает SettingsHandle->MarkHiddenByCustomization()
26 Объявляет — uint32 NumSettingsObjects;
27 Вызывает SettingsHandle->GetNumChildren(NumSettingsObjects)
28 Цикл — for (uint32 SettingsObjectIndex = 0; SettingsObjectIndex < NumSettingsObjects; ++SettingsObjectIndex)
30   Объявляет — TSharedPtr<class IPropertyHandle> SettingsObjectHandle = SettingsHandle->GetChildHandle(SettingsObjectIndex);
31   Объявляет — UObject* SettingsObject = nullptr;
32   Если (SettingsObjectHandle->GetValue(SettingsObject) == FPropertyAccess::Success && SettingsObject != nullptr)
34     Объявляет — TArray<UObject*> ObjectArray;
35     Вызывает ObjectArray.Add(SettingsObject)
36     Цикл — for (TFieldIterator<FProperty> PropertyIt(SettingsObject->GetClass()); PropertyIt; ++PropertyIt)
38       Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(FObjectEditorUtils::GetCategoryFName(*PropertyIt));
39       Вызывает CategoryBuilder.AddExternalObjectProperty(ObjectArray, PropertyIt->GetFName())
```

<a id="sym-1086832"></a>

## FActorRecordingDetailsCustomization::MakeInstance

Source/Editor/SequenceRecorder/Private/ActorRecordingDetailsCustomization.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FActorRecordingDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FActorRecordingDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FActorRecordingDetailsCustomization)
```

<a id="sym-1086833"></a>

## FActorRecordingDetailsCustomization::CustomizeDetails

Source/Editor/SequenceRecorder/Private/ActorRecordingDetailsCustomization.h, строка 22 · prototype

```
void FActorRecordingDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086831)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1086834"></a>

## FActorRecordingSettings::FActorRecordingSettings

Source/Editor/SequenceRecorder/Private/ActorRecordingSettings.cpp, строка 14 · function

```
FActorRecordingSettings::FActorRecordingSettings()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1086835"></a>

## FActorRecordingSettings::FActorRecordingSettings

Source/Editor/SequenceRecorder/Private/ActorRecordingSettings.cpp, строка 18 · function

```
FActorRecordingSettings::FActorRecordingSettings(UObject * InOuter)
```

Выполняет присваивание Outer из InOuter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в Outer значение InOuter
```

<a id="sym-1086836"></a>

## FActorRecordingSettings::CreateSettingsObjectsFromFactory

Source/Editor/SequenceRecorder/Private/ActorRecordingSettings.cpp, строка 23 · function

```
void FActorRecordingSettings::CreateSettingsObjectsFromFactory()
```

AST · строки 23–34

```
25 Объявляет — TArray<IMovieSceneSectionRecorderFactory*> ModularFeatures = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneSectionRecorderFactory>("MovieSceneSectionRecorderFactory");
26 Перебор — for (IMovieSceneSectionRecorderFactory* Factory : ModularFeatures)
28   Объявляет — UObject* SettingsObject = Factory->CreateSettingsObject(Outer.Get() ? Outer.Get() : (UObject*)GetTransientPackage());
29   Если (SettingsObject)
31     Вызывает Settings.Add(SettingsObject)
```

<a id="sym-1086837"></a>

## FActorRecordingSettings::CreateSettingsObjectsIfNeeded

Source/Editor/SequenceRecorder/Private/ActorRecordingSettings.cpp, строка 36 · function

```
void FActorRecordingSettings::CreateSettingsObjectsIfNeeded() const
```

AST · строки 36–42

```
38 Если (Settings.Num() == 0)
40   Вызывает const_cast<FActorRecordingSettings*>(this)->CreateSettingsObjectsFromFactory()
```

<a id="sym-1086838"></a>

## FAnimationRecorder::FAnimationRecorder

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 39 · function

```
FAnimationRecorder::FAnimationRecorder()
```

AST · строки 39–51

```
40 Инициализирует — : AnimationObject(nullptr) , bRecordLocalToWorld(false) , bAutoSaveAsset(false) , bRemoveRootTransform(true) , bCheckDeltaTimeAtBeginning(true) , Interpolation(EAnimInterpolationType::Linear) , InterpMode(ERichCurveInterpMode::RCIM_Linear) , TangentMode(ERichCurveTangentMode::RCTM_Auto) , AnimationSerializer(nullptr)
50 Вызывает SetSampleRateAndLength(FAnimationRecordingSettings::DefaultSampleFrameRate, FAnimationRecordingSettings::DefaultMaximumLength)
```

<a id="sym-1086839"></a>

## FAnimationRecorder::~FAnimationRecorder

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 53 · function

```
FAnimationRecorder::~FAnimationRecorder()
```

Передаёт управление StopRecord с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает StopRecord(false)
```

<a id="sym-1086840"></a>

## FAnimationRecorder::SetSampleRateAndLength

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 58 · function

```
void FAnimationRecorder::SetSampleRateAndLength(FFrameRate SampleFrameRate,float LengthInSeconds)
```

AST · строки 58–82

```
60 Если (!SampleFrameRate.IsValid())
63   Записывает в SampleFrameRate значение FAnimationRecordingSettings::DefaultSampleFrameRate
66 Если (LengthInSeconds <= 0.f)
69   Записывает в LengthInSeconds значение FAnimationRecordingSettings::UnboundedMaximumLength
72 Записывает в RecordingRate значение SampleFrameRate
73 Если (LengthInSeconds == FAnimationRecordingSettings::UnboundedMaximumLength)
76   Записывает в MaxFrame значение UnBoundedFrameCount
78 Иначе
80   Записывает в MaxFrame значение SampleFrameRate.AsFrameNumber(LengthInSeconds)
```

<a id="sym-1086841"></a>

## FAnimationRecorder::SetAnimCompressionScheme

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 84 · function

```
bool FAnimationRecorder::SetAnimCompressionScheme(UAnimBoneCompressionSettings * Settings)
```

AST · строки 84–99

```
86 Если (AnimationObject)
88   Если (Settings == nullptr)
91     Записывает в Settings значение FAnimationUtils::GetDefaultAnimationRecorderBoneCompressionSettings()
94   Записывает в AnimationObject->BoneCompressionSettings значение Settings
95   Возвращает true
98 Возвращает false
```

<a id="sym-1086842"></a>

## FAnimationRecorder::SetCurrentFrameTimeGetter

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 101 · function

```
void FAnimationRecorder::SetCurrentFrameTimeGetter(TFunction<TOptional<FQualifiedFrameTime> ()> InGetCurrentTimeFunction)
```

AST · строки 101–104

```
103 Записывает в GetCurrentFrameTimeFunction значение MoveTemp(InGetCurrentTimeFunction)
```

<a id="sym-1086843"></a>

## PromptUserForAssetDetails

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 107 · function

```
bool PromptUserForAssetDetails(FString & AssetPath,FString & AssetName,FFrameRate & OutSampleRate,float & OutMaximumDuration)
```

AST · строки 107–120

```
109 Объявляет — TSharedRef<SCreateAnimationDlg> NewAnimDlg = SNew(SCreateAnimationDlg);
110 Если (NewAnimDlg->ShowModal() != EAppReturnType::Cancel)
112   Записывает в AssetPath значение NewAnimDlg->GetFullAssetPath()
113   Записывает в AssetName значение NewAnimDlg->GetAssetName()
114   Записывает в OutMaximumDuration значение NewAnimDlg->GetRecordingParameters()->GetRecordingDurationSeconds()
115   Записывает в OutSampleRate значение NewAnimDlg->GetRecordingParameters()->GetRecordingFrameRate()
116   Возвращает true
119 Возвращает false
```

<a id="sym-1086844"></a>

## FAnimationRecorder::TriggerRecordAnimation

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 122 · function

```
bool FAnimationRecorder::TriggerRecordAnimation(USkeletalMeshComponent * Component)
```

AST · строки 122–143

```
124 Объявляет — FString AssetPath;
125 Объявляет — FString AssetName;
127 Объявляет — FFrameRate SampleRate;
128 Объявляет — float MaximumLength;
130 Если (!Component || !Component->GetSkeletalMeshAsset() || !Component->GetSkeletalMeshAsset()->GetSkeleton())
132   Возвращает false
136 Если (PromptUserForAssetDetails(AssetPath, AssetName, SampleRate, MaximumLength))
138   Вызывает SetSampleRateAndLength(SampleRate, MaximumLength)
139   Возвращает TriggerRecordAnimation(Component, AssetPath, AssetName)
142 Возвращает false
```

<a id="sym-1086845"></a>

## FAnimationRecorder::TriggerRecordAnimation

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 145 · function

```
bool FAnimationRecorder::TriggerRecordAnimation(USkeletalMeshComponent * Component,const FString & InAssetPath,const FString & InAssetName)
```

AST · строки 145–205

```
147 Если (!Component || !Component->GetSkeletalMeshAsset() || !Component->GetSkeletalMeshAsset()->GetSkeleton())
149   Возвращает false
153 Объявляет — FText InvalidPathReason;
154 Объявляет — bool const bValidPackageName = FPackageName::IsValidLongPackageName(InAssetPath, false, &InvalidPathReason);
155 Если (bValidPackageName == false)
157   Вызывает UE_LOGF(LogAnimation, Log, "%ls is an invalid asset path, prompting user for new asset path. Reason: %ls", *InAssetPath, *InvalidPathReason.ToString())
160 Объявляет — FString ValidatedAssetPath = InAssetPath;
161 Объявляет — FString ValidatedAssetName = InAssetName;
163 Объявляет — UObject* Parent = bValidPackageName ? CreatePackage( *ValidatedAssetPath) : nullptr;
164 Если (Parent == nullptr)
167   Объявляет — FFrameRate SampleRate;
168   Объявляет — float MaximumLength;
170   Если (PromptUserForAssetDetails(ValidatedAssetPath, ValidatedAssetName, SampleRate, MaximumLength) == false)
172     Возвращает false
175   Вызывает SetSampleRateAndLength(SampleRate, MaximumLength)
177   Записывает в Parent значение CreatePackage( *ValidatedAssetPath)
180 Объявляет — UObject* const Object = LoadObject<UObject>(Parent, *ValidatedAssetName, nullptr, LOAD_Quiet, nullptr);
182 Если (Object)
184   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Error_AssetExist", "Asset with same name exists. Can't overwrite another asset"))
185   Возвращает false
189 Объявляет — const bool bExistingAnimSequence = FindObject<UAnimSequence>(Parent, *ValidatedAssetName) != nullptr;
190 Обновляет bTransactRecording операцией &= с bExistingAnimSequence
192 Объявляет — UAnimSequence* const NewSeq = NewObject<UAnimSequence>(Parent, *ValidatedAssetName, RF_Public | RF_Standalone);
193 Если (NewSeq)
196   Вызывает NewSeq->SetSkeleton(Component->GetSkeletalMeshAsset()->GetSkeleton())
198   Вызывает FAssetRegistryModule::AssetCreated(NewSeq)
199   Вызывает StartRecord(Component, NewSeq)
201   Возвращает true
204 Возвращает false
```

<a id="sym-1086846"></a>

## FAnimationRecorder::GetBoneTransforms

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 208 · function

```
void FAnimationRecorder::GetBoneTransforms(USkeletalMeshComponent * Component,TArray<FTransform> & BoneTransforms)
```

AST · строки 208–242

```
210 Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = Component->LeaderPoseComponent.Get();
211 Если (LeaderPoseComponentInst)
213   Объявляет — const TArray<FTransform>& SpaceBases = LeaderPoseComponentInst->GetComponentSpaceTransforms();
214   Вызывает BoneTransforms.Reset(BoneTransforms.Num())
215   Вызывает BoneTransforms.AddUninitialized(SpaceBases.Num())
216   Цикл — for(int32 BoneIndex = 0; BoneIndex < SpaceBases.Num(); BoneIndex++)
218     Если (BoneIndex < Component->GetLeaderBoneMap().Num())
220       Объявляет — int32 LeaderBoneIndex = Component->GetLeaderBoneMap()[BoneIndex];
223       Если (LeaderBoneIndex != INDEX_NONE && LeaderBoneIndex < SpaceBases.Num())
225         Записывает в BoneTransforms[BoneIndex] значение SpaceBases[LeaderBoneIndex]
227       Иначе
229         Записывает в BoneTransforms[BoneIndex] значение FTransform::Identity
232     Иначе
234       Записывает в BoneTransforms[BoneIndex] значение FTransform::Identity
238 Иначе
240   Записывает в BoneTransforms значение Component->GetComponentSpaceTransforms()
```

<a id="sym-1086847"></a>

## FAnimationRecorder::StartRecord

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 244 · function

```
void FAnimationRecorder::StartRecord(USkeletalMeshComponent * Component,UAnimSequence * InAnimationObject)
```

AST · строки 244–340

```
246 Записывает в TimePassed значение 0.0
247 Записывает в AnimationObject значение InAnimationObject
249 Если (!AnimationObject->BoneCompressionSettings)
251   Записывает в AnimationObject->BoneCompressionSettings значение FAnimationUtils::GetDefaultAnimationRecorderBoneCompressionSettings()
254 Вызывает FAnimationRecorder::GetBoneTransforms(Component, PreviousSpacesBases)
255 Записывает в PreviousAnimCurves значение Component->GetAnimationCurves()
256 Записывает в PreviousComponentToWorld значение Component->GetComponentTransform()
258 Записывает в LastFrame значение 0
260 Объявляет — IAnimationDataController& Controller = AnimationObject->GetController();
261 Вызывает Controller.SetModel(AnimationObject->GetDataModelInterface())
263 Вызывает Controller.OpenBracket(LOCTEXT("StartRecord_Bracket", "Starting Animation Recording"), bTransactRecording)
265 Вызывает Controller.InitializeModel()
267 Объявляет — const bool bKeepNotifiesAndCurves = CVarKeepNotifyAndCurvesOnAnimationRecord->GetInt() == 0 ? false : true;
268 Если (bKeepNotifiesAndCurves)
270   Вызывает Controller.RemoveAllBoneTracks(bTransactRecording)
272 Иначе
274   Вызывает AnimationObject->ResetAnimation()
277 Если (bRemoveExcludedCurves)
279   Объявляет — TArray<FName> CurvesToRemove;
280   Перебор — for (const FFloatCurve& FloatCurve : AnimationObject->GetDataModel()->GetFloatCurves())
282     Если (ShouldSkipName(FloatCurve.GetName()))
284       Вызывает CurvesToRemove.Add(FloatCurve.GetName())
287   Перебор — for (const FName& CurveName : CurvesToRemove)
289     Объявляет — const FAnimationCurveIdentifier CurveId(CurveName, ERawCurveTrackTypes::RCT_Float);
290     Вызывает Controller.RemoveCurve(CurveId, bTransactRecording)
294 Вызывает RecordedCurves.Reset()
295 Вызывает RecordedTimes.Empty()
297 Объявляет — USkeleton* AnimSkeleton = AnimationObject->GetSkeleton();
299 Цикл — for (int32 BoneIndex=0; BoneIndex <PreviousSpacesBases.Num(); ++BoneIndex)
302   Объявляет — const int32 BoneTreeIndex = AnimSkeleton->GetSkeletonBoneIndexFromMeshBoneIndex( Component->LeaderPoseComponent != nullptr ? Component->LeaderPoseComponent->GetSkinnedAsset() : Component->GetSkinnedAsset(), BoneIndex);
306   Если (BoneTreeIndex != INDEX_NONE)
309     Объявляет — const FName BoneTreeName = AnimSkeleton->GetReferenceSkeleton().GetBoneName(BoneTreeIndex);
310     Вызывает Controller.AddBoneCurve(BoneTreeName, bTransactRecording)
311     Вызывает RawTracks.AddDefaulted()
314 Если (bSetRetargetSourceAsset)
316   Записывает в AnimationObject->RetargetSource значение Component->GetSkeletalMeshAsset() ? AnimSkeleton->GetRetargetSourceForMesh(Component->GetSkeletalMeshAsset()) : NAME_None
317   Если (AnimationObject->RetargetSource == NAME_None)
319     Вызывает AnimationObject->SetRetargetSourceAsset(Component->GetSkeletalMeshAsset())
320     Вызывает AnimationObject->UpdateRetargetSourceAssetData()
323 Иначе
325   Если (AnimationObject->GetRetargetSourceAsset())
327     Вызывает AnimationObject->SetRetargetSourceAsset(nullptr)
328     Вызывает AnimationObject->UpdateRetargetSourceAssetData()
333 Если (Component->GetAnimInstance())
335   Вызывает RecordNotifies(Component, Component->GetAnimInstance()->NotifyQueue.AnimNotifies, 0.0f, 0.0f)
339 Вызывает Record(Component, PreviousComponentToWorld, PreviousSpacesBases, PreviousAnimCurves, 0)
```

<a id="sym-1086848"></a>

## FAnimationRecorder::ProcessNotifies

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 342 · function

```
void FAnimationRecorder::ProcessNotifies()
```

AST · строки 342–428

```
344 Если (AnimationObject == nullptr)
346   Завершает вызов без значения
350 Объявляет — const float PlayLength = AnimationObject->GetDataModel()->GetPlayLength();
353 Перебор — for (FRecordedAnimNotify& RecordedNotify : RecordingAnimNotifies)
355   Записывает в RecordedNotify.AnimNotifyEndTime значение PlayLength
356   Вызывает RecordedAnimNotifies.Add(RecordedNotify)
359 Вызывает RecordingAnimNotifies.Reset()
361 Перебор — for (FRecordedAnimNotify& RecordedNotify : RecordedAnimNotifies)
363   Вызывает RecordedNotify.NewNotifyEvent.SetTime(RecordedNotify.AnimNotifyStartTime)
364   Записывает в RecordedNotify.NewNotifyEvent.TriggerTimeOffset значение 0.0f
365   Записывает в RecordedNotify.NewNotifyEvent.EndTriggerTimeOffset значение 0.0f
367   Если (RecordedNotify.OriginalNotifyEvent->GetDuration() > 0.f)
369     Вызывает RecordedNotify.NewNotifyEvent.SetDuration(RecordedNotify.AnimNotifyEndTime - RecordedNotify.AnimNotifyStartTime)
373   Если (RecordedNotify.OriginalNotifyEvent->Notify)
375     Объявляет — UAnimNotify** FoundNotify = UniqueNotifies.Find(RecordedNotify.OriginalNotifyEvent->Notify);
376     Если (FoundNotify == nullptr)
378       Записывает в RecordedNotify.NewNotifyEvent.Notify значение Cast<UAnimNotify>(StaticDuplicateObject(RecordedNotify.NewNotifyEvent.Notify, AnimationObject))
379       Вызывает UniqueNotifies.Add(RecordedNotify.OriginalNotifyEvent->Notify, RecordedNotify.NewNotifyEvent.Notify)
381     Иначе
383       Записывает в RecordedNotify.NewNotifyEvent.Notify значение *FoundNotify
388   Если (RecordedNotify.OriginalNotifyEvent->NotifyStateClass)
390     Объявляет — UAnimNotifyState** FoundNotifyState = UniqueNotifyStates.Find(RecordedNotify.OriginalNotifyEvent->NotifyStateClass);
391     Если (FoundNotifyState == nullptr)
393       Записывает в RecordedNotify.NewNotifyEvent.NotifyStateClass значение Cast<UAnimNotifyState>(StaticDuplicateObject(RecordedNotify.NewNotifyEvent.NotifyStateClass, AnimationObject))
394       Вызывает UniqueNotifyStates.Add(RecordedNotify.OriginalNotifyEvent->NotifyStateClass, RecordedNotify.NewNotifyEvent.NotifyStateClass)
396     Иначе
398       Записывает в RecordedNotify.NewNotifyEvent.NotifyStateClass значение *FoundNotifyState
402   Вызывает AnimationObject->Notifies.Add(RecordedNotify.NewNotifyEvent)
406 Перебор — for (FAnimNotifyEvent& Event : AnimationObject->Notifies)
408   Если (Event.TrackIndex >= AnimationObject->AnimNotifyTracks.Num())
410     Вызывает AnimationObject->AnimNotifyTracks.SetNum(Event.TrackIndex + 1)
413     Объявляет — const int32 TrackNum = AnimationObject->AnimNotifyTracks.Num();
414     Цикл — for (int32 TrackIndex = 0; TrackIndex < TrackNum; ++TrackIndex)
416       Объявляет — FAnimNotifyTrack& Track = AnimationObject->AnimNotifyTracks[TrackIndex];
417       Записывает в Track.TrackName значение *FString::FromInt(TrackIndex + 1)
423 Цикл — for (int32 EventIndex = 0; EventIndex < AnimationObject->Notifies.Num(); ++EventIndex)
425   Объявляет — FAnimNotifyEvent& Event = AnimationObject->Notifies[EventIndex];
426   Вызывает AnimationObject->AnimNotifyTracks[Event.TrackIndex].Notifies.Add(&AnimationObject->Notifies[EventIndex])
```

<a id="sym-1086849"></a>

## FAnimationRecorder::ShouldSkipName

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 430 · function

```
bool FAnimationRecorder::ShouldSkipName(const FName & InName) const
```

AST · строки 430–457

```
432 Объявляет — bool bShouldSkipName = false;
434 Перебор — for (const FString& ExcludeAnimationName : ExcludeAnimationNames)
436   Если (InName.ToString().Contains(ExcludeAnimationName))
438     Записывает в bShouldSkipName значение true
439     Выходит из ближайшего цикла или switch — break;
443 Если (IncludeAnimationNames.Num() != 0)
445   Записывает в bShouldSkipName значение true
446   Перебор — for (const FString& IncludeAnimationName : IncludeAnimationNames)
448     Если (InName.ToString().Contains(IncludeAnimationName))
450       Записывает в bShouldSkipName значение false
451       Выходит из ближайшего цикла или switch — break;
456 Возвращает bShouldSkipName
```

<a id="sym-1086850"></a>

## FAnimationRecorder::StopRecord

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 459 · function

```
UAnimSequence * FAnimationRecorder::StopRecord(bool bShowMessage)
```

AST · строки 459–688

```
461 Объявляет — double StartTime, ElapsedTime = 0;
463 Если (IsValid(AnimationObject) && !AnimationObject->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
465   Объявляет — IAnimationDataController& Controller = AnimationObject->GetController();
466   Объявляет — int32 NumKeys = LastFrame.Value + 1;
469   Записывает в AnimationObject->Interpolation значение Interpolation
472   Вызывает Controller.SetFrameRate(RecordingRate, bTransactRecording)
473   Вызывает Controller.SetNumberOfFrames( FMath::Max(LastFrame.Value,1), bTransactRecording)
475   Вызывает ProcessNotifies()
481   Если (RecordedCurves.Num() == NumKeys)
484     Объявляет — TSet<FName> AllCurveNames;
485     Перебор — for(FBlendedHeapCurve& Curve : RecordedCurves)
487       Вызывает Curve.ForEachElement([this, &AllCurveNames](const UE::Anim::FCurveElement& InElement) { // Skip curves which type is disabled in the recorder settings const bool bMorphTarget = EnumHasAnyFlags(InElement.Flags, UE::Anim::ECurveElementFlags::MorphTarget); const bool bMaterial = EnumHasAnyFlags(InElement.Flags, UE::Anim::ECurveElementFlags::Material); const bool bShouldSkipName = ShouldSkipName(InElement.Name); const bool bAttributeCurve = !bMorphTarget && !bMaterial; bool bSkipCurve = (bMorphTarget && !bRecordMorphTargets) || (bAttributeCurve && !bRecordAttributeCurves) || (bMaterial && !bRecordMaterialCurves) || bShouldSkipName; if(!bSkipCurve) { AllCurveNames.Add(InElement.Name); } })
506     Записывает в StartTime значение FPlatformTime::Seconds()
507     Объявляет — USkeleton* SkeletonObj = AnimationObject->GetSkeleton();
508     Перебор — for (FName CurveName : AllCurveNames)
510       Объявляет — const FFloatCurve* FloatCurveData = nullptr;
512       Объявляет — TArray<float> TimesToRecord;
513       Объявляет — TArray<float> ValuesToRecord;
514       Вызывает TimesToRecord.SetNum(NumKeys)
515       Вызывает ValuesToRecord.SetNum(NumKeys)
517       Объявляет — bool bSeenThisCurve = false;
518       Объявляет — int32 WriteIndex = 0;
519       Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
521         Объявляет — const float TimeToRecord = RecordingRate.AsSeconds(KeyIndex);
522         Объявляет — bool bIsCurveValid = false;
523         Объявляет — float CurCurveValue = RecordedCurves[KeyIndex].Get(CurveName, bIsCurveValid);
524         Если (bIsCurveValid)
526           Если (!bSeenThisCurve)
528             Записывает в bSeenThisCurve значение true
532             Объявляет — const FAnimationCurveIdentifier CurveId(CurveName, ERawCurveTrackTypes::RCT_Float);
533             Вызывает Controller.AddCurve(CurveId, AACF_DefaultCurve, bTransactRecording)
534             Записывает в FloatCurveData значение AnimationObject->GetDataModel()->FindFloatCurve(CurveId)
537           Если (FloatCurveData)
539             Записывает в TimesToRecord[WriteIndex] значение TimeToRecord
540             Записывает в ValuesToRecord[WriteIndex] значение CurCurveValue
542             Операция — ++WriteIndex
548       Если (FloatCurveData)
552         Объявляет — bool bHasNonZeroValue = false;
553         Объявляет — TArray<FRichCurveKey> Keys;
554         Цикл — for (int32 Index = 0; Index < WriteIndex; ++Index)
556           Объявляет — float Value = ValuesToRecord[Index];
557           Если (bHasNonZeroValue == false)
559             Если (FMath::IsNearlyZero(Value, UE_KINDA_SMALL_NUMBER) == false)
561               Записывает в bHasNonZeroValue значение true
564           Объявляет — FRichCurveKey Key(TimesToRecord[Index], Value);
565           Записывает в Key.InterpMode значение InterpMode
566           Записывает в Key.TangentMode значение TangentMode
567           Вызывает Keys.Add(Key)
569         Объявляет — const FAnimationCurveIdentifier CurveId(FloatCurveData->GetName(), ERawCurveTrackTypes::RCT_Float);
570         Если (bSkipCurvesWithZeroValue == false || bHasNonZeroValue)
572           Вызывает Controller.SetCurveKeys(CurveId, Keys, bTransactRecording)
574         Иначе
576           Вызывает Controller.RemoveCurve(CurveId, bTransactRecording)
581     Записывает в ElapsedTime значение FPlatformTime::Seconds() - StartTime
582     Вызывает UE_LOGF(LogAnimation, Log, "Animation Recorder set keys in %0.02f seconds", ElapsedTime)
586   Объявляет — TArray<FName> TrackNames;
587   Вызывает AnimationObject->GetDataModel()->GetBoneTrackNames(TrackNames)
588   Цикл — for (int32 TrackIndex = 0; TrackIndex < TrackNames.Num(); ++TrackIndex)
590     Объявляет — const FRawAnimSequenceTrack& RawTrack = RawTracks[TrackIndex];
591     Объявляет — FName BoneName = TrackNames[TrackIndex];
593     Объявляет — bool bShouldSkipName = ShouldSkipName(BoneName);
595     Если (!bShouldSkipName)
597       Вызывает Controller.SetBoneTrackKeys(BoneName, RawTrack.PosKeys, RawTrack.RotKeys, RawTrack.ScaleKeys, bTransactRecording)
599     Иначе
601       Объявляет — TArray<FVector3f> SinglePosKey;
602       Вызывает SinglePosKey.Add(RawTrack.PosKeys[0])
603       Объявляет — TArray<FQuat4f> SingleRotKey;
604       Вызывает SingleRotKey.Add(RawTrack.RotKeys[0])
605       Объявляет — TArray<FVector3f> SingleScaleKey;
606       Вызывает SingleScaleKey.Add(RawTrack.ScaleKeys[0])
608       Вызывает Controller.SetBoneTrackKeys(BoneName, SinglePosKey, SingleRotKey, SingleScaleKey, bTransactRecording)
610       Вызывает UE_LOGF(LogAnimation, Log, "Animation Recorder skipping bone: %ls", *BoneName.ToString())
614   Если (bRecordTransforms == false)
616     Вызывает Controller.RemoveAllBoneTracks(bTransactRecording)
619   Вызывает Controller.NotifyPopulated()
620   Вызывает Controller.CloseBracket(bTransactRecording)
622   Вызывает AnimationObject->PostEditChange()
623   Вызывает AnimationObject->MarkPackageDirty()
626   Если (bAutoSaveAsset)
628     Объявляет — UPackage* const Package = AnimationObject->GetOutermost();
629     Объявляет — FString const PackageName = Package->GetName();
630     Объявляет — FString const PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
632     Записывает в StartTime значение FPlatformTime::Seconds()
634     Объявляет — FSavePackageArgs SaveArgs;
635     Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
636     Записывает в SaveArgs.SaveFlags значение SAVE_NoError
637     Вызывает UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs)
639     Записывает в ElapsedTime значение FPlatformTime::Seconds() - StartTime
640     Вызывает UE_LOGF(LogAnimation, Log, "Animation Recorder saved %ls in %0.2f seconds", *PackageName, ElapsedTime)
643   Объявляет — UAnimSequence* ReturnObject = AnimationObject;
646   Если (bShowMessage)
648     Объявляет — const FText NotificationText = FText::Format(LOCTEXT("RecordAnimation", "'{0}' has been successfully recorded [{1} keys : {2} sec(s) @ {3} Hz]"), FText::FromString(AnimationObject->GetName()), FText::AsNumber(AnimationObject->GetDataModel()->GetNumberOfKeys()), FText::AsNumber(AnimationObject->GetPlayLength()), RecordingRate.ToPrettyText() );
655     Если (GIsEditor)
657       Объявляет — FNotificationInfo Info(NotificationText);
658       Записывает в Info.ExpireDuration значение 8.0f
659       Записывает в Info.bUseLargeFont значение false
660       Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([=]() { TArray<UObject*> Assets; Assets.Add(ReturnObject); GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(Assets); })
666       Записывает в Info.HyperlinkText значение FText::Format(LOCTEXT("OpenNewAnimationHyperlink", "Open {0}"), FText::FromString(AnimationObject->GetName()))
667       Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
668       Если ( Notification.IsValid() )
670         Вызывает Notification->SetCompletionState( SNotificationItem::CS_Success )
674     Вызывает FAssetRegistryModule::AssetCreated(AnimationObject)
677   Записывает в AnimationObject значение nullptr
678   Вызывает PreviousSpacesBases.Empty()
679   Вызывает PreviousAnimCurves.Empty()
681   Возвращает ReturnObject
684 Вызывает UniqueNotifies.Empty()
685 Вызывает UniqueNotifyStates.Empty()
687 Возвращает nullptr
```

<a id="sym-1086851"></a>

## FAnimationRecorder::StopRecord::__anon00aedfaa0102

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 488 · function

```
FAnimationRecorder::StopRecord::__anon00aedfaa0102(const UE::Anim::FCurveElement& InElement)
```

Лямбда AST · строки 488–502

```
487 Захват лямбды — [this, &AllCurveNames]
490 Объявляет — const bool bMorphTarget = EnumHasAnyFlags(InElement.Flags, UE::Anim::ECurveElementFlags::MorphTarget);
491 Объявляет — const bool bMaterial = EnumHasAnyFlags(InElement.Flags, UE::Anim::ECurveElementFlags::Material);
492 Объявляет — const bool bShouldSkipName = ShouldSkipName(InElement.Name);
493 Объявляет — const bool bAttributeCurve = !bMorphTarget && !bMaterial;
494 Объявляет — bool bSkipCurve = (bMorphTarget && !bRecordMorphTargets) || (bAttributeCurve && !bRecordAttributeCurves) || (bMaterial && !bRecordMaterialCurves) || bShouldSkipName;
498 Если (!bSkipCurve)
500   Вызывает AllCurveNames.Add(InElement.Name)
```

<a id="sym-1086852"></a>

## FAnimationRecorder::StopRecord::__anon00aedfaa0202

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 661 · function

```
FAnimationRecorder::StopRecord::__anon00aedfaa0202()
```

Лямбда AST · строки 661–665

```
660 Захват лямбды — [=]
662 Объявляет — TArray<UObject*> Assets;
663 Вызывает Assets.Add(ReturnObject)
664 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(Assets)
```

<a id="sym-1086853"></a>

## FAnimationRecorder::ProcessRecordedTimes

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 689 · function

```
void FAnimationRecorder::ProcessRecordedTimes(UAnimSequence * AnimSequence,USkeletalMeshComponent * SkeletalMeshComponent,const FString & HoursName,const FString & MinutesName,const FString & SecondsName,const FString & FramesName,const FString & SubFramesName,const FString & SlateName,const FString & Slate,const FTimecodeBoneMethod & TimecodeBoneMethod)
```

AST · строки 689–701

```
691 Объявляет — FProcessRecordedTimeParams Params{ .HoursName = HoursName, .MinutesName = MinutesName, .SecondsName = SecondsName, .FramesName = FramesName, .SubFramesName = SubFramesName, .SlateName = SlateName, .Slate = Slate };
700 Вызывает ProcessRecordedTimes(AnimSequence, SkeletalMeshComponent, TimecodeBoneMethod, Params)
```

<a id="sym-1086854"></a>

## FAnimationRecorder::ProcessRecordedTimes

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 703 · function

```
void FAnimationRecorder::ProcessRecordedTimes(UAnimSequence * AnimSequence,USkeletalMeshComponent * SkeletalMeshComponent,const FTimecodeBoneMethod & TimecodeBoneMethod,const FProcessRecordedTimeParams & InParams)
```

AST · строки 703–847

```
705 Если (!AnimSequence || !SkeletalMeshComponent)
707   Завершает вызов без значения
710 Объявляет — int32 NumKeys = LastFrame.Value + 1;
711 Если (RecordedTimes.Num() != NumKeys)
713   Завершает вызов без значения
716 Объявляет — TArray<int32> Hours, Minutes, Seconds, Frames;
717 Объявляет — TArray<float> SubFrames;
718 Объявляет — TArray<float> Times;
720 Вызывает Hours.Reserve(RecordedTimes.Num())
721 Вызывает Minutes.Reserve(RecordedTimes.Num())
722 Вызывает Seconds.Reserve(RecordedTimes.Num())
723 Вызывает Frames.Reserve(RecordedTimes.Num())
724 Вызывает SubFrames.Reserve(RecordedTimes.Num())
725 Вызывает Times.Reserve(RecordedTimes.Num())
727 Объявляет — FFrameRate TCRate = RecordingRate;
728 Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
730   Объявляет — const float TimeToRecord = RecordingRate.AsSeconds(KeyIndex);
732   Объявляет — FQualifiedFrameTime RecordedTime = RecordedTimes[KeyIndex];
733   Объявляет — FTimecode Timecode = FTimecode::FromFrameNumber(RecordedTime.Time.FrameNumber, RecordedTime.Rate);
734   Записывает в TCRate значение RecordedTime.Rate
735   Вызывает Hours.Add(Timecode.Hours)
736   Вызывает Minutes.Add(Timecode.Minutes)
737   Вызывает Seconds.Add(Timecode.Seconds)
738   Вызывает Frames.Add(Timecode.Frames)
740   Объявляет — float SubFrame = RecordedTime.Time.GetSubFrame();
741   Вызывает SubFrames.Add(SubFrame)
743   Вызывает Times.Add(TimeToRecord)
746 Вызывает Hours.Shrink()
747 Вызывает Minutes.Shrink()
748 Вызывает Seconds.Shrink()
749 Вызывает Frames.Shrink()
750 Вызывает SubFrames.Shrink()
751 Вызывает Times.Shrink()
753 Объявляет — USkeleton* AnimSkeleton = AnimSequence->GetSkeleton();
755 Объявляет — const USkinnedMeshComponent* const LeaderPoseComponentInst = SkeletalMeshComponent->LeaderPoseComponent.Get();
756 Объявляет — const TArray<FTransform>* SpaceBases;
757 Если (LeaderPoseComponentInst)
759   Записывает в SpaceBases значение &LeaderPoseComponentInst->GetComponentSpaceTransforms()
761 Иначе
763   Записывает в SpaceBases значение &SkeletalMeshComponent->GetComponentSpaceTransforms()
767 Объявляет — TArray<FString> Slates(&InParams.Slate, 1);
768 Объявляет — TArray<float> SlateTimes(&Times[0], 1);
770 Объявляет — float RecordingRateAsFloat = TCRate.AsDecimal();
771 Объявляет — TOptional<TArray<float>> Rates;
772 Объявляет — TOptional<TArray<float>> RateTimes;
773 Если (InParams.RateName)
775   Записывает в Rates значение TArray<float>(&RecordingRateAsFloat, 1)
776   Записывает в RateTimes значение TArray<float>(&Times[0],1)
779 Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
780 Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("AddTimeCodeAttributesBracket", "Adding Time Code attributes"));
783 Объявляет — bool bHasUserDefinedBone = false;
784 Если (TimecodeBoneMethod.BoneMode == ETimecodeBoneMode::UserDefined)
786   Цикл — for (int32 BoneIndex = 0; BoneIndex < SpaceBases->Num(); ++BoneIndex)
788     Объявляет — const int32 BoneTreeIndex = AnimSkeleton->GetSkeletonBoneIndexFromMeshBoneIndex( SkeletalMeshComponent->LeaderPoseComponent != nullptr ? SkeletalMeshComponent->LeaderPoseComponent->GetSkinnedAsset() : SkeletalMeshComponent->GetSkinnedAsset(), BoneIndex);
792     Если (BoneTreeIndex != INDEX_NONE)
794       Объявляет — FName BoneTreeName = AnimSkeleton->GetReferenceSkeleton().GetBoneName(BoneTreeIndex);
795       Если (BoneTreeName == TimecodeBoneMethod.BoneName)
797         Записывает в bHasUserDefinedBone значение true
798         Выходит из ближайшего цикла или switch — break;
803   Если (!bHasUserDefinedBone)
805     Вызывает UE_LOGF(LogAnimation, Warning, "User defined bone name: %ls not found. Falling back to assigning timecodes to root bone", *TimecodeBoneMethod.BoneName.ToString())
809 Цикл — for (int32 BoneIndex = 0; BoneIndex < SpaceBases->Num(); ++BoneIndex)
812   Объявляет — const int32 BoneTreeIndex = AnimSkeleton->GetSkeletonBoneIndexFromMeshBoneIndex( SkeletalMeshComponent->LeaderPoseComponent != nullptr ? SkeletalMeshComponent->LeaderPoseComponent->GetSkinnedAsset() : SkeletalMeshComponent->GetSkinnedAsset(), BoneIndex);
816   Если (BoneTreeIndex != INDEX_NONE)
819     Объявляет — FName BoneTreeName = AnimSkeleton->GetReferenceSkeleton().GetBoneName(BoneTreeIndex);
821     Объявляет — const bool bUseThisBone = TimecodeBoneMethod.BoneMode == ETimecodeBoneMode::All || (TimecodeBoneMethod.BoneMode == ETimecodeBoneMode::Root && BoneIndex == 0) || (TimecodeBoneMethod.BoneMode == ETimecodeBoneMode::UserDefined && BoneTreeName == TimecodeBoneMethod.BoneName) || (bHasUserDefinedBone == false && BoneIndex == 0);
827     Если (!bUseThisBone)
829       Переходит к следующей итерации — continue;
832     Вызывает UE::Anim::AddTypedCustomAttribute<FIntegerAnimationAttribute, int32>(FName(*InParams.HoursName), BoneTreeName, AnimSequence, MakeArrayView(Times), MakeArrayView(Hours))
833     Вызывает UE::Anim::AddTypedCustomAttribute<FIntegerAnimationAttribute, int32>(FName(*InParams.MinutesName), BoneTreeName, AnimSequence, MakeArrayView(Times), MakeArrayView(Minutes))
834     Вызывает UE::Anim::AddTypedCustomAttribute<FIntegerAnimationAttribute, int32>(FName(*InParams.SecondsName), BoneTreeName, AnimSequence, MakeArrayView(Times), MakeArrayView(Seconds))
835     Вызывает UE::Anim::AddTypedCustomAttribute<FIntegerAnimationAttribute, int32>(FName(*InParams.FramesName), BoneTreeName, AnimSequence, MakeArrayView(Times), MakeArrayView(Frames))
837     Вызывает UE::Anim::AddTypedCustomAttribute<FFloatAnimationAttribute, float>(FName(*InParams.SubFramesName), BoneTreeName, AnimSequence, MakeArrayView(Times), MakeArrayView(SubFrames))
839     Если (Rates && RateTimes)
841       Вызывает UE::Anim::AddTypedCustomAttribute<FFloatAnimationAttribute, float>(FName(*(InParams.RateName.GetValue())), BoneTreeName, AnimSequence, MakeArrayView(*RateTimes), MakeArrayView(*Rates))
843     Вызывает UE::Anim::AddTypedCustomAttribute<FStringAnimationAttribute, FString>(FName(*InParams.SlateName), BoneTreeName, AnimSequence, MakeArrayView(SlateTimes), MakeArrayView(Slates))
```

<a id="sym-1086855"></a>

## FAnimationRecorder::AddReferencedObjects

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 849 · function

```
void FAnimationRecorder::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 849–855

```
851 Если (AnimationObject)
853   Вызывает Collector.AddReferencedObject(AnimationObject)
```

<a id="sym-1086856"></a>

## FAnimationRecorder::UpdateRecord

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 857 · function

```
void FAnimationRecorder::UpdateRecord(USkeletalMeshComponent * Component,float DeltaTime)
```

AST · строки 857–957

```
860 Если (!AnimationObject || !Component)
862   Завершает вызов без значения
866 Если (DeltaTime <= 0.f)
868   Завершает вызов без значения
872 Если (bCheckDeltaTimeAtBeginning)
875   Если (DeltaTime > RecordingRate.AsInterval() && (LastFrame == 0 || LastFrame == 1))
877     Записывает в DeltaTime значение RecordingRate.AsInterval()
881 Объявляет — float const PreviousTimePassed = TimePassed;
882 Обновляет TimePassed операцией += с DeltaTime
886 Объявляет — int32 FramesRecorded = LastFrame.Value;
887 Объявляет — int32 FramesToRecord = RecordingRate.AsFrameNumber(TimePassed).Value;
890 Если (Component->GetAnimInstance())
892   Вызывает RecordNotifies(Component, Component->GetAnimInstance()->NotifyQueue.AnimNotifies, DeltaTime, TimePassed)
895 Объявляет — TArray<FTransform> SpaceBases;
896 Вызывает FAnimationRecorder::GetBoneTransforms(Component, SpaceBases)
898 Если (FramesRecorded < FramesToRecord)
900   Объявляет — const FBlendedHeapCurve& AnimCurves = Component->GetAnimationCurves();
902   Если (SpaceBases.Num() != PreviousSpacesBases.Num())
904     Вызывает UE_LOGF(LogAnimation, Log, "Current Num of Spaces %d don't match with the previous number %d so we are stopping recording", SpaceBases.Num(),PreviousSpacesBases.Num())
905     Вызывает StopRecord(true)
906     Завершает вызов без значения
908   Объявляет — TArray<FTransform> BlendedSpaceBases;
909   Вызывает BlendedSpaceBases.AddZeroed(SpaceBases.Num())
911   Вызывает UE_LOGF(LogAnimation, Log, "DeltaTime : %0.2f, Current Frame Count : %d, Frames To Record : %d, TimePassed : %0.2f", DeltaTime , FramesRecorded, FramesToRecord, TimePassed)
915   Цикл с условием — while (FramesToRecord > FramesRecorded)
919     Объявляет — const float CurrentTime = RecordingRate.AsSeconds(FramesRecorded + 1);
920     Объявляет — float BlendAlpha = (CurrentTime - PreviousTimePassed) / DeltaTime;
922     Вызывает UE_LOGF(LogAnimation, Log, "Current Frame Count : %d, BlendAlpha : %0.2f", FramesRecorded + 1, BlendAlpha)
925     Цикл — for (int32 BoneIndex = 0; BoneIndex<SpaceBases.Num(); ++BoneIndex)
927       Вызывает BlendedSpaceBases[BoneIndex].Blend(PreviousSpacesBases[BoneIndex], SpaceBases[BoneIndex], BlendAlpha)
930     Объявляет — FTransform BlendedComponentToWorld;
931     Вызывает BlendedComponentToWorld.Blend(PreviousComponentToWorld, Component->GetComponentTransform(), BlendAlpha)
933     Объявляет — FBlendedHeapCurve BlendedCurve;
934     Вызывает BlendedCurve.Lerp(PreviousAnimCurves, AnimCurves, BlendAlpha)
936     Если (!Record(Component, BlendedComponentToWorld, BlendedSpaceBases, BlendedCurve, FramesRecorded + 1))
938       Вызывает StopRecord(true)
939       Завершает вызов без значения
941     Операция — ++FramesRecorded
946 Записывает в PreviousSpacesBases значение SpaceBases
947 Записывает в PreviousAnimCurves значение Component->GetAnimationCurves()
948 Записывает в PreviousComponentToWorld значение Component->GetComponentTransform()
951 Если (MaxFrame != UnBoundedFrameCount && FramesRecorded >= MaxFrame)
953   Вызывает UE_LOGF(LogAnimation, Log, "Animation Recording exceeds the time limited (%f seconds). Stopping recording animation... ", RecordingRate.AsSeconds(MaxFrame))
954   Вызывает FAnimationRecorderManager::Get().StopRecordingAnimation(Component, true)
955   Завершает вызов без значения
```

<a id="sym-1086857"></a>

## FAnimationRecorder::Record

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 959 · function

```
bool FAnimationRecorder::Record(USkeletalMeshComponent * Component,FTransform const & ComponentToWorld,const TArray<FTransform> & SpacesBases,const FBlendedHeapCurve & AnimationCurves,int32 FrameToAdd)
```

AST · строки 959–1116

```
961 Если (ensure(AnimationObject))
963   Объявляет — IAnimationDataController& Controller = AnimationObject->GetController();
964   Объявляет — USkinnedAsset* SkinnedAsset = Component->LeaderPoseComponent != nullptr ? Component->LeaderPoseComponent->GetSkinnedAsset() : Component->GetSkinnedAsset();
969   Объявляет — TArray<FName> TrackNames;
970   Объявляет — const IAnimationDataModel* DataModel = AnimationObject->GetDataModel();
971   Вызывает DataModel->GetBoneTrackNames(TrackNames)
973   Если (FrameToAdd == 0)
976     Записывает в SkeletonRootIndex значение INDEX_NONE
977     Объявляет — USkeleton* AnimSkeleton = AnimationObject->GetSkeleton();
979     Перебор — for (const FName& TrackName : TrackNames)
982       Объявляет — const int32 BoneTreeIndex = AnimSkeleton->GetReferenceSkeleton().FindBoneIndex(TrackName);
983       Если (BoneTreeIndex != INDEX_NONE)
985         Объявляет — const int32 BoneIndex = AnimSkeleton->GetMeshBoneIndexFromSkeletonBoneIndex(SkinnedAsset, BoneTreeIndex);
986         Объявляет — const int32 ParentIndex = SkinnedAsset->GetRefSkeleton().GetParentIndex(BoneIndex);
987         Объявляет — const FTransform LocalTransform = SpacesBases[BoneIndex];
988         Если (ParentIndex == INDEX_NONE)
990           Если (bRemoveRootTransform && TrackNames.Num() > 1)
1000             Записывает в InitialRootTransform значение LocalTransform
1001             Записывает в InvInitialRootTransform значение LocalTransform.Inverse()
1003           Иначе
1005             Записывает в InitialRootTransform значение InvInitialRootTransform = FTransform::Identity
1007           Записывает в SkeletonRootIndex значение BoneIndex
1008           Выходит из ближайшего цикла или switch — break;
1014   Объявляет — FSerializedAnimation SerializedAnimation;
1015   Объявляет — USkeleton* AnimSkeleton = AnimationObject->GetSkeleton();
1017   Цикл — for (int32 TrackIndex = 0; TrackIndex < TrackNames.Num(); ++TrackIndex)
1019     Объявляет — const FName& TrackName = TrackNames[TrackIndex];
1020     Объявляет — FRawAnimSequenceTrack& RawTrack = RawTracks[TrackIndex];
1023     Объявляет — const int32 BoneTreeIndex = AnimSkeleton->GetReferenceSkeleton().FindBoneIndex(TrackName);
1024     Если (BoneTreeIndex != INDEX_NONE)
1026       Объявляет — const int32 BoneIndex = AnimSkeleton->GetMeshBoneIndexFromSkeletonBoneIndex(SkinnedAsset, BoneTreeIndex);
1027       Объявляет — const int32 ParentIndex = SkinnedAsset->GetRefSkeleton().GetParentIndex(BoneIndex);
1029       Если (bRecordTransforms)
1031         Объявляет — FTransform LocalTransform = SpacesBases[BoneIndex];
1032         Если ( ParentIndex != INDEX_NONE )
1034           Вызывает LocalTransform.SetToRelativeTransform(SpacesBases[ParentIndex])
1037         Иначе
1039           Если (bRecordLocalToWorld)
1041             Обновляет LocalTransform операцией *= с ComponentToWorld
1045         Вызывает RawTrack.PosKeys.Add(FVector3f(LocalTransform.GetTranslation()))
1046         Вызывает RawTrack.RotKeys.Add(FQuat4f(LocalTransform.GetRotation()))
1047         Вызывает RawTrack.ScaleKeys.Add(FVector3f(LocalTransform.GetScale3D()))
1048         Если (AnimationSerializer)
1050           Вызывает SerializedAnimation.AddTransform(TrackIndex, LocalTransform)
1053         Если (FrameToAdd != RawTrack.PosKeys.Num() - 1)
1055           Вызывает UE_LOGF(LogAnimation, Warning, "Mismatch in animation frames. Trying to record frame: %d, but only: %d frame(s) exist. Changing skeleton while recording is not supported.", FrameToAdd, RawTrack.PosKeys.Num())
1056           Возвращает false
1059       Иначе
1061         Если (FrameToAdd == 0)
1063           Объявляет — const FTransform RefPose = Component->GetSkeletalMeshAsset()->GetRefSkeleton().GetRefBonePose()[BoneIndex];
1064           Вызывает RawTrack.PosKeys.Add(FVector3f(RefPose.GetTranslation()))
1065           Вызывает RawTrack.RotKeys.Add(FQuat4f(RefPose.GetRotation()))
1066           Вызывает RawTrack.ScaleKeys.Add(FVector3f(RefPose.GetScale3D()))
1072   Объявляет — TOptional<FQualifiedFrameTime> CurrentTime;
1075   Если (GetCurrentFrameTimeFunction)
1077     Записывает в CurrentTime значение GetCurrentFrameTimeFunction()
1079   Иначе
1081     Записывает в CurrentTime значение FApp::GetCurrentFrameTime()
1084   Если (CurrentTime)
1086     Объявляет — FQualifiedFrameTime TimeToRecord = *CurrentTime;
1087     Если (TimeToRecord.Time.GetSubFrame() == 0)
1089       Объявляет — FQualifiedFrameTime FrameTimeAsQualified(FrameToAdd, RecordingRate);
1090       Объявляет — FFrameTime FrameTimeInTCRate = FrameTimeAsQualified.ConvertTo(TimeToRecord.Rate);
1091       Объявляет — FFrameTime NewFrameTimeWithSubFrame(TimeToRecord.Time.GetFrame(), FrameTimeInTCRate.GetSubFrame());
1092       Записывает в TimeToRecord значение FQualifiedFrameTime(NewFrameTimeWithSubFrame, CurrentTime->Rate)
1094     Вызывает RecordedTimes.Add(TimeToRecord)
1096   Иначе
1098     Вызывает RecordedTimes.Add(FQualifiedFrameTime())
1101   Если (AnimationSerializer)
1103     Вызывает AnimationSerializer->WriteFrameData(AnimationSerializer->FramesWritten, SerializedAnimation)
1106   Объявляет — const bool bRecordCurves = bRecordMorphTargets || bRecordAttributeCurves || bRecordMaterialCurves;
1107   Если (bRecordCurves)
1109     Вызывает RecordedCurves.Emplace(AnimationCurves)
1112   Записывает в LastFrame значение FrameToAdd
1115 Возвращает true
```

<a id="sym-1086858"></a>

## FAnimationRecorder::RecordNotifies

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1118 · function

```
void FAnimationRecorder::RecordNotifies(USkeletalMeshComponent * Component,const TArray<FAnimNotifyEventReference> & AnimNotifies,float DeltaTime,float RecordTime)
```

AST · строки 1118–1178

```
1120 Если (ensure(AnimationObject))
1123   Перебор — for (FRecordedAnimNotify& RecordingNotify : RecordingAnimNotifies)
1125     Записывает в RecordingNotify.bWasActive значение false
1128   Объявляет — int32 AddedThisFrame = 0;
1129   Перебор — for(const FAnimNotifyEventReference& NotifyEventRef : AnimNotifies)
1131     Если (const FAnimNotifyEvent* NotifyEvent = NotifyEventRef.GetNotify())
1133       Если (NotifyEvent->GetDuration() <= 0.f)
1136         Вызывает RecordedAnimNotifies.Emplace(*NotifyEvent, NotifyEvent, RecordTime, RecordTime)
1138       Иначе
1141         Объявляет — bool bAlreadyActive = false;
1142         Перебор — for (FRecordedAnimNotify& RecordingNotify : RecordingAnimNotifies)
1144           Если (NotifyEvent == RecordingNotify.OriginalNotifyEvent)
1146             Записывает в bAlreadyActive значение true
1147             Записывает в RecordingNotify.bWasActive значение true
1148             Выходит из ближайшего цикла или switch — break;
1153         Если (!bAlreadyActive)
1155           Вызывает RecordingAnimNotifies.Emplace(*NotifyEvent, NotifyEvent, RecordTime, RecordTime)
1159       Операция — AddedThisFrame++
1163   Цикл — for (int32 RecordingAnimNotifyIndex = 0; RecordingAnimNotifyIndex < RecordingAnimNotifies.Num(); ++RecordingAnimNotifyIndex)
1165     Объявляет — FRecordedAnimNotify& RecordingNotify = RecordingAnimNotifies[RecordingAnimNotifyIndex];
1168     Если (!RecordingNotify.bWasActive)
1170       Записывает в RecordingNotify.AnimNotifyEndTime значение RecordTime
1171       Вызывает RecordedAnimNotifies.Add(RecordingNotify)
1172       Вызывает RecordingAnimNotifies.RemoveAtSwap(RecordingAnimNotifyIndex)
1176   Вызывает UE_LOGF(LogAnimation, Log, "Added notifies : %d", AddedThisFrame)
```

<a id="sym-1086859"></a>

## FAnimationRecorderManager::Tick

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1180 · function

```
void FAnimationRecorderManager::Tick(float DeltaTime)
```

AST · строки 1180–1187

```
1183 Цикл — for (int32 i = 0; i < RecorderInstances.Num(); ++i)
1185   Вызывает RecorderInstances[i].Update(DeltaTime)
```

<a id="sym-1086860"></a>

## FAnimationRecorderManager::Tick

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1189 · function

```
void FAnimationRecorderManager::Tick(USkeletalMeshComponent * Component,float DeltaTime)
```

AST · строки 1189–1198

```
1191 Перебор — for (auto& Inst : RecorderInstances)
1193   Если (Inst.SkelComp == Component)
1195     Вызывает Inst.Update(DeltaTime)
```

<a id="sym-1086861"></a>

## FAnimationRecorderManager::FAnimationRecorderManager

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1200 · function

```
FAnimationRecorderManager::FAnimationRecorderManager()
```

AST · строки 1200–1202

```
1201 Пустое тело функции.
```

<a id="sym-1086862"></a>

## FAnimationRecorderManager::~FAnimationRecorderManager

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1204 · function

```
FAnimationRecorderManager::~FAnimationRecorderManager()
```

AST · строки 1204–1206

```
1205 Пустое тело функции.
```

<a id="sym-1086863"></a>

## FAnimationRecorderManager::Get

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1208 · function

```
FAnimationRecorderManager & FAnimationRecorderManager::Get()
```

Границы Ctags · строки 1208–1212

```
1210 Объявляет — static FAnimationRecorderManager AnimRecorderManager;
1211 Возвращает AnimRecorderManager
```

<a id="sym-1086864"></a>

## FAnimRecorderInstance::FAnimRecorderInstance

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1215 · function

```
FAnimRecorderInstance::FAnimRecorderInstance()
```

AST · строки 1215–1221

```
1216 Инициализирует — : SkelComp(nullptr) , Recorder(nullptr) , CachedVisibilityBasedAnimTickOption(EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones) , bCachedEnableUpdateRateOptimizations(false)
1220 Пустое тело функции.
```

<a id="sym-1086865"></a>

## FAnimRecorderInstance::Init

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1223 · function

```
void FAnimRecorderInstance::Init(USkeletalMeshComponent * InComponent,const FString & InAssetPath,const FString & InAssetName,const FAnimationRecordingSettings & Settings)
```

AST · строки 1223–1229

```
1225 Записывает в AssetPath значение InAssetPath
1226 Записывает в AssetName значение InAssetName
1228 Вызывает InitInternal(InComponent, Settings)
```

<a id="sym-1086866"></a>

## FAnimRecorderInstance::Init

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1231 · function

```
void FAnimRecorderInstance::Init(USkeletalMeshComponent * InComponent,UAnimSequence * InSequence,FAnimationSerializer * InAnimationSerializer,const FAnimationRecordingSettings & Settings)
```

AST · строки 1231–1235

```
1233 Записывает в Sequence значение InSequence
1234 Вызывает InitInternal(InComponent, Settings,InAnimationSerializer)
```

<a id="sym-1086867"></a>

## FAnimRecorderInstance::InitInternal

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1237 · function

```
void FAnimRecorderInstance::InitInternal(USkeletalMeshComponent * InComponent,const FAnimationRecordingSettings & Settings,FAnimationSerializer * InAnimationSerializer)
```

AST · строки 1237–1273

```
1239 Записывает в SkelComp значение InComponent
1240 Записывает в Recorder значение MakeShareable(new FAnimationRecorder())
1241 Вызывает Recorder->SetSampleRateAndLength(Settings.SampleFrameRate, Settings.Length)
1242 Записывает в Recorder->bSetRetargetSourceAsset значение Settings.bSetRetargetSourceAsset
1243 Записывает в Recorder->bRecordLocalToWorld значение Settings.bRecordInWorldSpace
1244 Записывает в Recorder->Interpolation значение Settings.Interpolation
1245 Записывает в Recorder->InterpMode значение Settings.InterpMode
1246 Записывает в Recorder->TangentMode значение Settings.TangentMode
1247 Записывает в Recorder->bAutoSaveAsset значение Settings.bAutoSaveAsset
1248 Записывает в Recorder->bRemoveRootTransform значение Settings.bRemoveRootAnimation
1249 Записывает в Recorder->bCheckDeltaTimeAtBeginning значение Settings.bCheckDeltaTimeAtBeginning
1250 Записывает в Recorder->AnimationSerializer значение InAnimationSerializer
1251 Записывает в Recorder->bRecordTransforms значение Settings.bRecordTransforms
1252 Записывает в Recorder->bRecordMorphTargets значение Settings.bRecordMorphTargets
1253 Записывает в Recorder->bRecordAttributeCurves значение Settings.bRecordAttributeCurves
1254 Записывает в Recorder->bRecordMaterialCurves значение Settings.bRecordMaterialCurves
1255 Записывает в Recorder->bSkipCurvesWithZeroValue значение Settings.bSkipCurvesWithZeroValue
1256 Записывает в Recorder->bTransactRecording значение Settings.bTransactRecording
1257 Записывает в Recorder->IncludeAnimationNames значение Settings.IncludeAnimationNames
1258 Записывает в Recorder->ExcludeAnimationNames значение Settings.ExcludeAnimationNames
1259 Записывает в Recorder->bRemoveExcludedCurves значение Settings.bRemoveExcludedCurves
1261 Если (InComponent)
1263   Записывает в CachedSkelCompForcedLodModel значение InComponent->GetForcedLOD()
1264   Вызывает InComponent->SetForcedLOD(1)
1267   Записывает в bCachedEnableUpdateRateOptimizations значение InComponent->bEnableUpdateRateOptimizations
1268   Записывает в CachedVisibilityBasedAnimTickOption значение InComponent->VisibilityBasedAnimTickOption
1270   Записывает в InComponent->bEnableUpdateRateOptimizations значение false
1271   Записывает в InComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
```

<a id="sym-1086868"></a>

## FAnimRecorderInstance::~FAnimRecorderInstance

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1275 · function

```
FAnimRecorderInstance::~FAnimRecorderInstance()
```

AST · строки 1275–1277

```
1276 Пустое тело функции.
```

<a id="sym-1086869"></a>

## FAnimRecorderInstance::BeginRecording

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1279 · function

```
bool FAnimRecorderInstance::BeginRecording()
```

AST · строки 1279–1301

```
1281 Если (SkelComp.IsValid() == false)
1283   Вызывает UE_LOGF(LogAnimation, Log, "Animation Recorder:  Begin Recording: SkelMeshComp not Valid, No Recording will occur.")
1284   Возвращает false
1286 Если (Recorder.IsValid())
1288   Если (Sequence.IsValid())
1290     Вызывает Recorder->StartRecord(SkelComp.Get(), Sequence.Get())
1291     Возвращает true
1293   Иначе
1295     Возвращает Recorder->TriggerRecordAnimation(SkelComp.Get(), AssetPath, AssetName)
1299 Вызывает UE_LOGF(LogAnimation, Log, "Animation Recorder: Begin Recording: Recorder not Valid, No Recording will occur.")
1300 Возвращает false
```

<a id="sym-1086870"></a>

## FAnimRecorderInstance::Update

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1303 · function

```
void FAnimRecorderInstance::Update(float DeltaTime)
```

AST · строки 1303–1318

```
1305 Если (SkelComp.IsValid() == false)
1307   Вызывает UE_LOGF(LogAnimation, Log, "Animation Recorder:  Update: SkelMeshComp not Valid, No Recording will occur.")
1308   Завершает вызов без значения
1310 Если (Recorder.IsValid())
1312   Вызывает Recorder->UpdateRecord(SkelComp.Get(), DeltaTime)
1314 Иначе
1316   Вызывает UE_LOGF(LogAnimation, Log, "Animation Recorder:  Update: Recoder not Valid, No Recording will occur.")
```

<a id="sym-1086871"></a>

## FAnimRecorderInstance::FinishRecording

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1319 · function

```
void FAnimRecorderInstance::FinishRecording(bool bShowMessage)
```

AST · строки 1319–1336

```
1321 Объявляет — const FText FinishRecordingAnimationSlowTask = LOCTEXT("FinishRecordingAnimationSlowTask", "Finalizing recorded animation");
1322 Если (Recorder.IsValid())
1324   Вызывает Recorder->StopRecord(bShowMessage)
1327 Если (SkelComp.IsValid())
1330   Вызывает SkelComp->SetForcedLOD(CachedSkelCompForcedLodModel)
1333   Записывает в SkelComp->bEnableUpdateRateOptimizations значение bCachedEnableUpdateRateOptimizations
1334   Записывает в SkelComp->VisibilityBasedAnimTickOption значение CachedVisibilityBasedAnimTickOption
```

<a id="sym-1086872"></a>

## FAnimRecorderInstance::ProcessRecordedTimes

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1338 · function

```
void FAnimRecorderInstance::ProcessRecordedTimes(UAnimSequence * AnimSequence,USkeletalMeshComponent * SkeletalMeshComponent,const FString & HoursName,const FString & MinutesName,const FString & SecondsName,const FString & FramesName,const FString & SubFramesName,const FString & SlateName,const FString & Slate,const FTimecodeBoneMethod & TimecodeBoneMethod)
```

AST · строки 1338–1353

```
1340 Если (Recorder.IsValid())
1342   Объявляет — FProcessRecordedTimeParams Params{ .HoursName = HoursName, .MinutesName = MinutesName, .SecondsName = SecondsName, .FramesName = FramesName, .SubFramesName = SubFramesName, .SlateName = SlateName, .Slate = Slate };
1351   Вызывает Recorder->ProcessRecordedTimes(AnimSequence, SkeletalMeshComponent, TimecodeBoneMethod, Params)
```

<a id="sym-1086873"></a>

## FAnimRecorderInstance::ProcessRecordedTimes

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1355 · function

```
void FAnimRecorderInstance::ProcessRecordedTimes(UAnimSequence * AnimSequence,USkeletalMeshComponent * SkeletalMeshComponent,const FTimecodeBoneMethod & TimecodeBoneMethod,const FProcessRecordedTimeParams & InParams)
```

AST · строки 1355–1361

```
1357 Если (Recorder.IsValid())
1359   Вызывает Recorder->ProcessRecordedTimes(AnimSequence, SkeletalMeshComponent, TimecodeBoneMethod, InParams)
```

<a id="sym-1086874"></a>

## FAnimationRecorderManager::RecordAnimation

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1363 · function

```
bool FAnimationRecorderManager::RecordAnimation(USkeletalMeshComponent * Component,const FString & AssetPath,const FString & AssetName,const FAnimationRecordingSettings & Settings)
```

AST · строки 1363–1388

```
1365 Если (Component)
1367   Объявляет — FAnimRecorderInstance NewInst;
1368   Вызывает NewInst.Init(Component, AssetPath, AssetName, Settings)
1369   Объявляет — bool const bSuccess = NewInst.BeginRecording();
1370   Если (bSuccess)
1372     Вызывает RecorderInstances.Add(NewInst)
1375   Ветка препроцессора — #if WITH_EDITOR
1377     Объявляет — UWorld const* const World = Component->GetWorld();
1378     Если (World && World->IsPlayInEditor())
1380       Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FAnimationRecorderManager::HandleEndPIE)
1384   Возвращает bSuccess
1387 Возвращает false
```

<a id="sym-1086875"></a>

## FAnimationRecorderManager::RecordAnimation

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1390 · function

```
bool FAnimationRecorderManager::RecordAnimation(USkeletalMeshComponent * Component,UAnimSequence * Sequence,const FAnimationRecordingSettings & Settings)
```

AST · строки 1390–1415

```
1392 Если (Component)
1394   Объявляет — FAnimRecorderInstance NewInst;
1395   Вызывает NewInst.Init(Component, Sequence, nullptr, Settings)
1396   Объявляет — bool const bSuccess = NewInst.BeginRecording();
1397   Если (bSuccess)
1399     Вызывает RecorderInstances.Add(NewInst)
1402   Ветка препроцессора — #if WITH_EDITOR
1404     Объявляет — UWorld const* const World = Component->GetWorld();
1405     Если (World && World->IsPlayInEditor())
1407       Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FAnimationRecorderManager::HandleEndPIE)
1411   Возвращает bSuccess
1414 Возвращает false
```

<a id="sym-1086876"></a>

## FAnimationRecorderManager::RecordAnimation

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1417 · function

```
bool FAnimationRecorderManager::RecordAnimation(USkeletalMeshComponent * Component,UAnimSequence * Sequence,FAnimationSerializer * InSerializer,const FAnimationRecordingSettings & Settings)
```

AST · строки 1417–1442

```
1419 Если (Component)
1421   Объявляет — FAnimRecorderInstance NewInst;
1422   Вызывает NewInst.Init(Component, Sequence, InSerializer, Settings)
1423   Объявляет — bool const bSuccess = NewInst.BeginRecording();
1424   Если (bSuccess)
1426     Вызывает RecorderInstances.Add(NewInst)
1429   Ветка препроцессора — #if WITH_EDITOR
1431     Объявляет — UWorld const* const World = Component->GetWorld();
1432     Если (World && World->IsPlayInEditor())
1434       Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FAnimationRecorderManager::HandleEndPIE)
1438   Возвращает bSuccess
1441 Возвращает false
```

<a id="sym-1086877"></a>

## FAnimationRecorderManager::HandleEndPIE

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1444 · function

```
void FAnimationRecorderManager::HandleEndPIE(bool bSimulating)
```

AST · строки 1444–1451

```
1446 Вызывает StopRecordingAllAnimations()
1448 Ветка препроцессора — #if WITH_EDITOR
1449   Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
```

<a id="sym-1086878"></a>

## FAnimationRecorderManager::IsRecording

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1453 · function

```
bool FAnimationRecorderManager::IsRecording(USkeletalMeshComponent * Component)
```

AST · строки 1453–1464

```
1455 Перебор — for (FAnimRecorderInstance& Instance : RecorderInstances)
1457   Если (Instance.SkelComp == Component)
1459     Возвращает Instance.Recorder->InRecording()
1463 Возвращает false
```

<a id="sym-1086879"></a>

## FAnimationRecorderManager::IsRecording

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1466 · function

```
bool FAnimationRecorderManager::IsRecording()
```

AST · строки 1466–1477

```
1468 Перебор — for (FAnimRecorderInstance& Instance : RecorderInstances)
1470   Если (Instance.Recorder->InRecording())
1472     Возвращает true
1476 Возвращает false
```

<a id="sym-1086880"></a>

## FAnimationRecorderManager::GetCurrentlyRecordingSequence

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1479 · function

```
UAnimSequence * FAnimationRecorderManager::GetCurrentlyRecordingSequence(USkeletalMeshComponent * Component)
```

AST · строки 1479–1490

```
1481 Перебор — for (FAnimRecorderInstance& Instance : RecorderInstances)
1483   Если (Instance.SkelComp == Component)
1485     Возвращает Instance.Recorder->GetAnimationObject()
1489 Возвращает nullptr
```

<a id="sym-1086881"></a>

## FAnimationRecorderManager::GetCurrentRecordingTime

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1492 · function

```
float FAnimationRecorderManager::GetCurrentRecordingTime(USkeletalMeshComponent * Component)
```

AST · строки 1492–1503

```
1494 Перебор — for (FAnimRecorderInstance& Instance : RecorderInstances)
1496   Если (Instance.SkelComp == Component)
1498     Возвращает Instance.Recorder->GetTimeRecorded()
1502 Возвращает 0.0f
```

<a id="sym-1086882"></a>

## FAnimationRecorderManager::GetInitialRootTransform

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1505 · function

```
const FTransform & FAnimationRecorderManager::GetInitialRootTransform(USkeletalMeshComponent * Component) const
```

Границы Ctags · строки 1505–1515

```
1507 Перебор — for (const FAnimRecorderInstance& Instance : RecorderInstances)
1509   Если (Instance.SkelComp == Component)
1511     Возвращает Instance.Recorder->GetInitialRootTransform()
1514 Возвращает FTransform::Identity
```

<a id="sym-1086883"></a>

## FAnimationRecorderManager::StopRecordingAnimation

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1517 · function

```
void FAnimationRecorderManager::StopRecordingAnimation(USkeletalMeshComponent * Component,bool bShowMessage)
```

AST · строки 1517–1534

```
1519 Цикл — for (int32 Idx = 0; Idx < RecorderInstances.Num(); ++Idx)
1521   Объявляет — FAnimRecorderInstance& Inst = RecorderInstances[Idx];
1522   Если (Inst.SkelComp == Component)
1525     Вызывает Inst.FinishRecording(bShowMessage)
1528     Вызывает RecorderInstances.RemoveAtSwap(Idx, EAllowShrinking::No)
1531     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1086884"></a>

## FAnimationRecorderManager::StopRecordingDeadAnimations

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1536 · function

```
void FAnimationRecorderManager::StopRecordingDeadAnimations(bool bShowMessage)
```

AST · строки 1536–1552

```
1538 Вызывает RecorderInstances.RemoveAll([&](FAnimRecorderInstance& Instance) { if (!Instance.SkelComp.IsValid()) { // stop and finalize recorded data Instance.FinishRecording(bShowMessage); // make sure we are cleaned up return true; } return false; } )
```

<a id="sym-1086885"></a>

## FAnimationRecorderManager::StopRecordingDeadAnimations::__anon00aedfaa0302

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1539 · function

```
FAnimationRecorderManager::StopRecordingDeadAnimations::__anon00aedfaa0302(FAnimRecorderInstance& Instance)
```

Лямбда AST · строки 1539–1550

```
1538 Захват лямбды — [&]
1540 Если (!Instance.SkelComp.IsValid())
1543   Вызывает Instance.FinishRecording(bShowMessage)
1546   Возвращает true
1549 Возвращает false
```

<a id="sym-1086886"></a>

## FAnimationRecorderManager::StopRecordingAllAnimations

Source/Editor/SequenceRecorder/Private/AnimationRecorder.cpp, строка 1554 · function

```
void FAnimationRecorderManager::StopRecordingAllAnimations()
```

AST · строки 1554–1562

```
1556 Перебор — for (auto& Inst : RecorderInstances)
1558   Вызывает Inst.FinishRecording()
1561 Вызывает RecorderInstances.Empty()
```

<a id="sym-1086887"></a>

## UAnimationRecordingParameters::GetRecordingDurationSeconds

Source/Editor/SequenceRecorder/Private/AnimationRecorderParameters.cpp, строка 7 · function

```
float UAnimationRecordingParameters::GetRecordingDurationSeconds()
```

Выбирает возвращаемое выражение по условию bEndAfterDuration. При истинном условии вычисляется MaximumDurationSeconds, при ложном — FAnimationRecordingSettings::UnboundedMaximumLength.

AST · строки 7–10

```
9 Возвращает bEndAfterDuration ? MaximumDurationSeconds : FAnimationRecordingSettings::UnboundedMaximumLength
```

<a id="sym-1086888"></a>

## UAnimationRecordingParameters::GetRecordingFrameRate

Source/Editor/SequenceRecorder/Private/AnimationRecorderParameters.cpp, строка 12 · function

```
const FFrameRate & UAnimationRecordingParameters::GetRecordingFrameRate()
```

Границы Ctags · строки 12–15

```
14 Возвращает SampleFrameRate
```

<a id="sym-1086889"></a>

## UAnimationRecordingParameters::GetRecordingDurationSeconds

Source/Editor/SequenceRecorder/Private/AnimationRecorderParameters.h, строка 20 · prototype

```
float UAnimationRecordingParameters::GetRecordingDurationSeconds()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086887)

<a id="sym-1086890"></a>

## UAnimationRecordingParameters::GetRecordingFrameRate

Source/Editor/SequenceRecorder/Private/AnimationRecorderParameters.h, строка 21 · prototype

```
const FFrameRate & UAnimationRecordingParameters::GetRecordingFrameRate()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086888)

<a id="sym-1086891"></a>

## UAnimationRecordingParameters::PostInitProperties

Source/Editor/SequenceRecorder/Private/AnimationRecorderParameters.h, строка 23 · function

```
void UAnimationRecordingParameters::PostInitProperties()
```

AST с фрагментами · строки 23–34

```
25 Вызывает Super::PostInitProperties()
26 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (SampleRate > 0.f)
29 Объявляет — FString FrameRateFormat = FString::Printf(TEXT("1/%f"), SampleRate);
30 Вызывает TryParseString(SampleFrameRate, *FrameRateFormat)
31 Записывает в SampleRate значение 0.f
33 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1086892"></a>

## FPropertiesToRecordForClassDetailsCustomization::CustomizeHeader

Source/Editor/SequenceRecorder/Private/PropertiesToRecordForClassDetailsCustomization.cpp, строка 15 · function

```
void FPropertiesToRecordForClassDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 15–22

```
17 Операция — HeaderRow. NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1086893"></a>

## FPropertiesToRecordForClassDetailsCustomization::CustomizeChildren

Source/Editor/SequenceRecorder/Private/PropertiesToRecordForClassDetailsCustomization.cpp, строка 24 · function

```
void FPropertiesToRecordForClassDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 24–43

```
26 Объявляет — TSharedRef<IPropertyHandle> ClassProperty = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPropertiesToRecordForClass, Class)).ToSharedRef();
27 Объявляет — TSharedRef<IPropertyHandle> PropertiesProperty = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPropertiesToRecordForClass, Properties)).ToSharedRef();
29 Вызывает ChildBuilder.AddProperty(ClassProperty)
31 Операция — ChildBuilder.AddProperty(PropertiesProperty) .CustomWidget() .NameContent() [ PropertiesProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(300.0f) .MaxDesiredWidth(400.0f) [ SNew(SClassPropertyRecorderSettings, ClassProperty, PropertiesProperty, CustomizationUtils) ]
```

<a id="sym-1086894"></a>

## FPropertiesToRecordForActorClassDetailsCustomization::CustomizeHeader

Source/Editor/SequenceRecorder/Private/PropertiesToRecordForClassDetailsCustomization.cpp, строка 45 · function

```
void FPropertiesToRecordForActorClassDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 45–52

```
47 Операция — HeaderRow. NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1086895"></a>

## FPropertiesToRecordForActorClassDetailsCustomization::CustomizeChildren

Source/Editor/SequenceRecorder/Private/PropertiesToRecordForClassDetailsCustomization.cpp, строка 54 · function

```
void FPropertiesToRecordForActorClassDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 54–73

```
56 Объявляет — TSharedRef<IPropertyHandle> ClassProperty = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPropertiesToRecordForActorClass, Class)).ToSharedRef();
57 Объявляет — TSharedRef<IPropertyHandle> PropertiesProperty = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPropertiesToRecordForActorClass, Properties)).ToSharedRef();
59 Вызывает ChildBuilder.AddProperty(ClassProperty)
61 Операция — ChildBuilder.AddProperty(PropertiesProperty) .CustomWidget() .NameContent() [ PropertiesProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(300.0f) .MaxDesiredWidth(400.0f) [ SNew(SClassPropertyRecorderSettings, ClassProperty, PropertiesProperty, CustomizationUtils) ]
```

<a id="sym-1086896"></a>

## FPropertiesToRecordForClassDetailsCustomization::MakeInstance

Source/Editor/SequenceRecorder/Private/PropertiesToRecordForClassDetailsCustomization.h, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FPropertiesToRecordForClassDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPropertiesToRecordForClassDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FPropertiesToRecordForClassDetailsCustomization)
```

<a id="sym-1086897"></a>

## FPropertiesToRecordForClassDetailsCustomization::CustomizeHeader

Source/Editor/SequenceRecorder/Private/PropertiesToRecordForClassDetailsCustomization.h, строка 21 · prototype

```
void FPropertiesToRecordForClassDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086892)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1086898"></a>

## FPropertiesToRecordForClassDetailsCustomization::CustomizeChildren

Source/Editor/SequenceRecorder/Private/PropertiesToRecordForClassDetailsCustomization.h, строка 22 · prototype

```
void FPropertiesToRecordForClassDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086893)

<a id="sym-1086899"></a>

## FPropertiesToRecordForActorClassDetailsCustomization::MakeInstance

Source/Editor/SequenceRecorder/Private/PropertiesToRecordForClassDetailsCustomization.h, строка 28 · function

```
TSharedRef<IPropertyTypeCustomization> FPropertiesToRecordForActorClassDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPropertiesToRecordForActorClassDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает MakeShareable(new FPropertiesToRecordForActorClassDetailsCustomization)
```

<a id="sym-1086900"></a>

## FPropertiesToRecordForActorClassDetailsCustomization::CustomizeHeader

Source/Editor/SequenceRecorder/Private/PropertiesToRecordForClassDetailsCustomization.h, строка 34 · prototype

```
void FPropertiesToRecordForActorClassDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086894)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1086901"></a>

## FPropertiesToRecordForActorClassDetailsCustomization::CustomizeChildren

Source/Editor/SequenceRecorder/Private/PropertiesToRecordForClassDetailsCustomization.h, строка 35 · prototype

```
void FPropertiesToRecordForActorClassDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086895)

<a id="sym-1086902"></a>

## SClassPropertyRecorderSettings::Construct

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.cpp, строка 48 · function

```
void SClassPropertyRecorderSettings::Construct(const FArguments & Args,const TSharedRef<class IPropertyHandle> & InClassHandle,const TSharedRef<class IPropertyHandle> & InPropertiesHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 48–79

```
50 Записывает в PropertiesHandle значение InPropertiesHandle
51 Записывает в ClassHandle значение InClassHandle
53 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SClassPropertyRecorderSettings::GetText) .Font(CustomizationUtils.GetRegularFont()) .AutoWrapText(true) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("ChoosePropertiesButtonToolTip", "Choose properties to be recorded for this class")) .OnClicked(this, &SClassPropertyRecorderSettings::HandleChoosePropertiesButtonClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) ] ] ]
```

<a id="sym-1086903"></a>

## SClassPropertyRecorderSettings::GetText

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.cpp, строка 81 · function

```
FText SClassPropertyRecorderSettings::GetText() const
```

AST · строки 81–98

```
83 Если (PropertiesHandle.IsValid())
85   Объявляет — TArray<FName>* PropertiesToRecord = GetPropertyNameArray();
86   Если (PropertiesToRecord != nullptr && PropertiesToRecord->Num() > 0)
88     Объявляет — FText Text = FText::Format(LOCTEXT("SinglePropertyToRecordFormat", "{0}"), FText::FromName((*PropertiesToRecord)[0]));
89     Цикл — for (int32 PropertyIndex = 1; PropertyIndex < PropertiesToRecord->Num(); ++PropertyIndex)
91       Записывает в Text значение FText::Format(LOCTEXT("PropertiesToRecordFormat", "{0}, {1}"), Text, FText::FromName((*PropertiesToRecord)[PropertyIndex]))
93     Возвращает Text
97 Возвращает LOCTEXT("NoPropertiesToRecord", "None")
```

<a id="sym-1086904"></a>

## SClassPropertyRecorderSettings::HandleChoosePropertiesButtonClicked

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.cpp, строка 100 · function

```
FReply SClassPropertyRecorderSettings::HandleChoosePropertiesButtonClicked()
```

AST · строки 100–137

```
102 Если (ClassHandle.IsValid() && PropertiesHandle.IsValid())
104   Объявляет — FDetailsViewArgs DetailsViewArgs;
105   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
106   Записывает в DetailsViewArgs.bHideSelectionTip значение true
107   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
108   Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
110   Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SClassPropertyRecorderSettings::ShouldShowProperty))
111   Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SClassPropertyRecorderSettings::IsPropertyReadOnly))
112   Вызывает DetailsView->SetExtensionHandler(SharedThis(this))
113   Вызывает DetailsView->SetDisableCustomDetailLayouts(true)
115   Объявляет — TArray<void*> RawData;
116   Вызывает ClassHandle->AccessRawData(RawData)
117   Вызывает check(RawData.Num() > 0)
118   Объявляет — TSubclassOf<UObject>& Class = *reinterpret_cast<TSubclassOf<UObject>*>(RawData[0]);
119   Вызывает DetailsView->SetObject(Class.GetDefaultObject())
121   Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("PropertyPickerWindowTitle", "Choose Properties to Be Recorded")) .ClientSize(FVector2D(400, 550));
125   Вызывает Window->SetContent( SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("PropertyWindow.WindowBorder"))) [ DetailsView ] )
134   Вызывает FSlateApplication::Get().AddModalWindow(Window, FGlobalTabmanager::Get()->GetRootWindow().ToSharedRef())
136 Возвращает FReply::Handled()
```

<a id="sym-1086905"></a>

## ShouldShowProperty_Recursive

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.cpp, строка 139 · function

```
bool ShouldShowProperty_Recursive(const FProperty * InProperty)
```

AST · строки 139–158

```
141 Если (InProperty->IsA<FStructProperty>())
143   Объявляет — const FStructProperty* StructProperty = CastFieldChecked<const FStructProperty>(InProperty);
144   Цикл — for (const FProperty* Property = StructProperty->Struct->PropertyLink; Property; Property = Property->PropertyLinkNext)
146     Если (Property->HasAnyPropertyFlags(CPF_Interp) && FMovieSceneMultiPropertyRecorder::CanPropertyBeRecorded(*Property))
148       Возвращает true
150     Иначе
150       Если (ShouldShowProperty_Recursive(Property))
152         Возвращает true
157 Возвращает false
```

<a id="sym-1086906"></a>

## SClassPropertyRecorderSettings::ShouldShowProperty

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.cpp, строка 160 · function

```
bool SClassPropertyRecorderSettings::ShouldShowProperty(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 160–166

```
162 Объявляет — bool bShow = InPropertyAndParent.Property.HasAnyPropertyFlags(CPF_Interp) && FMovieSceneMultiPropertyRecorder::CanPropertyBeRecorded(InPropertyAndParent.Property);
165 Возвращает bShow || ShouldShowProperty_Recursive(&InPropertyAndParent.Property)
```

<a id="sym-1086907"></a>

## SClassPropertyRecorderSettings::IsPropertyReadOnly

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.cpp, строка 168 · function

```
bool SClassPropertyRecorderSettings::IsPropertyReadOnly(const FPropertyAndParent & InPropertyAndParent) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–171

```
170 Возвращает true
```

<a id="sym-1086908"></a>

## SClassPropertyRecorderSettings::IsPropertyExtendable

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.cpp, строка 173 · function

```
bool SClassPropertyRecorderSettings::IsPropertyExtendable(const UClass * InObjectClass,const class IPropertyHandle & PropertyHandle) const
```

AST · строки 173–176

```
175 Возвращает PropertyHandle.GetProperty()->HasAnyPropertyFlags(CPF_Interp) && FMovieSceneMultiPropertyRecorder::CanPropertyBeRecorded(*PropertyHandle.GetProperty())
```

<a id="sym-1086909"></a>

## SClassPropertyRecorderSettings::ExtendWidgetRow

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.cpp, строка 178 · function

```
void SClassPropertyRecorderSettings::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailLayoutBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 178–195

```
180 Объявляет — ECheckBoxState InitialState = ECheckBoxState::Unchecked;
181 Объявляет — FName PropertyName = *PropertyHandle->GeneratePathToProperty();
183 Объявляет — TArray<FName>* PropertiesToRecord = GetPropertyNameArray();
184 Если (PropertiesToRecord != nullptr)
186   Записывает в InitialState значение PropertiesToRecord->Contains(PropertyName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
189 Операция — InWidgetRow.ExtensionContent() [ SNew(SCheckBox) .OnCheckStateChanged(this, &SClassPropertyRecorderSettings::HandlePropertyCheckStateChanged, PropertyHandle) .IsChecked(InitialState) ]
```

<a id="sym-1086910"></a>

## SClassPropertyRecorderSettings::HandlePropertyCheckStateChanged

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.cpp, строка 197 · function

```
void SClassPropertyRecorderSettings::HandlePropertyCheckStateChanged(ECheckBoxState InState,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 197–218

```
199 Если (PropertyHandle.IsValid() && PropertiesHandle.IsValid())
201   Объявляет — TArray<FName>* PropertiesToRecord = GetPropertyNameArray();
203   Если (PropertiesToRecord != nullptr)
205     Объявляет — FName PropertyPath = *PropertyHandle->GeneratePathToProperty();
206     Если (InState == ECheckBoxState::Checked)
208       Вызывает PropertiesToRecord->AddUnique(PropertyPath)
210     Иначе
212       Вызывает PropertiesToRecord->Remove(PropertyPath)
215     Вызывает PropertiesHandle->NotifyPostChange(InState == ECheckBoxState::Checked ? EPropertyChangeType::ArrayAdd : EPropertyChangeType::ArrayRemove)
```

<a id="sym-1086911"></a>

## SClassPropertyRecorderSettings::GetPropertyNameArray

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.cpp, строка 220 · function

```
TArray<FName> * SClassPropertyRecorderSettings::GetPropertyNameArray() const
```

AST · строки 220–233

```
222 Вызывает check(PropertiesHandle.IsValid())
224 Объявляет — TArray<void*> RawData;
225 Вызывает PropertiesHandle->AccessRawData(RawData)
226 Вызывает check(RawData.Num() > 0)
227 Если (RawData[0] != nullptr)
229   Возвращает reinterpret_cast<TArray<FName>*>(RawData[0])
232 Возвращает nullptr
```

<a id="sym-1086912"></a>

## SClassPropertyRecorderSettings::SLATE_BEGIN_ARGS

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.h, строка 24 · function

```
SClassPropertyRecorderSettings::SLATE_BEGIN_ARGS(SClassPropertyRecorderSettings)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1086913"></a>

## SClassPropertyRecorderSettings::SLATE_END_ARGS

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.h, строка 28 · prototype

```
SClassPropertyRecorderSettings::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1086914"></a>

## SClassPropertyRecorderSettings::GetText

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.h, строка 34 · prototype

```
FText SClassPropertyRecorderSettings::GetText() const
```

[Разбор связанной реализации](symbols-1087.md#sym-1086903)

Комментарий исходника

```
Get the text to display describing the properties we are recording
```

<a id="sym-1086915"></a>

## SClassPropertyRecorderSettings::HandleChoosePropertiesButtonClicked

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.h, строка 37 · prototype

```
FReply SClassPropertyRecorderSettings::HandleChoosePropertiesButtonClicked()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086904)

Комментарий исходника

```
Handle clicking the 'edit' button
```

<a id="sym-1086916"></a>

## SClassPropertyRecorderSettings::ShouldShowProperty

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.h, строка 40 · prototype

```
bool SClassPropertyRecorderSettings::ShouldShowProperty(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-1087.md#sym-1086906)

Комментарий исходника

```
Hide non-keyable properties in the picker window
```

<a id="sym-1086917"></a>

## SClassPropertyRecorderSettings::IsPropertyReadOnly

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.h, строка 43 · prototype

```
bool SClassPropertyRecorderSettings::IsPropertyReadOnly(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-1087.md#sym-1086907)

Комментарий исходника

```
Make all properties read-only
```

<a id="sym-1086918"></a>

## SClassPropertyRecorderSettings::HandlePropertyCheckStateChanged

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.h, строка 46 · prototype

```
void SClassPropertyRecorderSettings::HandlePropertyCheckStateChanged(ECheckBoxState InState,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086910)

Комментарий исходника

```
Handle a property being marked for recording
```

<a id="sym-1086919"></a>

## SClassPropertyRecorderSettings::GetPropertyNameArray

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.h, строка 49 · prototype

```
TArray<FName> * SClassPropertyRecorderSettings::GetPropertyNameArray() const
```

[Разбор связанной реализации](symbols-1087.md#sym-1086911)

Комментарий исходника

```
Helper function to get the actual name array from the property handle
```

<a id="sym-1086920"></a>

## SClassPropertyRecorderSettings::IsPropertyExtendable

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.h, строка 52 · prototype

```
bool SClassPropertyRecorderSettings::IsPropertyExtendable(const UClass * InObjectClass,const class IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-1087.md#sym-1086908)

Комментарий исходника

```
IDetailPropertyExtensionHandler interface
```

<a id="sym-1086921"></a>

## SClassPropertyRecorderSettings::ExtendWidgetRow

Source/Editor/SequenceRecorder/Private/SClassPropertyRecorderSettings.h, строка 53 · prototype

```
void SClassPropertyRecorderSettings::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailLayoutBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086909)

<a id="sym-1086922"></a>

## SCreateAnimationDlg::Construct

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.cpp, строка 37 · function

```
void SCreateAnimationDlg::Construct(const FArguments & InArgs)
```

AST · строки 37–189

```
39 Записывает в AssetPath значение FText::FromString(FPackageName::GetLongPackagePath(InArgs._DefaultAssetPath.ToString()))
40 Записывает в AssetName значение FText::FromString(FPackageName::GetLongPackageAssetName(InArgs._DefaultAssetPath.ToString()))
42 Если (AssetPath.IsEmpty())
44   Записывает в AssetPath значение LastUsedAssetPath
46   Если (AssetPath.IsEmpty())
48     Записывает в AssetPath значение FText::FromString(TEXT("/Game"))
51 Иначе
53   Записывает в LastUsedAssetPath значение AssetPath
56 Если (AssetName.IsEmpty())
59   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
60   Объявляет — FString OutPackageName, OutAssetName;
61   Объявляет — FString PackageName = AssetPath.ToString() + TEXT("/NewAnimation");
63   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageName, TEXT(""), OutPackageName, OutAssetName)
64   Записывает в AssetName значение FText::FromString(OutAssetName)
67 Объявляет — FPathPickerConfig PathPickerConfig;
68 Записывает в PathPickerConfig.DefaultPath значение AssetPath.ToString()
69 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SCreateAnimationDlg::OnPathChange)
70 Записывает в PathPickerConfig.bAddDefaultPath значение true
72 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
73 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
75 Объявляет — FDetailsViewArgs DetailsViewArgs;
76 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
77 Записывает в DetailsViewArgs.bShowOptions значение false
78 Записывает в DetailsViewArgs.bAllowSearch значение false
79 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
80 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
81 Записывает в DetailsViewArgs.bLockable значение false
82 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
83 Записывает в DetailsViewArgs.ViewIdentifier значение "AnimationRecorder"
85 Объявляет — TSharedPtr<class IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
86 Вызывает GetMutableDefault<UAnimationRecordingParameters>()->LoadConfig()
87 Вызывает DetailsView->SetObject(GetMutableDefault<UAnimationRecordingParameters>(), true)
88 Вызывает DetailsView->OnFinishedChangingProperties().AddLambda([](const FPropertyChangedEvent& InEvent) { GetMutableDefault<UAnimationRecordingParameters>()->SaveConfig(); })
90 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SCreateAnimationDlg_Title", "Create New Animation Object")) .SupportsMinimize(false) .SupportsMaximize(false) //.SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450,450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("SelectPath", "Select Path to create animation")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ] +SVerticalBox::Slot() .FillHeight(1) .Padding(3) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] +SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 10, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AnimationName", "Animation Name")) ] +SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text(AssetName) .OnTextCommitted(this, &SCreateAnimationDlg::OnNameChange) .MinDesiredWidth(250) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ DetailsView.ToSharedRef() ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SCreateAnimationDlg::OnButtonClick, EAppReturnType::Ok) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SCreateAnimationDlg::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-1086923"></a>

## SCreateAnimationDlg::Construct::__anona1be92720102

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.cpp, строка 88 · function

```
SCreateAnimationDlg::Construct::__anona1be92720102(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Вызывает GetMutableDefault<UAnimationRecordingParameters>()->SaveConfig()
```

<a id="sym-1086924"></a>

## SCreateAnimationDlg::OnNameChange

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.cpp, строка 191 · function

```
void SCreateAnimationDlg::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

Выполняет присваивание AssetName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–194

```
193 Записывает в AssetName значение NewName
```

<a id="sym-1086925"></a>

## SCreateAnimationDlg::OnPathChange

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.cpp, строка 196 · function

```
void SCreateAnimationDlg::OnPathChange(const FString & NewPath)
```

AST · строки 196–200

```
198 Записывает в AssetPath значение FText::FromString(NewPath)
199 Записывает в LastUsedAssetPath значение AssetPath
```

<a id="sym-1086926"></a>

## SCreateAnimationDlg::OnButtonClick

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.cpp, строка 202 · function

```
FReply SCreateAnimationDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 202–218

```
204 Записывает в UserResponse значение ButtonID
206 Если (ButtonID != EAppReturnType::Cancel)
208   Если (!ValidatePackage())
211     Возвращает FReply::Handled()
215 Вызывает RequestDestroyWindow()
217 Возвращает FReply::Handled()
```

<a id="sym-1086927"></a>

## SCreateAnimationDlg::ValidatePackage

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.cpp, строка 221 · function

```
bool SCreateAnimationDlg::ValidatePackage()
```

AST · строки 221–234

```
223 Объявляет — FText Reason;
224 Объявляет — FString FullPath = GetFullAssetPath();
226 Если (!FPackageName::IsValidLongPackageName(FullPath, false, &Reason) || !FName(*AssetName.ToString()).IsValidObjectName(Reason))
229   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Reason)
230   Возвращает false
233 Возвращает true
```

<a id="sym-1086928"></a>

## SCreateAnimationDlg::ShowModal

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.cpp, строка 236 · function

```
EAppReturnType::Type SCreateAnimationDlg::ShowModal()
```

AST · строки 236–240

```
238 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
239 Возвращает UserResponse
```

<a id="sym-1086929"></a>

## SCreateAnimationDlg::GetAssetPath

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.cpp, строка 242 · function

```
FString SCreateAnimationDlg::GetAssetPath()
```

Возвращает результат AssetPath.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает AssetPath.ToString()
```

<a id="sym-1086930"></a>

## SCreateAnimationDlg::GetAssetName

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.cpp, строка 247 · function

```
FString SCreateAnimationDlg::GetAssetName()
```

Возвращает результат AssetName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает AssetName.ToString()
```

<a id="sym-1086931"></a>

## SCreateAnimationDlg::GetFullAssetPath

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.cpp, строка 252 · function

```
FString SCreateAnimationDlg::GetFullAssetPath()
```

AST · строки 252–255

```
254 Возвращает AssetPath.ToString() + "/" + AssetName.ToString()
```

<a id="sym-1086932"></a>

## SCreateAnimationDlg::SLATE_BEGIN_ARGS

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 15 · function

```
SCreateAnimationDlg::SLATE_BEGIN_ARGS(SCreateAnimationDlg)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-1086933"></a>

## SCreateAnimationDlg::SLATE_ARGUMENT

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 18 · function

```
SCreateAnimationDlg::SLATE_ARGUMENT(FText,DefaultAssetPath)
```

Границы Ctags · строки 18–23

```
23 Пустое тело функции.
```

<a id="sym-1086934"></a>

## SCreateAnimationDlg::Construct

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 25 · prototype

```
void SCreateAnimationDlg::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086922)

<a id="sym-1086935"></a>

## SCreateAnimationDlg::ShowModal

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 29 · prototype

```
EAppReturnType::Type SCreateAnimationDlg::ShowModal()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086928)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-1086936"></a>

## SCreateAnimationDlg::GetAssetPath

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 32 · prototype

```
FString SCreateAnimationDlg::GetAssetPath()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086929)

Комментарий исходника

```
Gets the resulting asset path
```

<a id="sym-1086937"></a>

## SCreateAnimationDlg::GetAssetName

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 35 · prototype

```
FString SCreateAnimationDlg::GetAssetName()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086930)

Комментарий исходника

```
Gets the resulting asset name
```

<a id="sym-1086938"></a>

## SCreateAnimationDlg::GetFullAssetPath

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 38 · prototype

```
FString SCreateAnimationDlg::GetFullAssetPath()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086931)

Комментарий исходника

```
Gets the resulting full asset path (path+'/'+name)
```

<a id="sym-1086939"></a>

## SCreateAnimationDlg::GetRecordingParameters

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 41 · function

```
UAnimationRecordingParameters * SCreateAnimationDlg::GetRecordingParameters() const
```

AST · строки 41–41

```
41 Возвращает GetMutableDefault<UAnimationRecordingParameters>()
```

<a id="sym-1086940"></a>

## SCreateAnimationDlg::OnPathChange

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 45 · prototype

```
void SCreateAnimationDlg::OnPathChange(const FString & NewPath)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086925)

<a id="sym-1086941"></a>

## SCreateAnimationDlg::OnNameChange

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 46 · prototype

```
void SCreateAnimationDlg::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086924)

<a id="sym-1086942"></a>

## SCreateAnimationDlg::OnButtonClick

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 47 · prototype

```
FReply SCreateAnimationDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-1087.md#sym-1086926)

<a id="sym-1086943"></a>

## SCreateAnimationDlg::ValidatePackage

Source/Editor/SequenceRecorder/Private/SCreateAnimationDlg.h, строка 49 · prototype

```
bool SCreateAnimationDlg::ValidatePackage()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086927)

<a id="sym-1086944"></a>

## SSequenceRecorderActorListRow::SLATE_BEGIN_ARGS

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 63 · function

```
SSequenceRecorderActorListRow::SLATE_BEGIN_ARGS(SSequenceRecorderActorListRow)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1086945"></a>

## SSequenceRecorderActorListRow::SLATE_ARGUMENT

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 66 · function

```
SSequenceRecorderActorListRow::SLATE_ARGUMENT(UActorRecording *,Recording)
```

Границы Ctags · строки 66–79

```
72 Записывает в RecordingPtr значение Args._Recording
74 Вызывает SMultiColumnTableRow<UActorRecording*>::Construct( FSuperRowType::FArguments() .Padding(1.0f), OwnerTableView )
```

<a id="sym-1086946"></a>

## SSequenceRecorderActorListRow::GenerateWidgetForColumn

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 82 · function

```
TSharedRef<SWidget> SSequenceRecorderActorListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 82–150

```
84 Если (ColumnName == ActiveColumnName)
86   Возвращает SNew(SButton) .ContentPadding(0) .OnClicked(this, &SSequenceRecorderActorListRow::ToggleRecordingActive) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(LOCTEXT("ActiveButtonToolTip", "Toggle Recording Active")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(this, &SSequenceRecorderActorListRow::GetActiveBrushForRecording) ]
100 Иначе
100   Если (ColumnName == ItemColumnName)
102     Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .Padding( 2.0f, 0.0f, 2.0f, 0.0f ) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SSequenceRecorderActorListRow::GetRecordingActorName))) ]
111   Иначе
111     Если (ColumnName == TargetNameColumnName)
113       Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .Padding( 2.0f, 0.0f, 2.0f, 0.0f ) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .ToolTipText(LOCTEXT("TargetNameToolTip", "Optional target track name to record to")) .Text(this, &SSequenceRecorderActorListRow::GetRecordingTargetName) .OnTextChanged(this, &SSequenceRecorderActorListRow::SetRecordingTargetName) ]
124     Иначе
124       Если (ColumnName == AnimationColumnName)
126         Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .Padding( 2.0f, 0.0f, 2.0f, 0.0f ) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SSequenceRecorderActorListRow::GetRecordingAnimationName))) ]
135       Иначе
135         Если (ColumnName == TakeColumnName)
137           Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SSequenceRecorderActorListRow::GetRecordingTakeBorderColor) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<int32>) .Value(this, &SSequenceRecorderActorListRow::GetRecordingTake) .OnValueChanged(this, &SSequenceRecorderActorListRow::SetRecordingTake) ]
149 Возвращает SNullWidget::NullWidget
```

<a id="sym-1086947"></a>

## SSequenceRecorderActorListRow::ToggleRecordingActive

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 154 · function

```
FReply SSequenceRecorderActorListRow::ToggleRecordingActive()
```

AST · строки 154–161

```
156 Если (RecordingPtr.IsValid())
158   Записывает в RecordingPtr.Get()->bActive значение !RecordingPtr.Get()->bActive
160 Возвращает FReply::Handled()
```

<a id="sym-1086948"></a>

## SSequenceRecorderActorListRow::GetActiveBrushForRecording

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 163 · function

```
const FSlateBrush * SSequenceRecorderActorListRow::GetActiveBrushForRecording() const
```

AST · строки 163–173

```
165 Если (RecordingPtr.IsValid() && RecordingPtr.Get()->bActive)
167   Возвращает FAppStyle::GetBrush("SequenceRecorder.Common.RecordingActive")
169 Иначе
171   Возвращает FAppStyle::GetBrush("SequenceRecorder.Common.RecordingInactive")
```

<a id="sym-1086949"></a>

## SSequenceRecorderActorListRow::GetRecordingActorName

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 175 · function

```
FText SSequenceRecorderActorListRow::GetRecordingActorName() const
```

AST · строки 175–184

```
177 Объявляет — FText ActorName(LOCTEXT("InvalidActorName", "None"));
178 Если (RecordingPtr.IsValid() && RecordingPtr.Get()->GetActorToRecord() != nullptr)
180   Записывает в ActorName значение FText::FromString(RecordingPtr.Get()->GetActorToRecord()->GetActorLabel())
183 Возвращает ActorName
```

<a id="sym-1086950"></a>

## SSequenceRecorderActorListRow::GetRecordingTargetName

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 186 · function

```
FText SSequenceRecorderActorListRow::GetRecordingTargetName() const
```

AST · строки 186–205

```
188 Объявляет — FText TargetName(LOCTEXT("InvalidActorName", "None"));
189 Если (RecordingPtr.IsValid())
191   Если (RecordingPtr.Get()->TargetName.IsEmpty())
193     Если (RecordingPtr.Get()->GetActorToRecord() != nullptr)
195       Записывает в TargetName значение FText::FromString(RecordingPtr.Get()->GetActorToRecord()->GetActorLabel())
198   Иначе
200     Записывает в TargetName значение RecordingPtr.Get()->TargetName
204 Возвращает TargetName
```

<a id="sym-1086951"></a>

## SSequenceRecorderActorListRow::SetRecordingTargetName

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 207 · function

```
void SSequenceRecorderActorListRow::SetRecordingTargetName(const FText & InText)
```

AST · строки 207–217

```
209 Если (RecordingPtr.IsValid())
211   Записывает в RecordingPtr.Get()->TargetName значение InText
214   Записывает в RecordingPtr.Get()->TakeNumber значение 1
215   Записывает в RecordingPtr.Get()->TargetLevelSequence значение nullptr
```

<a id="sym-1086952"></a>

## SSequenceRecorderActorListRow::GetRecordingAnimationName

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 219 · function

```
FText SSequenceRecorderActorListRow::GetRecordingAnimationName() const
```

AST · строки 219–235

```
221 Объявляет — FText AnimationName(LOCTEXT("InvalidAnimationName", "None"));
222 Если (RecordingPtr.IsValid())
224   Если (!RecordingPtr.Get()->bSpecifyTargetAnimation)
226     Записывает в AnimationName значение LOCTEXT("AutoCreatedAnimationName", "Auto")
228   Иначе
228     Если (RecordingPtr.Get()->TargetAnimation != nullptr)
230       Записывает в AnimationName значение FText::FromString(RecordingPtr.Get()->TargetAnimation->GetName())
234 Возвращает AnimationName
```

<a id="sym-1086953"></a>

## SSequenceRecorderActorListRow::GetRecordingTake

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 237 · function

```
TOptional<int32> SSequenceRecorderActorListRow::GetRecordingTake() const
```

AST · строки 237–245

```
239 Если (RecordingPtr.IsValid())
241   Возвращает RecordingPtr.Get()->TakeNumber
244 Возвращает 1
```

<a id="sym-1086954"></a>

## SSequenceRecorderActorListRow::GetRecordingTakeBorderColor

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 247 · function

```
FSlateColor SSequenceRecorderActorListRow::GetRecordingTakeBorderColor() const
```

AST · строки 247–268

```
249 Если (RecordingPtr.IsValid())
251   Объявляет — const USequenceRecorderSettings* Settings = GetDefault<USequenceRecorderSettings>();
253   Объявляет — const FString SequenceName = FSequenceRecorder::Get().GetSequenceRecordingName();
254   Объявляет — TOptional<int32> TakeNumber = GetRecordingTake();
255   Объявляет — FString TargetName = GetRecordingTargetName().ToString();
256   Объявляет — FString SessionName = !SequenceName.IsEmpty() ? SequenceName : TEXT("RecordedSequence");
257   Объявляет — FString AssetPath = FSequenceRecorder::Get().GetSequenceRecordingBasePath() / SessionName / TargetName;
259   Объявляет — FString TakeName = SequenceRecorderUtils::MakeTakeName(TargetName, SessionName, TakeNumber.GetValue());
261   Если (SequenceRecorderUtils::DoesTakeExist(AssetPath, TargetName, SessionName, TakeNumber.GetValue()))
263     Возвращает FLinearColor::Red
267 Возвращает FLinearColor::White
```

<a id="sym-1086955"></a>

## SSequenceRecorderActorListRow::SetRecordingTake

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 270 · function

```
void SSequenceRecorderActorListRow::SetRecordingTake(int32 InTakeNumber)
```

AST · строки 270–276

```
272 Если (RecordingPtr.IsValid())
274   Записывает в RecordingPtr.Get()->TakeNumber значение InTakeNumber
```

<a id="sym-1086956"></a>

## OnDocLinkClicked

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 281 · function

```
void OnDocLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 281–296

```
283 Объявляет — const FString* Url = Metadata.Find(TEXT("href"));
284 Если (Url)
286   Если (FEngineAnalytics::IsAvailable())
288     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
289     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DocLink"), *Url))
291     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.SequenceRecorder.DeprecationWarning.DocLinkClicked"), EventAttributes)
294   Вызывает IDocumentation::Get()->Open(*Url, FDocumentationSourceInfo(TEXT("editor")))
```

<a id="sym-1086957"></a>

## SSequenceRecorderDeprecationMessage::SLATE_BEGIN_ARGS

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 302 · function

```
SSequenceRecorderDeprecationMessage::SLATE_BEGIN_ARGS(SSequenceRecorderDeprecationMessage)
```

AST · строки 302–303

```
303 Пустое тело функции.
```

<a id="sym-1086958"></a>

## SSequenceRecorderDeprecationMessage::SLATE_END_ARGS

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 304 · function

```
SSequenceRecorderDeprecationMessage::SLATE_END_ARGS()
```

Границы Ctags · строки 304–339

```
308 Операция — ChildSlot [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0.4f, 0.f, 0.f, 1.f)) .BorderImage(FAppStyle::GetBrush(TEXT("WhiteBrush"))) .Visibility(this, &SSequenceRecorderDeprecationMessage::GetWarningMessageVisibility) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ SNew(SRichTextBlock) .Text(LOCTEXT("SequenceRecorderLastVersionSupported", "As of 4.26, Sequence Recorder is no longer supported by UE4 and will be removed from the engine in the near future. Once removed, you will <NormalText.Important>no longer be able to run Sequence Recorder</>.\nPlease use <a id=\"TakeRecorderDoc\" href=\"/Engine/Sequencer/Workflow/TakeRecorder\" style=\"DarkHyperlink\">Take Recorder</>")) .AutoWrapText(true) .DecoratorStyleSet(&FAppStyle::Get()) + SRichTextBlock::HyperlinkDecorator(TEXT("TakeRecorderDoc"), FSlateHyperlinkRun::FOnClick::CreateStatic(&OnDocLinkClicked)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("DismissSequenceRecorderSupportWarning", "Dismiss")) .OnClicked(this, &SSequenceRecorderDeprecationMessage::DismissWarningForever) ] ] ]
```

<a id="sym-1086959"></a>

## SSequenceRecorderDeprecationMessage::DismissWarningForever

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 341 · function

```
FReply SSequenceRecorderDeprecationMessage::DismissWarningForever()
```

AST · строки 341–354

```
343 Если (GConfig)
345   Вызывает GConfig->SetBool(TEXT("SequenceRecorder"), TEXT("HasDismissedDeprecationWarning"), true, GEditorIni)
347   Если (FEngineAnalytics::IsAvailable())
349     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.SequenceRecorder.DeprecationWarning.Dimissed"))
353 Возвращает FReply::Handled()
```

<a id="sym-1086960"></a>

## SSequenceRecorderDeprecationMessage::GetWarningMessageVisibility

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 356 · function

```
EVisibility SSequenceRecorderDeprecationMessage::GetWarningMessageVisibility() const
```

AST · строки 356–367

```
358 Если (GConfig)
360   Объявляет — bool bDismissed = false;
361   Вызывает GConfig->GetBool(TEXT("SequenceRecorder"), TEXT("HasDismissedDeprecationWarning"), bDismissed, GEditorIni)
363   Возвращает bDismissed ? EVisibility::Collapsed : EVisibility::Visible
366 Возвращает EVisibility::Collapsed
```

<a id="sym-1086961"></a>

## SSequenceRecorder::Construct

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 370 · function

```
void SSequenceRecorder::Construct(const FArguments & Args)
```

AST · строки 370–575

```
372 Записывает в bInsideSelectionChanged значение false
373 Записывает в CommandList значение MakeShareable(new FUICommandList)
375 Вызывает BindCommands()
377 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
379 Объявляет — FDetailsViewArgs DetailsViewArgs;
380 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
381 Записывает в DetailsViewArgs.bAllowSearch значение false
383 Записывает в SelectedRecordingItemDetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
384 Записывает в SequenceRecordingDetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
385 Записывает в RecordingGroupDetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
387 Объявляет — TWeakPtr<SSequenceRecorder> WeakPtr = SharedThis(this);
388 Вызывает RecordingGroupDetailsView->RegisterInstancedCustomPropertyLayout(USequenceRecorderActorGroup::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FActorGroupDetailsCustomization::MakeInstance, WeakPtr))
390 Вызывает SequenceRecordingDetailsView->SetObject(GetMutableDefault<USequenceRecorderSettings>())
391 Вызывает RecordingGroupDetailsView->SetObject(GetMutableDefault<USequenceRecorderActorGroup>())
393 Объявляет — FToolBarBuilder ToolBarBuilder(CommandList, FMultiBoxCustomization::None);
395 Вызывает ToolBarBuilder.BeginSection(TEXT("Recording"))
397 Вызывает ToolBarBuilder.AddToolBarButton(FSequenceRecorderCommands::Get().RecordAll)
398 Вызывает ToolBarBuilder.AddToolBarButton(FSequenceRecorderCommands::Get().StopAll)
400 Вызывает ToolBarBuilder.EndSection()
402 Вызывает ToolBarBuilder.BeginSection(TEXT("RecordingManagement"))
404 Вызывает ToolBarBuilder.AddToolBarButton(FSequenceRecorderCommands::Get().AddRecording)
405 Вызывает ToolBarBuilder.AddToolBarButton(FSequenceRecorderCommands::Get().AddCurrentPlayerRecording)
406 Вызывает ToolBarBuilder.AddToolBarButton(FSequenceRecorderCommands::Get().RemoveRecording)
407 Вызывает ToolBarBuilder.AddToolBarButton(FSequenceRecorderCommands::Get().RemoveAllRecordings)
409 Вызывает ToolBarBuilder.EndSection()
411 Объявляет — TSharedPtr<SVerticalBox> DetailsViewVerticalBox;
412 Объявляет — TSharedPtr<SVerticalBox> ListViewVerticalBox;
414 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Value(0.33f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SSequenceRecorderDeprecationMessage) ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 4.0f, 0.0f, 0.0f)) [ ToolBarBuilder.MakeWidget() ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(FMargin(0.0f, 4.0f, 0.0f, 0.0f)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(4.0f, 4.0f)) [ SNew(SOverlay) +SOverlay::Slot() [ SAssignNew(ListViewVerticalBox, SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew( SDropTarget ) .OnAllowDrop( this, &SSequenceRecorder::OnRecordingActorListAllowDrop ) .OnDropped( this, &SSequenceRecorder::OnRecordingActorListDrop ) .Content() [ SAssignNew(ActorListView, SListView<UActorRecording*>) .ListItemsSource(&FSequenceRecorder::Get().GetQueuedActorRecordings()) .SelectionMode(ESelectionMode::SingleToggle) .OnGenerateRow(this, &SSequenceRecorder::MakeListViewWidget) .OnSelectionChanged(this, &SSequenceRecorder::OnActorListSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ActiveColumnName) .FillWidth(10.0f) .DefaultLabel(LOCTEXT("ActiveColumnName", "Active")) + SHeaderRow::Column(ItemColumnName) .FillWidth(30.0f) .DefaultLabel(LOCTEXT("ActorHeaderName", "Actor")) + SHeaderRow::Column(TargetNameColumnName) .FillWidth(30.0f) .DefaultLabel(LOCTEXT("TargetNameHeaderName", "Name")) + SHeaderRow::Column(AnimationColumnName) .FillWidth(20.0f) .DefaultLabel(LOCTEXT("AnimationHeaderName", "Anim")) + SHeaderRow::Column(TakeColumnName) .FillWidth(10.0f) .DefaultLabel(LOCTEXT("TakeHeaderName", "Take")) ) ] ] ] +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .MaxHeight(2.0f) [ SAssignNew(DelayProgressBar, SProgressBar) .Percent(this, &SSequenceRecorder::GetDelayPercent) .Visibility(this, &SSequenceRecorder::GetDelayProgressVisibilty) ] ] ] ] ] +SSplitter::Slot() .Value(0.66f) [ SNew(SScrollBox) +SScrollBox::Slot() [ SAssignNew(DetailsViewVerticalBox, SVerticalBox) .IsEnabled_Lambda([]() { return !FSequenceRecorder::Get().IsRecording(); }) +SVerticalBox::Slot() [ RecordingGroupDetailsView.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ SequenceRecordingDetailsView.ToSharedRef() ] ] ] ]
522 Перебор — for (TSharedPtr<ISequenceRecorderExtender> Extender : FSequenceRecorder::Get().GetSequenceRecorderExtenders())
524   Объявляет — TSharedPtr<IDetailsView> DetailView = Extender->MakeSettingDetailsView();
525   Если (DetailView.IsValid())
527     Операция — DetailsViewVerticalBox->AddSlot() .AutoHeight() [ DetailView.ToSharedRef() ]
534 Операция — DetailsViewVerticalBox->AddSlot() .AutoHeight() [ SelectedRecordingItemDetailsView.ToSharedRef() ]
542 Перебор — for (TSharedPtr<ISequenceRecorderExtender> Extender : FSequenceRecorder::Get().GetSequenceRecorderExtenders())
544   Объявляет — TSharedPtr<SListView<USequenceRecordingBase*>> CreatedListView;
545   Объявляет — TSharedPtr<SWidget> ListWidget = Extender->MakeListWidget(CreatedListView, ISequenceRecorderExtender::FListViewSelectionChanged::CreateRaw(this, &SSequenceRecorder::OnListSelectionChanged));
546   Если (ListWidget.IsValid() && CreatedListView.IsValid())
548     Операция — ListViewVerticalBox->AddSlot() .FillHeight(1.0f) [ ListWidget.ToSharedRef() ]
554     Вызывает ExtenderListViews.Add(CreatedListView)
558 Операция — ListViewVerticalBox->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(this, &SSequenceRecorder::GetTargetSequenceName) ]
566 Если (!ActiveTimerHandle.IsValid())
568   Записывает в ActiveTimerHandle значение RegisterActiveTimer(0.1f, FWidgetActiveTimerDelegate::CreateSP(this, &SSequenceRecorder::HandleRefreshItems))
571 Вызывает FSequenceRecorder::Get().OnRecordingGroupAddedDelegate.AddRaw(this, &SSequenceRecorder::HandleRecordingGroupAddedToSequenceRecorder)
572 Ветка препроцессора — #if WITH_EDITOR
573   Вызывает FEditorSupportDelegates::PrepareToCleanseEditorObject.AddRaw(this, &SSequenceRecorder::HandleMapUnload)
```

<a id="sym-1086962"></a>

## SSequenceRecorder::Construct::__anon815913960102

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 507 · function

```
SSequenceRecorder::Construct::__anon815913960102()
```

Лямбда AST · строки 507–507

```
507 Захват лямбды — []
507 Возвращает !FSequenceRecorder::Get().IsRecording()
```

<a id="sym-1086963"></a>

## SSequenceRecorder::~SSequenceRecorder

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 577 · function

```
SSequenceRecorder::~SSequenceRecorder()
```

AST · строки 577–584

```
579 Ветка препроцессора — #if WITH_EDITOR
580   Вызывает FEditorSupportDelegates::PrepareToCleanseEditorObject.RemoveAll(this)
582 Вызывает FSequenceRecorder::Get().OnRecordingGroupAddedDelegate.RemoveAll(this)
```

<a id="sym-1086964"></a>

## SSequenceRecorder::HandleMapUnload

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 586 · function

```
void SSequenceRecorder::HandleMapUnload(UObject * Object)
```

AST · строки 586–609

```
588 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
589 Если (EditorWorld == Object)
593   Вызывает SelectedRecordingItemDetailsView->SetObject(nullptr)
598   Вызывает FSequenceRecorder::Get().ClearQueuedRecordings()
599   Вызывает ActorListView->RebuildList()
600   Перебор — for (TSharedPtr<SListView<USequenceRecordingBase*>>& ListView : ExtenderListViews)
602     Вызывает ListView->RebuildList()
607   Вызывает RecordingGroupDetailsView->SetObject(GetMutableDefault<USequenceRecorderActorGroup>())
```

<a id="sym-1086965"></a>

## SSequenceRecorder::BindCommands

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 611 · function

```
void SSequenceRecorder::BindCommands()
```

AST · строки 611–665

```
613 Вызывает CommandList->MapAction(FSequenceRecorderCommands::Get().RecordAll, FExecuteAction::CreateSP(this, &SSequenceRecorder::HandleRecord), FCanExecuteAction::CreateSP(this, &SSequenceRecorder::CanRecord), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SSequenceRecorder::IsRecordVisible) )
620 Вызывает CommandList->MapAction(FSequenceRecorderCommands::Get().StopAll, FExecuteAction::CreateSP(this, &SSequenceRecorder::HandleStopAll), FCanExecuteAction::CreateSP(this, &SSequenceRecorder::CanStopAll), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SSequenceRecorder::IsStopAllVisible) )
627 Вызывает CommandList->MapAction(FSequenceRecorderCommands::Get().AddRecording, FExecuteAction::CreateSP(this, &SSequenceRecorder::HandleAddRecording), FCanExecuteAction::CreateSP(this, &SSequenceRecorder::CanAddRecording) )
632 Вызывает CommandList->MapAction(FSequenceRecorderCommands::Get().AddCurrentPlayerRecording, FExecuteAction::CreateSP(this, &SSequenceRecorder::HandleAddCurrentPlayerRecording), FCanExecuteAction::CreateSP(this, &SSequenceRecorder::CanAddCurrentPlayerRecording) )
637 Вызывает CommandList->MapAction(FSequenceRecorderCommands::Get().RemoveRecording, FExecuteAction::CreateSP(this, &SSequenceRecorder::HandleRemoveRecording), FCanExecuteAction::CreateSP(this, &SSequenceRecorder::CanRemoveRecording) )
642 Вызывает CommandList->MapAction(FSequenceRecorderCommands::Get().RemoveAllRecordings, FExecuteAction::CreateSP(this, &SSequenceRecorder::HandleRemoveAllRecordings), FCanExecuteAction::CreateSP(this, &SSequenceRecorder::CanRemoveAllRecordings) )
647 Вызывает CommandList->MapAction(FSequenceRecorderCommands::Get().AddRecordingGroup, FExecuteAction::CreateSP(this, &SSequenceRecorder::HandleAddRecordingGroup), FCanExecuteAction::CreateSP(this, &SSequenceRecorder::CanAddRecordingGroup) )
652 Вызывает CommandList->MapAction(FSequenceRecorderCommands::Get().RemoveRecordingGroup, FExecuteAction::CreateSP(this, &SSequenceRecorder::HandleRemoveRecordingGroup), FCanExecuteAction::CreateSP(this, &SSequenceRecorder::CanRemoveRecordingGroup) )
657 Вызывает CommandList->MapAction(FSequenceRecorderCommands::Get().DuplicateRecordingGroup, FExecuteAction::CreateSP(this, &SSequenceRecorder::HandleDuplicateRecordingGroup), FCanExecuteAction::CreateSP(this, &SSequenceRecorder::CanDuplicateRecordingGroup) )
663 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
664 Вызывает LevelEditorModule.GetGlobalLevelEditorActions()->Append(CommandList.ToSharedRef())
```

<a id="sym-1086966"></a>

## SSequenceRecorder::MakeListViewWidget

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 667 · function

```
TSharedRef<ITableRow> SSequenceRecorder::MakeListViewWidget(UActorRecording * Recording,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 667–672

```
669 Возвращает SNew(SSequenceRecorderActorListRow, OwnerTable) .Recording(Recording)
```

<a id="sym-1086967"></a>

## SSequenceRecorder::OnActorListSelectionChanged

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 674 · function

```
void SSequenceRecorder::OnActorListSelectionChanged(UActorRecording * Recording,ESelectInfo::Type SelectionType)
```

AST · строки 674–695

```
676 Если (bInsideSelectionChanged)
678   Завершает вызов без значения
681 Объявляет — TGuardValue<bool> TmpValue(bInsideSelectionChanged, true);
682 Перебор — for (TSharedPtr<ISequenceRecorderExtender> Extender : FSequenceRecorder::Get().GetSequenceRecorderExtenders())
684   Вызывает Extender->SetListViewSelection(nullptr)
687 Если (Recording)
689   Вызывает SelectedRecordingItemDetailsView->SetObject(Recording)
691 Иначе
693   Вызывает SelectedRecordingItemDetailsView->SetObject(nullptr)
```

<a id="sym-1086968"></a>

## SSequenceRecorder::OnListSelectionChanged

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 697 · function

```
void SSequenceRecorder::OnListSelectionChanged(USequenceRecordingBase * InRecoderBase)
```

AST · строки 697–719

```
699 Если (bInsideSelectionChanged)
701   Завершает вызов без значения
704 Объявляет — TGuardValue<bool> TmpValue(bInsideSelectionChanged, true);
705 Вызывает ActorListView->SetSelection(nullptr, ESelectInfo::Direct)
706 Перебор — for (TSharedPtr<ISequenceRecorderExtender> Extender : FSequenceRecorder::Get().GetSequenceRecorderExtenders())
708   Вызывает Extender->SetListViewSelection(nullptr)
711 Если (InRecoderBase)
713   Вызывает SelectedRecordingItemDetailsView->SetObject(InRecoderBase)
715 Иначе
717   Вызывает SelectedRecordingItemDetailsView->SetObject(nullptr)
```

<a id="sym-1086969"></a>

## SSequenceRecorder::HandleRecord

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 721 · function

```
void SSequenceRecorder::HandleRecord()
```

AST · строки 721–724

```
723 Вызывает FSequenceRecorder::Get().StartRecording()
```

<a id="sym-1086970"></a>

## SSequenceRecorder::CanRecord

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 726 · function

```
bool SSequenceRecorder::CanRecord() const
```

AST · строки 726–729

```
728 Возвращает FSequenceRecorder::Get().HasQueuedRecordings()
```

<a id="sym-1086971"></a>

## SSequenceRecorder::IsRecordVisible

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 731 · function

```
bool SSequenceRecorder::IsRecordVisible() const
```

AST · строки 731–734

```
733 Возвращает !FSequenceRecorder::Get().IsRecording() && !FAnimationRecorderManager::Get().IsRecording() && !FSequenceRecorder::Get().IsDelaying()
```

<a id="sym-1086972"></a>

## SSequenceRecorder::HandleStopAll

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 736 · function

```
void SSequenceRecorder::HandleStopAll()
```

AST · строки 736–739

```
738 Вызывает FSequenceRecorder::Get().StopRecording()
```

<a id="sym-1086973"></a>

## SSequenceRecorder::CanStopAll

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 741 · function

```
bool SSequenceRecorder::CanStopAll() const
```

AST · строки 741–744

```
743 Возвращает FSequenceRecorder::Get().IsRecording() || FAnimationRecorderManager::Get().IsRecording() || FSequenceRecorder::Get().IsDelaying()
```

<a id="sym-1086974"></a>

## SSequenceRecorder::IsStopAllVisible

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 746 · function

```
bool SSequenceRecorder::IsStopAllVisible() const
```

AST · строки 746–749

```
748 Возвращает FSequenceRecorder::Get().IsRecording() || FAnimationRecorderManager::Get().IsRecording() || FSequenceRecorder::Get().IsDelaying()
```

<a id="sym-1086975"></a>

## SSequenceRecorder::HandleAddRecording

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 751 · function

```
void SSequenceRecorder::HandleAddRecording()
```

AST · строки 751–754

```
753 Вызывает FSequenceRecorder::Get().AddNewQueuedRecordingsForSelectedActors()
```

<a id="sym-1086976"></a>

## SSequenceRecorder::CanAddRecording

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 756 · function

```
bool SSequenceRecorder::CanAddRecording() const
```

AST · строки 756–759

```
758 Возвращает !FAnimationRecorderManager::Get().IsRecording()
```

<a id="sym-1086977"></a>

## SSequenceRecorder::HandleAddCurrentPlayerRecording

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 761 · function

```
void SSequenceRecorder::HandleAddCurrentPlayerRecording()
```

AST · строки 761–764

```
763 Вызывает FSequenceRecorder::Get().AddNewQueuedRecordingForCurrentPlayer()
```

<a id="sym-1086978"></a>

## SSequenceRecorder::CanAddCurrentPlayerRecording

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 766 · function

```
bool SSequenceRecorder::CanAddCurrentPlayerRecording() const
```

AST · строки 766–769

```
768 Возвращает FSequenceRecorder::Get().CanAddNewQueuedRecordingForCurrentPlayer()
```

<a id="sym-1086979"></a>

## SSequenceRecorder::HandleRemoveRecording

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 771 · function

```
void SSequenceRecorder::HandleRemoveRecording()
```

AST · строки 771–816

```
773 Объявляет — TArray<UActorRecording*> SelectedActorRecordings;
774 Вызывает ActorListView->GetSelectedItems(SelectedActorRecordings)
775 Объявляет — UActorRecording* SelectedActorRecording = SelectedActorRecordings.Num() > 0 ? SelectedActorRecordings[0] : nullptr;
777 Если (SelectedActorRecording)
779   Вызывает FSequenceRecorder::Get().RemoveQueuedRecording(SelectedActorRecording)
784   Если (FSequenceRecorder::Get().GetCurrentRecordingGroup().IsValid())
786     Вызывает FSequenceRecorder::Get().GetCurrentRecordingGroup()->RecordedActors.Remove(SelectedActorRecording)
789   Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = SelectedRecordingItemDetailsView->GetSelectedObjects();
790   Если (SelectedObjects.Num() > 0 && SelectedObjects[0].Get() == SelectedActorRecording)
792     Вызывает SelectedRecordingItemDetailsView->SetObject(nullptr)
795 Иначе
797   Перебор — for (TSharedPtr<SListView<USequenceRecordingBase*>>& ListView : ExtenderListViews)
799     Объявляет — TArray<USequenceRecordingBase*> SelectedBaseRecordings;
800     Вызывает ListView->GetSelectedItems(SelectedBaseRecordings)
802     Объявляет — USequenceRecordingBase* SelectedBaseRecording = SelectedBaseRecordings.Num() > 0 ? SelectedBaseRecordings[0] : nullptr;
803     Если (SelectedBaseRecording)
805       Вызывает FSequenceRecorder::Get().RemoveQueuedRecording(SelectedBaseRecording)
807       Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = SelectedRecordingItemDetailsView->GetSelectedObjects();
808       Если (SelectedObjects.Num() > 0 && SelectedObjects[0].Get() == SelectedBaseRecording)
810         Вызывает SelectedRecordingItemDetailsView->SetObject(nullptr)
811         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1086980"></a>

## SSequenceRecorder::CanRemoveRecording

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 818 · function

```
bool SSequenceRecorder::CanRemoveRecording() const
```

AST · строки 818–847

```
820 Объявляет — int32 NumItemsSelected = 0;
821 Перебор — for (const TSharedPtr<SListView<USequenceRecordingBase*>>& ListView : ExtenderListViews)
823   Объявляет — TArray<USequenceRecordingBase*> SelectedBaseRecordings;
824   Вызывает ListView->GetSelectedItems(SelectedBaseRecordings)
826   Перебор — for (USequenceRecordingBase* SelectedBaseRecording : SelectedBaseRecordings)
828     Если (SelectedBaseRecording)
830       Операция — ++NumItemsSelected
835 Объявляет — TArray<UActorRecording*> SelectedActorRecordings;
836 Вызывает ActorListView->GetSelectedItems(SelectedActorRecordings)
838 Перебор — for (UActorRecording* ActorRecording : SelectedActorRecordings)
840   Если (ActorRecording)
842     Операция — ++NumItemsSelected
846 Возвращает (NumItemsSelected > 0) && !FSequenceRecorder::Get().IsRecording() && !FAnimationRecorderManager::Get().IsRecording()
```

<a id="sym-1086981"></a>

## SSequenceRecorder::HandleRemoveAllRecordings

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 849 · function

```
void SSequenceRecorder::HandleRemoveAllRecordings()
```

AST · строки 849–857

```
851 Вызывает FSequenceRecorder::Get().ClearQueuedRecordings()
852 Если (FSequenceRecorder::Get().GetCurrentRecordingGroup().IsValid())
854   Вызывает FSequenceRecorder::Get().GetCurrentRecordingGroup()->RecordedActors.Empty()
856 Вызывает SelectedRecordingItemDetailsView->SetObject(nullptr)
```

<a id="sym-1086982"></a>

## SSequenceRecorder::CanRemoveAllRecordings

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 859 · function

```
bool SSequenceRecorder::CanRemoveAllRecordings() const
```

AST · строки 859–862

```
861 Возвращает FSequenceRecorder::Get().HasQueuedRecordings() && !FSequenceRecorder::Get().IsRecording() && !FAnimationRecorderManager::Get().IsRecording()
```

<a id="sym-1086983"></a>

## SSequenceRecorder::HandleRefreshItems

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 864 · function

```
EActiveTimerReturnType SSequenceRecorder::HandleRefreshItems(double InCurrentTime,float InDeltaTime)
```

AST · строки 864–877

```
866 Если (FSequenceRecorder::Get().AreQueuedRecordingsDirty())
868   Вызывает ActorListView->RequestListRefresh()
869   Перебор — for (TSharedPtr<SListView<USequenceRecordingBase*>>& ListView : ExtenderListViews)
871     Вызывает ListView->RequestListRefresh()
873   Вызывает FSequenceRecorder::Get().ResetQueuedRecordingsDirty()
876 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1086984"></a>

## SSequenceRecorder::HandleAddRecordingGroup

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 879 · function

```
void SSequenceRecorder::HandleAddRecordingGroup()
```

AST · строки 879–883

```
881 Объявляет — TWeakObjectPtr<USequenceRecorderActorGroup> ActorGroup = FSequenceRecorder::Get().AddRecordingGroup();
882 Вызывает check(ActorGroup.IsValid())
```

<a id="sym-1086985"></a>

## SSequenceRecorder::HandleRecordingGroupAddedToSequenceRecorder

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 885 · function

```
void SSequenceRecorder::HandleRecordingGroupAddedToSequenceRecorder(TWeakObjectPtr<USequenceRecorderActorGroup> ActorGroup)
```

AST · строки 885–896

```
887 Если (ActorGroup.IsValid())
889   Вызывает RecordingGroupDetailsView->SetObject(ActorGroup.Get())
891 Иначе
894   Вызывает RecordingGroupDetailsView->SetObject(GetMutableDefault<USequenceRecorderActorGroup>())
```

<a id="sym-1086986"></a>

## SSequenceRecorder::CanAddRecordingGroup

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 898 · function

```
bool SSequenceRecorder::CanAddRecordingGroup() const
```

AST · строки 898–901

```
900 Возвращает !FSequenceRecorder::Get().IsRecording()
```

<a id="sym-1086987"></a>

## SSequenceRecorder::HandleLoadRecordingActorGroup

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 903 · function

```
void SSequenceRecorder::HandleLoadRecordingActorGroup(FName Name)
```

AST · строки 903–917

```
905 Вызывает FSequenceRecorder::Get().LoadRecordingGroup(Name)
908 Если (FSequenceRecorder::Get().GetCurrentRecordingGroup().IsValid())
910   Вызывает RecordingGroupDetailsView->SetObject(FSequenceRecorder::Get().GetCurrentRecordingGroup().Get())
912 Иначе
915   Вызывает RecordingGroupDetailsView->SetObject(GetMutableDefault<USequenceRecorderActorGroup>())
```

<a id="sym-1086988"></a>

## SSequenceRecorder::HandleRemoveRecordingGroup

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 919 · function

```
void SSequenceRecorder::HandleRemoveRecordingGroup()
```

AST · строки 919–937

```
921 Вызывает FSequenceRecorder::Get().RemoveCurrentRecordingGroup()
925 Объявляет — TArray<FName> RecordingProfiles = FSequenceRecorder::Get().GetRecordingGroupNames();
926 Если (RecordingProfiles.Num() > 0)
928   Вызывает FSequenceRecorder::Get().LoadRecordingGroup(RecordingProfiles[RecordingProfiles.Num() - 1])
929   Вызывает check(FSequenceRecorder::Get().GetCurrentRecordingGroup().Get())
931   Вызывает RecordingGroupDetailsView->SetObject(FSequenceRecorder::Get().GetCurrentRecordingGroup().Get())
933 Иначе
935   Вызывает RecordingGroupDetailsView->SetObject(GetMutableDefault<USequenceRecorderActorGroup>())
```

<a id="sym-1086989"></a>

## SSequenceRecorder::CanRemoveRecordingGroup

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 939 · function

```
bool SSequenceRecorder::CanRemoveRecordingGroup() const
```

AST · строки 939–948

```
941 Объявляет — TWeakObjectPtr<USequenceRecorderActorGroup> RecordingGroup = FSequenceRecorder::Get().GetCurrentRecordingGroup();
942 Если (RecordingGroup.IsValid())
944   Возвращает RecordingGroup->GroupName != NAME_None
947 Возвращает false
```

<a id="sym-1086990"></a>

## SSequenceRecorder::HandleDuplicateRecordingGroup

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 950 · function

```
void SSequenceRecorder::HandleDuplicateRecordingGroup()
```

AST · строки 950–953

```
952 Вызывает FSequenceRecorder::Get().DuplicateRecordingGroup()
```

<a id="sym-1086991"></a>

## SSequenceRecorder::CanDuplicateRecordingGroup

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 955 · function

```
bool SSequenceRecorder::CanDuplicateRecordingGroup() const
```

AST · строки 955–964

```
957 Объявляет — TWeakObjectPtr<USequenceRecorderActorGroup> RecordingGroup = FSequenceRecorder::Get().GetCurrentRecordingGroup();
958 Если (RecordingGroup.IsValid())
960   Возвращает RecordingGroup->GroupName != NAME_None
963 Возвращает false
```

<a id="sym-1086992"></a>

## SSequenceRecorder::GetDelayPercent

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 966 · function

```
TOptional<float> SSequenceRecorder::GetDelayPercent() const
```

AST · строки 966–971

```
968 Объявляет — const float Delay = GetDefault<USequenceRecorderSettings>()->RecordingDelay;
969 Объявляет — const float Countdown = FSequenceRecorder::Get().GetCurrentDelay();
970 Возвращает Delay > 0.0f ? Countdown / Delay : 0.0f
```

<a id="sym-1086993"></a>

## SSequenceRecorder::GetDelayProgressVisibilty

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 973 · function

```
EVisibility SSequenceRecorder::GetDelayProgressVisibilty() const
```

AST · строки 973–976

```
975 Возвращает FSequenceRecorder::Get().IsDelaying() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1086994"></a>

## SSequenceRecorder::GetTargetSequenceName

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 978 · function

```
FText SSequenceRecorder::GetTargetSequenceName() const
```

AST · строки 978–981

```
980 Возвращает FText::Format(LOCTEXT("NextSequenceFormat", "Next Sequence: {0}"), FText::FromString(FSequenceRecorder::Get().GetNextSequenceName()))
```

<a id="sym-1086995"></a>

## SSequenceRecorder::OnRecordingActorListAllowDrop

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 983 · function

```
bool SSequenceRecorder::OnRecordingActorListAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 983–986

```
985 Возвращает DragDropOperation->IsOfType<FActorDragDropOp>()
```

<a id="sym-1086996"></a>

## SSequenceRecorder::OnRecordingActorListDrop

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.cpp, строка 988 · function

```
FReply SSequenceRecorder::OnRecordingActorListDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 988–1005

```
990 Объявляет — TSharedPtr<FActorDragDropOp> ActorDragDropOperation = InDragDropEvent.GetOperationAs<FActorDragDropOp>();
991 Если ( ActorDragDropOperation )
993   Перебор — for (auto Actor : ActorDragDropOperation->Actors)
995     Если (Actor.IsValid())
997       Вызывает FSequenceRecorder::Get().AddNewQueuedRecording(Actor.Get())
1001   Возвращает FReply::Handled()
1004 Возвращает FReply::Unhandled()
```

<a id="sym-1086997"></a>

## SSequenceRecorder::SLATE_BEGIN_ARGS

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.h, строка 27 · function

```
SSequenceRecorder::SLATE_BEGIN_ARGS(SSequenceRecorder)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1086998"></a>

## SSequenceRecorder::SLATE_END_ARGS

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.h, строка 31 · prototype

```
SSequenceRecorder::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1086999"></a>

## SSequenceRecorder::~SSequenceRecorder

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.h, строка 36 · prototype

```
SSequenceRecorder::~SSequenceRecorder()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086963)

Комментарий исходника

```
SSequenceRecorder destructor
```

<a id="sym-1087000"></a>

## SSequenceRecorder::BindCommands

Source/Editor/SequenceRecorder/Private/SSequenceRecorder.h, строка 40 · prototype

```
void SSequenceRecorder::BindCommands()
```

[Разбор связанной реализации](symbols-1087.md#sym-1086965)

