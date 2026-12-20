# Записи 863001–864000

[По модулям](README.md) · [Предыдущий том](symbols-0863.md) · [Следующий том](symbols-0865.md)

<a id="sym-863001"></a>

## FCEEditorStyle::~FCEEditorStyle

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Styles/CEEditorStyle.cpp, строка 50 · function

```
FCEEditorStyle::~FCEEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-863002"></a>

## FCEEditorStyle::FCEEditorStyle

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Styles/CEEditorStyle.h, строка 10 · prototype

```
FCEEditorStyle::FCEEditorStyle()
```

[Разбор связанной реализации](symbols-0863.md#sym-863000)

<a id="sym-863003"></a>

## FCEEditorStyle::Get

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Styles/CEEditorStyle.h, строка 14 · function

```
FCEEditorStyle & FCEEditorStyle::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FCEEditorStyle StyleSet;
17 Возвращает StyleSet
```

<a id="sym-863004"></a>

## UCEEditorClonerSubsystem::UCEEditorClonerSubsystem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Subsystems/CEEditorClonerSubsystem.cpp, строка 10 · function

```
UCEEditorClonerSubsystem::UCEEditorClonerSubsystem()
```

AST · строки 10–13

```
11 Инициализирует — : UEditorSubsystem()
12 Пустое тело функции.
```

<a id="sym-863005"></a>

## UCEEditorClonerSubsystem::Get

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Subsystems/CEEditorClonerSubsystem.cpp, строка 15 · function

```
UCEEditorClonerSubsystem * UCEEditorClonerSubsystem::Get()
```

AST · строки 15–23

```
17 Если (GEditor)
19   Возвращает GEditor->GetEditorSubsystem<UCEEditorClonerSubsystem>()
22 Возвращает nullptr
```

<a id="sym-863006"></a>

## UCEEditorClonerSubsystem::FillClonerMenu

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Subsystems/CEEditorClonerSubsystem.cpp, строка 25 · function

```
void UCEEditorClonerSubsystem::FillClonerMenu(UToolMenu * InMenu,const FCEEditorClonerMenuContext & InContext,const FCEEditorClonerMenuOptions & InOptions)
```

AST с фрагментами · строки 25–131

```
27 Если (!IsValid(InMenu) || InContext.IsEmpty())
29   Завершает вызов без значения
32 Объявляет — using namespace UE::ClonerEditor::Menu;
34 Объявляет — FToolMenuSection* ClonerSection = nullptr;
35 Если (InOptions.ShouldCreateSubMenu())
37   Записывает в ClonerSection значение FindOrAddClonerSection(InMenu)
40 Объявляет — FCEEditorClonerMenuData MenuData(InContext, InOptions);
42 Если (InOptions.IsMenuType(ECEEditorClonerMenuType::Enable) && InContext.ContainsAnyDisabledCloner())
44   Если (InOptions.ShouldCreateSubMenu())
46     Вызывает check(ClonerSection)
48     Вызывает ClonerSection->AddSubMenu( TEXT("EnableClonerMenu"), LOCTEXT("EnableClonerMenu.Label", "Enable cloners"), LOCTEXT("EnableClonerMenu.Tooltip", "Enable selected cloners"), FNewToolMenuDelegate::CreateLambda(&FillEnableClonerSection, MenuData))
54   Иначе
56     Вызывает FillEnableClonerSection(InMenu, MenuData)
60 Если (InOptions.IsMenuType(ECEEditorClonerMenuType::Disable) && InContext.ContainsAnyEnabledCloner())
62   Если (InOptions.ShouldCreateSubMenu())
64     Вызывает check(ClonerSection)
66     Вызывает ClonerSection->AddSubMenu( TEXT("DisableClonerMenu"), LOCTEXT("DisableClonerMenu.Label", "Disable cloners"), LOCTEXT("DisableClonerMenu.Tooltip", "Disable selected cloners"), FNewToolMenuDelegate::CreateLambda(&FillDisableClonerSection, MenuData))
72   Иначе
74     Вызывает FillDisableClonerSection(InMenu, MenuData)
78 Если (InOptions.IsMenuType(ECEEditorClonerMenuType::CreateEffector) && InContext.ContainsAnyCloner())
80   Если (InOptions.ShouldCreateSubMenu())
82     Вызывает check(ClonerSection)
84     Вызывает ClonerSection->AddSubMenu( TEXT("CreateEffectorMenu"), LOCTEXT("CreateEffectorMenu.Label", "Create effectors"), LOCTEXT("CreateEffectorMenu.Tooltip", "Create linked effectors for selected cloners"), FNewToolMenuDelegate::CreateLambda(&FillCreateClonerEffectorSection, MenuData))
90   Иначе
92     Вызывает FillCreateClonerEffectorSection(InMenu, MenuData)
96 Если (InOptions.IsMenuType(ECEEditorClonerMenuType::Convert) && InContext.ContainsAnyEnabledCloner())
98   Если (InOptions.ShouldCreateSubMenu())
100     Вызывает check(ClonerSection)
102     Вызывает ClonerSection->AddSubMenu( TEXT("ConvertClonerMenu"), LOCTEXT("ConvertClonerMenu.Label", "Convert cloners"), LOCTEXT("ConvertClonerMenu.Tooltip", "Convert selected cloners"), FNewToolMenuDelegate::CreateLambda(&FillConvertClonerSection, MenuData))
108   Иначе
110     Вызывает FillConvertClonerSection(InMenu, MenuData)
114 Если (InOptions.IsMenuType(ECEEditorClonerMenuType::CreateCloner) && !InContext.ContainsAnyCloner() && InContext.ContainsAnyActor())
116   Если (InOptions.ShouldCreateSubMenu())
118     Вызывает check(ClonerSection)
120     Вызывает ClonerSection->AddSubMenu( TEXT("CreateClonerMenu"), LOCTEXT("CreateClonerMenu.Label", "Create cloner"), LOCTEXT("CreateClonerMenu.Tooltip", "Create cloner with selected actors"), FNewToolMenuDelegate::CreateLambda(&FillCreateClonerSection, MenuData))
126   Иначе
128     Вызывает FillCreateClonerSection(InMenu, MenuData)
```

<a id="sym-863007"></a>

## UCEEditorEffectorSubsystem::UCEEditorEffectorSubsystem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Subsystems/CEEditorEffectorSubsystem.cpp, строка 10 · function

```
UCEEditorEffectorSubsystem::UCEEditorEffectorSubsystem()
```

AST · строки 10–13

```
11 Инициализирует — : UEditorSubsystem()
12 Пустое тело функции.
```

<a id="sym-863008"></a>

## UCEEditorEffectorSubsystem::Get

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Subsystems/CEEditorEffectorSubsystem.cpp, строка 15 · function

```
UCEEditorEffectorSubsystem * UCEEditorEffectorSubsystem::Get()
```

AST · строки 15–23

```
17 Если (GEditor)
19   Возвращает GEditor->GetEditorSubsystem<UCEEditorEffectorSubsystem>()
22 Возвращает nullptr
```

<a id="sym-863009"></a>

## UCEEditorEffectorSubsystem::FillEffectorMenu

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Private/Subsystems/CEEditorEffectorSubsystem.cpp, строка 25 · function

```
void UCEEditorEffectorSubsystem::FillEffectorMenu(UToolMenu * InMenu,const FCEEditorEffectorMenuContext & InContext,const FCEEditorEffectorMenuOptions & InOptions)
```

AST с фрагментами · строки 25–77

```
27 Если (!IsValid(InMenu) || InContext.IsEmpty())
29   Завершает вызов без значения
32 Объявляет — using namespace UE::EffectorEditor::Menu;
34 Объявляет — FToolMenuSection* EffectorSection = nullptr;
35 Если (InOptions.ShouldCreateSubMenu())
37   Записывает в EffectorSection значение FindOrAddEffectorSection(InMenu)
40 Объявляет — FCEEditorEffectorMenuData MenuData(InContext, InOptions);
42 Если (InOptions.IsMenuType(ECEEditorEffectorMenuType::Enable) && InContext.ContainsAnyDisabledEffectors())
44   Если (InOptions.ShouldCreateSubMenu())
46     Вызывает check(EffectorSection)
48     Вызывает EffectorSection->AddSubMenu( TEXT("EnableEffectorMenu"), LOCTEXT("EnableEffectorMenu.Label", "Enable effectors"), LOCTEXT("EnableEffectorMenu.Tooltip", "Enable selected effectors"), FNewToolMenuDelegate::CreateLambda(&FillEnableEffectorSection, MenuData))
54   Иначе
56     Вызывает FillEnableEffectorSection(InMenu, MenuData)
60 Если (InOptions.IsMenuType(ECEEditorEffectorMenuType::Disable) && InContext.ContainsAnyEnabledEffectors())
62   Если (InOptions.ShouldCreateSubMenu())
64     Вызывает check(EffectorSection)
66     Вызывает EffectorSection->AddSubMenu( TEXT("DisableEffectorMenu"), LOCTEXT("DisableEffectorMenu.Label", "Disable effectors"), LOCTEXT("DisableEffectorMenu.Tooltip", "Disable selected effectors"), FNewToolMenuDelegate::CreateLambda(&FillDisableEffectorSection, MenuData))
72   Иначе
74     Вызывает FillDisableEffectorSection(InMenu, MenuData)
```

<a id="sym-863010"></a>

## UCEClonerActorFactory::UCEClonerActorFactory

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/CEClonerActorFactory.h, строка 14 · prototype

```
UCEClonerActorFactory::UCEClonerActorFactory()
```

[Разбор связанной реализации](symbols-0863.md#sym-862803)

<a id="sym-863011"></a>

## UCEClonerActorFactory::SetClonerLayout

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/CEClonerActorFactory.h, строка 16 · prototype

```
void UCEClonerActorFactory::SetClonerLayout(FName InLayoutName)
```

[Разбор связанной реализации](symbols-0863.md#sym-862804)

<a id="sym-863012"></a>

## UCEClonerActorFactory::PostSpawnActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/CEClonerActorFactory.h, строка 20 · prototype

```
void UCEClonerActorFactory::PostSpawnActor(UObject * InAsset,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-0863.md#sym-862805)

Комментарий исходника

```
~ Begin UActorFactory
```

<a id="sym-863013"></a>

## UCEClonerActorFactory::PostPlaceAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/CEClonerActorFactory.h, строка 21 · prototype

```
void UCEClonerActorFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InHandle,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-0863.md#sym-862806)

<a id="sym-863014"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::FCEEditorClonerCustomActorPickerNodeBuilder

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 18 · function

```
FCEEditorClonerCustomActorPickerNodeBuilder::FCEEditorClonerCustomActorPickerNodeBuilder(const TSharedRef<IPropertyHandle> & InPropertyHandle,FOnShouldFilterActor InActorFilterDelegate)
```

AST · строки 18–21

```
19 Инициализирует — : PropertyHandle(InPropertyHandle) , ActorFilterDelegate(InActorFilterDelegate)
21 Пустое тело функции.
```

<a id="sym-863015"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 24 · prototype

```
FName FCEEditorClonerCustomActorPickerNodeBuilder::GetName() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862837)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder
```

<a id="sym-863016"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 25 · prototype

```
void FCEEditorClonerCustomActorPickerNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

[Разбор связанной реализации](symbols-0863.md#sym-862842)

<a id="sym-863017"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GenerateChildContent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 26 · prototype

```
void FCEEditorClonerCustomActorPickerNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

[Разбор связанной реализации](symbols-0863.md#sym-862843)

<a id="sym-863018"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetPropertyHandle

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 27 · prototype

```
TSharedPtr<IPropertyHandle> FCEEditorClonerCustomActorPickerNodeBuilder::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862844)

<a id="sym-863019"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::FindWidgetType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 31 · prototype

```
TSharedPtr<SWidget> FCEEditorClonerCustomActorPickerNodeBuilder::FindWidgetType(TSharedPtr<SWidget> InSearchWidget,FName InTypeName,bool bInReverseSearch)
```

[Разбор связанной реализации](symbols-0863.md#sym-862850)

<a id="sym-863020"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetPickerLabelText

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 33 · prototype

```
FText FCEEditorClonerCustomActorPickerNodeBuilder::GetPickerLabelText() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862845)

<a id="sym-863021"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetSelectTooltipText

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 34 · prototype

```
FText FCEEditorClonerCustomActorPickerNodeBuilder::GetSelectTooltipText() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862846)

<a id="sym-863022"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetUseSelectTooltipText

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 35 · prototype

```
FText FCEEditorClonerCustomActorPickerNodeBuilder::GetUseSelectTooltipText() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862847)

<a id="sym-863023"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetActorPickerWidget

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 36 · prototype

```
TSharedRef<SWidget> FCEEditorClonerCustomActorPickerNodeBuilder::GetActorPickerWidget() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862848)

<a id="sym-863024"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::OnActorSelected

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 38 · prototype

```
void FCEEditorClonerCustomActorPickerNodeBuilder::OnActorSelected(AActor * InSelection) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862849)

<a id="sym-863025"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::OnSelectActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 39 · prototype

```
void FCEEditorClonerCustomActorPickerNodeBuilder::OnSelectActor() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862838)

<a id="sym-863026"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::OnUseSelectedActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 40 · prototype

```
void FCEEditorClonerCustomActorPickerNodeBuilder::OnUseSelectedActor() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862839)

<a id="sym-863027"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetPropertyActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 42 · prototype

```
AActor * FCEEditorClonerCustomActorPickerNodeBuilder::GetPropertyActor() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862840)

<a id="sym-863028"></a>

## FCEEditorClonerCustomActorPickerNodeBuilder::GetSelectedActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Customizations/CEEditorClonerCustomActorPickerNodeBuilder.h, строка 43 · prototype

```
AActor * FCEEditorClonerCustomActorPickerNodeBuilder::GetSelectedActor() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862841)

<a id="sym-863029"></a>

## FCEEditorClonerMenuContext::FCEEditorClonerMenuContext

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 18 · function

```
FCEEditorClonerMenuContext::FCEEditorClonerMenuContext()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-863030"></a>

## FCEEditorClonerMenuContext::FCEEditorClonerMenuContext

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 19 · prototype

```
FCEEditorClonerMenuContext::FCEEditorClonerMenuContext(const TSet<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0863.md#sym-862898)

<a id="sym-863031"></a>

## FCEEditorClonerMenuContext::GetActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 21 · prototype

```
TSet<AActor * > FCEEditorClonerMenuContext::GetActors() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862899)

<a id="sym-863032"></a>

## FCEEditorClonerMenuContext::GetCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 22 · prototype

```
TSet<UCEClonerComponent * > FCEEditorClonerMenuContext::GetCloners() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862902)

<a id="sym-863033"></a>

## FCEEditorClonerMenuContext::GetDisabledCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 23 · prototype

```
TSet<UCEClonerComponent * > FCEEditorClonerMenuContext::GetDisabledCloners() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862905)

<a id="sym-863034"></a>

## FCEEditorClonerMenuContext::GetEnabledCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 24 · prototype

```
TSet<UCEClonerComponent * > FCEEditorClonerMenuContext::GetEnabledCloners() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862906)

<a id="sym-863035"></a>

## FCEEditorClonerMenuContext::GetWorld

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 25 · prototype

```
UWorld * FCEEditorClonerMenuContext::GetWorld() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862907)

<a id="sym-863036"></a>

## FCEEditorClonerMenuContext::IsEmpty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 27 · prototype

```
bool FCEEditorClonerMenuContext::IsEmpty() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862908)

<a id="sym-863037"></a>

## FCEEditorClonerMenuContext::ContainsAnyActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 28 · prototype

```
bool FCEEditorClonerMenuContext::ContainsAnyActor() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862909)

<a id="sym-863038"></a>

## FCEEditorClonerMenuContext::ContainsAnyCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 29 · prototype

```
bool FCEEditorClonerMenuContext::ContainsAnyCloner() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862910)

<a id="sym-863039"></a>

## FCEEditorClonerMenuContext::ContainsAnyDisabledCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 30 · prototype

```
bool FCEEditorClonerMenuContext::ContainsAnyDisabledCloner() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862911)

<a id="sym-863040"></a>

## FCEEditorClonerMenuContext::ContainsAnyEnabledCloner

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 31 · prototype

```
bool FCEEditorClonerMenuContext::ContainsAnyEnabledCloner() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862912)

<a id="sym-863041"></a>

## FCEEditorClonerMenuContext::ContainsClonerState

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 34 · prototype

```
bool FCEEditorClonerMenuContext::ContainsClonerState(bool bInState) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862913)

<a id="sym-863042"></a>

## FCEEditorClonerMenuContext::GetStateCloners

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuContext.h, строка 35 · prototype

```
TSet<UCEClonerComponent * > FCEEditorClonerMenuContext::GetStateCloners(bool bInState) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862914)

<a id="sym-863043"></a>

## FCEEditorClonerMenuOptions::FCEEditorClonerMenuOptions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuOptions.h, строка 11 · function

```
FCEEditorClonerMenuOptions::FCEEditorClonerMenuOptions()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-863044"></a>

## FCEEditorClonerMenuOptions::FCEEditorClonerMenuOptions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuOptions.h, строка 12 · prototype

```
FCEEditorClonerMenuOptions::FCEEditorClonerMenuOptions(const TSet<ECEEditorClonerMenuType> & InMenus)
```

[Разбор связанной реализации](symbols-0863.md#sym-862915)

<a id="sym-863045"></a>

## FCEEditorClonerMenuOptions::FCEEditorClonerMenuOptions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuOptions.h, строка 13 · function

```
FCEEditorClonerMenuOptions::FCEEditorClonerMenuOptions(const uint8 InMenus)
```

AST · строки 13–15

```
14 Инициализирует — : MenuTypes(InMenus)
15 Пустое тело функции.
```

<a id="sym-863046"></a>

## FCEEditorClonerMenuOptions::CreateSubMenu

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuOptions.h, строка 17 · prototype

```
FCEEditorClonerMenuOptions & FCEEditorClonerMenuOptions::CreateSubMenu(bool bInCreateSubMenu)
```

[Разбор связанной реализации](symbols-0863.md#sym-862916)

<a id="sym-863047"></a>

## FCEEditorClonerMenuOptions::UseTransact

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuOptions.h, строка 18 · prototype

```
FCEEditorClonerMenuOptions & FCEEditorClonerMenuOptions::UseTransact(bool bInUseTransact)
```

[Разбор связанной реализации](symbols-0863.md#sym-862917)

<a id="sym-863048"></a>

## FCEEditorClonerMenuOptions::IsMenuType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuOptions.h, строка 20 · prototype

```
bool FCEEditorClonerMenuOptions::IsMenuType(ECEEditorClonerMenuType InMenuType) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862918)

<a id="sym-863049"></a>

## FCEEditorClonerMenuOptions::ShouldTransact

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuOptions.h, строка 22 · function

```
bool FCEEditorClonerMenuOptions::ShouldTransact() const
```

AST · строки 22–25

```
24 Возвращает bUseTransact
```

<a id="sym-863050"></a>

## FCEEditorClonerMenuOptions::ShouldCreateSubMenu

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Cloner/Menus/CEEditorClonerMenuOptions.h, строка 27 · function

```
bool FCEEditorClonerMenuOptions::ShouldCreateSubMenu() const
```

AST · строки 27–30

```
29 Возвращает bCreateSubMenu
```

<a id="sym-863051"></a>

## UCEEffectorActorFactory::UCEEffectorActorFactory

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/CEEffectorActorFactory.h, строка 14 · prototype

```
UCEEffectorActorFactory::UCEEffectorActorFactory()
```

[Разбор связанной реализации](symbols-0863.md#sym-862934)

<a id="sym-863052"></a>

## UCEEffectorActorFactory::SetEffectorTypeName

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/CEEffectorActorFactory.h, строка 16 · prototype

```
void UCEEffectorActorFactory::SetEffectorTypeName(FName InEffectorTypeName)
```

[Разбор связанной реализации](symbols-0863.md#sym-862935)

<a id="sym-863053"></a>

## UCEEffectorActorFactory::PostSpawnActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/CEEffectorActorFactory.h, строка 20 · prototype

```
void UCEEffectorActorFactory::PostSpawnActor(UObject * InAsset,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-0863.md#sym-862936)

Комментарий исходника

```
~ Begin UActorFactory
```

<a id="sym-863054"></a>

## UCEEffectorActorFactory::PostPlaceAsset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/CEEffectorActorFactory.h, строка 21 · prototype

```
void UCEEffectorActorFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InHandle,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-0863.md#sym-862937)

<a id="sym-863055"></a>

## FCEEditorEffectorMenuContext::FCEEditorEffectorMenuContext

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 17 · function

```
FCEEditorEffectorMenuContext::FCEEditorEffectorMenuContext()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-863056"></a>

## FCEEditorEffectorMenuContext::FCEEditorEffectorMenuContext

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 18 · prototype

```
FCEEditorEffectorMenuContext::FCEEditorEffectorMenuContext(const TSet<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0863.md#sym-862983)

<a id="sym-863057"></a>

## FCEEditorEffectorMenuContext::GetComponents

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 20 · prototype

```
TSet<UCEEffectorComponent * > FCEEditorEffectorMenuContext::GetComponents() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862984)

<a id="sym-863058"></a>

## FCEEditorEffectorMenuContext::GetDisabledEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 21 · prototype

```
TSet<UCEEffectorComponent * > FCEEditorEffectorMenuContext::GetDisabledEffectors() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862987)

<a id="sym-863059"></a>

## FCEEditorEffectorMenuContext::GetEnabledEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 22 · prototype

```
TSet<UCEEffectorComponent * > FCEEditorEffectorMenuContext::GetEnabledEffectors() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862988)

<a id="sym-863060"></a>

## FCEEditorEffectorMenuContext::GetWorld

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 23 · prototype

```
UWorld * FCEEditorEffectorMenuContext::GetWorld() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862989)

<a id="sym-863061"></a>

## FCEEditorEffectorMenuContext::IsEmpty

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 25 · prototype

```
bool FCEEditorEffectorMenuContext::IsEmpty() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862990)

<a id="sym-863062"></a>

## FCEEditorEffectorMenuContext::ContainsAnyComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 26 · prototype

```
bool FCEEditorEffectorMenuContext::ContainsAnyComponent() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862991)

<a id="sym-863063"></a>

## FCEEditorEffectorMenuContext::ContainsAnyDisabledEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 27 · prototype

```
bool FCEEditorEffectorMenuContext::ContainsAnyDisabledEffectors() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862992)

<a id="sym-863064"></a>

## FCEEditorEffectorMenuContext::ContainsAnyEnabledEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 28 · prototype

```
bool FCEEditorEffectorMenuContext::ContainsAnyEnabledEffectors() const
```

[Разбор связанной реализации](symbols-0863.md#sym-862993)

<a id="sym-863065"></a>

## FCEEditorEffectorMenuContext::ContainsEffectorState

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 31 · prototype

```
bool FCEEditorEffectorMenuContext::ContainsEffectorState(bool bInState) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862994)

<a id="sym-863066"></a>

## FCEEditorEffectorMenuContext::GetStateEffectors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuContext.h, строка 32 · prototype

```
TSet<UCEEffectorComponent * > FCEEditorEffectorMenuContext::GetStateEffectors(bool bInState) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862995)

<a id="sym-863067"></a>

## FCEEditorEffectorMenuOptions::FCEEditorEffectorMenuOptions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuOptions.h, строка 11 · function

```
FCEEditorEffectorMenuOptions::FCEEditorEffectorMenuOptions()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-863068"></a>

## FCEEditorEffectorMenuOptions::FCEEditorEffectorMenuOptions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuOptions.h, строка 12 · prototype

```
FCEEditorEffectorMenuOptions::FCEEditorEffectorMenuOptions(const TSet<ECEEditorEffectorMenuType> & InMenus)
```

[Разбор связанной реализации](symbols-0863.md#sym-862996)

<a id="sym-863069"></a>

## FCEEditorEffectorMenuOptions::FCEEditorEffectorMenuOptions

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuOptions.h, строка 13 · function

```
FCEEditorEffectorMenuOptions::FCEEditorEffectorMenuOptions(const uint8 InMenus)
```

AST · строки 13–15

```
14 Инициализирует — : MenuTypes(InMenus)
15 Пустое тело функции.
```

<a id="sym-863070"></a>

## FCEEditorEffectorMenuOptions::CreateSubMenu

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuOptions.h, строка 17 · prototype

```
FCEEditorEffectorMenuOptions & FCEEditorEffectorMenuOptions::CreateSubMenu(bool bInCreateSubMenu)
```

[Разбор связанной реализации](symbols-0863.md#sym-862997)

<a id="sym-863071"></a>

## FCEEditorEffectorMenuOptions::UseTransact

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuOptions.h, строка 18 · prototype

```
FCEEditorEffectorMenuOptions & FCEEditorEffectorMenuOptions::UseTransact(bool bInUseTransact)
```

[Разбор связанной реализации](symbols-0863.md#sym-862998)

<a id="sym-863072"></a>

## FCEEditorEffectorMenuOptions::IsMenuType

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuOptions.h, строка 20 · prototype

```
bool FCEEditorEffectorMenuOptions::IsMenuType(ECEEditorEffectorMenuType InMenuType) const
```

[Разбор связанной реализации](symbols-0863.md#sym-862999)

<a id="sym-863073"></a>

## FCEEditorEffectorMenuOptions::ShouldTransact

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuOptions.h, строка 22 · function

```
bool FCEEditorEffectorMenuOptions::ShouldTransact() const
```

AST · строки 22–25

```
24 Возвращает bUseTransact
```

<a id="sym-863074"></a>

## FCEEditorEffectorMenuOptions::ShouldCreateSubMenu

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Effector/Menus/CEEditorEffectorMenuOptions.h, строка 27 · function

```
bool FCEEditorEffectorMenuOptions::ShouldCreateSubMenu() const
```

AST · строки 27–30

```
29 Возвращает bCreateSubMenu
```

<a id="sym-863075"></a>

## UCEEditorClonerSubsystem::UCEEditorClonerSubsystem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Subsystems/CEEditorClonerSubsystem.h, строка 21 · prototype

```
UCEEditorClonerSubsystem::UCEEditorClonerSubsystem()
```

[Разбор связанной реализации](symbols-0864.md#sym-863004)

<a id="sym-863076"></a>

## UCEEditorClonerSubsystem::Get

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Subsystems/CEEditorClonerSubsystem.h, строка 24 · prototype

```
UCEEditorClonerSubsystem * UCEEditorClonerSubsystem::Get()
```

[Разбор связанной реализации](symbols-0864.md#sym-863005)

Комментарий исходника

```
Get this subsystem instance
```

<a id="sym-863077"></a>

## UCEEditorClonerSubsystem::FillClonerMenu

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Subsystems/CEEditorClonerSubsystem.h, строка 27 · prototype

```
void UCEEditorClonerSubsystem::FillClonerMenu(UToolMenu * InMenu,const FCEEditorClonerMenuContext & InContext,const FCEEditorClonerMenuOptions & InOptions)
```

[Разбор связанной реализации](symbols-0864.md#sym-863006)

Комментарий исходника

```
Fills a menu based on context objects and menu options
```

<a id="sym-863078"></a>

## UCEEditorEffectorSubsystem::UCEEditorEffectorSubsystem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Subsystems/CEEditorEffectorSubsystem.h, строка 21 · prototype

```
UCEEditorEffectorSubsystem::UCEEditorEffectorSubsystem()
```

[Разбор связанной реализации](symbols-0864.md#sym-863007)

<a id="sym-863079"></a>

## UCEEditorEffectorSubsystem::Get

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Subsystems/CEEditorEffectorSubsystem.h, строка 24 · prototype

```
UCEEditorEffectorSubsystem * UCEEditorEffectorSubsystem::Get()
```

[Разбор связанной реализации](symbols-0864.md#sym-863008)

Комментарий исходника

```
Get this subsystem instance
```

<a id="sym-863080"></a>

## UCEEditorEffectorSubsystem::FillEffectorMenu

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/Public/Subsystems/CEEditorEffectorSubsystem.h, строка 27 · prototype

```
void UCEEditorEffectorSubsystem::FillEffectorMenu(UToolMenu * InMenu,const FCEEditorEffectorMenuContext & InContext,const FCEEditorEffectorMenuOptions & InOptions)
```

[Разбор связанной реализации](symbols-0864.md#sym-863009)

Комментарий исходника

```
Fills a menu based on context objects and menu options
```

<a id="sym-863081"></a>

## FCEMeshBuilder::HasAnyGeometry

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 37 · function

```
bool FCEMeshBuilder::HasAnyGeometry(UActorComponent * InComponent)
```

AST · строки 37–137

```
39 Если (!IsComponentSupported(InComponent))
41   Возвращает false
44 Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(InComponent))
46   Возвращает DynamicMeshComponent->GetDynamicMesh() && DynamicMeshComponent->GetDynamicMesh()->GetTriangleCount() > 0
50 Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InComponent))
52   Если (SkeletalMeshComponent->GetSkeletalMeshAsset())
54     Если (FSkeletalMeshRenderData* RenderData = SkeletalMeshComponent->GetSkeletalMeshRenderData())
56       Возвращает !RenderData->LODRenderData.IsEmpty() && RenderData->LODRenderData[0].GetNumVertices() > 0
60   Возвращает false
63 Если (const UBrushComponent* BrushComponent = Cast<UBrushComponent>(InComponent))
65   Возвращает BrushComponent->Brush && !BrushComponent->Brush->Verts.IsEmpty()
69 Если (UProceduralMeshComponent* ProceduralMeshComponent = Cast<UProceduralMeshComponent>(InComponent))
71   Цикл — for (int32 SectionIndex = 0; SectionIndex < ProceduralMeshComponent->GetNumSections(); SectionIndex++)
73     Если (const FProcMeshSection* Section = ProceduralMeshComponent->GetProcMeshSection(SectionIndex))
75       Если (Section->bSectionVisible && !Section->ProcVertexBuffer.IsEmpty() && !Section->ProcIndexBuffer.IsEmpty())
77         Возвращает true
82   Возвращает false
85 Если (const UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(InComponent))
87   Если (ISMComponent->GetStaticMesh() && ISMComponent->GetStaticMesh()->GetNumTriangles(/**LOD*/0) > 0)
89     Возвращает ISMComponent->GetNumInstances() > 0
92   Возвращает false
95 Если (const USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(InComponent))
97   Возвращает SplineMeshComponent->GetStaticMesh() && SplineMeshComponent->GetStaticMesh()->GetNumTriangles(/**LOD*/0) > 0
100 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InComponent))
102   Возвращает StaticMeshComponent->GetStaticMesh() && StaticMeshComponent->GetStaticMesh()->GetNumTriangles(/**LOD*/0) > 0
105 Если (const UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(InComponent))
107   Если (UNiagaraSystem* System = NiagaraComponent->GetAsset())
109     Если (System->GetActiveInstancesCount() > 0)
111       Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : System->GetEmitterHandles())
113         Если (const FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData())
115           Перебор — for (UNiagaraRendererProperties* EmitterRenderer : EmitterData->GetRenderers())
117             Если (UNiagaraMeshRendererProperties* MeshRenderer = Cast<UNiagaraMeshRendererProperties>(EmitterRenderer))
119               Перебор — for (const FNiagaraMeshRendererMeshProperties& MeshProperty : MeshRenderer->Meshes)
121                 Если (MeshProperty.Mesh && MeshProperty.Mesh->GetNumTriangles(/**LOD*/0) > 0)
123                   Возвращает true
133   Возвращает false
136 Возвращает false
```

<a id="sym-863082"></a>

## FCEMeshBuilder::FCEMeshBuilder

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 139 · function

```
FCEMeshBuilder::FCEMeshBuilder()
```

AST · строки 139–142

```
141 Записывает в OutputDynamicMesh значение NewObject<UDynamicMesh>()
```

<a id="sym-863083"></a>

## FCEMeshBuilder::GetMeshIndexes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 144 · function

```
TArray<uint32> FCEMeshBuilder::GetMeshIndexes() const
```

AST · строки 144–149

```
146 Объявляет — TArray<uint32> MeshIndexes;
147 Вызывает Meshes.GenerateKeyArray(MeshIndexes)
148 Возвращает MeshIndexes
```

<a id="sym-863084"></a>

## FCEMeshBuilder::IsActorSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 151 · function

```
bool FCEMeshBuilder::IsActorSupported(const AActor * InActor)
```

AST · строки 151–154

```
153 Возвращает InActor && InActor->FindComponentByClass<UPrimitiveComponent>()
```

<a id="sym-863085"></a>

## FCEMeshBuilder::IsComponentSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 156 · function

```
bool FCEMeshBuilder::IsComponentSupported(const UActorComponent * InComponent)
```

AST · строки 156–159

```
158 Возвращает InComponent && InComponent->IsA<UPrimitiveComponent>()
```

<a id="sym-863086"></a>

## FCEMeshBuilder::Reset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 161 · function

```
void FCEMeshBuilder::Reset()
```

AST · строки 161–166

```
163 Вызывает ClearOutputMesh()
164 Вызывает Meshes.Empty()
165 Вызывает MeshInstances.Empty()
```

<a id="sym-863087"></a>

## FCEMeshBuilder::AppendActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 168 · function

```
TArray<UPrimitiveComponent * > FCEMeshBuilder::AppendActor(const AActor * InActor,const FTransform & InSourceTransform,const FCEMeshBuilderAppendParams & InParams)
```

AST с фрагментами · строки 168–293

```
170 Объявляет — TArray<UPrimitiveComponent*> AppendPrimitiveComponents;
172 Если (!IsValid(InActor) || InParams.ComponentTypes == ECEMeshBuilderComponentType::None)
174   Возвращает AppendPrimitiveComponents
177 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
178 Вызывает InActor->GetComponents(PrimitiveComponents, /** IncludeChildrenActors */ false)
180 Вызывает AppendPrimitiveComponents.Reserve(PrimitiveComponents.Num())
182 Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
184   Если (!IsValid(PrimitiveComponent) #if WITH_EDITOR || PrimitiveComponent->IsVisualizationComponent() #endif || InParams.ExcludeComponents.Contains(PrimitiveComponent) )
191     Переходит к следующей итерации — continue;
194   Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(PrimitiveComponent))
196     Если (!EnumHasAnyFlags(InParams.ComponentTypes, ECEMeshBuilderComponentType::DynamicMeshComponent))
198       Переходит к следующей итерации — continue;
201     Если (AppendComponent(DynamicMeshComponent, InSourceTransform))
203       Вызывает AppendPrimitiveComponents.Add(PrimitiveComponent)
206   Иначе
206     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(PrimitiveComponent))
208       Если (!EnumHasAnyFlags(InParams.ComponentTypes, ECEMeshBuilderComponentType::SkeletalMeshComponent))
210         Переходит к следующей итерации — continue;
213       Если (AppendComponent(SkeletalMeshComponent, InSourceTransform))
215         Вызывает AppendPrimitiveComponents.Add(PrimitiveComponent)
218     Иначе
218       Если (UBrushComponent* BrushComponent = Cast<UBrushComponent>(PrimitiveComponent))
220         Если (!EnumHasAnyFlags(InParams.ComponentTypes, ECEMeshBuilderComponentType::BrushComponent))
222           Переходит к следующей итерации — continue;
225         Если (AppendComponent(BrushComponent, InSourceTransform))
227           Вызывает AppendPrimitiveComponents.Add(PrimitiveComponent)
230       Иначе
230         Если (UProceduralMeshComponent* ProceduralMeshComponent = Cast<UProceduralMeshComponent>(PrimitiveComponent))
232           Если (!EnumHasAnyFlags(InParams.ComponentTypes, ECEMeshBuilderComponentType::ProceduralMeshComponent))
234             Переходит к следующей итерации — continue;
237           Если (AppendComponent(ProceduralMeshComponent, InSourceTransform))
239             Вызывает AppendPrimitiveComponents.Add(PrimitiveComponent)
242         Иначе
242           Если (UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(PrimitiveComponent))
244             Если (!EnumHasAnyFlags(InParams.ComponentTypes, ECEMeshBuilderComponentType::InstancedStaticMeshComponent))
246               Переходит к следующей итерации — continue;
249             Если (AppendComponent(ISMComponent, InSourceTransform))
251               Вызывает AppendPrimitiveComponents.Add(PrimitiveComponent)
254           Иначе
254             Если (USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(PrimitiveComponent))
256               Если (!EnumHasAnyFlags(InParams.ComponentTypes, ECEMeshBuilderComponentType::SplineMeshComponent))
258                 Переходит к следующей итерации — continue;
261               Если (AppendComponent(SplineMeshComponent, InSourceTransform))
263                 Вызывает AppendPrimitiveComponents.Add(PrimitiveComponent)
266             Иначе
266               Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitiveComponent))
268                 Если (!EnumHasAnyFlags(InParams.ComponentTypes, ECEMeshBuilderComponentType::StaticMeshComponent))
270                   Переходит к следующей итерации — continue;
273                 Если (AppendComponent(StaticMeshComponent, InSourceTransform))
275                   Вызывает AppendPrimitiveComponents.Add(PrimitiveComponent)
278               Иначе
278                 Если (UNiagaraComponent* NiagaraComponent = Cast<UNiagaraComponent>(PrimitiveComponent))
280                   Если (!EnumHasAnyFlags(InParams.ComponentTypes, ECEMeshBuilderComponentType::NiagaraComponent))
282                     Переходит к следующей итерации — continue;
285                   Если (AppendComponent(NiagaraComponent, InSourceTransform))
287                     Вызывает AppendPrimitiveComponents.Add(PrimitiveComponent)
292 Возвращает AppendPrimitiveComponents
```

<a id="sym-863088"></a>

## FCEMeshBuilder::AppendMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 295 · function

```
bool FCEMeshBuilder::AppendMesh(const UDynamicMesh * InMesh,const TArray<TWeakObjectPtr<UMaterialInterface>> & InMaterials,const FTransform & InTransform)
```

AST · строки 295–312

```
297 Если (!IsValid(InMesh) || InMesh->GetTriangleCount() == 0)
299   Возвращает false
302 Возвращает !!AddMeshInstance(InMesh->GetUniqueID(), InTransform, InMaterials, [&InMesh](FDynamicMesh3& InCreateMesh)->bool { // Create a copy of the mesh InMesh->ProcessMesh([&InCreateMesh](const FDynamicMesh3& EditMesh) { InCreateMesh = EditMesh; }); return true; })
```

<a id="sym-863089"></a>

## FCEMeshBuilder::AppendMesh::__anonea47721e0102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 303 · function

```
bool FCEMeshBuilder::AppendMesh::__anonea47721e0102(FDynamicMesh3& InCreateMesh)
```

Лямбда AST · строки 303–311

```
302 Захват лямбды — [&InMesh]
305 Вызывает InMesh->ProcessMesh([&InCreateMesh](const FDynamicMesh3& EditMesh) { InCreateMesh = EditMesh; })
310 Возвращает true
```

<a id="sym-863090"></a>

## FCEMeshBuilder::AppendMesh::__anonea47721e0102::__anonea47721e0202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 306 · function

```
FCEMeshBuilder::AppendMesh::__anonea47721e0102::__anonea47721e0202(const FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [&InCreateMesh]
307 Записывает в InCreateMesh значение EditMesh
```

<a id="sym-863091"></a>

## FCEMeshBuilder::AppendMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 314 · function

```
bool FCEMeshBuilder::AppendMesh(UStaticMesh * InMesh,const TArray<TWeakObjectPtr<UMaterialInterface>> & InMaterials,const FTransform & InSourceTransform)
```

AST · строки 314–351

```
316 Если (!IsValid(InMesh) || InMesh->GetNumTriangles(/** LOD*/ 0) == 0)
318   Возвращает false
321 Возвращает !!AddMeshInstance(InMesh->GetUniqueID(), InSourceTransform, InMaterials, [this, &InMesh](FDynamicMesh3& InCreateMesh)->bool { // convert to dynamic mesh FGeometryScriptMeshReadLOD StaticMeshLOD; StaticMeshLOD.LODType = EGeometryScriptLODType::RenderData; FGeometryScriptCopyMeshFromAssetOptions OutputMeshOptions; OutputMeshOptions.bIgnoreRemoveDegenerates = false; OutputMeshOptions.bRequestTangents = false; OutputMeshOptions.bApplyBuildSettings = false; EGeometryScriptOutcomePins OutResult; UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMesh(InMesh, OutputDynamicMesh, OutputMeshOptions, StaticMeshLOD, OutResult); if (OutResult != EGeometryScriptOutcomePins::Success) { return false; } OutputDynamicMesh->EditMesh([this, &InCreateMesh](FDynamicMesh3& EditMesh) { InCreateMesh = MoveTemp(EditMesh); // replace by empty mesh FDynamicMesh3 EmptyMesh; EditMesh = MoveTemp(EmptyMesh); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, true); return true; })
```

<a id="sym-863092"></a>

## FCEMeshBuilder::AppendMesh::__anonea47721e0302

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 322 · function

```
bool FCEMeshBuilder::AppendMesh::__anonea47721e0302(FDynamicMesh3& InCreateMesh)
```

Лямбда AST · строки 322–350

```
321 Захват лямбды — [this, &InMesh]
324 Объявляет — FGeometryScriptMeshReadLOD StaticMeshLOD;
325 Записывает в StaticMeshLOD.LODType значение EGeometryScriptLODType::RenderData
327 Объявляет — FGeometryScriptCopyMeshFromAssetOptions OutputMeshOptions;
328 Записывает в OutputMeshOptions.bIgnoreRemoveDegenerates значение false
329 Записывает в OutputMeshOptions.bRequestTangents значение false
330 Записывает в OutputMeshOptions.bApplyBuildSettings значение false
332 Объявляет — EGeometryScriptOutcomePins OutResult;
333 Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromStaticMesh(InMesh, OutputDynamicMesh, OutputMeshOptions, StaticMeshLOD, OutResult)
335 Если (OutResult != EGeometryScriptOutcomePins::Success)
337   Возвращает false
340 Вызывает OutputDynamicMesh->EditMesh([this, &InCreateMesh](FDynamicMesh3& EditMesh) { InCreateMesh = MoveTemp(EditMesh); // replace by empty mesh FDynamicMesh3 EmptyMesh; EditMesh = MoveTemp(EmptyMesh); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, true)
349 Возвращает true
```

<a id="sym-863093"></a>

## FCEMeshBuilder::AppendMesh::__anonea47721e0302::__anonea47721e0402

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 341 · function

```
FCEMeshBuilder::AppendMesh::__anonea47721e0302::__anonea47721e0402(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 341–347

```
340 Захват лямбды — [this, &InCreateMesh]
342 Записывает в InCreateMesh значение MoveTemp(EditMesh)
345 Объявляет — FDynamicMesh3 EmptyMesh;
346 Записывает в EditMesh значение MoveTemp(EmptyMesh)
```

<a id="sym-863094"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 353 · function

```
bool FCEMeshBuilder::AppendComponent(const UStaticMeshComponent * InComponent,const FTransform & InSourceTransform)
```

AST · строки 353–376

```
355 Если (!IsValid(InComponent))
357   Возвращает false
360 Объявляет — UStaticMesh* StaticMesh = InComponent->GetStaticMesh();
362 Если (!IsValid(StaticMesh))
364   Возвращает false
367 Объявляет — const FTransform RelativeTransform = InComponent->GetComponentTransform().GetRelativeTransform(InSourceTransform);
369 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> Materials;
370 Вызывает Algo::Transform(InComponent->GetMaterials(), Materials, [](UMaterialInterface* InMaterial) { return InMaterial; })
375 Возвращает AppendMesh(StaticMesh, Materials, RelativeTransform)
```

<a id="sym-863095"></a>

## FCEMeshBuilder::AppendComponent::__anonea47721e0502

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 371 · function

```
FCEMeshBuilder::AppendComponent::__anonea47721e0502(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — []
372 Возвращает InMaterial
```

<a id="sym-863096"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 378 · function

```
bool FCEMeshBuilder::AppendComponent(UProceduralMeshComponent * InComponent,const FTransform & InSourceTransform)
```

AST · строки 378–490

```
380 Если (!IsValid(InComponent))
382   Возвращает false
385 Объявляет — const int32 SectionCount = InComponent->GetNumSections();
387 Если (SectionCount == 0)
389   Возвращает false
393 Объявляет — const FTransform RelativeTransform = InComponent->GetComponentTransform().GetRelativeTransform(InSourceTransform);
395 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> Materials;
396 Вызывает Algo::Transform(InComponent->GetMaterials(), Materials, [](UMaterialInterface* InMaterial) { return InMaterial; })
401 Объявляет — const uint32 MeshIndex = InComponent->GetUniqueID();
403 Возвращает !!AddMeshInstance(MeshIndex, RelativeTransform, Materials, [this, &InComponent, &SectionCount](FDynamicMesh3& InCreateMesh)->bool { InCreateMesh.EnableAttributes(); InCreateMesh.Attributes()->EnablePrimaryColors(); InCreateMesh.Attributes()->EnableMaterialID(); InCreateMesh.Attributes()->SetNumNormalLayers(1); InCreateMesh.Attributes()->SetNumUVLayers(1); InCreateMesh.Attributes()->SetNumPolygroupLayers(1); InCreateMesh.Attributes()->EnableTangents(); using namespace UE::Geometry; FDynamicMeshColorOverlay* ColorOverlay = InCreateMesh.Attributes()->PrimaryColors(); FDynamicMeshNormalOverlay* NormalOverlay = InCreateMesh.Attributes()->PrimaryNormals(); FDynamicMeshUVOverlay* UVOverlay = InCreateMesh.Attributes()->PrimaryUV(); FDynamicMeshMaterialAttribute* MaterialAttr = InCreateMesh.Attributes()->GetMaterialID(); FDynamicMeshPolygroupAttribute* GroupAttr = InCreateMesh.Attributes()->GetPolygroupLayer(0); FDynamicMeshNormalOverlay* TangentOverlay = InCreateMesh.Attributes()->PrimaryTangents(); for (int32 SectionIdx = 0; SectionIdx < SectionCount; SectionIdx++) { if (FProcMeshSection* Section = InComponent->GetProcMeshSection(SectionIdx)) { if (Section->bSectionVisible) { TArray<int32> VtxIds; TArray<int32> NormalIds; TArray<int32> ColorIds; TArray<int32> UVIds; TArray<int32> TaIds; // copy vertices data (position, normal, color, UV, tangent) for (FProcMeshVertex& SectionVertex : Section->ProcVertexBuffer) { int32 VId = InCreateMesh.AppendVertex(SectionVertex.Position); VtxIds.Add(VId); int32 NId = NormalOverlay->AppendElement(static_cast<FVector3f>(SectionVertex.Normal)); NormalIds.Add(NId); int32 CId = ColorOverlay->AppendElement(static_cast<FVector4f>(SectionVertex.Color)); ColorIds.Add(CId); int32 UVId = UVOverlay->AppendElement(static_cast<FVector2f>(SectionVertex.UV0)); UVIds.Add(UVId); int32 TaId = TangentOverlay->AppendElement(static_cast<FVector3f>(SectionVertex.Tangent.TangentX)); TaIds.Add(TaId); } // copy tris data if (Section->ProcIndexBuffer.Num() % 3 != 0) { continue; } for (int32 Idx = 0; Idx < Section->ProcIndexBuffer.Num(); Idx+=3) { int32 VIdx1 = Section->ProcIndexBuffer[Idx]; int32 VIdx2 = Section->ProcIndexBuffer[Idx + 1]; int32 VIdx3 = Section->ProcIndexBuffer[Idx + 2]; int32 VId1 = VtxIds[VIdx1]; int32 VId2 = VtxIds[VIdx2]; int32 VId3 = VtxIds[VIdx3]; int32 TId = InCreateMesh.AppendTriangle(VId1, VId2, VId3, SectionIdx); if (TId < 0) { continue; } NormalOverlay->SetTriangle(TId, FIndex3i(NormalIds[VIdx1], NormalIds[VIdx2], NormalIds[VIdx3]), true); ColorOverlay->SetTriangle(TId, FIndex3i(ColorIds[VIdx1], ColorIds[VIdx2], ColorIds[VIdx3]), true); UVOverlay->SetTriangle(TId, FIndex3i(UVIds[VIdx1], UVIds[VIdx2], UVIds[VIdx3]), true); TangentOverlay->SetTriangle(TId, FIndex3i(TaIds[VIdx1], TaIds[VIdx2], TaIds[VIdx3]), true); MaterialAttr->SetValue(TId, SectionIdx); GroupAttr->SetValue(TId, SectionIdx); } } } } return true; })
```

<a id="sym-863097"></a>

## FCEMeshBuilder::AppendComponent::__anonea47721e0602

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 397 · function

```
FCEMeshBuilder::AppendComponent::__anonea47721e0602(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 397–399

```
396 Захват лямбды — []
398 Возвращает InMaterial
```

<a id="sym-863098"></a>

## FCEMeshBuilder::AppendComponent::__anonea47721e0702

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 404 · function

```
bool FCEMeshBuilder::AppendComponent::__anonea47721e0702(FDynamicMesh3& InCreateMesh)
```

Лямбда AST · строки 404–489

```
403 Захват лямбды — [this, &InComponent, &SectionCount]
405 Вызывает InCreateMesh.EnableAttributes()
406 Вызывает InCreateMesh.Attributes()->EnablePrimaryColors()
407 Вызывает InCreateMesh.Attributes()->EnableMaterialID()
408 Вызывает InCreateMesh.Attributes()->SetNumNormalLayers(1)
409 Вызывает InCreateMesh.Attributes()->SetNumUVLayers(1)
410 Вызывает InCreateMesh.Attributes()->SetNumPolygroupLayers(1)
411 Вызывает InCreateMesh.Attributes()->EnableTangents()
413 Объявляет — using namespace UE::Geometry;
415 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = InCreateMesh.Attributes()->PrimaryColors();
416 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = InCreateMesh.Attributes()->PrimaryNormals();
417 Объявляет — FDynamicMeshUVOverlay* UVOverlay = InCreateMesh.Attributes()->PrimaryUV();
418 Объявляет — FDynamicMeshMaterialAttribute* MaterialAttr = InCreateMesh.Attributes()->GetMaterialID();
419 Объявляет — FDynamicMeshPolygroupAttribute* GroupAttr = InCreateMesh.Attributes()->GetPolygroupLayer(0);
420 Объявляет — FDynamicMeshNormalOverlay* TangentOverlay = InCreateMesh.Attributes()->PrimaryTangents();
422 Цикл — for (int32 SectionIdx = 0; SectionIdx < SectionCount; SectionIdx++)
424   Если (FProcMeshSection* Section = InComponent->GetProcMeshSection(SectionIdx))
426     Если (Section->bSectionVisible)
428       Объявляет — TArray<int32> VtxIds;
429       Объявляет — TArray<int32> NormalIds;
430       Объявляет — TArray<int32> ColorIds;
431       Объявляет — TArray<int32> UVIds;
432       Объявляет — TArray<int32> TaIds;
435       Перебор — for (FProcMeshVertex& SectionVertex : Section->ProcVertexBuffer)
437         Объявляет — int32 VId = InCreateMesh.AppendVertex(SectionVertex.Position);
438         Вызывает VtxIds.Add(VId)
440         Объявляет — int32 NId = NormalOverlay->AppendElement(static_cast<FVector3f>(SectionVertex.Normal));
441         Вызывает NormalIds.Add(NId)
443         Объявляет — int32 CId = ColorOverlay->AppendElement(static_cast<FVector4f>(SectionVertex.Color));
444         Вызывает ColorIds.Add(CId)
446         Объявляет — int32 UVId = UVOverlay->AppendElement(static_cast<FVector2f>(SectionVertex.UV0));
447         Вызывает UVIds.Add(UVId)
449         Объявляет — int32 TaId = TangentOverlay->AppendElement(static_cast<FVector3f>(SectionVertex.Tangent.TangentX));
450         Вызывает TaIds.Add(TaId)
454       Если (Section->ProcIndexBuffer.Num() % 3 != 0)
456         Переходит к следующей итерации — continue;
459       Цикл — for (int32 Idx = 0; Idx < Section->ProcIndexBuffer.Num(); Idx+=3)
461         Объявляет — int32 VIdx1 = Section->ProcIndexBuffer[Idx];
462         Объявляет — int32 VIdx2 = Section->ProcIndexBuffer[Idx + 1];
463         Объявляет — int32 VIdx3 = Section->ProcIndexBuffer[Idx + 2];
465         Объявляет — int32 VId1 = VtxIds[VIdx1];
466         Объявляет — int32 VId2 = VtxIds[VIdx2];
467         Объявляет — int32 VId3 = VtxIds[VIdx3];
469         Объявляет — int32 TId = InCreateMesh.AppendTriangle(VId1, VId2, VId3, SectionIdx);
471         Если (TId < 0)
473           Переходит к следующей итерации — continue;
476         Вызывает NormalOverlay->SetTriangle(TId, FIndex3i(NormalIds[VIdx1], NormalIds[VIdx2], NormalIds[VIdx3]), true)
477         Вызывает ColorOverlay->SetTriangle(TId, FIndex3i(ColorIds[VIdx1], ColorIds[VIdx2], ColorIds[VIdx3]), true)
478         Вызывает UVOverlay->SetTriangle(TId, FIndex3i(UVIds[VIdx1], UVIds[VIdx2], UVIds[VIdx3]), true)
479         Вызывает TangentOverlay->SetTriangle(TId, FIndex3i(TaIds[VIdx1], TaIds[VIdx2], TaIds[VIdx3]), true)
481         Вызывает MaterialAttr->SetValue(TId, SectionIdx)
482         Вызывает GroupAttr->SetValue(TId, SectionIdx)
488 Возвращает true
```

<a id="sym-863099"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 492 · function

```
bool FCEMeshBuilder::AppendComponent(UBrushComponent * InComponent,const FTransform & InSourceTransform)
```

Возвращает результат AppendPrimitiveComponent с аргументами nullptr, InComponent, InSourceTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает AppendPrimitiveComponent(nullptr, InComponent, InSourceTransform)
```

<a id="sym-863100"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 497 · function

```
bool FCEMeshBuilder::AppendComponent(const USkeletalMeshComponent * InComponent,const FTransform & InSourceTransform)
```

AST · строки 497–550

```
499 Если (!IsValid(InComponent))
501   Возвращает false
504 Объявляет — USkeletalMesh* SkeletalMesh = InComponent->GetSkeletalMeshAsset();
506 Если (!IsValid(SkeletalMesh))
508   Возвращает false
512 Объявляет — const FTransform RelativeTransform = InComponent->GetComponentTransform().GetRelativeTransform(InSourceTransform);
514 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> Materials;
515 Вызывает Algo::Transform(InComponent->GetMaterials(), Materials, [](UMaterialInterface* InMaterial) { return InMaterial; })
520 Возвращает !!AddMeshInstance(SkeletalMesh->GetUniqueID(), RelativeTransform, Materials, [this, &SkeletalMesh](FDynamicMesh3& InCreateMesh)->bool { // convert to dynamic mesh FGeometryScriptMeshReadLOD SkeletalMeshLOD; SkeletalMeshLOD.LODType = EGeometryScriptLODType::SourceModel; FGeometryScriptCopyMeshFromAssetOptions OutputMeshOptions; OutputMeshOptions.bIgnoreRemoveDegenerates = false; OutputMeshOptions.bRequestTangents = false; OutputMeshOptions.bApplyBuildSettings = false; EGeometryScriptOutcomePins OutResult; UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromSkeletalMesh(SkeletalMesh, OutputDynamicMesh, OutputMeshOptions, SkeletalMeshLOD, OutResult); if (OutResult != EGeometryScriptOutcomePins::Success) { return false; } OutputDynamicMesh->EditMesh([&InCreateMesh](FDynamicMesh3& EditMesh) { InCreateMesh = MoveTemp(EditMesh); // replace by empty mesh for next usage FDynamicMesh3 EmptyMesh; EditMesh = MoveTemp(EmptyMesh); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, /** bDeferChanges */true); return true; })
```

<a id="sym-863101"></a>

## FCEMeshBuilder::AppendComponent::__anonea47721e0802

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 516 · function

```
FCEMeshBuilder::AppendComponent::__anonea47721e0802(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 516–518

```
515 Захват лямбды — []
517 Возвращает InMaterial
```

<a id="sym-863102"></a>

## FCEMeshBuilder::AppendComponent::__anonea47721e0902

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 521 · function

```
bool FCEMeshBuilder::AppendComponent::__anonea47721e0902(FDynamicMesh3& InCreateMesh)
```

Лямбда AST · строки 521–549

```
520 Захват лямбды — [this, &SkeletalMesh]
523 Объявляет — FGeometryScriptMeshReadLOD SkeletalMeshLOD;
524 Записывает в SkeletalMeshLOD.LODType значение EGeometryScriptLODType::SourceModel
526 Объявляет — FGeometryScriptCopyMeshFromAssetOptions OutputMeshOptions;
527 Записывает в OutputMeshOptions.bIgnoreRemoveDegenerates значение false
528 Записывает в OutputMeshOptions.bRequestTangents значение false
529 Записывает в OutputMeshOptions.bApplyBuildSettings значение false
531 Объявляет — EGeometryScriptOutcomePins OutResult;
532 Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshFromSkeletalMesh(SkeletalMesh, OutputDynamicMesh, OutputMeshOptions, SkeletalMeshLOD, OutResult)
534 Если (OutResult != EGeometryScriptOutcomePins::Success)
536   Возвращает false
539 Вызывает OutputDynamicMesh->EditMesh([&InCreateMesh](FDynamicMesh3& EditMesh) { InCreateMesh = MoveTemp(EditMesh); // replace by empty mesh for next usage FDynamicMesh3 EmptyMesh; EditMesh = MoveTemp(EmptyMesh); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, /** bDeferChanges */true)
548 Возвращает true
```

<a id="sym-863103"></a>

## FCEMeshBuilder::AppendComponent::__anonea47721e0902::__anonea47721e0a02

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 540 · function

```
FCEMeshBuilder::AppendComponent::__anonea47721e0902::__anonea47721e0a02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 540–546

```
539 Захват лямбды — [&InCreateMesh]
541 Записывает в InCreateMesh значение MoveTemp(EditMesh)
544 Объявляет — FDynamicMesh3 EmptyMesh;
545 Записывает в EditMesh значение MoveTemp(EmptyMesh)
```

<a id="sym-863104"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 552 · function

```
bool FCEMeshBuilder::AppendComponent(UDynamicMeshComponent * InComponent,const FTransform & InSourceTransform)
```

AST · строки 552–577

```
554 Если (!IsValid(InComponent))
556   Возвращает false
559 Объявляет — const UDynamicMesh* DynamicMesh = InComponent->GetDynamicMesh();
561 Если (!IsValid(DynamicMesh) || DynamicMesh->GetTriangleCount() == 0)
563   Возвращает false
567 Объявляет — const FTransform RelativeTransform = InComponent->GetComponentTransform().GetRelativeTransform(InSourceTransform);
570 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> Materials;
571 Вызывает Algo::Transform(InComponent->GetMaterials(), Materials, [](UMaterialInterface* InMaterial) { return InMaterial; })
576 Возвращает AppendMesh(DynamicMesh, Materials, RelativeTransform)
```

<a id="sym-863105"></a>

## FCEMeshBuilder::AppendComponent::__anonea47721e0b02

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 572 · function

```
FCEMeshBuilder::AppendComponent::__anonea47721e0b02(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 572–574

```
571 Захват лямбды — []
573 Возвращает InMaterial
```

<a id="sym-863106"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 579 · function

```
bool FCEMeshBuilder::AppendComponent(UInstancedStaticMeshComponent * InComponent,const FTransform & InSourceTransform)
```

AST · строки 579–587

```
581 Если (!IsValid(InComponent) || !IsValid(InComponent->GetStaticMesh()))
583   Возвращает false
586 Возвращает AppendPrimitiveComponent(nullptr, InComponent, InSourceTransform)
```

<a id="sym-863107"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 589 · function

```
bool FCEMeshBuilder::AppendComponent(USplineMeshComponent * InComponent,const FTransform & InSourceTransform)
```

AST · строки 589–597

```
591 Если (!IsValid(InComponent) || !IsValid(InComponent->GetStaticMesh()))
593   Возвращает false
596 Возвращает AppendPrimitiveComponent(nullptr, InComponent, InSourceTransform)
```

<a id="sym-863108"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 599 · function

```
bool FCEMeshBuilder::AppendComponent(UNiagaraComponent * InComponent,const FTransform & InSourceTransform)
```

AST · строки 599–747

```
601 Если (!IsValid(InComponent))
603   Возвращает false
606 Объявляет — UNiagaraSystem* System = InComponent->GetAsset();
608 Если (!IsValid(System))
610   Возвращает false
613 Операция — struct FNiagaraSimCacheEmitterData { TArray<UNiagaraMeshRendererProperties*> MeshRenderers; TArray<FVector> ParticlePositions; TArray<FQuat> ParticleRotations; TArray<FVector> ParticleScales; TArray<int32> ParticleMeshIndexes; }
622 Объявляет — TMap<FName, FNiagaraSimCacheEmitterData> EmittersData;
625 Объявляет — FNiagaraSimCacheCreateParameters Params;
626 Записывает в Params.AttributeCaptureMode значение ENiagaraSimCacheAttributeCaptureMode::ExplicitAttributes
627 Записывает в Params.bAllowDataInterfaceCaching значение false
629 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : System->GetEmitterHandles())
631   Объявляет — const FString EmitterName = EmitterHandle.GetUniqueInstanceName();
633   Вызывает Params.ExplicitCaptureAttributes.Add(FName(EmitterName + TEXT(".Particles.Position")))
634   Вызывает Params.ExplicitCaptureAttributes.Add(FName(EmitterName + TEXT(".Particles.MeshOrientation")))
635   Вызывает Params.ExplicitCaptureAttributes.Add(FName(EmitterName + TEXT(".Particles.Scale")))
636   Вызывает Params.ExplicitCaptureAttributes.Add(FName(EmitterName + TEXT(".Particles.MeshIndex")))
638   Если (const FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData())
640     Перебор — for (UNiagaraRendererProperties* EmitterRenderer : EmitterData->GetRenderers())
642       Если (UNiagaraMeshRendererProperties* MeshRenderer = Cast<UNiagaraMeshRendererProperties>(EmitterRenderer))
644         Объявляет — FNiagaraSimCacheEmitterData& CacheEmitterData = EmittersData.FindOrAdd(FName(EmitterName));
645         Вызывает CacheEmitterData.MeshRenderers.Add(MeshRenderer)
651 Если (EmittersData.IsEmpty())
653   Возвращает false
656 Объявляет — UNiagaraSimCache* SimCache = UNiagaraSimCacheFunctionLibrary::CreateNiagaraSimCache(InComponent);
658 Если (!IsValid(SimCache))
660   Возвращает false
663 Объявляет — const bool bSuccess = UNiagaraSimCacheFunctionLibrary::CaptureNiagaraSimCacheImmediate(SimCache, Params, InComponent, SimCache, /** AdvanceSim */ false);
665 Если (!bSuccess)
667   Возвращает false
670 Перебор — for (const FNiagaraEmitterHandle& Handle : System->GetEmitterHandles())
672   Объявляет — constexpr int32 FrameIndex = 0;
673   Объявляет — constexpr bool bLocalToWorld = false;
674   Объявляет — const FName EmitterName(Handle.GetUniqueInstanceName());
676   Объявляет — FNiagaraSimCacheEmitterData& CacheEmitterData = EmittersData.FindChecked(EmitterName);
678   Вызывает SimCache->ReadPositionAttribute(CacheEmitterData.ParticlePositions, TEXT("Position"), EmitterName, bLocalToWorld, FrameIndex)
679   Вызывает SimCache->ReadQuatAttribute(CacheEmitterData.ParticleRotations, TEXT("MeshOrientation"), EmitterName, bLocalToWorld, FrameIndex)
680   Вызывает SimCache->ReadVectorAttribute(CacheEmitterData.ParticleScales, TEXT("Scale"), EmitterName, FrameIndex)
681   Вызывает SimCache->ReadIntAttribute(CacheEmitterData.ParticleMeshIndexes, TEXT("MeshIndex"), EmitterName, FrameIndex)
683   Если (!(CacheEmitterData.ParticlePositions.Num() == CacheEmitterData.ParticleRotations.Num() && CacheEmitterData.ParticleRotations.Num() == CacheEmitterData.ParticleScales.Num() && CacheEmitterData.ParticleScales.Num() == CacheEmitterData.ParticleMeshIndexes.Num()))
687     Возвращает false
691 Объявляет — const FTransform RelativeTransform = InComponent->GetComponentTransform().GetRelativeTransform(InSourceTransform);
693 Объявляет — bool bResult = false;
695 Перебор — for (const TPair<FName, FNiagaraSimCacheEmitterData>& CacheEmitterDataPair : EmittersData)
697   Объявляет — const FNiagaraSimCacheEmitterData& CacheEmitterData = CacheEmitterDataPair.Value;
699   Цикл — for (int32 Index = 0; Index < CacheEmitterData.ParticlePositions.Num(); Index++)
701     Объявляет — const FVector& ParticlePosition = CacheEmitterData.ParticlePositions[Index];
702     Объявляет — const FVector& ParticleScale = CacheEmitterData.ParticleScales[Index];
703     Объявляет — const FQuat& ParticleRotation = CacheEmitterData.ParticleRotations[Index];
704     Объявляет — const int32& ParticleMeshIndex = CacheEmitterData.ParticleMeshIndexes[Index];
706     Объявляет — FTransform ParticleTransform(ParticleRotation, ParticlePosition, ParticleScale);
708     Если (ParticleMeshIndex >= 0)
710       Перебор — for (UNiagaraMeshRendererProperties* MeshRenderer : CacheEmitterData.MeshRenderers)
712         Если (!IsValid(MeshRenderer))
714           Переходит к следующей итерации — continue;
717         Если (!MeshRenderer->Meshes.IsValidIndex(ParticleMeshIndex))
719           Переходит к следующей итерации — continue;
722         Объявляет — FNiagaraMeshRendererMeshProperties& Mesh = MeshRenderer->Meshes[ParticleMeshIndex];
723         Если (!IsValid(Mesh.Mesh))
725           Переходит к следующей итерации — continue;
728         Объявляет — FTransform MeshTransform(Mesh.Rotation.Quaternion(), Mesh.PivotOffset, Mesh.Scale);
729         Вызывает MeshTransform.Accumulate(ParticleTransform)
730         Вызывает MeshTransform.Accumulate(RelativeTransform)
732         Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> Materials;
733         Цикл — for (int32 SectionIndex = 0; SectionIndex < Mesh.Mesh->GetNumSections(0); SectionIndex++)
735           Вызывает Materials.Add(Mesh.Mesh->GetMaterial(SectionIndex))
738         Обновляет bResult операцией |= с AppendMesh(Mesh.Mesh, Materials, MeshTransform)
744 Вызывает SimCache->MarkAsGarbage()
746 Возвращает bResult
```

<a id="sym-863109"></a>

## FCEMeshBuilder::BuildDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 749 · function

```
bool FCEMeshBuilder::BuildDynamicMesh(UDynamicMesh * OutMesh,TArray<TWeakObjectPtr<UMaterialInterface>> & OutMaterials,const FCEMeshBuilderParams & InParams)
```

AST · строки 749–847

```
751 Если (!IsValid(OutMesh))
753   Возвращает false
756 Вызывает OutMaterials.Empty()
758 Объявляет — const bool bDeferMeshChangeEvents = !InParams.bNotifyMeshChangeEvents;
761 Вызывает OutMesh->EditMesh([this, &OutMaterials, &InParams](FDynamicMesh3& InMergedMesh) { using namespace UE::Geometry; InMergedMesh.Clear(); InMergedMesh.EnableAttributes(); InMergedMesh.Attributes()->SetNumNormalLayers(1); FDynamicMeshEditor Editor(&InMergedMesh); FGeometryScriptAppendMeshOptions AppendOptions; AppendOptions.CombineMode = EGeometryScriptCombineAttributesMode::EnableAllMatching; int32 MaterialCount = 0; // Mesh index to material forward map to merge same meshes materials into same slot TMap<uint32, TMap<int32, int32>> MeshToMaterialMap; // Convert meshes for (const FCEMeshInstance& MeshInstance : MeshInstances) { if (!Meshes.Contains(MeshInstance.MeshIndex)) { continue; } FDynamicMesh3& Mesh = Meshes[MeshInstance.MeshIndex]; if (Mesh.TriangleCount() == 0) { continue; } // Apply transform FDynamicMesh3 ConvertedMesh = Mesh; MeshTransforms::ApplyTransform(ConvertedMesh, MeshInstance.MeshData.Transform); // Get materials if (!InParams.bMergeMaterials || !MeshToMaterialMap.Contains(MeshInstance.MeshIndex)) { OutMaterials.Append(MeshInstance.MeshData.MeshMaterials); } // Enable matching attributes & append mesh FMeshIndexMappings TmpMappings; AppendOptions.UpdateAttributesForCombineMode(InMergedMesh, ConvertedMesh); Editor.AppendMesh(&ConvertedMesh, TmpMappings); // Fix triangles materials linking if (ConvertedMesh.HasAttributes() && ConvertedMesh.Attributes()->HasMaterialID()) { const FDynamicMeshMaterialAttribute* FromMaterialIDAttrib = ConvertedMesh.Attributes()->GetMaterialID(); FDynamicMeshMaterialAttribute* ToMaterialIDAttrib = InMergedMesh.Attributes()->GetMaterialID(); TMap<int32, int32>& MaterialMap = MeshToMaterialMap.FindOrAdd(MeshInstance.MeshIndex); for (const TPair<int32, int32>& FromToTId : TmpMappings.GetTriangleMap().GetForwardMap()) { const int32 FromMatId = FromMaterialIDAttrib->GetValue(FromToTId.Key); int32 ToMatId = FromMatId + MaterialCount; // used to merge materials for same mesh index if (const int32* MatId = MaterialMap.Find(FromMatId)) { ToMatId = *MatId; } MaterialMap.Add(FromMatId, ToMatId); ToMaterialIDAttrib->SetNewValue(FromToTId.Value, ToMatId); } MaterialCount += MaterialMap.Num(); if (!InParams.bMergeMaterials) { MaterialMap.Empty(); } } } if (InMergedMesh.TriangleCount() > 0) { // Merge shared edges FMergeCoincidentMeshEdges WeldOp(&InMergedMesh); WeldOp.Apply(); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, bDeferMeshChangeEvents)
846 Возвращает true
```

<a id="sym-863110"></a>

## FCEMeshBuilder::BuildDynamicMesh::__anonea47721e0c02

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 762 · function

```
FCEMeshBuilder::BuildDynamicMesh::__anonea47721e0c02(FDynamicMesh3& InMergedMesh)
```

Лямбда AST · строки 762–844

```
761 Захват лямбды — [this, &OutMaterials, &InParams]
763 Объявляет — using namespace UE::Geometry;
765 Вызывает InMergedMesh.Clear()
766 Вызывает InMergedMesh.EnableAttributes()
767 Вызывает InMergedMesh.Attributes()->SetNumNormalLayers(1)
769 Объявляет — FDynamicMeshEditor Editor(&InMergedMesh);
770 Объявляет — FGeometryScriptAppendMeshOptions AppendOptions;
771 Записывает в AppendOptions.CombineMode значение EGeometryScriptCombineAttributesMode::EnableAllMatching
772 Объявляет — int32 MaterialCount = 0;
775 Объявляет — TMap<uint32, TMap<int32, int32>> MeshToMaterialMap;
778 Перебор — for (const FCEMeshInstance& MeshInstance : MeshInstances)
780   Если (!Meshes.Contains(MeshInstance.MeshIndex))
782     Переходит к следующей итерации — continue;
785   Объявляет — FDynamicMesh3& Mesh = Meshes[MeshInstance.MeshIndex];
787   Если (Mesh.TriangleCount() == 0)
789     Переходит к следующей итерации — continue;
793   Объявляет — FDynamicMesh3 ConvertedMesh = Mesh;
794   Вызывает MeshTransforms::ApplyTransform(ConvertedMesh, MeshInstance.MeshData.Transform)
797   Если (!InParams.bMergeMaterials || !MeshToMaterialMap.Contains(MeshInstance.MeshIndex))
799     Вызывает OutMaterials.Append(MeshInstance.MeshData.MeshMaterials)
803   Объявляет — FMeshIndexMappings TmpMappings;
804   Вызывает AppendOptions.UpdateAttributesForCombineMode(InMergedMesh, ConvertedMesh)
805   Вызывает Editor.AppendMesh(&ConvertedMesh, TmpMappings)
808   Если (ConvertedMesh.HasAttributes() && ConvertedMesh.Attributes()->HasMaterialID())
810     Объявляет — const FDynamicMeshMaterialAttribute* FromMaterialIDAttrib = ConvertedMesh.Attributes()->GetMaterialID();
811     Объявляет — FDynamicMeshMaterialAttribute* ToMaterialIDAttrib = InMergedMesh.Attributes()->GetMaterialID();
813     Объявляет — TMap<int32, int32>& MaterialMap = MeshToMaterialMap.FindOrAdd(MeshInstance.MeshIndex);
814     Перебор — for (const TPair<int32, int32>& FromToTId : TmpMappings.GetTriangleMap().GetForwardMap())
816       Объявляет — const int32 FromMatId = FromMaterialIDAttrib->GetValue(FromToTId.Key);
817       Объявляет — int32 ToMatId = FromMatId + MaterialCount;
820       Если (const int32* MatId = MaterialMap.Find(FromMatId))
822         Записывает в ToMatId значение *MatId
825       Вызывает MaterialMap.Add(FromMatId, ToMatId)
826       Вызывает ToMaterialIDAttrib->SetNewValue(FromToTId.Value, ToMatId)
829     Обновляет MaterialCount операцией += с MaterialMap.Num()
831     Если (!InParams.bMergeMaterials)
833       Вызывает MaterialMap.Empty()
838 Если (InMergedMesh.TriangleCount() > 0)
841   Объявляет — FMergeCoincidentMeshEdges WeldOp(&InMergedMesh);
842   Вызывает WeldOp.Apply()
```

<a id="sym-863111"></a>

## FCEMeshBuilder::BuildStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 849 · function

```
bool FCEMeshBuilder::BuildStaticMesh(UStaticMesh * OutMesh,TArray<TWeakObjectPtr<UMaterialInterface>> & OutMaterials,const FCEMeshBuilderParams & InParams)
```

AST · строки 849–864

```
851 Если (!IsValid(OutMesh))
853   Возвращает false
856 Вызывает ClearOutputMesh()
858 Если (!BuildDynamicMesh(OutputDynamicMesh, OutMaterials, InParams))
860   Возвращает false
863 Возвращает DynamicMeshToStaticMesh(OutputDynamicMesh, OutMesh, OutMaterials)
```

<a id="sym-863112"></a>

## FCEMeshBuilder::BuildStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 866 · function

```
bool FCEMeshBuilder::BuildStaticMesh(int32 InInstanceIndex,UStaticMesh * OutMesh,FCEMeshInstanceData & OutMeshInstance)
```

AST · строки 866–895

```
868 Если (!IsValid(OutMesh) || !MeshInstances.IsValidIndex(InInstanceIndex))
870   Возвращает false
873 Объявляет — FCEMeshInstance& MeshInstance = MeshInstances[InInstanceIndex];
875 Если (!Meshes.Contains(MeshInstance.MeshIndex))
877   Возвращает false
880 Объявляет — FDynamicMesh3& Mesh = Meshes[MeshInstance.MeshIndex];
882 Если (Mesh.TriangleCount() == 0)
884   Возвращает false
887 Вызывает OutMeshInstance.MeshMaterials.Empty(MeshInstance.MeshData.MeshMaterials.Num())
888 Вызывает OutMeshInstance.MeshMaterials.Append(MeshInstance.MeshData.MeshMaterials)
890 Записывает в OutMeshInstance.Transform значение MeshInstance.MeshData.Transform
892 Вызывает OutputDynamicMesh->SetMesh(Mesh)
894 Возвращает DynamicMeshToStaticMesh(OutputDynamicMesh, OutMesh, OutMeshInstance.MeshMaterials)
```

<a id="sym-863113"></a>

## FCEMeshBuilder::BuildDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 897 · function

```
bool FCEMeshBuilder::BuildDynamicMesh(int32 InInstanceIndex,UDynamicMesh * OutMesh,FCEMeshInstanceData & OutMeshInstance)
```

AST · строки 897–926

```
899 Если (!IsValid(OutMesh) || !MeshInstances.IsValidIndex(InInstanceIndex))
901   Возвращает false
904 Объявляет — FCEMeshInstance& MeshInstance = MeshInstances[InInstanceIndex];
906 Если (!Meshes.Contains(MeshInstance.MeshIndex))
908   Возвращает false
911 Объявляет — FDynamicMesh3& Mesh = Meshes[MeshInstance.MeshIndex];
913 Если (Mesh.TriangleCount() == 0)
915   Возвращает false
918 Вызывает OutMeshInstance.MeshMaterials.Empty(MeshInstance.MeshData.MeshMaterials.Num())
919 Вызывает OutMeshInstance.MeshMaterials.Append(MeshInstance.MeshData.MeshMaterials)
921 Записывает в OutMeshInstance.Transform значение MeshInstance.MeshData.Transform
923 Вызывает OutMesh->SetMesh(Mesh)
925 Возвращает true
```

<a id="sym-863114"></a>

## FCEMeshBuilder::BuildStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 928 · function

```
bool FCEMeshBuilder::BuildStaticMesh(uint32 InMeshIndex,UStaticMesh * OutMesh,TArray<FCEMeshInstanceData> & OutMeshInstances)
```

AST · строки 928–954

```
930 Объявляет — const FDynamicMesh3* Mesh = Meshes.Find(InMeshIndex);
932 Если (!IsValid(OutMesh) || !Mesh)
934   Возвращает false
937 Вызывает OutMeshInstances.Empty(MeshInstances.Num())
938 Перебор — for (const FCEMeshInstance& MeshInstance : MeshInstances)
940   Если (MeshInstance.MeshIndex == InMeshIndex)
942     Вызывает OutMeshInstances.Add(MeshInstance.MeshData)
946 Если (OutMeshInstances.IsEmpty())
948   Возвращает false
951 Вызывает OutputDynamicMesh->SetMesh(*Mesh)
953 Возвращает DynamicMeshToStaticMesh(OutputDynamicMesh, OutMesh, OutMeshInstances[0].MeshMaterials)
```

<a id="sym-863115"></a>

## FCEMeshBuilder::BuildDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 956 · function

```
bool FCEMeshBuilder::BuildDynamicMesh(uint32 InMeshIndex,UDynamicMesh * OutMesh,TArray<FCEMeshInstanceData> & OutMeshInstances)
```

AST · строки 956–982

```
958 Объявляет — const FDynamicMesh3* Mesh = Meshes.Find(InMeshIndex);
960 Если (!IsValid(OutMesh) || !Mesh)
962   Возвращает false
965 Вызывает OutMeshInstances.Empty(MeshInstances.Num())
966 Перебор — for (const FCEMeshInstance& MeshInstance : MeshInstances)
968   Если (MeshInstance.MeshIndex == InMeshIndex)
970     Вызывает OutMeshInstances.Add(MeshInstance.MeshData)
974 Если (OutMeshInstances.IsEmpty())
976   Возвращает false
979 Вызывает OutMesh->SetMesh(*Mesh)
981 Возвращает true
```

<a id="sym-863116"></a>

## FCEMeshBuilder::AppendPrimitiveComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 984 · function

```
bool FCEMeshBuilder::AppendPrimitiveComponent(const UObject * InMeshObject,UPrimitiveComponent * InComponent,const FTransform & InSourceTransform)
```

AST · строки 984–1030

```
986 Если (!IsValid(InComponent))
988   Возвращает false
992 Объявляет — const FTransform RelativeTransform = InComponent->GetComponentTransform().GetRelativeTransform(InSourceTransform);
995 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> Materials;
996 Вызывает Materials.Reserve(InComponent->GetNumMaterials())
997 Цикл — for (int32 Index = 0; Index < InComponent->GetNumMaterials(); Index++)
999   Вызывает Materials.Add(InComponent->GetMaterial(Index))
1003 Объявляет — const uint32 MeshIndex = InMeshObject ? InMeshObject->GetUniqueID() : InComponent->GetUniqueID();
1005 Возвращает !!AddMeshInstance(MeshIndex, RelativeTransform, Materials, [this, &InComponent](FDynamicMesh3& InCreateMesh)->bool { constexpr FGeometryScriptCopyMeshFromComponentOptions Options; FTransform LocalToWorld = FTransform::Identity; // convert to dynamic mesh EGeometryScriptOutcomePins OutResult; UGeometryScriptLibrary_SceneUtilityFunctions::CopyMeshFromComponent(InComponent, OutputDynamicMesh, Options, false, LocalToWorld, OutResult); if (OutResult != EGeometryScriptOutcomePins::Success) { return false; } OutputDynamicMesh->EditMesh([&InCreateMesh](FDynamicMesh3& EditMesh) { InCreateMesh = MoveTemp(EditMesh); // replace by empty mesh FDynamicMesh3 EmptyMesh; EditMesh = MoveTemp(EmptyMesh); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, /** bDeferChange */true); return true; })
```

<a id="sym-863117"></a>

## FCEMeshBuilder::AppendPrimitiveComponent::__anonea47721e0d02

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 1006 · function

```
bool FCEMeshBuilder::AppendPrimitiveComponent::__anonea47721e0d02(FDynamicMesh3& InCreateMesh)
```

Лямбда AST · строки 1006–1029

```
1005 Захват лямбды — [this, &InComponent]
1007 Объявляет — constexpr FGeometryScriptCopyMeshFromComponentOptions Options;
1008 Объявляет — FTransform LocalToWorld = FTransform::Identity;
1011 Объявляет — EGeometryScriptOutcomePins OutResult;
1012 Вызывает UGeometryScriptLibrary_SceneUtilityFunctions::CopyMeshFromComponent(InComponent, OutputDynamicMesh, Options, false, LocalToWorld, OutResult)
1014 Если (OutResult != EGeometryScriptOutcomePins::Success)
1016   Возвращает false
1019 Вызывает OutputDynamicMesh->EditMesh([&InCreateMesh](FDynamicMesh3& EditMesh) { InCreateMesh = MoveTemp(EditMesh); // replace by empty mesh FDynamicMesh3 EmptyMesh; EditMesh = MoveTemp(EmptyMesh); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, /** bDeferChange */true)
1028 Возвращает true
```

<a id="sym-863118"></a>

## FCEMeshBuilder::AppendPrimitiveComponent::__anonea47721e0d02::__anonea47721e0e02

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 1020 · function

```
FCEMeshBuilder::AppendPrimitiveComponent::__anonea47721e0d02::__anonea47721e0e02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 1020–1026

```
1019 Захват лямбды — [&InCreateMesh]
1021 Записывает в InCreateMesh значение MoveTemp(EditMesh)
1024 Объявляет — FDynamicMesh3 EmptyMesh;
1025 Записывает в EditMesh значение MoveTemp(EmptyMesh)
```

<a id="sym-863119"></a>

## FCEMeshBuilder::DynamicMeshToStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 1032 · function

```
bool FCEMeshBuilder::DynamicMeshToStaticMesh(UDynamicMesh * InMesh,UStaticMesh * OutMesh,const TArray<TWeakObjectPtr<UMaterialInterface>> & InMaterials)
```

AST · строки 1032–1114

```
1034 Объявляет — using namespace UE::Geometry;
1036 Объявляет — bool bResult = false;
1038 Если (!InMesh || !OutMesh)
1040   Возвращает bResult
1043 Объявляет — UStaticMeshDescription* StaticMeshDescription = OutMesh->GetStaticMeshDescription(0);
1045 Если (!StaticMeshDescription)
1047   Записывает в StaticMeshDescription значение UStaticMesh::CreateStaticMeshDescription(OutMesh)
1050 Если (!StaticMeshDescription)
1052   Возвращает bResult
1056 Объявляет — FMeshDescription& MeshDescription = StaticMeshDescription->GetMeshDescription();
1057 Вызывает MeshDescription.Empty()
1059 Вызывает InMesh->ProcessMesh([&MeshDescription](const FDynamicMesh3& InSourceMesh) { FConversionToMeshDescriptionOptions ConversionOptions; ConversionOptions.bUpdateTangents = true; ConversionOptions.bUpdateUVs = true; FDynamicMeshToMeshDescription Converter(ConversionOptions); Converter.Convert(&InSourceMesh, MeshDescription, /** CopyTangents */true); })
1070 Объявляет — TArray<FStaticMaterial> NewStaticMaterials;
1071 Вызывает NewStaticMaterials.Reserve(InMaterials.Num())
1072 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < InMaterials.Num(); ++MaterialIndex)
1074   Объявляет — FStaticMaterial& NewMaterial = NewStaticMaterials.AddDefaulted_GetRef();
1075   Записывает в NewMaterial.MaterialInterface значение InMaterials[MaterialIndex].Get()
1076   Записывает в NewMaterial.MaterialSlotName значение UE::AssetUtils::GenerateNewMaterialSlotName(NewStaticMaterials, NewMaterial.MaterialInterface, MaterialIndex)
1077   Записывает в NewMaterial.ImportedMaterialSlotName значение NewMaterial.MaterialSlotName
1078   Записывает в NewMaterial.UVChannelData значение FMeshUVChannelInfo(1.f)
1081 Вызывает OutMesh->SetStaticMaterials(NewStaticMaterials)
1083 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = StaticMeshDescription->GetRequiredAttributes().GetPolygonGroupMaterialSlotNames();
1085 Цикл — for (int32 SlotIdx = 0; SlotIdx < NewStaticMaterials.Num(); ++SlotIdx)
1087   Если (SlotIdx < PolygonGroupImportedMaterialSlotNames.GetNumElements())
1089     Вызывает PolygonGroupImportedMaterialSlotNames.Set(SlotIdx, NewStaticMaterials[SlotIdx].MaterialSlotName)
1094 Объявляет — UStaticMesh::FBuildMeshDescriptionsParams Params;
1095 Записывает в Params.bFastBuild значение true
1096 Записывает в Params.bAllowCpuAccess значение true
1097 Записывает в Params.bCommitMeshDescription значение true
1099 Объявляет — const TArray<const FMeshDescription*> MeshDescriptions {&MeshDescription};
1100 Записывает в bResult значение OutMesh->BuildFromMeshDescriptions(MeshDescriptions, Params)
1102 Вызывает FStaticMeshOperations::ComputeTriangleTangentsAndNormals(MeshDescription)
1103 Вызывает FStaticMeshOperations::ComputeTangentsAndNormals(MeshDescription, EComputeNTBsFlags::Normals)
1105 Ветка препроцессора — #if WITH_EDITOR
1106   Объявляет — UStaticMesh::FBuildParameters BuildParameters;
1107   Записывает в BuildParameters.bInSilent значение true
1108   Записывает в BuildParameters.bInRebuildUVChannelData значение true
1109   Записывает в BuildParameters.bInEnforceLightmapRestrictions значение true
1110   Вызывает OutMesh->Build(BuildParameters)
1113 Возвращает bResult
```

<a id="sym-863120"></a>

## FCEMeshBuilder::DynamicMeshToStaticMesh::__anonea47721e0f02

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 1060 · function

```
FCEMeshBuilder::DynamicMeshToStaticMesh::__anonea47721e0f02(const FDynamicMesh3& InSourceMesh)
```

Лямбда AST · строки 1060–1067

```
1059 Захват лямбды — [&MeshDescription]
1061 Объявляет — FConversionToMeshDescriptionOptions ConversionOptions;
1062 Записывает в ConversionOptions.bUpdateTangents значение true
1063 Записывает в ConversionOptions.bUpdateUVs значение true
1065 Объявляет — FDynamicMeshToMeshDescription Converter(ConversionOptions);
1066 Вызывает Converter.Convert(&InSourceMesh, MeshDescription, /** CopyTangents */true)
```

<a id="sym-863121"></a>

## FCEMeshBuilder::ClearOutputMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 1116 · function

```
void FCEMeshBuilder::ClearOutputMesh() const
```

AST · строки 1116–1122

```
1118 Если (OutputDynamicMesh)
1120   Вызывает OutputDynamicMesh->EditMesh([](FDynamicMesh3& EditMesh){ EditMesh.Clear(); })
```

<a id="sym-863122"></a>

## FCEMeshBuilder::ClearOutputMesh::__anonea47721e1002

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 1120 · function

```
FCEMeshBuilder::ClearOutputMesh::__anonea47721e1002(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 1120–1120

```
1120 Захват лямбды — []
1120 Вызывает EditMesh.Clear()
```

<a id="sym-863123"></a>

## FCEMeshBuilder::AddMeshInstance

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Private/CEMeshBuilder.cpp, строка 1124 · function

```
FCEMeshBuilder::FCEMeshInstance * FCEMeshBuilder::AddMeshInstance(uint32 InMeshIndex,const FTransform & InTransform,const TArray<TWeakObjectPtr<UMaterialInterface>> & InMaterials,TFunctionRef<bool (UE::Geometry::FDynamicMesh3 &)> InCreateMeshFunction)
```

AST · строки 1124–1153

```
1126 Объявляет — FCEMeshInstance MeshInstance;
1127 Записывает в MeshInstance.MeshIndex значение InMeshIndex
1128 Записывает в MeshInstance.MeshData.Transform значение InTransform
1129 Записывает в MeshInstance.MeshData.MeshMaterials значение InMaterials
1131 Объявляет — FDynamicMesh3* CachedMesh = Meshes.Find(InMeshIndex);
1133 Если (!CachedMesh)
1135   Объявляет — FDynamicMesh3 Mesh;
1137   Вызывает ClearOutputMesh()
1139   Если (InCreateMeshFunction(Mesh) && Mesh.TriangleCount() > 0)
1141     Записывает в CachedMesh значение &Meshes.Add(InMeshIndex, MoveTemp(Mesh))
1144   Вызывает ClearOutputMesh()
1147 Если (CachedMesh)
1149   Возвращает &MeshInstances.Add_GetRef(MeshInstance)
1152 Возвращает nullptr
```

<a id="sym-863124"></a>

## FCEMeshBuilder::HasAnyGeometry

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 74 · prototype

```
bool FCEMeshBuilder::HasAnyGeometry(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0864.md#sym-863081)

Комментарий исходника

```
Checks if the component contains any geometry data
```

<a id="sym-863125"></a>

## FCEMeshBuilder::IsActorSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 77 · prototype

```
bool FCEMeshBuilder::IsActorSupported(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0864.md#sym-863084)

Комментарий исходника

```
Does the mesh builder supports this actor
```

<a id="sym-863126"></a>

## FCEMeshBuilder::IsComponentSupported

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 80 · prototype

```
bool FCEMeshBuilder::IsComponentSupported(const UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0864.md#sym-863085)

Комментарий исходника

```
Does the mesh builder supports this component
```

<a id="sym-863127"></a>

## FCEMeshBuilder::FCEMeshBuilder

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 82 · prototype

```
FCEMeshBuilder::FCEMeshBuilder()
```

[Разбор связанной реализации](symbols-0864.md#sym-863082)

<a id="sym-863128"></a>

## FCEMeshBuilder::GetMeshInstanceCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 84 · function

```
int32 FCEMeshBuilder::GetMeshInstanceCount() const
```

Возвращает результат MeshInstances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает MeshInstances.Num()
```

<a id="sym-863129"></a>

## FCEMeshBuilder::GetMeshCount

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 89 · function

```
int32 FCEMeshBuilder::GetMeshCount() const
```

Возвращает результат Meshes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Meshes.Num()
```

<a id="sym-863130"></a>

## FCEMeshBuilder::GetMeshIndexes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 94 · prototype

```
TArray<uint32> FCEMeshBuilder::GetMeshIndexes() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863083)

<a id="sym-863131"></a>

## FCEMeshBuilder::Reset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 97 · prototype

```
void FCEMeshBuilder::Reset()
```

[Разбор связанной реализации](symbols-0864.md#sym-863086)

Комментарий исходника

```
Resets the builder and clears data
```

<a id="sym-863132"></a>

## FCEMeshBuilder::AppendActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 100 · prototype

```
TArray<UPrimitiveComponent * > FCEMeshBuilder::AppendActor(const AActor * InActor,const FTransform & InTransform,const FCEMeshBuilderAppendParams & InParams=DefaultAppendParams)
```

[Разбор связанной реализации](symbols-0864.md#sym-863087)

Комментарий исходника

```
Appends supported components within actor
```

<a id="sym-863133"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 103 · prototype

```
bool FCEMeshBuilder::AppendComponent(const UStaticMeshComponent * InComponent,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0864.md#sym-863094)

Комментарий исходника

```
Appends Static Mesh component
```

<a id="sym-863134"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 106 · prototype

```
bool FCEMeshBuilder::AppendComponent(UProceduralMeshComponent * InComponent,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0864.md#sym-863096)

Комментарий исходника

```
Appends Procedural Mesh component
```

<a id="sym-863135"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 109 · prototype

```
bool FCEMeshBuilder::AppendComponent(UBrushComponent * InComponent,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0864.md#sym-863099)

Комментарий исходника

```
Appends Brush component
```

<a id="sym-863136"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 112 · prototype

```
bool FCEMeshBuilder::AppendComponent(const USkeletalMeshComponent * InComponent,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0864.md#sym-863100)

Комментарий исходника

```
Appends Skeletal Mesh component
```

<a id="sym-863137"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 115 · prototype

```
bool FCEMeshBuilder::AppendComponent(UDynamicMeshComponent * InComponent,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0864.md#sym-863104)

Комментарий исходника

```
Appends Dynamic Mesh component
```

<a id="sym-863138"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 118 · prototype

```
bool FCEMeshBuilder::AppendComponent(UInstancedStaticMeshComponent * InComponent,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0864.md#sym-863106)

Комментарий исходника

```
Appends Instanced Static Mesh component
```

<a id="sym-863139"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 121 · prototype

```
bool FCEMeshBuilder::AppendComponent(USplineMeshComponent * InComponent,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0864.md#sym-863107)

Комментарий исходника

```
Appends Spline Mesh component
```

<a id="sym-863140"></a>

## FCEMeshBuilder::AppendComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 124 · prototype

```
bool FCEMeshBuilder::AppendComponent(UNiagaraComponent * InComponent,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0864.md#sym-863108)

Комментарий исходника

```
Appends Niagara component
```

<a id="sym-863141"></a>

## FCEMeshBuilder::AppendMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 127 · prototype

```
bool FCEMeshBuilder::AppendMesh(const UDynamicMesh * InMesh,const TArray<TWeakObjectPtr<UMaterialInterface>> & InMaterials,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0864.md#sym-863088)

Комментарий исходника

```
Appends a dynamic mesh
```

<a id="sym-863142"></a>

## FCEMeshBuilder::AppendMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 130 · prototype

```
bool FCEMeshBuilder::AppendMesh(UStaticMesh * InMesh,const TArray<TWeakObjectPtr<UMaterialInterface>> & InMaterials,const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0864.md#sym-863091)

Комментарий исходника

```
Appends a static mesh
```

<a id="sym-863143"></a>

## FCEMeshBuilder::BuildDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 133 · prototype

```
bool FCEMeshBuilder::BuildDynamicMesh(UDynamicMesh * OutMesh,TArray<TWeakObjectPtr<UMaterialInterface>> & OutMaterials,const FCEMeshBuilderParams & InParams=DefaultBuildParams)
```

[Разбор связанной реализации](symbols-0864.md#sym-863109)

Комментарий исходника

```
Builds a dynamic mesh by merging all the mesh data imported
```

<a id="sym-863144"></a>

## FCEMeshBuilder::BuildStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 136 · prototype

```
bool FCEMeshBuilder::BuildStaticMesh(UStaticMesh * OutMesh,TArray<TWeakObjectPtr<UMaterialInterface>> & OutMaterials,const FCEMeshBuilderParams & InParams=DefaultBuildParams)
```

[Разбор связанной реализации](symbols-0864.md#sym-863111)

Комментарий исходника

```
Builds a static mesh by merging all the mesh data imported
```

<a id="sym-863145"></a>

## FCEMeshBuilder::BuildStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 139 · prototype

```
bool FCEMeshBuilder::BuildStaticMesh(int32 InInstanceIndex,UStaticMesh * OutMesh,FCEMeshInstanceData & OutMeshInstance)
```

[Разбор связанной реализации](symbols-0864.md#sym-863112)

Комментарий исходника

```
Builds a static mesh for the specific instance index
```

<a id="sym-863146"></a>

## FCEMeshBuilder::BuildDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 142 · prototype

```
bool FCEMeshBuilder::BuildDynamicMesh(int32 InInstanceIndex,UDynamicMesh * OutMesh,FCEMeshInstanceData & OutMeshInstance)
```

[Разбор связанной реализации](symbols-0864.md#sym-863113)

Комментарий исходника

```
Builds a dynamic mesh for the specific instance index
```

<a id="sym-863147"></a>

## FCEMeshBuilder::BuildStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 145 · prototype

```
bool FCEMeshBuilder::BuildStaticMesh(uint32 InMeshIndex,UStaticMesh * OutMesh,TArray<FCEMeshInstanceData> & OutMeshInstances)
```

[Разбор связанной реализации](symbols-0864.md#sym-863114)

Комментарий исходника

```
Builds a static mesh for the specific mesh index
```

<a id="sym-863148"></a>

## FCEMeshBuilder::BuildDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 148 · prototype

```
bool FCEMeshBuilder::BuildDynamicMesh(uint32 InMeshIndex,UDynamicMesh * OutMesh,TArray<FCEMeshInstanceData> & OutMeshInstances)
```

[Разбор связанной реализации](symbols-0864.md#sym-863115)

Комментарий исходника

```
Builds a dynamic mesh for the specific mesh index
```

<a id="sym-863149"></a>

## FCEMeshBuilder::DynamicMeshToStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 151 · prototype

```
bool FCEMeshBuilder::DynamicMeshToStaticMesh(UDynamicMesh * InMesh,UStaticMesh * OutMesh,const TArray<TWeakObjectPtr<UMaterialInterface>> & InMaterials)
```

[Разбор связанной реализации](symbols-0864.md#sym-863119)

<a id="sym-863150"></a>

## FCEMeshBuilder::AddMeshInstance

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 162 · prototype

```
FCEMeshInstance * FCEMeshBuilder::AddMeshInstance(uint32 InMeshIndex,const FTransform & InTransform,const TArray<TWeakObjectPtr<UMaterialInterface>> & InMaterials,TFunctionRef<bool (UE::Geometry::FDynamicMesh3 &)> InCreateMeshFunction)
```

[Разбор связанной реализации](symbols-0864.md#sym-863123)

<a id="sym-863151"></a>

## FCEMeshBuilder::AppendPrimitiveComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 164 · prototype

```
bool FCEMeshBuilder::AppendPrimitiveComponent(const UObject * InMeshObject,UPrimitiveComponent * InComponent,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0864.md#sym-863116)

<a id="sym-863152"></a>

## FCEMeshBuilder::ClearOutputMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/Public/CEMeshBuilder.h, строка 166 · prototype

```
void FCEMeshBuilder::ClearOutputMesh() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863121)

<a id="sym-863153"></a>

## FCompositePlaneModule::StartupModule

Plugins/VirtualProduction/CompositePlane/Source/CompositePlane/Private/CompositePlane.cpp, строка 9 · function

```
void FCompositePlaneModule::StartupModule()
```

Передаёт управление FCompositePlanePlacement::RegisterPlacement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает FCompositePlanePlacement::RegisterPlacement()
```

<a id="sym-863154"></a>

## FCompositePlaneModule::ShutdownModule

Plugins/VirtualProduction/CompositePlane/Source/CompositePlane/Private/CompositePlane.cpp, строка 14 · function

```
void FCompositePlaneModule::ShutdownModule()
```

Передаёт управление FCompositePlanePlacement::UnregisterPlacement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FCompositePlanePlacement::UnregisterPlacement()
```

<a id="sym-863155"></a>

## FCompositePlaneModule::StartupModule

Plugins/VirtualProduction/CompositePlane/Source/CompositePlane/Private/CompositePlane.h, строка 12 · prototype

```
void FCompositePlaneModule::StartupModule()
```

[Разбор связанной реализации](symbols-0864.md#sym-863153)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-863156"></a>

## FCompositePlaneModule::ShutdownModule

Plugins/VirtualProduction/CompositePlane/Source/CompositePlane/Private/CompositePlane.h, строка 13 · prototype

```
void FCompositePlaneModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0864.md#sym-863154)

<a id="sym-863157"></a>

## FCompositePlanePlacement::RegisterPlacement

Plugins/VirtualProduction/CompositePlane/Source/CompositePlane/Private/CompositePlanePlacement.cpp, строка 10 · function

```
void FCompositePlanePlacement::RegisterPlacement()
```

AST · строки 10–36

```
12 Объявляет — UBlueprint* CompositePlane = Cast<UBlueprint>(FSoftObjectPath(TEXT("/CompositePlane/BP_CineCameraProj.BP_CineCameraProj")).TryLoad());
13 Если (CompositePlane == nullptr)
15   Завершает вызов без значения
18 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
19 Объявляет — const FPlacementCategoryInfo* Info = PlacementModeModule.GetRegisteredPlacementCategory(FName("Cinematic"));
20 Если (Info == nullptr)
22   Завершает вызов без значения
25 Объявляет — FPlaceableItem* BPPlacement = new FPlaceableItem( *UActorFactoryBlueprint::StaticClass(), FAssetData(CompositePlane, true), FName(""), FName(""), TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "Composite Plane", "Composite Plane") );
35 Вызывает IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShareable(BPPlacement))
```

<a id="sym-863158"></a>

## FCompositePlanePlacement::UnregisterPlacement

Plugins/VirtualProduction/CompositePlane/Source/CompositePlane/Private/CompositePlanePlacement.cpp, строка 38 · function

```
void FCompositePlanePlacement::UnregisterPlacement()
```

AST · строки 38–44

```
40 Если (IPlacementModeModule::IsAvailable())
42   Вызывает IPlacementModeModule::Get().UnregisterPlacementCategory(FName("Cinematic"))
```

<a id="sym-863159"></a>

## FCompositePlanePlacement::RegisterPlacement

Plugins/VirtualProduction/CompositePlane/Source/CompositePlane/Private/CompositePlanePlacement.h, строка 8 · prototype

```
void FCompositePlanePlacement::RegisterPlacement()
```

[Разбор связанной реализации](symbols-0864.md#sym-863157)

<a id="sym-863160"></a>

## FCompositePlanePlacement::UnregisterPlacement

Plugins/VirtualProduction/CompositePlane/Source/CompositePlane/Private/CompositePlanePlacement.h, строка 9 · prototype

```
void FCompositePlanePlacement::UnregisterPlacement()
```

[Разбор связанной реализации](symbols-0864.md#sym-863158)

<a id="sym-863161"></a>

## FCustomDetailsViewModule::StartupModule

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewModule.cpp, строка 10 · prototype

```
void FCustomDetailsViewModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-863162"></a>

## FCustomDetailsViewModule::ShutdownModule

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewModule.cpp, строка 11 · prototype

```
void FCustomDetailsViewModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0864.md#sym-863165)

<a id="sym-863163"></a>

## FCustomDetailsViewModule::CreateCustomDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewModule.cpp, строка 15 · prototype

```
TSharedRef<ICustomDetailsView> FCustomDetailsViewModule::CreateCustomDetailsView(const FCustomDetailsViewArgs & InArgs)
```

[Разбор связанной реализации](symbols-0864.md#sym-863166)

Комментарий исходника

```
~ Begin ICustomDetailsViewModule
```

<a id="sym-863164"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewModule.cpp, строка 19 · function

```
IMPLEMENT_MODULE(FCustomDetailsViewModule,CustomDetailsView)
```

Границы Ctags · строки 19–26

```
23 Объявляет — using namespace UE::CustomDetailsView::Private;
25 Вызывает FCustomDetailsViewRowExtensions::Get().RegisterRowExtensions()
```

<a id="sym-863165"></a>

## FCustomDetailsViewModule::ShutdownModule

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewModule.cpp, строка 28 · function

```
void FCustomDetailsViewModule::ShutdownModule()
```

AST · строки 28–33

```
30 Объявляет — using namespace UE::CustomDetailsView::Private;
32 Вызывает FCustomDetailsViewRowExtensions::Get().UnregisterRowExtensions()
```

<a id="sym-863166"></a>

## FCustomDetailsViewModule::CreateCustomDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewModule.cpp, строка 35 · function

```
TSharedRef<ICustomDetailsView> FCustomDetailsViewModule::CreateCustomDetailsView(const FCustomDetailsViewArgs & InArgs)
```

AST · строки 35–42

```
38 Вызывает ensureMsgf(InArgs.bAllowGlobalExtensions || !InArgs.KeyframeHandler.IsValid() , TEXT("A Keyframe Handler was specified, but bAllowGlobalExtensions is false"))
41 Возвращает SNew(SCustomDetailsView, InArgs)
```

<a id="sym-863167"></a>

## UE::CustomDetailsView::Private::GetPropertyDisplayName

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.cpp, строка 28 · function

```
FText UE::CustomDetailsView::Private::GetPropertyDisplayName(TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 28–39

```
30 Если (InPropertyHandle->AsOptional().IsValid())
32   Если (TSharedPtr<IPropertyHandle> ParentHandle = InPropertyHandle->GetParentHandle())
34     Возвращает ParentHandle->GetPropertyDisplayName()
38 Возвращает InPropertyHandle->GetPropertyDisplayName()
```

<a id="sym-863168"></a>

## FCustomDetailsViewRowExtensions::Get

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.cpp, строка 42 · function

```
FCustomDetailsViewRowExtensions & FCustomDetailsViewRowExtensions::Get()
```

Границы Ctags · строки 42–46

```
44 Объявляет — static FCustomDetailsViewRowExtensions Instance;
45 Возвращает Instance
```

<a id="sym-863169"></a>

## FCustomDetailsViewRowExtensions::~FCustomDetailsViewRowExtensions

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.cpp, строка 48 · function

```
FCustomDetailsViewRowExtensions::~FCustomDetailsViewRowExtensions()
```

Передаёт управление UnregisterRowExtensions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает UnregisterRowExtensions()
```

<a id="sym-863170"></a>

## FCustomDetailsViewRowExtensions::RegisterRowExtensions

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.cpp, строка 53 · function

```
void FCustomDetailsViewRowExtensions::RegisterRowExtensions()
```

AST · строки 53–60

```
55 Объявляет — using namespace UE::CustomDetailsView::Private;
57 Объявляет — FPropertyEditorModule& Module = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
58 Объявляет — FOnGenerateGlobalRowExtension& RowExtensionDelegate = Module.GetGlobalRowExtensionDelegate();
59 Записывает в RowExtensionHandle значение RowExtensionDelegate.AddStatic(&FCustomDetailsViewRowExtensions::HandleCreatePropertyRowExtension)
```

<a id="sym-863171"></a>

## FCustomDetailsViewRowExtensions::UnregisterRowExtensions

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.cpp, строка 62 · function

```
void FCustomDetailsViewRowExtensions::UnregisterRowExtensions()
```

AST · строки 62–72

```
64 Объявляет — using namespace UE::CustomDetailsView::Private;
66 Если (RowExtensionHandle.IsValid() && FModuleManager::Get().IsModuleLoaded(PropertyEditorModuleName))
68   Объявляет — FPropertyEditorModule& Module = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
69   Вызывает Module.GetGlobalRowExtensionDelegate().Remove(RowExtensionHandle)
70   Вызывает RowExtensionHandle.Reset()
```

<a id="sym-863172"></a>

## FCustomDetailsViewRowExtensions::HandleCreatePropertyRowExtension

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.cpp, строка 74 · function

```
void FCustomDetailsViewRowExtensions::HandleCreatePropertyRowExtension(const FOnGenerateGlobalRowExtensionArgs & InArgs,TArray<FPropertyRowExtensionButton> & OutExtensions)
```

AST · строки 74–97

```
76 Объявляет — using namespace UE::CustomDetailsView::Private;
78 Если (!InArgs.Property && !InArgs.PropertyHandle.IsValid())
80   Завершает вызов без значения
83 Объявляет — UToolMenus* Menus = UToolMenus::Get();
84 Вызывает check(Menus)
86 Объявляет — UToolMenu* ContextMenu = Menus->FindMenu(UE::PropertyEditor::RowContextMenuName);
88 Если (ContextMenu->ContainsSection(RowExtensionName))
90   Завершает вызов без значения
93 Вызывает ContextMenu->AddDynamicSection( RowExtensionName, FNewToolMenuDelegate::CreateStatic(&FCustomDetailsViewRowExtensions::FillPropertyRightClickMenu) )
```

<a id="sym-863173"></a>

## FCustomDetailsViewRowExtensions::FillPropertyRightClickMenu

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.cpp, строка 99 · function

```
void FCustomDetailsViewRowExtensions::FillPropertyRightClickMenu(UToolMenu * InToolMenu)
```

AST · строки 99–239

```
101 Объявляет — using namespace UE::CustomDetailsView::Private;
103 Если (!InToolMenu->FindContext<UCustomDetailsViewMenuContext>())
105   Завершает вызов без значения
108 Объявляет — UDetailRowMenuContext* RowMenuContext = InToolMenu->FindContext<UDetailRowMenuContext>();
110 Если (!RowMenuContext)
112   Завершает вызов без значения
115 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
117 Перебор — for (const TSharedPtr<IPropertyHandle>& ContextPropertyHandle : RowMenuContext->PropertyHandles)
119   Если (ContextPropertyHandle.IsValid())
121     Записывает в PropertyHandle значение ContextPropertyHandle
122     Выходит из ближайшего цикла или switch — break;
126 Если (!PropertyHandle.IsValid())
128   Завершает вызов без значения
131 Объявляет — FUIAction CopyAction;
132 Объявляет — FUIAction PasteAction;
134 Вызывает PropertyHandle->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
136 Объявляет — const bool bCanCopy = CopyAction.ExecuteAction.IsBound();
137 Объявляет — bool bCanPaste = true;
139 Если (PropertyHandle->IsEditConst() || !PropertyHandle->IsEditable())
141   Записывает в bCanPaste значение false
143 Иначе
143   Если (!PasteAction.ExecuteAction.IsBound())
145     Записывает в bCanPaste значение false
148 Если (!bCanCopy && !bCanPaste)
150   Завершает вызов без значения
153 Объявляет — FToolMenuSection& Section = InToolMenu->AddSection(EditMenuName, LOCTEXT("Edit", "Edit"));
155 Объявляет — constexpr bool bLongDisplayName = false;
157 Если (bCanCopy)
159   Объявляет — const TAttribute<FText> Label = LOCTEXT("CopyProperty", "Copy");
160   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("CopyProperty_ToolTip", "Copy this property value");
162   Объявляет — FToolMenuEntry& CopyMenuEntry = Section.AddMenuEntry( TEXT("Copy"), Label, ToolTip, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), CopyAction );
170   Записывает в CopyMenuEntry.InputBindingLabel значение FInputChord(EModifierKey::Shift, EKeys::RightMouseButton).GetInputText(bLongDisplayName)
173 Если (bCanPaste)
175   Вызывает PasteAction.ExecuteAction.BindLambda( [OriginalAction = PasteAction.ExecuteAction, PropertyHandleWeak = PropertyHandle.ToWeakPtr()] { if (!OriginalAction.IsBound()) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin(); if (!PropertyHandle.IsValid()) { return; } // This is not part of the default paste action. FScopedTransaction Transaction(LOCTEXT("PastePropertyTransaction", "Paste Property")); TArray<UObject*> Objects; PropertyHandle->GetOuterObjects(Objects); for (UObject* Object : Objects) { Object->Modify(); } OriginalAction.Execute(); } )
205   Объявляет — const TAttribute<FText> Label = LOCTEXT("PasteProperty", "Paste");
206   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("PasteProperty_ToolTip", "Paste the copied value here");
208   Объявляет — FToolMenuEntry& PasteMenuEntry = Section.AddMenuEntry( TEXT("Paste"), Label, ToolTip, FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Paste"), PasteAction );
216   Записывает в PasteMenuEntry.InputBindingLabel значение FInputChord(EModifierKey::Shift, EKeys::LeftMouseButton).GetInputText(bLongDisplayName)
221 Объявляет — const FText PropertyDisplayName = GetPropertyDisplayName(PropertyHandle.ToSharedRef());
223 Объявляет — FUIAction CopyDisplayNameAction = FExecuteAction::CreateLambda( [PropertyDisplayName]() { FPropertyEditorClipboard::ClipboardCopy(*PropertyDisplayName.ToString()); });
229 Объявляет — static const FTextFormat TooltipFormat = NSLOCTEXT("PropertyView_Single", "CopyPropertyDisplayName_ToolTip", "Copy the display name of this property to the system clipboard:\n{0}");
231 Вызывает Section.AddMenuEntry( TEXT("CopyDisplayName"), NSLOCTEXT("PropertyView", "CopyPropertyDisplayName", "Copy Display Name"), FText::Format(TooltipFormat, PropertyDisplayName), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), CopyDisplayNameAction )
```

<a id="sym-863174"></a>

## FCustomDetailsViewRowExtensions::FillPropertyRightClickMenu::__anon1772be280102

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.cpp, строка 177 · function

```
FCustomDetailsViewRowExtensions::FillPropertyRightClickMenu::__anon1772be280102
```

Лямбда AST · строки 177–202

```
176 Захват лямбды — [OriginalAction = PasteAction.ExecuteAction, PropertyHandleWeak = PropertyHandle.ToWeakPtr()]
178 Если (!OriginalAction.IsBound())
180   Завершает вызов без значения
183 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
185 Если (!PropertyHandle.IsValid())
187   Завершает вызов без значения
191 Объявляет — FScopedTransaction Transaction(LOCTEXT("PastePropertyTransaction", "Paste Property"));
193 Объявляет — TArray<UObject*> Objects;
194 Вызывает PropertyHandle->GetOuterObjects(Objects)
196 Перебор — for (UObject* Object : Objects)
198   Вызывает Object->Modify()
201 Вызывает OriginalAction.Execute()
```

<a id="sym-863175"></a>

## FCustomDetailsViewRowExtensions::FillPropertyRightClickMenu::__anon1772be280202

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.cpp, строка 225 · function

```
FCustomDetailsViewRowExtensions::FillPropertyRightClickMenu::__anon1772be280202()
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [PropertyDisplayName]
226 Вызывает FPropertyEditorClipboard::ClipboardCopy(*PropertyDisplayName.ToString())
```

<a id="sym-863176"></a>

## FCustomDetailsViewRowExtensions::Get

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.h, строка 15 · prototype

```
FCustomDetailsViewRowExtensions & FCustomDetailsViewRowExtensions::Get()
```

[Разбор связанной реализации](symbols-0864.md#sym-863168)

<a id="sym-863177"></a>

## FCustomDetailsViewRowExtensions::~FCustomDetailsViewRowExtensions

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.h, строка 17 · prototype

```
FCustomDetailsViewRowExtensions::~FCustomDetailsViewRowExtensions()
```

[Разбор связанной реализации](symbols-0864.md#sym-863169)

<a id="sym-863178"></a>

## FCustomDetailsViewRowExtensions::RegisterRowExtensions

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.h, строка 19 · prototype

```
void FCustomDetailsViewRowExtensions::RegisterRowExtensions()
```

[Разбор связанной реализации](symbols-0864.md#sym-863170)

<a id="sym-863179"></a>

## FCustomDetailsViewRowExtensions::UnregisterRowExtensions

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.h, строка 21 · prototype

```
void FCustomDetailsViewRowExtensions::UnregisterRowExtensions()
```

[Разбор связанной реализации](symbols-0864.md#sym-863171)

<a id="sym-863180"></a>

## FCustomDetailsViewRowExtensions::HandleCreatePropertyRowExtension

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.h, строка 26 · prototype

```
void FCustomDetailsViewRowExtensions::HandleCreatePropertyRowExtension(const FOnGenerateGlobalRowExtensionArgs & InArgs,TArray<FPropertyRowExtensionButton> & OutExtensions)
```

[Разбор связанной реализации](symbols-0864.md#sym-863172)

<a id="sym-863181"></a>

## FCustomDetailsViewRowExtensions::FillPropertyRightClickMenu

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewRowExtensions.h, строка 28 · prototype

```
void FCustomDetailsViewRowExtensions::FillPropertyRightClickMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0864.md#sym-863173)

<a id="sym-863182"></a>

## UE::CustomDetailsView::Private::GetKeyframeIcon

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewSequencer.cpp, строка 23 · function

```
FSlateIcon UE::CustomDetailsView::Private::GetKeyframeIcon(FCustomDetailsViewSequencerUtils::FGetKeyframeHandlerDelegate InKeyframeHandlerDelegate,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 23–42

```
25 Если (!InPropertyHandle.IsValid())
27   Возвращает FSlateIcon()
30 Объявляет — EPropertyKeyedStatus KeyedStatus = EPropertyKeyedStatus::NotKeyed;
31 Если (TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = InKeyframeHandlerDelegate.Execute())
33   Записывает в KeyedStatus значение KeyframeHandler->GetPropertyKeyedStatus(*InPropertyHandle)
36 Объявляет — const FName* FoundIcon = KeyedStatusStyleNames.Find(KeyedStatus);
37 Если (!ensure(FoundIcon))
39   Записывает в FoundIcon значение &KeyedStatusStyleNames[EPropertyKeyedStatus::NotKeyed]
41 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), *FoundIcon)
```

<a id="sym-863183"></a>

## UE::CustomDetailsView::Private::OnAddKeyframeClicked

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewSequencer.cpp, строка 44 · function

```
void UE::CustomDetailsView::Private::OnAddKeyframeClicked(FCustomDetailsViewSequencerUtils::FGetKeyframeHandlerDelegate InKeyframeHandlerDelegate,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 44–51

```
46 Объявляет — TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = InKeyframeHandlerDelegate.Execute();
47 Если (KeyframeHandler.IsValid() && PropertyHandle.IsValid())
49   Вызывает KeyframeHandler->OnKeyPropertyClicked(*PropertyHandle)
```

<a id="sym-863184"></a>

## UE::CustomDetailsView::Private::IsKeyframeButtonEnabled

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewSequencer.cpp, строка 53 · function

```
bool UE::CustomDetailsView::Private::IsKeyframeButtonEnabled(FCustomDetailsViewSequencerUtils::FGetKeyframeHandlerDelegate InKeyframeHandlerDelegate)
```

AST · строки 53–60

```
55 Если (TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = InKeyframeHandlerDelegate.Execute())
57   Возвращает KeyframeHandler->IsPropertyKeyingEnabled()
59 Возвращает false
```

<a id="sym-863185"></a>

## UE::CustomDetailsView::Private::IsKeyframeButtonVisible

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewSequencer.cpp, строка 62 · function

```
bool UE::CustomDetailsView::Private::IsKeyframeButtonVisible(FCustomDetailsViewSequencerUtils::FGetKeyframeHandlerDelegate InKeyframeHandlerDelegate,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 62–77

```
64 Объявляет — TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = InKeyframeHandlerDelegate.Execute();
65 Если (!KeyframeHandler.IsValid() || !PropertyHandle.IsValid())
67   Возвращает false
70 Объявляет — const UClass* ObjectClass = PropertyHandle->GetOuterBaseClass();
71 Если (!ObjectClass)
73   Возвращает false
76 Возвращает KeyframeHandler->IsPropertyKeyable(ObjectClass, *PropertyHandle)
```

<a id="sym-863186"></a>

## FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewSequencer.cpp, строка 81 · function

```
void FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton(const FGetKeyframeHandlerDelegate & InKeyframeHandlerDelegate,TSharedPtr<IPropertyHandle> InPropertyHandle,TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

AST · строки 81–99

```
84 Если (!InKeyframeHandlerDelegate.IsBound() || !InPropertyHandle.IsValid())
86   Завершает вызов без значения
89 Объявляет — using namespace UE::CustomDetailsView::Private;
91 Объявляет — FPropertyRowExtensionButton& CreateKey = OutExtensionButtons.AddDefaulted_GetRef();
92 Записывает в CreateKey.Icon значение TAttribute<FSlateIcon>::Create(TAttribute<FSlateIcon>::FGetter::CreateStatic(&GetKeyframeIcon, InKeyframeHandlerDelegate, InPropertyHandle))
93 Записывает в CreateKey.Label значение NSLOCTEXT("PropertyEditor", "CreateKey", "Create Key")
94 Записывает в CreateKey.ToolTip значение NSLOCTEXT("PropertyEditor", "CreateKeyToolTip", "Add a keyframe for this property.")
95 Записывает в CreateKey.UIAction значение FUIAction(FExecuteAction::CreateStatic(&OnAddKeyframeClicked, InKeyframeHandlerDelegate, InPropertyHandle) , FCanExecuteAction::CreateStatic(&IsKeyframeButtonEnabled, InKeyframeHandlerDelegate) , FGetActionCheckState() , FIsActionButtonVisible::CreateStatic(&IsKeyframeButtonVisible, InKeyframeHandlerDelegate, InPropertyHandle))
```

<a id="sym-863187"></a>

## FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewSequencer.cpp, строка 101 · function

```
void FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton(TWeakPtr<IDetailKeyframeHandler> InKeyframeHandlerWeak,TSharedPtr<IPropertyHandle> InPropertyHandle,TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

AST · строки 101–109

```
103 Объявляет — const FCustomDetailsViewSequencerUtils::FGetKeyframeHandlerDelegate KeyframeHandlerDelegate = FCustomDetailsViewSequencerUtils::FGetKeyframeHandlerDelegate::CreateLambda( [InKeyframeHandlerWeak]() { return InKeyframeHandlerWeak.Pin(); } );
108 Вызывает CreateSequencerExtensionButton(KeyframeHandlerDelegate, InPropertyHandle, OutExtensionButtons)
```

<a id="sym-863188"></a>

## FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton::__anona6f57a6b0102

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/CustomDetailsViewSequencer.cpp, строка 105 · function

```
FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton::__anona6f57a6b0102()
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [InKeyframeHandlerWeak]
105 Возвращает InKeyframeHandlerWeak.Pin()
```

<a id="sym-863189"></a>

## FCustomDetailsViewCustomCategoryItem::FCustomDetailsViewCustomCategoryItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.cpp, строка 11 · function

```
FCustomDetailsViewCustomCategoryItem::FCustomDetailsViewCustomCategoryItem(const TSharedRef<SCustomDetailsView> & InCustomDetailsView,const TSharedPtr<ICustomDetailsViewItem> & InParentItem,FName InCategoryName,const FText & InLabel,const FText & InToolTip)
```

AST · строки 11–19

```
13 Инициализирует — : FCustomDetailsViewItemBase(InCustomDetailsView, InParentItem) , CategoryName(InCategoryName) , Label(InLabel) , ToolTip(InToolTip)
18 Записывает в NodeType значение EDetailNodeType::Category
```

<a id="sym-863190"></a>

## FCustomDetailsViewCustomCategoryItem::InitWidget_Internal

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.cpp, строка 21 · function

```
void FCustomDetailsViewCustomCategoryItem::InitWidget_Internal()
```

Передаёт управление CreateNameWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает CreateNameWidget()
```

<a id="sym-863191"></a>

## FCustomDetailsViewCustomCategoryItem::CreateNameWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.cpp, строка 26 · function

```
void FCustomDetailsViewCustomCategoryItem::CreateNameWidget()
```

AST · строки 26–36

```
28 Вызывает SetOverrideWidget( ECustomDetailsViewWidgetType::Name, SNew(STextBlock) .Text(Label) .ToolTipText(ToolTip) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DetailsView.CategoryTextStyle")) .ShadowOffset(FVector2D::ZeroVector) )
```

<a id="sym-863192"></a>

## FCustomDetailsViewCustomCategoryItem::RefreshItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.cpp, строка 38 · function

```
void FCustomDetailsViewCustomCategoryItem::RefreshItemId()
```

AST · строки 38–43

```
40 Объявляет — TSharedPtr<ICustomDetailsViewItem> Parent = ParentWeak.Pin();
41 Вызывает check(Parent.IsValid())
42 Записывает в ItemId значение FCustomDetailsViewItemId::MakeCategoryId(CategoryName, &Parent->GetItemId())
```

<a id="sym-863193"></a>

## FCustomDetailsViewCustomCategoryItem::SetLabel

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.cpp, строка 45 · function

```
void FCustomDetailsViewCustomCategoryItem::SetLabel(const FText & InLabel)
```

AST · строки 45–49

```
47 Записывает в Label значение InLabel
48 Вызывает CreateNameWidget()
```

<a id="sym-863194"></a>

## FCustomDetailsViewCustomCategoryItem::SetToolTip

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.cpp, строка 51 · function

```
void FCustomDetailsViewCustomCategoryItem::SetToolTip(const FText & InToolTip)
```

AST · строки 51–55

```
53 Записывает в ToolTip значение InToolTip
54 Вызывает CreateNameWidget()
```

<a id="sym-863195"></a>

## FCustomDetailsViewCustomCategoryItem::AsItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.cpp, строка 57 · function

```
TSharedRef<ICustomDetailsViewItem> FCustomDetailsViewCustomCategoryItem::AsItem()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает SharedThis(this)
```

<a id="sym-863196"></a>

## FCustomDetailsViewCustomCategoryItem::FCustomDetailsViewCustomCategoryItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.h, строка 13 · prototype

```
FCustomDetailsViewCustomCategoryItem::FCustomDetailsViewCustomCategoryItem(const TSharedRef<SCustomDetailsView> & InCustomDetailsView,const TSharedPtr<ICustomDetailsViewItem> & InParentItem,FName InCategoryName,const FText & InLabel,const FText & InToolTip)
```

[Разбор связанной реализации](symbols-0864.md#sym-863189)

<a id="sym-863197"></a>

## FCustomDetailsViewCustomCategoryItem::~FCustomDetailsViewCustomCategoryItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.h, строка 17 · prototype

```
FCustomDetailsViewCustomCategoryItem::~FCustomDetailsViewCustomCategoryItem()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-863198"></a>

## FCustomDetailsViewCustomCategoryItem::GetCategoryName

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.h, строка 19 · function

```
FName FCustomDetailsViewCustomCategoryItem::GetCategoryName() const
```

AST · строки 19–19

```
19 Возвращает CategoryName
```

<a id="sym-863199"></a>

## FCustomDetailsViewCustomCategoryItem::RefreshItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.h, строка 22 · prototype

```
void FCustomDetailsViewCustomCategoryItem::RefreshItemId()
```

[Разбор связанной реализации](symbols-0864.md#sym-863192)

Комментарий исходника

```
~ Begin ICustomDetailsViewItem
```

<a id="sym-863200"></a>

## FCustomDetailsViewCustomCategoryItem::SetLabel

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.h, строка 26 · prototype

```
void FCustomDetailsViewCustomCategoryItem::SetLabel(const FText & InLabel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863193)

Комментарий исходника

```
~ Begin ICustomDetailsViewCustomItem
```

<a id="sym-863201"></a>

## FCustomDetailsViewCustomCategoryItem::SetToolTip

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.h, строка 27 · prototype

```
void FCustomDetailsViewCustomCategoryItem::SetToolTip(const FText & InToolTip)
```

[Разбор связанной реализации](symbols-0864.md#sym-863194)

<a id="sym-863202"></a>

## FCustomDetailsViewCustomCategoryItem::AsItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.h, строка 28 · prototype

```
TSharedRef<ICustomDetailsViewItem> FCustomDetailsViewCustomCategoryItem::AsItem()
```

[Разбор связанной реализации](symbols-0864.md#sym-863195)

<a id="sym-863203"></a>

## FCustomDetailsViewCustomCategoryItem::InitWidget_Internal

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.h, строка 33 · prototype

```
void FCustomDetailsViewCustomCategoryItem::InitWidget_Internal()
```

[Разбор связанной реализации](symbols-0864.md#sym-863190)

Комментарий исходника

```
~ Begin FCustomDetailsViewItemBase
```

<a id="sym-863204"></a>

## FCustomDetailsViewCustomCategoryItem::CreateNameWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomCategoryItem.h, строка 36 · prototype

```
void FCustomDetailsViewCustomCategoryItem::CreateNameWidget()
```

[Разбор связанной реализации](symbols-0864.md#sym-863191)

<a id="sym-863205"></a>

## FCustomDetailsViewCustomItem::FCustomDetailsViewCustomItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.cpp, строка 11 · function

```
FCustomDetailsViewCustomItem::FCustomDetailsViewCustomItem(const TSharedRef<SCustomDetailsView> & InCustomDetailsView,const TSharedPtr<ICustomDetailsViewItem> & InParentItem,FName InItemName,const FText & InLabel,const FText & InToolTip)
```

AST · строки 11–18

```
13 Инициализирует — : FCustomDetailsViewItemBase(InCustomDetailsView, InParentItem) , ItemName(InItemName) , Label(InLabel) , ToolTip(InToolTip)
17 Пустое тело функции.
```

<a id="sym-863206"></a>

## FCustomDetailsViewCustomItem::InitWidget_Internal

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.cpp, строка 20 · function

```
void FCustomDetailsViewCustomItem::InitWidget_Internal()
```

AST · строки 20–24

```
22 Вызывает CreateNameWidget()
23 Вызывает SetOverrideWidget(ECustomDetailsViewWidgetType::Value, nullptr)
```

<a id="sym-863207"></a>

## FCustomDetailsViewCustomItem::CreateNameWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.cpp, строка 26 · function

```
void FCustomDetailsViewCustomItem::CreateNameWidget()
```

AST · строки 26–38

```
28 Вызывает SetOverrideWidget( ECustomDetailsViewWidgetType::Name, SNew(STextBlock) .Text(Label) .ToolTipText(ToolTip) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .ShadowOffset(FVector2D(1.0f, 1.0f)) )
37 Вызывает SetOverrideWidget(ECustomDetailsViewWidgetType::WholeRow, nullptr)
```

<a id="sym-863208"></a>

## FCustomDetailsViewCustomItem::RefreshItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.cpp, строка 40 · function

```
void FCustomDetailsViewCustomItem::RefreshItemId()
```

AST · строки 40–45

```
42 Объявляет — TSharedPtr<ICustomDetailsViewItem> Parent = ParentWeak.Pin();
43 Вызывает check(Parent.IsValid())
44 Записывает в ItemId значение FCustomDetailsViewItemId::MakeCustomId(ItemName, &Parent->GetItemId())
```

<a id="sym-863209"></a>

## FCustomDetailsViewCustomItem::SetNodeType

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.cpp, строка 47 · function

```
void FCustomDetailsViewCustomItem::SetNodeType(TOptional<EDetailNodeType> InNodeType)
```

Выполняет присваивание NodeType из InNodeType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в NodeType значение InNodeType
```

<a id="sym-863210"></a>

## FCustomDetailsViewCustomItem::SetLabel

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.cpp, строка 52 · function

```
void FCustomDetailsViewCustomItem::SetLabel(const FText & InLabel)
```

AST · строки 52–56

```
54 Записывает в Label значение InLabel
55 Вызывает CreateNameWidget()
```

<a id="sym-863211"></a>

## FCustomDetailsViewCustomItem::SetToolTip

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.cpp, строка 58 · function

```
void FCustomDetailsViewCustomItem::SetToolTip(const FText & InToolTip)
```

AST · строки 58–62

```
60 Записывает в ToolTip значение InToolTip
61 Вызывает CreateNameWidget()
```

<a id="sym-863212"></a>

## FCustomDetailsViewCustomItem::SetValueWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.cpp, строка 64 · function

```
void FCustomDetailsViewCustomItem::SetValueWidget(const TSharedRef<SWidget> & InValueWidget)
```

AST · строки 64–68

```
66 Вызывает SetOverrideWidget(ECustomDetailsViewWidgetType::Value, InValueWidget)
67 Вызывает SetOverrideWidget(ECustomDetailsViewWidgetType::WholeRow, nullptr)
```

<a id="sym-863213"></a>

## FCustomDetailsViewCustomItem::SetExpansionWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.cpp, строка 70 · function

```
void FCustomDetailsViewCustomItem::SetExpansionWidget(const TSharedRef<SWidget> & InExpansionWidget)
```

AST · строки 70–74

```
72 Вызывает SetOverrideWidget(ECustomDetailsViewWidgetType::Extensions, InExpansionWidget)
73 Вызывает SetOverrideWidget(ECustomDetailsViewWidgetType::WholeRow, nullptr)
```

<a id="sym-863214"></a>

## FCustomDetailsViewCustomItem::SetWholeRowWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.cpp, строка 76 · function

```
void FCustomDetailsViewCustomItem::SetWholeRowWidget(const TSharedRef<SWidget> & InWholeRowWidget)
```

AST · строки 76–82

```
78 Вызывает SetOverrideWidget(ECustomDetailsViewWidgetType::WholeRow, InWholeRowWidget)
79 Вызывает SetOverrideWidget(ECustomDetailsViewWidgetType::Name, nullptr)
80 Вызывает SetOverrideWidget(ECustomDetailsViewWidgetType::Value, nullptr)
81 Вызывает SetOverrideWidget(ECustomDetailsViewWidgetType::Extensions, nullptr)
```

<a id="sym-863215"></a>

## FCustomDetailsViewCustomItem::AsItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.cpp, строка 84 · function

```
TSharedRef<ICustomDetailsViewItem> FCustomDetailsViewCustomItem::AsItem()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает SharedThis(this)
```

<a id="sym-863216"></a>

## FCustomDetailsViewCustomItem::FCustomDetailsViewCustomItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 13 · prototype

```
FCustomDetailsViewCustomItem::FCustomDetailsViewCustomItem(const TSharedRef<SCustomDetailsView> & InCustomDetailsView,const TSharedPtr<ICustomDetailsViewItem> & InParentItem,FName InItemName,const FText & InLabel,const FText & InToolTip)
```

[Разбор связанной реализации](symbols-0864.md#sym-863205)

<a id="sym-863217"></a>

## FCustomDetailsViewCustomItem::~FCustomDetailsViewCustomItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 17 · prototype

```
FCustomDetailsViewCustomItem::~FCustomDetailsViewCustomItem()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-863218"></a>

## FCustomDetailsViewCustomItem::GetItemName

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 19 · function

```
FName FCustomDetailsViewCustomItem::GetItemName() const
```

AST · строки 19–19

```
19 Возвращает ItemName
```

<a id="sym-863219"></a>

## FCustomDetailsViewCustomItem::RefreshItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 22 · prototype

```
void FCustomDetailsViewCustomItem::RefreshItemId()
```

[Разбор связанной реализации](symbols-0864.md#sym-863208)

Комментарий исходника

```
~ Begin ICustomDetailsViewItem
```

<a id="sym-863220"></a>

## FCustomDetailsViewCustomItem::SetNodeType

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 26 · prototype

```
void FCustomDetailsViewCustomItem::SetNodeType(TOptional<EDetailNodeType> InNodeType)
```

[Разбор связанной реализации](symbols-0864.md#sym-863209)

Комментарий исходника

```
~ Begin ICustomDetailsViewCustomItem
```

<a id="sym-863221"></a>

## FCustomDetailsViewCustomItem::SetLabel

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 27 · prototype

```
void FCustomDetailsViewCustomItem::SetLabel(const FText & InLabel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863210)

<a id="sym-863222"></a>

## FCustomDetailsViewCustomItem::SetToolTip

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 28 · prototype

```
void FCustomDetailsViewCustomItem::SetToolTip(const FText & InToolTip)
```

[Разбор связанной реализации](symbols-0864.md#sym-863211)

<a id="sym-863223"></a>

## FCustomDetailsViewCustomItem::SetValueWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 29 · prototype

```
void FCustomDetailsViewCustomItem::SetValueWidget(const TSharedRef<SWidget> & InValueWidget)
```

[Разбор связанной реализации](symbols-0864.md#sym-863212)

<a id="sym-863224"></a>

## FCustomDetailsViewCustomItem::SetExpansionWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 30 · prototype

```
void FCustomDetailsViewCustomItem::SetExpansionWidget(const TSharedRef<SWidget> & InExpansionWidget)
```

[Разбор связанной реализации](symbols-0864.md#sym-863213)

<a id="sym-863225"></a>

## FCustomDetailsViewCustomItem::SetWholeRowWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 31 · prototype

```
void FCustomDetailsViewCustomItem::SetWholeRowWidget(const TSharedRef<SWidget> & InWholeRowWidget)
```

[Разбор связанной реализации](symbols-0864.md#sym-863214)

<a id="sym-863226"></a>

## FCustomDetailsViewCustomItem::AsItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 32 · prototype

```
TSharedRef<ICustomDetailsViewItem> FCustomDetailsViewCustomItem::AsItem()
```

[Разбор связанной реализации](symbols-0864.md#sym-863215)

<a id="sym-863227"></a>

## FCustomDetailsViewCustomItem::InitWidget_Internal

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 37 · prototype

```
void FCustomDetailsViewCustomItem::InitWidget_Internal()
```

[Разбор связанной реализации](symbols-0864.md#sym-863206)

Комментарий исходника

```
~ Begin FCustomDetailsViewItemBase
```

<a id="sym-863228"></a>

## FCustomDetailsViewCustomItem::CreateNameWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewCustomItem.h, строка 40 · prototype

```
void FCustomDetailsViewCustomItem::CreateNameWidget()
```

[Разбор связанной реализации](symbols-0864.md#sym-863207)

<a id="sym-863229"></a>

## FCustomDetailsViewDetailTreeNodeItem::FCustomDetailsViewDetailTreeNodeItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 24 · function

```
FCustomDetailsViewDetailTreeNodeItem::FCustomDetailsViewDetailTreeNodeItem(const TSharedRef<SCustomDetailsView> & InCustomDetailsView,const TSharedPtr<ICustomDetailsViewItem> & InParentItem,const TSharedPtr<IDetailTreeNode> & InDetailTreeNode)
```

AST · строки 24–30

```
27 Инициализирует — : FCustomDetailsViewItemBase(InCustomDetailsView, InParentItem) , DetailTreeNodeWeak(InDetailTreeNode)
29 Пустое тело функции.
```

<a id="sym-863230"></a>

## FCustomDetailsViewDetailTreeNodeItem::~FCustomDetailsViewDetailTreeNodeItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 32 · function

```
FCustomDetailsViewDetailTreeNodeItem::~FCustomDetailsViewDetailTreeNodeItem()
```

AST · строки 32–38

```
34 Если (FSlateApplication::IsInitialized() && UpdateResetToDefaultHandle.IsValid())
36   Вызывает FSlateApplication::Get().OnPostTick().Remove(UpdateResetToDefaultHandle)
```

<a id="sym-863231"></a>

## FCustomDetailsViewDetailTreeNodeItem::RefreshItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 40 · function

```
void FCustomDetailsViewDetailTreeNodeItem::RefreshItemId()
```

AST · строки 40–53

```
42 Объявляет — TSharedPtr<ICustomDetailsViewItem> Parent = ParentWeak.Pin();
43 Вызывает check(Parent.IsValid())
45 Если (TSharedPtr<IDetailTreeNode> DetailTreeNode = DetailTreeNodeWeak.Pin())
47   Записывает в ItemId значение FCustomDetailsViewItemId::MakeFromDetailTreeNode(DetailTreeNode.ToSharedRef(), &Parent->GetItemId())
49 Иначе
51   Записывает в ItemId значение FCustomDetailsViewItemId()
```

<a id="sym-863232"></a>

## FCustomDetailsViewDetailTreeNodeItem::InitWidget_Internal

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 55 · function

```
void FCustomDetailsViewDetailTreeNodeItem::InitWidget_Internal()
```

AST · строки 55–101

```
57 Если (!FSlateApplication::IsInitialized())
59   Завершает вызов без значения
62 Объявляет — TSharedPtr<IDetailTreeNode> DetailTreeNode = DetailTreeNodeWeak.Pin();
64 Если (!DetailTreeNode)
66   Завершает вызов без значения
69 Записывает в PropertyHandle значение DetailTreeNode->CreatePropertyHandle()
70 Записывает в NodeType значение DetailTreeNode->GetNodeType()
72 Объявляет — const FDetailTreeNode* const DetailTreeNodePtr = static_cast<FDetailTreeNode*>(DetailTreeNode.Get());
73 Вызывает DetailTreeNodePtr->GenerateStandaloneWidget(DetailWidgetRow)
75 Объявляет — const TAttribute<bool> CanEditPropertyAttribute = PropertyHandle.IsValid() ? DetailTreeNodePtr->IsPropertyEditingEnabled() : TAttribute<bool>();
79 Объявляет — const TAttribute<bool> EditConditionAttribute = DetailWidgetRow.EditConditionValue;
80 Объявляет — const TAttribute<bool> RowEnabledAttribute = DetailWidgetRow.IsEnabledAttr;
81 Объявляет — const TAttribute<bool> RowValueEnabledAttribute = DetailWidgetRow.IsValueEnabledAttr;
83 Объявляет — const TAttribute<bool> IsEnabledAttribute = TAttribute<bool>::CreateLambda( [CanEditPropertyAttribute, RowEnabledAttribute, EditConditionAttribute]() { return CanEditPropertyAttribute.Get(true) && RowEnabledAttribute.Get(true) && EditConditionAttribute.Get(true); });
91 Объявляет — const TAttribute<bool> IsValueEnabledAttribute = TAttribute<bool>::CreateLambda( [IsEnabledAttribute, RowValueEnabledAttribute]() { return IsEnabledAttribute.Get() && RowValueEnabledAttribute.Get(true); });
98 Вызывает DetailWidgetRow.NameWidget.Widget->SetEnabled(IsEnabledAttribute)
99 Вызывает DetailWidgetRow.ValueWidget.Widget->SetEnabled(IsValueEnabledAttribute)
100 Вызывает DetailWidgetRow.ExtensionWidget.Widget->SetEnabled(IsEnabledAttribute)
```

<a id="sym-863233"></a>

## FCustomDetailsViewDetailTreeNodeItem::InitWidget_Internal::__anon998669a90102

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 85 · function

```
FCustomDetailsViewDetailTreeNodeItem::InitWidget_Internal::__anon998669a90102()
```

Лямбда AST · строки 85–89

```
84 Захват лямбды — [CanEditPropertyAttribute, RowEnabledAttribute, EditConditionAttribute]
86 Возвращает CanEditPropertyAttribute.Get(true) && RowEnabledAttribute.Get(true) && EditConditionAttribute.Get(true)
```

<a id="sym-863234"></a>

## FCustomDetailsViewDetailTreeNodeItem::InitWidget_Internal::__anon998669a90202

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 93 · function

```
FCustomDetailsViewDetailTreeNodeItem::InitWidget_Internal::__anon998669a90202()
```

Лямбда AST · строки 93–96

```
92 Захват лямбды — [IsEnabledAttribute, RowValueEnabledAttribute]
94 Возвращает IsEnabledAttribute.Get() && RowValueEnabledAttribute.Get(true)
```

<a id="sym-863235"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 103 · function

```
TSharedPtr<IDetailsView> FCustomDetailsViewDetailTreeNodeItem::GetDetailsView() const
```

AST · строки 103–123

```
105 Если (const TSharedPtr<IDetailTreeNode> DetailTreeNode = GetRowTreeNode())
107   Возвращает DetailTreeNode->GetNodeDetailsViewSharedPtr()
110 Объявляет — TSharedPtr<ICustomDetailsViewItem> ParentItem = GetParent();
112 Цикл с условием — while (ParentItem.IsValid())
114   Если (TSharedPtr<IDetailsView> DetailsView = ParentItem->GetDetailsView())
116     Возвращает DetailsView
119   Записывает в ParentItem значение ParentItem->GetParent()
122 Возвращает nullptr
```

<a id="sym-863236"></a>

## FCustomDetailsViewDetailTreeNodeItem::SetResetToDefaultOverride

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 125 · function

```
void FCustomDetailsViewDetailTreeNodeItem::SetResetToDefaultOverride(const FResetToDefaultOverride & InOverride)
```

Выполняет присваивание DetailWidgetRow.CustomResetToDefault из InOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в DetailWidgetRow.CustomResetToDefault значение InOverride
```

<a id="sym-863237"></a>

## FCustomDetailsViewDetailTreeNodeItem::CreateGlobalExtensionButtons

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 130 · function

```
void FCustomDetailsViewDetailTreeNodeItem::CreateGlobalExtensionButtons(TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

AST · строки 130–137

```
132 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
133 Объявляет — FOnGenerateGlobalRowExtensionArgs RowExtensionArgs;
134 Записывает в RowExtensionArgs.OwnerTreeNode значение DetailTreeNodeWeak
135 Записывает в RowExtensionArgs.PropertyHandle значение PropertyHandle
136 Вызывает PropertyEditorModule.GetGlobalRowExtensionDelegate().Broadcast(RowExtensionArgs, OutExtensionButtons)
```

<a id="sym-863238"></a>

## FCustomDetailsViewDetailTreeNodeItem::CreateResetToDefaultButton

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 139 · function

```
bool FCustomDetailsViewDetailTreeNodeItem::CreateResetToDefaultButton(FPropertyRowExtensionButton & OutButton)
```

AST · строки 139–155

```
141 Записывает в OutButton.Label значение LOCTEXT("ResetToDefault", "Reset to Default")
142 Записывает в OutButton.ToolTip значение TAttribute<FText>::CreateSP(this, &FCustomDetailsViewDetailTreeNodeItem::GetResetToDefaultToolTip)
143 Записывает в OutButton.Icon значение TAttribute<FSlateIcon>::CreateSP(this, &FCustomDetailsViewDetailTreeNodeItem::GetResetToDefaultIcon)
145 Записывает в OutButton.UIAction значение FUIAction(FExecuteAction::CreateSP(this, &FCustomDetailsViewDetailTreeNodeItem::OnResetToDefaultClicked) , FCanExecuteAction::CreateSP(this, &FCustomDetailsViewDetailTreeNodeItem::CanResetToDefault))
149 Если (!UpdateResetToDefaultHandle.IsValid())
151   Записывает в UpdateResetToDefaultHandle значение FSlateApplication::Get().OnPostTick().AddSP(this, &FCustomDetailsViewDetailTreeNodeItem::UpdateResetToDefault)
154 Возвращает true
```

<a id="sym-863239"></a>

## FCustomDetailsViewDetailTreeNodeItem::SetCreateChildItemDelegate

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 157 · function

```
void FCustomDetailsViewDetailTreeNodeItem::SetCreateChildItemDelegate(FOnCustomDetailsViewGenerateChildItem InDelegate)
```

Выполняет присваивание ChildItemDelegate из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в ChildItemDelegate значение InDelegate
```

<a id="sym-863240"></a>

## FCustomDetailsViewDetailTreeNodeItem::SetCustomizeItemMenuContext

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 162 · function

```
void FCustomDetailsViewDetailTreeNodeItem::SetCustomizeItemMenuContext(FOnCustomDetailsViewCustomizeItemMenuContext InDelegate)
```

Выполняет присваивание ContextMenuDelegate из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в ContextMenuDelegate значение InDelegate
```

<a id="sym-863241"></a>

## FCustomDetailsViewDetailTreeNodeItem::AddExtensionWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 167 · function

```
void FCustomDetailsViewDetailTreeNodeItem::AddExtensionWidget(const TSharedRef<SSplitter> & InSplitter,const FDetailColumnSizeData & InColumnSizeData,const FCustomDetailsViewArgs & InViewArgs)
```

AST · строки 167–218

```
169 Если (GetOverrideWidget(ECustomDetailsViewWidgetType::Extensions).IsValid())
171   Вызывает FCustomDetailsViewItemBase::AddExtensionWidget(InSplitter, InColumnSizeData, InViewArgs)
172   Завершает вызов без значения
175 Объявляет — TArray<FPropertyRowExtensionButton> ExtensionButtons;
178 Если (InViewArgs.bAllowResetToDefault)
180   Объявляет — FPropertyRowExtensionButton ResetToDefaultButton;
182   Если (CreateResetToDefaultButton(ResetToDefaultButton))
184     Вызывает ExtensionButtons.Add(MoveTemp(ResetToDefaultButton))
189 Если (InViewArgs.bAllowGlobalExtensions)
191   Вызывает CreateGlobalExtensionButtons(ExtensionButtons)
196   Если (bKeyframeEnabled)
198     Вызывает FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton(InViewArgs.KeyframeHandler, PropertyHandle, ExtensionButtons)
202 Если (ExtensionButtons.IsEmpty())
204   Завершает вызов без значения
207 Объявляет — TSharedRef<SWidget> ExtensionWidget = CreateExtensionButtonWidget(ExtensionButtons);
209 Вызывает Widgets.Add(ECustomDetailsViewWidgetType::Extensions, ExtensionWidget)
211 Операция — InSplitter->AddSlot() .Value(InColumnSizeData.GetRightColumnWidth()) .MinSize(InColumnSizeData.GetRightColumnMinWidth()) .OnSlotResized(InColumnSizeData.GetOnRightColumnResized()) [ ExtensionWidget ]
```

<a id="sym-863242"></a>

## FCustomDetailsViewDetailTreeNodeItem::MakeEditConditionWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 220 · function

```
TSharedRef<SWidget> FCustomDetailsViewDetailTreeNodeItem::MakeEditConditionWidget()
```

AST · строки 220–226

```
222 Возвращает SNew(SCheckBox) .OnCheckStateChanged(this, &FCustomDetailsViewDetailTreeNodeItem::OnEditConditionCheckChanged) .IsChecked(this, &FCustomDetailsViewDetailTreeNodeItem::GetEditConditionCheckState) .Visibility(this, &FCustomDetailsViewDetailTreeNodeItem::GetEditConditionVisibility)
```

<a id="sym-863243"></a>

## FCustomDetailsViewDetailTreeNodeItem::HasEditConditionToggle

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 228 · function

```
bool FCustomDetailsViewDetailTreeNodeItem::HasEditConditionToggle() const
```

Возвращает результат DetailWidgetRow.OnEditConditionValueChanged.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает DetailWidgetRow.OnEditConditionValueChanged.IsBound()
```

<a id="sym-863244"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetEditConditionVisibility

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 233 · function

```
EVisibility FCustomDetailsViewDetailTreeNodeItem::GetEditConditionVisibility() const
```

AST · строки 233–236

```
235 Возвращает HasEditConditionToggle() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-863245"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetEditConditionCheckState

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 238 · function

```
ECheckBoxState FCustomDetailsViewDetailTreeNodeItem::GetEditConditionCheckState() const
```

AST · строки 238–241

```
240 Возвращает DetailWidgetRow.EditConditionValue.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-863246"></a>

## FCustomDetailsViewDetailTreeNodeItem::OnEditConditionCheckChanged

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 243 · function

```
void FCustomDetailsViewDetailTreeNodeItem::OnEditConditionCheckChanged(ECheckBoxState InCheckState)
```

AST · строки 243–248

```
245 Вызывает checkSlow(HasEditConditionToggle())
246 Объявляет — FScopedTransaction EditConditionChangedTransaction(LOCTEXT("EditConditionChanged", "Edit Condition Changed"));
247 Вызывает DetailWidgetRow.OnEditConditionValueChanged.ExecuteIfBound(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-863247"></a>

## FCustomDetailsViewDetailTreeNodeItem::OnKeyframeClicked

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 250 · function

```
void FCustomDetailsViewDetailTreeNodeItem::OnKeyframeClicked()
```

AST · строки 250–257

```
252 Объявляет — const TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = GetKeyframeHandler();
253 Если (KeyframeHandler.IsValid() && PropertyHandle.IsValid())
255   Вызывает KeyframeHandler->OnKeyPropertyClicked(*PropertyHandle)
```

<a id="sym-863248"></a>

## FCustomDetailsViewDetailTreeNodeItem::IsKeyframeVisible

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 259 · function

```
bool FCustomDetailsViewDetailTreeNodeItem::IsKeyframeVisible() const
```

AST · строки 259–275

```
261 Объявляет — const TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = GetKeyframeHandler();
263 Если (!KeyframeHandler.IsValid() || !PropertyHandle.IsValid())
265   Возвращает false
268 Объявляет — const UClass* const ObjectClass = PropertyHandle->GetOuterBaseClass();
269 Если (ObjectClass == nullptr)
271   Возвращает false
274 Возвращает KeyframeHandler->IsPropertyKeyable(ObjectClass, *PropertyHandle)
```

<a id="sym-863249"></a>

## FCustomDetailsViewDetailTreeNodeItem::IsResetToDefaultVisible

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 277 · function

```
bool FCustomDetailsViewDetailTreeNodeItem::IsResetToDefaultVisible() const
```

AST · строки 277–280

```
279 Возвращает bResetToDefaultVisible
```

<a id="sym-863250"></a>

## FCustomDetailsViewDetailTreeNodeItem::UpdateResetToDefault

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 282 · function

```
void FCustomDetailsViewDetailTreeNodeItem::UpdateResetToDefault(float InDeltaTime)
```

AST · строки 282–301

```
284 Записывает в bResetToDefaultVisible значение false
286 Если (DetailWidgetRow.CustomResetToDefault.IsSet())
288   Записывает в bResetToDefaultVisible значение DetailWidgetRow.CustomResetToDefault.GetValue().IsResetToDefaultVisible(PropertyHandle)
289   Завершает вызов без значения
292 Если (PropertyHandle.IsValid())
294   Если (PropertyHandle->HasMetaData("NoResetToDefault") || PropertyHandle->GetInstanceMetaData("NoResetToDefault"))
296     Записывает в bResetToDefaultVisible значение false
297     Завершает вызов без значения
299   Записывает в bResetToDefaultVisible значение PropertyHandle->CanResetToDefault()
```

<a id="sym-863251"></a>

## FCustomDetailsViewDetailTreeNodeItem::CanResetToDefault

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 303 · function

```
bool FCustomDetailsViewDetailTreeNodeItem::CanResetToDefault() const
```

AST · строки 303–306

```
305 Возвращает IsResetToDefaultVisible() && DetailWidgetRow.ValueWidget.Widget->IsEnabled()
```

<a id="sym-863252"></a>

## FCustomDetailsViewDetailTreeNodeItem::OnResetToDefaultClicked

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 308 · function

```
void FCustomDetailsViewDetailTreeNodeItem::OnResetToDefaultClicked()
```

AST · строки 308–318

```
310 Если (DetailWidgetRow.CustomResetToDefault.IsSet())
312   Вызывает DetailWidgetRow.CustomResetToDefault.GetValue().OnResetToDefaultClicked(PropertyHandle)
314 Иначе
314   Если (PropertyHandle.IsValid())
316     Вызывает PropertyHandle->ResetToDefault()
```

<a id="sym-863253"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetResetToDefaultToolTip

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 320 · function

```
FText FCustomDetailsViewDetailTreeNodeItem::GetResetToDefaultToolTip() const
```

AST · строки 320–325

```
322 Возвращает IsResetToDefaultVisible() ? LOCTEXT("ResetToDefaultPropertyValueToolTip", "Reset this property to its default value.") : FText::GetEmpty()
```

<a id="sym-863254"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetResetToDefaultIcon

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 327 · function

```
FSlateIcon FCustomDetailsViewDetailTreeNodeItem::GetResetToDefaultIcon() const
```

AST · строки 327–335

```
329 Объявляет — static const FSlateIcon ResetIcon_Enabled(FAppStyle::Get().GetStyleSetName(), "PropertyWindow.DiffersFromDefault");
330 Объявляет — static const FSlateIcon ResetIcon_Disabled(FAppStyle::Get().GetStyleSetName(), "NoBrush");
332 Возвращает IsResetToDefaultVisible() ? ResetIcon_Enabled : ResetIcon_Disabled
```

<a id="sym-863255"></a>

## FCustomDetailsViewDetailTreeNodeItem::GenerateContextMenuWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 337 · function

```
TSharedPtr<SWidget> FCustomDetailsViewDetailTreeNodeItem::GenerateContextMenuWidget()
```

AST · строки 337–375

```
339 Объявляет — UToolMenus* Menus = UToolMenus::Get();
341 Вызывает check(Menus)
343 Объявляет — static const FName DetailViewContextMenuName = UE::PropertyEditor::RowContextMenuName;
345 Если (!Menus->IsMenuRegistered(DetailViewContextMenuName))
347   Возвращает nullptr
350 Объявляет — const TSharedPtr<IPropertyHandle> RowPropertyHandle = GetRowPropertyHandle();
352 Если (!RowPropertyHandle.IsValid())
354   Возвращает nullptr
357 Объявляет — UDetailRowMenuContext* RowMenuContext = NewObject<UDetailRowMenuContext>();
358 Вызывает RowMenuContext->PropertyHandles.Add(RowPropertyHandle)
359 Записывает в RowMenuContext->DetailsView значение GetDetailsView()
360 Вызывает RowMenuContext->ForceRefreshWidget().AddSPLambda(this, [this] { RefreshChildren(); })
366 Если (const TSharedPtr<ICustomDetailsView> DetailsView = CustomDetailsViewWeak.Pin())
368   Вызывает ContextMenuDelegate.ExecuteIfBound(DetailsView.ToSharedRef(), AsShared(), RowMenuContext, RowMenuContext->PropertyHandles)
371 Объявляет — FToolMenuContext ToolMenuContext(RowMenuContext);
372 Вызывает ToolMenuContext.AddObject(GetMutableDefault<UCustomDetailsViewMenuContext>())
374 Возвращает Menus->GenerateWidget(DetailViewContextMenuName, ToolMenuContext)
```

<a id="sym-863256"></a>

## FCustomDetailsViewDetailTreeNodeItem::GenerateContextMenuWidget::__anon998669a90302

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 361 · function

```
FCustomDetailsViewDetailTreeNodeItem::GenerateContextMenuWidget::__anon998669a90302
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — [this]
362 Вызывает RefreshChildren()
```

<a id="sym-863257"></a>

## FCustomDetailsViewDetailTreeNodeItem::GenerateCustomChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 377 · function

```
void FCustomDetailsViewDetailTreeNodeItem::GenerateCustomChildren(const TSharedRef<ICustomDetailsViewItem> & InParentItem,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

AST · строки 377–399

```
379 Если (!CustomDetailsViewWeak.IsValid())
381   Завершает вызов без значения
384 Объявляет — const TSharedPtr<IDetailTreeNode> DetailTreeNode = DetailTreeNodeWeak.Pin();
386 Если (!DetailTreeNode.IsValid())
388   Завершает вызов без значения
391 Объявляет — const ECustomDetailsViewNodePropertyFlag ChildNodePropertyFlags = (IsStruct() || HasParentStruct()) ? ECustomDetailsViewNodePropertyFlag::HasParentStruct : ECustomDetailsViewNodePropertyFlag::None;
395 Объявляет — TArray<TSharedRef<IDetailTreeNode>> NodeChildren;
396 Вызывает DetailTreeNode->GetChildren(NodeChildren, /* Ignore Visibility */ true)
398 Вызывает AddChildDetailsTreeNodes(InParentItem, ChildNodePropertyFlags, NodeChildren, OutChildren)
```

<a id="sym-863258"></a>

## FCustomDetailsViewDetailTreeNodeItem::AddChildDetailsTreeNodes

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 401 · function

```
void FCustomDetailsViewDetailTreeNodeItem::AddChildDetailsTreeNodes(const TSharedRef<ICustomDetailsViewItem> & InParentItem,ECustomDetailsViewNodePropertyFlag InNodeChildPropertyFlag,const TArray<TSharedRef<IDetailTreeNode>> & InNodeChildren,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

AST · строки 401–464

```
404 Если (!CustomDetailsViewWeak.IsValid())
406   Завершает вызов без значения
409 Объявляет — const TSharedRef<SCustomDetailsView> CustomDetailsView = CustomDetailsViewWeak.Pin().ToSharedRef();
411 Перебор — for (const TSharedRef<IDetailTreeNode>& ChildTreeNode : InNodeChildren)
413   Объявляет — using namespace UE::CustomDetailsView::Private;
414   Объявляет — const EAllowType AllowType = CustomDetailsView->GetAllowType(InParentItem, ChildTreeNode, InNodeChildPropertyFlag);
417   Если (AllowType == EAllowType::DisallowSelfAndChildren)
419     Переходит к следующей итерации — continue;
423   Если (AllowType == EAllowType::DisallowSelf)
425     Если (ChildItemDelegate.IsBound())
427       Если (TSharedPtr<ICustomDetailsViewItem> CustomChildItem = ChildItemDelegate.Execute(CustomDetailsView, InParentItem, ChildTreeNode))
429         Вызывает CustomChildItem->RefreshItemId()
430         Вызывает CustomChildItem->RefreshChildren(InParentItem)
432         Вызывает OutChildren.Append(CustomChildItem->GetChildren())
434         Переходит к следующей итерации — continue;
438     Объявляет — FCustomDetailsViewDetailTreeNodeItem ChildItem = FCustomDetailsViewDetailTreeNodeItem(CustomDetailsView, InParentItem, ChildTreeNode);
439     Вызывает ChildItem.RefreshItemId()
440     Вызывает ChildItem.RefreshChildren(InParentItem)
442     Вызывает OutChildren.Append(ChildItem.GetChildren())
444     Переходит к следующей итерации — continue;
448   Вызывает check(AllowType == EAllowType::Allowed)
450   Если (ChildItemDelegate.IsBound())
452     Если (TSharedPtr<ICustomDetailsViewItem> CustomChildItem = ChildItemDelegate.Execute(CustomDetailsView, InParentItem, ChildTreeNode))
454       Вызывает CustomChildItem->AddAsChild(InParentItem, OutChildren)
455       Переходит к следующей итерации — continue;
459   Объявляет — TSharedRef<FCustomDetailsViewDetailTreeNodeItem> Item = CustomDetailsView->CreateItem<FCustomDetailsViewDetailTreeNodeItem>(CustomDetailsView , InParentItem, ChildTreeNode);
462   Вызывает Item->AddAsChild(InParentItem, OutChildren)
```

<a id="sym-863259"></a>

## FCustomDetailsViewDetailTreeNodeItem::IsStruct

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 466 · function

```
bool FCustomDetailsViewDetailTreeNodeItem::IsStruct() const
```

AST · строки 466–477

```
468 Если (PropertyHandle.IsValid())
470   Если (FProperty* Property = PropertyHandle->GetProperty())
472     Возвращает Property->IsA<FStructProperty>()
476 Возвращает false
```

<a id="sym-863260"></a>

## FCustomDetailsViewDetailTreeNodeItem::HasParentStruct

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 479 · function

```
bool FCustomDetailsViewDetailTreeNodeItem::HasParentStruct() const
```

AST · строки 479–493

```
481 Цикл — for (TSharedPtr<ICustomDetailsViewItem> Parent = GetParent(); Parent.IsValid(); Parent = Parent->GetParent())
483   Если (Parent->GetItemId().IsType(EDetailNodeType::Item))
485     Если (StaticCastSharedPtr<FCustomDetailsViewDetailTreeNodeItem>(Parent)->IsStruct())
487       Возвращает true
492 Возвращает false
```

<a id="sym-863261"></a>

## FCustomDetailsViewDetailTreeNodeItem::UpdateVisibility

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 495 · function

```
void FCustomDetailsViewDetailTreeNodeItem::UpdateVisibility()
```

AST · строки 495–527

```
497 Если (!PropertyHandle.IsValid() || !PropertyHandle->HasMetaData(TEXT("EditConditionHides")))
499   Вызывает FCustomDetailsViewItemBase::UpdateVisibility()
500   Завершает вызов без значения
503 Записывает в DetailWidgetRow.VisibilityAttr значение TAttribute<EVisibility>::CreateLambda( [ParentWeak = ParentWeak, EditConditionAttribute = DetailWidgetRow.EditConditionValue, OriginalAttr = DetailWidgetRow.VisibilityAttr]() { if (!EditConditionAttribute.Get(true)) { return EVisibility::Collapsed; } if (OriginalAttr.Get(EVisibility::Visible) != EVisibility::Visible) { return EVisibility::Collapsed; } if (TSharedPtr<ICustomDetailsViewItem> Parent = ParentWeak.Pin()) { if (Parent->GetDetailWidgetRow().VisibilityAttr.Get(EVisibility::Visible) != EVisibility::Visible) { return EVisibility::Collapsed; } } return EVisibility::Visible; } )
```

<a id="sym-863262"></a>

## FCustomDetailsViewDetailTreeNodeItem::UpdateVisibility::__anon998669a90402

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.cpp, строка 505 · function

```
FCustomDetailsViewDetailTreeNodeItem::UpdateVisibility::__anon998669a90402()
```

Лямбда AST · строки 505–525

```
504 Захват лямбды — [ParentWeak = ParentWeak, EditConditionAttribute = DetailWidgetRow.EditConditionValue, OriginalAttr = DetailWidgetRow.VisibilityAttr]
506 Если (!EditConditionAttribute.Get(true))
508   Возвращает EVisibility::Collapsed
511 Если (OriginalAttr.Get(EVisibility::Visible) != EVisibility::Visible)
513   Возвращает EVisibility::Collapsed
516 Если (TSharedPtr<ICustomDetailsViewItem> Parent = ParentWeak.Pin())
518   Если (Parent->GetDetailWidgetRow().VisibilityAttr.Get(EVisibility::Visible) != EVisibility::Visible)
520     Возвращает EVisibility::Collapsed
524 Возвращает EVisibility::Visible
```

<a id="sym-863263"></a>

## FCustomDetailsViewDetailTreeNodeItem::FCustomDetailsViewDetailTreeNodeItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 24 · prototype

```
FCustomDetailsViewDetailTreeNodeItem::FCustomDetailsViewDetailTreeNodeItem(const TSharedRef<SCustomDetailsView> & InCustomDetailsView,const TSharedPtr<ICustomDetailsViewItem> & InParentItem,const TSharedPtr<IDetailTreeNode> & InDetailTreeNode)
```

[Разбор связанной реализации](symbols-0864.md#sym-863229)

<a id="sym-863264"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 32 · prototype

```
TSharedPtr<IDetailsView> FCustomDetailsViewDetailTreeNodeItem::GetDetailsView() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863235)

Комментарий исходника

```
~ Begin ICustomDetailsViewItem
```

<a id="sym-863265"></a>

## FCustomDetailsViewDetailTreeNodeItem::RefreshItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 33 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::RefreshItemId()
```

[Разбор связанной реализации](symbols-0864.md#sym-863231)

<a id="sym-863266"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 34 · function

```
const TArray<TSharedPtr<ICustomDetailsViewItem>> & FCustomDetailsViewDetailTreeNodeItem::GetChildren() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Children
```

<a id="sym-863267"></a>

## FCustomDetailsViewDetailTreeNodeItem::SetResetToDefaultOverride

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 35 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::SetResetToDefaultOverride(const FResetToDefaultOverride & InOverride)
```

[Разбор связанной реализации](symbols-0864.md#sym-863236)

<a id="sym-863268"></a>

## FCustomDetailsViewDetailTreeNodeItem::CreateGlobalExtensionButtons

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 36 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::CreateGlobalExtensionButtons(TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

[Разбор связанной реализации](symbols-0864.md#sym-863237)

<a id="sym-863269"></a>

## FCustomDetailsViewDetailTreeNodeItem::CreateResetToDefaultButton

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 37 · prototype

```
bool FCustomDetailsViewDetailTreeNodeItem::CreateResetToDefaultButton(FPropertyRowExtensionButton & OutButton)
```

[Разбор связанной реализации](symbols-0864.md#sym-863238)

<a id="sym-863270"></a>

## FCustomDetailsViewDetailTreeNodeItem::SetCreateChildItemDelegate

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 38 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::SetCreateChildItemDelegate(FOnCustomDetailsViewGenerateChildItem InDelegate)
```

[Разбор связанной реализации](symbols-0864.md#sym-863239)

<a id="sym-863271"></a>

## FCustomDetailsViewDetailTreeNodeItem::SetCustomizeItemMenuContext

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 39 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::SetCustomizeItemMenuContext(FOnCustomDetailsViewCustomizeItemMenuContext InDelegate)
```

[Разбор связанной реализации](symbols-0864.md#sym-863240)

<a id="sym-863272"></a>

## FCustomDetailsViewDetailTreeNodeItem::AddExtensionWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 43 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::AddExtensionWidget(const TSharedRef<SSplitter> & InSplitter,const FDetailColumnSizeData & InColumnSizeData,const FCustomDetailsViewArgs & InViewArgs)
```

[Разбор связанной реализации](symbols-0864.md#sym-863241)

Комментарий исходника

```
~ Begin FCustomDetailsViewItemBase
```

<a id="sym-863273"></a>

## FCustomDetailsViewDetailTreeNodeItem::MakeEditConditionWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 47 · prototype

```
TSharedRef<SWidget> FCustomDetailsViewDetailTreeNodeItem::MakeEditConditionWidget()
```

[Разбор связанной реализации](symbols-0864.md#sym-863242)

<a id="sym-863274"></a>

## FCustomDetailsViewDetailTreeNodeItem::HasEditConditionToggle

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 50 · prototype

```
bool FCustomDetailsViewDetailTreeNodeItem::HasEditConditionToggle() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863243)

<a id="sym-863275"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetEditConditionVisibility

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 51 · prototype

```
EVisibility FCustomDetailsViewDetailTreeNodeItem::GetEditConditionVisibility() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863244)

<a id="sym-863276"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetEditConditionCheckState

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 52 · prototype

```
ECheckBoxState FCustomDetailsViewDetailTreeNodeItem::GetEditConditionCheckState() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863245)

<a id="sym-863277"></a>

## FCustomDetailsViewDetailTreeNodeItem::OnEditConditionCheckChanged

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 53 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::OnEditConditionCheckChanged(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0864.md#sym-863246)

<a id="sym-863278"></a>

## FCustomDetailsViewDetailTreeNodeItem::OnKeyframeClicked

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 55 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::OnKeyframeClicked()
```

[Разбор связанной реализации](symbols-0864.md#sym-863247)

<a id="sym-863279"></a>

## FCustomDetailsViewDetailTreeNodeItem::IsKeyframeVisible

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 56 · prototype

```
bool FCustomDetailsViewDetailTreeNodeItem::IsKeyframeVisible() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863248)

<a id="sym-863280"></a>

## FCustomDetailsViewDetailTreeNodeItem::IsResetToDefaultVisible

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 58 · prototype

```
bool FCustomDetailsViewDetailTreeNodeItem::IsResetToDefaultVisible() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863249)

<a id="sym-863281"></a>

## FCustomDetailsViewDetailTreeNodeItem::UpdateResetToDefault

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 59 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::UpdateResetToDefault(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0864.md#sym-863250)

<a id="sym-863282"></a>

## FCustomDetailsViewDetailTreeNodeItem::OnResetToDefaultClicked

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 61 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::OnResetToDefaultClicked()
```

[Разбор связанной реализации](symbols-0864.md#sym-863252)

<a id="sym-863283"></a>

## FCustomDetailsViewDetailTreeNodeItem::CanResetToDefault

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 62 · prototype

```
bool FCustomDetailsViewDetailTreeNodeItem::CanResetToDefault() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863251)

<a id="sym-863284"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetResetToDefaultToolTip

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 64 · prototype

```
FText FCustomDetailsViewDetailTreeNodeItem::GetResetToDefaultToolTip() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863253)

<a id="sym-863285"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetResetToDefaultIcon

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 65 · prototype

```
FSlateIcon FCustomDetailsViewDetailTreeNodeItem::GetResetToDefaultIcon() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863254)

<a id="sym-863286"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetRowTreeNode

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 67 · function

```
TSharedPtr<IDetailTreeNode> FCustomDetailsViewDetailTreeNodeItem::GetRowTreeNode() const
```

Возвращает результат DetailTreeNodeWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает DetailTreeNodeWeak.Pin()
```

<a id="sym-863287"></a>

## FCustomDetailsViewDetailTreeNodeItem::GetRowPropertyHandle

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 72 · function

```
TSharedPtr<IPropertyHandle> FCustomDetailsViewDetailTreeNodeItem::GetRowPropertyHandle() const
```

AST · строки 72–75

```
74 Возвращает PropertyHandle
```

<a id="sym-863288"></a>

## FCustomDetailsViewDetailTreeNodeItem::AddChildDetailsTreeNodes

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 78 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::AddChildDetailsTreeNodes(const TSharedRef<ICustomDetailsViewItem> & InParentItem,ECustomDetailsViewNodePropertyFlag InNodeChildPropertyFlag,const TArray<TSharedRef<IDetailTreeNode>> & InNodeChildren,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0864.md#sym-863258)

<a id="sym-863289"></a>

## FCustomDetailsViewDetailTreeNodeItem::IsStruct

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 81 · prototype

```
bool FCustomDetailsViewDetailTreeNodeItem::IsStruct() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863259)

<a id="sym-863290"></a>

## FCustomDetailsViewDetailTreeNodeItem::HasParentStruct

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 83 · prototype

```
bool FCustomDetailsViewDetailTreeNodeItem::HasParentStruct() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863260)

<a id="sym-863291"></a>

## FCustomDetailsViewDetailTreeNodeItem::InitWidget_Internal

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 87 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::InitWidget_Internal()
```

[Разбор связанной реализации](symbols-0864.md#sym-863232)

Комментарий исходника

```
Generate details context menu based on property handle
```

<a id="sym-863292"></a>

## FCustomDetailsViewDetailTreeNodeItem::UpdateVisibility

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 88 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0864.md#sym-863261)

<a id="sym-863293"></a>

## FCustomDetailsViewDetailTreeNodeItem::GenerateContextMenuWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 89 · prototype

```
TSharedPtr<SWidget> FCustomDetailsViewDetailTreeNodeItem::GenerateContextMenuWidget()
```

[Разбор связанной реализации](symbols-0864.md#sym-863255)

<a id="sym-863294"></a>

## FCustomDetailsViewDetailTreeNodeItem::GenerateCustomChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewDetailTreeNodeItem.h, строка 90 · prototype

```
void FCustomDetailsViewDetailTreeNodeItem::GenerateCustomChildren(const TSharedRef<ICustomDetailsViewItem> & InParentItem,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0864.md#sym-863257)

<a id="sym-863295"></a>

## UE::CustomDetailsView::Private::GetOptionalSize

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 15 · function

```
TAttribute<FOptionalSize> UE::CustomDetailsView::Private::GetOptionalSize(const TOptional<float> & InOptional)
```

AST · строки 15–22

```
17 Если (InOptional.IsSet())
19   Возвращает FOptionalSize(*InOptional)
21 Возвращает TAttribute<FOptionalSize>()
```

<a id="sym-863296"></a>

## UE::CustomDetailsView::Private::GetBackgroundColorAttribute

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 24 · function

```
TAttribute<FSlateColor> UE::CustomDetailsView::Private::GetBackgroundColorAttribute(TOptional<EDetailNodeType> InNodeType,int32 InIndentLevel,TAttribute<bool> IsHoveredAttribute,float InBackgroundOpacity)
```

AST · строки 24–61

```
29 Если (InNodeType.IsSet() && *InNodeType == EDetailNodeType::Item)
31   Объявляет — static const TArray<int32, TInlineAllocator<5>> Offsets{0, 4, 8, 12};
32   Объявляет — static const int32 OffsetNum = Offsets.Num();
34   Объявляет — int32 ColorIndex = InIndentLevel % OffsetNum;
37   Если ((InIndentLevel / OffsetNum) % 2 != 0)
39     Записывает в ColorIndex значение OffsetNum - 1 - ColorIndex
41   Объявляет — uint8 Offset = Offsets[ColorIndex];
43   Возвращает TAttribute<FSlateColor>::CreateLambda([Offset, IsHoveredAttribute, InBackgroundOpacity]() { static const FColor HeaderColor = FAppStyle::Get().GetSlateColor("Colors.Header").GetSpecifiedColor().ToFColor(true); static const FColor PanelColor = FAppStyle::Get().GetSlateColor("Colors.Panel").GetSpecifiedColor().ToFColor(true); const FColor& BaseColor = IsHoveredAttribute.Get(false) ? HeaderColor : PanelColor; const FColor ColorWithOffset(BaseColor.R + Offset , BaseColor.G + Offset , BaseColor.B + Offset); FLinearColor Color = FLinearColor::FromSRGBColor(ColorWithOffset); Color.A = InBackgroundOpacity; return FSlateColor(Color); })
60 Возвращает TAttribute<FSlateColor>()
```

<a id="sym-863297"></a>

## UE::CustomDetailsView::Private::GetBackgroundColorAttribute::__anon104fde1b0102

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 44 · function

```
UE::CustomDetailsView::Private::GetBackgroundColorAttribute::__anon104fde1b0102()
```

Лямбда AST · строки 44–57

```
43 Захват лямбды — [Offset, IsHoveredAttribute, InBackgroundOpacity]
45 Объявляет — static const FColor HeaderColor = FAppStyle::Get().GetSlateColor("Colors.Header").GetSpecifiedColor().ToFColor(true);
46 Объявляет — static const FColor PanelColor = FAppStyle::Get().GetSlateColor("Colors.Panel").GetSpecifiedColor().ToFColor(true);
48 Объявляет — const FColor& BaseColor = IsHoveredAttribute.Get(false) ? HeaderColor : PanelColor;
50 Объявляет — const FColor ColorWithOffset(BaseColor.R + Offset , BaseColor.G + Offset , BaseColor.B + Offset);
54 Объявляет — FLinearColor Color = FLinearColor::FromSRGBColor(ColorWithOffset);
55 Записывает в Color.A значение InBackgroundOpacity
56 Возвращает FSlateColor(Color)
```

<a id="sym-863298"></a>

## FCustomDetailsViewItemBase::FCustomDetailsViewItemBase

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 64 · function

```
FCustomDetailsViewItemBase::FCustomDetailsViewItemBase(const TSharedRef<SCustomDetailsView> & InCustomDetailsView,const TSharedPtr<ICustomDetailsViewItem> & InParentItem)
```

AST · строки 64–70

```
66 Инициализирует — : CustomDetailsViewWeak(InCustomDetailsView) , ParentWeak(InParentItem) , NodeType(EDetailNodeType::Item)
69 Пустое тело функции.
```

<a id="sym-863299"></a>

## FCustomDetailsViewItemBase::UpdateIndentLevel

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 72 · function

```
void FCustomDetailsViewItemBase::UpdateIndentLevel()
```

AST · строки 72–81

```
74 Записывает в IndentLevel значение -1
75 Объявляет — TSharedPtr<ICustomDetailsViewItem> Parent = ParentWeak.Pin();
76 Цикл с условием — while (Parent.IsValid())
78   Операция — ++IndentLevel
79   Записывает в Parent значение Parent->GetParent()
```

<a id="sym-863300"></a>

## FCustomDetailsViewItemBase::InitWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 83 · function

```
void FCustomDetailsViewItemBase::InitWidget()
```

AST · строки 83–89

```
85 Вызывает UpdateIndentLevel()
86 Вызывает InitWidget_Internal()
87 Вызывает UpdateVisibility()
88 Вызывает RefreshItemId()
```

<a id="sym-863301"></a>

## FCustomDetailsViewItemBase::GenerateChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 91 · function

```
TArray<TSharedPtr<ICustomDetailsViewItem>> FCustomDetailsViewItemBase::GenerateChildren(const TSharedRef<ICustomDetailsViewItem> & InParentItem)
```

AST · строки 91–112

```
93 Объявляет — const TSharedPtr<SCustomDetailsView> CustomDetailsView = CustomDetailsViewWeak.Pin();
95 Если (!CustomDetailsView.IsValid())
97   Возвращает {}
100 Объявляет — const UE::CustomDetailsView::FTreeExtensionType& TreeExtensions = CustomDetailsView->GetTreeExtensions(ItemId);
102 Объявляет — TArray<TSharedPtr<ICustomDetailsViewItem>> OutChildren;
104 Вызывает GatherChildren(InParentItem, TreeExtensions, ECustomDetailsTreeInsertPosition::FirstChild, OutChildren)
106 Вызывает GenerateCustomChildren(InParentItem, OutChildren)
108 Вызывает GatherChildren(InParentItem, TreeExtensions, ECustomDetailsTreeInsertPosition::Child, OutChildren)
109 Вызывает GatherChildren(InParentItem, TreeExtensions, ECustomDetailsTreeInsertPosition::LastChild, OutChildren)
111 Возвращает OutChildren
```

<a id="sym-863302"></a>

## FCustomDetailsViewItemBase::UpdateVisibility

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 114 · function

```
void FCustomDetailsViewItemBase::UpdateVisibility()
```

AST · строки 114–135

```
116 Записывает в DetailWidgetRow.VisibilityAttr значение TAttribute<EVisibility>::CreateLambda( [ParentWeak = ParentWeak, OriginalAttr = DetailWidgetRow.VisibilityAttr]() { if (OriginalAttr.Get(EVisibility::Visible) != EVisibility::Visible) { return EVisibility::Collapsed; } if (TSharedPtr<ICustomDetailsViewItem> Parent = ParentWeak.Pin()) { if (Parent->GetDetailWidgetRow().VisibilityAttr.Get(EVisibility::Visible) != EVisibility::Visible) { return EVisibility::Collapsed; } } return EVisibility::Visible; } )
```

<a id="sym-863303"></a>

## FCustomDetailsViewItemBase::UpdateVisibility::__anon104fde1b0202

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 118 · function

```
FCustomDetailsViewItemBase::UpdateVisibility::__anon104fde1b0202()
```

Лямбда AST · строки 118–133

```
117 Захват лямбды — [ParentWeak = ParentWeak, OriginalAttr = DetailWidgetRow.VisibilityAttr]
119 Если (OriginalAttr.Get(EVisibility::Visible) != EVisibility::Visible)
121   Возвращает EVisibility::Collapsed
124 Если (TSharedPtr<ICustomDetailsViewItem> Parent = ParentWeak.Pin())
126   Если (Parent->GetDetailWidgetRow().VisibilityAttr.Get(EVisibility::Visible) != EVisibility::Visible)
128     Возвращает EVisibility::Collapsed
132 Возвращает EVisibility::Visible
```

<a id="sym-863304"></a>

## FCustomDetailsViewItemBase::GatherChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 137 · function

```
void FCustomDetailsViewItemBase::GatherChildren(const TSharedRef<ICustomDetailsViewItem> & InParentItem,const UE::CustomDetailsView::FTreeExtensionType & InTreeExtensions,ECustomDetailsTreeInsertPosition InPosition,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

AST · строки 137–148

```
141 Если (const TArray<TSharedPtr<ICustomDetailsViewItem>>* ExtensionList = InTreeExtensions.Find(InPosition))
143   Перебор — for (const TSharedPtr<ICustomDetailsViewItem>& Extension : *ExtensionList)
145     Вызывает Extension->AddAsChild(InParentItem, OutChildren)
```

<a id="sym-863305"></a>

## FCustomDetailsViewItemBase::AddAsChild

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 150 · function

```
void FCustomDetailsViewItemBase::AddAsChild(const TSharedRef<ICustomDetailsViewItem> & InParentItem,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

AST · строки 150–170

```
153 Объявляет — const TSharedPtr<SCustomDetailsView> CustomDetailsView = CustomDetailsViewWeak.Pin();
155 Если (!CustomDetailsView.IsValid())
157   Завершает вызов без значения
160 Вызывает SetParent(InParentItem)
161 Вызывает RefreshItemId()
162 Вызывает RefreshChildren(SharedThis(this))
164 Объявляет — const UE::CustomDetailsView::FTreeExtensionType& TreeExtensions = CustomDetailsView->GetTreeExtensions(ItemId);
165 Вызывает GatherChildren(InParentItem, TreeExtensions, ECustomDetailsTreeInsertPosition::Before, OutChildren)
167 Вызывает OutChildren.Add(SharedThis(this))
169 Вызывает GatherChildren(InParentItem, TreeExtensions, ECustomDetailsTreeInsertPosition::After, OutChildren)
```

<a id="sym-863306"></a>

## FCustomDetailsViewItemBase::GetCustomDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 172 · function

```
TSharedPtr<ICustomDetailsView> FCustomDetailsViewItemBase::GetCustomDetailsView() const
```

Возвращает результат CustomDetailsViewWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает CustomDetailsViewWeak.Pin()
```

<a id="sym-863307"></a>

## FCustomDetailsViewItemBase::GetItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 177 · function

```
const FCustomDetailsViewItemId & FCustomDetailsViewItemBase::GetItemId() const
```

Границы Ctags · строки 177–180

```
179 Возвращает ItemId
```

<a id="sym-863308"></a>

## FCustomDetailsViewItemBase::GetRoot

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 182 · function

```
TSharedPtr<ICustomDetailsViewItem> FCustomDetailsViewItemBase::GetRoot() const
```

AST · строки 182–192

```
184 Объявляет — const TSharedPtr<ICustomDetailsViewItem> Parent = ParentWeak.Pin();
186 Если (!Parent.IsValid())
188   Возвращает SharedThis(const_cast<FCustomDetailsViewItemBase*>(this))
191 Возвращает Parent->GetRoot()
```

<a id="sym-863309"></a>

## FCustomDetailsViewItemBase::GetParent

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 194 · function

```
TSharedPtr<ICustomDetailsViewItem> FCustomDetailsViewItemBase::GetParent() const
```

Возвращает результат ParentWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает ParentWeak.Pin()
```

<a id="sym-863310"></a>

## FCustomDetailsViewItemBase::SetParent

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 199 · function

```
void FCustomDetailsViewItemBase::SetParent(TSharedPtr<ICustomDetailsViewItem> InParent)
```

Выполняет присваивание ParentWeak из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в ParentWeak значение InParent
```

<a id="sym-863311"></a>

## FCustomDetailsViewItemBase::GetChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 204 · function

```
const TArray<TSharedPtr<ICustomDetailsViewItem>> & FCustomDetailsViewItemBase::GetChildren() const
```

Границы Ctags · строки 204–207

```
206 Возвращает Children
```

<a id="sym-863312"></a>

## FCustomDetailsViewItemBase::RefreshChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 209 · function

```
void FCustomDetailsViewItemBase::RefreshChildren(TSharedPtr<ICustomDetailsViewItem> InParentOverride)
```

AST · строки 209–219

```
211 Вызывает Children.Reset()
213 Если (!InParentOverride.IsValid())
215   Записывает в InParentOverride значение SharedThis(this)
218 Записывает в Children значение GenerateChildren(InParentOverride.ToSharedRef())
```

<a id="sym-863313"></a>

## FCustomDetailsViewItemBase::GetNodeType

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 221 · function

```
TOptional<EDetailNodeType> FCustomDetailsViewItemBase::GetNodeType() const
```

AST · строки 221–224

```
223 Возвращает NodeType
```

<a id="sym-863314"></a>

## FCustomDetailsViewItemBase::MakeWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 226 · function

```
TSharedRef<SWidget> FCustomDetailsViewItemBase::MakeWidget(const TSharedPtr<SWidget> & InPrependWidget,const TSharedPtr<SWidget> & InOwningWidget)
```

AST · строки 226–333

```
228 Вызывает Widgets.Reset()
230 Объявляет — TSharedPtr<SCustomDetailsView> CustomDetailsView = CustomDetailsViewWeak.Pin();
231 Вызывает check(CustomDetailsView.IsValid())
233 Объявляет — const FCustomDetailsViewArgs& ViewArgs = CustomDetailsView->GetViewArgs();
235 Вызывает check(ViewArgs.ColumnSizeData.IsValid())
236 Объявляет — const FDetailColumnSizeData& ColumnSizeData = *ViewArgs.ColumnSizeData;
238 Объявляет — TSharedRef<SSplitter> Splitter = SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) .HighlightedHandleIndex(ColumnSizeData.GetHoveredSplitterIndex()) .Orientation(Orient_Horizontal);
245 Объявляет — const bool bWholeRowAllowed = ViewArgs.WidgetTypeAllowList.IsAllowed(ECustomDetailsViewWidgetType::WholeRow);
246 Объявляет — const bool bNameAllowed = ViewArgs.WidgetTypeAllowList.IsAllowed(ECustomDetailsViewWidgetType::Name);
247 Объявляет — const bool bValueAllowed = ViewArgs.WidgetTypeAllowList.IsAllowed(ECustomDetailsViewWidgetType::Value);
249 Объявляет — const bool bExtensionsAllowed = (ViewArgs.bAllowResetToDefault || ViewArgs.bAllowGlobalExtensions) && ViewArgs.WidgetTypeAllowList.IsAllowed(ECustomDetailsViewWidgetType::Extensions);
252 Объявляет — const bool bHasWholeRow = bWholeRowAllowed && (OverrideWidgets.Contains(ECustomDetailsViewWidgetType::WholeRow) || (DetailWidgetRow.HasAnyContent() && !DetailWidgetRow.HasNameContent() && !DetailWidgetRow.HasValueContent()));
256 Объявляет — const TSharedRef<SWidget>* OverrideNameWidget = OverrideWidgets.Find(ECustomDetailsViewWidgetType::Name);
257 Объявляет — const TSharedRef<SWidget>* OverrideValueWidget = OverrideWidgets.Find(ECustomDetailsViewWidgetType::Value);
259 Объявляет — const bool bHasName = bNameAllowed && ((OverrideNameWidget && (*OverrideNameWidget) != SNullWidget::NullWidget) || DetailWidgetRow.HasNameContent());
260 Объявляет — const bool bHasValue = bValueAllowed && ((OverrideValueWidget && (*OverrideValueWidget) != SNullWidget::NullWidget) || DetailWidgetRow.HasValueContent());
262 Если (bHasWholeRow)
264   Вызывает AddWholeRowWidget(Splitter, InPrependWidget, ColumnSizeData, ViewArgs.DefaultPadding)
266   Если (bExtensionsAllowed)
268     Вызывает AddExtensionWidget(Splitter, ColumnSizeData, CustomDetailsView->GetViewArgs())
271 Иначе
271   Если (bHasName || bHasValue)
273     Если (bHasName)
275       Вызывает AddNameWidget(Splitter, InPrependWidget, ColumnSizeData, ViewArgs.DefaultPadding)
278     Если (bHasValue)
280       Вызывает AddValueWidget(Splitter, ColumnSizeData, ViewArgs.DefaultPadding)
282       Если (bExtensionsAllowed)
284         Вызывает AddExtensionWidget(Splitter, ColumnSizeData, CustomDetailsView->GetViewArgs())
288   Иначе
290     Возвращает SNullWidget::NullWidget
293 Объявляет — TAttribute<bool> IsHoveredAttribute;
294 Если (InOwningWidget.IsValid())
296   Записывает в IsHoveredAttribute значение TAttribute<bool>(InOwningWidget.ToSharedRef(), &SWidget::IsHovered)
299 Объявляет — const FSlateBrush* NodeBrush = FAppStyle::GetBrush("DetailsView.CategoryMiddle");
300 Если (NodeType.IsSet() && *NodeType == EDetailNodeType::Category)
302   Записывает в NodeBrush значение FAppStyle::GetBrush("DetailsView.CategoryTop")
305 Объявляет — const TAttribute<FSlateColor> BackgroundColorAttribute = UE::CustomDetailsView::Private::GetBackgroundColorAttribute( NodeType , FMath::Max(IndentLevel - 1, 0) , IsHoveredAttribute , ViewArgs.RowBackgroundOpacity);
311 Объявляет — TSharedRef<SWidget> ItemWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.GridLine")) .BorderBackgroundColor(FLinearColor(1.f, 1.f, 1.f, ViewArgs.RowBackgroundOpacity)) .Padding(FMargin(0, 0, 0, 1)) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SBox) .MinDesiredHeight(26.f) [ SNew(SBorder) .BorderImage(NodeBrush) .BorderBackgroundColor(BackgroundColorAttribute) .Padding(0) .OnMouseButtonDown(this, &FCustomDetailsViewItemBase::OnMouseButtonDown) [ Splitter ] ] ];
331 Вызывает ViewArgs.OnItemWidgetGenerated.Broadcast(SharedThis(this))
332 Возвращает ItemWidget
```

<a id="sym-863315"></a>

## FCustomDetailsViewItemBase::GetWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 335 · function

```
TSharedPtr<SWidget> FCustomDetailsViewItemBase::GetWidget(ECustomDetailsViewWidgetType InWidgetType) const
```

AST · строки 335–342

```
337 Если (const TSharedPtr<SWidget>* const FoundWidget = Widgets.Find(InWidgetType))
339   Возвращает *FoundWidget
341 Возвращает nullptr
```

<a id="sym-863316"></a>

## FCustomDetailsViewItemBase::GetOverrideWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 344 · function

```
TSharedPtr<SWidget> FCustomDetailsViewItemBase::GetOverrideWidget(ECustomDetailsViewWidgetType InWidgetType) const
```

AST · строки 344–351

```
346 Если (const TSharedRef<SWidget>* const FoundWidget = OverrideWidgets.Find(InWidgetType))
348   Возвращает *FoundWidget
350 Возвращает nullptr
```

<a id="sym-863317"></a>

## FCustomDetailsViewItemBase::SetOverrideWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 353 · function

```
void FCustomDetailsViewItemBase::SetOverrideWidget(ECustomDetailsViewWidgetType InWidgetType,TSharedPtr<SWidget> InWidget)
```

AST · строки 353–366

```
355 Если (InWidget == nullptr || InWidget == SNullWidget::NullWidget)
357   Если (OverrideWidgets.Contains(InWidgetType))
359     Вызывает OverrideWidgets.Remove(InWidgetType)
362   Завершает вызов без значения
365 Вызывает OverrideWidgets.Add(InWidgetType, InWidget.ToSharedRef())
```

<a id="sym-863318"></a>

## FCustomDetailsViewItemBase::SetKeyframeEnabled

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 368 · function

```
void FCustomDetailsViewItemBase::SetKeyframeEnabled(bool bInKeyframeEnabled)
```

Выполняет присваивание bKeyframeEnabled из bInKeyframeEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 368–371

```
370 Записывает в bKeyframeEnabled значение bInKeyframeEnabled
```

<a id="sym-863319"></a>

## FCustomDetailsViewItemBase::IsWidgetVisible

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 373 · function

```
bool FCustomDetailsViewItemBase::IsWidgetVisible() const
```

AST · строки 373–395

```
375 Перебор — for (const TSharedPtr<ICustomDetailsViewItem>& Child : GetChildren())
377   Если (Child && Child->IsWidgetVisible())
379     Возвращает true
383 Если (DetailWidgetRow.VisibilityAttr.Get(/* Default Value */ EVisibility::Visible) != EVisibility::Visible)
385   Возвращает false
388 Если (DetailWidgetRow.HasColumns())
390   Возвращает (DetailWidgetRow.HasNameContent() && DetailWidgetRow.NameWidget.Widget->GetVisibility().IsVisible()) || (DetailWidgetRow.HasValueContent() && DetailWidgetRow.ValueWidget.Widget->GetVisibility().IsVisible())
394 Возвращает DetailWidgetRow.HasAnyContent() && DetailWidgetRow.WholeRowWidget.Widget->GetVisibility().IsVisible()
```

<a id="sym-863320"></a>

## FCustomDetailsViewItemBase::SetValueWidgetWidthOverride

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 397 · function

```
void FCustomDetailsViewItemBase::SetValueWidgetWidthOverride(TOptional<float> InWidth)
```

Выполняет присваивание ValueWidthOverride из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 397–400

```
399 Записывает в ValueWidthOverride значение InWidth
```

<a id="sym-863321"></a>

## FCustomDetailsViewItemBase::SetEnabledOverride

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 402 · function

```
void FCustomDetailsViewItemBase::SetEnabledOverride(TAttribute<bool> InOverride)
```

Выполняет присваивание EnabledOverride из InOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 402–405

```
404 Записывает в EnabledOverride значение InOverride
```

<a id="sym-863322"></a>

## FCustomDetailsViewItemBase::GetDetailWidgetRow

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 407 · function

```
const FDetailWidgetRow & FCustomDetailsViewItemBase::GetDetailWidgetRow() const
```

Границы Ctags · строки 407–410

```
409 Возвращает DetailWidgetRow
```

<a id="sym-863323"></a>

## FCustomDetailsViewItemBase::CreateResetToDefaultButton

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 412 · function

```
bool FCustomDetailsViewItemBase::CreateResetToDefaultButton(FPropertyRowExtensionButton & OutButton)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 412–415

```
414 Возвращает false
```

<a id="sym-863324"></a>

## FCustomDetailsViewItemBase::CreateGlobalExtensionButtons

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 417 · function

```
void FCustomDetailsViewItemBase::CreateGlobalExtensionButtons(TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

AST · строки 417–419

```
418 Пустое тело функции.
```

<a id="sym-863325"></a>

## FCustomDetailsViewItemBase::CreateExtensionButtonWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 421 · function

```
TSharedRef<SWidget> FCustomDetailsViewItemBase::CreateExtensionButtonWidget(const TArray<FPropertyRowExtensionButton> & InExtensionButtons)
```

AST · строки 421–441

```
423 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<FUICommandList>(), FMultiBoxCustomization::None);
424 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
425 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "DetailsView.ExtensionToolBar")
426 Вызывает ToolbarBuilder.SetIsFocusable(false)
428 Перебор — for (const FPropertyRowExtensionButton& Extension : InExtensionButtons)
430   Вызывает ToolbarBuilder.AddToolBarButton(Extension.UIAction, NAME_None, Extension.Label, Extension.ToolTip, Extension.Icon)
433 Объявляет — TSharedRef<SWidget> ExtensionWidget = SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ ToolbarBuilder.MakeWidget() ];
440 Возвращает ExtensionWidget
```

<a id="sym-863326"></a>

## FCustomDetailsViewItemBase::AddWholeRowWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 443 · function

```
void FCustomDetailsViewItemBase::AddWholeRowWidget(const TSharedRef<SSplitter> & InSplitter,const TSharedPtr<SWidget> & InPrependWidget,const FDetailColumnSizeData & InColumnSizeData,const FMargin & InPadding)
```

AST · строки 443–501

```
446 Объявляет — TSharedPtr<SWidget> WholeRowWidgetInner = DetailWidgetRow.WholeRowWidget.Widget;
448 Если (TSharedPtr<SWidget> OverrideWidget = GetOverrideWidget(ECustomDetailsViewWidgetType::WholeRow))
450   Записывает в WholeRowWidgetInner значение OverrideWidget
453 Если (!WholeRowWidgetInner.IsValid())
455   Завершает вызов без значения
458 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
460 Если (InPrependWidget.IsValid())
462   Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ InPrependWidget.ToSharedRef() ]
471 Операция — HorizontalBox->AddSlot() .FillWidth(1.f) [ WholeRowWidgetInner.ToSharedRef() ]
477 Объявляет — TSharedRef<SWidget> WholeRowWidget = SNew(SBox) .Padding(InPadding) .HAlign(DetailWidgetRow.WholeRowWidget.HorizontalAlignment) .VAlign(DetailWidgetRow.WholeRowWidget.VerticalAlignment) .MinDesiredWidth(UE::CustomDetailsView::Private::GetOptionalSize(DetailWidgetRow.WholeRowWidget.MinWidth)) .MaxDesiredWidth(UE::CustomDetailsView::Private::GetOptionalSize(DetailWidgetRow.WholeRowWidget.MaxWidth)) .Clipping(EWidgetClipping::ClipToBounds) [ HorizontalBox ];
488 Вызывает Widgets.Add(ECustomDetailsViewWidgetType::WholeRow, WholeRowWidget)
490 Если (EnabledOverride.IsSet())
492   Вызывает WholeRowWidget->SetEnabled(EnabledOverride)
495 Операция — InSplitter->AddSlot() .Value(InColumnSizeData.GetWholeRowColumnWidth()) .OnSlotResized(InColumnSizeData.GetOnWholeRowColumnResized()) [ WholeRowWidget ]
```

<a id="sym-863327"></a>

## FCustomDetailsViewItemBase::AddNameWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 503 · function

```
void FCustomDetailsViewItemBase::AddNameWidget(const TSharedRef<SSplitter> & InSplitter,const TSharedPtr<SWidget> & InPrependWidget,const FDetailColumnSizeData & InColumnSizeData,const FMargin & InPadding)
```

AST · строки 503–572

```
505 Объявляет — TSharedPtr<SWidget> NameWidgetInner = DetailWidgetRow.NameWidget.Widget;
507 Если (TSharedPtr<SWidget> OverrideWidget = GetOverrideWidget(ECustomDetailsViewWidgetType::Name))
509   Записывает в NameWidgetInner значение OverrideWidget
512 Если (!NameWidgetInner.IsValid())
514   Завершает вызов без значения
517 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
519 Если (InPrependWidget.IsValid())
521   Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ InPrependWidget.ToSharedRef() ]
531 Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(2.f, 0.f, 0.f, 0.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ MakeEditConditionWidget() ]
541 Операция — HorizontalBox->AddSlot() .FillWidth(1.f) .Padding(2.f, 0.f, 0.f, 0.f) .HAlign(DetailWidgetRow.NameWidget.HorizontalAlignment) .VAlign(DetailWidgetRow.NameWidget.VerticalAlignment) [ NameWidgetInner.ToSharedRef() ]
550 Объявляет — TSharedRef<SWidget> NameWidget = SNew(SBox) .Padding(InPadding) .MinDesiredWidth(UE::CustomDetailsView::Private::GetOptionalSize(DetailWidgetRow.NameWidget.MinWidth)) .MaxDesiredWidth(UE::CustomDetailsView::Private::GetOptionalSize(DetailWidgetRow.NameWidget.MaxWidth)) .Clipping(EWidgetClipping::ClipToBounds) [ HorizontalBox ];
559 Если (EnabledOverride.IsSet())
561   Вызывает HorizontalBox->SetEnabled(EnabledOverride)
564 Вызывает Widgets.Add(ECustomDetailsViewWidgetType::Name, NameWidget)
566 Операция — InSplitter->AddSlot() .Value(InColumnSizeData.GetNameColumnWidth()) .OnSlotResized(InColumnSizeData.GetOnNameColumnResized()) [ NameWidget ]
```

<a id="sym-863328"></a>

## FCustomDetailsViewItemBase::AddValueWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 574 · function

```
void FCustomDetailsViewItemBase::AddValueWidget(const TSharedRef<SSplitter> & InSplitter,const FDetailColumnSizeData & InColumnSizeData,const FMargin & InPadding)
```

AST · строки 574–635

```
576 Объявляет — TSharedPtr<SWidget> ValueWidgetInner = DetailWidgetRow.ValueWidget.Widget;
578 Если (TSharedPtr<SWidget> OverrideWidget = GetOverrideWidget(ECustomDetailsViewWidgetType::Value))
580   Записывает в ValueWidgetInner значение OverrideWidget
581   Записывает в DetailWidgetRow.ValueWidget.HorizontalAlignment значение EHorizontalAlignment::HAlign_Fill
584 Если (!ValueWidgetInner.IsValid())
586   Завершает вызов без значения
589 Объявляет — TSharedPtr<SWidget> ValueWidget;
591 Если (!ValueWidthOverride.IsSet())
593   Записывает в ValueWidget значение SNew(SBox) .Padding(InPadding) .HAlign(DetailWidgetRow.ValueWidget.HorizontalAlignment) .VAlign(DetailWidgetRow.ValueWidget.VerticalAlignment) .MinDesiredWidth(UE::CustomDetailsView::Private::GetOptionalSize(DetailWidgetRow.ValueWidget.MinWidth)) .MaxDesiredWidth(UE::CustomDetailsView::Private::GetOptionalSize(DetailWidgetRow.ValueWidget.MaxWidth)) .Clipping(EWidgetClipping::ClipToBounds) [ ValueWidgetInner.ToSharedRef() ]
604 Иначе
606   Записывает в ValueWidget значение SNew(SBox) .Padding(InPadding) .HAlign(DetailWidgetRow.ValueWidget.HorizontalAlignment) .VAlign(DetailWidgetRow.ValueWidget.VerticalAlignment) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SBox) .HAlign(HAlign_Fill) .MinDesiredWidth(ValueWidthOverride.GetValue()) .MaxDesiredWidth(ValueWidthOverride.GetValue()) [ ValueWidgetInner.ToSharedRef() ] ]
622 Если (EnabledOverride.IsSet())
624   Вызывает ValueWidgetInner->SetEnabled(EnabledOverride)
627 Вызывает Widgets.Add(ECustomDetailsViewWidgetType::Value, ValueWidget)
629 Операция — InSplitter->AddSlot() .Value(InColumnSizeData.GetValueColumnWidth()) .OnSlotResized(InColumnSizeData.GetOnValueColumnResized()) [ ValueWidget.ToSharedRef() ]
```

<a id="sym-863329"></a>

## FCustomDetailsViewItemBase::AddExtensionWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 637 · function

```
void FCustomDetailsViewItemBase::AddExtensionWidget(const TSharedRef<SSplitter> & InSplitter,const FDetailColumnSizeData & InColumnSizeData,const FCustomDetailsViewArgs & InViewArgs)
```

AST · строки 637–660

```
639 Объявляет — TSharedRef<SWidget> ExtensionWidgetInner = SNullWidget::NullWidget;
641 Если (TSharedPtr<SWidget> OverrideWidget = GetOverrideWidget(ECustomDetailsViewWidgetType::Extensions))
643   Записывает в ExtensionWidgetInner значение OverrideWidget.ToSharedRef()
645   Если (EnabledOverride.IsSet())
647     Вызывает ExtensionWidgetInner->SetEnabled(EnabledOverride)
651 Вызывает Widgets.Add(ECustomDetailsViewWidgetType::Extensions, SNullWidget::NullWidget)
653 Операция — InSplitter->AddSlot() .Value(InColumnSizeData.GetRightColumnWidth()) .MinSize(InColumnSizeData.GetRightColumnMinWidth()) .OnSlotResized(InColumnSizeData.GetOnRightColumnResized()) [ ExtensionWidgetInner ]
```

<a id="sym-863330"></a>

## FCustomDetailsViewItemBase::GetKeyframeHandler

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 662 · function

```
TSharedPtr<IDetailKeyframeHandler> FCustomDetailsViewItemBase::GetKeyframeHandler() const
```

AST · строки 662–670

```
664 Если (const TSharedPtr<SCustomDetailsView> CustomDetailsView = CustomDetailsViewWeak.Pin())
666   Возвращает CustomDetailsView->GetViewArgs().KeyframeHandler
669 Возвращает nullptr
```

<a id="sym-863331"></a>

## FCustomDetailsViewItemBase::CanKeyframe

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 672 · function

```
bool FCustomDetailsViewItemBase::CanKeyframe() const
```

AST · строки 672–680

```
674 Если (const TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = GetKeyframeHandler())
676   Возвращает KeyframeHandler->IsPropertyKeyingEnabled()
679 Возвращает false
```

<a id="sym-863332"></a>

## FCustomDetailsViewItemBase::MakeEditConditionWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 682 · function

```
TSharedRef<SWidget> FCustomDetailsViewItemBase::MakeEditConditionWidget()
```

AST · строки 682–685

```
684 Возвращает SNullWidget::NullWidget
```

<a id="sym-863333"></a>

## FCustomDetailsViewItemBase::OnMouseButtonDown

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.cpp, строка 687 · function

```
FReply FCustomDetailsViewItemBase::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 687–706

```
689 Если (InPointerEvent.GetEffectingButton() == EKeys::RightMouseButton)
691   Если (const TSharedPtr<SWidget> MenuContent = GenerateContextMenuWidget())
693     Вызывает FSlateApplication::Get().PushMenu( InPointerEvent.GetWindow(), FWidgetPath(), MenuContent.ToSharedRef(), InPointerEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
701     Возвращает FReply::Handled()
705 Возвращает FReply::Unhandled()
```

<a id="sym-863334"></a>

## UE::CustomDetailsView::Private::GetOptionalSize

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 24 · prototype

```
TAttribute<FOptionalSize> UE::CustomDetailsView::Private::GetOptionalSize(const TOptional<float> & InOptional)
```

[Разбор связанной реализации](symbols-0864.md#sym-863295)

<a id="sym-863335"></a>

## FCustomDetailsViewItemBase::FCustomDetailsViewItemBase

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 30 · prototype

```
FCustomDetailsViewItemBase::FCustomDetailsViewItemBase(const TSharedRef<SCustomDetailsView> & InCustomDetailsView,const TSharedPtr<ICustomDetailsViewItem> & InParentItem=nullptr)
```

[Разбор связанной реализации](symbols-0864.md#sym-863298)

<a id="sym-863336"></a>

## FCustomDetailsViewItemBase::~FCustomDetailsViewItemBase

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 33 · prototype

```
FCustomDetailsViewItemBase::~FCustomDetailsViewItemBase()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-863337"></a>

## FCustomDetailsViewItemBase::UpdateIndentLevel

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 35 · prototype

```
void FCustomDetailsViewItemBase::UpdateIndentLevel()
```

[Разбор связанной реализации](symbols-0864.md#sym-863299)

<a id="sym-863338"></a>

## FCustomDetailsViewItemBase::InitWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 38 · prototype

```
void FCustomDetailsViewItemBase::InitWidget()
```

[Разбор связанной реализации](symbols-0864.md#sym-863300)

Комментарий исходника

```
~ Begin ICustomDetailsViewItem
```

<a id="sym-863339"></a>

## FCustomDetailsViewItemBase::GetCustomDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 39 · prototype

```
TSharedPtr<ICustomDetailsView> FCustomDetailsViewItemBase::GetCustomDetailsView() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863306)

<a id="sym-863340"></a>

## FCustomDetailsViewItemBase::GetDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 40 · function

```
TSharedPtr<IDetailsView> FCustomDetailsViewItemBase::GetDetailsView() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–40

```
40 Возвращает nullptr
```

<a id="sym-863341"></a>

## FCustomDetailsViewItemBase::GetItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 41 · prototype

```
const FCustomDetailsViewItemId & FCustomDetailsViewItemBase::GetItemId() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863307)

<a id="sym-863342"></a>

## FCustomDetailsViewItemBase::GetRoot

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 42 · prototype

```
TSharedPtr<ICustomDetailsViewItem> FCustomDetailsViewItemBase::GetRoot() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863308)

<a id="sym-863343"></a>

## FCustomDetailsViewItemBase::GetParent

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 43 · prototype

```
TSharedPtr<ICustomDetailsViewItem> FCustomDetailsViewItemBase::GetParent() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863309)

<a id="sym-863344"></a>

## FCustomDetailsViewItemBase::SetParent

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 44 · prototype

```
void FCustomDetailsViewItemBase::SetParent(TSharedPtr<ICustomDetailsViewItem> InParent)
```

[Разбор связанной реализации](symbols-0864.md#sym-863310)

<a id="sym-863345"></a>

## FCustomDetailsViewItemBase::GetChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 45 · prototype

```
const TArray<TSharedPtr<ICustomDetailsViewItem>> & FCustomDetailsViewItemBase::GetChildren() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863311)

<a id="sym-863346"></a>

## FCustomDetailsViewItemBase::RefreshChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 46 · prototype

```
void FCustomDetailsViewItemBase::RefreshChildren(TSharedPtr<ICustomDetailsViewItem> InParentOverride=nullptr)
```

[Разбор связанной реализации](symbols-0864.md#sym-863312)

<a id="sym-863347"></a>

## FCustomDetailsViewItemBase::GetNodeType

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 47 · prototype

```
TOptional<EDetailNodeType> FCustomDetailsViewItemBase::GetNodeType() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863313)

<a id="sym-863348"></a>

## FCustomDetailsViewItemBase::AddAsChild

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 48 · prototype

```
void FCustomDetailsViewItemBase::AddAsChild(const TSharedRef<ICustomDetailsViewItem> & InParentItem,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0864.md#sym-863305)

<a id="sym-863349"></a>

## FCustomDetailsViewItemBase::MakeWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 49 · prototype

```
TSharedRef<SWidget> FCustomDetailsViewItemBase::MakeWidget(const TSharedPtr<SWidget> & InPrependWidget,const TSharedPtr<SWidget> & InOwningWidget)
```

[Разбор связанной реализации](symbols-0864.md#sym-863314)

<a id="sym-863350"></a>

## FCustomDetailsViewItemBase::GetWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 50 · prototype

```
TSharedPtr<SWidget> FCustomDetailsViewItemBase::GetWidget(ECustomDetailsViewWidgetType InWidgetType) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863315)

<a id="sym-863351"></a>

## FCustomDetailsViewItemBase::GetOverrideWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 51 · prototype

```
TSharedPtr<SWidget> FCustomDetailsViewItemBase::GetOverrideWidget(ECustomDetailsViewWidgetType InWidgetType) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863316)

<a id="sym-863352"></a>

## FCustomDetailsViewItemBase::SetOverrideWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 52 · prototype

```
void FCustomDetailsViewItemBase::SetOverrideWidget(ECustomDetailsViewWidgetType InWidgetType,TSharedPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0864.md#sym-863317)

<a id="sym-863353"></a>

## FCustomDetailsViewItemBase::SetKeyframeEnabled

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 53 · prototype

```
void FCustomDetailsViewItemBase::SetKeyframeEnabled(bool bInKeyframeEnabled)
```

[Разбор связанной реализации](symbols-0864.md#sym-863318)

<a id="sym-863354"></a>

## FCustomDetailsViewItemBase::SetResetToDefaultOverride

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 54 · function

```
void FCustomDetailsViewItemBase::SetResetToDefaultOverride(const FResetToDefaultOverride & InOverride)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-863355"></a>

## FCustomDetailsViewItemBase::IsWidgetVisible

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 55 · prototype

```
bool FCustomDetailsViewItemBase::IsWidgetVisible() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863319)

<a id="sym-863356"></a>

## FCustomDetailsViewItemBase::SetValueWidgetWidthOverride

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 56 · prototype

```
void FCustomDetailsViewItemBase::SetValueWidgetWidthOverride(TOptional<float> InWidth)
```

[Разбор связанной реализации](symbols-0864.md#sym-863320)

<a id="sym-863357"></a>

## FCustomDetailsViewItemBase::SetEnabledOverride

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 57 · prototype

```
void FCustomDetailsViewItemBase::SetEnabledOverride(TAttribute<bool> InOverride)
```

[Разбор связанной реализации](symbols-0864.md#sym-863321)

<a id="sym-863358"></a>

## FCustomDetailsViewItemBase::GetDetailWidgetRow

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 58 · prototype

```
const FDetailWidgetRow & FCustomDetailsViewItemBase::GetDetailWidgetRow() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863322)

<a id="sym-863359"></a>

## FCustomDetailsViewItemBase::CreateResetToDefaultButton

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 59 · prototype

```
bool FCustomDetailsViewItemBase::CreateResetToDefaultButton(FPropertyRowExtensionButton & OutButton)
```

[Разбор связанной реализации](symbols-0864.md#sym-863323)

<a id="sym-863360"></a>

## FCustomDetailsViewItemBase::CreateGlobalExtensionButtons

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 60 · prototype

```
void FCustomDetailsViewItemBase::CreateGlobalExtensionButtons(TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

[Разбор связанной реализации](symbols-0864.md#sym-863324)

<a id="sym-863361"></a>

## FCustomDetailsViewItemBase::CreateExtensionButtonWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 61 · prototype

```
TSharedRef<SWidget> FCustomDetailsViewItemBase::CreateExtensionButtonWidget(const TArray<FPropertyRowExtensionButton> & InExtensionButtons)
```

[Разбор связанной реализации](symbols-0864.md#sym-863325)

<a id="sym-863362"></a>

## FCustomDetailsViewItemBase::SetCreateChildItemDelegate

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 62 · function

```
void FCustomDetailsViewItemBase::SetCreateChildItemDelegate(FOnCustomDetailsViewGenerateChildItem InDelegate)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-863363"></a>

## FCustomDetailsViewItemBase::SetCustomizeItemMenuContext

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 63 · function

```
void FCustomDetailsViewItemBase::SetCustomizeItemMenuContext(FOnCustomDetailsViewCustomizeItemMenuContext InDelegate)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-863364"></a>

## FCustomDetailsViewItemBase::AddWholeRowWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 66 · prototype

```
void FCustomDetailsViewItemBase::AddWholeRowWidget(const TSharedRef<SSplitter> & InSplitter,const TSharedPtr<SWidget> & InPrependWidget,const FDetailColumnSizeData & InColumnSizeData,const FMargin & InPadding)
```

[Разбор связанной реализации](symbols-0864.md#sym-863326)

<a id="sym-863365"></a>

## FCustomDetailsViewItemBase::AddNameWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 71 · prototype

```
void FCustomDetailsViewItemBase::AddNameWidget(const TSharedRef<SSplitter> & InSplitter,const TSharedPtr<SWidget> & InPrependWidget,const FDetailColumnSizeData & InColumnSizeData,const FMargin & InPadding)
```

[Разбор связанной реализации](symbols-0864.md#sym-863327)

<a id="sym-863366"></a>

## FCustomDetailsViewItemBase::AddValueWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 76 · prototype

```
void FCustomDetailsViewItemBase::AddValueWidget(const TSharedRef<SSplitter> & InSplitter,const FDetailColumnSizeData & InColumnSizeData,const FMargin & InPadding)
```

[Разбор связанной реализации](symbols-0864.md#sym-863328)

<a id="sym-863367"></a>

## FCustomDetailsViewItemBase::AddExtensionWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 80 · prototype

```
void FCustomDetailsViewItemBase::AddExtensionWidget(const TSharedRef<SSplitter> & InSplitter,const FDetailColumnSizeData & InColumnSizeData,const FCustomDetailsViewArgs & InViewArgs)
```

[Разбор связанной реализации](symbols-0864.md#sym-863329)

<a id="sym-863368"></a>

## FCustomDetailsViewItemBase::GetKeyframeHandler

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 84 · prototype

```
TSharedPtr<IDetailKeyframeHandler> FCustomDetailsViewItemBase::GetKeyframeHandler() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863330)

<a id="sym-863369"></a>

## FCustomDetailsViewItemBase::CanKeyframe

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 86 · prototype

```
bool FCustomDetailsViewItemBase::CanKeyframe() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863331)

<a id="sym-863370"></a>

## FCustomDetailsViewItemBase::MakeEditConditionWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 88 · prototype

```
TSharedRef<SWidget> FCustomDetailsViewItemBase::MakeEditConditionWidget()
```

[Разбор связанной реализации](symbols-0864.md#sym-863332)

<a id="sym-863371"></a>

## FCustomDetailsViewItemBase::OnMouseButtonDown

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 91 · prototype

```
FReply FCustomDetailsViewItemBase::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0864.md#sym-863333)

<a id="sym-863372"></a>

## FCustomDetailsViewItemBase::GenerateChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 93 · prototype

```
TArray<TSharedPtr<ICustomDetailsViewItem>> FCustomDetailsViewItemBase::GenerateChildren(const TSharedRef<ICustomDetailsViewItem> & InParentItem)
```

[Разбор связанной реализации](symbols-0864.md#sym-863301)

<a id="sym-863373"></a>

## FCustomDetailsViewItemBase::InitWidget_Internal

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 95 · function

```
void FCustomDetailsViewItemBase::InitWidget_Internal()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-863374"></a>

## FCustomDetailsViewItemBase::UpdateVisibility

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 97 · prototype

```
void FCustomDetailsViewItemBase::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0864.md#sym-863302)

<a id="sym-863375"></a>

## FCustomDetailsViewItemBase::GenerateContextMenuWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 101 · function

```
TSharedPtr<SWidget> FCustomDetailsViewItemBase::GenerateContextMenuWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 101–104

```
103 Возвращает nullptr
```

<a id="sym-863376"></a>

## FCustomDetailsViewItemBase::GenerateCustomChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 106 · function

```
void FCustomDetailsViewItemBase::GenerateCustomChildren(const TSharedRef<ICustomDetailsViewItem> & InParentItem,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

Границы Ctags · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-863377"></a>

## FCustomDetailsViewItemBase::GatherChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemBase.h, строка 108 · prototype

```
void FCustomDetailsViewItemBase::GatherChildren(const TSharedRef<ICustomDetailsViewItem> & InParentItem,const UE::CustomDetailsView::FTreeExtensionType & InTreeExtensions,ECustomDetailsTreeInsertPosition InPosition,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0864.md#sym-863304)

<a id="sym-863378"></a>

## UE::CustomDetailsView::Private::MakeItemName

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemId.cpp, строка 10 · function

```
FString UE::CustomDetailsView::Private::MakeItemName(const FCustomDetailsViewItemId & InParentId,uint32 InItemType,const FString & InItemName)
```

AST · строки 10–43

```
12 Объявляет — FString JoinString = "";
14 Выбор ветви — switch (InParentId.GetItemType())
17   Ветка FCustomDetailsViewItemId::NullItemType
18     Возвращает InItemName
21   Ветка FCustomDetailsViewItemId::CustomItemType
22     Записывает в JoinString значение TEXT("$")
23     Выходит из ближайшего цикла или switch — break;
27   Ветка static_cast<uint32>(EDetailNodeType::Category)
28     Записывает в JoinString значение (InItemType == static_cast<uint32>(EDetailNodeType::Category)) ? TEXT("|") : TEXT(":")
31     Выходит из ближайшего цикла или switch — break;
35   Ветка default
36     Записывает в JoinString значение (InItemType == static_cast<uint32>(EDetailNodeType::Category)) ? TEXT("^") : TEXT(".")
39     Выходит из ближайшего цикла или switch — break;
42 Возвращает InParentId.GetItemName() + JoinString + InItemName
```

<a id="sym-863379"></a>

## FCustomDetailsViewItemId::MakeCategoryId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemId.cpp, строка 46 · function

```
FCustomDetailsViewItemId FCustomDetailsViewItemId::MakeCategoryId(FName InCategoryName,const FCustomDetailsViewItemId * InParentId)
```

AST · строки 46–53

```
48 Возвращает FCustomDetailsViewItemId( static_cast<uint32>(EDetailNodeType::Category), InCategoryName.ToString(), InParentId )
```

<a id="sym-863380"></a>

## FCustomDetailsViewItemId::MakePropertyId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemId.cpp, строка 55 · function

```
FCustomDetailsViewItemId FCustomDetailsViewItemId::MakePropertyId(FProperty * Property)
```

AST · строки 55–66

```
57 Если (Property)
59   Возвращает FCustomDetailsViewItemId( static_cast<uint32>(EDetailNodeType::Item), Property->GetPathName() )
65 Возвращает FCustomDetailsViewItemId()
```

<a id="sym-863381"></a>

## FCustomDetailsViewItemId::MakePropertyId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemId.cpp, строка 68 · function

```
FCustomDetailsViewItemId FCustomDetailsViewItemId::MakePropertyId(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 68–75

```
70 Если (InPropertyHandle.IsValid())
72   Возвращает FCustomDetailsViewItemId::MakePropertyId(InPropertyHandle->GetProperty())
74 Возвращает FCustomDetailsViewItemId()
```

<a id="sym-863382"></a>

## FCustomDetailsViewItemId::MakeCustomId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemId.cpp, строка 77 · function

```
FCustomDetailsViewItemId FCustomDetailsViewItemId::MakeCustomId(FName InItemName,const FCustomDetailsViewItemId * InParentId)
```

AST · строки 77–84

```
79 Возвращает FCustomDetailsViewItemId( CustomItemType, InItemName.ToString(), InParentId )
```

<a id="sym-863383"></a>

## FCustomDetailsViewItemId::MakeFromDetailTreeNode

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemId.cpp, строка 86 · function

```
FCustomDetailsViewItemId FCustomDetailsViewItemId::MakeFromDetailTreeNode(const TSharedRef<IDetailTreeNode> & InDetailTreeNode,const FCustomDetailsViewItemId * InParentId)
```

AST · строки 86–103

```
89 Если (InDetailTreeNode->GetNodeType() == EDetailNodeType::Category)
91   Возвращает FCustomDetailsViewItemId::MakeCategoryId(InDetailTreeNode->GetNodeName(), InParentId)
94 Если (const TSharedPtr<IPropertyHandle> PropertyHandle = InDetailTreeNode->CreatePropertyHandle())
96   Возвращает FCustomDetailsViewItemId::MakePropertyId(PropertyHandle)
99 Возвращает FCustomDetailsViewItemId( static_cast<uint32>(InDetailTreeNode->GetNodeType()), InDetailTreeNode->GetNodeName().ToString() )
```

<a id="sym-863384"></a>

## FCustomDetailsViewItemId::IsType

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemId.cpp, строка 105 · function

```
bool FCustomDetailsViewItemId::IsType(EDetailNodeType InType) const
```

AST · строки 105–108

```
107 Возвращает ItemType == static_cast<uint32>(InType)
```

<a id="sym-863385"></a>

## FCustomDetailsViewItemId::FCustomDetailsViewItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewItemId.cpp, строка 110 · function

```
FCustomDetailsViewItemId::FCustomDetailsViewItemId(uint32 InItemType,const FString & InItemName,const FCustomDetailsViewItemId * InParentId)
```

AST · строки 110–115

```
111 Инициализирует — : ItemName(InParentId ? UE::CustomDetailsView::Private::MakeItemName(*InParentId, InItemType, InItemName) : InItemName) , ItemType(InItemType)
114 Вызывает CalculateTypeHash()
```

<a id="sym-863386"></a>

## FCustomDetailsViewRootItem::FCustomDetailsViewRootItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 11 · function

```
FCustomDetailsViewRootItem::FCustomDetailsViewRootItem(const TSharedRef<SCustomDetailsView> & InCustomDetailsView)
```

AST · строки 11–14

```
12 Инициализирует — : FCustomDetailsViewDetailTreeNodeItem(InCustomDetailsView, nullptr, nullptr)
13 Пустое тело функции.
```

<a id="sym-863387"></a>

## FCustomDetailsViewRootItem::~FCustomDetailsViewRootItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 16 · function

```
FCustomDetailsViewRootItem::~FCustomDetailsViewRootItem()
```

AST · строки 16–25

```
18 Если (PropertyRowGenerator.IsValid())
20   Вызывает PropertyRowGenerator->OnRowsRefreshed().Remove(OnRowsRefreshedHandle)
21   Вызывает PropertyRowGenerator->OnFinishedChangingProperties().Remove(OnFinishedChangeHandle)
22   Вызывает OnRowsRefreshedHandle.Reset()
23   Вызывает OnFinishedChangeHandle.Reset()
```

<a id="sym-863388"></a>

## FCustomDetailsViewRootItem::RefreshItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 27 · function

```
void FCustomDetailsViewRootItem::RefreshItemId()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-863389"></a>

## FCustomDetailsViewRootItem::RefreshChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 31 · function

```
void FCustomDetailsViewRootItem::RefreshChildren(TSharedPtr<ICustomDetailsViewItem> InParentOverride)
```

AST · строки 31–44

```
33 Вызывает Children.Reset()
35 Если (!PropertyRowGenerator.IsValid())
37   Завершает вызов без значения
41 Вызывает ensure(!InParentOverride.IsValid())
43 Записывает в Children значение GenerateChildren(AsShared())
```

<a id="sym-863390"></a>

## FCustomDetailsViewRootItem::MakeWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 46 · function

```
TSharedRef<SWidget> FCustomDetailsViewRootItem::MakeWidget(const TSharedPtr<SWidget> & InPrependWidget,const TSharedPtr<SWidget> & InOwningWidget)
```

AST · строки 46–51

```
49 Вызывает UE_CUSTOM_DETAILS_ROOT_ITEM_NO_ENTRY()
50 Возвращает SNullWidget::NullWidget
```

<a id="sym-863391"></a>

## FCustomDetailsViewRootItem::GetWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 53 · function

```
TSharedPtr<SWidget> FCustomDetailsViewRootItem::GetWidget(ECustomDetailsViewWidgetType InWidgetType) const
```

AST · строки 53–57

```
55 Вызывает UE_CUSTOM_DETAILS_ROOT_ITEM_NO_ENTRY()
56 Возвращает nullptr
```

<a id="sym-863392"></a>

## FCustomDetailsViewRootItem::SetObject

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 59 · function

```
void FCustomDetailsViewRootItem::SetObject(UObject * InObject)
```

AST · строки 59–67

```
61 Объявляет — TArray<UObject*> Objects;
62 Если (IsValid(InObject))
64   Вызывает Objects.Add(InObject)
66 Вызывает SetObjects(Objects)
```

<a id="sym-863393"></a>

## FCustomDetailsViewRootItem::SetObjects

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 69 · function

```
void FCustomDetailsViewRootItem::SetObjects(const TArray<UObject * > & InObjects)
```

AST · строки 69–75

```
71 Если (PropertyRowGenerator.IsValid())
73   Вызывает PropertyRowGenerator->SetObjects(InObjects)
```

<a id="sym-863394"></a>

## FCustomDetailsViewRootItem::SetStruct

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 77 · function

```
void FCustomDetailsViewRootItem::SetStruct(const TSharedPtr<FStructOnScope> & InStruct)
```

AST · строки 77–83

```
79 Если (PropertyRowGenerator.IsValid())
81   Вызывает PropertyRowGenerator->SetStructure(InStruct)
```

<a id="sym-863395"></a>

## FCustomDetailsViewRootItem::FilterItems

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 85 · function

```
bool FCustomDetailsViewRootItem::FilterItems(const TArray<FString> & InFilterStrings)
```

AST · строки 85–94

```
87 Если (PropertyRowGenerator.IsValid())
89   Вызывает PropertyRowGenerator->FilterNodes(InFilterStrings)
93 Возвращает IsWidgetVisible()
```

<a id="sym-863396"></a>

## FCustomDetailsViewRootItem::InitWidget_Internal

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 96 · function

```
void FCustomDetailsViewRootItem::InitWidget_Internal()
```

AST · строки 96–114

```
98 Объявляет — TSharedPtr<SCustomDetailsView> CustomDetailsView = CustomDetailsViewWeak.Pin();
100 Если (!CustomDetailsView.IsValid())
102   Завершает вызов без значения
105 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
107 Записывает в PropertyRowGenerator значение PropertyEditor.CreatePropertyRowGenerator(CustomDetailsView->GetViewArgs().RowGeneratorArgs)
109 Записывает в OnRowsRefreshedHandle значение PropertyRowGenerator->OnRowsRefreshed().AddSP(CustomDetailsView.ToSharedRef() , &SCustomDetailsView::RebuildTree, ECustomDetailsViewBuildType::InstantBuild)
112 Записывает в OnFinishedChangeHandle значение PropertyRowGenerator->OnFinishedChangingProperties().AddSP(CustomDetailsView.ToSharedRef() , &SCustomDetailsView::OnFinishedChangingProperties)
```

<a id="sym-863397"></a>

## FCustomDetailsViewRootItem::GenerateCustomChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.cpp, строка 116 · function

```
void FCustomDetailsViewRootItem::GenerateCustomChildren(const TSharedRef<ICustomDetailsViewItem> & InParentItem,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

AST · строки 116–126

```
118 Если (!CustomDetailsViewWeak.IsValid() || !PropertyRowGenerator.IsValid())
120   Завершает вызов без значения
123 Объявляет — const TArray<TSharedRef<IDetailTreeNode>>& RootTreeNodes = PropertyRowGenerator->GetRootTreeNodes();
125 Вызывает AddChildDetailsTreeNodes(InParentItem, ECustomDetailsViewNodePropertyFlag::None, RootTreeNodes, OutChildren)
```

<a id="sym-863398"></a>

## FCustomDetailsViewRootItem::FCustomDetailsViewRootItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.h, строка 13 · prototype

```
FCustomDetailsViewRootItem::FCustomDetailsViewRootItem(const TSharedRef<SCustomDetailsView> & InCustomDetailsView)
```

[Разбор связанной реализации](symbols-0864.md#sym-863386)

<a id="sym-863399"></a>

## FCustomDetailsViewRootItem::RefreshItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.h, строка 18 · prototype

```
void FCustomDetailsViewRootItem::RefreshItemId()
```

[Разбор связанной реализации](symbols-0864.md#sym-863388)

Комментарий исходника

```
~ Begin ICustomDetailsViewItem
```

<a id="sym-863400"></a>

## FCustomDetailsViewRootItem::RefreshChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.h, строка 19 · prototype

```
void FCustomDetailsViewRootItem::RefreshChildren(TSharedPtr<ICustomDetailsViewItem> InParentOverride=nullptr)
```

[Разбор связанной реализации](symbols-0864.md#sym-863389)

<a id="sym-863401"></a>

## FCustomDetailsViewRootItem::MakeWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.h, строка 20 · prototype

```
TSharedRef<SWidget> FCustomDetailsViewRootItem::MakeWidget(const TSharedPtr<SWidget> & InPrependWidget,const TSharedPtr<SWidget> & InOwningWidget)
```

[Разбор связанной реализации](symbols-0864.md#sym-863390)

<a id="sym-863402"></a>

## FCustomDetailsViewRootItem::GetWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.h, строка 21 · prototype

```
TSharedPtr<SWidget> FCustomDetailsViewRootItem::GetWidget(ECustomDetailsViewWidgetType InWidgetType) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863391)

<a id="sym-863403"></a>

## FCustomDetailsViewRootItem::SetObject

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.h, строка 25 · prototype

```
void FCustomDetailsViewRootItem::SetObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0864.md#sym-863392)

Комментарий исходника

```
~ Begin ICustomDetailsViewBase
```

<a id="sym-863404"></a>

## FCustomDetailsViewRootItem::SetObjects

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.h, строка 26 · prototype

```
void FCustomDetailsViewRootItem::SetObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0864.md#sym-863393)

<a id="sym-863405"></a>

## FCustomDetailsViewRootItem::SetStruct

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.h, строка 27 · prototype

```
void FCustomDetailsViewRootItem::SetStruct(const TSharedPtr<FStructOnScope> & InStruct)
```

[Разбор связанной реализации](symbols-0864.md#sym-863394)

<a id="sym-863406"></a>

## FCustomDetailsViewRootItem::FilterItems

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.h, строка 28 · prototype

```
bool FCustomDetailsViewRootItem::FilterItems(const TArray<FString> & InFilterStrings)
```

[Разбор связанной реализации](symbols-0864.md#sym-863395)

<a id="sym-863407"></a>

## FCustomDetailsViewRootItem::InitWidget_Internal

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.h, строка 33 · prototype

```
void FCustomDetailsViewRootItem::InitWidget_Internal()
```

[Разбор связанной реализации](symbols-0864.md#sym-863396)

Комментарий исходника

```
~ Begin ICustomDetailsViewBase
```

<a id="sym-863408"></a>

## FCustomDetailsViewRootItem::GenerateCustomChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Items/CustomDetailsViewRootItem.h, строка 34 · prototype

```
void FCustomDetailsViewRootItem::GenerateCustomChildren(const TSharedRef<ICustomDetailsViewItem> & InParentItem,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0864.md#sym-863397)

<a id="sym-863409"></a>

## SCustomDetailsView::Construct

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 17 · function

```
void SCustomDetailsView::Construct(const FArguments & InArgs,const FCustomDetailsViewArgs & InCustomDetailsViewArgs)
```

AST · строки 17–53

```
19 Вызывает SetCanTick(false)
21 Записывает в ViewArgs значение InCustomDetailsViewArgs
23 Если (!ViewArgs.ColumnSizeData.IsValid())
25   Записывает в ViewArgs.ColumnSizeData значение MakeShared<FDetailColumnSizeData>()
27   Объявляет — FDetailColumnSizeData& ColumnSizeData = *ViewArgs.ColumnSizeData;
28   Вызывает ColumnSizeData.SetValueColumnWidth(ViewArgs.ValueColumnWidth)
29   Вызывает ColumnSizeData.SetRightColumnMinWidth(ViewArgs.RightColumnMinWidth)
32 Объявляет — const TSharedRef<SCustomDetailsView> This = SharedThis(this);
34 Записывает в RootItem значение MakeShared<FCustomDetailsViewRootItem>(This)
35 Вызывает RootItem->InitWidget()
37 Операция — ChildSlot [ SAssignNew(ViewTree, SCustomDetailsTreeView) .TreeItemsSource(&RootItem->GetChildren()) .OnGetChildren(this, &SCustomDetailsView::OnGetChildren) .OnExpansionChanged(this, &SCustomDetailsView::OnExpansionChanged) .OnSetExpansionRecursive(this, &SCustomDetailsView::SetExpansionRecursive) .OnGenerateRow(this, &SCustomDetailsView::OnGenerateRow) .SelectionMode(ESelectionMode::None) .ExternalScrollbar(ViewArgs.ExternalScrollBar) ]
49 Объявляет — const FLinearColor PanelColor = FSlateColor(EStyleColor::Panel).GetSpecifiedColor();
50 Записывает в BackgroundBrush значение MakeShared<FSlateColorBrush>(FLinearColor(PanelColor.R, PanelColor.G, PanelColor.B, ViewArgs.TableBackgroundOpacity))
51 Вызывает ViewTree->SetBackgroundBrush(BackgroundBrush.Get())
52 Вызывает ViewTree->SetCustomDetailsView(This)
```

<a id="sym-863410"></a>

## SCustomDetailsView::Refresh

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 55 · function

```
void SCustomDetailsView::Refresh()
```

AST · строки 55–78

```
57 Если (!ViewTree.IsValid())
59   Завершает вызов без значения
62 Объявляет — TArray<TSharedPtr<ICustomDetailsViewItem>> ItemsRemaining = RootItem->GetChildren();
65 Цикл с условием — while (!ItemsRemaining.IsEmpty())
67   Объявляет — const TSharedPtr<ICustomDetailsViewItem> Item = ItemsRemaining.Pop();
68   Если (!Item.IsValid())
70     Переходит к следующей итерации — continue;
73   Вызывает ViewTree->SetItemExpansion(Item, ShouldItemExpand(Item))
74   Вызывает ItemsRemaining.Append(Item->GetChildren())
77 Вызывает ViewTree->RequestTreeRefresh()
```

<a id="sym-863411"></a>

## SCustomDetailsView::OnTreeViewRegenerated

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 80 · function

```
void SCustomDetailsView::OnTreeViewRegenerated()
```

Передаёт управление ViewArgs.OnTreeViewRegenerated.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает ViewArgs.OnTreeViewRegenerated.Broadcast()
```

<a id="sym-863412"></a>

## SCustomDetailsView::OnFinishedChangingProperties

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 85 · function

```
void SCustomDetailsView::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

Передаёт управление ViewArgs.OnFinishedChangingProperties.Broadcast с аргументами InPropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает ViewArgs.OnFinishedChangingProperties.Broadcast(InPropertyChangedEvent)
```

<a id="sym-863413"></a>

## SCustomDetailsView::GetAllowType

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 90 · function

```
UE::CustomDetailsView::Private::EAllowType SCustomDetailsView::GetAllowType(const TSharedRef<ICustomDetailsViewItem> & InParentItem,const TSharedRef<IDetailTreeNode> & InDetailTreeNode,ECustomDetailsViewNodePropertyFlag InNodePropertyFlags) const
```

AST · строки 90–130

```
93 Объявляет — using namespace UE::CustomDetailsView::Private;
95 Объявляет — const bool bIgnoreFilters = ViewArgs.bExcludeStructChildPropertiesFromFilters && EnumHasAnyFlags(InNodePropertyFlags, ECustomDetailsViewNodePropertyFlag::HasParentStruct);
98 Объявляет — const EDetailNodeType NodeType = InDetailTreeNode->GetNodeType();
99 Объявляет — const FName NodeName = InDetailTreeNode->GetNodeName();
101 Выбор ветви — switch (NodeType)
103   Ветка EDetailNodeType::Advanced
104     Возвращает EAllowType::DisallowSelf
106   Ветка EDetailNodeType::Category
108     Если (!bIgnoreFilters && !ViewArgs.CategoryAllowList.IsAllowed(NodeName))
110       Возвращает EAllowType::DisallowSelfAndChildren
112     Если (!ViewArgs.bShowCategories)
114       Возвращает EAllowType::DisallowSelf
116     Выходит из ближайшего цикла или switch — break;
118   Ветка default
119     Выходит из ближайшего цикла или switch — break;
122 Объявляет — const FCustomDetailsViewItemId ItemId = FCustomDetailsViewItemId::MakeFromDetailTreeNode(InDetailTreeNode, &InParentItem->GetItemId());
124 Если (!bIgnoreFilters && !ViewArgs.ItemAllowList.IsAllowed(ItemId))
126   Возвращает EAllowType::DisallowSelfAndChildren
129 Возвращает EAllowType::Allowed
```

<a id="sym-863414"></a>

## SCustomDetailsView::OnGetChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 132 · function

```
void SCustomDetailsView::OnGetChildren(TSharedPtr<ICustomDetailsViewItem> InItem,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren) const
```

AST · строки 132–138

```
134 Если (InItem.IsValid())
136   Вызывает OutChildren.Append(InItem->GetChildren())
```

<a id="sym-863415"></a>

## SCustomDetailsView::OnExpansionChanged

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 140 · function

```
void SCustomDetailsView::OnExpansionChanged(TSharedPtr<ICustomDetailsViewItem> InItem,bool bInExpanded)
```

AST · строки 140–166

```
142 Если (!InItem.IsValid())
144   Завершает вызов без значения
147 Если (const ECustomDetailsViewExpansion* Expansion = ViewArgs.ExpansionState.Find(InItem->GetItemId()))
149   Объявляет — const bool bExpanded = *Expansion != ECustomDetailsViewExpansion::Collapsed;
151   Если (bExpanded)
153     Вызывает ViewArgs.ExpansionState.Add(InItem->GetItemId(), bInExpanded ? *Expansion : ECustomDetailsViewExpansion::Collapsed)
155   Иначе
157     Вызывает ViewArgs.ExpansionState.Add(InItem->GetItemId(), bInExpanded ? ECustomDetailsViewExpansion::SelfExpanded : ECustomDetailsViewExpansion::Collapsed)
160 Иначе
162   Вызывает ViewArgs.ExpansionState.Add(InItem->GetItemId(), bInExpanded ? ECustomDetailsViewExpansion::SelfExpanded : ECustomDetailsViewExpansion::Collapsed)
165 Вызывает ViewArgs.OnExpansionStateChanged.Broadcast(InItem.ToSharedRef(), bInExpanded)
```

<a id="sym-863416"></a>

## SCustomDetailsView::SetExpansionRecursive

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 168 · function

```
void SCustomDetailsView::SetExpansionRecursive(TSharedPtr<ICustomDetailsViewItem> InItem,bool bInExpand)
```

AST · строки 168–183

```
170 Если (!InItem.IsValid() || !ViewTree.IsValid())
172   Завершает вызов без значения
175 Вызывает ViewTree->SetItemExpansion(InItem, bInExpand)
176 Перебор — for (const TSharedPtr<ICustomDetailsViewItem>& ChildItem : InItem->GetChildren())
178   Если (ChildItem.IsValid())
180     Вызывает SetExpansionRecursive(ChildItem, bInExpand)
```

<a id="sym-863417"></a>

## SCustomDetailsView::ShouldItemExpand

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 185 · function

```
bool SCustomDetailsView::ShouldItemExpand(const TSharedPtr<ICustomDetailsViewItem> & InItem) const
```

AST · строки 185–221

```
187 Если (!InItem.IsValid())
189   Возвращает false
192 Объявляет — TSharedPtr<ICustomDetailsViewItem> CheckItem = InItem;
194 Тело цикла — do
196   Если (const ECustomDetailsViewExpansion* const FoundExpansionState = ViewArgs.ExpansionState.Find(CheckItem->GetItemId()))
198     Если (CheckItem.Get() == InItem.Get())
200       Если (*FoundExpansionState == ECustomDetailsViewExpansion::Collapsed)
202         Возвращает false
205       Возвращает true
208     Если (*FoundExpansionState == ECustomDetailsViewExpansion::SelfAndChildrenExpanded)
210       Возвращает true
213     Возвращает false
216   Записывает в CheckItem значение CheckItem->GetParent()
194 Условие продолжения — (CheckItem.IsValid() && CheckItem->GetParent())
220 Возвращает ViewArgs.bDefaultItemsExpanded
```

<a id="sym-863418"></a>

## SCustomDetailsView::OnGenerateRow

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 223 · function

```
TSharedRef<ITableRow> SCustomDetailsView::OnGenerateRow(TSharedPtr<ICustomDetailsViewItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable) const
```

Возвращает результат SNew с аргументами SCustomDetailsViewItemRow, InOwnerTable, InItem, ViewArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает SNew(SCustomDetailsViewItemRow, InOwnerTable, InItem, ViewArgs)
```

<a id="sym-863419"></a>

## SCustomDetailsView::SetObject

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 228 · function

```
void SCustomDetailsView::SetObject(UObject * InObject)
```

Передаёт управление RootItem->SetObject с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает RootItem->SetObject(InObject)
```

<a id="sym-863420"></a>

## SCustomDetailsView::SetObjects

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 233 · function

```
void SCustomDetailsView::SetObjects(const TArray<UObject * > & InObjects)
```

Передаёт управление RootItem->SetObjects с аргументами InObjects. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает RootItem->SetObjects(InObjects)
```

<a id="sym-863421"></a>

## SCustomDetailsView::SetStruct

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 238 · function

```
void SCustomDetailsView::SetStruct(const TSharedPtr<FStructOnScope> & InStruct)
```

Передаёт управление RootItem->SetStruct с аргументами InStruct. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает RootItem->SetStruct(InStruct)
```

<a id="sym-863422"></a>

## SCustomDetailsView::GetRootItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 243 · function

```
TSharedRef<ICustomDetailsViewItem> SCustomDetailsView::GetRootItem() const
```

Возвращает результат RootItem.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает RootItem.ToSharedRef()
```

<a id="sym-863423"></a>

## SCustomDetailsView::FindItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 248 · function

```
TSharedPtr<ICustomDetailsViewItem> SCustomDetailsView::FindItem(const FCustomDetailsViewItemId & InItemId) const
```

AST · строки 248–255

```
250 Если (const TSharedRef<ICustomDetailsViewItem>* const FoundItem = ItemMap.Find(InItemId))
252   Возвращает *FoundItem
254 Возвращает nullptr
```

<a id="sym-863424"></a>

## SCustomDetailsView::MakeSubTree

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 257 · function

```
TSharedRef<STreeView<TSharedPtr<ICustomDetailsViewItem>>> SCustomDetailsView::MakeSubTree(const TArray<TSharedPtr<ICustomDetailsViewItem>> * InSourceItems) const
```

AST · строки 257–264

```
259 Возвращает SNew(STreeView<TSharedPtr<ICustomDetailsViewItem>>) .TreeItemsSource(InSourceItems) .OnGetChildren(this, &SCustomDetailsView::OnGetChildren) .OnGenerateRow(this, &SCustomDetailsView::OnGenerateRow) .SelectionMode(ESelectionMode::None)
```

<a id="sym-863425"></a>

## SCustomDetailsView::RebuildTree

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 266 · function

```
void SCustomDetailsView::RebuildTree(ECustomDetailsViewBuildType InBuildType)
```

AST · строки 266–289

```
268 Если (ShouldRebuildImmediately(InBuildType))
270   Записывает в bPendingRebuild значение false
271   Вызывает ItemMap.Reset()
272   Вызывает RootItem->RefreshChildren()
273   Вызывает Refresh()
275 Иначе
275   Если (bPendingRebuild == false)
277     Записывает в bPendingRebuild значение true
278     Объявляет — TWeakPtr<SCustomDetailsView> CustomDetailsViewWeak = SharedThis(this);
279     Вызывает RegisterActiveTimer(0.1f, FWidgetActiveTimerDelegate::CreateLambda([CustomDetailsViewWeak](double, float)->EActiveTimerReturnType { TSharedPtr<SCustomDetailsView> CustomDetailsView = CustomDetailsViewWeak.Pin(); if (CustomDetailsView.IsValid() && CustomDetailsView->bPendingRebuild) { CustomDetailsView->RebuildTree(ECustomDetailsViewBuildType::InstantBuild); } return EActiveTimerReturnType::Stop; }))
```

<a id="sym-863426"></a>

## SCustomDetailsView::RebuildTree::__anon0fa996930102

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 280 · function

```
EActiveTimerReturnType SCustomDetailsView::RebuildTree::__anon0fa996930102(double, float)
```

Лямбда AST · строки 280–287

```
279 Захват лямбды — [CustomDetailsViewWeak]
281 Объявляет — TSharedPtr<SCustomDetailsView> CustomDetailsView = CustomDetailsViewWeak.Pin();
282 Если (CustomDetailsView.IsValid() && CustomDetailsView->bPendingRebuild)
284   Вызывает CustomDetailsView->RebuildTree(ECustomDetailsViewBuildType::InstantBuild)
286 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-863427"></a>

## SCustomDetailsView::ExtendTree

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 291 · function

```
void SCustomDetailsView::ExtendTree(FCustomDetailsViewItemId InHook,ECustomDetailsTreeInsertPosition InPosition,TSharedRef<ICustomDetailsViewItem> InItem)
```

AST · строки 291–294

```
293 Вызывает ExtensionMap.FindOrAdd(InHook).FindOrAdd(InPosition).Emplace(InItem)
```

<a id="sym-863428"></a>

## SCustomDetailsView::GetTreeExtensions

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 296 · function

```
const UE::CustomDetailsView::FTreeExtensionType & SCustomDetailsView::GetTreeExtensions(FCustomDetailsViewItemId InHook) const
```

Границы Ctags · строки 296–305

```
298 Если (const UE::CustomDetailsView::FTreeExtensionType* ItemExtensionMap = ExtensionMap.Find(InHook))
300   Возвращает *ItemExtensionMap
303 Объявляет — static UE::CustomDetailsView::FTreeExtensionType EmptyMap;
304 Возвращает EmptyMap
```

<a id="sym-863429"></a>

## SCustomDetailsView::CreateDetailTreeItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 307 · function

```
TSharedRef<ICustomDetailsViewItem> SCustomDetailsView::CreateDetailTreeItem(TSharedRef<ICustomDetailsViewItem> InParent,TSharedRef<IDetailTreeNode> InDetailTreeNode)
```

AST · строки 307–314

```
310 Объявляет — TSharedRef<ICustomDetailsViewItem> NewItem = MakeShared<FCustomDetailsViewDetailTreeNodeItem>(SharedThis(this), InParent, InDetailTreeNode);
311 Вызывает NewItem->InitWidget()
313 Возвращает NewItem
```

<a id="sym-863430"></a>

## SCustomDetailsView::CreateCustomItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 316 · function

```
TSharedPtr<ICustomDetailsViewCustomItem> SCustomDetailsView::CreateCustomItem(TSharedRef<ICustomDetailsViewItem> InParent,FName InItemName,const FText & InLabel,const FText & InToolTip)
```

AST · строки 316–329

```
318 Если (AddedCustomItems.Contains(InItemName))
320   Возвращает nullptr
323 Объявляет — TSharedRef<ICustomDetailsViewCustomItem> NewCustomItem = MakeShared<FCustomDetailsViewCustomItem>(SharedThis(this), InParent, InItemName, InLabel, InToolTip);
324 Объявляет — TSharedRef<ICustomDetailsViewItem> NewItem = NewCustomItem->AsItem();
325 Вызывает NewItem->InitWidget()
326 Вызывает AddedCustomItems.Add(InItemName, NewItem)
328 Возвращает NewCustomItem
```

<a id="sym-863431"></a>

## SCustomDetailsView::CreateCustomCategoryItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 331 · function

```
TSharedPtr<ICustomDetailsViewCustomCategoryItem> SCustomDetailsView::CreateCustomCategoryItem(TSharedRef<ICustomDetailsViewItem> InParent,FName InItemName,const FText & InLabel,const FText & InToolTip)
```

AST · строки 331–353

```
333 Если (AddedCustomItems.Contains(InItemName))
335   Возвращает nullptr
338 Объявляет — TSharedRef<ICustomDetailsViewCustomCategoryItem> NewCustomCategoryItem = MakeShared<FCustomDetailsViewCustomCategoryItem>(SharedThis(this), InParent, InItemName, InLabel, InToolTip);
339 Объявляет — TSharedRef<ICustomDetailsViewItem> NewItem = NewCustomCategoryItem->AsItem();
340 Вызывает NewItem->InitWidget()
343 Вызывает OnExpansionChanged(NewItem, true)
345 Если (ViewTree.IsValid())
347   Вызывает ViewTree->SetItemExpansion(NewItem, true)
350 Вызывает AddedCustomItems.Add(InItemName, NewItem)
352 Возвращает NewCustomCategoryItem
```

<a id="sym-863432"></a>

## SCustomDetailsView::FindCustomItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 355 · function

```
TSharedPtr<ICustomDetailsViewItem> SCustomDetailsView::FindCustomItem(const FName & InItemName) const
```

AST · строки 355–362

```
357 Если (const TSharedRef<ICustomDetailsViewItem>* const FoundItem = AddedCustomItems.Find(InItemName))
359   Возвращает *FoundItem
361 Возвращает nullptr
```

<a id="sym-863433"></a>

## SCustomDetailsView::FilterItems

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 364 · function

```
bool SCustomDetailsView::FilterItems(const TArray<FString> & InFilterStrings)
```

AST · строки 364–372

```
366 Если (RootItem.IsValid())
368   Возвращает RootItem->FilterItems(InFilterStrings)
371 Возвращает false
```

<a id="sym-863434"></a>

## SCustomDetailsView::GetItemExpansionState

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 374 · function

```
bool SCustomDetailsView::GetItemExpansionState(const FCustomDetailsViewItemId & InItemId,ECustomDetailsViewExpansion & OutExpansion) const
```

AST · строки 374–383

```
376 Если (const ECustomDetailsViewExpansion* State = ViewArgs.ExpansionState.Find(InItemId))
378   Записывает в OutExpansion значение *State
379   Возвращает true
382 Возвращает false
```

<a id="sym-863435"></a>

## SCustomDetailsView::SetItemExpansionState

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 385 · function

```
void SCustomDetailsView::SetItemExpansionState(const FCustomDetailsViewItemId & InItemId,ECustomDetailsViewExpansion InExpansion)
```

AST · строки 385–388

```
387 Записывает в ViewArgs.ExpansionState.FindOrAdd(InItemId) значение InExpansion
```

<a id="sym-863436"></a>

## SCustomDetailsView::ShouldRebuildImmediately

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.cpp, строка 390 · function

```
bool SCustomDetailsView::ShouldRebuildImmediately(ECustomDetailsViewBuildType InBuildType) const
```

AST · строки 390–404

```
392 Выбор ветви — switch (InBuildType)
395   Ветка ECustomDetailsViewBuildType::Auto
396     Возвращает ItemMap.IsEmpty()
398   Ветка ECustomDetailsViewBuildType::InstantBuild
399     Возвращает true
402 Вызывает check(InBuildType == ECustomDetailsViewBuildType::DeferredBuild)
403 Возвращает false
```

<a id="sym-863437"></a>

## SCustomDetailsView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 32 · function

```
SCustomDetailsView::SLATE_BEGIN_ARGS(SCustomDetailsView)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-863438"></a>

## SCustomDetailsView::SLATE_END_ARGS

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 33 · prototype

```
SCustomDetailsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-863439"></a>

## SCustomDetailsView::CreateItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 39 · function

```
TSharedRef<InItemType> SCustomDetailsView::CreateItem(InArgTypes &&...InArgs)
```

AST · строки 39–45

```
41 Объявляет — TSharedRef<InItemType> Item = MakeShared<InItemType>(Forward<InArgTypes>(InArgs)...);
42 Вызывает Item->InitWidget()
43 Вызывает ItemMap.Add(Item->GetItemId(), Item)
44 Возвращает Item
```

<a id="sym-863440"></a>

## SCustomDetailsView::Refresh

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 47 · prototype

```
void SCustomDetailsView::Refresh()
```

[Разбор связанной реализации](symbols-0864.md#sym-863410)

<a id="sym-863441"></a>

## SCustomDetailsView::OnTreeViewRegenerated

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 49 · prototype

```
void SCustomDetailsView::OnTreeViewRegenerated()
```

[Разбор связанной реализации](symbols-0864.md#sym-863411)

<a id="sym-863442"></a>

## SCustomDetailsView::OnFinishedChangingProperties

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 51 · prototype

```
void SCustomDetailsView::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0864.md#sym-863412)

<a id="sym-863443"></a>

## SCustomDetailsView::GetAllowType

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 53 · prototype

```
UE::CustomDetailsView::Private::EAllowType SCustomDetailsView::GetAllowType(const TSharedRef<ICustomDetailsViewItem> & InParentItem,const TSharedRef<IDetailTreeNode> & InDetailTreeNode,ECustomDetailsViewNodePropertyFlag InNodePropertyFlags) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863413)

<a id="sym-863444"></a>

## SCustomDetailsView::OnGetChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 56 · prototype

```
void SCustomDetailsView::OnGetChildren(TSharedPtr<ICustomDetailsViewItem> InItem,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863414)

<a id="sym-863445"></a>

## SCustomDetailsView::OnExpansionChanged

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 58 · prototype

```
void SCustomDetailsView::OnExpansionChanged(TSharedPtr<ICustomDetailsViewItem> InItem,bool bInExpanded)
```

[Разбор связанной реализации](symbols-0864.md#sym-863415)

<a id="sym-863446"></a>

## SCustomDetailsView::SetExpansionRecursive

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 60 · prototype

```
DLLEXPORT void SCustomDetailsView::SetExpansionRecursive(TSharedPtr<ICustomDetailsViewItem> InItem,bool bInExpand)
```

Реализация для этой записи пока не установлена.

<a id="sym-863447"></a>

## SCustomDetailsView::ShouldItemExpand

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 62 · prototype

```
bool SCustomDetailsView::ShouldItemExpand(const TSharedPtr<ICustomDetailsViewItem> & InItem) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863417)

<a id="sym-863448"></a>

## SCustomDetailsView::OnGenerateRow

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 64 · prototype

```
TSharedRef<ITableRow> SCustomDetailsView::OnGenerateRow(TSharedPtr<ICustomDetailsViewItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863418)

<a id="sym-863449"></a>

## SCustomDetailsView::GetViewArgs

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 66 · function

```
const FCustomDetailsViewArgs & SCustomDetailsView::GetViewArgs() const
```

Границы Ctags · строки 66–66

```
66 Возвращает ViewArgs
```

<a id="sym-863450"></a>

## SCustomDetailsView::SetObject

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 69 · prototype

```
void SCustomDetailsView::SetObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0864.md#sym-863419)

Комментарий исходника

```
~ Begin ICustomDetailsViewBase
```

<a id="sym-863451"></a>

## SCustomDetailsView::SetObjects

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 70 · prototype

```
void SCustomDetailsView::SetObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0864.md#sym-863420)

<a id="sym-863452"></a>

## SCustomDetailsView::SetStruct

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 71 · prototype

```
void SCustomDetailsView::SetStruct(const TSharedPtr<FStructOnScope> & InStruct)
```

[Разбор связанной реализации](symbols-0864.md#sym-863421)

<a id="sym-863453"></a>

## SCustomDetailsView::GetRootItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 75 · prototype

```
TSharedRef<ICustomDetailsViewItem> SCustomDetailsView::GetRootItem() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863422)

Комментарий исходника

```
~ Begin ICustomDetailsView
```

<a id="sym-863454"></a>

## SCustomDetailsView::FindItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 76 · prototype

```
TSharedPtr<ICustomDetailsViewItem> SCustomDetailsView::FindItem(const FCustomDetailsViewItemId & InItemId) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863423)

<a id="sym-863455"></a>

## SCustomDetailsView::MakeSubTree

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 77 · prototype

```
TSharedRef<STreeView<TSharedPtr<ICustomDetailsViewItem>>> SCustomDetailsView::MakeSubTree(const TArray<TSharedPtr<ICustomDetailsViewItem>> * InSourceItems) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863424)

<a id="sym-863456"></a>

## SCustomDetailsView::RebuildTree

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 78 · prototype

```
void SCustomDetailsView::RebuildTree(ECustomDetailsViewBuildType InBuildType)
```

[Разбор связанной реализации](symbols-0864.md#sym-863425)

<a id="sym-863457"></a>

## SCustomDetailsView::ExtendTree

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 79 · prototype

```
void SCustomDetailsView::ExtendTree(FCustomDetailsViewItemId InHook,ECustomDetailsTreeInsertPosition InPosition,TSharedRef<ICustomDetailsViewItem> InItem)
```

[Разбор связанной реализации](symbols-0864.md#sym-863427)

<a id="sym-863458"></a>

## SCustomDetailsView::GetTreeExtensions

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 80 · prototype

```
const UE::CustomDetailsView::FTreeExtensionType & SCustomDetailsView::GetTreeExtensions(FCustomDetailsViewItemId InHook) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863428)

<a id="sym-863459"></a>

## SCustomDetailsView::CreateDetailTreeItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 81 · prototype

```
TSharedRef<ICustomDetailsViewItem> SCustomDetailsView::CreateDetailTreeItem(TSharedRef<ICustomDetailsViewItem> InParent,TSharedRef<IDetailTreeNode> InDetailTreeNode)
```

[Разбор связанной реализации](symbols-0864.md#sym-863429)

<a id="sym-863460"></a>

## SCustomDetailsView::CreateCustomItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 82 · prototype

```
TSharedPtr<ICustomDetailsViewCustomItem> SCustomDetailsView::CreateCustomItem(TSharedRef<ICustomDetailsViewItem> InParent,FName InItemName,const FText & InLabel=FText::GetEmpty (),const FText & InToolTip=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0864.md#sym-863430)

<a id="sym-863461"></a>

## SCustomDetailsView::CreateCustomCategoryItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 83 · prototype

```
TSharedPtr<ICustomDetailsViewCustomCategoryItem> SCustomDetailsView::CreateCustomCategoryItem(TSharedRef<ICustomDetailsViewItem> InParent,FName InItemName,const FText & InLabel=FText::GetEmpty (),const FText & InToolTip=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0864.md#sym-863431)

<a id="sym-863462"></a>

## SCustomDetailsView::FindCustomItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 84 · prototype

```
TSharedPtr<ICustomDetailsViewItem> SCustomDetailsView::FindCustomItem(const FName & InItemName) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863432)

<a id="sym-863463"></a>

## SCustomDetailsView::FilterItems

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 85 · prototype

```
bool SCustomDetailsView::FilterItems(const TArray<FString> & InFilterStrings)
```

[Разбор связанной реализации](symbols-0864.md#sym-863433)

<a id="sym-863464"></a>

## SCustomDetailsView::GetItemExpansionState

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 86 · prototype

```
bool SCustomDetailsView::GetItemExpansionState(const FCustomDetailsViewItemId & InItemId,ECustomDetailsViewExpansion & OutExpansion) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863434)

<a id="sym-863465"></a>

## SCustomDetailsView::SetItemExpansionState

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 87 · prototype

```
void SCustomDetailsView::SetItemExpansionState(const FCustomDetailsViewItemId & InItemId,ECustomDetailsViewExpansion InExpansion)
```

[Разбор связанной реализации](symbols-0864.md#sym-863435)

<a id="sym-863466"></a>

## SCustomDetailsView::ShouldRebuildImmediately

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/SCustomDetailsView.h, строка 91 · prototype

```
bool SCustomDetailsView::ShouldRebuildImmediately(ECustomDetailsViewBuildType InBuildType) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863436)

<a id="sym-863467"></a>

## UE::CustomDetailsView::Private::FRegenerateItemsScope::FRegenerateItemsScope

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Slate/SCustomDetailsTreeView.cpp, строка 11 · function

```
UE::CustomDetailsView::Private::FRegenerateItemsScope::FRegenerateItemsScope(TWeakPtr<SCustomDetailsView> InCustomDetailsViewWeak)
```

AST · строки 11–14

```
12 Инициализирует — : CustomDetailsViewWeak(InCustomDetailsViewWeak)
13 Пустое тело функции.
```

<a id="sym-863468"></a>

## UE::CustomDetailsView::Private::FRegenerateItemsScope::~FRegenerateItemsScope

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Slate/SCustomDetailsTreeView.cpp, строка 16 · function

```
UE::CustomDetailsView::Private::FRegenerateItemsScope::~FRegenerateItemsScope()
```

AST · строки 16–22

```
18 Если (TSharedPtr<SCustomDetailsView> CustomDetailsView = CustomDetailsViewWeak.Pin())
20   Вызывает CustomDetailsView->OnTreeViewRegenerated()
```

<a id="sym-863469"></a>

## SCustomDetailsTreeView::SetCustomDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Slate/SCustomDetailsTreeView.cpp, строка 28 · function

```
void SCustomDetailsTreeView::SetCustomDetailsView(const TSharedRef<SCustomDetailsView> & InCustomDetailsView)
```

Выполняет присваивание CustomDetailsViewWeak из InCustomDetailsView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в CustomDetailsViewWeak значение InCustomDetailsView
```

<a id="sym-863470"></a>

## SCustomDetailsTreeView::ReGenerateItems

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Slate/SCustomDetailsTreeView.cpp, строка 33 · function

```
STableViewBase::FReGenerateResults SCustomDetailsTreeView::ReGenerateItems(const FGeometry & MyGeometry)
```

AST · строки 33–37

```
35 Объявляет — UE::CustomDetailsView::Private::FRegenerateItemsScope RegenerateItemsScope(CustomDetailsViewWeak);
36 Возвращает STreeView<TSharedPtr<ICustomDetailsViewItem>>::ReGenerateItems(MyGeometry)
```

<a id="sym-863471"></a>

## SCustomDetailsTreeView::SetCustomDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Slate/SCustomDetailsTreeView.h, строка 14 · prototype

```
void SCustomDetailsTreeView::SetCustomDetailsView(const TSharedRef<SCustomDetailsView> & InCustomDetailsView)
```

[Разбор связанной реализации](symbols-0864.md#sym-863469)

<a id="sym-863472"></a>

## SCustomDetailsTreeView::ReGenerateItems

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Slate/SCustomDetailsTreeView.h, строка 17 · prototype

```
FReGenerateResults SCustomDetailsTreeView::ReGenerateItems(const FGeometry & MyGeometry)
```

[Разбор связанной реализации](symbols-0864.md#sym-863470)

Комментарий исходника

```
~ Begin STableViewBase
```

<a id="sym-863473"></a>

## SCustomDetailsViewItemRow::Construct

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Slate/SCustomDetailsViewItemRow.cpp, строка 10 · function

```
void SCustomDetailsViewItemRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,const TSharedPtr<ICustomDetailsViewItem> & InItem,const FCustomDetailsViewArgs & InViewArgs)
```

AST · строки 10–39

```
15 Вызывает check(InItem.IsValid())
17 Объявляет — TSharedRef<SExpanderArrow> ExpanderArrow = SNew(SExpanderArrow, SharedThis(this)) .StyleSet(InArgs._TableRowArgs._ExpanderStyleSet) .ShouldDrawWires(false) .IndentAmount(InViewArgs.IndentAmount);
22 Записывает в ExpanderArrowWidget значение ExpanderArrow
24 Объявляет — TSharedRef<SWidget> Child = InItem->MakeWidget(ExpanderArrow, SharedThis(this));
26 Если (InItem->GetDetailWidgetRow().VisibilityAttr.IsSet() && Child != SNullWidget::NullWidget)
28   Вызывает Child->SetVisibility(InItem->GetDetailWidgetRow().VisibilityAttr)
31 Вызывает STableRow<TSharedPtr<ICustomDetailsViewItem>>::Construct(STableRow<TSharedPtr<ICustomDetailsViewItem>>::FArguments(InArgs._TableRowArgs) [ Child ] , InOwnerTable)
37 Вызывает SetBorderImage(FAppStyle::GetBrush("WhiteBrush"))
38 Вызывает SetBorderBackgroundColor(FLinearColor(1.f, 1.f, 1.f, InViewArgs.RowBackgroundOpacity))
```

<a id="sym-863474"></a>

## SCustomDetailsViewItemRow::ConstructChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Slate/SCustomDetailsViewItemRow.cpp, строка 41 · function

```
void SCustomDetailsViewItemRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 41–48

```
45 Вызывает check(InOwnerTableMode == ETableViewMode::Tree)
46 Записывает в InnerContentSlot значение nullptr
47 Вызывает SetContent(InContent)
```

<a id="sym-863475"></a>

## SCustomDetailsViewItemRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Slate/SCustomDetailsViewItemRow.h, строка 15 · function

```
SCustomDetailsViewItemRow::SLATE_BEGIN_ARGS(SCustomDetailsViewItemRow)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-863476"></a>

## SCustomDetailsViewItemRow::SLATE_ARGUMENT

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Slate/SCustomDetailsViewItemRow.h, строка 16 · prototype

```
SCustomDetailsViewItemRow::SLATE_ARGUMENT(STableRow<TSharedPtr<ICustomDetailsViewItem>>::FArguments,TableRowArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-863477"></a>

## SCustomDetailsViewItemRow::ConstructChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Private/Slate/SCustomDetailsViewItemRow.h, строка 25 · prototype

```
void SCustomDetailsViewItemRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-0864.md#sym-863474)

Комментарий исходника

```
~ Begin STableRow
```

<a id="sym-863478"></a>

## UE::CustomDetailsView::CContainerKeyable::Requires

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewArgs.h, строка 33 · prototype

```
decltype(Refines<CEqualityComparable,T> (),Refines<CGetTypeHashable,T> ()) UE::CustomDetailsView::CContainerKeyable::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-863479"></a>

## UE::CustomDetailsView::TAllowList::Allow

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewArgs.h, строка 48 · function

```
void UE::CustomDetailsView::TAllowList::Allow(const InItemType & InItem)
```

AST · строки 48–55

```
50 Если (!AllowedItems.IsSet())
52   Записывает в AllowedItems значение TSet<InItemType>()
54 Вызывает AllowedItems->Add(InItem)
```

<a id="sym-863480"></a>

## UE::CustomDetailsView::TAllowList::ResetAllowedItems

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewArgs.h, строка 57 · function

```
void UE::CustomDetailsView::TAllowList::ResetAllowedItems()
```

Передаёт управление AllowedItems.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает AllowedItems.Reset()
```

<a id="sym-863481"></a>

## UE::CustomDetailsView::TAllowList::Disallow

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewArgs.h, строка 62 · function

```
void UE::CustomDetailsView::TAllowList::Disallow(const InItemType & InItem)
```

Передаёт управление DisallowedItems.Add с аргументами InItem. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает DisallowedItems.Add(InItem)
```

<a id="sym-863482"></a>

## UE::CustomDetailsView::TAllowList::ResetDisallowedList

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewArgs.h, строка 67 · function

```
void UE::CustomDetailsView::TAllowList::ResetDisallowedList()
```

Передаёт управление DisallowedItems.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает DisallowedItems.Reset()
```

<a id="sym-863483"></a>

## UE::CustomDetailsView::TAllowList::IsAllowed

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewArgs.h, строка 72 · function

```
bool UE::CustomDetailsView::TAllowList::IsAllowed(const InItemType & InItem) const
```

AST · строки 72–75

```
74 Возвращает !((AllowedItems.IsSet() && !AllowedItems->Contains(InItem)) || DisallowedItems.Contains(InItem))
```

<a id="sym-863484"></a>

## FCustomDetailsViewArgs::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewArgs.h, строка 117 · prototype

```
FCustomDetailsViewArgs::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnExpansionStateChanged,const TSharedRef<ICustomDetailsViewItem> &,bool)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExpansionStateChanged,const TSharedRef<ICustomDetailsViewItem> &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-863485"></a>

## FCustomDetailsViewArgs::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewArgs.h, строка 142 · prototype

```
FCustomDetailsViewArgs::DECLARE_MULTICAST_DELEGATE_OneParam(FOnItemWidgetGenerated,TSharedPtr<ICustomDetailsViewItem>)
```

Явное объявление · строки 142–142

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemWidgetGenerated,TSharedPtr<ICustomDetailsViewItem>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-863486"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewArgs.h, строка 183 · prototype

```
ENUM_CLASS_FLAGS(ECustomDetailsViewNodePropertyFlag)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-863487"></a>

## ICustomDetailsViewModule::Get

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewModule.h, строка 14 · function

```
ICustomDetailsViewModule & ICustomDetailsViewModule::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает FModuleManager::LoadModuleChecked<ICustomDetailsViewModule>("CustomDetailsView")
```

<a id="sym-863488"></a>

## ICustomDetailsViewModule::IsLoaded

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewModule.h, строка 19 · function

```
bool ICustomDetailsViewModule::IsLoaded()
```

AST · строки 19–22

```
21 Возвращает FModuleManager::Get().IsModuleLoaded("CustomDetailsView")
```

<a id="sym-863489"></a>

## ICustomDetailsViewModule::CreateCustomDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewModule.h, строка 24 · prototype

```
TSharedRef<ICustomDetailsView> ICustomDetailsViewModule::CreateCustomDetailsView(const FCustomDetailsViewArgs & InArgs)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863490"></a>

## FCustomDetailsViewSequencerUtils::DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewSequencer.h, строка 18 · prototype

```
FCustomDetailsViewSequencerUtils::DECLARE_DELEGATE_RetVal(TSharedPtr<IDetailKeyframeHandler>,FGetKeyframeHandlerDelegate)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IDetailKeyframeHandler>,FGetKeyframeHandlerDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-863491"></a>

## FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewSequencer.h, строка 20 · prototype

```
UE_API void FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton(const FGetKeyframeHandlerDelegate & InKeyframeHandlerDelegate,TSharedPtr<IPropertyHandle> InPropertyHandle,TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

[Разбор связанной реализации](symbols-0864.md#sym-863186)

<a id="sym-863492"></a>

## FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/CustomDetailsViewSequencer.h, строка 23 · prototype

```
UE_API void FCustomDetailsViewSequencerUtils::CreateSequencerExtensionButton(TWeakPtr<IDetailKeyframeHandler> InKeyframeHandlerWeak,TSharedPtr<IPropertyHandle> InPropertyHandle,TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

[Разбор связанной реализации](symbols-0864.md#sym-863187)

<a id="sym-863493"></a>

## ICustomDetailsViewBase::~ICustomDetailsViewBase

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 45 · prototype

```
ICustomDetailsViewBase::~ICustomDetailsViewBase()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-863494"></a>

## ICustomDetailsViewBase::SetObject

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 47 · prototype

```
void ICustomDetailsViewBase::SetObject(UObject * InObject)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863495"></a>

## ICustomDetailsViewBase::SetObjects

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 49 · prototype

```
void ICustomDetailsViewBase::SetObjects(const TArray<UObject * > & InObjects)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863496"></a>

## ICustomDetailsViewBase::SetStruct

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 51 · prototype

```
void ICustomDetailsViewBase::SetStruct(const TSharedPtr<FStructOnScope> & InStruct)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863497"></a>

## ICustomDetailsViewBase::FilterItems

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 58 · prototype

```
bool ICustomDetailsViewBase::FilterItems(const TArray<FString> & InFilterStrings)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863498"></a>

## ICustomDetailsView::GetRootItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 68 · prototype

```
TSharedRef<ICustomDetailsViewItem> ICustomDetailsView::GetRootItem() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863499"></a>

## ICustomDetailsView::FindItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 75 · prototype

```
TSharedPtr<ICustomDetailsViewItem> ICustomDetailsView::FindItem(const FCustomDetailsViewItemId & InItemId) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863500"></a>

## ICustomDetailsView::MakeSubTree

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 82 · prototype

```
TSharedRef<STreeView<TSharedPtr<ICustomDetailsViewItem>>> ICustomDetailsView::MakeSubTree(const TArray<TSharedPtr<ICustomDetailsViewItem>> * InSourceItems) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863501"></a>

## ICustomDetailsView::RebuildTree

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 85 · prototype

```
void ICustomDetailsView::RebuildTree(ECustomDetailsViewBuildType InBuildType)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863502"></a>

## ICustomDetailsView::ExtendTree

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 88 · prototype

```
void ICustomDetailsView::ExtendTree(FCustomDetailsViewItemId InHook,ECustomDetailsTreeInsertPosition InPosition,TSharedRef<ICustomDetailsViewItem> InItem)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863503"></a>

## ICustomDetailsView::GetTreeExtensions

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 91 · prototype

```
const UE::CustomDetailsView::FTreeExtensionType & ICustomDetailsView::GetTreeExtensions(FCustomDetailsViewItemId InHook) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863504"></a>

## ICustomDetailsView::CreateDetailTreeItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 94 · prototype

```
TSharedRef<ICustomDetailsViewItem> ICustomDetailsView::CreateDetailTreeItem(TSharedRef<ICustomDetailsViewItem> InParent,TSharedRef<IDetailTreeNode> InDetailTreeNode)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863505"></a>

## ICustomDetailsView::CreateCustomItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 97 · prototype

```
TSharedPtr<ICustomDetailsViewCustomItem> ICustomDetailsView::CreateCustomItem(TSharedRef<ICustomDetailsViewItem> InParent,FName InItemName,const FText & InLabel=FText::GetEmpty (),const FText & InToolTip=FText::GetEmpty ())
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863506"></a>

## ICustomDetailsView::CreateCustomCategoryItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 100 · prototype

```
TSharedPtr<ICustomDetailsViewCustomCategoryItem> ICustomDetailsView::CreateCustomCategoryItem(TSharedRef<ICustomDetailsViewItem> InParent,FName InItemName,const FText & InLabel=FText::GetEmpty (),const FText & InToolTip=FText::GetEmpty ())
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863507"></a>

## ICustomDetailsView::FindCustomItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 103 · prototype

```
TSharedPtr<ICustomDetailsViewItem> ICustomDetailsView::FindCustomItem(const FName & InItemName) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863508"></a>

## ICustomDetailsView::GetItemExpansionState

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 106 · prototype

```
bool ICustomDetailsView::GetItemExpansionState(const FCustomDetailsViewItemId & InItemId,ECustomDetailsViewExpansion & OutExpansion) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863509"></a>

## ICustomDetailsView::SetItemExpansionState

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/ICustomDetailsView.h, строка 109 · prototype

```
void ICustomDetailsView::SetItemExpansionState(const FCustomDetailsViewItemId & InItemId,ECustomDetailsViewExpansion InExpansion)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863510"></a>

## FCustomDetailsViewItemId::FCustomDetailsViewItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 17 · prototype

```
FCustomDetailsViewItemId::FCustomDetailsViewItemId()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-863511"></a>

## FCustomDetailsViewItemId::MakeCategoryId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 19 · prototype

```
FCustomDetailsViewItemId FCustomDetailsViewItemId::MakeCategoryId(FName InCategoryName,const FCustomDetailsViewItemId * InParentId=nullptr)
```

[Разбор связанной реализации](symbols-0864.md#sym-863379)

<a id="sym-863512"></a>

## FCustomDetailsViewItemId::MakePropertyId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 21 · prototype

```
FCustomDetailsViewItemId FCustomDetailsViewItemId::MakePropertyId(FProperty * Property)
```

[Разбор связанной реализации](symbols-0864.md#sym-863380)

<a id="sym-863513"></a>

## FCustomDetailsViewItemId::MakePropertyId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 22 · prototype

```
FCustomDetailsViewItemId FCustomDetailsViewItemId::MakePropertyId(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0864.md#sym-863381)

<a id="sym-863514"></a>

## FCustomDetailsViewItemId::MakeCustomId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 23 · prototype

```
FCustomDetailsViewItemId FCustomDetailsViewItemId::MakeCustomId(FName InItemName,const FCustomDetailsViewItemId * InParentId=nullptr)
```

[Разбор связанной реализации](symbols-0864.md#sym-863382)

<a id="sym-863515"></a>

## FCustomDetailsViewItemId::MakePropertyId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 30 · function

```
FCustomDetailsViewItemId FCustomDetailsViewItemId::MakePropertyId(FName InPropertyName)
```

AST · строки 30–44

```
32 Если (TModels<CStaticClassProvider, InOwningStructType>::Value)
34   Возвращает FCustomDetailsViewItemId::MakePropertyId(FindFProperty<FProperty>(InOwningStructType::StaticClass(), InPropertyName))
36 Иначе
36   Если (TModels<CStaticStructProvider, InOwningStructType>::Value)
38     Возвращает FCustomDetailsViewItemId::MakePropertyId(FindFProperty<FProperty>(InOwningStructType::StaticStruct(), InPropertyName))
40   Иначе
42     Возвращает FCustomDetailsViewItemId()
```

<a id="sym-863516"></a>

## FCustomDetailsViewItemId::MakeFromDetailTreeNode

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 46 · prototype

```
FCustomDetailsViewItemId FCustomDetailsViewItemId::MakeFromDetailTreeNode(const TSharedRef<IDetailTreeNode> & InDetailTreeNode,const FCustomDetailsViewItemId * InParentId=nullptr)
```

[Разбор связанной реализации](symbols-0864.md#sym-863383)

<a id="sym-863517"></a>

## GetTypeHash

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 49 · function

```
uint32 GetTypeHash(const FCustomDetailsViewItemId & InItemId)
```

AST · строки 49–52

```
51 Возвращает InItemId.CachedHash
```

<a id="sym-863518"></a>

## FCustomDetailsViewItemId::operator ==

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 54 · function

```
bool FCustomDetailsViewItemId::operator ==(const FCustomDetailsViewItemId & InOtherItemId) const
```

AST · строки 54–59

```
56 Возвращает CachedHash == InOtherItemId.CachedHash && ItemType == InOtherItemId.ItemType && ItemName == InOtherItemId.ItemName
```

<a id="sym-863519"></a>

## FCustomDetailsViewItemId::operator !=

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 61 · function

```
bool FCustomDetailsViewItemId::operator !=(const FCustomDetailsViewItemId & InOtherItemId) const
```

AST · строки 61–64

```
63 Возвращает !(*this == InOtherItemId)
```

<a id="sym-863520"></a>

## FCustomDetailsViewItemId::GetItemName

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 66 · function

```
const FString & FCustomDetailsViewItemId::GetItemName() const
```

Границы Ctags · строки 66–66

```
66 Возвращает ItemName
```

<a id="sym-863521"></a>

## FCustomDetailsViewItemId::GetItemType

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 68 · function

```
uint32 FCustomDetailsViewItemId::GetItemType() const
```

AST · строки 68–68

```
68 Возвращает ItemType
```

<a id="sym-863522"></a>

## FCustomDetailsViewItemId::IsType

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 70 · prototype

```
bool FCustomDetailsViewItemId::IsType(EDetailNodeType InType) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863384)

<a id="sym-863523"></a>

## FCustomDetailsViewItemId::FCustomDetailsViewItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 73 · prototype

```
FCustomDetailsViewItemId::FCustomDetailsViewItemId(uint32 InItemType,const FString & InItemName,const FCustomDetailsViewItemId * InParentId=nullptr)
```

[Разбор связанной реализации](symbols-0864.md#sym-863385)

<a id="sym-863524"></a>

## FCustomDetailsViewItemId::CalculateTypeHash

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/CustomDetailsViewItemId.h, строка 75 · function

```
void FCustomDetailsViewItemId::CalculateTypeHash()
```

AST · строки 75–79

```
77 Записывает в CachedHash значение GetTypeHash(ItemName)
78 Записывает в CachedHash значение HashCombine(CachedHash, ItemType)
```

<a id="sym-863525"></a>

## ICustomDetailsViewCustomCategoryItem::~ICustomDetailsViewCustomCategoryItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomCategoryItem.h, строка 15 · prototype

```
ICustomDetailsViewCustomCategoryItem::~ICustomDetailsViewCustomCategoryItem()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-863526"></a>

## ICustomDetailsViewCustomCategoryItem::SetLabel

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomCategoryItem.h, строка 18 · prototype

```
void ICustomDetailsViewCustomCategoryItem::SetLabel(const FText & InLabel)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863527"></a>

## ICustomDetailsViewCustomCategoryItem::SetToolTip

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomCategoryItem.h, строка 21 · prototype

```
void ICustomDetailsViewCustomCategoryItem::SetToolTip(const FText & InToolTip)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863528"></a>

## ICustomDetailsViewCustomCategoryItem::AsItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomCategoryItem.h, строка 23 · prototype

```
TSharedRef<ICustomDetailsViewItem> ICustomDetailsViewCustomCategoryItem::AsItem()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863529"></a>

## ICustomDetailsViewCustomItem::~ICustomDetailsViewCustomItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomItem.h, строка 16 · prototype

```
ICustomDetailsViewCustomItem::~ICustomDetailsViewCustomItem()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-863530"></a>

## ICustomDetailsViewCustomItem::SetNodeType

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomItem.h, строка 18 · prototype

```
void ICustomDetailsViewCustomItem::SetNodeType(TOptional<EDetailNodeType> InNodeType)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863531"></a>

## ICustomDetailsViewCustomItem::SetLabel

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomItem.h, строка 21 · prototype

```
void ICustomDetailsViewCustomItem::SetLabel(const FText & InLabel)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863532"></a>

## ICustomDetailsViewCustomItem::SetToolTip

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomItem.h, строка 24 · prototype

```
void ICustomDetailsViewCustomItem::SetToolTip(const FText & InToolTip)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863533"></a>

## ICustomDetailsViewCustomItem::SetValueWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomItem.h, строка 27 · prototype

```
void ICustomDetailsViewCustomItem::SetValueWidget(const TSharedRef<SWidget> & InValueWidget)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863534"></a>

## ICustomDetailsViewCustomItem::SetExpansionWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomItem.h, строка 30 · prototype

```
void ICustomDetailsViewCustomItem::SetExpansionWidget(const TSharedRef<SWidget> & InExpansionWidget)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863535"></a>

## ICustomDetailsViewCustomItem::SetWholeRowWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomItem.h, строка 33 · prototype

```
void ICustomDetailsViewCustomItem::SetWholeRowWidget(const TSharedRef<SWidget> & InWholeRowWidget)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863536"></a>

## ICustomDetailsViewCustomItem::AsItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewCustomItem.h, строка 35 · prototype

```
TSharedRef<ICustomDetailsViewItem> ICustomDetailsViewCustomItem::AsItem()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863537"></a>

## ICustomDetailsViewItem::~ICustomDetailsViewItem

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 35 · prototype

```
ICustomDetailsViewItem::~ICustomDetailsViewItem()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-863538"></a>

## ICustomDetailsViewItem::InitWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 38 · prototype

```
void ICustomDetailsViewItem::InitWidget()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863539"></a>

## ICustomDetailsViewItem::GetCustomDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 40 · prototype

```
TSharedPtr<ICustomDetailsView> ICustomDetailsViewItem::GetCustomDetailsView() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863540"></a>

## ICustomDetailsViewItem::GetDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 43 · prototype

```
TSharedPtr<IDetailsView> ICustomDetailsViewItem::GetDetailsView() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863541"></a>

## ICustomDetailsViewItem::RefreshItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 46 · prototype

```
void ICustomDetailsViewItem::RefreshItemId()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863542"></a>

## ICustomDetailsViewItem::GetItemId

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 49 · prototype

```
const FCustomDetailsViewItemId & ICustomDetailsViewItem::GetItemId() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863543"></a>

## ICustomDetailsViewItem::RefreshChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 52 · prototype

```
void ICustomDetailsViewItem::RefreshChildren(TSharedPtr<ICustomDetailsViewItem> InParentOverride=nullptr)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863544"></a>

## ICustomDetailsViewItem::GetRoot

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 54 · prototype

```
TSharedPtr<ICustomDetailsViewItem> ICustomDetailsViewItem::GetRoot() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863545"></a>

## ICustomDetailsViewItem::GetParent

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 56 · prototype

```
TSharedPtr<ICustomDetailsViewItem> ICustomDetailsViewItem::GetParent() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863546"></a>

## ICustomDetailsViewItem::SetParent

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 58 · prototype

```
void ICustomDetailsViewItem::SetParent(TSharedPtr<ICustomDetailsViewItem> InParent)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863547"></a>

## ICustomDetailsViewItem::GetChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 60 · prototype

```
const TArray<TSharedPtr<ICustomDetailsViewItem>> & ICustomDetailsViewItem::GetChildren() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863548"></a>

## ICustomDetailsViewItem::GetNodeType

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 62 · prototype

```
TOptional<EDetailNodeType> ICustomDetailsViewItem::GetNodeType() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863549"></a>

## ICustomDetailsViewItem::AddAsChild

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 65 · prototype

```
void ICustomDetailsViewItem::AddAsChild(const TSharedRef<ICustomDetailsViewItem> & InParentItem,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863550"></a>

## ICustomDetailsViewItem::MakeWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 72 · prototype

```
TSharedRef<SWidget> ICustomDetailsViewItem::MakeWidget(const TSharedPtr<SWidget> & InPrependWidget=nullptr,const TSharedPtr<SWidget> & InOwningWidget=nullptr)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863551"></a>

## ICustomDetailsViewItem::GetWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 80 · prototype

```
TSharedPtr<SWidget> ICustomDetailsViewItem::GetWidget(ECustomDetailsViewWidgetType InWidgetType) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863552"></a>

## ICustomDetailsViewItem::GetOverrideWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 85 · prototype

```
TSharedPtr<SWidget> ICustomDetailsViewItem::GetOverrideWidget(ECustomDetailsViewWidgetType InWidgetType) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863553"></a>

## ICustomDetailsViewItem::SetOverrideWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 91 · prototype

```
void ICustomDetailsViewItem::SetOverrideWidget(ECustomDetailsViewWidgetType InWidgetType,TSharedPtr<SWidget> InWidget)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863554"></a>

## ICustomDetailsViewItem::SetKeyframeEnabled

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 94 · prototype

```
void ICustomDetailsViewItem::SetKeyframeEnabled(bool bInKeyframeEnabled)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863555"></a>

## ICustomDetailsViewItem::SetResetToDefaultOverride

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 97 · prototype

```
void ICustomDetailsViewItem::SetResetToDefaultOverride(const FResetToDefaultOverride & InOverride)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863556"></a>

## ICustomDetailsViewItem::IsWidgetVisible

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 100 · prototype

```
bool ICustomDetailsViewItem::IsWidgetVisible() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863557"></a>

## ICustomDetailsViewItem::SetValueWidgetWidthOverride

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 103 · prototype

```
void ICustomDetailsViewItem::SetValueWidgetWidthOverride(TOptional<float> InWidth)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863558"></a>

## ICustomDetailsViewItem::SetEnabledOverride

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 106 · prototype

```
void ICustomDetailsViewItem::SetEnabledOverride(TAttribute<bool> InOverride)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863559"></a>

## ICustomDetailsViewItem::GetDetailWidgetRow

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 109 · prototype

```
const FDetailWidgetRow & ICustomDetailsViewItem::GetDetailWidgetRow() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863560"></a>

## ICustomDetailsViewItem::CreateResetToDefaultButton

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 112 · prototype

```
bool ICustomDetailsViewItem::CreateResetToDefaultButton(FPropertyRowExtensionButton & OutButton)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863561"></a>

## ICustomDetailsViewItem::CreateGlobalExtensionButtons

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 115 · prototype

```
void ICustomDetailsViewItem::CreateGlobalExtensionButtons(TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863562"></a>

## ICustomDetailsViewItem::CreateExtensionButtonWidget

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 118 · prototype

```
TSharedRef<SWidget> ICustomDetailsViewItem::CreateExtensionButtonWidget(const TArray<FPropertyRowExtensionButton> & InExtensionButtons)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863563"></a>

## ICustomDetailsViewItem::SetCreateChildItemDelegate

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 124 · prototype

```
void ICustomDetailsViewItem::SetCreateChildItemDelegate(FOnCustomDetailsViewGenerateChildItem InDelegate)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863564"></a>

## ICustomDetailsViewItem::SetCustomizeItemMenuContext

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 129 · prototype

```
void ICustomDetailsViewItem::SetCustomizeItemMenuContext(FOnCustomDetailsViewCustomizeItemMenuContext InDelegate)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863565"></a>

## ICustomDetailsViewItem::GatherChildren

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/Public/Items/ICustomDetailsViewItem.h, строка 133 · prototype

```
void ICustomDetailsViewItem::GatherChildren(const TSharedRef<ICustomDetailsViewItem> & InParentItem,const UE::CustomDetailsView::FTreeExtensionType & InTreeExtensions,ECustomDetailsTreeInsertPosition InPosition,TArray<TSharedPtr<ICustomDetailsViewItem>> & OutChildren)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863566"></a>

## UDMXControlConsole::UDMXControlConsole

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsole.h, строка 27 · prototype

```
UDMXControlConsole::UDMXControlConsole()
```

[Разбор связанной реализации](symbols-0864.md#sym-863802)

Комментарий исходника

```
Constructor
```

<a id="sym-863567"></a>

## UDMXControlConsole::GetControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsole.h, строка 30 · function

```
UDMXControlConsoleData * UDMXControlConsole::GetControlConsoleData() const
```

AST · строки 30–30

```
30 Возвращает ControlConsoleData
```

<a id="sym-863568"></a>

## UDMXControlConsole::CopyControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsole.h, строка 33 · prototype

```
void UDMXControlConsole::CopyControlConsoleData(UDMXControlConsoleData * InControlConsoleData)
```

[Разбор связанной реализации](symbols-0864.md#sym-863803)

Комментарий исходника

```
Copies the provided Control Console Data into this instance
```

<a id="sym-863569"></a>

## UDMXControlConsole::DECLARE_EVENT_OneParam

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsole.h, строка 37 · function

```
UDMXControlConsole::DECLARE_EVENT_OneParam(UDMXControlConsole,FDMXControlConsoleSavedEvent,const UDMXControlConsole *)
```

Границы Ctags · строки 37–38

```
38 Возвращает OnControlConsoleSaved
```

<a id="sym-863570"></a>

## UDMXControlConsole::Serialize

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsole.h, строка 53 · prototype

```
void UDMXControlConsole::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0864.md#sym-863804)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-863571"></a>

## ADMXControlConsoleActor::ADMXControlConsoleActor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 22 · prototype

```
ADMXControlConsoleActor::ADMXControlConsoleActor()
```

[Разбор связанной реализации](symbols-0864.md#sym-863805)

Комментарий исходника

```
Constructor
```

<a id="sym-863572"></a>

## ADMXControlConsoleActor::SetDMXControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 25 · prototype

```
void ADMXControlConsoleActor::SetDMXControlConsoleData(UDMXControlConsoleData * InDMXControlConsoleData)
```

[Разбор связанной реализации](symbols-0864.md#sym-863806)

Комментарий исходника

```
Sets the Control Console Data used in this actor
```

<a id="sym-863573"></a>

## ADMXControlConsoleActor::GetControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 28 · function

```
UDMXControlConsoleData * ADMXControlConsoleActor::GetControlConsoleData() const
```

AST · строки 28–28

```
28 Возвращает ControlConsoleData
```

<a id="sym-863574"></a>

## ADMXControlConsoleActor::StartSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 32 · prototype

```
void ADMXControlConsoleActor::StartSendingDMX()
```

[Разбор связанной реализации](symbols-0864.md#sym-863807)

Комментарий исходника

```
Sets the current DMX Control Console to start sending DMX data
```

<a id="sym-863575"></a>

## ADMXControlConsoleActor::StopSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 36 · prototype

```
void ADMXControlConsoleActor::StopSendingDMX()
```

[Разбор связанной реализации](symbols-0864.md#sym-863808)

Комментарий исходника

```
Sets the current DMX Control Console to stop sending DMX data
```

<a id="sym-863576"></a>

## ADMXControlConsoleActor::PauseSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 40 · prototype

```
void ADMXControlConsoleActor::PauseSendingDMX()
```

[Разбор связанной реализации](symbols-0864.md#sym-863809)

Комментарий исходника

```
Sets the current DMX Control Console to pause sending DMX data
```

<a id="sym-863577"></a>

## ADMXControlConsoleActor::ResetToDefault

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 44 · prototype

```
void ADMXControlConsoleActor::ResetToDefault()
```

[Разбор связанной реализации](symbols-0864.md#sym-863810)

Комментарий исходника

```
Resets all the faders in this Control Console to their default values
```

<a id="sym-863578"></a>

## ADMXControlConsoleActor::ResetToZero

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 48 · prototype

```
void ADMXControlConsoleActor::ResetToZero()
```

[Разбор связанной реализации](symbols-0864.md#sym-863811)

Комментарий исходника

```
Resets all the faders in this Control Console to zero
```

<a id="sym-863579"></a>

## ADMXControlConsoleActor::GetOnControlConsoleReset

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 52 · function

```
FSimpleMulticastDelegate & ADMXControlConsoleActor::GetOnControlConsoleReset()
```

Границы Ctags · строки 52–52

```
52 Возвращает OnControlConsoleReset
```

<a id="sym-863580"></a>

## ADMXControlConsoleActor::GetControlConsoleDataPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 55 · function

```
FName ADMXControlConsoleActor::GetControlConsoleDataPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ADMXControlConsoleActor, ControlConsoleData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает GET_MEMBER_NAME_CHECKED(ADMXControlConsoleActor, ControlConsoleData)
```

<a id="sym-863581"></a>

## ADMXControlConsoleActor::GetAutoActivatePropertyNameChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 56 · function

```
FName ADMXControlConsoleActor::GetAutoActivatePropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ADMXControlConsoleActor, bAutoActivate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает GET_MEMBER_NAME_CHECKED(ADMXControlConsoleActor, bAutoActivate)
```

<a id="sym-863582"></a>

## ADMXControlConsoleActor::GetSendDMXInEditorPropertyNameChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 57 · function

```
FName ADMXControlConsoleActor::GetSendDMXInEditorPropertyNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ADMXControlConsoleActor, bSendDMXInEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает GET_MEMBER_NAME_CHECKED(ADMXControlConsoleActor, bSendDMXInEditor)
```

<a id="sym-863583"></a>

## ADMXControlConsoleActor::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 62 · prototype

```
void ADMXControlConsoleActor::PostLoad()
```

[Разбор связанной реализации](symbols-0864.md#sym-863812)

Комментарий исходника

```
~ Begin AActor interface
```

<a id="sym-863584"></a>

## ADMXControlConsoleActor::BeginPlay

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 63 · prototype

```
void ADMXControlConsoleActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0864.md#sym-863813)

<a id="sym-863585"></a>

## ADMXControlConsoleActor::EndPlay

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 64 · prototype

```
void ADMXControlConsoleActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0864.md#sym-863814)

<a id="sym-863586"></a>

## ADMXControlConsoleActor::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 66 · prototype

```
void ADMXControlConsoleActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0864.md#sym-863815)

<a id="sym-863587"></a>

## ADMXControlConsoleActor::ApplySendDMXInEditorState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleActor.h, строка 73 · prototype

```
void ADMXControlConsoleActor::ApplySendDMXInEditorState()
```

[Разбор связанной реализации](symbols-0864.md#sym-863816)

Комментарий исходника

```
Applies the play in editor state. Enables send when auto activate is on, send DMX in editor is enabled and not currently playing
```

<a id="sym-863588"></a>

## FDMXControlConsoleCue::operator ==

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 35 · function

```
bool FDMXControlConsoleCue::operator ==(const FDMXControlConsoleCue & Other) const
```

Результат определяет оператор == для левого операнда CueID и правого операнда Other.CueID.

AST · строки 35–38

```
37 Возвращает CueID == Other.CueID
```

<a id="sym-863589"></a>

## UDMXControlConsoleCueStack::AddNewCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 58 · prototype

```
FDMXControlConsoleCue * UDMXControlConsoleCueStack::AddNewCue(const TArray<UDMXControlConsoleFaderBase * > & Faders,const FString CueLabel=TEXT (""),const FLinearColor CueColor=FLinearColor::Transparent)
```

[Разбор связанной реализации](symbols-0864.md#sym-863817)

Комментарий исходника

```
Adds a new cue to this stack by using the given faders array

@param Faders the array of faders to provide ad cue data.
@param CueLabel (optional) the label name of the new cue.
@param CueColor (optional) the color used for highlight the cue in the editor.

@return Returns a pointer to the newly created cue, or nullptr if no cue could be created.
```

<a id="sym-863590"></a>

## UDMXControlConsoleCueStack::RemoveCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 61 · prototype

```
void UDMXControlConsoleCueStack::RemoveCue(const FDMXControlConsoleCue & Cue)
```

[Разбор связанной реализации](symbols-0864.md#sym-863818)

Комментарий исходника

```
Removes the given cue from the stack, if valid
```

<a id="sym-863591"></a>

## UDMXControlConsoleCueStack::FindCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 64 · prototype

```
FDMXControlConsoleCue * UDMXControlConsoleCueStack::FindCue(const FGuid CueID)
```

[Разбор связанной реализации](symbols-0864.md#sym-863819)

Комментарий исходника

```
Finds the cue with the given unique id in this cue stack
```

<a id="sym-863592"></a>

## UDMXControlConsoleCueStack::FindCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 67 · prototype

```
FDMXControlConsoleCue * UDMXControlConsoleCueStack::FindCue(const FString & CueLabel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863820)

Комментарий исходника

```
Finds the cue with the given label in this cue stack
```

<a id="sym-863593"></a>

## UDMXControlConsoleCueStack::UpdateCueData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 70 · prototype

```
void UDMXControlConsoleCueStack::UpdateCueData(const FGuid CueID,const TArray<UDMXControlConsoleFaderBase * > & Faders)
```

[Разбор связанной реализации](symbols-0864.md#sym-863821)

Комментарий исходника

```
Updates the given cue with the given faders data if contained by this cue stack
```

<a id="sym-863594"></a>

## UDMXControlConsoleCueStack::MoveCueToIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 73 · prototype

```
void UDMXControlConsoleCueStack::MoveCueToIndex(const FDMXControlConsoleCue & Cue,const uint32 NewIndex)
```

[Разбор связанной реализации](symbols-0864.md#sym-863822)

Комментарий исходника

```
Moves the given Cue to the specified index, if valid
```

<a id="sym-863595"></a>

## UDMXControlConsoleCueStack::Recall

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 76 · prototype

```
void UDMXControlConsoleCueStack::Recall(const FDMXControlConsoleCue & Cue)
```

[Разбор связанной реализации](symbols-0864.md#sym-863823)

Комментарий исходника

```
Recalls the given Cue if contained by this cue stack
```

<a id="sym-863596"></a>

## UDMXControlConsoleCueStack::GetCuesArray

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 79 · function

```
const TArray<FDMXControlConsoleCue> & UDMXControlConsoleCueStack::GetCuesArray() const
```

Границы Ctags · строки 79–79

```
79 Возвращает CuesArray
```

<a id="sym-863597"></a>

## UDMXControlConsoleCueStack::Clear

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 82 · prototype

```
void UDMXControlConsoleCueStack::Clear()
```

[Разбор связанной реализации](symbols-0864.md#sym-863824)

Комментарий исходника

```
Clears the cues array
```

<a id="sym-863598"></a>

## UDMXControlConsoleCueStack::CanStore

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 86 · function

```
bool UDMXControlConsoleCueStack::CanStore() const
```

AST · строки 86–86

```
86 Возвращает bCanStore
```

<a id="sym-863599"></a>

## UDMXControlConsoleCueStack::OnFadersPropertiesChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 89 · prototype

```
void UDMXControlConsoleCueStack::OnFadersPropertiesChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0864.md#sym-863825)

Комментарий исходника

```
Called when a property of a fader in the console has changed
```

<a id="sym-863600"></a>

## UDMXControlConsoleCueStack::GetOnCueStackChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 93 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleCueStack::GetOnCueStackChanged()
```

Границы Ctags · строки 93–93

```
93 Возвращает OnCueStackChanged
```

<a id="sym-863601"></a>

## UDMXControlConsoleCueStack::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 96 · prototype

```
void UDMXControlConsoleCueStack::PostInitProperties()
```

[Разбор связанной реализации](symbols-0864.md#sym-863826)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-863602"></a>

## UDMXControlConsoleCueStack::GenerateUniqueCueLabel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleCueStack.h, строка 101 · prototype

```
FString UDMXControlConsoleCueStack::GenerateUniqueCueLabel(const FString & CueLabel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863827)

Комментарий исходника

```
Generates a unique label name for a cue
```

<a id="sym-863603"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 28 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDMXControlConsoleFaderGroupDelegate,const UDMXControlConsoleFaderGroup *)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXControlConsoleFaderGroupDelegate,const UDMXControlConsoleFaderGroup *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-863604"></a>

## UDMXControlConsoleData::UDMXControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 43 · prototype

```
UDMXControlConsoleData::UDMXControlConsoleData()
```

[Разбор связанной реализации](symbols-0864.md#sym-863829)

Комментарий исходника

```
Constructor
```

<a id="sym-863605"></a>

## UDMXControlConsoleData::AddFaderGroupRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 46 · prototype

```
UDMXControlConsoleFaderGroupRow * UDMXControlConsoleData::AddFaderGroupRow(const int32 RowIndex)
```

[Разбор связанной реализации](symbols-0864.md#sym-863830)

Комментарий исходника

```
Adds a Fader Group Row to this DMX Control Console
```

<a id="sym-863606"></a>

## UDMXControlConsoleData::DeleteFaderGroupRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 49 · prototype

```
void UDMXControlConsoleData::DeleteFaderGroupRow(UDMXControlConsoleFaderGroupRow * FaderGroupRow)
```

[Разбор связанной реализации](symbols-0864.md#sym-863831)

Комментарий исходника

```
Removes a Fader Group Row from this DMX Control Console
```

<a id="sym-863607"></a>

## UDMXControlConsoleData::GetFaderGroupRows

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 52 · function

```
const TArray<UDMXControlConsoleFaderGroupRow * > & UDMXControlConsoleData::GetFaderGroupRows() const
```

Границы Ctags · строки 52–52

```
52 Возвращает FaderGroupRows
```

<a id="sym-863608"></a>

## UDMXControlConsoleData::GetAllFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 55 · prototype

```
TArray<UDMXControlConsoleFaderGroup * > UDMXControlConsoleData::GetAllFaderGroups() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863832)

Комментарий исходника

```
Gets an array of all Fader Groups in this DMX Control Console
```

<a id="sym-863609"></a>

## UDMXControlConsoleData::FindFaderGroupByFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 58 · prototype

```
UDMXControlConsoleFaderGroup * UDMXControlConsoleData::FindFaderGroupByFixturePatch(const UDMXEntityFixturePatch * InFixturePatch) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863833)

Комментарий исходника

```
Returns the Fader Group matching the given Fixture Patch or nullptr if it's no longer valid.
```

<a id="sym-863610"></a>

## UDMXControlConsoleData::GenerateFromDMXLibrary

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 61 · prototype

```
void UDMXControlConsoleData::GenerateFromDMXLibrary()
```

[Разбор связанной реализации](symbols-0864.md#sym-863835)

Комментарий исходника

```
Generates sorted Fader Groups based on the DMX Control Console's current DMX Library
```

<a id="sym-863611"></a>

## UDMXControlConsoleData::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 64 · function

```
UDMXLibrary * UDMXControlConsoleData::GetDMXLibrary() const
```

Возвращает результат CachedWeakDMXLibrary.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает CachedWeakDMXLibrary.Get()
```

<a id="sym-863612"></a>

## UDMXControlConsoleData::GetCueStack

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 67 · function

```
UDMXControlConsoleCueStack * UDMXControlConsoleData::GetCueStack() const
```

AST · строки 67–67

```
67 Возвращает CueStack
```

<a id="sym-863613"></a>

## UDMXControlConsoleData::StartSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 70 · prototype

```
void UDMXControlConsoleData::StartSendingDMX()
```

[Разбор связанной реализации](symbols-0864.md#sym-863839)

Комментарий исходника

```
Sends DMX on this DMX Control Console on tick
```

<a id="sym-863614"></a>

## UDMXControlConsoleData::StopSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 73 · prototype

```
void UDMXControlConsoleData::StopSendingDMX()
```

[Разбор связанной реализации](symbols-0864.md#sym-863840)

Комментарий исходника

```
Stops DMX on this DMX Control Console on tick
```

<a id="sym-863615"></a>

## UDMXControlConsoleData::PauseSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 76 · prototype

```
void UDMXControlConsoleData::PauseSendingDMX()
```

[Разбор связанной реализации](symbols-0864.md#sym-863842)

Комментарий исходника

```
Puses DMX data sending on this DMX Control Console
```

<a id="sym-863616"></a>

## UDMXControlConsoleData::IsSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 79 · function

```
bool UDMXControlConsoleData::IsSendingDMX() const
```

AST · строки 79–79

```
79 Возвращает bSendDMX
```

<a id="sym-863617"></a>

## UDMXControlConsoleData::IsPausedDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 82 · function

```
bool UDMXControlConsoleData::IsPausedDMX() const
```

AST · строки 82–82

```
82 Возвращает bPauseDMX
```

<a id="sym-863618"></a>

## UDMXControlConsoleData::SetStopDMXMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 85 · prototype

```
void UDMXControlConsoleData::SetStopDMXMode(EDMXControlConsoleStopDMXMode NewStopDMXMode)
```

[Разбор связанной реализации](symbols-0864.md#sym-863843)

Комментарий исходника

```
Sets the stop DMX mode for this control console
```

<a id="sym-863619"></a>

## UDMXControlConsoleData::GetStopDMXMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 88 · function

```
EDMXControlConsoleStopDMXMode UDMXControlConsoleData::GetStopDMXMode() const
```

AST · строки 88–88

```
88 Возвращает StopDMXMode
```

<a id="sym-863620"></a>

## UDMXControlConsoleData::UpdateOutputPorts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 91 · prototype

```
void UDMXControlConsoleData::UpdateOutputPorts(const TArray<FDMXOutputPortSharedRef> InOutputPorts)
```

[Разбор связанной реализации](symbols-0864.md#sym-863844)

Комментарий исходника

```
Updates DMX Output Ports
```

<a id="sym-863621"></a>

## UDMXControlConsoleData::Clear

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 94 · prototype

```
void UDMXControlConsoleData::Clear(bool bOnlyPatchedFaderGroups=false)
```

[Разбор связанной реализации](symbols-0864.md#sym-863845)

Комментарий исходника

```
Clears FaderGroupRows array from data
```

<a id="sym-863622"></a>

## UDMXControlConsoleData::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 97 · prototype

```
void UDMXControlConsoleData::PostInitProperties()
```

[Разбор связанной реализации](symbols-0864.md#sym-863846)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-863623"></a>

## UDMXControlConsoleData::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 98 · prototype

```
void UDMXControlConsoleData::PostLoad()
```

[Разбор связанной реализации](symbols-0864.md#sym-863847)

<a id="sym-863624"></a>

## UDMXControlConsoleData::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 100 · prototype

```
void UDMXControlConsoleData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0864.md#sym-863850)

<a id="sym-863625"></a>

## UDMXControlConsoleData::GetOnFaderGroupAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 105 · function

```
FDMXControlConsoleFaderGroupDelegate & UDMXControlConsoleData::GetOnFaderGroupAdded()
```

Границы Ctags · строки 105–105

```
105 Возвращает OnFaderGroupAdded
```

<a id="sym-863626"></a>

## UDMXControlConsoleData::GetOnFaderGroupRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 108 · function

```
FDMXControlConsoleFaderGroupDelegate & UDMXControlConsoleData::GetOnFaderGroupRemoved()
```

Границы Ctags · строки 108–108

```
108 Возвращает OnFaderGroupRemoved
```

<a id="sym-863627"></a>

## UDMXControlConsoleData::GetOnDMXLibraryReloaded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 111 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleData::GetOnDMXLibraryReloaded()
```

Границы Ctags · строки 111–111

```
111 Возвращает OnDMXLibraryReloadedDelegate
```

<a id="sym-863628"></a>

## UDMXControlConsoleData::GetOnDMXLibraryChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 115 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleData::GetOnDMXLibraryChanged()
```

Границы Ctags · строки 115–115

```
115 Возвращает OnDMXLibraryChangedDelegate
```

<a id="sym-863629"></a>

## UDMXControlConsoleData::GetDMXLibraryPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 125 · function

```
FName UDMXControlConsoleData::GetDMXLibraryPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleData, SoftDMXLibraryPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleData, SoftDMXLibraryPtr)
```

<a id="sym-863630"></a>

## UDMXControlConsoleData::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 128 · prototype

```
void UDMXControlConsoleData::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0864.md#sym-863851)

Комментарий исходника

```
~ Begin FTickableGameObject interface
```

<a id="sym-863631"></a>

## UDMXControlConsoleData::IsTickable

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 129 · function

```
bool UDMXControlConsoleData::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–129

```
129 Возвращает true
```

<a id="sym-863632"></a>

## UDMXControlConsoleData::IsTickableInEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 130 · function

```
bool UDMXControlConsoleData::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–130

```
130 Возвращает true
```

<a id="sym-863633"></a>

## UDMXControlConsoleData::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 131 · prototype

```
ETickableTickType UDMXControlConsoleData::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863853)

<a id="sym-863634"></a>

## UDMXControlConsoleData::GetStatId

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 132 · prototype

```
TStatId UDMXControlConsoleData::GetStatId() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863852)

<a id="sym-863635"></a>

## UDMXControlConsoleData::ClearAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 137 · prototype

```
void UDMXControlConsoleData::ClearAll()
```

[Разбор связанной реализации](symbols-0864.md#sym-863855)

Комментарий исходника

```
Clears the DMX Control Console to its default
```

<a id="sym-863636"></a>

## UDMXControlConsoleData::ClearPatchedFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 140 · prototype

```
void UDMXControlConsoleData::ClearPatchedFaderGroups()
```

[Разбор связанной реализации](symbols-0864.md#sym-863854)

Комментарий исходника

```
Clears Patched Fader Groups from data
```

<a id="sym-863637"></a>

## UDMXControlConsoleData::OnFixturePatchAddedToLibrary

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleData.h, строка 143 · prototype

```
void UDMXControlConsoleData::OnFixturePatchAddedToLibrary(UDMXLibrary * Library,TArray<UDMXEntity * > Entities)
```

[Разбор связанной реализации](symbols-0864.md#sym-863856)

Комментарий исходника

```
Called when a Fixture Patch was added to a DMX Library
```

<a id="sym-863638"></a>

## UDMXControlConsoleFaderBase::UDMXControlConsoleFaderBase

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 26 · prototype

```
UDMXControlConsoleFaderBase::UDMXControlConsoleFaderBase()
```

[Разбор связанной реализации](symbols-0864.md#sym-863862)

Комментарий исходника

```
Constructor
```

<a id="sym-863639"></a>

## UDMXControlConsoleFaderBase::GetOwnerFaderGroupChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 29 · prototype

```
UDMXControlConsoleFaderGroup & UDMXControlConsoleFaderBase::GetOwnerFaderGroupChecked() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863859)

Комментарий исходника

```
~ Being IDMXControlConsoleFaderGroupElement interface
```

<a id="sym-863640"></a>

## UDMXControlConsoleFaderBase::GetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 30 · prototype

```
UDMXControlConsoleControllerBase * UDMXControlConsoleFaderBase::GetElementController() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863860)

<a id="sym-863641"></a>

## UDMXControlConsoleFaderBase::SetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 31 · prototype

```
void UDMXControlConsoleFaderBase::SetElementController(UDMXControlConsoleControllerBase * NewController)
```

[Разбор связанной реализации](symbols-0864.md#sym-863861)

<a id="sym-863642"></a>

## UDMXControlConsoleFaderBase::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 32 · prototype

```
int32 UDMXControlConsoleFaderBase::GetIndex() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863863)

<a id="sym-863643"></a>

## UDMXControlConsoleFaderBase::GetFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 33 · function

```
const TArray<UDMXControlConsoleFaderBase * > & UDMXControlConsoleFaderBase::GetFaders() const
```

Границы Ctags · строки 33–33

```
33 Возвращает ThisFaderAsArray
```

<a id="sym-863644"></a>

## UDMXControlConsoleFaderBase::GetUniverseID

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 34 · function

```
int32 UDMXControlConsoleFaderBase::GetUniverseID() const
```

AST · строки 34–34

```
34 Возвращает UniverseID
```

<a id="sym-863645"></a>

## UDMXControlConsoleFaderBase::GetStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 35 · function

```
int32 UDMXControlConsoleFaderBase::GetStartingAddress() const
```

AST · строки 35–35

```
35 Возвращает StartingAddress
```

<a id="sym-863646"></a>

## UDMXControlConsoleFaderBase::GetEndingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 36 · function

```
int32 UDMXControlConsoleFaderBase::GetEndingAddress() const
```

AST · строки 36–36

```
36 Возвращает EndingAddress
```

<a id="sym-863647"></a>

## UDMXControlConsoleFaderBase::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 37 · prototype

```
void UDMXControlConsoleFaderBase::Destroy()
```

[Разбор связанной реализации](symbols-0864.md#sym-863864)

<a id="sym-863648"></a>

## UDMXControlConsoleFaderBase::GetFaderName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 41 · function

```
const FString & UDMXControlConsoleFaderBase::GetFaderName() const
```

Границы Ctags · строки 41–41

```
41 Возвращает FaderName
```

<a id="sym-863649"></a>

## UDMXControlConsoleFaderBase::SetFaderName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 44 · prototype

```
void UDMXControlConsoleFaderBase::SetFaderName(const FString & NewName)
```

[Разбор связанной реализации](symbols-0864.md#sym-863865)

Комментарий исходника

```
Sets the name of the Fader
```

<a id="sym-863650"></a>

## UDMXControlConsoleFaderBase::GetDataType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 47 · function

```
EDMXFixtureSignalFormat UDMXControlConsoleFaderBase::GetDataType() const
```

AST · строки 47–47

```
47 Возвращает DataType
```

<a id="sym-863651"></a>

## UDMXControlConsoleFaderBase::GetDefaultValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 50 · function

```
uint32 UDMXControlConsoleFaderBase::GetDefaultValue() const
```

AST · строки 50–50

```
50 Возвращает DefaultValue
```

<a id="sym-863652"></a>

## UDMXControlConsoleFaderBase::GetValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 53 · function

```
uint32 UDMXControlConsoleFaderBase::GetValue() const
```

AST · строки 53–53

```
53 Возвращает Value
```

<a id="sym-863653"></a>

## UDMXControlConsoleFaderBase::SetValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 56 · prototype

```
void UDMXControlConsoleFaderBase::SetValue(uint32 NewValue)
```

[Разбор связанной реализации](symbols-0864.md#sym-863866)

Комментарий исходника

```
Sets the current value of the fader
```

<a id="sym-863654"></a>

## UDMXControlConsoleFaderBase::GetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 59 · function

```
uint32 UDMXControlConsoleFaderBase::GetMinValue() const
```

AST · строки 59–59

```
59 Возвращает MinValue
```

<a id="sym-863655"></a>

## UDMXControlConsoleFaderBase::SetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 62 · prototype

```
void UDMXControlConsoleFaderBase::SetMinValue(uint32 NewMinValue)
```

[Разбор связанной реализации](symbols-0864.md#sym-863867)

Комментарий исходника

```
Sets Fader's Min Value
```

<a id="sym-863656"></a>

## UDMXControlConsoleFaderBase::GetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 65 · function

```
uint32 UDMXControlConsoleFaderBase::GetMaxValue() const
```

AST · строки 65–65

```
65 Возвращает MaxValue
```

<a id="sym-863657"></a>

## UDMXControlConsoleFaderBase::SetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 68 · prototype

```
void UDMXControlConsoleFaderBase::SetMaxValue(uint32 NewMaxValue)
```

[Разбор связанной реализации](symbols-0864.md#sym-863868)

Комментарий исходника

```
Sets Fader's Max Value
```

<a id="sym-863658"></a>

## UDMXControlConsoleFaderBase::GetUseLSBMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 71 · function

```
bool UDMXControlConsoleFaderBase::GetUseLSBMode() const
```

AST · строки 71–71

```
71 Возвращает bUseLSBMode
```

<a id="sym-863659"></a>

## UDMXControlConsoleFaderBase::IsEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 74 · function

```
bool UDMXControlConsoleFaderBase::IsEnabled() const
```

AST · строки 74–74

```
74 Возвращает bIsEnabled
```

<a id="sym-863660"></a>

## UDMXControlConsoleFaderBase::SetEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 77 · prototype

```
void UDMXControlConsoleFaderBase::SetEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0864.md#sym-863869)

Комментарий исходника

```
Sets the enable state of this Fader
```

<a id="sym-863661"></a>

## UDMXControlConsoleFaderBase::IsLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 80 · prototype

```
bool UDMXControlConsoleFaderBase::IsLocked() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863870)

Комментарий исходника

```
True if the value of the Fader can't be changed
```

<a id="sym-863662"></a>

## UDMXControlConsoleFaderBase::SetLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 83 · prototype

```
void UDMXControlConsoleFaderBase::SetLocked(bool bLock)
```

[Разбор связанной реализации](symbols-0864.md#sym-863871)

Комментарий исходника

```
Sets lock state of this Controller
```

<a id="sym-863663"></a>

## UDMXControlConsoleFaderBase::ResetToDefault

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 86 · prototype

```
void UDMXControlConsoleFaderBase::ResetToDefault()
```

[Разбор связанной реализации](symbols-0864.md#sym-863872)

Комментарий исходника

```
Resets the fader to its default value
```

<a id="sym-863664"></a>

## UDMXControlConsoleFaderBase::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 89 · prototype

```
void UDMXControlConsoleFaderBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-0864.md#sym-863873)

Комментарий исходника

```
~ Begin of UObject interface
```

<a id="sym-863665"></a>

## UDMXControlConsoleFaderBase::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 90 · prototype

```
void UDMXControlConsoleFaderBase::PostLoad()
```

[Разбор связанной реализации](symbols-0864.md#sym-863874)

<a id="sym-863666"></a>

## UDMXControlConsoleFaderBase::GetFaderNamePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 94 · function

```
FName UDMXControlConsoleFaderBase::GetFaderNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderBase, FaderName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderBase, FaderName)
```

<a id="sym-863667"></a>

## UDMXControlConsoleFaderBase::GetDataTypePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 95 · function

```
FName UDMXControlConsoleFaderBase::GetDataTypePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderBase, DataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderBase, DataType)
```

<a id="sym-863668"></a>

## UDMXControlConsoleFaderBase::GetUniverseIDPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 96 · function

```
FName UDMXControlConsoleFaderBase::GetUniverseIDPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderBase, UniverseID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderBase, UniverseID)
```

<a id="sym-863669"></a>

## UDMXControlConsoleFaderBase::GetStartingAddressPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 97 · function

```
FName UDMXControlConsoleFaderBase::GetStartingAddressPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderBase, StartingAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderBase, StartingAddress)
```

<a id="sym-863670"></a>

## UDMXControlConsoleFaderBase::GetEndingAddressPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 98 · function

```
FName UDMXControlConsoleFaderBase::GetEndingAddressPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderBase, EndingAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderBase, EndingAddress)
```

<a id="sym-863671"></a>

## UDMXControlConsoleFaderBase::GetValuePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 99 · function

```
FName UDMXControlConsoleFaderBase::GetValuePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderBase, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderBase, Value)
```

<a id="sym-863672"></a>

## UDMXControlConsoleFaderBase::GetMinValuePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 100 · function

```
FName UDMXControlConsoleFaderBase::GetMinValuePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderBase, MinValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderBase, MinValue)
```

<a id="sym-863673"></a>

## UDMXControlConsoleFaderBase::GetMaxValuePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 101 · function

```
FName UDMXControlConsoleFaderBase::GetMaxValuePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderBase, MaxValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderBase, MaxValue)
```

<a id="sym-863674"></a>

## UDMXControlConsoleFaderBase::GetUseLSBModePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 102 · function

```
FName UDMXControlConsoleFaderBase::GetUseLSBModePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderBase, bUseLSBMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderBase, bUseLSBMode)
```

<a id="sym-863675"></a>

## UDMXControlConsoleFaderBase::GetIsEnabledPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 103 · function

```
FName UDMXControlConsoleFaderBase::GetIsEnabledPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderBase, bIsEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderBase, bIsEnabled)
```

<a id="sym-863676"></a>

## UDMXControlConsoleFaderBase::SetUniverseID

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 107 · prototype

```
void UDMXControlConsoleFaderBase::SetUniverseID(int32 InUniversID)
```

[Разбор связанной реализации](symbols-0864.md#sym-863875)

Комментарий исходника

```
Sets a new universe ID, checking for its validity
```

<a id="sym-863677"></a>

## UDMXControlConsoleFaderBase::SetValueRange

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 110 · prototype

```
void UDMXControlConsoleFaderBase::SetValueRange()
```

[Разбор связанной реализации](symbols-0864.md#sym-863876)

Комментарий исходника

```
Sets min/max range, according to the number of channels
```

<a id="sym-863678"></a>

## UDMXControlConsoleFaderBase::SetDataType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 113 · prototype

```
void UDMXControlConsoleFaderBase::SetDataType(EDMXFixtureSignalFormat InDataType)
```

[Разбор связанной реализации](symbols-0864.md#sym-863877)

Комментарий исходника

```
Sets this fader's number of channels
```

<a id="sym-863679"></a>

## UDMXControlConsoleFaderBase::SetAddressRange

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderBase.h, строка 116 · prototype

```
void UDMXControlConsoleFaderBase::SetAddressRange(int32 InStartingAddress)
```

[Разбор связанной реализации](symbols-0864.md#sym-863878)

Комментарий исходника

```
Sets starting/ending address range, according to the number of channels
```

<a id="sym-863680"></a>

## UDMXControlConsoleFaderGroup::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 35 · prototype

```
UDMXControlConsoleFaderGroup::DECLARE_MULTICAST_DELEGATE_OneParam(FDMXControlConsoleElementDelegate,IDMXControlConsoleFaderGroupElement *)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXControlConsoleElementDelegate,IDMXControlConsoleFaderGroupElement *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-863681"></a>

## UDMXControlConsoleFaderGroup::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 36 · prototype

```
UDMXControlConsoleFaderGroup::DECLARE_MULTICAST_DELEGATE_TwoParams(FDMXOnFaderGroupFixturePatchChangedDelegate,UDMXControlConsoleFaderGroup *,UDMXEntityFixturePatch *)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXOnFaderGroupFixturePatchChangedDelegate,UDMXControlConsoleFaderGroup *,UDMXEntityFixturePatch *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-863682"></a>

## UDMXControlConsoleFaderGroup::AddRawFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 40 · prototype

```
UDMXControlConsoleRawFader * UDMXControlConsoleFaderGroup::AddRawFader()
```

[Разбор связанной реализации](symbols-0864.md#sym-863879)

Комментарий исходника

```
Adds a raw fader to this Fader Group
```

<a id="sym-863683"></a>

## UDMXControlConsoleFaderGroup::AddFixturePatchFunctionFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 43 · prototype

```
UDMXControlConsoleFixturePatchFunctionFader * UDMXControlConsoleFaderGroup::AddFixturePatchFunctionFader(const FDMXFixtureFunction & FixtureFunction,const int32 InUniverseID,const int32 StartingChannel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863880)

Комментарий исходника

```
Adds a fixture patch function fader to this Fader Group
```

<a id="sym-863684"></a>

## UDMXControlConsoleFaderGroup::AddFixturePatchMatrixCell

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 46 · prototype

```
UDMXControlConsoleFixturePatchMatrixCell * UDMXControlConsoleFaderGroup::AddFixturePatchMatrixCell(const FDMXCell & Cell,const int32 InUniverseID,const int32 StartingChannel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863881)

Комментарий исходника

```
Adds a fixture patch matrix cell to this Fader Group
```

<a id="sym-863685"></a>

## UDMXControlConsoleFaderGroup::DeleteElement

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 49 · prototype

```
void UDMXControlConsoleFaderGroup::DeleteElement(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & Element)
```

[Разбор связанной реализации](symbols-0864.md#sym-863882)

Комментарий исходника

```
Deletes an Element from this Fader Group
```

<a id="sym-863686"></a>

## UDMXControlConsoleFaderGroup::ClearElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 52 · prototype

```
void UDMXControlConsoleFaderGroup::ClearElements()
```

[Разбор связанной реализации](symbols-0864.md#sym-863883)

Комментарий исходника

```
Clears all Elements in this Group
```

<a id="sym-863687"></a>

## UDMXControlConsoleFaderGroup::GetElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 55 · prototype

```
TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> UDMXControlConsoleFaderGroup::GetElements(bool bSortByUniverseAndAddress=false) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863884)

Комментарий исходника

```
Gets the Elements array of this Fader Group
```

<a id="sym-863688"></a>

## UDMXControlConsoleFaderGroup::GetAllFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 58 · prototype

```
TArray<UDMXControlConsoleFaderBase * > UDMXControlConsoleFaderGroup::GetAllFaders() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863886)

Комментарий исходника

```
Gets all single faders from the Faders array of this Fader Group
```

<a id="sym-863689"></a>

## UDMXControlConsoleFaderGroup::SortElementsByStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 61 · prototype

```
void UDMXControlConsoleFaderGroup::SortElementsByStartingAddress() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863887)

Комментарий исходника

```
Sorts the array of Elements by their starting address
```

<a id="sym-863690"></a>

## UDMXControlConsoleFaderGroup::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 64 · prototype

```
int32 UDMXControlConsoleFaderGroup::GetIndex() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863889)

Комментарий исходника

```
Gets this Fader Group's index according to its Fader Group Row owner
```

<a id="sym-863691"></a>

## UDMXControlConsoleFaderGroup::GetOwnerFaderGroupRowChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 67 · prototype

```
UDMXControlConsoleFaderGroupRow & UDMXControlConsoleFaderGroup::GetOwnerFaderGroupRowChecked() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863890)

Комментарий исходника

```
Gets the owner Fader Group Row of this Fader Group
```

<a id="sym-863692"></a>

## UDMXControlConsoleFaderGroup::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 70 · prototype

```
UDMXControlConsoleControllerBase * UDMXControlConsoleFaderGroup::GetFaderGroupController() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863891)

Комментарий исходника

```
Gets the Controller of this Fader Group, if valid
```

<a id="sym-863693"></a>

## UDMXControlConsoleFaderGroup::SetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 73 · prototype

```
void UDMXControlConsoleFaderGroup::SetFaderGroupController(UDMXControlConsoleControllerBase * NewController)
```

[Разбор связанной реализации](symbols-0864.md#sym-863892)

Комментарий исходника

```
Sets the Controller of this Fader Group
```

<a id="sym-863694"></a>

## UDMXControlConsoleFaderGroup::GetFaderGroupName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 76 · function

```
FString UDMXControlConsoleFaderGroup::GetFaderGroupName() const
```

AST · строки 76–76

```
76 Возвращает FaderGroupName
```

<a id="sym-863695"></a>

## UDMXControlConsoleFaderGroup::SetFaderGroupName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 79 · prototype

```
void UDMXControlConsoleFaderGroup::SetFaderGroupName(const FString & NewName)
```

[Разбор связанной реализации](symbols-0864.md#sym-863893)

Комментарий исходника

```
Sets the name of the Fader Group
```

<a id="sym-863696"></a>

## UDMXControlConsoleFaderGroup::GenerateFromFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 82 · prototype

```
void UDMXControlConsoleFaderGroup::GenerateFromFixturePatch(UDMXEntityFixturePatch * InFixturePatch)
```

[Разбор связанной реализации](symbols-0864.md#sym-863894)

Комментарий исходника

```
Automatically generates a Fader Group based on Fixture Patch Ref property
```

<a id="sym-863697"></a>

## UDMXControlConsoleFaderGroup::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 85 · prototype

```
UDMXEntityFixturePatch * UDMXControlConsoleFaderGroup::GetFixturePatch() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863895)

Комментарий исходника

```
Gets the Fixture Patch used by this Fader Group, if valid
```

<a id="sym-863698"></a>

## UDMXControlConsoleFaderGroup::ReloadFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 88 · prototype

```
void UDMXControlConsoleFaderGroup::ReloadFixturePatch()
```

[Разбор связанной реализации](symbols-0864.md#sym-863896)

Комментарий исходника

```
Reloads the Fixture Patch used by this Fader Group, if valid
```

<a id="sym-863699"></a>

## UDMXControlConsoleFaderGroup::HasFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 91 · prototype

```
bool UDMXControlConsoleFaderGroup::HasFixturePatch() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863897)

Комментарий исходника

```
Gets wheter this Fader Group is bound to a Fixture Patch
```

<a id="sym-863700"></a>

## UDMXControlConsoleFaderGroup::HasMatrixProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 94 · prototype

```
bool UDMXControlConsoleFaderGroup::HasMatrixProperties() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863898)

Комментарий исходника

```
Gets wheter this Fader Group has Matrix Faders
```

<a id="sym-863701"></a>

## UDMXControlConsoleFaderGroup::GetUniverseToFragmentMap

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 97 · prototype

```
TMap<int32,TMap<int32,uint8>> UDMXControlConsoleFaderGroup::GetUniverseToFragmentMap() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863899)

Комментарий исходника

```
Gets a universeID to fragment map for the current list of Raw Faders
```

<a id="sym-863702"></a>

## UDMXControlConsoleFaderGroup::GetAttributeMap

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 100 · prototype

```
TMap<FDMXAttributeName,int32> UDMXControlConsoleFaderGroup::GetAttributeMap() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863900)

Комментарий исходника

```
Gets an AttributeName to values map for the current list of Fixture Patch Function Faders
```

<a id="sym-863703"></a>

## UDMXControlConsoleFaderGroup::GetMatrixCoordinateToAttributeMap

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 103 · prototype

```
TMap<FIntPoint,TMap<FDMXAttributeName,float>> UDMXControlConsoleFaderGroup::GetMatrixCoordinateToAttributeMap() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863901)

Комментарий исходника

```
Gets a cell coordinate to AttributeName/Value map for the current list of Fixture Patch Matrix Faders
```

<a id="sym-863704"></a>

## UDMXControlConsoleFaderGroup::Duplicate

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 106 · prototype

```
UDMXControlConsoleFaderGroup * UDMXControlConsoleFaderGroup::Duplicate() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863902)

Комментарий исходника

```
Duplicates this Fader Group if there's no Fixture Patch data
```

<a id="sym-863705"></a>

## UDMXControlConsoleFaderGroup::Clear

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 109 · prototype

```
void UDMXControlConsoleFaderGroup::Clear()
```

[Разбор связанной реализации](symbols-0864.md#sym-863903)

Комментарий исходника

```
Clears this Fader Group and all its elements
```

<a id="sym-863706"></a>

## UDMXControlConsoleFaderGroup::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 112 · prototype

```
void UDMXControlConsoleFaderGroup::Destroy()
```

[Разбор связанной реализации](symbols-0864.md#sym-863904)

Комментарий исходника

```
Destroys this Fader Group
```

<a id="sym-863707"></a>

## UDMXControlConsoleFaderGroup::IsEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 115 · function

```
bool UDMXControlConsoleFaderGroup::IsEnabled() const
```

AST · строки 115–115

```
115 Возвращает bIsEnabled
```

<a id="sym-863708"></a>

## UDMXControlConsoleFaderGroup::SetEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 118 · prototype

```
void UDMXControlConsoleFaderGroup::SetEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0864.md#sym-863905)

Комментарий исходника

```
Sets the enable state of this Fader Group
```

<a id="sym-863709"></a>

## UDMXControlConsoleFaderGroup::IsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 122 · function

```
bool UDMXControlConsoleFaderGroup::IsMatchingFilter() const
```

AST · строки 122–122

```
122 Возвращает bIsMatchingFilter
```

<a id="sym-863710"></a>

## UDMXControlConsoleFaderGroup::SetIsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 125 · function

```
void UDMXControlConsoleFaderGroup::SetIsMatchingFilter(bool bMatches)
```

Выполняет присваивание bIsMatchingFilter из bMatches. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в bIsMatchingFilter значение bMatches
```

<a id="sym-863711"></a>

## UDMXControlConsoleFaderGroup::ShowAllElementsInEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 128 · prototype

```
void UDMXControlConsoleFaderGroup::ShowAllElementsInEditor()
```

[Разбор связанной реализации](symbols-0864.md#sym-863906)

Комментарий исходника

```
Sets in Editor visibility state of all elements to true
```

<a id="sym-863712"></a>

## UDMXControlConsoleFaderGroup::HasValidData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 131 · prototype

```
bool UDMXControlConsoleFaderGroup::HasValidData() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863907)

Комментарий исходника

```
Returns true if this fader group contains valid data
```

<a id="sym-863713"></a>

## UDMXControlConsoleFaderGroup::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 135 · prototype

```
void UDMXControlConsoleFaderGroup::PostInitProperties()
```

[Разбор связанной реализации](symbols-0864.md#sym-863909)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-863714"></a>

## UDMXControlConsoleFaderGroup::Serialize

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 136 · prototype

```
void UDMXControlConsoleFaderGroup::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0864.md#sym-863910)

<a id="sym-863715"></a>

## UDMXControlConsoleFaderGroup::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 137 · prototype

```
void UDMXControlConsoleFaderGroup::PostLoad()
```

[Разбор связанной реализации](symbols-0864.md#sym-863911)

<a id="sym-863716"></a>

## UDMXControlConsoleFaderGroup::GetOnElementAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 141 · function

```
FDMXControlConsoleElementDelegate & UDMXControlConsoleFaderGroup::GetOnElementAdded()
```

Границы Ctags · строки 141–141

```
141 Возвращает OnElementAdded
```

<a id="sym-863717"></a>

## UDMXControlConsoleFaderGroup::GetOnElementRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 144 · function

```
FDMXControlConsoleElementDelegate & UDMXControlConsoleFaderGroup::GetOnElementRemoved()
```

Границы Ctags · строки 144–144

```
144 Возвращает OnElementRemoved
```

<a id="sym-863718"></a>

## UDMXControlConsoleFaderGroup::GetOnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 147 · function

```
FDMXOnFaderGroupFixturePatchChangedDelegate & UDMXControlConsoleFaderGroup::GetOnFixturePatchChanged()
```

Границы Ctags · строки 147–147

```
147 Возвращает OnFixturePatchChangedDelegate
```

<a id="sym-863719"></a>

## UDMXControlConsoleFaderGroup::GetElementsPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 150 · function

```
FName UDMXControlConsoleFaderGroup::GetElementsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderGroup, Elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderGroup, Elements)
```

<a id="sym-863720"></a>

## UDMXControlConsoleFaderGroup::GetFaderGroupNamePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 151 · function

```
FName UDMXControlConsoleFaderGroup::GetFaderGroupNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderGroup, FaderGroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderGroup, FaderGroupName)
```

<a id="sym-863721"></a>

## UDMXControlConsoleFaderGroup::GetFixturePatchRefPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 152 · function

```
FName UDMXControlConsoleFaderGroup::GetFixturePatchRefPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderGroup, FixturePatchRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderGroup, FixturePatchRef)
```

<a id="sym-863722"></a>

## UDMXControlConsoleFaderGroup::GetIsEnabledPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 153 · function

```
FName UDMXControlConsoleFaderGroup::GetIsEnabledPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderGroup, bIsEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderGroup, bIsEnabled)
```

<a id="sym-863723"></a>

## UDMXControlConsoleFaderGroup::OnFixturePatchRemovedFromLibrary

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 163 · prototype

```
void UDMXControlConsoleFaderGroup::OnFixturePatchRemovedFromLibrary(UDMXLibrary * Library,TArray<UDMXEntity * > Entities)
```

[Разбор связанной реализации](symbols-0864.md#sym-863912)

Комментарий исходника

```
Called when a Fixture Patch was removed from a DMX Library
```

<a id="sym-863724"></a>

## UDMXControlConsoleFaderGroup::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 166 · prototype

```
void UDMXControlConsoleFaderGroup::OnFixturePatchChanged(const UDMXEntityFixturePatch * InFixturePatch)
```

[Разбор связанной реализации](symbols-0864.md#sym-863913)

Комментарий исходника

```
Called when the Fixture Patch is changed inside its DMX Library
```

<a id="sym-863725"></a>

## UDMXControlConsoleFaderGroup::UpdateFaderGroupFromFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 169 · prototype

```
void UDMXControlConsoleFaderGroup::UpdateFaderGroupFromFixturePatch(UDMXEntityFixturePatch * InFixturePatch)
```

[Разбор связанной реализации](symbols-0864.md#sym-863914)

Комментарий исходника

```
Updates FaderGroup properties according to the given FixturePatch
```

<a id="sym-863726"></a>

## UDMXControlConsoleFaderGroup::UpdateFixturePatchFunctionFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 172 · prototype

```
void UDMXControlConsoleFaderGroup::UpdateFixturePatchFunctionFaders(UDMXEntityFixturePatch * InFixturePatch)
```

[Разбор связанной реализации](symbols-0864.md#sym-863915)

Комментарий исходника

```
Updates FixtureFunctionFaders properties according to the given FixturePatch
```

<a id="sym-863727"></a>

## UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 175 · prototype

```
void UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells(UDMXEntityFixturePatch * InFixturePatch)
```

[Разбор связанной реализации](symbols-0864.md#sym-863918)

Комментарий исходника

```
Updates MatrixCells properties according to the given FixturePatch
```

<a id="sym-863728"></a>

## UDMXControlConsoleFaderGroup::SubscribeToFixturePatchDelegates

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 178 · prototype

```
void UDMXControlConsoleFaderGroup::SubscribeToFixturePatchDelegates()
```

[Разбор связанной реализации](symbols-0864.md#sym-863923)

Комментарий исходника

```
Subscribes this Fader Group to Fixture Patch delegates
```

<a id="sym-863729"></a>

## UDMXControlConsoleFaderGroup::GetNextAvailableUniverseAndAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroup.h, строка 181 · prototype

```
void UDMXControlConsoleFaderGroup::GetNextAvailableUniverseAndAddress(int32 & OutUniverse,int32 & OutAddress) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863924)

Комментарий исходника

```
Gets the next Universe and Address available for a new fader
```

<a id="sym-863730"></a>

## UDMXControlConsoleFaderGroupRow::AddFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 22 · prototype

```
UDMXControlConsoleFaderGroup * UDMXControlConsoleFaderGroupRow::AddFaderGroup(const int32 Index)
```

[Разбор связанной реализации](symbols-0864.md#sym-863925)

Комментарий исходника

```
Adds a new Fader Group to this Fader Group Row
```

<a id="sym-863731"></a>

## UDMXControlConsoleFaderGroupRow::AddFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 25 · prototype

```
UDMXControlConsoleFaderGroup * UDMXControlConsoleFaderGroupRow::AddFaderGroup(UDMXControlConsoleFaderGroup * FaderGroup,const int32 Index)
```

[Разбор связанной реализации](symbols-0864.md#sym-863926)

Комментарий исходника

```
Adds the given Fader Group to this Fader Group Row
```

<a id="sym-863732"></a>

## UDMXControlConsoleFaderGroupRow::DuplicateFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 28 · prototype

```
UDMXControlConsoleFaderGroup * UDMXControlConsoleFaderGroupRow::DuplicateFaderGroup(const int32 Index)
```

[Разбор связанной реализации](symbols-0864.md#sym-863927)

Комментарий исходника

```
Duplicates the Fader Group at the given index
```

<a id="sym-863733"></a>

## UDMXControlConsoleFaderGroupRow::DeleteFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 31 · prototype

```
void UDMXControlConsoleFaderGroupRow::DeleteFaderGroup(UDMXControlConsoleFaderGroup * FaderGroup)
```

[Разбор связанной реализации](symbols-0864.md#sym-863928)

Комментарий исходника

```
Deletes the given Fader Group. If it's the last Fader Group in this Fader Group Row, requests it to be deleted
```

<a id="sym-863734"></a>

## UDMXControlConsoleFaderGroupRow::ClearFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 34 · prototype

```
void UDMXControlConsoleFaderGroupRow::ClearFaderGroups()
```

[Разбор связанной реализации](symbols-0864.md#sym-863929)

Комментарий исходника

```
Clears FaderGroups array
```

<a id="sym-863735"></a>

## UDMXControlConsoleFaderGroupRow::GetFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 37 · function

```
const TArray<UDMXControlConsoleFaderGroup * > & UDMXControlConsoleFaderGroupRow::GetFaderGroups() const
```

Границы Ctags · строки 37–37

```
37 Возвращает FaderGroups
```

<a id="sym-863736"></a>

## UDMXControlConsoleFaderGroupRow::GetRowIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 40 · prototype

```
int32 UDMXControlConsoleFaderGroupRow::GetRowIndex() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863930)

Комментарий исходника

```
Gets the Index of this Row according to the DMX Control Console
```

<a id="sym-863737"></a>

## UDMXControlConsoleFaderGroupRow::GetOwnerControlConsoleDataChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 43 · prototype

```
UDMXControlConsoleData & UDMXControlConsoleFaderGroupRow::GetOwnerControlConsoleDataChecked() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863931)

Комментарий исходника

```
Returns the DMX Control Console Data that owns this row
```

<a id="sym-863738"></a>

## UDMXControlConsoleFaderGroupRow::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 46 · prototype

```
void UDMXControlConsoleFaderGroupRow::Destroy()
```

[Разбор связанной реализации](symbols-0864.md#sym-863932)

Комментарий исходника

```
Destroys this Fader Group Row
```

<a id="sym-863739"></a>

## UDMXControlConsoleFaderGroupRow::HasValidData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 50 · prototype

```
bool UDMXControlConsoleFaderGroupRow::HasValidData() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863933)

Комментарий исходника

```
Returns true if this fader group row contains valid data
```

<a id="sym-863740"></a>

## UDMXControlConsoleFaderGroupRow::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 54 · prototype

```
void UDMXControlConsoleFaderGroupRow::PostLoad()
```

[Разбор связанной реализации](symbols-0864.md#sym-863934)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-863741"></a>

## UDMXControlConsoleFaderGroupRow::GetFaderGroupsPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFaderGroupRow.h, строка 58 · function

```
FName UDMXControlConsoleFaderGroupRow::GetFaderGroupsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderGroupRow, FaderGroups. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderGroupRow, FaderGroups)
```

<a id="sym-863742"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::GetOwnerFaderGroupChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchCellAttributeFader.h, строка 24 · prototype

```
UDMXControlConsoleFaderGroup & UDMXControlConsoleFixturePatchCellAttributeFader::GetOwnerFaderGroupChecked() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863935)

Комментарий исходника

```
~ Begin IDMXControlConsoleFaderGroupElementInterface
```

<a id="sym-863743"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchCellAttributeFader.h, строка 25 · prototype

```
int32 UDMXControlConsoleFixturePatchCellAttributeFader::GetIndex() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863936)

<a id="sym-863744"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::SetIsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchCellAttributeFader.h, строка 27 · prototype

```
void UDMXControlConsoleFixturePatchCellAttributeFader::SetIsMatchingFilter(bool bMatches)
```

[Разбор связанной реализации](symbols-0864.md#sym-863937)

<a id="sym-863745"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchCellAttributeFader.h, строка 29 · prototype

```
void UDMXControlConsoleFixturePatchCellAttributeFader::Destroy()
```

[Разбор связанной реализации](symbols-0864.md#sym-863938)

<a id="sym-863746"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::SetPropertiesFromFixtureCellAttribute

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchCellAttributeFader.h, строка 33 · prototype

```
void UDMXControlConsoleFixturePatchCellAttributeFader::SetPropertiesFromFixtureCellAttribute(const FDMXFixtureCellAttribute & FixtureCellAttribute,const int32 InUniverseID,const int32 StartingChannel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863939)

Комментарий исходника

```
Sets Matrix Cell Fader's properties values using the given Fixture Cell Attribute
```

<a id="sym-863747"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::GetOwnerMatrixCellChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchCellAttributeFader.h, строка 36 · prototype

```
UDMXControlConsoleFixturePatchMatrixCell & UDMXControlConsoleFixturePatchCellAttributeFader::GetOwnerMatrixCellChecked() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863940)

Комментарий исходника

```
Gets the owner Matrix Cell of this Matrix Cell Fader
```

<a id="sym-863748"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::GetAttributeName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchCellAttributeFader.h, строка 39 · function

```
const FDMXAttributeName & UDMXControlConsoleFixturePatchCellAttributeFader::GetAttributeName() const
```

Границы Ctags · строки 39–39

```
39 Возвращает Attribute
```

<a id="sym-863749"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::GetAttributePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchCellAttributeFader.h, строка 42 · function

```
FName UDMXControlConsoleFixturePatchCellAttributeFader::GetAttributePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFixturePatchCellAttributeFader, Attribute. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFixturePatchCellAttributeFader, Attribute)
```

<a id="sym-863750"></a>

## UDMXControlConsoleFixturePatchFunctionFader::SetPropertiesFromFixtureFunction

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchFunctionFader.h, строка 24 · prototype

```
void UDMXControlConsoleFixturePatchFunctionFader::SetPropertiesFromFixtureFunction(const FDMXFixtureFunction & FixtureFunction,const int32 InUniverseID,const int32 StartingChannel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863941)

Комментарий исходника

```
Sets Fader's properties values using the given Fixture Function
```

<a id="sym-863751"></a>

## UDMXControlConsoleFixturePatchFunctionFader::GetAttributeName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchFunctionFader.h, строка 27 · function

```
const FDMXAttributeName & UDMXControlConsoleFixturePatchFunctionFader::GetAttributeName() const
```

Границы Ctags · строки 27–27

```
27 Возвращает Attribute
```

<a id="sym-863752"></a>

## UDMXControlConsoleFixturePatchFunctionFader::GetPhysicalUnit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchFunctionFader.h, строка 30 · function

```
EDMXGDTFPhysicalUnit UDMXControlConsoleFixturePatchFunctionFader::GetPhysicalUnit() const
```

AST · строки 30–30

```
30 Возвращает PhysicalUnit
```

<a id="sym-863753"></a>

## UDMXControlConsoleFixturePatchFunctionFader::GetPhysicalFrom

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchFunctionFader.h, строка 33 · function

```
double UDMXControlConsoleFixturePatchFunctionFader::GetPhysicalFrom() const
```

AST · строки 33–33

```
33 Возвращает PhysicalFrom
```

<a id="sym-863754"></a>

## UDMXControlConsoleFixturePatchFunctionFader::GetPhysicalTo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchFunctionFader.h, строка 36 · function

```
double UDMXControlConsoleFixturePatchFunctionFader::GetPhysicalTo() const
```

AST · строки 36–36

```
36 Возвращает PhysicalTo
```

<a id="sym-863755"></a>

## UDMXControlConsoleFixturePatchFunctionFader::GetPhysicalValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchFunctionFader.h, строка 39 · prototype

```
double UDMXControlConsoleFixturePatchFunctionFader::GetPhysicalValue() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863942)

Комментарий исходника

```
Returns the physical value of this Fader
```

<a id="sym-863756"></a>

## UDMXControlConsoleFixturePatchFunctionFader::GetAttributePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchFunctionFader.h, строка 42 · function

```
FName UDMXControlConsoleFixturePatchFunctionFader::GetAttributePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFixturePatchFunctionFader, Attribute. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFixturePatchFunctionFader, Attribute)
```

<a id="sym-863757"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetOwnerFaderGroupChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 28 · prototype

```
UDMXControlConsoleFaderGroup & UDMXControlConsoleFixturePatchMatrixCell::GetOwnerFaderGroupChecked() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863943)

Комментарий исходника

```
~ Being IDMXControlConsoleFaderGroupElementInterface
```

<a id="sym-863758"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 29 · prototype

```
UDMXControlConsoleControllerBase * UDMXControlConsoleFixturePatchMatrixCell::GetElementController() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863944)

<a id="sym-863759"></a>

## UDMXControlConsoleFixturePatchMatrixCell::SetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 30 · prototype

```
void UDMXControlConsoleFixturePatchMatrixCell::SetElementController(UDMXControlConsoleControllerBase * NewController)
```

[Разбор связанной реализации](symbols-0864.md#sym-863945)

<a id="sym-863760"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 31 · prototype

```
int32 UDMXControlConsoleFixturePatchMatrixCell::GetIndex() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863946)

<a id="sym-863761"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 32 · function

```
const TArray<UDMXControlConsoleFaderBase * > & UDMXControlConsoleFixturePatchMatrixCell::GetFaders() const
```

Границы Ctags · строки 32–32

```
32 Возвращает CellAttributeFaders
```

<a id="sym-863762"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetUniverseID

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 33 · prototype

```
int32 UDMXControlConsoleFixturePatchMatrixCell::GetUniverseID() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863947)

<a id="sym-863763"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 34 · prototype

```
int32 UDMXControlConsoleFixturePatchMatrixCell::GetStartingAddress() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863948)

<a id="sym-863764"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetEndingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 35 · prototype

```
int32 UDMXControlConsoleFixturePatchMatrixCell::GetEndingAddress() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863949)

<a id="sym-863765"></a>

## UDMXControlConsoleFixturePatchMatrixCell::SetIsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 37 · prototype

```
void UDMXControlConsoleFixturePatchMatrixCell::SetIsMatchingFilter(bool bMatches)
```

[Разбор связанной реализации](symbols-0864.md#sym-863950)

<a id="sym-863766"></a>

## UDMXControlConsoleFixturePatchMatrixCell::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 39 · prototype

```
void UDMXControlConsoleFixturePatchMatrixCell::Destroy()
```

[Разбор связанной реализации](symbols-0864.md#sym-863951)

<a id="sym-863767"></a>

## UDMXControlConsoleFixturePatchMatrixCell::AddFixturePatchCellAttributeFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 43 · prototype

```
UDMXControlConsoleFixturePatchCellAttributeFader * UDMXControlConsoleFixturePatchMatrixCell::AddFixturePatchCellAttributeFader(const FDMXFixtureCellAttribute & CellAttribute,const int32 InUniverseID,const int32 StartingChannel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863952)

Комментарий исходника

```
Adds a Matrix Cell Fader to this Matrix Cell
```

<a id="sym-863768"></a>

## UDMXControlConsoleFixturePatchMatrixCell::DeleteCellAttributeFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 46 · prototype

```
void UDMXControlConsoleFixturePatchMatrixCell::DeleteCellAttributeFader(UDMXControlConsoleFixturePatchCellAttributeFader * CellAttributeFader)
```

[Разбор связанной реализации](symbols-0864.md#sym-863953)

Комментарий исходника

```
Deletes a Matrix Cell Fader from this Matrix Cell
```

<a id="sym-863769"></a>

## UDMXControlConsoleFixturePatchMatrixCell::SetPropertiesFromCell

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 49 · prototype

```
void UDMXControlConsoleFixturePatchMatrixCell::SetPropertiesFromCell(const FDMXCell & Cell,const int32 InUniverseID,const int32 InStartingChannel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863954)

Комментарий исходника

```
Sets Fader's properties values from the given AttributeToChannel map
```

<a id="sym-863770"></a>

## UDMXControlConsoleFixturePatchMatrixCell::SortElementsByStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 52 · prototype

```
void UDMXControlConsoleFixturePatchMatrixCell::SortElementsByStartingAddress() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863955)

Комментарий исходника

```
Sorts the array of Elements by their starting address
```

<a id="sym-863771"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetCellID

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 55 · function

```
int32 UDMXControlConsoleFixturePatchMatrixCell::GetCellID() const
```

AST · строки 55–55

```
55 Возвращает CellID
```

<a id="sym-863772"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetCellX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 58 · function

```
int32 UDMXControlConsoleFixturePatchMatrixCell::GetCellX() const
```

AST · строки 58–58

```
58 Возвращает CellX
```

<a id="sym-863773"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetCellY

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 61 · function

```
int32 UDMXControlConsoleFixturePatchMatrixCell::GetCellY() const
```

AST · строки 61–61

```
61 Возвращает CellY
```

<a id="sym-863774"></a>

## UDMXControlConsoleFixturePatchMatrixCell::HasVisibleInEditorCellAttributeFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 65 · prototype

```
bool UDMXControlConsoleFixturePatchMatrixCell::HasVisibleInEditorCellAttributeFaders() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863957)

Комментарий исходника

```
True if there's at least one CellAttributeFader visible in Editor
```

<a id="sym-863775"></a>

## UDMXControlConsoleFixturePatchMatrixCell::ShowAllFadersInEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 68 · prototype

```
void UDMXControlConsoleFixturePatchMatrixCell::ShowAllFadersInEditor()
```

[Разбор связанной реализации](symbols-0864.md#sym-863958)

Комментарий исходника

```
Sets in Editor visibility state of all elements to true
```

<a id="sym-863776"></a>

## UDMXControlConsoleFixturePatchMatrixCell::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 72 · prototype

```
void UDMXControlConsoleFixturePatchMatrixCell::PostLoad()
```

[Разбор связанной реализации](symbols-0864.md#sym-863959)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-863777"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetCellXPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 76 · function

```
FName UDMXControlConsoleFixturePatchMatrixCell::GetCellXPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFixturePatchMatrixCell, CellX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFixturePatchMatrixCell, CellX)
```

<a id="sym-863778"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetCellYPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 77 · function

```
FName UDMXControlConsoleFixturePatchMatrixCell::GetCellYPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFixturePatchMatrixCell, CellY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFixturePatchMatrixCell, CellY)
```

<a id="sym-863779"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetCellAttributeFadersPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 78 · function

```
FName UDMXControlConsoleFixturePatchMatrixCell::GetCellAttributeFadersPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFixturePatchMatrixCell, CellAttributeFaders. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFixturePatchMatrixCell, CellAttributeFaders)
```

<a id="sym-863780"></a>

## UDMXControlConsoleFixturePatchMatrixCell::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 82 · prototype

```
void UDMXControlConsoleFixturePatchMatrixCell::OnFixturePatchChanged(const UDMXEntityFixturePatch * InFixturePatch)
```

[Разбор связанной реализации](symbols-0864.md#sym-863960)

Комментарий исходника

```
Called when the Fixture Patch is changed inside its DMX Library
```

<a id="sym-863781"></a>

## UDMXControlConsoleFixturePatchMatrixCell::UpdateFixturePatchCellAttributeFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleFixturePatchMatrixCell.h, строка 85 · prototype

```
void UDMXControlConsoleFixturePatchMatrixCell::UpdateFixturePatchCellAttributeFaders(UDMXEntityFixturePatch * InFixturePatch)
```

[Разбор связанной реализации](symbols-0864.md#sym-863961)

Комментарий исходника

```
Updates CellAttributeFaders properties according to the given FixturePatch
```

<a id="sym-863782"></a>

## UDMXControlConsoleRawFader::UDMXControlConsoleRawFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleRawFader.h, строка 19 · prototype

```
UDMXControlConsoleRawFader::UDMXControlConsoleRawFader()
```

[Разбор связанной реализации](symbols-0864.md#sym-863966)

Комментарий исходника

```
Constructor
```

<a id="sym-863783"></a>

## UDMXControlConsoleRawFader::SetDataType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleRawFader.h, строка 22 · function

```
void UDMXControlConsoleRawFader::SetDataType(EDMXFixtureSignalFormat InDataType)
```

Передаёт управление Super::SetDataType с аргументами InDataType. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает Super::SetDataType(InDataType)
```

<a id="sym-863784"></a>

## UDMXControlConsoleRawFader::SetUniverseID

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleRawFader.h, строка 23 · function

```
void UDMXControlConsoleRawFader::SetUniverseID(int32 InUniversID)
```

Передаёт управление Super::SetUniverseID с аргументами InUniversID. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает Super::SetUniverseID(InUniversID)
```

<a id="sym-863785"></a>

## UDMXControlConsoleRawFader::SetAddressRange

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/DMXControlConsoleRawFader.h, строка 24 · function

```
void UDMXControlConsoleRawFader::SetAddressRange(int32 InStartingAddress)
```

Передаёт управление Super::SetAddressRange с аргументами InStartingAddress. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает Super::SetAddressRange(InStartingAddress)
```

<a id="sym-863786"></a>

## IDMXControlConsoleFaderGroupElement::GetOwnerFaderGroupChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/IDMXControlConsoleFaderGroupElement.h, строка 32 · prototype

```
UDMXControlConsoleFaderGroup & IDMXControlConsoleFaderGroupElement::GetOwnerFaderGroupChecked() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863787"></a>

## IDMXControlConsoleFaderGroupElement::GetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/IDMXControlConsoleFaderGroupElement.h, строка 35 · prototype

```
UDMXControlConsoleControllerBase * IDMXControlConsoleFaderGroupElement::GetElementController() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863788"></a>

## IDMXControlConsoleFaderGroupElement::SetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/IDMXControlConsoleFaderGroupElement.h, строка 38 · prototype

```
void IDMXControlConsoleFaderGroupElement::SetElementController(UDMXControlConsoleControllerBase * NewController)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863789"></a>

## IDMXControlConsoleFaderGroupElement::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/IDMXControlConsoleFaderGroupElement.h, строка 41 · prototype

```
int32 IDMXControlConsoleFaderGroupElement::GetIndex() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863790"></a>

## IDMXControlConsoleFaderGroupElement::GetFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/IDMXControlConsoleFaderGroupElement.h, строка 44 · prototype

```
const TArray<UDMXControlConsoleFaderBase * > & IDMXControlConsoleFaderGroupElement::GetFaders() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863791"></a>

## IDMXControlConsoleFaderGroupElement::GetUniverseID

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/IDMXControlConsoleFaderGroupElement.h, строка 47 · prototype

```
int32 IDMXControlConsoleFaderGroupElement::GetUniverseID() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863792"></a>

## IDMXControlConsoleFaderGroupElement::GetStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/IDMXControlConsoleFaderGroupElement.h, строка 50 · prototype

```
int32 IDMXControlConsoleFaderGroupElement::GetStartingAddress() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863793"></a>

## IDMXControlConsoleFaderGroupElement::GetEndingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/IDMXControlConsoleFaderGroupElement.h, строка 53 · prototype

```
int32 IDMXControlConsoleFaderGroupElement::GetEndingAddress() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863794"></a>

## IDMXControlConsoleFaderGroupElement::IsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/IDMXControlConsoleFaderGroupElement.h, строка 57 · function

```
bool IDMXControlConsoleFaderGroupElement::IsMatchingFilter() const
```

AST · строки 57–57

```
57 Возвращает bIsMatchingFilter
```

<a id="sym-863795"></a>

## IDMXControlConsoleFaderGroupElement::SetIsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/IDMXControlConsoleFaderGroupElement.h, строка 60 · function

```
void IDMXControlConsoleFaderGroupElement::SetIsMatchingFilter(bool bMatches)
```

Выполняет присваивание bIsMatchingFilter из bMatches. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в bIsMatchingFilter значение bMatches
```

<a id="sym-863796"></a>

## IDMXControlConsoleFaderGroupElement::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/IDMXControlConsoleFaderGroupElement.h, строка 64 · prototype

```
void IDMXControlConsoleFaderGroupElement::Destroy()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-863797"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/Layouts/Controllers/DMXControlConsoleControllerBase.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPropertiesChangedDelegate,FPropertyChangedEvent &)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertiesChangedDelegate,FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-863798"></a>

## UDMXControlConsoleControllerBase::IsLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/Layouts/Controllers/DMXControlConsoleControllerBase.h, строка 23 · function

```
bool UDMXControlConsoleControllerBase::IsLocked() const
```

AST · строки 23–23

```
23 Возвращает bIsLocked
```

<a id="sym-863799"></a>

## UDMXControlConsoleControllerBase::GetOnPropertiesChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/Layouts/Controllers/DMXControlConsoleControllerBase.h, строка 27 · function

```
FOnPropertiesChangedDelegate & UDMXControlConsoleControllerBase::GetOnPropertiesChanged()
```

Границы Ctags · строки 27–27

```
27 Возвращает OnPropertiesChanged
```

<a id="sym-863800"></a>

## UDMXControlConsoleControllerBase::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/Layouts/Controllers/DMXControlConsoleControllerBase.h, строка 30 · prototype

```
void UDMXControlConsoleControllerBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0864.md#sym-863967)

Комментарий исходника

```
~ Begin of UObject interface
```

<a id="sym-863801"></a>

## UDMXControlConsoleControllerBase::GetIsLockedPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Internal/Layouts/Controllers/DMXControlConsoleControllerBase.h, строка 35 · function

```
FName UDMXControlConsoleControllerBase::GetIsLockedPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleControllerBase, bIsLocked. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleControllerBase, bIsLocked)
```

<a id="sym-863802"></a>

## UDMXControlConsole::UDMXControlConsole

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsole.cpp, строка 11 · function

```
UDMXControlConsole::UDMXControlConsole()
```

AST · строки 11–14

```
13 Записывает в ControlConsoleData значение CreateDefaultSubobject<UDMXControlConsoleData>(TEXT("ControlConsoleData"))
```

<a id="sym-863803"></a>

## UDMXControlConsole::CopyControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsole.cpp, строка 16 · function

```
void UDMXControlConsole::CopyControlConsoleData(UDMXControlConsoleData * InControlConsoleData)
```

AST · строки 16–35

```
18 Если (!InControlConsoleData)
20   Завершает вызов без значения
24 Если (InControlConsoleData->GetPackage() == GetTransientPackage())
26   Записывает в ControlConsoleData значение InControlConsoleData
28 Иначе
30   Записывает в ControlConsoleData значение DuplicateObject<UDMXControlConsoleData>(InControlConsoleData, this)
33 Вызывает ControlConsoleData->Rename(nullptr, this)
34 Вызывает ControlConsoleData->SetFlags(RF_Public | RF_Standalone | RF_Transactional)
```

<a id="sym-863804"></a>

## UDMXControlConsole::Serialize

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsole.cpp, строка 37 · function

```
void UDMXControlConsole::Serialize(FArchive & Ar)
```

AST · строки 37–47

```
39 Вызывает Super::Serialize(Ar)
41 Ветка препроцессора — #if WITH_EDITOR
42   Если (Ar.IsSaving() && Ar.IsPersistent())
44     Вызывает OnControlConsoleSaved.Broadcast(this)
```

<a id="sym-863805"></a>

## ADMXControlConsoleActor::ADMXControlConsoleActor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 18 · function

```
ADMXControlConsoleActor::ADMXControlConsoleActor()
```

AST · строки 18–22

```
20 Записывает в RootSceneComponent значение CreateDefaultSubobject<USceneComponent>("SceneComponent")
21 Записывает в RootComponent значение RootSceneComponent
```

<a id="sym-863806"></a>

## ADMXControlConsoleActor::SetDMXControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 25 · function

```
void ADMXControlConsoleActor::SetDMXControlConsoleData(UDMXControlConsoleData * InControlConsoleData)
```

AST · строки 25–36

```
27 Если (!ensureAlwaysMsgf(!ControlConsoleData, TEXT("Tried to set the DMXControlConsole for %s, but it already has one set. Changing the control console is not supported."), *GetName()))
29   Завершает вызов без значения
32 Если (InControlConsoleData)
34   Записывает в ControlConsoleData значение InControlConsoleData
```

<a id="sym-863807"></a>

## ADMXControlConsoleActor::StartSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 39 · function

```
void ADMXControlConsoleActor::StartSendingDMX()
```

AST · строки 39–45

```
41 Если (ControlConsoleData)
43   Вызывает ControlConsoleData->StartSendingDMX()
```

<a id="sym-863808"></a>

## ADMXControlConsoleActor::StopSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 47 · function

```
void ADMXControlConsoleActor::StopSendingDMX()
```

AST · строки 47–53

```
49 Если (ControlConsoleData)
51   Вызывает ControlConsoleData->StopSendingDMX()
```

<a id="sym-863809"></a>

## ADMXControlConsoleActor::PauseSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 55 · function

```
void ADMXControlConsoleActor::PauseSendingDMX()
```

AST · строки 55–61

```
57 Если (ControlConsoleData)
59   Вызывает ControlConsoleData->PauseSendingDMX()
```

<a id="sym-863810"></a>

## ADMXControlConsoleActor::ResetToDefault

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 63 · function

```
void ADMXControlConsoleActor::ResetToDefault()
```

AST · строки 63–93

```
65 Если (!ControlConsoleData)
67   Завершает вызов без значения
70 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroups = ControlConsoleData->GetAllFaderGroups();
71 Перебор — for (const UDMXControlConsoleFaderGroup* FaderGroup : FaderGroups)
73   Если (!FaderGroup)
75     Переходит к следующей итерации — continue;
78   Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = FaderGroup->GetAllFaders();
79   Перебор — for (UDMXControlConsoleFaderBase* Fader : Faders)
81     Если (!Fader)
83       Переходит к следующей итерации — continue;
86     Вызывает Fader->ResetToDefault()
90 Ветка препроцессора — #if WITH_EDITOR
91   Вызывает OnControlConsoleReset.Broadcast()
```

<a id="sym-863811"></a>

## ADMXControlConsoleActor::ResetToZero

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 95 · function

```
void ADMXControlConsoleActor::ResetToZero()
```

AST · строки 95–125

```
97 Если (!ControlConsoleData)
99   Завершает вызов без значения
102 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroups = ControlConsoleData->GetAllFaderGroups();
103 Перебор — for (const UDMXControlConsoleFaderGroup* FaderGroup : FaderGroups)
105   Если (!FaderGroup)
107     Переходит к следующей итерации — continue;
110   Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = FaderGroup->GetAllFaders();
111   Перебор — for (UDMXControlConsoleFaderBase* Fader : Faders)
113     Если (!Fader)
115       Переходит к следующей итерации — continue;
118     Вызывает Fader->SetValue(0)
122 Ветка препроцессора — #if WITH_EDITOR
123   Вызывает OnControlConsoleReset.Broadcast()
```

<a id="sym-863812"></a>

## ADMXControlConsoleActor::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 127 · function

```
void ADMXControlConsoleActor::PostLoad()
```

AST · строки 127–134

```
129 Вызывает Super::PostLoad()
131 Ветка препроцессора — #if WITH_EDITOR
132   Вызывает ApplySendDMXInEditorState()
```

<a id="sym-863813"></a>

## ADMXControlConsoleActor::BeginPlay

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 136 · function

```
void ADMXControlConsoleActor::BeginPlay()
```

AST · строки 136–148

```
138 Вызывает Super::BeginPlay()
140 Если (bAutoActivate)
142   Вызывает StartSendingDMX()
145 Ветка препроцессора — #if WITH_EDITOR
146   Записывает в bIsPlayInWorld значение true
```

<a id="sym-863814"></a>

## ADMXControlConsoleActor::EndPlay

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 150 · function

```
void ADMXControlConsoleActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 150–160

```
152 Вызывает Super::EndPlay(EndPlayReason)
154 Ветка препроцессора — #if WITH_EDITOR
155   Записывает в bIsPlayInWorld значение false
156   Вызывает ApplySendDMXInEditorState()
157   Ветка препроцессора — #else
158     Вызывает StopSendingDMX()
```

<a id="sym-863815"></a>

## ADMXControlConsoleActor::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 163 · function

```
void ADMXControlConsoleActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 163–173

```
165 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
167 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
168 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ADMXControlConsoleActor, bSendDMXInEditor) || PropertyName == GET_MEMBER_NAME_CHECKED(ADMXControlConsoleActor, bAutoActivate))
171   Вызывает ApplySendDMXInEditorState()
```

<a id="sym-863816"></a>

## ADMXControlConsoleActor::ApplySendDMXInEditorState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleActor.cpp, строка 177 · function

```
void ADMXControlConsoleActor::ApplySendDMXInEditorState()
```

AST · строки 177–191

```
179 Если (ControlConsoleData)
181   Объявляет — const bool bShouldSendDMX = bAutoActivate && (bIsPlayInWorld || bSendDMXInEditor);
182   Если (bShouldSendDMX)
184     Вызывает ControlConsoleData->StartSendingDMX()
186   Иначе
188     Вызывает ControlConsoleData->StopSendingDMX()
```

<a id="sym-863817"></a>

## UDMXControlConsoleCueStack::AddNewCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleCueStack.cpp, строка 10 · function

```
FDMXControlConsoleCue * UDMXControlConsoleCueStack::AddNewCue(const TArray<UDMXControlConsoleFaderBase * > & Faders,const FString CueLabel,const FLinearColor CueColor)
```

AST · строки 10–26

```
12 Если (Faders.IsEmpty())
14   Возвращает nullptr
17 Объявляет — FDMXControlConsoleCue NewCue;
18 Записывает в NewCue.CueLabel значение GenerateUniqueCueLabel(CueLabel)
19 Записывает в NewCue.CueColor значение CueColor == FLinearColor::Transparent ? FLinearColor::MakeRandomColor() : CueColor
21 Вызывает CuesArray.Add(NewCue)
23 Вызывает UpdateCueData(NewCue.CueID, Faders)
25 Возвращает &CuesArray.Last()
```

<a id="sym-863818"></a>

## UDMXControlConsoleCueStack::RemoveCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleCueStack.cpp, строка 28 · function

```
void UDMXControlConsoleCueStack::RemoveCue(const FDMXControlConsoleCue & Cue)
```

AST · строки 28–33

```
30 Вызывает CuesArray.Remove(Cue)
32 Вызывает OnCueStackChanged.Broadcast()
```

<a id="sym-863819"></a>

## UDMXControlConsoleCueStack::FindCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleCueStack.cpp, строка 35 · function

```
FDMXControlConsoleCue * UDMXControlConsoleCueStack::FindCue(const FGuid CueID)
```

Возвращает результат Algo::FindBy с аргументами CuesArray, CueID, &FDMXControlConsoleCue::CueID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает Algo::FindBy(CuesArray, CueID, &FDMXControlConsoleCue::CueID)
```

<a id="sym-863820"></a>

## UDMXControlConsoleCueStack::FindCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleCueStack.cpp, строка 40 · function

```
FDMXControlConsoleCue * UDMXControlConsoleCueStack::FindCue(const FString & CueLabel)
```

Возвращает результат Algo::FindBy с аргументами CuesArray, CueLabel, &FDMXControlConsoleCue::CueLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Algo::FindBy(CuesArray, CueLabel, &FDMXControlConsoleCue::CueLabel)
```

<a id="sym-863821"></a>

## UDMXControlConsoleCueStack::UpdateCueData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleCueStack.cpp, строка 45 · function

```
void UDMXControlConsoleCueStack::UpdateCueData(const FGuid CueID,const TArray<UDMXControlConsoleFaderBase * > & Faders)
```

AST · строки 45–68

```
47 Объявляет — FDMXControlConsoleCue* Cue = FindCue(CueID);
48 Если (!Cue)
50   Завершает вызов без значения
53 Вызывает Cue->FaderToValueMap.Reset()
54 Перебор — for (UDMXControlConsoleFaderBase* Fader : Faders)
56   Если (Fader)
58     Объявляет — const uint32 Value = Fader->GetValue();
59     Записывает в Cue->FaderToValueMap.FindOrAdd(Fader) значение Value
63 Вызывает OnCueStackChanged.Broadcast()
65 Ветка препроцессора — #if WITH_EDITOR
66   Записывает в bCanStore значение false
```

<a id="sym-863822"></a>

## UDMXControlConsoleCueStack::MoveCueToIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleCueStack.cpp, строка 70 · function

```
void UDMXControlConsoleCueStack::MoveCueToIndex(const FDMXControlConsoleCue & Cue,const uint32 NewIndex)
```

AST · строки 70–86

```
72 Если (!CuesArray.Contains(Cue) || !CuesArray.IsValidIndex(NewIndex))
74   Завершает вызов без значения
77 Если (CuesArray.IndexOfByKey(Cue) == NewIndex)
79   Завершает вызов без значения
82 Вызывает CuesArray.Remove(Cue)
83 Вызывает CuesArray.Insert(Cue, NewIndex)
85 Вызывает OnCueStackChanged.Broadcast()
```

<a id="sym-863823"></a>

## UDMXControlConsoleCueStack::Recall

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleCueStack.cpp, строка 88 · function

```
void UDMXControlConsoleCueStack::Recall(const FDMXControlConsoleCue & Cue)
```

AST · строки 88–112

```
90 Если (!CuesArray.Contains(Cue))
92   Завершает вызов без значения
95 Объявляет — const TMap<TWeakObjectPtr<UDMXControlConsoleFaderBase>, uint32>& FaderToValueMap = Cue.FaderToValueMap;
96 Перебор — for (const TTuple<TWeakObjectPtr<UDMXControlConsoleFaderBase>, uint32>& FaderToValue : FaderToValueMap)
98   Если (UDMXControlConsoleFaderBase* Fader = FaderToValue.Key.Get())
100     Объявляет — const uint32 Value = FaderToValue.Value;
102     Вызывает Fader->Modify()
103     Вызывает Fader->SetValue(Value)
107 Вызывает OnCueStackChanged.Broadcast()
109 Ветка препроцессора — #if WITH_EDITOR
110   Записывает в bCanStore значение false
```

<a id="sym-863824"></a>

## UDMXControlConsoleCueStack::Clear

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleCueStack.cpp, строка 114 · function

```
void UDMXControlConsoleCueStack::Clear()
```

AST · строки 114–119

```
116 Вызывает CuesArray.Reset()
118 Вызывает OnCueStackChanged.Broadcast()
```

<a id="sym-863825"></a>

## UDMXControlConsoleCueStack::OnFadersPropertiesChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleCueStack.cpp, строка 122 · function

```
void UDMXControlConsoleCueStack::OnFadersPropertiesChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 122–128

```
124 Если (!bCanStore)
126   Записывает в bCanStore значение true
```

<a id="sym-863826"></a>

## UDMXControlConsoleCueStack::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleCueStack.cpp, строка 131 · function

```
void UDMXControlConsoleCueStack::PostInitProperties()
```

AST · строки 131–141

```
133 Вызывает Super::PostInitProperties()
135 Ветка препроцессора — #if WITH_EDITOR
136   Если (!UDMXControlConsoleControllerBase::GetOnPropertiesChanged().IsBoundToObject(this))
138     Вызывает UDMXControlConsoleControllerBase::GetOnPropertiesChanged().AddUObject(this, &UDMXControlConsoleCueStack::OnFadersPropertiesChanged)
```

<a id="sym-863827"></a>

## UDMXControlConsoleCueStack::GenerateUniqueCueLabel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleCueStack.cpp, строка 143 · function

```
FString UDMXControlConsoleCueStack::GenerateUniqueCueLabel(const FString & CueLabel)
```

AST · строки 143–171

```
145 Объявляет — FString NewCueLabel = CueLabel;
146 Если (!NewCueLabel.IsEmpty() && !FindCue(NewCueLabel))
148   Возвращает NewCueLabel
150 Иначе
150   Если (NewCueLabel.IsEmpty() && CuesArray.IsEmpty())
152     Записывает в NewCueLabel значение TEXT("Cue 0")
155 Цикл — for (int32 Index = 0; Index < CuesArray.Num(); ++Index)
157   Записывает в NewCueLabel значение FString::Format(TEXT("Cue {0}"), { Index })
159   Объявляет — const FDMXControlConsoleCue* Cue = FindCue(NewCueLabel);
160   Если (Cue == nullptr)
162     Выходит из ближайшего цикла или switch — break;
164   Иначе
164     Если (Index == CuesArray.Num() - 1)
166       Записывает в NewCueLabel значение FString::Format(TEXT("Cue {0}"), { CuesArray.Num() })
170 Возвращает NewCueLabel
```

<a id="sym-863828"></a>

## UE::DMX::Private::GetFixturePatchChannelAbsolute

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 26 · function

```
int64 UE::DMX::Private::GetFixturePatchChannelAbsolute(const UDMXEntityFixturePatch * FixturePatch)
```

AST · строки 26–36

```
28 Если (FixturePatch)
30   Возвращает (int64)FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel()
32 Иначе
34   Возвращает TNumericLimits<int32>::Max()
```

<a id="sym-863829"></a>

## UDMXControlConsoleData::UDMXControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 40 · function

```
UDMXControlConsoleData::UDMXControlConsoleData()
```

AST · строки 40–43

```
42 Записывает в CueStack значение CreateDefaultSubobject<UDMXControlConsoleCueStack>(TEXT("CueStack"))
```

<a id="sym-863830"></a>

## UDMXControlConsoleData::AddFaderGroupRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 45 · function

```
UDMXControlConsoleFaderGroupRow * UDMXControlConsoleData::AddFaderGroupRow(const int32 RowIndex=0)
```

AST · строки 45–57

```
47 Если (!ensureMsgf(RowIndex >= 0, TEXT("Invalid index. Cannot add new fader group row to '%s' correctly."), *GetName()))
49   Возвращает nullptr
52 Объявляет — UDMXControlConsoleFaderGroupRow* FaderGroupRow = NewObject<UDMXControlConsoleFaderGroupRow>(this, NAME_None, RF_Transactional);
53 Вызывает FaderGroupRows.Insert(FaderGroupRow, RowIndex)
54 Вызывает FaderGroupRow->AddFaderGroup(0)
56 Возвращает FaderGroupRow
```

<a id="sym-863831"></a>

## UDMXControlConsoleData::DeleteFaderGroupRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 59 · function

```
void UDMXControlConsoleData::DeleteFaderGroupRow(UDMXControlConsoleFaderGroupRow * FaderGroupRow)
```

AST · строки 59–72

```
61 Если (!ensureMsgf(FaderGroupRow, TEXT("Invalid fader group row, cannot delete from '%s'."), *GetName()))
63   Завершает вызов без значения
66 Если (!ensureMsgf(FaderGroupRows.Contains(FaderGroupRow), TEXT("'%s' is not owner of '%s'. Cannot delete fader group row correctly."), *GetName(), *FaderGroupRow->GetName()))
68   Завершает вызов без значения
71 Вызывает FaderGroupRows.Remove(FaderGroupRow)
```

<a id="sym-863832"></a>

## UDMXControlConsoleData::GetAllFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 74 · function

```
TArray<UDMXControlConsoleFaderGroup * > UDMXControlConsoleData::GetAllFaderGroups() const
```

AST · строки 74–95

```
76 Объявляет — TArray<UDMXControlConsoleFaderGroup*> AllFaderGroups;
78 Перебор — for (const TObjectPtr<UDMXControlConsoleFaderGroupRow>& FaderGroupRow : FaderGroupRows)
80   Если (!FaderGroupRow)
82     Переходит к следующей итерации — continue;
85   Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroups = FaderGroupRow->GetFaderGroups();
86   Если (FaderGroups.IsEmpty())
88     Переходит к следующей итерации — continue;
91   Вызывает AllFaderGroups.Append(FaderGroups)
94 Возвращает AllFaderGroups
```

<a id="sym-863833"></a>

## UDMXControlConsoleData::FindFaderGroupByFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 97 · function

```
UDMXControlConsoleFaderGroup * UDMXControlConsoleData::FindFaderGroupByFixturePatch(const UDMXEntityFixturePatch * InFixturePatch) const
```

AST · строки 97–112

```
99 Если (InFixturePatch)
101   Объявляет — const TArray<UDMXControlConsoleFaderGroup*> AllFaderGroups = GetAllFaderGroups();
102   Объявляет — UDMXControlConsoleFaderGroup* const* FaderGroupPtr = Algo::FindByPredicate(AllFaderGroups, [InFixturePatch](const UDMXControlConsoleFaderGroup* FaderGroup) { return IsValid(FaderGroup) && FaderGroup->GetFixturePatch() == InFixturePatch; });
108   Возвращает FaderGroupPtr ? *FaderGroupPtr : nullptr
111 Возвращает nullptr
```

<a id="sym-863834"></a>

## UDMXControlConsoleData::FindFaderGroupByFixturePatch::__anonfed2b1150102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 104 · function

```
UDMXControlConsoleData::FindFaderGroupByFixturePatch::__anonfed2b1150102(const UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [InFixturePatch]
105 Возвращает IsValid(FaderGroup) && FaderGroup->GetFixturePatch() == InFixturePatch
```

<a id="sym-863835"></a>

## UDMXControlConsoleData::GenerateFromDMXLibrary

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 114 · function

```
void UDMXControlConsoleData::GenerateFromDMXLibrary()
```

AST · строки 114–200

```
116 Вызывает ClearPatchedFaderGroups()
119 Если (!CachedWeakDMXLibrary.IsValid())
121   Завершает вызов без значения
124 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatchesInLibrary = CachedWeakDMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
127 Объявляет — auto FaderGroupsHasFixturePatchInUseLambda = [](const UDMXControlConsoleFaderGroup* FaderGroup) { return FaderGroup && FaderGroup->HasFixturePatch(); };
131 Объявляет — auto GetFixturePatchFromFaderGroupLambda = [](UDMXControlConsoleFaderGroup* FaderGroup) { return FaderGroup->GetFixturePatch(); };
135 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> AllFaderGroups = GetAllFaderGroups();
136 Объявляет — TArray<UDMXEntityFixturePatch*> AllFixturePatchesInUse;
137 Вызывает Algo::TransformIf(AllFaderGroups, AllFixturePatchesInUse, FaderGroupsHasFixturePatchInUseLambda, GetFixturePatchFromFaderGroupLambda)
139 Вызывает FixturePatchesInLibrary.RemoveAll([AllFixturePatchesInUse](UDMXEntityFixturePatch* FixturePatch) { return AllFixturePatchesInUse.Contains(FixturePatch); })
144 Объявляет — using namespace UE::DMX::Private;
145 Вызывает Algo::StableSortBy(FixturePatchesInLibrary, TFunction<int64(UDMXEntityFixturePatch*)>(&GetFixturePatchChannelAbsolute))
147 Ветка препроцессора — #if WITH_EDITOR
149   Объявляет — const float NumSteps = FixturePatchesInLibrary.Num();
150   Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("GenerateFromDMXLibrarySlowTask", "Updating Control Console..."));
151   Вызывает Task.MakeDialogDelayed(.5f)
154 Объявляет — int32 CurrentUniverseID = 0;
155 Цикл — for (int32 FixturePatchIndex = 0; FixturePatchIndex < FixturePatchesInLibrary.Num(); ++FixturePatchIndex)
157   Ветка препроцессора — #if WITH_EDITOR
158     Вызывает Task.EnterProgressFrame()
161   Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchesInLibrary[FixturePatchIndex];
162   Если (!FixturePatch)
164     Переходит к следующей итерации — continue;
167   Объявляет — const int32 UniverseID = FixturePatch->GetUniverseID();
168   Объявляет — UDMXControlConsoleFaderGroupRow* FaderGroupRow = nullptr;
169   Объявляет — UDMXControlConsoleFaderGroup* RowFirstFaderGroup = nullptr;
170   Если (UniverseID > CurrentUniverseID)
172     Записывает в CurrentUniverseID значение UniverseID
173     Записывает в FaderGroupRow значение AddFaderGroupRow(FaderGroupRows.Num())
174     Записывает в RowFirstFaderGroup значение FaderGroupRow->GetFaderGroups()[0]
176   Иначе
178     Записывает в FaderGroupRow значение FaderGroupRows.Last()
181   Если (!FaderGroupRow)
183     Переходит к следующей итерации — continue;
186   Объявляет — const int32 NextFaderGroupIndex = FaderGroupRow->GetFaderGroups().Num();
188   Объявляет — UDMXControlConsoleFaderGroup* FaderGroup = FaderGroupRow->AddFaderGroup(NextFaderGroupIndex);
189   Если (!FaderGroup)
191     Переходит к следующей итерации — continue;
193   Вызывает FaderGroup->GenerateFromFixturePatch(FixturePatch)
195   Если (RowFirstFaderGroup)
197     Вызывает FaderGroupRow->DeleteFaderGroup(RowFirstFaderGroup)
```

<a id="sym-863836"></a>

## UDMXControlConsoleData::GenerateFromDMXLibrary::__anonfed2b1150202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 128 · function

```
UDMXControlConsoleData::GenerateFromDMXLibrary::__anonfed2b1150202(const UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — []
129 Возвращает FaderGroup && FaderGroup->HasFixturePatch()
```

<a id="sym-863837"></a>

## UDMXControlConsoleData::GenerateFromDMXLibrary::__anonfed2b1150302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 132 · function

```
UDMXControlConsoleData::GenerateFromDMXLibrary::__anonfed2b1150302(UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — []
133 Возвращает FaderGroup->GetFixturePatch()
```

<a id="sym-863838"></a>

## UDMXControlConsoleData::GenerateFromDMXLibrary::__anonfed2b1150402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 140 · function

```
UDMXControlConsoleData::GenerateFromDMXLibrary::__anonfed2b1150402(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [AllFixturePatchesInUse]
141 Возвращает AllFixturePatchesInUse.Contains(FixturePatch)
```

<a id="sym-863839"></a>

## UDMXControlConsoleData::StartSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 202 · function

```
void UDMXControlConsoleData::StartSendingDMX()
```

AST · строки 202–206

```
204 Записывает в bPauseDMX значение false
205 Записывает в bSendDMX значение true
```

<a id="sym-863840"></a>

## UDMXControlConsoleData::StopSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 208 · function

```
void UDMXControlConsoleData::StopSendingDMX()
```

AST · строки 208–251

```
210 Записывает в bPauseDMX значение false
211 Записывает в bSendDMX значение false
214 Если (StopDMXMode == EDMXControlConsoleStopDMXMode::DoNotSendValues)
216   Завершает вызов без значения
219 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroups = GetAllFaderGroups();
220 Перебор — for (UDMXControlConsoleFaderGroup* FaderGroup : FaderGroups)
222   Объявляет — UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch();
223   Если (FixturePatch && StopDMXMode == EDMXControlConsoleStopDMXMode::SendDefaultValues)
225     Вызывает FixturePatch->SendDefaultValues()
227   Иначе
227     Если (FixturePatch && StopDMXMode == EDMXControlConsoleStopDMXMode::SendZeroValues)
229       Вызывает FixturePatch->SendZeroValues()
231     Иначе
234       Объявляет — const TMap<int32, TMap<int32, uint8>> UniverseToFragmentMap = FaderGroup->GetUniverseToFragmentMap();
235       Перебор — for (const TTuple<int32, TMap<int32, uint8>>& UniverseToFragementPair : UniverseToFragmentMap)
237         Объявляет — TMap<int32, uint8> ChannelToZeroValueMap;
238         Вызывает Algo::Transform(UniverseToFragementPair.Value, ChannelToZeroValueMap, [](const TPair<int32, uint8>& ChannelToValuePair) { return TPair<int32, uint8>(ChannelToValuePair.Key, 0); })
244         Перебор — for (const FDMXOutputPortSharedRef& OutputPort : OutputPorts)
246           Вызывает OutputPort->SendDMX(UniverseToFragementPair.Key, ChannelToZeroValueMap)
```

<a id="sym-863841"></a>

## UDMXControlConsoleData::StopSendingDMX::__anonfed2b1150502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 240 · function

```
UDMXControlConsoleData::StopSendingDMX::__anonfed2b1150502(const TPair<int32, uint8>& ChannelToValuePair)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — []
241 Возвращает TPair<int32, uint8>(ChannelToValuePair.Key, 0)
```

<a id="sym-863842"></a>

## UDMXControlConsoleData::PauseSendingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 253 · function

```
void UDMXControlConsoleData::PauseSendingDMX()
```

AST · строки 253–264

```
256 Объявляет — const EDMXControlConsoleStopDMXMode RestoreStopDMXMode = GetStopDMXMode();
257 Вызывает SetStopDMXMode(EDMXControlConsoleStopDMXMode::DoNotSendValues)
259 Вызывает StopSendingDMX()
261 Вызывает SetStopDMXMode(RestoreStopDMXMode)
263 Записывает в bPauseDMX значение true
```

<a id="sym-863843"></a>

## UDMXControlConsoleData::SetStopDMXMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 266 · function

```
void UDMXControlConsoleData::SetStopDMXMode(EDMXControlConsoleStopDMXMode NewStopDMXMode)
```

Выполняет присваивание StopDMXMode из NewStopDMXMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–269

```
268 Записывает в StopDMXMode значение NewStopDMXMode
```

<a id="sym-863844"></a>

## UDMXControlConsoleData::UpdateOutputPorts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 271 · function

```
void UDMXControlConsoleData::UpdateOutputPorts(const TArray<FDMXOutputPortSharedRef> InOutputPorts)
```

AST · строки 271–279

```
273 Если (InOutputPorts.IsEmpty())
275   Завершает вызов без значения
278 Записывает в OutputPorts значение InOutputPorts
```

<a id="sym-863845"></a>

## UDMXControlConsoleData::Clear

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 281 · function

```
void UDMXControlConsoleData::Clear(bool bOnlyPatchedFaderGroups)
```

AST · строки 281–298

```
283 Если (bOnlyPatchedFaderGroups)
285   Вызывает ClearPatchedFaderGroups()
287 Иначе
289   Вызывает ClearAll()
292 Вызывает CachedWeakDMXLibrary.Reset()
293 Вызывает SoftDMXLibraryPtr.Reset()
295 Ветка препроцессора — #if WITH_EDITOR
296   Вызывает OnDMXLibraryChangedDelegate.Broadcast()
```

<a id="sym-863846"></a>

## UDMXControlConsoleData::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 300 · function

```
void UDMXControlConsoleData::PostInitProperties()
```

AST · строки 300–308

```
302 Вызывает Super::PostInitProperties()
304 Если (!UDMXLibrary::GetOnEntitiesAdded().IsBoundToObject(this))
306   Вызывает UDMXLibrary::GetOnEntitiesAdded().AddUObject(this, &UDMXControlConsoleData::OnFixturePatchAddedToLibrary)
```

<a id="sym-863847"></a>

## UDMXControlConsoleData::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 310 · function

```
void UDMXControlConsoleData::PostLoad()
```

AST · строки 310–363

```
312 Вызывает Super::PostLoad()
314 Записывает в CachedWeakDMXLibrary значение Cast<UDMXLibrary>(SoftDMXLibraryPtr.ToSoftObjectPath().TryLoad())
316 Ветка препроцессора — #if WITH_EDITOR
318   Цикл — for (auto FaderGroupRowIt = FaderGroupRows.CreateIterator(); FaderGroupRowIt; ++FaderGroupRowIt)
320     Объявляет — const TObjectPtr<UDMXControlConsoleFaderGroupRow> FaderGroupRow = *FaderGroupRowIt;
321     Если (!FaderGroupRow || !FaderGroupRow->HasValidData())
323       Вызывает FaderGroupRowIt.RemoveCurrent()
328   Объявляет — TArray<UDMXEntity*> MissingFixturePatches;
329   Если (UDMXLibrary* DMXLibrary = CachedWeakDMXLibrary.Get())
331     Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
332     Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
334       Если (!FixturePatch)
336         Переходит к следующей итерации — continue;
339       Объявляет — const bool bFaderGroupRowContainsFixturePatch = FaderGroupRows.ContainsByPredicate( [FixturePatch](const UDMXControlConsoleFaderGroupRow* Row) { const bool bFaderGroupContainsFixturePatch = Row && Row->GetFaderGroups().ContainsByPredicate( [FixturePatch](const UDMXControlConsoleFaderGroup* FaderGroup) { return FaderGroup && FaderGroup->GetFixturePatch() == FixturePatch; }); return bFaderGroupContainsFixturePatch; });
353       Если (!bFaderGroupRowContainsFixturePatch)
355         Вызывает MissingFixturePatches.Add(FixturePatch)
360     Вызывает OnFixturePatchAddedToLibrary(DMXLibrary, MissingFixturePatches)
```

<a id="sym-863848"></a>

## UDMXControlConsoleData::PostLoad::__anonfed2b1150602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 341 · function

```
UDMXControlConsoleData::PostLoad::__anonfed2b1150602(const UDMXControlConsoleFaderGroupRow* Row)
```

Лямбда AST · строки 341–351

```
340 Захват лямбды — [FixturePatch]
342 Объявляет — const bool bFaderGroupContainsFixturePatch = Row && Row->GetFaderGroups().ContainsByPredicate( [FixturePatch](const UDMXControlConsoleFaderGroup* FaderGroup) { return FaderGroup && FaderGroup->GetFixturePatch() == FixturePatch; });
350 Возвращает bFaderGroupContainsFixturePatch
```

<a id="sym-863849"></a>

## UDMXControlConsoleData::PostLoad::__anonfed2b1150602::__anonfed2b1150702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 344 · function

```
UDMXControlConsoleData::PostLoad::__anonfed2b1150602::__anonfed2b1150702(const UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 344–348

```
343 Захват лямбды — [FixturePatch]
345 Возвращает FaderGroup && FaderGroup->GetFixturePatch() == FixturePatch
```

<a id="sym-863850"></a>

## UDMXControlConsoleData::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 366 · function

```
void UDMXControlConsoleData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 366–377

```
368 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
370 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
371 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXControlConsoleData, SoftDMXLibraryPtr))
373   Записывает в CachedWeakDMXLibrary значение Cast<UDMXLibrary>(SoftDMXLibraryPtr.ToSoftObjectPath().TryLoad())
375   Вызывает OnDMXLibraryChangedDelegate.Broadcast()
```

<a id="sym-863851"></a>

## UDMXControlConsoleData::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 380 · function

```
void UDMXControlConsoleData::Tick(float InDeltaTime)
```

AST · строки 380–454

```
383 Если (CachedWeakDMXLibrary.Get() != SoftDMXLibraryPtr)
385   Записывает в CachedWeakDMXLibrary значение SoftDMXLibraryPtr.LoadSynchronous()
386   Объявляет — const TArray<UDMXControlConsoleFaderGroup*> AllFaderGroups = GetAllFaderGroups();
387   Перебор — for (UDMXControlConsoleFaderGroup* FaderGroup : AllFaderGroups)
389     Если (FaderGroup)
391       Вызывает FaderGroup->ReloadFixturePatch()
395   Вызывает OnDMXLibraryReloadedDelegate.Broadcast()
398 Если (!bSendDMX)
400   Завершает вызов без значения
403 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
404 Объявляет — const FName DMXLibraryName = DMXLibrary ? DMXLibrary->GetFName() : "<Invalid DMX Library>";
406 Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(GetOutermost()->GetFName())
407 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroups = GetAllFaderGroups();
408 Перебор — for (const UDMXControlConsoleFaderGroup* FaderGroup : FaderGroups)
410   Если (!FaderGroup || !FaderGroup->IsEnabled())
412     Переходит к следующей итерации — continue;
415   Объявляет — UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch();
416   Если (FixturePatch)
419     Объявляет — const TMap<FDMXAttributeName, int32> AttributeMap = FaderGroup->GetAttributeMap();
420     Вызывает FixturePatch->SendDMX(AttributeMap)
423     Если (FaderGroup->HasMatrixProperties())
425       Объявляет — const TMap<FIntPoint, TMap<FDMXAttributeName, float>> CoordinateToAttributeMap = FaderGroup->GetMatrixCoordinateToAttributeMap();
426       Перебор — for (const TTuple<FIntPoint, TMap<FDMXAttributeName, float>>& CoordinateToAttribute : CoordinateToAttributeMap)
428         Объявляет — const FIntPoint CellCoordinate = CoordinateToAttribute.Key;
429         Объявляет — const TMap<FDMXAttributeName, float> AttributeToRelativeValueMap = CoordinateToAttribute.Value;
430         Перебор — for (const TTuple<FDMXAttributeName, float>& AttributeToRelativeValue : AttributeToRelativeValueMap)
432           Объявляет — const FDMXAttributeName& AttributeName = AttributeToRelativeValue.Key;
433           Объявляет — const float RelativeValue = AttributeToRelativeValue.Value;
434           Вызывает FixturePatch->SendNormalizedMatrixCellValue(CellCoordinate, AttributeName, RelativeValue)
439   Иначе
441     Вызывает UE_DMX_SCOPED_TRACE_SENDDMX("<No Patch>")
444     Объявляет — const TMap<int32, TMap<int32, uint8>> UniverseToFragmentMap = FaderGroup->GetUniverseToFragmentMap();
445     Перебор — for (const TTuple<int32, TMap<int32, uint8>>& UniverseToFragement : UniverseToFragmentMap)
447       Перебор — for (const FDMXOutputPortSharedRef& OutputPort : OutputPorts)
449         Вызывает OutputPort->SendDMX(UniverseToFragement.Key, UniverseToFragement.Value)
```

<a id="sym-863852"></a>

## UDMXControlConsoleData::GetStatId

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 456 · function

```
TStatId UDMXControlConsoleData::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UDMXControlConsoleData, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UDMXControlConsoleData, STATGROUP_Tickables)
```

<a id="sym-863853"></a>

## UDMXControlConsoleData::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 461 · function

```
ETickableTickType UDMXControlConsoleData::GetTickableTickType() const
```

AST · строки 461–464

```
463 Возвращает ETickableTickType::Always
```

<a id="sym-863854"></a>

## UDMXControlConsoleData::ClearPatchedFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 466 · function

```
void UDMXControlConsoleData::ClearPatchedFaderGroups()
```

AST · строки 466–483

```
468 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> AllFaderGroups = GetAllFaderGroups();
469 Перебор — for (UDMXControlConsoleFaderGroup* FaderGroup : AllFaderGroups)
471   Если (!FaderGroup)
473     Переходит к следующей итерации — continue;
476   Если (!FaderGroup->HasFixturePatch())
478     Переходит к следующей итерации — continue;
481   Вызывает FaderGroup->Destroy()
```

<a id="sym-863855"></a>

## UDMXControlConsoleData::ClearAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 485 · function

```
void UDMXControlConsoleData::ClearAll()
```

Передаёт управление FaderGroupRows.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 485–488

```
487 Вызывает FaderGroupRows.Reset()
```

<a id="sym-863856"></a>

## UDMXControlConsoleData::OnFixturePatchAddedToLibrary

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 490 · function

```
void UDMXControlConsoleData::OnFixturePatchAddedToLibrary(UDMXLibrary * Library,TArray<UDMXEntity * > Entities)
```

AST · строки 490–566

```
492 Если (Library != CachedWeakDMXLibrary)
494   Завершает вызов без значения
497 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches;
498 Вызывает Algo::TransformIf(Entities, FixturePatches, [](const UDMXEntity* Entity) { return Entity && Entity->GetClass() == UDMXEntityFixturePatch::StaticClass(); }, [](UDMXEntity* Entity) { return CastChecked<UDMXEntityFixturePatch>(Entity); })
508 Объявляет — using namespace UE::DMX::Private;
509 Вызывает Algo::StableSortBy(FixturePatches, TFunction<int64(UDMXEntityFixturePatch*)>(&GetFixturePatchChannelAbsolute))
511 Ветка препроцессора — #if WITH_EDITOR
512   Объявляет — const float NumSteps = Entities.Num();
513   Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("OnFixturePatchAddedToLibrarySlowTask", "Updating Control Console..."));
514   Вызывает Task.MakeDialogDelayed(.5f)
518 Объявляет — int32 CurrentUniverseID = 0;
519 Перебор — for (UDMXEntity* Entity : Entities)
521   Ветка препроцессора — #if WITH_EDITOR
522     Вызывает Task.EnterProgressFrame()
525   Объявляет — UDMXEntityFixturePatch* FixturePatch = Cast<UDMXEntityFixturePatch>(Entity);
526   Если (!FixturePatch)
528     Переходит к следующей итерации — continue;
531   Объявляет — const int32 UniverseID = FixturePatch->GetUniverseID();
532   Объявляет — UDMXControlConsoleFaderGroupRow* FaderGroupRow = nullptr;
533   Объявляет — UDMXControlConsoleFaderGroup* RowFirstFaderGroup = nullptr;
534   Если (UniverseID > CurrentUniverseID)
536     Записывает в CurrentUniverseID значение UniverseID
537     Записывает в FaderGroupRow значение AddFaderGroupRow(FaderGroupRows.Num())
538     Записывает в RowFirstFaderGroup значение FaderGroupRow->GetFaderGroups()[0]
540   Иначе
542     Записывает в FaderGroupRow значение FaderGroupRows.Last()
545   Если (!FaderGroupRow)
547     Переходит к следующей итерации — continue;
550   Объявляет — const int32 NextFaderGroupIndex = FaderGroupRow->GetFaderGroups().Num();
552   Объявляет — UDMXControlConsoleFaderGroup* FaderGroup = FaderGroupRow->AddFaderGroup(NextFaderGroupIndex);
553   Если (!FaderGroup)
555     Переходит к следующей итерации — continue;
557   Вызывает FaderGroup->GenerateFromFixturePatch(FixturePatch)
559   Если (RowFirstFaderGroup)
561     Вызывает FaderGroupRow->DeleteFaderGroup(RowFirstFaderGroup)
564   Вызывает OnFaderGroupAdded.Broadcast(FaderGroup)
```

<a id="sym-863857"></a>

## UDMXControlConsoleData::OnFixturePatchAddedToLibrary::__anonfed2b1150802

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 500 · function

```
UDMXControlConsoleData::OnFixturePatchAddedToLibrary::__anonfed2b1150802(const UDMXEntity* Entity)
```

Лямбда AST · строки 500–502

```
499 Захват лямбды — []
501 Возвращает Entity && Entity->GetClass() == UDMXEntityFixturePatch::StaticClass()
```

<a id="sym-863858"></a>

## UDMXControlConsoleData::OnFixturePatchAddedToLibrary::__anonfed2b1150902

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleData.cpp, строка 504 · function

```
UDMXControlConsoleData::OnFixturePatchAddedToLibrary::__anonfed2b1150902(UDMXEntity* Entity)
```

Лямбда AST · строки 504–506

```
503 Захват лямбды — []
505 Возвращает CastChecked<UDMXEntityFixturePatch>(Entity)
```

<a id="sym-863859"></a>

## UDMXControlConsoleFaderBase::GetOwnerFaderGroupChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 10 · function

```
UDMXControlConsoleFaderGroup & UDMXControlConsoleFaderBase::GetOwnerFaderGroupChecked() const
```

Границы Ctags · строки 10–16

```
12 Объявляет — UDMXControlConsoleFaderGroup* Outer = Cast<UDMXControlConsoleFaderGroup>(GetOuter());
13 Вызывает checkf(Outer, TEXT("Invalid outer for '%s', cannot get fader owner correctly."), *GetName())
15 Возвращает *Outer
```

<a id="sym-863860"></a>

## UDMXControlConsoleFaderBase::GetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 18 · function

```
UDMXControlConsoleControllerBase * UDMXControlConsoleFaderBase::GetElementController() const
```

Возвращает результат CachedWeakElementController.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает CachedWeakElementController.Get()
```

<a id="sym-863861"></a>

## UDMXControlConsoleFaderBase::SetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 23 · function

```
void UDMXControlConsoleFaderBase::SetElementController(UDMXControlConsoleControllerBase * NewController)
```

AST · строки 23–27

```
25 Записывает в SoftControllerPtr значение NewController
26 Записывает в CachedWeakElementController значение NewController
```

<a id="sym-863862"></a>

## UDMXControlConsoleFaderBase::UDMXControlConsoleFaderBase

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 29 · function

```
UDMXControlConsoleFaderBase::UDMXControlConsoleFaderBase()
```

AST · строки 29–33

```
30 Инициализирует — : DataType(EDMXFixtureSignalFormat::E8Bit)
32 Вызывает ThisFaderAsArray.Add(this)
```

<a id="sym-863863"></a>

## UDMXControlConsoleFaderBase::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 35 · function

```
int32 UDMXControlConsoleFaderBase::GetIndex() const
```

AST · строки 35–40

```
37 Объявляет — const UDMXControlConsoleFaderGroup& OwnerFaderGroup = GetOwnerFaderGroupChecked();
38 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& Elements = OwnerFaderGroup.GetElements();
39 Возвращает Elements.IndexOfByKey(this)
```

<a id="sym-863864"></a>

## UDMXControlConsoleFaderBase::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 42 · function

```
void UDMXControlConsoleFaderBase::Destroy()
```

AST · строки 42–55

```
44 Объявляет — UDMXControlConsoleFaderGroup& OwnerFaderGroup = GetOwnerFaderGroupChecked();
46 Ветка препроцессора — #if WITH_EDITOR
47   Вызывает OwnerFaderGroup.PreEditChange(UDMXControlConsoleFaderGroup::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderGroup::GetElementsPropertyName()))
50 Вызывает OwnerFaderGroup.DeleteElement(this)
52 Ветка препроцессора — #if WITH_EDITOR
53   Вызывает OwnerFaderGroup.PostEditChange()
```

<a id="sym-863865"></a>

## UDMXControlConsoleFaderBase::SetFaderName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 57 · function

```
void UDMXControlConsoleFaderBase::SetFaderName(const FString & NewName)
```

Выполняет присваивание FaderName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в FaderName значение NewName
```

<a id="sym-863866"></a>

## UDMXControlConsoleFaderBase::SetValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 62 · function

```
void UDMXControlConsoleFaderBase::SetValue(uint32 NewValue)
```

AST · строки 62–65

```
64 Записывает в Value значение FMath::Clamp(NewValue, MinValue, MaxValue)
```

<a id="sym-863867"></a>

## UDMXControlConsoleFaderBase::SetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 67 · function

```
void UDMXControlConsoleFaderBase::SetMinValue(uint32 NewMinValue)
```

AST · строки 67–71

```
69 Записывает в MinValue значение FMath::Clamp(NewMinValue, 0, MaxValue - 1)
70 Записывает в Value значение FMath::Clamp(Value, MinValue, MaxValue)
```

<a id="sym-863868"></a>

## UDMXControlConsoleFaderBase::SetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 73 · function

```
void UDMXControlConsoleFaderBase::SetMaxValue(uint32 NewMaxValue)
```

AST · строки 73–79

```
75 Объявляет — const uint8 NumChannels = static_cast<uint8>(DataType) + 1;
76 Объявляет — const uint32 ValueRange = static_cast<uint32>(FMath::Pow(2.f, 8.f * NumChannels) - 1);
77 Записывает в MaxValue значение FMath::Clamp(NewMaxValue, MinValue + 1, ValueRange)
78 Записывает в Value значение FMath::Clamp(Value, MinValue, MaxValue)
```

<a id="sym-863869"></a>

## UDMXControlConsoleFaderBase::SetEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 81 · function

```
void UDMXControlConsoleFaderBase::SetEnabled(bool bEnable)
```

Выполняет присваивание bIsEnabled из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в bIsEnabled значение bEnable
```

<a id="sym-863870"></a>

## UDMXControlConsoleFaderBase::IsLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 86 · function

```
bool UDMXControlConsoleFaderBase::IsLocked() const
```

AST · строки 86–90

```
88 Объявляет — const UDMXControlConsoleControllerBase* ElementController = GetElementController();
89 Возвращает ElementController && ElementController->IsLocked()
```

<a id="sym-863871"></a>

## UDMXControlConsoleFaderBase::SetLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 92 · function

```
void UDMXControlConsoleFaderBase::SetLocked(bool bLock)
```

Выполняет присваивание bIsLocked из bLock. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в bIsLocked значение bLock
```

<a id="sym-863872"></a>

## UDMXControlConsoleFaderBase::ResetToDefault

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 97 · function

```
void UDMXControlConsoleFaderBase::ResetToDefault()
```

Передаёт управление SetValue с аргументами DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает SetValue(DefaultValue)
```

<a id="sym-863873"></a>

## UDMXControlConsoleFaderBase::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 102 · function

```
void UDMXControlConsoleFaderBase::PostInitProperties()
```

AST · строки 102–108

```
104 Вызывает Super::PostInitProperties()
106 Записывает в FaderName значение GetName()
107 Записывает в DefaultValue значение MinValue
```

<a id="sym-863874"></a>

## UDMXControlConsoleFaderBase::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 110 · function

```
void UDMXControlConsoleFaderBase::PostLoad()
```

AST · строки 110–115

```
112 Вызывает Super::PostLoad()
114 Записывает в CachedWeakElementController значение Cast<UDMXControlConsoleControllerBase>(SoftControllerPtr.ToSoftObjectPath().TryLoad())
```

<a id="sym-863875"></a>

## UDMXControlConsoleFaderBase::SetUniverseID

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 117 · function

```
void UDMXControlConsoleFaderBase::SetUniverseID(int32 InUniverseID)
```

AST · строки 117–120

```
119 Записывает в UniverseID значение FMath::Clamp(InUniverseID, 1, DMX_MAX_UNIVERSE)
```

<a id="sym-863876"></a>

## UDMXControlConsoleFaderBase::SetValueRange

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 122 · function

```
void UDMXControlConsoleFaderBase::SetValueRange()
```

AST · строки 122–128

```
124 Объявляет — const uint8 NumChannels = static_cast<uint8>(DataType) + 1;
125 Объявляет — const uint32 ValueRange = ((uint32)FMath::Pow(2.f, 8.f * NumChannels) - 1);
126 Записывает в MaxValue значение ValueRange
127 Вызывает SetMinValue(MinValue)
```

<a id="sym-863877"></a>

## UDMXControlConsoleFaderBase::SetDataType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 130 · function

```
void UDMXControlConsoleFaderBase::SetDataType(EDMXFixtureSignalFormat InDataType)
```

AST · строки 130–135

```
132 Записывает в DataType значение InDataType
133 Вызывает SetAddressRange(StartingAddress)
134 Вызывает SetValueRange()
```

<a id="sym-863878"></a>

## UDMXControlConsoleFaderBase::SetAddressRange

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderBase.cpp, строка 137 · function

```
void UDMXControlConsoleFaderBase::SetAddressRange(int32 InStartingAddress)
```

AST · строки 137–142

```
139 Объявляет — uint8 NumChannels = static_cast<uint8>(DataType);
140 Записывает в StartingAddress значение FMath::Clamp(InStartingAddress, 1, DMX_MAX_ADDRESS - NumChannels)
141 Записывает в EndingAddress значение StartingAddress + NumChannels
```

<a id="sym-863879"></a>

## UDMXControlConsoleFaderGroup::AddRawFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 24 · function

```
UDMXControlConsoleRawFader * UDMXControlConsoleFaderGroup::AddRawFader()
```

AST · строки 24–39

```
26 Объявляет — int32 Universe;
27 Объявляет — int32 Address;
28 Вызывает GetNextAvailableUniverseAndAddress(Universe, Address)
30 Объявляет — UDMXControlConsoleRawFader* Fader = NewObject<UDMXControlConsoleRawFader>(this, NAME_None, RF_Transactional);
31 Вызывает Fader->SetUniverseID(Universe)
32 Вызывает Fader->SetAddressRange(Address)
33 Вызывает Fader->SetFaderName(FString::FromInt(Elements.Num() + 1))
34 Вызывает Elements.Add(Fader)
36 Вызывает OnElementAdded.Broadcast(Fader)
38 Возвращает Fader
```

<a id="sym-863880"></a>

## UDMXControlConsoleFaderGroup::AddFixturePatchFunctionFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 41 · function

```
UDMXControlConsoleFixturePatchFunctionFader * UDMXControlConsoleFaderGroup::AddFixturePatchFunctionFader(const FDMXFixtureFunction & FixtureFunction,const int32 InUniverseID,const int32 StartingChannel)
```

AST · строки 41–50

```
43 Объявляет — UDMXControlConsoleFixturePatchFunctionFader* Fader = NewObject<UDMXControlConsoleFixturePatchFunctionFader>(this, NAME_None, RF_Transactional);
44 Вызывает Fader->SetPropertiesFromFixtureFunction(FixtureFunction, InUniverseID, StartingChannel)
45 Вызывает Elements.Add(Fader)
47 Вызывает OnElementAdded.Broadcast(Fader)
49 Возвращает Fader
```

<a id="sym-863881"></a>

## UDMXControlConsoleFaderGroup::AddFixturePatchMatrixCell

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 52 · function

```
UDMXControlConsoleFixturePatchMatrixCell * UDMXControlConsoleFaderGroup::AddFixturePatchMatrixCell(const FDMXCell & Cell,const int32 InUniverseID,const int32 StartingChannel)
```

AST · строки 52–61

```
54 Объявляет — UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = NewObject<UDMXControlConsoleFixturePatchMatrixCell>(this, NAME_None, RF_Transactional);
55 Вызывает MatrixCell->SetPropertiesFromCell(Cell, InUniverseID, StartingChannel)
56 Вызывает Elements.Add(MatrixCell)
58 Вызывает OnElementAdded.Broadcast(MatrixCell)
60 Возвращает MatrixCell
```

<a id="sym-863882"></a>

## UDMXControlConsoleFaderGroup::DeleteElement

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 63 · function

```
void UDMXControlConsoleFaderGroup::DeleteElement(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & Element)
```

AST · строки 63–78

```
65 Если (!ensureMsgf(Element, TEXT("Invalid element, cannot delete from '%s'."), *GetName()))
67   Завершает вызов без значения
70 Если (!ensureMsgf(Elements.Contains(Element), TEXT("'%s' fader group is not owner of '%s'. Cannot delete element correctly."), *GetName(), *Element.GetObject()->GetName()))
72   Завершает вызов без значения
75 Вызывает Elements.Remove(Element)
77 Вызывает OnElementRemoved.Broadcast(Element.GetInterface())
```

<a id="sym-863883"></a>

## UDMXControlConsoleFaderGroup::ClearElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 80 · function

```
void UDMXControlConsoleFaderGroup::ClearElements()
```

Передаёт управление Elements.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Elements.Reset()
```

<a id="sym-863884"></a>

## UDMXControlConsoleFaderGroup::GetElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 85 · function

```
TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> UDMXControlConsoleFaderGroup::GetElements(bool bSortByUniverseAndAddress) const
```

AST · строки 85–107

```
87 Объявляет — TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> ElementsArray = Elements;
88 Если (bSortByUniverseAndAddress)
90   Объявляет — const auto SortElementsLambda = [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Item) { if (Item) { const int64 UniverseID = Item->GetUniverseID(); const int64 StartingChannel = Item->GetStartingAddress(); const int64 AbsoluteChannel = (UniverseID - 1) * DMX_MAX_ADDRESS + StartingChannel; return AbsoluteChannel; } return TNumericLimits<int64>::Max(); };
103   Вызывает Algo::StableSortBy(ElementsArray, SortElementsLambda)
106 Возвращает ElementsArray
```

<a id="sym-863885"></a>

## UDMXControlConsoleFaderGroup::GetElements::__anon1f44b42a0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 91 · function

```
UDMXControlConsoleFaderGroup::GetElements::__anon1f44b42a0102(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Item)
```

Лямбда AST · строки 91–101

```
90 Захват лямбды — []
92 Если (Item)
94   Объявляет — const int64 UniverseID = Item->GetUniverseID();
95   Объявляет — const int64 StartingChannel = Item->GetStartingAddress();
96   Объявляет — const int64 AbsoluteChannel = (UniverseID - 1) * DMX_MAX_ADDRESS + StartingChannel;
97   Возвращает AbsoluteChannel
100 Возвращает TNumericLimits<int64>::Max()
```

<a id="sym-863886"></a>

## UDMXControlConsoleFaderGroup::GetAllFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 109 · function

```
TArray<UDMXControlConsoleFaderBase * > UDMXControlConsoleFaderGroup::GetAllFaders() const
```

AST · строки 109–124

```
111 Объявляет — TArray<UDMXControlConsoleFaderBase*> AllFaders;
113 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
115   Если (!Element)
117     Переходит к следующей итерации — continue;
120   Вызывает AllFaders.Append(Element->GetFaders())
123 Возвращает AllFaders
```

<a id="sym-863887"></a>

## UDMXControlConsoleFaderGroup::SortElementsByStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 126 · function

```
void UDMXControlConsoleFaderGroup::SortElementsByStartingAddress() const
```

AST · строки 126–141

```
129 Объявляет — const auto SortElementsByStartingAddressLambda = [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Item) { if (Item) { const int32 StartingAddress = Item->GetStartingAddress(); return StartingAddress; } return TNumericLimits<int32>::Max(); };
140 Вызывает Algo::StableSortBy(Elements, SortElementsByStartingAddressLambda)
```

<a id="sym-863888"></a>

## UDMXControlConsoleFaderGroup::SortElementsByStartingAddress::__anon1f44b42a0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 130 · function

```
UDMXControlConsoleFaderGroup::SortElementsByStartingAddress::__anon1f44b42a0202(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Item)
```

Лямбда AST · строки 130–138

```
129 Захват лямбды — []
131 Если (Item)
133   Объявляет — const int32 StartingAddress = Item->GetStartingAddress();
134   Возвращает StartingAddress
137 Возвращает TNumericLimits<int32>::Max()
```

<a id="sym-863889"></a>

## UDMXControlConsoleFaderGroup::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 143 · function

```
int32 UDMXControlConsoleFaderGroup::GetIndex() const
```

AST · строки 143–149

```
145 Объявляет — const UDMXControlConsoleFaderGroupRow& FaderGroupRow = GetOwnerFaderGroupRowChecked();
147 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroups = FaderGroupRow.GetFaderGroups();
148 Возвращает FaderGroups.IndexOfByKey(this)
```

<a id="sym-863890"></a>

## UDMXControlConsoleFaderGroup::GetOwnerFaderGroupRowChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 151 · function

```
UDMXControlConsoleFaderGroupRow & UDMXControlConsoleFaderGroup::GetOwnerFaderGroupRowChecked() const
```

Границы Ctags · строки 151–157

```
153 Объявляет — UDMXControlConsoleFaderGroupRow* Outer = Cast<UDMXControlConsoleFaderGroupRow>(GetOuter());
154 Вызывает checkf(Outer, TEXT("Invalid outer for '%s', cannot get fader group owner correctly."), *GetName())
156 Возвращает *Outer
```

<a id="sym-863891"></a>

## UDMXControlConsoleFaderGroup::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 159 · function

```
UDMXControlConsoleControllerBase * UDMXControlConsoleFaderGroup::GetFaderGroupController() const
```

Возвращает результат CachedWeakFaderGroupController.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает CachedWeakFaderGroupController.Get()
```

<a id="sym-863892"></a>

## UDMXControlConsoleFaderGroup::SetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 164 · function

```
void UDMXControlConsoleFaderGroup::SetFaderGroupController(UDMXControlConsoleControllerBase * NewController)
```

AST · строки 164–168

```
166 Записывает в SoftControllerPtr значение NewController
167 Записывает в CachedWeakFaderGroupController значение NewController
```

<a id="sym-863893"></a>

## UDMXControlConsoleFaderGroup::SetFaderGroupName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 170 · function

```
void UDMXControlConsoleFaderGroup::SetFaderGroupName(const FString & NewName)
```

Выполняет присваивание FaderGroupName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в FaderGroupName значение NewName
```

<a id="sym-863894"></a>

## UDMXControlConsoleFaderGroup::GenerateFromFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 175 · function

```
void UDMXControlConsoleFaderGroup::GenerateFromFixturePatch(UDMXEntityFixturePatch * InFixturePatch)
```

AST · строки 175–216

```
177 Если (!InFixturePatch)
179   Завершает вызов без значения
182 Вызывает SubscribeToFixturePatchDelegates()
184 Вызывает Modify()
185 Записывает в FixturePatchRef значение InFixturePatch
187 Записывает в FaderGroupName значение InFixturePatch->GetDisplayName()
189 Вызывает ClearElements()
191 Объявляет — const int32 UniverseID = InFixturePatch->GetUniverseID();
192 Объявляет — const int32 StartingChannel = InFixturePatch->GetStartingChannel();
195 Объявляет — const TMap<FDMXAttributeName, FDMXFixtureFunction> FunctionsMap = InFixturePatch->GetAttributeFunctionsMap();
196 Перебор — for (const TTuple<FDMXAttributeName, FDMXFixtureFunction>& FunctionTuple : FunctionsMap)
198   Объявляет — const FDMXFixtureFunction FixtureFunction = FunctionTuple.Value;
199   Объявляет — UDMXControlConsoleFaderBase* FunctionFader = AddFixturePatchFunctionFader(FixtureFunction, UniverseID, StartingChannel);
203 Объявляет — FDMXFixtureMatrix FixtureMatrix;
204 Если (InFixturePatch->GetMatrixProperties(FixtureMatrix))
206   Объявляет — TArray<FDMXCell> Cells;
207   Вызывает InFixturePatch->GetAllMatrixCells(Cells)
208   Перебор — for (const FDMXCell& Cell : Cells)
210     Объявляет — UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = AddFixturePatchMatrixCell(Cell, UniverseID, StartingChannel);
214 Вызывает SortElementsByStartingAddress()
215 Вызывает OnFixturePatchChangedDelegate.Broadcast(this, InFixturePatch)
```

<a id="sym-863895"></a>

## UDMXControlConsoleFaderGroup::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 218 · function

```
UDMXEntityFixturePatch * UDMXControlConsoleFaderGroup::GetFixturePatch() const
```

Возвращает результат FixturePatchRef.GetFixturePatch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает FixturePatchRef.GetFixturePatch()
```

<a id="sym-863896"></a>

## UDMXControlConsoleFaderGroup::ReloadFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 223 · function

```
void UDMXControlConsoleFaderGroup::ReloadFixturePatch()
```

AST · строки 223–229

```
225 Если (UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch())
227   Вызывает UpdateFaderGroupFromFixturePatch(FixturePatch)
```

<a id="sym-863897"></a>

## UDMXControlConsoleFaderGroup::HasFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 231 · function

```
bool UDMXControlConsoleFaderGroup::HasFixturePatch() const
```

AST · строки 231–234

```
233 Возвращает GetFixturePatch() != nullptr
```

<a id="sym-863898"></a>

## UDMXControlConsoleFaderGroup::HasMatrixProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 236 · function

```
bool UDMXControlConsoleFaderGroup::HasMatrixProperties() const
```

AST · строки 236–246

```
238 Если (!HasFixturePatch())
240   Возвращает false
243 Объявляет — FDMXFixtureMatrix FixtureMatrix;
244 Объявляет — const UDMXEntityFixturePatch* FixturePatch = GetFixturePatch();
245 Возвращает FixturePatch->GetMatrixProperties(FixtureMatrix)
```

<a id="sym-863899"></a>

## UDMXControlConsoleFaderGroup::GetUniverseToFragmentMap

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 248 · function

```
TMap<int32,TMap<int32,uint8>> UDMXControlConsoleFaderGroup::GetUniverseToFragmentMap() const
```

AST · строки 248–287

```
250 Объявляет — TMap<int32, TMap<int32, uint8>> UniverseToFragmentMap;
252 Если (HasFixturePatch())
254   Возвращает UniverseToFragmentMap
257 Объявляет — UDMXSubsystem* DMXSubsystem = UDMXSubsystem::GetDMXSubsystem_Pure();
258 Вызывает check(DMXSubsystem)
260 Объявляет — const TArray<UDMXControlConsoleFaderBase*> AllFaders = GetAllFaders();
261 Перебор — for (UDMXControlConsoleFaderBase* Fader : AllFaders)
263   Если (!Fader || !Fader->IsEnabled())
265     Переходит к следующей итерации — continue;
268   Объявляет — const UDMXControlConsoleRawFader* RawFader = Cast<UDMXControlConsoleRawFader>(Fader);
269   Если (!RawFader)
271     Переходит к следующей итерации — continue;
274   Объявляет — TMap<int32, uint8>& FragmentMapRef = UniverseToFragmentMap.FindOrAdd(RawFader->GetUniverseID());
276   Объявляет — TArray<uint8> ByteArray;
277   Вызывает DMXSubsystem->IntValueToBytes(RawFader->GetValue(), RawFader->GetDataType(), ByteArray, RawFader->GetUseLSBMode())
279   Цикл — for (int32 ByteIndex = 0; ByteIndex < ByteArray.Num(); ByteIndex++)
281     Объявляет — const int32 CurrentAddress = RawFader->GetStartingAddress() + ByteIndex;
282     Записывает в FragmentMapRef.FindOrAdd(CurrentAddress) значение ByteArray[ByteIndex]
286 Возвращает UniverseToFragmentMap
```

<a id="sym-863900"></a>

## UDMXControlConsoleFaderGroup::GetAttributeMap

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 289 · function

```
TMap<FDMXAttributeName,int32> UDMXControlConsoleFaderGroup::GetAttributeMap() const
```

AST · строки 289–317

```
291 Объявляет — TMap<FDMXAttributeName, int32> AttributeMap;
293 Если (!HasFixturePatch())
295   Возвращает AttributeMap
298 Перебор — for (UDMXControlConsoleFaderBase* Fader : GetAllFaders())
300   Если (!Fader || !Fader->IsEnabled())
302     Переходит к следующей итерации — continue;
305   Объявляет — const UDMXControlConsoleFixturePatchFunctionFader* FixturePatchFunctionFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(Fader);
306   Если (!FixturePatchFunctionFader)
308     Переходит к следующей итерации — continue;
311   Объявляет — const FDMXAttributeName& AttributeName = FixturePatchFunctionFader->GetAttributeName();
312   Объявляет — const uint32 Value = FixturePatchFunctionFader->GetValue();
313   Вызывает AttributeMap.Add(AttributeName, Value)
316 Возвращает AttributeMap
```

<a id="sym-863901"></a>

## UDMXControlConsoleFaderGroup::GetMatrixCoordinateToAttributeMap

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 319 · function

```
TMap<FIntPoint,TMap<FDMXAttributeName,float>> UDMXControlConsoleFaderGroup::GetMatrixCoordinateToAttributeMap() const
```

AST · строки 319–366

```
321 Объявляет — TMap<FIntPoint, TMap<FDMXAttributeName, float>> CoordinateToMatrixAttributeMap;
323 Если (!HasFixturePatch() || !HasMatrixProperties())
325   Возвращает CoordinateToMatrixAttributeMap
328 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
330   Объявляет — const UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(Element.GetObject());
331   Если (!MatrixCell)
333     Переходит к следующей итерации — continue;
337   Объявляет — const int32 CellX = MatrixCell->GetCellX();
338   Объявляет — const int32 CellY = MatrixCell->GetCellY();
339   Объявляет — const FIntPoint CellCoordinates(CellX, CellY);
340   Объявляет — TMap<FDMXAttributeName, float>& AttributeValueMapRef = CoordinateToMatrixAttributeMap.FindOrAdd(CellCoordinates);
343   Объявляет — const TArray<UDMXControlConsoleFaderBase*>& MatrixCellFaders = MatrixCell->GetFaders();
344   Перебор — for (UDMXControlConsoleFaderBase* Fader : MatrixCellFaders)
346     Если (!Fader || !Fader->IsEnabled())
348       Переходит к следующей итерации — continue;
351     Объявляет — const UDMXControlConsoleFixturePatchCellAttributeFader* CellAttributeFader = CastChecked<UDMXControlConsoleFixturePatchCellAttributeFader>(Fader);
352     Объявляет — const FDMXAttributeName& AttributeName = CellAttributeFader->GetAttributeName();
354     Объявляет — const EDMXFixtureSignalFormat DataType = CellAttributeFader->GetDataType();
355     Объявляет — const uint8 NumChannels = static_cast<uint8>(DataType) + 1;
356     Объявляет — const float ValueRange = FMath::Pow(2.f, 8.f * NumChannels) - 1;
358     Объявляет — const uint32 Value = CellAttributeFader->GetValue();
359     Объявляет — const float RelativeValue = Value / ValueRange;
361     Записывает в AttributeValueMapRef.FindOrAdd(AttributeName) значение RelativeValue
365 Возвращает CoordinateToMatrixAttributeMap
```

<a id="sym-863902"></a>

## UDMXControlConsoleFaderGroup::Duplicate

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 368 · function

```
UDMXControlConsoleFaderGroup * UDMXControlConsoleFaderGroup::Duplicate() const
```

AST · строки 368–380

```
370 Если (HasFixturePatch())
372   Возвращает nullptr
375 Объявляет — UDMXControlConsoleFaderGroupRow& FaderGroupRow = GetOwnerFaderGroupRowChecked();
376 Объявляет — const int32 Index = GetIndex();
378 Вызывает FaderGroupRow.Modify()
379 Возвращает FaderGroupRow.DuplicateFaderGroup(Index)
```

<a id="sym-863903"></a>

## UDMXControlConsoleFaderGroup::Clear

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 382 · function

```
void UDMXControlConsoleFaderGroup::Clear()
```

AST · строки 382–390

```
384 Записывает в FaderGroupName значение GetName()
386 Записывает в FixturePatchRef значение nullptr
387 Вызывает ClearElements()
389 Вызывает OnFixturePatchChangedDelegate.Broadcast(this, nullptr)
```

<a id="sym-863904"></a>

## UDMXControlConsoleFaderGroup::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 392 · function

```
void UDMXControlConsoleFaderGroup::Destroy()
```

AST · строки 392–405

```
394 Объявляет — UDMXControlConsoleFaderGroupRow& FaderGroupRow = GetOwnerFaderGroupRowChecked();
396 Ветка препроцессора — #if WITH_EDITOR
397   Вызывает FaderGroupRow.PreEditChange(UDMXControlConsoleFaderGroupRow::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderGroupRow::GetFaderGroupsPropertyName()))
400 Вызывает FaderGroupRow.DeleteFaderGroup(this)
402 Ветка препроцессора — #if WITH_EDITOR
403   Вызывает FaderGroupRow.PostEditChange()
```

<a id="sym-863905"></a>

## UDMXControlConsoleFaderGroup::SetEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 407 · function

```
void UDMXControlConsoleFaderGroup::SetEnabled(bool bEnable)
```

Выполняет присваивание bIsEnabled из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 407–410

```
409 Записывает в bIsEnabled значение bEnable
```

<a id="sym-863906"></a>

## UDMXControlConsoleFaderGroup::ShowAllElementsInEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 413 · function

```
void UDMXControlConsoleFaderGroup::ShowAllElementsInEditor()
```

AST · строки 413–429

```
415 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
417   Если (!Element.GetInterface())
419     Переходит к следующей итерации — continue;
422   Вызывает Element.GetInterface()->SetIsMatchingFilter(true)
424   Если (UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(Element.GetObject()))
426     Вызывает MatrixCell->ShowAllFadersInEditor()
```

<a id="sym-863907"></a>

## UDMXControlConsoleFaderGroup::HasValidData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 433 · function

```
bool UDMXControlConsoleFaderGroup::HasValidData() const
```

AST · строки 433–445

```
435 Объявляет — const bool bHasRawFaders = Elements.ContainsByPredicate( [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { const UObject* ElementObject = Element.GetObject(); return ElementObject && ElementObject->GetClass() == UDMXControlConsoleRawFader::StaticClass(); });
442 Объявляет — const bool bHasFixturePatchFaders = GetFixturePatch() != nullptr && !Elements.IsEmpty();
444 Возвращает bHasRawFaders || bHasFixturePatchFaders
```

<a id="sym-863908"></a>

## UDMXControlConsoleFaderGroup::HasValidData::__anon1f44b42a0302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 437 · function

```
UDMXControlConsoleFaderGroup::HasValidData::__anon1f44b42a0302(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 437–440

```
436 Захват лямбды — []
438 Объявляет — const UObject* ElementObject = Element.GetObject();
439 Возвращает ElementObject && ElementObject->GetClass() == UDMXControlConsoleRawFader::StaticClass()
```

<a id="sym-863909"></a>

## UDMXControlConsoleFaderGroup::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 448 · function

```
void UDMXControlConsoleFaderGroup::PostInitProperties()
```

AST · строки 448–453

```
450 Вызывает Super::PostInitProperties()
452 Записывает в FaderGroupName значение GetName()
```

<a id="sym-863910"></a>

## UDMXControlConsoleFaderGroup::Serialize

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 455 · function

```
void UDMXControlConsoleFaderGroup::Serialize(FArchive & Ar)
```

AST · строки 455–475

```
457 Вызывает Super::Serialize(Ar)
459 Вызывает Ar.UsingCustomVersion(FDMXControlConsoleMainStreamObjectVersion::GUID)
461 Ветка препроцессора — #if WITH_EDITOR
462   Если (Ar.IsLoading())
466     Если (Ar.CustomVer(FDMXControlConsoleMainStreamObjectVersion::GUID) < FDMXControlConsoleMainStreamObjectVersion::DMXControlConsoleFaderGroupUsesFixturePatchRef)
468       Если (UDMXEntityFixturePatch* FixturePatch = SoftFixturePatchPtr_DEPRECATED.LoadSynchronous())
470         Записывает в FixturePatchRef значение FixturePatch
```

<a id="sym-863911"></a>

## UDMXControlConsoleFaderGroup::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 477 · function

```
void UDMXControlConsoleFaderGroup::PostLoad()
```

AST · строки 477–516

```
479 Вызывает Super::PostLoad()
481 Ветка препроцессора — #if WITH_EDITOR
483   Если (GIsEditor)
485     Записывает в CachedWeakFaderGroupController значение Cast<UDMXControlConsoleControllerBase>(SoftControllerPtr.ToSoftObjectPath().TryLoad())
486     Если (!CachedWeakFaderGroupController.IsValid())
488       Вызывает Destroy()
489       Завершает вызов без значения
494 Если (UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch())
496   Вызывает SubscribeToFixturePatchDelegates()
497   Вызывает UpdateFaderGroupFromFixturePatch(FixturePatch)
499 Иначе
501   Вызывает Modify()
502   Вызывает Clear()
505 Ветка препроцессора — #if WITH_EDITOR
507   Цикл — for (auto ElementIt = Elements.CreateIterator(); ElementIt; ++ElementIt)
509     Объявляет — const TScriptInterface<IDMXControlConsoleFaderGroupElement> Element = *ElementIt;
510     Если (!Element)
512       Вызывает ElementIt.RemoveCurrent()
```

<a id="sym-863912"></a>

## UDMXControlConsoleFaderGroup::OnFixturePatchRemovedFromLibrary

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 518 · function

```
void UDMXControlConsoleFaderGroup::OnFixturePatchRemovedFromLibrary(UDMXLibrary * Library,TArray<UDMXEntity * > Entities)
```

AST · строки 518–538

```
520 Объявляет — const UDMXEntityFixturePatch* FixturePatch = GetFixturePatch();
521 Если (!FixturePatch)
523   Завершает вызов без значения
526 Если (Library != FixturePatch->GetParentLibrary())
528   Завершает вызов без значения
531 Если (!Entities.Contains(FixturePatch))
533   Завершает вызов без значения
536 Вызывает Modify()
537 Вызывает Clear()
```

<a id="sym-863913"></a>

## UDMXControlConsoleFaderGroup::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 540 · function

```
void UDMXControlConsoleFaderGroup::OnFixturePatchChanged(const UDMXEntityFixturePatch * InFixturePatch)
```

AST · строки 540–550

```
542 Объявляет — UDMXEntityFixturePatch* MyFixturePatch = GetFixturePatch();
543 Если (!MyFixturePatch || MyFixturePatch != InFixturePatch)
546   Завершает вызов без значения
549 Вызывает UpdateFaderGroupFromFixturePatch(MyFixturePatch)
```

<a id="sym-863914"></a>

## UDMXControlConsoleFaderGroup::UpdateFaderGroupFromFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 552 · function

```
void UDMXControlConsoleFaderGroup::UpdateFaderGroupFromFixturePatch(UDMXEntityFixturePatch * InFixturePatch)
```

AST · строки 552–564

```
554 Если (!InFixturePatch)
556   Завершает вызов без значения
559 Вызывает UpdateFixturePatchFunctionFaders(InFixturePatch)
560 Вызывает UpdateFixturePatchMatrixCells(InFixturePatch)
561 Вызывает SortElementsByStartingAddress()
563 Вызывает OnFixturePatchChangedDelegate.Broadcast(this, InFixturePatch)
```

<a id="sym-863915"></a>

## UDMXControlConsoleFaderGroup::UpdateFixturePatchFunctionFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 566 · function

```
void UDMXControlConsoleFaderGroup::UpdateFixturePatchFunctionFaders(UDMXEntityFixturePatch * InFixturePatch)
```

AST · строки 566–651

```
568 Если (!InFixturePatch || !InFixturePatch->GetActiveMode())
570   Завершает вызов без значения
573 Объявляет — const int32 UniverseID = InFixturePatch->GetUniverseID();
574 Объявляет — const int32 StartingChannel = InFixturePatch->GetStartingChannel();
576 Объявляет — const TMap<FDMXAttributeName, FDMXFixtureFunction> FunctionsMap = InFixturePatch->GetAttributeFunctionsMap();
578 Объявляет — const auto IsAttributeNoLongerInUseLambda = [FunctionsMap](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { const UObject* ElementObject = Element.GetObject(); if (!ElementObject) { return true; } const UDMXControlConsoleFixturePatchFunctionFader* FixturePatchFunctionFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(ElementObject); if (FixturePatchFunctionFader) { const FDMXAttributeName& AttributeName = FixturePatchFunctionFader->GetAttributeName(); if (!FunctionsMap.Contains(AttributeName)) { return true; } } return false; };
599 Вызывает Elements.RemoveAll(IsAttributeNoLongerInUseLambda)
602 Перебор — for (const TTuple<FDMXAttributeName, FDMXFixtureFunction>& FunctionTuple : FunctionsMap)
604   Объявляет — const FDMXAttributeName& AttributeName = FunctionTuple.Key;
605   Объявляет — const FDMXFixtureFunction FixtureFunction = FunctionTuple.Value;
607   Объявляет — const auto IsAttributeAlreadyInUseLambda = [AttributeName](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { const UObject* ElementObject = Element.GetObject(); if (!ElementObject) { return false; } const UDMXControlConsoleFixturePatchFunctionFader* FixturePatchFunctionFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(ElementObject); if (!FixturePatchFunctionFader) { return false; } if (FixturePatchFunctionFader->GetAttributeName() != AttributeName) { return false; } return true; };
629   Объявляет — TScriptInterface<IDMXControlConsoleFaderGroupElement>* MyElement = Algo::FindByPredicate(Elements, IsAttributeAlreadyInUseLambda);
630   Если (MyElement)
632     Объявляет — UObject* MyElementObject = MyElement->GetObject();
633     Если (MyElementObject)
635       Объявляет — UDMXControlConsoleFixturePatchFunctionFader* MyFixturePatchFunctionFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(MyElementObject);
636       Если (MyFixturePatchFunctionFader)
640         Объявляет — const uint32 Value = MyFixturePatchFunctionFader->GetValue();
641         Вызывает MyFixturePatchFunctionFader->SetPropertiesFromFixtureFunction(FixtureFunction, UniverseID, StartingChannel)
642         Вызывает MyFixturePatchFunctionFader->SetValue(Value)
646   Иначе
648     Объявляет — UDMXControlConsoleFaderBase* FunctionFader = AddFixturePatchFunctionFader(FixtureFunction, UniverseID, StartingChannel);
```

<a id="sym-863916"></a>

## UDMXControlConsoleFaderGroup::UpdateFixturePatchFunctionFaders::__anon1f44b42a0402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 579 · function

```
UDMXControlConsoleFaderGroup::UpdateFixturePatchFunctionFaders::__anon1f44b42a0402(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 579–597

```
578 Захват лямбды — [FunctionsMap]
580 Объявляет — const UObject* ElementObject = Element.GetObject();
581 Если (!ElementObject)
583   Возвращает true
586 Объявляет — const UDMXControlConsoleFixturePatchFunctionFader* FixturePatchFunctionFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(ElementObject);
587 Если (FixturePatchFunctionFader)
589   Объявляет — const FDMXAttributeName& AttributeName = FixturePatchFunctionFader->GetAttributeName();
590   Если (!FunctionsMap.Contains(AttributeName))
592     Возвращает true
596 Возвращает false
```

<a id="sym-863917"></a>

## UDMXControlConsoleFaderGroup::UpdateFixturePatchFunctionFaders::__anon1f44b42a0502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 608 · function

```
UDMXControlConsoleFaderGroup::UpdateFixturePatchFunctionFaders::__anon1f44b42a0502(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 608–627

```
607 Захват лямбды — [AttributeName]
609 Объявляет — const UObject* ElementObject = Element.GetObject();
610 Если (!ElementObject)
612   Возвращает false
615 Объявляет — const UDMXControlConsoleFixturePatchFunctionFader* FixturePatchFunctionFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(ElementObject);
616 Если (!FixturePatchFunctionFader)
618   Возвращает false
621 Если (FixturePatchFunctionFader->GetAttributeName() != AttributeName)
623   Возвращает false
626 Возвращает true
```

<a id="sym-863918"></a>

## UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 653 · function

```
void UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells(UDMXEntityFixturePatch * InFixturePatch)
```

AST · строки 653–753

```
655 Если (!InFixturePatch || !InFixturePatch->GetActiveMode())
657   Завершает вызов без значения
660 Объявляет — const int32 UniverseID = InFixturePatch->GetUniverseID();
661 Объявляет — const int32 StartingChannel = InFixturePatch->GetStartingChannel();
664 Объявляет — FDMXFixtureMatrix FixtureMatrix;
665 Если (InFixturePatch->GetMatrixProperties(FixtureMatrix))
667   Объявляет — TArray<FDMXCell> Cells;
668   Вызывает InFixturePatch->GetAllMatrixCells(Cells)
671   Объявляет — const auto IsCellNoLongerInUseLambda = [Cells](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { UObject* ElementObject = Element.GetObject(); if (!ElementObject) { return true; } UDMXControlConsoleFixturePatchMatrixCell* FixturePatchMatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(ElementObject); if (FixturePatchMatrixCell) { const int32 CellID = FixturePatchMatrixCell->GetCellID(); if (!Cells.ContainsByPredicate([CellID](const FDMXCell& Cell) { return CellID == Cell.CellID; })) { return true; } } return false; };
696   Вызывает Elements.RemoveAll(IsCellNoLongerInUseLambda)
699   Перебор — for (const FDMXCell& Cell : Cells)
701     Объявляет — const auto IsCellAlreadyInUseLambda = [Cell](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { const UObject* ElementObject = Element.GetObject(); if (!ElementObject) { return false; } const UDMXControlConsoleFixturePatchMatrixCell* FixturePatchMatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(ElementObject); if (!FixturePatchMatrixCell) { return false; } if (FixturePatchMatrixCell->GetCellID() != Cell.CellID) { return false; } return true; };
723     Объявляет — const TScriptInterface<IDMXControlConsoleFaderGroupElement>* MyElement = Algo::FindByPredicate(Elements, IsCellAlreadyInUseLambda);
724     Если (MyElement)
726       Переходит к следующей итерации — continue;
729     Объявляет — UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = AddFixturePatchMatrixCell(Cell, UniverseID, StartingChannel);
732 Иначе
734   Объявляет — const auto IsMatrixCellLambda = [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { UObject* ElementObject = Element.GetObject(); if (!ElementObject) { return false; } UDMXControlConsoleFixturePatchMatrixCell* FixturePatchMatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(ElementObject); if (!FixturePatchMatrixCell) { return false; } return true; };
751   Вызывает Elements.RemoveAll(IsMatrixCellLambda)
```

<a id="sym-863919"></a>

## UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells::__anon1f44b42a0602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 672 · function

```
UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells::__anon1f44b42a0602(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 672–694

```
671 Захват лямбды — [Cells]
673 Объявляет — UObject* ElementObject = Element.GetObject();
674 Если (!ElementObject)
676   Возвращает true
679 Объявляет — UDMXControlConsoleFixturePatchMatrixCell* FixturePatchMatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(ElementObject);
680 Если (FixturePatchMatrixCell)
682   Объявляет — const int32 CellID = FixturePatchMatrixCell->GetCellID();
684   Если (!Cells.ContainsByPredicate([CellID](const FDMXCell& Cell) { return CellID == Cell.CellID; }))
689     Возвращает true
693 Возвращает false
```

<a id="sym-863920"></a>

## UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells::__anon1f44b42a0602::__anon1f44b42a0702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 685 · function

```
UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells::__anon1f44b42a0602::__anon1f44b42a0702(const FDMXCell& Cell)
```

Лямбда AST · строки 685–687

```
684 Захват лямбды — [CellID]
686 Возвращает CellID == Cell.CellID
```

<a id="sym-863921"></a>

## UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells::__anon1f44b42a0802

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 702 · function

```
UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells::__anon1f44b42a0802(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 702–721

```
701 Захват лямбды — [Cell]
703 Объявляет — const UObject* ElementObject = Element.GetObject();
704 Если (!ElementObject)
706   Возвращает false
709 Объявляет — const UDMXControlConsoleFixturePatchMatrixCell* FixturePatchMatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(ElementObject);
710 Если (!FixturePatchMatrixCell)
712   Возвращает false
715 Если (FixturePatchMatrixCell->GetCellID() != Cell.CellID)
717   Возвращает false
720 Возвращает true
```

<a id="sym-863922"></a>

## UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells::__anon1f44b42a0902

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 735 · function

```
UDMXControlConsoleFaderGroup::UpdateFixturePatchMatrixCells::__anon1f44b42a0902(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 735–749

```
734 Захват лямбды — []
736 Объявляет — UObject* ElementObject = Element.GetObject();
737 Если (!ElementObject)
739   Возвращает false
742 Объявляет — UDMXControlConsoleFixturePatchMatrixCell* FixturePatchMatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(ElementObject);
743 Если (!FixturePatchMatrixCell)
745   Возвращает false
748 Возвращает true
```

<a id="sym-863923"></a>

## UDMXControlConsoleFaderGroup::SubscribeToFixturePatchDelegates

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 755 · function

```
void UDMXControlConsoleFaderGroup::SubscribeToFixturePatchDelegates()
```

AST · строки 755–766

```
757 Если (!UDMXLibrary::GetOnEntitiesRemoved().IsBoundToObject(this))
759   Вызывает UDMXLibrary::GetOnEntitiesRemoved().AddUObject(this, &UDMXControlConsoleFaderGroup::OnFixturePatchRemovedFromLibrary)
762 Если (!UDMXEntityFixturePatch::GetOnFixturePatchChanged().IsBoundToObject(this))
764   Вызывает UDMXEntityFixturePatch::GetOnFixturePatchChanged().AddUObject(this, &UDMXControlConsoleFaderGroup::OnFixturePatchChanged)
```

<a id="sym-863924"></a>

## UDMXControlConsoleFaderGroup::GetNextAvailableUniverseAndAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroup.cpp, строка 768 · function

```
void UDMXControlConsoleFaderGroup::GetNextAvailableUniverseAndAddress(int32 & OutUniverse,int32 & OutAddress) const
```

AST · строки 768–789

```
770 Если (Elements.IsEmpty())
772   Записывает в OutUniverse значение 1
773   Записывает в OutAddress значение 1
775 Иначе
777   Объявляет — const UDMXControlConsoleRawFader* LastFader = Cast<UDMXControlConsoleRawFader>(Elements.Last().GetObject());
778   Если (LastFader)
780     Записывает в OutAddress значение LastFader->GetEndingAddress() + 1
781     Записывает в OutUniverse значение LastFader->GetUniverseID()
782     Если (OutAddress > DMX_MAX_ADDRESS)
784       Записывает в OutAddress значение 1
785       Операция — OutUniverse++
```

<a id="sym-863925"></a>

## UDMXControlConsoleFaderGroupRow::AddFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroupRow.cpp, строка 9 · function

```
UDMXControlConsoleFaderGroup * UDMXControlConsoleFaderGroupRow::AddFaderGroup(const int32 Index)
```

AST · строки 9–23

```
11 Если (!ensureMsgf(Index >= 0, TEXT("Invalid index. Cannot add new fader group to '%s' correctly."), *GetName()))
13   Возвращает nullptr
16 Объявляет — UDMXControlConsoleFaderGroup* FaderGroup = NewObject<UDMXControlConsoleFaderGroup>(this, NAME_None, RF_Transactional);
17 Вызывает FaderGroups.Insert(FaderGroup, Index)
19 Объявляет — const UDMXControlConsoleData& ControlConsoleData = GetOwnerControlConsoleDataChecked();
20 Вызывает ControlConsoleData.OnFaderGroupAdded.Broadcast(FaderGroup)
22 Возвращает FaderGroup
```

<a id="sym-863926"></a>

## UDMXControlConsoleFaderGroupRow::AddFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroupRow.cpp, строка 25 · function

```
UDMXControlConsoleFaderGroup * UDMXControlConsoleFaderGroupRow::AddFaderGroup(UDMXControlConsoleFaderGroup * FaderGroup,const int32 Index)
```

AST · строки 25–73

```
27 Если (!ensureMsgf(Index >= 0, TEXT("Invalid index. Cannot add fader group to '%s' correctly."), *GetName()))
29   Возвращает nullptr
32 Если (!FaderGroup)
34   Возвращает nullptr
37 Объявляет — UDMXControlConsoleFaderGroupRow& OwnerRow = FaderGroup->GetOwnerFaderGroupRowChecked();
38 Если (this == &OwnerRow)
40   Вызывает FaderGroups.Remove(FaderGroup)
42 Иначе
44   Ветка препроцессора — #if WITH_EDITOR
45     Вызывает OwnerRow.PreEditChange(UDMXControlConsoleFaderGroupRow::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderGroupRow::GetFaderGroupsPropertyName()))
48   Вызывает OwnerRow.FaderGroups.Remove(FaderGroup)
49   Если (OwnerRow.FaderGroups.IsEmpty())
51     Вызывает OwnerRow.Destroy()
54   Ветка препроцессора — #if WITH_EDITOR
55     Вызывает OwnerRow.PostEditChange()
59 Ветка препроцессора — #if WITH_EDITOR
60   Вызывает FaderGroup->PreEditChange(nullptr)
62 Вызывает FaderGroup->Rename(nullptr, this)
63 Вызывает FaderGroup->SetFlags(RF_Transactional)
64 Вызывает FaderGroups.Insert(FaderGroup, Index)
65 Ветка препроцессора — #if WITH_EDITOR
66   Вызывает FaderGroup->PostEditChange()
69 Объявляет — const UDMXControlConsoleData& ControlConsoleData = GetOwnerControlConsoleDataChecked();
70 Вызывает ControlConsoleData.OnFaderGroupAdded.Broadcast(FaderGroup)
72 Возвращает FaderGroup
```

<a id="sym-863927"></a>

## UDMXControlConsoleFaderGroupRow::DuplicateFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroupRow.cpp, строка 75 · function

```
UDMXControlConsoleFaderGroup * UDMXControlConsoleFaderGroupRow::DuplicateFaderGroup(const int32 Index)
```

AST · строки 75–95

```
77 Если (!ensureMsgf(FaderGroups.IsValidIndex(Index), TEXT("Invalid index. Cannot duplicate fader group correctly.")))
79   Возвращает nullptr
82 Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = FaderGroups[Index];
83 Если (!FaderGroup)
85   Возвращает nullptr
88 Объявляет — UDMXControlConsoleFaderGroup* DuplicatedFaderGroup = DuplicateObject<UDMXControlConsoleFaderGroup>(FaderGroup, this);
89 Вызывает FaderGroups.Insert(DuplicatedFaderGroup, Index + 1)
91 Объявляет — const UDMXControlConsoleData& ControlConsoleData = GetOwnerControlConsoleDataChecked();
92 Вызывает ControlConsoleData.OnFaderGroupAdded.Broadcast(DuplicatedFaderGroup)
94 Возвращает DuplicatedFaderGroup
```

<a id="sym-863928"></a>

## UDMXControlConsoleFaderGroupRow::DeleteFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroupRow.cpp, строка 97 · function

```
void UDMXControlConsoleFaderGroupRow::DeleteFaderGroup(UDMXControlConsoleFaderGroup * FaderGroup)
```

AST · строки 97–119

```
99 Если (!ensureMsgf(FaderGroup, TEXT("Invalid fader group, cannot delete from '%s'."), *GetName()))
101   Завершает вызов без значения
104 Если (!ensureMsgf(FaderGroups.Contains(FaderGroup), TEXT("'%s' fader group row is not owner of '%s'. Cannot delete fader group correctly."), *GetName(), *FaderGroup->GetName()))
106   Завершает вызов без значения
109 Вызывает FaderGroups.Remove(FaderGroup)
111 Объявляет — const UDMXControlConsoleData& ControlConsoleData = GetOwnerControlConsoleDataChecked();
112 Вызывает ControlConsoleData.OnFaderGroupRemoved.Broadcast(FaderGroup)
115 Если (FaderGroups.IsEmpty())
117   Вызывает Destroy()
```

<a id="sym-863929"></a>

## UDMXControlConsoleFaderGroupRow::ClearFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroupRow.cpp, строка 121 · function

```
void UDMXControlConsoleFaderGroupRow::ClearFaderGroups()
```

Передаёт управление FaderGroups.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает FaderGroups.Reset()
```

<a id="sym-863930"></a>

## UDMXControlConsoleFaderGroupRow::GetRowIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroupRow.cpp, строка 126 · function

```
int32 UDMXControlConsoleFaderGroupRow::GetRowIndex() const
```

AST · строки 126–132

```
128 Объявляет — const UDMXControlConsoleData& ControlConsoleData = GetOwnerControlConsoleDataChecked();
130 Объявляет — const TArray<UDMXControlConsoleFaderGroupRow*> FaderGroupRows = ControlConsoleData.GetFaderGroupRows();
131 Возвращает FaderGroupRows.IndexOfByKey(this)
```

<a id="sym-863931"></a>

## UDMXControlConsoleFaderGroupRow::GetOwnerControlConsoleDataChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroupRow.cpp, строка 134 · function

```
UDMXControlConsoleData & UDMXControlConsoleFaderGroupRow::GetOwnerControlConsoleDataChecked() const
```

Границы Ctags · строки 134–140

```
136 Объявляет — UDMXControlConsoleData* Outer = Cast<UDMXControlConsoleData>(GetOuter());
137 Вызывает checkf(Outer, TEXT("Invalid outer for '%s', cannot get fader group row owner correctly."), *GetName())
139 Возвращает *Outer
```

<a id="sym-863932"></a>

## UDMXControlConsoleFaderGroupRow::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroupRow.cpp, строка 142 · function

```
void UDMXControlConsoleFaderGroupRow::Destroy()
```

AST · строки 142–155

```
144 Объявляет — UDMXControlConsoleData& ControlConsoleData = GetOwnerControlConsoleDataChecked();
146 Ветка препроцессора — #if WITH_EDITOR
147   Вызывает ControlConsoleData.PreEditChange(UDMXControlConsoleData::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderGroup::GetFaderGroupNamePropertyName()))
150 Вызывает ControlConsoleData.DeleteFaderGroupRow(this)
152 Ветка препроцессора — #if WITH_EDITOR
153   Вызывает ControlConsoleData.PostEditChange()
```

<a id="sym-863933"></a>

## UDMXControlConsoleFaderGroupRow::HasValidData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroupRow.cpp, строка 158 · function

```
bool UDMXControlConsoleFaderGroupRow::HasValidData() const
```

AST · строки 158–161

```
160 Возвращает !FaderGroups.IsEmpty()
```

<a id="sym-863934"></a>

## UDMXControlConsoleFaderGroupRow::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFaderGroupRow.cpp, строка 164 · function

```
void UDMXControlConsoleFaderGroupRow::PostLoad()
```

AST · строки 164–179

```
166 Вызывает Super::PostLoad()
168 Ветка препроцессора — #if WITH_EDITOR
170   Цикл — for (auto FaderGroupIt = FaderGroups.CreateIterator(); FaderGroupIt; ++FaderGroupIt)
172     Объявляет — const TObjectPtr<UDMXControlConsoleFaderGroup> FaderGroup = *FaderGroupIt;
173     Если (!FaderGroup || !FaderGroup->HasValidData())
175       Вызывает FaderGroupIt.RemoveCurrent()
```

<a id="sym-863935"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::GetOwnerFaderGroupChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchCellAttributeFader.cpp, строка 9 · function

```
UDMXControlConsoleFaderGroup & UDMXControlConsoleFixturePatchCellAttributeFader::GetOwnerFaderGroupChecked() const
```

Границы Ctags · строки 9–13

```
11 Объявляет — const UDMXControlConsoleFixturePatchMatrixCell& MatrixCellFader = GetOwnerMatrixCellChecked();
12 Возвращает MatrixCellFader.GetOwnerFaderGroupChecked()
```

<a id="sym-863936"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchCellAttributeFader.cpp, строка 15 · function

```
int32 UDMXControlConsoleFixturePatchCellAttributeFader::GetIndex() const
```

AST · строки 15–20

```
17 Объявляет — const UDMXControlConsoleFixturePatchMatrixCell& OwnerMatrixCell = GetOwnerMatrixCellChecked();
18 Объявляет — const TArray<UDMXControlConsoleFaderBase*> CellAttributeFaders = OwnerMatrixCell.GetFaders();
19 Возвращает CellAttributeFaders.IndexOfByKey(this)
```

<a id="sym-863937"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::SetIsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchCellAttributeFader.cpp, строка 23 · function

```
void UDMXControlConsoleFixturePatchCellAttributeFader::SetIsMatchingFilter(bool bMatches)
```

AST · строки 23–40

```
25 Записывает в bIsMatchingFilter значение bMatches
27 Объявляет — UDMXControlConsoleFixturePatchMatrixCell& MatrixCell = GetOwnerMatrixCellChecked();
29 Если (MatrixCell.IsMatchingFilter() && !bIsMatchingFilter)
31   Если (!MatrixCell.HasVisibleInEditorCellAttributeFaders())
33     Вызывает MatrixCell.SetIsMatchingFilter(false)
36 Иначе
36   Если (!MatrixCell.IsMatchingFilter() && bIsMatchingFilter)
38     Вызывает MatrixCell.SetIsMatchingFilter(true)
```

<a id="sym-863938"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchCellAttributeFader.cpp, строка 43 · function

```
void UDMXControlConsoleFixturePatchCellAttributeFader::Destroy()
```

AST · строки 43–56

```
45 Объявляет — UDMXControlConsoleFixturePatchMatrixCell& OwnerMatrixCell = GetOwnerMatrixCellChecked();
47 Ветка препроцессора — #if WITH_EDITOR
48   Вызывает OwnerMatrixCell.PreEditChange(UDMXControlConsoleFixturePatchMatrixCell::StaticClass()->FindPropertyByName(UDMXControlConsoleFixturePatchMatrixCell::GetCellAttributeFadersPropertyName()))
51 Вызывает OwnerMatrixCell.DeleteCellAttributeFader(this)
53 Ветка препроцессора — #if WITH_EDITOR
54   Вызывает OwnerMatrixCell.PostEditChange()
```

<a id="sym-863939"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::SetPropertiesFromFixtureCellAttribute

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchCellAttributeFader.cpp, строка 58 · function

```
void UDMXControlConsoleFixturePatchCellAttributeFader::SetPropertiesFromFixtureCellAttribute(const FDMXFixtureCellAttribute & FixtureCellAttribute,const int32 InUniverseID,const int32 StartingChannel)
```

AST · строки 58–73

```
61 Записывает в FaderName значение FixtureCellAttribute.Attribute.Name.ToString()
62 Записывает в Attribute значение FixtureCellAttribute.Attribute
64 Записывает в UniverseID значение InUniverseID
65 Записывает в StartingAddress значение StartingChannel
66 Записывает в DefaultValue значение FixtureCellAttribute.DefaultValue
67 Записывает в Value значение DefaultValue
68 Записывает в MinValue значение 0
70 Вызывает SetDataType(FixtureCellAttribute.DataType)
72 Записывает в bUseLSBMode значение FixtureCellAttribute.bUseLSBMode
```

<a id="sym-863940"></a>

## UDMXControlConsoleFixturePatchCellAttributeFader::GetOwnerMatrixCellChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchCellAttributeFader.cpp, строка 75 · function

```
UDMXControlConsoleFixturePatchMatrixCell & UDMXControlConsoleFixturePatchCellAttributeFader::GetOwnerMatrixCellChecked() const
```

Границы Ctags · строки 75–81

```
77 Объявляет — UDMXControlConsoleFixturePatchMatrixCell* Outer = Cast<UDMXControlConsoleFixturePatchMatrixCell>(GetOuter());
78 Вызывает checkf(Outer, TEXT("Invalid outer for '%s', cannot get fader owner correctly."), *GetName())
80 Возвращает *Outer
```

<a id="sym-863941"></a>

## UDMXControlConsoleFixturePatchFunctionFader::SetPropertiesFromFixtureFunction

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchFunctionFader.cpp, строка 8 · function

```
void UDMXControlConsoleFixturePatchFunctionFader::SetPropertiesFromFixtureFunction(const FDMXFixtureFunction & FixtureFunction,const int32 InUniverseID,const int32 StartingChannel)
```

AST · строки 8–30

```
11 Записывает в FaderName значение FixtureFunction.Attribute.Name.ToString()
12 Записывает в Attribute значение FixtureFunction.Attribute
14 Вызывает SetUniverseID(InUniverseID)
16 Записывает в StartingAddress значение StartingChannel + (FixtureFunction.Channel - 1)
17 Записывает в DefaultValue значение FixtureFunction.DefaultValue
18 Записывает в Value значение DefaultValue
19 Записывает в MinValue значение 0
21 Ветка препроцессора — #if WITH_EDITOR
22   Записывает в PhysicalUnit значение FixtureFunction.GetPhysicalUnit()
23   Записывает в PhysicalFrom значение FixtureFunction.GetPhysicalFrom()
24   Записывает в PhysicalTo значение FixtureFunction.GetPhysicalTo()
27 Вызывает SetDataType(FixtureFunction.DataType)
29 Записывает в bUseLSBMode значение FixtureFunction.bUseLSBMode
```

<a id="sym-863942"></a>

## UDMXControlConsoleFixturePatchFunctionFader::GetPhysicalValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchFunctionFader.cpp, строка 32 · function

```
double UDMXControlConsoleFixturePatchFunctionFader::GetPhysicalValue() const
```

AST · строки 32–40

```
34 Объявляет — const uint32 ValueRange = MaxValue - MinValue;
35 Объявляет — const double NormalizedValue = static_cast<double>(Value - MinValue) / ValueRange;
37 Объявляет — const double PhysicalValueRange = PhysicalTo - PhysicalFrom;
38 Объявляет — const double PhysicalValue = PhysicalFrom + NormalizedValue * PhysicalValueRange;
39 Возвращает PhysicalValue
```

<a id="sym-863943"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetOwnerFaderGroupChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 18 · function

```
UDMXControlConsoleFaderGroup & UDMXControlConsoleFixturePatchMatrixCell::GetOwnerFaderGroupChecked() const
```

Границы Ctags · строки 18–24

```
20 Объявляет — UDMXControlConsoleFaderGroup* Outer = Cast<UDMXControlConsoleFaderGroup>(GetOuter());
21 Вызывает checkf(Outer, TEXT("Invalid outer for '%s', cannot get fader owner correctly."), *GetName())
23 Возвращает *Outer
```

<a id="sym-863944"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 26 · function

```
UDMXControlConsoleControllerBase * UDMXControlConsoleFixturePatchMatrixCell::GetElementController() const
```

Возвращает результат CachedWeakElementController.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает CachedWeakElementController.Get()
```

<a id="sym-863945"></a>

## UDMXControlConsoleFixturePatchMatrixCell::SetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 31 · function

```
void UDMXControlConsoleFixturePatchMatrixCell::SetElementController(UDMXControlConsoleControllerBase * NewController)
```

AST · строки 31–35

```
33 Записывает в SoftControllerPtr значение NewController
34 Записывает в CachedWeakElementController значение NewController
```

<a id="sym-863946"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 37 · function

```
int32 UDMXControlConsoleFixturePatchMatrixCell::GetIndex() const
```

AST · строки 37–43

```
39 Объявляет — const UDMXControlConsoleFaderGroup& OwnerFaderGroup = GetOwnerFaderGroupChecked();
40 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& Elements = OwnerFaderGroup.GetElements();
41 Объявляет — const int32 Index = Elements.IndexOfByKey(this);
42 Возвращает Index
```

<a id="sym-863947"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetUniverseID

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 45 · function

```
int32 UDMXControlConsoleFixturePatchMatrixCell::GetUniverseID() const
```

AST · строки 45–53

```
47 Если (!CellAttributeFaders.IsEmpty())
49   Возвращает CellAttributeFaders[0]->GetUniverseID()
52 Возвращает 1
```

<a id="sym-863948"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 55 · function

```
int32 UDMXControlConsoleFixturePatchMatrixCell::GetStartingAddress() const
```

AST · строки 55–63

```
57 Если (!CellAttributeFaders.IsEmpty())
59   Возвращает CellAttributeFaders[0]->GetStartingAddress()
62 Возвращает 1
```

<a id="sym-863949"></a>

## UDMXControlConsoleFixturePatchMatrixCell::GetEndingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 65 · function

```
int32 UDMXControlConsoleFixturePatchMatrixCell::GetEndingAddress() const
```

AST · строки 65–73

```
67 Если (!CellAttributeFaders.IsEmpty())
69   Возвращает CellAttributeFaders.Last()->GetStartingAddress()
72 Возвращает 1
```

<a id="sym-863950"></a>

## UDMXControlConsoleFixturePatchMatrixCell::SetIsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 76 · function

```
void UDMXControlConsoleFixturePatchMatrixCell::SetIsMatchingFilter(bool bMatches)
```

AST · строки 76–79

```
78 Записывает в bIsMatchingFilter значение HasVisibleInEditorCellAttributeFaders()
```

<a id="sym-863951"></a>

## UDMXControlConsoleFixturePatchMatrixCell::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 82 · function

```
void UDMXControlConsoleFixturePatchMatrixCell::Destroy()
```

AST · строки 82–95

```
84 Объявляет — UDMXControlConsoleFaderGroup& OwnerFaderGroup = GetOwnerFaderGroupChecked();
86 Ветка препроцессора — #if WITH_EDITOR
87   Вызывает OwnerFaderGroup.PreEditChange(UDMXControlConsoleFaderGroup::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderGroup::GetElementsPropertyName()))
90 Вызывает OwnerFaderGroup.DeleteElement(this)
92 Ветка препроцессора — #if WITH_EDITOR
93   Вызывает OwnerFaderGroup.PostEditChange()
```

<a id="sym-863952"></a>

## UDMXControlConsoleFixturePatchMatrixCell::AddFixturePatchCellAttributeFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 97 · function

```
UDMXControlConsoleFixturePatchCellAttributeFader * UDMXControlConsoleFixturePatchMatrixCell::AddFixturePatchCellAttributeFader(const FDMXFixtureCellAttribute & CellAttribute,const int32 InUniverseID,const int32 StartingChannel)
```

AST · строки 97–107

```
99 Объявляет — UDMXControlConsoleFixturePatchCellAttributeFader* CellAttributeFader = NewObject<UDMXControlConsoleFixturePatchCellAttributeFader>(this, NAME_None, RF_Transactional);
100 Вызывает CellAttributeFader->SetPropertiesFromFixtureCellAttribute(CellAttribute, InUniverseID, StartingChannel)
101 Вызывает CellAttributeFaders.Add(CellAttributeFader)
103 Объявляет — UDMXControlConsoleFaderGroup& OwnerFaderGroup = GetOwnerFaderGroupChecked();
104 Вызывает OwnerFaderGroup.OnElementAdded.Broadcast(CellAttributeFader)
106 Возвращает CellAttributeFader
```

<a id="sym-863953"></a>

## UDMXControlConsoleFixturePatchMatrixCell::DeleteCellAttributeFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 109 · function

```
void UDMXControlConsoleFixturePatchMatrixCell::DeleteCellAttributeFader(UDMXControlConsoleFixturePatchCellAttributeFader * CellAttributeFader)
```

AST · строки 109–125

```
111 Если (!ensureMsgf(CellAttributeFader, TEXT("Invalid fader, cannot delete from '%s'."), *GetName()))
113   Завершает вызов без значения
116 Если (!ensureMsgf(CellAttributeFaders.Contains(CellAttributeFader), TEXT("'%s' matrix cell is not owner of '%s'. Cannot delete fader correctly."), *GetName(), *CellAttributeFader->GetName()))
118   Завершает вызов без значения
121 Вызывает CellAttributeFaders.Remove(CellAttributeFader)
123 Объявляет — UDMXControlConsoleFaderGroup& OwnerFaderGroup = GetOwnerFaderGroupChecked();
124 Вызывает OwnerFaderGroup.OnElementRemoved.Broadcast(CellAttributeFader)
```

<a id="sym-863954"></a>

## UDMXControlConsoleFixturePatchMatrixCell::SetPropertiesFromCell

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 127 · function

```
void UDMXControlConsoleFixturePatchMatrixCell::SetPropertiesFromCell(const FDMXCell & Cell,const int32 InUniverseID,const int32 StartingChannel)
```

AST · строки 127–169

```
130 Записывает в CellID значение Cell.CellID
131 Записывает в CellX значение Cell.Coordinate.X
132 Записывает в CellY значение Cell.Coordinate.Y
134 Объявляет — const FString XToString = FString::FromInt(CellX);
135 Объявляет — const FString YToString = FString::FromInt(CellY);
137 Объявляет — UDMXControlConsoleFaderGroup& FaderGroup = GetOwnerFaderGroupChecked();
138 Объявляет — UDMXEntityFixturePatch* FixturePatch = FaderGroup.GetFixturePatch();
139 Если (!FixturePatch)
141   Завершает вызов без значения
144 Объявляет — FDMXFixtureMatrix FixtureMatrix;
145 Если (!FixturePatch->GetMatrixProperties(FixtureMatrix))
147   Завершает вызов без значения
150 Если (!UDMXEntityFixturePatch::GetOnFixturePatchChanged().IsBoundToObject(this))
152   Вызывает UDMXEntityFixturePatch::GetOnFixturePatchChanged().AddUObject(this, &UDMXControlConsoleFixturePatchMatrixCell::OnFixturePatchChanged)
155 Объявляет — const TArray<FDMXFixtureCellAttribute> CellAttributes = FixtureMatrix.CellAttributes;
156 Объявляет — TMap<FDMXAttributeName, int32> AttributeToChannelMap;
157 Вызывает FixturePatch->GetMatrixCellChannelsRelative(Cell.Coordinate, AttributeToChannelMap)
159 Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : CellAttributes)
161   Объявляет — const FDMXAttributeName& AttributeName = CellAttribute.Attribute;
162   Объявляет — const int32 RelativeChannel = AttributeToChannelMap.FindRef(AttributeName) - 1;
163   Объявляет — const int32 AbsoluteChannel = StartingChannel + RelativeChannel;
165   Объявляет — UDMXControlConsoleFixturePatchCellAttributeFader* CellAttributeFader = AddFixturePatchCellAttributeFader(CellAttribute, InUniverseID, AbsoluteChannel);
168 Вызывает SortElementsByStartingAddress()
```

<a id="sym-863955"></a>

## UDMXControlConsoleFixturePatchMatrixCell::SortElementsByStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 171 · function

```
void UDMXControlConsoleFixturePatchMatrixCell::SortElementsByStartingAddress() const
```

AST · строки 171–182

```
173 Объявляет — const auto SortElementsByStartingAddressLambda = [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& ItemA, const TScriptInterface<IDMXControlConsoleFaderGroupElement>& ItemB) { const int32 StartingAddressA = ItemA->GetStartingAddress(); const int32 StartingAddressB = ItemB->GetStartingAddress(); return StartingAddressA < StartingAddressB; };
181 Вызывает Algo::Sort(CellAttributeFaders, SortElementsByStartingAddressLambda)
```

<a id="sym-863956"></a>

## UDMXControlConsoleFixturePatchMatrixCell::SortElementsByStartingAddress::__anon2503afc70102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 174 · function

```
UDMXControlConsoleFixturePatchMatrixCell::SortElementsByStartingAddress::__anon2503afc70102(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& ItemA, const TScriptInterface<IDMXControlConsoleFaderGroupElement>& ItemB)
```

Лямбда AST · строки 174–179

```
173 Захват лямбды — []
175 Объявляет — const int32 StartingAddressA = ItemA->GetStartingAddress();
176 Объявляет — const int32 StartingAddressB = ItemB->GetStartingAddress();
178 Возвращает StartingAddressA < StartingAddressB
```

<a id="sym-863957"></a>

## UDMXControlConsoleFixturePatchMatrixCell::HasVisibleInEditorCellAttributeFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 185 · function

```
bool UDMXControlConsoleFixturePatchMatrixCell::HasVisibleInEditorCellAttributeFaders() const
```

AST · строки 185–196

```
187 Перебор — for (const UDMXControlConsoleFaderBase* CellAttributeFader : CellAttributeFaders)
189   Если (CellAttributeFader && CellAttributeFader->IsMatchingFilter())
191     Возвращает true
195 Возвращает false
```

<a id="sym-863958"></a>

## UDMXControlConsoleFixturePatchMatrixCell::ShowAllFadersInEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 200 · function

```
void UDMXControlConsoleFixturePatchMatrixCell::ShowAllFadersInEditor()
```

AST · строки 200–211

```
202 Перебор — for (UDMXControlConsoleFaderBase* CellAttributeFader : CellAttributeFaders)
204   Если (!CellAttributeFader)
206     Переходит к следующей итерации — continue;
209   Вызывает CellAttributeFader->SetIsMatchingFilter(true)
```

<a id="sym-863959"></a>

## UDMXControlConsoleFixturePatchMatrixCell::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 214 · function

```
void UDMXControlConsoleFixturePatchMatrixCell::PostLoad()
```

AST · строки 214–233

```
216 Вызывает Super::PostLoad()
218 Записывает в CachedWeakElementController значение Cast<UDMXControlConsoleControllerBase>(SoftControllerPtr.ToSoftObjectPath().TryLoad())
220 Объявляет — UDMXControlConsoleFaderGroup& FaderGroup = GetOwnerFaderGroupChecked();
221 Объявляет — UDMXEntityFixturePatch* FixturePatch = FaderGroup.GetFixturePatch();
222 Если (!FixturePatch)
224   Завершает вызов без значения
227 Если (!UDMXEntityFixturePatch::GetOnFixturePatchChanged().IsBoundToObject(this))
229   Вызывает UDMXEntityFixturePatch::GetOnFixturePatchChanged().AddUObject(this, &UDMXControlConsoleFixturePatchMatrixCell::OnFixturePatchChanged)
232 Вызывает UpdateFixturePatchCellAttributeFaders(FixturePatch)
```

<a id="sym-863960"></a>

## UDMXControlConsoleFixturePatchMatrixCell::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 235 · function

```
void UDMXControlConsoleFixturePatchMatrixCell::OnFixturePatchChanged(const UDMXEntityFixturePatch * InFixturePatch)
```

AST · строки 235–246

```
237 Объявляет — UDMXControlConsoleFaderGroup& FaderGroup = GetOwnerFaderGroupChecked();
238 Объявляет — UDMXEntityFixturePatch* MyFixturePatch = FaderGroup.GetFixturePatch();
239 Если (!MyFixturePatch || MyFixturePatch != InFixturePatch)
242   Завершает вызов без значения
245 Вызывает UpdateFixturePatchCellAttributeFaders(MyFixturePatch)
```

<a id="sym-863961"></a>

## UDMXControlConsoleFixturePatchMatrixCell::UpdateFixturePatchCellAttributeFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 248 · function

```
void UDMXControlConsoleFixturePatchMatrixCell::UpdateFixturePatchCellAttributeFaders(UDMXEntityFixturePatch * InFixturePatch)
```

AST · строки 248–346

```
250 Если (!InFixturePatch || !InFixturePatch->GetActiveMode())
252   Завершает вызов без значения
255 Объявляет — FDMXFixtureMatrix FixtureMatrix;
256 Если (!InFixturePatch->GetMatrixProperties(FixtureMatrix))
258   Завершает вызов без значения
261 Объявляет — const int32 UniverseID = InFixturePatch->GetUniverseID();
262 Объявляет — const int32 StartingChannel = InFixturePatch->GetStartingChannel();
264 Объявляет — const TArray<FDMXFixtureCellAttribute> CellAttributes = FixtureMatrix.CellAttributes;
265 Объявляет — const FIntPoint Coordinate = FIntPoint(CellX, CellY);
266 Объявляет — TMap<FDMXAttributeName, int32> AttributeToChannelMap;
268 Вызывает InFixturePatch->GetMatrixCellChannelsRelative(Coordinate, AttributeToChannelMap)
270 Объявляет — const auto IsAttributNoLongerInUseLambda = [AttributeToChannelMap](UDMXControlConsoleFaderBase* Fader) { const UDMXControlConsoleFixturePatchCellAttributeFader* CellAttributeFader = Cast<UDMXControlConsoleFixturePatchCellAttributeFader>(Fader); if (!CellAttributeFader) { return true; } const FDMXAttributeName& AttributeName = CellAttributeFader->GetAttributeName(); if (!AttributeToChannelMap.Contains(AttributeName)) { return true; } return false; };
287 Вызывает CellAttributeFaders.RemoveAll(IsAttributNoLongerInUseLambda)
290 Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : CellAttributes)
292   Объявляет — const FDMXAttributeName& AttributeName = CellAttribute.Attribute;
294   Объявляет — const auto IsAttributeAlreadyInUseLambda = [AttributeName](UDMXControlConsoleFaderBase* Fader) { if (!Fader) { return false; } const UDMXControlConsoleFixturePatchCellAttributeFader* CellAttributeFader = Cast<UDMXControlConsoleFixturePatchCellAttributeFader>(Fader); if (!CellAttributeFader) { return false; } if (CellAttributeFader->GetAttributeName() != AttributeName) { return false; } return true; };
315   Объявляет — const int32 RelativeChannel = AttributeToChannelMap.FindRef(AttributeName) - 1;
316   Объявляет — const int32 AbsoluteChannel = StartingChannel + RelativeChannel;
318   Объявляет — TObjectPtr<UDMXControlConsoleFaderBase>* MyFader = Algo::FindByPredicate(CellAttributeFaders, IsAttributeAlreadyInUseLambda);
319   Если (MyFader)
321     Объявляет — UDMXControlConsoleFixturePatchCellAttributeFader* MyCellAttributeFader = Cast<UDMXControlConsoleFixturePatchCellAttributeFader>(MyFader->Get());
322     Если (MyCellAttributeFader)
326       Объявляет — const uint32 Value = MyCellAttributeFader->GetValue();
327       Вызывает MyCellAttributeFader->SetPropertiesFromFixtureCellAttribute(CellAttribute, UniverseID, AbsoluteChannel)
328       Вызывает MyCellAttributeFader->SetValue(Value)
331   Иначе
333     Объявляет — UDMXControlConsoleFixturePatchCellAttributeFader* NewCellAttributeFader = AddFixturePatchCellAttributeFader(CellAttribute, UniverseID, AbsoluteChannel);
337 Объявляет — const auto SortFadersByStartingAddressLambda = [](const UDMXControlConsoleFaderBase* ItemA, const UDMXControlConsoleFaderBase* ItemB) { const int32 StartingAddressA = ItemA->GetStartingAddress(); const int32 StartingAddressB = ItemB->GetStartingAddress(); return StartingAddressA < StartingAddressB; };
345 Вызывает Algo::Sort(CellAttributeFaders, SortFadersByStartingAddressLambda)
```

<a id="sym-863962"></a>

## UDMXControlConsoleFixturePatchMatrixCell::UpdateFixturePatchCellAttributeFaders::__anon2503afc70202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 271 · function

```
UDMXControlConsoleFixturePatchMatrixCell::UpdateFixturePatchCellAttributeFaders::__anon2503afc70202(UDMXControlConsoleFaderBase* Fader)
```

Лямбда AST · строки 271–285

```
270 Захват лямбды — [AttributeToChannelMap]
272 Объявляет — const UDMXControlConsoleFixturePatchCellAttributeFader* CellAttributeFader = Cast<UDMXControlConsoleFixturePatchCellAttributeFader>(Fader);
273 Если (!CellAttributeFader)
275   Возвращает true
278 Объявляет — const FDMXAttributeName& AttributeName = CellAttributeFader->GetAttributeName();
279 Если (!AttributeToChannelMap.Contains(AttributeName))
281   Возвращает true
284 Возвращает false
```

<a id="sym-863963"></a>

## UDMXControlConsoleFixturePatchMatrixCell::UpdateFixturePatchCellAttributeFaders::__anon2503afc70302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 295 · function

```
UDMXControlConsoleFixturePatchMatrixCell::UpdateFixturePatchCellAttributeFaders::__anon2503afc70302(UDMXControlConsoleFaderBase* Fader)
```

Лямбда AST · строки 295–313

```
294 Захват лямбды — [AttributeName]
296 Если (!Fader)
298   Возвращает false
301 Объявляет — const UDMXControlConsoleFixturePatchCellAttributeFader* CellAttributeFader = Cast<UDMXControlConsoleFixturePatchCellAttributeFader>(Fader);
302 Если (!CellAttributeFader)
304   Возвращает false
307 Если (CellAttributeFader->GetAttributeName() != AttributeName)
309   Возвращает false
312 Возвращает true
```

<a id="sym-863964"></a>

## UDMXControlConsoleFixturePatchMatrixCell::UpdateFixturePatchCellAttributeFaders::__anon2503afc70402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleFixturePatchMatrixCell.cpp, строка 338 · function

```
UDMXControlConsoleFixturePatchMatrixCell::UpdateFixturePatchCellAttributeFaders::__anon2503afc70402(const UDMXControlConsoleFaderBase* ItemA, const UDMXControlConsoleFaderBase* ItemB)
```

Лямбда AST · строки 338–343

```
337 Захват лямбды — []
339 Объявляет — const int32 StartingAddressA = ItemA->GetStartingAddress();
340 Объявляет — const int32 StartingAddressB = ItemB->GetStartingAddress();
342 Возвращает StartingAddressA < StartingAddressB
```

<a id="sym-863965"></a>

## FDMXControlConsoleMainStreamObjectVersion::FDMXControlConsoleMainStreamObjectVersion

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleMainStreamObjectVersion.h, строка 26 · function

```
FDMXControlConsoleMainStreamObjectVersion::FDMXControlConsoleMainStreamObjectVersion()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-863966"></a>

## UDMXControlConsoleRawFader::UDMXControlConsoleRawFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/DMXControlConsoleRawFader.cpp, строка 6 · function

```
UDMXControlConsoleRawFader::UDMXControlConsoleRawFader()
```

AST · строки 6–13

```
8 Записывает в FaderName значение TEXT("Fader")
10 Ветка препроцессора — #if WITH_EDITOR
11   Записывает в bCanEditDMXAssignment значение true
```

<a id="sym-863967"></a>

## UDMXControlConsoleControllerBase::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/Layouts/Controllers/DMXControlConsoleControllerBase.cpp, строка 11 · function

```
void UDMXControlConsoleControllerBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 11–19

```
13 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
15 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
17   Вызывает OnPropertiesChanged.Broadcast(PropertyChangedEvent)
```

<a id="sym-863968"></a>

## UDMXControlConsoleFloatOscillator_Sine::GetNormalizedValue_Implementation

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/Oscillators/DMXControlConsoleFloatOscillator_Sine.cpp, строка 6 · function

```
float UDMXControlConsoleFloatOscillator_Sine::GetNormalizedValue_Implementation(float DeltaTime)
```

AST · строки 6–11

```
8 Обновляет CurrentTime операцией += с DeltaTime
10 Возвращает Amplitude / 2.f * FMath::Sin(CurrentTime * FrequencyHz * PI * 2.f) + Offset
```

<a id="sym-863969"></a>

## UDMXControlConsoleFloatOscillator_Sine::GetNormalizedValue_Implementation

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/Oscillators/DMXControlConsoleFloatOscillator_Sine.h, строка 31 · prototype

```
float UDMXControlConsoleFloatOscillator_Sine::GetNormalizedValue_Implementation(float DeltaTime)
```

[Разбор связанной реализации](symbols-0864.md#sym-863968)

Комментарий исходника

```
~ Begin DMXControlConsoleFloatOscillator interface
```

<a id="sym-863970"></a>

## UDMXControlConsoleFloatOscillator_Square::GetNormalizedValue_Implementation

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/Oscillators/DMXControlConsoleFloatOscillator_Square.cpp, строка 6 · function

```
float UDMXControlConsoleFloatOscillator_Square::GetNormalizedValue_Implementation(float DeltaTime)
```

AST · строки 6–21

```
8 Обновляет CurrentTime операцией += с DeltaTime
11 Объявляет — const float Output = CurrentTime * FrequencyHz;
13 Если (Output - (int)Output < 0.5)
15   Возвращает Amplitude / 2.f + Offset
17 Иначе
19   Возвращает -Amplitude / 2.f + Offset
```

<a id="sym-863971"></a>

## UDMXControlConsoleFloatOscillator_Square::GetNormalizedValue_Implementation

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Private/Oscillators/DMXControlConsoleFloatOscillator_Square.h, строка 31 · prototype

```
float UDMXControlConsoleFloatOscillator_Square::GetNormalizedValue_Implementation(float DeltaTime)
```

[Разбор связанной реализации](symbols-0864.md#sym-863970)

Комментарий исходника

```
~ Begin DMXControlConsoleFloatOscillator interface
```

<a id="sym-863972"></a>

## UDMXControlConsoleFloatOscillator::GetNormalizedValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Public/Oscillators/DMXControlConsoleFloatOscillator.h, строка 22 · prototype

```
float UDMXControlConsoleFloatOscillator::GetNormalizedValue(float DeltaTime)
```

Явное объявление · строки 22–22

```
22 Событие UDMXControlConsoleFloatOscillator::GetNormalizedValue допускает переопределение в Blueprint. Нативная точка реализации — GetNormalizedValue_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0864.md#sym-863973)

<a id="sym-863973"></a>

## UDMXControlConsoleFloatOscillator::GetNormalizedValue_Implementation

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/Public/Oscillators/DMXControlConsoleFloatOscillator.h, строка 23 · function

```
float UDMXControlConsoleFloatOscillator::GetNormalizedValue_Implementation(float DeltaTime)
```

AST · строки 23–23

```
23 Возвращает 0.f
```

<a id="sym-863974"></a>

## UAssetDefinition_DMXControlConsole::GetAssetDisplayName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.cpp, строка 16 · function

```
FText UAssetDefinition_DMXControlConsole::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDefinition_DMXControlConsole", "DMX Control Console". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("AssetDefinition_DMXControlConsole", "DMX Control Console")
```

<a id="sym-863975"></a>

## UAssetDefinition_DMXControlConsole::GetAssetColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.cpp, строка 21 · function

```
FLinearColor UAssetDefinition_DMXControlConsole::GetAssetColor() const
```

AST · строки 21–24

```
23 Возвращает FLinearColor(FColor(62, 140, 35))
```

<a id="sym-863976"></a>

## UAssetDefinition_DMXControlConsole::GetAssetClass

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.cpp, строка 26 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DMXControlConsole::GetAssetClass() const
```

Возвращает результат UDMXControlConsole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает UDMXControlConsole::StaticClass()
```

<a id="sym-863977"></a>

## UAssetDefinition_DMXControlConsole::GetAssetCategories

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.cpp, строка 31 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DMXControlConsole::GetAssetCategories() const
```

AST · строки 31–35

```
33 Объявляет — static const auto Categories = { FDMXControlConsoleEditorModule::Get().GetControlConsoleCategory() };
34 Возвращает Categories
```

<a id="sym-863978"></a>

## UAssetDefinition_DMXControlConsole::OpenAssets

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.cpp, строка 37 · function

```
EAssetCommandResult UAssetDefinition_DMXControlConsole::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 37–64

```
39 Объявляет — using namespace UE::DMX::Private;
41 Объявляет — const FDMXControlConsoleEditorModule& EditorModule = FModuleManager::GetModuleChecked<FDMXControlConsoleEditorModule>(TEXT("DMXControlConsoleEditor"));
42 Объявляет — const TSharedPtr<SDockTab> CompactEditorTab = EditorModule.GetCompactEditorTab();
44 Объявляет — const UDMXControlConsoleCompactEditorModel* CompactEditorModel = GetDefault<UDMXControlConsoleCompactEditorModel>();
46 Объявляет — const TArray<UDMXControlConsole*> ControlConsoles = OpenArgs.LoadObjects<UDMXControlConsole>();
47 Объявляет — UDMXControlConsole* const* ConsoleUsedInCompactEditorPtr = Algo::FindByPredicate(ControlConsoles, [CompactEditorModel](UDMXControlConsole* PossibleCompactConsole) { return CompactEditorModel->IsUsingControlConsole(PossibleCompactConsole); });
51 Если (ConsoleUsedInCompactEditorPtr && CompactEditorTab.IsValid())
54   Вызывает CompactEditorTab->SetContent(SNullWidget::NullWidget)
57 Перебор — for (UDMXControlConsole* DMXControlConsole : ControlConsoles)
59   Объявляет — TSharedRef<FDMXControlConsoleEditorToolkit> NewEditor(MakeShared<FDMXControlConsoleEditorToolkit>());
60   Вызывает NewEditor->InitControlConsoleEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, DMXControlConsole)
63 Возвращает EAssetCommandResult::Handled
```

<a id="sym-863979"></a>

## UAssetDefinition_DMXControlConsole::OpenAssets::__anon38854c550102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.cpp, строка 48 · function

```
UAssetDefinition_DMXControlConsole::OpenAssets::__anon38854c550102(UDMXControlConsole* PossibleCompactConsole)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [CompactEditorModel]
49 Возвращает CompactEditorModel->IsUsingControlConsole(PossibleCompactConsole)
```

<a id="sym-863980"></a>

## UAssetDefinition_DMXControlConsole::GetThumbnailBrush

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.cpp, строка 66 · function

```
const FSlateBrush * UAssetDefinition_DMXControlConsole::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 66–69

```
68 Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.TabIcon")
```

<a id="sym-863981"></a>

## UAssetDefinition_DMXControlConsole::GetIconBrush

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.cpp, строка 71 · function

```
const FSlateBrush * UAssetDefinition_DMXControlConsole::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 71–74

```
73 Возвращает FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.TabIcon")
```

<a id="sym-863982"></a>

## UAssetDefinition_DMXControlConsole::GetAssetDisplayName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.h, строка 21 · prototype

```
FText UAssetDefinition_DMXControlConsole::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863974)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-863983"></a>

## UAssetDefinition_DMXControlConsole::GetAssetColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.h, строка 22 · prototype

```
FLinearColor UAssetDefinition_DMXControlConsole::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863975)

<a id="sym-863984"></a>

## UAssetDefinition_DMXControlConsole::GetAssetClass

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.h, строка 23 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DMXControlConsole::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863976)

<a id="sym-863985"></a>

## UAssetDefinition_DMXControlConsole::GetAssetCategories

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.h, строка 24 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DMXControlConsole::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0864.md#sym-863977)

<a id="sym-863986"></a>

## UAssetDefinition_DMXControlConsole::OpenAssets

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.h, строка 25 · prototype

```
EAssetCommandResult UAssetDefinition_DMXControlConsole::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863978)

<a id="sym-863987"></a>

## UAssetDefinition_DMXControlConsole::GetThumbnailBrush

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.h, строка 26 · prototype

```
const FSlateBrush * UAssetDefinition_DMXControlConsole::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863980)

<a id="sym-863988"></a>

## UAssetDefinition_DMXControlConsole::GetIconBrush

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/AssetDefinitions/AssetDefinition_DMXControlConsole.h, строка 27 · prototype

```
const FSlateBrush * UAssetDefinition_DMXControlConsole::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0864.md#sym-863981)

<a id="sym-863989"></a>

## FDMXControlConsoleEditorCommands::FDMXControlConsoleEditorCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Commands/DMXControlConsoleEditorCommands.cpp, строка 11 · function

```
FDMXControlConsoleEditorCommands::FDMXControlConsoleEditorCommands()
```

AST · строки 11–19

```
12 Инициализирует — : TCommands<FDMXControlConsoleEditorCommands> ( TEXT("DMXControlConsoleEditor"), LOCTEXT("DMXControlConsoleEditor", "DMX DMX Control Console"), NAME_None, FAppStyle::GetAppStyleSetName() )
19 Пустое тело функции.
```

<a id="sym-863990"></a>

## FDMXControlConsoleEditorCommands::RegisterCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Commands/DMXControlConsoleEditorCommands.cpp, строка 21 · function

```
void FDMXControlConsoleEditorCommands::RegisterCommands()
```

AST · строки 21–55

```
23 Вызывает UI_COMMAND(OpenControlConsole, "Open Control Console", "Opens the DMX Control Console", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(PlayDMX, "Play DMX", "Plays DMX", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(PauseDMX, "Pause DMX", "Pauses playing DMX.", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(ResumeDMX, "Resume DMX", "Resumes playing DMX after being paused.", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(StopDMX, "Stop DMX", "Stops playing DMX.", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(TogglePlayPauseDMX, "Toggle Play/Pause DMX", "Toggles between playing and pausing DMX", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::SpaceBar))
30 Вызывает UI_COMMAND(TogglePlayStopDMX, "Toggle Play/Stop DMX", "Toggles between playing and stopping DMX", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar))
32 Вызывает UI_COMMAND(EditorStopSendsZeroValues, "Stop Sends Zero Values", "When stop is clicked in the editor, zero values are sent to all patches and raw DMX channels", EUserInterfaceActionType::RadioButton, FInputChord())
33 Вызывает UI_COMMAND(EditorStopSendsDefaultValues, "Stop Sends Default Values", "When stop is clicked in the editor, default values are sent to  all patches and raw DMX channels", EUserInterfaceActionType::RadioButton, FInputChord())
34 Вызывает UI_COMMAND(EditorStopKeepsLastValues, "Stop Keeps Last Values", "When stop is clicked in the editor, the control console leaves the last sent values untouched", EUserInterfaceActionType::RadioButton, FInputChord())
36 Вызывает UI_COMMAND(RemoveElements, "Remove Elements", "Removes the selected elements from the current Control Console", EUserInterfaceActionType::None, FInputChord(EKeys::Delete))
37 Вызывает UI_COMMAND(SelectAll, "Select All", "Selects all the visible elements in the Control Console", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::A))
38 Вызывает UI_COMMAND(ClearAll, "Clear All", "Clears the entire console", EUserInterfaceActionType::Button, FInputChord())
39 Вызывает UI_COMMAND(ResetToDefault, "Reset to Default", "Resets all the elements in the Control Console to their default values", EUserInterfaceActionType::Button, FInputChord())
40 Вызывает UI_COMMAND(ResetToZero, "Reset to Zero", "Resets all the elements in the Control Console to zero", EUserInterfaceActionType::Button, FInputChord())
41 Вызывает UI_COMMAND(Reload, "Reload", "Reload this asset from disk", EUserInterfaceActionType::Button, FInputChord())
43 Вызывает UI_COMMAND(Enable, "Enable", "Enables the selected Fader Groups.", EUserInterfaceActionType::Button, FInputChord())
44 Вызывает UI_COMMAND(EnableAll, "Enable All", "Enables all the Fader Groups.", EUserInterfaceActionType::Button, FInputChord())
45 Вызывает UI_COMMAND(Disable, "Disable", "Disables the selected Fader Groups.", EUserInterfaceActionType::Button, FInputChord())
46 Вызывает UI_COMMAND(DisableAll, "Disable All", "Disables all the Fader Groups.", EUserInterfaceActionType::Button, FInputChord())
48 Вызывает UI_COMMAND(AddPatchRight, "Add Patches to the right", "Adds the selected Fixture Patches to the right on the same row.", EUserInterfaceActionType::Button, FInputChord())
49 Вызывает UI_COMMAND(AddPatchNextRow, "Add Patches on new row", "Adds the selected Fixture Patches to the next row.", EUserInterfaceActionType::Button, FInputChord())
50 Вызывает UI_COMMAND(AddPatchToSelection, "Set Patch", "Uses the selected Fixture Patch in the selected Fader Group. Clears the previous patch.", EUserInterfaceActionType::Button, FInputChord())
51 Вызывает UI_COMMAND(GroupPatchRight, "Group Patches to the right", "Groups the selected Fixture Patches to the right on the same row.", EUserInterfaceActionType::Button, FInputChord())
52 Вызывает UI_COMMAND(GroupPatchNextRow, "Group Patches on new row", "Groups the selected Fixture Patches to the next row.", EUserInterfaceActionType::Button, FInputChord())
53 Вызывает UI_COMMAND(AddEmptyGroupRight, "Add Empty Fader Group to the right", "Adds a new Empty Fader Group to the right on the same row.", EUserInterfaceActionType::Button, FInputChord())
54 Вызывает UI_COMMAND(AddEmptyGroupNextRow, "Add Empty Fader Group on new row", "Adds a new Empty Fader Group to the next row.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-863991"></a>

## FDMXControlConsoleEditorCommands::FDMXControlConsoleEditorCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Commands/DMXControlConsoleEditorCommands.h, строка 14 · prototype

```
FDMXControlConsoleEditorCommands::FDMXControlConsoleEditorCommands()
```

[Разбор связанной реализации](symbols-0864.md#sym-863989)

Комментарий исходника

```
Constructor
```

<a id="sym-863992"></a>

## FDMXControlConsoleEditorCommands::RegisterCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Commands/DMXControlConsoleEditorCommands.h, строка 17 · prototype

```
void FDMXControlConsoleEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0864.md#sym-863990)

Комментарий исходника

```
Registers commands for DMX Control Console
```

<a id="sym-863993"></a>

## UE::DMX::Private::FDMXControlConsoleDataDetails::FDMXControlConsoleDataDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleDataDetails.cpp, строка 20 · function

```
UE::DMX::Private::FDMXControlConsoleDataDetails::FDMXControlConsoleDataDetails(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 20–22

```
21 Инициализирует — : WeakEditorModel(InWeakEditorModel)
22 Пустое тело функции.
```

<a id="sym-863994"></a>

## UE::DMX::Private::FDMXControlConsoleDataDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleDataDetails.cpp, строка 24 · function

```
TSharedRef<IDetailCustomization> UE::DMX::Private::FDMXControlConsoleDataDetails::MakeInstance(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 24–27

```
26 Возвращает MakeShared<FDMXControlConsoleDataDetails>(InWeakEditorModel)
```

<a id="sym-863995"></a>

## UE::DMX::Private::FDMXControlConsoleDataDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleDataDetails.cpp, строка 29 · function

```
void UE::DMX::Private::FDMXControlConsoleDataDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 29–53

```
31 Объявляет — UDMXControlConsoleEditorModel* EditorModel = WeakEditorModel.Get();
32 Если (!EditorModel)
34   Завершает вызов без значения
37 Объявляет — const TSharedRef<IPropertyHandle> DMXLibraryHandle = InDetailLayout.GetProperty(UDMXControlConsoleData::GetDMXLibraryPropertyName());
38 Вызывает InDetailLayout.AddPropertyToCategory(DMXLibraryHandle)
41 Объявляет — IDetailCategoryBuilder& ControlConsoleCategory = InDetailLayout.EditCategory("DMX Control Console", FText::GetEmpty());
42 Операция — ControlConsoleCategory.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("EditModeLabel", "Edit Mode")) ] .ValueContent() [ SNew(SDMXControlConsoleEditorLayoutPicker, EditorModel) ]
```

<a id="sym-863996"></a>

## UE::DMX::Private::FDMXControlConsoleDataDetails::FDMXControlConsoleDataDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleDataDetails.h, строка 19 · prototype

```
UE::DMX::Private::FDMXControlConsoleDataDetails::FDMXControlConsoleDataDetails(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863993)

Комментарий исходника

```
Constructor
```

<a id="sym-863997"></a>

## UE::DMX::Private::FDMXControlConsoleDataDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleDataDetails.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> UE::DMX::Private::FDMXControlConsoleDataDetails::MakeInstance(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863994)

Комментарий исходника

```
Makes an instance of this Details Customization
```

<a id="sym-863998"></a>

## UE::DMX::Private::FDMXControlConsoleDataDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleDataDetails.h, строка 26 · prototype

```
void UE::DMX::Private::FDMXControlConsoleDataDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0864.md#sym-863995)

Комментарий исходника

```
~ Begin of IDetailCustomization interface
```

<a id="sym-863999"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::FDMXControlConsoleElementControllerDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.cpp, строка 18 · function

```
UE::DMX::Private::FDMXControlConsoleElementControllerDetails::FDMXControlConsoleElementControllerDetails(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 18–20

```
19 Инициализирует — : WeakEditorModel(InWeakEditorModel)
20 Пустое тело функции.
```

<a id="sym-864000"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.cpp, строка 22 · function

```
TSharedRef<IDetailCustomization> UE::DMX::Private::FDMXControlConsoleElementControllerDetails::MakeInstance(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 22–25

```
24 Возвращает MakeShared<FDMXControlConsoleElementControllerDetails>(InWeakEditorModel)
```

