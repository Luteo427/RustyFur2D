# Записи 1084001–1085000

[По модулям](README.md) · [Предыдущий том](symbols-1084.md) · [Следующий том](symbols-1086.md)

<a id="sym-1084001"></a>

## FDetailArrayBuilder::OnGenerateArrayElementWidget

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 559 · function

```
void FDetailArrayBuilder::OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget InOnGenerateArrayElementWidget)
```

Выполняет присваивание OnGenerateArrayElementWidgetDelegate из InOnGenerateArrayElementWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 559–562

```
561 Записывает в OnGenerateArrayElementWidgetDelegate значение InOnGenerateArrayElementWidget
```

<a id="sym-1084002"></a>

## FDetailArrayBuilder::RequiresTick

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 564 · function

```
bool FDetailArrayBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 564–564

```
564 Возвращает false
```

<a id="sym-1084003"></a>

## FDetailArrayBuilder::Tick

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 566 · function

```
void FDetailArrayBuilder::Tick(float DeltaTime)
```

AST · строки 566–566

```
566 Пустое тело функции.
```

<a id="sym-1084004"></a>

## FDetailArrayBuilder::GetName

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 568 · function

```
FName FDetailArrayBuilder::GetName() const
```

AST · строки 568–571

```
570 Возвращает BaseProperty->GetProperty()->GetFName()
```

<a id="sym-1084005"></a>

## FDetailArrayBuilder::InitiallyCollapsed

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 573 · function

```
bool FDetailArrayBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 573–573

```
573 Возвращает false
```

<a id="sym-1084006"></a>

## FDetailArrayBuilder::GenerateHeaderRowContent

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 575 · function

```
void FDetailArrayBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 575–618

```
577 Если (bGenerateHeader)
579   Объявляет — TSharedPtr<SHorizontalBox> ContentHorizontalBox;
580   Вызывает SAssignNew(ContentHorizontalBox, SHorizontalBox)
581   Если (bDisplayElementNum)
583     Операция — ContentHorizontalBox->AddSlot() [ BaseProperty->CreatePropertyValueWidget() ]
589   Объявляет — FUIAction CopyAction;
590   Объявляет — FUIAction PasteAction;
591   Вызывает BaseProperty->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
593   Вызывает NodeRow .FilterString(!DisplayName.IsEmpty() ? DisplayName : BaseProperty->GetPropertyDisplayName()) .NameContent() [ BaseProperty->CreatePropertyNameWidget(DisplayName, FText::GetEmpty()) ] .ValueContent() [ ContentHorizontalBox.ToSharedRef() ] .CopyAction(CopyAction) .PasteAction(PasteAction)
606   Если (bDisplayResetToDefault)
608     Объявляет — TSharedPtr<SResetToDefaultMenu> ResetToDefaultMenu;
609     Операция — ContentHorizontalBox->AddSlot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f)) [ SAssignNew(ResetToDefaultMenu, SResetToDefaultMenu) ]
615     Вызывает ResetToDefaultMenu->AddProperty(BaseProperty)
```

<a id="sym-1084007"></a>

## FDetailArrayBuilder::GenerateChildContent

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 620 · function

```
void FDetailArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 620–631

```
622 Объявляет — uint32 NumChildren = 0;
623 Вызывает ArrayProperty->GetNumElements( NumChildren )
625 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
627   Объявляет — TSharedRef<IPropertyHandle> ElementHandle = ArrayProperty->GetElement( ChildIndex );
629   Вызывает OnGenerateArrayElementWidgetDelegate.Execute( ElementHandle, ChildIndex, ChildrenBuilder )
```

<a id="sym-1084008"></a>

## FDetailArrayBuilder::RefreshChildren

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 633 · function

```
void FDetailArrayBuilder::RefreshChildren()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 633–636

```
635 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1084009"></a>

## FDetailArrayBuilder::GetPropertyHandle

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 638 · function

```
TSharedPtr<IPropertyHandle> FDetailArrayBuilder::GetPropertyHandle() const
```

AST · строки 638–641

```
640 Возвращает BaseProperty
```

<a id="sym-1084010"></a>

## FDetailArrayBuilder::SetOnRebuildChildren

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 645 · function

```
void FDetailArrayBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRebuildChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 645–645

```
645 Записывает в OnRebuildChildren значение InOnRebuildChildren
```

<a id="sym-1084011"></a>

## FDetailArrayBuilder::OnNumChildrenChanged

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 647 · function

```
void FDetailArrayBuilder::OnNumChildrenChanged()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 647–650

```
649 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1084012"></a>

## FDetailArrayBuilder::GetShouldGenerateHeader

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 652 · function

```
bool FDetailArrayBuilder::GetShouldGenerateHeader() const
```

AST · строки 652–652

```
652 Возвращает bGenerateHeader
```

<a id="sym-1084013"></a>

## FDetailArrayBuilder::GetShouldDisplayResetToDefault

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 653 · function

```
bool FDetailArrayBuilder::GetShouldDisplayResetToDefault() const
```

AST · строки 653–653

```
653 Возвращает bDisplayResetToDefault
```

<a id="sym-1084014"></a>

## FDetailArrayBuilder::GetShouldDisplayElementNum

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 654 · function

```
bool FDetailArrayBuilder::GetShouldDisplayElementNum() const
```

AST · строки 654–654

```
654 Возвращает bDisplayElementNum
```

<a id="sym-1084015"></a>

## SMaterialSlotWidget::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 674 · function

```
SMaterialSlotWidget::SLATE_BEGIN_ARGS(SMaterialSlotWidget)
```

AST · строки 674–676

```
675 Инициализирует — : _DeleteMaterialSlotVisibility(EVisibility::Visible)
676 Пустое тело функции.
```

<a id="sym-1084016"></a>

## SMaterialSlotWidget::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 677 · prototype

```
SMaterialSlotWidget::SLATE_ATTRIBUTE(FText,MaterialName)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1084017"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 696 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGetSections,class ISectionListBuilder &)
```

Явное объявление · строки 696–696

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetSections,class ISectionListBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1084018"></a>

## DECLARE_DELEGATE_FourParams

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 701 · prototype

```
DECLARE_DELEGATE_FourParams(FOnSectionChanged,int32,int32,int32,FName)
```

Явное объявление · строки 701–701

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSectionChanged,int32,int32,int32,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1084019"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 703 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SWidget>,FOnGenerateWidgetsForSection,int32,int32)
```

Явное объявление · строки 703–703

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateWidgetsForSection,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1084020"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 705 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnResetSectionToDefaultClicked,int32,int32)
```

Явное объявление · строки 705–705

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnResetSectionToDefaultClicked,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1084021"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 707 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnGenerateLODComboBox,int32)
```

Явное объявление · строки 707–707

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateLODComboBox,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1084022"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 709 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnCanCopySectionList)
```

Явное объявление · строки 709–709

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanCopySectionList). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1084023"></a>

## DECLARE_DELEGATE

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 710 · prototype

```
DECLARE_DELEGATE(FOnCopySectionList)
```

Явное объявление · строки 710–710

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCopySectionList). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1084024"></a>

## DECLARE_DELEGATE

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 711 · prototype

```
DECLARE_DELEGATE(FOnPasteSectionList)
```

Явное объявление · строки 711–711

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPasteSectionList). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1084025"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 713 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCanCopySectionItem,int32,int32)
```

Явное объявление · строки 713–713

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanCopySectionItem,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1084026"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 714 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnCopySectionItem,int32,int32)
```

Явное объявление · строки 714–714

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCopySectionItem,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1084027"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 715 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnPasteSectionItem,int32,int32)
```

Явное объявление · строки 715–715

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPasteSectionItem,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1084028"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 716 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnEnableSectionItem,int32,int32,bool)
```

Явное объявление · строки 716–716

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEnableSectionItem,int32,int32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1084029"></a>

## FSectionListDelegates::FSectionListDelegates

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 720 · function

```
FSectionListDelegates::FSectionListDelegates()
```

AST · строки 720–726

```
721 Инициализирует — : OnGetSections() , OnSectionChanged() , OnGenerateCustomNameWidgets() , OnGenerateCustomSectionWidgets() , OnResetSectionToDefaultClicked()
726 Пустое тело функции.
```

<a id="sym-1084030"></a>

## ISectionListBuilder::~ISectionListBuilder

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 762 · prototype

```
ISectionListBuilder::~ISectionListBuilder()
```

Явное объявление · строки 762–762

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084031"></a>

## ISectionListBuilder::AddSection

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 770 · prototype

```
void ISectionListBuilder::AddSection(int32 LodIndex,int32 SectionIndex,FName InMaterialSlotName,int32 InMaterialSlotIndex,FName InOriginalMaterialSlotName,const TMap<int32,FName> & InAvailableMaterialSlotName,const UMaterialInterface * Material,bool IsSectionUsingCloth,bool bIsChunkSection,int32 DefaultMaterialIndex)
```

Явное объявление · строки 770–770

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084032"></a>

## FSectionListItem::FSectionListItem

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 805 · function

```
FSectionListItem::FSectionListItem(int32 InLodIndex,int32 InSectionIndex,FName InMaterialSlotName,int32 InMaterialSlotIndex,FName InOriginalMaterialSlotName,const TMap<int32,FName> & InAvailableMaterialSlotName,const UMaterialInterface * InMaterial,bool InIsSectionUsingCloth,int32 InThumbnailSize,bool InIsChunkSection,int32 InDefaultMaterialIndex)
```

AST · строки 805–817

```
806 Инициализирует — : LodIndex(InLodIndex) , SectionIndex(InSectionIndex) , IsSectionUsingCloth(InIsSectionUsingCloth) , ThumbnailSize(InThumbnailSize) , Material(const_cast<UMaterialInterface*>(InMaterial)) , MaterialSlotName(InMaterialSlotName) , MaterialSlotIndex(InMaterialSlotIndex) , OriginalMaterialSlotName(InOriginalMaterialSlotName) , AvailableMaterialSlotName(InAvailableMaterialSlotName) , bIsChunkSection(InIsChunkSection) , DefaultMaterialIndex(InDefaultMaterialIndex)
817 Пустое тело функции.
```

<a id="sym-1084033"></a>

## FSectionListItem::operator ==

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 819 · function

```
bool FSectionListItem::operator ==(const FSectionListItem & Other) const
```

AST · строки 819–848

```
821 Объявляет — bool IsSectionItemEqual = LodIndex == Other.LodIndex && SectionIndex == Other.SectionIndex && MaterialSlotIndex == Other.MaterialSlotIndex && MaterialSlotName == Other.MaterialSlotName && Material == Other.Material && AvailableMaterialSlotName.Num() == Other.AvailableMaterialSlotName.Num() && IsSectionUsingCloth == Other.IsSectionUsingCloth && bIsChunkSection == Other.bIsChunkSection && DefaultMaterialIndex == Other.DefaultMaterialIndex;
830 Если (IsSectionItemEqual)
832   Перебор — for (auto Kvp : AvailableMaterialSlotName)
834     Если (!Other.AvailableMaterialSlotName.Contains(Kvp.Key))
836       Записывает в IsSectionItemEqual значение false
837       Выходит из ближайшего цикла или switch — break;
839     Объявляет — FName OtherName = *(Other.AvailableMaterialSlotName.Find(Kvp.Key));
840     Если (Kvp.Value != OtherName)
842       Записывает в IsSectionItemEqual значение false
843       Выходит из ближайшего цикла или switch — break;
847 Возвращает IsSectionItemEqual
```

<a id="sym-1084034"></a>

## FSectionListItem::operator !=

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 850 · function

```
bool FSectionListItem::operator !=(const FSectionListItem & Other) const
```

AST · строки 850–853

```
852 Возвращает !(*this == Other)
```

<a id="sym-1084035"></a>

## FSectionList::FSectionList

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 860 · prototype

```
FSectionList::FSectionList(IDetailLayoutBuilder & InDetailLayoutBuilder,FSectionListDelegates & SectionListDelegates,bool bInInitiallyCollapsed,int32 InThumbnailSize,int32 InSectionsLodIndex,FName InSectionListName)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079667)

<a id="sym-1084036"></a>

## FSectionList::IsDisplayingSections

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 865 · function

```
bool FSectionList::IsDisplayingSections() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 865–865

```
865 Возвращает true
```

<a id="sym-1084037"></a>

## FSectionList::OnDisplaySectionsForLod

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 870 · prototype

```
void FSectionList::OnDisplaySectionsForLod(int32 LodIndex)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079668)

Комментарий исходника

```
Called when a user expands all materials in a slot
```

<a id="sym-1084038"></a>

## FSectionList::OnHideSectionsForLod

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 875 · prototype

```
void FSectionList::OnHideSectionsForLod(int32 LodIndex)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079669)

Комментарий исходника

```
Called when a user hides all materials in a slot
```

<a id="sym-1084039"></a>

## FSectionList::SetOnRebuildChildren

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 878 · function

```
void FSectionList::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRebuildChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 878–878

```
878 Записывает в OnRebuildChildren значение InOnRebuildChildren
```

<a id="sym-1084040"></a>

## FSectionList::RequiresTick

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 879 · function

```
bool FSectionList::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 879–879

```
879 Возвращает true
```

<a id="sym-1084041"></a>

## FSectionList::Tick

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 880 · prototype

```
void FSectionList::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079670)

<a id="sym-1084042"></a>

## FSectionList::GenerateHeaderRowContent

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 881 · prototype

```
void FSectionList::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079671)

<a id="sym-1084043"></a>

## FSectionList::GenerateChildContent

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 882 · prototype

```
void FSectionList::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079672)

<a id="sym-1084044"></a>

## FSectionList::GetName

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 883 · function

```
FName FSectionList::GetName() const
```

AST · строки 883–883

```
883 Возвращает SectionListName
```

<a id="sym-1084045"></a>

## FSectionList::InitiallyCollapsed

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 884 · function

```
bool FSectionList::InitiallyCollapsed() const
```

AST · строки 884–887

```
886 Возвращает bInitiallyCollapsed
```

<a id="sym-1084046"></a>

## FSectionList::AddSectionItem

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 897 · prototype

```
void FSectionList::AddSectionItem(class FDetailWidgetRow & Row,int32 LodIndex,const struct FSectionListItem & Item,bool bDisplayLink)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079680)

Комментарий исходника

```
Adds a new Section item to the list

@param Row			The row to add the item to
@param LodIndex		The Lod of the section
@param Item			The Section item to add
@param bDisplayLink	If a link to the Section should be displayed instead of the actual item (for multiple Sections)
```

<a id="sym-1084047"></a>

## FSectionList::OnCanCopySectionList

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 900 · prototype

```
bool FSectionList::OnCanCopySectionList() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079673)

<a id="sym-1084048"></a>

## FSectionList::OnCopySectionList

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 901 · prototype

```
void FSectionList::OnCopySectionList()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079674)

<a id="sym-1084049"></a>

## FSectionList::OnPasteSectionList

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 902 · prototype

```
void FSectionList::OnPasteSectionList()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079675)

<a id="sym-1084050"></a>

## FSectionList::OnCanCopySectionItem

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 904 · prototype

```
bool FSectionList::OnCanCopySectionItem(int32 LODIndex,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079676)

<a id="sym-1084051"></a>

## FSectionList::OnCopySectionItem

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 905 · prototype

```
void FSectionList::OnCopySectionItem(int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079677)

<a id="sym-1084052"></a>

## FSectionList::OnPasteSectionItem

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 906 · prototype

```
void FSectionList::OnPasteSectionItem(int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079678)

<a id="sym-1084053"></a>

## FSectionList::OnEnableSectionItem

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 907 · prototype

```
void FSectionList::OnEnableSectionItem(int32 LodIndex,int32 SectionIndex,bool bEnable)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079679)

<a id="sym-1084054"></a>

## PropertyEditorPolicy::IArchetypePolicy::GetArchetypeForObject

Source/Editor/PropertyEditor/Public/PropertyEditorArchetypePolicy.h, строка 12 · prototype

```
UObject * PropertyEditorPolicy::IArchetypePolicy::GetArchetypeForObject(const UObject * Object) const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084055"></a>

## PropertyEditorPolicy::GetArchetype

Source/Editor/PropertyEditor/Public/PropertyEditorArchetypePolicy.h, строка 15 · prototype

```
UObject * PropertyEditorPolicy::GetArchetype(const UObject * Object)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079682)

<a id="sym-1084056"></a>

## PropertyEditorPolicy::RegisterArchetypePolicy

Source/Editor/PropertyEditor/Public/PropertyEditorArchetypePolicy.h, строка 16 · prototype

```
void PropertyEditorPolicy::RegisterArchetypePolicy(IArchetypePolicy * Policy)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079683)

<a id="sym-1084057"></a>

## PropertyEditorPolicy::UnregisterArchetypePolicy

Source/Editor/PropertyEditor/Public/PropertyEditorArchetypePolicy.h, строка 17 · prototype

```
void PropertyEditorPolicy::UnregisterArchetypePolicy(IArchetypePolicy * Policy)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079684)

<a id="sym-1084058"></a>

## FPropertyEditorClipboard::ClipboardCopy

Source/Editor/PropertyEditor/Public/PropertyEditorClipboard.h, строка 23 · prototype

```
UE_API void FPropertyEditorClipboard::ClipboardCopy(const TCHAR * Str)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079689)

Комментарий исходника

```
Perform a copy.
```

<a id="sym-1084059"></a>

## FPropertyEditorClipboard::ClipboardCopy

Source/Editor/PropertyEditor/Public/PropertyEditorClipboard.h, строка 26 · prototype

```
UE_API void FPropertyEditorClipboard::ClipboardCopy(const TCHAR * Str,FName Tag)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079691)

Комментарий исходника

```
Perform a copy, optionally specifying the tag.
```

<a id="sym-1084060"></a>

## FPropertyEditorClipboard::ClipboardCopy

Source/Editor/PropertyEditor/Public/PropertyEditorClipboard.h, строка 29 · prototype

```
UE_API void FPropertyEditorClipboard::ClipboardCopy(TUniqueFunction<void (TMap<FName,FString> &)> && TagMappingFunc)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079692)

Комментарий исходника

```
Perform a copy, supplying a function that maps the result to multiple tags.
```

<a id="sym-1084061"></a>

## FPropertyEditorClipboard::ClipboardAppend

Source/Editor/PropertyEditor/Public/PropertyEditorClipboard.h, строка 32 · prototype

```
UE_API void FPropertyEditorClipboard::ClipboardAppend(TUniqueFunction<void (TMap<FName,FString> &)> && TagMappingFunc)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079693)

Комментарий исходника

```
Append the given values to the current clipboard entry. If none exists, it will create it.
```

<a id="sym-1084062"></a>

## FPropertyEditorClipboard::ClipboardPaste

Source/Editor/PropertyEditor/Public/PropertyEditorClipboard.h, строка 35 · prototype

```
UE_API bool FPropertyEditorClipboard::ClipboardPaste(FString & Dest)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079694)

Комментарий исходника

```
Gets the clipboard contents.
```

<a id="sym-1084063"></a>

## FPropertyEditorClipboard::ClipboardPaste

Source/Editor/PropertyEditor/Public/PropertyEditorClipboard.h, строка 41 · prototype

```
UE_API bool FPropertyEditorClipboard::ClipboardPaste(FString & Dest,FName Tag)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079695)

Комментарий исходника

```
Will return true if the tag is specified and exists. 
If the tag doesn't exist, Dest will be populated with the untagged clipboard contents.
```

<a id="sym-1084064"></a>

## FPropertyEditorClipboard::Get

Source/Editor/PropertyEditor/Public/PropertyEditorClipboard.h, строка 44 · prototype

```
UE_API TSharedRef<FPropertyEditorClipboard> FPropertyEditorClipboard::Get()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079688)

<a id="sym-1084065"></a>

## FPropertyEditorCommands::FPropertyEditorCommands

Source/Editor/PropertyEditor/Public/PropertyEditorCommands.h, строка 13 · prototype

```
FPropertyEditorCommands::FPropertyEditorCommands()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079701)

<a id="sym-1084066"></a>

## FPropertyEditorCommands::RegisterCommands

Source/Editor/PropertyEditor/Public/PropertyEditorCommands.h, строка 16 · prototype

```
void FPropertyEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079702)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-1084067"></a>

## UE::PropertyEditor::GetPropertyPath

Source/Editor/PropertyEditor/Public/PropertyEditorCopyPaste.h, строка 12 · prototype

```
FString UE::PropertyEditor::GetPropertyPath(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079703)

Комментарий исходника

```
Gets the property path from the provided PropertyHandle (if valid).
```

<a id="sym-1084068"></a>

## UE::PropertyEditor::TagMatchesProperty

Source/Editor/PropertyEditor/Public/PropertyEditorCopyPaste.h, строка 15 · prototype

```
bool UE::PropertyEditor::TagMatchesProperty(const FString & InTag,const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079705)

Комментарий исходника

```
Returns true if the Tag is empty, or the specified property matches it.
```

<a id="sym-1084069"></a>

## FPropertyAndParent::FPropertyAndParent

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 36 · prototype

```
FPropertyAndParent::FPropertyAndParent(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079708)

<a id="sym-1084070"></a>

## FPropertyAndParent::FPropertyAndParent

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 37 · prototype

```
FPropertyAndParent::FPropertyAndParent(const TSharedRef<FPropertyNode> & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079709)

<a id="sym-1084071"></a>

## FPropertyAndParent::Initialize

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 58 · prototype

```
void FPropertyAndParent::Initialize(const TSharedRef<FPropertyNode> & InPropertyNode)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079710)

<a id="sym-1084072"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 62 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FIsPropertyVisible,const FPropertyAndParent &)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsPropertyVisible,const FPropertyAndParent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1084073"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 65 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FIsPropertyReadOnly,const FPropertyAndParent &)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsPropertyReadOnly,const FPropertyAndParent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1084074"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 68 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FIsCustomRowVisible,FName,FName)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsCustomRowVisible,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1084075"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 71 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FIsCustomRowReadOnly,FName,FName)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsCustomRowReadOnly,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1084076"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 74 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<IDetailCustomization>,FOnGetDetailCustomizationInstance)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IDetailCustomization>,FOnGetDetailCustomizationInstance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1084077"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 77 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<IPropertyTypeCustomization>,FOnGetPropertyTypeCustomizationInstance)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IPropertyTypeCustomization>,FOnGetPropertyTypeCustomizationInstance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1084078"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 80 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnObjectArrayChanged,const FString &,const TArray<UObject * > &)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectArrayChanged,const FString &,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1084079"></a>

## DECLARE_DELEGATE

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 83 · prototype

```
DECLARE_DELEGATE(FOnDisplayedPropertiesChanged)
```

Явное объявление · строки 83–83

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDisplayedPropertiesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1084080"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 86 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPropertySelectionChanged,FProperty *)
```

Явное объявление · строки 86–86

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPropertySelectionChanged,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1084081"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 104 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FCanPropertyItemChangeRetType,FCanPropertyItemChange,EPropertyChangeType::Type,int32)
```

Явное объявление · строки 104–104

```
Объявляет одноадресный делегат. Аргументы объявления — (FCanPropertyItemChangeRetType,FCanPropertyItemChange,EPropertyChangeType::Type,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1084082"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 107 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FPropertyChangeBlocked,const FProperty *,FText)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FPropertyChangeBlocked,const FProperty *,FText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1084083"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 113 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FName,FPropertyHandleLayoutOverride,const IPropertyHandle & Handle)
```

Явное объявление · строки 113–113

```
Объявляет одноадресный делегат. Аргументы объявления — (FName,FPropertyHandleLayoutOverride,const IPropertyHandle & Handle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1084084"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 126 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnNotifyStartedChangingProperties,const FPropertyChangedEvent &)
```

Явное объявление · строки 126–126

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNotifyStartedChangingProperties,const FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1084085"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 171 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGenerateGlobalRowExtension,const FOnGenerateGlobalRowExtensionArgs &,TArray<FPropertyRowExtensionButton> &)
```

Явное объявление · строки 171–171

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGenerateGlobalRowExtension,const FOnGenerateGlobalRowExtensionArgs &,TArray<FPropertyRowExtensionButton> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1084086"></a>

## FPropertyTypeLayoutCallback::IsValid

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 190 · function

```
bool FPropertyTypeLayoutCallback::IsValid() const
```

Возвращает результат PropertyTypeLayoutDelegate.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает PropertyTypeLayoutDelegate.IsBound()
```

<a id="sym-1084087"></a>

## FPropertyTypeLayoutCallback::GetCustomizationInstance

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 192 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPropertyTypeLayoutCallback::GetCustomizationInstance() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079822)

<a id="sym-1084088"></a>

## FPropertyTypeLayoutCallbackList::Add

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 204 · prototype

```
void FPropertyTypeLayoutCallbackList::Add(const FPropertyTypeLayoutCallback & NewCallback)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079823)

<a id="sym-1084089"></a>

## FPropertyTypeLayoutCallbackList::Remove

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 206 · prototype

```
void FPropertyTypeLayoutCallbackList::Remove(const TSharedPtr<IPropertyTypeIdentifier> & InIdentifier)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079824)

<a id="sym-1084090"></a>

## FPropertyTypeLayoutCallbackList::Find

Source/Editor/PropertyEditor/Public/PropertyEditorDelegates.h, строка 208 · prototype

```
const FPropertyTypeLayoutCallback & FPropertyTypeLayoutCallbackList::Find(const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079826)

<a id="sym-1084091"></a>

## PropertyEditorPolicy::IEditConstPolicy::CanEditProperty

Source/Editor/PropertyEditor/Public/PropertyEditorEditConstPolicy.h, строка 15 · prototype

```
bool PropertyEditorPolicy::IEditConstPolicy::CanEditProperty(const FEditPropertyChain & PropertyChain,const UObject * Object) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084092"></a>

## PropertyEditorPolicy::IEditConstPolicy::CanEditProperty

Source/Editor/PropertyEditor/Public/PropertyEditorEditConstPolicy.h, строка 16 · prototype

```
bool PropertyEditorPolicy::IEditConstPolicy::CanEditProperty(const FProperty * Property,const UObject * Object) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084093"></a>

## PropertyEditorPolicy::IsPropertyEditConst

Source/Editor/PropertyEditor/Public/PropertyEditorEditConstPolicy.h, строка 19 · prototype

```
bool PropertyEditorPolicy::IsPropertyEditConst(const FEditPropertyChain & PropertyChain,UObject * Object)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079713)

<a id="sym-1084094"></a>

## PropertyEditorPolicy::IsPropertyEditConst

Source/Editor/PropertyEditor/Public/PropertyEditorEditConstPolicy.h, строка 20 · prototype

```
bool PropertyEditorPolicy::IsPropertyEditConst(const FProperty * Property,UObject * Object)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079714)

<a id="sym-1084095"></a>

## PropertyEditorPolicy::RegisterEditConstPolicy

Source/Editor/PropertyEditor/Public/PropertyEditorEditConstPolicy.h, строка 21 · prototype

```
void PropertyEditorPolicy::RegisterEditConstPolicy(IEditConstPolicy * Policy)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079711)

<a id="sym-1084096"></a>

## PropertyEditorPolicy::UnregisterEditConstPolicy

Source/Editor/PropertyEditor/Public/PropertyEditorEditConstPolicy.h, строка 22 · prototype

```
void PropertyEditorPolicy::UnregisterEditConstPolicy(IEditConstPolicy * Policy)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079712)

<a id="sym-1084097"></a>

## IPropertyTypeIdentifier::~IPropertyTypeIdentifier

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 86 · prototype

```
IPropertyTypeIdentifier::~IPropertyTypeIdentifier()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084098"></a>

## IPropertyTypeIdentifier::IsPropertyTypeCustomized

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 93 · prototype

```
bool IPropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & PropertyHandle) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084099"></a>

## FStructureDetailsViewArgs::FStructureDetailsViewArgs

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 104 · function

```
FStructureDetailsViewArgs::FStructureDetailsViewArgs()
```

AST · строки 104–110

```
105 Инициализирует — : bShowObjects(false) , bShowAssets(true) , bShowClasses(true) , bShowInterfaces(false)
109 Пустое тело функции.
```

<a id="sym-1084100"></a>

## FPropertySection::FPropertySection

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 138 · function

```
FPropertySection::FPropertySection(FName InName,FText InDisplayName,const int32 InOrder=0)
```

AST · строки 138–143

```
138 Инициализирует — : Name(InName), DisplayName(InDisplayName), Order(InOrder)
142 Пустое тело функции.
```

<a id="sym-1084101"></a>

## FPropertySection::FPropertySection

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 145 · prototype

```
FPropertySection::FPropertySection(const FPropertySection &)
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084102"></a>

## FPropertySection::~FPropertySection

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 146 · prototype

```
FPropertySection::~FPropertySection()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084103"></a>

## FPropertySection::AddCategory

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 149 · prototype

```
void FPropertySection::AddCategory(FName CategoryName)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079859)

Комментарий исходника

```
Add a category to this section.
```

<a id="sym-1084104"></a>

## FPropertySection::RemoveCategory

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 152 · prototype

```
void FPropertySection::RemoveCategory(FName CategoryName)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079860)

Комментарий исходника

```
Remove a category from this section.
```

<a id="sym-1084105"></a>

## FPropertySection::HasAddedCategory

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 155 · prototype

```
bool FPropertySection::HasAddedCategory(FName CategoryName) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079861)

Комментарий исходника

```
Does this section add the given category?
```

<a id="sym-1084106"></a>

## FPropertySection::HasRemovedCategory

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 158 · prototype

```
bool FPropertySection::HasRemovedCategory(FName CategoryName) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079862)

Комментарий исходника

```
Does this section remove the given category?
```

<a id="sym-1084107"></a>

## FPropertySection::GetName

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 161 · function

```
FName FPropertySection::GetName() const
```

AST · строки 161–161

```
161 Возвращает Name
```

<a id="sym-1084108"></a>

## FPropertySection::GetDisplayName

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 164 · function

```
FText FPropertySection::GetDisplayName() const
```

AST · строки 164–164

```
164 Возвращает DisplayName
```

<a id="sym-1084109"></a>

## FPropertySection::GetOrder

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 167 · function

```
int32 FPropertySection::GetOrder() const
```

AST · строки 167–167

```
167 Возвращает Order
```

<a id="sym-1084110"></a>

## FClassSectionMapping::FClassSectionMapping

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 194 · prototype

```
FClassSectionMapping::FClassSectionMapping(FName ClassName)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079863)

<a id="sym-1084111"></a>

## FClassSectionMapping::FClassSectionMapping

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 195 · prototype

```
FClassSectionMapping::FClassSectionMapping(const FClassSectionMapping &)
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084112"></a>

## FClassSectionMapping::FindSection

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 200 · prototype

```
TSharedPtr<FPropertySection> FClassSectionMapping::FindSection(FName SectionName) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079864)

Комментарий исходника

```
Find or add a section of the given name.
```

<a id="sym-1084113"></a>

## FClassSectionMapping::FindOrAddSection

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 207 · prototype

```
TSharedRef<FPropertySection> FClassSectionMapping::FindOrAddSection(FName SectionName,FText DisplayName,const int32 Order=0)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079865)

Комментарий исходника

```
Find or add a section of the given name.
Optionally, you can specify an order for the section to be displayed in. Lower values are displayed first.
Note that the default "All" section will always be displayed last.
```

<a id="sym-1084114"></a>

## FClassSectionMapping::RemoveSection

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 212 · prototype

```
void FClassSectionMapping::RemoveSection(FName SectionName)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079866)

Комментарий исходника

```
Remove a section of the given name.
```

<a id="sym-1084115"></a>

## FClassSectionMapping::GetSectionsForCategory

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 220 · prototype

```
bool FClassSectionMapping::GetSectionsForCategory(FName CategoryName,TArray<TSharedPtr<FPropertySection>> & OutSections) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079867)

Комментарий исходника

```
Get the sections that the given category belongs to and append them to OutSections. 
@param CategoryName	The category name to search for.
@param OutSections	The array to append any found sections. The array will not be cleared.
@return				true if any sections were found, false otherwise.
```

<a id="sym-1084116"></a>

## FPropertyEditorModule::StartupModule

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 245 · prototype

```
void FPropertyEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079828)

Комментарий исходника

```
Called right after the module has been loaded
```

<a id="sym-1084117"></a>

## FPropertyEditorModule::ShutdownModule

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 250 · prototype

```
void FPropertyEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079829)

Комментарий исходника

```
Called by the module manager right before this module is unloaded
```

<a id="sym-1084118"></a>

## FPropertyEditorModule::UpdatePropertyViews

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 257 · prototype

```
void FPropertyEditorModule::UpdatePropertyViews(const TArray<UObject * > & NewObjectList)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079877)

Комментарий исходника

```
Refreshes property windows with a new list of objects to view

@param NewObjectList	The list of objects each property window should view
```

<a id="sym-1084119"></a>

## FPropertyEditorModule::ReplaceViewedObjects

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 264 · prototype

```
void FPropertyEditorModule::ReplaceViewedObjects(const TMap<UObject *,UObject * > & OldToNewObjectMap)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079878)

Комментарий исходника

```
Replaces objects being viewed by open property views with new objects

@param OldToNewObjectMap	A mapping between object to replace and its replacement
```

<a id="sym-1084120"></a>

## FPropertyEditorModule::RemoveDeletedObjects

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 271 · prototype

```
void FPropertyEditorModule::RemoveDeletedObjects(TArray<UObject * > & DeletedObjects)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079879)

Комментарий исходника

```
Removes deleted objects from property views that are observing them

@param DeletedObjects	The objects to delete
```

<a id="sym-1084121"></a>

## FPropertyEditorModule::HasUnlockedDetailViews

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 276 · prototype

```
bool FPropertyEditorModule::HasUnlockedDetailViews() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079876)

Комментарий исходника

```
Returns true if there is an unlocked detail view
```

<a id="sym-1084122"></a>

## FPropertyEditorModule::RegisterCustomClassLayout

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 284 · prototype

```
void FPropertyEditorModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate,FRegisterCustomClassLayoutParams Params=FRegisterCustomClassLayoutParams ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079853)

Комментарий исходника

```
Registers a custom detail layout delegate for a specific class

@param ClassName	The name of the class that the custom detail layout is for
@param DetailLayoutDelegate	The delegate to call when querying for custom detail layouts for the classes properties
```

<a id="sym-1084123"></a>

## FPropertyEditorModule::UnregisterCustomClassLayout

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 291 · prototype

```
void FPropertyEditorModule::UnregisterCustomClassLayout(FName ClassName)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079854)

Комментарий исходника

```
Unregisters a custom detail layout delegate for a specific class name

@param ClassName	The class name with the custom detail layout delegate to remove
```

<a id="sym-1084124"></a>

## FPropertyEditorModule::RegisterCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 301 · prototype

```
void FPropertyEditorModule::RegisterCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079855)

Комментарий исходника

```
Registers a property type customization
A property type is a specific FProperty type, a struct, instanced Object property, or enum type

@param PropertyTypeName		The name of the property type to customize.  For structs and enums this is the name of the struct class or enum	(not StructProperty or ByteProperty) 
@param PropertyTypeLayoutDelegate	The delegate to call when querying for a custom layout of the property type
@param Identifier			An identifier to use to differentiate between two customizations on the same type
```

<a id="sym-1084125"></a>

## FPropertyEditorModule::UnregisterCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 309 · prototype

```
void FPropertyEditorModule::UnregisterCustomPropertyTypeLayout(FName PropertyTypeName,TSharedPtr<IPropertyTypeIdentifier> InIdentifier=nullptr)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079856)

Комментарий исходника

```
Unregisters a custom detail layout for a property type

@param PropertyTypeName 	The name of the property type that was registered
@param Identifier 		An identifier to use to differentiate between two customizations on the same type
```

<a id="sym-1084126"></a>

## FPropertyEditorModule::RegisterPropertyHandleLayoutOverride

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 317 · prototype

```
FDelegateHandle FPropertyEditorModule::RegisterPropertyHandleLayoutOverride(FName PropertyTypeName,const FPropertyHandleLayoutOverride & Delegate)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079857)

Комментарий исходника

```
Registers a property layout override callback

@param PropertyTypeName Name of the property type (e.g. struct FName) to override
@param Delegate The delegate to call when we're looking for a property handle's layout override
```

<a id="sym-1084127"></a>

## FPropertyEditorModule::UnregisterPropertyHandleLayoutOverride

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 324 · prototype

```
void FPropertyEditorModule::UnregisterPropertyHandleLayoutOverride(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079858)

Комментарий исходника

```
Unregisters a property layout override callback

@param DelegateHandle The handle returned by RegisterPropertyHandleLayoutOverride
```

<a id="sym-1084128"></a>

## FPropertyEditorModule::FindOrCreateSection

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 335 · prototype

```
TSharedRef<FPropertySection> FPropertyEditorModule::FindOrCreateSection(FName ClassName,FName SectionName,FText DisplayName,const int32 Order=0)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079869)

Комментарий исходника

```
Find an existing section or create a section for a class.

@param ClassName		The class to add a section mapping for.
@param SectionName	The section to find or create.
@param DisplayName	The display name to use for the section. If the section already exists for this class, the display name will not be replaced.
@param Order			The order in which this section should be displayed. Lower values are displayed first. The default "All" section will always be displayed last.
@return				A new section, or the existing one.
```

<a id="sym-1084129"></a>

## FPropertyEditorModule::FindSectionsForCategory

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 342 · prototype

```
TArray<TSharedPtr<FPropertySection>> FPropertyEditorModule::FindSectionsForCategory(const UStruct * Struct,FName CategoryName) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079870)

Комментарий исходника

```
Find the section that the given category in the given struct should be a part of. 
@param Struct		The struct to start searching from. Note: all super-structs of the given struct will also be searched.
@param CategoryName	The category to search for.
```

<a id="sym-1084130"></a>

## FPropertyEditorModule::GetAllSections

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 349 · prototype

```
void FPropertyEditorModule::GetAllSections(const UStruct * Struct,TArray<TSharedPtr<FPropertySection>> & OutSections) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079874)

Комментарий исходника

```
Get all registered sections for the given struct (including the default section). 
@param Struct		The struct to fetch sections for.
@param OutSections	Sections will be appended to this parameter. The array will not be cleared beforehand.
```

<a id="sym-1084131"></a>

## FPropertyEditorModule::RemoveSection

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 356 · prototype

```
void FPropertyEditorModule::RemoveSection(FName ClassName,FName SectionName)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079868)

Комментарий исходника

```
Remove a given section from the given class.
@param ClassName		The class to remove the section from.
@param SectionName	The section to remove.
```

<a id="sym-1084132"></a>

## FPropertyEditorModule::NotifyCustomizationModuleChanged

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 362 · prototype

```
void FPropertyEditorModule::NotifyCustomizationModuleChanged()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079830)

Комментарий исходника

```
Customization modules should call this when that module has been unloaded, loaded, etc...
so the property module can clean up its data.  Needed to support dynamic reloading of modules
```

<a id="sym-1084133"></a>

## FPropertyEditorModule::RequestRefreshOfAllDetailsPanels

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 365 · prototype

```
UE_EXPERIMENTAL (5.8,"This function may be removed and replaced with some other signaling mechanism.")void FPropertyEditorModule::RequestRefreshOfAllDetailsPanels()
```

Реализация для этой записи пока не установлена.

<a id="sym-1084134"></a>

## FPropertyEditorModule::CreateDetailView

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 373 · prototype

```
TSharedRef<class IDetailsView> FPropertyEditorModule::CreateDetailView(const struct FDetailsViewArgs & DetailsViewArgs)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079836)

Комментарий исходника

```
Creates a new detail view

@param DetailsViewArgs		The struct containing all the user definable details view arguments
@return The new detail view
```

<a id="sym-1084135"></a>

## FPropertyEditorModule::FindDetailView

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 381 · prototype

```
TSharedPtr<class IDetailsView> FPropertyEditorModule::FindDetailView(const FName ViewIdentifier) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079837)

Комментарий исходника

```
Find an existing detail view

@param ViewIdentifier	The name of the details view to find
@return The existing detail view, or null if it wasn't found
```

<a id="sym-1084136"></a>

## FPropertyEditorModule::CreateFloatingDetailsView

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 390 · prototype

```
TSharedRef<SWindow> FPropertyEditorModule::CreateFloatingDetailsView(const TArray<UObject * > & InObjects,bool bIsLockable)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079833)

Комментарий исходника

```
Convenience method for creating a new floating details window (a details view with its own top level window)

@param InObjects			The objects to create the detail view for.
@param bIsLockable		True if the property view can be locked.
@return The new details view window.
```

<a id="sym-1084137"></a>

## FPropertyEditorModule::CreateSingleProperty

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 400 · prototype

```
TSharedPtr<class ISinglePropertyView> FPropertyEditorModule::CreateSingleProperty(UObject * InObject,FName InPropertyName,const struct FSinglePropertyParams & InitParams)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079838)

Комментарий исходника

```
Creates a standalone widget for a single object property

@param InObject			The object to view
@param InPropertyName	The name of the property to display
@param InitParams		Optional init params for a single property
@return The new property if valid or null
```

<a id="sym-1084138"></a>

## FPropertyEditorModule::CreateSingleProperty

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 410 · prototype

```
TSharedPtr<class ISinglePropertyView> FPropertyEditorModule::CreateSingleProperty(const TSharedPtr<class IStructureDataProvider> & InStruct,FName InPropertyName,const struct FSinglePropertyParams & InitParams)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079839)

Комментарий исходника

```
Creates a standalone widget for a single struct property

@param InStruct			The struct containing the property to view
@param InPropertyName	The name of the property to display
@param InitParams		Optional init params for a single property
@return The new property if valid or null
```

<a id="sym-1084139"></a>

## FPropertyEditorModule::CreateStructureDetailView

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 412 · prototype

```
TSharedRef<class IStructureDetailsView> FPropertyEditorModule::CreateStructureDetailView(const struct FDetailsViewArgs & DetailsViewArgs,const FStructureDetailsViewArgs & StructureDetailsViewArgs,TSharedPtr<class FStructOnScope> StructData,const FText & CustomName=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079887)

<a id="sym-1084140"></a>

## FPropertyEditorModule::CreateStructureProviderDetailView

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 413 · prototype

```
TSharedRef<class IStructureDetailsView> FPropertyEditorModule::CreateStructureProviderDetailView(const FDetailsViewArgs & DetailsViewArgs,const FStructureDetailsViewArgs & StructureDetailsViewArgs,TSharedPtr<IStructureDataProvider> StructProvider,const FText & CustomName=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079888)

<a id="sym-1084141"></a>

## FPropertyEditorModule::CreatePropertyRowGenerator

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 415 · prototype

```
TSharedRef<class IPropertyRowGenerator> FPropertyEditorModule::CreatePropertyRowGenerator(const struct FPropertyRowGeneratorArgs & InArgs)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079889)

<a id="sym-1084142"></a>

## FPropertyEditorModule::CreatePropertyChangeListener

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 422 · prototype

```
TSharedRef<class IPropertyChangeListener> FPropertyEditorModule::CreatePropertyChangeListener()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079852)

Комментарий исходника

```
Creates a property change listener that notifies users via a  delegate when a property on an object changes

@return The new property change listener
```

<a id="sym-1084143"></a>

## FPropertyEditorModule::CreatePropertyTable

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 424 · prototype

```
TSharedRef<class IPropertyTable> FPropertyEditorModule::CreatePropertyTable()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079842)

<a id="sym-1084144"></a>

## FPropertyEditorModule::CreatePropertyTableWidget

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 426 · prototype

```
TSharedRef<SWidget> FPropertyEditorModule::CreatePropertyTableWidget(const TSharedRef<class IPropertyTable> & PropertyTable)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079843)

<a id="sym-1084145"></a>

## FPropertyEditorModule::CreatePropertyTableWidget

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 428 · prototype

```
TSharedRef<SWidget> FPropertyEditorModule::CreatePropertyTableWidget(const TSharedRef<class IPropertyTable> & PropertyTable,const TArray<TSharedRef<class IPropertyTableCustomColumn>> & Customizations)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079844)

<a id="sym-1084146"></a>

## FPropertyEditorModule::CreatePropertyTableWidgetHandle

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 429 · prototype

```
TSharedRef<class IPropertyTableWidgetHandle> FPropertyEditorModule::CreatePropertyTableWidgetHandle(const TSharedRef<IPropertyTable> & PropertyTable)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079845)

<a id="sym-1084147"></a>

## FPropertyEditorModule::CreatePropertyTableWidgetHandle

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 430 · prototype

```
TSharedRef<class IPropertyTableWidgetHandle> FPropertyEditorModule::CreatePropertyTableWidgetHandle(const TSharedRef<IPropertyTable> & PropertyTable,const TArray<TSharedRef<class IPropertyTableCustomColumn>> & Customizations)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079846)

<a id="sym-1084148"></a>

## FPropertyEditorModule::CreateTextPropertyCellPresenter

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 432 · prototype

```
TSharedRef<IPropertyTableCellPresenter> FPropertyEditorModule::CreateTextPropertyCellPresenter(const TSharedRef<class FPropertyNode> & InPropertyNode,const TSharedRef<class IPropertyTableUtilities> & InPropertyUtilities,const FSlateFontInfo * InFontPtr=NULL,const TSharedPtr<IPropertyTableCell> & InCell=nullptr)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079847)

<a id="sym-1084149"></a>

## FPropertyEditorModule::RegisterStructProperty

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 441 · prototype

```
FStructProperty * FPropertyEditorModule::RegisterStructProperty(const UStruct * StructClass)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079848)

Комментарий исходника

```
Register a floating struct so that the details panel may use it as a property

@param StructClass		The struct to register
@return The struct property that may may be associated with the details panel
```

<a id="sym-1084150"></a>

## FPropertyEditorModule::CreatePropertyEditorToolkit

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 446 · prototype

```
TSharedRef<FAssetEditorToolkit> FPropertyEditorModule::CreatePropertyEditorToolkit(const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079849)

<a id="sym-1084151"></a>

## FPropertyEditorModule::CreatePropertyEditorToolkit

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 447 · prototype

```
TSharedRef<FAssetEditorToolkit> FPropertyEditorModule::CreatePropertyEditorToolkit(const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079850)

<a id="sym-1084152"></a>

## FPropertyEditorModule::CreatePropertyEditorToolkit

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 448 · prototype

```
TSharedRef<FAssetEditorToolkit> FPropertyEditorModule::CreatePropertyEditorToolkit(const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<TWeakObjectPtr<UObject>> & ObjectsToEdit)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079851)

<a id="sym-1084153"></a>

## FPropertyEditorModule::GetPropertyTypeCustomization

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 450 · prototype

```
FPropertyTypeLayoutCallback FPropertyEditorModule::GetPropertyTypeCustomization(const FProperty * InProperty,const IPropertyHandle & PropertyHandle,const FCustomPropertyTypeLayoutMap & InstancedPropertyTypeLayoutMap)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079881)

<a id="sym-1084154"></a>

## FPropertyEditorModule::FindPropertyTypeLayoutCallback

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 451 · prototype

```
FPropertyTypeLayoutCallback FPropertyEditorModule::FindPropertyTypeLayoutCallback(FName PropertyTypeName,const IPropertyHandle & PropertyHandle,const FCustomPropertyTypeLayoutMap & InstancedPropertyTypeLayoutMapp)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079883)

<a id="sym-1084155"></a>

## FPropertyEditorModule::IsCustomizedStruct

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 452 · prototype

```
bool FPropertyEditorModule::IsCustomizedStruct(const UStruct * Struct,const FCustomPropertyTypeLayoutMap & InstancePropertyTypeLayoutMap) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079880)

<a id="sym-1084156"></a>

## FPropertyEditorModule::DECLARE_EVENT

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 454 · prototype

```
FPropertyEditorModule::DECLARE_EVENT(PropertyEditorModule,FPropertyEditorOpenedEvent)
```

Явное объявление · строки 454–454

```
Объявляет событие. Аргументы объявления — (PropertyEditorModule,FPropertyEditorOpenedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1084157"></a>

## FPropertyEditorModule::OnPropertyEditorOpened

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 455 · function

```
FPropertyEditorOpenedEvent & FPropertyEditorModule::OnPropertyEditorOpened()
```

Границы Ctags · строки 455–455

```
455 Возвращает PropertyEditorOpened
```

<a id="sym-1084158"></a>

## FPropertyEditorModule::DECLARE_EVENT_OneParam

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 457 · prototype

```
FPropertyEditorModule::DECLARE_EVENT_OneParam(PropertyEditorModule,FOnPropertyMatrixAssetsSaved,const TArray<UObject * > &)
```

Явное объявление · строки 457–457

```
Объявляет событие. Аргументы объявления — (PropertyEditorModule,FOnPropertyMatrixAssetsSaved,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1084159"></a>

## FPropertyEditorModule::OnPropertyMatrixAssetsSaved

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 458 · function

```
FOnPropertyMatrixAssetsSaved & FPropertyEditorModule::OnPropertyMatrixAssetsSaved()
```

Границы Ctags · строки 458–458

```
458 Возвращает PropertyMatrixAssetsSaved
```

<a id="sym-1084160"></a>

## FPropertyEditorModule::GetClassNameToDetailLayoutNameMap

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 460 · function

```
const FCustomDetailLayoutNameMap & FPropertyEditorModule::GetClassNameToDetailLayoutNameMap() const
```

Границы Ctags · строки 460–460

```
460 Возвращает ClassNameToDetailLayoutNameMap
```

<a id="sym-1084161"></a>

## FPropertyEditorModule::GetGlobalRowExtensionDelegate

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 463 · function

```
FOnGenerateGlobalRowExtension & FPropertyEditorModule::GetGlobalRowExtensionDelegate()
```

Границы Ctags · строки 463–463

```
463 Возвращает OnGenerateGlobalRowExtension
```

<a id="sym-1084162"></a>

## FPropertyEditorModule::GetCanUsePropertyMatrix

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 465 · function

```
const bool FPropertyEditorModule::GetCanUsePropertyMatrix() const
```

AST · строки 465–465

```
465 Возвращает bCanUsePropertyMatrixOverride
```

<a id="sym-1084163"></a>

## FPropertyEditorModule::SetCanUsePropertyMatrix

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 466 · function

```
void FPropertyEditorModule::SetCanUsePropertyMatrix(const bool bInCanUsePropertyMatrix)
```

Выполняет присваивание bCanUsePropertyMatrixOverride из bInCanUsePropertyMatrix. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 466–469

```
468 Записывает в bCanUsePropertyMatrixOverride значение bInCanUsePropertyMatrix
```

<a id="sym-1084164"></a>

## FPropertyEditorModule::CreatePropertyView

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 488 · prototype

```
TSharedRef<SPropertyTreeViewImpl> FPropertyEditorModule::CreatePropertyView(UObject * InObject,bool bAllowFavorites,bool bIsLockable,bool bHiddenPropertyVisibility,bool bAllowSearch,bool ShowTopLevelNodes,FNotifyHook * InNotifyHook,float InNameColumnWidth,FOnPropertySelectionChanged OnPropertySelectionChanged,FOnPropertyClicked OnPropertyMiddleClicked,FConstructExternalColumnHeaders ConstructExternalColumnHeaders,FConstructExternalColumnCell ConstructExternalColumnCell)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079834)

Комментарий исходника

```
Creates and returns a property view widget for embedding property views in other widgets
NOTE: At this time these MUST not be referenced by the caller of CreatePropertyView when the property module unloads

@param	InObject						The UObject that the property view should observe(Optional)
@param	bAllowFavorites					Whether the property view should save favorites
@param	bIsLockable						Whether or not the property view is lockable
@param	bAllowSearch					Whether or not the property window allows searching it
@param	InNotifyHook					Notify hook to call on some property change events
@param	ColumnWidth						The width of the name column
@param	OnPropertySelectionChanged		Delegate for notifying when the property selection has changed.
@return	The newly created SPropertyTreeViewImpl widget
```

<a id="sym-1084165"></a>

## FPropertyEditorModule::CreateStructureDetailView

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 490 · prototype

```
TSharedRef<class IStructureDetailsView> FPropertyEditorModule::CreateStructureDetailView(const struct FDetailsViewArgs & DetailsViewArgs,const FStructureDetailsViewArgs & StructureDetailsViewArgs,const FText & CustomName=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079884)

<a id="sym-1084166"></a>

## FPropertyEditorModule::GetThumbnailPool

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 492 · prototype

```
TSharedPtr<FAssetThumbnailPool> FPropertyEditorModule::GetThumbnailPool()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079835)

<a id="sym-1084167"></a>

## FPropertyEditorModule::GetAllSectionsHelper

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 494 · prototype

```
void FPropertyEditorModule::GetAllSectionsHelper(const UStruct * Struct,TArray<TSharedPtr<FPropertySection>> & OutSections,TSet<const UStruct * > & ProcessedStructs) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079875)

<a id="sym-1084168"></a>

## FPropertyEditorModule::FindSectionsForCategoryHelper

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 495 · prototype

```
void FPropertyEditorModule::FindSectionsForCategoryHelper(const UStruct * Struct,FName CategoryName,TArray<TSharedPtr<FPropertySection>> & OutSections,TSet<const UStruct * > & SearchedStructs) const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079871)

<a id="sym-1084169"></a>

## FPropertyEditorModule::CreateSinglePropertyImpl

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 497 · prototype

```
TSharedPtr<class ISinglePropertyView> FPropertyEditorModule::CreateSinglePropertyImpl(UObject * InObject,const TSharedPtr<IStructureDataProvider> & InStruct,FName InPropertyName,const struct FSinglePropertyParams & InitParams)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079840)

<a id="sym-1084170"></a>

## FPropertyEditorModule::CompactSinglePropertyViewArray

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 498 · prototype

```
void FPropertyEditorModule::CompactSinglePropertyViewArray()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079841)

<a id="sym-1084171"></a>

## FPropertyEditorModule::RegisterMenus

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 501 · prototype

```
void FPropertyEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079872)

Комментарий исходника

```
Register Menu extension points
```

<a id="sym-1084172"></a>

## FPropertyEditorModule::PopulateRowContextMenu

Source/Editor/PropertyEditor/Public/PropertyEditorModule.h, строка 503 · prototype

```
void FPropertyEditorModule::PopulateRowContextMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079873)

<a id="sym-1084173"></a>

## PropertyEditorUtils::GetPropertyOptions

Source/Editor/PropertyEditor/Public/PropertyEditorUtils.h, строка 15 · prototype

```
void PropertyEditorUtils::GetPropertyOptions(TArray<UObject * > & InOutContainers,FString & InOutPropertyPath,TArray<TSharedPtr<FString>> & InOutOptions)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079956)

Комментарий исходника

```
Calculates the possible drop-down options for the specified property path
@param	InOutContainers		The container objects to resolve the property path against
@param	InOutPropertyPath	The property path
@param	InOutOptions		The resulting options
```

<a id="sym-1084174"></a>

## PropertyEditorUtils::GetPropertyOptions

Source/Editor/PropertyEditor/Public/PropertyEditorUtils.h, строка 24 · prototype

```
void PropertyEditorUtils::GetPropertyOptions(TArray<UObject * > & InOutContainers,FString & InOutPropertyPath,TArray<FString> & OutOptions,TArray<FText> * OutDisplayNames)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079961)

Комментарий исходника

```
Calculates the possible drop-down options for the specified property path
The resulting option 
@param	InOutContainers		The container objects to resolve the property path against
@param	InOutPropertyPath	The property path
@param	InOutOptions		The resulting options
```

<a id="sym-1084175"></a>

## PropertyEditorUtils::GetAllowedAndDisallowedClasses

Source/Editor/PropertyEditor/Public/PropertyEditorUtils.h, строка 39 · prototype

```
void PropertyEditorUtils::GetAllowedAndDisallowedClasses(const TArray<UObject * > & ObjectList,const FProperty & Property,TArray<const UClass * > & AllowedClasses,TArray<const UClass * > & DisallowedClasses,bool bExactClass,const UClass * ObjectClass=UObject::StaticClass ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079969)

Комментарий исходника

```
Get all allowed and disallowed classes according to meta data
@param	ObjectList			The list of object that owns the property
@param	Property			The FProperty that contains the meta data
@param	AllowedClasses		The list of allowed classes
@param	DisallowedClasses	The list of disallowed classes
@param	bExactClass			Whether subclasses allowed or not
@param	ObjectClass			The class to add to the disallowed classes if there is no allowed classes
```

<a id="sym-1084176"></a>

## IPropertyHandle::~IPropertyHandle

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 45 · prototype

```
IPropertyHandle::~IPropertyHandle()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084177"></a>

## IPropertyHandle::IsValidHandle

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 50 · prototype

```
bool IPropertyHandle::IsValidHandle() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084178"></a>

## IPropertyHandle::IsSamePropertyNode

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 55 · prototype

```
bool IPropertyHandle::IsSamePropertyNode(TSharedPtr<IPropertyHandle> OtherHandle) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084179"></a>

## IPropertyHandle::IsEditConst

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 60 · prototype

```
bool IPropertyHandle::IsEditConst() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084180"></a>

## IPropertyHandle::IsEditable

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 65 · prototype

```
bool IPropertyHandle::IsEditable() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084181"></a>

## IPropertyHandle::IsExpanded

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 70 · prototype

```
bool IPropertyHandle::IsExpanded() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084182"></a>

## IPropertyHandle::SetExpanded

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 75 · prototype

```
void IPropertyHandle::SetExpanded(bool bExpanded)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084183"></a>

## IPropertyHandle::GetPropertyClass

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 80 · prototype

```
const FFieldClass * IPropertyHandle::GetPropertyClass() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084184"></a>

## IPropertyHandle::GetProperty

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 85 · prototype

```
FProperty * IPropertyHandle::GetProperty() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084185"></a>

## IPropertyHandle::GetPropertyPath

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 90 · prototype

```
FStringView IPropertyHandle::GetPropertyPath() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084186"></a>

## IPropertyHandle::CreateFPropertyPath

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 95 · prototype

```
TSharedPtr<FPropertyPath> IPropertyHandle::CreateFPropertyPath() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084187"></a>

## IPropertyHandle::GetArrayIndex

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 100 · prototype

```
int32 IPropertyHandle::GetArrayIndex() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084188"></a>

## IPropertyHandle::RequestRebuildChildren

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 105 · prototype

```
void IPropertyHandle::RequestRebuildChildren()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084189"></a>

## IPropertyHandle::GetMetaDataProperty

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 110 · prototype

```
FProperty * IPropertyHandle::GetMetaDataProperty() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084190"></a>

## IPropertyHandle::HasMetaData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 118 · prototype

```
bool IPropertyHandle::HasMetaData(const FName & Key) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084191"></a>

## IPropertyHandle::GetMetaData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 126 · prototype

```
const FString & IPropertyHandle::GetMetaData(const FName & Key) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084192"></a>

## IPropertyHandle::GetBoolMetaData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 134 · prototype

```
bool IPropertyHandle::GetBoolMetaData(const FName & Key) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084193"></a>

## IPropertyHandle::GetIntMetaData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 142 · prototype

```
int32 IPropertyHandle::GetIntMetaData(const FName & Key) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084194"></a>

## IPropertyHandle::GetFloatMetaData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 150 · prototype

```
float IPropertyHandle::GetFloatMetaData(const FName & Key) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084195"></a>

## IPropertyHandle::GetDoubleMetaData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 158 · prototype

```
double IPropertyHandle::GetDoubleMetaData(const FName & Key) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084196"></a>

## IPropertyHandle::GetClassMetaData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 166 · prototype

```
UClass * IPropertyHandle::GetClassMetaData(const FName & Key) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084197"></a>

## IPropertyHandle::SetInstanceMetaData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 169 · prototype

```
void IPropertyHandle::SetInstanceMetaData(const FName & Key,const FString & Value)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084198"></a>

## IPropertyHandle::GetInstanceMetaData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 176 · prototype

```
const FString * IPropertyHandle::GetInstanceMetaData(const FName & Key) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084199"></a>

## IPropertyHandle::GetInstanceMetaDataMap

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 183 · prototype

```
const TMap<FName,FString> * IPropertyHandle::GetInstanceMetaDataMap() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084200"></a>

## IPropertyHandle::GetToolTipText

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 188 · prototype

```
FText IPropertyHandle::GetToolTipText() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084201"></a>

## IPropertyHandle::SetToolTipText

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 195 · prototype

```
void IPropertyHandle::SetToolTipText(const FText & ToolTip)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084202"></a>

## IPropertyHandle::HasDocumentation

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 200 · prototype

```
bool IPropertyHandle::HasDocumentation()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084203"></a>

## IPropertyHandle::GetDocumentationLink

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 205 · prototype

```
FString IPropertyHandle::GetDocumentationLink()
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084204"></a>

## IPropertyHandle::GetDocumentationExcerptName

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 210 · prototype

```
FString IPropertyHandle::GetDocumentationExcerptName()
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084205"></a>

## IPropertyHandle::GetValueBaseAddress

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 219 · prototype

```
uint8 * IPropertyHandle::GetValueBaseAddress(uint8 * Base) const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084206"></a>

## IPropertyHandle::GetValueAsFormattedString

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 228 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValueAsFormattedString(FString & OutValue,EPropertyPortFlags PortFlags=PPF_PropertyWindow) const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084207"></a>

## IPropertyHandle::GetValueAsDisplayString

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 237 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValueAsDisplayString(FString & OutValue,EPropertyPortFlags PortFlags=PPF_PropertyWindow) const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084208"></a>

## IPropertyHandle::GetValueAsFormattedText

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 245 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValueAsFormattedText(FText & OutValue) const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084209"></a>

## IPropertyHandle::GetValueAsDisplayText

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 253 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValueAsDisplayText(FText & OutValue) const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084210"></a>

## IPropertyHandle::SetValueFromFormattedString

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 261 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValueFromFormattedString(const FString & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084211"></a>

## IPropertyHandle::SetOnPropertyValueChanged

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 268 · prototype

```
void IPropertyHandle::SetOnPropertyValueChanged(const FSimpleDelegate & InOnPropertyValueChanged)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084212"></a>

## IPropertyHandle::SetOnPropertyValueChangedWithData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 275 · prototype

```
void IPropertyHandle::SetOnPropertyValueChangedWithData(const TDelegate<void (const FPropertyChangedEvent &)> & InOnPropertyValueChanged)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084213"></a>

## IPropertyHandle::SetOnChildPropertyValueChanged

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 282 · prototype

```
void IPropertyHandle::SetOnChildPropertyValueChanged(const FSimpleDelegate & InOnChildPropertyValueChanged)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084214"></a>

## IPropertyHandle::SetOnChildPropertyValueChangedWithData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 289 · prototype

```
void IPropertyHandle::SetOnChildPropertyValueChangedWithData(const TDelegate<void (const FPropertyChangedEvent &)> & InOnPropertyValueChanged)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084215"></a>

## IPropertyHandle::SetOnPropertyValuePreChange

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 296 · prototype

```
void IPropertyHandle::SetOnPropertyValuePreChange(const FSimpleDelegate & InOnPropertyValuePreChange)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084216"></a>

## IPropertyHandle::SetOnChildPropertyValuePreChange

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 303 · prototype

```
void IPropertyHandle::SetOnChildPropertyValuePreChange(const FSimpleDelegate & InOnChildPropertyValuePreChange)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084217"></a>

## IPropertyHandle::SetOnPropertyResetToDefault

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 310 · prototype

```
void IPropertyHandle::SetOnPropertyResetToDefault(const FSimpleDelegate & InOnPropertyResetToDefault)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084218"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 319 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(float & OutValue) const
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084219"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 320 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(double & OutValue) const
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084220"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 321 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(bool & OutValue) const
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084221"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 322 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(int8 & OutValue) const
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084222"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 323 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(int16 & OutValue) const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084223"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 324 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(int32 & OutValue) const
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084224"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 325 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(int64 & OutValue) const
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084225"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 326 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(uint8 & OutValue) const
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084226"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 327 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(uint16 & OutValue) const
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084227"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 328 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(uint32 & OutValue) const
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084228"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 329 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(uint64 & OutValue) const
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084229"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 330 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(FString & OutValue) const
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084230"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 331 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(FText & OutValue) const
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084231"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 332 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(FName & OutValue) const
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084232"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 333 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(FVector & OutValue) const
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084233"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 334 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(FVector2D & OutValue) const
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084234"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 335 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(FVector4 & OutValue) const
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084235"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 336 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(FQuat & OutValue) const
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084236"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 337 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(FRotator & OutValue) const
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084237"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 338 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(UObject * & OutValue) const
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084238"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 339 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(const UObject * & OutValue) const
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084239"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 340 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(FAssetData & OutValue) const
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084240"></a>

## IPropertyHandle::GetValueData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 341 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValueData(void * & OutAddress) const
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084241"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 342 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(FProperty * & OutValue) const
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084242"></a>

## IPropertyHandle::GetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 343 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetValue(const FProperty * & OutValue) const
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084243"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 351 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const float & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084244"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 352 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const double & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084245"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 353 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const bool & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084246"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 354 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const int8 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084247"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 355 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const int16 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084248"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 356 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const int32 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084249"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 357 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const int64 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084250"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 358 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const uint8 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084251"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 359 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const uint16 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084252"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 360 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const uint32 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084253"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 361 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const uint64 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084254"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 362 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const FString & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084255"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 363 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const FText & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084256"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 364 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const FName & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084257"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 365 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const FVector & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084258"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 366 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const FVector2D & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084259"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 367 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const FVector4 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084260"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 368 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const FQuat & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084261"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 369 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const FRotator & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084262"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 370 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(UObject * const & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084263"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 371 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const UObject * const & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084264"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 372 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const FAssetData & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084265"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 373 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const TCHAR * InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084266"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 374 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(FProperty * const & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084267"></a>

## IPropertyHandle::SetValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 375 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetValue(const FProperty * const & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084268"></a>

## IPropertyHandle::NotifyPreChange

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 381 · prototype

```
void IPropertyHandle::NotifyPreChange()
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084269"></a>

## IPropertyHandle::NotifyPostChange

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 387 · prototype

```
void IPropertyHandle::NotifyPostChange(EPropertyChangeType::Type ChangeType)
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084270"></a>

## IPropertyHandle::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 393 · prototype

```
void IPropertyHandle::NotifyFinishedChangingProperties()
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084271"></a>

## IPropertyHandle::SetObjectValueFromSelection

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 399 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetObjectValueFromSelection()
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084272"></a>

## IPropertyHandle::GetNumPerObjectValues

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 404 · prototype

```
int32 IPropertyHandle::GetNumPerObjectValues() const
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084273"></a>

## IPropertyHandle::SetPerObjectValues

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 411 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetPerObjectValues(const TArray<FString> & PerObjectValues,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084274"></a>

## IPropertyHandle::GetPerObjectValues

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 416 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetPerObjectValues(TArray<FString> & OutPerObjectValues) const
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084275"></a>

## IPropertyHandle::SetPerObjectValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 424 · prototype

```
FPropertyAccess::Result IPropertyHandle::SetPerObjectValue(const int32 ObjectIndex,const FString & ObjectValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084276"></a>

## IPropertyHandle::GetPerObjectValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 432 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetPerObjectValue(const int32 ObjectIndex,FString & OutObjectValue) const
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084277"></a>

## IPropertyHandle::GetIndexInArray

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 437 · prototype

```
int32 IPropertyHandle::GetIndexInArray() const
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084278"></a>

## IPropertyHandle::GetChildHandle

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 447 · prototype

```
TSharedPtr<IPropertyHandle> IPropertyHandle::GetChildHandle(FName ChildName,bool bRecurse=true) const
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084279"></a>

## IPropertyHandle::GetChildHandle

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 455 · prototype

```
TSharedPtr<IPropertyHandle> IPropertyHandle::GetChildHandle(uint32 Index) const
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084280"></a>

## IPropertyHandle::GetParentHandle

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 461 · prototype

```
TSharedPtr<IPropertyHandle> IPropertyHandle::GetParentHandle() const
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084281"></a>

## IPropertyHandle::GetKeyHandle

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 466 · prototype

```
TSharedPtr<IPropertyHandle> IPropertyHandle::GetKeyHandle() const
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084282"></a>

## IPropertyHandle::GetNumChildren

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 471 · prototype

```
FPropertyAccess::Result IPropertyHandle::GetNumChildren(uint32 & OutNumChildren) const
```

Явное объявление · строки 471–471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084283"></a>

## IPropertyHandle::GetNumOuterObjects

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 476 · prototype

```
uint32 IPropertyHandle::GetNumOuterObjects() const
```

Явное объявление · строки 476–476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084284"></a>

## IPropertyHandle::GetOuterObjects

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 483 · prototype

```
void IPropertyHandle::GetOuterObjects(TArray<UObject * > & OuterObjects) const
```

Явное объявление · строки 483–483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084285"></a>

## IPropertyHandle::GetOuterStructs

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 490 · prototype

```
void IPropertyHandle::GetOuterStructs(TArray<TSharedPtr<FStructOnScope>> & OutStructs) const
```

Явное объявление · строки 490–490

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084286"></a>

## IPropertyHandle::GetOuterBaseClass

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 497 · prototype

```
const UClass * IPropertyHandle::GetOuterBaseClass() const
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084287"></a>

## IPropertyHandle::ReplaceOuterObjects

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 504 · prototype

```
void IPropertyHandle::ReplaceOuterObjects(const TArray<UObject * > & OuterObjects)
```

Явное объявление · строки 504–504

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084288"></a>

## IPropertyHandle::GetOuterPackages

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 512 · prototype

```
void IPropertyHandle::GetOuterPackages(TArray<UPackage * > & OuterPackages) const
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084289"></a>

## IPropertyHandle::EnumerateRawData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 521 · prototype

```
void IPropertyHandle::EnumerateRawData(const EnumerateRawDataFuncRef & InRawDataCallback)
```

Явное объявление · строки 521–521

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084290"></a>

## IPropertyHandle::EnumerateConstRawData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 522 · prototype

```
void IPropertyHandle::EnumerateConstRawData(const EnumerateConstRawDataFuncRef & InRawDataCallback) const
```

Явное объявление · строки 522–522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084291"></a>

## IPropertyHandle::AccessRawData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 529 · prototype

```
void IPropertyHandle::AccessRawData(TArray<void * > & RawData)
```

Явное объявление · строки 529–529

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084292"></a>

## IPropertyHandle::AccessRawData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 530 · prototype

```
void IPropertyHandle::AccessRawData(TArray<const void * > & RawData) const
```

Явное объявление · строки 530–530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084293"></a>

## IPropertyHandle::AsArray

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 537 · prototype

```
TSharedPtr<IPropertyHandleArray> IPropertyHandle::AsArray()
```

Явное объявление · строки 537–537

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084294"></a>

## IPropertyHandle::AsSet

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 542 · prototype

```
TSharedPtr<IPropertyHandleSet> IPropertyHandle::AsSet()
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084295"></a>

## IPropertyHandle::AsMap

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 547 · prototype

```
TSharedPtr<IPropertyHandleMap> IPropertyHandle::AsMap()
```

Явное объявление · строки 547–547

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084296"></a>

## IPropertyHandle::AsOptional

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 552 · prototype

```
TSharedPtr<IPropertyHandleOptional> IPropertyHandle::AsOptional()
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084297"></a>

## IPropertyHandle::AsStruct

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 557 · prototype

```
TSharedPtr<IPropertyHandleStruct> IPropertyHandle::AsStruct()
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084298"></a>

## IPropertyHandle::GetPropertyDisplayName

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 562 · prototype

```
FText IPropertyHandle::GetPropertyDisplayName() const
```

Явное объявление · строки 562–562

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084299"></a>

## IPropertyHandle::SetPropertyDisplayName

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 567 · prototype

```
void IPropertyHandle::SetPropertyDisplayName(FText InDisplayName)
```

Явное объявление · строки 567–567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084300"></a>

## IPropertyHandle::ResetToDefault

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 572 · prototype

```
void IPropertyHandle::ResetToDefault()
```

Явное объявление · строки 572–572

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084301"></a>

## IPropertyHandle::DiffersFromDefault

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 577 · prototype

```
bool IPropertyHandle::DiffersFromDefault() const
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084302"></a>

## IPropertyHandle::GetResetToDefaultLabel

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 582 · prototype

```
FText IPropertyHandle::GetResetToDefaultLabel() const
```

Явное объявление · строки 582–582

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084303"></a>

## IPropertyHandle::GeneratePossibleValues

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 587 · prototype

```
bool IPropertyHandle::GeneratePossibleValues(TArray<TSharedPtr<FString>> & OutOptionStrings,TArray<FText> & OutToolTips,TArray<bool> & OutRestrictedItems)
```

Явное объявление · строки 587–587

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084304"></a>

## IPropertyHandle::GeneratePossibleValues

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 593 · prototype

```
bool IPropertyHandle::GeneratePossibleValues(TArray<FString> & OutOptionStrings,TArray<FText> & OutToolTips,TArray<bool> & OutRestrictedItems,TArray<FText> * OutDisplayNames)
```

Явное объявление · строки 593–593

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084305"></a>

## IPropertyHandle::MarkHiddenByCustomization

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 598 · prototype

```
void IPropertyHandle::MarkHiddenByCustomization()
```

Явное объявление · строки 598–598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084306"></a>

## IPropertyHandle::MarkResetToDefaultCustomized

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 603 · prototype

```
void IPropertyHandle::MarkResetToDefaultCustomized(bool bCustomized=true)
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084307"></a>

## IPropertyHandle::ClearResetToDefaultCustomized

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 608 · prototype

```
void IPropertyHandle::ClearResetToDefaultCustomized()
```

Явное объявление · строки 608–608

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084308"></a>

## IPropertyHandle::IsFavorite

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 613 · prototype

```
bool IPropertyHandle::IsFavorite() const
```

Явное объявление · строки 613–613

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084309"></a>

## IPropertyHandle::IsCustomized

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 618 · prototype

```
bool IPropertyHandle::IsCustomized() const
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084310"></a>

## IPropertyHandle::IsResetToDefaultCustomized

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 623 · prototype

```
bool IPropertyHandle::IsResetToDefaultCustomized() const
```

Явное объявление · строки 623–623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084311"></a>

## IPropertyHandle::GeneratePathToProperty

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 630 · prototype

```
FString IPropertyHandle::GeneratePathToProperty() const
```

Явное объявление · строки 630–630

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084312"></a>

## IPropertyHandle::CreatePropertyNameWidget

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 642 · prototype

```
TSharedRef<SWidget> IPropertyHandle::CreatePropertyNameWidget(const FText & NameOverride,const FText & ToolTipOverride,bool bDisplayResetToDefault,bool bDisplayText=true,bool bDisplayThumbnail=true) const
```

Явное объявление · строки 642–642

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084313"></a>

## IPropertyHandle::CreatePropertyNameWidget

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 649 · prototype

```
TSharedRef<SWidget> IPropertyHandle::CreatePropertyNameWidget(const FText & NameOverride=FText::GetEmpty (),const FText & ToolTipOverride=FText::GetEmpty ()) const
```

Явное объявление · строки 649–649

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084314"></a>

## IPropertyHandle::CreatePropertyValueWidget

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 658 · prototype

```
TSharedRef<SWidget> IPropertyHandle::CreatePropertyValueWidget(bool bDisplayDefaultPropertyButtons=true) const
```

Явное объявление · строки 658–658

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084315"></a>

## IPropertyHandle::CreatePropertyValueWidgetWithCustomization

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 668 · prototype

```
TSharedRef<SWidget> IPropertyHandle::CreatePropertyValueWidgetWithCustomization(const IDetailsView * DetailsView)
```

Явное объявление · строки 668–668

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084316"></a>

## IPropertyHandle::CreateDefaultPropertyButtonWidgets

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 674 · prototype

```
TSharedRef<SWidget> IPropertyHandle::CreateDefaultPropertyButtonWidgets() const
```

Явное объявление · строки 674–674

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084317"></a>

## IPropertyHandle::CreateDefaultPropertyCopyPasteActions

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 681 · prototype

```
void IPropertyHandle::CreateDefaultPropertyCopyPasteActions(FUIAction & OutCopyAction,FUIAction & OutPasteAction) const
```

Явное объявление · строки 681–681

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084318"></a>

## IPropertyHandle::AddRestriction

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 687 · prototype

```
void IPropertyHandle::AddRestriction(TSharedRef<const FPropertyRestriction> Restriction)
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084319"></a>

## IPropertyHandle::IsRestricted

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 694 · prototype

```
bool IPropertyHandle::IsRestricted(const FString & Value) const
```

Явное объявление · строки 694–694

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084320"></a>

## IPropertyHandle::IsRestricted

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 702 · prototype

```
bool IPropertyHandle::IsRestricted(const FString & Value,TArray<FText> & OutReasons) const
```

Явное объявление · строки 702–702

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084321"></a>

## IPropertyHandle::GenerateRestrictionToolTip

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 710 · prototype

```
bool IPropertyHandle::GenerateRestrictionToolTip(const FString & Value,FText & OutTooltip) const
```

Явное объявление · строки 710–710

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084322"></a>

## IPropertyHandle::IsDisabled

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 717 · prototype

```
bool IPropertyHandle::IsDisabled(const FString & Value) const
```

Явное объявление · строки 717–717

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084323"></a>

## IPropertyHandle::IsDisabled

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 725 · prototype

```
bool IPropertyHandle::IsDisabled(const FString & Value,TArray<FText> & OutReasons) const
```

Явное объявление · строки 725–725

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084324"></a>

## IPropertyHandle::IsHidden

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 732 · prototype

```
bool IPropertyHandle::IsHidden(const FString & Value) const
```

Явное объявление · строки 732–732

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084325"></a>

## IPropertyHandle::IsHidden

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 740 · prototype

```
bool IPropertyHandle::IsHidden(const FString & Value,TArray<FText> & OutReasons) const
```

Явное объявление · строки 740–740

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084326"></a>

## IPropertyHandle::SetIgnoreValidation

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 746 · prototype

```
void IPropertyHandle::SetIgnoreValidation(bool bInIgnore)
```

Явное объявление · строки 746–746

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084327"></a>

## IPropertyHandle::AddChildStructure

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 754 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> IPropertyHandle::AddChildStructure(TSharedRef<FStructOnScope> ChildStructure)
```

Явное объявление · строки 754–754

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084328"></a>

## IPropertyHandle::AddChildStructure

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 755 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> IPropertyHandle::AddChildStructure(TSharedRef<IStructureDataProvider> ChildStructure)
```

Явное объявление · строки 755–755

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084329"></a>

## IPropertyHandle::RemoveChildren

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 758 · prototype

```
void IPropertyHandle::RemoveChildren()
```

Явное объявление · строки 758–758

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084330"></a>

## IPropertyHandle::CanResetToDefault

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 765 · prototype

```
bool IPropertyHandle::CanResetToDefault() const
```

Явное объявление · строки 765–765

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084331"></a>

## IPropertyHandle::ExecuteCustomResetToDefault

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 770 · prototype

```
void IPropertyHandle::ExecuteCustomResetToDefault(const FResetToDefaultOverride & OnCustomResetToDefault)
```

Явное объявление · строки 770–770

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084332"></a>

## IPropertyHandle::GetDefaultCategoryName

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 776 · prototype

```
FName IPropertyHandle::GetDefaultCategoryName() const
```

Явное объявление · строки 776–776

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084333"></a>

## IPropertyHandle::GetDefaultCategoryText

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 782 · prototype

```
FText IPropertyHandle::GetDefaultCategoryText() const
```

Явное объявление · строки 782–782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084334"></a>

## IPropertyHandle::IsCategoryHandle

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 784 · prototype

```
bool IPropertyHandle::IsCategoryHandle() const
```

Явное объявление · строки 784–784

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084335"></a>

## FPropertyHandleItemAddResult::FPropertyHandleItemAddResult

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 790 · prototype

```
FPropertyHandleItemAddResult::FPropertyHandleItemAddResult()
```

Явное объявление · строки 790–790

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084336"></a>

## FPropertyHandleItemAddResult::FPropertyHandleItemAddResult

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 791 · function

```
FPropertyHandleItemAddResult::FPropertyHandleItemAddResult(int32 InIndex,FPropertyAccess::Result InResult)
```

AST · строки 791–794

```
792 Инициализирует — : Index(InIndex) , PropertyAccessResult(InResult)
794 Пустое тело функции.
```

<a id="sym-1084337"></a>

## FPropertyHandleItemAddResult::GetIndex

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 796 · function

```
int32 FPropertyHandleItemAddResult::GetIndex() const
```

AST · строки 796–796

```
796 Возвращает Index
```

<a id="sym-1084338"></a>

## FPropertyHandleItemAddResult::GetAccessResult

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 797 · function

```
FPropertyAccess::Result FPropertyHandleItemAddResult::GetAccessResult() const
```

AST · строки 797–797

```
797 Возвращает PropertyAccessResult
```

<a id="sym-1084339"></a>

## FPropertyHandleItemAddResult::operator FPropertyAccess::Result

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 799 · function

```
FPropertyHandleItemAddResult::operator FPropertyAccess::Result() const
```

Границы Ctags · строки 799–799

```
799 Возвращает PropertyAccessResult
```

<a id="sym-1084340"></a>

## IPropertyHandleArray::~IPropertyHandleArray

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 812 · prototype

```
IPropertyHandleArray::~IPropertyHandleArray()
```

Явное объявление · строки 812–812

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084341"></a>

## IPropertyHandleArray::AddItem

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 818 · prototype

```
FPropertyHandleItemAddResult IPropertyHandleArray::AddItem()
```

Явное объявление · строки 818–818

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084342"></a>

## IPropertyHandleArray::EmptyArray

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 824 · prototype

```
FPropertyAccess::Result IPropertyHandleArray::EmptyArray()
```

Явное объявление · строки 824–824

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084343"></a>

## IPropertyHandleArray::Insert

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 830 · prototype

```
FPropertyAccess::Result IPropertyHandleArray::Insert(int32 Index)
```

Явное объявление · строки 830–830

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084344"></a>

## IPropertyHandleArray::DuplicateItem

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 836 · prototype

```
FPropertyAccess::Result IPropertyHandleArray::DuplicateItem(int32 Index)
```

Явное объявление · строки 836–836

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084345"></a>

## IPropertyHandleArray::DeleteItem

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 842 · prototype

```
FPropertyAccess::Result IPropertyHandleArray::DeleteItem(int32 Index)
```

Явное объявление · строки 842–842

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084346"></a>

## IPropertyHandleArray::SwapItems

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 848 · prototype

```
FPropertyAccess::Result IPropertyHandleArray::SwapItems(int32 FirstIndex,int32 SecondIndex)
```

Явное объявление · строки 848–848

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084347"></a>

## IPropertyHandleArray::GetNumElements

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 853 · prototype

```
FPropertyAccess::Result IPropertyHandleArray::GetNumElements(uint32 & OutNumItems) const
```

Явное объявление · строки 853–853

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084348"></a>

## IPropertyHandleArray::GetElement

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 858 · prototype

```
TSharedRef<IPropertyHandle> IPropertyHandleArray::GetElement(int32 Index) const
```

Явное объявление · строки 858–858

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084349"></a>

## IPropertyHandleArray::MoveElementTo

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 864 · prototype

```
FPropertyAccess::Result IPropertyHandleArray::MoveElementTo(int32 OriginalIndex,int32 NewIndex)
```

Явное объявление · строки 864–864

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084350"></a>

## IPropertyHandleArray::SetOnCanItemChange

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 869 · prototype

```
void IPropertyHandleArray::SetOnCanItemChange(const FCanPropertyItemChange & InDelegate)
```

Явное объявление · строки 869–869

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084351"></a>

## IPropertyHandleArray::SetOnChangeBlocked

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 874 · prototype

```
FDelegateHandle IPropertyHandleArray::SetOnChangeBlocked(const FPropertyChangeBlocked::FDelegate & InDelegate)
```

Явное объявление · строки 874–874

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084352"></a>

## IPropertyHandleArray::UnregisterOnChangeBlocked

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 879 · prototype

```
void IPropertyHandleArray::UnregisterOnChangeBlocked(FDelegateHandle Handle)
```

Явное объявление · строки 879–879

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084353"></a>

## IPropertyHandleArray::SetOnNumElementsChanged

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 884 · prototype

```
FDelegateHandle IPropertyHandleArray::SetOnNumElementsChanged(const FSimpleDelegate & InOnNumElementsChanged)
```

Явное объявление · строки 884–884

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084354"></a>

## IPropertyHandleArray::UnregisterOnNumElementsChanged

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 889 · prototype

```
void IPropertyHandleArray::UnregisterOnNumElementsChanged(FDelegateHandle Handle)
```

Явное объявление · строки 889–889

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084355"></a>

## IPropertyHandleSet::~IPropertyHandleSet

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 898 · prototype

```
IPropertyHandleSet::~IPropertyHandleSet()
```

Явное объявление · строки 898–898

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084356"></a>

## IPropertyHandleSet::HasDefaultElement

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 903 · prototype

```
bool IPropertyHandleSet::HasDefaultElement()
```

Явное объявление · строки 903–903

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084357"></a>

## IPropertyHandleSet::AddItem

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 909 · prototype

```
FPropertyHandleItemAddResult IPropertyHandleSet::AddItem()
```

Явное объявление · строки 909–909

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084358"></a>

## IPropertyHandleSet::Empty

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 915 · prototype

```
FPropertyAccess::Result IPropertyHandleSet::Empty()
```

Явное объявление · строки 915–915

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084359"></a>

## IPropertyHandleSet::DeleteItem

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 921 · prototype

```
FPropertyAccess::Result IPropertyHandleSet::DeleteItem(int32 Index)
```

Явное объявление · строки 921–921

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084360"></a>

## IPropertyHandleSet::GetNumElements

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 926 · prototype

```
FPropertyAccess::Result IPropertyHandleSet::GetNumElements(uint32 & OutNumElements)
```

Явное объявление · строки 926–926

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084361"></a>

## IPropertyHandleSet::GetElement

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 931 · prototype

```
TSharedRef<IPropertyHandle> IPropertyHandleSet::GetElement(int32 Index) const
```

Явное объявление · строки 931–931

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084362"></a>

## IPropertyHandleSet::SetOnNumElementsChanged

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 937 · prototype

```
FDelegateHandle IPropertyHandleSet::SetOnNumElementsChanged(const FSimpleDelegate & InOnNumElementsChanged)
```

Явное объявление · строки 937–937

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084363"></a>

## IPropertyHandleSet::UnregisterOnNumElementsChanged

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 942 · prototype

```
void IPropertyHandleSet::UnregisterOnNumElementsChanged(FDelegateHandle Handle)
```

Явное объявление · строки 942–942

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084364"></a>

## IPropertyHandleMap::~IPropertyHandleMap

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 951 · prototype

```
IPropertyHandleMap::~IPropertyHandleMap()
```

Явное объявление · строки 951–951

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084365"></a>

## IPropertyHandleMap::HasDefaultKey

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 956 · prototype

```
bool IPropertyHandleMap::HasDefaultKey()
```

Явное объявление · строки 956–956

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084366"></a>

## IPropertyHandleMap::AddItem

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 962 · prototype

```
FPropertyHandleItemAddResult IPropertyHandleMap::AddItem()
```

Явное объявление · строки 962–962

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084367"></a>

## IPropertyHandleMap::Empty

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 968 · prototype

```
FPropertyAccess::Result IPropertyHandleMap::Empty()
```

Явное объявление · строки 968–968

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084368"></a>

## IPropertyHandleMap::DeleteItem

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 974 · prototype

```
FPropertyAccess::Result IPropertyHandleMap::DeleteItem(int32 Index)
```

Явное объявление · строки 974–974

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084369"></a>

## IPropertyHandleMap::GetNumElements

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 979 · prototype

```
FPropertyAccess::Result IPropertyHandleMap::GetNumElements(uint32 & OutNumElements)
```

Явное объявление · строки 979–979

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084370"></a>

## IPropertyHandleMap::GetElement

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 984 · prototype

```
TSharedRef<IPropertyHandle> IPropertyHandleMap::GetElement(int32 Index) const
```

Явное объявление · строки 984–984

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084371"></a>

## IPropertyHandleMap::SetOnNumElementsChanged

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 989 · prototype

```
FDelegateHandle IPropertyHandleMap::SetOnNumElementsChanged(const FSimpleDelegate & InOnNumElementsChanged)
```

Явное объявление · строки 989–989

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084372"></a>

## IPropertyHandleMap::UnregisterOnNumElementsChanged

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 994 · prototype

```
void IPropertyHandleMap::UnregisterOnNumElementsChanged(FDelegateHandle Handle)
```

Явное объявление · строки 994–994

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084373"></a>

## IPropertyHandleStruct::~IPropertyHandleStruct

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 1003 · prototype

```
IPropertyHandleStruct::~IPropertyHandleStruct()
```

Явное объявление · строки 1003–1003

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084374"></a>

## IPropertyHandleStruct::GetStructData

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 1005 · prototype

```
TSharedPtr<FStructOnScope> IPropertyHandleStruct::GetStructData() const
```

Явное объявление · строки 1005–1005

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084375"></a>

## IPropertyHandleOptional::~IPropertyHandleOptional

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 1014 · prototype

```
IPropertyHandleOptional::~IPropertyHandleOptional()
```

Явное объявление · строки 1014–1014

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084376"></a>

## IPropertyHandleOptional::GetOptionalValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 1020 · prototype

```
FPropertyAccess::Result IPropertyHandleOptional::GetOptionalValue(FProperty * & OutValue)
```

Явное объявление · строки 1020–1020

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084377"></a>

## IPropertyHandleOptional::SetOptionalValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 1027 · prototype

```
FPropertyAccess::Result IPropertyHandleOptional::SetOptionalValue(FProperty * NewProperty,const UClass * NewObjectClass)
```

Явное объявление · строки 1027–1027

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084378"></a>

## IPropertyHandleOptional::ClearOptionalValue

Source/Editor/PropertyEditor/Public/PropertyHandle.h, строка 1033 · prototype

```
FPropertyAccess::Result IPropertyHandleOptional::ClearOptionalValue()
```

Явное объявление · строки 1033–1033

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084379"></a>

## FPropertyInfo::FPropertyInfo

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 14 · function

```
FPropertyInfo::FPropertyInfo()
```

AST · строки 14–17

```
15 Инициализирует — : Property() , ArrayIndex(INDEX_NONE)
17 Пустое тело функции.
```

<a id="sym-1084380"></a>

## FPropertyInfo::FPropertyInfo

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 19 · function

```
FPropertyInfo::FPropertyInfo(TWeakFieldPtr<FProperty> InProperty,int32 InArrayIndex=INDEX_NONE)
```

AST · строки 19–22

```
20 Инициализирует — : Property(InProperty) , ArrayIndex(InArrayIndex)
22 Пустое тело функции.
```

<a id="sym-1084381"></a>

## FPropertyInfo::operator ==

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 24 · function

```
bool FPropertyInfo::operator ==(const FPropertyInfo & Other) const
```

AST · строки 24–27

```
26 Возвращает Property == Other.Property && ArrayIndex == Other.ArrayIndex
```

<a id="sym-1084382"></a>

## FPropertyInfo::operator !=

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 29 · function

```
bool FPropertyInfo::operator !=(const FPropertyInfo & Other) const
```

AST · строки 29–32

```
31 Возвращает !(*this == Other)
```

<a id="sym-1084383"></a>

## FPropertyPath::CreateEmpty

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 43 · function

```
TSharedRef<FPropertyPath> FPropertyPath::CreateEmpty()
```

AST · строки 43–46

```
45 Возвращает MakeShareable( new FPropertyPath() )
```

<a id="sym-1084384"></a>

## FPropertyPath::Create

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 48 · function

```
TSharedRef<FPropertyPath> FPropertyPath::Create(const TWeakFieldPtr<FProperty> Property)
```

AST · строки 48–59

```
50 Объявляет — TSharedRef< FPropertyPath > NewPath = MakeShareable( new FPropertyPath() );
52 Объявляет — FPropertyInfo NewPropInfo;
53 Записывает в NewPropInfo.Property значение Property
54 Записывает в NewPropInfo.ArrayIndex значение INDEX_NONE
56 Вызывает NewPath->Properties.Add( NewPropInfo )
58 Возвращает NewPath
```

<a id="sym-1084385"></a>

## FPropertyPath::IsValid

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 61 · function

```
bool FPropertyPath::IsValid() const
```

AST · строки 61–64

```
63 Возвращает !Properties.IsEmpty()
```

<a id="sym-1084386"></a>

## FPropertyPath::GetNumProperties

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 66 · function

```
int32 FPropertyPath::GetNumProperties() const
```

Возвращает результат Properties.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает Properties.Num()
```

<a id="sym-1084387"></a>

## FPropertyPath::GetPropertyInfo

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 71 · function

```
const FPropertyInfo & FPropertyPath::GetPropertyInfo(int32 index) const
```

Границы Ctags · строки 71–74

```
73 Возвращает Properties[ index ]
```

<a id="sym-1084388"></a>

## FPropertyPath::GetPropertyInfoRef

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 76 · function

```
FPropertyInfo & FPropertyPath::GetPropertyInfoRef(int32 index)
```

Границы Ctags · строки 76–79

```
78 Возвращает Properties[ index ]
```

<a id="sym-1084389"></a>

## FPropertyPath::GetLeafMostProperty

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 81 · function

```
const FPropertyInfo & FPropertyPath::GetLeafMostProperty() const
```

Границы Ctags · строки 81–84

```
83 Возвращает Properties[ Properties.Num() - 1 ]
```

<a id="sym-1084390"></a>

## FPropertyPath::GetRootProperty

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 86 · function

```
const FPropertyInfo & FPropertyPath::GetRootProperty() const
```

Границы Ctags · строки 86–89

```
88 Возвращает Properties[ 0 ]
```

<a id="sym-1084391"></a>

## FPropertyPath::ExtendPath

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 91 · function

```
TSharedRef<FPropertyPath> FPropertyPath::ExtendPath(const FPropertyInfo & NewLeaf) const
```

AST · строки 91–99

```
93 Объявляет — TSharedRef< FPropertyPath > NewPath = MakeShareable( new FPropertyPath() );
95 Записывает в NewPath->Properties значение Properties
96 Вызывает NewPath->Properties.Add( NewLeaf )
98 Возвращает NewPath
```

<a id="sym-1084392"></a>

## FPropertyPath::ExtendPath

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 101 · function

```
TSharedRef<FPropertyPath> FPropertyPath::ExtendPath(const TSharedRef<FPropertyPath> & Extension) const
```

AST · строки 101–113

```
103 Объявляет — TSharedRef< FPropertyPath > NewPath = MakeShareable( new FPropertyPath() );
105 Записывает в NewPath->Properties значение Properties
107 Цикл — for (int Index = Extension->GetNumProperties() - 1; Index >= 0 ; Index--)
109   Вызывает NewPath->Properties.Add( Extension->GetPropertyInfo( Index ) )
112 Возвращает NewPath
```

<a id="sym-1084393"></a>

## FPropertyPath::TrimPath

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 115 · function

```
TSharedRef<FPropertyPath> FPropertyPath::TrimPath(const int32 AmountToTrim) const
```

AST · строки 115–127

```
117 Объявляет — TSharedRef< FPropertyPath > NewPath = MakeShareable( new FPropertyPath() );
119 Записывает в NewPath->Properties значение Properties
121 Цикл — for (int Count = 0; Count < AmountToTrim; Count++)
123   Вызывает NewPath->Properties.Pop()
126 Возвращает NewPath
```

<a id="sym-1084394"></a>

## FPropertyPath::TrimRoot

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 129 · function

```
TSharedRef<FPropertyPath> FPropertyPath::TrimRoot(const int32 AmountToTrim) const
```

AST · строки 129–139

```
131 Объявляет — TSharedRef< FPropertyPath > NewPath = MakeShareable( new FPropertyPath() );
133 Цикл — for (int Count = AmountToTrim; Count < Properties.Num(); Count++)
135   Вызывает NewPath->Properties.Add( Properties[ Count ] )
138 Возвращает NewPath
```

<a id="sym-1084395"></a>

## FPropertyPath::ToString

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 141 · function

```
FString FPropertyPath::ToString(const TCHAR * Separator=TEXT ("->")) const
```

AST · строки 141–167

```
143 Объявляет — FString NewDisplayName;
144 Объявляет — bool FirstAddition = true;
145 Цикл — for (int PropertyIndex = 0; PropertyIndex < Properties.Num(); PropertyIndex++)
147   Объявляет — const FPropertyInfo& PropInfo = Properties[ PropertyIndex ];
148   Если ( !(PropInfo.Property->IsA( FArrayProperty::StaticClass() ) && PropertyIndex != Properties.Num() - 1 ) )
150     Если ( !FirstAddition )
152       Обновляет NewDisplayName операцией += с Separator
155     Обновляет NewDisplayName операцией += с PropInfo.Property->GetFName().ToString()
157     Если ( PropInfo.ArrayIndex != INDEX_NONE )
159       Обновляет NewDisplayName операцией += с FString::Printf( TEXT( "[%d]" ), PropInfo.ArrayIndex )
162     Записывает в FirstAddition значение false
166 Возвращает NewDisplayName
```

<a id="sym-1084396"></a>

## FPropertyPath::AddProperty

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 172 · function

```
void FPropertyPath::AddProperty(const FPropertyInfo & InProperty)
```

Передаёт управление Properties.Add с аргументами  InProperty . Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает Properties.Add( InProperty )
```

<a id="sym-1084397"></a>

## FPropertyPath::AreEqual

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 178 · function

```
bool FPropertyPath::AreEqual(const TSharedRef<FPropertyPath> & PathLhs,const TSharedRef<FPropertyPath> & PathRhs)
```

AST · строки 178–205

```
180 Объявляет — bool Result = false;
182 Если ( PathLhs->GetNumProperties() == PathRhs->GetNumProperties() )
184   Объявляет — bool FoundMatch = true;
185   Цикл — for( int Index = PathLhs->GetNumProperties() - 1; Index >= 0; --Index )
187     Объявляет — const FPropertyInfo& LhsPropInfo = PathLhs->GetPropertyInfo( Index );
188     Объявляет — const FPropertyInfo& RhsPropInfo = PathRhs->GetPropertyInfo( Index );
190     Если ( LhsPropInfo.Property != RhsPropInfo.Property || LhsPropInfo.ArrayIndex != RhsPropInfo.ArrayIndex )
193       Записывает в FoundMatch значение false
194       Выходит из ближайшего цикла или switch — break;
198   Если ( FoundMatch )
200     Записывает в Result значение true
204 Возвращает Result
```

<a id="sym-1084398"></a>

## FPropertyPath::ToPropertyPathName

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 208 · prototype

```
TArray<UE::FPropertyPathName> FPropertyPath::ToPropertyPathName() const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081018)

Комментарий исходника

```
Converts this to an array of property path names that are split between objects in the path.
```

<a id="sym-1084399"></a>

## operator ==

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 215 · function

```
bool operator ==(const FPropertyPath & LHS,const FPropertyPath & RHS)
```

AST · строки 215–231

```
217 Если ( LHS.GetNumProperties() != RHS.GetNumProperties() )
219   Возвращает false
222 Цикл — for( int32 i = 0, end = RHS.GetNumProperties(); i != end; ++i )
224   Если ( LHS.GetPropertyInfo(i) != RHS.GetPropertyInfo(i) )
226     Возвращает false
230 Возвращает true
```

<a id="sym-1084400"></a>

## operator !=

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 233 · function

```
bool operator !=(const FPropertyPath & LHS,const FPropertyPath & RHS)
```

AST · строки 233–236

```
235 Возвращает !(LHS == RHS)
```

<a id="sym-1084401"></a>

## GetTypeHash

Source/Editor/PropertyEditor/Public/PropertyPath.h, строка 238 · function

```
uint32 GetTypeHash(FPropertyPath const & Path)
```

AST · строки 238–250

```
241 Объявляет — uint32 Ret = 0;
242 Цикл — for( int32 i = 0, end = Path.GetNumProperties(); i != end; ++i )
244   Если ( Path.GetPropertyInfo(i).Property.IsValid() )
246     Записывает в Ret значение Ret ^ GetTypeHash(Path.GetPropertyInfo(i).Property->GetFName())
249 Возвращает Ret
```

<a id="sym-1084402"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPropertyEditorPermissionList,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1084403"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FPermissionListUpdated,TSoftObjectPtr<const UStruct>,FName)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FPermissionListUpdated,TSoftObjectPtr<const UStruct>,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1084404"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FIsEnabledForPackage,const UPackage *)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsEnabledForPackage,const UPackage *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1084405"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 20 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TOptional<bool>,FCustomDetailTreeNodePermissionDelegate,TSharedRef<FDetailTreeNode> DetailTreeNode)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<bool>,FCustomDetailTreeNodePermissionDelegate,TSharedRef<FDetailTreeNode> DetailTreeNode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1084406"></a>

## FPropertyPermissionList::AddPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 60 · prototype

```
UE_API void FPropertyPermissionList::AddPermissionList(TSoftObjectPtr<const UStruct> Struct,const FNamePermissionList & PermissionList,const EPropertyPermissionListRules Rules=EPropertyPermissionListRules::UseExistingPermissionList)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081029)

Комментарий исходника

```
Add a set of rules for a specific base UStruct to determine which properties are visible in all details panels
```

<a id="sym-1084407"></a>

## FPropertyPermissionList::AddPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 62 · prototype

```
UE_API void FPropertyPermissionList::AddPermissionList(TSoftObjectPtr<const UStruct> Struct,const FNamePermissionList & PermissionList,const EPropertyPermissionListRules Rules,const TConstArrayView<FName> InAdditionalOwnerNames)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081028)

Комментарий исходника

```
Add a set of rules for a specific base UStruct to determine which properties are visible in all details panels
```

<a id="sym-1084408"></a>

## FPropertyPermissionList::RemovePermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 64 · prototype

```
UE_API void FPropertyPermissionList::RemovePermissionList(TSoftObjectPtr<const UStruct> Struct)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081030)

Комментарий исходника

```
Remove a set of rules for a specific base UStruct to determine which properties are visible in all details panels
```

<a id="sym-1084409"></a>

## FPropertyPermissionList::ClearPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 66 · prototype

```
UE_API void FPropertyPermissionList::ClearPermissionList()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081031)

Комментарий исходника

```
Remove all rules
```

<a id="sym-1084410"></a>

## FPropertyPermissionList::UnregisterOwner

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 69 · prototype

```
UE_API void FPropertyPermissionList::UnregisterOwner(const FName Owner)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081032)

Комментарий исходника

```
Unregister an owner from all permission lists currently stored
```

<a id="sym-1084411"></a>

## FPropertyPermissionList::AddToAllowList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 72 · prototype

```
UE_API void FPropertyPermissionList::AddToAllowList(TSoftObjectPtr<const UStruct> Struct,const FName PropertyName,const FName Owner)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081033)

Комментарий исходника

```
Add a specific property to a UStruct's AllowList
```

<a id="sym-1084412"></a>

## FPropertyPermissionList::AddToAllowList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 74 · prototype

```
UE_API void FPropertyPermissionList::AddToAllowList(TSoftObjectPtr<const UStruct> Struct,const TArray<FName> & PropertyNames,const FName Owner)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081034)

Комментарий исходника

```
Add a list of properties to a UStruct's AllowList
```

<a id="sym-1084413"></a>

## FPropertyPermissionList::RemoveFromAllowList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 76 · prototype

```
UE_API void FPropertyPermissionList::RemoveFromAllowList(TSoftObjectPtr<const UStruct> Struct,const FName PropertyName,const FName Owner)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081035)

Комментарий исходника

```
Remove a specific property from a UStruct's AllowList
```

<a id="sym-1084414"></a>

## FPropertyPermissionList::AddToDenyList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 78 · prototype

```
UE_API void FPropertyPermissionList::AddToDenyList(TSoftObjectPtr<const UStruct> Struct,const FName PropertyName,const FName Owner)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081036)

Комментарий исходника

```
Add a specific property to a UStruct's DenyList
```

<a id="sym-1084415"></a>

## FPropertyPermissionList::RemoveFromDenyList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 80 · prototype

```
UE_API void FPropertyPermissionList::RemoveFromDenyList(TSoftObjectPtr<const UStruct> Struct,const FName PropertyName,const FName Owner)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081037)

Комментарий исходника

```
Remove a specific property from a UStruct's DenyList
```

<a id="sym-1084416"></a>

## FPropertyPermissionList::RegisterCustomDetailsTreeNodePermissionDelegate

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 82 · prototype

```
UE_API void FPropertyPermissionList::RegisterCustomDetailsTreeNodePermissionDelegate(TSoftObjectPtr<const UStruct> Struct,FCustomDetailTreeNodePermissionDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081038)

Комментарий исходника

```
Registers a delegate that is capable of handling more advanced use cases, such as details panel rows whose identifiers are created dynamically.
```

<a id="sym-1084417"></a>

## FPropertyPermissionList::UnregisterCustomDetailsTreeNodePermissionDelegate

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 83 · prototype

```
UE_API void FPropertyPermissionList::UnregisterCustomDetailsTreeNodePermissionDelegate(TSoftObjectPtr<const UStruct> Struct)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081039)

<a id="sym-1084418"></a>

## FPropertyPermissionList::IsEnabled

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 92 · function

```
bool FPropertyPermissionList::IsEnabled() const
```

AST · строки 92–92

```
92 Возвращает EnablePermissionList.IsBound() && EnablePermissionList.Execute()
```

<a id="sym-1084419"></a>

## FPropertyPermissionList::SetEnabled

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 101 · prototype

```
UE_API void FPropertyPermissionList::SetEnabled(bool bEnable,bool bAnnounce=true)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081040)

Комментарий исходника

```
Turn on or off the property PermissionList. DoesPropertyPassFilter will always return true if disabled.
Optionally the change can be announced through a broadcast, which is typically recommended, but may not be needed
if the permission list is only temporary enabled, e.g. during saving.

Under the hood, it will be a delegate that will always return bEnabled. If a delegate is passed in instead, that
delegate is called to return dynamically whether the filter is enabled or not.
```

<a id="sym-1084420"></a>

## FPropertyPermissionList::SetEnabled

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 102 · prototype

```
UE_API void FPropertyPermissionList::SetEnabled(const FDelegateEnablePathFilter & bEnable,bool bAnnounce=true)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081042)

<a id="sym-1084421"></a>

## FPropertyPermissionList::HasFiltering

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 105 · prototype

```
UE_API bool FPropertyPermissionList::HasFiltering(const UStruct * ObjectStruct) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081044)

Комментарий исходника

```
Checks if the provided struct has any entries in the allow, deny and deny all lists and returns true in that case.
```

<a id="sym-1084422"></a>

## FPropertyPermissionList::DoesPropertyPassFilter

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 111 · prototype

```
UE_API bool FPropertyPermissionList::DoesPropertyPassFilter(const UStruct * ObjectStruct,FName PropertyName) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081045)

Комментарий исходника

```
Checks if a property passes the PermissionList/DenyList filtering specified by PropertyPermissionLists
This should be relatively fast as it maintains a flattened cache of all inherited PermissionLists for every UStruct (which is generated lazily).
```

<a id="sym-1084423"></a>

## FPropertyPermissionList::DoesDetailTreeNodePassFilter

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 114 · prototype

```
UE_API bool FPropertyPermissionList::DoesDetailTreeNodePassFilter(const UStruct * ObjectStruct,TSharedRef<FDetailTreeNode> DetailTreeNode)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081046)

Комментарий исходника

```
Checks if a given detail tree node passes the filters. This is more flexible than the above function but should only be considered for advanced use cases,
such as dynamically generated rows from customizations that don't fit the structure of simply checking against an FName.
```

<a id="sym-1084424"></a>

## FPropertyPermissionList::HasSpecificList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 117 · prototype

```
UE_API bool FPropertyPermissionList::HasSpecificList(const UStruct * ObjectStruct) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081050)

<a id="sym-1084425"></a>

## FPropertyPermissionList::IsSpecificPropertyAllowListed

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 120 · prototype

```
UE_API bool FPropertyPermissionList::IsSpecificPropertyAllowListed(const UStruct * ObjectStruct,FName PropertyName) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081051)

Комментарий исходника

```
Check whether a property exists on the PermissionList for a specific Struct - this will return false if the property is AllowListed on a parent Struct
```

<a id="sym-1084426"></a>

## FPropertyPermissionList::IsSpecificPropertyDenyListed

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 122 · prototype

```
UE_API bool FPropertyPermissionList::IsSpecificPropertyDenyListed(const UStruct * ObjectStruct,FName PropertyName) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081052)

Комментарий исходника

```
Check whether a property exists on the DenyList for a specific Struct - this will return false if the property is DenyListed on a parent Struct
```

<a id="sym-1084427"></a>

## FPropertyPermissionList::GetRawPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 125 · function

```
const TMap<TSoftObjectPtr<const UStruct>,FPropertyPermissionListEntry> & FPropertyPermissionList::GetRawPermissionList() const
```

Границы Ctags · строки 125–125

```
125 Возвращает RawPropertyPermissionList
```

<a id="sym-1084428"></a>

## FPropertyPermissionList::ClearCache

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 128 · prototype

```
UE_API void FPropertyPermissionList::ClearCache()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081043)

Комментарий исходника

```
Clear CachedPropertyPermissionList to cause the PermissionListed property list to be regenerated next time it's queried
```

<a id="sym-1084429"></a>

## FPropertyPermissionList::GetCachedPermissionListForStructIfEnabled

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 131 · prototype

```
UE_API TSharedPtr<const FNamePermissionList> FPropertyPermissionList::GetCachedPermissionListForStructIfEnabled(const UStruct * Struct) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081047)

Комментарий исходника

```
Gets a read-only reference to the cached permission list for the given struct, or null if the filtering is disabled. A non-null value will remain valid to read, but the info in it may become stale if this struct is re-cached because its raw rules change.
```

<a id="sym-1084430"></a>

## FPropertyPermissionList::DelegateEnablePathFilter

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 136 · function

```
const FDelegateEnablePathFilter & FPropertyPermissionList::DelegateEnablePathFilter()
```

Границы Ctags · строки 136–136

```
136 Возвращает EnablePermissionList
```

<a id="sym-1084431"></a>

## FPropertyPermissionList::FPropertyPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 139 · prototype

```
UE_API FPropertyPermissionList::FPropertyPermissionList()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081022)

<a id="sym-1084432"></a>

## FPropertyPermissionList::~FPropertyPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 140 · prototype

```
UE_API FPropertyPermissionList::~FPropertyPermissionList()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081023)

<a id="sym-1084433"></a>

## FPropertyPermissionList::Tick

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 143 · prototype

```
bool FPropertyPermissionList::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081024)

<a id="sym-1084434"></a>

## FPropertyPermissionList::OnObjectPostCDOCompiled

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 144 · prototype

```
void FPropertyPermissionList::OnObjectPostCDOCompiled(UObject * CDO,const FObjectPostCDOCompiledContext & Context)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081025)

<a id="sym-1084435"></a>

## FPropertyPermissionList::ClearCacheAndQueueBroadcast_NoLock

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 147 · prototype

```
void FPropertyPermissionList::ClearCacheAndQueueBroadcast_NoLock(TSoftObjectPtr<const UStruct> ObjectStruct=nullptr,FName OwnerName=NAME_None)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081026)

Комментарий исходника

```
Reset the cache and queue a broadcast. You must hold a write lock on PermissionListRW before calling this function!
```

<a id="sym-1084436"></a>

## FPropertyPermissionList::ClearCacheForClass_NoLock

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 150 · prototype

```
void FPropertyPermissionList::ClearCacheForClass_NoLock(const UClass * Class)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081027)

Комментарий исходника

```
Clear the given class (and any derived classes) from the cache. You must hold a write lock on PermissionListRW before calling this function!
```

<a id="sym-1084437"></a>

## FPropertyPermissionList::FCachedPermissionList::FCachedPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 173 · function

```
FPropertyPermissionList::FCachedPermissionList::FCachedPermissionList(FNamePermissionList && InPermissionList,EPropertyPermissionListRules InRules)
```

AST · строки 173–177

```
174 Инициализирует — : PermissionList(MakeShared<FNamePermissionList>(MoveTemp(InPermissionList))) , Rules(InRules)
176 Пустое тело функции.
```

<a id="sym-1084438"></a>

## FPropertyPermissionList::GetCachedPermissionListEntryForStruct

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 189 · prototype

```
TSharedRef<const FCachedPermissionList> FPropertyPermissionList::GetCachedPermissionListEntryForStruct(const UStruct * Struct) const
```

Комментарий исходника

```
Get or create the cached PermissionList for a specific UStruct
```

<a id="sym-1084439"></a>

## FPropertyEditorPermissionList::Get

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 195 · prototype

```
UE_API FPropertyEditorPermissionList & FPropertyEditorPermissionList::Get()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081053)

<a id="sym-1084440"></a>

## FPropertyEditorPermissionList::ShouldShowMenuEntries

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 198 · function

```
bool FPropertyEditorPermissionList::ShouldShowMenuEntries() const
```

AST · строки 198–198

```
198 Возвращает bShouldShowMenuEntries
```

<a id="sym-1084441"></a>

## FPropertyEditorPermissionList::SetShouldShowMenuEntries

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 200 · function

```
void FPropertyEditorPermissionList::SetShouldShowMenuEntries(bool bShow)
```

Выполняет присваивание bShouldShowMenuEntries из bShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–200

```
200 Записывает в bShouldShowMenuEntries значение bShow
```

<a id="sym-1084442"></a>

## FPropertyEditorPermissionList::SetIsEnabledForPackageDelegate

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 202 · function

```
void FPropertyEditorPermissionList::SetIsEnabledForPackageDelegate(const FIsEnabledForPackage & InIsEnabledForPackage)
```

Выполняет присваивание IsEnabledForPackageDelegate из InIsEnabledForPackage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–202

```
202 Записывает в IsEnabledForPackageDelegate значение InIsEnabledForPackage
```

<a id="sym-1084443"></a>

## FPropertyEditorPermissionList::IsEnabledForPackage

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 204 · prototype

```
UE_API bool FPropertyEditorPermissionList::IsEnabledForPackage(const UPackage * Package) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081054)

Комментарий исходника

```
A special call to disable the filter for a specific blueprint, if the IsEnabledForPackageDelegate is set and returns false
```

<a id="sym-1084444"></a>

## FPropertyEditorPermissionList::FPropertyEditorPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 207 · prototype

```
FPropertyEditorPermissionList::FPropertyEditorPermissionList()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084445"></a>

## FPropertyEditorPermissionList::~FPropertyEditorPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 208 · prototype

```
FPropertyEditorPermissionList::~FPropertyEditorPermissionList()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084446"></a>

## FHiddenPropertyPermissionList::Get

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 219 · prototype

```
UE_API FHiddenPropertyPermissionList & FHiddenPropertyPermissionList::Get()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081055)

<a id="sym-1084447"></a>

## FHiddenPropertyPermissionList::FHiddenPropertyPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 221 · prototype

```
FHiddenPropertyPermissionList::FHiddenPropertyPermissionList()
```

Явное объявление · строки 221–221

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084448"></a>

## FHiddenPropertyPermissionList::~FHiddenPropertyPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 222 · prototype

```
FHiddenPropertyPermissionList::~FHiddenPropertyPermissionList()
```

Явное объявление · строки 222–222

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084449"></a>

## FEnumValuePermissionList::AddPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 229 · prototype

```
UE_API void FEnumValuePermissionList::AddPermissionList(TSoftObjectPtr<const UEnum> Enum,const FNamePermissionList & PermissionList)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081056)

Комментарий исходника

```
Add a set of rules for a specific UEnum to determine which values are visible in all details panels
```

<a id="sym-1084450"></a>

## FEnumValuePermissionList::RemovePermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 231 · prototype

```
UE_API void FEnumValuePermissionList::RemovePermissionList(TSoftObjectPtr<const UEnum> Enum)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081057)

Комментарий исходника

```
Remove a set of rules for a specific UEnum to determine which values are visible in all details panels
```

<a id="sym-1084451"></a>

## FEnumValuePermissionList::ClearPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 233 · prototype

```
UE_API void FEnumValuePermissionList::ClearPermissionList()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081058)

Комментарий исходника

```
Remove all rules
```

<a id="sym-1084452"></a>

## FEnumValuePermissionList::DoesEnumValuePassFilter

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 236 · prototype

```
UE_API bool FEnumValuePermissionList::DoesEnumValuePassFilter(const UEnum * Enum,FName ValueName) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081059)

Комментарий исходника

```
Check whether the specified value is permitted for the provided UEnum
```

<a id="sym-1084453"></a>

## FEnumValuePermissionList::HasFiltering

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 239 · prototype

```
UE_API bool FEnumValuePermissionList::HasFiltering(const UEnum * Enum) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081060)

Комментарий исходника

```
Checks if the provided enum has any entries in the permission list and returns true in that case.
```

<a id="sym-1084454"></a>

## FEnumValuePermissionList::IsEnabled

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 242 · function

```
bool FEnumValuePermissionList::IsEnabled() const
```

AST · строки 242–242

```
242 Возвращает bEnablePermissionList
```

<a id="sym-1084455"></a>

## FEnumValuePermissionList::SetEnabled

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 244 · function

```
void FEnumValuePermissionList::SetEnabled(bool bEnable)
```

Выполняет присваивание bEnablePermissionList из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–244

```
244 Записывает в bEnablePermissionList значение bEnable
```

<a id="sym-1084456"></a>

## FEnumValuePermissionList::GetRawPermissionList

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 247 · function

```
const TMap<TSoftObjectPtr<const UEnum>,FNamePermissionList> & FEnumValuePermissionList::GetRawPermissionList() const
```

Границы Ctags · строки 247–247

```
247 Возвращает PermissionList
```

<a id="sym-1084457"></a>

## FEnumValuePermissionList::Get

Source/Editor/PropertyEditor/Public/PropertyPermissionList.h, строка 249 · prototype

```
UE_API FEnumValuePermissionList & FEnumValuePermissionList::Get()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081061)

<a id="sym-1084458"></a>

## FPropertyRestriction::FPropertyRestriction

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 18 · function

```
FPropertyRestriction::FPropertyRestriction(const FText & InReason)
```

AST · строки 18–21

```
19 Инициализирует — : Reason(InReason)
20 Пустое тело функции.
```

<a id="sym-1084459"></a>

## FPropertyRestriction::GetReason

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 23 · function

```
const FText & FPropertyRestriction::GetReason() const
```

Границы Ctags · строки 23–23

```
23 Возвращает Reason
```

<a id="sym-1084460"></a>

## FPropertyRestriction::IsValueHidden

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 25 · prototype

```
UE_API bool FPropertyRestriction::IsValueHidden(const FString & Value) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081062)

<a id="sym-1084461"></a>

## FPropertyRestriction::IsValueDisabled

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 26 · prototype

```
UE_API bool FPropertyRestriction::IsValueDisabled(const FString & Value) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081063)

<a id="sym-1084462"></a>

## FPropertyRestriction::AddHiddenValue

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 27 · prototype

```
UE_API void FPropertyRestriction::AddHiddenValue(FString Value)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081064)

<a id="sym-1084463"></a>

## FPropertyRestriction::AddDisabledValue

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 28 · prototype

```
UE_API void FPropertyRestriction::AddDisabledValue(FString Value)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081065)

<a id="sym-1084464"></a>

## FPropertyRestriction::AddClassFilter

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 29 · prototype

```
UE_API void FPropertyRestriction::AddClassFilter(TSharedRef<IClassViewerFilter> ClassFilter)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081066)

<a id="sym-1084465"></a>

## FPropertyRestriction::RemoveHiddenValue

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 31 · prototype

```
UE_API void FPropertyRestriction::RemoveHiddenValue(FString Value)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081067)

<a id="sym-1084466"></a>

## FPropertyRestriction::RemoveDisabledValue

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 32 · prototype

```
UE_API void FPropertyRestriction::RemoveDisabledValue(FString Value)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081068)

<a id="sym-1084467"></a>

## FPropertyRestriction::RemoveClassFilter

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 33 · prototype

```
UE_API void FPropertyRestriction::RemoveClassFilter(TSharedRef<IClassViewerFilter> ClassFilter)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081069)

<a id="sym-1084468"></a>

## FPropertyRestriction::RemoveAll

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 34 · prototype

```
UE_API void FPropertyRestriction::RemoveAll()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081070)

<a id="sym-1084469"></a>

## FPropertyRestriction::GetHiddenValuesIterator

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 36 · function

```
TArray<FString>::TConstIterator FPropertyRestriction::GetHiddenValuesIterator() const
```

Возвращает результат HiddenValues.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает HiddenValues.CreateConstIterator()
```

<a id="sym-1084470"></a>

## FPropertyRestriction::GetDisabledValuesIterator

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 41 · function

```
TArray<FString>::TConstIterator FPropertyRestriction::GetDisabledValuesIterator() const
```

Возвращает результат DisabledValues.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает DisabledValues.CreateConstIterator()
```

<a id="sym-1084471"></a>

## FPropertyRestriction::GeClassViewFilterIterator

Source/Editor/PropertyEditor/Public/PropertyRestriction.h, строка 46 · function

```
TArray<TSharedRef<IClassViewerFilter>>::TConstIterator FPropertyRestriction::GeClassViewFilterIterator() const
```

Возвращает результат ClassViewFilter.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает ClassViewFilter.CreateConstIterator()
```

<a id="sym-1084472"></a>

## SDetailsSplitter::FSlot::FSlot

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 22 · prototype

```
SDetailsSplitter::FSlot::FSlot()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084473"></a>

## SDetailsSplitter::Slot

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 40 · prototype

```
UE_API FSlot::FSlotArguments SDetailsSplitter::Slot()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081460)

<a id="sym-1084474"></a>

## SDetailsSplitter::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 42 · function

```
SDetailsSplitter::SLATE_BEGIN_ARGS(SDetailsSplitter)
```

AST · строки 42–43

```
43 Пустое тело функции.
```

<a id="sym-1084475"></a>

## SDetailsSplitter::SLATE_EVENT

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 44 · prototype

```
SDetailsSplitter::SLATE_EVENT(FRowHighlightColor,RowHighlightColor)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1084476"></a>

## SDetailsSplitter::OnPaint

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 51 · prototype

```
UE_API int32 SDetailsSplitter::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081461)

<a id="sym-1084477"></a>

## SDetailsSplitter::OnMouseMove

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 55 · prototype

```
UE_API FReply SDetailsSplitter::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081463)

<a id="sym-1084478"></a>

## SDetailsSplitter::OnMouseLeave

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 56 · prototype

```
UE_API void SDetailsSplitter::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081465)

<a id="sym-1084479"></a>

## SDetailsSplitter::OnMouseButtonDown

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 57 · prototype

```
UE_API FReply SDetailsSplitter::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081466)

<a id="sym-1084480"></a>

## SDetailsSplitter::AddSlot

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 59 · prototype

```
UE_API void SDetailsSplitter::AddSlot(const FSlot::FSlotArguments & SlotArgs,int32 Index=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081453)

<a id="sym-1084481"></a>

## SDetailsSplitter::GetPanel

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 60 · prototype

```
UE_API FPanel & SDetailsSplitter::GetPanel(int32 Index)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081455)

<a id="sym-1084482"></a>

## SDetailsSplitter::SetRowHighlightColorDelegate

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 62 · prototype

```
UE_API void SDetailsSplitter::SetRowHighlightColorDelegate(const FRowHighlightColor & Delegate)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081459)

<a id="sym-1084483"></a>

## SDetailsSplitter::HighlightFromMergeResults

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 64 · prototype

```
UE_API void SDetailsSplitter::HighlightFromMergeResults(const TMap<FString,TMap<FPropertySoftPath,ETreeDiffResult>> & Highlights)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081457)

Комментарий исходника

```
generate a highlight color delegate that utilizes the merge results to determine the color
```

<a id="sym-1084484"></a>

## SDetailsSplitter::PaintPropertyConnector

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 83 · prototype

```
UE_API void SDetailsSplitter::PaintPropertyConnector(FSlateWindowElementList & OutDrawElements,int32 LayerId,const FSlateRect & LeftPropertyRect,const FSlateRect & RightPropertyRect,const FLinearColor & FillColor,const FLinearColor & OutlineColor) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081467)

<a id="sym-1084485"></a>

## SDetailsSplitter::PaintCopyPropertyButton

Source/Editor/PropertyEditor/Public/SDetailsSplitter.h, строка 86 · prototype

```
UE_API void SDetailsSplitter::PaintCopyPropertyButton(FSlateWindowElementList & OutDrawElements,int32 LayerId,const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType> & DiffNode,const FSlateRect & LeftPropertyRect,const FSlateRect & RightPropertyRect,EPropertyCopyDirection CopyDirection) const
```

[Разбор связанной реализации](symbols-1082.md#sym-1081469)

<a id="sym-1084486"></a>

## SOverridePropertiesWidget::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/SPerQualityLevelPropertiesWidget.h, строка 20 · prototype

```
SOverridePropertiesWidget::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnOverrideAction,FName)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnOverrideAction,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1084487"></a>

## SOverridePropertiesWidget::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Public/SPerQualityLevelPropertiesWidget.h, строка 22 · function

```
SOverridePropertiesWidget::SLATE_BEGIN_ARGS(SOverridePropertiesWidget)
```

AST · строки 22–24

```
23 Инициализирует — : _OnGenerateWidget()
24 Пустое тело функции.
```

<a id="sym-1084488"></a>

## SOverridePropertiesWidget::SLATE_EVENT

Source/Editor/PropertyEditor/Public/SPerQualityLevelPropertiesWidget.h, строка 26 · prototype

```
SOverridePropertiesWidget::SLATE_EVENT(FOnGenerateWidget,OnGenerateWidget)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1084489"></a>

## SOverridePropertiesWidget::ConstructChildren

Source/Editor/PropertyEditor/Public/SPerQualityLevelPropertiesWidget.h, строка 42 · prototype

```
void SOverridePropertiesWidget::ConstructChildren()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084490"></a>

## SOverridePropertiesWidget::MakeOverrideWidget

Source/Editor/PropertyEditor/Public/SPerQualityLevelPropertiesWidget.h, строка 44 · prototype

```
UE_API TSharedRef<SWidget> SOverridePropertiesWidget::MakeOverrideWidget(FName InName,FText InDisplayText,const TArray<FName> & InEntries,FMenuBuilder & InAddMenuBuilder)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081913)

<a id="sym-1084491"></a>

## SOverridePropertiesWidget::AddEntry

Source/Editor/PropertyEditor/Public/SPerQualityLevelPropertiesWidget.h, строка 46 · prototype

```
UE_API void SOverridePropertiesWidget::AddEntry(FName EntryName)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081916)

<a id="sym-1084492"></a>

## SOverridePropertiesWidget::RemoveEntry

Source/Editor/PropertyEditor/Public/SPerQualityLevelPropertiesWidget.h, строка 48 · prototype

```
UE_API FReply SOverridePropertiesWidget::RemoveEntry(FName EntryName)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081912)

<a id="sym-1084493"></a>

## SOverridePropertiesWidget::AddEntryToMenu

Source/Editor/PropertyEditor/Public/SPerQualityLevelPropertiesWidget.h, строка 50 · prototype

```
UE_API void SOverridePropertiesWidget::AddEntryToMenu(const FName & EntryName,const FTextFormat Format,FMenuBuilder & AddEntryMenuBuilder)
```

[Разбор связанной реализации](symbols-1082.md#sym-1081915)

<a id="sym-1084494"></a>

## SPerQualityLevelPropertiesWidget::Construct

Source/Editor/PropertyEditor/Public/SPerQualityLevelPropertiesWidget.h, строка 69 · prototype

```
UE_API void SPerQualityLevelPropertiesWidget::Construct(const typename SPerQualityLevelPropertiesWidget::FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1084495"></a>

## SPerQualityLevelPropertiesWidget::ConstructChildren

Source/Editor/PropertyEditor/Public/SPerQualityLevelPropertiesWidget.h, строка 72 · prototype

```
UE_API void SPerQualityLevelPropertiesWidget::ConstructChildren()
```

[Разбор связанной реализации](symbols-1082.md#sym-1081918)

<a id="sym-1084496"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/PropertyEditor/Public/SResetToDefaultMenu.h, строка 23 · prototype

```
DECLARE_DELEGATE_RetVal(FText,FOnGetResetToDefaultText)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnGetResetToDefaultText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1084497"></a>

## SResetToDefaultMenu::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Public/SResetToDefaultMenu.h, строка 33 · function

```
SResetToDefaultMenu::SLATE_BEGIN_ARGS(SResetToDefaultMenu)
```

AST · строки 33–36

```
34 Инициализирует — : _VisibilityWhenDefault( EVisibility::Hidden ) , _DiffersFromDefault( false )
36 Пустое тело функции.
```

<a id="sym-1084498"></a>

## SResetToDefaultMenu::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Public/SResetToDefaultMenu.h, строка 41 · prototype

```
SResetToDefaultMenu::SLATE_ARGUMENT(EVisibility,VisibilityWhenDefault)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The visibility of this widget when the value is default 
and the reset to default option does need to be shown
```

<a id="sym-1084499"></a>

## SResetToDefaultMenu::AddProperty

Source/Editor/PropertyEditor/Public/SResetToDefaultMenu.h, строка 63 · prototype

```
UE_API void SResetToDefaultMenu::AddProperty(TSharedRef<class IPropertyHandle> InProperty)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082041)

Комментарий исходника

```
Adds a new property to the menu that is displayed when a user clicks the reset to default button

@param InProperty	The property handle to display
```

<a id="sym-1084500"></a>

## SResetToDefaultMenu::Tick

Source/Editor/PropertyEditor/Public/SResetToDefaultMenu.h, строка 66 · prototype

```
UE_API void SResetToDefaultMenu::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082043)

<a id="sym-1084501"></a>

## SResetToDefaultMenu::GetResetToDefaultVisibility

Source/Editor/PropertyEditor/Public/SResetToDefaultMenu.h, строка 71 · prototype

```
UE_API EVisibility SResetToDefaultMenu::GetResetToDefaultVisibility() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082044)

Комментарий исходника

```
@return The visibility of the reset to default widget
```

<a id="sym-1084502"></a>

## SResetToDefaultMenu::OnGenerateResetToDefaultMenuContent

Source/Editor/PropertyEditor/Public/SResetToDefaultMenu.h, строка 76 · prototype

```
UE_API TSharedRef<class SWidget> SResetToDefaultMenu::OnGenerateResetToDefaultMenuContent()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082045)

Комментарий исходника

```
Called when the menu is open to regenerate the default menu content
```

<a id="sym-1084503"></a>

## SResetToDefaultMenu::ResetToDefault

Source/Editor/PropertyEditor/Public/SResetToDefaultMenu.h, строка 81 · prototype

```
UE_API void SResetToDefaultMenu::ResetToDefault()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082046)

Комментарий исходника

```
Resets property to default, only used when our property handle is not valid.
```

<a id="sym-1084504"></a>

## SResetToDefaultMenu::ResetAllToDefault

Source/Editor/PropertyEditor/Public/SResetToDefaultMenu.h, строка 86 · prototype

```
UE_API void SResetToDefaultMenu::ResetAllToDefault()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082047)

Комментарий исходника

```
Resets all properties to default
```

<a id="sym-1084505"></a>

## SResetToDefaultPropertyEditor::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Public/SResetToDefaultPropertyEditor.h, строка 25 · function

```
SResetToDefaultPropertyEditor::SLATE_BEGIN_ARGS(SResetToDefaultPropertyEditor)
```

AST · строки 25–27

```
26 Инициализирует — : _NonVisibleState( EVisibility::Hidden )
27 Пустое тело функции.
```

<a id="sym-1084506"></a>

## SResetToDefaultPropertyEditor::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Public/SResetToDefaultPropertyEditor.h, строка 28 · prototype

```
SResetToDefaultPropertyEditor::SLATE_ARGUMENT(EVisibility,NonVisibleState)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1084507"></a>

## SResetToDefaultPropertyEditor::Construct

Source/Editor/PropertyEditor/Public/SResetToDefaultPropertyEditor.h, строка 34 · prototype

```
UE_API void SResetToDefaultPropertyEditor::Construct(const FArguments & InArgs,const TSharedPtr<class IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082927)

<a id="sym-1084508"></a>

## SResetToDefaultPropertyEditor::GetResetToolTip

Source/Editor/PropertyEditor/Public/SResetToDefaultPropertyEditor.h, строка 37 · prototype

```
UE_API FText SResetToDefaultPropertyEditor::GetResetToolTip() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082929)

<a id="sym-1084509"></a>

## SResetToDefaultPropertyEditor::GetDiffersFromDefaultAsVisibility

Source/Editor/PropertyEditor/Public/SResetToDefaultPropertyEditor.h, строка 39 · prototype

```
UE_API EVisibility SResetToDefaultPropertyEditor::GetDiffersFromDefaultAsVisibility() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082932)

<a id="sym-1084510"></a>

## SResetToDefaultPropertyEditor::Tick

Source/Editor/PropertyEditor/Public/SResetToDefaultPropertyEditor.h, строка 41 · prototype

```
UE_API void SResetToDefaultPropertyEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082928)

<a id="sym-1084511"></a>

## SResetToDefaultPropertyEditor::OnResetClicked

Source/Editor/PropertyEditor/Public/SResetToDefaultPropertyEditor.h, строка 43 · prototype

```
UE_API FReply SResetToDefaultPropertyEditor::OnResetClicked()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082930)

<a id="sym-1084512"></a>

## SResetToDefaultPropertyEditor::UpdateDiffersFromDefaultState

Source/Editor/PropertyEditor/Public/SResetToDefaultPropertyEditor.h, строка 45 · prototype

```
UE_API void SResetToDefaultPropertyEditor::UpdateDiffersFromDefaultState()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082931)

<a id="sym-1084513"></a>

## SStandaloneCustomizedValueWidget::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Public/SStandaloneCustomizedValueWidget.h, строка 22 · function

```
SStandaloneCustomizedValueWidget::SLATE_BEGIN_ARGS(SStandaloneCustomizedValueWidget)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-1084514"></a>

## SStandaloneCustomizedValueWidget::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Public/SStandaloneCustomizedValueWidget.h, строка 25 · prototype

```
SStandaloneCustomizedValueWidget::SLATE_ARGUMENT(TSharedPtr<FDetailCategoryImpl>,ParentCategory)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Optional Parent Detail Category, useful to access Thumbnail Pool.
```

<a id="sym-1084515"></a>

## SStandaloneCustomizedValueWidget::GetThumbnailPool

Source/Editor/PropertyEditor/Public/SStandaloneCustomizedValueWidget.h, строка 31 · prototype

```
UE_API TSharedPtr<FAssetThumbnailPool> SStandaloneCustomizedValueWidget::GetThumbnailPool() const
```

[Разбор связанной реализации](symbols-1083.md#sym-1082088)

<a id="sym-1084516"></a>

## FCategoryMenuComboButtonBuilder::FCategoryMenuComboButtonBuilder

Source/Editor/PropertyEditor/Public/UserInterface/Categories/CategoryMenuComboButtonBuilder.h, строка 27 · prototype

```
FCategoryMenuComboButtonBuilder::FCategoryMenuComboButtonBuilder(TSharedRef<FDetailsDisplayManager> InDetailsDisplayManager)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082282)

Комментарий исходника

```
The constructor, which takes a @code TSharedRef<FDetailsDisplayManager> @endcode to initialize
the Details Display Manager
```

<a id="sym-1084517"></a>

## FCategoryMenuComboButtonBuilder::Set_OnGetContent

Source/Editor/PropertyEditor/Public/UserInterface/Categories/CategoryMenuComboButtonBuilder.h, строка 32 · prototype

```
FCategoryMenuComboButtonBuilder & FCategoryMenuComboButtonBuilder::Set_OnGetContent(FOnGetContent InOnGetContent)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082283)

Комментарий исходника

```
Set the OnGetContent for the menu that this button is responsible for
```

<a id="sym-1084518"></a>

## FCategoryMenuComboButtonBuilder::Bind_IsVisible

Source/Editor/PropertyEditor/Public/UserInterface/Categories/CategoryMenuComboButtonBuilder.h, строка 37 · prototype

```
FCategoryMenuComboButtonBuilder & FCategoryMenuComboButtonBuilder::Bind_IsVisible(TAttribute<EVisibility> InIsVisible)
```

[Разбор связанной реализации](symbols-1083.md#sym-1082284)

Комментарий исходника

```
Set the IsVisible delegate for the menu that this button is responsible for
```

<a id="sym-1084519"></a>

## FCategoryMenuComboButtonBuilder::GenerateWidget

Source/Editor/PropertyEditor/Public/UserInterface/Categories/CategoryMenuComboButtonBuilder.h, строка 40 · prototype

```
TSharedPtr<SWidget> FCategoryMenuComboButtonBuilder::GenerateWidget()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082285)

Комментарий исходника

```
Implements the generation of the Category Menu button SWidget
```

<a id="sym-1084520"></a>

## FCategoryMenuComboButtonBuilder::operator *

Source/Editor/PropertyEditor/Public/UserInterface/Categories/CategoryMenuComboButtonBuilder.h, строка 50 · prototype

```
TSharedRef<SWidget> FCategoryMenuComboButtonBuilder::operator *()
```

[Разбор связанной реализации](symbols-1083.md#sym-1082286)

Комментарий исходника

```
Converts this into the SWidget it builds
```

<a id="sym-1084521"></a>

## FOverridesComboButtonBuilder::FOverridesComboButtonBuilder

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/OverridesComboButtonBuilder.h, строка 36 · prototype

```
FOverridesComboButtonBuilder::FOverridesComboButtonBuilder(TSharedRef<FDetailsDisplayManager> InDetailsDisplayManager,bool bInIsCategoryOverridesComboButton,TWeakObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083126)

Комментарий исходника

```
The constructor, which takes a @code TSharedRef<FDetailsDisplayManager> @endcode to initialize
the Details Display Manager

@param InDetailsDisplayManager the FDetailsDisplayManager which manages the details display
@param bInIsCategoryOverridesComboButton if true, this FOverridesComboButtonBuilder is for a Category rather
than a property row
```

<a id="sym-1084522"></a>

## FOverridesComboButtonBuilder::Set_OnGetContent

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/OverridesComboButtonBuilder.h, строка 44 · prototype

```
FOverridesComboButtonBuilder & FOverridesComboButtonBuilder::Set_OnGetContent(FOnGetContent InOnGetContent)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083127)

Комментарий исходника

```
Set the OnGetContent for the menu that this button is responsible for
```

<a id="sym-1084523"></a>

## FOverridesComboButtonBuilder::SetEditPropertyChain

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/OverridesComboButtonBuilder.h, строка 49 · prototype

```
void FOverridesComboButtonBuilder::SetEditPropertyChain(TSharedRef<FEditPropertyChain> & InEditPropertyChain)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083131)

Комментарий исходника

```
Sets the FEditPropertyChain for this FOverridesComboButtonBuilder
```

<a id="sym-1084524"></a>

## FOverridesComboButtonBuilder::GetEditPropertyChain

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/OverridesComboButtonBuilder.h, строка 54 · prototype

```
TSharedPtr<FEditPropertyChain> FOverridesComboButtonBuilder::GetEditPropertyChain() const
```

[Разбор связанной реализации](symbols-1084.md#sym-1083132)

Комментарий исходника

```
Gets the FEditPropertyChain for this FOverridesComboButtonBuilder
```

<a id="sym-1084525"></a>

## FOverridesComboButtonBuilder::GenerateWidget

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/OverridesComboButtonBuilder.h, строка 59 · prototype

```
TSharedPtr<SWidget> FOverridesComboButtonBuilder::GenerateWidget()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083128)

Комментарий исходника

```
Implements the generation of the Category Menu button SWidget
```

<a id="sym-1084526"></a>

## FOverridesComboButtonBuilder::operator *

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/OverridesComboButtonBuilder.h, строка 69 · prototype

```
TSharedRef<SWidget> FOverridesComboButtonBuilder::operator *()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083129)

Комментарий исходника

```
Converts this into the SWidget it builds
```

<a id="sym-1084527"></a>

## FPropertyUpdatedWidgetBuilder::DECLARE_DELEGATE

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/PropertyUpdatedWidgetBuilder.h, строка 13 · prototype

```
FPropertyUpdatedWidgetBuilder::DECLARE_DELEGATE(FResetToDefault)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FResetToDefault). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1084528"></a>

## FPropertyUpdatedWidgetBuilder::FPropertyUpdatedWidgetBuilder

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/PropertyUpdatedWidgetBuilder.h, строка 18 · prototype

```
FPropertyUpdatedWidgetBuilder::FPropertyUpdatedWidgetBuilder()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083133)

Комментарий исходника

```
default constructor
```

<a id="sym-1084529"></a>

## FPropertyUpdatedWidgetBuilder::Bind_IsVisible

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/PropertyUpdatedWidgetBuilder.h, строка 23 · prototype

```
FPropertyUpdatedWidgetBuilder & FPropertyUpdatedWidgetBuilder::Bind_IsVisible(TAttribute<EVisibility> InIsVisible)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083134)

Комментарий исходника

```
Set the IsVisible delegate for the menu that this button is responsible for
```

<a id="sym-1084530"></a>

## FPropertyUpdatedWidgetBuilder::Set_ResetToDefault

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/PropertyUpdatedWidgetBuilder.h, строка 30 · prototype

```
FPropertyUpdatedWidgetBuilder & FPropertyUpdatedWidgetBuilder::Set_ResetToDefault(FResetToDefault InResetToDefault)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083135)

Комментарий исходника

```
Sets the ResetToDefault delegate

@param InResetToDefault the FResetToDefault delegate to set for this widget builder
```

<a id="sym-1084531"></a>

## FPropertyUpdatedWidgetBuilder::Get_ResetToDefault

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/PropertyUpdatedWidgetBuilder.h, строка 35 · prototype

```
FResetToDefault FPropertyUpdatedWidgetBuilder::Get_ResetToDefault()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083136)

Комментарий исходника

```
returns the ResetToDefault delegate
```

<a id="sym-1084532"></a>

## FPropertyUpdatedWidgetBuilder::Bind_IsRowHovered

Source/Editor/PropertyEditor/Public/UserInterface/Widgets/PropertyUpdatedWidgetBuilder.h, строка 42 · prototype

```
void FPropertyUpdatedWidgetBuilder::Bind_IsRowHovered(TAttribute<bool> InIsRowHoveredAttr)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083137)

Комментарий исходника

```
binds the IsRowHovered Attribute

@param bInIsRowHoveredAttr the attribute which will determine if the row for this property is hovered
```

<a id="sym-1084533"></a>

## FVariablePrecisionNumericInterface::FVariablePrecisionNumericInterface

Source/Editor/PropertyEditor/Public/VariablePrecisionNumericInterface.h, строка 14 · function

```
FVariablePrecisionNumericInterface::FVariablePrecisionNumericInterface()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1084534"></a>

## FVariablePrecisionNumericInterface::ToString

Source/Editor/PropertyEditor/Public/VariablePrecisionNumericInterface.h, строка 17 · function

```
FString FVariablePrecisionNumericInterface::ToString(const float & Value) const
```

AST · строки 17–37

```
24 Объявляет — int32 MaxDigits = 3;
25 Если ((Value / 1000.f) >= 1.f)
26   Записывает в MaxDigits значение 0
27 Иначе
27   Если ((Value / 100.f) >= 1.f)
28     Записывает в MaxDigits значение 1
29   Иначе
29     Если ((Value / 10.f) >= 1.f)
30       Записывает в MaxDigits значение 2
32 Объявляет — const FNumberFormattingOptions NumberFormattingOptions = FNumberFormattingOptions() .SetUseGrouping(false) .SetMinimumFractionalDigits( MaxDigits ) .SetMaximumFractionalDigits( MaxDigits );
36 Возвращает FastDecimalFormat::NumberToString(Value, ExpressionParser::GetLocalizedNumberFormattingRules(), NumberFormattingOptions)
```

<a id="sym-1084535"></a>

## IMPLEMENT_MODULE

Source/Editor/RenderResourceViewer/Private/RenderResourceViewerModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FRenderResourceViewerModule,RenderResourceViewer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1084536"></a>

## FRenderResourceViewerModule::StartupModule

Source/Editor/RenderResourceViewer/Private/RenderResourceViewerModule.cpp, строка 18 · function

```
void FRenderResourceViewerModule::StartupModule()
```

AST · строки 18–25

```
20 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(RenderResourceViewerTabId, FOnSpawnTab::CreateRaw(this, &FRenderResourceViewerModule::CreateTab)) .SetDisplayName(NSLOCTEXT("RenderResourceViewer", "TabTitle", "Render Resource Viewer")) .SetTooltipText(NSLOCTEXT("RenderResourceViewer", "TooltipText", "Open the render resource viewer.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.UserDefinedStruct"))
```

<a id="sym-1084537"></a>

## FRenderResourceViewerModule::ShutdownModule

Source/Editor/RenderResourceViewer/Private/RenderResourceViewerModule.cpp, строка 27 · function

```
void FRenderResourceViewerModule::ShutdownModule()
```

AST · строки 27–33

```
29 Если (FSlateApplication::IsInitialized())
31   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(RenderResourceViewerTabId)
```

<a id="sym-1084538"></a>

## FRenderResourceViewerModule::CreateTab

Source/Editor/RenderResourceViewer/Private/RenderResourceViewerModule.cpp, строка 35 · function

```
TSharedRef<SDockTab> FRenderResourceViewerModule::CreateTab(const FSpawnTabArgs & Args)
```

AST · строки 35–42

```
37 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab).TabRole(ETabRole::NomadTab);
38 Объявляет — TSharedRef<SRenderResourceViewerWidget> WindowRef = SNew(SRenderResourceViewerWidget, DockTab, Args.GetOwnerWindow());
39 Вызывает DockTab->SetContent(WindowRef)
40 Вызывает AssignWindow(WindowRef)
41 Возвращает DockTab
```

<a id="sym-1084539"></a>

## URenderResourceViewerSettings::URenderResourceViewerSettings

Source/Editor/RenderResourceViewer/Private/RenderResourceViewerSettings.cpp, строка 7 · function

```
URenderResourceViewerSettings::URenderResourceViewerSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1084540"></a>

## RenderResourceViewerInternal::GetFormatedSize

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 28 · function

```
FString RenderResourceViewerInternal::GetFormatedSize(uint64 SizeInBytes)
```

AST · строки 28–46

```
30 Объявляет — const uint64 KB = 1024;
31 Объявляет — const uint64 MB = KB * KB;
32 Если (SizeInBytes < KB)
34   Возвращает FString::FromInt(SizeInBytes) + TEXT(" B")
36 Иначе
36   Если (SizeInBytes < MB)
38     Объявляет — uint32 SizeInKB = SizeInBytes / KB;
39     Возвращает FString::FromInt(SizeInKB) + TEXT(" KB")
41   Иначе
43     Объявляет — uint32 SizeInMB = SizeInBytes / MB;
44     Возвращает FString::FromInt(SizeInMB) + TEXT(" MB")
```

<a id="sym-1084541"></a>

## RenderResourceViewerInternal::FResourceInfoRow::SLATE_BEGIN_ARGS

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 50 · function

```
RenderResourceViewerInternal::FResourceInfoRow::SLATE_BEGIN_ARGS(FResourceInfoRow)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1084542"></a>

## RenderResourceViewerInternal::FResourceInfoRow::SLATE_END_ARGS

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 51 · prototype

```
RenderResourceViewerInternal::FResourceInfoRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1084543"></a>

## RenderResourceViewerInternal::FResourceInfoRow::Construct

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 55 · function

```
void RenderResourceViewerInternal::FResourceInfoRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,TSharedPtr<FRHIResourceStats> InItem)
```

AST · строки 55–59

```
57 Записывает в Info значение InItem
58 Вызывает SMultiColumnTableRow<TSharedPtr<FRHIResourceStats>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-1084544"></a>

## RenderResourceViewerInternal::FResourceInfoRow::GenerateWidgetForColumn

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 61 · function

```
TSharedRef<SWidget> RenderResourceViewerInternal::FResourceInfoRow::GenerateWidgetForColumn(const FName & Column)
```

AST · строки 61–89

```
63 Если (Column == RenderResourceViewerInternal::ColumnName)
65   Возвращает SNew(STextBlock) .Text(FText::FromName(Info->Name))
68 Иначе
68   Если (Column == RenderResourceViewerInternal::ColumnType)
70     Возвращает SNew(STextBlock) .Text(FText::FromString(Info->Type))
73   Иначе
73     Если (Column == RenderResourceViewerInternal::ColumnSize)
75       Возвращает SNew(STextBlock) .Text(FText::FromString(RenderResourceViewerInternal::GetFormatedSize(Info->SizeInBytes)))
78     Иначе
78       Если (Column == RenderResourceViewerInternal::ColumnFlags)
80         Возвращает SNew(STextBlock) .Text(FText::FromString(Info->Flags))
83       Иначе
83         Если (Column == RenderResourceViewerInternal::ColumnOwner)
85           Возвращает SNew(STextBlock) .Text(FText::FromName(Info->OwnerName))
88 Возвращает SNullWidget::NullWidget
```

<a id="sym-1084545"></a>

## SRenderResourceViewerWidget::SRenderResourceViewerWidget

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 120 · function

```
SRenderResourceViewerWidget::SRenderResourceViewerWidget()
```

AST · строки 120–125

```
121 Инициализирует — : TreeMapWidget(nullptr), RootTreeMapNode(new FTreeMapNodeData())
123 Пустое тело функции.
```

<a id="sym-1084546"></a>

## SRenderResourceViewerWidget::Construct

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 127 · function

```
void SRenderResourceViewerWidget::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST с фрагментами · строки 127–270

```
129 Записывает в SortByColumn значение RenderResourceViewerInternal::ColumnSize
130 Записывает в SortMode значение EColumnSortMode::Descending
132 Вызывает ComboBoxNames.Empty()
133 Вызывает ComboBoxNames.Add(MakeShareable(new FString(TEXT("Any"))))
134 Вызывает ComboBoxNames.Add(MakeShareable(new FString(TEXT("Yes"))))
135 Вызывает ComboBoxNames.Add(MakeShareable(new FString(TEXT("No"))))
137 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(0.5f) [ SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(TreeMapWidget, STreeMap, RootTreeMapNode.ToSharedRef(), nullptr) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 2.0f, 10.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("FilterText", "FilterByFlags:")) ] // A row of comboboxes to filter resource list by flags RENDER_RESOURCE_VIEWER_ADD_COMBOBOX(LOCTEXT("ResidentText", "Resident"), LOCTEXT("ResidentTooltip", "Resource is accessible by GPU, and not evicted (unused). 'Any' will show all resources, 'Yes' only resources which are resident and 'No' resources which are evicted."), ComboBoxNames, ComboBoxTypeToName(ShowResident), SRenderResourceViewerWidget::OnResidentComboboxChanged) RENDER_RESOURCE_VIEWER_ADD_COMBOBOX(LOCTEXT("TransientText", "Transient"), LOCTEXT("TransientTooltip", "Resource is only allocated during the duration of the render passes where it's active and will share underlying memory with other resources in the frame. 'Any' will show all resources, 'Yes' only resources which are transient and 'No' resources which are not transient."), ComboBoxNames, ComboBoxTypeToName(ShowTransient), SRenderResourceViewerWidget::OnTransientComboboxChanged) RENDER_RESOURCE_VIEWER_ADD_COMBOBOX(LOCTEXT("StreamingText", "Streaming"), LOCTEXT("StreamingTooltip", "Resource is a streamable texture. 'Any' will show all resources, 'Yes' only resources which are streaming and 'No' resources which are not streaming."), ComboBoxNames, ComboBoxTypeToName(ShowStreaming), SRenderResourceViewerWidget::OnStreamingComboboxChanged) RENDER_RESOURCE_VIEWER_ADD_COMBOBOX(LOCTEXT("RTText", "RT"), LOCTEXT("RTTooltip", "Resource can be written to as a Render Target buffer by GPU. 'Any' will show all resources, 'Yes' only resources which can be used as a RenderTarget and 'No' resources which can't be used as a RenderTarget."), ComboBoxNames, ComboBoxTypeToName(ShowRT), SRenderResourceViewerWidget::OnRTComboboxChanged) RENDER_RESOURCE_VIEWER_ADD_COMBOBOX(LOCTEXT("DSText", "DS"), LOCTEXT("DSTooltip", "Resource can be written to as a Depth Stencil buffer by GPU. 'Any' will show all resources, 'Yes' only resources which can be used as a DepthStencil Target and 'No' resources which can't be used as a DepthStencil Target."), ComboBoxNames, ComboBoxTypeToName(ShowDS), SRenderResourceViewerWidget::OnDSComboboxChanged) RENDER_RESOURCE_VIEWER_ADD_COMBOBOX(LOCTEXT("UAVText", "UAV"), LOCTEXT("UAVTooltip", "Resource supports Unordered Access View which allows temporally unordered read/write access from multiple GPU threads without generating memory conflicts. . 'Any' will show all resources, 'Yes' only resources which can be used as a UAV and 'No' resources which can't be used as a UAV."), ComboBoxNames, ComboBoxTypeToName(ShowUAV), SRenderResourceViewerWidget::OnUAVComboboxChanged) RENDER_RESOURCE_VIEWER_ADD_COMBOBOX(LOCTEXT("RTASText", "RTAS"), LOCTEXT("RTASTooltip", "Resource is a Ray Tracing Acceleration Structure. 'Any' will show all resources, 'Yes' only resources which are RTAS and 'No' resources which are not RTAS."), ComboBoxNames, ComboBoxTypeToName(ShowRTAS), SRenderResourceViewerWidget::OnRTASComboboxChanged) // Refresh button to update the resource list + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 10.0f, 0.0f)) [ SNew(SButton) .Text(LOCTEXT("RefreshText", "Refresh")) .ToolTipText(LOCTEXT("RefreshTooltip", "Refresh the resource list")) .OnClicked(this, &SRenderResourceViewerWidget::OnRefreshButtonClicked) ] ] // Text filter box to search by resource name + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FilterTextBox, SSearchBox) .HintText(LOCTEXT("FilterTextBoxHint", "Search resources by name or owner.")) .ToolTipText(LOCTEXT("FilterTextBoxToolTip", "Type here to filter the list of render resources by name or owner.")) .OnTextChanged(this, &SRenderResourceViewerWidget::FilterTextBox_OnTextChanged) ] // Display total resource count and size in text + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 10.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("TotalResourceCountText", "Total Resource Count:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 10.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &SRenderResourceViewerWidget::GetResourceCountText) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 10.0f, 0.0f)) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("TotalResourceSizeText", "Total Resource Size:")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &SRenderResourceViewerWidget::GetResourceSizeText) ] ] // Display resource list + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(ResourceListView, SListView<TSharedPtr<FRHIResourceStats>>) .ScrollbarVisibility(EVisibility::Visible) .ToolTipText(LOCTEXT("ResourceListViewToolTip", "CTRL+B or use right click menu to find the asset in Content Browser")) .ListItemsSource(&ResourceInfos) .SelectionMode(ESelectionMode::SingleToggle) .OnGenerateRow(this, &SRenderResourceViewerWidget::HandleResourceGenerateRow) .OnContextMenuOpening(FOnContextMenuOpening::CreateSP(this, &SRenderResourceViewerWidget::OpenContextMenu)) .HeaderRow ( SNew(SHeaderRow) RENDER_RESOURCE_VIEWER_ADD_COLUMN(RenderResourceViewerInternal::ColumnName, 0.3f, LOCTEXT("NameColumn", "Resource Name")) RENDER_RESOURCE_VIEWER_ADD_COLUMN(RenderResourceViewerInternal::ColumnType, 0.1f, LOCTEXT("TypeColumn", "Type")) RENDER_RESOURCE_VIEWER_ADD_COLUMN(RenderResourceViewerInternal::ColumnSize, 0.1f, LOCTEXT("SizeColumn", "Size")) RENDER_RESOURCE_VIEWER_ADD_COLUMN(RenderResourceViewerInternal::ColumnFlags, 0.15f, LOCTEXT("FlagsColumn", "Flags")) RENDER_RESOURCE_VIEWER_ADD_COLUMN(RenderResourceViewerInternal::ColumnOwner, 0.4f, LOCTEXT("OwnerColumn", "Owner")) ) ] ] ] ]
267 Вызывает InitCommandList()
269 Вызывает RefreshNodes(true)
```

<a id="sym-1084547"></a>

## SRenderResourceViewerWidget::ComboBoxNameToType

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 272 · function

```
SRenderResourceViewerWidget::EComboBoxType SRenderResourceViewerWidget::ComboBoxNameToType(TSharedPtr<FString> Value) const
```

AST · строки 272–280

```
274 Объявляет — int32 Index = ComboBoxNames.Find(Value);
275 Если (Index != INDEX_NONE)
277   Возвращает (EComboBoxType)Index
279 Возвращает EComboBoxType::Any
```

<a id="sym-1084548"></a>

## SRenderResourceViewerWidget::ShouldShow

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 282 · function

```
bool SRenderResourceViewerWidget::ShouldShow(EComboBoxType FilterType,bool bValue) const
```

AST · строки 282–301

```
284 Выбор ветви — switch (FilterType)
286   Ветка EComboBoxType::Any
288     Возвращает true
290   Ветка EComboBoxType::No
292     Возвращает !bValue
294   Ветка EComboBoxType::Yes
296     Возвращает bValue
300 Возвращает true
```

<a id="sym-1084549"></a>

## SRenderResourceViewerWidget::RefreshNodes

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 303 · function

```
void SRenderResourceViewerWidget::RefreshNodes(bool bUpdateRHIResources)
```

AST · строки 303–392

```
305 Объявляет — const int32 NumberOfResourcesToShow = -1;
308 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
309   Если (bUpdateRHIResources)
311     Вызывает RHIResources.Reset()
312     Вызывает RHIGetTrackedResourceStats(RHIResources)
317 Вызывает ResourceInfos.Reset()
318 Записывает в TotalResourceSize значение 0
319 Перебор — for (const TSharedPtr<FRHIResourceStats>& Info : RHIResources)
321   Объявляет — bool bContainsFilterText = FilterText.IsEmpty() || Info->Name.ToString().Contains(FilterText.ToString()) || Info->OwnerName.ToString().Contains(FilterText.ToString());
322   Объявляет — bool bContainsFilterFlags = true;
325   Если (!ShouldShow(ShowResident, Info->bResident) || !ShouldShow(ShowTransient, Info->bTransient) || !ShouldShow(ShowStreaming, Info->bStreaming) || !ShouldShow(ShowRT, Info->bRenderTarget) || !ShouldShow(ShowDS, Info->bDepthStencil) || !ShouldShow(ShowUAV, Info->bUnorderedAccessView) || !ShouldShow(ShowRTAS, Info->bRayTracingAccelerationStructure) || Info->bMarkedForDelete)
334     Записывает в bContainsFilterFlags значение false
336   Если (bContainsFilterText && bContainsFilterFlags)
338     Вызывает ResourceInfos.Add(Info)
339     Обновляет TotalResourceSize операцией += с Info->SizeInBytes
343 Записывает в TotalResourceCount значение ResourceInfos.Num()
347 Если (SortByColumn == RenderResourceViewerInternal::ColumnName)
349   Вызывает ResourceInfos.Sort([this](const TSharedPtr<FRHIResourceStats>& A, const TSharedPtr<FRHIResourceStats>& B) { if (SortMode == EColumnSortMode::Ascending) return (A->Name.LexicalLess(B->Name)); else if (SortMode == EColumnSortMode::Descending) return (!A->Name.LexicalLess(B->Name)); return true; })
355 Иначе
355   Если (SortByColumn == RenderResourceViewerInternal::ColumnType)
357     Вызывает ResourceInfos.Sort([this](const TSharedPtr<FRHIResourceStats>& A, const TSharedPtr<FRHIResourceStats>& B) { if (SortMode == EColumnSortMode::Ascending) return (A->Type < B->Type); else if (SortMode == EColumnSortMode::Descending) return (A->Type >= B->Type); return true; })
363   Иначе
363     Если (SortByColumn == RenderResourceViewerInternal::ColumnSize)
365       Вызывает ResourceInfos.Sort([this](const TSharedPtr<FRHIResourceStats>& A, const TSharedPtr<FRHIResourceStats>& B) { if (SortMode == EColumnSortMode::Ascending) return (A->SizeInBytes < B->SizeInBytes); else if (SortMode == EColumnSortMode::Descending) return (A->SizeInBytes >= B->SizeInBytes); return true; })
371     Иначе
371       Если (SortByColumn == RenderResourceViewerInternal::ColumnFlags)
373         Вызывает ResourceInfos.Sort([this](const TSharedPtr<FRHIResourceStats>& A, const TSharedPtr<FRHIResourceStats>& B) { if (SortMode == EColumnSortMode::Ascending) return (A->Flags < B->Flags); else if (SortMode == EColumnSortMode::Descending) return (A->Flags >= B->Flags); return true; })
379       Иначе
379         Если (SortByColumn == RenderResourceViewerInternal::ColumnOwner)
381           Вызывает ResourceInfos.Sort([this](const TSharedPtr<FRHIResourceStats>& A, const TSharedPtr<FRHIResourceStats>& B) { if (SortMode == EColumnSortMode::Ascending) return (A->OwnerName.LexicalLess(B->OwnerName)); else if (SortMode == EColumnSortMode::Descending) return (!A->OwnerName.LexicalLess(B->OwnerName)); return true; })
389 Вызывает ResourceListView->RebuildList()
391 Вызывает RefreshSizeMap()
```

<a id="sym-1084550"></a>

## SRenderResourceViewerWidget::RefreshNodes::__anon4f18f62c0102

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 349 · function

```
SRenderResourceViewerWidget::RefreshNodes::__anon4f18f62c0102(const TSharedPtr<FRHIResourceStats>& A, const TSharedPtr<FRHIResourceStats>& B)
```

Лямбда AST · строки 349–353

```
349 Захват лямбды — [this]
350 Если (SortMode == EColumnSortMode::Ascending)
350   Возвращает (A->Name.LexicalLess(B->Name))
351 Иначе
351   Если (SortMode == EColumnSortMode::Descending)
351     Возвращает (!A->Name.LexicalLess(B->Name))
352 Возвращает true
```

<a id="sym-1084551"></a>

## SRenderResourceViewerWidget::RefreshNodes::__anon4f18f62c0202

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 357 · function

```
SRenderResourceViewerWidget::RefreshNodes::__anon4f18f62c0202(const TSharedPtr<FRHIResourceStats>& A, const TSharedPtr<FRHIResourceStats>& B)
```

Лямбда AST · строки 357–361

```
357 Захват лямбды — [this]
358 Если (SortMode == EColumnSortMode::Ascending)
358   Возвращает (A->Type < B->Type)
359 Иначе
359   Если (SortMode == EColumnSortMode::Descending)
359     Возвращает (A->Type >= B->Type)
360 Возвращает true
```

<a id="sym-1084552"></a>

## SRenderResourceViewerWidget::RefreshNodes::__anon4f18f62c0302

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 365 · function

```
SRenderResourceViewerWidget::RefreshNodes::__anon4f18f62c0302(const TSharedPtr<FRHIResourceStats>& A, const TSharedPtr<FRHIResourceStats>& B)
```

Лямбда AST · строки 365–369

```
365 Захват лямбды — [this]
366 Если (SortMode == EColumnSortMode::Ascending)
366   Возвращает (A->SizeInBytes < B->SizeInBytes)
367 Иначе
367   Если (SortMode == EColumnSortMode::Descending)
367     Возвращает (A->SizeInBytes >= B->SizeInBytes)
368 Возвращает true
```

<a id="sym-1084553"></a>

## SRenderResourceViewerWidget::RefreshNodes::__anon4f18f62c0402

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 373 · function

```
SRenderResourceViewerWidget::RefreshNodes::__anon4f18f62c0402(const TSharedPtr<FRHIResourceStats>& A, const TSharedPtr<FRHIResourceStats>& B)
```

Лямбда AST · строки 373–377

```
373 Захват лямбды — [this]
374 Если (SortMode == EColumnSortMode::Ascending)
374   Возвращает (A->Flags < B->Flags)
375 Иначе
375   Если (SortMode == EColumnSortMode::Descending)
375     Возвращает (A->Flags >= B->Flags)
376 Возвращает true
```

<a id="sym-1084554"></a>

## SRenderResourceViewerWidget::RefreshNodes::__anon4f18f62c0502

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 381 · function

```
SRenderResourceViewerWidget::RefreshNodes::__anon4f18f62c0502(const TSharedPtr<FRHIResourceStats>& A, const TSharedPtr<FRHIResourceStats>& B)
```

Лямбда AST · строки 381–385

```
381 Захват лямбды — [this]
382 Если (SortMode == EColumnSortMode::Ascending)
382   Возвращает (A->OwnerName.LexicalLess(B->OwnerName))
383 Иначе
383   Если (SortMode == EColumnSortMode::Descending)
383     Возвращает (!A->OwnerName.LexicalLess(B->OwnerName))
384 Возвращает true
```

<a id="sym-1084555"></a>

## SRenderResourceViewerWidget::HandleResourceGenerateRow

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 394 · function

```
TSharedRef<ITableRow> SRenderResourceViewerWidget::HandleResourceGenerateRow(TSharedPtr<FRHIResourceStats> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами RenderResourceViewerInternal::FResourceInfoRow, OwnerTable, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает SNew(RenderResourceViewerInternal::FResourceInfoRow, OwnerTable, Item)
```

<a id="sym-1084556"></a>

## SRenderResourceViewerWidget::OnColumnSortModeChanged

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 399 · function

```
void SRenderResourceViewerWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 399–404

```
401 Записывает в SortByColumn значение ColumnId
402 Записывает в SortMode значение InSortMode
403 Вызывает RefreshNodes()
```

<a id="sym-1084557"></a>

## SRenderResourceViewerWidget::GetResourceSizeText

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 406 · function

```
FText SRenderResourceViewerWidget::GetResourceSizeText() const
```

AST · строки 406–409

```
408 Возвращает FText::FromString(RenderResourceViewerInternal::GetFormatedSize(TotalResourceSize))
```

<a id="sym-1084558"></a>

## SRenderResourceViewerWidget::OnKeyDown

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 411 · function

```
FReply SRenderResourceViewerWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 411–414

```
413 Возвращает CommandList->ProcessCommandBindings(InKeyEvent) == true ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1084559"></a>

## SRenderResourceViewerWidget::InitCommandList

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 416 · function

```
void SRenderResourceViewerWidget::InitCommandList()
```

AST · строки 416–426

```
418 Записывает в CommandList значение MakeShared<FUICommandList>()
420 Объявляет — const TSharedPtr<FUICommandInfo> FindInContentBrowserCommand = FGlobalEditorCommonCommands::Get().FindInContentBrowser;
421 Вызывает checkf(FindInContentBrowserCommand.IsValid(), TEXT("FGlobalEditorCommonCommands::FindInContentBrowser command not found!"))
423 Вызывает CommandList->MapAction(FindInContentBrowserCommand, FExecuteAction::CreateSP(this, &SRenderResourceViewerWidget::ContextMenu_FindInContentBrowser), FCanExecuteAction::CreateSP(this, &SRenderResourceViewerWidget::ContextMenu_FindInContentBrowser_CanExecute))
```

<a id="sym-1084560"></a>

## SRenderResourceViewerWidget::OpenContextMenu

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 428 · function

```
TSharedPtr<SWidget> SRenderResourceViewerWidget::OpenContextMenu()
```

AST · строки 428–445

```
430 Объявляет — FMenuBuilder MenuBuilder(true, CommandList.ToSharedRef());
432 Объявляет — const TSharedPtr<FUICommandInfo> FindInContentBrowserCommand = FGlobalEditorCommonCommands::Get().FindInContentBrowser;
433 Вызывает checkf(FindInContentBrowserCommand.IsValid(), TEXT("FGlobalEditorCommonCommands::FindInContentBrowser command not found!"))
435 Вызывает MenuBuilder.AddMenuEntry ( FindInContentBrowserCommand, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser.Small") )
444 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1084561"></a>

## SRenderResourceViewerWidget::ContextMenu_FindInContentBrowser

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 447 · function

```
void SRenderResourceViewerWidget::ContextMenu_FindInContentBrowser()
```

AST · строки 447–471

```
449 Объявляет — UObject* SelectedAsset = nullptr;
450 Объявляет — const TArray<TSharedPtr<FRHIResourceStats>>& SelectedNodes = ResourceListView->GetSelectedItems();
451 Если (SelectedNodes.Num() > 0)
454   Объявляет — FString ObjectPathString = SelectedNodes[0]->OwnerName.ToString();
455   Объявляет — int32 LODIdx = ObjectPathString.Find(TEXT(" [LOD"));
456   Если (LODIdx > -1)
458     Записывает в ObjectPathString значение ObjectPathString.Left(LODIdx)
461   Записывает в SelectedAsset значение FSoftObjectPath(ObjectPathString).ResolveObject()
464 Если (SelectedAsset)
467   Объявляет — const TArray<UObject*>& Assets = { SelectedAsset };
468   Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
469   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Assets)
```

<a id="sym-1084562"></a>

## SRenderResourceViewerWidget::ContextMenu_FindInContentBrowser_CanExecute

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 473 · function

```
bool SRenderResourceViewerWidget::ContextMenu_FindInContentBrowser_CanExecute() const
```

AST · строки 473–487

```
475 Объявляет — const TArray<TSharedPtr<FRHIResourceStats>>& SelectedNodes = ResourceListView->GetSelectedItems();
476 Если (!SelectedNodes.IsEmpty())
478   Перебор — for (const TSharedPtr<FRHIResourceStats>& SelectedNode : SelectedNodes)
480     Если (SelectedNode && !SelectedNode->OwnerName.IsNone())
482       Возвращает true
486 Возвращает false
```

<a id="sym-1084563"></a>

## SRenderResourceViewerWidget::RefreshSizeMap

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.cpp, строка 489 · function

```
void SRenderResourceViewerWidget::RefreshSizeMap()
```

AST · строки 489–579

```
491 Вызывает RootTreeMapNode->Children.Empty()
493 Объявляет — const URenderResourceViewerSettings* Settings = GetDefault<URenderResourceViewerSettings>();
495 Записывает в RootTreeMapNode->LogicalName значение TEXT("Total")
496 Записывает в RootTreeMapNode->Name значение TEXT("GPU Memory")
497 Записывает в RootTreeMapNode->Name2 значение FString::Printf(TEXT("%s"), *FText::AsMemory(TotalResourceSize).ToString())
500 Объявляет — TMap<FString, FTreeMapNodeDataPtr> NodeLookup;
501 Перебор — for (const FRenderResourceViewerTreemapFilter& Filter : Settings->Filters)
503   Объявляет — FTreeMapNodeDataPtr TreeMapNode = MakeShareable(new FTreeMapNodeData());
504   Вызывает NodeLookup.Add(Filter.FilterString, TreeMapNode)
506   Записывает в TreeMapNode->LogicalName значение Filter.FilterString
507   Записывает в TreeMapNode->Name значение Filter.DisplayName
508   Записывает в TreeMapNode->Size значение 0.0f
509   Вызывает RootTreeMapNode->Children.Add(TreeMapNode)
510   Записывает в TreeMapNode->Parent значение RootTreeMapNode.Get()
514 Объявляет — FTreeMapNodeDataPtr OtherNode = MakeShareable(new FTreeMapNodeData());
515 Записывает в OtherNode->LogicalName значение TEXT("Other")
516 Записывает в OtherNode->Name значение TEXT("Other")
517 Записывает в OtherNode->Size значение 0.0f
518 Вызывает RootTreeMapNode->Children.Add(OtherNode)
519 Записывает в OtherNode->Parent значение RootTreeMapNode.Get()
521 Перебор — for (TSharedPtr<FRHIResourceStats> Stat : ResourceInfos)
523   Объявляет — FTreeMapNodeDataPtr ChildNode = MakeShareable(new FTreeMapNodeData());
524   Записывает в ChildNode->LogicalName значение Stat->Name.ToString()
525   Записывает в ChildNode->Name значение Stat->Name.ToString()
526   Записывает в ChildNode->Size значение Stat->SizeInBytes
527   Записывает в ChildNode->Name2 значение FString::Printf(TEXT("%s"), *FText::AsMemory(Stat->SizeInBytes).ToString())
529   Объявляет — bool bAddedToFilter = false;
530   Перебор — for (const FRenderResourceViewerTreemapFilter& Filter : Settings->Filters)
532     Если (Stat->Name.ToString().StartsWith(Filter.FilterString))
534       Если (FTreeMapNodeDataPtr* ParentNode = NodeLookup.Find(Filter.FilterString))
536         Записывает в ChildNode->Parent значение (*ParentNode).Get()
537         Вызывает (*ParentNode)->Children.Add(ChildNode)
538         Записывает в bAddedToFilter значение true
539         Выходит из ближайшего цикла или switch — break;
544   Если (!bAddedToFilter)
547     Если (!Stat->OwnerName.IsNone())
549       Объявляет — FString OwnerName = Stat->OwnerName.ToString();
550       Если (FTreeMapNodeDataPtr* ParentNode = NodeLookup.Find(OwnerName))
552         Записывает в ChildNode->Parent значение (*ParentNode).Get()
553         Вызывает (*ParentNode)->Children.Add(ChildNode)
555       Иначе
557         Объявляет — FTreeMapNodeDataPtr OwnerNode = MakeShareable(new FTreeMapNodeData());
558         Записывает в OwnerNode->LogicalName значение OwnerName
559         Записывает в OwnerNode->Name значение OwnerName
560         Записывает в OwnerNode->Size значение Stat->SizeInBytes
562         Вызывает RootTreeMapNode->Children.Add(OwnerNode)
563         Записывает в OwnerNode->Parent значение RootTreeMapNode.Get()
565         Вызывает NodeLookup.Add(OwnerName, OwnerNode)
568     Иначе
571       Записывает в ChildNode->Parent значение OtherNode.Get()
572       Вызывает OtherNode->Children.Add(ChildNode)
577 Вызывает TreeMapWidget->RebuildTreeMap(false)
578 Вызывает TreeMapWidget->ZoomOut()
```

<a id="sym-1084564"></a>

## SRenderResourceViewerWidget::SLATE_BEGIN_ARGS

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 20 · function

```
SRenderResourceViewerWidget::SLATE_BEGIN_ARGS(SRenderResourceViewerWidget)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1084565"></a>

## SRenderResourceViewerWidget::SLATE_END_ARGS

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 21 · prototype

```
SRenderResourceViewerWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1084566"></a>

## SRenderResourceViewerWidget::SRenderResourceViewerWidget

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 25 · prototype

```
SRenderResourceViewerWidget::SRenderResourceViewerWidget()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084545)

<a id="sym-1084567"></a>

## SRenderResourceViewerWidget::~SRenderResourceViewerWidget

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 26 · prototype

```
SRenderResourceViewerWidget::~SRenderResourceViewerWidget()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084568"></a>

## SRenderResourceViewerWidget::OnKeyDown

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 28 · prototype

```
FReply SRenderResourceViewerWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084558)

<a id="sym-1084569"></a>

## SRenderResourceViewerWidget::RefreshNodes

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 31 · prototype

```
void SRenderResourceViewerWidget::RefreshNodes(bool bUpdateRHIResources=false)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084549)

<a id="sym-1084570"></a>

## SRenderResourceViewerWidget::RefreshSizeMap

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 32 · prototype

```
void SRenderResourceViewerWidget::RefreshSizeMap()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084563)

<a id="sym-1084571"></a>

## SRenderResourceViewerWidget::HandleResourceGenerateRow

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 33 · prototype

```
TSharedRef<ITableRow> SRenderResourceViewerWidget::HandleResourceGenerateRow(TSharedPtr<FRHIResourceStats> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084555)

<a id="sym-1084572"></a>

## SRenderResourceViewerWidget::OnColumnSortModeChanged

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 34 · prototype

```
void SRenderResourceViewerWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084556)

<a id="sym-1084573"></a>

## SRenderResourceViewerWidget::GetColumnSortMode

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 36 · function

```
EColumnSortMode::Type SRenderResourceViewerWidget::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 36–36

```
36 Возвращает SortByColumn == ColumnId ? SortMode : EColumnSortMode::None
```

<a id="sym-1084574"></a>

## SRenderResourceViewerWidget::GetResourceCountText

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 37 · function

```
FText SRenderResourceViewerWidget::GetResourceCountText() const
```

Возвращает результат FText::AsNumber с аргументами TotalResourceCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FText::AsNumber(TotalResourceCount)
```

<a id="sym-1084575"></a>

## SRenderResourceViewerWidget::GetResourceSizeText

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 38 · prototype

```
FText SRenderResourceViewerWidget::GetResourceSizeText() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084557)

<a id="sym-1084576"></a>

## SRenderResourceViewerWidget::FilterTextBox_OnTextChanged

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 39 · function

```
void SRenderResourceViewerWidget::FilterTextBox_OnTextChanged(const FText & InFilterText)
```

AST · строки 39–39

```
39 Записывает в FilterText значение InFilterText
39 Вызывает RefreshNodes()
```

<a id="sym-1084577"></a>

## SRenderResourceViewerWidget::OnResidentComboboxChanged

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 40 · function

```
void SRenderResourceViewerWidget::OnResidentComboboxChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type)
```

AST · строки 40–40

```
40 Записывает в ShowResident значение ComboBoxNameToType(NewValue)
40 Вызывает RefreshNodes()
```

<a id="sym-1084578"></a>

## SRenderResourceViewerWidget::OnTransientComboboxChanged

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 41 · function

```
void SRenderResourceViewerWidget::OnTransientComboboxChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type)
```

AST · строки 41–41

```
41 Записывает в ShowTransient значение ComboBoxNameToType(NewValue)
41 Вызывает RefreshNodes()
```

<a id="sym-1084579"></a>

## SRenderResourceViewerWidget::OnStreamingComboboxChanged

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 42 · function

```
void SRenderResourceViewerWidget::OnStreamingComboboxChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type)
```

AST · строки 42–42

```
42 Записывает в ShowStreaming значение ComboBoxNameToType(NewValue)
42 Вызывает RefreshNodes()
```

<a id="sym-1084580"></a>

## SRenderResourceViewerWidget::OnRTComboboxChanged

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 43 · function

```
void SRenderResourceViewerWidget::OnRTComboboxChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type)
```

AST · строки 43–43

```
43 Записывает в ShowRT значение ComboBoxNameToType(NewValue)
43 Вызывает RefreshNodes()
```

<a id="sym-1084581"></a>

## SRenderResourceViewerWidget::OnDSComboboxChanged

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 44 · function

```
void SRenderResourceViewerWidget::OnDSComboboxChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type)
```

AST · строки 44–44

```
44 Записывает в ShowDS значение ComboBoxNameToType(NewValue)
44 Вызывает RefreshNodes()
```

<a id="sym-1084582"></a>

## SRenderResourceViewerWidget::OnUAVComboboxChanged

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 45 · function

```
void SRenderResourceViewerWidget::OnUAVComboboxChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type)
```

AST · строки 45–45

```
45 Записывает в ShowUAV значение ComboBoxNameToType(NewValue)
45 Вызывает RefreshNodes()
```

<a id="sym-1084583"></a>

## SRenderResourceViewerWidget::OnRTASComboboxChanged

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 46 · function

```
void SRenderResourceViewerWidget::OnRTASComboboxChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type)
```

AST · строки 46–46

```
46 Записывает в ShowRTAS значение ComboBoxNameToType(NewValue)
46 Вызывает RefreshNodes()
```

<a id="sym-1084584"></a>

## SRenderResourceViewerWidget::OnRefreshButtonClicked

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 47 · function

```
FReply SRenderResourceViewerWidget::OnRefreshButtonClicked()
```

AST · строки 47–47

```
47 Вызывает RefreshNodes(true)
47 Возвращает FReply::Handled()
```

<a id="sym-1084585"></a>

## SRenderResourceViewerWidget::InitCommandList

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 48 · prototype

```
void SRenderResourceViewerWidget::InitCommandList()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084559)

<a id="sym-1084586"></a>

## SRenderResourceViewerWidget::OpenContextMenu

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 49 · prototype

```
TSharedPtr<SWidget> SRenderResourceViewerWidget::OpenContextMenu()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084560)

<a id="sym-1084587"></a>

## SRenderResourceViewerWidget::ContextMenu_FindInContentBrowser

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 50 · prototype

```
void SRenderResourceViewerWidget::ContextMenu_FindInContentBrowser()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084561)

<a id="sym-1084588"></a>

## SRenderResourceViewerWidget::ContextMenu_FindInContentBrowser_CanExecute

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 51 · prototype

```
bool SRenderResourceViewerWidget::ContextMenu_FindInContentBrowser_CanExecute() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084562)

<a id="sym-1084589"></a>

## SRenderResourceViewerWidget::ComboBoxNameToType

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 59 · prototype

```
EComboBoxType SRenderResourceViewerWidget::ComboBoxNameToType(TSharedPtr<FString> Value) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084547)

<a id="sym-1084590"></a>

## SRenderResourceViewerWidget::ComboBoxTypeToName

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 60 · function

```
TSharedPtr<FString> SRenderResourceViewerWidget::ComboBoxTypeToName(EComboBoxType Type) const
```

AST · строки 60–60

```
60 Возвращает ComboBoxNames[(int32)Type]
```

<a id="sym-1084591"></a>

## SRenderResourceViewerWidget::ShouldShow

Source/Editor/RenderResourceViewer/Private/SRenderResourceViewer.h, строка 61 · prototype

```
bool SRenderResourceViewerWidget::ShouldShow(EComboBoxType FilterType,bool bValue) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084548)

<a id="sym-1084592"></a>

## FRenderResourceViewerModule::StartupModule

Source/Editor/RenderResourceViewer/Public/RenderResourceViewerModule.h, строка 22 · prototype

```
void FRenderResourceViewerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084536)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1084593"></a>

## FRenderResourceViewerModule::ShutdownModule

Source/Editor/RenderResourceViewer/Public/RenderResourceViewerModule.h, строка 27 · prototype

```
void FRenderResourceViewerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084537)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1084594"></a>

## FRenderResourceViewerModule::CreateTab

Source/Editor/RenderResourceViewer/Public/RenderResourceViewerModule.h, строка 30 · prototype

```
TSharedRef<SDockTab> FRenderResourceViewerModule::CreateTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084538)

<a id="sym-1084595"></a>

## FRenderResourceViewerModule::AssignWindow

Source/Editor/RenderResourceViewer/Public/RenderResourceViewerModule.h, строка 32 · function

```
void FRenderResourceViewerModule::AssignWindow(const TSharedRef<SRenderResourceViewerWidget> & InWindow)
```

Выполняет присваивание RenderResourceViewerWindow из InWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в RenderResourceViewerWindow значение InWindow
```

<a id="sym-1084596"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/RewindDebuggerInterface/Private/RewindDebuggerInterface.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogRewindDebugger) const
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1084597"></a>

## IRewindDebugger::~IRewindDebugger

Source/Editor/RewindDebuggerInterface/Private/RewindDebuggerInterface.cpp, строка 23 · function

```
IRewindDebugger::~IRewindDebugger()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1084598"></a>

## IRewindDebugger::IRewindDebugger

Source/Editor/RewindDebuggerInterface/Private/RewindDebuggerInterface.cpp, строка 27 · function

```
IRewindDebugger::IRewindDebugger()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1084599"></a>

## IRewindDebugger::Instance

Source/Editor/RewindDebuggerInterface/Private/RewindDebuggerInterface.cpp, строка 31 · function

```
IRewindDebugger * IRewindDebugger::Instance()
```

AST · строки 31–34

```
33 Возвращает InternalInstance
```

<a id="sym-1084600"></a>

## SEventTimelineView::Construct

Source/Editor/RewindDebuggerInterface/Private/SEventTimelineView.cpp, строка 9 · function

```
void SEventTimelineView::Construct(const SEventTimelineView::FArguments & InArgs)
```

AST · строки 9–19

```
11 Записывает в ViewRange значение InArgs._ViewRange
12 Записывает в DesiredSize значение InArgs._DesiredSize
13 Записывает в EventData значение InArgs._EventData
17 Записывает в EventBrush значение FAppStyle::GetBrush("Sequencer.KeyDiamond")
18 Записывает в EventBorderBrush значение FAppStyle::GetBrush("Sequencer.KeyDiamondBorder")
```

<a id="sym-1084601"></a>

## SEventTimelineView::OnPaint

Source/Editor/RewindDebuggerInterface/Private/SEventTimelineView.cpp, строка 21 · function

```
int32 SEventTimelineView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,const int32 LayerId,const FWidgetStyle & InWidgetStyle,const bool bParentEnabled) const
```

AST · строки 21–26

```
23 Объявляет — const int32 NewLayer = PaintEvents(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
25 Возвращает FMath::Max(NewLayer, SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, NewLayer, InWidgetStyle, ShouldBeEnabled(bParentEnabled)))
```

<a id="sym-1084602"></a>

## SEventTimelineView::ComputeDesiredSize

Source/Editor/RewindDebuggerInterface/Private/SEventTimelineView.cpp, строка 28 · function

```
FVector2D SEventTimelineView::ComputeDesiredSize(float) const
```

Возвращает результат DesiredSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает DesiredSize.Get()
```

<a id="sym-1084603"></a>

## SEventTimelineView::PaintEvents

Source/Editor/RewindDebuggerInterface/Private/SEventTimelineView.cpp, строка 33 · function

```
int32 SEventTimelineView::PaintEvents(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 33–129

```
35 Объявляет — const TRange<double> DebugTimeRange = ViewRange.Get();
37 Объявляет — const SSimpleTimeSlider::FScrubRangeToScreen RangeToScreen(DebugTimeRange, AllottedGeometry.GetLocalSize());
39 Если (const TSharedPtr<FTimelineEventData> Event = EventData.Get())
41   Объявляет — const TConstArrayView<FTimelineEventData::FEventPoint> EventPoints = Event->EventPoints;
42   Объявляет — const int32 NumPoints = EventPoints.Num();
44   Объявляет — double PrevPointTime = 0;
45   Объявляет — int32 OverlappingPointCount = 0;
47   Если (NumPoints > 0)
49     Цикл — for (int32 i = 0; i < NumPoints; i++)
51       Объявляет — const FTimelineEventData::FEventPoint& Point = EventPoints[i];
53       Объявляет — FVector2D EventSize = EventBrush->GetImageSize();
55       Объявляет — float X = RangeToScreen.InputToLocalX(Point.Time);
56       Записывает в X значение X - EventSize.X / 2
57       Объявляет — float Y = (AllottedGeometry.Size.Y - EventSize.Y) / 2;
58       Если (Point.Time == PrevPointTime)
60         Объявляет — static constexpr int32 OverlapOffsetAmount = 2;
61         Объявляет — static constexpr int32 MaxOverlappingEvents = 2;
63         Если (OverlappingPointCount > MaxOverlappingEvents)
65           Переходит к следующей итерации — continue;
68         Операция — OverlappingPointCount++
69         Обновляет Y операцией += с OverlapOffsetAmount * OverlappingPointCount
71       Иначе
73         Записывает в OverlappingPointCount значение 0
76       Записывает в PrevPointTime значение Point.Time
78       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(EventSize, FSlateLayoutTransform(FVector2f(X, Y))), EventBrush, ESlateDrawEffect::None, Point.Color)
81       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(EventSize, FSlateLayoutTransform(FVector2f(X, Y))), EventBorderBrush, ESlateDrawEffect::None, FLinearColor::Black)
86   Объявляет — const TConstArrayView<FTimelineEventData::FEventWindow> EventWindows = Event->EventWindows;
87   Объявляет — const int32 NumWindows = EventWindows.Num();
89   Объявляет — const FSlateBrush* Brush = FAppStyle::GetBrush("Sequencer.SectionArea.Background");
91   Если (NumWindows > 0)
93     Цикл — for (int32 i = 0; i < NumWindows; i++)
95       Объявляет — const FTimelineEventData::FEventWindow& Window = EventWindows[i];
97       Объявляет — FVector2D EventSize = EventBrush->GetImageSize();
99       Объявляет — const float XStart = RangeToScreen.InputToLocalX(Window.TimeStart);
100       Объявляет — const float XStartDiamond = XStart - EventSize.X / 2;
101       Объявляет — const float XEnd = RangeToScreen.InputToLocalX(Window.TimeEnd);
102       Объявляет — const float XEndDiamond = XEnd - EventSize.X / 2;
103       Объявляет — const float Y = (AllottedGeometry.Size.Y - EventSize.Y) / 2;
106       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(FVector2D(XEnd - XStart, EventSize.Y - 2), FSlateLayoutTransform(FVector2D(XStart, Y + 1))), Brush, ESlateDrawEffect::None, Window.Color)
110       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(EventSize, FSlateLayoutTransform(FVector2D(XStartDiamond, Y))), EventBrush, ESlateDrawEffect::None, Window.Color)
113       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(EventSize, FSlateLayoutTransform(FVector2D(XStartDiamond, Y))), EventBorderBrush, ESlateDrawEffect::None, FLinearColor::Black)
117       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(EventSize, FSlateLayoutTransform(FVector2D(XEndDiamond, Y))), EventBrush, ESlateDrawEffect::None, Window.Color)
120       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(EventSize, FSlateLayoutTransform(FVector2D(XEndDiamond, Y))), EventBorderBrush, ESlateDrawEffect::None, FLinearColor::Black)
125   Операция — LayerId++
128 Возвращает LayerId
```

<a id="sym-1084604"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRewindDebugger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1084605"></a>

## FDebugObjectInfo::FDebugObjectInfo

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 38 · prototype

```
FDebugObjectInfo::FDebugObjectInfo()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084606"></a>

## FDebugObjectInfo::FDebugObjectInfo

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 39 · function

```
FDebugObjectInfo::FDebugObjectInfo(const RewindDebugger::FObjectId & Id,const FString & Name)
```

AST · строки 39–44

```
40 Инициализирует — : Id(Id) , ObjectName(Name) , bExpanded(true)
43 Пустое тело функции.
```

<a id="sym-1084607"></a>

## FDebugObjectInfo::GetUObjectId

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 47 · function

```
uint64 FDebugObjectInfo::GetUObjectId() const
```

Возвращает результат Id.GetMainId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Id.GetMainId()
```

<a id="sym-1084608"></a>

## IRewindDebugger::IRewindDebugger

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 94 · prototype

```
IRewindDebugger::IRewindDebugger()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084598)

<a id="sym-1084609"></a>

## IRewindDebugger::~IRewindDebugger

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 96 · prototype

```
IRewindDebugger::~IRewindDebugger()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084597)

<a id="sym-1084610"></a>

## IRewindDebugger::CanStartRecording

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 99 · prototype

```
bool IRewindDebugger::CanStartRecording() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084611"></a>

## IRewindDebugger::StartRecording

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 102 · prototype

```
void IRewindDebugger::StartRecording() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084612"></a>

## IRewindDebugger::CurrentTraceTime

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 105 · prototype

```
double IRewindDebugger::CurrentTraceTime() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084613"></a>

## IRewindDebugger::GetScrubTime

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 108 · prototype

```
double IRewindDebugger::GetScrubTime() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084614"></a>

## IRewindDebugger::SetScrubTime

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 111 · prototype

```
void IRewindDebugger::SetScrubTime(double Time)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084615"></a>

## IRewindDebugger::CenterViewOnTime

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 114 · prototype

```
void IRewindDebugger::CenterViewOnTime(double Time)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084616"></a>

## IRewindDebugger::GetCurrentTraceRange

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 117 · prototype

```
const TRange<double> & IRewindDebugger::GetCurrentTraceRange() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084617"></a>

## IRewindDebugger::GetCurrentViewRange

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 120 · prototype

```
const TRange<double> & IRewindDebugger::GetCurrentViewRange() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084618"></a>

## IRewindDebugger::GetSelectedDebugSessionInfo

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 126 · prototype

```
TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> IRewindDebugger::GetSelectedDebugSessionInfo() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084619"></a>

## IRewindDebugger::GetAnalysisSession

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 134 · prototype

```
const TraceServices::IAnalysisSession * IRewindDebugger::GetAnalysisSession() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084620"></a>

## IRewindDebugger::GetAnalysisSessionAsShared

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 140 · prototype

```
TSharedPtr<const TraceServices::IAnalysisSession> IRewindDebugger::GetAnalysisSessionAsShared() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084621"></a>

## IRewindDebugger::GetRootObjectId

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 143 · prototype

```
uint64 IRewindDebugger::GetRootObjectId() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084622"></a>

## IRewindDebugger::GetTargetActorId

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 146 · function

```
uint64 IRewindDebugger::GetTargetActorId() const
```

AST · строки 146–149

```
148 Возвращает 0
```

<a id="sym-1084623"></a>

## IRewindDebugger::GetDebuggedObjects

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 152 · prototype

```
TArray<TSharedPtr<FDebugObjectInfo>> & IRewindDebugger::GetDebuggedObjects()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084624"></a>

## IRewindDebugger::GetDebugComponents

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 155 · function

```
TArray<TSharedPtr<FDebugObjectInfo>> & IRewindDebugger::GetDebugComponents()
```

Возвращает результат GetDebuggedObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 155–158

```
157 Возвращает GetDebuggedObjects()
```

<a id="sym-1084625"></a>

## IRewindDebugger::SetObjectToDebug

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 165 · prototype

```
void IRewindDebugger::SetObjectToDebug(RewindDebugger::FObjectId ObjectId)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084626"></a>

## IRewindDebugger::IsObjectCurrentlyDebugged

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 168 · prototype

```
bool IRewindDebugger::IsObjectCurrentlyDebugged(uint64 InObjectId) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084627"></a>

## IRewindDebugger::IsContainedByDebugComponent

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 171 · function

```
bool IRewindDebugger::IsContainedByDebugComponent(uint64 InObjectId) const
```

Возвращает результат IsObjectCurrentlyDebugged с аргументами InObjectId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает IsObjectCurrentlyDebugged(InObjectId)
```

<a id="sym-1084628"></a>

## IRewindDebugger::GetSelectedObject

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 177 · prototype

```
TSharedPtr<FDebugObjectInfo> IRewindDebugger::GetSelectedObject() const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084629"></a>

## IRewindDebugger::GetSelectedTrack

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 180 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> IRewindDebugger::GetSelectedTrack() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084630"></a>

## IRewindDebugger::SelectTrack

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 183 · prototype

```
void IRewindDebugger::SelectTrack(RewindDebugger::FObjectId ObjectId)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084631"></a>

## IRewindDebugger::GetRootObjectPosition

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 186 · prototype

```
bool IRewindDebugger::GetRootObjectPosition(FVector & OutPosition) const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084632"></a>

## IRewindDebugger::SetRootObjectPosition

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 189 · prototype

```
void IRewindDebugger::SetRootObjectPosition(const TOptional<FVector> & InPosition)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084633"></a>

## IRewindDebugger::GetTargetActorPosition

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 192 · function

```
bool IRewindDebugger::GetTargetActorPosition(FVector & OutPosition) const
```

Возвращает результат GetRootObjectPosition с аргументами OutPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает GetRootObjectPosition(OutPosition)
```

<a id="sym-1084634"></a>

## IRewindDebugger::GetWorldToVisualize

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 198 · prototype

```
UWorld * IRewindDebugger::GetWorldToVisualize() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084635"></a>

## IRewindDebugger::IsRecording

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 201 · prototype

```
bool IRewindDebugger::IsRecording() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084636"></a>

## IRewindDebugger::IsTraceFileLoaded

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 205 · function

```
bool IRewindDebugger::IsTraceFileLoaded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 205–208

```
207 Возвращает false
```

<a id="sym-1084637"></a>

## IRewindDebugger::IsPIESimulating

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 211 · prototype

```
bool IRewindDebugger::IsPIESimulating() const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084638"></a>

## IRewindDebugger::GetRecordingDuration

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 214 · prototype

```
double IRewindDebugger::GetRecordingDuration() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084639"></a>

## IRewindDebugger::OpenDetailsPanel

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 217 · prototype

```
void IRewindDebugger::OpenDetailsPanel()
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084640"></a>

## IRewindDebugger::FindTypedOuterInfo

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 221 · function

```
const FObjectInfo * IRewindDebugger::FindTypedOuterInfo(TNotNull<const IGameplayProvider * > GameplayProvider,uint64 ObjectId) const
```

AST · строки 221–224

```
223 Возвращает FindTypedOuterInfo(T::StaticClass(), GameplayProvider, ObjectId)
```

<a id="sym-1084641"></a>

## IRewindDebugger::FindTypedOuterInfo

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 227 · prototype

```
const FObjectInfo * IRewindDebugger::FindTypedOuterInfo(TNotNull<const UStruct * > Type,TNotNull<const IGameplayProvider * > GameplayProvider,uint64 ObjectId) const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084642"></a>

## IRewindDebugger::FindOwningActorInfo

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 230 · function

```
const FObjectInfo * IRewindDebugger::FindOwningActorInfo(const IGameplayProvider * GameplayProvider,uint64 ObjectId) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 230–233

```
232 Возвращает nullptr
```

<a id="sym-1084643"></a>

## IRewindDebugger::ShouldDisplayWorld

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 235 · prototype

```
bool IRewindDebugger::ShouldDisplayWorld(uint64 WorldId)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084644"></a>

## IRewindDebugger::Instance

Source/Editor/RewindDebuggerInterface/Public/IRewindDebugger.h, строка 238 · prototype

```
IRewindDebugger * IRewindDebugger::Instance()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084599)

Комментарий исходника

```
@return the current IRewindDebugger instance
```

<a id="sym-1084645"></a>

## IRewindDebuggerDoubleClickHandler::GetTargetTypeName

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerDoubleClickHandler.h, строка 18 · prototype

```
FName IRewindDebuggerDoubleClickHandler::GetTargetTypeName() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084646"></a>

## IRewindDebuggerDoubleClickHandler::HandleDoubleClick

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerDoubleClickHandler.h, строка 21 · prototype

```
bool IRewindDebuggerDoubleClickHandler::HandleDoubleClick(IRewindDebugger * IRewindDebugger)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084647"></a>

## IRewindDebuggerExtension::GetName

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerExtension.h, строка 24 · function

```
FString IRewindDebuggerExtension::GetName()
```

Возвращает результат TEXT с аргументами "RewindDebugger Extension". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает TEXT("RewindDebugger Extension")
```

<a id="sym-1084648"></a>

## IRewindDebuggerExtension::Update

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerExtension.h, строка 30 · function

```
void IRewindDebuggerExtension::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1084649"></a>

## IRewindDebuggerExtension::AnalysisSessionOpened

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerExtension.h, строка 35 · function

```
void IRewindDebuggerExtension::AnalysisSessionOpened(IRewindDebugger * RewindDebugger)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1084650"></a>

## IRewindDebuggerExtension::AnalysisSessionClosed

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerExtension.h, строка 40 · function

```
void IRewindDebuggerExtension::AnalysisSessionClosed(IRewindDebugger * RewindDebugger)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1084651"></a>

## IRewindDebuggerExtension::RecordingStarted

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerExtension.h, строка 45 · function

```
void IRewindDebuggerExtension::RecordingStarted(IRewindDebugger * RewindDebugger)
```

Границы Ctags · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1084652"></a>

## IRewindDebuggerExtension::RecordingStopped

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerExtension.h, строка 50 · function

```
void IRewindDebuggerExtension::RecordingStopped(IRewindDebugger * RewindDebugger)
```

Границы Ctags · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1084653"></a>

## IRewindDebuggerExtension::Clear

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerExtension.h, строка 55 · function

```
void IRewindDebuggerExtension::Clear(IRewindDebugger * RewindDebugger)
```

Границы Ctags · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1084654"></a>

## IRewindDebuggerExtension::OnTrackListChanged

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerExtension.h, строка 60 · function

```
void IRewindDebuggerExtension::OnTrackListChanged(IRewindDebugger * RewindDebugger)
```

Границы Ctags · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1084655"></a>

## IRewindDebuggerModule::GetMainTabName

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerModule.h, строка 16 · prototype

```
FName IRewindDebuggerModule::GetMainTabName() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084656"></a>

## IRewindDebuggerModule::GetDetailsTabName

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerModule.h, строка 19 · prototype

```
FName IRewindDebuggerModule::GetDetailsTabName() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084657"></a>

## IRewindDebuggerModule::GetMainToolbarName

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerModule.h, строка 22 · prototype

```
FName IRewindDebuggerModule::GetMainToolbarName() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084658"></a>

## IRewindDebuggerModule::GetPreviewMenuName

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerModule.h, строка 25 · prototype

```
FName IRewindDebuggerModule::GetPreviewMenuName() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084659"></a>

## IRewindDebuggerModule::SpawnRewindDebuggerTab

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerModule.h, строка 27 · prototype

```
TSharedRef<SDockTab> IRewindDebuggerModule::SpawnRewindDebuggerTab(const FSpawnTabArgs & SpawnTabArgs)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084660"></a>

## IRewindDebuggerModule::SpawnRewindDebuggerDetailsTab

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerModule.h, строка 28 · prototype

```
TSharedRef<SDockTab> IRewindDebuggerModule::SpawnRewindDebuggerDetailsTab(const FSpawnTabArgs & SpawnTabArgs)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084661"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::~IRewindDebuggerTrackCreator

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 38 · prototype

```
RewindDebugger::IRewindDebuggerTrackCreator::~IRewindDebuggerTrackCreator()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084662"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::GetTargetTypeName

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 41 · function

```
FName RewindDebugger::IRewindDebuggerTrackCreator::GetTargetTypeName() const
```

Возвращает результат GetTargetTypeNameInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает GetTargetTypeNameInternal()
```

<a id="sym-1084663"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::GetName

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 47 · function

```
FName RewindDebugger::IRewindDebuggerTrackCreator::GetName() const
```

Возвращает результат GetNameInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GetNameInternal()
```

<a id="sym-1084664"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::GetSortOrderPriority

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 53 · function

```
int32 RewindDebugger::IRewindDebuggerTrackCreator::GetSortOrderPriority() const
```

Возвращает результат GetSortOrderPriorityInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает GetSortOrderPriorityInternal()
```

<a id="sym-1084665"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::HasDebugInfo

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 62 · function

```
bool RewindDebugger::IRewindDebuggerTrackCreator::HasDebugInfo(const FObjectId & ObjectId) const
```

Возвращает результат HasDebugInfoInternal с аргументами ObjectId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает HasDebugInfoInternal(ObjectId)
```

<a id="sym-1084666"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::HasDebugInfo

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 68 · function

```
bool RewindDebugger::IRewindDebuggerTrackCreator::HasDebugInfo(uint64 ObjectId) const
```

AST с фрагментами · строки 68–73

```
70 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return HasDebugInfoInternal(ObjectId);
72 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1084667"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::CreateTrack

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 79 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> RewindDebugger::IRewindDebuggerTrackCreator::CreateTrack(const FObjectId & ObjectId) const
```

Возвращает результат CreateTrackInternal с аргументами ObjectId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает CreateTrackInternal(ObjectId)
```

<a id="sym-1084668"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::CreateTrack

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 85 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> RewindDebugger::IRewindDebuggerTrackCreator::CreateTrack(uint64 ObjectId) const
```

AST с фрагментами · строки 85–90

```
87 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CreateTrackInternal(ObjectId);
89 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1084669"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::GetTrackTypes

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 92 · function

```
void RewindDebugger::IRewindDebuggerTrackCreator::GetTrackTypes(TArray<FRewindDebuggerTrackType> & Types) const
```

Возвращает результат GetTrackTypesInternal с аргументами Types. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает GetTrackTypesInternal(Types)
```

<a id="sym-1084670"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::IsCreatingPrimaryChildTrack

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 98 · function

```
bool RewindDebugger::IRewindDebuggerTrackCreator::IsCreatingPrimaryChildTrack() const
```

Возвращает результат IsCreatingPrimaryChildTrackInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает IsCreatingPrimaryChildTrackInternal()
```

<a id="sym-1084671"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::GetTargetTypeNameInternal

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 106 · function

```
FName RewindDebugger::IRewindDebuggerTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 106–109

```
108 Возвращает "Object"
```

<a id="sym-1084672"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::GetNameInternal

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 112 · function

```
FName RewindDebugger::IRewindDebuggerTrackCreator::GetNameInternal() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает FName()
```

<a id="sym-1084673"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::GetSortOrderPriorityInternal

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 118 · function

```
int32 RewindDebugger::IRewindDebuggerTrackCreator::GetSortOrderPriorityInternal() const
```

AST · строки 118–121

```
120 Возвращает 0
```

<a id="sym-1084674"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::GetTrackTypesInternal

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 124 · function

```
void RewindDebugger::IRewindDebuggerTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

Границы Ctags · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-1084675"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::HasDebugInfoInternal

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 129 · function

```
bool RewindDebugger::IRewindDebuggerTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–132

```
131 Возвращает true
```

<a id="sym-1084676"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::HasDebugInfoInternal

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 135 · function

```
bool RewindDebugger::IRewindDebuggerTrackCreator::HasDebugInfoInternal(uint64 InObjectId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 135–138

```
137 Возвращает true
```

<a id="sym-1084677"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::CreateTrackInternal

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 140 · function

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::IRewindDebuggerTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

AST · строки 140–143

```
142 Возвращает TSharedPtr<FRewindDebuggerTrack>()
```

<a id="sym-1084678"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::CreateTrackInternal

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 146 · function

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::IRewindDebuggerTrackCreator::CreateTrackInternal(uint64 InObjectId) const
```

AST · строки 146–149

```
148 Возвращает TSharedPtr<FRewindDebuggerTrack>()
```

<a id="sym-1084679"></a>

## RewindDebugger::IRewindDebuggerTrackCreator::IsCreatingPrimaryChildTrackInternal

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerTrackCreator.h, строка 151 · function

```
bool RewindDebugger::IRewindDebuggerTrackCreator::IsCreatingPrimaryChildTrackInternal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–154

```
153 Возвращает false
```

<a id="sym-1084680"></a>

## IRewindDebuggerView::GetName

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerView.h, строка 13 · prototype

```
FName IRewindDebuggerView::GetName() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084681"></a>

## IRewindDebuggerView::GetObjectId

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerView.h, строка 16 · prototype

```
uint64 IRewindDebuggerView::GetObjectId() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084682"></a>

## IRewindDebuggerView::SetTimeMarker

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerView.h, строка 19 · prototype

```
void IRewindDebuggerView::SetTimeMarker(double InTimeMarker)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084683"></a>

## IRewindDebuggerViewCreator::GetTargetTypeName

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerViewCreator.h, строка 23 · prototype

```
FName IRewindDebuggerViewCreator::GetTargetTypeName() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084684"></a>

## IRewindDebuggerViewCreator::HasDebugInfo

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerViewCreator.h, строка 26 · function

```
bool IRewindDebuggerViewCreator::HasDebugInfo(uint64 ObjectId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-1084685"></a>

## IRewindDebuggerViewCreator::GetName

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerViewCreator.h, строка 32 · prototype

```
FName IRewindDebuggerViewCreator::GetName() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084686"></a>

## IRewindDebuggerViewCreator::GetTitle

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerViewCreator.h, строка 35 · prototype

```
FText IRewindDebuggerViewCreator::GetTitle() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084687"></a>

## IRewindDebuggerViewCreator::GetIcon

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerViewCreator.h, строка 38 · prototype

```
FSlateIcon IRewindDebuggerViewCreator::GetIcon() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084688"></a>

## IRewindDebuggerViewCreator::CreateDebugView

Source/Editor/RewindDebuggerInterface/Public/IRewindDebuggerViewCreator.h, строка 41 · prototype

```
TSharedPtr<IRewindDebuggerView> IRewindDebuggerViewCreator::CreateDebugView(uint64 ObjectId,double CurrentTime,const TraceServices::IAnalysisSession & InAnalysisSession) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1084689"></a>

## RewindDebugger::ENUM_CLASS_FLAGS

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 28 · prototype

```
RewindDebugger::ENUM_CLASS_FLAGS(ETrackHiddenFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1084690"></a>

## RewindDebugger::FRewindDebuggerTrack::FRewindDebuggerTrack

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 48 · function

```
RewindDebugger::FRewindDebuggerTrack::FRewindDebuggerTrack()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1084691"></a>

## RewindDebugger::FRewindDebuggerTrack::~FRewindDebuggerTrack

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 52 · prototype

```
RewindDebugger::FRewindDebuggerTrack::~FRewindDebuggerTrack()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084692"></a>

## RewindDebugger::FRewindDebuggerTrack::GetIsExpanded

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 54 · function

```
bool RewindDebugger::FRewindDebuggerTrack::GetIsExpanded() const
```

AST · строки 54–57

```
56 Возвращает bExpanded
```

<a id="sym-1084693"></a>

## RewindDebugger::FRewindDebuggerTrack::SetIsExpanded

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 59 · function

```
void RewindDebugger::FRewindDebuggerTrack::SetIsExpanded(const bool bIsExpanded)
```

Выполняет присваивание bExpanded из bIsExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в bExpanded значение bIsExpanded
```

<a id="sym-1084694"></a>

## RewindDebugger::FRewindDebuggerTrack::GetIsSelected

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 64 · function

```
bool RewindDebugger::FRewindDebuggerTrack::GetIsSelected() const
```

AST · строки 64–67

```
66 Возвращает bSelected
```

<a id="sym-1084695"></a>

## RewindDebugger::FRewindDebuggerTrack::SetIsSelected

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 69 · function

```
void RewindDebugger::FRewindDebuggerTrack::SetIsSelected(const bool bIsSelected)
```

Выполняет присваивание bSelected из bIsSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в bSelected значение bIsSelected
```

<a id="sym-1084696"></a>

## RewindDebugger::FRewindDebuggerTrack::GetIsTreeHovered

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 74 · function

```
bool RewindDebugger::FRewindDebuggerTrack::GetIsTreeHovered() const
```

AST · строки 74–77

```
76 Возвращает bTreeHovered
```

<a id="sym-1084697"></a>

## RewindDebugger::FRewindDebuggerTrack::SetIsTreeHovered

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 79 · function

```
void RewindDebugger::FRewindDebuggerTrack::SetIsTreeHovered(const bool bIsHovered)
```

Выполняет присваивание bTreeHovered из bIsHovered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в bTreeHovered значение bIsHovered
```

<a id="sym-1084698"></a>

## RewindDebugger::FRewindDebuggerTrack::GetIsTrackHovered

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 84 · function

```
bool RewindDebugger::FRewindDebuggerTrack::GetIsTrackHovered() const
```

AST · строки 84–87

```
86 Возвращает bTrackHovered
```

<a id="sym-1084699"></a>

## RewindDebugger::FRewindDebuggerTrack::SetIsTrackHovered

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 89 · function

```
void RewindDebugger::FRewindDebuggerTrack::SetIsTrackHovered(const bool bIsHovered)
```

Выполняет присваивание bTrackHovered из bIsHovered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в bTrackHovered значение bIsHovered
```

<a id="sym-1084700"></a>

## RewindDebugger::FRewindDebuggerTrack::GetIsHovered

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 94 · function

```
bool RewindDebugger::FRewindDebuggerTrack::GetIsHovered() const
```

AST · строки 94–97

```
96 Возвращает bTrackHovered || bTreeHovered
```

<a id="sym-1084701"></a>

## RewindDebugger::FRewindDebuggerTrack::Update

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 100 · function

```
bool RewindDebugger::FRewindDebuggerTrack::Update()
```

Возвращает результат UpdateInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает UpdateInternal()
```

<a id="sym-1084702"></a>

## RewindDebugger::FRewindDebuggerTrack::GetTimelineView

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 106 · function

```
TSharedPtr<SWidget> RewindDebugger::FRewindDebuggerTrack::GetTimelineView()
```

Возвращает результат GetTimelineViewInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает GetTimelineViewInternal()
```

<a id="sym-1084703"></a>

## RewindDebugger::FRewindDebuggerTrack::GetDetailsView

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 112 · function

```
TSharedPtr<SWidget> RewindDebugger::FRewindDebuggerTrack::GetDetailsView()
```

Возвращает результат GetDetailsViewInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает GetDetailsViewInternal()
```

<a id="sym-1084704"></a>

## RewindDebugger::FRewindDebuggerTrack::GetName

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 118 · function

```
FName RewindDebugger::FRewindDebuggerTrack::GetName() const
```

Возвращает результат GetNameInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает GetNameInternal()
```

<a id="sym-1084705"></a>

## RewindDebugger::FRewindDebuggerTrack::GetIcon

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 124 · function

```
FSlateIcon RewindDebugger::FRewindDebuggerTrack::GetIcon()
```

Возвращает результат GetIconInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает GetIconInternal()
```

<a id="sym-1084706"></a>

## RewindDebugger::FRewindDebuggerTrack::GetDisplayName

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 130 · function

```
FText RewindDebugger::FRewindDebuggerTrack::GetDisplayName() const
```

Возвращает результат GetDisplayNameInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает GetDisplayNameInternal()
```

<a id="sym-1084707"></a>

## RewindDebugger::FRewindDebuggerTrack::GetUObjectId

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 136 · function

```
uint64 RewindDebugger::FRewindDebuggerTrack::GetUObjectId() const
```

Возвращает результат GetObjectIdInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает GetObjectIdInternal()
```

<a id="sym-1084708"></a>

## RewindDebugger::FRewindDebuggerTrack::GetObjectId

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 142 · function

```
uint64 RewindDebugger::FRewindDebuggerTrack::GetObjectId() const
```

Возвращает результат GetUObjectId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает GetUObjectId()
```

<a id="sym-1084709"></a>

## RewindDebugger::FRewindDebuggerTrack::GetAssociatedObjectId

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 148 · function

```
FObjectId RewindDebugger::FRewindDebuggerTrack::GetAssociatedObjectId() const
```

AST · строки 148–151

```
150 Возвращает FObjectId(GetObjectIdInternal())
```

<a id="sym-1084710"></a>

## RewindDebugger::FRewindDebuggerTrack::GetStepCommandTooltip

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 154 · function

```
FText RewindDebugger::FRewindDebuggerTrack::GetStepCommandTooltip(const EStepMode StepMode) const
```

Возвращает результат GetStepCommandTooltipInternal с аргументами StepMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает GetStepCommandTooltipInternal(StepMode)
```

<a id="sym-1084711"></a>

## RewindDebugger::FRewindDebuggerTrack::GetStepFrameTime

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 161 · function

```
TOptional<double> RewindDebugger::FRewindDebuggerTrack::GetStepFrameTime(const EStepMode StepMode,const double CurrentScrubTime) const
```

AST с фрагментами · строки 161–166

```
163 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetStepFrameTimeInternal(StepMode, CurrentScrubTime);
165 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1084712"></a>

## RewindDebugger::FRewindDebuggerTrack::GetStepFrameTime

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 169 · function

```
TOptional<double> RewindDebugger::FRewindDebuggerTrack::GetStepFrameTime(const EStepMode StepMode,const FScrubTimeInformation & CurrentScrubTime) const
```

Возвращает результат GetStepFrameTimeInternal с аргументами StepMode, CurrentScrubTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает GetStepFrameTimeInternal(StepMode, CurrentScrubTime)
```

<a id="sym-1084713"></a>

## RewindDebugger::FRewindDebuggerTrack::Visit

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 178 · function

```
EVisitResult RewindDebugger::FRewindDebuggerTrack::Visit(TSharedPtr<FRewindDebuggerTrack> Track,TFunction<EVisitResult (TSharedPtr<FRewindDebuggerTrack> SubTrack)> IteratorFunction)
```

AST · строки 178–186

```
180 Если (IteratorFunction(Track) == EVisitResult::Break)
182   Возвращает EVisitResult::Break
185 Возвращает Track->Visit(IteratorFunction)
```

<a id="sym-1084714"></a>

## RewindDebugger::FRewindDebuggerTrack::Visit

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 192 · function

```
EVisitResult RewindDebugger::FRewindDebuggerTrack::Visit(TFunction<EVisitResult (TSharedPtr<FRewindDebuggerTrack> SubTrack)> IteratorFunction)
```

AST · строки 192–214

```
196 Объявляет — TArray<TSharedPtr<FRewindDebuggerTrack>> Children;
197 Перебор — for (const TSharedPtr<FRewindDebuggerTrack>& Track : GetChildrenInternal(Children))
199   Если (Visit(Track, IteratorFunction) == EVisitResult::Break)
201     Возвращает EVisitResult::Break
205 Перебор — for (const TSharedPtr<FRewindDebuggerTrack>& Track : Children)
207   Если (Visit(Track, IteratorFunction) == EVisitResult::Break)
209     Возвращает EVisitResult::Break
213 Возвращает EVisitResult::Continue
```

<a id="sym-1084715"></a>

## RewindDebugger::FRewindDebuggerTrack::IterateSubTracks

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 218 · function

```
void RewindDebugger::FRewindDebuggerTrack::IterateSubTracks(TFunction<void (TSharedPtr<FRewindDebuggerTrack> SubTrack)> IteratorFunction) const
```

AST · строки 218–232

```
222 Объявляет — TArray<TSharedPtr<FRewindDebuggerTrack>> Children;
223 Перебор — for (const TSharedPtr<FRewindDebuggerTrack>& Track : GetChildrenInternal(Children))
225   Вызывает IteratorFunction(Track)
228 Перебор — for (const TSharedPtr<FRewindDebuggerTrack>& Track : Children)
230   Вызывает IteratorFunction(Track)
```

<a id="sym-1084716"></a>

## RewindDebugger::FRewindDebuggerTrack::HasDebugData

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 235 · function

```
bool RewindDebugger::FRewindDebuggerTrack::HasDebugData() const
```

Возвращает результат HasDebugDataInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает HasDebugDataInternal()
```

<a id="sym-1084717"></a>

## RewindDebugger::FRewindDebuggerTrack::HandleDoubleClick

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 241 · function

```
bool RewindDebugger::FRewindDebuggerTrack::HandleDoubleClick()
```

Возвращает результат HandleDoubleClickInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает HandleDoubleClickInternal()
```

<a id="sym-1084718"></a>

## RewindDebugger::FRewindDebuggerTrack::SetHiddenFlag

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 246 · function

```
void RewindDebugger::FRewindDebuggerTrack::SetHiddenFlag(const ETrackHiddenFlags Flag)
```

Передаёт управление EnumAddFlags с аргументами HiddenFlags, Flag. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает EnumAddFlags(HiddenFlags, Flag)
```

<a id="sym-1084719"></a>

## RewindDebugger::FRewindDebuggerTrack::UnsetHiddenFlag

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 251 · function

```
void RewindDebugger::FRewindDebuggerTrack::UnsetHiddenFlag(const ETrackHiddenFlags Flag)
```

Передаёт управление EnumRemoveFlags с аргументами HiddenFlags, Flag. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает EnumRemoveFlags(HiddenFlags, Flag)
```

<a id="sym-1084720"></a>

## RewindDebugger::FRewindDebuggerTrack::HasAnyFlags

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 256 · function

```
bool RewindDebugger::FRewindDebuggerTrack::HasAnyFlags(const ETrackHiddenFlags Flags) const
```

Возвращает результат EnumHasAnyFlags с аргументами HiddenFlags, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает EnumHasAnyFlags(HiddenFlags, Flags)
```

<a id="sym-1084721"></a>

## RewindDebugger::FRewindDebuggerTrack::IsVisible

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 261 · function

```
bool RewindDebugger::FRewindDebuggerTrack::IsVisible() const
```

Результат определяет оператор == для левого операнда HiddenFlags и правого операнда ETrackHiddenFlags::None.

AST · строки 261–264

```
263 Возвращает HiddenFlags == ETrackHiddenFlags::None
```

<a id="sym-1084722"></a>

## RewindDebugger::FRewindDebuggerTrack::SetIsVisible

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 267 · function

```
void RewindDebugger::FRewindDebuggerTrack::SetIsVisible(const bool bInIsVisible)
```

AST · строки 267–277

```
269 Если (bInIsVisible)
271   Вызывает UnsetHiddenFlag(ETrackHiddenFlags::HiddenByCode)
273 Иначе
275   Вызывает SetHiddenFlag(ETrackHiddenFlags::HiddenByCode)
```

<a id="sym-1084723"></a>

## RewindDebugger::FRewindDebuggerTrack::BuildContextMenu

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 280 · function

```
void RewindDebugger::FRewindDebuggerTrack::BuildContextMenu(FToolMenuSection & InMenuSection)
```

Границы Ctags · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-1084724"></a>

## RewindDebugger::FRewindDebuggerTrack::UpdateInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 284 · function

```
bool RewindDebugger::FRewindDebuggerTrack::UpdateInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 284–287

```
286 Возвращает false
```

<a id="sym-1084725"></a>

## RewindDebugger::FRewindDebuggerTrack::GetTimelineViewInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 289 · function

```
TSharedPtr<SWidget> RewindDebugger::FRewindDebuggerTrack::GetTimelineViewInternal()
```

AST · строки 289–292

```
291 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1084726"></a>

## RewindDebugger::FRewindDebuggerTrack::GetDetailsViewInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 294 · function

```
TSharedPtr<SWidget> RewindDebugger::FRewindDebuggerTrack::GetDetailsViewInternal()
```

AST · строки 294–297

```
296 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1084727"></a>

## RewindDebugger::FRewindDebuggerTrack::GetIconInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 299 · function

```
FSlateIcon RewindDebugger::FRewindDebuggerTrack::GetIconInternal()
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает FSlateIcon()
```

<a id="sym-1084728"></a>

## RewindDebugger::FRewindDebuggerTrack::GetNameInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 304 · function

```
FName RewindDebugger::FRewindDebuggerTrack::GetNameInternal() const
```

AST · строки 304–307

```
306 Возвращает ""
```

<a id="sym-1084729"></a>

## RewindDebugger::FRewindDebuggerTrack::GetDisplayNameInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 309 · function

```
FText RewindDebugger::FRewindDebuggerTrack::GetDisplayNameInternal() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает FText()
```

<a id="sym-1084730"></a>

## RewindDebugger::FRewindDebuggerTrack::GetObjectIdInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 314 · function

```
uint64 RewindDebugger::FRewindDebuggerTrack::GetObjectIdInternal() const
```

AST · строки 314–317

```
316 Возвращает {}
```

<a id="sym-1084731"></a>

## RewindDebugger::FRewindDebuggerTrack::HasDebugDataInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 319 · function

```
bool RewindDebugger::FRewindDebuggerTrack::HasDebugDataInternal() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 319–322

```
321 Возвращает true
```

<a id="sym-1084732"></a>

## RewindDebugger::FRewindDebuggerTrack::GetStepCommandTooltipInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 324 · function

```
FText RewindDebugger::FRewindDebuggerTrack::GetStepCommandTooltipInternal(EStepMode) const
```

AST · строки 324–327

```
326 Возвращает {}
```

<a id="sym-1084733"></a>

## RewindDebugger::FRewindDebuggerTrack::GetStepFrameTimeInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 330 · function

```
TOptional<double> RewindDebugger::FRewindDebuggerTrack::GetStepFrameTimeInternal(EStepMode,const double) const
```

AST · строки 330–333

```
332 Возвращает {}
```

<a id="sym-1084734"></a>

## RewindDebugger::FRewindDebuggerTrack::GetStepFrameTimeInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 335 · function

```
TOptional<double> RewindDebugger::FRewindDebuggerTrack::GetStepFrameTimeInternal(EStepMode,const FScrubTimeInformation &) const
```

AST · строки 335–338

```
337 Возвращает {}
```

<a id="sym-1084735"></a>

## RewindDebugger::FRewindDebuggerTrack::IterateSubTracksInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 341 · function

```
void RewindDebugger::FRewindDebuggerTrack::IterateSubTracksInternal(TFunction<void (TSharedPtr<FRewindDebuggerTrack> SubTrack)> IteratorFunction)
```

AST · строки 341–343

```
342 Пустое тело функции.
```

<a id="sym-1084736"></a>

## RewindDebugger::FRewindDebuggerTrack::GetChildrenInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 351 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FRewindDebuggerTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 351–354

```
353 Возвращает {}
```

<a id="sym-1084737"></a>

## RewindDebugger::FRewindDebuggerTrack::HandleDoubleClickInternal

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTrack.h, строка 356 · function

```
bool RewindDebugger::FRewindDebuggerTrack::HandleDoubleClickInternal()
```

AST · строки 356–360

```
358 Вызывает IRewindDebugger::Instance()->OpenDetailsPanel()
359 Возвращает true
```

<a id="sym-1084738"></a>

## RewindDebugger::FObjectId::FObjectId

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTypes.h, строка 19 · prototype

```
RewindDebugger::FObjectId::FObjectId()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084739"></a>

## RewindDebugger::FObjectId::FObjectId

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTypes.h, строка 21 · function

```
RewindDebugger::FObjectId::FObjectId(const uint64 MainId)
```

AST · строки 21–24

```
22 Инициализирует — : ObjectId(MainId)
23 Пустое тело функции.
```

<a id="sym-1084740"></a>

## RewindDebugger::FObjectId::GetMainId

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTypes.h, строка 30 · function

```
uint64 RewindDebugger::FObjectId::GetMainId() const
```

AST · строки 30–33

```
32 Возвращает ObjectId
```

<a id="sym-1084741"></a>

## RewindDebugger::FObjectId::IsSet

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTypes.h, строка 38 · function

```
bool RewindDebugger::FObjectId::IsSet() const
```

Результат определяет оператор != для левого операнда ObjectId и правого операнда InvalidId.

AST · строки 38–41

```
40 Возвращает ObjectId != InvalidId
```

<a id="sym-1084742"></a>

## RewindDebugger::FObjectId::operator ==

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTypes.h, строка 43 · prototype

```
bool RewindDebugger::FObjectId::operator ==(const FObjectId & Other) const
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1084743"></a>

## RewindDebugger::FObjectId::operator <

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTypes.h, строка 45 · function

```
bool RewindDebugger::FObjectId::operator <(const FObjectId & Other) const
```

Результат определяет оператор < для левого операнда ObjectId и правого операнда Other.ObjectId.

AST · строки 45–48

```
47 Возвращает ObjectId < Other.ObjectId
```

<a id="sym-1084744"></a>

## RewindDebugger::LexToString

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTypes.h, строка 50 · function

```
FString RewindDebugger::LexToString(const FObjectId & ObjectIdentifier)
```

AST · строки 50–58

```
52 Если (ObjectIdentifier.ObjectId == InvalidId)
54   Возвращает TEXT("Invalid")
57 Возвращает FString::Printf(TEXT("[%llX]"), ObjectIdentifier.ObjectId)
```

<a id="sym-1084745"></a>

## RewindDebugger::GetTypeHash

Source/Editor/RewindDebuggerInterface/Public/RewindDebuggerTypes.h, строка 60 · function

```
uint32 RewindDebugger::GetTypeHash(const FObjectId Identifier)
```

Возвращает результат GetTypeHash с аргументами Identifier.ObjectId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает GetTypeHash(Identifier.ObjectId)
```

<a id="sym-1084746"></a>

## SEventTimelineView::SLATE_BEGIN_ARGS

Source/Editor/RewindDebuggerInterface/Public/SEventTimelineView.h, строка 68 · function

```
SEventTimelineView::SLATE_BEGIN_ARGS(SEventTimelineView)
```

AST · строки 68–72

```
69 Инициализирует — : _ViewRange(TRange<double>(0, 10)) , _DesiredSize(FVector2D(100.f, 20.f))
71 Пустое тело функции.
```

<a id="sym-1084747"></a>

## SEventTimelineView::SLATE_ATTRIBUTE

Source/Editor/RewindDebuggerInterface/Public/SEventTimelineView.h, строка 74 · prototype

```
SEventTimelineView::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
View time range
```

<a id="sym-1084748"></a>

## SEventTimelineView::SLATE_ATTRIBUTE

Source/Editor/RewindDebuggerInterface/Public/SEventTimelineView.h, строка 77 · prototype

```
SEventTimelineView::SLATE_ATTRIBUTE(TSharedPtr<FTimelineEventData>,EventData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Data for events to render
```

<a id="sym-1084749"></a>

## SEventTimelineView::SLATE_ATTRIBUTE

Source/Editor/RewindDebuggerInterface/Public/SEventTimelineView.h, строка 80 · prototype

```
SEventTimelineView::SLATE_ATTRIBUTE(FVector2D,DesiredSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Desired widget size
```

<a id="sym-1084750"></a>

## SEventTimelineView::SLATE_END_ARGS

Source/Editor/RewindDebuggerInterface/Public/SEventTimelineView.h, строка 82 · prototype

```
SEventTimelineView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1084751"></a>

## SEventTimelineView::ComputeDesiredSize

Source/Editor/RewindDebuggerInterface/Public/SEventTimelineView.h, строка 94 · prototype

```
UE_API FVector2D SEventTimelineView::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084602)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-1084752"></a>

## SEventTimelineView::OnPaint

Source/Editor/RewindDebuggerInterface/Public/SEventTimelineView.h, строка 95 · prototype

```
UE_API int32 SEventTimelineView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084601)

<a id="sym-1084753"></a>

## SEventTimelineView::PaintEvents

Source/Editor/RewindDebuggerInterface/Public/SEventTimelineView.h, строка 103 · prototype

```
UE_API int32 SEventTimelineView::PaintEvents(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084603)

<a id="sym-1084754"></a>

## SvgDistanceFieldGenerate

Source/Editor/SVGDistanceField/Private/SvgDistanceFieldGenerate.cpp, строка 28 · function

```
bool SvgDistanceFieldGenerate(TArrayView64<const char> InSvgData,const FSvgDistanceFieldConfiguration & InConfiguration,FDistanceFieldImage & OutDistanceFieldImage)
```

AST · строки 28–184

```
30 Объявляет — float OuterUnitSpread = 0.f;
31 Объявляет — float InnerUnitSpread = 0.f;
32 Объявляет — float OuterPxSpread = 0.f;
33 Объявляет — float InnerPxSpread = 0.f;
35 Выбор ветви — switch (InConfiguration.DistanceSpreadUnits)
37   Ветка ESvgDistanceFieldUnits::SvgUnits
38     Записывает в OuterUnitSpread значение .5f*InConfiguration.BaseDistanceSpread + InConfiguration.ExtraOuterDistanceSpread
39     Записывает в InnerUnitSpread значение .5f*InConfiguration.BaseDistanceSpread + InConfiguration.ExtraInnerDistanceSpread
40     Выходит из ближайшего цикла или switch — break;
41   Ветка ESvgDistanceFieldUnits::OutputPixels
42     Записывает в OuterPxSpread значение .5f*InConfiguration.BaseDistanceSpread + InConfiguration.ExtraOuterDistanceSpread
43     Записывает в InnerPxSpread значение .5f*InConfiguration.BaseDistanceSpread + InConfiguration.ExtraInnerDistanceSpread
44     Выходит из ближайшего цикла или switch — break;
45   Ветка ESvgDistanceFieldUnits::ProportionalToMaxDimension
46     Записывает в OuterPxSpread значение InnerPxSpread = (float) FMath::Max(InConfiguration.OutputWidth, InConfiguration.OutputHeight)
47     Обновляет OuterPxSpread операцией *= с .5f*InConfiguration.BaseDistanceSpread + InConfiguration.ExtraOuterDistanceSpread
48     Обновляет InnerPxSpread операцией *= с .5f*InConfiguration.BaseDistanceSpread + InConfiguration.ExtraInnerDistanceSpread
49   Ветка default
50     Вызывает checkNoEntry()
51     Возвращает false
54 Объявляет — const float MiterLimit = InConfiguration.DistanceFieldType != ESvgDistanceFieldType::Simple ? InConfiguration.MiterLimit : 0.f;
56 Если (!( OuterUnitSpread + InnerUnitSpread >= 0.f && OuterPxSpread + InnerPxSpread >= 0.f && (OuterUnitSpread + InnerUnitSpread > 0.f || OuterPxSpread + InnerPxSpread > 0.f) && InConfiguration.OutputWidth > 0 && InConfiguration.OutputHeight > 0 && InConfiguration.MiterLimit >= 0.f //-V1051 ))
64   Возвращает false
67 Объявляет — msdfgen::Shape SvgShape;
68 Объявляет — msdfgen::Shape::Bounds SvgViewBox = { };
69 Объявляет — const int ParseResult = msdfgen::parseSvgShape(SvgShape, SvgViewBox, InSvgData.GetData(), InSvgData.Num());
70 Если (!(ParseResult&msdfgen::SVG_IMPORT_SUCCESS_FLAG))
72   Возвращает false
74 Записывает в SvgShape.inverseYAxis значение !SvgShape.inverseYAxis
76 Объявляет — msdfgen::Shape::Bounds Bounds = { };
77 Если (InConfiguration.ScaleMode == ESvgDistanceFieldScaleMode::FitBoundingBox || InConfiguration.PlacementMode == ESvgDistanceFieldPlacementMode::CenterBoundingBox)
79   Записывает в Bounds значение SvgShape.getBounds(OuterUnitSpread, OuterUnitSpread > 0.f ? MiterLimit : 0.f)
82 Объявляет — float Scale = 1.f;
83 Объявляет — msdfgen::Vector2 Translate;
84 Объявляет — msdfgen::MSDFGeneratorConfig MsdfgenConfig;
85 Записывает в MsdfgenConfig.overlapSupport значение false
86 Выбор ветви — switch (InConfiguration.ScaleMode)
88   Ветка ESvgDistanceFieldScaleMode::ExplicitScale
89     Записывает в Scale значение InConfiguration.Scale
90     Выходит из ближайшего цикла или switch — break;
91   Ветка ESvgDistanceFieldScaleMode::FitCanvas
92     Записывает в Scale значение FMath::Min( (float) InConfiguration.OutputWidth / (float) (SvgViewBox.r - SvgViewBox.l), (float) InConfiguration.OutputHeight / (float) (SvgViewBox.t - SvgViewBox.b) )
96     Выходит из ближайшего цикла или switch — break;
97   Ветка ESvgDistanceFieldScaleMode::FitPaddedCanvas
98     Записывает в Scale значение FMath::Min( ((float) InConfiguration.OutputWidth - 2.f*OuterPxSpread) / ((float) (SvgViewBox.r-SvgViewBox.l) + 2.f*OuterUnitSpread), ((float) InConfiguration.OutputHeight - 2.f*OuterPxSpread) / ((float) (SvgViewBox.t-SvgViewBox.b) + 2.f*OuterUnitSpread) )
102     Выходит из ближайшего цикла или switch — break;
103   Ветка ESvgDistanceFieldScaleMode::FitBoundingBox
104     Записывает в Scale значение FMath::Min( ((float) InConfiguration.OutputWidth - 2.f*OuterPxSpread) / (float) (Bounds.r - Bounds.l), ((float) InConfiguration.OutputHeight - 2.f*OuterPxSpread) / (float) (Bounds.t - Bounds.b) )
108     Выходит из ближайшего цикла или switch — break;
109   Ветка default
110     Вызывает checkNoEntry()
113 Если (Scale <= 0.f || !FMath::IsFinite(Scale))
115   Возвращает false
118 Объявляет — const float TotalOuterPxSpread = OuterPxSpread + Scale*OuterUnitSpread;
119 Объявляет — const float TotalInnerPxSpread = InnerPxSpread + Scale*InnerUnitSpread;
120 Объявляет — const float TotalOuterUnitSpread = OuterUnitSpread + OuterPxSpread/Scale;
121 Объявляет — const float TotalInnerUnitSpread = InnerUnitSpread + InnerPxSpread/Scale;
123 Выбор ветви — switch (InConfiguration.PlacementMode)
125   Ветка ESvgDistanceFieldPlacementMode::DoNotTranslate
126     Выходит из ближайшего цикла или switch — break;
127   Ветка ESvgDistanceFieldPlacementMode::PadWithOuterSpread
128     Записывает в Translate значение msdfgen::Vector2(TotalOuterUnitSpread, TotalOuterUnitSpread)
129     Выходит из ближайшего цикла или switch — break;
130   Ветка ESvgDistanceFieldPlacementMode::CenterCanvas
131     Записывает в Translate значение .5*(msdfgen::Vector2(InConfiguration.OutputWidth, InConfiguration.OutputHeight)/Scale - msdfgen::Vector2(SvgViewBox.r-SvgViewBox.l, SvgViewBox.t-SvgViewBox.b))
132     Выходит из ближайшего цикла или switch — break;
133   Ветка ESvgDistanceFieldPlacementMode::CenterBoundingBox
134     Записывает в Translate значение .5*(msdfgen::Vector2(InConfiguration.OutputWidth, InConfiguration.OutputHeight)/Scale - msdfgen::Vector2(Bounds.r-Bounds.l, Bounds.t-Bounds.b)) - msdfgen::Vector2(Bounds.l, Bounds.b)
135     Выходит из ближайшего цикла или switch — break;
137 Объявляет — const msdfgen::SDFTransformation Transformation(msdfgen::Projection(Scale, Translate), msdfgen::Range(-TotalOuterUnitSpread, TotalInnerUnitSpread));
139 Объявляет — const bool bMsdf = InConfiguration.DistanceFieldType == ESvgDistanceFieldType::MultiChannelAndSimple;
140 Вызывает OutDistanceFieldImage.RawPixelData.SetNumUninitialized((uint64) (bMsdf ? 4 : 1)*InConfiguration.OutputWidth*InConfiguration.OutputHeight)
141 Записывает в OutDistanceFieldImage.PixelFormat значение bMsdf ? PF_B8G8R8A8 : PF_G8
142 Записывает в OutDistanceFieldImage.Format значение bMsdf ? TSF_BGRA8 : TSF_G8
143 Записывает в OutDistanceFieldImage.CompressionSettings значение bMsdf ? TC_VectorDisplacementmap : TC_Displacementmap
144 Записывает в OutDistanceFieldImage.SizeX значение InConfiguration.OutputWidth
145 Записывает в OutDistanceFieldImage.SizeY значение InConfiguration.OutputHeight
148 Записывает в MsdfgenConfig.errorCorrection.buffer значение reinterpret_cast<msdfgen::byte*>(OutDistanceFieldImage.RawPixelData.GetData())
149 Объявляет — TArray64<float> FloatBitmapData;
150 Вызывает FloatBitmapData.SetNumUninitialized(OutDistanceFieldImage.RawPixelData.Num())
152 Выбор ветви — switch (InConfiguration.DistanceFieldType)
154   Ветка ESvgDistanceFieldType::Simple
156     Объявляет — msdfgen::BitmapRef<float, 1> FloatBitmap(FloatBitmapData.GetData(), InConfiguration.OutputWidth, InConfiguration.OutputHeight);
157     Вызывает msdfgen::generateSDF(FloatBitmap, SvgShape, Transformation, MsdfgenConfig)
158     Выходит из ближайшего цикла или switch — break;
160   Ветка ESvgDistanceFieldType::Perpendicular
162     Объявляет — msdfgen::BitmapRef<float, 1> FloatBitmap(FloatBitmapData.GetData(), InConfiguration.OutputWidth, InConfiguration.OutputHeight);
163     Вызывает msdfgen::generatePSDF(FloatBitmap, SvgShape, Transformation, MsdfgenConfig)
164     Выходит из ближайшего цикла или switch — break;
166   Ветка ESvgDistanceFieldType::MultiChannelAndSimple
168     Объявляет — msdfgen::BitmapRef<float, 4> FloatBitmap(FloatBitmapData.GetData(), InConfiguration.OutputWidth, InConfiguration.OutputHeight);
169     Вызывает msdfgen::edgeColoringSimple(SvgShape, 3)
170     Вызывает msdfgen::generateMTSDF(FloatBitmap, SvgShape, Transformation, MsdfgenConfig)
171     Выходит из ближайшего цикла или switch — break;
173   Ветка default
174     Вызывает checkNoEntry()
175     Возвращает false
178 Объявляет — const float* Src = FloatBitmapData.GetData();
179 Цикл — for (uint8* Dst = OutDistanceFieldImage.RawPixelData.GetData(), * End = Dst+OutDistanceFieldImage.RawPixelData.Num(); Dst < End; ++Dst, ++Src)
181   Записывает в *Dst значение msdfgen::pixelFloatToByte(*Src)
183 Возвращает true
```

<a id="sym-1084755"></a>

## SvgDistanceFieldGenerate

Source/Editor/SVGDistanceField/Private/SvgDistanceFieldGenerate.cpp, строка 188 · function

```
bool SvgDistanceFieldGenerate(TArrayView64<const char> InSvgData,const FSvgDistanceFieldConfiguration & InConfiguration,FDistanceFieldImage & OutDistanceFieldImage)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 188–191

```
190 Возвращает false
```

<a id="sym-1084756"></a>

## USvgDistanceFieldGenerator::GenerateTextureFromSvgFile

Source/Editor/SVGDistanceField/Private/SvgDistanceFieldGenerator.cpp, строка 12 · function

```
UTexture2D * USvgDistanceFieldGenerator::GenerateTextureFromSvgFile(const FString & SvgFilePath,const FSvgDistanceFieldConfiguration & Configuration)
```

AST · строки 12–32

```
14 Ветка препроцессора — #if WITH_EDITOR
15   Объявляет — TArray64<uint8> SvgData;
16   Если (FFileHelper::LoadFileToArray(SvgData, *SvgFilePath))
18     Объявляет — FDistanceFieldImage Image;
19     Если (SvgDistanceFieldGenerate(TArrayView64<const char>(reinterpret_cast<const char*>(SvgData.GetData()), SvgData.Num()), Configuration, Image))
21       Объявляет — UTexture2D* Texture = UTexture2D::CreateTransient(Image.SizeX, Image.SizeY, Image.PixelFormat, NAME_None, Image.RawPixelData);
22       Вызывает Texture->PreEditChange(nullptr)
23       Записывает в Texture->SRGB значение Image.bSRGB
24       Записывает в Texture->CompressionSettings значение Image.CompressionSettings
25       Записывает в Texture->MipGenSettings значение Image.MipGenSettings
26       Вызывает Texture->PostEditChange()
27       Возвращает Texture
31 Возвращает nullptr
```

<a id="sym-1084757"></a>

## FSvgDistanceFieldModule::StartupModule

Source/Editor/SVGDistanceField/Private/SvgDistanceFieldModule.cpp, строка 10 · function

```
void FSvgDistanceFieldModule::StartupModule()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-1084758"></a>

## FSvgDistanceFieldModule::ShutdownModule

Source/Editor/SVGDistanceField/Private/SvgDistanceFieldModule.cpp, строка 11 · function

```
void FSvgDistanceFieldModule::ShutdownModule()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-1084759"></a>

## IMPLEMENT_MODULE

Source/Editor/SVGDistanceField/Private/SvgDistanceFieldModule.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FSvgDistanceFieldModule,SVGDistanceField)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1084760"></a>

## FSvgDistanceFieldConfiguration::GENERATED_USTRUCT_BODY

Source/Editor/SVGDistanceField/Public/SvgDistanceFieldConfiguration.h, строка 64 · prototype

```
FSvgDistanceFieldConfiguration::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1084761"></a>

## SvgDistanceFieldGenerate

Source/Editor/SVGDistanceField/Public/SvgDistanceFieldGenerate.h, строка 9 · prototype

```
bool SvgDistanceFieldGenerate(TArrayView64<const char> InSvgData,const FSvgDistanceFieldConfiguration & InConfiguration,FDistanceFieldImage & OutDistanceFieldImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1084762"></a>

## USvgDistanceFieldGenerator::GenerateTextureFromSvgFile

Source/Editor/SVGDistanceField/Public/SvgDistanceFieldGenerator.h, строка 23 · prototype

```
UE_API UTexture2D * USvgDistanceFieldGenerator::GenerateTextureFromSvgFile(const FString & SvgFilePath,const FSvgDistanceFieldConfiguration & Configuration)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084756)

<a id="sym-1084763"></a>

## FEdModeSceneDepthPicker::FEdModeSceneDepthPicker

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 15 · function

```
FEdModeSceneDepthPicker::FEdModeSceneDepthPicker()
```

Выполняет присваивание PickState из ESceneDepthPickState::NotOverViewport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в PickState значение ESceneDepthPickState::NotOverViewport
```

<a id="sym-1084764"></a>

## FEdModeSceneDepthPicker::Initialize

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 20 · function

```
void FEdModeSceneDepthPicker::Initialize()
```

AST · строки 20–28

```
22 Записывает в CursorDecoratorWindow значение SWindow::MakeCursorDecorator()
23 Вызывает FSlateApplication::Get().AddWindow(CursorDecoratorWindow.ToSharedRef(), true)
24 Вызывает CursorDecoratorWindow->SetContent( SNew(SToolTip) .Text(this, &FEdModeSceneDepthPicker::GetCursorDecoratorText) )
```

<a id="sym-1084765"></a>

## FEdModeSceneDepthPicker::Tick

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 30 · function

```
void FEdModeSceneDepthPicker::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 30–38

```
32 Если (CursorDecoratorWindow.IsValid())
34   Вызывает CursorDecoratorWindow->MoveWindowTo(FSlateApplication::Get().GetCursorPos() + FSlateApplication::Get().GetCursorSize())
37 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
```

<a id="sym-1084766"></a>

## FEdModeSceneDepthPicker::MouseEnter

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 40 · function

```
bool FEdModeSceneDepthPicker::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 40–44

```
42 Записывает в PickState значение ESceneDepthPickState::OverViewport
43 Возвращает FEdMode::MouseEnter(ViewportClient, Viewport, x, y)
```

<a id="sym-1084767"></a>

## FEdModeSceneDepthPicker::MouseLeave

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 46 · function

```
bool FEdModeSceneDepthPicker::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 46–50

```
48 Записывает в PickState значение ESceneDepthPickState::NotOverViewport
49 Возвращает FEdMode::MouseLeave(ViewportClient, Viewport)
```

<a id="sym-1084768"></a>

## FEdModeSceneDepthPicker::MouseMove

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 52 · function

```
bool FEdModeSceneDepthPicker::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 52–64

```
54 Если (ViewportClient == GCurrentLevelEditingViewportClient)
56   Записывает в PickState значение ESceneDepthPickState::OverViewport
58 Иначе
60   Записывает в PickState значение ESceneDepthPickState::NotOverViewport
63 Возвращает true
```

<a id="sym-1084769"></a>

## FEdModeSceneDepthPicker::LostFocus

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 66 · function

```
bool FEdModeSceneDepthPicker::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 66–76

```
68 Если (ViewportClient == GCurrentLevelEditingViewportClient)
71   Вызывает RequestDeletion()
72   Возвращает true
75 Возвращает false
```

<a id="sym-1084770"></a>

## FEdModeSceneDepthPicker::InputKey

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 78 · function

```
bool FEdModeSceneDepthPicker::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 78–115

```
80 Если (ViewportClient == GCurrentLevelEditingViewportClient)
82   Если (Key == EKeys::LeftMouseButton && Event == IE_Pressed)
84     Объявляет — int32 const HitX = Viewport->GetMouseX();
85     Объявляет — int32 const HitY = Viewport->GetMouseY();
87     Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags) .SetRealtimeUpdate(true));
92     Объявляет — FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
93     Объявляет — FViewportCursorLocation Cursor(View, ViewportClient, HitX, HitY);
95     Объявляет — const FActorPositionTraceResult TraceResult = FActorPositioning::TraceWorldForPosition(Cursor, *View);
97     Объявляет — FVector WorldPosition = TraceResult.State == FActorPositionTraceResult::HitSuccess ? TraceResult.Location : ViewportClient->GetHitProxyObjectLocation(HitX, HitY);
99     Вызывает OnSceneDepthLocationSelected.ExecuteIfBound(WorldPosition)
100     Вызывает RequestDeletion()
101     Возвращает true
103   Иначе
103     Если (Key == EKeys::Escape && Event == IE_Pressed)
105       Вызывает RequestDeletion()
106       Возвращает true
109 Иначе
111   Вызывает RequestDeletion()
114 Возвращает false
```

<a id="sym-1084771"></a>

## FEdModeSceneDepthPicker::GetCursor

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 117 · function

```
bool FEdModeSceneDepthPicker::GetCursor(EMouseCursor::Type & OutCursor) const
```

AST · строки 117–129

```
119 Если (PickState == ESceneDepthPickState::OverViewport)
121   Записывает в OutCursor значение EMouseCursor::EyeDropper
123 Иначе
125   Записывает в OutCursor значение EMouseCursor::SlashedCircle
128 Возвращает true
```

<a id="sym-1084772"></a>

## FEdModeSceneDepthPicker::UsesToolkits

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 131 · function

```
bool FEdModeSceneDepthPicker::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–134

```
133 Возвращает false
```

<a id="sym-1084773"></a>

## FEdModeSceneDepthPicker::IsCompatibleWith

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 136 · function

```
bool FEdModeSceneDepthPicker::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Результат определяет оператор != для левого операнда OtherModeID и правого операнда FBuiltinEditorModes::EM_None.

AST · строки 136–140

```
139 Возвращает OtherModeID != FBuiltinEditorModes::EM_None
```

<a id="sym-1084774"></a>

## FEdModeSceneDepthPicker::Exit

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 142 · function

```
void FEdModeSceneDepthPicker::Exit()
```

AST · строки 142–155

```
144 Записывает в OnSceneDepthLocationSelected значение FOnSceneDepthLocationSelected()
146 Если (CursorDecoratorWindow.IsValid())
148   Вызывает CursorDecoratorWindow->RequestDestroyWindow()
149   Вызывает CursorDecoratorWindow.Reset()
152 Записывает в PickState значение ESceneDepthPickState::NotOverViewport
154 Вызывает FEdMode::Exit()
```

<a id="sym-1084775"></a>

## FEdModeSceneDepthPicker::GetCursorDecoratorText

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.cpp, строка 157 · function

```
FText FEdModeSceneDepthPicker::GetCursorDecoratorText() const
```

AST · строки 157–165

```
159 Выбор ветви — switch(PickState)
161   Ветка default
162   Ветка ESceneDepthPickState::NotOverViewport
163     Возвращает LOCTEXT("PickSceneDepth_NotOverViewport", "Pick an location in an active level viewport to sample the depth")
```

<a id="sym-1084776"></a>

## FEdModeSceneDepthPicker::FEdModeSceneDepthPicker

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 26 · prototype

```
FEdModeSceneDepthPicker::FEdModeSceneDepthPicker()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084763)

<a id="sym-1084777"></a>

## FEdModeSceneDepthPicker::Tick

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 29 · prototype

```
void FEdModeSceneDepthPicker::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084765)

Комментарий исходника

```
Begin FEdMode interface
```

<a id="sym-1084778"></a>

## FEdModeSceneDepthPicker::MouseEnter

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 30 · prototype

```
bool FEdModeSceneDepthPicker::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084766)

<a id="sym-1084779"></a>

## FEdModeSceneDepthPicker::MouseLeave

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 31 · prototype

```
bool FEdModeSceneDepthPicker::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084767)

<a id="sym-1084780"></a>

## FEdModeSceneDepthPicker::MouseMove

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 32 · prototype

```
bool FEdModeSceneDepthPicker::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084768)

<a id="sym-1084781"></a>

## FEdModeSceneDepthPicker::LostFocus

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 33 · prototype

```
bool FEdModeSceneDepthPicker::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084769)

<a id="sym-1084782"></a>

## FEdModeSceneDepthPicker::InputKey

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 34 · prototype

```
bool FEdModeSceneDepthPicker::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084770)

<a id="sym-1084783"></a>

## FEdModeSceneDepthPicker::GetCursor

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 35 · prototype

```
bool FEdModeSceneDepthPicker::GetCursor(EMouseCursor::Type & OutCursor) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084771)

<a id="sym-1084784"></a>

## FEdModeSceneDepthPicker::UsesToolkits

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 36 · prototype

```
bool FEdModeSceneDepthPicker::UsesToolkits() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084772)

<a id="sym-1084785"></a>

## FEdModeSceneDepthPicker::IsCompatibleWith

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 37 · prototype

```
bool FEdModeSceneDepthPicker::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084773)

<a id="sym-1084786"></a>

## FEdModeSceneDepthPicker::Initialize

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 38 · prototype

```
void FEdModeSceneDepthPicker::Initialize()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084764)

<a id="sym-1084787"></a>

## FEdModeSceneDepthPicker::RequiresLegacyViewportInteractions

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 39 · function

```
bool FEdModeSceneDepthPicker::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1084788"></a>

## FEdModeSceneDepthPicker::Exit

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 43 · prototype

```
void FEdModeSceneDepthPicker::Exit()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084774)

Комментарий исходника

```
End the mode
```

<a id="sym-1084789"></a>

## FEdModeSceneDepthPicker::GetCursorDecoratorText

Source/Editor/SceneDepthPickerMode/Private/EditorModeSceneDepthPicker.h, строка 46 · prototype

```
FText FEdModeSceneDepthPicker::GetCursorDecoratorText() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084775)

Комментарий исходника

```
Delegate used to display information about picking near the cursor
```

<a id="sym-1084790"></a>

## IMPLEMENT_MODULE

Source/Editor/SceneDepthPickerMode/Private/SceneDepthPickerMode.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FSceneDepthPickerModeModule,SceneDepthPickerMode)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1084791"></a>

## FSceneDepthPickerModeModule::StartupModule

Source/Editor/SceneDepthPickerMode/Private/SceneDepthPickerMode.cpp, строка 12 · function

```
void FSceneDepthPickerModeModule::StartupModule()
```

AST · строки 12–15

```
14 Вызывает FEditorModeRegistry::Get().RegisterMode<FEdModeSceneDepthPicker>(FBuiltinEditorModes::EM_SceneDepthPicker)
```

<a id="sym-1084792"></a>

## FSceneDepthPickerModeModule::ShutdownModule

Source/Editor/SceneDepthPickerMode/Private/SceneDepthPickerMode.cpp, строка 17 · function

```
void FSceneDepthPickerModeModule::ShutdownModule()
```

AST · строки 17–20

```
19 Вызывает FEditorModeRegistry::Get().UnregisterMode(FBuiltinEditorModes::EM_SceneDepthPicker)
```

<a id="sym-1084793"></a>

## FSceneDepthPickerModeModule::BeginSceneDepthPickingMode

Source/Editor/SceneDepthPickerMode/Private/SceneDepthPickerMode.cpp, строка 22 · function

```
void FSceneDepthPickerModeModule::BeginSceneDepthPickingMode(FOnSceneDepthLocationSelected InOnSceneDepthLocationSelected)
```

AST · строки 22–33

```
25 Вызывает GLevelEditorModeTools().ActivateMode(FBuiltinEditorModes::EM_SceneDepthPicker)
28 Объявляет — FEdModeSceneDepthPicker* const Mode = GLevelEditorModeTools().GetActiveModeTyped<FEdModeSceneDepthPicker>(FBuiltinEditorModes::EM_SceneDepthPicker);
29 Если (ensure(Mode))
31   Записывает в Mode->OnSceneDepthLocationSelected значение InOnSceneDepthLocationSelected
```

<a id="sym-1084794"></a>

## FSceneDepthPickerModeModule::EndSceneDepthPickingMode

Source/Editor/SceneDepthPickerMode/Private/SceneDepthPickerMode.cpp, строка 35 · function

```
void FSceneDepthPickerModeModule::EndSceneDepthPickingMode()
```

AST · строки 35–38

```
37 Вызывает GLevelEditorModeTools().DeactivateMode(FBuiltinEditorModes::EM_SceneDepthPicker)
```

<a id="sym-1084795"></a>

## FSceneDepthPickerModeModule::IsInSceneDepthPickingMode

Source/Editor/SceneDepthPickerMode/Private/SceneDepthPickerMode.cpp, строка 40 · function

```
bool FSceneDepthPickerModeModule::IsInSceneDepthPickingMode() const
```

AST · строки 40–43

```
42 Возвращает GLevelEditorModeTools().IsModeActive(FBuiltinEditorModes::EM_SceneDepthPicker)
```

<a id="sym-1084796"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/SceneDepthPickerMode/Public/SceneDepthPickerMode.h, строка 10 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSceneDepthLocationSelected,FVector)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSceneDepthLocationSelected,FVector). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1084797"></a>

## FSceneDepthPickerModeModule::StartupModule

Source/Editor/SceneDepthPickerMode/Public/SceneDepthPickerMode.h, строка 19 · prototype

```
UE_API void FSceneDepthPickerModeModule::StartupModule()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084791)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-1084798"></a>

## FSceneDepthPickerModeModule::ShutdownModule

Source/Editor/SceneDepthPickerMode/Public/SceneDepthPickerMode.h, строка 20 · prototype

```
UE_API void FSceneDepthPickerModeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084792)

<a id="sym-1084799"></a>

## FSceneDepthPickerModeModule::BeginSceneDepthPickingMode

Source/Editor/SceneDepthPickerMode/Public/SceneDepthPickerMode.h, строка 27 · prototype

```
UE_API void FSceneDepthPickerModeModule::BeginSceneDepthPickingMode(FOnSceneDepthLocationSelected InOnSceneDepthLocationSelected)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084793)

Комментарий исходника

```
Enter scene depth picking mode (note: will cancel any current scene depth picking)
@param	InOnDepthSelected		Delegate to call when user has selected a location to sample the scene depth
```

<a id="sym-1084800"></a>

## FSceneDepthPickerModeModule::EndSceneDepthPickingMode

Source/Editor/SceneDepthPickerMode/Public/SceneDepthPickerMode.h, строка 30 · prototype

```
UE_API void FSceneDepthPickerModeModule::EndSceneDepthPickingMode()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084794)

Комментарий исходника

```
Exit scene depth picking mode
```

<a id="sym-1084801"></a>

## FSceneDepthPickerModeModule::IsInSceneDepthPickingMode

Source/Editor/SceneDepthPickerMode/Public/SceneDepthPickerMode.h, строка 33 · prototype

```
UE_API bool FSceneDepthPickerModeModule::IsInSceneDepthPickingMode() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084795)

Комментарий исходника

```
@return Whether or not scene depth picking mode is currently active
```

<a id="sym-1084802"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 56 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorBrowser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1084803"></a>

## FActorBrowsingMode::FActorBrowsingMode

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 64 · function

```
FActorBrowsingMode::FActorBrowsingMode(SSceneOutliner * InSceneOutliner,TWeakObjectPtr<UWorld> InSpecifiedWorldToDisplay)
```

AST · строки 64–282

```
65 Инициализирует — : FActorModeInteractive(FActorModeParams(InSceneOutliner, InSpecifiedWorldToDisplay, /* bHideComponents */ true, /* bHideLevelInstanceHierarchy */ false, /* bHideUnloadedActors */ false, /* bHideEmptyFolders */ false)) , FilteredActorCount(0)
68 Записывает в WorldPartitionEditorModule значение FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor")
71 Вызывает FSceneOutlinerDelegates::Get().OnComponentsUpdated.AddRaw(this, &FActorBrowsingMode::OnComponentsUpdated)
73 Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FActorBrowsingMode::OnLevelActorDeleted)
75 Вызывает GEditor->OnSelectUnloadedActorsEvent().AddRaw(this, &FActorBrowsingMode::OnSelectUnloadedActors)
77 Вызывает UActorEditorContextSubsystem::Get()->OnActorEditorContextSubsystemChanged().AddRaw(this, &FActorBrowsingMode::OnActorEditorContextSubsystemChanged)
79 Вызывает FEditorDelegates::OnEditCutActorsBegin.AddRaw(this, &FActorBrowsingMode::OnEditCutActorsBegin)
80 Вызывает FEditorDelegates::OnEditCutActorsEnd.AddRaw(this, &FActorBrowsingMode::OnEditCutActorsEnd)
81 Вызывает FEditorDelegates::OnEditCopyActorsBegin.AddRaw(this, &FActorBrowsingMode::OnEditCopyActorsBegin)
82 Вызывает FEditorDelegates::OnEditCopyActorsEnd.AddRaw(this, &FActorBrowsingMode::OnEditCopyActorsEnd)
83 Вызывает FEditorDelegates::OnEditPasteActorsBegin.AddRaw(this, &FActorBrowsingMode::OnEditPasteActorsBegin)
84 Вызывает FEditorDelegates::OnEditPasteActorsEnd.AddRaw(this, &FActorBrowsingMode::OnEditPasteActorsEnd)
85 Вызывает FEditorDelegates::OnDuplicateActorsBegin.AddRaw(this, &FActorBrowsingMode::OnDuplicateActorsBegin)
86 Вызывает FEditorDelegates::OnDuplicateActorsEnd.AddRaw(this, &FActorBrowsingMode::OnDuplicateActorsEnd)
87 Вызывает FEditorDelegates::OnDeleteActorsBegin.AddRaw(this, &FActorBrowsingMode::OnDeleteActorsBegin)
88 Вызывает FEditorDelegates::OnDeleteActorsEnd.AddRaw(this, &FActorBrowsingMode::OnDeleteActorsEnd)
90 Вызывает UActorBrowserConfig::Initialize()
91 Вызывает UActorBrowserConfig::Get()->LoadEditorConfig()
94 Объявляет — const FActorBrowsingModeConfig* SavedSettings = GetMutableConfig();
97 Объявляет — FActorBrowsingModeConfig LocalSettings;
100 Если (SavedSettings)
102   Записывает в LocalSettings значение *SavedSettings
105 Записывает в bHideLevelInstanceHierarchy значение LocalSettings.bHideLevelInstanceHierarchy
106 Вызывает InSceneOutliner->SetShowTransient(!LocalSettings.bHideTemporaryActors)
107 Записывает в bShouldUpdateContentWhileInPIEFocused значение LocalSettings.bShouldUpdateContentWhileInPIEFocused
110 Объявляет — FSceneOutlinerFilterInfo ShowOnlySelectedActorsInfo(LOCTEXT("ToggleShowOnlySelected", "Only Selected"), LOCTEXT("ToggleShowOnlySelectedToolTip", "When enabled, only displays actors that are currently selected."), LocalSettings.bShowOnlySelectedActors, FCreateSceneOutlinerFilter::CreateStatic(&FActorBrowsingMode::CreateShowOnlySelectedActorsFilter));
111 Вызывает ShowOnlySelectedActorsInfo.OnToggle().AddLambda([this](bool bIsActive) { FActorBrowsingModeConfig* Settings = GetMutableConfig(); if(Settings) { Settings->bShowOnlySelectedActors = bIsActive; SaveConfig(); } })
120 Вызывает FilterInfoMap.Add(TEXT("ShowOnlySelectedActors"), ShowOnlySelectedActorsInfo)
122 Объявляет — FSceneOutlinerFilterInfo OnlyCurrentLevelInfo(LOCTEXT("ToggleShowOnlyCurrentLevel", "Only in Current Level"), LOCTEXT("ToggleShowOnlyCurrentLevelToolTip", "When enabled, only shows Actors that are in the Current Level."), LocalSettings.bShowOnlyActorsInCurrentLevel, FCreateSceneOutlinerFilter::CreateStatic(&FActorBrowsingMode::CreateIsInCurrentLevelFilter));
123 Вызывает OnlyCurrentLevelInfo.OnToggle().AddLambda([this](bool bIsActive) { FActorBrowsingModeConfig* Settings = GetMutableConfig(); if(Settings) { Settings->bShowOnlyActorsInCurrentLevel = bIsActive; SaveConfig(); } })
132 Вызывает FilterInfoMap.Add(TEXT("ShowOnlyCurrentLevel"), OnlyCurrentLevelInfo)
134 Объявляет — FSceneOutlinerFilterInfo OnlyCurrentDataLayersInfo(LOCTEXT("ToggleShowOnlyCurrentDataLayers", "Only in any Current Data Layers"), LOCTEXT("ToggleShowOnlyCurrentDataLayersToolTip", "When enabled, only shows Actors that are in any Current Data Layers."), LocalSettings.bShowOnlyActorsInCurrentDataLayers, FCreateSceneOutlinerFilter::CreateStatic(&FActorBrowsingMode::CreateIsInCurrentDataLayersFilter));
135 Вызывает OnlyCurrentDataLayersInfo.OnToggle().AddLambda([this](bool bIsActive) { FActorBrowsingModeConfig* Settings = GetMutableConfig(); if (Settings) { Settings->bShowOnlyActorsInCurrentDataLayers = bIsActive; SaveConfig(); } })
144 Вызывает FilterInfoMap.Add(TEXT("ShowOnlyCurrentDataLayers"), OnlyCurrentDataLayersInfo)
147 Вызывает SceneOutliner->AddFilter(MakeShared<FActorDescFilter>(FActorDescTreeItem::FFilterPredicate::CreateLambda([this](const FWorldPartitionActorDescInstance* ActorDescInstance) { FActorBrowsingModeConfig* Settings = GetMutableConfig(); if (Settings && Settings->bShowOnlyActorsInCurrentDataLayers) { const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(RepresentingWorld.Get()); if (!DataLayerManager || DataLayerManager->GetActorEditorContextDataLayers().IsEmpty()) { return true; } for(const UDataLayerInstance* const DataLayerInstance : DataLayerManager->GetDataLayerInstances(ActorDescInstance->GetDataLayerInstanceNames().ToArray())) { if (DataLayerInstance->IsInActorEditorContext()) { return true; } } return false; } return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
170 Объявляет — FSceneOutlinerFilterInfo OnlyCurrentContentBundleInfo(LOCTEXT("ToggleShowOnlyCurrentContentBundle", "Only in Current Content Bundle"), LOCTEXT("ToggleShowOnlyCurrentContentBundleToolTip", "When enabled, only shows Actors that are in the Current Content Bundle."), LocalSettings.bShowOnlyActorsInCurrentContentBundle, FCreateSceneOutlinerFilter::CreateRaw(this, &FActorBrowsingMode::CreateIsInCurrentContentBundleFilter));
171 Вызывает OnlyCurrentContentBundleInfo.OnToggle().AddLambda([this](bool bIsActive) { FActorBrowsingModeConfig* Settings = GetMutableConfig(); if (Settings) { Settings->bShowOnlyActorsInCurrentContentBundle = bIsActive; SaveConfig(); } })
180 Вызывает FilterInfoMap.Add(TEXT("ShowOnlyCurrentContentBundle"), OnlyCurrentContentBundleInfo)
183 Вызывает SceneOutliner->AddFilter(MakeShared<FActorDescFilter>(FActorDescTreeItem::FFilterPredicate::CreateLambda([this](const FWorldPartitionActorDescInstance* ActorDescInstance) { FActorBrowsingModeConfig* Settings = GetMutableConfig(); if (Settings && Settings->bShowOnlyActorsInCurrentContentBundle) { if (!WorldPartitionEditorModule || !WorldPartitionEditorModule->IsEditingContentBundle()) { return true; } return ActorDescInstance->GetContentBundleGuid().IsValid() && WorldPartitionEditorModule->IsEditingContentBundle(ActorDescInstance->GetContentBundleGuid()); } return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
198 Записывает в bHideComponents значение LocalSettings.bHideActorComponents
199 Объявляет — FSceneOutlinerFilterInfo HideComponentsInfo(LOCTEXT("ToggleHideActorComponents", "Hide Actor Components"), LOCTEXT("ToggleHideActorComponentsToolTip", "When enabled, hides components belonging to actors."), LocalSettings.bHideActorComponents, FCreateSceneOutlinerFilter::CreateStatic(&FActorBrowsingMode::CreateHideComponentsFilter));
200 Вызывает HideComponentsInfo.OnToggle().AddLambda([this](bool bIsActive) { FActorBrowsingModeConfig* Settings = GetMutableConfig(); if(Settings) { Settings->bHideActorComponents = bHideComponents = bIsActive; SaveConfig(); } if (auto ActorHierarchy = StaticCast<FActorHierarchy*>(Hierarchy.Get())) { ActorHierarchy->SetShowingComponents(!bIsActive); } })
214 Вызывает FilterInfoMap.Add(TEXT("HideComponentsFilter"), HideComponentsInfo)
216 Записывает в bHideUnloadedActors значение LocalSettings.bHideUnloadedActors
217 Объявляет — FSceneOutlinerFilterInfo HideUnloadedActorsInfo(LOCTEXT("ToggleHideUnloadedActors", "Hide Unloaded Actors"), LOCTEXT("ToggleHideUnloadedActorsToolTip", "When enabled, hides all unloaded world partition actors."), LocalSettings.bHideUnloadedActors, FCreateSceneOutlinerFilter::CreateStatic(&FActorBrowsingMode::CreateHideUnloadedActorsFilter));
218 Вызывает HideUnloadedActorsInfo.OnToggle().AddLambda([this] (bool bIsActive) { FActorBrowsingModeConfig* Settings = GetMutableConfig(); if(Settings) { Settings->bHideUnloadedActors = bHideUnloadedActors = bIsActive; SaveConfig(); } if (auto ActorHierarchy = StaticCast<FActorHierarchy*>(Hierarchy.Get())) { ActorHierarchy->SetShowingUnloadedActors(!bIsActive); } })
232 Вызывает FilterInfoMap.Add(TEXT("HideUnloadedActorsFilter"), HideUnloadedActorsInfo)
234 Записывает в bHideEmptyFolders значение LocalSettings.bHideEmptyFolders
235 Объявляет — FSceneOutlinerFilterInfo HideEmptyFoldersInfo(LOCTEXT("ToggleHideEmptyFolders", "Hide Empty Folders"), LOCTEXT("ToggleHideEmptyFoldersToolTip", "When enabled, hides all empty folders."), LocalSettings.bHideEmptyFolders, FCreateSceneOutlinerFilter::CreateStatic(&FActorBrowsingMode::CreateHideEmptyFoldersFilter));
236 Вызывает HideEmptyFoldersInfo.OnToggle().AddLambda([this](bool bIsActive) { FActorBrowsingModeConfig* Settings = GetMutableConfig(); if (Settings) { Settings->bHideEmptyFolders = bHideEmptyFolders = bIsActive; SaveConfig(); } if (auto ActorHierarchy = StaticCast<FActorHierarchy*>(Hierarchy.Get())) { ActorHierarchy->SetShowingEmptyFolders(!bIsActive); } })
250 Вызывает FilterInfoMap.Add(TEXT("HideEmptyFoldersFilter"), HideEmptyFoldersInfo)
253 Вызывает SceneOutliner->AddInteractiveFilter(MakeShared<FActorFilter>(FActorTreeItem::FFilterPredicate::CreateLambda([this](const AActor* Actor) { if (Actor->SupportsSubRootSelection()) { return true; } if (!bHideLevelInstanceHierarchy) { if (const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>()) { // if actor has a valid parent and the parent is not being edited, // then the actor should not be selectable. if (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor)) { if (!LevelInstanceSubsystem->IsEditingLevelInstance(ParentLevelInstance) && !LevelInstanceSubsystem->IsEditingLevelInstancePropertyOverrides(ParentLevelInstance)) { return false; } } } } return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
278 Записывает в bAlwaysFrameSelection значение LocalSettings.bAlwaysFrameSelection
279 Записывает в bCollapseOutlinerTreeOnNewSelection значение LocalSettings.bCollapseOutlinerTreeOnNewSelection
281 Вызывает Rebuild()
```

<a id="sym-1084804"></a>

## FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0102

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 112 · function

```
FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0102(bool bIsActive)
```

Лямбда AST · строки 112–119

```
111 Захват лямбды — [this]
113 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
114 Если (Settings)
116   Записывает в Settings->bShowOnlySelectedActors значение bIsActive
117   Вызывает SaveConfig()
```

<a id="sym-1084805"></a>

## FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0202

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 124 · function

```
FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0202(bool bIsActive)
```

Лямбда AST · строки 124–131

```
123 Захват лямбды — [this]
125 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
126 Если (Settings)
128   Записывает в Settings->bShowOnlyActorsInCurrentLevel значение bIsActive
129   Вызывает SaveConfig()
```

<a id="sym-1084806"></a>

## FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0302

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 136 · function

```
FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0302(bool bIsActive)
```

Лямбда AST · строки 136–143

```
135 Захват лямбды — [this]
137 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
138 Если (Settings)
140   Записывает в Settings->bShowOnlyActorsInCurrentDataLayers значение bIsActive
141   Вызывает SaveConfig()
```

<a id="sym-1084807"></a>

## FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0402

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 148 · function

```
FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0402(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 148–168

```
147 Захват лямбды — [this]
149 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
150 Если (Settings && Settings->bShowOnlyActorsInCurrentDataLayers)
152   Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(RepresentingWorld.Get());
153   Если (!DataLayerManager || DataLayerManager->GetActorEditorContextDataLayers().IsEmpty())
155     Возвращает true
158   Перебор — for(const UDataLayerInstance* const DataLayerInstance : DataLayerManager->GetDataLayerInstances(ActorDescInstance->GetDataLayerInstanceNames().ToArray()))
160     Если (DataLayerInstance->IsInActorEditorContext())
162       Возвращает true
165   Возвращает false
167 Возвращает true
```

<a id="sym-1084808"></a>

## FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0502

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 172 · function

```
FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0502(bool bIsActive)
```

Лямбда AST · строки 172–179

```
171 Захват лямбды — [this]
173 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
174 Если (Settings)
176   Записывает в Settings->bShowOnlyActorsInCurrentContentBundle значение bIsActive
177   Вызывает SaveConfig()
```

<a id="sym-1084809"></a>

## FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0602

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 184 · function

```
FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0602(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 184–196

```
183 Захват лямбды — [this]
185 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
186 Если (Settings && Settings->bShowOnlyActorsInCurrentContentBundle)
188   Если (!WorldPartitionEditorModule || !WorldPartitionEditorModule->IsEditingContentBundle())
190     Возвращает true
193   Возвращает ActorDescInstance->GetContentBundleGuid().IsValid() && WorldPartitionEditorModule->IsEditingContentBundle(ActorDescInstance->GetContentBundleGuid())
195 Возвращает true
```

<a id="sym-1084810"></a>

## FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0702

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 201 · function

```
FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0702(bool bIsActive)
```

Лямбда AST · строки 201–212

```
200 Захват лямбды — [this]
202 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
203 Если (Settings)
205   Записывает в Settings->bHideActorComponents значение bHideComponents = bIsActive
206   Вызывает SaveConfig()
208 Если (auto ActorHierarchy = StaticCast<FActorHierarchy*>(Hierarchy.Get()))
210   Вызывает ActorHierarchy->SetShowingComponents(!bIsActive)
```

<a id="sym-1084811"></a>

## FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0802

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 219 · function

```
FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0802(bool bIsActive)
```

Лямбда AST · строки 219–231

```
218 Захват лямбды — [this]
220 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
221 Если (Settings)
223   Записывает в Settings->bHideUnloadedActors значение bHideUnloadedActors = bIsActive
224   Вызывает SaveConfig()
227 Если (auto ActorHierarchy = StaticCast<FActorHierarchy*>(Hierarchy.Get()))
229   Вызывает ActorHierarchy->SetShowingUnloadedActors(!bIsActive)
```

<a id="sym-1084812"></a>

## FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0902

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 237 · function

```
FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0902(bool bIsActive)
```

Лямбда AST · строки 237–249

```
236 Захват лямбды — [this]
238 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
239 Если (Settings)
241   Записывает в Settings->bHideEmptyFolders значение bHideEmptyFolders = bIsActive
242   Вызывает SaveConfig()
245 Если (auto ActorHierarchy = StaticCast<FActorHierarchy*>(Hierarchy.Get()))
247   Вызывает ActorHierarchy->SetShowingEmptyFolders(!bIsActive)
```

<a id="sym-1084813"></a>

## FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0a02

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 254 · function

```
FActorBrowsingMode::FActorBrowsingMode::__anonee4ec4ee0a02(const AActor* Actor)
```

Лямбда AST · строки 254–276

```
253 Захват лямбды — [this]
255 Если (Actor->SupportsSubRootSelection())
257   Возвращает true
260 Если (!bHideLevelInstanceHierarchy)
262   Если (const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>())
266     Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
268       Если (!LevelInstanceSubsystem->IsEditingLevelInstance(ParentLevelInstance) && !LevelInstanceSubsystem->IsEditingLevelInstancePropertyOverrides(ParentLevelInstance))
270         Возвращает false
275 Возвращает true
```

<a id="sym-1084814"></a>

## FActorBrowsingMode::~FActorBrowsingMode

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 284 · function

```
FActorBrowsingMode::~FActorBrowsingMode()
```

AST · строки 284–314

```
286 Если (RepresentingWorld.IsValid())
288   Если (UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition())
290     Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.RemoveAll(this)
293 Вызывает FSceneOutlinerDelegates::Get().OnComponentsUpdated.RemoveAll(this)
295 Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
297 Вызывает GEditor->OnSelectUnloadedActorsEvent().RemoveAll(this)
299 Если (UActorEditorContextSubsystem* ActorEditorContextSubsystem = UActorEditorContextSubsystem::Get())
301   Вызывает ActorEditorContextSubsystem->OnActorEditorContextSubsystemChanged().RemoveAll(this)
304 Вызывает FEditorDelegates::OnEditCutActorsBegin.RemoveAll(this)
305 Вызывает FEditorDelegates::OnEditCutActorsEnd.RemoveAll(this)
306 Вызывает FEditorDelegates::OnEditCopyActorsBegin.RemoveAll(this)
307 Вызывает FEditorDelegates::OnEditCopyActorsEnd.RemoveAll(this)
308 Вызывает FEditorDelegates::OnEditPasteActorsBegin.RemoveAll(this)
309 Вызывает FEditorDelegates::OnEditPasteActorsEnd.RemoveAll(this)
310 Вызывает FEditorDelegates::OnDuplicateActorsBegin.RemoveAll(this)
311 Вызывает FEditorDelegates::OnDuplicateActorsEnd.RemoveAll(this)
312 Вызывает FEditorDelegates::OnDeleteActorsBegin.RemoveAll(this)
313 Вызывает FEditorDelegates::OnDeleteActorsEnd.RemoveAll(this)
```

<a id="sym-1084815"></a>

## FActorBrowsingMode::Rebuild

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 316 · function

```
void FActorBrowsingMode::Rebuild()
```

AST · строки 316–342

```
319 Если (RepresentingWorld.IsValid())
321   Если (UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition())
323     Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.RemoveAll(this)
327 Вызывает FActorMode::Rebuild()
329 Записывает в FilteredActorCount значение 0
330 Записывает в FilteredUnloadedActorCount значение 0
331 Вызывает ApplicableUnloadedActors.Empty()
332 Вызывает ApplicableActors.Empty()
334 Записывает в bRepresentingWorldGameWorld значение RepresentingWorld.IsValid() && RepresentingWorld->IsGameWorld()
335 Записывает в bRepresentingWorldPartitionedWorld значение RepresentingWorld.IsValid() && RepresentingWorld->IsPartitionedWorld()
337 Если (bRepresentingWorldPartitionedWorld)
339   Объявляет — UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition();
340   Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.AddRaw(this, &FActorBrowsingMode::OnActorDescInstanceRemoved)
```

<a id="sym-1084816"></a>

## FActorBrowsingMode::GetStatusText

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 344 · function

```
FText FActorBrowsingMode::GetStatusText() const
```

AST · строки 344–385

```
346 Если (!RepresentingWorld.IsValid())
348   Возвращает FText()
352 Объявляет — const int32 TotalActorCount = ApplicableActors.Num() + ApplicableUnloadedActors.Num();
353 Объявляет — const int32 SelectedActorCount = SceneOutliner->GetSelection().Num<FActorTreeItem, FActorDescTreeItem>();
355 Если (!SceneOutliner->IsTextFilterActive())
357   Если (SelectedActorCount == 0)
359     Если (bRepresentingWorldPartitionedWorld)
361       Возвращает FText::Format(LOCTEXT("ShowingAllLoadedActorsFmt", "{0} actors ({1} loaded)"), FText::AsNumber(FilteredActorCount), FText::AsNumber(FilteredActorCount - FilteredUnloadedActorCount))
363     Иначе
365       Возвращает FText::Format(LOCTEXT("ShowingAllActorsFmt", "{0} actors"), FText::AsNumber(FilteredActorCount))
368   Иначе
370     Возвращает FText::Format(LOCTEXT("ShowingAllActorsSelectedFmt", "{0} actors ({1} selected)"), FText::AsNumber(FilteredActorCount), FText::AsNumber(SelectedActorCount))
373 Иначе
373   Если (SceneOutliner->IsTextFilterActive() && FilteredActorCount == 0)
375     Возвращает FText::Format(LOCTEXT("ShowingNoActorsFmt", "No matching actors ({0} total)"), FText::AsNumber(TotalActorCount))
377   Иначе
377     Если (SelectedActorCount != 0)
379       Возвращает FText::Format(LOCTEXT("ShowingOnlySomeActorsSelectedFmt", "Showing {0} of {1} actors ({2} selected)"), FText::AsNumber(FilteredActorCount), FText::AsNumber(TotalActorCount), FText::AsNumber(SelectedActorCount))
381     Иначе
383       Возвращает FText::Format(LOCTEXT("ShowingOnlySomeActorsFmt", "Showing {0} of {1} actors"), FText::AsNumber(FilteredActorCount), FText::AsNumber(TotalActorCount))
```

<a id="sym-1084817"></a>

## FActorBrowsingMode::GetStatusTextColor

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 387 · function

```
FSlateColor FActorBrowsingMode::GetStatusTextColor() const
```

AST · строки 387–401

```
389 Если (!SceneOutliner->IsTextFilterActive())
391   Возвращает FSlateColor::UseForeground()
393 Иначе
393   Если (FilteredActorCount == 0)
395     Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentRed")
397   Иначе
399     Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
```

<a id="sym-1084818"></a>

## FActorBrowsingMode::OnActorEditorContextSubsystemChanged

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 403 · function

```
void FActorBrowsingMode::OnActorEditorContextSubsystemChanged()
```

AST · строки 403–410

```
406 Если (const FActorBrowsingModeConfig* Settings = GetConstConfig(); Settings && (Settings->bShowOnlyActorsInCurrentDataLayers || Settings->bShowOnlyActorsInCurrentContentBundle))
408   Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1084819"></a>

## FActorBrowsingMode::OnToggleAlwaysFrameSelection

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 412 · function

```
void FActorBrowsingMode::OnToggleAlwaysFrameSelection()
```

AST · строки 412–422

```
414 Записывает в bAlwaysFrameSelection значение !bAlwaysFrameSelection
416 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
417 Если (Settings)
419   Записывает в Settings->bAlwaysFrameSelection значение bAlwaysFrameSelection
420   Вызывает SaveConfig()
```

<a id="sym-1084820"></a>

## FActorBrowsingMode::ShouldAlwaysFrameSelection

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 424 · function

```
bool FActorBrowsingMode::ShouldAlwaysFrameSelection() const
```

AST · строки 424–427

```
426 Возвращает bAlwaysFrameSelection
```

<a id="sym-1084821"></a>

## FActorBrowsingMode::OnToggleHideTemporaryActors

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 429 · function

```
void FActorBrowsingMode::OnToggleHideTemporaryActors()
```

AST · строки 429–441

```
431 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
432 Если (Settings)
434   Записывает в Settings->bHideTemporaryActors значение !Settings->bHideTemporaryActors
435   Вызывает SaveConfig()
437   Вызывает SceneOutliner->SetShowTransient(!Settings->bHideTemporaryActors)
439   Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1084822"></a>

## FActorBrowsingMode::ShouldHideTemporaryActors

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 443 · function

```
bool FActorBrowsingMode::ShouldHideTemporaryActors() const
```

AST · строки 443–452

```
445 Объявляет — const FActorBrowsingModeConfig* Settings = GetConstConfig();
446 Если (Settings)
448   Возвращает Settings->bHideTemporaryActors
451 Возвращает false
```

<a id="sym-1084823"></a>

## FActorBrowsingMode::OnToggleHideLevelInstanceHierarchy

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 454 · function

```
void FActorBrowsingMode::OnToggleHideLevelInstanceHierarchy()
```

AST · строки 454–472

```
456 Записывает в bHideLevelInstanceHierarchy значение !bHideLevelInstanceHierarchy
458 Объявляет — FActorBrowsingModeConfig* Settings = GetMutableConfig();
459 Если (Settings)
461   Записывает в Settings->bHideLevelInstanceHierarchy значение bHideLevelInstanceHierarchy
463   Вызывает SaveConfig()
466 Если (auto ActorHierarchy = StaticCast<FActorHierarchy*>(Hierarchy.Get()))
468   Вызывает ActorHierarchy->SetShowingLevelInstances(!bHideLevelInstanceHierarchy)
471 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1084824"></a>

## FActorBrowsingMode::ShouldHideLevelInstanceHierarchy

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 474 · function

```
bool FActorBrowsingMode::ShouldHideLevelInstanceHierarchy() const
```

AST · строки 474–483

```
476 Объявляет — const FActorBrowsingModeConfig* Settings = GetConstConfig();
477 Если (Settings)
479   Возвращает Settings->bHideLevelInstanceHierarchy
482 Возвращает false
```

<a id="sym-1084825"></a>

## FActorBrowsingMode::InitializeViewMenuExtender

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 485 · function

```
void FActorBrowsingMode::InitializeViewMenuExtender(TSharedPtr<FExtender> Extender)
```

AST · строки 485–591

```
487 Вызывает FActorModeInteractive::InitializeViewMenuExtender(Extender)
489 Вызывает Extender->AddMenuExtension(SceneOutliner::ExtensionHooks::Show, EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry( LOCTEXT("ToggleHideTemporaryActors", "Hide Temporary Actors"), LOCTEXT("ToggleHideTemporaryActorsToolTip", "When enabled, hides temporary/run-time Actors."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleHideTemporaryActors), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::ShouldHideTemporaryActors) ), NAME_None, EUserInterfaceActionType::ToggleButton ); MenuBuilder.AddMenuEntry( LOCTEXT("ToggleHideLevelInstanceContent", "Hide Level Instance Content"), LOCTEXT("ToggleHideLevelInstancesToolTip", "When enabled, hides all level instance content."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleHideLevelInstanceHierarchy), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::ShouldHideLevelInstanceHierarchy) ), NAME_None, EUserInterfaceActionType::ToggleButton ); }))
518 Вызывает Extender->AddMenuExtension(SceneOutliner::ExtensionHooks::Show, EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("OutlinerSelectionOptions", LOCTEXT("OptionsHeading", "Options")); MenuBuilder.AddMenuEntry( LOCTEXT("AlwaysFrameSelectionLabel", "Always Frame Selection"), LOCTEXT("AlwaysFrameSelectionTooltip", "When enabled, selecting an Actor in the Viewport also scrolls to that Actor in the Outliner."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleAlwaysFrameSelection), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::ShouldAlwaysFrameSelection) ), NAME_None, EUserInterfaceActionType::ToggleButton ); MenuBuilder.AddMenuEntry( LOCTEXT("FolderDoubleClickToggleCurrentFolderLabel", "Double Click toggles Current Folder"), LOCTEXT( "FolderDoubleClickToggleCurrentFolderTooltip", "When enabled, double clicking on a folder will result in it toggling its Current Folder state" "instead of its expansion." ), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleFolderDoubleClickMarkCurrentFolder), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::DoesFolderDoubleClickMarkCurrentFolder) ), NAME_None, EUserInterfaceActionType::ToggleButton ); MenuBuilder.AddMenuEntry( LOCTEXT("ShouldUpdateContentWhileInPIEFocusedLabel", "Update In PIE"), LOCTEXT("ShouldUpdateContentWhileInPIEFocusedLabelTooltip", "When enabled, the Outliner will update in PIE."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleShouldUpdateContentWhileInPIEFocused), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::ShouldUpdateContentWhileInPIEFocused), FIsActionButtonVisible::CreateLambda([this]() { return (WorldPartitionEditorModule ? !WorldPartitionEditorModule->GetDisablePIE() : true); }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); MenuBuilder.AddMenuEntry( LOCTEXT("CollapseOutlinerTreeOnNewSelectionLabel", "Collapse Hierarchy on Viewport Selection"), LOCTEXT("CollapseOutlinerTreeOnNewSelectionTooltip", "When enabled, all items except the one that was just selected are collapsed."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleCollapseOutlinerTreeOnNewSelection), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::CollapseOutlinerTreeOnNewSelection) ), NAME_None, EUserInterfaceActionType::ToggleButton ); MenuBuilder.EndSection(); MenuBuilder.BeginSection("World", LOCTEXT("ShowWorldHeading", "World")); MenuBuilder.AddSubMenu( LOCTEXT("ChooseWorldSubMenu", "Choose World"), LOCTEXT("ChooseWorldSubMenuToolTip", "Choose the world to display in the outliner."), FNewMenuDelegate::CreateRaw(this, &FActorMode::BuildWorldPickerMenu) ); MenuBuilder.EndSection(); }))
```

<a id="sym-1084826"></a>

## FActorBrowsingMode::InitializeViewMenuExtender::__anonee4ec4ee0b02

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 490 · function

```
FActorBrowsingMode::InitializeViewMenuExtender::__anonee4ec4ee0b02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 490–516

```
489 Захват лямбды — [this]
491 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleHideTemporaryActors", "Hide Temporary Actors"), LOCTEXT("ToggleHideTemporaryActorsToolTip", "When enabled, hides temporary/run-time Actors."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleHideTemporaryActors), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::ShouldHideTemporaryActors) ), NAME_None, EUserInterfaceActionType::ToggleButton )
504 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleHideLevelInstanceContent", "Hide Level Instance Content"), LOCTEXT("ToggleHideLevelInstancesToolTip", "When enabled, hides all level instance content."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleHideLevelInstanceHierarchy), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::ShouldHideLevelInstanceHierarchy) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1084827"></a>

## FActorBrowsingMode::InitializeViewMenuExtender::__anonee4ec4ee0c02

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 519 · function

```
FActorBrowsingMode::InitializeViewMenuExtender::__anonee4ec4ee0c02(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 519–590

```
518 Захват лямбды — [this]
520 Вызывает MenuBuilder.BeginSection("OutlinerSelectionOptions", LOCTEXT("OptionsHeading", "Options"))
522 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AlwaysFrameSelectionLabel", "Always Frame Selection"), LOCTEXT("AlwaysFrameSelectionTooltip", "When enabled, selecting an Actor in the Viewport also scrolls to that Actor in the Outliner."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleAlwaysFrameSelection), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::ShouldAlwaysFrameSelection) ), NAME_None, EUserInterfaceActionType::ToggleButton )
535 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FolderDoubleClickToggleCurrentFolderLabel", "Double Click toggles Current Folder"), LOCTEXT( "FolderDoubleClickToggleCurrentFolderTooltip", "When enabled, double clicking on a folder will result in it toggling its Current Folder state" "instead of its expansion." ), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleFolderDoubleClickMarkCurrentFolder), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::DoesFolderDoubleClickMarkCurrentFolder) ), NAME_None, EUserInterfaceActionType::ToggleButton )
552 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShouldUpdateContentWhileInPIEFocusedLabel", "Update In PIE"), LOCTEXT("ShouldUpdateContentWhileInPIEFocusedLabelTooltip", "When enabled, the Outliner will update in PIE."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleShouldUpdateContentWhileInPIEFocused), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::ShouldUpdateContentWhileInPIEFocused), FIsActionButtonVisible::CreateLambda([this]() { return (WorldPartitionEditorModule ? !WorldPartitionEditorModule->GetDisablePIE() : true); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
566 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CollapseOutlinerTreeOnNewSelectionLabel", "Collapse Hierarchy on Viewport Selection"), LOCTEXT("CollapseOutlinerTreeOnNewSelectionTooltip", "When enabled, all items except the one that was just selected are collapsed."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnToggleCollapseOutlinerTreeOnNewSelection), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorBrowsingMode::CollapseOutlinerTreeOnNewSelection) ), NAME_None, EUserInterfaceActionType::ToggleButton )
579 Вызывает MenuBuilder.EndSection()
581 Вызывает MenuBuilder.BeginSection("World", LOCTEXT("ShowWorldHeading", "World"))
583 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChooseWorldSubMenu", "Choose World"), LOCTEXT("ChooseWorldSubMenuToolTip", "Choose the world to display in the outliner."), FNewMenuDelegate::CreateRaw(this, &FActorMode::BuildWorldPickerMenu) )
589 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1084828"></a>

## FActorBrowsingMode::InitializeViewMenuExtender::__anonee4ec4ee0c02::__anonee4ec4ee0d02

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 560 · function

```
FActorBrowsingMode::InitializeViewMenuExtender::__anonee4ec4ee0c02::__anonee4ec4ee0d02()
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [this]
560 Возвращает (WorldPartitionEditorModule ? !WorldPartitionEditorModule->GetDisablePIE() : true)
```

<a id="sym-1084829"></a>

## FActorBrowsingMode::CreateShowOnlySelectedActorsFilter

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 593 · function

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateShowOnlySelectedActorsFilter()
```

AST · строки 593–600

```
595 Объявляет — auto IsActorSelected = [](const AActor* InActor) { return InActor && InActor->IsSelected(); };
599 Возвращает MakeShareable(new FActorFilter(FActorTreeItem::FFilterPredicate::CreateStatic(IsActorSelected), FSceneOutlinerFilter::EDefaultBehaviour::Fail, FActorTreeItem::FFilterPredicate::CreateStatic(IsActorSelected)))
```

<a id="sym-1084830"></a>

## FActorBrowsingMode::CreateShowOnlySelectedActorsFilter::__anonee4ec4ee0e02

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 596 · function

```
FActorBrowsingMode::CreateShowOnlySelectedActorsFilter::__anonee4ec4ee0e02(const AActor* InActor)
```

Лямбда AST · строки 596–598

```
595 Захват лямбды — []
597 Возвращает InActor && InActor->IsSelected()
```

<a id="sym-1084831"></a>

## FActorBrowsingMode::CreateIsInCurrentLevelFilter

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 602 · function

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateIsInCurrentLevelFilter()
```

AST · строки 602–641

```
604 Возвращает MakeShareable(new TSceneOutlinerPredicateFilter<ISceneOutlinerTreeItem>(ISceneOutlinerTreeItem::FFilterPredicate::CreateStatic([](const ISceneOutlinerTreeItem& InItem) { if (const FActorTreeItem* ActorItem = InItem.CastTo<FActorTreeItem>()) { if (const AActor* Actor = ActorItem->Actor.Get(); Actor && Actor->GetWorld()) { if (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor)) { if (LevelInstance->IsEditing()) { return Actor->GetWorld()->GetCurrentLevel() == LevelInstance->GetLoadedLevel(); } } return Actor->GetLevel()->IsCurrentLevel(); } } else if (const FActorFolderTreeItem* FolderItem = InItem.CastTo<FActorFolderTreeItem>()) { if (const UWorld* FolderWorld = FolderItem->World.Get()) { if (ULevel* FolderLevel = FolderItem->GetFolder().GetRootObjectAssociatedLevel()) { return FolderLevel->IsCurrentLevel(); } } } else if (const FComponentTreeItem* ComponentItem = InItem.CastTo<FComponentTreeItem>()) { if (const UActorComponent* Component = ComponentItem->Component.Get(); Component && Component->GetComponentLevel()) { return Component->GetComponentLevel()->IsCurrentLevel(); } } return false; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-1084832"></a>

## FActorBrowsingMode::CreateIsInCurrentLevelFilter::__anonee4ec4ee0f02

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 605 · function

```
FActorBrowsingMode::CreateIsInCurrentLevelFilter::__anonee4ec4ee0f02(const ISceneOutlinerTreeItem& InItem)
```

Лямбда AST · строки 605–640

```
604 Захват лямбды — []
606 Если (const FActorTreeItem* ActorItem = InItem.CastTo<FActorTreeItem>())
608   Если (const AActor* Actor = ActorItem->Actor.Get(); Actor && Actor->GetWorld())
610     Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor))
612       Если (LevelInstance->IsEditing())
614         Возвращает Actor->GetWorld()->GetCurrentLevel() == LevelInstance->GetLoadedLevel()
618     Возвращает Actor->GetLevel()->IsCurrentLevel()
621 Иначе
621   Если (const FActorFolderTreeItem* FolderItem = InItem.CastTo<FActorFolderTreeItem>())
623     Если (const UWorld* FolderWorld = FolderItem->World.Get())
625       Если (ULevel* FolderLevel = FolderItem->GetFolder().GetRootObjectAssociatedLevel())
627         Возвращает FolderLevel->IsCurrentLevel()
631   Иначе
631     Если (const FComponentTreeItem* ComponentItem = InItem.CastTo<FComponentTreeItem>())
633       Если (const UActorComponent* Component = ComponentItem->Component.Get(); Component && Component->GetComponentLevel())
635         Возвращает Component->GetComponentLevel()->IsCurrentLevel()
639 Возвращает false
```

<a id="sym-1084833"></a>

## FActorBrowsingMode::CreateIsInCurrentDataLayersFilter

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 643 · function

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateIsInCurrentDataLayersFilter()
```

AST · строки 643–663

```
645 Возвращает MakeShareable(new FActorFilter(FActorTreeItem::FFilterPredicate::CreateStatic([](const AActor* InActor) { const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InActor->GetWorld()); if (!DataLayerManager || DataLayerManager->GetActorEditorContextDataLayers().IsEmpty()) { return true; } for (const UDataLayerInstance* DataLayerInstance : InActor->GetDataLayerInstances()) { if (DataLayerInstance->IsInActorEditorContext()) { return true; } } return false; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-1084834"></a>

## FActorBrowsingMode::CreateIsInCurrentDataLayersFilter::__anonee4ec4ee1002

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 646 · function

```
FActorBrowsingMode::CreateIsInCurrentDataLayersFilter::__anonee4ec4ee1002(const AActor* InActor)
```

Лямбда AST · строки 646–662

```
645 Захват лямбды — []
647 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(InActor->GetWorld());
648 Если (!DataLayerManager || DataLayerManager->GetActorEditorContextDataLayers().IsEmpty())
650   Возвращает true
653 Перебор — for (const UDataLayerInstance* DataLayerInstance : InActor->GetDataLayerInstances())
655   Если (DataLayerInstance->IsInActorEditorContext())
657     Возвращает true
661 Возвращает false
```

<a id="sym-1084835"></a>

## FActorBrowsingMode::CreateIsInCurrentContentBundleFilter

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 665 · function

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateIsInCurrentContentBundleFilter()
```

AST · строки 665–675

```
667 Возвращает MakeShareable(new FActorFilter(FActorTreeItem::FFilterPredicate::CreateLambda([this](const AActor* InActor) { if (!WorldPartitionEditorModule || !WorldPartitionEditorModule->IsEditingContentBundle()) { return true; } return InActor->GetContentBundleGuid().IsValid() && WorldPartitionEditorModule->IsEditingContentBundle(InActor->GetContentBundleGuid()); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-1084836"></a>

## FActorBrowsingMode::CreateIsInCurrentContentBundleFilter::__anonee4ec4ee1102

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 668 · function

```
FActorBrowsingMode::CreateIsInCurrentContentBundleFilter::__anonee4ec4ee1102(const AActor* InActor)
```

Лямбда AST · строки 668–674

```
667 Захват лямбды — [this]
669 Если (!WorldPartitionEditorModule || !WorldPartitionEditorModule->IsEditingContentBundle())
671   Возвращает true
673 Возвращает InActor->GetContentBundleGuid().IsValid() && WorldPartitionEditorModule->IsEditingContentBundle(InActor->GetContentBundleGuid())
```

<a id="sym-1084837"></a>

## FActorBrowsingMode::CreateHideComponentsFilter

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 677 · function

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateHideComponentsFilter()
```

AST · строки 677–682

```
679 Возвращает MakeShared<TSceneOutlinerPredicateFilter<FComponentTreeItem>>(TSceneOutlinerPredicateFilter<FComponentTreeItem>( FComponentTreeItem::FFilterPredicate::CreateStatic([](const UActorComponent*) { return false; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-1084838"></a>

## FActorBrowsingMode::CreateHideComponentsFilter::__anonee4ec4ee1202

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 680 · function

```
FActorBrowsingMode::CreateHideComponentsFilter::__anonee4ec4ee1202(const UActorComponent*)
```

Лямбда AST · строки 680–680

```
680 Захват лямбды — []
680 Возвращает false
```

<a id="sym-1084839"></a>

## FActorBrowsingMode::CreateHideUnloadedActorsFilter

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 684 · function

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateHideUnloadedActorsFilter()
```

AST · строки 684–688

```
686 Возвращает MakeShareable(new FActorDescFilter(FActorDescTreeItem::FFilterPredicate::CreateStatic( [](const FWorldPartitionActorDescInstance* ActorDescInstance) { return false; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-1084840"></a>

## FActorBrowsingMode::CreateHideUnloadedActorsFilter::__anonee4ec4ee1302

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 687 · function

```
FActorBrowsingMode::CreateHideUnloadedActorsFilter::__anonee4ec4ee1302(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 687–687

```
687 Захват лямбды — []
687 Возвращает false
```

<a id="sym-1084841"></a>

## FActorBrowsingMode::CreateHideEmptyFoldersFilter

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 690 · function

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateHideEmptyFoldersFilter()
```

AST · строки 690–694

```
692 Возвращает MakeShareable(new FFolderFilter(FFolderTreeItem::FFilterPredicate::CreateStatic( [](const FFolder& Folder) { return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-1084842"></a>

## FActorBrowsingMode::CreateHideEmptyFoldersFilter::__anonee4ec4ee1402

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 693 · function

```
FActorBrowsingMode::CreateHideEmptyFoldersFilter::__anonee4ec4ee1402(const FFolder& Folder)
```

Лямбда AST · строки 693–693

```
693 Захват лямбды — []
693 Возвращает true
```

<a id="sym-1084843"></a>

## FActorBrowsingMode::RegisterContextMenu

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 699 · function

```
void FActorBrowsingMode::RegisterContextMenu()
```

AST · строки 699–713

```
701 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
703 Если (!ToolMenus->IsMenuRegistered(DefaultContextBaseMenuName))
705   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(DefaultContextBaseMenuName);
706   Вызывает Menu->AddDynamicSection("DynamicHierarchySection", FNewToolMenuDelegate::CreateStatic(&FActorBrowsingMode::FillDefaultContextBaseMenu))
709 Если (!ToolMenus->IsMenuRegistered(DefaultContextMenuName))
711   Вызывает ToolMenus->RegisterMenu(DefaultContextMenuName, DefaultContextBaseMenuName)
```

<a id="sym-1084844"></a>

## FActorBrowsingMode::FillDefaultContextBaseMenu

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 715 · function

```
void FActorBrowsingMode::FillDefaultContextBaseMenu(UToolMenu * InMenu)
```

AST · строки 715–893

```
717 Объявляет — USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>();
718 Если (!Context)
720   Завершает вызов без значения
723 Объявляет — TSharedPtr<SSceneOutliner> SharedOutliner = Context->SceneOutliner.Pin();
724 Объявляет — SSceneOutliner* SceneOutliner = SharedOutliner.Get();
725 Если (!SceneOutliner)
727   Завершает вызов без значения
732 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Section");
733 Записывает в Section.Label значение LOCTEXT("HierarchySectionName", "Hierarchy")
735 Если (Context->bShowParentTree)
737   Если (Context->NumSelectedItems == 0)
739     Вызывает FSceneOutlinerMenuHelper::AddMenuEntryCreateFolder(Section, *SceneOutliner)
741   Иначе
743     Если (Context->NumSelectedItems == 1)
745       Вызывает SceneOutliner->GetTree().GetSelectedItems()[0]->GenerateContextMenu(InMenu, *SceneOutliner)
749     Если (Context->NumSelectedItems > 0 && Context->NumSelectedFolders == Context->NumSelectedItems)
751       Вызывает Section.AddSubMenu( "SelectSubMenu", LOCTEXT("SelectSubmenu", "Select"), LOCTEXT("SelectSubmenu_Tooltip", "Select the contents of the current selection"), FNewToolMenuDelegate::CreateSP(SceneOutliner, &SSceneOutliner::FillSelectionSubMenu))
763 Объявляет — FToolMenuSection& MainSection = InMenu->AddSection("MainSection", LOCTEXT("OutlinerSectionName", "Outliner"));
767 Если (Context->bShowParentTree && Context->NumSelectedItems > 0 && Context->NumWorldsSelected == 0)
769   Вызывает MainSection.AddSubMenu( "MoveActorsTo", LOCTEXT("MoveActorsTo", "Move To"), LOCTEXT("MoveActorsTo_Tooltip", "Move selection to another folder"), FNewToolMenuDelegate::CreateSP(SceneOutliner, &SSceneOutliner::FillFoldersSubMenu))
776 Если (Context->bShowParentTree && Context->NumSelectedItems > 0)
779   Если (!Context->bRepresentingGameWorld && Context->bRepresentingPartitionedWorld)
781     Вызывает MainSection.AddMenuEntry( "ForceLoadItems", LOCTEXT("ForceLoad", "Force Load"), LOCTEXT("ForceLoadTooltip", "Keep the selected items loaded in the editor even when they don't overlap a loaded World Partition region"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SceneOutliner, &SSceneOutliner::PinSelectedItems), FCanExecuteAction::CreateLambda([SceneOutliner, Context]() { if (Context->NumPinnedItems != Context->NumSelectedItems || Context->NumSelectedFolders > 0) { return SceneOutliner->CanPinSelectedItems(); } return false; })))
797     Вызывает MainSection.AddMenuEntry( "ReleaseForceLoadItems", LOCTEXT("ReleaseForceLoad", "Release Force Load"), LOCTEXT("ReleaseForceLoadTooltip", "Allow the World Partition system to load and unload the selected items automatically"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SceneOutliner, &SSceneOutliner::UnpinSelectedItems), FCanExecuteAction::CreateLambda([SceneOutliner, Context]() { if (Context->NumPinnedItems != 0 || Context->NumSelectedFolders > 0) { return SceneOutliner->CanUnpinSelectedItems(); } return false; })))
816 Если (Context->NumSelectedItems > 0)
818   Вызывает SceneOutliner->AddSourceControlMenuOptions(InMenu)
822 Если (Context->bShowParentTree)
824   Объявляет — FToolMenuSection& ActorEditorContextSection = InMenu->AddSection("ActorEditorContextSection", LOCTEXT("ActorEditorContextSectionName", "Actor Editor Context"));
826   Если ((Context->NumSelectedItems == 1) && (Context->NumSelectedFolders == 1))
828     Вызывает ActorEditorContextSection.AddMenuEntry( "MakeCurrentFolder", LOCTEXT("MakeCurrentFolder", "Make Current Folder"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SceneOutliner]() { const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection(); if (Selection.SelectedItems.Num() == 1) { FSceneOutlinerTreeItemPtr Item = Selection.SelectedItems[0].Pin(); if (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>()) { if (FolderItem->World.IsValid()) { const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MakeCurrentActorFolder", "Make Current Actor Folder")); FActorFolders::Get().SetActorEditorContextFolder(*FolderItem->World, FolderItem->GetFolder()); } } } }), FCanExecuteAction::CreateLambda([SceneOutliner] { const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection(); if (Selection.SelectedItems.Num() == 1) { FSceneOutlinerTreeItemPtr Item = Selection.SelectedItems[0].Pin(); if (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>()) { return FolderItem->World.IsValid() && (FolderItem->World->GetCurrentLevel() == FolderItem->GetFolder().GetRootObjectAssociatedLevel()) && (FActorFolders::Get().GetActorEditorContextFolder(*FolderItem->World) != FolderItem->GetFolder()); } } return false; }) ) )
869   Объявляет — const FActorBrowsingMode* Mode = static_cast<const FActorBrowsingMode*>(SceneOutliner->GetMode());
870   Вызывает check(Mode)
872   Вызывает ActorEditorContextSection.AddMenuEntry( "ClearCurrentFolder", LOCTEXT("ClearCurrentFolder", "Clear Current Folder"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Mode]() { if (Mode->RepresentingWorld.IsValid()) { const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClearCurrentActorFolder", "Clear Current Actor Folder")); FActorFolders::Get().SetActorEditorContextFolder(*Mode->RepresentingWorld.Get(), FFolder::GetWorldRootFolder(Mode->RepresentingWorld.Get())); } }), FCanExecuteAction::CreateLambda([Mode] { return Mode->RepresentingWorld.IsValid() && !FActorFolders::Get().GetActorEditorContextFolder(*Mode->RepresentingWorld.Get()).IsNone(); }) ) )
```

<a id="sym-1084845"></a>

## FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1502

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 789 · function

```
FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1502()
```

Лямбда AST · строки 789–795

```
788 Захват лямбды — [SceneOutliner, Context]
790 Если (Context->NumPinnedItems != Context->NumSelectedItems || Context->NumSelectedFolders > 0)
792   Возвращает SceneOutliner->CanPinSelectedItems()
794 Возвращает false
```

<a id="sym-1084846"></a>

## FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1602

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 805 · function

```
FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1602()
```

Лямбда AST · строки 805–811

```
804 Захват лямбды — [SceneOutliner, Context]
806 Если (Context->NumPinnedItems != 0 || Context->NumSelectedFolders > 0)
808   Возвращает SceneOutliner->CanUnpinSelectedItems()
810 Возвращает false
```

<a id="sym-1084847"></a>

## FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1702

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 835 · function

```
FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1702()
```

Лямбда AST · строки 835–849

```
834 Захват лямбды — [SceneOutliner]
836 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
837 Если (Selection.SelectedItems.Num() == 1)
839   Объявляет — FSceneOutlinerTreeItemPtr Item = Selection.SelectedItems[0].Pin();
840   Если (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>())
842     Если (FolderItem->World.IsValid())
844       Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MakeCurrentActorFolder", "Make Current Actor Folder"));
845       Вызывает FActorFolders::Get().SetActorEditorContextFolder(*FolderItem->World, FolderItem->GetFolder())
```

<a id="sym-1084848"></a>

## FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1802

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 851 · function

```
FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1802
```

Лямбда AST · строки 851–864

```
850 Захват лямбды — [SceneOutliner]
852 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
853 Если (Selection.SelectedItems.Num() == 1)
855   Объявляет — FSceneOutlinerTreeItemPtr Item = Selection.SelectedItems[0].Pin();
856   Если (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>())
858     Возвращает FolderItem->World.IsValid() && (FolderItem->World->GetCurrentLevel() == FolderItem->GetFolder().GetRootObjectAssociatedLevel()) && (FActorFolders::Get().GetActorEditorContextFolder(*FolderItem->World) != FolderItem->GetFolder())
863 Возвращает false
```

<a id="sym-1084849"></a>

## FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1902

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 879 · function

```
FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1902()
```

Лямбда AST · строки 879–885

```
878 Захват лямбды — [Mode]
880 Если (Mode->RepresentingWorld.IsValid())
882   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClearCurrentActorFolder", "Clear Current Actor Folder"));
883   Вызывает FActorFolders::Get().SetActorEditorContextFolder(*Mode->RepresentingWorld.Get(), FFolder::GetWorldRootFolder(Mode->RepresentingWorld.Get()))
```

<a id="sym-1084850"></a>

## FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1a02

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 887 · function

```
FActorBrowsingMode::FillDefaultContextBaseMenu::__anonee4ec4ee1a02
```

Лямбда AST · строки 887–889

```
886 Захват лямбды — [Mode]
888 Возвращает Mode->RepresentingWorld.IsValid() && !FActorFolders::Get().GetActorEditorContextFolder(*Mode->RepresentingWorld.Get()).IsNone()
```

<a id="sym-1084851"></a>

## FActorBrowsingMode::BuildContextMenu

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 895 · function

```
TSharedPtr<SWidget> FActorBrowsingMode::BuildContextMenu()
```

AST · строки 895–945

```
897 Вызывает FActorBrowsingMode::RegisterContextMenu()
899 Объявляет — const FSceneOutlinerItemSelection ItemSelection(SceneOutliner->GetSelection());
901 Объявляет — USceneOutlinerMenuContext* ContextObject = NewObject<USceneOutlinerMenuContext>();
902 Записывает в ContextObject->SceneOutliner значение StaticCastSharedRef<SSceneOutliner>(SceneOutliner->AsShared())
903 Записывает в ContextObject->bShowParentTree значение SceneOutliner->GetSharedData().bShowParentTree
904 Записывает в ContextObject->NumSelectedItems значение ItemSelection.Num()
905 Записывает в ContextObject->NumSelectedFolders значение ItemSelection.Num<FFolderTreeItem>()
906 Записывает в ContextObject->NumWorldsSelected значение ItemSelection.Num<FWorldTreeItem>()
907 Записывает в ContextObject->bRepresentingGameWorld значение bRepresentingWorldGameWorld
908 Записывает в ContextObject->bRepresentingPartitionedWorld значение bRepresentingWorldPartitionedWorld
910 Объявляет — int32 NumPinnedItems = 0;
911 Если (RepresentingWorld.IsValid())
913   Если (const UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition())
915     Вызывает ItemSelection.ForEachItem<IActorBaseTreeItem>([WorldPartition, &NumPinnedItems](const IActorBaseTreeItem& ActorItem) { if (WorldPartition->IsActorPinned(ActorItem.GetGuid())) { ++NumPinnedItems; } return true; })
925 Записывает в ContextObject->NumPinnedItems значение NumPinnedItems
927 Объявляет — FToolMenuContext Context(ContextObject);
929 Объявляет — FName MenuName = DefaultContextMenuName;
930 Вызывает SceneOutliner->GetSharedData().ModifyContextMenu.ExecuteIfBound(MenuName, Context)
933 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
934 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
936 Перебор — for (const FToolMenuSection& Section : Menu->Sections)
938   Если (Section.Blocks.Num() > 0)
940     Возвращает ToolMenus->GenerateWidget(Menu)
944 Возвращает nullptr
```

<a id="sym-1084852"></a>

## FActorBrowsingMode::BuildContextMenu::__anonee4ec4ee1b02

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 916 · function

```
FActorBrowsingMode::BuildContextMenu::__anonee4ec4ee1b02(const IActorBaseTreeItem& ActorItem)
```

Лямбда AST · строки 916–922

```
915 Захват лямбды — [WorldPartition, &NumPinnedItems]
917 Если (WorldPartition->IsActorPinned(ActorItem.GetGuid()))
919   Операция — ++NumPinnedItems
921 Возвращает true
```

<a id="sym-1084853"></a>

## FActorBrowsingMode::CreateContextMenu

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 947 · function

```
TSharedPtr<SWidget> FActorBrowsingMode::CreateContextMenu()
```

AST · строки 947–966

```
949 Объявляет — TArray<AActor*> SelectedActors;
950 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
953 Если (GEditor->GetSelectedComponentCount() > 0)
956   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClickingOnActorsContextMenu", "Clicking on Actors (context menu)"));
957   Объявляет — USelection* ComponentSelection = GEditor->GetSelectedComponents();
958   Вызывает ComponentSelection->Modify(false)
959   Вызывает ComponentSelection->DeselectAll()
961   Вызывает GUnrealEd->UpdatePivotLocationForSelection()
962   Вызывает GEditor->RedrawLevelEditingViewports(false)
965 Возвращает BuildContextMenu()
```

<a id="sym-1084854"></a>

## FActorBrowsingMode::OnItemAdded

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 968 · function

```
void FActorBrowsingMode::OnItemAdded(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 968–990

```
970 Если (const FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>())
974   Операция — ++FilteredActorCount
976   Если (!Item->Flags.bIsFilteredOut)
979     Если (GEditor->GetSelectedActors()->IsSelected(ActorItem->Actor.Get()))
981       Вызывает SceneOutliner->SetItemSelection(Item, true)
985 Иначе
985   Если (Item->IsA<FActorDescTreeItem>())
987     Операция — ++FilteredActorCount
988     Операция — ++FilteredUnloadedActorCount
```

<a id="sym-1084855"></a>

## FActorBrowsingMode::OnItemRemoved

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 992 · function

```
void FActorBrowsingMode::OnItemRemoved(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 992–1003

```
994 Если (Item->IsA<FActorTreeItem>())
996   Операция — --FilteredActorCount
998 Иначе
998   Если (Item->IsA<FActorDescTreeItem>())
1000     Операция — --FilteredActorCount
1001     Операция — --FilteredUnloadedActorCount
```

<a id="sym-1084856"></a>

## FActorBrowsingMode::OnComponentsUpdated

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1005 · function

```
void FActorBrowsingMode::OnComponentsUpdated()
```

AST · строки 1005–1010

```
1007 Вызывает UE_LOGF(LogSceneOutliner, VeryVerbose, "FullRefresh requested by FActorBrowsingMode::OnComponentsUpdated")
1009 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1084857"></a>

## FActorBrowsingMode::OnLevelActorDeleted

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1012 · function

```
void FActorBrowsingMode::OnLevelActorDeleted(AActor * Actor)
```

Передаёт управление ApplicableActors.Remove с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 1012–1015

```
1014 Вызывает ApplicableActors.Remove(Actor)
```

<a id="sym-1084858"></a>

## FActorBrowsingMode::OnSelectUnloadedActors

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1017 · function

```
void FActorBrowsingMode::OnSelectUnloadedActors(const TArray<FGuid> & ActorGuids)
```

AST · строки 1017–1048

```
1019 Если (RepresentingWorld.IsValid())
1021   Если (UWorldPartition* WorldPartition = RepresentingWorld->GetWorldPartition())
1023     Объявляет — TArray<FSceneOutlinerTreeItemPtr> ItemsToSelect;
1024     Вызывает ItemsToSelect.Reserve(ActorGuids.Num())
1025     Перебор — for (const FGuid& ActorGuid : ActorGuids)
1027       Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(ActorGuid))
1029         Если (FSceneOutlinerTreeItemPtr ItemPtr = SceneOutliner->GetTreeItem(FActorDescTreeItem::ComputeTreeItemID(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance())))
1031           Вызывает ItemsToSelect.Add(ItemPtr)
1036     Если (ItemsToSelect.Num())
1038       Вызывает SceneOutliner->SetItemSelection(ItemsToSelect, true)
1039       Вызывает SceneOutliner->ScrollItemIntoView(ItemsToSelect.Last())
1041       Если (const FActorDescTreeItem* ActorDescItem = ItemsToSelect.Last()->CastTo<FActorDescTreeItem>())
1043         Вызывает ActorDescItem->FocusActorBounds()
```

<a id="sym-1084859"></a>

## FActorBrowsingMode::OnActorDescInstanceRemoved

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1050 · function

```
void FActorBrowsingMode::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * InActorDescInstance)
```

Передаёт управление ApplicableUnloadedActors.Remove с аргументами InActorDescInstance. Сам вызов записан как отдельная инструкция.

AST · строки 1050–1053

```
1052 Вызывает ApplicableUnloadedActors.Remove(InActorDescInstance)
```

<a id="sym-1084860"></a>

## FActorBrowsingMode::OnItemSelectionChanged

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1055 · function

```
void FActorBrowsingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 1055–1160

```
1057 Объявляет — TSet<AActor*> OutlinerSelectedActors(Selection.GetData<AActor*>(SceneOutliner::FActorSelector()));
1058 Объявляет — TSet<AActor*> ActorsToSelect;
1059 Вызывает ActorsToSelect.Reserve(OutlinerSelectedActors.Num())
1061 Вызывает SynchronizeSelectedActorDescs()
1063 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
1064 Если (UTypedElementSelectionSet* SelectionSet = ActorSelection->GetElementSelectionSet())
1066   Объявляет — TSet<AActor*> EditorSelectedActors(SelectionSet->GetSelectedObjects<AActor>());
1068   Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
1069   Если (ModifierKeys.IsControlDown())
1071     Перебор — for (AActor* SelectedActor : EditorSelectedActors)
1074       Объявляет — FSceneOutlinerTreeItemPtr Outliner = SceneOutliner->GetTreeItem(SelectedActor);
1075       Если (!Outliner && SelectedActor != nullptr)
1077         Вызывает OutlinerSelectedActors.Add(SelectedActor)
1082   Объявляет — bool bChanged = false;
1083   Объявляет — bool bAnyInPIE = false;
1084   Перебор — for (AActor* Actor : OutlinerSelectedActors)
1086     Если (!bAnyInPIE && Actor && Actor->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
1088       Записывает в bAnyInPIE значение true
1091     Если (!EditorSelectedActors.Contains(Actor))
1093       Записывает в bChanged значение true
1097     Объявляет — AActor* RootSelectionParent = Actor ? Actor->GetRootSelectionParent() : nullptr;
1098     Если (!RootSelectionParent || !OutlinerSelectedActors.Contains(RootSelectionParent))
1100       Вызывает ActorsToSelect.Add(Actor)
1104   Перебор — for (const AActor* SelectedActor : EditorSelectedActors)
1106     Если (!bAnyInPIE && SelectedActor && SelectedActor->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
1108       Записывает в bAnyInPIE значение true
1111     Если (!ActorsToSelect.Contains(SelectedActor))
1114       Записывает в bChanged значение true
1117       Если (const AGroupActor* DeselectedGroupActor = Cast<AGroupActor>(SelectedActor))
1119         Объявляет — TArray<AActor*> GroupActors;
1120         Вызывает DeselectedGroupActor->GetGroupActors(GroupActors)
1122         Перебор — for (AActor* GroupActor : GroupActors)
1124           Вызывает ActorsToSelect.Remove(GroupActor)
1131   Если (bChanged)
1133     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClickingOnActors", "Clicking on Actors"), !bAnyInPIE);
1135     Объявляет — TArray<FTypedElementHandle> ElementsToSelect;
1136     Перебор — for (auto* Actor : ActorsToSelect)
1138       Вызывает UE_LOGF(LogActorBrowser, Verbose, "Clicking on Actor (world outliner): %ls (%ls)", *Actor->GetClass()->GetName(), *Actor->GetActorLabel())
1139       Вызывает ElementsToSelect.Add(UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
1143     Объявляет — const FTypedElementSelectionOptions SelectionOptions = FTypedElementSelectionOptions() .SetAllowHidden(true) .SetWarnIfLocked(false) .SetAllowLegacyNotifications(false) .SetAllowSubRootSelection(true);
1149     Объявляет — FTypedElementList::FScopedClearNewPendingChange ClearNewPendingChange = SelectionSet->GetScopedClearNewPendingChange();
1150     Вызывает SelectionSet->SetSelection(ElementsToSelect, SelectionOptions)
1151     Вызывает SelectionSet->NotifyPendingChanges()
1155     Вызывает SetAsMostRecentOutliner()
1158   Вызывает SceneOutliner->RefreshSelection()
```

<a id="sym-1084861"></a>

## FActorBrowsingMode::OnItemDoubleClick

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1162 · function

```
void FActorBrowsingMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 1162–1222

```
1164 Если (const FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>())
1166   Если (AActor* Actor = ActorItem->Actor.Get())
1168     Объявляет — ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor);
1169     Если (LevelInstance && FSlateApplication::Get().GetModifierKeys().IsAltDown())
1171       Если (LevelInstance->CanEnterEdit())
1173         Вызывает LevelInstance->EnterEdit()
1175       Иначе
1175         Если (LevelInstance->CanExitEdit())
1177           Вызывает LevelInstance->ExitEdit()
1180     Иначе
1180       Если (Item->CanInteract())
1182         Объявляет — FSceneOutlinerItemSelection Selection(SceneOutliner->GetSelection());
1183         Если (Selection.Has<FActorTreeItem>())
1185           Объявляет — const bool bActiveViewportOnly = false;
1186           Вызывает GEditor->MoveViewportCamerasToActor(Selection.GetData<AActor*>(SceneOutliner::FActorSelector()), bActiveViewportOnly)
1189       Иначе
1191         Объявляет — const bool bActiveViewportOnly = false;
1192         Вызывает GEditor->MoveViewportCamerasToActor(*Actor, bActiveViewportOnly)
1196 Иначе
1196   Если (const FActorDescTreeItem* ActorDescItem = Item->CastTo<FActorDescTreeItem>())
1198     Вызывает ActorDescItem->FocusActorBounds()
1200   Иначе
1200     Если (const FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>())
1202       Если (DoesFolderDoubleClickMarkCurrentFolder())
1204         Если (UWorld* World = FolderItem->World.Get())
1206           Объявляет — const FScopedTransaction Transaction( LOCTEXT("ToggleCurrentActorFolder", "Toggle Current Actor Folder") );
1210           Объявляет — const FFolder CurrentContextFolder = FActorFolders::Get().GetActorEditorContextFolder(*World);
1211           Если (CurrentContextFolder == FolderItem->GetFolder())
1213             Вызывает FActorFolders::Get().SetActorEditorContextFolder(*World, FFolder::GetWorldRootFolder(World))
1215           Иначе
1217             Вызывает FActorFolders::Get().SetActorEditorContextFolder(*World, FolderItem->GetFolder())
```

<a id="sym-1084862"></a>

## FActorBrowsingMode::HasCustomFolderDoubleClick

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1224 · function

```
bool FActorBrowsingMode::HasCustomFolderDoubleClick() const
```

Возвращает результат DoesFolderDoubleClickMarkCurrentFolder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1224–1227

```
1226 Возвращает DoesFolderDoubleClickMarkCurrentFolder()
```

<a id="sym-1084863"></a>

## FActorBrowsingMode::OnToggleFolderDoubleClickMarkCurrentFolder

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1229 · function

```
void FActorBrowsingMode::OnToggleFolderDoubleClickMarkCurrentFolder()
```

AST · строки 1229–1244

```
1231 Если (FActorBrowsingModeConfig* Settings = GetMutableConfig())
1233   Если (Settings->FolderDoubleClickMethod == EActorBrowsingFolderDoubleClickMethod::ToggleCurrentFolder)
1235     Записывает в Settings->FolderDoubleClickMethod значение EActorBrowsingFolderDoubleClickMethod::ToggleExpansion
1237   Иначе
1239     Записывает в Settings->FolderDoubleClickMethod значение EActorBrowsingFolderDoubleClickMethod::ToggleCurrentFolder
1242   Вызывает SaveConfig()
```

<a id="sym-1084864"></a>

## FActorBrowsingMode::DoesFolderDoubleClickMarkCurrentFolder

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1246 · function

```
bool FActorBrowsingMode::DoesFolderDoubleClickMarkCurrentFolder() const
```

AST · строки 1246–1254

```
1248 Если (const FActorBrowsingModeConfig* Settings = GetConstConfig())
1250   Возвращает Settings->FolderDoubleClickMethod == EActorBrowsingFolderDoubleClickMethod::ToggleCurrentFolder
1253 Возвращает false
```

<a id="sym-1084865"></a>

## FActorBrowsingMode::OnToggleShouldUpdateContentWhileInPIEFocused

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1256 · function

```
void FActorBrowsingMode::OnToggleShouldUpdateContentWhileInPIEFocused()
```

AST · строки 1256–1264

```
1258 Если (FActorBrowsingModeConfig* Settings = GetMutableConfig())
1260   Записывает в Settings->bShouldUpdateContentWhileInPIEFocused значение !Settings->bShouldUpdateContentWhileInPIEFocused
1261   Записывает в bShouldUpdateContentWhileInPIEFocused значение Settings->bShouldUpdateContentWhileInPIEFocused
1262   Вызывает SaveConfig()
```

<a id="sym-1084866"></a>

## FActorBrowsingMode::ShouldUpdateContentWhileInPIEFocused

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1266 · function

```
bool FActorBrowsingMode::ShouldUpdateContentWhileInPIEFocused() const
```

AST · строки 1266–1269

```
1268 Возвращает bShouldUpdateContentWhileInPIEFocused
```

<a id="sym-1084867"></a>

## FActorBrowsingMode::OnToggleCollapseOutlinerTreeOnNewSelection

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1271 · function

```
void FActorBrowsingMode::OnToggleCollapseOutlinerTreeOnNewSelection()
```

AST · строки 1271–1279

```
1273 Если (FActorBrowsingModeConfig* Settings = GetMutableConfig())
1275   Записывает в Settings->bCollapseOutlinerTreeOnNewSelection значение !Settings->bCollapseOutlinerTreeOnNewSelection
1276   Записывает в bCollapseOutlinerTreeOnNewSelection значение Settings->bCollapseOutlinerTreeOnNewSelection
1277   Вызывает SaveConfig()
```

<a id="sym-1084868"></a>

## FActorBrowsingMode::CollapseOutlinerTreeOnNewSelection

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1281 · function

```
bool FActorBrowsingMode::CollapseOutlinerTreeOnNewSelection() const
```

AST · строки 1281–1284

```
1283 Возвращает bCollapseOutlinerTreeOnNewSelection
```

<a id="sym-1084869"></a>

## FActorBrowsingMode::OnFilterTextCommited

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1286 · function

```
void FActorBrowsingMode::OnFilterTextCommited(FSceneOutlinerItemSelection & Selection,ETextCommit::Type CommitType)
```

AST · строки 1286–1314

```
1289 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
1292 Объявляет — const bool bNoteSelectionChange = false;
1293 Объявляет — const bool bDeselectBSPSurfs = false;
1294 Объявляет — const bool WarnAboutManyActors = true;
1295 Вызывает GEditor->SelectNone(bNoteSelectionChange, bDeselectBSPSurfs, WarnAboutManyActors)
1296 Перебор — for (AActor* Actor : Selection.GetData<AActor*>(SceneOutliner::FActorSelector()))
1298   Объявляет — const bool bShouldSelect = true;
1299   Объявляет — const bool bSelectEvenIfHidden = false;
1300   Вызывает GEditor->SelectActor(Actor, bShouldSelect, bNoteSelectionChange, bSelectEvenIfHidden)
1304 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation(/*bNotify*/false)
1307 Вызывает GEditor->NoteSelectionChange()
1311 Вызывает SceneOutliner->SetKeyboardFocus()
1313 Вызывает SetAsMostRecentOutliner()
```

<a id="sym-1084870"></a>

## FActorBrowsingMode::OnItemPassesFilters

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1316 · function

```
void FActorBrowsingMode::OnItemPassesFilters(const ISceneOutlinerTreeItem & Item)
```

AST · строки 1316–1326

```
1318 Если (const FActorTreeItem* const ActorItem = Item.CastTo<FActorTreeItem>())
1320   Вызывает ApplicableActors.Add(ActorItem->Actor)
1322 Иначе
1322   Если (const FActorDescTreeItem* const ActorDescItem = Item.CastTo<FActorDescTreeItem>(); ActorDescItem && ActorDescItem->IsValid())
1324     Вызывает ApplicableUnloadedActors.Add(ActorDescItem->ActorDescHandle)
```

<a id="sym-1084871"></a>

## FActorBrowsingMode::OnKeyDown

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1328 · function

```
FReply FActorBrowsingMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 1328–1350

```
1330 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1331 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
1332 Объявляет — const FInputChord CheckChord( InKeyEvent.GetKey(), EModifierKey::FromBools(ModifierKeys.IsControlDown(), ModifierKeys.IsAltDown(), ModifierKeys.IsShiftDown(), ModifierKeys.IsCommandDown()) );
1335 Если (FEditorViewportCommands::Get().FocusViewportToSelection->HasActiveChord(CheckChord))
1337   Если (Selection.Num() == 1)
1339     Объявляет — FSceneOutlinerTreeItemPtr ItemToFocus = Selection.SelectedItems[0].Pin();
1341     Если (ItemToFocus.IsValid())
1343       Вызывает SceneOutliner->ScrollItemIntoView(ItemToFocus)
1349 Возвращает FReply::Unhandled()
```

<a id="sym-1084872"></a>

## FActorBrowsingMode::CanDelete

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1352 · function

```
bool FActorBrowsingMode::CanDelete() const
```

AST · строки 1352–1357

```
1354 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
1355 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
1356 Возвращает (NumberOfFolders > 0 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-1084873"></a>

## FActorBrowsingMode::CanRename

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1359 · function

```
bool FActorBrowsingMode::CanRename() const
```

AST · строки 1359–1364

```
1361 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
1362 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
1363 Возвращает (NumberOfFolders == 1 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-1084874"></a>

## FActorBrowsingMode::CanRenameItem

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1366 · function

```
bool FActorBrowsingMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 1366–1370

```
1369 Возвращает (Item.IsValid() && (Item.IsA<FActorTreeItem>() || Item.IsA<FFolderTreeItem>()))
```

<a id="sym-1084875"></a>

## FActorBrowsingMode::CanCut

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1372 · function

```
bool FActorBrowsingMode::CanCut() const
```

AST · строки 1372–1377

```
1374 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
1375 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
1376 Возвращает (NumberOfFolders > 0 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-1084876"></a>

## FActorBrowsingMode::CanCopy

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1379 · function

```
bool FActorBrowsingMode::CanCopy() const
```

AST · строки 1379–1384

```
1381 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
1382 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
1383 Возвращает (NumberOfFolders > 0 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-1084877"></a>

## FActorBrowsingMode::CanPaste

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1386 · function

```
bool FActorBrowsingMode::CanPaste() const
```

Возвращает результат CanPasteFoldersOnlyFromClipboard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1386–1389

```
1388 Возвращает CanPasteFoldersOnlyFromClipboard()
```

<a id="sym-1084878"></a>

## FActorBrowsingMode::HasErrors

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1391 · function

```
bool FActorBrowsingMode::HasErrors() const
```

AST · строки 1391–1399

```
1393 Если (RepresentingWorld.IsValid() && !bRepresentingWorldGameWorld && bRepresentingWorldPartitionedWorld && WorldPartitionEditorModule)
1395   Возвращает WorldPartitionEditorModule->HasErrors(RepresentingWorld.Get())
1398 Возвращает false
```

<a id="sym-1084879"></a>

## FActorBrowsingMode::GetErrorsText

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1401 · function

```
FText FActorBrowsingMode::GetErrorsText() const
```

Возвращает результат LOCTEXT с аргументами "WorldHasInvalidActorFiles", "The world contains invalid actor files. Click the Repair button to repair them.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1401–1404

```
1403 Возвращает LOCTEXT("WorldHasInvalidActorFiles", "The world contains invalid actor files. Click the Repair button to repair them.")
```

<a id="sym-1084880"></a>

## FActorBrowsingMode::RepairErrors

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1406 · function

```
void FActorBrowsingMode::RepairErrors() const
```

AST · строки 1406–1412

```
1408 Если (RepresentingWorld.IsValid() && !bRepresentingWorldGameWorld && bRepresentingWorldPartitionedWorld && WorldPartitionEditorModule)
1410   Вызывает WorldPartitionEditorModule->RepairErrors(RepresentingWorld.Get())
```

<a id="sym-1084881"></a>

## FActorBrowsingMode::BindCommands

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1414 · function

```
void FActorBrowsingMode::BindCommands(const TSharedRef<FUICommandList> & OutCommandList)
```

AST · строки 1414–1436

```
1416 Вызывает OutCommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnExecuteRename ), FCanExecuteAction::CreateRaw(this, &FActorBrowsingMode::CanExecuteRename))
1422 Если (SceneOutliner && SceneOutliner->GetSharedData().CustomDelete.IsBound())
1424   Вызывает OutCommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnExecuteDelete), FCanExecuteAction::CreateRaw(this, &FActorBrowsingMode::CanDelete) )
1431 Вызывает OutCommandList->MapAction( FActorBrowsingModeCommands::Get().Refresh, FExecuteAction::CreateRaw(this, &FActorBrowsingMode::OnExecuteRefresh))
1435 Вызывает FInputBindingManager::Get().RegisterCommandList(FActorBrowsingModeCommands::Get().GetContextName(), OutCommandList)
```

<a id="sym-1084882"></a>

## FActorBrowsingMode::CanPasteFoldersOnlyFromClipboard

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1438 · function

```
bool FActorBrowsingMode::CanPasteFoldersOnlyFromClipboard() const
```

AST · строки 1438–1445

```
1442 Объявляет — FString PasteString;
1443 Вызывает FPlatformApplicationMisc::ClipboardPaste(PasteString)
1444 Возвращает PasteString.StartsWith("BEGIN FOLDERLIST")
```

<a id="sym-1084883"></a>

## FActorBrowsingMode::OnExecuteDelete

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1447 · function

```
void FActorBrowsingMode::OnExecuteDelete()
```

AST · строки 1447–1461

```
1449 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1450 Если (SceneOutliner->GetSharedData().CustomDelete.IsBound())
1452   Вызывает SceneOutliner->GetSharedData().CustomDelete.Execute(Selection.SelectedItems)
1454 Иначе
1456   Если (RepresentingWorld.IsValid())
1458     Вызывает GUnrealEd->Exec(RepresentingWorld.Get(), TEXT("DELETE"))
```

<a id="sym-1084884"></a>

## FActorBrowsingMode::OnExecuteRefresh

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1463 · function

```
void FActorBrowsingMode::OnExecuteRefresh()
```

Передаёт управление SceneOutliner->FullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1463–1466

```
1465 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1084885"></a>

## FActorBrowsingMode::OnExecuteRename

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1468 · function

```
void FActorBrowsingMode::OnExecuteRename()
```

AST · строки 1468–1481

```
1470 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1471 Если (Selection.Num() == 1)
1473   Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = Selection.SelectedItems[0].Pin();
1475   Если (ItemToRename.IsValid() && CanRenameItem(*ItemToRename) && ItemToRename->CanInteract())
1477     Вызывает SceneOutliner->SetPendingRenameItem(ItemToRename)
1478     Вызывает SceneOutliner->ScrollItemIntoView(ItemToRename)
```

<a id="sym-1084886"></a>

## FActorBrowsingMode::CanExecuteRename

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1483 · function

```
bool FActorBrowsingMode::CanExecuteRename()
```

AST · строки 1483–1492

```
1485 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1486 Если (Selection.Num() == 1)
1488   Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = Selection.SelectedItems[0].Pin();
1489   Возвращает ItemToRename.IsValid() && CanRenameItem(*ItemToRename) && ItemToRename->CanInteract()
1491 Возвращает false
```

<a id="sym-1084887"></a>

## FActorBrowsingMode::SynchronizeSelectedActorDescs

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1494 · function

```
void FActorBrowsingMode::SynchronizeSelectedActorDescs()
```

AST · строки 1494–1507

```
1496 Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(RepresentingWorld.Get()))
1498   Объявляет — const FSceneOutlinerItemSelection Selection = SceneOutliner->GetSelection();
1499   Объявляет — TArray<FWorldPartitionHandle> SelectedActorHandles = Selection.GetData<FWorldPartitionHandle>(SceneOutliner::FActorHandleSelector());
1501   Вызывает WorldPartitionSubsystem->SelectedActorHandles.Empty()
1502   Перебор — for (const FWorldPartitionHandle& ActorHandle : SelectedActorHandles)
1504     Вызывает WorldPartitionSubsystem->SelectedActorHandles.Add(ActorHandle)
```

<a id="sym-1084888"></a>

## FActorBrowsingMode::CreateNewFolder

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1509 · function

```
FFolder FActorBrowsingMode::CreateNewFolder()
```

AST · строки 1509–1521

```
1511 Если (TStrongObjectPtr<UWorld> World = RepresentingWorld.Pin())
1513   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_CreateFolder", "Create Folder"));
1514   Объявляет — TArray<FFolder> SelectedFolders = SceneOutliner->GetSelection().GetData<FFolder>(SceneOutliner::FFolderPathSelector());
1515   Объявляет — const FFolder NewFolderName = FActorFolders::Get().GetDefaultFolderForSelection(*World, &SelectedFolders);
1516   Вызывает FActorFolders::Get().CreateFolderContainingSelection(*World, NewFolderName)
1517   Возвращает NewFolderName
1520 Возвращает FFolder()
```

<a id="sym-1084889"></a>

## FActorBrowsingMode::GetFolder

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1523 · function

```
FFolder FActorBrowsingMode::GetFolder(const FFolder & ParentPath,const FName & LeafName)
```

AST · строки 1523–1531

```
1526 Если (TStrongObjectPtr<UWorld> World = RepresentingWorld.Pin())
1528   Возвращает FActorFolders::Get().GetFolderName(*World, ParentPath, LeafName)
1530 Возвращает FFolder()
```

<a id="sym-1084890"></a>

## FActorBrowsingMode::CreateFolder

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1533 · function

```
bool FActorBrowsingMode::CreateFolder(const FFolder & NewPath)
```

AST · строки 1533–1540

```
1535 Если (TStrongObjectPtr<UWorld> World = RepresentingWorld.Pin())
1537   Возвращает FActorFolders::Get().CreateFolder(*World, NewPath)
1539 Возвращает false
```

<a id="sym-1084891"></a>

## FActorBrowsingMode::ReparentItemToFolder

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1542 · function

```
bool FActorBrowsingMode::ReparentItemToFolder(const FFolder & FolderPath,const FSceneOutlinerTreeItemPtr & Item)
```

AST · строки 1542–1554

```
1544 Если (FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>())
1547   Если (ActorItem->Actor->GetFolderRootObject() == FolderPath.GetRootObject())
1549     Вызывает ActorItem->Actor->SetFolderPath_Recursively(FolderPath.GetPath())
1550     Возвращает true
1553 Возвращает false
```

<a id="sym-1084892"></a>

## ActorBrowsingModeUtils::RecursiveFolderExpandChildren

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1558 · function

```
void ActorBrowsingModeUtils::RecursiveFolderExpandChildren(SSceneOutliner * SceneOutliner,const FSceneOutlinerTreeItemPtr & Item)
```

AST · строки 1558–1569

```
1560 Если (Item.IsValid())
1562   Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : Item->GetChildren())
1564     Объявляет — FSceneOutlinerTreeItemPtr ChildPtr = Child.Pin();
1565     Вызывает SceneOutliner->SetItemExpansion(ChildPtr, true)
1566     Вызывает RecursiveFolderExpandChildren(SceneOutliner, ChildPtr)
```

<a id="sym-1084893"></a>

## ActorBrowsingModeUtils::RecursiveActorSelect

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1571 · function

```
void ActorBrowsingModeUtils::RecursiveActorSelect(SSceneOutliner * SceneOutliner,const FSceneOutlinerTreeItemPtr & Item,bool bSelectImmediateChildrenOnly)
```

AST · строки 1571–1611

```
1573 Если (Item.IsValid())
1576   Если (FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>())
1578     Если (AActor* Actor = ActorItem->Actor.Get())
1580       Вызывает GEditor->SelectActor(Actor, true, false)
1584   Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : Item->GetChildren())
1586     Объявляет — FSceneOutlinerTreeItemPtr ChildPtr = Child.Pin();
1587     Если (ChildPtr.IsValid())
1589       Если (FActorTreeItem* ActorItem = ChildPtr->CastTo<FActorTreeItem>())
1591         Если (AActor* Actor = ActorItem->Actor.Get())
1593           Вызывает GEditor->SelectActor(Actor, true, false)
1596       Иначе
1596         Если (FFolderTreeItem* FolderItem = ChildPtr->CastTo<FFolderTreeItem>())
1598           Вызывает SceneOutliner->SetItemSelection(FolderItem->AsShared(), true)
1601       Если (!bSelectImmediateChildrenOnly)
1603         Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Grandchild : ChildPtr->GetChildren())
1605           Вызывает RecursiveActorSelect(SceneOutliner, Grandchild.Pin(), bSelectImmediateChildrenOnly)
```

<a id="sym-1084894"></a>

## ActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1613 · function

```
void ActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList(const TArray<FSceneOutlinerTreeItemPtr> & Items,TArray<FGuid> & List,bool bSearchForHiddenUnloadedActors)
```

AST · строки 1613–1666

```
1616 Объявляет — TMap<UWorld*, TSet<FName>> UnloadedActorsFolderPaths;
1618 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : Items)
1620   Если (const FActorDescTreeItem* const ActorDescTreeItem = Item->CastTo<FActorDescTreeItem>())
1622     Вызывает List.Add(ActorDescTreeItem->GetGuid())
1624   Иначе
1624     Если (const FActorTreeItem* const ActorTreeItem = Item->CastTo<FActorTreeItem>())
1626       Если (ActorTreeItem->Actor.IsValid())
1628         Вызывает List.Add(ActorTreeItem->Actor->GetActorGuid())
1631     Иначе
1631       Если (const FActorFolderTreeItem* const ActorFolderTreeItem = Item->CastTo<FActorFolderTreeItem>(); ActorFolderTreeItem && bSearchForHiddenUnloadedActors)
1633         Если (UWorld* FolderWorld = ActorFolderTreeItem->World.Get())
1635           Вызывает UnloadedActorsFolderPaths.FindOrAdd(FolderWorld).Add(ActorFolderTreeItem->GetPath())
1639   Объявляет — TArray<FSceneOutlinerTreeItemPtr> ChildrenItems;
1640   Перебор — for (const auto& Child : Item->GetChildren())
1642     Если (Child.IsValid())
1644       Вызывает ChildrenItems.Add(Child.Pin())
1648   Если (ChildrenItems.Num())
1650     Вызывает RecursiveAddItemsToActorGuidList(ChildrenItems, List, bSearchForHiddenUnloadedActors)
1655 Перебор — for (const TTuple<UWorld*, TSet<FName>>& Pair : UnloadedActorsFolderPaths)
1657   Вызывает FActorFolders::ForEachActorDescInstanceInFolders(*Pair.Key, Pair.Value, [&List](const FWorldPartitionActorDescInstance* ActorDescInstance) { if (!ActorDescInstance->IsLoaded()) { List.Add(ActorDescInstance->GetGuid()); } return true; })
```

<a id="sym-1084895"></a>

## ActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList::__anonee4ec4ee1c02

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1658 · function

```
ActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList::__anonee4ec4ee1c02(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 1658–1664

```
1657 Захват лямбды — [&List]
1659 Если (!ActorDescInstance->IsLoaded())
1661   Вызывает List.Add(ActorDescInstance->GetGuid())
1663 Возвращает true
```

<a id="sym-1084896"></a>

## ActorBrowsingModeUtils::CanChangePinnedStates

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1668 · function

```
bool ActorBrowsingModeUtils::CanChangePinnedStates(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

AST · строки 1668–1683

```
1670 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : InItems)
1672   Если (Item->ShouldShowPinnedState())
1674     Возвращает true
1676   Иначе
1676     Если (const FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>(); FolderItem && FolderItem->CanChangeChildrenPinnedState())
1678       Возвращает true
1682 Возвращает false
```

<a id="sym-1084897"></a>

## FActorBrowsingMode::SelectFoldersDescendants

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1686 · function

```
void FActorBrowsingMode::SelectFoldersDescendants(const TArray<FFolderTreeItem * > & FolderItems,bool bSelectImmediateChildrenOnly)
```

AST · строки 1686–1709

```
1689 Перебор — for (FFolderTreeItem* Folder : FolderItems)
1691   Объявляет — FSceneOutlinerTreeItemPtr FolderPtr = Folder->AsShared();
1692   Вызывает SceneOutliner->SetItemExpansion(FolderPtr, true)
1693   Если (!bSelectImmediateChildrenOnly)
1695     Вызывает ActorBrowsingModeUtils::RecursiveFolderExpandChildren(SceneOutliner, FolderPtr)
1700 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
1702 Перебор — for (FFolderTreeItem* Folder : FolderItems)
1704   Вызывает ActorBrowsingModeUtils::RecursiveActorSelect(SceneOutliner, Folder->AsShared(), bSelectImmediateChildrenOnly)
1707 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation(/*bNotify*/false)
1708 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1084898"></a>

## FActorBrowsingMode::CanPinItems

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1711 · function

```
bool FActorBrowsingMode::CanPinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

Возвращает результат ActorBrowsingModeUtils::CanChangePinnedStates с аргументами InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1711–1714

```
1713 Возвращает ActorBrowsingModeUtils::CanChangePinnedStates(InItems)
```

<a id="sym-1084899"></a>

## FActorBrowsingMode::PinItems

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1716 · function

```
void FActorBrowsingMode::PinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

AST · строки 1716–1756

```
1718 Объявляет — UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition();
1719 Если (!WorldPartition)
1721   Завершает вызов без значения
1724 Объявляет — TArray<FGuid> ActorsToPin;
1726 Объявляет — const bool bSearchForHiddenUnloadedActors = bHideUnloadedActors;
1727 Вызывает ActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList(InItems, ActorsToPin, bSearchForHiddenUnloadedActors)
1729 Если (ActorsToPin.Num())
1731   Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
1732   Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/false, /*bDeselectBSPSurfs=*/true)
1734   Вызывает WorldPartition->PinActors(ActorsToPin)
1736   Объявляет — AActor* LastPinnedActor = nullptr;
1737   Перебор — for (const FGuid& ActorGuid : ActorsToPin)
1739     Если (FWorldPartitionHandle ActorHandle(WorldPartition, ActorGuid); ActorHandle.IsValid())
1741       Если (AActor* PinnedActor = ActorHandle->GetActor())
1743         Вызывает GEditor->SelectActor(PinnedActor, /*bInSelected=*/true, /*bNotify=*/false)
1744         Записывает в LastPinnedActor значение PinnedActor
1749   Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation(/*bNotify=*/true)
1751   Если (LastPinnedActor)
1753     Вызывает SceneOutliner->OnItemAdded(LastPinnedActor, SceneOutliner::ENewItemAction::ScrollIntoView)
```

<a id="sym-1084900"></a>

## FActorBrowsingMode::CanUnpinItems

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1758 · function

```
bool FActorBrowsingMode::CanUnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

Возвращает результат ActorBrowsingModeUtils::CanChangePinnedStates с аргументами InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1758–1761

```
1760 Возвращает ActorBrowsingModeUtils::CanChangePinnedStates(InItems)
```

<a id="sym-1084901"></a>

## FActorBrowsingMode::UnpinItems

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1763 · function

```
void FActorBrowsingMode::UnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

AST · строки 1763–1780

```
1765 Объявляет — UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition();
1766 Если (!WorldPartition)
1768   Завершает вызов без значения
1771 Объявляет — TArray<FGuid> ActorsToUnpin;
1773 Объявляет — const bool bSearchForHiddenUnloadedActors = false;
1774 Вызывает ActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList(InItems, ActorsToUnpin, bSearchForHiddenUnloadedActors)
1776 Если (ActorsToUnpin.Num())
1778   Вызывает WorldPartition->UnpinActors(ActorsToUnpin)
```

<a id="sym-1084902"></a>

## FActorBrowsingMode::SynchronizeSelection

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1782 · function

```
void FActorBrowsingMode::SynchronizeSelection()
```

AST · строки 1782–1786

```
1784 Вызывает FActorModeInteractive::SynchronizeSelection()
1785 Вызывает SynchronizeSelectedActorDescs()
```

<a id="sym-1084903"></a>

## FActorBrowsingMode::CreateFolderPickerMode

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1788 · function

```
FCreateSceneOutlinerMode FActorBrowsingMode::CreateFolderPickerMode(const FFolder::FRootObject & InRootObject) const
```

AST · строки 1788–1820

```
1790 Объявляет — auto MoveSelectionTo = [this, InRootObject](const FSceneOutlinerTreeItemRef& NewParent) { if (FWorldTreeItem* WorldItem = NewParent->CastTo<FWorldTreeItem>()) { SceneOutliner->MoveSelectionTo(GetWorldDefaultRootFolder()); } else if (FFolderTreeItem* FolderItem = NewParent->CastTo<FFolderTreeItem>()) { SceneOutliner->MoveSelectionTo(FolderItem->GetFolder()); } else if (FActorTreeItem* ActorItem = NewParent->CastTo<FActorTreeItem>()) { if (FFolder::IsRootObjectValid(InRootObject)) { SceneOutliner->MoveSelectionTo(FFolder(InRootObject)); } } else if (FLevelTreeItem* LevelItem = NewParent->CastTo<FLevelTreeItem>()) { if (FFolder::IsRootObjectValid(InRootObject)) { SceneOutliner->MoveSelectionTo(FFolder(InRootObject)); } } };
1816 Возвращает FCreateSceneOutlinerMode::CreateLambda([this, MoveSelectionTo, InRootObject](SSceneOutliner* Outliner) { return new FActorFolderPickingMode(Outliner, FOnSceneOutlinerItemPicked::CreateLambda(MoveSelectionTo), nullptr, InRootObject); })
```

<a id="sym-1084904"></a>

## FActorBrowsingMode::CreateFolderPickerMode::__anonee4ec4ee1d02

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1791 · function

```
FActorBrowsingMode::CreateFolderPickerMode::__anonee4ec4ee1d02(const FSceneOutlinerTreeItemRef& NewParent)
```

Лямбда AST · строки 1791–1814

```
1790 Захват лямбды — [this, InRootObject]
1792 Если (FWorldTreeItem* WorldItem = NewParent->CastTo<FWorldTreeItem>())
1794   Вызывает SceneOutliner->MoveSelectionTo(GetWorldDefaultRootFolder())
1796 Иначе
1796   Если (FFolderTreeItem* FolderItem = NewParent->CastTo<FFolderTreeItem>())
1798     Вызывает SceneOutliner->MoveSelectionTo(FolderItem->GetFolder())
1800   Иначе
1800     Если (FActorTreeItem* ActorItem = NewParent->CastTo<FActorTreeItem>())
1802       Если (FFolder::IsRootObjectValid(InRootObject))
1804         Вызывает SceneOutliner->MoveSelectionTo(FFolder(InRootObject))
1807     Иначе
1807       Если (FLevelTreeItem* LevelItem = NewParent->CastTo<FLevelTreeItem>())
1809         Если (FFolder::IsRootObjectValid(InRootObject))
1811           Вызывает SceneOutliner->MoveSelectionTo(FFolder(InRootObject))
```

<a id="sym-1084905"></a>

## FActorBrowsingMode::CreateFolderPickerMode::__anonee4ec4ee1e02

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1817 · function

```
FActorBrowsingMode::CreateFolderPickerMode::__anonee4ec4ee1e02(SSceneOutliner* Outliner)
```

Лямбда AST · строки 1817–1819

```
1816 Захват лямбды — [this, MoveSelectionTo, InRootObject]
1818 Возвращает new FActorFolderPickingMode(Outliner, FOnSceneOutlinerItemPicked::CreateLambda(MoveSelectionTo), nullptr, InRootObject)
```

<a id="sym-1084906"></a>

## FActorBrowsingMode::OnDuplicateSelected

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1822 · function

```
void FActorBrowsingMode::OnDuplicateSelected()
```

AST · строки 1822–1825

```
1824 Вызывает GUnrealEd->Exec(RepresentingWorld.Get(), TEXT("DUPLICATE"))
```

<a id="sym-1084907"></a>

## FActorBrowsingMode::OnEditCutActorsBegin

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1827 · function

```
void FActorBrowsingMode::OnEditCutActorsBegin()
```

AST · строки 1827–1840

```
1830 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders.TypedElements"));
1832 Если (CVar && CVar->GetBool())
1834   Завершает вызов без значения
1838 Вызывает SceneOutliner->CopyFoldersBegin()
1839 Вызывает SceneOutliner->DeleteFoldersBegin()
```

<a id="sym-1084908"></a>

## FActorBrowsingMode::OnEditCutActorsEnd

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1842 · function

```
void FActorBrowsingMode::OnEditCutActorsEnd()
```

AST · строки 1842–1854

```
1845 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders.TypedElements"));
1847 Если (CVar && CVar->GetBool())
1849   Завершает вызов без значения
1852 Вызывает SceneOutliner->CopyFoldersEnd()
1853 Вызывает SceneOutliner->DeleteFoldersEnd()
```

<a id="sym-1084909"></a>

## FActorBrowsingMode::OnEditCopyActorsBegin

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1856 · function

```
void FActorBrowsingMode::OnEditCopyActorsBegin()
```

AST · строки 1856–1868

```
1859 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders.TypedElements"));
1861 Если (CVar && CVar->GetBool())
1863   Завершает вызов без значения
1867 Вызывает SceneOutliner->CopyFoldersBegin()
```

<a id="sym-1084910"></a>

## FActorBrowsingMode::OnEditCopyActorsEnd

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1870 · function

```
void FActorBrowsingMode::OnEditCopyActorsEnd()
```

AST · строки 1870–1882

```
1873 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders.TypedElements"));
1875 Если (CVar && CVar->GetBool())
1877   Завершает вызов без значения
1881 Вызывает SceneOutliner->CopyFoldersEnd()
```

<a id="sym-1084911"></a>

## FActorBrowsingMode::OnEditPasteActorsBegin

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1884 · function

```
void FActorBrowsingMode::OnEditPasteActorsBegin()
```

AST · строки 1884–1897

```
1887 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders.TypedElements"));
1889 Если (CVar && CVar->GetBool())
1891   Завершает вызов без значения
1895 Объявляет — const TArray<FName> FolderPaths = SceneOutliner->GetClipboardPasteFolders();
1896 Вызывает SceneOutliner->PasteFoldersBegin(FolderPaths)
```

<a id="sym-1084912"></a>

## FActorBrowsingMode::OnEditPasteActorsEnd

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1899 · function

```
void FActorBrowsingMode::OnEditPasteActorsEnd()
```

AST · строки 1899–1911

```
1902 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders.TypedElements"));
1904 Если (CVar && CVar->GetBool())
1906   Завершает вызов без значения
1910 Вызывает SceneOutliner->PasteFoldersEnd()
```

<a id="sym-1084913"></a>

## FActorBrowsingMode::OnDuplicateActorsBegin

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1913 · function

```
void FActorBrowsingMode::OnDuplicateActorsBegin()
```

AST · строки 1913–1928

```
1916 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders.TypedElements"));
1918 Если (CVar && CVar->GetBool())
1920   Завершает вызов без значения
1924 Объявляет — FFolder::FRootObject CommonRootObject;
1925 Объявляет — TArray<FName> SelectedFolderPaths;
1926 Вызывает FFolder::GetFolderPathsAndCommonRootObject(SceneOutliner->GetSelection().GetData<FFolder>(SceneOutliner::FFolderPathSelector()), SelectedFolderPaths, CommonRootObject)
1927 Вызывает SceneOutliner->PasteFoldersBegin(SelectedFolderPaths)
```

<a id="sym-1084914"></a>

## FActorBrowsingMode::OnDuplicateActorsEnd

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1930 · function

```
void FActorBrowsingMode::OnDuplicateActorsEnd()
```

AST · строки 1930–1942

```
1933 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders.TypedElements"));
1935 Если (CVar && CVar->GetBool())
1937   Завершает вызов без значения
1941 Вызывает SceneOutliner->PasteFoldersEnd()
```

<a id="sym-1084915"></a>

## FActorBrowsingMode::OnDeleteActorsBegin

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1944 · function

```
void FActorBrowsingMode::OnDeleteActorsBegin()
```

AST · строки 1944–1955

```
1947 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders.TypedElements"));
1949 Если (CVar && CVar->GetBool())
1951   Завершает вызов без значения
1954 Вызывает SceneOutliner->DeleteFoldersBegin()
```

<a id="sym-1084916"></a>

## FActorBrowsingMode::OnDeleteActorsEnd

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1957 · function

```
void FActorBrowsingMode::OnDeleteActorsEnd()
```

AST · строки 1957–1968

```
1960 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.Feature.Folders.TypedElements"));
1962 Если (CVar && CVar->GetBool())
1964   Завершает вызов без значения
1967 Вызывает SceneOutliner->DeleteFoldersEnd()
```

<a id="sym-1084917"></a>

## FActorBrowsingMode::GetMutableConfig

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1970 · function

```
struct:FActorBrowsingModeConfig * FActorBrowsingMode::GetMutableConfig()
```

AST · строки 1970–1980

```
1972 Объявляет — FName OutlinerIdentifier = SceneOutliner->GetOutlinerIdentifier();
1974 Если (OutlinerIdentifier.IsNone())
1976   Возвращает nullptr
1979 Возвращает &UActorBrowserConfig::Get()->ActorBrowsers.FindOrAdd(OutlinerIdentifier)
```

<a id="sym-1084918"></a>

## FActorBrowsingMode::GetConstConfig

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1983 · function

```
const FActorBrowsingModeConfig * FActorBrowsingMode::GetConstConfig() const
```

AST · строки 1983–1993

```
1985 Объявляет — FName OutlinerIdentifier = SceneOutliner->GetOutlinerIdentifier();
1987 Если (OutlinerIdentifier.IsNone())
1989   Возвращает nullptr
1992 Возвращает UActorBrowserConfig::Get()->ActorBrowsers.Find(OutlinerIdentifier)
```

<a id="sym-1084919"></a>

## FActorBrowsingMode::SaveConfig

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 1995 · function

```
void FActorBrowsingMode::SaveConfig()
```

AST · строки 1995–1998

```
1997 Вызывает UActorBrowserConfig::Get()->SaveEditorConfig()
```

<a id="sym-1084920"></a>

## FActorBrowsingMode::CompareItemWithClassName

Source/Editor/SceneOutliner/Private/ActorBrowsingMode.cpp, строка 2000 · function

```
bool FActorBrowsingMode::CompareItemWithClassName(SceneOutliner::FilterBarType InItem,const TSet<FTopLevelAssetPath> & AssetClassPaths) const
```

AST · строки 2000–2033

```
2003 Если (const FActorTreeItem* ActorItem = InItem.CastTo<FActorTreeItem>())
2005   Объявляет — AActor* Actor = ActorItem->Actor.Get();
2007   Если (!Actor)
2009     Возвращает false
2012   Объявляет — FTopLevelAssetPath AssetClassPath = Actor->GetClass()->GetClassPathName();
2015   Если (UBlueprint* ClassBP = UBlueprint::GetBlueprintFromClass(Actor->GetClass()))
2017     Возвращает AssetClassPaths.Contains(ClassBP->GetClass()->GetClassPathName()) || AssetClassPaths.Contains(AssetClassPath)
2020   Возвращает AssetClassPaths.Contains(AssetClassPath)
2022 Иначе
2022   Если (const FActorDescTreeItem* ActorDescItem = InItem.CastTo<FActorDescTreeItem>())
2024     Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
2027       Объявляет — FTopLevelAssetPath ClassPath = ActorDescInstance->GetNativeClass();
2028       Возвращает AssetClassPaths.Contains(ClassPath)
2032 Возвращает FActorModeInteractive::CompareItemWithClassName(InItem, AssetClassPaths)
```

<a id="sym-1084921"></a>

## FActorBrowsingModeCommands::RegisterCommands

Source/Editor/SceneOutliner/Private/ActorBrowsingModeCommands.cpp, строка 12 · function

```
void FActorBrowsingModeCommands::RegisterCommands()
```

AST · строки 12–15

```
14 Вызывает UI_COMMAND(Refresh, "Refresh", "Refresh Outliner", EUserInterfaceActionType::Button, FInputChord(EKeys::F5))
```

<a id="sym-1084922"></a>

## FActorBrowsingModeCommands::FActorBrowsingModeCommands

Source/Editor/SceneOutliner/Private/ActorBrowsingModeCommands.h, строка 20 · function

```
FActorBrowsingModeCommands::FActorBrowsingModeCommands()
```

AST · строки 20–23

```
21 Инициализирует — : TCommands<FActorBrowsingModeCommands>( TEXT("ActorBrowsingModeCommands"), NSLOCTEXT("ActorBrowsingModeCommands", "ActorBrowsingModeCommands", "Actor Browsing Mode Commands"), NAME_None, FAppStyle::GetAppStyleSetName() )
22 Пустое тело функции.
```

<a id="sym-1084923"></a>

## FActorBrowsingModeCommands::~FActorBrowsingModeCommands

Source/Editor/SceneOutliner/Private/ActorBrowsingModeCommands.h, строка 25 · prototype

```
FActorBrowsingModeCommands::~FActorBrowsingModeCommands()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1084924"></a>

## FActorBrowsingModeCommands::RegisterCommands

Source/Editor/SceneOutliner/Private/ActorBrowsingModeCommands.h, строка 31 · prototype

```
void FActorBrowsingModeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084921)

<a id="sym-1084925"></a>

## UActorBrowserConfig::Initialize

Source/Editor/SceneOutliner/Private/ActorBrowsingModeSettings.cpp, строка 9 · function

```
void UActorBrowserConfig::Initialize()
```

AST · строки 9–16

```
11 Если (!Instance)
13   Записывает в Instance значение NewObject<UActorBrowserConfig>()
14   Вызывает Instance->AddToRoot()
```

<a id="sym-1084926"></a>

## UActorBrowserConfig::Initialize

Source/Editor/SceneOutliner/Private/ActorBrowsingModeSettings.h, строка 92 · prototype

```
void UActorBrowserConfig::Initialize()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084925)

<a id="sym-1084927"></a>

## UActorBrowserConfig::Get

Source/Editor/SceneOutliner/Private/ActorBrowsingModeSettings.h, строка 93 · function

```
UActorBrowserConfig * UActorBrowserConfig::Get()
```

AST · строки 93–93

```
93 Возвращает Instance
```

<a id="sym-1084928"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 37 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1084929"></a>

## SActorDescTreeLabel::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 42 · function

```
SActorDescTreeLabel::SLATE_BEGIN_ARGS(SActorDescTreeLabel)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1084930"></a>

## SActorDescTreeLabel::SLATE_END_ARGS

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 43 · function

```
SActorDescTreeLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 43–119

```
47 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
49 Записывает в TreeItemPtr значение StaticCastSharedRef<FActorDescTreeItem>(ActorDescItem.AsShared())
51 Записывает в HighlightText значение SceneOutliner.GetFilterHighlightText()
53 Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineTextBlock;
55 Объявляет — auto MainContent = SNew(SHorizontalBox) // Main actor desc label + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Text(this, &SActorDescTreeLabel::GetDisplayText) .ToolTipText(this, &SActorDescTreeLabel::GetTooltipText) .HighlightText(HighlightText) .ColorAndOpacity(this, &SActorDescTreeLabel::GetForegroundColorInternal) .OnTextCommitted(this, &SActorDescTreeLabel::OnLabelCommitted) .OnVerifyTextChanged(this, &SActorDescTreeLabel::OnVerifyItemLabelChanged) .IsSelected(FIsSelected::CreateSP(&InRow, &STableRow<FSceneOutlinerTreeItemPtr>::IsSelectedExclusively)) .IsReadOnly_Lambda([Item = ActorDescItem.AsShared(), this]() { return !CanExecuteRenameRequest(Item.Get()); }) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.f, 3.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SActorDescTreeLabel::GetTypeText) .Visibility(this, &SActorDescTreeLabel::GetTypeTextVisibility) .HighlightText(HighlightText) ];
85 Если (WeakSceneOutliner.Pin()->GetMode()->IsInteractive())
87   Вызывает ActorDescItem.RenameRequestEvent.BindSP(InlineTextBlock.Get(), &SInlineEditableTextBlock::EnterEditingMode)
90 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FSceneOutlinerDefaultTreeItemMetrics::IconPadding()) [ SNew(SBox) .WidthOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) .HeightOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) [ SNew(SImage) .Image(this, &SActorDescTreeLabel::GetIcon) .ToolTipText(this, &SActorDescTreeLabel::GetIconTooltip) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) [ MainContent ] ]
118 Вызывает SetForegroundColor(TAttribute<FSlateColor>::CreateRaw(this, &SActorDescTreeLabel::GetForegroundColorInternal))
```

<a id="sym-1084931"></a>

## SActorDescTreeLabel::SLATE_END_ARGS::__anonfde0839c0102

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 69 · function

```
SActorDescTreeLabel::SLATE_END_ARGS::__anonfde0839c0102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [Item = ActorDescItem.AsShared(), this]
70 Возвращает !CanExecuteRenameRequest(Item.Get())
```

<a id="sym-1084932"></a>

## SActorDescTreeLabel::GetDisplayText

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 125 · function

```
FText SActorDescTreeLabel::GetDisplayText() const
```

AST · строки 125–139

```
127 Если (TSharedPtr<FActorDescTreeItem> TreeItem = TreeItemPtr.Pin())
129   Если (FWorldPartitionActorDescInstance* ActorDescInstance = *TreeItem->ActorDescHandle)
131     Объявляет — FFormatNamedArguments Args;
132     Вызывает Args.Add(TEXT("ActorLabel"), FText::FromString(TreeItem->GetDisplayString()))
133     Вызывает Args.Add(TEXT("UnloadState"), ActorDescInstance->GetUnloadedReason())
135     Возвращает FText::Format(LOCTEXT("UnloadedActorDisplay", "{ActorLabel} ({UnloadState})"), Args)
138 Возвращает FText()
```

<a id="sym-1084933"></a>

## SActorDescTreeLabel::GetTooltipText

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 141 · function

```
FText SActorDescTreeLabel::GetTooltipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает FText()
```

<a id="sym-1084934"></a>

## SActorDescTreeLabel::GetTypeText

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 146 · function

```
FText SActorDescTreeLabel::GetTypeText() const
```

AST · строки 146–157

```
148 Если (TSharedPtr<FActorDescTreeItem> TreeItem = TreeItemPtr.Pin())
150   Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *TreeItem->ActorDescHandle)
152     Возвращает FText::FromName(ActorDescInstance->GetDisplayClassName())
156 Возвращает FText()
```

<a id="sym-1084935"></a>

## SActorDescTreeLabel::GetTypeTextVisibility

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 159 · function

```
EVisibility SActorDescTreeLabel::GetTypeTextVisibility() const
```

AST · строки 159–162

```
161 Возвращает HighlightText.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1084936"></a>

## SActorDescTreeLabel::GetIcon

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 164 · function

```
const FSlateBrush * SActorDescTreeLabel::GetIcon() const
```

AST · строки 164–189

```
166 Объявляет — TSharedPtr<FActorDescTreeItem> TreeItem = TreeItemPtr.Pin();
168 Если (TreeItem.IsValid() && WeakSceneOutliner.IsValid())
170   Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *TreeItem->ActorDescHandle)
172     Объявляет — const FName IconName = ActorDescInstance->GetDisplayClassName();
174     Объявляет — const FSlateBrush* CachedBrush = WeakSceneOutliner.Pin()->GetCachedIconForClass(IconName);
175     Если (CachedBrush != nullptr)
177       Возвращает CachedBrush
179     Иначе
179       Если (IconName != NAME_None)
181         Объявляет — const FSlateBrush* FoundSlateBrush = FSlateIconFinder::FindIconForClass(ActorDescInstance->GetActorNativeClass()).GetIcon();
182         Вызывает WeakSceneOutliner.Pin()->CacheIconForClass(IconName, FoundSlateBrush)
183         Возвращает FoundSlateBrush
188 Возвращает nullptr
```

<a id="sym-1084937"></a>

## SActorDescTreeLabel::GetIconOverlay

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 191 · function

```
const FSlateBrush * SActorDescTreeLabel::GetIconOverlay() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 191–194

```
193 Возвращает nullptr
```

<a id="sym-1084938"></a>

## SActorDescTreeLabel::GetIconTooltip

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 196 · function

```
FText SActorDescTreeLabel::GetIconTooltip() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает FText()
```

<a id="sym-1084939"></a>

## SActorDescTreeLabel::GetForegroundColorInternal

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 205 · function

```
FSlateColor SActorDescTreeLabel::GetForegroundColorInternal() const
```

AST · строки 205–225

```
207 Если (const auto TreeItem = TreeItemPtr.Pin())
209   Если (auto BaseColor = FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItem))
211     Возвращает BaseColor.GetValue()
214   Если (WeakSceneOutliner.IsValid())
217     Если (WeakSceneOutliner.Pin()->GetTree().IsItemSelected(TreeItem))
219       Возвращает FSlateColor::UseSubduedForeground()
224 Возвращает FSceneOutlinerCommonLabelData::DarkColor
```

<a id="sym-1084940"></a>

## SActorDescTreeLabel::OnVerifyItemLabelChanged

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 227 · function

```
bool SActorDescTreeLabel::OnVerifyItemLabelChanged(const FText &,FText &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 227–231

```
230 Возвращает false
```

<a id="sym-1084941"></a>

## SActorDescTreeLabel::OnLabelCommitted

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 233 · function

```
void SActorDescTreeLabel::OnLabelCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

AST · строки 233–236

```
234 Пустое тело функции.
```

<a id="sym-1084942"></a>

## FActorDescTreeItem::FActorDescTreeItem

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 239 · function

```
FActorDescTreeItem::FActorDescTreeItem(const FGuid & InActorGuid,UActorDescContainerInstance * InContainerInstance)
```

AST · строки 239–255

```
240 Инициализирует — : IActorBaseTreeItem(Type) , ActorDescHandle(InContainerInstance, InActorGuid) , ID(ComputeTreeItemID(InActorGuid, InContainerInstance)) , ActorGuid(InActorGuid)
245 Если (const FWorldPartitionActorDescInstance* const ActorDescInstance = *ActorDescHandle)
247   Записывает в DisplayString значение ActorDescInstance->GetActorLabelString()
249 Иначе
251   Записывает в DisplayString значение LOCTEXT("ActorLabelForMissingActor", "(Deleted Actor)").ToString()
254 Записывает в Flags.bIsExpanded значение false
```

<a id="sym-1084943"></a>

## FActorDescTreeItem::FActorDescTreeItem

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 257 · function

```
FActorDescTreeItem::FActorDescTreeItem(const FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 257–273

```
258 Инициализирует — : IActorBaseTreeItem(Type) , ActorDescHandle(InActorDescInstance->GetContainerInstance(), InActorDescInstance->GetGuid()) , ID(ComputeTreeItemID(InActorDescInstance->GetGuid(), InActorDescInstance->GetContainerInstance())) , ActorGuid(InActorDescInstance->GetGuid())
263 Если (const FWorldPartitionActorDescInstance* const ActorDescInstance = *ActorDescHandle)
265   Записывает в DisplayString значение ActorDescInstance->GetActorLabelString()
267 Иначе
269   Записывает в DisplayString значение LOCTEXT("ActorLabelForMissingActor", "(Deleted Actor)").ToString()
272 Записывает в Flags.bIsExpanded значение false
```

<a id="sym-1084944"></a>

## FActorDescTreeItem::ComputeTreeItemID

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 275 · function

```
FSceneOutlinerTreeItemID FActorDescTreeItem::ComputeTreeItemID(FGuid InActorGuid,UActorDescContainerInstance * InContainerInstance)
```

AST · строки 275–278

```
277 Возвращает FSceneOutlinerTreeItemID(FGuid::Combine(InActorGuid, InContainerInstance->GetContainerActorGuid()))
```

<a id="sym-1084945"></a>

## FActorDescTreeItem::ShouldDisplayInOutliner

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 280 · function

```
bool FActorDescTreeItem::ShouldDisplayInOutliner(const FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 280–283

```
282 Возвращает InActorDescInstance && InActorDescInstance->IsListedInSceneOutliner() && (InActorDescInstance->GetActorIsRuntimeOnly() || InActorDescInstance->IsEditorRelevant())
```

<a id="sym-1084946"></a>

## FActorDescTreeItem::GetID

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 285 · function

```
FSceneOutlinerTreeItemID FActorDescTreeItem::GetID() const
```

AST · строки 285–288

```
287 Возвращает ID
```

<a id="sym-1084947"></a>

## FActorDescTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 290 · function

```
FString FActorDescTreeItem::GetDisplayString() const
```

AST · строки 290–293

```
292 Возвращает DisplayString
```

<a id="sym-1084948"></a>

## FActorDescTreeItem::CanInteract

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 295 · function

```
bool FActorDescTreeItem::CanInteract() const
```

Возвращает результат ActorDescHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает ActorDescHandle.IsValid()
```

<a id="sym-1084949"></a>

## FActorDescTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 300 · function

```
TSharedRef<SWidget> FActorDescTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SActorDescTreeLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает SNew(SActorDescTreeLabel, *this, Outliner, InRow)
```

<a id="sym-1084950"></a>

## FActorDescTreeItem::FocusActorBounds

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 305 · function

```
void FActorDescTreeItem::FocusActorBounds() const
```

AST · строки 305–316

```
307 Если (FWorldPartitionActorDescInstance const* ActorDescInstance = *ActorDescHandle)
309   Объявляет — const bool bActiveViewportOnly = true;
310   Объявляет — const FBox EditorBounds = ActorDescInstance->GetEditorBounds();
311   Если (EditorBounds.IsValid)
313     Вызывает GEditor->MoveViewportCamerasToBox(EditorBounds, bActiveViewportOnly, 0.5f)
```

<a id="sym-1084951"></a>

## FActorDescTreeItem::CopyActorFilePathtoClipboard

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 318 · function

```
void FActorDescTreeItem::CopyActorFilePathtoClipboard() const
```

AST · строки 318–330

```
320 Если (FWorldPartitionActorDescInstance const* ActorDescInstance = *ActorDescHandle)
322   Объявляет — FString PackageFilename;
323   Если (FPackageName::TryConvertLongPackageNameToFilename(ActorDescInstance->GetActorPackage().ToString(), PackageFilename, FPackageName::GetAssetPackageExtension()))
325     Объявляет — FString Result = FPaths::ConvertRelativePathToFull(PackageFilename);
326     Вызывает FPaths::MakePlatformFilename(Result)
327     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Result)
```

<a id="sym-1084952"></a>

## FActorDescTreeItem::GenerateContextMenu

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 332 · function

```
void FActorDescTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner &)
```

AST · строки 332–337

```
334 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
335 Вызывает Section.AddMenuEntry("FocusActorBounds", LOCTEXT("FocusActorBounds", "Focus Actor Bounds"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FActorDescTreeItem::FocusActorBounds)))
336 Вызывает Section.AddMenuEntry("CopyActorFilePath", LOCTEXT("CopyActorFilePath", "Copy Actor File Path"), LOCTEXT("CopyActorFilePathTooltip", "Copy the file path where this actor is saved"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateSP(this, &FActorDescTreeItem::CopyActorFilePathtoClipboard)))
```

<a id="sym-1084953"></a>

## FActorDescTreeItem::GetVisibility

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 339 · function

```
bool FActorDescTreeItem::GetVisibility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 339–342

```
341 Возвращает false
```

<a id="sym-1084954"></a>

## FActorDescTreeItem::ShouldShowPinnedState

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 344 · function

```
bool FActorDescTreeItem::ShouldShowPinnedState() const
```

Возвращает результат FLoaderAdapterPinnedActors::SupportsPinning с аргументами *ActorDescHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает FLoaderAdapterPinnedActors::SupportsPinning(*ActorDescHandle)
```

<a id="sym-1084955"></a>

## FActorDescTreeItem::GetPinnedState

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 349 · function

```
bool FActorDescTreeItem::GetPinnedState() const
```

AST · строки 349–357

```
351 Если (ActorDescHandle.IsValid() && ActorDescHandle->GetContainerInstance())
353   Объявляет — UWorldPartition* WorldPartition = ActorDescHandle->GetContainerInstance()->GetOuterWorldPartition();
354   Возвращает WorldPartition ? WorldPartition->IsActorPinned(GetGuid()) : false
356 Возвращает false
```

<a id="sym-1084956"></a>

## FActorDescTreeItem::GetPackageName

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 359 · function

```
FString FActorDescTreeItem::GetPackageName() const
```

AST · строки 359–367

```
361 Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescHandle)
363   Возвращает ActorDescInstance->GetActorPackage().ToString()
366 Возвращает IActorBaseTreeItem::GetPackageName()
```

<a id="sym-1084957"></a>

## FActorDescTreeItem::GetExternalDataLayerAsset

Source/Editor/SceneOutliner/Private/ActorDescTreeItem.cpp, строка 369 · function

```
UExternalDataLayerAsset * FActorDescTreeItem::GetExternalDataLayerAsset() const
```

AST · строки 369–381

```
371 Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescHandle)
373   Объявляет — const FSoftObjectPath& ExternalDataLayerAsset = ActorDescInstance->GetExternalDataLayerAsset();
374   Если (CachedExternalDataLayerAsset.ToSoftObjectPath() != ExternalDataLayerAsset)
376     Записывает в CachedExternalDataLayerAsset значение ExternalDataLayerAsset
378   Возвращает CachedExternalDataLayerAsset.Get()
380 Возвращает nullptr
```

<a id="sym-1084958"></a>

## FActorFolderHierarchy::FActorFolderHierarchy

Source/Editor/SceneOutliner/Private/ActorFolderHierarchy.cpp, строка 15 · function

```
FActorFolderHierarchy::FActorFolderHierarchy(ISceneOutlinerMode * InMode,const TWeakObjectPtr<UWorld> & World,const FFolder::FRootObject & InRootObject)
```

AST · строки 15–22

```
16 Инициализирует — : ISceneOutlinerHierarchy(InMode) , RepresentingWorld(World) , RootObject(InRootObject)
21 Вызывает check(Mode->ShouldShowFolders())
```

<a id="sym-1084959"></a>

## FActorFolderHierarchy::FindOrCreateParentItem

Source/Editor/SceneOutliner/Private/ActorFolderHierarchy.cpp, строка 24 · function

```
FSceneOutlinerTreeItemPtr FActorFolderHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate)
```

AST · строки 24–82

```
26 Если (Item.IsA<FWorldTreeItem>())
28   Возвращает nullptr
30 Иначе
30   Если (const FActorFolderTreeItem* ActorFolderItem = Item.CastTo<FActorFolderTreeItem>())
32     Объявляет — const FFolder ParentPath = ActorFolderItem->GetFolder().GetParent();
35     Если (ParentPath.IsNone())
37       Если (UObject* Object = ParentPath.GetRootObjectPtr())
39         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(Object))
41           Возвращает *ParentItem
43         Иначе
43           Если (bCreate)
45             Объявляет — FFolder Folder = ActorFolderItem->GetFolder();
46             Если (Folder.GetRootObject() == RootObject)
49               Если (ILevelInstanceInterface* RootLevelInstance = Cast<ILevelInstanceInterface>(Folder.GetRootObjectPtr()))
51                 Возвращает Mode->CreateItemFor<FActorTreeItem>(CastChecked<AActor>(RootLevelInstance), true)
56       Иначе
58         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ActorFolderItem->World.Get()))
60           Возвращает *ParentItem
62         Иначе
62           Если (bCreate)
65             Объявляет — UWorld* OwningWorld = ActorFolderItem->World.Get();
66             Вызывает check(OwningWorld)
67             Возвращает Mode->CreateItemFor<FWorldTreeItem>(OwningWorld, true)
71     Иначе
71       Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentPath))
73         Возвращает *ParentItem
75       Иначе
75         Если (bCreate)
77           Возвращает Mode->CreateItemFor<FActorFolderTreeItem>(FActorFolderTreeItem(ParentPath, ActorFolderItem->World), true)
81 Возвращает nullptr
```

<a id="sym-1084960"></a>

## FActorFolderHierarchy::CreateWorldChildren

Source/Editor/SceneOutliner/Private/ActorFolderHierarchy.cpp, строка 84 · function

```
void FActorFolderHierarchy::CreateWorldChildren(UWorld * World,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 84–116

```
86 Вызывает FActorFolders::Get().ForEachFolderWithRootObject(*World, RootObject, [this, World, &OutItems](const FFolder& Folder) { if (FSceneOutlinerTreeItemPtr FolderItem = Mode->CreateItemFor<FActorFolderTreeItem>(FActorFolderTreeItem(Folder, World))) { OutItems.Add(FolderItem); } return true; })
95 Если (FFolder::IsRootObjectValid(RootObject))
97   Объявляет — UObject* RootObjectPtr = FFolder::GetRootObjectPtr(RootObject);
98   Если (ILevelInstanceInterface* RootLevelInstance = Cast<ILevelInstanceInterface>(RootObjectPtr))
100     Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FActorTreeItem>(CastChecked<AActor>(RootLevelInstance), true))
102       Вызывает OutItems.Add(ActorItem)
105   Иначе
105     Если (ULevel* RootLevel = Cast<ULevel>(RootObjectPtr))
107       Если (FActorMode::IsActorLevelDisplayable(RootLevel))
109         Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FLevelTreeItem>(RootLevel, true))
111           Вызывает OutItems.Add(ActorItem)
```

<a id="sym-1084961"></a>

## FActorFolderHierarchy::CreateWorldChildren::__anona403c7590102

Source/Editor/SceneOutliner/Private/ActorFolderHierarchy.cpp, строка 87 · function

```
FActorFolderHierarchy::CreateWorldChildren::__anona403c7590102(const FFolder& Folder)
```

Лямбда AST · строки 87–93

```
86 Захват лямбды — [this, World, &OutItems]
88 Если (FSceneOutlinerTreeItemPtr FolderItem = Mode->CreateItemFor<FActorFolderTreeItem>(FActorFolderTreeItem(Folder, World)))
90   Вызывает OutItems.Add(FolderItem)
92 Возвращает true
```

<a id="sym-1084962"></a>

## FActorFolderHierarchy::CreateItems

Source/Editor/SceneOutliner/Private/ActorFolderHierarchy.cpp, строка 118 · function

```
void FActorFolderHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 118–131

```
120 Вызывает check(RepresentingWorld.IsValid())
122 Если (FFolder::IsRootObjectPersistentLevel(RootObject))
124   Если (FSceneOutlinerTreeItemPtr WorldItem = Mode->CreateItemFor<FWorldTreeItem>(RepresentingWorld.Get()))
126     Вызывает OutItems.Add(WorldItem)
130 Вызывает CreateWorldChildren(RepresentingWorld.Get(), OutItems)
```

<a id="sym-1084963"></a>

## FActorFolderHierarchy::CreateChildren

Source/Editor/SceneOutliner/Private/ActorFolderHierarchy.cpp, строка 133 · function

```
void FActorFolderHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

AST · строки 133–173

```
135 Объявляет — auto CreateChildrenFolders = [this](UWorld* InWorld, const FFolder& InParentFolder, const FFolder::FRootObject& InFolderRootObject, TArray<FSceneOutlinerTreeItemPtr>& OutChildren) { FActorFolders::Get().ForEachFolderWithRootObject(*InWorld, InFolderRootObject, [this, InWorld, &InParentFolder, &OutChildren](const FFolder& Folder) { if (Folder.IsChildOf(InParentFolder)) { if (FSceneOutlinerTreeItemPtr NewFolderItem = Mode->CreateItemFor<FActorFolderTreeItem>(FActorFolderTreeItem(Folder, InWorld))) { OutChildren.Add(NewFolderItem); } } return true; }); };
150 Объявляет — UWorld* World = RepresentingWorld.Get();
151 Если (const FWorldTreeItem* WorldItem = Item->CastTo<FWorldTreeItem>())
153   Вызывает check(WorldItem->World == RepresentingWorld)
154   Вызывает CreateWorldChildren(WorldItem->World.Get(), OutChildren)
156 Иначе
156   Если (FActorTreeItem* ParentActorItem = Item->CastTo<FActorTreeItem>())
158     Объявляет — AActor* ParentActor = ParentActorItem->Actor.Get();
159     Если (const ILevelInstanceInterface* LevelInstanceParent = Cast<ILevelInstanceInterface>(ParentActor))
161       Вызывает check(ParentActor->GetWorld() == World)
162       Объявляет — FFolder ParentFolder = ParentActor->GetFolder();
163       Вызывает CreateChildrenFolders(World, ParentFolder, ParentActor, OutChildren)
166   Иначе
166     Если (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>())
168       Вызывает check(FolderItem->World.Get() == World)
169       Объявляет — FFolder ParentFolder = FolderItem->GetFolder();
170       Вызывает check(!ParentFolder.IsNone())
171       Вызывает CreateChildrenFolders(World, ParentFolder, ParentFolder.GetRootObject(), OutChildren)
```

<a id="sym-1084964"></a>

## FActorFolderHierarchy::CreateChildren::__anona403c7590202

Source/Editor/SceneOutliner/Private/ActorFolderHierarchy.cpp, строка 136 · function

```
FActorFolderHierarchy::CreateChildren::__anona403c7590202(UWorld* InWorld, const FFolder& InParentFolder, const FFolder::FRootObject& InFolderRootObject, TArray<FSceneOutlinerTreeItemPtr>& OutChildren)
```

Лямбда AST · строки 136–148

```
135 Захват лямбды — [this]
137 Вызывает FActorFolders::Get().ForEachFolderWithRootObject(*InWorld, InFolderRootObject, [this, InWorld, &InParentFolder, &OutChildren](const FFolder& Folder) { if (Folder.IsChildOf(InParentFolder)) { if (FSceneOutlinerTreeItemPtr NewFolderItem = Mode->CreateItemFor<FActorFolderTreeItem>(FActorFolderTreeItem(Folder, InWorld))) { OutChildren.Add(NewFolderItem); } } return true; })
```

<a id="sym-1084965"></a>

## FActorFolderHierarchy::CreateChildren::__anona403c7590202::__anona403c7590302

Source/Editor/SceneOutliner/Private/ActorFolderHierarchy.cpp, строка 138 · function

```
FActorFolderHierarchy::CreateChildren::__anona403c7590202::__anona403c7590302(const FFolder& Folder)
```

Лямбда AST · строки 138–147

```
137 Захват лямбды — [this, InWorld, &InParentFolder, &OutChildren]
139 Если (Folder.IsChildOf(InParentFolder))
141   Если (FSceneOutlinerTreeItemPtr NewFolderItem = Mode->CreateItemFor<FActorFolderTreeItem>(FActorFolderTreeItem(Folder, InWorld)))
143     Вызывает OutChildren.Add(NewFolderItem)
146 Возвращает true
```

<a id="sym-1084966"></a>

## FActorFolderPickingMode::FActorFolderPickingMode

Source/Editor/SceneOutliner/Private/ActorFolderPickingMode.cpp, строка 9 · function

```
FActorFolderPickingMode::FActorFolderPickingMode(SSceneOutliner * InSceneOutliner,FOnSceneOutlinerItemPicked InOnItemPicked,TWeakObjectPtr<UWorld> InSpecifiedWorldToDisplay,const FFolder::FRootObject & InRootObject)
```

AST · строки 9–15

```
10 Инициализирует — : FActorMode(FActorModeParams(InSceneOutliner, InSpecifiedWorldToDisplay)) , OnItemPicked(InOnItemPicked) , RootObject(InRootObject)
14 Вызывает Rebuild()
```

<a id="sym-1084967"></a>

## FActorFolderPickingMode::CreateHierarchy

Source/Editor/SceneOutliner/Private/ActorFolderPickingMode.cpp, строка 17 · function

```
TUniquePtr<ISceneOutlinerHierarchy> FActorFolderPickingMode::CreateHierarchy()
```

AST · строки 17–20

```
19 Возвращает MakeUnique<FActorFolderHierarchy>(this, RepresentingWorld, RootObject)
```

<a id="sym-1084968"></a>

## FActorFolderPickingMode::OnItemSelectionChanged

Source/Editor/SceneOutliner/Private/ActorFolderPickingMode.cpp, строка 22 · function

```
void FActorFolderPickingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 22–35

```
26 Объявляет — auto SelectedItems = SceneOutliner->GetSelectedItems();
27 Если (SelectedItems.Num() > 0)
29   Объявляет — auto FirstItem = SelectedItems[0];
30   Если (FirstItem->CanInteract())
32     Вызывает OnItemPicked.ExecuteIfBound(FirstItem.ToSharedRef())
```

<a id="sym-1084969"></a>

## FActorFolderPickingMode::OnFilterTextCommited

Source/Editor/SceneOutliner/Private/ActorFolderPickingMode.cpp, строка 37 · function

```
void FActorFolderPickingMode::OnFilterTextCommited(FSceneOutlinerItemSelection & Selection,ETextCommit::Type CommitType)
```

AST · строки 37–49

```
42 Объявляет — TArray<FActorFolderTreeItem*> Folders;
43 Вызывает Selection.Get(Folders)
44 Если (Folders.Num() == 1 && Folders[0])
47   Вызывает SceneOutliner->SetItemSelection(Folders[0]->AsShared(), true, ESelectInfo::OnKeyPress)
```

<a id="sym-1084970"></a>

## FActorFolderPickingMode::CreateViewContent

Source/Editor/SceneOutliner/Private/ActorFolderPickingMode.cpp, строка 51 · function

```
void FActorFolderPickingMode::CreateViewContent(FMenuBuilder & MenuBuilder)
```

Передаёт управление FActorMode::BuildWorldPickerMenu с аргументами MenuBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает FActorMode::BuildWorldPickerMenu(MenuBuilder)
```

<a id="sym-1084971"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 30 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-1084972"></a>

## SActorFolderTreeLabel::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 35 · function

```
SActorFolderTreeLabel::SLATE_BEGIN_ARGS(SActorFolderTreeLabel)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1084973"></a>

## SActorFolderTreeLabel::SLATE_END_ARGS

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 36 · function

```
SActorFolderTreeLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 36–88

```
40 Записывает в TreeItemPtr значение StaticCastSharedRef<FActorFolderTreeItem>(FolderItem.AsShared())
41 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
43 Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineTextBlock = SNew(SInlineEditableTextBlock) .Text(this, &SActorFolderTreeLabel::GetDisplayText) .ToolTipText(this, &SActorFolderTreeLabel::GetTooltipText) .HighlightText(SceneOutliner.GetFilterHighlightText()) .ColorAndOpacity(this, &SActorFolderTreeLabel::GetForegroundColorInternal) .OnTextCommitted(this, &SActorFolderTreeLabel::OnLabelCommitted) .OnVerifyTextChanged(this, &SActorFolderTreeLabel::OnVerifyItemLabelChanged) .OnEnterEditingMode(this, &SActorFolderTreeLabel::OnEnterEditingMode) .OnExitEditingMode(this, &SActorFolderTreeLabel::OnExitEditingMode) .IsSelected(FIsSelected::CreateSP(&InRow, &STableRow<FSceneOutlinerTreeItemPtr>::IsSelectedExclusively)) .IsReadOnly_Lambda([Item = FolderItem.AsShared(), this]() { return !CanExecuteRenameRequest(Item.Get()); });
58 Если (WeakSceneOutliner.Pin()->GetMode()->IsInteractive())
60   Вызывает FolderItem.RenameRequestEvent.BindSP(InlineTextBlock.Get(), &SInlineEditableTextBlock::EnterEditingMode)
63 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FSceneOutlinerDefaultTreeItemMetrics::IconPadding()) [ SNew(SBox) .WidthOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) .HeightOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) [ SNew(SImage) .Image(this, &SActorFolderTreeLabel::GetIcon) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 2.0f) [ InlineTextBlock.ToSharedRef() ] ]
87 Вызывает SetForegroundColor(TAttribute<FSlateColor>::CreateRaw(this, &SActorFolderTreeLabel::GetForegroundColorInternal))
```

<a id="sym-1084974"></a>

## SActorFolderTreeLabel::SLATE_END_ARGS::__anonb5c023790102

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 54 · function

```
SActorFolderTreeLabel::SLATE_END_ARGS::__anonb5c023790102()
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [Item = FolderItem.AsShared(), this]
55 Возвращает !CanExecuteRenameRequest(Item.Get())
```

<a id="sym-1084975"></a>

## SActorFolderTreeLabel::IsInActorEditorContext

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 93 · function

```
bool SActorFolderTreeLabel::IsInActorEditorContext() const
```

AST · строки 93–103

```
95 Объявляет — auto Folder = TreeItemPtr.Pin();
97 Если (Folder->IsValid())
99   Возвращает SceneOutliner::FSceneOutlinerHelpers::IsFolderCurrent(Folder->GetFolder(), Folder->World.Get())
102 Возвращает false
```

<a id="sym-1084976"></a>

## SActorFolderTreeLabel::GetDisplayText

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 105 · function

```
FText SActorFolderTreeLabel::GetDisplayText() const
```

AST · строки 105–118

```
107 Объявляет — auto Folder = TreeItemPtr.Pin();
108 Если (Folder.IsValid())
110   Если (!bInEditingMode)
112     Объявляет — FText IsCurrentSuffixText = IsInActorEditorContext() ? FText(LOCTEXT("IsCurrentSuffix", " (Current)")) : FText::GetEmpty();
113     Возвращает FText::Format(LOCTEXT("LevelInstanceDisplay", "{0}{1}"), FText::FromString(Folder->GetDisplayString()), IsCurrentSuffixText)
115   Возвращает FText::FromString(Folder->GetDisplayString())
117 Возвращает FText()
```

<a id="sym-1084977"></a>

## SActorFolderTreeLabel::GetTooltipText

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 120 · function

```
FText SActorFolderTreeLabel::GetTooltipText() const
```

AST · строки 120–129

```
122 Если (const FSceneOutlinerTreeItemPtr TreeItem = TreeItemPtr.Pin())
124   Объявляет — FText Description = IsInActorEditorContext() ? LOCTEXT("ActorFolderIsCurrentDescription", "\nThis is your current folder. New actors you create will appear here.") : FText::GetEmpty();
125   Возвращает FText::Format(LOCTEXT("DataLayerTooltipText", "{0}{1}"), FText::FromString(TreeItem->GetDisplayString()), Description)
128 Возвращает FText()
```

<a id="sym-1084978"></a>

## SActorFolderTreeLabel::GetIcon

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 131 · function

```
const FSlateBrush * SActorFolderTreeLabel::GetIcon() const
```

AST · строки 131–147

```
133 Объявляет — auto TreeItem = TreeItemPtr.Pin();
134 Если (!TreeItem.IsValid())
136   Возвращает FAppStyle::Get().GetBrush(TEXT("SceneOutliner.FolderClosed"))
139 Если (TreeItem->Flags.bIsExpanded && TreeItem->GetChildren().Num())
141   Возвращает FAppStyle::Get().GetBrush(TEXT("SceneOutliner.FolderOpen"))
143 Иначе
145   Возвращает FAppStyle::Get().GetBrush(TEXT("SceneOutliner.FolderClosed"))
```

<a id="sym-1084979"></a>

## SActorFolderTreeLabel::GetForegroundColorInternal

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 153 · function

```
FSlateColor SActorFolderTreeLabel::GetForegroundColorInternal() const
```

AST · строки 153–166

```
155 Если (auto BaseColor = FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItemPtr.Pin()))
157   Возвращает BaseColor.GetValue()
160 Если (IsInActorEditorContext())
162   Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
165 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1084980"></a>

## SActorFolderTreeLabel::OnVerifyItemLabelChanged

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 168 · function

```
bool SActorFolderTreeLabel::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

AST · строки 168–178

```
170 Объявляет — auto TreeItem = TreeItemPtr.Pin();
171 Если (!TreeItem.IsValid())
173   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_TreeItemDeleted", "Tree item no longer exists")
174   Возвращает false
177 Возвращает SceneOutliner::FSceneOutlinerHelpers::ValidateFolderName(TreeItem->GetFolder(), TreeItem->World.Get(), InLabel, OutErrorMessage)
```

<a id="sym-1084981"></a>

## SActorFolderTreeLabel::OnLabelCommitted

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 180 · function

```
void SActorFolderTreeLabel::OnLabelCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

AST · строки 180–198

```
182 Объявляет — auto TreeItem = TreeItemPtr.Pin();
183 Если (TreeItem.IsValid())
185   Объявляет — const FText TrimmedLabel = FText::TrimPrecedingAndTrailing(InLabel);
186   Если (!TrimmedLabel.ToString().Equals(TreeItem->GetLeafName().ToString(), ESearchCase::CaseSensitive))
189     Вызывает SceneOutliner::FSceneOutlinerHelpers::RenameFolder(TreeItem->GetFolder(), TrimmedLabel, TreeItem->World.Get())
191     Объявляет — auto Outliner = WeakSceneOutliner.Pin();
192     Если (Outliner.IsValid())
194       Вызывает Outliner->SetKeyboardFocus()
```

<a id="sym-1084982"></a>

## SActorFolderTreeLabel::OnEnterEditingMode

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 200 · function

```
void SActorFolderTreeLabel::OnEnterEditingMode()
```

Выполняет присваивание bInEditingMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в bInEditingMode значение true
```

<a id="sym-1084983"></a>

## SActorFolderTreeLabel::OnExitEditingMode

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 205 · function

```
void SActorFolderTreeLabel::OnExitEditingMode()
```

Выполняет присваивание bInEditingMode из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–208

```
207 Записывает в bInEditingMode значение false
```

<a id="sym-1084984"></a>

## FActorFolderTreeItem::FActorFolderTreeItem

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 213 · function

```
FActorFolderTreeItem::FActorFolderTreeItem(const FFolder & InFolder,const TWeakObjectPtr<UWorld> & InWorld)
```

AST · строки 213–225

```
214 Инициализирует — : FFolderTreeItem(InFolder, Type) , World(InWorld)
217 Вызывает FFolderTreeItem::SetPath(InFolder.GetPath())
219 Записывает в ActorFolder значение InFolder.GetActorFolder()
221 Если (World.IsValid())
223   Записывает в Flags.bIsExpanded значение !World->IsGameWorld() ? FActorFolders::Get().IsFolderExpanded(*World, GetFolder()) : true
```

<a id="sym-1084985"></a>

## FActorFolderTreeItem::OnExpansionChanged

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 227 · function

```
void FActorFolderTreeItem::OnExpansionChanged()
```

AST · строки 227–236

```
229 Если (!World.IsValid())
231   Завершает вызов без значения
235 Вызывает FActorFolders::Get().SetIsFolderExpanded(*World, GetFolder(), Flags.bIsExpanded)
```

<a id="sym-1084986"></a>

## FActorFolderTreeItem::Delete

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 238 · function

```
void FActorFolderTreeItem::Delete(const FFolder & InNewParentFolder)
```

AST · строки 238–280

```
240 Если (!World.IsValid())
242   Завершает вызов без значения
244 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteFolderTransaction", "Delete Folder"));
246 Объявляет — const FFolder::FRootObject& NewParentRootObject = InNewParentFolder.GetRootObject();
248 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& ChildPtr : GetChildren())
250   Объявляет — FSceneOutlinerTreeItemPtr Child = ChildPtr.Pin();
251   Если (const FActorTreeItem* ActorItem = Child->CastTo<FActorTreeItem>())
253     Если (AActor* Actor = ActorItem->Actor.Get())
255       Вызывает check(Actor->GetFolderRootObject() == NewParentRootObject)
257       Если (!Actor->GetLevel()->IsUsingActorFolders())
259         Вызывает Actor->SetFolderPath_Recursively(InNewParentFolder.GetPath())
263   Иначе
263     Если (FActorFolderTreeItem* FolderItem = Child->CastTo<FActorFolderTreeItem>())
266       Если (!FolderItem->GetActorFolder())
268         Вызывает FolderItem->MoveTo(InNewParentFolder)
273 Вызывает FActorFolders::Get().DeleteFolder(*World, GetFolder())
276 Если (FSceneOutlinerTreeItemPtr ParentPtr = GetParent())
278   Вызывает ParentPtr->RemoveChild(SharedThis(this))
```

<a id="sym-1084987"></a>

## FActorFolderTreeItem::MoveTo

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 282 · function

```
void FActorFolderTreeItem::MoveTo(const FFolder & InNewParentFolder)
```

AST · строки 282–291

```
284 Если (World.IsValid())
286   Вызывает check(InNewParentFolder.GetRootObject() == GetRootObject())
288   Объявляет — const FFolder NewPath = FActorFolders::Get().GetFolderName(*World, InNewParentFolder, GetLeafName());
289   Вызывает FActorFolders::Get().RenameFolderInWorld(*World, GetFolder(), NewPath)
```

<a id="sym-1084988"></a>

## FActorFolderTreeItem::SetPath

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 293 · function

```
void FActorFolderTreeItem::SetPath(const FName & InNewPath)
```

AST · строки 293–299

```
295 Вызывает FFolderTreeItem::SetPath(InNewPath)
298 Вызывает check(!ActorFolder.IsValid() || (ActorFolder->GetFolder().GetPath() == Path))
```

<a id="sym-1084989"></a>

## FActorFolderTreeItem::CreateSubFolder

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 301 · function

```
void FActorFolderTreeItem::CreateSubFolder(TWeakPtr<SSceneOutliner> WeakOutliner)
```

AST · строки 301–315

```
303 Объявляет — auto Outliner = WeakOutliner.Pin();
305 Если (Outliner.IsValid() && World.IsValid())
307   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_CreateFolder", "Create Folder"));
309   Объявляет — const FFolder NewFolderName = FActorFolders::Get().GetDefaultFolderName(*World, GetFolder());
310   Вызывает FActorFolders::Get().CreateFolder(*World, NewFolderName)
313   Вызывает Outliner->OnItemAdded(NewFolderName, SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename)
```

<a id="sym-1084990"></a>

## FActorFolderTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 317 · function

```
TSharedRef<SWidget> FActorFolderTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SActorFolderTreeLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает SNew(SActorFolderTreeLabel, *this, Outliner, InRow)
```

<a id="sym-1084991"></a>

## FActorFolderTreeItem::CanChangeChildrenPinnedState

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 322 · function

```
bool FActorFolderTreeItem::CanChangeChildrenPinnedState() const
```

AST · строки 322–329

```
324 Если (World.IsValid() && !World->IsGameWorld() && World->IsPartitionedWorld())
326   Возвращает FFolder::IsRootObjectPersistentLevel(GetRootObject())
328 Возвращает false
```

<a id="sym-1084992"></a>

## FActorFolderTreeItem::ShouldShowVisibilityState

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 331 · function

```
bool FActorFolderTreeItem::ShouldShowVisibilityState() const
```

AST · строки 331–337

```
335 Объявляет — ULevel* Level = FFolder::GetRootObjectAssociatedLevel(GetRootObject());
336 Возвращает World.IsValid() && Level && (Level->IsPersistentLevel() || !Level->IsInstancedLevel())
```

<a id="sym-1084993"></a>

## FActorFolderTreeItem::ShouldRemoveOnceLastChildRemoved

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 339 · function

```
bool FActorFolderTreeItem::ShouldRemoveOnceLastChildRemoved() const
```

AST · строки 339–348

```
341 Если (FFolderTreeItem::ShouldRemoveOnceLastChildRemoved())
343   Возвращает true
346 Объявляет — const bool bIsGameWorld = World.IsValid() && World->IsGameWorld();
347 Возвращает bIsGameWorld
```

<a id="sym-1084994"></a>

## FActorFolderTreeItem::GetFolder

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 350 · function

```
FFolder FActorFolderTreeItem::GetFolder() const
```

AST · строки 350–355

```
353 Объявляет — FFolder Folder = ActorFolder.IsValid() ? ActorFolder->GetFolder() : FFolder::GetInvalidFolder();
354 Возвращает Folder.IsValid() ? Folder : FFolderTreeItem::GetFolder()
```

<a id="sym-1084995"></a>

## FActorFolderTreeItem::GetPackageName

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 357 · function

```
FString FActorFolderTreeItem::GetPackageName() const
```

AST · строки 357–368

```
359 Если (const UActorFolder* ActorFolderPtr = GetActorFolder())
361   Если (ActorFolderPtr->IsPackageExternal())
363     Возвращает ActorFolderPtr->GetExternalPackage()->GetName()
367 Возвращает FFolderTreeItem::GetPackageName()
```

<a id="sym-1084996"></a>

## FActorFolderTreeItem::CanInteract

Source/Editor/SceneOutliner/Private/ActorFolderTreeItem.cpp, строка 370 · function

```
bool FActorFolderTreeItem::CanInteract() const
```

AST · строки 370–390

```
372 Если (!FFolderTreeItem::CanInteract())
374   Возвращает false
377 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = World.IsValid() ? World->GetSubsystem<ULevelInstanceSubsystem>() : nullptr)
379   Если (ILevelInstanceInterface* EditingLevelInstance = LevelInstanceSubsystem->GetEditingLevelInstance())
381     Если (GetRootObject() != FFolder::FRootObject(CastChecked<AActor>(EditingLevelInstance)))
383       Возвращает false
388 Объявляет — ULevel* Level = ActorFolder.IsValid() ? ActorFolder->GetOuterULevel() : nullptr;
389 Возвращает Level ? !FLevelUtils::IsLevelLocked(Level) : true
```

<a id="sym-1084997"></a>

## FActorHierarchy::Create

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 34 · function

```
TUniquePtr<FActorHierarchy> FActorHierarchy::Create(ISceneOutlinerMode * Mode,const TWeakObjectPtr<UWorld> & World)
```

AST · строки 34–41

```
36 Объявляет — FActorHierarchy* Hierarchy = new FActorHierarchy(Mode, World);
38 Вызывает Create_Internal(Hierarchy, World)
40 Возвращает TUniquePtr<FActorHierarchy>(Hierarchy)
```

<a id="sym-1084998"></a>

## FActorHierarchy::Create_Internal

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 43 · function

```
void FActorHierarchy::Create_Internal(FActorHierarchy * Hierarchy,const TWeakObjectPtr<UWorld> & World)
```

AST · строки 43–81

```
45 Вызывает GEngine->OnLevelActorAdded().AddRaw(Hierarchy, &FActorHierarchy::OnLevelActorAdded)
46 Вызывает GEngine->OnLevelActorDeleted().AddRaw(Hierarchy, &FActorHierarchy::OnLevelActorDeleted)
47 Вызывает GEngine->OnLevelActorDetached().AddRaw(Hierarchy, &FActorHierarchy::OnLevelActorDetached)
48 Вызывает GEngine->OnLevelActorAttached().AddRaw(Hierarchy, &FActorHierarchy::OnLevelActorAttached)
49 Вызывает GEngine->OnLevelActorFolderChanged().AddRaw(Hierarchy, &FActorHierarchy::OnLevelActorFolderChanged)
50 Вызывает GEngine->OnLevelActorListChanged().AddRaw(Hierarchy, &FActorHierarchy::OnLevelActorListChanged)
51 Вызывает GEngine->OnActorFolderAdded().AddRaw(Hierarchy, &FActorHierarchy::OnActorFolderAdded)
52 Вызывает GEngine->OnActorFoldersUpdatedEvent().AddRaw(Hierarchy, &FActorHierarchy::OnActorFoldersUpdatedEvent)
54 Вызывает IWorldPartitionEditorModule::Get().OnWorldPartitionCreated().AddRaw(Hierarchy, &FActorHierarchy::OnWorldPartitionCreated)
56 Если (World.IsValid())
58   Если (World->PersistentLevel)
60     Вызывает World->PersistentLevel->OnLoadedActorAddedToLevelEvent.AddRaw(Hierarchy, &FActorHierarchy::OnLoadedActorAdded)
61     Вызывает World->PersistentLevel->OnLoadedActorRemovedFromLevelEvent.AddRaw(Hierarchy, &FActorHierarchy::OnLoadedActorRemoved)
64   Вызывает World->OnWorldPartitionInitialized().AddRaw(Hierarchy, &FActorHierarchy::OnWorldPartitionInitialized)
65   Вызывает World->OnWorldPartitionUninitialized().AddRaw(Hierarchy, &FActorHierarchy::OnWorldPartitionUninitialized)
67   Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
69     Вызывает WorldPartition->OnActorDescInstanceAddedEvent.AddRaw(Hierarchy, &FActorHierarchy::OnActorDescInstanceAdded)
70     Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.AddRaw(Hierarchy, &FActorHierarchy::OnActorDescInstanceRemoved)
74 Вызывает FWorldDelegates::LevelAddedToWorld.AddRaw(Hierarchy, &FActorHierarchy::OnLevelAdded)
75 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddRaw(Hierarchy, &FActorHierarchy::OnLevelRemoved)
77 Объявляет — auto& Folders = FActorFolders::Get();
78 Вызывает Folders.OnFolderCreated.AddRaw(Hierarchy, &FActorHierarchy::OnBroadcastFolderCreate)
79 Вызывает Folders.OnFolderMoved.AddRaw(Hierarchy, &FActorHierarchy::OnBroadcastFolderMove)
80 Вызывает Folders.OnFolderDeleted.AddRaw(Hierarchy, &FActorHierarchy::OnBroadcastFolderDelete)
```

<a id="sym-1084999"></a>

## FActorHierarchy::FActorHierarchy

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 83 · function

```
FActorHierarchy::FActorHierarchy(ISceneOutlinerMode * Mode,const TWeakObjectPtr<UWorld> & World)
```

AST · строки 83–87

```
84 Инициализирует — : ISceneOutlinerHierarchy(Mode) , RepresentingWorld(World)
86 Пустое тело функции.
```

<a id="sym-1085000"></a>

## FActorHierarchy::~FActorHierarchy

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 89 · function

```
FActorHierarchy::~FActorHierarchy()
```

AST · строки 89–130

```
91 Если (GEngine)
93   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
94   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
95   Вызывает GEngine->OnLevelActorDetached().RemoveAll(this)
96   Вызывает GEngine->OnLevelActorAttached().RemoveAll(this)
97   Вызывает GEngine->OnLevelActorFolderChanged().RemoveAll(this)
98   Вызывает GEngine->OnLevelActorListChanged().RemoveAll(this)
99   Вызывает GEngine->OnActorFolderAdded().RemoveAll(this)
100   Вызывает GEngine->OnActorFoldersUpdatedEvent().RemoveAll(this)
103 Вызывает IWorldPartitionEditorModule::Get().OnWorldPartitionCreated().RemoveAll(this)
105 Если (RepresentingWorld.IsValid())
107   Если (RepresentingWorld->PersistentLevel)
109     Вызывает RepresentingWorld->PersistentLevel->OnLoadedActorAddedToLevelEvent.RemoveAll(this)
110     Вызывает RepresentingWorld->PersistentLevel->OnLoadedActorRemovedFromLevelEvent.RemoveAll(this)
113   Вызывает RepresentingWorld->OnWorldPartitionInitialized().RemoveAll(this)
114   Вызывает RepresentingWorld->OnWorldPartitionUninitialized().RemoveAll(this)
116   Если (UWorldPartition* WorldPartition = RepresentingWorld->GetWorldPartition())
118     Вызывает WorldPartition->OnActorDescInstanceAddedEvent.RemoveAll(this)
119     Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.RemoveAll(this)
123 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
124 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
126 Объявляет — auto& Folders = FActorFolders::Get();
127 Вызывает Folders.OnFolderCreated.RemoveAll(this)
128 Вызывает Folders.OnFolderMoved.RemoveAll(this)
129 Вызывает Folders.OnFolderDeleted.RemoveAll(this)
```

