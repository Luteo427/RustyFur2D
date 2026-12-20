# Записи 400001–401000

[По модулям](README.md) · [Предыдущий том](symbols-0400.md) · [Следующий том](symbols-0402.md)

<a id="sym-400001"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 69 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnDoesItemPassCustomFilter,const ItemType &)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnDoesItemPassCustomFilter,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-400002"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 70 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnDoesSectionPassCustomFilter,const SectionType &)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnDoesSectionPassCustomFilter,const SectionType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-400003"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 71 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams(const FSlateBrush *,FOnGetCategoryBackgroundImage,bool,bool)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (const FSlateBrush *,FOnGetCategoryBackgroundImage,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-400004"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 73 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnItemsDragged,const TArray<ItemType> &,const FPointerEvent &)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnItemsDragged,const TArray<ItemType> &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-400005"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 74 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_OneParam(const ItemKeyType &,FOnGetKeyForItem,const ItemType &)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (const ItemKeyType &,FOnGetKeyForItem,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-400006"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 75 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_OneParam(const CategoryKeyType &,FOnGetKeyForCategory,const CategoryType &)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (const CategoryKeyType &,FOnGetKeyForCategory,const CategoryType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-400007"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 76 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_OneParam(const SectionKeyType &,FOnGetKeyForSection,const SectionType &)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (const SectionKeyType &,FOnGetKeyForSection,const SectionType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-400008"></a>

## SItemSelector::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 77 · prototype

```
SItemSelector::DECLARE_DELEGATE_OneParam(FOnSuggestionUpdated,int32)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSuggestionUpdated,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-400009"></a>

## SItemSelector::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 83 · function

```
SItemSelector::SLATE_BEGIN_ARGS(SItemSelector)
```

AST · строки 83–94

```
84 Инициализирует — : _AllowMultiselect(false) , _ClickActivateMode(EItemSelectorClickActivateMode::DoubleClick) , _PreserveExpansionOnRefresh(false) , _PreserveSelectionOnRefresh(false) , _CategoryRowStyle(&FNiagaraEditorStyle::Get().GetWidgetStyle<FTableRowStyle>("ActionMenu.Row")) , _SectionRowStyle(&FNiagaraEditorStyle::Get().GetWidgetStyle<FTableRowStyle>("ActionMenu.Row")) , _ItemRowStyle(&FNiagaraEditorStyle::Get().GetWidgetStyle<FTableRowStyle>("ActionMenu.Row")) , _ClearSelectionOnClick(true) , _HideSingleSection(true) , _ExpandInitially(true)
94 Пустое тело функции.
```

<a id="sym-400010"></a>

## SItemSelector::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 96 · prototype

```
SItemSelector::SLATE_ARGUMENT(TArray<ItemType>,Items)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The items to display in the item selector.
```

<a id="sym-400011"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::~IItemSelectorItemViewModelUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 248 · prototype

```
SItemSelector::IItemSelectorItemViewModelUtilities::~IItemSelectorItemViewModelUtilities()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-400012"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::IsFiltering

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 250 · prototype

```
bool SItemSelector::IItemSelectorItemViewModelUtilities::IsFiltering() const
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400013"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::IsSearching

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 251 · prototype

```
bool SItemSelector::IItemSelectorItemViewModelUtilities::IsSearching() const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400014"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::GetFilterText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 252 · prototype

```
const FText & SItemSelector::IItemSelectorItemViewModelUtilities::GetFilterText() const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400015"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::DoesItemPassFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 253 · prototype

```
bool SItemSelector::IItemSelectorItemViewModelUtilities::DoesItemPassFilter(const ItemType & InItem) const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400016"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::DoesSectionPassFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 254 · prototype

```
bool SItemSelector::IItemSelectorItemViewModelUtilities::DoesSectionPassFilter(const SectionType & InSection) const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400017"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::GetItemWeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 255 · prototype

```
int32 SItemSelector::IItemSelectorItemViewModelUtilities::GetItemWeight(const ItemType & Item,const TArray<FString> & FilterTerms) const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400018"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::CompareSectionsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 257 · prototype

```
bool SItemSelector::IItemSelectorItemViewModelUtilities::CompareSectionsForEquality(const SectionType & SectionA,const SectionType & SectionB) const
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400019"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::GetOnCompareSectionsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 258 · prototype

```
const FOnCompareSectionsForSorting & SItemSelector::IItemSelectorItemViewModelUtilities::GetOnCompareSectionsForSorting() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400020"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::CompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 259 · prototype

```
bool SItemSelector::IItemSelectorItemViewModelUtilities::CompareCategoriesForEquality(const CategoryType & CategoryA,const CategoryType & CategoryB) const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400021"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::GetOnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 260 · prototype

```
const FOnCompareCategoriesForSorting & SItemSelector::IItemSelectorItemViewModelUtilities::GetOnCompareCategoriesForSorting() const
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400022"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::CompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 261 · prototype

```
bool SItemSelector::IItemSelectorItemViewModelUtilities::CompareItemsForEquality(const ItemType & ItemA,const ItemType & ItemB) const
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400023"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::GetOnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 262 · prototype

```
const FOnCompareItemsForSorting & SItemSelector::IItemSelectorItemViewModelUtilities::GetOnCompareItemsForSorting() const
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400024"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::GetKeyForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 264 · prototype

```
const ItemKeyType SItemSelector::IItemSelectorItemViewModelUtilities::GetKeyForItem(const ItemType & InItem) const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400025"></a>

## SItemSelector::IItemSelectorItemViewModelUtilities::ShouldHideSingleSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 265 · prototype

```
bool SItemSelector::IItemSelectorItemViewModelUtilities::ShouldHideSingleSection() const
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400026"></a>

## SItemSelector::FItemSelectorItemViewModel::FItemSelectorItemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 271 · function

```
SItemSelector::FItemSelectorItemViewModel::FItemSelectorItemViewModel(TSharedRef<IItemSelectorItemViewModelUtilities> InItemUtilities,EItemSelectorItemViewModelType InType)
```

AST · строки 271–275

```
272 Инициализирует — : ItemUtilities(InItemUtilities) , Type(InType)
274 Пустое тело функции.
```

<a id="sym-400027"></a>

## SItemSelector::FItemSelectorItemViewModel::~FItemSelectorItemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 277 · prototype

```
SItemSelector::FItemSelectorItemViewModel::~FItemSelectorItemViewModel()
```

Явное объявление · строки 277–277

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-400028"></a>

## SItemSelector::FItemSelectorItemViewModel::GetItemUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 279 · function

```
TSharedRef<IItemSelectorItemViewModelUtilities> SItemSelector::FItemSelectorItemViewModel::GetItemUtilities() const
```

AST · строки 279–284

```
281 Объявляет — TSharedPtr<IItemSelectorItemViewModelUtilities> ItemUtilitiesPinned = ItemUtilities.Pin();
282 Вызывает checkf(ItemUtilities.IsValid(), TEXT("Item utilities deleted before item."))
283 Возвращает ItemUtilitiesPinned.ToSharedRef()
```

<a id="sym-400029"></a>

## SItemSelector::FItemSelectorItemViewModel::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 286 · function

```
EItemSelectorItemViewModelType SItemSelector::FItemSelectorItemViewModel::GetType() const
```

AST · строки 286–289

```
288 Возвращает Type
```

<a id="sym-400030"></a>

## SItemSelector::FItemSelectorItemViewModel::GetChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 291 · function

```
void SItemSelector::FItemSelectorItemViewModel::GetChildren(TArray<TSharedRef<FItemSelectorItemViewModel>> & OutChildren) const
```

AST · строки 291–309

```
293 Если (GetItemUtilities()->IsFiltering())
295   Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> Children;
296   Вызывает GetChildrenInternal(Children)
297   Перебор — for (TSharedRef<FItemSelectorItemViewModel> Child : Children)
299     Если (Child->PassesFilter())
301       Вызывает OutChildren.Add(Child)
305 Иначе
307   Вызывает GetChildrenInternal(OutChildren)
```

<a id="sym-400031"></a>

## SItemSelector::FItemSelectorItemViewModel::GetItemWeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 311 · function

```
int32 SItemSelector::FItemSelectorItemViewModel::GetItemWeight(const TArray<FString> & FilterTerms) const
```

AST · строки 311–314

```
313 Возвращает -1
```

<a id="sym-400032"></a>

## SItemSelector::FItemSelectorItemViewModel::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 316 · function

```
bool SItemSelector::FItemSelectorItemViewModel::PassesFilter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 316–319

```
318 Возвращает true
```

<a id="sym-400033"></a>

## SItemSelector::FItemSelectorItemViewModel::GetChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 322 · function

```
void SItemSelector::FItemSelectorItemViewModel::GetChildrenInternal(TArray<TSharedRef<FItemSelectorItemViewModel>> & OutChildren) const
```

AST · строки 322–324

```
323 Пустое тело функции.
```

<a id="sym-400034"></a>

## SItemSelector::FItemSelectorItemContainerViewModel::FItemSelectorItemContainerViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 334 · function

```
SItemSelector::FItemSelectorItemContainerViewModel::FItemSelectorItemContainerViewModel(TSharedRef<IItemSelectorItemViewModelUtilities> InItemUtilities,const ItemType & InItem,const ItemKeyType & InItemKey)
```

AST · строки 334–339

```
335 Инициализирует — : FItemSelectorItemViewModel(InItemUtilities, EItemSelectorItemViewModelType::Item) , Item(InItem) , ItemKey(InItemKey)
338 Пустое тело функции.
```

<a id="sym-400035"></a>

## SItemSelector::FItemSelectorItemContainerViewModel::GetItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 341 · function

```
const ItemType & SItemSelector::FItemSelectorItemContainerViewModel::GetItem() const
```

Границы Ctags · строки 341–344

```
343 Возвращает Item
```

<a id="sym-400036"></a>

## SItemSelector::FItemSelectorItemContainerViewModel::GetItemKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 346 · function

```
const ItemKeyType & SItemSelector::FItemSelectorItemContainerViewModel::GetItemKey() const
```

Границы Ctags · строки 346–349

```
348 Возвращает ItemKey
```

<a id="sym-400037"></a>

## SItemSelector::FItemSelectorItemContainerViewModel::GetItemWeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 351 · function

```
int32 SItemSelector::FItemSelectorItemContainerViewModel::GetItemWeight(const TArray<FString> & FilterTerms) const
```

AST · строки 351–354

```
353 Возвращает this->GetItemUtilities()->GetItemWeight(Item, FilterTerms)
```

<a id="sym-400038"></a>

## SItemSelector::FItemSelectorItemContainerViewModel::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 356 · function

```
bool SItemSelector::FItemSelectorItemContainerViewModel::PassesFilter() const
```

AST · строки 356–359

```
358 Возвращает this->GetItemUtilities()->DoesItemPassFilter(Item)
```

<a id="sym-400039"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::FItemSelectorItemCategoryViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 369 · function

```
SItemSelector::FItemSelectorItemCategoryViewModel::FItemSelectorItemCategoryViewModel(TSharedRef<IItemSelectorItemViewModelUtilities> InItemUtilities,const CategoryType & InCategory)
```

AST · строки 369–373

```
370 Инициализирует — : FItemSelectorItemViewModel(InItemUtilities, EItemSelectorItemViewModelType::Category) , Category(InCategory)
372 Пустое тело функции.
```

<a id="sym-400040"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::GetCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 375 · function

```
const CategoryType & SItemSelector::FItemSelectorItemCategoryViewModel::GetCategory() const
```

Границы Ctags · строки 375–378

```
377 Возвращает Category
```

<a id="sym-400041"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::GetItemViewModelsForItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 380 · function

```
void SItemSelector::FItemSelectorItemCategoryViewModel::GetItemViewModelsForItems(const TArray<ItemType> & InItems,TArray<TSharedRef<FItemSelectorItemViewModel>> & OutItemViewModelsForItems)
```

AST · строки 380–395

```
382 Перебор — for (TSharedRef<FItemSelectorItemCategoryViewModel> ChildCategoryViewModel : ChildCategoryViewModels)
384   Вызывает ChildCategoryViewModel->GetItemViewModelsForItems(InItems, OutItemViewModelsForItems)
386 Перебор — for (TSharedRef<FItemSelectorItemContainerViewModel> ChildItemViewModel : ChildItemViewModels)
388   Объявляет — const ItemType& ChildItem = ChildItemViewModel->GetItem();
389   Объявляет — TSharedRef<IItemSelectorItemViewModelUtilities> MyItemUtilities = this->GetItemUtilities();
390   Если (InItems.ContainsByPredicate([ChildItem, MyItemUtilities](const ItemType& Item) { return MyItemUtilities->CompareItemsForEquality(Item, ChildItem); }))
392     Вызывает OutItemViewModelsForItems.Add(ChildItemViewModel)
```

<a id="sym-400042"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::GetItemViewModelsForItems::__anon81fff77b0102

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 390 · function

```
SItemSelector::FItemSelectorItemCategoryViewModel::GetItemViewModelsForItems::__anon81fff77b0102(const ItemType& Item)
```

Лямбда AST · строки 390–390

```
390 Захват лямбды — [ChildItem, MyItemUtilities]
390 Возвращает MyItemUtilities->CompareItemsForEquality(Item, ChildItem)
```

<a id="sym-400043"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::AddCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 397 · function

```
TSharedRef<FItemSelectorItemCategoryViewModel> SItemSelector::FItemSelectorItemCategoryViewModel::AddCategory(const CategoryType & InCategory)
```

AST · строки 397–402

```
399 Объявляет — TSharedRef<FItemSelectorItemCategoryViewModel> NewCategoryViewModel = MakeShared<FItemSelectorItemCategoryViewModel>(this->GetItemUtilities(), InCategory);
400 Вызывает ChildCategoryViewModels.Add(NewCategoryViewModel)
401 Возвращает NewCategoryViewModel
```

<a id="sym-400044"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::FindCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 404 · function

```
TSharedPtr<FItemSelectorItemCategoryViewModel> SItemSelector::FItemSelectorItemCategoryViewModel::FindCategory(const CategoryType & InCategory)
```

AST · строки 404–414

```
406 Перебор — for (TSharedRef<FItemSelectorItemCategoryViewModel> ChildCategoryViewModel : ChildCategoryViewModels)
408   Если (this->GetItemUtilities()->CompareCategoriesForEquality(ChildCategoryViewModel->GetCategory(), InCategory))
410     Возвращает ChildCategoryViewModel
413 Возвращает TSharedPtr<FItemSelectorItemCategoryViewModel>()
```

<a id="sym-400045"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::AddItemDirect

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 416 · function

```
void SItemSelector::FItemSelectorItemCategoryViewModel::AddItemDirect(const ItemType & InItem)
```

AST · строки 416–420

```
418 Объявляет — const ItemKeyType ItemKey = this->GetItemUtilities()->GetKeyForItem(InItem);
419 Вызывает ChildItemViewModels.Add(MakeShared<FItemSelectorItemContainerViewModel>(this->GetItemUtilities(), InItem, ItemKey))
```

<a id="sym-400046"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::FlattenChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 422 · function

```
void SItemSelector::FItemSelectorItemCategoryViewModel::FlattenChildren(TArray<TSharedRef<FItemSelectorItemContainerViewModel>> & FilteredFlattenedItems)
```

AST · строки 422–439

```
424 Перебор — for (TSharedRef<FItemSelectorItemCategoryViewModel> const& CategoryViewModel : ChildCategoryViewModels)
426   Если (CategoryViewModel->PassesFilter())
428     Вызывает CategoryViewModel->FlattenChildren(FilteredFlattenedItems)
432 Перебор — for (TSharedRef<FItemSelectorItemContainerViewModel> const& Item : ChildItemViewModels)
434   Если (Item->PassesFilter())
436     Вызывает FilteredFlattenedItems.Add(Item)
```

<a id="sym-400047"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 441 · function

```
void SItemSelector::FItemSelectorItemCategoryViewModel::SortChildren()
```

AST · строки 441–464

```
443 Объявляет — TSharedRef<IItemSelectorItemViewModelUtilities> Utilities = this->GetItemUtilities();
444 Если (ChildCategoryViewModels.Num() > 0 && Utilities->GetOnCompareCategoriesForSorting().IsBound())
446   Вызывает ChildCategoryViewModels.Sort([Utilities](const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelA, const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelB) { return Utilities->GetOnCompareCategoriesForSorting().Execute(CategoryViewModelA->GetCategory(), CategoryViewModelB->GetCategory()); })
452 Если (ChildItemViewModels.Num() > 0 && Utilities->GetOnCompareItemsForSorting().IsBound())
454   Вызывает ChildItemViewModels.Sort([Utilities](const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelA, const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelB) { return Utilities->GetOnCompareItemsForSorting().Execute(ItemViewModelA->GetItem(), ItemViewModelB->GetItem()); })
460 Перебор — for (TSharedRef<FItemSelectorItemCategoryViewModel> ChildCategoryViewModel : ChildCategoryViewModels)
462   Вызывает ChildCategoryViewModel->SortChildren()
```

<a id="sym-400048"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::SortChildren::__anon81fff77b0202

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 447 · function

```
SItemSelector::FItemSelectorItemCategoryViewModel::SortChildren::__anon81fff77b0202(const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelA, const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelB)
```

Лямбда AST · строки 447–449

```
446 Захват лямбды — [Utilities]
448 Возвращает Utilities->GetOnCompareCategoriesForSorting().Execute(CategoryViewModelA->GetCategory(), CategoryViewModelB->GetCategory())
```

<a id="sym-400049"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::SortChildren::__anon81fff77b0302

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 455 · function

```
SItemSelector::FItemSelectorItemCategoryViewModel::SortChildren::__anon81fff77b0302(const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelA, const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelB)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — [Utilities]
456 Возвращает Utilities->GetOnCompareItemsForSorting().Execute(ItemViewModelA->GetItem(), ItemViewModelB->GetItem())
```

<a id="sym-400050"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::GetItemWeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 466 · function

```
int32 SItemSelector::FItemSelectorItemCategoryViewModel::GetItemWeight(const TArray<FString> & FilterTerms) const
```

AST · строки 466–469

```
468 Возвращает -1
```

<a id="sym-400051"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 471 · function

```
bool SItemSelector::FItemSelectorItemCategoryViewModel::PassesFilter() const
```

AST · строки 471–488

```
473 Перебор — for (const TSharedRef<FItemSelectorItemContainerViewModel>& ChildItemViewModel : ChildItemViewModels)
475   Если (ChildItemViewModel->PassesFilter())
477     Возвращает true
480 Перебор — for (const TSharedRef<FItemSelectorItemCategoryViewModel>& ChildCategoryViewModel : ChildCategoryViewModels)
482   Если (ChildCategoryViewModel->PassesFilter())
484     Возвращает true
487 Возвращает false
```

<a id="sym-400052"></a>

## SItemSelector::FItemSelectorItemCategoryViewModel::GetChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 491 · function

```
void SItemSelector::FItemSelectorItemCategoryViewModel::GetChildrenInternal(TArray<TSharedRef<FItemSelectorItemViewModel>> & OutChildren) const
```

AST · строки 491–495

```
493 Вызывает OutChildren.Append(ChildCategoryViewModels)
494 Вызывает OutChildren.Append(ChildItemViewModels)
```

<a id="sym-400053"></a>

## SItemSelector::FSectionViewModel::FSectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 506 · function

```
SItemSelector::FSectionViewModel::FSectionViewModel(TSharedRef<IItemSelectorItemViewModelUtilities> InItemUtilities,const SectionType & InSection)
```

AST · строки 506–510

```
507 Инициализирует — : FItemSelectorItemViewModel(InItemUtilities, EItemSelectorItemViewModelType::Section) , Section(InSection)
509 Пустое тело функции.
```

<a id="sym-400054"></a>

## SItemSelector::FSectionViewModel::AddItemDirect

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 512 · function

```
void SItemSelector::FSectionViewModel::AddItemDirect(const ItemType & InItem)
```

AST · строки 512–516

```
514 Объявляет — const ItemKeyType ItemKey = this->GetItemUtilities()->GetKeyForItem(InItem);
515 Вызывает ChildItemViewModels.Add(MakeShared<FItemSelectorItemContainerViewModel>(this->GetItemUtilities(), InItem, ItemKey))
```

<a id="sym-400055"></a>

## SItemSelector::FSectionViewModel::AddCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 518 · function

```
TSharedRef<FItemSelectorItemCategoryViewModel> SItemSelector::FSectionViewModel::AddCategory(const CategoryType & InCategory)
```

AST · строки 518–523

```
520 Объявляет — TSharedRef<FItemSelectorItemCategoryViewModel> NewCategoryViewModel = MakeShared<FItemSelectorItemCategoryViewModel>(this->GetItemUtilities(), InCategory);
521 Вызывает ChildCategoryViewModels.Add(NewCategoryViewModel)
522 Возвращает NewCategoryViewModel
```

<a id="sym-400056"></a>

## SItemSelector::FSectionViewModel::FindCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 525 · function

```
TSharedPtr<FItemSelectorItemCategoryViewModel> SItemSelector::FSectionViewModel::FindCategory(const CategoryType & InCategory)
```

AST · строки 525–535

```
527 Перебор — for (TSharedRef<FItemSelectorItemCategoryViewModel> ChildCategoryViewModel : ChildCategoryViewModels)
529   Если (this->GetItemUtilities()->CompareCategoriesForEquality(ChildCategoryViewModel->GetCategory(), InCategory))
531     Возвращает ChildCategoryViewModel
534 Возвращает TSharedPtr<FItemSelectorItemCategoryViewModel>()
```

<a id="sym-400057"></a>

## SItemSelector::FSectionViewModel::FindOrAddCategoryDirect

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 537 · function

```
TSharedRef<FItemSelectorItemCategoryViewModel> SItemSelector::FSectionViewModel::FindOrAddCategoryDirect(const CategoryType & InCategory)
```

AST · строки 537–547

```
539 Объявляет — TSharedPtr<FItemSelectorItemCategoryViewModel> Category = FindCategory(InCategory);
541 Если (!Category.IsValid())
543   Записывает в Category значение AddCategory(InCategory)
546 Возвращает Category.ToSharedRef()
```

<a id="sym-400058"></a>

## SItemSelector::FSectionViewModel::GetItemViewModelsForItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 549 · function

```
void SItemSelector::FSectionViewModel::GetItemViewModelsForItems(const TArray<ItemType> & InItems,TArray<TSharedRef<FItemSelectorItemViewModel>> & OutItemViewModelsForItems)
```

AST · строки 549–564

```
551 Перебор — for (TSharedRef<FItemSelectorItemCategoryViewModel> ChildCategoryViewModel : ChildCategoryViewModels)
553   Вызывает ChildCategoryViewModel->GetItemViewModelsForItems(InItems, OutItemViewModelsForItems)
555 Перебор — for (TSharedRef<FItemSelectorItemContainerViewModel> ChildItemViewModel : ChildItemViewModels)
557   Объявляет — const ItemType& ChildItem = ChildItemViewModel->GetItem();
558   Объявляет — TSharedRef<IItemSelectorItemViewModelUtilities> MyItemUtilities = this->GetItemUtilities();
559   Если (InItems.ContainsByPredicate([ChildItem, MyItemUtilities](const ItemType& Item) { return MyItemUtilities->CompareItemsForEquality(Item, ChildItem); }))
561     Вызывает OutItemViewModelsForItems.Add(ChildItemViewModel)
```

<a id="sym-400059"></a>

## SItemSelector::FSectionViewModel::GetItemViewModelsForItems::__anon81fff77b0402

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 559 · function

```
SItemSelector::FSectionViewModel::GetItemViewModelsForItems::__anon81fff77b0402(const ItemType& Item)
```

Лямбда AST · строки 559–559

```
559 Захват лямбды — [ChildItem, MyItemUtilities]
559 Возвращает MyItemUtilities->CompareItemsForEquality(Item, ChildItem)
```

<a id="sym-400060"></a>

## SItemSelector::FSectionViewModel::FlattenChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 566 · function

```
void SItemSelector::FSectionViewModel::FlattenChildren(TArray<TSharedRef<FItemSelectorItemContainerViewModel>> & FilteredFlattenedItems)
```

AST · строки 566–583

```
568 Перебор — for (TSharedRef<FItemSelectorItemCategoryViewModel> const& Category : ChildCategoryViewModels)
570   Если (Category->PassesFilter())
572     Вызывает Category->FlattenChildren(FilteredFlattenedItems)
576 Перебор — for (TSharedRef<FItemSelectorItemContainerViewModel> const& Item : ChildItemViewModels)
578   Если (Item->PassesFilter())
580     Вызывает FilteredFlattenedItems.Add(Item)
```

<a id="sym-400061"></a>

## SItemSelector::FSectionViewModel::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 585 · function

```
void SItemSelector::FSectionViewModel::SortChildren()
```

AST · строки 585–608

```
587 Объявляет — TSharedRef<IItemSelectorItemViewModelUtilities> Utilities = this->GetItemUtilities();
588 Если (ChildCategoryViewModels.Num() > 0 && Utilities->GetOnCompareCategoriesForSorting().IsBound())
590   Вызывает ChildCategoryViewModels.Sort([Utilities](const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelA, const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelB) { return Utilities->GetOnCompareCategoriesForSorting().Execute(CategoryViewModelA->GetCategory(), CategoryViewModelB->GetCategory()); })
596 Если (ChildItemViewModels.Num() > 0 && Utilities->GetOnCompareItemsForSorting().IsBound())
598   Вызывает ChildItemViewModels.Sort([Utilities](const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelA, const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelB) { return Utilities->GetOnCompareItemsForSorting().Execute(ItemViewModelA->GetItem(), ItemViewModelB->GetItem()); })
604 Перебор — for (TSharedRef<FItemSelectorItemCategoryViewModel> ChildSectionViewModel : ChildCategoryViewModels)
606   Вызывает ChildSectionViewModel->SortChildren()
```

<a id="sym-400062"></a>

## SItemSelector::FSectionViewModel::SortChildren::__anon81fff77b0502

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 591 · function

```
SItemSelector::FSectionViewModel::SortChildren::__anon81fff77b0502(const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelA, const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelB)
```

Лямбда AST · строки 591–593

```
590 Захват лямбды — [Utilities]
592 Возвращает Utilities->GetOnCompareCategoriesForSorting().Execute(CategoryViewModelA->GetCategory(), CategoryViewModelB->GetCategory())
```

<a id="sym-400063"></a>

## SItemSelector::FSectionViewModel::SortChildren::__anon81fff77b0602

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 599 · function

```
SItemSelector::FSectionViewModel::SortChildren::__anon81fff77b0602(const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelA, const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelB)
```

Лямбда AST · строки 599–601

```
598 Захват лямбды — [Utilities]
600 Возвращает Utilities->GetOnCompareItemsForSorting().Execute(ItemViewModelA->GetItem(), ItemViewModelB->GetItem())
```

<a id="sym-400064"></a>

## SItemSelector::FSectionViewModel::GetSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 610 · function

```
const SectionType & SItemSelector::FSectionViewModel::GetSection() const
```

Границы Ctags · строки 610–613

```
612 Возвращает Section
```

<a id="sym-400065"></a>

## SItemSelector::FSectionViewModel::GetItemWeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 615 · function

```
int32 SItemSelector::FSectionViewModel::GetItemWeight(const TArray<FString> & FilterTerms) const
```

AST · строки 615–618

```
617 Возвращает -1
```

<a id="sym-400066"></a>

## SItemSelector::FSectionViewModel::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 620 · function

```
bool SItemSelector::FSectionViewModel::PassesFilter() const
```

AST · строки 620–623

```
622 Возвращает this->GetItemUtilities()->DoesSectionPassFilter(Section)
```

<a id="sym-400067"></a>

## SItemSelector::FSectionViewModel::GetChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 625 · function

```
void SItemSelector::FSectionViewModel::GetChildrenInternal(TArray<TSharedRef<FItemSelectorItemViewModel>> & OutChildren) const
```

AST · строки 625–629

```
627 Вызывает OutChildren.Append(ChildCategoryViewModels)
628 Вызывает OutChildren.Append(ChildItemViewModels)
```

<a id="sym-400068"></a>

## SItemSelector::FSectionViewModel::GetChildCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 631 · function

```
TArray<TSharedRef<FItemSelectorItemCategoryViewModel>> & SItemSelector::FSectionViewModel::GetChildCategories()
```

Границы Ctags · строки 631–634

```
633 Возвращает ChildCategoryViewModels
```

<a id="sym-400069"></a>

## SItemSelector::FSectionViewModel::GetChildItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 636 · function

```
TArray<TSharedRef<FItemSelectorItemContainerViewModel>> & SItemSelector::FSectionViewModel::GetChildItems()
```

Границы Ctags · строки 636–639

```
638 Возвращает ChildItemViewModels
```

<a id="sym-400070"></a>

## SItemSelector::FRootViewModel::FRootViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 650 · function

```
SItemSelector::FRootViewModel::FRootViewModel(TSharedRef<IItemSelectorItemViewModelUtilities> InItemUtilities)
```

AST · строки 650–653

```
651 Инициализирует — : FItemSelectorItemViewModel(InItemUtilities, EItemSelectorItemViewModelType::Root)
652 Пустое тело функции.
```

<a id="sym-400071"></a>

## SItemSelector::FRootViewModel::GetItemViewModelsForItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 655 · function

```
void SItemSelector::FRootViewModel::GetItemViewModelsForItems(const TArray<ItemType> & InItems,TArray<TSharedRef<FItemSelectorItemViewModel>> & OutItemViewModelsForItems)
```

AST · строки 655–665

```
657 Перебор — for (const TSharedRef<FSectionViewModel>& ChildSectionViewModel : ChildSectionViewModels)
659   Вызывает ChildSectionViewModel->GetItemViewModelsForItems(InItems, OutItemViewModelsForItems)
661 Перебор — for (const TSharedRef<FItemSelectorItemCategoryViewModel>& ChildCategoryViewModel : ChildCategoryViewModels)
663   Вызывает ChildCategoryViewModel->GetItemViewModelsForItems(InItems, OutItemViewModelsForItems)
```

<a id="sym-400072"></a>

## SItemSelector::FRootViewModel::AddSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 667 · function

```
TSharedRef<FSectionViewModel> SItemSelector::FRootViewModel::AddSection(const SectionType & InSection)
```

AST · строки 667–672

```
669 Объявляет — TSharedRef<FSectionViewModel> SectionViewModel = MakeShared<FSectionViewModel>(this->GetItemUtilities(), InSection);
670 Вызывает ChildSectionViewModels.Add(SectionViewModel)
671 Возвращает SectionViewModel
```

<a id="sym-400073"></a>

## SItemSelector::FRootViewModel::AddCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 674 · function

```
TSharedRef<FItemSelectorItemCategoryViewModel> SItemSelector::FRootViewModel::AddCategory(const CategoryType & InCategory)
```

AST · строки 674–679

```
676 Объявляет — TSharedRef<FItemSelectorItemCategoryViewModel> CategoryViewModel = MakeShared<FItemSelectorItemCategoryViewModel>(this->GetItemUtilities(), InCategory);
677 Вызывает ChildCategoryViewModels.Add(CategoryViewModel)
678 Возвращает CategoryViewModel
```

<a id="sym-400074"></a>

## SItemSelector::FRootViewModel::FindSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 681 · function

```
TSharedPtr<FSectionViewModel> SItemSelector::FRootViewModel::FindSection(const SectionType & InSection)
```

AST · строки 681–691

```
683 Перебор — for (TSharedRef<FSectionViewModel> ChildCategoryViewModel : ChildSectionViewModels)
685   Если (this->GetItemUtilities()->CompareSectionsForEquality(ChildCategoryViewModel->GetSection(), InSection))
687     Возвращает ChildCategoryViewModel
690 Возвращает TSharedPtr<FSectionViewModel>()
```

<a id="sym-400075"></a>

## SItemSelector::FRootViewModel::FindCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 693 · function

```
TSharedPtr<FItemSelectorItemCategoryViewModel> SItemSelector::FRootViewModel::FindCategory(const CategoryType & InCategory)
```

AST · строки 693–703

```
695 Перебор — for (TSharedRef<FItemSelectorItemCategoryViewModel> ChildCategoryViewModel : ChildCategoryViewModels)
697   Если (this->GetItemUtilities()->CompareCategoriesForEquality(ChildCategoryViewModel->GetCategory(), InCategory))
699     Возвращает ChildCategoryViewModel
702 Возвращает TSharedPtr<FItemSelectorItemCategoryViewModel>()
```

<a id="sym-400076"></a>

## SItemSelector::FRootViewModel::FindOrAddCategoryDirect

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 705 · function

```
TSharedRef<FItemSelectorItemCategoryViewModel> SItemSelector::FRootViewModel::FindOrAddCategoryDirect(const CategoryType & InCategory)
```

AST · строки 705–715

```
707 Объявляет — TSharedPtr<FItemSelectorItemCategoryViewModel> Category = FindCategory(InCategory);
709 Если (!Category.IsValid())
711   Записывает в Category значение AddCategory(InCategory)
714 Возвращает Category.ToSharedRef()
```

<a id="sym-400077"></a>

## SItemSelector::FRootViewModel::FlattenChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 717 · function

```
void SItemSelector::FRootViewModel::FlattenChildren(TArray<TSharedRef<FItemSelectorItemContainerViewModel>> & FilteredFlattenedItems)
```

AST · строки 717–742

```
719 Перебор — for (TSharedRef<FSectionViewModel> const& Section : ChildSectionViewModels)
721   Если (Section->PassesFilter())
723     Вызывает Section->FlattenChildren(FilteredFlattenedItems)
727 Перебор — for (TSharedRef<FItemSelectorItemCategoryViewModel> const& Category : ChildCategoryViewModels)
729   Если (Category->PassesFilter())
731     Вызывает Category->FlattenChildren(FilteredFlattenedItems)
735 Перебор — for (TSharedRef<FItemSelectorItemContainerViewModel> const& Item : ChildItemViewModels)
737   Если (Item->PassesFilter())
739     Вызывает FilteredFlattenedItems.Add(Item)
```

<a id="sym-400078"></a>

## SItemSelector::FRootViewModel::SortChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 744 · function

```
void SItemSelector::FRootViewModel::SortChildren()
```

AST · строки 744–780

```
746 Объявляет — TSharedRef<IItemSelectorItemViewModelUtilities> Utilities = this->GetItemUtilities();
747 Если (ChildSectionViewModels.Num() > 0 && Utilities->GetOnCompareSectionsForSorting().IsBound())
749   Вызывает ChildSectionViewModels.Sort([Utilities](const TSharedRef<FSectionViewModel>& SectionViewModelA, const TSharedRef<FSectionViewModel>& SectionViewModelB) { return Utilities->GetOnCompareSectionsForSorting().Execute(SectionViewModelA->GetSection(), SectionViewModelB->GetSection()); })
755 Если (ChildCategoryViewModels.Num() > 0 && Utilities->GetOnCompareCategoriesForSorting().IsBound())
757   Вызывает ChildCategoryViewModels.Sort([Utilities](const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelA, const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelB) { return Utilities->GetOnCompareCategoriesForSorting().Execute(CategoryViewModelA->GetCategory(), CategoryViewModelB->GetCategory()); })
763 Если (ChildItemViewModels.Num() > 0 && Utilities->GetOnCompareItemsForSorting().IsBound())
765   Вызывает ChildItemViewModels.Sort([Utilities](const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelA, const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelB) { return Utilities->GetOnCompareItemsForSorting().Execute(ItemViewModelA->GetItem(), ItemViewModelB->GetItem()); })
771 Перебор — for (TSharedRef<FSectionViewModel> ChildSectionViewModel : ChildSectionViewModels)
773   Вызывает ChildSectionViewModel->SortChildren()
776 Перебор — for (TSharedRef<FItemSelectorItemCategoryViewModel> ChildCategoryViewModel : ChildCategoryViewModels)
778   Вызывает ChildCategoryViewModel->SortChildren()
```

<a id="sym-400079"></a>

## SItemSelector::FRootViewModel::SortChildren::__anon81fff77b0702

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 750 · function

```
SItemSelector::FRootViewModel::SortChildren::__anon81fff77b0702(const TSharedRef<FSectionViewModel>& SectionViewModelA, const TSharedRef<FSectionViewModel>& SectionViewModelB)
```

Лямбда AST · строки 750–752

```
749 Захват лямбды — [Utilities]
751 Возвращает Utilities->GetOnCompareSectionsForSorting().Execute(SectionViewModelA->GetSection(), SectionViewModelB->GetSection())
```

<a id="sym-400080"></a>

## SItemSelector::FRootViewModel::SortChildren::__anon81fff77b0802

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 758 · function

```
SItemSelector::FRootViewModel::SortChildren::__anon81fff77b0802(const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelA, const TSharedRef<FItemSelectorItemCategoryViewModel>& CategoryViewModelB)
```

Лямбда AST · строки 758–760

```
757 Захват лямбды — [Utilities]
759 Возвращает Utilities->GetOnCompareCategoriesForSorting().Execute(CategoryViewModelA->GetCategory(), CategoryViewModelB->GetCategory())
```

<a id="sym-400081"></a>

## SItemSelector::FRootViewModel::SortChildren::__anon81fff77b0902

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 766 · function

```
SItemSelector::FRootViewModel::SortChildren::__anon81fff77b0902(const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelA, const TSharedRef<FItemSelectorItemContainerViewModel>& ItemViewModelB)
```

Лямбда AST · строки 766–768

```
765 Захват лямбды — [Utilities]
767 Возвращает Utilities->GetOnCompareItemsForSorting().Execute(ItemViewModelA->GetItem(), ItemViewModelB->GetItem())
```

<a id="sym-400082"></a>

## SItemSelector::FRootViewModel::GetItemWeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 782 · function

```
int32 SItemSelector::FRootViewModel::GetItemWeight(const TArray<FString> & FilterTerms) const
```

AST · строки 782–785

```
784 Возвращает -1
```

<a id="sym-400083"></a>

## SItemSelector::FRootViewModel::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 787 · function

```
bool SItemSelector::FRootViewModel::PassesFilter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 787–790

```
789 Возвращает true
```

<a id="sym-400084"></a>

## SItemSelector::FRootViewModel::GetSections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 792 · function

```
const TArray<TSharedRef<FSectionViewModel>> & SItemSelector::FRootViewModel::GetSections() const
```

Границы Ctags · строки 792–795

```
794 Возвращает ChildSectionViewModels
```

<a id="sym-400085"></a>

## SItemSelector::FRootViewModel::AddItemToRootDirect

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 797 · function

```
void SItemSelector::FRootViewModel::AddItemToRootDirect(const ItemType & Item)
```

AST · строки 797–801

```
799 Объявляет — const ItemKeyType ItemKey = this->GetItemUtilities()->GetKeyForItem(Item);
800 Вызывает ChildItemViewModels.Add(MakeShared<FItemSelectorItemContainerViewModel>(this->GetItemUtilities(), Item, ItemKey))
```

<a id="sym-400086"></a>

## SItemSelector::FRootViewModel::AddCategoryToRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 803 · function

```
void SItemSelector::FRootViewModel::AddCategoryToRoot(const CategoryType & Category)
```

AST · строки 803–807

```
805 Объявляет — TSharedRef<FItemSelectorItemCategoryViewModel> NewCategoryViewModel = MakeShared<FItemSelectorItemCategoryViewModel>(this->GetItemUtilities(), Category);
806 Вызывает ChildCategoryViewModels.Add(NewCategoryViewModel)
```

<a id="sym-400087"></a>

## SItemSelector::FRootViewModel::ReparentSectionItemsToRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 809 · function

```
void SItemSelector::FRootViewModel::ReparentSectionItemsToRoot()
```

AST · строки 809–818

```
811 Перебор — for(auto& ChildSectionViewModel : ChildSectionViewModels)
813   Вызывает ChildCategoryViewModels.Append(ChildSectionViewModel->GetChildCategories())
814   Вызывает ChildItemViewModels.Append(ChildSectionViewModel->GetChildItems())
817 Вызывает ChildSectionViewModels.Empty()
```

<a id="sym-400088"></a>

## SItemSelector::FRootViewModel::GetChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 821 · function

```
void SItemSelector::FRootViewModel::GetChildrenInternal(TArray<TSharedRef<FItemSelectorItemViewModel>> & OutChildren) const
```

AST · строки 821–858

```
824 Объявляет — bool bAttachChildrenDirectly = false;
825 Если (this->GetItemUtilities()->ShouldHideSingleSection() && ChildSectionViewModels.Num() >= 1)
827   Объявляет — int32 PassingSectionsCount = 0;
828   Перебор — for(const TSharedRef<FSectionViewModel>& Section : ChildSectionViewModels)
830     Если (Section->PassesFilter())
832       Операция — PassingSectionsCount++
836   Записывает в bAttachChildrenDirectly значение ChildSectionViewModels.Num() == 1 || PassingSectionsCount == 1
840 Если (!bAttachChildrenDirectly)
842   Вызывает OutChildren.Append(ChildSectionViewModels)
844 Иначе
848   Перебор — for(const TSharedRef<FSectionViewModel>& Section : ChildSectionViewModels)
850     Если (Section->PassesFilter())
852       Вызывает Section->GetChildrenInternal(OutChildren)
856 Вызывает OutChildren.Append(ChildCategoryViewModels)
857 Вызывает OutChildren.Append(ChildItemViewModels)
```

<a id="sym-400089"></a>

## SItemSelector::FItemSelectorViewModel::FItemSelectorViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 868 · function

```
SItemSelector::FItemSelectorViewModel::FItemSelectorViewModel(TArray<ItemType> InItems,TArray<TArray<CategoryType>> InDefaultCategoryPaths,FOnGetCategoriesForItem InOnGetCategoriesForItem,FOnGetSectionsForItem InOnGetSectionsForItem,FOnCompareSectionsForEquality InOnCompareSectionsForEquality,FOnCompareSectionsForSorting InOnCompareSectionsForSorting,FOnCompareCategoriesForEquality InOnCompareCategoriesForEquality,FOnCompareCategoriesForSorting InOnCompareCategoriesForSorting,FOnCompareItemsForEquality InOnCompareItemsForEquality,FOnCompareItemsForSorting InOnCompareItemsForSorting,FOnDoesItemMatchFilterText InOnDoesItemMatchFilterText,FOnGetItemWeight InOnGetItemWeight,FOnDoesItemPassCustomFilter InOnDoesItemPassCustomFilter,FOnDoesSectionPassCustomFilter InOnDoesSectionPassCustomFilter,FOnGetSectionData InOnGetSectionData,TAttribute<bool> InHideSingleSection,bool bInPreseveExpansionOnRefresh,bool bInPreserveSelectionOnRefresh,FOnGetKeyForItem & InOnGetKeyForItem,FOnGetKeyForCategory & InOnGetKeyForCategory,FOnGetKeyForSection & InOnGetKeyForSection,FOnSuggestionUpdated InOnSuggestionUpdated)
```

AST · строки 868–903

```
880 Инициализирует — : Items(InItems) , DefaultCategoryPaths(InDefaultCategoryPaths) , OnGetCategoriesForItem(InOnGetCategoriesForItem) , OnGetSectionsForItem(InOnGetSectionsForItem) , OnCompareSectionsForEquality(InOnCompareSectionsForEquality) , OnCompareSectionsForSorting(InOnCompareSectionsForSorting) , OnCompareCategoriesForEquality(InOnCompareCategoriesForEquality) , OnCompareCategoriesForSorting(InOnCompareCategoriesForSorting) , OnCompareItemsForEquality(InOnCompareItemsForEquality) , OnCompareItemsForSorting(InOnCompareItemsForSorting) , OnDoesItemMatchFilterText(InOnDoesItemMatchFilterText) , OnGetItemWeight(InOnGetItemWeight) , OnDoesItemPassCustomFilter(InOnDoesItemPassCustomFilter) , OnDoesSectionPassCustomFilter(InOnDoesSectionPassCustomFilter) , OnGetSectionData(InOnGetSectionData) , HideSingleSection(InHideSingleSection) , bPreserveExpansionOnRefresh(bInPreseveExpansionOnRefresh) , bPreserveSelectionOnRefresh(bInPreserveSelectionOnRefresh) , OnGetKeyForItem(InOnGetKeyForItem) , OnGetKeyForCategory(InOnGetKeyForCategory) , OnGetKeyForSection(InOnGetKeyForSection) , OnSuggestionUpdated(InOnSuggestionUpdated)
902 Пустое тело функции.
```

<a id="sym-400090"></a>

## SItemSelector::FItemSelectorViewModel::UpdateSuggestedItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 905 · function

```
void SItemSelector::FItemSelectorViewModel::UpdateSuggestedItem()
```

AST · строки 905–930

```
907 Записывает в CurrentMaxWeight значение INDEX_NONE
908 Записывает в CurrentSuggestionIndex значение INDEX_NONE
910 Вызывает FilteredFlattenedItems.Empty()
911 Вызывает RootViewModel->FlattenChildren(FilteredFlattenedItems)
913 Объявляет — TArray<FString> FilterTerms;
914 Вызывает GetFilterText().ToString().ParseIntoArray(FilterTerms, TEXT(" "), true)
916 Если (FilterTerms.Num() > 0)
918   Цикл — for(int32 ItemIndex = 0; ItemIndex < FilteredFlattenedItems.Num(); ItemIndex++)
920     Объявляет — int32 Weight = FilteredFlattenedItems[ItemIndex]->GetItemWeight(FilterTerms);
921     Если (GetCurrentMaxWeight() < Weight)
923       Вызывает UpdateCurrentMaxWeight(Weight)
924       Вызывает UpdateCurrentSuggestionIndex(ItemIndex)
929 Вызывает OnSuggestionUpdated.ExecuteIfBound(CurrentSuggestionIndex)
```

<a id="sym-400091"></a>

## SItemSelector::FItemSelectorViewModel::GetRootItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 932 · function

```
const TArray<TSharedRef<FItemSelectorItemViewModel>> * SItemSelector::FItemSelectorViewModel::GetRootItems()
```

AST · строки 932–954

```
934 Если (RootViewModel.IsValid() == false)
936   Записывает в RootViewModel значение MakeShared<FRootViewModel>(this->AsShared())
939   Перебор — for (const TArray<CategoryType>& DefaultCategoryPath : DefaultCategoryPaths)
941     Вызывает FindOrAddNestedCategoryInRoot(DefaultCategoryPath)
944   Перебор — for (const ItemType& Item : Items)
946     Вызывает AddItemRecursive(Item)
949   Вызывает RootViewModel->SortChildren()
950   Вызывает RootViewModel->GetChildren(RootTreeCategories)
953 Возвращает &RootTreeCategories
```

<a id="sym-400092"></a>

## SItemSelector::FItemSelectorViewModel::GetChildrenRecursive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 956 · function

```
void SItemSelector::FItemSelectorViewModel::GetChildrenRecursive(TArray<TSharedRef<FItemSelectorItemViewModel>> & OutChildren)
```

AST · строки 956–967

```
958 Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> ItemsToProcess;
959 Вызывает ItemsToProcess.Append(*GetRootItems())
960 Цикл с условием — while (ItemsToProcess.Num() > 0)
962   Объявляет — TSharedRef<FItemSelectorItemViewModel> ItemToProcess = ItemsToProcess[0];
963   Вызывает OutChildren.Add(ItemToProcess)
964   Вызывает ItemsToProcess.RemoveAtSwap(0)
965   Вызывает ItemToProcess->GetChildren(ItemsToProcess)
```

<a id="sym-400093"></a>

## SItemSelector::FItemSelectorViewModel::GetItemViewModelsForItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 969 · function

```
void SItemSelector::FItemSelectorViewModel::GetItemViewModelsForItems(const TArray<ItemType> & InItems,TArray<TSharedRef<FItemSelectorItemViewModel>> & OutItemViewModelsForItems)
```

Передаёт управление RootViewModel->GetItemViewModelsForItems с аргументами InItems, OutItemViewModelsForItems. Сам вызов записан как отдельная инструкция.

AST · строки 969–972

```
971 Вызывает RootViewModel->GetItemViewModelsForItems(InItems, OutItemViewModelsForItems)
```

<a id="sym-400094"></a>

## SItemSelector::FItemSelectorViewModel::FindOrAddSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 974 · function

```
TSharedRef<FSectionViewModel> SItemSelector::FItemSelectorViewModel::FindOrAddSection(const SectionType & Section)
```

AST · строки 974–984

```
976 Объявляет — TSharedPtr<FSectionViewModel> SectionViewModel = RootViewModel->FindSection(Section);
978 Если (!SectionViewModel.IsValid())
980   Записывает в SectionViewModel значение RootViewModel->AddSection(Section)
983 Возвращает SectionViewModel.ToSharedRef()
```

<a id="sym-400095"></a>

## SItemSelector::FItemSelectorViewModel::FindOrAddNestedCategoryInRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 986 · function

```
TSharedPtr<FItemSelectorItemCategoryViewModel> SItemSelector::FItemSelectorViewModel::FindOrAddNestedCategoryInRoot(const TArray<CategoryType> & CategoryPath)
```

AST · строки 986–1009

```
988 Объявляет — TSharedPtr<FItemSelectorItemCategoryViewModel> NewCategoryModel = nullptr;
990 Если (CategoryPath.Num() > 0)
992   Записывает в NewCategoryModel значение RootViewModel->FindOrAddCategoryDirect(CategoryPath[0])
995 Цикл — for (int32 CategoryIndex = 1; CategoryIndex < CategoryPath.Num(); CategoryIndex++)
997   Объявляет — TSharedPtr<FItemSelectorItemCategoryViewModel> ExistingCategoryViewModel = NewCategoryModel->FindCategory(CategoryPath[CategoryIndex]);
998   Если (ExistingCategoryViewModel.IsValid())
1000     Записывает в NewCategoryModel значение ExistingCategoryViewModel
1002   Иначе
1004     Объявляет — TSharedRef<FItemSelectorItemCategoryViewModel> NewItemCategoryViewModel = NewCategoryModel->AddCategory(CategoryPath[CategoryIndex]);
1005     Записывает в NewCategoryModel значение NewItemCategoryViewModel
1008 Возвращает NewCategoryModel
```

<a id="sym-400096"></a>

## SItemSelector::FItemSelectorViewModel::FindOrAddNestedCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1011 · function

```
TSharedPtr<FItemSelectorItemCategoryViewModel> SItemSelector::FItemSelectorViewModel::FindOrAddNestedCategory(TSharedRef<FSectionViewModel> & SectionViewModel,const TArray<CategoryType> & CategoryPath)
```

AST · строки 1011–1035

```
1013 Объявляет — TSharedPtr<FItemSelectorItemCategoryViewModel> NewCategoryModel = nullptr;
1015 Если (CategoryPath.Num() > 0)
1017   Записывает в NewCategoryModel значение SectionViewModel->FindOrAddCategoryDirect(CategoryPath[0])
1021 Цикл — for (int32 CategoryIndex = 1; CategoryIndex < CategoryPath.Num(); CategoryIndex++)
1023   Объявляет — TSharedPtr<FItemSelectorItemCategoryViewModel> ExistingCategoryViewModel = NewCategoryModel->FindCategory(CategoryPath[CategoryIndex]);
1024   Если (ExistingCategoryViewModel.IsValid())
1026     Записывает в NewCategoryModel значение ExistingCategoryViewModel
1028   Иначе
1030     Объявляет — TSharedRef<FItemSelectorItemCategoryViewModel> NewItemCategoryViewModel = NewCategoryModel->AddCategory(CategoryPath[CategoryIndex]);
1031     Записывает в NewCategoryModel значение NewItemCategoryViewModel
1034 Возвращает NewCategoryModel
```

<a id="sym-400097"></a>

## SItemSelector::FItemSelectorViewModel::AddItemToRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1037 · function

```
void SItemSelector::FItemSelectorViewModel::AddItemToRoot(const ItemType & Item,const TSharedRef<TArray<CategoryType>> Categories)
```

AST · строки 1037–1049

```
1039 Объявляет — TSharedPtr<FItemSelectorItemCategoryViewModel> CategoryViewModel = FindOrAddNestedCategoryInRoot(Categories.Get());
1041 Если (CategoryViewModel.IsValid())
1043   Вызывает CategoryViewModel->AddItemDirect(Item)
1045 Иначе
1047   Вызывает RootViewModel->AddItemToRootDirect(Item)
```

<a id="sym-400098"></a>

## SItemSelector::FItemSelectorViewModel::AddCategoryToRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1051 · function

```
void SItemSelector::FItemSelectorViewModel::AddCategoryToRoot(const CategoryType & Category)
```

Передаёт управление RootViewModel->AddCategoryToRoot с аргументами Category. Сам вызов записан как отдельная инструкция.

AST · строки 1051–1054

```
1053 Вызывает RootViewModel->AddCategoryToRoot(Category)
```

<a id="sym-400099"></a>

## SItemSelector::FItemSelectorViewModel::AddItemRecursive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1056 · function

```
void SItemSelector::FItemSelectorViewModel::AddItemRecursive(const ItemType & Item)
```

AST · строки 1056–1112

```
1058 Объявляет — TSharedRef<TArray<CategoryType>> ItemCategories = MakeShared<TArray<CategoryType>>();
1059 Объявляет — TSharedRef<TArray<SectionType>> Sections = MakeShared<TArray<SectionType>>();
1061 Если (OnGetCategoriesForItem.IsBound())
1063   Вызывает ItemCategories->Append(OnGetCategoriesForItem.Execute(Item))
1066 Если (OnGetSectionsForItem.IsBound())
1068   Вызывает Sections->Append(OnGetSectionsForItem.Execute(Item))
1070   Перебор — for(const SectionType& Section : Sections.Get())
1072     Объявляет — FSectionData SectionData;
1075     Если (OnGetSectionData.IsBound())
1077       Записывает в SectionData значение OnGetSectionData.Execute(Section)
1080     Объявляет — TSharedRef<FSectionViewModel> SectionViewModel = FindOrAddSection(Section);
1083     Если (SectionData.Type == FSectionData::ESectionType::Tree)
1085       Объявляет — TSharedPtr<FItemSelectorItemCategoryViewModel> ItemCategory = nullptr;
1086       Если (ItemCategories->Num() > 0)
1088         Записывает в ItemCategory значение FindOrAddNestedCategory(SectionViewModel, ItemCategories.Get())
1091       Если (!ItemCategory.IsValid())
1093         Вызывает SectionViewModel->AddItemDirect(Item)
1095       Иначе
1097         Вызывает ItemCategory->AddItemDirect(Item)
1101     Иначе
1103       Вызывает SectionViewModel->AddItemDirect(Item)
1108 Иначе
1110   Вызывает AddItemToRoot(Item, ItemCategories)
```

<a id="sym-400100"></a>

## SItemSelector::FItemSelectorViewModel::GetFilterText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1114 · function

```
const FText & SItemSelector::FItemSelectorViewModel::GetFilterText() const
```

Границы Ctags · строки 1114–1117

```
1116 Возвращает FilterText
```

<a id="sym-400101"></a>

## SItemSelector::FItemSelectorViewModel::SetFilterText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1119 · function

```
void SItemSelector::FItemSelectorViewModel::SetFilterText(FText InFilterText,const TSharedPtr<STreeView<TSharedRef<FItemSelectorItemViewModel>>> & ItemTreeRef)
```

AST · строки 1119–1125

```
1121 Записывает в FilterText значение InFilterText
1122 Вызывает RootTreeCategories.Empty()
1123 Вызывает RootViewModel->GetChildren(RootTreeCategories)
1124 Вызывает UpdateSuggestedItem()
```

<a id="sym-400102"></a>

## SItemSelector::FItemSelectorViewModel::IsFiltering

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1127 · function

```
bool SItemSelector::FItemSelectorViewModel::IsFiltering() const
```

AST · строки 1127–1135

```
1129 Если (OnDoesItemPassCustomFilter.IsBound())
1131   Возвращает true
1134 Возвращает IsSearching()
```

<a id="sym-400103"></a>

## SItemSelector::FItemSelectorViewModel::IsSearching

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1137 · function

```
bool SItemSelector::FItemSelectorViewModel::IsSearching() const
```

AST · строки 1137–1140

```
1139 Возвращает FilterText.IsEmptyOrWhitespace() == false
```

<a id="sym-400104"></a>

## SItemSelector::FItemSelectorViewModel::GetItemWeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1142 · function

```
int32 SItemSelector::FItemSelectorViewModel::GetItemWeight(const ItemType & InItem,const TArray<FString> & FilterTerms) const
```

AST · строки 1142–1150

```
1144 Если (OnGetItemWeight.IsBound())
1146   Возвращает OnGetItemWeight.Execute(InItem, FilterTerms)
1149 Возвращает 0
```

<a id="sym-400105"></a>

## SItemSelector::FItemSelectorViewModel::DoesItemPassFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1152 · function

```
bool SItemSelector::FItemSelectorViewModel::DoesItemPassFilter(const ItemType & InItem) const
```

AST · строки 1152–1167

```
1154 Объявляет — bool bPassesFilter = true;
1156 Если (OnDoesItemPassCustomFilter.IsBound())
1158   Обновляет bPassesFilter операцией &= с OnDoesItemPassCustomFilter.Execute(InItem)
1161 Если ((FilterText.IsEmpty() == false) && OnDoesItemMatchFilterText.IsBound())
1163   Обновляет bPassesFilter операцией &= с OnDoesItemMatchFilterText.Execute(FilterText, InItem)
1166 Возвращает bPassesFilter
```

<a id="sym-400106"></a>

## SItemSelector::FItemSelectorViewModel::DoesSectionPassFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1169 · function

```
bool SItemSelector::FItemSelectorViewModel::DoesSectionPassFilter(const SectionType & InSection) const
```

AST · строки 1169–1202

```
1171 Объявляет — bool bPassesFilter = true;
1173 Если (OnDoesSectionPassCustomFilter.IsBound())
1175   Обновляет bPassesFilter операцией &= с OnDoesSectionPassCustomFilter.Execute(InSection)
1178 Объявляет — FSectionData Data;
1179 Если (OnGetSectionData.IsBound())
1181   Записывает в Data значение OnGetSectionData.Execute(InSection)
1185 Если (Data.bHideSectionIfEmpty && bPassesFilter == true)
1187   Объявляет — const TArray<TSharedRef<FSectionViewModel>>& SectionViewModels = GetSections();
1188   Перебор — for(const TSharedRef<FSectionViewModel>& SectionViewModel : SectionViewModels)
1190     Если (CompareSectionsForEquality(SectionViewModel->GetSection(), InSection))
1192       Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> Children;
1194       Вызывает SectionViewModel->GetChildren(Children)
1196       Обновляет bPassesFilter операцией &= с Children.Num() > 0
1201 Возвращает bPassesFilter
```

<a id="sym-400107"></a>

## SItemSelector::FItemSelectorViewModel::CompareSectionsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1204 · function

```
bool SItemSelector::FItemSelectorViewModel::CompareSectionsForEquality(const SectionType & SectionA,const SectionType & SectionB) const
```

Возвращает результат OnCompareSectionsForEquality.Execute с аргументами SectionA, SectionB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1204–1207

```
1206 Возвращает OnCompareSectionsForEquality.Execute(SectionA, SectionB)
```

<a id="sym-400108"></a>

## SItemSelector::FItemSelectorViewModel::GetOnCompareSectionsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1209 · function

```
const FOnCompareSectionsForSorting & SItemSelector::FItemSelectorViewModel::GetOnCompareSectionsForSorting() const
```

Границы Ctags · строки 1209–1212

```
1211 Возвращает OnCompareSectionsForSorting
```

<a id="sym-400109"></a>

## SItemSelector::FItemSelectorViewModel::CompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1214 · function

```
bool SItemSelector::FItemSelectorViewModel::CompareCategoriesForEquality(const CategoryType & CategoryA,const CategoryType & CategoryB) const
```

Возвращает результат OnCompareCategoriesForEquality.Execute с аргументами CategoryA, CategoryB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1214–1217

```
1216 Возвращает OnCompareCategoriesForEquality.Execute(CategoryA, CategoryB)
```

<a id="sym-400110"></a>

## SItemSelector::FItemSelectorViewModel::GetOnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1219 · function

```
const FOnCompareCategoriesForSorting & SItemSelector::FItemSelectorViewModel::GetOnCompareCategoriesForSorting() const
```

Границы Ctags · строки 1219–1222

```
1221 Возвращает OnCompareCategoriesForSorting
```

<a id="sym-400111"></a>

## SItemSelector::FItemSelectorViewModel::CompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1224 · function

```
bool SItemSelector::FItemSelectorViewModel::CompareItemsForEquality(const ItemType & ItemA,const ItemType & ItemB) const
```

Возвращает результат OnCompareItemsForEquality.Execute с аргументами ItemA, ItemB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1224–1227

```
1226 Возвращает OnCompareItemsForEquality.Execute(ItemA, ItemB)
```

<a id="sym-400112"></a>

## SItemSelector::FItemSelectorViewModel::GetOnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1229 · function

```
const FOnCompareItemsForSorting & SItemSelector::FItemSelectorViewModel::GetOnCompareItemsForSorting() const
```

Границы Ctags · строки 1229–1232

```
1231 Возвращает OnCompareItemsForSorting
```

<a id="sym-400113"></a>

## SItemSelector::FItemSelectorViewModel::GetKeyForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1234 · function

```
const ItemKeyType SItemSelector::FItemSelectorViewModel::GetKeyForItem(const ItemType & InItem) const
```

AST · строки 1234–1237

```
1236 Возвращает OnGetKeyForItem.IsBound() ? OnGetKeyForItem.Execute(InItem) : ItemKeyType()
```

<a id="sym-400114"></a>

## SItemSelector::FItemSelectorViewModel::ShouldHideSingleSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1239 · function

```
bool SItemSelector::FItemSelectorViewModel::ShouldHideSingleSection() const
```

Возвращает результат HideSingleSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1239–1242

```
1241 Возвращает HideSingleSection.Get()
```

<a id="sym-400115"></a>

## SItemSelector::FItemSelectorViewModel::CanCompareItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1244 · function

```
bool SItemSelector::FItemSelectorViewModel::CanCompareItems() const
```

Возвращает результат OnCompareItemsForSorting.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1244–1247

```
1246 Возвращает OnCompareItemsForSorting.IsBound()
```

<a id="sym-400116"></a>

## SItemSelector::FItemSelectorViewModel::CompareItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1249 · function

```
int32 SItemSelector::FItemSelectorViewModel::CompareItems(const ItemType & ItemA,const ItemType & ItemB)
```

Возвращает результат OnCompareItemsForSorting.Execute с аргументами ItemA, ItemB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1249–1252

```
1251 Возвращает OnCompareItemsForSorting.Execute(ItemA, ItemB)
```

<a id="sym-400117"></a>

## SItemSelector::FItemSelectorViewModel::GetFlattenedItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1254 · function

```
const TArray<TSharedRef<FItemSelectorItemContainerViewModel>> & SItemSelector::FItemSelectorViewModel::GetFlattenedItems() const
```

Границы Ctags · строки 1254–1257

```
1256 Возвращает FilteredFlattenedItems
```

<a id="sym-400118"></a>

## SItemSelector::FItemSelectorViewModel::GetCurrentSuggestionIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1259 · function

```
int32 SItemSelector::FItemSelectorViewModel::GetCurrentSuggestionIndex() const
```

AST · строки 1259–1262

```
1261 Возвращает CurrentSuggestionIndex
```

<a id="sym-400119"></a>

## SItemSelector::FItemSelectorViewModel::GetCurrentMaxWeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1264 · function

```
int32 SItemSelector::FItemSelectorViewModel::GetCurrentMaxWeight() const
```

AST · строки 1264–1267

```
1266 Возвращает CurrentMaxWeight
```

<a id="sym-400120"></a>

## SItemSelector::FItemSelectorViewModel::UpdateCurrentSuggestionIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1269 · function

```
void SItemSelector::FItemSelectorViewModel::UpdateCurrentSuggestionIndex(const int32 & Index)
```

Выполняет присваивание CurrentSuggestionIndex из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1269–1272

```
1271 Записывает в CurrentSuggestionIndex значение Index
```

<a id="sym-400121"></a>

## SItemSelector::FItemSelectorViewModel::UpdateCurrentMaxWeight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1274 · function

```
void SItemSelector::FItemSelectorViewModel::UpdateCurrentMaxWeight(int32 InCurrentWeight)
```

Выполняет присваивание CurrentMaxWeight из InCurrentWeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1274–1277

```
1276 Записывает в CurrentMaxWeight значение InCurrentWeight
```

<a id="sym-400122"></a>

## SItemSelector::FItemSelectorViewModel::GetSections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1279 · function

```
const TArray<TSharedRef<FSectionViewModel>> & SItemSelector::FItemSelectorViewModel::GetSections() const
```

Возвращает результат RootViewModel->GetSections без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1279–1282

```
1281 Возвращает RootViewModel->GetSections()
```

<a id="sym-400123"></a>

## SItemSelector::FItemSelectorViewModel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1284 · function

```
void SItemSelector::FItemSelectorViewModel::Refresh(const TArray<ItemType> & InItems,const TArray<TArray<CategoryType>> & InDefaultCategoryPaths)
```

AST · строки 1284–1304

```
1286 Если (RootViewModel.IsValid())
1288   Вызывает RootViewModel.Reset()
1289   Вызывает RootTreeCategories.Empty()
1290   Вызывает FilteredFlattenedItems.Empty()
1291   Записывает в CurrentSuggestionIndex значение INDEX_NONE
1292   Записывает в CurrentMaxWeight значение INDEX_NONE
1295 Записывает в Items значение InItems
1296 Записывает в DefaultCategoryPaths значение InDefaultCategoryPaths
1297 Вызывает GetRootItems()
1300 Если (bPreserveSelectionOnRefresh == false)
1302   Вызывает UpdateSuggestedItem()
```

<a id="sym-400124"></a>

## SItemSelector::FItemSelectorViewModel::NumFlattenedItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1306 · function

```
int32 SItemSelector::FItemSelectorViewModel::NumFlattenedItems()
```

Возвращает результат FilteredFlattenedItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1306–1309

```
1308 Возвращает FilteredFlattenedItems.Num()
```

<a id="sym-400125"></a>

## SItemSelector::FItemSelectorViewModel::GetRootViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1311 · function

```
TSharedPtr<FRootViewModel> SItemSelector::FItemSelectorViewModel::GetRootViewModel()
```

AST · строки 1311–1311

```
1311 Возвращает RootViewModel
```

<a id="sym-400126"></a>

## SItemSelector::SItemSelectorItemTableRow::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1352 · function

```
SItemSelector::SItemSelectorItemTableRow::SLATE_BEGIN_ARGS(SItemSelectorItemTableRow)
```

AST · строки 1352–1355

```
1353 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) , _ShowSelection(true)
1355 Пустое тело функции.
```

<a id="sym-400127"></a>

## SItemSelector::SItemSelectorItemTableRow::SLATE_DEFAULT_SLOT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1356 · prototype

```
SItemSelector::SItemSelectorItemTableRow::SLATE_DEFAULT_SLOT(typename SItemSelectorItemTableRow::FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-400128"></a>

## SItemSelector::SItemSelectorItemTableRow::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1365 · function

```
void SItemSelector::SItemSelectorItemTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTree)
```

AST · строки 1365–1378

```
1367 Записывает в ItemViewModelWeak значение InArgs._ItemViewModel
1369 Объявляет — typename SItemSelectorTableRow::FArguments Arguments;
1370 Записывает в Arguments значение Arguments[InArgs._Content.Widget]
1371 Записывает в Arguments._Style значение InArgs._Style
1372 Записывает в Arguments._ShowSelection значение InArgs._ShowSelection
1373 Записывает в Arguments._Padding значение InArgs._Padding
1374 Записывает в Arguments._OnDragDetected значение InArgs._OnDragDetected
1376 Записывает в OnItemRowHoverEventDelegate значение InArgs._OnItemRowHoverEventDelegate
1377 Вызывает SItemSelectorTableRow::Construct(Arguments, OwnerTree)
```

<a id="sym-400129"></a>

## SItemSelector::SItemSelectorItemTableRow::OnMouseEnter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1380 · function

```
void SItemSelector::SItemSelectorItemTableRow::OnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & PointerEvent)
```

AST · строки 1380–1385

```
1382 Вызывает SItemSelectorTableRow::OnMouseEnter(InGeometry, PointerEvent)
1384 Вызывает OnItemRowHoverEventDelegate.ExecuteIfBound(ItemViewModelWeak.Pin()->GetItem(), true)
```

<a id="sym-400130"></a>

## SItemSelector::SItemSelectorItemTableRow::OnMouseLeave

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1387 · function

```
void SItemSelector::SItemSelectorItemTableRow::OnMouseLeave(const FPointerEvent & PointerEvent)
```

AST · строки 1387–1392

```
1389 Вызывает SItemSelectorTableRow::OnMouseLeave(PointerEvent)
1391 Вызывает OnItemRowHoverEventDelegate.ExecuteIfBound(ItemViewModelWeak.Pin()->GetItem(), false)
```

<a id="sym-400131"></a>

## SItemSelector::SItemSelectorItemCategoryTableRow::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1401 · function

```
SItemSelector::SItemSelectorItemCategoryTableRow::SLATE_BEGIN_ARGS(SItemSelectorItemCategoryTableRow)
```

AST · строки 1401–1405

```
1402 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) , _ShowSelection(true) , _BorderBackgroundColor(FLinearColor::White)
1405 Пустое тело функции.
```

<a id="sym-400132"></a>

## SItemSelector::SItemSelectorItemCategoryTableRow::SLATE_DEFAULT_SLOT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1406 · prototype

```
SItemSelector::SItemSelectorItemCategoryTableRow::SLATE_DEFAULT_SLOT(typename SItemSelectorItemCategoryTableRow::FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-400133"></a>

## SItemSelector::SItemSelectorItemCategoryTableRow::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1417 · function

```
void SItemSelector::SItemSelectorItemCategoryTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTree)
```

AST · строки 1417–1457

```
1419 Записывает в CategoryViewModel значение InArgs._CategoryViewModel
1420 Записывает в OnGetCategoryBackgroundImage значение InArgs._OnGetCategoryBackgroundImage
1422 Объявляет — typename SItemSelectorTableRow::FArguments Arguments;
1423 Записывает в Arguments значение Arguments[InArgs._Content.Widget]
1424 Записывает в Arguments._Style значение InArgs._Style
1425 Записывает в Arguments._ShowSelection значение InArgs._ShowSelection
1426 Записывает в Arguments._Padding значение InArgs._Padding
1427 Вызывает SItemSelectorTableRow::Construct(Arguments, OwnerTree)
1430 Если (OnGetCategoryBackgroundImage.IsBound())
1432   Операция — SItemSelectorTableRow::ChildSlot .Padding(InArgs._ChildSlotPadding) [ SAssignNew(ContentBorder, SBorder) .BorderImage(this, &SItemSelectorItemCategoryTableRow::GetBackgroundImage) .Padding(InArgs._BorderBackgroundPadding) .BorderBackgroundColor(InArgs._BorderBackgroundColor) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 2.0f, 2.0f) .AutoWidth() [ // Overwriting the ChildSlot of the STableRow removes the existing SExpanderArrow, so construct a new one. SNew(SExpanderArrow, SItemSelectorItemCategoryTableRow::SharedThis(this)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ InArgs._Content.Widget ] ] ]
```

<a id="sym-400134"></a>

## SItemSelector::SItemSelectorItemCategoryTableRow::GetBackgroundImage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1459 · function

```
const FSlateBrush * SItemSelector::SItemSelectorItemCategoryTableRow::GetBackgroundImage() const
```

AST · строки 1459–1466

```
1461 Если (OnGetCategoryBackgroundImage.IsBound())
1463   Возвращает OnGetCategoryBackgroundImage.Execute(SItemSelectorTableRow::IsHovered(), SItemSelectorTableRow::IsItemExpanded())
1465 Возвращает nullptr
```

<a id="sym-400135"></a>

## SItemSelector::SItemSelectorItemSectionTableRow::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1476 · function

```
SItemSelector::SItemSelectorItemSectionTableRow::SLATE_BEGIN_ARGS(SItemSelectorItemSectionTableRow)
```

AST · строки 1476–1479

```
1477 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) , _ShowSelection(false)
1479 Пустое тело функции.
```

<a id="sym-400136"></a>

## SItemSelector::SItemSelectorItemSectionTableRow::SLATE_DEFAULT_SLOT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1480 · function

```
SItemSelector::SItemSelectorItemSectionTableRow::SLATE_DEFAULT_SLOT(typename SItemSelectorItemSectionTableRow::FArguments,Content)
```

Границы Ctags · строки 1480–1501

```
1491 Записывает в SectionViewModelWeak значение InArgs._SectionViewModel
1493 Объявляет — typename SItemSelectorTableRow::FArguments Arguments;
1494 Записывает в Arguments значение Arguments[InArgs._Content.Widget]
1495 Записывает в Arguments._Style значение InArgs._Style
1496 Записывает в Arguments._ShowSelection значение InArgs._ShowSelection
1497 Записывает в Arguments._Padding значение InArgs._Padding
1498 Записывает в Arguments._OnDragDetected значение InArgs._OnDragDetected
1500 Вызывает SItemSelectorTableRow::Construct(Arguments, OwnerTree)
```

<a id="sym-400137"></a>

## SItemSelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1506 · function

```
void SItemSelector::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 1506–1654

```
1508 Записывает в Items значение InArgs._Items
1509 Объявляет — TArray<TArray<CategoryType>> DefaultCategoryPathsFromDefaultCategories;
1510 Перебор — for (const CategoryType& DefaultCategory : InArgs._DefaultCategories)
1512   Вызывает DefaultCategoryPaths.AddDefaulted()
1513   Вызывает DefaultCategoryPaths.Last().Add(DefaultCategory)
1515 Вызывает DefaultCategoryPaths.Append(InArgs._DefaultCategoryPaths)
1516 Записывает в ClickActivateMode значение InArgs._ClickActivateMode
1517 Записывает в bPreserveExpansionOnRefresh значение InArgs._PreserveExpansionOnRefresh
1518 Записывает в bPreserveSelectionOnRefresh значение InArgs._PreserveSelectionOnRefresh
1519 Записывает в SectionRowStyle значение InArgs._SectionRowStyle
1520 Записывает в CategoryRowStyle значение InArgs._CategoryRowStyle
1521 Записывает в ItemRowStyle значение InArgs._ItemRowStyle
1522 Записывает в OnGetCategoryBackgroundImage значение InArgs._OnGetCategoryBackgroundImage
1523 Записывает в CategoryBorderBackgroundColor значение InArgs._CategoryBorderBackgroundColor
1524 Записывает в CategoryChildSlotPadding значение InArgs._CategoryChildSlotPadding
1525 Записывает в CategoryBorderBackgroundPadding значение InArgs._CategoryBorderBackgroundPadding
1526 Записывает в OnGetCategoriesForItem значение InArgs._OnGetCategoriesForItem
1527 Записывает в OnGetSectionsForItem значение InArgs._OnGetSectionsForItem
1528 Записывает в OnCompareSectionsForEquality значение InArgs._OnCompareSectionsForEquality
1529 Записывает в OnCompareSectionsForSorting значение InArgs._OnCompareSectionsForSorting
1530 Записывает в OnCompareCategoriesForEquality значение InArgs._OnCompareCategoriesForEquality
1531 Записывает в OnCompareCategoriesForSorting значение InArgs._OnCompareCategoriesForSorting
1532 Записывает в OnCompareItemsForEquality значение InArgs._OnCompareItemsForEquality
1533 Записывает в OnCompareItemsForSorting значение InArgs._OnCompareItemsForSorting
1534 Записывает в OnDoesItemMatchFilterText значение InArgs._OnDoesItemMatchFilterText
1535 Записывает в OnGetItemWeight значение InArgs._OnGetItemWeight
1536 Записывает в OnGenerateWidgetForSection значение InArgs._OnGenerateWidgetForSection
1537 Записывает в OnGenerateWidgetForCategory значение InArgs._OnGenerateWidgetForCategory
1538 Записывает в OnGenerateWidgetForItem значение InArgs._OnGenerateWidgetForItem
1539 Записывает в OnItemActivated значение InArgs._OnItemActivated
1540 Записывает в OnCategoryActivated значение InArgs._OnCategoryActivated
1541 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
1542 Записывает в OnCategoryExpansionChanged значение InArgs._OnCategoryExpansionChanged
1543 Записывает в OnDoesItemPassCustomFilter значение InArgs._OnDoesItemPassCustomFilter
1544 Записывает в OnDoesSectionPassCustomFilter значение InArgs._OnDoesSectionPassCustomFilter
1545 Записывает в OnGetSectionData значение InArgs._OnGetSectionData
1546 Записывает в HideSingleSection значение InArgs._HideSingleSection
1547 Записывает в OnItemSelected значение InArgs._OnItemSelected
1548 Записывает в OnItemsDragged значение InArgs._OnItemsDragged
1549 Записывает в OnGetKeyForItem значение InArgs._OnGetKeyForItem
1550 Записывает в OnGetKeyForCategory значение InArgs._OnGetKeyForCategory
1551 Записывает в OnGetKeyForSection значение InArgs._OnGetKeyForSection
1552 Записывает в SearchBoxAdjacentContentWidget значение InArgs._SearchBoxAdjacentContent.Widget
1553 Записывает в OnItemRowHoverEventDelegate значение InArgs._OnItemRowHoverEvent
1555 Записывает в OnSuggestionUpdated значение FOnSuggestionUpdated::CreateSP(this, &SItemSelector::OnSuggestionChanged)
1558 Вызывает checkf(DefaultCategoryPaths.Num() == 0 || OnCompareCategoriesForEquality.IsBound(), TEXT("OnCompareCategoriesForEquality must be bound if default categories are supplied."))
1559 Вызывает checkf(DefaultCategoryPaths.Num() == 0 || OnGenerateWidgetForCategory.IsBound(), TEXT("OnGenerateWidgetForCategory must be bound if default categories are supplied."))
1560 Вызывает checkf(OnGetCategoriesForItem.IsBound() == false || OnCompareCategoriesForEquality.IsBound(), TEXT("OnCompareCategoriesForEquality must be bound if OnGenerateCategoriesForItem is bound."))
1561 Вызывает checkf(OnGetCategoriesForItem.IsBound() == false || OnGenerateWidgetForCategory.IsBound(), TEXT("OnGenerateWidgetForCategory must be bound if OnGenerateCategoriesForItem is bound."))
1562 Вызывает checkf(OnGetSectionsForItem.IsBound() == false || OnCompareSectionsForEquality.IsBound(), TEXT("OnCompareSectionsForEquality must be bound if OnGetSectionsForItems is bound."))
1563 Вызывает checkf(OnGetSectionData.IsBound() == false || OnGetSectionsForItem.IsBound(), TEXT("OnGetSectionsForItem must be bound if OnGetListSections is bound."))
1564 Вызывает checkf(OnGenerateWidgetForItem.IsBound(), TEXT("OnGenerateWidgetForItem must be bound"))
1566 Если (bPreserveExpansionOnRefresh || bPreserveSelectionOnRefresh)
1568   Если (bPreserveSelectionOnRefresh)
1570     Вызывает checkf(OnGetKeyForItem.IsBound(), TEXT("OnGetKeyForItem must be bound if PreserveSelectionOnRefresh is set."))
1572   Если (DefaultCategoryPaths.Num() != 0 || OnGetCategoriesForItem.IsBound())
1574     Вызывает checkf(OnGetKeyForCategory.IsBound(), TEXT("OnGetKeyForCategory must be bound if: default categories are supplied or OnGetCategoriesForItem is bound, and PreserveExpansionOnRefresh or PreserveSelectionOnRefresh are set."))
1576   Если (OnGetSectionsForItem.IsBound())
1578     Вызывает checkf(OnGetKeyForSection.IsBound(), TEXT("OnGetKeyForSection must be bound if OnGetSectionsForItem is bound and PreserveExpansionOnRefresh or PreserveSelectionOnRefresh are set."))
1582 Записывает в ViewModelUtilities значение MakeShared<FItemSelectorViewModel>( Items, DefaultCategoryPaths, OnGetCategoriesForItem, OnGetSectionsForItem, OnCompareSectionsForEquality, OnCompareSectionsForSorting, OnCompareCategoriesForEquality, OnCompareCategoriesForSorting, OnCompareItemsForEquality, OnCompareItemsForSorting, OnDoesItemMatchFilterText, OnGetItemWeight, OnDoesItemPassCustomFilter, OnDoesSectionPassCustomFilter, OnGetSectionData, HideSingleSection, bPreserveExpansionOnRefresh, bPreserveSelectionOnRefresh, OnGetKeyForItem, OnGetKeyForCategory, OnGetKeyForSection, OnSuggestionUpdated)
1597 Вызывает SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SItemSelector::OnSearchTextChanged) .DelayChangeNotificationsWhileTyping(false)
1601 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 5) [ // Wrapped Search Box SNew(SHorizontalBox) .Visibility(this, &SItemSelector::GetSearchBoxVisibility) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SearchBox.ToSharedRef() ] // Search Box Adjacent Content +SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 0, 0) [ SearchBoxAdjacentContentWidget.ToSharedRef() ] ] + SVerticalBox::Slot() .Padding(0) [ SAssignNew(ItemTree, STreeView<TSharedRef<FItemSelectorItemViewModel>>) .SelectionMode(InArgs._AllowMultiselect ? ESelectionMode::Multi : ESelectionMode::SingleToggle) .OnGenerateRow(this, &SItemSelector::OnGenerateRow) .OnGetChildren(this, &SItemSelector::OnGetChildren) .OnMouseButtonClick(this, &SItemSelector::OnMouseClick) .OnMouseButtonDoubleClick(this, &SItemSelector::OnMouseDoubleClick) .OnContextMenuOpening(InArgs._OnContextMenuOpening) .OnSelectionChanged(this, &SItemSelector::OnTreeSelectionChanged) .OnExpansionChanged(this, &SItemSelector::OnTreeExpansionChanged) .TreeItemsSource(ViewModelUtilities->GetRootItems()) .ClearSelectionOnClick(InArgs._ClearSelectionOnClick) ] ]
1642 Если (InArgs._ExpandInitially)
1644   Вызывает ExpandTree()
1646 Иначе
1646   Если (InArgs._OnGetCategoryExpandedInitially.IsBound())
1648     Вызывает ExpandTreeByFilter(InArgs._OnGetCategoryExpandedInitially)
1651 Вызывает ExpandSections()
1653 Вызывает SearchBox->SetOnKeyDownHandler(FOnKeyDown::CreateSP(this, &SItemSelector::OnKeyDown))
```

<a id="sym-400138"></a>

## SItemSelector::GetSelectedItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1656 · function

```
TArray<ItemType> SItemSelector::GetSelectedItems()
```

AST · строки 1656–1671

```
1658 Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> SelectedItemViewModels;
1659 Вызывает ItemTree->GetSelectedItems(SelectedItemViewModels)
1661 Объявляет — TArray<ItemType> SelectedItems;
1662 Перебор — for (TSharedRef<FItemSelectorItemViewModel> SelectedItemViewModel : SelectedItemViewModels)
1664   Если (SelectedItemViewModel->GetType() == EItemSelectorItemViewModelType::Item)
1666     Объявляет — TSharedRef<FItemSelectorItemContainerViewModel> SelectedItemContainerViewModel = StaticCastSharedRef<FItemSelectorItemContainerViewModel>(SelectedItemViewModel);
1667     Вызывает SelectedItems.Add(SelectedItemContainerViewModel->GetItem())
1670 Возвращает SelectedItems
```

<a id="sym-400139"></a>

## SItemSelector::GetSelectedCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1673 · function

```
TArray<CategoryType> SItemSelector::GetSelectedCategories()
```

AST · строки 1673–1688

```
1675 Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> SelectedItemViewModels;
1676 Вызывает ItemTree->GetSelectedItems(SelectedItemViewModels)
1678 Объявляет — TArray<CategoryType> SelectedCategories;
1679 Перебор — for (TSharedRef<FItemSelectorItemViewModel> SelectedItemViewModel : SelectedItemViewModels)
1681   Если (SelectedItemViewModel->GetType() == EItemSelectorItemViewModelType::Category)
1683     Объявляет — TSharedRef<FItemSelectorItemCategoryViewModel> SelectedItemCategoryViewModel = StaticCastSharedRef<FItemSelectorItemCategoryViewModel>(SelectedItemViewModel);
1684     Вызывает SelectedCategories.Add(SelectedItemCategoryViewModel->GetCategory())
1687 Возвращает SelectedCategories
```

<a id="sym-400140"></a>

## SItemSelector::SetSelectedItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1690 · function

```
void SItemSelector::SetSelectedItems(const TArray<ItemType> & NewSelectedItems,bool bExpandToShow=false)
```

AST · строки 1690–1725

```
1692 Вызывает checkf(OnCompareItemsForEquality.IsBound(), TEXT("OnCompareItemsForEquality event must be handled to use the SetSelectedItems function."))
1693 Если (NewSelectedItems.Num() == 0)
1695   Вызывает ItemTree->ClearSelection()
1697 Иначе
1699   Объявляет — TGuardValue<bool> SelectionGuard(bIsSettingSelection, true);
1701   Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> SelectedItemViewModels;
1702   Вызывает ViewModelUtilities->GetItemViewModelsForItems(NewSelectedItems, SelectedItemViewModels)
1703   Перебор — for (TSharedRef<FItemSelectorItemViewModel> SelectedItemViewModel : SelectedItemViewModels)
1705     Вызывает ItemTree->SetSelection(SelectedItemViewModel)
1706     Если (SelectedItemViewModel->GetType() == EItemSelectorItemViewModelType::Item)
1708       Объявляет — TSharedRef<FItemSelectorItemContainerViewModel> ItemViewModel = StaticCastSharedRef<FItemSelectorItemContainerViewModel>(SelectedItemViewModel);
1709       Вызывает OnItemSelected.ExecuteIfBound(ItemViewModel->GetItem(), ESelectInfo::Direct)
1712     Если (bExpandToShow)
1714       Объявляет — TSharedPtr<FRootViewModel> RootViewModel = ViewModelUtilities->GetRootViewModel();
1715       Если (RootViewModel.IsValid())
1717         Объявляет — bool bFound = false;
1718         Объявляет — TSharedRef < FItemSelectorItemViewModel> AsBase = RootViewModel.ToSharedRef();
1719         Вызывает FindAndExpandModelAndParents(bFound, AsBase, SelectedItemViewModel)
1723   Вызывает OnSelectionChanged.ExecuteIfBound()
```

<a id="sym-400141"></a>

## SItemSelector::RequestScrollIntoView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1727 · function

```
void SItemSelector::RequestScrollIntoView(const ItemType & Item)
```

AST · строки 1727–1735

```
1729 Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> ItemViewModels;
1730 Вызывает ViewModelUtilities->GetItemViewModelsForItems({Item}, ItemViewModels)
1731 Если (ItemViewModels.Num() == 1)
1733   Вызывает ItemTree->RequestScrollIntoView(ItemViewModels[0])
```

<a id="sym-400142"></a>

## SItemSelector::ClearSelectedItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1737 · function

```
void SItemSelector::ClearSelectedItems()
```

Передаёт управление ItemTree->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1737–1740

```
1739 Вызывает ItemTree->ClearSelection()
```

<a id="sym-400143"></a>

## SItemSelector::OnKeyDown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1742 · function

```
FReply SItemSelector::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1742–1823

```
1747 Если (InKeyEvent.GetKey() == EKeys::Escape)
1749   Вызывает FSlateApplication::Get().DismissAllMenus()
1750   Возвращает FReply::Handled()
1752 Иначе
1752   Если (InKeyEvent.GetKey() == EKeys::Enter && (OnItemActivated.IsBound() || OnCategoryActivated.IsBound()) )
1754     Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> SelectedItemViewModels;
1755     Вызывает ItemTree->GetSelectedItems(SelectedItemViewModels)
1756     Если (SelectedItemViewModels.Num() == 1)
1758       Если (SelectedItemViewModels[0]->GetType() == EItemSelectorItemViewModelType::Item)
1760         Объявляет — TSharedRef<FItemSelectorItemContainerViewModel> ItemContainer = StaticCastSharedRef<FItemSelectorItemContainerViewModel>(SelectedItemViewModels[0]);
1761         Вызывает OnItemActivated.Execute(ItemContainer->GetItem())
1762         Возвращает FReply::Handled()
1764       Иначе
1764         Если (SelectedItemViewModels[0]->GetType() == EItemSelectorItemViewModelType::Category)
1766           Объявляет — TSharedRef<FItemSelectorItemCategoryViewModel> CategoryViewModel = StaticCastSharedRef<FItemSelectorItemCategoryViewModel>(SelectedItemViewModels[0]);
1767           Вызывает OnCategoryActivated.Execute(CategoryViewModel->GetCategory())
1768           Возвращает FReply::Handled()
1772   Иначе
1772     Если (!SearchBox->GetText().IsEmpty())
1775       Если (Items.Num() == 0)
1777         Возвращает FReply::Unhandled()
1780       Объявляет — int32 SelectedSuggestion = ViewModelUtilities->GetCurrentSuggestionIndex();
1782       Если (InKeyEvent.GetKey() == EKeys::Up)
1784         Вызывает ViewModelUtilities->UpdateCurrentSuggestionIndex(FMath::Max(0, SelectedSuggestion - 1))
1786       Иначе
1786         Если (InKeyEvent.GetKey() == EKeys::Down)
1788           Вызывает ViewModelUtilities->UpdateCurrentSuggestionIndex(FMath::Min(ViewModelUtilities->NumFlattenedItems() - 1, SelectedSuggestion + 1))
1790         Иначе
1790           Если (InKeyEvent.GetKey() == EKeys::PageUp)
1792             Объявляет — const int32 NumItemsInAPage = 15;
1793             Вызывает ViewModelUtilities->UpdateCurrentSuggestionIndex(FMath::Max(0, SelectedSuggestion - NumItemsInAPage))
1795           Иначе
1795             Если (InKeyEvent.GetKey() == EKeys::PageDown)
1797               Объявляет — const int32 NumItemsInAPage = 15;
1798               Вызывает ViewModelUtilities->UpdateCurrentSuggestionIndex(FMath::Min(ViewModelUtilities->NumFlattenedItems() - 1, SelectedSuggestion + NumItemsInAPage))
1800             Иначе
1800               Если (InKeyEvent.GetKey() == EKeys::Home && InKeyEvent.IsControlDown())
1802                 Вызывает ViewModelUtilities->UpdateCurrentSuggestionIndex(0)
1804               Иначе
1804                 Если (InKeyEvent.GetKey() == EKeys::End && InKeyEvent.IsControlDown())
1806                   Вызывает ViewModelUtilities->UpdateCurrentSuggestionIndex(ViewModelUtilities->NumFlattenedItems() - 1)
1808                 Иначе
1810                   Возвращает FReply::Unhandled()
1813       Вызывает OnSuggestionChanged(ViewModelUtilities->GetCurrentSuggestionIndex())
1814       Возвращает FReply::Handled()
1816     Иначе
1819       Возвращает ItemTree->OnKeyDown(FindChildGeometry(MyGeometry, ItemTree.ToSharedRef()), InKeyEvent)
1822 Возвращает FReply::Unhandled()
```

<a id="sym-400144"></a>

## SItemSelector::RefreshItemsAndDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1825 · function

```
void SItemSelector::RefreshItemsAndDefaultCategories(const TArray<ItemType> & InItems,const TArray<TArray<CategoryType>> & InDefaultCategoryPaths)
```

AST · строки 1825–1859

```
1827 Объявляет — TSet<CategoryKeyType> ExpandedCategoryKeys;
1828 Объявляет — TSet<SectionKeyType> ExpandedSectionKeys;
1829 Если (bPreserveExpansionOnRefresh)
1831   Вызывает GetExpandedKeys(ExpandedCategoryKeys, ExpandedSectionKeys)
1834 Объявляет — TSet<ItemKeyType> SelectedItemKeys;
1835 Объявляет — TSet<CategoryKeyType> SelectedCategoryKeys;
1836 Объявляет — TSet<SectionKeyType> SelectedSectionKeys;
1837 Если (bPreserveSelectionOnRefresh)
1839   Вызывает GetSelectedKeys(SelectedItemKeys, SelectedCategoryKeys, SelectedSectionKeys)
1842 Вызывает ViewModelUtilities->Refresh(InItems, InDefaultCategoryPaths)
1844 Если (bPreserveExpansionOnRefresh)
1846   Вызывает RestoreExpansionState(ExpandedCategoryKeys, ExpandedSectionKeys)
1848 Иначе
1850   Вызывает ExpandTree()
1853 Если (bPreserveSelectionOnRefresh)
1855   Вызывает RestoreSelectionState(SelectedItemKeys, SelectedCategoryKeys, SelectedSectionKeys)
1858 Вызывает ItemTree->RequestTreeRefresh()
```

<a id="sym-400145"></a>

## SItemSelector::RefreshItemsAndDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1861 · function

```
void SItemSelector::RefreshItemsAndDefaultCategories(const TArray<ItemType> & InItems,const TArray<CategoryType> & InDefaultCategories)
```

AST · строки 1861–1870

```
1863 Объявляет — TArray<TArray<CategoryType>> DefaultCategoryPathsFromDefaultCategories;
1864 Перебор — for (const CategoryType& DefaultCategory : InDefaultCategories)
1866   Вызывает DefaultCategoryPathsFromDefaultCategories.AddDefaulted()
1867   Вызывает DefaultCategoryPathsFromDefaultCategories.Last().Add(DefaultCategory)
1869 Вызывает RefreshItemsAndDefaultCategories(InItems, DefaultCategoryPathsFromDefaultCategories)
```

<a id="sym-400146"></a>

## SItemSelector::RefreshItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1872 · function

```
void SItemSelector::RefreshItems(const TArray<ItemType> & InItems)
```

AST · строки 1872–1876

```
1874 Объявляет — TArray<TArray<CategoryType>> UnusedDefaultCategoryPaths;
1875 Вызывает RefreshItemsAndDefaultCategories(InItems, UnusedDefaultCategoryPaths)
```

<a id="sym-400147"></a>

## SItemSelector::RefreshAllCurrentItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1878 · function

```
void SItemSelector::RefreshAllCurrentItems(bool bForceExpansion=false)
```

AST · строки 1878–1885

```
1880 Вызывает RefreshItemsAndDefaultCategories(Items, DefaultCategoryPaths)
1881 Если (bForceExpansion)
1883   Вызывает ExpandTree()
```

<a id="sym-400148"></a>

## SItemSelector::IsSearching

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1887 · function

```
bool SItemSelector::IsSearching() const
```

Возвращает результат ViewModelUtilities->IsSearching без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1887–1890

```
1889 Возвращает ViewModelUtilities->IsSearching()
```

<a id="sym-400149"></a>

## SItemSelector::IsFiltering

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1892 · function

```
bool SItemSelector::IsFiltering() const
```

Возвращает результат ViewModelUtilities->IsFiltering без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1892–1895

```
1894 Возвращает ViewModelUtilities->IsFiltering()
```

<a id="sym-400150"></a>

## SItemSelector::GetFilterText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1897 · function

```
const FText & SItemSelector::GetFilterText() const
```

Возвращает результат ViewModelUtilities->GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1897–1900

```
1899 Возвращает ViewModelUtilities->GetFilterText()
```

<a id="sym-400151"></a>

## SItemSelector::GetFilterTextNoRef

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1902 · function

```
FText SItemSelector::GetFilterTextNoRef() const
```

Возвращает результат ViewModelUtilities->GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1902–1905

```
1904 Возвращает ViewModelUtilities->GetFilterText()
```

<a id="sym-400152"></a>

## SItemSelector::GetSearchBox

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1907 · function

```
TSharedRef<SWidget> SItemSelector::GetSearchBox() const
```

Возвращает результат SearchBox.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1907–1910

```
1909 Возвращает SearchBox.ToSharedRef()
```

<a id="sym-400153"></a>

## SItemSelector::ExpandTree

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1912 · function

```
void SItemSelector::ExpandTree()
```

AST · строки 1912–1923

```
1914 Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> ItemsToProcess;
1915 Вызывает ItemsToProcess.Append(*ViewModelUtilities->GetRootItems())
1916 Цикл с условием — while (ItemsToProcess.Num() > 0)
1918   Объявляет — TSharedRef<FItemSelectorItemViewModel> ItemToProcess = ItemsToProcess[0];
1919   Вызывает ItemsToProcess.RemoveAtSwap(0)
1920   Вызывает ItemTree->SetItemExpansion(ItemToProcess, true)
1921   Вызывает ItemToProcess->GetChildren(ItemsToProcess)
```

<a id="sym-400154"></a>

## SItemSelector::ExpandTreeByFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1925 · function

```
void SItemSelector::ExpandTreeByFilter(const FOnCategoryPassesFilter & InFilter)
```

AST · строки 1925–1939

```
1927 Объявляет — TGuardValue<bool> SettingExpansionGuard(bIsSettingExpansion, true);
1929 Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> ItemsToProcess;
1930 Вызывает ItemsToProcess.Append(*ViewModelUtilities->GetRootItems())
1931 Цикл с условием — while (ItemsToProcess.Num() > 0)
1933   Объявляет — TSharedRef<FItemSelectorItemViewModel> ItemToProcess = ItemsToProcess[0];
1934   Вызывает ItemsToProcess.RemoveAtSwap(0)
1936   Объявляет — TOptional<bool> bForce;
1937   Вызывает ExpandTreeByFilterRecursive(ItemToProcess, InFilter, bForce)
```

<a id="sym-400155"></a>

## SItemSelector::IsItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1941 · function

```
bool SItemSelector::IsItemSelected(const ItemType Item)
```

AST · строки 1941–1951

```
1943 Объявляет — const TArray<ItemType> ItemArr = {Item};
1944 Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> ItemViewModelArr;
1945 Вызывает ViewModelUtilities->GetItemViewModelsForItems(ItemArr, ItemViewModelArr)
1946 Если (ItemViewModelArr.Num() > 0)
1948   Возвращает ItemTree->IsItemSelected(ItemViewModelArr[0])
1950 Возвращает false
```

<a id="sym-400156"></a>

## SItemSelector::IsPendingRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1953 · function

```
bool SItemSelector::IsPendingRefresh() const
```

Возвращает результат ItemTree->IsPendingRefresh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1953–1956

```
1955 Возвращает ItemTree->IsPendingRefresh()
```

<a id="sym-400157"></a>

## SItemSelector::ExpandTreeByFilterRecursive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1959 · function

```
void SItemSelector::ExpandTreeByFilterRecursive(TSharedRef<FItemSelectorItemViewModel> & ItemToProcess,const FOnCategoryPassesFilter & InFilter,TOptional<bool> bForce)
```

AST · строки 1959–1979

```
1961 Если (!bForce.IsSet() && ItemToProcess->GetType() == EItemSelectorItemViewModelType::Category)
1963   Объявляет — bool bExpand = InFilter.Execute(StaticCastSharedRef<FItemSelectorItemCategoryViewModel>(ItemToProcess)->GetCategory());
1964   Вызывает ItemTree->SetItemExpansion(ItemToProcess, bExpand)
1965   Записывает в bForce значение bExpand
1967 Иначе
1967   Если (bForce.IsSet())
1969     Вызывает ItemTree->SetItemExpansion(ItemToProcess, bForce.GetValue())
1972 Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> ItemsToProcess;
1973 Вызывает ItemToProcess->GetChildren(ItemsToProcess)
1975 Перебор — for (TSharedRef<FItemSelectorItemViewModel>& Child : ItemsToProcess)
1977   Вызывает ExpandTreeByFilterRecursive(Child, InFilter, bForce)
```

<a id="sym-400158"></a>

## SItemSelector::GetSearchBoxVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1981 · function

```
EVisibility SItemSelector::GetSearchBoxVisibility() const
```

AST · строки 1981–1984

```
1983 Возвращает OnDoesItemMatchFilterText.IsBound() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-400159"></a>

## SItemSelector::FindAndExpandModelAndParents

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 1986 · function

```
void SItemSelector::FindAndExpandModelAndParents(bool & bFound,const TSharedRef<FItemSelectorItemViewModel> & Current,const TSharedRef<FItemSelectorItemViewModel> & Target)
```

AST · строки 1986–2012

```
1988 Если (!bFound && Current == Target)
1990   Записывает в bFound значение true
1993 Если (!bFound)
1995   Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> Children;
1997   Вызывает Current->GetChildren(Children)
1998   Перебор — for (TSharedRef<FItemSelectorItemViewModel> Child : Children)
2000     Вызывает FindAndExpandModelAndParents(bFound, Child, Target)
2001     Если (bFound)
2003       Выходит из ближайшего цикла или switch — break;
2008 Если (bFound)
2010   Вызывает ItemTree->SetItemExpansion(Current, true)
```

<a id="sym-400160"></a>

## SItemSelector::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2014 · function

```
void SItemSelector::OnSearchTextChanged(const FText & SearchText)
```

AST · строки 2014–2037

```
2016 Если (ViewModelUtilities->GetFilterText().CompareTo(SearchText) != 0)
2018   Если (!SearchText.IsEmpty())
2020     Вызывает ViewModelUtilities->SetFilterText(SearchText, ItemTree)
2021     Вызывает ItemTree->RequestTreeRefresh()
2023     Вызывает ExpandTree()
2025   Иначе
2030     Вызывает ViewModelUtilities->SetFilterText(SearchText, ItemTree)
2031     Вызывает ItemTree->RequestTreeRefresh()
2033     Вызывает ItemTree->ClearExpandedItems()
2034     Вызывает ExpandSections()
```

<a id="sym-400161"></a>

## SItemSelector::OnGenerateRow

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2039 · function

```
TSharedRef<ITableRow> SItemSelector::OnGenerateRow(TSharedRef<FItemSelectorItemViewModel> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 2039–2091

```
2041 Объявляет — FMargin Margin(0.f, 2.f);
2043 Выбор ветви — switch (Item->GetType())
2045   Ветка EItemSelectorItemViewModelType::Category
2047     Объявляет — TSharedRef<FItemSelectorItemCategoryViewModel> ItemCategoryViewModel = StaticCastSharedRef<FItemSelectorItemCategoryViewModel>(Item);
2048     Возвращает SNew(SItemSelectorItemCategoryTableRow, OwnerTable) .Style(CategoryRowStyle) .ShowSelection(true) .Padding(Margin) .BorderBackgroundColor(CategoryBorderBackgroundColor) .ChildSlotPadding(CategoryChildSlotPadding) .BorderBackgroundPadding(CategoryBorderBackgroundPadding) .OnGetCategoryBackgroundImage(OnGetCategoryBackgroundImage) .CategoryViewModel(ItemCategoryViewModel) [ OnGenerateWidgetForCategory.Execute(ItemCategoryViewModel->GetCategory()) ]
2061   Ветка EItemSelectorItemViewModelType::Item
2063     Объявляет — TSharedRef<FItemSelectorItemContainerViewModel> ItemViewModel = StaticCastSharedRef<FItemSelectorItemContainerViewModel>(Item);
2064     Возвращает SNew(SItemSelectorItemTableRow, OwnerTable) .Style(ItemRowStyle) .ShowSelection(true) .Padding(Margin) .OnDragDetected(this, &SItemSelector::OnItemDragDetected) .OnItemRowHoverEventDelegate(OnItemRowHoverEventDelegate) .ItemViewModel(ItemViewModel) [ OnGenerateWidgetForItem.Execute(ItemViewModel->GetItem()) ]
2075   Ветка EItemSelectorItemViewModelType::Section
2077     Объявляет — TSharedRef<FSectionViewModel> SectionViewModel = StaticCastSharedRef<FSectionViewModel>(Item);
2078     Возвращает SNew(SItemSelectorItemSectionTableRow, OwnerTable) .Style(SectionRowStyle) .ShowSelection(false) .Padding(Margin) .SectionViewModel(SectionViewModel) [ OnGenerateWidgetForSection.Execute(SectionViewModel->GetSection()) ]
2087   Ветка default
2088     Вызывает checkf(false, TEXT("Unsupported type"))
2089     Возвращает SNew(STableRow<TSharedRef<FItemSelectorItemViewModel>>, OwnerTable)
```

<a id="sym-400162"></a>

## SItemSelector::OnGetChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2093 · function

```
void SItemSelector::OnGetChildren(TSharedRef<FItemSelectorItemViewModel> Item,TArray<TSharedRef<FItemSelectorItemViewModel>> & OutChildren)
```

Передаёт управление Item->GetChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 2093–2096

```
2095 Вызывает Item->GetChildren(OutChildren)
```

<a id="sym-400163"></a>

## SItemSelector::OnMouseClick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2098 · function

```
void SItemSelector::OnMouseClick(TSharedRef<FItemSelectorItemViewModel> ItemClicked)
```

AST · строки 2098–2105

```
2100 Если (ClickActivateMode == EItemSelectorClickActivateMode::SingleClick && OnItemActivated.IsBound() && ItemClicked->GetType() == EItemSelectorItemViewModelType::Item)
2102   Объявляет — TSharedRef<FItemSelectorItemContainerViewModel> ItemContainer = StaticCastSharedRef<FItemSelectorItemContainerViewModel>(ItemClicked);
2103   Вызывает OnItemActivated.Execute(ItemContainer->GetItem())
```

<a id="sym-400164"></a>

## SItemSelector::OnMouseDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2107 · function

```
void SItemSelector::OnMouseDoubleClick(TSharedRef<FItemSelectorItemViewModel> ItemDoubleClicked)
```

AST · строки 2107–2127

```
2109 Если (ItemDoubleClicked->GetType() == EItemSelectorItemViewModelType::Item)
2111   Если (ClickActivateMode == EItemSelectorClickActivateMode::DoubleClick && OnItemActivated.IsBound())
2113     Объявляет — TSharedRef<FItemSelectorItemContainerViewModel> ItemContainer = StaticCastSharedRef<FItemSelectorItemContainerViewModel>(ItemDoubleClicked);
2114     Вызывает OnItemActivated.Execute(ItemContainer->GetItem())
2117 Иначе
2117   Если (ItemDoubleClicked->GetType() == EItemSelectorItemViewModelType::Category || ItemDoubleClicked->GetType() == EItemSelectorItemViewModelType::Section)
2119     Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> Children;
2120     Вызывает ItemDoubleClicked->GetChildren(Children)
2122     Если (Children.Num() > 0)
2124       Вызывает ItemTree->SetItemExpansion(ItemDoubleClicked, !ItemTree->IsItemExpanded(ItemDoubleClicked))
```

<a id="sym-400165"></a>

## SItemSelector::OnItemDragDetected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2129 · function

```
FReply SItemSelector::OnItemDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2129–2136

```
2131 Если (OnItemsDragged.IsBound() && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
2133   Возвращает OnItemsDragged.Execute(GetSelectedItems(), MouseEvent)
2135 Возвращает FReply::Unhandled()
```

<a id="sym-400166"></a>

## SItemSelector::OnTreeSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2138 · function

```
void SItemSelector::OnTreeSelectionChanged(TSharedPtr<FItemSelectorItemViewModel> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 2138–2149

```
2140 Если (bIsSettingSelection == false)
2142   Вызывает OnSelectionChanged.ExecuteIfBound()
2143   Если (OnItemSelected.IsBound() && SelectedItem.IsValid() && SelectedItem->GetType() == EItemSelectorItemViewModelType::Item)
2145     Объявляет — TSharedPtr<FItemSelectorItemContainerViewModel> SelectedItemContainer = StaticCastSharedPtr<FItemSelectorItemContainerViewModel>(SelectedItem);
2146     Вызывает OnItemSelected.Execute(SelectedItemContainer->GetItem(), SelectInfo)
```

<a id="sym-400167"></a>

## SItemSelector::OnTreeExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2151 · function

```
void SItemSelector::OnTreeExpansionChanged(TSharedRef<FItemSelectorItemViewModel> ChangedItem,bool bIsExpanded)
```

AST · строки 2151–2161

```
2153 Если (bIsSettingExpansion == false)
2155   Если (OnCategoryExpansionChanged.IsBound() && ChangedItem->GetType() == EItemSelectorItemViewModelType::Category)
2157     Объявляет — TSharedRef<FItemSelectorItemCategoryViewModel> ChangedCategory = StaticCastSharedRef<FItemSelectorItemCategoryViewModel>(ChangedItem);
2158     Вызывает OnCategoryExpansionChanged.Execute(ChangedCategory->GetCategory(), bIsExpanded)
```

<a id="sym-400168"></a>

## SItemSelector::OnSuggestionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2163 · function

```
void SItemSelector::OnSuggestionChanged(int32 SuggestionIndex)
```

AST · строки 2163–2174

```
2165 Если (SuggestionIndex != INDEX_NONE && SuggestionIndex < ViewModelUtilities->NumFlattenedItems())
2167   Вызывает ItemTree->SetSelection(ViewModelUtilities->GetFlattenedItems()[SuggestionIndex], ESelectInfo::OnNavigation)
2168   Вызывает ItemTree->RequestScrollIntoView(ViewModelUtilities->GetFlattenedItems()[SuggestionIndex])
2170 Иначе
2172   Вызывает ItemTree->ClearSelection()
```

<a id="sym-400169"></a>

## SItemSelector::ExpandSections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2176 · function

```
void SItemSelector::ExpandSections()
```

AST · строки 2176–2183

```
2178 Объявляет — const TArray<TSharedRef<FSectionViewModel>>& ItemsToProcess = ViewModelUtilities->GetSections();
2179 Перебор — for(const auto& Item : ItemsToProcess)
2181   Вызывает ItemTree->SetItemExpansion(Item, true)
```

<a id="sym-400170"></a>

## SItemSelector::GetExpandedKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2185 · function

```
void SItemSelector::GetExpandedKeys(TSet<CategoryKeyType> & OutExpandedCategoryKeys,TSet<SectionKeyType> & OutExpandedSectionKeys)
```

AST · строки 2185–2200

```
2187 Объявляет — TSet<TSharedRef<FItemSelectorItemViewModel>> ExpandedItemViewModels;
2188 Вызывает ItemTree->GetExpandedItems(ExpandedItemViewModels)
2189 Перебор — for (const TSharedRef<FItemSelectorItemViewModel>& ExpandedItemViewModel : ExpandedItemViewModels)
2191   Если (ExpandedItemViewModel->GetType() == EItemSelectorItemViewModelType::Category)
2193     Вызывает OutExpandedCategoryKeys.Add(OnGetKeyForCategory.Execute(StaticCastSharedRef<FItemSelectorItemCategoryViewModel>(ExpandedItemViewModel)->GetCategory()))
2195   Иначе
2195     Если (ExpandedItemViewModel->GetType() == EItemSelectorItemViewModelType::Section)
2197       Вызывает OutExpandedSectionKeys.Add(OnGetKeyForSection.Execute(StaticCastSharedRef<FSectionViewModel>(ExpandedItemViewModel)->GetSection()))
```

<a id="sym-400171"></a>

## SItemSelector::GetSelectedKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2202 · function

```
void SItemSelector::GetSelectedKeys(TSet<ItemKeyType> & OutSelectedItemKeys,TSet<CategoryKeyType> & OutSelectedCategoryKeys,TSet<SectionKeyType> & OutSelectedSectionKeys)
```

AST · строки 2202–2221

```
2204 Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> SelectedItemViewModels;
2205 Вызывает ItemTree->GetSelectedItems(SelectedItemViewModels)
2206 Перебор — for (const TSharedRef<FItemSelectorItemViewModel>& SelectedItemViewModel : SelectedItemViewModels)
2208   Если (SelectedItemViewModel->GetType() == EItemSelectorItemViewModelType::Item)
2210     Вызывает OutSelectedItemKeys.Add(StaticCastSharedRef<FItemSelectorItemContainerViewModel>(SelectedItemViewModel)->GetItemKey())
2212   Иначе
2212     Если (SelectedItemViewModel->GetType() == EItemSelectorItemViewModelType::Category)
2214       Вызывает OutSelectedCategoryKeys.Add(OnGetKeyForCategory.Execute(StaticCastSharedRef<FItemSelectorItemCategoryViewModel>(SelectedItemViewModel)->GetCategory()))
2216     Иначе
2216       Если (SelectedItemViewModel->GetType() == EItemSelectorItemViewModelType::Section)
2218         Вызывает OutSelectedSectionKeys.Add(OnGetKeyForSection.Execute(StaticCastSharedRef<FSectionViewModel>(SelectedItemViewModel)->GetSection()))
```

<a id="sym-400172"></a>

## SItemSelector::RestoreExpansionState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2223 · function

```
void SItemSelector::RestoreExpansionState(const TSet<CategoryKeyType> & ExpandedCategoryKeys,const TSet<SectionKeyType> & ExpandedSectionKeys)
```

AST · строки 2223–2251

```
2225 Если (ExpandedCategoryKeys.Num() == 0 && ExpandedSectionKeys.Num() == 0)
2227   Завершает вызов без значения
2230 Объявляет — TGuardValue<bool> SettingExpansionGuard(bIsSettingExpansion, true);
2231 Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> Children;
2232 Вызывает ViewModelUtilities->GetChildrenRecursive(Children)
2234 Перебор — for (const TSharedRef<FItemSelectorItemViewModel>& ChildItemViewModel : Children)
2236   Если (ChildItemViewModel->GetType() == EItemSelectorItemViewModelType::Category)
2238     Если (ExpandedCategoryKeys.Contains(OnGetKeyForCategory.Execute(StaticCastSharedRef<FItemSelectorItemCategoryViewModel>(ChildItemViewModel)->GetCategory())))
2240       Вызывает ItemTree->SetItemExpansion(ChildItemViewModel, true)
2243   Иначе
2243     Если (ChildItemViewModel->GetType() == EItemSelectorItemViewModelType::Section)
2245       Если (ExpandedSectionKeys.Contains(OnGetKeyForSection.Execute(StaticCastSharedRef<FSectionViewModel>(ChildItemViewModel)->GetSection())))
2247         Вызывает ItemTree->SetItemExpansion(ChildItemViewModel, true)
```

<a id="sym-400173"></a>

## SItemSelector::RestoreSelectionState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 2253 · function

```
void SItemSelector::RestoreSelectionState(const TSet<ItemKeyType> & SelectedItemKeys,const TSet<CategoryKeyType> & SelectedCategoryKeys,const TSet<SectionKeyType> & SelectedSectionKeys)
```

AST · строки 2253–2289

```
2255 Если (SelectedItemKeys.Num() == 0 && SelectedCategoryKeys.Num() == 0 && SelectedSectionKeys.Num() == 0)
2257   Завершает вызов без значения
2260 Объявляет — TGuardValue<bool> SettingSelectionGuard(bIsSettingSelection, true);
2261 Объявляет — TArray<TSharedRef<FItemSelectorItemViewModel>> Children;
2262 Вызывает ViewModelUtilities->GetChildrenRecursive(Children)
2264 Вызывает ItemTree->ClearSelection()
2265 Перебор — for (const TSharedRef<FItemSelectorItemViewModel>& ChildItemViewModel : Children)
2267   Если (ChildItemViewModel->GetType() == EItemSelectorItemViewModelType::Item)
2269     Если (SelectedItemKeys.Contains(OnGetKeyForItem.Execute(StaticCastSharedRef<FItemSelectorItemContainerViewModel>(ChildItemViewModel)->GetItem())))
2271       Вызывает ItemTree->SetItemSelection(ChildItemViewModel, true)
2274   Иначе
2274     Если (ChildItemViewModel->GetType() == EItemSelectorItemViewModelType::Category)
2276       Если (SelectedCategoryKeys.Contains(OnGetKeyForCategory.Execute(StaticCastSharedRef<FItemSelectorItemCategoryViewModel>(ChildItemViewModel)->GetCategory())))
2278         Вызывает ItemTree->SetItemSelection(ChildItemViewModel, true)
2281     Иначе
2281       Если (ChildItemViewModel->GetType() == EItemSelectorItemViewModelType::Section)
2283         Если (SelectedSectionKeys.Contains(OnGetKeyForSection.Execute(StaticCastSharedRef<FSectionViewModel>(ChildItemViewModel)->GetSection())))
2285           Вызывает ItemTree->SetItemSelection(ChildItemViewModel, true)
```

<a id="sym-400174"></a>

## SNiagaraActionMenuExpander::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraActionMenuExpander.h, строка 11 · function

```
SNiagaraActionMenuExpander::SLATE_BEGIN_ARGS(SNiagaraActionMenuExpander)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-400175"></a>

## SNiagaraActionMenuExpander::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraActionMenuExpander.h, строка 16 · function

```
void SNiagaraActionMenuExpander::Construct(const FArguments & InArgs,const FCustomExpanderData & ActionMenuData)
```

AST · строки 16–35

```
18 Записывает в OwnerRowPtr значение ActionMenuData.TableRow
19 Вызывает SetIndentAmount(InArgs._IndentAmount)
20 Если (!ActionMenuData.RowAction.IsValid())
22   Объявляет — SExpanderArrow::FArguments SuperArgs;
23   Записывает в SuperArgs._IndentAmount значение InArgs._IndentAmount
25   Вызывает SExpanderArrow::Construct(SuperArgs, ActionMenuData.TableRow)
27 Иначе
29   Операция — ChildSlot .Padding(TAttribute<FMargin>(this, &SNiagaraActionMenuExpander::GetCustomIndentPadding)) [ SNew(SBox) ]
```

<a id="sym-400176"></a>

## SNiagaraActionMenuExpander::GetCustomIndentPadding

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraActionMenuExpander.h, строка 38 · function

```
FMargin SNiagaraActionMenuExpander::GetCustomIndentPadding() const
```

Возвращает результат SExpanderArrow::GetExpanderPadding без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает SExpanderArrow::GetExpanderPadding()
```

<a id="sym-400177"></a>

## SNiagaraSourceFilterCheckBox::DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 19 · prototype

```
SNiagaraSourceFilterCheckBox::DECLARE_DELEGATE_TwoParams(FOnSourceStateChanged,EScriptSource,bool)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSourceStateChanged,EScriptSource,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-400178"></a>

## SNiagaraSourceFilterCheckBox::DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 20 · prototype

```
SNiagaraSourceFilterCheckBox::DECLARE_DELEGATE_TwoParams(FOnShiftClicked,EScriptSource,bool)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnShiftClicked,EScriptSource,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-400179"></a>

## SNiagaraSourceFilterCheckBox::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 22 · function

```
SNiagaraSourceFilterCheckBox::SLATE_BEGIN_ARGS(SNiagaraSourceFilterCheckBox)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-400180"></a>

## SNiagaraSourceFilterCheckBox::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 24 · prototype

```
SNiagaraSourceFilterCheckBox::SLATE_EVENT(FOnSourceStateChanged,OnSourceStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-400181"></a>

## SNiagaraSourceFilterCheckBox::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 31 · prototype

```
FReply SNiagaraSourceFilterCheckBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393451)

<a id="sym-400182"></a>

## SNiagaraSourceFilterCheckBox::GetTextColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 39 · prototype

```
FSlateColor SNiagaraSourceFilterCheckBox::GetTextColor() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393452)

<a id="sym-400183"></a>

## SNiagaraSourceFilterCheckBox::GetScriptSourceColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 40 · prototype

```
FSlateColor SNiagaraSourceFilterCheckBox::GetScriptSourceColor() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393453)

<a id="sym-400184"></a>

## SNiagaraSourceFilterCheckBox::GetFilterNamePadding

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 41 · prototype

```
FMargin SNiagaraSourceFilterCheckBox::GetFilterNamePadding() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393454)

<a id="sym-400185"></a>

## SNiagaraSourceFilterBox::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 51 · prototype

```
SNiagaraSourceFilterBox::DECLARE_DELEGATE_OneParam(FOnFiltersChanged,const SourceMap &)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFiltersChanged,const SourceMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-400186"></a>

## SNiagaraSourceFilterBox::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 53 · function

```
SNiagaraSourceFilterBox::SLATE_BEGIN_ARGS(SNiagaraSourceFilterBox)
```

AST · строки 53–54

```
54 Пустое тело функции.
```

<a id="sym-400187"></a>

## SNiagaraSourceFilterBox::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 55 · prototype

```
SNiagaraSourceFilterBox::SLATE_EVENT(FOnFiltersChanged,OnFiltersChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-400188"></a>

## SNiagaraSourceFilterBox::IsFilterActive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 60 · prototype

```
bool SNiagaraSourceFilterBox::IsFilterActive(EScriptSource Source) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393463)

<a id="sym-400189"></a>

## SNiagaraSourceFilterBox::BroadcastFiltersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 66 · function

```
void SNiagaraSourceFilterBox::BroadcastFiltersChanged() const
```

Передаёт управление OnFiltersChanged.Execute с аргументами SourceState. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает OnFiltersChanged.Execute(SourceState)
```

<a id="sym-400190"></a>

## SNiagaraSourceFilterBox::OnIsFilterActive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 71 · prototype

```
ECheckBoxState SNiagaraSourceFilterBox::OnIsFilterActive(EScriptSource Source) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393464)

<a id="sym-400191"></a>

## SNiagaraTemplateTabBox::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 84 · prototype

```
SNiagaraTemplateTabBox::DECLARE_DELEGATE_OneParam(FOnTabActivated,ENiagaraScriptTemplateSpecification Tab)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTabActivated,ENiagaraScriptTemplateSpecification Tab). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-400192"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::FNiagaraTemplateTabOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 91 · function

```
SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::FNiagaraTemplateTabOptions()
```

AST · строки 91–92

```
92 Пустое тело функции.
```

<a id="sym-400193"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::ChangeTabState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 94 · function

```
void SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::ChangeTabState(ENiagaraScriptTemplateSpecification AssetTab,bool bAvailable=true)
```

Передаёт управление TabData.Add с аргументами AssetTab, bAvailable. Сам вызов записан как отдельная инструкция.

AST · строки 94–94

```
94 Вызывает TabData.Add(AssetTab, bAvailable)
```

<a id="sym-400194"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::IsTabAvailable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 95 · prototype

```
bool SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::IsTabAvailable(ENiagaraScriptTemplateSpecification AssetTab) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393474)

<a id="sym-400195"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetNumAvailableTabs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 97 · prototype

```
int32 SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetNumAvailableTabs() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393475)

<a id="sym-400196"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetOnlyAvailableTab

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 98 · prototype

```
bool SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetOnlyAvailableTab(ENiagaraScriptTemplateSpecification & OutTab) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393476)

<a id="sym-400197"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetOnlyShowTemplates

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 99 · prototype

```
bool SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetOnlyShowTemplates() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393477)

<a id="sym-400198"></a>

## SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetTabData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 101 · prototype

```
const TMap<ENiagaraScriptTemplateSpecification,bool> & SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions::GetTabData() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393478)

<a id="sym-400199"></a>

## SNiagaraTemplateTabBox::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 107 · function

```
SNiagaraTemplateTabBox::SLATE_BEGIN_ARGS(SNiagaraTemplateTabBox)
```

AST · строки 107–109

```
108 Инициализирует — : _Class(nullptr)
109 Пустое тело функции.
```

<a id="sym-400200"></a>

## SNiagaraTemplateTabBox::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 110 · prototype

```
SNiagaraTemplateTabBox::SLATE_EVENT(FOnTabActivated,OnTabActivated)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-400201"></a>

## SNiagaraTemplateTabBox::GetActiveTab

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 116 · prototype

```
ENiagaraScriptTemplateSpecification SNiagaraTemplateTabBox::GetActiveTab() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393466)

<a id="sym-400202"></a>

## SNiagaraTemplateTabBox::GetActiveTab

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 118 · prototype

```
bool SNiagaraTemplateTabBox::GetActiveTab(ENiagaraScriptTemplateSpecification & OutTemplateSpecification) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393467)

Комментарий исходника

```
If true, will set the parameter to the currently active tab. If false, the template filter wasn't initialized with any tabs.
```

<a id="sym-400203"></a>

## SNiagaraTemplateTabBox::OnTabActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 121 · prototype

```
void SNiagaraTemplateTabBox::OnTabActivated(ENiagaraScriptTemplateSpecification AssetTab)
```

[Разбор связанной реализации](symbols-0394.md#sym-393468)

<a id="sym-400204"></a>

## SNiagaraTemplateTabBox::OnTabActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 122 · prototype

```
void SNiagaraTemplateTabBox::OnTabActivated(ECheckBoxState NewState,ENiagaraScriptTemplateSpecification AssetTab)
```

[Разбор связанной реализации](symbols-0394.md#sym-393469)

<a id="sym-400205"></a>

## SNiagaraTemplateTabBox::GetBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 123 · prototype

```
FSlateColor SNiagaraTemplateTabBox::GetBackgroundColor(ENiagaraScriptTemplateSpecification TemplateSpecification) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393470)

<a id="sym-400206"></a>

## SNiagaraTemplateTabBox::GetTabForegroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 124 · prototype

```
FSlateColor SNiagaraTemplateTabBox::GetTabForegroundColor(ENiagaraScriptTemplateSpecification TemplateSpecification) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393471)

<a id="sym-400207"></a>

## SNiagaraTemplateTabBox::DetermineControlLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 125 · prototype

```
FText SNiagaraTemplateTabBox::DetermineControlLabel(ENiagaraScriptTemplateSpecification TemplateSpecification) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393472)

<a id="sym-400208"></a>

## SNiagaraTemplateTabBox::DetermineControlTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 126 · prototype

```
FText SNiagaraTemplateTabBox::DetermineControlTooltip(ENiagaraScriptTemplateSpecification TemplateSpecification) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393473)

<a id="sym-400209"></a>

## SNiagaraFilterBox::FFilterOptions::FFilterOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 152 · function

```
SNiagaraFilterBox::FFilterOptions::FFilterOptions()
```

AST · строки 152–153

```
152 Инициализирует — : bAddSourceFilter(true), bAddLibraryFilter(true), bAddTemplateFilter(false)
153 Пустое тело функции.
```

<a id="sym-400210"></a>

## SNiagaraFilterBox::FFilterOptions::IsAnyFilterActive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 155 · prototype

```
bool SNiagaraFilterBox::FFilterOptions::IsAnyFilterActive()
```

[Разбор связанной реализации](symbols-0394.md#sym-393479)

<a id="sym-400211"></a>

## SNiagaraFilterBox::FFilterOptions::SetAddSourceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 157 · prototype

```
void SNiagaraFilterBox::FFilterOptions::SetAddSourceFilter(bool bAddSourceFilter)
```

[Разбор связанной реализации](symbols-0394.md#sym-393480)

<a id="sym-400212"></a>

## SNiagaraFilterBox::FFilterOptions::SetAddLibraryFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 158 · prototype

```
void SNiagaraFilterBox::FFilterOptions::SetAddLibraryFilter(bool bAddLibraryFilter)
```

[Разбор связанной реализации](symbols-0394.md#sym-393481)

<a id="sym-400213"></a>

## SNiagaraFilterBox::FFilterOptions::SetAddTemplateFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 159 · prototype

```
void SNiagaraFilterBox::FFilterOptions::SetAddTemplateFilter(bool bAddTemplateFilter)
```

[Разбор связанной реализации](symbols-0394.md#sym-393482)

<a id="sym-400214"></a>

## SNiagaraFilterBox::FFilterOptions::SetTabOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 160 · prototype

```
void SNiagaraFilterBox::FFilterOptions::SetTabOptions(const SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions & TabOptions)
```

[Разбор связанной реализации](symbols-0394.md#sym-393487)

<a id="sym-400215"></a>

## SNiagaraFilterBox::FFilterOptions::GetAddSourceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 162 · prototype

```
bool SNiagaraFilterBox::FFilterOptions::GetAddSourceFilter() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393483)

<a id="sym-400216"></a>

## SNiagaraFilterBox::FFilterOptions::GetAddLibraryFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 163 · prototype

```
bool SNiagaraFilterBox::FFilterOptions::GetAddLibraryFilter() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393484)

<a id="sym-400217"></a>

## SNiagaraFilterBox::FFilterOptions::GetAddTemplateFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 164 · prototype

```
bool SNiagaraFilterBox::FFilterOptions::GetAddTemplateFilter() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393485)

<a id="sym-400218"></a>

## SNiagaraFilterBox::FFilterOptions::GetTabOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 165 · prototype

```
SNiagaraTemplateTabBox::FNiagaraTemplateTabOptions SNiagaraFilterBox::FFilterOptions::GetTabOptions() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393486)

<a id="sym-400219"></a>

## SNiagaraFilterBox::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 174 · function

```
SNiagaraFilterBox::SLATE_BEGIN_ARGS(SNiagaraFilterBox)
```

AST · строки 174–177

```
175 Инициализирует — : _bLibraryOnly(true) , _Class(nullptr)
177 Пустое тело функции.
```

<a id="sym-400220"></a>

## SNiagaraFilterBox::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 178 · prototype

```
SNiagaraFilterBox::SLATE_ATTRIBUTE(bool,bLibraryOnly)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-400221"></a>

## SNiagaraFilterBox::IsSourceFilterActive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 187 · prototype

```
bool SNiagaraFilterBox::IsSourceFilterActive(EScriptSource Source) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393489)

<a id="sym-400222"></a>

## SNiagaraFilterBox::GetActiveTemplateTab

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraFilterBox.h, строка 188 · prototype

```
bool SNiagaraFilterBox::GetActiveTemplateTab(ENiagaraScriptTemplateSpecification & OutTemplateSpecification) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393490)

<a id="sym-400223"></a>

## FNiagaraGraphActionMenuFilter::FNiagaraGraphActionMenuFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 25 · function

```
FNiagaraGraphActionMenuFilter::FNiagaraGraphActionMenuFilter()
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-400224"></a>

## FNiagaraGraphActionMenuFilter::~FNiagaraGraphActionMenuFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 28 · prototype

```
FNiagaraGraphActionMenuFilter::~FNiagaraGraphActionMenuFilter()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-400225"></a>

## FNiagaraGraphActionMenuFilter::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 30 · prototype

```
bool FNiagaraGraphActionMenuFilter::PassesFilter(const FNiagaraAction_NewNode & Item) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400226"></a>

## FNiagaraGraphActionMenuFilter::GenerateWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 31 · prototype

```
TSharedRef<SWidget> FNiagaraGraphActionMenuFilter::GenerateWidget()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400227"></a>

## SNiagaraGraphActionMenu::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 42 · function

```
SNiagaraGraphActionMenu::SLATE_BEGIN_ARGS(SNiagaraGraphActionMenu)
```

AST · строки 42–46

```
43 Инициализирует — : _GraphObj( static_cast<UEdGraph*>(NULL) ) , _NewNodePosition( FVector2f::ZeroVector ) , _AutoExpandActionMenu( false )
46 Пустое тело функции.
```

<a id="sym-400228"></a>

## SNiagaraGraphActionMenu::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 48 · prototype

```
SNiagaraGraphActionMenu::SLATE_ARGUMENT(UEdGraph *,GraphObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-400229"></a>

## SNiagaraGraphActionMenu::~SNiagaraGraphActionMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 57 · prototype

```
SNiagaraGraphActionMenu::~SNiagaraGraphActionMenu()
```

[Разбор связанной реализации](symbols-0394.md#sym-393536)

<a id="sym-400230"></a>

## SNiagaraGraphActionMenu::GetFilterTextBox

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 59 · prototype

```
TSharedRef<SWidget> SNiagaraGraphActionMenu::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-0394.md#sym-393543)

<a id="sym-400231"></a>

## SNiagaraGraphActionMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 73 · prototype

```
TArray<TSharedPtr<FNiagaraAction_NewNode>> SNiagaraGraphActionMenu::CollectAllActions()
```

[Разбор связанной реализации](symbols-0394.md#sym-393542)

<a id="sym-400232"></a>

## SNiagaraGraphActionMenu::OnGetCategoriesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 79 · prototype

```
TArray<FString> SNiagaraGraphActionMenu::OnGetCategoriesForItem(const TSharedPtr<FNiagaraAction_NewNode> & Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393544)

<a id="sym-400233"></a>

## SNiagaraGraphActionMenu::OnGetSectionsForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 80 · prototype

```
TArray<ENiagaraMenuSections> SNiagaraGraphActionMenu::OnGetSectionsForItem(const TSharedPtr<FNiagaraAction_NewNode> & Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393545)

<a id="sym-400234"></a>

## SNiagaraGraphActionMenu::OnCompareSectionsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 81 · prototype

```
bool SNiagaraGraphActionMenu::OnCompareSectionsForEquality(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

[Разбор связанной реализации](symbols-0394.md#sym-393546)

<a id="sym-400235"></a>

## SNiagaraGraphActionMenu::OnCompareSectionsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 82 · prototype

```
bool SNiagaraGraphActionMenu::OnCompareSectionsForSorting(const ENiagaraMenuSections & SectionA,const ENiagaraMenuSections & SectionB)
```

[Разбор связанной реализации](symbols-0394.md#sym-393547)

<a id="sym-400236"></a>

## SNiagaraGraphActionMenu::OnCompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 83 · prototype

```
bool SNiagaraGraphActionMenu::OnCompareCategoriesForEquality(const FString & CategoryA,const FString & CategoryB)
```

[Разбор связанной реализации](symbols-0394.md#sym-393548)

<a id="sym-400237"></a>

## SNiagaraGraphActionMenu::OnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 84 · prototype

```
bool SNiagaraGraphActionMenu::OnCompareCategoriesForSorting(const FString & CategoryA,const FString & CategoryB)
```

[Разбор связанной реализации](symbols-0394.md#sym-393549)

<a id="sym-400238"></a>

## SNiagaraGraphActionMenu::OnCompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 85 · prototype

```
bool SNiagaraGraphActionMenu::OnCompareItemsForEquality(const TSharedPtr<FNiagaraAction_NewNode> & ItemA,const TSharedPtr<FNiagaraAction_NewNode> & ItemB)
```

[Разбор связанной реализации](symbols-0394.md#sym-393550)

<a id="sym-400239"></a>

## SNiagaraGraphActionMenu::OnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 86 · prototype

```
bool SNiagaraGraphActionMenu::OnCompareItemsForSorting(const TSharedPtr<FNiagaraAction_NewNode> & ItemA,const TSharedPtr<FNiagaraAction_NewNode> & ItemB)
```

[Разбор связанной реализации](symbols-0394.md#sym-393551)

<a id="sym-400240"></a>

## SNiagaraGraphActionMenu::OnGenerateWidgetForSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 87 · prototype

```
TSharedRef<SWidget> SNiagaraGraphActionMenu::OnGenerateWidgetForSection(const ENiagaraMenuSections & Section)
```

[Разбор связанной реализации](symbols-0394.md#sym-393552)

<a id="sym-400241"></a>

## SNiagaraGraphActionMenu::OnGenerateWidgetForCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 88 · prototype

```
TSharedRef<SWidget> SNiagaraGraphActionMenu::OnGenerateWidgetForCategory(const FString & Category)
```

[Разбор связанной реализации](symbols-0394.md#sym-393553)

<a id="sym-400242"></a>

## SNiagaraGraphActionMenu::OnGenerateWidgetForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 89 · prototype

```
TSharedRef<SWidget> SNiagaraGraphActionMenu::OnGenerateWidgetForItem(const TSharedPtr<FNiagaraAction_NewNode> & Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393554)

<a id="sym-400243"></a>

## SNiagaraGraphActionMenu::DoesItemPassCustomFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 90 · prototype

```
bool SNiagaraGraphActionMenu::DoesItemPassCustomFilter(const TSharedPtr<FNiagaraAction_NewNode> & Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393558)

<a id="sym-400244"></a>

## SNiagaraGraphActionMenu::DoesSectionPassCustomFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 91 · prototype

```
bool SNiagaraGraphActionMenu::DoesSectionPassCustomFilter(const ENiagaraMenuSections & Section)
```

[Разбор связанной реализации](symbols-0394.md#sym-393559)

<a id="sym-400245"></a>

## SNiagaraGraphActionMenu::OnItemActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 92 · prototype

```
void SNiagaraGraphActionMenu::OnItemActivated(const TSharedPtr<FNiagaraAction_NewNode> & Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393555)

<a id="sym-400246"></a>

## SNiagaraGraphActionMenu::TriggerRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 93 · prototype

```
void SNiagaraGraphActionMenu::TriggerRefresh(const TMap<EScriptSource,bool> & SourceState)
```

[Разбор связанной реализации](symbols-0394.md#sym-393556)

<a id="sym-400247"></a>

## SNiagaraGraphActionMenu::GetFilterText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 95 · function

```
FText SNiagaraGraphActionMenu::GetFilterText() const
```

Возвращает результат ActionSelector->GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает ActionSelector->GetFilterText()
```

<a id="sym-400248"></a>

## SNiagaraGraphActionMenu::GetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 96 · function

```
bool SNiagaraGraphActionMenu::GetLibraryOnly() const
```

AST · строки 96–96

```
96 Возвращает bLibraryOnly
```

<a id="sym-400249"></a>

## SNiagaraGraphActionMenu::SetLibraryOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraGraphActionMenu.h, строка 97 · prototype

```
void SNiagaraGraphActionMenu::SetLibraryOnly(bool bInIsLibraryOnly)
```

[Разбор связанной реализации](symbols-0394.md#sym-393557)

<a id="sym-400250"></a>

## SNiagaraHierarchyModuleInput::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraHierarchyModuleInput.h, строка 12 · function

```
SNiagaraHierarchyModuleInput::SLATE_BEGIN_ARGS(SNiagaraHierarchyModuleInput)
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-400251"></a>

## SNiagaraHierarchyModuleInput::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraHierarchyModuleInput.h, строка 14 · prototype

```
SNiagaraHierarchyModuleInput::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-400252"></a>

## SNiagaraHierarchyModuleInput::GetDisplayNameOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraHierarchyModuleInput.h, строка 20 · prototype

```
FText SNiagaraHierarchyModuleInput::GetDisplayNameOverride() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393778)

<a id="sym-400253"></a>

## SNiagaraHierarchyModuleInput::GetDisplayNameOverrideVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraHierarchyModuleInput.h, строка 21 · prototype

```
EVisibility SNiagaraHierarchyModuleInput::GetDisplayNameOverrideVisibility() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393779)

<a id="sym-400254"></a>

## SNiagaraHierarchyModuleInput::GetDisplayNameOverrideTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraHierarchyModuleInput.h, строка 22 · prototype

```
FText SNiagaraHierarchyModuleInput::GetDisplayNameOverrideTooltip() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393780)

<a id="sym-400255"></a>

## SNiagaraLibraryOnlyToggleHeader::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraLibraryOnlyToggleHeader.h, строка 14 · prototype

```
SNiagaraLibraryOnlyToggleHeader::DECLARE_DELEGATE_OneParam(FOnLibraryOnlyChanged,bool)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLibraryOnlyChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-400256"></a>

## SNiagaraLibraryOnlyToggleHeader::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraLibraryOnlyToggleHeader.h, строка 17 · function

```
SNiagaraLibraryOnlyToggleHeader::SLATE_BEGIN_ARGS(SNiagaraLibraryOnlyToggleHeader)
```

AST · строки 17–21

```
18 Инициализирует — : _LibraryOnly(true) , _HeaderLabelText(NSLOCTEXT("LibraryOnlyToggle", "DefaultHeader", "Select Item")) , _bShowHeaderLabel(true)
21 Пустое тело функции.
```

<a id="sym-400257"></a>

## SNiagaraLibraryOnlyToggleHeader::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraLibraryOnlyToggleHeader.h, строка 22 · prototype

```
SNiagaraLibraryOnlyToggleHeader::SLATE_ATTRIBUTE(bool,LibraryOnly)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-400258"></a>

## SNiagaraLibraryOnlyToggleHeader::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraLibraryOnlyToggleHeader.h, строка 28 · prototype

```
void SNiagaraLibraryOnlyToggleHeader::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0394.md#sym-393781)

<a id="sym-400259"></a>

## SNiagaraLibraryOnlyToggleHeader::SetActionMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraLibraryOnlyToggleHeader.h, строка 31 · prototype

```
void SNiagaraLibraryOnlyToggleHeader::SetActionMenu(TSharedRef<SGraphActionMenu> InActionMenu)
```

[Разбор связанной реализации](symbols-0394.md#sym-393782)

Комментарий исходника

```
@Todo: Since new menus are making use of the SItemSelector instead of the graph menu, we should get rid of this once we clean up all dependencies
```

<a id="sym-400260"></a>

## SNiagaraLibraryOnlyToggleHeader::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraLibraryOnlyToggleHeader.h, строка 34 · prototype

```
void SNiagaraLibraryOnlyToggleHeader::OnCheckStateChanged(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0394.md#sym-393783)

<a id="sym-400261"></a>

## SNiagaraLibraryOnlyToggleHeader::GetCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraLibraryOnlyToggleHeader.h, строка 36 · prototype

```
ECheckBoxState SNiagaraLibraryOnlyToggleHeader::GetCheckState() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393784)

<a id="sym-400262"></a>

## UE::Private::ConcatinateCategoriesIfNotEmpty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 45 · prototype

```
FText UE::Private::ConcatinateCategoriesIfNotEmpty(Strings...InCategories)
```

[Разбор связанной реализации](symbols-0401.md#sym-400264)

<a id="sym-400263"></a>

## UE::Private::ConcatinateCategoriesIfNotEmptyImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 46 · prototype

```
FText UE::Private::ConcatinateCategoriesIfNotEmptyImpl(TConstArrayView<FStringView> Paths)
```

[Разбор связанной реализации](symbols-0401.md#sym-400265)

<a id="sym-400264"></a>

## UE::Private::ConcatinateCategoriesIfNotEmpty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 50 · function

```
FText UE::Private::ConcatinateCategoriesIfNotEmpty(Strings...InCategories)
```

Границы Ctags · строки 50–53

```
52 Возвращает ConcatinateCategoriesIfNotEmptyImpl({ FStringView(InCategories)... })
```

<a id="sym-400265"></a>

## UE::Private::ConcatinateCategoriesIfNotEmptyImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 55 · function

```
FText UE::Private::ConcatinateCategoriesIfNotEmptyImpl(TConstArrayView<FStringView> Paths)
```

Границы Ctags · строки 55–72

```
57 Объявляет — FString Result;
58 Объявляет — bool bIsFirst = true;
59 Перебор — for (FStringView String : Paths)
61   Если (!String.IsEmpty())
63     Если (!bIsFirst)
65       Вызывает Result.Append(TEXT("|"))
67     Вызывает Result.Append(String)
68     Записывает в bIsFirst значение false
71 Возвращает FText::FromString(MoveTemp(Result))
```

<a id="sym-400266"></a>

## SNiagaraParameterMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 77 · function

```
void SNiagaraParameterMenu::Construct(const FArguments & InArgs)
```

AST · строки 77–108

```
79 Записывает в this->bAutoExpandMenu значение InArgs._AutoExpandMenu
81 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) .MinDesiredWidth(300) .MaxDesiredHeight(700) // Set max desired height to prevent flickering bug for menu larger than screen [ SAssignNew(GraphMenu, SGraphActionMenu) .OnActionSelected(this, &SNiagaraParameterMenu::OnActionSelected) .OnCollectAllActions(this, &SNiagaraParameterMenu::CollectAllActions) .SortItemsRecursively(false) .AlphaSortItems(false) .AutoExpandActionMenu(bAutoExpandMenu) .bAutomaticallySelectSingleAction(true) .ShowFilterTextBox(true) .OnGetSectionTitle(InArgs._OnGetSectionTitle) .OnCreateCustomRowExpander_Static(&SNiagaraParameterMenu::CreateCustomActionExpander) .OnCreateWidgetForAction_Lambda([](const FCreateWidgetForActionData* InData) { return SNew(SNiagaraGraphActionWidget, InData); }) ] ] ]
```

<a id="sym-400267"></a>

## SNiagaraParameterMenu::Construct::__anonfb35380f0102

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 102 · function

```
SNiagaraParameterMenu::Construct::__anonfb35380f0102(const FCreateWidgetForActionData* InData)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — []
103 Возвращает SNew(SNiagaraGraphActionWidget, InData)
```

<a id="sym-400268"></a>

## SNiagaraParameterMenu::GetSearchBox

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 110 · function

```
TSharedPtr<SEditableTextBox> SNiagaraParameterMenu::GetSearchBox()
```

Возвращает результат GraphMenu->GetFilterTextBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает GraphMenu->GetFilterTextBox()
```

<a id="sym-400269"></a>

## SNiagaraParameterMenu::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 115 · function

```
void SNiagaraParameterMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 115–130

```
117 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::Direct || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
119   Цикл — for (int32 ActionIndex = 0; ActionIndex < SelectedActions.Num(); ActionIndex++)
121     Объявляет — TSharedPtr<FNiagaraMenuAction> CurrentAction = StaticCastSharedPtr<FNiagaraMenuAction>(SelectedActions[ActionIndex]);
123     Если (CurrentAction.IsValid())
125       Вызывает FSlateApplication::Get().DismissAllMenus()
126       Вызывает CurrentAction->ExecuteAction()
```

<a id="sym-400270"></a>

## SNiagaraParameterMenu::CreateCustomActionExpander

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 132 · function

```
TSharedRef<SExpanderArrow> SNiagaraParameterMenu::CreateCustomActionExpander(const struct FCustomExpanderData & ActionMenuData)
```

Возвращает результат SNew с аргументами SNiagaraActionMenuExpander, ActionMenuData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает SNew(SNiagaraActionMenuExpander, ActionMenuData)
```

<a id="sym-400271"></a>

## SNiagaraParameterMenu::IsStaticSwitchParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 137 · function

```
bool SNiagaraParameterMenu::IsStaticSwitchParameter(const FNiagaraVariable & Variable,const TArray<UNiagaraGraph * > & Graphs)
```

AST · строки 137–148

```
139 Перебор — for (const UNiagaraGraph* Graph : Graphs)
141   Объявляет — TArray<FNiagaraVariable> SwitchInputs = Graph->FindStaticSwitchInputs();
142   Если (SwitchInputs.Contains(Variable))
144     Возвращает true
147 Возвращает false
```

<a id="sym-400272"></a>

## SNiagaraParameterMenu::GetNamespaceCategoryText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 150 · function

```
FText SNiagaraParameterMenu::GetNamespaceCategoryText(const FNiagaraNamespaceMetadata & NamespaceMetaData)
```

AST · строки 150–153

```
152 Возвращает NamespaceMetaData.DisplayNameLong.IsEmptyOrWhitespace() == false ? NamespaceMetaData.DisplayNameLong : NamespaceMetaData.DisplayName
```

<a id="sym-400273"></a>

## SNiagaraParameterMenu::GetNamespaceCategoryText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 155 · function

```
FText SNiagaraParameterMenu::GetNamespaceCategoryText(const FGuid & NamespaceId)
```

AST · строки 155–159

```
157 Объявляет — const FNiagaraNamespaceMetadata NamespaceMetaData = FNiagaraEditorUtilities::GetNamespaceMetaDataForId(NamespaceId);
158 Возвращает GetNamespaceCategoryText(NamespaceMetaData)
```

<a id="sym-400274"></a>

## SNiagaraAddParameterFromPanelMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 166 · function

```
void SNiagaraAddParameterFromPanelMenu::Construct(const FArguments & InArgs)
```

AST · строки 166–192

```
168 Записывает в this->OnSpecificParameterRequested значение InArgs._OnSpecificParameterRequested
169 Записывает в this->OnNewParameterRequested значение InArgs._OnNewParameterRequested
170 Записывает в this->OnAddScriptVar значение InArgs._OnAddScriptVar
171 Записывает в this->OnAllowMakeType значение InArgs._OnAllowMakeType
172 Записывает в this->OnAddParameterDefinitions значение InArgs._OnAddParameterDefinitions
174 Записывает в this->Graphs значение InArgs._Graphs
175 Записывает в this->AvailableParameterDefinitions значение InArgs._AvailableParameterDefinitions
176 Записывает в this->SubscribedParameterDefinitions значение InArgs._SubscribedParameterDefinitions
177 Записывает в this->NamespaceId значение InArgs._NamespaceId
178 Записывает в this->bAllowCreatingNew значение InArgs._AllowCreatingNew
179 Записывает в this->bShowNamespaceCategory значение InArgs._ShowNamespaceCategory
180 Записывает в this->bShowGraphParameters значение InArgs._ShowGraphParameters
181 Записывает в this->bIsParameterReadNode значение InArgs._IsParameterRead
182 Записывает в this->bForceCollectEngineNamespaceParameterActions значение InArgs._ForceCollectEngineNamespaceParameterActions
183 Записывает в this->bCullParameterActionsAlreadyInGraph значение InArgs._CullParameterActionsAlreadyInGraph
184 Записывает в this->AdditionalCulledParameterNames значение InArgs._AdditionalCulledParameterNames
185 Записывает в this->AssignmentNode значение InArgs._AssignmentNode
186 Записывает в this->bOnlyShowParametersInNamespaceId значение NamespaceId.IsValid()
188 Объявляет — SNiagaraParameterMenu::FArguments SuperArgs;
189 Записывает в SuperArgs._AutoExpandMenu значение InArgs._AutoExpandMenu
190 Записывает в SuperArgs._OnGetSectionTitle значение FGetSectionTitle::CreateStatic(&SNiagaraAddParameterFromPanelMenu::GetSectionTitle)
191 Вызывает SNiagaraParameterMenu::Construct(SuperArgs)
```

<a id="sym-400275"></a>

## SNiagaraAddParameterFromPanelMenu::CollectMakeNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 194 · function

```
void SNiagaraAddParameterFromPanelMenu::CollectMakeNew(FNiagaraMenuActionCollector & Collector,const FGuid & InNamespaceId)
```

AST · строки 194–241

```
196 Если (bAllowCreatingNew == false)
198   Завершает вызов без значения
201 Объявляет — TArray<FNiagaraTypeDefinition> SectionTypes;
202 Если (InNamespaceId == FNiagaraEditorGuids::UserNamespaceMetaDataGuid)
204   Вызывает FNiagaraEditorUtilities::GetAllowedUserVariableTypes(SectionTypes)
206 Иначе
206   Если (InNamespaceId == FNiagaraEditorGuids::SystemNamespaceMetaDataGuid)
208     Вызывает FNiagaraEditorUtilities::GetAllowedSystemVariableTypes(SectionTypes)
210   Иначе
210     Если (InNamespaceId == FNiagaraEditorGuids::EmitterNamespaceMetaDataGuid)
212       Вызывает FNiagaraEditorUtilities::GetAllowedEmitterVariableTypes(SectionTypes)
214     Иначе
214       Если (InNamespaceId == FNiagaraEditorGuids::ParticleAttributeNamespaceMetaDataGuid)
216         Вызывает FNiagaraEditorUtilities::GetAllowedParticleVariableTypes(SectionTypes)
218       Иначе
220         Вызывает FNiagaraEditorUtilities::GetAllowedParameterTypes(SectionTypes)
223 Объявляет — TArray<FNiagaraTypeDefinition> TypeDefinitions;
224 Перебор — for (const FNiagaraTypeDefinition& RegisteredType : SectionTypes)
226   Объявляет — bool bAllowType = true;
227   Если (OnAllowMakeType.IsBound())
229     Записывает в bAllowType значение OnAllowMakeType.Execute(RegisteredType)
232   Если (bAllowType)
234     Вызывает TypeDefinitions.Add(RegisteredType)
238 Вызывает AddMakeNewGroup(Collector, TypeDefinitions, InNamespaceId, LOCTEXT("MakeNewCat", "Make New"), 1, bShowNamespaceCategory ? GetNamespaceCategoryText(InNamespaceId).ToString() : FString())
```

<a id="sym-400276"></a>

## SNiagaraAddParameterFromPanelMenu::AddParameterGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 243 · function

```
void SNiagaraAddParameterFromPanelMenu::AddParameterGroup(FNiagaraMenuActionCollector & Collector,TArray<FNiagaraVariable> & Variables,const FGuid & InNamespaceId,const FText & Category,int32 SortOrder)
```

AST · строки 243–284

```
250 Перебор — for (const FNiagaraVariable& Variable : Variables)
252   Объявляет — const FText DisplayName = FText::FromName(Variable.GetName());
253   Объявляет — FText Tooltip = FText::GetEmpty();
255   Если (const UStruct* VariableStruct = Variable.GetType().GetStruct())
257     Записывает в Tooltip значение VariableStruct->GetToolTipText(true)
259   Если (const FNiagaraVariableMetaData* VariableMetaData = FNiagaraConstants::GetConstantMetaData(Variable))
261     Объявляет — FText Text = VariableMetaData->Description;
262     Если (Text.IsEmptyOrWhitespace() == false)
264       Записывает в Tooltip значение Text
268   Объявляет — FText SubCategory = FNiagaraEditorUtilities::GetVariableTypeCategory(Variable);
269   Объявляет — FText FullCategory = SubCategory.IsEmpty() ? Category : FText::Format(FText::FromString("{0}|{1}"), Category, SubCategory);
270   Объявляет — TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction(FullCategory, DisplayName, Tooltip, 0, FText(), FNiagaraMenuAction::FOnExecuteStackAction::CreateSP(this, &SNiagaraAddParameterFromPanelMenu::ParameterSelected, Variable, InNamespaceId)));
272   Вызывает Action->SetParameterVariable(Variable)
274   Если (Variable.IsDataInterface())
276     Если (const UClass* DataInterfaceClass = Variable.GetType().GetClass())
278       Записывает в Action->IsExperimental значение DataInterfaceClass->GetMetaData("DevelopmentStatus") == TEXT("Experimental")
282   Вызывает Collector.AddAction(Action, SortOrder)
```

<a id="sym-400277"></a>

## SNiagaraAddParameterFromPanelMenu::AddMakeNewGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 286 · function

```
void SNiagaraAddParameterFromPanelMenu::AddMakeNewGroup(FNiagaraMenuActionCollector & Collector,TArray<FNiagaraTypeDefinition> & TypeDefinitions,const FGuid & InNamespaceId,const FText & Category,int32 SortOrder,const FString & RootCategory)
```

AST · строки 286–319

```
294 Перебор — for (const FNiagaraTypeDefinition& TypeDefinition : TypeDefinitions)
296   Объявляет — const FText DisplayName = TypeDefinition.GetNameText();
297   Объявляет — FText Tooltip = FText::GetEmpty();
299   Если (const UStruct* VariableStruct = TypeDefinition.GetStruct())
301     Записывает в Tooltip значение VariableStruct->GetToolTipText(true)
304   Объявляет — FText SubCategory = FNiagaraEditorUtilities::GetTypeDefinitionCategory(TypeDefinition);
305   Объявляет — FText FullCategory = UE::Private::ConcatinateCategoriesIfNotEmpty(RootCategory, Category.ToString(), SubCategory.ToString() );
306   Объявляет — TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction(FullCategory, DisplayName, Tooltip, 0, FText(), FNiagaraMenuAction::FOnExecuteStackAction::CreateSP(this, &SNiagaraAddParameterFromPanelMenu::NewParameterSelected, TypeDefinition, InNamespaceId)));
309   Если (TypeDefinition.IsDataInterface())
311     Если (const UClass* DataInterfaceClass = TypeDefinition.GetClass())
313       Записывает в Action->IsExperimental значение DataInterfaceClass->GetMetaData("DevelopmentStatus") == TEXT("Experimental")
317   Вызывает Collector.AddAction(Action, SortOrder)
```

<a id="sym-400278"></a>

## SNiagaraAddParameterFromPanelMenu::CollectParameterCollectionsActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 321 · function

```
void SNiagaraAddParameterFromPanelMenu::CollectParameterCollectionsActions(FNiagaraMenuActionCollector & Collector)
```

AST · строки 321–331

```
324 Объявляет — const FText Category = GetNamespaceCategoryText(FNiagaraEditorGuids::ParameterCollectionNamespaceMetaDataGuid);
325 Объявляет — TArray<UNiagaraParameterCollection*> AvailableParameterCollections;
326 Вызывает FNiagaraEditorUtilities::GetAvailableParameterCollections(AvailableParameterCollections)
327 Перебор — for (UNiagaraParameterCollection* Collection : AvailableParameterCollections)
329   Вызывает AddParameterGroup(Collector, Collection->GetParameters(), FNiagaraEditorGuids::ParameterCollectionNamespaceMetaDataGuid, Category, 10)
```

<a id="sym-400279"></a>

## SNiagaraAddParameterFromPanelMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 333 · function

```
void SNiagaraAddParameterFromPanelMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 333–737

```
335 Объявляет — FNiagaraMenuActionCollector Collector;
336 Объявляет — auto CollectEngineNamespaceParameterActions = [this, &Collector]() { const FNiagaraNamespaceMetadata NamespaceMetaData = FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::EngineNamespaceMetaDataGuid); TArray<FNiagaraVariable> Variables = FNiagaraConstants::GetEngineConstants(); const FText CategoryText = bShowNamespaceCategory ? GetNamespaceCategoryText(NamespaceMetaData) : LOCTEXT("EngineConstantNamespaceCategory", "Add Engine Constant"); AddParameterGroup( Collector, Variables, FNiagaraEditorGuids::EngineNamespaceMetaDataGuid, CategoryText, 4 ); };
348 Объявляет — auto CollectEmitterNamespaceParameterActions = [this, &Collector]() { const FNiagaraNamespaceMetadata NamespaceMetaData = FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::EmitterNamespaceMetaDataGuid); TArray<FNiagaraVariable> Variables = FNiagaraConstants::GetEngineConstants().FilterByPredicate([](const FNiagaraVariable& Var) { return Var.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString); }); const FText CategoryText = bShowNamespaceCategory ? GetNamespaceCategoryText(NamespaceMetaData) : LOCTEXT("EmitterConstantNamespaceCategory", "Add Emitter Constant"); AddParameterGroup( Collector, Variables, FNiagaraEditorGuids::EngineNamespaceMetaDataGuid, CategoryText, 4 ); };
361 Объявляет — TSet<FGuid> ExistingGraphParameterIds;
362 Объявляет — TSet<FName> VisitedParameterNames;
364 Вызывает VisitedParameterNames.Append(AdditionalCulledParameterNames)
365 Объявляет — TArray<FGuid> ExcludedNamespaceIds;
367 Если (!bIsParameterReadNode)
369   Вызывает ExcludedNamespaceIds.Add(FNiagaraEditorGuids::UserNamespaceMetaDataGuid)
370   Вызывает ExcludedNamespaceIds.Add(FNiagaraEditorGuids::EngineNamespaceMetaDataGuid)
371   Вызывает ExcludedNamespaceIds.Add(FNiagaraEditorGuids::ParameterCollectionNamespaceMetaDataGuid)
376 Перебор — for (const UNiagaraGraph* Graph : Graphs)
378   Объявляет — bool IsModule = Graph->FindOutputNode(ENiagaraScriptUsage::Module) != nullptr || Graph->FindOutputNode(ENiagaraScriptUsage::DynamicInput) != nullptr || Graph->FindOutputNode(ENiagaraScriptUsage::Function) != nullptr;
381   Объявляет — UNiagaraScriptSource* Source = Cast<UNiagaraScriptSource>(Graph->GetOuter());
382   Если (Source && IsModule)
384     Объявляет — UNiagaraScript* Script = Cast<UNiagaraScript>(Source->GetOuter());
385     Если (Script)
387       Объявляет — TArray<ENiagaraScriptUsage> Usages = Script->GetLatestScriptData()->GetSupportedUsageContexts();
388       Если (!Usages.Contains(ENiagaraScriptUsage::ParticleEventScript) && !Usages.Contains(ENiagaraScriptUsage::ParticleSpawnScript) && !Usages.Contains(ENiagaraScriptUsage::ParticleUpdateScript))
392         Вызывает ExcludedNamespaceIds.Add(FNiagaraEditorGuids::ParticleAttributeNamespaceMetaDataGuid)
395       Если (bIsParameterReadNode)
397         Если (!Usages.Contains(ENiagaraScriptUsage::SystemSpawnScript) && !Usages.Contains(ENiagaraScriptUsage::SystemUpdateScript))
400           Вызывает ExcludedNamespaceIds.Add(FNiagaraEditorGuids::SystemNamespaceMetaDataGuid)
403         Если (!Usages.Contains(ENiagaraScriptUsage::EmitterSpawnScript) && !Usages.Contains(ENiagaraScriptUsage::EmitterUpdateScript))
406           Вызывает ExcludedNamespaceIds.Add(FNiagaraEditorGuids::EmitterNamespaceMetaDataGuid)
413   Если (bCullParameterActionsAlreadyInGraph)
415     Объявляет — TArray<FGuid> VariableGuids;
416     Вызывает Graph->GetAllScriptVariableGuids(VariableGuids)
417     Вызывает ExistingGraphParameterIds.Append(VariableGuids)
423 Если (NamespaceId == FNiagaraEditorGuids::ParameterCollectionNamespaceMetaDataGuid)
425   Вызывает CollectParameterCollectionsActions(Collector)
428 Иначе
428   Если (NamespaceId == FNiagaraEditorGuids::EngineNamespaceMetaDataGuid)
430     Вызывает CollectEngineNamespaceParameterActions()
433   Иначе
433     Если (NamespaceId == FNiagaraEditorGuids::EmitterNamespaceMetaDataGuid)
435       Вызывает CollectEmitterNamespaceParameterActions()
436       Вызывает CollectMakeNew(Collector, NamespaceId)
439     Иначе
439       Если (NamespaceId == FNiagaraEditorGuids::DataInstanceNamespaceMetaDataGuid && (ExcludedNamespaceIds.Contains(FNiagaraEditorGuids::ParticleAttributeNamespaceMetaDataGuid) == false))
441         Объявляет — TArray<FNiagaraVariable> Variables;
442         Вызывает Variables.Add(SYS_PARAM_INSTANCE_ALIVE)
443         Вызывает AddParameterGroup(Collector, Variables, FNiagaraEditorGuids::DataInstanceNamespaceMetaDataGuid, FText(), 3)
446       Иначе
446         Если (NamespaceId.IsValid() == false && bForceCollectEngineNamespaceParameterActions)
448           Вызывает CollectEngineNamespaceParameterActions()
449           Вызывает CollectMakeNew(Collector, NamespaceId)
452           Объявляет — TArray<FNiagaraVariable> Variables;
453           Вызывает Variables.Add(SYS_PARAM_INSTANCE_ALIVE)
454           Вызывает AddParameterGroup(Collector, Variables, FNiagaraEditorGuids::DataInstanceNamespaceMetaDataGuid, FText(), 3)
458         Иначе
460           Вызывает CollectMakeNew(Collector, NamespaceId)
464 Если (bShowGraphParameters)
466   Перебор — for (const UNiagaraGraph* Graph : Graphs)
468     Объявляет — TMap<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection> ParameterEntries = Graph->GetParameterReferenceMap();
471     Перебор — for (const auto& ParameterEntry : ParameterEntries)
473       Объявляет — const FNiagaraVariable& Parameter = ParameterEntry.Key;
476       Если (Graph->HasVariable(Parameter))
479         Объявляет — TOptional<bool> IsStaticSwitch = Graph->IsStaticSwitch(Parameter);
480         Если (IsStaticSwitch.IsSet() && *IsStaticSwitch)
482           Переходит к следующей итерации — continue;
485         Объявляет — const FName& ParameterName = Parameter.GetName();
486         Если (VisitedParameterNames.Contains(ParameterName) == false)
489           Вызывает VisitedParameterNames.Add(ParameterName)
490           Объявляет — FNiagaraVariable MutableParameter = FNiagaraVariable(Parameter);
491           Объявляет — const FText Category = bShowNamespaceCategory ? GetNamespaceCategoryText(NamespaceId) : LOCTEXT("NiagaraAddExistingParameterMenu", "Add Existing Parameter");
492           Объявляет — const FText DisplayName = FText::FromName(Parameter.GetName());
493           Объявляет — const FText Tooltip = FText::GetEmpty();
494           Объявляет — TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction( Category, DisplayName, Tooltip, 0, FText::GetEmpty(), FNiagaraMenuAction::FOnExecuteStackAction::CreateSP(this, &SNiagaraAddParameterFromPanelMenu::ParameterSelected, MutableParameter)));
497           Вызывает Action->SetParameterVariable(Parameter)
499           Вызывает Collector.AddAction(Action, 3)
500           Переходит к следующей итерации — continue;
505       Объявляет — const FNiagaraParameterHandle ParameterHandle = FNiagaraParameterHandle(Parameter.GetName());
506       Если (ParameterHandle.IsParameterCollectionHandle() || ParameterHandle.IsEngineHandle() || ParameterHandle.IsDataInstanceHandle())
509         Объявляет — const FName& ParameterName = Parameter.GetName();
510         Если (VisitedParameterNames.Contains(ParameterName) == false)
513           Вызывает VisitedParameterNames.Add(ParameterName)
514           Объявляет — FNiagaraVariable MutableParameter = FNiagaraVariable(Parameter);
515           Объявляет — const FText Category = bShowNamespaceCategory ? GetNamespaceCategoryText(NamespaceId) : LOCTEXT("NiagaraAddExistingParameterMenu", "Add Existing Parameter");
516           Объявляет — const FText DisplayName = FText::FromName(Parameter.GetName());
517           Объявляет — const FText Tooltip = FText::GetEmpty();
518           Объявляет — TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction( Category, DisplayName, Tooltip, 0, FText::GetEmpty(), FNiagaraMenuAction::FOnExecuteStackAction::CreateSP(this, &SNiagaraAddParameterFromPanelMenu::ParameterSelected, MutableParameter)));
521           Вызывает Action->SetParameterVariable(Parameter)
523           Вызывает Collector.AddAction(Action, 3)
524           Переходит к следующей итерации — continue;
532 Перебор — for (UNiagaraParameterDefinitions* ParameterDefinitions : AvailableParameterDefinitions)
534   Объявляет — bool bTopLevelCategory = ParameterDefinitions->GetIsPromotedToTopInAddMenus();
535   Объявляет — const FText Category = bTopLevelCategory ? FText::FromString(*ParameterDefinitions->GetName()) : FText();
536   Перебор — for (const UNiagaraScriptVariable* ScriptVar : ParameterDefinitions->GetParametersConst())
539     Если (bOnlyShowParametersInNamespaceId && FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(ScriptVar->Variable.GetName()).GetGuid() != NamespaceId)
541       Переходит к следующей итерации — continue;
545     Объявляет — const FGuid& ScriptVarId = ScriptVar->Metadata.GetVariableGuid();
546     Если (bCullParameterActionsAlreadyInGraph && ExistingGraphParameterIds.Contains(ScriptVarId))
548       Переходит к следующей итерации — continue;
550     Иначе
550       Если (VisitedParameterNames.Contains(ScriptVar->Variable.GetName()))
552         Переходит к следующей итерации — continue;
555     Объявляет — const FText DisplayName = FText::FromName(ScriptVar->Variable.GetName());
556     Объявляет — const FText& Tooltip = ScriptVar->Metadata.Description;
557     Объявляет — TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction( Category, DisplayName, Tooltip, 0, FText::GetEmpty(), FNiagaraMenuAction::FOnExecuteStackAction::CreateSP(this, &SNiagaraAddParameterFromPanelMenu::ScriptVarFromParameterDefinitionsSelected, ScriptVar, ParameterDefinitions)));
560     Вызывает Action->SetParameterVariable(ScriptVar->Variable)
562     Если (bTopLevelCategory)
564       Вызывает Collector.AddAction(Action, ParameterDefinitions->GetMenuSortOrder())
566     Иначе
568       Вызывает Action->SetSectionId(1)
569       Вызывает Collector.AddAction(Action, ParameterDefinitions->GetMenuSortOrder())
575 Если (AssignmentNode != nullptr)
578   Объявляет — UNiagaraNodeOutput* OutputNode = FNiagaraStackGraphUtilities::GetEmitterOutputNodeForStackNode(*AssignmentNode);
579   Объявляет — UNiagaraSystem* OwningSystem = AssignmentNode->GetTypedOuter<UNiagaraSystem>();
580   Если (OwningSystem == nullptr)
582     Завершает вызов без значения
585   Объявляет — UNiagaraSystemEditorData* OwningSystemEditorData = Cast<UNiagaraSystemEditorData>(OwningSystem->GetEditorData());
586   Если (OwningSystemEditorData == nullptr)
588     Завершает вызов без значения
591   Объявляет — bool bOwningSystemIsPlaceholder = OwningSystemEditorData->GetOwningSystemIsPlaceholder();
592   Объявляет — TOptional<FName> StackContextOverride = OutputNode->GetStackContextOverride();
595   Объявляет — TArray<FNiagaraVariable> AvailableParameters;
596   Объявляет — TArray<FName> CustomIterationNamespaces;
597   Объявляет — TArray<FNiagaraParameterMapHistory> Histories = UNiagaraNodeParameterMapBase::GetParameterMaps(OutputNode->GetNiagaraGraph());
598   Перебор — for (FNiagaraParameterMapHistory& History : Histories)
600     Цикл — for (int32 VarIdx = 0; VarIdx < History.Variables.Num(); VarIdx++)
602       Объявляет — FNiagaraVariable& Variable = History.Variables[VarIdx];
603       Если (StackContextOverride.IsSet() && StackContextOverride.GetValue() != NAME_None && Variable.IsInNameSpace(StackContextOverride.GetValue()))
605         Вызывает AvailableParameters.AddUnique(Variable)
607       Иначе
607         Если (History.IsPrimaryDataSetOutput(Variable, OutputNode->GetUsage()))
609           Вызывает AvailableParameters.AddUnique(Variable)
613     Перебор — for (const FName& Namespace : History.IterationNamespaceOverridesEncountered)
615       Вызывает CustomIterationNamespaces.AddUnique(Namespace)
620   Объявляет — auto VariableIsStrictlyInNamespace = [](const FNiagaraVariable& Var, const FName& Namespace)->bool { FName OutName; const TArray<FName> Namespaces = FNiagaraEditorUtilities::DecomposeVariableNamespace(Var.GetName(), OutName); if (Namespaces.Num() == 1 && Namespaces[0] == Namespace) { return true; } return false; };
630   Объявляет — auto AddAvailableParametersForNamespace = [&AvailableParameters, &OutputNode, &OwningSystem, &VariableIsStrictlyInNamespace](const FName& Namespace) { for (const TPair<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection>& Entry : OutputNode->GetNiagaraGraph()->GetParameterReferenceMap()) { // Pick up any params in the target namespace. if (VariableIsStrictlyInNamespace(Entry.Key, Namespace)) { AvailableParameters.AddUnique(Entry.Key); } } TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = TNiagaraViewModelManager<UNiagaraSystem, FNiagaraSystemViewModel>::GetExistingViewModelForObject(OwningSystem); if (SystemViewModel.IsValid()) { for (const UNiagaraScriptVariable* EditorOnlyScriptVar : SystemViewModel->GetEditorOnlyParametersAdapter()->GetParameters()) { const FNiagaraVariable& EditorOnlyParameter = EditorOnlyScriptVar->Variable; if (VariableIsStrictlyInNamespace(EditorOnlyParameter, Namespace)) { AvailableParameters.AddUnique(EditorOnlyParameter); } } } };
654   Объявляет — TOptional<FName> UsageNamespace = FNiagaraStackGraphUtilities::GetNamespaceForOutputNode(OutputNode);
655   Если (UsageNamespace.IsSet())
657     Вызывает AddAvailableParametersForNamespace(UsageNamespace.GetValue())
659   Вызывает AddAvailableParametersForNamespace(FNiagaraConstants::TransientNamespace)
663   Объявляет — TArray<FName> AvailableWriteNamespaces;
664   Вызывает FNiagaraStackGraphUtilities::GetNamespacesForNewWriteParameters( bOwningSystemIsPlaceholder ? FNiagaraStackGraphUtilities::EStackEditContext::Emitter : FNiagaraStackGraphUtilities::EStackEditContext::System, OutputNode->GetUsage(), StackContextOverride, AvailableWriteNamespaces)
668   Объявляет — TArray<FName> ExclusionList;
669   Перебор — for (const FName& IterationNamespace : CustomIterationNamespaces)
671     Объявляет — FNiagaraVariableBase TempVar(FNiagaraTypeDefinition::GetFloatDef(), IterationNamespace);
672     Перебор — for (const FName& AvailableWriteNamespace : AvailableWriteNamespaces)
674       Если (TempVar.IsInNameSpace(AvailableWriteNamespace))
676         Если (!StackContextOverride.IsSet() || (StackContextOverride.IsSet() && IterationNamespace != StackContextOverride.GetValue()))
677           Вызывает ExclusionList.AddUnique(IterationNamespace)
683   Перебор — for (const FNiagaraVariable& AvailableParameter : AvailableParameters)
685     Объявляет — bool bFound = false;
687     Перебор — for (const FName& AvailableWriteNamespace : AvailableWriteNamespaces)
689       Если (AvailableParameter.IsInNameSpace(AvailableWriteNamespace))
691         Записывает в bFound значение true
692         Выходит из ближайшего цикла или switch — break;
696     Если (!bFound)
698       Переходит к следующей итерации — continue;
702     Записывает в bFound значение false
703     Перебор — for (const FName& ExcludedNamespace : ExclusionList)
705       Если (AvailableParameter.IsInNameSpace(ExcludedNamespace))
707         Записывает в bFound значение true
708         Выходит из ближайшего цикла или switch — break;
712     Если (bFound)
714       Переходит к следующей итерации — continue;
718     Объявляет — const FName& ParameterName = AvailableParameter.GetName();
719     Если (VisitedParameterNames.Contains(ParameterName) == false)
722       Вызывает VisitedParameterNames.Add(ParameterName)
723       Объявляет — const FText Category = LOCTEXT("ModuleSetCategory", "Set Specific Parameters");
724       Объявляет — const FText DisplayName = FText::FromName(AvailableParameter.GetName());
725       Объявляет — const FText VarDesc = FNiagaraConstants::GetAttributeDescription(AvailableParameter);
726       Объявляет — const FText Tooltip = FText::Format(LOCTEXT("SetFunctionPopupTooltip", "Description: Set the parameter {0}. {1}"), DisplayName, VarDesc);
727       Объявляет — TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction( Category, DisplayName, Tooltip, 0, FText::GetEmpty(), FNiagaraMenuAction::FOnExecuteStackAction::CreateSP(this, &SNiagaraAddParameterFromPanelMenu::ParameterSelected, AvailableParameter)));
730       Вызывает Action->SetParameterVariable(AvailableParameter)
731       Вызывает Collector.AddAction(Action, 3)
736 Вызывает Collector.AddAllActionsTo(OutAllActions)
```

<a id="sym-400280"></a>

## SNiagaraAddParameterFromPanelMenu::CollectAllActions::__anonfb35380f0202

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 336 · function

```
SNiagaraAddParameterFromPanelMenu::CollectAllActions::__anonfb35380f0202()
```

Лямбда AST · строки 336–347

```
336 Захват лямбды — [this, &Collector]
337 Объявляет — const FNiagaraNamespaceMetadata NamespaceMetaData = FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::EngineNamespaceMetaDataGuid);
338 Объявляет — TArray<FNiagaraVariable> Variables = FNiagaraConstants::GetEngineConstants();
339 Объявляет — const FText CategoryText = bShowNamespaceCategory ? GetNamespaceCategoryText(NamespaceMetaData) : LOCTEXT("EngineConstantNamespaceCategory", "Add Engine Constant");
340 Вызывает AddParameterGroup( Collector, Variables, FNiagaraEditorGuids::EngineNamespaceMetaDataGuid, CategoryText, 4 )
```

<a id="sym-400281"></a>

## SNiagaraAddParameterFromPanelMenu::CollectAllActions::__anonfb35380f0302

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 348 · function

```
SNiagaraAddParameterFromPanelMenu::CollectAllActions::__anonfb35380f0302()
```

Лямбда AST · строки 348–359

```
348 Захват лямбды — [this, &Collector]
349 Объявляет — const FNiagaraNamespaceMetadata NamespaceMetaData = FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::EmitterNamespaceMetaDataGuid);
350 Объявляет — TArray<FNiagaraVariable> Variables = FNiagaraConstants::GetEngineConstants().FilterByPredicate([](const FNiagaraVariable& Var) { return Var.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString); });
351 Объявляет — const FText CategoryText = bShowNamespaceCategory ? GetNamespaceCategoryText(NamespaceMetaData) : LOCTEXT("EmitterConstantNamespaceCategory", "Add Emitter Constant");
352 Вызывает AddParameterGroup( Collector, Variables, FNiagaraEditorGuids::EngineNamespaceMetaDataGuid, CategoryText, 4 )
```

<a id="sym-400282"></a>

## SNiagaraAddParameterFromPanelMenu::CollectAllActions::__anonfb35380f0302::__anonfb35380f0402

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 350 · function

```
SNiagaraAddParameterFromPanelMenu::CollectAllActions::__anonfb35380f0302::__anonfb35380f0402(const FNiagaraVariable& Var)
```

Лямбда AST · строки 350–350

```
350 Захват лямбды — []
350 Возвращает Var.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString)
```

<a id="sym-400283"></a>

## SNiagaraAddParameterFromPanelMenu::CollectAllActions::__anonfb35380f0502

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 620 · function

```
bool SNiagaraAddParameterFromPanelMenu::CollectAllActions::__anonfb35380f0502(const FNiagaraVariable& Var, const FName& Namespace)
```

Лямбда AST · строки 620–628

```
620 Захват лямбды — []
621 Объявляет — FName OutName;
622 Объявляет — const TArray<FName> Namespaces = FNiagaraEditorUtilities::DecomposeVariableNamespace(Var.GetName(), OutName);
623 Если (Namespaces.Num() == 1 && Namespaces[0] == Namespace)
625   Возвращает true
627 Возвращает false
```

<a id="sym-400284"></a>

## SNiagaraAddParameterFromPanelMenu::CollectAllActions::__anonfb35380f0602

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 630 · function

```
SNiagaraAddParameterFromPanelMenu::CollectAllActions::__anonfb35380f0602(const FName& Namespace)
```

Лямбда AST · строки 630–652

```
630 Захват лямбды — [&AvailableParameters, &OutputNode, &OwningSystem, &VariableIsStrictlyInNamespace]
631 Перебор — for (const TPair<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection>& Entry : OutputNode->GetNiagaraGraph()->GetParameterReferenceMap())
634   Если (VariableIsStrictlyInNamespace(Entry.Key, Namespace))
636     Вызывает AvailableParameters.AddUnique(Entry.Key)
640 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = TNiagaraViewModelManager<UNiagaraSystem, FNiagaraSystemViewModel>::GetExistingViewModelForObject(OwningSystem);
641 Если (SystemViewModel.IsValid())
643   Перебор — for (const UNiagaraScriptVariable* EditorOnlyScriptVar : SystemViewModel->GetEditorOnlyParametersAdapter()->GetParameters())
645     Объявляет — const FNiagaraVariable& EditorOnlyParameter = EditorOnlyScriptVar->Variable;
646     Если (VariableIsStrictlyInNamespace(EditorOnlyParameter, Namespace))
648       Вызывает AvailableParameters.AddUnique(EditorOnlyParameter)
```

<a id="sym-400285"></a>

## SNiagaraAddParameterFromPanelMenu::ParameterSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 739 · function

```
void SNiagaraAddParameterFromPanelMenu::ParameterSelected(FNiagaraVariable NewVariable,const FGuid InNamespaceId)
```

Передаёт управление OnSpecificParameterRequested.ExecuteIfBound с аргументами NewVariable. Сам вызов записан как отдельная инструкция.

AST · строки 739–742

```
741 Вызывает OnSpecificParameterRequested.ExecuteIfBound(NewVariable)
```

<a id="sym-400286"></a>

## SNiagaraAddParameterFromPanelMenu::NewParameterSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 744 · function

```
void SNiagaraAddParameterFromPanelMenu::NewParameterSelected(FNiagaraTypeDefinition NewParameterType,const FGuid InNamespaceId)
```

AST · строки 744–799

```
746 Объявляет — auto GetNamespaceMetaData = [this, &InNamespaceId]()->const FNiagaraNamespaceMetadata { if (InNamespaceId.IsValid() == false) { if (bIsParameterReadNode) // Map Get { return FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::ModuleNamespaceMetaDataGuid); } else // Map Set { return FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::ModuleLocalNamespaceMetaDataGuid); } } return FNiagaraEditorUtilities::GetNamespaceMetaDataForId(InNamespaceId); };
762 Объявляет — FString TypeDisplayName;
763 Если (NewParameterType.GetEnum() != nullptr)
765   Записывает в TypeDisplayName значение ((UField*)NewParameterType.GetEnum())->GetDisplayNameText().ToString()
767 Иначе
767   Если (NewParameterType.GetStruct() != nullptr)
769     Записывает в TypeDisplayName значение NewParameterType.GetNameText().ToString()
771   Иначе
771     Если (NewParameterType.GetClass() != nullptr)
773       Записывает в TypeDisplayName значение NewParameterType.GetClass()->GetDisplayNameText().ToString()
776 Объявляет — const FString NewVariableDefaultName = TypeDisplayName.IsEmpty() ? TEXT("New Variable") : TypeDisplayName;
780 Объявляет — TArray<FString> NameParts;
782 Объявляет — const FNiagaraNamespaceMetadata NamespaceMetaData = GetNamespaceMetaData();
783 Вызывает checkf(NamespaceMetaData.IsValid(), TEXT("Failed to get valid namespace metadata when creating unique name for parameter menu add parameter action!"))
784 Перебор — for (const FName Namespace : NamespaceMetaData.Namespaces)
786   Вызывает NameParts.Add(Namespace.ToString())
789 Если (NamespaceMetaData.RequiredNamespaceModifier != NAME_None)
791   Вызывает NameParts.Add(NamespaceMetaData.RequiredNamespaceModifier.ToString())
794 Вызывает NameParts.Add(NewVariableDefaultName)
795 Объявляет — const FString ResultName = FString::Join(NameParts, TEXT("."));
797 Объявляет — FNiagaraVariable NewVariable(NewParameterType, FName(ResultName));
798 Вызывает OnNewParameterRequested.ExecuteIfBound(NewVariable)
```

<a id="sym-400287"></a>

## SNiagaraAddParameterFromPanelMenu::NewParameterSelected::__anonfb35380f0702

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 747 · function

```
const FNiagaraNamespaceMetadata SNiagaraAddParameterFromPanelMenu::NewParameterSelected::__anonfb35380f0702()
```

Лямбда AST · строки 747–760

```
746 Захват лямбды — [this, &InNamespaceId]
748 Если (InNamespaceId.IsValid() == false)
750   Если (bIsParameterReadNode)
752     Возвращает FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::ModuleNamespaceMetaDataGuid)
754   Иначе
756     Возвращает FNiagaraEditorUtilities::GetNamespaceMetaDataForId(FNiagaraEditorGuids::ModuleLocalNamespaceMetaDataGuid)
759 Возвращает FNiagaraEditorUtilities::GetNamespaceMetaDataForId(InNamespaceId)
```

<a id="sym-400288"></a>

## SNiagaraAddParameterFromPanelMenu::ParameterSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 801 · function

```
void SNiagaraAddParameterFromPanelMenu::ParameterSelected(FNiagaraVariable NewVariable)
```

AST · строки 801–804

```
803 Вызывает ParameterSelected(NewVariable, FGuid())
```

<a id="sym-400289"></a>

## SNiagaraAddParameterFromPanelMenu::ScriptVarFromParameterDefinitionsSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 806 · function

```
void SNiagaraAddParameterFromPanelMenu::ScriptVarFromParameterDefinitionsSelected(const UNiagaraScriptVariable * NewScriptVar,UNiagaraParameterDefinitions * SourceParameterDefinitions)
```

AST · строки 806–817

```
809 Объявляет — const FGuid& SourceParameterDefinitionsId = SourceParameterDefinitions->GetDefinitionsUniqueId();
810 Если (SubscribedParameterDefinitions.ContainsByPredicate([SourceParameterDefinitionsId](const UNiagaraParameterDefinitions* ParameterDefinitions){ return ParameterDefinitions->GetDefinitionsUniqueId() == SourceParameterDefinitionsId; }) == false)
812   Вызывает OnAddParameterDefinitions.ExecuteIfBound(SourceParameterDefinitions)
816 Вызывает OnAddScriptVar.ExecuteIfBound(NewScriptVar)
```

<a id="sym-400290"></a>

## SNiagaraAddParameterFromPanelMenu::ScriptVarFromParameterDefinitionsSelected::__anonfb35380f0802

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 810 · function

```
SNiagaraAddParameterFromPanelMenu::ScriptVarFromParameterDefinitionsSelected::__anonfb35380f0802(const UNiagaraParameterDefinitions* ParameterDefinitions)
```

Лямбда AST · строки 810–810

```
810 Захват лямбды — [SourceParameterDefinitionsId]
810 Возвращает ParameterDefinitions->GetDefinitionsUniqueId() == SourceParameterDefinitionsId
```

<a id="sym-400291"></a>

## SNiagaraAddParameterFromPanelMenu::GetAllGraphParameterNames

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 819 · function

```
TSet<FName> SNiagaraAddParameterFromPanelMenu::GetAllGraphParameterNames() const
```

AST · строки 819–833

```
821 Объявляет — TSet<FName> VisitedParameterNames;
822 Перебор — for (const UNiagaraGraph* Graph : Graphs)
824   Объявляет — const TMap<FNiagaraVariable, FNiagaraGraphParameterReferenceCollection> ParameterEntries = Graph->GetParameterReferenceMap();
827   Перебор — for (const auto& ParameterEntry : ParameterEntries)
829     Вызывает VisitedParameterNames.Add(ParameterEntry.Key.GetName())
832 Возвращает VisitedParameterNames
```

<a id="sym-400292"></a>

## SNiagaraAddParameterFromPanelMenu::GetSectionTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 835 · function

```
FText SNiagaraAddParameterFromPanelMenu::GetSectionTitle(int32 SectionId)
```

AST · строки 835–843

```
837 Если (SectionId != 1)
839   Вызывает ensureMsgf(false, TEXT("Encountered SectionId that was not \"1\"! Update formatting rules!"))
840   Возвращает FText()
842 Возвращает LOCTEXT("ParameterDefinitionsSection", "Parameter Definitions")
```

<a id="sym-400293"></a>

## SNiagaraAddParameterFromPinMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 849 · function

```
void SNiagaraAddParameterFromPinMenu::Construct(const FArguments & InArgs)
```

AST · строки 849–858

```
851 Записывает в this->NiagaraNode значение InArgs._NiagaraNode
852 Записывает в this->AddPin значение InArgs._AddPin
853 Записывает в this->bIsParameterReadNode значение AddPin->Direction == EEdGraphPinDirection::EGPD_Input ? false : true
855 Объявляет — SNiagaraParameterMenu::FArguments SuperArgs;
856 Записывает в SuperArgs._AutoExpandMenu значение InArgs._AutoExpandMenu
857 Вызывает SNiagaraParameterMenu::Construct(SuperArgs)
```

<a id="sym-400294"></a>

## SNiagaraAddParameterFromPinMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 861 · function

```
void SNiagaraAddParameterFromPinMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 861–895

```
863 Объявляет — FNiagaraMenuActionCollector Collector;
866 Вызывает NiagaraNode->CollectAddPinActions(Collector, AddPin)
868 Объявляет — TArray<FNiagaraTypeDefinition> Types;
869 Вызывает FNiagaraEditorUtilities::GetAllowedParameterTypes(Types)
870 Вызывает Types.Sort([](const FNiagaraTypeDefinition& A, const FNiagaraTypeDefinition& B) { return (A.GetNameText().ToLower().ToString() < B.GetNameText().ToLower().ToString()); })
872 Перебор — for (const FNiagaraTypeDefinition& RegisteredType : Types)
874   Объявляет — bool bAllowType = false;
875   Записывает в bAllowType значение NiagaraNode->AllowNiagaraTypeForAddPin(RegisteredType, bIsParameterReadNode ? EEdGraphPinDirection::EGPD_Output : EEdGraphPinDirection::EGPD_Input)
877   Если (bAllowType)
879     Объявляет — FNiagaraVariable Var(RegisteredType, FName(*RegisteredType.GetName()));
880     Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(Var)
882     Объявляет — FText Category = FNiagaraEditorUtilities::GetVariableTypeCategory(Var);
883     Объявляет — const FText DisplayName = RegisteredType.GetNameText();
884     Объявляет — const FText Tooltip = FText::Format(LOCTEXT("AddButtonTypeEntryToolTipFormat", "Add a new {0} pin"), RegisteredType.GetNameText());
885     Объявляет — const UEdGraphPin* ConstAddPin = AddPin;
886     Объявляет — TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction( Category, DisplayName, Tooltip, 0, FText::GetEmpty(), FNiagaraMenuAction::FOnExecuteStackAction::CreateUObject(NiagaraNode, &UNiagaraNodeWithDynamicPins::AddParameter, Var, ConstAddPin->Direction)));
890     Вызывает Collector.AddAction(Action, 0)
894 Вызывает Collector.AddAllActionsTo(OutAllActions)
```

<a id="sym-400295"></a>

## SNiagaraAddParameterFromPinMenu::CollectAllActions::__anonfb35380f0902

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 870 · function

```
SNiagaraAddParameterFromPinMenu::CollectAllActions::__anonfb35380f0902(const FNiagaraTypeDefinition& A, const FNiagaraTypeDefinition& B)
```

Лямбда AST · строки 870–870

```
870 Захват лямбды — []
870 Возвращает (A.GetNameText().ToLower().ToString() < B.GetNameText().ToLower().ToString())
```

<a id="sym-400296"></a>

## SNiagaraChangePinTypeMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 901 · function

```
void SNiagaraChangePinTypeMenu::Construct(const FArguments & InArgs)
```

AST · строки 901–909

```
903 Вызывает checkf(InArgs._PinToModify != nullptr, TEXT("Tried to construct change pin type menu without valid pin ptr!"))
904 Записывает в this->PinToModify значение InArgs._PinToModify
906 Объявляет — SNiagaraParameterMenu::FArguments SuperArgs;
907 Записывает в SuperArgs._AutoExpandMenu значение InArgs._AutoExpandMenu
908 Вызывает SNiagaraParameterMenu::Construct(SuperArgs)
```

<a id="sym-400297"></a>

## SNiagaraChangePinTypeMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 911 · function

```
void SNiagaraChangePinTypeMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 911–942

```
913 Объявляет — FNiagaraMenuActionCollector Collector;
914 Объявляет — UNiagaraNode* Node = Cast<UNiagaraNode>(PinToModify->GetOwningNode());
915 Вызывает checkf(Node, TEXT("Niagara node pin did not have a valid outer node!"))
917 Объявляет — TArray<FNiagaraTypeDefinition> Types;
918 Вызывает FNiagaraEditorUtilities::GetAllowedParameterTypes(Types)
919 Вызывает Types.Sort([](const FNiagaraTypeDefinition& A, const FNiagaraTypeDefinition& B) { return (A.GetNameText().ToLower().ToString() < B.GetNameText().ToLower().ToString()); })
921 Перебор — for (const FNiagaraTypeDefinition& RegisteredType : Types)
923   Объявляет — const bool bAllowType = Node->AllowNiagaraTypeForPinTypeChange(RegisteredType, PinToModify);
925   Если (bAllowType)
927     Объявляет — FNiagaraVariable Var(RegisteredType, FName(*RegisteredType.GetName()));
928     Вызывает FNiagaraEditorUtilities::ResetVariableToDefaultValue(Var)
930     Объявляет — FText Category = FNiagaraEditorUtilities::GetVariableTypeCategory(Var);
931     Объявляет — const FText DisplayName = RegisteredType.GetNameText();
932     Объявляет — const FText Tooltip = FText::Format(LOCTEXT("ChangeSelectorTypeEntryToolTipFormat", "Change to {0} pin"), RegisteredType.GetNameText());
933     Объявляет — TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction( Category, DisplayName, Tooltip, 0, FText::GetEmpty(), FNiagaraMenuAction::FOnExecuteStackAction::CreateUObject(Node, &UNiagaraNode::RequestNewPinType, PinToModify, RegisteredType)));
937     Вызывает Collector.AddAction(Action, 0)
941 Вызывает Collector.AddAllActionsTo(OutAllActions)
```

<a id="sym-400298"></a>

## SNiagaraChangePinTypeMenu::CollectAllActions::__anonfb35380f0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 919 · function

```
SNiagaraChangePinTypeMenu::CollectAllActions::__anonfb35380f0a02(const FNiagaraTypeDefinition& A, const FNiagaraTypeDefinition& B)
```

Лямбда AST · строки 919–919

```
919 Захват лямбды — []
919 Возвращает (A.GetNameText().ToLower().ToString() < B.GetNameText().ToLower().ToString())
```

<a id="sym-400299"></a>

## SNiagaraFunctionSpecifierNDCVariablesMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 948 · function

```
void SNiagaraFunctionSpecifierNDCVariablesMenu::Construct(const FArguments & InArgs)
```

AST · строки 948–957

```
950 Вызывает checkf(InArgs._Owner != nullptr, TEXT("Tried to construct NDC Variable menu without an owner."))
951 Записывает в Owner значение InArgs._Owner
952 Записывает в AllowedTypes значение InArgs._AllowedTypes
954 Объявляет — SNiagaraParameterMenu::FArguments SuperArgs;
955 Записывает в SuperArgs._AutoExpandMenu значение InArgs._AutoExpandMenu
956 Вызывает SNiagaraParameterMenu::Construct(SuperArgs)
```

<a id="sym-400300"></a>

## SNiagaraFunctionSpecifierNDCVariablesMenu::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 959 · function

```
void SNiagaraFunctionSpecifierNDCVariablesMenu::OnSelectionChanged(FNiagaraVariableBase Var)
```

AST · строки 959–963

```
961 Вызывает check(Owner)
962 Вызывает Owner->OnMenuSelectionChanged(Var)
```

<a id="sym-400301"></a>

## SNiagaraFunctionSpecifierNDCVariablesMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 965 · function

```
void SNiagaraFunctionSpecifierNDCVariablesMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 965–998

```
967 Объявляет — FNiagaraMenuActionCollector Collector;
969 Вызывает UNiagaraDataChannel::ForEachDataChannel([&](UNiagaraDataChannel* DataChannel) { const UNiagaraDataChannelAsset* NDCAsset = DataChannel->GetAsset(); if(NDCAsset) { for (const FNiagaraDataChannelVariable& NDCVar : DataChannel->GetVariables()) { FText Category = FText::FromString(NDCAsset->GetName()); const FText DisplayName = FText::FromName(NDCVar.GetName()); const FText Tooltip = FText::Format(LOCTEXT("SNiagaraFunctionSpecifierNDCVariablesMenu_TooltipFmt", "Variable {0} from Data Channel {1}"), DisplayName, Category); if(AllowedTypes.Num() > 0 && !AllowedTypes.Contains(NDCVar.GetType())) { continue;//This type is not on the allowed list. } TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction( Category, DisplayName, Tooltip, 0, FText::GetEmpty(), FNiagaraMenuAction::FOnExecuteStackAction::CreateRaw(this, &SNiagaraFunctionSpecifierNDCVariablesMenu::OnSelectionChanged, FNiagaraVariableBase(NDCVar)))); //TODO: The base niagara action widget will store this parameter and display this regardless of a change in the NDC variable. //Need to subclass this and have it refresh it's parameter on construction from the NDCVar that matches it's guid. Action->SetParameterVariable(NDCVar); Collector.AddAction(Action, 0); } } })
997 Вызывает Collector.AddAllActionsTo(OutAllActions)
```

<a id="sym-400302"></a>

## SNiagaraFunctionSpecifierNDCVariablesMenu::CollectAllActions::__anonfb35380f0b02

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 970 · function

```
SNiagaraFunctionSpecifierNDCVariablesMenu::CollectAllActions::__anonfb35380f0b02(UNiagaraDataChannel* DataChannel)
```

Лямбда AST · строки 970–995

```
969 Захват лямбды — [&]
971 Объявляет — const UNiagaraDataChannelAsset* NDCAsset = DataChannel->GetAsset();
972 Если (NDCAsset)
974   Перебор — for (const FNiagaraDataChannelVariable& NDCVar : DataChannel->GetVariables())
976     Объявляет — FText Category = FText::FromString(NDCAsset->GetName());
977     Объявляет — const FText DisplayName = FText::FromName(NDCVar.GetName());
978     Объявляет — const FText Tooltip = FText::Format(LOCTEXT("SNiagaraFunctionSpecifierNDCVariablesMenu_TooltipFmt", "Variable {0} from Data Channel {1}"), DisplayName, Category);
980     Если (AllowedTypes.Num() > 0 && !AllowedTypes.Contains(NDCVar.GetType()))
982       Переходит к следующей итерации — continue;
985     Объявляет — TSharedPtr<FNiagaraMenuAction> Action(new FNiagaraMenuAction( Category, DisplayName, Tooltip, 0, FText::GetEmpty(), FNiagaraMenuAction::FOnExecuteStackAction::CreateRaw(this, &SNiagaraFunctionSpecifierNDCVariablesMenu::OnSelectionChanged, FNiagaraVariableBase(NDCVar))));
991     Вызывает Action->SetParameterVariable(NDCVar)
992     Вызывает Collector.AddAction(Action, 0)
```

<a id="sym-400303"></a>

## EncodeVariableAsSpecifiers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 1007 · function

```
void EncodeVariableAsSpecifiers(const FNiagaraVariableBase & Var,UNiagaraNodeFunctionCall * TargetNode)
```

AST · строки 1007–1019

```
1009 Если (TargetNode)
1011   Объявляет — FString TypeStr;
1012   Объявляет — UScriptStruct* TypeStruct = FNiagaraTypeDefinition::StaticStruct();
1013   Объявляет — FNiagaraTypeDefinition TypeDef = Var.GetType();
1014   Вызывает TypeStruct->ExportText(TypeStr, &TypeDef, nullptr, nullptr, PPF_None, nullptr)
1016   Вызывает TargetNode->SetFunctionSpecifier(VarNameSpecifierKey, Var.GetName())
1017   Вызывает TargetNode->SetFunctionSpecifier(VarTypeSpecifierKey, *TypeStr)
```

<a id="sym-400304"></a>

## DecodeVariableAsSpecifiers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 1021 · function

```
FNiagaraVariableBase DecodeVariableAsSpecifiers(UNiagaraNodeFunctionCall * Node)
```

AST · строки 1021–1039

```
1023 Если (Node)
1025   Объявляет — const FName* FuncSpecVarName = Node->FunctionSpecifiers.Find(VarNameSpecifierKey);
1026   Объявляет — const FName* FuncSpecVarType = Node->FunctionSpecifiers.Find(VarTypeSpecifierKey);
1027   Если (FuncSpecVarName && FuncSpecVarType)
1029     Объявляет — FStringOutputDevice ErrorOut;
1030     Объявляет — UScriptStruct* TypeStruct = FNiagaraTypeDefinition::StaticStruct();
1031     Объявляет — FNiagaraTypeDefinition TypeDef;
1032     Если (TypeStruct->ImportText(*FuncSpecVarType->ToString(), &TypeDef, nullptr, PPF_None, &ErrorOut, TypeStruct->GetName(), true))
1034       Возвращает FNiagaraVariableBase(TypeDef, *FuncSpecVarName)
1038 Возвращает FNiagaraVariableBase()
```

<a id="sym-400305"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 1042 · function

```
void SNiagaraFunctionSpecifierNDCVariablesSelector::Construct(const FArguments & InArgs)
```

AST · строки 1042–1083

```
1044 Вызывает checkf(InArgs._WeakNodeToModify != nullptr, TEXT("Tried to construct change pin type menu without valid pin ptr!"))
1045 Записывает в this->WeakNodeToModify значение InArgs._WeakNodeToModify
1046 Записывает в this->AllowedTypes значение InArgs._AllowedTypes
1048 Вызывает GenerateButtonWidget()
1050 Записывает в SelectorButton значение SNew(SComboButton) .ContentPadding(3) .MenuPlacement(MenuPlacement_BelowAnchor) .HasDownArrow(true) .ButtonStyle(FAppStyle::Get(), "Button") .ToolTipText(GetTooltipText()) .OnGetMenuContent(this, &SNiagaraFunctionSpecifierNDCVariablesSelector::GetMenuContent) .ButtonContent() [ ButtonContent.ToSharedRef() ]
1062 Операция — ChildSlot .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .AutoWidth() .Padding(5) [ SNew(STextBlock) .Text(FText::FromName(TEXT("NDC Variable"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .AutoWidth() .Padding(5) [ SelectorButton.ToSharedRef() ] ]
```

<a id="sym-400306"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::OnMenuSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 1085 · function

```
void SNiagaraFunctionSpecifierNDCVariablesSelector::OnMenuSelectionChanged(const FNiagaraVariableBase & Var)
```

AST · строки 1085–1092

```
1087 Если (UNiagaraNodeFunctionCall* NodeToModify = WeakNodeToModify.Get())
1089   Вызывает EncodeVariableAsSpecifiers(Var, NodeToModify)
1090   Вызывает GenerateButtonWidget()
```

<a id="sym-400307"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::GenerateButtonWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 1094 · function

```
void SNiagaraFunctionSpecifierNDCVariablesSelector::GenerateButtonWidget()
```

AST · строки 1094–1142

```
1096 Если (UNiagaraNodeFunctionCall* NodeToModify = WeakNodeToModify.Get())
1098   Объявляет — FNiagaraVariableBase FuncSpecVariable = DecodeVariableAsSpecifiers(NodeToModify);
1099   Объявляет — FText IconToolTip = FuncSpecVariable.GetType().GetNameText();
1100   Объявляет — FSlateBrush const* IconBrush = FuncSpecVariable.GetType().IsStatic() ? FNiagaraEditorStyle::Get().GetBrush(TEXT("NiagaraEditor.StaticIcon")) : FAppStyle::GetBrush(TEXT("Kismet.AllClasses.VariableIcon"));
1101   Объявляет — const FLinearColor TypeColor = UEdGraphSchema_Niagara::GetTypeColor(FuncSpecVariable.GetType());
1102   Объявляет — FSlateColor IconColor = FSlateColor(TypeColor);
1103   Объявляет — FString IconDocLink, IconDocExcerpt;
1104   Объявляет — FSlateBrush const* SecondaryIconBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
1105   Объявляет — FSlateColor SecondaryIconColor = IconColor;
1106   Объявляет — TSharedRef<SWidget> IconWidget = SNew(SScaleBox) [ SNew(SNiagaraIconWidget) .IconToolTip(IconToolTip) .IconBrush(IconBrush) .IconColor(IconColor) .DocLink(IconDocLink) .DocExcerpt(IconDocExcerpt) .SecondaryIconBrush(SecondaryIconBrush) .SecondaryIconColor(SecondaryIconColor) ];
1118   Записывает в ButtonContent значение SNew(SBox) .MinDesiredWidth(150.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .AutoWidth() .Padding(0) [ IconWidget ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .AutoWidth() .Padding(0) [ SNew(STextBlock).Text(FText::FromName(FuncSpecVariable.GetName())) ] ]
1138   Завершает вызов без значения
1141 Записывает в ButtonContent значение SNew(STextBlock).Text(LOCTEXT("NDCVarButtonError","Error"))
```

<a id="sym-400308"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::GetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 1144 · function

```
TSharedRef<SWidget> SNiagaraFunctionSpecifierNDCVariablesSelector::GetMenuContent()
```

AST · строки 1144–1158

```
1146 Объявляет — TSharedRef<SNiagaraFunctionSpecifierNDCVariablesMenu> MenuWidget = SNew(SNiagaraFunctionSpecifierNDCVariablesMenu) .Owner(StaticCastSharedRef<SNiagaraFunctionSpecifierNDCVariablesSelector>(AsShared()).ToSharedPtr()) .AutoExpandMenu(false) .AllowedTypes(AllowedTypes);
1151 Вызывает SelectorButton->SetMenuContentWidgetToFocus(MenuWidget->GetSearchBox())
1152 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(1) [ MenuWidget ]
```

<a id="sym-400309"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.cpp, строка 1160 · function

```
FText SNiagaraFunctionSpecifierNDCVariablesSelector::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "FunctionSpecifierNDCVariableSelectorTooltip", "Select an NDC Variable to use.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1160–1163

```
1162 Возвращает LOCTEXT("FunctionSpecifierNDCVariableSelectorTooltip", "Select an NDC Variable to use.")
```

<a id="sym-400310"></a>

## SNiagaraParameterMenu::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 32 · prototype

```
SNiagaraParameterMenu::DECLARE_DELEGATE_RetVal_OneParam(FText,FGetSectionTitle,int32)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetSectionTitle,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-400311"></a>

## SNiagaraParameterMenu::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 34 · function

```
SNiagaraParameterMenu::SLATE_BEGIN_ARGS(SNiagaraParameterMenu)
```

AST · строки 34–36

```
35 Инициализирует — : _AutoExpandMenu(false)
36 Пустое тело функции.
```

<a id="sym-400312"></a>

## SNiagaraParameterMenu::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 37 · prototype

```
SNiagaraParameterMenu::SLATE_ARGUMENT(bool,AutoExpandMenu)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-400313"></a>

## SNiagaraParameterMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 41 · prototype

```
void SNiagaraParameterMenu::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0401.md#sym-400266)

<a id="sym-400314"></a>

## SNiagaraParameterMenu::GetSearchBox

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 43 · prototype

```
TSharedPtr<SEditableTextBox> SNiagaraParameterMenu::GetSearchBox()
```

[Разбор связанной реализации](symbols-0401.md#sym-400268)

<a id="sym-400315"></a>

## SNiagaraParameterMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 46 · prototype

```
void SNiagaraParameterMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400316"></a>

## SNiagaraParameterMenu::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 47 · prototype

```
void SNiagaraParameterMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0401.md#sym-400269)

<a id="sym-400317"></a>

## SNiagaraParameterMenu::CreateCustomActionExpander

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 49 · prototype

```
TSharedRef<SExpanderArrow> SNiagaraParameterMenu::CreateCustomActionExpander(const struct FCustomExpanderData & ActionMenuData)
```

[Разбор связанной реализации](symbols-0401.md#sym-400270)

<a id="sym-400318"></a>

## SNiagaraParameterMenu::IsStaticSwitchParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 50 · prototype

```
bool SNiagaraParameterMenu::IsStaticSwitchParameter(const FNiagaraVariable & Variable,const TArray<UNiagaraGraph * > & Graphs)
```

[Разбор связанной реализации](symbols-0401.md#sym-400271)

<a id="sym-400319"></a>

## SNiagaraParameterMenu::GetNamespaceCategoryText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 51 · prototype

```
FText SNiagaraParameterMenu::GetNamespaceCategoryText(const FNiagaraNamespaceMetadata & NamespaceMetaData)
```

[Разбор связанной реализации](symbols-0401.md#sym-400272)

<a id="sym-400320"></a>

## SNiagaraParameterMenu::GetNamespaceCategoryText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 52 · prototype

```
FText SNiagaraParameterMenu::GetNamespaceCategoryText(const FGuid & InNamespaceId)
```

[Разбор связанной реализации](symbols-0401.md#sym-400273)

<a id="sym-400321"></a>

## SNiagaraAddParameterFromPanelMenu::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 62 · prototype

```
SNiagaraAddParameterFromPanelMenu::DECLARE_DELEGATE_OneParam(FOnParameterRequested,FNiagaraVariable)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnParameterRequested,FNiagaraVariable). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-400322"></a>

## SNiagaraAddParameterFromPanelMenu::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 63 · prototype

```
SNiagaraAddParameterFromPanelMenu::DECLARE_DELEGATE_OneParam(FOnAddScriptVar,const UNiagaraScriptVariable *)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddScriptVar,const UNiagaraScriptVariable *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-400323"></a>

## SNiagaraAddParameterFromPanelMenu::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 64 · prototype

```
SNiagaraAddParameterFromPanelMenu::DECLARE_DELEGATE_OneParam(FOnAddParameterDefinitions,UNiagaraParameterDefinitions *)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddParameterDefinitions,UNiagaraParameterDefinitions *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-400324"></a>

## SNiagaraAddParameterFromPanelMenu::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 65 · prototype

```
SNiagaraAddParameterFromPanelMenu::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnAllowMakeType,const FNiagaraTypeDefinition &)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnAllowMakeType,const FNiagaraTypeDefinition &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-400325"></a>

## SNiagaraAddParameterFromPanelMenu::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 67 · function

```
SNiagaraAddParameterFromPanelMenu::SLATE_BEGIN_ARGS(SNiagaraAddParameterFromPanelMenu)
```

AST · строки 67–78

```
68 Инициализирует — : _NamespaceId(FGuid()) , _AllowCreatingNew(true) , _ShowNamespaceCategory(true) , _ShowGraphParameters(true) , _AutoExpandMenu(false) , _IsParameterRead(true) , _ForceCollectEngineNamespaceParameterActions(false) , _CullParameterActionsAlreadyInGraph(false) , _AdditionalCulledParameterNames(TSet<FName>()) , _AssignmentNode(nullptr)
78 Пустое тело функции.
```

<a id="sym-400326"></a>

## SNiagaraAddParameterFromPanelMenu::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 80 · prototype

```
SNiagaraAddParameterFromPanelMenu::SLATE_EVENT(FOnParameterRequested,OnSpecificParameterRequested)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
~ Begin Required Events
```

<a id="sym-400327"></a>

## SNiagaraAddParameterFromPanelMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 103 · prototype

```
void SNiagaraAddParameterFromPanelMenu::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0401.md#sym-400274)

<a id="sym-400328"></a>

## SNiagaraAddParameterFromPanelMenu::AddParameterGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 105 · prototype

```
void SNiagaraAddParameterFromPanelMenu::AddParameterGroup(FNiagaraMenuActionCollector & Collector,TArray<FNiagaraVariable> & Variables,const FGuid & InNamespaceId=FGuid (),const FText & Category=FText::GetEmpty (),int32 SortOrder=0)
```

[Разбор связанной реализации](symbols-0401.md#sym-400276)

<a id="sym-400329"></a>

## SNiagaraAddParameterFromPanelMenu::AddMakeNewGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 112 · prototype

```
void SNiagaraAddParameterFromPanelMenu::AddMakeNewGroup(FNiagaraMenuActionCollector & Collector,TArray<FNiagaraTypeDefinition> & TypeDefinitions,const FGuid & InNamespaceId=FGuid (),const FText & Category=FText::GetEmpty (),int32 SortOrder=0,const FString & RootCategory=FString ())
```

[Разбор связанной реализации](symbols-0401.md#sym-400277)

<a id="sym-400330"></a>

## SNiagaraAddParameterFromPanelMenu::CollectParameterCollectionsActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 120 · prototype

```
void SNiagaraAddParameterFromPanelMenu::CollectParameterCollectionsActions(FNiagaraMenuActionCollector & Collector)
```

[Разбор связанной реализации](symbols-0401.md#sym-400278)

<a id="sym-400331"></a>

## SNiagaraAddParameterFromPanelMenu::CollectMakeNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 121 · prototype

```
void SNiagaraAddParameterFromPanelMenu::CollectMakeNew(FNiagaraMenuActionCollector & Collector,const FGuid & InNamespaceId)
```

[Разбор связанной реализации](symbols-0401.md#sym-400275)

<a id="sym-400332"></a>

## SNiagaraAddParameterFromPanelMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 124 · prototype

```
void SNiagaraAddParameterFromPanelMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0401.md#sym-400279)

<a id="sym-400333"></a>

## SNiagaraAddParameterFromPanelMenu::ParameterSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 127 · prototype

```
void SNiagaraAddParameterFromPanelMenu::ParameterSelected(FNiagaraVariable NewVariable)
```

[Разбор связанной реализации](symbols-0401.md#sym-400288)

<a id="sym-400334"></a>

## SNiagaraAddParameterFromPanelMenu::ParameterSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 128 · prototype

```
void SNiagaraAddParameterFromPanelMenu::ParameterSelected(FNiagaraVariable NewVariable,const FGuid InNamespaceId)
```

[Разбор связанной реализации](symbols-0401.md#sym-400285)

<a id="sym-400335"></a>

## SNiagaraAddParameterFromPanelMenu::NewParameterSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 129 · prototype

```
void SNiagaraAddParameterFromPanelMenu::NewParameterSelected(FNiagaraTypeDefinition NewParameterType,const FGuid InNamespaceId)
```

[Разбор связанной реализации](symbols-0401.md#sym-400286)

<a id="sym-400336"></a>

## SNiagaraAddParameterFromPanelMenu::ScriptVarFromParameterDefinitionsSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 131 · prototype

```
void SNiagaraAddParameterFromPanelMenu::ScriptVarFromParameterDefinitionsSelected(const UNiagaraScriptVariable * NewScriptVar,UNiagaraParameterDefinitions * SourceParameterDefinitions)
```

[Разбор связанной реализации](symbols-0401.md#sym-400289)

<a id="sym-400337"></a>

## SNiagaraAddParameterFromPanelMenu::GetAllGraphParameterNames

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 132 · prototype

```
TSet<FName> SNiagaraAddParameterFromPanelMenu::GetAllGraphParameterNames() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400291)

<a id="sym-400338"></a>

## SNiagaraAddParameterFromPanelMenu::GetSectionTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 134 · prototype

```
FText SNiagaraAddParameterFromPanelMenu::GetSectionTitle(int32 SectionId)
```

[Разбор связанной реализации](symbols-0401.md#sym-400292)

<a id="sym-400339"></a>

## SNiagaraAddParameterFromPinMenu::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 170 · function

```
SNiagaraAddParameterFromPinMenu::SLATE_BEGIN_ARGS(SNiagaraAddParameterFromPinMenu)
```

AST · строки 170–172

```
171 Инициализирует — : _AutoExpandMenu(false)
172 Пустое тело функции.
```

<a id="sym-400340"></a>

## SNiagaraAddParameterFromPinMenu::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 174 · prototype

```
SNiagaraAddParameterFromPinMenu::SLATE_ARGUMENT(UNiagaraNodeWithDynamicPins *,NiagaraNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
~ Begin Required Args
```

<a id="sym-400341"></a>

## SNiagaraAddParameterFromPinMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 180 · prototype

```
void SNiagaraAddParameterFromPinMenu::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0401.md#sym-400293)

<a id="sym-400342"></a>

## SNiagaraAddParameterFromPinMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 183 · prototype

```
void SNiagaraAddParameterFromPinMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0401.md#sym-400294)

<a id="sym-400343"></a>

## SNiagaraChangePinTypeMenu::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 196 · function

```
SNiagaraChangePinTypeMenu::SLATE_BEGIN_ARGS(SNiagaraChangePinTypeMenu)
```

AST · строки 196–198

```
197 Инициализирует — : _AutoExpandMenu(false)
198 Пустое тело функции.
```

<a id="sym-400344"></a>

## SNiagaraChangePinTypeMenu::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 200 · prototype

```
SNiagaraChangePinTypeMenu::SLATE_ARGUMENT(UEdGraphPin *,PinToModify)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
~ Begin Required Args
```

<a id="sym-400345"></a>

## SNiagaraChangePinTypeMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 205 · prototype

```
void SNiagaraChangePinTypeMenu::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0401.md#sym-400296)

<a id="sym-400346"></a>

## SNiagaraChangePinTypeMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 208 · prototype

```
void SNiagaraChangePinTypeMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0401.md#sym-400297)

<a id="sym-400347"></a>

## SNiagaraFunctionSpecifierNDCVariablesMenu::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 219 · function

```
SNiagaraFunctionSpecifierNDCVariablesMenu::SLATE_BEGIN_ARGS(SNiagaraFunctionSpecifierNDCVariablesMenu)
```

AST · строки 219–221

```
220 Инициализирует — : _AutoExpandMenu(false)
221 Пустое тело функции.
```

<a id="sym-400348"></a>

## SNiagaraFunctionSpecifierNDCVariablesMenu::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 223 · prototype

```
SNiagaraFunctionSpecifierNDCVariablesMenu::SLATE_ARGUMENT(TSharedPtr<SNiagaraFunctionSpecifierNDCVariablesSelector>,Owner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
~ Begin Required Args
```

<a id="sym-400349"></a>

## SNiagaraFunctionSpecifierNDCVariablesMenu::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 229 · prototype

```
void SNiagaraFunctionSpecifierNDCVariablesMenu::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0401.md#sym-400299)

<a id="sym-400350"></a>

## SNiagaraFunctionSpecifierNDCVariablesMenu::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 231 · prototype

```
void SNiagaraFunctionSpecifierNDCVariablesMenu::OnSelectionChanged(FNiagaraVariableBase Var)
```

[Разбор связанной реализации](symbols-0401.md#sym-400300)

<a id="sym-400351"></a>

## SNiagaraFunctionSpecifierNDCVariablesMenu::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 234 · prototype

```
void SNiagaraFunctionSpecifierNDCVariablesMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0401.md#sym-400301)

<a id="sym-400352"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 243 · function

```
SNiagaraFunctionSpecifierNDCVariablesSelector::SLATE_BEGIN_ARGS(SNiagaraFunctionSpecifierNDCVariablesSelector)
```

AST · строки 243–245

```
244 Инициализирует — : _WeakNodeToModify(nullptr)
245 Пустое тело функции.
```

<a id="sym-400353"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 251 · prototype

```
void SNiagaraFunctionSpecifierNDCVariablesSelector::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0401.md#sym-400305)

<a id="sym-400354"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::OnMenuSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 253 · prototype

```
void SNiagaraFunctionSpecifierNDCVariablesSelector::OnMenuSelectionChanged(const FNiagaraVariableBase & NewSelection)
```

[Разбор связанной реализации](symbols-0401.md#sym-400306)

<a id="sym-400355"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::GetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 256 · prototype

```
TSharedRef<SWidget> SNiagaraFunctionSpecifierNDCVariablesSelector::GetMenuContent()
```

[Разбор связанной реализации](symbols-0401.md#sym-400308)

<a id="sym-400356"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 257 · prototype

```
FText SNiagaraFunctionSpecifierNDCVariablesSelector::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400309)

<a id="sym-400357"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::GetSelectionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 258 · prototype

```
FText SNiagaraFunctionSpecifierNDCVariablesSelector::GetSelectionText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-400358"></a>

## SNiagaraFunctionSpecifierNDCVariablesSelector::GenerateButtonWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterMenu.h, строка 260 · prototype

```
void SNiagaraFunctionSpecifierNDCVariablesSelector::GenerateButtonWidget()
```

[Разбор связанной реализации](symbols-0401.md#sym-400307)

<a id="sym-400359"></a>

## SNiagaraParameterName::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 28 · prototype

```
SNiagaraParameterName::DECLARE_DELEGATE_OneParam(FOnNameChanged,FName)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNameChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-400360"></a>

## SNiagaraParameterName::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 38 · function

```
SNiagaraParameterName::SLATE_BEGIN_ARGS(SNiagaraParameterName)
```

AST · строки 38–48

```
39 Инициализирует — : _EditableTextStyle(&FNiagaraEditorStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("NiagaraEditor.ParameterInlineEditableText")) , _ReadOnlyTextStyle(&FNiagaraEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("NiagaraEditor.ParameterText")) , _IsReadOnly(false) , _SingleNameDisplayMode(ESingleNameDisplayMode::Name) , _DecoratorLocation(ENiagaraParameterDecoratorLocation::Default) , _DecoratorHAlign(HAlign_Left) , _DecoratorPadding(5.0f, 0.0f, 0.0f, 0.0f)
47 Записывает в _Clipping значение EWidgetClipping::OnDemand
```

<a id="sym-400361"></a>

## SNiagaraParameterName::SLATE_STYLE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 49 · prototype

```
SNiagaraParameterName::SLATE_STYLE_ARGUMENT(FInlineEditableTextBlockStyle,EditableTextStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-400362"></a>

## SNiagaraParameterName::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 67 · prototype

```
void SNiagaraParameterName::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0388.md#sym-387040)

<a id="sym-400363"></a>

## SNiagaraParameterName::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 69 · prototype

```
FReply SNiagaraParameterName::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0388.md#sym-387041)

<a id="sym-400364"></a>

## SNiagaraParameterName::EnterEditingMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 71 · prototype

```
void SNiagaraParameterName::EnterEditingMode()
```

[Разбор связанной реализации](symbols-0388.md#sym-387050)

<a id="sym-400365"></a>

## SNiagaraParameterName::EnterNamespaceModifierEditingMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 73 · prototype

```
void SNiagaraParameterName::EnterNamespaceModifierEditingMode()
```

[Разбор связанной реализации](symbols-0388.md#sym-387051)

<a id="sym-400366"></a>

## SNiagaraParameterName::UpdateDecorator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 75 · prototype

```
void SNiagaraParameterName::UpdateDecorator(TSharedRef<SWidget> InDecorator)
```

[Разбор связанной реализации](symbols-0388.md#sym-387052)

<a id="sym-400367"></a>

## SNiagaraParameterName::CreateNamespaceWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 78 · prototype

```
TSharedRef<SBorder> SNiagaraParameterName::CreateNamespaceWidget(FText NamespaceDisplayName,FText NamespaceDescription,FLinearColor NamespaceBorderColor,FName NamespaceForegroundStyle)
```

[Разбор связанной реализации](symbols-0388.md#sym-387042)

<a id="sym-400368"></a>

## SNiagaraParameterName::UpdateContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 80 · prototype

```
void SNiagaraParameterName::UpdateContent(FName InDisplayedParameterName,int32 InEditableNamespaceModifierIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0388.md#sym-387043)

<a id="sym-400369"></a>

## SNiagaraParameterName::ReconstructNameFromEditText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 82 · prototype

```
FName SNiagaraParameterName::ReconstructNameFromEditText(const FText & InEditText)
```

[Разбор связанной реализации](symbols-0388.md#sym-387045)

<a id="sym-400370"></a>

## SNiagaraParameterName::VerifyNameTextChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 84 · prototype

```
bool SNiagaraParameterName::VerifyNameTextChange(const FText & InNewName,FText & OutErrorMessage,FName InOriginalName)
```

[Разбор связанной реализации](symbols-0388.md#sym-387046)

<a id="sym-400371"></a>

## SNiagaraParameterName::NameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 86 · prototype

```
void SNiagaraParameterName::NameTextCommitted(const FText & InNewNameText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0388.md#sym-387047)

<a id="sym-400372"></a>

## SNiagaraParameterName::VerifyNamespaceModifierTextChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 88 · prototype

```
bool SNiagaraParameterName::VerifyNamespaceModifierTextChange(const FText & InNewNamespaceModifier,FText & OutErrorMessage,FName InOriginalNamespaceModifier)
```

[Разбор связанной реализации](symbols-0388.md#sym-387048)

<a id="sym-400373"></a>

## SNiagaraParameterName::NamespaceModifierTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 90 · prototype

```
void SNiagaraParameterName::NamespaceModifierTextCommitted(const FText & InNewNameText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0388.md#sym-387049)

<a id="sym-400374"></a>

## SNiagaraParameterNameTextBlock::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 120 · prototype

```
SNiagaraParameterNameTextBlock::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnDragDetectedHandler,const FGeometry &,const FPointerEvent &)
```

Явное объявление · строки 120–120

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnDragDetectedHandler,const FGeometry &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-400375"></a>

## SNiagaraParameterNameTextBlock::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 122 · function

```
SNiagaraParameterNameTextBlock::SLATE_BEGIN_ARGS(SNiagaraParameterNameTextBlock)
```

AST · строки 122–131

```
123 Инициализирует — : _EditableTextStyle(&FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockStyle")) , _ReadOnlyTextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) , _IsReadOnly(false) , _DecoratorLocation(ENiagaraParameterDecoratorLocation::Default) , _DecoratorHAlign(HAlign_Left) , _DecoratorPadding(5.0f, 0.0f, 0.0f, 0.0f)
130 Записывает в _Clipping значение EWidgetClipping::OnDemand
```

<a id="sym-400376"></a>

## SNiagaraParameterNameTextBlock::SLATE_STYLE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 132 · prototype

```
SNiagaraParameterNameTextBlock::SLATE_STYLE_ARGUMENT(FInlineEditableTextBlockStyle,EditableTextStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-400377"></a>

## SNiagaraParameterNameTextBlock::EnterEditingMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 149 · prototype

```
void SNiagaraParameterNameTextBlock::EnterEditingMode()
```

[Разбор связанной реализации](symbols-0388.md#sym-387059)

<a id="sym-400378"></a>

## SNiagaraParameterNameTextBlock::EnterNamespaceModifierEditingMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 151 · prototype

```
void SNiagaraParameterNameTextBlock::EnterNamespaceModifierEditingMode()
```

[Разбор связанной реализации](symbols-0388.md#sym-387060)

<a id="sym-400379"></a>

## SNiagaraParameterNameTextBlock::GetParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 154 · prototype

```
FName SNiagaraParameterNameTextBlock::GetParameterName() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387054)

<a id="sym-400380"></a>

## SNiagaraParameterNameTextBlock::VerifyNameChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 156 · prototype

```
bool SNiagaraParameterNameTextBlock::VerifyNameChange(FName InNewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0388.md#sym-387055)

<a id="sym-400381"></a>

## SNiagaraParameterNameTextBlock::NameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 158 · prototype

```
void SNiagaraParameterNameTextBlock::NameChanged(FName InNewName)
```

[Разбор связанной реализации](symbols-0388.md#sym-387056)

<a id="sym-400382"></a>

## SNiagaraParameterNameTextBlock::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 160 · prototype

```
FReply SNiagaraParameterNameTextBlock::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0388.md#sym-387057)

<a id="sym-400383"></a>

## SNiagaraParameterNameTextBlock::OnDragDetected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 161 · prototype

```
FReply SNiagaraParameterNameTextBlock::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0388.md#sym-387058)

<a id="sym-400384"></a>

## SNiagaraParameterNamePinLabel::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 177 · function

```
SNiagaraParameterNamePinLabel::SLATE_BEGIN_ARGS(SNiagaraParameterNamePinLabel)
```

AST · строки 177–185

```
178 Инициализирует — : _EditableTextStyle(&FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockStyle")) , _IsReadOnly(false) , _DecoratorLocation(ENiagaraParameterDecoratorLocation::Default) , _DecoratorHAlign(HAlign_Left) , _DecoratorPadding(5.0f, 0.0f, 0.0f, 0.0f)
184 Записывает в _Clipping значение EWidgetClipping::OnDemand
```

<a id="sym-400385"></a>

## SNiagaraParameterNamePinLabel::SLATE_STYLE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 186 · prototype

```
SNiagaraParameterNamePinLabel::SLATE_STYLE_ARGUMENT(FInlineEditableTextBlockStyle,EditableTextStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-400386"></a>

## SNiagaraParameterNamePinLabel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 201 · prototype

```
void SNiagaraParameterNamePinLabel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0388.md#sym-387062)

<a id="sym-400387"></a>

## SNiagaraParameterNamePinLabel::GetForegroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 203 · prototype

```
FSlateColor SNiagaraParameterNamePinLabel::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387063)

<a id="sym-400388"></a>

## SNiagaraParameterNamePinLabel::EnterEditingMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterName.h, строка 205 · prototype

```
void SNiagaraParameterNamePinLabel::EnterEditingMode()
```

[Разбор связанной реализации](symbols-0388.md#sym-387064)

<a id="sym-400389"></a>

## FNiagaraParameterPanelCommands::FNiagaraParameterPanelCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 27 · function

```
FNiagaraParameterPanelCommands::FNiagaraParameterPanelCommands()
```

AST · строки 27–30

```
28 Инициализирует — : TCommands<FNiagaraParameterPanelCommands>(TEXT("NiagaraParameterMapViewCommands"), NSLOCTEXT("Contexts", "NiagaraParameterPanel", "NiagaraParameterPanel"), NAME_None, FAppStyle::GetAppStyleSetName())
29 Пустое тело функции.
```

<a id="sym-400390"></a>

## FNiagaraParameterPanelCommands::RegisterCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 36 · prototype

```
void FNiagaraParameterPanelCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0394.md#sym-393939)

Комментарий исходника

```
Initialize commands
```

<a id="sym-400391"></a>

## SNiagaraParameterPanel::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 43 · function

```
SNiagaraParameterPanel::SLATE_BEGIN_ARGS(SNiagaraParameterPanel)
```

AST · строки 43–47

```
44 Инициализирует — : _ShowParameterSynchronizingWithLibraryIcon(true) , _ShowParameterSynchronizingWithLibraryIconExternallyReferenced(true) , _ShowParameterReferenceCounter(true)
47 Пустое тело функции.
```

<a id="sym-400392"></a>

## SNiagaraParameterPanel::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 48 · prototype

```
SNiagaraParameterPanel::SLATE_ARGUMENT(bool,ShowParameterSynchronizingWithLibraryIcon)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-400393"></a>

## SNiagaraParameterPanel::~SNiagaraParameterPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 54 · prototype

```
SNiagaraParameterPanel::~SNiagaraParameterPanel()
```

[Разбор связанной реализации](symbols-0394.md#sym-393938)

<a id="sym-400394"></a>

## SNiagaraParameterPanel::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 56 · prototype

```
void SNiagaraParameterPanel::Construct(const FArguments & InArgs,const TSharedPtr<INiagaraParameterPanelViewModel> & InParameterPanelViewModel,const TSharedPtr<FUICommandList> & InToolkitCommands)
```

[Разбор связанной реализации](symbols-0394.md#sym-393940)

<a id="sym-400395"></a>

## SNiagaraParameterPanel::OnGetCategoriesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 59 · prototype

```
TArray<FNiagaraParameterPanelCategory> SNiagaraParameterPanel::OnGetCategoriesForItem(const FNiagaraParameterPanelItem & Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393945)

Комментарий исходника

```
~ Begin SItemSelector
```

<a id="sym-400396"></a>

## SNiagaraParameterPanel::OnCompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 60 · prototype

```
bool SNiagaraParameterPanel::OnCompareCategoriesForEquality(const FNiagaraParameterPanelCategory & CategoryA,const FNiagaraParameterPanelCategory & CategoryB) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393946)

<a id="sym-400397"></a>

## SNiagaraParameterPanel::OnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 61 · prototype

```
bool SNiagaraParameterPanel::OnCompareCategoriesForSorting(const FNiagaraParameterPanelCategory & CategoryA,const FNiagaraParameterPanelCategory & CategoryB) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393947)

<a id="sym-400398"></a>

## SNiagaraParameterPanel::OnGetKeyForCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 62 · prototype

```
const FGuid & SNiagaraParameterPanel::OnGetKeyForCategory(const FNiagaraParameterPanelCategory & Category) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393948)

<a id="sym-400399"></a>

## SNiagaraParameterPanel::OnCategoryExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 63 · prototype

```
void SNiagaraParameterPanel::OnCategoryExpansionChanged(const FNiagaraParameterPanelCategory & Category,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0394.md#sym-393949)

<a id="sym-400400"></a>

## SNiagaraParameterPanel::OnCompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 64 · prototype

```
bool SNiagaraParameterPanel::OnCompareItemsForEquality(const FNiagaraParameterPanelItem & ItemA,const FNiagaraParameterPanelItem & ItemB) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393950)

<a id="sym-400401"></a>

## SNiagaraParameterPanel::OnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 65 · prototype

```
bool SNiagaraParameterPanel::OnCompareItemsForSorting(const FNiagaraParameterPanelItem & ItemA,const FNiagaraParameterPanelItem & ItemB) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393951)

<a id="sym-400402"></a>

## SNiagaraParameterPanel::OnGetKeyForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 66 · prototype

```
const FNiagaraVariableBase & SNiagaraParameterPanel::OnGetKeyForItem(const FNiagaraParameterPanelItem & Item) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393952)

<a id="sym-400403"></a>

## SNiagaraParameterPanel::OnDoesItemMatchFilterText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 67 · prototype

```
bool SNiagaraParameterPanel::OnDoesItemMatchFilterText(const FText & FilterText,const FNiagaraParameterPanelItem & Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393953)

<a id="sym-400404"></a>

## SNiagaraParameterPanel::OnGenerateWidgetForCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 68 · prototype

```
TSharedRef<SWidget> SNiagaraParameterPanel::OnGenerateWidgetForCategory(const FNiagaraParameterPanelCategory & Category)
```

[Разбор связанной реализации](symbols-0394.md#sym-393954)

<a id="sym-400405"></a>

## SNiagaraParameterPanel::OnGenerateWidgetForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 69 · prototype

```
TSharedRef<SWidget> SNiagaraParameterPanel::OnGenerateWidgetForItem(const FNiagaraParameterPanelItem & Item)
```

[Разбор связанной реализации](symbols-0394.md#sym-393955)

<a id="sym-400406"></a>

## SNiagaraParameterPanel::OnContextMenuOpening

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 70 · prototype

```
TSharedPtr<SWidget> SNiagaraParameterPanel::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0394.md#sym-393957)

<a id="sym-400407"></a>

## SNiagaraParameterPanel::GetDefaultCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 71 · prototype

```
const TArray<FNiagaraParameterPanelCategory> & SNiagaraParameterPanel::GetDefaultCategories() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393961)

<a id="sym-400408"></a>

## SNiagaraParameterPanel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 74 · prototype

```
void SNiagaraParameterPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0394.md#sym-393962)

<a id="sym-400409"></a>

## SNiagaraParameterPanel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 77 · prototype

```
void SNiagaraParameterPanel::Refresh(bool bRunCategoryExpansionFilter=false)
```

[Разбор связанной реализации](symbols-0394.md#sym-393975)

Комментарий исходника

```
Refreshes the items for the item selector.
```

<a id="sym-400410"></a>

## SNiagaraParameterPanel::RefreshNextTick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 78 · prototype

```
void SNiagaraParameterPanel::RefreshNextTick(bool bRunCategoryExpansionFilter=false)
```

[Разбор связанной реализации](symbols-0394.md#sym-393976)

<a id="sym-400411"></a>

## SNiagaraParameterPanel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 80 · prototype

```
void SNiagaraParameterPanel::OnParameterItemSelected(const FNiagaraParameterPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393958)

<a id="sym-400412"></a>

## SNiagaraParameterPanel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 81 · prototype

```
FReply SNiagaraParameterPanel::OnParameterItemsDragged(const TArray<FNiagaraParameterPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393959)

<a id="sym-400413"></a>

## SNiagaraParameterPanel::OnParameterItemActived

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 82 · prototype

```
void SNiagaraParameterPanel::OnParameterItemActived(const FNiagaraParameterPanelItem & ActivatedItem) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393960)

<a id="sym-400414"></a>

## SNiagaraParameterPanel::CreateCustomActionExpander

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 84 · prototype

```
TSharedRef<SExpanderArrow> SNiagaraParameterPanel::CreateCustomActionExpander(const struct FCustomExpanderData & ActionMenuData)
```

Реализация для этой записи пока не установлена.

<a id="sym-400415"></a>

## SNiagaraParameterPanel::SelectParameterItemByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 87 · prototype

```
void SNiagaraParameterPanel::SelectParameterItemByName(const FName ParameterName) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393977)

<a id="sym-400416"></a>

## SNiagaraParameterPanel::AddParameterPendingRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 89 · prototype

```
void SNiagaraParameterPanel::AddParameterPendingRename(const FName ParameterName)
```

[Разбор связанной реализации](symbols-0394.md#sym-393978)

<a id="sym-400417"></a>

## SNiagaraParameterPanel::AddParameterPendingNamespaceModifierRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 91 · prototype

```
void SNiagaraParameterPanel::AddParameterPendingNamespaceModifierRename(const FName ParameterName)
```

[Разбор связанной реализации](symbols-0394.md#sym-393979)

<a id="sym-400418"></a>

## SNiagaraParameterPanel::GetParametersWithNamespaceModifierRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 93 · prototype

```
TSharedPtr<TArray<FName>> SNiagaraParameterPanel::GetParametersWithNamespaceModifierRenamePending()
```

[Разбор связанной реализации](symbols-0394.md#sym-393980)

<a id="sym-400419"></a>

## SNiagaraParameterPanel::ProcessParameterItemsPendingChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 96 · prototype

```
void SNiagaraParameterPanel::ProcessParameterItemsPendingChange()
```

[Разбор связанной реализации](symbols-0394.md#sym-393981)

Комментарий исходника

```
Call per item delegates to enter rename mode. Implemented as a separate method to allow waiting for SItemSelector refresh to complete and delegates to be re-bound.
```

<a id="sym-400420"></a>

## SNiagaraParameterPanel::CreateAddToCategoryButton

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 98 · prototype

```
TSharedRef<SWidget> SNiagaraParameterPanel::CreateAddToCategoryButton(const FNiagaraParameterPanelCategory & Category,FText AddNewText,FName MetaDataTag)
```

[Разбор связанной реализации](symbols-0394.md#sym-393964)

<a id="sym-400421"></a>

## SNiagaraParameterPanel::OnGetParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 100 · prototype

```
TSharedRef<SWidget> SNiagaraParameterPanel::OnGetParameterMenu(FNiagaraParameterPanelCategory Category)
```

[Разбор связанной реализации](symbols-0394.md#sym-393965)

<a id="sym-400422"></a>

## SNiagaraParameterPanel::GetCanAddParametersToCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 102 · prototype

```
bool SNiagaraParameterPanel::GetCanAddParametersToCategory(FNiagaraParameterPanelCategory Category) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393966)

<a id="sym-400423"></a>

## SNiagaraParameterPanel::DeleteSelectedItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 104 · prototype

```
void SNiagaraParameterPanel::DeleteSelectedItems() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393967)

<a id="sym-400424"></a>

## SNiagaraParameterPanel::CanDeleteSelectedItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 105 · prototype

```
bool SNiagaraParameterPanel::CanDeleteSelectedItems() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393968)

<a id="sym-400425"></a>

## SNiagaraParameterPanel::RequestRenameSelectedItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 107 · prototype

```
void SNiagaraParameterPanel::RequestRenameSelectedItem() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393969)

<a id="sym-400426"></a>

## SNiagaraParameterPanel::CanRequestRenameSelectedItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 108 · prototype

```
bool SNiagaraParameterPanel::CanRequestRenameSelectedItem() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393970)

<a id="sym-400427"></a>

## SNiagaraParameterPanel::CopyParameterReference

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 110 · prototype

```
void SNiagaraParameterPanel::CopyParameterReference() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393971)

<a id="sym-400428"></a>

## SNiagaraParameterPanel::CanCopyParameterReference

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 111 · prototype

```
bool SNiagaraParameterPanel::CanCopyParameterReference() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393972)

<a id="sym-400429"></a>

## SNiagaraParameterPanel::GetCopyParameterReferenceToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 112 · prototype

```
FText SNiagaraParameterPanel::GetCopyParameterReferenceToolTip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-400430"></a>

## SNiagaraParameterPanel::OnParameterNameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 114 · prototype

```
void SNiagaraParameterPanel::OnParameterNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,const FNiagaraParameterPanelItem ItemToBeRenamed) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393973)

<a id="sym-400431"></a>

## SNiagaraParameterPanel::OnParameterNameTextVerifyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 116 · prototype

```
bool SNiagaraParameterPanel::OnParameterNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage,const FNiagaraParameterPanelItem ItemToBeRenamed) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393974)

<a id="sym-400432"></a>

## SNiagaraParameterPanel::HandleExternalSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 118 · prototype

```
void SNiagaraParameterPanel::HandleExternalSelectionChanged(const UObject * Obj)
```

[Разбор связанной реализации](symbols-0394.md#sym-393963)

<a id="sym-400433"></a>

## SNiagaraParameterPanel::GetCategoryBackgroundImage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 120 · prototype

```
const FSlateBrush * SNiagaraParameterPanel::GetCategoryBackgroundImage(bool bIsCategoryHovered,bool bIsCategoryExpanded) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393984)

<a id="sym-400434"></a>

## SNiagaraParameterPanel::GetCategoryExpandedInitially

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 121 · prototype

```
bool SNiagaraParameterPanel::GetCategoryExpandedInitially(const FNiagaraParameterPanelCategory & Category) const
```

Реализация для этой записи пока не установлена.

<a id="sym-400435"></a>

## SNiagaraParameterPanel::GetViewOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 123 · prototype

```
TSharedRef<SWidget> SNiagaraParameterPanel::GetViewOptionsMenu()
```

[Разбор связанной реализации](symbols-0394.md#sym-393985)

<a id="sym-400436"></a>

## SNiagaraParameterPanel::HandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 125 · prototype

```
FReply SNiagaraParameterPanel::HandleDragDropOperation(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393988)

<a id="sym-400437"></a>

## SNiagaraParameterPanel::GetCanHandleDragDropOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 127 · prototype

```
bool SNiagaraParameterPanel::GetCanHandleDragDropOperation(TSharedPtr<FDragDropOperation> DragDropOperation)
```

[Разбор связанной реализации](symbols-0394.md#sym-393989)

<a id="sym-400438"></a>

## SNiagaraParameterPanel::GetViewOptionsBorderBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 129 · prototype

```
const FSlateBrush * SNiagaraParameterPanel::GetViewOptionsBorderBrush()
```

[Разбор связанной реализации](symbols-0394.md#sym-393990)

<a id="sym-400439"></a>

## SNiagaraParameterPanel::ConstructSectionButtons

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 131 · prototype

```
void SNiagaraParameterPanel::ConstructSectionButtons()
```

[Разбор связанной реализации](symbols-0394.md#sym-393941)

<a id="sym-400440"></a>

## SNiagaraParameterPanel::GetSectionCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 133 · prototype

```
ECheckBoxState SNiagaraParameterPanel::GetSectionCheckState(FText Section) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393942)

<a id="sym-400441"></a>

## SNiagaraParameterPanel::GetSectionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 134 · prototype

```
bool SNiagaraParameterPanel::GetSectionEnabled(FText Section) const
```

[Разбор связанной реализации](symbols-0394.md#sym-393943)

<a id="sym-400442"></a>

## SNiagaraParameterPanel::OnSectionChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 136 · prototype

```
void SNiagaraParameterPanel::OnSectionChecked(ECheckBoxState CheckState,FText Section)
```

[Разбор связанной реализации](symbols-0394.md#sym-393944)

<a id="sym-400443"></a>

## SNiagaraParameterPanel::GetTooltipForSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraParameterPanel.h, строка 138 · prototype

```
FText SNiagaraParameterPanel::GetTooltipForSection(FText Section)
```

Реализация для этой записи пока не установлена.

<a id="sym-400444"></a>

## SNiagaraPinTypeSelector::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraPinTypeSelector.h, строка 21 · function

```
SNiagaraPinTypeSelector::SLATE_BEGIN_ARGS(SNiagaraPinTypeSelector)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-400445"></a>

## SNiagaraPinTypeSelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraPinTypeSelector.h, строка 25 · prototype

```
void SNiagaraPinTypeSelector::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPin)
```

[Разбор связанной реализации](symbols-0394.md#sym-393995)

<a id="sym-400446"></a>

## SNiagaraPinTypeSelector::GetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraPinTypeSelector.h, строка 28 · prototype

```
TSharedRef<SWidget> SNiagaraPinTypeSelector::GetMenuContent()
```

[Разбор связанной реализации](symbols-0394.md#sym-393996)

<a id="sym-400447"></a>

## SNiagaraPinTypeSelector::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraPinTypeSelector.h, строка 29 · prototype

```
FText SNiagaraPinTypeSelector::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393997)

<a id="sym-400448"></a>

## SNiagaraIconWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraPinTypeSelector.h, строка 40 · function

```
SNiagaraIconWidget::SLATE_BEGIN_ARGS(SNiagaraIconWidget)
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-400449"></a>

## SNiagaraIconWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraPinTypeSelector.h, строка 42 · prototype

```
SNiagaraIconWidget::SLATE_ARGUMENT(FText,IconToolTip)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-400450"></a>

## SNiagaraIconWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraPinTypeSelector.h, строка 51 · function

```
void SNiagaraIconWidget::Construct(const FArguments & InArgs)
```

AST · строки 51–65

```
53 Операция — ChildSlot [ CreateIconWidget( InArgs._IconToolTip , InArgs._IconBrush , InArgs._IconColor , InArgs._DocLink , InArgs._DocExcerpt , InArgs._SecondaryIconBrush , InArgs._SecondaryIconColor ) ]
```

<a id="sym-400451"></a>

## SNiagaraScriptGraph::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 20 · function

```
SNiagaraScriptGraph::SLATE_BEGIN_ARGS(SNiagaraScriptGraph)
```

AST · строки 20–26

```
21 Инициализирует — : _ForegroundColor(FAppStyle::GetColor("Graph.ForegroundColor")) , _IsEditable(true) , _DisplayAsReadOnly(false) , _ZoomToFitOnLoad(false) , _ShowHeader(true)
26 Пустое тело функции.
```

<a id="sym-400452"></a>

## SNiagaraScriptGraph::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 28 · prototype

```
SNiagaraScriptGraph::SLATE_ATTRIBUTE(FText,GraphTitle)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text displayed in the title bar of the graph.
```

<a id="sym-400453"></a>

## SNiagaraScriptGraph::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 36 · prototype

```
void SNiagaraScriptGraph::Construct(const FArguments & InArgs,TSharedRef<FNiagaraScriptGraphViewModel> InViewModel,const FAssetData & InEditedAsset=FAssetData ())
```

[Разбор связанной реализации](symbols-0395.md#sym-394007)

<a id="sym-400454"></a>

## SNiagaraScriptGraph::GetGraphEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 40 · function

```
const TSharedPtr<SGraphEditor> SNiagaraScriptGraph::GetGraphEditor()
```

AST · строки 40–40

```
40 Возвращает GraphEditor
```

<a id="sym-400455"></a>

## SNiagaraScriptGraph::FocusGraphElement

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 42 · prototype

```
void SNiagaraScriptGraph::FocusGraphElement(const INiagaraScriptGraphFocusInfo * FocusInfo)
```

[Разбор связанной реализации](symbols-0395.md#sym-394022)

<a id="sym-400456"></a>

## SNiagaraScriptGraph::FocusGraphSearchBox

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 44 · prototype

```
void SNiagaraScriptGraph::FocusGraphSearchBox()
```

[Разбор связанной реализации](symbols-0395.md#sym-394050)

<a id="sym-400457"></a>

## SNiagaraScriptGraph::OnCreateComment

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 46 · prototype

```
void SNiagaraScriptGraph::OnCreateComment()
```

[Разбор связанной реализации](symbols-0395.md#sym-394051)

<a id="sym-400458"></a>

## SNiagaraScriptGraph::UpdateViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 48 · prototype

```
void SNiagaraScriptGraph::UpdateViewModel(TSharedRef<FNiagaraScriptGraphViewModel> InNewModel)
```

[Разбор связанной реализации](symbols-0395.md#sym-394009)

<a id="sym-400459"></a>

## SNiagaraScriptGraph::RecreateGraphWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 50 · prototype

```
void SNiagaraScriptGraph::RecreateGraphWidget()
```

[Разбор связанной реализации](symbols-0395.md#sym-394010)

<a id="sym-400460"></a>

## SNiagaraScriptGraph::GetViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 52 · function

```
TSharedPtr<FNiagaraScriptGraphViewModel> SNiagaraScriptGraph::GetViewModel()
```

AST · строки 52–52

```
52 Возвращает ViewModel
```

<a id="sym-400461"></a>

## SNiagaraScriptGraph::ConstructGraphEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 56 · prototype

```
TSharedRef<SGraphEditor> SNiagaraScriptGraph::ConstructGraphEditor()
```

[Разбор связанной реализации](symbols-0395.md#sym-394011)

Комментарий исходника

```
Constructs the graph editor widget for the current graph.
```

<a id="sym-400462"></a>

## SNiagaraScriptGraph::ViewModelSelectedNodesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 59 · prototype

```
void SNiagaraScriptGraph::ViewModelSelectedNodesChanged()
```

[Разбор связанной реализации](symbols-0395.md#sym-394012)

Комментарий исходника

```
Called whenever the selected nodes on the script view model changes.
```

<a id="sym-400463"></a>

## SNiagaraScriptGraph::GraphEditorSelectedNodesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 62 · prototype

```
void SNiagaraScriptGraph::GraphEditorSelectedNodesChanged(const TSet<UObject * > & SelectedNodes)
```

[Разбор связанной реализации](symbols-0395.md#sym-394013)

Комментарий исходника

```
Called whenever the selected nodes in the graph editor changes.
```

<a id="sym-400464"></a>

## SNiagaraScriptGraph::OnNodeDoubleClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 65 · prototype

```
void SNiagaraScriptGraph::OnNodeDoubleClicked(UEdGraphNode * ClickedNode)
```

[Разбор связанной реализации](symbols-0395.md#sym-394014)

Комментарий исходника

```
Called when a node is double clicked.
```

<a id="sym-400465"></a>

## SNiagaraScriptGraph::NodesPasted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 68 · prototype

```
void SNiagaraScriptGraph::NodesPasted(const TSet<UEdGraphNode * > & PastedNodes)
```

[Разбор связанной реализации](symbols-0395.md#sym-394019)

Комментарий исходника

```
Called when nodes are based in the script view model.
```

<a id="sym-400466"></a>

## SNiagaraScriptGraph::PositionPastedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 71 · prototype

```
void SNiagaraScriptGraph::PositionPastedNodes(const TSet<UEdGraphNode * > & PastedNodes)
```

[Разбор связанной реализации](symbols-0395.md#sym-394020)

Комментарий исходника

```
Sets the position on a group of newly pasted nodes.
```

<a id="sym-400467"></a>

## SNiagaraScriptGraph::GraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 74 · prototype

```
void SNiagaraScriptGraph::GraphChanged()
```

[Разбор связанной реализации](symbols-0395.md#sym-394021)

Комментарий исходника

```
Called whenever the view model's graph changes to a different graph.
```

<a id="sym-400468"></a>

## SNiagaraScriptGraph::OnNodeTitleCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 77 · prototype

```
void SNiagaraScriptGraph::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-0395.md#sym-394015)

Комментарий исходника

```
Called whenever a user edits the name inline of a node.
```

<a id="sym-400469"></a>

## SNiagaraScriptGraph::OnSpawnGraphNodeByShortcut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 80 · prototype

```
FReply SNiagaraScriptGraph::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition)
```

[Разбор связанной реализации](symbols-0395.md#sym-394017)

Комментарий исходника

```
Called whenever a user left-clicks on the graph with a chord pressed.
```

<a id="sym-400470"></a>

## SNiagaraScriptGraph::OnCreateActionMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 82 · prototype

```
FActionMenuContent SNiagaraScriptGraph::OnCreateActionMenu(UEdGraph * Graph,const FVector2f & Position,const TArray<UEdGraphPin * > & DraggedPins,bool bAutoExpandActionMenu,SGraphEditor::FActionMenuClosed OnClosed)
```

[Разбор связанной реализации](symbols-0395.md#sym-394018)

<a id="sym-400471"></a>

## SNiagaraScriptGraph::OnVerifyNodeTextCommit

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 85 · prototype

```
bool SNiagaraScriptGraph::OnVerifyNodeTextCommit(const FText & NewText,UEdGraphNode * NodeBeingChanged,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0395.md#sym-394016)

Комментарий исходника

```
Called whenever a user is trying to edit the name inline of a node and we want to make sure that it is valid.
```

<a id="sym-400472"></a>

## SNiagaraScriptGraph::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 87 · prototype

```
void SNiagaraScriptGraph::OnSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0395.md#sym-394027)

<a id="sym-400473"></a>

## SNiagaraScriptGraph::OnSearchBoxTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 89 · prototype

```
void SNiagaraScriptGraph::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0395.md#sym-394029)

<a id="sym-400474"></a>

## SNiagaraScriptGraph::OnSearchBoxSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 91 · prototype

```
void SNiagaraScriptGraph::OnSearchBoxSearch(SSearchBox::SearchDirection Direction)
```

[Разбор связанной реализации](symbols-0395.md#sym-394052)

<a id="sym-400475"></a>

## SNiagaraScriptGraph::GetSearchResultData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 93 · prototype

```
TOptional<SSearchBox::FSearchResultData> SNiagaraScriptGraph::GetSearchResultData() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394030)

<a id="sym-400476"></a>

## SNiagaraScriptGraph::GetCurrentFocusedMatchIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 95 · function

```
int SNiagaraScriptGraph::GetCurrentFocusedMatchIndex() const
```

AST · строки 95–95

```
95 Возвращает CurrentFocusedSearchMatchIndex
```

<a id="sym-400477"></a>

## SNiagaraScriptGraph::GetCurrentSearchText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 97 · function

```
FText SNiagaraScriptGraph::GetCurrentSearchText() const
```

AST · строки 97–97

```
97 Возвращает CurrentSearchText
```

<a id="sym-400478"></a>

## SNiagaraScriptGraph::GetGraphSearchBoxVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 99 · function

```
EVisibility SNiagaraScriptGraph::GetGraphSearchBoxVisibility() const
```

Выбирает возвращаемое выражение по условию bGraphSearchBoxActive. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 99–99

```
99 Возвращает bGraphSearchBoxActive ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-400479"></a>

## SNiagaraScriptGraph::GetScriptSubheaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 100 · prototype

```
FText SNiagaraScriptGraph::GetScriptSubheaderText() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394031)

<a id="sym-400480"></a>

## SNiagaraScriptGraph::GetScriptSubheaderVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 101 · prototype

```
EVisibility SNiagaraScriptGraph::GetScriptSubheaderVisibility() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394032)

<a id="sym-400481"></a>

## SNiagaraScriptGraph::GetScriptSubheaderColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 102 · prototype

```
FLinearColor SNiagaraScriptGraph::GetScriptSubheaderColor() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394033)

<a id="sym-400482"></a>

## SNiagaraScriptGraph::GetScriptAffectedAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 104 · prototype

```
int32 SNiagaraScriptGraph::GetScriptAffectedAssets() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394034)

<a id="sym-400483"></a>

## SNiagaraScriptGraph::ResetAssetCount

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 105 · prototype

```
void SNiagaraScriptGraph::ResetAssetCount(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0395.md#sym-394036)

<a id="sym-400484"></a>

## SNiagaraScriptGraph::AddAssetListeners

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 106 · prototype

```
void SNiagaraScriptGraph::AddAssetListeners()
```

[Разбор связанной реализации](symbols-0395.md#sym-394037)

<a id="sym-400485"></a>

## SNiagaraScriptGraph::ClearListeners

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 107 · prototype

```
void SNiagaraScriptGraph::ClearListeners()
```

[Разбор связанной реализации](symbols-0395.md#sym-394038)

<a id="sym-400486"></a>

## SNiagaraScriptGraph::CloseGraphSearchBoxPressed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 109 · prototype

```
FReply SNiagaraScriptGraph::CloseGraphSearchBoxPressed()
```

[Разбор связанной реализации](symbols-0395.md#sym-394039)

<a id="sym-400487"></a>

## SNiagaraScriptGraph::HandleGraphSearchBoxKeyDown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 111 · prototype

```
FReply SNiagaraScriptGraph::HandleGraphSearchBoxKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0395.md#sym-394040)

<a id="sym-400488"></a>

## SNiagaraScriptGraph::OnAlignTop

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 113 · prototype

```
void SNiagaraScriptGraph::OnAlignTop()
```

[Разбор связанной реализации](symbols-0395.md#sym-394041)

<a id="sym-400489"></a>

## SNiagaraScriptGraph::OnAlignMiddle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 114 · prototype

```
void SNiagaraScriptGraph::OnAlignMiddle()
```

[Разбор связанной реализации](symbols-0395.md#sym-394042)

<a id="sym-400490"></a>

## SNiagaraScriptGraph::OnAlignBottom

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 115 · prototype

```
void SNiagaraScriptGraph::OnAlignBottom()
```

[Разбор связанной реализации](symbols-0395.md#sym-394043)

<a id="sym-400491"></a>

## SNiagaraScriptGraph::OnAlignLeft

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 116 · prototype

```
void SNiagaraScriptGraph::OnAlignLeft()
```

[Разбор связанной реализации](symbols-0395.md#sym-394044)

<a id="sym-400492"></a>

## SNiagaraScriptGraph::OnAlignCenter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 117 · prototype

```
void SNiagaraScriptGraph::OnAlignCenter()
```

[Разбор связанной реализации](symbols-0395.md#sym-394045)

<a id="sym-400493"></a>

## SNiagaraScriptGraph::OnAlignRight

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 118 · prototype

```
void SNiagaraScriptGraph::OnAlignRight()
```

[Разбор связанной реализации](symbols-0395.md#sym-394046)

<a id="sym-400494"></a>

## SNiagaraScriptGraph::OnStraightenConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 120 · prototype

```
void SNiagaraScriptGraph::OnStraightenConnections()
```

[Разбор связанной реализации](symbols-0395.md#sym-394047)

<a id="sym-400495"></a>

## SNiagaraScriptGraph::OnDistributeNodesH

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 122 · prototype

```
void SNiagaraScriptGraph::OnDistributeNodesH()
```

[Разбор связанной реализации](symbols-0395.md#sym-394048)

<a id="sym-400496"></a>

## SNiagaraScriptGraph::OnDistributeNodesV

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 123 · prototype

```
void SNiagaraScriptGraph::OnDistributeNodesV()
```

[Разбор связанной реализации](symbols-0395.md#sym-394049)

<a id="sym-400497"></a>

## SNiagaraScriptGraph::RebuildCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptGraph.h, строка 125 · prototype

```
void SNiagaraScriptGraph::RebuildCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-400498"></a>

## SNiagaraScriptInputPreviewPanel::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 23 · function

```
SNiagaraScriptInputPreviewPanel::SLATE_BEGIN_ARGS(SNiagaraScriptInputPreviewPanel)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-400499"></a>

## SNiagaraScriptInputPreviewPanel::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 27 · prototype

```
SNiagaraScriptInputPreviewPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-400500"></a>

## SNiagaraScriptInputPreviewPanel::~SNiagaraScriptInputPreviewPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 30 · prototype

```
UE_API SNiagaraScriptInputPreviewPanel::~SNiagaraScriptInputPreviewPanel()
```

[Разбор связанной реализации](symbols-0395.md#sym-394054)

<a id="sym-400501"></a>

## SNiagaraScriptInputPreviewPanel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 32 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::Refresh()
```

[Разбор связанной реализации](symbols-0395.md#sym-394055)

<a id="sym-400502"></a>

## SNiagaraScriptInputPreviewPanel::RefreshOnHierarchyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 33 · function

```
void SNiagaraScriptInputPreviewPanel::RefreshOnHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает Refresh()
```

<a id="sym-400503"></a>

## SNiagaraScriptInputPreviewPanel::SetupDelegates

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 35 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::SetupDelegates()
```

[Разбор связанной реализации](symbols-0395.md#sym-394070)

<a id="sym-400504"></a>

## SNiagaraScriptInputPreviewPanel::RemoveDelegates

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 36 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::RemoveDelegates()
```

[Разбор связанной реализации](symbols-0395.md#sym-394071)

<a id="sym-400505"></a>

## SNiagaraScriptInputPreviewPanel::OnGenerateRow

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 38 · prototype

```
UE_API TSharedRef<ITableRow> SNiagaraScriptInputPreviewPanel::OnGenerateRow(UHierarchyElement * Item,const TSharedRef<STableViewBase> & TableViewBase) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394059)

<a id="sym-400506"></a>

## SNiagaraScriptInputPreviewPanel::OnGetChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 39 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::OnGetChildren(UHierarchyElement * Item,TArray<UHierarchyElement * > & OutChildren) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394060)

<a id="sym-400507"></a>

## SNiagaraScriptInputPreviewPanel::OnParametersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 40 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::OnParametersChanged(TOptional<TInstancedStruct<FNiagaraParametersChangedData>> ParametersChangedData)
```

[Разбор связанной реализации](symbols-0395.md#sym-394072)

<a id="sym-400508"></a>

## SNiagaraScriptInputPreviewPanel::SummonHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 42 · prototype

```
UE_API FReply SNiagaraScriptInputPreviewPanel::SummonHierarchyEditor() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394061)

<a id="sym-400509"></a>

## SNiagaraScriptInputPreviewPanel::FSearchItem::GetEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 48 · function

```
UHierarchyElement * SNiagaraScriptInputPreviewPanel::FSearchItem::GetEntry() const
```

AST · строки 48–53

```
50 Возвращает Path.Num() > 0 ? Path[Path.Num() - 1] : nullptr
```

<a id="sym-400510"></a>

## SNiagaraScriptInputPreviewPanel::FSearchItem::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 55 · function

```
bool SNiagaraScriptInputPreviewPanel::FSearchItem::operator ==(const FSearchItem & Item) const
```

Результат определяет оператор == для левого операнда Path и правого операнда Item.Path.

AST · строки 55–58

```
57 Возвращает Path == Item.Path
```

<a id="sym-400511"></a>

## SNiagaraScriptInputPreviewPanel::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 61 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0395.md#sym-394062)

<a id="sym-400512"></a>

## SNiagaraScriptInputPreviewPanel::OnSearchTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 62 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0395.md#sym-394063)

<a id="sym-400513"></a>

## SNiagaraScriptInputPreviewPanel::OnSearchButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 63 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::OnSearchButtonClicked(SSearchBox::SearchDirection SearchDirection)
```

[Разбор связанной реализации](symbols-0395.md#sym-394064)

<a id="sym-400514"></a>

## SNiagaraScriptInputPreviewPanel::GenerateSearchItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 64 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::GenerateSearchItems(UHierarchyElement * Root,TArray<UHierarchyElement * > ParentChain,TArray<FSearchItem> & OutSearchItems)
```

[Разбор связанной реализации](symbols-0395.md#sym-394065)

<a id="sym-400515"></a>

## SNiagaraScriptInputPreviewPanel::ExpandSourceSearchResults

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 65 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::ExpandSourceSearchResults()
```

[Разбор связанной реализации](symbols-0395.md#sym-394066)

<a id="sym-400516"></a>

## SNiagaraScriptInputPreviewPanel::SelectNextSourceSearchResult

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 66 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::SelectNextSourceSearchResult()
```

[Разбор связанной реализации](symbols-0395.md#sym-394067)

<a id="sym-400517"></a>

## SNiagaraScriptInputPreviewPanel::SelectPreviousSourceSearchResult

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 67 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::SelectPreviousSourceSearchResult()
```

[Разбор связанной реализации](symbols-0395.md#sym-394068)

<a id="sym-400518"></a>

## SNiagaraScriptInputPreviewPanel::GetSearchResultData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 68 · prototype

```
UE_API TOptional<SSearchBox::FSearchResultData> SNiagaraScriptInputPreviewPanel::GetSearchResultData() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394069)

<a id="sym-400519"></a>

## SNiagaraScriptInputPreviewPanel::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 71 · prototype

```
UE_API FString SNiagaraScriptInputPreviewPanel::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394073)

Комментарий исходника

```
FGCObject
```

<a id="sym-400520"></a>

## SNiagaraScriptInputPreviewPanel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 72 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0395.md#sym-394074)

<a id="sym-400521"></a>

## SNiagaraScriptInputPreviewPanel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 75 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0395.md#sym-394075)

Комментарий исходника

```
FSelfRegisteringEditorUndoClient
```

<a id="sym-400522"></a>

## SNiagaraScriptInputPreviewPanel::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraScriptInputPreviewPanel.h, строка 76 · prototype

```
UE_API void SNiagaraScriptInputPreviewPanel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0395.md#sym-394076)

<a id="sym-400523"></a>

## SNiagaraSelectedObjectsDetails::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 19 · function

```
SNiagaraSelectedObjectsDetails::SLATE_BEGIN_ARGS(SNiagaraSelectedObjectsDetails)
```

AST · строки 19–21

```
20 Инициализирует — : _AllowEditingLibraryScriptVariables(false)
21 Пустое тело функции.
```

<a id="sym-400524"></a>

## SNiagaraSelectedObjectsDetails::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 22 · prototype

```
SNiagaraSelectedObjectsDetails::SLATE_ARGUMENT(bool,AllowEditingLibraryScriptVariables)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-400525"></a>

## SNiagaraSelectedObjectsDetails::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 25 · prototype

```
void SNiagaraSelectedObjectsDetails::Construct(const FArguments & InArgs,TSharedRef<FNiagaraObjectSelection> InSelectedObjects)
```

[Разбор связанной реализации](symbols-0395.md#sym-394083)

<a id="sym-400526"></a>

## SNiagaraSelectedObjectsDetails::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 26 · prototype

```
void SNiagaraSelectedObjectsDetails::Construct(const FArguments & InArgs,TSharedRef<FNiagaraObjectSelection> InSelectedObjects,TSharedRef<FNiagaraObjectSelection> InSelectedObjects2)
```

[Разбор связанной реализации](symbols-0395.md#sym-394084)

<a id="sym-400527"></a>

## SNiagaraSelectedObjectsDetails::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 29 · prototype

```
void SNiagaraSelectedObjectsDetails::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0395.md#sym-394085)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-400528"></a>

## SNiagaraSelectedObjectsDetails::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 30 · function

```
void SNiagaraSelectedObjectsDetails::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает PostUndo(bSuccess)
```

<a id="sym-400529"></a>

## SNiagaraSelectedObjectsDetails::OnFinishedChangingProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 34 · function

```
FOnFinishedChangingProperties & SNiagaraSelectedObjectsDetails::OnFinishedChangingProperties()
```

Границы Ctags · строки 34–34

```
34 Возвращает OnFinishedChangingPropertiesDelegate
```

<a id="sym-400530"></a>

## SNiagaraSelectedObjectsDetails::SelectedObjectsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 36 · prototype

```
void SNiagaraSelectedObjectsDetails::SelectedObjectsChanged()
```

[Разбор связанной реализации](symbols-0395.md#sym-394086)

<a id="sym-400531"></a>

## SNiagaraSelectedObjectsDetails::RefreshDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 39 · prototype

```
void SNiagaraSelectedObjectsDetails::RefreshDetails()
```

[Разбор связанной реализации](symbols-0395.md#sym-394088)

Комментарий исходника

```
Fully regenerates the details view.
```

<a id="sym-400532"></a>

## SNiagaraSelectedObjectsDetails::SelectedObjectsChangedFirst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 42 · prototype

```
void SNiagaraSelectedObjectsDetails::SelectedObjectsChangedFirst()
```

[Разбор связанной реализации](symbols-0395.md#sym-394087)

Комментарий исходника

```
Called whenever the object selection changes.
```

<a id="sym-400533"></a>

## SNiagaraSelectedObjectsDetails::SelectedObjectsChangedSecond

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 43 · prototype

```
void SNiagaraSelectedObjectsDetails::SelectedObjectsChangedSecond()
```

[Разбор связанной реализации](symbols-0395.md#sym-394089)

<a id="sym-400534"></a>

## SNiagaraSelectedObjectsDetails::OnDetailsPanelFinishedChangingProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 46 · prototype

```
void SNiagaraSelectedObjectsDetails::OnDetailsPanelFinishedChangingProperties(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0395.md#sym-394090)

Комментарий исходника

```
Internal delegate to route to third parties.
```

<a id="sym-400535"></a>

## SNiagaraSelectedObjectsDetails::DetailsPanelIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 49 · prototype

```
bool SNiagaraSelectedObjectsDetails::DetailsPanelIsEnabled() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394091)

Комментарий исходника

```
Whether or not to enable editing for the entire details panel.
```

<a id="sym-400536"></a>

## SNiagaraSelectedObjectsDetails::PropertyIsReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 52 · prototype

```
bool SNiagaraSelectedObjectsDetails::PropertyIsReadOnly(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394092)

Комментарий исходника

```
Whether or not to enable editing for a given property.
```

<a id="sym-400537"></a>

## SNiagaraSelectedObjectsDetails::CustomRowIsReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 55 · prototype

```
bool SNiagaraSelectedObjectsDetails::CustomRowIsReadOnly(const FName InRowName,const FName InParentName) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394093)

Комментарий исходника

```
Whether or not to enable editing for a given custom row.
```

<a id="sym-400538"></a>

## SNiagaraSelectedObjectsDetails::UpdateSelectedObjectInfoFlags

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 58 · prototype

```
void SNiagaraSelectedObjectsDetails::UpdateSelectedObjectInfoFlags(const TSharedPtr<FNiagaraObjectSelection> & SelectedObjects)
```

[Разбор связанной реализации](symbols-0395.md#sym-394094)

Комментарий исходника

```
Check whether SelectedObjects contains a UNiagaraScriptVariable that is synchronizing with and/or from a UNiagaraParameterDefinitions and set flags owned by this widget accordingly.
```

<a id="sym-400539"></a>

## SNiagaraSelectedObjectsDetails::GetSelectedScriptVar

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SNiagaraSelectedObjectsDetails.h, строка 61 · prototype

```
const UNiagaraScriptVariable * SNiagaraSelectedObjectsDetails::GetSelectedScriptVar() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394095)

Комментарий исходника

```
Convenience wrapper to get a single selected UNiagaraScriptVariable. Assumes there is only one UNiagaraScriptVariable selected.
```

<a id="sym-400540"></a>

## UE::Niagara::Wizard::FModuleWizardPage::FModuleWizardPage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 23 · prototype

```
UE::Niagara::Wizard::FModuleWizardPage::FModuleWizardPage()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-400541"></a>

## UE::Niagara::Wizard::FModuleWizardPage::~FModuleWizardPage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 24 · prototype

```
UE::Niagara::Wizard::FModuleWizardPage::~FModuleWizardPage()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-400542"></a>

## UE::Niagara::Wizard::FModuleWizardPage::CanGoToNextPage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 27 · function

```
bool UE::Niagara::Wizard::FModuleWizardPage::CanGoToNextPage() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-400543"></a>

## UE::Niagara::Wizard::FModuleWizardPage::CanCompleteWizard

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 30 · function

```
bool UE::Niagara::Wizard::FModuleWizardPage::CanCompleteWizard() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-400544"></a>

## UE::Niagara::Wizard::FModuleWizardPage::GetContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 32 · prototype

```
UE_API TSharedRef<SWidget> UE::Niagara::Wizard::FModuleWizardPage::GetContent()
```

[Разбор связанной реализации](symbols-0395.md#sym-394662)

<a id="sym-400545"></a>

## UE::Niagara::Wizard::FModuleWizardPage::RefreshContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 35 · prototype

```
UE_API void UE::Niagara::Wizard::FModuleWizardPage::RefreshContent()
```

[Разбор связанной реализации](symbols-0395.md#sym-394663)

Комментарий исходника

```
called when the page is activated
```

<a id="sym-400546"></a>

## UE::Niagara::Wizard::FModuleWizardModel::FModuleWizardModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 44 · prototype

```
UE::Niagara::Wizard::FModuleWizardModel::FModuleWizardModel()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-400547"></a>

## UE::Niagara::Wizard::FModuleWizardModel::~FModuleWizardModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 45 · prototype

```
UE::Niagara::Wizard::FModuleWizardModel::~FModuleWizardModel()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-400548"></a>

## UE::Niagara::Wizard::FModuleWizardModel::GetModulesToCreate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 54 · prototype

```
UE_API TArray<FModuleCreationEntry> UE::Niagara::Wizard::FModuleWizardModel::GetModulesToCreate(UNiagaraNodeOutput * ProvidedOutputNode,int32 ProvidedTargetIndex,TSharedPtr<FNiagaraSystemViewModel> SystemModel,TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel)
```

Комментарий исходника

```
child classes can override this if they want to generate more than one module in the system or change the location of the generated module
```

<a id="sym-400549"></a>

## UE::Niagara::Wizard::FModuleWizardModel::GenerateNewModuleContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 57 · prototype

```
UE_API void UE::Niagara::Wizard::FModuleWizardModel::GenerateNewModuleContent(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel,const TArray<const UNiagaraNodeFunctionCall * > & PreviouslyCreatedModules)
```

[Разбор связанной реализации](symbols-0395.md#sym-394665)

Комментарий исходника

```
called when the scratch pad is generated and the graph can be modified, but before the scratch pad is added to the stack
```

<a id="sym-400550"></a>

## UE::Niagara::Wizard::FModuleWizardModel::UpdateModuleInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 60 · prototype

```
UE_API bool UE::Niagara::Wizard::FModuleWizardModel::UpdateModuleInputs(UNiagaraClipboardContent * NewModule,const TArray<const UNiagaraNodeFunctionCall * > & PreviouslyCreatedModules)
```

[Разбор связанной реализации](symbols-0395.md#sym-394666)

Комментарий исходника

```
called after the generated module is added to the stack - returning true will apply the modified clipboard content to the module inputs
```

<a id="sym-400551"></a>

## UE::Niagara::Wizard::FModuleWizardModel::GetIdentifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 63 · function

```
FName UE::Niagara::Wizard::FModuleWizardModel::GetIdentifier() const
```

AST · строки 63–63

```
63 Возвращает "ModuleWizardModel"
```

<a id="sym-400552"></a>

## UE::Niagara::Wizard::SNiagaraModuleWizard::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 76 · function

```
UE::Niagara::Wizard::SNiagaraModuleWizard::SLATE_BEGIN_ARGS(SNiagaraModuleWizard)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-400553"></a>

## UE::Niagara::Wizard::SNiagaraModuleWizard::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 77 · prototype

```
UE::Niagara::Wizard::SNiagaraModuleWizard::SLATE_EVENT(FSimpleDelegate,OnCreateModule)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-400554"></a>

## UE::Niagara::Wizard::SNiagaraModuleWizard::AddModulesToStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 81 · prototype

```
TArray<const UNiagaraNodeFunctionCall * > UE::Niagara::Wizard::SNiagaraModuleWizard::AddModulesToStack(TSharedPtr<FNiagaraSystemViewModel> SystemViewModel,UNiagaraNodeOutput * OutputNode,int32 TargetIndex,TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel,UNiagaraStackEditorData * StackEditorData)
```

[Разбор связанной реализации](symbols-0395.md#sym-394669)

<a id="sym-400555"></a>

## UE::Niagara::Wizard::SNiagaraModuleWizard::CanFinish

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 88 · prototype

```
bool UE::Niagara::Wizard::SNiagaraModuleWizard::CanFinish() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394670)

<a id="sym-400556"></a>

## UE::Niagara::Wizard::SNiagaraModuleWizard::OnFinished

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 89 · prototype

```
void UE::Niagara::Wizard::SNiagaraModuleWizard::OnFinished()
```

[Разбор связанной реализации](symbols-0395.md#sym-394671)

<a id="sym-400557"></a>

## UE::Niagara::Wizard::SNiagaraModuleWizard::CloseContainingWindow

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 90 · prototype

```
void UE::Niagara::Wizard::SNiagaraModuleWizard::CloseContainingWindow()
```

[Разбор связанной реализации](symbols-0395.md#sym-394672)

<a id="sym-400558"></a>

## UE::Niagara::Wizard::FModuleWizardGenerator::CreateWizardActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 106 · prototype

```
TArray<FAction> UE::Niagara::Wizard::FModuleWizardGenerator::CreateWizardActions(ENiagaraScriptUsage Usage)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400559"></a>

## UE::Niagara::Wizard::FModuleWizardGenerator::~FModuleWizardGenerator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 108 · prototype

```
UE::Niagara::Wizard::FModuleWizardGenerator::~FModuleWizardGenerator()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-400560"></a>

## UE::Niagara::Wizard::Utilities::FindSingleNodeChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 114 · function

```
NodeType * UE::Niagara::Wizard::Utilities::FindSingleNodeChecked(UNiagaraGraph * Graph)
```

AST · строки 114–121

```
116 Вызывает check(Graph)
117 Объявляет — TArray<NodeType*> NiagaraNodes;
118 Вызывает Graph->GetNodesOfClass(NiagaraNodes)
119 Вызывает check(NiagaraNodes.Num() == 1)
120 Возвращает NiagaraNodes[0]
```

<a id="sym-400561"></a>

## UE::Niagara::Wizard::Utilities::AddReadParameterPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 123 · prototype

```
UEdGraphPin * UE::Niagara::Wizard::Utilities::AddReadParameterPin(const FNiagaraTypeDefinition & Type,const FName & Name,UNiagaraNodeParameterMapGet * MapGetNode)
```

[Разбор связанной реализации](symbols-0395.md#sym-394673)

<a id="sym-400562"></a>

## UE::Niagara::Wizard::Utilities::AddWriteParameterPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 124 · prototype

```
UEdGraphPin * UE::Niagara::Wizard::Utilities::AddWriteParameterPin(const FNiagaraTypeDefinition & Type,const FName & Name,UNiagaraNodeParameterMapSet * MapSetNode)
```

[Разбор связанной реализации](symbols-0395.md#sym-394674)

<a id="sym-400563"></a>

## UE::Niagara::Wizard::Utilities::CreateDetailsView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 125 · prototype

```
TSharedRef<IDetailsView> UE::Niagara::Wizard::Utilities::CreateDetailsView()
```

[Разбор связанной реализации](symbols-0395.md#sym-394675)

<a id="sym-400564"></a>

## UE::Niagara::Wizard::Utilities::CreateDataInterfaceFunctionNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 126 · prototype

```
UNiagaraNodeFunctionCall * UE::Niagara::Wizard::Utilities::CreateDataInterfaceFunctionNode(const TSubclassOf<UNiagaraDataInterface> & DataInterfaceClass,const FName & FunctionName,UNiagaraGraph * Graph)
```

[Разбор связанной реализации](symbols-0395.md#sym-394676)

<a id="sym-400565"></a>

## UE::Niagara::Wizard::Utilities::CreateFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 127 · prototype

```
UNiagaraNodeFunctionCall * UE::Niagara::Wizard::Utilities::CreateFunctionCallNode(UNiagaraScript * FunctionScript,UNiagaraGraph * Graph)
```

[Разбор связанной реализации](symbols-0395.md#sym-394677)

<a id="sym-400566"></a>

## UE::Niagara::Wizard::Utilities::CreateOpNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 128 · prototype

```
UNiagaraNodeOp * UE::Niagara::Wizard::Utilities::CreateOpNode(const FName & OpName,UNiagaraGraph * Graph)
```

[Разбор связанной реализации](symbols-0395.md#sym-394678)

<a id="sym-400567"></a>

## UE::Niagara::Wizard::Utilities::SetDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 131 · function

```
void UE::Niagara::Wizard::Utilities::SetDefaultValue(UNiagaraGraph * Graph,const FName & VarName,const FNiagaraTypeDefinition & TypeDef,T Value)
```

AST · строки 131–142

```
133 Если (UNiagaraScriptVariable* ScriptVariable = Graph->GetScriptVariable(VarName))
136   Объявляет — FNiagaraVariable Var(TypeDef, FName("Var"));
137   Вызывает Var.SetValue(Value)
138   Записывает в ScriptVariable->DefaultMode значение ENiagaraDefaultMode::Value
139   Вызывает ScriptVariable->SetDefaultValueData(Var.GetData())
140   Вызывает Graph->ScriptVariableChanged(ScriptVariable->Variable)
```

<a id="sym-400568"></a>

## UE::Niagara::Wizard::Utilities::SetDefaultBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 143 · prototype

```
void UE::Niagara::Wizard::Utilities::SetDefaultBinding(UNiagaraGraph * Graph,const FName & VarName,const FName & DefaultBinding)
```

[Разбор связанной реализации](symbols-0395.md#sym-394679)

<a id="sym-400569"></a>

## UE::Niagara::Wizard::Utilities::SetTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/Wizard/SNiagaraModuleWizard.h, строка 144 · prototype

```
void UE::Niagara::Wizard::Utilities::SetTooltip(UNiagaraGraph * Graph,const FName & VarName,const FText & Tooltip)
```

[Разбор связанной реализации](symbols-0395.md#sym-394680)

<a id="sym-400570"></a>

## SNiagaraVariableSelector::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 37 · function

```
SNiagaraVariableSelector::SLATE_BEGIN_ARGS(SNiagaraVariableSelector)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-400571"></a>

## SNiagaraVariableSelector::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 38 · prototype

```
SNiagaraVariableSelector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-400572"></a>

## SNiagaraVariableSelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 40 · prototype

```
void SNiagaraVariableSelector::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InBaseProperty,FNiagaraVariableBase * InTarget,const TArray<TSharedPtr<FNiagaraVariableBase>> & InOptionsSource)
```

[Разбор связанной реализации](symbols-0401.md#sym-400578)

<a id="sym-400573"></a>

## SNiagaraVariableSelector::SetSourceArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 42 · prototype

```
void SNiagaraVariableSelector::SetSourceArray(TArray<TSharedPtr<FNiagaraVariableBase>> & InOptionsSource)
```

[Разбор связанной реализации](symbols-0401.md#sym-400579)

<a id="sym-400574"></a>

## SNiagaraVariableSelector::GetOnTargetChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 44 · function

```
FSimpleMulticastDelegate & SNiagaraVariableSelector::GetOnTargetChanged()
```

Границы Ctags · строки 44–44

```
44 Возвращает OnTargetChanged
```

<a id="sym-400575"></a>

## SNiagaraVariableSelector::OnComboOpening

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 47 · prototype

```
void SNiagaraVariableSelector::OnComboOpening()
```

[Разбор связанной реализации](symbols-0401.md#sym-400582)

<a id="sym-400576"></a>

## SNiagaraVariableSelector::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 49 · prototype

```
void SNiagaraVariableSelector::OnSelectionChanged(TSharedPtr<FNiagaraVariableBase> InNewSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0401.md#sym-400581)

<a id="sym-400577"></a>

## SNiagaraVariableSelector::GenerateAddElementRow

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 51 · prototype

```
TSharedRef<ITableRow> SNiagaraVariableSelector::GenerateAddElementRow(TSharedPtr<FNiagaraVariableBase> Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400580)

<a id="sym-400578"></a>

## SNiagaraVariableSelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 72 · function

```
void SNiagaraVariableSelector::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InBaseProperty,FNiagaraVariableBase * InTarget,const TArray<TSharedPtr<FNiagaraVariableBase>> & InOptionsSource)
```

AST · строки 72–134

```
74 Записывает в PropertyHandle значение InBaseProperty
75 Записывает в OptionsSourceList значение InOptionsSource
76 Записывает в Target значение InTarget
78 Вызывает SAssignNew(ElementsListView, SListView<TSharedPtr<FNiagaraVariableBase>>) .ListItemsSource(&OptionsSourceList) .OnSelectionChanged(this, &SNiagaraVariableSelector::OnSelectionChanged) .OnGenerateRow(this, &SNiagaraVariableSelector::GenerateAddElementRow) .SelectionMode(ESelectionMode::Single)
84 Вызывает ElementsListView->RequestListRefresh()
86 Записывает в ComboButtonWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(1.f, 1.f) [ FNiagaraParameterUtilities::GetParameterWidget(*Target, true, false) ]
97 Вызывает SAssignNew(ElementButton, SComboButton) .ButtonContent() [ ComboButtonWidget.ToSharedRef() ] .MenuContent() [ SNew(SListViewSelectorDropdownMenu<TSharedPtr<FNiagaraVariableBase>>, nullptr, ElementsListView) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(2) [ SNew(SBox) .WidthOverride(175) [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(400) .Padding(8.f) [ ElementsListView.ToSharedRef() ] ] ] ] ] .IsFocusable(true) .ContentPadding(FMargin(5, 0)) .OnComboBoxOpened(this, &SNiagaraVariableSelector::OnComboOpening)
128 Вызывает ElementsListView->EnableToolTipForceField(true)
130 Операция — ChildSlot [ ElementButton.ToSharedRef() ]
```

<a id="sym-400579"></a>

## SNiagaraVariableSelector::SetSourceArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 136 · function

```
void SNiagaraVariableSelector::SetSourceArray(TArray<TSharedPtr<FNiagaraVariableBase>> & InOptionsSource)
```

AST · строки 136–143

```
138 Записывает в OptionsSourceList значение InOptionsSource
139 Если (ElementsListView.IsValid())
141   Вызывает ElementsListView->RequestListRefresh()
```

<a id="sym-400580"></a>

## SNiagaraVariableSelector::GenerateAddElementRow

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 145 · function

```
TSharedRef<ITableRow> SNiagaraVariableSelector::GenerateAddElementRow(TSharedPtr<FNiagaraVariableBase> Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 145–158

```
147 Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.NoHoverTableRow")) .ShowSelection(true) [ SNew(SBox) .Padding(2.f) [ FNiagaraParameterUtilities::GetParameterWidget(*Entry, true, false) ] ]
```

<a id="sym-400581"></a>

## SNiagaraVariableSelector::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 160 · function

```
void SNiagaraVariableSelector::OnSelectionChanged(TSharedPtr<FNiagaraVariableBase> InNewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 160–174

```
162 Если (InNewSelection.IsValid() && (SelectInfo != ESelectInfo::OnNavigation))
164   Записывает в *Target значение *InNewSelection
165   Вызывает ElementButton->SetIsOpen(false, false)
167   Операция — ComboButtonWidget->GetSlot(0) [ FNiagaraParameterUtilities::GetParameterWidget(*Target, true, false) ]
172   Вызывает GetOnTargetChanged().Broadcast()
```

<a id="sym-400582"></a>

## SNiagaraVariableSelector::OnComboOpening

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 176 · function

```
void SNiagaraVariableSelector::OnComboOpening()
```

AST · строки 176–179

```
177 Пустое тело функции.
```

<a id="sym-400583"></a>

## FNiagaraDataChannelIslandsDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 183 · function

```
void FNiagaraDataChannelIslandsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 183–220

```
185 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
186 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
187 Если (SelectedObjects.Num() != 1)
189   Завершает вызов без значения
192 Объявляет — UObject* Obj = SelectedObjects[0].Get();
193 Объявляет — UNiagaraDataChannel_Islands* Islands = Cast<UNiagaraDataChannel_Islands>(Obj);
195 Если (Islands == nullptr)
197   Завершает вызов без значения
201 Объявляет — auto AddProperties = [](const TArray<TSharedRef<IPropertyHandle>>& Properties, IDetailCategoryBuilder& CategoryBuilder) { for(auto& Prop : Properties) { CategoryBuilder.AddProperty(Prop); } };
209 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
211 Объявляет — static const FName ChannelCategoryName = TEXT("Data Channel");
212 Объявляет — IDetailCategoryBuilder& ChannelCategoryBuilder = DetailBuilder.EditCategory(ChannelCategoryName);
213 Вызывает ChannelCategoryBuilder.GetDefaultProperties(Properties)
214 Вызывает AddProperties(Properties, ChannelCategoryBuilder)
216 Объявляет — static const FName IslandsCategoryName = TEXT("Islands");
217 Объявляет — IDetailCategoryBuilder& IslandsCategoryBuilder = DetailBuilder.EditCategory(IslandsCategoryName);
218 Вызывает IslandsCategoryBuilder.GetDefaultProperties(Properties)
219 Вызывает AddProperties(Properties, IslandsCategoryBuilder)
```

<a id="sym-400584"></a>

## FNiagaraDataChannelIslandsDetails::CustomizeDetails::__anon6c73447a0102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 202 · function

```
FNiagaraDataChannelIslandsDetails::CustomizeDetails::__anon6c73447a0102(const TArray<TSharedRef<IPropertyHandle>>& Properties, IDetailCategoryBuilder& CategoryBuilder)
```

Лямбда AST · строки 202–207

```
201 Захват лямбды — []
203 Перебор — for(auto& Prop : Properties)
205   Вызывает CategoryBuilder.AddProperty(Prop)
```

<a id="sym-400585"></a>

## FNiagaraDataChannelIslandsDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 222 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataChannelIslandsDetails::MakeInstance()
```

AST · строки 222–225

```
224 Возвращает MakeShared<FNiagaraDataChannelIslandsDetails>()
```

<a id="sym-400586"></a>

## FNiagaraDataInterfaceDataChannelReadDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 230 · function

```
void FNiagaraDataInterfaceDataChannelReadDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 230–255

```
232 Вызывает FNiagaraDataInterfaceDetailsBase::CustomizeDetails(DetailBuilder)
234 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
235 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
236 Если (SelectedObjects.Num() != 1 || SelectedObjects[0]->IsA<UNiagaraDataInterfaceDataChannelRead>() == false)
238   Завершает вызов без значения
241 Объявляет — UNiagaraDataInterfaceDataChannelRead* ReadDataInterface = CastChecked<UNiagaraDataInterfaceDataChannelRead>(SelectedObjects[0].Get());
242 Записывает в ReadDataInterfaceWeak значение ReadDataInterface
243 Записывает в NiagaraSystemWeak значение ReadDataInterface->GetTypedOuter<UNiagaraSystem>()
245 Объявляет — static const FName ReadCategoryName = TEXT("DataChannelRead");
246 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(ReadCategoryName);
248 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
249 Вызывает CategoryBuilder.GetDefaultProperties(Properties, true, true)
250 Перебор — for (const TSharedRef<IPropertyHandle>& PropertyHandle : Properties)
252   Вызывает PropertyHandle->GetProperty()
253   Вызывает CategoryBuilder.AddProperty(PropertyHandle)
```

<a id="sym-400587"></a>

## FNiagaraDataInterfaceDataChannelReadDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 257 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceDataChannelReadDetails::MakeInstance()
```

AST · строки 257–260

```
259 Возвращает MakeShared<FNiagaraDataInterfaceDataChannelReadDetails>()
```

<a id="sym-400588"></a>

## FNiagaraDataChannelBPNodeDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 262 · function

```
void FNiagaraDataChannelBPNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 262–330

```
264 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
265 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
266 Если (SelectedObjects.Num() != 1)
268   Завершает вызов без значения
271 Объявляет — UObject* Obj = SelectedObjects[0].Get();
272 Объявляет — UK2Node_DataChannelBase* Node = Cast<UK2Node_DataChannelBase>(Obj);
273 Если (Node == nullptr || Node->GetDataChannel() == nullptr)
275   Завершает вызов без значения
278 Объявляет — UNiagaraDataChannel* DataChannel = Node->GetDataChannel();
279 Объявляет — IDetailCategoryBuilder& ChannelCategoryBuilder = DetailBuilder.EditCategory(TEXT("Data Channel"));
280 Перебор — for (const FNiagaraDataChannelVariable& Var : DataChannel->GetVariables())
282   Объявляет — TWeakObjectPtr<UK2Node_DataChannelBase> NodePtr(Node);
283   Объявляет — FGuid VarGuid = Var.Version;
284   Объявляет — auto CheckStateChanged = [NodePtr, VarGuid](const ECheckBoxState NewState) { if (UK2Node_DataChannelBase* Node = NodePtr.Get()) { FScopedTransaction Transaction(LOCTEXT("ChangeAttributeAccess", "Change data channel attribute access")); Node->Modify(); if (NewState == ECheckBoxState::Checked) { Node->IgnoredVariables.Remove(VarGuid); Node->ReconstructNode(); } else if (NewState == ECheckBoxState::Unchecked) { Node->IgnoredVariables.Add(VarGuid); Node->ReconstructNode(); } } };
302   Объявляет — auto SPCheckState = [NodePtr, VarGuid]() { if (UK2Node_DataChannelBase* Node = NodePtr.Get()) { return Node->IgnoredVariables.Contains(VarGuid) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; } return ECheckBoxState::Undetermined; };
311   Объявляет — FDetailWidgetRow& Row = ChannelCategoryBuilder.AddCustomRow(FText::FromName(Var.GetName()));
312   Операция — Row.NameWidget [ SNew(STextBlock) .Text(FText::FromName(Var.GetName())) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
318   Операция — Row.ValueWidget [ SNew(SCheckBox) .OnCheckStateChanged_Lambda(CheckStateChanged) .IsChecked_Lambda(SPCheckState) [ SNew(STextBlock) .Text(LOCTEXT("AsPinText", "(As pin)")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-400589"></a>

## FNiagaraDataChannelBPNodeDetails::CustomizeDetails::__anon6c73447a0202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 285 · function

```
FNiagaraDataChannelBPNodeDetails::CustomizeDetails::__anon6c73447a0202(const ECheckBoxState NewState)
```

Лямбда AST · строки 285–301

```
284 Захват лямбды — [NodePtr, VarGuid]
286 Если (UK2Node_DataChannelBase* Node = NodePtr.Get())
288   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeAttributeAccess", "Change data channel attribute access"));
289   Вызывает Node->Modify()
290   Если (NewState == ECheckBoxState::Checked)
292     Вызывает Node->IgnoredVariables.Remove(VarGuid)
293     Вызывает Node->ReconstructNode()
295   Иначе
295     Если (NewState == ECheckBoxState::Unchecked)
297       Вызывает Node->IgnoredVariables.Add(VarGuid)
298       Вызывает Node->ReconstructNode()
```

<a id="sym-400590"></a>

## FNiagaraDataChannelBPNodeDetails::CustomizeDetails::__anon6c73447a0302

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 303 · function

```
FNiagaraDataChannelBPNodeDetails::CustomizeDetails::__anon6c73447a0302()
```

Лямбда AST · строки 303–309

```
302 Захват лямбды — [NodePtr, VarGuid]
304 Если (UK2Node_DataChannelBase* Node = NodePtr.Get())
306   Возвращает Node->IgnoredVariables.Contains(VarGuid) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
308 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-400591"></a>

## FNiagaraDataChannelBPNodeDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.cpp, строка 332 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataChannelBPNodeDetails::MakeInstance()
```

AST · строки 332–335

```
334 Возвращает MakeShared<FNiagaraDataChannelBPNodeDetails>()
```

<a id="sym-400592"></a>

## FNiagaraDataChannelIslandsDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.h, строка 19 · prototype

```
void FNiagaraDataChannelIslandsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400583)

<a id="sym-400593"></a>

## FNiagaraDataChannelIslandsDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataChannelIslandsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400585)

<a id="sym-400594"></a>

## FNiagaraDataInterfaceDataChannelReadDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.h, строка 32 · prototype

```
void FNiagaraDataInterfaceDataChannelReadDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400586)

<a id="sym-400595"></a>

## FNiagaraDataInterfaceDataChannelReadDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.h, строка 33 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceDataChannelReadDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400587)

<a id="sym-400596"></a>

## FNiagaraDataChannelBPNodeDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.h, строка 46 · prototype

```
void FNiagaraDataChannelBPNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400588)

<a id="sym-400597"></a>

## FNiagaraDataChannelBPNodeDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataChannelDetails.h, строка 47 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataChannelBPNodeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400591)

<a id="sym-400598"></a>

## FNiagaraCurveDetailsTreeItem::FNiagaraCurveDetailsTreeItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 65 · function

```
FNiagaraCurveDetailsTreeItem::FNiagaraCurveDetailsTreeItem(UObject * InCurveOwnerObject,UNiagaraDataInterfaceCurveBase::FCurveData InCurveData,EAxisList::Type InCurveAxis)
```

AST · строки 65–70

```
66 Инициализирует — : CurveOwnerObject(InCurveOwnerObject) , CurveData(InCurveData) , CurveAxis(InCurveAxis)
69 Пустое тело функции.
```

<a id="sym-400599"></a>

## FNiagaraCurveDetailsTreeItem::GetCurveOwnerObject

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 72 · function

```
UObject * FNiagaraCurveDetailsTreeItem::GetCurveOwnerObject() const
```

Возвращает результат CurveOwnerObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает CurveOwnerObject.Get()
```

<a id="sym-400600"></a>

## FNiagaraCurveDetailsTreeItem::GetCurve

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 77 · function

```
FRichCurve * FNiagaraCurveDetailsTreeItem::GetCurve() const
```

AST · строки 77–80

```
79 Возвращает CurveOwnerObject.IsValid() ? CurveData.Curve : nullptr
```

<a id="sym-400601"></a>

## FNiagaraCurveDetailsTreeItem::GenerateCurveEditorTreeWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 82 · function

```
TSharedPtr<SWidget> FNiagaraCurveDetailsTreeItem::GenerateCurveEditorTreeWidget(const FName & InColumnName,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 82–139

```
84 Если (InColumnName == ColumnNames.Label)
86   Объявляет — FText CurveDisplayName;
87   Объявляет — FText CurveToolTipText;
88   Объявляет — FLinearColor CurveDisplayColor;
90   Если (CurveAxis != EAxisList::None)
92     Записывает в CurveDisplayName значение AxisDisplayInfo::GetAxisDisplayNameShort(CurveAxis)
93     Записывает в CurveToolTipText значение AxisDisplayInfo::GetAxisDisplayName(CurveAxis)
94     Записывает в CurveDisplayColor значение AxisDisplayInfo::GetAxisColor(CurveAxis)
96   Иначе
98     Записывает в CurveDisplayName значение FText::FromName(CurveData.Name)
99     Записывает в CurveDisplayColor значение CurveData.Color
102   Объявляет — TSharedRef<SHorizontalBox> LabelBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 5, 0) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.8")) .Text(FEditorFontGlyphs::Circle) .ColorAndOpacity(FSlateColor(CurveDisplayColor)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredHeight(22) [ SNew(STextBlock) .Text(CurveDisplayName) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.CurveComponentText") ] ];
126   Если (CurveToolTipText.IsEmptyOrWhitespace() == false)
128     Вызывает LabelBox->SetToolTipText(CurveToolTipText)
131   Возвращает LabelBox
133 Иначе
133   Если (InColumnName == ColumnNames.PinHeader)
135     Возвращает SNew(SCurveEditorTreePin, InCurveEditor, InTreeItemID, TableRow)
138 Возвращает nullptr
```

<a id="sym-400602"></a>

## FNiagaraCurveDetailsTreeItem::CreateCurveModels

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 141 · function

```
void FNiagaraCurveDetailsTreeItem::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 141–157

```
143 Если (CurveOwnerObject.IsValid() == false)
145   Завершает вызов без значения
148 Объявляет — TUniquePtr<FRichCurveEditorModelRaw> NewCurve = MakeUnique<FRichCurveEditorModelRaw>(CurveData.Curve, CurveOwnerObject.Get());
149 Если (CurveData.Name != NAME_None)
151   Вызывает NewCurve->SetShortDisplayName(FText::FromName(CurveData.Name))
152   Вызывает NewCurve->SetChannelName(CurveData.Name)
154 Вызывает NewCurve->SetColor(CurveData.Color)
155 Вызывает NewCurve->OnCurveModified().AddSP(this, &FNiagaraCurveDetailsTreeItem::CurveChanged)
156 Вызывает OutCurveModels.Add(MoveTemp(NewCurve))
```

<a id="sym-400603"></a>

## FNiagaraCurveDetailsTreeItem::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 159 · function

```
bool FNiagaraCurveDetailsTreeItem::PassesFilter(const FCurveEditorTreeFilter * InFilter) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–159

```
159 Возвращает true
```

<a id="sym-400604"></a>

## FNiagaraCurveDetailsTreeItem::OnCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 161 · function

```
FSimpleMulticastDelegate & FNiagaraCurveDetailsTreeItem::OnCurveChanged()
```

Границы Ctags · строки 161–164

```
163 Возвращает CurveChangedDelegate
```

<a id="sym-400605"></a>

## FNiagaraCurveDetailsTreeItem::CurveChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 167 · function

```
void FNiagaraCurveDetailsTreeItem::CurveChanged()
```

Передаёт управление CurveChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает CurveChangedDelegate.Broadcast()
```

<a id="sym-400606"></a>

## GetCurveFromPropertyHandle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 179 · function

```
FRichCurve * GetCurveFromPropertyHandle(TSharedPtr<IPropertyHandle> Handle)
```

AST · строки 179–184

```
181 Объявляет — TArray<void*> RawData;
182 Вызывает Handle->AccessRawData(RawData)
183 Возвращает RawData.Num() == 1 ? static_cast<FRichCurve*>(RawData[0]) : nullptr
```

<a id="sym-400607"></a>

## SNiagaraDataInterfaceCurveEditor::FDataInterfaceCurveEditorBounds::FDataInterfaceCurveEditorBounds

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 191 · function

```
SNiagaraDataInterfaceCurveEditor::FDataInterfaceCurveEditorBounds::FDataInterfaceCurveEditorBounds(TSharedRef<FNiagaraStackCurveEditorOptions> InStackCurveEditorOptions)
```

AST · строки 191–194

```
192 Инициализирует — : StackCurveEditorOptions(InStackCurveEditorOptions)
193 Пустое тело функции.
```

<a id="sym-400608"></a>

## SNiagaraDataInterfaceCurveEditor::FDataInterfaceCurveEditorBounds::GetInputBounds

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 196 · function

```
void SNiagaraDataInterfaceCurveEditor::FDataInterfaceCurveEditorBounds::GetInputBounds(double & OutMin,double & OutMax) const
```

AST · строки 196–200

```
198 Записывает в OutMin значение StackCurveEditorOptions->GetViewMinInput()
199 Записывает в OutMax значение StackCurveEditorOptions->GetViewMaxInput()
```

<a id="sym-400609"></a>

## SNiagaraDataInterfaceCurveEditor::FDataInterfaceCurveEditorBounds::SetInputBounds

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 202 · function

```
void SNiagaraDataInterfaceCurveEditor::FDataInterfaceCurveEditorBounds::SetInputBounds(double InMin,double InMax)
```

AST · строки 202–205

```
204 Вызывает StackCurveEditorOptions->SetInputViewRange((float)InMin, (float)InMax)
```

<a id="sym-400610"></a>

## SNiagaraDataInterfaceCurveEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 212 · function

```
SNiagaraDataInterfaceCurveEditor::SLATE_BEGIN_ARGS(SNiagaraDataInterfaceCurveEditor)
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-400611"></a>

## SNiagaraDataInterfaceCurveEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 213 · function

```
SNiagaraDataInterfaceCurveEditor::SLATE_END_ARGS()
```

Границы Ctags · строки 213–319

```
220 Записывает в CurveProperties значение InCurveProperties
221 Записывает в StackCurveEditorOptions значение InStackCurveEditorOptions
223 Объявляет — TArray<UObject*> OuterObjects;
224 Вызывает CurveProperties[0]->GetOuterObjects(OuterObjects)
225 Объявляет — UNiagaraDataInterfaceCurveBase* CurveOwnerObject = Cast<UNiagaraDataInterfaceCurveBase>(OuterObjects[0]);
226 Если (CurveOwnerObject == nullptr)
228   Завершает вызов без значения
231 Если (StackCurveEditorOptions->GetNeedsInitializeView())
233   Вызывает InitializeView()
236 Объявляет — UNiagaraEditorSettings* EditorSettings = GetMutableDefault<UNiagaraEditorSettings>();
237 Записывает в CurveEditor значение MakeShared<FCurveEditor>()
238 Объявляет — FCurveEditorInitParams InitParams;
239 Вызывает InitParams.ResolveCurveModelDelegate.BindStatic(&UE::NiagaraEditorWidgets::ResolveNiagaraCurveModel)
240 Вызывает CurveEditor->InitCurveEditor(InitParams)
241 Объявляет — TAttribute<bool>::FGetter InputSnapEnabledGetter = TAttribute<bool>::FGetter::CreateUObject(EditorSettings, &UNiagaraEditorSettings::IsCurveInputSnapEnabled);
242 Объявляет — TAttribute<bool>::FGetter OutputSnapEnabledGetter = TAttribute<bool>::FGetter::CreateUObject(EditorSettings, &UNiagaraEditorSettings::IsCurveOutputSnapEnabled);
243 Записывает в CurveEditor->InputSnapEnabledAttribute значение TAttribute<bool>::Create(InputSnapEnabledGetter)
244 Записывает в CurveEditor->OutputSnapEnabledAttribute значение TAttribute<bool>::Create(OutputSnapEnabledGetter)
245 Вызывает CurveEditor->OnInputSnapEnabledChanged.BindUObject(EditorSettings, &UNiagaraEditorSettings::SetCurveInputSnapEnabled)
246 Вызывает CurveEditor->OnOutputSnapEnabledChanged.BindUObject(EditorSettings, &UNiagaraEditorSettings::SetCurveOutputSnapEnabled)
247 Записывает в CurveEditor->GridLineLabelFormatXAttribute значение LOCTEXT("GridXLabelFormat", "{0}")
250 Объявляет — TUniquePtr<ICurveEditorBounds> EditorBounds = MakeUnique<FDataInterfaceCurveEditorBounds>(InStackCurveEditorOptions);
251 Вызывает CurveEditor->SetBounds(MoveTemp(EditorBounds))
253 Объявляет — TSharedPtr<SCurveEditorTree> CurveEditorTree;
254 Записывает в CurveEditorPanel значение SNew(SCurveEditorPanel, CurveEditor.ToSharedRef()) .MinimumViewPanelHeight(50.0f) .TreeContent() [ CurveProperties.Num() == 1 ? SNullWidget::NullWidget : SAssignNew(CurveEditorTree, SCurveEditorTree, CurveEditor) .SelectColumnWidth(0) ]
264 Объявляет — TArray<UNiagaraDataInterfaceCurveBase::FCurveData> CurveDatas;
265 Вызывает CurveOwnerObject->GetCurveData(CurveDatas)
266 Объявляет — TArray<FCurveEditorTreeItemID> TreeItemIds;
267 Объявляет — int32 CurveComponentIndex = 0;
268 Перебор — for (const UNiagaraDataInterfaceCurveBase::FCurveData& CurveData : CurveDatas)
270   Объявляет — EAxisList::Type CurveAxis = FNiagaraEditorUtilities::VectorComponentToAxis(CurveDatas.Num(), CurveComponentIndex);
271   Объявляет — TSharedRef<FNiagaraCurveDetailsTreeItem> TreeItem = MakeShared<FNiagaraCurveDetailsTreeItem>(CurveOwnerObject, CurveData, CurveAxis);
272   Вызывает TreeItem->OnCurveChanged().AddSP(this, &SNiagaraDataInterfaceCurveEditor::CurveChanged, TWeakPtr<FNiagaraCurveDetailsTreeItem>(TreeItem))
273   Объявляет — FCurveEditorTreeItem* NewItem = CurveEditor->AddTreeItem(FCurveEditorTreeItemID::Invalid());
274   Вызывает NewItem->SetStrongItem(TreeItem)
275   Вызывает TreeItemIds.Add(NewItem->GetID())
276   Перебор — for (const FCurveModelID& CurveModel : NewItem->GetOrCreateCurves(CurveEditor.Get()))
278     Вызывает CurveEditor->PinCurve(CurveModel)
280   Операция — CurveComponentIndex++
283 Объявляет — float KeySelectorLeftPadding = CurveProperties.Num() == 1 ? 0 : 7;
284 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 0, 0, 5) [ CurveEditorPanel.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(KeySelectorLeftPadding, 0, 8, 0) [ SNew(SNiagaraCurveKeySelector, CurveEditor, TreeItemIds, CurveEditorTree) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(STextBlock) .Text(LOCTEXT("KeyLabel", "Key Data")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ CurveEditorPanel->GetKeyDetailsView().ToSharedRef() ] ] ]
```

<a id="sym-400612"></a>

## SNiagaraDataInterfaceCurveEditor::GetCommands

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 321 · function

```
TSharedPtr<FUICommandList> SNiagaraDataInterfaceCurveEditor::GetCommands()
```

Возвращает результат CurveEditor->GetCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает CurveEditor->GetCommands()
```

<a id="sym-400613"></a>

## SNiagaraDataInterfaceCurveEditor::GetEditor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 326 · function

```
TSharedPtr<FCurveEditor> SNiagaraDataInterfaceCurveEditor::GetEditor()
```

AST · строки 326–329

```
328 Возвращает CurveEditor
```

<a id="sym-400614"></a>

## SNiagaraDataInterfaceCurveEditor::InitializeView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 332 · function

```
void SNiagaraDataInterfaceCurveEditor::InitializeView()
```

AST · строки 332–401

```
334 Объявляет — bool bHasKeys = false;
335 Объявляет — float ViewMinInput = TNumericLimits<float>::Max();
336 Объявляет — float ViewMaxInput = TNumericLimits<float>::Lowest();
337 Объявляет — float ViewMinOutput = TNumericLimits<float>::Max();
338 Объявляет — float ViewMaxOutput = TNumericLimits<float>::Lowest();
340 Перебор — for (TSharedRef<IPropertyHandle> CurveProperty : CurveProperties)
342   Объявляет — FRealCurve* Curve = GetCurveFromPropertyHandle(CurveProperty);
343   Цикл — for(auto KeyIterator = Curve->GetKeyHandleIterator(); KeyIterator; ++KeyIterator)
345     Объявляет — float KeyTime = Curve->GetKeyTime(*KeyIterator);
346     Объявляет — float KeyValue = Curve->GetKeyValue(*KeyIterator);
347     Записывает в ViewMinInput значение FMath::Min(ViewMinInput, KeyTime)
348     Записывает в ViewMaxInput значение FMath::Max(ViewMaxInput, KeyTime)
349     Записывает в ViewMinOutput значение FMath::Min(ViewMinOutput, KeyValue)
350     Записывает в ViewMaxOutput значение FMath::Max(ViewMaxOutput, KeyValue)
351     Записывает в bHasKeys значение true
355 Если (bHasKeys == false)
357   Записывает в ViewMinInput значение 0
358   Записывает в ViewMaxInput значение 1
359   Записывает в ViewMinOutput значение 0
360   Записывает в ViewMaxOutput значение 1
363 Если (FMath::IsNearlyEqual(ViewMinInput, ViewMaxInput))
365   Если (FMath::IsWithinInclusive(ViewMinInput, 0.0f, 1.0f))
367     Записывает в ViewMinInput значение 0
368     Записывает в ViewMaxInput значение 1
370   Иначе
372     Обновляет ViewMinInput операцией -= с 0.5f
373     Обновляет ViewMaxInput операцией += с 0.5f
377 Если (FMath::IsNearlyEqual(ViewMinOutput, ViewMaxOutput))
379   Если (FMath::IsWithinInclusive(ViewMinOutput, 0.0f, 1.0f))
381     Записывает в ViewMinOutput значение 0
382     Записывает в ViewMaxOutput значение 1
384   Иначе
386     Обновляет ViewMinOutput операцией -= с 0.5f
387     Обновляет ViewMaxOutput операцией += с 0.5f
391 Объявляет — float ViewInputRange = ViewMaxInput - ViewMinInput;
392 Объявляет — float ViewOutputRange = ViewMaxOutput - ViewMinOutput;
393 Объявляет — float ViewInputPadding = ViewInputRange * .05f;
394 Объявляет — float ViewOutputPadding = ViewOutputRange * .05f;
396 Вызывает StackCurveEditorOptions->InitializeView( ViewMinInput - ViewInputPadding, ViewMaxInput + ViewInputPadding, ViewMinOutput - ViewOutputPadding, ViewMaxOutput + ViewOutputPadding)
```

<a id="sym-400615"></a>

## SNiagaraDataInterfaceCurveEditor::CurveChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 403 · function

```
void SNiagaraDataInterfaceCurveEditor::CurveChanged(TWeakPtr<FNiagaraCurveDetailsTreeItem> TreeItemWeak)
```

AST · строки 403–422

```
405 Объявляет — TSharedPtr<FNiagaraCurveDetailsTreeItem> TreeItem = TreeItemWeak.Pin();
406 Если (TreeItem.IsValid())
408   Объявляет — UNiagaraDataInterfaceCurveBase* EditedCurveOwner = Cast<UNiagaraDataInterfaceCurveBase>(TreeItem->GetCurveOwnerObject());
409   Если (EditedCurveOwner != nullptr)
411     Вызывает EditedCurveOwner->UpdateLUT()
412     Перебор — for (TSharedRef<IPropertyHandle> CurveProperty : CurveProperties)
414       Если (GetCurveFromPropertyHandle(CurveProperty) == TreeItem->GetCurve())
416         Вызывает CurveProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
417         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-400616"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 435 · prototype

```
FNiagaraColorCurveDataInterfaceCurveOwner::DECLARE_MULTICAST_DELEGATE_OneParam(FOnColorCurveChanged,TArray<FRichCurve * >)
```

Явное объявление · строки 435–435

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnColorCurveChanged,TArray<FRichCurve * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-400617"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::FNiagaraColorCurveDataInterfaceCurveOwner

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 438 · function

```
FNiagaraColorCurveDataInterfaceCurveOwner::FNiagaraColorCurveDataInterfaceCurveOwner(UNiagaraDataInterfaceColorCurve & InDataInterface)
```

AST · строки 438–453

```
440 Записывает в DataInterfaceWeak значение &InDataInterface
442 Вызывает ConstCurves.Add(FRichCurveEditInfoConst(&InDataInterface.RedCurve, "Red"))
443 Вызывает ConstCurves.Add(FRichCurveEditInfoConst(&InDataInterface.GreenCurve, "Green"))
444 Вызывает ConstCurves.Add(FRichCurveEditInfoConst(&InDataInterface.BlueCurve, "Blue"))
445 Вызывает ConstCurves.Add(FRichCurveEditInfoConst(&InDataInterface.AlphaCurve, "Alpha"))
447 Вызывает Curves.Add(FRichCurveEditInfo(&InDataInterface.RedCurve, "Red"))
448 Вызывает Curves.Add(FRichCurveEditInfo(&InDataInterface.GreenCurve, "Green"))
449 Вызывает Curves.Add(FRichCurveEditInfo(&InDataInterface.BlueCurve, "Blue"))
450 Вызывает Curves.Add(FRichCurveEditInfo(&InDataInterface.AlphaCurve, "Alpha"))
452 Вызывает Owners.Add(&InDataInterface)
```

<a id="sym-400618"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::GetCurves

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 457 · function

```
TArray<FRichCurveEditInfoConst> FNiagaraColorCurveDataInterfaceCurveOwner::GetCurves() const
```

AST · строки 457–460

```
459 Возвращает ConstCurves
```

<a id="sym-400619"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::GetCurves

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 462 · function

```
void FNiagaraColorCurveDataInterfaceCurveOwner::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> OutCurves) const
```

AST · строки 462–468

```
464 Перебор — for (const FRichCurveEditInfoConst& ConstCurve: ConstCurves)
466   Вызывает OutCurves.Add(ConstCurve)
```

<a id="sym-400620"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::GetCurves

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 470 · function

```
TArray<FRichCurveEditInfo> FNiagaraColorCurveDataInterfaceCurveOwner::GetCurves()
```

AST · строки 470–473

```
472 Возвращает Curves
```

<a id="sym-400621"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::ModifyOwner

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 475 · function

```
void FNiagaraColorCurveDataInterfaceCurveOwner::ModifyOwner()
```

AST · строки 475–481

```
477 Если (DataInterfaceWeak.IsValid())
479   Вызывает DataInterfaceWeak->Modify()
```

<a id="sym-400622"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::GetOwners

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 483 · function

```
TArray<const UObject * > FNiagaraColorCurveDataInterfaceCurveOwner::GetOwners() const
```

AST · строки 483–486

```
485 Возвращает Owners
```

<a id="sym-400623"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::MakeTransactional

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 488 · function

```
void FNiagaraColorCurveDataInterfaceCurveOwner::MakeTransactional()
```

AST · строки 488–488

```
488 Пустое тело функции.
```

<a id="sym-400624"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::OnCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 490 · function

```
void FNiagaraColorCurveDataInterfaceCurveOwner::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 490–501

```
492 Объявляет — TArray<FRichCurve*> ChangedCurves;
493 Перебор — for (const FRichCurveEditInfo& ChangedCurveEditInfo : ChangedCurveEditInfos)
495   Вызывает ChangedCurves.Add((FRichCurve*)ChangedCurveEditInfo.CurveToEdit)
497 Если (ChangedCurves.Num() > 0)
499   Вызывает OnColorCurveChangedDelegate.Broadcast(ChangedCurves)
```

<a id="sym-400625"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::IsLinearColorCurve

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 503 · function

```
bool FNiagaraColorCurveDataInterfaceCurveOwner::IsLinearColorCurve() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 503–506

```
505 Возвращает true
```

<a id="sym-400626"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::GetLinearColorValue

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 508 · function

```
FLinearColor FNiagaraColorCurveDataInterfaceCurveOwner::GetLinearColorValue(float InTime) const
```

AST · строки 508–519

```
510 Если (DataInterfaceWeak.IsValid())
512   Возвращает FLinearColor( DataInterfaceWeak->RedCurve.Eval(InTime), DataInterfaceWeak->GreenCurve.Eval(InTime), DataInterfaceWeak->BlueCurve.Eval(InTime), DataInterfaceWeak->AlphaCurve.Eval(InTime))
518 Возвращает FLinearColor::White
```

<a id="sym-400627"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::HasAnyAlphaKeys

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 521 · function

```
bool FNiagaraColorCurveDataInterfaceCurveOwner::HasAnyAlphaKeys() const
```

AST · строки 521–524

```
523 Возвращает DataInterfaceWeak.IsValid() && DataInterfaceWeak->AlphaCurve.GetNumKeys() != 0
```

<a id="sym-400628"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::IsValidCurve

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 526 · function

```
bool FNiagaraColorCurveDataInterfaceCurveOwner::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

Возвращает результат Curves.Contains с аргументами CurveInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает Curves.Contains(CurveInfo)
```

<a id="sym-400629"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::GetCurveColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 531 · function

```
FLinearColor FNiagaraColorCurveDataInterfaceCurveOwner::GetCurveColor(FRichCurveEditInfo CurveInfo) const
```

AST · строки 531–534

```
533 Возвращает FLinearColor::White
```

<a id="sym-400630"></a>

## FNiagaraColorCurveDataInterfaceCurveOwner::OnColorCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 536 · function

```
FOnColorCurveChanged & FNiagaraColorCurveDataInterfaceCurveOwner::OnColorCurveChanged()
```

Границы Ctags · строки 536–539

```
538 Возвращает OnColorCurveChangedDelegate
```

<a id="sym-400631"></a>

## SNiagaraDataInterfaceGradientEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 552 · function

```
SNiagaraDataInterfaceGradientEditor::SLATE_BEGIN_ARGS(SNiagaraDataInterfaceGradientEditor)
```

AST · строки 552–552

```
552 Пустое тело функции.
```

<a id="sym-400632"></a>

## SNiagaraDataInterfaceGradientEditor::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 553 · function

```
SNiagaraDataInterfaceGradientEditor::SLATE_END_ARGS()
```

Границы Ctags · строки 553–582

```
560 Объявляет — UNiagaraDataInterfaceColorCurve* ColorCurveDataInterface = Cast<UNiagaraDataInterfaceColorCurve>(InDataInterface);
561 Если (ensureMsgf(ColorCurveDataInterface != nullptr, TEXT("Only UNiagaraDataInterfaceColorCurve is currently supported.")))
563   Записывает в ColorCurveDataInterfaceWeak значение ColorCurveDataInterface
564   Записывает в CurveProperties значение InCurveProperties
565   Записывает в ColorCurveOwner значение MakeShared<FNiagaraColorCurveDataInterfaceCurveOwner>(*ColorCurveDataInterface)
566   Вызывает ColorCurveOwner->OnColorCurveChanged().AddSP(this, &SNiagaraDataInterfaceGradientEditor::ColorCurveChanged)
567   Объявляет — TSharedRef<SColorGradientEditor> GradientEditor = SNew(SColorGradientEditor) .ViewMinInput(0.0f) .ViewMaxInput(1.0f) .ClampStopsToViewRange(true);
572   Вызывает GradientEditor->SetCurveOwner(ColorCurveOwner.Get())
573   Операция — ChildSlot [ SNew(SBox) .Padding(0, 2, 5, 2) [ GradientEditor ] ]
```

<a id="sym-400633"></a>

## SNiagaraDataInterfaceGradientEditor::ClampKeyTimes

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 585 · function

```
void SNiagaraDataInterfaceGradientEditor::ClampKeyTimes(FRichCurve & Curve)
```

AST · строки 585–598

```
587 Цикл — for (auto It = Curve.GetKeyHandleIterator(); It; ++It)
589   Если (Curve.GetKeyTime(*It) < 0)
591     Вызывает Curve.SetKeyTime(*It, 0)
593   Если (Curve.GetKeyTime(*It) > 1)
595     Вызывает Curve.SetKeyTime(*It, 1)
```

<a id="sym-400634"></a>

## SNiagaraDataInterfaceGradientEditor::ColorCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 600 · function

```
void SNiagaraDataInterfaceGradientEditor::ColorCurveChanged(TArray<FRichCurve * > ChangedCurves)
```

AST · строки 600–622

```
602 Объявляет — UNiagaraDataInterfaceColorCurve* ColorCurveDataInterface = ColorCurveDataInterfaceWeak.Get();
603 Если (ColorCurveDataInterface != nullptr)
605   Вызывает ClampKeyTimes(ColorCurveDataInterface->RedCurve)
606   Вызывает ClampKeyTimes(ColorCurveDataInterface->GreenCurve)
607   Вызывает ClampKeyTimes(ColorCurveDataInterface->BlueCurve)
608   Вызывает ClampKeyTimes(ColorCurveDataInterface->AlphaCurve)
610   Вызывает ColorCurveDataInterface->UpdateLUT()
611   Перебор — for (FRichCurve* ChangedCurve : ChangedCurves)
613     Перебор — for (TSharedRef<IPropertyHandle> CurveProperty : CurveProperties)
615       Если (GetCurveFromPropertyHandle(CurveProperty) == ChangedCurve)
617         Вызывает CurveProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-400635"></a>

## FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 633 · function

```
void FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 633–804

```
635 Записывает в CustomDetailBuilder значение &DetailBuilder
636 Вызывает FNiagaraDataInterfaceDetailsBase::CustomizeDetails(DetailBuilder)
639 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
640 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
641 Если (ObjectsBeingCustomized.Num() > 1)
643   Завершает вызов без значения
646 Объявляет — UNiagaraDataInterfaceCurveBase* CurveDataInterface = Cast<UNiagaraDataInterfaceCurveBase>(ObjectsBeingCustomized[0].Get());
647 Объявляет — TSharedRef<FNiagaraStackCurveEditorOptions> StackCurveEditorOptions = FNiagaraEditorWidgetsModule::Get().GetOrCreateStackCurveEditorOptionsForObject( ObjectsBeingCustomized[0].Get(), GetDefaultHeight());
650 Записывает в CurveDataInterfaceWeak значение CurveDataInterface
651 Записывает в StackCurveEditorOptionsWeak значение StackCurveEditorOptions
653 Объявляет — TArray<TSharedRef<IPropertyHandle>> CurveProperties;
654 Вызывает GetCurveProperties(DetailBuilder, CurveProperties)
657 Перебор — for (TSharedRef<IPropertyHandle> CurveProperty : CurveProperties)
659   Если (CurveProperty->IsValidHandle() == false)
661     Завершает вызов без значения
665 Перебор — for (TSharedRef<IPropertyHandle> CurveProperty : CurveProperties)
667   Вызывает CurveProperty->MarkHiddenByCustomization()
669 Объявляет — TSharedRef<IPropertyHandle> AssetProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceCurveBase, CurveAsset), UNiagaraDataInterfaceCurveBase::StaticClass());
670 Объявляет — IDetailPropertyRow* DefaultRow = DetailBuilder.EditDefaultProperty(AssetProperty);
671 Вызывает DefaultRow->Visibility(TAttribute<EVisibility>::CreateLambda([this]() -> EVisibility { return GetUsedCurveAsset(CurveDataInterfaceWeak.Get()) ? EVisibility::Visible : EVisibility::Collapsed; }))
673 Объявляет — TSharedPtr<SNiagaraDataInterfaceCurveEditor> CurveEditor;
674 Объявляет — TSharedRef<SWidget> CurveDataInterfaceCurveEditor = SNew(SVerticalResizeBox) .ContentHeight(StackCurveEditorOptions, &FNiagaraStackCurveEditorOptions::GetHeight) .ContentHeightChanged(StackCurveEditorOptions, &FNiagaraStackCurveEditorOptions::SetHeight) .Content() [ SAssignNew(CurveEditor, SNiagaraDataInterfaceCurveEditor, CurveProperties, StackCurveEditorOptions) ];
683 Объявляет — TSharedPtr<SWidget> CurveDataInterfaceEditor;
684 Если (GetIsColorCurve())
686   Записывает в CurveDataInterfaceEditor значение SNew(SWidgetSwitcher) .WidgetIndex(this, &FNiagaraDataInterfaceCurveDetailsBase::GetGradientCurvesSwitcherIndex) + SWidgetSwitcher::Slot() [ SNew(SNiagaraDataInterfaceGradientEditor, CurveDataInterface, CurveProperties) ] + SWidgetSwitcher::Slot() [ CurveDataInterfaceCurveEditor ]
698 Иначе
700   Записывает в CurveDataInterfaceEditor значение CurveDataInterfaceCurveEditor
703 Объявляет — FToolBarBuilder ToolBarBuilder(CurveEditor->GetCommands(), FMultiBoxCustomization::None, nullptr, true);
704 Вызывает ToolBarBuilder.SetStyle(&FAppStyle::Get(), "CurveEditorToolBar")
706 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu), NSLOCTEXT("NiagaraDataInterfaceCurveDetails", "Import", "Import"), NSLOCTEXT("NiagaraDataInterfaceCurveDetails", "CopyCurveAsset", "Import data from another Curve asset"), FSlateIcon(FNiagaraEditorWidgetsStyle::Get().GetStyleSetName(), "NiagaraEditor.CurveDetails.Import"))
713 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &FNiagaraDataInterfaceCurveDetailsBase::OnShowInCurveEditor)), NAME_None, LOCTEXT("CurveOverviewLabel", "Curve Overview"), LOCTEXT("ShowInCurveOverviewToolTip", "Show this curve in the curve overview."), FSlateIcon(FNiagaraEditorWidgetsStyle::Get().GetStyleSetName(), "NiagaraEditor.CurveDetails.ShowInOverview"))
720 Вызывает ToolBarBuilder.AddSeparator()
722 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().ToggleInputSnapping)
723 Вызывает ToolBarBuilder.AddToolBarButton(FCurveEditorCommands::Get().ToggleOutputSnapping)
725 Если (GetIsColorCurve())
727   Вызывает ToolBarBuilder.AddSeparator()
729   Вызывает ToolBarBuilder.AddWidget( SNew(SBox) .Padding(FMargin(0, 0, 2, 0)) [ SNew(SSegmentedControl<bool>) .OnValueChanged(this, &FNiagaraDataInterfaceCurveDetailsBase::SetGradientVisibility) .Value(this, &FNiagaraDataInterfaceCurveDetailsBase::IsGradientVisible) + SSegmentedControl<bool>::Slot(false) .Text(LOCTEXT("CurvesButtonLabel", "Curves")) .ToolTip(LOCTEXT("ShowCurvesToolTip", "Show the curve editor.")) + SSegmentedControl<bool>::Slot(true) .Text(LOCTEXT("GradientButtonLabel", "Gradient")) .ToolTip(LOCTEXT("ShowGradientToolTip", "Show the gradient editor.")) ])
746 Вызывает ToolBarBuilder.AddSeparator()
747 Вызывает ToolBarBuilder.AddToolBarButton( FCurveEditorCommands::Get().FlipCurveHorizontal, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCurveEditor.FlipCurveHorizontal"))
753 Вызывает ToolBarBuilder.AddToolBarButton( FCurveEditorCommands::Get().FlipCurveVertical, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCurveEditor.FlipCurveVertical"))
761 Вызывает ToolBarBuilder.AddSeparator()
762 Объявляет — const UNiagaraEditorSettings* Settings = GetDefault<UNiagaraEditorSettings>();
763 Вызывает ToolBarBuilder.AddWidget( SNew(SBox) .VAlign(VAlign_Center) .Visibility_Lambda([this]() { return GetIsColorCurve() && IsGradientVisible() ? EVisibility::Collapsed : EVisibility::Visible; }) .Padding(FMargin(3, 0, 5, 0)) [ SNew(STextBlock) .Text(LOCTEXT("CurveTemplateLabel", "Templates")) ])
772 Перебор — for (const FNiagaraCurveTemplate& CurveTemplate : Settings->GetCurveTemplates())
774   Объявляет — UCurveFloat* FloatCurveAsset = Cast<UCurveFloat>(CurveTemplate.CurveAsset.TryLoad());
775   Если (FloatCurveAsset != nullptr)
777     Объявляет — FText CurveDisplayName = CurveTemplate.DisplayNameOverride.IsEmpty() ? FText::FromString(FName::NameToDisplayString(FloatCurveAsset->GetName(), false)) : FText::FromString(CurveTemplate.DisplayNameOverride);
781     Объявляет — TWeakObjectPtr<UCurveFloat> WeakCurveAsset(FloatCurveAsset);
782     Объявляет — TSharedPtr<FCurveEditor> EditorPtr = CurveEditor->GetEditor();
783     Вызывает ToolBarBuilder.AddWidget( SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FNiagaraDataInterfaceCurveDetailsBase::CurveTemplateSelected, WeakCurveAsset, EditorPtr) .ToolTipText(FText::Format(LOCTEXT("ApplyCurveTemplateFormat", "{0}\nClick to apply this template to the selected curves."), CurveDisplayName)) .ContentPadding(FMargin(3, 10, 3, 0)) .Visibility_Lambda([this]() { return GetIsColorCurve() && IsGradientVisible() ? EVisibility::Collapsed : EVisibility::Visible; }) .Content() [ SNew(SNiagaraCurveThumbnail, FloatCurveAsset->FloatCurve) ])
797 Объявляет — IDetailCategoryBuilder& CurveCategory = DetailBuilder.EditCategory("Curve");
798 Операция — CurveCategory.AddCustomRow(NSLOCTEXT("NiagaraDataInterfaceCurveDetails", "CurveOptions", "Options")) .Visibility(TAttribute<EVisibility>::CreateLambda([this]() -> EVisibility { return GetUsedCurveAsset(CurveDataInterfaceWeak.Get()) ? EVisibility::Collapsed : EVisibility::Visible; })) .WholeRowContent() [ ToolBarBuilder.MakeWidget() ]
801 Операция — CurveCategory.AddCustomRow(NSLOCTEXT("NiagaraDataInterfaceCurveDetails", "CurveFilterText", "Curve")) .Visibility(TAttribute<EVisibility>::CreateLambda([this]() -> EVisibility { return GetUsedCurveAsset(CurveDataInterfaceWeak.Get()) ? EVisibility::Collapsed : EVisibility::Visible; })) .WholeRowContent() [ CurveDataInterfaceEditor.ToSharedRef() ]
```

<a id="sym-400636"></a>

## FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails::__anon9e9c8d570102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 671 · function

```
EVisibility FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails::__anon9e9c8d570102()
```

Лямбда AST · строки 671–671

```
671 Захват лямбды — [this]
671 Возвращает GetUsedCurveAsset(CurveDataInterfaceWeak.Get()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-400637"></a>

## FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails::__anon9e9c8d570202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 766 · function

```
FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails::__anon9e9c8d570202()
```

Лямбда AST · строки 766–766

```
766 Захват лямбды — [this]
766 Возвращает GetIsColorCurve() && IsGradientVisible() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-400638"></a>

## FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails::__anon9e9c8d570302

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 789 · function

```
FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails::__anon9e9c8d570302()
```

Лямбда AST · строки 789–789

```
789 Захват лямбды — [this]
789 Возвращает GetIsColorCurve() && IsGradientVisible() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-400639"></a>

## FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails::__anon9e9c8d570402

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 799 · function

```
EVisibility FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails::__anon9e9c8d570402()
```

Лямбда AST · строки 799–799

```
799 Захват лямбды — [this]
799 Возвращает GetUsedCurveAsset(CurveDataInterfaceWeak.Get()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-400640"></a>

## FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails::__anon9e9c8d570502

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 802 · function

```
EVisibility FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails::__anon9e9c8d570502()
```

Лямбда AST · строки 802–802

```
802 Захват лямбды — [this]
802 Возвращает GetUsedCurveAsset(CurveDataInterfaceWeak.Get()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-400641"></a>

## FNiagaraDataInterfaceCurveDetailsBase::SetGradientVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 806 · function

```
void FNiagaraDataInterfaceCurveDetailsBase::SetGradientVisibility(bool bInShowGradient)
```

AST · строки 806–813

```
808 Объявляет — TSharedPtr<FNiagaraStackCurveEditorOptions> CurveEditorOptions = StackCurveEditorOptionsWeak.Pin();
809 Если (CurveEditorOptions.IsValid())
811   Вызывает CurveEditorOptions->SetIsGradientVisible(bInShowGradient)
```

<a id="sym-400642"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetGradientCurvesSwitcherIndex

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 815 · function

```
int32 FNiagaraDataInterfaceCurveDetailsBase::GetGradientCurvesSwitcherIndex() const
```

AST · строки 815–818

```
817 Возвращает StackCurveEditorOptionsWeak.IsValid() && StackCurveEditorOptionsWeak.Pin()->GetIsGradientVisible() ? 0 : 1
```

<a id="sym-400643"></a>

## FNiagaraDataInterfaceCurveDetailsBase::IsGradientVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 820 · function

```
bool FNiagaraDataInterfaceCurveDetailsBase::IsGradientVisible() const
```

AST · строки 820–823

```
822 Возвращает StackCurveEditorOptionsWeak.IsValid() ? StackCurveEditorOptionsWeak.Pin()->GetIsGradientVisible() : false
```

<a id="sym-400644"></a>

## FNiagaraDataInterfaceCurveDetailsBase::OnShowInCurveEditor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 827 · function

```
void FNiagaraDataInterfaceCurveDetailsBase::OnShowInCurveEditor() const
```

AST · строки 827–842

```
829 Объявляет — UNiagaraDataInterfaceCurveBase* CurveDataInterface = CurveDataInterfaceWeak.Get();
830 Если (CurveDataInterface != nullptr)
832   Объявляет — UNiagaraSystem* OwningSystem = CurveDataInterface->GetTypedOuter<UNiagaraSystem>();
833   Если (OwningSystem != nullptr)
835     Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = FNiagaraEditorModule::Get().GetExistingViewModelForSystem(OwningSystem);
836     Если (SystemViewModel.IsValid())
838       Вызывает SystemViewModel->GetCurveSelectionViewModel()->FocusAndSelectCurveDataInterface(*CurveDataInterface)
```

<a id="sym-400645"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetUsedCurveAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 844 · function

```
UCurveBase * FNiagaraDataInterfaceCurveDetailsBase::GetUsedCurveAsset(UNiagaraDataInterfaceCurveBase * CurveDI) const
```

Выбирает возвращаемое выражение по условию CurveDI. При истинном условии вычисляется CurveDI->CurveAsset, при ложном — nullptr.

AST · строки 844–847

```
846 Возвращает CurveDI ? CurveDI->CurveAsset : nullptr
```

<a id="sym-400646"></a>

## FNiagaraDataInterfaceCurveDetailsBase::ImportSelectedAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 849 · function

```
void FNiagaraDataInterfaceCurveDetailsBase::ImportSelectedAsset(UObject * SelectedAsset)
```

AST · строки 849–883

```
851 Если (CurveDataInterfaceWeak.IsValid() == false)
853   Завершает вызов без значения
856 Объявляет — TArray<FRichCurve> FloatCurves;
857 Вызывает GetFloatCurvesFromAsset(SelectedAsset, FloatCurves)
858 Объявляет — TArray<TSharedRef<IPropertyHandle>> CurveProperties;
859 Вызывает GetCurveProperties(*CustomDetailBuilder, CurveProperties)
860 Если (FloatCurves.Num() == CurveProperties.Num())
862   Объявляет — FScopedTransaction ImportTransaction(LOCTEXT("ImportCurveTransaction", "Import curve"));
863   Вызывает CurveDataInterfaceWeak->Modify()
865   Если (!bCopyAssetData)
867     Записывает в CurveDataInterfaceWeak->CurveAsset значение Cast<UCurveBase>(SelectedAsset)
870   Цикл — for (int i = 0; i < CurveProperties.Num(); i++)
872     Если (CurveProperties[i]->IsValidHandle())
874       Записывает в *GetCurveFromPropertyHandle(CurveProperties[i]) значение FloatCurves[i]
877   Вызывает CurveDataInterfaceWeak->UpdateLUT()
878   Перебор — for (auto CurveProperty : CurveProperties)
880     Вызывает CurveProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-400647"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 885 · function

```
TSharedRef<SWidget> FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu()
```

AST · строки 885–939

```
887 Объявляет — FTopLevelAssetPath ClassName = GetSupportedAssetClassName();
888 Объявляет — FAssetPickerConfig AssetPickerConfig;
890 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &FNiagaraDataInterfaceCurveDetailsBase::CurveToCopySelected)
891 Записывает в AssetPickerConfig.bAllowNullSelection значение false
892 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
893 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(ClassName)
896 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
898 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5) .AutoHeight() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked_Lambda([this]() { return bCopyAssetData ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .ToolTipText(LOCTEXT("CopyDataCheckBoxTooltip", "Copies the curve data from the selected asset into the stack - \nfurther updates to the asset will not affect the imported curves")) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bCopyAssetData = NewState == ECheckBoxState::Checked ? true : false; }) [ SNew(STextBlock) .Text(LOCTEXT("CopyDataCheckBoxText", "Copy curve data")) ] ] + SVerticalBox::Slot() .Padding(5) .AutoHeight() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked_Lambda([this]() { return bCopyAssetData ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }) .ToolTipText(LOCTEXT("RefAssetheckBoxTooltip", "References the selected data instead of just copying the data - \nwhen the curve asset is changed and the effect is recompiled or cooked it will reflect the changes from the asset.")) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bCopyAssetData = NewState == ECheckBoxState::Unchecked ? true : false; }) [ SNew(STextBlock) .Text(LOCTEXT("RefAssetCheckBoxText", "Create asset reference")) ] ] + SVerticalBox::Slot() .AutoHeight() .MaxHeight(600) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBox) .WidthOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
```

<a id="sym-400648"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu::__anon9e9c8d570602

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 905 · function

```
FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu::__anon9e9c8d570602()
```

Лямбда AST · строки 905–905

```
905 Захват лямбды — [this]
905 Возвращает bCopyAssetData ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-400649"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu::__anon9e9c8d570702

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 907 · function

```
FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu::__anon9e9c8d570702(ECheckBoxState NewState)
```

Лямбда AST · строки 907–907

```
907 Захват лямбды — [this]
907 Записывает в bCopyAssetData значение NewState == ECheckBoxState::Checked ? true : false
```

<a id="sym-400650"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu::__anon9e9c8d570802

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 919 · function

```
FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu::__anon9e9c8d570802()
```

Лямбда AST · строки 919–919

```
919 Захват лямбды — [this]
919 Возвращает bCopyAssetData ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-400651"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu::__anon9e9c8d570902

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 921 · function

```
FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu::__anon9e9c8d570902(ECheckBoxState NewState)
```

Лямбда AST · строки 921–921

```
921 Захват лямбды — [this]
921 Записывает в bCopyAssetData значение NewState == ECheckBoxState::Unchecked ? true : false
```

<a id="sym-400652"></a>

## FNiagaraDataInterfaceCurveDetailsBase::CurveToCopySelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 941 · function

```
void FNiagaraDataInterfaceCurveDetailsBase::CurveToCopySelected(const FAssetData & AssetData)
```

AST · строки 941–945

```
943 Вызывает ImportSelectedAsset(AssetData.GetAsset())
944 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-400653"></a>

## FNiagaraDataInterfaceCurveDetailsBase::CurveTemplateSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 947 · function

```
FReply FNiagaraDataInterfaceCurveDetailsBase::CurveTemplateSelected(TWeakObjectPtr<UCurveFloat> WeakCurveAsset,TSharedPtr<FCurveEditor> CurveEditor)
```

AST · строки 947–1007

```
949 Объявляет — UCurveFloat* FloatCurveAsset = WeakCurveAsset.Get();
950 Если (FloatCurveAsset != nullptr)
952   Объявляет — TArray<FCurveModelID> CurveModelIdsToSet;
953   Если (CurveEditor->GetRootTreeItems().Num() == 1)
955     Объявляет — const FCurveEditorTreeItem& TreeItem = CurveEditor->GetTreeItem(CurveEditor->GetRootTreeItems()[0]);
956     Перебор — for(const FCurveModelID& CurveModelId : TreeItem.GetCurves())
958       Вызывает CurveModelIdsToSet.Add(CurveModelId)
961   Иначе
963     Перебор — for (const TPair<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& TreeItemSelectionState : CurveEditor->GetTreeSelection())
965       Если (TreeItemSelectionState.Value != ECurveEditorTreeSelectionState::None)
967         Объявляет — const FCurveEditorTreeItem& TreeItem = CurveEditor->GetTreeItem(TreeItemSelectionState.Key);
968         Перебор — for (const FCurveModelID& CurveModelId : TreeItem.GetCurves())
970           Вызывает CurveModelIdsToSet.Add(CurveModelId)
976   Если (CurveModelIdsToSet.Num() > 0)
978     Объявляет — FScopedTransaction ApplyTemplateTransaction(LOCTEXT("ApplyCurveTemplateTransaction", "Apply curve template"));
979     Перебор — for (const FCurveModelID& CurveModelId : CurveModelIdsToSet)
981       Объявляет — FCurveModel* CurveModel = CurveEditor->GetCurves()[CurveModelId].Get();
982       Если (CurveModel != nullptr)
984         Объявляет — const TArray<FKeyHandle> KeyHandles = CurveModel->GetAllKeys();
985         Вызывает CurveModel->RemoveKeys(KeyHandles,0.0)
987         Объявляет — const FRichCurve& FloatCurve = FloatCurveAsset->FloatCurve;
988         Цикл — for (auto KeyIterator = FloatCurve.GetKeyHandleIterator(); KeyIterator; ++KeyIterator)
990           Объявляет — const FRichCurveKey& Key = FloatCurve.GetKey(*KeyIterator);
991           Объявляет — FKeyPosition KeyPosition;
992           Записывает в KeyPosition.InputValue значение Key.Time
993           Записывает в KeyPosition.OutputValue значение Key.Value
994           Объявляет — FKeyAttributes KeyAttributes;
995           Вызывает KeyAttributes.SetInterpMode(Key.InterpMode)
996           Вызывает KeyAttributes.SetTangentMode(Key.TangentMode)
997           Вызывает KeyAttributes.SetArriveTangent(Key.ArriveTangent)
998           Вызывает KeyAttributes.SetLeaveTangent(Key.LeaveTangent)
999           Вызывает CurveModel->AddKey(KeyPosition, KeyAttributes)
1003     Вызывает CurveEditor->ZoomToFit()
1006 Возвращает FReply::Handled()
```

<a id="sym-400654"></a>

## FNiagaraDataInterfaceCurveDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1010 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceCurveDetails::MakeInstance()
```

AST · строки 1010–1013

```
1012 Возвращает MakeShared<FNiagaraDataInterfaceCurveDetails>()
```

<a id="sym-400655"></a>

## FNiagaraDataInterfaceCurveDetails::GetCurveProperties

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1015 · function

```
void FNiagaraDataInterfaceCurveDetails::GetCurveProperties(IDetailLayoutBuilder & DetailBuilder,TArray<TSharedRef<IPropertyHandle>> & CurveProperties) const
```

AST · строки 1015–1018

```
1017 Вызывает CurveProperties.Add(DetailBuilder.GetProperty(FName("Curve"), UNiagaraDataInterfaceCurve::StaticClass()))
```

<a id="sym-400656"></a>

## FNiagaraDataInterfaceCurveDetails::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1020 · function

```
FTopLevelAssetPath FNiagaraDataInterfaceCurveDetails::GetSupportedAssetClassName() const
```

AST · строки 1020–1023

```
1022 Возвращает UCurveFloat::StaticClass()->GetClassPathName()
```

<a id="sym-400657"></a>

## FNiagaraDataInterfaceCurveDetails::GetFloatCurvesFromAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1025 · function

```
void FNiagaraDataInterfaceCurveDetails::GetFloatCurvesFromAsset(UObject * SelectedAsset,TArray<FRichCurve> & FloatCurves) const
```

AST · строки 1025–1029

```
1027 Объявляет — UCurveFloat* CurveAsset = Cast<UCurveFloat>(SelectedAsset);
1028 Вызывает FloatCurves.Add(CurveAsset->FloatCurve)
```

<a id="sym-400658"></a>

## FNiagaraDataInterfaceVector2DCurveDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1032 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceVector2DCurveDetails::MakeInstance()
```

AST · строки 1032–1035

```
1034 Возвращает MakeShared<FNiagaraDataInterfaceVector2DCurveDetails>()
```

<a id="sym-400659"></a>

## FNiagaraDataInterfaceVector2DCurveDetails::GetCurveProperties

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1037 · function

```
void FNiagaraDataInterfaceVector2DCurveDetails::GetCurveProperties(IDetailLayoutBuilder & DetailBuilder,TArray<TSharedRef<IPropertyHandle>> & OutCurveProperties) const
```

AST · строки 1037–1041

```
1039 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("XCurve"), UNiagaraDataInterfaceVector2DCurve::StaticClass()))
1040 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("YCurve"), UNiagaraDataInterfaceVector2DCurve::StaticClass()))
```

<a id="sym-400660"></a>

## FNiagaraDataInterfaceVector2DCurveDetails::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1043 · function

```
FTopLevelAssetPath FNiagaraDataInterfaceVector2DCurveDetails::GetSupportedAssetClassName() const
```

AST · строки 1043–1046

```
1045 Возвращает UCurveVector::StaticClass()->GetClassPathName()
```

<a id="sym-400661"></a>

## FNiagaraDataInterfaceVector2DCurveDetails::GetFloatCurvesFromAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1048 · function

```
void FNiagaraDataInterfaceVector2DCurveDetails::GetFloatCurvesFromAsset(UObject * SelectedAsset,TArray<FRichCurve> & FloatCurves) const
```

AST · строки 1048–1055

```
1050 Объявляет — UCurveVector* CurveAsset = Cast<UCurveVector>(SelectedAsset);
1051 Цикл — for (int i = 0; i < 2; i++)
1053   Вызывает FloatCurves.Add(CurveAsset->FloatCurves[i])
```

<a id="sym-400662"></a>

## FNiagaraDataInterfaceVectorCurveDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1059 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceVectorCurveDetails::MakeInstance()
```

AST · строки 1059–1062

```
1061 Возвращает MakeShared<FNiagaraDataInterfaceVectorCurveDetails>()
```

<a id="sym-400663"></a>

## FNiagaraDataInterfaceVectorCurveDetails::GetCurveProperties

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1064 · function

```
void FNiagaraDataInterfaceVectorCurveDetails::GetCurveProperties(IDetailLayoutBuilder & DetailBuilder,TArray<TSharedRef<IPropertyHandle>> & OutCurveProperties) const
```

AST · строки 1064–1069

```
1066 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("XCurve"), UNiagaraDataInterfaceVectorCurve::StaticClass()))
1067 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("YCurve"), UNiagaraDataInterfaceVectorCurve::StaticClass()))
1068 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("ZCurve"), UNiagaraDataInterfaceVectorCurve::StaticClass()))
```

<a id="sym-400664"></a>

## FNiagaraDataInterfaceVectorCurveDetails::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1071 · function

```
FTopLevelAssetPath FNiagaraDataInterfaceVectorCurveDetails::GetSupportedAssetClassName() const
```

AST · строки 1071–1074

```
1073 Возвращает UCurveVector::StaticClass()->GetClassPathName()
```

<a id="sym-400665"></a>

## FNiagaraDataInterfaceVectorCurveDetails::GetFloatCurvesFromAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1076 · function

```
void FNiagaraDataInterfaceVectorCurveDetails::GetFloatCurvesFromAsset(UObject * SelectedAsset,TArray<FRichCurve> & FloatCurves) const
```

AST · строки 1076–1083

```
1078 Объявляет — UCurveVector* CurveAsset = Cast<UCurveVector>(SelectedAsset);
1079 Цикл — for (int i = 0; i < 3; i++)
1081   Вызывает FloatCurves.Add(CurveAsset->FloatCurves[i])
```

<a id="sym-400666"></a>

## FNiagaraDataInterfaceVector4CurveDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1087 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceVector4CurveDetails::MakeInstance()
```

AST · строки 1087–1090

```
1089 Возвращает MakeShared<FNiagaraDataInterfaceVector4CurveDetails>()
```

<a id="sym-400667"></a>

## FNiagaraDataInterfaceVector4CurveDetails::GetCurveProperties

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1092 · function

```
void FNiagaraDataInterfaceVector4CurveDetails::GetCurveProperties(IDetailLayoutBuilder & DetailBuilder,TArray<TSharedRef<IPropertyHandle>> & OutCurveProperties) const
```

AST · строки 1092–1098

```
1094 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("XCurve"), UNiagaraDataInterfaceVector4Curve::StaticClass()))
1095 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("YCurve"), UNiagaraDataInterfaceVector4Curve::StaticClass()))
1096 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("ZCurve"), UNiagaraDataInterfaceVector4Curve::StaticClass()))
1097 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("WCurve"), UNiagaraDataInterfaceVector4Curve::StaticClass()))
```

<a id="sym-400668"></a>

## FNiagaraDataInterfaceVector4CurveDetails::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1100 · function

```
FTopLevelAssetPath FNiagaraDataInterfaceVector4CurveDetails::GetSupportedAssetClassName() const
```

AST · строки 1100–1103

```
1102 Возвращает UCurveLinearColor::StaticClass()->GetClassPathName()
```

<a id="sym-400669"></a>

## FNiagaraDataInterfaceVector4CurveDetails::GetFloatCurvesFromAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1105 · function

```
void FNiagaraDataInterfaceVector4CurveDetails::GetFloatCurvesFromAsset(UObject * SelectedAsset,TArray<FRichCurve> & FloatCurves) const
```

AST · строки 1105–1112

```
1107 Объявляет — UCurveLinearColor* CurveAsset = Cast<UCurveLinearColor>(SelectedAsset);
1108 Цикл — for (int i = 0; i < 4; i++)
1110   Вызывает FloatCurves.Add(CurveAsset->FloatCurves[i])
```

<a id="sym-400670"></a>

## FNiagaraDataInterfaceColorCurveDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1115 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceColorCurveDetails::MakeInstance()
```

AST · строки 1115–1118

```
1117 Возвращает MakeShared<FNiagaraDataInterfaceColorCurveDetails>()
```

<a id="sym-400671"></a>

## FNiagaraDataInterfaceColorCurveDetails::GetCurveProperties

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1120 · function

```
void FNiagaraDataInterfaceColorCurveDetails::GetCurveProperties(IDetailLayoutBuilder & DetailBuilder,TArray<TSharedRef<IPropertyHandle>> & OutCurveProperties) const
```

AST · строки 1120–1126

```
1122 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("RedCurve"), UNiagaraDataInterfaceColorCurve::StaticClass()))
1123 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("GreenCurve"), UNiagaraDataInterfaceColorCurve::StaticClass()))
1124 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("BlueCurve"), UNiagaraDataInterfaceColorCurve::StaticClass()))
1125 Вызывает OutCurveProperties.Add(DetailBuilder.GetProperty(FName("AlphaCurve"), UNiagaraDataInterfaceColorCurve::StaticClass()))
```

<a id="sym-400672"></a>

## FNiagaraDataInterfaceColorCurveDetails::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1128 · function

```
FTopLevelAssetPath FNiagaraDataInterfaceColorCurveDetails::GetSupportedAssetClassName() const
```

AST · строки 1128–1131

```
1130 Возвращает UCurveLinearColor::StaticClass()->GetClassPathName()
```

<a id="sym-400673"></a>

## FNiagaraDataInterfaceColorCurveDetails::GetFloatCurvesFromAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.cpp, строка 1133 · function

```
void FNiagaraDataInterfaceColorCurveDetails::GetFloatCurvesFromAsset(UObject * SelectedAsset,TArray<FRichCurve> & FloatCurves) const
```

AST · строки 1133–1140

```
1135 Объявляет — UCurveLinearColor* CurveAsset = Cast<UCurveLinearColor>(SelectedAsset);
1136 Цикл — for (int i = 0; i < 4; i++)
1138   Вызывает FloatCurves.Add(CurveAsset->FloatCurves[i])
```

<a id="sym-400674"></a>

## FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 23 · prototype

```
void FNiagaraDataInterfaceCurveDetailsBase::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400635)

<a id="sym-400675"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetCurveProperties

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 26 · prototype

```
void FNiagaraDataInterfaceCurveDetailsBase::GetCurveProperties(IDetailLayoutBuilder & DetailBuilder,TArray<TSharedRef<IPropertyHandle>> & OutCurveProperties) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400676"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetIsColorCurve

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 27 · function

```
bool FNiagaraDataInterfaceCurveDetailsBase::GetIsColorCurve() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-400677"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetDefaultHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 28 · function

```
float FNiagaraDataInterfaceCurveDetailsBase::GetDefaultHeight() const
```

AST · строки 28–28

```
28 Возвращает 150
```

<a id="sym-400678"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetUsedCurveAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 29 · prototype

```
UCurveBase * FNiagaraDataInterfaceCurveDetailsBase::GetUsedCurveAsset(UNiagaraDataInterfaceCurveBase * CurveDI) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400645)

<a id="sym-400679"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 31 · prototype

```
FTopLevelAssetPath FNiagaraDataInterfaceCurveDetailsBase::GetSupportedAssetClassName() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400680"></a>

## FNiagaraDataInterfaceCurveDetailsBase::ImportSelectedAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 32 · prototype

```
void FNiagaraDataInterfaceCurveDetailsBase::ImportSelectedAsset(UObject * SelectedAsset)
```

[Разбор связанной реализации](symbols-0401.md#sym-400646)

<a id="sym-400681"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetFloatCurvesFromAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 33 · prototype

```
void FNiagaraDataInterfaceCurveDetailsBase::GetFloatCurvesFromAsset(UObject * SelectedAsset,TArray<FRichCurve> & FloatCurves) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-400682"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 39 · prototype

```
TSharedRef<SWidget> FNiagaraDataInterfaceCurveDetailsBase::GetCurveToCopyMenu()
```

[Разбор связанной реализации](symbols-0401.md#sym-400647)

<a id="sym-400683"></a>

## FNiagaraDataInterfaceCurveDetailsBase::SetGradientVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 40 · prototype

```
void FNiagaraDataInterfaceCurveDetailsBase::SetGradientVisibility(bool bInShowGradient)
```

[Разбор связанной реализации](symbols-0401.md#sym-400641)

<a id="sym-400684"></a>

## FNiagaraDataInterfaceCurveDetailsBase::GetGradientCurvesSwitcherIndex

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 41 · prototype

```
int32 FNiagaraDataInterfaceCurveDetailsBase::GetGradientCurvesSwitcherIndex() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400642)

<a id="sym-400685"></a>

## FNiagaraDataInterfaceCurveDetailsBase::IsGradientVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 42 · prototype

```
bool FNiagaraDataInterfaceCurveDetailsBase::IsGradientVisible() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400643)

<a id="sym-400686"></a>

## FNiagaraDataInterfaceCurveDetailsBase::OnShowInCurveEditor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 43 · prototype

```
void FNiagaraDataInterfaceCurveDetailsBase::OnShowInCurveEditor() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400644)

<a id="sym-400687"></a>

## FNiagaraDataInterfaceCurveDetailsBase::CurveToCopySelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 44 · prototype

```
void FNiagaraDataInterfaceCurveDetailsBase::CurveToCopySelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0401.md#sym-400652)

<a id="sym-400688"></a>

## FNiagaraDataInterfaceCurveDetailsBase::CurveTemplateSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 45 · prototype

```
FReply FNiagaraDataInterfaceCurveDetailsBase::CurveTemplateSelected(TWeakObjectPtr<UCurveFloat> WeakCurveAsset,TSharedPtr<class FCurveEditor> CurveEditor)
```

[Разбор связанной реализации](symbols-0401.md#sym-400653)

<a id="sym-400689"></a>

## FNiagaraDataInterfaceCurveDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 55 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceCurveDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400654)

<a id="sym-400690"></a>

## FNiagaraDataInterfaceCurveDetails::GetCurveProperties

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 58 · prototype

```
void FNiagaraDataInterfaceCurveDetails::GetCurveProperties(IDetailLayoutBuilder & DetailBuilder,TArray<TSharedRef<IPropertyHandle>> & OutCurveProperties) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400655)

<a id="sym-400691"></a>

## FNiagaraDataInterfaceCurveDetails::GetDefaultHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 59 · function

```
float FNiagaraDataInterfaceCurveDetails::GetDefaultHeight() const
```

AST · строки 59–59

```
59 Возвращает 130
```

<a id="sym-400692"></a>

## FNiagaraDataInterfaceCurveDetails::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 60 · prototype

```
FTopLevelAssetPath FNiagaraDataInterfaceCurveDetails::GetSupportedAssetClassName() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400656)

<a id="sym-400693"></a>

## FNiagaraDataInterfaceCurveDetails::GetFloatCurvesFromAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 61 · prototype

```
void FNiagaraDataInterfaceCurveDetails::GetFloatCurvesFromAsset(UObject * SelectedAsset,TArray<FRichCurve> & FloatCurves) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400657)

<a id="sym-400694"></a>

## FNiagaraDataInterfaceVector2DCurveDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 69 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceVector2DCurveDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400658)

<a id="sym-400695"></a>

## FNiagaraDataInterfaceVector2DCurveDetails::GetCurveProperties

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 72 · prototype

```
void FNiagaraDataInterfaceVector2DCurveDetails::GetCurveProperties(IDetailLayoutBuilder & DetailBuilder,TArray<TSharedRef<IPropertyHandle>> & OutCurveProperties) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400659)

<a id="sym-400696"></a>

## FNiagaraDataInterfaceVector2DCurveDetails::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 73 · prototype

```
FTopLevelAssetPath FNiagaraDataInterfaceVector2DCurveDetails::GetSupportedAssetClassName() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400660)

<a id="sym-400697"></a>

## FNiagaraDataInterfaceVector2DCurveDetails::GetFloatCurvesFromAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 74 · prototype

```
void FNiagaraDataInterfaceVector2DCurveDetails::GetFloatCurvesFromAsset(UObject * SelectedAsset,TArray<FRichCurve> & FloatCurves) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400661)

<a id="sym-400698"></a>

## FNiagaraDataInterfaceVectorCurveDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 81 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceVectorCurveDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400662)

<a id="sym-400699"></a>

## FNiagaraDataInterfaceVectorCurveDetails::GetCurveProperties

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 84 · prototype

```
void FNiagaraDataInterfaceVectorCurveDetails::GetCurveProperties(IDetailLayoutBuilder & DetailBuilder,TArray<TSharedRef<IPropertyHandle>> & OutCurveProperties) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400663)

<a id="sym-400700"></a>

## FNiagaraDataInterfaceVectorCurveDetails::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 85 · prototype

```
FTopLevelAssetPath FNiagaraDataInterfaceVectorCurveDetails::GetSupportedAssetClassName() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400664)

<a id="sym-400701"></a>

## FNiagaraDataInterfaceVectorCurveDetails::GetFloatCurvesFromAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 86 · prototype

```
void FNiagaraDataInterfaceVectorCurveDetails::GetFloatCurvesFromAsset(UObject * SelectedAsset,TArray<FRichCurve> & FloatCurves) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400665)

<a id="sym-400702"></a>

## FNiagaraDataInterfaceVector4CurveDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 93 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceVector4CurveDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400666)

<a id="sym-400703"></a>

## FNiagaraDataInterfaceVector4CurveDetails::GetCurveProperties

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 96 · prototype

```
void FNiagaraDataInterfaceVector4CurveDetails::GetCurveProperties(IDetailLayoutBuilder & DetailBuilder,TArray<TSharedRef<IPropertyHandle>> & OutCurveProperties) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400667)

<a id="sym-400704"></a>

## FNiagaraDataInterfaceVector4CurveDetails::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 97 · prototype

```
FTopLevelAssetPath FNiagaraDataInterfaceVector4CurveDetails::GetSupportedAssetClassName() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400668)

<a id="sym-400705"></a>

## FNiagaraDataInterfaceVector4CurveDetails::GetFloatCurvesFromAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 98 · prototype

```
void FNiagaraDataInterfaceVector4CurveDetails::GetFloatCurvesFromAsset(UObject * SelectedAsset,TArray<FRichCurve> & FloatCurves) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400669)

<a id="sym-400706"></a>

## FNiagaraDataInterfaceColorCurveDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 105 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceColorCurveDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400670)

<a id="sym-400707"></a>

## FNiagaraDataInterfaceColorCurveDetails::GetCurveProperties

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 108 · prototype

```
void FNiagaraDataInterfaceColorCurveDetails::GetCurveProperties(IDetailLayoutBuilder & DetailBuilder,TArray<TSharedRef<IPropertyHandle>> & OutCurveProperties) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400671)

<a id="sym-400708"></a>

## FNiagaraDataInterfaceColorCurveDetails::GetIsColorCurve

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 109 · function

```
bool FNiagaraDataInterfaceColorCurveDetails::GetIsColorCurve() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-400709"></a>

## FNiagaraDataInterfaceColorCurveDetails::GetSupportedAssetClassName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 110 · prototype

```
FTopLevelAssetPath FNiagaraDataInterfaceColorCurveDetails::GetSupportedAssetClassName() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400672)

<a id="sym-400710"></a>

## FNiagaraDataInterfaceColorCurveDetails::GetFloatCurvesFromAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceCurveDetails.h, строка 111 · prototype

```
void FNiagaraDataInterfaceColorCurveDetails::GetFloatCurvesFromAsset(UObject * SelectedAsset,TArray<FRichCurve> & FloatCurves) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400673)

<a id="sym-400711"></a>

## SNiagaraDataInterfaceError::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 28 · prototype

```
SNiagaraDataInterfaceError::DECLARE_DELEGATE(FOnFixTriggered)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFixTriggered). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-400712"></a>

## SNiagaraDataInterfaceError::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 31 · function

```
SNiagaraDataInterfaceError::SLATE_BEGIN_ARGS(SNiagaraDataInterfaceError)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-400713"></a>

## SNiagaraDataInterfaceError::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 32 · prototype

```
SNiagaraDataInterfaceError::SLATE_EVENT(FOnFixTriggered,OnFixTriggered)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-400714"></a>

## SNiagaraDataInterfaceError::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 35 · function

```
void SNiagaraDataInterfaceError::Construct(const FArguments & InArgs,UNiagaraDataInterface * InDataInterface,FNiagaraDataInterfaceError InError)
```

AST · строки 35–89

```
37 Записывает в OnFixTriggered значение InArgs._OnFixTriggered
39 Записывает в Error значение InError
40 Записывает в DataInterface значение InDataInterface
42 Объявляет — TSharedRef<SHorizontalBox> ErrorBox = SNew(SHorizontalBox);
44 Операция — ErrorBox->AddSlot() .AutoWidth() [ SNew(SHorizontalBox) .ToolTipText(GetErrorTextTooltip()) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Error")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Clipping(EWidgetClipping::ClipToBounds) .Text(GetErrorSummary()) ] ]
68 Если (Error.GetErrorFixable())
70   Операция — ErrorBox->AddSlot() .VAlign(VAlign_Top) .Padding(5, 0, 0, 0) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SNiagaraDataInterfaceError::OnFixNowClicked) .ToolTipText(NSLOCTEXT("NiagaraDataInterfaceError", "FixButtonLabelToolTip", "Fix the data linked to this interface.")) .Content() [ SNew(STextBlock) .Text(NSLOCTEXT("NiagaraDataInterfaceError", "FixButtonLabel", "Fix Now")) ] ]
85 Операция — ChildSlot [ ErrorBox ]
```

<a id="sym-400715"></a>

## SNiagaraDataInterfaceError::GetErrorSummary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 92 · function

```
FText SNiagaraDataInterfaceError::GetErrorSummary() const
```

Возвращает результат Error.GetErrorSummaryText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает Error.GetErrorSummaryText()
```

<a id="sym-400716"></a>

## SNiagaraDataInterfaceError::GetErrorTextTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 97 · function

```
FText SNiagaraDataInterfaceError::GetErrorTextTooltip() const
```

Возвращает результат Error.GetErrorText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Error.GetErrorText()
```

<a id="sym-400717"></a>

## SNiagaraDataInterfaceError::OnFixNowClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 102 · function

```
FReply SNiagaraDataInterfaceError::OnFixNowClicked()
```

AST · строки 102–109

```
104 Объявляет — FScopedTransaction ScopedTransaction(NSLOCTEXT("NiagaraDataInterfaceDetails", "FixDataInterfaceTransaction", "Fix asset for data interface"));
105 Вызывает OnFixTriggered.ExecuteIfBound()
106 Вызывает Error.TryFixError()
107 Вызывает DataInterface->PostEditChange()
108 Возвращает FReply::Handled()
```

<a id="sym-400718"></a>

## SNiagaraDataInterfaceFeedback::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 121 · prototype

```
SNiagaraDataInterfaceFeedback::DECLARE_DELEGATE(FOnFixTriggered)
```

Явное объявление · строки 121–121

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFixTriggered). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-400719"></a>

## SNiagaraDataInterfaceFeedback::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 124 · function

```
SNiagaraDataInterfaceFeedback::SLATE_BEGIN_ARGS(SNiagaraDataInterfaceFeedback)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-400720"></a>

## SNiagaraDataInterfaceFeedback::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 125 · prototype

```
SNiagaraDataInterfaceFeedback::SLATE_EVENT(FOnFixTriggered,OnFixTriggered)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-400721"></a>

## SNiagaraDataInterfaceFeedback::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 128 · function

```
void SNiagaraDataInterfaceFeedback::Construct(const FArguments & InArgs,UNiagaraDataInterface * InDataInterface,FNiagaraDataInterfaceFeedback InFeedback,bool bInWarning)
```

AST · строки 128–183

```
130 Записывает в OnFixTriggered значение InArgs._OnFixTriggered
132 Записывает в bWarning значение bInWarning
133 Записывает в Feedback значение InFeedback
134 Записывает в DataInterface значение InDataInterface
136 Объявляет — TSharedRef<SHorizontalBox> FeedbackBox = SNew(SHorizontalBox);
138 Операция — FeedbackBox->AddSlot() .AutoWidth() [ SNew(SHorizontalBox) .ToolTipText(GetFeedbackTextTooltip()) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(bWarning ? "Icons.Warning" : "Icons.Info")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .Clipping(EWidgetClipping::ClipToBounds) .Text(GetFeedbackSummary()) ] ]
162 Если (Feedback.GetFeedbackFixable())
164   Операция — FeedbackBox->AddSlot() .VAlign(VAlign_Top) .Padding(5, 0, 0, 0) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SNiagaraDataInterfaceFeedback::OnFixNowClicked) .ToolTipText(NSLOCTEXT("NiagaraDataInterfaceFeedback", "FixButtonLabelToolTip", "Fix the data linked to this interface.")) .Content() [ SNew(STextBlock) .Text(NSLOCTEXT("NiagaraDataInterfaceFeedback", "FixButtonLabel", "Fix Now")) ] ]
179 Операция — ChildSlot [ FeedbackBox ]
```

<a id="sym-400722"></a>

## SNiagaraDataInterfaceFeedback::GetFeedbackSummary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 186 · function

```
FText SNiagaraDataInterfaceFeedback::GetFeedbackSummary() const
```

Возвращает результат Feedback.GetFeedbackSummaryText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает Feedback.GetFeedbackSummaryText()
```

<a id="sym-400723"></a>

## SNiagaraDataInterfaceFeedback::GetFeedbackTextTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 191 · function

```
FText SNiagaraDataInterfaceFeedback::GetFeedbackTextTooltip() const
```

Возвращает результат Feedback.GetFeedbackText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает Feedback.GetFeedbackText()
```

<a id="sym-400724"></a>

## SNiagaraDataInterfaceFeedback::OnFixNowClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 196 · function

```
FReply SNiagaraDataInterfaceFeedback::OnFixNowClicked()
```

AST · строки 196–203

```
198 Объявляет — FScopedTransaction ScopedTransaction(NSLOCTEXT("NiagaraDataInterfaceDetails", "FixDataInterfaceTransaction", "Fix asset for data interface"));
199 Вызывает OnFixTriggered.ExecuteIfBound()
200 Вызывает Feedback.TryFixFeedback()
201 Вызывает DataInterface->PostEditChange()
202 Возвращает FReply::Handled()
```

<a id="sym-400725"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::FNiagaraDataInterfaceCustomNodeBuilder

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 217 · function

```
FNiagaraDataInterfaceCustomNodeBuilder::FNiagaraDataInterfaceCustomNodeBuilder(TWeakPtr<IDetailLayoutBuilder> InDetailBuilder)
```

AST · строки 217–220

```
218 Инициализирует — : WeakDetailBuilder(MoveTemp(InDetailBuilder))
219 Пустое тело функции.
```

<a id="sym-400726"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::Initialize

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 222 · function

```
void FNiagaraDataInterfaceCustomNodeBuilder::Initialize(UNiagaraDataInterface & InDataInterface)
```

AST · строки 222–227

```
224 Записывает в DataInterface значение &InDataInterface
225 Вызывает DataInterface->OnChanged().AddSP(this, &FNiagaraDataInterfaceCustomNodeBuilder::OnDataInterfaceChanged)
226 Вызывает DataInterface->OnErrorsRefreshed().AddSP(this, &FNiagaraDataInterfaceCustomNodeBuilder::OnRefreshErrorsRequested)
```

<a id="sym-400727"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::~FNiagaraDataInterfaceCustomNodeBuilder

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 229 · function

```
FNiagaraDataInterfaceCustomNodeBuilder::~FNiagaraDataInterfaceCustomNodeBuilder()
```

AST · строки 229–236

```
231 Если (DataInterface.IsValid())
233   Вызывает DataInterface->OnChanged().RemoveAll(this)
234   Вызывает DataInterface->OnErrorsRefreshed().RemoveAll(this)
```

<a id="sym-400728"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::SetOnRebuildChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 238 · function

```
void FNiagaraDataInterfaceCustomNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в OnRebuildChildren значение InOnRegenerateChildren
```

<a id="sym-400729"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::GenerateHeaderRowContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 243 · function

```
void FNiagaraDataInterfaceCustomNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-400730"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 244 · function

```
void FNiagaraDataInterfaceCustomNodeBuilder::Tick(float DeltaTime)
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-400731"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::RequiresTick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 245 · function

```
bool FNiagaraDataInterfaceCustomNodeBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–245

```
245 Возвращает false
```

<a id="sym-400732"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::InitiallyCollapsed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 246 · function

```
bool FNiagaraDataInterfaceCustomNodeBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–246

```
246 Возвращает false
```

<a id="sym-400733"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::GetName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 248 · function

```
FName FNiagaraDataInterfaceCustomNodeBuilder::GetName() const
```

AST · строки 248–252

```
250 Объявляет — static const FName NiagaraDataInterfaceCustomNodeBuilder("NiagaraDataInterfaceCustomNodeBuilder");
251 Возвращает NiagaraDataInterfaceCustomNodeBuilder
```

<a id="sym-400734"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::GenerateChildContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 254 · function

```
void FNiagaraDataInterfaceCustomNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 254–303

```
256 Объявляет — TArray<FNiagaraDataInterfaceError> Errors;
257 Объявляет — TArray<FNiagaraDataInterfaceFeedback> Warnings;
258 Объявляет — TArray<FNiagaraDataInterfaceFeedback> Infos;
259 Вызывает FNiagaraEditorModule::Get().GetDataInterfaceFeedbackSafe(DataInterface.Get(), Errors, Warnings, Infos)
261 Перебор — for (FNiagaraDataInterfaceError Error : Errors)
263   Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(NSLOCTEXT("NiagaraDataInterfaceDetails", "DataError", "Data Error"));
264   Операция — Row.WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SNiagaraDataInterfaceError, DataInterface.Get(), Error) .OnFixTriggered(this, &FNiagaraDataInterfaceCustomNodeBuilder::OnErrorFixTriggered) ] ]
275 Перебор — for (FNiagaraDataInterfaceFeedback Warning : Warnings)
277   Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(NSLOCTEXT("NiagaraDataInterfaceDetails", "DataWarning", "Data Warning"));
278   Операция — Row.WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SNiagaraDataInterfaceFeedback, DataInterface.Get(), Warning, true) .OnFixTriggered(this, &FNiagaraDataInterfaceCustomNodeBuilder::OnErrorFixTriggered) ] ]
289 Перебор — for (FNiagaraDataInterfaceFeedback Info : Infos)
291   Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(NSLOCTEXT("NiagaraDataInterfaceDetails", "DataInfo", "Data Info"));
292   Операция — Row.WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SNiagaraDataInterfaceFeedback, DataInterface.Get(), Info, false) .OnFixTriggered(this, &FNiagaraDataInterfaceCustomNodeBuilder::OnErrorFixTriggered) ] ]
```

<a id="sym-400735"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::OnDataInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 305 · function

```
void FNiagaraDataInterfaceCustomNodeBuilder::OnDataInterfaceChanged()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-400736"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::OnRefreshErrorsRequested

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 310 · function

```
void FNiagaraDataInterfaceCustomNodeBuilder::OnRefreshErrorsRequested()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-400737"></a>

## FNiagaraDataInterfaceCustomNodeBuilder::OnErrorFixTriggered

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 315 · function

```
void FNiagaraDataInterfaceCustomNodeBuilder::OnErrorFixTriggered()
```

AST · строки 315–326

```
317 Объявляет — FProperty* PropertyPlaceholder = nullptr;
318 Объявляет — FPropertyChangedEvent ChangeEvent(PropertyPlaceholder, EPropertyChangeType::Unspecified);
319 Если (TSharedPtr<IDetailLayoutBuilder> DetailBuilder = WeakDetailBuilder.Pin())
321   Если (DetailBuilder->GetPropertyUtilities()->GetNotifyHook() != nullptr)
323     Вызывает DetailBuilder->GetPropertyUtilities()->GetNotifyHook()->NotifyPostChange(ChangeEvent, PropertyPlaceholder)
```

<a id="sym-400738"></a>

## FNiagaraDataInterfaceDetailsBase::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 334 · function

```
void FNiagaraDataInterfaceDetailsBase::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 334–349

```
336 Записывает в PropertyUtilitiesWeak значение DetailBuilder.GetPropertyUtilities()
337 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
338 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
339 Вызывает check(SelectedObjects.Num() == 1)
340 Записывает в DataInterface значение Cast<UNiagaraDataInterface>(SelectedObjects[0].Get())
341 Вызывает check(DataInterface.IsValid())
342 Вызывает DataInterface->OnErrorsRefreshed().AddSP(this, &FNiagaraDataInterfaceDetailsBase::OnErrorsRefreshed)
343 Объявляет — IDetailCategoryBuilder& ErrorsBuilderRef = DetailBuilder.EditCategory(ErrorsCategoryName, LOCTEXT("ErrorsAndWarnings", "Errors And Warnings"), ECategoryPriority::Important);
344 Записывает в ErrorsCategoryBuilder значение &ErrorsBuilderRef
345 Записывает в CustomBuilder значение MakeShared<FNiagaraDataInterfaceCustomNodeBuilder>(Builder)
346 Вызывает CustomBuilder->Initialize(*DataInterface)
347 Вызывает ErrorsCategoryBuilder->AddCustomBuilder(CustomBuilder.ToSharedRef())
348 Вызывает OnErrorsRefreshed()
```

<a id="sym-400739"></a>

## FNiagaraDataInterfaceDetailsBase::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 351 · function

```
void FNiagaraDataInterfaceDetailsBase::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 351–355

```
353 Записывает в Builder значение DetailBuilder
354 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-400740"></a>

## FNiagaraDataInterfaceDetailsBase::OnErrorsRefreshed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 357 · function

```
void FNiagaraDataInterfaceDetailsBase::OnErrorsRefreshed()
```

AST · строки 357–378

```
359 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtilities = PropertyUtilitiesWeak.Pin();
360 Объявляет — bool bStillValid = DataInterface.IsValid() && Builder.IsValid() && PropertyUtilities.IsValid() && PropertyUtilities->GetSelectedObjects().Num() == 1 && PropertyUtilities->GetSelectedObjects()[0].IsValid() && PropertyUtilities->GetSelectedObjects()[0].Get() == DataInterface.Get();
368 Если (bStillValid)
370   Объявляет — TArray<FNiagaraDataInterfaceError> Errors;
371   Объявляет — TArray<FNiagaraDataInterfaceFeedback> Warnings;
372   Объявляет — TArray<FNiagaraDataInterfaceFeedback> Info;
373   Вызывает FNiagaraEditorModule::Get().GetDataInterfaceFeedbackSafe(DataInterface.Get(), Errors, Warnings, Info)
375   Объявляет — int CurrentErrorCount = Errors.Num() + Warnings.Num() + Info.Num();
376   Вызывает ErrorsCategoryBuilder->SetCategoryVisibility(CurrentErrorCount > 0)
```

<a id="sym-400741"></a>

## FNiagaraDataInterfaceDetailsBase::~FNiagaraDataInterfaceDetailsBase

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 380 · function

```
FNiagaraDataInterfaceDetailsBase::~FNiagaraDataInterfaceDetailsBase()
```

AST · строки 380–386

```
382 Если (DataInterface.IsValid())
384   Вызывает DataInterface->OnChanged().RemoveAll(this)
```

<a id="sym-400742"></a>

## FNiagaraDataInterfaceDetailsBase::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.cpp, строка 388 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceDetailsBase::MakeInstance()
```

AST · строки 388–391

```
390 Возвращает MakeShared<FNiagaraDataInterfaceDetailsBase>()
```

<a id="sym-400743"></a>

## FNiagaraDataInterfaceDetailsBase::~FNiagaraDataInterfaceDetailsBase

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.h, строка 19 · prototype

```
FNiagaraDataInterfaceDetailsBase::~FNiagaraDataInterfaceDetailsBase()
```

[Разбор связанной реализации](symbols-0401.md#sym-400741)

<a id="sym-400744"></a>

## FNiagaraDataInterfaceDetailsBase::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.h, строка 20 · prototype

```
void FNiagaraDataInterfaceDetailsBase::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400738)

<a id="sym-400745"></a>

## FNiagaraDataInterfaceDetailsBase::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.h, строка 21 · prototype

```
void FNiagaraDataInterfaceDetailsBase::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400739)

<a id="sym-400746"></a>

## FNiagaraDataInterfaceDetailsBase::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceDetailsBase::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400742)

<a id="sym-400747"></a>

## FNiagaraDataInterfaceDetailsBase::OnErrorsRefreshed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceDetails.h, строка 25 · prototype

```
void FNiagaraDataInterfaceDetailsBase::OnErrorsRefreshed()
```

[Разбор связанной реализации](symbols-0401.md#sym-400740)

<a id="sym-400748"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::~FNiagaraDataInterfaceGrid2DCollectionDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.cpp, строка 19 · function

```
FNiagaraDataInterfaceGrid2DCollectionDetails::~FNiagaraDataInterfaceGrid2DCollectionDetails()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-400749"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.cpp, строка 23 · function

```
void FNiagaraDataInterfaceGrid2DCollectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 23–100

```
25 Объявляет — static const FName GridCollectionCategoryName = TEXT("Grid");
27 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
28 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
29 Если (SelectedObjects.Num() != 1 || SelectedObjects[0]->IsA<UNiagaraDataInterfaceGrid2DCollection>() == false)
31   Завершает вызов без значения
34 Объявляет — UNiagaraDataInterfaceGrid2DCollection* Grid2DInterface = CastChecked<UNiagaraDataInterfaceGrid2DCollection>(SelectedObjects[0].Get());
35 Записывает в Grid2DInterfacePtr значение Grid2DInterface
37 Вызывает Grid2DInterface->OnChanged().RemoveAll(this)
38 Вызывает Grid2DInterface->OnChanged().AddSP(this, &FNiagaraDataInterfaceGrid2DCollectionDetails::OnInterfaceChanged)
40 Объявляет — IDetailCategoryBuilder* GridCollectionCategory = &DetailBuilder.EditCategory(GridCollectionCategoryName);
42 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
43 Вызывает GridCollectionCategory->GetDefaultProperties(Properties, true, true)
45 Перебор — for (TSharedPtr<IPropertyHandle> Property : Properties)
47   Объявляет — FProperty* PropertyPtr = Property->GetProperty();
49   Если (PropertyPtr->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceGrid2DCollection, PreviewAttribute))
51     Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
52     Вызывает GeneratePreviewAttributes(PossibleNames)
53     Записывает в PreviewAttributesBuilder значение SNew(SNiagaraNamePropertySelector, Property.ToSharedRef(), PossibleNames)
55     Объявляет — IDetailPropertyRow& PropertyRow = GridCollectionCategory->AddProperty(Property);
56     Операция — PropertyRow.CustomWidget(false) .NameContent() [ Property->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ PreviewAttributesBuilder.ToSharedRef() ]
67   Иначе
67     Если (PropertyPtr->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceGrid2DCollection, OverrideBufferFormat))
69       Объявляет — IDetailPropertyRow& PropertyRow = GridCollectionCategory->AddProperty(Property);
70       Операция — PropertyRow.CustomWidget(false) .NameContent() [ Property->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Visibility(this, &FNiagaraDataInterfaceGrid2DCollectionDetails::IsOverideFormatInvisibile) .Text(this, &FNiagaraDataInterfaceGrid2DCollectionDetails::GetDefaultFormatText) ] + SHorizontalBox::Slot() [ SNew(SBox) .Visibility(this, &FNiagaraDataInterfaceGrid2DCollectionDetails::IsOverideFormatVisibile) [ Property->CreatePropertyValueWidget() ] ] ]
94     Иначе
96       Вызывает GridCollectionCategory->AddProperty(Property)
```

<a id="sym-400750"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.cpp, строка 102 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceGrid2DCollectionDetails::MakeInstance()
```

AST · строки 102–105

```
104 Возвращает MakeShared<FNiagaraDataInterfaceGrid2DCollectionDetails>()
```

<a id="sym-400751"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.cpp, строка 107 · function

```
void FNiagaraDataInterfaceGrid2DCollectionDetails::OnInterfaceChanged()
```

Передаёт управление OnDataChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает OnDataChanged()
```

<a id="sym-400752"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::OnDataChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.cpp, строка 112 · function

```
void FNiagaraDataInterfaceGrid2DCollectionDetails::OnDataChanged()
```

AST · строки 112–120

```
114 Если (PreviewAttributesBuilder)
116   Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
117   Вызывает GeneratePreviewAttributes(PossibleNames)
118   Вызывает PreviewAttributesBuilder->SetSourceArray(PossibleNames)
```

<a id="sym-400753"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::GeneratePreviewAttributes

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.cpp, строка 122 · function

```
void FNiagaraDataInterfaceGrid2DCollectionDetails::GeneratePreviewAttributes(TArray<TSharedPtr<FName>> & SourceArray)
```

AST · строки 122–174

```
124 Вызывает SourceArray.Reset()
125 Вызывает SourceArray.Add(MakeShared<FName>(NAME_None))
127 Если ( UNiagaraDataInterfaceGrid2DCollection* Grid2DInterface = Grid2DInterfacePtr.Get() )
130   Объявляет — FName VariableName;
131   Если (UNiagaraNodeInput* NodeInput = Cast<UNiagaraNodeInput>(Grid2DInterface->GetOuter()))
133     Записывает в VariableName значение NodeInput->Input.GetName()
136   Если ( !VariableName.IsNone() )
139     Если (UNiagaraEmitter* OwnerEmitter = Grid2DInterface->GetTypedOuter<UNiagaraEmitter>())
141       Объявляет — FNiagaraAliasContext ResolveAliasesContext(FNiagaraAliasContext::ERapidIterationParameterMode::EmitterOrParticleScript);
142       Вызывает ResolveAliasesContext.ChangeEmitterToEmitterName(OwnerEmitter->GetUniqueEmitterName())
143       Записывает в VariableName значение FNiagaraUtilities::ResolveAliases(FNiagaraVariable(UNiagaraDataInterfaceGrid2DCollection::StaticClass(), VariableName), ResolveAliasesContext).GetName()
147     Объявляет — TArray<FNiagaraVariableBase> FoundVariables;
148     Объявляет — TArray<uint32> FoundVariableOffsets;
149     Объявляет — int32 FoundNumAttribChannelsFound;
152     Объявляет — UNiagaraSystem* OwningSystem = Grid2DInterface->GetTypedOuter<UNiagaraSystem>();
153     Объявляет — UNiagaraDataInterfaceGrid2DCollection* RuntimeGrid2DInterface = OwningSystem != nullptr ? Cast<UNiagaraDataInterfaceGrid2DCollection>(FNiagaraEditorUtilities::GetResolvedRuntimeInstanceForEditorDataInterfaceInstance(*OwningSystem, *Grid2DInterface)) : nullptr;
156     Если (RuntimeGrid2DInterface != nullptr)
158       Вызывает RuntimeGrid2DInterface->FindAttributes(FoundVariables, FoundVariableOffsets, FoundNumAttribChannelsFound)
161     Перебор — for (const FNiagaraVariableBase& Variable : FoundVariables)
163       Вызывает SourceArray.Add(MakeShared<FName>(FName(Variable.GetName())))
168   Цикл — for (int32 i = 0; i < Grid2DInterface->NumAttributes; ++i)
170     Объявляет — FString AttributeName = FString::Printf(TEXT("%s %d"), *UNiagaraDataInterfaceGrid2DCollection::AnonymousAttributeString, i);
171     Вызывает SourceArray.Add(MakeShared<FName>(FName(*AttributeName)))
```

<a id="sym-400754"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::IsOverideFormatVisibile

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.cpp, строка 176 · function

```
EVisibility FNiagaraDataInterfaceGrid2DCollectionDetails::IsOverideFormatVisibile() const
```

AST · строки 176–180

```
178 Объявляет — UNiagaraDataInterfaceGrid2DCollection* Grid2D = Grid2DInterfacePtr.Get();
179 Возвращает Grid2D && Grid2D->bOverrideFormat ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-400755"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::IsOverideFormatInvisibile

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.cpp, строка 182 · function

```
EVisibility FNiagaraDataInterfaceGrid2DCollectionDetails::IsOverideFormatInvisibile() const
```

AST · строки 182–186

```
184 Объявляет — UNiagaraDataInterfaceGrid2DCollection* Grid2D = Grid2DInterfacePtr.Get();
185 Возвращает Grid2D && !Grid2D->bOverrideFormat ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-400756"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::GetDefaultFormatText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.cpp, строка 188 · function

```
FText FNiagaraDataInterfaceGrid2DCollectionDetails::GetDefaultFormatText() const
```

AST · строки 188–194

```
190 Возвращает FText::Format( LOCTEXT("DefaultGridFormatFormat", "Using Project Default Format - {0}"), StaticEnum<ENiagaraGpuBufferFormat>()->GetDisplayValueAsText(GetDefault<UNiagaraSettings>()->DefaultGridFormat) )
```

<a id="sym-400757"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::~FNiagaraDataInterfaceGrid2DCollectionDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.h, строка 23 · prototype

```
FNiagaraDataInterfaceGrid2DCollectionDetails::~FNiagaraDataInterfaceGrid2DCollectionDetails()
```

[Разбор связанной реализации](symbols-0401.md#sym-400748)

<a id="sym-400758"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.h, строка 24 · prototype

```
void FNiagaraDataInterfaceGrid2DCollectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400749)

<a id="sym-400759"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceGrid2DCollectionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400750)

<a id="sym-400760"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.h, строка 28 · prototype

```
void FNiagaraDataInterfaceGrid2DCollectionDetails::OnInterfaceChanged()
```

[Разбор связанной реализации](symbols-0401.md#sym-400751)

<a id="sym-400761"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::OnDataChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.h, строка 29 · prototype

```
void FNiagaraDataInterfaceGrid2DCollectionDetails::OnDataChanged()
```

[Разбор связанной реализации](symbols-0401.md#sym-400752)

<a id="sym-400762"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::GeneratePreviewAttributes

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.h, строка 30 · prototype

```
void FNiagaraDataInterfaceGrid2DCollectionDetails::GeneratePreviewAttributes(TArray<TSharedPtr<FName>> & SourceArray)
```

[Разбор связанной реализации](symbols-0401.md#sym-400753)

<a id="sym-400763"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::IsOverideFormatVisibile

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.h, строка 32 · prototype

```
EVisibility FNiagaraDataInterfaceGrid2DCollectionDetails::IsOverideFormatVisibile() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400754)

<a id="sym-400764"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::IsOverideFormatInvisibile

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.h, строка 33 · prototype

```
EVisibility FNiagaraDataInterfaceGrid2DCollectionDetails::IsOverideFormatInvisibile() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400755)

<a id="sym-400765"></a>

## FNiagaraDataInterfaceGrid2DCollectionDetails::GetDefaultFormatText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid2DCollectionDetails.h, строка 34 · prototype

```
FText FNiagaraDataInterfaceGrid2DCollectionDetails::GetDefaultFormatText() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400756)

<a id="sym-400766"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::~FNiagaraDataInterfaceGrid3DCollectionDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.cpp, строка 19 · function

```
FNiagaraDataInterfaceGrid3DCollectionDetails::~FNiagaraDataInterfaceGrid3DCollectionDetails()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-400767"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.cpp, строка 23 · function

```
void FNiagaraDataInterfaceGrid3DCollectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 23–100

```
25 Объявляет — static const FName GridCollectionCategoryName = TEXT("Grid");
27 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
28 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
29 Если (SelectedObjects.Num() != 1 || SelectedObjects[0]->IsA<UNiagaraDataInterfaceGrid3DCollection>() == false)
31   Завершает вызов без значения
34 Объявляет — UNiagaraDataInterfaceGrid3DCollection* Grid3DInterface = CastChecked<UNiagaraDataInterfaceGrid3DCollection>(SelectedObjects[0].Get());
35 Записывает в Grid3DInterfacePtr значение Grid3DInterface
37 Вызывает Grid3DInterface->OnChanged().RemoveAll(this)
38 Вызывает Grid3DInterface->OnChanged().AddSP(this, &FNiagaraDataInterfaceGrid3DCollectionDetails::OnInterfaceChanged)
40 Объявляет — IDetailCategoryBuilder* GridCollectionCategory = &DetailBuilder.EditCategory(GridCollectionCategoryName);
42 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
43 Вызывает GridCollectionCategory->GetDefaultProperties(Properties, true, true)
45 Перебор — for (TSharedPtr<IPropertyHandle> Property : Properties)
47   Объявляет — FProperty* PropertyPtr = Property->GetProperty();
49   Если (PropertyPtr->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceGrid3DCollection, PreviewAttribute))
51     Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
52     Вызывает GeneratePreviewAttributes(PossibleNames)
53     Записывает в PreviewAttributesBuilder значение SNew(SNiagaraNamePropertySelector, Property.ToSharedRef(), PossibleNames)
55     Объявляет — IDetailPropertyRow& PropertyRow = GridCollectionCategory->AddProperty(Property);
56     Операция — PropertyRow.CustomWidget(false) .NameContent() [ Property->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ PreviewAttributesBuilder.ToSharedRef() ]
67   Иначе
67     Если (PropertyPtr->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceGrid3DCollection, OverrideBufferFormat))
69       Объявляет — IDetailPropertyRow& PropertyRow = GridCollectionCategory->AddProperty(Property);
70       Операция — PropertyRow.CustomWidget(false) .NameContent() [ Property->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Visibility(this, &FNiagaraDataInterfaceGrid3DCollectionDetails::IsOverideFormatInvisibile) .Text(this, &FNiagaraDataInterfaceGrid3DCollectionDetails::GetDefaultFormatText) ] + SHorizontalBox::Slot() [ SNew(SBox) .Visibility(this, &FNiagaraDataInterfaceGrid3DCollectionDetails::IsOverideFormatVisibile) [ Property->CreatePropertyValueWidget() ] ] ]
94     Иначе
96       Вызывает GridCollectionCategory->AddProperty(Property)
```

<a id="sym-400768"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.cpp, строка 102 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceGrid3DCollectionDetails::MakeInstance()
```

AST · строки 102–105

```
104 Возвращает MakeShared<FNiagaraDataInterfaceGrid3DCollectionDetails>()
```

<a id="sym-400769"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.cpp, строка 107 · function

```
void FNiagaraDataInterfaceGrid3DCollectionDetails::OnInterfaceChanged()
```

Передаёт управление OnDataChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает OnDataChanged()
```

<a id="sym-400770"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::OnDataChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.cpp, строка 112 · function

```
void FNiagaraDataInterfaceGrid3DCollectionDetails::OnDataChanged()
```

AST · строки 112–120

```
114 Если (PreviewAttributesBuilder)
116   Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
117   Вызывает GeneratePreviewAttributes(PossibleNames)
118   Вызывает PreviewAttributesBuilder->SetSourceArray(PossibleNames)
```

<a id="sym-400771"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::GeneratePreviewAttributes

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.cpp, строка 122 · function

```
void FNiagaraDataInterfaceGrid3DCollectionDetails::GeneratePreviewAttributes(TArray<TSharedPtr<FName>> & SourceArray)
```

AST · строки 122–174

```
124 Вызывает SourceArray.Reset()
125 Вызывает SourceArray.Add(MakeShared<FName>(NAME_None))
127 Если ( UNiagaraDataInterfaceGrid3DCollection* Grid3DInterface = Grid3DInterfacePtr.Get() )
130   Объявляет — FName VariableName;
131   Если (UNiagaraNodeInput* NodeInput = Cast<UNiagaraNodeInput>(Grid3DInterface->GetOuter()))
133     Записывает в VariableName значение NodeInput->Input.GetName()
136   Если ( !VariableName.IsNone() )
139     Если (UNiagaraEmitter* OwnerEmitter = Grid3DInterface->GetTypedOuter<UNiagaraEmitter>())
141       Объявляет — FNiagaraAliasContext ResolveAliasesContext(FNiagaraAliasContext::ERapidIterationParameterMode::EmitterOrParticleScript);
142       Вызывает ResolveAliasesContext.ChangeEmitterToEmitterName(OwnerEmitter->GetUniqueEmitterName())
143       Записывает в VariableName значение FNiagaraUtilities::ResolveAliases(FNiagaraVariable(UNiagaraDataInterfaceGrid3DCollection::StaticClass(), VariableName), ResolveAliasesContext).GetName()
147     Объявляет — TArray<FNiagaraVariableBase> FoundVariables;
148     Объявляет — TArray<uint32> FoundVariableOffsets;
149     Объявляет — int32 FoundNumAttribChannelsFound;
152     Объявляет — UNiagaraSystem* OwningSystem = Grid3DInterface->GetTypedOuter<UNiagaraSystem>();
153     Объявляет — UNiagaraDataInterfaceGrid3DCollection* RuntimeGrid3DInterface = OwningSystem != nullptr ? Cast<UNiagaraDataInterfaceGrid3DCollection>(FNiagaraEditorUtilities::GetResolvedRuntimeInstanceForEditorDataInterfaceInstance(*OwningSystem, *Grid3DInterface)) : nullptr;
156     Если (RuntimeGrid3DInterface != nullptr)
158       Вызывает RuntimeGrid3DInterface->FindAttributes(FoundVariables, FoundVariableOffsets, FoundNumAttribChannelsFound)
161     Перебор — for (const FNiagaraVariableBase& Variable : FoundVariables)
163       Вызывает SourceArray.Add(MakeShared<FName>(FName(Variable.GetName())))
168   Цикл — for (int32 i = 0; i < Grid3DInterface->NumAttributes; ++i)
170     Объявляет — FString AttributeName = FString::Printf(TEXT("%s %d"), *UNiagaraDataInterfaceGrid3DCollection::AnonymousAttributeString, i);
171     Вызывает SourceArray.Add(MakeShared<FName>(FName(*AttributeName)))
```

<a id="sym-400772"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::IsOverideFormatVisibile

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.cpp, строка 176 · function

```
EVisibility FNiagaraDataInterfaceGrid3DCollectionDetails::IsOverideFormatVisibile() const
```

AST · строки 176–180

```
178 Объявляет — UNiagaraDataInterfaceGrid3DCollection* Grid3D = Grid3DInterfacePtr.Get();
179 Возвращает Grid3D && Grid3D->bOverrideFormat ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-400773"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::IsOverideFormatInvisibile

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.cpp, строка 182 · function

```
EVisibility FNiagaraDataInterfaceGrid3DCollectionDetails::IsOverideFormatInvisibile() const
```

AST · строки 182–186

```
184 Объявляет — UNiagaraDataInterfaceGrid3DCollection* Grid3D = Grid3DInterfacePtr.Get();
185 Возвращает Grid3D && !Grid3D->bOverrideFormat ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-400774"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::GetDefaultFormatText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.cpp, строка 188 · function

```
FText FNiagaraDataInterfaceGrid3DCollectionDetails::GetDefaultFormatText() const
```

AST · строки 188–194

```
190 Возвращает FText::Format( LOCTEXT("DefaultGridFormatFormat", "Using Project Default Format - {0}"), StaticEnum<ENiagaraGpuBufferFormat>()->GetDisplayValueAsText(GetDefault<UNiagaraSettings>()->DefaultGridFormat) )
```

<a id="sym-400775"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::~FNiagaraDataInterfaceGrid3DCollectionDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.h, строка 23 · prototype

```
FNiagaraDataInterfaceGrid3DCollectionDetails::~FNiagaraDataInterfaceGrid3DCollectionDetails()
```

[Разбор связанной реализации](symbols-0401.md#sym-400766)

<a id="sym-400776"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.h, строка 24 · prototype

```
void FNiagaraDataInterfaceGrid3DCollectionDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400767)

<a id="sym-400777"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceGrid3DCollectionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400768)

<a id="sym-400778"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.h, строка 28 · prototype

```
void FNiagaraDataInterfaceGrid3DCollectionDetails::OnInterfaceChanged()
```

[Разбор связанной реализации](symbols-0401.md#sym-400769)

<a id="sym-400779"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::OnDataChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.h, строка 29 · prototype

```
void FNiagaraDataInterfaceGrid3DCollectionDetails::OnDataChanged()
```

[Разбор связанной реализации](symbols-0401.md#sym-400770)

<a id="sym-400780"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::GeneratePreviewAttributes

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.h, строка 30 · prototype

```
void FNiagaraDataInterfaceGrid3DCollectionDetails::GeneratePreviewAttributes(TArray<TSharedPtr<FName>> & SourceArray)
```

[Разбор связанной реализации](symbols-0401.md#sym-400771)

<a id="sym-400781"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::IsOverideFormatVisibile

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.h, строка 32 · prototype

```
EVisibility FNiagaraDataInterfaceGrid3DCollectionDetails::IsOverideFormatVisibile() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400772)

<a id="sym-400782"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::IsOverideFormatInvisibile

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.h, строка 33 · prototype

```
EVisibility FNiagaraDataInterfaceGrid3DCollectionDetails::IsOverideFormatInvisibile() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400773)

<a id="sym-400783"></a>

## FNiagaraDataInterfaceGrid3DCollectionDetails::GetDefaultFormatText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceGrid3DCollectionDetails.h, строка 34 · prototype

```
FText FNiagaraDataInterfaceGrid3DCollectionDetails::GetDefaultFormatText() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400774)

<a id="sym-400784"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::~FNiagaraDataInterfaceMeshRendererInfoDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.cpp, строка 19 · function

```
FNiagaraDataInterfaceMeshRendererInfoDetails::~FNiagaraDataInterfaceMeshRendererInfoDetails()
```

AST · строки 19–25

```
21 Если (DataInterface.IsValid())
23   Вызывает DataInterface->OnChanged().RemoveAll(this)
```

<a id="sym-400785"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.cpp, строка 27 · function

```
void FNiagaraDataInterfaceMeshRendererInfoDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 27–89

```
29 Записывает в LayoutBuilder значение &DetailBuilder
30 Вызывает FNiagaraDataInterfaceDetailsBase::CustomizeDetails(DetailBuilder)
32 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
33 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
34 Если (SelectedObjects.Num() != 1 || SelectedObjects[0]->IsA<UNiagaraDataInterfaceMeshRendererInfo>() == false)
36   Завершает вызов без значения
39 Объявляет — UNiagaraDataInterfaceMeshRendererInfo* Interface = CastChecked<UNiagaraDataInterfaceMeshRendererInfo>(SelectedObjects[0].Get());
40 Записывает в DataInterface значение Interface
42 Вызывает Interface->OnChanged().AddSP(this, &FNiagaraDataInterfaceMeshRendererInfoDetails::OnInterfaceChanged)
44 Вызывает GenerateRendererList()
46 Объявляет — static const FName SourceCategoryName = TEXT("Source");
47 Записывает в SourceCategory значение &DetailBuilder.EditCategory(SourceCategoryName, LOCTEXT("SourceCategory", "Source"))
49 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
50 Вызывает SourceCategory->GetDefaultProperties(Properties, true, true)
52 Объявляет — static const FName MeshRendererPropertyName = TEXT("MeshRenderer");
53 Записывает в MeshRendererProperty значение DetailBuilder.GetProperty(MeshRendererPropertyName)
54 Перебор — for (TSharedPtr<IPropertyHandle> Property : Properties)
56   Объявляет — FProperty* PropertyPtr = Property->GetProperty();
57   Если (PropertyPtr == MeshRendererProperty->GetProperty())
59     Записывает в MeshRendererWidget значение SNew(SMeshRendererComboBox) .OptionsSource(&RendererList) .InitiallySelectedItem(Interface->GetMeshRenderer()) .OnComboBoxOpening(this, &FNiagaraDataInterfaceMeshRendererInfoDetails::GenerateRendererList) .OnSelectionChanged(this, &FNiagaraDataInterfaceMeshRendererInfoDetails::SetSelectedRenderer) .OnGenerateWidget(this, &FNiagaraDataInterfaceMeshRendererInfoDetails::CreateRendererItemWidget) .AddMetaData<FTagMetaData>(TEXT("SelectMeshRendererCobmo")) [ SNew(STextBlock) .Text(this, &FNiagaraDataInterfaceMeshRendererInfoDetails::GetSelectedRendererTextLabel) ]
71     Объявляет — IDetailPropertyRow& RendererRow = SourceCategory->AddProperty(Property);
72     Операция — RendererRow.CustomWidget(false) .NameContent() [ Property->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ MeshRendererWidget.ToSharedRef() ]
83   Иначе
85     Вызывает SourceCategory->AddProperty(Property)
```

<a id="sym-400786"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.cpp, строка 91 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceMeshRendererInfoDetails::MakeInstance()
```

AST · строки 91–94

```
93 Возвращает MakeShared<FNiagaraDataInterfaceMeshRendererInfoDetails>()
```

<a id="sym-400787"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.cpp, строка 96 · function

```
void FNiagaraDataInterfaceMeshRendererInfoDetails::OnInterfaceChanged()
```

AST · строки 96–102

```
98 Если (!bSettingSelection && MeshRendererWidget.IsValid())
100   Вызывает MeshRendererWidget->SetSelectedItem(GetSelectedRenderer())
```

<a id="sym-400788"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::GenerateRendererList

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.cpp, строка 104 · function

```
void FNiagaraDataInterfaceMeshRendererInfoDetails::GenerateRendererList()
```

AST · строки 104–132

```
106 Вызывает RendererList.SetNum(0, EAllowShrinking::No)
107 Вызывает RendererLabels.SetNum(0, EAllowShrinking::No)
110 Если (auto Interface = DataInterface.Get())
112   Объявляет — UNiagaraSystem* System = nullptr;
113   Объявляет — FVersionedNiagaraEmitter EmitterHandle;
114   Вызывает FNiagaraEditorModule::Get().GetTargetSystemAndEmitterForDataInterface(Interface, System, EmitterHandle)
115   Если (System && EmitterHandle.GetEmitterData())
117     Перебор — for (auto RendererProps : EmitterHandle.GetEmitterData()->GetRenderers())
119       Если (auto MeshProps = Cast<UNiagaraMeshRendererProperties>(RendererProps))
121         Вызывает RendererList.Add(MeshProps)
122         Вызывает RendererLabels.Add(CreateRendererTextLabel(MeshProps))
126     Если (MeshRendererWidget.IsValid())
128       Вызывает MeshRendererWidget->RefreshOptions()
```

<a id="sym-400789"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::GetSelectedRenderer

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.cpp, строка 134 · function

```
UNiagaraMeshRendererProperties * FNiagaraDataInterfaceMeshRendererInfoDetails::GetSelectedRenderer() const
```

AST · строки 134–142

```
136 Объявляет — UObject* Value = nullptr;
137 Если (MeshRendererProperty.IsValid())
139   Вызывает MeshRendererProperty->GetValue(Value)
141 Возвращает Cast<UNiagaraMeshRendererProperties>(Value)
```

<a id="sym-400790"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::SetSelectedRenderer

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.cpp, строка 144 · function

```
void FNiagaraDataInterfaceMeshRendererInfoDetails::SetSelectedRenderer(TRendererPtr Selection,ESelectInfo::Type)
```

AST · строки 144–161

```
146 Если (MeshRendererProperty.IsValid() && DataInterface.IsValid())
148   Записывает в bSettingSelection значение true
149   Объявляет — UObject* Obj = nullptr;
150   Вызывает MeshRendererProperty->GetValue(Obj)
151   Если (Obj != Selection.Get())
153     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("FNiagaraDataInterfaceMeshRendererInfoDetails", "Change Mesh Renderer", "Change Mesh Renderer"));
154     Вызывает DataInterface->Modify()
155     Вызывает MeshRendererProperty->NotifyPreChange()
156     Вызывает MeshRendererProperty->SetValue(Selection.Get())
157     Вызывает MeshRendererProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
159   Записывает в bSettingSelection значение false
```

<a id="sym-400791"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::GetRendererTextLabel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.cpp, строка 163 · function

```
FText FNiagaraDataInterfaceMeshRendererInfoDetails::GetRendererTextLabel(TRendererPtr Renderer) const
```

AST · строки 163–171

```
165 Объявляет — int32 RendererIndex = Renderer.IsValid() ? RendererList.Find(Renderer) : INDEX_NONE;
166 Если (!RendererLabels.IsValidIndex(RendererIndex))
168   Возвращает LOCTEXT("NoneOption", "None")
170 Возвращает RendererLabels[RendererIndex]
```

<a id="sym-400792"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::CreateRendererItemWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.cpp, строка 173 · function

```
TSharedRef<SWidget> FNiagaraDataInterfaceMeshRendererInfoDetails::CreateRendererItemWidget(TRendererPtr Item)
```

AST · строки 173–177

```
175 Возвращает SNew(STextBlock) .Text(this, &FNiagaraDataInterfaceMeshRendererInfoDetails::GetRendererTextLabel, Item)
```

<a id="sym-400793"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::CreateRendererTextLabel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.cpp, строка 179 · function

```
FText FNiagaraDataInterfaceMeshRendererInfoDetails::CreateRendererTextLabel(const UNiagaraMeshRendererProperties * Properties)
```

AST · строки 179–199

```
181 Если (Properties == nullptr)
183   Возвращает LOCTEXT("NoneOption", "None")
186 Объявляет — UNiagaraEmitter* Emitter = Properties->GetTypedOuter<UNiagaraEmitter>();
187 Вызывает check(Emitter)
189 Объявляет — UNiagaraEmitterEditorData* EmitterEditorData = Properties->GetEmitterData() ? static_cast<UNiagaraEmitterEditorData*>(Properties->GetEmitterData()->GetEditorData()) : nullptr;
190 Если (EmitterEditorData == nullptr)
192   Возвращает LOCTEXT("NoneOption", "None")
194 Объявляет — UNiagaraStackEditorData& EmitterStackEditorData = EmitterEditorData->GetStackEditorData();
195 Объявляет — FString RendererStackEditorDataKey = FString::Printf(TEXT("Renderer-%s"), *Properties->GetName());
196 Объявляет — const FText* RendererDisplayName = EmitterStackEditorData.GetStackEntryDisplayName(RendererStackEditorDataKey);
198 Возвращает RendererDisplayName ? *RendererDisplayName : Properties->GetWidgetDisplayName()
```

<a id="sym-400794"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::~FNiagaraDataInterfaceMeshRendererInfoDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.h, строка 19 · prototype

```
FNiagaraDataInterfaceMeshRendererInfoDetails::~FNiagaraDataInterfaceMeshRendererInfoDetails()
```

[Разбор связанной реализации](symbols-0401.md#sym-400784)

<a id="sym-400795"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.h, строка 20 · prototype

```
void FNiagaraDataInterfaceMeshRendererInfoDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400785)

<a id="sym-400796"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceMeshRendererInfoDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400786)

<a id="sym-400797"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.h, строка 27 · prototype

```
void FNiagaraDataInterfaceMeshRendererInfoDetails::OnInterfaceChanged()
```

[Разбор связанной реализации](symbols-0401.md#sym-400787)

<a id="sym-400798"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::GenerateRendererList

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.h, строка 28 · prototype

```
void FNiagaraDataInterfaceMeshRendererInfoDetails::GenerateRendererList()
```

[Разбор связанной реализации](symbols-0401.md#sym-400788)

<a id="sym-400799"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::GetSelectedRenderer

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.h, строка 29 · prototype

```
UNiagaraMeshRendererProperties * FNiagaraDataInterfaceMeshRendererInfoDetails::GetSelectedRenderer() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400789)

<a id="sym-400800"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::SetSelectedRenderer

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.h, строка 30 · prototype

```
void FNiagaraDataInterfaceMeshRendererInfoDetails::SetSelectedRenderer(TRendererPtr Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0401.md#sym-400790)

<a id="sym-400801"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::GetRendererTextLabel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.h, строка 31 · prototype

```
FText FNiagaraDataInterfaceMeshRendererInfoDetails::GetRendererTextLabel(TRendererPtr Renderer) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400791)

<a id="sym-400802"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::GetSelectedRendererTextLabel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.h, строка 32 · function

```
FText FNiagaraDataInterfaceMeshRendererInfoDetails::GetSelectedRendererTextLabel() const
```

AST · строки 32–32

```
32 Возвращает CreateRendererTextLabel(GetSelectedRenderer())
```

<a id="sym-400803"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::CreateRendererItemWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.h, строка 33 · prototype

```
TSharedRef<SWidget> FNiagaraDataInterfaceMeshRendererInfoDetails::CreateRendererItemWidget(TRendererPtr Item)
```

[Разбор связанной реализации](symbols-0401.md#sym-400792)

<a id="sym-400804"></a>

## FNiagaraDataInterfaceMeshRendererInfoDetails::CreateRendererTextLabel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceMeshRendererInfoDetails.h, строка 35 · prototype

```
FText FNiagaraDataInterfaceMeshRendererInfoDetails::CreateRendererTextLabel(const UNiagaraMeshRendererProperties * Properties)
```

[Разбор связанной реализации](symbols-0401.md#sym-400793)

<a id="sym-400805"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.cpp, строка 16 · function

```
void FNiagaraDataInterfaceSkeletalMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 16–116

```
18 Записывает в LayoutBuilder значение &DetailBuilder
19 Объявляет — static const FName MeshCategoryName = TEXT("Mesh");
20 Объявляет — static const FName SkelCategoryName = TEXT("Skeleton");
22 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
23 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
24 Если (SelectedObjects.Num() != 1 || SelectedObjects[0]->IsA<UNiagaraDataInterfaceSkeletalMesh>() == false)
26   Завершает вызов без значения
29 Объявляет — UNiagaraDataInterfaceSkeletalMesh* Interface = CastChecked<UNiagaraDataInterfaceSkeletalMesh>(SelectedObjects[0].Get());
30 Записывает в MeshInterface значение Interface
32 Вызывает Interface->OnChanged().RemoveAll(this)
33 Вызывает Interface->OnChanged().AddSP(this, &FNiagaraDataInterfaceSkeletalMeshDetails::OnInterfaceChanged)
35 Записывает в SkinnedMeshObject значение Interface->GetSkinnedMesh(Cast<UNiagaraComponent>(Interface->GetOuter()))
36 Записывает в SkeletalMeshObject значение Cast<USkeletalMesh>(SkinnedMeshObject)
37 Если (SkeletalMeshObject.IsValid())
39   Вызывает SkeletalMeshObject->GetOnMeshChanged().RemoveAll(this)
40   Вызывает SkeletalMeshObject->GetOnMeshChanged().AddSP(this, &FNiagaraDataInterfaceSkeletalMeshDetails::OnDataChanged)
43 Записывает в MeshCategory значение &DetailBuilder.EditCategory(MeshCategoryName, LOCTEXT("Mesh", "Mesh"))
45 Объявляет — TArray<TSharedRef<IPropertyHandle>> MeshProperties;
46 Вызывает MeshCategory->GetDefaultProperties(MeshProperties, true, true)
48 Объявляет — TSharedPtr<IPropertyHandle> RegionsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceSkeletalMesh, SamplingRegions));
50 Перебор — for (TSharedPtr<IPropertyHandle> Property : MeshProperties)
52   Объявляет — FProperty* PropertyPtr = Property->GetProperty();
53   Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
54   Если (PropertyPtr == RegionsProperty->GetProperty())
56     Вызывает GenerateRegionsArray(PossibleNames)
57     Записывает в RegionsBuilder значение TSharedPtr<FNiagaraDetailSourcedArrayBuilder>(new FNiagaraDetailSourcedArrayBuilder(Property.ToSharedRef(), PossibleNames))
58     Вызывает MeshCategory->AddCustomBuilder(RegionsBuilder.ToSharedRef())
60   Иначе
62     Вызывает MeshCategory->AddProperty(Property)
67 Записывает в SkelCategory значение &DetailBuilder.EditCategory(SkelCategoryName, LOCTEXT("SkeletonCat", "Skeleton"))
69 Объявляет — TArray<TSharedRef<IPropertyHandle>> SkelProperties;
70 Вызывает SkelCategory->GetDefaultProperties(SkelProperties, true, true)
72 Объявляет — TSharedPtr<IPropertyHandle> BonesProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceSkeletalMesh, FilteredBones));
73 Объявляет — TSharedPtr<IPropertyHandle> SocketsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceSkeletalMesh, FilteredSockets));
74 Объявляет — TSharedPtr<IPropertyHandle> ExcludeBoneProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceSkeletalMesh, ExcludeBoneName));
76 Перебор — for (TSharedPtr<IPropertyHandle> Property : SkelProperties)
78   Объявляет — FProperty* PropertyPtr = Property->GetProperty();
79   Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
81   Если (PropertyPtr == BonesProperty->GetProperty())
83     Вызывает GenerateBonesArray(PossibleNames)
84     Записывает в BonesBuilder значение TSharedPtr<FNiagaraDetailSourcedArrayBuilder>(new FNiagaraDetailSourcedArrayBuilder(Property.ToSharedRef(), PossibleNames))
85     Вызывает SkelCategory->AddCustomBuilder(BonesBuilder.ToSharedRef())
87   Иначе
87     Если (PropertyPtr == SocketsProperty->GetProperty())
89       Вызывает GenerateSocketsArray(PossibleNames)
90       Записывает в SocketsBuilder значение TSharedPtr<FNiagaraDetailSourcedArrayBuilder>(new FNiagaraDetailSourcedArrayBuilder(Property.ToSharedRef(), PossibleNames))
91       Вызывает SkelCategory->AddCustomBuilder(SocketsBuilder.ToSharedRef())
93     Иначе
93       Если (PropertyPtr == ExcludeBoneProperty->GetProperty())
95         Вызывает GenerateBonesArray(PossibleNames)
96         Записывает в ExcludeBoneWidget значение SNew(SNiagaraNamePropertySelector, Property.ToSharedRef(), PossibleNames)
98         Объявляет — IDetailPropertyRow& ExcludeBoneRow = SkelCategory->AddProperty(Property);
99         Операция — ExcludeBoneRow.CustomWidget(false) .NameContent() [ Property->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ ExcludeBoneWidget.ToSharedRef() ]
110       Иначе
112         Вызывает SkelCategory->AddProperty(Property)
```

<a id="sym-400806"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.cpp, строка 118 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceSkeletalMeshDetails::MakeInstance()
```

AST · строки 118–121

```
120 Возвращает MakeShared<FNiagaraDataInterfaceSkeletalMeshDetails>()
```

<a id="sym-400807"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.cpp, строка 123 · function

```
void FNiagaraDataInterfaceSkeletalMeshDetails::OnInterfaceChanged()
```

AST · строки 123–140

```
126 Если (SkeletalMeshObject.IsValid())
128   Вызывает SkeletalMeshObject->GetOnMeshChanged().RemoveAll(this)
131 Объявляет — UNiagaraDataInterfaceSkeletalMesh* Interface = MeshInterface.Get();
132 Записывает в SkinnedMeshObject значение Interface->GetSkinnedMesh(Cast<UNiagaraComponent>(Interface->GetOuter()))
133 Записывает в SkeletalMeshObject значение Cast<USkeletalMesh>(SkinnedMeshObject)
134 Если (SkeletalMeshObject.IsValid())
136   Вызывает SkeletalMeshObject->GetOnMeshChanged().AddSP(this, &FNiagaraDataInterfaceSkeletalMeshDetails::OnDataChanged)
139 Вызывает OnDataChanged()
```

<a id="sym-400808"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::OnDataChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.cpp, строка 142 · function

```
void FNiagaraDataInterfaceSkeletalMeshDetails::OnDataChanged()
```

AST · строки 142–171

```
144 Если (RegionsBuilder)
146   Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
147   Вызывает GenerateRegionsArray(PossibleNames)
148   Вызывает RegionsBuilder->SetSourceArray(PossibleNames)
151 Если (BonesBuilder)
153   Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
154   Вызывает GenerateBonesArray(PossibleNames)
155   Вызывает BonesBuilder->SetSourceArray(PossibleNames)
158 Если (SocketsBuilder)
160   Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
161   Вызывает GenerateSocketsArray(PossibleNames)
162   Вызывает SocketsBuilder->SetSourceArray(PossibleNames)
165 Если (ExcludeBoneWidget)
167   Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
168   Вызывает GenerateBonesArray(PossibleNames)
169   Вызывает ExcludeBoneWidget->SetSourceArray(PossibleNames)
```

<a id="sym-400809"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::GenerateRegionsArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.cpp, строка 173 · function

```
void FNiagaraDataInterfaceSkeletalMeshDetails::GenerateRegionsArray(TArray<TSharedPtr<FName>> & SourceArray)
```

AST · строки 173–186

```
175 Вызывает SourceArray.Reset()
176 Если (UNiagaraDataInterfaceSkeletalMesh* Interface = MeshInterface.Get())
178   Если (USkeletalMesh* Mesh = Cast<USkeletalMesh>(Interface->GetSkinnedMesh(Cast<UNiagaraComponent>(Interface->GetOuter()))))
180     Перебор — for (FSkeletalMeshSamplingRegion Region : Mesh->GetSamplingInfo().Regions)
182       Вызывает SourceArray.Add(MakeShared<FName>(Region.Name))
```

<a id="sym-400810"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::GenerateBonesArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.cpp, строка 188 · function

```
void FNiagaraDataInterfaceSkeletalMeshDetails::GenerateBonesArray(TArray<TSharedPtr<FName>> & SourceArray)
```

AST · строки 188–201

```
190 Вызывает SourceArray.Reset()
191 Если (UNiagaraDataInterfaceSkeletalMesh* Interface = MeshInterface.Get())
193   Если (USkinnedAsset* Mesh = Interface->GetSkinnedMesh(Cast<UNiagaraComponent>(Interface->GetOuter())))
195     Перебор — for (const FMeshBoneInfo& Bone : Mesh->GetRefSkeleton().GetRefBoneInfo())
197       Вызывает SourceArray.Add(MakeShared<FName>(Bone.Name))
```

<a id="sym-400811"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::GenerateSocketsArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.cpp, строка 203 · function

```
void FNiagaraDataInterfaceSkeletalMeshDetails::GenerateSocketsArray(TArray<TSharedPtr<FName>> & SourceArray)
```

AST · строки 203–218

```
205 Вызывает SourceArray.Reset()
206 Если (MeshInterface.IsValid())
208   Объявляет — UNiagaraDataInterfaceSkeletalMesh* Interface = MeshInterface.Get();
209   Если (USkeletalMesh* Mesh = Cast<USkeletalMesh>(Interface->GetSkinnedMesh(Cast<UNiagaraComponent>(Interface->GetOuter()))))
211     Цикл — for (int32 SocketIdx = 0; SocketIdx < Mesh->NumSockets(); ++SocketIdx)
213       Объявляет — const USkeletalMeshSocket* SocketInfo = Mesh->GetSocketByIndex(SocketIdx);
214       Вызывает SourceArray.Add(MakeShared<FName>(SocketInfo->SocketName))
```

<a id="sym-400812"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::~FNiagaraDataInterfaceSkeletalMeshDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.cpp, строка 220 · function

```
FNiagaraDataInterfaceSkeletalMeshDetails::~FNiagaraDataInterfaceSkeletalMeshDetails()
```

AST · строки 220–230

```
222 Если (MeshInterface.IsValid())
224   Вызывает MeshInterface->OnChanged().RemoveAll(this)
226 Если (SkeletalMeshObject.IsValid())
228   Вызывает SkeletalMeshObject->GetOnMeshChanged().RemoveAll(this)
```

<a id="sym-400813"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::~FNiagaraDataInterfaceSkeletalMeshDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.h, строка 24 · prototype

```
FNiagaraDataInterfaceSkeletalMeshDetails::~FNiagaraDataInterfaceSkeletalMeshDetails()
```

[Разбор связанной реализации](symbols-0401.md#sym-400812)

<a id="sym-400814"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.h, строка 25 · prototype

```
void FNiagaraDataInterfaceSkeletalMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400805)

<a id="sym-400815"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.h, строка 26 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceSkeletalMeshDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400806)

<a id="sym-400816"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.h, строка 29 · prototype

```
void FNiagaraDataInterfaceSkeletalMeshDetails::OnInterfaceChanged()
```

[Разбор связанной реализации](symbols-0401.md#sym-400807)

<a id="sym-400817"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::OnDataChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.h, строка 30 · prototype

```
void FNiagaraDataInterfaceSkeletalMeshDetails::OnDataChanged()
```

[Разбор связанной реализации](symbols-0401.md#sym-400808)

<a id="sym-400818"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::GenerateRegionsArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.h, строка 31 · prototype

```
void FNiagaraDataInterfaceSkeletalMeshDetails::GenerateRegionsArray(TArray<TSharedPtr<FName>> & SourceArray)
```

[Разбор связанной реализации](symbols-0401.md#sym-400809)

<a id="sym-400819"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::GenerateBonesArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.h, строка 32 · prototype

```
void FNiagaraDataInterfaceSkeletalMeshDetails::GenerateBonesArray(TArray<TSharedPtr<FName>> & SourceArray)
```

[Разбор связанной реализации](symbols-0401.md#sym-400810)

<a id="sym-400820"></a>

## FNiagaraDataInterfaceSkeletalMeshDetails::GenerateSocketsArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSkeletalMeshDetails.h, строка 33 · prototype

```
void FNiagaraDataInterfaceSkeletalMeshDetails::GenerateSocketsArray(TArray<TSharedPtr<FName>> & SourceArray)
```

[Разбор связанной реализации](symbols-0401.md#sym-400811)

<a id="sym-400821"></a>

## FNiagaraDataInterfaceSocketReaderDetails::~FNiagaraDataInterfaceSocketReaderDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSocketReaderDetails.cpp, строка 13 · function

```
FNiagaraDataInterfaceSocketReaderDetails::~FNiagaraDataInterfaceSocketReaderDetails()
```

AST · строки 13–19

```
15 Если (UNiagaraDataInterfaceSocketReader* DataInterface = WeakDataInterface.Get())
17   Вызывает DataInterface->OnChanged().RemoveAll(this)
```

<a id="sym-400822"></a>

## FNiagaraDataInterfaceSocketReaderDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSocketReaderDetails.cpp, строка 21 · function

```
void FNiagaraDataInterfaceSocketReaderDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 21–59

```
23 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
24 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
25 Если (SelectedObjects.Num() != 1 || SelectedObjects[0]->IsA<UNiagaraDataInterfaceSocketReader>() == false)
27   Завершает вызов без значения
31 Объявляет — UNiagaraDataInterfaceSocketReader* DataInterface = CastChecked<UNiagaraDataInterfaceSocketReader>(SelectedObjects[0].Get());
32 Записывает в WeakDataInterface значение DataInterface
34 Вызывает DataInterface->OnChanged().RemoveAll(this)
35 Вызывает DataInterface->OnChanged().AddSP(this, &FNiagaraDataInterfaceSocketReaderDetails::OnDataChanged)
39 Объявляет — IDetailCategoryBuilder& DetailCategory = DetailBuilder.EditCategory("SocketReader");
41 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
42 Вызывает DetailCategory.GetDefaultProperties(Properties, true, true)
44 Объявляет — TSharedPtr<IPropertyHandle> FilteredSocketsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceSocketReader, FilteredSockets));
45 Перебор — for (TSharedPtr<IPropertyHandle> Property : Properties)
47   Объявляет — FProperty* PropertyPtr = Property->GetProperty();
48   Если (PropertyPtr == FilteredSocketsProperty->GetProperty())
50     Записывает в SocketArrayBuilder значение MakeShared<FNiagaraDetailSourcedArrayBuilder>(Property.ToSharedRef(), GetSocketNames())
51     Вызывает DetailCategory.AddCustomBuilder(SocketArrayBuilder.ToSharedRef())
53   Иначе
55     Вызывает DetailCategory.AddProperty(Property)
```

<a id="sym-400823"></a>

## FNiagaraDataInterfaceSocketReaderDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSocketReaderDetails.cpp, строка 61 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceSocketReaderDetails::MakeInstance()
```

AST · строки 61–64

```
63 Возвращает MakeShared<FNiagaraDataInterfaceSocketReaderDetails>()
```

<a id="sym-400824"></a>

## FNiagaraDataInterfaceSocketReaderDetails::OnDataChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSocketReaderDetails.cpp, строка 66 · function

```
void FNiagaraDataInterfaceSocketReaderDetails::OnDataChanged()
```

AST · строки 66–72

```
68 Если (SocketArrayBuilder.IsValid())
70   Вызывает SocketArrayBuilder->SetSourceArray(GetSocketNames())
```

<a id="sym-400825"></a>

## FNiagaraDataInterfaceSocketReaderDetails::GetSocketNames

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSocketReaderDetails.cpp, строка 74 · function

```
TArray<TSharedPtr<FName>> FNiagaraDataInterfaceSocketReaderDetails::GetSocketNames() const
```

AST · строки 74–82

```
76 Объявляет — TArray<TSharedPtr<FName>> SocketNames;
77 Если (UNiagaraDataInterfaceSocketReader* DataInterface = WeakDataInterface.Get())
79   Вызывает Algo::Transform(DataInterface->GetEditorSocketNames(), SocketNames, [](const FName& SocketName) { return MakeShared<FName>(SocketName); })
81 Возвращает SocketNames
```

<a id="sym-400826"></a>

## FNiagaraDataInterfaceSocketReaderDetails::GetSocketNames::__anon02986d0e0102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSocketReaderDetails.cpp, строка 79 · function

```
FNiagaraDataInterfaceSocketReaderDetails::GetSocketNames::__anon02986d0e0102(const FName& SocketName)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Возвращает MakeShared<FName>(SocketName)
```

<a id="sym-400827"></a>

## FNiagaraDataInterfaceSocketReaderDetails::~FNiagaraDataInterfaceSocketReaderDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSocketReaderDetails.h, строка 14 · prototype

```
FNiagaraDataInterfaceSocketReaderDetails::~FNiagaraDataInterfaceSocketReaderDetails()
```

[Разбор связанной реализации](symbols-0401.md#sym-400821)

<a id="sym-400828"></a>

## FNiagaraDataInterfaceSocketReaderDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSocketReaderDetails.h, строка 15 · prototype

```
void FNiagaraDataInterfaceSocketReaderDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400822)

<a id="sym-400829"></a>

## FNiagaraDataInterfaceSocketReaderDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSocketReaderDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceSocketReaderDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400823)

<a id="sym-400830"></a>

## FNiagaraDataInterfaceSocketReaderDetails::OnDataChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSocketReaderDetails.h, строка 19 · prototype

```
void FNiagaraDataInterfaceSocketReaderDetails::OnDataChanged()
```

[Разбор связанной реализации](symbols-0401.md#sym-400824)

<a id="sym-400831"></a>

## FNiagaraDataInterfaceSocketReaderDetails::GetSocketNames

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSocketReaderDetails.h, строка 21 · prototype

```
TArray<TSharedPtr<FName>> FNiagaraDataInterfaceSocketReaderDetails::GetSocketNames() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400825)

<a id="sym-400832"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::~FNiagaraDataInterfaceSpriteRendererInfoDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.cpp, строка 19 · function

```
FNiagaraDataInterfaceSpriteRendererInfoDetails::~FNiagaraDataInterfaceSpriteRendererInfoDetails()
```

AST · строки 19–25

```
21 Если (DataInterface.IsValid())
23   Вызывает DataInterface->OnChanged().RemoveAll(this)
```

<a id="sym-400833"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.cpp, строка 27 · function

```
void FNiagaraDataInterfaceSpriteRendererInfoDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 27–89

```
29 Записывает в LayoutBuilder значение &DetailBuilder
30 Вызывает FNiagaraDataInterfaceDetailsBase::CustomizeDetails(DetailBuilder)
32 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
33 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
34 Если (SelectedObjects.Num() != 1 || SelectedObjects[0]->IsA<UNiagaraDataInterfaceSpriteRendererInfo>() == false)
36   Завершает вызов без значения
39 Объявляет — UNiagaraDataInterfaceSpriteRendererInfo* Interface = CastChecked<UNiagaraDataInterfaceSpriteRendererInfo>(SelectedObjects[0].Get());
40 Записывает в DataInterface значение Interface
42 Вызывает Interface->OnChanged().AddSP(this, &FNiagaraDataInterfaceSpriteRendererInfoDetails::OnInterfaceChanged)
44 Вызывает GenerateRendererList()
46 Объявляет — static const FName SourceCategoryName = TEXT("Source");
47 Записывает в SourceCategory значение &DetailBuilder.EditCategory(SourceCategoryName, LOCTEXT("SourceCategory", "Source"))
49 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
50 Вызывает SourceCategory->GetDefaultProperties(Properties, true, true)
52 Объявляет — static const FName SpriteRendererPropertyName = TEXT("SpriteRenderer");
53 Записывает в SpriteRendererProperty значение DetailBuilder.GetProperty(SpriteRendererPropertyName)
54 Перебор — for (TSharedPtr<IPropertyHandle> Property : Properties)
56   Объявляет — FProperty* PropertyPtr = Property->GetProperty();
57   Если (PropertyPtr == SpriteRendererProperty->GetProperty())
59     Записывает в SpriteRendererWidget значение SNew(SSpriteRendererComboBox) .OptionsSource(&RendererList) .InitiallySelectedItem(Interface->GetSpriteRenderer()) .OnComboBoxOpening(this, &FNiagaraDataInterfaceSpriteRendererInfoDetails::GenerateRendererList) .OnSelectionChanged(this, &FNiagaraDataInterfaceSpriteRendererInfoDetails::SetSelectedRenderer) .OnGenerateWidget(this, &FNiagaraDataInterfaceSpriteRendererInfoDetails::CreateRendererItemWidget) .AddMetaData<FTagMetaData>(TEXT("SelectSpriteRendererCobmo")) [ SNew(STextBlock) .Text(this, &FNiagaraDataInterfaceSpriteRendererInfoDetails::GetSelectedRendererTextLabel) ]
71     Объявляет — IDetailPropertyRow& RendererRow = SourceCategory->AddProperty(Property);
72     Операция — RendererRow.CustomWidget(false) .NameContent() [ Property->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ SpriteRendererWidget.ToSharedRef() ]
83   Иначе
85     Вызывает SourceCategory->AddProperty(Property)
```

<a id="sym-400834"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.cpp, строка 91 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceSpriteRendererInfoDetails::MakeInstance()
```

AST · строки 91–94

```
93 Возвращает MakeShared<FNiagaraDataInterfaceSpriteRendererInfoDetails>()
```

<a id="sym-400835"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.cpp, строка 96 · function

```
void FNiagaraDataInterfaceSpriteRendererInfoDetails::OnInterfaceChanged()
```

AST · строки 96–102

```
98 Если (!bSettingSelection && SpriteRendererWidget.IsValid())
100   Вызывает SpriteRendererWidget->SetSelectedItem(GetSelectedRenderer())
```

<a id="sym-400836"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::GenerateRendererList

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.cpp, строка 104 · function

```
void FNiagaraDataInterfaceSpriteRendererInfoDetails::GenerateRendererList()
```

AST · строки 104–132

```
106 Вызывает RendererList.SetNum(0, EAllowShrinking::No)
107 Вызывает RendererLabels.SetNum(0, EAllowShrinking::No)
110 Если (auto Interface = DataInterface.Get())
112   Объявляет — UNiagaraSystem* System = nullptr;
113   Объявляет — FVersionedNiagaraEmitter EmitterHandle;
114   Вызывает FNiagaraEditorModule::Get().GetTargetSystemAndEmitterForDataInterface(Interface, System, EmitterHandle)
115   Если (System && EmitterHandle.GetEmitterData())
117     Перебор — for (auto RendererProps : EmitterHandle.GetEmitterData()->GetRenderers())
119       Если (auto SpriteProps = Cast<UNiagaraSpriteRendererProperties>(RendererProps))
121         Вызывает RendererList.Add(SpriteProps)
122         Вызывает RendererLabels.Add(CreateRendererTextLabel(SpriteProps))
126     Если (SpriteRendererWidget.IsValid())
128       Вызывает SpriteRendererWidget->RefreshOptions()
```

<a id="sym-400837"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::GetSelectedRenderer

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.cpp, строка 134 · function

```
UNiagaraSpriteRendererProperties * FNiagaraDataInterfaceSpriteRendererInfoDetails::GetSelectedRenderer() const
```

AST · строки 134–142

```
136 Объявляет — UObject* Value = nullptr;
137 Если (SpriteRendererProperty.IsValid())
139   Вызывает SpriteRendererProperty->GetValue(Value)
141 Возвращает Cast<UNiagaraSpriteRendererProperties>(Value)
```

<a id="sym-400838"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::SetSelectedRenderer

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.cpp, строка 144 · function

```
void FNiagaraDataInterfaceSpriteRendererInfoDetails::SetSelectedRenderer(TRendererPtr Selection,ESelectInfo::Type)
```

AST · строки 144–161

```
146 Если (SpriteRendererProperty.IsValid() && DataInterface.IsValid())
148   Записывает в bSettingSelection значение true
149   Объявляет — UObject* Obj = nullptr;
150   Вызывает SpriteRendererProperty->GetValue(Obj)
151   Если (Obj != Selection.Get())
153     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("FNiagaraDataInterfaceSpriteRendererInfoDetails", "Change Sprite Renderer", "Change Sprite Renderer"));
154     Вызывает DataInterface->Modify()
155     Вызывает SpriteRendererProperty->NotifyPreChange()
156     Вызывает SpriteRendererProperty->SetValue(Selection.Get())
157     Вызывает SpriteRendererProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
159   Записывает в bSettingSelection значение false
```

<a id="sym-400839"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::GetRendererTextLabel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.cpp, строка 163 · function

```
FText FNiagaraDataInterfaceSpriteRendererInfoDetails::GetRendererTextLabel(TRendererPtr Renderer) const
```

AST · строки 163–171

```
165 Объявляет — int32 RendererIndex = Renderer.IsValid() ? RendererList.Find(Renderer) : INDEX_NONE;
166 Если (!RendererLabels.IsValidIndex(RendererIndex))
168   Возвращает LOCTEXT("NoneOption", "None")
170 Возвращает RendererLabels[RendererIndex]
```

<a id="sym-400840"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::CreateRendererItemWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.cpp, строка 173 · function

```
TSharedRef<SWidget> FNiagaraDataInterfaceSpriteRendererInfoDetails::CreateRendererItemWidget(TRendererPtr Item)
```

AST · строки 173–177

```
175 Возвращает SNew(STextBlock) .Text(this, &FNiagaraDataInterfaceSpriteRendererInfoDetails::GetRendererTextLabel, Item)
```

<a id="sym-400841"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::CreateRendererTextLabel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.cpp, строка 179 · function

```
FText FNiagaraDataInterfaceSpriteRendererInfoDetails::CreateRendererTextLabel(const UNiagaraSpriteRendererProperties * Properties)
```

AST · строки 179–199

```
181 Если (Properties == nullptr)
183   Возвращает LOCTEXT("NoneOption", "None")
186 Объявляет — UNiagaraEmitter* Emitter = Properties->GetTypedOuter<UNiagaraEmitter>();
187 Вызывает check(Emitter)
189 Объявляет — UNiagaraEmitterEditorData* EmitterEditorData = Properties->GetEmitterData() ? static_cast<UNiagaraEmitterEditorData*>(Properties->GetEmitterData()->GetEditorData()) : nullptr;
190 Если (EmitterEditorData == nullptr)
192   Возвращает LOCTEXT("NoneOption", "None")
194 Объявляет — UNiagaraStackEditorData& EmitterStackEditorData = EmitterEditorData->GetStackEditorData();
195 Объявляет — FString RendererStackEditorDataKey = FString::Printf(TEXT("Renderer-%s"), *Properties->GetName());
196 Объявляет — const FText* RendererDisplayName = EmitterStackEditorData.GetStackEntryDisplayName(RendererStackEditorDataKey);
198 Возвращает RendererDisplayName ? *RendererDisplayName : Properties->GetWidgetDisplayName()
```

<a id="sym-400842"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::~FNiagaraDataInterfaceSpriteRendererInfoDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.h, строка 19 · prototype

```
FNiagaraDataInterfaceSpriteRendererInfoDetails::~FNiagaraDataInterfaceSpriteRendererInfoDetails()
```

[Разбор связанной реализации](symbols-0401.md#sym-400832)

<a id="sym-400843"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.h, строка 20 · prototype

```
void FNiagaraDataInterfaceSpriteRendererInfoDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400833)

<a id="sym-400844"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceSpriteRendererInfoDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400834)

<a id="sym-400845"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.h, строка 27 · prototype

```
void FNiagaraDataInterfaceSpriteRendererInfoDetails::OnInterfaceChanged()
```

[Разбор связанной реализации](symbols-0401.md#sym-400835)

<a id="sym-400846"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::GenerateRendererList

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.h, строка 28 · prototype

```
void FNiagaraDataInterfaceSpriteRendererInfoDetails::GenerateRendererList()
```

[Разбор связанной реализации](symbols-0401.md#sym-400836)

<a id="sym-400847"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::GetSelectedRenderer

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.h, строка 29 · prototype

```
UNiagaraSpriteRendererProperties * FNiagaraDataInterfaceSpriteRendererInfoDetails::GetSelectedRenderer() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400837)

<a id="sym-400848"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::SetSelectedRenderer

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.h, строка 30 · prototype

```
void FNiagaraDataInterfaceSpriteRendererInfoDetails::SetSelectedRenderer(TRendererPtr Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0401.md#sym-400838)

<a id="sym-400849"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::GetRendererTextLabel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.h, строка 31 · prototype

```
FText FNiagaraDataInterfaceSpriteRendererInfoDetails::GetRendererTextLabel(TRendererPtr Renderer) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400839)

<a id="sym-400850"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::GetSelectedRendererTextLabel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.h, строка 32 · function

```
FText FNiagaraDataInterfaceSpriteRendererInfoDetails::GetSelectedRendererTextLabel() const
```

AST · строки 32–32

```
32 Возвращает CreateRendererTextLabel(GetSelectedRenderer())
```

<a id="sym-400851"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::CreateRendererItemWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.h, строка 33 · prototype

```
TSharedRef<SWidget> FNiagaraDataInterfaceSpriteRendererInfoDetails::CreateRendererItemWidget(TRendererPtr Item)
```

[Разбор связанной реализации](symbols-0401.md#sym-400840)

<a id="sym-400852"></a>

## FNiagaraDataInterfaceSpriteRendererInfoDetails::CreateRendererTextLabel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceSpriteRendererInfoDetails.h, строка 35 · prototype

```
FText FNiagaraDataInterfaceSpriteRendererInfoDetails::CreateRendererTextLabel(const UNiagaraSpriteRendererProperties * Properties)
```

[Разбор связанной реализации](symbols-0401.md#sym-400841)

<a id="sym-400853"></a>

## FNiagaraDataInterfaceStaticMeshDetails::~FNiagaraDataInterfaceStaticMeshDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.cpp, строка 16 · function

```
FNiagaraDataInterfaceStaticMeshDetails::~FNiagaraDataInterfaceStaticMeshDetails()
```

AST · строки 16–26

```
18 Если (MeshInterface.IsValid())
20   Вызывает MeshInterface->OnChanged().RemoveAll(this)
22 Если (MeshObject.IsValid())
24   Вызывает MeshObject->GetOnMeshChanged().RemoveAll(this)
```

<a id="sym-400854"></a>

## FNiagaraDataInterfaceStaticMeshDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.cpp, строка 28 · function

```
void FNiagaraDataInterfaceStaticMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 28–79

```
30 Записывает в LayoutBuilder значение &DetailBuilder
31 Объявляет — static const FName MeshCategoryName = TEXT("Mesh");
33 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
34 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
35 Если (SelectedObjects.Num() != 1 || SelectedObjects[0]->IsA<UNiagaraDataInterfaceStaticMesh>() == false)
37   Завершает вызов без значения
40 Записывает в MeshInterface значение CastChecked<UNiagaraDataInterfaceStaticMesh>(SelectedObjects[0].Get())
41 Вызывает MeshInterface->OnChanged().RemoveAll(this)
42 Вызывает MeshInterface->OnChanged().AddSP(this, &FNiagaraDataInterfaceStaticMeshDetails::OnInterfaceChanged)
44 Объявляет — UObject* Component = nullptr;
45 Если (UNiagaraDataInterfaceStaticMesh* Interface = MeshInterface.Get())
47   Записывает в MeshObject значение Interface->ResolveStaticMesh(Component)
49 Если (MeshObject.IsValid())
51   Вызывает MeshObject->GetOnMeshChanged().RemoveAll(this)
52   Вызывает MeshObject->GetOnMeshChanged().AddSP(this, &FNiagaraDataInterfaceStaticMeshDetails::OnDataChanged)
55 Записывает в MeshCategory значение &DetailBuilder.EditCategory(MeshCategoryName, LOCTEXT("StaticMeshCat", "StaticMesh"))
57 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
58 Вызывает MeshCategory->GetDefaultProperties(Properties, true, true)
60 Объявляет — TSharedPtr<IPropertyHandle> SocketsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceStaticMesh, FilteredSockets));
62 Перебор — for (TSharedPtr<IPropertyHandle> Property : Properties)
64   Объявляет — FProperty* PropertyPtr = Property->GetProperty();
65   Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
67   Если (PropertyPtr == SocketsProperty->GetProperty())
69     Вызывает GenerateSocketsArray(PossibleNames)
70     Записывает в SocketsBuilder значение TSharedPtr<FNiagaraDetailSourcedArrayBuilder>(new FNiagaraDetailSourcedArrayBuilder(Property.ToSharedRef(), PossibleNames))
71     Вызывает MeshCategory->AddCustomBuilder(SocketsBuilder.ToSharedRef())
73   Иначе
75     Вызывает MeshCategory->AddProperty(Property)
```

<a id="sym-400855"></a>

## FNiagaraDataInterfaceStaticMeshDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.cpp, строка 81 · function

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceStaticMeshDetails::MakeInstance()
```

AST · строки 81–84

```
83 Возвращает MakeShared<FNiagaraDataInterfaceStaticMeshDetails>()
```

<a id="sym-400856"></a>

## FNiagaraDataInterfaceStaticMeshDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.cpp, строка 86 · function

```
void FNiagaraDataInterfaceStaticMeshDetails::OnInterfaceChanged()
```

AST · строки 86–106

```
88 Если (MeshObject.IsValid())
90   Вызывает MeshObject->GetOnMeshChanged().RemoveAll(this)
91   Записывает в MeshObject значение nullptr
94 Объявляет — UObject* Component = nullptr;
95 Если (UNiagaraDataInterfaceStaticMesh* Interface = MeshInterface.Get())
97   Записывает в MeshObject значение Interface->ResolveStaticMesh(Component)
100 Если (MeshObject.IsValid())
102   Вызывает MeshObject->GetOnMeshChanged().AddSP(this, &FNiagaraDataInterfaceStaticMeshDetails::OnDataChanged)
105 Вызывает OnDataChanged()
```

<a id="sym-400857"></a>

## FNiagaraDataInterfaceStaticMeshDetails::OnDataChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.cpp, строка 108 · function

```
void FNiagaraDataInterfaceStaticMeshDetails::OnDataChanged()
```

AST · строки 108–116

```
110 Если (SocketsBuilder)
112   Объявляет — TArray<TSharedPtr<FName>> PossibleNames;
113   Вызывает GenerateSocketsArray(PossibleNames)
114   Вызывает SocketsBuilder->SetSourceArray(PossibleNames)
```

<a id="sym-400858"></a>

## FNiagaraDataInterfaceStaticMeshDetails::GenerateSocketsArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.cpp, строка 118 · function

```
void FNiagaraDataInterfaceStaticMeshDetails::GenerateSocketsArray(TArray<TSharedPtr<FName>> & SourceArray)
```

AST · строки 118–128

```
120 Вызывает SourceArray.Reset()
121 Если (UStaticMesh* Mesh = MeshObject.Get())
123   Перебор — for (const UStaticMeshSocket* Socket : Mesh->Sockets)
125     Вызывает SourceArray.Add(MakeShared<FName>(Socket->SocketName))
```

<a id="sym-400859"></a>

## FNiagaraDataInterfaceStaticMeshDetails::~FNiagaraDataInterfaceStaticMeshDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.h, строка 23 · prototype

```
FNiagaraDataInterfaceStaticMeshDetails::~FNiagaraDataInterfaceStaticMeshDetails()
```

[Разбор связанной реализации](symbols-0401.md#sym-400853)

<a id="sym-400860"></a>

## FNiagaraDataInterfaceStaticMeshDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.h, строка 24 · prototype

```
void FNiagaraDataInterfaceStaticMeshDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400854)

<a id="sym-400861"></a>

## FNiagaraDataInterfaceStaticMeshDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDataInterfaceStaticMeshDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400855)

<a id="sym-400862"></a>

## FNiagaraDataInterfaceStaticMeshDetails::OnInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.h, строка 28 · prototype

```
void FNiagaraDataInterfaceStaticMeshDetails::OnInterfaceChanged()
```

[Разбор связанной реализации](symbols-0401.md#sym-400856)

<a id="sym-400863"></a>

## FNiagaraDataInterfaceStaticMeshDetails::OnDataChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.h, строка 29 · prototype

```
void FNiagaraDataInterfaceStaticMeshDetails::OnDataChanged()
```

[Разбор связанной реализации](symbols-0401.md#sym-400857)

<a id="sym-400864"></a>

## FNiagaraDataInterfaceStaticMeshDetails::GenerateSocketsArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDataInterfaceStaticMeshDetails.h, строка 31 · prototype

```
void FNiagaraDataInterfaceStaticMeshDetails::GenerateSocketsArray(TArray<TSharedPtr<FName>> & SourceArray)
```

[Разбор связанной реализации](symbols-0401.md#sym-400858)

<a id="sym-400865"></a>

## FNiagaraDecalRendererDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDecalRendererDetails.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> FNiagaraDecalRendererDetails::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FNiagaraDecalRendererDetails>()
```

<a id="sym-400866"></a>

## FNiagaraDecalRendererDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDecalRendererDetails.cpp, строка 18 · function

```
void FNiagaraDecalRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 18–32

```
20 Объявляет — static const FName OrderedCategories[] = { FName("Decal Rendering"), };
25 Объявляет — static const FName CollapsedCategories[] = { FName("Bindings"), FName("Rendering"), FName("Scalability"), };
31 Вызывает SetupCategories(DetailBuilder, MakeArrayView(OrderedCategories), MakeArrayView(CollapsedCategories))
```

<a id="sym-400867"></a>

## FNiagaraDecalRendererDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDecalRendererDetails.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraDecalRendererDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400865)

<a id="sym-400868"></a>

## FNiagaraDecalRendererDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDecalRendererDetails.h, строка 14 · prototype

```
void FNiagaraDecalRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400866)

<a id="sym-400869"></a>

## FNiagaraDetailSourcedArrayBuilder::FNiagaraDetailSourcedArrayBuilder

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDetailSourcedArrayBuilder.cpp, строка 15 · function

```
FNiagaraDetailSourcedArrayBuilder::FNiagaraDetailSourcedArrayBuilder(TSharedRef<IPropertyHandle> InBaseProperty,const TArray<TSharedPtr<FName>> & InOptionsSource,const FName InFNameSubproperty,bool InGenerateHeader,bool InDisplayResetToDefault,bool InDisplayElementNum,bool InAllowAutoFill)
```

AST · строки 15–22

```
16 Инициализирует — : FDetailArrayBuilder(InBaseProperty, InGenerateHeader, InDisplayResetToDefault, InDisplayElementNum) , OptionsSourceList(InOptionsSource) , ArrayProperty(InBaseProperty->AsArray()) , FNameSubproperty(InFNameSubproperty) , bAllowAutoFill(InAllowAutoFill)
21 Пустое тело функции.
```

<a id="sym-400870"></a>

## FNiagaraDetailSourcedArrayBuilder::GenerateHeaderRowContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDetailSourcedArrayBuilder.cpp, строка 24 · function

```
void FNiagaraDetailSourcedArrayBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 24–48

```
26 Вызывает FDetailArrayBuilder::GenerateHeaderRowContent(NodeRow)
28 Если (bAllowAutoFill)
30   Вызывает NodeRow.AddCustomContextMenuAction( FExecuteAction::CreateLambda( [this]() { ArrayProperty->EmptyArray(); int32 NumItems = 0; for (TSharedPtr<FName> Name : OptionsSourceList) { ArrayProperty->AddItem(); TSharedPtr<IPropertyHandle> Child = ArrayProperty->GetElement(NumItems++); Child->SetValue(*Name); } } ), LOCTEXT("AutoFillActionText", "Auto-fill all options"), LOCTEXT("AutoFillActionTooltip", "Resets this list to a list of all possible options") )
```

<a id="sym-400871"></a>

## FNiagaraDetailSourcedArrayBuilder::GenerateHeaderRowContent::__anon823237ef0102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDetailSourcedArrayBuilder.cpp, строка 33 · function

```
FNiagaraDetailSourcedArrayBuilder::GenerateHeaderRowContent::__anon823237ef0102()
```

Лямбда AST · строки 33–42

```
32 Захват лямбды — [this]
34 Вызывает ArrayProperty->EmptyArray()
35 Объявляет — int32 NumItems = 0;
36 Перебор — for (TSharedPtr<FName> Name : OptionsSourceList)
38   Вызывает ArrayProperty->AddItem()
39   Объявляет — TSharedPtr<IPropertyHandle> Child = ArrayProperty->GetElement(NumItems++);
40   Вызывает Child->SetValue(*Name)
```

<a id="sym-400872"></a>

## FNiagaraDetailSourcedArrayBuilder::OnGenerateEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDetailSourcedArrayBuilder.cpp, строка 50 · function

```
void FNiagaraDetailSourcedArrayBuilder::OnGenerateEntry(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 50–95

```
52 Объявляет — IDetailPropertyRow& RegionRow = ChildrenBuilder.AddProperty(PropertyHandle);
54 Объявляет — FNumberFormattingOptions NoCommas;
55 Записывает в NoCommas.UseGrouping значение false
56 Объявляет — const FText SlotDesc = FText::Format(LOCTEXT("ElementIndex", "Element #{0}"), FText::AsNumber(ArrayIndex, &NoCommas));
58 Вызывает RegionRow.DisplayName(SlotDesc)
60 Вызывает RegionRow.ShowPropertyButtons(true)
62 Объявляет — TSharedPtr<IPropertyHandle> SubPropertyHandle = PropertyHandle;
63 Если (FNameSubproperty != NAME_None)
65   Записывает в SubPropertyHandle значение PropertyHandle->GetChildHandle(FNameSubproperty).ToSharedRef()
68 Если (OptionsSourceList.Num() > 0)
70   Операция — RegionRow.CustomWidget(false) .NameContent() [ SubPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ SNew(SNiagaraNamePropertySelector, SubPropertyHandle.ToSharedRef(), OptionsSourceList) ]
81 Иначе
83   Операция — RegionRow.CustomWidget(false) .NameContent() [ SubPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ SubPropertyHandle->CreatePropertyValueWidget(false) ]
```

<a id="sym-400873"></a>

## FNiagaraDetailSourcedArrayBuilder::SetSourceArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDetailSourcedArrayBuilder.cpp, строка 97 · function

```
void FNiagaraDetailSourcedArrayBuilder::SetSourceArray(const TArray<TSharedPtr<FName>> & InOptionsSource)
```

AST · строки 97–101

```
99 Записывает в OptionsSourceList значение InOptionsSource
100 Вызывает RefreshChildren()
```

<a id="sym-400874"></a>

## FNiagaraDetailSourcedArrayBuilder::GenerateChildContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDetailSourcedArrayBuilder.cpp, строка 103 · function

```
void FNiagaraDetailSourcedArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 103–114

```
105 Объявляет — uint32 NumChildren = 0;
106 Вызывает ArrayProperty->GetNumElements(NumChildren)
108 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
110   Объявляет — TSharedRef<IPropertyHandle> ElementHandle = ArrayProperty->GetElement(ChildIndex);
112   Вызывает OnGenerateEntry(ElementHandle, ChildIndex, ChildrenBuilder)
```

<a id="sym-400875"></a>

## FNiagaraDetailSourcedArrayBuilder::FNiagaraDetailSourcedArrayBuilder

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDetailSourcedArrayBuilder.h, строка 19 · prototype

```
FNiagaraDetailSourcedArrayBuilder::FNiagaraDetailSourcedArrayBuilder(TSharedRef<IPropertyHandle> InBaseProperty,const TArray<TSharedPtr<FName>> & InOptionsSource,const FName InFNameSubproperty=NAME_None,bool InGenerateHeader=true,bool InDisplayResetToDefault=true,bool InDisplayElementNum=true,bool InAllowAutoFill=true)
```

[Разбор связанной реализации](symbols-0401.md#sym-400869)

<a id="sym-400876"></a>

## FNiagaraDetailSourcedArrayBuilder::GenerateHeaderRowContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDetailSourcedArrayBuilder.h, строка 21 · prototype

```
void FNiagaraDetailSourcedArrayBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0401.md#sym-400870)

<a id="sym-400877"></a>

## FNiagaraDetailSourcedArrayBuilder::GenerateChildContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDetailSourcedArrayBuilder.h, строка 22 · prototype

```
void FNiagaraDetailSourcedArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400874)

<a id="sym-400878"></a>

## FNiagaraDetailSourcedArrayBuilder::SetSourceArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDetailSourcedArrayBuilder.h, строка 24 · prototype

```
void FNiagaraDetailSourcedArrayBuilder::SetSourceArray(const TArray<TSharedPtr<FName>> & InOptionsSource)
```

[Разбор связанной реализации](symbols-0401.md#sym-400873)

<a id="sym-400879"></a>

## FNiagaraDetailSourcedArrayBuilder::OnGenerateEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraDetailSourcedArrayBuilder.h, строка 27 · prototype

```
void FNiagaraDetailSourcedArrayBuilder::OnGenerateEntry(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400872)

<a id="sym-400880"></a>

## FNiagaraLightRendererDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraLightRendererDetails.cpp, строка 11 · function

```
TSharedRef<IDetailCustomization> FNiagaraLightRendererDetails::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShared<FNiagaraLightRendererDetails>()
```

<a id="sym-400881"></a>

## FNiagaraLightRendererDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraLightRendererDetails.cpp, строка 16 · function

```
void FNiagaraLightRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 16–31

```
18 Объявляет — static const FName OrderedCategories[] = { FName("Light Rendering"), FName("Bindings"), };
24 Объявляет — static const FName CollapsedCategories[] = { FName("Rendering"), FName("Scalability"), };
30 Вызывает SetupCategories(DetailBuilder, MakeArrayView(OrderedCategories), MakeArrayView(CollapsedCategories))
```

<a id="sym-400882"></a>

## FNiagaraLightRendererDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraLightRendererDetails.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraLightRendererDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400880)

<a id="sym-400883"></a>

## FNiagaraLightRendererDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraLightRendererDetails.h, строка 14 · prototype

```
void FNiagaraLightRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400881)

<a id="sym-400884"></a>

## FNiagaraMeshRendererMeshDetailBuilder::FNiagaraMeshRendererMeshDetailBuilder

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 15 · function

```
FNiagaraMeshRendererMeshDetailBuilder::FNiagaraMeshRendererMeshDetailBuilder(TSharedPtr<IPropertyHandle> InParentProperty,TSharedPtr<IPropertyHandle> InMeshProperty,bool bInCanResetToDefault)
```

AST · строки 15–19

```
16 Инициализирует — : ParentProperty(InParentProperty) , MeshProperty(InMeshProperty) , bCanResetToDefault(bInCanResetToDefault)
19 Пустое тело функции.
```

<a id="sym-400885"></a>

## FNiagaraMeshRendererMeshDetailBuilder::GenerateHeaderRowContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 21 · function

```
void FNiagaraMeshRendererMeshDetailBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 21–58

```
23 Объявляет — TSharedPtr<SWidget> NameWidget = ParentProperty->CreatePropertyNameWidget();
24 Объявляет — TSharedPtr<SWidget> ValueWidget = MeshProperty->CreatePropertyValueWidget();
26 Если (bCanResetToDefault)
28   Объявляет — TSharedPtr<SHorizontalBox> Container;
29   Операция — SAssignNew(Container, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() [ ParentProperty->CreateDefaultPropertyButtonWidgets() ]
40   Записывает в ValueWidget значение Container
43 Объявляет — FUIAction CopyAction;
44 Объявляет — FUIAction PasteAction;
45 Вызывает ParentProperty->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
46 Вызывает NodeRow .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(300.0f) [ ValueWidget.ToSharedRef() ] .CopyAction(CopyAction) .PasteAction(PasteAction)
```

<a id="sym-400886"></a>

## FNiagaraMeshRendererMeshDetailBuilder::GenerateChildContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 60 · function

```
void FNiagaraMeshRendererMeshDetailBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 60–75

```
62 Объявляет — uint32 NumChildren = 0;
63 Если (ParentProperty->GetNumChildren(NumChildren) != FPropertyAccess::Fail)
65   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
67     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = ParentProperty->GetChildHandle(ChildIndex);
68     Если (ChildProperty.IsValid() && ChildProperty->GetProperty()->GetFName() != MeshProperty->GetProperty()->GetFName())
70       Вызывает ChildrenBuilder.AddProperty(ChildProperty.ToSharedRef()) .ShouldAutoExpand(false)
```

<a id="sym-400887"></a>

## FNiagaraMeshRendererMeshDetailBuilder::GetName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 77 · function

```
FName FNiagaraMeshRendererMeshDetailBuilder::GetName() const
```

AST · строки 77–81

```
79 Объявляет — static const FName NiagaraMeshRendererMeshDetailBuilder("NiagaraMeshRendererMeshDetailBuilder");
80 Возвращает NiagaraMeshRendererMeshDetailBuilder
```

<a id="sym-400888"></a>

## FNiagaraMeshRendererMeshDetailBuilder::SetOnRebuildChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 83 · function

```
void FNiagaraMeshRendererMeshDetailBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в OnRebuildChildren значение InOnRegenerateChildren
```

<a id="sym-400889"></a>

## FNiagaraMeshRendererMeshDetailBuilder::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 88 · function

```
void FNiagaraMeshRendererMeshDetailBuilder::Tick(float DeltaTime)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-400890"></a>

## FNiagaraMeshRendererMeshDetailBuilder::RequiresTick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 89 · function

```
bool FNiagaraMeshRendererMeshDetailBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–89

```
89 Возвращает false
```

<a id="sym-400891"></a>

## FNiagaraMeshRendererMeshDetailBuilder::InitiallyCollapsed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 90 · function

```
bool FNiagaraMeshRendererMeshDetailBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-400892"></a>

## FNiagaraMeshRendererMeshDetailBuilder::GetPropertyHandle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 91 · function

```
TSharedPtr<IPropertyHandle> FNiagaraMeshRendererMeshDetailBuilder::GetPropertyHandle() const
```

AST · строки 91–91

```
91 Возвращает ParentProperty
```

<a id="sym-400893"></a>

## FNiagaraMeshRendererMeshDetailBuilder::Rebuild

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 93 · function

```
void FNiagaraMeshRendererMeshDetailBuilder::Rebuild()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-400894"></a>

## FNiagaraMeshRendererDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 107 · function

```
TSharedRef<IDetailCustomization> FNiagaraMeshRendererDetails::MakeInstance()
```

AST · строки 107–110

```
109 Возвращает MakeShared<FNiagaraMeshRendererDetails>()
```

<a id="sym-400895"></a>

## FNiagaraMeshRendererDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 112 · function

```
void FNiagaraMeshRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 112–180

```
114 Записывает в LayoutBuilder значение &DetailBuilder
116 Объявляет — static const FName OrderedCategories[] = { FName("Mesh Rendering"), FName("Sorting"), FName("Visibility"), };
123 Объявляет — static const FName CollapsedCategories[] = { FName("Bindings"), FName("Rendering"), FName("Scalability"), FName("SubUV"), };
131 Вызывает SetupCategories(DetailBuilder, MakeArrayView(OrderedCategories), MakeArrayView(CollapsedCategories))
134 Объявляет — static const FName MeshesName = TEXT("Meshes");
135 Объявляет — static const FName EnableMeshFlipbookName = TEXT("bEnableMeshFlipbook");
138 Записывает в bEnableMeshFlipbook значение false
139 Объявляет — TSharedPtr<IPropertyHandle> EnableMeshFlipbookProperty = DetailBuilder.GetProperty(EnableMeshFlipbookName);
140 Если (EnableMeshFlipbookProperty.IsValid())
142   Вызывает EnableMeshFlipbookProperty->GetValue(bEnableMeshFlipbook)
143   Вызывает EnableMeshFlipbookProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FNiagaraMeshRendererDetails::OnInvalidateDetails))
146 Объявляет — TSharedPtr<IPropertyHandle> MeshesProperty = DetailBuilder.GetProperty(MeshesName);
147 Вызывает check(MeshesProperty.IsValid())
149 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(MeshesProperty->GetDefaultCategoryName(), MeshesProperty->GetDefaultCategoryText());
151 Объявляет — TSharedRef<FDetailArrayBuilder> MeshesBuilder = MakeShared<FDetailArrayBuilder>(MeshesProperty.ToSharedRef(), true, !bEnableMeshFlipbook, true);
152 Вызывает MeshesBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FNiagaraMeshRendererDetails::OnGenerateMeshWidget))
154 Вызывает CategoryBuilder.AddCustomBuilder(MeshesBuilder)
158 Объявляет — static const FName OverrideMaterialsName = TEXT("OverrideMaterials");
159 Объявляет — static const FName EnableOverrideMaterialsName = TEXT("bOverrideMaterials");
161 Записывает в bEnableMaterialOverrides значение false
162 Объявляет — TSharedPtr<IPropertyHandle> EnableOverrideMaterialsProperty = DetailBuilder.GetProperty(EnableOverrideMaterialsName);
163 Если (EnableOverrideMaterialsProperty.IsValid())
165   Вызывает EnableOverrideMaterialsProperty->GetValue(bEnableMaterialOverrides)
166   Вызывает EnableOverrideMaterialsProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FNiagaraMeshRendererDetails::OnInvalidateDetails))
169 Объявляет — TSharedPtr<IPropertyHandle> OverrideMaterialsProperty = DetailBuilder.GetProperty(OverrideMaterialsName);
170 Вызывает check(OverrideMaterialsProperty.IsValid())
172 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(OverrideMaterialsProperty->GetDefaultCategoryName(), OverrideMaterialsProperty->GetDefaultCategoryText());
174 Объявляет — TSharedRef<FDetailArrayBuilder> OverrideMaterialsBuilder = MakeShared<FDetailArrayBuilder>(OverrideMaterialsProperty.ToSharedRef(), true, bEnableMaterialOverrides, true);
175 Вызывает OverrideMaterialsBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FNiagaraMeshRendererDetails::OnGenerateMaterialOverrideWidget))
177 Вызывает CategoryBuilder.AddProperty(EnableOverrideMaterialsProperty)
178 Вызывает CategoryBuilder.AddCustomBuilder(OverrideMaterialsBuilder)
```

<a id="sym-400896"></a>

## FNiagaraMeshRendererDetails::OnInvalidateDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 182 · function

```
void FNiagaraMeshRendererDetails::OnInvalidateDetails()
```

AST · строки 182–188

```
184 Если (LayoutBuilder)
186   Вызывает LayoutBuilder->ForceRefreshDetails()
```

<a id="sym-400897"></a>

## FNiagaraMeshRendererDetails::OnGenerateMeshWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 190 · function

```
void FNiagaraMeshRendererDetails::OnGenerateMeshWidget(TSharedRef<IPropertyHandle> Property,int32 Index,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 190–197

```
192 Объявляет — static const FName MeshName = TEXT("Mesh");
193 Объявляет — TSharedPtr<IPropertyHandle> MeshChildProperty = Property->GetChildHandle(MeshName, false);
194 Вызывает check(MeshChildProperty.IsValid())
196 Вызывает ChildrenBuilder.AddCustomBuilder(MakeShared<FNiagaraMeshRendererMeshDetailBuilder>(Property, MeshChildProperty, !bEnableMeshFlipbook))
```

<a id="sym-400898"></a>

## FNiagaraMeshRendererDetails::OnGenerateMaterialOverrideWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.cpp, строка 199 · function

```
void FNiagaraMeshRendererDetails::OnGenerateMaterialOverrideWidget(TSharedRef<IPropertyHandle> Property,int32 Index,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 199–203

```
201 Объявляет — IDetailPropertyRow& Row = ChildrenBuilder.AddProperty(Property);
202 Вызывает Row.IsEnabled(bEnableMaterialOverrides)
```

<a id="sym-400899"></a>

## FNiagaraMeshRendererDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraMeshRendererDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400894)

<a id="sym-400900"></a>

## FNiagaraMeshRendererDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.h, строка 16 · prototype

```
void FNiagaraMeshRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400895)

<a id="sym-400901"></a>

## FNiagaraMeshRendererDetails::OnInvalidateDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.h, строка 19 · prototype

```
void FNiagaraMeshRendererDetails::OnInvalidateDetails()
```

[Разбор связанной реализации](symbols-0401.md#sym-400896)

<a id="sym-400902"></a>

## FNiagaraMeshRendererDetails::OnGenerateMeshWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.h, строка 20 · prototype

```
void FNiagaraMeshRendererDetails::OnGenerateMeshWidget(TSharedRef<IPropertyHandle> Property,int32 Index,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400897)

<a id="sym-400903"></a>

## FNiagaraMeshRendererDetails::OnGenerateMaterialOverrideWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraMeshRendererDetails.h, строка 22 · prototype

```
void FNiagaraMeshRendererDetails::OnGenerateMaterialOverrideWidget(TSharedRef<IPropertyHandle> Property,int32 Index,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400898)

<a id="sym-400904"></a>

## FNiagaraRendererDetails::SetupCategories

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraRendererDetails.cpp, строка 14 · function

```
void FNiagaraRendererDetails::SetupCategories(IDetailLayoutBuilder & DetailBuilder,TConstArrayView<FName> OrderedCategories,TConstArrayView<FName> CollapsedCategories)
```

AST · строки 14–99

```
17 Перебор — for (const FName& Category : OrderedCategories)
19   Вызывает DetailBuilder.EditCategory(Category)
24 Объявляет — TArray<FName> Categories;
25 Вызывает DetailBuilder.GetCategoryNames(Categories)
27 Объявляет — const ENiagaraCategoryExpandState CategoryExpandState = GetDefault<UNiagaraEditorSettings>()->RendererCategoryExpandState;
28 Объявляет — const bool bForceCollapse = CategoryExpandState == ENiagaraCategoryExpandState::CollapseAll;
29 Объявляет — const bool bForceExpand = CategoryExpandState == ENiagaraCategoryExpandState::ExpandAll;
30 Объявляет — const bool bExpandMmodified = CategoryExpandState == ENiagaraCategoryExpandState::DefaultExpandModified;
32 Перебор — for (const FName& Category : Categories)
34   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(Category);
36   Объявляет — bool bShouldCollapse = !bForceExpand && (bForceCollapse || CollapsedCategories.Contains(Category));
37   Если (bShouldCollapse && bExpandMmodified)
39     Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailBuilder.GetSelectedObjects();
41     Объявляет — TArray<TSharedRef<IPropertyHandle>> DefaultProperties;
42     Вызывает CategoryBuilder.GetDefaultProperties(DefaultProperties)
44     Перебор — for (const TSharedRef<IPropertyHandle>& PropertyHandle : DefaultProperties)
47       Если ( FStructProperty* StructProperty = CastField<FStructProperty>(PropertyHandle->GetProperty()) )
49         Если (StructProperty->Struct == FNiagaraVariableAttributeBinding::StaticStruct())
51           Перебор — for (TWeakObjectPtr<UObject> WeakSelectedObject : DetailBuilder.GetSelectedObjects())
53             Объявляет — UObject* SelectedObject = WeakSelectedObject.Get();
54             Если (SelectedObject == nullptr)
56               Переходит к следующей итерации — continue;
58             Объявляет — const FNiagaraVariableAttributeBinding* TargetVariableBinding = (FNiagaraVariableAttributeBinding*)PropertyHandle->GetValueBaseAddress((uint8*)SelectedObject);
59             Объявляет — const FNiagaraVariableAttributeBinding* DefaultVariableBinding = (FNiagaraVariableAttributeBinding*)PropertyHandle->GetValueBaseAddress((uint8*)SelectedObject->GetClass()->GetDefaultObject());
60             Если (TargetVariableBinding->MatchesDefault(*DefaultVariableBinding, ENiagaraRendererSourceDataMode::Particles) == false)
62               Записывает в bShouldCollapse значение false
63               Выходит из ближайшего цикла или switch — break;
66           Переходит к следующей итерации — continue;
89       Если (PropertyHandle->DiffersFromDefault())
91         Записывает в bShouldCollapse значение false
92         Выходит из ближайшего цикла или switch — break;
97   Вызывает CategoryBuilder.InitiallyCollapsed(bShouldCollapse)
```

<a id="sym-400905"></a>

## FNiagaraRendererDetails::SetupCategories

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraRendererDetails.h, строка 12 · prototype

```
void FNiagaraRendererDetails::SetupCategories(IDetailLayoutBuilder & DetailBuilder,TConstArrayView<FName> CategoryOrder,TConstArrayView<FName> CollapsedCategories)
```

[Разбор связанной реализации](symbols-0401.md#sym-400904)

<a id="sym-400906"></a>

## FNiagaraRibbonRendererDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraRibbonRendererDetails.cpp, строка 11 · function

```
TSharedRef<IDetailCustomization> FNiagaraRibbonRendererDetails::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShared<FNiagaraRibbonRendererDetails>()
```

<a id="sym-400907"></a>

## FNiagaraRibbonRendererDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraRibbonRendererDetails.cpp, строка 16 · function

```
void FNiagaraRibbonRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 16–35

```
18 Объявляет — static const FName OrderedCategories[] = { FName("Ribbon Rendering"), FName("Ribbon Shape"), FName("Ribbon Tessellation"), FName("Sorting"), FName("Visibility"), };
27 Объявляет — static const FName CollapsedCategories[] = { FName("Bindings"), FName("Rendering"), FName("Scalability"), };
34 Вызывает SetupCategories(DetailBuilder, MakeArrayView(OrderedCategories), MakeArrayView(CollapsedCategories))
```

<a id="sym-400908"></a>

## FNiagaraRibbonRendererDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraRibbonRendererDetails.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraRibbonRendererDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400906)

<a id="sym-400909"></a>

## FNiagaraRibbonRendererDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraRibbonRendererDetails.h, строка 14 · prototype

```
void FNiagaraRibbonRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400907)

<a id="sym-400910"></a>

## FNiagaraSpriteRendererDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraSpriteRendererDetails.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> FNiagaraSpriteRendererDetails::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FNiagaraSpriteRendererDetails>()
```

<a id="sym-400911"></a>

## FNiagaraSpriteRendererDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraSpriteRendererDetails.cpp, строка 18 · function

```
void FNiagaraSpriteRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 18–36

```
20 Объявляет — static const FName OrderedCategories[] = { FName("Sprite Rendering"), FName("Sorting"), FName("Visibility"), };
27 Объявляет — static const FName CollapsedCategories[] = { FName("SubUV"), FName("Cutout"), FName("Bindings"), FName("Rendering"), FName("Scalability"), };
35 Вызывает SetupCategories(DetailBuilder, MakeArrayView(OrderedCategories), MakeArrayView(CollapsedCategories))
```

<a id="sym-400912"></a>

## FNiagaraSpriteRendererDetails::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraSpriteRendererDetails.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FNiagaraSpriteRendererDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0401.md#sym-400910)

<a id="sym-400913"></a>

## FNiagaraSpriteRendererDetails::CustomizeDetails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/NiagaraSpriteRendererDetails.h, строка 14 · prototype

```
void FNiagaraSpriteRendererDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0401.md#sym-400911)

<a id="sym-400914"></a>

## SNiagaraNamePropertySelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.cpp, строка 15 · function

```
void SNiagaraNamePropertySelector::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InBaseProperty,const TArray<TSharedPtr<FName>> & InOptionsSource)
```

AST · строки 15–134

```
17 Записывает в PropertyHandle значение InBaseProperty
18 Записывает в OptionsSourceList значение InOptionsSource
19 Вызывает GenerateFilteredElementList(CurrentSearchString.ToString())
21 Вызывает SAssignNew(ElementsListView, SListView<TSharedPtr<FName>>) .ListItemsSource(&FilteredSourceList) .OnSelectionChanged(this, &SNiagaraNamePropertySelector::OnSelectionChanged) .OnGenerateRow(this, &SNiagaraNamePropertySelector::GenerateAddElementRow) .SelectionMode(ESelectionMode::Single)
27 Вызывает ElementsListView->RequestListRefresh()
29 Вызывает SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("ArrayAddElementSearchBoxHint", "Search Elements")) .OnTextChanged(this, &SNiagaraNamePropertySelector::OnSearchBoxTextChanged) .OnTextCommitted(this, &SNiagaraNamePropertySelector::OnSearchBoxTextCommitted)
35 Объявляет — SComboButton::FArguments Args;
36 Вызывает Args.ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(1.f, 1.f) [ SNew(STextBlock) .Text(this, &SNiagaraNamePropertySelector::GetComboText) ] ] .MenuContent() [ SNew(SListViewSelectorDropdownMenu<TSharedPtr<FName>>, SearchBox, ElementsListView) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(2) [ SNew(SBox) .WidthOverride(175) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(1.f) .AutoHeight() [ SearchBox.ToSharedRef() ] + SVerticalBox::Slot() .MaxHeight(400) .Padding(8.f) [ ElementsListView.ToSharedRef() ] ] ] ] ] .IsFocusable(true) .ContentPadding(FMargin(5, 0)) .OnComboBoxOpened(this, &SNiagaraNamePropertySelector::OnComboOpening)
80 Вызывает SAssignNew(ElementButton, SComboButton) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(1.f, 1.f) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor(1, 1, 1, 1)) .Text(this, &SNiagaraNamePropertySelector::GetComboText) ] ] .MenuContent() [ SNew(SListViewSelectorDropdownMenu<TSharedPtr<FName>>, SearchBox, ElementsListView) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(2) [ SNew(SBox) .WidthOverride(175) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(1.f) .AutoHeight() [ SearchBox.ToSharedRef() ] + SVerticalBox::Slot() .MaxHeight(400) .Padding(8.f) [ ElementsListView.ToSharedRef() ] ] ] ] ] .IsFocusable(true) .ContentPadding(FMargin(5, 0)) .OnComboBoxOpened(this, &SNiagaraNamePropertySelector::OnComboOpening)
126 Вызывает ElementsListView->EnableToolTipForceField(true)
128 Вызывает ElementButton->SetMenuContentWidgetToFocus(SearchBox)
130 Операция — ChildSlot [ ElementButton.ToSharedRef() ]
```

<a id="sym-400915"></a>

## SNiagaraNamePropertySelector::OnSearchBoxTextChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.cpp, строка 136 · function

```
void SNiagaraNamePropertySelector::OnSearchBoxTextChanged(const FText & InSearchText)
```

AST · строки 136–150

```
138 Записывает в CurrentSearchString значение InSearchText
141 Вызывает ElementsListView->ClearSelection()
142 Вызывает GenerateFilteredElementList(CurrentSearchString.ToString())
144 Если (FilteredSourceList.Num() > 0)
146   Вызывает ElementsListView->SetSelection(FilteredSourceList[0], ESelectInfo::OnNavigation)
149 Вызывает ElementsListView->RequestListRefresh()
```

<a id="sym-400916"></a>

## SNiagaraNamePropertySelector::GenerateFilteredElementList

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.cpp, строка 152 · function

```
void SNiagaraNamePropertySelector::GenerateFilteredElementList(const FString & InSearchText)
```

AST · строки 152–170

```
154 Если (InSearchText.IsEmpty())
156   Вызывает FilteredSourceList.Empty()
157   Вызывает FilteredSourceList.Append(OptionsSourceList)
159 Иначе
161   Вызывает FilteredSourceList.Empty()
162   Перебор — for (TSharedPtr<FName> Name : OptionsSourceList)
164     Если (Name->ToString().Contains(InSearchText))
166       Вызывает FilteredSourceList.AddUnique(Name)
```

<a id="sym-400917"></a>

## SNiagaraNamePropertySelector::SetSourceArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.cpp, строка 172 · function

```
void SNiagaraNamePropertySelector::SetSourceArray(TArray<TSharedPtr<FName>> & InOptionsSource)
```

AST · строки 172–180

```
174 Записывает в OptionsSourceList значение InOptionsSource
175 Вызывает GenerateFilteredElementList(CurrentSearchString.ToString())
176 Если (ElementsListView.IsValid())
178   Вызывает ElementsListView->RequestListRefresh()
```

<a id="sym-400918"></a>

## SNiagaraNamePropertySelector::OnSearchBoxTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.cpp, строка 182 · function

```
void SNiagaraNamePropertySelector::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 182–185

```
183 Пустое тело функции.
```

<a id="sym-400919"></a>

## SNiagaraNamePropertySelector::GenerateAddElementRow

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.cpp, строка 187 · function

```
TSharedRef<ITableRow> SNiagaraNamePropertySelector::GenerateAddElementRow(TSharedPtr<FName> Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 187–203

```
189 Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.NoHoverTableRow")) .ShowSelection(true) [ SNew(SBox) .Padding(2.f) [ SNew(STextBlock) .Text(FText::FromString(Entry->ToString())) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.NamePropertySelectionEntry") .HighlightText(this, &SNiagaraNamePropertySelector::GetCurrentSearchString) ] ]
```

<a id="sym-400920"></a>

## SNiagaraNamePropertySelector::GetComboText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.cpp, строка 205 · function

```
FText SNiagaraNamePropertySelector::GetComboText() const
```

AST · строки 205–210

```
207 Объявляет — FText ValueText;
208 Вызывает PropertyHandle->GetValueAsDisplayText(ValueText)
209 Возвращает ValueText
```

<a id="sym-400921"></a>

## SNiagaraNamePropertySelector::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.cpp, строка 212 · function

```
void SNiagaraNamePropertySelector::OnSelectionChanged(TSharedPtr<FName> InNewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 212–219

```
214 Если (InNewSelection.IsValid() && (SelectInfo != ESelectInfo::OnNavigation))
216   Вызывает PropertyHandle->SetValue(*InNewSelection)
217   Вызывает ElementButton->SetIsOpen(false, false)
```

<a id="sym-400922"></a>

## SNiagaraNamePropertySelector::OnComboOpening

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.cpp, строка 221 · function

```
void SNiagaraNamePropertySelector::OnComboOpening()
```

AST · строки 221–224

```
223 Вызывает SearchBox->SetText(FText::GetEmpty())
```

<a id="sym-400923"></a>

## SNiagaraNamePropertySelector::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 18 · function

```
SNiagaraNamePropertySelector::SLATE_BEGIN_ARGS(SNiagaraNamePropertySelector)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-400924"></a>

## SNiagaraNamePropertySelector::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 19 · prototype

```
SNiagaraNamePropertySelector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-400925"></a>

## SNiagaraNamePropertySelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 21 · prototype

```
void SNiagaraNamePropertySelector::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InBaseProperty,const TArray<TSharedPtr<FName>> & InOptionsSource)
```

[Разбор связанной реализации](symbols-0401.md#sym-400914)

<a id="sym-400926"></a>

## SNiagaraNamePropertySelector::SetSourceArray

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 23 · prototype

```
void SNiagaraNamePropertySelector::SetSourceArray(TArray<TSharedPtr<FName>> & InOptionsSource)
```

[Разбор связанной реализации](symbols-0401.md#sym-400917)

<a id="sym-400927"></a>

## SNiagaraNamePropertySelector::OnComboOpening

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 26 · prototype

```
void SNiagaraNamePropertySelector::OnComboOpening()
```

[Разбор связанной реализации](symbols-0401.md#sym-400922)

<a id="sym-400928"></a>

## SNiagaraNamePropertySelector::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 28 · prototype

```
void SNiagaraNamePropertySelector::OnSelectionChanged(TSharedPtr<FName> InNewSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0401.md#sym-400921)

<a id="sym-400929"></a>

## SNiagaraNamePropertySelector::MakeSelectionWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 30 · prototype

```
TSharedRef<SWidget> SNiagaraNamePropertySelector::MakeSelectionWidget(TSharedPtr<FName> InItem)
```

Реализация для этой записи пока не установлена.

<a id="sym-400930"></a>

## SNiagaraNamePropertySelector::GetComboText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 32 · prototype

```
FText SNiagaraNamePropertySelector::GetComboText() const
```

[Разбор связанной реализации](symbols-0401.md#sym-400920)

<a id="sym-400931"></a>

## SNiagaraNamePropertySelector::OnSearchBoxTextChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 34 · prototype

```
void SNiagaraNamePropertySelector::OnSearchBoxTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0401.md#sym-400915)

<a id="sym-400932"></a>

## SNiagaraNamePropertySelector::OnSearchBoxTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 36 · prototype

```
void SNiagaraNamePropertySelector::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0401.md#sym-400918)

<a id="sym-400933"></a>

## SNiagaraNamePropertySelector::GenerateAddElementRow

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 38 · prototype

```
TSharedRef<ITableRow> SNiagaraNamePropertySelector::GenerateAddElementRow(TSharedPtr<FName> Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0401.md#sym-400919)

<a id="sym-400934"></a>

## SNiagaraNamePropertySelector::GenerateFilteredElementList

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 40 · prototype

```
void SNiagaraNamePropertySelector::GenerateFilteredElementList(const FString & InSearchText)
```

[Разбор связанной реализации](symbols-0401.md#sym-400916)

<a id="sym-400935"></a>

## SNiagaraNamePropertySelector::GetCurrentSearchString

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/DetailCustomizations/SNiagaraNamePropertySelector.h, строка 42 · function

```
FText SNiagaraNamePropertySelector::GetCurrentSearchString() const
```

AST · строки 42–42

```
42 Возвращает CurrentSearchString
```

<a id="sym-400936"></a>

## UE::NiagaraEditorWidgets::ResolveNiagaraCurveModel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Misc/CurveEditorIntegrationUtils.cpp, строка 11 · function

```
TUniquePtr<FCurveModel> UE::NiagaraEditorWidgets::ResolveNiagaraCurveModel(const CurveEditor::FCurveModelLookUpArgs & InArgs)
```

AST · строки 11–37

```
13 Объявляет — const CurveEditor::FCurveMetaDataIdentifiers* Metadata = InArgs.GetCurveMetaData();
14 Если (!Metadata)
16   Возвращает nullptr
19 Объявляет — UNiagaraDataInterfaceCurveBase* CurveOwner = Cast<UNiagaraDataInterfaceCurveBase>(Metadata->Owner.Get());
20 Если (!CurveOwner)
22   Возвращает nullptr
25 Объявляет — TArray<UNiagaraDataInterfaceCurveBase::FCurveData> CurveData;
26 Вызывает CurveOwner->GetCurveData(CurveData)
27 Если (CurveData.Num() == 1)
29   Возвращает MakeUnique<FRichCurveEditorModelRaw>(CurveData[0].Curve, CurveOwner)
32 Объявляет — const UNiagaraDataInterfaceCurveBase::FCurveData* Data = CurveData.FindByPredicate([Metadata](const UNiagaraDataInterfaceCurveBase::FCurveData& Data) { return Data.Name == Metadata->ChannelName; });
36 Возвращает Data ? MakeUnique<FRichCurveEditorModelRaw>(Data->Curve, CurveOwner) : nullptr
```

<a id="sym-400937"></a>

## UE::NiagaraEditorWidgets::ResolveNiagaraCurveModel::__anon166c877c0102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Misc/CurveEditorIntegrationUtils.cpp, строка 33 · function

```
UE::NiagaraEditorWidgets::ResolveNiagaraCurveModel::__anon166c877c0102(const UNiagaraDataInterfaceCurveBase::FCurveData& Data)
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — [Metadata]
34 Возвращает Data.Name == Metadata->ChannelName
```

<a id="sym-400938"></a>

## UE::NiagaraEditorWidgets::ResolveNiagaraCurveModel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Misc/CurveEditorIntegrationUtils.h, строка 19 · prototype

```
TUniquePtr<FCurveModel> UE::NiagaraEditorWidgets::ResolveNiagaraCurveModel(const CurveEditor::FCurveModelLookUpArgs & InArgs)
```

[Разбор связанной реализации](symbols-0401.md#sym-400936)

Комментарий исходника

```
Tries to create a FCurveModel that was previously in the FCurveEditor but has since been removed.
This is needed for Curve Editor's command based undo system.

The user may make a change to curve X, then click on curve Y, and then undo; FCurveEditor::CurveData only contains the visible curves, so it will
ask us to temporarily recreate the curve for X, which we try to match based off of the metadata it had when it existed.
```

<a id="sym-400939"></a>

## IMPLEMENT_MODULE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 38 · prototype

```
IMPLEMENT_MODULE(FNiagaraEditorWidgetsModule,NiagaraEditorWidgets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-400940"></a>

## FNiagaraStackCurveEditorOptions::FNiagaraStackCurveEditorOptions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 40 · function

```
FNiagaraStackCurveEditorOptions::FNiagaraStackCurveEditorOptions()
```

AST · строки 40–49

```
41 Инициализирует — : ViewMinInput(0) , ViewMaxInput(1) , ViewMinOutput(0) , ViewMaxOutput(1) , bIsGradientVisible(true) , bNeedsInitializeView(true) , Height(180)
48 Пустое тело функции.
```

<a id="sym-400941"></a>

## FNiagaraStackCurveEditorOptions::GetNeedsInitializeView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 51 · function

```
bool FNiagaraStackCurveEditorOptions::GetNeedsInitializeView() const
```

AST · строки 51–54

```
53 Возвращает bNeedsInitializeView
```

<a id="sym-400942"></a>

## FNiagaraStackCurveEditorOptions::InitializeView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 56 · function

```
void FNiagaraStackCurveEditorOptions::InitializeView(float InViewMinInput,float InViewMaxInput,float InViewMinOutput,float InViewMaxOutput)
```

AST · строки 56–63

```
58 Записывает в ViewMinInput значение InViewMinInput
59 Записывает в ViewMaxInput значение InViewMaxInput
60 Записывает в ViewMinOutput значение InViewMinOutput
61 Записывает в ViewMaxOutput значение InViewMaxOutput
62 Записывает в bNeedsInitializeView значение false
```

<a id="sym-400943"></a>

## FNiagaraStackCurveEditorOptions::GetViewMinInput

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 65 · function

```
float FNiagaraStackCurveEditorOptions::GetViewMinInput() const
```

AST · строки 65–68

```
67 Возвращает ViewMinInput
```

<a id="sym-400944"></a>

## FNiagaraStackCurveEditorOptions::GetViewMaxInput

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 70 · function

```
float FNiagaraStackCurveEditorOptions::GetViewMaxInput() const
```

AST · строки 70–73

```
72 Возвращает ViewMaxInput
```

<a id="sym-400945"></a>

## FNiagaraStackCurveEditorOptions::SetInputViewRange

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 75 · function

```
void FNiagaraStackCurveEditorOptions::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

AST · строки 75–79

```
77 Записывает в ViewMinInput значение InViewMinInput
78 Записывает в ViewMaxInput значение InViewMaxInput
```

<a id="sym-400946"></a>

## FNiagaraStackCurveEditorOptions::GetViewMinOutput

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 81 · function

```
float FNiagaraStackCurveEditorOptions::GetViewMinOutput() const
```

AST · строки 81–84

```
83 Возвращает ViewMinOutput
```

<a id="sym-400947"></a>

## FNiagaraStackCurveEditorOptions::GetViewMaxOutput

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 86 · function

```
float FNiagaraStackCurveEditorOptions::GetViewMaxOutput() const
```

AST · строки 86–89

```
88 Возвращает ViewMaxOutput
```

<a id="sym-400948"></a>

## FNiagaraStackCurveEditorOptions::SetOutputViewRange

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 91 · function

```
void FNiagaraStackCurveEditorOptions::SetOutputViewRange(float InViewMinOutput,float InViewMaxOutput)
```

AST · строки 91–95

```
93 Записывает в ViewMinOutput значение InViewMinOutput
94 Записывает в ViewMaxOutput значение InViewMaxOutput
```

<a id="sym-400949"></a>

## FNiagaraStackCurveEditorOptions::GetTimelineLength

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 97 · function

```
float FNiagaraStackCurveEditorOptions::GetTimelineLength() const
```

AST · строки 97–100

```
99 Возвращает ViewMaxInput - ViewMinInput
```

<a id="sym-400950"></a>

## FNiagaraStackCurveEditorOptions::GetHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 102 · function

```
float FNiagaraStackCurveEditorOptions::GetHeight() const
```

AST · строки 102–105

```
104 Возвращает Height
```

<a id="sym-400951"></a>

## FNiagaraStackCurveEditorOptions::SetHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 107 · function

```
void FNiagaraStackCurveEditorOptions::SetHeight(float InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в Height значение InHeight
```

<a id="sym-400952"></a>

## FNiagaraStackCurveEditorOptions::GetIsGradientVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 112 · function

```
bool FNiagaraStackCurveEditorOptions::GetIsGradientVisible() const
```

AST · строки 112–115

```
114 Возвращает bIsGradientVisible
```

<a id="sym-400953"></a>

## FNiagaraStackCurveEditorOptions::SetIsGradientVisible

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 117 · function

```
void FNiagaraStackCurveEditorOptions::SetIsGradientVisible(bool bInIsGradientVisible)
```

Выполняет присваивание bIsGradientVisible из bInIsGradientVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в bIsGradientVisible значение bInIsGradientVisible
```

<a id="sym-400954"></a>

## FNiagaraEditorWidgetsModule::StartupModule

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 122 · function

```
void FNiagaraEditorWidgetsModule::StartupModule()
```

AST · строки 122–165

```
124 Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::LoadModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
125 Записывает в WidgetProvider значение MakeShared<FNiagaraEditorWidgetProvider>()
126 Вызывает NiagaraEditorModule.RegisterWidgetProvider(WidgetProvider.ToSharedRef())
128 Вызывает FNiagaraEditorWidgetsStyle::Register()
130 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
131 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterface", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceDetailsBase::MakeInstance))
132 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceCurve", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceCurveDetails::MakeInstance))
133 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceVector2DCurve", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceVector2DCurveDetails::MakeInstance))
134 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceVectorCurve", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceVectorCurveDetails::MakeInstance))
135 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceVector4Curve", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceVector4CurveDetails::MakeInstance))
136 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceColorCurve", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceColorCurveDetails::MakeInstance))
137 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceSkeletalMesh", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceSkeletalMeshDetails::MakeInstance))
138 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceStaticMesh", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceStaticMeshDetails::MakeInstance))
139 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceSocketReader", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceSocketReaderDetails::MakeInstance))
140 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceGrid2DCollection", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceGrid2DCollectionDetails::MakeInstance))
141 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceGrid3DCollection", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceGrid3DCollectionDetails::MakeInstance))
142 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceMeshRendererInfo", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceMeshRendererInfoDetails::MakeInstance))
143 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceSpriteRendererInfo", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceSpriteRendererInfoDetails::MakeInstance))
144 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraLightRendererProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraLightRendererDetails::MakeInstance))
145 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraMeshRendererProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraMeshRendererDetails::MakeInstance))
146 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraRibbonRendererProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraRibbonRendererDetails::MakeInstance))
147 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraSpriteRendererProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraSpriteRendererDetails::MakeInstance))
148 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDecalRendererProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDecalRendererDetails::MakeInstance))
150 Вызывает PropertyModule.RegisterCustomClassLayout("NiagaraDataInterfaceDataChannelRead", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataInterfaceDataChannelReadDetails::MakeInstance))
151 Вызывает PropertyModule.RegisterCustomClassLayout("K2Node_WriteDataChannel", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataChannelBPNodeDetails::MakeInstance))
152 Вызывает PropertyModule.RegisterCustomClassLayout("K2Node_ReadDataChannel", FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataChannelBPNodeDetails::MakeInstance))
154 Вызывает PropertyModule.RegisterCustomClassLayout( UNiagaraDataChannel_Islands::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraDataChannelIslandsDetails::MakeInstance))
158 Записывает в ReinitializeStyleCommand значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("fx.NiagaraEditorWidgets.ReinitializeStyle"), TEXT("Reinitializes the style for the niagara editor widgets module.  Used in conjuction with live coding for UI tweaks.  May crash the editor if style objects are in use."), FConsoleCommandDelegate::CreateRaw(this, &FNiagaraEditorWidgetsModule::ReinitializeStyle))
163 Вызывает FGraphEditorCommands::Register()
164 Вызывает FNiagaraEditorCommands::Register()
```

<a id="sym-400955"></a>

## FNiagaraEditorWidgetsModule::ShutdownModule

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 167 · function

```
void FNiagaraEditorWidgetsModule::ShutdownModule()
```

AST · строки 167–194

```
169 Объявляет — FNiagaraEditorModule* NiagaraEditorModule = FModuleManager::GetModulePtr<FNiagaraEditorModule>("NiagaraEditor");
170 Если (NiagaraEditorModule != nullptr)
172   Вызывает NiagaraEditorModule->UnregisterWidgetProvider(WidgetProvider.ToSharedRef())
175 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
176 Если (PropertyModule != nullptr)
178   Вызывает PropertyModule->UnregisterCustomClassLayout("NiagaraDataInterface")
179   Вызывает PropertyModule->UnregisterCustomClassLayout("NiagaraDataInterfaceCurve")
180   Вызывает PropertyModule->UnregisterCustomClassLayout("NiagaraDataInterfaceVector2DCurve")
181   Вызывает PropertyModule->UnregisterCustomClassLayout("NiagaraDataInterfaceVectorCurve")
182   Вызывает PropertyModule->UnregisterCustomClassLayout("NiagaraDataInterfaceVector4Curve")
183   Вызывает PropertyModule->UnregisterCustomClassLayout("NiagaraDataInterfaceColorCurve")
184   Вызывает PropertyModule->UnregisterCustomClassLayout("NiagaraDataInterfaceSkeletalMesh")
185   Вызывает PropertyModule->UnregisterCustomClassLayout("NiagaraDataInterfaceStaticMesh")
188 Если (ReinitializeStyleCommand != nullptr)
190   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ReinitializeStyleCommand)
193 Вызывает FNiagaraEditorWidgetsStyle::Shutdown()
```

<a id="sym-400956"></a>

## FNiagaraEditorWidgetsModule::Get

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 196 · function

```
FNiagaraEditorWidgetsModule & FNiagaraEditorWidgetsModule::Get()
```

Границы Ctags · строки 196–199

```
198 Возвращает FModuleManager::GetModuleChecked<FNiagaraEditorWidgetsModule>("NiagaraEditorWidgets")
```

<a id="sym-400957"></a>

## FNiagaraEditorWidgetsModule::ReinitializeStyle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 201 · function

```
void FNiagaraEditorWidgetsModule::ReinitializeStyle()
```

Передаёт управление FNiagaraEditorWidgetsStyle::ReinitializeStyle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает FNiagaraEditorWidgetsStyle::ReinitializeStyle()
```

<a id="sym-400958"></a>

## FNiagaraEditorWidgetsModule::GetOrCreateStackCurveEditorOptionsForObject

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 206 · function

```
TSharedRef<FNiagaraStackCurveEditorOptions> FNiagaraEditorWidgetsModule::GetOrCreateStackCurveEditorOptionsForObject(UObject * Object,float DefaultHeight)
```

AST · строки 206–215

```
208 Объявляет — TSharedRef<FNiagaraStackCurveEditorOptions>* StackCurveEditorOptions = ObjectToStackCurveEditorOptionsMap.Find(FObjectKey(Object));
209 Если (StackCurveEditorOptions == nullptr)
211   Записывает в StackCurveEditorOptions значение &ObjectToStackCurveEditorOptionsMap.Add(FObjectKey(Object), MakeShared<FNiagaraStackCurveEditorOptions>())
212   Вызывает (*StackCurveEditorOptions)->SetHeight(DefaultHeight)
214 Возвращает *StackCurveEditorOptions
```

<a id="sym-400959"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateStackView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 217 · function

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateStackView(UNiagaraStackViewModel & StackViewModel) const
```

Возвращает результат SNew с аргументами SNiagaraStack, &StackViewModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 217–220

```
219 Возвращает SNew(SNiagaraStack, &StackViewModel)
```

<a id="sym-400960"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateSystemOverview

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 222 · function

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateSystemOverview(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,const FAssetData & EditedAsset) const
```

Границы Ctags · строки 222–225

```
224 Возвращает SNew(SNiagaraOverviewGraph, SystemViewModel->GetOverviewGraphViewModel().ToSharedRef(), EditedAsset)
```

<a id="sym-400961"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateStackIssueIcon

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 227 · function

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateStackIssueIcon(UNiagaraStackViewModel & StackViewModel,UNiagaraStackEntry & StackEntry) const
```

Возвращает результат SNew с аргументами SNiagaraStackIssueIcon, &StackViewModel, &StackEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 227–230

```
229 Возвращает SNew(SNiagaraStackIssueIcon, &StackViewModel, &StackEntry)
```

<a id="sym-400962"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateScriptScratchPadManager

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 232 · function

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateScriptScratchPadManager(UNiagaraScratchPadViewModel & ScriptScratchPadViewModel) const
```

Возвращает результат SNew с аргументами SNiagaraScratchPadScriptManager, &ScriptScratchPadViewModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 232–235

```
234 Возвращает SNew(SNiagaraScratchPadScriptManager, &ScriptScratchPadViewModel)
```

<a id="sym-400963"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveOverview

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 237 · function

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveOverview(TSharedRef<FNiagaraSystemViewModel> SystemViewModel) const
```

Возвращает результат SNew с аргументами SNiagaraCurveOverview, SystemViewModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 237–240

```
239 Возвращает SNew(SNiagaraCurveOverview, SystemViewModel)
```

<a id="sym-400964"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveKeySelector

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 242 · function

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveKeySelector(TSharedPtr<FCurveEditor> InCurveEditor,const TArray<FCurveEditorTreeItemID> & InCurveTreeItemIds,TSharedPtr<SCurveEditorTree> InCurveEditorTree) const
```

Возвращает результат SNew с аргументами SNiagaraCurveKeySelector, InCurveEditor, InCurveTreeItemIds, InCurveEditorTree. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 242–245

```
244 Возвращает SNew(SNiagaraCurveKeySelector, InCurveEditor, InCurveTreeItemIds, InCurveEditorTree)
```

<a id="sym-400965"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveThumbnail

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 247 · function

```
TSharedRef<SWidget> FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::CreateCurveThumbnail(const FRichCurve & Curve) const
```

Возвращает результат SNew с аргументами SNiagaraCurveThumbnail, Curve. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 247–250

```
249 Возвращает SNew(SNiagaraCurveThumbnail, Curve)
```

<a id="sym-400966"></a>

## FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::GetColorForExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsModule.cpp, строка 252 · function

```
FLinearColor FNiagaraEditorWidgetsModule::FNiagaraEditorWidgetProvider::GetColorForExecutionCategory(FName ExecutionCategory) const
```

Границы Ctags · строки 252–255

```
254 Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor(FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForExecutionCategory(ExecutionCategory))
```

<a id="sym-400967"></a>

## FNiagaraEditorWidgetsStyle::Register

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 27 · function

```
void FNiagaraEditorWidgetsStyle::Register()
```

AST · строки 27–30

```
29 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-400968"></a>

## FNiagaraEditorWidgetsStyle::Unregister

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 32 · function

```
void FNiagaraEditorWidgetsStyle::Unregister()
```

AST · строки 32–35

```
34 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-400969"></a>

## FNiagaraEditorWidgetsStyle::Shutdown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 37 · function

```
void FNiagaraEditorWidgetsStyle::Shutdown()
```

AST · строки 37–41

```
39 Вызывает Unregister()
40 Вызывает NiagaraEditorWidgetsStyle.Reset()
```

<a id="sym-400970"></a>

## FNiagaraEditorWidgetsStyle::ReloadTextures

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 43 · function

```
void FNiagaraEditorWidgetsStyle::ReloadTextures()
```

AST · строки 43–46

```
45 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-400971"></a>

## FNiagaraEditorWidgetsStyle::Get

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 48 · function

```
const FNiagaraEditorWidgetsStyle & FNiagaraEditorWidgetsStyle::Get()
```

Границы Ctags · строки 48–56

```
50 Если (!NiagaraEditorWidgetsStyle.IsValid())
52   Записывает в NiagaraEditorWidgetsStyle значение MakeShareable(new FNiagaraEditorWidgetsStyle())
55 Возвращает *NiagaraEditorWidgetsStyle
```

<a id="sym-400972"></a>

## FNiagaraEditorWidgetsStyle::ReinitializeStyle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 58 · function

```
void FNiagaraEditorWidgetsStyle::ReinitializeStyle()
```

AST · строки 58–63

```
60 Вызывает Unregister()
61 Вызывает NiagaraEditorWidgetsStyle.Reset()
62 Вызывает Register()
```

<a id="sym-400973"></a>

## FNiagaraEditorWidgetsStyle::FNiagaraEditorWidgetsStyle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 65 · function

```
FNiagaraEditorWidgetsStyle::FNiagaraEditorWidgetsStyle()
```

AST · строки 65–80

```
65 Инициализирует — : FSlateStyleSet("NiagaraEditorWidgetsStyle")
67 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("FX/Niagara/Content/Slate"))
68 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
70 Вызывает InitColors()
71 Вызывает InitTextStyles()
72 Вызывает InitRowStyles()
73 Вызывает InitButtonStyles()
74 Вызывает InitInlineDynamicInputBrushes()
75 Вызывает InitSystemOverviewMisc()
76 Вызывает InitIcons()
77 Вызывает InitSizes()
78 Вызывает InitStackDropTarget()
79 Вызывает InitMisc()
```

<a id="sym-400974"></a>

## FNiagaraEditorWidgetsStyle::InitColors

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 82 · function

```
void FNiagaraEditorWidgetsStyle::InitColors()
```

AST · строки 82–127

```
84 Вызывает Set("NiagaraEditor.Stack.UnknownColor", FLinearColor(1, 0, 1))
86 Вызывает Set("NiagaraEditor.Stack.ForegroundColor", FLinearColor(FColor(220, 220, 220)))
87 Вызывает Set("NiagaraEditor.Stack.GroupForegroundColor", FLinearColor(FColor(220, 220, 220)))
88 Вызывает Set("NiagaraEditor.Stack.FlatButtonColor", FLinearColor(FColor(205, 205, 205)))
89 Вызывает Set("NiagaraEditor.Stack.DividerColor", FLinearColor(FColor(92, 92, 92)))
91 Вызывает Set("NiagaraEditor.Stack.Stats.EvalTypeColor", FLinearColor(FColor(168, 168, 168)))
92 Вызывает Set("NiagaraEditor.Stack.Stats.RuntimePlaceholderColor", FLinearColor(FColor(86, 86, 86)))
93 Вызывает Set("NiagaraEditor.Stack.Stats.RuntimeUsageColorDefault", FLinearColor(FColor(200, 60, 60)))
94 Вызывает Set("NiagaraEditor.Stack.Stats.RuntimeUsageColorParticleUpdate", FLinearColor(FColor(246, 3, 142)))
95 Вызывает Set("NiagaraEditor.Stack.Stats.RuntimeUsageColorParticleSpawn", FLinearColor(FColor(255, 181, 0)))
96 Вызывает Set("NiagaraEditor.Stack.Stats.RuntimeUsageColorSystem", FLinearColor(FColor(20, 161, 255)))
97 Вызывает Set("NiagaraEditor.Stack.Stats.RuntimeUsageColorEmitter", FLinearColor(FColor(241, 99, 6)))
98 Вызывает Set("NiagaraEditor.Stack.Stats.LowCostColor", FLinearColor(FColor(143, 185, 130)))
99 Вызывает Set("NiagaraEditor.Stack.Stats.MediumCostColor", FLinearColor(FColor(220, 210, 86)))
100 Вызывает Set("NiagaraEditor.Stack.Stats.HighCostColor", FLinearColor(FColor(205, 114, 69)))
101 Вызывает Set("NiagaraEditor.Stack.Stats.MaxCostColor", FLinearColor(FColor(200, 60, 60)))
103 Вызывает Set("NiagaraEditor.Stack.AccentColor.System", FLinearColor(FColor(67, 105, 124)))
104 Вызывает Set("NiagaraEditor.Stack.AccentColor.Emitter", FLinearColor(FColor(126, 87, 67)))
105 Вызывает Set("NiagaraEditor.Stack.AccentColor.Particle", FLinearColor(FColor(87, 107, 61)))
106 Вызывает Set("NiagaraEditor.Stack.AccentColor.Render", FLinearColor(FColor(134, 80, 80)))
107 Вызывает Set("NiagaraEditor.Stack.AccentColor.None", FLinearColor::Transparent)
109 Вызывает Set("NiagaraEditor.Stack.IconColor.System", FLinearColor(FColor(1, 202, 252)))
110 Вызывает Set("NiagaraEditor.Stack.IconColor.Emitter", FLinearColor(FColor(241, 99, 6)))
111 Вызывает Set("NiagaraEditor.Stack.IconColor.StatelessEmitter", FLinearColor(FColor(255, 41, 2)))
112 Вызывает Set("NiagaraEditor.Stack.IconColor.Particle", FLinearColor(FColor(131, 218, 9)))
113 Вызывает Set("NiagaraEditor.Stack.IconColor.Render", FLinearColor(FColor(230, 102, 102)))
114 Вызывает Set("NiagaraEditor.Stack.IconColor.VersionUpgrade", FLinearColor(FColor(255, 181, 0)))
116 Вызывает Set("NiagaraEditor.Stack.InputValueIconColor.Linked", FLinearColor(FColor::Purple))
117 Вызывает Set("NiagaraEditor.Stack.InputValueIconColor.Data", FLinearColor(FColor::Yellow))
118 Вызывает Set("NiagaraEditor.Stack.InputValueIconColor.ObjectAsset", FLinearColor(FColor::Yellow))
119 Вызывает Set("NiagaraEditor.Stack.InputValueIconColor.Dynamic", FLinearColor(FColor::Cyan))
120 Вызывает Set("NiagaraEditor.Stack.InputValueIconColor.Expression", FLinearColor(FColor::Green))
121 Вызывает Set("NiagaraEditor.Stack.InputValueIconColor.Default", FLinearColor(FColor::White))
123 Вызывает Set("NiagaraEditor.Stack.SearchHighlightColor", FStyleColors::Highlight)
125 Вызывает InitSystemOverviewColors()
126 Вызывает InitScopeColors()
```

<a id="sym-400975"></a>

## FNiagaraEditorWidgetsStyle::InitTextStyles

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 129 · function

```
void FNiagaraEditorWidgetsStyle::InitTextStyles()
```

AST · строки 129–241

```
131 Объявляет — const FTextBlockStyle NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
132 Объявляет — const FEditableTextBoxStyle NormalEditableTextBox = FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
134 Объявляет — const FTextBlockStyle CategoryText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DetailsView.CategoryTextStyle");
135 Объявляет — FSlateFontInfo CategoryFont = FAppStyle::Get().GetFontStyle(TEXT("PropertyWindow.BoldFont"));
136 Объявляет — FTextBlockStyle StackGroupText = FTextBlockStyle(CategoryText) .SetFont(CategoryFont);
139 Вызывает InitStackTextStyles()
142 Объявляет — FTextBlockStyle EffectTypeScalabilityPropertyTextStyle = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 8)) .SetColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 1.f));
146 Объявляет — FTextBlockStyle EffectTypeScalabilityValueTextStyle = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 9)) .SetColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 1.f));
150 Вызывает Set("NiagaraEditor.Scalability.EffectType.Property", EffectTypeScalabilityPropertyTextStyle)
151 Вызывает Set("NiagaraEditor.Scalability.EffectType.Value", EffectTypeScalabilityPropertyTextStyle)
153 Объявляет — FTextBlockStyle NamePropertySelectionEntryTextBlockStyle = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 10)) .SetColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 1.f));
156 Вызывает Set("NiagaraEditor.NamePropertySelectionEntry", NamePropertySelectionEntryTextBlockStyle)
159 Объявляет — FSlateFontInfo CurveOverviewTopLevelFont = DEFAULT_FONT("Bold", 10);
160 Объявляет — FTextBlockStyle CurveOverviewTopLevelText = FTextBlockStyle(NormalText) .SetFont(CurveOverviewTopLevelFont);
162 Вызывает Set("NiagaraEditor.CurveOverview.TopLevelText", CurveOverviewTopLevelText)
164 Объявляет — FSlateFontInfo CurveOverviewScriptFont = DEFAULT_FONT("Bold", 10);
165 Объявляет — FTextBlockStyle CurveOverviewScriptText = FTextBlockStyle(NormalText) .SetFont(CurveOverviewScriptFont);
167 Вызывает Set("NiagaraEditor.CurveOverview.ScriptText", CurveOverviewScriptText)
169 Объявляет — FSlateFontInfo CurveOverviewModuleFont = DEFAULT_FONT("Bold", 10);
170 Объявляет — FTextBlockStyle CurveOverviewModuleText = FTextBlockStyle(NormalText) .SetFont(CurveOverviewModuleFont);
172 Вызывает Set("NiagaraEditor.CurveOverview.ModuleText", CurveOverviewModuleText)
174 Объявляет — FSlateFontInfo CurveOverviewInputFont = DEFAULT_FONT("Bold", 9);
175 Объявляет — FTextBlockStyle CurveOverviewInputText = FTextBlockStyle(NormalText) .SetFont(CurveOverviewInputFont);
177 Вызывает Set("NiagaraEditor.CurveOverview.InputText", CurveOverviewInputText)
179 Объявляет — FSlateFontInfo CurveOverviewDataInterfaceFont = DEFAULT_FONT("Bold", 10);
180 Объявляет — FTextBlockStyle CurveOverviewDataInterfaceText = FTextBlockStyle(NormalText) .SetFont(CurveOverviewDataInterfaceFont);
182 Вызывает Set("NiagaraEditor.CurveOverview.DataInterfaceText", CurveOverviewDataInterfaceText)
184 Объявляет — FSlateFontInfo CurveOverviewSecondaryFont = DEFAULT_FONT("Italic", 9);
185 Объявляет — FTextBlockStyle CurveOverviewSecondaryText = FTextBlockStyle(NormalText) .SetFont(CurveOverviewSecondaryFont);
187 Вызывает Set("NiagaraEditor.CurveOverview.SecondaryText", CurveOverviewSecondaryText)
189 Объявляет — FSlateFontInfo CurveOverviewCurveComponentFont = DEFAULT_FONT("Regular", 9);
190 Объявляет — FTextBlockStyle CurveOverviewCurveComponentText = FTextBlockStyle(NormalText) .SetFont(CurveOverviewCurveComponentFont);
192 Вызывает Set("NiagaraEditor.CurveOverview.CurveComponentText", CurveOverviewCurveComponentText)
194 Объявляет — FSlateFontInfo CurveOverviewDefaultFont = DEFAULT_FONT("Bold", 10);
195 Объявляет — FTextBlockStyle CurveOverviewDefaultText = FTextBlockStyle(NormalText) .SetFont(CurveOverviewDefaultFont);
197 Вызывает Set("NiagaraEditor.CurveOverview.DefaultText", CurveOverviewDefaultText)
199 Вызывает Set("NiagaraEditor.CurveDetails.TextButtonForeground", FLinearColor::White)
202 Объявляет — FSlateFontInfo ScratchPadEditorHeaderFont = DEFAULT_FONT("Bold", 11);
203 Объявляет — FTextBlockStyle ScratchPadEditorHeaderText = FTextBlockStyle(NormalText) .SetFont(ScratchPadEditorHeaderFont);
205 Вызывает Set("NiagaraEditor.ScratchPad.EditorHeaderText", ScratchPadEditorHeaderText)
207 Объявляет — FSlateFontInfo ScratchPadSubSectionHeaderFont = DEFAULT_FONT("Bold", 9);
208 Объявляет — FTextBlockStyle ScratchPadSubSectionHeaderText = FTextBlockStyle(NormalText) .SetFont(ScratchPadSubSectionHeaderFont);
210 Вызывает Set("NiagaraEditor.ScratchPad.SubSectionHeaderText", ScratchPadSubSectionHeaderText)
213 Объявляет — FSlateFontInfo SystemOverviewListHeaderFont = DEFAULT_FONT("Bold", 12);
214 Объявляет — FTextBlockStyle SystemOverviewListHeaderText = FTextBlockStyle(NormalText) .SetFont(SystemOverviewListHeaderFont);
216 Вызывает Set("NiagaraEditor.SystemOverview.ListHeaderText", SystemOverviewListHeaderText)
218 Объявляет — FSlateFontInfo SystemOverviewItemFont = DEFAULT_FONT("Regular", 9);
219 Объявляет — FTextBlockStyle SystemOverviewItemText = FTextBlockStyle(NormalText) .SetFont(SystemOverviewItemFont);
221 Вызывает Set("NiagaraEditor.SystemOverview.ItemText", SystemOverviewItemText)
223 Объявляет — FSlateFontInfo SystemOverviewZoomedOutNodeFont = DEFAULT_FONT("Regular", 45);
224 Объявляет — FTextBlockStyle SystemOverviewZoomedOutNodeText = FTextBlockStyle(NormalText) .SetFont(SystemOverviewZoomedOutNodeFont);
226 Вызывает Set("NiagaraEditor.SystemOverview.ZoomedOutNodeFont", SystemOverviewZoomedOutNodeText)
228 Объявляет — FSlateFontInfo SystemOverviewAlternateItemFont = DEFAULT_FONT("Italic", 9);
229 Объявляет — FTextBlockStyle SystemOverviewAlternateItemText = FTextBlockStyle(NormalText) .SetFont(SystemOverviewAlternateItemFont);
232 Объявляет — FSlateFontInfo SystemOverviewInlineParametersFont = DEFAULT_FONT("Regular", 7);
233 Объявляет — FTextBlockStyle SystemOverviewInlineParametersText = FTextBlockStyle(NormalText) .SetFont(SystemOverviewInlineParametersFont);
236 Вызывает Set("NiagaraEditor.SystemOverview.ItemText", SystemOverviewItemText)
238 Вызывает Set("NiagaraEditor.SystemOverview.AlternateItemText", SystemOverviewAlternateItemText)
240 Вызывает Set("NiagaraEditor.SystemOverview.InlineParameterText", SystemOverviewInlineParametersText)
```

<a id="sym-400976"></a>

## FNiagaraEditorWidgetsStyle::InitRowStyles

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 243 · function

```
void FNiagaraEditorWidgetsStyle::InitRowStyles()
```

AST · строки 243–312

```
245 Объявляет — const FTableRowStyle& NormalTableRowStyle = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row");
247 Объявляет — FLinearColor HoverAdd = FLinearColor(0.03f, 0.03f, 0.03f, 0.0f);
248 Объявляет — FLinearColor PanelHoverColor = FStyleColors::Panel.GetSpecifiedColor() + HoverAdd;
249 Объявляет — FLinearColor RecessedHoverColor = FStyleColors::Recessed.GetSpecifiedColor() + HoverAdd;
250 Объявляет — FLinearColor HeaderHoverColor = FStyleColors::Header.GetSpecifiedColor() + HoverAdd;
252 Объявляет — FSlateBoxBrush ScratchPadCategoryBrush = BOX_BRUSH("Icons/CategoryRow", FMargin(2.0f / 8.0f), FLinearColor(FColor(48, 48, 48)));
253 Объявляет — FSlateBoxBrush ScratchPadHoveredCategoryBrush = BOX_BRUSH("Icons/CategoryRow", FMargin(2.0f / 8.0f), FLinearColor(FColor(38, 38, 38)));
254 Вызывает Set("NiagaraEditor.ScratchPad.CategoryRow", FTableRowStyle(NormalTableRowStyle) .SetEvenRowBackgroundBrush(ScratchPadCategoryBrush) .SetOddRowBackgroundBrush(ScratchPadCategoryBrush) .SetEvenRowBackgroundHoveredBrush(ScratchPadHoveredCategoryBrush) .SetOddRowBackgroundHoveredBrush(ScratchPadHoveredCategoryBrush))
260 Объявляет — FTableRowStyle BaseStackTableRowStyle = FTableRowStyle(NormalTableRowStyle) .SetSelectorFocusedBrush(FSlateNoResource()) .SetActiveBrush(FSlateColorBrush(FStyleColors::Select)) .SetActiveHoveredBrush(FSlateColorBrush(FStyleColors::Select)) .SetInactiveBrush(FSlateColorBrush(FStyleColors::SelectInactive)) .SetActiveHighlightedBrush(FSlateColorBrush(FStyleColors::PrimaryHover)) .SetTextColor(FStyleColors::Foreground);
268 Вызывает Set("NiagaraEditor.Stack.TableViewRow.ItemContent", FTableRowStyle(BaseStackTableRowStyle) .SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(PanelHoverColor)) .SetOddRowBackgroundHoveredBrush(FSlateColorBrush(PanelHoverColor)) .SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::Panel)) .SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Panel)))
274 Вызывает Set("NiagaraEditor.Stack.TableViewRow.ItemContentAdvanced", FTableRowStyle(BaseStackTableRowStyle) .SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(RecessedHoverColor)) .SetOddRowBackgroundHoveredBrush(FSlateColorBrush(RecessedHoverColor)) .SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::Recessed)) .SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Recessed)))
280 Вызывает Set("NiagaraEditor.Stack.TableViewRow.ItemHeader", FTableRowStyle(NormalTableRowStyle) .SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(HeaderHoverColor)) .SetOddRowBackgroundHoveredBrush(FSlateColorBrush(HeaderHoverColor)) .SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::Header)) .SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Header)))
286 Вызывает Set("NiagaraEditor.Stack.TableViewRow.ItemContentNote", FTableRowStyle(BaseStackTableRowStyle))
288 Вызывает Set("NiagaraEditor.Stack.TableViewRow.Spacer", FTableRowStyle(NormalTableRowStyle) .SetSelectorFocusedBrush(FSlateNoResource()) .SetActiveBrush(FSlateNoResource()) .SetActiveHoveredBrush(FSlateNoResource()) .SetInactiveBrush(FSlateNoResource()) .SetActiveHighlightedBrush(FSlateNoResource()) .SetEvenRowBackgroundBrush(FSlateNoResource()) .SetOddRowBackgroundBrush(FSlateNoResource()) .SetEvenRowBackgroundHoveredBrush(FSlateNoResource()) .SetOddRowBackgroundHoveredBrush(FSlateNoResource()))
299 Вызывает Set("NiagaraEditor.SystemOverview.TableViewRow.Item", FTableRowStyle(NormalTableRowStyle) .SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(PanelHoverColor)) .SetOddRowBackgroundHoveredBrush(FSlateColorBrush(PanelHoverColor)) .SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::Panel)) .SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Panel)))
305 Вызывает Set("NiagaraEditor.SystemOverview.TableViewRow.Group", FTableRowStyle(NormalTableRowStyle) .SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(HeaderHoverColor)) .SetOddRowBackgroundHoveredBrush(FSlateColorBrush(HeaderHoverColor)) .SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::Header)) .SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Header)))
311 Вызывает Set("Niagara.TableViewRowBorder", new BOX_BRUSH("Icons/Row", FMargin(3.0f / 8.0f), FStyleColors::Recessed))
```

<a id="sym-400977"></a>

## FNiagaraEditorWidgetsStyle::InitButtonStyles

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 314 · function

```
void FNiagaraEditorWidgetsStyle::InitButtonStyles()
```

AST · строки 314–439

```
316 Объявляет — FButtonStyle SimpleButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton");
317 Объявляет — float NormalDesaturate = .25f;
318 Объявляет — float DisabledDesaturate = .5;
320 Объявляет — FLinearColor SystemIconColor = GetColor("NiagaraEditor.Stack.IconColor.System");
321 Объявляет — FButtonStyle SystemAddItemButtonStyle = SimpleButtonStyle;
322 Вызывает SystemAddItemButtonStyle .SetNormalForeground(SystemIconColor.Desaturate(NormalDesaturate)) .SetHoveredForeground(SystemIconColor) .SetPressedForeground(SystemIconColor.Desaturate(NormalDesaturate)) .SetDisabledForeground(SystemIconColor.Desaturate(DisabledDesaturate))
328 Объявляет — FLinearColor EmitterIconColor = GetColor("NiagaraEditor.Stack.IconColor.Emitter");
329 Объявляет — FButtonStyle EmitterAddItemButtonStyle = SimpleButtonStyle;
330 Вызывает EmitterAddItemButtonStyle .SetNormalForeground(EmitterIconColor.Desaturate(NormalDesaturate)) .SetHoveredForeground(EmitterIconColor) .SetPressedForeground(EmitterIconColor.Desaturate(NormalDesaturate)) .SetDisabledForeground(EmitterIconColor.Desaturate(DisabledDesaturate))
336 Объявляет — FLinearColor ParticleIconColor = GetColor("NiagaraEditor.Stack.IconColor.Particle");
337 Объявляет — FButtonStyle ParticleAddItemButtonStyle = SimpleButtonStyle;
338 Вызывает ParticleAddItemButtonStyle .SetNormalForeground(ParticleIconColor.Desaturate(NormalDesaturate)) .SetHoveredForeground(ParticleIconColor) .SetPressedForeground(ParticleIconColor.Desaturate(NormalDesaturate)) .SetDisabledForeground(ParticleIconColor.Desaturate(DisabledDesaturate))
344 Объявляет — FLinearColor RenderIconColor = GetColor("NiagaraEditor.Stack.IconColor.Render");
345 Объявляет — FButtonStyle RenderAddItemButtonStyle = SimpleButtonStyle;
346 Вызывает RenderAddItemButtonStyle .SetNormalForeground(RenderIconColor.Desaturate(NormalDesaturate)) .SetHoveredForeground(RenderIconColor) .SetPressedForeground(RenderIconColor.Desaturate(NormalDesaturate)) .SetDisabledForeground(RenderIconColor.Desaturate(DisabledDesaturate))
352 Объявляет — FButtonStyle LabeledAddItemButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
353 Вызывает LabeledAddItemButtonStyle .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Panel, 4)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Hover, 4)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Recessed, 4)) .SetNormalPadding(FMargin(2.0f, 0.0f)) .SetPressedPadding(FMargin(2.0f, 0.0f))
360 Объявляет — FButtonStyle StackSimpleButtonStyle = SimpleButtonStyle;
361 Вызывает StackSimpleButtonStyle .SetNormalForeground(FStyleColors::Foreground) .SetHoveredForeground(FStyleColors::ForegroundHover) .SetPressedForeground(FStyleColors::Foreground) .SetDisabledForeground(FStyleColors::Foreground.GetSpecifiedColor().Desaturate(DisabledDesaturate))
367 Вызывает Set("NiagaraEditor.Stack.AddItemButton.System", SystemAddItemButtonStyle)
368 Вызывает Set("NiagaraEditor.Stack.AddItemButton.Emitter", EmitterAddItemButtonStyle)
369 Вызывает Set("NiagaraEditor.Stack.AddItemButton.Particle", ParticleAddItemButtonStyle)
370 Вызывает Set("NiagaraEditor.Stack.AddItemButton.Render", RenderAddItemButtonStyle)
371 Вызывает Set("NiagaraEditor.Stack.LabeledAddItemButton", LabeledAddItemButtonStyle)
372 Вызывает Set("NiagaraEditor.Stack.SimpleButton", StackSimpleButtonStyle)
374 Объявляет — FComboButtonStyle CompactComboButton = FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton");
375 Записывает в CompactComboButton.ButtonStyle значение FAppStyle::Get().GetWidgetStyle<FButtonStyle>("HoverHintOnly")
376 Записывает в CompactComboButton.DownArrowPadding значение FMargin(1.0f, 0.0f)
377 Вызывает Set("NiagaraEditor.Stack.CompactComboButton", CompactComboButton)
379 Объявляет — FComboButtonStyle CompactComboButtonWithBorder = FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton");
380 Записывает в CompactComboButtonWithBorder.DownArrowPadding значение FMargin(1.0f, 0.0f)
381 Записывает в CompactComboButtonWithBorder.ContentPadding значение FMargin(0.0f, 2.0f)
382 Записывает в CompactComboButtonWithBorder.ButtonStyle.NormalPadding значение FMargin(6, 1, 2, 2)
383 Записывает в CompactComboButtonWithBorder.ButtonStyle.PressedPadding значение FMargin(6, 2, 2, 1)
384 Вызывает Set("NiagaraEditor.Stack.CompactComboButtonWithBorder", CompactComboButtonWithBorder)
386 Объявляет — FButtonStyle InlineParameterButtonStyle = FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FStyleColors::AccentGray, 4.0f, FStyleColors::Input, 1.f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::White, 4.0f, FStyleColors::Input, 1.f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f, FStyleColors::Input, 1.f)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.0f, FStyleColors::Recessed, 1.f)) .SetNormalForeground(FStyleColors::ForegroundHover) .SetHoveredForeground(FStyleColors::ForegroundInverted) .SetPressedForeground(FStyleColors::ForegroundHover) .SetDisabledForeground(FStyleColors::Foreground) .SetNormalPadding(FMargin(2.f, 2.f, 2.f, 2.f)) .SetPressedPadding(FMargin(2.f, 1.0f, 2.f, 0.0f));
398 Объявляет — FButtonStyle InlineParameterButtonStyleEnum = FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FStyleColors::AccentGray, 4.0f, FStyleColors::Input, 1.f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::White, 4.0f, FStyleColors::Input, 1.f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f, FStyleColors::Input, 1.f)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.0f, FStyleColors::Recessed, 1.f)) .SetNormalForeground(FStyleColors::ForegroundHover) .SetHoveredForeground(FStyleColors::ForegroundHover) .SetPressedForeground(FStyleColors::ForegroundHover) .SetDisabledForeground(FStyleColors::Foreground) .SetNormalPadding(FMargin(2.f, 2.f, 2.f, 2.f)) .SetPressedPadding(FMargin(2.f, 1.0f, 2.f, 0.0f));
411 Объявляет — FButtonStyle InlineParameterButtonStyleNoTint = FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FStyleColors::White, 4.0f, FStyleColors::Input, 1.f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::White, 4.0f, FStyleColors::Input, 1.f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f, FStyleColors::Input, 1.f)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.0f, FStyleColors::Recessed, 1.f)) .SetNormalForeground(FStyleColors::ForegroundHover) .SetHoveredForeground(FStyleColors::ForegroundInverted) .SetPressedForeground(FStyleColors::ForegroundHover) .SetDisabledForeground(FStyleColors::Foreground) .SetNormalPadding(FMargin(2.f, 2.f, 2.f, 2.f)) .SetPressedPadding(FMargin(2.f, 1.0f, 2.f, 0.0f));
423 Объявляет — FButtonStyle InlineParameterButtonStyleIcon = FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.0f)) .SetDisabled(FSlateNoResource()) .SetNormalForeground(FStyleColors::Foreground) .SetHoveredForeground(FStyleColors::ForegroundHover) .SetPressedForeground(FStyleColors::ForegroundHover) .SetDisabledForeground(FStyleColors::Foreground) .SetNormalPadding(FMargin(1.f)) .SetPressedPadding(FMargin(1.f, 2.f, 1.f, 0.f));
435 Вызывает Set("NiagaraEditor.SystemOverview.InlineParameterButton", InlineParameterButtonStyle)
436 Вызывает Set("NiagaraEditor.SystemOverview.InlineParameterButton.Enum", InlineParameterButtonStyleEnum)
437 Вызывает Set("NiagaraEditor.SystemOverview.InlineParameterButton.NoTint", InlineParameterButtonStyleNoTint)
438 Вызывает Set("NiagaraEditor.SystemOverview.InlineParameterButton.Icon", InlineParameterButtonStyleIcon)
```

<a id="sym-400978"></a>

## FNiagaraEditorWidgetsStyle::InitInlineDynamicInputBrushes

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 441 · function

```
void FNiagaraEditorWidgetsStyle::InitInlineDynamicInputBrushes()
```

AST · строки 441–454

```
443 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Row.Top", new BOX_BRUSH("Icons/MultiPartBorderRowTop", FMargin(1.0f / 4.0f)))
444 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Row.Middle", new BOX_BRUSH("Icons/MultiPartBorderRowMiddle", FMargin(1.0f / 4.0f)))
445 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Row.Bottom", new BOX_BRUSH("Icons/MultiPartBorderRowBottom", FMargin(1.0f / 4.0f)))
446 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Column.Left", new BOX_BRUSH("Icons/MultiPartBorderColumnLeft", FMargin(1.0f / 4.0f)))
447 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Column.Middle", new BOX_BRUSH("Icons/MultiPartBorderColumnMiddle", FMargin(1.0f / 4.0f)))
448 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Column.Right", new BOX_BRUSH("Icons/MultiPartBorderColumnRight", FMargin(1.0f / 4.0f)))
449 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Corner.BottomLeft", new BOX_BRUSH("Icons/MultiPartBorderCornerBottomLeft", FMargin(1.0f / 4.0f)))
450 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Corner.BottomRight", new BOX_BRUSH("Icons/MultiPartBorderCornerBottomRight", FMargin(1.0f / 4.0f)))
451 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Edge.Bottom", new BOX_BRUSH("Icons/MultiPartBorderEdgeBottom", FMargin(1.0f / 4.0f)))
452 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Single", new BOX_BRUSH("Icons/MultiPartBorderSingle", FMargin(1.0f / 4.0f)))
453 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInput.GraphNode.Pointer", new IMAGE_BRUSH("Icons/MultiPartBorderPointer", Icon16x16))
```

<a id="sym-400979"></a>

## FNiagaraEditorWidgetsStyle::InitSystemOverviewColors

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 456 · function

```
void FNiagaraEditorWidgetsStyle::InitSystemOverviewColors()
```

AST · строки 456–463

```
458 Вызывает Set("NiagaraEditor.SystemOverview.Item.BackgroundColor", FLinearColor(FColor(62, 62, 62)))
459 Вызывает Set("NiagaraEditor.SystemOverview.Group.BackgroundColor", FLinearColor::Transparent)
460 Вызывает Set("NiagaraEditor.SystemOverview.CheckBoxColor", FLinearColor(FColor(160, 160, 160)))
461 Вызывает Set("NiagaraEditor.SystemOverview.NodeBackgroundColor", FLinearColor(FColor(48, 48, 48)))
462 Вызывает Set("NiagaraEditor.SystemOverview.AffectedAssetsWarningColor", FLinearColor(FColor(255, 184, 0)))
```

<a id="sym-400980"></a>

## FNiagaraEditorWidgetsStyle::InitScopeColors

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 465 · function

```
void FNiagaraEditorWidgetsStyle::InitScopeColors()
```

AST · строки 465–475

```
467 Вызывает Set("NiagaraEditor.Scope.Engine", FLinearColor(FColor(230, 102, 102)))
468 Вызывает Set("NiagaraEditor.Scope.Owner", FLinearColor(FColor(210, 112, 112)))
469 Вызывает Set("NiagaraEditor.Scope.User", FLinearColor(FColor(114, 226, 254)))
470 Вызывает Set("NiagaraEditor.Scope.System", FLinearColor(FColor(1, 202, 252)))
471 Вызывает Set("NiagaraEditor.Scope.Emitter", FLinearColor(FColor(241, 99, 6)))
472 Вызывает Set("NiagaraEditor.Scope.Particles", FLinearColor(FColor(131, 218, 9)))
473 Вызывает Set("NiagaraEditor.Scope.ScriptPersistent", FLinearColor(FColor(255, 247, 77)))
474 Вызывает Set("NiagaraEditor.Scope.ScriptTransient", FLinearColor(FColor(255, 247, 77)))
```

<a id="sym-400981"></a>

## FNiagaraEditorWidgetsStyle::InitStackTextStyles

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 477 · function

```
void FNiagaraEditorWidgetsStyle::InitStackTextStyles()
```

AST · строки 477–567

```
479 Объявляет — const FTextBlockStyle NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
480 Объявляет — const FEditableTextBoxStyle NormalEditableTextBox = FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
482 Объявляет — const FTextBlockStyle CategoryText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DetailsView.CategoryTextStyle");
483 Объявляет — FSlateFontInfo CategoryFont = FAppStyle::Get().GetFontStyle(TEXT("PropertyWindow.BoldFont"));
484 Объявляет — FTextBlockStyle StackGroupText = FTextBlockStyle(CategoryText) .SetFont(CategoryFont);
487 Вызывает Set("NiagaraEditor.Stack.GroupText", StackGroupText)
489 Объявляет — FEditableTextBoxStyle StackEditableGroupText = FEditableTextBoxStyle(NormalEditableTextBox) .SetFont(CategoryFont);
492 Объявляет — FInlineEditableTextBlockStyle StackInlineEditableGroupText = FInlineEditableTextBlockStyle() .SetEditableTextBoxStyle(StackEditableGroupText) .SetTextStyle(StackGroupText);
496 Вызывает Set("NiagaraEditor.Stack.EditableGroupText", StackInlineEditableGroupText)
498 Объявляет — FSlateFontInfo NormalFont = FAppStyle::Get().GetFontStyle(TEXT("PropertyWindow.NormalFont"));
499 Объявляет — FTextBlockStyle StackItemText = FTextBlockStyle(CategoryText) .SetFont(CategoryFont);
502 Вызывает Set("NiagaraEditor.Stack.ItemText", StackItemText)
504 Объявляет — FSlateFontInfo StackItemHeaderValueLabelFont = FAppStyle::Get().GetFontStyle(TEXT("PropertyWindow.NormalFont"));
505 Объявляет — FTextBlockStyle StackItemHeaderValueLabelText = FTextBlockStyle(NormalText) .SetFont(StackItemHeaderValueLabelFont);
507 Вызывает Set("NiagaraEditor.Stack.ItemHeaderValueLabelText", StackItemHeaderValueLabelText)
509 Объявляет — FSlateFontInfo StackItemHeaderValueFont = FAppStyle::Get().GetFontStyle(TEXT("PropertyWindow.NormalFont"));
510 Объявляет — FTextBlockStyle StackItemHeaderValueText = FTextBlockStyle(NormalText) .SetFont(StackItemHeaderValueFont) .SetColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 1.f));
513 Вызывает Set("NiagaraEditor.Stack.ItemHeaderValueText", StackItemHeaderValueText)
515 Объявляет — FTextBlockStyle OverviewStackItemText = FTextBlockStyle(CategoryText) .SetFont(NormalFont);
517 Вызывает Set("NiagaraEditor.OverviewStack.ItemText", OverviewStackItemText)
519 Объявляет — FEditableTextBoxStyle StackEditableItemText = FEditableTextBoxStyle(NormalEditableTextBox) .SetFont(NormalFont);
522 Объявляет — FInlineEditableTextBlockStyle StackInlineEditableItemText = FInlineEditableTextBlockStyle() .SetEditableTextBoxStyle(StackEditableItemText) .SetTextStyle(StackItemText);
525 Вызывает Set("NiagaraEditor.Stack.EditableItemText", StackInlineEditableItemText)
527 Объявляет — FTextBlockStyle StackDefaultText = FTextBlockStyle(NormalText) .SetFont(NormalFont);
529 Вызывает Set("NiagaraEditor.Stack.DefaultText", StackDefaultText)
531 Объявляет — FSlateFontInfo StackSubduedItemFont = DEFAULT_FONT("Regular", 9);
532 Объявляет — FTextBlockStyle StackSubduedItemText = FTextBlockStyle(NormalText) .SetFont(StackSubduedItemFont);
534 Вызывает Set("NiagaraEditor.Stack.SubduedItemText", StackSubduedItemText)
536 Объявляет — FTextBlockStyle StackCategoryText = FTextBlockStyle(NormalText);
537 Вызывает Set("NiagaraEditor.Stack.CategoryText", StackCategoryText)
538 Вызывает Set("NiagaraEditor.SystemOverview.GroupHeaderText", StackCategoryText)
540 Объявляет — FSlateFontInfo ParameterFont = DEFAULT_FONT("Regular", 8);
541 Объявляет — FTextBlockStyle ParameterText = FTextBlockStyle(NormalText) .SetFont(ParameterFont);
543 Вызывает Set("NiagaraEditor.Stack.ParameterText", ParameterText)
545 Объявляет — FSlateFontInfo TextContentFont = DEFAULT_FONT("Regular", 9);
546 Объявляет — FTextBlockStyle TextContentText = FTextBlockStyle(NormalText) .SetFont(TextContentFont);
548 Вызывает Set("NiagaraEditor.Stack.TextContentText", TextContentText)
550 Объявляет — FSlateFontInfo PerfWidgetDetailFont = DEFAULT_FONT("Regular", 7);
551 Вызывает Set("NiagaraEditor.Stack.Stats.DetailFont", PerfWidgetDetailFont)
552 Объявляет — FSlateFontInfo PerfWidgetGroupFont = DEFAULT_FONT("Regular", 8);
553 Вызывает Set("NiagaraEditor.Stack.Stats.GroupFont", PerfWidgetGroupFont)
554 Объявляет — FSlateFontInfo PerfWidgetEvalTypeFont = DEFAULT_FONT("Regular", 7);
555 Вызывает Set("NiagaraEditor.Stack.Stats.EvalTypeFont", PerfWidgetEvalTypeFont)
558 Объявляет — FSlateFontInfo StackInlineDynamicInputFormatFont = DEFAULT_FONT("Bold", 12);
559 Объявляет — FTextBlockStyle StackInlineDynamicInputFormatText = FTextBlockStyle(NormalText) .SetFont(StackInlineDynamicInputFormatFont);
561 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInputFormatText", StackInlineDynamicInputFormatText)
563 Объявляет — FSlateFontInfo StackInlineDynamicInputFunctionFont = DEFAULT_FONT("Bold", 10);
564 Объявляет — FTextBlockStyle StackInlineDynamicInputFunctionText = FTextBlockStyle(NormalText) .SetFont(StackInlineDynamicInputFunctionFont);
566 Вызывает Set("NiagaraEditor.Stack.InlineDynamicInputFunctionText", StackInlineDynamicInputFunctionText)
```

<a id="sym-400982"></a>

## FNiagaraEditorWidgetsStyle::InitSystemOverviewMisc

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 569 · function

```
void FNiagaraEditorWidgetsStyle::InitSystemOverviewMisc()
```

AST · строки 569–573

```
571 Вызывает Set("NiagaraEditor.SystemOverview.CheckBoxBorder", new CORE_BOX_BRUSH("Common/GroupBorderLight", FMargin(4.0f / 16.0f)))
572 Вызывает Set("NiagaraEditor.SystemOverview.NodeBackgroundBorder", new BOX_BRUSH("Icons/SystemOverviewNodeBackground", FMargin(1.0f / 4.0f)))
```

<a id="sym-400983"></a>

## FNiagaraEditorWidgetsStyle::InitIcons

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 575 · function

```
void FNiagaraEditorWidgetsStyle::InitIcons()
```

AST · строки 575–613

```
577 Вызывает Set("NiagaraEditor.Scalability.EffectType.bAllowCullingForLocalPlayers", new IMAGE_BRUSH_SVG("Icons/Scalability/CullDistance_20", Icon20x20))
578 Вызывает Set("NiagaraEditor.Scalability.EffectType.UpdateFrequency", new IMAGE_BRUSH_SVG("Icons/Scalability/Update", Icon20x20))
579 Вызывает Set("NiagaraEditor.Scalability.EffectType.CullReaction", new IMAGE_BRUSH_SVG("Icons/Scalability/CullReaction_20", Icon20x20))
580 Вызывает Set("NiagaraEditor.Scalability.EffectType.SignificanceHandler", new IMAGE_BRUSH_SVG("Icons/Scalability/SignificanceHandler_20", Icon20x20))
582 Вызывает Set("NiagaraEditor.CurveDetails.Import.Small", new CORE_IMAGE_BRUSH("Icons/GeneralTools/Import_40x", Icon20x20))
583 Вызывает Set("NiagaraEditor.CurveDetails.ShowInOverview.Small", new CORE_IMAGE_BRUSH("Common/GoToSource", Icon12x12, FLinearColor(.9f, .9f, .9f, 1.0f)))
585 Вызывает Set("Niagara.CompactStackIssue.Error", new IMAGE_BRUSH("Icons/StackIssueError", Icon8x8))
586 Вызывает Set("Niagara.CompactStackIssue.Warning", new IMAGE_BRUSH("Icons/StackIssueWarning", Icon8x8))
587 Вызывает Set("Niagara.CompactStackIssue.Info", new IMAGE_BRUSH("Icons/StackIssueInfo", Icon8x8))
588 Вызывает Set("Niagara.CompactStackIssue.Message", new IMAGE_BRUSH("Icons/StackIssueMessage", Icon8x8))
590 Вызывает Set("NiagaraEditor.Stack.ReadIcon", new IMAGE_BRUSH("Icons/Read_Icon", Icon16x16))
591 Вызывает Set("NiagaraEditor.Stack.ReadWriteIcon", new IMAGE_BRUSH("Icons/Read_Write_Icon", Icon16x16))
592 Вызывает Set("NiagaraEditor.Stack.WriteIcon", new IMAGE_BRUSH_SVG("Icons/Write_Icon", Icon16x16))
593 Вызывает Set("NiagaraEditor.Stack.GoToSourceIcon", new CORE_IMAGE_BRUSH("Common/GoToSource", Icon30x30, FLinearColor::White))
595 Вызывает Set("NiagaraEditor.Stack.ParametersIcon", new IMAGE_BRUSH("Icons/SystemParams", Icon12x12, FLinearColor::White))
596 Вызывает Set("NiagaraEditor.Stack.ParametersIconHighlighted", new IMAGE_BRUSH("Icons/SystemParams", Icon16x16, FLinearColor::White))
597 Вызывает Set("NiagaraEditor.Stack.SpawnIcon", new IMAGE_BRUSH("Icons/Spawn", Icon12x12, FLinearColor::White))
598 Вызывает Set("NiagaraEditor.Stack.SpawnIconHighlighted", new IMAGE_BRUSH("Icons/Spawn", Icon16x16, FLinearColor::White))
599 Вызывает Set("NiagaraEditor.Stack.UpdateIcon", new IMAGE_BRUSH("Icons/Update", Icon12x12, FLinearColor::White))
600 Вызывает Set("NiagaraEditor.Stack.UpdateIconHighlighted", new IMAGE_BRUSH("Icons/Update", Icon16x16, FLinearColor::White))
601 Вызывает Set("NiagaraEditor.Stack.EventIcon", new IMAGE_BRUSH("Icons/Event", Icon12x12, FLinearColor::White))
602 Вызывает Set("NiagaraEditor.Stack.EventIconHighlighted", new IMAGE_BRUSH("Icons/Event", Icon16x16, FLinearColor::White))
603 Вызывает Set("NiagaraEditor.Stack.SimulationStageIcon", new IMAGE_BRUSH("Icons/SimulationStage", Icon12x12, FLinearColor::White))
604 Вызывает Set("NiagaraEditor.Stack.SimulationStageIconHighlighted", new IMAGE_BRUSH("Icons/SimulationStage", Icon16x16, FLinearColor::White))
605 Вызывает Set("NiagaraEditor.Stack.RenderIcon", new IMAGE_BRUSH("Icons/Render", Icon12x12, FLinearColor::White))
606 Вызывает Set("NiagaraEditor.Stack.RenderIconHighlighted", new IMAGE_BRUSH("Icons/Render", Icon16x16, FLinearColor::White))
608 Вызывает Set("NiagaraEditor.Stack.StaticInputValue", new IMAGE_BRUSH("Icons/StaticBoolStack", Icon16x16, FLinearColor::White))
610 Вызывает Set("NiagaraEditor.Stack.ModuleHighlight", new IMAGE_BRUSH("Icons/ModuleHighlight", Icon6x6, FLinearColor::White))
611 Вызывает Set("NiagaraEditor.Stack.ModuleHighlightMore", new IMAGE_BRUSH("Icons/ModuleHighlightMore", Icon6x6, FLinearColor::White))
612 Вызывает Set("NiagaraEditor.Stack.ModuleHighlightLarge", new IMAGE_BRUSH("Icons/ModuleHighlightLarge", Icon8x8, FLinearColor::White))
```

<a id="sym-400984"></a>

## FNiagaraEditorWidgetsStyle::InitSizes

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 615 · function

```
void FNiagaraEditorWidgetsStyle::InitSizes()
```

AST · строки 615–621

```
618 Вызывает Set("NiagaraEditor.Stack.IconSize", FVector2D(18.0f, 18.0f))
619 Вызывает Set("NiagaraEditor.Stack.IconHighlightedSize", 16.0f)
```

<a id="sym-400985"></a>

## FNiagaraEditorWidgetsStyle::InitStackDropTarget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 623 · function

```
void FNiagaraEditorWidgetsStyle::InitStackDropTarget()
```

AST · строки 623–629

```
625 Вызывает Set("NiagaraEditor.Stack.DropTarget.BackgroundColor", FLinearColor(1.0f, 1.0f, 1.0f, 0.25f))
626 Вызывает Set("NiagaraEditor.Stack.DropTarget.BackgroundColorHover", FLinearColor(1.0f, 1.0f, 1.0f, 0.1f))
627 Вызывает Set("NiagaraEditor.Stack.DropTarget.BorderVertical", new IMAGE_BRUSH("Icons/StackDropTargetBorder_Vertical", FVector2D(2, 8), FLinearColor::White, ESlateBrushTileType::Vertical))
628 Вызывает Set("NiagaraEditor.Stack.DropTarget.BorderHorizontal", new IMAGE_BRUSH("Icons/StackDropTargetBorder_Horizontal", FVector2D(8, 2), FLinearColor::White, ESlateBrushTileType::Horizontal))
```

<a id="sym-400986"></a>

## FNiagaraEditorWidgetsStyle::InitMisc

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.cpp, строка 631 · function

```
void FNiagaraEditorWidgetsStyle::InitMisc()
```

AST · строки 631–643

```
633 Вызывает Set("NiagaraEditor.Stack.ItemHeaderFooter.BackgroundBrush", new FSlateColorBrush(FLinearColor(FColor(20, 20, 20))))
635 Вызывает Set("NiagaraEditor.Stack.Splitter", FSplitterStyle() .SetHandleNormalBrush(CORE_IMAGE_BRUSH("Common/SplitterHandleHighlight", Icon8x8, FLinearColor(.1f, .1f, .1f, 1.0f))) .SetHandleHighlightBrush(CORE_IMAGE_BRUSH("Common/SplitterHandleHighlight", Icon8x8, FLinearColor::White)) )
640 Вызывает Set("NiagaraEditor.Stack.SearchResult", new BOX_BRUSH("Icons/SearchResultBorder", FMargin(1.f/8.f)))
642 Вызывает Set("NiagaraEditor.Stack.ItemHeaderValue.BackgroundBrush", new FSlateRoundedBoxBrush(FStyleColors::Panel, 6))
```

<a id="sym-400987"></a>

## FNiagaraEditorWidgetsStyle::Register

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 12 · prototype

```
void FNiagaraEditorWidgetsStyle::Register()
```

[Разбор связанной реализации](symbols-0401.md#sym-400967)

<a id="sym-400988"></a>

## FNiagaraEditorWidgetsStyle::Unregister

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 13 · prototype

```
void FNiagaraEditorWidgetsStyle::Unregister()
```

[Разбор связанной реализации](symbols-0401.md#sym-400968)

<a id="sym-400989"></a>

## FNiagaraEditorWidgetsStyle::Shutdown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 14 · prototype

```
void FNiagaraEditorWidgetsStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0401.md#sym-400969)

<a id="sym-400990"></a>

## FNiagaraEditorWidgetsStyle::ReloadTextures

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 17 · prototype

```
void FNiagaraEditorWidgetsStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0401.md#sym-400970)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-400991"></a>

## FNiagaraEditorWidgetsStyle::Get

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 20 · prototype

```
const FNiagaraEditorWidgetsStyle & FNiagaraEditorWidgetsStyle::Get()
```

[Разбор связанной реализации](symbols-0401.md#sym-400971)

Комментарий исходника

```
@return The Slate style set for niagara editor widgets
```

<a id="sym-400992"></a>

## FNiagaraEditorWidgetsStyle::ReinitializeStyle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 22 · prototype

```
void FNiagaraEditorWidgetsStyle::ReinitializeStyle()
```

[Разбор связанной реализации](symbols-0401.md#sym-400972)

<a id="sym-400993"></a>

## FNiagaraEditorWidgetsStyle::FNiagaraEditorWidgetsStyle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 24 · prototype

```
FNiagaraEditorWidgetsStyle::FNiagaraEditorWidgetsStyle()
```

[Разбор связанной реализации](symbols-0401.md#sym-400973)

<a id="sym-400994"></a>

## FNiagaraEditorWidgetsStyle::InitColors

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 25 · prototype

```
void FNiagaraEditorWidgetsStyle::InitColors()
```

[Разбор связанной реализации](symbols-0401.md#sym-400974)

<a id="sym-400995"></a>

## FNiagaraEditorWidgetsStyle::InitTextStyles

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 26 · prototype

```
void FNiagaraEditorWidgetsStyle::InitTextStyles()
```

[Разбор связанной реализации](symbols-0401.md#sym-400975)

<a id="sym-400996"></a>

## FNiagaraEditorWidgetsStyle::InitRowStyles

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 27 · prototype

```
void FNiagaraEditorWidgetsStyle::InitRowStyles()
```

[Разбор связанной реализации](symbols-0401.md#sym-400976)

<a id="sym-400997"></a>

## FNiagaraEditorWidgetsStyle::InitButtonStyles

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 28 · prototype

```
void FNiagaraEditorWidgetsStyle::InitButtonStyles()
```

[Разбор связанной реализации](symbols-0401.md#sym-400977)

<a id="sym-400998"></a>

## FNiagaraEditorWidgetsStyle::InitInlineDynamicInputBrushes

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 29 · prototype

```
void FNiagaraEditorWidgetsStyle::InitInlineDynamicInputBrushes()
```

[Разбор связанной реализации](symbols-0401.md#sym-400978)

<a id="sym-400999"></a>

## FNiagaraEditorWidgetsStyle::InitSystemOverviewMisc

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 30 · prototype

```
void FNiagaraEditorWidgetsStyle::InitSystemOverviewMisc()
```

[Разбор связанной реализации](symbols-0401.md#sym-400982)

<a id="sym-401000"></a>

## FNiagaraEditorWidgetsStyle::InitIcons

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 31 · prototype

```
void FNiagaraEditorWidgetsStyle::InitIcons()
```

[Разбор связанной реализации](symbols-0401.md#sym-400983)

